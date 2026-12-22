use crate::*;

use std::collections::{ VecDeque, HashSet };


/// One thread of exploration for creating a crossword.
#[derive(Clone, Debug)]
pub struct Explorer<'s>
{
	/// This explorer’s working copy of the crossword.
	pub crossword: Crossword,

	/// Target words to definitely include in the crossword if possible.
	pub targets: VecDeque<Str<'s>>,

	/// A much larger pool of words from which to choose the most suitable.
	pub optionals: VecDeque<Str<'s>>,

	/// Words that we failed to fit into the crossword, to skip when picking the next best word.
	/// 
	/// This is reset (cleared) whenever we successfully insert a word, since this can open up opportunities again to insert words that previously failed.
	pub failed: HashSet<Str<'s>>,

	/// What strategy are we using for picking the next word to insert?
	pub strategies: CrosswordStrategy,

	/// How many target words did we originally need to include?
	pub num_targets: usize,
}

#[derive(Copy, Clone, Eq, PartialEq, Hash, Debug)]
pub enum WordPriority {
	TARGET,
	OPTIONAL,
}
