//! Online co-op over Steam. A friends-only Steam lobby carries the invite, Steam's peer-to-peer
//! messages carry the game. The host plays the sheep and runs the garden; the guest plays the goat.
//! net.rs describes what goes over the wire.

use crate::{
    garden::{Garden, Kind},
    net::{Command, Snapshot, ToGuest, ToHost, VERSION},
};
use bevy::prelude::*;
use std::sync::{Arc, Mutex};
use steamworks::{
    CallbackHandle, ChatMemberStateChange, Client, GameLobbyJoinRequested,
    GameRichPresenceJoinRequested, LobbyChatUpdate, LobbyId, LobbyType, SteamId,
    networking_types::{NetworkingIdentity, SendFlags},
};

/// Valve's public test app "Spacewar". Replace it with the game's own App ID once there is one.
pub const STEAM_APP_ID: u32 = 480;
const CHANNEL: u32 = 0;
/// How often the host sends the garden to the guest.
const SNAPSHOT_INTERVAL: f32 = 1. / 60.;
/// The host stops the goat when the guest's input is older than this.
const INPUT_TIMEOUT: f32 = 0.5;
/// The guest gives up when the host has been silent for this long.
const HOST_TIMEOUT: f32 = 10.;
const NOTICE_SECONDS: f32 = 6.;

/// Steam callbacks run inside `run_callbacks` and leave their news here for `pump`.
enum Event {
    LobbyCreated(Option<LobbyId>),
    LobbyEntered(Option<LobbyId>),
    JoinRequested(LobbyId),
    MemberLeft { lobby: LobbyId, user: SteamId },
    SessionFailed,
}

type Events = Arc<Mutex<Vec<Event>>>;

fn queue(events: &Events) -> impl Fn(Event) + Send + 'static {
    let events = events.clone();
    move |event| events.lock().unwrap().push(event)
}

#[derive(Resource)]
pub struct Steam {
    client: Client,
    events: Events,
    _callbacks: Vec<CallbackHandle>,
}

impl Steam {
    /// Connects to the running Steam client. Call it before Bevy creates the renderer, or the
    /// Steam overlay (and with it the invite dialog) can't hook into the game window.
    pub fn init() -> Result<Self, String> {
        let client = Client::init_app(STEAM_APP_ID).map_err(|e| e.to_string())?;
        let events = Events::default();
        let callbacks = vec![
            client.register_callback({
                let push = queue(&events);
                move |r: GameLobbyJoinRequested| push(Event::JoinRequested(r.lobby_steam_id))
            }),
            client.register_callback({
                let push = queue(&events);
                move |r: GameRichPresenceJoinRequested| {
                    if let Some(lobby) = lobby_in(r.connect.split_whitespace()) {
                        push(Event::JoinRequested(lobby));
                    }
                }
            }),
            client.register_callback({
                let push = queue(&events);
                move |u: LobbyChatUpdate| {
                    if u.member_state_change != ChatMemberStateChange::Entered {
                        push(Event::MemberLeft {
                            lobby: u.lobby,
                            user: u.user_changed,
                        });
                    }
                }
            }),
        ];
        let messages = client.networking_messages();
        // Only lobby members get answers, see `receive`.
        messages.session_request_callback(|request| {
            request.accept();
        });
        messages.session_failed_callback({
            let push = queue(&events);
            move |_| push(Event::SessionFailed)
        });
        // Steam starts the game with "+connect_lobby <id>" when a friend accepts an invite.
        if let Some(lobby) = lobby_in(std::env::args()) {
            queue(&events)(Event::JoinRequested(lobby));
        }
        Ok(Self {
            client,
            events,
            _callbacks: callbacks,
        })
    }

    fn send(&self, to: SteamId, data: &[u8], reliable: bool) {
        let flags = if reliable {
            SendFlags::RELIABLE_NO_NAGLE
        } else {
            SendFlags::UNRELIABLE_NO_NAGLE
        } | SendFlags::AUTO_RESTART_BROKEN_SESSION;
        let to = NetworkingIdentity::new_steam_id(to);
        if let Err(e) = self
            .client
            .networking_messages()
            .send_message_to_user(to, flags, data, CHANNEL)
        {
            debug!("Steam message not sent: {e}");
        }
    }

    fn name(&self, user: SteamId) -> String {
        self.client.friends().get_friend(user).name()
    }
}

/// Finds the lobby id after "+connect_lobby" in Steam's launch arguments or connect string.
fn lobby_in<S: AsRef<str>>(words: impl IntoIterator<Item = S>) -> Option<LobbyId> {
    let mut words = words.into_iter();
    words.find(|w| w.as_ref() == "+connect_lobby")?;
    let id = words.next()?.as_ref().parse().ok()?;
    Some(LobbyId::from_raw(id))
}

#[derive(Clone, Copy, Default, PartialEq, Debug)]
pub enum Mode {
    #[default]
    Offline,
    Creating,
    Hosting {
        lobby: LobbyId,
        guest: Option<SteamId>,
    },
    Joining,
    Guest {
        lobby: LobbyId,
        host: SteamId,
        welcomed: bool,
    },
}

#[derive(Resource, Default)]
pub struct Online {
    /// Steam is running, so the invite button can work.
    pub available: bool,
    pub mode: Mode,
    /// The other player's Steam name, once connected.
    pub friend: Option<String>,
    /// The HUD button asks `pump` to start or end an online game.
    pub toggle: bool,
    /// Host: the guest's latest goat input and the commands it sent.
    pub goat_input: Vec2,
    pub commands: Vec<Command>,
    /// Guest: messages for the host, sent by `flush` at the end of the frame.
    pub outbox: Vec<ToHost>,
    notice: Option<(String, f32)>,
    startup: Option<String>,
    snapshot: Option<Snapshot>,
    /// Host: the last snapshot sent. Guest: the last snapshot received.
    tick: u32,
    /// Host: time since the last snapshot. Guest: time until the next hello.
    clock: f32,
    /// Seconds since the other player was last heard from.
    silence: f32,
}

impl Online {
    /// The animal this player controls in an online game.
    pub fn plays(&self) -> Option<Kind> {
        match self.mode {
            Mode::Hosting { guest: Some(_), .. } => Some(Kind::Sheep),
            Mode::Guest { welcomed: true, .. } => Some(Kind::Goat),
            _ => None,
        }
    }

    pub fn is_guest(&self) -> bool {
        matches!(self.mode, Mode::Guest { .. })
    }

    pub fn notice(&self) -> Option<&str> {
        self.notice.as_ref().map(|(text, _)| text.as_str())
    }

    /// Guest: the newest garden from the host that hasn't been shown yet.
    pub fn take_snapshot(&mut self) -> Option<Snapshot> {
        self.snapshot.take()
    }

    fn tell(&mut self, text: &str) {
        self.notice = Some((text.into(), NOTICE_SECONDS));
    }

    /// Back to a plain local game, leaving the lobby if there is one.
    fn leave(&mut self, steam: &Steam) {
        if let Mode::Hosting { lobby, .. } | Mode::Guest { lobby, .. } = self.mode {
            steam.client.matchmaking().leave_lobby(lobby);
        }
        steam.client.friends().clear_rich_presence();
        self.mode = Mode::Offline;
        self.friend = None;
        self.goat_input = Vec2::ZERO;
        self.commands.clear();
        self.outbox.clear();
        self.snapshot = None;
    }

    /// The guest lost its host: leave and start over with a fresh local garden.
    fn lost(&mut self, steam: &Steam, garden: &mut Garden, why: &str) {
        self.leave(steam);
        garden.reset();
        self.tell(why);
    }

    fn guest_gone(&mut self, lobby: LobbyId) {
        self.mode = Mode::Hosting { lobby, guest: None };
        self.friend = None;
        self.goat_input = Vec2::ZERO;
        self.commands.clear();
        self.tell("Dein Freund hat das Spiel verlassen.");
    }
}

/// Adds the online resources. Systems are scheduled in main.rs around the game step.
pub fn install(app: &mut App, steam: Result<Steam, String>) {
    let mut online = Online::default();
    match steam {
        Ok(steam) => {
            online.available = true;
            online.startup = Some(format!(
                "Steam ready, signed in as {}",
                steam.client.friends().name()
            ));
            app.insert_resource(steam);
        }
        Err(e) => {
            online.startup = Some(format!("Steam is not available, online co-op is off: {e}"))
        }
    }
    app.insert_resource(online);
}

/// Runs first every frame: Steam callbacks, the HUD button, and everything the other player sent.
pub fn pump(
    steam: Option<Res<Steam>>,
    mut online: ResMut<Online>,
    mut garden: ResMut<Garden>,
    time: Res<Time>,
) {
    if let Some(note) = online.startup.take() {
        info!("{note}");
    }
    let dt = time.delta_secs();
    if let Some((_, left)) = &mut online.notice {
        *left -= dt;
        if *left <= 0. {
            online.notice = None;
        }
    }
    let Some(steam) = steam else {
        online.toggle = false;
        return;
    };
    steam.client.run_callbacks();
    let events = std::mem::take(&mut *steam.events.lock().unwrap());
    for event in events {
        handle(event, &steam, &mut online, &mut garden);
    }
    if std::mem::take(&mut online.toggle) {
        if online.mode == Mode::Offline {
            let push = queue(&steam.events);
            steam
                .client
                .matchmaking()
                .create_lobby(LobbyType::FriendsOnly, 2, move |r| {
                    push(Event::LobbyCreated(r.ok()))
                });
            online.mode = Mode::Creating;
        } else if online.is_guest() {
            online.leave(&steam);
            garden.reset();
        } else {
            online.leave(&steam);
        }
    }
    receive(&steam, &mut online, &mut garden);

    online.silence += dt;
    match online.mode {
        Mode::Hosting { guest: Some(_), .. } if online.silence > INPUT_TIMEOUT => {
            online.goat_input = Vec2::ZERO;
        }
        Mode::Guest { host, welcomed, .. } => {
            if online.silence > HOST_TIMEOUT {
                online.lost(&steam, &mut garden, "Keine Verbindung zum Gastgeber.");
            } else if !welcomed {
                // Knock about once a second until the host answers.
                online.clock -= dt;
                if online.clock <= 0. {
                    online.clock = 1.;
                    steam.send(host, &ToHost::Hello { version: VERSION }.encode(), true);
                }
            }
        }
        _ => {}
    }
}

fn handle(event: Event, steam: &Steam, online: &mut Online, garden: &mut Garden) {
    match event {
        Event::LobbyCreated(lobby) => match (online.mode, lobby) {
            (Mode::Creating, Some(lobby)) => {
                online.mode = Mode::Hosting { lobby, guest: None };
                let connect = format!("+connect_lobby {}", lobby.raw());
                steam
                    .client
                    .friends()
                    .set_rich_presence("connect", Some(&connect));
                steam.client.friends().activate_invite_dialog(lobby);
            }
            (Mode::Creating, None) => {
                online.mode = Mode::Offline;
                online.tell("Steam konnte keine Lobby erstellen.");
            }
            // The player cancelled while Steam was still creating the lobby.
            (_, Some(lobby)) => steam.client.matchmaking().leave_lobby(lobby),
            _ => {}
        },
        Event::JoinRequested(lobby) => {
            let already = match online.mode {
                Mode::Joining => true,
                Mode::Hosting { lobby: l, .. } | Mode::Guest { lobby: l, .. } => l == lobby,
                _ => false,
            };
            if !already {
                online.leave(steam);
                let push = queue(&steam.events);
                steam
                    .client
                    .matchmaking()
                    .join_lobby(lobby, move |r| push(Event::LobbyEntered(r.ok())));
                online.mode = Mode::Joining;
            }
        }
        Event::LobbyEntered(lobby) => match (online.mode, lobby) {
            (Mode::Joining, Some(lobby)) => {
                let host = steam.client.matchmaking().lobby_owner(lobby);
                online.mode = Mode::Guest {
                    lobby,
                    host,
                    welcomed: false,
                };
                online.friend = Some(steam.name(host));
                online.clock = 0.;
                online.silence = 0.;
                online.tick = 0;
                garden.active = Kind::Goat;
                garden.coop = false;
            }
            (Mode::Joining, None) => {
                online.mode = Mode::Offline;
                online.tell("Beitreten hat nicht geklappt.");
            }
            (_, Some(lobby)) => steam.client.matchmaking().leave_lobby(lobby),
            _ => {}
        },
        Event::MemberLeft { lobby, user } => match online.mode {
            Mode::Hosting {
                lobby: l,
                guest: Some(g),
            } if l == lobby && g == user => online.guest_gone(lobby),
            Mode::Guest { lobby: l, host, .. } if l == lobby && host == user => {
                online.lost(steam, garden, "Der Gastgeber hat das Spiel beendet.");
            }
            _ => {}
        },
        Event::SessionFailed => match online.mode {
            Mode::Hosting {
                lobby,
                guest: Some(_),
            } => online.guest_gone(lobby),
            Mode::Guest { .. } => {
                online.lost(steam, garden, "Verbindung zum Gastgeber verloren.");
            }
            _ => {}
        },
    }
}

fn receive(steam: &Steam, online: &mut Online, garden: &mut Garden) {
    for message in steam
        .client
        .networking_messages()
        .receive_messages_on_channel(CHANNEL, 64)
    {
        let Some(from) = message.identity_peer().steam_id() else {
            continue;
        };
        match online.mode {
            Mode::Hosting { lobby, guest } => {
                let Some(message) = ToHost::decode(message.data()) else {
                    continue;
                };
                if guest.is_some_and(|g| g != from) {
                    continue;
                }
                match message {
                    ToHost::Hello { version } => {
                        if !steam
                            .client
                            .matchmaking()
                            .lobby_members(lobby)
                            .contains(&from)
                        {
                            continue;
                        }
                        let welcome = ToGuest::Welcome { version: VERSION };
                        steam.send(from, &welcome.encode(), true);
                        if version != VERSION {
                            online.tell("Dein Freund hat eine andere Spielversion.");
                        } else if guest.is_none() {
                            online.mode = Mode::Hosting {
                                lobby,
                                guest: Some(from),
                            };
                            online.friend = Some(steam.name(from));
                            online.silence = 0.;
                            garden.active = Kind::Sheep;
                            garden.coop = false;
                        }
                    }
                    ToHost::Input { goat } if guest.is_some() => {
                        online.goat_input = goat.clamp_length_max(1.);
                        online.silence = 0.;
                    }
                    ToHost::Command(command) if guest.is_some() => online.commands.push(command),
                    _ => {}
                }
            }
            Mode::Guest {
                lobby,
                host,
                welcomed,
            } if from == host => {
                let Some(message) = ToGuest::decode(message.data()) else {
                    continue;
                };
                online.silence = 0.;
                match message {
                    ToGuest::Welcome { version } if version != VERSION => {
                        online.lost(steam, garden, "Dein Freund hat eine andere Spielversion.");
                        return;
                    }
                    ToGuest::Welcome { .. } => {
                        online.mode = Mode::Guest {
                            lobby,
                            host,
                            welcomed: true,
                        };
                    }
                    ToGuest::Snapshot(snapshot) if welcomed && snapshot.tick > online.tick => {
                        // The first look at the host's garden: a bell that left a cow behind
                        // before we came is old news.
                        if online.tick == 0 && snapshot.level as usize == garden.level {
                            garden.moos = snapshot.moos;
                        }
                        online.tick = snapshot.tick;
                        online.snapshot = Some(*snapshot);
                    }
                    ToGuest::Snapshot(_) => {}
                }
            }
            _ => {}
        }
    }
}

/// Runs after the game step: the host sends the garden, the guest sends its input and commands.
pub fn flush(
    steam: Option<Res<Steam>>,
    mut online: ResMut<Online>,
    garden: Res<Garden>,
    time: Res<Time>,
) {
    let Some(steam) = steam else {
        return;
    };
    match online.mode {
        Mode::Hosting {
            guest: Some(guest), ..
        } => {
            online.clock += time.delta_secs();
            if online.clock >= SNAPSHOT_INTERVAL {
                // Keep the 60 Hz rhythm without sending bursts after a slow frame.
                online.clock = (online.clock - SNAPSHOT_INTERVAL).min(SNAPSHOT_INTERVAL);
                online.tick += 1;
                let snapshot = ToGuest::Snapshot(Box::new(Snapshot::capture(&garden, online.tick)));
                steam.send(guest, &snapshot.encode(), false);
            }
        }
        Mode::Guest {
            host,
            welcomed: true,
            ..
        } => {
            for message in std::mem::take(&mut online.outbox) {
                let reliable = !matches!(message, ToHost::Input { .. });
                steam.send(host, &message.encode(), reliable);
            }
        }
        _ => online.outbox.clear(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_the_lobby_in_launch_arguments_and_connect_strings() {
        let args = ["game.exe", "+connect_lobby", "109775241021923650"];
        assert_eq!(lobby_in(args), Some(LobbyId::from_raw(109775241021923650)));
        assert_eq!(
            lobby_in("+connect_lobby 42".split_whitespace()),
            Some(LobbyId::from_raw(42))
        );
        assert_eq!(lobby_in(["game.exe"]), None);
        assert_eq!(lobby_in(["+connect_lobby"]), None);
        assert_eq!(lobby_in(["+connect_lobby", "soon"]), None);
    }

    /// cargo test -- --ignored steam
    #[test]
    #[ignore = "needs a running Steam client"]
    fn steam_creates_and_leaves_a_friends_lobby() {
        let steam = Steam::init().expect("Steam should be running");
        let push = queue(&steam.events);
        steam
            .client
            .matchmaking()
            .create_lobby(LobbyType::FriendsOnly, 2, move |r| {
                push(Event::LobbyCreated(r.ok()))
            });
        let deadline = std::time::Instant::now() + std::time::Duration::from_secs(15);
        let lobby = loop {
            steam.client.run_callbacks();
            let created = steam
                .events
                .lock()
                .unwrap()
                .drain(..)
                .find_map(|e| match e {
                    Event::LobbyCreated(lobby) => Some(lobby),
                    _ => None,
                });
            if let Some(lobby) = created {
                break lobby.expect("Steam should create the lobby");
            }
            assert!(
                std::time::Instant::now() < deadline,
                "no LobbyCreated from Steam"
            );
            std::thread::sleep(std::time::Duration::from_millis(50));
        };
        let me = steam.client.user().steam_id();
        let matchmaking = steam.client.matchmaking();
        assert_eq!(matchmaking.lobby_owner(lobby), me);
        assert_eq!(matchmaking.lobby_members(lobby), vec![me]);
        matchmaking.leave_lobby(lobby);
    }
}
