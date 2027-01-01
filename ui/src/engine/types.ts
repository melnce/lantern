/** The engine's own words (docs: engine-interface.md), and the card as the table shows it. */

export type Seat = 0 | 1;
export const other = (s: Seat): Seat => (s === 0 ? 1 : 0);

export type EnergyType =
  | "grass" | "fire" | "water" | "lightning" | "psychic"
  | "fighting" | "darkness" | "metal" | "dragon" | "colorless";

export type Attack = { name: string; cost: EnergyType[]; damage: string; text: string };

export type Card = {
  key: string;
  name: string;
  kind: "pokemon" | "trainer" | "energy";
  /** Basic, Stage 1, Stage 2, Item, Supporter, Stadium, Tool, Basic Energy, Special Energy. */
  sub: string;
  type: EnergyType | null;
  hp: number | null;
  from: string | null;
  /** Prize cards it gives up. */
  prizes: number;
  abilities: Array<{ name: string; text: string }>;
  attacks: Attack[];
  text: string;
  weakness: EnergyType | null;
  resistance: EnergyType | null;
  retreat: number;
  /** The picture as it is shown on the table, and the same one sharper. */
  image: string | null;
  scan: string | null;
};

export type Deck = { id: string; name: string; note: string; cards: Array<{ key: string; count: number }> };
export type Policy = { id: string; name: string; note: string };

export type Action =
  | { a: "play"; card: number }
  | { a: "attach"; card: number; to: number }
  | { a: "evolve"; card: number; to: number }
  | { a: "ability"; of: number }
  | { a: "handAbility"; card: number }
  | { a: "stadium" }
  | { a: "retreat" }
  | { a: "attack"; n: number }
  | { a: "end" }
  | { a: "choose"; i: number }
  | { a: "done" };
export type LegalAction = { action: Action; label: string };

export type CardRef = { iid: number; key: string | null };
export type Pokemon = {
  uid: number;
  key: string | null;
  cards: CardRef[];
  hp: number;
  maxHp: number;
  damage: number;
  types: string[];
  /** `units`: what the card gives now, one entry for each Energy. A type, "Any", or several types split by "|". */
  energy: Array<CardRef & { provides: string; units: string[] }>;
  /** Its own attacks, then copied ones. `key` and `n` say where each is printed, `cost` is what it costs now. */
  attacks: Array<{ key: string; n: number; name: string; cost: string[] }>;
  tools: CardRef[];
  conditions: string[];
  effects: string[];
  retreatCost: number;
  weakness: string | null;
  abilityUsed: boolean;
  abilityOff: boolean;
  hidden: boolean;
};
export type PlayerView = {
  hand: CardRef[];
  deckCount: number;
  prizes: CardRef[];
  discard: CardRef[];
  deck: CardRef[];
  active: Pokemon | null;
  bench: Pokemon[];
  benchMax: number;
  supporterUsed: boolean;
  energyUsed: boolean;
  retreated: boolean;
  stadiumPlayed: boolean;
  stadiumUsed: boolean;
  itemsLocked: boolean;
};
export type Option =
  | { t: "card"; iid: number; key: string }
  | { t: "pokemon"; uid: number; key: string }
  | { t: "energy"; iid: number; key: string; uid: number }
  | { t: "attack"; key: string; n: number; name: string }
  | { t: "text"; text: string };
export type Choice = {
  player: Seat;
  kind: string;
  prompt: string;
  source: CardRef | null;
  canDone: boolean;
  options: Option[];
  hidden?: boolean;
};
export type View = {
  turn: number;
  active: Seat;
  first: Seat | null;
  phase: "setup" | "main" | "over";
  toAct: Seat | null;
  result: null | { winner: Seat | null; reason: string };
  stadium: null | { iid: number; key: string; owner: Seat };
  resolving: null | { iid: number; key: string };
  choice: Choice | null;
  players: [PlayerView, PlayerView];
};
export type GameEvent = {
  e: string;
  p?: Seat;
  iid?: number;
  key?: string;
  uid?: number;
  to?: number;
  n?: number;
  text?: string;
  private?: Seat;
};

/** A game as the client holds it: parsed, and never changed once it is in the history. */
export interface Game {
  view(viewer: Seat | -1): View;
  legal(): LegalAction[];
  apply(action: Action): GameEvent[];
  /** The coin flip and the draws before anybody did something. */
  startEvents(): GameEvent[];
  clone(): Game;
  snapshot(): string;
  free(): void;
}

/** A thing on the table: `c:12` a card by its iid, `p:7` a Pokémon in play by its uid, `stadium`, `deck:0`, `discard:0`. */
export type Ref = string;
