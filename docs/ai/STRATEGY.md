# AI Integration Strategy

## 1. Unified Operation Architecture

The fundamental rule of the AI integration is: **All AI interactions must result in deterministic Engine Operations (Commands).** 
No AI—whether a general LLM or a specialized Music AI—is allowed to bypass the engine and output raw MIDI directly into the project state.

```text
                 User
                  │
                  ▼
             Gemini / GPT
        (Intent & Planning)
                  │
                  ▼
        Music Tool Interface
                  │
                  ▼
        ┌──────────────────┐
        │   Music Engine   │
        │      (Rust)      │
        └──────────────────┘
                  │
          Music Operations 
        (AddNote, Transpose)
                  │
             Transaction
                  │
              Music IR
                  │
        ┌─────────┴─────────┐
        │                   │
   MIDI Import         Music AI (Phase 5C)
                         (MusicBERT)
                            │
                    Analysis/Suggestions
```

## 2. Phased Rollout Plan

To avoid scope explosion and maintain the integrity of the Music Engine, AI integration will follow a strict phased approach:

### Phase 5A: LLM + Tool Calling (The Starting Point)
- **Models**: Gemini, GPT-4o.
- **Workflow**: 
  1. Rust engine parses MIDI into IR.
  2. Rust summarizes IR into text (JSON/DSL) (e.g., "Bars 1-4: Cmaj, Piano").
  3. LLM reads the text summary and user request.
  4. LLM outputs JSON `Operations` (e.g., `Transpose`, `AddNote`).
  5. Rust engine applies operations transactionally.

### Phase 5B: Deterministic Analyzers (No-AI Enhancements)
- Before adding heavy specialized models, build fast, deterministic Rust algorithms for:
  - Key detection
  - Chord recognition
  - Section marking
  - Motif search
- These natively enrich the IR summary fed to the LLM.

### Phase 5C: Specialized Music AI (Future Ecosystem)
- **Models**: MusicBERT (Understanding), MIDI-LLaMA (Generation).
- **Crucial Constraint**: When a model like MIDI-LLaMA generates a melody, it does **not** output raw MIDI directly to the IR. Its output is captured, parsed, and converted into a list of `AddNote` Operations. "Generation" is treated exactly the same as "Mutation".

## 3. Unifying Generation and Mutation
"Generating a melody" and "Modifying a melody" are fundamentally the same action in this architecture.
- **Generation**: `[AddNote, AddNote, AddNote]`
- **Mutation**: `[MoveNote, ChangePitch, DeleteNote]`

Ultimately, the AI layer acts as a highly intelligent client typing `.music` commands or invoking RPC tool calls into the deterministic Rust engine.
