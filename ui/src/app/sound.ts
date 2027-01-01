/** Short sounds, made on the spot, so nothing has to be loaded. */
let ctx: AudioContext | null = null;
let noise: AudioBuffer | null = null;

type Tone = { f: number; to?: number; at?: number; for: number; gain: number; wave?: OscillatorType };
type Hiss = { at?: number; for: number; gain: number; low: number; high: number };

function play(tones: Tone[], hisses: Hiss[] = []): void {
  try {
    ctx ??= new AudioContext();
    if (ctx.state === "suspended") void ctx.resume();
    const t0 = ctx.currentTime;
    const fade = (gain: number, at: number, len: number) => {
      const g = ctx!.createGain();
      g.gain.setValueAtTime(0.0001, t0 + at);
      g.gain.exponentialRampToValueAtTime(gain, t0 + at + 0.008);
      g.gain.exponentialRampToValueAtTime(0.0001, t0 + at + len);
      g.connect(ctx!.destination);
      return g;
    };
    for (const { f, to = f, at = 0, for: len, gain, wave = "sine" } of tones) {
      const o = ctx.createOscillator();
      o.type = wave;
      o.frequency.setValueAtTime(f, t0 + at);
      o.frequency.exponentialRampToValueAtTime(to, t0 + at + len);
      o.connect(fade(gain, at, len));
      o.start(t0 + at);
      o.stop(t0 + at + len);
    }
    for (const { at = 0, for: len, gain, low, high } of hisses) {
      if (!noise) {
        noise = ctx.createBuffer(1, ctx.sampleRate, ctx.sampleRate);
        const d = noise.getChannelData(0);
        for (let i = 0; i < d.length; i++) d[i] = Math.random() * 2 - 1;
      }
      const s = ctx.createBufferSource();
      s.buffer = noise;
      const band = ctx.createBiquadFilter();
      band.type = "bandpass";
      band.frequency.setValueAtTime(low, t0 + at);
      band.frequency.exponentialRampToValueAtTime(high, t0 + at + len);
      s.connect(band).connect(fade(gain, at, len));
      s.start(t0 + at, Math.random() * 0.5, len);
    }
  } catch { /* A table without sound is still a table. */ }
}

export const SOUND = {
  card: () => play([], [{ for: 0.11, gain: 0.16, low: 1800, high: 4200 }]),
  land: () => play([{ f: 190, to: 90, for: 0.09, gain: 0.16 }], [{ for: 0.05, gain: 0.12, low: 2600, high: 900 }]),
  energy: () => play([{ f: 620, to: 930, for: 0.16, gain: 0.07, wave: "triangle" }, { f: 1240, at: 0.09, for: 0.28, gain: 0.05 }]),
  evolve: () => play([523, 659, 784, 1047].map((f, i) => ({ f, at: i * 0.07, for: 0.34, gain: 0.055, wave: "triangle" as const }))),
  charge: () => play([{ f: 140, to: 620, for: 0.34, gain: 0.07, wave: "sawtooth" }], [{ for: 0.36, gain: 0.07, low: 400, high: 3600 }]),
  hit: () => play([{ f: 170, to: 42, for: 0.3, gain: 0.34 }], [{ for: 0.2, gain: 0.34, low: 1500, high: 260 }]),
  ko: () => play([{ f: 520, to: 70, for: 0.55, gain: 0.13, wave: "square" }], [{ at: 0.1, for: 0.5, gain: 0.16, low: 900, high: 180 }]),
  prize: () => play([784, 988, 1319, 1568].map((f, i) => ({ f, at: i * 0.06, for: 0.42, gain: 0.05 }))),
  coin: () => play([{ f: 2100, for: 0.3, gain: 0.05, wave: "triangle" }, { f: 2750, at: 0.05, for: 0.36, gain: 0.04 }]),
  turn: () => play([{ f: 440, for: 0.2, gain: 0.06, wave: "triangle" }, { f: 660, at: 0.11, for: 0.32, gain: 0.06, wave: "triangle" }]),
  win: () => play([523, 659, 784, 1047, 1319].map((f, i) => ({ f, at: i * 0.12, for: 0.6, gain: 0.07, wave: "triangle" as const }))),
  lose: () => play([440, 392, 330, 262].map((f, i) => ({ f, at: i * 0.17, for: 0.5, gain: 0.06, wave: "triangle" as const }))),
};
export type Sound = keyof typeof SOUND;
