use std::rc::Rc;

use uuid::Uuid;

#[repr(u8)]
#[derive(PartialEq, Eq)]
pub enum ScalarTypeTags {
    I32,
    U32,
    F32,
    F16,
    Bool,
}

impl ScalarTypeTags {
    pub fn size(&self) -> usize {
        match self {
            Self::I32 => todo!(),
            Self::U32 => todo!(),
            Self::F32 => todo!(),
            Self::F16 => todo!(),
            Self::Bool => todo!(),
        }
    }
}

#[repr(u8)]
pub enum ScalarConstValue {
    I32(i32),
    U32(u32),
    F32(f32),
    /// f16 不稳定，使用 f32 储存
    F16(f32),
    Bool(bool),
}

impl ScalarConstValue {
    pub fn ty(&self) -> ScalarTypeTags {
        match self {
            Self::I32(_) => ScalarTypeTags::I32,
            Self::U32(_) => ScalarTypeTags::U32,
            Self::F32(_) => ScalarTypeTags::F32,
            Self::F16(_) => ScalarTypeTags::F16,
            Self::Bool(_) => ScalarTypeTags::Bool,
        }
    }
}

pub enum NodeData {
    OpCall(BasicOp, Vec<Rc<Node>>),
    PlaceHolder,
}

pub enum DimData {
    Constant(usize),
    Symbol(Uuid, Option<String>),
    Add(Rc<Self>, Rc<Self>),
    Mul(Rc<Self>, Rc<Self>),
}

/// 计算图节点
pub struct Node {
    pub name: Option<String>,
    uuid: Uuid,
    dtype: ScalarTypeTags,
    data: NodeData,

    shape: Vec<DimData>,
}

macro_rules! assert_result {
    ($cond:expr, $message:expr) => {
        if (!$cond) {
            return Err($message.into());
        }
    };
}

/// 基本的运算，提供前向和反向方法
pub enum BasicOp {
    ElementWise(Box<dyn BasicElementWiseOp>),
}

pub trait BasicElementWiseOp {
    fn return_type(&self);
}
