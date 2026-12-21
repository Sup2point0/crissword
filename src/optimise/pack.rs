use crate::*;

use itertools::Itertools;

use std::collections::{ VecDeque };


/// Add words `targets`  and `optionals` to `crossword`, trying to keep the crossword as _packed_ as possible.
pub fn pack<'s>(
	crossword: Crossword,
	targets: VecDeque<Str<'s>>,
	optionals: VecDeque<Str<'s>>,
	explorers: usize,
) -> Vec<Explorer<'s>>
{
	let mut out = vec![];
	step(Explorer { crossword, targets, optionals }, explorers, &mut out);
	out
}


fn step<'s>(
	mut explorer: Explorer<'s>,
	explorers: usize,
	out: &mut Vec<Explorer<'s>>,
)
{
	match explorer.pick_best_word()
	{
		Some(target) => try_add_word(explorer, target, explorers, out),
		None => {
			println!("{}", explorer.crossword);
			out.push(explorer);
		}
	}
}

fn try_add_word<'s>(
	explorer: Explorer<'s>,
	target: Str,
	explorers: usize,
	out: &mut Vec<Explorer<'s>>,
)
{
	let cwd = &explorer.crossword;

	for word in cwd.words().collect_vec()
	{
		for (i, j) in Crossword::find_intersections(&word.answer, &*target)
		{
			let x: isize;
			let y: isize;
			match word.direction {
				ACROSS => { x = word.x + i as isize; y = word.y - j as isize; }
				DOWN   => { x = word.x - i as isize; y = word.y + i as isize; }
			}

			let direction = word.direction.flip();

			if let Ok(..) = cwd.check_can_insert_word((x, y), direction, &*target)
			{
				let mut branch = explorer.clone();
				branch.crossword.unchecked_insert_word((x, y), direction, &*target);
				step(branch, explorers, out);
			}
		}
	}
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
			let mut exp = Explorer {
				crossword: Crossword::new(),
				targets: VecDeque::new(),
				optionals: VecDeque::new(),
			};
			let mut exps = VecDeque::new();

			assert_matches!( exp.crossword.try_insert_word((0, 0), ACROSS, w!("intersectme")), Ok(..) );
			try_add_word(exp, w!("iota"), &mut exps, 1);

			let cwd = exps.pop_front().unwrap().crossword;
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
