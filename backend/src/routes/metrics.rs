use crate::entities::prelude::{Thought, User};
use rocket::{State, get};
use sea_orm::{DatabaseConnection, EntityTrait, PaginatorTrait};

#[allow(private_interfaces)]
#[get("/metrics")]
pub async fn metrics(db: &State<DatabaseConnection>) -> String {
    let thought_count = Thought::find().count(&**db).await.unwrap();
    let user_count = User::find().count(&**db).await.unwrap();

    format!("gutefrage_thought_count {thought_count}\ngutefrage_user_count {user_count}")
}
