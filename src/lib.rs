use std::fmt;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DecodeError {
    EmptyFields,
    EmptyFieldName,
    InvalidFieldName(String),
    DuplicateField(String),
    InvalidMask(String),
    InvalidValue(String),
    MissingValue,
    MissingFields,
    UnknownArgument(String),
}

impl fmt::Display for DecodeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::EmptyFields => write!(f, "the field list is empty"),
            Self::EmptyFieldName => write!(f, "a field name is empty"),
            Self::InvalidFieldName(name) => write!(f, "invalid field name: {name}"),
            Self::DuplicateField(name) => write!(f, "duplicate field name: {name}"),
            Self::InvalidMask(mask) => write!(f, "invalid mask: {mask}"),
            Self::InvalidValue(value) => write!(f, "invalid value: {value}"),
            Self::MissingValue => write!(f, "missing integer value"),
            Self::MissingFields => write!(f, "missing --fields argument"),
            Self::UnknownArgument(arg) => write!(f, "unknown argument: {arg}"),
        }
    }
}

impl std::error::Error for DecodeError {}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Field {
    pub name: String,
    pub mask: u64,
}

impl Field {
    pub fn new(name: impl Into<String>, mask: u64) -> Self {
        Self { name: name.into(), mask }
    }
}

pub fn parse_value(text: &str) -> Result<u64, DecodeError> {
    let cleaned = text.trim().replace('_', "");
    if cleaned.is_empty() {
        return Err(DecodeError::InvalidValue(text.to_string()));
    }
    let (digits, radix) = if let Some(rest) = cleaned.strip_prefix("0x").or_else(|| cleaned.strip_prefix("0X")) {
        (rest, 16)
    } else if let Some(rest) = cleaned.strip_prefix("0b").or_else(|| cleaned.strip_prefix("0B")) {
        (rest, 2)
    } else {
        (cleaned.as_str(), 10)
    };
    if digits.is_empty() {
        return Err(DecodeError::InvalidValue(text.to_string()));
    }
    u64::from_str_radix(digits, radix).map_err(|_| DecodeError::InvalidValue(text.to_string()))
}

fn parse_mask(text: &str) -> Result<u64, DecodeError> {
    parse_value(text).map_err(|_| DecodeError::InvalidMask(text.to_string()))
}

fn valid_name(name: &str) -> bool {
    let mut chars = name.chars();
    match chars.next() {
        Some(first) if first.is_ascii_alphabetic() || first == '_' => {}
        _ => return false,
    }
    chars.all(|character| character.is_ascii_alphanumeric() || character == '_' || character == '-')
}

pub fn parse_fields(spec: &str) -> Result<Vec<Field>, DecodeError> {
    if spec.trim().is_empty() {
        return Err(DecodeError::EmptyFields);
    }
    let mut fields = Vec::new();
    let mut auto_bit = 0u32;
    for raw in spec.split(',') {
        let item = raw.trim();
        if item.is_empty() {
            return Err(DecodeError::EmptyFieldName);
        }
        let (name, mask) = match item.split_once('=') {
            Some((name, mask_text)) => {
                let name = name.trim();
                let mask = parse_mask(mask_text.trim())?;
                (name, mask)
            }
            None => {
                let shift = auto_bit;
                auto_bit = auto_bit.saturating_add(1);
                if shift >= 64 {
                    return Err(DecodeError::InvalidMask(item.to_string()));
                }
                (item, 1u64 << shift)
            }
        };
        if name.is_empty() {
            return Err(DecodeError::EmptyFieldName);
        }
        if !valid_name(name) {
            return Err(DecodeError::InvalidFieldName(name.to_string()));
        }
        if fields.iter().any(|field: &Field| field.name.as_str() == name) {
            return Err(DecodeError::DuplicateField(name.to_string()));
        }
        fields.push(Field::new(name, mask));
    }
    Ok(fields)
}

pub fn decode(value: u64, fields: &[Field]) -> Vec<&Field> {
    fields.iter().filter(|field| value & field.mask != 0).collect()
}

pub fn render(value: u64, fields: &[Field]) -> String {
    decode(value, fields)
        .into_iter()
        .map(|field| format!("{}={}", field.name, value & field.mask))
        .collect::<Vec<_>>()
        .join("\n")
}
