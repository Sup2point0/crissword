use crate::*;

use std::collections::{ VecDeque };


/// Initialise a crossword by inserting the first 2 words from `words` in a ‘+’ formation.
pub fn plus(words: &mut VecDeque<Word>) -> Crossword
{
	let mut cwd = Crossword::new();

	let Some(first) = words.pop_front() else {
		return cwd
	};

	cwd.try_insert_word((0, 0), ACROSS, &first).unwrap();

	for word in words {
		if let Some(&(i, j)) = Crossword::find_intersections(&first, word).first() {
			let x = i as isize;
			let y = -(j as isize);
			cwd.try_insert_word((x, y), DOWN, word).unwrap();
			break;
		}
	}

	cwd
}
