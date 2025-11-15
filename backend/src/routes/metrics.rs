use crate::entities::prelude::{Thought, User};
use rocket::serde::Serialize;
use rocket::serde::json::Json;
use rocket::{State, get};
use sea_orm::{DatabaseConnection, EntityTrait, PaginatorTrait};

#[allow(private_interfaces)]
#[get("/metrics")]
pub async fn metrics(db: &State<DatabaseConnection>) -> Json<MetricsResult> {
    let thought_count = Thought::find().count(&**db).await.unwrap();
    let user_count = User::find().count(&**db).await.unwrap();

    Json(MetricsResult {
        thought_count,
        user_count,
    })
}

#[derive(Serialize)]
struct MetricsResult {
    thought_count: u64,
    user_count: u64,
}
