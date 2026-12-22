// #![allow(unused)]

mod utils;
pub(crate) use utils::*;


mod crossword;
pub use crossword::{ Crossword, Word, Direction, ACROSS, DOWN };

mod strategy;
pub use strategy::{ CrosswordStrategy };

pub mod init;
pub use init::{ InitStrategy };

pub mod pick;
pub use pick::{ PickStrategy };

pub mod optimise;
pub use optimise::{ Explorer, WordPriority };

pub mod score;
pub use score::{ ScoreStrategy };


mod aliases;
pub use aliases::{ XY, Str };
