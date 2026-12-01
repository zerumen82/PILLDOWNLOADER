fn main() {
    let attrs = tauri_build::Attributes::new().app_manifest(
        tauri_build::AppManifest::new().commands(&[
            "download",
            "preview",
            "playlist_entries",
            "cancel_download",
            "pick_folder",
            "log",
            "version",
            "platform",
        ]),
    );
    tauri_build::try_build(attrs).expect("build failed");
}
