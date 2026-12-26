use crate::*;

use itertools::Itertools;


impl InitStrategy
{
	/// Explore ways of initialising the crossword by inserting 2 words from `exp.targets` in a ‘+’ formation.
	pub fn plus(exp: Explorer) -> Vec<Explorer>
	{
		exp.targets.iter()
			.combinations(2)
			.flat_map(|words|
			{
				let mut out = vec![];

				if let [first, second, ..] = &words[..]
				{
					let mut branch1 = exp.clone();
					branch1.crossword.try_insert_word((0, 0), ACROSS, &first).unwrap();

					for &(i, j) in Crossword::find_intersections(&first, second, true).iter() {
						let mut branch2 = branch1.clone();

						let x = 0 + i as isize;
						let y = 0 - j as isize;
						branch2.crossword.unchecked_insert_word((x, y), DOWN, second);
						out.push(branch2);
					}
				}

				out
			})
			.collect()
	}
}
