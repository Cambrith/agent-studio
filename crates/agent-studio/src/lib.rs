pub mod render;
pub mod scene;
pub mod sim;
pub mod sprites;

pub use render::{StudioRenderer, save_scaled_png, state_rgba};
pub use scene::{DayPeriod, NATIVE_H, NATIVE_W, SpotId, anchor_for};
pub use sim::{Actor, IdleAct, StudioSim};
