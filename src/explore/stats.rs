use std::sync::atomic::{ AtomicUsize, AtomicU32 };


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
