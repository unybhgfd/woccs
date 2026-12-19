#[derive(Debug)]
pub struct DTypeFloating {
    /// 总的字节数
    pub bytes: u8,

    /// 指数长度（比特）
    pub exponent: u8,

    /// 尾数长度（比特）
    pub mantissa: u8,
}

#[derive(Debug)]
pub enum ScalarDType {
    Floating(DTypeFloating),
    Unsigned(/* bytes */ u8),
    Signed(/* bytes */ u8),
    Bool,
}

const fn validate_floating(bytes: u8, e: u8, m: u8) -> ScalarDType {
    if (e as u32) + (m as u32) + 1 != (bytes as u32)*8 {
        panic!("浮点数不合法")
    }
    return ScalarDType::Floating(DTypeFloating {
        bytes,
        exponent: e,
        mantissa: m,
    });
}

impl ScalarDType {
    pub const F16: Self = validate_floating(2, 5, 10);
    pub const BF16: Self = validate_floating(2, 8, 7);
    pub const F32: Self = validate_floating(4, 8, 23);
    pub const U8: Self = Self::Unsigned(1);
    pub const U32: Self = Self::Unsigned(4);
    pub const I16: Self = Self::Signed(2);
    pub const I32: Self = Self::Signed(4);
    pub const I64: Self = Self::Signed(8);
}

pub trait Backend {
    fn support_dtype(dtype: ScalarDType) -> bool;
}
