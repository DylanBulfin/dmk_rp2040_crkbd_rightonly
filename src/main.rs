#![no_std]
#![no_main]

use defmt::panic_handler;
use dmk::{
    behavior::{DefaultBehavior, NoArgBehavior, key_press::KeyPress},
    controller::MAX_PINS,
    key::Key,
    layer::Layer,
    physical_layout::MAX_KEYS,
    scanning::MatrixScanAlgorithm,
};
use rp2040_boot2;
#[unsafe(link_section = ".boot2")]
#[used]
pub static BOOT_LOADER: [u8; 256] = rp2040_boot2::BOOT_LOADER_W25Q080;

use defmt_rtt as _;
use dmk_rp2040::{RP2040BaseState, main_loop, test_main_loop};
use panic_probe as _;
use rp2040_hal::entry;

#[entry]
fn main() -> ! {
    let mut base_behaviors = [None; MAX_KEYS];
    base_behaviors[0] = Some(KeyPress::new(Key::F).into());
    base_behaviors[1] = Some(KeyPress::new(Key::G).into());
    base_behaviors[2] = Some(KeyPress::new(Key::H).into());
    base_behaviors[3] = Some(KeyPress::new(Key::I).into());
    base_behaviors[4] = Some(KeyPress::new(Key::J).into());
    base_behaviors[5] = Some(KeyPress::new(Key::K).into());
    base_behaviors[6] = Some(KeyPress::new(Key::L).into());
    base_behaviors[7] = Some(KeyPress::new(Key::M).into());
    base_behaviors[8] = Some(KeyPress::new(Key::N).into());
    base_behaviors[9] = Some(KeyPress::new(Key::O).into());
    base_behaviors[10] = Some(KeyPress::new(Key::P).into());
    base_behaviors[11] = Some(KeyPress::new(Key::Q).into());
    base_behaviors[12] = Some(KeyPress::new(Key::R).into());
    base_behaviors[13] = Some(KeyPress::new(Key::S).into());
    base_behaviors[14] = Some(KeyPress::new(Key::T).into());
    base_behaviors[15] = Some(KeyPress::new(Key::U).into());
    base_behaviors[16] = Some(KeyPress::new(Key::V).into());
    base_behaviors[17] = Some(KeyPress::new(Key::W).into());
    base_behaviors[18] = Some(KeyPress::new(Key::X).into());
    base_behaviors[19] = Some(KeyPress::new(Key::Y).into());
    base_behaviors[20] = Some(KeyPress::new(Key::Z).into());

    let base_layer = Layer::new(21, base_behaviors);

    // main_loop(rp_state, [base_layer]);

    let mut row_pins = [None; MAX_PINS];
    let mut col_pins = [None; MAX_PINS];

    row_pins[0] = Some(4);
    row_pins[1] = Some(5);
    row_pins[2] = Some(6);
    row_pins[3] = Some(7);

    col_pins[0] = Some(20);
    col_pins[1] = Some(22);
    col_pins[2] = Some(26);
    col_pins[3] = Some(27);
    col_pins[4] = Some(28);
    col_pins[5] = Some(29);

    let algorithm = MatrixScanAlgorithm {
        row_pins,
        col_pins,
        direction: dmk::scanning::MatrixScanDirection::OutputCols,
    };
    test_main_loop(12_000_000, algorithm, [base_layer]);
}
