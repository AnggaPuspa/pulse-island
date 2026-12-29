// Hardware temperature helpers: D3DKMTQueryAdapterInfo (best effort) and IOCTL SSD temp.
use std::collections::HashMap;

#[cfg(windows)]
pub(super) fn read_gpu_temp_d3dkmt(luid_str: &str) -> Option<f32> {
    use windows::core::s;
    use windows::Win32::Foundation::LUID;
    use windows::Win32::System::LibraryLoader::{GetModuleHandleA, GetProcAddress, LoadLibraryA};

    let (high, low) = parse_luid_parts(luid_str)?;
    let luid = LUID { LowPart: low, HighPart: high as i32 };

    #[repr(C)]
    struct OpenAdapterFromLuid { adapter_luid: LUID, h_adapter: u32 }
    #[repr(C)]
    struct QueryAdapterInfo { h_adapter: u32, kind: u32, data: *mut core::ffi::c_void, data_size: u32 }
    #[repr(C)]
    struct CloseAdapter { h_adapter: u32 }
    type OpenFn = unsafe extern "system" fn(*mut OpenAdapterFromLuid) -> i32;
    type QueryFn = unsafe extern "system" fn(*const QueryAdapterInfo) -> i32;
    type CloseFn = unsafe extern "system" fn(*const CloseAdapter) -> i32;

    const KMTQAITYPE_ADAPTERPERFDATA: u32 = 62;
    unsafe {
        let gdi = GetModuleHandleA(s!("gdi32.dll"))
            .or_else(|_| LoadLibraryA(s!("gdi32.dll")))
            .ok()?;
        let open_fn: OpenFn = std::mem::transmute(GetProcAddress(gdi, s!("D3DKMTOpenAdapterFromLuid"))?);
        let query_fn: QueryFn = std::mem::transmute(GetProcAddress(gdi, s!("D3DKMTQueryAdapterInfo"))?);
        let close_fn: CloseFn = std::mem::transmute(GetProcAddress(gdi, s!("D3DKMTCloseAdapter"))?);

        let mut open = OpenAdapterFromLuid { adapter_luid: luid, h_adapter: 0 };
        if open_fn(&mut open) != 0 || open.h_adapter == 0 {
            return None;
        }
        let mut perf_buf = [0u8; 64];
        let q = QueryAdapterInfo {
            h_adapter: open.h_adapter,
            kind: KMTQAITYPE_ADAPTERPERFDATA,
            data: perf_buf.as_mut_ptr() as *mut _,
            data_size: 48,
        };
        let status = query_fn(&q);
        let _ = close_fn(&CloseAdapter { h_adapter: open.h_adapter });
        if status != 0 {
            return None;
        }
        let tenths_c = u32::from_le_bytes([perf_buf[32], perf_buf[33], perf_buf[34], perf_buf[35]]);
        let c = (tenths_c as f32) / 10.0;
        (15.0..=115.0).contains(&c).then_some(c)
    }
}

#[cfg(not(windows))]
pub(super) fn read_gpu_temp_d3dkmt(_luid_str: &str) -> Option<f32> {
    None
}

#[cfg(windows)]
fn parse_luid_parts(luid: &str) -> Option<(u32, u32)> {
    let (h, l) = luid.split_once('_')?;
    let hv = u32::from_str_radix(h.trim_start_matches("0x"), 16).ok()?;
    let lv = u32::from_str_radix(l.trim_start_matches("0x"), 16).ok()?;
    Some((hv, lv))
}

#[cfg(windows)]
pub(super) fn read_ssd_temps(indices: &[u32]) -> HashMap<u32, f32> {
    use windows::core::HSTRING;
    use windows::Win32::Foundation::CloseHandle;
    use windows::Win32::Storage::FileSystem::{CreateFileW, FILE_SHARE_READ, FILE_SHARE_WRITE, OPEN_EXISTING};
    use windows::Win32::System::IO::DeviceIoControl;

    const IOCTL_STORAGE_QUERY_PROPERTY: u32 = 0x002D_1400;
    let mut result = HashMap::new();
    for &idx in indices {
        let path = HSTRING::from(format!(r"\\.\PhysicalDrive{idx}"));
        let Ok(handle) = (unsafe {
            CreateFileW(&path, 0, FILE_SHARE_READ | FILE_SHARE_WRITE, None, OPEN_EXISTING, Default::default(), None)
        }) else {
            continue;
        };
        let query = [49u32, 0u32, 0u32];
        let mut out = [0u8; 128];
        let mut ret = 0u32;
        let ok = unsafe {
            DeviceIoControl(
                handle,
                IOCTL_STORAGE_QUERY_PROPERTY,
                Some(query.as_ptr() as *const _),
                12,
                Some(out.as_mut_ptr() as *mut _),
                out.len() as u32,
                Some(&mut ret),
                None,
            )
        }
        .is_ok();
        unsafe { let _ = CloseHandle(handle); };
        if ok && ret >= 28 {
            let temp = i16::from_le_bytes([out[26], out[27]]) as f32;
            if (10.0..=100.0).contains(&temp) {
                result.insert(idx, temp);
            }
        }
    }
    result
}

#[cfg(not(windows))]
pub(super) fn read_ssd_temps(_indices: &[u32]) -> HashMap<u32, f32> {
    HashMap::new()
}
