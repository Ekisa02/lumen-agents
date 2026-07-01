use crate::memory::store::MemoryStore;
use crate::planner::planner::{Planner, Plan};
use crate::executor::executor::Executor;
use crate::skills::skill::SkillRef;
use anyhow::Result;
use parking_lot::RwLock;
use std::collections::HashMap;
use std::sync::Arc;

#[derive(Clone)]
pub struct Agent {
    pub id: String,
    pub memory: Arc<dyn MemoryStore + Send + Sync>,
    pub planner: Arc<dyn Planner + Send + Sync>,
    pub executor: Arc<Executor>,
    pub skills: Arc<RwLock<HashMap<String, SkillRef>>>,
}

impl Agent {
    pub async fn run(&self, input: &str) -> Result<String> {
        // store input in memory
        self.memory.append(format!("user: {}", input)).await?;

        // planning step
        let plan: Plan = self.planner.plan(input).await?;

        // execute
        let result = self.executor.execute(plan, &self.skills).await?;

        // store result
        self.memory.append(format!("agent: {}", result)).await?;

        Ok(result)
    }

    pub async fn memory_snapshot(&self) -> Result<Vec<String>> {
        self.memory.snapshot().await
    }
}
