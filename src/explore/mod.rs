//! This module implements [`Explorer`], the primary interface for creating crosswords.

mod explorer;
pub use explorer::{ Explorer, WordPriority };

mod explore_strategy;
pub use explore_strategy::{ ExploreStrategy };

mod stats;
pub use stats::{ ExplorerStats };
