use base64::Engine;
use std::collections::HashMap;
use std::sync::Mutex;

const MAX_ICON_BYTES: usize = 128 * 1024;

pub struct AppIconCache {
    icons: Mutex<HashMap<String, Option<String>>>,
}

impl AppIconCache {
    pub fn new() -> Self {
        Self {
            icons: Mutex::new(HashMap::new()),
        }
    }

    pub fn get(&self, app_id: &str) -> Option<Option<String>> {
        self.icons.lock().ok()?.get(app_id).cloned()
    }

    pub fn insert(&self, app_id: String, icon_png: Option<String>) {
        if let Ok(mut map) = self.icons.lock() {
            if map.len() > 256 {
                map.clear();
            }
            map.insert(app_id, icon_png);
        }
    }
}

#[cfg(windows)]
pub fn load_app_icon_png(
    notification: &windows::UI::Notifications::UserNotification,
) -> Option<String> {
    use windows::Foundation::Size;
    use windows::Storage::Streams::DataReader;

    let display = notification.AppInfo().ok()?.DisplayInfo().ok()?;
    let logo = display.GetLogo(Size { Width: 32.0, Height: 32.0 }).ok()?;
    let stream = logo.OpenReadAsync().ok()?.join().ok()?;
    let size = stream.Size().ok()?;
    if size == 0 || size as usize > MAX_ICON_BYTES {
        return None;
    }
    let len = size as u32;
    let reader = DataReader::CreateDataReader(&stream).ok()?;
    let loaded = reader.LoadAsync(len).ok()?.join().ok()?;
    if loaded == 0 {
        return None;
    }
    let mut buf = vec![0u8; loaded as usize];
    reader.ReadBytes(&mut buf).ok()?;
    let encoded = base64::engine::general_purpose::STANDARD.encode(&buf);
    Some(format!("data:image/png;base64,{encoded}"))
}

#[cfg(not(windows))]
pub fn load_app_icon_png(_notification: &()) -> Option<String> {
    None
}
