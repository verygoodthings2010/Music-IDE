use music_time::{Duration, Tick};

/// A pitch represented as a MIDI note number (0-127).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Pitch(pub u8);

/// An articulation type for a note.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Articulation {
    Legato,
    Staccato,
    Tenuto,
    Marcato,
    #[default]
    None,
}

/// A musical note.
#[derive(Debug, Clone, PartialEq)]
pub struct Note {
    pub id: String,
    pub pitch: Pitch,
    pub start: Tick,
    pub duration: Duration,
    pub velocity: u8,
    pub articulation: Articulation,
}

/// A chord (group of notes playing together).
#[derive(Debug, Clone, PartialEq)]
pub struct Chord {
    pub id: String,
    pub notes: Vec<Note>,
}

/// A Voice groups monophonic or polyphonic lines within a track.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Voice {
    pub id: String,
    pub notes: Vec<Note>,
    pub chords: Vec<Chord>,
}

/// A track representing a single instrument or grouping.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Track {
    pub id: String,
    pub name: String,
    pub voices: Vec<Voice>,
}

/// Represents a distinct section of a song (e.g., Chorus, Verse).
#[derive(Debug, Clone, PartialEq)]
pub struct Section {
    pub id: String,
    pub name: String,
    pub start: Tick,
    pub duration: Duration,
}

/// A Song is the highest-level entity in the IR.
#[derive(Debug, Clone)]
pub struct Song {
    pub title: String,
    pub tempo: u32,
    pub sections: Vec<Section>,
    pub tracks: Vec<Track>,
}

impl Default for Song {
    fn default() -> Self {
        Self {
            title: String::new(),
            tempo: 120,
            sections: vec![],
            tracks: vec![],
        }
    }
}

impl Song {
    pub fn new(title: impl Into<String>) -> Self {
        Self {
            title: title.into(),
            tempo: 120,
            sections: vec![],
            tracks: vec![],
        }
    }
}
