use crate::entities::prelude::Thought;
use crate::entities::thought;
use crate::minio::Minio;
use rocket::serde::json::Json;
use rocket::{State, get};
use sea_orm::{DatabaseConnection, EntityTrait, QueryOrder};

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
            .for_each(|id| *id = format!("{}/{}/{}", minio.endpoint, minio.bucket, id))
    });
    Json(thoughts)
}

#[cfg(test)]
mod tests {
    use crate::entities::thought;
    use crate::minio::Minio;
    use crate::routes::get_thoughts::get_thoughts;
    use rocket::http::Status;
    use rocket::local::blocking::Client;
    use rocket::serde::json::Json;
    use rocket::{routes, uri};
    use sea_orm::{DatabaseBackend, DatabaseConnection, MockDatabase};

    #[async_std::test]
    async fn test_get_thoughts() {
        let all_thoughts = vec![
            thought::Model {
                id: 1,
                content: String::from("test"),
                media_ids: Vec::new(),
                ..Default::default()
            },
            thought::Model {
                id: 2,
                content: String::from("another test"),
                media_ids: Vec::new(),
                ..Default::default()
            },
        ];
        let db: DatabaseConnection = MockDatabase::new(DatabaseBackend::Postgres)
            .append_query_results([all_thoughts.clone()])
            .into_connection();
        let minio = Minio::mock();
        let rocket = rocket::build()
            .manage(db)
            .manage(minio)
            .mount("/", routes![get_thoughts]);
        let client = Client::tracked(rocket).expect("valid rocket instance");
        let response = client.get(uri!(super::get_thoughts)).dispatch();
        assert_eq!(response.status(), Status::Ok);
        assert_eq!(
            *response.into_json::<Vec<thought::Model>>().unwrap(),
            *Json(all_thoughts)
        );
    }
}
