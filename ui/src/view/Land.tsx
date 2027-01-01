/**
 * The ground a player stands on: a landscape in the energy type of their deck, seen from their own side.
 * Flat layers, pale at the middle of the table and deep at the player's edge. Drawn on 1600 × 450.
 */
import type { JSX } from "preact";
import type { EnergyType } from "../engine/types.ts";

type Land = { ground: [string, string]; shapes: () => JSX.Element };

/** A band across the whole width whose upper edge goes through these heights. */
const band = (fill: string, ys: number[], key = 0) => {
  const dx = 1600 / (ys.length - 1);
  let d = `M0 450V${ys[0]}`;
  for (let i = 1; i < ys.length; i++) d += `C${(i - 0.5) * dx} ${ys[i - 1]} ${(i - 0.5) * dx} ${ys[i]} ${i * dx} ${ys[i]}`;
  return <path key={key} fill={fill} d={`${d}V450Z`} />;
};
const ridge = (fill: string, points: string) => <path fill={fill} d={`M0 450L${points}L1600 450Z`} />;
const many = <T,>(list: T[], draw: (v: T, i: number) => JSX.Element) => <>{list.map(draw)}</>;

const LANDS: Record<EnergyType, Land> = {
  grass: {
    ground: ["#b9e07c", "#7cc65a"],
    shapes: () => (<>
      {band("#9bd468", [120, 70, 130, 80, 140])}{band("#6cbb52", [210, 250, 180, 240, 200])}{band("#3f9a47", [330, 300, 350, 290, 340])}{band("#257a3c", [420, 390, 425, 400, 410])}
      {many([90, 250, 1330, 1500], (x, i) => <g key={i} fill="#1f6a37"><circle cx={x} cy={300 + (i % 2) * 30} r="46" /><circle cx={x + 42} cy={326 + (i % 2) * 30} r="34" /><circle cx={x - 40} cy={328 + (i % 2) * 30} r="32" /><path fill="#58b04c" d={`M${x - 34} ${290 + (i % 2) * 30}a40 40 0 0 1 50-30 46 46 0 0 0-50 30Z`} /></g>)}
    </>),
  },
  fire: {
    ground: ["#ffc46b", "#f58a42"],
    shapes: () => (<>
      {ridge("#ee7438", "0 170 220 60 330 120 420 90 700 210 980 190 1200 70 1290 40 1390 50 1600 180")}
      {ridge("#c94a2b", "0 280 180 180 420 290 760 330 1100 300 1400 190 1600 270")}
      {band("#8f2b25", [350, 330, 380, 340, 355])}
      <path fill="#ffd45a" d="M1290 40 1390 50 1372 92l-26-16-20 40-18-30-26 24ZM0 420c200-50 330 20 520-16 220-42 330 30 560 6 200-22 330-34 520 4v36H0Z" />
      <path fill="#ff8a3c" d="M0 440c220-36 340 16 540-8 240-30 340 20 560 4 200-14 320-22 500 2v12H0Z" />
    </>),
  },
  water: {
    ground: ["#a5e4f5", "#5dbbe8"],
    shapes: () => (<>
      {many([0, 1, 2, 3], (i) => <path key={i} fill={["#7fd0ee", "#44a6e0", "#2a82c9", "#1a5fa3"][i]} d={`M0 450V${110 + i * 90}${Array.from({ length: 9 }, () => `q50 ${-46 + i * 4} 100 0t100 0`).join("")}V450Z`} transform={`translate(${-i * 60} 0)`} />)}
      {many([[170, 262], [1380, 250], [1480, 340], [300, 350]], ([x, y], i) => <path key={i} fill="none" stroke="#eafaff" stroke-width="7" stroke-linecap="round" d={`M${x} ${y}q28-22 56 0t56 0`} />)}
    </>),
  },
  lightning: {
    ground: ["#fff0a0", "#ffd84a"],
    shapes: () => (<>
      {ridge("#ffc933", "0 150 130 90 110 160 330 70 300 170 560 120 800 200 1040 120 1300 170 1270 70 1490 160 1470 90 1600 150")}
      {ridge("#f0a51e", "0 290 170 210 150 300 420 230 800 320 1180 230 1450 300 1430 210 1600 290")}
      {ridge("#b96c12", "0 400 300 340 270 400 800 410 1330 400 1300 340 1600 400")}
      {many([[150, 190], [1400, 180]], ([x, y], i) => <path key={i} fill="#fffbe0" d={`M${x} ${y}l-46 84h34l-20 76 82-104h-38l22-56Z`} />)}
    </>),
  },
  psychic: {
    ground: ["#f3c3ea", "#cf8fdc"],
    shapes: () => (<>
      {many([0, 1, 2, 3], (i) => <ellipse key={i} cx="800" cy="520" rx={1080 - i * 130} ry={430 - i * 82} fill={["#bd78d2", "#9b58bb", "#7940a0", "#582c80"][i]} />)}
      {many([[170, 150, 26], [330, 90, 14], [1290, 80, 16], [1440, 160, 28], [1540, 70, 12], [60, 60, 12]], ([x, y, r], i) => <path key={i} fill="#fff3fb" d={`M${x} ${y! - r!}q${r! * 0.15} ${r! * 0.85} ${r} ${r}q${-r! * 0.85} ${r! * 0.15} ${-r!} ${r}q${-r! * 0.15} ${-r! * 0.85} ${-r!} ${-r!}q${r! * 0.85} ${-r! * 0.15} ${r} ${-r!}Z`} />)}
    </>),
  },
  fighting: {
    ground: ["#ffd9a0", "#f2b06a"],
    shapes: () => (<>
      <path fill="#e5925a" d="M0 450V80h210l26 60h120l20 70h180l60 90h380l60-90h160l24-80h150l30-60h180v380Z" />
      <path fill="#ca6e40" d="M0 450V190h150l26 60h170l40 80h830l40-70h150l24-70h170v260Z" />
      <path fill="#9f4c31" d="M0 450V310h120l24 50h260l30 40h760l34-50h230l20-50h122v150Z" />
      <path fill="none" stroke="#ffe3bb" stroke-opacity=".55" stroke-width="6" d="M0 110h190M1440 100h160M0 222h132M1470 222h130M0 342h104" />
    </>),
  },
  darkness: {
    ground: ["#4d7690", "#2c4f6a"],
    shapes: () => (<>
      <circle cx="1390" cy="120" r="66" fill="#f5edc4" /><circle cx="1420" cy="102" r="56" fill="#3c6280" />
      {many([[120, 90], [260, 50], [410, 120], [1210, 60], [1530, 190], [60, 180]], ([x, y], i) => <circle key={i} cx={x} cy={y} r={i % 2 ? 5 : 8} fill="#f5edc4" />)}
      {ridge("#21405a", "0 250 190 150 330 240 520 190 800 290 1080 200 1260 260 1420 190 1600 260")}
      {ridge("#162c43", "0 350 260 260 480 350 800 370 1120 330 1390 270 1600 350")}
      {ridge("#0d1c2f", "0 430 300 380 800 430 1300 380 1600 425")}
    </>),
  },
  metal: {
    ground: ["#dfe9ee", "#b4c6d0"],
    shapes: () => (<>
      {many(Array.from({ length: 44 }, (_, i) => i), (i) => {
        const row = Math.floor(i / 11), x = (i % 11) * 160 + (row % 2) * 80 - 40, y = 70 + row * 122;
        return <path key={i} fill={["#c9d7df", "#a5b8c4", "#8298a6", "#5f7685"][row]} stroke="#eef4f7" stroke-opacity=".5" stroke-width="4" d={`M${x} ${y}l80 40v82l-80 40-80-40v-82Z`} />;
      })}
    </>),
  },
  dragon: {
    ground: ["#bfeee6", "#6fcbd0"],
    shapes: () => (<>
      {ridge("#49a9ba", "0 210 150 90 240 160 380 70 560 220 800 250 1040 210 1230 80 1350 160 1460 100 1600 210")}
      {many([0, 1, 2], (i) => <path key={i} fill={["#2f86a3", "#f3d27a", "#d9a441"][i]} d={`M0 450V${270 + i * 66}${Array.from({ length: 10 }, (_, n) => `a${100 + ((n + i) % 3) * 8} ${52 - i * 6} 0 0 1 200 0`).join("")}V450Z`} transform={`translate(${-i * 70} 0)`} />)}
      <path fill="#a8742a" d="M0 450v-20q400-26 800-6t800-6v32Z" />
    </>),
  },
  colorless: {
    ground: ["#e6f4fb", "#bfdff0"],
    shapes: () => (<>
      {many([0, 1, 2, 3], (i) => <path key={i} fill={["#d3eaf5", "#b0d3e8", "#8ab6d3", "#6393b6"][i]} d={`M0 450V${150 + i * 80}${Array.from({ length: 9 }, (_, n) => `a${100} ${60 - ((n + i) % 2) * 18} 0 0 1 200 0`).join("")}V450Z`} transform={`translate(${-((i * 90) % 200)} 0)`} />)}
    </>),
  },
};

export function Land({ type, far }: { type: EnergyType; far?: boolean }) {
  const land = LANDS[type];
  return (
    <div class="land" data-far={far || undefined} style={{ background: `linear-gradient(${land.ground[0]}, ${land.ground[1]})` }}>
      <svg viewBox="0 0 1600 450" preserveAspectRatio="none" aria-hidden="true">{land.shapes()}</svg>
    </div>
  );
}
