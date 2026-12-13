//! 宇树底层数据包的 CRC 校验封装。
//!
//! 底层消息的 CRC 覆盖小端、四字节对齐的 C++ 内存布局，不含末尾的 `crc` 字段。
//! 这既不同于 DDS CDR 数据流，也不同于 ZIP/Ethernet 使用的反射式 CRC-32。
//! 填充字节显式置零；不会读取 Rust 对象的原始内存。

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
    use crate::runtime::digest::crc32_update_word;

    /// 流式处理紧凑的 C++ 布局，无需分配中间缓冲区。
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
                    self.crc = crc32_update_word(self.crc, u32::from_le_bytes(self.word));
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
                /// 对 C++ 数据包布局计算校验和，不含 `crc`。
                /// 此操作不分配内存。
                pub fn compute_crc(&self) -> u32 {
                    let mut writer = Writer::new();
                    $(self.$field.write(&mut writer);)+
                    writer.align(4);
                    debug_assert_eq!(writer.len, $size - 4);
                    writer.finish()
                }

                /// 修改指令后更新末尾的校验和。
                pub fn update_crc(&mut self) {
                    self.crc = self.compute_crc();
                }

                /// 验证底层消息携带的校验和。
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
        use super::MemoryValue;
        use super::Writer;
        use crate::protocol::idl::go2::BmsCmd;
        use crate::protocol::idl::go2::BmsState;
        use crate::protocol::idl::go2::ImuState;
        use crate::protocol::idl::go2::LowCmd;
        use crate::protocol::idl::go2::LowState;
        use crate::protocol::idl::go2::MotorCmd;
        use crate::protocol::idl::go2::MotorState;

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
        use super::MemoryValue;
        use super::Writer;
        use crate::protocol::idl::hg::ImuState;
        use crate::protocol::idl::hg::LowCmd;
        use crate::protocol::idl::hg::LowState;
        use crate::protocol::idl::hg::MotorCmd;
        use crate::protocol::idl::hg::MotorState;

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

#[cfg(all(
    test,
    any(
        feature = "go2",
        feature = "b2",
        feature = "h1",
        feature = "a2",
        feature = "as2",
        feature = "g1",
        feature = "h2",
        feature = "r1"
    )
))]
mod tests {
    use crate::runtime::digest::crc32_words;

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
        let mut cmd = crate::protocol::idl::go2::LowCmd::default();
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
        let state = crate::protocol::idl::go2::LowState::default();
        assert_eq!(state.compute_crc(), crc32_words(&[0; 294]));
    }

    #[cfg(any(feature = "g1", feature = "h1", feature = "h2", feature = "r1"))]
    #[test]
    fn hg_packets_match_cpp_memory_sizes_and_exclude_crc() {
        let mut cmd = crate::protocol::idl::hg::LowCmd::default();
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
        let state = crate::protocol::idl::hg::LowState::default();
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
            use crate::testing::idl::Sample;
            let mut message = <$message>::sample(&mut 0);
            let bytes = include_bytes!($path);
            let words: Vec<_> = bytes[..bytes.len() - 4]
                .chunks_exact(4)
                .map(|chunk| u32::from_le_bytes(chunk.try_into().unwrap()))
                .collect();
            // 字节数据及预期校验和来自编译真实的上游 C++ 类，
            // 并调用其 crc32_core 函数的结果。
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
            crate::protocol::idl::go2::LowCmd,
            "generated/fixtures/go2/LowCmd.memory",
            0xed27_d753
        );
        cpp_crc_fixture!(
            crate::protocol::idl::go2::LowState,
            "generated/fixtures/go2/LowState.memory",
            0x13c8_3a78
        );
    }

    #[cfg(any(feature = "g1", feature = "h1", feature = "h2", feature = "r1"))]
    #[test]
    fn populated_hg_packets_match_upstream_cpp_crc() {
        cpp_crc_fixture!(
            crate::protocol::idl::hg::LowCmd,
            "generated/fixtures/hg/LowCmd.memory",
            0x1dc9_c092
        );
        cpp_crc_fixture!(
            crate::protocol::idl::hg::LowState,
            "generated/fixtures/hg/LowState.memory",
            0xeb61_28bb
        );
    }
}
