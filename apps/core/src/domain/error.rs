use super::auth::Rejection;
use super::crypto::CryptoError;

pub const ERR_ENTRY_NOT_FOUND: &str = "Entry not found";
pub const ERR_ENTRY_ID_INVALID: &str = "Entry id is not a uuid";
pub const ERR_ENTRY_EMPTY: &str = "An entry needs a title or a body";
pub const ERR_MOOD_UNKNOWN: &str = "Unknown mood id";
pub const ERR_CHARACTER_UNKNOWN: &str = "Unknown character id";
pub const ERR_STICKER_UNKNOWN: &str = "Unknown sticker id";
pub const ERR_LETTERING_RUNS: &str = "Lettering style runs must cover the text in order";
pub const ERR_LETTERING_SCALE: &str = "Lettering scale is out of range";
pub const ERR_LETTERINGS_UNREADABLE: &str = "Stored lettering headers are not readable";
pub const ERR_WEATHER_UNKNOWN: &str = "Unknown weather id";
pub const ERR_LOCATION_UNKNOWN: &str = "Unknown location id";
pub const ERR_DATE_UNREADABLE: &str = "Stored date is not ISO-8601";
pub const ERR_TIMESTAMP_UNREADABLE: &str = "Stored timestamp is not RFC3339";
pub const ERR_TEXT_UNREADABLE: &str = "Stored text is not valid UTF-8";
pub const ERR_TOO_MANY_PHOTOS: &str = "An entry holds more photos than an ordinal can number";
pub const ERR_STORE_LOCK_POISONED: &str = "Entry store lock poisoned";
pub const ERR_EXIF_UNREADABLE: &str = "Exif block could not be read";
pub const ERR_PHOTO_TOO_SMALL: &str = "Photo is too small to hold a 3:2 cover";
pub const ERR_PHOTO_UNDECODABLE: &str = "Photo bytes are not a supported image";
pub const ERR_PHOTO_UNENCODABLE: &str = "Cover thumbnail could not be encoded";
pub const ERR_PHOTO_ID_INVALID: &str = "Photo id is not a storage-safe name";
pub const ERR_PHOTO_MISSING: &str = "Photo is not in app storage";
pub const ERR_PHOTO_STORE: &str = "Photo storage failure";
pub const ERR_VAULT_LOCKED: &str = "The vault is locked";
pub const ERR_VAULT_ABSENT: &str = "No vault exists on this device";
pub const ERR_VAULT_PRESENT: &str = "A vault already exists on this device";

#[derive(Debug, thiserror::Error)]
pub enum CoreError {
    #[error("Entry not found: {id}")]
    NotFound { id: String },
    #[error("Storage failure: {0}")]
    Storage(String),
    #[error("Photo failure: {0}")]
    Photo(String),
    #[error("Exif failure: {0}")]
    Exif(String),
    #[error("Crypto failure: {0}")]
    Crypto(String),
    #[error("Invalid input: {0}")]
    Invalid(String),
    #[error("Vault is locked")]
    Locked,
    #[error("Timed out: {0}")]
    Timeout(String),
    #[error("Unreadable answer: {0}")]
    Unreadable(String),
    #[error("{rejection}: {detail}")]
    Rejected {
        rejection: Rejection,
        detail: String,
    },
}

impl From<CryptoError> for CoreError {
    fn from(cause: CryptoError) -> Self {
        Self::Crypto(cause.to_string())
    }
}
