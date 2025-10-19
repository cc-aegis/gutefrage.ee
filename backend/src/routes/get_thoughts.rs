use crate::entities::prelude::{Thought, Vote};
use crate::entities::sea_orm_active_enums::VoteType;
use crate::entities::{thought, user, vote};
use crate::minio::Minio;
use rocket::serde::json::Json;
use rocket::{State, post};
use rocket::response::status::BadRequest;
use sea_orm::PaginatorTrait;
use sea_orm::QueryFilter;
use sea_orm::prelude::DateTimeWithTimeZone;
use sea_orm::{ColumnTrait, DatabaseConnection, EntityTrait, QueryOrder};
use serde::{Deserialize, Serialize};
use crate::crypto::validate_jwt;

#[derive(Deserialize)]
struct RequestBody {
    jwt: Option<String>,
}

#[allow(private_interfaces)]
#[post("/get_thoughts", data = "<input>")]
pub async fn get_thoughts<'a>(
    db: &State<DatabaseConnection>,
    minio: &State<Minio>,
    input: Json<RequestBody>,
) -> Result<Json<Vec<RequestResult>>, BadRequest<&'static str>> {
    let RequestBody { jwt } = input.into_inner();
    let jwt_user_id = jwt.map(|jwt| validate_jwt(&jwt))
        .transpose()?;
    let thoughts = Thought::find()
        .find_also_related(user::Entity)
        .order_by_desc(thought::Column::CreatedAt)
        .all(&**db)
        .await
        .unwrap();
    let mut result = Vec::new();
    for (thought, user) in thoughts {
        let total_upvotes = Vote::find()
            .filter(vote::Column::Post.eq(thought.id))
            .filter(vote::Column::VoteType.eq(VoteType::Upvote))
            .count(&**db)
            .await
            .unwrap() as i32;
        let total_downvotes = Vote::find()
            .filter(vote::Column::Post.eq(thought.id))
            .filter(vote::Column::VoteType.eq(VoteType::Downvote))
            .count(&**db)
            .await
            .unwrap() as i32;
        let vote_state = if let Some(user_id) = jwt_user_id {
            Vote::find()
                .filter(vote::Column::Post.eq(thought.id))
                .filter(vote::Column::User.eq(user_id))
                .one(&**db)
                .await
                .ok()
                .flatten()
                .map(|vote| vote.vote_type)
        } else {
            None
        };
        let userdata = if let Some(user) = user
            && !thought.is_anonymous
        {
            Some(UserData {
                id: user.id,
                name: user.nickname,
            })
        } else {
            None
        };
        let entry = RequestResult {
            id: thought.id,
            user: userdata,
            title: thought.title,
            content: thought.content,
            upvotes: total_upvotes,
            downvotes: total_downvotes,
            vote_state,
            created_at: thought.created_at,
            media_ids: thought
                .media_ids
                .into_iter()
                .map(|id| minio.generate_object_url(&id))
                .collect(),
        };
        result.push(entry);
    }
    Ok(Json(result))
}

#[derive(Serialize, Deserialize, Debug, PartialEq)]
struct RequestResult {
    id: i32,
    user: Option<UserData>,
    title: String,
    content: String,
    upvotes: i32,
    downvotes: i32,
    vote_state: Option<VoteType>,
    created_at: DateTimeWithTimeZone,
    media_ids: Vec<String>,
}

#[derive(Serialize, Deserialize, Debug, PartialEq)]
struct UserData {
    id: i32,
    name: String,
}

#[cfg(test)]
mod tests {
    use crate::entities::{thought, user};
    use crate::minio::Minio;
    use crate::routes::get_thoughts::{RequestResult, UserData, get_thoughts};
    use crate::setup::set_up_mock_client;
    use rocket::http::Status;
    use rocket::serde::json::Json;
    use rocket::{routes, uri};
    use sea_orm::{DatabaseBackend, MockDatabase};

    #[async_std::test]
    async fn test_get_thoughts() {
        let all_thoughts = vec![
            (
                thought::Model {
                    id: 1,
                    is_anonymous: false,
                    content: String::from("test"),
                    upvotes: 10,
                    downvotes: 4,
                    created_at: Default::default(),
                    title: String::from("title"),
                    media_ids: Vec::new(),
                    user_id: 2,
                },
                user::Model {
                    id: 2,
                    nickname: String::from("username"),
                    password_hash: String::from("12345678"),
                    salt: String::from("salt"),
                },
            ),
            (
                thought::Model {
                    id: 2,
                    is_anonymous: true,
                    content: String::from("another test"),
                    upvotes: 2,
                    downvotes: 8,
                    created_at: Default::default(),
                    title: String::from("another title"),
                    media_ids: Vec::new(),
                    user_id: 1,
                },
                user::Model {
                    id: 1,
                    nickname: String::from("another username"),
                    password_hash: String::from("12345678"),
                    salt: String::from("salt"),
                },
            ),
        ];
        let db = MockDatabase::new(DatabaseBackend::Postgres)
            .append_query_results([all_thoughts.clone()]);
        let (client, _) = set_up_mock_client(db, Minio::mock(), routes![get_thoughts]);
        let response = client.get(uri!(super::get_thoughts)).dispatch();
        assert_eq!(response.status(), Status::Ok);
        assert_eq!(
            *response.into_json::<Vec<RequestResult>>().unwrap(),
            *Json(vec![
                RequestResult {
                    id: 1,
                    user: Some(UserData {
                        id: 2,
                        name: String::from("username"),
                    }),
                    title: String::from("title"),
                    content: String::from("test"),
                    upvotes: 10,
                    downvotes: 4,
                    created_at: Default::default(),
                    media_ids: Vec::new(),
                },
                RequestResult {
                    id: 2,
                    user: None,
                    title: String::from("another title"),
                    content: String::from("another test"),
                    upvotes: 2,
                    downvotes: 8,
                    created_at: Default::default(),
                    media_ids: Vec::new(),
                }
            ])
        );
    }
}
