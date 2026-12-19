use crate::Crossword;

use itertools::Itertools;

use std::collections::{ VecDeque };


pub fn optimise(
	target_words: &[impl AsRef<str>],
	word_pool: &[impl AsRef<str>],
) -> Crossword
{
	let mut target_words: VecDeque<Vec<char>> = target_words.iter()
		.map(|s| s.as_ref().chars().collect_vec())
		.sorted_unstable_by_key(|s| s.len())
		.collect();

	while let Some(target_word) = target_words.pop_front() {
		match try_add_word(&target_word) {
			Ok(..)  => continue,
			Err(..) => {
				target_words.push_back(target_word);
			}
		}
	}

	todo!()
}


fn try_add_word(word: &[char]) -> Result<(), ()>
{
	Err(())
}


impl Crossword
{
	fn cost(&self) -> f64
	{
		todo!()
	}
}
