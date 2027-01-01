//! Plain game data. Everything that decides the rest of the game is in here.
use crate::cards::{Ab, Atk, CardDb, CardDef, CardId, Kind, Tr, Ty};
use crate::rng::Rng;
use serde::{Deserialize, Serialize};

/// One physical card in this game.
pub type Iid = u8;
/// A Pokémon in play, named by its bottom card.
pub type Uid = u8;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "a", rename_all = "camelCase")]
pub enum Action {
    Play { card: Iid },
    Attach { card: Iid, to: Uid },
    Evolve { card: Iid, to: Uid },
    Ability { of: Uid },
    HandAbility { card: Iid },
    Stadium,
    Retreat,
    Attack { n: u8 },
    End,
    Choose { i: u8 },
    Done,
    /// Internal: the opening coin flip, draws and setup.
    #[serde(rename = "_setup")]
    Setup { first: Option<u8> },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Rot {
    Asleep,
    Paralyzed,
    Confused,
}

/// Something an attack left on a Pokémon. It works during turn `turn` only.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Fx {
    pub kind: FxKind,
    pub turn: u16,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum FxKind {
    CantAttack,
    CantUse(Atk),
    CantRetreat,
    /// Prevent all damage from and effects of attacks.
    Shield,
    /// Prevent all damage from attacks of Basic Pokémon.
    NoBasic,
    /// 30 less damage from attacks.
    Less30,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Poke {
    /// Bottom (Basic) first.
    pub cards: Vec<Iid>,
    pub energy: Vec<Iid>,
    pub tools: Vec<Iid>,
    pub dmg: i32,
    pub poison: bool,
    pub burn: bool,
    pub rot: Option<Rot>,
    /// Turn it came into play or last evolved. 0 for setup.
    pub since: u16,
    pub ab_used: bool,
    pub fx: Vec<Fx>,
    /// The damage that Knocked it Out came from an opponent's attack.
    pub ko_atk: bool,
}

impl Poke {
    pub fn new(card: Iid, since: u16) -> Self {
        Poke {
            cards: vec![card],
            energy: vec![],
            tools: vec![],
            dmg: 0,
            poison: false,
            burn: false,
            rot: None,
            since,
            ab_used: false,
            fx: vec![],
            ko_atk: false,
        }
    }
    pub fn uid(&self) -> Uid {
        self.cards[0]
    }
    pub fn top(&self) -> Iid {
        *self.cards.last().unwrap()
    }
    /// Leaving the Active Spot or evolving ends conditions and attack effects.
    pub fn clear(&mut self) {
        self.poison = false;
        self.burn = false;
        self.rot = None;
        self.fx.clear();
    }
    pub fn has_fx(&self, kind: FxKind, turn: u16) -> bool {
        self.fx.iter().any(|f| f.kind == kind && f.turn == turn)
    }
    pub fn all_cards(&self) -> impl Iterator<Item = Iid> + '_ {
        self.cards.iter().chain(&self.energy).chain(&self.tools).copied()
    }
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Player {
    pub hand: Vec<Iid>,
    /// Top first.
    pub deck: Vec<Iid>,
    pub prizes: Vec<Iid>,
    /// Newest last.
    pub discard: Vec<Iid>,
    pub active: Option<Poke>,
    pub bench: Vec<Poke>,
    pub supporter: bool,
    pub energy: bool,
    pub retreated: bool,
    pub stadium: bool,
    pub stadium_used: bool,
    /// Item cards can't be played during this turn.
    pub no_items: u16,
    /// Last turn in which one of this player's Pokémon was Knocked Out (not between turns).
    pub ko_turn: u16,
    /// Abilities limited to one per turn by name.
    pub names_used: Vec<Ab>,
    /// Damage bonuses for this turn.
    pub power_pro: u8,
    pub black_belt: bool,
    pub kieran: bool,
    /// This player has searched their deck, so they can work out their Prize cards.
    pub knows_prizes: bool,
}

impl Player {
    pub fn pokes(&self) -> impl Iterator<Item = &Poke> {
        self.active.iter().chain(self.bench.iter())
    }
    pub fn pokes_mut(&mut self) -> impl Iterator<Item = &mut Poke> {
        self.active.iter_mut().chain(self.bench.iter_mut())
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Phase {
    Setup,
    Main,
    Over,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Reason {
    Prizes,
    NoPokemon,
    DeckOut,
    /// Both players won at once. The real game plays Sudden Death; here it is a draw.
    SuddenDeath,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Outcome {
    pub winner: Option<u8>,
    pub reason: Reason,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Ask {
    Take,
    Discard,
    AttachCard,
    AttachTo,
    Damage,
    Heal,
    Promote,
    SwitchOpp,
    Bench,
    EnergyOff,
    From,
    Attack,
    YesNo,
    SetupActive,
    SetupBench,
    Number,
    Order,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "t", rename_all = "camelCase")]
pub enum Opt {
    Card { iid: Iid },
    Pokemon { uid: Uid },
    Energy { iid: Iid, uid: Uid },
    Attack { card: Iid, n: u8 },
    Text { text: String },
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Choice {
    pub player: u8,
    pub kind: Ask,
    pub prompt: String,
    pub source: Option<Iid>,
    pub done: bool,
    pub options: Vec<Opt>,
}

/// An action waiting for an answer. The action is run again from `base` with the
/// answers and random results so far, so card code can be written straight down.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Pending {
    pub base: State,
    pub action: Action,
    pub answers: Vec<u8>,
    pub rolls: Vec<u32>,
    pub emitted: usize,
    /// Every card a player has seen since `base`, also if it was shuffled away again.
    #[serde(with = "hex", default)]
    pub seen: [u128; 2],
    pub choice: Choice,
}

pub const DONE: u8 = 255;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct State {
    /// Card of each iid. Saved by key, see `position.rs`.
    #[serde(skip)]
    pub cards: Vec<CardId>,
    /// iids below this belong to player 0.
    pub split: u8,
    /// Bit i: this player has seen which card iid i is.
    #[serde(with = "hex")]
    pub known: [u128; 2],
    pub players: [Player; 2],
    pub turn: u16,
    pub active: u8,
    pub first: Option<u8>,
    pub phase: Phase,
    pub result: Option<Outcome>,
    pub stadium: Option<(Iid, u8)>,
    pub resolving: Option<Iid>,
    pub rng: Rng,
    pub pending: Option<Box<Pending>>,
}

mod hex {
    use serde::{Deserialize, Deserializer, Serialize, Serializer};
    pub fn serialize<S: Serializer>(v: &[u128; 2], s: S) -> Result<S::Ok, S::Error> {
        v.map(|x| format!("{x:x}")).serialize(s)
    }
    pub fn deserialize<'de, D: Deserializer<'de>>(d: D) -> Result<[u128; 2], D::Error> {
        let v = <[String; 2]>::deserialize(d)?;
        let p = |s: &str| u128::from_str_radix(s, 16).map_err(serde::de::Error::custom);
        Ok([p(&v[0])?, p(&v[1])?])
    }
}

pub fn opp(p: u8) -> u8 {
    1 - p
}

impl State {
    pub fn owner(&self, iid: Iid) -> u8 {
        (iid >= self.split) as u8
    }
    pub fn def<'d>(&self, db: &'d CardDb, iid: Iid) -> &'d CardDef {
        db.get(self.cards[iid as usize])
    }
    pub fn pl(&self, p: u8) -> &Player {
        &self.players[p as usize]
    }
    pub fn knows(&self, viewer: u8, iid: Iid) -> bool {
        self.known[viewer as usize] >> iid & 1 == 1
    }
    /// Who has to act now.
    pub fn to_act(&self) -> Option<u8> {
        match (&self.pending, self.phase) {
            (_, Phase::Over) => None,
            (Some(p), _) => Some(p.choice.player),
            _ => Some(self.active),
        }
    }
    /// Owner and whether it is Active.
    pub fn find(&self, uid: Uid) -> Option<(u8, bool)> {
        let p = self.owner(uid);
        let pl = self.pl(p);
        if pl.active.as_ref().is_some_and(|k| k.uid() == uid) {
            return Some((p, true));
        }
        pl.bench.iter().any(|k| k.uid() == uid).then_some((p, false))
    }
    pub fn poke(&self, uid: Uid) -> Option<&Poke> {
        self.pl(self.owner(uid)).pokes().find(|k| k.uid() == uid)
    }
    pub fn poke_mut(&mut self, uid: Uid) -> Option<&mut Poke> {
        let p = self.owner(uid) as usize;
        self.players[p].pokes_mut().find(|k| k.uid() == uid)
    }
    pub fn pdef<'d>(&self, db: &'d CardDb, k: &Poke) -> &'d CardDef {
        self.def(db, k.top())
    }
    pub fn stadium_is(&self, db: &CardDb, t: Tr) -> bool {
        self.stadium.is_some_and(|(i, _)| self.def(db, i).tr == Some(t))
    }
    /// The Ability that works right now, if any.
    pub fn ab(&self, db: &CardDb, k: &Poke) -> Option<Ab> {
        let d = self.pdef(db, k);
        if d.ab.is_some() && d.is_type(Ty::Colorless) && self.stadium_is(db, Tr::Watchtower) {
            return None;
        }
        d.ab
    }
    pub fn has_ab(&self, db: &CardDb, p: u8, ab: Ab) -> bool {
        self.pl(p).pokes().any(|k| self.ab(db, k) == Some(ab))
    }
    pub fn has_attached(&self, db: &CardDb, k: &Poke, t: Tr) -> usize {
        k.tools.iter().chain(&k.energy).filter(|&&i| self.def(db, i).tr == Some(t)).count()
    }
    pub fn max_hp(&self, db: &CardDb, k: &Poke) -> i32 {
        let d = self.pdef(db, k);
        let mut hp = d.hp;
        if d.stage == 2 && self.stadium_is(db, Tr::GravityMountain) {
            hp -= 30;
        }
        hp += 100 * self.has_attached(db, k, Tr::HerosCape) as i32;
        if d.is_type(Ty::Grass) {
            hp += 20 * self.has_attached(db, k, Tr::GrowingGrass) as i32;
        }
        hp
    }
    pub fn weakness(&self, db: &CardDb, p: u8, k: &Poke) -> Option<Ty> {
        let d = self.pdef(db, k);
        if d.is_type(Ty::Dragon) && self.has_ab(db, opp(p), Ab::FairyZone) {
            return Some(Ty::Psychic);
        }
        d.weakness
    }
    pub fn retreat_cost(&self, db: &CardDb, p: u8, k: &Poke) -> i32 {
        let d = self.pdef(db, k);
        if (d.stage == 0 && self.has_ab(db, p, Ab::Skyliner)) || (d.of("N's ") && self.stadium_is(db, Tr::NsCastle)) {
            return 0;
        }
        let mut c = d.retreat - 2 * self.has_attached(db, k, Tr::AirBalloon) as i32;
        if self.pl(p).active.as_ref().is_some_and(|a| a.uid() == k.uid()) {
            for a in self.players.iter().filter_map(|q| q.active.as_ref()) {
                c += self.has_attached(db, a, Tr::GravityGemstone) as i32;
            }
        }
        c.max(0)
    }
    pub fn bench_max(&self, db: &CardDb, p: u8) -> usize {
        if self.stadium_is(db, Tr::AreaZero) && self.pl(p).pokes().any(|k| self.pdef(db, k).tera) {
            8
        } else {
            5
        }
    }
    pub fn bench_space(&self, db: &CardDb, p: u8) -> usize {
        self.bench_max(db, p).saturating_sub(self.pl(p).bench.len())
    }
    pub fn provides(&self, db: &CardDb, iid: Iid) -> Ty {
        self.def(db, iid).types[0]
    }
    /// The cost to use this attack now.
    pub fn attack_cost<'d>(&self, db: &'d CardDb, p: u8, k: &Poke, n: usize) -> &'d [Ty] {
        let a = &self.pdef(db, k).attacks[n];
        if a.fx == Some(Atk::Trifrost)
            && self.ab(db, k) == Some(Ab::PlasmaBane)
            && self.pl(opp(p)).discard.iter().any(|&i| self.def(db, i).name.contains("Colress"))
        {
            return &[Ty::Colorless];
        }
        &a.cost
    }
    pub fn can_pay(&self, db: &CardDb, k: &Poke, cost: &[Ty]) -> bool {
        if k.energy.len() < cost.len() {
            return false;
        }
        let mut have = [0i32; 10];
        for &e in &k.energy {
            have[self.provides(db, e) as usize] += 1;
        }
        cost.iter().filter(|t| **t != Ty::Colorless).all(|t| {
            have[*t as usize] -= 1;
            have[*t as usize] >= 0
        })
    }
    /// Why this Pokémon can't attack, ignoring Energy.
    pub fn attack_blocked(&self, k: &Poke) -> bool {
        self.turn == 1
            || matches!(k.rot, Some(Rot::Asleep | Rot::Paralyzed))
            || k.has_fx(FxKind::CantAttack, self.turn)
    }
    pub fn can_attack(&self, db: &CardDb, p: u8, k: &Poke, n: usize) -> bool {
        let a = &self.pdef(db, k).attacks[n];
        !self.attack_blocked(k)
            && !a.fx.is_some_and(|f| k.has_fx(FxKind::CantUse(f), self.turn))
            && self.can_pay(db, k, self.attack_cost(db, p, k, n))
    }
    pub fn count(&self, db: &CardDb, zone: &[Iid], f: impl Fn(&CardDef) -> bool) -> usize {
        zone.iter().filter(|&&i| f(self.def(db, i))).count()
    }
    pub fn is_kind(&self, db: &CardDb, iid: Iid, k: Kind) -> bool {
        self.def(db, iid).kind == k
    }
}
