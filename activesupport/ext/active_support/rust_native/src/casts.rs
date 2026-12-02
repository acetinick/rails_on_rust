use magnus::prelude::*;
use magnus::rb_sys::{AsRawId, AsRawValue, FromRawValue, protect};
use magnus::value::LazyId;
use magnus::{Error, RArray, Ruby, Value};
use rb_sys::{
    FIXNUM_P, RB_TYPE_P, VALUE, rb_ary_dup, rb_ary_entry, rb_ary_new_capa, rb_ary_push,
    rb_method_basic_definition_p,
    ruby_value_type::{RUBY_T_ARRAY, RUBY_T_BIGNUM},
};

static MAP: LazyId = LazyId::new("map");
static ALL: LazyId = LazyId::new("all?");
static GET: LazyId = LazyId::new("[]");
static SIZE: LazyId = LazyId::new("size");
static NEW: LazyId = LazyId::new("new");
static INITIALIZE: LazyId = LazyId::new("initialize");

pub(crate) fn cast_integer_rows(
    ruby: &Ruby,
    rows: Value,
    types: Value,
    scalar: bool,
) -> Result<Option<Value>, Error> {
    let array_class = ruby.class_array();
    let Some(rows) = RArray::from_value(rows) else {
        return Ok(None);
    };
    if rows.len() < 32 || rows.class().as_raw() != array_class.as_raw() {
        return Ok(None);
    }

    let width = if scalar {
        1
    } else {
        let Some(types) = RArray::from_value(types) else {
            return Ok(None);
        };
        if types.class().as_raw() != array_class.as_raw() {
            return Ok(None);
        }
        types.len()
    };

    let methods_match: Value = unsafe {
        Value::from_raw(protect(|| {
            let is_original = |class, method| {
                let method = LazyId::get_inner_with(method, ruby).as_raw();
                // The class and method ID are live in the current Ruby VM.
                rb_method_basic_definition_p(class, method) != 0
            };
            let class = array_class.as_raw();
            if is_original(class, &MAP)
                && is_original(class, &ALL)
                && (scalar
                    || (is_original(class, &GET)
                        && is_original(class, &SIZE)
                        && is_original(class, &INITIALIZE)
                        && is_original(array_class.class().as_raw(), &NEW)))
            {
                ruby.qtrue().as_raw()
            } else {
                ruby.qfalse().as_raw()
            }
        })?)
    };
    if !methods_match.to_bool() || !ruby.yield_values::<_, Value>(())?.to_bool() {
        return Ok(None);
    }

    // No Ruby code runs while inspecting these borrowed array buffers. Reject the
    // entire batch before allocating output if any element needs a Ruby cast.
    let compatible = unsafe {
        rows.as_slice().iter().all(|&row| {
            RArray::from_value(row).is_some_and(|row| {
                row.class().as_raw() == array_class.as_raw()
                    && if scalar {
                        row.as_slice().first().is_none_or(|&value| identity(value))
                    } else {
                        row.len() <= width && row.as_slice().iter().copied().all(identity)
                    }
            })
        })
    };
    if !compatible {
        return Ok(None);
    }

    // The VM owns the source and destination arrays and catches exceptions from
    // allocation through protect. No borrowed buffers survive an allocation.
    let output = protect(|| unsafe {
        let casts = rb_ary_new_capa(rows.len() as _);
        for offset in 0..rows.len() {
            let row = rb_ary_entry(rows.as_raw(), offset as _);
            // An allocation can run a VM hook that replaces a row.
            if !RB_TYPE_P(row, RUBY_T_ARRAY) {
                return ruby.qnil().as_raw();
            }
            let value = if scalar {
                rb_ary_entry(row, 0)
            } else {
                rb_ary_dup(row)
            };
            rb_ary_push(casts, value);
        }
        casts
    })?;
    let output = unsafe { Value::from_raw(output) };
    Ok((!output.is_nil()).then_some(output))
}

fn identity(value: Value) -> bool {
    let raw: VALUE = value.as_raw();
    // value is a live Ruby value, and checking the type does not allocate.
    value.is_nil() || FIXNUM_P(raw) || unsafe { RB_TYPE_P(raw, RUBY_T_BIGNUM) }
}
