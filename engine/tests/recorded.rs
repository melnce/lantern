//! A game from the Las Vegas Regional (December 2026), read from the broadcast. Each turn
//! starts from the recorded board, plays the recorded moves, and has to end on the
//! recorded board. Hands and deck order were not visible, so they hold what was played.
mod common;
use common::*;
use lantern_engine::{apply, legal_actions, state::*};
use serde_json::{json, Value};

fn key(n: &str) -> &'static str {
    match n {
        "Dreepy" => "TWM-128",
        "Drakloak" => "TWM-129",
        "Dragapult ex" => "TWM-130",
        "Budew" => "ASC-16",
        "N's Zekrom" => "ASC-155",
        "N's Zorua" => "JTG-97",
        "N's Zoroark ex" => "JTG-98",
        "Yveltal" => "MEG-88",
        "Fezandipiti ex" => "ASC-142",
        "Pecharunt ex" => "SFA-39",
        "Munkidori" => "TWM-95",
        "Psychic" => "MEE-13",
        "Fire" => "MEE-10",
        "Darkness" => "MEE-15",
        "Binding Mochi" => "PRE-95",
        "N's Castle" => "JTG-152",
        "Risky Ruins" => "MEG-127",
        "Team Rocket's Watchtower" => "DRI-180",
        "Lillie's" => "MEG-119",
        "Boss" => "MEG-114",
        "Judge" => "POR-76",
        "Poffin" => "TEF-144",
        "Poké Pad" => "POR-81",
        "Ultra Ball" => "MEG-131",
        "N's PP Up" => "JTG-153",
        "Janine" => "PRE-112",
        "Codebreaking" => "TEF-145",
        x => panic!("no key for {x}"),
    }
}

fn list(v: &Value) -> Vec<&str> {
    v.as_array().into_iter().flatten().map(|x| x.as_str().unwrap()).collect()
}

fn poke(v: &Value) -> Value {
    let cards: Vec<&str> = match v["name"].as_str().unwrap() {
        "Drakloak" => vec!["Dreepy", "Drakloak"],
        "Dragapult ex" => vec!["Dreepy", "Drakloak", "Dragapult ex"],
        "N's Zoroark ex" => vec!["N's Zorua", "N's Zoroark ex"],
        n => vec![n],
    };
    let keys = |l: Vec<&str>| l.into_iter().map(key).collect::<Vec<_>>();
    json!({"cards": keys(cards), "energy": keys(list(&v["energy"])), "tools": keys(list(&v["tools"])),
        "damage": v["maxHp"].as_i64().unwrap() - v["hp"].as_i64().unwrap(), "conditions": list(&v["conditions"])})
}

/// Name, HP left, Energy types, Tools.
type Row = (String, i32, Vec<String>, usize);

fn rows(t: &T, p: usize) -> (Row, Vec<Row>) {
    let r = |k: &Poke| {
        let mut e: Vec<String> = k.energy.iter().map(|&i| t.s.def(db(), i).types[0].name()).collect();
        e.sort();
        (t.name(k.top()).to_string(), t.s.max_hp(db(), k) - k.dmg, e, k.tools.len())
    };
    let mut b: Vec<Row> = t.s.players[p].bench.iter().map(r).collect();
    b.sort();
    (r(t.act(p)), b)
}

fn want(v: &Value) -> (Row, Vec<Row>) {
    let r = |v: &Value| {
        let mut e: Vec<String> = list(&v["energy"]).into_iter().map(String::from).collect();
        e.sort();
        (v["name"].as_str().unwrap().to_string(), v["hp"].as_i64().unwrap() as i32, e, list(&v["tools"]).len())
    };
    let mut b: Vec<Row> = v["bench"].as_array().unwrap().iter().map(r).collect();
    b.sort();
    (r(&v["active"]), b)
}

/// "label#70": the Pokémon of that label with 70 HP left. "label#70+": the one with a Tool.
fn step(t: &mut T, s: &str) {
    let Some((l, hp)) = s.split_once('#') else {
        t.go(s);
        return;
    };
    let tool = hp.ends_with('+');
    let hp: i32 = hp.trim_end_matches('+').parse().unwrap();
    let labels = t.labels();
    let acts = legal_actions(db(), &t.s);
    let i = (0..acts.len())
        .find(|&i| {
            let uid = match acts[i] {
                Action::Ability { of } => of,
                Action::Attach { to, .. } | Action::Evolve { to, .. } => to,
                Action::Choose { i } => match t.s.pending.as_ref().unwrap().choice.options[i as usize] {
                    Opt::Pokemon { uid } => uid,
                    _ => return false,
                },
                _ => return false,
            };
            let k = t.s.poke(uid).unwrap();
            labels[i].starts_with(l) && t.s.max_hp(db(), k) - k.dmg == hp && (!tool || !k.tools.is_empty())
        })
        .unwrap_or_else(|| panic!("no '{s}' in {labels:?}"));
    t.ev.extend(apply(db(), &mut t.s, acts[i]).unwrap());
}

fn turn(n: u16, hand: &[&str], deck: &[&str], discard: &[&str], lost: bool, steps: &[&str]) -> T {
    let all: Value = serde_json::from_str(include_str!("data/recorded-dragapult-zoroark.json")).unwrap();
    let rec = &all["turns"][n as usize - 1];
    let me = (n as usize + 1) % 2;
    let side = |p: usize| {
        let v = &rec["before"][["dragapult", "zoroark"][p]];
        let mut d: Vec<&str> = if p == me { deck.iter().map(|x| key(x)).collect() } else { vec![] };
        d.extend(["MEE-16"; 20]);
        let (h, c): (Vec<_>, Vec<_>) = if p == me { (hand.iter().map(|x| key(x)).collect(), discard.iter().map(|x| key(x)).collect()) } else { (vec!["MEE-16"], vec![]) };
        json!({"active": poke(&v["active"]), "bench": v["bench"].as_array().unwrap().iter().map(poke).collect::<Vec<_>>(),
            "prizes": vec!["MEE-16"; v["prizesLeft"].as_u64().unwrap() as usize], "hand": h, "deck": d, "discard": c,
            "lostPokemonLastTurn": lost && p == me})
    };
    let mut pos = json!({"turn": n, "active": me, "first": 0, "players": [side(0), side(1)]});
    if let Some(s) = rec["before"]["stadium"].as_str() {
        pos["stadium"] = json!({"card": key(s), "owner": if s == "Risky Ruins" { 0 } else { 1 }});
    }
    let mut t = T::new(pos);
    for s in steps {
        step(&mut t, s);
    }
    assert_eq!(t.s.turn, n + 1, "turn {n} is over; now {:?}", t.labels());
    for (p, name) in ["dragapult", "zoroark"].iter().enumerate() {
        let w = &rec["after"][name];
        assert_eq!(rows(&t, p), want(w), "turn {n}, {name}");
        assert_eq!(t.prizes(p) as u64, w["prizesLeft"].as_u64().unwrap(), "turn {n}, {name}: prizes");
    }
    assert_eq!(t.s.stadium.map(|x| t.name(x.0)), rec["after"]["stadium"].as_str(), "turn {n}: Stadium");
    t
}

#[test]
fn turn_1() {
    turn(1, &["Psychic"], &[], &[], false, &["Attach Psychic", "End"]);
}

#[test]
fn turn_2() {
    let t = turn(2, &["Lillie's"], &[], &[], false, &["Play Lillie", "End"]);
    assert_eq!(t.hand(1).len(), 8);
}

#[test]
fn turn_3() {
    let t = turn(3, &["Drakloak", "Darkness"], &["Poké Pad", "Judge", "Budew"], &[], false, &[
        "Evolve Dreepy", "Drakloak (Active): Recon", "Poké Pad", "Play Poké Pad", "Budew", "Bench Budew",
        "Attach Darkness Energy to Drakloak", "Retreat", "Darkness", "Itchy Pollen",
    ]);
    assert!(!t.can("Play Poké"));
}

#[test]
fn turn_4() {
    let t = turn(4, &["N's Castle", "N's Zorua", "Yveltal", "Lillie's", "Ultra Ball"], &["Darkness"; 40], &[], false, &[
        "Play N's Castle", "Bench N's Zorua", "Bench Yveltal", "Play Lillie", "Attach Darkness Energy to Yveltal", "Retreat", "Yveltal", "Clutch",
    ]);
    assert!(!t.can("Retreat"), "Clutch holds Budew");
}

#[test]
fn turn_5() {
    turn(5, &["Fire", "Risky Ruins", "Judge", "Poffin"], &["Psychic", "Fire", "Dreepy", "Dreepy"], &[], false, &[
        "Drakloak: Recon", "Fire", "Play Buddy", "Dreepy", "Dreepy", "Attach Fire Energy to Drakloak", "Play Risky", "Play Judge", "Itchy Pollen",
    ]);
}

#[test]
fn turn_6_risky_ruins_spares_darkness() {
    turn(6, &["N's Zoroark ex", "N's Zorua", "Budew", "Ultra Ball"], &["Fire", "Fire"], &[], false, &[
        "Evolve N's Zorua", "N's Zoroark ex: Trade", "Ultra Ball", "Bench N's Zorua", "Bench Budew", "Retreat", "Budew", "Itchy Pollen", "Drakloak",
    ]);
}

#[test]
fn turn_7_phantom_dive_on_budew() {
    let z = "N's Zekrom";
    turn(7, &["Drakloak", "Dragapult ex"], &["Boss", "Judge"], &[], true, &[
        "Drakloak (Active): Recon", "Judge", "Evolve Dreepy", "Drakloak: Recon", "Evolve Drakloak (Active)", "Phantom Dive", z, z, z, z, z, z, "Yveltal",
    ]);
}

#[test]
fn turn_8_flip_the_script() {
    let t = turn(8, &["Ultra Ball", "Poffin", "Poffin", "Poffin", "N's Zoroark ex", "Binding Mochi", "Darkness", "Team Rocket's Watchtower", "Lillie's"], &["Fire", "Fire", "Fezandipiti ex"], &[], true, &[
        "N's Zoroark ex: Trade", "Buddy", "Play Ultra Ball", "Buddy", "Buddy", "Fezandipiti", "Bench Fezandipiti", "Fezandipiti ex: Flip",
        "Evolve N's Zorua", "N's Zoroark ex: Trade", "Fire", "Attach Darkness Energy to N's Zoroark", "Attach Binding Mochi to N's Zoroark",
        "Play Team Rocket's Watchtower", "Play Lillie", "End",
    ]);
    assert_eq!(t.ev.iter().filter(|e| e.e == "draw" && e.p == Some(1)).count(), 1 + 2 + 3 + 2 + 6 - 1);
}

#[test]
fn turn_9_boss_and_six_counters() {
    let z = "N's Zekrom";
    turn(9, &["Boss", "Drakloak", "Poké Pad", "Psychic"], &["Fire", "Fire", "Fire", "Fire", "Dreepy"], &[], false, &[
        "Drakloak: Recon", "Play Boss", "Fezandipiti", "Evolve Dreepy", "Drakloak: Recon", "Play Poké Pad", "Dreepy", "Bench Dreepy",
        "Attach Psychic Energy to Drakloak", "Phantom Dive", z, z, z, z, z, "N's Zoroark ex#280+",
    ]);
}

#[test]
fn turn_10_janine_poisons_the_active() {
    turn(10, &["Janine", "N's PP Up", "Fire", "Fire"], &["Fire", "Fire", "Fire", "Fire", "Darkness", "Darkness"], &[], false, &[
        "N's Zoroark ex: Trade", "Fire", "N's Zoroark ex: Trade", "Fire", "Play Janine", "Fezandipiti", "N's Zoroark ex#280", "Darkness", "Darkness",
        "Retreat", "N's Zekrom", "Play N's PP Up", "Darkness", "N's Zoroark ex#270", "End",
    ]);
}

#[test]
fn turn_11_three_prizes_from_the_bench() {
    let (z, f) = ("N's Zoroark ex", "Fezandipiti");
    turn(11, &["Fire", "Boss"], &["Judge", "Judge", "Judge", "Judge"], &[], false, &[
        "Drakloak: Recon", "Drakloak: Recon", "Attach Fire Energy to Drakloak", "Play Boss", "N's Zoroark ex#270", "Phantom Dive", f, "N's Zekrom", z, z, z, z,
    ]);
}

#[test]
fn turn_12_poison_mochi_and_night_joker() {
    let t = turn(
        12,
        &["Codebreaking", "Pecharunt ex", "N's PP Up", "Binding Mochi", "N's Zekrom", "Munkidori", "Darkness", "Fire", "Fire"],
        &["Fire", "Fire", "Fire"],
        &[],
        true,
        &[
            "Play Ciphermaniac", "Fire", "Fire", "N's Zoroark ex (Active): Trade", "Fire", "N's Zoroark ex: Trade", "Fire", "Bench Pecharunt", "Retreat", "Yveltal",
            "Play N's PP Up", "Darkness", "N's Zoroark ex#240", "Attach Binding Mochi to N's Zoroark ex#240", "Bench N's Zekrom",
            "Pecharunt ex: Subjugating", "N's Zoroark ex#240", "Bench Munkidori", "Attach Darkness Energy to Munkidori",
            "Munkidori: Adrena", "N's Zoroark ex#70", "3", "Dragapult", "Night Joker", "Rampaging Thunder", "Drakloak#90",
        ],
    );
    assert!(t.act(1).poison);
}
