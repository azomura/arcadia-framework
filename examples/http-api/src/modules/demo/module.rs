use arcadia_macros::module;

use super::controller::DemoController;

#[derive(Default)]
#[module(controllers(DemoController))]
pub struct DemoModule {}
