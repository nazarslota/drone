//! Log output to both serial ports: UART0 (the DevKitC-1 "COM" connector) and
//! USB-Serial-JTAG (the "USB" connector).

use core::convert::Infallible;

use embedded_io::{ErrorType, Write};
use esp_hal::peripherals::{GPIO19, GPIO20, GPIO43, UART0, USB_DEVICE};
use esp_hal::rtc_cntl::SocResetReason;
use esp_hal::uart::{self, UartTx};
use esp_hal::usb::usb_serial_jtag::{self, UsbSerialJtag, UsbSerialJtagTx};
use esp_hal::{Blocking, clock, efuse, system};
use static_cell::StaticCell;

/// esp-log needs the writer for the whole run, hence a static.
static WRITER: StaticCell<BothPorts> = StaticCell::new();

/// Installs the logger. Call it once, right after `esp_hal::init`.
///
/// # Panics
///
/// If called twice.
pub fn init(
    uart0: UART0<'static>,
    tx: GPIO43<'static>,
    usb_device: USB_DEVICE<'static>,
    dm: GPIO19<'static>,
    dp: GPIO20<'static>,
) {
    let uart = UartTx::new(uart0, uart::Config::default())
        .expect("the default UART config is valid")
        .with_tx(tx);

    let usb = UsbSerialJtag::new(usb_device, dp, dm, usb_serial_jtag::Config::default())
        .expect("GPIO20 and GPIO19 are the USB pins of the ESP32-S3");
    let (_, usb) = usb.split();

    esp_log::init(WRITER.init(BothPorts { uart, usb }));
}

/// Logs what runs on the chip and why it (re)started. Call it after [`init`].
///
/// ```text
/// INFO - drone 0.1.0 (749bd72, debug)
/// INFO - ESP32-S3 rev 0.2, CPU 240000000 Hz, MAC 24:58:7c:aa:bb:cc
/// WARN - Reset: CoreSw
/// ```
pub fn startup() {
    let profile = if cfg!(debug_assertions) {
        "debug"
    } else {
        "release"
    };
    log::info!(
        "{} {} ({}, {profile})",
        env!("CARGO_PKG_NAME"),
        env!("CARGO_PKG_VERSION"),
        env!("GIT_SHA"),
    );

    let revision = efuse::chip_revision();
    log::info!(
        "ESP32-S3 rev {}.{}, CPU {}, MAC {}",
        revision.major,
        revision.minor,
        clock::cpu_clock(),
        efuse::base_mac_address(),
    );

    // Not power on: a release panic, a watchdog or a brownout.
    match system::reset_reason() {
        Some(SocResetReason::ChipPowerOn) => log::info!("Reset: power on"),
        Some(reason) => log::warn!("Reset: {reason:?}"),
        None => log::warn!("Reset: unknown"),
    }
}

/// Copies every byte to both ports.
struct BothPorts {
    uart: UartTx<'static, Blocking>,
    usb: UsbSerialJtagTx<'static, Blocking>,
}

impl ErrorType for BothPorts {
    type Error = Infallible;
}

impl Write for BothPorts {
    fn write(&mut self, bytes: &[u8]) -> Result<usize, Self::Error> {
        // Errors are ignored so a port nobody reads can't block the other.
        _ = self.uart.write_all(bytes);
        _ = self.usb.write_all(bytes);
        Ok(bytes.len())
    }

    fn flush(&mut self) -> Result<(), Self::Error> {
        _ = self.uart.flush();
        _ = self.usb.flush();
        Ok(())
    }
}
