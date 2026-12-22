//! This module implements _initialisers_: strategies for starting a crossword from blank.

mod init_strategy;
pub use init_strategy::*;

mod plus;
use plus::{ plus };


use crate::*;

use std::collections::{ VecDeque };


impl InitStrategy
{
	pub fn initialise_crossword(&self, crossword: &mut Crossword, words: &mut VecDeque<Str>)
	{
		match self
		{
			Self::Plus => plus(crossword, words),
		}
	}
}
