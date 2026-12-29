use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Mutex;

pub const EDGE_MARGIN_PX: f64 = 16.0;
pub const HOME_TOLERANCE_PX: i32 = 2;

static DISPLAY_CHANGED: AtomicBool = AtomicBool::new(false);
static LAST_SIGNATURE: Mutex<String> = Mutex::new(String::new());

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ScreenBox {
    pub origin_x: i32,
    pub origin_y: i32,
    pub width: i32,
    pub height: i32,
    pub scale: f64,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PillPoint {
    pub x: i32,
    pub y: i32,
}

pub fn mark_display_changed() {
    DISPLAY_CHANGED.store(true, Ordering::SeqCst);
}

pub fn layout_changed(signature: &str) -> bool {
    let display = DISPLAY_CHANGED.swap(false, Ordering::SeqCst);
    let mut last = LAST_SIGNATURE.lock().expect("monitors");
    let changed = last.as_str() != signature;
    if changed {
        *last = signature.to_string();
    }
    display || changed
}

pub fn pill_position(
    screen: ScreenBox,
    pill_width: f64,
    pill_height: f64,
    anchor: &str,
    offset_px: i32,
) -> PillPoint {
    let scale = if screen.scale > 0.0 { screen.scale } else { 1.0 };
    let width = (pill_width * scale).round() as i32;
    let height = (pill_height * scale).round() as i32;
    let margin = (EDGE_MARGIN_PX * scale).round() as i32;
    let offset = ((offset_px.max(0) as f64) * scale).round() as i32;
    let raw_x = if anchor == "top-right" {
        screen.origin_x + screen.width - width - margin
    } else {
        screen.origin_x + (screen.width - width) / 2
    };
    let raw_y = screen.origin_y + offset;
    PillPoint {
        x: clamp_axis(raw_x, screen.origin_x, screen.width, width),
        y: clamp_axis(raw_y, screen.origin_y, screen.height, height),
    }
}

pub fn rects_overlap(
    left: i32,
    top: i32,
    width: i32,
    height: i32,
    other_left: i32,
    other_top: i32,
    other_width: i32,
    other_height: i32,
) -> bool {
    left < other_left + other_width
        && left + width > other_left
        && top < other_top + other_height
        && top + height > other_top
}

pub fn near_home(actual_x: i32, actual_y: i32, home: PillPoint) -> bool {
    (actual_x - home.x).abs() <= HOME_TOLERANCE_PX && (actual_y - home.y).abs() <= HOME_TOLERANCE_PX
}

fn clamp_axis(value: i32, origin: i32, screen_span: i32, pill_span: i32) -> i32 {
    let max = origin + screen_span - pill_span;
    value.clamp(origin, max.max(origin))
}

#[cfg(test)]
mod tests {
    use super::{near_home, pill_position, rects_overlap, PillPoint, ScreenBox};

    fn primary() -> ScreenBox {
        ScreenBox {
            origin_x: 0,
            origin_y: 0,
            width: 1920,
            height: 1080,
            scale: 1.0,
        }
    }

    #[test]
    fn centers_on_primary_with_top_offset() {
        let point = pill_position(primary(), 280.0, 48.0, "center", 10);
        assert_eq!(point, PillPoint { x: 820, y: 10 });
    }

    #[test]
    fn uses_secondary_monitor_origin() {
        let screen = ScreenBox {
            origin_x: 1920,
            origin_y: 261,
            width: 1080,
            height: 1920,
            scale: 1.0,
        };
        let point = pill_position(screen, 280.0, 48.0, "center", 10);
        assert_eq!(point, PillPoint { x: 2320, y: 271 });
    }

    #[test]
    fn places_top_right_inside_primary() {
        let point = pill_position(primary(), 280.0, 48.0, "top-right", 10);
        assert_eq!(point, PillPoint { x: 1624, y: 10 });
    }

    #[test]
    fn clamps_offset_that_would_leave_the_screen() {
        let point = pill_position(primary(), 280.0, 48.0, "center", 3000);
        assert_eq!(point, PillPoint { x: 820, y: 1032 });
    }

    #[test]
    fn scales_center_placement_for_higher_dpi() {
        let screen = ScreenBox {
            origin_x: 0,
            origin_y: 0,
            width: 2880,
            height: 1620,
            scale: 1.5,
        };
        let point = pill_position(screen, 280.0, 48.0, "center", 10);
        assert_eq!(point, PillPoint { x: 1230, y: 15 });
    }

    #[test]
    fn scales_placement_for_125_and_200_dpi() {
        let screen_125 = ScreenBox {
            origin_x: 0,
            origin_y: 0,
            width: 2400,
            height: 1350,
            scale: 1.25,
        };
        assert_eq!(
            pill_position(screen_125, 280.0, 48.0, "top-right", 10),
            PillPoint { x: 2030, y: 13 }
        );
        let screen_200 = ScreenBox {
            origin_x: 0,
            origin_y: 0,
            width: 3840,
            height: 2160,
            scale: 2.0,
        };
        assert_eq!(
            pill_position(screen_200, 280.0, 48.0, "center", 10),
            PillPoint { x: 1640, y: 20 }
        );
    }

    #[test]
    fn detects_pill_outside_every_screen() {
        assert!(!rects_overlap(820, 3000, 280, 48, 0, 0, 1920, 1080));
        assert!(rects_overlap(820, 10, 280, 48, 0, 0, 1920, 1080));
        assert!(near_home(820, 10, PillPoint { x: 820, y: 10 }));
    }
}
