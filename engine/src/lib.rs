//! Headless rules engine for a two-player prize-card game.
#![forbid(unsafe_code)]
pub mod bot;
pub mod cards;
pub mod ctx;
pub mod effects;
pub mod legal;
pub mod position;
pub mod rng;
pub mod state;
pub mod view;

pub use cards::CardDb;
pub use ctx::{apply, new_game, GameOptions};
pub use legal::legal_actions;
pub use state::{Action, State};
