use std::env;
use std::process::ExitCode;

use bitfield_core::{parse_fields, parse_value, render, DecodeError};

const HELP: &str = "Usage: bitfield <value> --fields <spec>\n\nDecode an integer into named bit fields.\n\nArguments:\n  <value>              decimal, 0x hex, or 0b binary integer\n  -f, --fields <spec>  comma-separated names or name=mask entries\n\nExamples:\n  bitfield 11 --fields a,b,c,d\n  bitfield 0b1010 --fields read=0x2,write=0x4,exec=0x8\n";

fn run(args: &[String]) -> Result<String, DecodeError> {
    let mut value = None;
    let mut fields = None;
    let mut index = 0;
    while index < args.len() {
        let arg = args[index].as_str();
        match arg {
            "-h" | "--help" => return Ok(HELP.to_string()),
            "-f" | "--fields" => {
                index += 1;
                let spec = args.get(index).ok_or(DecodeError::MissingFields)?;
                fields = Some(spec.as_str());
            }
            other if other.starts_with('-') && other.len() > 1 => {
                return Err(DecodeError::UnknownArgument(other.to_string()));
            }
            other => {
                if value.is_some() {
                    return Err(DecodeError::UnknownArgument(other.to_string()));
                }
                value = Some(other);
            }
        }
        index += 1;
    }
    let value = value.ok_or(DecodeError::MissingValue)?;
    let fields = fields.ok_or(DecodeError::MissingFields)?;
    let value = parse_value(value)?;
    let fields = parse_fields(fields)?;
    Ok(render(value, &fields))
}

fn main() -> ExitCode {
    let args: Vec<String> = env::args().skip(1).collect();
    match run(&args) {
        Ok(output) => {
            if !output.is_empty() {
                println!("{output}");
            }
            ExitCode::SUCCESS
        }
        Err(error) => {
            eprintln!("error: {error}");
            ExitCode::from(2)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn args(items: &[&str]) -> Vec<String> {
        items.iter().map(|item| item.to_string()).collect()
    }

    #[test]
    fn decodes_cli_example() {
        let output = run(&args(&["11", "--fields", "a,b,c,d"])).unwrap();
        assert_eq!(output, "a=1\nb=2\nd=8");
    }

    #[test]
    fn accepts_short_fields_flag() {
        let output = run(&args(&["0b1010", "-f", "read=0x2,write=0x4,exec=0x8"])).unwrap();
        assert_eq!(output, "read=2\nexec=8");
    }

    #[test]
    fn reports_missing_arguments() {
        assert_eq!(run(&args(&["11"])).unwrap_err(), DecodeError::MissingFields);
        assert_eq!(run(&args(&["--fields", "a"])).unwrap_err(), DecodeError::MissingValue);
    }
}
