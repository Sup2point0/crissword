//! Global type aliases for convenience


/// A co-ordinate in the crossword grid.
pub type XY = (isize, isize);

/// The word representation we are using for easy random access and cloning.
pub type Str<'r> = &'r [char];
