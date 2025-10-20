use crate::auth::request::{Auth, AuthOptional};
use crate::entities::prelude::User;
use crate::minio::Minio;
use rocket::response::status::BadRequest;
use rocket::serde::json::Json;
use rocket::{State, get};
use sea_orm::{DatabaseConnection, EntityTrait};
use serde::Serialize;

#[cfg(not(tarpaulin_include))]
#[allow(private_interfaces)]
#[get("/me")]
pub async fn me<'a>(db: &State<DatabaseConnection>, auth: Auth) -> Result<Json<UserData>, ()> {
    let model = User::find_by_id(auth.user_id)
        .one(&**db)
        .await
        .unwrap()
        .unwrap();

    Ok(Json(UserData {
        user_id: model.id,
        nickname: model.nickname,
    }))
}

#[derive(Serialize)]
struct UserData {
    user_id: i32,
    nickname: String,
}
