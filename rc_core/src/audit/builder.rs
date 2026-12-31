pub struct Set<T> {
    value: T,
}

pub struct Unset<T> {
    _t: std::marker::PhantomData<T>,
}

impl <T> core::default::Default for Unset<T> {
    #[inline]
    fn default() -> Self {
        Self {
            _t: std::marker::PhantomData,
        }
    }
}

pub struct AuditBuilder<Executor, Target, Event, Info, Meta> {
    executor: Executor,
    target: Target,
    event: Event,
    info: Info,
    meta: Meta,
}

impl AuditBuilder<Unset<i32>, Unset<i32>, Unset<super::AuditEvent>, Unset<String>, Unset<Vec<u8>>> {
    #[inline]
    #[must_use]
    pub fn new() -> Self {
        Self {
            executor: Default::default(),
            target: Default::default(),
            event: Default::default(),
            info: Default::default(),
            meta: Default::default(),
        }
    }
}

impl <A, B, C, D> AuditBuilder<Unset<i32>, A, B, C, D> {
    #[inline]
    #[must_use]
    pub fn executor(self, executing_user_id: i32) -> AuditBuilder<Set<i32>, A, B, C, D> {
        AuditBuilder {
            executor: Set { value: executing_user_id },
            target: self.target,
            event: self.event,
            info: self.info,
            meta: self.meta,
        }
    }
}

impl <A, B, C, D> AuditBuilder<A, Unset<i32>, B, C, D> {
    #[inline]
    #[must_use]
    pub fn target(self, target_user_id: i32) -> AuditBuilder<A, Set<i32>, B, C, D> {
        AuditBuilder {
            executor: self.executor,
            target: Set { value: target_user_id },
            event: self.event,
            info: self.info,
            meta: self.meta,
        }
    }
}

impl <A, B, C, D> AuditBuilder<A, B, Unset<super::AuditEvent>, C, D> {
    #[inline]
    #[must_use]
    pub fn event(self, event: super::AuditEvent) -> AuditBuilder<A, B, Set<super::AuditEvent>, C, D> {
        AuditBuilder {
            executor: self.executor,
            target: self.target,
            event: Set { value: event },
            info: self.info,
            meta: self.meta,
        }
    }
}

impl <A, B, C, D> AuditBuilder<A, B, C, Unset<String>, D> {
    #[inline]
    #[must_use]
    pub fn info(self, info: impl std::convert::Into<String>) -> AuditBuilder<A, B, C, Set<String>, D> {
        AuditBuilder {
            executor: self.executor,
            target: self.target,
            event: self.event,
            info: Set { value: info.into() },
            meta: self.meta,
        }
    }
}

impl <A, B, C, D> AuditBuilder<A, B, C, D, Unset<Vec<u8>>> {
    #[inline]
    #[must_use]
    pub fn meta(self, meta: impl std::convert::Into<Vec<u8>>) -> AuditBuilder<A, B, C, D, Set<Vec<u8>>> {
        AuditBuilder {
            executor: self.executor,
            target: self.target,
            event: self.event,
            info: self.info,
            meta: Set { value: meta.into() },
        }
    }
}

impl AuditBuilder<Set<i32>, Set<i32>, Set<super::AuditEvent>, Set<String>, Set<Vec<u8>>> {
    #[must_use]
    pub fn build(self) -> oj_rc_database::schema::audit::ActiveModel {
        oj_rc_database::schema::audit::ActiveModel {
            id: oj_rc_database::sea_orm::ActiveValue::NotSet,
            executing_user_id: oj_rc_database::sea_orm::ActiveValue::Set(self.executor.value),
            target_user_id: oj_rc_database::sea_orm::ActiveValue::Set(self.target.value),
            creation_time: oj_rc_database::sea_orm::ActiveValue::Set(chrono::Utc::now().timestamp()),
            event: oj_rc_database::sea_orm::ActiveValue::Set(self.event.value.to_db()),
            info: oj_rc_database::sea_orm::ActiveValue::Set(self.info.value),
            meta: if self.meta.value.is_empty() { oj_rc_database::sea_orm::ActiveValue::default() } else { oj_rc_database::sea_orm::ActiveValue::Set(Some(self.meta.value)) },
        }
    }

    pub async fn save(self, db: &oj_rc_database::Database) {
        if let Err(e) = db.insert_audit(self.build()).await {
            log::error!("Failed to save audit event: {}", e);
        }
    }
}

impl AuditBuilder<Set<i32>, Set<i32>, Set<super::AuditEvent>, Set<String>, Unset<Vec<u8>>> {
    #[must_use]
    pub fn build(self) -> oj_rc_database::schema::audit::ActiveModel {
        oj_rc_database::schema::audit::ActiveModel {
            id: oj_rc_database::sea_orm::ActiveValue::NotSet,
            executing_user_id: oj_rc_database::sea_orm::ActiveValue::Set(self.executor.value),
            target_user_id: oj_rc_database::sea_orm::ActiveValue::Set(self.target.value),
            creation_time: oj_rc_database::sea_orm::ActiveValue::Set(chrono::Utc::now().timestamp()),
            event: oj_rc_database::sea_orm::ActiveValue::Set(self.event.value.to_db()),
            info: oj_rc_database::sea_orm::ActiveValue::Set(self.info.value),
            meta: oj_rc_database::sea_orm::ActiveValue::NotSet,
        }
    }

    pub async fn save(self, db: &oj_rc_database::Database) {
        if let Err(e) = db.insert_audit(self.build()).await {
            log::error!("Failed to save audit event: {}", e);
        }
    }
}
