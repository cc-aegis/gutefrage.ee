use std::env;
use dotenv::dotenv;
use sea_orm::*;

pub(super) async fn set_up_db() -> Result<DatabaseConnection, DbErr> {
    dotenv().ok();

    // create database if it does not exist
    let database_url_short = env::var("DATABASE_URL_SHORT").unwrap();
    let postgres_db = env::var("POSTGRES_DB").unwrap();

    let db = Database::connect(database_url_short).await?;
    let _ = db
        .execute(Statement::from_string(
            db.get_database_backend(),
            format!("CREATE DATABASE \"{postgres_db}\";"),
        ))
        .await;

    // connect to database
    let database_url = env::var("DATABASE_URL").unwrap();
    Database::connect(&database_url).await
}