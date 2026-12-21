mod strategy;
pub use strategy::*;

mod basic;
use basic::{ longest };

mod advanced;
use advanced::{ best_intersect };


use crate::*;

impl PickStrategy
{
	/// Apply this strategy to pick the next word for `explorer` to try inserting into its crossword.
	/// 
	/// Returns `None` if both target words and optional words have been exhausted (which is unlikely, but possible!).
	pub fn pick_best_word<'s>(&self, explorer: &mut Explorer<'s>) -> Option<(Str<'s>, WordPriority)>
	{
		match self
		{
			Self::Longest   => longest(explorer),
			Self::Intersect => best_intersect(explorer),
		}
	}
}
