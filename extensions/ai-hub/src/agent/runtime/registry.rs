//! Runtime registry (`AGT.RTR.210.203.COR`).

use std::sync::Arc;

use super::{LlamaCppRuntime, LmStudioRuntime, LocalRuntime, OllamaRuntime};

#[derive(Default)]
pub struct RuntimeRegistry {
    runtimes: Vec<Arc<dyn LocalRuntime>>,
}

impl RuntimeRegistry {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn with_builtins() -> Self {
        let mut reg = Self::new();
        reg.register(Arc::new(OllamaRuntime::default()));
        reg.register(Arc::new(LlamaCppRuntime::default()));
        reg.register(Arc::new(LmStudioRuntime::default()));
        reg
    }

    pub fn register(&mut self, runtime: Arc<dyn LocalRuntime>) {
        if self.runtimes.iter().any(|r| r.id() == runtime.id()) {
            return;
        }
        self.runtimes.push(runtime);
    }

    pub fn get(&self, id: &str) -> Option<&dyn LocalRuntime> {
        self.runtimes
            .iter()
            .find(|r| r.id() == id)
            .map(|r| r.as_ref())
    }

    pub fn all(&self) -> &[Arc<dyn LocalRuntime>] {
        &self.runtimes
    }
}
