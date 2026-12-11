//! JNI exports for `RustCore.kt`
//! (`io.github.jackwener.dsh.core.capability.RustCore`).
//!
//! Every entry point takes batch arrays so a whole screen read crosses
//! JNI once. All functions are total: on any conversion failure they
//! return a sentinel (`false` / `null` / empty array) and the Kotlin
//! side falls back to the original Kotlin implementation, so a broken
//! or missing native library can never change behavior.

use jni::objects::{JBooleanArray, JClass, JObject, JObjectArray, JString};
use jni::sys::{jboolean, jintArray, jstring, JNI_FALSE, JNI_TRUE};
use jni::JNIEnv;

use crate::{LimitNotice, OutwardAction, ScreenDiff};

fn opt_string(env: &mut JNIEnv, s: &JString) -> Option<String> {
    if s.is_null() {
        return None;
    }
    env.get_string(s).ok().map(|v| v.into())
}

fn string_array(env: &mut JNIEnv, arr: &JObjectArray) -> Option<Vec<String>> {
    if arr.is_null() {
        return None;
    }
    let len = env.get_array_length(arr).ok()?;
    let mut out = Vec::with_capacity(len as usize);
    for i in 0..len {
        let item = env.get_object_array_element(arr, i).ok()?;
        let s = JString::from(item);
        out.push(opt_string(env, &s)?);
    }
    Some(out)
}

fn opt_string_array(env: &mut JNIEnv, arr: &JObjectArray) -> Option<Vec<Option<String>>> {
    if arr.is_null() {
        return Some(Vec::new());
    }
    let len = env.get_array_length(arr).ok()?;
    let mut out = Vec::with_capacity(len as usize);
    for i in 0..len {
        let item = env.get_object_array_element(arr, i).ok()?;
        let s = JString::from(item);
        out.push(opt_string(env, &s));
    }
    Some(out)
}

fn bool_array(env: &mut JNIEnv, arr: &JBooleanArray) -> Option<Vec<bool>> {
    if arr.is_null() {
        return None;
    }
    let len = env.get_array_length(arr).ok()? as usize;
    let mut buf = vec![0 as jboolean; len];
    env.get_boolean_array_region(arr, 0, &mut buf).ok()?;
    Some(buf.iter().map(|&b| b != JNI_FALSE).collect())
}

/// `RustCore.nativeOutwardMatches(label: String?): Boolean`
#[no_mangle]
pub extern "system" fn Java_io_github_jackwener_dsh_core_capability_RustCore_nativeOutwardMatches(
    mut env: JNIEnv,
    _class: JClass,
    label: JString,
) -> jboolean {
    let label = opt_string(&mut env, &label);
    if OutwardAction::matches(label.as_deref()) {
        JNI_TRUE
    } else {
        JNI_FALSE
    }
}

/// `RustCore.nativeLimitNotice(beforeLabels, afterLabels, afterEditable, afterSystem): String?`
///
/// `beforeLabels` may be null (no previous frame). Returns null when no
/// notice matched — and also on conversion failure; the Kotlin side
/// distinguishes the two by only trusting a non-null result or by
/// re-running the Kotlin implementation when this returns null after a
/// failure flag. To keep that unambiguous the Kotlin wrapper treats a
/// null return as "ask Kotlin", which is behavior-identical either way.
#[no_mangle]
pub extern "system" fn Java_io_github_jackwener_dsh_core_capability_RustCore_nativeLimitNotice(
    mut env: JNIEnv,
    _class: JClass,
    before_labels: JObjectArray,
    after_labels: JObjectArray,
    after_editable: JBooleanArray,
    after_system: JBooleanArray,
) -> jstring {
    let result = (|| {
        let before = opt_string_array(&mut env, &before_labels)?;
        let after = opt_string_array(&mut env, &after_labels)?;
        let editable = bool_array(&mut env, &after_editable)?;
        let system = bool_array(&mut env, &after_system)?;
        if editable.len() != after.len() || system.len() != after.len() {
            return None;
        }
        LimitNotice::find_labels(&before, &after, &editable, &system)
    })();
    match result {
        Some(text) => env
            .new_string(text)
            .map(|s| s.into_raw())
            .unwrap_or(std::ptr::null_mut()),
        None => std::ptr::null_mut(),
    }
}

/// `RustCore.nativeScreenDiff(...): IntArray`
///
/// Parallel arrays per frame: ids, contents, system flags, plus package
/// names. Returns `[pageChanged, addedCount, added…, removedCount,
/// removed…, changedCount, changed…]`, or an empty array on failure
/// (Kotlin then falls back).
#[no_mangle]
pub extern "system" fn Java_io_github_jackwener_dsh_core_capability_RustCore_nativeScreenDiff(
    mut env: JNIEnv,
    _class: JClass,
    old_package: JString,
    old_ids: JObjectArray,
    old_contents: JObjectArray,
    old_system: JBooleanArray,
    new_package: JString,
    new_ids: JObjectArray,
    new_contents: JObjectArray,
    new_system: JBooleanArray,
) -> jintArray {
    let encoded = (|| -> Option<Vec<i32>> {
        let old_pkg = opt_string(&mut env, &old_package);
        let new_pkg = opt_string(&mut env, &new_package);
        let old_ids = string_array(&mut env, &old_ids)?;
        let old_contents = string_array(&mut env, &old_contents)?;
        let old_system = bool_array(&mut env, &old_system)?;
        let new_ids = string_array(&mut env, &new_ids)?;
        let new_contents = string_array(&mut env, &new_contents)?;
        let new_system = bool_array(&mut env, &new_system)?;
        if old_ids.len() != old_contents.len()
            || old_ids.len() != old_system.len()
            || new_ids.len() != new_contents.len()
            || new_ids.len() != new_system.len()
        {
            return None;
        }
        let diff = ScreenDiff::of_parts(
            old_pkg.as_deref(),
            &old_ids,
            &old_contents,
            &old_system,
            new_pkg.as_deref(),
            &new_ids,
            &new_contents,
            &new_system,
        );
        let mut out =
            Vec::with_capacity(4 + diff.added.len() + diff.removed.len() + diff.changed.len());
        out.push(i32::from(diff.page_changed));
        for part in [&diff.added, &diff.removed, &diff.changed] {
            out.push(part.len() as i32);
            out.extend(part.iter().map(|&i| i as i32));
        }
        Some(out)
    })();
    let values = encoded.unwrap_or_default();
    match env.new_int_array(values.len() as i32) {
        Ok(arr) => {
            if env.set_int_array_region(&arr, 0, &values).is_err() {
                return JObject::null().into_raw() as jintArray;
            }
            arr.into_raw()
        }
        Err(_) => JObject::null().into_raw() as jintArray,
    }
}
