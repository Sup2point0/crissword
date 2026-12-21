use crate::*;


#[derive(Clone, Debug)]
pub struct Word
{
	pub answer: Vec<char>,
	pub x: isize,
	pub y: isize,
	pub direction: Direction,
}
