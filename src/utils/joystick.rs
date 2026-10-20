//! Wireless controller decoding and input filtering.
//!
//! Behavior follows `common/unitree_joystick.hpp`: clicks use a strict 500 ms
//! interval, axis presses use a positive threshold, and triggers are smoothed.
//! The 40-byte wire packet is little endian on the supported robot platforms.

use std::time::{Duration, Instant};

#[derive(Clone, Debug, Default)]
pub struct KeyState {
    pub pressed: bool,
    pub on_pressed: bool,
    pub on_released: bool,
    pub click_count: u32,
    pub pressed_time: Duration,
    last_click: Option<Instant>,
}

impl KeyState {
    fn update_at(&mut self, pressed: bool, now: Instant) {
        self.on_pressed = pressed && !self.pressed;
        self.on_released = !pressed && self.pressed;
        self.pressed = pressed;
        if self.on_pressed {
            self.click_count = if self
                .last_click
                .is_some_and(|last| now.saturating_duration_since(last).as_secs_f32() < 0.5)
            {
                self.click_count.saturating_add(1)
            } else {
                1
            };
            self.last_click = Some(now);
        }
        if pressed {
            self.pressed_time = self
                .last_click
                .map_or(Duration::ZERO, |last| now.saturating_duration_since(last));
        } else if !self.on_released {
            // C++ preserves the last sampled duration for the release frame.
            self.pressed_time = Duration::ZERO;
        }
    }
}

#[derive(Clone, Debug, Default)]
pub struct Button {
    pub state: KeyState,
    pub data: i32,
}
impl Button {
    pub fn update(&mut self, data: i32) {
        self.update_at(data, Instant::now());
    }
    pub fn update_at(&mut self, data: i32, now: Instant) {
        self.state.update_at(data != 0, now);
        self.data = data;
    }
}

#[derive(Clone, Debug)]
pub struct Axis {
    pub state: KeyState,
    pub data: f32,
    pub smooth: f32,
    pub deadzone: f32,
    pub threshold: f32,
}
impl Default for Axis {
    fn default() -> Self {
        Self {
            state: KeyState::default(),
            data: 0.0,
            smooth: 0.03,
            deadzone: 0.01,
            threshold: 0.5,
        }
    }
}
impl Axis {
    pub fn update(&mut self, data: f32) {
        self.update_at(data, Instant::now());
    }
    pub fn update_at(&mut self, data: f32, now: Instant) {
        let input = if data.abs() < self.deadzone {
            0.0
        } else {
            f64::from(data)
        };
        // The C++ expression promotes its float operands to double before the
        // assignment back to float. Keep that rounding behavior here.
        let filtered = (f64::from(self.data) * (1.0 - f64::from(self.smooth))
            + input * f64::from(self.smooth)) as f32;
        self.state.update_at(filtered > self.threshold, now);
        self.data = filtered;
    }
}

/// Defined fields of the native remote packet, including its reserved bytes.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct RemoteData {
    pub header: [u8; 2],
    pub buttons: u16,
    pub lx: f32,
    pub rx: f32,
    pub ry: f32,
    pub l2: f32,
    pub ly: f32,
    pub reserved: [u8; 16],
}
impl RemoteData {
    pub fn from_bytes(bytes: &[u8; 40]) -> Self {
        let float = |offset| {
            f32::from_le_bytes(
                bytes[offset..offset + 4]
                    .try_into()
                    .expect("fixed packet field"),
            )
        };
        Self {
            header: [bytes[0], bytes[1]],
            buttons: u16::from_le_bytes([bytes[2], bytes[3]]),
            lx: float(4),
            rx: float(8),
            ry: float(12),
            l2: float(16),
            ly: float(20),
            reserved: bytes[24..].try_into().expect("fixed reserved field"),
        }
    }
    pub fn to_bytes(self) -> [u8; 40] {
        let mut bytes = [0; 40];
        bytes[..2].copy_from_slice(&self.header);
        bytes[2..4].copy_from_slice(&self.buttons.to_le_bytes());
        for (offset, value) in [
            (4, self.lx),
            (8, self.rx),
            (12, self.ry),
            (16, self.l2),
            (20, self.ly),
        ] {
            bytes[offset..offset + 4].copy_from_slice(&value.to_le_bytes());
        }
        bytes[24..].copy_from_slice(&self.reserved);
        bytes
    }
}

#[derive(Clone, Debug, Default)]
pub struct Joystick {
    pub back: Button,
    pub start: Button,
    pub ls: Button,
    pub rs: Button,
    pub lb: Button,
    pub rb: Button,
    pub a: Button,
    pub b: Button,
    pub x: Button,
    pub y: Button,
    pub up: Button,
    pub down: Button,
    pub left: Button,
    pub right: Button,
    pub f1: Button,
    pub f2: Button,
    pub lx: Axis,
    pub ly: Axis,
    pub rx: Axis,
    pub ry: Axis,
    pub lt: Axis,
    pub rt: Axis,
}
impl Joystick {
    pub fn extract(&mut self, bytes: &[u8; 40]) {
        self.extract_at(bytes, Instant::now());
    }
    pub fn extract_at(&mut self, bytes: &[u8; 40], now: Instant) {
        let data = RemoteData::from_bytes(bytes);
        let bit = |n: u32| i32::from((data.buttons >> n) & 1_u16);
        for (button, offset) in [
            (&mut self.rb, 0),
            (&mut self.lb, 1),
            (&mut self.start, 2),
            (&mut self.back, 3),
            (&mut self.f1, 6),
            (&mut self.f2, 7),
            (&mut self.a, 8),
            (&mut self.b, 9),
            (&mut self.x, 10),
            (&mut self.y, 11),
            (&mut self.up, 12),
            (&mut self.right, 13),
            (&mut self.down, 14),
            (&mut self.left, 15),
        ] {
            button.update_at(bit(offset), now);
        }
        self.lt.update_at(bit(5) as f32, now);
        self.rt.update_at(bit(4) as f32, now);
        self.lx.update_at(data.lx, now);
        self.rx.update_at(data.rx, now);
        self.ry.update_at(data.ry, now);
        self.ly.update_at(data.ly, now);
    }

    /// Serialize the filtered state. Fields left indeterminate by upstream C++
    /// (`header`, analog `l2`, padding) are deterministically zeroed.
    pub fn combine(&self) -> [u8; 40] {
        let mut buttons = 0;
        for (value, bit) in [
            (self.rb.data, 0),
            (self.lb.data, 1),
            (self.start.data, 2),
            (self.back.data, 3),
            (i32::from(self.rt.data > 0.5), 4),
            (i32::from(self.lt.data > 0.5), 5),
            (self.f1.data, 6),
            (self.f2.data, 7),
            (self.a.data, 8),
            (self.b.data, 9),
            (self.x.data, 10),
            (self.y.data, 11),
            (self.up.data, 12),
            (self.right.data, 13),
            (self.down.data, 14),
            (self.left.data, 15),
        ] {
            buttons |= ((value as u16) & 1) << bit;
        }
        RemoteData {
            buttons,
            lx: self.lx.data,
            rx: self.rx.data,
            ry: self.ry.data,
            ly: self.ly.data,
            ..RemoteData::default()
        }
        .to_bytes()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn packet_offsets_and_reserved_bytes_round_trip() {
        let packet = RemoteData {
            header: [0xfe, 0xef],
            buttons: 0xa55a,
            lx: 1.0,
            rx: -1.0,
            ry: 0.5,
            l2: 0.75,
            ly: -0.5,
            reserved: [0x5a; 16],
        };
        let bytes = packet.to_bytes();
        assert_eq!(&bytes[..4], &[0xfe, 0xef, 0x5a, 0xa5]);
        assert_eq!(&bytes[4..8], &[0, 0, 0x80, 0x3f]);
        assert_eq!(&bytes[20..24], &[0, 0, 0, 0xbf]);
        assert_eq!(RemoteData::from_bytes(&bytes), packet);
    }

    #[test]
    fn button_edges_click_interval_and_release_duration_follow_cpp() {
        let now = Instant::now();
        let mut button = Button::default();
        button.update_at(1, now);
        assert!(button.state.pressed && button.state.on_pressed);
        assert_eq!(button.state.click_count, 1);
        button.update_at(1, now + Duration::from_millis(100));
        assert!(!button.state.on_pressed);
        assert_eq!(button.state.pressed_time, Duration::from_millis(100));
        button.update_at(0, now + Duration::from_millis(120));
        assert!(button.state.on_released);
        assert_eq!(button.state.pressed_time, Duration::from_millis(100));
        button.update_at(1, now + Duration::from_millis(499));
        assert_eq!(button.state.click_count, 2);
        button.update_at(0, now + Duration::from_millis(500));
        button.update_at(1, now + Duration::from_millis(999));
        assert_eq!(button.state.click_count, 1);
        button.update_at(0, now + Duration::from_millis(1000));
        button.update_at(0, now + Duration::from_millis(1001));
        assert_eq!(button.state.pressed_time, Duration::ZERO);
    }

    #[test]
    fn axis_deadzone_smoothing_and_positive_threshold_follow_cpp() {
        let mut axis = Axis::default();
        axis.update(0.009);
        assert_eq!(axis.data, 0.0);
        axis.update(1.0);
        assert_eq!(axis.data, 0.03);
        axis.smooth = 1.0;
        axis.update(-1.0);
        assert!(!axis.state.pressed);
        axis.update(0.5);
        assert!(!axis.state.pressed);
        axis.update(0.5001);
        assert!(axis.state.on_pressed);
    }

    #[test]
    fn filtered_float_bits_match_cpp_reference() {
        // Captured by compiling the upstream unitree_joystick.hpp and reading
        // the IEEE-754 representation after each Axis update (clang++ C++17).
        let inputs = [0.009, 1.0, -1.0, 0.5, 1.0, 0.01, -0.005];
        let expected = [
            0x0000_0000,
            0x3cf5_c28f,
            0xba6b_edfa,
            0x3c67_74ee,
            0x3d33_021d,
            0x3d2e_dde7,
            0x3d29_9eed,
        ];
        let mut axis = Axis::default();
        for (input, expected) in inputs.into_iter().zip(expected) {
            axis.update(input);
            assert_eq!(axis.data.to_bits(), expected);
        }
    }

    #[test]
    fn all_wire_buttons_map_and_triggers_are_filtered() {
        let mut joystick = Joystick::default();
        joystick.extract(
            &RemoteData {
                buttons: u16::MAX,
                lx: 1.0,
                ly: -1.0,
                rx: 0.5,
                ry: -0.5,
                ..RemoteData::default()
            }
            .to_bytes(),
        );
        assert!(joystick.f1.state.pressed && joystick.f2.state.pressed);
        assert_eq!(joystick.lt.data, 0.03);
        assert!(!joystick.lt.state.pressed);
        let output = RemoteData::from_bytes(&joystick.combine());
        assert_eq!(output.buttons, !0x30_u16);
        assert_eq!(output.lx, 0.03);
        assert_eq!(output.ly, -0.03);
        joystick.lt.smooth = 1.0;
        joystick.rt.smooth = 1.0;
        joystick.extract(
            &RemoteData {
                buttons: u16::MAX,
                ..RemoteData::default()
            }
            .to_bytes(),
        );
        assert_eq!(
            RemoteData::from_bytes(&joystick.combine()).buttons,
            u16::MAX
        );
    }
}
