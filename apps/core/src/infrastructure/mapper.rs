use chrono::{DateTime, NaiveDate, Utc};
use sea_orm::{ActiveValue, Set};

use crate::domain::crypto::{FIELD_BODY, FIELD_LETTERINGS, FIELD_TITLE};
use crate::domain::error::{ERR_DATE_UNREADABLE, ERR_TEXT_UNREADABLE, ERR_TIMESTAMP_UNREADABLE};
use crate::domain::{
    Character, CoreError, Entry, EntryId, FieldSealer, ForeignSticker, LetteringItem, Location,
    Mood, PhotoRef, PlacedSticker, Sticker, Weather, decode_letterings, encode_letterings,
};

use super::entity::{entries, photos, stickers, tags};

const ISO_DATE: &str = "%Y-%m-%d";

fn read_date(raw: &str) -> Result<NaiveDate, CoreError> {
    NaiveDate::parse_from_str(raw, ISO_DATE)
        .map_err(|_| CoreError::Storage(format!("{ERR_DATE_UNREADABLE}: {raw}")))
}

fn read_timestamp(raw: &str) -> Result<DateTime<Utc>, CoreError> {
    DateTime::parse_from_rfc3339(raw)
        .map(|stamped| stamped.with_timezone(&Utc))
        .map_err(|_| CoreError::Storage(format!("{ERR_TIMESTAMP_UNREADABLE}: {raw}")))
}

fn read_field(
    sealer: &(dyn FieldSealer + Send + Sync),
    entry_id: EntryId,
    field_name: &str,
    updated_at_ms: i64,
    ciphertext: Vec<u8>,
    nonce: Option<Vec<u8>>,
) -> Result<String, CoreError> {
    let nonce = nonce.ok_or_else(|| CoreError::Storage(ERR_TEXT_UNREADABLE.to_owned()))?;
    sealer.open_field(entry_id, field_name, updated_at_ms, &ciphertext, &nonce)
}

fn read_letterings(
    sealer: &(dyn FieldSealer + Send + Sync),
    entry_id: EntryId,
    entry: &entries::Model,
) -> Result<(Vec<LetteringItem>, Option<DateTime<Utc>>), CoreError> {
    let (Some(ciphertext), Some(raw_at)) = (&entry.letterings, &entry.letterings_updated_at) else {
        return Ok((Vec::new(), None));
    };
    let updated_at = read_timestamp(raw_at)?;
    let plain = read_field(
        sealer,
        entry_id,
        FIELD_LETTERINGS,
        updated_at.timestamp_millis(),
        ciphertext.clone(),
        entry.letterings_nonce.clone(),
    )?;
    Ok((decode_letterings(&plain)?, Some(updated_at)))
}

impl TryFrom<photos::Model> for PhotoRef {
    type Error = CoreError;

    fn try_from(row: photos::Model) -> Result<Self, Self::Error> {
        let taken_at = match row.taken_at {
            None => None,
            Some(ref raw) => Some(read_timestamp(raw)?),
        };
        Ok(Self {
            id: row.id,
            path: row.path,
            ordinal: row.ordinal,
            taken_at,
        })
    }
}

pub fn assemble(
    entry: entries::Model,
    photo_rows: Vec<photos::Model>,
    sticker_rows: Vec<stickers::Model>,
    tag_rows: Vec<tags::Model>,
    sealer: &(dyn FieldSealer + Send + Sync),
) -> Result<Entry, CoreError> {
    let weather = match entry.weather {
        None => None,
        Some(ref raw) => Some(Weather::parse(raw)?),
    };
    let location = match entry.location {
        None => None,
        Some(ref raw) => Some(Location::parse(raw)?),
    };
    let (stickers, foreign_stickers) = split_stickers(sticker_rows);
    let mut photos = photo_rows
        .into_iter()
        .map(PhotoRef::try_from)
        .collect::<Result<Vec<PhotoRef>, CoreError>>()?;
    photos.sort_by_key(|photo| photo.ordinal);

    let id = EntryId::parse(&entry.id)?;
    let updated_at = read_timestamp(&entry.updated_at)?;
    let updated_at_ms = updated_at.timestamp_millis();
    let (letterings, letterings_updated_at) = read_letterings(sealer, id, &entry)?;

    Ok(Entry {
        id,
        date: read_date(&entry.date)?,
        mood: Mood::parse(&entry.mood)?,
        character: Character::read(entry.character.as_deref()),
        foreign_character: entry
            .character
            .clone()
            .filter(|raw| Character::parse(raw).is_err()),
        title: read_field(
            sealer,
            id,
            FIELD_TITLE,
            updated_at_ms,
            entry.title,
            entry.title_nonce,
        )?,
        body: read_field(
            sealer,
            id,
            FIELD_BODY,
            updated_at_ms,
            entry.body,
            entry.body_nonce,
        )?,
        tags: tag_rows.into_iter().map(|row| row.tag).collect(),
        weather,
        location,
        photos,
        stickers,
        foreign_stickers,
        letterings,
        letterings_updated_at,
        created_at: read_timestamp(&entry.created_at)?,
        updated_at,
    })
}

pub fn entry_row(
    entry: &Entry,
    sealer: &(dyn FieldSealer + Send + Sync),
) -> Result<entries::ActiveModel, CoreError> {
    let updated_at_ms = entry.updated_at.timestamp_millis();
    let title = sealer.seal_field(entry.id, FIELD_TITLE, updated_at_ms, &entry.title)?;
    let body = sealer.seal_field(entry.id, FIELD_BODY, updated_at_ms, &entry.body)?;
    let letterings = match entry.letterings_updated_at {
        None => None,
        Some(at) => Some((
            sealer.seal_field(
                entry.id,
                FIELD_LETTERINGS,
                at.timestamp_millis(),
                &encode_letterings(&entry.letterings)?,
            )?,
            at,
        )),
    };

    Ok(entries::ActiveModel {
        id: Set(entry.id.to_text()),
        date: Set(entry.date.format(ISO_DATE).to_string()),
        mood: Set(entry.mood.as_str().to_owned()),
        title: Set(title.ciphertext),
        title_nonce: Set(Some(title.nonce.to_vec())),
        body: Set(body.ciphertext),
        body_nonce: Set(Some(body.nonce.to_vec())),
        revision: Set(0),
        weather: Set(entry.weather.map(|value| value.as_str().to_owned())),
        location: Set(entry.location.map(|value| value.as_str().to_owned())),
        created_at: Set(entry.created_at.to_rfc3339()),
        updated_at: Set(entry.updated_at.to_rfc3339()),
        synced_at: Set(None),
        deleted_at: Set(None),
        letterings_nonce: Set(letterings.as_ref().map(|(sealed, _)| sealed.nonce.to_vec())),
        letterings_updated_at: Set(letterings.as_ref().map(|(_, at)| at.to_rfc3339())),
        letterings: Set(letterings.map(|(sealed, _)| sealed.ciphertext)),
        character: Set(Some(
            entry
                .foreign_character
                .clone()
                .unwrap_or_else(|| entry.character.as_str().to_owned()),
        )),
    })
}

pub fn photo_row(entry_id: &str, photo: &PhotoRef) -> photos::ActiveModel {
    photos::ActiveModel {
        id: Set(photo.id.clone()),
        entry_id: Set(entry_id.to_owned()),
        path: Set(photo.path.clone()),
        ordinal: Set(photo.ordinal),
        taken_at: Set(photo.taken_at.map(|at| at.to_rfc3339())),
        crop_x: ActiveValue::NotSet,
        crop_y: ActiveValue::NotSet,
        crop_width: ActiveValue::NotSet,
        place_x: ActiveValue::NotSet,
        place_y: ActiveValue::NotSet,
        place_size: ActiveValue::NotSet,
        place_rotation: ActiveValue::NotSet,
        place_crop_x: ActiveValue::NotSet,
        place_crop_y: ActiveValue::NotSet,
        place_crop_width: ActiveValue::NotSet,
        place_ratio: ActiveValue::NotSet,
    }
}

fn split_stickers(rows: Vec<stickers::Model>) -> (Vec<PlacedSticker>, Vec<ForeignSticker>) {
    let mut known = Vec::new();
    let mut foreign = Vec::new();
    for row in rows {
        match Sticker::parse(&row.kind) {
            Ok(sticker) => known.push(PlacedSticker::new(
                row.id,
                sticker,
                row.x,
                row.y,
                row.size,
                row.rotation,
            )),
            Err(_) => foreign.push(ForeignSticker {
                key: row.id,
                kind: row.kind,
                x: row.x,
                y: row.y,
                size: row.size,
                rotation: row.rotation,
            }),
        }
    }
    (known, foreign)
}

pub fn foreign_sticker_row(entry_id: &str, sticker: &ForeignSticker) -> stickers::ActiveModel {
    stickers::ActiveModel {
        id: Set(sticker.key.clone()),
        entry_id: Set(entry_id.to_owned()),
        kind: Set(sticker.kind.clone()),
        x: Set(sticker.x),
        y: Set(sticker.y),
        size: Set(sticker.size),
        rotation: Set(sticker.rotation),
    }
}

pub fn sticker_row(entry_id: &str, sticker: &PlacedSticker) -> stickers::ActiveModel {
    stickers::ActiveModel {
        id: Set(sticker.key.clone()),
        entry_id: Set(entry_id.to_owned()),
        kind: Set(sticker.sticker.as_str().to_owned()),
        x: Set(sticker.x),
        y: Set(sticker.y),
        size: Set(sticker.size),
        rotation: Set(sticker.rotation),
    }
}

pub fn tag_row(entry_id: &str, tag: &str) -> tags::ActiveModel {
    tags::ActiveModel {
        entry_id: Set(entry_id.to_owned()),
        tag: Set(tag.to_owned()),
    }
}
