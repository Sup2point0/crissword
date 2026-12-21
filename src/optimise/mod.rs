//! This module implements _optimisers_: strategies for completing an initialised crossword.

mod explorer;
pub use explorer::{ Explorer, WordPriority };

mod evaluate;
pub(self) use evaluate::{ Evaluate };

mod pack;
pub use pack::{ pack };

