use crate::*;


#[derive(Copy, Clone, Eq, PartialEq, Hash, Debug)]
pub struct CrosswordStrategy
{
	pub init: InitStrategy,
	pub pick: PickStrategy,
	pub score: ScoreStrategy,
}

impl CrosswordStrategy
{
	pub fn create<'s>(self,
		max_width: usize,
		max_height: usize,
		mut targets: Vec<Str<'s>>,
		optionals: Vec<Str<'s>>,
	) -> Vec<Explorer<'s>>
	{
		let mut crossword = Crossword::with_size(max_width, max_height);

		self.init.initialise_crossword(&mut crossword, &mut targets);

		let explorer = Explorer {
			crossword, targets, optionals,
			failed: vec![],
			strategies: self,
		};

		explorer.explore()
	}
}
