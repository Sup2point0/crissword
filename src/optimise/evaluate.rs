pub trait Evaluate
{
	/// How good do we think this _unfinished_ crossword is looking so far?
	fn potential(&self) -> f32
	{
		self.score()
	}

	/// How good do we think this _finished_ crossword looks?
	fn score(&self) -> f32;
}
