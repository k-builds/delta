// The end of a review: everything it found, worst first, each linking to its segment.

import type { Finding, Segment } from "./api";
import type { Theme } from "./themes";

const WORST_FIRST: Finding["kind"][] = ["bug", "risk", "question", "nit"];

type Listed = Finding & { segment: Segment; index: number };
type Open = (segment: number) => void;

export function Summary({ segments, theme, onOpen }: { segments: Segment[]; theme: Theme; onOpen: Open }) {
  const findings = segments
    .flatMap((segment, index) => (segment.findings ?? []).map((finding) => ({ ...finding, segment, index })))
    .sort((a, b) => WORST_FIRST.indexOf(a.kind) - WORST_FIRST.indexOf(b.kind));
  const inThisMr = findings.filter((finding) => !finding.existed_before);
  const outside = findings.filter((finding) => finding.existed_before);

  return (
    <div className="min-h-0 flex-1 overflow-y-auto px-8 pt-2 pb-24 motion-safe:animate-rise">
      {theme.Tally && <theme.Tally segments={segments} />}
      {inThisMr.length === 0 ? (
        <p className="text-center text-secondary">
          {segments.some((segment) => segment.findings)
            ? "No bugs, risks or questions found in this MR."
            : "This review was written before Delta listed findings. Ask for a new one to see them here."}
        </p>
      ) : (
        <FindingList findings={inThisMr} theme={theme} onOpen={onOpen} />
      )}
      {outside.length > 0 && (
        <>
          <h3 className="caps mx-auto mt-10 mb-3 max-w-3xl text-secondary">Existed before this MR</h3>
          <FindingList findings={outside} theme={theme} onOpen={onOpen} />
        </>
      )}
    </div>
  );
}

function FindingList({ findings, theme, onOpen }: { findings: Listed[]; theme: Theme; onOpen: Open }) {
  return (
    <ul className="mx-auto max-w-3xl divide-y divide-line border border-line bg-card shadow-glow-soft">
      {findings.map(({ kind, summary, segment, index }, findingIndex) => (
        <li key={findingIndex}>
          <button className="flex w-full gap-4 px-4 py-3 text-left transition hover:bg-fill" onClick={() => onOpen(index)}>
            <span
              className="caps flex w-32 shrink-0 items-center gap-2 self-start leading-6 whitespace-nowrap"
              style={{ color: theme.findingLook(kind).color }}
            >
              <theme.Badge look={theme.findingLook(kind)} /> {theme.findingLook(kind).label}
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
  );
}
