<p align="center">
  <img src="src-tauri/icons/128x128@2x.png" width="96" alt="PulseIsland icon">
</p>

<h1 align="center">PulseIsland</h1>

<p align="center">
  A lightweight Dynamic Island overlay for Windows 10/11 featuring system monitoring, media controls, AI agent tracking, quick notes, clipboard history, focus timer, and a drag-and-drop file shelf.
</p>

<p align="center">
  <img alt="Tauri" src="https://img.shields.io/badge/Tauri-2-24C8DB?logo=tauri&logoColor=white">
  <img alt="React" src="https://img.shields.io/badge/React-19-61DAFB?logo=react&logoColor=black">
  <img alt="TypeScript" src="https://img.shields.io/badge/TypeScript-6-3178C6?logo=typescript&logoColor=white">
  <img alt="Rust" src="https://img.shields.io/badge/Rust-stable-000000?logo=rust&logoColor=white">
  <img alt="Platforms" src="https://img.shields.io/badge/Platforms-Windows%2010%20%7C%2011-555555">
</p>

PulseIsland sits unobtrusively at the top of your primary display without stealing focus or appearing in Alt+Tab or the taskbar. It keeps everything local-first, stores API tokens in Windows Credential Manager, and ships with a solid dark monochrome interface (`#000000` / `#141414` / `#B19CF6`) in Indonesian.

## Features

**Overlay & pill behavior**
- Five states: idle pill, compact dual-capsule with priority slots, peek bar, quick note bar, and expanded panel.
- Event-driven topmost guard with low-frequency polling fallback so the overlay stays above Explorer, the taskbar, and Win+D.
- Never steals focus (`WS_EX_NOACTIVATE`), hidden from taskbar and Alt+Tab (`WS_EX_TOOLWINDOW`), and click-through when collapsed outside the pill.
- Automatic fullscreen detection (distinguishes maximized windows from borderless/exclusive fullscreen), virtual desktop pinning, and multi-monitor mixed-DPI positioning.
- Adaptive global cursor tracking that pauses automatically when the display turns off or the session is locked.

**System monitor**
- CPU total usage with a 60-second sparkline and per-logical-core bar breakdown via PDH (`PdhAddEnglishCounterW`, safe across Windows UI languages) with `sysinfo` fallback.
- GPU adapter enumeration via DXGI with multi-GPU switching and per-engine PDH utilization (`\GPU Engine(*)\Utilization Percentage`) plus dedicated memory usage.
- RAM used/total matching Task Manager via `GlobalMemoryStatusEx`.
- Physical network throughput (`GetIfTable2`) filtering virtual/VPN/loopback interfaces and reacting to `NotifyIpInterfaceChange`.
- Internal fixed drives (`DRIVE_FIXED` + `IOCTL_VOLUME_GET_VOLUME_DISK_EXTENTS` without admin) with read/write speed, active %, and space usage.
- Laptop battery percentage, charging state, and warning/error thresholds (`< 25%` / `< 15%`), hidden automatically on desktop PCs without a battery.
- Optional temperature readings (off by default) using ACPI thermal zones, best-effort `D3DKMTQueryAdapterInfo`, and throttled `IOCTL_STORAGE_QUERY_PROPERTY`.
- Collapsible heaviest-apps list sorted by CPU, RAM, or GPU, merging helper PIDs per application; only sampled when the drawer is open.
- Sleeps completely on a `Condvar` when the Monitor tab is closed and collapsed readings are off, releasing PDH queries and buffers immediately.

**Media & focus timer**
- Windows SMTC integration for now-playing metadata, cached album artwork, and play/pause/next/previous controls.
- Pomodoro/focus timer driven by wall-clock timestamps with optional completion sound and break/continue actions in the compact pill.

**AI agent activity**
- Local hook receiver (`127.0.0.1:17321`) with a console-less Windows helper (`pulse-island-hook.exe`).
- Tracks Claude Code, Codex, Cursor, and Kiro session states (`running`, `done`, `error`, `inactive`) without sending prompt, response, or transcript content.
- See [docs/hooks.md](docs/hooks.md) for setup details.

**Quick note, clipboard, shelf & routines**
- Second Brain quick note composer (`Ctrl+Shift+Space`) with an offline retry queue.
- Clipboard history listener with password-manager privacy filtering and local image storage.
- Drag-and-drop file shelf with native Win32 COM `IDropTarget` registration across WebView2 child HWNDs (`Chrome_WidgetWin_1` / `Chrome_RenderWidgetHostHWND`) and drag-out support.
- Routines and to-do integration with offline cache; see [docs/routines.md](docs/routines.md).

**Taskbar transparency & settings**
- Optional automatic transparent taskbar (default on) applied to primary and secondary taskbars without administrator privileges, restored cleanly when disabled, on exit, and during NSIS uninstall.
- Per-module toggles, monitor panel/collapsed metric selectors, GPU picker, and two-layer semantic design tokens with zero blur, glow, or gradients.

## How the overlay works

| Phase | Size (logical px) | Purpose |
| --- | --- | --- |
| `idle` | `108 × 32` | Minimal clock and service alert dot |
| `compact` | `240 × 36` (up to `280 × 36` finished, plus `36` secondary capsule) | Shows up to two active items |
| `peek` | `320 × 44` | Quick hover controls for media, agent status, and quick note |
| `note` | `400 × 52` (expands up to 4 lines) | Keyboard-focusable Second Brain note capture |
| `panel` | `400 × 228–360` | Full tabbed interface with 9-icon dock |

Compact slots follow a fixed priority order so low-priority metrics never crowd out important alerts:

```text
service > agent > timer > media > monitor
```

All numeric readouts (percentages, throughput, memory, durations, and clock values) use `tabular-nums`.

## Tech stack

| Area | Choice |
| --- | --- |
| Framework | Tauri 2 |
| Frontend | React 19, Vite 8, TypeScript 6 |
| Native backend | Rust (`windows` 0.62, `webview2-com` 0.39, `tiny_http`, `reqwest`, `keyring`) |
| System sampling | Windows PDH, DXGI, Win32 APIs, and `sysinfo` 0.35 |
| Icons & typography | `lucide-react` (1.75 stroke), Segoe UI Variable |
| Tests | Vitest, `cargo test` |
| Platform & installer | Windows 10 / 11 (x64 NSIS installer) |

## Architecture

The project follows a feature-first layout with MVVM. Frontend features own their `logic/` (or `types.ts` + `viewModel.ts`), `hooks/` / `view_model/`, and `view/` / `components/`, keeping UI components purely presentational. Backend features live under `src-tauri/src/features/`, and every source file is kept at or below 200 lines.

```text
pulse-island/
├── docs/
│   ├── hooks.md
│   └── routines.md
├── src/
│   ├── app/                        # shell, panel body, listeners, CSS modules
│   ├── features/
│   │   ├── agent-activity/
│   │   ├── clipboard/
│   │   ├── media/
│   │   ├── pill/                   # state machine, sizes, priority, dock
│   │   ├── quick-note/
│   │   ├── routines/
│   │   ├── service-status/
│   │   ├── settings/
│   │   ├── shelf/
│   │   ├── system-monitor/         # CPU, GPU, RAM, network, disks, battery, temps, processes
│   │   └── timer/
│   └── shared/
│       ├── design/                 # 2-layer tokens, typography, Lucide icons, components
│       ├── logging/
│       └── tauri/
└── src-tauri/
    ├── nsis/hooks.nsh              # uninstall hook restoring taskbar transparency
    └── src/
        ├── bin/pulse_island_hook.rs
        └── features/
            ├── agent_activity/
            ├── clipboard/
            ├── media/
            ├── pill/               # topmost guard, hover tracker, drop target, display power
            ├── quick_note/
            ├── routines/
            ├── service_status/
            ├── settings/
            ├── shelf/
            ├── system_monitor/
            ├── taskbar/
            └── timer/
```

## Getting started

### Prerequisites

- Windows 10 or Windows 11 (x64)
- Node.js
- Rust stable MSVC toolchain with Windows SDK
- Microsoft Edge WebView2 Runtime

### Run

```powershell
git clone https://github.com/AnggaPuspa/pulse-island.git
cd pulse-island
copy .env.example .env
npm install
npm run tauri dev
```

Configure service URLs and API tokens from the Settings tab. Tokens are stored securely in Windows Credential Manager.

### Test

```powershell
npm test
npm run build
cargo test --manifest-path src-tauri/Cargo.toml
```

### Build a Windows installer

```powershell
npx tauri build --bundles nsis --features custom-protocol
```

The NSIS installer is written to `src-tauri/target/release/bundle/nsis/`.

## Author

**Angga Puspa**  
Portfolio: [anggapuspa.web.id](https://www.anggapuspa.web.id) · GitHub: [@AnggaPuspa](https://github.com/AnggaPuspa)

## License

Released under the [MIT License](LICENSE).
