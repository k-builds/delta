// Reviews grouped by repo, each showing its source → target branches.

import type { ReviewSummary } from "./api";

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
            {repoReviews.map((review) => {
              const isSelected = review.id === selected && !settingsOpen;
              const detail = "truncate text-[11px] text-secondary";
              return (
                <button
                  key={review.id}
                  className={`${ITEM} ${isSelected ? SELECTED : UNSELECTED}`}
                  onClick={() => onSelect(review.id)}
                  title={review.title}
                >
                  <div className="truncate font-medium">{review.title}</div>
                  <div className={detail}>
                    {review.source_branch} → {review.target_branch}
                  </div>
                  <div className={detail}>
                    {new Date(review.created_at).toLocaleString([], { dateStyle: "medium", timeStyle: "short" })}
                  </div>
                </button>
              );
            })}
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
