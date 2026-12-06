use super::account_json::UserData;
use crate::types::RawType;

fn u64_negative_on_err<E>(result: Result<u64, E>) -> i64 {
    result.map(|x| x as i64).unwrap_or(-1)
}

#[async_trait::async_trait]
impl super::CommonUser for UserData {
    async fn currency(&self, ty: super::CurrencyType, op: super::CurrencyOp) -> Result<crate::types::Currency<u64>, polariton_server::operations::SimpleOpError> {
        self.currency_op(ty, op).await.map_err(|e| polariton_server::operations::SimpleOpError::with_message(
            crate::data::error_codes::WebServicesError::DatabaseError as i16,
            format!("Currency operation failed for user {}: {}", self.account.id, e),
        ))
    }

    async fn fedi_set(&self, fedi: super::Federation) -> bool {
        let data_str = serde_json::to_string_pretty(&fedi).expect("Failed to serialize user_aux Federation data (fedi_set)");
        let model = oj_rc_database::schema::user_aux::ActiveModel {
            id: oj_rc_database::sea_orm::ActiveValue::NotSet,
            user_id: oj_rc_database::sea_orm::ActiveValue::NotSet,
            creation_time: oj_rc_database::sea_orm::ActiveValue::NotSet,
            descriptor: oj_rc_database::sea_orm::ActiveValue::NotSet,
            data: oj_rc_database::sea_orm::ActiveValue::Set(data_str),
        };
        match self.db.update_user_aux_by_user_id_and_descriptor(model.clone(), self.account.id, oj_rc_database::schema::user_aux::Descriptor::Federation).await {
            Ok(Some(_fed)) => true,
            Ok(None) => {
                // DB upgrade path; insert it into database instead
                let mut model = model;
                model.user_id = oj_rc_database::sea_orm::ActiveValue::Set(self.account.id);
                model.creation_time = oj_rc_database::sea_orm::ActiveValue::Set(chrono::Utc::now().timestamp());
                model.descriptor = oj_rc_database::sea_orm::ActiveValue::Set(oj_rc_database::schema::user_aux::Descriptor::Federation);
                match self.db.insert_user_aux(vec![model]).await {
                    Ok(_) => true,
                    Err(e) => {
                        log::error!("Failed to insert user_aux Federation for user {}: {} (fedi_get)", self.account.id, e);
                        false
                    }
                }
            },
            Err(e) => {
                log::error!("Failed to update user_aux Federation for user {}: {} (fedi_get)", self.account.id, e);
                false
            }
        }
    }
}

#[async_trait::async_trait]
impl super::CommonReadUser for UserData {
    fn user_id(&self) -> crate::types::UserId {
        crate::types::UserId::from_raw(self.account.id)
    }

    fn public_id(&self) -> crate::types::PublicId {
        crate::types::PublicId::from_raw(self.account.public_id.clone())
    }

    fn display_name(&self) -> crate::types::DisplayName {
        crate::types::DisplayName::from_raw(self.account.display_name.clone())
    }

    fn creation(&self) -> chrono::DateTime<chrono::Utc> {
        chrono::DateTime::from_timestamp(self.account.creation_time, 0).unwrap_or_default()
    }

    fn is_mod(&self) -> bool {
        self.perms.moderator
    }

    fn is_admin(&self) -> bool {
        self.perms.administrator
    }

    fn is_dev(&self) -> bool {
        self.perms.developer
    }

    fn is_royal(&self) -> bool {
        self.perms.royalty
    }

    fn is_banned(&self) -> bool {
        self.perms.banned
    }

    fn is_silenced(&self) -> bool {
        self.perms.silenced
    }

    async fn live_permissions(&self) -> super::UserPermissions {
        let live_perms = self.db.perms_by_user_id(self.account.id).await;
        let perms = match live_perms {
            Ok(Some(p)) => p,
            Ok(None) => {
                log::warn!("No existing current permissions for {}", self.user_id());
                self.perms.clone()
            },
            Err(e) => {
                log::warn!("Failed to retrieve current permissions for {}: {}", self.user_id(), e);
                self.perms.clone()
            }
        };
        super::UserPermissions {
            is_mod: perms.moderator,
            is_admin: perms.administrator,
            is_dev: perms.developer,
            is_royal: perms.royalty,
            is_banned: perms.banned,
            is_silenced: perms.silenced,
        }
    }

    async fn permissions(&self) -> super::UserPermissions {
        super::UserPermissions {
            is_mod: self.perms.moderator,
            is_admin: self.perms.administrator,
            is_dev: self.perms.developer,
            is_royal: self.perms.royalty,
            is_banned: self.perms.banned,
            is_silenced: self.perms.silenced,
        }
    }

    async fn resolve_config_vehicle(&self, vehicle: &crate::persist::config::VehicleInfo, factory: &dyn oj_rc_factory::VehicleFactoryAdapter, weapon_order: &crate::cubes::WeaponListParser, cpu_counter: &crate::cubes::CpuListParser) -> Result<super::ResolvedVehicle, polariton_server::operations::SimpleOpError> {
        self.resolve_vehicle(vehicle, factory, weapon_order, cpu_counter).await
    }

    async fn db_metrics(&self) -> oj_rc_database::DatabaseMetrics {
        self.db.metrics().await
    }

    async fn db_counters(&self) -> Vec<(&'static str, i64)> {
        let mut count_map = Vec::with_capacity(4);
        count_map.push(("users", u64_negative_on_err(self.db.user_count().await)));
        count_map.push(("garages", u64_negative_on_err(self.db.garage_count().await)));
        count_map.push(("games", u64_negative_on_err(self.db.game_count().await)));
        count_map
    }

    async fn fedi_get(&self) -> super::Federation {
        match self.db.user_aux_by_user_id_and_descriptor(self.account.id, oj_rc_database::schema::user_aux::Descriptor::Federation).await {
            Ok(Some(fed)) => {
                match serde_json::from_str(&fed.data) {
                    Ok(f) => f,
                    Err(e) => {
                        log::error!("Failed to deserialize user_aux Federation for user {}: {} (fedi_get)", self.account.id, e);
                        super::Federation::default()
                    }
                }
            },
            Ok(None) => {
                // DB upgrade path; return default and also insert it into database
                let default_fedi = super::Federation::default();
                let data_str = serde_json::to_string_pretty(&default_fedi).expect("Failed to serialize user_aux Federation data (fedi_get)");
                let model = oj_rc_database::schema::user_aux::ActiveModel {
                    id: oj_rc_database::sea_orm::ActiveValue::NotSet,
                    user_id: oj_rc_database::sea_orm::ActiveValue::Set(self.account.id),
                    creation_time: oj_rc_database::sea_orm::ActiveValue::Set(chrono::Utc::now().timestamp()),
                    descriptor: oj_rc_database::sea_orm::ActiveValue::Set(oj_rc_database::schema::user_aux::Descriptor::Federation),
                    data: oj_rc_database::sea_orm::ActiveValue::Set(data_str),
                };
                if let Err(e) = self.db.insert_user_aux(vec![model]).await {
                    log::error!("Failed to insert user_aux Federation for user {}: {} (fedi_get)", self.account.id, e);
                }
                default_fedi
            },
            Err(e) => {
                log::error!("Failed to retrieve user_aux Federation for user {}: {} (fedi_get)", self.account.id, e);
                super::Federation::default()
            }
        }
    }
}
