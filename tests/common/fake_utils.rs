use fake::{
    faker::{internet::en::SafeEmail, name},
    Fake,
};

pub fn get_dummy_name() -> String {
    name::en::Name().fake()
}

pub fn get_dummy_email() -> String {
    SafeEmail().fake()
}
