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
