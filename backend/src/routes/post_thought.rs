use std::ops::RangeInclusive;
use rocket::{post, State};
use rocket::serde::Deserialize;
use rocket::serde::json::Json;
use sea_orm::{ActiveValue, DatabaseConnection, EntityTrait};
use crate::entities::prelude::Thought;
use crate::entities::thought;

const ACCEPTED_USERNAME_LENGTH: RangeInclusive<usize> = 3..=40;
const ACCEPTED_THOUGHT_LENGTH: RangeInclusive<usize> = 1..=480;

const RESPONSE_DATABASE_ERROR: &str = "database-error";
const RESPONSE_NICKNAME_TOO_SHORT: &str = "nickname-too-short";
const RESPONSE_NICKNAME_TOO_LONG: &str = "nickname-too-long";
const RESPONSE_THOUGHT_TOO_SHORT: &str = "thought-too-short";
const RESPONSE_THOUGHT_TOO_LONG: &str = "thought-too-long";

#[derive(Deserialize)]
#[serde(crate = "rocket::serde")]
struct NewThought {
    nickname: Option<String>,
    content: String,
}

fn validate_str_length(
    str: &str,
    accepted_length: RangeInclusive<usize>,
    error_if_less: &'static str,
    error_if_greater: &'static str,
) -> Result<String, &'static str> {
    let trimmed = str.trim();
    let len = trimmed.len();
    if len < *accepted_length.start() {
        Err(error_if_less)
    } else if len > *accepted_length.end() {
        Err(error_if_greater)
    } else {
        Ok(trimmed.to_string())
    }
}

#[allow(private_interfaces)]
#[post("/thoughts", data = "<input>")]
pub async fn post_thought(db: &State<DatabaseConnection>, input: Json<NewThought>) -> Result<(), &'static str> {
    let NewThought { nickname, content } = input.into_inner();

    let nickname = match nickname {
        Some(n) => Some(validate_str_length(&n,ACCEPTED_USERNAME_LENGTH, RESPONSE_NICKNAME_TOO_SHORT, RESPONSE_NICKNAME_TOO_LONG)?),
        None => None,
    };
    let content = validate_str_length(&content, ACCEPTED_THOUGHT_LENGTH, RESPONSE_THOUGHT_TOO_SHORT, RESPONSE_THOUGHT_TOO_LONG)?;

    let new_thought = thought::ActiveModel {
        nickname: ActiveValue::Set(nickname),
        content: ActiveValue::Set(content),
        upvotes: ActiveValue::Set(0),
        downvotes: ActiveValue::Set(0),
        ..Default::default()
    };

    Thought::insert(new_thought)
        .exec(&**db)
        .await
        .map_err(|_| RESPONSE_DATABASE_ERROR)?;
    Ok(())
}