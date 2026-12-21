use crissword::*;

use clap;
use clap::Parser;
use itertools::Itertools;

use std::collections::{ VecDeque };
use std::fs::{ self, File };
use std::io::{ Write };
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

	#[clap(long = "explorers", default_value = "1")]
	pub num_explorers: usize,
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
		max_width, max_height, path_targets, path_optionals, num_explorers,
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
	let explorations = create(
		max_width, max_height,
		borrow(&targets), borrow(&optionals),
		num_explorers,
	);

	let mut f = File::create("crosswords.md").unwrap();

	for explorer in explorations {
		writeln!(f, "{}", explorer.crossword).unwrap();
	}

	Ok(())
}


fn create<'s>(
	max_width: usize,
	max_height: usize,
	mut targets: VecDeque<Str<'s>>,
	optionals: VecDeque<Str<'s>>,
	explorers: usize,
) -> Vec<Explorer<'s>>
{
	let mut cwd = Crossword::with_size(max_width, max_height);
	init::plus(&mut cwd, &mut targets);
	optimise::pack(cwd, targets, optionals, explorers)
}


fn prepare_words(raw: String) -> VecDeque<Vec<char>>
{
	raw.lines()
		.filter(|s| !s.is_empty())
		.map(|s|
			s.chars()
				.map(|c| c.to_ascii_lowercase())
				.collect_vec()
		)
		.sorted_unstable_by_key(|s| s.len())
		.rev()
		.collect()
}

/// Create a shallow copy of `words`, containing references to the original strings.
fn borrow(words: &VecDeque<Vec<char>>) -> VecDeque<Str<'_>>
{
	words.iter().map(Vec::as_slice).collect()
}
