/**
 * One recogniser for mouse and touch. It knows gestures and `data-ref` names; what they mean is looked up
 * in the legal actions. Tap or drag a card to play it, tap a Pokémon for what it can do, hover or hold to read.
 */
import { PLAY_ZONE } from "../model/actions.ts";
import type { Ref } from "../engine/types.ts";
import type { App } from "../view/context.ts";

const DRAG_PX = 8;
const HOLD_MS = 380;

export function bindPointer(root: HTMLElement, app: App): () => void {
  const { match, screen } = app;
  let press: { id: number; ref: Ref | null; el: HTMLElement | null; x: number; y: number; timer: number; read: boolean; ghost: HTMLElement | null } | null = null;
  const stop = new AbortController();
  const on = { signal: stop.signal };

  const at = (t: EventTarget | null) => (t instanceof Element ? t.closest<HTMLElement>("[data-ref]") : null);
  const refAt = (x: number, y: number): Ref | null => {
    for (const el of document.elementsFromPoint(x, y)) {
      const hit = el.closest<HTMLElement>("[data-ref]");
      if (hit && !hit.classList.contains("ghost")) return hit.dataset.ref!;
    }
    return null;
  };
  const read = (target: EventTarget | null, pinned: boolean) => {
    const el = target instanceof Element ? target.closest<HTMLElement>("[data-read]") : null;
    const now = screen.get().read;
    if (!el) {
      if (now && (!now.pinned || pinned)) screen.set({ read: null });
      return;
    }
    const key = el.dataset.read!, ref = el.closest<HTMLElement>("[data-ref]")?.dataset.ref ?? null;
    if (now?.key !== key || now.ref !== ref || now.pinned !== pinned) screen.set({ read: { key, ref, pinned } });
  };

  function choose(ref: Ref): boolean {
    const action = match.state.get().touch?.pick.get(ref);
    if (action) match.act(action);
    return action != null;
  }

  /** Holds a Pokémon up large. */
  function open(ref: Ref): boolean {
    if (!ref.startsWith("p:")) return false;
    screen.set({ menu: screen.get().menu === ref ? null : ref, read: null });
    return true;
  }

  /** Returns whether the tap did something. */
  function tap(ref: Ref): boolean {
    const { touch, aim } = match.state.get();
    if (!touch) return false;
    if (screen.get().busy) return true;
    if (!match.mayAct) return open(ref);
    if (aim) {
      if (aim.kind === "play") {
        // The card itself once more, or its place.
        const direct = touch.direct.get(aim.from) ?? [];
        if (ref === PLAY_ZONE && direct.length > 1) return true;
        if (ref === PLAY_ZONE || ref === aim.from) match.act(direct[0]);
        else match.aim(null);
        return true;
      }
      const target = touch.aim.get(aim.from)?.to.get(ref);
      if (target) match.act(target);
      else match.aim(null);
      return target != null || ref === aim.from;
    }
    if (match.step?.all.choice) return choose(ref) || open(ref);
    if (open(ref)) return true;
    const onto = touch.aim.get(ref);
    if (onto) {
      match.aim({ from: ref, kind: onto.kind });
      return true;
    }
    const direct = touch.direct.get(ref);
    if (direct && ref === "stadium") match.act(direct[0]);
    else if (direct) match.aim({ from: ref, kind: "play" });
    return direct != null;
  }

  function beginDrag(): boolean {
    if (!press?.ref?.startsWith("c:") || !press.el?.classList.contains("card") || !match.mayAct || screen.get().busy || match.step?.all.choice) return false;
    const { touch } = match.state.get();
    const onto = touch?.aim.get(press.ref);
    if (!onto && !touch?.direct.has(press.ref)) return false;
    match.aim({ from: press.ref, kind: onto?.kind ?? "play" });
    const box = press.el.getBoundingClientRect();
    const ghost = press.el.cloneNode(true) as HTMLElement;
    ghost.classList.add("ghost");
    delete ghost.dataset.flip;
    ghost.style.width = `${box.width}px`;
    ghost.style.height = `${box.height}px`;
    document.body.append(ghost);
    press.el.dataset.dragging = "";
    press.ghost = ghost;
    return true;
  }

  function drop(ref: Ref, x: number, y: number): void {
    const { touch } = match.state.get();
    const over = refAt(x, y);
    const onto = touch?.aim.get(ref);
    if (onto) {
      const target = over && onto.to.get(over);
      match.aim(null);
      if (target) match.act(target);
      return;
    }
    const home = document.elementsFromPoint(x, y).some((el) => el.closest(".hand:not([data-far])"));
    const direct = touch?.direct.get(ref) ?? [];
    // With two ways to use it the middle of the table asks which.
    if (!home && direct.length > 1) return;
    match.aim(null);
    if (!home) match.act(direct[0]);
  }

  function end(): void {
    if (!press) return;
    clearTimeout(press.timer);
    press.ghost?.remove();
    if (press.el) delete press.el.dataset.dragging;
    press = null;
  }

  root.addEventListener("pointerdown", (e) => {
    if (e.button !== 0 || press) return;
    const el = at(e.target);
    const target = e.target;
    press = { id: e.pointerId, ref: el?.dataset.ref ?? null, el, x: e.clientX, y: e.clientY, timer: 0, read: false, ghost: null };
    const mine = press;
    if (e.pointerType !== "mouse") {
      mine.timer = window.setTimeout(() => {
        if (press !== mine || mine.ghost) return;
        mine.read = true;
        read(target, true);
      }, HOLD_MS);
    }
  }, on);

  window.addEventListener("pointermove", (e) => {
    if (!press) {
      // A card of the hand comes up by itself, a Pokémon held up large is read there.
      const own = e.target instanceof Element && e.target.closest(".hand:not([data-far]), .zoom");
      if (e.pointerType === "mouse" && !screen.get().read?.pinned) read(own ? null : e.target, false);
      return;
    }
    if (e.pointerId !== press.id) return;
    if (!press.ghost) {
      if (press.read || Math.hypot(e.clientX - press.x, e.clientY - press.y) < DRAG_PX) return;
      clearTimeout(press.timer);
      if (!beginDrag()) return;
    }
    press.ghost!.style.translate = `${e.clientX}px ${e.clientY}px`;
  }, on);

  window.addEventListener("pointerup", (e) => {
    if (!press || e.pointerId !== press.id) return;
    const { ref, ghost, x, y, read: wasRead } = press;
    end();
    if (ghost && ref) return drop(ref, e.clientX, e.clientY);
    if (wasRead || Math.hypot(e.clientX - x, e.clientY - y) > DRAG_PX * 2) return;
    if (ref && tap(ref)) return;
    const inMenu = e.target instanceof Element && e.target.closest(".zoom, .zone, .ribbon, .tools, .dialbox, .logbox, .choice, .panel");
    if (!inMenu) {
      if (match.state.get().aim) match.aim(null);
      if (screen.get().menu) screen.set({ menu: null });
    }
    // A thing without an action is read. The next tap beside it puts the text away.
    if (!(e.target instanceof Element && e.target.closest(".reader, .panel, .logbox"))) {
      if (ref || screen.get().read?.pinned) read(e.target, e.pointerType !== "mouse" || ref != null);
      if (!ref) screen.set({ read: null });
    }
  }, on);
  window.addEventListener("pointercancel", () => { match.aim(null); end(); }, on);
  root.addEventListener("contextmenu", (e) => { if (at(e.target)) e.preventDefault(); }, on);

  window.addEventListener("keydown", (e) => {
    if (e.ctrlKey || e.metaKey || e.altKey) return;
    if (e.target instanceof HTMLElement && e.target.closest("input, textarea, select")) return;
    const { touch } = match.state.get();
    const key = e.key.toLowerCase();
    if (key === "escape") {
      if (screen.get().panel) screen.set({ panel: null });
      else {
        match.aim(null);
        screen.set({ menu: null, read: null, log: false });
      }
    } else if (screen.get().panel || !touch) return;
    else if (key === "z") match.undo();
    else if (key === "y") match.redo();
    else if (key === "e") match.act(touch.end);
    else if (key === "p" && !match.mayAct) match.setPaused(!match.state.get().paused);
    else if (/^[1-9]$/.test(key)) match.act(touch.attacks.get(Number(key) - 1));
  }, on);

  return () => { end(); stop.abort(); };
}
