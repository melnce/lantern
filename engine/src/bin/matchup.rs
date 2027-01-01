//! Bot against bot over the bundled decks.
//! usage: matchup <botA> <botB> <games per pairing> [deck id, "all" or "mix"] [seed] [seconds]
use lantern_engine::{bot, cards::CardDb, ctx::{apply_fast, new_game, GameOptions}, position, rng::Rng, state::*};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Instant;

struct Out { deck: [usize; 2], winner: Option<u8>, reason: Option<Reason>, turns: u16, moves: usize }

fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    let get = |i: usize, d: &str| a.get(i).cloned().unwrap_or(d.into());
    let db = CardDb::bundled();
    // "plain/rules" plays without the habits in cards/bot-habits.json.
    let names = [get(0, "rules"), get(1, "rules")];
    let pol = names.clone().map(|n| bot::policy(n.trim_start_matches("plain/")).expect("bot name"));
    let mut plain = db.clone();
    plain.habits.fill([0.0; 3]);
    let mind = names.map(|n| if n.starts_with("plain/") { &plain } else { &db });
    let games: usize = get(2, "10").parse().expect("games");
    let which = get(3, "all");
    let seed0: u64 = get(4, "1").parse().expect("seed");
    let limit: f64 = get(5, "1e9").parse().expect("seconds");
    let ids: Vec<usize> = (0..db.decks.len()).filter(|&i| which == "all" || db.decks[i].id == which).collect();
    let decks: Vec<_> = db.decks.iter().map(|d| db.deck(&d.id).unwrap()).collect();
    let mut jobs = vec![];
    if which == "mix" {
        // `games` random pairings, each played twice with the seats changed.
        let mut r = Rng::new(seed0);
        for g in 0..games {
            let (x, y) = (r.below(db.decks.len()), r.below(db.decks.len()));
            jobs.push((x, y, g));
            jobs.push((y, x, g + 1));
        }
    } else {
        for &x in &ids { for &y in &ids { for g in 0..games { jobs.push((x, y, g)); } } }
    }
    let next = AtomicUsize::new(0);
    let t0 = Instant::now();
    let n = std::thread::available_parallelism().map_or(1, |n| n.get());
    let out: Vec<Out> = std::thread::scope(|sc| {
        let hs: Vec<_> = (0..n).map(|_| sc.spawn(|| {
            let mut v = vec![];
            loop {
                if t0.elapsed().as_secs_f64() > limit {
                    return v;
                }
                let j = next.fetch_add(1, Ordering::Relaxed);
                let Some(&(x, y, g)) = jobs.get(j) else { return v };
                let seed = seed0 + 7919 * j as u64;
                let (mut s, _) = new_game(&db, seed, &decks[x], &decks[y], GameOptions { first: Some((g % 2) as u8) }).unwrap();
                let mut rng = Rng::new(seed ^ 0xABCD);
                let mut moves = 0;
                while let Some(p) = s.to_act() {
                    let (act, _) = bot::choose(mind[p as usize], &s, pol[p as usize], &mut rng).unwrap();
                    apply_fast(&db, &mut s, act);
                    position::check(&db, &s).unwrap_or_else(|e| panic!("seed {seed}: {e} after {act:?}"));
                    moves += 1;
                    if moves > 5000 {
                        eprintln!("gave up: seed {seed}, {} against {}, turn {}, last {}", db.decks[x].id, db.decks[y].id, s.turn, lantern_engine::view::label(&db, &s, &act));
                        break;
                    }
                }
                v.push(Out { deck: [x, y], winner: s.result.and_then(|r| r.winner), reason: s.result.map(|r| r.reason), turns: s.turn, moves });
            }
        })).collect();
        hs.into_iter().flat_map(|h| h.join().unwrap()).collect()
    });
    let dt = t0.elapsed().as_secs_f64();
    let total = out.len();
    let wins = |p: u8| out.iter().filter(|o| o.winner == Some(p)).count();
    println!("{total} games in {dt:.1}s, {:.0} moves/s", out.iter().map(|o| o.moves).sum::<usize>() as f64 / dt);
    println!("bot A won {}, bot B won {}, unfinished or drawn {}", wins(0), wins(1), total - wins(0) - wins(1));
    for r in [Reason::Prizes, Reason::NoPokemon, Reason::DeckOut, Reason::SuddenDeath] {
        println!("  {r:?}: {}", out.iter().filter(|o| o.reason == Some(r)).count());
    }
    println!("  stuck: {}", out.iter().filter(|o| o.reason.is_none()).count());
    println!("mean turns {:.1}", out.iter().map(|o| o.turns as f64).sum::<f64>() / total as f64);
    if ids.len() > 1 {
        println!("win rate of each deck (both seats, mirrors left out):");
        for &i in &ids {
            let (mut w, mut m) = (0, 0);
            for o in out.iter().filter(|o| o.deck[0] != o.deck[1]) {
                for p in 0..2 { if o.deck[p] == i { m += 1; w += (o.winner == Some(p as u8)) as usize; } }
            }
            println!("  {:<20} {:.0}% of {m}", db.decks[i].id, 100.0 * w as f64 / m as f64);
        }
    }
}
