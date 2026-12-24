use crate::*;

use std::sync::{ Mutex };
use std::sync::atomic::{ AtomicUsize, AtomicU8, Ordering };
use std::time::{ Instant };


/// Global stats for many branches of exploration.
/// 
/// This should be allocated inside an `Arc`.
#[derive(Debug)]
pub struct ExplorerStats
{
	pub started_at: Instant,
	pub branches_started: AtomicUsize,
	pub branches_done: AtomicUsize,
	pub high_score: Mutex<f32>,
	pub mean_score: Mutex<f32>,
	pub most_failures: AtomicU8,
}

impl ExplorerStats
{
	pub fn start(started_at: Instant) -> Self
	{
		Self {
			started_at,
			branches_started: Default::default(),
			branches_done:    Default::default(),
			high_score:       Default::default(),
			mean_score:       Default::default(),
			most_failures:    Default::default(),
		}
	}
}

impl std::fmt::Display for ExplorerStats
{
	fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result
	{
		{
			let high_score = self.high_score.lock().unwrap();
			write!(f, "{YELLOW}{}{WHITE} highest", *high_score)?;
		}

		let started = self.branches_started.load(Ordering::Relaxed);
		write!(f, "{GREY}, {YELLOW}{}k{WHITE} started", started / 1000)?;

		let elapsed = self.started_at.elapsed();
		let rate = (started as f64 / elapsed.as_secs() as f64 / 1000.0).round();
		write!(f, " {GREY}({YELLOW}{rate}k{GREY}/s) ")?;

		let done = self.branches_done.load(Ordering::Relaxed);
		write!(f, "{GREY}, {YELLOW}{}{WHITE} active", started - done)?;

		let failures = self.most_failures.load(Ordering::Relaxed);
		write!(f, "{GREY}, {WHITE}max {YELLOW}{failures} failures")?;
		
		writeln!(f, "{WHITE}")
	}
}
