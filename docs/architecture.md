# Lumen Agents — Architecture

This document describes the modular architecture of Lumen Agents and typical extension points.

Components

- Agent
  - The runtime unit that orchestrates components for a single autonomous agent.
  - Holds references to MemoryStore, Planner, Executor, and registered Skills.

- Planner
  - Receives an input prompt and produces a Plan (sequence of Actions).
  - Can be simple deterministic logic (provided) or connect to an LLM-based planner.

- Executor
  - Executes a Plan by invoking Skills in order and returns aggregated output.
  - Responsible for retries, error handling, and parallelism (future improvement).

- MemoryStore
  - Abstract persistence interface for storing agent context.
  - In-memory implementation provided; replaceable with Redis, Postgres, or vector DBs.

- Skill
  - Trait-based tool interface. Each skill is a self-contained capability (HTTP call, LLM call, DB operation).
  - Registered in the Agent skill registry and referenced by name from Plans.

- Connectors
  - Shared, reusable integrations (HTTP client helpers, cloud SDK wrappers).

Extensibility Patterns

- Swap components: Use trait-based abstractions (Planner, MemoryStore) and inject production-ready implementations.
- Add tools: Implement Skill trait and register under a stable name in the agent manager or agent factory.
- Scale: Agents are pure Rust stateful structs; run multiple instances behind a supervisor or use a shared persistent MemoryStore.

Operational notes

- Observability: tracing is wired in; connect tracing-subscriber to your preferred exporter.
- Concurrency: Actix Web + Tokio provides scalable async runtime; ensure Skill implementations are Send + Sync.

Security

- Sanitize untrusted inputs before passing to downstream connectors or external LLM services.
- Limit or sandbox connector capabilities for multi-tenant deployments.
