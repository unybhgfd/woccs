//! 标量表达式，可生成 WGSL 代码，用于表示 EINNET 中的标量函数

use std::rc::Rc;

use super::node::{ScalarConstant, ScalarType};

use thiserror::Error;

#[derive(Error, Debug)]
pub enum CodegenError {
    #[error("WGSL 运算或内置函数的输入类型不匹配")]
    BuiltinOpInputTypeMismatch,
}

pub trait ScalarOperators {
    fn wgsl_define(&self, lanes: u8) -> Option<String>;
    fn output_type(&self) -> Result<ScalarType, CodegenError>;
    fn wgsl_expr(&self, lanes: u8) -> String;
    fn get_output_type_and_check(&self) -> Result<ScalarType, CodegenError>;
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BuiltinUnaryOp {
    BoolNot,
    BitNot,
    Neg,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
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

impl BuiltinUnaryOp {
    fn str(&self) -> &'static str {
        match &self {
            BuiltinUnaryOp::BoolNot => "!",
            BuiltinUnaryOp::BitNot => "~",
            BuiltinUnaryOp::Neg => "-",
        }
    }
}

impl BuiltinBinaryOp {
    fn str(&self) -> &'static str {
        match &self {
            BuiltinBinaryOp::Add => "+",
            BuiltinBinaryOp::Sub => "-",
            BuiltinBinaryOp::Mul => "*",
            BuiltinBinaryOp::Div => "/",
            BuiltinBinaryOp::Mod => "%",
            BuiltinBinaryOp::And => "&",
            BuiltinBinaryOp::Or => "|",
            BuiltinBinaryOp::Xor => "^",
            BuiltinBinaryOp::ShiftLeft => "<<",
            BuiltinBinaryOp::ShiftRight => ">>",
            BuiltinBinaryOp::Equal => "==",
            BuiltinBinaryOp::NotEqual => "!=",
            BuiltinBinaryOp::Less => "<",
            BuiltinBinaryOp::LessEqual => "<=",
            BuiltinBinaryOp::Greater => ">",
            BuiltinBinaryOp::GreaterEqual => ">=",
        }
    }
}

pub enum ExprNode {
    Constant(ScalarConstant),
    Unary(BuiltinUnaryOp, Expr),
    Binary(BuiltinBinaryOp, Expr, Expr),
    Operator(Box<dyn ScalarOperators>),
    BufferIndex(Rc<Buffer>, Expr),
    FunctionArg(Rc<FunctionArg>),
}

pub struct Expr {
    node: Rc<ExprNode>,
    ty: ScalarType,
}

pub struct FunctionArg {
    name: String,
    ty: ScalarType,
}

pub struct Function {
    args: Vec<FunctionArg>,
    buffers: Vec<Buffer>,
}

pub struct Buffer {
    name: String,
    member_type: ScalarType,
}

impl ScalarType {
    fn wgsl(&self, size: u8) -> String {
        let type_suffix = match &self {
            Self::Bool => "<bool>",
            Self::F16 => "h",
            Self::F32 => "f",
            Self::U32 => "u",
            Self::I32 => "i",
        };
        return "vec".to_string() + size.to_string().as_str() + type_suffix;
    }
}

impl ScalarConstant {
    fn wgsl(&self, vec_size: u8) -> String {
        let val = match &self {
            ScalarConstant::Bool(a) => {
                if *a {
                    "true".to_string()
                } else {
                    "false".to_string()
                }
            }
            ScalarConstant::F16(a) => {
                if (a.is_normal()) {
                    format!("{a}h")
                } else {
                    format!("bitcast<f16>({:#X})", a.to_bits())
                }
            }
            ScalarConstant::F32(a) => {
                if (a.is_normal()) {
                    format!("{a}")
                } else {
                    format!("bitcast<f32>({:#X})", a.to_bits())
                }
            }
            ScalarConstant::U32(a) => {
                format!("{a}u")
            }
            ScalarConstant::I32(a) => {
                format!("{a}i")
            }
        };
        if vec_size > 1 {
            return self.ty().wgsl(vec_size) + "(" + val.as_str() + ")";
        } else {
            return val;
        }
    }
}

impl ExprNode {
    pub fn infer_type<const CHECK: bool>(&self) -> Result<ScalarType, CodegenError> {
        macro_rules! check_type_mismatch {
            ($e:expr, $($name:ident),+) => {
                if CHECK {
                    if !matches!($e.ty, $(ScalarType::$name)|+) {
                        return Err(CodegenError::BuiltinOpInputTypeMismatch)
                    }
                }
            };
        }

        // https://www.w3.org/TR/WGSL/#expressions
        match &self {
            ExprNode::Constant(a) => return Ok(a.ty()),
            ExprNode::Unary(op, a) => {
                if CHECK {
                    match &op {
                        BuiltinUnaryOp::BoolNot => {
                            check_type_mismatch!(a, Bool);
                        }
                        BuiltinUnaryOp::BitNot => {
                            check_type_mismatch!(a, I32, U32);
                        }
                        BuiltinUnaryOp::Neg => {
                            check_type_mismatch!(a, I32, F16, F32);
                        }
                    };
                }
                return Ok(a.ty);
            }
            ExprNode::Binary(op, lhs, rhs) => {
                if CHECK {
                    if !matches!(op, BuiltinBinaryOp::ShiftLeft | BuiltinBinaryOp::ShiftRight)
                        && lhs.ty != rhs.ty
                    {
                        return Err(CodegenError::BuiltinOpInputTypeMismatch);
                    }
                    match op {
                        BuiltinBinaryOp::Add
                        | BuiltinBinaryOp::Sub
                        | BuiltinBinaryOp::Mul
                        | BuiltinBinaryOp::Div
                        | BuiltinBinaryOp::Mod => {
                            check_type_mismatch!(lhs, I32, U32, F16, F32);
                        }
                        BuiltinBinaryOp::And | BuiltinBinaryOp::Or | BuiltinBinaryOp::Xor => {
                            check_type_mismatch!(lhs, I32, U32);
                        }
                        BuiltinBinaryOp::ShiftLeft | BuiltinBinaryOp::ShiftRight => {
                            check_type_mismatch!(lhs, I32, U32);
                            check_type_mismatch!(rhs, U32);
                        }
                        BuiltinBinaryOp::Equal | BuiltinBinaryOp::NotEqual => {}
                        BuiltinBinaryOp::Less
                        | BuiltinBinaryOp::LessEqual
                        | BuiltinBinaryOp::Greater
                        | BuiltinBinaryOp::GreaterEqual => {
                            check_type_mismatch!(lhs, I32, U32, F16, F32)
                        }
                    }
                }
                return Ok(match op {
                    BuiltinBinaryOp::Equal
                    | BuiltinBinaryOp::NotEqual
                    | BuiltinBinaryOp::Less
                    | BuiltinBinaryOp::LessEqual
                    | BuiltinBinaryOp::Greater
                    | BuiltinBinaryOp::GreaterEqual => ScalarType::Bool,
                    _ => lhs.ty,
                });
            }
            ExprNode::Operator(op) => {
                if CHECK {
                    return op.get_output_type_and_check();
                } else {
                    return op.output_type();
                }
            }
            ExprNode::BufferIndex(buffer, expr) => {
                check_type_mismatch!(expr, I32, U32);
                return Ok(buffer.member_type.clone());
            }
            ExprNode::FunctionArg(arg) => return Ok(arg.ty.clone()),
        };
    }
}

impl Expr {
    pub fn wgsl(&self, lanes: u8) -> String {
        match &*self.node {
            ExprNode::Constant(a) => a.wgsl(lanes),
            ExprNode::Unary(op, a) => op.str().to_string() + "(" + a.wgsl(lanes).as_str() + ")",
            ExprNode::Binary(op, lhs, rhs) => {
                "(".to_string()
                    + lhs.wgsl(lanes).as_str()
                    + ")"
                    + op.str()
                    + "("
                    + rhs.wgsl(lanes).as_str()
                    + ")"
            }
            ExprNode::Operator(op) => op.wgsl_expr(lanes),
            ExprNode::BufferIndex(buffer, idx) => {
                buffer.name.clone() + "[" + idx.wgsl(lanes).as_str() + "]"
            }
            ExprNode::FunctionArg(arg) => arg.name.clone(),
        }
    }

    pub fn is_valid<const RECURSIVE: bool>(&self) {}
}
