//! # DBus interface proxy for: `org.freedesktop.ModemManager1.Cbm`

use zbus::proxy;

#[proxy(
    default_service = "org.freedesktop.ModemManager1",
    interface = "org.freedesktop.ModemManager1.Cbm",
    assume_defaults = true
)]
pub trait Cbm {
    /// State property
    #[zbus(property)]
    fn state(&self) -> zbus::Result<u32>;

    /// Text property
    #[zbus(property)]
    fn text(&self) -> zbus::Result<String>;

    /// Channel property
    #[zbus(property)]
    fn channel(&self) -> zbus::Result<u32>;

    /// MessageCode property
    #[zbus(property)]
    fn message_code(&self) -> zbus::Result<u32>;

    /// Update property
    #[zbus(property)]
    fn update(&self) -> zbus::Result<u32>;
}
