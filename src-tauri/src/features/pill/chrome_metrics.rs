pub const CAPSULE_MAX_HEIGHT_LOGICAL_PX: f64 = 56.0;
pub const NOTCH_CORNER_DIAMETER_LOGICAL_PX: f64 = 28.0;
pub const PANEL_CORNER_DIAMETER_LOGICAL_PX: f64 = 48.0;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PhysicalChromeMetrics {
    pub width: i32,
    pub height: i32,
    pub corner_px: i32,
}

pub fn compute_physical_chrome_metrics(
    width: f64,
    height: f64,
    scale: f64,
) -> PhysicalChromeMetrics {
    compute_metrics_with_compact_corner(width, height, scale, height.max(0.0))
}

pub fn compute_notch_chrome_metrics(
    width: f64,
    height: f64,
    scale: f64,
) -> PhysicalChromeMetrics {
    compute_metrics_with_compact_corner(width, height, scale, NOTCH_CORNER_DIAMETER_LOGICAL_PX)
}

fn compute_metrics_with_compact_corner(
    width: f64,
    height: f64,
    scale: f64,
    compact_corner_logical: f64,
) -> PhysicalChromeMetrics {
    let effective_scale = if scale > 0.0 && scale.is_finite() {
        scale
    } else {
        1.0
    };
    let safe_w = width.max(0.0);
    let safe_h = height.max(0.0);
    let physical_w = (safe_w * effective_scale).round() as i32;
    let physical_h = (safe_h * effective_scale).round() as i32;
    let logical_corner = if safe_h <= CAPSULE_MAX_HEIGHT_LOGICAL_PX {
        compact_corner_logical
    } else {
        PANEL_CORNER_DIAMETER_LOGICAL_PX
    };
    let raw_corner = (logical_corner * effective_scale).round() as i32;
    let corner_px = raw_corner.min(physical_w.min(physical_h)).max(0);
    PhysicalChromeMetrics {
        width: physical_w,
        height: physical_h,
        corner_px,
    }
}

#[cfg(test)]
mod tests {
    use super::{compute_notch_chrome_metrics, compute_physical_chrome_metrics, PhysicalChromeMetrics};

    #[test]
    fn computes_capsule_and_panel_at_scale_100() {
        assert_eq!(
            compute_physical_chrome_metrics(108.0, 32.0, 1.0),
            PhysicalChromeMetrics {
                width: 108,
                height: 32,
                corner_px: 32,
            }
        );
        assert_eq!(
            compute_physical_chrome_metrics(400.0, 280.0, 1.0),
            PhysicalChromeMetrics {
                width: 400,
                height: 280,
                corner_px: 48,
            }
        );
    }

    #[test]
    fn rounds_metrics_consistently_at_scale_125() {
        assert_eq!(
            compute_physical_chrome_metrics(240.0, 36.0, 1.25),
            PhysicalChromeMetrics {
                width: 300,
                height: 45,
                corner_px: 45,
            }
        );
        assert_eq!(
            compute_physical_chrome_metrics(400.0, 280.0, 1.25),
            PhysicalChromeMetrics {
                width: 500,
                height: 350,
                corner_px: 60,
            }
        );
    }

    #[test]
    fn rounds_metrics_consistently_at_scale_150() {
        assert_eq!(
            compute_physical_chrome_metrics(108.0, 32.0, 1.5),
            PhysicalChromeMetrics {
                width: 162,
                height: 48,
                corner_px: 48,
            }
        );
        assert_eq!(
            compute_physical_chrome_metrics(400.0, 280.0, 1.5),
            PhysicalChromeMetrics {
                width: 600,
                height: 420,
                corner_px: 72,
            }
        );
    }

    #[test]
    fn scales_metrics_at_scale_200() {
        assert_eq!(
            compute_physical_chrome_metrics(240.0, 36.0, 2.0),
            PhysicalChromeMetrics {
                width: 480,
                height: 72,
                corner_px: 72,
            }
        );
        assert_eq!(
            compute_physical_chrome_metrics(400.0, 280.0, 2.0),
            PhysicalChromeMetrics {
                width: 800,
                height: 560,
                corner_px: 96,
            }
        );
    }

    #[test]
    fn computes_notch_corner_diameter_across_dpi() {
        assert_eq!(compute_notch_chrome_metrics(272.0, 36.0, 1.0).corner_px, 28);
        assert_eq!(compute_notch_chrome_metrics(272.0, 36.0, 1.25).corner_px, 35);
        assert_eq!(compute_notch_chrome_metrics(272.0, 36.0, 1.5).corner_px, 42);
        assert_eq!(compute_notch_chrome_metrics(272.0, 36.0, 2.0).corner_px, 56);
        assert_eq!(compute_notch_chrome_metrics(640.0, 320.0, 1.0).corner_px, 48);
    }

    #[test]
    fn falls_back_on_invalid_scale_and_clamps_corner() {
        assert_eq!(
            compute_physical_chrome_metrics(40.0, 20.0, 0.0),
            PhysicalChromeMetrics {
                width: 40,
                height: 20,
                corner_px: 20,
            }
        );
        assert_eq!(
            compute_physical_chrome_metrics(400.0, 280.0, -1.5),
            PhysicalChromeMetrics {
                width: 400,
                height: 280,
                corner_px: 48,
            }
        );
    }
}
