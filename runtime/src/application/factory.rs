use std::io;

use super::{Application, ApplicationBuilder, Container};
use crate::{Module, ModuleContext, core::logger::init_global};

pub struct ApplicationFactory;

impl ApplicationFactory {
    pub fn configure<M: Module>(module: M) -> ApplicationBuilder<M> {
        ApplicationBuilder::new(module)
    }

    pub fn create(module: impl Module) -> Application {
        let (container, router) = module.into_parts();
        Application::new(container, router)
    }

    pub async fn create_async(module: impl Module) -> Application {
        let (container, router) = module.into_parts();
        container.initialize_async().await;
        Application::new(container, router)
    }

    /// Create an application and await lifecycle tasks registered by its modules.
    pub async fn bootstrap(module: impl Module) -> io::Result<Application> {
        Self::try_create_async(module, |_| {}).await
    }

    /// Configure root providers, register modules and await their fallible startup tasks.
    pub async fn try_create_async(
        module: impl Module, configure: impl FnOnce(&Container),
    ) -> io::Result<Application> {
        init_global("logs").map_err(io::Error::other)?;
        let mut context = ModuleContext::new();
        configure(context.container());
        module.register(&mut context);
        context.container().initialize_async().await;
        if let Err(error) = context.start().await {
            for task in context.take_shutdown_tasks().into_iter().rev() {
                task().await;
            }
            return Err(error);
        }
        let shutdown_tasks = context.take_shutdown_tasks();
        let (container, router) = context.finish_parts();
        let mut application = Application::new(container, router);
        application.shutdown_tasks = shutdown_tasks;
        Ok(application)
    }
}
