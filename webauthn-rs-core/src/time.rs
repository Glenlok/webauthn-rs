#[cfg(all(target_arch = "wasm32", target_os = "unknown"))]
use crate::error::WebauthnError;
use crate::error::WebauthnResult;
use std::time::SystemTime;

#[cfg(not(all(target_arch = "wasm32", target_os = "unknown")))]
pub(crate) fn current_time() -> WebauthnResult<SystemTime> {
    Ok(SystemTime::now())
}

#[cfg(all(target_arch = "wasm32", target_os = "unknown"))]
pub(crate) fn current_time() -> WebauthnResult<SystemTime> {
    let milliseconds = js_sys::Date::now();
    if !milliseconds.is_finite() || milliseconds.abs() > 8_640_000_000_000_000.0 {
        return Err(WebauthnError::SystemTimeUnavailable);
    }

    let duration = std::time::Duration::from_millis(milliseconds.abs() as u64);
    let time = if milliseconds < 0.0 {
        SystemTime::UNIX_EPOCH.checked_sub(duration)
    } else {
        SystemTime::UNIX_EPOCH.checked_add(duration)
    };
    time.ok_or(WebauthnError::SystemTimeUnavailable)
}
