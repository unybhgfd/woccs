mod emitter;
mod node;
mod scalar_codegen;

pub mod woccs_core {
    pub fn hello_world() {
        println!("hallo word")
    }
}

#[cfg(test)]
mod tests {
    use crate::woccs_core;

    #[test]
    fn hello() {
        woccs_core::hello_world();
    }
}
