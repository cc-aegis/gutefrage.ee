use std::ops::RangeInclusive;
use rocket::{post, State};
use rocket::serde::Deserialize;
use rocket::serde::json::Json;
use sea_orm::{ActiveValue, DatabaseConnection, EntityTrait};
use crate::entities::prelude::Thought;
use crate::entities::thought;

const ACCEPTED_USERNAME_LENGTH: RangeInclusive<usize> = 3..=40;
const ACCEPTED_THOUGHT_LENGTH: RangeInclusive<usize> = 1..=480;

#[derive(Deserialize)]
#[serde(crate = "rocket::serde")]
struct NewThought {
    nickname: Option<String>,
    content: String,
}

fn filter_length(str: &str, accepted_length: RangeInclusive<usize>) -> Option<String> {
    let trimmed = str.trim();
    accepted_length.contains(&trimmed.len())
        .then(|| trimmed.to_string())
}

#[allow(private_interfaces)]
#[post("/thoughts", data = "<input>")]
pub async fn post_thought(db: &State<DatabaseConnection>, input: Json<NewThought>) {
    let NewThought { nickname, content } = input.into_inner();

    let nickname = nickname
        .and_then(|nickname| filter_length(&nickname, ACCEPTED_USERNAME_LENGTH));
    let content = filter_length(&content, ACCEPTED_THOUGHT_LENGTH)
        .expect("invalid thought length");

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
        .unwrap();
}