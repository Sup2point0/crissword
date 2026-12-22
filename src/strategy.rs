use crate::*;

use std::collections::{ VecDeque };


#[derive(Copy, Clone, Eq, PartialEq, Hash, Debug)]
pub struct CrosswordStrategy
{
	pub init_strategy: InitStrategy,
	pub pick_strategy: PickStrategy,
	pub score_strategy: ScoreStrategy,
}

impl CrosswordStrategy
{
	pub fn create<'s>(self,
		max_width: usize,
		max_height: usize,
		mut targets: VecDeque<Str<'s>>,
		optionals: VecDeque<Str<'s>>,
	) -> Vec<Explorer<'s>>
	{
		let mut cwd = Crossword::with_size(max_width, max_height);

		self.init_strategy.initialise_crossword(&mut cwd, &mut targets);
		
		optimise::pack(cwd, targets, optionals, self)
	}
}
