# System Architecture

## 1. High-Level Architecture

The platform follows a layered, decoupled architecture centered around a core deterministic engine written in Rust.

```text
                 ┌────────────────────┐
                 │       User         │
                 └─────────┬──────────┘
                           │
             ┌─────────────┴─────────────┐
             ▼                           ▼
       Natural Language               .music
             │                           │
             ▼                           ▼
        AI Agent                    DSL Compiler
         (Python)                     (Rust)
             │                           │
             └─────────────┬─────────────┘
                           ▼
                    ┌─────────────┐
                    │Tool/API Layer│
                    └──────┬──────┘
                           ▼
                    ┌─────────────┐
                    │  Music IR   │
                    │   (Rust)    │
                    └──────┬──────┘
                           │
                    ┌──────▼──────┐
                    │Music Engine │
                    │   (Rust)    │
                    └──────┬──────┘
                           │
        ┌──────────────────┼──────────────────┐
        ▼                  ▼                  ▼
       MIDI             MusicXML          Audio/Render
```

## 2. Component Breakdown

### 2.1. The Rust Core (`crates/`)
- **`music-time`**: The most critical foundation. Handles Ticks, Beats, Bars, Durations, and Tempo/Meter maps. *Never reduces musical time prematurely to f64 seconds.*
- **`music-ir`**: The typed Intermediate Representation. Models Song, Tracks, Voices, Notes, Chords, Automations, etc.
- **`music-engine`**: The transformation engine. Implements mutators (transpose, quantize), transactional state, validation, and diff/patching.
- **`music-dsl`**: The Lexer, Parser, AST, and Semantic Analyzer for the `.music` language. Compiles down to IR operations.
- **`music-formats`**: Modules for parsing and exporting MIDI and MusicXML.

### 2.2. The AI Agent Layer (`bindings/python`, `apps/agent`)
- Python-based orchestrator bridging LLMs (GPT/Claude/Gemini) to the core engine.
- Exposes strict, schema-validated tools (e.g., `inspect_section()`, `add_chord()`).
- AI is an optional layer; the engine runs perfectly without it.

### 2.3. The Frontend (`apps/frontend`)
- TypeScript + React.
- Provides Piano Roll, Timeline, and Code Editor views.
- Strictly uses versioned APIs to communicate with the Rust backend. No business logic in the UI.

## 3. Transactional Data Flow
Every edit in the system (whether from UI, DSL, or AI) goes through a transactional pipeline:
1. **Begin Transaction:** Snapshot current IR state or branch.
2. **Validate Preconditions:** Ensure the operation makes musical sense.
3. **Perform Operations:** Mutate the working copy.
4. **Validate Resulting State:** Check against constraints (e.g., no overlapping notes in a monophonic voice).
5. **Produce Diff/Patch:** Create an undo-able diff.
6. **Commit:** Apply to canonical IR and notify listeners (UI/Agent).

## 4. Repository Structure (Cargo Workspace)
```text
music-platform/
├── Cargo.toml
├── crates/
│   ├── music-ir/
│   ├── music-time/
│   ├── music-harmony/
│   ├── music-engine/
│   ├── music-dsl/
│   └── music-midi/
├── bindings/
│   └── python/
├── apps/
│   ├── agent/
│   └── frontend/
└── docs/
```
