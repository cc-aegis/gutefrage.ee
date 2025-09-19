mod entities;
mod setup;
mod routes;

use crate::setup::{get_cors, set_up_db};
use rocket::{launch, routes};
use crate::routes::get_thoughts::get_thoughts;
use crate::routes::post_thought::post_thought;
use crate::routes::vote::vote;

#[launch]
async fn rocket() -> _ {
    let db = set_up_db().await.unwrap();

    rocket::build()
        .manage(db)
        .mount("/", routes![get_thoughts, post_thought, vote])
        .attach(get_cors())
}

#[cfg(test)]
mod tests {
    use crate::entities::thought;
    use sea_orm::{entity::prelude::*, DatabaseBackend, MockDatabase};

    #[async_std::test]
    async fn find_thought_by_id() -> Result<(), DbErr> {
        let db = MockDatabase::new(DatabaseBackend::Postgres)
            .append_query_results([
                vec![thought::Model {
                    id: 1,
                    nickname: None,
                    upvotes: 0,
                    downvotes: 0,
                    content: String::from("Lorem ipsum dolor sit amet"),
                    created_at: Default::default(),
                    title: String::from("creative title"),
                }]
            ]).into_connection();

        assert_eq!(
            thought::Entity::find_by_id(1).one(&db).await?,
            Some(thought::Model {
                id: 1,
                nickname: None,
                upvotes: 0,
                downvotes: 0,
                content: String::from("Lorem ipsum dolor sit amet"),
                created_at: Default::default(),
                title: String::from("creative title"),
            })
        );
        Ok(())
    }
}