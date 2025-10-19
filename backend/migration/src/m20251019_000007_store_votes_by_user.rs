use sea_orm_migration::{prelude::*, schema::*};
use crate::extension::postgres::Type;
use crate::sea_orm::{EnumIter, Iterable};

#[derive(DeriveMigrationName)]
pub struct Migration;

#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager
            .create_type(
                Type::create()
                    .as_enum(VoteTypeEnum)
                    .values(VoteTypeVariants::iter())
                    .to_owned()
            )
            .await?;
        manager
            .create_table(
                Table::create()
                    .table(Vote::Table)
                    .if_not_exists()
                    .col(integer(Vote::Post))
                    .col(integer(Vote::User))
                    .primary_key(
                        Index::create()
                            .col(Vote::Post)
                            .col(Vote::User)
                            .primary()
                    )
                    .col(enumeration(Vote::VoteType, VoteTypeEnum, VoteTypeVariants::iter()))
                    .to_owned(),
            )
            .await?;
        manager
            .alter_table(
                Table::alter()
                    .table(Thought::Table)
                    .drop_column(Thought::Upvotes)
                    .drop_column(Thought::Downvotes)
                    .to_owned(),
            )
            .await
    }

    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager
            .alter_table(
                Table::alter()
                    .table(Thought::Table)
                    .add_column(integer(Thought::Upvotes).default(0))
                    .add_column(integer(Thought::Downvotes).default(0))
                    .to_owned(),
            )
            .await?;
        manager
            .drop_table(Table::drop().table(Vote::Table).to_owned())
            .await?;
        manager
            .drop_type(
                Type::drop()
                    .name(VoteTypeEnum)
                    .to_owned()
            )
            .await
    }
}

#[derive(Iden)]
enum Vote {
    Table,
    Post,
    User,
    VoteType,
}

#[derive(Iden)]
enum Thought {
    Table,
    Upvotes,
    Downvotes,
}

#[derive(Iden)]
struct VoteTypeEnum;

#[derive(Iden, EnumIter)]
enum VoteTypeVariants {
    Upvote,
    Downvote,
}