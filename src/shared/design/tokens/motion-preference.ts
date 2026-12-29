import { primitiveMotion } from "./primitive-tokens";
import { semanticTokens } from "./semantic-tokens";

export const REDUCED_MOTION_QUERY = "(prefers-reduced-motion: reduce)";

export interface MotionTokens {
  morphMs: string;
  ease: string;
}

export function motionTokensForPreference(reduced: boolean): MotionTokens {
  if (reduced) {
    return { morphMs: semanticTokens["--pi-fade-ms"], ease: primitiveMotion.reducedEase };
  }
  return { morphMs: semanticTokens["--pi-duration-panel"], ease: semanticTokens["--pi-ease-spring"] };
}
