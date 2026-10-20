//! Unitree's word-oriented CRC-32 and CRC-16/MODBUS checksums.
//!
//! Low-level message CRCs cover the little-endian, four-byte-aligned C++
//! memory layout, excluding the trailing `crc` field. This is different from
//! both the DDS CDR stream and the reflected CRC-32 used by ZIP/Ethernet.
//! Padding is explicitly zeroed; Rust object memory is never inspected.

const CRC32_POLYNOMIAL: u32 = 0x04c1_1db7;

const fn crc32_table() -> [u32; 256] {
    let mut table = [0; 256];
    let mut index = 0;
    while index < 256 {
        let mut crc = (index as u32) << 24;
        let mut bit = 0;
        while bit < 8 {
            crc = if crc & 0x8000_0000 != 0 {
                (crc << 1) ^ CRC32_POLYNOMIAL
            } else {
                crc << 1
            };
            bit += 1;
        }
        table[index] = crc;
        index += 1;
    }
    table
}

const CRC32_TABLE: [u32; 256] = crc32_table();

fn update_word(mut crc: u32, word: u32) -> u32 {
    for byte in word.to_be_bytes() {
        crc = (crc << 8) ^ CRC32_TABLE[((crc >> 24) as u8 ^ byte) as usize];
    }
    crc
}

/// Compute the checksum used by C++ `crc32_core`, with initial value
/// `0xffff_ffff`, polynomial `0x04c11db7`, and no final XOR.
///
/// Each input word is processed most-significant bit first. When starting
/// from a robot packet's bytes, decode each word as little endian first.
pub fn crc32_words(words: &[u32]) -> u32 {
    words
        .iter()
        .fold(u32::MAX, |crc, &word| update_word(crc, word))
}

/// Compute the CRC-16/MODBUS checksum used by C++ `crc16_core`.
pub fn crc16(bytes: &[u8]) -> u16 {
    let mut crc = u16::MAX;
    for &byte in bytes {
        crc ^= u16::from(byte);
        for _ in 0..8 {
            crc = if crc & 1 != 0 {
                (crc >> 1) ^ 0xa001
            } else {
                crc >> 1
            };
        }
    }
    crc
}

#[cfg(any(
    feature = "go2",
    feature = "b2",
    feature = "h1",
    feature = "a2",
    feature = "as2",
    feature = "g1",
    feature = "h2",
    feature = "r1"
))]
mod message_crc {
    use super::update_word;

    /// Streams the packed C++ layout without allocating an intermediate buffer.
    struct Writer {
        crc: u32,
        word: [u8; 4],
        len: usize,
    }

    impl Writer {
        fn new() -> Self {
            Self {
                crc: u32::MAX,
                word: [0; 4],
                len: 0,
            }
        }

        fn bytes(&mut self, bytes: &[u8]) {
            for &byte in bytes {
                self.word[self.len % 4] = byte;
                self.len += 1;
                if self.len.is_multiple_of(4) {
                    self.crc = update_word(self.crc, u32::from_le_bytes(self.word));
                }
            }
        }

        fn align(&mut self, alignment: usize) {
            while !self.len.is_multiple_of(alignment) {
                self.bytes(&[0]);
            }
        }

        fn finish(self) -> u32 {
            debug_assert!(self.len.is_multiple_of(4));
            self.crc
        }
    }

    trait MemoryValue {
        const ALIGN: usize;
        fn write(&self, writer: &mut Writer);
    }

    macro_rules! primitive {
        ($($ty:ty),*) => {$(
            impl MemoryValue for $ty {
                const ALIGN: usize = size_of::<Self>();
                fn write(&self, writer: &mut Writer) {
                    writer.align(Self::ALIGN);
                    writer.bytes(&self.to_le_bytes());
                }
            }
        )*};
    }
    primitive!(u8, u16, u32, i16, i32, f32);

    impl<T: MemoryValue, const N: usize> MemoryValue for [T; N] {
        const ALIGN: usize = T::ALIGN;
        fn write(&self, writer: &mut Writer) {
            for value in self {
                value.write(writer);
            }
        }
    }

    macro_rules! memory_struct {
        ($ty:ty, $alignment:expr, $($field:ident),+ $(,)?) => {
            impl MemoryValue for $ty {
                const ALIGN: usize = $alignment;
                fn write(&self, writer: &mut Writer) {
                    writer.align(Self::ALIGN);
                    $(self.$field.write(writer);)+
                    writer.align(Self::ALIGN);
                }
            }
        };
    }

    macro_rules! low_message {
        ($ty:ty, $size:expr, $($field:ident),+ $(,)?) => {
            impl $ty {
                /// Checksum over the C++ packet layout, excluding `crc`.
                /// This operation does not allocate.
                pub fn compute_crc(&self) -> u32 {
                    let mut writer = Writer::new();
                    $(self.$field.write(&mut writer);)+
                    writer.align(4);
                    debug_assert_eq!(writer.len, $size - 4);
                    writer.finish()
                }

                /// Update the trailing checksum after changing a command.
                pub fn update_crc(&mut self) {
                    self.crc = self.compute_crc();
                }

                /// Verify the checksum received with a low-level message.
                pub fn verify_crc(&self) -> bool {
                    self.crc == self.compute_crc()
                }
            }
        };
    }

    #[cfg(any(
        feature = "go2",
        feature = "b2",
        feature = "h1",
        feature = "a2",
        feature = "as2",
        feature = "g1"
    ))]
    mod go {
        use super::*;
        use crate::idl::go2::*;

        memory_struct!(BmsCmd, 1, off, reserve);
        memory_struct!(
            BmsState,
            4,
            version_high,
            version_low,
            status,
            soc,
            current,
            cycle,
            bq_ntc,
            mcu_ntc,
            cell_vol
        );
        memory_struct!(
            ImuState,
            4,
            quaternion,
            gyroscope,
            accelerometer,
            rpy,
            temperature
        );
        memory_struct!(MotorCmd, 4, mode, q, dq, tau, kp, kd, reserve);
        memory_struct!(
            MotorState,
            4,
            mode,
            q,
            dq,
            ddq,
            tau_est,
            q_raw,
            dq_raw,
            ddq_raw,
            temperature,
            lost,
            reserve
        );
        low_message!(
            LowCmd,
            812,
            head,
            level_flag,
            frame_reserve,
            sn,
            version,
            bandwidth,
            motor_cmd,
            bms_cmd,
            wireless_remote,
            led,
            fan,
            gpio,
            reserve
        );
        low_message!(
            LowState,
            1180,
            head,
            level_flag,
            frame_reserve,
            sn,
            version,
            bandwidth,
            imu_state,
            motor_state,
            bms_state,
            foot_force,
            foot_force_est,
            tick,
            wireless_remote,
            bit_flag,
            adc_reel,
            temperature_ntc1,
            temperature_ntc2,
            power_v,
            power_a,
            fan_frequency,
            reserve
        );
    }

    #[cfg(any(feature = "g1", feature = "h1", feature = "h2", feature = "r1"))]
    mod hg {
        use super::*;
        use crate::idl::hg::*;

        memory_struct!(
            ImuState,
            4,
            quaternion,
            gyroscope,
            accelerometer,
            rpy,
            temperature
        );
        memory_struct!(MotorCmd, 4, mode, q, dq, tau, kp, kd, reserve);
        memory_struct!(
            MotorState,
            4,
            mode,
            q,
            dq,
            ddq,
            tau_est,
            temperature,
            vol,
            sensor,
            motorstate,
            reserve
        );
        low_message!(LowCmd, 1004, mode_pr, mode_machine, motor_cmd, reserve);
        low_message!(
            LowState,
            2092,
            version,
            mode_pr,
            mode_machine,
            tick,
            imu_state,
            motor_state,
            wireless_remote,
            reserve
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn bitwise_reference(words: &[u32]) -> u32 {
        let mut crc = u32::MAX;
        for &word in words {
            let mut bit = 1_u32 << 31;
            for _ in 0..32 {
                crc = if crc & 0x8000_0000 != 0 {
                    (crc << 1) ^ CRC32_POLYNOMIAL
                } else {
                    crc << 1
                };
                if word & bit != 0 {
                    crc ^= CRC32_POLYNOMIAL;
                }
                bit >>= 1;
            }
        }
        crc
    }

    #[test]
    fn crc16_modbus_reference_vector() {
        assert_eq!(crc16(b"123456789"), 0x4b37);
        assert_eq!(crc16(&[]), 0xffff);
    }

    #[test]
    fn crc32_matches_cpp_bit_algorithm() {
        assert_eq!(crc32_words(&[]), u32::MAX);
        assert_eq!(crc32_words(&[u32::MAX]), 0);
        assert_eq!(crc32_words(&[0]), 0xc704_dd7b);
        let words: Vec<u32> = (0_u32..4096).map(|n| n.wrapping_mul(0x9e37_79b9)).collect();
        assert_eq!(crc32_words(&words), bitwise_reference(&words));
    }

    #[cfg(any(
        feature = "go2",
        feature = "b2",
        feature = "h1",
        feature = "a2",
        feature = "as2",
        feature = "g1"
    ))]
    #[test]
    fn go_packets_match_cpp_memory_sizes_and_exclude_crc() {
        let mut cmd = crate::idl::go2::LowCmd::default();
        assert_eq!(cmd.compute_crc(), crc32_words(&[0; 202]));
        cmd.head = [0xfe, 0xef];
        cmd.level_flag = 0xff;
        cmd.motor_cmd[19].q = -1.25;
        cmd.motor_cmd[19].mode = 1;
        cmd.gpio = 0xab;
        cmd.update_crc();
        assert!(cmd.verify_crc());
        cmd.crc ^= 1;
        assert!(!cmd.verify_crc());
        cmd.update_crc();
        cmd.motor_cmd[19].q += 0.125;
        assert!(!cmd.verify_crc());
        let state = crate::idl::go2::LowState::default();
        assert_eq!(state.compute_crc(), crc32_words(&[0; 294]));
    }

    #[cfg(any(feature = "g1", feature = "h1", feature = "h2", feature = "r1"))]
    #[test]
    fn hg_packets_match_cpp_memory_sizes_and_exclude_crc() {
        let mut cmd = crate::idl::hg::LowCmd::default();
        assert_eq!(cmd.compute_crc(), crc32_words(&[0; 250]));
        cmd.mode_machine = 4;
        cmd.motor_cmd[34].q = 17.25;
        cmd.update_crc();
        assert!(cmd.verify_crc());
        cmd.crc = 0;
        assert!(!cmd.verify_crc());
        cmd.update_crc();
        cmd.reserve[3] ^= 0x80;
        assert!(!cmd.verify_crc());
        let state = crate::idl::hg::LowState::default();
        assert_eq!(state.compute_crc(), crc32_words(&[0; 522]));
    }

    #[cfg(any(
        feature = "go2",
        feature = "b2",
        feature = "h1",
        feature = "a2",
        feature = "as2",
        feature = "g1",
        feature = "h2",
        feature = "r1"
    ))]
    macro_rules! cpp_crc_fixture {
        ($message:ty, $path:literal, $crc:expr) => {{
            use crate::idl::test_support::Sample;
            let mut message = <$message>::sample(&mut 0);
            let bytes = include_bytes!($path);
            let words: Vec<_> = bytes[..bytes.len() - 4]
                .chunks_exact(4)
                .map(|chunk| u32::from_le_bytes(chunk.try_into().unwrap()))
                .collect();
            // The bytes and expected checksum came from compiling the actual
            // upstream C++ classes and calling their crc32_core function.
            assert_eq!(crc32_words(&words), $crc);
            assert_eq!(message.compute_crc(), $crc);
            message.update_crc();
            assert!(message.verify_crc());
        }};
    }

    #[cfg(any(
        feature = "go2",
        feature = "b2",
        feature = "h1",
        feature = "a2",
        feature = "as2",
        feature = "g1"
    ))]
    #[test]
    fn populated_go_packets_match_upstream_cpp_crc() {
        cpp_crc_fixture!(
            crate::idl::go2::LowCmd,
            "idl/fixtures/go2/LowCmd.memory",
            0xed27_d753
        );
        cpp_crc_fixture!(
            crate::idl::go2::LowState,
            "idl/fixtures/go2/LowState.memory",
            0x13c8_3a78
        );
    }

    #[cfg(any(feature = "g1", feature = "h1", feature = "h2", feature = "r1"))]
    #[test]
    fn populated_hg_packets_match_upstream_cpp_crc() {
        cpp_crc_fixture!(
            crate::idl::hg::LowCmd,
            "idl/fixtures/hg/LowCmd.memory",
            0x1dc9_c092
        );
        cpp_crc_fixture!(
            crate::idl::hg::LowState,
            "idl/fixtures/hg/LowState.memory",
            0xeb61_28bb
        );
    }
}
