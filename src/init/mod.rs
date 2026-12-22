//! This module implements _initialisers_: strategies for starting a crossword from blank.

mod init_strategy;
pub use init_strategy::{ InitStrategy };


mod plus;
use plus::{ plus };

