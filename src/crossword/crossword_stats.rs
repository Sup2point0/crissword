use crate::*;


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
			Identifying loops is trivial for a human since we have eyes, but nontrivial for code which can’t ‘see’ everything at once. We’ll need to exhaustively scan much of the grid and perform a lot of lookaround, which can easily get expensive.

			Where we can, we’ll try to avoid unnecessarily repeating work. There’s probably still a lot of room for optimisation here!
		*/

		let mut observed = 0;

		/* NOTE: Cells on the outsides don’t need to be checked, since they can’t be in a loop! */
		for x in (self.x_min + 1)..self.x_max {
		for y in (self.y_min + 1)..self.y_max
		{
			if let Some(..) = self.get(x, y) { continue }

			/* First, check if we can reach the edge in any direction. If we can, this cell is ‘exposed’ to the outside so can’t be inside a loop. */
			// right
			for xx in (x + 1)..self.x_max {
				if let None = self.get(xx, y) { break }
			}
			// left
			for xx in self.x_min..x {
				if let None = self.get(xx, y) { break }
			}
			// down
			for yy in (x + 1)..self.y_max {
				if let None = self.get(x, yy) { break }
			}
			// up
			for yy in self.y_min..y {
				if let None = self.get(x, yy) { break }
			}

			observed += 1;
		}
		}

		observed
	}
}


#[cfg(test)] use assertables::{ assert_ok };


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
