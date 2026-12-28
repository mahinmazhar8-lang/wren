fn main() {
    // The interface may only call plugin commands that are declared here and allowed in capabilities/.
    tauri_build::try_build(tauri_build::Attributes::new().plugin(
        "wren",
        tauri_build::InlinedPlugin::new()
            .commands(&["save_file", "share_file", "open_file", "starter", "bars", "awake", "say", "hush", "listen", "listen_stop", "read_photo", "ads_start", "ads_show", "ads_privacy", "ads_card", "ads_place"])
            .default_permission(tauri_build::DefaultPermissionRule::AllowAllCommands),
    ))
    .expect("app configuration");
}
