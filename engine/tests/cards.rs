//! One test for each rule or card that is easy to get wrong.
mod common;
use common::*;
use lantern_engine::state::*;
use serde_json::json;

const DRILBUR: &str = "PBL-46";
const METAL: &str = "MEE-16";

fn dragapult() -> serde_json::Value {
    mon(&["TWM-128", "TWM-129", "TWM-130"], &["MEE-10", "MEE-13"])
}
fn plain() -> serde_json::Value {
    mon(&[DRILBUR], &[])
}

#[test]
fn knock_out_gives_prizes_and_the_owner_promotes() {
    let mut t = T::sides(json!({"active": dragapult()}), json!({"active": plain(), "bench": [mon(&["TWM-95"], &[]), plain()]}));
    t.go("Phantom Dive");
    for _ in 0..6 {
        t.go("Munkidori");
    }
    assert_eq!(t.prizes(0), 5);
    assert_eq!(t.s.to_act(), Some(1));
    assert_eq!(t.s.pending.as_ref().unwrap().choice.kind, Ask::Promote);
    t.go("Munkidori");
    assert_eq!((t.s.active, t.s.turn, t.act(1).dmg), (1, 6, 60));
}

#[test]
fn no_pokemon_left_loses() {
    let mut t = T::sides(json!({"active": dragapult()}), json!({"active": plain()}));
    t.go("Phantom Dive");
    assert_eq!(t.s.result, Some(Outcome { winner: Some(0), reason: Reason::NoPokemon }));
}

#[test]
fn both_lose_their_last_pokemon() {
    // Destined Fight copied by Slowking: both Actives are Knocked Out, and nobody has a Bench.
    let mut t = T::sides(
        json!({"active": mon(&["SCR-57", "SCR-58"], &["MEE-13", "MEE-13"]), "deck": ["SSP-100", METAL, METAL], "prizes": [METAL]}),
        json!({"active": plain(), "prizes": [METAL, METAL]}),
    );
    t.go("Seek Inspiration").go("Destined Fight");
    // Player 0 also took their last Prize card: two ways to win against one.
    assert_eq!(t.s.result.unwrap().winner, Some(0));
}

#[test]
fn equal_wins_are_a_draw() {
    let mut t = T::sides(
        json!({"active": mon(&["SCR-57", "SCR-58"], &["MEE-13", "MEE-13"]), "deck": ["SSP-100", METAL, METAL]}),
        json!({"active": plain()}),
    );
    t.go("Seek Inspiration").go("Destined Fight");
    assert_eq!(t.s.result, Some(Outcome { winner: None, reason: Reason::SuddenDeath }));
}

#[test]
fn empty_deck_at_the_start_of_the_turn_loses() {
    let mut t = T::sides(json!({"active": plain()}), json!({"active": plain(), "deck": [], "prizes": [METAL]}));
    t.go("End turn");
    assert_eq!(t.s.result, Some(Outcome { winner: Some(0), reason: Reason::DeckOut }));
}

#[test]
fn first_turn_limits() {
    let side = json!({"active": dragapult(), "hand": ["MEG-119", "TWM-129"], "bench": [mon(&["TWM-128"], &[])], "deck": vec![METAL; 20]});
    let p = |turn: u16, active: u8| T::new(json!({"turn": turn, "active": active, "first": 0, "players": [side, side]}));
    let t = p(1, 0);
    assert!(!t.can("Jet Headbutt") && !t.can("Play Lillie") && !t.can("Evolve"));
    let t = p(2, 1);
    assert!(t.can("Jet Headbutt") && t.can("Play Lillie") && !t.can("Evolve"));
    assert!(p(3, 0).can("Evolve"));
}

#[test]
fn a_new_pokemon_cannot_evolve() {
    let mut t = T::sides(
        json!({"active": plain(), "hand": ["TWM-128", "TWM-129"], "bench": [with(mon(&["TWM-128"], &[]), "new", json!(true))]}),
        json!({"active": plain()}),
    );
    assert!(!t.can("Evolve"));
    t.go("Bench Dreepy");
    assert!(!t.can("Evolve"));
}

#[test]
fn evolving_keeps_damage_and_ends_conditions() {
    let a = with(with(mon(&["TWM-128"], &["MEE-10"]), "damage", json!(30)), "conditions", json!(["poisoned", "confused"]));
    let mut t = T::sides(json!({"active": a, "hand": ["TWM-129"]}), json!({"active": plain()}));
    t.go("Evolve");
    let k = t.act(0);
    assert_eq!((k.dmg, k.poison, k.rot, k.energy.len()), (30, false, None, 1));
}

#[test]
fn checkup_poison_burn_sleep_and_paralysis() {
    let c = |x: &[&str]| with(mon(&["MEG-104"], &["MEE-16", "MEE-16", "MEE-16"]), "conditions", json!(x));
    let mut t = T::sides(json!({"active": c(&["paralyzed"])}), json!({"active": c(&["poisoned", "burned", "asleep"])}));
    assert!(!t.can("Rapid-Fire") && !t.can("Retreat"));
    t.flips("End turn", &["tails", "heads"]);
    assert_eq!(t.act(0).rot, None);
    let k = t.act(1);
    assert_eq!((k.dmg, k.poison, k.burn, k.rot), (30, true, true, None));
}

#[test]
fn paralysis_lasts_through_the_owners_next_turn() {
    let k = with(mon(&["MEG-104"], &[]), "conditions", json!(["paralyzed"]));
    let mut t = T::sides(json!({"active": plain()}), json!({"active": k, "bench": [plain()]}));
    t.go("End turn");
    assert_eq!(t.act(1).rot, Some(Rot::Paralyzed));
    t.go("End turn");
    assert_eq!(t.act(1).rot, None);
}

#[test]
fn a_knock_out_in_checkup_is_not_during_the_turn() {
    // Flip the Script needs a Knock Out during the opponent's turn.
    let weak = with(with(plain(), "damage", json!(60)), "conditions", json!(["poisoned"]));
    let mut t = T::sides(json!({"active": plain()}), json!({"active": weak, "bench": [mon(&["ASC-142"], &[])]}));
    t.go("End turn");
    assert_eq!((t.prizes(0), t.s.active), (5, 1));
    assert!(!t.can("Fezandipiti ex (Active): Flip"));

    let mut t = T::sides(json!({"active": dragapult()}), json!({"active": plain(), "bench": [mon(&["ASC-142"], &[])]}));
    t.go("Phantom Dive");
    assert!(t.can("Fezandipiti ex (Active): Flip"));
}

#[test]
fn confused_tails_hurts_and_ends_the_turn() {
    let a = with(dragapult(), "conditions", json!(["confused"]));
    let mut t = T::sides(json!({"active": a}), json!({"active": plain()}));
    t.flips("Phantom Dive", &["tails"]);
    assert_eq!((t.act(0).dmg, t.act(1).dmg, t.s.active), (30, 0, 1));
}

#[test]
fn retreat_pays_and_is_once_a_turn() {
    let mut t = T::sides(
        json!({"active": mon(&[DRILBUR], &["MEE-16", "MEE-16", "MEE-10"]), "bench": [mon(&["DRI-10"], &["MEE-16"]), plain()]}),
        json!({"active": plain()}),
    );
    t.go("Retreat").go("Fire Energy").go("Shaymin");
    assert_eq!(t.bench(0, 0).energy.len(), 1);
    assert!(!t.can("Retreat"));
}

#[test]
fn skyliner_castle_balloon_and_gemstone() {
    let s = |bench: serde_json::Value, a: serde_json::Value| T::sides(json!({"active": a, "bench": [bench]}), json!({"active": plain()}));
    let cost = |t: &T| t.s.retreat_cost(db(), 0, t.act(0));
    let kanga = mon(&["MEG-104"], &[]);
    assert_eq!(cost(&s(plain(), kanga.clone())), 3);
    assert_eq!(cost(&s(mon(&["SSP-76"], &[]), kanga.clone())), 0);
    assert_eq!(cost(&s(plain(), with(kanga.clone(), "tools", json!(["ASC-181"])))), 1);
    assert_eq!(cost(&s(plain(), with(kanga, "tools", json!(["SCR-137"])))), 4);
    assert_eq!(cost(&s(plain(), mon(&["JTG-97", "JTG-98"], &[])).stadium("JTG-152", 1)), 0);
}

#[test]
fn tera_on_the_bench_takes_no_damage_but_counters_work() {
    let kyurem = mon(&["SFA-47"], &["MEE-11", "MEE-11", "MEE-16", "MEE-16", "MEE-16"]);
    let mut t = T::sides(
        json!({"active": kyurem}),
        json!({"active": plain(), "bench": [mon(&["TWM-25"], &[]), mon(&["TWM-95"], &[])]}),
    );
    t.go("Trifrost");
    // Three targets and three Pokémon: no choice left. Munkidori and Drilbur are Knocked Out.
    assert_eq!(t.prizes(0), 4);
    assert_eq!((t.act(1).dmg, t.act(0).energy.len()), (0, 0));

    let mut t = T::sides(json!({"active": dragapult()}), json!({"active": mon(&["MEG-104"], &[]), "bench": [mon(&["TWM-25"], &[])]}));
    t.go("Phantom Dive");
    assert_eq!(t.bench(1, 0).dmg, 60);
}

#[test]
fn flower_curtain_protects_only_without_a_rule_box() {
    let arrow = || mon(&["ASC-142"], &[METAL, METAL, METAL]);
    let foe = json!({"active": plain(), "bench": [mon(&["DRI-10"], &[]), mon(&["POR-62"], &[])]});
    let mut t = T::sides(json!({"active": arrow()}), foe.clone());
    t.go("Cruel Arrow").go("Shaymin");
    assert_eq!(t.bench(1, 0).dmg, 0);
    let mut t = T::sides(json!({"active": arrow()}), foe);
    t.go("Cruel Arrow").go("Meowth");
    assert_eq!(t.bench(1, 1).dmg, 100);
}

#[test]
fn cornerstone_stance_and_watchtower() {
    // Mega Kangaskhan ex has an Ability, so it does nothing, until Watchtower takes the Ability away.
    let a = json!({"active": mon(&["MEG-104"], &[METAL, METAL, METAL])});
    let b = json!({"active": mon(&["TWM-112"], &[]), "bench": [plain()]});
    let mut t = T::sides(a.clone(), b.clone());
    t.go("Rapid-Fire");
    assert_eq!(t.act(1).dmg, 0);
    let mut t = T::sides(a, b).stadium("DRI-180", 1);
    assert!(!t.can("Mega Kangaskhan ex (Active): Run Errand"));
    t.flips("Rapid-Fire", &["tails"]);
    assert_eq!(t.act(1).dmg, 200);
}

#[test]
fn spiky_energy_hurts_the_attacker_even_when_knocked_out() {
    let mut t = T::sides(json!({"active": dragapult()}), json!({"active": mon(&["DRI-11"], &["JTG-159"]), "bench": [plain()]}));
    t.go("Phantom Dive");
    assert_eq!((t.act(0).dmg, t.prizes(0)), (20, 5));
}

#[test]
fn dig_prevents_damage_and_effects() {
    let mut t = T::sides(
        json!({"active": mon(&["TEF-128"], &[METAL, METAL])}),
        json!({"active": mon(&["TWM-95"], &["MEE-13", METAL])}),
    );
    t.flips("Dig", &["heads"]).go("Mind Bend");
    assert_eq!((t.act(0).dmg, t.act(0).rot), (0, None));
}

#[test]
fn protect_charge_takes_30_less_for_one_turn() {
    let mut t = T::sides(
        json!({"active": mon(&["BLK-67"], &[METAL, METAL, METAL])}),
        json!({"active": dragapult(), "deck": vec![METAL; 20]}),
    );
    t.go("Protect Charge").go("Jet Headbutt");
    assert_eq!(t.act(0).dmg, 40);
    t.go("End turn").go("Jet Headbutt");
    assert_eq!(t.act(0).dmg, 110);
}

#[test]
fn cant_attack_next_turn() {
    let mut t = T::sides(json!({"active": mon(&["SSP-76"], &["MEE-13", "MEE-13", METAL])}), json!({"active": mon(&["MEG-104"], &[])}));
    t.go("Eon Blade").go("End turn");
    assert!(!t.can("Eon Blade"));
    t.go("End turn").go("End turn");
    assert!(t.can("Eon Blade"));
}

#[test]
fn mega_brave_blocks_only_itself() {
    let mut t = T::sides(json!({"active": mon(&["MEG-76", "MEG-77"], &["MEE-14", "MEE-14"])}), json!({"active": mon(&["MEG-76", "MEG-77"], &[])}));
    t.go("Mega Brave").go("End turn");
    assert!(!t.can("Mega Brave") && t.can("Aura Jab"));
}

#[test]
fn itchy_pollen_locks_items_for_one_turn() {
    let mut t = T::sides(json!({"active": mon(&["ASC-16"], &[])}), json!({"active": dragapult(), "hand": ["POR-71", "MEG-119"]}));
    t.s.players[0].active.as_mut().unwrap().energy.clear();
    t.go("Itchy Pollen");
    assert!(t.can("Play Lillie"));
    assert!(!t.can("Play Crushing"));
}

#[test]
fn lillies_draws_eight_with_six_prizes() {
    for (n, want) in [(6, 8), (5, 6)] {
        let mut t = T::sides(json!({"active": plain(), "hand": ["MEG-119", "TWM-128"], "prizes": n, "deck": vec![METAL; 20]}), json!({"active": plain()}));
        t.go("Play Lillie");
        assert_eq!(t.hand(0).len(), want);
        assert!(!t.can("Play Lillie"));
    }
}

#[test]
fn ultra_ball_discards_two_others_and_may_fail() {
    let mut t = T::sides(
        json!({"active": plain(), "hand": ["MEG-131", METAL, "MEE-10"], "deck": ["TWM-128", METAL, METAL, METAL, METAL, METAL, METAL]}),
        json!({"active": plain()}),
    );
    t.go("Play Ultra Ball").go("Dreepy");
    assert_eq!(t.hand(0), ["Dreepy"]);
    assert_eq!(t.s.players[0].discard.len(), 3);
    let t = T::sides(json!({"active": plain(), "hand": ["MEG-131", METAL]}), json!({"active": plain()}));
    assert!(!t.can("Play Ultra Ball"));
}

#[test]
fn crispin_wants_different_types() {
    let p = |deck: serde_json::Value| T::sides(json!({"active": plain(), "hand": ["SCR-133"], "deck": deck, "prizes": [METAL]}), json!({"active": plain()}));
    let mut t = p(json!(["MEE-10", "MEE-10", "MEE-13"]));
    t.go("Play Crispin").go("Fire").go("Psychic");
    assert_eq!((t.hand(0), t.act(0).energy.len()), (vec!["Fire Energy"], 1));
    // One type only: it goes to the hand.
    let mut t = p(json!(["MEE-10", "MEE-10"]));
    t.go("Play Crispin").go("Fire");
    assert_eq!((t.hand(0), t.act(0).energy.len()), (vec!["Fire Energy"], 0));
}

#[test]
fn risky_ruins_hits_basic_non_darkness_from_any_effect() {
    let mut t = T::sides(
        json!({"active": plain(), "hand": ["TEF-144", "ASC-142"], "deck": ["TWM-128", "ASC-16", METAL, METAL, METAL, METAL, METAL, METAL]}),
        json!({"active": plain()}),
    )
    .stadium("MEG-127", 1);
    t.go("Play Buddy").go("Dreepy").go("Budew").go("Bench Fezandipiti");
    let d: Vec<i32> = t.s.players[0].bench.iter().map(|k| k.dmg).collect();
    assert_eq!(d, [20, 20, 0]);
}

#[test]
fn area_zero_bench_of_eight_and_shrinking() {
    let b = vec![plain(); 5];
    let mut t = T::sides(
        json!({"active": mon(&["TWM-25"], &[]), "bench": b, "hand": [DRILBUR, DRILBUR, "MEG-127"]}),
        json!({"active": plain()}),
    )
    .stadium("SCR-131", 1);
    t.go("Bench Drilbur").go("Bench Drilbur");
    assert_eq!(t.s.players[0].bench.len(), 7);
    t.go("Play Risky Ruins").go("Drilbur").go("Drilbur");
    assert_eq!(t.s.players[0].bench.len(), 5);
    assert!(t.s.pending.is_none());
}

#[test]
fn run_away_draw_can_leave_an_empty_active_spot() {
    let mut t = T::sides(json!({"active": mon(&["TEF-128", "TEF-129"], &[METAL]), "bench": [plain(), mon(&["DRI-10"], &[])]}), json!({"active": plain()}));
    t.go("Dudunsparce (Active): Run Away Draw").go("Shaymin");
    assert_eq!((t.hand(0).len(), t.s.players[0].bench.len(), t.s.active), (3, 1, 0));
}

#[test]
fn adrena_brain_moves_up_to_three() {
    let mut t = T::sides(
        json!({"active": with(dragapult(), "damage", json!(50)), "bench": [mon(&["TWM-95"], &["MEE-15"]), mon(&["TWM-95"], &["MEE-13"])]}),
        json!({"active": plain(), "bench": [plain()]}),
    );
    t.go("Munkidori: Adrena").go("3").go("Drilbur (Active)");
    assert_eq!((t.act(0).dmg, t.act(1).dmg), (20, 30));
    assert!(!t.can("Munkidori: Adrena"), "the other one has no Darkness Energy");
}

#[test]
fn named_abilities_once_a_turn() {
    let k = mon(&["MEG-74"], &[]);
    let mut t = T::sides(json!({"active": mon(&["MEG-75"], &[]), "bench": [k, k], "hand": ["MEE-14", "MEE-14"]}), json!({"active": plain()}));
    t.go("Lunatone: Lunar Cycle");
    assert!(!t.can("Lunatone: Lunar Cycle"));
}

#[test]
fn metal_maker_attaches_what_it_finds() {
    let mut t = T::sides(
        json!({"active": mon(&["TEF-113", "TEF-114"], &[]), "bench": [plain()], "deck": [METAL, "TWM-128", METAL, "TWM-129", "TWM-130", "TWM-130", "TWM-130", "TWM-130", "TWM-130", "TWM-130", "TWM-130"]}),
        json!({"active": plain()}),
    );
    t.go("Metang (Active): Metal Maker").go("Drilbur").go("Done");
    assert_eq!((t.bench(0, 0).energy.len(), t.act(0).energy.len()), (1, 0));
    let d: Vec<&str> = t.s.players[0].deck.iter().rev().take(3).map(|&i| t.name(i)).collect();
    assert!(d.contains(&"Metal Energy") && d.contains(&"Dreepy") && d.contains(&"Drakloak"));
}

#[test]
fn codebreaking_puts_two_cards_on_top() {
    let mut t = T::sides(
        json!({"active": plain(), "hand": ["TEF-145"], "deck": ["TWM-128", METAL, METAL, "TWM-129", METAL, METAL, METAL, METAL]}),
        json!({"active": plain()}),
    );
    t.go("Play Cipher").go("Dreepy").go("Drakloak").go("Drakloak");
    let d = &t.s.players[0].deck;
    assert_eq!((t.name(d[0]), t.name(d[1])), ("Drakloak", "Dreepy"));
}

#[test]
fn slowking_copies_metallic_hammer() {
    // Official answer: +150 even without Metal Energy.
    let mut t = T::sides(
        json!({"active": mon(&["SCR-57", "SCR-58"], &["MEE-13", "MEE-13"]), "deck": ["CRI-61", METAL, METAL]}),
        json!({"active": mon(&["MEG-104"], &[]), "bench": [plain()]}),
    );
    t.go("Seek Inspiration").go("Metallic Hammer").go("Yes");
    assert_eq!(t.prizes(0), 3);
}

#[test]
fn slowking_finds_a_rule_box() {
    let mut t = T::sides(
        json!({"active": mon(&["SCR-57", "SCR-58"], &["MEE-13", "MEE-13"]), "deck": ["MEG-104", METAL, METAL]}),
        json!({"active": plain()}),
    );
    t.go("Seek Inspiration");
    assert_eq!((t.act(1).dmg, t.s.active), (0, 1));
}

#[test]
fn boomerang_energy_comes_back() {
    let mut t = T::sides(
        json!({"active": mon(&["SCR-57", "SCR-58"], &["MEE-13", "TWM-166"]), "deck": ["SFA-47", METAL, METAL]}),
        json!({"active": mon(&["MEG-104"], &[])}),
    );
    t.go("Seek Inspiration");
    assert_eq!(t.act(1).dmg, 110);
    let e = &t.act(0).energy;
    assert_eq!((e.len(), t.name(e[0])), (1, "Boomerang Energy"));
}

#[test]
fn plasma_bane_makes_trifrost_cheap() {
    let a = json!({"active": mon(&["SFA-47"], &[METAL])});
    assert!(!T::sides(a.clone(), json!({"active": plain()})).can("Trifrost"));
    assert!(T::sides(a, json!({"active": plain(), "discard": ["SFA-57"]})).can("Trifrost"));
}

#[test]
fn telepathic_energy_searches_only_on_psychic_with_space() {
    let side = |bench: Vec<serde_json::Value>| {
        json!({"active": mon(&["SCR-57"], &[]), "bench": bench, "hand": ["POR-88"], "deck": ["SCR-57", "SSP-76", METAL, METAL, METAL, METAL, METAL, METAL]})
    };
    let mut t = T::sides(side(vec![plain()]), json!({"active": plain()}));
    t.go("Attach Telepathic Psychic Energy to Slowpoke").go("Slowpoke").go("Latias");
    assert_eq!(t.s.players[0].bench.len(), 3);
    let mut t = T::sides(side(vec![plain()]), json!({"active": plain()}));
    t.go("Attach Telepathic Psychic Energy to Drilbur");
    assert!(t.s.pending.is_none());
    let mut t = T::sides(side(vec![plain(); 5]), json!({"active": plain()}));
    t.go("Attach Telepathic Psychic Energy to Slowpoke");
    assert!(t.s.pending.is_none() && !t.ev.iter().any(|e| e.e == "shuffle"));
}

#[test]
fn growing_grass_stacks_and_hp_loss_knocks_out() {
    let k = mon(&["DRI-11", "DRI-12"], &["POR-86", "POR-86", "POR-86"]);
    let t = T::sides(json!({"active": k}), json!({"active": plain()}));
    assert_eq!(t.s.max_hp(db(), t.act(0)), 210);
    // Playing Gravity Mountain can Knock Out a damaged Stage 2 Pokémon at once.
    let mut t = T::sides(
        json!({"active": plain(), "hand": ["SSP-177"]}),
        json!({"active": with(dragapult(), "damage", json!(300)), "bench": [plain()]}),
    );
    t.go("Play Gravity Mountain");
    assert_eq!((t.prizes(0), t.s.active), (4, 0));
}

#[test]
fn lillies_pearl_saves_a_prize_from_attacks_only() {
    let c = with(with(mon(&["JTG-56"], &[]), "tools", json!(["JTG-151"])), "damage", json!(170));
    let foe = json!({"active": c, "bench": [plain()]});
    let mut t = T::sides(json!({"active": dragapult()}), foe.clone());
    t.go("Jet Headbutt");
    assert_eq!(t.prizes(0), 5);
    let mut t = T::sides(json!({"active": with(mon(&["TWM-95"], &["MEE-15"]), "damage", json!(30))}), foe);
    t.go("Munkidori (Active): Adrena").go("2").go("Lillie");
    assert_eq!(t.prizes(0), 4);
}

#[test]
fn festival_grounds_cures_and_protects() {
    let k = with(mon(&["MEG-104"], &[METAL]), "conditions", json!(["asleep"]));
    let mut t = T::sides(json!({"active": plain(), "hand": ["TWM-149"]}), json!({"active": k}));
    t.go("Play Festival");
    assert_eq!(t.act(1).rot, None);
}

#[test]
fn last_ditch_catch_only_from_the_hand() {
    let mut t = T::sides(
        json!({"active": plain(), "hand": ["POR-62", "POR-62"], "deck": ["MEG-114", METAL, METAL, METAL, METAL, METAL, METAL]}),
        json!({"active": plain()}),
    );
    t.go("Bench Meowth").go("Yes").go("Boss");
    assert_eq!(t.hand(0), ["Meowth ex", "Boss's Orders"]);
    t.go("Bench Meowth");
    assert!(t.s.pending.is_none());
}

#[test]
fn excited_dive_needs_a_colorless_mega() {
    let s = |a: &str| T::sides(json!({"active": mon(&[a], &[]), "hand": ["DLR-88"]}), json!({"active": plain()}));
    assert!(!s("POR-62").can("Talonflame"));
    let mut t = s("MEG-104");
    t.go("Talonflame ex: Excited Dive");
    assert_eq!(t.s.players[0].bench.len(), 1);
}

#[test]
fn rapid_vernier_switches_and_moves_energy() {
    let mut t = T::sides(json!({"active": mon(&["TWM-25"], &["MEE-9", "MEE-9"]), "hand": ["TEF-25"]}), json!({"active": plain()}));
    t.go("Bench Iron Leaves").go("Yes").go("Grass").go("Grass");
    assert_eq!((t.name(t.act(0).top()), t.act(0).energy.len()), ("Iron Leaves ex", 2));
}

#[test]
fn boss_then_bounce_back() {
    let mut t = T::sides(
        json!({"active": mon(&["TEF-113", "TEF-114", "CRI-61"], &[METAL]), "hand": ["MEG-114"]}),
        json!({"active": plain(), "bench": [mon(&["MEG-104"], &[]), mon(&["DRI-10"], &[])]}),
    );
    t.go("Play Boss").go("Mega Kangaskhan").go("Bounce Back");
    assert_eq!(t.s.to_act(), Some(1));
    t.go("Shaymin");
    assert_eq!(t.name(t.act(1).top()), "Shaymin");
}

#[test]
fn bellowing_thunder_counts_discards() {
    let mut t = T::sides(
        json!({"active": mon(&["TEF-123"], &["MEE-12", "MEE-14"]), "bench": [mon(&["TWM-25"], &["MEE-9"])]}),
        json!({"active": mon(&["MEG-104"], &[])}),
    );
    t.go("Bellowing").go("Lightning").go("Fighting").go("Grass");
    assert_eq!(t.act(1).dmg, 210);
}

#[test]
fn lumiose_city_ends_the_turn() {
    let mut t = T::sides(
        json!({"active": plain(), "deck": ["DRI-11", METAL, METAL, METAL, METAL, METAL, METAL]}),
        json!({"active": plain()}),
    )
    .stadium("POR-77", 1);
    t.go("Use Lumiose").go("Dwebble");
    assert_eq!((t.s.active, t.s.players[0].bench.len()), (1, 1));
}

#[test]
fn sonic_ripper_shuffles_its_energy_and_hits_the_bench() {
    let mut t = T::sides(
        json!({"active": mon(&["POR-55"], &[METAL, METAL, METAL]), "deck": ["TWM-128"]}),
        json!({"active": plain(), "bench": [mon(&["ASC-142"], &[]), plain()]}),
    );
    t.go("Sonic Ripper").go("Fezandipiti");
    assert_eq!((t.prizes(0), t.act(0).energy.len(), t.s.players[0].deck.len()), (4, 0, 4));
}

#[test]
fn cursed_blast_costs_its_own_knock_out() {
    let mut t = T::sides(
        json!({"active": plain(), "bench": [mon(&["SFA-18", "SFA-19", "SFA-20"], &[])]}),
        json!({"active": mon(&["ASC-142"], &[]), "bench": [with(mon(&["POR-62"], &[]), "damage", json!(40))]}),
    );
    t.go("Dusknoir: Cursed Blast").go("Meowth");
    assert_eq!((t.prizes(0), t.prizes(1), t.s.active), (4, 5, 0));
}
