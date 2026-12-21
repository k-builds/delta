// What the review found in each segment, and the colour that shows it.

import type { Finding, Segment } from "./api";

/** A colour and a mark, so no one has to rely on the colour alone. */
export type Look = { label: string; mark: string; hue: number };

const BUG = { label: "Bug", mark: "!", hue: 385 };
// Hues go past 360 so that fading from blue passes through purple, not green.
const CHECK_HUE = 435;

export const LOOKS: Record<Finding["kind"], Look> = {
  bug: BUG,
  risk: { label: "Risk", mark: "?", hue: CHECK_HUE },
  question: { label: "Question", mark: "?", hue: CHECK_HUE },
  nit: { label: "Nit", mark: "", hue: 230 },
};

/** The look of the segment's worst finding that this MR causes. */
export function lookOf(segment: Segment, index: number): Look {
  const worst = (["bug", "risk", "question"] as const).find((kind) =>
    segment.findings?.some((finding) => finding.kind === kind && !finding.existed_before),
  );
  if (worst) return LOOKS[worst];
  // Segments with nothing to worry about move between cyan and violet.
  return { label: segment.findings ? "Looks right" : "", mark: "", hue: calmHue(index) };
}

export const calmHue = (index: number) => 200 + ((index * 30) % 120);

export const colorOf = (look: Look) => `oklch(0.8 0.15 ${look.hue})`;
