//! This module implements _optimisers_: strategies for completing an initialised crossword.

mod exploration;
pub use exploration::{ Explorer };

mod pack;
pub use pack::{ pack };
