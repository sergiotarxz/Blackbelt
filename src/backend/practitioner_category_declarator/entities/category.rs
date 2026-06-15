#[derive(Clone)]
pub struct Category {
    pub id: Option<i32>,
    pub name: String,
}

impl Category {
    pub fn new(name: String) -> Self {
        return Self {
            id: None, name,
        };
    }
    pub fn deserialize(id: i32, name: String) -> Self {
        return Self {
            id: Some(id), name
        }
    }
}
