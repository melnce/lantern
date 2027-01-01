/** The legal actions, looked up by the thing you touch. Nothing here decides what is legal. */
import type { Action, LegalAction, Ref, View } from "../engine/types.ts";

/** A card of the hand that is picked up and waits for its place. */
export type Aim = { from: Ref; kind: "attach" | "evolve" | "play" };

/** Where a card goes that needs no Pokémon: the middle of the table, or a free place on the Bench. */
export const PLAY_ZONE: Ref = "zone";

export type Touch = {
  /** Everything a thing can do that needs no target. */
  direct: Map<Ref, LegalAction[]>;
  /** Cards in the hand that go onto a Pokémon, and where they may go. */
  aim: Map<Ref, { kind: "attach" | "evolve"; to: Map<Ref, LegalAction> }>;
  attacks: Map<number, LegalAction>;
  retreat: LegalAction | null;
  end: LegalAction | null;
  done: LegalAction | null;
  /** The open choice: option i. */
  choose: Map<number, LegalAction>;
  /** The open choice, by what can be pointed at. */
  pick: Map<Ref, LegalAction>;
};

export const cardRef = (iid: number): Ref => `c:${iid}`;
export const monRef = (uid: number): Ref => `p:${uid}`;

export function indexActions(legal: LegalAction[], view: View): Touch {
  const t: Touch = { direct: new Map(), aim: new Map(), attacks: new Map(), retreat: null, end: null, done: null, choose: new Map(), pick: new Map() };
  const direct = (ref: Ref, l: LegalAction) => t.direct.set(ref, [...(t.direct.get(ref) ?? []), l]);
  const active = view.toAct == null ? null : view.players[view.toAct].active;
  for (const l of legal) {
    const a: Action = l.action;
    switch (a.a) {
      case "play":
      case "handAbility":
        direct(cardRef(a.card), l);
        break;
      case "attach":
      case "evolve": {
        const ref = cardRef(a.card);
        const entry = t.aim.get(ref) ?? { kind: a.a, to: new Map<Ref, LegalAction>() };
        entry.to.set(monRef(a.to), l);
        t.aim.set(ref, entry);
        break;
      }
      case "ability":
        direct(monRef(a.of), l);
        break;
      case "stadium":
        direct("stadium", l);
        break;
      case "retreat":
        t.retreat = l;
        if (active) direct(monRef(active.uid), l);
        break;
      case "attack":
        t.attacks.set(a.n, l);
        if (active) direct(monRef(active.uid), l);
        break;
      case "end":
        t.end = l;
        break;
      case "done":
        t.done = l;
        break;
      case "choose":
        t.choose.set(a.i, l);
        break;
    }
  }
  view.choice?.options.forEach((o, i) => {
    const l = t.choose.get(i);
    if (l && o.t === "pokemon") t.pick.set(monRef(o.uid), l);
    if (l && o.t === "card") t.pick.set(cardRef(o.iid), l);
  });
  // Of two copies in a hand the engine names one. Either may be touched.
  const named = new Map<string, Ref>();
  const hand = view.toAct == null ? [] : view.players[view.toAct].hand;
  const maps = [t.direct, t.aim, t.pick] as Array<Map<Ref, unknown>>;
  for (const c of hand) if (c.key && maps.some((m) => m.has(cardRef(c.iid)))) named.set(c.key, cardRef(c.iid));
  for (const c of hand) {
    const twin = c.key && named.get(c.key);
    if (!twin || maps.some((m) => m.has(cardRef(c.iid)))) continue;
    for (const m of maps) if (m.has(twin)) m.set(cardRef(c.iid), m.get(twin));
  }
  return t;
}

/** An open choice, sorted into what can be pointed at on the table and what has to be listed. */
export type Asked = {
  prompt: string;
  /** Option by the place it stands at. */
  onTable: Map<Ref, LegalAction>;
  listed: Array<{ action: LegalAction; key: string | null; label: string; iid: number | null; count: number; at: string }>;
};

/** `inSight`: the cards that lie open on the table for whoever chooses. */
export function readChoice(view: View, touch: Touch, inSight: Set<number>, nameOf: (key: string) => string): Asked | null {
  const { choice } = view;
  if (!choice) return null;
  const asked: Asked = { prompt: choice.prompt.replace(/ to$/, " to which Pokémon?"), onTable: new Map(), listed: [] };
  const mons = new Map(view.players.flatMap((p, seat) => [p.active, ...p.bench].flatMap((m) => (m ? [[m.uid, { m, seat }] as const] : []))));
  // All or nothing: a choice split between a dialog and the table would hide half of itself.
  const pointable = choice.options.every((o) => o.t === "pokemon" || (o.t === "card" && inSight.has(o.iid)));
  if (pointable) {
    asked.onTable = touch.pick;
    return asked;
  }
  choice.options.forEach((o, i) => {
    const action = touch.choose.get(i);
    if (!action) return;
    const at = o.t === "energy" && mons.has(o.uid) ? nameOf(mons.get(o.uid)!.m.key ?? "") : "";
    const key = o.t === "text" ? null : o.key;
    const label = o.t === "text" ? o.text : o.t === "attack" ? o.name : nameOf(o.key);
    const same = o.t === "card" ? asked.listed.find((l) => l.key === key && l.at === at) : null;
    if (same) same.count++;
    else asked.listed.push({ action, key, label, iid: o.t === "card" || o.t === "energy" ? o.iid : null, count: 1, at });
  });
  return asked;
}
