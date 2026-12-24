use crate::*;

use std::collections::{ HashSet, HashMap };


/// Metrics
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
				if self.contains(x + dx, y + dy) {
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
			if self.contains(x, self.y_min) { occupied += 1 }
			if self.contains(x, self.y_max) { occupied += 1 }
		}
		for y in self.y_min..=self.y_max {
			if self.contains(self.x_min, y) { occupied += 1 }
			if self.contains(self.x_max, y) { occupied += 1 }
		}

		occupied as f32 / total as f32
	}
}

/// Intersections
impl Crossword
{
	/// Count the number of intersections in the crossword.
	pub fn count_intersections(&self) -> usize
	{
		let mut observed = 0;

		for &(x, y) in self.cells.keys()
		{
			let left  = self.contains(x - 1, y);
			let right = self.contains(x + 1, y);
			let above = self.contains(x, y - 1);
			let below = self.contains(x, y + 1);

			if
				/* Cells with 4 cardinal neighbours are an intersection */
				left && right && above && below

				/* Cells with perpendicular neighbours are also an intersection */
			|| left && above || right && above
			|| left && below || right && below
			{
				observed += 1
			}
		}

		observed
	}
}

/// Loops
impl Crossword
{
	/// Count the number of closed loops in the crossword.
	pub fn count_loops(&self) -> usize
	{
		/*
			Identifying loops is trivial for a human since we have eyes, but nontrivial for code which can’t ‘see’ everything at once. We’ll need to exhaustively scan much of the grid and perform a lot of lookaround, which can easily get expensive.

			Where we can, we’ll try to avoid unnecessarily repeating work. There’s probably still a lot of room for optimisation here!
		*/

		let mut observed = 0;

		let mut memo = HashMap::<XY, bool>::new();

		for x in self.x_min..=self.x_max {
		for y in self.y_min..=self.y_max
		{
			/* We’re only checking empty cells */
			if self.contains(x, y) { continue }

			/* If we can’t escape the crossword from a cell, then it must be inside a closed loop! */
			if !self.can_escape(x, y, &mut memo) {
				observed += 1;
			}
		}
		}

		observed
	}

	/// How common are _small_ closed loops in the crossword?
	/// 
	/// Small loops are desirable because they indicate a high density of intersecting.
	/// 
	/// This does not calculate a concrete count, but rather computes a weighted metric (unbounded, roughly +1.0 / 1×1 loop)
	pub fn loop_density(&self) -> f32
	{
		/* First, identify which cells are in closed loops. */
		let mut loops = Vec::<XY>::new();
		let mut memo = HashMap::<XY, bool>::new();

		for x in self.x_min..=self.x_max {
		for y in self.y_min..=self.y_max
		{
			/* We’re only checking empty cells */
			if self.contains(x, y) { continue }

			/* If we can’t escape the crossword from a cell, then it must be inside a closed loop! */
			if !self.can_escape(x, y, &mut memo) {
				loops.push((x, y));
			}
		}
		}

		/* Then, check how small these loops are generally. */
		let mut score = 0.0;

		for (x, y) in loops {
			let mut walls = 0;
			if self.contains(x - 1, y) { walls += 1 }
			if self.contains(x + 1, y) { walls += 1 }
			if self.contains(x, y - 1) { walls += 1 }
			if self.contains(x, y + 1) { walls += 1 }

			match walls {
				4 => { score += 1.0 }  // 1×1 loop, fantastic!
				3 => { score += 0.4 }  // ┌─┐ shape, pretty good.
				2 => { score += 0.05 }  // | | corridor, not too shabby. (we anticipate a lot of these)
				_ => {}
			}
		}

		score
	}
}

/// Helpers
impl Crossword
{
	/// Can we escape the crossword from `(x, y)`?
	/// 
	/// `memo` is a cache of previously-checked cells, which keeps an exhaustive check of all cells in the crossword bounded at O(width × height) complexity.
	pub fn can_escape(&self,
		x: isize,
		y: isize,
		memo: &mut HashMap<XY, bool>,
	) -> bool
	{
		self._can_escape_(x, y, memo, &mut HashSet::new())
	}

	/// The recursive backing function for [`Self::can_escape`], which tracks previously `visited` cells to prevent infinitely retracing its own steps.
	fn _can_escape_(&self,
		x: isize,
		y: isize,
		memo: &mut HashMap<XY, bool>,
		visited: &mut HashSet<XY>,
	) -> bool
	{
		/* This prevents us from infinitely retracing ourselves. */
		if visited.contains(&(x, y)) {
			return false
		}
		visited.insert((x, y));

		/* Caching keeps the walk bounded at O(width × height). */
		if let Some(&can_escape) = memo.get(&(x, y)) {
			return can_escape
		}

		/* If we hit a wall, this direction can’t escape the crossword. */
		if self.contains(x, y) {
			memo.insert((x, y), false);
			return false
		}
		
		/* If we hit a cell on the border of the crossword, we have definitely escaped. */
		if x == self.x_min || x == self.x_max
		|| y == self.y_min || y == self.y_max
		{
			memo.insert((x, y), true);
			return true
		}

		let can_escape =
				self._can_escape_(x - 1, y, memo, visited)
			|| self._can_escape_(x + 1, y, memo, visited)
			|| self._can_escape_(x, y - 1, memo, visited)
			|| self._can_escape_(x, y + 1, memo, visited);

		memo.insert((x, y), can_escape);

		can_escape
	}
}


#[cfg(test)] use assertables::{ assert_ok };


#[cfg(test)] mod aspect_ratio
{
	use super::*;

	#[test] fn square()
	{
		let cwd = Crossword::from([
			['X'],
		]);
		assert_eq!( cwd.aspect_ratio(), 1.0 );
		let cwd = Crossword::from([
			['X', 'X', 'X'],
			['X', 'X', 'X'],
			['X', 'X', 'X'],
		]);
		assert_eq!( cwd.aspect_ratio(), 1.0 );
		
		let cwd = Crossword::from([
			['X', 'X', 'X', 'X', 'X', 'X', 'X'],
			['X', 'X', 'X', 'X', 'X', 'X', 'X'],
			['X', 'X', 'X', 'X', 'X', 'X', 'X'],
			['X', 'X', 'X', 'X', 'X', 'X', 'X'],
			['X', 'X', 'X', 'X', 'X', 'X', 'X'],
			['X', 'X', 'X', 'X', 'X', 'X', 'X'],
			['X', 'X', 'X', 'X', 'X', 'X', 'X'],
		]);
		assert_eq!( cwd.aspect_ratio(), 1.0 );
	}
}

#[cfg(test)] mod density
{
	use super::*;

	#[test] fn full()
	{
		let cwd = Crossword::from([
			['X'],
		]);
		assert_eq!( cwd.density(), 1.0 );
		
		let cwd = Crossword::from([
			['X', 'X', 'X'],
			['X', 'X', 'X'],
			['X', 'X', 'X'],
		]);
		assert_eq!( cwd.density(), 1.0 );
	}

	#[test] fn sparse()
	{
		let cwd = Crossword::from([
			['X', 'X', 'X'],
			['X', ' ', 'X'],
			['X', 'X', 'X'],
		]);
		assert_eq!( cwd.density(), 8.0 / 9.0 );

		let cwd = Crossword::from([
			[' ', 'X', ' '],
			['X', ' ', 'X'],
			[' ', 'X', ' '],
		]);
		assert_eq!( cwd.density(), 4.0 / 9.0 );

		let cwd = Crossword::from([
			['X', ' ', ' '],
			[' ', ' ', ' '],
			[' ', ' ', 'X'],
		]);
		assert_eq!( cwd.density(), 2.0 / 9.0 );
	}
}

#[cfg(test)] mod peak_density
{
	use super::*;

	#[test] fn full()
	{
		let cwd = Crossword::from([
			['X', 'X', 'X', 'X', 'X', 'X', 'X'],
			['X', 'X', 'X', 'X', 'X', 'X', 'X'],
			['X', 'X', 'X', 'X', 'X', 'X', 'X'],
			['X', 'X', 'X', 'X', 'X', 'X', 'X'],
			['X', 'X', 'X', 'X', 'X', 'X', 'X'],
			['X', 'X', 'X', 'X', 'X', 'X', 'X'],
			['X', 'X', 'X', 'X', 'X', 'X', 'X'],
		]);
		for r in 0..=3 {
			assert_eq!( cwd.peak_density(r), 1.0 );
		}
		
		let cwd = Crossword::from([
			[' ', ' ', ' ', 'X', 'X', 'X', 'X'],
			[' ', ' ', ' ', 'X', ' ', ' ', 'X'],
			[' ', ' ', ' ', 'X', ' ', ' ', 'X'],
			['X', 'X', 'X', 'X', 'X', 'X', 'X'],
			['X', 'X', 'X', 'X', ' ', ' ', ' '],
			['X', 'X', 'X', 'X', ' ', ' ', ' '],
			['X', 'X', 'X', 'X', ' ', ' ', ' '],
		]);
		assert_eq!( cwd.peak_density(1), 1.0 );
	}

	#[test] fn sparse()
	{
		let cwd = Crossword::from([
			[' ', ' ', ' ', 'X', 'X', 'X', 'X'],
			[' ', ' ', ' ', 'X', ' ', ' ', 'X'],
			[' ', ' ', ' ', 'X', ' ', ' ', 'X'],
			['X', 'X', 'X', 'X', 'X', 'X', 'X'],
			['X', 'X', 'X', 'X', ' ', ' ', ' '],
			['X', 'X', 'X', 'X', ' ', ' ', ' '],
			['X', 'X', 'X', 'X', ' ', ' ', ' '],
		]);
		assert_eq!( cwd.peak_density(2), 18.0 / 25.0 );
	}
}

#[cfg(test)] mod tidiness
{
	use super::*;
	
	#[test] fn full()
	{
		let cwd = Crossword::from([
			['X', 'X', 'X'],
			['X', ' ', 'X'],
			['X', 'X', 'X'],
		]);
		assert_eq!( cwd.tidiness(), 1.0 );
		
		let cwd = Crossword::from([
			['X', 'X', 'X'],
			['X', 'X', 'X'],
			['X', 'X', 'X'],
		]);
		assert_eq!( cwd.tidiness(), 1.0 );
	}

	#[test] fn sparse()
	{
		let cwd = Crossword::from([
			['X', ' ', 'X', ' ', 'X'],
			[' ', ' ', ' ', ' ', ' '],
			['X', ' ', ' ', ' ', 'X'],
			[' ', ' ', ' ', ' ', ' '],
			['X', ' ', 'X', ' ', 'X'],
		]);
		assert_eq!( cwd.tidiness(), (8 + 4) as f32 / (8 + 4*3) as f32 );
	}

	#[test] fn corners_only()
	{
		let cwd = Crossword::from([
			['X', ' ', 'X'],
			[' ', ' ', ' '],
			['X', ' ', 'X'],
		]);
		assert_eq!( cwd.tidiness(), 8.0 / (8 + 4*1) as f32 );

		let cwd = Crossword::from([
			['X', ' ', ' ', ' ', 'X'],
			[' ', ' ', ' ', ' ', ' '],
			[' ', ' ', ' ', ' ', ' '],
			[' ', ' ', ' ', ' ', ' '],
			['X', ' ', ' ', ' ', 'X'],
		]);
		assert_eq!( cwd.tidiness(), 8.0 / (8 + 4*3) as f32 );
	}
}

#[cfg(test)] mod count_intersections
{
	use super::*;

	#[test] fn one()
	{
		let cwd = Crossword::from([
			[' ', 'E', ' '],
			['E', 'X', 'A'],
			[' ', 'A', ' '],
		]);
		assert_eq!( cwd.count_intersections(), 1 );
	}

	#[test] fn four()
	{
		let cwd = Crossword::from([
			['E', 'X', 'A'],
			['X', ' ', 'X'],
			['A', 'X', 'E'],
		]);
		assert_eq!( cwd.count_intersections(), 4 );
	}
}

#[cfg(test)] mod count_loops
{
	use super::*;

	/*
		T O P
		O · O
		P O T
	*/
	#[test] fn one()
	{
		let mut cwd = Crossword::new();
		assert_ok!( cwd.try_insert_word((0, 0), ACROSS, w!("top")) );
		assert_ok!( cwd.try_insert_word((0, 0), DOWN,   w!("top")) );
		assert_ok!( cwd.try_insert_word((0, 2), ACROSS, w!("pot")) );
		assert_ok!( cwd.try_insert_word((2, 0), DOWN,   w!("pot")) );
		assert_eq!( cwd.count_loops(), 1 );
	}

	/*
		M A T C H
		A · · · I
		P I N E S
	*/
	#[test] fn three()
	{
		let mut cwd = Crossword::new();
		assert_ok!( cwd.try_insert_word((0, 0), ACROSS, w!("match")) );
		assert_ok!( cwd.try_insert_word((0, 2), ACROSS, w!("pines")) );
		assert_ok!( cwd.try_insert_word((0, 0), DOWN,   w!("map")) );
		assert_ok!( cwd.try_insert_word((4, 0), DOWN,   w!("his")) );
		println!("{cwd}");

		assert_eq!( cwd.count_loops(), 3 );
	}

	/*
		M A T C H
		A · O · I
		P I N E S
	*/
	#[test] fn two_ones()
	{
		let mut cwd = Crossword::new();
		assert_ok!( cwd.try_insert_word((0, 0), ACROSS, w!("match")) );
		assert_ok!( cwd.try_insert_word((0, 2), ACROSS, w!("pines")) );
		assert_ok!( cwd.try_insert_word((0, 0), DOWN,   w!("map")) );
		assert_ok!( cwd.try_insert_word((2, 0), DOWN,   w!("ton")) );
		assert_ok!( cwd.try_insert_word((4, 0), DOWN,   w!("his")) );
		println!("{cwd}");

		assert_eq!( cwd.count_loops(), 2 );
	}
}

#[cfg(test)] mod can_escape
{
	use super::*;

	/*
		W A T C H ·
		· N · O · ·
		· T E S T S
		· · · T · ·
		· · · S · ·
	*/
	#[test] fn one()
	{
		let mut cwd = Crossword::new();
		assert_ok!( cwd.try_insert_word((0, 0), ACROSS, w!("watch")) );
		assert_ok!( cwd.try_insert_word((1, 2), ACROSS, w!("test")) );
		assert_ok!( cwd.try_insert_word((1, 0), DOWN,   w!("ant")) );
		assert_ok!( cwd.try_insert_word((3, 0), DOWN,   w!("costs")) );
		println!("{cwd}");

		let loops = [(2, 1)];

		let mut memo = HashMap::new();

		for x in 0..cwd.width() as isize {
		for y in 0..cwd.height() as isize
		{
			let can_escape = cwd.can_escape(x, y, &mut memo);

			if loops.contains(&(x, y)) || cwd.get(x, y).is_some() {
				assert!( !can_escape, "\n({x}, {y}) escaped\n" );
			} else {
				assert!( can_escape, "\n({x}, {y}) couldn’t escape\n" );
			}
		}
		}
	}

	/*
		D E S T R O Y
		· · H · · U ·
		· · A · E T A
		· · R · · E ·
		· · P E A R ·
	*/
	#[test] fn c_shape()
	{
		let mut cwd = Crossword::new();
		assert_ok!( cwd.try_insert_word((0, 0), ACROSS, w!("destroy")) );
		assert_ok!( cwd.try_insert_word((4, 2), ACROSS, w!("eta")) );
		assert_ok!( cwd.try_insert_word((2, 4), ACROSS, w!("pear")) );
		assert_ok!( cwd.try_insert_word((2, 0), DOWN,   w!("sharp")) );
		assert_ok!( cwd.try_insert_word((5, 0), DOWN,   w!("outer")) );
		println!("{cwd}");

		let loops = [(4, 1), (3, 1), (3, 2), (3, 3), (4, 3)];

		let mut memo = HashMap::new();

		for x in 0..cwd.width() as isize {
		for y in 0..cwd.height() as isize
		{
			let can_escape = cwd.can_escape(x, y, &mut memo);
			
			if loops.contains(&(x, y)) || cwd.get(x, y).is_some() {
				assert!( !can_escape, "\n({x}, {y}) escaped\n" );
			} else {
				assert!( can_escape, "\n({x}, {y}) couldn’t escape\n" );
			}
		}
		}
	}
}
