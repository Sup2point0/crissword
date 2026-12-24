use crate::*;

use itertools::Itertools;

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
#[derive(Clone, Debug)]
pub struct Explorer<'s>
{
	/// This explorer’s working copy of the crossword.
	pub crossword: Crossword,

	/// Target words to definitely include in the crossword if possible.
	pub targets: Vec<Str<'s>>,

	/// A much larger pool of words from which to choose the most suitable.
	pub optionals: Vec<Str<'s>>,
	// TODO migrate to used set (since we anticipate `optionals` being huge)

	/// Words that we failed to fit into the crossword, to retry at some point.
	/// 
	/// These words are flushed and reinserted into `.targets` and `.optionals`whenever we successfully insert a word, since that can open up opportunities again to insert words that previously failed.
	/// 
	/// This is a FI-LO stack in descending order of optimality, so that when we restore the words the best ones come last (at the end of `.targets` or `.explorers`).
	pub failed: Vec<(Str<'s>, WordPriority)>,

	/// What strategy are we using for picking the next word to insert?
	pub strategies: ExploreStrategy,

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
	) -> Vec<Explorer<'s>>
	{
		let mut out = vec![];

		let mut explorer = Self {
			crossword: Crossword::with_size(max_width, max_height),
			targets, optionals,
			failed: vec![],
			strategies,
			stats,
		};

		explorer.strategies.init.initialise_crossword(
			&mut explorer.crossword,
			&mut explorer.targets
		);
		
		explorer.step(&mut out);

		out
	}

	/// Run one iteration of `explorer`, accumulating the result into `out` if finished.
	fn step(mut self, out: &mut Vec<Self>)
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

		let score = self.strategies.score.evaluate(&self.crossword);

		/* Atomically update high score */
		let mut data = self.stats.high_score.lock().unwrap();

		if score > *data {
			*data = score;
			std::mem::drop(data);
			
			println!(
				"{}\nSize: {CYAN}{}×{}{GREY} · {WHITE}Words Left: {CYAN}{}{GREY} · {WHITE}Strategies: {CYAN}{:?}{WHITE}\n",
				self.crossword, self.crossword.width(), self.crossword.height(), self.targets.len(), self.strategies,
			);
		}
		
		// out.push(self);
	}

	/// Explore every way of adding `target` to `self.crossword`, accumulating the results into `out`.
	/// 
	/// Errors if the word could not be added.
	fn try_add_word(&mut self,
		target: Str<'s>,
		priority: WordPriority,
		out: &mut Vec<Self>,
	)
	{
		/* Did we manage to find a way of fitting `target`? */
		let mut did_fit = false;

		// TODO(minor) optimise to avoid dropping original `explorer`
		let cwd = &self.crossword;

		for word in cwd.words().collect_vec()
		{
			for (i, j) in Crossword::find_intersections(&word.answer, target)
			{
				/* Calculate where we should start from, to intersect with this word */
				let x: isize;
				let y: isize;
				match word.direction {
					ACROSS => { x = word.x + i as isize; y = word.y - j as isize; }
					DOWN   => { x = word.x - j as isize; y = word.y + i as isize; }
				}
				
				let direction = word.direction.flip();

				if let Ok(..) = cwd.check_can_insert_word((x, y), direction, target)
				{
					/* We successfully fit a word! */
					if !did_fit {
						did_fit = true;

						/* Flush `.failed` to retry those words */
						/* NOTE: We only want to flush `failed` once inside this function, which we do on the first assignment to `did_fit`. */
						/* NOTE: `.failed` is in descending order of optimality, so reversing we reinsert the best words last. */
						for (answer, priority) in self.failed.drain(..).rev() {
							match priority {
								WordPriority::TARGET => self.targets.push(answer),
								WordPriority::OPTIONAL => self.optionals.push(answer),
							}
						}
					}

					self.stats.branches_started.fetch_add(1, Ordering::Relaxed);

					let mut branch = self.clone();
					branch.crossword.unchecked_insert_word((x, y), direction, target);
					branch.step(out);
				}
			}
		}

		/* This word couldn’t go anywhere, retry it later */
		if !did_fit {
			self.failed.push((target, priority))
		}
	}
}
