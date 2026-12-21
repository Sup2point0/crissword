use crate::*;

use itertools::Itertools;

use std::collections::{ HashMap };


#[derive(Copy, Clone, Eq, PartialEq, Hash, Debug)]
pub enum Direction { ACROSS, DOWN }


#[derive(Clone, Default, Debug)]
pub struct Crossword
{
	cells: HashMap<XY, char>,
	words: Vec<(XY, Vec<char>)>,

	x_min: isize,
	x_max: isize,
	y_min: isize,
	y_max: isize,
}

/// Constructors
impl Crossword
{
	pub fn new() -> Self {
		Default::default()
	}
}

/// Accessors
impl Crossword
{
	pub fn width(&self) -> usize
	{
		debug_assert!(self.x_max >= self.x_min);
		(self.x_max - self.x_min + 1) as usize
	}

	pub fn height(&self) -> usize
	{
		debug_assert!(self.y_max >= self.y_min);
		(self.y_max - self.y_min + 1) as usize
	}
}

/// Querying
impl Crossword
{
	pub fn get(&self, x: isize, y: isize) -> Option<char>
	{
		self.cells.get(&(x, y)).copied()
	}

	pub fn contains_char(&self, c: char) -> bool
	{
		self.cells.values().contains(&c)
	}

	pub fn can_add_word(&self, w: &[char]) -> bool
	{
		w.iter().any(|c| self.contains_char(*c))
	}

	fn check_can_insert_char(&self, at: XY, c: char) -> Result<(), String>
	{
		if let Some(existing) = self.get(at.0, at.1) && existing != c {
			Err(format!("Cannot overwrite '{existing}' at {at:?} with '{c}'"))
		} else {
			Ok(())
		}
	}
}

/// Mutating
impl Crossword
{
	pub fn try_insert_word(&mut self,
		at: XY,
		direction: Direction,
		word: &[char],
	) -> Result<(), String>
	{
		let (mut x, mut y) = at;

		for c in word {
			self.check_can_insert_char((x, y), *c)?;

			match direction {
				Direction::ACROSS => x += 1,
				Direction::DOWN   => y += 1,
			}
		}
		
		let (mut x, mut y) = at;

		for c in word {
			self.try_insert_char((x, y), *c).expect("checked earlier");

			match direction {
				Direction::ACROSS => x += 1,
				Direction::DOWN   => y += 1,
			}
		}

		self.words.push(((x, y), word.to_owned()));

		Ok(())
	}

	fn try_insert_char(&mut self, at: XY, c: char) -> Result<(), String>
	{
		self.check_can_insert_char(at, c)?;

		self.x_min = self.x_min.min(at.0);
		self.x_max = self.x_max.max(at.0);
		self.y_min = self.y_min.min(at.1);
		self.y_max = self.y_max.max(at.1);

		self.cells.insert(at, c);

		Ok(())
	}
}

/// Helpers
impl Crossword
{
	/// Find all pairs of characters present in both `left` and `right`.
	/// 
	/// Returns an array containing pairs of indices `(i, j)`, where `i` is the index of that character in `left`, and `j` that in `right`.
	pub fn find_intersections(left: &[char], right: &[char]) -> Vec<(usize, usize)>
	{
		let mut out = vec![];

		for (i, c1) in left.iter().enumerate() {
			for (j, c2) in right.iter().enumerate() {
				if c1 == c2 {
					out.push((i, j));
				}
			}
		}

		out
	}
}

/// Evaluating
impl Crossword
{
	pub fn cost(&self) -> f32
	{
		todo!()
	}
}

/// Conversions
impl Crossword
{
	/// Get a view over the crossword as a 2D vector.
	pub fn as_grid(&self) -> Vec<Vec<Option<char>>>
	{
		let mut out = vec![];

		for y in self.y_min..=self.y_max {
			let mut row = vec![];

			for x in self.x_min..=self.x_max {
				row.push(self.get(x, y));
			}

			out.push(row);
		}

		out
	}
}


impl std::fmt::Display for Crossword
{
	fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result
	{
		write!(f, "┌─")?;
		write!(f, "{}", "─".repeat(self.width() * 2))?;
		writeln!(f, "┐")?;

		for row in self.as_grid() {
			write!(f, "│ ")?;
			for cell in row {
				match cell {
					Some(c) => write!(f, "{c} ")?,
					None    => write!(f, "{GREY}· {WHITE}")?,
				}
			}
			writeln!(f, "│")?;
		}

		write!(f, "└─")?;
		write!(f, "{}", "─".repeat(self.width() * 2))?;
		write!(f, "┘")?;

		Ok(())
	}
}


#[cfg(test)]
macro_rules! w {
	($s:literal) => { &$s.chars().collect_vec() };
}


#[cfg(test)]
mod try_insert_word
{
	use super::*;

	use std::assert_matches;


	#[test] fn across()
	{
		let mut cwd = Crossword::new();
		assert_matches!( cwd.try_insert_word((0, 0), ACROSS, w!("test")), Ok(..) );
		assert_eq!( cwd.get(0, 0), Some('t') );
		assert_eq!( cwd.get(1, 0), Some('e') );
		assert_eq!( cwd.get(2, 0), Some('s') );
		assert_eq!( cwd.get(3, 0), Some('t') );
	}

	#[test] fn down()
	{
		let mut cwd = Crossword::new();
		assert_matches!( cwd.try_insert_word((0, 0), DOWN, w!("test")), Ok(..) );
		assert_eq!( cwd.get(0, 0), Some('t') );
		assert_eq!( cwd.get(0, 1), Some('e') );
		assert_eq!( cwd.get(0, 2), Some('s') );
		assert_eq!( cwd.get(0, 3), Some('t') );
	}

	#[test] fn intersect()
	{
		let mut cwd = Crossword::new();
		assert_matches!( cwd.try_insert_word((0, 0), ACROSS, w!("test")), Ok(..) );
		assert_matches!( cwd.try_insert_word((0, 0), DOWN, w!("test")), Ok(..) );

		assert_eq!( cwd.get(0, 0), Some('t') );
		assert_eq!( cwd.get(1, 0), Some('e') );
		assert_eq!( cwd.get(2, 0), Some('s') );
		assert_eq!( cwd.get(3, 0), Some('t') );

		assert_eq!( cwd.get(0, 0), Some('t') );
		assert_eq!( cwd.get(0, 1), Some('e') );
		assert_eq!( cwd.get(0, 2), Some('s') );
		assert_eq!( cwd.get(0, 3), Some('t') );
	}

	/*
		T E S T
		E     E
		S     S
		T E S T
	*/
	#[test] fn square()
	{
		let mut cwd = Crossword::new();
		assert_matches!( cwd.try_insert_word((0, 0), ACROSS, w!("test")), Ok(..) );
		assert_matches!( cwd.try_insert_word((3, 0), DOWN,   w!("test")), Ok(..) );
		assert_matches!( cwd.try_insert_word((0, 3), ACROSS, w!("test")), Ok(..) );
		assert_matches!( cwd.try_insert_word((0, 0), DOWN,   w!("test")), Ok(..) );

		assert_eq!( cwd.get(0, 0), Some('t') );
		assert_eq!( cwd.get(1, 0), Some('e') );
		assert_eq!( cwd.get(2, 0), Some('s') );
		assert_eq!( cwd.get(3, 0), Some('t') );

		assert_eq!( cwd.get(3, 0), Some('t') );
		assert_eq!( cwd.get(3, 1), Some('e') );
		assert_eq!( cwd.get(3, 2), Some('s') );
		assert_eq!( cwd.get(3, 3), Some('t') );

		assert_eq!( cwd.get(0, 3), Some('t') );
		assert_eq!( cwd.get(1, 3), Some('e') );
		assert_eq!( cwd.get(2, 3), Some('s') );
		assert_eq!( cwd.get(3, 3), Some('t') );

		assert_eq!( cwd.get(0, 0), Some('t') );
		assert_eq!( cwd.get(0, 1), Some('e') );
		assert_eq!( cwd.get(0, 2), Some('s') );
		assert_eq!( cwd.get(0, 3), Some('t') );
	}
}
