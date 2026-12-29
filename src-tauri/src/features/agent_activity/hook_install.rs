use super::hook_io::{backup_once, read_json_strict, write_json_atomic};
use super::hook_merge::{inspect_hook_status, merge_claude_settings, merge_codex_hooks, remove_our_hooks};
use super::hook_merge_grok::{inspect_grok_status, merge_grok_hooks, remove_grok_hooks};
use super::hook_merge_tools::{
    inspect_antigravity_status, inspect_cursor_status, inspect_kiro_status,
    merge_antigravity_hooks, merge_cursor_hooks, merge_kiro_hooks,
    remove_antigravity_hooks, remove_cursor_hooks, remove_kiro_hooks,
};
use super::wsl;
use serde::{Deserialize, Serialize};
use serde_json::Value;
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
            if sibling.exists() { return sibling; }
            let res = dir.join("resources").join("pulse-island-hook.exe");
            if res.exists() { return res; }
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
        other => wsl::tool_paths_under(&home, other),
    }
}

pub fn detect_tools(modes: &crate::features::settings::types::AgentsSettings) -> Vec<DetectedTool> {
    let exe = resolve_hook_exe().to_string_lossy().to_string();
    let wsl_exe = wsl::win_path_to_wsl(&exe);
    let home = user_home();
    let specs = [
        ("claude-code", "Claude Code", "Prompt bawaan tetap tampil; jawaban pertama yang berlaku."),
        ("codex", "Codex", "Setelah memasang, jalankan /hooks di Codex untuk mempercayai hook."),
        ("cursor", "Cursor", "Format hooks.json v1 (status sesi live)."),
        ("kiro", "Kiro", "Format hooks/pulse-island.json v1 (status sesi)."),
        ("grok", "Grok Build / CLI", "Global ~/.grok/hooks/pulse-island.json (jalankan /hooks-trust jika diminta)."),
        ("antigravity", "Antigravity", "Global ~/.gemini/config/hooks.json (status sesi)."),
    ];
    specs
        .into_iter()
        .filter_map(|(tool, label, base_note)| {
            let (dir, cfg) = tool_config_path(tool)?;
            let win_detected = if tool == "antigravity" {
                dir.exists() || home.join(".gemini").join("antigravity").exists()
            } else {
                dir.exists()
            };
            let wsl_targets = wsl::wsl_tool_targets(tool);
            let detected = win_detected || !wsl_targets.is_empty();
            let mut status = inspect_file_status(tool, &cfg, &exe);
            let mut note = base_note.to_string();
            if !wsl_targets.is_empty() {
                if status == "installed" || status == "needs-trust" {
                    let out_of_sync = wsl_targets
                        .iter()
                        .any(|(_, _, wc)| matches!(inspect_file_status(tool, wc, &wsl_exe), "not-installed" | "needs-update"));
                    if out_of_sync {
                        status = "needs-update";
                    }
                }
                let distros: Vec<&str> = wsl_targets.iter().map(|(d, _, _)| d.as_str()).collect();
                note = format!("{base_note} (termasuk WSL: {})", distros.join(", "));
            }
            Some(DetectedTool {
                tool: tool.into(),
                label: label.into(),
                config_path: cfg.to_string_lossy().to_string(),
                detected,
                hook_status: status.into(),
                mode: modes.mode_for(tool),
                note,
            })
        })
        .collect()
}

pub fn inspect_file_status(tool: &str, path: &Path, exe: &str) -> &'static str {
    let Ok(raw) = fs::read_to_string(path) else { return "not-installed" };
    if raw.trim().is_empty() { return "not-installed"; }
    let Ok(val) = serde_json::from_str::<Value>(&raw) else { return "invalid-json" };
    let status = match tool {
        "cursor" => inspect_cursor_status(&val, exe),
        "kiro" => inspect_kiro_status(&val, exe),
        "grok" => inspect_grok_status(&val, exe),
        "antigravity" => inspect_antigravity_status(&val, exe),
        _ => inspect_hook_status(&val, exe),
    };
    if status == "installed" && tool == "codex" { "needs-trust" } else { status }
}

pub fn install_hook(tool: &str) -> Result<String, String> {
    let (_, path) = tool_config_path(tool).ok_or_else(|| format!("Tool tidak dikenali: {tool}"))?;
    let exe = resolve_hook_exe();
    if !exe.exists() {
        return Err(format!("Helper tidak ditemukan: {}", exe.display()));
    }
    let exe_str = exe.to_string_lossy().to_string();
    install_to_path(tool, &path, &exe_str)?;

    let wsl_exe = wsl::win_path_to_wsl(&exe_str);
    for (_, _, wsl_cfg) in wsl::wsl_tool_targets(tool) {
        install_to_path(tool, &wsl_cfg, &wsl_exe)?;
    }
    Ok(path.to_string_lossy().to_string())
}

fn install_to_path(tool: &str, path: &Path, exe_str: &str) -> Result<(), String> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)
            .map_err(|e| format!("Gagal membuat folder {}: {e}", parent.display()))?;
    }
    let existing = read_json_strict(path)?;
    backup_once(path)?;
    let updated = match tool {
        "claude-code" => merge_claude_settings(&existing, exe_str),
        "codex" => merge_codex_hooks(&existing, exe_str),
        "cursor" => merge_cursor_hooks(&existing, exe_str),
        "kiro" => merge_kiro_hooks(&existing, exe_str),
        "grok" => merge_grok_hooks(&existing, exe_str),
        "antigravity" => merge_antigravity_hooks(&existing, exe_str),
        _ => return Err(format!("Tool tidak didukung: {tool}")),
    };
    write_json_atomic(path, &updated)
}

pub fn remove_hook(tool: &str) -> Result<String, String> {
    let (_, path) = tool_config_path(tool).ok_or_else(|| format!("Tool tidak dikenali: {tool}"))?;
    let exe_str = resolve_hook_exe().to_string_lossy().to_string();
    remove_from_path(tool, &path, &exe_str)?;
    let wsl_exe = wsl::win_path_to_wsl(&exe_str);
    for (_, _, wsl_cfg) in wsl::wsl_tool_targets(tool) {
        remove_from_path(tool, &wsl_cfg, &wsl_exe)?;
    }
    Ok(path.to_string_lossy().to_string())
}

fn remove_from_path(tool: &str, path: &Path, exe_str: &str) -> Result<(), String> {
    if !path.exists() {
        return Ok(());
    }
    let existing = read_json_strict(path)?;
    let updated = match tool {
        "cursor" => remove_cursor_hooks(&existing, exe_str),
        "kiro" => remove_kiro_hooks(&existing, exe_str),
        "grok" => remove_grok_hooks(&existing, exe_str),
        "antigravity" => remove_antigravity_hooks(&existing),
        _ => remove_our_hooks(&existing, exe_str),
    };
    write_json_atomic(path, &updated)
}
