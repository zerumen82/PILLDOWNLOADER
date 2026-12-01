# AGENTS.md

## Project

- Workspace: `D:\PROJECTS\PILLDOWNLOADRER`.
- App de escritorio **PILLDOWNLOADER**: Tauri v2 + React/TypeScript/Vite
  (frontend) + Rust con `reqwest` (backend de descargas).
- Estado verificado (2026-11-23): frontend en verde (`tsc --noEmit`,
  `vite build` OK), Rust en verde (`cargo check` OK).

## Commands

- Frontend dev: `npm run frontend:dev` (en `frontend/`).
- Tauri dev: `npm run dev` (raíz).
- Frontend build: `npm run frontend:build` (genera `src-tauri/dist`).
- Rust check: `cargo check` (en `src-tauri/`).

## Agent rules

- Source of truth for agent rules: `C:\Users\INdaHouse\.agents/AGENTS.md`.
- Mandatory: orchestrator supremacy (ask before scope/design/dependency
  decisions), SDD (`spec/` before new features), NO HARDCODE / NO STUB / NO FAKE
  / LOCAL-FIRST / BITÁCORA, Definition of Ready, agent army, prohibitions.

## Investigation order

1. `README*`, root manifests, workspace config, lockfiles.
2. Build / test / lint / format / typecheck / codegen, CI, pre-commit / task runner.
3. Existing instruction files: `AGENTS.md`, `CLAUDE.md`, `.cursor/rules/`,
   `.cursorrules`, `.github/copilot-instructions.md`.
4. Repo-local Kilo config (`kilo.json`).

Prefer executable sources of truth over prose; on conflict, trust scripts/config
over docs.

## Verification (Definition of Ready)

1. Code works (executed for real) · 2. Lint green · 3. Build green · 4. Behavior
   verified · 5. No regressions · 6. Config, not hardcode · 7. Bitácora
   (`memory.md`) updated.
