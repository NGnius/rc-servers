#[allow(dead_code)]
#[derive(Debug)]
pub struct UserToken {
    pub uuid: String,
    pub token: String,
    pub refresh_token: String,
}

/*pub struct UserInfo {
    //pub payload: libfj::robocraft::TokenPayload,
    pub extra: ExtraUserInfo,
}*/

pub enum UserAuthInfo {
    Steam {
        id: u64,
    },
    Username {
        username: String,
        password: String,
    },
    Email {
        email: String,
        password: String,
    },
}

impl UserAuthInfo {
    pub(super) fn display_id(&self) -> String {
        match self {
            Self::Steam { id } => format!("steamID:{}", id),
            Self::Username { username, .. } => format!("username:{}", username),
            Self::Email { email, .. } => format!("email:{}", email),
        }
    }
}

pub struct FederatedAuthInfo {
    pub display_name: String,
    pub password: String,
    pub domain: String,
}

pub enum UserId {
    SteamId(u64),
    Email(String),
    Username(String),
}

pub struct UserLoginInfo {
    pub response: libfj::robocraft::AuthenticationResponseInfo,
    pub is_new: bool,
    pub id: i32,
}

pub struct RegistrationInfo {
    pub display_name: String,
    pub password: String,
    pub email: Option<String>,
    pub steam_id: Option<u64>,
}

pub struct AuthError {
    pub message: String,
    pub code: crate::data::error_codes::AuthErrorCode,
}

#[async_trait::async_trait]
pub trait UserProviderC<C> {
    async fn authenticate(&self, user: UserToken, bin_name: &str) -> Result<Box<dyn UserC<C> + Send + Sync>, AuthError>;
}

#[async_trait::async_trait]
pub trait UserProvider {
    async fn multiplayer_authenticate(&self, user: String, bin_name: &str) -> Result<Box<dyn MultiplayerUser>, AuthError>;
    async fn web_authenticate(&self, token: String, bin_name: &str) -> Result<Box<dyn WebUser>, AuthError>;
    async fn web_password_secret_authenticate(&self, id: crate::types::AccountId, key: String) -> Result<Box<dyn WebPasswordUser>, AuthError>;
    async fn web_password_reset_authenticate(&self, id: crate::types::AccountId) -> Result<Box<dyn WebPasswordResetUser>, AuthError>;
}

#[async_trait::async_trait]
pub trait UserAuthenticator: FederatedAuthenticator {
    async fn login(&self, info: UserAuthInfo) -> Result<UserLoginInfo, AuthError>;
    async fn user_exists(&self, user: UserId) -> Result<bool, String>;
    async fn register(&self, info: RegistrationInfo) -> Result<i32, String>;
    async fn verify(&self, token: String) -> Result<crate::auth::Token, AuthError>;
}

#[async_trait::async_trait]
pub trait FederatedAuthenticator {
    async fn local_login(&self, info: FederatedAuthInfo) -> Result<UserLoginInfo, AuthError>;
    async fn remote_auth(&self, info: &super::federation::FederatedAuthenticationPayload, challenge: &str) -> Result<String, AuthError>;
    async fn remote_token(&self, access_token: &str, verifier: &str) -> Result<UserLoginInfo, AuthError>;
}

#[async_trait::async_trait]
pub trait User: ServiceUser + ChatUser + SocialUser + LobbyUser + MultiplayerUser + SingleplayerUser + IntercomUser + CommonUser + FactoryUser {
    async fn unlocked_parts(&self) -> Vec<u32>;
    async fn unlock_parts(&self, parts: &[u32]) -> Result<(), polariton_server::operations::SimpleOpError>;
    async fn selected_garage(&self) -> (String, u32);
    async fn select_garage(&self, slot: i32) -> Result<(), i16>;
    async fn selected_vehicle_data(&self) -> Result<VehicleData, polariton_server::operations::SimpleOpError>;
    async fn save_slot(&self, vehicle: VehicleData, cpu_counter: &crate::cubes::CpuListParser) -> Result<(), i16>;
    async fn save_slot_order(&self, slots: Vec<i32>) -> Result<(), i16>;
    async fn copy_slot(&self, slot: i32, into_slot: Option<i32>, append: &str) -> Result<(), i16>;
    async fn save_slot_controls(&self, controls: ControlData) -> Result<(), i16>;
    async fn save_slot_customisations(&self, customs: CustomisationData) -> Result<(), i16>;
    async fn set_slot_name(&self, slot: i32, name: String) -> Result<(), i16>;
    fn signup_date(&self) -> i64;
    async fn singleplayer_robots(&self, factory: &dyn oj_rc_factory::VehicleFactoryAdapter, weapon_order: &crate::cubes::WeaponListParser, singleplayer_config: &crate::persist::config::SingleplayerConfig, cpu_counter: &crate::cubes::CpuListParser) -> Result<polariton::operation::Typed, i16>;
    async fn last_seen(&self) -> Result<u64, i16>;
    async fn set_avatar_info(&self, info: AvatarInfo) -> Result<(), i16>;
    async fn list_avatar_info(&self, public_ids: &[crate::types::PublicId]) -> Result<Vec<SocialInfo>, polariton_server::operations::SimpleOpError>;
    fn current_game_event_setter(&self) -> Box<dyn GameEventSetter>;
    async fn apply_purchase(&self, action: &crate::persist::config::ShopAction) -> Result<PurchaseResult, polariton_server::operations::SimpleOpError>;
    async fn currency_debit(&self, ty: CurrencyType, to_sub: u64) -> Result<(), polariton_server::operations::SimpleOpError>;
    async fn mark_code_redeemed(&self, code: String) -> Result<bool, polariton_server::operations::SimpleOpError>;
    async fn get_emotes(&self) -> Result<Vec<String>, polariton_server::operations::SimpleOpError>;
    async fn set_emotes(&self, emotes: &[String]) -> Result<(), polariton_server::operations::SimpleOpError>;
}

#[async_trait::async_trait]
pub trait UserC<C>: User + SocialUserC<C> {}

#[async_trait::async_trait]
pub trait ServiceUser: CommonUser + IntercomUser {
    async fn all_slots(&self) -> UserSlots;
    async fn slot_by_id(&self, id: i32) -> Result<UserSlotData, polariton_server::operations::SimpleOpError>;
    async fn new_slot(&self, reset_slot: Option<i32>) -> Result<NewSlotData, polariton_server::operations::SimpleOpError>;
    async fn upgrade_slot(&self, increments: i32) -> Result<polariton::operation::Typed, polariton_server::operations::SimpleOpError>;
    async fn get_slot_customisations(&self, uuid: &str) -> Result<GetCustomisationData, polariton_server::operations::SimpleOpError>;
    async fn get_avatar_info(&self) -> Result<GetAvatarInfo, polariton_server::operations::SimpleOpError>;
}

#[async_trait::async_trait]
pub trait GameEventSetter: Send + Sync + 'static {
    async fn set_multiplayer(&self, event: CurrentGameEvent);
    async fn get_multiplayer(&self) -> Option<CurrentGameEvent>;
    async fn set_singleplayer(&self, event: CurrentGameEvent);
    async fn get_singleplayer(&self) -> Option<CurrentGameEvent>;
}

pub struct UserSlots<C = ()> {
    pub slot_info: polariton::operation::Typed<C>,
    pub slot_order: polariton::operation::Typed<C>,
}

pub struct UserSlotData<C = ()> {
    pub data: polariton::operation::Typed<C>,
    pub colour_data: polariton::operation::Typed<C>,
    pub cube_count: polariton::operation::Typed<C>,
    pub weapon_order: polariton::operation::Typed<C>,
    pub movement_categories: polariton::operation::Typed<C>,
    pub control_type: polariton::operation::Typed<C>,
    pub control_options: polariton::operation::Typed<C>,
    pub mastery_level: polariton::operation::Typed<C>,
    pub robot_rank: polariton::operation::Typed<C>,
    pub cpu: polariton::operation::Typed<C>,
    pub cosmetic_cpu: polariton::operation::Typed<C>,
    pub uuid: polariton::operation::Typed<C>,
}

pub struct NewSlotData<C = ()> {
    pub name: polariton::operation::Typed<C>,
    pub uuid_0: polariton::operation::Typed<C>,
    pub uuid_1: polariton::operation::Typed<C>,
    pub slot: polariton::operation::Typed<C>,
    pub bay_cpu: polariton::operation::Typed<C>,
    pub mastery_level: polariton::operation::Typed<C>,
    pub slot_i: i32,
}

pub struct VehicleData {
    pub name: Option<String>,
    pub slot: i32,
    pub robot_data: Vec<u8>,
    pub colour_data: Vec<u8>,
    pub weapon_order: Vec<i32>,
    pub crf_id: Option<i32>,
    pub was_rated: Option<bool>,
}

pub struct FullVehicleData {
    pub id: i32,
    pub creation_time: i64,
    pub slot: i32,
    pub name: String,
    pub crf_id: Option<i32>,
    pub was_rated: bool,
    pub movement_categories: Vec<u32>,
    pub uuid: i64,
    pub total_robot_cpu: i32,
    pub total_cosmetic_cpu: i32,
    pub total_robot_ranking: i32,
    pub bay_cpu: i32,
    pub control: ControlData,
    pub mastery_level: i32,
    pub bay_skin: String,
    pub death_animation: String,
    pub spawn_animation: String,
    pub weapon_order: Vec<u32>,
    pub robot_data: Vec<u8>,
    pub colour_data: Vec<u8>,
    pub selected: bool,
}

pub struct VehicleUploadData {
    pub version: String,
    pub slot: i32,
    pub name: String,
    pub description: String,
    pub thumbnail: Vec<u8>,
}

pub struct ControlData {
    pub slot: i32,
    pub control_ty: ControlType,
    pub vertical_strafing: bool,
    pub sideways_driving: bool,
    pub tracks_turn_on_spot: bool,
}

pub enum ControlType {
    Camera = 0,
    Keyboard = 1,
    Count = 2,
}

impl ControlType {
    pub fn from_i32(i: i32) -> Result<Self, i16> {
        match i {
            0 => Ok(Self::Camera),
            1 => Ok(Self::Keyboard),
            2 => Ok(Self::Count),
            _ => Err(crate::data::error_codes::WebServicesError::UnexpectedError as i16),
        }
    }

    #[inline]
    pub(super) fn into_db(self) -> oj_rc_database::schema::garage::ControlType {
        match self {
            Self::Camera => oj_rc_database::schema::garage::ControlType::Camera,
            Self::Keyboard => oj_rc_database::schema::garage::ControlType::Keyboard,
            Self::Count => oj_rc_database::schema::garage::ControlType::Count,
        }
    }

    #[inline]
    pub(super) fn from_db(db: oj_rc_database::schema::garage::ControlType) -> Self {
        match db {
            oj_rc_database::schema::garage::ControlType::Camera => Self::Camera,
            oj_rc_database::schema::garage::ControlType::Keyboard => Self::Keyboard,
            oj_rc_database::schema::garage::ControlType::Count => Self::Count,
        }
    }
}

pub struct CustomisationData {
    pub uuid: String,
    pub bay: String,
    pub spawn: String,
    pub death: String,
}

pub struct GetCustomisationData<C = ()> {
    pub bay: polariton::operation::Typed<C>,
    pub spawn: polariton::operation::Typed<C>,
    pub death: polariton::operation::Typed<C>,
}

pub struct GetAvatarInfo<C = ()> {
    pub avatar_id: polariton::operation::Typed<C>,
    pub use_custom: polariton::operation::Typed<C>,
}

pub struct AvatarInfo {
    pub avatar_id: i32,
    pub use_custom: bool,
}

pub struct PurchaseResult {
    pub success: bool,
    //pub result_code:
    //pub is_serial_key: bool,
    //pub value: f32,
    //pub promo_id: String,
    pub cube_awards: std::collections::HashMap<String, u32>, // hex id -> count
    pub robopass_award: bool,
    pub paid_currency_award: i64,
}

#[async_trait::async_trait]
pub trait ChatUser: CommonUser + IntercomUser {
    async fn subscribed_channels(&self) -> Result<polariton::operation::Typed<()>, i16>;
    async fn subscribed_channels_strings(&self) -> Result<Vec<String>, i16>;
    async fn add_subscribed_channel(&self, channel: String, channel_ty: crate::data::channel::ChatChannelType) -> Result<polariton::operation::Typed<()>, i16>;
    async fn remove_subscribed_channel(&self, channel: String, channel_ty: crate::data::channel::ChatChannelType) -> Result<(), i16>;
    //async fn has_pending_sanctions(&self) -> Result<bool, i16>;
    async fn get_sanctions(&self, username: String) -> Result<polariton::operation::Typed<()>, i16>;
    async fn set_sanction(&self, sanction: SetSanction) -> Result<(), i16>;
    async fn get_total_registered_users(&self) -> Result<u64, polariton_server::operations::SimpleOpError>;
    async fn set_permission(&self, username: String, permission: UserRole, value: bool) -> Result<(), polariton_server::operations::SimpleOpError>;
    async fn clear_factory_flag(&self) -> Result<bool, polariton_server::operations::SimpleOpError>;
}

pub struct SetSanction {
    pub is_adding: bool, // if false, it's modifying
    pub variant: SanctionType,
    pub duration: i32,
    pub reason: String,
    pub username: String,
}

#[repr(u8)]
#[derive(Copy, Clone, Debug)]
pub enum SanctionType {
    Warn = 0,
    Mute = 1,
    Ban = 2,
    Note = 3,
    Kick = 4,
}

impl SanctionType {
    pub fn from_i32(i: i32) -> Result<Self, i16> {
        match i {
            0 => Ok(Self::Warn),
            1 => Ok(Self::Mute),
            2 => Ok(Self::Ban),
            3 => Ok(Self::Note),
            4 => Ok(Self::Kick),
            _ => Err(crate::data::error_codes::ChatErrorCodes::UnexpectedError as i16),
        }
    }
}

pub enum UserRole {
    Moderator,
    Administrator,
    Developer,
    Royalty,
}

#[async_trait::async_trait]
pub trait LobbyUser {
    async fn player_data(&self, cpu_counter: &crate::cubes::CpuListParser) -> Result<crate::data::player_data::PlayerData, polariton_server::operations::SimpleOpError>;
    #[allow(clippy::too_many_arguments)]
    async fn start_game(&self, game: GameDescriptor, players: &[(PlayerLobbyDescriptor, crate::data::player_data::PlayerData)], factory: &dyn oj_rc_factory::VehicleFactoryAdapter, cpu_counter: &crate::cubes::CpuListParser, weapon_lister: &crate::cubes::WeaponListParser, team_chooser: &dyn super::TeamChooser, missing_players: usize) -> Result<FakePlayers, polariton_server::operations::SimpleOpError>;
    async fn start_custom_game(&self, game: GameDescriptor, players: &[(PlayerLobbyDescriptor, crate::data::player_data::PlayerData)]) -> Result<(), polariton_server::operations::SimpleOpError>;
    async fn reconnect_info(&self, allowed_modes: &[crate::persist::config::GameType]) -> Result<Option<MatchInfo>, polariton_server::operations::SimpleOpError>;
}

pub struct FakePlayers {
    pub players: Vec<(crate::data::player_data::PlayerData, crate::persist::config::ClientEmulator)>
}

pub struct MatchInfo {
    pub map: String,
    pub mode: crate::data::game_mode::GameMode,
    pub guid: crate::types::GameGuid,
    pub is_ranked: bool,
    pub is_custom: bool,
    pub visibility: crate::data::game_mode::MapVisibility,
    pub auto_heal: bool,
    pub player_datas: Vec<crate::data::player_data::PlayerData>,
}

pub struct CurrentGameEvent {
    pub map: String,
    pub visibility: crate::data::game_mode::MapVisibility,
    pub mode: crate::data::game_mode::GameMode,
    pub auto_heal: bool,
    pub start: i64, // seconds since Unix epoch
    pub end: i64, // seconds since Unix epoch
}

pub struct GameDescriptor {
    pub guid: crate::types::GameGuid,
    pub map: String,
    pub mode: crate::data::game_mode::GameMode,
    pub visibility: crate::data::game_mode::MapVisibility,
    pub auto_heal: bool,
    pub is_ranked: bool,
    pub is_custom: bool,
    pub is_complete: bool,
    pub overrides: Option<GameOverrides>,
}

pub struct GameOverrides {
    pub capture_segment_memory: bool,
    pub base_shields_go_down: bool,
    pub damage_mult: i32,
    pub health_mult: i32,
    pub power_mult: i32,
    pub game_time: i32, // minutes
    pub capture_speed: i32, // seconds
    pub points_kill_streak: bool,
    pub points_total_required: i32,
    pub number_of_kills_to_win: i32,
    pub respawn_time: i32,
    pub core_appear_frequency: i32,
    pub core_health_multiplier: i32,
    pub core_destroy_time: i32,
    pub protonium_harvest: i32,
    pub ceiling_multiplier: i32,
    pub min_cpu: i32,
    pub max_cpu: i32,
}

#[derive(Clone)]
pub struct PlayerLobbyDescriptor {
    pub user_id: crate::types::UserId,
    pub team: crate::types::TeamId,
    pub public_id: crate::types::PublicId,
    pub display_name: crate::types::DisplayName,
    pub group: Option<String>,
}

#[derive(Clone)]
pub struct PlayerDescriptor {
    pub user_id: Option<crate::types::UserId>,
    pub player_id: crate::types::PlayerId,
    pub team: crate::types::TeamId,
    pub group: Option<i32>,
    pub public_id: crate::types::PublicId,
    pub display_name: crate::types::DisplayName,
    pub is_rewards_claimed: bool,
    pub mode: Option<crate::persist::config::ClientEmulator>,
}

pub struct GameVehicleDescriptor {
    pub player_id: crate::types::PlayerId,
    pub name: String,
    pub robot_data: Vec<u8>,
    pub colour_data: Vec<u8>,
}

#[derive(Debug)]
pub struct MultiplayerError {
    pub code: MultiplayerErrorCode,
    pub message: String,
}

impl core::fmt::Display for MultiplayerError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{:?}: {}", self.code, self.message)
    }
}

impl core::error::Error for MultiplayerError {}

#[repr(u8)]
#[derive(Debug)]
pub enum MultiplayerErrorCode {
    HaxSpeed = 0,
    HaxException = 1,
    HaxTeleport = 2,
    HaxEacViolation = 6,
    HaxAfk = 7,
    HaxFirerange = 8,
    HaxFiredamage = 9,
    HaxFirerate = 10,
    HaxFireposition = 11,
    IncorrectGameGuid = 12,
    CustomString = 13,
    TimedOut = 14,
    GameEnded = 15,
}

#[async_trait::async_trait]
pub trait MultiplayerUser: IntercomUser + CommonUser {
    async fn current_game(&self) -> Result<Option<GameDescriptor>, MultiplayerError>;
    async fn game_players(&self, guid: &crate::types::GameGuid) -> Result<Vec<PlayerDescriptor>, MultiplayerError>;
    async fn game_vehicles(&self, guid: &crate::types::GameGuid) -> Result<Vec<GameVehicleDescriptor>, MultiplayerError>;
    async fn complete_game(&self, guid: &crate::types::GameGuid) -> Result<(), MultiplayerError>;
    async fn game_info(&self, guid: &crate::types::GameGuid) -> Result<Option<GameDescriptor>, MultiplayerError>;
    async fn update_game_score(&self, guid: &crate::types::GameGuid, score: PlayerScore) -> Result<i32, MultiplayerError>;
    async fn save_player_connected_status(&self, guid: &crate::types::GameGuid, is_connected: bool) -> Result<(), MultiplayerError>;
}

pub struct PlayerScore {
    pub id: Option<i32>,
    pub kills: u32,
    pub deaths: u32,
    pub assists: u32,
    pub heal_assists: u32,
    pub healed: u32,
    pub received_healed: u32,
    pub damaged: u32,
    pub received_damaged: u32,
    pub crystals: u32, // crystals destroyed
    pub total: u32,
}

#[async_trait::async_trait]
pub trait IntercomUser: CommonUser {
    async fn save_custom_avatar(&self, image: Vec<u8>) -> Result<(), polariton_server::operations::SimpleOpError>;
    async fn save_factory_thumbnail(&self, factory_id: i32, image: Vec<u8>) -> Result<(), polariton_server::operations::SimpleOpError>;
    async fn webservice_listener(&self) -> Result<super::IntercomListener<super::intercom::IntercomWebServiceUserMessage>, polariton_server::operations::SimpleOpError>;
    async fn show_dev_message(&self, msg: super::intercom::IntercomDevMessage, to: Vec<crate::types::PublicId>);
    async fn enter_maintenance(&self, msg: super::intercom::IntercomMaintenanceMessage, to: Vec<crate::types::PublicId>);
    async fn trigger_workaround(&self, msg: super::intercom::IntercomWorkaroundMessage, to: Vec<crate::types::PublicId>);
    async fn update_custom_game(&self, msg: super::intercom::IntercomLobbyCustomGameDataMessage);
    async fn update_status(&self, server_name: &str, msg: oj_serdes::ServerStatus);
}

pub struct ResolvedVehicle {
    pub mastery: i32,
    pub tier: i32,
    pub robot_name: String,
    pub robot_map: Vec<u8>,
    pub robot_uuid: String,
    pub cpu: i32,
    pub weapon_order: Vec<i32>,
    pub colour_map: Vec<u8>,
    pub spawn_effect: String,
    pub death_effect: String,
    pub weapon_rank: std::collections::HashMap<i32, i32>,
}

#[async_trait::async_trait]
pub trait CommonUser: CommonReadUser {
    async fn currency(&self, ty: CurrencyType, op: CurrencyOp) -> Result<crate::types::Currency<u64>, polariton_server::operations::SimpleOpError>;
    async fn fedi_set(&self, fedi: super::Federation) -> bool;
}

#[async_trait::async_trait]
pub trait CommonReadUser: Send + Sync {
    fn user_id(&self) -> crate::types::UserId;
    async fn resolve_config_vehicle(&self, vehicle: &crate::persist::config::VehicleInfo, factory: &dyn oj_rc_factory::VehicleFactoryAdapter, weapon_order: &crate::cubes::WeaponListParser, cpu_counter: &crate::cubes::CpuListParser) -> Result<ResolvedVehicle, polariton_server::operations::SimpleOpError>;
    fn public_id(&self) -> crate::types::PublicId;
    fn display_name(&self) -> crate::types::DisplayName;
    /// Seconds since Unix epoch
    fn creation(&self) -> chrono::DateTime<chrono::Utc>;
    fn is_mod(&self) -> bool;
    fn is_admin(&self) -> bool;
    fn is_dev(&self) -> bool;
    fn is_royal(&self) -> bool;
    fn is_banned(&self) -> bool;
    fn is_silenced(&self) -> bool;
    async fn live_permissions(&self) -> UserPermissions;
    async fn permissions(&self) -> UserPermissions;
    async fn db_metrics(&self) -> oj_rc_database::DatabaseMetrics;
    async fn db_counters(&self) -> Vec<(&'static str, i64)>;
    async fn fedi_get(&self) -> super::Federation;
}

#[derive(Debug, Copy, Clone, Hash, Eq, PartialEq)]
pub enum CurrencyType {
    Free,
    Paid,
    TechPoints,
    Experience,
}

pub enum CurrencyOp {
    Get,
    Add(crate::types::Currency<u64>),
    Sub(crate::types::Currency<u64>),
    AddSub(crate::types::Currency<i64>),
}

pub struct UserPermissions {
    pub is_mod: bool,
    pub is_admin: bool,
    pub is_dev: bool,
    pub is_royal: bool,
    pub is_banned: bool,
    pub is_silenced: bool,
}

#[async_trait::async_trait]
pub trait SocialUser: Send + Sync {
    async fn accept_friend(&self, username: &crate::types::PublicId) -> Result<bool, polariton_server::operations::SimpleOpError>;
    async fn decline_friend(&self, username: &crate::types::PublicId) -> Result<bool, polariton_server::operations::SimpleOpError>;
    async fn cancel_friend(&self, username: &crate::types::PublicId) -> Result<bool, polariton_server::operations::SimpleOpError>;
    async fn remove_friend(&self, username: &crate::types::PublicId) -> Result<bool, polariton_server::operations::SimpleOpError>;
    async fn list_friends(&self) -> Result<Vec<FriendData>, polariton_server::operations::SimpleOpError>;
    async fn list_social_info(&self, public_ids: &[crate::types::PublicId]) -> Result<Vec<SocialInfo>, polariton_server::operations::SimpleOpError>;
    async fn has_unclaimed_match_rewards(&self) -> Result<bool, polariton_server::operations::SimpleOpError>;
    async fn get_unclaimed_match_rewards(&self) -> Result<MatchRewards, polariton_server::operations::SimpleOpError>;
    async fn claim_match_rewards(&self) -> Result<bool, polariton_server::operations::SimpleOpError>;
    async fn my_clan_info(&self, include_members: bool) -> Result<Option<(ClanData, Vec<ClanMember>)>, polariton_server::operations::SimpleOpError>;
    async fn clan_info(&self, clan_name: &str) -> Result<Option<(ClanData, Vec<ClanMember>)>, polariton_server::operations::SimpleOpError>;
    async fn search_clan(&self, search: ClanSearchQuery)-> Result<Vec<ClanData>, polariton_server::operations::SimpleOpError>;
    async fn create_clan(&self, clan: ClanData, avatar: Vec<u8>)-> Result<Vec<ClanMember>, polariton_server::operations::SimpleOpError>;
    async fn join_clan(&self, clan_name: &str) -> Result<(ClanData, Vec<ClanMember>), polariton_server::operations::SimpleOpError>;
    async fn leave_clan(&self) -> Result<bool, polariton_server::operations::SimpleOpError>;
    async fn remove_user_from_clan(&self, public_id: &crate::types::PublicId) -> Result<bool, polariton_server::operations::SimpleOpError>;
    async fn update_clan(&self, name: Option<String>, description: Option<String>, ty: Option<ClanType>, avatar: Option<Vec<u8>>) -> Result<Vec<ClanMember>, polariton_server::operations::SimpleOpError>;
    async fn invite_to_clan(&self, public_id: &crate::types::PublicId) -> Result<ClanMember, polariton_server::operations::SimpleOpError>;
    async fn my_clan_invites(&self) -> Result<Vec<ClanInviteData>, polariton_server::operations::SimpleOpError>;
    async fn decline_clan_invite(&self, clan_name: &str) -> Result<Vec<ClanMember>, polariton_server::operations::SimpleOpError>;
    async fn decline_all_clan_invites(&self) -> Result<bool, polariton_server::operations::SimpleOpError>;
    async fn cancel_invite_to_clan(&self, public_id: &crate::types::PublicId) -> Result<(ClanData, Vec<ClanMember>), polariton_server::operations::SimpleOpError>;
    async fn update_clan_member(&self, public_id: &crate::types::PublicId, rank: ClanMemberRank) -> Result<Vec<ClanMember>, polariton_server::operations::SimpleOpError>;
}

#[async_trait::async_trait]
pub trait SocialUserC<C>: Send + Sync {
    async fn invite_friend(&self, username: String) -> Result<FriendInviteReturn<C>, polariton_server::operations::SimpleOpError>;
}

pub struct MatchRewards {
    pub season_experience: i32,
    pub experience_award_base: i32,
    pub experience_award_premium: i32,
    pub experience_award_party: i32,
    pub experience_award_tier: i32,
    pub robits_total: i32,
    pub average_experience: i32,
    pub clan_experience: i32,
    pub robits_earned: i32,
    pub premium_robits_earned: i32,
}

pub struct FriendInviteReturn<C> {
    pub target_public_id: crate::types::PublicId,
    pub target_display_name: crate::types::DisplayName,
    pub my_clan_name: Option<String>,
    pub target_clan_name: Option<String>,
    pub my_avatar_id: u32,
    pub target_player: polariton::operation::Typed<C>,
}

pub struct FriendData {
    pub public_id: crate::types::PublicId,
    pub display_name: crate::types::DisplayName,
    pub clan_name: Option<String>,
    pub state: FriendInviteStatus, // FIXME don't directly pass database type
    pub avatar_id: u32,
}

#[derive(Clone)]
pub struct SocialInfo {
    pub public_id: crate::types::PublicId,
    pub display_name: crate::types::DisplayName,
    pub avatar_id: Option<i32>,
}

#[derive(Clone, Copy)]
pub enum FriendInviteStatus {
    InviteSent,
    InvitePending,
    Accepted,
    Declined,
    Cancelled,
    Removed,
}

impl FriendInviteStatus {
    #[inline]
    pub(super) fn from_db(state: oj_rc_database::schema::friend::FriendStatus) -> Self {
        match state {
            oj_rc_database::schema::friend::FriendStatus::InviteSent => Self::InviteSent,
            oj_rc_database::schema::friend::FriendStatus::InvitePending => Self::InvitePending,
            oj_rc_database::schema::friend::FriendStatus::Accepted => Self::Accepted,
            oj_rc_database::schema::friend::FriendStatus::Declined => Self::Declined,
            oj_rc_database::schema::friend::FriendStatus::Cancelled => Self::Cancelled,
            oj_rc_database::schema::friend::FriendStatus::Removed => Self::Removed,
        }
    }
}

pub struct ClanData {
    pub name: String,
    pub description: String,
    pub ty: ClanType,
    pub size: i32,
}

pub struct ClanInviteData {
    pub public_id: crate::types::PublicId,
    pub display_name: crate::types::DisplayName,
    pub avatar_id: Option<i32>,
    pub clan_name: String,
    pub clan_description: String,
    pub size: i32,
}

#[derive(Clone, Copy, Debug)]
pub enum ClanType {
    Open,
    Closed,
}

impl ClanType {
    #[inline]
    pub(super) fn db_to_core(status: &oj_rc_database::schema::clan::ClanType) -> Self {
        match status {
            oj_rc_database::schema::clan::ClanType::Public => Self::Open,
            oj_rc_database::schema::clan::ClanType::Private => Self::Closed,
            oj_rc_database::schema::clan::ClanType::Banned => Self::Closed,
            oj_rc_database::schema::clan::ClanType::Abandoned => Self::Closed,
        }
    }

    #[inline]
    pub(super) fn core_to_db(self) -> oj_rc_database::schema::clan::ClanType {
        match self {
            Self::Open => oj_rc_database::schema::clan::ClanType::Public,
            Self::Closed => oj_rc_database::schema::clan::ClanType::Private,
        }
    }
}

pub struct ClanMember {
    pub public_id: crate::types::PublicId,
    pub display_name: crate::types::DisplayName,
    pub is_confirmed: bool,
    pub avatar_id: Option<i32>,
    pub rank: ClanMemberRank,
    pub season_xp: i32,
}

#[derive(Clone, Copy)]
pub enum ClanMemberRank {
    Member,
    Officer,
    Leader,
}

impl ClanMemberRank {
    #[inline]
    pub(super) fn db_to_core(status: &oj_rc_database::schema::clan_member::ClanMemberRank) -> Self {
        match status {
            oj_rc_database::schema::clan_member::ClanMemberRank::Member => Self::Member,
            oj_rc_database::schema::clan_member::ClanMemberRank::Officer => Self::Officer,
            oj_rc_database::schema::clan_member::ClanMemberRank::Leader => Self::Leader,
        }
    }
    #[inline]
    pub(super) fn core_to_db(self) -> oj_rc_database::schema::clan_member::ClanMemberRank {
        match self {
            Self::Member => oj_rc_database::schema::clan_member::ClanMemberRank::Member,
            Self::Officer => oj_rc_database::schema::clan_member::ClanMemberRank::Officer,
            Self::Leader => oj_rc_database::schema::clan_member::ClanMemberRank::Leader,
        }
    }
}

#[derive(Debug)]
pub struct ClanSearchQuery {
    pub search_string: String,
    pub days_since_active: i32,
    pub start_range: i32,
    pub end_range: i32,
    pub types: Vec<ClanType>,
}

#[async_trait::async_trait]
pub trait SingleplayerUser: Send + Sync {
    // regular singleplayer and campaign mode
    async fn save_game_result(&self, guid: &str, result: crate::data::game_result::GameResult) -> Result<(), polariton_server::operations::SimpleOpError>;
}

#[async_trait::async_trait]
pub trait FactoryUser {
    async fn prepare_factory_upload(&self, vehicle: VehicleUploadData) -> Result<oj_rc_factory::VehicleUploadInfo, polariton_server::operations::SimpleOpError>;
    async fn rate_vehicle(&self, slot: i32, combat: i32, cosmetic: i32) -> Result<Option<i32>, polariton_server::operations::SimpleOpError>;
}

#[async_trait::async_trait]
pub trait WebUser: CommonUser {
    async fn garages(&self) -> Result<Vec<GarageWebInfo>, Box<dyn std::error::Error>>;
    async fn garages_full_ordered(&self) -> Result<Vec<FullVehicleData>, Box<dyn std::error::Error>>;
    async fn garage_by_id(&self, id: i32) -> Result<Option<VehicleData>, Box<dyn std::error::Error>>;
    async fn save_garage(&self, vehicle: VehicleData, garage_id: Option<i32>, cpu_counter: &crate::cubes::CpuListParser, weapon_orderer: &crate::cubes::WeaponListParser) -> Result<(), Box<dyn std::error::Error>>;
    async fn save_federated_garage(&self, is_create: bool, vehicle: FullVehicleData, cpu_counter: &crate::cubes::CpuListParser, weapon_orderer: &crate::cubes::WeaponListParser) -> Result<(), Box<dyn std::error::Error>>;
    async fn save_federated_garage_order(&self, order: &[u32]) -> Result<(), Box<dyn std::error::Error>>;
    async fn garage_id_selected(&self) -> Result<Option<i32>, Box<dyn std::error::Error>>;
    async fn garage_stats(&self) -> Result<GarageWebStats, Box<dyn std::error::Error>>;
    async fn account_stats(&self) -> Result<AccountWebStats, Box<dyn std::error::Error>>;
    async fn sanction_stats(&self) -> Result<SanctionWebStats, Box<dyn std::error::Error>>;
    async fn sanctions(&self) -> Result<Vec<SanctionWebInfo>, Box<dyn std::error::Error>>;
    async fn social_stats(&self) -> Result<SocialWebStats, Box<dyn std::error::Error>>;
    async fn fedi_info(&self) -> Result<FederationWebData, Box<dyn std::error::Error>>;
    /// Delete own account in the database, nuclear!
    async fn delete_account(&self) -> Result<(), Box<dyn std::error::Error>>;
    async fn set_display_name(&self, new_name: &str) -> Result<(), Box<dyn std::error::Error>>;
    fn password(&self) -> &'_ dyn WebPasswordUser;
    fn password_reset(&self) -> &'_ dyn WebPasswordResetUser;
    async fn do_as(&self, user: crate::types::AccountId) -> Result<Box<dyn WebUser>, Box<dyn std::error::Error>>;
}

#[async_trait::async_trait]
pub trait WebPasswordUser: CommonReadUser {
    async fn set_password(&self, old_password: PasswordVerificationMethod, new_password: &str) -> Result<(), Box<dyn std::error::Error>>;
}

#[async_trait::async_trait]
pub trait WebPasswordResetUser: CommonReadUser {
    async fn generate_password_reset_key(&self) -> Result<String, Box<dyn std::error::Error>>;
}

pub struct GarageWebInfo {
    pub id: i32,
    pub slot: i32,
    pub total_robot_cpu: i32,
    pub bay_cpu: i32,
    pub name: String,
    pub creation_time: i64,
}

pub struct GarageWebStats {
    pub vehicle_total: u64,
    pub regular_vehicle_total: u64,
    pub mega_vehicle_total: u64,
    pub empty_vehicle_total: u64,
    pub factory_vehicle_total: u64,
    pub storage_bytes_total: Option<u64>,
    pub selected_garage: i32,
}

pub struct AccountWebStats {
    pub currencies: std::collections::HashMap<CurrencyType, u64>,
    pub games_played: u64,
    pub avatar_id: Option<i32>,
    pub premium_until: i64,
    pub rank: u32,
    pub creation_time: i64,
    pub last_seen_time: i64,
}

pub struct SanctionWebStats {
    pub total: u64,
    pub pending_total: u64,
    pub warn_total: u64,
    pub mute_total: u64,
    pub muted_until: Option<i64>,
}

pub struct SanctionWebInfo {
    pub issued_by: String,
    pub creation_time: i64,
    pub descriptor: SanctionDescriptor,
    pub reason: String,
    pub duration: Option<i64>, // days
    pub acknowledged_time: Option<i64>,
    pub appealed_time: Option<i64>,
}

pub enum SanctionDescriptor {
    Warn,
    Mute,
    Ban,
    Note,
    Kick,
}

impl SanctionDescriptor {
    pub(super) const fn from_db(db: &oj_rc_database::schema::sanction::Descriptor) -> Self {
        match db {
            oj_rc_database::schema::sanction::Descriptor::Warn => Self::Warn,
            oj_rc_database::schema::sanction::Descriptor::Mute => Self::Mute,
            oj_rc_database::schema::sanction::Descriptor::Ban => Self::Ban,
            oj_rc_database::schema::sanction::Descriptor::Note => Self::Note,
            oj_rc_database::schema::sanction::Descriptor::Kick => Self::Kick,
        }
    }
}

pub struct SocialWebStats {
    pub clan: Option<ClanData>,
    /// Friend source is user
    pub friends_total: u64,
    /// Friend target is user
    pub friends_of_total: u64,
    pub chats: Vec<String>,
}

pub struct FederationWebData {
    pub federations: Vec<FederationWebDetails>,
}

pub struct FederationWebDetails {
    pub id: i32,
    pub domain: String,
    pub auth: String,
    pub society: String,
    pub last_used: i64,
    pub first_used: i64,
}

pub enum PasswordVerificationMethod {
    OldPassword(String),
    SecretKey(String),
}

#[async_trait::async_trait]
pub trait Userless: Send + Sync {
    async fn lobby_state_listener(&self) -> Result<super::IntercomListener<super::intercom::IntercomLobbyStateMessage>, reqwest_websocket::Error>;
    fn start_sanction_expiry_task(&self);
}
