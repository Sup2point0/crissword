use anyhow as ah;


/// A strategy for picking the next word to try inserting into the crossword.
#[derive(Copy, Clone, Debug)]
pub enum PickStrategy
{
	Longest,
	Intersect,
	// Temperature,
}

impl std::str::FromStr for PickStrategy
{
	type Err = ah::Error;

	fn from_str(s: &str) -> Result<Self, Self::Err>
	{
		match s.to_ascii_lowercase().as_str()
		{
			"longest"   => Ok(Self::Longest),
			"intersect" => Ok(Self::Intersect),
			s => Err(ah::anyhow!("`{s}` is not a known strategy for picking words"))
		}
	}
}
