/** Everything that opens over the table: decks, piles, saved games, settings. */
import { useState } from "preact/hooks";
import type { ComponentChildren } from "preact";
import { useStore } from "../lib/store.ts";
import { forget, isPosition, keep, parseSaved, saves, type Saved } from "../app/saves.ts";
import type { Seat } from "../engine/types.ts";
import { deckAce, deckCards } from "../model/deck.ts";
import { CardFace } from "./CardFace.tsx";
import { useApp, type Panel } from "./context.ts";
import { Icon } from "./glyphs.tsx";
import { CardText } from "./Reader.tsx";

export function Panels() {
  const { screen } = useApp();
  const panel = useStore(screen, (s) => s.panel);
  if (!panel) return null;
  return (
    <div class="veil" onClick={(e) => e.target === e.currentTarget && screen.set({ panel: null })}>
      <Open panel={panel} key={JSON.stringify(panel)} />
    </div>
  );
}

function Open({ panel }: { panel: Panel }) {
  switch (panel.t) {
    case "saves": return <Saves />;
    case "settings": return <SettingsPanel />;
    case "pile": return <Pile seat={panel.seat} />;
    case "deck": return <DeckView id={panel.id} />;
    case "pick": return <DeckPicker seat={panel.seat} />;
    case "paste": return <Paste seat={panel.seat} />;
  }
}

function Sheet({ title, children, wide }: { title: string; children: ComponentChildren; wide?: boolean }) {
  const { screen } = useApp();
  return (
    <section class="panel" data-wide={wide || undefined} role="dialog" aria-label={title}>
      <header><h2>{title}</h2><button type="button" class="tool" aria-label="Close" onClick={() => screen.set({ panel: null })}><Icon name="close" /></button></header>
      <div class="panel-body">{children}</div>
    </section>
  );
}

function DeckPicker({ seat }: { seat: Seat }) {
  const { engine, settings, screen } = useApp();
  const s = useStore(settings, (v) => v);
  const pick = (id: string) => {
    const decks: [string, string] = [...s.decks];
    decks[seat] = id;
    settings.set({ decks });
    screen.set({ panel: null });
  };
  return (
    <Sheet title="Choose a deck" wide>
      <div class="decks">
        {engine.decks.map((d) => {
          const ace = deckAce(engine, d.id);
          return (
            <button type="button" key={d.id} class="deckcard" aria-pressed={s.decks[seat] === d.id} onClick={() => pick(d.id)}>
              {ace && <CardFace card={ace} />}<b>{d.name}</b>{d.note && <small>{d.note}</small>}
            </button>
          );
        })}
      </div>
      <p><button type="button" onClick={() => screen.set({ panel: { t: "paste", seat } })}>Paste a deck list</button></p>
    </Sheet>
  );
}

function Paste({ seat }: { seat: Seat }) {
  const { engine, settings, screen } = useApp();
  const [name, setName] = useState("");
  const [text, setText] = useState("");
  const [wrong, setWrong] = useState("");
  const add = () => {
    try {
      // The engine reads the list and says what it cannot play.
      engine.create("1", text, text, 0).free();
    } catch (err) {
      return setWrong(err instanceof Error ? err.message : String(err));
    }
    const own = { id: `own-${Date.now()}`, name: name.trim() || "My deck", text };
    const s = settings.get();
    const decks: [string, string] = [...s.decks];
    decks[seat] = own.id;
    settings.set({ own: [...s.own, own], decks });
    screen.set({ panel: null });
  };
  return (
    <Sheet title="Paste a deck list">
      <p>The text that TCG Live or Limitless exports. Every card has to be one the engine knows.</p>
      <input id="deck-name" placeholder="Name of the deck" value={name} onInput={(e) => setName(e.currentTarget.value)} />
      <textarea id="deck-text" rows={12} placeholder={"4 Dreepy TWM 128\n4 Drakloak TWM 129\n…"} value={text} onInput={(e) => setText(e.currentTarget.value)} />
      {wrong && <p class="wrong">{wrong}</p>}
      <p><button type="button" class="primary" disabled={!text.trim()} onClick={add}>Use this deck</button></p>
    </Sheet>
  );
}

function DeckView({ id }: { id: string }) {
  const { engine } = useApp();
  const cards = deckCards(engine, id);
  const [shown, show] = useState(cards[0]?.card.key ?? "");
  const deck = engine.decks.find((d) => d.id === id);
  return (
    <Sheet title={deck?.name ?? "Deck"} wide>
      <div class="deckview">
        <div class="cards">
          {cards.map(({ card, count }) => (
            <button type="button" key={card.key} aria-pressed={shown === card.key} onClick={() => show(card.key)} onPointerEnter={(e) => e.pointerType === "mouse" && show(card.key)}>
              <CardFace card={card} /><b class="choice-count">×{count}</b>
            </button>
          ))}
        </div>
        {shown && <CardText card={engine.card(shown)} />}
      </div>
    </Sheet>
  );
}

function Pile({ seat }: { seat: Seat }) {
  const { engine, match } = useApp();
  const pile = match.step?.all.players[seat].discard ?? [];
  const [shown, show] = useState<string | null>(pile.at(-1)?.key ?? null);
  return (
    <Sheet title={`${match.seatName(seat)}: discard pile, ${pile.length}`} wide>
      {pile.length === 0 ? <p>Nothing has been discarded yet.</p> : (
        <div class="deckview">
          <div class="cards">
            {pile.slice().reverse().map((c) => c.key && (
              <button type="button" key={c.iid} aria-pressed={shown === c.key} onClick={() => show(c.key)} onPointerEnter={(e) => e.pointerType === "mouse" && show(c.key)}><CardFace card={engine.card(c.key)} /></button>
            ))}
          </div>
          {shown && <CardText card={engine.card(shown)} />}
        </div>
      )}
    </Sheet>
  );
}

function Saves() {
  const { match, screen, toast } = useApp();
  const { list } = useStore(saves, (s) => s);
  const playing = useStore(match.state, (s) => s.config != null);
  const [text, setText] = useState("");
  const open = (saved: Saved) => {
    try {
      match.load(saved);
      screen.set({ panel: null });
    } catch (err) {
      toast(`This game does not open: ${err instanceof Error ? err.message : String(err)}`);
    }
  };
  const openText = (t: string) => {
    try {
      if (!isPosition(t)) return open(parseSaved(t));
      match.loadPosition(t);
      screen.set({ panel: null });
    } catch (err) {
      toast(err instanceof Error ? err.message : String(err));
    }
  };
  const name = () => {
    const { config } = match.state.get();
    const v = match.step!.all;
    return `${config!.deckNames[0]} vs ${config!.deckNames[1]}, ${v.phase === "setup" ? "setup" : `turn ${v.turn}`}`;
  };
  const store = (saved: Saved) => toast(keep(saved) ? "Saved in this browser." : "This browser does not keep it. Copy it as text instead.");
  const copy = async (saved: Saved) => {
    const json = JSON.stringify(saved);
    try {
      await navigator.clipboard.writeText(json);
      toast("Copied. Paste it here any time to open it again.");
    } catch {
      setText(json);
      toast("The text is in the field below.");
    }
  };
  return (
    <Sheet title="Saved games">
      {playing && (
        <div class="row">
          <button type="button" class="primary" onClick={() => store(match.savePosition(name()))}>Save this position</button>
          <button type="button" onClick={() => store(match.save(name()))}>Save the whole game</button>
          <button type="button" onClick={() => void copy(match.save(name()))}>Copy as text</button>
        </div>
      )}
      {list.length === 0 && <p>Save a position to try it again in another way, as often as you like.</p>}
      <ul class="saves">
        {list.map((s) => (
          <li key={s.savedAt}>
            <button type="button" onClick={() => open(s)}>
              <b>{s.name}</b><small>{"actions" in s ? "Whole game" : "Position"}, {new Date(s.savedAt).toLocaleString([], { dateStyle: "medium", timeStyle: "short" })}</small>
            </button>
            <button type="button" class="tool" title="Copy as text" aria-label="Copy as text" onClick={() => void copy(s)}><Icon name="save" /></button>
            <button type="button" class="tool" title="Delete" aria-label="Delete" onClick={() => forget(s)}><Icon name="close" /></button>
          </li>
        ))}
      </ul>
      <label class="stack">Open a game from text or a file
        <textarea id="saved-text" rows={3} value={text} onInput={(e) => setText(e.currentTarget.value)} placeholder="Paste a saved game, or a position written for the engine" />
      </label>
      <div class="row">
        <button type="button" disabled={!text.trim()} onClick={() => openText(text)}>Open the text</button>
        <input id="saved-file" type="file" accept=".json,application/json,text/plain" aria-label="Open a file" onChange={(e) => void e.currentTarget.files?.[0]?.text().then(openText)} />
      </div>
    </Sheet>
  );
}

function SettingsPanel() {
  const { engine, match, settings } = useApp();
  const s = useStore(settings, (v) => v);
  const config = useStore(match.state, (v) => v.config);
  const check = (id: "showBotHand" | "turnTable" | "art" | "sound", label: string) => (
    <label class="check"><input id={`set-${id}`} type="checkbox" checked={s[id]} onChange={(e) => settings.set({ [id]: e.currentTarget.checked })} />{label}</label>
  );
  return (
    <Sheet title="Players and settings">
      {config && ([0, 1] as Seat[]).map((seat) => (
        <label class="stack" key={seat}>{config.deckNames[seat]} is played by
          <select id={`player-${seat}`} value={config.players[seat]} onChange={(e) => match.setPlayer(seat, e.currentTarget.value)}>
            <option value="you">You</option>
            {engine.policies.map((p) => <option key={p.id} value={p.id}>Bot: {p.name}</option>)}
          </select>
        </label>
      ))}
      {config && <p>You can take over a side, or hand it to a bot, at any moment.</p>}
      {check("showBotHand", "Show the bot's hand")}
      {check("turnTable", "Turn the table to whoever moves when you play both sides")}
      {check("sound", "Sounds")}
      {check("art", "Printed card pictures, where they can be loaded")}
      <label class="stack">Speed of the bot
        <input id="speed" type="range" min="1" max="5" value={s.speed} onInput={(e) => settings.set({ speed: Number(e.currentTarget.value) })} />
      </label>
      <h3>Keys</h3>
      <p>E ends the turn, the number keys attack, Z takes back, Y goes forward again, P pauses the bots. Hover over a card to read it, or hold it on a touch screen.</p>
      {config && <p>Seed of this match: {config.seed}</p>}
    </Sheet>
  );
}
