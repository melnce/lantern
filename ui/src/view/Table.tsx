import { useEffect, useLayoutEffect, useRef, useState } from "preact/hooks";
import { useStore } from "../lib/store.ts";
import { otherSeat, type Step } from "../app/match.ts";
import { PLAY_ZONE, cardRef, monRef, readChoice, type Asked, type Touch } from "../model/actions.ts";
import type { CardRef, LegalAction, Game, PlayerView, Pokemon, Ref, Seat, View } from "../engine/types.ts";
import { movesOf } from "../model/attacks.ts";
import { Arena } from "./Arena.tsx";
import { CardBack, CardFace } from "./CardFace.tsx";
import { ChoiceDialog } from "./Choice.tsx";
import { useApp } from "./context.ts";
import { Icon, Orb } from "./glyphs.tsx";
import { Log } from "./Log.tsx";
import { Motion } from "./motion.tsx";
import { Piece, type Mark } from "./Piece.tsx";
import { Reader } from "./Reader.tsx";

export function Table() {
  const app = useApp();
  const { match, engine, settings, screen } = app;
  const state = useStore(match.state, (s) => s);
  const { showBotHand, turnTable, art } = useStore(settings, (s) => s);
  const menu = useStore(screen, (s) => s.menu);
  const aside = useStore(screen, (s) => s.aside);
  const log = useStore(screen, (s) => s.log);
  const root = useRef<HTMLDivElement>(null);
  const motion = useRef<Motion | null>(null);
  const now = state.steps[state.at]!;
  // An attack is seen before what it did: until then the table still shows the position before it.
  const [step, setShown] = useState<Step>(now);
  const busy = step !== now;
  const view = step.all;
  const human = match.human;
  const may = match.mayAct && !busy;
  const touch = state.touch!;

  // Who sits at the near side.
  const near: Seat = human ?? (match.watching || !turnTable ? 0 : view.phase === "main" ? view.active : view.toAct ?? 0);
  const far = otherSeat(near);
  const open = (seat: Seat) => human == null || seat === human || showBotHand;

  const inSight = new Set<number>();
  for (const seat of [0, 1] as Seat[]) if (open(seat)) for (const c of view.players[seat].hand) inSight.add(c.iid);
  const asked: Asked | null = may ? readChoice(view, touch, inSight, (k) => engine.card(k).name) : null;
  const dialog = asked && (asked.listed.length > 0 || (asked.onTable.size === 0 && touch.done != null));
  const fromHand = !!asked && !dialog && [...asked.onTable.keys()].every((r) => r.startsWith("c:"));

  // A new question is never put aside already.
  useEffect(() => screen.set({ aside: false, menu: null }), [state.at, state.steps]);

  useLayoutEffect(() => {
    const m = (motion.current ??= new Motion(root.current!, app));
    if (now === step) return;
    const moves = state.via === "move" && settings.get().speed < 5 && m.ready;
    let gone = false;
    const swap = () => {
      if (gone) return;
      m.remember(now);
      setShown(now);
      screen.set({ busy: false });
    };
    if (moves && now.events.some((e) => e.e === "attack")) {
      screen.set({ busy: true });
      void m.strike(now, near).then(swap);
    } else swap();
    return () => { gone = true; };
  }, [now]);
  useLayoutEffect(() => {
    motion.current!.show(step, state.via === "move" && settings.get().speed < 5, near);
  }, [step]);
  useEffect(() => () => { motion.current?.clear(); screen.set({ busy: false, log: false }); }, []);

  const aimed = state.aim ? touch.aim.get(state.aim.from)?.to : null;
  const markOf = (ref: Ref): Mark => {
    if (!may) return null;
    if (state.aim) return state.aim.from === ref ? "aiming" : aimed?.has(ref) ? "target" : null;
    if (asked) return asked.onTable.has(ref) ? "target" : null;
    return touch.direct.has(ref) || touch.aim.has(ref) ? "ready" : null;
  };
  const side = (seat: Seat) => ({ seat, view, p: view.players[seat], markOf, touch, may: may && view.toAct === seat });
  const turn = view.phase === "main" ? (view.active === near ? "near" : "far") : null;

  return (
    <div class="table" ref={root} data-aiming={state.aim?.kind} data-turn={turn ?? undefined} data-art={art || undefined}
      data-asked={dialog && !aside ? "list" : fromHand ? "hand" : asked ? "table" : undefined} data-menu={menu ? "" : undefined}>
      <Arena turn={turn} />
      <div class="stage">
        {([far, near] as const).map((seat) => {
          const s = { ...side(seat), far: seat === far };
          return [
            <Bench key={`b${seat}`} {...s} />,
            <Prizes key={`p${seat}`} p={s.p} far={s.far} />,
            <Piles key={`d${seat}`} seat={seat} p={s.p} far={s.far} />,
            <div key={`a${seat}`} class="front" data-far={s.far || undefined}>{s.p.active
              ? <Piece mon={s.p.active} active mark={markOf(monRef(s.p.active.uid))} ability={s.may && !!abilityOf(touch, s.p.active)} />
              : <span class="slot" />}</div>,
          ];
        })}
        <Centre view={view} mark={markOf("stadium")} />
        <Zone />
        <Score view={view} near={near} />
        <div class="veil-board" />
        <Hand {...side(far)} open={open(far)} far />
        <Hand {...side(near)} open={open(near)} />
        <Sheet view={view} touch={touch} may={may} />
        <Ribbon asked={dialog && !aside ? null : asked} touch={touch} aside={!!dialog && aside} low={!fromHand} />
        {dialog && <ChoiceDialog deck={view.choice?.kind === "take" ? searched(step.game, view) : []} asked={asked} done={touch.done} source={view.resolving ? null : view.choice?.source?.key ?? null} />}
        {view.resolving && <div class="resolving" data-flip={`c${view.resolving.iid}`} data-aside={(asked && !dialog && !fromHand) || undefined}><CardFace card={engine.card(view.resolving.key)} large /></div>}
        <Reader />
        <Tools />
        <Dial view={view} busy={busy} />
      </div>
      {log && <aside class="logbox"><header><h2>Moves</h2><button type="button" class="tool" aria-label="Close" onClick={() => screen.set({ log: false })}><Icon name="close" /></button></header><Log /></aside>}
      {view.phase === "over" && state.at === state.steps.length - 1 && <Result view={view} />}
    </div>
  );
}

function Tools() {
  const { match, screen } = useApp();
  useStore(match.state, (s) => s);
  const log = useStore(screen, (s) => s.log);
  return (
    <>
      <nav class="tools tools--left">
        <button type="button" class="tool" onClick={() => match.leave()} title="Back to the start screen"><Icon name="close" /></button>
      </nav>
      <nav class="tools tools--right">
        <button type="button" class="tool" onClick={() => screen.set({ panel: { t: "saves" } })} title="Save and load"><Icon name="save" /></button>
        <button type="button" class="tool" onClick={() => screen.set({ panel: { t: "settings" } })} title="Players and settings"><Icon name="gear" /></button>
      </nav>
      <nav class="tools tools--time">
        <button type="button" class="tool hex" disabled={!match.canUndo} onClick={() => match.undo()} title="Undo (Z)"><Icon name="undo" /></button>
        <button type="button" class="tool hex" disabled={!match.canRedo} onClick={() => match.redo()} title="Redo (Y)"><Icon name="redo" /></button>
        <button type="button" class="tool hex" aria-pressed={log} onClick={() => screen.set({ log: !log })} title="All moves"><Icon name="log" /></button>
      </nav>
    </>
  );
}

type SideProps = { seat: Seat; view: View; p: PlayerView; markOf(ref: Ref): Mark; touch: Touch; may: boolean; far?: boolean };

/** The same card twice is one pile with a number, as long as nothing tells the copies apart. */
function Hand({ p, seat, open, far, markOf }: SideProps & { open: boolean }) {
  const { engine } = useApp();
  const piles = new Map<string, CardRef[]>();
  for (const c of p.hand) {
    const k = open && c.key ? c.key : `#${c.iid}`;
    const pile = piles.get(k);
    if (pile) pile.push(c);
    else piles.set(k, [c]);
  }
  const n = piles.size;
  return (
    <div class="hand" data-far={far || undefined} data-open={open || undefined} data-hand={seat} style={{ "--n": n }}>
      {[...piles].map(([k, cards], i) => {
        const top = cards.find((c) => markOf(cardRef(c.iid))) ?? cards[0]!;
        const mark = markOf(cardRef(top.iid));
        return (
          <div class="card" key={k} data-flip={`c${top.iid}`} data-ref={open ? cardRef(top.iid) : undefined} data-read={open && top.key ? top.key : undefined} data-mark={mark ?? undefined} style={{ "--i": i }}>
            {cards.filter((c) => c !== top).slice(0, 2).map((c, j) => <span class="card-under" key={c.iid} data-flip={`c${c.iid}`} style={{ "--j": j + 1 }}><CardFace card={engine.card(c.key!)} /></span>)}
            {open && top.key ? <CardFace card={engine.card(top.key)} /> : <CardBack />}
            {cards.length > 1 && <b class="count">{cards.length}</b>}
          </div>
        );
      })}
      {far && <b class="hand-count">{p.hand.length}</b>}
    </div>
  );
}

function Bench({ p, far, markOf, touch, may }: SideProps) {
  const { match } = useApp();
  const aim = useStore(match.state, (s) => s.aim);
  return (
    <div class="bench" data-far={far || undefined} data-ref={far ? undefined : PLAY_ZONE} data-open={(!far && aim?.kind === "play") || undefined}
      style={{ "--slots": Math.max(5, p.benchMax, p.bench.length) }}>
      {p.bench.map((m) => <Piece key={m.uid} mon={m} active={false} mark={markOf(monRef(m.uid))} ability={may && !!abilityOf(touch, m)} />)}
    </div>
  );
}

/** Whether an Ability can be used is the engine's to say: some work once a turn, some as often as you like. */
const abilityOf = (touch: Touch, mon: Pokemon) => touch.direct.get(monRef(mon.uid))?.find((l) => l.action.a === "ability") ?? null;

function Centre({ view, mark }: { view: View; mark: Mark }) {
  const { engine } = useApp();
  const s = view.stadium;
  return s && (
    <button type="button" class="stadium" data-ref="stadium" data-read={s.key} data-mark={mark ?? undefined} data-flip={`c${s.iid}`} aria-label={`Stadium: ${engine.card(s.key).name}`}>
      <CardFace card={engine.card(s.key)} />
    </button>
  );
}

/** The middle of the table, where Trainer cards are played, while a card is picked up. */
function Zone() {
  const { engine, match } = useApp();
  const { aim, touch } = useStore(match.state, (s) => s);
  if (aim?.kind !== "play") return null;
  const iid = Number(aim.from.slice(2));
  const key = match.step!.all.players.flatMap((p) => p.hand).find((c) => c.iid === iid)?.key;
  const direct = touch?.direct.get(aim.from) ?? [];
  const pokemon = key != null && engine.card(key).kind === "pokemon";
  return (
    <div class="zone" data-ref={PLAY_ZONE}>
      {direct.map((l, i) => (
        <button type="button" key={i} onClick={() => match.act(l)}>
          {direct.length > 1 || !key ? l.label : pokemon ? `Put ${engine.card(key).name} on the Bench` : `Play ${engine.card(key).name}`}
        </button>
      ))}
    </div>
  );
}

/** A Pokémon held up large. What it can do lies over the lower half of its card, and is pressed there. */
function Sheet({ view, touch, may }: { view: View; touch: Touch; may: boolean }) {
  const { engine, match, screen } = useApp();
  const menu = useStore(screen, (s) => s.menu);
  const box = useRef<HTMLDivElement>(null);
  const mon = menu && view.players.flatMap((p) => [p.active, ...p.bench]).find((m) => m && monRef(m.uid) === menu);
  // It stands beside the Pokémon it belongs to, on the side with more room.
  useLayoutEffect(() => {
    const at = box.current?.closest(".table")?.querySelector(`.piece[data-ref="${menu}"]`)?.getBoundingClientRect();
    if (at && box.current) box.current.dataset.side = at.left + at.width / 2 < innerWidth * 0.46 ? "right" : "left";
  }, [menu]);
  if (!mon || !mon.key) return null;
  const card = engine.card(mon.key);
  const own = may ? touch.direct.get(menu!) ?? [] : [];
  const abilities = own.filter((l) => l.action.a === "ability");
  const retreat = own.find((l) => l.action.a === "retreat") ?? null;
  const under = mon.cards.slice(0, -1).flatMap((c) => (c.key ? [engine.card(c.key).name] : []));
  const type = mon.types[0]?.toLowerCase() ?? card.type ?? "colorless";
  const now = [
    ...mon.conditions.map((c) => c[0]!.toUpperCase() + c.slice(1)), ...mon.effects,
    ...mon.tools.flatMap((t) => (t.key ? [`${engine.card(t.key).name}: ${engine.card(t.key).text}`] : [])),
    ...mon.energy.flatMap((e) => (e.key && engine.card(e.key).text ? [`${engine.card(e.key).name}: ${engine.card(e.key).text}`] : [])),
    ...(under.length ? [`Evolved from ${under.join(", ")}`] : []),
  ];
  return (
    <div class="zoom" ref={box} role="dialog" aria-label={card.name} data-type={type} key={menu!}>
      <div class="zoom-card">
        <CardFace card={card} large />
        <span class="piece-hp">{mon.hp}<Orb type={type as Parameters<typeof Orb>[0]["type"]} /></span>
        {mon.damage > 0 && <b class="piece-damage">{mon.damage}</b>}
      </div>
      <div class="deeds">
        {card.abilities.map((a, i) => (
          <Deed key={a.name} use={abilities[i] ?? null}><header><span><b>{a.name}</b><i class="tag">Ability</i></span></header><p>{a.text}</p></Deed>
        ))}
        {movesOf(mon, (key) => engine.card(key)).map((a) => (
          <Deed key={a.n} use={own.find((x) => x.action.a === "attack" && x.action.n === a.n) ?? null}>
            <header><span><b>{a.name}</b><span class="cost">{a.cost.map((t, i) => <Orb key={i} type={t} />)}</span>{a.from && <small>from {a.from}</small>}</span>{a.damage && <strong>{a.damage}</strong>}</header>
            {a.text && <p>{a.text}</p>}
          </Deed>
        ))}
        <footer>
          <dl>
            <dt>weakness</dt><dd>{card.weakness ? <><Orb type={card.weakness} /> ×2</> : "none"}</dd>
            <dt>resistance</dt><dd>{card.resistance ? <><Orb type={card.resistance} /> −30</> : "none"}</dd>
          </dl>
          <button type="button" class="part retreat" disabled={!retreat} onClick={() => match.act(retreat)}>
            <b>retreat</b><span class="cost">{mon.retreatCost ? Array.from({ length: mon.retreatCost }, (_, i) => <Orb key={i} type="colorless" />) : "free"}</span>
          </button>
        </footer>
        {now.length > 0 && <ul class="text-now">{now.map((t) => <li key={t}>{t}</li>)}</ul>}
      </div>
    </div>
  );
}

function Deed({ use, children }: { use: LegalAction | null; children: preact.ComponentChildren }) {
  const { match } = useApp();
  return <button type="button" class={use ? "deed part" : "deed"} disabled={!use} onClick={() => match.act(use)}>{children}</button>;
}

/** What is asked for, across the table: a blue band for cards of the hand, a white one for the table. */
function Ribbon({ asked, touch, aside, low }: { asked: Asked | null; touch: Touch; aside: boolean; low: boolean }) {
  const { match, screen } = useApp();
  const aim = useStore(match.state, (s) => s.aim);
  if (aim && aim.kind !== "play") {
    return (
      <div class="ribbon" data-low><span>{aim.kind === "evolve" ? "Evolve which Pokémon?" : "Attach it to which Pokémon?"}</span>
        <button type="button" onClick={() => match.aim(null)}>Cancel</button></div>
    );
  }
  if (aim) return null;
  if (aside) return <div class="ribbon" data-low><span>{asked?.prompt}</span><button type="button" class="primary" onClick={() => screen.set({ aside: false })}>Back to the choice</button></div>;
  if (!asked || asked.listed.length || !asked.onTable.size) return null;
  return (
    <div class="ribbon" data-low={low || undefined}><span>{asked.prompt}</span>
      {touch.done && <button type="button" class="primary" onClick={() => match.act(touch.done)}>{touch.done.label || "Done"}</button>}</div>
  );
}

/** Six Prize cards, face down, side by side under one another. */
function Prizes({ p, far }: { p: PlayerView; far?: boolean }) {
  return (
    <div class="prizes" data-far={far || undefined} title={`${p.prizes.length} Prize cards left`} aria-label={`${p.prizes.length} Prize cards left`}>
      {p.prizes.map((c, i) => <span key={c.iid} class="prize" data-flip={`c${c.iid}`} style={{ "--i": i }}><CardBack /></span>)}
      <b class="tab">{p.prizes.length}</b>
    </div>
  );
}

function Piles({ seat, p, far }: { seat: Seat; p: PlayerView; far?: boolean }) {
  const { engine, screen } = useApp();
  const top = p.discard.at(-1);
  return (
    <div class="piles" data-far={far || undefined}>
      <div class="pile" data-ref={`deck:${seat}`} data-deck={seat} title={`${p.deckCount} cards in the deck`} style={{ "--thick": Math.ceil(p.deckCount / 8) }}>{p.deckCount > 0 && <CardBack />}</div>
      <button type="button" class="pile" data-discard={seat} title={`${p.discard.length} cards in the discard pile`} style={{ "--thick": Math.ceil(p.discard.length / 8) }} onClick={() => screen.set({ panel: { t: "pile", seat, pile: "discard" } })}>
        {top?.key && <span data-flip={`c${top.iid}`} key={top.iid}><CardFace card={engine.card(top.key)} /></span>}
        {p.discard.length > 0 && <b class="count">{p.discard.length}</b>}
      </button>
      <b class="tab">{p.deckCount}</b>
    </div>
  );
}

/** Prizes to go on either side, and what this turn still allows. */
function Score({ view, near }: { view: View; near: Seat }) {
  const { match } = useApp();
  const row = (seat: Seat) => {
    const p = view.players[seat];
    const mine = view.phase === "main" && view.active === seat;
    const left = view.phase === "setup" ? 6 : p.prizes.length;
    return (
      <section class="score-side" data-far={seat !== near || undefined} data-turn={mine || undefined} title={`${match.seatName(seat)}: ${left} Prizes to go`}>
        <b>{left}</b><span>{match.seatName(seat)}</span>
        <ul aria-label="Still open this turn">
          <li data-open={(mine && !p.energyUsed) || undefined} title={p.energyUsed ? "Energy attached" : "Energy not yet attached"}><Icon name="energy" /></li>
          <li data-open={(mine && !p.supporterUsed) || undefined} title={p.supporterUsed ? "Supporter played" : "No Supporter played yet"}><Icon name="person" /></li>
          <li data-open={(mine && !p.retreated) || undefined} title={p.retreated ? "Retreated" : "Not yet retreated"}><Icon name="swap" /></li>
          {p.itemsLocked && <li data-locked title="No Items this turn"><Icon name="close" /></li>}
        </ul>
      </section>
    );
  };
  return <div class="score">{row(otherSeat(near))}{row(near)}<small>{view.phase === "setup" ? "Setup" : `Turn ${view.turn}`}</small></div>;
}

/** The big button: end the turn, or what the bots are doing. */
function Dial({ view, busy }: { view: View; busy: boolean }) {
  const { match, settings } = useApp();
  const { paused, thinking, touch, config } = useStore(match.state, (s) => s);
  const speed = useStore(settings, (s) => s.speed);
  const may = match.mayAct && !busy;
  const bots = config!.players.some((p) => p !== "you");
  const toAct = match.step!.all.toAct;
  const botActs = toAct != null && !match.isHuman(toAct);
  const only = touch && ![...touch.direct.keys()].some((r) => !r.startsWith("p:") || touch.direct.get(r)!.some((l) => l.action.a !== "retreat")) && !touch.aim.size;
  return (
    <div class="dialbox">
      {!botActs ? (
        <button type="button" class="dial" disabled={!touch?.end || !may} data-only={only || undefined} onClick={() => match.act(touch?.end)}>
          <span>{view.phase === "over" ? "Game over" : may && view.choice ? "Choose" : "End turn"}</span>
        </button>
      ) : (
        <button type="button" class="dial dial--bot" onClick={() => match.setPaused(!paused)} title={paused ? "Play on (P)" : "Pause the bot (P)"}>
          <span><Icon name={paused ? "play" : "pause"} />{paused ? "Play on" : thinking ? "Thinking" : "Bot plays"}</span>
        </button>
      )}
      {bots && (
        <div class="tempo">
          <button type="button" disabled={!paused || !botActs} onClick={() => void match.stepOnce()} title="One move of the bot">Step</button>
          <input type="range" min="1" max="5" value={speed} aria-label="Speed of the bot" title="Speed of the bot" onInput={(e) => settings.set({ speed: Number(e.currentTarget.value) })} />
        </div>
      )}
    </div>
  );
}

const REASON: Record<string, string> = {
  prizes: "All Prize cards taken", noPokemon: "No Pokémon left in play", deckOut: "No card left to draw", suddenDeath: "Sudden death",
};

function Result({ view }: { view: View }) {
  const { match, screen } = useApp();
  const w = view.result?.winner;
  const human = match.human;
  const title = w == null ? "Draw" : human == null ? `${match.seatName(w)} wins` : w === human ? "Victory" : "Defeat";
  const tone = w == null ? "draw" : human == null ? (w === 0 ? "win" : "loss") : w === human ? "win" : "loss";
  return (
    <div class="result" role="dialog" aria-label={title} data-tone={tone}>
      <svg viewBox="0 0 200 190" aria-hidden="true">
        <path class="star-rim" d="m100 8 27 55 61 9-44 43 10 60-54-28-54 28 10-60L12 72l61-9Z" />
        <path class="star" d="m100 24 21 44 48 7-35 34 8 48-42-22-42 22 8-48-35-34 48-7Z" />
        <path class="star-ball" fill-rule="evenodd" d="M100 62a34 34 0 1 1 0 68 34 34 0 0 1 0-68Zm-28 37a28 28 0 0 0 56 0h-16a12 12 0 0 1-24 0Zm56-6a28 28 0 0 0-56 0h16a12 12 0 0 1 24 0Z" />
      </svg>
      <h2>{title}</h2>
      <p>{REASON[view.result?.reason ?? ""] ?? view.result?.reason}, turn {view.turn}</p>
      <div>
        <button type="button" class="primary" onClick={() => match.rematch()}>Rematch</button>
        <button type="button" onClick={() => match.undo()}>Take back</button>
        <button type="button" onClick={() => screen.set({ panel: { t: "saves" } })}>Save</button>
        <button type="button" onClick={() => match.leave()}>Start screen</button>
      </div>
    </div>
  );
}

/** The deck of whoever searches it, if the card lets them see all of it. */
function searched(game: Game, view: View): string[] {
  const seat = view.choice!.player;
  const keys = game.view(seat).players[seat].deck.map((c) => c.key);
  return keys.length > 0 && keys.every((k) => k != null) ? (keys as string[]) : [];
}
