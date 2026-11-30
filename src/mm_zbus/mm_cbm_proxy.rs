//! # DBus interface proxy for: `org.freedesktop.ModemManager1.Cbm`

use zbus::dbus_proxy;

#[dbus_proxy(
    default_service = "org.freedesktop.ModemManager1",
    interface = "org.freedesktop.ModemManager1.Cbm",
    assume_defaults = true,
    gen_blocking = false
)]
trait Cbm {
    /// State property
    #[dbus_proxy(property)]
    fn state(&self) -> zbus::Result<u32>;

    /// Text property
    #[dbus_proxy(property)]
    fn text(&self) -> zbus::Result<String>;

    /// Channel property
    #[dbus_proxy(property)]
    fn channel(&self) -> zbus::Result<u32>;

    /// MessageCode property
    #[dbus_proxy(property)]
    fn message_code(&self) -> zbus::Result<u32>;

    /// Update property
    #[dbus_proxy(property)]
    fn update(&self) -> zbus::Result<u32>;
}
