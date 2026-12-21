pub const WHITE: &str = "\x1b[0m";
pub const GREY:  &str = "\x1b[90m";


#[cfg(test)]
macro_rules! w {
	($s:literal) => { &$s.chars().collect_vec() };
}

#[cfg(test)]
pub(crate) use w;
