# Music Platform Roadmap

## Vision

Build a deterministic, programmable music engine that enables:

* Music represented as structured data (IR)
* Safe and reversible musical transformations
* Text-based music programming (.music DSL)
* AI-assisted composition through constrained tool APIs
* Visual editing through a modern frontend

Core principle:

> AI, DSL, MIDI, and UI are clients of the music engine.
> The engine owns the truth.

---

# Phase 0 — Engineering Foundation

## Goal

Establish a production-grade Rust workspace and engineering standards.

## Deliverables

* Workspace structure
* Module boundaries
* Architecture documentation
* ADR system
* CI pipeline

## Acceptance Criteria

* All crates compile independently
* CI validates:
  * formatting
  * linting
  * tests
* Architectural decisions are documented

## Non-goals

* No feature development
* No frontend
* No AI integration

---

# Phase 1 — Musical Domain Model

## Goal

Create the mathematical foundation of music representation.

## Deliverables

### music-time crate

Provides:
```
Tick
Beat
Bar
Duration
Position
Tempo
Meter
```

Requirements:
* Integer-based timing
* No floating-point timing internally
* Deterministic conversion

### music-ir crate

Define the canonical music representation:
```
Song
 ├── Section
 │
 ├── Track
 │
 └── Voice
      |
      Note
      |
      Chord
```

## Acceptance Criteria

* Any musical event can be represented
* IR can be serialized/deserialized
* IR is independent from MIDI/DSL/UI

## Non-goals

* No editing operations yet
* No AI access
* No GUI

---

# Phase 2 — Deterministic Music Engine

## Goal

Provide safe modification of musical state.

## Deliverables

Implement command-based mutation system.

Example:
```
Command

InsertNote
DeleteNote
MoveNote
Transpose
Quantize
ChangeVelocity
```

Transaction model:
```
Begin
 |
Commands
 |
Validate
 |
Commit / Rollback
```

## Acceptance Criteria

* [x] Every modification is reversible
* [x] Invalid operations cannot corrupt state
* [x] Undo/Redo works

## Technical Requirements

Use:
* [x] Command Pattern
* [x] Immutable snapshots or patches
* [ ] Property-based testing

## Non-goals

* AI generation
* User interface

---

# Phase 3 — External Formats

## Goal

Connect the engine with existing music ecosystems.

## Deliverables

### MIDI Support

Import:
```
MIDI → IR
```
(Import implemented using `midly`)

Export:
```
IR → MIDI
```

Support:
* Notes
* Velocity
* Tempo
* Meter
* Instruments

## Acceptance Criteria

* Real MIDI files can round-trip:
```
MIDI
 ↓
IR
 ↓
MIDI
```
without losing important musical information.

## Non-goals

* Full MIDI specification
* DAW compatibility

---

# Phase 4 — Music Programming Language

## Goal

Enable music creation through code.

## Deliverables

Create `.music` language:

Example:
```
tempo 120

track piano {
    chord Cmaj7
    note E4 1beat
}
```

Compiler pipeline:
```
Source
 |
Lexer
 |
Parser
 |
AST
 |
Semantic Analysis
 |
IR Commands
```

## Acceptance Criteria

* Valid programs generate deterministic music
* Invalid programs produce useful errors
* Parser passes fuzz testing

## Non-goals

* Visual editor
* AI generation

---

# Phase 5 — AI Agent Layer

## Goal

Allow AI to operate the music engine safely.

## Architecture

Wrong:
```
AI
 |
IR
```

Correct:
```
AI
 |
Tool API
 |
Command Layer
 |
Transaction Engine
 |
IR
```

## Deliverables

* Tool schema
* Rust/Python bridge
* Agent planner
* Validation layer

Example:

AI request:
```
Make chorus more energetic
```

Becomes:
```
IncreaseVelocity(track="drums", amount=20)
AddLayer(track="strings")
```

## Acceptance Criteria

* AI cannot directly mutate IR
* All changes are previewable
* All changes are reversible

---

# Phase 6 — User Interface

## Goal

Provide human interaction layer.

## Deliverables

Frontend:
```
React / TypeScript
        |
        |
Rust Engine
```

Features:
* Timeline
* Piano Roll
* Note editing
* Diff preview
* AI change visualization

## Acceptance Criteria

Users can:
* Edit music visually
* Preview changes
* Accept/reject AI modifications

---

# Phase 7 — Ecosystem

## Goal

Prepare for real-world usage.

## Deliverables

* Plugin system
* Package manager
* Community libraries
* Documentation
* Cloud collaboration
