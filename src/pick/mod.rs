//! This module implements _pickers_: strategies for picking the next word to try adding to a crossword.

mod pick_strategies;
pub use pick_strategies::*;

mod longest;
use longest::{ longest };

mod intersect;
use intersect::{ best_intersect };


use crate::*;


impl PickStrategy
{
	/// Apply this strategy to pick the next word for `explorer` to try inserting into its crossword.
	/// 
	/// Each strategy will pick the next word differently, resulting in very different crosswords!
	/// 
	/// Returns `None` if both target words and optional words have been exhausted (which is unlikely, but possible!).
	pub fn pick_next_word<'s>(&self, explorer: &mut Explorer<'s>) -> Option<(Str<'s>, WordPriority)>
	{
		match self
		{
			Self::Longest   => longest(explorer),
			Self::Intersect => best_intersect(explorer),
		}
	}
}
