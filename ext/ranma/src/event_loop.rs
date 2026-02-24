use std::cell::RefCell;
use magnus::{function, method, prelude::*, block::Proc, Error, Ruby, RHash, RArray, Symbol, Value, TryConvert, IntoValue};
use tao::event_loop::{ControlFlow, EventLoop, EventLoopWindowTarget};
use tao::platform::run_return::EventLoopExtRunReturn;
use crate::events::convert_event;
use crate::window::{RbWindow, create_window_from_hash};
use crate::monitor::RbMonitorHandle;

#[magnus::wrap(class = "Ranma::EventLoopTarget", free_immediately, size)]
pub struct RbEventLoopTarget {
    ptr: RefCell<Option<*const EventLoopWindowTarget<()>>>,
}

unsafe impl Send for RbEventLoopTarget {}

impl RbEventLoopTarget {
    pub fn new(target: &EventLoopWindowTarget<()>) -> Self {
        Self {
            ptr: RefCell::new(Some(target as *const _)),
        }
    }

    pub fn invalidate(&self) {
        *self.ptr.borrow_mut() = None;
    }

    fn with_target<F, R>(&self, f: F) -> Result<R, Error>
    where
        F: FnOnce(&EventLoopWindowTarget<()>) -> R,
    {
        let borrow = self.ptr.borrow();
        match *borrow {
            Some(ptr) => Ok(f(unsafe { &*ptr })),
            None => Err(Error::new(
                unsafe { Ruby::get_unchecked() }.exception_runtime_error(),
                "EventLoopTarget is only valid inside the Ranma.run callback",
            )),
        }
    }

    pub fn create_window(&self, opts: Option<RHash>) -> Result<RbWindow, Error> {
        let ruby = unsafe { Ruby::get_unchecked() };
        let borrow = self.ptr.borrow();
        match *borrow {
            Some(ptr) => {
                let target = unsafe { &*ptr };
                create_window_from_hash(&ruby, target, opts)
            }
            None => Err(Error::new(
                ruby.exception_runtime_error(),
                "EventLoopTarget is only valid inside the Ranma.run callback",
            )),
        }
    }

    pub fn available_monitors(&self) -> Result<RArray, Error> {
        let ruby = unsafe { Ruby::get_unchecked() };
        self.with_target(|t| {
            let arr = ruby.ary_new();
            for m in t.available_monitors() {
                let _ = arr.push(RbMonitorHandle::new(m));
            }
            arr
        })
    }

    pub fn primary_monitor(&self) -> Result<Option<RbMonitorHandle>, Error> {
        self.with_target(|t| {
            t.primary_monitor().map(|m| RbMonitorHandle::new(m))
        })
    }
}

fn parse_control_flow(value: Value) -> ControlFlow {
    if value.is_nil() {
        return ControlFlow::Wait;
    }

    if let Ok(sym) = Symbol::try_convert(value) {
        let name: String = sym.funcall("to_s", ()).unwrap_or_default();
        return match name.as_str() {
            "wait" => ControlFlow::Wait,
            "poll" => ControlFlow::Poll,
            "exit" => ControlFlow::Exit,
            _ => ControlFlow::Wait,
        };
    }

    if let Ok(arr) = <(Symbol, i32)>::try_convert(value) {
        let name: String = arr.0.funcall("to_s", ()).unwrap_or_default();
        if name == "exit" {
            return ControlFlow::ExitWithCode(arr.1);
        }
    }

    ControlFlow::Wait
}

pub fn ranma_run(callback: Proc) -> Result<i32, Error> {
    let mut event_loop = EventLoop::new();

    let exit_code = event_loop.run_return(|event, target, control_flow| {
        let ruby = unsafe { Ruby::get_unchecked() };

        *control_flow = ControlFlow::Wait;

        let rb_event = match convert_event(&ruby, &event) {
            Some(e) => e,
            None => return,
        };

        let rb_target = RbEventLoopTarget::new(target);
        let rb_target_value = rb_target.into_value_with(&ruby);

        let result = callback.call::<_, Value>((rb_event, rb_target_value));

        // Invalidate the target so it can't be used outside the callback
        if let Ok(target_ref) = <&RbEventLoopTarget>::try_convert(rb_target_value) {
            target_ref.invalidate();
        }

        match result {
            Ok(val) => {
                *control_flow = parse_control_flow(val);
            }
            Err(e) => {
                eprintln!("Ranma: Error in event callback: {}", e);
                *control_flow = ControlFlow::ExitWithCode(1);
            }
        }
    });

    Ok(exit_code)
}

pub fn define_event_loop(ruby: &Ruby, module: &magnus::RModule) -> Result<(), Error> {
    module.define_module_function("run", function!(ranma_run, 1))?;

    let target_class = module.define_class("EventLoopTarget", ruby.class_object())?;
    target_class.define_method("create_window", method!(RbEventLoopTarget::create_window, 1))?;
    target_class.define_method("available_monitors", method!(RbEventLoopTarget::available_monitors, 0))?;
    target_class.define_method("primary_monitor", method!(RbEventLoopTarget::primary_monitor, 0))?;

    Ok(())
}
