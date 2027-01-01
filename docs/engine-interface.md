# Engine interface

The rules engine is a Rust library compiled to WebAssembly. The sandbox talks to it only through the calls below. All values cross as JSON strings.

Layout: `engine/` (rules and bot), `wasm/` (these calls), `cards/`, `decks/`, and `ui/` for the sandbox. `wasm-pack build wasm --target web --release --out-dir ../ui/pkg` builds the browser package.

## Calls

```ts
import init, { Game, catalog, decks, botPolicies } from "./pkg/lantern_wasm.js";
await init();

catalog(): string        // Card[]: every card the engine can play, by key
decks(): string          // Deck[]: bundled real decks
botPolicies(): string    // [{id, name, note}], weakest first. "expert" can think for a second, so run it in a worker

new Game(seed: string, deckA: string, deckB: string, options: string)
   // deckA/deckB: a bundled deck id ("03-dragapult") or pasted deck list text
   // options: "{}" or {"first": 0|1}  (left out: a coin flip, and the winner chooses)
Game.fromSnapshot(json): Game      // exact state, also in the middle of a choice
Game.fromPosition(json): Game      // hand-written position, see below
game.snapshot(): string
game.clone(): Game                 // for undo: keep clones

game.view(viewer: number): string  // 0 or 1: only what that player may see. -1: everything
game.legal(): string               // LegalAction[]; empty only when the game is over
game.apply(action: string): string // Event[]; throws a string if the action is not legal
game.bot(policy: string, seed: string): string   // LegalAction the bot would take now, plus "score"
```

One player acts at a time. `view.toAct` says who. The loop is: read `legal()`, let that player (or `bot`) pick one, `apply` it, redraw from `view()`.

Seeds are strings so that 64-bit numbers survive JavaScript.

## Names used everywhere

- **key**: the printed card, `"TWM-130"` (set code, number). Look it up in the catalog.
- **iid**: one physical card in this game, 0 to 119. It never changes while the card moves between zones, so animate by it.
- **uid**: a Pokémon in play, named by the iid of its bottom card. It stays the same when the Pokémon evolves or moves between Active and Bench.

## Actions

```ts
type Action =
  | { a: "play", card: iid }              // Basic Pokémon to the Bench, Item, Supporter, Stadium
  | { a: "attach", card: iid, to: uid }   // Energy or Pokémon Tool
  | { a: "evolve", card: iid, to: uid }
  | { a: "ability", of: uid }             // Ability of a Pokémon in play
  | { a: "handAbility", card: iid }       // Ability used from the hand (Talonflame ex)
  | { a: "stadium" }                      // use the Stadium in play
  | { a: "retreat" }
  | { a: "attack", n: number }            // index into the Active Pokémon's `attacks`
  | { a: "end" }
  | { a: "choose", i: number }            // answer the open choice
  | { a: "done" }                         // stop picking / decline

type LegalAction = { action: Action, label: string }
```

Everything a card asks for (targets, searches, discards, coin-flip winner, new Active Pokémon, setup) is a **choice**: while `view.choice` is set, the only legal actions are `choose` and, if `canDone`, `done`. Cards that ask for several things ask one at a time. Choices with a single forced answer are skipped. There is no "cancel" once a card is played: use a clone.

## View

```ts
type View = {
  turn: number, active: 0|1, first: 0|1|null, phase: "setup"|"main"|"over",
  toAct: 0|1|null,
  result: null | { winner: 0|1|null, reason: "prizes"|"noPokemon"|"deckOut"|"suddenDeath" },
  stadium: null | { iid, key, owner: 0|1 },
  resolving: null | { iid, key },         // Trainer card being resolved right now
  choice: null | Choice,
  players: [PlayerView, PlayerView],
}
type CardRef = { iid: number, key: string | null }       // key null = hidden from this viewer
type PlayerView = {
  hand: CardRef[], deckCount: number, prizes: CardRef[], discard: CardRef[],   // newest last
  deck: CardRef[],                        // top first; keys null unless viewer is -1 or has seen them
  active: Pokemon | null, bench: Pokemon[], benchMax: number,
  supporterUsed, energyUsed, retreated, stadiumPlayed, stadiumUsed, itemsLocked: boolean,
}
type Pokemon = {
  uid, key, cards: CardRef[],             // bottom (Basic) first
  hp, maxHp, damage: number, types: string[],
  energy: (CardRef & { provides: string, units: string[] })[], tools: CardRef[],
                                          // units: what the card gives right now, one entry for each Energy:
                                          // a type, "Any", or "Psychic|Darkness". Some cards give 2 or 3.
  attacks: { key, n, name, cost: string[] }[],  // own attacks, then those Mew ex may copy from the Bench.
                                          // key and n say where the attack is printed. cost is what it costs now.
  conditions: ("poisoned"|"burned"|"asleep"|"paralyzed"|"confused")[],
  effects: string[],                      // e.g. "Can't attack this turn"
  retreatCost: number, weakness: string | null, abilityUsed: boolean, abilityOff: boolean,
  isNew: boolean,                         // came into play or evolved this turn
  hidden: boolean,                        // face down during setup; key is null
}
type Choice = {
  player: 0|1, kind: string, prompt: string, source: CardRef | null,
  canDone: boolean, options: Option[],
}
type Option =
  | { t: "card", iid, key } | { t: "pokemon", uid, key }
  | { t: "energy", iid, key, uid } | { t: "attack", key, n, name }
  | { t: "text", text }
```

An `energy` option can also name an attached Pokémon Tool (Tool Scrapper, Blowtorch).

`choice.kind`: `take`, `discard`, `attachCard`, `attachTo`, `damage`, `heal`, `promote`, `switchOpp`, `bench`, `energyOff`, `from`, `attack`, `yesNo`, `setupActive`, `setupBench`, `number`, `order`. Use it to decide where to highlight; unknown kinds can always be drawn as a plain list. For a player who may not see it, `options` is empty and `hidden: true` is set.

## Events

`apply` returns what happened, in order, for the log and for animation. Hidden cards are included, so filter with `private`: if it is set, only that player may see `key`.

```ts
type Event = { e: string, p?: 0|1, iid?, key?, uid?, to?, n?, text?, private?: 0|1 }
```

`e` is one of: `turn`, `draw`, `play`, `bench`, `evolve`, `attach`, `tool`, `ability`, `attack`, `damage` (uid, n), `counters` (uid, n), `heal`, `ko`, `prize`, `discard`, `toHand`, `toDeck`, `switch`, `condition` (text), `recover`, `coin` (text heads/tails), `shuffle`, `mulligan`, `reveal`, `stadium`, `moveEnergy`, `effect` (text), `end`.

## Saved states

`snapshot()` holds everything: hidden cards, deck order, the random generator and a half-answered choice. Loading it gives exactly the same game. Cards are stored by key, so snapshots survive card-pool changes.

For a position typed by hand or built in an editor:

```json
{
  "turn": 5, "active": 0, "first": 0, "seed": "1", "stadium": {"card": "MEG-127", "owner": 1},
  "players": [
    { "hand": ["MEG-114"], "deck": "03-dragapult", "prizes": 4, "discard": [],
      "active": {"cards": ["TWM-128","TWM-129","TWM-130"], "energy": ["MEE-10","MEE-13"], "tools": [], "damage": 60, "conditions": []},
      "bench": [] },
    { "...": "same" }
  ]
}
```

`deck` is a list of keys (top first), or a deck id: then the cards already placed elsewhere are taken out of that list and the rest is shuffled. `prizes` is a number (dealt from the deck) or a list of keys.

## Simplifications

- A tied game is a draw. There is no tiebreaker game.
- ACE Nullifier (Genesect) also stops attaching ACE SPEC Energy and Tools from the hand.
- Forest of Vitality also lets Pokémon evolve that came into play by an effect this turn.
