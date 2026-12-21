use crate::*;

use std::collections::{ VecDeque };


/// One thread of exploration for creating a crossword.
#[derive(Clone, Debug)]
pub struct Explorer
{
	pub crossword: Crossword,
	pub targets: VecDeque<Str>,
	pub optionals: VecDeque<Str>,
}

impl Explorer
{
	pub fn pick_best_word(&mut self) -> Option<Str>
	{
		self.targets.pop_front()
			.or_else(|| self.optionals.pop_front())
	}
}
