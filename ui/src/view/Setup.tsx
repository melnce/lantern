/** Before a match: the same mat, with both sides waiting for a deck. */
import { useState } from "preact/hooks";
import { useStore } from "../lib/store.ts";
import { randomSeed } from "../app/match.ts";
import { lastGame } from "../app/saves.ts";
import type { Mode } from "../app/settings.ts";
import type { Seat } from "../engine/types.ts";
import { deckAce, deckType } from "../model/deck.ts";
import { CardFace } from "./CardFace.tsx";
import { useApp } from "./context.ts";
import { Mat } from "./Table.tsx";

const MODES: Array<[Mode, string]> = [["vs-bot", "Play the bot"], ["both", "Play both sides"], ["watch", "Watch two bots"]];
export const SEATS: Record<Mode, [string, string]> = { "vs-bot": ["You", "Bot"], both: ["Blue", "Red"], watch: ["Blue bot", "Red bot"] };

export function Setup() {
  const { engine, match, settings, screen, toast } = useApp();
  const s = useStore(settings, (v) => v);
  const [seed, setSeed] = useState("");
  const names = SEATS[s.mode];
  const [last] = useState(lastGame);
  const goOn = () => {
    try {
      match.load(last!);
    } catch (err) {
      toast(`The last game does not open any more: ${err instanceof Error ? err.message : String(err)}`);
    }
  };
  const start = () => {
    try {
      match.start({
        mode: s.mode, decks: s.decks, seed: seed.trim() || randomSeed(), first: s.first,
        deckNames: s.decks.map((id) => engine.decks.find((d) => d.id === id)?.name ?? id) as [string, string],
        players: [s.mode === "watch" ? s.bots[0] : "you", s.mode === "both" ? "you" : s.bots[1]],
      });
    } catch (err) {
      toast(err instanceof Error ? err.message : String(err));
    }
  };
  return (
    <main class="setup">
      <Mat near={deckType(engine, s.decks[0])} far={deckType(engine, s.decks[1])} turn={null} />
      <div class="segmented setup-mode" role="radiogroup" aria-label="Mode">
        {MODES.map(([mode, label]) => <button type="button" key={mode} role="radio" aria-checked={s.mode === mode} onClick={() => settings.set({ mode })}>{label}</button>)}
      </div>
      <SetupSeat seat={1} name={names[1]} bot={s.mode !== "both"} />
      <div class="setup-middle">
        <div class="setup-first"><span>First turn</span>
          <div class="segmented" role="radiogroup" aria-label="First turn">
            {(["coin", 0, 1] as const).map((f) => <button type="button" key={f} role="radio" aria-checked={s.first === f} onClick={() => settings.set({ first: f })}>{f === "coin" ? "Coin" : names[f]}</button>)}
          </div>
        </div>
        <button type="button" class="setup-start" onClick={start}><span>Start match</span></button>
        <div class="setup-more">
          {last && <button type="button" onClick={goOn} title={last.name}>Continue</button>}
          <button type="button" onClick={() => screen.set({ panel: { t: "saves" } })}>Load a game</button>
          <label>Seed <input id="seed" inputMode="numeric" placeholder="random" value={seed} onInput={(e) => setSeed(e.currentTarget.value.replace(/\D/g, ""))} /></label>
        </div>
      </div>
      <SetupSeat seat={0} name={names[0]} bot={s.mode === "watch"} />
    </main>
  );
}

function SetupSeat({ seat, name, bot }: { seat: Seat; name: string; bot: boolean }) {
  const { engine, settings, screen } = useApp();
  const s = useStore(settings, (v) => v);
  const id = s.decks[seat];
  const deck = engine.decks.find((d) => d.id === id);
  const ace = deckAce(engine, id);
  const policy = engine.policies.find((p) => p.id === s.bots[seat]);
  return (
    <section class="setup-seat" data-seat={seat}>
      <button type="button" class="setup-ace" onClick={() => screen.set({ panel: { t: "pick", seat } })} aria-label={`${name}: choose a deck`}>{ace && <CardFace card={ace} />}</button>
      <div>
        <span class="setup-name">{name}</span>
        <button type="button" class="setup-deck" onClick={() => screen.set({ panel: { t: "pick", seat } })}>{deck?.name ?? "Choose a deck"}</button>
        <div class="setup-row">
          <button type="button" onClick={() => screen.set({ panel: { t: "pick", seat } })}>Change deck</button>
          <button type="button" onClick={() => screen.set({ panel: { t: "deck", id } })}>Cards</button>
          {bot && (
            <select id={`bot-${seat}`} value={s.bots[seat]} aria-label={`${name}: strength`}
              onChange={(e) => { const bots: [string, string] = [...s.bots]; bots[seat] = e.currentTarget.value; settings.set({ bots }); }}>
              {engine.policies.map((p) => <option key={p.id} value={p.id}>{p.name}</option>)}
            </select>
          )}
        </div>
        {bot && policy?.note && <small>{policy.note}</small>}
      </div>
    </section>
  );
}
