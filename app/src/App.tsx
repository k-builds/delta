import { useCallback, useEffect, useState } from "react";
import { listen } from "@tauri-apps/api/event";
import { type ReviewSummary, listReviews } from "./api";
import { ReviewView } from "./ReviewView";
import { Settings } from "./Settings";
import { Sidebar } from "./Sidebar";
import type { Flight } from "./Space";
import { calmHue } from "./findings";
import { applyTheme, loadTheme } from "./themes";

export default function App() {
  const [reviews, setReviews] = useState<ReviewSummary[]>([]);
  const [selected, setSelected] = useState<string | null>(null);
  const [settingsOpen, setSettingsOpen] = useState(false);
  // Bumped whenever a review file changes, so the open review reloads.
  const [version, setVersion] = useState(0);
  // The latest move between segments, which sets the glow colour and moves the stars.
  const [flight, setFlight] = useState<Flight>({ hue: calmHue(0), x: 0, y: 0 });
  const [theme, setTheme] = useState(loadTheme);

  useEffect(() => applyTheme(theme), [theme]);

  useEffect(() => {
    document.documentElement.style.setProperty("--hue", String(flight.hue));
  }, [flight]);

  const refresh = useCallback(async () => {
    setReviews(await listReviews());
    setVersion((v) => v + 1);
  }, []);

  useEffect(() => {
    refresh();
    const stopListening = listen("reviews-changed", refresh);
    return () => {
      stopListening.then((stop) => stop());
    };
  }, [refresh]);

  const current = reviews.some((review) => review.id === selected) ? selected : (reviews[0]?.id ?? null);

  return (
    <div className="flex h-screen overflow-hidden">
      <theme.Backdrop flight={flight} />
      <Sidebar
        reviews={reviews}
        selected={current}
        onSelect={(id) => {
          setSelected(id);
          setSettingsOpen(false);
        }}
        settingsOpen={settingsOpen}
        onSettings={() => setSettingsOpen(true)}
      />
      <main className="min-w-0 flex-1">
        {settingsOpen ? (
          <Settings theme={theme} onTheme={setTheme} />
        ) : current ? (
          <ReviewView key={current} id={current} version={version} onFly={setFlight} theme={theme} />
        ) : (
          <GettingStarted />
        )}
      </main>
    </div>
  );
}

function GettingStarted() {
  const command = "mt-2 mb-6 border border-accent bg-card shadow-glow px-4 py-3 font-mono text-[13px] whitespace-pre-wrap";
  return (
    <div data-tauri-drag-region className="flex h-full items-center justify-center px-8">
      <div className="w-full max-w-lg">
        <h1 className="mb-6 text-[28px] font-semibold tracking-tight">No reviews yet</h1>
        <p>Connect your coding agent to Delta once:</p>
        <pre className={command}>claude mcp add delta -- delta-mcp</pre>
        <p>Then ask it for a review:</p>
        <pre className={command}>Review https://github.com/owner/repo/pull/123 with delta</pre>
        <p className="text-[13px] text-secondary">Reviews appear here as soon as the agent submits them.</p>
      </div>
    </div>
  );
}
