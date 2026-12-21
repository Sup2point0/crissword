use crate::*;

use itertools::Itertools;

use std::collections::{ VecDeque };


pub fn pack(
	mut cwd: Crossword,
	target_words: &mut VecDeque<Word>,
	word_pool: &mut VecDeque<Word>,
) -> Crossword
{
	while let Some(target_word) = target_words.pop_front() {
		match try_add_word(&target_word) {
			Ok(..)  => continue,
			Err(..) => {
				target_words.push_back(target_word);
			}
		}
	}

	cwd
}


fn try_add_word(word: &[char]) -> Result<(), ()>
{
	Err(())
}
