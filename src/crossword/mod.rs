mod crossword;
pub use crossword::{ Crossword };

mod word;
pub use word::{ Word };


#[derive(Copy, Clone, Eq, PartialEq, Hash, Debug)]
pub enum Direction { ACROSS, DOWN }

// it should be pretty unambiguous what these mean so having them global is fine
pub use Direction::ACROSS;
pub use Direction::DOWN;
