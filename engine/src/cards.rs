//! Printed card facts (`cards/cards.json`) and the names that link them to code in `effects.rs`.
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

pub type CardId = u16;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Ty {
    Grass,
    Fire,
    Water,
    Lightning,
    Psychic,
    Fighting,
    Darkness,
    Metal,
    Dragon,
    Colorless,
}

impl Ty {
    pub fn name(self) -> String {
        format!("{self:?}")
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Kind {
    Pokemon,
    Item,
    Tool,
    Supporter,
    Stadium,
    Energy,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AttackDef {
    pub name: String,
    pub cost: Vec<Ty>,
    pub damage: i32,
    pub shown: String,
    pub text: String,
    #[serde(skip)]
    pub fx: Option<Atk>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AbilityDef {
    pub name: String,
    pub text: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CardDef {
    pub key: String,
    pub name: String,
    pub img: String,
    #[serde(default)]
    pub mark: Option<String>,
    pub kind: Kind,
    #[serde(default)]
    pub text: String,
    #[serde(default)]
    pub types: Vec<Ty>,
    /// 0 Basic, 1 Stage 1, 2 Stage 2.
    #[serde(default)]
    pub stage: u8,
    #[serde(default)]
    pub hp: i32,
    #[serde(default)]
    pub retreat: i32,
    #[serde(default)]
    pub evolves_from: Option<String>,
    #[serde(default)]
    pub weakness: Option<Ty>,
    #[serde(default)]
    pub resistance: Option<Ty>,
    #[serde(default)]
    pub ex: bool,
    #[serde(default)]
    pub mega: bool,
    #[serde(default)]
    pub tera: bool,
    #[serde(default)]
    pub ace: bool,
    #[serde(default)]
    pub future: bool,
    /// The Basic Pokémon under this Stage 2, for Rare Candy.
    #[serde(skip)]
    pub candy_from: Option<String>,
    /// Basic Energy.
    #[serde(default)]
    pub basic: bool,
    #[serde(default)]
    pub attacks: Vec<AttackDef>,
    #[serde(default)]
    pub ability: Option<AbilityDef>,
    #[serde(skip)]
    pub ab: Option<Ab>,
    #[serde(skip)]
    pub tr: Option<Tr>,
}

impl CardDef {
    pub fn is_pokemon(&self) -> bool {
        self.kind == Kind::Pokemon
    }
    pub fn is_basic_pokemon(&self) -> bool {
        self.is_pokemon() && self.stage == 0
    }
    pub fn is_basic_energy(&self) -> bool {
        self.kind == Kind::Energy && self.basic
    }
    pub fn is_type(&self, t: Ty) -> bool {
        self.types.contains(&t)
    }
    pub fn is_energy_of(&self, t: Ty) -> bool {
        self.is_basic_energy() && self.is_type(t)
    }
    pub fn is_trainer(&self) -> bool {
        !matches!(self.kind, Kind::Pokemon | Kind::Energy)
    }
    /// Owner's Pokémon ("N's", "Lillie's", ...).
    pub fn of(&self, owner: &str) -> bool {
        self.name.starts_with(owner)
    }
    pub fn prizes(&self) -> usize {
        match (self.ex, self.mega) {
            (true, true) => 3,
            (true, false) => 2,
            _ => 1,
        }
    }
}

macro_rules! names {
    ($(#[$m:meta])* $E:ident { $($v:ident = $s:literal),* $(,)? }) => {
        $(#[$m])*
        #[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
        pub enum $E { $($v),* }
        impl $E {
            pub fn parse(s: &str) -> Option<$E> {
                match s { $($s => Some($E::$v),)* _ => None }
            }
        }
    };
}

names!(
    /// Abilities.
    Ab {
        ReconDirective = "Recon Directive",
        AdrenaBrain = "Adrena-Brain",
        RunAwayDraw = "Run Away Draw",
        LastDitchCatch = "Last-Ditch Catch",
        FlipTheScript = "Flip the Script",
        MetalMaker = "Metal Maker",
        MetallicSignal = "Metallic Signal",
        FlowerCurtain = "Flower Curtain",
        Trade = "Trade",
        SubjugatingChains = "Subjugating Chains",
        RunErrand = "Run Errand",
        FairyZone = "Fairy Zone",
        Skyliner = "Skyliner",
        TealDance = "Teal Dance",
        RapidVernier = "Rapid Vernier",
        SnowSink = "Snow Sink",
        ExcitedDive = "Excited Dive",
        HeaveHoCatcher = "Heave-Ho Catcher",
        LunarCycle = "Lunar Cycle",
        PlasmaBane = "Plasma Bane",
        MysteriousRockInn = "Mysterious Rock Inn",
        RipeningCharge = "Ripening Charge",
        CursedBlast = "Cursed Blast",
        CornerstoneStance = "Cornerstone Stance",
        RulersRoar = "Ruler's Roar",
        MemoryHelix = "Memory Helix",
        Damp = "Damp",
        ChampionsCall = "Champion's Call",
        PunkUp = "Punk Up",
        BondedByTheJourney = "Bonded by the Journey",
        GoldenFlame = "Golden Flame",
        RepellingVeil = "Repelling Veil",
        CheerOnToGlory = "Cheer On to Glory",
        WildGrowth = "Wild Growth",
        SolarTransfer = "Solar Transfer",
        PsychicDraw = "Psychic Draw",
        HideNSneak = "Hide 'n' Sneak",
        SinisterSurge = "Sinister Surge",
        FestivalLead = "Festival Lead",
        AceNullifier = "ACE Nullifier",
        VictoryCheer = "Victory Cheer",
        SphericalShield = "Spherical Shield",
        AttractCustomers = "Attract Customers",
        SeasonedSkill = "Seasoned Skill",
        BoomBoomGroove = "Boom Boom Groove",
        FreezingShroud = "Freezing Shroud",
        Initialization = "Initialization",
        Teleporter = "Teleporter",
        Exoskeleton = "Exoskeleton",
        MortalShuriken = "Mortal Shuriken",
        WatchfulEye = "Watchful Eye",
        ChargingUp = "Charging Up",
        PowerSaver = "Power Saver",
        Agile = "Agile",
        ExcitedTurbo = "Excited Turbo",
        StoneArms = "Stone Arms",
        BattleHardened = "Battle-Hardened",
        FanCall = "Fan Call",
        CurlyWall = "Curly Wall",
        CobaltCommand = "Cobalt Command",
        AdrenaPower = "Adrena-Power",
    }
);

names!(
    /// Trainer cards and Special Energy.
    Tr {
        Lillies = "Lillie's Determination",
        Boss = "Boss's Orders",
        Crispin = "Crispin",
        Rosa = "Rosa's Encouragement",
        Judge = "Judge",
        Janine = "Janine's Secret Art",
        Poffin = "Buddy-Buddy Poffin",
        PokePad = "Poké Pad",
        CrushingHammer = "Crushing Hammer",
        UltraBall = "Ultra Ball",
        NightStretcher = "Night Stretcher",
        UnfairStamp = "Unfair Stamp",
        RiskyRuins = "Risky Ruins",
        Petrel = "Team Rocket's Petrel",
        Brock = "Brock's Scouting",
        SpecialRedCard = "Special Red Card",
        Pokegear = "Pokégear 3.0",
        PreciousTrolley = "Precious Trolley",
        EnergyRecycler = "Energy Recycler",
        Watchtower = "Team Rocket's Watchtower",
        GravityMountain = "Gravity Mountain",
        BlackBelt = "Black Belt's Training",
        Cyrano = "Cyrano",
        NsPpUp = "N's PP Up",
        SecretBox = "Secret Box",
        BindingMochi = "Binding Mochi",
        NsCastle = "N's Castle",
        Codebreaking = "Ciphermaniac's Codebreaking",
        EnergySwitch = "Energy Switch",
        GlassTrumpet = "Glass Trumpet",
        LilliesPearl = "Lillie's Pearl",
        AreaZero = "Area Zero Underdepths",
        Wally = "Wally's Compassion",
        FightingGong = "Fighting Gong",
        PowerPro = "Premium Power Pro",
        Switch = "Switch",
        AirBalloon = "Air Balloon",
        Kieran = "Kieran",
        IceCream = "Jumbo Ice Cream",
        Surfer = "Surfer",
        WondrousPatch = "Wondrous Patch",
        SacredAsh = "Sacred Ash",
        Powerglass = "Powerglass",
        Academy = "Academy at Night",
        Telepathic = "Telepathic Psychic Energy",
        Boomerang = "Boomerang Energy",
        Eri = "Eri",
        Hilda = "Hilda",
        Colress = "Colress's Tenacity",
        Lisia = "Lisia's Appeal",
        Xerosic = "Xerosic's Machinations",
        GravityGemstone = "Gravity Gemstone",
        HerosCape = "Hero's Cape",
        FestivalGrounds = "Festival Grounds",
        PrismTower = "Prism Tower",
        Lumiose = "Lumiose City",
        GrowingGrass = "Growing Grass Energy",
        Mist = "Mist Energy",
        Spiky = "Spiky Energy",
        NighttimeMine = "Nighttime Mine",
        ToolScrapper = "Tool Scrapper",
        AZ = "AZ's Tranquility",
        Bubbly = "Bubbly Water Energy",
        AdventureLantern = "Adventure Lantern",
        Pyroduct = "Legendary Pyroduct",
        PowerWeight = "Cynthia's Power Weight",
        EthansAdventure = "Ethan's Adventure",
        SpikemuthGym = "Spikemuth Gym",
        Archer = "Team Rocket's Archer",
        Ariana = "Team Rocket's Ariana",
        Factory = "Team Rocket's Factory",
        Giovanni = "Team Rocket's Giovanni",
        Proton = "Team Rocket's Proton",
        Transceiver = "Team Rocket's Transceiver",
        RocketEnergy = "Team Rocket's Energy",
        Iris = "Iris's Fighting Spirit",
        RedeemableTicket = "Redeemable Ticket",
        ForestOfVitality = "Forest of Vitality",
        RareCandy = "Rare Candy",
        Gladion = "Gladion's Final Battle",
        Gwynn = "Gwynn",
        BattleCage = "Battle Cage",
        Blowtorch = "Blowtorch",
        Dawn = "Dawn",
        RockyFighting = "Rocky Fighting Energy",
        RotoStick = "Roto-Stick",
        GrandTree = "Grand Tree",
        CounterGain = "Counter Gain",
        DuskBall = "Dusk Ball",
        MiracleHeadset = "Miracle Headset",
        TeraOrb = "Tera Orb",
        Enriching = "Enriching Energy",
        Explorer = "Explorer's Guidance",
        Salvatore = "Salvatore",
        NeoUpper = "Neo Upper Energy",
        BugCatchingSet = "Bug Catching Set",
        JammingTower = "Jamming Tower",
        LanasAid = "Lana's Aid",
        ScoopUpCyclone = "Scoop Up Cyclone",
        Legacy = "Legacy Energy",
        BraveBangle = "Brave Bangle",
        Ignition = "Ignition Energy",
        Briar = "Briar",
        PrismEnergy = "Prism Energy",
        MegaSignal = "Mega Signal",
        SurfingBeach = "Surfing Beach",
        Firebreather = "Firebreather",
        EnergySearch = "Energy Search",
        Tarragon = "Tarragon",
        EnergyRetrieval = "Energy Retrieval",
        Morty = "Morty's Conviction",
        PrimeCatcher = "Prime Catcher",
        Hassel = "Hassel",
        Lucian = "Lucian",
        LuckyHelmet = "Lucky Helmet",
    }
);

names!(
    /// Attacks that do more than their printed damage.
    Atk {
        PhantomDive = "Phantom Dive",
        ItchyPollen = "Itchy Pollen",
        MindBend = "Mind Bend",
        Dig = "Dig",
        TenaciousTail = "Tenacious Tail",
        DestructiveDrill = "Destructive Drill",
        TuckTail = "Tuck Tail",
        CruelArrow = "Cruel Arrow",
        IronTackle = "Iron Tackle",
        BounceBack = "Bounce Back",
        MetallicHammer = "Metallic Hammer",
        CallForFamily = "Call for Family",
        Undermine = "Undermine",
        MaximumDrilling = "Maximum Drilling",
        ProtectCharge = "Protect Charge",
        NightJoker = "Night Joker",
        IrritatedOutburst = "Irritated Outburst",
        Shred = "Shred",
        RampagingThunder = "Rampaging Thunder",
        RapidFireCombo = "Rapid-Fire Combo",
        FullMoonRondo = "Full Moon Rondo",
        EonBlade = "Eon Blade",
        MyriadLeafShower = "Myriad Leaf Shower",
        PrismEdge = "Prism Edge",
        CoordinatedThrowing = "Coordinated Throwing",
        IcicleLoop = "Icicle Loop",
        Sob = "Sob",
        Clutch = "Clutch",
        ShadowBind = "Shadow Bind",
        PowerfulRage = "Powerful Rage",
        CoatedAttack = "Coated Attack",
        SyrupStorm = "Syrup Storm",
        ComeAndGetYou = "Come and Get You",
        TorrentialPump = "Torrential Pump",
        BurstRoar = "Burst Roar",
        BellowingThunder = "Bellowing Thunder",
        TalonHunt = "Talon Hunt",
        AcceleratingStab = "Accelerating Stab",
        AuraJab = "Aura Jab",
        MegaBrave = "Mega Brave",
        CosmicBeam = "Cosmic Beam",
        WildPress = "Wild Press",
        SonicRipper = "Sonic Ripper",
        DangleTail = "Dangle Tail",
        SeekInspiration = "Seek Inspiration",
        Trifrost = "Trifrost",
        ThunderRaid = "Thunder Raid",
        Tantrum = "Tantrum",
        DestinedFight = "Destined Fight",
        Ascension = "Ascension",
        SuperbScissors = "Superb Scissors",
        BouncyCharge = "Bouncy-Bounce Charge",
        Demolish = "Demolish",
        TeleportationBurst = "Teleportation Burst",
        RocketFeathers = "Rocket Feathers",
        ResentfulRefrain = "Resentful Refrain",
        AbsoluteSnow = "Absolute Snow",
        Growl = "Growl",
        SlightShift = "Slight Shift",
        Collect = "Collect",
        Filch = "Filch",
        SummoningJutsu = "Summoning Jutsu",
        StormEmerald = "Storm Emerald",
        RockHurl = "Rock Hurl",
        CorkscrewDive = "Corkscrew Dive",
        DraconicBuster = "Draconic Buster",
        Deceit = "Deceit",
        Torment = "Torment",
        RagingCurse = "Raging Curse",
        ShadowBullet = "Shadow Bullet",
        JettingBlow = "Jetting Blow",
        Hacking = "Hacking",
        RCommand = "R Command",
        Ember = "Ember",
        BuddyBlast = "Buddy Blast",
        ShiningFeathers = "Shining Feathers",
        DarkFrost = "Dark Frost",
        TradingPlaces = "Trading Places",
        RunAround = "Run Around",
        TeleportationAttack = "Teleportation Attack",
        TraverseTime = "Traverse Time",
        BindDown = "Bind Down",
        JungleDump = "Jungle Dump",
        PowerfulHand = "Powerful Hand",
        PushDown = "Push Down",
        PuppetPull = "Puppet Pull",
        VengefulAnchor = "Vengeful Anchor",
        FurtiveDrop = "Furtive Drop",
        MatchaSpin = "Matcha Spin",
        RecklessCharge = "Reckless Charge",
        GreedyFang = "Greedy Fang",
        HungryJaws = "Hungry Jaws",
        GaleThrust = "Gale Thrust",
        SpikyHopper = "Spiky Hopper",
        NebulaBeam = "Nebula Beam",
        RapidDraw = "Rapid Draw",
        Whirlpool = "Whirlpool",
        JewelBreaker = "Jewel Breaker",
        WoodHammer = "Wood Hammer",
        SlightIntrusion = "Slight Intrusion",
        Psychic = "Psychic",
        MirrorAttack = "Mirror Attack",
        EvolutionJammer = "Evolution Jammer",
        ShinobiBlade = "Shinobi Blade",
        MirageBarrage = "Mirage Barrage",
        FindAFriend = "Find a Friend",
        TumblingAttack = "Tumbling Attack",
        DoTheWave = "Do the Wave",
        BloodMoon = "Blood Moon",
        VoltCyclone = "Volt Cyclone",
        WishGranter = "Wish Granter",
        Swift = "Swift",
        MysteriousSignal = "Mysterious Signal",
        OrichalcumFang = "Orichalcum Fang",
        ImpactBlow = "Impact Blow",
        Kaleidowaltz = "Kaleidowaltz",
        EarForce = "Ear Force",
        ExplosionY = "Explosion Y",
        SurpriseAttack = "Surprise Attack",
        NinjaSpinner = "Ninja Spinner",
        RumblingBees = "Rumbling Bees",
        StrikeTheSleeper = "Strike the Sleeper",
        TakeDown = "Take Down",
        RocketRush = "Rocket Rush",
        Nutrients = "Nutrients",
        OilSalvo = "Oil Salvo",
        AromaShot = "Aroma Shot",
        ErasureBall = "Erasure Ball",
        RocketMirror = "Rocket Mirror",
        GemstoneMimicry = "Gemstone Mimicry",
        TerminalPeriod = "Terminal Period",
        ClawOfDarkness = "Claw of Darkness",
        InfernoX = "Inferno X",
        FightingWings = "Fighting Wings",
        DoubleDraw = "Double Draw",
        MadBite = "Mad Bite",
        AssaultLanding = "Assault Landing",
        BoundlessPower = "Boundless Power",
        ReadyToRam = "Ready to Ram",
        SmashingHeadbutt = "Smashing Headbutt",
        TwinShotels = "Twin Shotels",
    }
);

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DeckCard {
    pub count: u8,
    pub name: String,
    pub set: String,
    pub number: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Deck {
    pub id: String,
    pub name: String,
    #[serde(default)]
    pub result: String,
    #[serde(default)]
    pub format: String,
    #[serde(default)]
    pub source: String,
    pub cards: Vec<DeckCard>,
}

#[derive(Clone)]
pub struct CardDb {
    pub cards: Vec<CardDef>,
    by_key: HashMap<String, CardId>,
    /// Other printings of Pokémon the engine has.
    printings: HashMap<String, String>,
    pub decks: Vec<Deck>,
    /// Habits of the bots for each card, found by tools in self-play: added to how much they
    /// want to play it, to use its Ability, and to have it. See `examples/habits.rs`.
    pub habits: Vec<[f32; 3]>,
}

impl CardDb {
    pub fn bundled() -> Self {
        Self::from_json(include_str!("../../cards/cards.json"), include_str!("../../decks/decks.json"))
            .expect("bundled card data")
    }

    /// Fails on any card whose effect has no code, so a card never silently does nothing.
    pub fn from_json(cards: &str, decks: &str) -> Result<Self, String> {
        let mut cards: Vec<CardDef> = serde_json::from_str(cards).map_err(|e| e.to_string())?;
        for c in cards.iter_mut() {
            let missing = |what: &str| format!("{} ({}): no code for {what}", c.name, c.key);
            if let Some(a) = &c.ability {
                c.ab = Some(Ab::parse(&a.name).ok_or_else(|| missing(&a.name))?);
            }
            if !c.is_pokemon() && !c.basic {
                c.tr = Some(Tr::parse(&c.name).ok_or_else(|| missing(&c.name))?);
            }
            for a in c.attacks.iter_mut().filter(|a| !a.text.is_empty()) {
                a.fx = Some(Atk::parse(&a.name).ok_or_else(|| {
                    format!("{} ({}): no code for {}", c.name, c.key, a.name)
                })?);
            }
        }
        for i in 0..cards.len() {
            if cards[i].stage == 2 {
                let mid = cards[i].evolves_from.clone();
                cards[i].candy_from = cards.iter().find(|c| Some(&c.name) == mid.as_ref()).and_then(|c| c.evolves_from.clone());
            }
        }
        let by_key = cards.iter().enumerate().map(|(i, c)| (c.key.clone(), i as CardId)).collect();
        let decks = serde_json::from_str(decks).map_err(|e| e.to_string())?;
        let printings = serde_json::from_str(include_str!("../../cards/printings.json")).map_err(|e| e.to_string())?;
        let list: HashMap<String, [f32; 3]> = serde_json::from_str(include_str!("../../cards/bot-habits.json")).map_err(|e| e.to_string())?;
        let habits = cards.iter().map(|c| list.get(&c.key).copied().unwrap_or_default()).collect();
        Ok(CardDb { cards, by_key, printings, decks, habits })
    }

    #[inline]
    pub fn get(&self, id: CardId) -> &CardDef {
        &self.cards[id as usize]
    }

    pub fn id(&self, key: &str) -> Result<CardId, String> {
        self.by_key.get(key).copied().ok_or_else(|| format!("unknown card {key}"))
    }

    /// A bundled deck id, or pasted deck list text ("4 Dreepy TWM 128" per line).
    pub fn deck(&self, spec: &str) -> Result<Vec<CardId>, String> {
        let mut out = Vec::new();
        if let Some(d) = self.decks.iter().find(|d| d.id == spec.trim()) {
            for c in &d.cards {
                let id = self.id(&format!("{}-{}", c.set, c.number))?;
                out.extend(std::iter::repeat_n(id, c.count as usize));
            }
            return Ok(out);
        }
        for line in spec.lines() {
            let w: Vec<&str> = line.split_whitespace().collect();
            let Some(n) = w.first().and_then(|n| n.parse::<usize>().ok()) else { continue };
            if w.len() < 4 || n > 60 {
                return Err(format!("cannot read deck line: {line}"));
            }
            let name = w[1..w.len() - 2].join(" ");
            let key = format!("{}-{}", w[w.len() - 2], w[w.len() - 1]);
            let id = self
                .id(self.printings.get(&key).unwrap_or(&key))
                .or_else(|e| {
                    // Another printing of a card we have. Trainers and Energy with one name are one card.
                    self.cards
                        .iter()
                        .position(|c| !c.is_pokemon() && (c.name == name || format!("Basic {}", c.name) == name))
                        .map(|i| i as CardId)
                        .ok_or(e)
                })
                .map_err(|_| format!("the engine does not have {name} ({} {}) yet", w[w.len() - 2], w[w.len() - 1]))?;
            out.extend(std::iter::repeat_n(id, n));
        }
        self.check_deck(&out)?;
        Ok(out)
    }

    pub fn check_deck(&self, ids: &[CardId]) -> Result<(), String> {
        if ids.len() != 60 {
            return Err(format!("a deck has 60 cards, this list has {}", ids.len()));
        }
        if !ids.iter().any(|&i| self.get(i).is_basic_pokemon()) {
            return Err("a deck needs a Basic Pokémon".into());
        }
        if ids.iter().filter(|&&i| self.get(i).ace).count() > 1 {
            return Err("a deck can have only 1 ACE SPEC card".into());
        }
        for &i in ids {
            let c = self.get(i);
            if !c.basic && ids.iter().filter(|&&j| self.get(j).name == c.name).count() > 4 {
                return Err(format!("more than 4 copies of {}", c.name));
            }
        }
        Ok(())
    }
}
