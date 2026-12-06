// Copyright 2019 PingCAP, Inc.

#[cfg(any(feature = "prost-codec", feature = "grpcio-prost-codec-opt-out"))]
extern crate prost_current as prost;
#[cfg(all(
    feature = "grpcio-prost-codec",
    not(feature = "grpcio-prost-codec-opt-out")
))]
extern crate prost_legacy as prost;

#[allow(dead_code)]
#[allow(unknown_lints)]
#[allow(clippy::all)]
#[allow(renamed_and_removed_lints)]
#[allow(bare_trait_objects)]
#[allow(unused_parens)]
#[allow(mismatched_lifetime_syntaxes)]
mod protos {
    include!(concat!(env!("OUT_DIR"), "/protos/mod.rs"));
}

#[cfg(all(
    test,
    any(
        feature = "prost-codec",
        feature = "grpcio-prost-codec",
        feature = "grpcio-prost-codec-opt-out"
    )
))]
mod tests {
    use super::protos::compat::{Record, Status};
    use prost::Message;

    #[test]
    fn enum_accessors_and_message_round_trip() {
        let mut record = Record::default();
        assert_eq!(record.get_status(), Status::Unknown);
        record.set_status(Status::Ready);
        record.set_required_status(Status::Ready);
        record.set_payload(b"payload".to_vec());
        let decoded = Record::decode(record.encode_to_vec().as_slice()).unwrap();
        assert_eq!(decoded, record);
        assert_eq!(decoded.get_status(), Status::Ready);
        assert_eq!(decoded.get_required_status(), Status::Ready);
        assert_eq!(decoded.get_payload(), b"payload");
    }

    #[test]
    #[should_panic(expected = "Unknown enum variant: 42")]
    fn optional_enum_accessor_rejects_unknown_values() {
        let record = Record {
            status: Some(42),
            ..Record::default()
        };
        record.get_status();
    }

    #[test]
    #[should_panic(expected = "Unknown enum variant: 42")]
    fn required_enum_accessor_rejects_unknown_values() {
        let record = Record {
            required_status: 42,
            ..Record::default()
        };
        record.get_required_status();
    }

    // Prost 0.14 derives `Copy` for messages whose fields are all `Copy`. The
    // Prost 0.11 generator from `grpcio-compiler` does not.
    #[cfg(any(feature = "prost-codec", feature = "grpcio-prost-codec-opt-out"))]
    #[test]
    fn prost_build_output_derives_copy() {
        use super::protos::compat::Position;

        fn assert_copy<T: Copy>() {}
        assert_copy::<Position>();

        let mut position = Position::default();
        position.set_index(7);
        let copied = position;
        assert_eq!(copied.get_index(), position.get_index());
    }
}
