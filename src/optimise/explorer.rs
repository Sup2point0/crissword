use crate::*;

use std::collections::{ VecDeque };


/// One thread of exploration for creating a crossword.
#[derive(Clone, Debug)]
pub struct Explorer<'s>
{
	pub crossword: Crossword,
	pub targets: VecDeque<Str<'s>>,
	pub optionals: VecDeque<Str<'s>>,
}

impl<'s> Explorer<'s>
{
	pub fn pick_best_word(&mut self) -> Option<Str<'s>>
	{
		self.targets.pop_front()
			.or_else(|| self.optionals.pop_front())
	}
}
