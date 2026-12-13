use crate::errors::AppResult;

#[cfg(windows)]
pub fn is_process_running(process_name: &str) -> AppResult<bool> {
    use windows::Win32::System::ProcessStatus::{EnumProcesses, K32GetModuleBaseNameW};
    use windows::Win32::Foundation::CloseHandle;
    use windows::Win32::System::Threading::{OpenProcess, PROCESS_QUERY_INFORMATION, PROCESS_VM_READ};

    let mut process_ids = [0u32; 1024];
    let mut bytes_returned = 0u32;
    unsafe {
        EnumProcesses(
            process_ids.as_mut_ptr(),
            std::mem::size_of_val(&process_ids) as u32,
            &mut bytes_returned,
        )
        .map_err(|e| crate::errors::AppError::Unsupported(e.to_string()))?;
    }
    let count = bytes_returned as usize / std::mem::size_of::<u32>();
    for pid in process_ids[..count].iter().copied() {
        if pid == 0 {
            continue;
        }
        unsafe {
            if let Ok(handle) = OpenProcess(PROCESS_QUERY_INFORMATION | PROCESS_VM_READ, false, pid) {
                let mut name = [0u16; 260];
                let len = K32GetModuleBaseNameW(handle, None, &mut name);
                let _ = CloseHandle(handle);
                if len > 0 {
                    let found = String::from_utf16_lossy(&name[..len as usize]);
                    if found.eq_ignore_ascii_case(process_name) {
                        return Ok(true);
                    }
                }
            }
        }
    }
    Ok(false)
}

#[cfg(not(windows))]
pub fn is_process_running(_process_name: &str) -> AppResult<bool> {
    Ok(false)
}
