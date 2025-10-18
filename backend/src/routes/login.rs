use crate::crypto::{generate_jwt, hash_password};
use crate::entities::prelude::User;
use crate::entities::user;
use rocket::response::status::BadRequest;
use rocket::serde::json::Json;
use rocket::{State, post};
use sea_orm::ColumnTrait;
use sea_orm::{DatabaseConnection, EntityTrait, QueryFilter};
use serde::Deserialize;

const RESPONSE_USER_DOES_NOT_EXIST: &str = "user-does-not-exist";
const RESPONSE_INCORRECT_PASSWORD: &str = "incorrect-password";

#[allow(private_interfaces)]
#[post("/login", data = "<input>")]
pub async fn login(
    db: &State<DatabaseConnection>,
    input: Json<LoginBody>,
) -> Result<String, BadRequest<&'static str>> {
    let LoginBody { username, password } = input.into_inner();
    let user = User::find()
        .filter(user::Column::Nickname.eq(username))
        .one(&**db)
        .await
        .unwrap()
        .ok_or(BadRequest(RESPONSE_USER_DOES_NOT_EXIST))?;

    if hash_password(&password, &user.salt) != user.password_hash {
        return Err(BadRequest(RESPONSE_INCORRECT_PASSWORD));
    }

    let token = generate_jwt(user.id);

    Ok(token)
}

#[derive(Deserialize)]
struct LoginBody {
    username: String,
    password: String,
}
