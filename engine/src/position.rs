//! Saved states, positions written by hand, and hiding what a player can't know.
use crate::cards::{CardDb, CardId};

use crate::rng::Rng;
use crate::state::*;
use serde::{Deserialize, Serialize};

pub const VERSION: u32 = 1;

#[derive(Serialize, Deserialize)]
struct Snapshot {
    version: u32,
    /// Card key of each iid.
    cards: Vec<String>,
    state: State,
}

pub fn save(db: &CardDb, s: &State) -> String {
    let cards = s.cards.iter().map(|&c| db.get(c).key.clone()).collect();
    serde_json::to_string(&Snapshot { version: VERSION, cards, state: s.clone() }).expect("state serialises")
}

pub fn load(db: &CardDb, text: &str) -> Result<State, String> {
    let snap: Snapshot = serde_json::from_str(text).map_err(|e| e.to_string())?;
    if snap.version != VERSION {
        return Err(format!("saved with version {}, this engine reads {VERSION}", snap.version));
    }
    let cards: Vec<CardId> = snap.cards.iter().map(|k| db.id(k)).collect::<Result<_, _>>()?;
    let mut s = snap.state;
    if let Some(p) = s.pending.as_mut() {
        p.base.cards = cards.clone();
        check(db, &p.base)?;
        if p.choice.options.is_empty() {
            return Err("the open choice has no options".into());
        }
    }
    s.cards = cards;
    check(db, &s)?;
    Ok(s)
}

/// Every card in exactly one place, on the right side, and Pokémon where Pokémon belong.
/// Cards out of every zone are fine only while an action is being resolved.
pub fn check(db: &CardDb, s: &State) -> Result<(), String> {
    let n = s.cards.len();
    if n > 128 || s.split as usize > n || s.active > 1 {
        return Err("broken state".into());
    }
    let mut seen = vec![false; n];
    let mut put = |i: Iid, p: Option<u8>| {
        if i as usize >= n || std::mem::replace(&mut seen[i as usize], true) {
            return Err(format!("card {i} is missing or in two places"));
        }
        if p.is_some_and(|p| s.owner(i) != p) {
            return Err(format!("card {i} is on the wrong side"));
        }
        Ok(())
    };
    for p in 0..2u8 {
        let pl = s.pl(p);
        for &i in pl.hand.iter().chain(&pl.deck).chain(&pl.prizes).chain(&pl.discard) {
            put(i, Some(p))?;
        }
        for k in pl.pokes() {
            if k.cards.is_empty() {
                return Err("a Pokémon without cards".into());
            }
            for i in k.all_cards() {
                put(i, Some(p))?;
            }
            if k.cards.iter().any(|&i| !s.def(db, i).is_pokemon()) {
                return Err("a card in play is not a Pokémon".into());
            }
        }
        if s.phase == Phase::Main && s.pending.is_none() && pl.active.is_none() {
            return Err("a player has no Active Pokémon".into());
        }
    }
    s.stadium.iter().try_for_each(|x| put(x.0, None))?;
    s.resolving.iter().try_for_each(|&i| put(i, None))?;
    let all = seen.iter().all(|&x| x);
    if !all && s.pending.is_none() {
        return Err("a card is in no zone".into());
    }
    Ok(())
}

// ---- positions written by hand --------------------------------------------------------

#[derive(Deserialize)]
#[serde(untagged)]
enum DeckSpec {
    Id(String),
    Keys(Vec<String>),
}
impl Default for DeckSpec {
    fn default() -> Self {
        DeckSpec::Keys(vec![])
    }
}

#[derive(Deserialize)]
#[serde(untagged)]
enum PrizeSpec {
    N(usize),
    Keys(Vec<String>),
}
impl Default for PrizeSpec {
    fn default() -> Self {
        PrizeSpec::N(6)
    }
}

#[derive(Deserialize, Default)]
#[serde(default, deny_unknown_fields)]
struct PokeSpec {
    cards: Vec<String>,
    energy: Vec<String>,
    tools: Vec<String>,
    damage: i32,
    conditions: Vec<String>,
    /// Came into play or evolved this turn.
    new: bool,
}

#[derive(Deserialize, Default)]
#[serde(default, deny_unknown_fields, rename_all = "camelCase")]
struct SideSpec {
    hand: Vec<String>,
    deck: DeckSpec,
    prizes: PrizeSpec,
    discard: Vec<String>,
    active: Option<PokeSpec>,
    bench: Vec<PokeSpec>,
    supporter_used: bool,
    energy_used: bool,
    retreated: bool,
    /// One of this player's Pokémon was Knocked Out during the last turn.
    lost_pokemon_last_turn: bool,
}

#[derive(Deserialize)]
struct StadiumSpec {
    card: String,
    #[serde(default)]
    owner: u8,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct PositionSpec {
    #[serde(default = "turn3")]
    turn: u16,
    #[serde(default)]
    active: u8,
    #[serde(default)]
    first: Option<u8>,
    #[serde(default)]
    seed: String,
    #[serde(default)]
    stadium: Option<StadiumSpec>,
    players: [SideSpec; 2],
}
fn turn3() -> u16 {
    3
}

pub fn from_position(db: &CardDb, text: &str) -> Result<State, String> {
    let spec: PositionSpec = serde_json::from_str(text).map_err(|e| e.to_string())?;
    if spec.active > 1 || spec.turn == 0 || spec.stadium.as_ref().is_some_and(|x| x.owner > 1) {
        return Err("active and owner are 0 or 1, turn starts at 1".into());
    }
    let seed = if spec.seed.is_empty() { 1 } else { spec.seed.parse().map_err(|_| "seed must be a whole number")? };
    let mut rng = Rng::new(seed);
    let mut cards: Vec<CardId> = vec![];
    let mut players: [Player; 2] = Default::default();
    let mut split = 0;
    let mut stadium = None;
    for (p, side) in spec.players.iter().enumerate() {
        let start = cards.len();
        if p == 1 {
            split = start as u8;
        }
        let deal = |cards: &mut Vec<CardId>, keys: &[String]| -> Result<Vec<Iid>, String> {
            keys.iter()
                .map(|k| {
                    cards.push(db.id(k)?);
                    if cards.len() > 128 {
                        return Err("too many cards".to_string());
                    }
                    Ok((cards.len() - 1) as Iid)
                })
                .collect()
        };
        let pl = &mut players[p];
        let poke = |cards: &mut Vec<CardId>, k: &PokeSpec| -> Result<Poke, String> {
            let c = deal(cards, &k.cards)?;
            if c.is_empty() {
                return Err("a Pokémon in play needs at least one card".into());
            }
            let mut o = Poke::new(c[0], if k.new { spec.turn } else { spec.turn.saturating_sub(1) });
            o.cards = c;
            o.energy = deal(cards, &k.energy)?;
            o.tools = deal(cards, &k.tools)?;
            if o.energy.iter().any(|&i| db.get(cards[i as usize]).kind != crate::cards::Kind::Energy) {
                return Err("energy holds a card that is not an Energy".into());
            }
            if o.tools.iter().any(|&i| db.get(cards[i as usize]).kind != crate::cards::Kind::Tool) {
                return Err("tools holds a card that is not a Pokémon Tool".into());
            }
            o.dmg = k.damage / 10 * 10;
            for c in &k.conditions {
                match c.to_lowercase().as_str() {
                    "poisoned" => o.poison = true,
                    "burned" => o.burn = true,
                    "asleep" => o.rot = Some(Rot::Asleep),
                    "paralyzed" => o.rot = Some(Rot::Paralyzed),
                    "confused" => o.rot = Some(Rot::Confused),
                    x => return Err(format!("unknown condition {x}")),
                }
            }
            Ok(o)
        };
        let Some(a) = &side.active else { return Err("each player needs an Active Pokémon".into()) };
        pl.active = Some(poke(&mut cards, a)?);
        for k in &side.bench {
            pl.bench.push(poke(&mut cards, k)?);
        }
        pl.hand = deal(&mut cards, &side.hand)?;
        pl.discard = deal(&mut cards, &side.discard)?;
        if let Some(x) = spec.stadium.as_ref().filter(|x| x.owner as usize == p) {
            stadium = Some((deal(&mut cards, std::slice::from_ref(&x.card))?[0], p as u8));
        }
        if let PrizeSpec::Keys(k) = &side.prizes {
            pl.prizes = deal(&mut cards, k)?;
        }
        match &side.deck {
            DeckSpec::Keys(k) => pl.deck = deal(&mut cards, k)?,
            DeckSpec::Id(id) => {
                let mut left = db.deck(id)?;
                for c in &cards[start..] {
                    // Cards that are not in the list are simply extra.
                    if let Some(i) = left.iter().position(|x| x == c) {
                        left.swap_remove(i);
                    }
                }
                if cards.len() + left.len() > 128 {
                    return Err("too many cards".into());
                }
                let from = cards.len() as u8;
                cards.extend(left);
                pl.deck = (from..cards.len() as u8).collect();
                rng.shuffle(&mut pl.deck);
            }
        }
        if let PrizeSpec::N(n) = side.prizes {
            if n == 0 || n > 6 || pl.deck.len() < n {
                return Err("prizes must be 1 to 6, and the deck must have enough cards to deal them".into());
            }
            pl.prizes = pl.deck.split_off(pl.deck.len() - n);
        }
        pl.supporter = side.supporter_used;
        pl.energy = side.energy_used;
        pl.retreated = side.retreated;
        if side.lost_pokemon_last_turn {
            pl.ko_turn = spec.turn - 1;
        }
    }
    let first = spec.first.unwrap_or(if spec.turn % 2 == 1 { spec.active } else { opp(spec.active) });
    let mut s = State {
        cards,
        split,
        known: [0; 2],
        players,
        turn: spec.turn,
        active: spec.active,
        first: Some(first),
        phase: Phase::Main,
        result: None,
        stadium,
        resolving: None,
        rng,
        pending: None,
    };
    for p in 0..2u8 {
        for k in s.pl(p).pokes() {
            if k.dmg >= s.max_hp(db, k) {
                return Err(format!("{} has more damage than HP", s.pdef(db, k).name));
            }
        }
        if s.pl(p).bench.len() > s.bench_max(db, p) {
            return Err("too many Benched Pokémon".into());
        }
    }
    check(db, &s)?;
    let shown = [0, 1].map(|p| {
        let pl: &Player = &s.players[p];
        let open = pl.pokes().flat_map(|k| k.all_cards()).chain(pl.discard.iter().copied()).chain(s.stadium.iter().map(|x| x.0));
        (open.fold(0u128, |m, i| m | 1 << i), pl.hand.iter().fold(0u128, |m, i| m | 1 << i))
    });
    s.known = [0, 1].map(|p: usize| shown[0].0 | shown[1].0 | shown[p].1);
    Ok(s)
}

// ---- what a player can't know -----------------------------------------------------------

/// A copy in which everything `viewer` can't know is dealt again at random: the
/// opponent's hand, deck and Prize cards, and the viewer's own deck order and Prize
/// cards. Assumes the viewer knows the opponent's deck list.
pub fn determinize(s: &State, viewer: u8, seed: u64) -> State {
    let mut out = s.clone();
    let mut rng = Rng::new(seed);
    // An open choice runs its action again from `base`, so every card seen since then has
    // to stay the same card, even if it has been shuffled into a deck again (Run Away Draw).
    let fixed = s.known[viewer as usize] | s.pending.as_ref().map_or(0, |p| p.seen[0] | p.seen[1]);
    let hidden = |v: &[Iid]| v.iter().copied().filter(|&i| fixed >> i & 1 == 0).collect::<Vec<_>>();
    let me = s.pl(viewer);
    let op = s.pl(opp(viewer));
    let mut groups = vec![];
    if me.knows_prizes {
        groups.push(hidden(&me.deck));
        groups.push(hidden(&me.prizes));
    } else {
        let mut g = hidden(&me.deck);
        g.extend(hidden(&me.prizes));
        groups.push(g);
    }
    let mut g = hidden(&op.hand);
    g.extend(hidden(&op.deck));
    g.extend(hidden(&op.prizes));
    groups.push(g);
    for g in groups {
        let mut c: Vec<CardId> = g.iter().map(|&i| s.cards[i as usize]).collect();
        rng.shuffle(&mut c);
        for (&i, c) in g.iter().zip(c) {
            out.cards[i as usize] = c;
        }
    }
    out.rng = Rng::new(rng.next_u64());
    if let Some(p) = out.pending.as_mut() {
        p.base.cards.clone_from(&out.cards);
    }
    out
}

