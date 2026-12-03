use bevy::{ecs::system::NonSendMarker, prelude::*, window::PrimaryWindow, winit::WINIT_WINDOWS};
use winit::{
    platform::windows::{IconExtWindows, WindowExtWindows},
    window::Icon,
};

/// build.rs embeds art/icon.ico into the exe under this resource id.
const ICON_RESOURCE: u16 = 1;

/// Shows the exe's icon in the title bar and the taskbar, which winit leaves blank.
/// Runs every frame until the window exists, then does nothing.
pub fn set_window_icon(
    _main_thread: NonSendMarker,
    window: Single<Entity, With<PrimaryWindow>>,
    mut done: Local<bool>,
) {
    if *done {
        return;
    }
    WINIT_WINDOWS.with_borrow(|windows| {
        let Some(winit_window) = windows.get_window(*window) else {
            return;
        };
        winit_window.set_window_icon(Icon::from_resource(ICON_RESOURCE, None).ok());
        winit_window.set_taskbar_icon(Icon::from_resource(ICON_RESOURCE, None).ok());
        *done = true;
    });
}
