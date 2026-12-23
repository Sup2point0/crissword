//! This module implements _optimisers_: strategies for completing an initialised crossword.

mod explorer;
pub use explorer::{ Explorer, WordPriority };

mod explore_strategy;
pub use explore_strategy::{ ExploreStrategy };
