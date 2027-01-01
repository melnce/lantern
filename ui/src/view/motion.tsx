/**
 * Shows a move the way it would be seen at a table: cards travel, an attack strikes, a Pokémon falls.
 * The table underneath is always the real one. What moves is either an element of it that is bent for a moment,
 * or a copy on a layer of its own that goes away, so nothing can get stuck.
 */
import { render } from "preact";
import type { Step } from "../app/match.ts";
import { SOUND, type Sound } from "../app/sound.ts";
import type { GameEvent, Seat } from "../engine/types.ts";
import { CardBack, CardFace } from "./CardFace.tsx";
import { AppContext, type App } from "./context.ts";

type Box = { left: number; top: number; width: number; height: number };
type Leg = { to: Box; ms: number; hold?: number; turn?: number; fade?: number };

const EASE = "cubic-bezier(.25,.75,.3,1)";
const middle = (b: Box) => ({ x: b.left + b.width / 2, y: b.top + b.height / 2 });

export class Motion {
  private readonly root: HTMLElement;
  private readonly app: App;
  private readonly layer: HTMLElement;
  private places = new Map<string, Box>();
  /** Copies of what the next move takes off the table. */
  private ghosts = new Map<number, HTMLElement>();
  private near: Seat = 0;
  private timers = new Set<number>();
  private running = new Set<Animation>();
  ready = false;

  constructor(root: HTMLElement, app: App) {
    this.root = root;
    this.app = app;
    this.layer = document.createElement("div");
    this.layer.className = "fx";
    root.append(this.layer);
  }

  clear(): void {
    for (const t of this.timers) clearTimeout(t);
    this.timers.clear();
    for (const a of this.running) a.cancel();
    this.running.clear();
    this.layer.replaceChildren();
    this.ghosts.clear();
    this.app.match.holdUntil = 0;
  }

  /** Notes where everything stands, before the table changes to what `next` has made of it. */
  remember(next: Step): void {
    this.places = this.read();
    this.ghosts.clear();
    for (const e of next.events) {
      if (e.e !== "ko" || e.uid == null) continue;
      const el = this.find(`p${e.uid}`);
      if (el) this.ghosts.set(e.uid, this.copy(el));
    }
  }

  private read(): Map<string, Box> {
    const all = new Map<string, Box>();
    for (const el of this.root.querySelectorAll<HTMLElement>("[data-flip]")) all.set(el.dataset.flip!, el.getBoundingClientRect());
    return all;
  }

  // --- an attack, seen on the table as it was -------------------------------

  async strike(step: Step, near: Seat): Promise<void> {
    if (this.still) return;
    this.finish();
    const attack = step.events.find((e) => e.e === "attack")!;
    const from = attack.uid != null ? this.find(`p${attack.uid}`) : null;
    if (!from) return;
    this.app.match.holdUntil = performance.now() + 2500;
    const up = attack.p === near ? -1 : 1;
    const box = from.getBoundingClientRect();
    const type = from.dataset.type ?? "colorless";
    const hits = new Set<number>();
    for (const e of step.events) if (e.e === "damage" && e.uid != null && e.uid !== attack.uid) hits.add(e.uid);
    const weight = from.parentElement;
    if (weight) weight.style.zIndex = "30";
    this.sound("charge");
    this.caption(attack.text ?? "", box, up);
    const aside = `translate(${-up * 62}%,${up * 6}%) scale(1.1) rotate(${-up * 7}deg)`;
    this.run(from, [
      { transform: "none", easing: "cubic-bezier(.3,0,.2,1)" },
      { transform: aside, offset: 0.62, easing: "cubic-bezier(.6,0,.9,.4)" },
      { transform: `translate(${-up * 30}%,${up * 34}%) scale(1.16) rotate(${up * 4}deg)`, offset: 0.86 },
      { transform: aside },
    ], { duration: 720, fill: "forwards" });
    await this.wait(600);
    for (const uid of hits) {
      const el = this.find(`p${uid}`);
      if (el) this.impact(el, type);
    }
    if (hits.size) {
      this.sound("hit");
      await this.wait(330);
    }
    if (weight) weight.style.zIndex = "";
  }

  private impact(el: HTMLElement, type: string): void {
    const box = el.getBoundingClientRect();
    const { x, y } = middle(box);
    this.spark(x, y, box.width, type);
    this.run(el, [0, -7, 8, -6, 5, -3, 0].map((d) => ({ transform: `translate(${d}px,${-d / 2}px)` })), { duration: 340 });
  }

  /** Light and splinters in the colour of a type. */
  private spark(x: number, y: number, size: number, type: string, bits = 16): void {
    const flash = this.add("flash", "", { left: x, top: y }, [
      { transform: "translate(-50%,-50%) scale(.1) rotate(0)", opacity: 1 }, { transform: "translate(-50%,-50%) scale(1) rotate(25deg)", opacity: 1, offset: 0.4 },
      { transform: "translate(-50%,-50%) scale(1.25) rotate(35deg)", opacity: 0 },
    ], 480);
    flash.dataset.type = type;
    flash.style.width = flash.style.height = `${size * 2.3}px`;
    const ring = this.add("ring", "", { left: x, top: y }, [{ transform: "translate(-50%,-50%) scale(.2)", opacity: 1 }, { transform: "translate(-50%,-50%) scale(1)", opacity: 0 }], 560);
    ring.dataset.type = type;
    ring.style.width = ring.style.height = `${size * 2.6}px`;
    for (let i = 0; i < bits; i++) {
      const a = (i / bits) * Math.PI * 2 + Math.random() * 0.4, far = size * (0.7 + Math.random() * 0.9);
      const bit = this.add("bit", "", { left: x, top: y }, [
        { transform: `translate(-50%,-50%) rotate(${a}rad) translateX(${size * 0.15}px) scale(1)`, opacity: 1 },
        { transform: `translate(-50%,-50%) rotate(${a}rad) translateX(${far}px) scale(.3)`, opacity: 0 },
      ], 420 + Math.random() * 280);
      bit.dataset.type = type;
    }
  }

  private caption(text: string, box: Box, up: number): void {
    if (!text) return;
    this.add("caption", text, { left: middle(this.root.getBoundingClientRect()).x, top: up < 0 ? box.top + box.height * 1.02 : box.top }, [
      { transform: "translate(-50%,-50%) scaleX(.3)", opacity: 0 }, { transform: "translate(-50%,-50%)", opacity: 1, offset: 0.14 },
      { transform: "translate(-50%,-50%)", opacity: 1, offset: 0.84 }, { transform: "translate(-50%,-50%)", opacity: 0 },
    ], 1250);
  }

  // --- everything else, seen on the table as it is ----------------------------

  show(step: Step, animate: boolean, near: Seat): void {
    const first = !this.ready || this.near !== near;
    this.ready = true;
    this.near = near;
    if (!animate || first || this.still) {
      this.clear();
      // A strike leaves its attacker stepped aside.
      return;
    }
    const before = this.places;
    this.finish();
    const now = this.read();
    const late = new Map<string, number>();
    const events = step.events;
    const had = (kind: string) => events.some((e) => e.e === kind);
    let t = 0;

    for (const e of events.filter((x) => x.e === "coin").slice(0, 8)) {
      this.later(t, () => this.coin(/head/i.test(e.text ?? "")));
      t += 1150;
    }
    const played = events.find((e) => e.e === "play");
    if (played?.iid != null && played.key && !step.all.resolving && step.all.stadium?.iid !== played.iid) {
      this.trainer(played, before, now, t);
      late.set(`c${played.iid}`, t + 900);
      t += 760;
    } else if (had("play")) this.sound("card");

    for (const e of events) {
      if ((e.e === "attach" || e.e === "tool") && e.iid != null && e.to != null && e.key) {
        const from = before.get(`c${e.iid}`) ?? this.handOf(e.p!), onto = now.get(`p${e.to}`);
        if (!onto) continue;
        this.attach(e.key, from, onto, e.to, t, e.e === "tool");
        t += 180;
      } else if (e.e === "evolve" && e.iid != null && e.to != null && e.key) {
        const from = before.get(`c${e.iid}`) ?? this.handOf(e.p!), onto = now.get(`p${e.to}`);
        if (!onto) continue;
        this.evolve(e.key, from, onto, e.to, t);
        t += 420;
      } else if (e.e === "ability" && e.uid != null) this.ability(e.uid, e.text ?? "");
    }

    const fell = this.damage(events, before, now, t);
    if (had("ko")) {
      t += fell ? 420 : 0;
      for (const e of events.filter((x) => x.e === "ko" && x.uid != null)) {
        this.fall(e.uid!, before.get(`p${e.uid}`), this.discardOf(e.p!), t);
        t += 180;
      }
      t += 700;
    }

    // Cards and Pokémon that stand elsewhere now go there; the ones a knockout makes room for wait for it.
    for (const [key, to] of now) {
      const from = before.get(key) ?? (key[0] === "p" ? before.get(`c${key.slice(1)}`) : undefined);
      if (!from || !to.width || !from.width || late.has(key)) continue;
      const dx = from.left - to.left, dy = from.top - to.top, k = from.width / to.width;
      if (Math.abs(dx) + Math.abs(dy) < 2 && Math.abs(k - 1) < 0.02) continue;
      const el = this.find(key)!;
      const arrives = key[0] === "p" && !before.has(key);
      if (arrives) this.sound("land", 220);
      const wait = key[0] === "p" && had("ko") ? Math.max(0, t - 260) : 0;
      this.run(el, [
        { transformOrigin: "0 0", transform: `translate(${dx}px,${dy}px) scale(${k})`, zIndex: 40 },
        { transformOrigin: "0 0", transform: "none", zIndex: 40 },
      ], { duration: 340, delay: wait, easing: EASE, fill: "backwards" });
    }

    for (const e of events.filter((x) => x.e === "prize" && x.iid != null)) {
      const to = now.get(`c${e.iid}`) ?? this.handOf(e.p!);
      this.prize(e, before.get(`c${e.iid}`) ?? to, to, t, now.has(`c${e.iid}`));
      late.set(`c${e.iid}`, t);
      t += 820;
    }

    const turn = events.findIndex((e) => e.e === "turn");
    const draws = events.map((e, i) => ({ e, i })).filter(({ e }) => e.e === "draw" && e.iid != null);
    const early = draws.filter((d) => turn < 0 || d.i < turn), after = draws.filter((d) => turn >= 0 && d.i > turn);
    t = this.draw(early.map((d) => d.e), now, t);
    if (turn >= 0) {
      const whose = events[turn]!.p === near;
      this.later(t, () => { this.banner(this.app.match.human == null ? `${this.app.match.seatName(events[turn]!.p!)}'s turn` : whose ? "Your turn" : "Opponent's turn"); this.sound("turn"); });
      t = this.draw(after.map((d) => d.e), now, t + 380);
      t += 300;
    }
    if (step.all.phase === "over") {
      const el = this.root.querySelector<HTMLElement>(".result");
      if (el) this.run(el, [{ opacity: 0 }, { opacity: 0, offset: 0.7 }, { opacity: 1 }], { duration: t + 500 });
      const w = step.all.result?.winner, human = this.app.match.human;
      if (w != null) this.sound(human == null || w === human ? "win" : "lose", t + 200);
    }
    this.app.match.holdUntil = performance.now() + t;
  }

  /** A Trainer card is held up, then laid on the discard pile. */
  private trainer(e: GameEvent, before: Map<string, Box>, now: Map<string, Box>, at: number): void {
    const from = before.get(`c${e.iid}`) ?? this.handOf(e.p!);
    const stage = this.stage, w = stage.width * 0.17;
    const up: Box = { left: stage.left + stage.width * 0.69, top: stage.top + stage.height * 0.2, width: w, height: (w * 88) / 63 };
    const end = this.discardOf(e.p!) ?? up;
    this.sound("card", at);
    const card = this.fly(this.face(e.key!), from, [{ to: up, ms: 260, hold: 420, turn: 2 }, { to: end, ms: 260, fade: 0.6 }], at);
    card.dataset.glow = "";
    const top = now.get(`c${e.iid}`) && this.find(`c${e.iid}`);
    if (top) this.hide(top, at + 900);
  }

  private attach(key: string, from: Box, onto: Box, uid: number, at: number, tool: boolean): void {
    const w = onto.width * 0.66, h = (w * 88) / 63;
    const over: Box = { left: onto.left + (onto.width - w) / 2, top: onto.top + onto.height * 0.1, width: w, height: h };
    const small: Box = { left: onto.left + onto.width * 0.02, top: onto.top + onto.height * (tool ? 0.3 : 0.82), width: onto.width * 0.18, height: (onto.width * 0.18 * 88) / 63 };
    this.sound("card", at);
    this.fly(this.face(key), from, [{ to: over, ms: 260, hold: 120 }, { to: small, ms: 220, fade: 0.1 }], at);
    const piece = this.find(`p${uid}`);
    const mark = piece?.querySelector<HTMLElement>(tool ? ".piece-tools" : ".piece-energy > :last-child");
    if (mark) this.run(mark, [{ transform: "scale(0)" }, { transform: "scale(0)", offset: 0.65 }, { transform: "scale(1.7)", offset: 0.82 }, { transform: "none" }], { duration: at + 840 });
    this.later(at + 540, () => { this.glow(onto, "gold"); this.sound("energy"); });
  }

  private evolve(key: string, from: Box, onto: Box, uid: number, at: number): void {
    const piece = this.find(`p${uid}`);
    this.sound("card", at);
    this.fly(this.face(key), from, [{ to: onto, ms: 320 }], at);
    if (piece) this.hide(piece, at + 300);
    this.later(at + 310, () => {
      this.glow(onto, "white");
      const { x, y } = middle(onto);
      this.spark(x, y, onto.width, this.find(`p${uid}`)?.dataset.type ?? "colorless", 20);
      this.sound("evolve");
    });
  }

  private ability(uid: number, name: string): void {
    const box = this.find(`p${uid}`)?.getBoundingClientRect();
    if (!box) return;
    this.glow(box, "red");
    this.sound("energy");
    this.add("caption", name, { left: box.left + box.width / 2, top: box.top + box.height * 0.5 }, [
      { transform: "translate(-50%,-50%) scale(.4)", opacity: 0 }, { transform: "translate(-50%,-50%)", opacity: 1, offset: 0.16 },
      { transform: "translate(-50%,-50%)", opacity: 1, offset: 0.8 }, { transform: "translate(-50%,-80%)", opacity: 0 },
    ], 1000).dataset.tone = "ability";
  }

  private damage(events: GameEvent[], before: Map<string, Box>, now: Map<string, Box>, at: number): boolean {
    const sums = new Map<number, number>();
    for (const e of events) {
      if (e.uid == null || !e.n) continue;
      if (e.e === "damage" || e.e === "counters") sums.set(e.uid, (sums.get(e.uid) ?? 0) - e.n * (e.e === "counters" ? 10 : 1));
      if (e.e === "heal") sums.set(e.uid, (sums.get(e.uid) ?? 0) + e.n);
    }
    const struck = events.some((e) => e.e === "attack");
    for (const [uid, n] of sums) {
      const box = now.get(`p${uid}`) ?? before.get(`p${uid}`);
      if (!box || !n) continue;
      this.later(at, () => {
        const live = this.find(`p${uid}`);
        if (n < 0 && !struck) { const { x, y } = middle(box); this.spark(x, y, box.width * 0.8, "fire", 8); this.sound("hit"); }
        if (live && n < 0) this.run(live, [0, -5, 5, -3, 0].map((d) => ({ transform: `translate(${d}px,0)` })), { duration: 240 });
        if (n > 0) this.glow(box, "green");
        this.add("float", n < 0 ? `+${-n}` : `−${n}`, { left: box.left + box.width * 0.72, top: box.top + box.height * 0.22 }, [
          { transform: "translate(-50%,-50%) scale(2.2)", opacity: 0 }, { transform: "translate(-50%,-50%) scale(1)", opacity: 1, offset: 0.16 },
          { transform: "translate(-50%,-50%) scale(1)", opacity: 1, offset: 0.72 }, { transform: "translate(-50%,-90%) scale(.9)", opacity: 0 },
        ], 1000).dataset.tone = n < 0 ? "hit" : "heal";
      });
    }
    return sums.size > 0;
  }

  /** A knockout: the table flares, the card tips over and goes to the discard pile. */
  private fall(uid: number, at: Box | undefined, end: Box | null, t: number): void {
    const ghost = this.ghosts.get(uid);
    if (!ghost || !at) return;
    this.place(ghost, at);
    this.layer.append(ghost);
    const to = end ?? at;
    const k = to.width / at.width;
    this.later(t, () => {
      this.add("flare", "", null, [{ opacity: 0 }, { opacity: 1, offset: 0.16 }, { opacity: 0.9, offset: 0.4 }, { opacity: 0 }], 900);
      const { x, y } = middle(at);
      this.spark(x, y, at.width * 1.5, "fire", 26);
      for (let i = 0; i < 4; i++) {
        const a = (i / 4) * Math.PI * 2 + 0.6;
        this.add("starlet", "★", { left: x, top: y }, [
          { transform: "translate(-50%,-50%) scale(.4)", opacity: 1 }, { transform: `translate(calc(-50% + ${Math.cos(a) * at.width * 1.8}px),calc(-50% + ${Math.sin(a) * at.width * 1.3}px)) scale(1.3) rotate(200deg)`, opacity: 0 },
        ], 900);
      }
      this.sound("ko");
    });
    this.run(ghost, [
      { transformOrigin: "0 0", transform: "none" },
      { transformOrigin: "0 0", transform: "none", offset: (t + 60) / (t + 920), filter: "none" },
      { transformOrigin: "0 0", transform: `translate(${at.width * 0.1}px,${at.height * 0.04}px) rotate(-11deg)`, offset: (t + 420) / (t + 920), filter: "brightness(1.15) saturate(1.5)" },
      { transformOrigin: "0 0", transform: `translate(${to.left - at.left}px,${to.top - at.top}px) scale(${k})`, filter: "none" },
    ], { duration: t + 920, fill: "forwards" }, () => ghost.remove());
  }

  /** A Prize comes to the middle, turns over for whoever may see it, and goes to the hand. */
  private prize(e: GameEvent, from: Box, to: Box, at: number, landed: boolean): void {
    const open = !!e.key && this.app.match.sees(e.p!);
    const stage = this.stage, w = stage.width * (open ? 0.17 : 0.1), h = (w * 88) / 63;
    const big: Box = { left: stage.left + (stage.width - w) / 2, top: stage.top + (stage.height - h) / 2, width: w, height: h };
    if (open) this.later(at, () => this.add("dusk", "", null, [{ opacity: 0 }, { opacity: 1, offset: 0.2 }, { opacity: 1, offset: 0.7 }, { opacity: 0 }], 900));
    this.sound("prize", at + 120);
    const card = this.fly(open ? this.face(e.key!) : this.face(null), from, [{ to: big, ms: 300, hold: open ? 430 : 120 }, { to, ms: 260 }], at);
    card.dataset.glow = "";
    const el = landed ? this.find(`c${e.iid}`) : null;
    if (el) this.hide(el, at + (open ? 980 : 670));
  }

  /** Cards leave the deck one after another and turn over on the way. */
  private draw(events: GameEvent[], now: Map<string, Box>, at: number): number {
    if (!events.length) return at;
    const gap = events.length > 4 ? 65 : 110;
    events.forEach((e, i) => {
      const from = this.root.querySelector(`[data-deck="${e.p}"]`)?.getBoundingClientRect();
      const key = `c${e.iid}`, to = now.get(key) ?? this.handOf(e.p!);
      if (!from) return;
      const t = at + i * gap;
      this.sound("card", t);
      this.fly(this.face(null), from, [{ to, ms: 300 }], t);
      const el = now.has(key) ? this.find(key) : null;
      if (!el) return;
      this.run(el, [{ opacity: 0, transform: "rotateY(80deg)" }, { opacity: 0, transform: "rotateY(80deg)", offset: (t + 270) / (t + 420) }, { opacity: 1, transform: "none" }], { duration: t + 420 });
    });
    return at + events.length * gap + 250;
  }

  private banner(text: string): void {
    this.add("banner", text, null, [
      { transform: "translate(-50%,-50%) scaleX(.2)", opacity: 0 }, { transform: "translate(-50%,-50%)", opacity: 1, offset: 0.16 },
      { transform: "translate(-50%,-50%)", opacity: 1, offset: 0.8 }, { transform: "translate(-50%,-50%) scaleY(.2)", opacity: 0 },
    ], 1050);
  }

  private coin(heads: boolean): void {
    this.sound("coin");
    const el = this.add("coin", "", null, [
      { transform: "translate(-50%,60%) scale(.5) rotateX(0deg)", opacity: 0, easing: "ease-out" },
      { transform: `translate(-50%,-150%) scale(1.1) rotateX(${heads ? 900 : 990}deg)`, opacity: 1, offset: 0.34, easing: "ease-in" },
      { transform: `translate(-50%,-50%) scale(1) rotateX(1800deg)`, opacity: 1, offset: 0.58 },
      { transform: `translate(-50%,-50%) scale(1) rotateX(1800deg)`, opacity: 1, offset: 0.92 },
      { transform: `translate(-50%,-50%) scale(.9) rotateX(1800deg)`, opacity: 0 },
    ], 1300);
    el.dataset.heads = heads ? "yes" : "no";
    this.add("coin-says", heads ? "Heads" : "Tails", null, [{ opacity: 0 }, { opacity: 0, offset: 0.56 }, { opacity: 1, offset: 0.62 }, { opacity: 1, offset: 0.92 }, { opacity: 0 }], 1300);
  }

  private glow(box: Box, tone: string): void {
    const el = this.add("halo", "", null, [{ opacity: 0, transform: "scale(.96)" }, { opacity: 1, transform: "scale(1.02)", offset: 0.25 }, { opacity: 0, transform: "scale(1.1)" }], 640);
    el.dataset.tone = tone;
    this.place(el, box);
  }

  // --- tools -----------------------------------------------------------------

  private get still(): boolean {
    return matchMedia("(prefers-reduced-motion: reduce)").matches;
  }

  private get stage(): DOMRect {
    return this.root.querySelector(".stage")!.getBoundingClientRect();
  }

  private find(key: string): HTMLElement | null {
    return this.root.querySelector<HTMLElement>(`:scope > :not(.fx) [data-flip="${key}"]`);
  }

  /** Where cards of a player come from or go to when they are not to be seen one by one. */
  private handOf(seat: Seat): Box {
    const s = this.stage, w = s.width * 0.08, h = (w * 88) / 63;
    return { left: s.left + (s.width - w) / 2, top: seat === this.near ? s.bottom - h * 0.6 : s.top - h * 0.6, width: w, height: h };
  }

  private discardOf(seat: Seat): Box | null {
    return this.root.querySelector(`[data-discard="${seat}"]`)?.getBoundingClientRect() ?? null;
  }

  private face(key: string | null): HTMLElement {
    const el = document.createElement("div");
    render(<AppContext.Provider value={this.app}>{key ? <CardFace card={this.app.engine.card(key)} /> : <CardBack />}</AppContext.Provider>, el);
    return el;
  }

  private copy(el: HTMLElement): HTMLElement {
    const c = el.cloneNode(true) as HTMLElement;
    for (const x of [c, ...c.querySelectorAll<HTMLElement>("[data-flip],[data-ref]")]) {
      delete x.dataset.flip;
      delete x.dataset.ref;
      delete x.dataset.mark;
    }
    return c;
  }

  private place(el: HTMLElement, box: Box): void {
    Object.assign(el.style, { position: "fixed", margin: "0", left: `${box.left}px`, top: `${box.top}px`, width: `${box.width}px`, height: `${box.height}px` });
  }

  /** Sends a card along its legs and takes it away at the end. */
  private fly(el: HTMLElement, from: Box, legs: Leg[], delay: number): HTMLElement {
    const big = [from, ...legs.map((l) => l.to)].reduce((a, b) => (b.width > a.width ? b : a));
    el.classList.add("flying");
    this.place(el, { left: 0, top: 0, width: big.width, height: (big.width * 88) / 63 });
    const shape = (b: Box, turn = 0) => `translate(${b.left}px,${b.top}px) scale(${b.width / big.width}) rotate(${turn}deg)`;
    const total = legs.reduce((a, l) => a + l.ms + (l.hold ?? 0), 0);
    const frames: Keyframe[] = [{ transform: shape(from), opacity: 1, easing: EASE }];
    let at = 0;
    for (const l of legs) {
      at += l.ms;
      frames.push({ transform: shape(l.to, l.turn), opacity: l.fade ?? 1, offset: Math.min(1, at / total), easing: EASE });
      if (l.hold) frames.push({ transform: shape(l.to, l.turn), opacity: l.fade ?? 1, offset: Math.min(1, (at += l.hold) / total), easing: EASE });
    }
    el.style.visibility = "hidden";
    this.layer.append(el);
    this.later(delay, () => {
      el.style.visibility = "";
      this.run(el, frames, { duration: total, fill: "forwards" }, () => el.remove());
    });
    return el;
  }

  private add(cls: string, text: string, at: { left: number; top: number } | null, frames: Keyframe[], duration: number): HTMLElement {
    const el = document.createElement("b");
    el.className = cls;
    el.textContent = text;
    if (at) { el.style.left = `${at.left}px`; el.style.top = `${at.top}px`; }
    this.layer.append(el);
    this.run(el, frames, { duration, easing: "ease-out", fill: "forwards" }, () => el.remove());
    return el;
  }

  private hide(el: HTMLElement, ms: number): void {
    if (ms > 0) this.run(el, [{ opacity: 0 }, { opacity: 0 }], { duration: ms });
  }

  private run(el: HTMLElement, frames: Keyframe[], how: KeyframeAnimationOptions, done?: () => void): void {
    const a = el.animate(frames, how);
    this.running.add(a);
    a.finished.then(() => { if (how.fill !== "forwards" || done) this.running.delete(a); done?.(); }, () => {});
  }

  /** Puts what is still bent back into its place. Copies on the layer go on to their end. */
  private finish(): void {
    for (const a of this.running) {
      const el = (a.effect as KeyframeEffect | null)?.target;
      if (el && !this.layer.contains(el)) { a.cancel(); this.running.delete(a); }
    }
  }

  private later(ms: number, run: () => void): void {
    if (ms <= 0) return run();
    const t = window.setTimeout(() => { this.timers.delete(t); run(); }, ms);
    this.timers.add(t);
  }

  private wait(ms: number): Promise<void> {
    return new Promise((done) => this.later(ms, done));
  }

  private sound(name: Sound, at = 0): void {
    if (this.app.settings.get().sound) this.later(at, () => SOUND[name]());
  }
}
