use std::sync::{Mutex, OnceLock};

struct CachedCover {
    title: String,
    artist: String,
    cover_data_url: Option<String>,
}

fn cache() -> &'static Mutex<Option<CachedCover>> {
    static CACHE: OnceLock<Mutex<Option<CachedCover>>> = OnceLock::new();
    CACHE.get_or_init(|| Mutex::new(None))
}

pub fn cover_for_track(title: &str, artist: &str, read_cover: impl FnOnce() -> Option<String>) -> Option<String> {
    let mut cached = cache().lock().expect("cover cache");
    if let Some(current) = cached.as_ref() {
        if current.title == title && current.artist == artist && current.cover_data_url.is_some() {
            return current.cover_data_url.clone();
        }
    }
    let cover_data_url = read_cover();
    *cached = Some(CachedCover {
        title: title.to_string(),
        artist: artist.to_string(),
        cover_data_url: cover_data_url.clone(),
    });
    cover_data_url
}
