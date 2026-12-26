use crate::*;

use itertools::Itertools;
use parking_lot;

use std::collections::{ HashMap };
use std::sync::{ Arc, LazyLock };


#[derive(Clone, Default, Debug)]
pub struct Crossword<'s>
{
	pub(super) cells: HashMap<XY, char>,
	pub(super) words: Vec<Word<'s>>,

	pub(super) max_width: usize,
	pub(super) max_height: usize,

	pub(super) x_min: isize,
	pub(super) x_max: isize,
	pub(super) y_min: isize,
	pub(super) y_max: isize,
}

/// Constructors
impl Crossword<'_>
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

	pub fn from<const X: usize, const Y: usize>(
		data: [[char; X]; Y]
	) -> Self
	{
		let mut out = Self::with_size(data[0].len(), data.len());

		for (y, row) in data.iter().enumerate() {
			for (x, cell) in row.iter().enumerate() {
				if *cell != ' ' {
					out.unchecked_insert_char((x as isize, y as isize), *cell);
				}
			}
		}

		out
	}
}

/// Accessors
impl Crossword<'_>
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
impl<'s> Crossword<'s>
{
	pub fn get(&self, x: isize, y: isize) -> Option<char>
	{
		self.cells.get(&(x, y)).copied()
	}

	pub fn contains(&self, x: isize, y: isize) -> bool
	{
		self.cells.contains_key(&(x, y))
	}

	pub fn words(&self) -> impl Iterator<Item = &Word<'s>>
	{
		self.words.iter()
	}
}

/// Checks
impl<'s> Crossword<'s>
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
		answer: Str<'s>,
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
impl<'s> Crossword<'s>
{
	pub fn try_insert_word(&mut self,
		at: XY,
		direction: Direction,
		answer: Str<'s>,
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
		answer: Str<'s>,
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
			answer,
			x: at.0,
			y: at.1,
			direction,
		});
	}

	fn try_insert_char(&mut self, at: XY, c: char) -> Result<(), String>
	{
		self.check_can_insert_char(at, c)?;
		self.unchecked_insert_char(at, c);

		Ok(())
	}

	pub fn unchecked_insert_char(&mut self, at: XY, c: char)
	{
		self.x_min = self.x_min.min(at.0);
		self.x_max = self.x_max.max(at.0);
		self.y_min = self.y_min.min(at.1);
		self.y_max = self.y_max.max(at.1);

		self.cells.insert(at, c);
	}
}

type CacheKey = (Vec<char>, Vec<char>);
type Intersection = (usize, usize);
type IntersectionsCache = HashMap<CacheKey, Arc<[Intersection]>>;

static INTERSECTIONS_CACHE: LazyLock<parking_lot::RwLock<IntersectionsCache>>
	= LazyLock::new(|| parking_lot::RwLock::new(HashMap::new()));

/// Helpers
impl<'s> Crossword<'s>
{
	/// Find all pairs of characters present in both `left` and `right`.
	/// 
	/// Returns an array containing pairs of indices `(i, j)`, where `i` is the index of that character in `left`, and `j` that in `right`.
	/// 
	/// This function uses a thread-safe global cache to improve performance, since we will be computing intersections on the same word pairs many, many times!
	/// 
	/// If `cache` is enabled, this computation will be added to the global cache. For instance, we definitely want to cache pairs of target words (where there aren’t too many possibilities), but not pairs of optional words (since there are too many possibilities).
	pub fn find_intersections(
		left: Str<'s>,
		right: Str<'s>,
		cache: bool,
	) -> Arc<[Intersection]>
	{
		debug_assert!(left.len() > 0);
		debug_assert!(right.len() > 0);

		let cache_key = (left.to_vec(), right.to_vec());

		if let Some(cached) = INTERSECTIONS_CACHE.read().get(&cache_key) {
			return Arc::clone(cached)
		}

		let intersections: Arc::<[Intersection]> =
			left.iter().enumerate().flat_map(|(i, c1)|
				right.iter().enumerate().filter_map(move |(j, c2)|
					(c1 == c2).then_some((i, j))
				)
			)
			.collect_vec()
			.into();

		if cache {
			INTERSECTIONS_CACHE.write().insert(cache_key, Arc::clone(&intersections));
		}
		
		intersections
	}
}

/// Conversions
impl Crossword<'_>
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


impl std::fmt::Display for Crossword<'_>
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
		assert_ok!( cwd.try_insert_word((0, 0), ACROSS, w!("TEST")) );
		assert!( !cwd.words.is_empty() );
		assert_eq!( cwd.words[0].answer, *w!("TEST") );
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
		assert_ok!( cwd.try_insert_word((0, 0), ACROSS, w!("TEST")) );
		assert_eq!( cwd.get(0, 0), Some('T') );
		assert_eq!( cwd.get(1, 0), Some('E') );
		assert_eq!( cwd.get(2, 0), Some('S') );
		assert_eq!( cwd.get(3, 0), Some('T') );
	}

	#[test] fn down()
	{
		let mut cwd = Crossword::new();
		assert_ok!( cwd.try_insert_word((0, 0), DOWN, w!("TEST")) );
		assert_eq!( cwd.get(0, 0), Some('T') );
		assert_eq!( cwd.get(0, 1), Some('E') );
		assert_eq!( cwd.get(0, 2), Some('S') );
		assert_eq!( cwd.get(0, 3), Some('T') );
	}

	#[test] fn intersect()
	{
		let mut cwd = Crossword::new();
		assert_ok!( cwd.try_insert_word((0, 0), ACROSS, w!("TEST")) );
		assert_ok!( cwd.try_insert_word((0, 0), DOWN, w!("TEST")) );

		assert_eq!( cwd.get(0, 0), Some('T') );
		assert_eq!( cwd.get(1, 0), Some('E') );
		assert_eq!( cwd.get(2, 0), Some('S') );
		assert_eq!( cwd.get(3, 0), Some('T') );

		assert_eq!( cwd.get(0, 0), Some('T') );
		assert_eq!( cwd.get(0, 1), Some('E') );
		assert_eq!( cwd.get(0, 2), Some('S') );
		assert_eq!( cwd.get(0, 3), Some('T') );
	}

	#[test] fn square()
	{
		let cwd = Crossword::from([
			['T', 'E', 'S', 'T'],
			['E', ' ', ' ', 'E'],
			['S', ' ', ' ', 'S'],
			['T', 'E', 'S', 'T'],
		]);

		assert_eq!( cwd.get(0, 0), Some('T') );
		assert_eq!( cwd.get(1, 0), Some('E') );
		assert_eq!( cwd.get(2, 0), Some('S') );
		assert_eq!( cwd.get(3, 0), Some('T') );

		assert_eq!( cwd.get(3, 0), Some('T') );
		assert_eq!( cwd.get(3, 1), Some('E') );
		assert_eq!( cwd.get(3, 2), Some('S') );
		assert_eq!( cwd.get(3, 3), Some('T') );

		assert_eq!( cwd.get(0, 3), Some('T') );
		assert_eq!( cwd.get(1, 3), Some('E') );
		assert_eq!( cwd.get(2, 3), Some('S') );
		assert_eq!( cwd.get(3, 3), Some('T') );

		assert_eq!( cwd.get(0, 0), Some('T') );
		assert_eq!( cwd.get(0, 1), Some('E') );
		assert_eq!( cwd.get(0, 2), Some('S') );
		assert_eq!( cwd.get(0, 3), Some('T') );
	}
}

#[cfg(test)] mod find_intersections_uncached
{
	use super::*;

	#[test] fn one()
	{
		assert_eq!( *Crossword::find_intersections(w!("0123"), w!("0---"), false), [(0,0)] );
		assert_eq!( *Crossword::find_intersections(w!("0123"), w!("-1--"), false), [(1,1)] );
		assert_eq!( *Crossword::find_intersections(w!("0123"), w!("--2-"), false), [(2,2)] );
		assert_eq!( *Crossword::find_intersections(w!("0123"), w!("---3"), false), [(3,3)] );
		
		assert_eq!( *Crossword::find_intersections(w!("0123"), w!("0"), false), [(0,0)] );
		assert_eq!( *Crossword::find_intersections(w!("0123"), w!("1"), false), [(1,0)] );
		assert_eq!( *Crossword::find_intersections(w!("0123"), w!("2"), false), [(2,0)] );
		assert_eq!( *Crossword::find_intersections(w!("0123"), w!("3"), false), [(3,0)] );
	}

	#[test] fn two()
	{
		assert_eq!( *Crossword::find_intersections(w!("0123"), w!("0-3"), false), [(0,0), (3,2)] );
	}

	#[test] fn all()
	{
		assert_eq!( *Crossword::find_intersections(w!("0123"), w!("0123"), false), [(0,0), (1,1), (2,2), (3,3)] );
	}

	#[test] fn abc()
	{
		assert_eq!( *Crossword::find_intersections(w!("aaa"), w!("abcdef"), false), [(0,0), (1,0), (2,0)] );
		assert_eq!( *Crossword::find_intersections(w!("ccc"), w!("abcdef"), false), [(0,2), (1,2), (2,2)] );
	}
}

#[cfg(test)] mod find_intersections_cached
{
	use super::*;

	#[test] fn one()
	{
		assert_eq!( *Crossword::find_intersections(w!("0123"), w!("0---"), true), [(0,0)] );
		assert_eq!( *Crossword::find_intersections(w!("0123"), w!("-1--"), true), [(1,1)] );
		assert_eq!( *Crossword::find_intersections(w!("0123"), w!("--2-"), true), [(2,2)] );
		assert_eq!( *Crossword::find_intersections(w!("0123"), w!("---3"), true), [(3,3)] );
		
		assert_eq!( *Crossword::find_intersections(w!("0123"), w!("0"), true), [(0,0)] );
		assert_eq!( *Crossword::find_intersections(w!("0123"), w!("1"), true), [(1,0)] );
		assert_eq!( *Crossword::find_intersections(w!("0123"), w!("2"), true), [(2,0)] );
		assert_eq!( *Crossword::find_intersections(w!("0123"), w!("3"), true), [(3,0)] );
	}

	#[test] fn two()
	{
		assert_eq!( *Crossword::find_intersections(w!("0123"), w!("0-3"), true), [(0,0), (3,2)] );
	}

	#[test] fn all()
	{
		assert_eq!( *Crossword::find_intersections(w!("0123"), w!("0123"), true), [(0,0), (1,1), (2,2), (3,3)] );
	}

	#[test] fn abc()
	{
		assert_eq!( *Crossword::find_intersections(w!("aaa"), w!("abcdef"), true), [(0,0), (1,0), (2,0)] );
		assert_eq!( *Crossword::find_intersections(w!("ccc"), w!("abcdef"), true), [(0,2), (1,2), (2,2)] );
	}
}
