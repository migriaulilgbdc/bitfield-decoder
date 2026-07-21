use bitfield_core::{decode, parse_fields, parse_value, render, DecodeError};

#[test]
fn bare_fields_map_to_increasing_bits() {
    let fields = parse_fields("a,b,c,d").unwrap();
    let masks: Vec<u64> = fields.iter().map(|field| field.mask).collect();
    assert_eq!(masks, vec![1, 2, 4, 8]);
}

#[test]
fn decodes_example_value() {
    let fields = parse_fields("a,b,c,d").unwrap();
    assert_eq!(render(11, &fields), "a=1\nb=2\nd=8");
    let names: Vec<&str> = decode(11, &fields)
        .into_iter()
        .map(|field| field.name.as_str())
        .collect();
    assert_eq!(names, vec!["a", "b", "d"]);
}

#[test]
fn explicit_masks_and_numeric_forms() {
    let fields = parse_fields("read=0x2,write=0x4,exec=0b1000").unwrap();
    assert_eq!(fields[0].mask, 2);
    assert_eq!(fields[1].mask, 4);
    assert_eq!(fields[2].mask, 8);
    assert_eq!(parse_value("0b1010").unwrap(), 10);
    assert_eq!(parse_value("1_000").unwrap(), 1000);
    assert_eq!(render(0b1010, &fields), "read=2\nexec=8");
}

#[test]
fn rejects_bad_specs() {
    assert_eq!(parse_fields("").unwrap_err(), DecodeError::EmptyFields);
    assert_eq!(parse_fields("a,,b").unwrap_err(), DecodeError::EmptyFieldName);
    assert_eq!(parse_fields("a,a").unwrap_err(), DecodeError::DuplicateField("a".to_string()));
    assert_eq!(parse_fields("1a").unwrap_err(), DecodeError::InvalidFieldName("1a".to_string()));
    assert_eq!(parse_fields("a=0x").unwrap_err(), DecodeError::InvalidMask("0x".to_string()));
}
