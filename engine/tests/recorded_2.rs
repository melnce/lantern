//! Single plays from twenty-five games of the Las Vegas Regional and the Latin America International
//! and five other events (2026), read from the broadcast: the boards and numbers are the recorded ones.
mod common;
use common::*;
use serde_json::{json, Value};

const GRASS: &str = "MEE-9";
const FIRE: &str = "MEE-10";
const LIGHTNING: &str = "MEE-12";
const PSY: &str = "MEE-13";
const DARK: &str = "MEE-15";
const METAL: &str = "MEE-16";
const ADVENTURE: &str = "DRI-165";

fn dragapult() -> Value {
    mon(&["TWM-128", "TWM-129", "TWM-130"], &[FIRE, PSY])
}
fn hurt(m: Value, n: i32) -> Value {
    with(m, "damage", json!(n))
}
fn tool(m: Value, t: &str) -> Value {
    with(m, "tools", json!([t]))
}
fn run(a: Value, foe: Value, l: &str) -> T {
    let mut t = T::sides(a, foe);
    t.go(l);
    t
}

#[test]
fn boss_on_iron_thorns_brings_skyliner_back() {
    let me = json!({"active": mon(&["MEG-104"], &[]), "bench": [mon(&["SSP-76"], &[]), mon(&["TWM-25"], &[])], "hand": ["MEG-114"]});
    let mut t = T::sides(me, json!({"active": mon(&["TWM-77"], &[LIGHTNING]), "bench": [mon(&["ASC-142"], &[])]}));
    assert!(!t.can("Retreat"));
    t.go("Play Boss");
    while t.s.pending.is_some() {
        t.go("Fezandipiti ex");
    }
    assert!(t.can("Retreat"));
}

#[test]
fn storm_emerald_counts_the_whole_board() {
    let me = json!({"active": mon(&["DLR-84"], &[FIRE, LIGHTNING, LIGHTNING, GRASS]), "bench": [mon(&["TWM-77"], &[FIRE, LIGHTNING, LIGHTNING]), mon(&["SSP-76"], &[FIRE, FIRE, LIGHTNING])]});
    assert_eq!(run(me, json!({"active": mon(&["MEG-104"], &[])}), "Storm Emerald").damage(), 450);
}

#[test]
fn fairy_zone_doubles_psychic_attacks_on_dragons() {
    // 20 + 20 x 7 Benched Pokémon, twice.
    let b = |n: usize| vec![mon(&["SCR-57"], &[]); n];
    let t = run(json!({"active": mon(&["JTG-56"], &[PSY, PSY]), "bench": b(4)}), json!({"active": dragapult(), "bench": b(3)}), "Full Moon Rondo");
    assert_eq!((t.damage(), t.s.players[1].active.is_none()), (320, true));
    // Vengeful Anchor: 30 with three of them in the discard pile, 170 with four.
    let hiders = |n: usize| vec!["PBL-33"; n];
    let anchor = |n: usize, foe: Value| run(json!({"active": mon(&["PBL-39"], &[PSY]), "bench": [mon(&["JTG-56"], &[])], "discard": hiders(n)}), json!({"active": foe, "bench": b(1)}), "Vengeful Anchor").damage();
    assert_eq!(anchor(3, mon(&["ASC-142"], &[])), 30);
    assert_eq!(anchor(9, mon(&["ASC-142"], &[])), 170);
    assert_eq!(anchor(9, dragapult()), 340);
}

#[test]
fn seek_inspiration_copies_destined_fight() {
    let side = |k: Value| json!({"active": k, "bench": [mon(&["SCR-57"], &[])], "deck": ["SSP-100", METAL, METAL, METAL]});
    let mut t = run(side(mon(&["SCR-57", "SCR-58"], &[PSY, PSY])), side(dragapult()), "Seek Inspiration");
    if t.can("Annihilape") || t.can("Destined Fight") {
        let l = t.labels().into_iter().find(|l| l.contains("Destined Fight")).unwrap();
        t.go(&l);
    }
    while t.s.pending.is_some() || t.s.players.iter().any(|p| p.active.is_none()) {
        let l = t.labels()[0].clone();
        t.go(&l);
    }
    let left = |p: usize| t.s.players[p].prizes.len();
    assert_eq!((left(0), left(1)), (4, 5));
}

#[test]
fn teleportation_burst_switches_after_the_knock_out() {
    let mut t = run(json!({"active": mon(&["30C-66"], &[PSY]), "bench": [mon(&["SCR-57"], &[])]}), json!({"active": mon(&["ASC-16"], &[]), "bench": [dragapult()]}), "Teleportation Burst");
    t.go("Yes");
    assert_eq!(t.name(t.act(0).top()), "Slowpoke");
}

#[test]
fn weakness_on_the_active_pokemon() {
    let zoroark = || json!({"active": mon(&["JTG-97", "JTG-98"], &[DARK, DARK])});
    assert_eq!(run(json!({"active": mon(&["TEF-25"], &[GRASS, GRASS, PSY])}), zoroark(), "Prism Edge").damage(), 360);
    // Cruel Arrow names a target, and Weakness still counts for the Active one only.
    let arrow = |at: usize| {
        let foe = json!({"active": hurt(mon(&["PBL-39"], &[PSY]), 10), "bench": [mon(&["SCR-57"], &[])]});
        let mut t = run(json!({"active": mon(&["ASC-142"], &[FIRE, DARK, FIRE])}), foe, "Cruel Arrow");
        let l = t.labels()[at].clone();
        t.go(&l);
        t.damage()
    };
    assert_eq!((arrow(0), arrow(1)), (200, 100));
}

#[test]
fn buddy_blast_with_every_bonus() {
    let typhlosion = || mon(&["DRI-32", "DRI-33", "DRI-34"], &[FIRE]);
    let blast = |k: Value, bench: Vec<Value>, n: usize| run(json!({"active": k, "bench": bench, "discard": vec![ADVENTURE; n]}), json!({"active": dragapult(), "bench": [dragapult()]}), "Buddy Blast");
    assert_eq!(blast(typhlosion(), vec![], 4).damage(), 280);
    let t = blast(tool(typhlosion(), "WHT-80"), vec![mon(&["SSP-21"], &[]); 2], 4);
    assert_eq!((t.damage(), t.s.players[1].bench.len()), (330, 0));
}

#[test]
fn wild_growth_counts_for_energy_attacks() {
    let meganium = || mon(&["MEG-8", "MEG-9", "MEG-10"], &[]);
    let ogerpon = |e: &[&str]| mon(&["TWM-25"], e);
    // Three Grass cards are six Energy.
    let t = run(json!({"active": ogerpon(&[GRASS, GRASS, GRASS]), "bench": [meganium()]}), json!({"active": mon(&["MEG-104"], &[])}), "Myriad Leaf Shower");
    assert_eq!(t.damage(), 210);
    // The opponent's own Meganium doubles theirs, which helps the attacker: 30 + 30 x (3 + 8).
    let t = run(json!({"active": ogerpon(&[GRASS, GRASS, GRASS])}), json!({"active": ogerpon(&[GRASS, GRASS, GRASS, GRASS]), "bench": [meganium()]}), "Myriad Leaf Shower");
    assert_eq!(t.damage(), 360);
    // One on Hydrapple ex and two on the Bench.
    let t = run(json!({"active": mon(&["TWM-17", "TWM-18", "SCR-14"], &[GRASS]), "bench": [meganium(), ogerpon(&[GRASS, GRASS])]}), json!({"active": ogerpon(&[GRASS])}), "Syrup Storm");
    assert_eq!(t.damage(), 210);
}

#[test]
fn excited_dive_and_talon_hunt_on_ignition_energy() {
    let me = json!({"active": mon(&["MEG-104"], &[]), "bench": [mon(&["SSP-76"], &[])], "hand": ["DLR-88", "DLR-88"]});
    let t = T::sides(me, json!({"active": mon(&["ASC-16"], &[]), "bench": [dragapult()]}));
    assert!(t.can("Talonflame ex"), "{:?}", t.labels());
    // Adrena-Brain takes 30 from Dragapult ex and sets up two Knock Outs for Phantom Dive.
    let me = json!({"active": hurt(dragapult(), 150), "bench": [mon(&["TWM-95"], &[DARK])]});
    let foe = json!({"active": hurt(mon(&["DLR-88"], &[]), 200), "bench": [mon(&["PRE-35", "PRE-36"], &[]), mon(&["MEG-104"], &[])]});
    let mut t = T::sides(me, foe);
    t.go("Munkidori");
    while t.s.pending.is_some() {
        let l = t.labels();
        let pick = ["Dragapult ex", "Dusclops", "3"].iter().find_map(|w| l.iter().rfind(|x| x.starts_with(w))).unwrap_or(&l[0]).clone();
        t.go(&pick);
    }
    assert_eq!((t.act(0).dmg, t.bench(1, 0).dmg), (120, 30));
    t.go("Phantom Dive");
    while t.s.pending.is_some() && t.can("Dusclops") {
        t.go("Dusclops");
    }
    assert_eq!((t.s.players[1].bench.len(), t.s.players[0].prizes.len()), (0, 3));
}

#[test]
fn the_crustle_mirror() {
    // Crustle stops damage from Pokémon ex, not from another Crustle; a Grass Energy is needed.
    let crustle = |e: &[&str]| mon(&["DRI-11", "DRI-12"], e);
    let t = run(json!({"active": crustle(&[GRASS, METAL, METAL])}), json!({"active": crustle(&[])}), "Superb Scissors");
    assert_eq!(t.damage(), 120);
    assert!(!T::sides(json!({"active": crustle(&[METAL, METAL, METAL])}), json!({"active": crustle(&[])})).can("Superb Scissors"));
    assert_eq!(run(json!({"active": mon(&["MEG-104"], &[PSY, PSY, PSY]), "bench": []}), json!({"active": crustle(&[])}), "Rapid-Fire Combo").damage(), 0);
}

#[test]
fn memory_helix_copies_gale_thrust_after_moving_up() {
    let side = || json!({"active": mon(&["SCR-57"], &[]), "bench": [mon(&["30C-66"], &[PSY]), mon(&["PFL-83", "PFL-84"], &[]), mon(&["SSP-76"], &[])]});
    let mut t = T::sides(side(), json!({"active": dragapult()}));
    t.go("Retreat").go("Mew ex").go("Gale Thrust");
    assert_eq!(t.damage(), 230);
}

#[test]
fn grand_tree_evolves_twice_at_once() {
    let me = json!({"active": mon(&["TWM-128"], &[]), "deck": ["TWM-129", "TWM-130", METAL, METAL, METAL]});
    let mut t = T::sides(me, json!({"active": mon(&["ASC-16"], &[])})).stadium("SCR-136", 1);
    t.go("Use Grand Tree").go("Drakloak");
    while t.s.pending.is_some() {
        t.go("Dragapult ex");
    }
    assert_eq!(t.name(t.act(0).top()), "Dragapult ex");
}

#[test]
fn a_poisoned_carvanha_with_binding_mochi() {
    let k = with(tool(mon(&["PFL-60"], &[DARK]), "PRE-95"), "conditions", json!(["Poisoned"]));
    assert_eq!(run(json!({"active": k}), json!({"active": mon(&["MEG-104"], &[])}), "Reckless Charge").damage(), 70);
    // Evolving ends Poison and keeps the damage.
    let k = with(hurt(mon(&["PFL-60"], &[DARK]), 20), "conditions", json!(["Poisoned"]));
    let mut t = T::sides(json!({"active": k, "hand": ["PFL-61"]}), json!({"active": dragapult()}));
    t.go("Evolve");
    assert_eq!((t.act(0).dmg, t.act(0).poison), (20, false));
}

#[test]
fn honchkrow_gets_through_the_rock_inn() {
    let me = json!({"active": mon(&["DRI-127", "ASC-127"], &[DARK, DARK]), "hand": ["DRI-170", "DRI-171", "DRI-174"]});
    let crustle = mon(&["DRI-11", "DRI-12"], &["TEF-161"]);
    let mut t = run(me, json!({"active": crustle}), "Rocket Feathers");
    for _ in 0..3 {
        t.go("Team Rocket's");
    }
    // Mist Energy stops effects, not damage.
    assert_eq!(t.damage(), 180);
}

#[test]
fn a_copied_trifrost_brings_boomerang_energy_back() {
    let me = json!({"active": mon(&["SCR-57", "SCR-58"], &[PSY, "TWM-166"]), "deck": ["SFA-47", METAL, METAL, METAL]});
    let foe = json!({"active": mon(&["MEG-104"], &[]), "bench": [dragapult(), mon(&["SSP-76"], &[])]});
    let mut t = run(me, foe, "Seek Inspiration");
    while t.s.pending.is_some() {
        let l = t.labels()[0].clone();
        t.go(&l);
    }
    assert_eq!((t.act(1).dmg, t.bench(1, 1).dmg), (110, 110));
    let left: Vec<&str> = t.act(0).energy.iter().map(|&i| t.name(i)).collect();
    assert_eq!(left, ["Boomerang Energy"]);
}

#[test]
fn switch_ends_paralysis() {
    let me = json!({"active": with(mon(&["SCR-57"], &[]), "conditions", json!(["Paralyzed"])), "bench": [dragapult()], "hand": ["MEG-130"]});
    let mut t = T::sides(me, json!({"active": dragapult()}));
    assert!(!t.can("Retreat"));
    t.go("Play Switch");
    while t.s.pending.is_some() {
        t.go("Dragapult ex");
    }
    assert!(t.can("Phantom Dive") && t.bench(0, 0).rot.is_none());
}

#[test]
fn mysterious_signal_through_memory_helix_takes_two_prizes() {
    let me = json!({"active": mon(&["30C-66"], &[PSY, PSY]), "bench": [mon(&["30C-72"], &[])]});
    let t = run(me, json!({"active": mon(&["ASC-16"], &[]), "bench": [dragapult()]}), "Mysterious Signal");
    assert_eq!(t.s.players[0].prizes.len(), 4);
}

#[test]
fn repelling_veil_stops_counters_but_not_trifrost() {
    let rocket = || json!({"active": mon(&["DRI-127", "ASC-127"], &[]), "bench": [mon(&["DRI-51"], &[]), mon(&["DRI-127"], &[])]});
    let mut t = run(json!({"active": dragapult()}), rocket(), "Phantom Dive");
    while t.s.pending.is_some() && t.s.players[1].active.is_some() {
        let l = t.labels()[0].clone();
        t.go(&l);
    }
    let hurt_left = t.s.players[1].active.iter().chain(&t.s.players[1].bench).map(|k| k.dmg).sum::<i32>();
    assert_eq!((t.s.players[0].prizes.len(), hurt_left), (5, 0));

    let me = json!({"active": mon(&["SCR-57", "SCR-58"], &[PSY, "TWM-166"]), "deck": ["SFA-47", METAL, METAL]});
    let mut t = run(me, rocket(), "Seek Inspiration");
    while t.s.pending.is_some() {
        let l = t.labels()[0].clone();
        t.go(&l);
    }
    let hurt_after: Vec<i32> = t.s.players[1].active.iter().chain(&t.s.players[1].bench).map(|k| k.dmg).collect();
    assert_eq!((hurt_after, t.s.players[0].prizes.len()), (vec![110, 110], 5));
}

#[test]
fn initialization_switches_off_the_opponents_abilities() {
    let foe = json!({"active": mon(&["TWM-77"], &[])});
    let me = || json!({"active": mon(&["MEG-104"], &[]), "bench": [mon(&["SSP-76"], &[]), mon(&["TWM-25"], &[])], "hand": [GRASS]});
    let t = T::sides(me(), foe);
    assert!(!t.can("Mega Kangaskhan ex") && !t.can("Teal Mask Ogerpon ex") && !t.can("Retreat"), "{:?}", t.labels());
    let t = T::sides(me(), json!({"active": dragapult()}));
    assert!(t.can("Mega Kangaskhan ex") && t.can("Teal Mask Ogerpon ex") && t.can("Retreat"), "{:?}", t.labels());
}

#[test]
fn a_poisoned_pokemon_sent_to_the_bench_is_cured() {
    let foe = json!({"active": with(mon(&["JTG-97"], &[]), "conditions", json!(["Poisoned"])), "bench": [mon(&["JTG-97", "JTG-98"], &[])]});
    let mut t = T::sides(json!({"active": dragapult(), "hand": ["MEG-114"]}), foe);
    t.go("Play Boss");
    while t.s.pending.is_some() {
        t.go("N's Zoroark ex");
    }
    assert_eq!((t.name(t.act(1).top()), t.bench(1, 0).poison), ("N's Zoroark ex", false));
}

#[test]
fn kaleidowaltz_loads_the_bench() {
    let deck = vec![DARK, DARK, DARK, DARK, DARK, DARK, DARK, DARK];
    let me = json!({"active": mon(&["ASC-172"], &["MEE-14"]), "bench": [mon(&["TWM-95"], &[])], "deck": deck});
    let mut t = T::sides(me, json!({"active": dragapult()}));
    t.flips("Kaleidowaltz", &["heads", "heads", "tails"]);
    while t.s.pending.is_some() {
        let l = t.labels();
        let pick = l.iter().find(|x| x.starts_with("Munkidori")).unwrap_or(&l[0]).clone();
        t.go(&pick);
    }
    assert_eq!((t.bench(0, 0).energy.len(), t.damage()), (4, 0));
}
