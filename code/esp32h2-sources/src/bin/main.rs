#![no_std]
#![no_main]

use esp_hal::main;
use log::error;

// a statically initiallized value.
static INITIAL_VALUE: u32 = 100;

// a zero-initialized mutalbe static value.
static mut COUNTER: u32 = 0;

#[panic_handler]
fn panic(panic_info: &core::panic::PanicInfo) -> ! {
    error!("{}", panic_info);
    esp_hal::system::software_reset()
}

//// This creates a default app-descriptor required by the esp-idf bootloader.
//// For more information see: <https://docs.espressif.com/projects/esp-idf/en/stable/esp32/api-reference/system/app_image_format.html#application-description>
esp_bootloader_esp_idf::esp_app_desc!();

#[main]
fn main() -> ! {
    let _preipherals = esp_hal::init(esp_hal::Config::default());

    let initial = core::hint::black_box(INITIAL_VALUE);
    core::hint::black_box(initial);

    loop {
        unsafe {
            COUNTER = COUNTER.wrapping_add(1);
            core::hint::black_box(COUNTER);
        }

        core::hint::spin_loop();
    }
}
