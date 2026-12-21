use crissword::*;

use itertools::Itertools;

use std::collections::{ VecDeque };
use std::env;
use std::fs;


pub fn main()
{
	let args: VecDeque<String> = env::args().skip(1).collect();

	match exec(args) {
		Ok(..) => {},
		Err(e) => println!("{e}"),
	}
}

pub fn exec(mut args: VecDeque<String>) -> Result<(), &'static str>
{
	let max_width = args.pop_front()
		.ok_or("Please provide a max width for the crossword!")?
		.parse::<usize>()
		.map_err(|_| "Please provide a valid max width!\n\nUsage: crissword <width> <height> <target-words> <optional-words?>")?;

	let max_height = args.pop_front()
		.ok_or("Please provide a max height for the crossword!")?
		.parse::<usize>()
		.map_err(|_| "Please provide a valid max height!\n\nUsage: crissword <width> <height> <target-words> <optional-words?>")?;

	let path_targets = args.pop_front()
		.expect("Please provide a file containing the words for the crossword!");

	let targets_raw = fs::read_to_string(path_targets).unwrap();
	let targets = prepare_words(targets_raw);

	let mut optionals = VecDeque::new();

	if let Some(path_optionals) = args.pop_front() {
		let pool_raw = fs::read_to_string(path_optionals).unwrap();
		optionals = prepare_words(pool_raw);
	}

	create(max_width, max_height, targets, optionals);

	Ok(())
}

fn create(
	max_width: usize,
	max_height: usize,
	mut targets: VecDeque<Vec<char>>,
	mut optionals: VecDeque<Vec<char>>,
)
{
	let target_count = targets.len();
	let optionals_count = optionals.len();

	let mut cwd = Crossword::with_size(max_width, max_height);
	init::plus(&mut cwd, &mut targets);
	optimise::pack(&mut cwd, &mut targets, &mut optionals);

	println!("{cwd}");
	println!("Inserted {} of {target_count} target words", cwd.words().count());
	println!("Used {} of {optionals_count} optional words", optionals.len() - optionals_count);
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
