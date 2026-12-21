use itertools::Itertools;

use std::collections::{ HashMap };


type XY = (isize, isize);


#[derive(Clone, Default, Debug)]
pub struct Crossword
{
	cells: HashMap<XY, char>,

	width: usize,
	height: usize,

	x_min: isize,
	x_max: isize,
	y_min: isize,
	y_max: isize,
}

impl Crossword
{
	pub fn new() -> Self {
		Default::default()
	}
}

impl Crossword
{
	pub fn width(&self) -> usize {
		self.width
	}

	pub fn height(&self) -> usize {
		self.height
	}
}

impl Crossword
{
	pub fn get(&self, at: XY) -> Option<char>
	{
		self.cells.get(&at).copied()
	}

	pub fn try_insert(&mut self, at: XY, c: char) -> Result<(), ()>
	{
		if let Some(existing) = self.get(at) {
			if existing != c {
				return Err(())
			} else {
				return Ok(())
			}
		}

		self.x_min = self.x_min.min(at.0);
		self.x_max = self.x_max.max(at.0);
		self.y_min = self.y_min.min(at.1);
		self.y_max = self.y_max.max(at.1);

		self.cells.insert(at, c);

		Ok(())
	}

	pub fn contains_char(&self, c: char) -> bool
	{
		self.cells.values().contains(&c)
	}

	pub fn can_add_word(&self, w: &[char]) -> bool
	{
		w.iter().any(|c| self.contains_char(*c))
	}
}

impl Crossword
{
	pub fn cost(&self) -> f32
	{
		todo!()
	}
}
