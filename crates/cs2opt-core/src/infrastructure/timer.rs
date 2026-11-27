//! High-resolution system timer via `ntdll!NtSetTimerResolution`.
//! The request lives only as long as our process holds it; Windows drops it
//! automatically when the app exits, so it can never "stick".

/// 0.5 ms in 100-ns units.
pub const HALF_MS: u32 = 5_000;

#[cfg(windows)]
mod ffi {
    #[link(name = "ntdll")]
    extern "system" {
        pub fn NtSetTimerResolution(desired: u32, set: u8, current: *mut u32) -> i32;
        pub fn NtQueryTimerResolution(min: *mut u32, max: *mut u32, current: *mut u32) -> i32;
    }
}

/// Request (`enable = true`) or release the given resolution. Returns the resulting
/// current resolution in 100-ns units.
#[cfg(windows)]
pub fn set_resolution(units_100ns: u32, enable: bool) -> Result<u32, String> {
    let mut current = 0u32;
    let status = unsafe { ffi::NtSetTimerResolution(units_100ns, enable as u8, &mut current) };
    if status < 0 {
        Err(format!("NtSetTimerResolution failed: NTSTATUS 0x{:08X}", status as u32))
    } else {
        Ok(current)
    }
}

/// (min, max, current) in 100-ns units. Note: "min" is the *coarsest* (e.g. 156250).
#[cfg(windows)]
pub fn query_resolution() -> Option<(u32, u32, u32)> {
    let (mut min, mut max, mut cur) = (0u32, 0u32, 0u32);
    let status = unsafe { ffi::NtQueryTimerResolution(&mut min, &mut max, &mut cur) };
    (status >= 0).then_some((min, max, cur))
}

#[cfg(not(windows))]
pub fn set_resolution(_units_100ns: u32, _enable: bool) -> Result<u32, String> {
    Err("unsupported".into())
}

#[cfg(not(windows))]
pub fn query_resolution() -> Option<(u32, u32, u32)> {
    None
}
