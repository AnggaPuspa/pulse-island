use crate::features::pill::appbar_rules::effective_top_offset;
use crate::features::pill::monitor_home::{near_home, pill_position, rects_overlap, ScreenBox};
use crate::features::settings::types::AppSettings;
use tauri::WebviewWindow;

pub fn home_monitor(window: &WebviewWindow) -> Option<tauri::Monitor> {
    window
        .primary_monitor()
        .ok()
        .flatten()
        .or_else(|| window.current_monitor().ok().flatten())
        .or_else(|| {
            window
                .available_monitors()
                .ok()
                .and_then(|monitors| monitors.into_iter().next())
        })
}

pub fn screen_box(monitor: &tauri::Monitor) -> ScreenBox {
    ScreenBox {
        origin_x: monitor.position().x,
        origin_y: monitor.position().y,
        width: monitor.size().width as i32,
        height: monitor.size().height as i32,
        scale: monitor.scale_factor(),
    }
}

pub fn monitor_signature(window: &WebviewWindow) -> String {
    let Ok(mut monitors) = window.available_monitors() else {
        return String::new();
    };
    monitors.sort_by_key(|monitor| (monitor.position().x, monitor.position().y));
    monitors
        .iter()
        .map(|monitor| {
            format!(
                "{}:{}:{}x{}@{:.2}",
                monitor.position().x,
                monitor.position().y,
                monitor.size().width,
                monitor.size().height,
                monitor.scale_factor()
            )
        })
        .collect::<Vec<_>>()
        .join("|")
}

pub fn pill_visible_on_any_monitor(window: &WebviewWindow) -> bool {
    let Ok(position) = window.outer_position() else {
        return false;
    };
    let Ok(size) = window.outer_size() else {
        return false;
    };
    let Ok(monitors) = window.available_monitors() else {
        return false;
    };
    monitors.iter().any(|monitor| {
        rects_overlap(
            position.x,
            position.y,
            size.width as i32,
            size.height as i32,
            monitor.position().x,
            monitor.position().y,
            monitor.size().width as i32,
            monitor.size().height as i32,
        )
    })
}

pub fn pill_is_home(window: &WebviewWindow, settings: &AppSettings, width: f64, height: f64) -> bool {
    let Some(monitor) = home_monitor(window) else {
        return false;
    };
    let home = pill_position(
        screen_box(&monitor),
        width,
        height,
        &settings.anchor,
        effective_top_offset(&settings.island_style, settings.top_offset_px),
    );
    let Ok(position) = window.outer_position() else {
        return false;
    };
    near_home(position.x, position.y, home)
}
