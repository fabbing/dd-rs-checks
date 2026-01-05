use crate::sink::Sink;
use crate::{Mapping, Result};

pub type InitCfg = Mapping;
pub type InstanceCfg = Mapping;

pub trait Check<'a, S: Sink> {
    fn build(sink: &'a S, init_cfg: &InitCfg, instance_cfg: &InstanceCfg) -> impl Check<'a, S>;
    fn run(&mut self) -> impl std::future::Future<Output = Result<()>> + Send + Sync;
}
