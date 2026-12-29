// Wrapper around Windows PDH queries using English counter paths (safe across UI languages).

#[cfg(windows)]
use windows::core::{HSTRING, PCWSTR};
#[cfg(windows)]
use windows::Win32::System::Performance::{
    PdhAddEnglishCounterW, PdhCloseQuery, PdhCollectQueryData, PdhGetFormattedCounterArrayW,
    PdhOpenQueryW, PdhRemoveCounter, PDH_FMT, PDH_FMT_COUNTERVALUE_ITEM_W, PDH_FMT_DOUBLE,
    PDH_HCOUNTER, PDH_HQUERY,
};

#[cfg(windows)]
const ERROR_SUCCESS: u32 = 0;
#[cfg(windows)]
const PDH_MORE_DATA: u32 = 0x8000_07D2;
#[cfg(windows)]
const PDH_FMT_NOCAP100_FLAG: u32 = 0x0000_8000;

pub struct PdhCounterQuery {
    #[cfg(windows)]
    query: PDH_HQUERY,
    #[cfg(windows)]
    counter: PDH_HCOUNTER,
    #[cfg(windows)]
    primed: bool,
    #[cfg(windows)]
    is_rate: bool,
}

#[cfg(windows)]
unsafe impl Send for PdhCounterQuery {}

impl PdhCounterQuery {
    pub fn open(english_path: &str, is_rate: bool) -> Option<Self> {
        #[cfg(windows)]
        unsafe {
            let mut query = PDH_HQUERY::default();
            if PdhOpenQueryW(PCWSTR::null(), 0, &mut query) != ERROR_SUCCESS {
                return None;
            }
            let path_w = HSTRING::from(english_path);
            let mut counter = PDH_HCOUNTER::default();
            if PdhAddEnglishCounterW(query, &path_w, 0, &mut counter) != ERROR_SUCCESS {
                let _ = PdhCloseQuery(query);
                return None;
            }
            Some(Self {
                query,
                counter,
                primed: false,
                is_rate,
            })
        }
        #[cfg(not(windows))]
        {
            let _ = (english_path, is_rate);
            None
        }
    }

    pub fn reset_baseline(&mut self) {
        #[cfg(windows)]
        {
            self.primed = false;
        }
    }

    pub fn collect_array(&mut self) -> Option<Vec<(String, f64)>> {
        #[cfg(windows)]
        unsafe {
            if PdhCollectQueryData(self.query) != ERROR_SUCCESS {
                return None;
            }
            if self.is_rate && !self.primed {
                self.primed = true;
                return None;
            }
            self.primed = true;
            read_counter_array(self.counter)
        }
        #[cfg(not(windows))]
        {
            None
        }
    }
}

#[cfg(windows)]
unsafe fn read_counter_array(counter: PDH_HCOUNTER) -> Option<Vec<(String, f64)>> {
    let mut buf_size: u32 = 0;
    let mut item_count: u32 = 0;
    let fmt = PDH_FMT(PDH_FMT_DOUBLE.0 | PDH_FMT_NOCAP100_FLAG);
    let status = PdhGetFormattedCounterArrayW(counter, fmt, &mut buf_size, &mut item_count, None);
    if status != PDH_MORE_DATA || buf_size == 0 {
        return None;
    }
    let align = std::mem::align_of::<PDH_FMT_COUNTERVALUE_ITEM_W>();
    let cap_items = (buf_size as usize).div_ceil(align.max(1));
    let mut raw = vec![0usize; cap_items];
    let item_ptr = raw.as_mut_ptr() as *mut PDH_FMT_COUNTERVALUE_ITEM_W;
    let status = PdhGetFormattedCounterArrayW(
        counter,
        fmt,
        &mut buf_size,
        &mut item_count,
        Some(item_ptr),
    );
    if status != ERROR_SUCCESS {
        return None;
    }
    let slice = std::slice::from_raw_parts(item_ptr, item_count as usize);
    let mut out = Vec::with_capacity(slice.len());
    for item in slice {
        if item.FmtValue.CStatus != 0 && item.FmtValue.CStatus != 1 {
            continue;
        }
        if item.szName.0.is_null() {
            continue;
        }
        let name = item.szName.to_string().ok()?;
        let val = item.FmtValue.Anonymous.doubleValue;
        if val.is_finite() {
            out.push((name, val));
        }
    }
    Some(out)
}

impl Drop for PdhCounterQuery {
    fn drop(&mut self) {
        #[cfg(windows)]
        unsafe {
            let _ = PdhRemoveCounter(self.counter);
            let _ = PdhCloseQuery(self.query);
        }
    }
}
