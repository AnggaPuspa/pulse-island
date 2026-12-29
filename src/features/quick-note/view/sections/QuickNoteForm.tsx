import type { KeyboardEvent } from "react";
import { AppIcon } from "../../../../shared/design/icons/AppIcon";
import { Heading } from "../../../../shared/design/typography/Heading";

interface QuickNoteFormProps {
  banks: string[];
  bankId: string;
  content: string;
  queueCount: number;
  autoFocus?: boolean;
  compact?: boolean;
  sent?: boolean;
  onBank: (bankId: string) => void;
  onContent: (content: string) => void;
  onSubmit: (bankId: string, content: string) => void;
  onCancel: () => void;
}

export function QuickNoteForm({
  banks,
  bankId,
  content,
  queueCount,
  autoFocus = false,
  compact = false,
  sent = false,
  onBank,
  onContent,
  onSubmit,
  onCancel,
}: QuickNoteFormProps) {
  if (sent) {
    return (
      <div className={compact ? "pi-note-sent pi-capsule" : "pi-tab pi-tab-centered"}>
        <AppIcon name="check-circle" size={16} className="pi-color-done" />
        <span>Terkirim</span>
      </div>
    );
  }
  const onKeyDown = (event: KeyboardEvent<HTMLTextAreaElement>) =>
    handleNoteKey(event, content, bankId, onSubmit, onCancel);
  const lines = Math.min(4, Math.max(1, content.split("\n").length));
  if (compact) {
    return (
      <div className={lines > 1 || queueCount > 0 ? "pi-note-overlay pi-note-expanded" : "pi-note-overlay"}>
        <div className="pi-note-inline">
          <textarea
            autoFocus={autoFocus}
            rows={lines}
            className="pi-note-input"
            value={content}
            placeholder="Tulis catatan…"
            aria-label="Catatan cepat"
            onChange={(event) => onContent(event.target.value)}
            onKeyDown={onKeyDown}
          />
          {lines === 1 && queueCount === 0 ? (
            <BankSelect banks={banks} bankId={bankId} onBank={onBank} />
          ) : null}
        </div>
        {lines > 1 || queueCount > 0 ? (
          <NoteMetaRow banks={banks} bankId={bankId} queueCount={queueCount} onBank={onBank} />
        ) : null}
      </div>
    );
  }
  return (
    <section className="pi-tab">
      <div className="pi-tab-header">
        <Heading>Catatan cepat</Heading>
      </div>
      <textarea
        autoFocus={autoFocus}
        rows={Math.max(3, lines)}
        className="pi-note-area"
        value={content}
        placeholder="Tulis catatan…"
        aria-label="Catatan cepat"
        onChange={(event) => onContent(event.target.value)}
        onKeyDown={onKeyDown}
      />
      <NoteMetaRow banks={banks} bankId={bankId} queueCount={queueCount} onBank={onBank} />
    </section>
  );
}

function NoteMetaRow({
  banks,
  bankId,
  queueCount,
  onBank,
}: Pick<QuickNoteFormProps, "banks" | "bankId" | "queueCount" | "onBank">) {
  return (
    <div className="pi-note-meta">
      <BankSelect banks={banks} bankId={bankId} onBank={onBank} />
      {queueCount > 0 ? (
        <span className="pi-meta-inline pi-tabular">
          <AppIcon name="clock" size={14} />
          <span>{queueCount} menunggu</span>
        </span>
      ) : null}
    </div>
  );
}

function BankSelect({ banks, bankId, onBank }: Pick<QuickNoteFormProps, "banks" | "bankId" | "onBank">) {
  return (
    <select
      className="pi-select-compact"
      value={bankId}
      onChange={(event) => onBank(event.target.value)}
      aria-label="Bank tujuan"
    >
      {banks.map((bank) => (
        <option key={bank} value={bank}>
          {bank}
        </option>
      ))}
    </select>
  );
}

function handleNoteKey(
  event: KeyboardEvent<HTMLTextAreaElement>,
  content: string,
  bankId: string,
  onSubmit: (bankId: string, content: string) => void,
  onCancel: () => void,
): void {
  if (event.key === "Escape") {
    event.preventDefault();
    onCancel();
    return;
  }
  if (event.key !== "Enter" || event.shiftKey) return;
  event.preventDefault();
  event.stopPropagation();
  if (content.trim()) onSubmit(bankId, content.trim());
}
