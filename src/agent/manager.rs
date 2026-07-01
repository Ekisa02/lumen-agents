use crate::agent::agent::Agent;
use crate::memory::mem_store::InMemoryStore;
use crate::planner::simple::SimplePlanner;
use crate::executor::executor::Executor;
use crate::skills::echo::EchoSkill;
use crate::skills::skill::SkillRef;
use parking_lot::RwLock;
use std::collections::HashMap;
use std::sync::Arc;

#[derive(Default)]
pub struct AgentManager {
    agents: RwLock<HashMap<String, Arc<Agent>>> ,
}

impl AgentManager {
    pub async fn create_agent(&self, id: String) -> anyhow::Result<()> {
        let memory = Arc::new(InMemoryStore::default());
        let planner = Arc::new(SimplePlanner::default());
        let executor = Arc::new(Executor::default());

        let mut skills = HashMap::new();
        // register a simple echo skill by default
        skills.insert("echo".to_string(), Arc::new(EchoSkill {}) as SkillRef);

        let agent = Agent {
            id: id.clone(),
            memory,
            planner,
            executor,
            skills: Arc::new(RwLock::new(skills)),
        };

        self.agents.write().insert(id, Arc::new(agent));
        Ok(())
    }

    pub async fn get_agent(&self, id: &str) -> Option<Arc<Agent>> {
        self.agents.read().get(id).cloned()
    }
}
