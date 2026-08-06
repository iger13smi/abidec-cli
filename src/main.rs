mod decode;

use std::env;
use std::process::ExitCode;

use decode::{decode_types, parse_hex, parse_types, DecodeError};

fn main() -> ExitCode {
    let args: Vec<String> = env::args().skip(1).collect();
    match run(&args) {
        Ok(output) => {
            println!("{output}");
            ExitCode::SUCCESS
        }
        Err(error) => {
            eprintln!("error: {error}");
            ExitCode::from(2)
        }
    }
}

fn run(args: &[String]) -> Result<String, DecodeError> {
    if args.len() != 2 {
        return Err(DecodeError::Usage(
            "usage: abidec <types> <0x-data>".to_string(),
        ));
    }

    let types = parse_types(&args[0])?;
    let data = parse_hex(&args[1])?;
    let values = decode_types(&types, &data)?;
    Ok(values
        .iter()
        .map(ToString::to_string)
        .collect::<Vec<_>>()
        .join("\n"))
}
