use magnus::{function, prelude::*, Error, Ruby, Symbol};

fn sym(ruby: &Ruby, name: &str) -> Symbol {
    ruby.sym_new(name).into()
}

fn ranma_theme_detect() -> Symbol {
    let ruby = unsafe { Ruby::get_unchecked() };
    match dark_light::detect() {
        Ok(dark_light::Mode::Dark) => sym(&ruby, "dark"),
        Ok(dark_light::Mode::Light) => sym(&ruby, "light"),
        _ => sym(&ruby, "unspecified"),
    }
}

pub fn define_theme_class(ruby: &Ruby, module: &magnus::RModule) -> Result<(), Error> {
    let theme_class = module.define_class("Theme", ruby.class_object())?;
    theme_class.define_singleton_method("detect", function!(ranma_theme_detect, 0))?;
    Ok(())
}
