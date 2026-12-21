use crate::*;

use itertools::Itertools;

use std::collections::{ VecDeque };


pub fn pack(
	mut cwd: &mut Crossword,
	target_words: &mut VecDeque<Word>,
	word_pool: &mut VecDeque<Word>,
)
{
	while let Some(target_word) = target_words.pop_front() {
		match try_add_word(cwd, &target_word) {
			Ok(..)  => continue,
			Err(..) => {
				target_words.push_back(target_word);
			}
		}
	}
}


fn try_add_word(cwd: &mut Crossword, target: &Word) -> Result<(), ()>
{
	Ok(())
}
