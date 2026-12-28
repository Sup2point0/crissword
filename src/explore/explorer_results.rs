use crate::*;

use itertools::Itertools;
use parking_lot;

use std::collections::{ BinaryHeap };


pub type ExplorerResults<'s> = BoundedMinHeap<Explorer<'s>>;


#[derive(Clone, Debug)]
struct MinHeapEntry<T>
{
	value: T,
	score: f32,
}

impl<T> PartialEq for MinHeapEntry<T> {
	fn eq(&self, other: &Self) -> bool {
		self.score == other.score
	}
}
impl<T> Eq for MinHeapEntry<T> {}

/* NOTE: These implement the partial and total order _in reverse_, so that the max heap becomes a min heap. */
impl<T> PartialOrd for MinHeapEntry<T> {
	fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
		other.score.partial_cmp(&self.score)
	}
}
impl<T> Ord for MinHeapEntry<T> {
	fn cmp(&self, other: &Self) -> std::cmp::Ordering {
		other.score.partial_cmp(&self.score).expect("should always be safe")
	}
}



/// A min heap with a fixed maximum size.
/// 
/// This uses interior mutability via [`parking_lot::RwLock`] so that it can be shared between threads.
#[derive(Debug)]
pub struct BoundedMinHeap<T>
{
	limit: usize,
	data: parking_lot::RwLock<BinaryHeap<MinHeapEntry<T>>>,
}

impl<T> BoundedMinHeap<T>
{
	pub fn with_limit(limit: usize) -> Self
	{
		Self {
			limit,
			data: parking_lot::RwLock::new(BinaryHeap::new())
		}
	}

	pub fn push(&self, value: T, score: f32)
	{
		/* Read non-exclusively first to check if we need to push. */
		'read: {
			let data = self.data.read();

			/* Not full, should push */
			if data.len() < self.limit {
				break 'read;
			}

			if let Some(existing) = data.peek() {
				if existing.score > score {
					/* Not a high scorer, no need to acquire write lock and push */
					return
				}
			}
		}

		/* Write exclusively */
		let mut data = self.data.write();

		if let Some(existing) = data.peek() {
			/* NOTE: We should check again, because in between the read lock and write lock another thread may have mutated the heap! */
			if existing.score > score {
				return
			}

			if data.len() == self.limit {
				data.pop();
			}
		}

		data.push(MinHeapEntry { value, score });

		/*
			The 2-pass makes writes more expensive, but since the majority of writes _would_ fail, turning them into reads first means we can reduce contention over the writer lock.
		*/
	}
}

impl<T> IntoIterator for BoundedMinHeap<T>
{
	type Item = T;
	type IntoIter = std::vec::IntoIter<T>;

	fn into_iter(self) -> Self::IntoIter
	{
		self.data
			.into_inner()
			.into_iter()
			.map(|e| e.value)
			.collect_vec()
			.into_iter()
	}
}


#[cfg(test)] mod push
{
	use super::*;

	use rayon::prelude::*;

	use std::collections::{ HashSet };

	#[test] fn one_thread()
	{
		let results = BoundedMinHeap::with_limit(1);
		results.push('x', 1.0);
		assert_eq!( results.into_iter().next(), Some('x') );
		
		let results = BoundedMinHeap::with_limit(1);
		results.push('x', 1.0);
		results.push('y', 0.0);
		assert_eq!( results.into_iter().next(), Some('x') );
		
		let results = BoundedMinHeap::with_limit(1);
		results.push('y', 0.0);
		results.push('x', 1.0);
		assert_eq!( results.into_iter().next(), Some('x') );
	}

	#[test] fn many_threads()
	{
		let results = BoundedMinHeap::with_limit(8);

		std::thread::scope(|scope| {
			let r = &results;

			for i in 0..16 {
				scope.spawn(move || r.push(i, i as f32));
			}
		});

		assert_eq!(
			results.into_iter().collect::<HashSet<_>>(),
			(8..16).collect::<HashSet<_>>()
		);
	}

	#[test] fn very_many_threads()
	{
		let results = BoundedMinHeap::with_limit(64);

		(0..4096).into_par_iter().for_each(|i| results.push(i, i as f32));

		assert_eq!(
			results.into_iter().collect::<HashSet<_>>(),
			((4096 - 64)..4096).collect::<HashSet<_>>()
		);
	}
}
