//! Positions with a line to play and the expected result, from `data/rules-checks.json`.
mod common;
use common::*;
use serde_json::Value;

/// The steps of a check, as starts of action labels.
fn steps(line: &str) -> Vec<&'static str> {
    match line {
        "Kieran: +30 damage" => vec!["Play Kieran", "30 more"],
        "Night Joker copying Rampaging Thunder" => vec!["Night Joker", "Rampaging Thunder"],
        "Night Joker copying Shred" => vec!["Night Joker", "Shred"],
        "Phantom Dive, all 6 counters on Riolu" => vec!["Phantom Dive", "Riolu", "Riolu", "Riolu", "Riolu", "Riolu", "Riolu"],
        "Phantom Dive, counters aimed at Dwebble" => vec!["Phantom Dive"],
        "Black Belt's Training" => vec!["Play Black Belt's Training"],
        "Premium Power Pro" => vec!["Play Premium Power Pro"],
        "Mega Brave" => vec!["Mega Brave"],
        "Aura Jab" => vec!["Aura Jab"],
        "Maximum Drilling" => vec!["Maximum Drilling"],
        "Cosmic Beam" => vec!["Cosmic Beam"],
        "Full Moon Rondo" => vec!["Full Moon Rondo"],
        x => panic!("no steps for {x}"),
    }
}

#[test]
fn rules_checks() {
    let all: Vec<Value> = serde_json::from_str(include_str!("data/rules-checks.json")).unwrap();
    let mut skipped = vec![];
    for c in &all {
        let id = c["id"].as_str().unwrap();
        // Cards the engine does not have yet.
        if c["position"].to_string().split('"').any(|k| k.contains('-') && k[..3].chars().all(|c| c.is_ascii_uppercase()) && db().id(k).is_err()) {
            skipped.push(id);
            continue;
        }
        let mut t = T::new(c["position"].clone());
        let (foe, before) = (t.act(1).uid(), t.prizes(0));
        for l in c["line"].as_array().unwrap() {
            for s in steps(l.as_str().unwrap()) {
                t.go(s);
            }
        }
        let e = &c["expect"];
        assert_eq!(t.damage(foe) as i64, e["damage"].as_i64().unwrap(), "{id}: damage");
        assert_eq!((before - t.prizes(0)) as i64, e["prizesTaken"].as_i64().unwrap(), "{id}: prizes");
        let ko: Vec<String> = t.ev.iter().filter(|e| e.e == "ko").map(|e| db().get(e.card.unwrap()).key.clone()).collect();
        assert_eq!(serde_json::json!(ko), e["knockedOut"], "{id}: Knock Outs");
        if let Some(w) = e["winner"].as_u64() {
            assert_eq!(t.s.result.unwrap().winner, Some(w as u8), "{id}: winner");
        }
        for (k, d) in e["benchDamage"].as_object().into_iter().flatten() {
            let b = t.s.players[1].bench.iter().find(|b| db().id(k).unwrap() == t.s.cards[b.uid() as usize]).unwrap();
            assert_eq!(b.dmg as i64, d.as_i64().unwrap(), "{id}: {k}");
        }
    }
    assert_eq!(skipped, ["puzzle-dragapult-win", "puzzle-zoroark-win"]);
}
