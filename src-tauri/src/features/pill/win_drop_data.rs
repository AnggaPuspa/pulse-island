use crate::features::pill::drop_target_rules::filter_valid_paths;
use std::ffi::OsString;
use std::os::windows::ffi::OsStringExt;
use std::ptr;
use windows::core::Ref;
use windows::Win32::System::Com::{
    CoTaskMemFree, DVASPECT_CONTENT, FORMATETC, IDataObject, TYMED_HGLOBAL,
};
use windows::Win32::System::Ole::{ReleaseStgMedium, CF_HDROP};
use windows::Win32::UI::Shell::{
    DragQueryFileW, HDROP, IShellItemArray, SHCreateShellItemArrayFromDataObject, SIGDN_FILESYSPATH,
};

pub unsafe fn extract_file_paths(data_obj: &Ref<'_, IDataObject>) -> Vec<String> {
    let Some(data) = data_obj.as_ref() else {
        return Vec::new();
    };
    let hdrop_paths = unsafe { read_hdrop_paths(data) };
    if !hdrop_paths.is_empty() {
        return filter_valid_paths(hdrop_paths);
    }
    let shell_paths = unsafe { read_shell_item_paths(data) };
    filter_valid_paths(shell_paths)
}

unsafe fn read_hdrop_paths(data: &IDataObject) -> Vec<String> {
    let format = FORMATETC {
        cfFormat: CF_HDROP.0,
        ptd: ptr::null_mut(),
        dwAspect: DVASPECT_CONTENT.0,
        lindex: -1,
        tymed: TYMED_HGLOBAL.0 as u32,
    };
    let Ok(mut medium) = (unsafe { data.GetData(&format) }) else {
        return Vec::new();
    };
    let hdrop = HDROP(unsafe { medium.u.hGlobal.0 });
    let count = unsafe { DragQueryFileW(hdrop, 0xFFFF_FFFF, None) };
    let mut paths = Vec::with_capacity(count as usize);
    for index in 0..count {
        let char_count = unsafe { DragQueryFileW(hdrop, index, None) } as usize;
        let mut buffer = vec![0u16; char_count + 1];
        let written = unsafe { DragQueryFileW(hdrop, index, Some(&mut buffer)) } as usize;
        if written > 0 {
            let value = OsString::from_wide(&buffer[..written])
                .to_string_lossy()
                .into_owned();
            paths.push(value);
        }
    }
    unsafe { ReleaseStgMedium(&mut medium) };
    paths
}

unsafe fn read_shell_item_paths(data: &IDataObject) -> Vec<String> {
    let Ok(items) = (unsafe { SHCreateShellItemArrayFromDataObject::<_, IShellItemArray>(data) })
    else {
        return Vec::new();
    };
    let count = unsafe { items.GetCount() }.unwrap_or(0);
    let mut paths = Vec::with_capacity(count as usize);
    for index in 0..count {
        let Ok(item) = (unsafe { items.GetItemAt(index) }) else {
            continue;
        };
        let Ok(name) = (unsafe { item.GetDisplayName(SIGDN_FILESYSPATH) }) else {
            continue;
        };
        let value = unsafe { OsString::from_wide(name.as_wide()) }
            .to_string_lossy()
            .into_owned();
        unsafe { CoTaskMemFree(Some(name.0 as _)) };
        paths.push(value);
    }
    paths
}
