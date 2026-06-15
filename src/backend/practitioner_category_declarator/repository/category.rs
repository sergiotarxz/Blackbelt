use std::sync::{Arc,Mutex};
use diesel::RunQueryDsl;
use crate::backend::practitioner_category_declarator::entities::category::Category as CategoryEntity;
use diesel::prelude::*;

pub struct Category {
    db: Arc<Mutex<diesel::sqlite::SqliteConnection>>,
}

#[derive(QueryableByName)]
struct CategoryEntityDB {
    #[diesel(sql_type = diesel::sql_types::Text)]
    ptc_name: String,
    #[diesel(sql_type = diesel::sql_types::Integer)]
    ptc_id: i32,
}

impl Category {
    pub fn new(db: Arc<Mutex<diesel::sqlite::SqliteConnection>>) -> Self {
        return Self { db: db.clone() };
    }
    pub fn declare(&mut self, category: &CategoryEntity) -> Result<CategoryEntity, String> {
        let db = self.db.clone();
        {
            let mut db = db.lock().unwrap();
            if let Err(error) = diesel::sql_query("INSERT INTO practitioner_categories (ptc_name) VALUES (?);")
                .bind::<diesel::sql_types::Text, _>(category.name.clone())
                .execute(&mut *db) {
                return Err(error.to_string().to_owned());
            }
        }
        println!("Created category");
        return Ok(self.search_name(category.name.clone())?);
    }
    pub fn modify(&mut self, category: &CategoryEntity) -> Result<(), String> {
        let db = self.db.clone();
        {
            let mut db = db.lock().unwrap();
            if let Err(error) = diesel::sql_query("UPDATE practitioner_categories SET ptc_name = ? WHERE ptc_id = ?")
                .bind::<diesel::sql_types::Text, _>(category.name.clone())
                .bind::<diesel::sql_types::Integer, _>(category.id.expect("Cannot modify uncreated category"))
                .execute(&mut *db) {
                return Err(error.to_string().to_owned());
            }
        }
        println!("Modified category");
        return Ok(());
    }
    pub fn search_name(&mut self, name: String) -> Result<CategoryEntity, String> {
        let db = self.db.clone();
        let result = {
            let mut db = db.lock().unwrap();
            let result_inner = diesel::sql_query("SELECT ptc_id, ptc_name FROM practitioner_categories WHERE ptc_name = ?;")
                .bind::<diesel::sql_types::Text, _>(name)
                .get_result::<CategoryEntityDB>(&mut *db);
            result_inner
        };
        if let Err(error) = result {
            return Err(error.to_string().to_owned());
        }
        println!("Found category");
        let result = result.unwrap();
        return Ok(CategoryEntity::deserialize(result.ptc_id, result.ptc_name));
    }

    pub fn list(&mut self, offset: i32, limit: i32) -> Result<Vec<CategoryEntity>, String> {
        let db = self.db.clone();
        let mut db = db.lock().unwrap();
        let result = diesel::sql_query("SELECT ptc_id, ptc_name FROM practitioner_categories ORDER BY ptc_id DESC LIMIT ? OFFSET ?;")
            .bind::<diesel::sql_types::Integer, _>(limit)
            .bind::<diesel::sql_types::Integer, _>(offset)
            .get_results::<CategoryEntityDB>(&mut *db);
        if let Err(error) = result {
            return Err(error.to_string().to_owned());
        }
        let result = result.unwrap();
        return Ok(result.into_iter().map(|c| CategoryEntity::deserialize(c.ptc_id, c.ptc_name)).collect());
    }

    pub fn delete(&mut self, category: &CategoryEntity) -> Result<(), String> {
        let db = self.db.clone();
        {
            let mut db = db.lock().unwrap();
            if let None = category.id {
                return Err("Category not initialized".to_owned());
            }
            let id = category.id.expect("");
            if let Err(error) = diesel::sql_query("DELETE FROM practitioner_categories WHERE ptc_id = ?")
                .bind::<diesel::sql_types::Integer, _>(id)
                .execute(&mut *db) {
                return Err(error.to_string().to_owned());
            }
        }
        return Ok(());
    }
}
