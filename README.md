# lantern

Rules engine, practice bot and sandbox for a two-player prize-card game.

- `engine/`: headless Rust engine. `cargo test --release`
- `cargo run --release --bin matchup -- search rules 10`: bot against bot over the bundled decks
- `cargo run --release --example habits -- 1700 > habits.json`: lets the quick bot improve its card habits (`cards/bot-habits.json`) in self-play
- `cards/`, `decks/`: 288 cards and 34 tournament decks. The engine refuses a card it has no code for
- `docs/engine-interface.md`: how a screen talks to the engine
- `tools/build_cards.py`: card facts from [pokemon-tcg-data](https://github.com/PokemonTCG/pokemon-tcg-data)

Fan project for practice. Not affiliated with or endorsed by Nintendo, Creatures, GAME FREAK or The Pokémon Company, who own the card texts and names.
