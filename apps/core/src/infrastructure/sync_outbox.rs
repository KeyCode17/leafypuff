use chrono::Utc;
use sea_orm::sea_query::{Expr, OnConflict};
use sea_orm::{
    ActiveValue, ColumnTrait, DatabaseConnection, EntityTrait, QueryFilter, QueryOrder,
    QuerySelect, TransactionTrait,
};
use uuid::Uuid;

use crate::domain::error::ERR_TIMESTAMP_UNREADABLE;
use crate::domain::{CoreError, EntryId, OutboundEntry, SealedEnvelope};

use super::entity::{entries, photos, stickers, sync_state, tags};

const ERR_REFERENCES: &str = "Entry references could not be written";

const ONLY_ROW: i32 = 1;
const PUSH_BATCH: u64 = 100;

pub struct SyncOutbox {
    connection: DatabaseConnection,
}

impl SyncOutbox {
    pub const fn new(connection: DatabaseConnection) -> Self {
        Self { connection }
    }

    pub async fn device_id(&self) -> Result<String, CoreError> {
        if let Some(row) = sync_state::Entity::find_by_id(ONLY_ROW)
            .one(&self.connection)
            .await?
        {
            return Ok(row.device_id);
        }
        let minted = Uuid::new_v4().hyphenated().to_string();
        sync_state::Entity::insert(sync_state::ActiveModel {
            id: ActiveValue::Set(ONLY_ROW),
            device_id: ActiveValue::Set(minted.clone()),
            cursor: ActiveValue::Set(0),
            last_synced_at: ActiveValue::Set(None),
        })
        .exec(&self.connection)
        .await?;
        Ok(minted)
    }

    pub async fn cursor(&self) -> Result<i64, CoreError> {
        let row = sync_state::Entity::find_by_id(ONLY_ROW)
            .one(&self.connection)
            .await?;
        Ok(row.map_or(0, |held| held.cursor))
    }

    pub async fn advance(&self, cursor: i64) -> Result<(), CoreError> {
        sync_state::Entity::update_many()
            .col_expr(sync_state::Column::Cursor, cursor.into())
            .col_expr(
                sync_state::Column::LastSyncedAt,
                Utc::now().to_rfc3339().into(),
            )
            .filter(sync_state::Column::Id.eq(ONLY_ROW))
            .exec(&self.connection)
            .await?;
        Ok(())
    }

    pub async fn pending(&self) -> Result<Vec<OutboundEntry>, CoreError> {
        let rows =
            entries::Entity::find()
                .filter(entries::Column::SyncedAt.is_null().or(
                    Expr::col(entries::Column::UpdatedAt).gt(Expr::col(entries::Column::SyncedAt)),
                ))
                .limit(PUSH_BATCH)
                .all(&self.connection)
                .await?;

        let mut outbound = Vec::with_capacity(rows.len());
        for row in rows {
            let id = EntryId::parse(&row.id)?;
            let labels = tags::Entity::find()
                .filter(tags::Column::EntryId.eq(row.id.clone()))
                .all(&self.connection)
                .await?;
            let placed = stickers::Entity::find()
                .filter(stickers::Column::EntryId.eq(row.id.clone()))
                .all(&self.connection)
                .await?;
            let carried = photos::Entity::find()
                .filter(photos::Column::EntryId.eq(row.id.clone()))
                .order_by_asc(photos::Column::Ordinal)
                .all(&self.connection)
                .await?;
            outbound.push(OutboundEntry {
                id,
                date: row.date,
                mood: row.mood,
                character: row.character,
                tags: labels.into_iter().map(|tag| tag.tag).collect(),
                sticker_placements: sticker_placements(&placed)?,
                photo_refs: photo_refs(&carried)?,
                weather: row.weather,
                location: row.location,
                device_updated_at_ms: millis(&row.updated_at)?,
                deleted_at_ms: row.deleted_at.as_deref().map(millis).transpose()?,
                title_ciphertext: row.title,
                title_nonce: row.title_nonce.unwrap_or_default(),
                body_ciphertext: row.body,
                body_nonce: row.body_nonce.unwrap_or_default(),
                letterings: sealed_letterings(
                    row.letterings,
                    row.letterings_nonce,
                    row.letterings_updated_at.as_deref(),
                )?,
                updated_at: stamp(&row.updated_at)?,
            });
        }
        Ok(outbound)
    }

    pub async fn pending_photos(&self) -> Result<Vec<(String, String)>, CoreError> {
        let owed = self.pending().await?;
        let ids: Vec<String> = owed.iter().map(|row| row.id.to_text()).collect();
        if ids.is_empty() {
            return Ok(Vec::new());
        }
        let carried = photos::Entity::find()
            .filter(photos::Column::EntryId.is_in(ids))
            .all(&self.connection)
            .await?;
        Ok(carried
            .into_iter()
            .map(|photo| (photo.id, photo.entry_id))
            .collect())
    }

    pub async fn unfetched_photos(&self) -> Result<Vec<String>, CoreError> {
        let waiting = photos::Entity::find()
            .filter(photos::Column::Path.eq(String::new()))
            .all(&self.connection)
            .await?;
        Ok(waiting.into_iter().map(|photo| photo.id).collect())
    }

    pub async fn place_photo(
        &self,
        id: &str,
        x: f64,
        y: f64,
        size: f64,
        rotation: f64,
    ) -> Result<(), CoreError> {
        photos::Entity::update_many()
            .col_expr(photos::Column::PlaceX, x.into())
            .col_expr(photos::Column::PlaceY, y.into())
            .col_expr(photos::Column::PlaceSize, size.into())
            .col_expr(photos::Column::PlaceRotation, rotation.into())
            .filter(photos::Column::Id.eq(id.to_owned()))
            .exec(&self.connection)
            .await?;
        Ok(())
    }

    pub async fn frame_photo(
        &self,
        id: &str,
        framing: crate::domain::crop::Framing,
    ) -> Result<(), CoreError> {
        let held = framing.clamped();
        photos::Entity::update_many()
            .col_expr(photos::Column::CropX, held.x.into())
            .col_expr(photos::Column::CropY, held.y.into())
            .col_expr(photos::Column::CropWidth, held.width.into())
            .filter(photos::Column::Id.eq(id.to_owned()))
            .exec(&self.connection)
            .await?;
        Ok(())
    }

    pub async fn crop_placed_photo(
        &self,
        id: &str,
        x: f64,
        y: f64,
        width: f64,
        ratio: f64,
    ) -> Result<(), CoreError> {
        photos::Entity::update_many()
            .col_expr(photos::Column::PlaceCropX, x.into())
            .col_expr(photos::Column::PlaceCropY, y.into())
            .col_expr(photos::Column::PlaceCropWidth, width.into())
            .col_expr(photos::Column::PlaceRatio, ratio.into())
            .filter(photos::Column::Id.eq(id.to_owned()))
            .exec(&self.connection)
            .await?;
        Ok(())
    }

    pub async fn placed_crop_of(&self, id: &str) -> Result<Option<[f64; 4]>, CoreError> {
        let row = photos::Entity::find_by_id(id.to_owned())
            .one(&self.connection)
            .await?;
        Ok(row.and_then(|photo| {
            match (
                photo.place_crop_x,
                photo.place_crop_y,
                photo.place_crop_width,
                photo.place_ratio,
            ) {
                (Some(x), Some(y), Some(width), Some(ratio)) => Some([x, y, width, ratio]),
                _ => None,
            }
        }))
    }

    pub async fn placement_of(&self, id: &str) -> Result<Option<[f64; 4]>, CoreError> {
        let row = photos::Entity::find_by_id(id.to_owned())
            .one(&self.connection)
            .await?;
        Ok(row.and_then(|photo| {
            match (
                photo.place_x,
                photo.place_y,
                photo.place_size,
                photo.place_rotation,
            ) {
                (Some(x), Some(y), Some(size), Some(rotation)) => Some([x, y, size, rotation]),
                _ => None,
            }
        }))
    }

    pub async fn framing_of(
        &self,
        id: &str,
    ) -> Result<Option<crate::domain::crop::Framing>, CoreError> {
        let row = photos::Entity::find_by_id(id.to_owned())
            .one(&self.connection)
            .await?;
        Ok(row.and_then(
            |photo| match (photo.crop_x, photo.crop_y, photo.crop_width) {
                (Some(x), Some(y), Some(width)) => {
                    Some(crate::domain::crop::Framing { x, y, width })
                }
                _ => None,
            },
        ))
    }

    pub async fn forget_photo(&self, id: &str) -> Result<(), CoreError> {
        photos::Entity::delete_many()
            .filter(photos::Column::Id.eq(id.to_owned()))
            .exec(&self.connection)
            .await?;
        Ok(())
    }

    pub async fn record_photo_path(&self, id: &str, path: &str) -> Result<(), CoreError> {
        photos::Entity::update_many()
            .col_expr(photos::Column::Path, path.into())
            .filter(photos::Column::Id.eq(id.to_owned()))
            .exec(&self.connection)
            .await?;
        Ok(())
    }

    pub async fn mark_synced(&self, ids: &[EntryId]) -> Result<(), CoreError> {
        if ids.is_empty() {
            return Ok(());
        }
        let now = Utc::now().to_rfc3339();
        let named: Vec<String> = ids.iter().map(|id| id.to_text()).collect();
        entries::Entity::update_many()
            .col_expr(entries::Column::SyncedAt, now.into())
            .filter(entries::Column::Id.is_in(named.clone()))
            .exec(&self.connection)
            .await?;
        let gone = entries::Entity::find()
            .filter(entries::Column::Id.is_in(named))
            .filter(entries::Column::DeletedAt.is_not_null())
            .all(&self.connection)
            .await?;
        for row in gone {
            self.forget_entry(&row.id).await?;
        }
        Ok(())
    }

    pub async fn forget_entry(&self, id: &str) -> Result<(), CoreError> {
        let transaction = self.connection.begin().await?;
        tags::Entity::delete_many()
            .filter(tags::Column::EntryId.eq(id.to_owned()))
            .exec(&transaction)
            .await?;
        stickers::Entity::delete_many()
            .filter(stickers::Column::EntryId.eq(id.to_owned()))
            .exec(&transaction)
            .await?;
        photos::Entity::delete_many()
            .filter(photos::Column::EntryId.eq(id.to_owned()))
            .exec(&transaction)
            .await?;
        entries::Entity::delete_many()
            .filter(entries::Column::Id.eq(id.to_owned()))
            .exec(&transaction)
            .await?;
        transaction.commit().await?;
        Ok(())
    }

    pub async fn accept(
        &self,
        inbound: entries::ActiveModel,
        carried: &Carried,
    ) -> Result<(), CoreError> {
        let mut replaced = vec![
            entries::Column::Date,
            entries::Column::Mood,
            entries::Column::Title,
            entries::Column::TitleNonce,
            entries::Column::Body,
            entries::Column::BodyNonce,
            entries::Column::Weather,
            entries::Column::Location,
            entries::Column::UpdatedAt,
            entries::Column::SyncedAt,
        ];
        if carried.character {
            replaced.push(entries::Column::Character);
        }
        if carried.letterings {
            replaced.extend([
                entries::Column::Letterings,
                entries::Column::LetteringsNonce,
                entries::Column::LetteringsUpdatedAt,
            ]);
        }
        entries::Entity::insert(inbound)
            .on_conflict(
                OnConflict::column(entries::Column::Id)
                    .update_columns(replaced)
                    .to_owned(),
            )
            .exec(&self.connection)
            .await?;
        let entry_id = carried.entry_id.clone();
        tags::Entity::delete_many()
            .filter(tags::Column::EntryId.eq(entry_id.clone()))
            .exec(&self.connection)
            .await?;
        for tag in &carried.tags {
            tags::Entity::insert(tags::ActiveModel {
                entry_id: ActiveValue::Set(entry_id.clone()),
                tag: ActiveValue::Set(tag.clone()),
            })
            .on_conflict(
                OnConflict::columns([tags::Column::EntryId, tags::Column::Tag])
                    .do_nothing()
                    .to_owned(),
            )
            .exec(&self.connection)
            .await?;
        }

        stickers::Entity::delete_many()
            .filter(stickers::Column::EntryId.eq(entry_id.clone()))
            .exec(&self.connection)
            .await?;
        for sticker in &carried.stickers {
            stickers::Entity::insert(stickers::ActiveModel {
                id: ActiveValue::Set(sticker.key.clone()),
                entry_id: ActiveValue::Set(entry_id.clone()),
                kind: ActiveValue::Set(sticker.kind.clone()),
                x: ActiveValue::Set(sticker.x),
                y: ActiveValue::Set(sticker.y),
                size: ActiveValue::Set(sticker.size),
                rotation: ActiveValue::Set(sticker.rotation),
            })
            .exec(&self.connection)
            .await?;
        }

        for photo in &carried.photos {
            photos::Entity::insert(photos::ActiveModel {
                id: ActiveValue::Set(photo.id.clone()),
                entry_id: ActiveValue::Set(photo.entry_id.clone()),
                path: ActiveValue::Set(photo.path.clone()),
                ordinal: ActiveValue::Set(photo.ordinal),
                crop_x: ActiveValue::Set(photo.framing.map(|held| held.x)),
                crop_y: ActiveValue::Set(photo.framing.map(|held| held.y)),
                crop_width: ActiveValue::Set(photo.framing.map(|held| held.width)),
                place_x: ActiveValue::Set(photo.placement.map(|held| held[0])),
                place_y: ActiveValue::Set(photo.placement.map(|held| held[1])),
                place_size: ActiveValue::Set(photo.placement.map(|held| held[2])),
                place_rotation: ActiveValue::Set(photo.placement.map(|held| held[3])),
                place_crop_x: ActiveValue::Set(photo.placed_crop.map(|held| held[0])),
                place_crop_y: ActiveValue::Set(photo.placed_crop.map(|held| held[1])),
                place_crop_width: ActiveValue::Set(photo.placed_crop.map(|held| held[2])),
                place_ratio: ActiveValue::Set(photo.placed_crop.map(|held| held[3])),
                taken_at: ActiveValue::Set(None),
            })
            .on_conflict(
                OnConflict::column(photos::Column::Id)
                    .update_columns([
                        photos::Column::EntryId,
                        photos::Column::Ordinal,
                        photos::Column::CropX,
                        photos::Column::CropY,
                        photos::Column::CropWidth,
                        photos::Column::PlaceX,
                        photos::Column::PlaceY,
                        photos::Column::PlaceSize,
                        photos::Column::PlaceRotation,
                    ])
                    .to_owned(),
            )
            .exec(&self.connection)
            .await?;
        }
        Ok(())
    }
}

pub struct Carried {
    pub entry_id: String,
    pub tags: Vec<String>,
    pub stickers: Vec<InboundSticker>,
    pub photos: Vec<InboundPhoto>,
    pub letterings: bool,
    pub character: bool,
}

pub struct InboundSticker {
    pub key: String,
    pub kind: String,
    pub x: f32,
    pub y: f32,
    pub size: f32,
    pub rotation: f32,
}

pub struct InboundPhoto {
    pub id: String,
    pub entry_id: String,
    pub path: String,
    pub framing: Option<crate::domain::crop::Framing>,
    pub placement: Option<[f64; 4]>,
    pub placed_crop: Option<[f64; 4]>,
    pub ordinal: i32,
}

fn sealed_letterings(
    ciphertext: Option<Vec<u8>>,
    nonce: Option<Vec<u8>>,
    updated_at: Option<&str>,
) -> Result<Option<SealedEnvelope>, CoreError> {
    let (Some(ciphertext), Some(nonce), Some(updated_at)) = (ciphertext, nonce, updated_at) else {
        return Ok(None);
    };
    Ok(Some(SealedEnvelope {
        ciphertext,
        nonce,
        updated_at_ms: millis(updated_at)?,
    }))
}

pub(super) fn sticker_placements(placed: &[stickers::Model]) -> Result<String, CoreError> {
    let mut refs = String::from("[");
    for (position, sticker) in placed.iter().enumerate() {
        let sound = is_storage_safe(&sticker.id)
            && is_storage_safe(&sticker.kind)
            && [sticker.x, sticker.y, sticker.size, sticker.rotation]
                .iter()
                .all(|number| number.is_finite());
        if !sound {
            return Err(CoreError::Storage(format!(
                "{ERR_REFERENCES}: {}",
                sticker.id
            )));
        }
        if position > 0 {
            refs.push(',');
        }
        refs.push_str(&format!(
            "{{\"key\":\"{}\",\"kind\":\"{}\",\"x\":{},\"y\":{},\"size\":{},\"rotation\":{}}}",
            sticker.id, sticker.kind, sticker.x, sticker.y, sticker.size, sticker.rotation
        ));
    }
    refs.push(']');
    Ok(refs)
}

fn placement_json(photo: &photos::Model) -> String {
    let placed = match (
        photo.place_x,
        photo.place_y,
        photo.place_size,
        photo.place_rotation,
    ) {
        (Some(x), Some(y), Some(size), Some(rotation)) => format!(
            ",\"place_x\":{x},\"place_y\":{y},\"place_size\":{size},\"place_rotation\":{rotation}"
        ),
        _ => return String::new(),
    };
    match (
        photo.place_crop_x,
        photo.place_crop_y,
        photo.place_crop_width,
        photo.place_ratio,
    ) {
        (Some(x), Some(y), Some(width), Some(ratio)) => format!(
            "{placed},\"place_crop_x\":{x},\"place_crop_y\":{y},\"place_crop_width\":{width},\"place_ratio\":{ratio}"
        ),
        _ => placed,
    }
}

fn framing_json(photo: &photos::Model) -> String {
    match (photo.crop_x, photo.crop_y, photo.crop_width) {
        (Some(x), Some(y), Some(width)) => {
            format!(",\"crop_x\":{x},\"crop_y\":{y},\"crop_width\":{width}")
        }
        _ => String::new(),
    }
}

pub(super) fn photo_refs(carried: &[photos::Model]) -> Result<String, CoreError> {
    let mut refs = String::from("[");
    for (position, photo) in carried.iter().enumerate() {
        if !is_storage_safe(&photo.id) {
            return Err(CoreError::Storage(format!(
                "{ERR_REFERENCES}: {}",
                photo.id
            )));
        }
        if position > 0 {
            refs.push(',');
        }
        refs.push_str(&format!(
            "{{\"id\":\"{}\",\"ordinal\":{}{}{}}}",
            photo.id,
            photo.ordinal,
            framing_json(photo),
            placement_json(photo)
        ));
    }
    refs.push(']');
    Ok(refs)
}

fn is_storage_safe(id: &str) -> bool {
    !id.is_empty()
        && id
            .chars()
            .all(|letter| letter.is_ascii_alphanumeric() || letter == '-')
}

fn stamp(raw: &str) -> Result<chrono::DateTime<Utc>, CoreError> {
    chrono::DateTime::parse_from_rfc3339(raw)
        .map(|held| held.with_timezone(&Utc))
        .map_err(|_| CoreError::Storage(format!("{ERR_TIMESTAMP_UNREADABLE}: {raw}")))
}

fn millis(raw: &str) -> Result<i64, CoreError> {
    Ok(stamp(raw)?.timestamp_millis())
}
