use crate::KernelError;
use std::collections::HashMap;
use wasmtime::{Store, Module, Instance, Engine, Extern};

/// Pool of pre-compiled WASM modules for hot-reloading
pub struct WasmPool {
    engine: Engine,
    modules: HashMap<String, Module>,
    stores: HashMap<String, Store<()>>,
}

impl WasmPool {
    pub fn new() -> Result<Self, KernelError> {
        let engine = Engine::default();
        Ok(Self {
            engine,
            modules: HashMap::new(),
            stores: HashMap::new(),
        })
    }

    /// Load and cache a WASM module
    pub fn load_module(&mut self, name: &str, wasm_bytes: &[u8]) -> Result<(), KernelError> {
        let module = Module::from_binary(&self.engine, wasm_bytes)?;
        self.modules.insert(name.to_string(), module);
        self.stores.insert(name.to_string(), Store::new(&self.engine, ()));
        Ok(())
    }

    /// Get a fresh instance of a module
    pub fn instantiate(&self, name: &str) -> Result<Instance, KernelError> {
        let module = self.modules.get(name)
            .ok_or_else(|| KernelError::Agent(format!("Module {} not found", name)))?;

        // In real implementation, link imports here
        // Note: wasmtime requires mutable store context
        // This is a placeholder - actual implementation would need mutable access
        Instance::new(&mut Store::new(&self.engine, ()), module, &[]).map_err(|e| e.into())
    }

    /// Reset a module's state (for reuse)
    pub fn reset(&mut self, name: &str) -> Result<(), KernelError> {
        if let Some(store) = self.stores.get_mut(name) {
            *store = Store::new(&self.engine, ());
        }
        Ok(())
    }
}

impl Default for WasmPool {
    fn default() -> Self {
        Self::new().expect("Failed to create WasmPool")
    }
}
