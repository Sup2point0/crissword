use crate::*;

use itertools::Itertools;

use std::collections::{ BinaryHeap };


#[derive(Clone, Debug)]
struct HeapEntry<'s>
{
	explorer: Explorer<'s>,
	score: f32,
}

impl PartialEq for HeapEntry<'_> {
	fn eq(&self, other: &Self) -> bool {
		self.score == other.score
	}
}
impl Eq for HeapEntry<'_> {}

impl PartialOrd for HeapEntry<'_> {
	fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
		other.score.partial_cmp(&self.score)
	}
}
impl Ord for HeapEntry<'_> {
	fn cmp(&self, other: &Self) -> std::cmp::Ordering {
		other.score.partial_cmp(&self.score).expect("should always be safe")
	}
}


/// Aggregated results from multiple [`Explorer`]s.
#[derive(Clone, Default, Debug)]
pub struct ExplorerResults<'s>
{
	data: BinaryHeap<HeapEntry<'s>>,
}

impl<'s> ExplorerResults<'s>
{
	pub fn new() -> Self
	{
		Default::default()
	}

	pub fn len(&self) -> usize
	{
		self.data.len()
	}

	pub fn push(&mut self, explorer: Explorer<'s>)
	{
		let score = explorer.strategies.score.evaluate(&explorer);
		let entry = HeapEntry { explorer, score };

		match self.data.peek() {
			None => self.data.push(entry),
			Some(existing) if *existing < entry => {
				self.data.pop();
				self.data.push(entry);
			}
			Some(..) => {}
		}
	}
}

impl<'s> IntoIterator for ExplorerResults<'s>
{
	type Item = Explorer<'s>;
	type IntoIter = std::vec::IntoIter<Explorer<'s>>;

	fn into_iter(self) -> Self::IntoIter
	{
		self.data.into_iter()
			.map(|e| e.explorer)
			.collect_vec()
			.into_iter()
	}
}
