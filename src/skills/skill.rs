use anyhow::Result;
use async_trait::async_trait;
use std::sync::Arc;

#[async_trait]
pub trait Skill: Send + Sync {
    async fn execute(&self, input: &str) -> Result<String>;
}

pub type SkillRef = Arc<dyn Skill + Send + Sync>;
