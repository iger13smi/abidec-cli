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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn run_decodes_two_words() {
        let args = vec![
            "uint256,address".to_string(),
            "0x000000000000000000000000000000000000000000000000000000000000002a0000000000000000000000001111111111111111111111111111111111111111".to_string(),
        ];
        let output = run(&args).unwrap();
        assert!(output.starts_with("uint256=0x"));
        assert!(output.contains("address=0x1111111111111111111111111111111111111111"));
    }

    #[test]
    fn run_requires_two_args() {
        let error = run(&[]).unwrap_err();
        assert!(matches!(error, DecodeError::Usage(_)));
    }
}
