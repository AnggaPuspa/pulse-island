use crate::features::settings::types::AppSettings;
use crate::focus;
use tauri::{AppHandle, Emitter};
use tauri_plugin_global_shortcut::{GlobalShortcutExt, ShortcutState};

pub fn register_shortcuts(app: &AppHandle, settings: &AppSettings) -> Result<(), Box<dyn std::error::Error>> {
    let _ = app.global_shortcut().unregister_all();
    let _ = register_note(app, settings);
    let _ = register_panel(app, settings);
    Ok(())
}

fn register_note(app: &AppHandle, settings: &AppSettings) -> Result<(), Box<dyn std::error::Error>> {
    let note = settings.note_shortcut.replace("Ctrl", "CommandOrControl");
    let note_handle = app.clone();
    app.global_shortcut().on_shortcut(note.as_str(), move |_app, _shortcut, event| {
        if event.state == ShortcutState::Pressed {
            focus::remember_foreground();
            let _ = note_handle.emit("open-note", ());
        }
    })?;
    Ok(())
}

fn register_panel(app: &AppHandle, settings: &AppSettings) -> Result<(), Box<dyn std::error::Error>> {
    let panel = settings.panel_shortcut.replace("Ctrl", "CommandOrControl");
    let panel_handle = app.clone();
    app.global_shortcut().on_shortcut(panel.as_str(), move |_app, _shortcut, event| {
        if event.state == ShortcutState::Pressed {
            let _ = panel_handle.emit("toggle-panel-keyboard", ());
        }
    })?;
    Ok(())
}
