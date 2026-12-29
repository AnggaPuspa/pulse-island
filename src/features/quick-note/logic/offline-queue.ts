export interface QueuedNote {
  id: string;
  bankId: string;
  content: string;
  createdAtMs: number;
}

export function enqueueNote(
  queue: readonly QueuedNote[],
  note: QueuedNote,
): QueuedNote[] {
  return [...queue, note];
}

export function dequeueNote(queue: readonly QueuedNote[], id: string): QueuedNote[] {
  return queue.filter((note) => note.id !== id);
}
