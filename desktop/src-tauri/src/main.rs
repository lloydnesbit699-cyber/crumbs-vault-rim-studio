// Crumbs Vault RIM Studio — Rendered Identity Metashop
// Tauri 2.0 entry point. The HTML scaffold loads from GitHub Pages;
// this Rust shell provides the native window, file-drop, and future
// plugin hooks (export pipelines, local model caching, etc.).

fn main() {
    tauri::Builder::default()
        .plugin(tauri_plugin_shell::init())
        .plugin(tauri_plugin_fs::init())
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_opener::init())
        .invoke_handler(tauri::generate_handler![
            greet,
            get_app_info,
        ])
        .run(tauri::generate_context!())
        .expect("error while running Crumbs Vault RIM Studio");
}

/// Simple handshake so the frontend can confirm the native shell is alive.
#[tauri::command]
fn greet(name: &str) -> String {
    format!(
        "Crumbs Vault RIM Studio online — hello, {}. Rendered Identity Metashop standing by.",
        name
    )
}

/// Returns build metadata the HUD can display in its stats cluster.
#[tauri::command]
fn get_app_info() -> serde_json::Value {
    serde_json::json!(
        {
            "name": "Crumbs Vault RIM Studio",
            "version": "1.0.0",
            "identifier": "com.crumbsvault.rimstudio",
            "tagline": "Rendered Identity Metashop",
            "domains": ["Blender", "Paint", "Mesh AI", "Godot"],
            "hud": "sphere-and-circle",
            "panels": "emissive-3d"
        }
    )
}
