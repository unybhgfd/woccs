use naga::ir::Scalar;
use std::fmt::Debug;
use std::rc::Rc;
use uuid::Uuid;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ScalarType {
    Bool,
    F16,
    F32,
    U32,
    I32,
}

impl ScalarType {
    /// 所占字节数
    pub fn get_size(&self) -> u8 {
        match &self {
            Self::Bool => 1,
            Self::F16 => 2,
            Self::U32 | Self::I32 | Self::F32 => 4,
        }
    }
}

pub enum NodeData {
    OpCall(BasicOp, Vec<Rc<TensorNode>>),
    PlaceHolder,
}

// 动态维度
#[derive(Debug)]
pub enum DimData {
    Constant(usize),
    Symbol(Uuid, Option<String>),
    Add(Rc<Self>, Rc<Self>),
    Mul(Rc<Self>, Rc<Self>),
}

/// 计算图节点
pub struct TensorNode {
    name: Option<String>,
    uuid: Uuid,
    dtype: Scalar,
    data: NodeData,

    shape: Vec<DimData>,
    stride: Vec<DimData>,
}

impl TensorNode {
    // pub fn flatten_idx(todo!())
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
    Others(Box<dyn BasicOperator>),
}

pub trait BasicElementWiseOp {
    fn return_type(&self) -> ScalarType;
}

pub trait BasicOperator {
    fn infer_shape(&self) -> Vec<DimData>;
}
