use std::io::{self, Read, Write};
use std::env;
use std::fs;
use music_dsl::lexer::Lexer;
use music_dsl::parser::Parser;
use music_dsl::compiler::Compiler;
use music_engine::MusicEngine;
use music_ir::Song;

fn main() {
    let args: Vec<String> = env::args().collect();
    let mut input_midi_path = None;
    
    let mut i = 1;
    while i < args.len() {
        if args[i] == "--input" && i + 1 < args.len() {
            input_midi_path = Some(args[i + 1].clone());
            i += 2;
        } else {
            i += 1;
        }
    }

    let initial_song = if let Some(path) = input_midi_path {
        let data = match fs::read(&path) {
            Ok(d) => d,
            Err(e) => {
                eprintln!("Failed to read input MIDI: {}", e);
                std::process::exit(1);
            }
        };
        match music_midi::parse_midi(&data) {
            Ok(s) => s,
            Err(e) => {
                eprintln!("Failed to parse MIDI: {:?}", e);
                std::process::exit(1);
            }
        }
    } else {
        Song::new("AI Generated")
    };

    let mut input = String::new();
    if let Err(e) = io::stdin().read_to_string(&mut input) {
        eprintln!("Failed to read stdin: {}", e);
        std::process::exit(1);
    }

    let mut lexer = Lexer::new(&input);
    let tokens = match lexer.tokenize() {
        Ok(t) => t,
        Err(e) => {
            eprintln!("Lexer error: {:?}", e);
            std::process::exit(1);
        }
    };

    let mut parser = Parser::new(tokens);
    let ast = match parser.parse() {
        Ok(a) => a,
        Err(e) => {
            eprintln!("Parser error: {:?}", e);
            std::process::exit(1);
        }
    };

    let mut compiler = Compiler::new();
    let commands = match compiler.compile(&ast, &initial_song) {
        Ok(c) => c,
        Err(e) => {
            eprintln!("Compile error: {:?}", e);
            std::process::exit(1);
        }
    };

    let mut engine = MusicEngine::new(initial_song);
    for cmd in commands {
        if let Err(e) = engine.execute(cmd) {
            eprintln!("Engine error: {:?}", e);
            std::process::exit(1);
        }
    }

    let midi_data = match music_midi::export_midi(&engine.song) {
        Ok(d) => d,
        Err(e) => {
            eprintln!("MIDI export error: {:?}", e);
            std::process::exit(1);
        }
    };

    if let Err(e) = io::stdout().write_all(&midi_data) {
        eprintln!("Failed to write to stdout: {}", e);
        std::process::exit(1);
    }
}
