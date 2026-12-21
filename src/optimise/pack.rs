use super::{ Evaluate };
use crate::*;

use itertools::Itertools;

use std::collections::{ VecDeque };


static mut HIGH_SCORE: f32 = 0.0;


impl Evaluate for Crossword
{
	fn score(&self) -> f32
	{
		(
			100.0 * (
				0.0
				+ 1.0 * self.aspect_ratio()
				+ 2.0 * self.density()
				+ 2.0 * self.peak_density(4)
				+ 1.0 * self.tidiness()
			)
		).round()
	}
}


/// Add words `targets`  and `optionals` to `crossword`, trying to keep the crossword as _packed_ as possible.
pub fn pack<'s>(
	crossword: Crossword,
	targets: VecDeque<Str<'s>>,
	optionals: VecDeque<Str<'s>>,
	pick_strategy: PickStrategy,
	_num_explorers: usize,  // TODO
) -> Vec<Explorer<'s>>
{
	let mut out = vec![];

	let explorer = Explorer {
		num_targets: targets.len(),
		crossword, targets, optionals, pick_strategy,
	};
	step(explorer, &mut out);

	out
}

/// Run one iteration of `explorer`, pushing the result to `out` if finished.
fn step<'s>(mut explorer: Explorer<'s>, out: &mut Vec<Explorer<'s>>)
{
	/* NOTE: Need to copy strategy to avoid borrow clashes */
	let strategy = explorer.pick_strategy;

	match strategy.pick_best_word(&mut explorer)
	{
		Some(target) => try_add_word(explorer, target, out),
		None => {
			let score = explorer.crossword.score();
			unsafe {
				if score > HIGH_SCORE {
					HIGH_SCORE = score;
					println!("{}", explorer.crossword);
					println!("{score}");
				}
			}
			out.push(explorer);
		}
	}
}

/// Explore every way of adding `target` to `explorer.crossword`, pushing the results to `out`.
fn try_add_word<'s>(explorer: Explorer<'s>, target: Str, out: &mut Vec<Explorer<'s>>)
{
	// TODO(minor) optimise to avoid dropping original `explorer`
	let cwd = &explorer.crossword;

	for word in cwd.words().collect_vec()
	{
		for (i, j) in Crossword::find_intersections(&word.answer, target)
		{
			/* Calculate where we should start from, to intersect with this word */
			let x: isize;
			let y: isize;
			match word.direction {
				ACROSS => { x = word.x + i as isize; y = word.y - j as isize; }
				DOWN   => { x = word.x - j as isize; y = word.y + i as isize; }
			}
			
			let direction = word.direction.flip();

			if let Ok(..) = cwd.check_can_insert_word((x, y), direction, target)
			{
				let mut branch = explorer.clone();
				branch.crossword.unchecked_insert_word((x, y), direction, target);
				step(branch, out);
			}
		}
	}
}


#[cfg(test)] mod try_add_word
{
	use super::*;

	use std::assert_matches;


	/// Insert a new word when there is 1 existing across word
	mod across
	{
		use super::*;

		#[test] fn first()
		{
			let iota = w!("iota");

			let mut exp = Explorer {
				crossword: Crossword::new(),
				targets: VecDeque::from([iota.as_slice()]),
				optionals: VecDeque::new(),
			};
			let mut out = vec![];

			assert_matches!( exp.crossword.try_insert_word((0, 0), ACROSS, w!("intersectme")), Ok(..) );
			step(exp, &mut out);

			let cwd = &out[0].crossword;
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

	/// Insert a word that intersects with multiple existing words
	mod multi
	{
		use super::*;

		/*
			A
			A
			A B C D E F
			. . C
			. . C
		*/
		#[test] fn ends()
		{
			let abc = w!("abcdef");

			let mut exp = Explorer {
				crossword: Crossword::new(),
				targets: VecDeque::from([abc.as_slice()]),
				optionals: VecDeque::new(),
			};
			let mut out = vec![];

			assert_matches!( exp.crossword.try_insert_word((0, 0), DOWN, w!("aaa")), Ok(..) );
			assert_matches!( exp.crossword.try_insert_word((2, 2), DOWN, w!("ccc")), Ok(..) );
			step(exp, &mut out);

			let cwd = &out[1].crossword;
			let words = cwd.words().collect_vec();
			assert_eq!( words.len(), 3 );

			assert_eq!( words[0].answer, *w!("aaa") );
			assert_eq!( words[0].x, 0 );
			assert_eq!( words[0].y, 0 );
			assert_eq!( words[0].direction, DOWN );

			assert_eq!( words[1].answer, *w!("ccc") );
			assert_eq!( words[1].x, 2 );
			assert_eq!( words[1].y, 2 );
			assert_eq!( words[1].direction, DOWN );

			assert_eq!( words[2].answer, *w!("abcdef") );
			assert_eq!( words[2].x, 0 );
			assert_eq!( words[2].y, 2 );
			assert_eq!( words[2].direction, ACROSS );
		}
	}
}
