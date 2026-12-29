const POSITIVE_KEYWORDS: &[&str] = &[
    "verification code", "security code", "one-time password", "one time password",
    "one-time code", "login code", "auth code", "kode verifikasi", "kode keamanan",
    "kode otp", "kode masuk", "kode login", "passcode", "verify", "verifikasi",
    "otp", "2fa", "mfa", "kode", "code",
];

const REJECT_CONTEXT: &[&str] = &[
    "order", "pesanan", "invoice", "tagihan", "receipt", "struk",
    "total", "harga", "price", "bayar", "paid", "transfer",
    "resi", "tracking", "awb", "nomor telepon", "phone", "telp", "wa",
];

pub fn extract_otp(title: &str, body: &str) -> Option<String> {
    let combined = format!("{title} {body}");
    let lower = combined.to_lowercase();
    if !POSITIVE_KEYWORDS.iter().any(|kw| contains_word(&lower, kw)) {
        return None;
    }
    let cleaned = strip_urls(&combined);
    let tokens = tokenize_with_pos(&cleaned);
    let mut best: Option<(usize, String)> = None;
    let kw_positions = keyword_positions(&cleaned.to_lowercase());
    for (pos, raw_token) in tokens {
        let token = raw_token.trim_matches(|c: char| !c.is_ascii_alphanumeric() && c != '-');
        let Some(code) = normalize_candidate(token) else {
            continue;
        };
        if has_reject_neighbor(&cleaned.to_lowercase(), pos, raw_token.len()) {
            continue;
        }
        let dist = kw_positions
            .iter()
            .map(|kw_pos| pos.abs_diff(*kw_pos))
            .min()
            .unwrap_or(usize::MAX);
        if dist > 48 {
            continue;
        }
        if best.as_ref().map(|(d, _)| dist < *d).unwrap_or(true) {
            best = Some((dist, code));
        }
    }
    best.map(|(_, code)| code)
}

fn normalize_candidate(token: &str) -> Option<String> {
    if token.is_empty() {
        return None;
    }
    // Reject obvious dates like 2026-12-29 or 12-31
    if token.contains('-') {
        let parts: Vec<&str> = token.split('-').collect();
        if parts.len() == 2 && parts.iter().all(|p| p.len() == 3 && p.chars().all(|c| c.is_ascii_digit())) {
            return Some(format!("{}{}", parts[0], parts[1]));
        }
        return None;
    }
    if token.len() < 4 || token.len() > 8 {
        return None;
    }
    let digits = token.chars().filter(|c| c.is_ascii_digit()).count();
    let all_digits = digits == token.len();
    if all_digits {
        // Avoid bare calendar years like 2025, 2026, 2027 without a stronger 6+ digit shape
        if token.len() == 4 && (token.starts_with("19") || token.starts_with("20")) {
            return None;
        }
        return Some(token.to_string());
    }
    // Alphanumeric short code: must be uppercase/digits and include at least 2 digits
    let upper_alnum = token.chars().all(|c| c.is_ascii_uppercase() || c.is_ascii_digit());
    if upper_alnum && digits >= 2 && token.len() >= 5 {
        return Some(token.to_string());
    }
    None
}

fn strip_urls(input: &str) -> String {
    input
        .split_whitespace()
        .map(|part| {
            let l = part.to_lowercase();
            if l.starts_with("http://") || l.starts_with("https://") || l.contains("://") || l.starts_with("www.") {
                " ".repeat(part.len())
            } else {
                part.to_string()
            }
        })
        .collect::<Vec<_>>()
        .join(" ")
}

fn tokenize_with_pos(text: &str) -> Vec<(usize, &str)> {
    let mut out = Vec::new();
    let mut start = None;
    for (idx, ch) in text.char_indices() {
        if ch.is_whitespace() || matches!(ch, ':' | ',' | ';' | '(' | ')' | '[' | ']' | '.' | '/' | '!' | '?') {
            if let Some(s) = start.take() {
                out.push((s, &text[s..idx]));
            }
        } else if start.is_none() {
            start = Some(idx);
        }
    }
    if let Some(s) = start {
        out.push((s, &text[s..]));
    }
    out
}

fn keyword_positions(lower: &str) -> Vec<usize> {
    let mut positions = Vec::new();
    for kw in POSITIVE_KEYWORDS {
        let mut from = 0;
        while let Some(rel) = lower[from..].find(kw) {
            let abs = from + rel;
            let end = abs + kw.len();
            if is_word_boundary(lower, abs, end) {
                positions.push(end);
            }
            from = abs + kw.len();
        }
    }
    positions
}

fn has_reject_neighbor(lower: &str, pos: usize, len: usize) -> bool {
    let win_start = pos.saturating_sub(14);
    let win_end = (pos + len + 4).min(lower.len());
    let before = lower.get(win_start..pos).unwrap_or("");
    let around = lower.get(win_start..win_end).unwrap_or("");
    if before.contains("rp") || before.contains('$') || before.contains('€') || before.contains('£') {
        return true;
    }
    // Reject if immediately followed by ':' (like 14:30) or '/' (like 29/12)
    if let Some(after) = lower.get(pos + len..(pos + len + 1).min(lower.len())) {
        if after == ":" && len == 2 {
            return true;
        }
    }
    REJECT_CONTEXT.iter().any(|bad| {
        contains_word(before, bad) || (before.ends_with('#') && *bad == "order") || contains_word(around, "nomor pesanan")
    })
}

fn contains_word(haystack: &str, needle: &str) -> bool {
    let mut from = 0;
    while let Some(rel) = haystack[from..].find(needle) {
        let abs = from + rel;
        let end = abs + needle.len();
        if is_word_boundary(haystack, abs, end) {
            return true;
        }
        from = abs + needle.len();
    }
    false
}

fn is_word_boundary(text: &str, start: usize, end: usize) -> bool {
    let prev_ok = text[..start].chars().next_back().map(|c| !c.is_ascii_alphanumeric()).unwrap_or(true);
    let next_ok = text[end..].chars().next().map(|c| !c.is_ascii_alphanumeric()).unwrap_or(true);
    prev_ok && next_ok
}

#[cfg(test)]
mod tests {
    use super::extract_otp;

    #[test]
    fn detects_standard_english_and_indonesian_codes() {
        assert_eq!(extract_otp("GitHub", "Your verification code is 482910.").as_deref(), Some("482910"));
        assert_eq!(extract_otp("Bank", "Kode OTP Anda: 913045. Jangan bagikan.").as_deref(), Some("913045"));
        assert_eq!(extract_otp("Steam", "Use code 123-456 to sign in").as_deref(), Some("123456"));
        assert_eq!(extract_otp("App", "Security code: A7K92M").as_deref(), Some("A7K92M"));
    }

    #[test]
    fn rejects_prices_orders_dates_urls_and_plain_numbers() {
        assert_eq!(extract_otp("Shop", "Total pesanan Rp 125000 berhasil dibayar"), None);
        assert_eq!(extract_otp("Shop", "Your order #998811 has shipped"), None);
        assert_eq!(extract_otp("News", "Release scheduled for 2026-12-29"), None);
        assert_eq!(extract_otp("Docs", "See https://example.com/123456 for verification code"), None);
        assert_eq!(extract_otp("Chat", "Ketemu jam 14:30 di lantai 1234 ya"), None);
        assert_eq!(extract_otp("Mail", "Invoice 445566 total USD 5000"), None);
        assert_eq!(extract_otp("Year", "Verification code policy updated 2026"), None);
    }
}
