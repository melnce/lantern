/**
 * The match: one game, its history, and whoever plays in it. No DOM here.
 * The history is a list of finished positions. Going back is choosing another one; playing on from there
 * keeps the old line, so both can be compared.
 */
import { createStore } from "../lib/store.ts";
import { indexActions, type Aim, type Touch } from "../model/actions.ts";
import { linesOf, type Line } from "../model/log.ts";
import { other, type Action, type Game, type GameEvent, type LegalAction, type Seat, type View } from "../engine/types.ts";
import type { Engine, Thinker } from "../engine/engine.ts";
import { pause, type Mode, type SettingsStore } from "./settings.ts";

/** "you", or the id of a bot. */
export type Player = string;
export type Config = { mode: Mode; decks: [string, string]; deckNames: [string, string]; players: [Player, Player]; seed: string; first: "coin" | Seat };

export type Step = {
  game: Game;
  all: View;
  legal: LegalAction[];
  /** What led here; null for the first position. */
  action: Action | null;
  by: Seat | null;
  events: GameEvent[];
};
export type Branch = { name: string; steps: Step[]; at: number };

export type SavedGame = {
  lantern: 1;
  name: string;
  savedAt: string;
  config: Config;
  start: string;
  actions: Action[];
  at: number;
};
export type SavedPosition = Omit<SavedGame, "actions" | "at">;

export type MatchState = {
  config: Config | null;
  steps: Step[];
  at: number;
  touch: Touch | null;
  aim: Aim | null;
  thinking: boolean;
  /** Bots wait: you went back, or pressed Pause. */
  paused: boolean;
  branches: Branch[];
  /** How the last change came about: a move is animated, a jump is not. */
  via: "move" | "jump";
};

const EMPTY: MatchState = {
  config: null, steps: [], at: 0, touch: null, aim: null, thinking: false, paused: false, branches: [], via: "jump",
};
const MAX_BRANCHES = 4;
/** Two bots can go on forever by putting a card back into the deck each turn. Every so many turns they stop and wait. */
const WATCH_TURNS = 60;
const wait = (ms: number) => new Promise<void>((done) => setTimeout(done, ms));

export const randomSeed = (): string => String(crypto.getRandomValues(new Uint32Array(1))[0]);

export class Match {
  readonly state = createStore<MatchState>(EMPTY);
  onError: (message: string) => void = () => {};
  private readonly engine: Engine;
  private readonly thinker: Thinker;
  private readonly settings: SettingsStore;
  /** Changes whenever the bots have to start over. */
  private run = 0;

  constructor(engine: Engine, thinker: Thinker, settings: SettingsStore) {
    this.engine = engine;
    this.thinker = thinker;
    this.settings = settings;
  }

  get step(): Step | null {
    const { steps, at } = this.state.get();
    return steps[at] ?? null;
  }

  /** The seat of the one person at this screen, or null when there are two or none. */
  get human(): Seat | null {
    const players = this.state.get().config?.players;
    if (!players || (players[0] === "you") === (players[1] === "you")) return null;
    return players[0] === "you" ? 0 : 1;
  }

  isHuman(seat: Seat): boolean {
    return this.state.get().config?.players[seat] === "you";
  }

  /** Until when the last move is being shown, by the page's clock. */
  holdUntil = 0;

  get mayAct(): boolean {
    const seat = this.step?.all.toAct;
    return seat != null && this.isHuman(seat);
  }

  // --- starting and loading -------------------------------------------------

  start(config: Config): void {
    const game = this.engine.create(config.seed, this.engine.deckText(config.decks[0]), this.engine.deckText(config.decks[1]), config.first);
    this.open(config, [this.stepOf(game, null, null, game.startEvents())], 0, false);
  }

  rematch(): void {
    const { config } = this.state.get();
    if (config) this.start({ ...config, seed: randomSeed() });
  }

  load(saved: SavedGame | SavedPosition): void {
    const steps = [this.stepOf(this.engine.load(saved.start), null, null, [])];
    const actions = "actions" in saved ? saved.actions : [];
    for (const action of actions) steps.push(this.after(steps.at(-1)!, action));
    const at = "at" in saved ? Math.min(saved.at, steps.length - 1) : 0;
    this.open(saved.config, steps, at, at < steps.length - 1);
  }

  private open(config: Config, steps: Step[], at: number, paused: boolean): void {
    this.dispose();
    this.state.set({ ...EMPTY, config, steps, at, paused, touch: touchOf(steps[at]!) });
    this.go();
  }

  leave(): void {
    this.run++;
    this.dispose();
    this.state.set(EMPTY);
  }

  private dispose(): void {
    const { steps, branches } = this.state.get();
    for (const game of new Set([...steps, ...branches.flatMap((b) => b.steps)].map((s) => s.game))) game.free();
  }

  /** A position written by hand: you play the side to move, a bot the other. */
  loadPosition(json: string): void {
    const raw = JSON.parse(json) as { active?: Seat; players?: Array<{ deck?: unknown }> };
    const game = this.engine.fromPosition(json);
    const s = this.settings.get();
    const you: Seat = raw.active === 1 ? 1 : 0;
    const decks = [0, 1].map((i) => {
      const id = raw.players?.[i]?.deck;
      return typeof id === "string" ? id : s.decks[i]!;
    }) as [string, string];
    const config: Config = {
      mode: "vs-bot", decks, seed: "0", first: "coin",
      deckNames: decks.map((id) => this.engine.decks.find((d) => d.id === id)?.name ?? "Position") as [string, string],
      players: you === 0 ? ["you", s.bots[1]] : [s.bots[0], "you"],
    };
    this.open(config, [this.stepOf(game, null, null, [])], 0, false);
  }

  save(name: string): SavedGame {
    const { config, steps, at } = this.state.get();
    return {
      lantern: 1, name, savedAt: new Date().toISOString(), config: config!, at,
      start: steps[0]!.game.snapshot(), actions: steps.slice(1).map((s) => s.action!),
    };
  }

  savePosition(name: string): SavedPosition {
    const { config } = this.state.get();
    return { lantern: 1, name, savedAt: new Date().toISOString(), config: config!, start: this.step!.game.snapshot() };
  }

  // --- playing --------------------------------------------------------------

  act(legal: LegalAction | null | undefined): void {
    if (legal && this.mayAct) this.play(legal.action);
  }

  aim(aim: Aim | null): void {
    this.state.set({ aim });
  }

  private play(action: Action): void {
    const { steps, at, branches } = this.state.get();
    const here = steps[at]!;
    const ahead = steps[at + 1];
    if (ahead && same(ahead.action!, action)) return this.goTo(at + 1, "move", false);
    let next: Step;
    try {
      next = this.after(here, action);
    } catch (err) {
      this.onError(err instanceof Error ? err.message : String(err));
      return;
    }
    let kept = branches;
    if (ahead) {
      kept = [...branches, { name: `Line ${branches.length + 1}`, steps, at }];
      while (kept.length > MAX_BRANCHES) {
        const gone = kept[0]!;
        kept = kept.slice(1);
        this.drop(gone, kept, steps);
      }
    }
    this.state.set({
      steps: [...steps.slice(0, at + 1), next], at: at + 1, branches: kept,
      touch: touchOf(next), aim: null, paused: false, thinking: false, via: "move",
    });
    if (this.watching && next.all.turn > here.all.turn && next.all.turn % WATCH_TURNS === 0) {
      this.run++;
      this.state.set({ paused: true });
      this.onError(`Turn ${next.all.turn}: the bots may be going round in circles. Press Play on to go on.`);
      return;
    }
    this.go();
  }

  private drop(gone: Branch, rest: Branch[], steps: Step[]): void {
    const used = new Set([...steps, ...rest.flatMap((b) => b.steps)]);
    for (const s of gone.steps) if (!used.has(s)) s.game.free();
  }

  private after(step: Step, action: Action): Step {
    const game = step.game.clone();
    const events = game.apply(action);
    return this.stepOf(game, action, step.all.toAct, events);
  }

  private stepOf(game: Game, action: Action | null, by: Seat | null, events: GameEvent[]): Step {
    return { game, action, by, events, all: game.view(-1), legal: game.legal() };
  }

  // --- going through it -----------------------------------------------------

  goTo(at: number, via: "move" | "jump" = "jump", paused = true): void {
    const { steps } = this.state.get();
    const step = steps[at];
    if (!step) return;
    const atBot = step.all.toAct != null && !this.isHuman(step.all.toAct);
    this.state.set({ at, via, aim: null, thinking: false, touch: touchOf(step), paused: paused && (atBot || at < steps.length - 1) });
    this.go();
  }

  /** Back to your last decision, or one step where nobody here decides. */
  undo(): void {
    const { steps, at } = this.state.get();
    for (let i = at - 1; i >= 0; i--) {
      if (this.watching || (steps[i]!.all.toAct != null && this.isHuman(steps[i]!.all.toAct!))) return this.goTo(i);
    }
  }

  redo(): void {
    const { steps, at } = this.state.get();
    for (let i = at + 1; i < steps.length; i++) {
      const seat = steps[i]!.all.toAct;
      if (this.watching || i === steps.length - 1 || (seat != null && this.isHuman(seat))) return this.goTo(i, i === at + 1 ? "move" : "jump");
    }
  }

  get canUndo(): boolean {
    const { steps, at } = this.state.get();
    return steps.slice(0, at).some((s) => this.watching || (s.all.toAct != null && this.isHuman(s.all.toAct)));
  }

  get canRedo(): boolean {
    const { steps, at } = this.state.get();
    return at < steps.length - 1;
  }

  get watching(): boolean {
    return !this.isHuman(0) && !this.isHuman(1);
  }

  /** Puts a kept line on the table and keeps the present one in its place. */
  swapLine(index: number): void {
    const { branches, steps, at } = this.state.get();
    const line = branches[index];
    if (!line) return;
    const rest = branches.slice();
    rest[index] = { name: line.name, steps, at };
    this.state.set({ branches: rest, steps: line.steps });
    this.goTo(Math.min(line.at, line.steps.length - 1));
  }

  // --- the bots -------------------------------------------------------------

  /** Anybody can take over any seat at any moment. */
  setPlayer(seat: Seat, player: Player): void {
    const { config } = this.state.get();
    if (!config) return;
    const players: [Player, Player] = [...config.players];
    players[seat] = player;
    const you = players.filter((p) => p === "you").length;
    this.state.set({ config: { ...config, players, mode: you === 2 ? "both" : you ? "vs-bot" : "watch" }, aim: null, thinking: false });
    this.go();
  }

  setPaused(paused: boolean): void {
    this.state.set({ paused, thinking: false });
    this.go();
  }

  /** One move of a bot, while the match is paused. */
  async stepOnce(): Promise<void> {
    const { steps, at } = this.state.get();
    if (at < steps.length - 1) return this.goTo(at + 1, "move");
    const run = ++this.run;
    await this.botMove(run);
    if (this.run !== run + 1) return;
    this.run++; // the next move has begun to think already
    this.state.set({ paused: true, thinking: false });
  }

  private go(): void {
    const run = ++this.run;
    const { paused, steps, at } = this.state.get();
    const seat = steps[at]?.all.toAct;
    if (paused || seat == null || this.isHuman(seat)) return;
    void this.botMove(run);
  }

  private async botMove(run: number): Promise<void> {
    const { steps, at, config } = this.state.get();
    const step = steps[at]!;
    const seat = step.all.toAct;
    if (seat == null || !config || config.players[seat] === "you") return;
    // A line that is already there is shown again, not thought out anew.
    const known = steps[at + 1]?.action;
    this.state.set({ thinking: !known });
    const beat = wait(step.by === seat && step.all.choice ? pause(this.settings.get().speed) * 0.6 : pause(this.settings.get().speed));
    try {
      const action = known ?? (await this.thinker.think(step.game, config.players[seat], randomSeed()));
      await beat;
      // What is still moving on the table is seen to its end.
      while (this.run === run && performance.now() < this.holdUntil) await wait(40);
      if (this.run !== run) return;
      this.play(action);
    } catch (err) {
      if (this.run !== run) return;
      this.state.set({ thinking: false, paused: true });
      this.onError(`The bot could not move: ${err instanceof Error ? err.message : String(err)}`);
    }
  }

  // --- words ----------------------------------------------------------------

  seatName(seat: Seat): string {
    const config = this.state.get().config;
    if (!config) return "";
    if (this.human != null) return seat === this.human ? "You" : "Bot";
    return seat === 0 ? "Blue" : "Red";
  }

  /** May the person at this screen see what only this player may? */
  sees(seat: Seat): boolean {
    return this.human == null || this.human === seat || this.settings.get().showBotHand;
  }

  private readonly told = new WeakMap<Step, { key: string; lines: Line[] }>();
  lines(index: number): Line[] {
    const { steps } = this.state.get();
    const step = steps[index]!;
    const key = `${this.seatName(0)}|${this.sees(0)}|${this.sees(1)}`;
    const known = this.told.get(step);
    if (known?.key === key) return known.lines;
    const lines = linesOf(step.events, (steps[index - 1] ?? step).all, step.all, { seat: (s) => this.seatName(s), card: (k) => this.engine.card(k).name }, (s) => this.sees(s));
    this.told.set(step, { key, lines });
    return lines;
  }
}

export const otherSeat = other;

const touchOf = (step: Step): Touch => indexActions(step.legal, step.all);
const same = (a: Action, b: Action): boolean => JSON.stringify(a) === JSON.stringify(b);
