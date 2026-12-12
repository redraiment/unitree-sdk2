//! 通用校验和与摘要算法（CRC-32 与 CRC-16/MODBUS）。

pub(crate) const CRC32_POLYNOMIAL: u32 = 0x04c1_1db7;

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

pub(crate) fn crc32_update_word(mut crc: u32, word: u32) -> u32 {
    for byte in word.to_be_bytes() {
        crc = (crc << 8) ^ CRC32_TABLE[((crc >> 24) as u8 ^ byte) as usize];
    }
    crc
}

/// 计算按字处理的 CRC-32 校验和：初始值为 `0xffff_ffff`，
/// 多项式为 `0x04c11db7`，不执行最终异或。
///
/// 每个输入字从最高有效位开始处理。若输入为小端字节序列，
/// 应先按小端序解码各个字。
pub fn crc32_words(words: &[u32]) -> u32 {
    words
        .iter()
        .fold(u32::MAX, |crc, &word| crc32_update_word(crc, word))
}

/// 计算 CRC-16/MODBUS 校验和。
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

#[cfg(test)]
mod tests {
    use super::CRC32_POLYNOMIAL;
    use super::crc16;
    use super::crc32_words;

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
    fn crc32_matches_bitwise_reference() {
        assert_eq!(crc32_words(&[]), u32::MAX);
        assert_eq!(crc32_words(&[u32::MAX]), 0);
        assert_eq!(crc32_words(&[0]), 0xc704_dd7b);
        let words: Vec<u32> = (0_u32..4096).map(|n| n.wrapping_mul(0x9e37_79b9)).collect();
        assert_eq!(crc32_words(&words), bitwise_reference(&words));
    }
}
