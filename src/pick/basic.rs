use crate::*;


pub fn longest<'s>(explorer: &mut Explorer<'s>) -> Option<(Str<'s>, WordPriority)>
{
	if let Some(w) = explorer.targets.pop_front() {
		return Some((w, WordPriority::TARGET))
	}

	if let Some(w) = explorer.optionals.pop_front() {
		return Some((w, WordPriority::OPTIONAL))
	}

	None
}
