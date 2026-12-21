// #![allow(unused)]

mod utils;
pub(crate) use utils::*;


mod crossword;
pub use crossword::{ Crossword, Word, Direction, ACROSS, DOWN };

pub mod init;

pub mod pick;
pub use pick::{ PickStrategy };

pub mod optimise;
pub use optimise::{ Explorer, WordPriority };


mod aliases;
pub use aliases::{ XY, Str };
