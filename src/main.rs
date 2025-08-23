use clap::{Parser, ValueEnum};
use log::{debug, error, info, warn};
use soul_lib::compiler::tokens::lexer::Lexer;
use soul_lib::compiler::tokens::{Token, TokenType};
use std::fs::{self, File, read_to_string};
use std::io::Write;
use std::path::PathBuf;
use std::time::Instant;

extern crate soul_lib;

#[derive(Debug, Clone, ValueEnum, PartialEq)]
pub enum DebugFlag {
    Lexer,
    Ast,
    File,
}

impl std::fmt::Display for DebugFlag {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            DebugFlag::Lexer => write!(f, "LEXER"),
            DebugFlag::Ast => write!(f, "AST"),
            DebugFlag::File => write!(f, "FILE"),
        }
    }
}

#[derive(Parser)]
#[command(name = "soul")]
#[command(about = "Soul Language Compiler", long_about = None)]
#[command(version)]
pub struct Args {
    /// The Soul source file to compile
    #[arg(value_name = "FILE")]
    pub file: PathBuf,

    /// Enable debug mode with optional specific debug flags
    #[arg(short, long, value_delimiter = ',', num_args = 0..)]
    pub debug: Vec<DebugFlag>,

    /// Increase verbosity (can be used multiple times: -v, -vv, -vvv)
    #[arg(short, long, action = clap::ArgAction::Count)]
    pub verbose: u8,

    /// Suppress all output except errors
    #[arg(short, long)]
    pub quiet: bool,
}

fn main() {
    let args = Args::parse();

    // Initialize logger based on verbosity level
    init_logger(&args);

    // Print banner at info level
    info!("Soul Language Compiler v1.0");
    info!("====================");

    // Validate file exists and has .soul extension
    if !args.file.exists() {
        error!("File not found: {}", args.file.display());
        std::process::exit(1);
    }

    if let Some(ext) = args.file.extension() {
        if ext != "soul" {
            warn!("Expected .soul file, got: {}", args.file.display());
        }
    } else {
        warn!(
            "File has no extension, expected .soul: {}",
            args.file.display()
        );
    }

    // Handle debug mode
    let debug_enabled = !args.debug.is_empty();

    if debug_enabled {
        info!("Debug mode enabled");

        if args.debug.is_empty() {
            debug!("General debug logging enabled");
        } else {
            debug!("Specific debug flags:");
            for flag in &args.debug {
                debug!("  • {}", flag);
            }
        }
    }

    // Print compilation info
    info!("Compiling: {}", args.file.display());

    // TODO: Add actual compilation logic here
    // For now, just show what we would do
    compile_file(&args.file, &args.debug);
}

fn init_logger(args: &Args) {
    use env_logger::{Builder, Target};
    use log::LevelFilter;

    let mut builder = Builder::from_default_env();

    // Set log level based on verbosity, quiet, and debug flags
    let level = if args.quiet {
        LevelFilter::Error
    } else if !args.debug.is_empty() {
        // When debug mode is enabled, use at least Debug level
        match args.verbose {
            0 => LevelFilter::Debug,
            _ => LevelFilter::Trace,
        }
    } else {
        match args.verbose {
            0 => LevelFilter::Info,
            1 => LevelFilter::Debug,
            _ => LevelFilter::Trace,
        }
    };

    builder
        .filter_level(level)
        .target(Target::Stderr)
        .format_timestamp(None)
        .format_module_path(false)
        .format_target(false);

    builder.init();
}

fn reproduce_file(file: &PathBuf, tokens: &Vec<Token>) {
    // Place files in build/
    let lexer_out_filename = format!(
        "build/{}.lexer.soul",
        file.file_stem().unwrap().to_string_lossy()
    );

    // Create a new file to write the tokens
    let mut output_file =
        File::create(lexer_out_filename.clone()).expect("Failed to create lexer.out.soul");

    // Track current position in the output
    let mut current_line = 1;
    let mut current_col = 1;

    for token in tokens {
        // Skip EOF tokens as they don't represent actual content
        if matches!(token.kind, TokenType::EOF) {
            break;
        }

        let token_line = token.line;
        let token_col = token.col;

        // Add newlines to reach the correct line
        while current_line < token_line {
            writeln!(output_file).expect("Failed to write newline");
            current_line += 1;
            current_col = 1;
        }

        // Add spaces to reach the correct column
        while current_col < token_col {
            write!(output_file, " ").expect("Failed to write space");
            current_col += 1;
        }

        // Write the token content
        let token_content = token.kind.to_string();
        write!(output_file, "{}", token_content).expect("Failed to write token");
        current_col += token_content.len();
    }

    info!("Reproduced file written to {}", lexer_out_filename);
}

fn compile_file(file: &PathBuf, debug_flags: &[DebugFlag]) {
    info!("Starting compilation...");

    // Load file
    let file_content = read_to_string(file).expect("Failed to read source file");

    // Let's then lex it
    let mut lexer = Lexer::new(&file_content);

    debug!("Starting lexer...");
    let lexer_start = Instant::now();
    let tokens = lexer.collect_results();
    let lexer_duration = lexer_start.elapsed();
    info!("Lexer completed in {:.2?}", lexer_duration);

    // Let's process any errors
    if !tokens.1.is_empty() {
        for error in tokens.1 {
            error!("{}: {}", file.display(), error);
        }
        std::process::exit(1);
    }

    // Simulate compilation stages
    if debug_flags.contains(&DebugFlag::Lexer) {
        debug!("Lexer output:");

        // mkdir build/ if it doesn't exist
        fs::create_dir_all("build").expect("Failed to create build directory");

        if debug_flags.contains(&DebugFlag::File) {
            debug!("Writing lexer tokens to lexer.out...");
            // Place files in build/
            let lexer_out_filename = format!(
                "build/{}.lexer.toks",
                file.file_stem().unwrap().to_string_lossy()
            );
            let mut output_file =
                File::create(&lexer_out_filename).expect("Failed to create lexer.out file");
            for token in &tokens.0 {
                writeln!(output_file, "{:?}", token).expect("Failed to write to lexer.out");
            }
            info!("Lexer tokens written to {}", lexer_out_filename);

            reproduce_file(file, &tokens.0);
        } else {
            for token in &tokens.0 {
                debug!("{:?}", token);
            }
        }
    }
    if debug_flags.contains(&DebugFlag::Ast) {
        debug!("Building AST...");
    }

    debug!("Code generation...");
    debug!("Linking...");

    info!("Compilation completed successfully!");
}
