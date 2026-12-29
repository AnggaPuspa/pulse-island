import type { DragEvent } from "react";
import { IconButton } from "../../../../shared/design/components/icon-button/IconButton";
import { AppIcon, type AppIconName } from "../../../../shared/design/icons/AppIcon";
import { Heading } from "../../../../shared/design/typography/Heading";
import { fileExtension, formatFileSize, type ShelfItem } from "../../logic/shelf-types";

interface ShelfTabProps {
  items: ShelfItem[];
  dragging?: boolean;
  onDragOut: (item: ShelfItem) => void;
  onRemove: (id: string) => void;
  onClear: () => void;
}

export function ShelfTab({ items, dragging = false, onDragOut, onRemove, onClear }: ShelfTabProps) {
  return (
    <section className="pi-shelf-shell">
      <div className="pi-tab-header">
        <div className="pi-shelf-head-left">
          <Heading>Shelf</Heading>
          {items.length > 0 ? (
            <span className="pi-shelf-count pi-tabular">{items.length} file</span>
          ) : null}
        </div>
        {items.length > 0 ? (
          <button type="button" className="pi-chip-mini" onClick={onClear}>
            Bersihkan rak
          </button>
        ) : null}
      </div>

      {dragging ? (
        <div className="pi-shelf-drop-active" role="status">
          <span className="pi-shelf-empty-badge pi-shelf-empty-badge-accent">
            <AppIcon name="archive" size={18} />
          </span>
          <span className="pi-label-strong pi-color-accent">Lepaskan untuk menyimpan ke Shelf</span>
        </div>
      ) : items.length === 0 ? (
        <div className="pi-shelf-empty">
          <span className="pi-shelf-empty-badge">
            <AppIcon name="archive" size={18} className="pi-text-secondary" />
          </span>
          <span className="pi-label-strong">Seret file ke sini</span>
          <span className="pi-caption pi-text-tertiary pi-shelf-empty-desc">
            Simpan sementara hingga 24 jam, lalu seret ke aplikasi lain.
          </span>
        </div>
      ) : (
        <>
          <ul className="pi-shelf-grid">
            {items.map((item) => {
              const ext = fileExtension(item.name);
              const meta = [ext, formatFileSize(item.sizeBytes)].filter(Boolean).join(" · ");
              return (
                <li
                  key={item.id}
                  className="pi-shelf-card"
                  draggable
                  title={item.name}
                  onDragStart={(event) => beginShelfDrag(event, item, onDragOut)}
                >
                  <div className="pi-shelf-badge">
                    <AppIcon name={shelfIconForName(item.name)} size={18} />
                    <span className="pi-shelf-ext">{ext}</span>
                  </div>
                  <div className="pi-shelf-meta">
                    <span className="pi-shelf-name">{item.name}</span>
                    <span className="pi-shelf-sub pi-tabular">{meta}</span>
                  </div>
                  <IconButton
                    label={`Hapus ${item.name}`}
                    size="peek"
                    className="pi-shelf-remove"
                    onClick={(event) => {
                      event.stopPropagation();
                      onRemove(item.id);
                    }}
                  >
                    <AppIcon name="trash" size={14} />
                  </IconButton>
                </li>
              );
            })}
          </ul>
          <div className="pi-shelf-hint">
            Seret file lain ke sini · seret kartu keluar untuk memindahkan
          </div>
        </>
      )}
    </section>
  );
}

function shelfIconForName(name: string): AppIconName {
  const lower = name.toLowerCase();
  if (/\.(png|jpe?g|webp|gif|svg|bmp)$/.test(lower)) return "image";
  if (/\.(md|txt|pdf|docx?|csv|json|ts|tsx|rs|js)$/.test(lower)) return "file-text";
  return "file";
}

function beginShelfDrag(
  event: DragEvent<HTMLLIElement>,
  item: ShelfItem,
  onDragOut: (item: ShelfItem) => void,
): void {
  event.preventDefault();
  onDragOut(item);
}
