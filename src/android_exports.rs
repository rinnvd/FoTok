use std::ffi::{CString, c_char, c_int, c_void};
use std::path::Path;
use std::ptr;

use crate::{palette_styles, profile::RegionProfile};
use jni::JNIEnv;
use jni::objects::{JByteArray, JClass, JIntArray, JString};
use jni::sys::{JNI_FALSE, JNI_TRUE, jboolean, jbyteArray, jint, jintArray, jstring};

fn c_string_or_null(value: &str) -> *mut c_char {
    match CString::new(value) {
        Ok(value) => value.into_raw(),
        Err(_) => ptr::null_mut(),
    }
}

fn static_profile() -> RegionProfile {
    RegionProfile::ua()
}

unsafe extern "C" {
    fn __android_log_print(prio: c_int, tag: *const c_char, fmt: *const c_char, ...) -> c_int;
}

fn android_log(message: &str) {
    let Ok(tag) = CString::new("FOTOK") else {
        return;
    };
    let Ok(fmt) = CString::new("%s") else {
        return;
    };
    let Ok(message) = CString::new(message) else {
        return;
    };

    unsafe {
        let _ = __android_log_print(4, tag.as_ptr(), fmt.as_ptr(), message.as_ptr());
    }
}

#[unsafe(no_mangle)]
pub extern "system" fn JNI_OnLoad(_vm: *mut c_void, _reserved: *mut c_void) -> i32 {
    android_log("FOTOK loaded");
    // Serializing and logging the whole profile on every process start is only
    // useful while debugging; release builds skip the allocation and logcat I/O.
    #[cfg(debug_assertions)]
    match serde_json::to_string(&static_profile()) {
        Ok(json) => android_log(&format!("FOTOK profile JSON: {json}")),
        Err(err) => android_log(&format!("FOTOK profile JSON error: {err}")),
    }

    0x0001_0006
}

#[unsafe(no_mangle)]
pub extern "C" fn fotok_profile_json() -> *mut c_char {
    let profile = static_profile();
    match serde_json::to_string(&profile) {
        Ok(json) => c_string_or_null(&json),
        Err(_) => ptr::null_mut(),
    }
}

#[unsafe(no_mangle)]
/// Releases a string returned by a FoTok C API function.
///
/// # Safety
///
/// `value` must be null or a pointer returned by this library through
/// `CString::into_raw`. It must not have been released previously.
pub unsafe extern "C" fn fotok_free_string(value: *mut c_char) {
    if value.is_null() {
        return;
    }

    unsafe {
        let _ = CString::from_raw(value);
    }
}

#[unsafe(no_mangle)]
/// Returns the configured region-profile value for a C string key.
///
/// # Safety
///
/// `key` must be null or point to a valid, NUL-terminated byte sequence for
/// the duration of this call.
pub unsafe extern "C" fn fotok_value(key: *const c_char) -> *mut c_char {
    if key.is_null() {
        return ptr::null_mut();
    }

    let key = unsafe { std::ffi::CStr::from_ptr(key) };
    let Ok(key) = key.to_str() else {
        return ptr::null_mut();
    };

    let profile = static_profile();
    match profile.value_for_key(key) {
        Some(value) => c_string_or_null(value),
        None => ptr::null_mut(),
    }
}

// JNI wrappers for an owned Android app with:
// package dev.fotok.bridge;
// class FoTokNative { native String profileJson(); native String value(String key); }
#[unsafe(no_mangle)]
pub extern "system" fn Java_dev_fotok_bridge_FoTokNative_profileJson(
    mut env: JNIEnv,
    _class: JClass,
) -> jstring {
    let json = serde_json::to_string(&static_profile()).unwrap_or_default();
    jni_new_string(&mut env, &json)
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_dev_fotok_bridge_FoTokNative_value(
    mut env: JNIEnv,
    _class: JClass,
    key: JString,
) -> jstring {
    let Ok(key) = env.get_string(&key) else {
        return ptr::null_mut();
    };
    let key = key.to_string_lossy();
    let profile = static_profile();
    let Some(value) = profile.value_for_key(&key) else {
        return ptr::null_mut();
    };

    jni_new_string(&mut env, value)
}

fn jni_new_string(env: &mut JNIEnv, value: &str) -> jstring {
    match env.new_string(value) {
        Ok(value) => value.into_raw(),
        Err(_) => ptr::null_mut(),
    }
}

fn jstring_option(env: &mut JNIEnv, value: &JString) -> Option<String> {
    if value.is_null() {
        return None;
    }
    env.get_string(value)
        .ok()
        .map(|value| value.to_string_lossy().into_owned())
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_dev_fotok_bridge_FoTokNoticeRules_category(
    mut env: JNIEnv,
    _class: JClass,
    tag: JString,
) -> jint {
    let Some(tag) = jstring_option(&mut env, &tag) else {
        return 0;
    };
    crate::bridge::notice_rules::category(Some(&tag))
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_dev_fotok_bridge_FoTokNoticeRules_hidePushWithMask(
    mut env: JNIEnv,
    _class: JClass,
    mask: jint,
    subtype: JString,
    item: JString,
    channel: JString,
) -> jboolean {
    let subtype = jstring_option(&mut env, &subtype);
    let item = jstring_option(&mut env, &item);
    let channel = jstring_option(&mut env, &channel);
    let hide = crate::bridge::notice_rules::hide_push_with_mask(
        mask,
        subtype.as_deref(),
        item.as_deref(),
        channel.as_deref(),
    );
    if hide { JNI_TRUE } else { JNI_FALSE }
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_dev_fotok_bridge_FoTokShareLinks_directNative(
    mut env: JNIEnv,
    _class: JClass,
    url: JString,
    model_path: JString,
) -> jstring {
    let url = jstring_option(&mut env, &url);
    let model_path = jstring_option(&mut env, &model_path);
    let Some(link) = crate::bridge::share_links::direct(url.as_deref(), model_path.as_deref())
    else {
        return ptr::null_mut();
    };
    jni_new_string(&mut env, &link)
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_dev_fotok_bridge_FoTokGifEncoder_encodeFrame(
    env: JNIEnv,
    _class: JClass,
    pixels: JIntArray,
    width: jint,
    height: jint,
    duration_ms: jint,
) -> jbyteArray {
    if pixels.is_null() || width <= 0 || height <= 0 {
        return ptr::null_mut();
    }
    let (Ok(width), Ok(height)) = (usize::try_from(width), usize::try_from(height)) else {
        return ptr::null_mut();
    };
    let Some(expected) = width.checked_mul(height) else {
        return ptr::null_mut();
    };
    let Ok(length) = env.get_array_length(&pixels) else {
        return ptr::null_mut();
    };
    if usize::try_from(length).ok() != Some(expected) {
        return ptr::null_mut();
    }
    let mut data = vec![0_i32; expected];
    if env.get_int_array_region(&pixels, 0, &mut data).is_err() {
        return ptr::null_mut();
    }
    let Some(output) = crate::bridge::gif::encode_frame(&data, width, height, duration_ms) else {
        return ptr::null_mut();
    };
    match env.byte_array_from_slice(&output) {
        Ok(output) => output.into_raw(),
        Err(_) => ptr::null_mut(),
    }
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_dev_fotok_bridge_FoTokPaletteTable_specialize(
    mut env: JNIEnv,
    _class: JClass,
    table: JByteArray,
    colors: JIntArray,
) -> jbyteArray {
    if table.is_null() || colors.is_null() {
        return ptr::null_mut();
    }
    let Ok(input) = env.convert_byte_array(&table) else {
        return ptr::null_mut();
    };
    let Ok(length) = env.get_array_length(&colors) else {
        return ptr::null_mut();
    };
    if length != 65 {
        let _ = env.throw_new(
            "java/lang/IllegalArgumentException",
            "Expected 65 Material You colors",
        );
        return ptr::null_mut();
    }
    let mut palette = [0_i32; 65];
    if env.get_int_array_region(&colors, 0, &mut palette).is_err() {
        return ptr::null_mut();
    }
    match crate::bridge::palette_table::specialize(&input, &palette) {
        Ok(output) => match env.byte_array_from_slice(&output) {
            Ok(output) => output.into_raw(),
            Err(_) => ptr::null_mut(),
        },
        Err(_) => {
            let _ = env.throw_new(
                "java/io/IOException",
                "Malformed FoTok wallpaper resource table",
            );
            ptr::null_mut()
        }
    }
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_dev_fotok_bridge_FoTokOtaClient_applyPatch(
    mut env: JNIEnv,
    _class: JClass,
    base: JString,
    patch: JString,
    output: JString,
) -> jni::sys::jboolean {
    let paths = [base, patch, output].map(|value| env.get_string(&value).ok().map(String::from));
    let [Some(base), Some(patch), Some(output)] = paths else {
        return jni::sys::JNI_FALSE;
    };
    match crate::ota_patch::apply(Path::new(&base), Path::new(&patch), Path::new(&output)) {
        Ok(()) => jni::sys::JNI_TRUE,
        Err(_) => jni::sys::JNI_FALSE,
    }
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_dev_fotok_bridge_FoTokPaletteStyles_nativeColors(
    mut env: JNIEnv,
    _class: JClass,
    seed: jint,
    style: JString,
) -> jintArray {
    let Ok(style) = env.get_string(&style) else {
        return ptr::null_mut();
    };
    let Some(colors) = palette_styles::colors(seed as u32, &style.to_string_lossy()) else {
        return ptr::null_mut();
    };
    let Ok(array) = env.new_int_array(colors.len() as jint) else {
        return ptr::null_mut();
    };
    if env.set_int_array_region(&array, 0, &colors).is_err() {
        return ptr::null_mut();
    }
    array.into_raw()
}
