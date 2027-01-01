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

/** The Pokémon a deck is about: the first one its name mentions, or else the sturdiest of those it has most of. */
export function deckAce(engine: Engine, id: string): Card | null {
  const title = engine.decks.find((d) => d.id === id)?.name.toLowerCase() ?? "";
  const place = (c: Card) => {
    const at = title.indexOf(c.name.toLowerCase().replace(/ ex$/, ""));
    return at < 0 ? Infinity : at;
  };
  const weight = ({ card, count }: Count) => card.prizes * Math.min(count, 3);
  const mons = deckCards(engine, id).filter((c) => c.card.kind === "pokemon");
  mons.sort((a, b) => weight(b) - weight(a) || (b.card.hp ?? 0) - (a.card.hp ?? 0));
  const named = mons.filter((c) => place(c.card) < Infinity).sort((a, b) => place(a.card) - place(b.card));
  return (named[0] ?? mons[0])?.card ?? null;
}

export function deckType(engine: Engine, id: string): EnergyType {
  return deckAce(engine, id)?.type ?? "colorless";
}
