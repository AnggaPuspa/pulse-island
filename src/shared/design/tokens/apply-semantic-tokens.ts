import { motionTokensForPreference, REDUCED_MOTION_QUERY } from "./motion-preference";
import { semanticTokens } from "./semantic-tokens";

export function applySemanticTokens(root: HTMLElement = document.documentElement): void {
  for (const [name, value] of Object.entries(semanticTokens)) {
    root.style.setProperty(name, value);
  }
  applyMotionPreference(root);
}

export function watchMotionPreference(root: HTMLElement = document.documentElement): void {
  const media = window.matchMedia(REDUCED_MOTION_QUERY);
  const syncPreference = () => applyMotionPreference(root);
  media.addEventListener("change", syncPreference);
}

function applyMotionPreference(root: HTMLElement): void {
  const reduced = window.matchMedia(REDUCED_MOTION_QUERY).matches;
  const motion = motionTokensForPreference(reduced);
  root.style.setProperty("--pi-morph-ms", motion.morphMs);
  root.style.setProperty("--pi-ease-spring", motion.ease);
}
