use crate::device::{drivers::fpga, Device};

#[derive(Copy, Clone, Debug)]
#[allow(dead_code)]
pub struct CoreRuntimeInfo {
    pub framework_version: u32,
    pub sysclk_hz: u32,
    pub video_width: u16,
    pub video_height: u16,
    pub video_depth: (u8, u8, u8),
    pub input_caps: u32,
}

impl CoreRuntimeInfo {
    pub fn read() -> Self {
        let mut device = Device::lock();
        let framework_version = device.fpga.read_u32(fpga::REG_INFO_FRAMEWORK_VER).unwrap();
        let sysclk_hz = device.fpga.read_u32(fpga::REG_INFO_SYSCLK_HZ).unwrap();
        let video_dim = device.fpga.read_u32(fpga::REG_INFO_VIDEO_DIM).unwrap();
        let video_depth = device.fpga.read_u32(fpga::REG_INFO_VIDEO_DEPTH).unwrap();
        let input_caps = device.fpga.read_u32(fpga::REG_INFO_INPUT_CAPS).unwrap();
        Self {
            framework_version,
            sysclk_hz,
            video_width: (video_dim >> 16) as u16,
            video_height: (video_dim & 0xFFFF) as u16,
            video_depth: (
                ((video_depth >> 16) & 0xFF) as u8,
                ((video_depth >> 8) & 0xFF) as u8,
                (video_depth & 0xFF) as u8,
            ),
            input_caps,
        }
    }

    /// Cores built against framework versions before 0xB000_0003 use
    /// REG_CTRL_BUTTON_FORCE instead of input slots.
    /// TODO: clean this up, eventually
    pub fn has_legacy_input(&self) -> bool {
        self.framework_version < 0xB000_0003
    }
}
