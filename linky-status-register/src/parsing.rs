use crate::errors::StatusRegisterError;

/// Parses a hex string representation of the status register into a u32.
/// The input string should be 8 characters long, representing 32 bits.
pub(crate) fn parse_hex(input: &str) -> Result<u32, StatusRegisterError> {
    if input.is_empty() {
        return Err(StatusRegisterError::EmptyInput);
    }

    // clean whitespace
    let input = input.trim();

    u32::from_str_radix(input, 16).map_err(|_| StatusRegisterError::InvalidHex(input.to_string()))
}

/// Parses a decimal string representation of the status register into a u32.
pub(crate) fn parse_decimal(input: &str) -> Result<u32, StatusRegisterError> {
    if input.is_empty() {
        return Err(StatusRegisterError::EmptyInput);
    }

    // clean whitespace
    let input = input.trim();

    input
        .parse::<u32>()
        .map_err(|_| StatusRegisterError::InvalidDecimal(input.to_string()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_hex_valid() {
        assert_eq!(parse_hex("00000001").unwrap(), 1);
        assert_eq!(parse_hex("FFFFFFFF").unwrap(), 0xFFFFFFFF);
        assert_eq!(parse_hex("A").unwrap(), 10);
        assert_eq!(parse_hex("  10  ").unwrap(), 16);
    }

    #[test]
    fn test_parse_hex_invalid() {
        assert!(matches!(
            parse_hex("G"),
            Err(StatusRegisterError::InvalidHex(_))
        ));
        assert!(matches!(
            parse_hex(""),
            Err(StatusRegisterError::EmptyInput)
        ));
    }

    #[test]
    fn test_parse_decimal_valid() {
        assert_eq!(parse_decimal("1").unwrap(), 1);
        assert_eq!(parse_decimal("4294967295").unwrap(), 4294967295);
        assert_eq!(parse_decimal("  123  ").unwrap(), 123);
    }

    #[test]
    fn test_parse_decimal_invalid() {
        assert!(matches!(
            parse_decimal("abc"),
            Err(StatusRegisterError::InvalidDecimal(_))
        ));
        assert!(matches!(
            parse_decimal(""),
            Err(StatusRegisterError::EmptyInput)
        ));
    }
}
