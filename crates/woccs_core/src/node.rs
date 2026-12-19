use naga::ir::Scalar;
use std::fmt::Debug;
use std::rc::Rc;
use uuid::Uuid;

use crate::codegen::ScalarType;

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
