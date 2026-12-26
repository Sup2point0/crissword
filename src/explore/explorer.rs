use crate::*;

use std::sync::atomic::{ Ordering };


/// Which word pool a word came from.
#[derive(Copy, Clone, Eq, PartialEq, Hash, Debug)]
pub enum WordPriority
{
	/// This word should definitely be included in the crossword if possible.
	TARGET,

	/// This is a supplemental word that could be included to make a better crossword.
	OPTIONAL,
}

/// One branch of exploration for creating a crossword.
/// 
/// Though fairly large, we do and should `.clone()` this structure – it’s how we explore different branches in isolation.
#[derive(Clone, Debug)]
pub struct Explorer<'s>
{
	/// This explorer’s working copy of the crossword.
	pub crossword: Crossword<'s>,

	/// Target words to definitely include in the crossword if possible.
	pub targets: Vec<Str<'s>>,

	/// A much larger pool of words from which to choose the most suitable.
	pub optionals: Vec<Str<'s>>,

	/// Target words that we failed to fit into the crossword, to retry at some point.
	/// 
	/// These words are flushed and reinserted into [`Self::targets`] whenever we successfully insert a word, since that can open up opportunities again to insert words that previously failed.
	/// 
	/// This is a FI-LO stack in descending order of optimality, so that when we restore the words the best ones come last.
	pub failed_targets: Vec<Str<'s>>,

	/// Optional words that we failed to fit into the crossword, to retry at some point.
	/// 
	/// See [`Self::failed_targets`] for details.
	pub failed_optionals: Vec<Str<'s>>,

	/// What strategy are we using for picking the next word to insert?
	pub strategies: ExploreStrategy,

	/// How many target words did we originally have?
	pub target_count: usize,

	pub stats: &'s ExplorerStats,
}


impl<'s> Explorer<'s>
{
	pub const MAX_FAILURES: u8 = 8;


	/// Run the explorer to find ways of adding words from `targets` and `optionals` to `crossword`.
	/// 
	/// This does its best to fit _all_ words from `targets`, with help from `optionals`, to create a _packed_ and high-scoring crossword.
	pub fn explore(
		max_width: usize,
		max_height: usize,
		targets: Vec<Str<'s>>,
		optionals: Vec<Str<'s>>,
		strategies: ExploreStrategy,
		stats: &'s ExplorerStats,
		out: &ExplorerResults<'s>,
	)
	{
		let base = Self {
			crossword: Crossword::with_size(max_width, max_height),
			target_count: targets.len(),
			targets,
			optionals,
			failed_targets: vec![],
			failed_optionals: vec![],
			strategies,
			stats,
		};

		for explorer in base.strategies.init.initialise_crossword(base) {
			explorer.step(out);
		}
	}

	/// Run one iteration of `explorer`, accumulating the result into `out` if finished.
	fn step(mut self, out: &ExplorerResults<'s>)
	{
		/* NOTE: Need to copy strategy to avoid borrow clashes */
		let strategy = self.strategies.pick;

		/* If we fail enough times, it’s probably an indication that it’s safe to stop since we can’t improve anymore */
		for failures in 0..Self::MAX_FAILURES
		{
			self.stats.most_failures.fetch_max(failures, Ordering::Relaxed);

			let Some((target, priority)) = strategy.pick_next_word(&mut self)
				else { continue };

			self.try_add_word(target, priority, out);
		}

		/* Explorer has finished, this is the crossword it ended up with! */
		self.stats.branches_done.fetch_add(1, Ordering::Relaxed);

		let score = self.strategies.score.evaluate(&self);

		/* Atomically update high score */
		{
			let mut data = self.stats.high_score.lock().unwrap();

			if score > *data {
				*data = score;
				std::mem::drop(data);
				
				println!(
					"{}\nScore: {CYAN}{score}{GREY} · {WHITE}Size: {CYAN}{}×{}{GREY} · {WHITE}Words Left: {CYAN}{}{GREY} · {WHITE}Strategies: {CYAN}{:?}{WHITE}\n",
					self.crossword, self.crossword.width(), self.crossword.height(), self.targets.len(), self.strategies,
				);
			}
		}
		
		out.push(self, score);
	}

	/// Explore every way of adding `word` to `self.crossword`, accumulating the results into `out`.
	/// 
	/// Errors if the word could not be added.
	fn try_add_word(&mut self,
		word: Str<'s>,
		priority: WordPriority,
		out: &ExplorerResults<'s>,
	)
	{
		/// Did we manage to find a way of fitting `word`?
		let mut did_fit = false;

		let cwd = &self.crossword;
		let should_cache = priority == WordPriority::TARGET;

		for existing in cwd.words()
		{
			for &(i, j) in Crossword::find_intersections(&existing.answer, word, should_cache).iter()
			{
				/* Calculate where we should start from, to intersect with this word */
				let x: isize;
				let y: isize;
				match existing.direction {
					ACROSS => { x = existing.x + i as isize; y = existing.y - j as isize; }
					DOWN   => { x = existing.x - j as isize; y = existing.y + i as isize; }
				}
				
				let direction = existing.direction.flip();

				if let Ok(..) = cwd.check_can_insert_word((x, y), direction, word)
				{
					/* We successfully fit a word! */
					if !did_fit {
						/* NOTE: We only want to flush `failed` once inside this function, which we do on the first assignment to `did_fit`. */
						did_fit = true;

						/* Flush failed words to retry them */
						
						/* NOTE: `.failed_*` are in descending order of optimality, so reversing means we reinsert the best words last. */
						for target in self.failed_targets.drain(..).rev() {
							self.targets.push(target);
						}
						for optional in self.failed_optionals.drain(..).rev() {
							self.optionals.push(optional);
						}
					}

					self.stats.branches_started.fetch_add(1, Ordering::Relaxed);

					let mut branch = self.clone();
					branch.crossword.unchecked_insert_word((x, y), direction, word);
					branch.step(out);
				}
			}
		}

		/* This word couldn’t go anywhere, retry it later */
		if !did_fit {
			match priority {
				WordPriority::TARGET   => self.failed_targets.push(word),
				WordPriority::OPTIONAL => self.failed_targets.push(word),
			}
		}
	}
}
