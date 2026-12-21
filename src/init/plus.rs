use crate::*;


/// Initialise a crossword by inserting the 2 longest words from `words` in a ‘+’ formation.
pub fn plus(words: &mut Vec<Vec<char>>) -> Result<Crossword, String>
{
	if words.len() < 2 {
		return Err(format!("`plus()` requires at least 2 words, but got only {}", words.len()))
	}

	words.sort_unstable_by_key(|w| w.len());
	words.reverse();

	let first = words.remove(0);

	let mut cwd = Crossword::new();
	cwd.try_insert_word((0, 0), ACROSS, &first)?;

	for word in words {
		if let Some(&(i, j)) = Crossword::find_intersections(&first, word).first() {
			let x = i as isize;
			let y = -(j as isize);
			cwd.try_insert_word((x, y), DOWN, word).unwrap();
			break;
		}
	}

	Ok(cwd)
}
