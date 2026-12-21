// The app's only link to Rust: these types mirror delta-core's, and each function is one command.

import { invoke } from "@tauri-apps/api/core";

export type Row = { kind: "same" | "added" | "removed"; line: number; text: string };

export type Block =
  | { type: "markdown"; text: string }
  | { type: "code"; file: string; diff: boolean; rows: Row[] };

export type Segment = {
  title: string;
  file: string;
  lines: [number, number];
  context: Block[];
  change: Block[];
  review: Block[];
  /** The segment's changes that none of its parts show. */
  hidden: Block[];
  /** Null in reviews written before Delta recorded findings. */
  findings: Finding[] | null;
};

export type Finding = { kind: "bug" | "risk" | "question" | "nit"; summary: string; existed_before: boolean };

export type Review = {
  id: string;
  title: string;
  url: string | null;
  repo: string;
  source_branch: string;
  target_branch: string;
  created_at: string;
  segments: Segment[];
  /** Full rows of each segment's file, for the full-file panel. */
  files: Record<string, Row[]>;
};

export type ReviewSummary = Omit<Review, "segments" | "files">;

export type Host = { host: string; has_token: boolean };

export const listReviews = () => invoke<ReviewSummary[]>("list_reviews");
export const openReview = (id: string) => invoke<Review>("open_review", { id });
/** Whether the merge request has new commits since the review. Fails when offline or without access. */
export const isOutdated = (id: string) => invoke<boolean>("is_outdated", { id });
export const deleteReview= (id: string) => invoke<void>("delete_review", { id });
export const listHosts= () => invoke<Host[]>("list_hosts");
/** An empty token removes the host's token. */
export const saveToken = (host: string, token: string) => invoke<void>("save_token", { host, token });
