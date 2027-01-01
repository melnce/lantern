/** The Rust engine in the browser. Its calls speak JSON text; from here on everything is parsed. */
import init, { Game as Raw, botPolicies, catalog, decks } from "../../pkg/lantern_wasm.js";
import wasmUrl from "../../pkg/lantern_wasm_bg.wasm?url";
import BotWorker from "./bot-worker.ts?worker&inline";
import { unknownCard, type Engine, type Thinker } from "./engine.ts";
import { readCard, readDecks, readList } from "./catalog.ts";
import type { Action, Game, GameEvent, LegalAction, Policy, View } from "./types.ts";

class WasmGame implements Game {
  private readonly raw: Raw;
  constructor(raw: Raw) {
    this.raw = raw;
  }
  view = (viewer: 0 | 1 | -1): View => JSON.parse(this.raw.view(viewer)) as View;
  legal = (): LegalAction[] => JSON.parse(this.raw.legal()) as LegalAction[];
  apply = (action: Action): GameEvent[] => JSON.parse(this.raw.apply(JSON.stringify(action))) as GameEvent[];
  startEvents = (): GameEvent[] => JSON.parse(this.raw.startEvents()) as GameEvent[];
  clone = (): Game => new WasmGame(this.raw.clone());
  snapshot = (): string => this.raw.snapshot();
  free = (): void => this.raw.free();
  bot = (policy: string, seed: string): Action => (JSON.parse(this.raw.bot(policy, seed)) as LegalAction).action;
}

/** In the one-file build the engine is part of the page, which may not fetch anything. */
async function bytesOf(url: string): Promise<BufferSource> {
  if (!url.startsWith("data:")) return (await fetch(url)).arrayBuffer();
  return Uint8Array.from(atob(url.slice(url.indexOf(",") + 1)), (c) => c.charCodeAt(0));
}

export async function openWasm(): Promise<{ engine: Engine; thinker: Thinker }> {
  const module = await WebAssembly.compile(await bytesOf(wasmUrl));
  await init({ module_or_path: module });
  const cards = new Map((JSON.parse(catalog()) as Parameters<typeof readCard>[0][]).map(readCard).map((c) => [c.key, c]));
  const own = new Map<string, string>();
  const engine: Engine = {
    cards,
    decks: readDecks(JSON.parse(decks())),
    policies: JSON.parse(botPolicies()) as Policy[],
    card: (key) => cards.get(key) ?? unknownCard(key),
    deckText: (id) => own.get(id) ?? id,
    readDeck: (o) => {
      own.set(o.id, o.text);
      return { id: o.id, name: o.name, note: "", cards: readList(o.text, cards) };
    },
    create: (seed, a, b, first) => new WasmGame(new Raw(seed, a, b, JSON.stringify(first === "coin" ? {} : { first }))),
    fromPosition: (json) => new WasmGame(Raw.fromPosition(json)),
    load: (snapshot) => new WasmGame(Raw.fromSnapshot(snapshot)),
  };
  return { engine, thinker: workerThinker(module) };
}

/** The bot thinks beside the page. Without workers it thinks on the page itself. */
function workerThinker(module: WebAssembly.Module): Thinker {
  let worker: Worker | null = null;
  let next = 1;
  const open = new Map<number, { done(a: Action): void; fail(e: Error): void; here(): Action }>();
  const giveUp = () => {
    worker = null;
    for (const job of open.values()) {
      try { job.done(job.here()); } catch (err) { job.fail(err as Error); }
    }
    open.clear();
  };
  try {
    worker = new BotWorker();
    worker.onerror = giveUp;
    worker.onmessage = ({ data }: MessageEvent<{ id: number; action?: string; error?: string }>) => {
      const job = open.get(data.id);
      open.delete(data.id);
      if (data.action) job?.done((JSON.parse(data.action) as LegalAction).action);
      else job?.fail(new Error(data.error ?? "no answer"));
    };
    worker.postMessage({ module });
  } catch {
    worker = null;
  }
  return {
    think(game, policy, seed) {
      const here = () => (game as WasmGame).bot(policy, seed);
      if (!worker) return new Promise((done) => setTimeout(() => done(here())));
      return new Promise((done, fail) => {
        const id = next++;
        open.set(id, { done, fail, here });
        worker!.postMessage({ id, snapshot: game.snapshot(), policy, seed });
      });
    },
  };
}
