use super::monitor_home::ScreenBox;

pub const NOTCH_RESERVED_LOGICAL_PX: f64 = 38.0;
pub const CAPSULE_COMPACT_HEIGHT_PX: f64 = 36.0;
pub const MAX_CAPSULE_RESERVED_OFFSET_PX: i32 = 16;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct AppBarRect {
    pub left: i32,
    pub top: i32,
    pub right: i32,
    pub bottom: i32,
    pub height: i32,
}

pub fn is_notch_style(island_style: &str) -> bool {
    island_style == "notch"
}

pub fn effective_top_offset(island_style: &str, top_offset_px: i32) -> i32 {
    if is_notch_style(island_style) {
        0
    } else {
        top_offset_px.max(0)
    }
}

pub fn reserved_strip_logical_px(island_style: &str, top_offset_px: i32) -> f64 {
    if is_notch_style(island_style) {
        NOTCH_RESERVED_LOGICAL_PX
    } else {
        let offset = top_offset_px.clamp(0, MAX_CAPSULE_RESERVED_OFFSET_PX);
        let bottom_gap = offset.clamp(2, 6) as f64;
        CAPSULE_COMPACT_HEIGHT_PX + (offset as f64) + bottom_gap
    }
}

pub fn should_register_appbar(
    reserve_top_space: bool,
    fullscreen: bool,
    do_not_disturb: bool,
) -> bool {
    reserve_top_space && !fullscreen && !do_not_disturb
}

pub fn compute_appbar_rect(screen: ScreenBox, logical_height: f64) -> AppBarRect {
    let scale = if screen.scale > 0.0 && screen.scale.is_finite() {
        screen.scale
    } else {
        1.0
    };
    let height = (logical_height.max(1.0) * scale).round() as i32;
    AppBarRect {
        left: screen.origin_x,
        top: screen.origin_y,
        right: screen.origin_x + screen.width,
        bottom: screen.origin_y + height,
        height,
    }
}

#[cfg(test)]
mod tests {
    use super::{
        compute_appbar_rect, effective_top_offset, is_notch_style, reserved_strip_logical_px,
        should_register_appbar, AppBarRect,
    };
    use crate::features::pill::monitor_home::ScreenBox;

    fn screen(width: i32, height: i32, scale: f64) -> ScreenBox {
        ScreenBox {
            origin_x: 0,
            origin_y: 0,
            width,
            height,
            scale,
        }
    }

    #[test]
    fn notch_uses_zero_offset_and_38px_strip() {
        assert!(is_notch_style("notch"));
        assert!(!is_notch_style("capsule"));
        assert_eq!(effective_top_offset("notch", 12), 0);
        assert_eq!(reserved_strip_logical_px("notch", 12), 38.0);
    }

    #[test]
    fn capsule_scales_strip_with_clamped_offset() {
        assert_eq!(effective_top_offset("capsule", -4), 0);
        assert_eq!(effective_top_offset("capsule", 8), 8);
        assert_eq!(reserved_strip_logical_px("capsule", -5), 38.0);
        assert_eq!(reserved_strip_logical_px("capsule", 4), 44.0);
        assert_eq!(reserved_strip_logical_px("capsule", 8), 50.0);
        assert_eq!(reserved_strip_logical_px("capsule", 40), 58.0);
    }

    #[test]
    fn appbar_policy_disables_in_fullscreen_and_dnd() {
        assert!(should_register_appbar(true, false, false));
        assert!(!should_register_appbar(false, false, false));
        assert!(!should_register_appbar(true, true, false));
        assert!(!should_register_appbar(true, false, true));
    }

    #[test]
    fn appbar_rect_scales_for_100_125_150_200_dpi() {
        assert_eq!(
            compute_appbar_rect(screen(1920, 1080, 1.0), 38.0),
            AppBarRect { left: 0, top: 0, right: 1920, bottom: 38, height: 38 }
        );
        assert_eq!(
            compute_appbar_rect(screen(2400, 1350, 1.25), 38.0),
            AppBarRect { left: 0, top: 0, right: 2400, bottom: 48, height: 48 }
        );
        assert_eq!(
            compute_appbar_rect(screen(2880, 1620, 1.5), 38.0),
            AppBarRect { left: 0, top: 0, right: 2880, bottom: 57, height: 57 }
        );
        assert_eq!(
            compute_appbar_rect(screen(3840, 2160, 2.0), 38.0),
            AppBarRect { left: 0, top: 0, right: 3840, bottom: 76, height: 76 }
        );
    }
}
