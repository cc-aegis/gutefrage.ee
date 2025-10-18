
// TODO: zu login weiterleiten

use chrono::Utc;
use jsonwebtoken::{encode, EncodingKey, Header};
use minio::s3::utils::sha256_hash;
use rocket::{get, post, Responder, State};
use rocket::response::status::BadRequest;
use rocket::serde::json::Json;
use sea_orm::{ActiveValue, DatabaseConnection, EntityTrait};
use serde::Deserialize;
use crate::crypto::{gen_u128_identifier, hash_password};
use crate::entities::prelude::User;
use crate::entities::user;

const RESPONSE_USERNAME_ALREADY_EXISTS: &str = "username-already-exists";

#[post("/signup", data = "<input>")]
pub async fn signup(
    db: &State<DatabaseConnection>,
    input: Json<SignupBody>,
) -> Result<(), BadRequest<&'static str>> {
    let SignupBody { username: nickname, password } = input.into_inner();

    // TODO: check if username and password meet constraints
    /*
    let nickname = match nickname {
        Some(nickname) => Some(validate_str_length(
            &nickname,
            ACCEPTED_NICKNAME_LENGTH,
            BadRequest(RESPONSE_NICKNAME_TOO_SHORT),
            BadRequest(RESPONSE_NICKNAME_TOO_LONG),
        )?),
        None => None,
    };
     */
    let salt = gen_u128_identifier();

    let password_hash = hash_password(&password, &salt);

    let new_user = user::ActiveModel {
        id: Default::default(),
        nickname: ActiveValue::Set(nickname),
        password_hash: ActiveValue::Set(password_hash),
        salt: ActiveValue::Set(salt),
    };

    let it = User::insert(new_user)
        .exec(&**db)
        .await
        .unwrap(); // TODO: return actual error

    Ok(())
}

#[derive(Deserialize)]
struct SignupBody {
    username: String,
    password: String,
}
