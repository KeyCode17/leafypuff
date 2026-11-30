use serde::de::Error as _;
use serde::ser::Error as _;
use serde::{Deserialize, Deserializer, Serialize, Serializer};
use serde_json::{Map, Value};

use super::error::{CoreError, ERR_LETTERING_RUNS, ERR_LETTERING_SCALE, ERR_LETTERINGS_UNREADABLE};

pub const LETTERING_SCALE_MIN: f64 = 0.4;
pub const LETTERING_SCALE_MAX: f64 = 3.0;

const KIND: &str = "kind";
const TEXT_KIND: &str = "text";

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct StyleRun {
    pub start: u32,
    pub end: u32,
    pub font: String,
    pub effect: String,
    pub color: u32,
    pub upper: bool,
    #[serde(flatten)]
    pub extra: Map<String, Value>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TextLettering {
    pub key: String,
    pub text: String,
    pub runs: Vec<StyleRun>,
    pub frame: String,
    pub frame_color: u32,
    pub x: f64,
    pub y: f64,
    pub scale: f64,
    pub rotation: f64,
    #[serde(flatten)]
    pub extra: Map<String, Value>,
}

const FALLBACK_INK: u32 = 0xFF3A_434C;

impl TextLettering {
    pub fn repaired(self) -> Self {
        if self.runs_cover() {
            return self;
        }
        let length = u32::try_from(self.text.chars().count()).unwrap_or(u32::MAX);
        let mut sorted = self.runs.clone();
        sorted.sort_by_key(|run| run.start);
        let mut runs: Vec<StyleRun> = Vec::new();
        for run in sorted {
            let start = run.start.min(length);
            let end = run.end.min(length);
            if end <= start {
                continue;
            }
            let reached = runs.last().map(|last| last.end);
            match reached {
                Some(edge) if start <= edge => {
                    if end > edge {
                        runs.push(StyleRun {
                            start: edge,
                            end,
                            ..run
                        });
                    }
                }
                Some(_) => {
                    if let Some(last) = runs.last_mut() {
                        last.end = start;
                    }
                    runs.push(StyleRun { start, end, ..run });
                }
                None => runs.push(StyleRun {
                    start: 0,
                    end,
                    ..run
                }),
            }
        }
        match runs.last_mut() {
            Some(last) => last.end = length,
            None if length > 0 => runs.push(StyleRun {
                start: 0,
                end: length,
                font: String::new(),
                effect: "plain".to_owned(),
                color: FALLBACK_INK,
                upper: false,
                extra: Map::new(),
            }),
            None => {}
        }
        Self { runs, ..self }
    }

    fn runs_cover(&self) -> bool {
        let Ok(length) = u32::try_from(self.text.chars().count()) else {
            return false;
        };
        let mut cursor = 0;
        for run in &self.runs {
            if run.start != cursor || run.end <= run.start {
                return false;
            }
            cursor = run.end;
        }
        cursor == length
    }

    pub fn validate(&self) -> Result<(), CoreError> {
        if !(LETTERING_SCALE_MIN..=LETTERING_SCALE_MAX).contains(&self.scale) {
            return Err(CoreError::Invalid(ERR_LETTERING_SCALE.to_owned()));
        }
        let length = u32::try_from(self.text.chars().count())
            .map_err(|_| CoreError::Invalid(ERR_LETTERING_RUNS.to_owned()))?;
        let mut cursor = 0;
        for run in &self.runs {
            if run.start != cursor || run.end <= run.start {
                return Err(CoreError::Invalid(ERR_LETTERING_RUNS.to_owned()));
            }
            cursor = run.end;
        }
        if cursor != length {
            return Err(CoreError::Invalid(ERR_LETTERING_RUNS.to_owned()));
        }
        Ok(())
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum LetteringItem {
    Text(TextLettering),
    Foreign(Value),
}

impl Serialize for LetteringItem {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::Foreign(value) => value.serialize(serializer),
            Self::Text(text) => {
                let mut fields = match serde_json::to_value(text).map_err(S::Error::custom)? {
                    Value::Object(fields) => fields,
                    _ => return Err(S::Error::custom(ERR_LETTERINGS_UNREADABLE)),
                };
                fields.insert(KIND.to_owned(), Value::String(TEXT_KIND.to_owned()));
                Value::Object(fields).serialize(serializer)
            }
        }
    }
}

impl<'de> Deserialize<'de> for LetteringItem {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = Value::deserialize(deserializer).map_err(D::Error::custom)?;
        Ok(Self::from_value(value))
    }
}

impl LetteringItem {
    fn from_value(value: Value) -> Self {
        let Value::Object(fields) = &value else {
            return Self::Foreign(value);
        };
        if fields.get(KIND).and_then(Value::as_str) != Some(TEXT_KIND) {
            return Self::Foreign(value);
        }
        let mut bare = fields.clone();
        bare.remove(KIND);
        serde_json::from_value::<TextLettering>(Value::Object(bare))
            .map_or_else(|_| Self::Foreign(value), Self::Text)
    }
}

pub fn decode_letterings(json: &str) -> Result<Vec<LetteringItem>, CoreError> {
    serde_json::from_str(json)
        .map_err(|error| CoreError::Storage(format!("{ERR_LETTERINGS_UNREADABLE}: {error}")))
}

pub fn encode_letterings(items: &[LetteringItem]) -> Result<String, CoreError> {
    serde_json::to_string(items)
        .map_err(|error| CoreError::Storage(format!("{ERR_LETTERINGS_UNREADABLE}: {error}")))
}
