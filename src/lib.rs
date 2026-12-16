/// Packaged releases use the version selected for their Git tag.
pub const VERSION: &str = match option_env!("AUXIDE_RELEASE_VERSION") {
    Some(version) => version,
    None => env!("CARGO_PKG_VERSION"),
};

#[cfg(test)]
pub mod fake_discord;
#[cfg(test)]
mod gateway_tests;

pub mod audio;
pub mod config;
pub mod discord;
pub mod observability;
pub mod player;
pub mod process;
mod shutdown;
pub mod source;
pub mod spike;
pub mod suggest;
pub mod voice;
