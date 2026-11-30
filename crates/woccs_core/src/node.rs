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
    ScalarConstant(ScalarConstValue),
    FunctionCall(Rc<Function>, Vec<Rc<Node>>),
}

pub enum DimData {
    Constant(usize),
    Symbol(Uuid, Option<String>),
    Add(Rc<Self>, Rc<Self>),
    Mul(Rc<Self>, Rc<Self>),
    Neg(Rc<Self>),
    Mod(Rc<Self>, Rc<Self>),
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

impl Node {
    fn is_valid(&self) -> Result<(), String> {
        assert_result!(self.shape.len() > 0, "张量阶数需要大于 0");
        assert_result!(
            self.shape.iter().all(|i| {
                if let DimData::Constant(val) = i {
                    return val >= &1usize;
                };
                return true;
            }),
            "不允许维度为 0"
        );
        match &self.data {
            NodeData::OpCall(op, parents) => {
                todo!()
            }
            NodeData::PlaceHolder => {}
            NodeData::ScalarConstant(val) => {
                assert_result!(val.ty() == self.dtype, "节点类型与常数类型不匹配");
            }
            NodeData::FunctionCall(func, parents) => {
                func.is_valid()?;
            }
        };
        Ok(())
    }
}

/// 基本的运算，提供前向和反向方法
pub enum BasicOp {
    ElementWise(Box<dyn BasicElementWiseOp>),
}

pub trait BasicElementWiseOp {
    fn return_type(&self);
}

/// 函数，基本运算的组合
pub struct Function {
    pub name: Option<String>,
    uuid: Uuid,
    pub(crate) params: Vec<Node>,
    pub(crate) result: Node,
}

impl Function {
    fn is_valid(&self) -> Result<(), String> {
        for i in &self.params {
            let NodeData::PlaceHolder = i.data else {
                return Err("输入节点应为 PlaceHolder".to_string());
            };
        }
        Ok(())
    }
}
