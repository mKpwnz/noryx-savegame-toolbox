//! Optional synchronous progress events; the GUI transports them without blocking migration work.
pub type Reporter<'a> = &'a dyn Fn(&str);
