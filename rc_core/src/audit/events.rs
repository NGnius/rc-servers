#[derive(Debug, Clone, Copy)]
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
    Error, // currently unused
}

impl AuditEvent {
    pub(super) const fn to_db(self) -> oj_rc_database::schema::audit::AuditEvent {
        match self {
            Self::UserCreate => oj_rc_database::schema::audit::AuditEvent::UserCreate,
            Self::UserDelete => oj_rc_database::schema::audit::AuditEvent::UserDelete,
            Self::UserLogin => oj_rc_database::schema::audit::AuditEvent::UserLogin,
            Self::UserConnect => oj_rc_database::schema::audit::AuditEvent::UserConnect,
            Self::UserNote => oj_rc_database::schema::audit::AuditEvent::UserNote,
            Self::UserSilence => oj_rc_database::schema::audit::AuditEvent::UserSilence,
            Self::UserUnsilence => oj_rc_database::schema::audit::AuditEvent::UserUnsilence,
            Self::UserWarn => oj_rc_database::schema::audit::AuditEvent::UserWarn,
            Self::UserKick => oj_rc_database::schema::audit::AuditEvent::UserKick,
            Self::UserBan => oj_rc_database::schema::audit::AuditEvent::UserBan,
            Self::UserUnban => oj_rc_database::schema::audit::AuditEvent::UserUnban,
            Self::UserDoAs => oj_rc_database::schema::audit::AuditEvent::UserDoAs,
            Self::UserPasswordChange => oj_rc_database::schema::audit::AuditEvent::UserPasswordChange,
            Self::UserNameChange => oj_rc_database::schema::audit::AuditEvent::UserNameChange,
            Self::Error => oj_rc_database::schema::audit::AuditEvent::Error,
        }
    }

    #[allow(dead_code)]
    pub(super) fn from_db(event: &oj_rc_database::schema::audit::AuditEvent) -> Self {
        match event {
            oj_rc_database::schema::audit::AuditEvent::UserCreate => Self::UserCreate,
            oj_rc_database::schema::audit::AuditEvent::UserDelete => Self::UserDelete,
            oj_rc_database::schema::audit::AuditEvent::UserLogin => Self::UserLogin,
            oj_rc_database::schema::audit::AuditEvent::UserConnect => Self::UserConnect,
            oj_rc_database::schema::audit::AuditEvent::UserNote => Self::UserNote,
            oj_rc_database::schema::audit::AuditEvent::UserSilence => Self::UserSilence,
            oj_rc_database::schema::audit::AuditEvent::UserUnsilence => Self::UserUnsilence,
            oj_rc_database::schema::audit::AuditEvent::UserKick => Self::UserKick,
            oj_rc_database::schema::audit::AuditEvent::UserWarn => Self::UserWarn,
            oj_rc_database::schema::audit::AuditEvent::UserBan => Self::UserBan,
            oj_rc_database::schema::audit::AuditEvent::UserUnban => Self::UserUnban,
            oj_rc_database::schema::audit::AuditEvent::UserDoAs => Self::UserDoAs,
            oj_rc_database::schema::audit::AuditEvent::UserPasswordChange => Self::UserPasswordChange,
            oj_rc_database::schema::audit::AuditEvent::UserNameChange => Self::UserNameChange,
            oj_rc_database::schema::audit::AuditEvent::Error => Self::Error,
        }
    }
}
