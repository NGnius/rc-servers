use sea_orm::{ActiveModelTrait, ColumnTrait, EntityTrait, IntoActiveModel, PaginatorTrait, QueryFilter, QueryOrder, Set, TransactionTrait, sea_query::ExprTrait};
use base64::Engine;
use std::collections::HashMap;

pub struct ArcAdapter {
    orm: sea_orm::DatabaseConnection,
    ignore_expiry: bool,
    cdn: String,
    override_cdn: bool,
    spoof_users: bool,
    is_readonly: bool,
}

impl ArcAdapter {
    pub async fn init(uri: &str, show_expired: bool, cdn: String, override_cdn: bool, username_spoofing: bool) -> Result<Self, sea_orm::DbErr>{
        log::debug!("Connecting to Archive of RoboCraft (ARC) vehicle factory database URI: {}", uri);
        let db = sea_orm::Database::connect(uri).await?;
        //let good_cdn = cdn.to_owned()format!("{}/roboshop/Live/", cdn);
        let adapter = Self {
            orm: db,
            ignore_expiry: show_expired,
            cdn: cdn.to_owned(),
            override_cdn,
            spoof_users: username_spoofing,
            is_readonly: uri.ends_with("?mode=ro")
        };
        // do query to ensure database is ok
        adapter.default_query().one(&adapter.orm).await?;

        Ok(adapter)
    }

    fn default_query(&self) -> sea_orm::Select<super::entities::robot_metadata::Entity> {
        super::entities::robot_metadata::Entity::find()
            .order_by_desc(super::entities::robot_metadata::Column::RentCount)
    }

    fn thumbnail_url(&self, meta: String, id: u32) -> String {
        if self.override_cdn && id <= 7_946_212 {
            format!("{}/roboshop/arc/Live/{}", self.cdn, id)
        } else {
            meta
        }
    }

    fn parse_cube_amounts(&self, cube_amounts: &str) -> HashMap<u32, u32> {
        let mut m: HashMap<u32, u32> = serde_json::from_str(cube_amounts).unwrap_or_default();
        let bad_ids = super::bad_part_ids::bad_part_id_set();
        m.retain(|part_id, _| !bad_ids.contains(part_id));
        m
    }

    fn calculate_cube_amounts(&self, data: &[u8]) -> String {
        let mut counts: HashMap<u32, u32> = HashMap::new();
        let data = &data[4..];
        for chunk in data.as_chunks::<8>().0 {
            let id_bytes: [u8; 4] = chunk[0..4].try_into().unwrap();
            let part_id = u32::from_le_bytes(id_bytes);

            *counts.entry(part_id).or_insert(0) += 1;
        }
        let mut str_map: HashMap<String, u32> = HashMap::new();
        for (k, v) in counts {
            str_map.insert(k.to_string(), v);
        }

        serde_json::to_string(&str_map).unwrap_or_else(|_| "{}".to_string())
    }

    fn listquery_to_db(&self, query: &libfj::robocraft::ListQuery) -> sea_orm::Select<super::entities::robot_metadata::Entity> {
        let mut query_builder = super::entities::robot_metadata::Entity::find();
        match query.order {
            libfj::robocraft::FactoryOrderType::Suggested => { query_builder = query_builder.order_by_desc(super::entities::robot_metadata::Column::RentCount); },
            libfj::robocraft::FactoryOrderType::CombatRating => { query_builder = query_builder.order_by_desc(super::entities::robot_metadata::Column::CombatRating); },
            libfj::robocraft::FactoryOrderType::CosmeticRating => { query_builder = query_builder.order_by_desc(super::entities::robot_metadata::Column::CosmeticRating); },
            libfj::robocraft::FactoryOrderType::Added => { query_builder = query_builder.order_by_desc(super::entities::robot_metadata::Column::AddedDate); },
            libfj::robocraft::FactoryOrderType::CPU => { query_builder = query_builder.order_by_desc(super::entities::robot_metadata::Column::Cpu); },
            libfj::robocraft::FactoryOrderType::MostBought => { query_builder = query_builder.order_by_desc(super::entities::robot_metadata::Column::BuyCount); },
        }
        if !query.text_filter.is_empty() {
            let query_text = format!("%{}%", query.text_filter.replace('%', ""));
            if query.player_filter {
                query_builder = query_builder.filter(
                    sea_orm::sea_query::Condition::any()
                        .add(super::entities::robot_metadata::Column::AddedBy.like(query_text.clone()))
                        .add(super::entities::robot_metadata::Column::AddedByDisplayName.like(query_text))
                );
            } else {
                match query.text_search_field {
                    libfj::robocraft::FactoryTextSearchField::All => {
                        query_builder = query_builder.filter(
                            sea_orm::sea_query::Condition::any()
                                .add(super::entities::robot_metadata::Column::AddedBy.like(query_text.clone()))
                                .add(super::entities::robot_metadata::Column::AddedByDisplayName.like(query_text.clone()))
                                .add(super::entities::robot_metadata::Column::Name.like(query_text.clone()))
                                .add(super::entities::robot_metadata::Column::Description.like(query_text))
                        );
                    },
                    libfj::robocraft::FactoryTextSearchField::Name => {
                        query_builder = query_builder.filter(
                            sea_orm::sea_query::Condition::any()
                                .add(super::entities::robot_metadata::Column::Name.like(query_text.clone()))
                        );
                    },
                    libfj::robocraft::FactoryTextSearchField::Player => {
                        query_builder = query_builder.filter(
                            sea_orm::sea_query::Condition::any()
                                .add(super::entities::robot_metadata::Column::AddedBy.like(query_text.clone()))
                                .add(super::entities::robot_metadata::Column::AddedByDisplayName.like(query_text))
                        );
                    },
                }
            }
        }

        if query.buyable {
            query_builder = query_builder.filter(
                sea_orm::sea_query::Condition::any()
                    .add(super::entities::robot_metadata::Column::AddedDate.lt("2025-01-23"))
                    .add(super::entities::robot_metadata::Column::Buyable.eq(1))
            );
        }
        if query.featured_only {
            query_builder = query_builder.filter(super::entities::robot_metadata::Column::Featured.eq(1));
        }

        // movement filters not supported
        // weapon filters not supported
        if query.minimum_cpu > 0 {
            query_builder = query_builder.filter(super::entities::robot_metadata::Column::Cpu.gte(query.minimum_cpu as u32));
        }
        if query.maximum_cpu < usize::MAX {
            query_builder = query_builder.filter(super::entities::robot_metadata::Column::Cpu.lte(query.maximum_cpu as u32));
        }
        if !self.ignore_expiry {
            let now_str = chrono::Utc::now().to_rfc3339_opts(chrono::SecondsFormat::Secs, true).trim_end_matches('Z').to_owned();
            log::debug!("Expiry must exceed `{}`", now_str);
            query_builder = query_builder.filter(super::entities::robot_metadata::Column::ExpiryDate.gte(now_str))
        }
        query_builder
    }
}

#[async_trait::async_trait]
impl crate::VehicleFactoryAdapter for ArcAdapter {
    async fn vehicle(&self, id: i32) -> Result<Option<(crate::VehicleInfo, crate::VehicleQueryInfo)>, Box<dyn std::error::Error>> {
        log::debug!("Get vehicle by id {}", id);
        let cubes = super::entities::robot_cubes::Entity::find_by_id(id as u32).one(&self.orm);
        let meta = super::entities::robot_metadata::Entity::find_by_id(id as u32).one(&self.orm);
        let cubes = cubes.await?;
        let meta = meta.await?;
        if let (Some(cubes), Some(meta)) = (cubes, meta) {
            use base64::Engine;
            Ok(Some((
                crate::VehicleInfo {
                    id: id as _,
                    cube_data: base64::prelude::BASE64_STANDARD.decode(cubes.cube_data.as_bytes()).unwrap_or_default(),
                    colour_data: base64::prelude::BASE64_STANDARD.decode(cubes.colour_data.as_bytes()).unwrap_or_default(),
                },
                crate::VehicleQueryInfo {
                    id: meta.id as _,
                    name: meta.name,
                    description: meta.description,
                    thumbnail: self.thumbnail_url(meta.thumbnail, meta.id),
                    added_by: if self.spoof_users && meta.added_date.as_str() < "2025-01-23" { hex::encode(meta.added_by.as_bytes()) } else { meta.added_by },
                    added_by_display_name: meta.added_by_display_name,
                    added_date: crate::traits::parse_rc_date(&meta.added_date).unwrap_or_default(),
                    expiry_date: if self.ignore_expiry { chrono::Utc::now() + chrono::Duration::weeks(2) } else {  crate::traits::parse_rc_date(&meta.expiry_date).unwrap_or_default() },
                    cpu: meta.cpu as _,
                    total_robot_ranking: meta.total_robot_ranking as _,
                    rent_count: meta.rent_count as _,
                    buy_count: meta.buy_count as _,
                    buyable: meta.buyable != 0,
                    removed_date: Default::default(),
                    ban_date: Default::default(),
                    featured: meta.featured != 0,
                    banner_message: Default::default(),
                    combat_rating: meta.combat_rating,
                    cosmetic_rating: meta.cosmetic_rating,
                    cube_amounts: self.parse_cube_amounts(&cubes.cube_amounts),
                }
            )))
        } else {
            Ok(None)
        }

    }

    async fn list(&self, query: libfj::robocraft::ListQuery) -> Result<Vec<crate::VehicleQueryInfo>, Box<dyn std::error::Error>> {
        log::debug!("Search vehicles with query {:?}", query);
        let query_params = self.listquery_to_db(&query);

        // FIXME add support for query.prepend_featured_bot
        let metadata_pages = query_params.paginate(&self.orm, query.page_size as u64);
        let metadatas = metadata_pages.fetch_page((query.page - 1) as u64).await?;
        let mut infos = Vec::with_capacity(metadatas.len());
        let cubes_to_retrieve: std::collections::HashSet<_> = metadatas.iter().map(|meta| meta.id).collect();
        let cube_amounts: std::collections::HashMap<u32, String> = super::entities::robot_cubes::Entity::find()
            .filter(super::entities::robot_cubes::Column::Id.is_in(cubes_to_retrieve))
            .all(&self.orm)
            .await?
            .into_iter()
            .map(|cubes| (cubes.id, cubes.cube_amounts))
            .collect();

        for meta in metadatas {
            //let cube_amounts = super::entities::robot_cubes::Entity::find_by_id(meta.id).one(&self.orm).await?.map(|x| x.cube_amounts).unwrap_or_else(|| "".to_owned());
            infos.push(
                crate::VehicleQueryInfo {
                    id: meta.id as _,
                    name: meta.name,
                    description: meta.description,
                    thumbnail: self.thumbnail_url(meta.thumbnail, meta.id),
                    added_by: if self.spoof_users && meta.added_date.as_str() < "2025-01-23" { hex::encode(meta.added_by.as_bytes()) } else { meta.added_by },
                    added_by_display_name: meta.added_by_display_name,
                    added_date: crate::traits::parse_rc_date(&meta.added_date).unwrap_or_default(),
                    expiry_date: if self.ignore_expiry { chrono::Utc::now() + chrono::Duration::weeks(2) } else {  crate::traits::parse_rc_date(&meta.expiry_date).unwrap_or_default() },
                    cpu: meta.cpu as _,
                    total_robot_ranking: meta.total_robot_ranking as _,
                    rent_count: meta.rent_count as _,
                    buy_count: meta.buy_count as _,
                    buyable: meta.buyable != 0,
                    removed_date: Default::default(),
                    ban_date: Default::default(),
                    featured: meta.featured != 0,
                    banner_message: Default::default(),
                    combat_rating: meta.combat_rating,
                    cosmetic_rating: meta.cosmetic_rating,
                    cube_amounts: if let Some(cube_amounts) = cube_amounts.get(&meta.id) { self.parse_cube_amounts(cube_amounts) } else { Default::default() },
                }
            );
        }
        log::debug!("Search vehicles returned {} results", infos.len());
        Ok(infos)
    }

    async fn count(&self, query: libfj::robocraft::ListQuery) -> Result<usize, Box<dyn std::error::Error>> {
        log::debug!("Count vehicles with query {:?}", query);
        let query_params = self.listquery_to_db(&query);
        query_params.count(&self.orm).await
            .map(|len| len  as usize)
            .map_err(|e| Box::new(e) as _)
    }

    async fn upload(&self, vehicle: crate::VehicleUploadInfo) -> Result<crate::VehicleThumbnailInfo, Box<dyn std::error::Error>> {
        if self.is_readonly {
            return Ok(crate::VehicleThumbnailInfo {
                id: 0,
                thumbnail: Vec::default(),
                needs_upload: false,
            })
        }
        let transaction = self.orm.begin().await?;

        let cube_amounts = self.calculate_cube_amounts(&vehicle.cube_data);
        let cubes = super::entities::robot_cubes::ActiveModel {
            id: sea_orm::ActiveValue::NotSet,
            cube_data: Set(base64::prelude::BASE64_STANDARD.encode(&vehicle.cube_data)),
            colour_data: Set(base64::prelude::BASE64_STANDARD.encode(&vehicle.colour_data)),
            cube_amounts: Set(cube_amounts),
        }.insert(&transaction).await?;

        let now = chrono::Utc::now();
        let _meta = super::entities::robot_metadata::ActiveModel {
            id: Set(cubes.id),
            name: Set(vehicle.name),
            description: Set(vehicle.description),
            thumbnail: Set("REPLACE ME".to_string()),
            added_by: Set(vehicle.added_by),
            added_by_display_name: Set(vehicle.added_by_display_name),
            added_date: Set(now.format("%Y-%m-%dT%H:%M:%S").to_string()),
            expiry_date: Set((now + chrono::Duration::days(365 * 2)).format("%Y-%m-%dT%H:%M:%S").to_string()),
            cpu: Set(vehicle.cpu),
            total_robot_ranking: Set(vehicle.total_robot_ranking as i32),
            rent_count: Set(0),
            buy_count: Set(0),
            buyable: Set(1),
            featured: Set(0),
            combat_rating: Set(3.0),
            cosmetic_rating: Set(3.0),
        }.insert(&transaction).await?;
        super::entities::robot_metadata::ActiveModel {
            id: Set(cubes.id),
            thumbnail: Set(format!("{}/roboshop/Live/{}", self.cdn, cubes.id)),
            ..Default::default()
        }.update(&transaction).await?;
        transaction.commit().await?;

        let result = crate::VehicleThumbnailInfo {
            id: cubes.id as i32,
            thumbnail: vehicle.thumbnail,
            needs_upload: true,
        };

        Ok(result)
    }

    async fn rate_vehicle(&self, id: i32, combat: i32, cosmetic: i32) -> Result<(), Box<dyn std::error::Error>> {
        if self.is_readonly {
            return Ok(());
        }
        // TODO this should probably be a transaction
        if let Some(meta) = super::entities::robot_metadata::Entity::find_by_id(id as u32).one(&self.orm).await? {
            let total_ratings = (meta.buy_count + meta.rent_count) as f64; // idk why/how these are different
            let next_combat_rating = meta.combat_rating + (((combat as f64) - meta.combat_rating) / total_ratings);
            let next_cosmetic_rating = meta.cosmetic_rating + (((cosmetic as f64) - meta.cosmetic_rating) / total_ratings);
            super::entities::robot_metadata::ActiveModel {
                id: sea_orm::ActiveValue::Set(id as u32),
                cosmetic_rating: sea_orm::ActiveValue::Set(next_cosmetic_rating),
                combat_rating: sea_orm::ActiveValue::Set(next_combat_rating),
                ..Default::default()
            }.update(&self.orm).await?;
        }
        Ok(())
    }

    async fn purchase(&self, id: i32) -> Result<(), Box<dyn std::error::Error>> {
        if self.is_readonly {
            return Ok(());
        }
        super::entities::robot_metadata::Entity::update_many()
            .col_expr(super::entities::robot_metadata::Column::BuyCount, super::entities::robot_metadata::Column::BuyCount.into_expr().add(1))
            .filter(super::entities::robot_metadata::Column::Id.eq(id))
            .exec(&self.orm).await?;
        Ok(())
    }

    async fn update_vehicle(&self, id: i32, cube_data: Option<Vec<u8>>, colour_data: Option<Vec<u8>>) -> Result<(), Box<dyn std::error::Error>> {
        if self.is_readonly {
            //return Ok(()); // this soft-locks the client into an infinite reload cycle
            return Err("Unsupported: cannot update factory in read-only mode".into()); // this works though
        }
        // TODO this should probably be a transaction
        if let Some(cubes) = super::entities::robot_cubes::Entity::find_by_id(id as u32).one(&self.orm).await? {
            let mut to_update = cubes.into_active_model();
            if let Some(cube_data) = cube_data {
                to_update.cube_data = Set(base64::prelude::BASE64_STANDARD.encode(&cube_data));
                to_update.cube_amounts = Set(self.calculate_cube_amounts(&cube_data));
            }
            if let Some(colour_data) = colour_data {
                to_update.colour_data = Set(base64::prelude::BASE64_STANDARD.encode(&colour_data));
            }
            to_update.update(&self.orm).await?;
        }
        Ok(())
    }

    async fn remove_vehicle(&self, id: i32, _user_id: i32) -> Result<(), Box<dyn std::error::Error>> {
        if self.is_readonly {
            return Ok(());
        }
        super::entities::robot_metadata::ActiveModel {
            id: sea_orm::ActiveValue::Set(id as u32),
            buyable: sea_orm::ActiveValue::Set(0),
            ..Default::default()
        }.update(&self.orm).await?;
        Ok(())
    }

    async fn set_featured(&self, id: i32, is_featured: bool) -> Result<(), Box<dyn std::error::Error>> {
        if self.is_readonly {
            return Ok(());
        }
        super::entities::robot_metadata::ActiveModel {
            id: sea_orm::ActiveValue::Set(id as u32),
            featured: sea_orm::ActiveValue::Set(is_featured as i32),
            ..Default::default()
        }.update(&self.orm).await?;
        Ok(())
    }
}
