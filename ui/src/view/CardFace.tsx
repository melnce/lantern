/** A card, drawn from its data the way a card is laid out. The printed picture lies on top when it can be loaded. */
import { useState } from "preact/hooks";
import type { Card } from "../engine/types.ts";
import { useStore } from "../lib/store.ts";
import { useApp } from "./context.ts";
import { KindGlyph, Orb } from "./glyphs.tsx";

const failed = new Set<string>();

/** The printed picture, or nothing. `large` asks for the sharper scan. */
export function Art({ card, class: cls, large }: { card: Card; class: string; large?: boolean }) {
  const on = useStore(useApp().settings, (s) => s.art);
  const [, again] = useState(0);
  const src = [large ? card.scan : null, card.image].find((s) => s && !failed.has(s));
  if (!on || !src) return null;
  return <img class={cls} src={src} alt="" draggable={false} decoding="async" onError={() => { failed.add(src); again((n) => n + 1); }} />;
}

export function CardFace({ card, large }: { card: Card; large?: boolean }) {
  const pokemon = card.kind === "pokemon";
  return (
    <span class="face" data-type={card.type ?? "none"} data-kind={card.kind} data-sub={card.sub} data-ex={card.prizes > 1 || undefined}>
      <span class="face-in">
        {!pokemon && <span class="face-strip"><i>{card.sub}</i><b>{card.kind === "energy" ? "Energy" : "Trainer"}</b></span>}
        <span class="face-head">
          {pokemon && <i>{card.sub}</i>}
          <b class="face-name">{card.name}</b>
          {card.hp ? <span class="face-hp"><small>HP</small>{card.hp}</span> : null}
          {card.type && <Orb type={card.type} />}
        </span>
        <span class="face-art"><KindGlyph card={card} /></span>
        {pokemon ? (
          <span class="face-body">
            {card.abilities.map((a) => <span class="face-ability" key={a.name}><span><i>Ability</i><b>{a.name}</b></span><small>{a.text}</small></span>)}
            {card.attacks.map((a) => (
              <span class="face-attack" key={a.name}>
                <span><span class="cost">{a.cost.map((t, i) => <Orb key={i} type={t} />)}</span><em>{a.name}</em><b>{a.damage}</b></span>
                {a.text && <small>{a.text}</small>}
              </span>
            ))}
          </span>
        ) : card.text && <span class="face-body"><small class="face-text">{card.text}</small></span>}
        {pokemon && (
          <span class="face-foot">
            <span>weakness {card.weakness && <Orb type={card.weakness} />}</span>
            <span>resistance {card.resistance && <Orb type={card.resistance} />}</span>
            <span>retreat {Array.from({ length: card.retreat }, (_, i) => <Orb key={i} type="colorless" />)}</span>
          </span>
        )}
      </span>
      <Art card={card} class="face-print" large={large} />
    </span>
  );
}

export const CardBack = () => <span class="back" aria-hidden="true" />;
