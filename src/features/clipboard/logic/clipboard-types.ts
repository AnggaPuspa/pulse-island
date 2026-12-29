export type ClipboardKind = "text" | "link" | "code" | "image";

export interface ClipboardItem {
  id: string;
  kind: ClipboardKind;
  preview: string;
  payload: string;
  createdAtMs: number;
}

export interface ClipboardCapture {
  text: string | null;
  imageBase64: string | null;
  formatNames: readonly string[];
  historyFlag: number | null;
  cloudFlag: number | null;
}
