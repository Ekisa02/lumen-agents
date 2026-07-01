#[cfg(test)]
mod tests {
    use lumen_agents::agent::manager::AgentManager;
    use std::sync::Arc;

    #[tokio::test]
    async fn create_and_run_agent_echo() {
        let mgr = Arc::new(AgentManager::default());
        mgr.create_agent("test-agent".to_string()).await.unwrap();
        let agent = mgr.get_agent("test-agent").await.unwrap();

        let out = agent.run("hello world").await.unwrap();
        assert!(out.contains("Echo: hello world"));

        let mem = agent.memory_snapshot().await.unwrap();
        assert!(mem.iter().any(|s| s.contains("user: hello world")));
        assert!(mem.iter().any(|s| s.contains("agent:")));
    }
}
