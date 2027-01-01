//! What the player who has to act may do now.
use crate::cards::{Ab, CardDb, Kind, Tr, Ty};
use crate::state::*;

pub fn legal_actions(db: &CardDb, s: &State) -> Vec<Action> {
    let mut v = vec![];
    if s.phase == Phase::Over {
        return v;
    }
    if let Some(p) = &s.pending {
        v.extend((0..p.choice.options.len()).map(|i| Action::Choose { i: i as u8 }));
        if p.choice.done {
            v.push(Action::Done);
        }
        return v;
    }
    let p = s.active;
    let me = s.pl(p);
    let mut seen = vec![];
    for &i in &me.hand {
        let id = s.cards[i as usize];
        if seen.contains(&id) {
            continue;
        }
        seen.push(id);
        let d = db.get(id);
        match d.kind {
            Kind::Pokemon if d.stage == 0 => {
                if s.bench_space(db, p) > 0 {
                    v.push(Action::Play { card: i });
                }
            }
            Kind::Pokemon => {
                if s.turn > 2 {
                    for k in me.pokes().filter(|k| k.since < s.turn && d.evolves_from.as_deref() == Some(&s.pdef(db, k).name)) {
                        v.push(Action::Evolve { card: i, to: k.uid() });
                    }
                }
                if d.ab == Some(Ab::ExcitedDive)
                    && s.bench_space(db, p) > 0
                    && me.pokes().any(|k| { let c = s.pdef(db, k); c.mega && c.is_type(Ty::Colorless) })
                {
                    v.push(Action::HandAbility { card: i });
                }
            }
            Kind::Energy if !me.energy => v.extend(me.pokes().map(|k| Action::Attach { card: i, to: k.uid() })),
            Kind::Energy => {}
            Kind::Tool => v.extend(me.pokes().filter(|k| k.tools.is_empty()).map(|k| Action::Attach { card: i, to: k.uid() })),
            Kind::Item if me.no_items != s.turn && can_play(db, s, p, i) => v.push(Action::Play { card: i }),
            Kind::Supporter if !me.supporter && s.turn != 1 && can_play(db, s, p, i) => v.push(Action::Play { card: i }),
            Kind::Stadium if !me.stadium && !s.stadium.is_some_and(|(c, _)| s.def(db, c).name == d.name) => {
                v.push(Action::Play { card: i })
            }
            _ => {}
        }
    }
    v.extend(me.pokes().filter(|k| can_use(db, s, p, k)).map(|k| Action::Ability { of: k.uid() }));
    if !me.stadium_used {
        let ok = match s.stadium.and_then(|(c, _)| s.def(db, c).tr) {
            Some(Tr::Academy) => !me.hand.is_empty(),
            Some(Tr::PrismTower) => me.hand.len() >= 2 && !me.deck.is_empty(),
            Some(Tr::Lumiose) => !me.deck.is_empty() && s.bench_space(db, p) > 0,
            _ => false,
        };
        if ok {
            v.push(Action::Stadium);
        }
    }
    if let Some(k) = &me.active {
        if !me.retreated
            && !me.bench.is_empty()
            && !matches!(k.rot, Some(Rot::Asleep | Rot::Paralyzed))
            && !k.has_fx(FxKind::CantRetreat, s.turn)
            && k.energy.len() as i32 >= s.retreat_cost(db, p, k)
        {
            v.push(Action::Retreat);
        }
        for n in 0..s.pdef(db, k).attacks.len() {
            if s.can_attack(db, p, k, n) {
                v.push(Action::Attack { n: n as u8 });
            }
        }
    }
    v.push(Action::End);
    v
}

fn can_use(db: &CardDb, s: &State, p: u8, k: &Poke) -> bool {
    let me = s.pl(p);
    let Some(ab) = s.ab(db, k) else { return false };
    if k.ab_used || me.names_used.contains(&ab) {
        return false;
    }
    let deck = !me.deck.is_empty();
    match ab {
        Ab::ReconDirective | Ab::MetalMaker | Ab::MetallicSignal | Ab::RunAwayDraw => deck,
        Ab::AdrenaBrain => k.energy.iter().any(|&e| s.provides(db, e) == Ty::Darkness) && me.pokes().any(|x| x.dmg > 0),
        Ab::FlipTheScript => deck && s.turn > 1 && me.ko_turn == s.turn - 1,
        Ab::Trade => deck && !me.hand.is_empty(),
        Ab::SubjugatingChains => me.bench.iter().any(|x| {
            let d = s.pdef(db, x);
            d.is_type(Ty::Darkness) && d.name != "Pecharunt ex"
        }),
        Ab::RunErrand => deck && me.active.as_ref().is_some_and(|a| a.uid() == k.uid()),
        Ab::CursedBlast => true,
        Ab::TealDance | Ab::RipeningCharge => s.count(db, &me.hand, |c| c.is_energy_of(Ty::Grass)) > 0,
        Ab::LunarCycle => {
            deck && me.pokes().any(|x| s.pdef(db, x).name == "Solrock") && s.count(db, &me.hand, |c| c.is_energy_of(Ty::Fighting)) > 0
        }
        _ => false,
    }
}

/// Trainer cards can't be played when they would do nothing at all.
fn can_play(db: &CardDb, s: &State, p: u8, card: Iid) -> bool {
    let (me, op) = (s.pl(p), s.pl(opp(p)));
    let deck = !me.deck.is_empty();
    let disc = |f: &dyn Fn(&crate::cards::CardDef) -> bool| s.count(db, &me.discard, f) > 0;
    match s.def(db, card).tr.expect("trainer") {
        Tr::Boss => !op.bench.is_empty(),
        Tr::Lisia => op.bench.iter().any(|k| s.pdef(db, k).stage == 0),
        Tr::Rosa => {
            me.prizes.len() > op.prizes.len() && me.pokes().any(|k| s.pdef(db, k).stage == 2) && disc(&|c| c.is_basic_energy())
        }
        Tr::Poffin | Tr::PreciousTrolley => deck && s.bench_space(db, p) > 0,
        Tr::Crispin
        | Tr::PokePad
        | Tr::Petrel
        | Tr::Brock
        | Tr::Pokegear
        | Tr::Cyrano
        | Tr::Codebreaking
        | Tr::FightingGong
        | Tr::Hilda
        | Tr::Colress => deck,
        Tr::Janine => deck && me.pokes().any(|k| s.pdef(db, k).is_type(Ty::Darkness)),
        Tr::UltraBall => deck && me.hand.len() > 2,
        Tr::SecretBox => deck && me.hand.len() > 3,
        Tr::CrushingHammer => op.pokes().any(|k| !k.energy.is_empty()),
        Tr::NightStretcher => disc(&|c| c.is_pokemon() || c.is_basic_energy()),
        Tr::EnergyRecycler => disc(&|c| c.is_basic_energy()),
        Tr::SacredAsh => disc(&|c| c.is_pokemon()),
        Tr::UnfairStamp => s.turn > 1 && me.ko_turn == s.turn - 1,
        Tr::SpecialRedCard => op.prizes.len() <= 3 && !op.hand.is_empty(),
        Tr::NsPpUp => disc(&|c| c.is_basic_energy()) && me.bench.iter().any(|k| s.pdef(db, k).of("N's ")),
        Tr::EnergySwitch => {
            !me.bench.is_empty() && me.pokes().any(|k| k.energy.iter().any(|&e| s.def(db, e).is_basic_energy()))
        }
        Tr::GlassTrumpet => {
            me.pokes().any(|k| s.pdef(db, k).tera)
                && me.bench.iter().any(|k| s.pdef(db, k).is_type(Ty::Colorless))
                && disc(&|c| c.is_basic_energy())
        }
        Tr::WondrousPatch => disc(&|c| c.is_energy_of(Ty::Psychic)) && me.bench.iter().any(|k| s.pdef(db, k).is_type(Ty::Psychic)),
        Tr::Wally => me.pokes().any(|k| k.dmg > 0 && { let d = s.pdef(db, k); d.mega && d.ex }),
        Tr::IceCream => me.active.as_ref().is_some_and(|k| k.dmg > 0 && k.energy.len() >= 3),
        Tr::Switch | Tr::Surfer => !me.bench.is_empty(),
        Tr::Eri => !op.hand.is_empty(),
        Tr::Xerosic => op.hand.len() > 3,
        _ => true,
    }
}
