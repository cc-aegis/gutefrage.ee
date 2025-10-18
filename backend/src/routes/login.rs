use chrono::Utc;
use jsonwebtoken::{encode, EncodingKey, Header};
use minio::s3::utils::sha256_hash;
use rocket::{get, post, State};
use rocket::response::status::BadRequest;
use rocket::serde::json::Json;
use sea_orm::ColumnTrait;
use sea_orm::prelude::Expr;
use sea_orm::{DatabaseConnection, EntityTrait, QueryFilter};
use serde::{Deserialize, Serialize};
use crate::crypto::{hash_password, UserClaims};
use crate::entities::prelude::User;
use crate::entities::user;

const JWT_EXPIRATION_TIME_SECONDS: usize = 86400;

const RESPONSE_USER_DOES_NOT_EXIST: &str = "user-does-not-exist";
const RESPONSE_INCORRECT_PASSWORD: &str = "incorrect-password";

// TODO: use actual secret from .env or smth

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
        return Err(BadRequest(RESPONSE_INCORRECT_PASSWORD))
    }

    let user_claim = UserClaims {
        user_id: user.id,
        // TODO: add 86400s by hand or smth
        exp: Utc::now()
            .checked_add_signed(chrono::Duration::seconds(JWT_EXPIRATION_TIME_SECONDS as i64))
            .expect("Invalid timestamp")
            .timestamp() as usize,
    };

    // TODO: store secret in .env
    let token = encode(&Header::default(), &user_claim, &EncodingKey::from_secret("secret".as_bytes())).unwrap();

    Ok(token)
}

#[derive(Deserialize)]
struct LoginBody {
    username: String,
    password: String,
}