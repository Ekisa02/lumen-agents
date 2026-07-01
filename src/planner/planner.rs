use async_trait::async_trait;
use anyhow::Result;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Action {
    pub skill: String,
    pub input: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Plan {
    pub actions: Vec<Action>,
}

#[async_trait]
pub trait Planner {
    async fn plan(&self, prompt: &str) -> Result<Plan>;
}
