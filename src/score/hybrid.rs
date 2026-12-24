use crate::*;


pub fn hybrid(cwd: &Crossword) -> f32
{
	(
		100.0 * (
			0.0
			+ 1.0 * cwd.aspect_ratio()
			+ 2.0 * cwd.density()
			+ 2.0 * cwd.peak_density(4)
			+ 1.0 * cwd.tidiness()
			+ 1.0 * cwd.loop_density()
		)
	).round()
}
