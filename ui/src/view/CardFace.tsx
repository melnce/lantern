/** A card, drawn from its data. The printed picture lies on top when it can be loaded. */
import { useState } from "preact/hooks";
import type { Card } from "../engine/types.ts";
import { useStore } from "../lib/store.ts";
import { useApp } from "./context.ts";
import { KindGlyph, Orb } from "./glyphs.tsx";

const failed = new Set<string>();

/** The printed picture, or nothing. */
export function Art({ card, class: cls }: { card: Card; class: string }) {
  const on = useStore(useApp().settings, (s) => s.art);
  const [, again] = useState(0);
  if (!on || !card.image || failed.has(card.image)) return null;
  return (
    <img class={cls} src={card.image} alt="" draggable={false} decoding="async"
      onError={() => { failed.add(card.image!); again((n) => n + 1); }} />
  );
}

export function CardFace({ card }: { card: Card }) {
  return (
    <span class="face" data-type={card.type ?? "none"} data-kind={card.kind} data-sub={card.sub}>
      <span class="face-head">
        <b class="face-name">{card.name}</b>
        {card.hp ? <span class="face-hp">{card.hp}</span> : null}
      </span>
      <span class="face-art"><KindGlyph card={card} /></span>
      {card.kind === "pokemon" ? (
        <span class="face-body">
          {card.abilities.map((a) => <span class="face-ability" key={a.name}>{a.name}</span>)}
          {card.attacks.map((a) => (
            <span class="face-attack" key={a.name}>
              <span class="cost">{a.cost.map((t, i) => <Orb key={i} type={t} />)}</span>
              <b>{a.damage}</b>
            </span>
          ))}
        </span>
      ) : (
        <span class="face-body face-sub">{card.sub}</span>
      )}
      <Art card={card} class="face-print" />
    </span>
  );
}

export const CardBack = () => <span class="back" aria-hidden="true" />;
