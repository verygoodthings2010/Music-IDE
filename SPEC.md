# Domain Specification (SPEC)

## 1. Musical Time (`music-time`)
Time must not be represented as primitive floating-point seconds. The domain handles time contextually.

### Types of Time
- **Tick / PPQ (Pulses Per Quarter):** Absolute resolution within the MIDI domain.
- **Beat:** Musical pulse duration.
- **Bar:** Grouping of beats based on Time Signature.
- **Absolute Time (Seconds/MS):** Derived time, calculated via the Tempo Map.

### Core Maps
- **Tempo Map:** A sequence of tempo change events. Required to translate Ticks -> Seconds.
- **Meter Map:** A sequence of time signature change events. Required to translate Ticks -> Bar/Beat.

## 2. Music IR Hierarchy (`music-ir`)

```text
Song
 ├── Metadata (Title, Composer, etc.)
 ├── Timeline
 │    ├── TempoMap
 │    └── MeterMap
 ├── Sections (Intro, Verse, Chorus) - Can overlap or be sequential
 └── Tracks (Piano, Bass, Drums)
      └── Voices (Polyphonic separation within a track)
           ├── Notes
           ├── Chords
           └── Automations (CC data, Pitch Bend)
```

### 2.1. Note Entity
```rust
struct Note {
    pub pitch: Pitch,           // Note number (0-127) + theoretical spelling (e.g., C# vs Db)
    pub start: MusicalTime,     // Position in ticks/beats
    pub duration: MusicalTime,  // Length in ticks/beats
    pub velocity: u8,           // 0-127
    pub articulation: Articulation, // Staccato, Legato, etc.
}
```

## 3. Tool API Specifications (AI Interface)
The AI agent operates via strict RPC-style tools. Examples include:

- `add_note(track_id, pitch, start_beat, duration_beats, velocity)`
- `quantize_track(track_id, grid_resolution)`
- `reharmonize_section(section_id, style="jazz")`
- `inspect_harmony(section_id) -> HarmonyAnalysis`

Each tool maps directly to a deterministic, validated transaction in the Rust engine.
