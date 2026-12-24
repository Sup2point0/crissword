//! This module implements [`Explorer`], the primary interface for creating crosswords.

mod explorer;
pub use explorer::{ Explorer, WordPriority };

mod explore_strategy;
pub use explore_strategy::{ ExploreStrategy };

mod explorer_stats;
pub use explorer_stats::{ ExplorerStats };

mod explorer_results;
pub use explorer_results::{ ExplorerResults };
