use diesel::connection::Connection;
use diesel::RunQueryDsl;
use diesel::prelude::*;
use std::sync::{Arc,Mutex};

#[derive(QueryableByName)]
struct OptionValue {
    #[diesel(sql_type = diesel::sql_types::Integer)]
    op_value: i32,
}

pub fn connect() -> Arc<Mutex<diesel::sqlite::SqliteConnection>> {
    let mut path: String = "".to_string();
    if let Ok(userprofile) = std::env::var("USERPROFILE") {
        path += &userprofile;
    } else if let Ok(home) = std::env::var("HOME") {
        path += &home;
    }
    let conn = diesel::sqlite::SqliteConnection::establish(&(path+"/.blackbelt.sqlite"));
    let mut conn = conn.unwrap();
    migrate(&mut conn);
    return Arc::new(Mutex::new(conn));
}

fn migrate(conn: &mut diesel::sqlite::SqliteConnection) {
    let migrations = [
        "CREATE TABLE options (
            op_id INTEGER PRIMARY KEY,
            op_key TEXT NOT NULL,
            op_value TEXT NULL,
            UNIQUE(op_key)
        );",
        "CREATE TABLE practitioner_categories (
            ptc_id INTEGER PRIMARY KEY,
            ptc_name TEXT NOT NULL,
            UNIQUE(ptc_name)
        );",
        "CREATE TABLE belts (
            bt_id INTEGER PRIMARY KEY,
            bt_name TEXT NOT NULL,
            bt_bt_id_promotion INTEGER NULL,
            bt_ptc_id INTEGER NOT NULL,
            UNIQUE (bt_name) 
        );",
        "CREATE TABLE practitioners (
            pt_id INTEGER PRIMARY KEY,
            pt_name TEXT NOT NULL,
            pt_surname TEXT NOT NULL,
            pt_uniq_name TEXT NOT NULL,
            pt_bt_id INTEGER NOT NULL,
            pt_belt_date_since TEXT NOT NULL,
            UNIQUE(pt_uniq_name)
        );",
        "CREATE TABLE practitioner_belts (
            ptb_id INTEGER PRIMARY KEY,
            ptb_pt_id INTEGER NOT NULL,
            ptb_bt_id INTEGER NOT NULL,
            ptb_date_since TEXT NOT NULL
        );",
    ];
    let current_migration = get_current_migration(conn);
    let migrations_size: i32 = migrations.len().try_into().unwrap();
    if current_migration > migrations_size {
        panic!("Something wrong happened current migration greater than the number of transactions {} > {}", current_migration, migrations.len());
    }
    if current_migration == migrations_size {
        // Migrations applied
        return;
    }
    apply_migrations(conn, migrations);
}

fn apply_migrations<const N: usize>(conn: &mut diesel::sqlite::SqliteConnection, migrations: [&str; N]) {
    for (i, migration) in migrations.iter().enumerate() {
        println!("{} {}", i, migration);
        let migration_number = i + 1;
        apply_migration(conn, migration, migration_number);
    }
}

fn apply_migration(conn: &mut diesel::sqlite::SqliteConnection, migration: &str, migration_number: usize) {
    println!("Executing migration {}", migration);
    if let Err(error) = diesel::sql_query(migration).execute(conn) {
        panic!("Migration failed: {}", error);
    }
    let migration_number: i32 = migration_number.try_into().unwrap();
    if let Err(_) = diesel::sql_query("INSERT INTO options (op_key, op_value) VALUES (?, ?)")
            .bind::<diesel::sql_types::Text, _>("migration")
            .bind::<diesel::sql_types::Integer, _>(migration_number)
            .execute(conn) {
        if let Err(error) = diesel::sql_query("UPDATE options SET op_value = ? WHERE op_key = ?;")
                .bind::<diesel::sql_types::Integer, _>(migration_number)
                .bind::<diesel::sql_types::Text, _>("migration")
                .execute(conn) {
            panic!("Migration failed: {}", error);
        }
    }
}

fn get_current_migration(conn: &mut diesel::sqlite::SqliteConnection) -> i32 {
    let query = diesel::sql_query("SELECT op_value FROM options WHERE op_key = ?;");
    let option_value = query.bind::<diesel::sql_types::Text, _>("migration").get_result::<OptionValue>(conn);
    if let Err(error) = option_value {
        println!("Error retrieving migration number, in the first program execution this may not be a error: {}", error);
        return 0;
    }
    return option_value.unwrap().op_value; 
}
