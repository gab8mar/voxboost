use std::mem::size_of;
use std::process::Command;
use std::thread;
use std::time::Duration;

use windows::Win32::Foundation::{CloseHandle, GetLastError, ERROR_ALREADY_EXISTS, HANDLE};
use windows::Win32::System::Diagnostics::ToolHelp::{
    CreateToolhelp32Snapshot, Process32FirstW, Process32NextW, PROCESSENTRY32W, TH32CS_SNAPPROCESS,
};
use windows::Win32::System::Registry::{
    RegCloseKey, RegDeleteValueW, RegOpenKeyExW, RegQueryValueExW, RegSetValueExW, HKEY,
    HKEY_CURRENT_USER, KEY_READ, KEY_SET_VALUE, REG_SZ, REG_VALUE_TYPE,
};
use windows::Win32::System::Threading::{
    CreateMutexW, OpenMutexW, SYNCHRONIZATION_SYNCHRONIZE,
};
use windows_core::{w, HSTRING, PCWSTR};

const UI_MUTEX_NAME: &str = "Local\\VoxBoost_UI_Instance";
const WATCHER_MUTEX_NAME: &str = "Local\\VoxBoost_Watcher_Instance";
const RUN_REG_PATH: PCWSTR = w!("Software\\Microsoft\\Windows\\CurrentVersion\\Run");
const WATCHER_REG_VALUE: PCWSTR = w!("VoxBoostMediaWatcher");

/// Procesos de navegadores (para YouTube/streaming), Plex y reproductores locales.
const WATCHED_PROCESSES: &[&str] = &[
    "chrome.exe",
    "msedge.exe",
    "firefox.exe",
    "brave.exe",
    "opera.exe",
    "opera_gx.exe",
    "vivaldi.exe",
    "arc.exe",
    "waterfox.exe",
    "librewolf.exe",
    "zen.exe",
    "plex.exe",
    "plex htpc.exe",
    "plex media player.exe",
    "vlc.exe",
    "mpv.exe",
    "mpc-hc64.exe",
    "potplayermini64.exe",
];

pub struct InstanceGuard(HANDLE);

impl Drop for InstanceGuard {
    fn drop(&mut self) {
        unsafe {
            let _ = CloseHandle(self.0);
        }
    }
}

/// Determina si el nombre de ejecutable corresponde a un navegador, Plex o reproductor vigilado.
pub fn is_watched_process(name: &str) -> bool {
    let lower = name.trim().to_ascii_lowercase();
    WATCHED_PROCESSES.iter().any(|&target| lower == target)
}

fn try_acquire_named_mutex(name: &str) -> Option<InstanceGuard> {
    let wide = HSTRING::from(name);
    let handle = unsafe { CreateMutexW(None, false, PCWSTR(wide.as_ptr())) }.ok()?;
    let last_err = unsafe { GetLastError() };
    if last_err == ERROR_ALREADY_EXISTS {
        unsafe {
            let _ = CloseHandle(handle);
        }
        None
    } else {
        Some(InstanceGuard(handle))
    }
}

fn is_named_mutex_present(name: &str) -> bool {
    let wide = HSTRING::from(name);
    match unsafe { OpenMutexW(SYNCHRONIZATION_SYNCHRONIZE, false, PCWSTR(wide.as_ptr())) } {
        Ok(handle) => {
            unsafe {
                let _ = CloseHandle(handle);
            }
            true
        }
        Err(_) => false,
    }
}

/// Adquiere el bloqueo de instancia única para la ventana principal/System Tray de VoxBoost.
pub fn try_acquire_ui_instance_guard() -> Option<InstanceGuard> {
    try_acquire_named_mutex(UI_MUTEX_NAME)
}

/// Comprueba si ya existe una instancia UI de VoxBoost ejecutándose.
pub fn is_ui_running() -> bool {
    is_named_mutex_present(UI_MUTEX_NAME)
}

/// Verifica si el auto-inicio del watcher ligero (`--watcher`) está activo en el Registro.
pub fn is_media_watcher_enabled() -> bool {
    let mut hkey = HKEY::default();
    if unsafe { RegOpenKeyExW(HKEY_CURRENT_USER, RUN_REG_PATH, Some(0), KEY_READ, &mut hkey) }
        .is_err()
    {
        return false;
    }

    let mut data_type = REG_VALUE_TYPE::default();
    let mut size: u32 = 0;
    let exists = unsafe {
        RegQueryValueExW(
            hkey,
            WATCHER_REG_VALUE,
            None,
            Some(&mut data_type),
            None,
            Some(&mut size),
        )
    }
    .is_ok()
        && size > 0;

    unsafe {
        let _ = RegCloseKey(hkey);
    }
    exists
}

/// Activa o desactiva el watcher ligero (`HKCU\...\Run\VoxBoostMediaWatcher`).
/// Al activarlo, lo lanza inmediatamente en segundo plano (~2 MB RAM, sin WebView2).
pub fn set_media_watcher_enabled(enabled: bool) -> Result<(), String> {
    let mut hkey = HKEY::default();
    let status = unsafe {
        RegOpenKeyExW(
            HKEY_CURRENT_USER,
            RUN_REG_PATH,
            Some(0),
            KEY_READ | KEY_SET_VALUE,
            &mut hkey,
        )
    };
    if status.is_err() {
        return Err("No se pudo abrir la clave de inicio en el Registro de Windows.".to_string());
    }

    let result = if enabled {
        let exe = std::env::current_exe()
            .map_err(|e| format!("No se pudo obtener la ruta del ejecutable: {e}"))?;
        let cmd_str = format!("\"{}\" --watcher", exe.to_string_lossy());
        let wide: Vec<u16> = cmd_str.encode_utf16().chain(std::iter::once(0)).collect();
        let bytes = unsafe {
            std::slice::from_raw_parts(wide.as_ptr() as *const u8, wide.len() * size_of::<u16>())
        };
        let set_status =
            unsafe { RegSetValueExW(hkey, WATCHER_REG_VALUE, Some(0), REG_SZ, Some(bytes)) };
        if set_status.is_err() {
            Err("No se pudo escribir VoxBoostMediaWatcher en el Registro.".to_string())
        } else {
            // Lanza el watcher inmediatamente si no está corriendo aún.
            if !is_named_mutex_present(WATCHER_MUTEX_NAME) {
                let _ = Command::new(&exe).arg("--watcher").spawn();
            }
            Ok(())
        }
    } else {
        // Ignora error si el valor ya no existía.
        unsafe {
            let _ = RegDeleteValueW(hkey, WATCHER_REG_VALUE);
        }
        Ok(())
    };

    unsafe {
        let _ = RegCloseKey(hkey);
    }
    result
}

fn is_any_watched_process_running() -> bool {
    let snapshot = match unsafe { CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0) } {
        Ok(h) => h,
        Err(_) => return false,
    };

    let mut entry = PROCESSENTRY32W {
        dwSize: size_of::<PROCESSENTRY32W>() as u32,
        ..Default::default()
    };

    let mut found = false;
    if unsafe { Process32FirstW(snapshot, &mut entry) }.is_ok() {
        loop {
            let len = entry
                .szExeFile
                .iter()
                .position(|&c| c == 0)
                .unwrap_or(entry.szExeFile.len());
            let exe_name = String::from_utf16_lossy(&entry.szExeFile[..len]);
            if is_watched_process(&exe_name) {
                found = true;
                break;
            }
            if unsafe { Process32NextW(snapshot, &mut entry) }.is_err() {
                break;
            }
        }
    }

    unsafe {
        let _ = CloseHandle(snapshot);
    }
    found
}

/// Bucle ultraligero ejecutado con `voxboost.exe --watcher`.
/// No inicializa Tauri ni WebView2 (~2 MB RAM).
pub fn run_watcher_loop() {
    let Some(_guard) = try_acquire_named_mutex(WATCHER_MUTEX_NAME) else {
        return;
    };

    let mut was_media_active = false;
    let mut tick: u64 = 0;

    loop {
        if tick % 3 == 0 && !is_media_watcher_enabled() {
            return;
        }

        let media_active = is_any_watched_process_running();

        // Lanza la UI cuando aparece un navegador/Plex (transición false -> true)
        // y VoxBoost UI aún no está abierto.
        if media_active && !was_media_active && !is_ui_running() {
            if let Ok(exe) = std::env::current_exe() {
                let _ = Command::new(exe).spawn();
            }
        }

        was_media_active = media_active;
        tick = tick.wrapping_add(1);
        thread::sleep(Duration::from_secs(4));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn recognizes_browsers_plex_and_players() {
        assert!(is_watched_process("chrome.exe"));
        assert!(is_watched_process("CHROME.EXE"));
        assert!(is_watched_process("msedge.exe"));
        assert!(is_watched_process("Plex.exe"));
        assert!(is_watched_process("Plex HTPC.exe"));
        assert!(is_watched_process("brave.exe"));
        assert!(is_watched_process("vlc.exe"));
    }

    #[test]
    fn ignores_unrelated_system_processes() {
        assert!(!is_watched_process("explorer.exe"));
        assert!(!is_watched_process("svchost.exe"));
        assert!(!is_watched_process("notepad.exe"));
        assert!(!is_watched_process("voxboost.exe"));
    }
}
