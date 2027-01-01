//! Whole games: saving, hiding, replaying.
mod common;
use common::*;
use lantern_engine::{apply, bot, legal_actions, new_game, position, rng::Rng, state::*, view, GameOptions};

fn play(seed: u64, a: usize, b: usize, mut each: impl FnMut(&State)) -> State {
    let d = |i: usize| db().deck(&db().decks[i].id).unwrap();
    let (mut s, _) = new_game(db(), seed, &d(a), &d(b), GameOptions::default()).unwrap();
    let mut rng = Rng::new(seed);
    // Random and sensible moves mixed, to reach odd positions as well as real ones.
    while s.phase != Phase::Over {
        each(&s);
        let p = if rng.below(3) == 0 { bot::Policy::Random } else { bot::Policy::Rules };
        let (act, _) = bot::choose(db(), &s, p, &mut rng).unwrap();
        apply(db(), &mut s, act).unwrap();
        position::check(db(), &s).unwrap();
        for p in 0..2 {
            let n = (0..s.cards.len()).filter(|&i| s.owner(i as u8) == p).count();
            assert_eq!(n, 60);
        }
    }
    each(&s);
    s
}

#[test]
fn a_saved_game_goes_on_exactly_the_same() {
    for g in 0..34u64 {
        play(g, g as usize % db().decks.len(), (g as usize + 8) % db().decks.len(), |s| {
            let t = position::load(db(), &position::save(db(), s)).unwrap();
            assert_eq!(s, &t);
            if let Some(&a) = legal_actions(db(), s).last() {
                let (mut x, mut y) = (s.clone(), t);
                apply(db(), &mut x, a).unwrap();
                apply(db(), &mut y, a).unwrap();
                assert_eq!(x, y);
            }
        });
    }
}

#[test]
fn a_dealt_world_looks_the_same_to_the_viewer() {
    for g in 0..34u64 {
        let mut n = 0;
        play(100 + g, g as usize % db().decks.len(), (g as usize + 5) % db().decks.len(), |s| {
            n += 1;
            for p in 0..2u8 {
                let w = position::determinize(s, p, n);
                let pokes_face_down = s.phase == Phase::Setup;
                let (a, b) = (view::view(db(), s, Some(p)), view::view(db(), &w, Some(p)));
                if !pokes_face_down {
                    assert_eq!(a, b);
                }
                // Same cards on each side.
                for q in 0..2u8 {
                    let ids = |s: &State| {
                        let mut v: Vec<_> = (0..s.cards.len()).filter(|&i| s.owner(i as u8) == q).map(|i| s.cards[i]).collect();
                        v.sort();
                        v
                    };
                    assert_eq!(ids(s), ids(&w));
                }
                // The player to act has the same moves, and each of them still works.
                if s.to_act() == Some(p) && !pokes_face_down {
                    let l = legal_actions(db(), s);
                    assert_eq!(l, legal_actions(db(), &w));
                    for a in l {
                        apply(db(), &mut w.clone(), a).unwrap();
                    }
                }
            }
        });
    }
}

#[test]
fn the_opponents_hand_is_hidden() {
    let d = db().deck("03-dragapult").unwrap();
    let (s, _) = new_game(db(), 3, &d, &d, GameOptions { first: Some(0) }).unwrap();
    let v = view::view(db(), &s, Some(0));
    assert!(v["players"][1]["hand"].as_array().unwrap().iter().all(|c| c["key"].is_null()));
    assert!(v["players"][0]["hand"].as_array().unwrap().iter().all(|c| c["key"].is_string()));
    assert!(v["players"][0]["deck"].as_array().unwrap().iter().all(|c| c["key"].is_null()));
}

#[test]
fn an_illegal_action_changes_nothing() {
    let d = db().deck("01-mega-lucario").unwrap();
    let (mut s, _) = new_game(db(), 3, &d, &d, GameOptions { first: Some(0) }).unwrap();
    let before = s.clone();
    assert!(apply(db(), &mut s, Action::Attack { n: 0 }).is_err());
    assert_eq!(s, before);
}

#[test]
fn deck_lists_can_be_pasted() {
    let text = "Pokémon: 4\n4 Dreepy TWM 128\n\nTrainer: 0\nEnergy: 56\n56 Basic Psychic Energy SVE 5\nTotal Cards: 60\n";
    assert_eq!(db().deck(text).unwrap().len(), 60);
    assert!(db().deck("4 Dreepy TWM 128").unwrap_err().contains("60 cards"));
    assert!(db().deck("1 Pikachu XYZ 1").unwrap_err().contains("Pikachu"));
}

#[test]
fn a_dealt_world_keeps_the_cards_an_open_choice_started_from() {
    use serde_json::json;
    let deck: Vec<&str> = ["TWM-128", "MEG-119", "MEE-16", "TWM-130"].repeat(5);
    let mut t = T::sides(
        json!({"active": mon(&["TEF-128", "TEF-129"], &[]), "bench": [mon(&["TWM-95"], &[]), mon(&["DRI-10"], &[])], "deck": deck}),
        json!({"active": mon(&["PBL-46"], &[])}),
    );
    t.go("Dudunsparce (Active): Run Away Draw");
    let mut u = T::sides(
        json!({"active": mon(&["PBL-46"], &[]), "hand": ["TEF-145"], "deck": deck}),
        json!({"active": mon(&["PBL-46"], &[])}),
    );
    u.go("Play Ciphermaniac").go("Dreepy").go("Dragapult");
    assert_eq!(u.s.pending.as_ref().unwrap().choice.kind, Ask::Order);
    for (t, seed) in [&t, &u].into_iter().flat_map(|t| (0..200).map(move |n| (t, n))) {
        for a in legal_actions(db(), &t.s) {
            let mut w = position::determinize(&t.s, 0, seed);
            apply(db(), &mut w, a).unwrap();
            assert!(w.pending.is_none());
        }
    }
}

/// The search bot deals many worlds from every kind of position, so it finds what the others miss.
#[test]
fn the_search_bot_never_gets_stuck() {
    for g in 0..42u64 {
        let n = db().decks.len() as u64;
        let d = |i: u64| db().deck(&db().decks[i as usize].id).unwrap();
        let (mut s, _) = new_game(db(), 900 + g, &d(g % n), &d((g * 5 + 3) % n), GameOptions::default()).unwrap();
        let mut rng = Rng::new(g);
        while let Some((a, _)) = bot::choose(db(), &s, bot::Policy::Search { worlds: 1 }, &mut rng) {
            apply(db(), &mut s, a).unwrap();
        }
        assert!(s.result.is_some());
    }
}

/// A pasted list may name another printing of a card.
#[test]
fn other_printings_are_found() {
    let text = "4 Tatsugiri SVP 118\n4 Budew PRE 4\n52 Grass Energy MEE 9";
    let d = db().deck(text).unwrap();
    assert_eq!(db().get(d[0]).key, "TWM-131");
}
