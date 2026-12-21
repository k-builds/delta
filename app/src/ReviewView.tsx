// One review, one step at a time, like chess.com's Game Review steps through moves.
// Each segment is three steps (Context, What changed, Review), and a last step shows the whole constellation.

import { useEffect, useMemo, useRef, useState } from "react";
import { flushSync } from "react-dom";
import Markdown from "react-markdown";
import { openUrl } from "@tauri-apps/plugin-opener";
import { type Block, type Review, isOutdated, openReview } from "./api";
import { CodeBlock, FullFile } from "./Code";
import { PARTS, starsFor } from "./Constellation";
import { Summary } from "./Summary";
import { calmHue } from "./findings";
import type { Theme } from "./themes";
import { loadPlace, savePlace } from "./place";
import type { Flight } from "./Space";

type Props = {
  id: string;
  /** Changes when the review file changes on disk, so the review reloads. */
  version: number;
  onFly: (flight: Flight) => void;
  theme: Theme;
};

export function ReviewView({ id, version, onFly, theme }: Props) {
  const [review, setReview] = useState<Review | null>(null);
  const [error, setError] = useState<string | null>(null);
  const [warning, setWarning] = useState<string | null>(null);
  const [step, setStep] = useState(0);
  const [showFile, setShowFile] = useState(false);
  const stars = useMemo(() => (review ? starsFor(review) : []), [review]);

  useEffect(() => {
    setError(null);
    openReview(id).then(
      (loaded) => {
        setReview(loaded);
        setStep(loadPlace(loaded));
      },
      (e) => setError(String(e)),
    );
    isOutdated(id).then(
      (outdated) => setWarning(outdated ? "New commits since this review. Ask your agent for a new one." : null),
      (e) => setWarning(`Couldn't check for new commits. ${e}`),
    );
  }, [id, version]);

  const count = stars.length;
  const lastStep = count * PARTS.length;
  // A reloaded review can have fewer segments than before.
  const current = Math.min(step, lastStep);
  const index = Math.floor(current / PARTS.length);
  const part = current % PARTS.length;
  const finished = index === count;

  const go = (next: number) => {
    if (!review || next < 0 || next > lastStep || next === current) return;
    savePlace(review, next);
    const sameSegment = Math.floor(next / PARTS.length) === index;
    animate(sameSegment ? "part" : "segment", next > current, () => setStep(next));
  };

  useEffect(() => {
    const onKey = (event: KeyboardEvent) => {
      if (event.target instanceof HTMLInputElement) return;
      if (event.key === "ArrowRight") go(current + 1);
      if (event.key === "ArrowLeft") go(current - 1);
      if (event.key === "f") setShowFile((shown) => !shown);
      if (event.key === "Escape") setShowFile(false);
    };
    window.addEventListener("keydown", onKey);
    return () => window.removeEventListener("keydown", onKey);
  });

  // Fly the backdrop along the line between the two stars.
  const previous = useRef(0);
  useEffect(() => {
    const from = stars[previous.current];
    const to = stars[index];
    const distance = from && to ? Math.hypot(to.x - from.x, to.y - from.y) : 0;
    const segment = review?.segments[index];
    onFly({
      hue: (segment && theme.segmentLook(segment, index).hue) || calmHue(0),
      x: distance && (to.x - from.x) / distance,
      y: distance && (to.y - from.y) / distance,
    });
    previous.current = index;
  }, [index, review]);

  if (error) return <div className="p-13">Couldn't open this review: {error}</div>;
  if (!review) return null;
  const segment = review.segments[index];
  const look = segment && theme.segmentLook(segment, index);
  const margins = showFile ? "px-6" : "px-14";

  return (
    <div className="flex h-full flex-col">
      <header data-tauri-drag-region className="flex items-center gap-2 px-6 pt-3 pb-2.5">
        {/* pointer-events-none lets a drag on the title move the window. */}
        <div className="pointer-events-none min-w-0 flex-1">
          <h1 className="truncate leading-snug font-semibold">{review.title}</h1>
          <div className="truncate text-xs text-secondary">
            {review.source_branch} → {review.target_branch}
          </div>
          {warning && <div className="mt-1 line-clamp-2 text-xs text-warning">{warning}</div>}
        </div>
        {review.url && (
          <button className="button" onClick={() => openUrl(review.url!)} title="Open the merge request in your browser">
            Open MR
          </button>
        )}
        <button
          className={`button ${showFile ? "button-primary" : ""}`}
          onClick={() => setShowFile(!showFile)}
          disabled={finished}
          aria-pressed={showFile}
          title="Show the full file (F)"
        >
          Full File
        </button>
      </header>

      <div className="relative flex min-h-0 flex-1 flex-col">
        {/* A strip while reading, which the space theme opens up at the end. */}
        <div
          className={`relative shrink-0 transition-[height] duration-900 ease-in-out motion-reduce:transition-none ${
            finished && theme.tallAtEnd ? "h-1/2" : "h-34"
          }`}
        >
          <theme.Progress
            segments={review.segments}
            stars={stars}
            segment={index}
            part={part}
            onOpen={(opened) => go(opened * PARTS.length)}
          />
        </div>

        {segment && look ? (
          <div className="flex min-h-0 flex-1">
            {/* Only the text sits in the middle; where you are lives in the rail. */}
            <div className="flex min-w-0 flex-1 [view-transition-name:segment]">
              <nav aria-label="Segment" className="w-48 shrink-0 pt-5 pl-6">
                <h2 className="leading-snug font-semibold wrap-anywhere">{segment.title}</h2>
                <div className="mt-1 truncate text-xs text-secondary" title={segment.file}>
                  {segment.file.split("/").pop()}
                </div>
                <div className="mt-5 flex flex-col border-l border-line">
                  {PARTS.map((label, partIndex) => (
                    <button
                      key={label}
                      className={`caps -ml-px border-l-2 py-1.5 pl-3 text-left transition ${
                        partIndex === part ? "border-accent text-accent" : "border-transparent text-secondary hover:text-label"
                      }`}
                      onClick={() => go(index * PARTS.length + partIndex)}
                      aria-current={partIndex === part ? "step" : undefined}
                    >
                      {label}
                    </button>
                  ))}
                </div>
                {look.label && (
                  <div className="caps mt-5 flex items-center gap-2" style={{ color: look.color }}>
                    <theme.Badge look={look} /> {look.label}
                  </div>
                )}
              </nav>
              {/* The dark wash keeps stars from showing through the text. The key gives each step a fresh scroll position. */}
              <article
                key={current}
                className={`${margins} mx-auto min-h-0 max-w-4xl min-w-0 flex-1 overflow-y-auto bg-[linear-gradient(90deg,transparent,color-mix(in_srgb,var(--color-window)_94%,transparent)_7%_93%,transparent)] pt-4 pb-28 [view-transition-name:part]`}
              >
                <Blocks blocks={[segment.context, segment.change, segment.review][part]} />
                {PARTS[part] === "What changed" && <Hidden blocks={segment.hidden} />}
              </article>
              {/* Balances the rail so the text stays centred, when there's room. */}
              {!showFile && <div className="w-48 shrink-0 max-xl:hidden" />}
            </div>

            {showFile && (
              <aside aria-label="Full file" className="m-4 flex w-1/2 max-w-3xl flex-col border border-accent bg-card shadow-glow">
                <div className="truncate border-b border-line px-4 py-2 text-xs text-secondary" title={segment.file}>
                  {segment.file.split("/").pop()}
                </div>
                <FullFile file={segment.file} rows={review.files[segment.file] ?? []} lines={segment.lines} />
              </aside>
            )}
          </div>
        ) : (
          <>
            <h2
              className={`${theme.tallAtEnd ? "absolute inset-x-0 top-2" : "mt-2 mb-5"} text-center text-2xl font-semibold tracking-tight motion-safe:animate-rise`}
            >
              Review complete
            </h2>
            <Summary
              segments={review.segments}
              theme={theme}
              onOpen={(opened) => go(opened * PARTS.length + PARTS.indexOf("Review"))}
            />
          </>
        )}

        {/* Centred under the text, which is the left half while the file panel is open. */}
        <div
          className={`absolute bottom-5 flex -translate-x-1/2 items-center gap-2 border border-line bg-window p-1.5 shadow-glow [view-transition-name:controls] ${
            showFile && !finished ? "left-1/4" : "left-1/2"
          }`}
        >
          <button className="button" onClick={() => go(current - 1)} disabled={current === 0} title="Previous (←)">
            Previous
          </button>
          <span className="caps min-w-18 text-center whitespace-nowrap text-secondary tabular-nums">
            {finished ? "Done" : `${index + 1} of ${count}`}
          </span>
          <button className="button button-primary" onClick={() => go(current + 1)} disabled={finished} title="Next (→)">
            {current === lastStep - 1 ? "Finish" : "Next"}
          </button>
        </div>
      </div>
    </div>
  );
}

/** Run a state change as an animated move. styles.css has the animations, picked by data-move. */
function animate(move: "part" | "segment", forward: boolean, update: () => void) {
  // Older system web views don't have view transitions; there the step just changes.
  if (!document.startViewTransition || matchMedia("(prefers-reduced-motion: reduce)").matches) return update();
  document.documentElement.dataset.move = `${move}-${forward ? "forward" : "back"}`;
  document.startViewTransition(() => flushSync(update));
}

function Blocks({ blocks }: { blocks: Block[] }) {
  return blocks.map((block, index) =>
    block.type === "markdown" ? (
      <div key={index} className="markdown">
        <Markdown components={{ a: ExternalLink }}>{block.text}</Markdown>
      </div>
    ) : (
      <CodeBlock key={index} file={block.file} diff={block.diff} rows={block.rows} />
    ),
  );
}

/** Says how many changed lines the commentary left out, and opens to show them. */
function Hidden({ blocks }: { blocks: Block[] }) {
  const rows = blocks.flatMap((block) => (block.type === "code" ? block.rows : []));
  const count = rows.filter((row) => row.kind !== "same" && row.text.trim()).length;
  if (count === 0) return null;
  return (
    <details className="mt-6">
      <summary className="button w-fit cursor-pointer">
        <span className="ml-1.5">
          {count} more changed {count === 1 ? "line" : "lines"} not shown
        </span>
      </summary>
      <Blocks blocks={blocks} />
    </details>
  );
}

/** Links in the commentary open in the browser, not inside the app. */
function ExternalLink({ href, children }: { href?: string; children?: React.ReactNode }) {
  return (
    <a
      href={href}
      onClick={(event) => {
        event.preventDefault();
        if (href) openUrl(href);
      }}
    >
      {children}
    </a>
  );
}
