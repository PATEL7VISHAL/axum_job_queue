use fake::{
    Fake,
    faker::{internet::en::SafeEmail, job, name},
};

pub fn get_dummy_name() -> String {
    name::en::Name().fake()
}

pub fn get_dummy_email() -> String {
    SafeEmail().fake()
}
