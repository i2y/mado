use magnus::{function, method, prelude::*, Error, Ruby};

#[magnus::wrap(class = "Ranma::PhysicalSize", free_immediately, size)]
#[derive(Clone, Copy, Debug)]
pub struct RbPhysicalSize {
    pub width: u32,
    pub height: u32,
}

impl RbPhysicalSize {
    pub fn new(width: u32, height: u32) -> Self {
        Self { width, height }
    }

    pub fn width(&self) -> u32 {
        self.width
    }

    pub fn height(&self) -> u32 {
        self.height
    }

    pub fn to_a(&self) -> (u32, u32) {
        (self.width, self.height)
    }

    pub fn inspect(&self) -> String {
        format!("#<Ranma::PhysicalSize {}x{}>", self.width, self.height)
    }

    pub fn to_s(&self) -> String {
        format!("{}x{}", self.width, self.height)
    }
}

impl From<tao::dpi::PhysicalSize<u32>> for RbPhysicalSize {
    fn from(size: tao::dpi::PhysicalSize<u32>) -> Self {
        Self {
            width: size.width,
            height: size.height,
        }
    }
}

impl From<RbPhysicalSize> for tao::dpi::PhysicalSize<u32> {
    fn from(size: RbPhysicalSize) -> Self {
        tao::dpi::PhysicalSize::new(size.width, size.height)
    }
}

#[magnus::wrap(class = "Ranma::LogicalSize", free_immediately, size)]
#[derive(Clone, Copy, Debug)]
pub struct RbLogicalSize {
    pub width: f64,
    pub height: f64,
}

impl RbLogicalSize {
    pub fn new(width: f64, height: f64) -> Self {
        Self { width, height }
    }

    pub fn width(&self) -> f64 {
        self.width
    }

    pub fn height(&self) -> f64 {
        self.height
    }

    pub fn to_a(&self) -> (f64, f64) {
        (self.width, self.height)
    }

    pub fn inspect(&self) -> String {
        format!("#<Ranma::LogicalSize {}x{}>", self.width, self.height)
    }

    pub fn to_s(&self) -> String {
        format!("{}x{}", self.width, self.height)
    }
}

impl From<tao::dpi::LogicalSize<f64>> for RbLogicalSize {
    fn from(size: tao::dpi::LogicalSize<f64>) -> Self {
        Self {
            width: size.width,
            height: size.height,
        }
    }
}

impl From<RbLogicalSize> for tao::dpi::LogicalSize<f64> {
    fn from(size: RbLogicalSize) -> Self {
        tao::dpi::LogicalSize::new(size.width, size.height)
    }
}

#[magnus::wrap(class = "Ranma::PhysicalPosition", free_immediately, size)]
#[derive(Clone, Copy, Debug)]
pub struct RbPhysicalPosition {
    pub x: i32,
    pub y: i32,
}

impl RbPhysicalPosition {
    pub fn new(x: i32, y: i32) -> Self {
        Self { x, y }
    }

    pub fn x(&self) -> i32 {
        self.x
    }

    pub fn y(&self) -> i32 {
        self.y
    }

    pub fn to_a(&self) -> (i32, i32) {
        (self.x, self.y)
    }

    pub fn inspect(&self) -> String {
        format!("#<Ranma::PhysicalPosition ({}, {})>", self.x, self.y)
    }

    pub fn to_s(&self) -> String {
        format!("({}, {})", self.x, self.y)
    }
}

impl From<tao::dpi::PhysicalPosition<i32>> for RbPhysicalPosition {
    fn from(pos: tao::dpi::PhysicalPosition<i32>) -> Self {
        Self { x: pos.x, y: pos.y }
    }
}

impl From<RbPhysicalPosition> for tao::dpi::PhysicalPosition<i32> {
    fn from(pos: RbPhysicalPosition) -> Self {
        tao::dpi::PhysicalPosition::new(pos.x, pos.y)
    }
}

#[magnus::wrap(class = "Ranma::LogicalPosition", free_immediately, size)]
#[derive(Clone, Copy, Debug)]
pub struct RbLogicalPosition {
    pub x: f64,
    pub y: f64,
}

impl RbLogicalPosition {
    pub fn new(x: f64, y: f64) -> Self {
        Self { x, y }
    }

    pub fn x(&self) -> f64 {
        self.x
    }

    pub fn y(&self) -> f64 {
        self.y
    }

    pub fn to_a(&self) -> (f64, f64) {
        (self.x, self.y)
    }

    pub fn inspect(&self) -> String {
        format!("#<Ranma::LogicalPosition ({}, {})>", self.x, self.y)
    }

    pub fn to_s(&self) -> String {
        format!("({}, {})", self.x, self.y)
    }
}

impl From<tao::dpi::LogicalPosition<f64>> for RbLogicalPosition {
    fn from(pos: tao::dpi::LogicalPosition<f64>) -> Self {
        Self { x: pos.x, y: pos.y }
    }
}

impl From<RbLogicalPosition> for tao::dpi::LogicalPosition<f64> {
    fn from(pos: RbLogicalPosition) -> Self {
        tao::dpi::LogicalPosition::new(pos.x, pos.y)
    }
}

pub fn define_dpi_classes(ruby: &Ruby, module: &magnus::RModule) -> Result<(), Error> {
    // PhysicalSize
    let physical_size = module.define_class("PhysicalSize", ruby.class_object())?;
    physical_size.define_singleton_method("new", function!(RbPhysicalSize::new, 2))?;
    physical_size.define_method("width", method!(RbPhysicalSize::width, 0))?;
    physical_size.define_method("height", method!(RbPhysicalSize::height, 0))?;
    physical_size.define_method("to_a", method!(RbPhysicalSize::to_a, 0))?;
    physical_size.define_method("inspect", method!(RbPhysicalSize::inspect, 0))?;
    physical_size.define_method("to_s", method!(RbPhysicalSize::to_s, 0))?;

    // LogicalSize
    let logical_size = module.define_class("LogicalSize", ruby.class_object())?;
    logical_size.define_singleton_method("new", function!(RbLogicalSize::new, 2))?;
    logical_size.define_method("width", method!(RbLogicalSize::width, 0))?;
    logical_size.define_method("height", method!(RbLogicalSize::height, 0))?;
    logical_size.define_method("to_a", method!(RbLogicalSize::to_a, 0))?;
    logical_size.define_method("inspect", method!(RbLogicalSize::inspect, 0))?;
    logical_size.define_method("to_s", method!(RbLogicalSize::to_s, 0))?;

    // PhysicalPosition
    let physical_position = module.define_class("PhysicalPosition", ruby.class_object())?;
    physical_position.define_singleton_method("new", function!(RbPhysicalPosition::new, 2))?;
    physical_position.define_method("x", method!(RbPhysicalPosition::x, 0))?;
    physical_position.define_method("y", method!(RbPhysicalPosition::y, 0))?;
    physical_position.define_method("to_a", method!(RbPhysicalPosition::to_a, 0))?;
    physical_position.define_method("inspect", method!(RbPhysicalPosition::inspect, 0))?;
    physical_position.define_method("to_s", method!(RbPhysicalPosition::to_s, 0))?;

    // LogicalPosition
    let logical_position = module.define_class("LogicalPosition", ruby.class_object())?;
    logical_position.define_singleton_method("new", function!(RbLogicalPosition::new, 2))?;
    logical_position.define_method("x", method!(RbLogicalPosition::x, 0))?;
    logical_position.define_method("y", method!(RbLogicalPosition::y, 0))?;
    logical_position.define_method("to_a", method!(RbLogicalPosition::to_a, 0))?;
    logical_position.define_method("inspect", method!(RbLogicalPosition::inspect, 0))?;
    logical_position.define_method("to_s", method!(RbLogicalPosition::to_s, 0))?;

    Ok(())
}
