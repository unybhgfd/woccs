use std::marker::PhantomData;

pub struct Module {
    bindings_cnt: u8,
}

impl Module {}

pub trait ExprType {}
pub mod ty {
    use super::ExprType;
    use std::marker::PhantomData;

    pub mod vec_size {
        pub trait VecSize {}

        pub struct Bi {}
        impl VecSize for Bi {}
        pub struct Tri {}
        impl VecSize for Tri {}
        pub struct Quad {}
        impl VecSize for Quad {}
    }
    pub use vec_size::VecSize;

    pub trait Arithmetic {}
    macro_rules! register_arithmetic {
        ($($name:ident),+) => {
            $(
                pub struct $name {}
                impl Arithmetic for $name {}
                impl ExprType for $name {}
            )+
        };
    }
    register_arithmetic!(F16, F32, U32, I32, Bool);

    pub struct Vec<S: VecSize, T: Arithmetic> {
        phantom_t: PhantomData<T>,
        phantom_s: PhantomData<S>
    }
    impl<S: VecSize, T: Arithmetic> ExprType for Vec<S, T> {}


    pub struct Array<T: Arithmetic> {
        phantom: PhantomData<T>
    }
}

pub struct Expr<T: ExprType> {
    _TODO: PhantomData<T>,
}
