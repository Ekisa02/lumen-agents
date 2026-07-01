Examples: Interacting with Lumen Agents

1) Create an agent

curl -X POST -H "Content-Type: application/json" -d '{"id":"agent-1"}' http://127.0.0.1:8080/api/v1/agents

2) Run an agent

curl -X POST -H "Content-Type: application/json" -d '{"input":"Hi"}' http://127.0.0.1:8080/api/v1/agents/agent-1/run

3) Inspect memory

curl http://127.0.0.1:8080/api/v1/agents/agent-1/memory
