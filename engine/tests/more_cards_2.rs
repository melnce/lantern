//! The cards added with the third group of decks.
mod common;
use common::*;
use lantern_engine::state::*;
use serde_json::{json, Value};

const GRASS: &str = "MEE-9";
const FIRE: &str = "MEE-10";
const WATER: &str = "MEE-11";
const PSY: &str = "MEE-13";
const FIGHT: &str = "MEE-14";
const DARK: &str = "MEE-15";
const METAL: &str = "MEE-16";

/// 320 HP, Pokémon ex, Tera, no Weakness or Resistance.
fn dragapult() -> Value {
    mon(&["TWM-128", "TWM-129", "TWM-130"], &[FIRE, PSY])
}
fn bulu() -> Value {
    mon(&["SFA-6"], &[])
}
fn hurt(m: Value, n: i32) -> Value {
    with(m, "damage", json!(n))
}
/// Damage of one attack that asks nothing.
fn hit(a: Value, foe: Value, l: &str) -> i32 {
    let mut t = T::sides(a, foe);
    t.go(l);
    t.damage()
}

#[test]
fn defenders_that_take_less() {
    let gigas = || json!({"active": mon(&["PRE-86"], &[METAL, METAL, METAL, METAL])});
    // Exoskeleton 20 less, Curly Wall 60 less with a second Bouffalant, once.
    assert_eq!(hit(gigas(), json!({"active": with(mon(&["CRI-1", "CRI-2"], &[]), "tools", json!(["TEF-152"]))}), "Jewel Breaker"), 80);
    let bou = || mon(&["SCR-119"], &[]);
    let kang = || mon(&["MEG-104"], &[]);
    assert_eq!(hit(gigas(), json!({"active": kang(), "bench": [bou()]}), "Jewel Breaker"), 100);
    assert_eq!(hit(gigas(), json!({"active": kang(), "bench": [bou(), bou(), bou()]}), "Jewel Breaker"), 40);
    assert_eq!(hit(gigas(), json!({"active": kang(), "bench": [bou(), mon(&["SSP-151"], &[])]}), "Jewel Breaker"), 40);
    // Not for other types, and not against Swift.
    assert_eq!(hit(gigas(), json!({"active": bulu(), "bench": [bou(), bou()]}), "Jewel Breaker"), 100);
    let swift = json!({"active": mon(&["30C-102"], &[METAL, METAL, METAL])});
    assert_eq!(hit(swift, json!({"active": kang(), "bench": [bou(), bou()]}), "Swift"), 150);
}

#[test]
fn okidogi_with_darkness_energy() {
    let t = T::sides(json!({"active": mon(&["TWM-111"], &[FIGHT, FIGHT]), "bench": [mon(&["TWM-111"], &["ASC-216"])]}), json!({"active": bulu()}));
    assert_eq!((t.s.max_hp(db(), t.act(0)), t.s.max_hp(db(), t.bench(0, 0))), (130, 230));
    assert_eq!(hit(json!({"active": mon(&["TWM-111"], &[FIGHT, "ASC-216"])}), json!({"active": dragapult()}), "Good Punch"), 170);
    // Prism Energy on an Evolution gives Colorless only.
    let t = T::sides(json!({"active": mon(&["POR-42", "POR-43"], &["ASC-216", METAL, METAL])}), json!({"active": bulu()}));
    assert!(!t.can("Hammer In"));
}

#[test]
fn watchful_eye_stops_moving_counters() {
    let me = json!({"active": hurt(bulu(), 50), "bench": [mon(&["TWM-95"], &[DARK])]});
    assert!(T::sides(me.clone(), json!({"active": bulu()})).can("Munkidori: Adrena"));
    assert!(!T::sides(me, json!({"active": bulu(), "bench": [mon(&["CRI-70"], &[])]})).can("Munkidori: Adrena"));
}

#[test]
fn power_saver_and_erasure_ball() {
    let mew = || mon(&["DRI-81"], &["DRI-182", METAL]);
    let m = |e: &[&str]| mon(&["DRI-87"], e);
    assert!(!T::sides(json!({"active": mew(), "bench": [m(&[]), m(&[]), bulu()]}), json!({"active": bulu()})).can("Erasure Ball"));
    let mut t = T::sides(json!({"active": mew(), "bench": [m(&[GRASS]), m(&[PSY]), m(&[DARK])]}), json!({"active": dragapult()}));
    t.go("Erasure Ball").go("Grass Energy").go("Psychic Energy");
    assert_eq!((t.damage(), t.bench(0, 2).energy.len()), (280, 1));
}

#[test]
fn team_rockets_helpers() {
    // Gemstone Mimicry copies a Tera Pokémon only, without paying.
    let mimi = || json!({"active": mon(&["DRI-87"], &[PSY, METAL])});
    let mut t = T::sides(mimi(), json!({"active": dragapult(), "bench": [bulu()]}));
    t.go("Gemstone Mimicry").go("Phantom Dive");
    assert_eq!((t.damage(), t.bench(1, 0).dmg), (200, 60));
    assert_eq!(hit(mimi(), json!({"active": bulu()}), "Gemstone Mimicry"), 0);
    // Rocket Mirror. Counters moved onto a Pokémon that is proof against effects are lost.
    for (foe, want) in [(mon(&["SFA-6"], &[]), 90), (mon(&["SFA-6"], &["TEF-161"]), 0)] {
        let mut t = T::sides(
            json!({"active": mon(&["DRI-82"], &[PSY, METAL]), "bench": [hurt(mon(&["DRI-51"], &[]), 90)]}),
            json!({"active": foe}),
        );
        t.go("Rocket Mirror");
        assert_eq!((t.bench(0, 0).dmg, t.act(1).dmg), (0, want));
    }
    let mut t = T::sides(
        json!({"active": mon(&["DRI-19", "DRI-20"], &[GRASS]), "bench": [mon(&["DRI-51"], &[]), bulu()], "discard": [GRASS]}),
        json!({"active": dragapult()}),
    );
    t.go("Team Rocket's Spidops (Active): Charging").go("Rocket Rush");
    assert_eq!(t.damage(), 60);
}

#[test]
fn extra_prizes_and_exact_knock_outs() {
    let un = json!({"active": mon(&["30C-72"], &[PSY, PSY])});
    let mut t = T::sides(un.clone(), json!({"active": hurt(bulu(), 100), "bench": [bulu()]}));
    t.go("Mysterious Signal");
    assert_eq!(t.prizes(0), 4);
    let mut t = T::sides(un, json!({"active": bulu(), "bench": [bulu()]}));
    t.go("Mysterious Signal");
    assert_eq!(t.prizes(0), 6);
    for (d, left) in [(50, 6), (60, 4), (70, 6)] {
        let mut t = T::sides(json!({"active": mon(&["MEG-86"], &[DARK, DARK])}), json!({"active": hurt(dragapult(), d), "bench": [bulu()]}));
        t.go("Terminal Period");
        assert_eq!(t.prizes(0), left, "{d}");
    }
}

#[test]
fn orichalcum_fang_after_a_knock_out_by_damage() {
    let kor = || mon(&["ASC-121"], &[FIGHT, METAL]);
    let mut t = T::sides(
        json!({"active": mon(&["SFA-6"], &[GRASS, GRASS, GRASS, GRASS])}),
        json!({"active": mon(&["TWM-128"], &[]), "bench": [kor()]}),
    );
    t.go("Wood Hammer").go("Orichalcum Fang");
    assert!(t.s.result.is_some() && t.act_dmg_event() == 170);
    assert_eq!(hit(json!({"active": kor()}), json!({"active": dragapult()}), "Orichalcum Fang"), 50);
}

#[test]
fn attacks_that_pay_with_energy() {
    // Explosion Y with one Ignition Energy.
    let y = mon(&["PFL-11", "PFL-12", "ASC-22"], &[FIRE, FIRE, "WHT-86"]);
    let mut t = T::sides(json!({"active": y}), json!({"active": bulu(), "bench": [mon(&["PBL-46"], &[]), mon(&["MEG-104"], &[])]}));
    t.go("Explosion Y").go("Ignition Energy").go("Mega Kangaskhan ex");
    assert_eq!((t.act(0).energy.len(), t.bench(1, 1).dmg), (2, 280));
    // Inferno X takes Fire Energy from the whole side.
    let x = mon(&["PFL-11", "PFL-12", "PFL-13"], &[FIRE, FIRE]);
    let mut t = T::sides(json!({"active": x, "bench": [mon(&["PFL-14"], &[FIRE])]}), json!({"active": dragapult()}));
    t.go("Inferno X").go("Fire Energy on Moltres").go("Fire Energy").go("Done");
    assert_eq!(t.damage(), 180);
    // Ninja Spinner.
    let gre = mon(&["CRI-20", "CRI-21", "CRI-22"], &[WATER, WATER]);
    let mut t = T::sides(json!({"active": gre}), json!({"active": dragapult()}));
    t.go("Ninja Spinner").go("Water Energy");
    assert_eq!((t.damage(), t.hand(0).len()), (200, 1));
}

#[test]
fn mortal_shuriken() {
    let g = || mon(&["CRI-20", "CRI-21", "CRI-22"], &[]);
    let mut t = T::sides(json!({"active": g(), "hand": [WATER, WATER]}), json!({"active": bulu(), "bench": [dragapult()]}));
    t.go("Mega Greninja ex (Active): Mortal").go("Dragapult");
    assert_eq!((t.bench(1, 0).dmg, t.hand(0).len()), (60, 1));
    assert!(!t.can("Mega Greninja"));
    assert!(!T::sides(json!({"active": bulu(), "bench": [g()], "hand": [WATER]}), json!({"active": bulu()})).can("Mega Greninja"));
}

#[test]
fn spread_attacks() {
    // Oil Salvo is damage, so a Benched Tera Pokémon takes none. Weakness does not count.
    let arb = mon(&["DRI-21", "DRI-22", "DRI-23"], &[GRASS]);
    let mut t = T::sides(json!({"active": arb}), json!({"active": mon(&["DRI-102"], &[]), "bench": [dragapult(), bulu()]}));
    t.go("Oil Salvo").go("Cynthia's Gible").go("Cynthia's Gible").go("Dragapult").go("Tapu Bulu").go("Tapu Bulu").go("Tapu Bulu");
    assert_eq!((t.act(1).dmg, t.bench(1, 0).dmg, t.bench(1, 1).dmg), (40, 0, 60));
    // Twin Shotels goes through Flower Curtain, but not through the Tera rule.
    let crown = mon(&["TEF-81"], &[PSY, METAL, METAL]);
    let mut t = T::sides(json!({"active": crown}), json!({"active": mon(&["DRI-10"], &[]), "bench": [dragapult(), bulu()]}));
    t.go("Twin Shotels").go("Tapu Bulu").go("Dragapult");
    assert_eq!((t.bench(1, 0).dmg, t.bench(1, 1).dmg), (0, 50));
    // Cobalt Command: no bonus for Iron Crown ex, or for Pokémon that are not Future.
    let mut t = T::sides(
        json!({"active": mon(&["TWM-77"], &["MEE-12", METAL, METAL]), "bench": [mon(&["TEF-81"], &[]), bulu()]}),
        json!({"active": dragapult()}),
    );
    t.go("Volt Cyclone");
    // Initialization does not touch Future Pokémon.
    assert_eq!(t.damage(), 160);
}

#[test]
fn being_hit_has_a_price() {
    let foe = json!({"active": with(mon(&["SSP-151"], &[METAL, METAL]), "tools", json!(["TWM-158"]))});
    let mut t = T::sides(foe, json!({"active": mon(&["PRE-86"], &[METAL, METAL, METAL, METAL])}));
    t.go("Ready to Ram").go("Jewel Breaker");
    assert_eq!((t.act(1).dmg, t.hand(0).len()), (100, 3)); // 40 + 60. Two cards and the draw for the turn.
}

#[test]
fn energy_from_the_hand() {
    let me = json!({"active": mon(&["PFL-11", "PFL-12", "PFL-13"], &[]), "bench": [mon(&["PFL-18"], &[])], "hand": [FIRE, FIRE, GRASS, "PRE-54", FIGHT, FIGHT, FIGHT]});
    let mut t = T::sides(me, json!({"active": bulu()}));
    t.go("Oricorio ex: Excited").go("Oricorio ex: Excited");
    assert_eq!(t.bench(0, 0).energy.len(), 2);
    assert!(!t.can("Oricorio ex: Excited"));
    t.go("Bench Bloodmoon").go("Fighting").go("Fighting");
    assert_eq!((t.bench(0, 1).energy.len(), t.hand(0).len()), (2, 2));
    // No Energy, no Retreat Cost for Charmander.
    let c = |e: &[&str]| json!({"active": mon(&["PFL-11"], e), "bench": [bulu()]});
    assert!(T::sides(c(&[]), json!({"active": bulu()})).can("Retreat"));
    assert!(!T::sides(c(&[FIRE]), json!({"active": bulu()})).can("Retreat"));
}

#[test]
fn fan_call_only_on_the_first_turn() {
    let v = json!({"active": bulu(), "bench": [mon(&["SCR-118"], &[]), mon(&["SCR-118"], &[])], "deck": ["JTG-120", "TEF-129", "MEG-104", METAL], "prizes": vec![METAL; 6]});
    let at = |turn: u16| T::new(json!({"turn": turn, "active": (turn + 1) % 2, "first": 0, "players": [v, v]}));
    let mut t = at(1);
    t.go("Fan Rotom: Fan Call");
    assert!(!t.can("Mega Kangaskhan") && !t.can("Dudunsparce"));
    t.go("Dunsparce");
    assert!(!t.can("Fan Rotom"));
    assert!(at(2).can("Fan Rotom") && !at(3).can("Fan Rotom"));
}

#[test]
fn new_trainers() {
    // Prime Catcher moves both sides.
    let mut t = T::sides(json!({"active": bulu(), "bench": [mon(&["PRE-86"], &[])], "hand": ["TEF-157"]}), json!({"active": bulu(), "bench": [dragapult()]}));
    t.go("Play Prime Catcher");
    assert_eq!((t.name(t.act(0).top()), t.name(t.act(1).top())), ("Regigigas", "Dragapult ex"));
    // Lucian puts hands under the deck and flips for each player.
    let mut t = T::sides(json!({"active": bulu(), "hand": ["TWM-157", GRASS, GRASS]}), json!({"active": bulu(), "hand": [FIRE]}));
    t.flips("Play Lucian", &["heads", "tails"]);
    assert_eq!((t.hand(0).len(), t.hand(1).len()), (6, 3));
    assert_eq!(t.name(*t.s.players[0].deck.last().unwrap()), "Grass Energy");
    // Surfing Beach works for Water Pokémon only.
    let w = || mon(&["POR-20"], &[]);
    assert!(T::sides(json!({"active": w(), "bench": [w()]}), json!({"active": bulu()})).stadium("MEG-129", 1).can("Use Surfing"));
    assert!(!T::sides(json!({"active": w(), "bench": [bulu()]}), json!({"active": bulu()})).stadium("MEG-129", 1).can("Use Surfing"));
    // Morty's Conviction: one card for each Benched Pokémon of the opponent.
    let mut t = T::sides(json!({"active": bulu(), "hand": ["TEF-155", GRASS]}), json!({"active": bulu(), "bench": [w(), w(), w()]}));
    t.go("Play Morty");
    assert_eq!(t.hand(0).len(), 3);
    // Assault Landing needs a Stadium.
    let fan = || json!({"active": mon(&["SCR-118"], &[METAL])});
    assert_eq!(hit(fan(), json!({"active": dragapult()}), "Assault Landing"), 0);
}
