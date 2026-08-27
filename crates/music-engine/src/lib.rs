use music_ir::{Note, Song, Track, Voice};

#[derive(Debug, Clone, PartialEq)]
pub enum EngineError {
    TrackNotFound(String),
    VoiceNotFound(String),
    NoteNotFound(String),
    InvalidOperation(String),
}

/// A deterministic mutation operation for the Music Engine.
#[derive(Debug, Clone)]
pub enum Command {
    /// Add a new track to the song
    AddTrack { track_id: String, name: String },

    /// Add a new voice to an existing track
    AddVoice { track_id: String, voice_id: String },

    /// Add a note to a specific voice in a track
    AddNote {
        track_id: String,
        voice_id: String,
        note: Note,
    },

    /// Remove a note by ID
    RemoveNote {
        track_id: String,
        voice_id: String,
        note_id: String,
    },

    /// Transpose a specific note by a given number of semitones
    TransposeNote {
        track_id: String,
        voice_id: String,
        note_id: String,
        semitones: i8,
    },
    /// Set the song tempo
    SetTempo {
        bpm: u32,
    },
}

/// The transactional Music Engine that manages the truth (IR) and history.
#[derive(Debug, Default)]
pub struct MusicEngine {
    pub song: Song,
    undo_stack: Vec<Song>,
    redo_stack: Vec<Song>,
}

impl MusicEngine {
    pub fn new(song: Song) -> Self {
        Self {
            song,
            undo_stack: vec![],
            redo_stack: vec![],
        }
    }

    /// Executes a command transactionally.
    pub fn execute(&mut self, command: Command) -> Result<(), EngineError> {
        // Snapshot the current state for the transaction
        let snapshot = self.song.clone();

        match self.apply_command(command) {
            Ok(_) => {
                // If successful, push previous state to undo stack and clear redo
                self.undo_stack.push(snapshot);
                self.redo_stack.clear();
                Ok(())
            }
            Err(e) => {
                // Transaction rollback: restore from snapshot on failure
                self.song = snapshot;
                Err(e)
            }
        }
    }

    /// Internal command router & mutator. Returns Error if precondition fails.
    fn apply_command(&mut self, command: Command) -> Result<(), EngineError> {
        match command {
            Command::SetTempo { bpm } => {
                self.song.tempo = bpm;
                Ok(())
            }
            Command::AddTrack { track_id, name } => {
                if self.song.tracks.iter().any(|t| t.id == track_id) {
                    return Err(EngineError::InvalidOperation(
                        "Track ID already exists".to_string(),
                    ));
                }
                self.song.tracks.push(Track {
                    id: track_id,
                    name,
                    voices: vec![],
                });
                Ok(())
            }
            Command::AddVoice { track_id, voice_id } => {
                let track = self.track_mut(&track_id)?;
                if track.voices.iter().any(|v| v.id == voice_id) {
                    return Err(EngineError::InvalidOperation(
                        "Voice ID already exists".to_string(),
                    ));
                }
                track.voices.push(Voice {
                    id: voice_id,
                    notes: vec![],
                    chords: vec![],
                });
                Ok(())
            }
            Command::AddNote {
                track_id,
                voice_id,
                note,
            } => {
                let voice = self.voice_mut(&track_id, &voice_id)?;
                if voice.notes.iter().any(|n| n.id == note.id) {
                    return Err(EngineError::InvalidOperation(
                        "Note ID already exists".to_string(),
                    ));
                }
                voice.notes.push(note);
                // Maintain notes ordered by start tick
                voice.notes.sort_by_key(|n| n.start);
                Ok(())
            }
            Command::RemoveNote {
                track_id,
                voice_id,
                note_id,
            } => {
                let voice = self.voice_mut(&track_id, &voice_id)?;
                let initial_len = voice.notes.len();
                voice.notes.retain(|n| n.id != note_id);
                if voice.notes.len() == initial_len {
                    return Err(EngineError::NoteNotFound(note_id));
                }
                Ok(())
            }
            Command::TransposeNote {
                track_id,
                voice_id,
                note_id,
                semitones,
            } => {
                let voice = self.voice_mut(&track_id, &voice_id)?;
                let note = voice
                    .notes
                    .iter_mut()
                    .find(|n| n.id == note_id)
                    .ok_or(EngineError::NoteNotFound(note_id.to_string()))?;

                let new_pitch = (note.pitch.0 as i16 + semitones as i16).clamp(0, 127) as u8;
                note.pitch.0 = new_pitch;
                Ok(())
            }
        }
    }

    /// Undo the last operation
    pub fn undo(&mut self) -> bool {
        if let Some(prev) = self.undo_stack.pop() {
            self.redo_stack.push(self.song.clone());
            self.song = prev;
            true
        } else {
            false
        }
    }

    /// Redo the last undone operation
    pub fn redo(&mut self) -> bool {
        if let Some(next) = self.redo_stack.pop() {
            self.undo_stack.push(self.song.clone());
            self.song = next;
            true
        } else {
            false
        }
    }

    // --- Helpers ---

    fn track_mut(&mut self, track_id: &str) -> Result<&mut Track, EngineError> {
        self.song
            .tracks
            .iter_mut()
            .find(|t| t.id == track_id)
            .ok_or_else(|| EngineError::TrackNotFound(track_id.to_string()))
    }

    fn voice_mut(&mut self, track_id: &str, voice_id: &str) -> Result<&mut Voice, EngineError> {
        let track = self.track_mut(track_id)?;
        track
            .voices
            .iter_mut()
            .find(|v| v.id == voice_id)
            .ok_or_else(|| EngineError::VoiceNotFound(voice_id.to_string()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use music_ir::{Articulation, Pitch};
    use music_time::{Duration, Tick};

    #[test]
    fn test_transactional_undo_redo() {
        let mut engine = MusicEngine::default();

        // 1. Add Track
        assert!(engine
            .execute(Command::AddTrack {
                track_id: "t1".to_string(),
                name: "Piano".to_string()
            })
            .is_ok());

        // 2. Add Voice
        assert!(engine
            .execute(Command::AddVoice {
                track_id: "t1".to_string(),
                voice_id: "v1".to_string()
            })
            .is_ok());

        // 3. Add Note
        let note = Note {
            id: "n1".to_string(),
            pitch: Pitch(60), // Middle C
            start: Tick(0),
            duration: Duration(480),
            velocity: 100,
            articulation: Articulation::None,
        };

        assert!(engine
            .execute(Command::AddNote {
                track_id: "t1".to_string(),
                voice_id: "v1".to_string(),
                note: note.clone(),
            })
            .is_ok());

        assert_eq!(engine.song.tracks[0].voices[0].notes.len(), 1);

        // Undo Add Note
        assert!(engine.undo());
        assert_eq!(engine.song.tracks[0].voices[0].notes.len(), 0);

        // Redo Add Note
        assert!(engine.redo());
        assert_eq!(engine.song.tracks[0].voices[0].notes.len(), 1);

        // 4. Test Rollback on Failure
        let res = engine.execute(Command::AddVoice {
            track_id: "t1".to_string(),
            voice_id: "v1".to_string(), // Already exists
        });
        assert!(res.is_err()); // Fails precondition

        // Ensure state wasn't partially corrupted
        assert_eq!(engine.song.tracks[0].voices.len(), 1);
    }
}
