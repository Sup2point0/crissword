//! This module implements _pickers_: strategies for picking the next word to try adding to a crossword.

mod pick_strategy;
pub use pick_strategy::{ PickStrategy };


mod longest;
use longest::{ longest };

mod intersect;
use intersect::{ best_intersect };
