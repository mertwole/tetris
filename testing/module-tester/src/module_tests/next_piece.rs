use atmega_hal::{Atmega, Usart, delay::Delay, port::Pin, usart::UsartOps};

use crate::{
    ClockSpeed,
    module_tests::{InputPin, MODULE_SPECIFIC_PIN_COUNT, OutputPin},
};

pub fn run<USART, RX, TX, CLOCK>(
    mut serial: &mut Usart<USART, RX, TX, CLOCK>,
    mut clk: OutputPin,
    mut reset_n: OutputPin,
    io_pins: [InputPin; MODULE_SPECIFIC_PIN_COUNT],
) where
    USART: UsartOps<Atmega, RX, TX>,
{
    let mut _io = Io::parse(io_pins);

    let mut _delay = Delay::<ClockSpeed>::new();
}

struct Io {
    gen_: OutputPin,

    read_index: [OutputPin; 2],
    cell_x: [InputPin; 2],
    cell_y: InputPin,

    type_: [InputPin; 3],

    lfsr_buffer: [InputPin; 16],
    spawn_count: [InputPin; 3],
}

impl Io {
    fn parse(pins: [InputPin; MODULE_SPECIFIC_PIN_COUNT]) -> Self {
        let [
            io_0,
            io_1,
            io_2,
            io_3,
            io_4,
            io_5,
            io_6,
            io_7,
            io_8,
            _io_9,
            _io_10,
            _io_11,
            _io_12,
            _io_13,
            _io_14,
            _io_15,
            _io_16,
            _io_17,
            _io_18,
            _io_19,
            _io_20,
            _io_21,
            _io_22,
            _io_23,
            _io_24,
            _io_25,
            _io_26,
            _io_27,
            _io_28,
            io_29,
            io_30,
            io_31,
            io_32,
            io_33,
            io_34,
            io_35,
            io_36,
            io_37,
            io_38,
            io_39,
            io_40,
            io_41,
            io_42,
            io_43,
            io_44,
            io_45,
            io_46,
            io_47,
        ] = pins;

        Self {
            gen_: io_0.into_output(),

            read_index: [io_2, io_1].map(Pin::into_output),
            cell_x: [io_4, io_3],
            cell_y: io_5,

            type_: [io_8, io_7, io_6],

            lfsr_buffer: [
                io_44, io_43, io_42, io_41, io_40, io_39, io_38, io_37, io_36, io_35, io_34, io_33,
                io_32, io_31, io_30, io_29,
            ],
            spawn_count: [io_47, io_46, io_45],
        }
    }
}
