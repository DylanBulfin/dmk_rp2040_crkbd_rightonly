#![no_std]
#![no_main]

use defmt::panic_handler;
use dmk::{
    behavior::{
        DefaultBehavior, NoArgBehavior, hold_tap::HoldTap, key_press::KeyPress,
        momentary_layer::MomentaryLayer,
    },
    controller::MAX_PINS,
    key::Key,
    layer::Layer,
    physical_layout::MAX_KEYS,
    scanning::MatrixScanAlgorithm,
    timer::Duration,
};
use rp2040_boot2;
#[unsafe(link_section = ".boot2")]
#[used]
pub static BOOT_LOADER: [u8; 256] = rp2040_boot2::BOOT_LOADER_W25Q080;

use defmt_rtt as _;
use dmk_rp2040::{RP2040BaseState, main_loop};
use panic_probe as _;
use rp2040_hal::entry;

fn transpose(input: [[DefaultBehavior; 6]; 4]) -> [Option<DefaultBehavior>; MAX_KEYS] {
    let mut behaviors = [None; MAX_KEYS];

    let max = 4 * 6;

    let mut key = 0;

    for col in 0..6 {
        for row in 0..4 {
            if key <= 20 {
                behaviors[key] = Some(input[row][col]);
            }
            key += 1;
        }
    }

    behaviors
}

macro_rules! none {
    () => {
        NoArgBehavior::None.into()
    };
}

macro_rules! ht {
    ($hold:expr, $tap:expr, $dur:expr, $hwu:expr) => {
        HoldTap::new($hold, $tap, $dur, $hwu).into()
    };
}

macro_rules! kp {
    ($key:ident) => {
        KeyPress::new(Key::$key).into()
    };
}

macro_rules! mo {
    ($lyr:expr) => {
        MomentaryLayer::new($lyr).into()
    };
}

#[entry]
fn main() -> ! {
    let base_bmat: [[DefaultBehavior; 6]; 4] = [
        [kp!(A), kp!(B), kp!(C), kp!(D), kp!(E), kp!(F)],
        [kp!(G), kp!(H), kp!(I), kp!(J), kp!(K), kp!(L)],
        [kp!(M), kp!(M), kp!(N), kp!(O), kp!(P), kp!(Q)],
        [
            mo!(1),
            ht!(kp!(LSFT), kp!(SPACE), Duration::from_millis(1000), false),
            ht!(mo!(1), kp!(BSPACE), Duration::from_millis(1000), true),
            none!(),
            none!(),
            none!(),
        ],
    ];

    let l1_bmat: [[DefaultBehavior; 6]; 4] = [
        [kp!(N1), kp!(N2), kp!(N3), kp!(N4), kp!(N5), kp!(N6)],
        [kp!(N7), kp!(N8), kp!(N9), kp!(N0), kp!(Z), kp!(Y)],
        [kp!(X), kp!(W), kp!(V), kp!(U), kp!(T), kp!(S)],
        [kp!(R), kp!(Q), kp!(P), none!(), none!(), none!()],
    ];

    let base_layer = Layer::new(21, transpose(base_bmat));
    let layer1 = Layer::new(21, transpose(l1_bmat));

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
    main_loop(12_000_000, 21, algorithm, [base_layer, layer1]);
}
