#[macro_export]
macro_rules! success {
    ($($args:tt)*) => {
        $crate::core::logger::__tracing::info!(log_kind = "SUCCESS", $($args)*)
    };
}

#[macro_export]
macro_rules! critical {
    ($($args:tt)*) => {
        $crate::core::logger::__tracing::error!(log_kind = "CRITICAL", $($args)*)
    };
}
