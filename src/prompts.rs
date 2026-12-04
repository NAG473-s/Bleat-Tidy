//! Button prompts: small key and gamepad icons that follow the device the player touched last.
//! The icons are Kenney's "Input Prompts" (CC0), copied to assets/ui/prompts.

use crate::hud::INK;
use bevy::prelude::*;

#[derive(Resource, Clone, Copy, Default, PartialEq, Eq, Debug)]
pub enum Device {
    #[default]
    Keyboard,
    Gamepad,
}

/// What a prompt stands for. The icon depends on the device.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Glyph {
    Trick,
    Finish,
    Pause,
    Navigate,
    Confirm,
    Back,
    /// Turns the garden map to the page on the left or right.
    PageLeft,
    PageRight,
}

impl Glyph {
    /// The icon file for a device, and whether it has its own colours. The plain icons are white
    /// and get the ink colour, so they read on the light paper of the HUD.
    pub fn icon(self, device: Device) -> (&'static str, bool) {
        let (key, pad) = match self {
            Glyph::Trick => ("keyboard_space", "xbox_button_color_a"),
            Glyph::Finish => ("keyboard_enter", "xbox_button_color_y"),
            Glyph::Pause => ("keyboard_escape", "xbox_button_menu"),
            Glyph::Navigate => ("keyboard_arrows", "xbox_dpad"),
            Glyph::Confirm => ("keyboard_enter", "xbox_button_color_a"),
            Glyph::Back => ("keyboard_escape", "xbox_button_color_b"),
            Glyph::PageLeft => ("keyboard_page_up", "xbox_lb"),
            Glyph::PageRight => ("keyboard_page_down", "xbox_rb"),
        };
        match device {
            Device::Keyboard => (key, false),
            Device::Gamepad => (pad, pad.contains("color")),
        }
    }
}

#[derive(Component)]
pub struct Prompt(pub Glyph);

pub fn prompt(glyph: Glyph, size: f32) -> impl Bundle {
    (
        Prompt(glyph),
        ImageNode::default(),
        Node {
            width: px(size),
            height: px(size),
            flex_shrink: 0.,
            ..default()
        },
    )
}

/// Whatever was touched last decides the icons: any key or mouse button, or a gamepad button
/// or a pushed stick.
pub fn detect(
    keys: Res<ButtonInput<KeyCode>>,
    mouse: Res<ButtonInput<MouseButton>>,
    pads: Query<&Gamepad>,
    mut device: ResMut<Device>,
) {
    let pad = pads
        .iter()
        .any(|p| p.get_just_pressed().next().is_some() || p.left_stick().length() > 0.5);
    let keyboard =
        keys.get_just_pressed().next().is_some() || mouse.get_just_pressed().next().is_some();
    if pad {
        device.set_if_neq(Device::Gamepad);
    } else if keyboard {
        device.set_if_neq(Device::Keyboard);
    }
}

/// Gives new prompts their icon and swaps all of them when the device changes.
pub fn show(
    device: Res<Device>,
    assets: Res<AssetServer>,
    mut prompts: Query<(Ref<Prompt>, &mut ImageNode)>,
) {
    for (prompt, mut image) in &mut prompts {
        if !device.is_changed() && !prompt.is_added() {
            continue;
        }
        let (file, coloured) = prompt.0.icon(*device);
        image.image = assets.load(format!("ui/prompts/{file}.png"));
        image.color = if coloured { Color::WHITE } else { INK };
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_icon_exists_for_both_devices() {
        let folder = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("assets/ui/prompts");
        let glyphs = [
            Glyph::Trick,
            Glyph::Finish,
            Glyph::Pause,
            Glyph::Navigate,
            Glyph::Confirm,
            Glyph::Back,
        ];
        for glyph in glyphs {
            for device in [Device::Keyboard, Device::Gamepad] {
                let (file, _) = glyph.icon(device);
                assert!(
                    folder.join(format!("{file}.png")).exists(),
                    "{file}.png is missing"
                );
            }
        }
        assert_eq!(
            Glyph::Trick.icon(Device::Gamepad),
            ("xbox_button_color_a", true)
        );
        assert_eq!(
            Glyph::Pause.icon(Device::Gamepad),
            ("xbox_button_menu", false)
        );
    }
}
