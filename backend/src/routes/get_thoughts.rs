use crate::entities::prelude::Thought;
use crate::entities::thought;
use crate::minio::Minio;
use rocket::serde::json::Json;
use rocket::{State, get};
use sea_orm::{DatabaseConnection, EntityTrait, QueryOrder};
use sea_orm::prelude::DateTimeWithTimeZone;

// TODO: return custom struct including Option<(user_id, username)>
#[get("/thoughts")]
pub async fn get_thoughts(
    db: &State<DatabaseConnection>,
    minio: &State<Minio>,
) -> Json<Vec<thought::Model>> {
    let mut thoughts = Thought::find()
        .order_by_desc(thought::Column::CreatedAt)
        .all(&**db)
        .await
        .unwrap();
    // this will be fixed later (when media gets its own table)
    thoughts.iter_mut().for_each(|thought| {
        thought
            .media_ids
            .iter_mut()
            .for_each(|id| *id = minio.generate_object_url(id))
    });
    Json(thoughts)
}

#[cfg(test)]
mod tests {
    use crate::entities::thought;
    use crate::minio::Minio;
    use crate::routes::get_thoughts::get_thoughts;
    use crate::setup::set_up_mock_client;
    use rocket::http::Status;
    use rocket::serde::json::Json;
    use rocket::{routes, uri};
    use sea_orm::{DatabaseBackend, MockDatabase};

    #[async_std::test]
    async fn test_get_thoughts() {
        let all_thoughts = vec![
            thought::Model {
                id: 1,
                content: String::from("test"),
                ..Default::default()
            },
            thought::Model {
                id: 2,
                content: String::from("another test"),
                ..Default::default()
            },
        ];
        let db = MockDatabase::new(DatabaseBackend::Postgres)
            .append_query_results([all_thoughts.clone()]);
        let (client, _) = set_up_mock_client(db, Minio::mock(), routes![get_thoughts]);
        let response = client.get(uri!(super::get_thoughts)).dispatch();
        assert_eq!(response.status(), Status::Ok);
        assert_eq!(
            *response.into_json::<Vec<thought::Model>>().unwrap(),
            *Json(all_thoughts)
        );
    }
}
