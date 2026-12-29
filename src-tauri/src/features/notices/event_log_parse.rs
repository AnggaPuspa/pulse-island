use super::model::NoticeEvent;

pub fn build_xpath(user_sid: Option<&str>) -> String {
    let ids = "(EventID=3052 or EventID=3053 or EventID=3055)";
    if let Some(sid) = user_sid.filter(|s| !s.is_empty() && !s.contains('\'')) {
        format!("*[System[{ids} and Security[@UserID='{sid}']]]")
    } else {
        format!("*[System[{ids}]]")
    }
}

pub fn parse_event_xml(xml: &str) -> Option<NoticeEvent> {
    let event_id = extract_event_id(xml)?;
    match event_id {
        3052 => parse_tracking_id(xml).map(NoticeEvent::Delivered),
        3053 => {
            if is_toast_type(xml) {
                parse_tracking_id(xml).map(NoticeEvent::Delivered)
            } else {
                None
            }
        }
        3055 => parse_tracking_id(xml).map(NoticeEvent::Cleared),
        _ => None,
    }
}

fn extract_event_id(xml: &str) -> Option<u32> {
    let start = xml.find("<EventID")?;
    let after_open = xml[start..].find('>')? + start + 1;
    let end = xml[after_open..].find("</EventID>")? + after_open;
    xml[after_open..end].trim().parse::<u32>().ok()
}

fn is_toast_type(xml: &str) -> bool {
    extract_data_field(xml, "NotificationType")
        .map(|val| val.eq_ignore_ascii_case("toast"))
        .unwrap_or(false)
}

fn parse_tracking_id(xml: &str) -> Option<u32> {
    let raw = extract_data_field(xml, "TrackingId")
        .or_else(|| extract_data_field(xml, "NotificationTrackingId"))?;
    let trimmed = raw.trim();
    if let Ok(unsigned) = trimmed.parse::<u32>() {
        return Some(unsigned);
    }
    trimmed.parse::<i32>().ok().map(|s| s as u32)
}

fn extract_data_field<'a>(xml: &'a str, name: &str) -> Option<&'a str> {
    let needle = format!("Name=\"{name}\"");
    let needle_alt = format!("Name='{name}'");
    let pos = xml.find(&needle).or_else(|| xml.find(&needle_alt))?;
    let after_open = xml[pos..].find('>')? + pos + 1;
    let end = xml[after_open..].find("</Data>")? + after_open;
    Some(xml[after_open..end].trim())
}

#[cfg(test)]
mod tests {
    use super::{build_xpath, parse_event_xml, NoticeEvent};

    #[test]
    fn builds_user_scoped_xpath_for_toast_event_ids() {
        let q = build_xpath(Some("S-1-5-21-1000"));
        assert!(q.contains("EventID=3052"));
        assert!(q.contains("EventID=3053"));
        assert!(q.contains("EventID=3055"));
        assert!(q.contains("Security[@UserID='S-1-5-21-1000']"));
        assert!(!build_xpath(Some("bad'quote")).contains("UserID"));
    }

    #[test]
    fn parses_signed_and_unsigned_tracking_ids() {
        let delivered = r#"<Event><System><EventID>3052</EventID></System><EventData><Data Name="TrackingId">42</Data></EventData></Event>"#;
        assert_eq!(parse_event_xml(delivered), Some(NoticeEvent::Delivered(42)));

        let signed = r#"<Event><System><EventID>3053</EventID></System><EventData><Data Name="NotificationType">toast</Data><Data Name="NotificationTrackingId">-1</Data></EventData></Event>"#;
        assert_eq!(parse_event_xml(signed), Some(NoticeEvent::Delivered(u32::MAX)));

        let badge = r#"<Event><System><EventID>3053</EventID></System><EventData><Data Name="NotificationType">badge</Data><Data Name="TrackingId">9</Data></EventData></Event>"#;
        assert_eq!(parse_event_xml(badge), None);

        let cleared = r#"<Event><System><EventID>3055</EventID></System><EventData><Data Name="TrackingId">77</Data></EventData></Event>"#;
        assert_eq!(parse_event_xml(cleared), Some(NoticeEvent::Cleared(77)));
    }
}
