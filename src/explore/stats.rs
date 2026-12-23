use crate::*;

use std::sync::atomic::{ AtomicUsize, AtomicU32, Ordering };


#[derive(Default, Debug)]
pub struct ExplorerStats
{
	pub branches: AtomicUsize,
	pub high_score: AtomicU32,
}

impl ExplorerStats
{
	pub fn new() -> Self
	{
		Default::default()
	}
}

impl std::fmt::Display for ExplorerStats
{
	fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result
	{
		write!(f, "Highest score: {}", self.high_score.load(Ordering::Relaxed))?;

		let branches = self.branches.load(Ordering::Relaxed) / 1000;
		write!(f, "{GREY} · {WHITE}Branches explored: {branches}k")?;
		
		writeln!(f)
	}
}
