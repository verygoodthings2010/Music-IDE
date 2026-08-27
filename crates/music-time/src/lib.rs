/// Represents a precise, absolute musical tick (often PPQ - Pulses Per Quarter).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Tick(pub u64);

/// Represents a duration in musical ticks.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Duration(pub u64);

impl std::ops::Add<Duration> for Tick {
    type Output = Tick;
    fn add(self, rhs: Duration) -> Tick {
        Tick(self.0 + rhs.0)
    }
}

impl std::ops::Sub<Duration> for Tick {
    type Output = Tick;
    fn sub(self, rhs: Duration) -> Tick {
        Tick(self.0.saturating_sub(rhs.0))
    }
}

impl std::ops::Sub<Tick> for Tick {
    type Output = Duration;
    fn sub(self, rhs: Tick) -> Duration {
        Duration(self.0.saturating_sub(rhs.0))
    }
}

/// A beat fraction (e.g. 1.5 beats).
#[derive(Debug, Clone, Copy, PartialEq, PartialOrd)]
pub struct Beat(pub f64);

/// Standard time signature representation.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TimeSignature {
    pub numerator: u8,
    pub denominator: u8,
}

impl Default for TimeSignature {
    fn default() -> Self {
        Self {
            numerator: 4,
            denominator: 4,
        }
    }
}

/// Tempo in Beats Per Minute (BPM).
#[derive(Debug, Clone, Copy, PartialEq, PartialOrd)]
pub struct Tempo {
    pub bpm: f64,
}

impl Default for Tempo {
    fn default() -> Self {
        Self { bpm: 120.0 }
    }
}

/// An event in the tempo map.
#[derive(Debug, Clone, Copy)]
pub struct TempoEvent {
    pub tick: Tick,
    pub tempo: Tempo,
}

/// An event in the meter map.
#[derive(Debug, Clone, Copy)]
pub struct MeterEvent {
    pub tick: Tick,
    pub time_signature: TimeSignature,
}

/// Maps absolute ticks to real-time seconds.
#[derive(Debug, Clone)]
pub struct TempoMap {
    pub ppq: u16,
    pub events: Vec<TempoEvent>,
}

impl TempoMap {
    pub fn new(ppq: u16) -> Self {
        Self {
            ppq,
            events: vec![TempoEvent {
                tick: Tick(0),
                tempo: Tempo::default(),
            }],
        }
    }

    pub fn add_tempo_event(&mut self, tick: Tick, tempo: Tempo) {
        // Ensure sorted insertion or replace if tick matches
        if let Some(pos) = self.events.iter().position(|e| e.tick == tick) {
            self.events[pos].tempo = tempo;
        } else {
            self.events.push(TempoEvent { tick, tempo });
            self.events.sort_by_key(|e| e.tick);
        }
    }
}

/// Maps ticks to bars and beats.
#[derive(Debug, Clone)]
pub struct MeterMap {
    pub ppq: u16,
    pub events: Vec<MeterEvent>,
}

impl MeterMap {
    pub fn new(ppq: u16) -> Self {
        Self {
            ppq,
            events: vec![MeterEvent {
                tick: Tick(0),
                time_signature: TimeSignature::default(),
            }],
        }
    }

    pub fn add_meter_event(&mut self, tick: Tick, time_signature: TimeSignature) {
        if let Some(pos) = self.events.iter().position(|e| e.tick == tick) {
            self.events[pos].time_signature = time_signature;
        } else {
            self.events.push(MeterEvent {
                tick,
                time_signature,
            });
            self.events.sort_by_key(|e| e.tick);
        }
    }
}
