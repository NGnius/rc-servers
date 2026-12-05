use sea_orm_migration::prelude::*;

pub struct Migration;

impl MigrationName for Migration {
    fn name(&self) -> &str {
        "m20261205_000001_add_chat_permissions"
    }
}

#[async_trait::async_trait]
impl MigrationTrait for Migration {
    // Define how to apply this migration: Add silenced column
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager
            .alter_table(
                Table::alter()
                    .table(crate::schema::permissions::Entity)
                    .add_column(ColumnDef::new(crate::schema::permissions::Column::Silenced).boolean().not_null().default(false))
                    .to_owned()
            )
            .await
    }

    // Define how to rollback this migration: Drop the added column
    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager
            .alter_table(
                Table::alter()
                    .table(crate::schema::permissions::Entity)
                    .drop_column(crate::schema::permissions::Column::Silenced)
                    .to_owned()
            )
            .await
    }
}
