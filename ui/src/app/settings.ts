import { createStore, type Store } from "../lib/store.ts";
import { load, save } from "../lib/storage.ts";
import type { Seat } from "../engine/types.ts";

export type Mode = "vs-bot" | "both" | "watch";
export type Settings = {
  mode: Mode;
  decks: [string, string];
  /** Strength per seat. Against the bot only the second one counts. */
  bots: [string, string];
  first: "coin" | Seat;
  showBotHand: boolean;
  /** Turn the table to whoever moves, when you play both sides. */
  turnTable: boolean;
  /** 1 slow … 5 at once. */
  speed: number;
  art: boolean;
  sound: boolean;
  /** Pasted deck lists. */
  own: Array<{ id: string; name: string; text: string }>;
};

const START: Settings = {
  mode: "vs-bot", decks: ["", ""], bots: ["", ""], first: "coin",
  showBotHand: false, turnTable: true, speed: 3, art: true, sound: true, own: [],
};

export type SettingsStore = Store<Settings>;

export function openSettings(): SettingsStore {
  const store = createStore<Settings>({ ...START, ...load<Partial<Settings>>("settings", {}) });
  store.subscribe(() => save("settings", store.get()));
  return store;
}

/** Pause after a move that somebody else made, in milliseconds. */
export const pause = (speed: number): number => [0, 2200, 1300, 750, 320, 0][speed] ?? 750;
