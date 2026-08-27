# Product Requirements Document (PRD)

## 1. Product Vision & Name
**Project Name:** Musica / Musa / Sonata / MusicLang (TBD)
**Vision:** A production-grade, highly deterministic programmable music platform that bridges Natural Language (AI), Domain-Specific Language (DSL), and Graphical User Interfaces (GUI) into a single unified environment.

## 2. Target Audience
- **Music Producers & Composers:** Looking for advanced programmatic control over harmony, rhythm, and song structure.
- **AI-Assisted Creators:** Users who want to generate, arrange, and edit music using natural language without losing granular control.
- **Developers & Music Hackers:** Users who want to write music as code using a strongly typed DSL (`.music`).

## 3. Core Principles
1. **Single Source of Truth:** All interactions (AI, GUI, DSL) compile down to a canonical **Music IR** (Intermediate Representation).
2. **Deterministic Engine:** The core audio/music engine must be deterministic, non-flaky, and independent of LLMs. It must work 100% offline.
3. **Transactional Editing:** All edits are transactional (Begin -> Validate -> Patch -> Commit/Rollback).
4. **No Direct Inter-layer Mutation:** AI does not edit MIDI directly; GUI does not edit DSL text directly. Everything mutates the canonical IR via a stable API/Tool layer.

## 4. Key Features & Capabilities

### 4.1. Core Music Engine (Rust)
- Strongly typed Intermediate Representation (IR).
- Accurate Musical Time representation (Ticks, Beats, Bars vs. Absolute Seconds).
- Deterministic transformations (transposition, quantization, reharmonization).
- Transactional state management with diff/patch and Undo/Redo support.

### 4.2. Music DSL (.music)
- A semantic programming language for music.
- Supports defining structure: `song`, `section`, `track`, `voice`, `chord`, `melody`, `rhythm`.
- Supports transformational logic (e.g., `reharmonize jazz`, `piano.voicing = drop2`).

### 4.3. AI / Agent Layer (Python)
- Analyzes natural language and plans edits.
- Executes typed tool calls (e.g., `add_note`, `transpose_section`, `reharmonize`) against the Rust Engine.
- Cannot mutate IR directly; constrained by schema validation.

### 4.4. Frontend UI (TypeScript / React)
- Provides visual tools: Project Browser, Timeline, Piano Roll, Track Inspector.
- Visualizes AI diffs and previews changes before committing.
- Communicates with the core engine via a versioned API.

### 4.5. Interoperability & Export
- MIDI / MIDI 2.0 Import and Export.
- MusicXML Import and Export.
- (Future) Audio rendering integration with external DAWs or VSTs.

## 5. Out of Scope (For MVP)
- Real-time live audio synthesis (VST hosting) inside the initial engine (focus is on composition, IR, and MIDI data first).
- Cloud collaboration/multiplayer (focus on local-first deterministic engine).
