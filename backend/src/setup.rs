use dotenv::dotenv;
use rocket_cors::AllowedOrigins;
use rocket_cors::Cors;
use sea_orm::*;
use std::env;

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

pub fn get_cors() -> Cors {
    dotenv().ok();
    let frontend_url = env::var("FRONTEND_URL").unwrap();

    let allowed_origins = AllowedOrigins::some_exact(&[&frontend_url]);
    let options = rocket_cors::CorsOptions {
        allowed_origins,
        allow_credentials: true,
        ..Default::default()
    };
    options.to_cors().unwrap()
}
