use crate::*;

use std::collections::{ VecDeque };


/// One thread of exploration for creating a crossword.
#[derive(Clone, Debug)]
pub struct Explorer<'s>
{
	pub crossword: Crossword,
	pub targets: VecDeque<Str<'s>>,
	pub optionals: VecDeque<Str<'s>>,

	/// What strategy are we using for picking the next word to insert?
	pub pick_strategy: PickStrategy,

	/// How many target words did we originally need to include?
	pub num_targets: usize,
}
