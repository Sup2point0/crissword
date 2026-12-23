use crate::*;


/// One branch of exploration for creating a crossword.
#[derive(Clone, Debug)]
pub struct Explorer<'s>
{
	/// This explorer’s working copy of the crossword.
	pub crossword: Crossword,

	/// Target words to definitely include in the crossword if possible.
	pub targets: Vec<Str<'s>>,

	/// A much larger pool of words from which to choose the most suitable.
	pub optionals: Vec<Str<'s>>,

	/// Words that we failed to fit into the crossword, to retry at some point.
	/// 
	/// These words are flushed and reinserted into `.targets` and `.optionals`whenever we successfully insert a word, since that can open up opportunities again to insert words that previously failed.
	/// 
	/// This is a FI-LO stack in descending order of optimality, so that when we restore the words the best ones come last (at the end of `.targets` or `.explorers`).
	pub failed: Vec<(Str<'s>, WordPriority)>,

	/// What strategy are we using for picking the next word to insert?
	pub strategies: CrosswordStrategy,
}

/// Which word pool a word came from.
#[derive(Copy, Clone, Eq, PartialEq, Hash, Debug)]
pub enum WordPriority
{
	/// This word should definitely be included in the crossword if possible.
	TARGET,

	/// This is a supplemental word that could be included to make a better crossword.
	OPTIONAL,
}
