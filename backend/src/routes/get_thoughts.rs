use crate::auth::request::AuthOptional;
use crate::entities::prelude::{Thought, Vote};
use crate::entities::sea_orm_active_enums::VoteType;
use crate::entities::{thought, user, vote};
use crate::minio::Minio;
use migration::{Expr, Func, IntoCondition, SimpleExpr};
use rocket::response::status::BadRequest;
use rocket::serde::json::Json;
use rocket::{State, get};
use sea_orm::prelude::DateTimeWithTimeZone;
use sea_orm::{ColumnTrait, DatabaseConnection, EntityTrait, FromQueryResult, QueryOrder};
use sea_orm::{Iterable, QuerySelect};
use sea_orm::{QueryFilter, RelationTrait};
use serde::{Deserialize, Serialize};

#[derive(FromQueryResult)]
pub struct ThoughtWithVoteCounts {
    pub id: i32,
    pub content: String,
    pub created_at: DateTimeWithTimeZone,
    pub title: String,
    pub media_ids: Vec<String>,
    #[allow(unused)]
    pub user_id: i32,
    pub is_anonymous: bool,
    pub is_private: bool,
    pub upvotes: Option<i64>,
    pub downvotes: Option<i64>,
}

#[allow(private_interfaces)]
#[get("/get_thoughts")]
pub async fn get_thoughts<'a>(
    db: &State<DatabaseConnection>,
    minio: &State<Minio>,
    auth: AuthOptional,
) -> Result<Json<Vec<RequestResult>>, BadRequest<&'static str>> {
    let thoughts = Thought::find()
        .select_only()
        .columns(thought::Column::iter())
        .find_also_related(user::Entity)
        .expr_as(
            Func::count(Expr::case(
                Expr::col(vote::Column::VoteType)
                    .cast_as("text")
                    .eq("upvote"),
                1,
            )),
            "upvotes",
        )
        .expr_as(
            Func::count(Expr::case(
                Expr::col(vote::Column::VoteType)
                    .cast_as("text")
                    .eq("downvote"),
                1,
            )),
            "downvotes",
        )
        .join(
            sea_orm::JoinType::RightJoin,
            vote::Relation::Thought
                .def()
                .rev()
                .on_condition(move |left, right| {
                    Expr::col((right, vote::Column::Post))
                        .eq(Expr::col((left, thought::Column::Id)))
                        .into_condition()
                }),
        )
        // only show public posts or those owned by the currently logged in user
        .filter(SimpleExpr::or(
            thought::Column::IsPrivate.eq(false),
            thought::Column::UserId.eq(auth.user_id.or(Some(-1))),
        ))
        .group_by(thought::Column::Id)
        .group_by(user::Column::Id)
        .order_by_desc(thought::Column::CreatedAt)
        .into_model::<ThoughtWithVoteCounts, user::Model>()
        .all(&**db)
        .await
        .unwrap();

    let mut result = Vec::new();
    for (thought, user) in thoughts {
        let vote_state = if let Some(user_id) = auth.user_id {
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
            upvotes: thought.upvotes.unwrap_or(0),
            downvotes: thought.downvotes.unwrap_or(0),
            vote_state,
            created_at: thought.created_at,
            is_private: thought.is_private,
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
    upvotes: i64,
    downvotes: i64,
    vote_state: Option<VoteType>,
    created_at: DateTimeWithTimeZone,
    is_private: bool,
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

    #[ignore]
    #[async_std::test]
    async fn test_get_thoughts() {
        let all_thoughts = vec![
            (
                thought::Model {
                    id: 1,
                    is_anonymous: false,
                    content: String::from("test"),
                    created_at: Default::default(),
                    title: String::from("title"),
                    media_ids: Vec::new(),
                    user_id: 2,
                    is_private: false,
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
                    created_at: Default::default(),
                    title: String::from("another title"),
                    media_ids: Vec::new(),
                    user_id: 1,
                    is_private: false,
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
                    upvotes: 0,
                    downvotes: 0,
                    created_at: Default::default(),
                    is_private: false,
                    media_ids: Vec::new(),
                    vote_state: None
                },
                RequestResult {
                    id: 2,
                    user: None,
                    title: String::from("another title"),
                    content: String::from("another test"),
                    upvotes: 0,
                    downvotes: 0,
                    created_at: Default::default(),
                    is_private: false,
                    media_ids: Vec::new(),
                    vote_state: None
                }
            ])
        );
    }
}
