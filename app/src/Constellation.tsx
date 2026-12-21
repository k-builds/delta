// The review as a constellation: one star per segment, joined in reading order.

import type { Review, Segment } from "./api";
import { colorOf, lookOf } from "./findings";

export const PARTS = ["Context", "What changed", "Review"];

/** Position in percent of the sky; size is the star's radius in pixels. */
export type Star = { x: number; y: number; size: number };

/** The same review always gets the same shape. Bigger changes make bigger stars. */
export function starsFor(review: Review): Star[] {
  const random = seededRandom(review.id);
  const spacing = 100 / review.segments.length;
  return review.segments.map((segment, index) => ({
    x: (index + 0.5 + (random() - 0.5) * 0.6) * spacing,
    // Alternating between the upper and lower half keeps the line from going flat.
    y: 24 + (index % 2) * 30 + random() * 22,
    size: 2.5 + Math.min(4.5, Math.log2(1 + changedLines(review, segment)) * 0.7),
  }));
}

function changedLines(review: Review, { file, lines }: Segment) {
  const rows = review.files[file] ?? [];
  return rows.filter((row) => row.kind !== "same" && lines[0] <= row.line && row.line <= lines[1]).length;
}

/** The mulberry32 random number generator, seeded from a string. */
function seededRandom(seed: string) {
  let state = 0;
  for (const char of seed) state = (Math.imul(state, 31) + char.charCodeAt(0)) | 0;
  return () => {
    state = (state + 0x6d2b79f5) | 0;
    let mixed = Math.imul(state ^ (state >>> 15), state | 1);
    mixed ^= mixed + Math.imul(mixed ^ (mixed >>> 7), mixed | 61);
    return ((mixed ^ (mixed >>> 14)) >>> 0) / 2 ** 32;
  };
}

type Props = {
  segments: Segment[];
  stars: Star[];
  /** Equal to the number of segments once the review is finished. */
  segment: number;
  part: number;
  onOpen: (segment: number) => void;
};

export function Constellation({ segments, stars, segment, part, onOpen }: Props) {
  const finished = segment === stars.length;
  const current = stars[Math.min(segment, stars.length - 1)];

  return (
    <nav aria-label="Segments" className="absolute inset-0">
      <svg aria-hidden className="absolute inset-0 size-full">
        {stars.slice(1).map((star, index) => {
          const from = stars[index];
          const line = { x1: `${from.x}%`, y1: `${from.y}%`, x2: `${star.x}%`, y2: `${star.y}%` };
          return (
            <g key={index}>
              <line {...line} className="stroke-line" />
              <line
                {...line}
                pathLength={1}
                strokeDasharray={1}
                strokeDashoffset={segment > index ? 0 : 1}
                className="stroke-accent transition-[stroke-dashoffset] duration-900 ease-in-out motion-reduce:transition-none"
              />
            </g>
          );
        })}
      </svg>

      {stars.map((star, index) => {
        const look = lookOf(segments[index], index);
        const name = `${index + 1}. ${segments[index].title}${look.label && ` (${look.label})`}`;
        // Segments with findings show their colour from the start. The others are grey until reached.
        const unread = look.mark ? "bg-current opacity-70" : "bg-secondary/60";
        const read = `shadow-star ${look.mark ? "bg-current" : "bg-white"}`;
        return (
          <button
            key={index}
            className="group absolute grid size-9 -translate-1/2 place-items-center"
            style={{ left: `${star.x}%`, top: `${star.y}%`, color: colorOf(look) }}
            onClick={() => onOpen(index)}
            aria-label={name}
            aria-current={index === segment ? "step" : undefined}
            title={name}
          >
            <span
              className={`rounded-full transition duration-700 group-hover:scale-150 ${index <= segment ? read : unread}`}
              style={{ width: star.size * 2, height: star.size * 2 }}
            />
            {!finished && <span className="caps absolute top-full -mt-0.5">{look.mark}</span>}
          </button>
        );
      })}

      {finished &&
        stars.map((star, index) => {
          const look = lookOf(segments[index], index);
          const width = 100 / stars.length;
          const left = Math.max(0, Math.min(100 - width, star.x - width / 2));
          // Upper stars get their title above and lower ones below, clear of the lines.
          const side = index % 2 ? { top: `${star.y}%` } : { bottom: `${100 - star.y}%` };
          return (
            <div
              key={index}
              aria-hidden
              className="pointer-events-none absolute my-4 line-clamp-2 px-2 text-center text-xs text-secondary motion-safe:animate-rise"
              style={{ left: `${left}%`, width: `${width}%`, ...side }}
            >
              <b style={{ color: colorOf(look) }}>{look.mark}</b>{" "}
              {/* Titles don't fit between many stars; the numbers match the findings list. */}
              {stars.length <= 8 ? segments[index].title : index + 1}
            </div>
          );
        })}

      <Delta
        part={part}
        className={`pointer-events-none absolute size-14 -translate-x-1/2 -translate-y-[58%] transition-[left,top,scale,opacity] duration-900 ease-in-out motion-reduce:transition-none ${
          finished ? "scale-300 opacity-0" : ""
        }`}
        style={{ left: `${current.x}%`, top: `${current.y}%` }}
      />
    </nav>
  );
}

const SIDES = ["M6 42 L24 8", "M24 8 L42 42", "M42 42 L6 42"];

/** Marks the current star. Each side lights up as you reach that part of the segment. */
function Delta({ part, className, style }: { part: number; className: string; style: React.CSSProperties }) {
  return (
    <svg aria-hidden viewBox="0 0 48 48" className={className} style={style} strokeWidth={2} strokeLinecap="round">
      {SIDES.map((side, index) => (
        <g key={side}>
          <path d={side} className="stroke-line" />
          <path
            d={side}
            pathLength={1}
            strokeDasharray="1 2"
            // A little past 1, so the round cap of an unlit side doesn't show as a dot.
            strokeDashoffset={index <= part ? 0 : 1.1}
            className="stroke-accent drop-shadow-[0_0_5px_var(--color-accent)] transition-[stroke-dashoffset] duration-500 motion-reduce:transition-none"
          />
        </g>
      ))}
    </svg>
  );
}
