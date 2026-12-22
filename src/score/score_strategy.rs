use super::*;
use crate::*;


/// A strategy for scoring how good a crossword is.
#[derive(Copy, Clone, Eq, PartialEq, Hash, Debug)]
pub enum ScoreStrategy
{
	HYBRID,
}

impl ScoreStrategy
{
	pub fn evaluate(self, crossword: &Crossword) -> f32
	{
		match self
		{
			Self::HYBRID => hybrid(crossword),
		}
	}
}
