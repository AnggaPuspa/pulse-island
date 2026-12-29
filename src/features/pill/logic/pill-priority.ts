import { MAX_COMPACT_ACTIVITIES } from "./pill-constants";
import type { CompactActivity, CompactActivityKind } from "./pill-types";

const PRIORITY: Record<CompactActivityKind, number> = {
  service: 1,
  agent: 2,
  timer: 3,
  notice: 4,
  media: 5,
  planner: 6,
  monitor: 7,
};

export function pickCompactActivities(
  activities: readonly CompactActivity[],
): CompactActivity[] {
  return [...activities]
    .sort((left, right) => PRIORITY[left.kind] - PRIORITY[right.kind])
    .slice(0, MAX_COMPACT_ACTIVITIES);
}
