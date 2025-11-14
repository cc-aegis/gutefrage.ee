use crate::entities::prelude::{Thought, User};
use rocket::serde::json::Json;
use rocket::{State, get};
use sea_orm::{DatabaseConnection, EntityTrait, PaginatorTrait};

#[get("/metrics/thoughts")]
pub async fn thought_metrics(db: &State<DatabaseConnection>) -> Json<u64> {
    Thought::find().count(&**db).await.unwrap().into()
}

#[get("/metrics/users")]
pub async fn user_metrics(db: &State<DatabaseConnection>) -> Json<u64> {
    User::find().count(&**db).await.unwrap().into()
}
