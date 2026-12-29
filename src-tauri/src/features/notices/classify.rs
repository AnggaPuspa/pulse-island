// Classifies incoming notices into call, message, or general for Dynamic Island presentation.

const CALL_NEGATIVE_MARKERS: &[&str] = &[
    "missed",
    "tak terjawab",
    "tidak terjawab",
    "ended",
    "berakhir",
    "declined",
    "ditolak",
    "canceled",
    "cancelled",
    "dibatalkan",
    "voicemail",
];

const CALL_POSITIVE_MARKERS: &[&str] = &[
    "incoming call",
    "incoming voice",
    "incoming video",
    "voice call",
    "video call",
    "group call",
    "is calling",
    "calling you",
    "panggilan masuk",
    "panggilan suara",
    "panggilan video",
    "panggilan grup",
    "sedang menelepon",
    "menelepon anda",
    "meneleponmu",
    "ringing",
    "berdering",
];

const MESSAGE_APP_MARKERS: &[&str] = &[
    "whatsapp",
    "telegram",
    "discord",
    "slack",
    "teams",
    "messenger",
    "line",
    "signal",
    "viber",
    "instagram",
    "wechat",
    "zalo",
    "yourphone",
    "phone link",
    "outlook",
    "mail",
    "thunderbird",
];

pub fn classify_notice_kind(app_id: &str, app_name: &str, title: &str, body: &str) -> String {
    let text = format!("{title} {body}").to_lowercase();
    let negative = CALL_NEGATIVE_MARKERS.iter().any(|m| text.contains(m));
    let positive = CALL_POSITIVE_MARKERS.iter().any(|m| text.contains(m));
    if positive && !negative {
        return "call".into();
    }
    let app = format!("{app_id} {app_name}").to_lowercase();
    if MESSAGE_APP_MARKERS.iter().any(|m| app.contains(m)) {
        return "message".into();
    }
    "general".into()
}

#[cfg(test)]
mod tests {
    use super::classify_notice_kind;

    #[test]
    fn detects_incoming_calls_in_english_and_indonesian() {
        assert_eq!(
            classify_notice_kind("5319275A.WhatsAppDesktop", "WhatsApp", "Budi", "Incoming voice call"),
            "call"
        );
        assert_eq!(
            classify_notice_kind("5319275A.WhatsAppDesktop", "WhatsApp", "Sari", "Panggilan video masuk"),
            "call"
        );
        assert_eq!(
            classify_notice_kind("com.squirrel.Discord.Discord", "Discord", "Alex", "is calling you"),
            "call"
        );
        assert_eq!(
            classify_notice_kind("Telegram.TelegramDesktop", "Telegram", "Rina", "Sedang menelepon Anda"),
            "call"
        );
    }

    #[test]
    fn rejects_missed_ended_and_declined_calls() {
        assert_eq!(
            classify_notice_kind("5319275A.WhatsAppDesktop", "WhatsApp", "Budi", "Missed voice call"),
            "message"
        );
        assert_eq!(
            classify_notice_kind("5319275A.WhatsAppDesktop", "WhatsApp", "Sari", "Panggilan video tak terjawab"),
            "message"
        );
        assert_eq!(
            classify_notice_kind("com.squirrel.Discord.Discord", "Discord", "Alex", "Voice call ended"),
            "message"
        );
        assert_eq!(
            classify_notice_kind("5319275A.WhatsAppDesktop", "WhatsApp", "Budi", "Panggilan ditolak"),
            "message"
        );
    }

    #[test]
    fn classifies_messages_and_general_notices() {
        assert_eq!(
            classify_notice_kind("5319275A.WhatsAppDesktop", "WhatsApp", "Budi", "Lagi di mana?"),
            "message"
        );
        assert_eq!(
            classify_notice_kind("Microsoft.Windows.Explorer", "Explorer", "USB", "Device ready"),
            "general"
        );
    }
}
