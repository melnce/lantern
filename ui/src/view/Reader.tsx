/** A card held up to be read, and the text of a card. */
import type { ComponentChildren } from "preact";
import { useStore } from "../lib/store.ts";
import type { Card, Pokemon } from "../engine/types.ts";
import { monRef } from "../model/actions.ts";
import { movesOf } from "../model/attacks.ts";
import { Art, CardFace } from "./CardFace.tsx";
import { useApp } from "./context.ts";
import { KindGlyph, Orb, TypeGlyph } from "./glyphs.tsx";

export function Reader() {
  const { engine, screen, match } = useApp();
  const read = useStore(screen, (s) => s.read);
  useStore(match.state, (s) => s.at);
  if (!read) return null;
  const view = match.step?.all;
  const mon = read.ref?.startsWith("p:")
    ? view?.players.flatMap((p) => [p.active, ...p.bench]).find((m) => m && monRef(m.uid) === read.ref) ?? null
    : null;
  const words = mon ? [...mon.conditions.map((c) => c[0]!.toUpperCase() + c.slice(1)), ...mon.effects, ...mon.tools.flatMap((t) => (t.key ? [engine.card(t.key).name] : []))] : [];
  return (
    <aside class="reader" data-pinned={read.pinned || undefined}>
      <CardFace card={engine.card(read.key)} large />
      {words.length > 0 && <ul class="text-now">{words.map((w) => <li key={w}>{w}</li>)}</ul>}
    </aside>
  );
}

type Use = (() => void) | null;

/** `ability` and `attack` turn the lines that can be used now into buttons. */
export function CardText({ card, mon = null, ability, attack }: { card: Card; mon?: Pokemon | null; ability?(i: number): Use; attack?(n: number): Use }) {
  const { engine } = useApp();
  const under = mon?.cards.slice(0, -1).flatMap((c) => (c.key ? [engine.card(c.key).name] : [])) ?? [];
  const attacks = mon?.attacks.length ? movesOf(mon, (key) => engine.card(key)) : card.attacks.map((a, n) => ({ ...a, n, from: null }));
  return (
    <article class="text" data-type={card.type ?? "none"}>
      <header>
        <span class="text-glyph"><KindGlyph card={card} /></span>
        <div>
          <h2>{card.name}</h2>
          <p>{card.sub}{card.from ? `, from ${card.from}` : ""}</p>
        </div>
        {card.hp ? <b class="text-hp">{mon ? `${mon.hp}/${mon.maxHp}` : card.hp}<small>HP</small></b> : null}
      </header>
      <Art card={card} class="text-print" />
      {mon && (mon.effects.length > 0 || mon.conditions.length > 0 || mon.tools.length > 0 || under.length > 0) && (
        <ul class="text-now">
          {[...mon.conditions.map((c) => c[0]!.toUpperCase() + c.slice(1)), ...mon.effects].map((e) => <li key={e}>{e}</li>)}
          {mon.tools.map((t) => t.key && <li key={t.iid}>{engine.card(t.key).name}: {engine.card(t.key).text}</li>)}
          {under.length > 0 && <li>Evolved from {under.join(", ")}</li>}
        </ul>
      )}
      {card.abilities.map((a, i) => (
        <Part key={a.name} use={ability?.(i) ?? null}><h3><i>Ability</i> {a.name}</h3><p>{a.text}</p></Part>
      ))}
      {attacks.map((a) => (
        <Part key={a.n} use={attack?.(a.n) ?? null}>
          <h3><span class="cost">{a.cost.map((t, i) => <Orb key={i} type={t} />)}</span> {a.name} <b>{a.damage}</b></h3>
          {a.from && <p class="part-from">Copied from {a.from}</p>}
          {a.text && <p>{a.text}</p>}
        </Part>
      ))}
      {card.text && <section><p>{card.text}</p></section>}
      {card.kind === "pokemon" && (
        <footer>
          <span>Weak to {card.weakness ? <Orb type={card.weakness} /> : "nothing"}</span>
          {card.resistance && <span>Resists <Orb type={card.resistance} /></span>}
          <span>Retreat {(mon?.retreatCost ?? card.retreat) > 0 ? Array.from({ length: mon?.retreatCost ?? card.retreat }, (_, i) => <span class="orb" data-type="colorless" key={i}><TypeGlyph type="colorless" /></span>) : "free"}</span>
          {card.prizes > 1 && <span>{card.prizes} Prizes</span>}
        </footer>
      )}
    </article>
  );
}

function Part({ use, children }: { use: Use; children: ComponentChildren }) {
  return use ? <button type="button" class="part" onClick={use}>{children}</button> : <section>{children}</section>;
}
