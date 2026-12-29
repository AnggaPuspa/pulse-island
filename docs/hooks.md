# Panduan hook AI agent

PulseIsland menerima event agent secara lokal lewat Windows Named Pipe (`\\.\pipe\pulseisland-agent-<user>`) menggunakan helper tanpa konsol `pulse-island-hook.exe` (dibundel otomatis di sebelah `pulse-island.exe`).

Cara paling mudah: buka **Pengaturan › AI Agent** di PulseIsland, lalu aktifkan toggle untuk tool yang diinginkan. PulseIsland membuat cadangan `.pulseisland-backup` otomatis sebelum perubahan pertama dan mempertahankan semua hook/pengaturan lain.

Isi prompt, respons, dan transkrip **tidak dikirim atau disimpan**. Bila PulseIsland tidak berjalan, helper keluar dalam ~300 ms tanpa memblokir agent.

## Cursor (`%USERPROFILE%\.cursor\hooks.json`)

Format resmi v1 memakai array datar `{ "command": "..." }` dengan event camelCase:

```json
{
  "version": 1,
  "hooks": {
    "sessionStart": [{ "command": "\"C:\\...\\pulse-island-hook.exe\" cursor" }],
    "beforeSubmitPrompt": [{ "command": "\"C:\\...\\pulse-island-hook.exe\" cursor" }],
    "preToolUse": [{ "command": "\"C:\\...\\pulse-island-hook.exe\" cursor" }],
    "postToolUse": [{ "command": "\"C:\\...\\pulse-island-hook.exe\" cursor" }],
    "stop": [{ "command": "\"C:\\...\\pulse-island-hook.exe\" cursor" }],
    "sessionEnd": [{ "command": "\"C:\\...\\pulse-island-hook.exe\" cursor" }]
  }
}
```

Untuk `beforeSubmitPrompt`, helper selalu membalas `{"continue":true}` bila tidak ada keputusan lain.

## Antigravity (`%USERPROFILE%\.gemini\config\hooks.json`)

```json
{
  "pulse-island": {
    "enabled": true,
    "SessionStart": [{ "type": "command", "command": "\"C:\\...\\pulse-island-hook.exe\" antigravity", "timeout": 10 }],
    "PreInvocation": [{ "type": "command", "command": "\"C:\\...\\pulse-island-hook.exe\" antigravity", "timeout": 10 }],
    "PreToolUse": [{ "matcher": "*", "hooks": [{ "type": "command", "command": "\"C:\\...\\pulse-island-hook.exe\" antigravity", "timeout": 10 }] }],
    "PostToolUse": [{ "matcher": "*", "hooks": [{ "type": "command", "command": "\"C:\\...\\pulse-island-hook.exe\" antigravity", "timeout": 10 }] }],
    "Stop": [{ "type": "command", "command": "\"C:\\...\\pulse-island-hook.exe\" antigravity", "timeout": 10 }]
  }
}
```

Helper membalas `{}` (protojson valid) saat berjalan dalam mode notifikasi.

## Kiro (`%USERPROFILE%\.kiro\hooks\pulse-island.json`)

```json
{
  "version": "v1",
  "hooks": [
    { "name": "pulse-island-start", "trigger": "SessionStart", "action": { "type": "command", "command": "\"C:\\...\\pulse-island-hook.exe\" kiro" } },
    { "name": "pulse-island-prompt", "trigger": "UserPromptSubmit", "action": { "type": "command", "command": "\"C:\\...\\pulse-island-hook.exe\" kiro" } },
    { "name": "pulse-island-stop", "trigger": "Stop", "action": { "type": "command", "command": "\"C:\\...\\pulse-island-hook.exe\" kiro" } }
  ]
}
```

## Claude Code (`%USERPROFILE%\.claude\settings.json`) & Codex (`%USERPROFILE%\.codex\hooks.json`)

Dipasang otomatis melalui toggle di **Pengaturan › AI Agent**. Untuk Codex, jalankan `/hooks` setelah pemasangan agar definisi hook dipercaya.
