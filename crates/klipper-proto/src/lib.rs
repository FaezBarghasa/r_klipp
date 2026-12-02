#![cfg_attr(not(feature = "std"), no_std)]

extern crate alloc;

pub mod autoconfig;
pub mod clock_sync;
pub mod codec;
pub mod commands;
pub mod connection;
pub mod crc;
pub mod feeder;
pub mod io;
pub mod parser;
pub mod registry;

pub use clock_sync::{ClockSample, DpllClockSync};
pub use connection::{ConnectionManager, ConnectionState};
pub use feeder::{FeederCommand, FeederCommandType, FeederResponse, FeederStatus};
