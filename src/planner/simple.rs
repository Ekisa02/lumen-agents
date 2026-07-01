use super::planner::{Action, Plan, Planner};
use async_trait::async_trait;
use anyhow::Result;

#[derive(Default)]
pub struct SimplePlanner {}

#[async_trait]
impl Planner for SimplePlanner {
    async fn plan(&self, prompt: &str) -> Result<Plan> {
        // A trivial planner: always call the 'echo' skill with the user's prompt.
        Ok(Plan {
            actions: vec![Action {
                skill: "echo".to_string(),
                input: prompt.to_string(),
            }],
        })
    }
}
