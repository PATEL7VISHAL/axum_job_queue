pub mod jobs;
pub mod users;

pub trait DbBmc {
    const TABLE: &'static str;
}
