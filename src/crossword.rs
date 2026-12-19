use std::collections::{ HashMap };


type XY = (isize, isize);


#[derive(Clone, Default, Debug)]
pub struct Crossword
{
	cells: HashMap<XY, char>,
}

impl Crossword
{
	pub fn new() -> Self
	{
		Default::default()
	}
}

impl Crossword
{
	pub fn get(at: XY) -> Option<char>
	{
		todo!()
	}

	pub fn insert(at: XY, c: char)
	{
		todo!()
	}
}
