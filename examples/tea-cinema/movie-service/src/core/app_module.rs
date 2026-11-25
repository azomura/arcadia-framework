use arcadia_macros::module;

use crate::modules::movie::MovieModule;

#[derive(Default)]
#[module(imports(MovieModule))]
pub struct AppModule {}
