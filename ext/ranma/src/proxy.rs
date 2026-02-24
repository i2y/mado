use magnus::{method, prelude::*, Error, Ruby};
use tao::event_loop::EventLoopProxy;

#[magnus::wrap(class = "Ranma::EventLoopProxy", free_immediately, size)]
pub struct RbEventLoopProxy {
    inner: EventLoopProxy<()>,
}

impl RbEventLoopProxy {
    pub fn new(proxy: EventLoopProxy<()>) -> Self {
        Self { inner: proxy }
    }

    pub fn wake(&self) -> Result<(), Error> {
        self.inner.send_event(()).map_err(|_| {
            Error::new(
                unsafe { Ruby::get_unchecked() }.exception_runtime_error(),
                "Event loop no longer exists",
            )
        })
    }

    pub fn inspect(&self) -> String {
        "#<Ranma::EventLoopProxy>".to_string()
    }
}

pub fn define_proxy_class(ruby: &Ruby, module: &magnus::RModule) -> Result<(), Error> {
    let class = module.define_class("EventLoopProxy", ruby.class_object())?;
    class.define_method("wake", method!(RbEventLoopProxy::wake, 0))?;
    class.define_method("inspect", method!(RbEventLoopProxy::inspect, 0))?;
    class.define_method("to_s", method!(RbEventLoopProxy::inspect, 0))?;
    Ok(())
}
