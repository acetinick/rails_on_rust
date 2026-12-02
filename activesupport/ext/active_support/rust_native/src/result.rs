use std::ffi::c_int;
use std::ptr;

use magnus::prelude::*;
use magnus::r_hash::ForEach;
use magnus::rb_sys::{AsRawId, AsRawValue, FromRawValue, protect};
use magnus::value::LazyId;
use magnus::{Error, RArray, RHash, RString, Ruby, Value};
use rb_sys::{
    FIX2LONG, FIXNUM_P, VALUE, rb_ary_entry, rb_ary_new_capa, rb_ary_push, rb_block_call,
    rb_funcallv_public, rb_hash_bulk_insert, rb_hash_new, rb_method_basic_definition_p,
};

static MAP: LazyId = LazyId::new("map");
static GET: LazyId = LazyId::new("[]");
static TRANSFORM_VALUES: LazyId = LazyId::new("transform_values");
static COMPARE_BY_IDENTITY: LazyId = LazyId::new("compare_by_identity?");
static HASH: LazyId = LazyId::new("hash");
static EQL: LazyId = LazyId::new("eql?");
const MAX_BULK_COLUMNS: usize = 8;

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
    let standard = protect(|| unsafe {
        // Only bypass dispatch for the original CRuby methods and plain arrays.
        if rb_method_basic_definition_p(array_class, map) == 0
            || rb_method_basic_definition_p(array_class, get) == 0
            || rb_method_basic_definition_p(columns.class().as_raw(), transform) == 0
            || (0..rows.len()).any(|offset| !plain_array_at(rows, offset, array_class))
        {
            ruby.qfalse().as_raw()
        } else {
            ruby.qtrue().as_raw()
        }
    })?;
    if standard == ruby.qfalse().as_raw() {
        return Ok(None);
    }
    if let Some(result) = bulk_hash_rows(ruby, rows, columns, array_class)? {
        return Ok(Some(result));
    }

    let result = protect(|| unsafe {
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

fn bulk_hash_rows(
    ruby: &Ruby,
    rows: RArray,
    columns: RHash,
    array_class: VALUE,
) -> Result<Option<Value>, Error> {
    let width = columns.len();
    if rows.len() < 32 || width == 0 || width > MAX_BULK_COLUMNS {
        return Ok(None);
    }

    let string_class = ruby.class_string().as_raw();
    let identity = LazyId::get_inner_with(&COMPARE_BY_IDENTITY, ruby).as_raw();
    let hash = LazyId::get_inner_with(&HASH, ruby).as_raw();
    let eql = LazyId::get_inner_with(&EQL, ruby).as_raw();
    let ordinary_hash = protect(|| unsafe {
        if rb_method_basic_definition_p(columns.class().as_raw(), identity) == 0
            || rb_method_basic_definition_p(string_class, hash) == 0
            || rb_method_basic_definition_p(string_class, eql) == 0
        {
            ruby.qtrue().as_raw()
        } else {
            rb_funcallv_public(columns.as_raw(), identity, 0, ptr::null())
        }
    })?;
    if ordinary_hash != ruby.qfalse().as_raw() {
        return Ok(None);
    }

    let keys = ruby.ary_new_capa(width);
    let mut indexes = [0; MAX_BULK_COLUMNS];
    columns.foreach(|key: Value, index: Value| {
        if keys.len() == width
            || !RString::from_value(key)
                .is_some_and(|key| key.class().as_raw() == string_class && key.is_frozen())
            || !FIXNUM_P(index.as_raw())
        {
            return Ok(ForEach::Stop);
        }
        // The column index is a CRuby immediate integer.
        indexes[keys.len()] = unsafe { FIX2LONG(index.as_raw()) };
        keys.push(key)?;
        Ok(ForEach::Continue)
    })?;
    if keys.len() != width {
        return Ok(None);
    }

    let result = protect(|| unsafe {
        let output = rb_ary_new_capa(rows.len() as _);
        // CRuby's conservative stack scanner can see these Ruby values while
        // rb_hash_bulk_insert runs. The source containers also keep them live.
        let mut pairs = [ruby.qnil().as_raw(); 2 * MAX_BULK_COLUMNS];
        for offset in 0..rows.len() {
            let hash = rb_hash_new();
            let row = rb_ary_entry(rows.as_raw(), offset as _);
            if Value::from_raw(row).class().as_raw() != array_class {
                return ruby.qnil().as_raw();
            }
            for (column, index) in indexes[..width].iter().enumerate() {
                pairs[column * 2] = rb_ary_entry(keys.as_raw(), column as _);
                pairs[column * 2 + 1] = rb_ary_entry(row, *index);
            }
            rb_hash_bulk_insert((width * 2) as _, pairs.as_ptr(), hash);
            rb_ary_push(output, hash);
        }
        output
    })?;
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
