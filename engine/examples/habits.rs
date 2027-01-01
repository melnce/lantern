//! Looks for small changes to what the `rules` bot likes to do that make it win more, one card
//! at a time, and prints the new cards/bot-habits.json.
//! usage: habits <seconds> [seed]
use lantern_engine::{bot, ctx::{apply_fast, new_game}, rng::Rng, cards::{Ab, CardId}, CardDb, GameOptions};
use std::sync::atomic::{AtomicU64, AtomicUsize, Ordering::Relaxed};
use std::time::Instant;

/// Wins in `n` games for a player with habits `a`, always with one of the decks `of`,
/// against a player with habits `b`.
fn wins(a: &CardDb, b: &CardDb, decks: &[Vec<CardId>], of: &[usize], n: usize, seed: u64) -> f64 {
    let (next, won) = (AtomicUsize::new(0), AtomicU64::new(0));
    std::thread::scope(|sc| {
        for _ in 0..std::thread::available_parallelism().map_or(1, |n| n.get()) {
            sc.spawn(|| loop {
                let g = next.fetch_add(1, Relaxed);
                if g >= n {
                    return;
                }
                let mut r = Rng::new(seed.wrapping_mul(1_000_003) + g as u64);
                let (x, y) = (of[g / 2 % of.len()], r.below(decks.len()));
                let (mut s, _) = new_game(b, r.next_u64(), &decks[x], &decks[y], GameOptions { first: Some((g % 2) as u8) }).unwrap();
                let pol = bot::policy("rules").unwrap();
                let mut moves = 0;
                while let Some(p) = s.to_act() {
                    moves += 1;
                    if moves > 3000 {
                        break;
                    }
                    let (act, _) = bot::choose(if p == 0 { a } else { b }, &s, pol, &mut r).unwrap();
                    apply_fast(b, &mut s, act);
                }
                won.fetch_add(s.result.map_or(1, |r| r.winner.map_or(1, |w| 2 * (w == 0) as u64)), Relaxed);
            });
        }
    });
    won.load(Relaxed) as f64 / 2.0 / n as f64
}

fn main() {
    let a: Vec<String> = std::env::args().collect();
    let limit: f64 = a[1].parse().unwrap();
    let mut r = Rng::new(a.get(2).map_or(1, |x| x.parse().unwrap()));
    let t0 = Instant::now();
    let mut best = CardDb::bundled();
    let decks: Vec<_> = best.decks.iter().map(|d| best.deck(&d.id).unwrap()).collect();
    let mut todo = vec![];
    for c in 0..best.cards.len() {
        let of: Vec<usize> = (0..decks.len()).filter(|&d| decks[d].contains(&(c as CardId))).collect();
        if of.is_empty() {
            continue;
        }
        let stadium = best.cards[c].tr.is_some();
        for (kind, steps) in [(0, &[-45f32, -15.0, 15.0, 45.0][..]), (1, &[-45.0, 45.0][..]), (2, &[-35.0, 35.0][..])] {
            // Solar Transfer can go round in circles, so it stays as it is.
            if kind == 1 && (best.cards[c].ab.is_none() && !stadium || best.cards[c].ab == Some(Ab::SolarTransfer)) {
                continue;
            }
            todo.extend(steps.iter().map(|&d| (c, kind, d, of.clone())));
        }
    }
    for i in (1..todo.len()).rev() {
        todo.swap(i, r.below(i + 1));
    }
    eprintln!("{} changes to try", todo.len());
    for (i, (c, kind, step, of)) in todo.iter().enumerate() {
        if t0.elapsed().as_secs_f64() > limit {
            eprintln!("stopped after {i}");
            break;
        }
        let mut new = best.clone();
        new.habits[*c][*kind] += step;
        // The same games with and without the change, first a few, then many new ones.
        let gain = |n: usize, r: &mut Rng| {
            let seed = r.next_u64() >> 24;
            wins(&new, &best, &decks, of, n, seed) - wins(&best, &best, &decks, of, n, seed)
        };
        if i % 200 == 0 {
            eprintln!("{:.0}s, change {i}", t0.elapsed().as_secs_f64());
        }
        if gain(1500, &mut r) < 0.015 {
            continue;
        }
        let g = gain(10_000, &mut r);
        if g > 0.014 {
            eprintln!("{:.0}s {} {} {step:+} in {} decks: {:+.1}%", t0.elapsed().as_secs_f64(), best.cards[*c].name, ["play", "use", "want"][*kind], of.len(), g * 100.0);
            best = new;
        }
    }
    let mut rows: Vec<String> = (0..best.cards.len())
        .filter(|&c| best.habits[c] != [0.0; 3])
        .map(|c| format!("  \"{}\": {:?}", best.cards[c].key, best.habits[c]))
        .collect();
    rows.sort();
    println!("{{\n{}\n}}", rows.join(",\n"));
}
