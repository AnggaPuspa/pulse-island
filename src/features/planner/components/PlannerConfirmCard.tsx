import type { DeleteScope, Occurrence } from "../types";

export function RecurringDeleteCard({
  occurrence,
  onPick,
  onCancel,
}: {
  occurrence: Occurrence;
  onPick: (scope: DeleteScope) => void;
  onCancel: () => void;
}) {
  return (
    <div className="pi-plan-confirm-card">
      <div className="pi-plan-confirm-head">
        <span className="pi-label-strong pi-ellipsis">Hapus &ldquo;{occurrence.title}&rdquo;?</span>
        <span className="pi-caption pi-text-tertiary">
          Event ini berulang. Pilih yang ingin dihapus:
        </span>
      </div>
      <div className="pi-plan-confirm-stack">
        <button type="button" className="pi-plan-confirm-btn" onClick={() => onPick("one")}>
          Hanya hari ini
        </button>
        <button type="button" className="pi-plan-confirm-btn" onClick={() => onPick("future")}>
          Hari ini &amp; seterusnya
        </button>
        <button
          type="button"
          className="pi-plan-confirm-btn pi-btn-danger"
          onClick={() => onPick("all")}
        >
          Hapus semua pengulangan
        </button>
      </div>
      <div className="pi-plan-actions">
        <button type="button" className="pi-chip-mini" onClick={onCancel}>Batal</button>
      </div>
    </div>
  );
}

export function ClearAllEventsCard({
  onConfirm,
  onCancel,
}: {
  onConfirm: () => void;
  onCancel: () => void;
}) {
  return (
    <div className="pi-plan-confirm-card">
      <div className="pi-plan-confirm-head">
        <span className="pi-label-strong">Hapus semua event?</span>
        <span className="pi-caption pi-text-tertiary">
          Semua event di Planner (termasuk seluruh pengulangan) akan dihapus permanen.
        </span>
      </div>
      <div className="pi-plan-actions">
        <button type="button" className="pi-chip-mini" onClick={onCancel}>Batal</button>
        <button type="button" className="pi-chip-mini pi-btn-danger" onClick={onConfirm}>
          Hapus semua
        </button>
      </div>
    </div>
  );
}
