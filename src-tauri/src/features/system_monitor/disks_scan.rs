#[derive(Clone)]
pub(super) struct PhysicalDiskCache {
    pub index: u32,
    pub letters: Vec<String>,
    pub used_bytes: u64,
    pub total_bytes: u64,
}

#[cfg(windows)]
pub(super) fn scan_internal_disks() -> Vec<PhysicalDiskCache> {
    use std::collections::BTreeMap;
    use windows::core::HSTRING;
    use windows::Win32::Foundation::CloseHandle;
    use windows::Win32::Storage::FileSystem::{
        CreateFileW, GetDiskFreeSpaceExW, GetDriveTypeW, GetLogicalDrives, FILE_SHARE_READ,
        FILE_SHARE_WRITE, OPEN_EXISTING,
    };
    use windows::Win32::System::IO::DeviceIoControl;

    const DRIVE_FIXED: u32 = 3;
    const IOCTL_VOLUME_GET_VOLUME_DISK_EXTENTS: u32 = 0x0056_0000;

    let mask = unsafe { GetLogicalDrives() };
    let mut by_disk: BTreeMap<u32, PhysicalDiskCache> = BTreeMap::new();
    for i in 0..26u32 {
        if (mask & (1 << i)) == 0 {
            continue;
        }
        let letter = (b'A' + i as u8) as char;
        let root = HSTRING::from(format!("{letter}:\\"));
        if unsafe { GetDriveTypeW(&root) } != DRIVE_FIXED {
            continue;
        }
        let mut free_avail = 0u64;
        let mut total = 0u64;
        let mut total_free = 0u64;
        if unsafe {
            GetDiskFreeSpaceExW(&root, Some(&mut free_avail), Some(&mut total), Some(&mut total_free))
        }
        .is_err()
        {
            continue;
        }
        let used = total.saturating_sub(total_free);
        let dev_path = HSTRING::from(format!(r"\\.\{letter}:"));
        let Ok(handle) = (unsafe {
            CreateFileW(
                &dev_path,
                0,
                FILE_SHARE_READ | FILE_SHARE_WRITE,
                None,
                OPEN_EXISTING,
                Default::default(),
                None,
            )
        }) else {
            continue;
        };
        let mut buf = [0u8; 256];
        let mut ret = 0u32;
        let ok = unsafe {
            DeviceIoControl(
                handle,
                IOCTL_VOLUME_GET_VOLUME_DISK_EXTENTS,
                None,
                0,
                Some(buf.as_mut_ptr() as *mut _),
                buf.len() as u32,
                Some(&mut ret),
                None,
            )
        }
        .is_ok();
        unsafe { let _ = CloseHandle(handle); };
        if !ok || ret < 12 {
            continue;
        }
        let disk_num = u32::from_le_bytes([buf[8], buf[9], buf[10], buf[11]]);
        let entry = by_disk.entry(disk_num).or_insert_with(|| PhysicalDiskCache {
            index: disk_num,
            letters: Vec::new(),
            used_bytes: 0,
            total_bytes: 0,
        });
        entry.letters.push(format!("{letter}:"));
        entry.used_bytes = entry.used_bytes.saturating_add(used);
        entry.total_bytes = entry.total_bytes.saturating_add(total);
    }
    by_disk.into_values().collect()
}

#[cfg(not(windows))]
pub(super) fn scan_internal_disks() -> Vec<PhysicalDiskCache> {
    Vec::new()
}
