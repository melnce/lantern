/** The attacks a Pokémon has on the table: its own, and those it may copy from others. */
import { typeOf } from "../engine/catalog.ts";
import type { Card, EnergyType, Pokemon } from "../engine/types.ts";

export type Move = {
  /** What an attack action names it by. */
  n: number;
  name: string;
  /** What it costs now, not what is printed. */
  cost: EnergyType[];
  damage: string;
  text: string;
  /** The Pokémon it is copied from. */
  from: string | null;
};

export function movesOf(mon: Pokemon, cardOf: (key: string) => Card): Move[] {
  return mon.attacks.map((a, n) => {
    const card = cardOf(a.key);
    const printed = card.attacks[a.n];
    return {
      n, name: a.name, cost: a.cost.map((t) => typeOf(t) ?? "colorless"), damage: printed?.damage ?? "", text: printed?.text ?? "",
      from: a.key === mon.key ? null : card.name,
    };
  });
}
