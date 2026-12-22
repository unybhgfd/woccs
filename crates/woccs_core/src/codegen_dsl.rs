use std::{collections::HashMap, rc::Rc};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ScalarType {
    F16,
    F32,
    U32,
    I32,
    Bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VectorSize {
    Bi = 2,
    Tri = 3,
    Quad = 4,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ArrayType(ScalarType);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Type {
    Scalar(ScalarType),
    Vec(ScalarType, VectorSize),
    Array(ScalarType),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UniformParamType {
    Scalar(ScalarType),
    Vec(ScalarType, VectorSize),
}

impl Into<Type> for UniformParamType {
    fn into(self) -> Type {
        match self {
            UniformParamType::Scalar(ty) => Type::Scalar(ty),
            UniformParamType::Vec(ty, size) => Type::Vec(ty, size),
        }
    }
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
    buffers: Vec<Rc<Buffer>>,
    uniform: Rc<Uniform>,
}

pub struct Buffer {
    name: String,
    ty: ScalarType,
    at_module: u8,
}

pub struct Uniform {
    name: String,
    data: HashMap<String, UniformParamType>,
}

pub struct Function {
    name: String,
}

pub struct KernelFunction {
    pub f: Function,
}

pub struct LocalExpr {
    ty: Type,
}

pub struct Block {}

#[cfg(test)]
mod tests {
    struct D {
        a: u8,
    }

    impl D {
        pub fn new(val: u8) -> Self {
            println!("D({val}): new");
            return Self { a: val };
        }

        pub fn end(self) {
            println!("D({}): end", self.a)
        }

        pub fn hello(&mut self) -> u8 {
            println!("D({}): start hello", self.a);
            print!("D({}) -> ", self.a);
            let result = 67u8 ^ self.a;
            self.a = result ^ 114u8;
            println!("D({})", self.a);
            println!("D({}): end hello", self.a);
            return result;
        }
    }

    impl Drop for D {
        fn drop(&mut self) {
            println!("D({}): drop", self.a);
        }
    }

    fn foo<F>(val: u8, func: F) -> ()
    where
        F: FnOnce(&mut D) -> (),
    {
        let mut d = D::new(val);
        println!("foo: start calling");
        func(&mut d);
        println!("foo: end calling");
        d.end();
    }

    #[test]
    fn bar() {
        foo(91, |x| {
            println!("bar: start lambda");
            x.hello();
            // x.end(); // cannot move out of `*x` which is behind a mutable reference
            println!("bar: end lambda");
        })
    }
}
