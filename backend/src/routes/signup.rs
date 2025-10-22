use crate::auth::crypto::{
    gen_u128_identifier, generate_jwt, hash_password, verify_nickname_rules, verify_password_rules,
};
use crate::entities::prelude::User;
use crate::entities::user;
use rocket::response::status::BadRequest;
use rocket::serde::json::Json;
use rocket::{State, post};
use sanitize_html::rules::Rules;
use sanitize_html::sanitize_str;
use sea_orm::{ActiveValue, DatabaseConnection, EntityTrait};
use serde::Deserialize;

const RESPONSE_NICKNAME_ALREADY_TAKEN: &str = "nickname-already-taken";
const RESPONSE_INVALID_NICKNAME: &str = "invalid-nickname";

#[cfg(not(tarpaulin_include))]
#[allow(private_interfaces)]
#[post("/signup", data = "<input>")]
pub async fn signup(
    db: &State<DatabaseConnection>,
    input: Json<SignupBody>,
) -> Result<String, BadRequest<&'static str>> {
    let SignupBody { nickname, password } = input.into_inner();

    let nickname = nickname.trim().to_string();

    let sanitized = sanitize_str(&Rules::default(), &nickname)
        .unwrap();

    if sanitized != nickname {
        return Err(BadRequest(RESPONSE_INVALID_NICKNAME));
    }

    verify_nickname_rules(&nickname)?;
    verify_password_rules(&password)?;

    let salt = gen_u128_identifier();

    let password_hash = hash_password(&password, &salt);

    let new_user = user::ActiveModel {
        id: Default::default(),
        nickname: ActiveValue::Set(nickname),
        password_hash: ActiveValue::Set(password_hash),
        salt: ActiveValue::Set(salt),
    };

    let user_id = User::insert(new_user)
        .exec(&**db)
        .await
        .map_err(|_| BadRequest(RESPONSE_NICKNAME_ALREADY_TAKEN))?
        .last_insert_id;

    Ok(generate_jwt(user_id))
}

#[derive(Deserialize)]
struct SignupBody {
    nickname: String,
    password: String,
}
