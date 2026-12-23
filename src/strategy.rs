use crate::*;


/// A particular combination of strategies for creating a crossword.
/// 
/// Each combination could yield very different crosswords, so we will try them all and pick the best!
#[derive(Copy, Clone, Eq, PartialEq, Hash, Debug)]
pub struct CrosswordStrategy
{
	pub init: InitStrategy,
	pub pick: PickStrategy,
	pub score: ScoreStrategy,
}
