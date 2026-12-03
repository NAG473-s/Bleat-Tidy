fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-changed=art/icon.ico");
    // Embeds the icon and the name that Explorer and the Task Manager show for the exe.
    // src/icon.rs loads the same icon as resource 1 for the window and the taskbar.
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        winresource::WindowsResource::new()
            .set_icon("art/icon.ico")
            .set("FileDescription", "Bleat & Tidy")
            .set("ProductName", "Bleat & Tidy")
            .compile()
            .expect("could not embed the Windows icon");
    }
}
