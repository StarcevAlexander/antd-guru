//! Ant Design 5-style design token engine: seed tokens, the antd palette
//! algorithm, theme derivation and message/notification queue models.

pub mod notification;
pub mod palette;
pub mod tokens;

pub use notification::{
    MessageEntry, MessageQueue, NoticeType, NotificationEntry, NotificationQueue, Placement,
};
pub use palette::{Rgb, generate_palette, palette_hex};
pub use tokens::{AliasToken, SeedToken, derive_alias};
