//! JSON for a screen: the table as one player may see it, action labels, events.
use crate::cards::{CardDb, Ty};
use crate::ctx::Event;
use crate::state::*;
use serde_json::{json, Value};

/// `viewer` None sees everything.
pub fn view(db: &CardDb, s: &State, viewer: Option<u8>) -> Value {
    let sees = |i: Iid| viewer.is_none_or(|v| s.knows(v, i));
    let card = |i: Iid| json!({"iid": i, "key": sees(i).then(|| &s.def(db, i).key)});
    let cards = |v: &[Iid]| v.iter().map(|&i| card(i)).collect::<Vec<_>>();
    let poke = |p: u8, k: &Poke| {
        let hidden = s.phase == Phase::Setup && viewer.is_some_and(|v| v != p);
        if hidden {
            return json!({"uid": k.uid(), "key": null, "hidden": true, "cards": [], "energy": [], "tools": [], "types": [],
                "conditions": [], "effects": [], "hp": 0, "maxHp": 0, "damage": 0, "retreatCost": 0, "weakness": null,
                "attacks": [], "abilityUsed": false, "abilityOff": false, "isNew": false});
        }
        let d = s.pdef(db, k);
        let max = s.max_hp(db, k);
        let mut cond = vec![];
        if k.poison {
            cond.push("poisoned");
        }
        if k.burn {
            cond.push("burned");
        }
        match k.rot {
            Some(Rot::Asleep) => cond.push("asleep"),
            Some(Rot::Paralyzed) => cond.push("paralyzed"),
            Some(Rot::Confused) => cond.push("confused"),
            None => {}
        }
        let fx: Vec<String> = k
            .fx
            .iter()
            .filter(|f| f.turn >= s.turn)
            .map(|f| {
                let when = if f.turn == s.turn { "this turn" } else if f.turn == s.turn + 1 { "next turn" } else { "on its next own turn" };
                match f.kind {
                    FxKind::CantAttack => format!("Can't attack {when}"),
                    FxKind::CantUse(a) => {
                        let n = d.attacks.iter().find(|x| x.fx == Some(a)).map_or("that attack", |x| &x.name);
                        format!("Can't use {n} {when}")
                    }
                    FxKind::CantUseNumber(i) => format!("Can't use {} {when}", d.attacks.get(i as usize).map_or("that attack", |x| &x.name)),
                    FxKind::Ram => format!("Puts 6 damage counters on an attacker {when}"),
                    FxKind::Weak20 => format!("Its attacks do 20 less damage {when}"),
                    FxKind::CantRetreat => format!("Can't retreat {when}"),
                    FxKind::Shield => format!("Protected from attacks {when}"),
                    FxKind::NoBasic => format!("No damage from Basic Pokémon {when}"),
                    FxKind::Less30 => format!("Takes 30 less damage {when}"),
                }
            })
            .collect();
        json!({
            "uid": k.uid(), "key": d.key, "hidden": false, "cards": cards(&k.cards),
            "hp": (max - k.dmg).max(0), "maxHp": max, "damage": k.dmg, "types": d.types,
            "energy": k.energy.iter().map(|&i| json!({"iid": i, "key": s.def(db, i).key, "provides": s.def(db, i).types[0], "units": units(s.units(db, k, i))})).collect::<Vec<_>>(),
            "tools": cards(&k.tools), "conditions": cond, "effects": fx,
            "retreatCost": s.retreat_cost(db, p, k), "weakness": s.weakness(db, p, k),
            "abilityUsed": k.ab_used, "abilityOff": d.ab.is_some() && s.ab(db, k).is_none(),
            "isNew": s.phase == Phase::Main && k.since == s.turn,
            "attacks": s.attacks(db, p, k).iter().map(|&(c, n)| {
                let (d, n) = (db.get(c), n as usize);
                json!({"key": d.key, "n": n, "name": d.attacks[n].name, "cost": s.attack_cost(db, p, k, d, n)})
            }).collect::<Vec<_>>(),
        })
    };
    let players: Vec<Value> = (0..2u8)
        .map(|p| {
            let pl = s.pl(p);
            json!({
                "hand": cards(&pl.hand), "deckCount": pl.deck.len(), "deck": cards(&pl.deck),
                "prizes": cards(&pl.prizes), "discard": cards(&pl.discard),
                "active": pl.active.as_ref().map(|k| poke(p, k)),
                "bench": pl.bench.iter().map(|k| poke(p, k)).collect::<Vec<_>>(),
                "benchMax": s.bench_max(db, p),
                "supporterUsed": pl.supporter, "energyUsed": pl.energy, "retreated": pl.retreated,
                "stadiumPlayed": pl.stadium, "stadiumUsed": pl.stadium_used,
                "itemsLocked": pl.no_items == s.turn && s.turn > 0,
            })
        })
        .collect();
    let choice = s.pending.as_ref().map(|x| {
        let c = &x.choice;
        let hidden = viewer.is_some_and(|v| v != c.player);
        let options: Vec<Value> = if hidden { vec![] } else { c.options.iter().map(|o| option(db, s, o)).collect() };
        json!({"player": c.player, "kind": c.kind, "prompt": if hidden { "Opponent is choosing" } else { &c.prompt },
            "source": c.source.filter(|_| !hidden).map(card), "canDone": c.done, "options": options, "hidden": hidden})
    });
    json!({
        "turn": s.turn, "active": s.active, "first": s.first, "phase": s.phase, "toAct": s.to_act(), "result": s.result,
        "stadium": s.stadium.map(|(i, o)| json!({"iid": i, "key": s.def(db, i).key, "owner": o})),
        "resolving": s.resolving.map(card), "choice": choice, "players": players,
    })
}

/// One entry for each Energy: a type, "Any", or types joined with "|".
fn units(u: Units) -> Vec<String> {
    const T: [Ty; 8] = [Ty::Grass, Ty::Fire, Ty::Water, Ty::Lightning, Ty::Psychic, Ty::Fighting, Ty::Darkness, Ty::Metal];
    let name = match u.mask {
        0 => "Colorless".to_string(),
        ANY_TYPE => "Any".to_string(),
        m => T.iter().filter(|t| m & bit(**t) != 0).map(|t| t.name()).collect::<Vec<_>>().join("|"),
    };
    vec![name; u.n as usize]
}

fn option(db: &CardDb, s: &State, o: &Opt) -> Value {
    let key = |i: Iid| &s.def(db, i).key;
    match o {
        Opt::Card { iid } => json!({"t": "card", "iid": iid, "key": key(*iid)}),
        Opt::Pokemon { uid } => json!({"t": "pokemon", "uid": uid, "key": s.poke(*uid).map(|k| key(k.top()))}),
        Opt::Energy { iid, uid } => json!({"t": "energy", "iid": iid, "key": key(*iid), "uid": uid}),
        Opt::Attack { card, n } => {
            json!({"t": "attack", "key": key(*card), "n": n, "name": s.def(db, *card).attacks[*n as usize].name})
        }
        Opt::Text { text } => json!({"t": "text", "text": text}),
    }
}

pub fn label(db: &CardDb, s: &State, a: &Action) -> String {
    let name = |i: Iid| s.def(db, i).name.as_str();
    let poke = |u: Uid| s.poke(u).map_or("?".to_string(), |k| {
        let n = s.pdef(db, k).name.as_str();
        if s.find(u).is_some_and(|f| f.1) { format!("{n} (Active)") } else { n.to_string() }
    });
    match a {
        Action::Play { card } if s.def(db, *card).is_pokemon() => format!("Bench {}", name(*card)),
        Action::Play { card } => format!("Play {}", name(*card)),
        Action::Attach { card, to } => format!("Attach {} to {}", name(*card), poke(*to)),
        Action::Evolve { card, to } => format!("Evolve {} into {}", poke(*to), name(*card)),
        Action::Ability { of } => {
            let ab = s.poke(*of).and_then(|k| s.pdef(db, k).ability.as_ref()).map_or("?", |a| &a.name);
            format!("{}: {ab}", poke(*of))
        }
        Action::HandAbility { card } => format!("{}: {}", name(*card), s.def(db, *card).ability.as_ref().map_or("?", |a| &a.name)),
        Action::Stadium => format!("Use {}", s.stadium.map_or("?", |x| name(x.0))),
        Action::Retreat => "Retreat".into(),
        Action::Attack { n } => {
            let at = s.pl(s.active).active.as_ref().and_then(|k| s.attacks(db, s.active, k).get(*n as usize).copied());
            let at = at.map(|(c, n)| &db.get(c).attacks[n as usize]);
            at.map_or("?".into(), |a| format!("{} {}", a.name, a.shown).trim_end().to_string())
        }
        Action::End => "End turn".into(),
        Action::Done => "Done".into(),
        Action::Setup { .. } => "Setup".into(),
        Action::Choose { i } => match s.pending.as_ref().and_then(|p| p.choice.options.get(*i as usize)) {
            Some(Opt::Card { iid }) => name(*iid).into(),
            Some(Opt::Pokemon { uid }) => poke(*uid),
            Some(Opt::Energy { iid, uid }) => format!("{} on {}", name(*iid), poke(*uid)),
            Some(Opt::Attack { card, n }) => s.def(db, *card).attacks[*n as usize].name.clone(),
            Some(Opt::Text { text }) => text.clone(),
            None => "?".into(),
        },
    }
}

pub fn event(db: &CardDb, e: &Event) -> Value {
    let mut m = serde_json::Map::new();
    m.insert("e".into(), json!(e.e));
    let mut put = |k: &str, v: Value| {
        if !v.is_null() {
            m.insert(k.into(), v);
        }
    };
    put("p", json!(e.p));
    put("iid", json!(e.iid));
    put("key", json!(e.card.map(|c| &db.get(c).key)));
    put("uid", json!(e.uid));
    put("to", json!(e.to));
    put("n", json!(e.n));
    put("text", json!(e.text));
    put("private", json!(e.private));
    Value::Object(m)
}
