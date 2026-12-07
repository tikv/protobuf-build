// Copyright 2019 PingCAP, Inc.

use protobuf_build::Builder;

fn main() {
    let mut builder = Builder::new();
    builder.search_dir_for_protos("proto");
    // This file also builds as a test of the root package, so check the
    // feature of the `tests` package at run time instead of with `cfg`.
    if std::env::var_os("CARGO_FEATURE_GRPCIO_PROST_CODEC_OPT_OUT").is_some() {
        builder.grpcio_prost_generator(false);
    }
    builder.generate()
}
