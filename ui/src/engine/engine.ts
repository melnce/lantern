/** The one place that knows how to reach the rules engine. */
import type { Card, Deck, Game, Policy, Seat, LegalAction, Action } from "./types.ts";

export interface Engine {
  cards: Map<string, Card>;
  decks: Deck[];
  policies: Policy[];
  card(key: string): Card;
  /** A bundled deck's id as it is, a pasted deck's list. */
  deckText(id: string): string;
  /** What a pasted list holds, for showing it. */
  readDeck(own: { id: string; name: string; text: string }): Deck;
  /** Throws if the list cannot be played. */
  create(seed: string, deckA: string, deckB: string, first: "coin" | Seat): Game;
  load(snapshot: string): Game;
  /** A position written by hand, in the engine's format. */
  fromPosition(json: string): Game;
}

export interface Thinker {
  think(game: Game, policy: string, seed: string): Promise<Action>;
}

/** A card the catalogue does not have still gets a face. */
export const unknownCard = (key: string): Card => ({
  key, name: key, kind: "trainer", sub: "Item", type: null, hp: null, from: null, prizes: 1, abilities: [], attacks: [],
  text: "", weakness: null, resistance: null, retreat: 0, image: null, scan: null,
});

/** `?sample=1`: a made-up position that shows the table and plays nothing. */
export async function openSample(): Promise<{ engine: Engine; thinker: Thinker }> {
  const { SAMPLE, SAMPLE_CARDS, SAMPLE_LEGAL } = await import("./fixtures.ts");
  const cards = new Map(SAMPLE_CARDS.map((c) => [c.key, c]));
  const list = (...keys: string[]) => keys.map((key) => ({ key, count: 4 }));
  const game: Game = {
    view: () => SAMPLE,
    legal: (): LegalAction[] => SAMPLE_LEGAL,
    apply: () => [],
    startEvents: () => [],
    clone: () => game,
    snapshot: () => "{}",
    free: () => {},
  };
  return {
    engine: {
      cards,
      decks: [
        { id: "drag", name: "Dragapult ex", note: "", cards: list("TWM-128", "TWM-129", "TWM-130", "TWM-95", "MEG-131", "MEG-114", "MEE-13") },
        { id: "luc", name: "Mega Lucario ex", note: "", cards: list("MEG-76", "MEG-77", "MEG-74", "MEG-75", "MEG-119", "MEE-14") },
      ],
      policies: [{ id: "simple", name: "Simple", note: "Plays by rules of thumb" }],
      card: (key) => cards.get(key) ?? unknownCard(key),
      deckText: (id) => id,
      readDeck: (own) => ({ id: own.id, name: own.name, note: "", cards: [] }),
      create: () => game,
      load: () => game,
      fromPosition: () => game,
    },
    thinker: { think: async () => ({ a: "end" }) },
  };
}
