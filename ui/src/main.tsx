import { render } from "preact";
import { useEffect, useRef } from "preact/hooks";
import "@fontsource/cabin/latin-400.css";
import "@fontsource/cabin/latin-600.css";
import "@fontsource/cabin/latin-700.css";
import "@fontsource/cabin-condensed/latin-600.css";
import "@fontsource/cabin-condensed/latin-700.css";
import "./styles/index.css";
import { Match } from "./app/match.ts";
import { bindPointer } from "./app/pointer.ts";
import { rememberLast } from "./app/saves.ts";
import { openSettings } from "./app/settings.ts";
import { openSample } from "./engine/engine.ts";
import { openWasm } from "./engine/wasm.ts";
import { createStore, useStore } from "./lib/store.ts";
import { AppContext, useApp, type App, type Screen } from "./view/context.ts";
import { Panels } from "./view/Panels.tsx";
import { Setup } from "./view/Setup.tsx";
import { Table } from "./view/Table.tsx";

function Shell() {
  const app = useApp();
  const root = useRef<HTMLDivElement>(null);
  const playing = useStore(app.match.state, (s) => s.config != null);
  const toast = useStore(app.screen, (s) => s.toast);
  useEffect(() => bindPointer(root.current!, app), []);
  return (
    <div ref={root} class="shell">
      {playing ? <Table /> : <Setup />}
      <Panels />
      {toast && <div class="toast" role="status">{toast}</div>}
    </div>
  );
}

async function boot(): Promise<void> {
  const host = document.getElementById("app")!;
  try {
    const sample = new URLSearchParams(location.search).has("sample");
    const { engine, thinker } = sample ? await openSample() : await openWasm();
    const settings = openSettings();
    const fix = (ids: [string, string], known: Array<{ id: string }>): [string, string] =>
      ids.map((id, i) => (known.some((k) => k.id === id) ? id : known[i % known.length]!.id)) as [string, string];
    const own = () => {
      engine.decks.splice(0, engine.decks.length, ...engine.decks.filter((d) => !d.id.startsWith("own-")), ...settings.get().own.map((o) => engine.readDeck(o)));
    };
    own();
    settings.subscribe(own);
    settings.set({ decks: fix(settings.get().decks, engine.decks), bots: settings.get().bots.map((id) => (engine.policies.some((p) => p.id === id) ? id : engine.policies.find((p) => p.id === "search")?.id ?? engine.policies[0]!.id)) as [string, string] });
    const match = new Match(engine, thinker, settings);
    const screen = createStore<Screen>({ read: null, menu: null, panel: null, toast: null, aside: false, log: false, busy: false });
    let timer = 0;
    const toast = (text: string) => {
      clearTimeout(timer);
      screen.set({ toast: text });
      timer = window.setTimeout(() => screen.set({ toast: null }), 4200);
    };
    match.onError = toast;
    // The game on the table survives a closed tab.
    let remember = 0;
    match.state.subscribe(() => {
      clearTimeout(remember);
      const { config, steps } = match.state.get();
      if (!config || steps.length < 2 || sample) return;
      remember = window.setTimeout(() => match.step && rememberLast(match.save(`${config.deckNames[0]} vs ${config.deckNames[1]}`)), 600);
    });
    const app: App = { engine, match, settings, screen, toast };
    render(<AppContext.Provider value={app}><Shell /></AppContext.Provider>, host);
    (window as unknown as { lantern: App }).lantern = app;
  } catch (err) {
    console.error(err);
    host.textContent = `The table could not be opened: ${err instanceof Error ? err.message : String(err)}`;
  }
}
void boot();
