use crate::*;


#[derive(Clone, Debug)]
pub struct Word<'s>
{
	pub answer: Str<'s>,
	pub x: isize,
	pub y: isize,
	pub direction: Direction,
}
