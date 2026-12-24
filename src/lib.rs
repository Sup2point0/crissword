#![allow(non_camel_case_types)]
#![allow(unused_doc_comments)]


/// # Shared global utilities
mod utils;
pub use utils::*;


/// # Crossword data structure
mod crossword;
pub use crossword::{ Crossword, Word, Direction, ACROSS, DOWN };

/// # Crossword creation
pub mod explore;
pub use explore::{ Explorer, ExploreStrategy, WordPriority, ExplorerStats, ExplorerResults };


/// # Initialisation strategies
pub mod init;
pub use init::{ InitStrategy };

/// # Word-picking strategies
pub mod pick;
pub use pick::{ PickStrategy };

/// # Crossword scoring strategies
pub mod score;
pub use score::{ ScoreStrategy };
