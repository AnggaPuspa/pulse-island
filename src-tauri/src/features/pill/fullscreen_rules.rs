// Pure fullscreen classification separating maximized, borderless, exclusive, and background fullscreen.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ScreenContext {
    Desktop,
    Maximized,
    BorderlessFullscreen,
    ExclusiveFullscreen,
    BackgroundFullscreen,
}

pub fn classify_foreground(
    exclusive: bool,
    covers_monitor: bool,
    has_caption: bool,
    is_maximized: bool,
) -> ScreenContext {
    if exclusive {
        return ScreenContext::ExclusiveFullscreen;
    }
    if covers_monitor && !has_caption {
        return ScreenContext::BorderlessFullscreen;
    }
    if is_maximized {
        return ScreenContext::Maximized;
    }
    if covers_monitor {
        return ScreenContext::BorderlessFullscreen;
    }
    ScreenContext::Desktop
}

pub fn should_hide_pill(context: ScreenContext) -> bool {
    matches!(
        context,
        ScreenContext::ExclusiveFullscreen
            | ScreenContext::BorderlessFullscreen
            | ScreenContext::BackgroundFullscreen
    )
}

#[cfg(test)]
mod tests {
    use super::{classify_foreground, should_hide_pill, ScreenContext};

    #[test]
    fn distinguishes_maximized_from_fullscreen() {
        assert_eq!(classify_foreground(false, true, true, true), ScreenContext::Maximized);
        assert!(!should_hide_pill(ScreenContext::Maximized));
        assert!(!should_hide_pill(ScreenContext::Desktop));
    }

    #[test]
    fn hides_for_exclusive_borderless_and_background_fullscreen() {
        assert_eq!(classify_foreground(true, false, true, false), ScreenContext::ExclusiveFullscreen);
        assert_eq!(classify_foreground(false, true, false, false), ScreenContext::BorderlessFullscreen);
        assert_eq!(classify_foreground(false, true, false, true), ScreenContext::BorderlessFullscreen);
        assert_eq!(classify_foreground(false, true, true, false), ScreenContext::BorderlessFullscreen);
        assert!(should_hide_pill(ScreenContext::ExclusiveFullscreen));
        assert!(should_hide_pill(ScreenContext::BorderlessFullscreen));
        assert!(should_hide_pill(ScreenContext::BackgroundFullscreen));
    }

    #[test]
    fn keeps_visible_for_normal_desktop_window() {
        assert_eq!(classify_foreground(false, false, true, false), ScreenContext::Desktop);
        assert_eq!(classify_foreground(false, false, false, false), ScreenContext::Desktop);
    }
}
