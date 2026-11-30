use chrono::{DateTime, NaiveDate, Utc};

use crate::domain::error::{ERR_DATE_UNREADABLE, ERR_TIMESTAMP_UNREADABLE};
use serde_json::{Map, Value};

use crate::domain::error::ERR_LETTERINGS_UNREADABLE;
use crate::domain::{
    Character, CoreError, Entry, EntryId, ForeignSticker, LetteringItem, Location, Mood, PhotoRef,
    PlacedSticker, Sticker, StyleRun, TextLettering, Weather,
};

pub const ISO_DATE: &str = "%Y-%m-%d";

#[derive(Debug, Clone, PartialEq, uniffi::Record)]
pub struct FfiPhoto {
    pub id: String,
    pub path: String,
    pub ordinal: i32,
    pub taken_at: Option<String>,
}

#[derive(Debug, Clone, PartialEq, uniffi::Record)]
pub struct FfiForeignSticker {
    pub key: String,
    pub kind: String,
    pub x: f32,
    pub y: f32,
    pub size: f32,
    pub rotation: f32,
}

impl From<ForeignSticker> for FfiForeignSticker {
    fn from(held: ForeignSticker) -> Self {
        Self {
            key: held.key,
            kind: held.kind,
            x: held.x,
            y: held.y,
            size: held.size,
            rotation: held.rotation,
        }
    }
}

impl From<FfiForeignSticker> for ForeignSticker {
    fn from(held: FfiForeignSticker) -> Self {
        Self {
            key: held.key,
            kind: held.kind,
            x: held.x,
            y: held.y,
            size: held.size,
            rotation: held.rotation,
        }
    }
}

#[derive(Debug, Clone, PartialEq, uniffi::Record)]
pub struct FfiPlacedSticker {
    pub key: String,
    pub sticker: Sticker,
    pub x: f32,
    pub y: f32,
    pub size: f32,
    pub rotation: f32,
}

#[derive(Debug, Clone, PartialEq, uniffi::Record)]
pub struct FfiStyleRun {
    pub start: u32,
    pub end: u32,
    pub font: String,
    pub effect: String,
    pub color: u32,
    pub upper: bool,
    pub extra_json: String,
}

#[derive(Debug, Clone, PartialEq, uniffi::Record)]
pub struct FfiLettering {
    pub key: String,
    pub text: String,
    pub runs: Vec<FfiStyleRun>,
    pub frame: String,
    pub frame_color: u32,
    pub x: f64,
    pub y: f64,
    pub scale: f64,
    pub rotation: f64,
    pub extra_json: String,
}

#[derive(Debug, Clone, PartialEq, uniffi::Record)]
pub struct FfiForeignLettering {
    pub position: u32,
    pub json: String,
}

#[derive(Debug, Clone, PartialEq, uniffi::Record)]
pub struct FfiEntry {
    pub id: String,
    pub date: String,
    pub mood: Mood,
    pub character: Character,
    pub foreign_character: Option<String>,
    pub title: String,
    pub body: String,
    pub tags: Vec<String>,
    pub weather: Option<Weather>,
    pub location: Option<Location>,
    pub photos: Vec<FfiPhoto>,
    pub stickers: Vec<FfiPlacedSticker>,
    pub foreign_stickers: Vec<FfiForeignSticker>,
    pub letterings: Vec<FfiLettering>,
    pub foreign_letterings: Vec<FfiForeignLettering>,
    pub created_at: String,
    pub updated_at: String,
}

impl From<PhotoRef> for FfiPhoto {
    fn from(photo: PhotoRef) -> Self {
        Self {
            id: photo.id,
            path: photo.path,
            ordinal: photo.ordinal,
            taken_at: photo.taken_at.map(|at| at.to_rfc3339()),
        }
    }
}

fn read_timestamp(raw: &str) -> Result<DateTime<Utc>, CoreError> {
    DateTime::parse_from_rfc3339(raw)
        .map(|stamped| stamped.with_timezone(&Utc))
        .map_err(|_| CoreError::Invalid(format!("{ERR_TIMESTAMP_UNREADABLE}: {raw}")))
}

fn extra_text(extra: &Map<String, Value>) -> String {
    if extra.is_empty() {
        return String::new();
    }
    Value::Object(extra.clone()).to_string()
}

fn extra_map(raw: &str) -> Result<Map<String, Value>, CoreError> {
    if raw.trim().is_empty() {
        return Ok(Map::new());
    }
    match serde_json::from_str(raw) {
        Ok(Value::Object(map)) => Ok(map),
        _ => Err(CoreError::Invalid(ERR_LETTERINGS_UNREADABLE.to_owned())),
    }
}

impl From<TextLettering> for FfiLettering {
    fn from(header: TextLettering) -> Self {
        Self {
            key: header.key,
            text: header.text,
            runs: header
                .runs
                .into_iter()
                .map(|run| FfiStyleRun {
                    start: run.start,
                    end: run.end,
                    font: run.font,
                    effect: run.effect,
                    color: run.color,
                    upper: run.upper,
                    extra_json: extra_text(&run.extra),
                })
                .collect(),
            frame: header.frame,
            frame_color: header.frame_color,
            x: header.x,
            y: header.y,
            scale: header.scale,
            rotation: header.rotation,
            extra_json: extra_text(&header.extra),
        }
    }
}

impl TryFrom<FfiLettering> for TextLettering {
    type Error = CoreError;

    fn try_from(header: FfiLettering) -> Result<Self, Self::Error> {
        let runs = header
            .runs
            .into_iter()
            .map(|run| {
                Ok(StyleRun {
                    start: run.start,
                    end: run.end,
                    font: run.font,
                    effect: run.effect,
                    color: run.color,
                    upper: run.upper,
                    extra: extra_map(&run.extra_json)?,
                })
            })
            .collect::<Result<Vec<StyleRun>, CoreError>>()?;
        let parsed = Self {
            key: header.key,
            text: header.text,
            runs,
            frame: header.frame,
            frame_color: header.frame_color,
            x: header.x,
            y: header.y,
            scale: header.scale,
            rotation: header.rotation,
            extra: extra_map(&header.extra_json)?,
        };
        Ok(parsed.repaired())
    }
}

fn split_letterings(items: Vec<LetteringItem>) -> (Vec<FfiLettering>, Vec<FfiForeignLettering>) {
    let mut texts = Vec::new();
    let mut foreign = Vec::new();
    for (position, item) in items.into_iter().enumerate() {
        match item {
            LetteringItem::Text(header) => texts.push(FfiLettering::from(header)),
            LetteringItem::Foreign(value) => foreign.push(FfiForeignLettering {
                position: u32::try_from(position).unwrap_or(u32::MAX),
                json: value.to_string(),
            }),
        }
    }
    (texts, foreign)
}

fn join_letterings(
    texts: Vec<FfiLettering>,
    mut foreign: Vec<FfiForeignLettering>,
) -> Result<Vec<LetteringItem>, CoreError> {
    let mut items = texts
        .into_iter()
        .map(|header| TextLettering::try_from(header).map(LetteringItem::Text))
        .collect::<Result<Vec<LetteringItem>, CoreError>>()?;
    foreign.sort_by_key(|item| item.position);
    for item in foreign {
        let value = serde_json::from_str(&item.json)
            .map_err(|_| CoreError::Invalid(ERR_LETTERINGS_UNREADABLE.to_owned()))?;
        let at = usize::try_from(item.position)
            .unwrap_or(usize::MAX)
            .min(items.len());
        items.insert(at, LetteringItem::Foreign(value));
    }
    Ok(items)
}

impl From<Entry> for FfiEntry {
    fn from(entry: Entry) -> Self {
        let (letterings, foreign_letterings) = split_letterings(entry.letterings);
        Self {
            id: entry.id.to_text(),
            date: entry.date.format(ISO_DATE).to_string(),
            mood: entry.mood,
            character: entry.character,
            foreign_character: entry.foreign_character,
            title: entry.title,
            body: entry.body,
            tags: entry.tags,
            weather: entry.weather,
            location: entry.location,
            photos: entry.photos.into_iter().map(FfiPhoto::from).collect(),
            stickers: entry
                .stickers
                .into_iter()
                .map(|sticker| FfiPlacedSticker {
                    key: sticker.key,
                    sticker: sticker.sticker,
                    x: sticker.x,
                    y: sticker.y,
                    size: sticker.size,
                    rotation: sticker.rotation,
                })
                .collect(),
            foreign_stickers: entry
                .foreign_stickers
                .into_iter()
                .map(FfiForeignSticker::from)
                .collect(),
            letterings,
            foreign_letterings,
            created_at: entry.created_at.to_rfc3339(),
            updated_at: entry.updated_at.to_rfc3339(),
        }
    }
}

impl TryFrom<FfiEntry> for Entry {
    type Error = CoreError;

    fn try_from(record: FfiEntry) -> Result<Self, Self::Error> {
        let mut photos = Vec::with_capacity(record.photos.len());
        for photo in record.photos {
            let taken_at = match photo.taken_at {
                None => None,
                Some(ref raw) => Some(read_timestamp(raw)?),
            };
            photos.push(PhotoRef {
                id: photo.id,
                path: photo.path,
                ordinal: photo.ordinal,
                taken_at,
            });
        }

        Ok(Self {
            id: EntryId::parse(&record.id)?,
            date: NaiveDate::parse_from_str(&record.date, ISO_DATE).map_err(|_| {
                CoreError::Invalid(format!("{ERR_DATE_UNREADABLE}: {}", record.date))
            })?,
            mood: record.mood,
            character: record.character,
            foreign_character: record.foreign_character,
            title: record.title,
            body: record.body,
            tags: record.tags,
            weather: record.weather,
            location: record.location,
            photos,
            stickers: record
                .stickers
                .into_iter()
                .map(|sticker| {
                    PlacedSticker::new(
                        sticker.key,
                        sticker.sticker,
                        sticker.x,
                        sticker.y,
                        sticker.size,
                        sticker.rotation,
                    )
                })
                .collect(),
            foreign_stickers: record
                .foreign_stickers
                .into_iter()
                .map(ForeignSticker::from)
                .collect(),
            letterings: join_letterings(record.letterings, record.foreign_letterings)?,
            letterings_updated_at: None,
            created_at: read_timestamp(&record.created_at)?,
            updated_at: read_timestamp(&record.updated_at)?,
        })
    }
}

#[derive(uniffi::Record)]
pub struct FfiSyncOutcome {
    pub pushed: u32,
    pub pulled: u32,
    pub cursor: i64,
}

impl From<crate::domain::SyncOutcome> for FfiSyncOutcome {
    fn from(outcome: crate::domain::SyncOutcome) -> Self {
        Self {
            pushed: outcome.pushed,
            pulled: outcome.pulled,
            cursor: outcome.cursor,
        }
    }
}
