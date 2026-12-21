//! This module implements _optimisers_: strategies for completing an initialised crossword.

mod explorer;
pub use explorer::{ Explorer };

mod pack;
pub use pack::{ pack };


pub(self) trait Evaluate
{
	/// How good do we think this _unfinished_ crossword is looking so far?
	fn potential(&self) -> f32
	{
		self.score()
	}

	/// How good do we think this _finished_ crossword looks?
	fn score(&self) -> f32;
}
