use crate::wrapper::WrapperGen;
use crate::{get_protoc, Builder, ProstGenerator};

impl Builder {
    pub fn generate_files(&self) {
        std::env::set_var("PROTOC", get_protoc());

        let generator = self.prost_generator();

        #[cfg(feature = "grpcio-prost-codec")]
        if generator == ProstGenerator::GrpcioCompiler {
            grpcio_compiler::prost_codegen::compile_protos(
                &self.files,
                &self.includes,
                &self.out_dir,
            )
            .unwrap();
        }
        if generator == ProstGenerator::ProstBuild {
            prost_build::Config::new()
                .out_dir(&self.out_dir)
                .compile_protos(&self.files, &self.includes)
                .unwrap();
        }

        self.list_rs_files()
            .for_each(|path| WrapperGen::new(path, self.wrapper_opts, generator).write());
    }
}
