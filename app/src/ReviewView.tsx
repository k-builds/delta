// One review, one segment at a time, like chess.com's Game Review steps through moves.

import { useEffect, useRef, useState } from "react";
import Markdown from "react-markdown";
import { openUrl } from "@tauri-apps/plugin-opener";
import { type Block, type Review, openReview } from "./api";
import { CodeBlock, FullFile } from "./Code";

type Props = {
  id: string;
  /** Changes when the review file changes on disk, so the review reloads. */
  version: number;
  onSegment: (index: number) => void;
};

export function ReviewView({ id, version, onSegment }: Props) {
  const [review, setReview] = useState<Review | null>(null);
  const [error, setError] = useState<string | null>(null);
  const [index, setIndex] = useState(0);
  const [showFile, setShowFile] = useState(false);
  const commentary = useRef<HTMLDivElement>(null);
  const currentStep = useRef<HTMLButtonElement>(null);

  useEffect(() => {
    setError(null);
    openReview(id).then(setReview, (e) => setError(String(e)));
  }, [id, version]);

  const count = review?.segments.length ?? 0;
  const go = (next: number) => setIndex(Math.max(0, Math.min(count - 1, next)));

  useEffect(() => {
    const onKey = (event: KeyboardEvent) => {
      if (event.target instanceof HTMLInputElement) return;
      if (event.key === "ArrowRight") go(index + 1);
      if (event.key === "ArrowLeft") go(index - 1);
      if (event.key === "f") setShowFile((shown) => !shown);
      if (event.key === "Escape") setShowFile(false);
    };
    window.addEventListener("keydown", onKey);
    return () => window.removeEventListener("keydown", onKey);
  });

  useEffect(() => {
    onSegment(index);
    commentary.current?.scrollTo({ top: 0 });
    currentStep.current?.scrollIntoView({ block: "nearest", inline: "nearest" });
  }, [index]);

  if (error) return <div className="p-13">Couldn't open this review: {error}</div>;
  if (!review) return null;
  const segment = review.segments[Math.min(index, count - 1)];

  return (
    <div className="flex h-full flex-col">
      <header data-tauri-drag-region className="flex items-center gap-2 px-6 pt-3 pb-2.5">
        {/* pointer-events-none lets a drag on the title move the window. */}
        <div className="pointer-events-none min-w-0 flex-1">
          <h1 className="truncate leading-snug font-semibold">{review.title}</h1>
          <div className="truncate text-xs text-secondary">
            {review.source_branch} → {review.target_branch}
          </div>
        </div>
        {review.url && (
          <button className="button" onClick={() => openUrl(review.url!)} title="Open the merge request in your browser">
            Open MR
          </button>
        )}
        <button
          className={`button ${showFile ? "button-primary" : ""}`}
          onClick={() => setShowFile(!showFile)}
          aria-pressed={showFile}
          title="Show the full file (F)"
        >
          Full File
        </button>
      </header>

      {/* The route: one stop per segment, and a ship that flies to the current one. */}
      <nav className="overflow-x-auto border-b border-line [scrollbar-width:none]">
        <div className="relative flex pt-2 pb-3" style={{ minWidth: `${count * 7}rem` }}>
          {review.segments.map((step, stepIndex) => (
            <button
              key={stepIndex}
              ref={stepIndex === index ? currentStep : undefined}
              className={`min-w-0 flex-1 text-xs transition ${
                stepIndex === index ? "font-semibold text-accent" : "text-secondary hover:text-label"
              }`}
              onClick={() => go(stepIndex)}
              aria-current={stepIndex === index ? "step" : undefined}
              title={step.title}
            >
              <div className="relative flex h-6 items-center justify-center">
                <div className={`absolute inset-x-0 h-px ${stepIndex <= index ? "bg-accent/60" : "bg-line"}`} />
                <div className={`relative size-2 ${stepIndex <= index ? "bg-accent" : "bg-secondary"}`} />
              </div>
              <div className="truncate px-2">{step.title}</div>
            </button>
          ))}
          <svg
            aria-hidden
            viewBox="0 0 20 20"
            className="pointer-events-none absolute top-2.5 size-5 -translate-x-1/2 fill-window stroke-accent stroke-2 drop-shadow-[0_0_6px_var(--color-accent)] transition-[left] duration-700 ease-in-out"
            style={{ left: `${((index + 0.5) / count) * 100}%` }}
          >
            <path d="M4 3 L18 10 L4 17 Z" />
          </svg>
        </div>
      </nav>

      <div className="flex min-h-0 flex-1">
        <div className="relative min-w-0 flex-1">
          <div ref={commentary} className="h-full overflow-y-auto">
            {/* The dark wash keeps stars from showing through the text. */}
            <article
              key={index}
              className="mx-auto min-h-full max-w-4xl bg-[linear-gradient(90deg,transparent,rgb(6_8_17/0.94)_7%_93%,transparent)] px-14 pt-10 pb-28 motion-safe:animate-rise"
            >
              <h2 className="text-2xl leading-tight font-semibold tracking-tight">{segment.title}</h2>
              <div className="mt-1.5 text-[13px] wrap-anywhere text-secondary">{segment.file}</div>

              <Part label="Context" blocks={segment.context} />
              <Part label="What changed" blocks={segment.change} />
              <Part label="Review" blocks={segment.review} highlight />
            </article>
          </div>

          <div className="absolute bottom-5 left-1/2 flex -translate-x-1/2 items-center gap-2 border border-line bg-window p-1.5 shadow-glow">
            <button className="button" onClick={() => go(index - 1)} disabled={index === 0} title="Previous (←)">
              Previous
            </button>
            <span className="caps min-w-18 text-center whitespace-nowrap text-secondary tabular-nums">
              {index + 1} of {count}
            </span>
            <button
              className="button button-primary"
              onClick={() => go(index + 1)}
              disabled={index === count - 1}
              title="Next (→)"
            >
              Next
            </button>
          </div>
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
    </div>
  );
}

function Part({ label, blocks, highlight }: { label: string; blocks: Block[]; highlight?: boolean }) {
  return (
    <section className={highlight ? "mt-9 border-l-3 border-accent bg-card p-5 shadow-glow-soft" : "mt-9"}>
      <h3 className="caps mb-2 text-accent">{label}</h3>
      {blocks.map((block, index) =>
        block.type === "markdown" ? (
          <div key={index} className="markdown">
            <Markdown components={{ a: ExternalLink }}>{block.text}</Markdown>
          </div>
        ) : (
          <CodeBlock key={index} file={block.file} diff={block.diff} rows={block.rows} />
        ),
      )}
    </section>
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
