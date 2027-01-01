/** Every move of the match, one strip each. A strip leads back to its moment. */
import { useEffect, useRef } from "preact/hooks";
import { useStore } from "../lib/store.ts";
import type { Seat } from "../engine/types.ts";
import { counted, type Line } from "../model/log.ts";
import { useApp } from "./context.ts";

export function Log() {
  const { match, settings } = useApp();
  const { steps, at, branches, config } = useStore(match.state, (s) => s);
  useStore(settings, (s) => s.showBotHand);
  const list = useRef<HTMLOListElement>(null);
  useEffect(() => {
    list.current?.querySelector("[data-now]")?.scrollIntoView({ block: "nearest" });
  }, [at, steps, config]);
  // What a card asks for belongs to the card: one strip from playing it to its last choice.
  type Strip = { first: number; last: number; by: Seat | null; lines: Line[]; turn: Line | null };
  const strips: Strip[] = [];
  steps.forEach((step, i) => {
    const said = match.lines(i);
    const choice = step.action?.a === "choose" || step.action?.a === "done";
    let open = strips.at(-1);
    if (!choice || !open || open.turn || open.by !== step.by) {
      open = { first: i, last: i, by: step.by, lines: [], turn: null };
      strips.push(open);
    }
    open.last = i;
    for (const line of said) {
      if (line.tone === "turn") strips.push((open = { first: i, last: i, by: step.by, lines: [], turn: line }));
      else {
        if (open.turn) strips.push((open = { first: i, last: i, by: step.by, lines: [], turn: null }));
        open.lines.push(line);
      }
    }
  });
  const told = strips.filter((s) => s.turn || s.lines.length);
  const now = told.findLast((s) => s.first <= at);
  return (
    <div class="log">
      {branches.length > 0 && (
        <div class="lines">
          {branches.map((b, i) => (
            <button type="button" key={b.name} onClick={() => match.swapLine(i)} title="Put this line on the table and keep the present one here">
              {b.name}
            </button>
          ))}
        </div>
      )}
      <ol ref={list}>
        {told.map((s, n) => s.turn
          ? <li key={n} class="log-turn" data-now={s === now || undefined}>{s.turn.text}</li>
          : (
            <li key={n} data-by={s.by ?? undefined} data-now={s === now || undefined} data-ahead={s.first > at || undefined}>
              <button type="button" onClick={() => match.goTo(s.last)} title="Go back to this moment">
                {counted(s.lines).map((l, i) => <span key={i} data-tone={l.tone} data-read={l.key ?? undefined}>{l.text}</span>)}
              </button>
            </li>
          ))}
      </ol>
    </div>
  );
}
