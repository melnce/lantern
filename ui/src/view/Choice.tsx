/** An open choice that the table cannot show by itself: cards of the deck, attacks, yes or no. */
import { useState } from "preact/hooks";
import { useStore } from "../lib/store.ts";
import type { Asked } from "../model/actions.ts";
import type { LegalAction } from "../engine/types.ts";
import { CardFace } from "./CardFace.tsx";
import { useApp } from "./context.ts";

export function ChoiceDialog({ asked, done, source, deck }: { deck: string[]; asked: Asked; done: LegalAction | null; source: string | null }) {
  const { engine, match, screen } = useApp();
  const aside = useStore(screen, (s) => s.aside);
  const [all, setAll] = useState(false);
  if (aside) return null;
  const rest = all ? [...new Set(deck)].filter((k) => !asked.listed.some((l) => l.key === k)) : [];
  const cards = asked.listed.filter((l) => l.key);
  const words = asked.listed.filter((l) => !l.key);
  return (
    <div class="choice" role="dialog" aria-label={asked.prompt}>
      <header>
        <h2>{asked.prompt}</h2>
        {source && <p data-read={source}>{engine.card(source).name}</p>}
        {deck.length > 0 && <button type="button" class="quiet" aria-pressed={all} onClick={() => setAll(!all)}>{all ? "Only what fits" : "The whole deck"}</button>}
        <button type="button" class="quiet" onClick={() => screen.set({ aside: true })}>Look at the table</button>
      </header>
      {cards.length > 0 && (
        <div class="choice-cards">
          {cards.map((l, i) => (
            <button type="button" key={i} class="choice-card" data-read={l.key!} onClick={() => match.act(l.action)}>
              <CardFace card={engine.card(l.key!)} />
              {l.count > 1 && <b class="choice-count">×{l.count}</b>}
              {(l.at || l.label !== engine.card(l.key!).name) && <small>{l.at ? `on ${l.at}` : l.label}</small>}
            </button>
          ))}
          {rest.map((k) => (
            <span key={k} class="choice-card" data-unfit data-read={k}><CardFace card={engine.card(k)} />
              {deck.filter((x) => x === k).length > 1 && <b class="choice-count">×{deck.filter((x) => x === k).length}</b>}</span>
          ))}
        </div>
      )}
      {(words.length > 0 || done) && (
        <footer>
          {words.map((l, i) => <button type="button" key={i} onClick={() => match.act(l.action)}>{l.label}</button>)}
          {done && <button type="button" class="primary" onClick={() => match.act(done)}>{done.label || "Done"}</button>}
        </footer>
      )}
    </div>
  );
}
