use naga::Handle;
use std::rc::Rc;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ScalarType {
    F16,
    F32,
    U32,
    I32,
    Bool,
}

pub use naga::VectorSize;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ArrayType(ScalarType);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Type {
    Scalar(ScalarType),
    Vec(ScalarType, VectorSize),
    Array(ArrayType),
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

    pub fn to_ir(&self) -> naga::Scalar {
        return match &self {
            ScalarType::F16 => naga::Scalar::F16,
            ScalarType::F32 => naga::Scalar::F32,
            ScalarType::U32 => naga::Scalar::U32,
            ScalarType::I32 => naga::Scalar::I32,
            ScalarType::Bool => naga::Scalar::BOOL,
        };
    }
}

pub struct Module {
    binding_cnt: u8,
    buffers: Vec<Rc<Buffer>>,
    inner: naga::Module,
}

pub struct Buffer {
    name: String,
    ty: ScalarType,
    // from: Rc<Module>,
    handle: Handle<naga::GlobalVariable>,
}

pub struct Function {
    name: String,
    inner: naga::Function,
    // from: Rc<Module>,
}

pub struct KernelFunction {
    pub f: Function,
}

pub struct LocalExpr {
    ty: Type,
    // from: Rc<Function>,
    handle: Handle<naga::Expression>,
}

pub struct Block {
    inner: naga::Block,
}

impl Module {
    pub fn get_ty(&mut self, ty: Type) -> Handle<naga::Type> {
        return match ty {
            Type::Scalar(ty) => self.inner.types.insert(
                naga::Type {
                    name: None,
                    inner: naga::TypeInner::Scalar(ty.to_ir()),
                },
                naga::Span::default(),
            ),
            Type::Vec(ty, size) => self.inner.types.insert(
                naga::Type {
                    name: None,
                    inner: naga::TypeInner::Vector {
                        size,
                        scalar: ty.to_ir(),
                    },
                },
                naga::Span::default(),
            ),
            Type::Array(ty) => {
                let base_ty = self.get_ty(Type::Scalar(ty.0));
                self.inner.types.insert(
                    naga::Type {
                        name: None,
                        inner: naga::TypeInner::Array {
                            size: naga::ArraySize::Dynamic,
                            base: base_ty,
                            stride: naga::Scalar::F32.width.into(),
                        },
                    },
                    naga::Span::default(),
                )
            }
        };
    }

    fn new_buffer_default_name(&self) -> String {
        "unnamed_buffer_".to_string() + self.buffers.len().to_string().as_str()
    }

    pub fn new_buffer(&mut self, ty: ScalarType, name: Option<String>) -> Rc<Buffer> {
        let ir = naga::GlobalVariable {
            name: name.clone(),
            space: naga::AddressSpace::Storage {
                access: naga::StorageAccess::LOAD | naga::StorageAccess::STORE,
            },
            binding: Some(naga::ResourceBinding {
                group: 0,
                binding: self.binding_cnt as u32,
            }),
            init: None,
            memory_decorations: naga::MemoryDecorations::empty(),
            ty: self.get_ty(Type::Scalar(ty.clone())),
        };
        self.binding_cnt += 1;
        let result = Buffer {
            handle: self
                .inner
                .global_variables
                .append(ir, naga::Span::default()),
            name: name.unwrap_or(self.new_buffer_default_name()),
            ty,
        };
        let result = Rc::new(result);
        self.buffers.push(result.clone());
        result
    }
}

fn check_need_emit(expr: &naga::Expression) -> bool {
    match expr {
        naga::Expression::FunctionArgument(_) => false,
        naga::Expression::GlobalVariable(_) => false,
        naga::Expression::Constant(_) => false,
        naga::Expression::Literal(_) => false,
        naga::Expression::LocalVariable(_) => false,
        naga::Expression::CallResult(_) => false,
        _ => true,
    }
}

impl Function {
    pub fn local(&mut self, b: Buffer) {
        todo!()
    }

    pub fn emit(&mut self, expr: naga::Expression) {
        let need_emit = check_need_emit(&expr);
        let result = self.inner.expressions.append(expr, naga::Span::default());
        if need_emit {
            let idx: u32 = result.index().try_into().unwrap();
            let range = naga::Range::from_index_range(idx..(idx + 1), &self.inner.expressions);
            self.inner
                .body
                .push(naga::Statement::Emit(range), naga::Span::default());
        }
    }

    pub fn if_<F>(&mut self, cond: LocalExpr, func: F)
    where
        F: FnOnce(&mut Block) -> (),
    {
        let mut block = Block {
            inner: naga::Block::new(),
        };
        func(&mut block);
        block.end(self);
    }
}

// impl KernelFunction {}

impl LocalExpr {}

impl Block {
    fn end(self, target: &mut Function) {
        todo!()
    }
}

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
