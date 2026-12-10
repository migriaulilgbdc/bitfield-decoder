use bitfield_core::{parse_fields, parse_value, render, DecodeError};

#[test]
fn accepts_full_width_masks() {
    let fields = parse_fields("top=0x8000000000000000").unwrap();
    assert_eq!(render(1u64 << 63, &fields), "top=9223372036854775808");
}

#[test]
fn zero_mask_fields_never_render() {
    let fields = parse_fields("off=0x0,on=0x1").unwrap();
    assert_eq!(render(1, &fields), "on=1");
}

#[test]
fn rejects_value_overflow() {
    let error = parse_value("0x10000000000000000").unwrap_err();
    assert!(matches!(error, DecodeError::InvalidValue(_)));
}
