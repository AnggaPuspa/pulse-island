import type { KeyboardEvent, PointerEvent } from "react";
import { invokeCommand } from "../shared/tauri/invoke-command";
import { isTauriRuntime } from "../shared/tauri/is-tauri-runtime";
import { PillPhases } from "./pill-phases";
import type { PillShellProps } from "./pill-shell-types";

export function PillShell(props: PillShellProps) {
  const phase = props.pill.snapshot.phase;
  const interactive = phase !== "panel" && phase !== "note";
  const notchClass = props.model.settings.islandStyle === "notch" ? " pi-style-notch" : "";
  return (
    <div
      className={`pi-shell pi-phase-${phase}${notchClass}`}
      role={interactive ? "button" : undefined}
      tabIndex={interactive ? 0 : undefined}
      aria-label="PulseIsland"
      onPointerEnter={isTauriRuntime() ? undefined : props.pill.onPointerEnter}
      onPointerLeave={isTauriRuntime() ? undefined : props.pill.onPointerLeave}
      onPointerDown={allowFieldFocus}
      onClick={() => onShellClick(props)}
      onKeyDown={(event) => onShellKey(props, event)}
    >
      <PillPhases {...props} />
    </div>
  );
}

function allowFieldFocus(event: PointerEvent<HTMLDivElement>): void {
  const target = event.target as HTMLElement;
  if (target.closest("input, textarea, select")) void invokeCommand("allow_overlay_focus");
}

function onShellClick(props: PillShellProps): void {
  const phase = props.pill.snapshot.phase;
  if (isTauriRuntime() && phase !== "peek") return;
  if (phase !== "panel" && phase !== "note") props.pill.onPillClick();
}

function onShellKey(props: PillShellProps, event: KeyboardEvent<HTMLDivElement>): void {
  const phase = props.pill.snapshot.phase;
  if (phase === "panel" || phase === "note") return;
  if (event.key !== "Enter" && event.key !== " ") return;
  event.preventDefault();
  props.pill.onPillClick();
}
