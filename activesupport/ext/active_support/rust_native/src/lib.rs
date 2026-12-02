mod casts;
mod inflector;
mod result;

use magnus::prelude::*;
use magnus::{Error, RModule, Ruby, function};

#[magnus::init]
fn init(ruby: &Ruby) -> Result<(), Error> {
    let active_support: RModule = ruby.class_object().const_get("ActiveSupport")?;
    let native: RModule = active_support.const_get("RustNative")?;
    native.define_singleton_method("cast_integer_rows", function!(casts::cast_integer_rows, 3))?;
    native.define_singleton_method("hash_rows", function!(result::hash_rows, 1))?;
    native.define_singleton_method(
        "underscore_ascii",
        function!(inflector::underscore_ascii, 1),
    )?;
    Ok(())
}
