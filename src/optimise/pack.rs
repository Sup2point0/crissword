use crate::*;

use itertools::Itertools;

use std::collections::{ VecDeque };


/// Add words `targets`  and `optionals` to `crossword`, trying to keep the crossword as _packed_ as possible.
pub fn pack<'s>(
	crossword: Crossword,
	targets: VecDeque<Str<'s>>,
	optionals: VecDeque<Str<'s>>,
	max_branches: usize,
) -> VecDeque<Explorer<'s>>
{
	let mut explorers = VecDeque::new();
	explorers.push_back(Explorer { crossword, targets, optionals });

	while let Some(mut explorer) = explorers.pop_front()
	{
		let Some(target) = explorer.pick_best_word() else { break };
		try_add_word(explorer, target, &mut explorers, max_branches);
	}

	explorers
}


fn try_add_word<'s>(
	explorer: Explorer<'s>,
	target: Str,
	explorers: &mut VecDeque<Explorer<'s>>,
	max_branches: usize,
)
{
	let cwd = &explorer.crossword;

	/* NOTE: Need clone since we are adding while iterating */
	for word in cwd.words().cloned().collect_vec()
	{
		for (i, j) in Crossword::find_intersections(&word.answer, &*target) {
			let x;
			let y;

			match word.direction {
				ACROSS => { x = word.x + i as isize; y = word.y - j as isize; }
				DOWN   => { x = word.x - i as isize; y = word.y + i as isize; }
			}

			let direction = word.direction.flip();

			if let Ok(..) = cwd.check_can_insert_word((x, y), direction, &*target)
				&& explorers.len() < max_branches
			{
				let mut branch = explorer.clone();
				branch.crossword.unchecked_insert_word((x, y), direction, &*target);
				explorers.push_front(branch);
			}
		}
	}

	println!("> {} active explorers...", explorers.len());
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
