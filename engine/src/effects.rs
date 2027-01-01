//! What each card does, written straight down in printed order.
//!
//! To add a card: run `tools/build_cards.py`, add its name to the list in `cards.rs`,
//! write its effect here, and if it has a condition for use add that in `legal.rs`.
//!
//! "Up to X" allows 0 on attacks and in searches for a described card (the player may
//! fail to find it); on other Trainer cards and Abilities the minimum is 1.
use crate::cards::{Ab, Atk, CardId, Kind, Tr, Ty};
use crate::ctx::{Ctx, R};
use crate::state::*;

// ---- Trainer cards ------------------------------------------------------------------

pub fn play(g: &mut Ctx, p: u8, card: Iid) -> R {
    let db = g.db;
    let d = g.s.def(db, card);
    let o = opp(p);
    let src = Some(card);
    let mut gwynn = 0;
    if d.kind == Kind::Stadium {
        g.leave_stadium()?;
        g.s.stadium = Some((card, p));
        g.me(p).stadium = true;
        g.ev_card("stadium", p, card, None);
        return Ok(());
    }
    if d.kind == Kind::Supporter {
        g.me(p).supporter = true;
        g.me(p).rocket |= d.of("Team Rocket");
    }
    match d.tr.expect("trainer") {
        Tr::Lillies => {
            shuffle_hand_in(g, p);
            let n = if g.s.pl(p).prizes.len() == 6 { 8 } else { 6 };
            g.draw(p, n);
        }
        Tr::Judge => {
            shuffle_hand_in(g, p);
            shuffle_hand_in(g, o);
            g.draw(p, 4);
            g.draw(o, 4);
        }
        Tr::Janine => {
            let mut l = g.uids_if(p, |_, d| d.is_type(Ty::Darkness));
            let mut chosen = vec![];
            while chosen.len() < 2 {
                let Some(u) = g.ask_poke(p, Ask::AttachTo, "Janine: a Darkness Pokémon", src, &l, !chosen.is_empty())? else { break };
                l.retain(|&x| x != u);
                chosen.push(u);
            }
            for u in chosen {
                for e in g.take_from_deck(p, "Janine: a Darkness Energy to attach", src, 1, |c| c.is_energy_of(Ty::Darkness))? {
                    g.attach(e, u);
                    if g.active_uid(p) == Some(u) {
                        g.condition(u, None, true);
                    }
                }
            }
            g.shuffle(p);
        }
        Tr::UnfairStamp => {
            shuffle_hand_in(g, p);
            shuffle_hand_in(g, o);
            g.draw(p, 5);
            g.draw(o, 2);
        }
        Tr::SpecialRedCard => {
            let mut h = std::mem::take(&mut g.me(o).hand);
            for i in (1..h.len()).rev() {
                let j = g.below(i + 1);
                h.swap(i, j);
            }
            g.forget(&h);
            let n = h.len();
            g.me(o).deck.extend(h);
            if n > 0 {
                g.draw(o, 3);
            }
        }
        Tr::Boss => {
            gust(g, p, src, |_| true)?;
        }
        Tr::Lisia => {
            if let Some(u) = gust(g, p, src, |d| d.stage == 0)? {
                g.condition(u, Some(Rot::Confused), false);
            }
        }
        Tr::Crispin => {
            let mut l = g.search(p, |c| c.is_basic_energy());
            let first = g.ask_card(p, Ask::Take, "Crispin: Basic Energy to put into your hand", src, &l, true)?;
            if let Some(a) = first {
                l.retain(|&i| g.s.cards[i as usize] != g.s.cards[a as usize]);
                let second = g.ask_card(p, Ask::AttachCard, "Crispin: Basic Energy of another type to attach", src, &l, true)?;
                g.me(p).deck.retain(|&i| i != a && Some(i) != second);
                g.to_hand(a, true);
                if let Some(b) = second {
                    attach_to(g, p, src, b, |_, _| true)?;
                }
            }
            g.shuffle(p);
        }
        Tr::Rosa => {
            let l = g.uids_if(p, |_, d| d.stage == 2);
            let u = g.ask_poke(p, Ask::AttachTo, "Rosa: choose a Stage 2 Pokémon", src, &l, false)?.unwrap();
            for n in 0..2 {
                let l = in_discard(g, p, |c| c.is_basic_energy());
                let Some(e) = g.ask_card(p, Ask::AttachCard, "Rosa: attach a Basic Energy from your discard pile", src, &l, n > 0)? else { break };
                g.from_discard(p, e);
                g.attach(e, u);
            }
        }
        Tr::Poffin => g.deck_to_bench(p, "Buddy-Buddy Poffin: Basic Pokémon with 70 HP or less", src, 2, |c| c.hp <= 70)?,
        Tr::PreciousTrolley => g.deck_to_bench(p, "Precious Trolley: Basic Pokémon for your Bench", src, 8, |_| true)?,
        Tr::PokePad => g.tutor(p, "Poké Pad: a Pokémon without a Rule Box", src, 1, |c| c.is_pokemon() && !c.ex)?,
        Tr::UltraBall => {
            discard_from_hand(g, p, src, 2)?;
            g.tutor(p, "Ultra Ball: a Pokémon", src, 1, |c| c.is_pokemon())?;
        }
        Tr::SecretBox => {
            discard_from_hand(g, p, src, 3)?;
            let mut got = vec![];
            for (k, t) in [(Kind::Item, "an Item"), (Kind::Tool, "a Pokémon Tool"), (Kind::Supporter, "a Supporter"), (Kind::Stadium, "a Stadium")] {
                got.extend(g.take_from_deck(p, &format!("Secret Box: {t}"), src, 1, |c| c.kind == k)?);
            }
            take_shown(g, p, got);
        }
        Tr::Petrel => g.tutor(p, "Petrel: a Trainer card", src, 1, |c| c.is_trainer())?,
        Tr::Cyrano => g.tutor(p, "Cyrano: up to 3 Pokémon ex", src, 3, |c| c.is_pokemon() && c.ex)?,
        Tr::FightingGong => g.tutor(p, "Fighting Gong: Fighting Energy or a Basic Fighting Pokémon", src, 1, |c| {
            c.is_energy_of(Ty::Fighting) || (c.is_basic_pokemon() && c.is_type(Ty::Fighting))
        })?,
        Tr::Brock => {
            let l = g.search(p, |c| c.is_pokemon());
            if let Some(a) = g.ask_card(p, Ask::Take, "Brock's Scouting: 2 Basic Pokémon or 1 Evolution Pokémon", src, &l, true)? {
                let mut got = vec![a];
                if g.s.def(db, a).stage == 0 {
                    let l: Vec<Iid> = l.into_iter().filter(|&i| i != a && g.s.def(db, i).stage == 0).collect();
                    got.extend(g.ask_card(p, Ask::Take, "Brock's Scouting: a second Basic Pokémon", src, &l, true)?);
                }
                g.me(p).deck.retain(|i| !got.contains(i));
                take_shown(g, p, got);
            } else {
                g.shuffle(p);
            }
        }
        Tr::Hilda => {
            let mut got = g.take_from_deck(p, "Hilda: an Evolution Pokémon", src, 1, |c| c.is_pokemon() && c.stage > 0)?;
            got.extend(g.take_from_deck(p, "Hilda: an Energy card", src, 1, |c| c.kind == Kind::Energy)?);
            take_shown(g, p, got);
        }
        Tr::Colress => {
            let mut got = g.take_from_deck(p, "Colress: a Stadium", src, 1, |c| c.kind == Kind::Stadium)?;
            got.extend(g.take_from_deck(p, "Colress: an Energy card", src, 1, |c| c.kind == Kind::Energy)?);
            take_shown(g, p, got);
        }
        Tr::Pokegear => {
            let top: Vec<Iid> = g.s.pl(p).deck.iter().take(7).copied().collect();
            top.iter().for_each(|&i| g.show(p, i));
            let l: Vec<Iid> = top.into_iter().filter(|&i| g.s.is_kind(db, i, Kind::Supporter)).collect();
            if let Some(i) = g.ask_card(p, Ask::Take, "Pokégear 3.0: a Supporter", src, &l, true)? {
                g.me(p).deck.retain(|&x| x != i);
                g.to_hand(i, true);
            }
            g.shuffle(p);
        }
        Tr::Codebreaking => {
            let l = g.search(p, |_| true);
            let mut got = g.ask_cards(p, Ask::Take, "Codebreaking: 2 cards for the top of your deck", src, l, 2, true)?;
            g.me(p).deck.retain(|i| !got.contains(i));
            g.shuffle(p);
            if got.len() == 2 && g.ask_card(p, Ask::Order, "Codebreaking: which card goes on top?", src, &got, false)? == Some(got[1]) {
                got.swap(0, 1);
            }
            for &i in got.iter().rev() {
                g.me(p).deck.insert(0, i);
                g.show(p, i);
            }
        }
        Tr::CrushingHammer => {
            if g.coin(p) {
                hammer(g, p, src)?;
            }
        }
        Tr::NightStretcher => {
            let l = in_discard(g, p, |c| c.is_pokemon() || c.is_basic_energy());
            let i = g.ask_card(p, Ask::Take, "Night Stretcher: a Pokémon or Basic Energy", src, &l, false)?.unwrap();
            g.from_discard(p, i);
            g.to_hand(i, true);
        }
        Tr::EnergyRecycler => discard_to_deck(g, p, src, "Energy Recycler: Basic Energy to shuffle in", |c| c.is_basic_energy())?,
        Tr::SacredAsh => discard_to_deck(g, p, src, "Sacred Ash: Pokémon to shuffle in", |c| c.is_pokemon())?,
        Tr::BlackBelt => g.me(p).black_belt = true,
        Tr::PowerPro => g.me(p).power_pro += 1,
        Tr::Kieran => {
            let can = !g.s.pl(p).bench.is_empty();
            let t = ["Switch your Active Pokémon", "30 more damage to Active Pokémon ex this turn"];
            let o = t[!can as usize..].iter().map(|t| Opt::Text { text: t.to_string() }).collect();
            let i = g.ask(p, Ask::Number, "Kieran: choose 1", src, o, false)?.unwrap();
            if can && i == 0 {
                switch_self(g, p, src)?;
            } else {
                g.me(p).kieran = true;
            }
        }
        Tr::Switch => switch_self(g, p, src)?,
        Tr::Surfer => {
            switch_self(g, p, src)?;
            let n = 5usize.saturating_sub(g.s.pl(p).hand.len());
            g.draw(p, n);
        }
        Tr::NsPpUp => {
            let l = g.bench_if(p, |_, d| d.of("N's "));
            attach_from_discard(g, p, src, &l, |c| c.is_basic_energy())?;
        }
        Tr::WondrousPatch => {
            let l = g.bench_if(p, |_, d| d.is_type(Ty::Psychic));
            attach_from_discard(g, p, src, &l, |c| c.is_energy_of(Ty::Psychic))?;
        }
        Tr::GlassTrumpet => {
            let mut l = g.bench_if(p, |_, d| d.is_type(Ty::Colorless));
            let mut chosen = vec![];
            while chosen.len() < 2 {
                let Some(u) = g.ask_poke(p, Ask::AttachTo, "Glass Trumpet: a Benched Colorless Pokémon", src, &l, !chosen.is_empty())? else { break };
                l.retain(|&x| x != u);
                chosen.push(u);
            }
            for u in chosen {
                attach_from_discard(g, p, src, &[u], |c| c.is_basic_energy())?;
            }
        }
        Tr::EnergySwitch => {
            let l = g.uids(p);
            let (u, e) = g.ask_energy(p, Ask::EnergyOff, "Energy Switch: Energy to move", src, &l, |c| c.is_basic_energy(), false)?.unwrap();
            let l: Vec<Uid> = l.into_iter().filter(|&x| x != u).collect();
            let to = g.ask_poke(p, Ask::AttachTo, "Energy Switch: move it to", src, &l, false)?.unwrap();
            move_energy(g, u, e, to);
        }
        Tr::Wally => {
            let l = g.uids_if(p, |k, d| k.dmg > 0 && d.mega && d.ex);
            let u = g.ask_poke(p, Ask::Heal, "Wally: a Mega Evolution Pokémon ex to heal", src, &l, false)?.unwrap();
            if g.heal(u, 9999) > 0 {
                for e in std::mem::take(&mut g.s.poke_mut(u).unwrap().energy) {
                    g.to_hand(e, true);
                }
            }
        }
        Tr::IceCream => {
            let u = g.active_uid(p).unwrap();
            g.heal(u, 80);
        }
        Tr::Eri => {
            for i in g.s.pl(o).hand.clone() {
                g.show(p, i);
                g.ev_card("reveal", o, i, None);
            }
            let l: Vec<Iid> = g.s.pl(o).hand.iter().copied().filter(|&i| g.s.is_kind(db, i, Kind::Item)).collect();
            // Both cards were revealed, so at least 1 has to go if there is one.
            let mut l = l;
            for n in 0..2 {
                let Some(i) = g.ask_card(p, Ask::Discard, "Eri: discard an Item from your opponent's hand", src, &l, n > 0)? else { break };
                l.retain(|&x| x != i);
                g.from_hand(o, i);
                g.to_discard(i);
            }
        }
        Tr::Xerosic => {
            let n = g.s.pl(o).hand.len() - 3;
            discard_from_hand(g, o, src, n)?;
        }
        Tr::Dawn => {
            let mut got = vec![];
            for (n, t) in ["Basic", "Stage 1", "Stage 2"].into_iter().enumerate() {
                got.extend(g.take_from_deck(p, &format!("Dawn: a {t} Pokémon"), src, 1, |c| c.is_pokemon() && c.stage as usize == n)?);
            }
            take_shown(g, p, got);
        }
        Tr::AdventureLantern => {
            let mut got = vec![];
            for t in [Ty::Fire, Ty::Lightning] {
                got.extend(g.take_from_deck(p, &format!("Adventure Lantern: a {} Energy", t.name()), src, 1, |c| c.is_energy_of(t))?);
            }
            take_shown(g, p, got);
        }
        Tr::Proton => g.tutor(p, "Proton: up to 3 Basic Team Rocket's Pokémon", src, 3, |c| c.is_basic_pokemon() && c.of("Team Rocket's "))?,
        Tr::Transceiver => g.tutor(p, "Transceiver: a Team Rocket Supporter", src, 1, |c| c.kind == Kind::Supporter && c.name.contains("Team Rocket"))?,
        Tr::EthansAdventure => g.tutor(p, "Ethan's Adventure: Ethan's Pokémon and Fire Energy", src, 3, |c| {
            c.is_energy_of(Ty::Fire) || (c.is_pokemon() && c.of("Ethan's "))
        })?,
        Tr::TeraOrb => g.tutor(p, "Tera Orb: a Tera Pokémon", src, 1, |c| c.is_pokemon() && c.tera)?,
        Tr::BugCatchingSet => peek(g, p, "Bug Catching Set: Grass Pokémon and Grass Energy", src, 7, false, 2, |c| {
            c.is_energy_of(Ty::Grass) || (c.is_pokemon() && c.is_type(Ty::Grass))
        })?,
        Tr::RotoStick => peek(g, p, "Roto-Stick: any Supporters", src, 4, false, 4, |c| c.kind == Kind::Supporter)?,
        Tr::DuskBall => peek(g, p, "Dusk Ball: a Pokémon", src, 7, true, 1, |c| c.is_pokemon())?,
        Tr::Explorer => {
            let n = g.s.pl(p).deck.len().min(6);
            let top: Vec<Iid> = g.me(p).deck.drain(..n).collect();
            top.iter().for_each(|&i| g.show(p, i));
            let got = g.ask_cards(p, Ask::Take, "Explorer's Guidance: 2 cards for your hand", src, top.clone(), 2, true)?;
            for i in top {
                if got.contains(&i) { g.to_hand(i, false) } else { g.to_discard(i) }
            }
        }
        Tr::Salvatore => {
            evolve_from_deck(g, p, src, "Salvatore: a Pokémon without an Ability", |c| c.ability.is_none(), |_| true)?;
            g.shuffle(p);
        }
        Tr::ToolScrapper => {
            for n in 0..2 {
                let mut l = vec![];
                for q in [o, p] {
                    for k in g.s.pl(q).pokes() {
                        l.extend(k.tools.iter().map(|&iid| Opt::Energy { iid, uid: k.uid() }));
                    }
                }
                let Some(i) = g.ask(p, Ask::Discard, "Tool Scrapper: a Pokémon Tool to discard", src, l.clone(), n > 0)? else { break };
                strip(g, &l[i]);
            }
        }
        Tr::Blowtorch => {
            let fire = g.s.pl(p).hand.iter().copied().find(|&i| g.s.def(db, i).is_energy_of(Ty::Fire)).unwrap();
            g.from_hand(p, fire);
            g.to_discard(fire);
            let mut l = vec![];
            for k in g.s.pl(o).pokes() {
                let special = k.energy.iter().filter(|&&e| !g.s.def(db, e).is_basic_energy());
                l.extend(k.tools.iter().chain(special).map(|&iid| Opt::Energy { iid, uid: k.uid() }));
            }
            l.extend(g.s.stadium.map(|x| Opt::Card { iid: x.0 }));
            let i = g.ask(p, Ask::Discard, "Blowtorch: a Tool, a Special Energy or the Stadium", src, l.clone(), false)?.unwrap();
            match &l[i] {
                Opt::Card { .. } => g.leave_stadium()?,
                x => strip(g, x),
            }
        }
        Tr::AZ => {
            let old = g.active_uid(p).unwrap();
            switch_self(g, p, src)?;
            if g.s.pdef(db, g.s.poke(old).unwrap()).ex {
                g.heal(old, 80);
            }
        }
        Tr::Archer => {
            shuffle_hand_in(g, p);
            shuffle_hand_in(g, o);
            g.draw(p, 5);
            g.draw(o, 3);
        }
        Tr::Ariana => draw_to(g, p, crate::legal::ariana(db, &g.s, p)),
        Tr::Giovanni => {
            let l = g.bench_if(p, |_, d| d.of("Team Rocket's "));
            let u = g.ask_poke(p, Ask::Promote, "Giovanni: choose your new Active Pokémon", src, &l, false)?.unwrap();
            g.switch_to(p, u);
            gust(g, p, src, |_| true)?;
        }
        Tr::Iris => {
            discard_from_hand(g, p, src, 1)?;
            draw_to(g, p, 6);
        }
        Tr::RedeemableTicket => {
            let mut z = std::mem::take(&mut g.me(p).prizes);
            g.shuffle_list(&mut z);
            g.forget(&z);
            let n = z.len();
            g.me(p).deck.extend(z);
            g.me(p).prizes = g.me(p).deck.drain(..n).collect();
            g.me(p).knows_prizes = false;
            g.ev_text("effect", p, None, "New Prize cards");
        }
        Tr::RareCandy => {
            let old = g.s.old_basics(db, p);
            let fits = |g: &Ctx, u: Uid, i: Iid| g.s.def(db, i).candy_from.as_ref() == Some(&g.s.pdef(db, g.s.poke(u).unwrap()).name);
            let l: Vec<Iid> = g.s.pl(p).hand.iter().copied().filter(|&i| old.iter().any(|&u| fits(g, u, i))).collect();
            let i = g.ask_card(p, Ask::Take, "Rare Candy: a Stage 2 Pokémon from your hand", src, &l, false)?.unwrap();
            let l: Vec<Uid> = old.into_iter().filter(|&u| fits(g, u, i)).collect();
            let u = g.ask_poke(p, Ask::AttachTo, "Rare Candy: evolve which Pokémon?", src, &l, false)?.unwrap();
            g.from_hand(p, i);
            g.evolve(i, u);
            // The card is done before "when you play this Pokémon to evolve" Abilities start.
            g.to_discard(card);
            g.s.resolving = None;
            return on_evolve(g, p, u);
        }
        Tr::Gladion => g.me(p).gladion = true,
        Tr::Briar => g.me(p).briar = true,
        Tr::Gwynn => {
            for n in 0..2 {
                let l: Vec<Iid> = g.s.pl(p).hand.iter().copied().filter(|&i| { let c = g.s.def(db, i); c.is_pokemon() && !c.ex }).collect();
                let Some(i) = g.ask_card(p, Ask::Discard, "Gwynn: discard a Pokémon to draw 3", src, &l, n > 0)? else { break };
                g.from_hand(p, i);
                g.to_discard(i);
                gwynn += 3;
            }
            g.draw(p, gwynn);
        }
        Tr::MiracleHeadset => discard_to_hand(g, p, "Miracle Headset: a Supporter", src, 2, |c| c.kind == Kind::Supporter)?,
        Tr::LanasAid => discard_to_hand(g, p, "Lana's Aid: a Pokémon without a Rule Box or a Basic Energy", src, 3, |c| {
            (c.is_pokemon() && !c.ex) || c.is_basic_energy()
        })?,
        Tr::ScoopUpCyclone => {
            let l = g.uids(p);
            let u = g.ask_poke(p, Ask::Heal, "Scoop Up Cyclone: a Pokémon to put into your hand", src, &l, false)?.unwrap();
            for i in g.lift(u).unwrap().all_cards() {
                g.to_hand(i, true);
            }
        }
        Tr::MegaSignal => g.tutor(p, "Mega Signal: a Mega Evolution Pokémon ex", src, 1, |c| c.is_pokemon() && c.mega && c.ex)?,
        Tr::Firebreather => g.tutor(p, "Firebreather: up to 7 Fire Energy", src, 7, |c| c.is_energy_of(Ty::Fire))?,
        Tr::EnergySearch => g.tutor(p, "Energy Search: a Basic Energy", src, 1, |c| c.is_basic_energy())?,
        Tr::Tarragon => discard_to_hand(g, p, "Tarragon: a Fighting Pokémon or Fighting Energy", src, 4, |c| {
            (c.is_pokemon() && c.is_type(Ty::Fighting)) || c.is_energy_of(Ty::Fighting)
        })?,
        Tr::EnergyRetrieval => discard_to_hand(g, p, "Energy Retrieval: a Basic Energy", src, 2, |c| c.is_basic_energy())?,
        Tr::Morty => {
            discard_from_hand(g, p, src, 1)?;
            let n = g.s.pl(o).bench.len();
            g.draw(p, n);
        }
        Tr::PrimeCatcher => {
            gust(g, p, src, |_| true)?;
            switch_self(g, p, src)?;
        }
        Tr::Hassel => {
            let d = &g.s.pl(p).deck;
            let top = d[..d.len().min(8)].to_vec();
            top.iter().for_each(|&i| g.show(p, i));
            let got = g.ask_cards(p, Ask::Take, "Hassel: up to 3 cards for your hand", src, top, 3, false)?;
            g.me(p).deck.retain(|i| !got.contains(i));
            for i in got {
                g.to_hand(i, false);
            }
            g.shuffle(p);
        }
        Tr::Lucian => {
            let mut any = false;
            for q in [p, o] {
                let h = std::mem::take(&mut g.me(q).hand);
                any |= !h.is_empty();
                to_bottom(g, q, h);
            }
            if any {
                for q in [p, o] {
                    let n = if g.coin(q) { 6 } else { 3 };
                    g.draw(q, n);
                }
            }
        }
        t => unreachable!("{t:?} is not played"),
    }
    g.to_discard(card);
    Ok(())
}

fn shuffle_hand_in(g: &mut Ctx, p: u8) {
    // Shuffling 0 cards into the deck does not shuffle it.
    if g.hand_to_deck(p) > 0 {
        g.shuffle(p);
    }
}

fn draw_to(g: &mut Ctx, p: u8, n: usize) {
    let n = n.saturating_sub(g.s.pl(p).hand.len());
    g.draw(p, n);
}

/// Look at `n` cards from one end of the deck, take up to `max` that fit, shuffle the rest back.
#[allow(clippy::too_many_arguments)]
fn peek(g: &mut Ctx, p: u8, prompt: &str, src: Option<Iid>, n: usize, bottom: bool, max: usize, f: impl Fn(&crate::cards::CardDef) -> bool) -> R {
    let d = &g.s.pl(p).deck;
    let n = n.min(d.len());
    let seen = if bottom { d[d.len() - n..].to_vec() } else { d[..n].to_vec() };
    seen.iter().for_each(|&i| g.show(p, i));
    let l: Vec<Iid> = seen.into_iter().filter(|&i| f(g.s.def(g.db, i))).collect();
    let got = g.ask_cards(p, Ask::Take, prompt, src, l, max, false)?;
    g.me(p).deck.retain(|i| !got.contains(i));
    take_shown(g, p, got);
    Ok(())
}

/// Shuffle these cards, which are in no zone, and put them under the deck.
fn to_bottom(g: &mut Ctx, p: u8, mut rest: Vec<Iid>) {
    g.shuffle_list(&mut rest);
    g.forget(&rest);
    g.me(p).deck.extend(rest);
}

/// Search the deck for any one card, kept hidden from the opponent.
fn tutor_any(g: &mut Ctx, p: u8, prompt: &str, src: Option<Iid>) -> R {
    for i in g.take_from_deck(p, prompt, src, 1, |_| true)? {
        g.to_hand(i, false);
    }
    g.shuffle(p);
    Ok(())
}

/// "Put up to `max` cards from your discard pile into your hand", at least 1.
fn discard_to_hand(g: &mut Ctx, p: u8, prompt: &str, src: Option<Iid>, max: usize, f: impl Fn(&crate::cards::CardDef) -> bool) -> R {
    let mut l = in_discard(g, p, f);
    for n in 0..max {
        let Some(i) = g.ask_card(p, Ask::Take, prompt, src, &l, n > 0)? else { break };
        l.retain(|&x| x != i);
        g.from_discard(p, i);
        g.to_hand(i, true);
    }
    Ok(())
}

/// Discard an attached Tool or Energy.
fn strip(g: &mut Ctx, x: &Opt) {
    if let Opt::Energy { iid, uid } = *x {
        let k = g.s.poke_mut(uid).unwrap();
        k.energy.retain(|&i| i != iid);
        k.tools.retain(|&i| i != iid);
        g.to_discard(iid);
    }
}

/// Search the deck for a Pokémon that evolves from one of the player's Pokémon that fit, and evolve it.
/// Does not shuffle.
fn evolve_from_deck(g: &mut Ctx, p: u8, src: Option<Iid>, prompt: &str, f: impl Fn(&crate::cards::CardDef) -> bool, to: impl Fn(Uid) -> bool) -> R<Option<Uid>> {
    let db = g.db;
    let on: Vec<(Uid, &str)> = g.s.pl(p).pokes().filter(|k| to(k.uid())).map(|k| (k.uid(), g.s.pdef(db, k).name.as_str())).collect();
    let fits = |c: &crate::cards::CardDef, n: &str| c.evolves_from.as_deref() == Some(n);
    let got = g.take_from_deck(p, prompt, src, 1, |c| f(c) && on.iter().any(|x| fits(c, x.1)))?;
    let Some(&i) = got.first() else { return Ok(None) };
    let l: Vec<Uid> = on.iter().filter(|x| fits(g.s.def(db, i), x.1)).map(|x| x.0).collect();
    let u = g.ask_poke(p, Ask::AttachTo, "Evolve which Pokémon?", src, &l, false)?.unwrap();
    g.evolve(i, u);
    Ok(Some(u))
}

fn take_shown(g: &mut Ctx, p: u8, got: Vec<Iid>) {
    for i in got {
        g.to_hand(i, true);
    }
    g.shuffle(p);
}

fn in_discard(g: &Ctx, p: u8, f: impl Fn(&crate::cards::CardDef) -> bool) -> Vec<Iid> {
    g.s.pl(p).discard.iter().copied().filter(|&i| f(g.s.def(g.db, i))).collect()
}

fn in_hand(g: &Ctx, p: u8, f: impl Fn(&crate::cards::CardDef) -> bool) -> Vec<Iid> {
    g.s.pl(p).hand.iter().copied().filter(|&i| f(g.s.def(g.db, i))).collect()
}

fn discard_from_hand(g: &mut Ctx, p: u8, src: Option<Iid>, n: usize) -> R {
    let h = g.s.pl(p).hand.clone();
    let got = g.ask_cards(p, Ask::Discard, "Discard a card from your hand", src, h, n, true)?;
    for i in got {
        g.from_hand(p, i);
        g.to_discard(i);
    }
    Ok(())
}

fn discard_to_deck(g: &mut Ctx, p: u8, src: Option<Iid>, prompt: &str, f: impl Fn(&crate::cards::CardDef) -> bool) -> R {
    let mut l = in_discard(g, p, f);
    for n in 0..5 {
        let Some(i) = g.ask_card(p, Ask::Take, prompt, src, &l, n > 0)? else { break };
        l.retain(|&x| x != i);
        g.from_discard(p, i);
        g.me(p).deck.push(i);
    }
    g.shuffle(p);
    Ok(())
}

fn attach_to(g: &mut Ctx, p: u8, src: Option<Iid>, e: Iid, f: impl Fn(&Poke, &crate::cards::CardDef) -> bool) -> R {
    let l = g.uids_if(p, f);
    if let Some(u) = g.ask_poke(p, Ask::AttachTo, "Attach the Energy to", src, &l, false)? {
        g.attach(e, u);
    }
    Ok(())
}

fn attach_from_discard(g: &mut Ctx, p: u8, src: Option<Iid>, to: &[Uid], f: impl Fn(&crate::cards::CardDef) -> bool) -> R {
    let l = in_discard(g, p, f);
    let Some(e) = g.ask_card(p, Ask::AttachCard, "Attach an Energy from your discard pile", src, &l, false)? else { return Ok(()) };
    if let Some(u) = g.ask_poke(p, Ask::AttachTo, "Attach the Energy to", src, to, false)? {
        g.from_discard(p, e);
        g.attach(e, u);
    }
    Ok(())
}

fn move_energy(g: &mut Ctx, from: Uid, e: Iid, to: Uid) {
    g.detach(from, e);
    g.s.poke_mut(to).unwrap().energy.push(e);
    let p = g.s.owner(e);
    g.emit(|x| {
        x.e = "moveEnergy";
        x.p = Some(p);
        x.iid = Some(e);
        x.uid = Some(from);
        x.to = Some(to);
    });
}

/// Bring up one of the opponent's Benched Pokémon.
fn gust(g: &mut Ctx, p: u8, src: Option<Iid>, f: impl Fn(&crate::cards::CardDef) -> bool) -> R<Option<Uid>> {
    let l = g.bench_if(opp(p), |_, d| f(d));
    let u = g.ask_poke(p, Ask::SwitchOpp, "Switch in which of your opponent's Benched Pokémon?", src, &l, false)?;
    if let Some(u) = u {
        g.switch_to(opp(p), u);
    }
    Ok(u)
}

fn switch_self(g: &mut Ctx, p: u8, src: Option<Iid>) -> R {
    let l = g.bench_if(p, |_, _| true);
    if let Some(u) = g.ask_poke(p, Ask::Promote, "Choose your new Active Pokémon", src, &l, false)? {
        g.switch_to(p, u);
    }
    Ok(())
}

fn hammer(g: &mut Ctx, p: u8, src: Option<Iid>) -> R {
    let l = g.uids(opp(p));
    if let Some((u, e)) = g.ask_energy(p, Ask::EnergyOff, "Discard an Energy from your opponent's Pokémon", src, &l, |_| true, false)? {
        g.detach(u, e);
        g.to_discard(e);
    }
    Ok(())
}

// ---- Stadiums you use, and things that happen by themselves ---------------------------

/// Returns whether the turn ends.
pub fn use_stadium(g: &mut Ctx, p: u8) -> R<bool> {
    g.me(p).stadium_used = true;
    let (card, _) = g.s.stadium.unwrap();
    let src = Some(card);
    g.ev_card("ability", p, card, None);
    match g.s.def(g.db, card).tr {
        Some(Tr::Academy) => {
            let h = g.s.pl(p).hand.clone();
            let i = g.ask_card(p, Ask::Order, "Academy at Night: a card to put on top of your deck", src, &h, false)?.unwrap();
            g.from_hand(p, i);
            g.me(p).deck.insert(0, i);
            g.ev_card("toDeck", p, i, Some(p));
        }
        Some(Tr::PrismTower) => {
            discard_from_hand(g, p, src, 2)?;
            g.draw(p, 1);
        }
        Some(Tr::Lumiose) => {
            g.deck_to_bench(p, "Lumiose City: a Basic Pokémon for your Bench", src, 1, |_| true)?;
            return Ok(true);
        }
        Some(Tr::SpikemuthGym) => g.tutor(p, "Spikemuth Gym: a Marnie's Pokémon", src, 1, |c| c.is_pokemon() && c.of("Marnie's "))?,
        Some(Tr::SurfingBeach) => {
            let l = g.bench_if(p, |_, d| d.is_type(Ty::Water));
            let u = g.ask_poke(p, Ask::Promote, "Surfing Beach: choose your new Active Pokémon", src, &l, false)?.unwrap();
            g.switch_to(p, u);
        }
        Some(Tr::Factory) => {
            g.draw(p, 2);
        }
        Some(Tr::GrandTree) => {
            let old = g.s.old_basics(g.db, p);
            let u = evolve_from_deck(g, p, src, "Grand Tree: a Stage 1 Pokémon", |c| c.stage == 1, |u| old.contains(&u))?;
            if let Some(u) = u {
                evolve_from_deck(g, p, src, "Grand Tree: a Stage 2 Pokémon", |c| c.stage == 2, |x| x == u)?;
            }
            g.shuffle(p);
        }
        _ => {}
    }
    Ok(false)
}

pub fn end_of_turn(g: &mut Ctx, p: u8) -> R {
    for u in g.uids(p) {
        for e in g.s.poke(u).unwrap().energy.clone() {
            if g.s.def(g.db, e).tr == Some(Tr::Ignition) {
                g.detach(u, e);
                g.to_discard(e);
            }
        }
    }
    let Some(k) = &g.s.pl(p).active else { return Ok(()) };
    if g.s.has_attached(g.db, k, Tr::Powerglass) > 0 {
        let (u, tool) = (k.uid(), k.tools[0]);
        let l = in_discard(g, p, |c| c.is_basic_energy());
        if let Some(e) = g.ask_card(p, Ask::AttachCard, "Powerglass: attach a Basic Energy from your discard pile", Some(tool), &l, true)? {
            g.from_discard(p, e);
            g.attach(e, u);
        }
    }
    Ok(())
}

/// Pokémon Checkup, after the Special Conditions.
pub fn checkup(g: &mut Ctx) {
    let db = g.db;
    let n = [0u8, 1].map(|p| g.s.count_ab(db, p, Ab::FreezingShroud));
    if n == [0, 0] {
        return;
    }
    let l: Vec<Uid> = (0..2).flat_map(|p| g.uids_if(p, |k, d| g.s.ab(db, k).is_some() && d.name != "Froslass")).collect();
    for p in 0..2u8 {
        for &u in &l {
            if n[p as usize] > 0 {
                place(g, p, u, n[p as usize], false);
            }
        }
    }
}

/// Put damage counters by an effect of `p`'s attack or Ability.
fn place(g: &mut Ctx, p: u8, uid: Uid, n: i32, attack: bool) {
    let db = g.db;
    if g.s.owner(uid) != p {
        let Some(k) = g.s.poke(uid) else { return };
        let caged = !g.s.find(uid).unwrap().1 && g.s.stadium_is(db, Tr::BattleCage);
        if caged || (if attack { effect_proof(g, uid) } else { g.s.ab(db, k) == Some(Ab::HideNSneak) }) {
            g.ev_text("effect", opp(p), Some(uid), "Damage counters prevented");
            return;
        }
    }
    g.counters(uid, n);
}

/// After attaching an Energy from the hand for the turn.
pub fn on_attach(g: &mut Ctx, p: u8, card: Iid, to: Uid) -> R {
    let db = g.db;
    if g.s.def(db, card).tr == Some(Tr::Telepathic) && g.s.pdef(db, g.s.poke(to).unwrap()).is_type(Ty::Psychic) && g.s.bench_space(db, p) > 0 && !g.s.pl(p).deck.is_empty() {
        g.deck_to_bench(p, "Telepathic Psychic Energy: Basic Psychic Pokémon", Some(card), 2, |c| c.is_type(Ty::Psychic))?;
    }
    if g.s.def(db, card).tr == Some(Tr::Enriching) {
        g.draw(p, 4);
    }
    Ok(())
}

/// After playing a Pokémon from the hand to the Bench.
pub fn on_bench(g: &mut Ctx, p: u8, uid: Uid) -> R {
    let db = g.db;
    let src = Some(uid);
    match g.s.ab(db, g.s.poke(uid).unwrap()) {
        Some(Ab::LastDitchCatch) if !g.s.pl(p).names_used.contains(&Ab::LastDitchCatch) && !g.s.pl(p).deck.is_empty() => {
            if g.yes(p, "Use Last-Ditch Catch to search for a Supporter?", src)? {
                g.can_name(p, Ab::LastDitchCatch);
                g.ev_text("ability", p, src, "Last-Ditch Catch");
                g.tutor(p, "Last-Ditch Catch: a Supporter", src, 1, |c| c.kind == Kind::Supporter)?;
            }
        }
        Some(Ab::RapidVernier) => {
            if g.yes(p, "Use Rapid Vernier to switch this Pokémon into the Active Spot?", src)? {
                g.ev_text("ability", p, src, "Rapid Vernier");
                g.switch_to(p, uid);
                loop {
                    let l: Vec<Uid> = g.uids(p).into_iter().filter(|&x| x != uid).collect();
                    let Some((u, e)) = g.ask_energy(p, Ask::EnergyOff, "Rapid Vernier: Energy to move to this Pokémon", src, &l, |_| true, true)? else { break };
                    move_energy(g, u, e, uid);
                }
            }
        }
        Some(Ab::SnowSink) if g.s.stadium.is_some() => {
            if g.yes(p, "Use Snow Sink to discard the Stadium?", src)? {
                g.ev_text("ability", p, src, "Snow Sink");
                g.leave_stadium()?;
            }
        }
        Some(Ab::BattleHardened) => {
            for n in 0..2 {
                let l = in_hand(g, p, |c| c.is_energy_of(Ty::Fighting));
                let Some(e) = g.ask_card(p, Ask::AttachCard, "Battle-Hardened: attach a Fighting Energy from your hand?", src, &l, true)? else { break };
                if n == 0 {
                    g.ev_text("ability", p, src, "Battle-Hardened");
                }
                g.from_hand(p, e);
                g.attach(e, uid);
            }
        }
        Some(Ab::RulersRoar) if !g.s.pl(p).deck.is_empty() => {
            if g.yes(p, "Use Ruler's Roar to look at the top 4 cards of your deck?", src)? {
                g.ev_text("ability", p, src, "Ruler's Roar");
                let n = g.s.pl(p).deck.len().min(4);
                let mut top: Vec<Iid> = g.me(p).deck.drain(..n).collect();
                top.iter().for_each(|&i| g.show(p, i));
                let l: Vec<Iid> = top.iter().copied().filter(|&i| g.s.def(db, i).is_basic_energy()).collect();
                if let Some(e) = g.ask_card(p, Ask::AttachCard, "Ruler's Roar: a Basic Energy to attach", src, &l, true)? {
                    top.retain(|&i| i != e);
                    g.attach(e, uid);
                }
                to_bottom(g, p, top);
            }
        }
        _ => {}
    }
    Ok(())
}

/// After evolving from the hand, also with Rare Candy.
pub fn on_evolve(g: &mut Ctx, p: u8, uid: Uid) -> R {
    let db = g.db;
    let src = Some(g.s.poke(uid).unwrap().top());
    match g.s.ab(db, g.s.poke(uid).unwrap()) {
        Some(Ab::PsychicDraw) if !g.s.pl(p).deck.is_empty() => {
            let n = if g.s.pdef(db, g.s.poke(uid).unwrap()).stage == 2 { 3 } else { 2 };
            if g.yes(p, &format!("Use Psychic Draw to draw {n} cards?"), src)? {
                g.ev_text("ability", p, Some(uid), "Psychic Draw");
                g.draw(p, n);
            }
        }
        Some(Ab::PunkUp) if !g.s.pl(p).deck.is_empty() => {
            if g.yes(p, "Use Punk Up to attach up to 5 Darkness Energy from your deck?", src)? {
                g.ev_text("ability", p, Some(uid), "Punk Up");
                for e in g.take_from_deck(p, "Punk Up: Darkness Energy to attach", src, 5, |c| c.is_energy_of(Ty::Darkness))? {
                    attach_to(g, p, src, e, |_, d| d.of("Marnie's "))?;
                }
                g.shuffle(p);
            }
        }
        _ => {}
    }
    if g.s.ab(g.db, g.s.poke(uid).unwrap()) == Some(Ab::HeaveHoCatcher)
        && g.s.pl(opp(p)).bench.iter().any(|k| g.s.ab(db, k) != Some(Ab::HideNSneak))
        && g.yes(p, "Use Heave-Ho Catcher to switch in a Benched Pokémon?", src)?
    {
        g.ev_text("ability", p, Some(uid), "Heave-Ho Catcher");
        gust(g, p, src, |d| d.ab != Some(Ab::HideNSneak))?;
    }
    Ok(())
}

// ---- Abilities ------------------------------------------------------------------------

pub fn hand_ability(g: &mut Ctx, p: u8, card: Iid) -> R {
    // Excited Dive. It is not "played from your hand".
    g.from_hand(p, card);
    g.to_bench(card);
    Ok(())
}

pub fn ability(g: &mut Ctx, p: u8, uid: Uid) -> R {
    let db = g.db;
    let k = g.s.poke_mut(uid).unwrap();
    k.ab_used = true;
    let src = Some(k.top());
    let k = g.s.poke(uid).unwrap();
    let ab = g.s.ab(db, k).unwrap();
    let name = &g.s.pdef(db, k).ability.as_ref().unwrap().name;
    g.ev_text("ability", p, Some(uid), name);
    match ab {
        Ab::ReconDirective => {
            let top: Vec<Iid> = g.s.pl(p).deck.iter().take(2).copied().collect();
            top.iter().for_each(|&i| g.show(p, i));
            let a = g.ask_card(p, Ask::Take, "Recon Directive: put 1 into your hand, the other goes to the bottom", src, &top, false)?.unwrap();
            g.me(p).deck.retain(|i| !top.contains(i));
            g.to_hand(a, false);
            g.me(p).deck.extend(top.into_iter().filter(|&i| i != a));
        }
        Ab::AdrenaBrain => {
            let l = g.uids_if(p, |k, _| k.dmg > 0);
            let from = g.ask_poke(p, Ask::From, "Adrena-Brain: move damage counters from", src, &l, false)?.unwrap();
            let max = (g.s.poke(from).unwrap().dmg / 10).min(3);
            let n = g.number(p, "Adrena-Brain: how many damage counters?", src, 1, max)?;
            let l = g.uids(opp(p));
            let to = g.ask_poke(p, Ask::Damage, "Adrena-Brain: move them to", src, &l, false)?.unwrap();
            g.heal(from, 10 * n);
            place(g, p, to, n, false);
        }
        Ab::RunAwayDraw => {
            if g.draw(p, 3) > 0 {
                let k = g.lift(uid).unwrap();
                g.me(p).deck.extend(k.all_cards());
                g.shuffle(p);
            }
        }
        Ab::FlipTheScript => {
            g.can_name(p, ab);
            g.draw(p, 3);
        }
        Ab::RunErrand => {
            g.can_name(p, ab);
            g.draw(p, 2);
        }
        Ab::MetalMaker => {
            let top: Vec<Iid> = g.s.pl(p).deck.iter().take(4).copied().collect();
            top.iter().for_each(|&i| g.show(p, i));
            let mut rest = vec![];
            for i in top {
                g.me(p).deck.retain(|&x| x != i);
                let to = if g.s.def(db, i).is_energy_of(Ty::Metal) {
                    let l = g.uids(p);
                    g.ask_poke(p, Ask::AttachTo, "Metal Maker: attach a Metal Energy to", src, &l, true)?
                } else {
                    None
                };
                match to {
                    Some(u) => g.attach(i, u),
                    None => rest.push(i),
                }
            }
            to_bottom(g, p, rest);
        }
        Ab::MetallicSignal => g.tutor(p, "Metallic Signal: up to 2 Evolution Metal Pokémon", src, 2, |c| c.is_pokemon() && c.stage > 0 && c.is_type(Ty::Metal))?,
        Ab::Trade => {
            discard_from_hand(g, p, src, 1)?;
            g.draw(p, 2);
        }
        Ab::SubjugatingChains => {
            g.can_name(p, ab);
            let l = g.bench_if(p, |_, d| d.is_type(Ty::Darkness) && d.name != "Pecharunt ex");
            let u = g.ask_poke(p, Ask::Promote, "Subjugating Chains: switch in (it becomes Poisoned)", src, &l, false)?.unwrap();
            g.switch_to(p, u);
            g.condition(u, None, true);
        }
        Ab::TealDance => {
            let l: Vec<Iid> = g.s.pl(p).hand.iter().copied().filter(|&i| g.s.def(db, i).is_energy_of(Ty::Grass)).collect();
            g.from_hand(p, l[0]);
            g.attach(l[0], uid);
            g.draw(p, 1);
        }
        Ab::RipeningCharge => {
            let e = g.s.pl(p).hand.iter().copied().find(|&i| g.s.def(db, i).is_energy_of(Ty::Grass)).unwrap();
            let l = g.uids(p);
            let u = g.ask_poke(p, Ask::AttachTo, "Ripening Charge: attach a Grass Energy to", src, &l, false)?.unwrap();
            g.from_hand(p, e);
            g.attach(e, u);
            g.heal(u, 30);
        }
        Ab::CursedBlast => {
            let n = if g.s.pdef(db, g.s.poke(uid).unwrap()).name == "Dusknoir" { 13 } else { 5 };
            let l = g.uids(opp(p));
            let to = g.ask_poke(p, Ask::Damage, &format!("Cursed Blast: put {n} damage counters on"), src, &l, false)?.unwrap();
            place(g, p, to, n, false);
            let hp = g.s.max_hp(db, g.s.poke(uid).unwrap());
            let k = g.s.poke_mut(uid).unwrap();
            k.dmg = k.dmg.max(hp);
        }
        Ab::LunarCycle => {
            g.can_name(p, ab);
            let e = g.s.pl(p).hand.iter().copied().find(|&i| g.s.def(db, i).is_energy_of(Ty::Fighting)).unwrap();
            g.from_hand(p, e);
            g.to_discard(e);
            g.draw(p, 3);
        }
        Ab::MortalShuriken => {
            let e = in_hand(g, p, |c| c.is_energy_of(Ty::Water))[0];
            g.from_hand(p, e);
            g.to_discard(e);
            let l = g.uids(opp(p));
            let to = g.ask_poke(p, Ask::Damage, "Mortal Shuriken: put 6 damage counters on", src, &l, false)?.unwrap();
            place(g, p, to, 6, false);
        }
        Ab::ChargingUp => {
            let l = in_discard(g, p, |c| c.is_basic_energy());
            let e = g.ask_card(p, Ask::AttachCard, "Charging Up: a Basic Energy from your discard pile", src, &l, false)?.unwrap();
            g.from_discard(p, e);
            g.attach(e, uid);
        }
        Ab::ExcitedTurbo => {
            g.s.poke_mut(uid).unwrap().ab_used = false;
            let e = in_hand(g, p, |c| c.is_energy_of(Ty::Fire))[0];
            let l = g.bench_if(p, |_, d| d.is_type(Ty::Fire));
            let u = g.ask_poke(p, Ask::AttachTo, "Excited Turbo: attach a Fire Energy to", src, &l, false)?.unwrap();
            g.from_hand(p, e);
            g.attach(e, u);
        }
        Ab::StoneArms => {
            let e = in_hand(g, p, |c| c.is_energy_of(Ty::Fighting))[0];
            let l = g.uids_if(p, |_, d| d.is_type(Ty::Fighting));
            let u = g.ask_poke(p, Ask::AttachTo, "Stone Arms: attach a Fighting Energy to", src, &l, false)?.unwrap();
            g.from_hand(p, e);
            g.attach(e, u);
        }
        Ab::FanCall => {
            g.can_name(p, ab);
            g.tutor(p, "Fan Call: up to 3 Colorless Pokémon with 100 HP or less", src, 3, |c| c.is_pokemon() && c.is_type(Ty::Colorless) && c.hp <= 100)?;
        }
        Ab::ChampionsCall => g.tutor(p, "Champion's Call: a Cynthia's Pokémon", src, 1, |c| c.is_pokemon() && c.of("Cynthia's "))?,
        Ab::BondedByTheJourney => g.tutor(p, "Bonded by the Journey: Ethan's Adventure", src, 1, |c| c.tr == Some(Tr::EthansAdventure))?,
        Ab::AttractCustomers => peek(g, p, "Attract Customers: a Supporter", src, 6, false, 1, |c| c.kind == Kind::Supporter)?,
        Ab::BoomBoomGroove => tutor_any(g, p, "Boom Boom Groove: any card", src)?,
        Ab::Teleporter => {
            let k = g.lift(uid).unwrap();
            g.me(p).deck.extend(k.all_cards());
            g.shuffle(p);
        }
        Ab::SinisterSurge => {
            let got = g.take_from_deck(p, "Sinister Surge: a Darkness Energy to attach", src, 1, |c| c.is_energy_of(Ty::Darkness))?;
            let mut to = None;
            for e in got {
                let l = g.bench_if(p, |_, d| d.is_type(Ty::Darkness));
                to = g.ask_poke(p, Ask::AttachTo, "Sinister Surge: attach it to", src, &l, false)?;
                g.attach(e, to.unwrap());
            }
            g.shuffle(p);
            if let Some(u) = to {
                place(g, p, u, 2, false);
            }
        }
        Ab::GoldenFlame => {
            let l = g.bench_if(p, |_, d| d.of("Ethan's "));
            let u = g.ask_poke(p, Ask::AttachTo, "Golden Flame: attach Fire Energy to", src, &l, false)?.unwrap();
            for n in 0..2 {
                let l: Vec<Iid> = g.s.pl(p).hand.iter().copied().filter(|&i| g.s.def(db, i).is_energy_of(Ty::Fire)).collect();
                let Some(e) = g.ask_card(p, Ask::AttachCard, "Golden Flame: a Fire Energy from your hand", src, &l, n > 0)? else { break };
                g.from_hand(p, e);
                g.attach(e, u);
            }
        }
        Ab::SolarTransfer => {
            g.s.poke_mut(uid).unwrap().ab_used = false;
            let l = g.uids(p);
            let (u, e) = g.ask_energy(p, Ask::EnergyOff, "Solar Transfer: a Grass Energy to move", src, &l, |c| c.is_energy_of(Ty::Grass), false)?.unwrap();
            let l: Vec<Uid> = l.into_iter().filter(|&x| x != u).collect();
            let to = g.ask_poke(p, Ask::AttachTo, "Solar Transfer: move it to", src, &l, false)?.unwrap();
            move_energy(g, u, e, to);
        }
        a => unreachable!("{a:?} is not used"),
    }
    Ok(())
}

// ---- Attacks --------------------------------------------------------------------------

#[derive(Clone, Copy, PartialEq)]
enum Hit {
    Normal,
    /// Not affected by Weakness or Resistance.
    Plain,
    /// Not affected by Weakness.
    NoWeak,
    /// Not affected by Resistance.
    NoRes,
    /// Not affected by effects on the opponent's Active Pokémon.
    Pierce,
    PlainPierce,
    /// The same, also for Benched Pokémon.
    PlainPierceAll,
}

/// Damage from an attack by `a` to `to`. Weakness and Resistance count for the Active Pokémon only.
fn hit(g: &mut Ctx, p: u8, a: Uid, to: Uid, base: i32, how: Hit) {
    let (db, s) = (g.db, &g.s);
    let (Some(att), Some(tgt), Some((tp, active))) = (s.poke(a), s.poke(to), s.find(to)) else { return };
    let (ad, td) = (s.pdef(db, att), s.pdef(db, tgt));
    let foe = tp != p;
    let mut d = base;
    if d <= 0 {
        return;
    }
    if att.has_fx(FxKind::Weak20, s.turn) {
        d -= 20;
    }
    if foe && active {
        let me = s.pl(p);
        if !ad.ex {
            d += 80 * me.gladion as i32;
            if td.ex {
                d += 30 * s.has_attached(db, att, Tr::BraveBangle) as i32;
            }
        }
        if ad.stage > 0 && ad.is_type(Ty::Fire) {
            d += 10 * s.count_ab(db, p, Ab::VictoryCheer);
        }
        if ad.future && ad.name != "Iron Crown ex" {
            d += 20 * s.count_ab(db, p, Ab::CobaltCommand);
        }
        if s.ab(db, att) == Some(Ab::AdrenaPower) && s.energy_of(db, att, bit(Ty::Darkness)) > 0 {
            d += 100;
        }
        if ad.of("Cynthia's ") {
            d += 30 * s.count_ab(db, p, Ab::CheerOnToGlory);
        }
        if att.poison {
            d += 40 * s.has_attached(db, att, Tr::BindingMochi) as i32;
        }
        if ad.is_type(Ty::Fighting) {
            d += 30 * me.power_pro as i32;
        }
        if td.ex {
            d += 40 * me.black_belt as i32 + 30 * me.kieran as i32;
        }
        if !matches!(how, Hit::Plain | Hit::PlainPierce | Hit::PlainPierceAll) {
            if how != Hit::NoWeak && s.weakness(db, tp, tgt).is_some_and(|w| ad.is_type(w)) {
                d *= 2;
            }
            if how != Hit::NoRes && td.resistance.is_some_and(|w| ad.is_type(w)) {
                d -= 30;
            }
        }
    }
    let pierce = foe && (how == Hit::PlainPierceAll || (active && matches!(how, Hit::Pierce | Hit::PlainPierce)));
    if pierce && !active && td.tera {
        g.ev_text("effect", tp, Some(to), "Damage prevented");
        return;
    }
    if !pierce {
        let ab = s.ab(db, tgt);
        let stopped = tgt.has_fx(FxKind::Shield, s.turn)
            || (foe && ad.stage == 0 && tgt.has_fx(FxKind::NoBasic, s.turn))
            || (!active && td.tera)
            || (foe && !active && !td.ex && s.has_ab(db, tp, Ab::FlowerCurtain))
            || (foe && !active && s.has_ab(db, tp, Ab::SphericalShield))
            || (foe && ab == Some(Ab::MysteriousRockInn) && ad.ex)
            || (foe && ab == Some(Ab::CornerstoneStance) && s.ab(db, att).is_some());
        if stopped {
            g.ev_text("effect", tp, Some(to), "Damage prevented");
            return;
        }
        if tgt.has_fx(FxKind::Less30, s.turn) {
            d -= 30;
        }
        if ab == Some(Ab::Exoskeleton) {
            d -= 20;
        }
        if foe && td.stage == 0 && td.is_type(Ty::Colorless) && s.has_ab(db, tp, Ab::CurlyWall)
            && s.pl(tp).pokes().filter(|k| s.pdef(db, k).name == "Bouffalant").count() > 1
        {
            d -= 60;
        }
    }
    if d <= 0 {
        return;
    }
    let max = s.max_hp(db, tgt);
    let briar = foe && active && s.pl(p).briar && ad.tera;
    let spikes = if foe && active { s.has_attached(db, tgt, Tr::Spiky) as i32 } else { 0 };
    let ram = tgt.has_fx(FxKind::Ram, s.turn);
    let helmet = if foe && active { 2 * s.has_attached(db, tgt, Tr::LuckyHelmet) } else { 0 };
    let k = g.s.poke_mut(to).unwrap();
    k.dmg += d;
    if foe && k.dmg >= max {
        k.ko_atk = true;
        k.ko_briar |= briar;
    }
    g.ev_poke("damage", to, d);
    if spikes > 0 {
        g.counters(a, 2 * spikes);
    }
    if ram {
        g.counters(a, 6);
    }
    g.draw(tp, helmet);
}

/// Effects of an opponent's attack don't reach this Pokémon.
fn effect_proof(g: &Ctx, uid: Uid) -> bool {
    let (db, s) = (g.db, &g.s);
    let Some((p, active)) = s.find(uid) else { return true };
    let k = s.poke(uid).unwrap();
    let d = s.pdef(db, k);
    k.has_fx(FxKind::Shield, s.turn)
        || s.has_attached(db, k, Tr::Mist) > 0
        || (d.is_type(Ty::Fighting) && s.has_attached(db, k, Tr::RockyFighting) > 0)
        || s.ab(db, k) == Some(Ab::HideNSneak)
        || (d.stage == 0 && d.of("Team Rocket's ") && s.has_ab(db, p, Ab::RepellingVeil))
        || (!active && s.has_ab(db, p, Ab::SphericalShield))
}

fn mark(g: &mut Ctx, uid: Uid, kind: FxKind, turn: u16) {
    if let Some(k) = g.s.poke_mut(uid) {
        k.fx.push(Fx { kind, turn });
    }
}

fn discard_attached(g: &mut Ctx, a: Uid, uid: Uid, e: Iid) {
    g.detach(uid, e);
    g.to_discard(e);
    if uid == a && g.s.def(g.db, e).tr == Some(Tr::Boomerang) {
        g.boomerang.push((e, a));
    }
}

/// Use attack `n` printed on `card` as an attack of Pokémon `a`.
pub fn attack(g: &mut Ctx, p: u8, a: Uid, card: CardId, n: usize) -> R {
    let db = g.db;
    let at = &db.get(card).attacks[n];
    let o = opp(p);
    let turn = g.s.turn;
    let (own_next, opp_next) = (turn + 2, turn + 1);
    let src = g.s.poke(a).map(|k| k.top());
    let base = at.damage;
    let Some(foe) = g.active_uid(o) else { return Ok(()) };
    let Some(fx) = at.fx else {
        hit(g, p, a, foe, base, Hit::Normal);
        return Ok(());
    };
    match fx {
        Atk::PhantomDive => {
            hit(g, p, a, foe, base, Hit::Normal);
            let caged = g.s.stadium_is(db, Tr::BattleCage);
            let l: Vec<Uid> = g.bench_if(o, |_, _| !caged).into_iter().filter(|&u| !effect_proof(g, u)).collect();
            for left in (1..=6).rev() {
                let t = format!("Phantom Dive: place a damage counter ({left} left)");
                if let Some(u) = g.ask_poke(p, Ask::Damage, &t, src, &l, false)? {
                    g.counters(u, 1);
                }
            }
        }
        Atk::ItchyPollen => {
            hit(g, p, a, foe, base, Hit::Normal);
            g.me(o).no_items = opp_next;
        }
        Atk::MindBend => {
            hit(g, p, a, foe, base, Hit::Normal);
            if !effect_proof(g, foe) {
                g.condition(foe, Some(Rot::Confused), false);
            }
        }
        Atk::Dig => {
            hit(g, p, a, foe, base, Hit::Normal);
            if g.coin(p) {
                mark(g, a, FxKind::Shield, opp_next);
            }
        }
        Atk::TenaciousTail => {
            let n = g.uids_if(o, |_, d| d.ex).len() as i32;
            hit(g, p, a, foe, base * n, Hit::Normal);
        }
        Atk::DestructiveDrill | Atk::Shred | Atk::SuperbScissors | Atk::SpikyHopper => hit(g, p, a, foe, base, Hit::Pierce),
        Atk::Demolish | Atk::NebulaBeam | Atk::Swift => hit(g, p, a, foe, base, Hit::PlainPierce),
        Atk::CosmicBeam => {
            if g.s.pl(p).bench.iter().any(|k| g.s.pdef(db, k).name == "Lunatone") {
                hit(g, p, a, foe, base, Hit::Plain);
            }
        }
        Atk::TuckTail => {
            hit(g, p, a, foe, base, Hit::Normal);
            if let Some(k) = g.lift(a) {
                for i in k.all_cards() {
                    g.to_hand(i, true);
                }
            }
        }
        Atk::CruelArrow => snipe(g, p, a, src, 100, 1, false, |_| true)?,
        Atk::Trifrost => {
            discard_all_energy(g, a);
            snipe(g, p, a, src, 110, 3, false, |_| true)?;
        }
        Atk::ThunderRaid => {
            discard_all_energy(g, a);
            snipe(g, p, a, src, 210, 1, true, |d| d.ex)?;
        }
        Atk::SonicRipper => {
            let e = g.s.poke(a).unwrap().energy.clone();
            if !e.is_empty() {
                for i in e {
                    g.detach(a, i);
                    g.me(p).deck.push(i);
                }
                g.shuffle(p);
            }
            snipe(g, p, a, src, 220, 1, false, |_| true)?;
        }
        Atk::IronTackle | Atk::TakeDown | Atk::RecklessCharge | Atk::SlightIntrusion => {
            hit(g, p, a, foe, base, Hit::Normal);
            recoil(g, a, 10);
        }
        Atk::WildPress => {
            hit(g, p, a, foe, base, Hit::Normal);
            recoil(g, a, 70);
        }
        Atk::BounceBack | Atk::PushDown => {
            hit(g, p, a, foe, base, Hit::Normal);
            if !effect_proof(g, foe) {
                let l = g.bench_if(o, |_, _| true);
                if let Some(u) = g.ask_poke(o, Ask::Promote, "Bounce Back: choose your new Active Pokémon", src, &l, false)? {
                    g.switch_to(o, u);
                }
            }
        }
        Atk::MetallicHammer => {
            let e: Vec<Iid> = g.s.poke(a).unwrap().energy.iter().copied().filter(|&i| g.s.units(db, g.s.poke(a).unwrap(), i).mask & bit(Ty::Metal) != 0).collect();
            let mut d = base;
            // Official answer (Chaos Rising FAQ): the bonus counts even with fewer than 3 Metal Energy,
            // which happens when Slowking copies this; then as many as possible are discarded.
            if g.yes(p, "Metallic Hammer: discard 3 Metal Energy for 150 more damage?", src)? {
                for &i in e.iter().take(3) {
                    discard_attached(g, a, a, i);
                }
                d += 150;
            }
            hit(g, p, a, foe, d, Hit::Normal);
        }
        Atk::CallForFamily => {
            if g.s.bench_space(db, p) > 0 && !g.s.pl(p).deck.is_empty() {
                g.deck_to_bench(p, "Call for Family: Basic Pokémon for your Bench", src, 2, |_| true)?;
            }
        }
        Atk::Undermine => {
            hit(g, p, a, foe, base, Hit::Normal);
            for _ in 0..2 {
                mill(g, o);
            }
        }
        Atk::MaximumDrilling => {
            // "Extra" counts from the cost of this attack, however it is being used.
            let extra = g.s.energy_n(db, g.s.poke(a).unwrap()) >= at.cost.len() as i32 + 2;
            hit(g, p, a, foe, base + 130 * extra as i32, Hit::Normal);
        }
        Atk::ProtectCharge => {
            hit(g, p, a, foe, base, Hit::Normal);
            mark(g, a, FxKind::Less30, opp_next);
        }
        Atk::NightJoker => {
            let mut l: Vec<(CardId, u8)> = vec![];
            let mut o = vec![];
            for k in &g.s.pl(p).bench {
                let (id, d) = (g.s.cards[k.top() as usize], g.s.pdef(db, k));
                if d.of("N's ") {
                    for (i, x) in d.attacks.iter().enumerate() {
                        // Copying another Night Joker would only ask the same question again.
                        if x.fx != Some(Atk::NightJoker) && !l.contains(&(id, i as u8)) {
                            l.push((id, i as u8));
                            o.push(Opt::Attack { card: k.top(), n: i as u8 });
                        }
                    }
                }
            }
            if let Some(i) = g.ask(p, Ask::Attack, "Night Joker: use which attack?", src, o, false)? {
                attack(g, p, a, l[i].0, l[i].1 as usize)?;
            }
        }
        Atk::SeekInspiration => {
            if let Some(i) = mill(g, p) {
                let (id, d) = (g.s.cards[i as usize], g.s.def(db, i));
                if d.is_pokemon() && !d.ex {
                    let o = (0..d.attacks.len()).map(|n| Opt::Attack { card: i, n: n as u8 }).collect();
                    if let Some(n) = g.ask(p, Ask::Attack, "Seek Inspiration: use which attack?", src, o, false)? {
                        attack(g, p, a, id, n)?;
                    }
                }
            }
        }
        Atk::IrritatedOutburst => {
            let taken = 6 - g.s.pl(o).prizes.len().min(6) as i32;
            hit(g, p, a, foe, base * taken, Hit::Normal);
        }
        Atk::RampagingThunder | Atk::EonBlade | Atk::PrismEdge | Atk::BloodMoon | Atk::BoundlessPower => {
            hit(g, p, a, foe, base, Hit::Normal);
            mark(g, a, FxKind::CantAttack, own_next);
        }
        Atk::AcceleratingStab | Atk::MegaBrave | Atk::ImpactBlow => {
            hit(g, p, a, foe, base, Hit::Normal);
            mark(g, a, FxKind::CantUse(fx), own_next);
        }
        Atk::RapidFireCombo => {
            let mut d = base;
            while g.coin(p) {
                d += 50;
            }
            hit(g, p, a, foe, d, Hit::Normal);
        }
        Atk::FullMoonRondo => {
            let n = (g.s.pl(0).bench.len() + g.s.pl(1).bench.len()) as i32;
            hit(g, p, a, foe, base + 20 * n, Hit::Normal);
        }
        Atk::MyriadLeafShower => {
            let n: i32 = [a, foe].iter().map(|&u| g.s.energy_n(db, g.s.poke(u).unwrap())).sum();
            hit(g, p, a, foe, base + 30 * n, Hit::Normal);
        }
        Atk::CoordinatedThrowing => {
            let n = g.uids_if(p, |_, d| d.stage == 0).len() as i32;
            hit(g, p, a, foe, base * n, Hit::Normal);
        }
        Atk::IcicleLoop => {
            hit(g, p, a, foe, base, Hit::Normal);
            if let Some((_, e)) = g.ask_energy(p, Ask::EnergyOff, "Icicle Loop: Energy to put into your hand", src, &[a], |_| true, false)? {
                g.detach(a, e);
                g.to_hand(e, true);
            }
        }
        Atk::PowerfulRage => {
            let n = g.s.poke(a).unwrap().dmg / 10;
            hit(g, p, a, foe, base * n, Hit::Normal);
        }
        Atk::CoatedAttack => {
            hit(g, p, a, foe, base, Hit::Normal);
            mark(g, a, FxKind::NoBasic, opp_next);
        }
        Atk::SyrupStorm => {
            let n: i32 = g.s.pl(p).pokes().map(|k| g.s.energy_of(db, k, bit(Ty::Grass))).sum();
            hit(g, p, a, foe, base + 30 * n, Hit::Normal);
        }
        Atk::ComeAndGetYou => {
            let l = in_discard(g, p, |c| c.name == "Duskull");
            for i in l.into_iter().take(3) {
                if g.s.bench_space(db, p) > 0 {
                    g.from_discard(p, i);
                    g.to_bench(i);
                }
            }
        }
        Atk::Sob | Atk::Clutch | Atk::ShadowBind | Atk::BindDown => {
            hit(g, p, a, foe, base, Hit::Normal);
            if !effect_proof(g, foe) {
                mark(g, foe, FxKind::CantRetreat, opp_next);
            }
        }
        Atk::TorrentialPump => {
            hit(g, p, a, foe, base, Hit::Normal);
            if g.s.energy_n(db, g.s.poke(a).unwrap()) >= 3 && g.yes(p, "Torrential Pump: shuffle 3 Energy into your deck for 120 damage to a Benched Pokémon?", src)? {
                let l = g.take_energy(p, "Torrential Pump: Energy to shuffle into your deck", src, a, 3)?;
                g.me(p).deck.extend(l);
                g.shuffle(p);
                snipe(g, p, a, src, 120, 1, true, |_| true)?;
            }
        }
        Atk::BurstRoar => {
            for i in std::mem::take(&mut g.me(p).hand) {
                g.to_discard(i);
            }
            g.draw(p, 6);
        }
        Atk::BellowingThunder => {
            let mut n = 0;
            loop {
                let l = g.uids(p);
                let Some((u, e)) = g.ask_energy(p, Ask::EnergyOff, "Bellowing Thunder: discard a Basic Energy for 70 damage", src, &l, |c| c.is_basic_energy(), true)? else { break };
                discard_attached(g, a, u, e);
                n += 1;
            }
            hit(g, p, a, foe, base * n, Hit::Normal);
        }
        Atk::TalonHunt => {
            hit(g, p, a, foe, base, Hit::Normal);
            if !g.s.pl(p).deck.is_empty() && g.yes(p, "Talon Hunt: search your deck for up to 2 cards?", src)? {
                for i in g.take_from_deck(p, "Talon Hunt: any card", src, 2, |_| true)? {
                    g.to_hand(i, false);
                }
                g.shuffle(p);
            }
        }
        Atk::AuraJab => {
            hit(g, p, a, foe, base, Hit::Normal);
            let l = g.bench_if(p, |_, _| true);
            for _ in 0..3 {
                let Some(e) = in_discard(g, p, |c| c.is_energy_of(Ty::Fighting)).pop() else { break };
                let Some(u) = g.ask_poke(p, Ask::AttachTo, "Aura Jab: attach a Fighting Energy from your discard pile to", src, &l, true)? else { break };
                g.from_discard(p, e);
                g.attach(e, u);
            }
        }
        Atk::DangleTail => {
            let l = in_discard(g, p, |c| c.is_pokemon());
            if let Some(i) = g.ask_card(p, Ask::Take, "Dangle Tail: a Pokémon from your discard pile", src, &l, false)? {
                g.from_discard(p, i);
                g.to_hand(i, true);
            }
        }
        Atk::Tantrum => {
            hit(g, p, a, foe, base, Hit::Normal);
            g.condition(a, Some(Rot::Confused), false);
        }
        Atk::DestinedFight => {
            for u in [a, foe] {
                if u == a || !effect_proof(g, u) {
                    let hp = g.s.max_hp(db, g.s.poke(u).unwrap());
                    let k = g.s.poke_mut(u).unwrap();
                    k.dmg = k.dmg.max(hp);
                    g.ev_text("effect", p, Some(u), "Knocked Out by Destined Fight");
                }
            }
        }
        Atk::Ascension => {
            let name = g.s.pdef(db, g.s.poke(a).unwrap()).name.clone();
            let got = g.take_from_deck(p, "Ascension: evolve this Pokémon into", src, 1, |c| c.evolves_from.as_deref() == Some(&name))?;
            for i in got {
                g.evolve(i, a);
            }
            g.shuffle(p);
        }
        Atk::TeleportationBurst => {
            hit(g, p, a, foe, base, Hit::Normal);
            if !g.s.pl(p).bench.is_empty() && g.yes(p, "Teleportation Burst: switch this Pokémon with a Benched one?", src)? {
                switch_self(g, p, src)?;
            }
        }
        Atk::TradingPlaces | Atk::RunAround | Atk::TeleportationAttack => {
            hit(g, p, a, foe, base, Hit::Normal);
            switch_self(g, p, src)?;
        }
        Atk::RocketFeathers => {
            let mut n = 0;
            loop {
                let l: Vec<Iid> = g.s.pl(p).hand.iter().copied().filter(|&i| { let c = g.s.def(db, i); c.kind == Kind::Supporter && c.name.contains("Team Rocket") }).collect();
                let Some(i) = g.ask_card(p, Ask::Discard, "Rocket Feathers: discard a Team Rocket Supporter for 60 damage", src, &l, true)? else { break };
                g.from_hand(p, i);
                g.to_discard(i);
                n += 1;
            }
            hit(g, p, a, foe, base * n, Hit::Normal);
        }
        Atk::ResentfulRefrain => {
            let n = g.s.pl(o).hand.len() as i32;
            hit(g, p, a, foe, base * n, Hit::Normal);
        }
        Atk::AbsoluteSnow => {
            hit(g, p, a, foe, base, Hit::Normal);
            if !effect_proof(g, foe) {
                g.condition(foe, Some(Rot::Asleep), false);
            }
        }
        Atk::Growl => {
            if !effect_proof(g, foe) {
                mark(g, foe, FxKind::Weak20, opp_next);
            }
        }
        Atk::SlightShift => {
            let l: Vec<Uid> = g.uids(o).into_iter().filter(|&u| !effect_proof(g, u)).collect();
            if l.len() > 1 {
                if let Some((u, e)) = g.ask_energy(p, Ask::EnergyOff, "Slight Shift: an Energy to move", src, &l, |_| true, false)? {
                    let l: Vec<Uid> = l.into_iter().filter(|&x| x != u).collect();
                    let to = g.ask_poke(p, Ask::From, "Slight Shift: move it to", src, &l, false)?.unwrap();
                    move_energy(g, u, e, to);
                }
            }
        }
        Atk::WishGranter => draw_to(g, p, 7),
        Atk::DoubleDraw => {
            g.draw(p, 2);
        }
        Atk::MysteriousSignal => {
            hit(g, p, a, foe, base, Hit::Normal);
            let k = g.s.poke_mut(foe).unwrap();
            k.ko_briar |= k.ko_atk;
        }
        Atk::OrichalcumFang => {
            let on = g.s.pl(p).ko_damage == turn - 1;
            hit(g, p, a, foe, base + 120 * on as i32, Hit::Normal);
        }
        Atk::Kaleidowaltz => {
            let n = 2 * (0..3).filter(|_| g.coin(p)).count();
            if n > 0 {
                for e in g.take_from_deck(p, "Kaleidowaltz: Basic Energy to attach", src, n, |c| c.is_basic_energy())? {
                    attach_to(g, p, src, e, |_, _| true)?;
                }
                g.shuffle(p);
            }
        }
        Atk::EarForce => {
            let n = g.s.energy_n(db, g.s.poke(foe).unwrap());
            hit(g, p, a, foe, base + 80 * n, Hit::Normal);
        }
        Atk::ExplosionY => {
            for e in g.take_energy(p, "Explosion Y: discard 3 Energy", src, a, 3)? {
                g.to_discard(e);
                if g.s.def(db, e).tr == Some(Tr::Boomerang) {
                    g.boomerang.push((e, a));
                }
            }
            snipe(g, p, a, src, 280, 1, false, |_| true)?;
        }
        Atk::SmashingHeadbutt => {
            hit(g, p, a, foe, base, Hit::Normal);
            for e in g.take_energy(p, "Smashing Headbutt: discard 2 Energy", src, a, 2)? {
                g.to_discard(e);
                if g.s.def(db, e).tr == Some(Tr::Boomerang) {
                    g.boomerang.push((e, a));
                }
            }
        }
        Atk::SurpriseAttack => {
            if g.coin(p) {
                hit(g, p, a, foe, base, Hit::Normal);
            }
        }
        Atk::NinjaSpinner => {
            let w: Vec<Iid> = g.s.poke(a).unwrap().energy.iter().copied().filter(|&e| g.s.units(db, g.s.poke(a).unwrap(), e).mask & bit(Ty::Water) != 0).collect();
            let back = g.ask_card(p, Ask::EnergyOff, "Ninja Spinner: put a Water Energy into your hand for 80 more damage?", src, &w, true)?;
            if let Some(e) = back {
                g.detach(a, e);
                g.to_hand(e, true);
            }
            hit(g, p, a, foe, base + 80 * back.is_some() as i32, Hit::Normal);
        }
        Atk::RumblingBees => {
            let n = g.uids_if(p, |_, d| d.name == "Beedrill" || d.name == "Beedrill ex").len() as i32;
            hit(g, p, a, foe, base * n, Hit::Normal);
        }
        Atk::RocketRush => {
            let n = g.s.rockets(db, p);
            hit(g, p, a, foe, base * n, Hit::Normal);
        }
        Atk::StrikeTheSleeper => {
            let l = g.bench_if(o, |k, _| k.dmg > 0);
            if let Some(u) = g.ask_poke(p, Ask::Damage, "Strike the Sleeper: 20 damage for each damage counter on", src, &l, false)? {
                let n = g.s.poke(u).unwrap().dmg / 10;
                hit(g, p, a, u, 20 * n, Hit::Normal);
            }
        }
        Atk::Nutrients => {
            let l = g.uids_if(p, |k, _| k.dmg > 0);
            if let Some(u) = g.ask_poke(p, Ask::Heal, "Nutrients: heal 40 damage from", src, &l, false)? {
                g.heal(u, 40);
            }
        }
        Atk::OilSalvo => {
            let l = g.uids(o);
            let mut n = vec![0; l.len()];
            for left in (1..=6).rev() {
                let t = format!("Oil Salvo: choose a Pokémon for 20 damage ({left} left)");
                let u = g.ask_poke(p, Ask::Damage, &t, src, &l, false)?.unwrap();
                n[l.iter().position(|&x| x == u).unwrap()] += 20;
            }
            for (u, d) in l.into_iter().zip(n) {
                hit(g, p, a, u, d, Hit::Plain);
            }
        }
        Atk::AromaShot => {
            hit(g, p, a, foe, base, Hit::Normal);
            if let Some(k) = g.s.poke_mut(a) {
                k.poison = false;
                k.burn = false;
                k.rot = None;
            }
        }
        Atk::ErasureBall => {
            let mut n = 0;
            while n < 2 {
                let l = g.bench_if(p, |_, _| true);
                let Some((u, e)) = g.ask_energy(p, Ask::EnergyOff, "Erasure Ball: discard an Energy for 60 more damage", src, &l, |_| true, true)? else { break };
                g.detach(u, e);
                g.to_discard(e);
                n += 1;
            }
            hit(g, p, a, foe, base + 60 * n, Hit::Normal);
        }
        Atk::RocketMirror => {
            let l = g.bench_if(p, |k, d| k.dmg > 0 && d.of("Team Rocket's "));
            if !crate::legal::watched(db, &g.s) {
                if let Some(u) = g.ask_poke(p, Ask::From, "Rocket Mirror: move all damage counters from", src, &l, false)? {
                    let n = g.heal(u, 9999) / 10;
                    place(g, p, foe, n, true);
                }
            }
        }
        Atk::GemstoneMimicry => {
            let k = g.s.poke(foe).unwrap();
            let (id, top) = (g.s.cards[k.top() as usize], k.top());
            let d = db.get(id);
            if d.tera {
                let l = (0..d.attacks.len()).map(|n| Opt::Attack { card: top, n: n as u8 }).collect();
                if let Some(n) = g.ask(p, Ask::Attack, "Gemstone Mimicry: use which attack?", src, l, false)? {
                    attack(g, p, a, id, n)?;
                }
            }
        }
        Atk::TerminalPeriod => {
            if g.s.poke(foe).unwrap().dmg == 60 && !effect_proof(g, foe) {
                let hp = g.s.max_hp(db, g.s.poke(foe).unwrap());
                g.s.poke_mut(foe).unwrap().dmg = hp.max(60);
                g.ev_text("effect", p, Some(foe), "Knocked Out by Terminal Period");
            }
        }
        Atk::ClawOfDarkness => {
            hit(g, p, a, foe, base, Hit::Normal);
            let h = g.s.pl(o).hand.clone();
            for &i in &h {
                g.show(p, i);
                g.ev_card("reveal", o, i, None);
            }
            if let Some(i) = g.ask_card(p, Ask::Discard, "Claw of Darkness: discard a card from your opponent's hand", src, &h, false)? {
                g.from_hand(o, i);
                g.to_discard(i);
            }
        }
        Atk::InfernoX => {
            let mut n = 0;
            loop {
                let l = g.uids(p);
                let Some((u, e)) = g.ask_energy(p, Ask::EnergyOff, "Inferno X: discard a Fire Energy for 90 damage", src, &l, |c| c.is_type(Ty::Fire), true)? else { break };
                discard_attached(g, a, u, e);
                n += 1;
            }
            hit(g, p, a, foe, base * n, Hit::Normal);
        }
        Atk::FightingWings => {
            let on = g.s.pdef(db, g.s.poke(foe).unwrap()).ex;
            hit(g, p, a, foe, base + 90 * on as i32, Hit::Normal);
        }
        Atk::MadBite => {
            let n = g.s.poke(foe).unwrap().dmg / 10;
            hit(g, p, a, foe, base + 30 * n, Hit::Normal);
        }
        Atk::AssaultLanding => {
            if g.s.stadium.is_some() {
                hit(g, p, a, foe, base, Hit::Normal);
            }
        }
        Atk::ReadyToRam => {
            hit(g, p, a, foe, base, Hit::Normal);
            mark(g, a, FxKind::Ram, opp_next);
        }
        Atk::TwinShotels => {
            let mut l = g.uids(o);
            let mut got = vec![];
            while got.len() < 2 && !l.is_empty() {
                let u = g.ask_poke(p, Ask::Damage, "Twin Shotels: choose a Pokémon for 50 damage", src, &l, false)?.unwrap();
                l.retain(|&x| x != u);
                got.push(u);
            }
            for u in got {
                hit(g, p, a, u, 50, Hit::PlainPierceAll);
            }
        }
        Atk::Collect | Atk::Filch => {
            g.draw(p, 1);
        }
        Atk::GreedyFang | Atk::RapidDraw => {
            hit(g, p, a, foe, base, Hit::Normal);
            g.draw(p, 2);
        }
        Atk::SummoningJutsu => g.tutor(p, "Summoning Jutsu: up to 3 Pokémon", src, 3, |c| c.is_pokemon())?,
        Atk::FindAFriend => g.tutor(p, "Find a Friend: a Pokémon", src, 1, |c| c.is_pokemon())?,
        Atk::Deceit => g.tutor(p, "Deceit: a Supporter", src, 1, |c| c.kind == Kind::Supporter)?,
        Atk::TraverseTime => g.tutor(p, "Traverse Time: Grass Pokémon and Stadiums", src, 3, |c| {
            c.kind == Kind::Stadium || (c.is_pokemon() && c.is_type(Ty::Grass))
        })?,
        Atk::PuppetPull | Atk::ShinobiBlade => {
            hit(g, p, a, foe, base, Hit::Normal);
            if !g.s.pl(p).deck.is_empty() && g.yes(p, &format!("{}: search your deck for a card?", at.name), src)? {
                tutor_any(g, p, &format!("{}: any card", at.name), src)?;
            }
        }
        Atk::StormEmerald => {
            let n: i32 = g.s.pl(p).pokes().map(|k| g.s.energy_of(db, k, bit(Ty::Fire) | bit(Ty::Lightning))).sum();
            hit(g, p, a, foe, base * n, Hit::Normal);
        }
        Atk::RockHurl => hit(g, p, a, foe, base, Hit::NoRes),
        Atk::CorkscrewDive => {
            hit(g, p, a, foe, base, Hit::Normal);
            if g.s.pl(p).hand.len() < 6 && !g.s.pl(p).deck.is_empty() && g.yes(p, "Corkscrew Dive: draw until you have 6 cards?", src)? {
                draw_to(g, p, 6);
            }
        }
        Atk::DraconicBuster => {
            hit(g, p, a, foe, base, Hit::Normal);
            discard_all_energy(g, a);
        }
        Atk::Torment => {
            hit(g, p, a, foe, base, Hit::Normal);
            if !effect_proof(g, foe) {
                let card = g.s.poke(foe).unwrap().top();
                let n = g.s.def(db, card).attacks.len();
                let l = (0..n).map(|n| Opt::Attack { card, n: n as u8 }).collect();
                if let Some(n) = g.ask(p, Ask::Attack, "Torment: which attack can't be used next turn?", src, l, false)? {
                    mark(g, foe, FxKind::CantUseNumber(n as u8), opp_next);
                }
            }
        }
        Atk::RagingCurse => {
            let n: i32 = g.s.pl(p).bench.iter().filter(|k| g.s.pdef(db, k).of("Cynthia's ")).map(|k| k.dmg / 10).sum();
            hit(g, p, a, foe, base * n, Hit::NoWeak);
        }
        Atk::ShadowBullet | Atk::JettingBlow => {
            hit(g, p, a, foe, base, Hit::Normal);
            snipe(g, p, a, src, if fx == Atk::ShadowBullet { 30 } else { 50 }, 1, true, |_| true)?;
        }
        Atk::Hacking => {
            if !g.s.pl(p).hand.is_empty() {
                discard_from_hand(g, p, src, 1)?;
                discard_from_hand(g, o, src, 1)?;
            }
        }
        Atk::RCommand => {
            let n = g.s.count(db, &g.s.pl(p).discard, |c| c.kind == Kind::Supporter && c.name.contains("Team Rocket"));
            hit(g, p, a, foe, base * n as i32, Hit::Normal);
        }
        Atk::Ember => {
            hit(g, p, a, foe, base, Hit::Normal);
            if let Some((_, e)) = g.ask_energy(p, Ask::EnergyOff, "Ember: discard an Energy", src, &[a], |_| true, false)? {
                discard_attached(g, a, a, e);
            }
        }
        Atk::BuddyBlast => {
            let n = g.s.count(db, &g.s.pl(p).discard, |c| c.tr == Some(Tr::EthansAdventure));
            hit(g, p, a, foe, base + 60 * n as i32, Hit::Normal);
        }
        Atk::ShiningFeathers => {
            hit(g, p, a, foe, base, Hit::Normal);
            for u in g.uids(p) {
                g.heal(u, 50);
            }
        }
        Atk::DarkFrost => {
            let extra = g.s.has_attached(db, g.s.poke(a).unwrap(), Tr::RocketEnergy) > 0;
            hit(g, p, a, foe, base + 60 * extra as i32, Hit::Normal);
        }
        Atk::JungleDump => {
            hit(g, p, a, foe, base, Hit::Normal);
            g.heal(a, 30);
        }
        Atk::PowerfulHand => {
            let n = 2 * g.s.pl(p).hand.len() as i32;
            if n > 0 {
                place(g, p, foe, n, true);
            }
        }
        Atk::FurtiveDrop => place(g, p, foe, 1, true),
        Atk::MatchaSpin => {
            if g.s.count(db, &g.s.pl(p).discard, |c| c.ab == Some(Ab::HideNSneak)) >= 6 {
                for u in g.uids(o) {
                    place(g, p, u, 4, true);
                }
            }
        }
        Atk::VengefulAnchor => {
            let on = g.s.count(db, &g.s.pl(p).discard, |c| c.ab == Some(Ab::HideNSneak)) >= 4;
            hit(g, p, a, foe, base + 140 * on as i32, Hit::Normal);
        }
        Atk::HungryJaws => {
            let on = g.s.poke(a).unwrap().dmg > 0;
            hit(g, p, a, foe, base + 150 * on as i32, Hit::Normal);
        }
        Atk::GaleThrust => {
            let on = g.s.poke(a).unwrap().moved == turn;
            hit(g, p, a, foe, base + 170 * on as i32, Hit::Normal);
        }
        Atk::Whirlpool => {
            hit(g, p, a, foe, base, Hit::Normal);
            if g.coin(p) && !effect_proof(g, foe) {
                if let Some((u, e)) = g.ask_energy(p, Ask::EnergyOff, "Whirlpool: discard an Energy", src, &[foe], |_| true, false)? {
                    discard_attached(g, a, u, e);
                }
            }
        }
        Atk::JewelBreaker => {
            let on = g.s.pdef(db, g.s.poke(foe).unwrap()).tera;
            hit(g, p, a, foe, base + 230 * on as i32, Hit::Normal);
        }
        Atk::WoodHammer => {
            hit(g, p, a, foe, base, Hit::Normal);
            recoil(g, a, 30);
        }
        Atk::Psychic => {
            let n = g.s.energy_n(db, g.s.poke(foe).unwrap());
            hit(g, p, a, foe, base + 30 * n, Hit::Normal);
        }
        Atk::MirrorAttack => {
            let on = g.s.pdef(db, g.s.poke(foe).unwrap()).is_type(Ty::Psychic);
            hit(g, p, a, foe, base + 30 * on as i32, Hit::Normal);
        }
        Atk::EvolutionJammer => {
            hit(g, p, a, foe, base, Hit::Normal);
            g.me(o).no_evolve = opp_next;
        }
        Atk::MirageBarrage => {
            for e in g.take_energy(p, "Mirage Barrage: discard 2 Energy", src, a, 2)? {
                g.to_discard(e);
                if g.s.def(db, e).tr == Some(Tr::Boomerang) {
                    g.boomerang.push((e, a));
                }
            }
            snipe(g, p, a, src, 120, 2, false, |_| true)?;
        }
        Atk::TumblingAttack => {
            let on = g.coin(p);
            hit(g, p, a, foe, base + 20 * on as i32, Hit::Normal);
        }
        Atk::DoTheWave => {
            let n = g.s.pl(p).bench.len() as i32;
            hit(g, p, a, foe, base * n, Hit::Normal);
        }
        Atk::VoltCyclone => {
            hit(g, p, a, foe, base, Hit::Normal);
            let l = g.bench_if(p, |_, _| true);
            if !l.is_empty() {
                if let Some((_, e)) = g.ask_energy(p, Ask::EnergyOff, "Volt Cyclone: an Energy to move", src, &[a], |_| true, false)? {
                    let to = g.ask_poke(p, Ask::AttachTo, "Volt Cyclone: move it to", src, &l, false)?.unwrap();
                    move_energy(g, a, e, to);
                }
            }
        }
        Atk::BouncyCharge => {
            let l = g.bench_if(p, |_, _| true);
            if !l.is_empty() {
                for e in g.take_from_deck(p, "Bouncy-Bounce Charge: an Energy card", src, 1, |c| c.kind == Kind::Energy)? {
                    let u = g.ask_poke(p, Ask::AttachTo, "Attach the Energy to", src, &l, false)?.unwrap();
                    g.attach(e, u);
                }
                g.shuffle(p);
            }
        }
    }
    Ok(())
}

fn recoil(g: &mut Ctx, a: Uid, n: i32) {
    if let Some(k) = g.s.poke_mut(a) {
        k.dmg += n;
        g.ev_poke("damage", a, n);
    }
}

fn mill(g: &mut Ctx, p: u8) -> Option<Iid> {
    if g.s.pl(p).deck.is_empty() {
        return None;
    }
    let i = g.me(p).deck.remove(0);
    g.to_discard(i);
    Some(i)
}

fn discard_all_energy(g: &mut Ctx, a: Uid) {
    for e in g.s.poke(a).unwrap().energy.clone() {
        discard_attached(g, a, a, e);
    }
}

/// Damage to `n` different Pokémon of the opponent, chosen first and then hit.
#[allow(clippy::too_many_arguments)]
fn snipe(g: &mut Ctx, p: u8, a: Uid, src: Option<Iid>, dmg: i32, n: usize, bench_only: bool, f: impl Fn(&crate::cards::CardDef) -> bool) -> R {
    let o = opp(p);
    let mut l = if bench_only { g.bench_if(o, |_, d| f(d)) } else { g.uids_if(o, |_, d| f(d)) };
    let mut got = vec![];
    if l.len() <= n {
        got = std::mem::take(&mut l);
    }
    while got.len() < n && !l.is_empty() {
        let u = g.ask_poke(p, Ask::Damage, &format!("Choose a Pokémon for {dmg} damage"), src, &l, false)?.unwrap();
        l.retain(|&x| x != u);
        got.push(u);
    }
    for u in got {
        hit(g, p, a, u, dmg, Hit::Normal);
    }
    Ok(())
}
