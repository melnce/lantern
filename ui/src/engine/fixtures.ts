/** Made-up positions for looking at the table without the engine: `?sample=1`. */
import type { Card, EnergyType, LegalAction, Pokemon, View } from "./types.ts";

const mon = (key: string, name: string, sub: string, type: EnergyType, hp: number, more: Partial<Card>): Card => ({
  key, name, kind: "pokemon", sub, type, hp, from: null, prizes: 1, abilities: [], attacks: [], text: "",
  weakness: null, resistance: null, retreat: 1, image: null, scan: null, ...more,
});
const trainer = (id: string, name: string, sub: string, text: string): Card => ({
  ...mon(id, name, sub, "colorless", 0, { text }), kind: "trainer", type: null, hp: null, retreat: 0,
});
const energy = (id: string, name: string, type: EnergyType): Card => ({
  ...mon(id, name, "Basic Energy", type, 0, {}), kind: "energy", hp: null, retreat: 0,
});

export const SAMPLE_CARDS: Card[] = [
  mon("TWM-128", "Dreepy", "Basic", "dragon", 70, { attacks: [{ name: "Petty Grudge", cost: ["psychic"], damage: "10", text: "" }, { name: "Bite", cost: ["fire", "psychic"], damage: "40", text: "" }] }),
  mon("TWM-129", "Drakloak", "Stage 1", "dragon", 90, { from: "Dreepy", abilities: [{ name: "Recon Directive", text: "Once during your turn, you may look at the top 2 cards of your deck and put 1 of them into your hand. Put the other card on the bottom of your deck." }], attacks: [{ name: "Dragon Headbutt", cost: ["fire", "psychic"], damage: "70", text: "" }] }),
  mon("TWM-130", "Dragapult ex", "Stage 2", "dragon", 320, { from: "Drakloak", prizes: 2, attacks: [{ name: "Jet Headbutt", cost: ["colorless"], damage: "70", text: "" }, { name: "Phantom Dive", cost: ["fire", "psychic"], damage: "200", text: "Put 6 damage counters on your opponent's Benched Pokémon in any way you like." }] }),
  mon("TWM-95", "Munkidori", "Basic", "psychic", 110, { weakness: "darkness", abilities: [{ name: "Adrena-Brain", text: "Once during your turn, if this Pokémon has any Darkness Energy attached, you may move up to 3 damage counters from 1 of your Pokémon to 1 of your opponent's Pokémon." }], attacks: [{ name: "Mind Bend", cost: ["psychic", "colorless"], damage: "60", text: "Your opponent's Active Pokémon is now Confused." }] }),
  mon("MEG-76", "Riolu", "Basic", "fighting", 80, { weakness: "psychic", attacks: [{ name: "Accelerating Stab", cost: ["fighting"], damage: "30", text: "During your next turn, this Pokémon can't use Accelerating Stab." }] }),
  mon("MEG-77", "Mega Lucario ex", "Stage 1", "fighting", 340, { from: "Riolu", prizes: 3, weakness: "psychic", retreat: 2, attacks: [{ name: "Aura Jab", cost: ["fighting"], damage: "130", text: "Attach up to 3 Basic Fighting Energy cards from your discard pile to your Benched Pokémon in any way you like." }, { name: "Mega Brave", cost: ["fighting", "fighting"], damage: "270", text: "During your next turn, this Pokémon can't use Mega Brave." }] }),
  mon("MEG-74", "Lunatone", "Basic", "fighting", 110, { weakness: "grass", abilities: [{ name: "Lunar Cycle", text: "Once during your turn, if you have Solrock in play, you may discard a Basic Fighting Energy card from your hand in order to use this Ability. Draw 3 cards." }], attacks: [{ name: "Power Gem", cost: ["fighting", "fighting"], damage: "50", text: "" }] }),
  mon("MEG-75", "Solrock", "Basic", "fighting", 110, { weakness: "grass", attacks: [{ name: "Cosmic Beam", cost: ["fighting"], damage: "70", text: "If you don't have Lunatone on your Bench, this attack does nothing." }] }),
  trainer("MEG-131", "Ultra Ball", "Item", "You can use this card only if you discard 2 other cards from your hand. Search your deck for a Pokémon, reveal it, and put it into your hand. Then, shuffle your deck."),
  trainer("TEF-144", "Buddy-Buddy Poffin", "Item", "Search your deck for up to 2 Basic Pokémon with 70 HP or less and put them onto your Bench. Then, shuffle your deck."),
  trainer("MEG-114", "Boss's Orders", "Supporter", "Switch in 1 of your opponent's Benched Pokémon to the Active Spot."),
  trainer("MEG-119", "Lillie's Determination", "Supporter", "Shuffle your hand into your deck. Then, draw 6 cards. If you have exactly 6 Prize cards remaining, draw 8 cards instead."),
  trainer("MEG-127", "Risky Ruins", "Stadium", "Whenever any player puts a Basic non-Darkness Pokémon from their hand onto their Bench, put 2 damage counters on that Pokémon."),
  trainer("TWM-163", "Hero's Cape", "Tool", "The Pokémon this card is attached to gets +100 HP."),
  energy("MEE-13", "Psychic Energy", "psychic"),
  energy("MEE-10", "Fire Energy", "fire"),
  energy("MEE-14", "Fighting Energy", "fighting"),
  energy("MEE-15", "Darkness Energy", "darkness"),
];

let iid = 0;
const ref = (key: string) => ({ iid: iid++, key });
const refs = (...keys: string[]) => keys.map(ref);
const hidden = (n: number) => Array.from({ length: n }, () => ({ iid: iid++, key: null }));
const play = (keys: string[], maxHp: number, damage: number, energy: string[], more: Partial<Pokemon> = {}): Pokemon => {
  const cards = refs(...keys);
  const types: Record<string, string> = { "MEE-13": "psychic", "MEE-10": "fire", "MEE-14": "fighting", "MEE-15": "darkness" };
  return {
    uid: cards[0]!.iid, key: keys.at(-1)!, cards, maxHp, damage, hp: maxHp - damage, types: [],
    energy: energy.map((k) => ({ ...ref(k), provides: types[k]!, units: [types[k]!] })), attacks: [], tools: [], conditions: [], effects: [],
    retreatCost: 1, weakness: null, abilityUsed: false, abilityOff: false, hidden: false, ...more,
  };
};
const flags = { supporterUsed: false, energyUsed: false, retreated: false, stadiumPlayed: false, stadiumUsed: false, itemsLocked: false };

export const SAMPLE: View = {
  turn: 7, active: 0, first: 1, phase: "main", toAct: 0, result: null, resolving: null, choice: null,
  stadium: { iid: 119, key: "MEG-127", owner: 0 },
  players: [
    {
      hand: refs("MEG-131", "TWM-129", "MEE-13", "MEG-114", "TEF-144", "MEE-10", "TWM-128"),
      active: play(["TWM-128", "TWM-129", "TWM-130"], 320, 130, ["MEE-13", "MEE-10"]),
      bench: [play(["TWM-128", "TWM-129"], 90, 0, []), play(["TWM-128"], 70, 20, ["MEE-13"]), play(["TWM-95"], 110, 20, ["MEE-15"])],
      benchMax: 5, deckCount: 27, deck: [], prizes: hidden(4),
      discard: refs("TWM-128", "MEG-131", "MEG-119", "MEE-10", "TEF-144"), ...flags, stadiumPlayed: true,
    },
    {
      hand: hidden(5),
      active: play(["MEG-76", "MEG-77"], 440, 200, ["MEE-14", "MEE-14"], { tools: refs("TWM-163"), conditions: ["confused"], effects: ["Can't use Mega Brave this turn"] }),
      bench: [play(["MEG-74"], 110, 0, []), play(["MEG-75"], 110, 60, ["MEE-14"]), play(["MEG-76"], 80, 10, ["MEE-14"]), play(["MEG-76"], 80, 0, [])],
      benchMax: 5, deckCount: 22, deck: [], prizes: hidden(5),
      discard: refs("MEG-131", "MEG-119", "MEE-14", "MEE-14", "MEG-76"), ...flags,
    },
  ],
};

const [me] = SAMPLE.players;
const hand = (i: number) => me.hand[i]!.iid;
const mine = [me.active!, ...me.bench].map((m) => m.uid);
export const SAMPLE_LEGAL: LegalAction[] = [
  { action: { a: "play", card: hand(0) }, label: "Play Ultra Ball" },
  { action: { a: "evolve", card: hand(1), to: mine[2]! }, label: "Evolve Dreepy" },
  ...mine.flatMap((to) => [2, 5].map((i): LegalAction => ({ action: { a: "attach", card: hand(i), to }, label: "Attach" }))),
  { action: { a: "play", card: hand(3) }, label: "Play Boss's Orders" },
  { action: { a: "play", card: hand(4) }, label: "Play Buddy-Buddy Poffin" },
  { action: { a: "play", card: hand(6) }, label: "Bench Dreepy" },
  { action: { a: "ability", of: mine[1]! }, label: "Recon Directive" },
  { action: { a: "retreat" }, label: "Retreat" },
  { action: { a: "attack", n: 0 }, label: "Jet Headbutt" },
  { action: { a: "attack", n: 1 }, label: "Phantom Dive" },
  { action: { a: "end" }, label: "End turn" },
];
