// The chess theme: segments are squares along one rank, each marked like a move in a game review.

import type { Finding, Segment } from "./api";
import type { ProgressProps } from "./themes";
import { worstOwn } from "./findings";
import type { Look } from "./findings";

const BLUNDER: Look = { label: "Blunder", mark: "??", color: "#e0533f" };
const MISTAKE: Look = { label: "Mistake", mark: "?", color: "#ee8b3a" };
const INACCURACY: Look = { label: "Inaccuracy", mark: "?!", color: "#e2bd3f" };
const GOOD: Look = { label: "Good", mark: "✓", color: "#8cb35d" };
const BOOK: Look = { label: "Book", mark: "", color: "#b08d68" };
const NIT: Look = { label: "Nit", mark: "·", color: "#8f877b" };
const UNRATED: Look = { label: "", mark: "", color: "#8f877b" };

const FINDING_LOOKS: Record<Finding["kind"], Look> = { bug: BLUNDER, risk: MISTAKE, question: INACCURACY, nit: NIT };

export const findingLook = (kind: Finding["kind"]) => FINDING_LOOKS[kind];

/** Like a move: the worst thing this MR does here, or Book when the only problems were already there. */
export function segmentLook(segment: Segment): Look {
  if (!segment.findings) return UNRATED;
  const worst = worstOwn(segment);
  if (worst && worst !== "nit") return FINDING_LOOKS[worst];
  return segment.findings.some((finding) => finding.existed_before) ? BOOK : GOOD;
}

/** A round badge with the move's symbol, like the ones in chess annotation. */
export function Badge({ look, size = 20 }: { look: Look; size?: number }) {
  if (!look.label) return null;
  return (
    <span
      aria-hidden
      className="inline-grid shrink-0 place-items-center rounded-full font-sans leading-none font-bold text-white shadow-[0_1px_2px_rgb(0_0_0/0.5)]"
      style={{ width: size, height: size, background: look.color, fontSize: size * 0.55 }}
    >
      {look === BOOK ? <BookIcon size={size * 0.6} /> : look.mark}
    </span>
  );
}

function BookIcon({ size }: { size: number }) {
  return (
    <svg viewBox="0 0 16 16" width={size} height={size} fill="currentColor">
      <path d="M1 3c2.5-1 5-.8 6.5.5V14C6 12.8 3.5 12.6 1 13.5zM15 3c-2.5-1-5-.8-6.5.5V14c1.5-1.2 4-1.4 6.5-.5z" />
    </svg>
  );
}

/** A faint board behind everything, fading out towards the edges. */
export function Board() {
  return <div aria-hidden className="board pointer-events-none fixed inset-0 -z-10" />;
}

/** One square per segment. The king stands on the one you're reading. */
export function Rank({ segments, segment, onOpen }: ProgressProps) {
  const finished = segment === segments.length;
  return (
    <nav aria-label="Segments" className="flex h-full items-center justify-center px-6">
      {/* Squares are at most 4rem, and the board is exactly as wide as they are, so the king can be placed in percent. */}
      <div
        className="relative flex shadow-[0_6px_18px_rgb(0_0_0/0.45)] [container-type:inline-size]"
        style={{ width: `min(100%, ${segments.length * 4}rem)` }}
      >
        {segments.map((each, index) => {
          const look = segmentLook(each);
          const current = index === segment;
          const name = `${index + 1}. ${each.title}${look.label && ` (${look.label})`}`;
          return (
            <button
              key={index}
              className={`relative aspect-square flex-1 transition hover:brightness-110 ${
                index % 2 ? "bg-square-dark" : "bg-square-light"
              }`}
              onClick={() => onOpen(index)}
              aria-label={name}
              aria-current={current ? "step" : undefined}
              title={name}
            >
              {current && <span className="absolute inset-0 bg-[rgb(246_222_96/0.5)]" />}
              <span
                className={`absolute bottom-0.5 left-1 font-sans text-[10px] font-bold ${
                  index % 2 ? "text-square-light" : "text-square-dark"
                }`}
              >
                {index + 1}
              </span>
              <span className="absolute -top-2 -right-2 z-10">
                <Badge look={look} />
              </span>
            </button>
          );
        })}
        {/* One king for the whole rank, so it slides to the next square instead of appearing there. */}
        <span
          aria-hidden
          className={`pointer-events-none absolute inset-y-0 z-[5] grid place-items-center transition-[left,opacity] duration-500 ease-[cubic-bezier(0.45,0,0.2,1)] motion-reduce:transition-none ${
            finished ? "opacity-0" : ""
          }`}
          style={{
            width: `${100 / segments.length}%`,
            left: `${(Math.min(segment, segments.length - 1) * 100) / segments.length}%`,
          }}
        >
          <King />
        </span>
      </div>
    </nav>
  );
}

/** The white king from Colin M.L. Burnett's chess set, used under the BSD licence (see THIRD_PARTY_NOTICES.md).
 *  An image rather than the ♚ character, whose size and position change with each system's font. */
function King() {
  return (
    <svg
      viewBox="0 0 45 45"
      className="size-full drop-shadow-[0_2px_2px_rgb(0_0_0/0.45)]"
      fill="none"
      fillRule="evenodd"
      stroke="#000"
      strokeLinecap="round"
      strokeLinejoin="round"
      strokeWidth={1.5}
    >
      <path strokeLinejoin="miter" d="M22.5 11.63V6M20 8h5" />
      <path
        fill="#fff"
        strokeLinecap="butt"
        strokeLinejoin="miter"
        d="M22.5 25s4.5-7.5 3-10.5c0 0-1-2.5-3-2.5s-3 2.5-3 2.5c-1.5 3 3 10.5 3 10.5"
      />
      <path
        fill="#fff"
        d="M12.5 37c5.5 3.5 14.5 3.5 20 0v-7s9-4.5 6-10.5c-4-6.5-13.5-3.5-16 4V27v-3.5c-2.5-7.5-12-10.5-16-4-3 6 6 10.5 6 10.5v7"
      />
      <path d="M12.5 30c5.5-3 14.5-3 20 0m-20 3.5c5.5-3 14.5-3 20 0m-20 3.5c5.5-3 14.5-3 20 0" />
    </svg>
  );
}

const ORDER = [BLUNDER, MISTAKE, INACCURACY, GOOD, BOOK];

/** How many segments got each mark, like the counts at the top of a game review. */
export function Tally({ segments }: { segments: Segment[] }) {
  if (!segments.some((segment) => segment.findings)) return null;
  const looks = segments.map(segmentLook);
  return (
    <div className="mx-auto mb-6 flex max-w-3xl flex-wrap justify-center gap-x-8 gap-y-3">
      {ORDER.map((look) => {
        const count = looks.filter((each) => each === look).length;
        return (
          <div key={look.label} className={`flex items-center gap-2 ${count ? "" : "opacity-35"}`}>
            <Badge look={look} size={26} />
            <span className="text-xl font-bold tabular-nums" style={{ color: look.color }}>
              {count}
            </span>
            <span className="caps text-secondary">{look.label}</span>
          </div>
        );
      })}
    </div>
  );
}
