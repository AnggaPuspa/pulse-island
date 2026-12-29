use crate::features::pill::drop_target_rules::{
    NativeShelfDragPayload, NATIVE_SHELF_DRAG_EVENT,
};
use crate::features::pill::win_drop_data::extract_file_paths;
use std::cell::Cell;
use tauri::{AppHandle, Emitter};
use windows::core::{implement, Ref, Result};
use windows::Win32::Foundation::POINTL;
use windows::Win32::System::Com::IDataObject;
use windows::Win32::System::Ole::{
    IDropTarget, IDropTarget_Impl, DROPEFFECT, DROPEFFECT_COPY, DROPEFFECT_NONE,
};
use windows::Win32::System::SystemServices::MODIFIERKEYS_FLAGS;

#[implement(IDropTarget)]
pub(super) struct PillDropTarget {
    app: AppHandle,
    enter_valid: Cell<bool>,
    effect: Cell<DROPEFFECT>,
}

impl PillDropTarget {
    pub(super) fn new(app: AppHandle) -> Self {
        Self {
            app,
            enter_valid: Cell::new(false),
            effect: Cell::new(DROPEFFECT_NONE),
        }
    }

    fn emit_drag(&self, payload: NativeShelfDragPayload) {
        let _ = self.app.emit(NATIVE_SHELF_DRAG_EVENT, payload);
    }

    fn write_effect(pdweffect: *mut DROPEFFECT, effect: DROPEFFECT) {
        if !pdweffect.is_null() {
            unsafe { *pdweffect = effect };
        }
    }
}

#[allow(non_snake_case)]
impl IDropTarget_Impl for PillDropTarget_Impl {
    fn DragEnter(
        &self,
        pdataobj: Ref<'_, IDataObject>,
        _grfkeystate: MODIFIERKEYS_FLAGS,
        _pt: &POINTL,
        pdweffect: *mut DROPEFFECT,
    ) -> Result<()> {
        self.enter_valid.set(false);
        self.effect.set(DROPEFFECT_NONE);
        let paths = unsafe { extract_file_paths(&pdataobj) };
        if paths.is_empty() {
            PillDropTarget::write_effect(pdweffect, DROPEFFECT_NONE);
            return Ok(());
        }
        self.enter_valid.set(true);
        self.effect.set(DROPEFFECT_COPY);
        PillDropTarget::write_effect(pdweffect, DROPEFFECT_COPY);
        self.emit_drag(NativeShelfDragPayload::enter(paths));
        Ok(())
    }

    fn DragOver(
        &self,
        _grfkeystate: MODIFIERKEYS_FLAGS,
        _pt: &POINTL,
        pdweffect: *mut DROPEFFECT,
    ) -> Result<()> {
        PillDropTarget::write_effect(pdweffect, self.effect.get());
        if self.enter_valid.get() {
            self.emit_drag(NativeShelfDragPayload::over());
        }
        Ok(())
    }

    fn DragLeave(&self) -> Result<()> {
        if self.enter_valid.replace(false) {
            self.effect.set(DROPEFFECT_NONE);
            self.emit_drag(NativeShelfDragPayload::leave());
        }
        Ok(())
    }

    fn Drop(
        &self,
        pdataobj: Ref<'_, IDataObject>,
        _grfkeystate: MODIFIERKEYS_FLAGS,
        _pt: &POINTL,
        pdweffect: *mut DROPEFFECT,
    ) -> Result<()> {
        let valid = self.enter_valid.replace(false);
        self.effect.set(DROPEFFECT_NONE);
        if !valid {
            PillDropTarget::write_effect(pdweffect, DROPEFFECT_NONE);
            return Ok(());
        }
        let paths = unsafe { extract_file_paths(&pdataobj) };
        if paths.is_empty() {
            PillDropTarget::write_effect(pdweffect, DROPEFFECT_NONE);
            return Ok(());
        }
        PillDropTarget::write_effect(pdweffect, DROPEFFECT_COPY);
        self.emit_drag(NativeShelfDragPayload::drop(paths));
        Ok(())
    }
}
