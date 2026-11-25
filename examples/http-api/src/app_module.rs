use arcadia_macros::module;

use crate::modules::demo::DemoModule;

#[module(imports(DemoModule))]
pub struct AppModule {}
