use super::model::{MemoryReading, Reading};

pub fn read_memory() -> Reading<MemoryReading> {
    #[cfg(windows)]
    unsafe {
        use windows::Win32::System::SystemInformation::{GlobalMemoryStatusEx, MEMORYSTATUSEX};
        let mut status = MEMORYSTATUSEX {
            dwLength: std::mem::size_of::<MEMORYSTATUSEX>() as u32,
            ..Default::default()
        };
        if GlobalMemoryStatusEx(&mut status).is_err() || status.ullTotalPhys == 0 {
            return Reading::unavailable("RAM tidak terbaca");
        }
        let total = status.ullTotalPhys;
        let used = total.saturating_sub(status.ullAvailPhys);
        Reading::ok(MemoryReading {
            used_bytes: used,
            total_bytes: total,
        })
    }
    #[cfg(not(windows))]
    {
        Reading::unavailable("Hanya tersedia di Windows")
    }
}
