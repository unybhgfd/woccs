use naga::ir::Scalar;
use std::fmt::Debug;
use std::rc::Rc;

use uuid::Uuid;

pub enum NodeData {
    OpCall(BasicOp, Vec<Rc<TensorNode>>),
    PlaceHolder,
}

#[derive(Debug)]
pub enum DimData {
    Constant(usize),
    Symbol(Uuid, Option<String>),
    Add(Rc<Self>, Rc<Self>),
    Mul(Rc<Self>, Rc<Self>),
}

// pub trait Backend: Debug {
// }
//
// pub trait RealDType {
//     fn get_size(&self) -> usize;
//     fn is_floating_point(&self) -> usize;
//     fn can_cast_to(&self, other: Box<dyn RealDType>) -> bool;
//     fn name(&self) -> String;
// }
//
// pub enum DType {
//     Bool,
//     Real(Box<dyn RealDType>)
// }

/// 计算图节点
pub struct TensorNode {
    pub name: Option<String>,
    uuid: Uuid,
    dtype: Scalar,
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
