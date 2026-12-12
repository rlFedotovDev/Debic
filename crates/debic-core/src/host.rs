use crate::DebicError;

/// Return the `ID` value from `/etc/os-release`, when available.
///
/// The C++ helper is read-only and is used here as a deliberately small native
/// integration example. This is not a full distribution-identification API.
pub fn distribution_id() -> Result<Option<String>, DebicError> {
    #[cfg(target_os = "linux")]
    {
        let mut buffer = [0 as std::os::raw::c_char; 128];
        let found = unsafe { debic_cpp_distribution_id(buffer.as_mut_ptr(), buffer.len()) };
        if found != 1 {
            return Ok(None);
        }

        let bytes: Vec<u8> = buffer
            .iter()
            .take_while(|byte| **byte != 0)
            .map(|byte| *byte as u8)
            .collect();
        return Ok(Some(String::from_utf8_lossy(&bytes).into_owned()));
    }

    #[cfg(not(target_os = "linux"))]
    {
        Err(DebicError::NativeHelperUnavailable("Linux host detector"))
    }
}

#[cfg(target_os = "linux")]
extern "C" {
    fn debic_cpp_distribution_id(output: *mut std::os::raw::c_char, capacity: usize) -> std::os::raw::c_int;
}
