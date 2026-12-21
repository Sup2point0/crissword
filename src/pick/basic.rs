use crate::*;


pub fn longest<'s>(explorer: &mut Explorer<'s>) -> Option<Str<'s>>
{
	explorer.targets.pop_front()
		.or_else(|| explorer.optionals.pop_front())
}
