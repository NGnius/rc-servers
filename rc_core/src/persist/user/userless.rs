use reqwest_websocket::Upgrade;

impl super::AccountProvider {
    async fn listen_on_websocket<D: serde::de::DeserializeOwned>(&self, server_name: &str) -> Result<super::IntercomListener<D>, reqwest_websocket::Error> {
        //use reqwest_websocket::RequestBuilderExt;
        let token =  super::generate_intercom_token(format!("state/{}", server_name).as_bytes(), &self.secret);
        let auth_header_val = format!("Internal {}", token);
        let url = format!("{}/intercom/userless/{}", self.intercom, server_name);
        log::debug!("Listening on websocket {}", url);
        let websocket = self.intercom_http_client.get(url)
            .header("Authorization", auth_header_val)
            .upgrade()
            .send()
            .await?
            .into_websocket()
            .await?;
        Ok(super::IntercomListener::new(websocket))
    }

    async fn sanction_expiry_task(db: std::sync::Arc<oj_rc_database::Database>) {
        use crate::types::RawType;
        const PERIOD: std::time::Duration = std::time::Duration::from_hours(1);
        while db.is_connected().await {
            match db.sanction_by_descriptor_and_unappealed_expirable(
                [
                    oj_rc_database::schema::sanction::Descriptor::Mute,
                    oj_rc_database::schema::sanction::Descriptor::Ban,
                ]
            ).await {
                Err(e) => log::warn!("Failed to retrieve sanctions for sanction expiry task: {}", e),
                Ok(sanctions) => {
                    let now = chrono::Utc::now().timestamp();
                    let mut action_count = 0;
                    for sanction in sanctions {
                        if let Some(duration) = sanction.duration {
                            // duration is in days, creation_time is in seconds
                            let expiry = sanction.creation_time + (duration * 60 * 60 * 24);
                            if expiry <= now {
                                let result = match &sanction.descriptor {
                                    oj_rc_database::schema::sanction::Descriptor::Mute => {
                                        db.update_perms_by_user_id(oj_rc_database::schema::permissions::ActiveModel {
                                            silenced: oj_rc_database::sea_orm::ActiveValue::Set(false),
                                            ..Default::default()
                                        }, sanction.user_id).await
                                    },
                                    oj_rc_database::schema::sanction::Descriptor::Ban => {
                                        db.update_perms_by_user_id(oj_rc_database::schema::permissions::ActiveModel {
                                            banned: oj_rc_database::sea_orm::ActiveValue::Set(false),
                                            ..Default::default()
                                        }, sanction.user_id).await
                                    },
                                    idk => {
                                        log::warn!("Retrieved unexpected sanction variant {:?}", idk);
                                        Ok(None)
                                    },
                                };
                                if let Err(e) = result {
                                    log::warn!("Failed to update {:?} permissions for {} for sanction expiry task: {}", sanction.descriptor, crate::types::UserId::from_raw(sanction.user_id), e);
                                }
                                let new_sanction = oj_rc_database::schema::sanction::ActiveModel {
                                    id: oj_rc_database::sea_orm::ActiveValue::Set(sanction.id),
                                    appeal_time: oj_rc_database::sea_orm::ActiveValue::Set(Some(now)),
                                    ..Default::default()
                                };
                                if let Err(e) = db.update_sanction_by_id(new_sanction).await {
                                    log::warn!("Failed to update sanction appeal for {} for sanction expiry task: {}", crate::types::UserId::from_raw(sanction.user_id), e);
                                }
                                action_count += 1;
                            }
                        }
                    }
                    log::debug!("Handled {} expired sanctions", action_count);
                }
            }
            tokio::time::sleep(PERIOD).await;
        }
        log::info!("Sanction expiry task has exited");
    }
}

#[async_trait::async_trait]
impl super::Userless for super::AccountProvider {
    async fn lobby_state_listener(&self) -> Result<super::IntercomListener<super::intercom::IntercomLobbyStateMessage>, reqwest_websocket::Error> {
        self.listen_on_websocket(".oj_lobby").await
    }

    fn start_sanction_expiry_task(&self) {
        tokio::task::spawn(Self::sanction_expiry_task(self.db.clone()));
    }
}
