use midly::{Smf, TrackEventKind};
use music_ir::{Song, Track, Voice, Note, Pitch, Articulation};
use music_time::{Tick, Duration};
use std::collections::HashMap;

#[derive(Debug)]
pub enum MidiError {
    ParseError(String),
    WriteError(String),
}

pub fn parse_midi(data: &[u8]) -> Result<Song, MidiError> {
    let smf = Smf::parse(data).map_err(|e| MidiError::ParseError(e.to_string()))?;
    
    let mut song = Song::new("Imported MIDI");
    
    // We'll iterate through all tracks in the MIDI file.
    for (i, midi_track) in smf.tracks.iter().enumerate() {
        let mut track = Track {
            id: format!("track_{}", i),
            name: format!("Track {}", i),
            voices: vec![Voice {
                id: format!("voice_{}_0", i),
                notes: vec![],
                chords: vec![],
            }],
        };
        
        let mut current_tick = 0u64;
        
        // HashMap to track active Note-On events.
        // Key: (channel, pitch), Value: (start_tick, velocity, id)
        let mut active_notes: HashMap<(u8, u8), (u64, u8, String)> = HashMap::new();
        
        for event in midi_track {
            current_tick += event.delta.as_int() as u64;
            
            match event.kind {
                TrackEventKind::Midi { channel, message } => {
                    match message {
                        midly::MidiMessage::NoteOn { key, vel } => {
                            let key_val = key.as_int();
                            let vel_val = vel.as_int();
                            let channel_val = channel.as_int();
                            
                            if vel_val > 0 {
                                // Note On
                                let note_id = format!("note_{}_{}_{}", i, current_tick, key_val);
                                active_notes.insert((channel_val, key_val), (current_tick, vel_val, note_id));
                            } else {
                                // Note Off (velocity 0 is often used as note off)
                                if let Some((start_tick, original_vel, note_id)) = active_notes.remove(&(channel_val, key_val)) {
                                    track.voices[0].notes.push(Note {
                                        id: note_id,
                                        pitch: Pitch(key_val),
                                        start: Tick(start_tick),
                                        duration: Duration(current_tick.saturating_sub(start_tick)),
                                        velocity: original_vel,
                                        articulation: Articulation::None,
                                    });
                                }
                            }
                        },
                        midly::MidiMessage::NoteOff { key, .. } => {
                            let key_val = key.as_int();
                            let channel_val = channel.as_int();
                            
                            if let Some((start_tick, original_vel, note_id)) = active_notes.remove(&(channel_val, key_val)) {
                                track.voices[0].notes.push(Note {
                                    id: note_id,
                                    pitch: Pitch(key_val),
                                    start: Tick(start_tick),
                                    duration: Duration(current_tick.saturating_sub(start_tick)),
                                    velocity: original_vel,
                                    articulation: Articulation::None,
                                });
                            }
                        },
                        _ => {}
                    }
                },
                _ => {}
            }
        }
        
        // Sort notes by start tick to ensure chronological order
        track.voices[0].notes.sort_by_key(|n| n.start);
        song.tracks.push(track);
    }
    
    Ok(song)
}

pub fn export_midi(song: &Song) -> Result<Vec<u8>, MidiError> {
    use midly::{Header, Format, Timing, TrackEvent, MidiMessage, MetaMessage};

    let mut smf = Smf::new(Header::new(
        Format::Parallel,
        Timing::Metrical(480.into()), // Hardcoded 480 PPQ for now
    ));

    for track_ir in &song.tracks {
        #[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
        enum EventType {
            NoteOff(u8),
            NoteOn(u8, u8),
        }

        let mut absolute_events: Vec<(u64, EventType)> = Vec::new();

        for voice in &track_ir.voices {
            for note in &voice.notes {
                let start = note.start.0;
                let end = start + note.duration.0;
                
                // Pushing NoteOn and NoteOff events
                absolute_events.push((start, EventType::NoteOn(note.pitch.0, note.velocity)));
                // We order NoteOff before NoteOn in the enum so that if they fall on the exact
                // same tick, the previous note ends before the new note begins (preventing truncation on some synths).
                absolute_events.push((end, EventType::NoteOff(note.pitch.0)));
            }
        }

        // Sort events chronologically by absolute tick. 
        absolute_events.sort_by_key(|(tick, _)| *tick);

        let mut current_tick = 0u64;
        let mut midi_track = Vec::new();

        for (tick, ev_type) in absolute_events {
            // Delta time calculation
            let delta = (tick - current_tick) as u32;
            current_tick = tick;

            let message = match ev_type {
                EventType::NoteOn(pitch, vel) => MidiMessage::NoteOn {
                    key: pitch.into(),
                    vel: vel.into(),
                },
                EventType::NoteOff(pitch) => MidiMessage::NoteOff {
                    key: pitch.into(),
                    vel: 0.into(),
                },
            };

            midi_track.push(TrackEvent {
                delta: delta.into(),
                kind: TrackEventKind::Midi {
                    channel: 0.into(),
                    message,
                },
            });
        }

        // End of track marker
        midi_track.push(TrackEvent {
            delta: 0.into(),
            kind: TrackEventKind::Meta(MetaMessage::EndOfTrack),
        });

        smf.tracks.push(midi_track);
    }

    let mut buffer = Vec::new();
    smf.write(&mut buffer).map_err(|e| MidiError::WriteError(e.to_string()))?;
    
    Ok(buffer)
}
