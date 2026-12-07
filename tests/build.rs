// Copyright 2019 PingCAP, Inc.

use protobuf_build::Builder;

fn main() {
    let mut builder = Builder::new();
    builder.search_dir_for_protos("proto");
    // Select the generator explicitly, so that the code targets Prost 0.14
    // even when another crate enables `grpcio-prost-codec`.
    #[cfg(feature = "prost-codec")]
    builder.prost_generator(protobuf_build::ProstGenerator::ProstBuild);
    builder.generate()
}
