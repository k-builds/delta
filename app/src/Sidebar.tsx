// Reviews grouped by repo, each showing its source → target branches.

import { useState } from "react";
import { type ReviewSummary, deleteReview } from "./api";

type Props = {
  reviews: ReviewSummary[];
  selected: string | null;
  onSelect: (id: string) => void;
  settingsOpen: boolean;
  onSettings: () => void;
};

const ITEM = "block w-full border px-3 py-2 text-left text-[13px] leading-snug transition";
const SELECTED = "border-accent bg-card shadow-glow";
const UNSELECTED = "border-transparent hover:border-line hover:bg-fill";

export function Sidebar({ reviews, selected, onSelect, settingsOpen, onSettings }: Props) {
  const repos = Map.groupBy(reviews, (review) => review.repo);

  return (
    <aside className="flex w-68 shrink-0 flex-col border-r border-line bg-window/50">
      {/* Room for the window's close/minimise buttons. Dragging here moves the window. */}
      <div data-tauri-drag-region className="h-13 shrink-0" />

      <div className="flex-1 overflow-y-auto px-2.5">
        {[...repos].map(([repo, repoReviews]) => (
          <section key={repo} className="mb-5">
            <h2 className="truncate px-3 pb-2 text-[11px] font-semibold text-secondary" title={repo}>
              {repo}
            </h2>
            {repoReviews.map((review) => (
              <ReviewItem
                key={review.id}
                review={review}
                isSelected={review.id === selected && !settingsOpen}
                onSelect={() => onSelect(review.id)}
              />
            ))}
          </section>
        ))}
      </div>

      <div className="p-2.5">
        <button className={`${ITEM} ${settingsOpen ? SELECTED : UNSELECTED}`} onClick={onSettings}>
          Settings
        </button>
      </div>
    </aside>
  );
}

function ReviewItem({ review, isSelected, onSelect }: { review: ReviewSummary; isSelected: boolean; onSelect: () => void }) {
  const [confirming, setConfirming] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const detail = "truncate text-[11px] text-secondary";

  if (confirming) {
    return (
      <div className="border border-removed bg-card px-3 py-2 text-[13px] leading-snug">
        <div className="truncate font-medium">{review.title}</div>
        <div className="text-[11px] wrap-anywhere text-secondary">{error ?? "Delete this review? This can't be undone."}</div>
        <div className="mt-2 flex gap-2">
          <button
            className="button border-removed text-removed"
            onClick={() => deleteReview(review.id).catch((e) => setError(String(e)))}
          >
            Delete
          </button>
          <button
            className="button"
            autoFocus
            onClick={() => {
              setConfirming(false);
              setError(null);
            }}
          >
            Cancel
          </button>
        </div>
      </div>
    );
  }

  return (
    <div className="group relative">
      <button className={`${ITEM} ${isSelected ? SELECTED : UNSELECTED}`} onClick={onSelect} title={review.title}>
        <div className="truncate font-medium">{review.title}</div>
        <div className={detail}>
          {review.source_branch} → {review.target_branch}
        </div>
        <div className={detail}>
          {new Date(review.created_at).toLocaleString([], { dateStyle: "medium", timeStyle: "short" })}
        </div>
      </button>
      {/* Sits beside the date, and shows on hover or keyboard focus. */}
      <button
        className="caps absolute right-1 bottom-1 px-2 py-1 text-secondary opacity-0 transition group-hover:opacity-100 hover:text-removed focus-visible:opacity-100"
        onClick={() => setConfirming(true)}
        aria-label={`Delete ${review.title}`}
      >
        Delete
      </button>
    </div>
  );
}
