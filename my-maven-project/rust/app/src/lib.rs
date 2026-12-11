//! CLIQ as a library: the `cliq` command line ([`run`]) and the plain-data interface the
//! Python package is built on ([`api`]).

mod native;

pub use native::api;
pub use native::run;
