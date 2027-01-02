#![forbid(unsafe_code)]

//! gradient-generator — SVG/CSS gradient CLI.
use std::env;
use std::process::ExitCode;

fn usage() -> ! {
    eprintln!("usage:");
    eprintln!(
        "  gradient-generator svg <spec> [w] [h]   spec: 'linear:0,#f00;1,#00f' or 'radial:...'"
    );
    eprintln!("  gradient-generator css <spec>           emit CSS gradient()");
    eprintln!("  gradient-generator stops <spec>         list parsed stops");
    std::process::exit(2);
}

fn main() -> ExitCode {
    let args: Vec<String> = env::args().skip(1).collect();
    if args.len() < 2 {
        usage();
    }
    let g: gradient_generator::Gradient = match args[1].parse() {
        Ok(g) => g,
        Err(e) => {
            eprintln!("gradient-generator: {e}");
            return ExitCode::FAILURE;
        }
    };
    match args[0].as_str() {
        "svg" => {
            let w: u32 = args.get(2).and_then(|s| s.parse().ok()).unwrap_or(800);
            let h: u32 = args.get(3).and_then(|s| s.parse().ok()).unwrap_or(400);
            print!("{}", g.to_svg_document(w, h));
        }
        "css" => println!("{}", g.to_css()),
        "stops" => {
            for s in g.stops() {
                println!("{:.3} {}", s.offset, s.color);
            }
        }
        _ => usage(),
    }
    ExitCode::SUCCESS
}
