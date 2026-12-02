use magnus::encoding::EncodingCapable;
use magnus::prelude::*;
use magnus::rb_sys::{AsRawId, AsRawValue, FromRawValue, protect};
use magnus::value::LazyId;
use magnus::{Error, RString, Ruby, Value};
use rb_sys::{rb_enc_get, rb_enc_str_new, rb_method_basic_definition_p};

static GSUB: LazyId = LazyId::new("gsub");
static GSUB_BANG: LazyId = LazyId::new("gsub!");
static TR_BANG: LazyId = LazyId::new("tr!");
static DOWNCASE_BANG: LazyId = LazyId::new("downcase!");

pub(crate) fn underscore_ascii(ruby: &Ruby, word: Value) -> Result<Option<Value>, Error> {
    let Some(word) = RString::from_value(word) else {
        return Ok(None);
    };
    let string_class = ruby.class_string().as_raw();
    if word.class().as_raw() != string_class {
        return Ok(None);
    }
    let encoding = word.enc_get();
    if encoding != ruby.utf8_encindex()
        && encoding != ruby.usascii_encindex()
        && encoding != ruby.ascii8bit_encindex()
    {
        return Ok(None);
    }

    let original_methods = protect(|| {
        let unchanged = [&GSUB, &GSUB_BANG, &TR_BANG, &DOWNCASE_BANG]
            .iter()
            .all(|id| {
                let method = LazyId::get_inner_with(id, ruby).as_raw();
                // string_class and method belong to the current Ruby VM.
                unsafe { rb_method_basic_definition_p(string_class, method) != 0 }
            });
        if unchanged {
            ruby.qtrue().as_raw()
        } else {
            ruby.qfalse().as_raw()
        }
    })?;
    if original_methods == ruby.qfalse().as_raw() {
        return Ok(None);
    }

    // The borrow ends before any Ruby call that could mutate or move the string.
    let output = {
        let bytes = unsafe { word.as_slice() };
        if !bytes.is_ascii() {
            return Ok(None);
        }
        underscore(bytes)
    };
    let result = protect(|| unsafe {
        rb_enc_str_new(
            output.as_ptr().cast(),
            output.len() as _,
            rb_enc_get(word.as_raw()),
        )
    })?;
    Ok(Some(unsafe { Value::from_raw(result) }))
}

fn underscore(bytes: &[u8]) -> Vec<u8> {
    let mut output = Vec::with_capacity(bytes.len());
    let mut offset = 0;
    let mut previous: u8 = 0;

    while let Some(&byte) = bytes.get(offset) {
        let next = bytes.get(offset + 1).copied();
        if byte == b':' && next == Some(b':') {
            output.push(b'/');
            offset += 2;
            previous = b'/';
            continue;
        }

        // These are the two lookarounds in ActiveSupport::Inflector.underscore.
        if byte.is_ascii_uppercase()
            && (previous.is_ascii_lowercase()
                || previous.is_ascii_digit()
                || (previous.is_ascii_uppercase()
                    && next.is_some_and(|byte| byte.is_ascii_lowercase())))
        {
            output.push(b'_');
        }
        output.push(if byte == b'-' {
            b'_'
        } else {
            byte.to_ascii_lowercase()
        });
        previous = byte;
        offset += 1;
    }
    output
}
