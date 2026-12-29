use super::hook_merge::{inspect_hook_status, merge_claude_settings, merge_codex_hooks, remove_our_hooks};
use super::hook_merge_tools::{
    inspect_antigravity_status, inspect_cursor_status, inspect_kiro_status,
    merge_antigravity_hooks, merge_cursor_hooks, merge_kiro_hooks,
    remove_antigravity_hooks, remove_cursor_hooks, remove_kiro_hooks,
};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::env;
use std::fs;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DetectedTool {
    pub tool: String,
    pub label: String,
    pub config_path: String,
    pub detected: bool,
    pub hook_status: String, // "not-installed" | "installed" | "needs-update" | "needs-trust" | "invalid-json"
    pub mode: String,        // "answer" | "notify"
    pub note: String,
}

pub fn resolve_hook_exe() -> PathBuf {
    if let Ok(exe) = env::current_exe() {
        if let Some(dir) = exe.parent() {
            let sibling = dir.join("pulse-island-hook.exe");
            if sibling.exists() {
                return sibling;
            }
            let res = dir.join("resources").join("pulse-island-hook.exe");
            if res.exists() {
                return res;
            }
            return sibling;
        }
    }
    PathBuf::from("pulse-island-hook.exe")
}

fn user_home() -> PathBuf {
    env::var_os("USERPROFILE").or_else(|| env::var_os("HOME")).map(PathBuf::from).unwrap_or_else(|| PathBuf::from("."))
}

pub fn tool_config_path(tool: &str) -> Option<(PathBuf, PathBuf)> {
    let home = user_home();
    match tool {
        "claude-code" => {
            let dir = env::var_os("CLAUDE_CONFIG_DIR").map(PathBuf::from).unwrap_or_else(|| home.join(".claude"));
            Some((dir.clone(), dir.join("settings.json")))
        }
        "codex" => {
            let dir = env::var_os("CODEX_HOME").map(PathBuf::from).unwrap_or_else(|| home.join(".codex"));
            Some((dir.clone(), dir.join("hooks.json")))
        }
        "cursor" => Some((home.join(".cursor"), home.join(".cursor").join("hooks.json"))),
        "kiro" => Some((home.join(".kiro"), home.join(".kiro").join("hooks").join("pulse-island.json"))),
        "antigravity" => Some((home.join(".gemini").join("config"), home.join(".gemini").join("config").join("hooks.json"))),
        _ => None,
    }
}

pub fn detect_tools(modes: &crate::features::settings::types::AgentsSettings) -> Vec<DetectedTool> {
    let exe = resolve_hook_exe().to_string_lossy().to_string();
    let home = user_home();
    let specs = [
        ("claude-code", "Claude Code", "Prompt bawaan tetap tampil; jawaban pertama yang berlaku."),
        ("codex", "Codex", "Setelah memasang, jalankan /hooks di Codex untuk mempercayai hook."),
        ("cursor", "Cursor", "Format hooks.json v1 (status sesi live)."),
        ("kiro", "Kiro", "Format hooks/pulse-island.json v1 (status sesi)."),
        ("antigravity", "Antigravity", "Global ~/.gemini/config/hooks.json (status sesi)."),
    ];
    specs
        .into_iter()
        .filter_map(|(tool, label, note)| {
            let (dir, cfg) = tool_config_path(tool)?;
            let detected = if tool == "antigravity" {
                dir.exists() || home.join(".gemini").join("antigravity").exists()
            } else {
                dir.exists()
            };
            let status = inspect_file_status(tool, &cfg, &exe);
            Some(DetectedTool {
                tool: tool.into(),
                label: label.into(),
                config_path: cfg.to_string_lossy().to_string(),
                detected,
                hook_status: status.into(),
                mode: modes.mode_for(tool),
                note: note.into(),
            })
        })
        .collect()
}

pub fn inspect_file_status(tool: &str, path: &Path, exe: &str) -> &'static str {
    let Ok(raw) = fs::read_to_string(path) else {
        return "not-installed";
    };
    if raw.trim().is_empty() {
        return "not-installed";
    }
    let Ok(val) = serde_json::from_str::<Value>(&raw) else {
        return "invalid-json";
    };
    let status = match tool {
        "cursor" => inspect_cursor_status(&val, exe),
        "kiro" => inspect_kiro_status(&val, exe),
        "antigravity" => inspect_antigravity_status(&val, exe),
        _ => inspect_hook_status(&val, exe),
    };
    if status == "installed" && tool == "codex" {
        return "needs-trust";
    }
    status
}

pub fn install_hook(tool: &str) -> Result<String, String> {
    let (_, path) = tool_config_path(tool).ok_or_else(|| format!("Tool tidak dikenali: {tool}"))?;
    let exe = resolve_hook_exe();
    if !exe.exists() {
        return Err(format!("Helper tidak ditemukan: {}", exe.display()));
    }
    let exe_str = exe.to_string_lossy().to_string();
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)
            .map_err(|e| format!("Gagal membuat folder {}: {e}", parent.display()))?;
    }
    let existing = read_json_strict(&path)?;
    backup_once(&path)?;
    let updated = match tool {
        "claude-code" => merge_claude_settings(&existing, &exe_str),
        "codex" => merge_codex_hooks(&existing, &exe_str),
        "cursor" => merge_cursor_hooks(&existing, &exe_str),
        "kiro" => merge_kiro_hooks(&existing, &exe_str),
        "antigravity" => merge_antigravity_hooks(&existing, &exe_str),
        _ => return Err(format!("Tool tidak didukung: {tool}")),
    };
    write_json_atomic(&path, &updated)?;
    Ok(path.to_string_lossy().to_string())
}

pub fn remove_hook(tool: &str) -> Result<String, String> {
    let (_, path) = tool_config_path(tool).ok_or_else(|| format!("Tool tidak dikenali: {tool}"))?;
    if !path.exists() {
        return Ok(path.to_string_lossy().to_string());
    }
    let exe_str = resolve_hook_exe().to_string_lossy().to_string();
    let existing = read_json_strict(&path)?;
    let updated = match tool {
        "cursor" => remove_cursor_hooks(&existing, &exe_str),
        "kiro" => remove_kiro_hooks(&existing, &exe_str),
        "antigravity" => remove_antigravity_hooks(&existing),
        _ => remove_our_hooks(&existing, &exe_str),
    };
    write_json_atomic(&path, &updated)?;
    Ok(path.to_string_lossy().to_string())
}

fn read_json_strict(path: &Path) -> Result<Value, String> {
    if !path.exists() {
        return Ok(json!({}));
    }
    let raw = fs::read_to_string(path).map_err(|e| format!("Gagal membaca {}: {e}", path.display()))?;
    if raw.trim().is_empty() {
        return Ok(json!({}));
    }
    serde_json::from_str::<Value>(&raw)
        .map_err(|e| format!("File {} bukan JSON valid (tidak diubah): {e}", path.display()))
}

fn backup_once(path: &Path) -> Result<(), String> {
    if !path.exists() {
        return Ok(());
    }
    let backup = PathBuf::from(format!("{}.pulseisland-backup", path.display()));
    if !backup.exists() {
        fs::copy(path, &backup).map_err(|e| format!("Gagal membuat cadangan: {e}"))?;
    }
    Ok(())
}

fn write_json_atomic(path: &Path, value: &Value) -> Result<(), String> {
    let text = serde_json::to_string_pretty(value).map_err(|e| e.to_string())?;
    let tmp = PathBuf::from(format!("{}.pulseisland-tmp", path.display()));
    fs::write(&tmp, text).map_err(|e| format!("Gagal menulis file sementara: {e}"))?;
    fs::rename(&tmp, path).map_err(|e| format!("Gagal mengganti file konfigurasi: {e}"))?;
    Ok(())
}
