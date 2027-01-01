//! Runs one action: turn flow, Knock Outs, Prize cards, Pokémon Checkup, and the
//! building blocks the card code uses.
use crate::cards::{Ab, CardDb, CardDef, CardId, Tr, Ty};
use crate::effects;
use crate::rng::Rng;
use crate::state::*;
use serde::{Deserialize, Serialize};

#[derive(Debug)]
pub enum Stop {
    /// A player has to answer `Ctx::choice` first.
    Ask,
}
pub type R<T = ()> = Result<T, Stop>;

#[derive(Debug, Clone, Default)]
pub struct Event {
    pub e: &'static str,
    pub p: Option<u8>,
    pub iid: Option<Iid>,
    pub card: Option<CardId>,
    pub uid: Option<Uid>,
    pub to: Option<Uid>,
    pub n: Option<i32>,
    pub text: Option<String>,
    pub private: Option<u8>,
}

#[derive(Debug, Clone, Copy, Default, Serialize, Deserialize)]
pub struct GameOptions {
    /// Who goes first. None: a coin flip, and the winner chooses.
    #[serde(default)]
    pub first: Option<u8>,
}

pub struct Ctx<'a> {
    pub db: &'a CardDb,
    pub s: State,
    answers: Vec<u8>,
    ai: usize,
    rolls: Vec<u32>,
    ri: usize,
    choice: Option<Choice>,
    log: bool,
    seen: [u128; 2],
    pub ev: Vec<Event>,
    /// Boomerang Energy discarded by the running attack, and the attacker it returns to.
    pub boomerang: Vec<(Iid, Uid)>,
}

pub fn new_game(db: &CardDb, seed: u64, a: &[CardId], b: &[CardId], o: GameOptions) -> Result<(State, Vec<Event>), String> {
    db.check_deck(a)?;
    db.check_deck(b)?;
    if o.first.is_some_and(|f| f > 1) {
        return Err("first must be 0 or 1".into());
    }
    let mut s = State {
        cards: a.iter().chain(b).copied().collect(),
        split: a.len() as u8,
        known: [0; 2],
        players: Default::default(),
        turn: 0,
        active: 0,
        first: None,
        phase: Phase::Setup,
        result: None,
        stadium: None,
        resolving: None,
        rng: Rng::new(seed),
        pending: None,
    };
    s.players[0].deck = (0..a.len() as u8).collect();
    s.players[1].deck = (a.len() as u8..(a.len() + b.len()) as u8).collect();
    let ev = run(db, &mut s, Action::Setup { first: o.first }, true);
    Ok((s, ev))
}

/// Apply a legal action. On an error the state is unchanged.
pub fn apply(db: &CardDb, s: &mut State, action: Action) -> Result<Vec<Event>, String> {
    if !crate::legal::legal_actions(db, s).contains(&action) {
        return Err(format!("not legal now: {}", serde_json::to_string(&action).unwrap_or_default()));
    }
    Ok(run(db, s, action, true))
}

/// `apply` for an action taken from `legal_actions`, without the check and the log.
pub fn apply_fast(db: &CardDb, s: &mut State, action: Action) {
    run(db, s, action, false);
}

fn run(db: &CardDb, s: &mut State, action: Action, log: bool) -> Vec<Event> {
    let (base, root, answers, rolls, emitted) = match s.pending.take() {
        Some(p) => {
            let mut answers = p.answers;
            answers.push(match action {
                Action::Choose { i } => i,
                _ => DONE,
            });
            (p.base, p.action, answers, p.rolls, p.emitted)
        }
        None => (s.clone(), action, vec![], vec![], 0),
    };
    let mut c = Ctx {
        db,
        s: base.clone(),
        answers,
        ai: 0,
        rolls,
        ri: 0,
        choice: None,
        log,
        seen: base.known,
        ev: vec![],
        boomerang: vec![],
    };
    // Random results so far are replayed from `rolls`; new ones come from the current generator.
    c.s.rng = s.rng.clone();
    let r = c.exec(root);
    c.sync_known();
    let n = c.ev.len();
    *s = c.s;
    if r.is_err() {
        s.pending = Some(Box::new(Pending {
            base,
            action: root,
            answers: c.answers,
            rolls: c.rolls,
            emitted: n,
            seen: c.seen,
            choice: c.choice.expect("choice"),
        }));
    } else {
        debug_assert_eq!(c.ai, c.answers.len(), "unused answers after {root:?}");
    }
    c.ev.split_off(emitted.min(n))
}

impl<'a> Ctx<'a> {
    // ---- questions and randomness -------------------------------------------------

    pub fn ask(&mut self, player: u8, kind: Ask, prompt: &str, source: Option<Iid>, options: Vec<Opt>, done: bool) -> R<Option<usize>> {
        if options.is_empty() {
            return Ok(None);
        }
        if !done && options.len() == 1 {
            return Ok(Some(0));
        }
        if let Some(&a) = self.answers.get(self.ai) {
            self.ai += 1;
            return Ok((a != DONE).then_some(a as usize));
        }
        self.choice = Some(Choice { player, kind, prompt: prompt.to_string(), source, done, options });
        Err(Stop::Ask)
    }

    pub fn yes(&mut self, p: u8, prompt: &str, src: Option<Iid>) -> R<bool> {
        let o = ["Yes", "No"].map(|t| Opt::Text { text: t.into() }).to_vec();
        Ok(self.ask(p, Ask::YesNo, prompt, src, o, false)? == Some(0))
    }

    pub fn number(&mut self, p: u8, prompt: &str, src: Option<Iid>, from: i32, to: i32) -> R<i32> {
        let o = (from..=to).map(|n| Opt::Text { text: n.to_string() }).collect();
        Ok(from + self.ask(p, Ask::Number, prompt, src, o, false)?.unwrap_or(0) as i32)
    }

    pub fn ask_poke(&mut self, p: u8, kind: Ask, prompt: &str, src: Option<Iid>, list: &[Uid], done: bool) -> R<Option<Uid>> {
        let o = list.iter().map(|&uid| Opt::Pokemon { uid }).collect();
        Ok(self.ask(p, kind, prompt, src, o, done)?.map(|i| list[i]))
    }

    /// Ask for one card of `list`; copies of the same card are offered once.
    pub fn ask_card(&mut self, p: u8, kind: Ask, prompt: &str, src: Option<Iid>, list: &[Iid], done: bool) -> R<Option<Iid>> {
        let mut u: Vec<Iid> = Vec::new();
        for &i in list {
            if !u.iter().any(|&j| self.s.cards[j as usize] == self.s.cards[i as usize]) {
                u.push(i);
            }
        }
        let o = u.iter().map(|&iid| Opt::Card { iid }).collect();
        Ok(self.ask(p, kind, prompt, src, o, done)?.map(|i| u[i]))
    }

    /// Up to `max` cards of `list`, one at a time. `must`: as many as there are.
    pub fn ask_cards(&mut self, p: u8, kind: Ask, prompt: &str, src: Option<Iid>, mut list: Vec<Iid>, max: usize, must: bool) -> R<Vec<Iid>> {
        if must && list.len() <= max {
            return Ok(list);
        }
        let mut got = vec![];
        while got.len() < max {
            let Some(i) = self.ask_card(p, kind, prompt, src, &list, !must)? else { break };
            list.retain(|&j| j != i);
            got.push(i);
        }
        Ok(got)
    }

    /// An Energy attached to one of `from` (copies on one Pokémon are offered once).
    pub fn ask_energy(&mut self, p: u8, kind: Ask, prompt: &str, src: Option<Iid>, from: &[Uid], f: impl Fn(&CardDef) -> bool, done: bool) -> R<Option<(Uid, Iid)>> {
        let mut u: Vec<(Uid, Iid)> = vec![];
        for &uid in from {
            let start = u.len();
            for &e in &self.s.poke(uid).expect("in play").energy {
                let id = self.s.cards[e as usize];
                if f(self.db.get(id)) && !u[start..].iter().any(|x| self.s.cards[x.1 as usize] == id) {
                    u.push((uid, e));
                }
            }
        }
        let o = u.iter().map(|&(uid, iid)| Opt::Energy { iid, uid }).collect();
        Ok(self.ask(p, kind, prompt, src, o, done)?.map(|i| u[i]))
    }

    /// Take Energy cards off this Pokémon until they were worth `n` Energy. The caller puts them somewhere.
    pub fn take_energy(&mut self, p: u8, prompt: &str, src: Option<Iid>, uid: Uid, n: i32) -> R<Vec<Iid>> {
        let (mut got, mut v) = (0, vec![]);
        while got < n {
            let Some((_, e)) = self.ask_energy(p, Ask::EnergyOff, prompt, src, &[uid], |_| true, false)? else { break };
            got += self.s.units(self.db, self.s.poke(uid).unwrap(), e).n;
            self.detach(uid, e);
            v.push(e);
        }
        Ok(v)
    }

    pub fn below(&mut self, n: usize) -> usize {
        if let Some(&r) = self.rolls.get(self.ri) {
            self.ri += 1;
            return (r as usize).min(n - 1);
        }
        let r = self.s.rng.below(n);
        self.rolls.push(r as u32);
        self.ri += 1;
        r
    }

    pub fn coin(&mut self, p: u8) -> bool {
        let h = self.below(2) == 0;
        self.emit(|e| {
            e.e = "coin";
            e.p = Some(p);
            e.text = Some(if h { "heads" } else { "tails" }.into());
        });
        h
    }

    pub fn shuffle_list(&mut self, v: &mut [Iid]) {
        for i in (1..v.len()).rev() {
            let j = self.below(i + 1);
            v.swap(i, j);
        }
    }

    // ---- log and knowledge --------------------------------------------------------

    pub fn emit(&mut self, f: impl FnOnce(&mut Event)) {
        if self.log {
            let mut e = Event::default();
            f(&mut e);
            e.card = e.card.or(e.iid.or(e.uid.and_then(|u| self.s.poke(u)).map(|k| k.top())).map(|i| self.s.cards[i as usize]));
            self.ev.push(e);
        }
    }

    pub fn ev_card(&mut self, e: &'static str, p: u8, iid: Iid, private: Option<u8>) {
        self.emit(|x| {
            x.e = e;
            x.p = Some(p);
            x.iid = Some(iid);
            x.private = private;
        });
    }

    pub fn ev_poke(&mut self, e: &'static str, uid: Uid, n: i32) {
        let p = self.s.owner(uid);
        self.emit(|x| {
            x.e = e;
            x.p = Some(p);
            x.uid = Some(uid);
            x.n = Some(n);
        });
    }

    pub fn ev_text(&mut self, e: &'static str, p: u8, uid: Option<Uid>, text: &str) {
        self.emit(|x| {
            x.e = e;
            x.p = Some(p);
            x.uid = uid;
            x.text = Some(text.into());
        });
    }

    /// Cards in play and in discard piles are known to both players, hands to their owner.
    fn sync_known(&mut self) {
        let mut all = 0u128;
        for p in 0..2 {
            let pl = &self.s.players[p];
            let mut own = 0u128;
            pl.hand.iter().for_each(|i| own |= 1 << i);
            let mut seen = 0u128;
            pl.pokes().flat_map(|k| k.all_cards()).for_each(|i| seen |= 1 << i);
            if self.s.phase == Phase::Setup {
                own |= seen; // still face down
            } else {
                all |= seen;
            }
            pl.discard.iter().for_each(|i| all |= 1 << i);
            self.s.known[p] |= own;
        }
        self.s.stadium.iter().for_each(|x| all |= 1 << x.0);
        self.s.resolving.iter().for_each(|i| all |= 1 << i);
        self.s.known[0] |= all;
        self.s.known[1] |= all;
    }

    pub fn show(&mut self, viewer: u8, iid: Iid) {
        self.s.known[viewer as usize] |= 1 << iid;
        self.seen[viewer as usize] |= 1 << iid;
    }

    pub fn forget(&mut self, cards: &[Iid]) {
        let m = cards.iter().fold(0u128, |m, i| m | 1 << i);
        self.s.known[0] &= !m;
        self.s.known[1] &= !m;
    }

    // ---- moving cards -------------------------------------------------------------

    pub fn me(&mut self, p: u8) -> &mut Player {
        &mut self.s.players[p as usize]
    }

    pub fn shuffle(&mut self, p: u8) {
        let mut d = std::mem::take(&mut self.me(p).deck);
        // Fixed order first, so the result depends on the random numbers alone.
        self.shuffle_list(&mut d);
        self.forget(&d);
        self.me(p).deck = d;
        self.emit(|e| {
            e.e = "shuffle";
            e.p = Some(p);
        });
    }

    pub fn draw(&mut self, p: u8, n: usize) -> usize {
        let mut got = 0;
        while got < n && !self.s.pl(p).deck.is_empty() {
            let i = self.me(p).deck.remove(0);
            self.me(p).hand.push(i);
            self.show(p, i);
            self.ev_card("draw", p, i, Some(p));
            got += 1;
        }
        got
    }

    /// Put a card that is in no zone into its owner's hand.
    pub fn to_hand(&mut self, iid: Iid, reveal: bool) {
        let p = self.s.owner(iid);
        self.me(p).hand.push(iid);
        self.show(p, iid);
        if reveal {
            self.show(opp(p), iid);
        }
        self.ev_card("toHand", p, iid, (!reveal).then_some(p));
    }

    pub fn to_discard(&mut self, iid: Iid) {
        let p = self.s.owner(iid);
        self.me(p).discard.push(iid);
        self.ev_card("discard", p, iid, None);
    }

    pub fn from_hand(&mut self, p: u8, iid: Iid) {
        self.me(p).hand.retain(|&i| i != iid);
    }

    pub fn from_discard(&mut self, p: u8, iid: Iid) {
        self.me(p).discard.retain(|&i| i != iid);
    }

    pub fn hand_to_deck(&mut self, p: u8) -> usize {
        let h = std::mem::take(&mut self.me(p).hand);
        self.me(p).deck.extend(&h);
        self.emit(|e| {
            e.e = "toDeck";
            e.p = Some(p);
            e.n = Some(h.len() as i32);
        });
        h.len()
    }

    /// The player looks through their whole deck.
    pub fn search(&mut self, p: u8, f: impl Fn(&CardDef) -> bool) -> Vec<Iid> {
        for i in self.s.pl(p).deck.clone() {
            self.show(p, i);
        }
        self.me(p).knows_prizes = true;
        let mut v: Vec<Iid> = self.s.pl(p).deck.iter().copied().filter(|&i| f(self.s.def(self.db, i))).collect();
        // Deck order is not information the player gets.
        v.sort_by_key(|&i| (self.s.cards[i as usize], i));
        v
    }

    /// Search the deck for up to `max` cards and take them out of it. Does not shuffle.
    pub fn take_from_deck(&mut self, p: u8, prompt: &str, src: Option<Iid>, max: usize, f: impl Fn(&CardDef) -> bool) -> R<Vec<Iid>> {
        let list = self.search(p, f);
        let got = self.ask_cards(p, Ask::Take, prompt, src, list, max, false)?;
        self.me(p).deck.retain(|i| !got.contains(i));
        Ok(got)
    }

    /// The common "search, reveal, put into hand, shuffle".
    pub fn tutor(&mut self, p: u8, prompt: &str, src: Option<Iid>, max: usize, f: impl Fn(&CardDef) -> bool) -> R {
        let got = self.take_from_deck(p, prompt, src, max, f)?;
        for i in got {
            self.to_hand(i, true);
        }
        self.shuffle(p);
        Ok(())
    }

    pub fn attach(&mut self, iid: Iid, to: Uid) {
        let tool = self.s.def(self.db, iid).is_trainer();
        let Some(k) = self.s.poke_mut(to) else { return };
        if tool {
            k.tools.push(iid);
        } else {
            k.energy.push(iid);
        }
        let p = self.s.owner(iid);
        self.emit(|e| {
            e.e = if tool { "tool" } else { "attach" };
            e.p = Some(p);
            e.iid = Some(iid);
            e.to = Some(to);
        });
    }

    /// Take an attached Energy off; the caller puts it somewhere.
    pub fn detach(&mut self, uid: Uid, iid: Iid) {
        if let Some(k) = self.s.poke_mut(uid) {
            k.energy.retain(|&e| e != iid);
        }
    }

    pub fn uids(&self, p: u8) -> Vec<Uid> {
        self.s.pl(p).pokes().map(|k| k.uid()).collect()
    }
    pub fn uids_if(&self, p: u8, f: impl Fn(&Poke, &CardDef) -> bool) -> Vec<Uid> {
        self.s.pl(p).pokes().filter(|k| f(k, self.s.pdef(self.db, k))).map(|k| k.uid()).collect()
    }
    pub fn bench_if(&self, p: u8, f: impl Fn(&Poke, &CardDef) -> bool) -> Vec<Uid> {
        self.s.pl(p).bench.iter().filter(|k| f(k, self.s.pdef(self.db, k))).map(|k| k.uid()).collect()
    }
    pub fn active_uid(&self, p: u8) -> Option<Uid> {
        self.s.pl(p).active.as_ref().map(|k| k.uid())
    }

    /// Put a card that is in no zone onto its owner's Bench.
    pub fn to_bench(&mut self, iid: Iid) {
        let p = self.s.owner(iid);
        let turn = self.s.turn;
        self.me(p).bench.push(Poke::new(iid, turn));
        self.ev_card("bench", p, iid, None);
        let d = self.s.def(self.db, iid);
        if self.s.phase == Phase::Main && p == self.s.active && d.stage == 0 && !d.is_type(Ty::Darkness) && self.s.stadium_is(self.db, Tr::RiskyRuins) {
            self.counters(iid, 2);
        }
    }

    /// Basic Pokémon from the deck straight to the Bench.
    pub fn deck_to_bench(&mut self, p: u8, prompt: &str, src: Option<Iid>, max: usize, f: impl Fn(&CardDef) -> bool) -> R {
        let max = max.min(self.s.bench_space(self.db, p));
        let got = self.take_from_deck(p, prompt, src, max, |c| c.is_basic_pokemon() && f(c))?;
        for i in got {
            self.to_bench(i);
        }
        self.shuffle(p);
        Ok(())
    }

    pub fn evolve(&mut self, iid: Iid, to: Uid) {
        let (p, turn) = (self.s.owner(iid), self.s.turn);
        if let Some(k) = self.s.poke_mut(to) {
            k.cards.push(iid);
            k.clear();
            k.since = turn;
            k.ab_used = false;
        }
        self.emit(|e| {
            e.e = "evolve";
            e.p = Some(p);
            e.iid = Some(iid);
            e.to = Some(to);
        });
    }

    /// Swap the Active Pokémon with this Benched one.
    pub fn switch_to(&mut self, p: u8, uid: Uid) {
        let turn = self.s.turn;
        let pl = self.me(p);
        let Some(i) = pl.bench.iter().position(|k| k.uid() == uid) else { return };
        pl.bench[i].moved = turn;
        match pl.active.take() {
            Some(mut old) => {
                old.clear();
                pl.active = Some(std::mem::replace(&mut pl.bench[i], old));
            }
            None => pl.active = Some(pl.bench.remove(i)),
        }
        self.ev_poke("switch", uid, 0);
    }

    /// Take a whole Pokémon out of play; returns all its cards.
    pub fn lift(&mut self, uid: Uid) -> Option<Poke> {
        let p = self.s.owner(uid);
        let pl = self.me(p);
        if pl.active.as_ref().is_some_and(|k| k.uid() == uid) {
            return pl.active.take();
        }
        let i = pl.bench.iter().position(|k| k.uid() == uid)?;
        Some(pl.bench.remove(i))
    }

    pub fn counters(&mut self, uid: Uid, n: i32) {
        if let Some(k) = self.s.poke_mut(uid) {
            k.dmg += 10 * n;
            self.ev_poke("counters", uid, n);
        }
    }

    pub fn heal(&mut self, uid: Uid, n: i32) -> i32 {
        let Some(k) = self.s.poke_mut(uid) else { return 0 };
        let h = n.min(k.dmg);
        k.dmg -= h;
        if h > 0 {
            self.ev_poke("heal", uid, h);
        }
        h
    }

    pub fn condition(&mut self, uid: Uid, rot: Option<Rot>, poison: bool) {
        let Some(k) = self.s.poke(uid) else { return };
        if self.s.immune(self.db, k) || !self.s.find(uid).is_some_and(|f| f.1) {
            return;
        }
        let p = self.s.owner(uid);
        let k = self.s.poke_mut(uid).unwrap();
        if poison {
            k.poison = true;
        }
        if rot.is_some() {
            k.rot = rot;
        }
        let t = match rot {
            Some(Rot::Asleep) => "asleep",
            Some(Rot::Paralyzed) => "paralyzed",
            Some(Rot::Confused) => "confused",
            None => "poisoned",
        };
        self.ev_text("condition", p, Some(uid), t);
    }

    pub fn leave_stadium(&mut self) -> R {
        if let Some((i, by)) = self.s.stadium.take() {
            self.to_discard(i);
            self.me(0).stadium_used = false;
            self.me(1).stadium_used = false;
            self.shrink_bench(by)?;
            self.shrink_bench(opp(by))?;
        }
        Ok(())
    }

    fn shrink_bench(&mut self, p: u8) -> R {
        while self.s.pl(p).bench.len() > self.s.bench_max(self.db, p) {
            let l: Vec<Uid> = self.s.pl(p).bench.iter().map(|k| k.uid()).collect();
            let u = self.ask_poke(p, Ask::Discard, "Discard a Pokémon: the Bench holds fewer now", None, &l, false)?.unwrap();
            self.discard_poke(u);
        }
        Ok(())
    }

    pub fn discard_poke(&mut self, uid: Uid) {
        if let Some(k) = self.lift(uid) {
            for i in k.all_cards() {
                self.to_discard(i);
            }
        }
    }

    // ---- Knock Outs and winning ---------------------------------------------------

    pub fn over(&self) -> bool {
        self.s.phase == Phase::Over
    }

    fn finish(&mut self, winner: Option<u8>, reason: Reason) {
        self.s.phase = Phase::Over;
        self.s.result = Some(Outcome { winner, reason });
        self.emit(|e| {
            e.e = "end";
            e.p = winner;
        });
    }

    /// Everything that happens by itself after an action: recoveries, Bench limit,
    /// Knock Outs, Prize cards, winning, and new Active Pokémon.
    pub fn settle(&mut self, checkup: bool) -> R {
        let next = opp(self.s.active);
        while !self.over() {
            for p in 0..2 {
                let cured = self.uids_if(p, |k, _| (k.poison || k.burn || k.rot.is_some()) && self.s.immune(self.db, k));
                for u in cured {
                    let k = self.s.poke_mut(u).unwrap();
                    k.poison = false;
                    k.burn = false;
                    k.rot = None;
                }
                // Team Rocket's Energy falls off every other Pokémon.
                for u in self.uids_if(p, |k, d| !k.energy.is_empty() && !d.of("Team Rocket's ")) {
                    for e in self.s.poke(u).unwrap().energy.clone() {
                        if self.s.def(self.db, e).tr == Some(Tr::RocketEnergy) {
                            self.detach(u, e);
                            self.to_discard(e);
                        }
                    }
                }
            }
            self.shrink_bench(self.s.active)?;
            self.shrink_bench(next)?;

            let mut prizes = [0usize; 2];
            for p in 0..2u8 {
                let out: Vec<Uid> = self.s.pl(p).pokes().filter(|k| k.dmg >= self.s.max_hp(self.db, k)).map(|k| k.uid()).collect();
                for u in out {
                    let k = self.s.poke(u).unwrap();
                    let d = self.s.pdef(self.db, k);
                    let mut n = d.prizes();
                    if k.ko_atk && d.of("Lillie's ") && self.s.has_attached(self.db, k, Tr::LilliesPearl) > 0 {
                        n -= 1;
                    }
                    let legacy = k.ko_atk && !self.s.pl(p).legacy && self.s.has_attached(self.db, k, Tr::Legacy) > 0;
                    if legacy {
                        n = n.saturating_sub(1);
                    }
                    n += k.ko_briar as usize;
                    let ko_atk = k.ko_atk;
                    self.me(p).legacy |= legacy;
                    prizes[opp(p) as usize] += n;
                    self.ev_poke("ko", u, n as i32);
                    if !checkup {
                        let t = self.s.turn;
                        self.me(p).ko_turn = t;
                        if ko_atk {
                            self.me(p).ko_damage = t;
                        }
                        if d.of("Team Rocket's ") {
                            self.me(p).ko_rocket = t;
                        }
                    }
                    self.discard_poke(u);
                }
            }
            for p in [self.s.active, next] {
                for _ in 0..prizes[p as usize] {
                    if self.s.pl(p).prizes.is_empty() {
                        break;
                    }
                    let i = self.me(p).prizes.remove(0);
                    self.me(p).hand.push(i);
                    self.show(p, i);
                    self.ev_card("prize", p, i, Some(p));
                }
            }

            let score = [0u8, 1].map(|p| {
                let a = prizes[p as usize] > 0 && self.s.pl(p).prizes.is_empty();
                let b = self.s.pl(opp(p)).pokes().next().is_none();
                (a, b)
            });
            let n = score.map(|(a, b)| a as u8 + b as u8);
            if n != [0, 0] {
                let w = (n[0] != n[1]).then_some((n[1] > n[0]) as u8);
                let reason = match w {
                    None => Reason::SuddenDeath,
                    Some(w) if score[w as usize].0 => Reason::Prizes,
                    _ => Reason::NoPokemon,
                };
                self.finish(w, reason);
                return Ok(());
            }

            // The player whose turn is next chooses first.
            let mut moved = false;
            for p in [next, self.s.active] {
                if self.s.pl(p).active.is_none() {
                    let l: Vec<Uid> = self.s.pl(p).bench.iter().map(|k| k.uid()).collect();
                    let u = self.ask_poke(p, Ask::Promote, "Choose your new Active Pokémon", None, &l, false)?.unwrap();
                    self.switch_to(p, u);
                    moved = true;
                }
            }
            if !moved && prizes == [0, 0] {
                return Ok(());
            }
        }
        Ok(())
    }

    // ---- turns --------------------------------------------------------------------

    pub fn end_turn(&mut self) -> R {
        let p = self.s.active;
        effects::end_of_turn(self, p)?;
        self.settle(false)?;
        if self.over() {
            return Ok(());
        }
        // Pokémon Checkup.
        for q in [p, opp(p)] {
            let Some(k) = self.s.pl(q).active.clone() else { continue };
            let u = k.uid();
            if k.poison {
                self.counters(u, 1);
            }
            if k.burn {
                self.counters(u, 2);
                if self.coin(q) {
                    self.s.poke_mut(u).unwrap().burn = false;
                    self.ev_text("recover", q, Some(u), "burned");
                }
            }
            let wakes = match k.rot {
                Some(Rot::Asleep) => self.coin(q),
                Some(Rot::Paralyzed) => q == p,
                _ => false,
            };
            if wakes {
                self.s.poke_mut(u).unwrap().rot = None;
                self.ev_text("recover", q, Some(u), if k.rot == Some(Rot::Asleep) { "asleep" } else { "paralyzed" });
            }
        }
        effects::checkup(self);
        self.settle(true)?;
        if self.over() {
            return Ok(());
        }
        self.s.active = opp(p);
        self.begin_turn();
        Ok(())
    }

    fn begin_turn(&mut self) {
        self.s.turn += 1;
        let turn = self.s.turn;
        for pl in self.s.players.iter_mut() {
            pl.supporter = false;
            pl.energy = false;
            pl.retreated = false;
            pl.stadium = false;
            pl.stadium_used = false;
            pl.names_used.clear();
            pl.power_pro = 0;
            pl.black_belt = false;
            pl.kieran = false;
            pl.gladion = false;
            pl.briar = false;
            pl.rocket = false;
            for k in pl.pokes_mut() {
                k.ab_used = false;
                k.fx.retain(|f| f.turn >= turn);
            }
        }
        let p = self.s.active;
        self.emit(|e| {
            e.e = "turn";
            e.p = Some(p);
            e.n = Some(turn as i32);
        });
        if self.draw(p, 1) == 0 {
            self.finish(Some(opp(p)), Reason::DeckOut);
        }
    }

    fn setup(&mut self, first: Option<u8>) -> R {
        let first = match first {
            Some(f) => f,
            None => {
                let w = if self.coin(0) { 0 } else { 1 };
                let o = ["Go first", "Go second"].map(|t| Opt::Text { text: t.into() }).to_vec();
                if self.ask(w, Ask::YesNo, "You won the coin flip", None, o, false)? == Some(0) { w } else { opp(w) }
            }
        };
        self.s.first = Some(first);
        self.s.active = first;
        let mut extra = [0i32; 2];
        for p in 0..2 {
            self.shuffle(p);
            self.draw(p, 7);
        }
        loop {
            let ok = [0u8, 1].map(|p| self.s.count(self.db, &self.s.pl(p).hand, |c| c.is_basic_pokemon()) > 0);
            if ok == [true, true] {
                break;
            }
            for p in 0..2u8 {
                if !ok[p as usize] {
                    for i in self.s.pl(p).hand.clone() {
                        self.ev_card("mulligan", p, i, None);
                    }
                    // The opponent may draw for it only if they did not mulligan as well.
                    if ok[opp(p) as usize] {
                        extra[opp(p) as usize] += 1;
                    }
                }
            }
            for p in 0..2u8 {
                if !ok[p as usize] {
                    self.hand_to_deck(p);
                    self.shuffle(p);
                    self.draw(p, 7);
                }
            }
        }
        for p in [first, opp(first)] {
            let l = self.basics_in_hand(p);
            let i = self.ask_card(p, Ask::SetupActive, "Choose your Active Pokémon", None, &l, false)?.unwrap();
            self.from_hand(p, i);
            self.me(p).active = Some(Poke::new(i, 0));
            self.setup_bench(p)?;
        }
        for p in 0..2 {
            let pl = self.me(p);
            pl.prizes = pl.deck.drain(..6).collect();
        }
        for p in [first, opp(first)] {
            if extra[p as usize] > 0 {
                let n = self.number(p, "Your opponent had no Basic Pokémon. Draw how many extra cards?", None, 0, extra[p as usize])?;
                if n > 0 {
                    self.draw(p, n as usize);
                    self.setup_bench(p)?;
                }
            }
        }
        self.s.phase = Phase::Main;
        for p in 0..2 {
            for u in self.uids(p) {
                self.ev_card("reveal", p, u, None);
            }
        }
        self.begin_turn();
        Ok(())
    }

    fn basics_in_hand(&self, p: u8) -> Vec<Iid> {
        self.s.pl(p).hand.iter().copied().filter(|&i| self.s.def(self.db, i).is_basic_pokemon()).collect()
    }

    fn setup_bench(&mut self, p: u8) -> R {
        while self.s.pl(p).bench.len() < 5 {
            let l = self.basics_in_hand(p);
            let Some(i) = self.ask_card(p, Ask::SetupBench, "Put Basic Pokémon on your Bench", None, &l, true)? else { break };
            self.from_hand(p, i);
            self.me(p).bench.push(Poke::new(i, 0));
        }
        Ok(())
    }

    fn exec(&mut self, a: Action) -> R {
        let p = self.s.active;
        let mut ends = false;
        match a {
            Action::Setup { first } => return self.setup(first),
            Action::Play { card } => {
                self.from_hand(p, card);
                if self.s.def(self.db, card).is_pokemon() {
                    self.to_bench(card);
                    effects::on_bench(self, p, card)?;
                } else {
                    self.ev_card("play", p, card, None);
                    self.s.resolving = Some(card);
                    self.sync_known();
                    effects::play(self, p, card)?;
                    self.s.resolving = None;
                }
            }
            Action::Attach { card, to } => {
                self.from_hand(p, card);
                if self.s.def(self.db, card).is_trainer() {
                    self.attach(card, to);
                } else {
                    self.me(p).energy = true;
                    self.attach(card, to);
                    effects::on_attach(self, p, card, to)?;
                }
            }
            Action::Evolve { card, to } => {
                self.from_hand(p, card);
                self.evolve(card, to);
                effects::on_evolve(self, p, to)?;
            }
            Action::Ability { of } => effects::ability(self, p, of)?,
            Action::HandAbility { card } => effects::hand_ability(self, p, card)?,
            Action::Stadium => ends = effects::use_stadium(self, p)?,
            Action::Retreat => self.retreat(p)?,
            Action::Attack { n } => {
                ends = true;
                let u = self.active_uid(p);
                self.attack(p, n as usize)?;
                self.settle(false)?;
                // Festival Lead. Looked up after the first attack, which may have removed what was blocking it.
                if !self.over() && self.s.stadium_is(self.db, Tr::FestivalGrounds) && self.active_uid(p) == u {
                    let k = self.s.pl(p).active.as_ref().unwrap();
                    let own = self.s.cards[k.top() as usize];
                    let again = self.s.ab(self.db, k) == Some(Ab::FestivalLead) && self.s.can_attack(self.db, p, k, own, n);
                    let src = Some(k.top());
                    if again && self.yes(p, "Festival Lead: use this attack a second time?", src)? {
                        self.attack(p, n as usize)?;
                    }
                }
            }
            Action::End => ends = true,
            Action::Choose { .. } | Action::Done => unreachable!("no open choice"),
        }
        self.settle(false)?;
        if ends && !self.over() {
            self.end_turn()?;
        }
        Ok(())
    }

    fn retreat(&mut self, p: u8) -> R {
        self.me(p).retreated = true;
        let k = self.s.pl(p).active.clone().unwrap();
        let cost = self.s.retreat_cost(self.db, p, &k);
        for e in self.take_energy(p, "Discard an Energy to retreat", Some(k.top()), k.uid(), cost)? {
            self.to_discard(e);
        }
        let l = self.bench_if(p, |_, _| true);
        let u = self.ask_poke(p, Ask::Promote, "Choose your new Active Pokémon", Some(k.top()), &l, false)?.unwrap();
        self.switch_to(p, u);
        Ok(())
    }

    fn attack(&mut self, p: u8, n: usize) -> R {
        let k = self.s.pl(p).active.clone().unwrap();
        let u = k.uid();
        let (card, n) = self.s.attacks(self.db, p, &k)[n];
        let name = self.db.get(card).attacks[n as usize].name.clone();
        self.ev_text("attack", p, Some(u), &name);
        if k.rot == Some(Rot::Confused) && !self.coin(p) {
            self.counters(u, 3);
            return Ok(());
        }
        effects::attack(self, p, u, card, n as usize)?;
        for (e, u) in std::mem::take(&mut self.boomerang) {
            if self.s.poke(u).is_some() && self.s.pl(p).discard.contains(&e) {
                self.from_discard(p, e);
                self.attach(e, u);
            }
        }
        Ok(())
    }

    pub fn can_name(&mut self, p: u8, ab: Ab) -> bool {
        if self.s.pl(p).names_used.contains(&ab) {
            return false;
        }
        self.me(p).names_used.push(ab);
        true
    }
}
