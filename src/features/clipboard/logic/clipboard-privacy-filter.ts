import type { ClipboardCapture } from "./clipboard-types";

const SECRET_FORMATS = [
  "ExcludeClipboardContentFromMonitorProcessing",
  "Clipboard Viewer Ignore",
  "application/x-nspasteboard-concealed-type",
  "x-kde-passwordManagerHint",
];

export function shouldSkipClipboardCapture(capture: ClipboardCapture): boolean {
  if (hasSecretFormat(capture.formatNames)) {
    return true;
  }
  if (capture.historyFlag === 0 || capture.cloudFlag === 0) {
    return true;
  }
  return false;
}

export function hasSecretFormat(formatNames: readonly string[]): boolean {
  const lowered = formatNames.map((name) => name.toLowerCase());
  return SECRET_FORMATS.some((secret) => lowered.includes(secret.toLowerCase()));
}
