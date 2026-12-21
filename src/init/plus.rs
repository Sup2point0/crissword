use crate::*;

use std::collections::{ VecDeque };


/// Initialise a crossword by inserting the first 2 words from `words` in a ‘+’ formation.
pub fn plus(cwd: &mut Crossword, words: &mut VecDeque<Str>)
{
	let Some(first) = words.pop_front() else { return };

	cwd.try_insert_word((0, 0), ACROSS, &first).unwrap();

	for word in words {
		if let Some(&(i, j)) = Crossword::find_intersections(&first, &*word).first() {
			let x = 0 + i as isize;
			let y = 0 - j as isize;
			cwd.try_insert_word((x, y), DOWN, word).unwrap();
			break;
		}
	}
}
