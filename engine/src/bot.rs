//! Three untrained bots. `rules` scores moves by simple card-game sense, with a correction per
//! card from `cards/bot-habits.json`. `search` plays each legal move in several possible worlds,
//! lets `rules` finish that turn and the opponent's reply, and takes the move with the best
//! average position. `plan` does the same for whole turns: it grows a tree of its own decisions,
//! and `rules` plays on for three more turns.
use crate::cards::{Ab, Atk, CardDb, CardDef, Kind, Tr, Ty};
use crate::ctx::apply_fast;
use crate::legal::legal_actions;
use crate::position::determinize;
use crate::rng::Rng;
use crate::state::*;

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Policy {
    Random,
    Rules,
    /// Worlds per move in the first pass; the best moves get three times more.
    Search { worlds: usize },
    /// Plans the whole turn with a tree of `plays` simulated continuations.
    Plan { plays: usize, c: f32, temp: f32, turns: u16 },
}

pub const POLICIES: [(&str, &str, &str, Policy); 5] = [
    ("random", "Random", "Any legal move. For testing.", Policy::Random),
    ("rules", "Quick", "Instant moves from simple rules of thumb.", Policy::Rules),
    ("search", "Normal", "Tries every move and looks one turn ahead.", Policy::Search { worlds: 6 }),
    ("search-strong", "Strong", "Plans its whole turn and looks three turns further.", Policy::Plan { plays: 200, c: 0.25, temp: 15.0, turns: 3 }),
    ("expert", "Expert", "Like Strong with five times more tries.", Policy::Plan { plays: 1000, c: 0.25, temp: 15.0, turns: 3 }),
];

/// A bot by id. "search:N" sets the number of worlds.
pub fn policy(id: &str) -> Option<Policy> {
    if let Some(n) = id.strip_prefix("search:") {
        return n.parse().ok().filter(|n| *n > 0).map(|worlds| Policy::Search { worlds });
    }
    if let Some(x) = id.strip_prefix("plan:") {
        let f: Vec<f32> = x.split(':').filter_map(|n| n.parse().ok()).collect();
        let g = |i: usize, d: f32| f.get(i).copied().unwrap_or(d);
        return Some(Policy::Plan { plays: g(0, 200.0) as usize, c: g(1, 0.25), temp: g(2, 15.0), turns: g(3, 3.0) as u16 });
    }
    POLICIES.iter().find(|p| p.0 == id).map(|p| p.3)
}

/// The move and, for `search`, its estimated value (0 to 1, higher is better).
pub fn choose(db: &CardDb, s: &State, policy: Policy, rng: &mut Rng) -> Option<(Action, Option<f32>)> {
    let acts = legal_actions(db, s);
    if acts.len() < 2 {
        return acts.first().map(|&a| (a, None));
    }
    match policy {
        Policy::Random => Some((acts[rng.below(acts.len())], None)),
        Policy::Rules => Some((rules(db, s, &acts, 0, rng), None)),
        Policy::Plan { plays, c, temp, turns } => Some(plan(db, s, &acts, plays, c, temp, turns, rng)),
        Policy::Search { worlds } => Some(search(db, s, &acts, worlds, rng)),
    }
}

// ---- search ---------------------------------------------------------------------------

fn search(db: &CardDb, s: &State, acts: &[Action], worlds: usize, rng: &mut Rng) -> (Action, Option<f32>) {
    let me = s.to_act().unwrap();
    if s.phase == Phase::Setup {
        return (rules(db, s, acts, 0, rng), None);
    }
    let mut sum = vec![0f32; acts.len()];
    let mut n = vec![0f32; acts.len()];
    let mut live: Vec<usize> = (0..acts.len()).collect();
    for (pass, count) in [(0, worlds), (1, 3 * worlds)] {
        for _ in 0..count {
            let w = determinize(s, me, rng.next_u64());
            let seed = rng.next_u64();
            for &i in &live {
                let mut t = w.clone();
                apply_fast(db, &mut t, acts[i]);
                // To the end of the opponent's turn.
                let until = if t.active == me || t.turn > s.turn { s.turn + 2 } else { s.turn + 1 };
                sum[i] += playout(db, t, me, until, &mut Rng::new(seed));
                n[i] += 1.0;
            }
        }
        live.sort_by(|&a, &b| (sum[b] / n[b]).total_cmp(&(sum[a] / n[a])));
        if pass == 0 {
            live.truncate(5);
        }
    }
    let score = |i: usize| sum[i] / n[i] - if endless(db, s, acts[i]) { 0.02 } else { 0.0 };
    let i = live.iter().rev().copied().max_by(|&a, &b| score(a).total_cmp(&score(b))).unwrap();
    (acts[i], Some(sum[i] / n[i]))
}

// ---- plan: a tree over the decisions of this turn ------------------------------------------

#[derive(Default)]
struct Node {
    /// What the action means, its visits, how often it was possible, its total value, and the next node.
    kids: Vec<Kid>,
}

struct Kid {
    key: u64,
    n: f32,
    seen: f32,
    sum: f32,
    next: usize,
}

/// The same for the same decision in two dealt worlds, where one card can have another iid.
fn meaning(s: &State, a: Action) -> u64 {
    let card = |i: Iid| s.cards[i as usize] as u64;
    let k = |t: u64, x: u64, y: u64| t << 40 | x << 16 | y;
    match a {
        Action::Play { card: c } => k(1, card(c), 0),
        Action::Attach { card: c, to } => k(2, card(c), to as u64),
        Action::Evolve { card: c, to } => k(3, card(c), to as u64),
        Action::Ability { of } => k(4, of as u64, 0),
        Action::HandAbility { card: c } => k(5, card(c), 0),
        Action::Stadium => k(6, 0, 0),
        Action::Retreat => k(7, 0, 0),
        Action::Attack { n } => k(8, n as u64, 0),
        Action::End => k(9, 0, 0),
        Action::Done => k(10, 0, 0),
        Action::Setup { .. } => k(11, 0, 0),
        Action::Choose { i } => match &s.pending.as_ref().unwrap().choice.options[i as usize] {
            Opt::Card { iid } => k(12, card(*iid), 0),
            Opt::Pokemon { uid } => k(13, *uid as u64, 0),
            Opt::Energy { iid, uid } => k(14, card(*iid), *uid as u64),
            Opt::Attack { card: c, n } => k(15, card(*c), *n as u64),
            Opt::Text { .. } => k(16, i as u64, 0),
        },
    }
}

/// How promising `rules` finds each move, adding up to 1.
fn priors(db: &CardDb, s: &State, acts: &[Action], temp: f32) -> Vec<f32> {
    let p = s.active;
    let v: Vec<f32> = acts
        .iter()
        .map(|&a| match (&s.pending, a) {
            (Some(x), _) => answer(db, s, x, a),
            (None, Action::Attack { n }) => {
                let k = s.pl(p).active.as_ref().unwrap();
                let (c, n) = s.attacks(db, p, k)[n as usize];
                20.0 + 0.1 * worth(db, s, p, Some(k), db.get(c), n as usize).min(300) as f32
            }
            _ => main_move(db, s, a),
        })
        .collect();
    let top = v.iter().copied().fold(f32::MIN, f32::max);
    let e: Vec<f32> = v.iter().map(|x| ((x - top) / temp).max(-4.0).exp()).collect();
    let sum: f32 = e.iter().sum();
    e.iter().map(|x| x / sum).collect()
}

#[allow(clippy::too_many_arguments)]
fn plan(db: &CardDb, s: &State, acts: &[Action], plays: usize, c: f32, temp: f32, turns: u16, rng: &mut Rng) -> (Action, Option<f32>) {
    let me = s.to_act().unwrap();
    if s.phase == Phase::Setup {
        return (rules(db, s, acts, 0, rng), None);
    }
    let mut tree = vec![Node::default()];
    for _ in 0..plays {
        let mut t = determinize(s, me, rng.next_u64());
        let (mut at, mut path) = (0, Vec::<(usize, usize)>::new());
        // Down the tree, as long as it is this player's turn or choice.
        for _ in 0..60 {
            if t.phase == Phase::Over || t.turn != s.turn {
                break;
            }
            let legal = legal_actions(db, &t);
            if t.to_act() != Some(me) {
                let a = rules(db, &t, &legal, 0, rng);
                apply_fast(db, &mut t, a);
                continue;
            }
            if legal.len() == 1 {
                apply_fast(db, &mut t, legal[0]);
                continue;
            }
            let pr = priors(db, &t, &legal, temp);
            let mut best = (f32::MIN, 0, 0);
            let parent = path.last().map_or(0.5, |&(n, k)| tree[n].kids[k].sum / tree[n].kids[k].n.max(1.0));
            for (i, &a) in legal.iter().enumerate() {
                let key = meaning(&t, a);
                let j = tree[at].kids.iter().position(|k| k.key == key).unwrap_or_else(|| {
                    tree[at].kids.push(Kid { key, n: 0.0, seen: 0.0, sum: 0.0, next: 0 });
                    tree[at].kids.len() - 1
                });
                let k = &mut tree[at].kids[j];
                k.seen += 1.0;
                let q = if k.n > 0.0 { k.sum / k.n } else { parent - 0.05 };
                let v = q + c * pr[i] * k.seen.sqrt() / (1.0 + k.n);
                if v > best.0 {
                    best = (v, i, j);
                }
            }
            let (_, i, j) = best;
            path.push((at, j));
            apply_fast(db, &mut t, legal[i]);
            let fresh = tree[at].kids[j].n == 0.0;
            if fresh {
                break;
            }
            if tree[at].kids[j].next == 0 {
                tree.push(Node::default());
                tree[at].kids[j].next = tree.len() - 1;
            }
            at = tree[at].kids[j].next;
        }
        let v = playout(db, t, me, if s.active == me { s.turn + 1 + turns } else { s.turn + turns }, rng);
        for (n, k) in path {
            let k = &mut tree[n].kids[k];
            k.n += 1.0;
            k.sum += v;
        }
    }
    let of = |a: Action| tree[0].kids.iter().find(|k| k.key == meaning(s, a)).map_or((0.0, 0.0), |k| (k.n, k.sum / k.n.max(1.0)));
    let most = |with_free: bool| {
        let it = acts.iter().copied().filter(|&a| with_free || !endless(db, s, a));
        it.max_by(|&a, &b| of(a).partial_cmp(&of(b)).unwrap())
    };
    let (a, b) = (most(true).unwrap(), most(false));
    let a = b.filter(|&b| of(a).1 < of(b).1 + 0.02).unwrap_or(a);
    (a, Some(of(a).1).filter(|_| of(a).0 > 0.0))
}

/// Solar Transfer can be used without end, so it has to gain something.
fn endless(db: &CardDb, s: &State, a: Action) -> bool {
    matches!(a, Action::Ability { of } if s.poke(of).is_some_and(|k| s.ab(db, k) == Some(Ab::SolarTransfer)))
}

/// Play on with `rules` until turn `until`, then judge the position.
fn playout(db: &CardDb, mut s: State, me: u8, until: u16, rng: &mut Rng) -> f32 {
    for _ in 0..600 {
        if s.phase == Phase::Over || s.turn >= until {
            break;
        }
        let acts = legal_actions(db, &s);
        let a = if acts.len() == 1 { acts[0] } else { rules(db, &s, &acts, 10, rng) };
        apply_fast(db, &mut s, a);
    }
    value(db, &s, me)
}

/// Estimated chance to win, 0 to 1. Weights that were fitted to who won in self-play judged
/// strangers' games better but played worse than these, so they are set by hand.
pub fn value(db: &CardDb, s: &State, me: u8) -> f32 {
    if let Some(r) = s.result {
        return match r.winner {
            Some(w) if w == me => 1.0,
            Some(_) => 0.0,
            None => 0.5,
        };
    }
    let side = |p: u8| {
        let pl = s.pl(p);
        let mut v = match pl.prizes.len() {
            0..=6 => [400.0, 300.0, 222.0, 160.0, 104.0, 50.0, 0.0][pl.prizes.len()],
            _ => 0.0,
        };
        let mut boards: Vec<f32> = pl
            .pokes()
            .map(|k| {
                let d = s.pdef(db, k);
                let left = 1.0 - k.dmg as f32 / s.max_hp(db, k).max(10) as f32;
                let mut b = 8.0 + 9.0 * d.stage as f32 + if d.ab.is_some() { 6.0 } else { 0.0 };
                b += 0.16 * ready(db, s, p, k) as f32 + 5.0 * k.energy.len().min(4) as f32;
                // Damage is worth as much as the Prize cards it brings closer.
                b * (0.5 + 0.5 * left) - 26.0 * d.prizes() as f32 * (1.0 - left)
            })
            .collect();
        boards.sort_by(|a, b| b.total_cmp(a));
        v += boards.iter().enumerate().map(|(i, b)| if i < 4 { *b } else { b * 0.4 }).sum::<f32>();
        v += 5.0 * (pl.hand.len().min(7) as f32) + pl.hand.len().saturating_sub(7) as f32;
        if pl.deck.len() < 6 {
            v -= 12.0 * (6 - pl.deck.len()) as f32;
        }
        if let Some(a) = &pl.active {
            if a.rot.is_some() || a.poison {
                v -= 8.0;
            }
        }
        v
    };
    1.0 / (1.0 + (-(side(me) - side(opp(me))) / 110.0).exp())
}

// ---- judging cards and attacks ----------------------------------------------------------

fn sneaks(db: &CardDb, s: &State, p: u8) -> usize {
    s.count(db, &s.pl(p).discard, |c| c.ab == Some(Ab::HideNSneak))
}

/// Rough damage of an attack, for planning.
fn worth(db: &CardDb, s: &State, p: u8, k: Option<&Poke>, d: &CardDef, n: usize) -> i32 {
    let a = &d.attacks[n];
    let o = s.pl(opp(p));
    match a.fx {
        Some(Atk::PhantomDive) => 260,
        Some(Atk::CruelArrow) => 110,
        Some(Atk::NightJoker) => s
            .pl(p)
            .bench
            .iter()
            .filter(|b| s.pdef(db, b).of("N's "))
            .flat_map(|b| s.pdef(db, b).attacks.iter())
            .map(|x| x.damage)
            .max()
            .unwrap_or(0),
        Some(Atk::ThunderRaid) => if o.bench.iter().any(|b| s.pdef(db, b).ex) { 230 } else { 0 },
        Some(Atk::Trifrost) => 110 * o.pokes().count().min(3) as i32,
        Some(Atk::SonicRipper) => 220,
        Some(Atk::SeekInspiration) => 140,
        Some(Atk::TenaciousTail) => 60 * o.pokes().filter(|b| s.pdef(db, b).ex).count() as i32,
        Some(Atk::BellowingThunder) => {
            70 * s.pl(p).pokes().flat_map(|x| &x.energy).filter(|&&e| s.def(db, e).is_basic_energy()).count() as i32
        }
        Some(Atk::CoordinatedThrowing) => 20 * s.pl(p).pokes().filter(|x| s.pdef(db, x).stage == 0).count() as i32,
        Some(Atk::IrritatedOutburst) => 60 * (6 - o.prizes.len().min(6)) as i32,
        Some(Atk::FullMoonRondo) => 20 + 20 * (o.bench.len() + s.pl(p).bench.len()) as i32,
        Some(Atk::MyriadLeafShower) => {
            30 + 30 * (k.map_or(0, |k| k.energy.len()) + o.active.as_ref().map_or(0, |k| k.energy.len())) as i32
        }
        Some(Atk::RapidFireCombo) => 250,
        Some(Atk::MaximumDrilling) => if k.is_some_and(|k| k.energy.len() >= 5) { 330 } else { 200 },
        Some(Atk::MetallicHammer) => 300,
        Some(Atk::CosmicBeam) => if s.pl(p).bench.iter().any(|b| s.pdef(db, b).name == "Lunatone") { 70 } else { 0 },
        Some(Atk::AuraJab) => 130 + 20 * s.count(db, &s.pl(p).discard, |c| c.is_energy_of(Ty::Fighting)).min(3) as i32,
        Some(Atk::PowerfulRage) => 2 * k.map_or(0, |k| k.dmg),
        Some(Atk::SyrupStorm) => 30 + 30 * s.pl(p).pokes().map(|x| x.energy.len()).sum::<usize>() as i32,
        Some(Atk::RocketFeathers) => 60 * s.count(db, &s.pl(p).hand, |c| c.kind == Kind::Supporter && c.of("Team Rocket")) as i32,
        Some(Atk::ResentfulRefrain) => 50 * o.hand.len() as i32,
        Some(Atk::StormEmerald) => 50 * s.pl(p).pokes().map(|x| s.energy_of(db, x, bit(Ty::Fire) | bit(Ty::Lightning))).sum::<i32>().max(1),
        Some(Atk::RCommand) => 20 * s.count(db, &s.pl(p).discard, |c| c.kind == Kind::Supporter && c.of("Team Rocket")) as i32,
        Some(Atk::BuddyBlast) => 40 + 60 * s.count(db, &s.pl(p).discard, |c| c.tr == Some(Tr::EthansAdventure)) as i32,
        Some(Atk::DarkFrost) => 120,
        Some(Atk::PowerfulHand) => 20 * s.pl(p).hand.len() as i32,
        Some(Atk::VengefulAnchor) => if sneaks(db, s, p) >= 4 { 170 } else { 30 },
        Some(Atk::MatchaSpin) => if sneaks(db, s, p) >= 6 { 40 * o.pokes().count() as i32 } else { 0 },
        Some(Atk::HungryJaws) => if k.is_some_and(|k| k.dmg > 0) { 270 } else { 120 },
        Some(Atk::GaleThrust) => {
            let here = k.is_some_and(|k| k.moved != s.turn && s.pl(p).active.as_ref().is_some_and(|a| a.uid() == k.uid()));
            if here { 60 } else { 230 }
        }
        Some(Atk::JewelBreaker) => if o.active.as_ref().is_some_and(|f| s.pdef(db, f).tera) { 330 } else { 100 },
        Some(Atk::DoTheWave) => 20 * s.pl(p).bench.len() as i32 * if s.stadium_is(db, Tr::FestivalGrounds) { 2 } else { 1 },
        Some(Atk::RapidDraw) => if s.stadium_is(db, Tr::FestivalGrounds) { 130 } else { 65 },
        Some(Atk::MirageBarrage) => 120 * o.pokes().count().min(2) as i32,
        Some(Atk::RagingCurse) => s.pl(p).bench.iter().filter(|b| s.pdef(db, b).of("Cynthia's ")).map(|b| b.dmg).sum(),
        Some(Atk::Psychic) => 10 + 30 * o.active.as_ref().map_or(0, |f| s.energy_n(db, f)),
        Some(Atk::Deceit | Atk::TraverseTime | Atk::SummoningJutsu | Atk::FindAFriend | Atk::Growl | Atk::Hacking) => 40,
        Some(Atk::Collect | Atk::Filch | Atk::FurtiveDrop) => 15,
        Some(Atk::Kaleidowaltz | Atk::WishGranter) => 45,
        Some(Atk::DoubleDraw) => 30,
        Some(Atk::OrichalcumFang) => if s.turn > 1 && s.pl(p).ko_damage + 1 == s.turn { 170 } else { 50 },
        Some(Atk::EarForce) => 20 + 80 * o.active.as_ref().map_or(0, |f| s.energy_n(db, f)),
        Some(Atk::ExplosionY) => 280,
        Some(Atk::SurpriseAttack) => 15,
        Some(Atk::NinjaSpinner) => 200,
        Some(Atk::RumblingBees) => 110 * s.pl(p).pokes().filter(|x| s.pdef(db, x).name.starts_with("Beedrill")).count().max(1) as i32,
        Some(Atk::RocketRush) => 30 * s.rockets(db, p),
        Some(Atk::StrikeTheSleeper) => 2 * o.bench.iter().map(|f| f.dmg).max().unwrap_or(0),
        Some(Atk::OilSalvo) => 120,
        Some(Atk::ErasureBall) => 160 + 60 * s.pl(p).bench.iter().map(|x| x.energy.len()).sum::<usize>().min(2) as i32,
        Some(Atk::RocketMirror) => s.pl(p).bench.iter().filter(|x| s.pdef(db, x).of("Team Rocket's ")).map(|x| x.dmg).max().unwrap_or(0),
        Some(Atk::GemstoneMimicry) => match o.active.as_ref().map(|f| s.pdef(db, f)) {
            Some(f) if f.tera => f.attacks.iter().map(|a| a.damage).max().unwrap_or(0),
            _ => 0,
        },
        Some(Atk::TerminalPeriod) => if o.active.as_ref().is_some_and(|f| f.dmg == 60) { 999 } else { 0 },
        Some(Atk::InfernoX) => 90 * s.pl(p).pokes().flat_map(|x| &x.energy).filter(|&&e| s.def(db, e).is_type(Ty::Fire)).count() as i32,
        Some(Atk::FightingWings) => if o.active.as_ref().is_some_and(|f| s.pdef(db, f).ex) { 110 } else { 20 },
        Some(Atk::MadBite) => 100 + 3 * o.active.as_ref().map_or(0, |f| f.dmg),
        Some(Atk::AssaultLanding) => if s.stadium.is_some() { 70 } else { 0 },
        Some(Atk::TwinShotels) => 50 * o.pokes().count().min(2) as i32,
        Some(Atk::ItchyPollen) => 45,
        Some(Atk::CallForFamily | Atk::Ascension | Atk::BouncyCharge) => 40,
        Some(Atk::DestinedFight) => 150,
        _ => a.damage,
    }
}

/// Best attack this Pokémon can pay for now (ignoring that it may be on the Bench).
fn ready(db: &CardDb, s: &State, p: u8, k: &Poke) -> i32 {
    s.attacks(db, p, k)
        .into_iter()
        .map(|(c, n)| (db.get(c), n as usize))
        .filter(|&(d, n)| s.shortage(db, k, &s.attack_cost(db, p, k, d, n), None) == 0)
        .map(|(d, n)| worth(db, s, p, Some(k), d, n))
        .max()
        .unwrap_or(0)
}

/// How much one more Energy card (None: any) helps this Pokémon or what it evolves into.
fn helps(db: &CardDb, s: &State, p: u8, k: &Poke, t: Option<Units>) -> f32 {
    let own = s.pdef(db, k);
    let mut best = 0f32;
    let mut look = |d: &CardDef, k: &Poke, weight: f32| {
        for n in 0..d.attacks.len() {
            let cost = s.attack_cost(db, p, k, d, n);
            let before = s.shortage(db, k, &cost, None);
            let after = match t {
                Some(t) => s.shortage(db, k, &cost, Some(t)),
                None => (before - 1).max(0),
            };
            if after < before {
                let v = worth(db, s, p, Some(k), d, n) as f32 / (1.0 + after as f32);
                best = best.max(v * weight);
            }
        }
    };
    look(own, k, 1.0);
    if own.stage < 2 {
        for d in &db.cards {
            let Some(from) = d.evolves_from.as_deref() else { continue };
            let mine = || s.cards.iter().enumerate().any(|(i, &c)| s.owner(i as u8) == p && db.get(c).key == d.key);
            if from == own.name && mine() {
                look(d, k, 0.8);
            }
            if own.stage == 0 && d.candy_from.as_ref() == Some(&own.name) && mine() {
                look(d, k, 0.6);
            }
        }
    }
    if own.ab == Some(Ab::AdrenaBrain) && t.is_some_and(|u| u.mask & bit(Ty::Darkness) != 0) && s.energy_of(db, k, bit(Ty::Darkness)) == 0 {
        best = best.max(70.0);
    }
    if s.find(k.uid()).is_some_and(|f| f.1) {
        best *= 1.25;
    }
    best
}

/// How much the player wants this card in hand.
fn want(db: &CardDb, s: &State, p: u8, i: Iid) -> f32 {
    plain_want(db, s, p, i) + db.habits[s.cards[i as usize] as usize][2]
}

fn plain_want(db: &CardDb, s: &State, p: u8, i: Iid) -> f32 {
    let d = s.def(db, i);
    let pl = s.pl(p);
    let copies = pl.hand.iter().filter(|&&j| j != i && s.cards[j as usize] == s.cards[i as usize]).count() as f32;
    let v = match d.kind {
        Kind::Pokemon if d.stage > 0 => {
            let from = d.evolves_from.as_deref().unwrap_or("");
            if pl.pokes().any(|k| s.pdef(db, k).name == from) {
                90.0 + 5.0 * d.stage as f32
            } else if pl.hand.iter().any(|&j| s.def(db, j).name == from) {
                55.0
            } else {
                25.0
            }
        }
        Kind::Pokemon => {
            let same = pl.pokes().filter(|k| s.def(db, k.uid()).name == d.name).count();
            let base = if d.ab.is_some() { 55.0 } else { 45.0 } + if d.ex { 8.0 } else { 0.0 };
            if s.bench_space(db, p) == 0 { 10.0 } else { base + 14.0 - 18.0 * same as f32 + if pl.bench.is_empty() { 30.0 } else { 0.0 } }
        }
        Kind::Energy => {
            let h = pl.pokes().map(|k| helps(db, s, p, k, Some(s.units(db, k, i)))).fold(0.0, f32::max);
            let have = pl.hand.iter().any(|&j| j != i && s.is_kind(db, j, Kind::Energy));
            (20.0 + h * 0.25).min(75.0) - if have { 25.0 } else { 0.0 }
        }
        Kind::Supporter => {
            let have = pl.hand.iter().any(|&j| j != i && s.is_kind(db, j, Kind::Supporter));
            match d.tr {
                Some(Tr::Lillies) => 72.0 - if have { 25.0 } else { 0.0 } - 3.0 * pl.hand.len() as f32,
                Some(Tr::Boss) => if pl.active.as_ref().is_some_and(|k| ready(db, s, p, k) > 100) { 60.0 } else { 30.0 },
                _ => if have { 30.0 } else { 50.0 },
            }
        }
        Kind::Item => 48.0,
        Kind::Tool => 32.0,
        Kind::Stadium => 30.0,
    };
    v - 14.0 * copies
}

/// What any Energy or attack plan makes of this Pokémon.
fn h_any(db: &CardDb, s: &State, p: u8, k: &Poke) -> f32 {
    (ready(db, s, p, k) as f32).max(helps(db, s, p, k, None))
}

fn left(db: &CardDb, s: &State, k: &Poke) -> i32 {
    s.max_hp(db, k) - k.dmg
}

/// Damage the Active Pokémon would do to `t`, with Weakness and Resistance.
fn reach(db: &CardDb, s: &State, p: u8, t: &Poke) -> i32 {
    let Some(a) = &s.pl(p).active else { return 0 };
    if s.attack_blocked(a) {
        return 0;
    }
    let d = s.pdef(db, a);
    let mut r = ready(db, s, p, a);
    if s.weakness(db, opp(p), t).is_some_and(|w| d.is_type(w)) {
        r *= 2;
    }
    if s.pdef(db, t).resistance.is_some_and(|w| d.is_type(w)) {
        r -= 30;
    }
    r
}

// ---- rules of thumb ---------------------------------------------------------------------

fn rules(db: &CardDb, s: &State, acts: &[Action], noise: usize, rng: &mut Rng) -> Action {
    let mut best = (f32::MIN, acts[0]);
    let mut attacks = vec![];
    for &a in acts {
        if let Action::Attack { .. } = a {
            attacks.push(a);
            continue;
        }
        let mut v = match &s.pending {
            Some(x) => answer(db, s, x, a),
            None => main_move(db, s, a),
        };
        if noise > 0 {
            v += rng.below(noise * 10) as f32 / 10.0;
        }
        if v > best.0 {
            best = (v, a);
        }
    }
    if best.0 > 25.0 || attacks.is_empty() {
        return best.1;
    }
    if attacks.len() == 1 {
        return attacks[0];
    }
    // Try each attack once and compare the results.
    let p = s.active;
    attacks
        .into_iter()
        .map(|a| {
            let mut t = s.clone();
            apply_fast(db, &mut t, a);
            while t.pending.is_some() && t.turn == s.turn {
                let l = legal_actions(db, &t);
                let b = rules(db, &t, &l, 0, rng);
                apply_fast(db, &mut t, b);
            }
            (value(db, &t, p), a)
        })
        .max_by(|a, b| a.0.total_cmp(&b.0))
        .unwrap()
        .1
}

/// Above 25: do it before attacking. Below 0: rather end the turn.
fn main_move(db: &CardDb, s: &State, a: Action) -> f32 {
    let h = |i: Iid, n: usize| db.habits[s.cards[i as usize] as usize][n];
    let habit = match a {
        Action::Play { card } | Action::Attach { card, .. } | Action::Evolve { card, .. } => h(card, 0),
        Action::HandAbility { card } => h(card, 1),
        Action::Ability { of } => h(s.poke(of).unwrap().top(), 1),
        Action::Stadium => s.stadium.map_or(0.0, |x| h(x.0, 1)),
        _ => 0.0,
    };
    plain_move(db, s, a) + habit
}

fn plain_move(db: &CardDb, s: &State, a: Action) -> f32 {
    let p = s.active;
    let (me, op) = (s.pl(p), s.pl(opp(p)));
    let low_deck = me.deck.len() < 8;
    let draws = |v: f32| if low_deck { -5.0 } else { v };
    let active = me.active.as_ref().unwrap();
    match a {
        Action::End => 0.0,
        Action::Evolve { card, .. } => 90.0 + s.def(db, card).stage as f32,
        Action::Attach { card, to } => {
            let d = s.def(db, card);
            let k = s.poke(to).unwrap();
            if d.kind == Kind::Energy {
                let h = helps(db, s, p, k, Some(s.units(db, k, card)));
                match d.tr {
                    // Gone at the end of the turn: only for an attack right now.
                    Some(Tr::Ignition) if to != active.uid() || s.attack_blocked(k) || ready(db, s, p, k) > 0 => return -2.0,
                    Some(Tr::Enriching) => return if low_deck { -2.0 } else { 62.0 + h / 12.0 },
                    _ => {}
                }
                if h > 0.0 { 62.0 + (h / 12.0).min(24.0) } else { 3.0 }
            } else {
                let on = if to == active.uid() { 6.0 } else { 0.0 };
                match d.tr {
                    Some(Tr::LilliesPearl) => if s.pdef(db, k).of("Lillie's ") { 50.0 } else { -1.0 },
                    Some(Tr::PowerWeight) => if s.pdef(db, k).of("Cynthia's ") { 42.0 + on + 6.0 * s.pdef(db, k).stage as f32 } else { -1.0 },
                    Some(Tr::BraveBangle) => if s.pdef(db, k).ex { -1.0 } else { 20.0 + on + (h_any(db, s, p, k) / 5.0).min(25.0) },
                    Some(Tr::LuckyHelmet) => 41.0 + on,
                    Some(Tr::CounterGain) => if me.prizes.len() > op.prizes.len() { 44.0 + on } else { 3.0 },
                    Some(Tr::HerosCape) => 40.0 + on + 8.0 * s.pdef(db, k).prizes() as f32 + k.energy.len() as f32 * 3.0,
                    Some(Tr::BindingMochi) => if ready(db, s, p, k) > 0 { 50.0 + on } else { 10.0 },
                    _ => 40.0 + on,
                }
            }
        }
        Action::Ability { of } => match s.ab(db, s.poke(of).unwrap()) {
            Some(Ab::Teleporter) => if me.bench.iter().any(|k| ready(db, s, p, k) > 0) { 36.0 } else { -2.0 },
            Some(Ab::ChampionsCall | Ab::BondedByTheJourney | Ab::BoomBoomGroove) => draws(85.0),
            Some(Ab::SinisterSurge | Ab::GoldenFlame | Ab::ChargingUp | Ab::StoneArms) => 84.0,
            Some(Ab::ExcitedTurbo | Ab::MortalShuriken) => 78.0,
            Some(Ab::FanCall) => 92.0,
            Some(Ab::SolarTransfer) => {
                let rest = me.bench.iter().any(|k| k.energy.iter().any(|&e| s.def(db, e).is_energy_of(Ty::Grass)));
                let grass = Units { mask: bit(Ty::Grass), n: 1 };
                if rest && !s.attack_blocked(active) && helps(db, s, p, active, Some(grass)) > 100.0 { 50.0 } else { -12.0 }
            }
            Some(Ab::RunAwayDraw) => if of == active.uid() && me.bench.is_empty() { -50.0 } else { draws(50.0) },
            Some(Ab::SubjugatingChains) => {
                let dark = me.bench.iter().filter(|k| s.pdef(db, k).is_type(Ty::Darkness)).map(|k| ready(db, s, p, k)).max().unwrap_or(0);
                if dark > ready(db, s, p, active) + 30 { 40.0 } else { -2.0 }
            }
            Some(Ab::Trade) => if me.hand.len() > 1 { draws(66.0) } else { draws(30.0) },
            Some(Ab::AdrenaBrain) => 60.0,
            Some(Ab::MetallicSignal) => 88.0,
            Some(Ab::MetalMaker) => draws(87.0),
            Some(Ab::ReconDirective) => draws(86.0),
            Some(Ab::TealDance | Ab::RipeningCharge) => 84.0,
            // Costs a Prize card, so only the search bot finds the good moments.
            Some(Ab::CursedBlast) => -2.0,
            _ => draws(70.0),
        },
        Action::HandAbility { .. } => 80.0,
        Action::Stadium => match s.stadium.and_then(|x| s.def(db, x.0).tr) {
            Some(Tr::SpikemuthGym | Tr::GrandTree) => 83.0,
            Some(Tr::SurfingBeach) => {
                let best = me.bench.iter().filter(|k| s.pdef(db, k).is_type(Ty::Water)).map(|k| ready(db, s, p, k)).max().unwrap_or(0);
                if best > ready(db, s, p, active) + 20 { 40.0 } else { -2.0 }
            }
            Some(Tr::Factory) => draws(70.0),
            Some(Tr::Lumiose) if s.attack_blocked(active) || ready(db, s, p, active) == 0 => 2.0,
            _ => -1.0,
        },
        Action::Retreat => {
            let now = if s.attack_blocked(active) { 0 } else { ready(db, s, p, active) };
            let other = me.bench.iter().map(|k| if s.attack_blocked(k) { 0 } else { ready(db, s, p, k) }).max().unwrap_or(0);
            let cost = s.retreat_cost(db, p, active);
            if other > now + 40 * cost + 20 { 35.0 } else { -3.0 }
        }
        Action::Play { card } => {
            let d = s.def(db, card);
            if d.is_pokemon() {
                let same = me.pokes().filter(|k| s.def(db, k.uid()).name == d.name).count();
                let sup = me.hand.iter().any(|&i| s.is_kind(db, i, Kind::Supporter));
                return match d.ab {
                    Some(Ab::LastDitchCatch) => if !sup && !me.supporter && s.turn > 1 { 64.0 } else if me.bench.is_empty() { 30.0 } else { -2.0 },
                    Some(Ab::RapidVernier) => if ready(db, s, p, active) < 100 && me.pokes().map(|k| k.energy.len()).sum::<usize>() >= 3 { 40.0 } else { -2.0 },
                    Some(Ab::FlipTheScript) => if me.bench.len() < 4 { 40.0 } else { -2.0 },
                    _ if me.bench.len() < 2 => 82.0,
                    _ if me.bench.len() < 4 && same < 2 => 76.0 - 10.0 * same as f32,
                    _ if s.bench_space(db, p) > 1 && same == 0 => 45.0,
                    _ => -2.0,
                };
            }
            let can_hit = !s.attack_blocked(active) && ready(db, s, p, active) > 0;
            let foe = op.active.as_ref();
            match d.tr.unwrap() {
                Tr::Poffin => if me.bench.len() < 4 { 85.0 } else { -2.0 },
                Tr::PreciousTrolley => if me.bench.len() < 4 { 84.0 } else { -2.0 },
                Tr::PokePad => 79.0,
                Tr::FightingGong => 78.0,
                Tr::UltraBall => if me.hand.len() > 3 { 72.0 } else { 20.0 },
                Tr::Pokegear => if me.supporter { -2.0 } else { 74.0 },
                Tr::CrushingHammer => 73.0,
                Tr::NsPpUp | Tr::WondrousPatch | Tr::GlassTrumpet => 80.0,
                Tr::SecretBox => if me.hand.len() > 5 { 58.0 } else { 10.0 },
                Tr::NightStretcher => 44.0,
                Tr::RareCandy => 91.0,
                Tr::BugCatchingSet | Tr::DuskBall | Tr::AdventureLantern => 77.0,
                Tr::TeraOrb | Tr::MegaSignal => 76.0,
                Tr::EnergySearch | Tr::EnergyRetrieval => 64.0,
                Tr::Firebreather => 56.0,
                Tr::Tarragon | Tr::Hassel => 53.0,
                Tr::Morty => draws(40.0 + 5.0 * op.bench.len() as f32),
                Tr::Lucian => draws(58.0 - 4.0 * (me.hand.len() as f32 - 3.0)),
                Tr::PrimeCatcher => {
                    let n = op.bench.iter().filter(|k| reach(db, s, p, k) >= left(db, s, k)).map(|k| s.pdef(db, k).prizes()).max().unwrap_or(0);
                    if n > 1 && me.bench.is_empty() { 54.0 } else { -2.0 }
                }
                Tr::Transceiver | Tr::RotoStick => if me.supporter { 12.0 } else { 75.0 },
                Tr::MiracleHeadset => 43.0,
                Tr::ToolScrapper => if op.pokes().any(|k| !k.tools.is_empty()) { 40.0 } else { -2.0 },
                Tr::Blowtorch => if op.pokes().any(|k| !k.tools.is_empty()) { 38.0 } else { -2.0 },
                Tr::RedeemableTicket | Tr::ScoopUpCyclone => -2.0,
                Tr::Dawn | Tr::Proton | Tr::EthansAdventure => 60.0,
                Tr::Salvatore => 52.0,
                Tr::Explorer => draws(54.0),
                Tr::Gwynn => draws(57.0),
                Tr::LanasAid => 46.0,
                Tr::Ariana | Tr::Iris => draws(62.0 - 3.0 * me.hand.len() as f32 + if d.tr == Some(Tr::Ariana) { 9.0 } else { 0.0 }),
                Tr::Archer => draws(60.0),
                Tr::Giovanni => {
                    let hit = me.bench.iter().filter(|k| s.pdef(db, k).of("Team Rocket's ")).map(|k| ready(db, s, p, k)).max().unwrap_or(0);
                    if hit > 0 && hit >= ready(db, s, p, active) { 45.0 } else { -2.0 }
                }
                Tr::AZ => {
                    let other = me.bench.iter().map(|k| ready(db, s, p, k)).max().unwrap_or(0);
                    if other > ready(db, s, p, active) + 20 { 40.0 } else { -2.0 }
                }
                Tr::Gladion => if can_hit && !s.pdef(db, active).ex { 60.0 } else { -2.0 },
                Tr::Briar => {
                    let ko = s.pdef(db, active).tera && foe.is_some_and(|f| reach(db, s, p, f) >= left(db, s, f));
                    if can_hit && ko { 70.0 } else { -2.0 }
                }
                Tr::UnfairStamp => 57.0,
                Tr::SpecialRedCard => if op.hand.len() > 3 { 50.0 } else { -2.0 },
                Tr::EnergySwitch | Tr::Switch => 1.0,
                Tr::EnergyRecycler | Tr::SacredAsh => if me.deck.len() < 15 { 30.0 } else { -2.0 },
                Tr::PowerPro => if can_hit && s.pdef(db, active).is_type(Ty::Fighting) { 28.0 } else { -2.0 },
                Tr::IceCream => if active.dmg >= 80 { 52.0 } else { -2.0 },
                // Supporters, best first. One a turn.
                Tr::Boss => {
                    let now = foe.is_some_and(|f| reach(db, s, p, f) >= left(db, s, f));
                    let n = op.bench.iter().filter(|k| reach(db, s, p, k) >= left(db, s, k)).map(|k| s.pdef(db, k).prizes()).max().unwrap_or(0);
                    let f = if now { foe.map_or(0, |f| s.pdef(db, f).prizes()) } else { 0 };
                    if n > f { 54.0 + 8.0 * n as f32 } else { -2.0 }
                }
                Tr::Lillies => draws(61.0 - 3.0 * (me.hand.len() as f32 - 3.0)),
                Tr::Judge => draws(50.0 - 4.0 * (me.hand.len() as f32 - 3.0) + op.hand.len() as f32),
                Tr::Surfer => 48.0 - 4.0 * me.hand.len() as f32 + 12.0,
                Tr::Crispin | Tr::Janine => 59.0,
                Tr::Rosa => 60.0,
                Tr::Petrel | Tr::Brock | Tr::Cyrano | Tr::Hilda | Tr::Colress => 55.0,
                Tr::Codebreaking => if low_deck { -2.0 } else { 46.0 },
                Tr::BlackBelt | Tr::Kieran => {
                    let b = if d.tr == Some(Tr::BlackBelt) { 40 } else { 30 };
                    let ko = foe.is_some_and(|f| s.pdef(db, f).ex && (1..=b).contains(&(left(db, s, f) - reach(db, s, p, f))));
                    if can_hit && ko { 62.0 } else { -2.0 }
                }
                Tr::Wally => if me.pokes().any(|k| k.dmg >= 200 && s.pdef(db, k).mega) { 56.0 } else { -2.0 },
                Tr::Eri | Tr::Xerosic => 30.0 + op.hand.len() as f32,
                Tr::Lisia => 27.0,
                // Stadiums.
                _ => match s.stadium {
                    Some((_, o)) if o == p => -2.0,
                    _ => 42.0,
                },
            }
        }
        _ => 0.0,
    }
}

fn answer(db: &CardDb, s: &State, x: &Pending, a: Action) -> f32 {
    let c = &x.choice;
    let p = c.player;
    let src = c.source.map(|i| s.def(db, i));
    let Action::Choose { i } = a else {
        // "Done": worth as much as a card nobody needs.
        return match c.kind {
            Ask::Take => 15.0,
            Ask::EnergyOff => match src.and_then(|d| d.attacks.iter().find_map(|a| a.fx)) {
                // Bellowing Thunder: stop once it is a Knock Out.
                Some(Atk::InfernoX) => {
                    let need = s.pl(opp(p)).active.as_ref().map_or(0, |f| left(db, s, f));
                    if 90 * x.answers.len() as i32 >= need { 500.0 } else { -500.0 }
                }
                Some(Atk::BellowingThunder) => {
                    let need = s.pl(opp(p)).active.as_ref().map_or(0, |f| left(db, s, f));
                    if need <= 0 || 70 * x.answers.len() as i32 >= need { 500.0 } else { -500.0 }
                }
                _ => if c.source.and_then(|i| s.poke(i)).is_some_and(|k| k.energy.len() >= 3) { 500.0 } else { -500.0 },
            },
            Ask::SetupBench => 20.0,
            Ask::Discard if src.is_some_and(|d| d.attacks.iter().any(|a| a.fx == Some(Atk::RocketFeathers))) => {
                // Rocket Feathers: stop once it is a Knock Out.
                let need = s.pl(opp(p)).active.as_ref().map_or(0, |f| left(db, s, f));
                if 60 * x.answers.len() as i32 >= need { 500.0 } else { -500.0 }
            }
            _ => 0.5,
        };
    };
    match &c.options[i as usize] {
        Opt::Card { iid } => {
            let d = s.def(db, *iid);
            match c.kind {
                Ask::Discard if src.and_then(|d| d.tr) == Some(Tr::Gwynn) => 70.0 - want(db, s, p, *iid),
                Ask::Discard if s.owner(*iid) == p => -want(db, s, p, *iid),
                Ask::Take if src.and_then(|d| d.ab) == Some(Ab::PunkUp) => 50.0,
                Ask::AttachCard => s.pl(p).pokes().map(|k| helps(db, s, p, k, Some(s.units(db, k, *iid)))).fold(1.0, f32::max),
                Ask::SetupActive => {
                    let starter = matches!(d.ab, Some(Ab::RunErrand)) || d.attacks.iter().any(|a| matches!(a.fx, Some(Atk::ItchyPollen | Atk::CallForFamily | Atk::Ascension)));
                    50.0 - 8.0 * d.prizes() as f32 - 3.0 * d.retreat as f32 + if starter { 60.0 } else { 0.0 } - if d.ab == Some(Ab::LastDitchCatch) { 30.0 } else { 0.0 }
                }
                Ask::SetupBench => {
                    let n = s.pl(p).bench.len() as f32;
                    let keep = matches!(d.ab, Some(Ab::LastDitchCatch | Ab::RapidVernier | Ab::SnowSink | Ab::FlipTheScript));
                    if keep { 0.0 } else { 60.0 - 12.0 * n - 4.0 * d.prizes() as f32 }
                }
                Ask::Order => -want(db, s, p, *iid) * if d.kind == Kind::Supporter { 0.5 } else { -1.0 },
                _ => want(db, s, p, *iid),
            }
        }
        Opt::Pokemon { uid } => {
            let Some(k) = s.poke(*uid) else { return 0.0 };
            let d = s.pdef(db, k);
            let l = left(db, s, k);
            match c.kind {
                Ask::AttachTo => {
                    // Solar Transfer always feeds the Active Pokémon, so it comes to an end.
                    let feed = src.and_then(|d| d.ab) == Some(Ab::SolarTransfer) && s.find(*uid).is_some_and(|f| f.1);
                    helps(db, s, p, k, None) + if feed { 1000.0 } else { 0.0 }
                }
                Ask::Damage => {
                    if l <= 0 {
                        return -100.0;
                    }
                    let amount = c.prompt.split("for ").nth(1).and_then(|t| t.split(' ').next()).and_then(|n| n.parse::<i32>().ok());
                    let prizes = d.prizes() as f32;
                    match amount {
                        Some(n) if n >= l => 200.0 * prizes,
                        Some(n) => 30.0 * prizes * n as f32 / l as f32,
                        None => 60.0 * prizes * if l <= 60 { 2.0 } else { 1.0 } / (l as f32 / 10.0),
                    }
                }
                Ask::Heal | Ask::From => k.dmg as f32 * if l <= 60 { 1.5 } else { 1.0 },
                Ask::SwitchOpp => {
                    let ko = reach(db, s, p, k) >= l;
                    d.prizes() as f32 * if ko { 100.0 } else { 20.0 } - l as f32 * 0.05 + 4.0 * k.energy.len() as f32
                }
                Ask::Promote => {
                    let r = if k.has_fx(FxKind::CantAttack, s.turn + 1) { 0 } else { ready(db, s, p, k) };
                    r as f32 + 0.2 * l as f32 - 25.0 * d.prizes() as f32 - 10.0 * s.retreat_cost(db, p, k) as f32
                }
                Ask::Discard => -(ready(db, s, p, k) as f32) - 20.0 * d.stage as f32 - 10.0 * k.energy.len() as f32,
                _ => 0.0,
            }
        }
        Opt::Energy { iid, uid } => {
            let Some(k) = s.poke(*uid) else { return 0.0 };
            if c.kind == Ask::Discard {
                return if s.owner(*iid) == p { -50.0 } else { 50.0 + 5.0 * s.find(*uid).is_some_and(|f| f.1) as u8 as f32 };
            }
            if s.owner(*iid) != p {
                return 10.0 * k.energy.len() as f32 + ready(db, s, opp(p), k) as f32 * 0.2;
            }
            // Own Energy: give up what the Pokémon misses least.
            let act = s.find(*uid).is_some_and(|f| f.1);
            let d = s.pdef(db, k);
            let need = d.attacks.iter().any(|a| a.cost.iter().any(|t| bit(*t) & s.units(db, k, *iid).mask != 0));
            let act_cost = if src.and_then(|d| d.ab) == Some(Ab::SolarTransfer) { 1000.0 } else { 15.0 };
            100.0 - 20.0 * need as u8 as f32 - act_cost * act as u8 as f32 - 2.0 * k.energy.len() as f32
        }
        Opt::Attack { card, n } => {
            let d = s.def(db, *card);
            let v = worth(db, s, p, None, d, *n as usize) as f32;
            // Knocking itself out is fine only against something worth it.
            if d.attacks[*n as usize].fx == Some(Atk::DestinedFight) {
                let f = s.pl(opp(p)).active.as_ref().map_or(0, |k| s.pdef(db, k).prizes());
                return if f > 1 { 400.0 } else { 20.0 };
            }
            v
        }
        Opt::Text { .. } => match c.kind {
            Ask::YesNo => {
                let yes = match (src.and_then(|d| d.ab), src.map(|d| d.name.as_str())) {
                    (Some(Ab::PsychicDraw), _) => s.pl(p).deck.len() > 6,
                    (Some(Ab::SnowSink), _) => s.stadium.is_some_and(|x| x.1 != p),
                    (_, Some("Metagross" | "Slowking")) => {
                        s.pl(opp(p)).active.as_ref().is_some_and(|f| left(db, s, f) > 150) || src.is_some_and(|d| d.name == "Slowking")
                    }
                    _ => true,
                };
                if (i == 0) == yes { 50.0 } else { 0.0 }
            }
            _ => i as f32,
        },
    }
}
