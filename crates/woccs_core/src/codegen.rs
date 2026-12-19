use std::rc::Rc;

pub enum ScalarType {
    F16,
    F32,
    U32,
    I32,
    Bool,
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

pub struct Module {
    binding_cnt: u8,
    pub buffers: Vec<Rc<Buffer>>,
}

pub struct Buffer {
    pub ty: ScalarType,
}

pub struct Function {
    pub from: Rc<Module>,
}

/// 标量表达式，所有运算支持向量化
pub struct ScalarExpr {
    pub ty: ScalarType,
    pub from: Rc<Function>,
}
