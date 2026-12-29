export interface RoutineItem {
  id: string;
  title: string;
  kind: "routine" | "todo";
  done: boolean;
}

export interface RoutineSnapshot {
  items: RoutineItem[];
  offline: boolean;
}
