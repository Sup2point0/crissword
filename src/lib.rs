#![allow(unused)]

mod utils;
pub(crate) use utils::*;

mod crossword;
pub use crossword::{ Crossword, Word, Direction, ACROSS, DOWN };

pub mod init;
pub mod optimise;


mod aliases;
pub use aliases::{ XY, Str };
