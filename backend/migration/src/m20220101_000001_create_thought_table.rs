use sea_orm_migration::{prelude::*, schema::*};

#[derive(DeriveMigrationName)]
pub struct Migration;

#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager
            .create_table(
                Table::create()
                    .table(Thought::Table)
                    .if_not_exists()
                    .col(pk_auto(Thought::Id))
                    .col(ColumnDef::new(Thought::Nickname).string().take())
                    .col(string(Thought::Content))
                    .col(integer(Thought::Upvotes))
                    .col(integer(Thought::Downvotes))
                    .to_owned(),
            )
            .await
    }

    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager
            .drop_table(Table::drop().table(Thought::Table).to_owned())
            .await
    }
}

#[derive(Iden)]
enum Thought {
    Table,
    Id,
    Nickname,
    Content,
    Upvotes,
    Downvotes,
}
