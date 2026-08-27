#[derive(Debug, Clone, PartialEq)]
pub enum Statement {
    Tempo(u32),
    Track {
        name: String,
        body: Vec<TrackStatement>,
    },
}

#[derive(Debug, Clone, PartialEq)]
pub enum TrackStatement {
    Note {
        pitch: String,
        duration: String,
    },
    Chord {
        name: String,
        duration: String,
    },
    Rest {
        duration: String,
    }
}
