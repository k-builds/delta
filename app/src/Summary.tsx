// The end of a review: everything it found, worst first, each linking to its segment.

import type { Finding, Segment } from "./api";
import { LOOKS, colorOf } from "./findings";

const WORST_FIRST: Finding["kind"][] = ["bug", "risk", "question", "nit"];

export function Summary({ segments, onOpen }: { segments: Segment[]; onOpen: (segment: number) => void }) {
  const findings = segments
    .flatMap((segment, index) => (segment.findings ?? []).map((finding) => ({ ...finding, segment, index })))
    .sort((a, b) => WORST_FIRST.indexOf(a.kind) - WORST_FIRST.indexOf(b.kind));

  return (
    <div className="min-h-0 flex-1 overflow-y-auto px-8 pt-2 pb-24 motion-safe:animate-rise">
      {findings.length === 0 ? (
        <p className="text-center text-secondary">
          {segments.some((segment) => segment.findings)
            ? "No bugs, risks or questions found."
            : "This review was written before Delta listed findings. Ask for a new one to see them here."}
        </p>
      ) : (
        <ul className="mx-auto max-w-3xl divide-y divide-line border border-line bg-card shadow-glow-soft">
          {findings.map(({ kind, summary, segment, index }, findingIndex) => (
            <li key={findingIndex}>
              <button className="flex w-full gap-4 px-4 py-3 text-left transition hover:bg-fill" onClick={() => onOpen(index)}>
                <span className="caps w-24 shrink-0 leading-6 whitespace-nowrap" style={{ color: colorOf(LOOKS[kind]) }}>
                  {LOOKS[kind].mark} {LOOKS[kind].label}
                </span>
                <span className="min-w-0 flex-1 wrap-anywhere">
                  {summary}
                  <span className="block text-xs text-secondary">
                    {index + 1}. {segment.title}
                  </span>
                </span>
              </button>
            </li>
          ))}
        </ul>
      )}
    </div>
  );
}
