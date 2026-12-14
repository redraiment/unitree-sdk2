//! XCDR1 样本生成与编码。
//!
//! 样本算法必须与 `src/testing/idl.rs` 的 `Sample` 实现保持同一契约：
//! 生成物里的测试会用后者重新编码并与这里产出的夹具比对。

use super::Result;
use super::idl::Catalog;
use super::idl::Primitive;
use super::idl::Type;

/// 样本值。结构体与数组统一用 `List` 表示，元素顺序即字段声明顺序。
pub(crate) enum Value {
    Bool(bool),
    Unsigned(u64),
    Signed(i64),
    F32(f64),
    F64(f64),
    Text(String),
    List(Vec<Value>),
}

pub(crate) fn fixture(catalog: &Catalog, typename: &str) -> Result<Vec<u8>> {
    let ty = Type::Struct(typename.to_string());
    let mut seed = 0;
    let value = sample(catalog, &ty, &mut seed)?;
    let mut data = Vec::new();
    encode(catalog, &ty, &value, &mut data)?;
    Ok(data)
}

pub(crate) fn sample(catalog: &Catalog, ty: &Type, seed: &mut u64) -> Result<Value> {
    match ty {
        Type::Struct(typename) => {
            let message = catalog.message(typename)?;
            let mut values = Vec::with_capacity(message.fields.len());
            for field in &message.fields {
                values.push(sample(catalog, &field.ty, seed)?);
            }
            Ok(Value::List(values))
        }
        Type::Array(inner, count) => {
            let mut values = Vec::with_capacity(*count);
            for _ in 0..*count {
                values.push(sample(catalog, inner, seed)?);
            }
            Ok(Value::List(values))
        }
        Type::Sequence(inner) => {
            let mut values = Vec::with_capacity(3);
            for _ in 0..3 {
                values.push(sample(catalog, inner, seed)?);
            }
            Ok(Value::List(values))
        }
        Type::Text => {
            *seed += 1;
            Ok(Value::Text(format!("Unitree-{}-机器人", *seed)))
        }
        Type::Primitive(primitive) => {
            *seed += 1;
            Ok(scalar(*primitive, *seed))
        }
    }
}

fn scalar(primitive: Primitive, seed: u64) -> Value {
    match primitive {
        Primitive::Bool => Value::Bool(seed % 2 == 1),
        Primitive::F32 => Value::F32(seed as f64 * 0.25 - 17.5),
        Primitive::F64 => Value::F64(seed as f64 * 0.125 - 71.25),
        _ if primitive.is_unsigned() => {
            let mask = width_mask(primitive.bits());
            Value::Unsigned(seed.wrapping_mul(131).wrapping_add(17) & mask)
        }
        _ => {
            let mask = width_mask(primitive.bits());
            let raw = (seed.wrapping_mul(113).wrapping_add(29) & mask) as i128;
            let half = 1i128 << (primitive.bits() - 1);
            Value::Signed((raw - half) as i64)
        }
    }
}

fn width_mask(bits: u32) -> u64 {
    if bits >= 64 {
        u64::MAX
    } else {
        (1u64 << bits) - 1
    }
}

fn encode(catalog: &Catalog, ty: &Type, value: &Value, data: &mut Vec<u8>) -> Result<()> {
    match ty {
        Type::Primitive(primitive) => encode_primitive(*primitive, value, data),
        Type::Text => {
            let Value::Text(text) = value else {
                return Err(mismatch());
            };
            let mut raw = text.clone().into_bytes();
            raw.push(0);
            align(data, 4);
            data.extend_from_slice(&(raw.len() as u32).to_le_bytes());
            data.extend_from_slice(&raw);
            Ok(())
        }
        Type::Array(inner, _) => {
            let Value::List(values) = value else {
                return Err(mismatch());
            };
            for value in values {
                encode(catalog, inner, value, data)?;
            }
            Ok(())
        }
        Type::Sequence(inner) => {
            let Value::List(values) = value else {
                return Err(mismatch());
            };
            align(data, 4);
            data.extend_from_slice(&(values.len() as u32).to_le_bytes());
            for value in values {
                encode(catalog, inner, value, data)?;
            }
            Ok(())
        }
        Type::Struct(typename) => {
            let Value::List(values) = value else {
                return Err(mismatch());
            };
            let message = catalog.message(typename)?;
            for (field, value) in message.fields.iter().zip(values) {
                encode(catalog, &field.ty, value, data)?;
            }
            Ok(())
        }
    }
}

fn encode_primitive(primitive: Primitive, value: &Value, data: &mut Vec<u8>) -> Result<()> {
    align(data, primitive.width());
    match primitive {
        Primitive::Bool => {
            let Value::Bool(flag) = value else {
                return Err(mismatch());
            };
            data.push(u8::from(*flag));
        }
        Primitive::F32 => {
            let Value::F32(number) = value else {
                return Err(mismatch());
            };
            data.extend_from_slice(&(*number as f32).to_le_bytes());
        }
        Primitive::F64 => {
            let Value::F64(number) = value else {
                return Err(mismatch());
            };
            data.extend_from_slice(&number.to_le_bytes());
        }
        _ if primitive.is_unsigned() => {
            let Value::Unsigned(number) = value else {
                return Err(mismatch());
            };
            data.extend_from_slice(&number.to_le_bytes()[..primitive.width()]);
        }
        _ => {
            let Value::Signed(number) = value else {
                return Err(mismatch());
            };
            data.extend_from_slice(&number.to_le_bytes()[..primitive.width()]);
        }
    }
    Ok(())
}

fn align(data: &mut Vec<u8>, width: usize) {
    while data.len() % width != 0 {
        data.push(0);
    }
}

fn mismatch() -> String {
    "样本值类型与字段类型不一致".to_string()
}
