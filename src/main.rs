use crissword::*;

use clap;
use clap::Parser;
use itertools::Itertools;

use std::fs;
use std::path::PathBuf;


#[derive(clap::Parser)]
struct Cli
{
	pub max_width: usize,
	pub max_height: usize,

	#[clap(long = "targets")]
	pub path_targets: PathBuf,

	#[clap(long = "optionals")]
	pub path_optionals: Option<PathBuf>,
}


pub fn main()
{
	match exec() {
		Ok(..) => {},
		Err(e) => println!("{e}"),
	}
}

fn exec() -> Result<(), &'static str>
{
	let Cli {
		max_width, max_height,
		path_targets, path_optionals,
	} = Cli::parse();

	/* These are the core words we really want in the crossword. */
	let targets_raw = fs::read_to_string(path_targets).unwrap();
	let targets = extract_words(targets_raw);

	if targets.is_empty() {
		return Err("Your first file contained no target words!")
	}

	/* This is a large pool of words to pick from, to flesh out the crossword. */
	let mut optionals = vec![];

	if let Some(path_optionals) = path_optionals {
		let optionals_raw = fs::read_to_string(path_optionals).unwrap();
		optionals = extract_words(optionals_raw);

		if optionals.is_empty() {
			return Err("Your second file contained no optional words!")
		}
	}

	/*
		To work with lifetimes, we will keep ownership of the original strings inside `targets` and `optionals` under this function, `exec()`.
	*/
	Explorer::explore(
		max_width,
		max_height,
		borrow(&targets),
		borrow(&optionals),
		ExploreStrategy {
			init: InitStrategy::PLUS,
			pick: PickStrategy::LONGEST,
			score: ScoreStrategy::HYBRID,
		}
	);

	Ok(())
}

/// Extract the words on each line of `raw`.
/// 
/// We require a little more complex logic because we want to represent strings as `&[char]`s for safe random access.
fn extract_words(raw: String) -> Vec<Vec<char>>
{
	raw.lines()
		.filter(|s| !s.is_empty())
		.map(|s|
			s.chars()
				.map(|c| c.to_ascii_lowercase())
				.collect_vec()
		)
		.collect()
}

/// Create a shallow copy of `words`, containing references to the original strings.
fn borrow(words: &Vec<Vec<char>>) -> Vec<Str<'_>>
{
	words.iter().map(Vec::as_slice).collect()
}
