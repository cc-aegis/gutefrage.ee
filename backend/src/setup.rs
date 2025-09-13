use std::env;
use dotenv::dotenv;
use sea_orm::*;

pub(super) async fn set_up_db() -> Result<DatabaseConnection, DbErr> {
    dotenv().ok();
    let database_url = env::var("DATABASE_URL").unwrap();
    let db = Database::connect(&database_url).await?;
    Ok(db)
}