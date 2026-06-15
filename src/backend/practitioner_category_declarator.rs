pub mod entities;
pub mod repository;
use std::sync::{Arc,Mutex};
use crate::backend::practitioner_category_declarator::entities::category::Category as CategoryEntity;

#[derive(Clone)]
pub struct Declarator {
    repository: Arc<Mutex<repository::category::Category>>,
}

impl Declarator {
    pub fn new(db: Arc<Mutex<diesel::sqlite::SqliteConnection>>) -> Self {
        return Self { repository: Arc::new(Mutex::new(repository::category::Category::new(db.clone()))) };
    }
    pub fn declare(&mut self, name: String) -> Result<Option<i32>, String> {
        let entity = entities::category::Category::new(name);
        let repo = self.repository.clone();
        let mut repo = repo.lock().unwrap();
        return Ok(repo.declare(&entity)?.id);
    }
    pub fn list(&mut self, offset: i32, limit: i32) -> Result<Vec<CategoryEntity>, String> {
        let repo = self.repository.clone();
        let mut repo = repo.lock().unwrap();
        if limit > 100 {
            return Err("Max page size limit is 100".to_owned());
        }
        return Ok(repo.list(offset, limit)?);
    }
    pub fn modify(&mut self, category: &CategoryEntity) -> Result<Option<i32>, String> {
        let repo = self.repository.clone();
        let mut repo = repo.lock().unwrap();
        if let Err(error) = repo.modify(&category) {
            return Err(error);
        }
        return Ok(category.id);
    }

    pub fn delete(&mut self, category: &CategoryEntity) -> Result<(), String> {
        let repo = self.repository.clone();
        let mut repo = repo.lock().unwrap();
        return repo.delete(category);
    }
}
