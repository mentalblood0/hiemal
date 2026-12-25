use std::{
    collections::{HashMap, hash_map::Entry},
    sync::Arc,
    sync::LazyLock,
};

use anyhow::Result;
use parking_lot::Mutex;

use crate::program::Module;

static MODULES_CACHE: LazyLock<Mutex<ModulesCache>> = LazyLock::new(|| Mutex::new(ModulesCache::default()));

#[derive(Default)]
pub struct ModulesCache {
    path_to_module: HashMap<Arc<std::path::Path>, Arc<Module>>,
}

impl ModulesCache {
    pub fn get(&mut self, path: &Arc<std::path::Path>) -> Result<Arc<Module>> {
        if let Entry::Occupied(result) = self.path_to_module.entry(path.clone()) {
            Ok(result.get().clone())
        } else {
            let mut result = serde_saphyr::from_slice::<Module>(&std::fs::read(std::path::Path::new(&**path))?)?;
            result.write_external_names();
            let result = Arc::new(result);
            self.path_to_module.insert(path.clone(), result.clone());
            Ok(result)
        }
    }
}
