# Phase 3: first real adapter

## Goal

One real coding agent shows up in the notch, with no mock involved.

## Blocked

The owner chooses the agent. See the open questions in [README.md](README.md).

## Scope

One adapter, in `adapters/<name>`, written with the TypeScript SDK, that reports the real sessions of that agent and their status.

## Out of scope

More than one agent. Driving the agent from Blossom beyond what the protocol already carries.

## Tasks

### Research

- Find out how the chosen agent exposes its sessions, their status and its permission prompts to an outside process. Use its current official documentation, not memory.
- Write what you find, and what the protocol lacks to carry it, in the pull request.
- Done when: the mapping from the agent's events to protocol messages is written down and reviewed.

### Protocol additions

- Follow the recipe "A new message in the adapter protocol" in [../architecture/overview.md](../architecture/overview.md). Check the current Agent Client Protocol first and reuse its names where they exist.
- Done when: every message the adapter needs exists in `crates/protocol`, the SDK and the documentation.

### The adapter

- A new workspace under `adapters/`, with its scope added to `commitlint.config.ts` and `CLAUDE.md`.
- Done when: starting a real session of the agent shows its tile; finishing or failing it changes its status in the core; closing Blossom ends the adapter process; the adapter writes nothing but protocol messages to standard output.
