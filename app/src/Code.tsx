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

/** A snippet inside the commentary. A diff glows and shows +/− with coloured backgrounds; plain code doesn't. */
export function CodeBlock({ file, diff, rows }: { file: string; diff: boolean; rows: Row[] }) {
  const tokens = useTokens(rows, file);
  return (
    <figure className={`relative mt-7 mb-5 border bg-card ${diff ? "border-accent shadow-glow" : "border-line shadow-glow-soft"}`}>
      {/* The name tab sits on the top edge of the frame. */}
      <figcaption
        className={`absolute -top-2.5 left-3 max-w-[90%] truncate px-2 font-mono text-[11px] leading-5 font-semibold ${
          diff ? "bg-accent text-window" : "border border-line bg-window text-secondary"
        }`}
        title={file}
      >
        {file.split("/").pop()}
      </figcaption>
      <pre className="overflow-x-auto pt-5 pb-3 font-mono text-[12.5px] leading-[1.65]">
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
