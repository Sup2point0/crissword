use crissword::*;

use itertools::Itertools;

use std::env;
use std::fs;


pub fn main()
{
	let mut args: Vec<String> = env::args().collect();

	if args.len() < 2 {
		panic!("Please provide a file containing the words for the crossword")
	}

	let raw = fs::read_to_string(args.remove(1)).unwrap();
	let mut words = raw.lines().map(|s| s.chars().collect_vec()).collect_vec();
	
	let cwd = init::plus(&mut words).unwrap();

	println!("{cwd}");
}
