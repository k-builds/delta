// Code as the reader sees it: inline snippets in the commentary, and the full-file panel.

import { useEffect, useRef, useState } from "react";
import type { ThemedToken } from "shiki";
import type { Row } from "./api";
import { highlight } from "./highlight";

const MARKER = { same: " ", added: "+", removed: "−" };
const MARKER_COLOR = { same: "", added: "text-added", removed: "text-removed" };
const LINE_COLOR = { same: "", added: "bg-added/12", removed: "bg-removed/12" };

/** Highlighted tokens for the rows, or null while Shiki is still loading. */
function useTokens(rows: Row[], file: string) {
  const [tokens, setTokens] = useState<ThemedToken[][] | null>(null);
  useEffect(() => {
    let cancelled = false;
    setTokens(null);
    highlight(rows.map((row) => row.text), file).then((result) => {
      if (!cancelled) setTokens(result);
    });
    return () => {
      cancelled = true;
    };
  }, [rows, file]);
  return tokens;
}

function LineText({ tokens, text }: { tokens?: ThemedToken[]; text: string }) {
  if (!tokens) return <>{text || " "}</>;
  return (
    <>
      {tokens.map((token, index) => (
        <span key={index} style={{ color: token.color }}>
          {token.content}
        </span>
      ))}
      {tokens.length === 0 && " "}
    </>
  );
}

function Marker({ kind }: { kind: Row["kind"] }) {
  return <span className={`inline-block w-5 select-none ${MARKER_COLOR[kind]}`}>{MARKER[kind]}</span>;
}

/** A snippet inside the commentary. A diff glows and shows +/− with coloured backgrounds; plain code doesn't.
 *  `segmentFile` is the file the segment is about, so code from anywhere else is marked. */
export function CodeBlock({ file, diff, rows, segmentFile }: { file: string; diff: boolean; rows: Row[]; segmentFile: string }) {
  const tokens = useTokens(rows, file);
  const slash = file.lastIndexOf("/");
  const numbers = rows.map((row) => row.line);
  const [first, last] = [Math.min(...numbers), Math.max(...numbers)];
  return (
    <figure className={`mt-5 mb-5 border bg-card ${diff ? "border-accent shadow-glow" : "border-line shadow-glow-soft"}`}>
      <figcaption className="flex items-center gap-2 border-b border-line px-4 py-2 text-[13px]" title={file}>
        <FileIcon />
        <span className="shrink-0 font-semibold text-label">{file.slice(slash + 1)}</span>
        {/* The folder gives up its space first, cut from the left so the nearest folders stay. */}
        <span className="min-w-0 truncate text-secondary [direction:rtl]">
          {/* bdi keeps the slashes in place inside the right-to-left box. */}
          <bdi>{file.slice(0, slash + 1)}</bdi>
        </span>
        {file !== segmentFile && <span className="caps shrink-0 border border-warning px-1.5 text-warning">Other file</span>}
        <span className="ml-auto shrink-0 pl-3 text-xs text-secondary tabular-nums">
          {first === last ? `line ${first}` : `lines ${first}–${last}`}
        </span>
      </figcaption>
      <pre className="overflow-x-auto py-3 font-mono text-[12.5px] leading-[1.65]">
        <div className="w-max min-w-full">
          {rows.map((row, index) => (
            <div
              key={index}
              className={`px-4 ${LINE_COLOR[row.kind]} ${row.kind === "same" ? "" : "motion-safe:animate-light-up"}`}
              // Changed lines light up from top to bottom.
              style={{ animationDelay: `${300 + Math.min(index * 30, 900)}ms` }}
            >
              {diff && <Marker kind={row.kind} />}
              <LineText tokens={tokens?.[index]} text={row.text} />
            </div>
          ))}
        </div>
      </pre>
    </figure>
  );
}

function FileIcon() {
  return (
    <svg aria-hidden viewBox="0 0 16 16" className="size-4 shrink-0 text-accent" fill="none" stroke="currentColor" strokeWidth={1.3}>
      <path d="M3.5 1.5h6l3 3v10h-9z M9.5 1.5v3h3" strokeLinejoin="round" />
    </svg>
  );
}

/** The whole file with the MR's changes inline, centred on the segment's lines. */
export function FullFile({ file, rows, lines }: { file: string; rows: Row[]; lines: [number, number] }) {
  const tokens = useTokens(rows, file);
  const inSegment = (row: Row) => lines[0] <= row.line && row.line <= lines[1];
  const segmentRows = rows.flatMap((row, index) => (inSegment(row) ? [index] : []));
  const middleRow = segmentRows[Math.floor(segmentRows.length / 2)];
  const middle = useRef<HTMLDivElement>(null);

  useEffect(() => {
    middle.current?.scrollIntoView({ block: "center" });
  }, [file, lines, tokens]);

  return (
    <pre className="flex-1 overflow-auto py-2 font-mono text-xs leading-[1.65]">
      <div className="w-max min-w-full">
        {rows.map((row, index) => (
          <div
            key={index}
            ref={index === middleRow ? middle : undefined}
            className={`border-l-3 pr-4 ${LINE_COLOR[row.kind]} ${
              inSegment(row) ? "border-accent" : "border-transparent opacity-45"
            }`}
          >
            <span className="mr-3 inline-block w-11 text-right text-secondary select-none">
              {row.kind === "removed" ? "" : row.line}
            </span>
            <Marker kind={row.kind} />
            <LineText tokens={tokens?.[index]} text={row.text} />
          </div>
        ))}
      </div>
    </pre>
  );
}
