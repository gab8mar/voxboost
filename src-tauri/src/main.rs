#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

fn main() {
    // Modo watcher ultraligero: no inicia Tauri ni WebView2 (~2 MB RAM).
    if std::env::args().any(|arg| arg == "--watcher") {
        voxboost_lib::watcher::run_watcher_loop();
        return;
    }

    // Evita abrir instancias duplicadas de la UI/System Tray.
    let Some(_instance_guard) = voxboost_lib::watcher::try_acquire_ui_instance_guard() else {
        return;
    };

    voxboost_lib::run()
}
