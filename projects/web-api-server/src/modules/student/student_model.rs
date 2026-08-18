use serde::{Deserialize, Serialize};

#[derive(Deserialize, Serialize)]
pub struct Student {
    pub nik: String,
    pub name: String,
    pub class: String,

}