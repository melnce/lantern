/**
 * Moves what has changed its place, from where it was. The table is always the real one; an animation only
 * bends it for a moment, so nothing can get stuck.
 */
import type { Step } from "../app/match.ts";
import type { Seat } from "../engine/types.ts";

const MS = 320;

export class Motion {
  private places = new Map<string, DOMRect>();
  private readonly root: HTMLElement;
  private shown: Step | null = null;
  private near: Seat = 0;

  constructor(root: HTMLElement) {
    this.root = root;
  }

  show(step: Step, animate: boolean, near: Seat): void {
    const before = this.places;
    const now = new Map<string, DOMRect>();
    const els = [...this.root.querySelectorAll<HTMLElement>("[data-flip]")];
    for (const el of els) now.set(el.dataset.flip!, el.getBoundingClientRect());
    this.places = now;
    const first = this.shown == null || this.near !== near;
    this.shown = step;
    this.near = near;
    if (!animate || first || matchMedia("(prefers-reduced-motion: reduce)").matches) return;

    const deck = ([0, 1] as Seat[]).map((s) => this.root.querySelector(`[data-deck="${s}"] .back`)?.getBoundingClientRect());
    const owner = new Map<number, Seat>();
    for (const e of step.events) if (e.iid != null && e.p != null) owner.set(e.iid, e.p);
    for (const el of els) {
      const key = el.dataset.flip!;
      const to = now.get(key)!;
      const id = Number(key.slice(1));
      // A card that was nowhere on the table comes out of its deck; a Pokémon comes from its card.
      const from = before.get(key) ?? before.get(`c${id}`) ?? (owner.has(id) ? deck[owner.get(id)!] : undefined);
      if (!from || !to.width || !from.width) continue;
      const dx = from.left - to.left, dy = from.top - to.top, k = from.width / to.width;
      if (Math.abs(dx) + Math.abs(dy) < 2 && Math.abs(k - 1) < 0.02) continue;
      el.animate(
        [{ transformOrigin: "0 0", transform: `translate(${dx}px,${dy}px) scale(${k})`, zIndex: 40 }, { transformOrigin: "0 0", transform: "none", zIndex: 40 }],
        { duration: MS, easing: "cubic-bezier(.2,.8,.3,1)" },
      );
    }
    this.numbers(step, before);
    const turn = step.events.find((e) => e.e === "turn");
    if (turn) this.call(turn.p === near ? "Your turn" : "Their turn", "turn");
    for (const [i, e] of step.events.filter((x) => x.e === "coin").slice(0, 8).entries()) this.coin(/head/i.test(e.text ?? ""), i);
  }

  private call(text: string, tone: string): void {
    const el = document.createElement("b");
    el.className = "call";
    el.dataset.tone = tone;
    el.textContent = text;
    this.root.append(el);
    el.animate(
      [{ transform: "translate(-50%,-50%) scaleX(.2)", opacity: 0 }, { transform: "translate(-50%,-50%)", opacity: 1, offset: 0.18 }, { transform: "translate(-50%,-50%)", opacity: 1, offset: 0.8 }, { transform: "translate(-50%,-50%) scaleY(.1)", opacity: 0 }],
      { duration: 1000, easing: "ease-out" },
    ).finished.finally(() => el.remove());
  }

  private coin(heads: boolean, i: number): void {
    const el = document.createElement("b");
    el.className = "coin";
    el.dataset.heads = heads ? "yes" : "no";
    el.textContent = heads ? "Heads" : "Tails";
    el.style.marginLeft = `${i * 6.5}em`;
    this.root.append(el);
    const spin = heads ? 1080 : 1260;
    el.animate(
      [{ transform: "translate(-50%,40%) rotateX(0)", opacity: 0 }, { transform: `translate(-50%,-190%) rotateX(${spin / 2}deg)`, opacity: 1, offset: 0.3 },
        { transform: "translate(-50%,-50%) rotateX(1080deg)", opacity: 1, offset: 0.6 }, { transform: "translate(-50%,-50%) rotateX(1080deg)", opacity: 1, offset: 0.9 }, { transform: "translate(-50%,-50%) rotateX(1080deg)", opacity: 0 }],
      { duration: 1400, delay: i * 120, easing: "ease-out", fill: "backwards" },
    ).finished.finally(() => el.remove());
  }

  /** What was dealt and healed rises from where the Pokémon stands, or stood. */
  private numbers(step: Step, before: Map<string, DOMRect>): void {
    const sums = new Map<number, number>();
    for (const e of step.events) {
      if (e.uid == null || !e.n) continue;
      if (e.e === "damage" || e.e === "counters") sums.set(e.uid, (sums.get(e.uid) ?? 0) - e.n * (e.e === "counters" ? 10 : 1));
      if (e.e === "heal") sums.set(e.uid, (sums.get(e.uid) ?? 0) + e.n);
    }
    const attack = step.events.find((e) => e.e === "attack");
    if (attack?.uid != null) this.lunge(attack.uid);
    for (const [uid, n] of sums) {
      const at = before.get(`p${uid}`) ?? this.places.get(`p${uid}`);
      if (!at || !n) continue;
      const el = document.createElement("b");
      el.className = "float";
      el.dataset.tone = n < 0 ? "hit" : "heal";
      el.textContent = n < 0 ? `−${-n}` : `+${n}`;
      el.style.left = `${at.left + at.width / 2}px`;
      el.style.top = `${at.top + at.height / 2}px`;
      document.body.append(el);
      el.animate(
        [{ transform: "translate(-50%,-50%) scale(.6)", opacity: 0 }, { transform: "translate(-50%,-70%) scale(1.15)", opacity: 1, offset: 0.2 },
          { transform: "translate(-50%,-90%) scale(1)", opacity: 1, offset: 0.75 }, { transform: "translate(-50%,-150%)", opacity: 0 }],
        { duration: 1100, easing: "ease-out" },
      ).finished.finally(() => el.remove());
    }
  }

  private lunge(uid: number): void {
    const el = this.root.querySelector<HTMLElement>(`[data-flip="p${uid}"]`);
    if (!el) return;
    const up = el.closest("[data-far]") ? 1 : -1;
    el.animate([{ transform: "none" }, { transform: `translateY(${up * 22}%)`, offset: 0.35 }, { transform: "none" }], { duration: 380, easing: "ease-in-out" });
  }
}
