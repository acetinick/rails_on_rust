use std::ffi::c_int;
use std::ptr;

use magnus::prelude::*;
use magnus::rb_sys::{AsRawId, AsRawValue, FromRawValue, protect};
use magnus::value::LazyId;
use magnus::{Error, RArray, RHash, Ruby, Value};
use rb_sys::{
    FIX2LONG, FIXNUM_P, VALUE, rb_ary_entry, rb_ary_new_capa, rb_ary_push, rb_block_call,
    rb_funcallv_public, rb_method_basic_definition_p,
};

static MAP: LazyId = LazyId::new("map");
static GET: LazyId = LazyId::new("[]");
static TRANSFORM_VALUES: LazyId = LazyId::new("transform_values");

pub(crate) fn hash_rows(ruby: &Ruby, rows: Value) -> Result<Option<Value>, Error> {
    let Some(rows) = RArray::from_value(rows) else {
        return Ok(None);
    };
    let array_class = ruby.class_array().as_raw();
    if rows.len() < 16 || rows.class().as_raw() != array_class {
        return Ok(None);
    }

    let columns: Value = ruby.yield_values(())?;
    let Some(columns) = RHash::from_value(columns) else {
        return Ok(None);
    };
    let get = LazyId::get_inner_with(&GET, ruby).as_raw();
    let map = LazyId::get_inner_with(&MAP, ruby).as_raw();
    let transform = LazyId::get_inner_with(&TRANSFORM_VALUES, ruby).as_raw();
    let result = protect(|| unsafe {
        // Only bypass dispatch for the original CRuby methods and plain arrays.
        if rb_method_basic_definition_p(array_class, map) == 0
            || rb_method_basic_definition_p(array_class, get) == 0
            || rb_method_basic_definition_p(columns.class().as_raw(), transform) == 0
            || (0..rows.len()).any(|offset| !plain_array_at(rows, offset, array_class))
        {
            return ruby.qnil().as_raw();
        }

        // The VM owns every object. Hash#transform_values preserves key identity,
        // insertion order, and duplicate-column handling from column_indexes.
        let hashes = rb_ary_new_capa(rows.len() as _);
        let mut offset = 0;
        while offset < rows.len() {
            let row = rb_ary_entry(rows.as_raw(), offset as _);
            let callback = if Value::from_raw(row).class().as_raw() == array_class {
                array_value
            } else {
                custom_value
            };
            let hash = rb_block_call(
                columns.as_raw(),
                transform,
                0,
                ptr::null(),
                Some(callback),
                row,
            );
            rb_ary_push(hashes, hash);
            offset += 1;
        }
        hashes
    })?;

    // The protected call returned either a Ruby array or the nil sentinel.
    let result = unsafe { Value::from_raw(result) };
    Ok((!result.is_nil()).then_some(result))
}

unsafe fn plain_array_at(rows: RArray, offset: usize, array_class: VALUE) -> bool {
    // rows is a validated Ruby array, so rb_ary_entry returns a Ruby value.
    unsafe { Value::from_raw(rb_ary_entry(rows.as_raw(), offset as _)) }
        .class()
        .as_raw()
        == array_class
}

unsafe extern "C" fn array_value(
    index: VALUE,
    row: VALUE,
    argc: c_int,
    argv: *const VALUE,
    block: VALUE,
) -> VALUE {
    if FIXNUM_P(index) {
        // The caller checked the row's class and the original Array#[] method.
        unsafe { rb_ary_entry(row, FIX2LONG(index)) }
    } else {
        unsafe { custom_value(index, row, argc, argv, block) }
    }
}

unsafe extern "C" fn custom_value(
    index: VALUE,
    row: VALUE,
    _: c_int,
    _: *const VALUE,
    _: VALUE,
) -> VALUE {
    // Preserve dispatch for a nonstandard index or a row replaced by a VM hook.
    unsafe { rb_funcallv_public(row, rb_sys::rb_intern(c"[]".as_ptr()), 1, &index) }
}
