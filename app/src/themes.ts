// The looks Delta can wear. Everything else in the app is shared; a theme only supplies these pieces.

import type { ComponentType } from "react";
import type { Finding, Segment } from "./api";
import { Badge as ChessBadge, Board, Rank, Tally, findingLook as chessFinding, segmentLook as chessSegment } from "./Chess";
import { Constellation, type Star } from "./Constellation";
import { LOOKS, type Look, lookOf } from "./findings";
import { type Flight, Space } from "./Space";

export type ProgressProps = {
  segments: Segment[];
  stars: Star[];
  /** Equal to the number of segments once the review is finished. */
  segment: number;
  part: number;
  onOpen: (segment: number) => void;
};

export type Theme = {
  id: "space" | "chess";
  name: string;
  Backdrop: ComponentType<{ flight: Flight }>;
  /** The strip above the text that shows every segment and where you are. */
  Progress: ComponentType<ProgressProps>;
  /** Whether the progress strip opens up to half the window at the end. */
  tallAtEnd: boolean;
  segmentLook: (segment: Segment, index: number) => Look;
  findingLook: (kind: Finding["kind"]) => Look;
  Badge: ComponentType<{ look: Look }>;
  /** Shown above the findings list at the end. */
  Tally?: ComponentType<{ segments: Segment[] }>;
};

export const THEMES: Theme[] = [
  {
    id: "space",
    name: "Space",
    Backdrop: Space,
    Progress: Constellation,
    tallAtEnd: true,
    segmentLook: lookOf,
    findingLook: (kind) => LOOKS[kind],
    Badge: ({ look }) => look.mark,
  },
  {
    id: "chess",
    name: "Chess",
    Backdrop: Board,
    Progress: Rank,
    tallAtEnd: false,
    segmentLook: chessSegment,
    findingLook: chessFinding,
    Badge: ChessBadge,
    Tally,
  },
];

const KEY = "delta-theme";

export const loadTheme = () => THEMES.find((theme) => theme.id === localStorage.getItem(KEY)) ?? THEMES[0];

export function applyTheme(theme: Theme) {
  localStorage.setItem(KEY, theme.id);
  document.documentElement.dataset.theme = theme.id;
}
