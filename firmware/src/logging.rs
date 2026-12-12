//! Log output to both serial ports: UART0 (the DevKitC-1 "COM" connector) and
//! USB-Serial-JTAG (the "USB" connector).

use core::convert::Infallible;

use embedded_io::{ErrorType, Write};
use esp_hal::Blocking;
use esp_hal::peripherals::{GPIO19, GPIO20, GPIO43, UART0, USB_DEVICE};
use esp_hal::uart::{self, UartTx};
use esp_hal::usb::usb_serial_jtag::{self, UsbSerialJtag, UsbSerialJtagTx};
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
