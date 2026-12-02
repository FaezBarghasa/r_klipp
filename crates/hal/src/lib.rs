#![no_std]
#![cfg_attr(feature = "async", feature(async_fn_in_trait))]

pub mod adc;
pub mod can;
pub mod dma;
pub mod gpio;
pub mod pwm;
pub mod spi;
pub mod timer;
pub mod uart;

pub mod capabilities;
pub mod dma_abstraction;
pub mod timer_abstraction;
pub mod traits;
pub mod universal;

pub use universal::{
    AnalogInput, CommunicationBus, DigitalOutput, HalError, PwmOutput, StepperAxis,
};

pub mod stm32;
