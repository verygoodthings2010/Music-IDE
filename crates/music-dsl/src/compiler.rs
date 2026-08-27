use music_ir::{Note, Pitch, Articulation, Song};
use music_time::{Duration, Tick};
use music_engine::Command;
use crate::ast::{Statement, TrackStatement};
use std::collections::HashMap;

#[derive(Debug, Clone, PartialEq)]
pub enum CompileError {
    InvalidPitch(String),
    InvalidDuration(String),
    UnknownInstrument(String),
    NegativeDuration,
    DuplicateIdentifier(String),
}

pub struct Compiler {
    current_tick: u64,
    note_id_counter: usize,
    track_id_counter: usize,
    commands: Vec<Command>,
}

impl Compiler {
    pub fn new() -> Self {
        Self {
            current_tick: 0,
            note_id_counter: 0,
            track_id_counter: 1000, // Offset to avoid collision with existing parsed tracks
            commands: Vec::new(),
        }
    }

    pub fn compile(&mut self, ast: &[Statement], initial_song: &Song) -> Result<Vec<Command>, CompileError> {
        self.commands.clear();

        // Populate existing tracks to allow overlaying/modifying them
        let mut created_tracks = HashMap::new();
        for track in &initial_song.tracks {
            created_tracks.insert(track.name.clone(), track.id.clone());
        }

        for stmt in ast {
            match stmt {
                Statement::Tempo(bpm) => {
                    self.commands.push(Command::SetTempo { bpm: *bpm });
                }
                Statement::Track { name, body } => {
                    // Start track at beginning of timeline
                    self.current_tick = 0;

                    let track_id = if let Some(id) = created_tracks.get(name) {
                        // Use existing track
                        id.clone()
                    } else {
                        let id = format!("track_{}", self.track_id_counter);
                        self.track_id_counter += 1;
                        created_tracks.insert(name.clone(), id.clone());
                        
                        self.commands.push(Command::AddTrack { 
                            track_id: id.clone(), 
                            name: name.clone() 
                        });
                        
                        // Add default voice
                        let voice_id = format!("{}_v0", id);
                        self.commands.push(Command::AddVoice {
                            track_id: id.clone(),
                            voice_id: voice_id.clone(),
                        });
                        
                        id
                    };
                    
                    let voice_id = format!("{}_v0", track_id);

                    for track_stmt in body {
                        match track_stmt {
                            TrackStatement::Note { pitch, duration } => {
                                let p = self.parse_pitch(pitch)?;
                                let d = self.parse_duration(duration)?;
                                
                                let note_id = format!("note_{}_{}", track_id, self.note_id_counter);
                                self.note_id_counter += 1;

                                self.commands.push(Command::AddNote {
                                    track_id: track_id.clone(),
                                    voice_id: voice_id.clone(),
                                    note: Note {
                                        id: note_id,
                                        pitch: p,
                                        start: Tick(self.current_tick),
                                        duration: d,
                                        velocity: 100, // default velocity
                                        articulation: Articulation::None,
                                    },
                                });

                                self.current_tick += d.0;
                            }
                            TrackStatement::Chord { name: chord_name, duration } => {
                                let pitches = self.parse_chord(chord_name)?;
                                let d = self.parse_duration(duration)?;
                                
                                for p in pitches {
                                    let note_id = format!("note_{}_{}", track_id, self.note_id_counter);
                                    self.note_id_counter += 1;

                                    self.commands.push(Command::AddNote {
                                        track_id: track_id.clone(),
                                        voice_id: voice_id.clone(),
                                        note: Note {
                                            id: note_id,
                                            pitch: p,
                                            start: Tick(self.current_tick),
                                            duration: d,
                                            velocity: 100,
                                            articulation: Articulation::None,
                                        },
                                    });
                                }

                                self.current_tick += d.0;
                            }
                            TrackStatement::Rest { duration } => {
                                let d = self.parse_duration(duration)?;
                                self.current_tick += d.0;
                            }
                        }
                    }
                }
            }
        }

        Ok(self.commands.clone())
    }

    fn parse_pitch(&self, pitch_str: &str) -> Result<Pitch, CompileError> {
        let pitch_str = pitch_str.to_uppercase();
        if pitch_str.len() < 2 {
            return Err(CompileError::InvalidPitch(pitch_str));
        }

        let (note_name, octave_str) = if pitch_str.contains('#') {
            pitch_str.split_at(2)
        } else if pitch_str.contains('B') && pitch_str.chars().nth(1) == Some('B') {
             // simplified flat handling
             pitch_str.split_at(2)
        } else {
            pitch_str.split_at(1)
        };

        let base_pitch = match note_name {
            "C" => 0,
            "C#" | "DB" => 1,
            "D" => 2,
            "D#" | "EB" => 3,
            "E" => 4,
            "F" => 5,
            "F#" | "GB" => 6,
            "G" => 7,
            "G#" | "AB" => 8,
            "A" => 9,
            "A#" | "BB" => 10,
            "B" => 11,
            _ => return Err(CompileError::InvalidPitch(pitch_str.to_string())),
        };

        let octave = octave_str.parse::<i32>().map_err(|_| CompileError::InvalidPitch(pitch_str.to_string()))?;
        
        let midi_note = (octave + 1) * 12 + base_pitch;
        if midi_note < 0 || midi_note > 127 {
            return Err(CompileError::InvalidPitch(pitch_str.to_string()));
        }

        Ok(Pitch(midi_note as u8))
    }

    fn parse_duration(&self, dur_str: &str) -> Result<Duration, CompileError> {
        if dur_str.ends_with("beat") {
            let num_str = &dur_str[..dur_str.len() - 4];
            let beats = num_str.parse::<u64>().map_err(|_| CompileError::InvalidDuration(dur_str.to_string()))?;
            // Assuming 480 ticks per beat
            Ok(Duration(beats * 480))
        } else if dur_str.ends_with("tick") {
            let num_str = &dur_str[..dur_str.len() - 4];
            let ticks = num_str.parse::<u64>().map_err(|_| CompileError::InvalidDuration(dur_str.to_string()))?;
            Ok(Duration(ticks))
        } else {
            Err(CompileError::InvalidDuration(dur_str.to_string()))
        }
    }

    fn parse_chord(&self, chord_str: &str) -> Result<Vec<Pitch>, CompileError> {
        // Dynamic chord parser
        let mut root_len = 1;
        if chord_str.len() > 1 && (chord_str.chars().nth(1) == Some('#') || chord_str.chars().nth(1) == Some('b') || chord_str.chars().nth(1) == Some('B')) {
            root_len = 2;
        }
        
        if chord_str.len() < root_len {
            return Err(CompileError::InvalidPitch(format!("Unknown chord {}", chord_str)));
        }

        let root_name = &chord_str[0..root_len];
        let quality = &chord_str[root_len..];

        let base_pitch = match root_name.to_uppercase().as_str() {
            "C" => 0,
            "C#" | "DB" => 1,
            "D" => 2,
            "D#" | "EB" => 3,
            "E" => 4,
            "F" => 5,
            "F#" | "GB" => 6,
            "G" => 7,
            "G#" | "AB" => 8,
            "A" => 9,
            "A#" | "BB" => 10,
            "B" => 11,
            _ => return Err(CompileError::InvalidPitch(format!("Invalid chord root {}", root_name))),
        };

        // Default to octave 4 for chords
        let root_midi = 60 + base_pitch;

        let intervals = match quality {
            "" | "maj" | "M" | "Maj" => vec![0, 4, 7],
            "m" | "min" | "Min" => vec![0, 3, 7],
            "dim" | "Dim" => vec![0, 3, 6],
            "aug" | "Aug" => vec![0, 4, 8],
            "7" | "dom7" | "Dom7" => vec![0, 4, 7, 10],
            "maj7" | "M7" | "Maj7" => vec![0, 4, 7, 11],
            "m7" | "min7" | "Min7" => vec![0, 3, 7, 10],
            "m7b5" => vec![0, 3, 6, 10],
            "dim7" | "Dim7" => vec![0, 3, 6, 9],
            "sus2" | "Sus2" => vec![0, 2, 7],
            "sus4" | "Sus4" => vec![0, 5, 7],
            _ => return Err(CompileError::InvalidPitch(format!("Unknown chord quality '{}' in chord {}", quality, chord_str))),
        };

        let pitches = intervals.into_iter().map(|i| Pitch((root_midi + i) as u8)).collect();
        Ok(pitches)
    }
}
