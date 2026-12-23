use super::*;
use crate::*;


/// A strategy for initialising the first few words in a crossword.
#[derive(Copy, Clone, Eq, PartialEq, Hash, Debug)]
pub enum InitStrategy
{
	PLUS,
}

impl InitStrategy
{
	pub const ALL: [Self; 1] = [
		Self::PLUS,
	];


	/// Apply this strategy to initialise `crossword` with a few words from `words`.
	pub fn initialise_crossword(&self, crossword: &mut Crossword, words: &mut Vec<Str>)
	{
		match self
		{
			Self::PLUS => plus(crossword, words),
		}
	}
}
