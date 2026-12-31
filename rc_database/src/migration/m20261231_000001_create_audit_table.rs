use sea_orm_migration::prelude::*;

pub struct Migration;

impl MigrationName for Migration {
    fn name(&self) -> &str {
        "m20261231_000001_create_audit_table"
    }
}

#[async_trait::async_trait]
impl MigrationTrait for Migration {
    // Define how to apply this migration: Create the audit events table.
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager
            .create_table(
                Table::create()
                    .table(crate::schema::audit::Entity)
                    .col(
                        ColumnDef::new(crate::schema::audit::Column::Id)
                            .integer()
                            .not_null()
                            .auto_increment()
                            .primary_key(),
                    )
                    .col(ColumnDef::new(crate::schema::audit::Column::ExecutingUserId).integer().null())
                    .col(ColumnDef::new(crate::schema::audit::Column::TargetUserId).integer().not_null())
                    .col(ColumnDef::new(crate::schema::audit::Column::CreationTime).big_integer().not_null())
                    .col(ColumnDef::new(crate::schema::audit::Column::Event).string().not_null())
                    .col(ColumnDef::new(crate::schema::audit::Column::Info).string().not_null())
                    .col(ColumnDef::new(crate::schema::audit::Column::Meta).blob().null().default(None::<Vec<u8>>))
                    .comment("Audited server operations")
                    .to_owned(),
            )
            .await
    }

    // Define how to rollback this migration: Drop the audit events table.
    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager
            .drop_table(Table::drop().table(crate::schema::audit::Entity).to_owned())
            .await
    }
}
