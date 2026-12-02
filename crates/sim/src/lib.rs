pub mod export;
pub mod fake_mcu;
pub mod hal;
pub mod harness;
pub mod physics;
pub mod pipeline;
pub mod sensors;

pub use export::{export_to_csv, export_to_svg};
pub use fake_mcu::{McuCommand, McuResponse, SimMcu};
pub use hal::{MockHal, MockHalState, MockStepEvent};
pub use pipeline::{SimulationPipeline, SimulationReport, TrajectoryPoint};
