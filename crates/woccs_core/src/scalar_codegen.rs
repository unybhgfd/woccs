//! 标量表达式，可生成 WGSL 代码，用于表示 EINNET 中的标量函数

use super::node::{ScalarConstant, ScalarType};

fn floating_wgsl(a: f32) -> String {
    if (a.is_normal()) {
        format!("{a}")
    } else {
        format!("bitcast<f32>({:#X})", a.to_bits())
    }
}

pub enum VecSize {
    Lane,
    VecN(u8),
}

pub trait ScalarOperators {
    fn wgsl_define(&self, lanes: u8) -> Option<String>;
    fn output_type(&self) -> ScalarType;
    fn wgsl_expr(&self, lanes: u8) -> String;
}

pub enum BuiltinUnaryOp {
    Not,
    Neg,
}

pub enum BuiltinBinaryOp {
    Add = 1,
    Sub,
    Mul,
    Div,
    Mod,
    // 位运算与 bool 类型运算不区分
    And,
    Or,
    Xor,

    ShiftLeft,
    ShiftRight,
    Equal,
    NotEqual,
    Less,
    LessEqual,
    Greater,
    GreaterEqual,
}

impl BuiltinUnaryOp {}

pub enum ExprNode {
    Constant(ScalarConstant),
    Unary(BuiltinUnaryOp),
    Binary(BuiltinBinaryOp),
    Operator(Box<dyn ScalarOperators>),
}

#[test]
fn _1() {
    const F: f64 = f64::from_bits(0x3cb0000000000000);
    let s = format!("{:02x}", F.to_bits());
    println!("{s}");
    println!("{F}");
    const A: f64 = 0.0000000000000002220446049250313;
    println!("{:#X}", A.to_bits());
}
