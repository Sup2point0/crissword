use crate::*;


/// A strategy for scoring how good a crossword is.
#[derive(Copy, Clone, Eq, PartialEq, Hash, Debug)]
pub enum ScoreStrategy
{
	INTERSECTIONS,
	LOOP_DENSITY,
	HYBRID,
}

impl ScoreStrategy
{
	pub fn evaluate(self, explorer: &Explorer) -> f32
	{
		match self
		{
			Self::INTERSECTIONS => Self::extra_intersections(explorer) as f32,
			Self::LOOP_DENSITY  => explorer.crossword.loop_density(),
			Self::HYBRID        => Self::hybrid(explorer),
		}
	}

	fn hybrid(explorer: &Explorer) -> f32
	{
		let cwd = &explorer.crossword;

		(
			100.0 * (
				0.0
				+ 1.0 * cwd.aspect_ratio()
				+ 1.0 * cwd.density()
				+ 1.0 * cwd.peak_density(4)
				+ 1.0 * cwd.tidiness()
				+ 1.0 * cwd.loop_density()
				+ Self::extra_intersections(explorer) as f32
			)
		).round()
	}

	fn extra_intersections(explorer: &Explorer) -> usize
	{
		1 + explorer.crossword.count_intersections().saturating_sub(explorer.target_count)
	}
}
