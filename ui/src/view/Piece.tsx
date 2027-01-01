/** A Pokémon in play. */
import { typeOf } from "../engine/catalog.ts";
import type { Pokemon } from "../engine/types.ts";
import { monRef } from "../model/actions.ts";
import { Art } from "./CardFace.tsx";
import { useApp } from "./context.ts";
import { KindGlyph, Orb } from "./glyphs.tsx";

const SHORT: Record<string, string> = { poisoned: "Poisoned", burned: "Burned", asleep: "Asleep", paralyzed: "Paralyzed", confused: "Confused" };

export type Mark = "ready" | "target" | "aiming" | null;

/** `ability`: it has an Ability that can be used now. */
export function Piece({ mon, active, mark, menu, ability }: { mon: Pokemon; active: boolean; mark: Mark; menu: boolean; ability: boolean }) {
  const { engine } = useApp();
  const ref = monRef(mon.uid);
  if (mon.hidden || !mon.key) {
    return <div class="piece piece--hidden" data-active={active || undefined} data-ref={ref} data-flip={`p${mon.uid}`}><span class="back" /></div>;
  }
  const card = engine.card(mon.key);
  const share = Math.max(0, mon.hp / mon.maxHp);
  return (
    <button type="button" class="piece" data-type={card.type ?? "colorless"} data-active={active || undefined} data-mark={mark ?? undefined}
      data-menu={menu || undefined} data-ref={ref} data-flip={`p${mon.uid}`} data-read={mon.key}
      aria-label={`${card.name}, ${mon.hp} of ${mon.maxHp} HP`}>
      <span class="piece-body">
        <span class="piece-art"><KindGlyph card={card} /><Art card={card} class="piece-print" /></span>
        <span class="piece-name">{card.name}</span>
        {card.prizes > 1 && <span class="piece-prizes" title={`Gives up ${card.prizes} Prize cards`}>{card.prizes}</span>}
        {mon.conditions.length > 0 && (
          <span class="piece-conditions">{mon.conditions.map((c) => <i key={c} data-condition={c}>{SHORT[c] ?? c}</i>)}</span>
        )}
        <span class="piece-hp" data-level={share <= 0.2 ? "low" : share <= 0.5 ? "half" : "high"}>
          <b>{mon.hp}</b><small>/{mon.maxHp}</small>
          <span class="bar"><em>HP</em><i><i style={{ width: `${share * 100}%` }} /></i></span>
        </span>
      </span>
      {mon.energy.length > 0 && <span class="piece-energy"><Energies mon={mon} /></span>}
      {mon.tools.map((t) => <span class="piece-tool" key={t.iid} data-read={t.key ?? undefined}>{t.key ? engine.card(t.key).name : "Tool"}</span>)}
      {ability && <span class="piece-ability" title="Ability ready" />}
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
