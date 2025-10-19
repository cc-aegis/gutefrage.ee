use crate::auth::crypto::{gen_u128_identifier, generate_jwt, hash_password};
use crate::entities::prelude::User;
use crate::entities::user;
use rocket::response::status::BadRequest;
use rocket::serde::json::Json;
use rocket::{State, post};
use sea_orm::{ActiveValue, DatabaseConnection, EntityTrait};
use serde::Deserialize;
use std::ops::RangeInclusive;

const RESPONSE_NICKNAME_ALREADY_EXISTS: &str = "nickname-already-exists";
const RESPONSE_PASSWORD_TOO_SHORT: &str = "password-too-short";
const RESPONSE_PASSWORD_MUST_CONTAIN_NUMBER: &str = "password-must-contain-number";
const RESPONSE_PASSWORD_MUST_CONTAIN_SPECIAL_CHARACTER: &str =
    "password-must-contain-special-character";
const RESPONSE_PASSWORD_CONTAINS_WHITESPACE: &str = "password-contains-whitespace";
const RESPONSE_NICKNAME_TOO_SHORT: &str = "nickname-too-short";
const RESPONSE_NICKNAME_TOO_LONG: &str = "nickname-too-long";

const MINIMUM_PASSWORD_LENGTH: usize = 8;
const ACCEPTED_NICKNAME_LENGTH: RangeInclusive<usize> = 3..=40;

fn verify_nickname(nickname: &str) -> Result<(), BadRequest<&'static str>> {
    if nickname.len() < *ACCEPTED_NICKNAME_LENGTH.start() {
        Err(BadRequest(RESPONSE_NICKNAME_TOO_SHORT))
    } else if nickname.len() > *ACCEPTED_NICKNAME_LENGTH.end() {
        Err(BadRequest(RESPONSE_NICKNAME_TOO_LONG))
    } else {
        Ok(())
    }
}

fn verify_password(password: &str) -> Result<(), BadRequest<&'static str>> {
    if password.len() < MINIMUM_PASSWORD_LENGTH {
        Err(BadRequest(RESPONSE_PASSWORD_TOO_SHORT))
    } else if !password.chars().any(|c| c.is_numeric()) {
        Err(BadRequest(RESPONSE_PASSWORD_MUST_CONTAIN_NUMBER))
    } else if password.chars().all(|c| c.is_alphanumeric()) {
        Err(BadRequest(RESPONSE_PASSWORD_MUST_CONTAIN_SPECIAL_CHARACTER))
    } else if password.chars().any(|c| c.is_whitespace()) {
        Err(BadRequest(RESPONSE_PASSWORD_CONTAINS_WHITESPACE))
    } else {
        Ok(())
    }
}

#[allow(private_interfaces)]
#[post("/signup", data = "<input>")]
pub async fn signup(
    db: &State<DatabaseConnection>,
    input: Json<SignupBody>,
) -> Result<String, BadRequest<&'static str>> {
    let SignupBody { nickname, password } = input.into_inner();

    let nickname = nickname.trim().to_string();

    verify_nickname(&nickname)?;
    verify_password(&password)?;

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
        .map_err(|_| BadRequest(RESPONSE_NICKNAME_ALREADY_EXISTS))?
        .last_insert_id;

    Ok(generate_jwt(user_id))
}

#[derive(Deserialize)]
struct SignupBody {
    nickname: String,
    password: String,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_verify_nickname() {
        assert_eq!(
            verify_nickname(""),
            Err(BadRequest(RESPONSE_NICKNAME_TOO_SHORT))
        );
        assert_eq!(
            verify_nickname("a"),
            Err(BadRequest(RESPONSE_NICKNAME_TOO_SHORT))
        );
        assert_eq!(
            verify_nickname("ab"),
            Err(BadRequest(RESPONSE_NICKNAME_TOO_SHORT))
        );
        assert_eq!(verify_nickname("abc"), Ok(()));
        assert_eq!(
            verify_nickname("1234567890123456789012345678901234567890"),
            Ok(())
        );
        assert_eq!(
            verify_nickname("12345678901234567890123456789012345678901"),
            Err(BadRequest(RESPONSE_NICKNAME_TOO_LONG))
        );
    }

    #[test]
    fn test_verify_password() {
        assert_eq!(
            verify_password(""),
            Err(BadRequest(RESPONSE_PASSWORD_TOO_SHORT))
        );
        assert_eq!(
            verify_password("1234567"),
            Err(BadRequest(RESPONSE_PASSWORD_TOO_SHORT))
        );
        assert_eq!(
            verify_password("password"),
            Err(BadRequest(RESPONSE_PASSWORD_MUST_CONTAIN_NUMBER))
        );
        assert_eq!(
            verify_password("password123"),
            Err(BadRequest(RESPONSE_PASSWORD_MUST_CONTAIN_SPECIAL_CHARACTER))
        );
        assert_eq!(
            verify_password(" p4ssw@rd"),
            Err(BadRequest(RESPONSE_PASSWORD_CONTAINS_WHITESPACE))
        );
        assert_eq!(
            verify_password("contains 2 spaces!"),
            Err(BadRequest(RESPONSE_PASSWORD_CONTAINS_WHITESPACE))
        );
        assert_eq!(
            verify_password("pw w/\tt4b"),
            Err(BadRequest(RESPONSE_PASSWORD_CONTAINS_WHITESPACE))
        );
        assert_eq!(verify_password("v4l1dpw!"), Ok(()));
        assert_eq!(verify_password("kFxXx%@#7&5&Z!4F6gRu"), Ok(()));
    }
}
