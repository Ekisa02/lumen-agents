use crate::skills::skill::Skill;
use anyhow::Result;

pub struct EchoSkill {}

#[async_trait::async_trait]
impl Skill for EchoSkill {
    async fn execute(&self, input: &str) -> Result<String> {
        // Simple deterministic echo behavior — replace with calls to LLM / tools
        Ok(format!("Echo: {}", input))
    }
}
