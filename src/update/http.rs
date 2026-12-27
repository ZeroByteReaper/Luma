//! Synchronous WinHTTP transport, used only on the update worker thread.
use super::CheckError;
use std::{ffi::c_void, ptr, time::Instant};
use windows::{
    core::{w, HSTRING},
    Win32::Networking::WinHttp::*,
};

const MAX_BYTES: usize = 256 * 1024;

// Each session, connection and request owns exactly one WinHTTP handle.
// Locals drop in reverse order, including on error paths.
struct Handle(*mut c_void);

impl Handle {
    fn new(raw: *mut c_void) -> Result<Self, CheckError> {
        if raw.is_null() {
            Err(CheckError::Network)
        } else {
            Ok(Self(raw))
        }
    }
}

impl Drop for Handle {
    fn drop(&mut self) {
        unsafe {
            let _ = WinHttpCloseHandle(self.0);
        }
    }
}

fn check_status(code: u32) -> Result<(), CheckError> {
    match code {
        200 => Ok(()),
        404 => Err(CheckError::Unavailable),
        403 | 429 => Err(CheckError::RateLimited),
        201..=399 => Err(CheckError::Invalid),
        _ => Err(CheckError::Network),
    }
}

pub(super) fn fetch(repo: &str) -> Result<Vec<u8>, CheckError> {
    let path = HSTRING::from(format!("/repos/{repo}/releases/latest"));
    // All calls are synchronous. WinHTTP borrows the path and header buffers
    // only for the duration of the calls. The origin and TLS policy are fixed.
    let session = Handle::new(unsafe {
        WinHttpOpen(
            w!("Luma-Start"),
            WINHTTP_ACCESS_TYPE_AUTOMATIC_PROXY,
            None,
            None,
            0,
        )
    })?;
    unsafe { WinHttpSetTimeouts(session.0, 8000, 8000, 5000, 12000) }
        .map_err(|_| CheckError::Network)?;
    let connection = Handle::new(unsafe {
        WinHttpConnect(
            session.0,
            w!("api.github.com"),
            INTERNET_DEFAULT_HTTPS_PORT,
            0,
        )
    })?;
    let request = Handle::new(unsafe {
        WinHttpOpenRequest(
            connection.0,
            w!("GET"),
            &path,
            None,
            None,
            ptr::null(),
            WINHTTP_FLAG_SECURE | WINHTTP_FLAG_REFRESH,
        )
    })?;

    // Never leave the GitHub API origin or provide cookies/Windows credentials.
    let disabled =
        WINHTTP_DISABLE_REDIRECTS | WINHTTP_DISABLE_COOKIES | WINHTTP_DISABLE_AUTHENTICATION;
    let headers = w!("Accept: application/vnd.github+json\r\n");
    let mut status = 0u32;
    let mut size = size_of_val(&status) as u32;
    unsafe {
        WinHttpSetOption(
            Some(request.0),
            WINHTTP_OPTION_DISABLE_FEATURE,
            Some(&disabled.to_ne_bytes()),
        )
        .map_err(|_| CheckError::Network)?;
        WinHttpSendRequest(request.0, Some(headers.as_wide()), None, 0, 0, 0)
            .map_err(|_| CheckError::Network)?;
        WinHttpReceiveResponse(request.0, ptr::null_mut()).map_err(|_| CheckError::Network)?;
        WinHttpQueryHeaders(
            request.0,
            WINHTTP_QUERY_STATUS_CODE | WINHTTP_QUERY_FLAG_NUMBER,
            None,
            Some(ptr::addr_of_mut!(status).cast()),
            &mut size,
            ptr::null_mut(),
        )
        .map_err(|_| CheckError::Network)?;
    }
    check_status(status)?;
    read_body(|buffer| {
        let mut n = 0;
        // The stack buffer and byte count outlive this synchronous read.
        unsafe {
            WinHttpReadData(
                request.0,
                buffer.as_mut_ptr().cast(),
                buffer.len() as u32,
                &mut n,
            )
        }
        .map_err(|_| CheckError::Network)?;
        Ok(n as usize)
    })
}

fn read_body(
    mut read: impl FnMut(&mut [u8]) -> Result<usize, CheckError>,
) -> Result<Vec<u8>, CheckError> {
    let start = Instant::now();
    let mut body = Vec::new();
    let mut buffer = [0u8; 8192];
    loop {
        // WinHTTP's receive timeout applies per read. Also bound a slow drip
        // and enforce the size limit even for chunked responses.
        if start.elapsed().as_secs() >= 20 {
            return Err(CheckError::Network);
        }
        let n = read(&mut buffer)?;
        if n == 0 {
            return if body.is_empty() {
                Err(CheckError::Invalid)
            } else {
                Ok(body)
            };
        }
        if n > buffer.len() || body.len() + n > MAX_BYTES {
            return Err(CheckError::Invalid);
        }
        body.extend_from_slice(&buffer[..n]);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn distinguishes_missing_releases_from_throttling_and_redirects() {
        assert!(check_status(200).is_ok());
        assert!(matches!(check_status(404), Err(CheckError::Unavailable)));
        for code in [403, 429] {
            assert!(matches!(check_status(code), Err(CheckError::RateLimited)));
        }
        for code in [204, 206, 301, 302, 307, 308, 503] {
            assert!(check_status(code).is_err());
        }
    }

    #[test]
    fn response_limit_does_not_rely_on_content_length() {
        let mut remaining = MAX_BYTES;
        let full = read_body(|buf| {
            let n = remaining.min(buf.len());
            remaining -= n;
            Ok(n)
        });
        assert!(full.is_ok_and(|bytes| bytes.len() == MAX_BYTES));
        assert!(matches!(
            read_body(|buf| Ok(buf.len())),
            Err(CheckError::Invalid)
        ));
        assert!(matches!(read_body(|_| Ok(0)), Err(CheckError::Invalid)));
    }

    #[test]
    #[ignore = "fetches public release metadata from api.github.com"]
    fn github_release_metadata_smoke() {
        let bytes = fetch("Koimsurai/Arke").expect("Could not fetch GitHub release metadata");
        let release: serde_json::Value = serde_json::from_slice(&bytes).unwrap();
        assert!(release["tag_name"].is_string());
        assert_eq!(release["draft"], false);
        assert_eq!(release["prerelease"], false);
    }
}
