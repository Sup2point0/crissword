/// A strategy for picking the next word to try inserting into the crossword.
#[derive(Copy, Clone, Eq, PartialEq, Hash, Debug)]
pub enum PickStrategy
{
	Longest,
	Intersect,
	// Temperature,
}
