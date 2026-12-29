use super::model::{NetworkReading, Reading};
use std::collections::VecDeque;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

const HISTORY_LEN: usize = 60;
const MAX_SAMPLE_GAP: Duration = Duration::from_secs(10);

static IF_DIRTY: AtomicBool = AtomicBool::new(true);

pub struct NetworkProvider {
    last_totals: Option<(u64, u64, Instant)>,
    down_history: VecDeque<u64>,
    up_history: VecDeque<u64>,
    #[cfg(windows)]
    notify_handle: Option<windows::Win32::Foundation::HANDLE>,
}

#[cfg(windows)]
unsafe impl Send for NetworkProvider {}

impl NetworkProvider {
    pub fn new() -> Self {
        Self {
            last_totals: None,
            down_history: VecDeque::with_capacity(HISTORY_LEN),
            up_history: VecDeque::with_capacity(HISTORY_LEN),
            #[cfg(windows)]
            notify_handle: None,
        }
    }

    pub fn release(&mut self) {
        self.last_totals = None;
        #[cfg(windows)]
        if let Some(handle) = self.notify_handle.take() {
            unsafe {
                let _ = windows::Win32::NetworkManagement::IpHelper::CancelMibChangeNotify2(handle);
            }
        }
    }

    pub fn reset_baseline(&mut self) {
        self.last_totals = None;
        IF_DIRTY.store(true, Ordering::SeqCst);
    }

    pub fn read(&mut self) -> Reading<NetworkReading> {
        #[cfg(windows)]
        self.ensure_notify();
        let Some((rx, tx)) = read_physical_bytes() else {
            return Reading::unavailable("Adapter jaringan tidak terbaca");
        };
        let now = Instant::now();
        let (down_bps, up_bps) = match self.last_totals {
            Some((prev_rx, prev_tx, prev_at))
                if !IF_DIRTY.swap(false, Ordering::SeqCst)
                    && now.duration_since(prev_at) <= MAX_SAMPLE_GAP
                    && rx >= prev_rx
                    && tx >= prev_tx =>
            {
                let dt = now.duration_since(prev_at).as_secs_f64().max(0.05);
                (((rx - prev_rx) as f64 / dt) as u64, ((tx - prev_tx) as f64 / dt) as u64)
            }
            _ => {
                IF_DIRTY.store(false, Ordering::SeqCst);
                self.last_totals = Some((rx, tx, now));
                return Reading::unavailable("Jaringan sedang menyiapkan baseline");
            }
        };
        self.last_totals = Some((rx, tx, now));
        push_ring(&mut self.down_history, down_bps);
        push_ring(&mut self.up_history, up_bps);
        Reading::ok(NetworkReading {
            down_bps,
            up_bps,
            down_history: self.down_history.iter().copied().collect(),
            up_history: self.up_history.iter().copied().collect(),
        })
    }

    #[cfg(windows)]
    fn ensure_notify(&mut self) {
        use windows::Win32::Foundation::HANDLE;
        use windows::Win32::NetworkManagement::IpHelper::{
            NotifyIpInterfaceChange, MIB_IPINTERFACE_ROW, MIB_NOTIFICATION_TYPE,
        };
        use windows::Win32::Networking::WinSock::AF_UNSPEC;
        if self.notify_handle.is_some() {
            return;
        }
        unsafe extern "system" fn on_change(
            _ctx: *const core::ffi::c_void,
            _row: *const MIB_IPINTERFACE_ROW,
            _kind: MIB_NOTIFICATION_TYPE,
        ) {
            IF_DIRTY.store(true, Ordering::SeqCst);
        }
        let mut handle = HANDLE::default();
        if unsafe { NotifyIpInterfaceChange(AF_UNSPEC, Some(on_change), None, false, &mut handle) }
            .is_ok()
        {
            self.notify_handle = Some(handle);
        }
    }
}

impl Drop for NetworkProvider {
    fn drop(&mut self) {
        self.release();
    }
}

fn push_ring(ring: &mut VecDeque<u64>, value: u64) {
    if ring.len() == HISTORY_LEN {
        ring.pop_front();
    }
    ring.push_back(value);
}

#[cfg(windows)]
fn read_physical_bytes() -> Option<(u64, u64)> {
    use windows::Win32::NetworkManagement::IpHelper::{FreeMibTable, GetIfTable2, MIB_IF_TABLE2};
    use windows::Win32::NetworkManagement::Ndis::IfOperStatusUp;
    unsafe {
        let mut table_ptr: *mut MIB_IF_TABLE2 = std::ptr::null_mut();
        if GetIfTable2(&mut table_ptr).is_err() || table_ptr.is_null() {
            return None;
        }
        let table = &*table_ptr;
        let rows = std::slice::from_raw_parts(table.Table.as_ptr(), table.NumEntries as usize);
        let mut rx = 0u64;
        let mut tx = 0u64;
        for row in rows {
            if row.OperStatus != IfOperStatusUp || row.PhysicalAddressLength == 0 {
                continue;
            }
            if row.Type == 24 || row.Type == 131 {
                continue;
            }
            let desc = wide_buf_to_string(&row.Description).to_ascii_lowercase();
            if is_virtual_adapter(&desc) {
                continue;
            }
            rx = rx.saturating_add(row.InOctets);
            tx = tx.saturating_add(row.OutOctets);
        }
        FreeMibTable(table_ptr as *const _);
        Some((rx, tx))
    }
}

#[cfg(windows)]
fn is_virtual_adapter(desc: &str) -> bool {
    ["loopback", "hyper-v", "vethernet", "wintun", "tap-", "vmware", "virtualbox", "filter", "npcap", "teredo", "isatap"]
        .iter()
        .any(|needle| desc.contains(needle))
}

#[cfg(windows)]
fn wide_buf_to_string(buf: &[u16]) -> String {
    let end = buf.iter().position(|c| *c == 0).unwrap_or(buf.len());
    String::from_utf16_lossy(&buf[..end])
}

#[cfg(not(windows))]
fn read_physical_bytes() -> Option<(u64, u64)> {
    None
}
