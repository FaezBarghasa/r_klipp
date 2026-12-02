//! A `no_std` driver for Trinamic stepper motor drivers.
//!
//! This crate provides a hardware-agnostic interface to configure and control
//! TMC stepper drivers, primarily targeting the TMC2209 over UART. It is built
//! upon the `embedded-hal` traits and can be tested with `embedded-hal-mock`.
//!
//! ## Features
//! - `tmc2209`: Enables implementation for the TMC2209 driver.
//! - `tmc2208`: Enables implementation for the TMC2208 driver.
//! - `std`: Required for running host-based tests.

#![no_std]

#[cfg(feature = "tmc2209")]
pub mod tmc2209;

#[cfg(feature = "tmc2208")]
pub mod tmc2208;

/// Represents errors that can occur while interacting with a TMC driver.
#[derive(Debug, PartialEq, Eq)]
pub enum Error<E> {
    /// An error occurred during serial communication (UART/SPI).
    Serial(E),
    /// The CRC checksum in a received message was invalid.
    InvalidCrc,
    /// The operation is not supported by the driver variant.
    NotSupported,
}

#[cfg(test)]
mod tests {
    extern crate std;
    use super::*;
    use embedded_hal_mock::eh1::digital::{
        Mock as PinMock, State as PinState, Transaction as PinTransaction,
    };
    use embedded_hal_mock::eh1::serial::{Mock as SerialMock, Transaction as SerialTransaction};
    use std::vec;

    #[cfg(feature = "tmc2208")]
    use tmc2208::{SlaveAddress as Tmc2208SlaveAddress, Tmc2208};
    #[cfg(feature = "tmc2209")]
    use tmc2209::{SlaveAddress, Tmc2209};

    /// Tests the initialization sequence for a TMC2209 driver.
    #[test]
    #[cfg(feature = "tmc2209")]
    fn test_tmc2209_init_and_enable() {
        // Mock a UART peripheral and an EN pin
        let mut serial = SerialMock::new(&[
            // Set GCONF `pdn_disable` to true
            SerialTransaction::write_many(vec![0x05, 0x00, 128, 0, 0, 0, 16, 113]),
            SerialTransaction::flush(),
            // Set IHOLD_IRUN (run current)
            SerialTransaction::write_many(vec![0x05, 0x00, 144, 0, 0, 15, 0, 68]),
            SerialTransaction::flush(),
            // Set IHOLD_IRUN (hold current)
            SerialTransaction::write_many(vec![0x05, 0x00, 144, 0, 0, 0, 15, 142]),
            SerialTransaction::flush(),
            // Set CHOPCONF `mres` to 16 microsteps and enable driver
            SerialTransaction::write_many(vec![0x05, 0x00, 236, 20, 0, 0, 0, 42]),
            SerialTransaction::flush(),
        ]);

        let mut en_pin = PinMock::new(&[
            PinTransaction::set(PinState::Low), // Enable driver
        ]);

        // Create the driver instance
        let mut driver = Tmc2209::new(serial.clone(), SlaveAddress::Default);

        // Enable the driver and configure it
        driver.set_pdn_disable(true).unwrap();
        driver.set_run_current(15).unwrap();
        driver.set_hold_current(15).unwrap();
        driver.set_microsteps(tmc2209::Microsteps::Steps16).unwrap();
        driver.enable(&mut en_pin).unwrap();

        // Verify all mock expectations were met
        serial.done();
        en_pin.done();
    }

    /// Tests the initialization sequence for a TMC2208 driver.
    #[test]
    #[cfg(feature = "tmc2208")]
    fn test_tmc2208_init_and_enable() {
        // Mock a UART peripheral and an EN pin
        let mut serial = SerialMock::new(&[
            // Set GCONF `pdn_disable` to true
            SerialTransaction::write_many(vec![0x05, 0x00, 128, 0, 0, 0, 16, 113]),
            SerialTransaction::flush(),
            // Set IHOLD_IRUN (run current)
            SerialTransaction::write_many(vec![0x05, 0x00, 144, 0, 0, 15, 0, 68]),
            SerialTransaction::flush(),
            // Set IHOLD_IRUN (hold current)
            SerialTransaction::write_many(vec![0x05, 0x00, 144, 0, 0, 0, 15, 142]),
            SerialTransaction::flush(),
            // Set CHOPCONF `mres` to 16 microsteps and enable driver
            SerialTransaction::write_many(vec![0x05, 0x00, 236, 20, 0, 0, 0, 42]),
            SerialTransaction::flush(),
        ]);

        let mut en_pin = PinMock::new(&[
            PinTransaction::set(PinState::Low), // Enable driver
        ]);

        // Create the driver instance
        let mut driver = Tmc2208::new(serial.clone(), Tmc2208SlaveAddress::Default);

        // Enable the driver and configure it
        driver.set_pdn_disable(true).unwrap();
        driver.set_run_current(15).unwrap();
        driver.set_hold_current(15).unwrap();
        driver.set_microsteps(tmc2208::Microsteps::Steps16).unwrap();
        driver.enable(&mut en_pin).unwrap();

        // Verify all mock expectations were met
        serial.done();
        en_pin.done();
    }
}
