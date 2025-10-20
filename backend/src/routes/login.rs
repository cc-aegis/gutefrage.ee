use crate::auth::crypto::{generate_jwt, hash_password};
use crate::entities::prelude::User;
use crate::entities::user;
use rocket::response::status::BadRequest;
use rocket::serde::json::Json;
use rocket::{State, post};
use sea_orm::ColumnTrait;
use sea_orm::{DatabaseConnection, EntityTrait, QueryFilter};
use serde::Deserialize;

const RESPONSE_MISSING_NICKNAME: &str = "missing-nickname";
const RESPONSE_MISSING_PASSWORD: &str = "missing-password";

const RESPONSE_USER_DOES_NOT_EXIST: &str = "user-does-not-exist";
const RESPONSE_INCORRECT_PASSWORD: &str = "incorrect-password";

#[cfg(not(tarpaulin_include))]
#[allow(private_interfaces)]
#[post("/login", data = "<input>")]
pub async fn login(
    db: &State<DatabaseConnection>,
    input: Json<LoginBody>,
) -> Result<String, BadRequest<&'static str>> {
    let LoginBody { nickname, password } = input.into_inner();

    let nickname = nickname.trim();
    let password = password.trim();

    if nickname.is_empty() {
        return Err(BadRequest(RESPONSE_MISSING_NICKNAME));
    }

    if password.is_empty() {
        return Err(BadRequest(RESPONSE_MISSING_PASSWORD));
    }

    let user = User::find()
        .filter(user::Column::Nickname.eq(nickname))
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
    nickname: String,
    password: String,
}
