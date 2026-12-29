import { MAX_COMPACT_ACTIVITIES } from "./pill-constants";
import type { CompactActivity, CompactActivityKind } from "./pill-types";

const PRIORITY: Record<CompactActivityKind, number> = {
  service: 1,
  agent: 2,
  timer: 3,
  media: 4,
  monitor: 5,
};

export function pickCompactActivities(
  activities: readonly CompactActivity[],
): CompactActivity[] {
  return [...activities]
    .sort((left, right) => PRIORITY[left.kind] - PRIORITY[right.kind])
    .slice(0, MAX_COMPACT_ACTIVITIES);
}
