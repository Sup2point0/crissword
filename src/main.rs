use crissword::*;

use itertools::Itertools;

use std::collections::{ VecDeque };
use std::env;
use std::fs;


pub fn main()
{
	let mut args: VecDeque<String> = env::args().skip(1).collect();

	if args.len() < 2 {
		
	}

	let path_targets = args.pop_front()
		.expect("Please provide a file containing the words for the crossword");

	let targets_raw = fs::read_to_string(path_targets).unwrap();
	let mut targets = prepare_words(targets_raw);

	let mut pool =
		if let Some(path_pool) = args.pop_front() {
			let pool_raw = fs::read_to_string(path_pool).unwrap();
			prepare_words(pool_raw)
		} else {
			VecDeque::new()
		};
	
	let cwd = init::plus(&mut targets);
	let cwd = optimise::pack(cwd, &mut targets, &mut pool);

	println!("{cwd}");
}

fn prepare_words(raw: String) -> VecDeque<Vec<char>>
{
	raw.lines()
		.map(|s| s.chars().collect_vec())
		.sorted_unstable_by_key(|s| s.len())
		.collect()
}
