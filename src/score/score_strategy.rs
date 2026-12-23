use super::*;
use crate::*;


/// A strategy for scoring how good a crossword is.
#[derive(Copy, Clone, Eq, PartialEq, Hash, Debug)]
pub enum ScoreStrategy
{
	LOOP_DENSITY,

	HYBRID,
}

impl ScoreStrategy
{
	pub fn evaluate(self, crossword: &Crossword) -> f32
	{
		match self
		{
			Self::LOOP_DENSITY => crossword.loop_density(),
			Self::HYBRID => hybrid(crossword),
		}
	}
}
