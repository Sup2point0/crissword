use crate::*;

use std::collections::{ HashMap };


#[derive(Clone, Default, Debug)]
pub struct Crossword
{
	cells: HashMap<XY, char>,
	words: Vec<Word>,

	max_width: usize,
	max_height: usize,

	x_min: isize,
	x_max: isize,
	y_min: isize,
	y_max: isize,
}

/// Constructors
impl Crossword
{
	pub fn new() -> Self
	{
		Self {
			max_width: usize::MAX,
			max_height: usize::MAX,
			..Default::default()
		}
	}

	/// Construct an empty crossword grid that will restrict its size to `max-width` × `max-height`.
	pub fn with_size(max_width: usize, max_height: usize) -> Self
	{
		Self {
			max_width: max_width.max(1),
			max_height: max_height.max(1),
			..Default::default()
		}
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

	pub fn words(&self) -> impl Iterator<Item = &Word>
	{
		self.words.iter()
	}
}

/// Checks
impl Crossword
{
	fn check_empty(&self, x: isize, y: isize) -> Result<(), String>
	{
		if let Some(existing) = self.get(x, y) {
			Err(format!("Expected ({x}, {y}) to be empty, but found '{existing}'"))
		} else {
			Ok(())
		}
	}

	/// Check that `answer` can be inserted at `at` in `direction`.
	pub fn check_can_insert_word(&self,
		at: XY,
		direction: Direction,
		answer: impl AsRef<[char]>,
	) -> Result<(), String>
	{
		let answer = answer.as_ref();
		debug_assert!(answer.len() > 0);

		let (mut x, mut y) = at;

		self.check_size(x, y)?;

		for (i, c) in answer.iter().enumerate() {
			let already_there = self.check_can_insert_char((x, y), *c)?;

			match direction {
				ACROSS => {
					if !already_there {
						self.check_empty(x, y - 1)?;
						self.check_empty(x, y + 1)?;

						if i == 0 {
							self.check_empty(x - 1, y)?;
						} else if i == answer.len() - 1 {
							self.check_empty(x + 1, y)?;
						}
					}
					x += 1;
				}
				DOWN => {
					if !already_there {
						self.check_empty(x - 1, y)?;
						self.check_empty(x + 1, y)?;

						if i == 0 {
							self.check_empty(x, y - 1)?;
						} else if i == answer.len() - 1 {
							self.check_empty(x, y + 1)?;
						}
					}
					y += 1;
				}
			}
		}
		
		self.check_size(x, y)?;

		Ok(())
	}

	/// Check if it’s safe to insert `c` at `at`.
	/// 
	/// If not, return `Err`.
	/// 
	/// If it is safe, return `Ok(true)` if it’s because the character we wanted to insert is already there; otherwise return `Ok(false)`.
	fn check_can_insert_char(&self, at: XY, c: char) -> Result<bool, String>
	{
		let (x, y) = at;

		if let Some(existing) = self.get(x, y) {
			if existing != c {
				Err(format!("Cannot overwrite '{existing}' at ({x}, {y}) with '{c}'"))
			} else {
				Ok(true)
			}
		} else {
			Ok(false)
		}
	}

	fn check_size(&self, x: isize, y: isize) -> Result<(), String>
	{
		let width_new = 1 + x.abs_diff(self.x_min).max(x.abs_diff(self.x_max));
		let height_new = 1 + y.abs_diff(self.y_min).max(y.abs_diff(self.y_max));

		if width_new > self.max_width {
			return Err(format!(
				"Cannot insert at ({x}, {y}); would increase width {} -> {width_new} which exceeds maximum allowed width of {}",
				self.width(), self.max_width
			))
		}
		
		if height_new > self.max_height {
			return Err(format!(
				"Cannot insert at ({x}, {y}); would increase height {} -> {height_new} which exceeds maximum allowed height of {}",
				self.height(), self.max_height
			))
		}

		Ok(())
	}
}

/// Mutating
impl Crossword
{
	pub fn try_insert_word(&mut self,
		at: XY,
		direction: Direction,
		answer: impl AsRef<[char]>,
	) -> Result<(), String>
	{
		let answer = answer.as_ref();
		debug_assert!(answer.len() > 0);

		// 1st pass to verify word fits
		self.check_can_insert_word(at, direction, answer)?;
		
		// 2nd pass to insert
		self.unchecked_insert_word(at, direction, answer);

		Ok(())
	}
	
	pub fn unchecked_insert_word(&mut self,
		at: XY,
		direction: Direction,
		answer: impl AsRef<[char]>,
	)
	{
		let answer = answer.as_ref();
		debug_assert!(answer.len() > 0);
		
		let (mut x, mut y) = at;

		for c in answer {
			self.try_insert_char((x, y), *c).expect("checked by caller");

			match direction {
				Direction::ACROSS => x += 1,
				Direction::DOWN   => y += 1,
			}
		}

		self.words.push(Word {
			answer: answer.to_vec(),
			x: at.0,
			y: at.1,
			direction,
		});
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
	pub fn find_intersections(
		left: impl AsRef<[char]>,
		right: impl AsRef<[char]>
	) -> Vec<(usize, usize)>
	{
		let left = left.as_ref();
		debug_assert!(left.len() > 0);
		let right = right.as_ref();
		debug_assert!(right.len() > 0);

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

/// Scoring
impl Crossword
{
	pub fn aspect_ratio(&self) -> f32
	{
		let mut ratio = self.width() as f32 / self.height() as f32;

		if ratio > 1.0 {
			ratio = 1.0 / ratio;
		}

		ratio
	}

	/// What proportion of the grid’s capacity is occupied?
	pub fn density(&self) -> f32
	{
		let occupied = self.cells.values().count();
		let area = self.width() * self.height();
		
		occupied as f32 / area as f32
	}

	/// What’s the highest density of a region in the grid of size `radius` × `radius`?
	pub fn peak_density(&self, radius: usize) -> f32
	{
		let radius = radius as isize;
		let mut highest = 0.0;

		let diameter = 2 * radius + 1;
		let area = (diameter * diameter) as f32;

		for x in (self.x_min + radius as isize)..=(self.x_max - radius as isize) {
			for y in (self.y_min + radius as isize)..=(self.y_max - radius as isize) {
				let mut occupied = 0;

				for dx in -radius..=radius {
					for dy in -radius..=radius {
						if let Some(..) = self.get(x + dx, y + dy) {
							occupied += 1;
						}
					}
				}

				let score = occupied as f32 / area;

				if score > highest {
					highest = score;
				}
			}
		}

		highest
	}

	/// How nicely ‘boxed in’ are the edges of the crossword?
	/// 
	/// This is calculated as the proportion of the cells on its edges that are occupied.
	pub fn tidiness(&self) -> f32
	{
		/* NOTE: We double-count corners, but this is nice anyway because they _should_ matter more, and therefore contribute more to the score! */
		let total = 2 * (self.width() + self.height());
		let mut occupied = 0;

		// double counting corners
		for x in self.x_min..=self.x_max {
			if let Some(..) = self.get(x, self.y_min) { occupied += 1 }
			if let Some(..) = self.get(x, self.y_max) { occupied += 1 }
		}
		for y in self.y_min..=self.y_max {
			if let Some(..) = self.get(self.x_min, y) { occupied += 1 }
			if let Some(..) = self.get(self.x_max, y) { occupied += 1 }
		}

		occupied as f32 / total as f32
	}

	/// Count the number of closed loops in the crossword.
	pub fn count_loops(&self) -> usize
	{
		/*
			Identifying loops is trivial for a human since we have eyes, but nontrivial for code which can’t ‘see’ everything at once.
			
			We’ll need to exhaustively scan much of the grid and perform a lot of lookaround, which can easily get expensive.

			Where we can, we’ll try to avoid unnecessarily repeating work. There’s probably still a lot of room for optimisation here!
		*/

		let mut observed = 0;

		for x in self.x_min..=self.x_max {
		for y in self.y_min..=self.y_max
		{
			if let Some(..) = self.get(x, y) { continue }

			observed += 1;
		}
		}

		observed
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


#[cfg(test)] use assertables::{ assert_ok };


#[cfg(test)] mod words
{
	use super::*;

	#[test] fn one()
	{
		let mut cwd = Crossword::new();
		assert_ok!( cwd.try_insert_word((0, 0), ACROSS, w!("test")) );
		assert!( !cwd.words.is_empty() );
		assert_eq!( cwd.words[0].answer, *w!("test") );
		assert_eq!( cwd.words[0].x, 0 );
		assert_eq!( cwd.words[0].y, 0 );
		assert_eq!( cwd.words[0].direction, ACROSS );
	}
}

#[cfg(test)] mod try_insert_word
{
	use super::*;

	#[test] fn across()
	{
		let mut cwd = Crossword::new();
		assert_ok!( cwd.try_insert_word((0, 0), ACROSS, w!("test")) );
		assert_eq!( cwd.get(0, 0), Some('t') );
		assert_eq!( cwd.get(1, 0), Some('e') );
		assert_eq!( cwd.get(2, 0), Some('s') );
		assert_eq!( cwd.get(3, 0), Some('t') );
	}

	#[test] fn down()
	{
		let mut cwd = Crossword::new();
		assert_ok!( cwd.try_insert_word((0, 0), DOWN, w!("test")) );
		assert_eq!( cwd.get(0, 0), Some('t') );
		assert_eq!( cwd.get(0, 1), Some('e') );
		assert_eq!( cwd.get(0, 2), Some('s') );
		assert_eq!( cwd.get(0, 3), Some('t') );
	}

	#[test] fn intersect()
	{
		let mut cwd = Crossword::new();
		assert_ok!( cwd.try_insert_word((0, 0), ACROSS, w!("test")) );
		assert_ok!( cwd.try_insert_word((0, 0), DOWN, w!("test")) );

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
		assert_ok!( cwd.try_insert_word((0, 0), ACROSS, w!("test")) );
		assert_ok!( cwd.try_insert_word((3, 0), DOWN,   w!("test")) );
		assert_ok!( cwd.try_insert_word((0, 3), ACROSS, w!("test")) );
		assert_ok!( cwd.try_insert_word((0, 0), DOWN,   w!("test")) );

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

#[cfg(test)] mod find_intersections
{
	use super::*;

	#[test] fn one()
	{
		assert_eq!( Crossword::find_intersections(w!("0123"), w!("0---")), vec![(0,0)] );
		assert_eq!( Crossword::find_intersections(w!("0123"), w!("-1--")), vec![(1,1)] );
		assert_eq!( Crossword::find_intersections(w!("0123"), w!("--2-")), vec![(2,2)] );
		assert_eq!( Crossword::find_intersections(w!("0123"), w!("---3")), vec![(3,3)] );
		
		assert_eq!( Crossword::find_intersections(w!("0123"), w!("0")), vec![(0,0)] );
		assert_eq!( Crossword::find_intersections(w!("0123"), w!("1")), vec![(1,0)] );
		assert_eq!( Crossword::find_intersections(w!("0123"), w!("2")), vec![(2,0)] );
		assert_eq!( Crossword::find_intersections(w!("0123"), w!("3")), vec![(3,0)] );
	}

	#[test] fn two()
	{
		assert_eq!( Crossword::find_intersections(w!("0123"), w!("0-3")), vec![(0,0), (3,2)] );
	}

	#[test] fn all()
	{
		assert_eq!( Crossword::find_intersections(w!("0123"), w!("0123")), vec![(0,0), (1,1), (2,2), (3,3)] );
	}

	#[test] fn abc()
	{
		assert_eq!( Crossword::find_intersections(w!("aaa"), w!("abcdef")), vec![(0,0), (1,0), (2,0)] );
		assert_eq!( Crossword::find_intersections(w!("ccc"), w!("abcdef")), vec![(0,2), (1,2), (2,2)] );
	}
}

#[cfg(test)] mod loops
{
	use super::*;

	#[test] fn one()
	{
		let mut cwd = Crossword::new();
		assert_ok!( cwd.try_insert_word((0, 0), ACROSS, w!("top")) );
		assert_ok!( cwd.try_insert_word((0, 0), DOWN,   w!("top")) );
		assert_ok!( cwd.try_insert_word((0, 2), ACROSS, w!("pot")) );
		assert_ok!( cwd.try_insert_word((2, 0), DOWN,   w!("pot")) );
		assert_eq!( cwd.count_loops(), 1 );
	}
}
