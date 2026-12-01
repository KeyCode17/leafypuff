use chrono::{DateTime, Utc};
use data_encoding::BASE64;
use reqwest::Client;
use sea_orm::ActiveValue;
use serde_json::{Value, json};
use uuid::Uuid;

use super::http_client;
use super::http_error::{reached, refused};
use crate::domain::{CoreError, EntryId, OutboundEntry, SyncOutcome};

use super::entity::entries;
use super::sync_outbox::{Carried, InboundPhoto, InboundSticker, SyncOutbox};

const PULL_PATH: &str = "/v1/sync/pull";
const PUSH_PATH: &str = "/v1/sync/push";
const ERR_UNREACHABLE: &str = "The sync service could not be reached";
const ERR_REFUSED: &str = "The sync service refused the exchange";
const ERR_SHAPE: &str = "The sync response is not the expected shape";

pub struct SyncClient {
    client: Client,
    base_url: String,
    access_token: String,
}

impl SyncClient {
    pub fn new(base_url: String, access_token: String, device_id: &str) -> Result<Self, CoreError> {
        Ok(Self {
            client: http_client::for_device(device_id, ERR_UNREACHABLE)?,
            base_url,
            access_token,
        })
    }

    pub async fn exchange(&self, outbox: &SyncOutbox) -> Result<SyncOutcome, CoreError> {
        let device_id = outbox.device_id().await?;
        let pending = outbox.pending().await?;
        let pushed = u32::try_from(pending.len()).unwrap_or(u32::MAX);

        if !pending.is_empty() {
            let ids: Vec<EntryId> = pending.iter().map(|row| row.id).collect();
            self.push(&device_id, &pending).await?;
            outbox.mark_synced(&ids).await?;
        }

        let cursor = outbox.cursor().await?;
        let (records, advanced) = self.pull(&device_id, cursor).await?;
        let pulled = u32::try_from(records.len()).unwrap_or(u32::MAX);
        for record in records {
            match record {
                Inbound::Live(record, carried) => outbox.accept(*record, &carried).await?,
                Inbound::Gone(id) => outbox.forget_entry(&id).await?,
            }
        }
        outbox.advance(advanced).await?;

        Ok(SyncOutcome {
            pushed,
            pulled,
            cursor: advanced,
        })
    }

    async fn push(&self, device_id: &str, pending: &[OutboundEntry]) -> Result<(), CoreError> {
        let records: Vec<Value> = pending
            .iter()
            .map(|row| record(row, device_id))
            .collect::<Result<Vec<Value>, CoreError>>()?;
        let response = self
            .client
            .post(format!("{}{PUSH_PATH}", self.base_url))
            .bearer_auth(&self.access_token)
            .header("x-device-id", device_id)
            .header("idempotency-key", Uuid::new_v4().hyphenated().to_string())
            .json(&json!({ "records": records }))
            .send()
            .await
            .map_err(|error| reached(&error, ERR_UNREACHABLE))?;
        if !response.status().is_success() {
            return Err(refused(response.status(), ERR_REFUSED));
        }
        Ok(())
    }

    async fn pull(&self, device_id: &str, cursor: i64) -> Result<(Vec<Inbound>, i64), CoreError> {
        let response = self
            .client
            .get(format!("{}{PULL_PATH}?cursor={cursor}", self.base_url))
            .bearer_auth(&self.access_token)
            .header("x-device-id", device_id)
            .send()
            .await
            .map_err(|error| reached(&error, ERR_UNREACHABLE))?;
        if !response.status().is_success() {
            return Err(refused(response.status(), ERR_REFUSED));
        }
        let body: Value = response
            .json()
            .await
            .map_err(|_| CoreError::Unreadable(ERR_SHAPE.to_owned()))?;

        let advanced = body["data"]["cursor"]
            .as_i64()
            .ok_or_else(|| CoreError::Unreadable(ERR_SHAPE.to_owned()))?;
        let rows = body["data"]["records"]
            .as_array()
            .ok_or_else(|| CoreError::Unreadable(ERR_SHAPE.to_owned()))?;
        let accepted = rows
            .iter()
            .map(inbound)
            .collect::<Result<Vec<Inbound>, CoreError>>()?;
        Ok((accepted, advanced))
    }
}

fn inbound_framing(photo: &Value) -> Option<crate::domain::crop::Framing> {
    Some(crate::domain::crop::Framing {
        x: photo["crop_x"].as_f64()?,
        y: photo["crop_y"].as_f64()?,
        width: photo["crop_width"].as_f64()?,
    })
}

fn inbound_placement(photo: &Value) -> Option<[f64; 4]> {
    Some([
        photo["place_x"].as_f64()?,
        photo["place_y"].as_f64()?,
        photo["place_size"].as_f64()?,
        photo["place_rotation"].as_f64()?,
    ])
}

fn inbound_placed_crop(photo: &Value) -> Option<[f64; 4]> {
    Some([
        photo["place_crop_x"].as_f64()?,
        photo["place_crop_y"].as_f64()?,
        photo["place_crop_width"].as_f64()?,
        photo["place_ratio"].as_f64()?,
    ])
}

fn record(row: &OutboundEntry, device_id: &str) -> Result<Value, CoreError> {
    let mut wire = json!({
        "id": row.id.0,
        "date": row.date,
        "mood": row.mood,
        "character": row.character.as_deref().unwrap_or("bunny"),
        "tags": row.tags,
        "sticker_placements": row.sticker_placements,
        "photo_refs": row.photo_refs,
        "weather": row.weather,
        "location": row.location,
        "device_updated_at_ms": row.device_updated_at_ms,
        "deleted_at_ms": row.deleted_at_ms,
        "title": envelope(&row.title_ciphertext, &row.title_nonce, row.device_updated_at_ms, device_id),
        "body": envelope(&row.body_ciphertext, &row.body_nonce, row.device_updated_at_ms, device_id),
    });
    if let Some(sealed) = &row.letterings {
        wire["letterings"] = envelope(
            &sealed.ciphertext,
            &sealed.nonce,
            sealed.updated_at_ms,
            device_id,
        );
    }
    Ok(wire)
}

fn envelope(ciphertext: &[u8], nonce: &[u8], at_ms: i64, device_id: &str) -> Value {
    json!({
        "ciphertext": BASE64.encode(ciphertext),
        "nonce": BASE64.encode(nonce),
        "updated_at_ms": at_ms,
        "device_id": device_id,
    })
}

pub enum Inbound {
    Live(Box<entries::ActiveModel>, Carried),
    Gone(String),
}

fn inbound(row: &Value) -> Result<Inbound, CoreError> {
    let shape = || CoreError::Unreadable(ERR_SHAPE.to_owned());
    if row["deleted_at_ms"].as_i64().is_some() {
        return Ok(Inbound::Gone(
            row["id"].as_str().ok_or_else(shape)?.to_owned(),
        ));
    }
    let updated_at_ms = row["title"]["updated_at_ms"].as_i64().ok_or_else(shape)?;
    let updated_at = DateTime::<Utc>::from_timestamp_millis(updated_at_ms)
        .ok_or_else(shape)?
        .to_rfc3339();

    let entry_id = row["id"].as_str().ok_or_else(shape)?.to_owned();
    let carried = Carried {
        photos: inbound_photos(&row["photo_refs"], &entry_id)?,
        stickers: inbound_stickers(&row["sticker_placements"])?,
        tags: inbound_tags(&row["tags"])?,
        entry_id: entry_id.clone(),
        letterings: row["letterings"].is_object(),
        character: row.get("character").is_some(),
    };
    let headers = inbound_letterings(&row["letterings"])?;

    Ok(Inbound::Live(
        Box::new(entries::ActiveModel {
            id: ActiveValue::Set(entry_id),
            date: ActiveValue::Set(row["date"].as_str().ok_or_else(shape)?.to_owned()),
            mood: ActiveValue::Set(row["mood"].as_str().ok_or_else(shape)?.to_owned()),
            character: match row.get("character") {
                Some(value) => ActiveValue::Set(value.as_str().map(str::to_owned)),
                None => ActiveValue::NotSet,
            },
            title: ActiveValue::Set(bytes(&row["title"]["ciphertext"])?),
            title_nonce: ActiveValue::Set(Some(bytes(&row["title"]["nonce"])?)),
            body: ActiveValue::Set(bytes(&row["body"]["ciphertext"])?),
            body_nonce: ActiveValue::Set(Some(bytes(&row["body"]["nonce"])?)),
            revision: ActiveValue::Set(0),
            weather: ActiveValue::Set(row["weather"].as_str().map(str::to_owned)),
            location: ActiveValue::Set(row["location"].as_str().map(str::to_owned)),
            created_at: ActiveValue::Set(updated_at.clone()),
            updated_at: ActiveValue::Set(updated_at.clone()),
            synced_at: ActiveValue::Set(Some(updated_at)),
            deleted_at: ActiveValue::Set(None),
            letterings: headers.as_ref().map_or(ActiveValue::NotSet, |held| {
                ActiveValue::Set(Some(held.ciphertext.clone()))
            }),
            letterings_nonce: headers.as_ref().map_or(ActiveValue::NotSet, |held| {
                ActiveValue::Set(Some(held.nonce.clone()))
            }),
            letterings_updated_at: headers.map_or(ActiveValue::NotSet, |held| {
                ActiveValue::Set(Some(held.updated_at))
            }),
        }),
        carried,
    ))
}

struct InboundHeaders {
    ciphertext: Vec<u8>,
    nonce: Vec<u8>,
    updated_at: String,
}

fn inbound_letterings(value: &Value) -> Result<Option<InboundHeaders>, CoreError> {
    let shape = || CoreError::Unreadable(ERR_SHAPE.to_owned());
    if !value.is_object() {
        return Ok(None);
    }
    let at_ms = value["updated_at_ms"].as_i64().ok_or_else(shape)?;
    let at = DateTime::<Utc>::from_timestamp_millis(at_ms)
        .ok_or_else(shape)?
        .to_rfc3339();
    Ok(Some(InboundHeaders {
        ciphertext: bytes(&value["ciphertext"])?,
        nonce: bytes(&value["nonce"])?,
        updated_at: at,
    }))
}

fn inbound_photos(value: &Value, entry_id: &str) -> Result<Vec<InboundPhoto>, CoreError> {
    let shape = || CoreError::Unreadable(ERR_SHAPE.to_owned());
    let Some(encoded) = value.as_str() else {
        return Ok(Vec::new());
    };
    let parsed: Value = serde_json::from_str(encoded).map_err(|_| shape())?;
    parsed
        .as_array()
        .ok_or_else(shape)?
        .iter()
        .map(|photo| {
            Ok(InboundPhoto {
                id: photo["id"].as_str().ok_or_else(shape)?.to_owned(),
                entry_id: entry_id.to_owned(),
                path: String::new(),
                ordinal: i32::try_from(photo["ordinal"].as_i64().ok_or_else(shape)?)
                    .map_err(|_| shape())?,
                framing: inbound_framing(photo),
                placement: inbound_placement(photo),
                placed_crop: inbound_placed_crop(photo),
            })
        })
        .collect()
}

fn inbound_tags(value: &Value) -> Result<Vec<String>, CoreError> {
    let shape = || CoreError::Unreadable(ERR_SHAPE.to_owned());
    let Some(tags) = value.as_array() else {
        return Ok(Vec::new());
    };
    tags.iter()
        .map(|tag| tag.as_str().map(str::to_owned).ok_or_else(shape))
        .collect()
}

fn inbound_stickers(value: &Value) -> Result<Vec<InboundSticker>, CoreError> {
    let shape = || CoreError::Unreadable(ERR_SHAPE.to_owned());
    let Some(encoded) = value.as_str() else {
        return Ok(Vec::new());
    };
    let parsed: Value = serde_json::from_str(encoded).map_err(|_| shape())?;
    parsed
        .as_array()
        .ok_or_else(shape)?
        .iter()
        .map(|sticker| {
            Ok(InboundSticker {
                key: sticker["key"].as_str().ok_or_else(shape)?.to_owned(),
                kind: sticker["kind"].as_str().ok_or_else(shape)?.to_owned(),
                x: number(&sticker["x"])?,
                y: number(&sticker["y"])?,
                size: number(&sticker["size"])?,
                rotation: number(&sticker["rotation"])?,
            })
        })
        .collect()
}

fn number(value: &Value) -> Result<f32, CoreError> {
    value
        .as_f64()
        .map(|held| held as f32)
        .ok_or_else(|| CoreError::Unreadable(ERR_SHAPE.to_owned()))
}

fn bytes(value: &Value) -> Result<Vec<u8>, CoreError> {
    let encoded = value
        .as_str()
        .ok_or_else(|| CoreError::Unreadable(ERR_SHAPE.to_owned()))?;
    BASE64
        .decode(encoded.as_bytes())
        .map_err(|_| CoreError::Unreadable(ERR_SHAPE.to_owned()))
}

#[cfg(test)]
#[allow(clippy::expect_used)]
mod tests {
    use super::{Inbound, inbound, inbound_stickers, inbound_tags, record};
    use crate::domain::{EntryId, OutboundEntry, SealedEnvelope};
    use crate::infrastructure::entity::{photos, stickers};
    use crate::infrastructure::sync_outbox::{photo_refs, sticker_placements};

    fn live(
        row: &serde_json::Value,
    ) -> (
        crate::infrastructure::entity::entries::ActiveModel,
        crate::infrastructure::sync_outbox::Carried,
    ) {
        let found = match inbound(row).expect("it reads") {
            Inbound::Live(model, carried) => Some((*model, carried)),
            Inbound::Gone(_) => None,
        };
        found.expect("a live row")
    }

    fn outbound(letterings: Option<SealedEnvelope>) -> OutboundEntry {
        OutboundEntry {
            id: EntryId::new(),
            date: "2026-09-01".to_owned(),
            mood: "calm".to_owned(),
            character: None,
            tags: Vec::new(),
            sticker_placements: "[]".to_owned(),
            photo_refs: "[]".to_owned(),
            weather: None,
            location: None,
            device_updated_at_ms: 5_000,
            deleted_at_ms: None,
            title_ciphertext: vec![1],
            title_nonce: vec![2],
            body_ciphertext: vec![3],
            body_nonce: vec![4],
            letterings,
            updated_at: chrono::Utc::now(),
        }
    }

    #[test]
    fn an_entry_with_headers_pushes_a_letterings_envelope() {
        let sealed = SealedEnvelope {
            ciphertext: vec![9, 9],
            nonce: vec![8; 24],
            updated_at_ms: 3_000,
        };

        let wire = record(&outbound(Some(sealed)), "device-a").expect("it writes");

        assert_eq!(wire["letterings"]["updated_at_ms"], 3_000);
        assert_eq!(wire["letterings"]["device_id"], "device-a");
        assert_eq!(wire["title"]["updated_at_ms"], 5_000);
    }

    #[test]
    fn an_entry_pushes_its_character() {
        let cat = OutboundEntry {
            character: Some("cat".to_owned()),
            ..outbound(None)
        };

        assert_eq!(
            record(&cat, "device-a").expect("it writes")["character"],
            "cat"
        );
        assert_eq!(
            record(&outbound(None), "device-a").expect("it writes")["character"],
            "bunny"
        );
    }

    fn pulled(character: Option<serde_json::Value>) -> serde_json::Value {
        let mut row = serde_json::json!({
            "id": "3f2a91c0-0000-4000-8000-0000000000ee",
            "date": "2026-09-01",
            "mood": "calm",
            "tags": [],
            "sticker_placements": "[]",
            "photo_refs": "[]",
            "weather": null,
            "location": null,
            "deleted_at_ms": null,
            "title": {"ciphertext": "AQ==", "nonce": "Ag==", "updated_at_ms": 5_000, "device_id": "d"},
            "body": {"ciphertext": "Aw==", "nonce": "BA==", "updated_at_ms": 5_000, "device_id": "d"}
        });
        if let Some(value) = character {
            row["character"] = value;
        }
        row
    }

    #[test]
    fn a_pulled_row_without_character_is_a_bunny() {
        let (missing, missing_carried) = live(&pulled(None));
        let (null, null_carried) = live(&pulled(Some(serde_json::Value::Null)));

        assert!(missing.character.is_not_set());
        assert!(!missing_carried.character);
        assert_eq!(null.character, sea_orm::ActiveValue::Set(None));
        assert!(null_carried.character);
    }

    #[test]
    fn a_pulled_turtle_is_stored_as_turtle() {
        let (model, _) = live(&pulled(Some(serde_json::json!("turtle"))));

        assert_eq!(
            model.character,
            sea_orm::ActiveValue::Set(Some("turtle".to_owned()))
        );
    }

    #[test]
    fn an_entry_without_headers_pushes_no_letterings_key() {
        let wire = record(&outbound(None), "device-a").expect("it writes");

        assert!(wire.get("letterings").is_none());
    }

    #[test]
    fn a_pull_carries_the_headers_own_timestamp() {
        let row = serde_json::json!({
            "id": "3f2a91c0-0000-4000-8000-0000000000cc",
            "date": "2026-09-01",
            "mood": "calm",
            "tags": [],
            "sticker_placements": "[]",
            "photo_refs": "[]",
            "weather": null,
            "location": null,
            "deleted_at_ms": null,
            "title": {"ciphertext": "AQ==", "nonce": "Ag==", "updated_at_ms": 5_000, "device_id": "d"},
            "body": {"ciphertext": "Aw==", "nonce": "BA==", "updated_at_ms": 5_000, "device_id": "d"},
            "letterings": {"ciphertext": "CQk=", "nonce": "CA==", "updated_at_ms": 3_000, "device_id": "d"}
        });

        let (model, _) = live(&row);

        let at = chrono::DateTime::<chrono::Utc>::from_timestamp_millis(3_000)
            .expect("a real time")
            .to_rfc3339();
        assert_eq!(
            model.letterings_updated_at,
            sea_orm::ActiveValue::Set(Some(at))
        );
        assert_eq!(
            model.letterings,
            sea_orm::ActiveValue::Set(Some(vec![9, 9]))
        );
    }

    #[test]
    fn a_pull_without_letterings_leaves_the_columns_unset() {
        let row = serde_json::json!({
            "id": "3f2a91c0-0000-4000-8000-0000000000dd",
            "date": "2026-09-01",
            "mood": "calm",
            "tags": [],
            "sticker_placements": "[]",
            "photo_refs": "[]",
            "weather": null,
            "location": null,
            "deleted_at_ms": null,
            "title": {"ciphertext": "AQ==", "nonce": "Ag==", "updated_at_ms": 5_000, "device_id": "d"},
            "body": {"ciphertext": "Aw==", "nonce": "BA==", "updated_at_ms": 5_000, "device_id": "d"}
        });

        let (model, carried) = live(&row);

        assert!(model.letterings.is_not_set());
        assert!(!carried.letterings);
    }

    fn sticker(key: &str, kind: &str) -> stickers::Model {
        stickers::Model {
            id: key.to_owned(),
            entry_id: "e1".to_owned(),
            kind: kind.to_owned(),
            x: 0.25,
            y: 0.5,
            size: 64.0,
            rotation: 90.0,
        }
    }

    #[test]
    fn a_placed_sticker_survives_the_wire_unchanged() {
        let written = sticker_placements(&[sticker("heart-0", "Heart")]).expect("it writes");

        let read = inbound_stickers(&serde_json::Value::String(written)).expect("it reads");

        assert_eq!(read.len(), 1);
        assert_eq!(read[0].key, "heart-0");
        assert_eq!(read[0].kind, "Heart");
        assert!((read[0].x - 0.25).abs() < f32::EPSILON);
        assert!((read[0].y - 0.5).abs() < f32::EPSILON);
        assert!((read[0].size - 64.0).abs() < f32::EPSILON);
        assert!((read[0].rotation - 90.0).abs() < f32::EPSILON);
    }

    #[test]
    fn an_entry_with_no_stickers_writes_and_reads_an_empty_list() {
        let written = sticker_placements(&[]).expect("it writes");

        assert_eq!(written, "[]");
        assert!(
            inbound_stickers(&serde_json::Value::String(written))
                .expect("it reads")
                .is_empty()
        );
    }

    #[test]
    fn a_placement_without_a_crop_still_crosses() {
        let row = photos::Model {
            id: "3f2a91c0-0000-4000-8000-0000000000bb".to_owned(),
            entry_id: "e1".to_owned(),
            path: String::new(),
            ordinal: 1,
            taken_at: None,
            crop_x: None,
            crop_y: None,
            crop_width: None,
            place_x: Some(0.1),
            place_y: Some(0.2),
            place_size: Some(120.0),
            place_rotation: Some(0.0),
            place_crop_x: None,
            place_crop_y: None,
            place_crop_width: None,
            place_ratio: None,
        };

        let written = photo_refs(&[row]).expect("it writes");
        let read =
            super::inbound_photos(&serde_json::Value::String(written), "e1").expect("it reads");

        assert!(read[0].placement.is_some());
        assert!(read[0].placed_crop.is_none());
    }

    #[test]
    fn a_photo_reference_survives_the_wire_unchanged() {
        let row = photos::Model {
            id: "3f2a91c0-0000-4000-8000-0000000000aa".to_owned(),
            entry_id: "e1".to_owned(),
            path: "/somewhere/on/the/first/device".to_owned(),
            ordinal: 0,
            taken_at: None,
            crop_x: Some(0.25),
            crop_y: Some(0.1),
            crop_width: Some(0.5),
            place_x: Some(0.3),
            place_y: Some(0.4),
            place_size: Some(160.0),
            place_rotation: Some(8.0),
            place_crop_x: Some(0.15),
            place_crop_y: Some(0.05),
            place_crop_width: Some(0.7),
            place_ratio: Some(1.25),
        };

        let written = photo_refs(&[row]).expect("it writes");
        let read =
            super::inbound_photos(&serde_json::Value::String(written), "e1").expect("it reads");

        assert_eq!(read.len(), 1);
        assert_eq!(read[0].id, "3f2a91c0-0000-4000-8000-0000000000aa");
        let carried = read[0]
            .framing
            .expect("the framing crosses with the reference");
        assert!((carried.x - 0.25).abs() < f64::EPSILON);
        assert!((carried.width - 0.5).abs() < f64::EPSILON);
        let placed = read[0].placement.expect("the placement crosses too");
        assert!((placed[0] - 0.3).abs() < f64::EPSILON);
        assert!((placed[3] - 8.0).abs() < f64::EPSILON);
        let cropped = read[0].placed_crop.expect("the placed crop crosses too");
        assert!((cropped[0] - 0.15).abs() < f64::EPSILON);
        assert!((cropped[2] - 0.7).abs() < f64::EPSILON);
        assert!((cropped[3] - 1.25).abs() < f64::EPSILON);
        assert_eq!(read[0].ordinal, 0);
        assert!(read[0].path.is_empty());
    }

    #[test]
    fn a_sticker_the_device_could_not_write_is_refused_rather_than_shipped() {
        let mut broken = sticker("heart-0", "Heart");
        broken.rotation = f32::NAN;

        assert!(sticker_placements(&[broken]).is_err());
    }

    #[test]
    fn a_record_with_no_tag_list_reads_as_no_tags() {
        assert!(
            inbound_tags(&serde_json::Value::Null)
                .expect("it reads")
                .is_empty()
        );
    }

    #[test]
    fn tags_come_back_as_written() {
        let read = inbound_tags(&serde_json::json!(["#rain", "#home"])).expect("it reads");

        assert_eq!(read, vec!["#rain".to_owned(), "#home".to_owned()]);
    }
}
