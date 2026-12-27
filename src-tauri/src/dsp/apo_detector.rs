use std::fs;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};

use serde::Serialize;
use windows::Win32::System::Registry::{
    RegCloseKey, RegOpenKeyExW, RegQueryValueExW, HKEY, HKEY_LOCAL_MACHINE, KEY_READ,
    REG_VALUE_TYPE,
};
use windows::Win32::UI::Shell::ShellExecuteW;
use windows::Win32::UI::WindowsAndMessaging::SW_SHOWNORMAL;
use windows_core::{w, HSTRING, PCWSTR};

use super::DspError;

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ApoStatus {
    pub installed: bool,
    pub install_path: Option<String>,
    pub config_path: Option<String>,
    pub voxboost_included: bool,
    pub voxboost_file_path: String,
}

fn read_reg_string(subkey: PCWSTR, value_name: PCWSTR) -> Option<String> {
    let mut hkey = HKEY::default();
    let status = unsafe { RegOpenKeyExW(HKEY_LOCAL_MACHINE, subkey, Some(0), KEY_READ, &mut hkey) };
    if status.is_err() {
        return None;
    }

    let mut data_type = REG_VALUE_TYPE::default();
    let mut size: u32 = 0;
    let query_len = unsafe {
        RegQueryValueExW(
            hkey,
            value_name,
            None,
            Some(&mut data_type),
            None,
            Some(&mut size),
        )
    };

    let result = if query_len.is_ok() && size >= 2 {
        let mut buf = vec![0u16; (size as usize) / 2];
        let query = unsafe {
            RegQueryValueExW(
                hkey,
                value_name,
                None,
                Some(&mut data_type),
                Some(buf.as_mut_ptr() as *mut u8),
                Some(&mut size),
            )
        };
        if query.is_ok() {
            while buf.last() == Some(&0) {
                buf.pop();
            }
            Some(String::from_utf16_lossy(&buf))
        } else {
            None
        }
    } else {
        None
    };

    unsafe {
        let _ = RegCloseKey(hkey);
    }
    result
}

pub fn detect_install_and_config_paths() -> (Option<PathBuf>, Option<PathBuf>) {
    let reg_install = read_reg_string(w!("SOFTWARE\\EqualizerAPO"), w!("InstallPath"));
    let reg_config = read_reg_string(w!("SOFTWARE\\EqualizerAPO"), w!("ConfigPath"));

    let mut install_path = reg_install.map(PathBuf::from);
    let mut config_path = reg_config.map(PathBuf::from);

    if install_path.is_none() {
        for candidate in [
            r"C:\Program Files\EqualizerAPO",
            r"C:\Program Files (x86)\EqualizerAPO",
        ] {
            let p = PathBuf::from(candidate);
            if p.is_dir() {
                install_path = Some(p);
                break;
            }
        }
    }

    if config_path.is_none() {
        if let Some(ref inst) = install_path {
            let candidate = inst.join("config");
            if candidate.is_dir() {
                config_path = Some(candidate);
            }
        }
    }

    (install_path, config_path)
}

/// Resuelve la ubicación de `voxboost.txt`.
/// Si Equalizer APO está instalado, lo coloca dentro de su carpeta `config/`
/// (accesible tanto para usuarios normales como para `NT AUTHORITY\LOCAL SERVICE` / `Audiosrv`).
pub fn resolve_voxboost_file_path(fallback_app_data_dir: &Path) -> PathBuf {
    let (_, config_dir) = detect_install_and_config_paths();
    if let Some(dir) = config_dir {
        if dir.is_dir() {
            return dir.join("voxboost.txt");
        }
    }
    fallback_app_data_dir.join("voxboost.txt")
}

fn is_default_negative_preamp(line: &str) -> bool {
    let lower = line.trim().to_ascii_lowercase();
    if !lower.starts_with("preamp:") {
        return false;
    }
    let val = lower["preamp:".len()..].trim();
    val == "-6 db" || val == "-6.0 db" || val == "-6db"
}

fn is_default_example_include(line: &str) -> bool {
    let lower = line.trim().to_ascii_lowercase();
    if !lower.starts_with("include:") {
        return false;
    }
    let target = lower["include:".len()..].trim();
    target == "example.txt"
}

fn is_old_voxboost_include(line: &str) -> bool {
    let lower = line.trim().to_ascii_lowercase();
    if !lower.starts_with("include:") {
        return false;
    }
    let target = lower["include:".len()..].trim();
    target.contains("voxboost.txt") && target != "voxboost.txt"
}

fn is_relative_voxboost_include(line: &str) -> bool {
    let lower = line.trim().to_ascii_lowercase();
    if !lower.starts_with("include:") {
        return false;
    }
    lower["include:".len()..].trim() == "voxboost.txt"
}

/// Comprueba si `config.txt` enlaza `Include: voxboost.txt` (relativo a `config/`)
/// y no mantiene activo el `Preamp: -6 dB` por defecto de Equalizer APO.
pub fn is_voxboost_included_in_content(content: &str) -> bool {
    let clean = content.trim_start_matches('\u{feff}');
    let mut has_relative_include = false;
    let mut has_default_preamp = false;

    for raw_line in clean.lines() {
        let line = raw_line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        if is_relative_voxboost_include(line) {
            has_relative_include = true;
        }
        if is_default_negative_preamp(line) {
            has_default_preamp = true;
        }
    }

    has_relative_include && !has_default_preamp
}

/// Genera un `config.txt` limpio en UTF-8 sin BOM con `\r\n`:
/// - Comenta `Preamp: -6 dB` e `Include: example.txt` por defecto de Equalizer APO.
/// - Elimina líneas `Include:` antiguas que apuntaban a `AppData` (inaccesibles para `LOCAL SERVICE`).
/// - Garantiza exactamente una línea `Include: voxboost.txt`.
pub fn build_updated_config_txt(existing: &str) -> String {
    let clean = existing.trim_start_matches('\u{feff}');
    let mut out = Vec::new();
    let mut has_relative = false;

    for raw_line in clean.lines() {
        let trimmed = raw_line.trim();
        if trimmed.starts_with('#') || trimmed.is_empty() {
            out.push(raw_line.trim_end().to_string());
            continue;
        }

        if is_default_negative_preamp(trimmed) {
            out.push(format!("# {trimmed} # Desactivado por VoxBoost"));
        } else if is_default_example_include(trimmed) {
            out.push(format!("# {trimmed} # Desactivado por VoxBoost"));
        } else if is_old_voxboost_include(trimmed) {
            // Reemplaza la antigua ruta absoluta en AppData por Include: voxboost.txt.
            continue;
        } else if is_relative_voxboost_include(trimmed) {
            if !has_relative {
                out.push("Include: voxboost.txt".to_string());
                has_relative = true;
            }
        } else {
            out.push(raw_line.trim_end().to_string());
        }
    }

    if !has_relative {
        out.push("Include: voxboost.txt".to_string());
    }

    let mut result = out.join("\r\n");
    result.push_str("\r\n");
    result
}

/// Verifica la instalación de Equalizer APO y si `voxboost.txt` está correctamente enlazado.
pub fn detect_apo_status(voxboost_file_path: &Path) -> ApoStatus {
    let (install_path, config_dir) = detect_install_and_config_paths();
    let config_file = config_dir.map(|dir| dir.join("config.txt"));
    let installed =
        install_path.is_some() || config_file.as_ref().map(|p| p.exists()).unwrap_or(false);

    let voxboost_included = config_file
        .as_ref()
        .and_then(|p| fs::read_to_string(p).ok())
        .map(|content| is_voxboost_included_in_content(&content))
        .unwrap_or(false);

    ApoStatus {
        installed,
        install_path: install_path.map(|p| p.to_string_lossy().to_string()),
        config_path: config_file.map(|p| p.to_string_lossy().to_string()),
        voxboost_included,
        voxboost_file_path: voxboost_file_path.to_string_lossy().to_string(),
    }
}

/// Actualiza `config.txt` de Equalizer APO con `Include: voxboost.txt` (UTF-8 sin BOM),
/// desactivando el `Preamp: -6 dB` y `example.txt` por defecto.
pub fn ensure_voxboost_included(voxboost_file_path: &Path) -> Result<ApoStatus, DspError> {
    let status = detect_apo_status(voxboost_file_path);
    if !status.installed {
        return Err(DspError::ApoNotInstalled);
    }

    let config_path_str = status
        .config_path
        .clone()
        .ok_or(DspError::ConfigNotFound)?;
    let config_file = PathBuf::from(&config_path_str);
    let existing = fs::read_to_string(&config_file).unwrap_or_default();
    let updated = build_updated_config_txt(&existing);

    if updated == existing {
        return Ok(status);
    }

    match fs::write(&config_file, updated.as_bytes()) {
        Ok(()) => Ok(detect_apo_status(voxboost_file_path)),
        Err(err) if err.kind() == ErrorKind::PermissionDenied => {
            // Fallback con elevación UAC escribiendo UTF-8 sin BOM.
            let tmp_cfg = std::env::temp_dir().join("voxboost_config_patch.txt");
            fs::write(&tmp_cfg, updated.as_bytes())?;
            let escaped_src = tmp_cfg.to_string_lossy().replace('\'', "''");
            let escaped_dst = config_path_str.replace('\'', "''");
            let ps_script = format!(
                "-NoProfile -WindowStyle Hidden -Command \"[System.IO.File]::WriteAllText('{escaped_dst}', [System.IO.File]::ReadAllText('{escaped_src}'), (New-Object System.Text.UTF8Encoding $false))\""
            );
            let verb = HSTRING::from("runas");
            let file = HSTRING::from("powershell.exe");
            let params = HSTRING::from(ps_script);

            let ret = unsafe {
                ShellExecuteW(
                    None,
                    PCWSTR(verb.as_ptr()),
                    PCWSTR(file.as_ptr()),
                    PCWSTR(params.as_ptr()),
                    None,
                    SW_SHOWNORMAL,
                )
            };
            if (ret.0 as isize) <= 32 {
                return Err(DspError::ElevationFailed);
            }
            std::thread::sleep(std::time::Duration::from_millis(800));
            let _ = fs::remove_file(&tmp_cfg);
            Ok(detect_apo_status(voxboost_file_path))
        }
        Err(err) => Err(DspError::Io(err)),
    }
}
