import { useEffect, useLayoutEffect, useRef } from "preact/hooks";
import { useStore } from "../lib/store.ts";
import { otherSeat } from "../app/match.ts";
import { PLAY_ZONE, cardRef, monRef, readChoice, type Asked, type Touch } from "../model/actions.ts";
import type { CardRef, LegalAction, EnergyType, Game, PlayerView, Pokemon, Ref, Seat, View } from "../engine/types.ts";
import { movesOf } from "../model/attacks.ts";
import { deckType } from "../model/deck.ts";
import { CardBack, CardFace } from "./CardFace.tsx";
import { ChoiceDialog } from "./Choice.tsx";
import { useApp } from "./context.ts";
import { Icon, KindGlyph, Orb } from "./glyphs.tsx";
import { Land } from "./Land.tsx";
import { Log } from "./Log.tsx";
import { Motion } from "./motion.ts";
import { Piece, type Mark } from "./Piece.tsx";
import { CardText, Reader } from "./Reader.tsx";


export function Table() {
  const app = useApp();
  const { match, engine, settings, screen } = app;
  const state = useStore(match.state, (s) => s);
  const { showBotHand, turnTable, art } = useStore(settings, (s) => s);
  const menu = useStore(screen, (s) => s.menu);
  const aside = useStore(screen, (s) => s.aside);
  const root = useRef<HTMLDivElement>(null);
  const motion = useRef<Motion | null>(null);
  const step = state.steps[state.at]!;
  const view = step.all;
  const config = state.config!;
  const human = match.human;
  const may = match.mayAct;
  const touch = state.touch!;

  // Who sits at the near side.
  const near: Seat = human ?? (match.watching || !turnTable ? 0 : view.phase === "main" ? view.active : view.toAct ?? 0);
  const far = otherSeat(near);
  const open = (seat: Seat) => human == null || seat === human || showBotHand;

  const inSight = new Set<number>();
  for (const seat of [0, 1] as Seat[]) if (open(seat)) for (const c of view.players[seat].hand) inSight.add(c.iid);
  const asked: Asked | null = may ? readChoice(view, touch, inSight, (k) => engine.card(k).name) : null;
  const dialog = asked && (asked.listed.length > 0 || (asked.onTable.size === 0 && touch.done != null));

  // A new question is never put aside already.
  useEffect(() => screen.set({ aside: false, menu: null }), [state.at, state.steps]);

  useLayoutEffect(() => {
    motion.current ??= new Motion(root.current!);
    motion.current.show(step, state.via === "move" && settings.get().speed < 5, near);
  }, [step]);

  const aimed = state.aim ? touch.aim.get(state.aim.from)?.to : null;
  const markOf = (ref: Ref): Mark => {
    if (!may) return null;
    if (state.aim) return state.aim.from === ref ? "aiming" : aimed?.has(ref) ? "target" : null;
    if (asked) return asked.onTable.has(ref) ? "target" : null;
    return touch.direct.has(ref) || touch.aim.has(ref) ? "ready" : null;
  };
  const side = (seat: Seat) => ({ seat, view, p: view.players[seat], markOf, menu, touch, may: may && view.toAct === seat });

  return (
    <div class="table" ref={root} data-aiming={state.aim?.kind} data-turn={view.phase === "main" ? (view.active === near ? "near" : "far") : undefined} data-art={art || undefined}>
      <Mat near={deckType(engine, config.decks[near])} far={deckType(engine, config.decks[far])} turn={view.phase === "main" ? (view.active === near ? "near" : "far") : null} />
      <div class="left">
        <MenuBar />
        <Reader />
        <Log />
      </div>
      <main class="middle">
        <Hand {...side(far)} open={open(far)} far />
        <div class="half" data-far>
          <Prizes p={view.players[far]} far />
          <Piles seat={far} p={view.players[far]} far />
          <Bench {...side(far)} far />
          <Front {...side(far)} far />
        </div>
        <Centre view={view} mark={markOf("stadium")} />
        <Zone />
        <div class="half">
          <Front {...side(near)} />
          <Bench {...side(near)} />
          <Prizes p={view.players[near]} />
          <Piles seat={near} p={view.players[near]} />
        </div>
        <Hand {...side(near)} open={open(near)} />
        <Zoom view={view} touch={touch} may={may} />
        <Ribbon asked={asked} touch={touch} aside={!!dialog && aside} />
        {dialog && <ChoiceDialog deck={view.choice?.kind === "take" ? searched(step.game, view) : []} asked={asked} done={touch.done} source={view.choice?.source?.key ?? null} />}
      </main>
      <div class="right">
        <Plate seat={far} p={view.players[far]} name={match.seatName(far)} far />
        <Dial />
        <Plate seat={near} p={view.players[near]} name={match.seatName(near)} />
      </div>
      {view.phase === "over" && state.at === state.steps.length - 1 && <Result view={view} />}
    </div>
  );
}

function MenuBar() {
  const { match, screen } = useApp();
  return (
    <nav class="menubar">
      <button type="button" class="tool" onClick={() => match.leave()} title="Back to the start screen"><Icon name="close" /></button>
      <button type="button" class="tool" onClick={() => screen.set({ panel: { t: "saves" } })} title="Save and load"><Icon name="save" /></button>
      <button type="button" class="tool" onClick={() => screen.set({ panel: { t: "settings" } })} title="Players and settings"><Icon name="menu" /></button>
      <span class="grow" />
      <button type="button" class="tool" disabled={!match.canUndo} onClick={() => match.undo()} title="Undo (Z)"><Icon name="undo" /></button>
      <button type="button" class="tool" disabled={!match.canRedo} onClick={() => match.redo()} title="Redo (Y)"><Icon name="redo" /></button>
    </nav>
  );
}

type SideProps = { seat: Seat; view: View; p: PlayerView; markOf(ref: Ref): Mark; menu: Ref | null; touch: Touch; may: boolean; far?: boolean };

function Hand({ p, seat, open, far, markOf }: SideProps & { open: boolean }) {
  const { engine } = useApp();
  const n = p.hand.length;
  return (
    <div class="hand" data-far={far || undefined} data-open={open || undefined} data-hand={seat} style={{ "--n": Math.max(n - 1, 1) }}>
      {p.hand.map((c: CardRef, i) => {
        const ref = cardRef(c.iid);
        const mark = markOf(ref);
        return (
          <div class="card" key={c.iid} data-flip={`c${c.iid}`} data-ref={open ? ref : undefined} data-read={open && c.key ? c.key : undefined} data-mark={mark ?? undefined} style={{ "--i": i, "--f": i - (n - 1) / 2 }}>
            {open && c.key ? <CardFace card={engine.card(c.key)} /> : <CardBack />}
          </div>
        );
      })}
    </div>
  );
}

function Bench({ p, far, markOf, menu, touch, may }: SideProps) {
  const free = Math.max(0, p.benchMax - p.bench.length);
  return (
    <div class="bench" data-far={far || undefined} style={{ "--slots": Math.max(5, p.benchMax) }}>
      {p.bench.map((m) => <Spot key={m.uid} mon={m} mark={markOf(monRef(m.uid))} menu={menu} ability={may && !!abilityOf(touch, m)} />)}
      {Array.from({ length: free }, (_, i) => <span class="slot" key={`s${i}`} data-ref={far ? undefined : PLAY_ZONE} />)}
    </div>
  );
}

/** Whether an Ability can be used is the engine's to say: some work once a turn, some as often as you like. */
const abilityOf = (touch: Touch, mon: Pokemon) => touch.direct.get(monRef(mon.uid))?.find((l) => l.action.a === "ability") ?? null;

function Spot({ mon, mark, menu, ability, active = false }: { mon: Pokemon; mark: Mark; menu: Ref | null; ability: boolean; active?: boolean }) {
  const ref = monRef(mon.uid);
  return (
    <div class="spot" data-active={active || undefined}>
      <Piece mon={mon} active={active} mark={mark} menu={menu === ref} ability={ability} />
    </div>
  );
}

/** The Active Spot, and beside it what the Pokémon there can do. */
function Front({ seat, view, p, far, markOf, menu, touch, may }: SideProps) {
  const mon = p.active;
  return (
    <div class="front" data-far={far || undefined}>
      <span class="platform" />
      <Moves mon={mon} foe={view.players[otherSeat(seat)].active} touch={touch} may={may} far={!!far} />
      {mon ? <Spot mon={mon} mark={markOf(monRef(mon.uid))} menu={menu} ability={may && !!abilityOf(touch, mon)} active /> : <span class="slot slot--active" />}
    </div>
  );
}

function Moves({ mon, foe, touch, may, far }: { mon: Pokemon | null; foe: Pokemon | null; touch: Touch; may: boolean; far: boolean }) {
  const { engine, match, screen } = useApp();
  if (!mon?.key || mon.hidden) return <div class="moves" />;
  const card = engine.card(mon.key);
  const types = mon.types.length ? mon.types : card.type ? [card.type] : [];
  const weak = foe?.weakness != null && types.some((t) => t.toLowerCase() === foe.weakness!.toLowerCase());
  const ability = may ? abilityOf(touch, mon) : null;
  const all = movesOf(mon, (key) => engine.card(key));
  const copied = all.filter((a) => a.from);
  // A Mew ex may copy a dozen attacks. Beside the card there is room for two, the card itself lists them all.
  const moves = copied.length > 2 ? all.filter((a) => !a.from) : all;
  return (
    <div class="moves" data-far={far || undefined}>
      {card.abilities.map((a, i) => (
        <MoveButton key={a.name} action={i === 0 ? ability : null} onAct={(l) => match.act(l)} title={a.text}>
          <span class="move-tag">Ability</span><span class="move-name">{a.name}</span>
        </MoveButton>
      ))}
      {moves.map((a) => (
        <MoveButton key={a.n} action={may ? touch.attacks.get(a.n) ?? null : null} onAct={(l) => match.act(l)} title={a.text}
          type={a.cost.find((t) => t !== "colorless") ?? card.type ?? "colorless"}>
          <span class="cost">{a.cost.map((t, i) => <Orb key={i} type={t} />)}</span>
          <span class="move-name">{a.name}</span>{weak && a.damage && <i class="move-weak">Weak to it</i>}<b>{a.damage}</b>
        </MoveButton>
      ))}
      {copied.length > moves.filter((a) => a.from).length && (
        <button type="button" class="move move--more" data-type={types[0]?.toLowerCase() ?? "colorless"} data-ready={(may && copied.some((a) => touch.attacks.has(a.n))) || undefined} onClick={() => screen.set({ menu: monRef(mon.uid) })}>
          <span class="move-name">Copied attacks</span><b>{copied.length}</b>
        </button>
      )}
      {!far && (
        <MoveButton action={may ? touch.retreat : null} onAct={(l) => match.act(l)} title="Switch with a Benched Pokémon">
          <span class="cost">{mon.retreatCost ? Array.from({ length: mon.retreatCost }, (_, i) => <Orb key={i} type="colorless" />) : null}</span>
          <span class="move-name">Retreat{mon.retreatCost ? "" : " for free"}</span>
        </MoveButton>
      )}
    </div>
  );
}

function MoveButton({ action, onAct, title, type, children }: { type?: EnergyType; action: LegalAction | null; onAct(l: LegalAction): void; title: string; children: preact.ComponentChildren }) {
  return <button type="button" class="move" data-type={type ?? "none"} disabled={!action} title={title} onClick={() => action && onAct(action)}>{children}</button>;
}

function Centre({ view, mark }: { view: View; mark: Mark }) {
  const { engine } = useApp();
  const s = view.stadium;
  return (
    <div class="centre">
      {s && (
        <button type="button" class="stadium" data-ref="stadium" data-read={s.key} data-mark={mark ?? undefined} data-flip={`c${s.iid}`}>
          <span class="stadium-glyph"><KindGlyph card={engine.card(s.key)} /></span>
          <span class="stadium-name"><small>Stadium</small>{engine.card(s.key).name}</span>
        </button>
      )}
      {view.resolving && <div class="resolving" data-flip={`c${view.resolving.iid}`}><CardFace card={engine.card(view.resolving.key)} /></div>}
    </div>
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

/** A Pokémon held up large, with everything it can do as buttons on the card. */
function Zoom({ view, touch, may }: { view: View; touch: Touch; may: boolean }) {
  const { engine, match, screen } = useApp();
  const menu = useStore(screen, (s) => s.menu);
  const mon = menu && view.players.flatMap((p) => [p.active, ...p.bench]).find((m) => m && monRef(m.uid) === menu);
  if (!mon || !mon.key) return null;
  const card = engine.card(mon.key);
  const own = may ? touch.direct.get(menu!) ?? [] : [];
  const abilities = own.filter((l) => l.action.a === "ability");
  const act = (l: LegalAction) => () => match.act(l);
  return (
    <div class="zoom" role="dialog" aria-label={card.name} onClick={(e) => e.target === e.currentTarget && screen.set({ menu: null })}>
      <div class="zoom-card">
        <CardText card={card} mon={mon}
          ability={(i) => (abilities[i] ? act(abilities[i]!) : null)}
          attack={(n) => { const l = own.find((x) => x.action.a === "attack" && x.action.n === n); return l ? act(l) : null; }} />
        <div class="row">
          {own.filter((l) => l.action.a === "retreat").map((l) => <button type="button" key="retreat" class="primary" onClick={act(l)}>Retreat</button>)}
          <button type="button" onClick={() => screen.set({ menu: null })}>Close</button>
        </div>
      </div>
    </div>
  );
}

/** One line over the hand that says what is asked for. */
function Ribbon({ asked, touch, aside }: { asked: Asked | null; touch: Touch; aside: boolean }) {
  const { match, screen } = useApp();
  const aim = useStore(match.state, (s) => s.aim);
  if (aim?.kind === "play") return null;
  if (aim) {
    return (
      <div class="ribbon"><span>{aim.kind === "evolve" ? "Evolve which Pokémon?" : "Attach it to which Pokémon?"}</span>
        <button type="button" onClick={() => match.aim(null)}>Cancel</button></div>
    );
  }
  if (aside) return <div class="ribbon"><span>{asked?.prompt}</span><button type="button" class="primary" onClick={() => screen.set({ aside: false })}>Back to the choice</button></div>;
  if (!asked || asked.listed.length || !asked.onTable.size) return null;
  return (
    <div class="ribbon"><span>{asked.prompt}</span>
      {touch.done && <button type="button" class="primary" onClick={() => match.act(touch.done)}>{touch.done.label || "Done"}</button>}</div>
  );
}

/** Six Prize cards, face down, as they lie on a mat. */
function Prizes({ p, far }: { p: PlayerView; far?: boolean }) {
  return (
    <div class="prizes" data-far={far || undefined} title={`${p.prizes.length} Prize cards left`} aria-label={`${p.prizes.length} Prize cards left`}>
      {Array.from({ length: 6 }, (_, i) => p.prizes[i]
        ? <span key={p.prizes[i]!.iid} class="prize" data-flip={`c${p.prizes[i]!.iid}`}><CardBack /></span>
        : <span key={`gone${i}`} class="prize slot" />)}
      {p.prizes.length > 0 && <b>{p.prizes.length}</b>}
    </div>
  );
}

function Piles({ seat, p, far }: { seat: Seat; p: PlayerView; far?: boolean }) {
  const { engine, screen } = useApp();
  const top = p.discard.at(-1)?.key;
  return (
    <div class="piles" data-far={far || undefined}>
      <div class="pile" data-ref={`deck:${seat}`} data-deck={seat}>{p.deckCount ? <CardBack /> : <span class="slot" />}<b>{p.deckCount}</b><small>Deck</small></div>
      <button type="button" class="pile" data-discard={seat} onClick={() => screen.set({ panel: { t: "pile", seat, pile: "discard" } })}>
        {top ? <CardFace card={engine.card(top)} /> : <span class="slot" />}<b>{p.discard.length}</b><small>Discard</small>
      </button>
    </div>
  );
}

/** Name, hand, and what this turn still allows. */
function Plate({ seat, p, name, far }: { seat: Seat; p: PlayerView; name: string; far?: boolean }) {
  const { match } = useApp();
  const view = match.step!.all;
  const mine = view.phase === "main" && view.active === seat;
  const left = view.phase === "setup" ? 6 : p.prizes.length;
  return (
    <section class="plate" data-far={far || undefined} data-turn={mine || undefined}>
      <header><b>{name}</b><span>{p.hand.length} in hand</span></header>
      <div class="balls" aria-label={`${left} Prizes to go`}>{Array.from({ length: 6 }, (_, i) => <i key={i} data-won={i < 6 - left || undefined} />)}</div>
      <ul class="used" aria-label="This turn">
        {([["Energy", p.energyUsed], ["Supporter", p.supporterUsed], ["Retreat", p.retreated]] as const).map(([what, used]) => (
          <li key={what} data-used={(mine && used) || undefined} data-off={!mine || undefined}>{what}</li>
        ))}
      </ul>
      {p.itemsLocked && <p>No Items this turn</p>}
    </section>
  );
}

/** The big button: end the turn, or what the bots are doing. */
function Dial() {
  const { match, settings } = useApp();
  const { paused, thinking, at, steps, touch, config } = useStore(match.state, (s) => s);
  const speed = useStore(settings, (s) => s.speed);
  const view = steps[at]!.all;
  const may = match.mayAct;
  const bots = config!.players.some((p) => p !== "you");
  const turn = view.phase === "setup" ? "Setup" : `Turn ${view.turn}`;
  const botActs = view.toAct != null && !match.isHuman(view.toAct);
  return (
    <div class="dialbox">
      <span class="dial-turn">{turn}</span>
      {may || !botActs ? (
        <button type="button" class="dial" disabled={!touch?.end || !may} data-only={(touch && !touch.direct.size && !touch.aim.size) || undefined} onClick={() => match.act(touch?.end)}>
          <span>{view.phase === "over" ? "Game over" : may && view.choice ? "Choose" : may ? "End turn" : "Wait"}</span>
        </button>
      ) : (
        <button type="button" class="dial dial--bot" onClick={() => match.setPaused(!paused)}>
          <span><Icon name={paused ? "play" : "pause"} />{paused ? "Play on" : thinking ? "Thinking" : "Pause"}</span>
        </button>
      )}
      {bots && (
        <div class="tempo">
          <button type="button" class="tool" disabled={!paused || !botActs} onClick={() => void match.stepOnce()} title="One move of the bot">Step</button>
          <input type="range" min="1" max="5" value={speed} aria-label="Speed of the bot" onInput={(e) => settings.set({ speed: Number(e.currentTarget.value) })} />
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
  const title = w == null ? "A draw" : human == null ? `${match.seatName(w)} wins` : w === human ? "You win" : "The bot wins";
  return (
    <div class="result" role="dialog" aria-label={title}>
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

/** The battlefield: each player's half is a landscape of their deck's type, with a platform for the Active Pokémon. */
export function Mat({ near, far, turn }: { near: ReturnType<typeof deckType>; far: ReturnType<typeof deckType>; turn: "near" | "far" | null }) {
  return (
    <div class="mat" aria-hidden="true" data-turn={turn ?? undefined}>
      <Land type={far} far />
      <Land type={near} />
    </div>
  );
}

/** The deck of whoever searches it, if the card lets them see all of it. */
function searched(game: Game, view: View): string[] {
  const seat = view.choice!.player;
  const keys = game.view(seat).players[seat].deck.map((c) => c.key);
  return keys.length > 0 && keys.every((k) => k != null) ? (keys as string[]) : [];
}
