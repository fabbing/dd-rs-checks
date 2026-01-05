use crate::*;

pub trait RustCheck: Send + Sync {
    fn new(init_config: Mapping, instance_config: Mapping) -> Self;

    fn run(&mut self) -> Result<()>;
    fn version(&self) -> &str;
}
