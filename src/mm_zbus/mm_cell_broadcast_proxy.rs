//! # DBus interface proxy for: `org.freedesktop.ModemManager1.Modem.CellBroadcast`

use zbus::proxy;

#[proxy(
    default_service = "org.freedesktop.ModemManager1",
    interface = "org.freedesktop.ModemManager1.Modem.CellBroadcast",
    assume_defaults = true
)]
pub trait CellBroadcast {
    /// List method
    fn list(&self) -> zbus::Result<Vec<zbus::zvariant::OwnedObjectPath>>;

    /// Delete method
    fn delete(&self, path: &zbus::zvariant::ObjectPath<'_>) -> zbus::Result<()>;

    /// SetChannels method
    fn set_channels(&self, channels: &[(u32, u32)]) -> zbus::Result<()>;

    /// Added signal
    #[zbus(signal)]
    fn added(&self, path: zbus::zvariant::ObjectPath<'_>) -> zbus::Result<()>;

    /// Deleted signal
    #[zbus(signal)]
    fn deleted(&self, path: zbus::zvariant::ObjectPath<'_>) -> zbus::Result<()>;

    /// CellBroadcasts property
    #[zbus(property)]
    fn cell_broadcasts(&self) -> zbus::Result<Vec<zbus::zvariant::OwnedObjectPath>>;

    /// Channels property
    #[zbus(property)]
    fn channels(&self) -> zbus::Result<Vec<(u32, u32)>>;
}
