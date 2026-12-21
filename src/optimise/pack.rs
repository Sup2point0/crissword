use crate::*;

use itertools::Itertools;

use std::collections::{ VecDeque };


pub fn pack(
	mut cwd: &mut Crossword,
	target_words: &mut VecDeque<Str>,
	word_pool: &mut VecDeque<Str>,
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


fn try_add_word(cwd: &mut Crossword, target: &Str) -> Result<(), ()>
{
	/* NOTE: Need clone since we are adding while iterating */
	for word in cwd.words().cloned().collect_vec()
	{
		if let Some(&(i, j)) = Crossword::find_intersections(&word.answer, target).first() {
			let x;
			let y;

			match word.direction {
				ACROSS => {
					x = word.x + i as isize;
					y = word.y - j as isize;
				}
				DOWN => {
					x = word.x - i as isize;
					y = word.y + i as isize;
				}
			}

			if cwd.try_insert_word((x, y), word.direction.flip(), target).is_ok() {
				break
			}
		}
	}

	Ok(())
}


#[cfg(test)]
mod try_add_word
{
	use super::*;

	use std::assert_matches;


	mod across
	{
		use super::*;

		#[test] fn first()
		{
			let mut cwd = Crossword::new();

			assert_matches!( cwd.try_insert_word((0, 0), ACROSS, w!("intersectme")), Ok(..) );
			assert_matches!( try_add_word(&mut cwd, w!("iota")), Ok(..) );

			let words = cwd.words().collect_vec();
			assert_eq!( words.len(), 2 );

			assert_eq!( words[0].answer, *w!("intersectme") );
			assert_eq!( words[0].x, 0 );
			assert_eq!( words[0].y, 0 );
			assert_eq!( words[0].direction, ACROSS );

			assert_eq!( words[1].answer, *w!("iota") );
			assert_eq!( words[1].x, 0 );
			assert_eq!( words[1].y, 0 );
			assert_eq!( words[1].direction, DOWN );
		}
	}
}
