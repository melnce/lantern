#![allow(dead_code)]
use lantern_engine::{apply, ctx::Event, legal_actions, position, state::*, view, CardDb};
use serde_json::{json, Value};
use std::sync::OnceLock;

pub fn db() -> &'static CardDb {
    static DB: OnceLock<CardDb> = OnceLock::new();
    DB.get_or_init(CardDb::bundled)
}

pub struct T {
    pub s: State,
    pub ev: Vec<Event>,
}

/// A Pokémon in play: cards bottom first, then Energy.
pub fn mon(cards: &[&str], energy: &[&str]) -> Value {
    json!({"cards": cards, "energy": energy})
}
pub fn with(mut m: Value, k: &str, v: Value) -> Value {
    m[k] = v;
    m
}

impl T {
    pub fn new(v: Value) -> T {
        T { s: position::from_position(db(), &v.to_string()).unwrap(), ev: vec![] }
    }
    /// Player 0 to move on turn 5. Decks are ten Metal Energy unless given.
    pub fn sides(mut a: Value, mut b: Value) -> T {
        for x in [&mut a, &mut b] {
            if x.get("deck").is_none() {
                x["deck"] = json!(vec!["MEE-16"; 16]);
            }
            if x.get("prizes").is_none() {
                x["prizes"] = json!(vec!["MEE-16"; 6]);
            }
        }
        T::new(json!({"turn": 5, "players": [a, b]}))
    }
    pub fn stadium(mut self, key: &str, owner: u8) -> T {
        self.s.cards.push(db().id(key).unwrap());
        assert_eq!(owner, 1, "added cards belong to player 1");
        self.s.stadium = Some((self.s.cards.len() as u8 - 1, owner));
        self
    }
    pub fn labels(&self) -> Vec<String> {
        legal_actions(db(), &self.s).iter().map(|a| view::label(db(), &self.s, a)).collect()
    }
    pub fn can(&self, l: &str) -> bool {
        self.labels().iter().any(|x| x.starts_with(l))
    }
    /// Take the first legal action whose label starts with this.
    pub fn go(&mut self, l: &str) -> &mut T {
        let i = self.labels().iter().position(|x| x.starts_with(l)).unwrap_or_else(|| panic!("no '{l}' in {:?}", self.labels()));
        let a = legal_actions(db(), &self.s)[i];
        self.ev.extend(apply(db(), &mut self.s, a).unwrap());
        position::check(db(), &self.s).unwrap();
        self
    }
    /// Force the next coin flips by trying seeds.
    pub fn flips(&mut self, l: &str, want: &[&str]) -> &mut T {
        for seed in 0..10_000 {
            let mut t = T { s: self.s.clone(), ev: vec![] };
            t.s.rng = lantern_engine::rng::Rng::new(seed);
            t.go(l);
            let got: Vec<String> = t.ev.iter().filter(|e| e.e == "coin").filter_map(|e| e.text.clone()).collect();
            if got.len() >= want.len() && got.iter().zip(want).all(|(a, b)| a == b) {
                self.s = t.s;
                self.ev.extend(t.ev);
                return self;
            }
        }
        panic!("no seed gives {want:?}")
    }
    pub fn act(&self, p: usize) -> &Poke {
        self.s.players[p].active.as_ref().unwrap()
    }
    pub fn bench(&self, p: usize, i: usize) -> &Poke {
        &self.s.players[p].bench[i]
    }
    pub fn name(&self, i: Iid) -> &str {
        &self.s.def(db(), i).name
    }
    pub fn hand(&self, p: usize) -> Vec<&str> {
        self.s.players[p].hand.iter().map(|&i| self.name(i)).collect()
    }
    /// Attack damage dealt to player 1 so far.
    pub fn damage(&self) -> i32 {
        self.ev.iter().filter(|e| e.e == "damage" && e.p == Some(1)).filter_map(|e| e.n).sum()
    }
    /// Damage of the last attack that did any.
    pub fn act_dmg_event(&self) -> i32 {
        self.ev.iter().rev().find(|e| e.e == "damage").and_then(|e| e.n).unwrap_or(0)
    }
    pub fn prizes(&self, p: usize) -> usize {
        self.s.players[p].prizes.len()
    }
}
