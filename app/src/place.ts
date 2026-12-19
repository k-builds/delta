// Remembers which step the reader reached in each review.

import type { Review } from "./api";

const keyFor = (review: Review) => `place:${review.id}`;

export function savePlace(review: Review, step: number) {
  localStorage.setItem(keyFor(review), JSON.stringify({ created_at: review.created_at, step }));
}

/** The saved step, or 0 if there is none or the agent has since submitted a new review. */
export function loadPlace(review: Review): number {
  const place = JSON.parse(localStorage.getItem(keyFor(review)) ?? "null");
  return place?.created_at === review.created_at ? place.step : 0;
}
