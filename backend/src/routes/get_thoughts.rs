use rocket::{get, State};
use rocket::serde::json::Json;
use sea_orm::{DatabaseConnection, EntityTrait, QueryOrder};
use crate::entities::prelude::Thought;
use crate::entities::thought;

const RESPONSE_DATABASE_ERROR: &str = "database-error";

#[get("/thoughts")]
pub async fn get_thoughts(db: &State<DatabaseConnection>) -> Result<Json<Vec<thought::Model>>, &'static str> {
    let thoughts = Thought::find()
        .order_by_desc(thought::Column::CreatedAt)
        .all(&**db)
        .await
        .map_err(|_| RESPONSE_DATABASE_ERROR)?;
    Ok(Json(thoughts))
}

#[cfg(test)]
mod tests {
    use rocket::local::blocking::Client;
    use rocket::{routes, uri};
    use rocket::http::Status;
    use rocket::serde::json::Json;
    use sea_orm::{DatabaseBackend, DatabaseConnection, MockDatabase};
    use crate::entities::thought;
    use crate::routes::get_thoughts::get_thoughts;

    #[test]
    fn test_get_thoughts() {
        let all_thoughts = vec![
            thought::Model { id: 1, content: String::from("test"), ..Default::default() },
            thought::Model { id: 2, content: String::from("another test"), ..Default::default() },
        ];
        let db: DatabaseConnection = MockDatabase::new(DatabaseBackend::Postgres)
            .append_query_results([all_thoughts.clone()])
            .into_connection();
        let rocket = rocket::build()
            .manage(db)
            .mount("/", routes![get_thoughts]);
        let client = Client::tracked(rocket)
            .expect("valid rocket instance");
        let response = client
            .get(uri!(super::get_thoughts))
            .dispatch();
        assert_eq!(response.status(), Status::Ok);
        assert_eq!(*response.into_json::<Vec<thought::Model>>().unwrap(), *Json(all_thoughts));
    }
}