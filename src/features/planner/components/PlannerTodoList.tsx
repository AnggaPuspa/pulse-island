import { useState, type KeyboardEvent } from "react";
import { IconButton } from "../../../shared/design/components/icon-button/IconButton";
import { AppIcon } from "../../../shared/design/icons/AppIcon";
import type { PlannerTodo } from "../types";

interface PlannerTodoListProps {
  day: string;
  todos: PlannerTodo[];
  onAdd: (text: string, day: string | null) => void;
  onToggle: (todo: PlannerTodo) => void;
  onMove: (id: string, day: string | null) => void;
  onDelete: (id: string) => void;
  onToEvent: (todo: PlannerTodo) => void;
}

export function PlannerTodoList({
  day,
  todos,
  onAdd,
  onToggle,
  onMove,
  onDelete,
  onToEvent,
}: PlannerTodoListProps) {
  const [draft, setDraft] = useState("");
  const [anytime, setAnytime] = useState(false);

  const submit = () => {
    const text = draft.trim();
    if (!text) return;
    onAdd(text, anytime ? null : day);
    setDraft("");
  };

  const onKeyDown = (event: KeyboardEvent<HTMLInputElement>) => {
    if (event.key === "Enter") {
      event.preventDefault();
      submit();
    }
  };

  return (
    <div className="pi-plan-todos">
      <div className="pi-plan-todo-add">
        <input
          className="pi-control-input pi-plan-input"
          placeholder={anytime ? "Tambah to-do kapan saja" : "Tambah to-do"}
          aria-label="Tambah to-do"
          value={draft}
          onChange={(e) => setDraft(e.target.value)}
          onKeyDown={onKeyDown}
        />
        <button
          type="button"
          className={anytime ? "pi-chip-mini pi-chip-mini-accent" : "pi-chip-mini"}
          onClick={() => setAnytime((v) => !v)}
          title="Kapan saja atau hari ini"
        >
          {anytime ? "Bebas" : "Hari"}
        </button>
      </div>
      {todos.length === 0 ? (
        <span className="pi-caption pi-text-tertiary">Belum ada to-do</span>
      ) : (
        <ul className="pi-list">
          {todos.map((todo) => (
            <li key={`${todo.externalKind ?? "local"}-${todo.id}`} className="pi-plan-todo-row">
              <button
                type="button"
                className="pi-routine-check"
                onClick={() => onToggle(todo)}
                aria-label={todo.done ? `Buka ${todo.text}` : `Selesaikan ${todo.text}`}
              >
                <AppIcon name={todo.done ? "check-circle" : "check"} size={14} className={todo.done ? "pi-color-done" : ""} />
                <span className={todo.done ? "pi-ellipsis pi-text-tertiary" : "pi-ellipsis"}>{todo.text}</span>
              </button>
              {!todo.externalKind ? (
                <div className="pi-plan-row-actions">
                  <IconButton label="Jadikan event" size="peek" onClick={() => onToEvent(todo)}>
                    <AppIcon name="calendar" size={14} />
                  </IconButton>
                  <IconButton
                    label={todo.day ? "Pindah ke kapan saja" : "Pindah ke hari ini"}
                    size="peek"
                    onClick={() => onMove(todo.id, todo.day ? null : day)}
                  >
                    <AppIcon name="clock" size={14} />
                  </IconButton>
                  <IconButton label="Hapus to-do" size="peek" onClick={() => onDelete(todo.id)}>
                    <AppIcon name="trash" size={14} />
                  </IconButton>
                </div>
              ) : (
                <span className="pi-caption pi-text-tertiary">{todo.externalKind}</span>
              )}
            </li>
          ))}
        </ul>
      )}
    </div>
  );
}
