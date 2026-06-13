use deno_core::Extension;
use std::sync::Arc;

#[derive(Clone)]
pub struct Extensions(pub Vec<Arc<dyn 'static + Fn() -> Extension>>);

unsafe impl Send for Extensions {}
unsafe impl Sync for Extensions {}