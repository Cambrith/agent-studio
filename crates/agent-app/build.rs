fn main() {
    println!("cargo:rerun-if-changed=windows/agent-studio.rc");
    println!("cargo:rerun-if-changed=../../assets/icons/icon.ico");

    // Embed the app icon and version info in agent-studio.exe, so Explorer,
    // the taskbar, Start menu shortcuts and Task Manager show the mascot
    // instead of the generic Windows program icon.
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        embed_resource::compile("windows/agent-studio.rc", embed_resource::NONE)
            .manifest_required()
            .unwrap();
    }
}
