use std::fmt;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AbiType {
    Uint256,
    Address,
    Bool,
    Bytes32,
}

impl AbiType {
    pub fn parse(input: &str) -> Result<Self, DecodeError> {
        match input {
            "uint256" => Ok(Self::Uint256),
            "address" => Ok(Self::Address),
            "bool" => Ok(Self::Bool),
            "bytes32" => Ok(Self::Bytes32),
            other => Err(DecodeError::UnknownType(other.to_string())),
        }
    }

    pub fn word_size(self) -> usize {
        32
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Value {
    Uint256([u8; 32]),
    Address([u8; 20]),
    Bool(bool),
    Bytes32([u8; 32]),
}

impl fmt::Display for Value {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Uint256(bytes) => write!(f, "uint256=0x{}", hex(bytes)),
            Self::Address(bytes) => write!(f, "address=0x{}", hex(bytes)),
            Self::Bool(value) => write!(f, "bool={value}"),
            Self::Bytes32(bytes) => write!(f, "bytes32=0x{}", hex(bytes)),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DecodeError {
    UnknownType(String),
    MissingPrefix,
    EmptyHex,
    OddHexLength(usize),
    InvalidHexCharacter(char),
    WrongLength { expected: usize, actual: usize },
    DirtyAddressPadding,
    InvalidBool(u8),
    EmptyTypeList,
    Usage(String),
}

impl fmt::Display for DecodeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::UnknownType(name) => write!(f, "unknown type: {name}"),
            Self::MissingPrefix => write!(f, "hex data must start with 0x"),
            Self::EmptyHex => write!(f, "hex data is empty"),
            Self::OddHexLength(length) => write!(f, "hex data has odd length: {length}"),
            Self::InvalidHexCharacter(ch) => write!(f, "invalid hex character: {ch}"),
            Self::WrongLength { expected, actual } => {
                write!(f, "expected {expected} bytes of data, got {actual}")
            }
            Self::DirtyAddressPadding => write!(f, "address word has non-zero upper bytes"),
            Self::InvalidBool(value) => write!(f, "bool word must be 0 or 1, got {value}"),
            Self::EmptyTypeList => write!(f, "at least one type is required"),
            Self::Usage(message) => write!(f, "{message}"),
        }
    }
}

impl std::error::Error for DecodeError {}

pub fn parse_types(input: &str) -> Result<Vec<AbiType>, DecodeError> {
    let mut types = Vec::new();
    for part in input.split(',') {
        let trimmed = part.trim();
        if trimmed.is_empty() {
            return Err(DecodeError::EmptyTypeList);
        }
        types.push(AbiType::parse(trimmed)?);
    }
    if types.is_empty() {
        return Err(DecodeError::EmptyTypeList);
    }
    Ok(types)
}

pub fn parse_hex(input: &str) -> Result<Vec<u8>, DecodeError> {
    let trimmed = input.strip_prefix("0x").ok_or(DecodeError::MissingPrefix)?;
    if trimmed.is_empty() {
        return Err(DecodeError::EmptyHex);
    }
    if trimmed.len() % 2 != 0 {
        return Err(DecodeError::OddHexLength(trimmed.len()));
    }

    let mut output = Vec::with_capacity(trimmed.len() / 2);
    let chars: Vec<char> = trimmed.chars().collect();
    for pair in chars.chunks(2) {
        let high = hex_nibble(pair[0])?;
        let low = hex_nibble(pair[1])?;
        output.push((high << 4) | low);
    }
    Ok(output)
}

fn hex_nibble(ch: char) -> Result<u8, DecodeError> {
    match ch {
        '0'..='9' => Ok(ch as u8 - b'0'),
        'a'..='f' => Ok(ch as u8 - b'a' + 10),
        'A'..='F' => Ok(ch as u8 - b'A' + 10),
        _ => Err(DecodeError::InvalidHexCharacter(ch)),
    }
}

fn hex(bytes: &[u8]) -> String {
    const DIGITS: &[u8; 16] = b"0123456789abcdef";
    let mut output = String::with_capacity(bytes.len() * 2);
    for byte in bytes {
        output.push(DIGITS[(byte >> 4) as usize] as char);
        output.push(DIGITS[(byte & 0x0f) as usize] as char);
    }
    output
}

pub fn decode_types(specs: &[AbiType], data: &[u8]) -> Result<Vec<Value>, DecodeError> {
    if specs.is_empty() {
        return Err(DecodeError::EmptyTypeList);
    }

    let expected: usize = specs.iter().map(|kind| kind.word_size()).sum();
    if data.len() != expected {
        return Err(DecodeError::WrongLength {
            expected,
            actual: data.len(),
        });
    }

    let mut values = Vec::with_capacity(specs.len());
    for (index, kind) in specs.iter().enumerate() {
        let start = index * 32;
        let word = &data[start..start + 32];
        values.push(decode_word(*kind, word)?);
    }
    Ok(values)
}

fn decode_word(kind: AbiType, word: &[u8]) -> Result<Value, DecodeError> {
    debug_assert_eq!(word.len(), 32);
    match kind {
        AbiType::Uint256 => {
            let mut bytes = [0u8; 32];
            bytes.copy_from_slice(word);
            Ok(Value::Uint256(bytes))
        }
        AbiType::Address => {
            if word[..12].iter().any(|byte| *byte != 0) {
                return Err(DecodeError::DirtyAddressPadding);
            }
            let mut bytes = [0u8; 20];
            bytes.copy_from_slice(&word[12..]);
            Ok(Value::Address(bytes))
        }
        AbiType::Bool => {
            if word[..31].iter().any(|byte| *byte != 0) {
                return Err(DecodeError::InvalidBool(word[31]));
            }
            match word[31] {
                0 => Ok(Value::Bool(false)),
                1 => Ok(Value::Bool(true)),
                other => Err(DecodeError::InvalidBool(other)),
            }
        }
        AbiType::Bytes32 => {
            let mut bytes = [0u8; 32];
            bytes.copy_from_slice(word);
            Ok(Value::Bytes32(bytes))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn word(last: &str) -> Vec<u8> {
        let padded = format!("{last:0>64}");
        parse_hex(&format!("0x{padded}")).unwrap()
    }

    fn decode_one(kind: AbiType, last: &str) -> Value {
        let data = word(last);
        let mut values = decode_types(&[kind], &data).unwrap();
        values.remove(0)
    }

    #[test]
    fn parses_supported_types() {
        let types = parse_types("uint256, address,bool,bytes32").unwrap();
        assert_eq!(
            types,
            vec![
                AbiType::Uint256,
                AbiType::Address,
                AbiType::Bool,
                AbiType::Bytes32
            ]
        );
    }

    #[test]
    fn decodes_uint256_word() {
        let value = decode_one(AbiType::Uint256, "2a");
        assert_eq!(
            value.to_string(),
            "uint256=0x000000000000000000000000000000000000000000000000000000000000002a"
        );
    }

    #[test]
    fn decodes_address_word() {
        let value = decode_one(AbiType::Address, "1111111111111111111111111111111111111111");
        assert_eq!(
            value.to_string(),
            "address=0x1111111111111111111111111111111111111111"
        );
    }

    #[test]
    fn decodes_bool_word() {
        assert_eq!(decode_one(AbiType::Bool, "01").to_string(), "bool=true");
        assert_eq!(decode_one(AbiType::Bool, "00").to_string(), "bool=false");
    }

    #[test]
    fn decodes_bytes32_word() {
        let value = decode_one(AbiType::Bytes32, "ab");
        assert_eq!(
            value.to_string(),
            "bytes32=0x00000000000000000000000000000000000000000000000000000000000000ab"
        );
    }

    #[test]
    fn rejects_dirty_address_padding() {
        let mut data = word("11");
        data[0] = 1;
        assert_eq!(
            decode_types(&[AbiType::Address], &data),
            Err(DecodeError::DirtyAddressPadding)
        );
    }

    #[test]
    fn rejects_invalid_bool() {
        let data = word("02");
        assert_eq!(
            decode_types(&[AbiType::Bool], &data),
            Err(DecodeError::InvalidBool(2))
        );
    }

    #[test]
    fn rejects_wrong_payload_length() {
        let data = word("01");
        assert_eq!(
            decode_types(&[AbiType::Uint256, AbiType::Bool], &data),
            Err(DecodeError::WrongLength {
                expected: 64,
                actual: 32
            })
        );
    }

    #[test]
    fn parses_hex_with_uppercase_digits() {
        let bytes = parse_hex("0xAa").unwrap();
        assert_eq!(bytes, vec![0xaa]);
    }

    #[test]
    fn rejects_bad_hex_input() {
        assert_eq!(parse_hex("aa"), Err(DecodeError::MissingPrefix));
        assert_eq!(parse_hex("0x"), Err(DecodeError::EmptyHex));
        assert_eq!(parse_hex("0xabc"), Err(DecodeError::OddHexLength(3)));
        assert_eq!(
            parse_hex("0xzz"),
            Err(DecodeError::InvalidHexCharacter('z'))
        );
    }
}
