//! The panic handler. Each binary installs it with [`panic_handler!`].

use core::hint;
use core::panic::PanicInfo;
use core::sync::atomic::{AtomicBool, Ordering};

use esp_hal::system;

/// Installs the panic handler. Call it once per binary, next to
/// `esp_app_desc!`. Without it the binary doesn't link.
///
/// On a panic the handler calls each function you pass, in order, then logs
/// the message. A debug build halts, a release build restarts the chip.
///
/// ```ignore
/// // Nothing to run first.
/// drone::panic_handler!();
///
/// // Stop the motors before anything else.
/// drone::panic_handler!(stop_motors);
///
/// fn stop_motors() {
///     // ...
/// }
/// ```
///
/// The functions must not panic. A panic inside one skips the rest of them
/// and the log, so pass the one that stops the motors first.
#[macro_export]
macro_rules! panic_handler {
    ($($on_panic:path),* $(,)?) => {
        // `const _` keeps the name `panic` out of the binary's scope.
        const _: () = {
            #[panic_handler]
            fn panic(info: &::core::panic::PanicInfo) -> ! {
                $crate::panic::handle(info, &[$($on_panic),*])
            }
        };
    };
}

/// Set by the first panic. A second panic, from a function in `on_panic` or
/// from the log, skips straight to the halt instead of recursing until the
/// stack overflows.
static PANICKING: AtomicBool = AtomicBool::new(false);

/// The body of the handler that [`panic_handler!`] installs.
#[doc(hidden)]
pub fn handle(info: &PanicInfo, on_panic: &[fn()]) -> ! {
    if !PANICKING.swap(true, Ordering::Relaxed) {
        for f in on_panic {
            f();
        }
        log::error!("{info}");
    }

    // Debug build: stop here so the message stays on screen.
    if cfg!(debug_assertions) {
        loop {
            hint::spin_loop();
        }
    }
    // Release build: restart the chip so the device recovers on its own.
    system::software_reset()
}
