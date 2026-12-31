use sea_orm::entity::prelude::*;

#[derive(Clone, Debug, PartialEq, Eq, DeriveEntityModel)]
#[sea_orm(table_name = "audit_events")]
pub struct Model {
    #[sea_orm(primary_key)]
    pub id: i32,
    pub executing_user_id: i32,
    pub target_user_id: i32,
    pub creation_time: i64, // seconds since unix epoch
    pub event: AuditEvent,
    pub info: String,
    pub meta: Option<Vec<u8>>,
}

// This is not related to anything on purpose
#[derive(Copy, Clone, Debug, EnumIter, DeriveRelation)]
pub enum Relation {}

impl ActiveModelBehavior for ActiveModel {}

#[derive(Clone, Debug, PartialEq, Eq, EnumIter, DeriveActiveEnum)]
#[sea_orm(rs_type = "String", db_type = "String(StringLen::None)", rename_all = "PascalCase")]
pub enum AuditEvent {
    UserCreate,
    UserDelete,
    UserLogin,
    UserConnect,
    UserNote,
    UserSilence,
    UserUnsilence,
    UserWarn,
    UserKick,
    UserBan,
    UserUnban,
    UserDoAs,
    UserPasswordChange,
    UserNameChange,
    Error,
}
