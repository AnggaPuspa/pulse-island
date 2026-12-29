import type { DragEvent } from "react";
import { IconButton } from "../../../../shared/design/components/icon-button/IconButton";
import { AppIcon, type AppIconName } from "../../../../shared/design/icons/AppIcon";
import { BodyText } from "../../../../shared/design/typography/BodyText";
import { Heading } from "../../../../shared/design/typography/Heading";
import type { ShelfItem } from "../../logic/shelf-types";

interface ShelfTabProps {
  items: ShelfItem[];
  dragging?: boolean;
  onDragOut: (item: ShelfItem) => void;
  onRemove: (id: string) => void;
  onClear: () => void;
}

export function ShelfTab({ items, dragging = false, onDragOut, onRemove, onClear }: ShelfTabProps) {
  return (
    <section className="pi-tab">
      <div className="pi-tab-header">
        <Heading>Shelf</Heading>
        {items.length > 0 ? (
          <button type="button" className="pi-chip-mini" onClick={onClear}>
            Bersihkan rak
          </button>
        ) : null}
      </div>
      <div className={dragging ? "pi-shelf-zone pi-shelf-zone-active" : "pi-shelf-zone"}>
        {dragging ? (
          <BodyText className="pi-color-accent">Lepaskan untuk menyimpan</BodyText>
        ) : items.length === 0 ? (
          <BodyText muted>Seret file ke sini</BodyText>
        ) : (
          <ul className="pi-shelf-grid">
            {items.map((item) => (
              <li
                key={item.id}
                className="pi-shelf-card"
                draggable
                onDragStart={(event) => beginShelfDrag(event, item, onDragOut)}
              >
                <div className="pi-shelf-icon">
                  <AppIcon name={shelfIconForName(item.name)} size={20} />
                </div>
                <span className="pi-caption pi-ellipsis">{item.name}</span>
                <IconButton
                  label={`Hapus ${item.name}`}
                  size="peek"
                  className="pi-shelf-remove"
                  onClick={() => onRemove(item.id)}
                >
                  <AppIcon name="trash" size={14} />
                </IconButton>
              </li>
            ))}
          </ul>
        )}
      </div>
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
