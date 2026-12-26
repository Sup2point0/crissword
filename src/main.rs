#![allow(unused_doc_comments)]

use crissword::explore::ExplorerStats;
use crissword::*;

use clap;
use clap::Parser;
use itertools::Itertools;
use itertools::iproduct;
use rayon::prelude::*;

use std::sync::{ Arc };
use std::sync::atomic::{ AtomicBool, Ordering };
use std::fs;
use std::path::{ PathBuf };
use std::thread;
use std::time::{ Duration, Instant };


#[derive(clap::Parser)]
struct Cli
{
	#[clap(long, num_args = 1..=2)]
	pub size: Vec<usize>,

	#[clap(long = "width", num_args = 1..=2)]
	pub width: Vec<usize>,

	#[clap(long = "height", num_args = 1..=2)]
	pub height: Vec<usize>,

	#[clap(long = "targets")]
	pub path_targets: PathBuf,

	#[clap(long = "optionals")]
	pub path_optionals: Option<PathBuf>,
}


pub fn main()
{
	match exec() {
		Ok(..) => {}
		Err(e) => println!("{e}"),
	}
}

fn exec() -> Result<(), &'static str>
{
	let Cli {
		size, mut width, mut height,
		path_targets, path_optionals,
	} = Cli::parse();

	if !size.is_empty() {
		width = size.clone();
		height = size;
	}

	/* Forcing smaller sizes often helps the algorithm produce better crosswords! */
	let Some(max_width) = width.pop() else {
		return Err("Please provide a width for the crossword!")
	};
	let min_width = width.pop().unwrap_or(max_width / 2);

	let Some(max_height) = height.pop() else {
		return Err("Please provide a height for the crossword!")
	};
	let min_height = height.pop().unwrap_or(max_height / 2);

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

	/// Keep the few highest-scoring crosswords we find.
	let results = ExplorerResults::with_limit(16);

	let stats = Arc::new(ExplorerStats::start(Instant::now()));
	let done = Arc::new(AtomicBool::new(false));

	let stats2 = Arc::clone(&stats);
	let done2 = Arc::clone(&done);

	/// This thread just prints diagnostics while the worker threads compute.
	let monitor = thread::spawn(move || {
		/* Don’t disrupt the initial burst of high scores. */
		thread::sleep(Duration::from_secs(3));

		while !done2.load(Ordering::Relaxed) {
			println!("{PREV}{CLEAR}{stats2}");
			thread::sleep(Duration::from_millis(1500));
		}
	});

	/* We try every different possible combination of size and strategies. It’s... a lot, but the best crosswords are often hidden! */
	let branches: Vec<(usize, usize, InitStrategy, PickStrategy)> =
		iproduct!(
			min_width..=max_width,
			min_height..=max_height,
			InitStrategy::ALL,
			PickStrategy::ALL,
		).collect();

	branches
		.into_par_iter()
		.for_each(|(width, height, init, pick)| {
			println!("{CYAN}Starting {width}×{height}, initialising with {init:?}, picking with {pick:?}{WHITE}");

			Explorer::explore(
				width,
				height,
				/* NOTE: To work with lifetimes, we will keep ownership of the original strings inside `targets` and `optionals` under this function, `exec()`. */
				borrow(&targets),
				borrow(&optionals),
				ExploreStrategy {
					init, pick,
					score: ScoreStrategy::INTERSECTIONS,
				},
				&stats,
				&results,
			)
		});

	done.store(true, Ordering::Relaxed);
	monitor.join().unwrap();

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
