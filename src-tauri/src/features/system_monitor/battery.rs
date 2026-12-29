use super::model::{BatteryReading, Reading};

pub fn read_battery() -> Reading<BatteryReading> {
    #[cfg(windows)]
    unsafe {
        use windows::Win32::System::Power::{GetSystemPowerStatus, SYSTEM_POWER_STATUS};
        let mut status = SYSTEM_POWER_STATUS::default();
        if GetSystemPowerStatus(&mut status).is_err() {
            return Reading::unavailable("Status daya tidak terbaca");
        }
        // 128 = no system battery, 255 = unknown percent
        if (status.BatteryFlag & 128) != 0 || status.BatteryLifePercent == 255 {
            return Reading::off();
        }
        let charging = status.ACLineStatus == 1;
        let minutes_left = if !charging && status.BatteryLifeTime != u32::MAX {
            Some(status.BatteryLifeTime / 60)
        } else {
            None
        };
        Reading::ok(BatteryReading {
            percent: status.BatteryLifePercent.min(100),
            charging,
            minutes_left,
        })
    }
    #[cfg(not(windows))]
    {
        Reading::off()
    }
}
