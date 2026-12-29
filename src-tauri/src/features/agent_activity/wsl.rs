use std::fs;
use std::path::{Path, PathBuf};
use std::sync::OnceLock;

#[cfg(windows)]
const CREATE_NO_WINDOW: u32 = 0x0800_0000;

#[derive(Debug, Clone)]
pub struct WslHome {
    pub distro: String,
    pub root: PathBuf,
}

pub fn discover_wsl_homes() -> &'static [WslHome] {
    static HOMES: OnceLock<Vec<WslHome>> = OnceLock::new();
    HOMES.get_or_init(scan_wsl_homes).as_slice()
}

#[cfg(windows)]
fn scan_wsl_homes() -> Vec<WslHome> {
    use std::os::windows::process::CommandExt;
    let mut cmd = std::process::Command::new("wsl.exe");
    cmd.args(["-l", "-q"]).creation_flags(CREATE_NO_WINDOW);
    let Ok(output) = cmd.output() else { return Vec::new() };
    if !output.status.success() {
        return Vec::new();
    }
    let distros = parse_wsl_distro_list(&output.stdout);
    let mut homes = Vec::new();
    for distro in distros {
        let base_a = PathBuf::from(format!(r"\\wsl.localhost\{distro}\home"));
        let base_b = PathBuf::from(format!(r"\\wsl$\{distro}\home"));
        let home_root = if base_a.exists() { base_a } else if base_b.exists() { base_b } else { continue };
        let Ok(entries) = fs::read_dir(&home_root) else { continue };
        for entry in entries.flatten() {
            let path = entry.path();
            let name = entry.file_name();
            if name == "lost+found" || !path.is_dir() {
                continue;
            }
            homes.push(WslHome { distro: distro.clone(), root: path });
        }
    }
    homes
}

#[cfg(not(windows))]
fn scan_wsl_homes() -> Vec<WslHome> {
    Vec::new()
}

pub fn parse_wsl_distro_list(bytes: &[u8]) -> Vec<String> {
    let text = if bytes.contains(&0) {
        let u16s: Vec<u16> = bytes
            .chunks_exact(2)
            .map(|c| u16::from_le_bytes([c[0], c[1]]))
            .collect();
        String::from_utf16_lossy(&u16s)
    } else {
        String::from_utf8_lossy(bytes).to_string()
    };
    text.lines()
        .map(|l| l.trim().trim_matches('\u{feff}').to_string())
        .filter(|l| !l.is_empty())
        .collect()
}

pub fn win_path_to_wsl(win_path: &str) -> String {
    let trimmed = win_path.trim();
    let bytes = trimmed.as_bytes();
    if bytes.len() >= 3 && bytes[0].is_ascii_alphabetic() && bytes[1] == b':' && (bytes[2] == b'\\' || bytes[2] == b'/') {
        let drive = (bytes[0] as char).to_ascii_lowercase();
        let rest = trimmed[2..].replace('\\', "/");
        return format!("/mnt/{drive}{rest}");
    }
    trimmed.to_string()
}

pub fn tool_paths_under(home: &Path, tool: &str) -> Option<(PathBuf, PathBuf)> {
    match tool {
        "claude-code" => Some((home.join(".claude"), home.join(".claude").join("settings.json"))),
        "codex" => Some((home.join(".codex"), home.join(".codex").join("hooks.json"))),
        "cursor" => Some((home.join(".cursor"), home.join(".cursor").join("hooks.json"))),
        "kiro" => Some((home.join(".kiro"), home.join(".kiro").join("hooks").join("pulse-island.json"))),
        "grok" => Some((home.join(".grok"), home.join(".grok").join("hooks").join("pulse-island.json"))),
        "antigravity" => Some((
            home.join(".gemini").join("config"),
            home.join(".gemini").join("config").join("hooks.json"),
        )),
        _ => None,
    }
}

pub fn wsl_tool_targets(tool: &str) -> Vec<(String, PathBuf, PathBuf)> {
    let mut targets = Vec::new();
    for h in discover_wsl_homes() {
        let Some((dir, cfg)) = tool_paths_under(&h.root, tool) else { continue };
        let exists = if tool == "antigravity" {
            dir.exists() || h.root.join(".gemini").join("antigravity").exists()
        } else {
            dir.exists()
        };
        if exists {
            targets.push((h.distro.clone(), dir, cfg));
        }
    }
    targets
}

#[cfg(test)]
mod tests {
    use super::{parse_wsl_distro_list, win_path_to_wsl};

    #[test]
    fn converts_windows_drive_paths_to_wsl_mnt_paths() {
        assert_eq!(
            win_path_to_wsl(r"C:\Users\ASUS\AppData\Local\PulseIsland\pulse-island-hook.exe"),
            "/mnt/c/Users/ASUS/AppData/Local/PulseIsland/pulse-island-hook.exe"
        );
        assert_eq!(win_path_to_wsl("D:/Proyek/tool.exe"), "/mnt/d/Proyek/tool.exe");
        assert_eq!(win_path_to_wsl("/usr/local/bin/hook"), "/usr/local/bin/hook");
    }

    #[test]
    fn parses_utf16le_and_utf8_wsl_distro_lists() {
        let utf16: Vec<u8> = "Ubuntu\r\nDebian\r\n"
            .encode_utf16()
            .flat_map(|u| u.to_le_bytes())
            .collect();
        assert_eq!(parse_wsl_distro_list(&utf16), vec!["Ubuntu", "Debian"]);
        assert_eq!(parse_wsl_distro_list(b"Ubuntu\n\n"), vec!["Ubuntu"]);
    }
}
