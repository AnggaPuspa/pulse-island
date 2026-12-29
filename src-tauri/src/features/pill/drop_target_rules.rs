use serde::Serialize;

pub const NATIVE_SHELF_DRAG_EVENT: &str = "native-shelf-drag";

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct NativeShelfDragPayload {
    pub kind: &'static str,
    pub paths: Vec<String>,
}

impl NativeShelfDragPayload {
    pub fn enter(paths: Vec<String>) -> Self {
        Self { kind: "enter", paths }
    }

    pub fn over() -> Self {
        Self {
            kind: "over",
            paths: Vec::new(),
        }
    }

    pub fn leave() -> Self {
        Self {
            kind: "leave",
            paths: Vec::new(),
        }
    }

    pub fn drop(paths: Vec<String>) -> Self {
        Self { kind: "drop", paths }
    }
}

pub fn needs_drop_target_class(class_name: &str) -> bool {
    matches!(
        class_name,
        "Chrome_WidgetWin_1" | "Chrome_RenderWidgetHostHWND" | "Chrome_WidgetWin_0"
    )
}

pub fn filter_valid_paths(paths: Vec<String>) -> Vec<String> {
    let mut result = Vec::with_capacity(paths.len());
    for raw in paths {
        let trimmed = raw.trim();
        if trimmed.is_empty() {
            continue;
        }
        if !result.iter().any(|existing: &String| existing == trimmed) {
            result.push(trimmed.to_string());
        }
    }
    result
}

#[cfg(test)]
mod tests {
    use super::{filter_valid_paths, needs_drop_target_class};

    #[test]
    fn matches_webview2_child_classes_only() {
        assert!(needs_drop_target_class("Chrome_WidgetWin_1"));
        assert!(needs_drop_target_class("Chrome_RenderWidgetHostHWND"));
        assert!(needs_drop_target_class("Chrome_WidgetWin_0"));
        assert!(!needs_drop_target_class("Intermediate D3D Window"));
        assert!(!needs_drop_target_class("WRY_WEBVIEW"));
        assert!(!needs_drop_target_class("Tauri Window"));
    }

    #[test]
    fn filters_empty_whitespace_and_duplicate_paths() {
        let input = vec![
            "".to_string(),
            "   ".to_string(),
            r"C:\docs\report.pdf".to_string(),
            r"  C:\bin\sample.dll  ".to_string(),
            r"C:\docs\report.pdf".to_string(),
            r"C:\bin\sample.dll".to_string(),
        ];
        assert_eq!(
            filter_valid_paths(input),
            vec![
                r"C:\docs\report.pdf".to_string(),
                r"C:\bin\sample.dll".to_string(),
            ]
        );
    }
}
