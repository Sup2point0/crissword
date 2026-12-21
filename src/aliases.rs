//! Global type aliases for convenience


pub type XY = (isize, isize);

/// The word representation we are using for easy random access and cloning.
pub type Str<'r> = &'r [char];
