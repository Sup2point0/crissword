use crate::*;


/// Initialise a crossword by inserting the first 2 words from `words` in a ‘+’ formation.
pub fn plus(exp: &mut Explorer)
{
	let Some(first) = exp.targets.pop() else { return };

	exp.crossword.try_insert_word((0, 0), ACROSS, &first).unwrap();

	for word in &exp.targets {
		if let Some(&(i, j)) = Crossword::find_intersections(&first, &*word).first() {
			let x = 0 + i as isize;
			let y = 0 - j as isize;
			exp.crossword.try_insert_word((x, y), DOWN, word).unwrap();
			break;
		}
	}
}
