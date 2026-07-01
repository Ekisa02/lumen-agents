use super::store::MemoryStore;
use anyhow::Result;
use parking_lot::RwLock;
use std::sync::Arc;

#[derive(Default)]
pub struct InMemoryStore {
    inner: Arc<RwLock<Vec<String>>>,
}

#[async_trait::async_trait]
impl MemoryStore for InMemoryStore {
    async fn append(&self, entry: String) -> Result<()> {
        self.inner.write().push(entry);
        Ok(())
    }

    async fn snapshot(&self) -> Result<Vec<String>> {
        Ok(self.inner.read().clone())
    }
}
