use crate::*;

use itertools::Itertools;
use parking_lot;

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
#[derive(Debug)]
pub struct ExplorerResults<'s>
{
	limit: usize,
	data: parking_lot::RwLock<BinaryHeap<HeapEntry<'s>>>,
}

impl<'s> ExplorerResults<'s>
{
	pub fn with_limit(limit: usize) -> Self
	{
		Self {
			limit,
			data: parking_lot::RwLock::new(BinaryHeap::new())
		}
	}

	pub fn push(&self, explorer: Explorer<'s>)
	{
		let score = explorer.strategies.score.evaluate(&explorer);
		let entry = HeapEntry { explorer, score };

		/* Read non-exclusively first to check if we need to push. */
		'read: {
			let data = self.data.read();

			/* Not full, should push */
			if data.len() < self.limit {
				break 'read;
			}

			if let Some(existing) = data.peek() {
				if *existing > entry {
					return
				}
			}
		}

		/* Write exclusively */
		let mut data = self.data.write();

		if let Some(existing) = data.peek() {
			/* NOTE: We should check again, because in between the read lock and write lock another thread may have mutated the heap! */
			if *existing > entry {
				return
			}

			if data.len() == self.limit {
				data.pop();
			}

			data.push(entry);
		}
	}
}

impl<'s> IntoIterator for ExplorerResults<'s>
{
	type Item = Explorer<'s>;
	type IntoIter = std::vec::IntoIter<Explorer<'s>>;

	fn into_iter(self) -> Self::IntoIter
	{
		self.data
			.into_inner()
			.into_iter()
			.map(|e| e.explorer)
			.collect_vec()
			.into_iter()
	}
}


#[cfg(test)] mod push
{
	use super::*;

	#[test] fn one_thread()
	{
		let results = ExplorerResults::with_limit(1);
	}
}
