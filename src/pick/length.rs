use crate::*;


impl PickStrategy
{
	pub(super) fn longest<'s>(explorer: &mut Explorer<'s>) -> Vec<WordPick<'s>>
	{
		explorer.targets.sort_unstable_by_key(|s| s.len());
		explorer.optionals.sort_unstable_by_key(|s| s.len());

		if let Some(w) = explorer.targets.pop() {
			return vec![(w, WordPriority::TARGET)]
		}

		if let Some(w) = explorer.optionals.pop() {
			return vec![(w, WordPriority::OPTIONAL)]
		}

		vec![]
	}


	pub(super) fn shortest<'s>(explorer: &mut Explorer<'s>) -> Vec<WordPick<'s>>
	{
		explorer.targets.sort_unstable_by_key(|s| 0 - s.len());
		explorer.optionals.sort_unstable_by_key(|s| 0 - s.len());

		if let Some(w) = explorer.targets.pop() {
			return vec![(w, WordPriority::TARGET)]
		}

		if let Some(w) = explorer.optionals.pop() {
			return vec![(w, WordPriority::OPTIONAL)]
		}

		vec![]
	}
}
