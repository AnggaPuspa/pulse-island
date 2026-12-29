# Panduan hook AI agent

PulseIsland menerima status agent secara lokal di `http://127.0.0.1:17321/agent-event`. Hook hanya mengirim nama agent, id sesi, nama proyek, status, dan ringkasan pendek. Isi prompt dan jawaban tidak dikirim.

Bangun helper tanpa jendela konsol:

```powershell
cargo build --release --bin pulse-island-hook
```

Salin `src-tauri/target/release/pulse-island-hook.exe` ke folder tetap, misalnya `%LOCALAPPDATA%\PulseIsland\pulse-island-hook.exe`.

## Cursor

`%USERPROFILE%\.cursor\hooks.json`

```json
{
  "version": 1,
  "hooks": {
    "sessionStart": [{ "command": "C:\\Users\\YOU\\AppData\\Local\\PulseIsland\\pulse-island-hook.exe cursor" }],
    "beforeSubmitPrompt": [{ "command": "C:\\Users\\YOU\\AppData\\Local\\PulseIsland\\pulse-island-hook.exe cursor" }],
    "stop": [{ "command": "C:\\Users\\YOU\\AppData\\Local\\PulseIsland\\pulse-island-hook.exe cursor" }]
  }
}
```

## Claude Code

`%USERPROFILE%\.claude\settings.json`

```json
{
  "hooks": {
    "SessionStart": [{ "hooks": [{ "type": "command", "command": "C:\\Users\\YOU\\AppData\\Local\\PulseIsland\\pulse-island-hook.exe claude-code" }] }],
    "UserPromptSubmit": [{ "hooks": [{ "type": "command", "command": "C:\\Users\\YOU\\AppData\\Local\\PulseIsland\\pulse-island-hook.exe claude-code" }] }],
    "Stop": [{ "hooks": [{ "type": "command", "command": "C:\\Users\\YOU\\AppData\\Local\\PulseIsland\\pulse-island-hook.exe claude-code" }] }],
    "StopFailure": [{ "hooks": [{ "type": "command", "command": "C:\\Users\\YOU\\AppData\\Local\\PulseIsland\\pulse-island-hook.exe claude-code" }] }]
  }
}
```

## Codex CLI

`%USERPROFILE%\.codex\hooks.json`

```json
{
  "hooks": {
    "SessionStart": [{ "hooks": [{ "type": "command", "command": "C:\\Users\\YOU\\AppData\\Local\\PulseIsland\\pulse-island-hook.exe codex" }] }],
    "UserPromptSubmit": [{ "hooks": [{ "type": "command", "command": "C:\\Users\\YOU\\AppData\\Local\\PulseIsland\\pulse-island-hook.exe codex" }] }],
    "Stop": [{ "hooks": [{ "type": "command", "command": "C:\\Users\\YOU\\AppData\\Local\\PulseIsland\\pulse-island-hook.exe codex" }] }]
  }
}
```

Setelah mengubah hook Codex, buka `/hooks` di CLI lalu percaya definisi hook.

## Kiro

`.kiro/hooks/pulse-island.json` di workspace, atau `%USERPROFILE%\.kiro\hooks\pulse-island.json`

```json
{
  "version": "v1",
  "hooks": [
    {
      "name": "pulse-island-start",
      "trigger": "SessionStart",
      "action": { "type": "command", "command": "C:\\Users\\YOU\\AppData\\Local\\PulseIsland\\pulse-island-hook.exe kiro" }
    },
    {
      "name": "pulse-island-prompt",
      "trigger": "UserPromptSubmit",
      "action": { "type": "command", "command": "C:\\Users\\YOU\\AppData\\Local\\PulseIsland\\pulse-island-hook.exe kiro" }
    },
    {
      "name": "pulse-island-stop",
      "trigger": "Stop",
      "action": { "type": "command", "command": "C:\\Users\\YOU\\AppData\\Local\\PulseIsland\\pulse-island-hook.exe kiro" }
    }
  ]
}
```

Ganti `YOU` dengan nama akun Windows. Helper memakai subsistem Windows sehingga tidak memunculkan jendela konsol.
