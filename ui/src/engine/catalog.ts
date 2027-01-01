/** Reads the engine's catalogue and deck lists into what the table shows. */
import type { Attack, Card, Deck, EnergyType } from "./types.ts";

const TYPES = ["grass", "fire", "water", "lightning", "psychic", "fighting", "darkness", "metal", "dragon", "colorless"] as const;
const LETTER: Record<string, EnergyType> = {
  G: "grass", R: "fire", W: "water", L: "lightning", P: "psychic", F: "fighting", D: "darkness", M: "metal", N: "dragon", C: "colorless",
};
export function typeOf(raw: string | null | undefined): EnergyType | null {
  return raw ? LETTER[raw] ?? TYPES.find((t) => t === raw.toLowerCase()) ?? null : null;
}

type RawCard = {
  key: string; name: string; img: string | null; kind: "pokemon" | "item" | "supporter" | "stadium" | "tool" | "energy"; text: string;
  types: string[]; stage: number; hp: number; retreat: number; evolvesFrom: string | null; weakness: string | null; resistance: string | null;
  ex: boolean; mega: boolean; basic: boolean; attacks: Array<{ name: string; cost: string[]; shown: string; text: string }>;
  ability: { name: string; text: string } | null;
};
type RawDeck = { id: string; name: string; result?: string; cards: Array<{ count: number; set: string; number: string }> };

const SUB = { item: "Item", supporter: "Supporter", stadium: "Stadium", tool: "Tool" };

export function readCard(raw: RawCard): Card {
  const { kind } = raw;
  return {
    key: raw.key,
    name: raw.name,
    kind: kind === "pokemon" || kind === "energy" ? kind : "trainer",
    sub: kind === "pokemon" ? ["Basic", "Stage 1", "Stage 2"][raw.stage] ?? "Basic" : kind === "energy" ? (raw.basic ? "Basic Energy" : "Special Energy") : SUB[kind],
    type: kind === "pokemon" || kind === "energy" ? typeOf(raw.types[0]) ?? TYPES.find((t) => raw.name.toLowerCase().startsWith(t)) ?? "colorless" : null,
    hp: raw.hp || null,
    from: raw.evolvesFrom,
    prizes: raw.ex ? (raw.mega ? 3 : 2) : 1,
    abilities: raw.ability ? [raw.ability] : [],
    attacks: raw.attacks.map((a): Attack => ({ name: a.name, cost: a.cost.map((c) => typeOf(c) ?? "colorless"), damage: a.shown, text: a.text })),
    text: raw.text,
    weakness: typeOf(raw.weakness),
    resistance: typeOf(raw.resistance),
    retreat: raw.retreat,
    // The smaller of the two sizes is sharp enough and quick to load.
    image: raw.img?.replace("_hires.png", ".png") ?? null,
    scan: raw.img,
  };
}

export function readDecks(raw: RawDeck[]): Deck[] {
  return raw.map((d) => ({ id: d.id, name: d.name, note: d.result ?? "", cards: d.cards.map((c) => ({ key: `${c.set}-${c.number}`, count: c.count })) }));
}

export function readList(source: string, cards: Map<string, Card>): Deck["cards"] {
  return source.split("\n").flatMap((line) => {
    const m = /^\s*(\d+)\s+.*?\s([A-Z0-9]{2,5})\s+(\d+)\s*$/.exec(line);
    if (!m) return [];
    const key = `${m[2]}-${Number(m[3])}`;
    return cards.has(key) ? [{ key, count: Number(m[1]) }] : [];
  });
}
