mod crossword;
pub use crossword::{ Crossword, Direction::ACROSS, Direction::DOWN };

pub mod init;
pub mod optimise;


mod aliases;
pub(crate) use aliases::*;
