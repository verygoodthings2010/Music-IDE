pub mod ast;
pub mod lexer;
pub mod parser;
pub mod compiler;

#[cfg(test)]
mod tests {
    use super::*;
    use lexer::Lexer;
    use parser::Parser;
    use compiler::Compiler;
    use music_engine::MusicEngine;
    use music_ir::Song;

    #[test]
    fn test_end_to_end_compilation() {
        let input = "
            tempo 120
            track piano {
                note C4 1beat
                note E4 1beat
                chord Cmaj7 4beat
            }
        ";

        // 1. Lexing
        let mut lexer = Lexer::new(input);
        let tokens = lexer.tokenize().expect("Lexer failed");
        
        // 2. Parsing
        let mut parser = Parser::new(tokens);
        let ast = parser.parse().expect("Parser failed");

        // 3. Compilation (Semantic Analysis) -> Operations
        let mut compiler = Compiler::new();
        let commands = compiler.compile(&ast).expect("Compiler failed");

        // 4. Execution -> IR
        let mut engine = MusicEngine::new(Song::new("E2E Test"));
        for cmd in commands {
            engine.execute(cmd).expect("Engine execution failed");
        }

        // Validate IR state
        assert_eq!(engine.song.tempo, 120);
        assert_eq!(engine.song.tracks.len(), 1);
        assert_eq!(engine.song.tracks[0].name, "piano");
        
        let voice = &engine.song.tracks[0].voices[0];
        assert_eq!(voice.notes.len(), 6); // C4, E4, and 4 notes for Cmaj7

        // 5. MIDI Export
        let midi_data = music_midi::export_midi(&engine.song).expect("Failed to export MIDI");
        std::fs::write("test_output.mid", midi_data).expect("Failed to write test.mid");
    }
}
