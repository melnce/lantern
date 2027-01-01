import type { Engine } from "../engine/engine.ts";
import type { Card, EnergyType } from "../engine/types.ts";

/** Pokémon first, then Trainers by kind, then Energy. */
const ORDER = ["Basic", "Stage 1", "Stage 2", "Supporter", "Item", "Tool", "Stadium", "Special Energy", "Basic Energy"];

export type Count = { card: Card; count: number };

export function deckCards(engine: Engine, id: string): Count[] {
  return (engine.decks.find((d) => d.id === id)?.cards ?? [])
    .map(({ key, count }) => ({ card: engine.card(key), count }))
    .sort((a, b) => kind(a.card) - kind(b.card) || ORDER.indexOf(a.card.sub) - ORDER.indexOf(b.card.sub) || b.count - a.count);
}
const kind = (c: Card) => ["pokemon", "trainer", "energy"].indexOf(c.kind);

/** The Pokémon a deck is about: the sturdiest of those it has most of. */
export function deckAce(engine: Engine, id: string): Card | null {
  const mons = deckCards(engine, id).filter((c) => c.card.kind === "pokemon");
  return mons.sort((a, b) => b.card.prizes * Math.min(b.count, 3) - a.card.prizes * Math.min(a.count, 3) || (b.card.hp ?? 0) - (a.card.hp ?? 0))[0]?.card ?? null;
}

export function deckType(engine: Engine, id: string): EnergyType {
  return deckAce(engine, id)?.type ?? "colorless";
}
