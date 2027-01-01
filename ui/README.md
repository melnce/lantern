# The table

Browser client for the engine: play the bot, play both sides, watch two bots, go back and play a position differently.

- `wasm-pack build ../wasm --target web --release --out-dir ../ui/pkg` once, then `npm ci`, `npm run dev`
- Vercel builds the engine and the table with `scripts/vercel-build.sh` (`vercel.json` in the root)
- `npm run build` for hosting; `npm run build:onefile` writes the whole table as one HTML file to `dist-onefile/`
- `?sample=1` (dev server) shows a made-up position without the engine

| Folder (`src`) | Holds |
|---|---|
| `engine/` | the only place that talks to the engine; cards and decks as the table shows them; the bot worker |
| `model/` | legal actions by the thing you touch, the log in words, what a deck is about |
| `app/` | the match and its history, saved games, settings, mouse and touch |
| `view/` | what is drawn; `Arena.tsx` is the ground, `motion.tsx` shows moves (an attack on the old table first, then the rest on the new one) |

Nothing outside `engine/` of the repository decides what is legal. Card pictures are loaded from the links in the catalogue and lie over drawn cards, which show when a picture cannot be loaded.
