fn main() {
    // Embed a custom manifest that requests UAC elevation (requireAdministrator)
    // while keeping the Common-Controls v6 dependency Tauri needs.
    let windows = tauri_build::WindowsAttributes::new().app_manifest(include_str!("app.manifest"));
    let attrs = tauri_build::Attributes::new().windows_attributes(windows);
    tauri_build::try_build(attrs).expect("failed to run tauri build script");
}
