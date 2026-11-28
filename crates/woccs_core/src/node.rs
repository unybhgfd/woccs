use std::{
    f32::consts::E,
    mem::{discriminant, transmute},
    rc::Rc,
};

#[repr(u8)]
#[derive(PartialEq, Eq)]
pub enum ScalarTypeTags {
    I32,
    U32,
    F32,
    F16,
}

impl ScalarTypeTags {
    pub fn size(&self) -> usize {
        match self {
            Self::I32 => todo!(),
            Self::U32 => todo!(),
            Self::F32 => todo!(),
            Self::F16 => todo!(),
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
}

impl ScalarConstValue {
    pub fn ty(&self) -> ScalarTypeTags {
        match self {
            Self::I32(_) => ScalarTypeTags::I32,
            Self::U32(_) => ScalarTypeTags::U32,
            Self::F32(_) => ScalarTypeTags::F32,
            Self::F16(_) => ScalarTypeTags::F16,
        }
    }
}

pub enum NodeTags {
    OpCall(Rc<BasicOp>, Vec<Rc<Node>>),
    PlaceHolder,
    ScalarConstant(ScalarConstValue),
    FunctionCall(Rc<Function>, Vec<Rc<Node>>)
}

/// 计算图节点
pub struct Node {
    pub name: Option<String>,
    shape: Vec<usize>,
    dtype: ScalarTypeTags,
    data: NodeTags,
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
        match &self.data {
            NodeTags::OpCall(op, parents) => {
                todo!()
            }
            NodeTags::PlaceHolder => {}
            NodeTags::ScalarConstant(val) => {
                assert_result!(val.ty() == self.dtype, "节点类型与常数类型不匹配");
            }
            NodeTags::FunctionCall(func, parents) => {
                func.is_valid()?;
            },
        };
        Ok(())
    }
}

/// 基本的运算，提供前向和反向方法
pub struct BasicOp {
    pub is_element_wise: bool,
    // TODO
}

/// 函数，基本运算的组合
pub struct Function {
    pub name: Option<String>,
    pub(crate) params: Vec<Node>,
    pub(crate) result: Node,
}

impl Function {
    fn is_valid(&self) -> Result<(), String> {
        for i in &self.params {
            let NodeTags::PlaceHolder = i.data else {
                return Err("输入节点应为 PlaceHolder".to_string());
            };
        }
        Ok(())
    }
}
