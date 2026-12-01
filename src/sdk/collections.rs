//! Bounded metadata-based managed List<T> access; no assumed native list layout.
use crate::il2cpp::{Il2CppApi, Object};
pub fn objects(api: &Il2CppApi, list: Object, limit: usize) -> Option<Vec<Object>> {
    let class = api.object_class(list)?;
    let count = api.method_with_signature(class, "get_Count", &[])?;
    let item = api.method_with_signature(class, "get_Item", &["System.Int32"])?;
    let count = unsafe { api.unbox::<i32>(api.invoke(count, list, &mut [])) }?;
    if count < 0 || count as usize > limit {
        return None;
    }
    let mut result = Vec::with_capacity(count as usize);
    for mut index in 0..count {
        let value = unsafe { api.invoke(item, list, &mut [(&mut index as *mut i32).cast()]) };
        if !value.is_null() {
            result.push(value);
        }
    }
    Some(result)
}
