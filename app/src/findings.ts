// What the review found in each segment, and how the space theme shows it.

import type { Finding, Segment } from "./api";

/** A colour and a mark, so no one has to rely on the colour alone. The hue sets the space theme's glow. */
export type Look = { label: string; mark: string; color: string; hue?: number };

const look = (label: string, mark: string, hue: number): Look => ({
  label,
  mark,
  hue,
  color: `oklch(0.8 0.15 ${hue})`,
});

// Hues go past 360 so that fading from blue passes through purple, not green.
const CHECK_HUE = 435;

export const LOOKS: Record<Finding["kind"], Look> = {
  bug: look("Bug", "!", 385),
  risk: look("Risk", "?", CHECK_HUE),
  question: look("Question", "?", CHECK_HUE),
  nit: look("Nit", "", 230),
};

/** The look of the segment's worst finding that this MR causes. */
export function lookOf(segment: Segment, index: number): Look {
  const worst = worstOwn(segment);
  if (worst && worst !== "nit") return LOOKS[worst];
  // Segments with nothing to worry about move between cyan and violet.
  return look(segment.findings ? "Looks right" : "", "", calmHue(index));
}

/** The worst kind of finding this MR causes in the segment, if any. */
export function worstOwn(segment: Segment): Finding["kind"] | undefined {
  return (["bug", "risk", "question", "nit"] as const).find((kind) =>
    segment.findings?.some((finding) => finding.kind === kind && !finding.existed_before),
  );
}

export const calmHue = (index: number) => 200 + ((index * 30) % 120);
