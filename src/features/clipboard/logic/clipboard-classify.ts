import type { ClipboardKind } from "./clipboard-types";

const LINK_PATTERN = /^(https?:\/\/|www\.)\S+$/i;
const CODE_HINT = /[{};=<>]|function |const |let |def |class |#include /;

export function classifyClipboardText(text: string): ClipboardKind {
  const trimmed = text.trim();
  if (LINK_PATTERN.test(trimmed)) {
    return "link";
  }
  if (trimmed.includes("\n") && CODE_HINT.test(trimmed)) {
    return "code";
  }
  return "text";
}

export function previewClipboardText(text: string): string {
  return text.replace(/\s+/g, " ").trim().slice(0, 120);
}
