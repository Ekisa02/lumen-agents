# Lumen Agents

Lumen Agents is a modular AI agent framework written in Rust using Actix and Tokio. It provides a clean, production-ready foundation for building autonomous agents with components for planning, memory, execution, skills (tools), and connectors (external integrations). The repository includes an HTTP API server for running agents, an in-memory example skill, unit and integration tests, and documentation describing the architecture.

Key features

- Modular agent core: planner, executor, memory, skill registry, and connectors
- Actix Web HTTP API with asynchronous Tokio runtime
- Trait-based skill system for extensible tools and connectors
- Simple, testable in-memory components you can replace with persistent stores or external services
- Examples and tests demonstrating how to create and run agents

Contents

- Cargo.toml — Rust dependencies and package configuration
- src/ — Rust source code organized into clear modules
- docs/architecture.md — Architectural overview and component diagrams
- tests/ — Integration/unit tests

Quick start

Prerequisites

- Rust (1.60+ recommended) and cargo

Build and run server

1. Clone the repository

   git clone https://github.com/your-org/lumen-agents.git
   cd lumen-agents

2. Build and run

   cargo run --release --bin lumen-server

3. Example API (create a simple agent and run it)

- Create an agent (Echo skill automatically available in this example) and run it:

  curl -X POST \
    -H "Content-Type: application/json" \
    -d '{"id":"agent-1"}' \
    http://127.0.0.1:8080/api/v1/agents

  curl -X POST \
    -H "Content-Type: application/json" \
    -d '{"input":"Hello, agent!"}' \
    http://127.0.0.1:8080/api/v1/agents/agent-1/run

Project architecture (high level)

- agent/
  - Agent: orchestrates planning, memory, execution, and skills
  - Manager: lifecycle for multiple agents (create, lookup, destroy)
- planner/: produces a plan (a sequence of Actions) from an input prompt
- executor/: executes a plan by invoking skills in order and aggregating results
- memory/: stores conversational or episodic memory (in-memory implementation provided)
- skills/: trait-based skill system (Echo skill as example); add external tools here
- connectors/: integration points (HTTP clients, cloud services)
- api server: Actix Web server exposing endpoints to create agents, run them, and inspect memory

Extending Lumen

- Add new skills by implementing the Skill trait in src/skills
- Replace in-memory memory with a persistent store implementing MemoryStore
- Implement more complex planners (chain-of-thought, LLM-based) in src/planner

Development

- Run tests:

  cargo test

- Format:

  cargo fmt

- Lints (with nightly clippy recommended):

  cargo clippy

Documentation

Detailed architecture notes are in docs/architecture.md.

License

This repository includes example code to demonstrate architecture and patterns. Add a license file appropriate for your organization when used in production.
