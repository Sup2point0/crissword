/// A co-ordinate in the crossword grid.
pub type XY = (isize, isize);

/// The word representation we are using for easy random access and cloning.
pub type Str<'r> = &'r [char];


pub const WHITE: &str = "\x1b[0m";
pub const GREY:  &str = "\x1b[90m";

pub const YELLOW: &str = "\x1b[93m";
pub const CYAN:   &str = "\x1b[96m";

pub const PREV:  &str = "\x1b[F";
pub const CLEAR: &str = "\r\x1b[2K\r";


#[cfg(test)]
macro_rules! w {
	($s:literal) => {
		std::boxed::Box::leak(
			std::boxed::Box::new(
				itertools::Itertools::collect_vec($s.chars())
			)
		)
	};
}

#[cfg(test)]
pub(crate) use w;
