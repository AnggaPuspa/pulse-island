use crate::app_error::{AppError, AppResult};

const SERVICE: &str = "pulse-island";
const SECOND_BRAIN_USER: &str = "second-brain-token";
const REMINDER_USER: &str = "reminder-token";

pub fn save_second_brain_token(token: &str) -> AppResult<()> {
    save_secret(SECOND_BRAIN_USER, token)
}

pub fn load_second_brain_token() -> String {
    load_secret(SECOND_BRAIN_USER).unwrap_or_else(|_| env_or_empty("SECOND_BRAIN_API_TOKEN"))
}

pub fn save_reminder_token(token: &str) -> AppResult<()> {
    save_secret(REMINDER_USER, token)
}

pub fn load_reminder_token() -> String {
    load_secret(REMINDER_USER).unwrap_or_else(|_| env_or_empty("REMINDER_API_TOKEN"))
}

fn save_secret(user: &str, token: &str) -> AppResult<()> {
    let entry = keyring::Entry::new(SERVICE, user)
        .map_err(|err| AppError::new(format!("penyimpanan kredensial tidak tersedia: {err}")))?;
    if token.trim().is_empty() {
        let _ = entry.delete_credential();
        return Ok(());
    }
    entry
        .set_password(token)
        .map_err(|err| AppError::new(format!("gagal menyimpan kredensial: {err}")))
}

fn load_secret(user: &str) -> AppResult<String> {
    let entry = keyring::Entry::new(SERVICE, user)
        .map_err(|err| AppError::new(format!("penyimpanan kredensial tidak tersedia: {err}")))?;
    entry
        .get_password()
        .map_err(|err| AppError::new(format!("kredensial belum tersimpan: {err}")))
}

fn env_or_empty(name: &str) -> String {
    std::env::var(name).unwrap_or_default()
}
