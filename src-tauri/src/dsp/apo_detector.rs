use std::fs::{self, OpenOptions};
use std::io::{ErrorKind, Write};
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
        RegQueryValueExW(hkey, value_name, None, Some(&mut data_type), None, Some(&mut size))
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

fn detect_install_and_config_paths() -> (Option<PathBuf>, Option<PathBuf>) {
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

/// Comprueba si el contenido de `config.txt` contiene una directiva `Include:` no comentada
/// que apunte a `voxboost.txt`.
pub fn is_voxboost_included_in_content(content: &str) -> bool {
    content.lines().any(|raw_line| {
        let line = raw_line.trim();
        if line.starts_with('#') || line.is_empty() {
            return false;
        }
        let lower = line.to_ascii_lowercase();
        lower.starts_with("include:") && lower.contains("voxboost.txt")
    })
}

/// Verifica la instalación de Equalizer APO y si `voxboost.txt` está incluido en `config.txt`.
pub fn detect_apo_status(voxboost_file_path: &Path) -> ApoStatus {
    let (install_path, config_dir) = detect_install_and_config_paths();
    let config_file = config_dir.map(|dir| dir.join("config.txt"));
    let installed = install_path.is_some()
        || config_file.as_ref().map(|p| p.exists()).unwrap_or(false);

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

fn append_include_line(config_file: &Path, include_line: &str) -> Result<(), std::io::Error> {
    let existing = fs::read_to_string(config_file).unwrap_or_default();
    let prefix = if existing.is_empty() || existing.ends_with('\n') {
        ""
    } else {
        "\r\n"
    };
    let mut file = OpenOptions::new()
        .create(true)
        .append(true)
        .open(config_file)?;
    write!(file, "{prefix}{include_line}\r\n")
}

/// Añade `Include: <ruta>\voxboost.txt` en el `config.txt` de Equalizer APO.
/// Si `Program Files` requiere elevación, solicita UAC con `runas` vía PowerShell.
pub fn ensure_voxboost_included(voxboost_file_path: &Path) -> Result<ApoStatus, DspError> {
    let status = detect_apo_status(voxboost_file_path);
    if !status.installed {
        return Err(DspError::ApoNotInstalled);
    }
    if status.voxboost_included {
        return Ok(status);
    }

    let config_path_str = status
        .config_path
        .clone()
        .ok_or(DspError::ConfigNotFound)?;
    let config_file = PathBuf::from(&config_path_str);
    let include_line = format!("Include: {}", voxboost_file_path.to_string_lossy());

    match append_include_line(&config_file, &include_line) {
        Ok(()) => Ok(detect_apo_status(voxboost_file_path)),
        Err(err) if err.kind() == ErrorKind::PermissionDenied => {
            let escaped_config = config_path_str.replace('\'', "''");
            let escaped_line = include_line.replace('\'', "''");
            let ps_script = format!(
                "-NoProfile -WindowStyle Hidden -Command \"Add-Content -Path '{escaped_config}' -Value '{escaped_line}' -Encoding UTF8\""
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
            // Da un breve margen para que PowerShell elevado termine de escribir.
            std::thread::sleep(std::time::Duration::from_millis(800));
            Ok(detect_apo_status(voxboost_file_path))
        }
        Err(err) => Err(DspError::Io(err)),
    }
}
