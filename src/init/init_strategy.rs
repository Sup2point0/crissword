use super::*;
use crate::*;

use std::collections::{ VecDeque };


/// A strategy for initialising the first few words in a crossword.
#[derive(Copy, Clone, Eq, PartialEq, Hash, Debug)]
pub enum InitStrategy
{
	PLUS,
}

impl InitStrategy
{
	/// Apply this strategy to initialise `crossword` with a few words from `words`.
	pub fn initialise_crossword(&self, crossword: &mut Crossword, words: &mut VecDeque<Str>)
	{
		match self
		{
			Self::PLUS => plus(crossword, words),
		}
	}
}
