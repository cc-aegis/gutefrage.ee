use crate::ConnectionMapType;
use crate::auth::request::Auth;
use crate::entities::prelude::Thought;
use crate::entities::thought;
use crate::minio::Minio;
use crate::socket::post::stream_post_addition;
use crate::socket::redis::store_new_message_id;
use redis::Connection;
use redis::cluster_async::ClusterConnection;
use rocket::response::status::BadRequest;
use rocket::serde::Deserialize;
use rocket::serde::json::Json;
use rocket::tokio::sync::Mutex;
use rocket::{State, post};
use sanitize_html::rules::Rules;
use sanitize_html::sanitize_str;
use sea_orm::{ActiveValue, DatabaseConnection, EntityTrait};
use std::ops::{DerefMut, RangeInclusive};

const ACCEPTED_TITLE_LENGTH: RangeInclusive<usize> = 1..=80;
const ACCEPTED_THOUGHT_LENGTH_WITHOUT_ATTACHMENTS: RangeInclusive<usize> = 1..=480;
const ACCEPTED_THOUGHT_LENGTH_WITH_ATTACHMENTS: RangeInclusive<usize> = 0..=480;

const RESPONSE_TITLE_TOO_SHORT: &str = "title-too-short";
const RESPONSE_TITLE_TOO_LONG: &str = "title-too-long";
const RESPONSE_THOUGHT_TOO_SHORT: &str = "thought-too-short";
const RESPONSE_THOUGHT_TOO_LONG: &str = "thought-too-long";
const RESPONSE_MEDIA_NOT_FOUND: &str = "media-not-found";

#[derive(Deserialize)]
#[serde(crate = "rocket::serde")]
struct NewThought {
    is_anonymous: bool,
    title: String,
    content: String,
    media_ids: Vec<String>,
}

fn validate_str_length<E>(
    str: &str,
    accepted_length: RangeInclusive<usize>,
    error_if_less: E,
    error_if_greater: E,
) -> Result<String, E> {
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
pub async fn post_thought(
    db: &State<DatabaseConnection>,
    minio: &State<Minio>,
    input: Json<NewThought>,
    auth: Auth,
    redis_conn: &State<Mutex<Connection>>,
) -> Result<(), BadRequest<&'static str>> {
    let NewThought {
        is_anonymous,
        title,
        content,
        media_ids,
    } = input.into_inner();

    let user_id = auth.user_id;

    let title = sanitize_str(&Rules::default(), &title).unwrap();

    let title = validate_str_length(
        &title,
        ACCEPTED_TITLE_LENGTH,
        BadRequest(RESPONSE_TITLE_TOO_SHORT),
        BadRequest(RESPONSE_TITLE_TOO_LONG),
    )?;

    let content = sanitize_str(&Rules::default(), &content).unwrap();

    let content = validate_str_length(
        &content,
        match media_ids.as_slice() {
            [] => ACCEPTED_THOUGHT_LENGTH_WITHOUT_ATTACHMENTS,
            [_, ..] => ACCEPTED_THOUGHT_LENGTH_WITH_ATTACHMENTS,
        },
        BadRequest(RESPONSE_THOUGHT_TOO_SHORT),
        BadRequest(RESPONSE_THOUGHT_TOO_LONG),
    )?;

    // validate media ids
    for media_id in &media_ids {
        if !minio.has_object(media_id).await {
            return Err(BadRequest(RESPONSE_MEDIA_NOT_FOUND));
        }
    }

    let new_thought = thought::ActiveModel {
        user_id: ActiveValue::Set(user_id),
        is_anonymous: ActiveValue::Set(is_anonymous),
        title: ActiveValue::Set(title),
        content: ActiveValue::Set(content),
        media_ids: ActiveValue::Set(media_ids),
        ..Default::default()
    };

    let created_thought = Thought::insert(new_thought)
        .exec_with_returning(&**db)
        .await
        .unwrap();

    store_new_message_id(redis_conn.lock().await.deref_mut(), created_thought.id).await;

    Ok(())
}

#[cfg(test)]
mod tests {
    use crate::routes::post_thought::validate_str_length;

    #[test]
    fn test_validate_str_length() {
        #[derive(PartialEq, Debug)]
        enum CustomError {
            A,
            B,
        }
        use CustomError::*;

        assert_eq!(Ok(String::from("")), validate_str_length("", 0..=5, A, B));
        assert_eq!(Ok(String::from("")), validate_str_length("\n", 0..=5, A, B));
        assert_eq!(
            Ok(String::from("")),
            validate_str_length("   ", 0..=5, A, B)
        );

        assert_eq!(Err(A), validate_str_length("", 1..=5, A, B));
        assert_eq!(Ok(String::from("1")), validate_str_length("1", 1..=5, A, B));
        assert_eq!(
            Ok(String::from("12345")),
            validate_str_length("12345", 1..=5, A, B)
        );
        assert_eq!(Err(B), validate_str_length("123456", 1..=5, A, B));

        assert_eq!(Err(A), validate_str_length("   ", 1..=5, A, B));
        assert_eq!(
            Ok(String::from("1")),
            validate_str_length("   1   ", 1..=5, A, B)
        );
        assert_eq!(
            Ok(String::from("12345")),
            validate_str_length("   12345   ", 1..=5, A, B)
        );
        assert_eq!(Err(B), validate_str_length("   123456   ", 1..=5, A, B));

        assert_eq!(
            Ok(String::from(
                "12345678901234567890123456789012345678901234567890"
            )),
            validate_str_length(
                "12345678901234567890123456789012345678901234567890",
                0..=50,
                A,
                B
            )
        );
        assert_eq!(
            Ok(String::from(
                "12345678901234567890123456789012345678901234567890"
            )),
            validate_str_length(
                "   12345678901234567890123456789012345678901234567890   ",
                0..=50,
                A,
                B
            )
        );
        assert_eq!(
            Err(B),
            validate_str_length(
                "12345678901234567890123456789012345678901234567890a",
                0..=50,
                A,
                B
            )
        );
    }
}
