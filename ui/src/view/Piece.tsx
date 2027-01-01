/** A Pokémon in play: its card, and on it what has happened to it. */
import { typeOf } from "../engine/catalog.ts";
import type { Pokemon } from "../engine/types.ts";
import { monRef } from "../model/actions.ts";
import { Art, CardFace } from "./CardFace.tsx";
import { useApp } from "./context.ts";
import { KindGlyph, Orb } from "./glyphs.tsx";

const SHORT: Record<string, string> = { poisoned: "Poisoned", burned: "Burned", asleep: "Asleep", paralyzed: "Paralyzed", confused: "Confused" };

export type Mark = "ready" | "target" | "aiming" | null;

/** `ability`: it has an Ability that can be used now. */
export function Piece({ mon, active, mark, ability }: { mon: Pokemon; active: boolean; mark: Mark; ability: boolean }) {
  const { engine } = useApp();
  const ref = monRef(mon.uid);
  if (mon.hidden || !mon.key) {
    return <div class="piece piece--hidden" data-active={active || undefined} data-ref={ref} data-flip={`p${mon.uid}`}><span class="back" /></div>;
  }
  const card = engine.card(mon.key);
  const type = typeOf(mon.types[0]) ?? card.type ?? "colorless";
  return (
    <button type="button" class="piece" data-type={type} data-active={active || undefined} data-mark={mark ?? undefined}
      data-ref={ref} data-flip={`p${mon.uid}`} data-read={mon.key} data-turned={mon.conditions.find((c) => c !== "poisoned" && c !== "burned")}
      aria-label={`${card.name}, ${mon.hp} of ${mon.maxHp} HP`}>
      <CardFace card={card} />
      <span class="piece-hp" data-low={mon.hp <= mon.maxHp / 3 || undefined}>{mon.hp}<Orb type={type} /></span>
      <span class="piece-marks">
        {mon.damage > 0 && <b class="piece-damage" key={mon.damage}>{mon.damage}</b>}
        {mon.conditions.map((c) => <i key={c} data-condition={c} title={SHORT[c]}>{SHORT[c]?.slice(0, 3) ?? c}</i>)}
        {mon.effects.length > 0 && <i class="piece-effect" title={mon.effects.join("\n")}>!</i>}
      </span>
      {mon.tools.length > 0 && (
        <span class="piece-tools">
          {mon.tools.map((t) => t.key && <span class="piece-tool" key={t.iid} data-read={t.key} title={engine.card(t.key).name}><KindGlyph card={engine.card(t.key)} /><Art card={engine.card(t.key)} class="piece-tool-print" /></span>)}
        </span>
      )}
      {mon.energy.length > 0 && <span class="piece-energy"><Energies mon={mon} /></span>}
      {ability && <span class="piece-ability">Ability</span>}
    </button>
  );
}

function Energies({ mon }: { mon: Pokemon }) {
  // Six discs fit. More of them are told as a number.
  const units = mon.energy.flatMap((e) => e.units);
  const shown = units.slice(0, units.length > 6 ? 5 : 6);
  return (
    <>
      {shown.map((u, i) => <Unit key={i} unit={u} />)}
      {units.length > shown.length && <b class="piece-more">+{units.length - shown.length}</b>}
    </>
  );
}

/** One Energy. Special Energy may count as any type, or as one of two. */
function Unit({ unit }: { unit: string }) {
  if (unit === "Any") return <span class="orb orb--any" title="Any type" />;
  const [one = "colorless", two] = unit.split("|").map((t) => typeOf(t) ?? "colorless");
  if (!two) return <Orb type={one} />;
  return <span class="orb orb--two" title={`${one} or ${two}`}><i data-type={one} /><i data-type={two} /></span>;
}
