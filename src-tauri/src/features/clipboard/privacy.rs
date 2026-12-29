const SECRET_FORMATS: [&str; 4] = [
    "excludeclipboardcontentfrommonitorprocessing",
    "clipboard viewer ignore",
    "application/x-nspasteboard-concealed-type",
    "x-kde-passwordmanagerhint",
];

pub fn should_skip(format_names: &[String], history_flag: Option<u32>, cloud_flag: Option<u32>) -> bool {
    if format_names
        .iter()
        .any(|name| SECRET_FORMATS.contains(&name.to_lowercase().as_str()))
    {
        return true;
    }
    history_flag == Some(0) || cloud_flag == Some(0)
}

#[cfg(test)]
mod tests {
    use super::should_skip;

    #[test]
    fn skips_password_manager_formats() {
        let formats = vec![
            "UnicodeText".into(),
            "ExcludeClipboardContentFromMonitorProcessing".into(),
        ];
        assert!(should_skip(&formats, None, None));
    }

    #[test]
    fn keeps_ordinary_text() {
        assert!(!should_skip(&["UnicodeText".into()], Some(1), Some(1)));
    }
}
