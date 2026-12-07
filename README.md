# Pivot

## Introduction

Pivot is a Rust-based workload orchestrator that schedules workloads across different nodes and continuously reconciles actual state against user desired state.

## Why Pivot?

A play on words: my pivot towards systems-level software engineering and Linux's `pivot_root`, a mechanism used in setting up isolated filesystem environments, including containers.

## Motivation and Goals

The main motivation behind Pivot is creating a system that's capable of handling a wide range of workload types using the same interface and ultimately ensuring that those workload states stay in sync with the user specified desired state.

## Current Capabilities

Allows 3 different workload types:
- Processes
- Docker Containers
- Custom Containers

1. Controller receives workload from user.
2. Nominates a node as target based on specific metrics.
3. Sends workload to node.
4. Agent on node executes workload.

- Controller continuously monitors agent performance and workload state in background.
- Controller continuously compares actual state to desired state (as defined by user) and reconciles differences when required.

## Architecture

![Architecture](./design/diagrams/pivot-architecture.png)

## Technology Stack

- Rust (Orchestrator)
- C (Custom Container Workloads)

## Getting Started

Controller and Agent(s) should run in different terminal windows.
Ensure that Docker Desktop is running.

1) Start Controller:

```bash
cargo run -p pivot-controller
```

Specify tracing level:

```bash
RUST_LOG=info cargo run -p pivot-controller
```

Note: Controller uses port 3000 by default

2) Start Agent(s):

```bash
cargo run -p pivot-agent <node_name> <port>
```

3) Send desired workload:

3.1) Process:

Bash (Linux/macOS)

```bash
curl -X POST http://localhost:3000/execute \
  -H "Content-Type: application/json" \
  -d '{
    "id": "test",
    "group_id": "default",
    "desired_state": "Exited",
    "execution_type": {
      "Process": {
        "command": "sleep",
        "args": ["30"]
      }
    }
  }'
```

Windows Command Prompt

```cmd
curl -X POST localhost:3000/execute -H "Content-Type: application/json" -d "{\"id\":\"test\",\"group_id\":\"default\",\"desired_state\":\"Exited\",\"execution_type\":{\"Process\":{\"command\":\"sleep\",\"args\":[\"30\"]}}}"
```

3.2) Docker:

Bash (Linux/macOS)

```bash
curl -X POST http://localhost:3000/execute \
  -H "Content-Type: application/json" \
  -d '{
    "id": "workload-1",
    "group_id": "group-1",
    "desired_state": "Running",
    "execution_type": {
      "DockerContainer": {
        "name": "pivot-nginx",
        "image": "nginx",
        "cmd": null
      }
    }
  }'
```

Windows Command Prompt

```cmd
curl -X POST http://localhost:3000/execute -H "Content-Type: application/json" -d "{\"id\":\"workload-1\",\"group_id\":\"group-1\",\"desired_state\":\"Running\",\"execution_type\":{\"DockerContainer\":{\"name\":\"pivot-nginx\",\"image\":\"nginx\",\"cmd\":null}}}"
```

3.3) Custom:

Bash (Linux/macOS)

```bash
curl -X POST http://localhost:3000/execute \
  -H "Content-Type: application/json" \
  -d '{
    "id": "multi-test",
    "group_id": "default",
    "desired_state": "Exited",
    "execution_type": {
      "CustomContainer": {
        "processes": [
          {
            "command": "/bin/sleep",
            "args": ["30"],
            "env": {},
            "working_dir": null
          },
          {
            "command": "/bin/sleep",
            "args": ["60"],
            "env": {},
            "working_dir": null
          }
        ]
      }
    }
  }'
```

Windows Command Prompt

```cmd
curl.exe -X POST http://localhost:3000/execute -H "Content-Type: application/json" -d "{\"id\":\"multi-test\",\"group_id\":\"default\",\"desired_state\":\"Exited\",\"execution_type\":{\"CustomContainer\":{\"processes\":[{\"command\":\"/bin/sleep\",\"args\":[\"30\"],\"env\":{},\"working_dir\":null},{\"command\":\"/bin/sleep\",\"args\":[\"60\"],\"env\":{},\"working_dir\":null}]}}}"
```

## Project Structure

```bash
pivot/
    design/
        architecture/
        decisions/
        diagrams/
    src/
        agent/
        controller/
        resource/
        runtime/
        shared/
        test-utils/
```

## Design Documentation

Find design documentation [here](https://github.com/NicoSaaiman/pivot/tree/main/design)

## Roadmap

- [x] Add basic README
- [x] Create initial architectural designs
- [x] Set up Controller HTTP/REST endpoints
- [x] Implement Agent HTTP/REST endpoints
- [x] Create runtime implementations for each workload type
- [x] Set up extensive unit testing
- [ ] Swap to gRPC communication between internal components
- [ ] Impelement automatic node instantiation
- [ ] Expand custom container runtime with namespace/cgroups
