use crate::auth::request::AuthOptional;
use crate::entities::prelude::{Thought, Vote};
use crate::entities::{thought, user, vote};
use crate::minio::Minio;
use crate::routes::get_thoughts::{RequestResult, ThoughtWithVoteCounts, UserData};
use migration::{Expr, Func, SimpleExpr};
use rocket::response::status::NotFound;
use rocket::serde::json::Json;
use rocket::{State, get};
use sea_orm::{ColumnTrait, DatabaseConnection, EntityTrait, QueryOrder};
use sea_orm::{Iterable, QuerySelect};
use sea_orm::{QueryFilter, RelationTrait};

#[cfg(not(tarpaulin_include))]
#[allow(private_interfaces)]
#[get("/thought/<id>")]
pub async fn get_thought_by_id<'a>(
    db: &State<DatabaseConnection>,
    minio: &State<Minio>,
    auth: AuthOptional,
    id: i32,
) -> Result<Json<RequestResult>, NotFound<()>> {
    let (thought, user) = Thought::find_by_id(id)
        .select_only()
        .columns(thought::Column::iter())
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
        .find_also_related(user::Entity)
        .join(sea_orm::JoinType::LeftJoin, thought::Relation::Vote.def())
        // only show public posts or those owned by the currently logged in user
        .filter(SimpleExpr::or(
            thought::Column::IsPrivate.eq(false),
            thought::Column::UserId.eq(auth.user_id.or(Some(-1))),
        ))
        .group_by(thought::Column::Id)
        .group_by(user::Column::Id)
        .order_by_desc(thought::Column::CreatedAt)
        .into_model::<ThoughtWithVoteCounts, user::Model>()
        .one(&**db)
        .await
        .unwrap()
        .ok_or(NotFound(()))?;

    let entry = qualify_thought(thought, user, auth.user_id, db, minio).await;

    Ok(Json(entry))
}

// todo: unit test
pub async fn qualify_thought(
    thought: ThoughtWithVoteCounts,
    user: Option<user::Model>,
    user_id: Option<i32>,
    db: &State<DatabaseConnection>,
    minio: &State<Minio>,
) -> RequestResult {
    let vote_state = if let Some(user_id) = user_id {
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
    let userdata = match user {
        Some(user) if !thought.is_anonymous => Some(UserData {
            id: user.id,
            name: user.nickname,
        }),
        _ => None,
    };

    let owned: bool = matches!(user_id, Some(user_id) if user_id == thought.user_id);

    RequestResult {
        id: thought.id,
        user: userdata,
        title: thought.title,
        content: thought.content,
        upvotes: thought.upvotes.unwrap_or(0),
        downvotes: thought.downvotes.unwrap_or(0),
        vote_state,
        created_at: thought.created_at,
        is_private: thought.is_private,
        owned,
        media_ids: thought
            .media_ids
            .into_iter()
            .map(|id| minio.generate_object_url(&id))
            .collect(),
    }
}
