pub type Result<T> = std::result::Result<T, Error>;

#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("unknown key name: {0}")]
    UnknownKey(String),

    #[error("LED index out of range (0..=96): {0}")]
    IndexOutOfRange(u8),

    #[error("invalid color: {0}")]
    InvalidColor(String),

    #[error("invalid target: {0}")]
    InvalidTarget(String),

    #[error("config error: key entry has empty names or leds")]
    ConfigEmptyEntry,

    #[error("config error: duplicate key name across entries: {0}")]
    ConfigDuplicateKey(String),

    #[error("config error: LED index {0} exceeds maximum (96)")]
    ConfigIndexOutOfRange(u8),

    #[error("config error: {0}")]
    ConfigParse(String),

    #[error("layout references unknown key: {0}")]
    LayoutUnknownKey(String),

    #[error("layout is missing key: {0}")]
    LayoutMissingKey(String),

    #[error("layout contains duplicate key: {0}")]
    LayoutDuplicateKey(String),

    #[error("no Framework keyboard HID device found")]
    DeviceNotFound,

    #[error("HID {command} failed (device returned error)")]
    CommandFailed { command: &'static str },

    #[error("{context}")]
    Io {
        context: String,
        #[source]
        source: std::io::Error,
    },
}

impl Error {
    pub fn io(context: impl Into<String>, source: std::io::Error) -> Self {
        Self::Io {
            context: context.into(),
            source,
        }
    }
}
