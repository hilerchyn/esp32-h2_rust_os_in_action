#![no_std]
#![no_main]
#![deny(
    clippy::mem_forget,
    reason = "mem::forget is generally not safe to do with esp_hal types, especially those \
    holding buffers for the duration of a data transfer."
)]
#![allow(
    renamed_and_removed_lints,
    reason = "nightly clippy renamed `large_stack_frames` to `large_unopt_stack_frames`; the old name works on both"
)]
#![deny(clippy::large_stack_frames)]

use log::error;

use core::arch::asm;
use esp_hal::main;

#[panic_handler]
fn panic(panic_info: &core::panic::PanicInfo) -> ! {
    error!("{}", panic_info);
    esp_hal::system::software_reset()
}

// This creates a default app-descriptor required by the esp-idf bootloader.
// For more information see: <https://docs.espressif.com/projects/esp-idf/en/stable/esp32/api-reference/system/app_image_format.html#application-description>
esp_bootloader_esp_idf::esp_app_desc!();

#[main]
fn main() -> ! {
    let _preipherals = esp_hal::init(esp_hal::Config::default());

    let sp: usize;
    let ra: usize;
    let mstatus: usize;
    let mhartid: usize;

    unsafe {
        // read stack pointer.
        asm!(
        "mv {0}, sp",
        out(reg) sp,
        options(nomem, nostack, preserves_flags)
        );

        asm!(
        "mv {0}, ra",
        out(reg) ra,
        options(nomem, nostack, preserves_flags)
        );

        asm!(
        "csrr {0}, mstatus",
        out(reg) mstatus,
        options(nomem, nostack, preserves_flags)
        );

        asm!(
        "csrr {0}, mhartid",
        out(reg) mhartid,
        options(nomem, nostack, preserves_flags)
        );
    };

    core::hint::black_box((sp, ra, mstatus, mhartid));

    loop {
        core::hint::spin_loop();
    }
}
