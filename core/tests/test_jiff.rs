#![cfg(all(feature = "v2", feature = "jiff1"))]

use jiff1_dep::{civil, Span, Timestamp, ZonedDateTime};
use paperclip_core::v2::{
    models::{DataType, DataTypeFormat},
    schema::TypedData,
};

fn assert_string_format<T: TypedData>(format: DataTypeFormat) {
    assert_eq!(T::data_type(), DataType::String);
    assert_eq!(T::format(), Some(format));
}

#[test]
fn jiff1_types_are_formatted_strings() {
    assert_string_format::<Timestamp>(DataTypeFormat::DateTime);
    assert_string_format::<civil::Date>(DataTypeFormat::Date);

    // `date-time` requires an RFC 3339 value, which these types don't produce.
    assert_string_format::<ZonedDateTime>(DataTypeFormat::Other);
    assert_string_format::<civil::DateTime>(DataTypeFormat::Other);
    assert_string_format::<civil::Time>(DataTypeFormat::Other);
    assert_string_format::<Span>(DataTypeFormat::Other);
}

// Compile-time check that the types can be used directly in operations.
#[cfg(feature = "actix-base")]
const _: () = {
    const fn assert_operation_modifier<T: paperclip_core::v2::OperationModifier>() {}
    assert_operation_modifier::<Timestamp>();
    assert_operation_modifier::<ZonedDateTime>();
};
