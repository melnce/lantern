/** What happened, in words. Written from the engine's events, never from hidden cards. */
import type { GameEvent, Seat, View } from "../engine/types.ts";

export type Line = { text: string; tone: "plain" | "hit" | "ko" | "turn"; key: string | null };

export type Names = { seat(s: Seat): string; card(key: string): string };

const CONDITION: Record<string, string> = {
  poisoned: "Poisoned", burned: "Burned", asleep: "Asleep", paralyzed: "Paralyzed", confused: "Confused",
};

/** `sees(seat)`: may the person at this screen see what only that player may? */
export function linesOf(events: GameEvent[], before: View, after: View, names: Names, sees: (s: Seat) => boolean): Line[] {
  const mons = new Map<number, string>();
  for (const v of [after, before])
    for (const p of v.players) for (const m of [p.active, ...p.bench]) if (m?.key) mons.set(m.uid, names.card(m.key));
  const mon = (uid?: number) => (uid == null ? "a Pokémon" : mons.get(uid) ?? "a Pokémon");
  const was = (uid?: number) => {
    const key = before.players.flatMap((p) => [p.active, ...p.bench]).find((m) => m?.uid === uid)?.key;
    return key ? names.card(key) : "A Pokémon";
  };
  const lines: Line[] = [];
  const say = (text: string, key: string | null = null, tone: Line["tone"] = "plain") => lines.push({ text, key, tone });
  const draws = new Map<Seat, number>();
  const drawn = new Map<Seat, string[]>();
  const again = new Set<Seat>();
  const used = new Set<number>(before.resolving ? [before.resolving.iid] : []);
  let fallen = false;

  // Cards drawn one by one are told in one line, before whatever comes next.
  const flush = () => {
    const draw = (s: Seat) => `${names.seat(s)} ${names.seat(s) === "You" ? "draw" : "draws"}`;
    for (const [s, cards] of drawn) say(`${draw(s)} ${cards.join(", ")}`);
    for (const [s, n] of draws) say(`${draw(s)} ${n === 1 ? "a card" : `${n} cards`}`);
    drawn.clear();
    draws.clear();
  };

  for (const e of events) {
    if (e.e !== "draw" && e.e !== "shuffle") flush();
    const open = e.private == null || sees(e.private);
    const key = open ? e.key ?? null : null;
    const card = key ? names.card(key) : "a card";
    const who = e.p == null ? "" : names.seat(e.p);
    const you = who === "You";
    const v = (verb: string) => (you ? verb.replace(/(?<=ch)es$|s$/, "") : verb);
    if (e.e === "play" || e.e === "stadium") used.add(e.iid!);
    if (e.e === "ko") fallen = true;
    switch (e.e) {
      case "turn":
        say(`Turn ${e.n ?? after.turn}, ${names.seat(e.p ?? after.active)}`, null, "turn");
        break;
      case "draw":
        if (key) drawn.set(e.p!, [...(drawn.get(e.p!) ?? []), card]);
        else if (e.p != null) draws.set(e.p, (draws.get(e.p) ?? 0) + (e.n ?? 1));
        break;
      case "play": say(`${who} ${v("plays")} ${card}`, key); break;
      case "bench": say(`${who} ${v("benches")} ${card}`, key); break;
      case "evolve": say(`${was(e.to)} evolves into ${card}`, key); break;
      case "attach": say(`${card} to ${mon(e.uid ?? e.to)}`, key); break;
      case "tool": say(`${card} to ${mon(e.uid ?? e.to)}`, key); break;
      case "ability": say(`${mon(e.uid)} uses ${e.text ?? "its Ability"}`, key); break;
      case "attack": say(`${mon(e.uid)} attacks with ${e.text ?? "an attack"}`, key, "hit"); break;
      case "damage": say(`${mon(e.uid)} takes ${e.n ?? 0}`, null, "hit"); break;
      case "counters": say(`${(e.n ?? 0) * 10} damage on ${mon(e.uid)}`, null, "hit"); break;
      case "heal": say(`${mon(e.uid)} heals ${e.n ?? 0}`); break;
      case "ko": say(`${key ? card : mon(e.uid)} is Knocked Out`, key, "ko"); break;
      case "prize": say(`${who} ${v("takes")} ${key ? card : "a Prize card"}${key ? " as a Prize" : ""}`, key, "ko"); break;
      // A Trainer goes to the discard pile once it is used, and a Pokémon that is Knocked Out takes its cards along.
      case "discard": if (!used.has(e.iid!) && !fallen) say(`${card} is discarded`, key); break;
      case "toHand": say(`${who} ${v("takes")} ${card} into the hand`, key); break;
      case "toDeck": if (key || e.n !== 0) say(key ? `${card} goes back to the deck` : `${who} ${v("puts")} ${e.n ?? 1} ${e.n === 1 ? "card" : "cards"} back into the deck`, key); break;
      case "switch": say(`${mon(e.uid)} moves to the Active Spot`); break;
      case "condition": say(`${mon(e.uid)} is now ${CONDITION[e.text ?? ""] ?? e.text ?? "affected"}`, null, "hit"); break;
      case "recover": say(`${mon(e.uid)} recovers`); break;
      case "coin": say(`Coin: ${e.text}`); break;
      case "mulligan":
        // One event for each card that is shown.
        if (!again.has(e.p!)) say(`${who} ${you ? "have" : "has"} no Basic Pokémon and ${v("draws")} a new hand`);
        again.add(e.p!);
        break;
      case "reveal": say(`${who} ${v("shows")} ${card}`, key); break;
      case "stadium": say(`${who} ${v("plays")} ${card}`, key); break;
      case "moveEnergy": say(`${card} moves to ${mon(e.to ?? e.uid)}`, key); break;
      case "effect": if (e.text) say(e.text); break;
      case "end": say(`${who} ${v("ends")} the turn`); break;
    }
  }
  flush();
  return lines;
}

/** The same words several times in a row are one line with a count. */
export function counted(lines: Line[]): Line[] {
  const out: Array<Line & { n: number }> = [];
  for (const l of lines) {
    const last = out.at(-1);
    if (last && last.text === l.text) last.n++;
    else out.push({ ...l, n: 1 });
  }
  return out.map(({ n, ...l }) => (n > 1 ? { ...l, text: `${l.text} ×${n}` } : l));
}
