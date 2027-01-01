import { Game, initSync } from "../../pkg/lantern_wasm.js";

type Job = { module: WebAssembly.Module } | { id: number; snapshot: string; policy: string; seed: string };

self.onmessage = ({ data }: MessageEvent<Job>) => {
  if ("module" in data) {
    initSync({ module: data.module });
    return;
  }
  try {
    const game = Game.fromSnapshot(data.snapshot);
    const action = game.bot(data.policy, data.seed);
    game.free();
    self.postMessage({ id: data.id, action });
  } catch (err) {
    self.postMessage({ id: data.id, error: err instanceof Error ? err.message : String(err) });
  }
};
