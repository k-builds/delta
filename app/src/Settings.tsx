// Tokens for GitHub and GitLab hosts. They go to the OS keychain, never to a file.

import { useEffect, useState } from "react";
import { type Host, listHosts, saveToken } from "./api";
import { THEMES, type Theme } from "./themes";

export function Settings({ theme, onTheme }: { theme: Theme; onTheme: (theme: Theme) => void }) {
  const [hosts, setHosts] = useState<Host[]>([]);
  const [newHost, setNewHost] = useState("");
  const refresh = () => listHosts().then(setHosts);

  useEffect(() => {
    refresh();
  }, []);

  return (
    <div className="h-full overflow-y-auto">
      <div data-tauri-drag-region className="h-13" />
      <div className="mx-auto max-w-2xl px-8 pb-10">
        <h1 className="mb-6 text-[28px] font-semibold tracking-tight">Settings</h1>

        <h2 className="caps mb-3 text-secondary">Theme</h2>
        <div role="radiogroup" aria-label="Theme" className="mb-10 flex gap-2">
          {THEMES.map((each) => (
            <button
              key={each.id}
              role="radio"
              aria-checked={each.id === theme.id}
              className={`button ${each.id === theme.id ? "button-primary" : ""}`}
              onClick={() => onTheme(each)}
            >
              {each.name}
            </button>
          ))}
        </div>

        <h2 className="caps mb-3 text-secondary">Tokens</h2>
        <p className="text-secondary">
          Delta reads merge requests with a personal access token per host. Tokens are stored in your system keychain.
          Public GitHub repos work without one.
        </p>
        <ul className="mt-3 mb-7 list-disc pl-5 text-[13px] text-secondary">
          <li>
            <b>GitHub:</b> a classic token with <code>repo</code>, or a fine-grained token with read access to{" "}
            <i>Pull requests</i> and <i>Contents</i>.
          </li>
          <li>
            <b>GitLab:</b> a token with <code>read_api</code>.
          </li>
        </ul>

        <div className="divide-y divide-line border border-line bg-card px-5 shadow-glow-soft">
          {hosts.map((host) => (
            <HostRow key={host.host} host={host} onSaved={refresh} />
          ))}
        </div>

        <form
          className="mt-5 flex items-center gap-2 px-5"
          onSubmit={(event) => {
            event.preventDefault();
            if (!newHost.trim()) return;
            setHosts([...hosts, { host: newHost.trim().toLowerCase(), has_token: false }]);
            setNewHost("");
          }}
        >
          <input
            className="input"
            placeholder="Add a company host, e.g. gitlab.mycompany.com"
            value={newHost}
            onChange={(event) => setNewHost(event.target.value)}
          />
          <button type="submit" className="button">
            Add Host
          </button>
        </form>
      </div>
    </div>
  );
}

function HostRow({ host, onSaved }: { host: Host; onSaved: () => void }) {
  const [token, setToken] = useState("");
  const [error, setError] = useState<string | null>(null);

  const save = async (value: string) => {
    try {
      await saveToken(host.host, value);
      setToken("");
      setError(null);
      onSaved();
    } catch (e) {
      setError(String(e));
    }
  };

  return (
    <div className="py-4">
      <div className="mb-2 flex items-baseline justify-between font-medium">
        {host.host}
        <span className={`text-xs font-normal ${host.has_token ? "text-added" : "text-secondary"}`}>
          {host.has_token ? "Token saved" : "No token"}
        </span>
      </div>
      <form
        className="flex items-center gap-2"
        onSubmit={(event) => {
          event.preventDefault();
          if (token.trim()) save(token);
        }}
      >
        <input
          type="password"
          className="input"
          placeholder={host.has_token ? "Paste a new token to replace it" : "Paste a token"}
          value={token}
          onChange={(event) => setToken(event.target.value)}
        />
        <button type="submit" className="button button-primary" disabled={!token.trim()}>
          Save
        </button>
        {host.has_token && (
          <button type="button" className="button" onClick={() => save("")}>
            Remove
          </button>
        )}
      </form>
      {error && <div className="mt-2 text-[13px] text-removed">{error}</div>}
    </div>
  );
}
