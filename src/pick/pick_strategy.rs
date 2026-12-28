use crate::*;


pub type WordPick<'s> = (Str<'s>, WordPriority);


/// A strategy for picking the next word to try inserting into the crossword.
#[derive(Copy, Clone, Eq, PartialEq, Hash, Debug)]
pub enum PickStrategy
{
	LONGEST,
	SHORTEST,
	// INTERSECT,
	// TEMPERATURE,
}

impl PickStrategy
{
	pub const ALL: [Self; 2] = [
		Self::LONGEST,
		Self::SHORTEST,
		// Self::INTERSECT,
	];


	/// Apply this strategy to pick the next word for `explorer` to try inserting into its crossword.
	/// 
	/// Each strategy will pick the next word differently, resulting in very different crosswords!
	/// 
	/// Returns `None` if both target words and optional words have been exhausted (which is unlikely, but possible!).
	pub fn pick_next_word<'s>(&self,
		explorer: &mut Explorer<'s>,
	) -> Vec<WordPick<'s>>
	{
		match self
		{
			Self::LONGEST => Self::longest(explorer),
			Self::SHORTEST => Self::shortest(explorer),
			// Self::INTERSECT => Self::best_intersect(explorer),
		}
	}
}
