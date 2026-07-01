use crate::planner::planner::Plan;
use crate::skills::skill::SkillRef;
use anyhow::Result;
use parking_lot::RwLock;
use std::collections::HashMap;
use std::sync::Arc;

#[derive(Default)]
pub struct Executor {}

impl Executor {
    pub async fn execute(&self, plan: Plan, skills: &Arc<RwLock<HashMap<String, SkillRef>>>) -> Result<String> {
        // Execute actions sequentially, aggregate outputs
        let mut outputs = vec![];
        for action in plan.actions {
            let skills_map = skills.read();
            if let Some(skill) = skills_map.get(&action.skill) {
                let out = skill.execute(&action.input).await?;
                outputs.push(out);
            } else {
                outputs.push(format!("<unknown skill: {}>", action.skill));
            }
        }
        Ok(outputs.join("\n"))
    }
}
