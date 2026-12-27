use std::ffi::c_void;
use std::fs;
use std::sync::Mutex;

use serde::Serialize;
use windows::Win32::Networking::WinHttp::{
    WinHttpCloseHandle, WinHttpConnect, WinHttpOpen, WinHttpOpenRequest, WinHttpQueryDataAvailable,
    WinHttpQueryHeaders, WinHttpReadData, WinHttpReceiveResponse, WinHttpSendRequest,
    WinHttpSetTimeouts, WINHTTP_ACCESS_TYPE_AUTOMATIC_PROXY, WINHTTP_FLAG_SECURE,
    WINHTTP_QUERY_FLAG_NUMBER, WINHTTP_QUERY_STATUS_CODE,
};
use windows::Win32::UI::Shell::ShellExecuteW;
use windows::Win32::UI::WindowsAndMessaging::SW_SHOWNORMAL;
use windows_core::{w, HSTRING, PCWSTR};

const LATEST_RELEASE_API: &str = "https://api.github.com/repos/gab8mar/voxboost/releases/latest";

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateInfo {
    pub current_version: String,
    pub latest_version: String,
    pub release_url: String,
    pub download_url: Option<String>,
    pub notes: String,
}

pub struct SharedUpdateState(pub Mutex<Option<UpdateInfo>>);

struct WinHttpGuard(*mut c_void);

impl Drop for WinHttpGuard {
    fn drop(&mut self) {
        if !self.0.is_null() {
            unsafe {
                let _ = WinHttpCloseHandle(self.0);
            }
        }
    }
}

fn parse_version_tuple(raw: &str) -> Option<(u64, u64, u64)> {
    let trimmed = raw.trim().trim_start_matches(['v', 'V']);
    let core = trimmed.split(['-', '+']).next()?;
    let mut parts = core.split('.');
    let major = parts.next()?.parse::<u64>().ok()?;
    let minor = parts.next().unwrap_or("0").parse::<u64>().ok()?;
    let patch = parts.next().unwrap_or("0").parse::<u64>().ok()?;
    Some((major, minor, patch))
}

/// Compara versiones semánticas tolerando prefijo `v` (por ejemplo `"1.0.0"` vs `"v1.1.0"`).
pub fn is_newer_version(current: &str, latest: &str) -> bool {
    match (parse_version_tuple(current), parse_version_tuple(latest)) {
        (Some(cur), Some(lat)) => lat > cur,
        _ => false,
    }
}

/// Descompone una URL `http(s)://host[:port]/path` sin buffers inseguros.
fn parse_url(url: &str) -> Option<(bool, String, u16, String)> {
    let (is_https, rest) = if let Some(r) = url.strip_prefix("https://") {
        (true, r)
    } else if let Some(r) = url.strip_prefix("http://") {
        (false, r)
    } else {
        return None;
    };

    let (authority, path) = match rest.find('/') {
        Some(idx) => (&rest[..idx], rest[idx..].to_string()),
        None => (rest, "/".to_string()),
    };

    let (host, port) = match authority.rsplit_once(':') {
        Some((h, p)) => {
            if let Ok(port_num) = p.parse::<u16>() {
                (h.to_string(), port_num)
            } else {
                (authority.to_string(), if is_https { 443 } else { 80 })
            }
        }
        None => (authority.to_string(), if is_https { 443 } else { 80 }),
    };

    Some((is_https, host, port, path))
}

/// Ejecuta un GET usando WinHTTP nativo de Windows.
/// Ante cualquier fallo de red, DNS o timeout devuelve `None` silenciosamente.
fn http_get_bytes(url: &str, timeout_ms: i32) -> Option<Vec<u8>> {
    let (is_https, host, port, path) = parse_url(url)?;

    let session = unsafe {
        WinHttpOpen(
            w!("VoxBoost/1.1"),
            WINHTTP_ACCESS_TYPE_AUTOMATIC_PROXY,
            PCWSTR::null(),
            PCWSTR::null(),
            0,
        )
    };
    if session.is_null() {
        return None;
    }
    let _session_guard = WinHttpGuard(session);

    let _ = unsafe { WinHttpSetTimeouts(session, timeout_ms, timeout_ms, timeout_ms, timeout_ms) };

    let host_w = HSTRING::from(host);
    let conn = unsafe { WinHttpConnect(session, PCWSTR(host_w.as_ptr()), port, 0) };
    if conn.is_null() {
        return None;
    }
    let _conn_guard = WinHttpGuard(conn);

    let path_w = HSTRING::from(path);
    let flags = if is_https { WINHTTP_FLAG_SECURE } else { Default::default() };
    let req = unsafe {
        WinHttpOpenRequest(
            conn,
            w!("GET"),
            PCWSTR(path_w.as_ptr()),
            PCWSTR::null(),
            PCWSTR::null(),
            std::ptr::null(),
            flags,
        )
    };
    if req.is_null() {
        return None;
    }
    let _req_guard = WinHttpGuard(req);

    unsafe {
        WinHttpSendRequest(req, None, None, 0, 0, 0).ok()?;
        WinHttpReceiveResponse(req, std::ptr::null_mut()).ok()?;
    }

    let mut status_code: u32 = 0;
    let mut status_size: u32 = std::mem::size_of::<u32>() as u32;
    unsafe {
        WinHttpQueryHeaders(
            req,
            WINHTTP_QUERY_STATUS_CODE | WINHTTP_QUERY_FLAG_NUMBER,
            PCWSTR::null(),
            Some(&mut status_code as *mut u32 as *mut c_void),
            &mut status_size,
            std::ptr::null_mut(),
        )
        .ok()?;
    }
    if status_code != 200 {
        return None;
    }

    let mut body = Vec::new();
    loop {
        let mut available: u32 = 0;
        if unsafe { WinHttpQueryDataAvailable(req, &mut available) }.is_err() {
            return None;
        }
        if available == 0 {
            break;
        }
        let mut chunk = vec![0u8; available as usize];
        let mut read: u32 = 0;
        if unsafe {
            WinHttpReadData(
                req,
                chunk.as_mut_ptr() as *mut c_void,
                available,
                &mut read,
            )
        }
        .is_err()
        {
            return None;
        }
        if read == 0 {
            break;
        }
        chunk.truncate(read as usize);
        body.extend_from_slice(&chunk);
    }

    Some(body)
}

/// Consulta la última versión en GitHub Releases (timeout corto de 4s).
/// Totalmente opcional y seguro sin conexión a internet.
pub fn check_for_update() -> Option<UpdateInfo> {
    let bytes = http_get_bytes(LATEST_RELEASE_API, 4_000)?;
    let json: serde_json::Value = serde_json::from_slice(&bytes).ok()?;

    let tag_name = json.get("tag_name")?.as_str()?;
    let current = env!("CARGO_PKG_VERSION").to_string();
    if !is_newer_version(&current, tag_name) {
        return None;
    }

    let latest = tag_name.trim_start_matches(['v', 'V']).to_string();
    let release_url = json
        .get("html_url")
        .and_then(|v| v.as_str())
        .unwrap_or("https://github.com/gab8mar/voxboost/releases/latest")
        .to_string();

    let download_url = json
        .get("assets")
        .and_then(|v| v.as_array())
        .and_then(|assets| {
            assets.iter().find_map(|asset| {
                let name = asset.get("name")?.as_str()?.to_ascii_lowercase();
                if name.ends_with(".exe") {
                    asset
                        .get("browser_download_url")
                        .and_then(|u| u.as_str())
                        .map(|s| s.to_string())
                } else {
                    None
                }
            })
        });

    let notes = json
        .get("body")
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .to_string();

    Some(UpdateInfo {
        current_version: current,
        latest_version: latest,
        release_url,
        download_url,
        notes,
    })
}

fn open_shell_target(target: &str) -> Result<(), String> {
    let verb = HSTRING::from("open");
    let target_w = HSTRING::from(target);
    let ret = unsafe {
        ShellExecuteW(
            None,
            PCWSTR(verb.as_ptr()),
            PCWSTR(target_w.as_ptr()),
            None,
            None,
            SW_SHOWNORMAL,
        )
    };
    if (ret.0 as isize) <= 32 {
        Err(format!("No se pudo abrir '{target}'"))
    } else {
        Ok(())
    }
}

/// Descarga y ejecuta el instalador `.exe`. Si devuelve `Ok(true)`, el instalador se lanzó
/// correctamente y conviene cerrar la app actual. Si no hay URL directa o falla la descarga,
/// abre la página de Releases en el navegador y devuelve `Ok(false)`.
pub fn download_and_launch_installer(info: &UpdateInfo) -> Result<bool, String> {
    if let Some(ref url) = info.download_url {
        if let Some(bytes) = http_get_bytes(url, 30_000) {
            let dest = std::env::temp_dir().join(format!("VoxBoost_{}_setup.exe", info.latest_version));
            if fs::write(&dest, &bytes).is_ok() {
                open_shell_target(&dest.to_string_lossy())?;
                return Ok(true);
            }
        }
    }

    open_shell_target(&info.release_url)?;
    Ok(false)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn compares_semver_with_and_without_v_prefix() {
        assert!(is_newer_version("1.0.0", "v1.1.0"));
        assert!(is_newer_version("1.0.0", "1.0.1"));
        assert!(is_newer_version("v1.0.9", "v2.0.0"));
        assert!(!is_newer_version("1.1.0", "v1.1.0"));
        assert!(!is_newer_version("1.2.0", "v1.1.9"));
        assert!(!is_newer_version("1.0.0", "invalid"));
    }

    #[test]
    fn parses_https_url_components() {
        let parsed = parse_url("https://api.github.com/repos/gab8mar/voxboost/releases/latest");
        assert_eq!(
            parsed,
            Some((
                true,
                "api.github.com".to_string(),
                443,
                "/repos/gab8mar/voxboost/releases/latest".to_string()
            ))
        );
    }
}
