import { createContext } from "preact";
import { useContext } from "preact/hooks";
import type { Match } from "../app/match.ts";
import type { SettingsStore } from "../app/settings.ts";
import type { Engine } from "../engine/engine.ts";
import type { Ref, Seat } from "../engine/types.ts";
import type { Store } from "../lib/store.ts";

export type Panel =
  | { t: "saves" } | { t: "settings" } | { t: "pile"; seat: Seat; pile: "discard" } | { t: "deck"; id: string }
  | { t: "pick"; seat: Seat } | { t: "paste"; seat: Seat };

export type Screen = {
  /** Card whose text is open, and whether it stays. */
  read: { key: string; ref: Ref | null; pinned: boolean } | null;
  /** The Pokémon whose actions are open. */
  menu: Ref | null;
  panel: Panel | null;
  toast: string | null;
  /** The dialog of a choice is put aside to see the table. */
  aside: boolean;
  /** The list of moves is open. */
  log: boolean;
  /** A move is still being shown; the table does not listen. */
  busy: boolean;
};

export type App = { engine: Engine; match: Match; settings: SettingsStore; screen: Store<Screen>; toast(text: string): void };

export const AppContext = createContext<App | null>(null);
export const useApp = (): App => useContext(AppContext)!;
