use crate::*;

use std::sync::{ Mutex };
use std::sync::atomic::{ AtomicUsize, AtomicU8, Ordering };


/// Global stats for many branches of exploration.
/// 
/// This should be allocated inside an `Arc`.
#[derive(Default, Debug)]
pub struct ExplorerStats
{
	pub branches_started: AtomicUsize,
	pub branches_done: AtomicUsize,
	pub high_score: Mutex<f32>,
	pub mean_score: Mutex<f32>,
	pub most_failures: AtomicU8,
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
		{
			let high_score = self.high_score.lock().unwrap();
			write!(f, "Highest Score: {YELLOW}{}", *high_score)?;
		}

		let started = self.branches_started.load(Ordering::Relaxed);
		write!(f, "{GREY} · {WHITE}Branches Started: {YELLOW}{}k", started / 1000)?;

		let done = self.branches_done.load(Ordering::Relaxed);
		write!(f, "{GREY} · {WHITE}Currently Exploring: {YELLOW}{}", started - done)?;

		let failures = self.most_failures.load(Ordering::Relaxed);
		write!(f, "{GREY} · {WHITE}Most Failures: {YELLOW}{failures}")?;
		
		writeln!(f, "{WHITE}")
	}
}
