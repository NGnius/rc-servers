use actix_web::{get, web::Data, Responder, HttpRequest};
use actix_identity::Identity;
use oj_rc_core::types::RawType;
use serde::{Serialize, Deserialize};

use crate::web::{LoginReturn, try_auth_user, render_ok, render_err};

const FORM_NAME: &str = "sanction_list";

#[derive(Serialize, Deserialize)]
struct RenderData {
    display_name: String,
    public_id: String,
    sanctions: Vec<SanctionData>,
}

#[derive(Serialize, Deserialize)]
pub enum SanctionType {
    Warn,
    Mute,
    Ban,
    Note,
    Kick,
}

impl SanctionType {
    pub(super) const fn from_core(core: &oj_rc_core::persist::user::SanctionDescriptor) -> Self {
        match core {
            oj_rc_core::persist::user::SanctionDescriptor::Warn => Self::Warn,
            oj_rc_core::persist::user::SanctionDescriptor::Mute => Self::Mute,
            oj_rc_core::persist::user::SanctionDescriptor::Ban => Self::Ban,
            oj_rc_core::persist::user::SanctionDescriptor::Note => Self::Note,
            oj_rc_core::persist::user::SanctionDescriptor::Kick => Self::Kick,
        }
    }
}

#[derive(Serialize, Deserialize)]
struct SanctionData {
    issued_by: String,
    variant: SanctionType,
    reason: String,
    duration: Option<i64>,
    creation_time_unix: i64,
    creation_time_iso: String,
    ack_time_unix: Option<i64>,
    ack_time_iso: Option<String>,
    appeal_time_unix: Option<i64>,
    appeal_time_iso: Option<String>,
}

#[get("/user/sanctions")]
pub async fn get(handlebars_ref: Data<handlebars::Handlebars<'_>>, auth: Data<Box<oj_rc_core::UserImpl>>, user_opt: Option<Identity>, req: HttpRequest) -> Result<impl Responder, actix_web::error::Error> {
    match try_auth_user(&user_opt, auth.as_ref(), &req).await? {
        LoginReturn::AuthFail(resp) => Ok(resp),
        LoginReturn::Success(user) => {
            let html = match user.sanctions().await {
                Ok(sanction_infos) => {
                    render_ok(
                        RenderData {
                            display_name: user.display_name().as_raw(),
                            public_id: user.public_id().as_raw(),
                            sanctions: sanction_infos.into_iter()
                                .map(|s| SanctionData {
                                    issued_by: s.issued_by,
                                    variant: SanctionType::from_core(&s.descriptor),
                                    reason: s.reason,
                                    duration: s.duration,
                                    creation_time_unix: s.creation_time,
                                    creation_time_iso: chrono::DateTime::<chrono::Utc>::from_timestamp_secs(s.creation_time).unwrap_or_default().to_rfc3339(),
                                    ack_time_unix: s.acknowledged_time,
                                    ack_time_iso: s.acknowledged_time.map(|t| chrono::DateTime::<chrono::Utc>::from_timestamp_secs(t).unwrap_or_default().to_rfc3339()),
                                    appeal_time_unix: s.appealed_time,
                                    appeal_time_iso: s.appealed_time.map(|t| chrono::DateTime::<chrono::Utc>::from_timestamp_secs(t).unwrap_or_default().to_rfc3339()),
                                })
                                .collect(),
                        },
                        handlebars_ref.as_ref(),
                        FORM_NAME,
                    )
                },
                Err(e) => {
                    log::error!("Failed to retrieve sanctions for {}: {}", user.public_id(), e);
                    render_err(
                        RenderData {
                            display_name: user.display_name().as_raw(),
                            public_id: user.public_id().as_raw(),
                            sanctions: Vec::new(),
                        },
                        e.to_string(),
                        handlebars_ref.as_ref(),
                        FORM_NAME,
                    )
                }
            };
            Ok(
                html
                    .respond_to(&req)
                    .map_into_boxed_body()
            )
        }
    }
}
