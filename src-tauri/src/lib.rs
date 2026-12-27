pub mod audio;
pub mod dsp;
pub mod state;
pub mod tray;

mod commands;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![commands::get_app_version])
        .run(tauri::generate_context!())
        .expect("error al iniciar la aplicación VoxBoost");
}
