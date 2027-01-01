//! The cards added with the second group of decks.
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
fn gigas() -> Value {
    mon(&["PRE-86"], &[])
}
fn meganium() -> Value {
    mon(&["ASC-8", "MEG-9", "MEG-10"], &[GRASS, GRASS])
}
fn fresh(m: Value) -> Value {
    with(m, "new", json!(true))
}

#[test]
fn rare_candy_skips_stage_1_and_starts_abilities() {
    let side = |b: Value| json!({"active": bulu(), "bench": [b], "hand": ["MEG-125", "MEG-56"]});
    assert!(!T::sides(side(fresh(mon(&["MEG-54"], &[]))), json!({"active": bulu()})).can("Play Rare Candy"));
    assert!(!T::sides(side(mon(&["ASC-46"], &[])), json!({"active": bulu()})).can("Play Rare Candy"));
    let mut t = T::sides(side(mon(&["MEG-54"], &[])), json!({"active": bulu()}));
    t.go("Play Rare Candy").go("Yes");
    assert_eq!(t.name(t.bench(0, 0).top()), "Alakazam");
    assert_eq!(t.hand(0).len(), 3);
    assert_eq!(t.s.players[0].discard.len(), 1);
}

#[test]
fn wild_growth_doubles_basic_grass_once() {
    // Two Grass Energy pay for Solar Beam (Grass Grass Colorless Colorless).
    let mut t = T::sides(json!({"active": meganium(), "bench": [meganium()]}), json!({"active": dragapult()}));
    assert_eq!(t.s.energy_n(db(), t.act(0)), 4);
    t.go("Solar Beam");
    assert_eq!(t.damage(), 140);
    // A Retreat Cost of 2 takes one card.
    let mut t = T::sides(json!({"active": meganium(), "bench": [bulu()]}), json!({"active": dragapult()}));
    t.go("Retreat");
    assert_eq!(t.bench(0, 0).energy.len(), 1);
    // Syrup Storm: 30 + 30 for each of 4 + 4.
    let hyd = mon(&["SCR-12", "SCR-13", "SCR-14"], &[GRASS, GRASS]);
    let mut t = T::sides(json!({"active": hyd, "bench": [meganium()]}), json!({"active": dragapult()}));
    t.go("Syrup Storm");
    assert_eq!(t.damage(), 270);
}

#[test]
fn ignition_energy_gives_three_on_an_evolution_and_burns_out() {
    let mut t = T::sides(
        json!({"active": mon(&["POR-20", "POR-21"], &[]), "hand": ["WHT-86"]}),
        json!({"active": dragapult()}),
    );
    t.go("Attach Ignition").go("Nebula Beam");
    assert_eq!(t.damage(), 210);
    assert!(t.act(0).energy.is_empty());
    let t = T::sides(json!({"active": mon(&["PRE-86"], &["WHT-86"])}), json!({"active": bulu()}));
    assert_eq!(t.s.energy_n(db(), t.act(0)), 1);
}

#[test]
fn team_rockets_energy() {
    let honch = mon(&["DRI-127", "ASC-127"], &["WHT-86"]);
    let t = T::sides(json!({"active": bulu(), "bench": [honch], "hand": ["DRI-182"]}), json!({"active": bulu()}));
    assert!(!t.can("Attach Team Rocket's Energy to Tapu"));
    assert!(t.can("Attach Team Rocket's Energy to Team Rocket's Honchkrow"));
    // Two Energy on one card: Darkness and Colorless for Torment.
    let t = T::sides(json!({"active": mon(&["DRI-127"], &["DRI-182"])}), json!({"active": bulu()}));
    assert!(t.can("Torment"));
    let mut t = T::sides(json!({"active": mon(&["DRI-51"], &["DRI-182", WATER])}), json!({"active": dragapult()}));
    t.go("Dark Frost");
    assert_eq!(t.damage(), 120);
    // Moved by Slight Shift to another Pokémon, it is discarded.
    let mut t = T::sides(
        json!({"active": mon(&["BLK-40"], &[PSY])}),
        json!({"active": mon(&["DRI-127"], &["DRI-182"]), "bench": [bulu()]}),
    );
    t.go("Slight Shift");
    assert_eq!((t.bench(1, 0).energy.len(), t.s.players[1].discard.len()), (0, 1));
}

#[test]
fn legacy_and_neo_upper_energy() {
    let t = T::sides(json!({"active": mon(&["TWM-128", "TWM-129", "TWM-130"], &["TEF-162"])}), json!({"active": bulu()}));
    assert!(t.can("Phantom Dive"));
    let t = T::sides(json!({"active": mon(&["TWM-128", "TWM-129"], &["TEF-162"])}), json!({"active": bulu()}));
    assert_eq!(t.s.energy_n(db(), t.act(0)), 1);
    // Legacy Energy saves one Prize card, once in a game.
    let foe = with(mon(&["SFA-6"], &["TWM-167"]), "damage", json!(100));
    let mut t = T::sides(json!({"active": dragapult()}), json!({"active": foe, "bench": [bulu()]}));
    t.go("Phantom Dive");
    for _ in 0..6 {
        if t.can("Tapu Bulu") {
            t.go("Tapu Bulu");
        }
    }
    assert_eq!(t.prizes(0), 6);
    assert!(t.s.players[1].legacy);
}

#[test]
fn festival_lead_attacks_twice_also_into_the_next_pokemon() {
    let dip = || mon(&["TWM-17", "TWM-18"], &[GRASS]);
    let b: Vec<Value> = (0..5).map(|_| mon(&["TWM-17"], &[])).collect();
    let foe = json!({"active": mon(&["TWM-128"], &[]), "bench": [gigas()]});
    let mut t = T::sides(json!({"active": dip(), "bench": b}), foe.clone()).stadium("TWM-149", 1);
    t.go("Do the Wave");
    assert_eq!(t.prizes(0), 5);
    assert_eq!(t.name(t.act(1).top()), "Regigigas");
    t.go("Yes");
    assert_eq!((t.act(1).dmg, t.s.active), (100, 1));
    // Without the Stadium: once.
    let mut t = T::sides(json!({"active": dip(), "bench": b}), foe);
    t.go("Do the Wave");
    assert_eq!((t.act(1).dmg, t.s.active), (0, 1));
}

#[test]
fn a_win_with_the_first_festival_lead_attack_ends_the_game() {
    let b: Vec<Value> = (0..5).map(|_| mon(&["TWM-17"], &[])).collect();
    let mut t = T::sides(json!({"active": mon(&["TWM-17", "TWM-18"], &[GRASS]), "bench": b}), json!({"active": mon(&["TWM-128"], &[])}))
        .stadium("TWM-149", 1);
    t.go("Do the Wave");
    assert_eq!(t.s.phase, Phase::Over);
}

#[test]
fn stadiums_that_switch_things_off() {
    // Jamming Tower: Hero's Cape stops working and the Pokémon is Knocked Out.
    let foe = with(with(mon(&["SFA-6"], &[]), "tools", json!(["TEF-152"])), "damage", json!(150));
    let mut t = T::sides(json!({"active": bulu(), "hand": ["TWM-153"]}), json!({"active": bulu(), "bench": [foe]}));
    t.go("Play Jamming Tower");
    assert_eq!((t.prizes(0), t.s.players[1].bench.len()), (5, 0));
    // Legendary Pyroduct: no Abilities on Evolution Pokémon, others keep theirs.
    let t = T::sides(
        json!({"active": bulu(), "bench": [mon(&["TWM-128", "TWM-129"], &[]), mon(&["SFA-6"], &[])]}),
        json!({"active": bulu()}),
    );
    assert!(t.can("Drakloak: Recon"));
    assert!(!t.stadium("DLR-94", 1).can("Drakloak: Recon"));
}

#[test]
fn initialization_and_damp() {
    let me = json!({"active": bulu(), "bench": [mon(&["TWM-25"], &[]), mon(&["PRE-35", "PRE-36"], &[])], "hand": [GRASS]});
    assert!(T::sides(me.clone(), json!({"active": bulu()})).can("Teal Mask Ogerpon ex: Teal"));
    let t = T::sides(me.clone(), json!({"active": mon(&["TWM-77"], &[])}));
    assert!(!t.can("Teal Mask Ogerpon ex: Teal") && t.can("Dusclops: Cursed"));
    // Only from the Active Spot.
    assert!(T::sides(me.clone(), json!({"active": bulu(), "bench": [mon(&["TWM-77"], &[])]})).can("Teal Mask Ogerpon ex: Teal"));
    assert!(!T::sides(me, json!({"active": bulu(), "bench": [mon(&["ASC-39"], &[])]})).can("Dusclops: Cursed"));
}

#[test]
fn hide_n_sneak_stops_counters_but_not_damage() {
    let shuppet = || mon(&["PBL-33"], &[]);
    let dus = mon(&["PRE-35", "PRE-36"], &[]);
    let mut t = T::sides(json!({"active": dragapult(), "bench": [dus]}), json!({"active": bulu(), "bench": [shuppet()]}));
    t.go("Dusclops: Cursed").go("Shuppet");
    assert_eq!((t.bench(1, 0).dmg, t.prizes(1)), (0, 5));
    t.go("Phantom Dive");
    assert_eq!(t.s.players[1].active.as_ref().unwrap().dmg, 0);
    assert_eq!(t.name(t.act(1).top()), "Shuppet");
    let mut t = T::sides(json!({"active": mon(&["SFA-6"], &[GRASS, GRASS, GRASS, GRASS])}), json!({"active": shuppet(), "bench": [bulu()]}));
    t.go("Wood Hammer");
    assert_eq!(t.prizes(0), 5);
}

#[test]
fn battle_cage_stops_counters_on_the_bench() {
    let dus = mon(&["PRE-35", "PRE-36"], &[]);
    let side = json!({"active": dragapult(), "bench": [dus]});
    let mut t = T::sides(side.clone(), json!({"active": dragapult(), "bench": [bulu()]})).stadium("PFL-85", 1);
    t.go("Dusclops: Cursed").go("Tapu Bulu").go("Phantom Dive");
    assert_eq!((t.act(1).dmg, t.bench(1, 0).dmg), (200, 0));
    // The Active Pokémon is not protected.
    let mut t = T::sides(side, json!({"active": dragapult(), "bench": [bulu()]})).stadium("PFL-85", 1);
    t.go("Dusclops: Cursed").go("Dragapult");
    assert_eq!(t.act(1).dmg, 50);
}

#[test]
fn effects_of_attacks_stopped_by_veil_and_rocky_energy() {
    let fros = || mon(&["ASC-46", "ASC-47"], &[WATER, WATER, WATER]);
    let asleep = |foe: Value| {
        let mut t = T::sides(json!({"active": fros()}), foe);
        t.go("Absolute Snow");
        t.ev.iter().any(|e| e.e == "condition")
    };
    let b = |a: Value| json!({"active": a, "bench": [mon(&["DRI-51"], &[])]});
    assert!(asleep(b(dragapult())));
    let gar = |e: &str| mon(&["DRI-102", "DRI-103", "DRI-104"], &[e]);
    assert!(asleep(json!({"active": gar(FIGHT)})));
    assert!(!asleep(json!({"active": gar("POR-87")})));
    // Rocky Fighting Energy works on Fighting Pokémon only.
    assert!(asleep(json!({"active": mon(&["TWM-128", "TWM-129", "TWM-130"], &["POR-87"])})));
    // Basic Team Rocket's Pokémon with Hero's Cape survives 150 and stays awake.
    let m = with(mon(&["DRI-127"], &[]), "tools", json!(["TEF-152"]));
    assert!(!asleep(b(m.clone())));
    assert!(asleep(json!({"active": m})));
}

#[test]
fn spherical_shield_covers_the_bench() {
    let star = mon(&["POR-20", "POR-21"], &[WATER]);
    let mut t = T::sides(json!({"active": star}), json!({"active": dragapult(), "bench": [mon(&["TEF-23", "TEF-24"], &[]), bulu()]}));
    t.go("Jetting Blow").go("Tapu Bulu");
    assert_eq!((t.act(1).dmg, t.bench(1, 1).dmg), (120, 0));
}

#[test]
fn forest_of_vitality_evolves_at_once() {
    let side = || json!({"active": bulu(), "hand": ["ASC-8", "MEG-9", "MEG-10", "TWM-128", "TWM-129"]});
    let mut t = T::sides(side(), json!({"active": bulu()})).stadium("MEG-117", 1);
    t.go("Bench Chikorita").go("Bench Dreepy").go("Evolve Chikorita").go("Evolve Bayleef");
    assert!(!t.can("Evolve Dreepy"));
    let mut t = T::sides(side(), json!({"active": bulu()}));
    t.go("Bench Chikorita");
    assert!(!t.can("Evolve"));
    // Not in a player's first turn.
    let v = json!({"active": mon(&["ASC-8"], &[]), "hand": ["MEG-9"], "deck": vec![METAL; 9]});
    assert!(!T::new(json!({"turn": 2, "active": 1, "first": 0, "players": [v, v]})).stadium("MEG-117", 1).can("Evolve"));
}

#[test]
fn evolution_jammer_lasts_one_turn() {
    let foe = json!({"active": bulu(), "bench": [mon(&["TWM-128"], &[])], "hand": ["TWM-129"]});
    let mut t = T::sides(json!({"active": mon(&["TEF-68", "TEF-69"], &[PSY])}), foe);
    t.go("Evolution Jammer");
    assert!(!t.can("Evolve"));
    t.go("End turn").go("End turn");
    assert!(t.can("Evolve"));
}

#[test]
fn attack_costs_that_change() {
    let urs = |n: usize| mon(&["TWM-141"], &vec![METAL; n]);
    let side = |a: Value| json!({"active": a, "prizes": vec![METAL; 4]});
    // Blood Moon costs 5, less 1 for each Prize card the opponent took.
    assert!(!T::sides(json!({"active": urs(2)}), side(bulu())).can("Blood Moon"));
    assert!(T::sides(json!({"active": urs(3)}), side(bulu())).can("Blood Moon"));
    // Counter Gain: one less while behind.
    let b = |n: usize| with(mon(&["SFA-6"], &vec![GRASS; n]), "tools", json!(["SSP-169"]));
    assert!(T::sides(json!({"active": b(3)}), side(bulu())).can("Wood Hammer"));
    assert!(!T::sides(json!({"active": b(2)}), side(bulu())).can("Wood Hammer"));
    assert!(!T::sides(side(b(3)), json!({"active": bulu()})).can("Wood Hammer"));
    // Nighttime Mine: one more for Tera Pokémon only.
    let t = T::sides(json!({"active": dragapult()}), json!({"active": bulu()})).stadium("ASC-197", 1);
    assert!(t.can("Jet Headbutt") && !t.can("Phantom Dive"));
}

#[test]
fn briar_takes_one_more_prize() {
    let foe = json!({"active": bulu(), "bench": [bulu(), gigas()], "prizes": [METAL, METAL]});
    let mut t = T::sides(json!({"active": dragapult(), "hand": ["PRE-100"]}), foe);
    t.go("Play Briar").go("Phantom Dive");
    for _ in 0..6 {
        t.go("Regigigas");
    }
    assert_eq!(t.prizes(0), 4);
    assert!(!T::sides(json!({"active": dragapult(), "hand": ["PRE-100"]}), json!({"active": bulu()})).can("Play Briar"));
}

#[test]
fn mew_uses_attacks_of_the_bench() {
    let mew = mon(&["30C-66"], &[PSY, FIRE]);
    let mut t = T::sides(json!({"active": mew, "bench": [dragapult(), bulu()]}), json!({"active": dragapult()}));
    assert!(t.can("Teleportation Burst") && t.can("Jet Headbutt") && !t.can("Wood Hammer"));
    t.go("Phantom Dive");
    assert_eq!(t.damage(), 200);
}

#[test]
fn gale_thrust_after_moving_up() {
    let lop = mon(&["PFL-83", "PFL-84"], &[METAL]);
    let mut t = T::sides(json!({"active": lop}), json!({"active": dragapult()}));
    t.go("Gale Thrust");
    assert_eq!(t.damage(), 60);
    let mut t = T::sides(json!({"active": bulu(), "bench": [lop], "hand": ["MEG-130"]}), json!({"active": dragapult()}));
    t.go("Play Switch").go("Gale Thrust");
    assert_eq!(t.damage(), 230);
}

#[test]
fn torment_blocks_a_plain_attack() {
    let foe = mon(&["SFA-6"], &[GRASS, GRASS, GRASS, GRASS]);
    let mut t = T::sides(json!({"active": mon(&["DRI-127"], &[DARK, DARK])}), json!({"active": foe}));
    t.go("Torment");
    assert!(!t.can("Wood Hammer"));
}

#[test]
fn growl_takes_20_off() {
    let mut t = T::sides(
        json!({"active": with(mon(&["ASC-8"], &[GRASS]), "tools", json!(["TEF-152"]))}),
        json!({"active": mon(&["DRI-102", "DRI-103"], &[FIGHT])}),
    );
    t.go("Growl").go("Dragonslice");
    assert_eq!(t.act(0).dmg, 20);
}

#[test]
fn bonuses_on_the_attacker() {
    // Typhlosion: 160, +10 for each Victini, +30 Brave Bangle against a Pokémon ex, +80 Gladion.
    let ty = with(mon(&["DRI-32", "DRI-33", "DRI-34"], &[FIRE, FIRE, FIRE]), "tools", json!(["WHT-80"]));
    let v = || mon(&["SSP-21"], &[]);
    let mut t = T::sides(json!({"active": ty, "bench": [v(), v()], "hand": ["PBL-77"]}), json!({"active": dragapult()}));
    t.go("Play Gladion").go("Steam Artillery");
    assert_eq!(t.damage(), 290);
    assert!(!T::sides(json!({"active": ty, "hand": ["PBL-77", FIRE]}), json!({"active": bulu()})).can("Play Gladion"));
    // Cynthia's Gabite 40, +30 for each Roserade.
    let r = || mon(&["DRI-7", "DRI-8"], &[]);
    let mut t = T::sides(json!({"active": mon(&["DRI-102", "DRI-103"], &[FIGHT]), "bench": [r(), r()]}), json!({"active": dragapult()}));
    t.go("Dragonslice");
    assert_eq!(t.damage(), 100);
    // Buddy Blast counts Ethan's Adventure.
    let ty = mon(&["DRI-32", "DRI-33", "DRI-34"], &[FIRE]);
    let mut t = T::sides(json!({"active": ty, "discard": ["DRI-165", "DRI-165", "DRI-165"]}), json!({"active": dragapult()}));
    t.go("Buddy Blast");
    assert_eq!(t.damage(), 220);
}

#[test]
fn evolving_from_the_deck() {
    // Salvatore works on a new Pokémon, but not for a card with an Ability.
    let mut t = T::sides(
        json!({"active": bulu(), "bench": [fresh(mon(&["PFL-83"], &[])), mon(&["TWM-128"], &[])], "hand": ["TEF-160"], "deck": ["PFL-84", "TWM-129", METAL]}),
        json!({"active": bulu()}),
    );
    t.go("Play Salvatore");
    assert!(!t.can("Drakloak"));
    t.go("Mega Lopunny ex");
    assert_eq!(t.name(t.bench(0, 0).top()), "Mega Lopunny ex");
    // Grand Tree goes up two Stages.
    let tree = |b: Value| {
        T::sides(json!({"active": bulu(), "bench": [b], "deck": ["CRI-21", "TWM-106", METAL]}), json!({"active": bulu()})).stadium("SCR-136", 1)
    };
    let mut t = tree(mon(&["CRI-20"], &[]));
    t.go("Use Grand Tree").go("Frogadier").go("Greninja ex");
    assert_eq!(t.bench(0, 0).cards.len(), 3);
    assert!(!t.can("Use Grand Tree"));
    assert!(tree(fresh(mon(&["CRI-20"], &[]))).can("Use Grand Tree")); // Tapu Bulu is old enough
}

#[test]
fn team_rockets_supporters() {
    let side = json!({"active": mon(&["DRI-127"], &[]), "hand": ["DRI-177", "DRI-171"], "deck": vec![METAL; 20]});
    let t = T::new(json!({"turn": 1, "active": 0, "first": 0, "players": [side, side]}));
    assert!(t.can("Play Team Rocket's Proton") && !t.can("Play Team Rocket's Ariana"));
    // Ariana: 8 cards with only Team Rocket's Pokémon, else 5. Then the Factory gives 2 more.
    let me = |b: Value| json!({"active": mon(&["DRI-127"], &[]), "bench": [b], "hand": ["DRI-171"]});
    let mut t = T::sides(me(mon(&["DRI-51"], &[])), json!({"active": bulu()})).stadium("DRI-173", 1);
    assert!(!t.can("Use Team Rocket's Factory"));
    t.go("Play Team Rocket's Ariana");
    assert_eq!(t.hand(0).len(), 8);
    t.go("Use Team Rocket's Factory");
    assert_eq!(t.hand(0).len(), 10);
    let mut t = T::sides(me(bulu()), json!({"active": bulu()}));
    t.go("Play Team Rocket's Ariana");
    assert_eq!(t.hand(0).len(), 5);
    // Giovanni moves both sides.
    let mut t = T::sides(
        json!({"active": mon(&["DRI-127"], &[]), "bench": [mon(&["DRI-51"], &[]), bulu()], "hand": ["DRI-174"]}),
        json!({"active": bulu(), "bench": [gigas(), dragapult()]}),
    );
    t.go("Play Team Rocket's Giovanni").go("Regigigas");
    assert_eq!((t.name(t.act(0).top()), t.name(t.act(1).top())), ("Team Rocket's Articuno", "Regigigas"));
    // Archer needs a Team Rocket's Pokémon that was Knocked Out last turn.
    for (who, ok) in [("DRI-127", true), ("TWM-128", false)] {
        let mut t = T::sides(
            json!({"active": mon(&["SFA-6"], &[GRASS, GRASS, GRASS, GRASS])}),
            json!({"active": mon(&[who], &[]), "bench": [bulu()], "hand": ["DRI-170"]}),
        );
        t.go("Wood Hammer");
        assert_eq!(t.can("Play Team Rocket's Archer"), ok);
    }
}

#[test]
fn freezing_shroud_at_checkup() {
    let fros = || mon(&["ASC-46", "TWM-53"], &[]);
    let mut t = T::sides(
        json!({"active": bulu(), "bench": [fros(), fros(), mon(&["TWM-25"], &[])]}),
        json!({"active": dragapult(), "bench": [mon(&["TWM-128", "TWM-129"], &[]), mon(&["PBL-33"], &[])]}),
    );
    t.go("End turn");
    // Two Froslass, 2 counters. Own Pokémon too. Dragapult ex has no Ability, Shuppet hides.
    assert_eq!((t.bench(0, 0).dmg, t.bench(0, 2).dmg), (0, 20));
    assert_eq!((t.act(0).dmg, t.act(1).dmg, t.bench(1, 0).dmg, t.bench(1, 1).dmg), (0, 0, 20, 0));
}

#[test]
fn enriching_and_bubbly_energy() {
    let mut t = T::sides(json!({"active": bulu(), "hand": ["SSP-191"]}), json!({"active": bulu()}));
    t.go("Attach Enriching");
    assert_eq!(t.hand(0).len(), 4);
    let a = with(mon(&["POR-20"], &[]), "conditions", json!(["poisoned", "asleep"]));
    let mut t = T::sides(json!({"active": a, "hand": ["CRI-84"]}), json!({"active": bulu()}));
    t.go("Attach Bubbly");
    assert!(!t.act(0).poison && t.act(0).rot.is_none());
}

#[test]
fn ace_nullifier_needs_a_tool() {
    let me = json!({"active": bulu(), "hand": ["TWM-167", "TEF-152", "SCR-136", "TWM-165"]});
    let gen = |tools: Value| json!({"active": bulu(), "bench": [with(mon(&["SFA-40"], &[]), "tools", tools)]});
    let t = T::sides(me.clone(), gen(json!([])));
    assert!(t.can("Attach Legacy") && t.can("Attach Hero") && t.can("Play Grand Tree"));
    assert_eq!(T::sides(me, gen(json!(["ASC-181"]))).labels(), ["End turn"]);
}

#[test]
fn items_that_look_at_part_of_the_deck() {
    // Dusk Ball sees the bottom 7.
    let mut d = vec!["TWM-128", METAL, METAL, "SFA-6"];
    d.extend([METAL; 6]);
    let mut t = T::sides(json!({"active": bulu(), "hand": ["SSP-175"], "deck": d}), json!({"active": bulu()}));
    t.go("Play Dusk Ball");
    assert!(t.can("Tapu Bulu") && !t.can("Dreepy"));
    // Bug Catching Set: Grass Pokémon and Basic Grass Energy among the top 7.
    let mut t = T::sides(json!({"active": bulu(), "hand": ["TWM-143"], "deck": [GRASS, "SFA-6", "TWM-128", METAL, METAL, METAL, METAL, "TWM-25"]}), json!({"active": bulu()}));
    t.go("Play Bug");
    assert!(t.can("Grass Energy") && !t.can("Dreepy") && !t.can("Teal"));
    t.go("Grass Energy").go("Tapu Bulu");
    assert_eq!(t.hand(0).len(), 2);
    // Explorer's Guidance: 2 of 6, the rest is discarded.
    let mut t = T::sides(json!({"active": bulu(), "hand": ["TEF-147"]}), json!({"active": bulu()}));
    t.go("Play Explorer");
    assert_eq!((t.hand(0).len(), t.s.players[0].discard.len()), (2, 5));
}

#[test]
fn discarding_and_returning_cards() {
    // Gwynn: 3 cards for each Pokémon discarded.
    let mut t = T::sides(json!({"active": bulu(), "hand": ["PBL-78", "PBL-33", "PBL-34", "TWM-25"]}), json!({"active": bulu()}));
    t.go("Play Gwynn");
    assert!(!t.can("Teal"));
    t.go("Shuppet").go("Banette");
    assert_eq!(t.hand(0).len(), 7);
    // Lana's Aid leaves Pokémon ex.
    let mut t = T::sides(json!({"active": bulu(), "hand": ["TWM-155"], "discard": ["TWM-25", "PBL-33", GRASS, "TWM-167"]}), json!({"active": bulu()}));
    t.go("Play Lana").go("Shuppet").go("Grass");
    assert_eq!(t.hand(0), ["Shuppet", "Grass Energy"]);
    // Scoop Up Cyclone takes everything.
    let mut t = T::sides(json!({"active": dragapult(), "bench": [bulu()], "hand": ["TWM-162"]}), json!({"active": bulu()}));
    t.go("Play Scoop").go("Dragapult");
    assert_eq!((t.hand(0).len(), t.name(t.act(0).top())), (5, "Tapu Bulu"));
    // Tool Scrapper and Blowtorch.
    let cape = || with(bulu(), "tools", json!(["TEF-152"]));
    let mut t = T::sides(json!({"active": cape(), "hand": ["ASC-212"]}), json!({"active": cape(), "bench": [cape()]}));
    t.go("Play Tool Scrapper").go("Hero's Cape").go("Hero's Cape");
    assert!(t.act(1).tools.is_empty() && t.bench(1, 0).tools.is_empty() && !t.act(0).tools.is_empty());
    let mut t = T::sides(json!({"active": bulu(), "hand": ["PFL-86", FIRE]}), json!({"active": mon(&["SFA-6"], &["TEF-161", GRASS])})).stadium("PFL-85", 1);
    t.go("Play Blowtorch");
    assert!(t.can("Mist Energy") && !t.can("Grass"));
    t.go("Battle Cage");
    assert!(t.s.stadium.is_none());
    // AZ's Tranquility heals the Pokémon ex that left.
    let mut t = T::sides(json!({"active": with(dragapult(), "damage", json!(100)), "bench": [bulu()], "hand": ["CRI-76"]}), json!({"active": bulu()}));
    t.go("Play AZ");
    assert_eq!(t.bench(0, 0).dmg, 20);
}

#[test]
fn redeemable_ticket_gives_new_prizes() {
    let mut t = T::sides(json!({"active": bulu(), "hand": ["JTG-156"], "prizes": ["TWM-128", "TWM-129"], "deck": vec![GRASS; 5]}), json!({"active": bulu()}));
    t.go("Play Redeemable");
    let p = &t.s.players[0];
    assert!(p.prizes.len() == 2 && p.deck.len() == 5 && p.prizes.iter().all(|&i| t.name(i) == "Grass Energy"));
    assert!(t.name(p.deck[4]).starts_with('D') && t.name(p.deck[3]).starts_with('D'));
}

#[test]
fn abilities_that_attach_or_move_energy() {
    // Punk Up spreads Darkness Energy over Marnie's Pokémon.
    let mut t = T::sides(
        json!({"active": bulu(), "bench": [mon(&["DRI-134", "DRI-135"], &[]), mon(&["DRI-134"], &[])], "hand": ["DRI-136"], "deck": vec![DARK; 7]}),
        json!({"active": bulu()}),
    );
    t.go("Evolve Marnie's Morgrem").go("Yes");
    for _ in 0..5 {
        t.go("Darkness Energy");
    }
    t.go("Marnie's Impidimp");
    for _ in 0..4 {
        t.go("Marnie's Grimmsnarl ex");
    }
    assert_eq!((t.bench(0, 0).energy.len(), t.bench(0, 1).energy.len()), (4, 1));
    // Sinister Surge costs 2 counters, and only when an Energy was attached.
    let tox = || mon(&["PFL-67", "PFL-68"], &[]);
    let mut t = T::sides(json!({"active": bulu(), "bench": [tox()], "deck": [DARK, METAL]}), json!({"active": bulu()}));
    t.go("Toxtricity: Sinister").go("Darkness Energy");
    assert_eq!((t.bench(0, 0).energy.len(), t.bench(0, 0).dmg), (1, 20));
    // Solar Transfer works again and again.
    let ven = mon(&["MEG-1", "MEG-2", "MEG-3"], &[GRASS, GRASS]);
    let mut t = T::sides(json!({"active": bulu(), "bench": [ven]}), json!({"active": bulu()}));
    t.go("Mega Venusaur ex: Solar").go("Mega Venusaur ex: Solar").go("Grass Energy on Mega");
    assert_eq!(t.act(0).energy.len(), 2);
    // Golden Flame, and Ruler's Roar only from the hand.
    let mut t = T::sides(
        json!({"active": bulu(), "bench": [mon(&["DRI-39"], &[])], "hand": [FIRE, FIRE, "DLR-84"], "deck": [METAL, "TWM-128", METAL, METAL, GRASS]}),
        json!({"active": bulu()}),
    );
    t.go("Ethan's Ho-Oh ex: Golden").go("Fire Energy");
    assert_eq!(t.bench(0, 0).energy.len(), 2);
    t.go("Bench Mega Rayquaza").go("Yes").go("Metal Energy");
    assert_eq!((t.bench(0, 1).energy.len(), t.s.players[0].deck.len()), (1, 4));
    assert_eq!(t.name(t.s.players[0].deck[0]), "Grass Energy");
}

#[test]
fn attacks_that_count() {
    let hit = |a: Value, foe: Value, l: &str, want: i32| {
        let mut t = T::sides(a, json!({"active": foe, "hand": [METAL, METAL, METAL]}));
        t.go(l);
        assert_eq!(t.damage(), want, "{l}");
    };
    let sneaks = |n: usize| vec!["PBL-33"; n];
    let anchor = || mon(&["PBL-39"], &[PSY]);
    hit(json!({"active": anchor(), "discard": sneaks(3)}), dragapult(), "Vengeful Anchor", 30);
    hit(json!({"active": anchor(), "discard": sneaks(4)}), dragapult(), "Vengeful Anchor", 170);
    hit(json!({"active": mon(&["ASC-46", "ASC-47"], &[WATER])}), dragapult(), "Resentful Refrain", 150);
    hit(json!({"active": mon(&["DLR-84"], &[FIRE, "MEE-12", METAL]), "bench": [dragapult()]}), dragapult(), "Storm Emerald", 150);
    let sharp = mon(&["PFL-60", "PFL-61"], &[DARK, DARK]);
    hit(json!({"active": with(sharp.clone(), "damage", json!(10))}), dragapult(), "Hungry Jaws", 270);
    hit(json!({"active": sharp}), dragapult(), "Hungry Jaws", 120);
    hit(json!({"active": mon(&["PRE-86"], &[METAL, METAL, METAL, METAL])}), dragapult(), "Jewel Breaker", 330);
    hit(json!({"active": mon(&["TEF-23", "TEF-24"], &[GRASS])}), dragapult(), "Psychic", 70);
    // Raging Curse ignores Weakness: Dhelmise is weak to Darkness.
    let gib = with(mon(&["DRI-102"], &[]), "damage", json!(50));
    hit(json!({"active": mon(&["DRI-129"], &[DARK]), "bench": [gib]}), anchor(), "Raging Curse", 50);
    hit(json!({"active": mon(&["PBL-33", "PBL-34"], &[PSY])}), dragapult(), "Puppet Pull", 80);
}

#[test]
fn powerful_hand_places_counters() {
    let al = mon(&["MEG-54", "MEG-55", "MEG-56"], &[PSY]);
    let me = json!({"active": al, "hand": vec![METAL; 7]});
    let mut t = T::sides(me.clone(), json!({"active": dragapult()}));
    t.go("Powerful Hand");
    assert_eq!((t.act(1).dmg, t.damage()), (140, 0));
    // Counters from an attack are an effect, so Mist Energy stops them.
    let mut t = T::sides(me, json!({"active": mon(&["SFA-6"], &["TEF-161"])}));
    t.go("Powerful Hand");
    assert_eq!(t.act(1).dmg, 0);
}

#[test]
fn matcha_spin_and_rocket_feathers() {
    let mut t = T::sides(
        json!({"active": mon(&["PBL-5", "PBL-6"], &[GRASS]), "discard": vec!["PBL-5"; 6]}),
        json!({"active": dragapult(), "bench": [bulu(), mon(&["PBL-33"], &[])]}),
    );
    t.go("Matcha Spin");
    assert_eq!((t.act(1).dmg, t.bench(1, 0).dmg, t.bench(1, 1).dmg), (40, 40, 0));
    let mut t = T::sides(
        json!({"active": mon(&["DRI-127", "ASC-127"], &[DARK, DARK]), "hand": ["DRI-170", "DRI-171", "MEG-119"]}),
        json!({"active": dragapult()}),
    );
    t.go("Rocket Feathers").go("Team Rocket's Archer").go("Team Rocket's Ariana");
    assert_eq!((t.damage(), t.hand(0)), (120, vec!["Lillie's Determination"]));
}

#[test]
fn mirage_barrage_pays_with_one_ignition_energy() {
    let gren = mon(&["CRI-20", "CRI-21", "TWM-106"], &[WATER, "WHT-86"]);
    let mut t = T::sides(json!({"active": gren}), json!({"active": dragapult(), "bench": [bulu(), gigas()]}));
    t.go("Mirage Barrage").go("Ignition Energy").go("Dragapult").go("Regigigas");
    assert_eq!((t.act(0).energy.len(), t.act(1).dmg, t.bench(1, 1).dmg), (1, 120, 120));
}

#[test]
fn thwackey_needs_a_festival_lead_pokemon_up_front() {
    let thw = || mon(&["TWM-14", "TWM-15"], &[]);
    assert!(!T::sides(json!({"active": bulu(), "bench": [thw()]}), json!({"active": bulu()})).can("Thwackey: Boom"));
    let mut t = T::sides(json!({"active": mon(&["TWM-44"], &[]), "bench": [thw()]}), json!({"active": bulu()}));
    t.go("Thwackey: Boom").go("Metal Energy");
    assert_eq!(t.hand(0).len(), 1);
}

#[test]
fn power_weight_and_spikemuth() {
    let g = with(mon(&["DRI-102"], &[]), "tools", json!(["DRI-162"]));
    let t = T::sides(json!({"active": g, "bench": [with(bulu(), "tools", json!(["DRI-162"]))]}), json!({"active": bulu()}));
    assert_eq!((t.s.max_hp(db(), t.act(0)), t.s.max_hp(db(), t.bench(0, 0))), (140, 140));
    let mut t = T::sides(json!({"active": bulu(), "deck": ["DRI-136", "TWM-128", METAL]}), json!({"active": bulu()})).stadium("DRI-169", 1);
    t.go("Use Spikemuth");
    assert!(!t.can("Dreepy"));
    t.go("Marnie's Grimmsnarl ex");
    assert_eq!(t.hand(0), ["Marnie's Grimmsnarl ex"]);
}
