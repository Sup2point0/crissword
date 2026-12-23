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
	let cli = Cli::parse();

	match exec(cli) {
		Ok(..) => {},
		Err(e) => println!("{e}"),
	}
}

fn exec(args: Cli) -> Result<(), &'static str>
{
	let Cli {
		max_width, max_height,
		path_targets, path_optionals,
	} = args;

	/* These are the core words we really want in the crossword. */
	let targets_raw = fs::read_to_string(path_targets).unwrap();
	let targets = prepare_words(targets_raw);

	if targets.is_empty() {
		return Err("Your first file contained no target words!")
	}

	/* This is a large pool of words to pick from, to flesh out the crossword. */
	let mut optionals = vec![];

	if let Some(path_optionals) = path_optionals {
		let optionals_raw = fs::read_to_string(path_optionals).unwrap();
		optionals = prepare_words(optionals_raw);

		if optionals.is_empty() {
			return Err("Your second file contained no optional words!")
		}
	}

	let strategy = CrosswordStrategy {
		init: InitStrategy::PLUS,
		pick: PickStrategy::LONGEST,
		score: ScoreStrategy::HYBRID,
	};

	/*
		To work with lifetimes, we will keep ownership of the original strings inside `targets` and `optionals` under this function, `exec()`.
	*/
	strategy.create(
		max_width, max_height,
		borrow(&targets), borrow(&optionals),
	);

	Ok(())
}

/// Extract the words on each line of `raw`.
fn prepare_words(raw: String) -> Vec<Vec<char>>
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
