use anyhow::Result;

#[async_trait::async_trait]
pub trait MemoryStore {
    async fn append(&self, entry: String) -> Result<()>;
    async fn snapshot(&self) -> Result<Vec<String>>;
}
