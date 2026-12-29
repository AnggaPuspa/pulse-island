import { MAX_COMPACT_ACTIVITIES } from "./pill-constants";
import type { CompactActivity, CompactActivityKind } from "./pill-types";

const PRIORITY: Record<CompactActivityKind, number> = {
  service: 1,
  call: 2,
  agent: 3,
  timer: 4,
  notice: 5,
  media: 6,
  planner: 7,
  monitor: 8,
};

export function pickCompactActivities(
  activities: readonly CompactActivity[],
): CompactActivity[] {
  return [...activities]
    .sort((left, right) => PRIORITY[left.kind] - PRIORITY[right.kind])
    .slice(0, MAX_COMPACT_ACTIVITIES);
}
