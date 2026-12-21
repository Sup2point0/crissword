// it should be pretty unambiguous what these mean so having them global is fine
pub use Direction::ACROSS;
pub use Direction::DOWN;


#[derive(Copy, Clone, Eq, PartialEq, Hash, Debug)]
pub enum Direction { ACROSS, DOWN }

impl Direction
{
	pub fn flip(self) -> Self
	{
		match self {
			ACROSS => DOWN,
			DOWN   => ACROSS,
		}
	}
}

impl std::fmt::Display for Direction
{
	fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result
	{
		match self {
			ACROSS => write!(f, "ACROSS"),
			DOWN   => write!(f, "DOWN"),
		}
	}
}
