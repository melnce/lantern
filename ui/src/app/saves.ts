import { createStore } from "../lib/store.ts";
import { load, save } from "../lib/storage.ts";
import type { SavedGame, SavedPosition } from "./match.ts";

export type Saved = SavedGame | SavedPosition;
const KEEP = 60;

/** Games and positions kept in this browser, the newest first, and the game that was open last. */
export const saves = createStore<{ list: Saved[] }>({ list: load<Saved[]>("saves", []) });

export function keep(saved: Saved): boolean {
  const list = [saved, ...saves.get().list].slice(0, KEEP);
  saves.set({ list });
  return save("saves", list);
}

export function forget(saved: Saved): void {
  const list = saves.get().list.filter((s) => s !== saved);
  saves.set({ list });
  save("saves", list);
}

export const lastGame = (): SavedGame | null => load<SavedGame | null>("last", null);
export const rememberLast = (saved: SavedGame): void => void save("last", saved);

/** Is this a position in the engine's own format, not a game of this table? */
export function isPosition(text: string): boolean {
  try {
    const data = JSON.parse(text) as { lantern?: unknown; players?: unknown };
    return data.lantern == null && Array.isArray(data.players);
  } catch {
    return false;
  }
}

/** Text of a file or a paste, checked as far as the client can. The engine has the last word on the state. */
export function parseSaved(text: string): Saved {
  let data: unknown;
  try {
    data = JSON.parse(text);
  } catch {
    throw new Error("This is not a saved game: the text is not complete.");
  }
  const s = data as Partial<SavedGame>;
  if (!s || s.lantern !== 1 || typeof s.start !== "string" || !s.config) throw new Error("This is not a game saved by this table.");
  return data as Saved;
}
