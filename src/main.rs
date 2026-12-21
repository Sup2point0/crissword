use crissword::*;

use clap;
use clap::Parser;
use itertools::Itertools;

use std::collections::{ VecDeque };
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

	#[clap(long = "branches", default_value = "1")]
	pub max_branches: usize,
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
		max_width, max_height, path_targets, path_optionals, max_branches,
	} = args;

	/* These are the core words we really want in the crossword. */
	let targets_raw = fs::read_to_string(path_targets).unwrap();
	let targets = prepare_words(targets_raw);

	if targets.is_empty() {
		return Err("Your first file contained no target words!")
	}

	/* This is a large pool of words to pick from, to flesh out the crossword. */
	let mut optionals = VecDeque::new();

	if let Some(path_optionals) = path_optionals {
		let optionals_raw = fs::read_to_string(path_optionals).unwrap();
		optionals = prepare_words(optionals_raw);

		if optionals.is_empty() {
			return Err("Your second file contained no optional words!")
		}
	}

	/*
		To work with lifetimes, we will keep ownership of the original strings inside `targets` and `optionals` under this function, `exec()`.
	*/

	create(max_width, max_height, borrow(&targets), borrow(&optionals), max_branches);

	Ok(())
}


fn create(
	max_width: usize,
	max_height: usize,
	mut targets: VecDeque<Str>,
	optionals: VecDeque<Str>,
	max_branches: usize,
)
{
	let targets_count = targets.len();
	let optionals_count = optionals.len();

	let mut cwd = Crossword::with_size(max_width, max_height);
	init::plus(&mut cwd, &mut targets);
	let explorations = optimise::pack(cwd, targets, optionals, max_branches);

	for Explorer{ crossword, optionals, .. } in explorations
	{
		println!("{crossword}");
		println!("Inserted {} of {targets_count} target words", crossword.words().count());
		println!("Used {} of {optionals_count} optional words", optionals_count - optionals.len());
	}
}


fn prepare_words(raw: String) -> VecDeque<Vec<char>>
{
	raw.lines()
		.filter(|s| !s.is_empty())
		.map(|s|
			s.chars()
				.map(|c| c.to_ascii_uppercase())
				.collect_vec()
		)
		.sorted_unstable_by_key(|s| s.len())
		.rev()
		.collect()
}

/// Create a shallow copy of `words` containing references to the original strings.
fn borrow(words: &VecDeque<Vec<char>>) -> VecDeque<Str<'_>>
{
	words.iter().map(Vec::as_slice).collect()
}
