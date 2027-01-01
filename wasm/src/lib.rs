//! The calls described in `docs/engine-interface.md`. Everything crosses as JSON text.
use lantern_engine::{apply, bot, ctx::new_game, legal_actions, position, rng::Rng, view, Action, CardDb, GameOptions, State};
use serde_json::{json, Value};
use std::cell::OnceCell;
use wasm_bindgen::prelude::*;

thread_local!(static DB: OnceCell<&'static CardDb> = const { OnceCell::new() });

fn db() -> &'static CardDb {
    DB.with(|d| *d.get_or_init(|| Box::leak(Box::new(CardDb::bundled()))))
}

fn err(e: impl ToString) -> JsValue {
    JsValue::from_str(&e.to_string())
}

fn seed_of(s: &str) -> Result<u64, String> {
    s.trim().parse().map_err(|_| format!("seed must be a whole number, not '{s}'"))
}

#[wasm_bindgen]
pub fn catalog() -> String {
    serde_json::to_string(&db().cards).unwrap()
}

#[wasm_bindgen]
pub fn decks() -> String {
    serde_json::to_string(&db().decks).unwrap()
}

#[wasm_bindgen(js_name = botPolicies)]
pub fn bot_policies() -> String {
    Value::from(bot::POLICIES.map(|(id, name, note, _)| json!({"id": id, "name": name, "note": note})).to_vec()).to_string()
}

#[wasm_bindgen]
#[derive(Clone)]
pub struct Game {
    s: State,
    start: Vec<Value>,
}

#[wasm_bindgen]
impl Game {
    #[wasm_bindgen(constructor)]
    pub fn new(seed: &str, deck_a: &str, deck_b: &str, options: &str) -> Result<Game, JsValue> {
        Game::create(seed, deck_a, deck_b, options).map_err(err)
    }
    #[wasm_bindgen(js_name = fromSnapshot)]
    pub fn from_snapshot(json: &str) -> Result<Game, JsValue> {
        position::load(db(), json).map(|s| Game { s, start: vec![] }).map_err(err)
    }
    #[wasm_bindgen(js_name = fromPosition)]
    pub fn from_position(json: &str) -> Result<Game, JsValue> {
        position::from_position(db(), json).map(|s| Game { s, start: vec![] }).map_err(err)
    }
    pub fn snapshot(&self) -> String {
        position::save(db(), &self.s)
    }
    #[wasm_bindgen(js_name = clone)]
    pub fn js_clone(&self) -> Game {
        self.clone()
    }
    /// Events of the opening (coin flip, first draws) up to the first question.
    #[wasm_bindgen(js_name = startEvents)]
    pub fn start_events(&self) -> String {
        Value::from(self.start.clone()).to_string()
    }
    /// 0 or 1: what that player may see. Anything else: everything.
    pub fn view(&self, viewer: i32) -> String {
        view::view(db(), &self.s, u8::try_from(viewer).ok().filter(|v| *v < 2)).to_string()
    }
    pub fn legal(&self) -> String {
        Value::from(legal_actions(db(), &self.s).iter().map(|a| self.labelled(a)).collect::<Vec<_>>()).to_string()
    }
    pub fn apply(&mut self, action: &str) -> Result<String, JsValue> {
        self.act(action).map_err(err)
    }
    /// The move the bot would make now. Does not make it.
    pub fn bot(&self, policy: &str, seed: &str) -> Result<String, JsValue> {
        self.think(policy, seed).map_err(err)
    }
}

impl Game {
    pub fn create(seed: &str, a: &str, b: &str, options: &str) -> Result<Game, String> {
        let o: GameOptions = serde_json::from_str(if options.is_empty() { "{}" } else { options }).map_err(|e| e.to_string())?;
        let (s, ev) = new_game(db(), seed_of(seed)?, &db().deck(a)?, &db().deck(b)?, o)?;
        Ok(Game { s, start: ev.iter().map(|e| view::event(db(), e)).collect() })
    }
    fn labelled(&self, a: &Action) -> Value {
        json!({"action": a, "label": view::label(db(), &self.s, a)})
    }
    pub fn act(&mut self, action: &str) -> Result<String, String> {
        let a: Action = serde_json::from_str(action).map_err(|e| e.to_string())?;
        let ev = apply(db(), &mut self.s, a)?;
        Ok(Value::from(ev.iter().map(|e| view::event(db(), e)).collect::<Vec<_>>()).to_string())
    }
    pub fn think(&self, policy: &str, seed: &str) -> Result<String, String> {
        let p = bot::policy(policy).ok_or_else(|| format!("unknown bot '{policy}'"))?;
        let (a, score) = bot::choose(db(), &self.s, p, &mut Rng::new(seed_of(seed)?)).ok_or("the game is over")?;
        let mut v = self.labelled(&a);
        v["score"] = json!(score);
        Ok(v.to_string())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_whole_game_through_the_text_interface() {
        let mut g = Game::create("7", "03-dragapult", "04-ns-zoroark", "{}").unwrap();
        assert!(g.start_events().contains("coin"));
        for n in 0.. {
            let l: Vec<Value> = serde_json::from_str(&g.legal()).unwrap();
            let v: Value = serde_json::from_str(&g.view((n % 3) - 1)).unwrap();
            if l.is_empty() {
                assert_eq!(v["phase"], "over");
                break;
            }
            let m: Value = serde_json::from_str(&g.think("rules", &n.to_string()).unwrap()).unwrap();
            assert!(l.iter().any(|x| x["action"] == m["action"]));
            g.act(&m["action"].to_string()).unwrap();
        }
        assert!(g.act("{\"a\":\"end\"}").is_err());
    }
}
