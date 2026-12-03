pub(crate) mod error;
pub(crate) mod middleware;
pub(crate) mod service;
pub(crate) mod token;

pub const ACCESS_TOKEN_COOKIE: &'static str = "access_token";
pub const ACCESS_TOKEN_PREFIX: &'static str = "access_token=";
