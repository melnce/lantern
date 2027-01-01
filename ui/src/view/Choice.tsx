/** An open choice that the table cannot show by itself: cards of the deck, attacks, yes or no. */
import { useRef } from "preact/hooks";
import { useStore } from "../lib/store.ts";
import type { Asked } from "../model/actions.ts";
import type { LegalAction } from "../engine/types.ts";
import { CardFace } from "./CardFace.tsx";
import { useApp } from "./context.ts";
import { Icon } from "./glyphs.tsx";

export function ChoiceDialog({ asked, done, source, deck }: { deck: string[]; asked: Asked; done: LegalAction | null; source: string | null }) {
  const { engine, match, screen } = useApp();
  const aside = useStore(screen, (s) => s.aside);
  const row = useRef<HTMLDivElement>(null);
  if (aside) return null;
  // What fits comes first, the rest of the deck behind it, to be seen but not taken.
  const rest = [...new Set(deck)].filter((k) => !asked.listed.some((l) => l.key === k));
  const cards = asked.listed.filter((l) => l.key);
  const words = asked.listed.filter((l) => !l.key);
  const turn = (way: number) => row.current?.scrollBy({ left: way * row.current.clientWidth * 0.8, behavior: "smooth" });
  const many = cards.length + rest.length > 4;
  return (
    <div class="choice" role="dialog" aria-label={asked.prompt} data-words={!cards.length && !rest.length ? "" : undefined}>
      {(cards.length > 0 || rest.length > 0) && (
        <div class="choice-row" data-source={source ? "" : undefined}>
          {many && <button type="button" class="choice-turn" aria-label="Back" onClick={() => turn(-1)}><Icon name="back" /></button>}
          <div class="choice-cards" ref={row}>
            {cards.map((l, i) => (
              <button type="button" key={i} class="choice-card" data-read={l.key!} onClick={() => match.act(l.action)}>
                <CardFace card={engine.card(l.key!)} />
                {l.count > 1 && <b class="count">{l.count}</b>}
                {(l.at || l.label !== engine.card(l.key!).name) && <small>{l.at ? `on ${l.at}` : l.label}</small>}
              </button>
            ))}
            {rest.map((k) => {
              const n = deck.filter((x) => x === k).length;
              return <span key={k} class="choice-card" data-unfit data-read={k}><CardFace card={engine.card(k)} />{n > 1 && <b class="count">{n}</b>}</span>;
            })}
          </div>
          {many && <button type="button" class="choice-turn" aria-label="On" onClick={() => turn(1)}><Icon name="on" /></button>}
        </div>
      )}
      {source && <div class="choice-source"><CardFace card={engine.card(source)} large /></div>}
      <footer class="band">
        <h2>{asked.prompt}{cards.length === 0 && rest.length > 0 && <small>No card fits</small>}</h2>
        {words.map((l, i) => <button type="button" key={i} onClick={() => match.act(l.action)}>{l.label}</button>)}
        {done && <button type="button" class="primary" onClick={() => match.act(done)}>{done.label || "Done"}</button>}
      </footer>
      <button type="button" class="inspect" onClick={() => screen.set({ aside: true })}>Look at the table<Icon name="eye" /></button>
    </div>
  );
}
