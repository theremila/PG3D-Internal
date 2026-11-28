mod signatures;

use std::ffi::{CString, c_void};
use std::mem::transmute;
use std::ptr;

use crate::memory;

pub type Domain = *mut c_void;
pub type Assembly = *mut c_void;
pub type Image = *mut c_void;
pub type Class = *mut c_void;
pub type Field = *mut c_void;
pub type Method = *mut c_void;
pub type Object = *mut c_void;
pub type Il2CppType = *const c_void;
pub type GcHandle = usize;

type FnDomainGet = unsafe extern "C" fn() -> Domain;
type FnThreadAttach = unsafe extern "C" fn(Domain) -> *mut c_void;
type FnDomainGetAssemblies = unsafe extern "C" fn(Domain, *mut usize) -> *const Assembly;
type FnAssemblyGetImage = unsafe extern "C" fn(Assembly) -> Image;
type FnImageGetName = unsafe extern "C" fn(Image) -> *const i8;
type FnClassFromName = unsafe extern "C" fn(Image, *const i8, *const i8) -> Class;
type FnClassGetFieldFromName = unsafe extern "C" fn(Class, *const i8) -> Field;
type FnClassGetFields = unsafe extern "C" fn(Class, *mut *mut c_void) -> Field;
type FnFieldGetOffset = unsafe extern "C" fn(Field) -> usize;
type FnFieldGetType = unsafe extern "C" fn(Field) -> Il2CppType;
type FnTypeGetName = unsafe extern "C" fn(Il2CppType) -> *const i8;
type FnClassGetMethodFromName = unsafe extern "C" fn(Class, *const i8, i32) -> Method;
type FnRuntimeInvoke =
    unsafe extern "C" fn(Method, Object, *mut *mut c_void, *mut Object) -> Object;
type FnObjectUnbox = unsafe extern "C" fn(Object) -> *mut c_void;
type FnArrayLength = unsafe extern "C" fn(Object) -> u32;
type FnFieldStaticGetValue = unsafe extern "C" fn(Field, *mut Object);
type FnObjectNew = unsafe extern "C" fn(Class) -> Object;
type FnClassGetType = unsafe extern "C" fn(Class) -> Il2CppType;
type FnTypeGetObject = unsafe extern "C" fn(Il2CppType) -> Object;
type FnClassValueSize = unsafe extern "C" fn(Class, *mut u32) -> i32;
type FnFree = unsafe extern "C" fn(*mut c_void);

pub struct Il2CppApi {
    domain_get: FnDomainGet,
    thread_attach: FnThreadAttach,
    domain_get_assemblies: FnDomainGetAssemblies,
    assembly_get_image: FnAssemblyGetImage,
    image_get_name: FnImageGetName,
    class_from_name: FnClassFromName,
    class_get_field_from_name: FnClassGetFieldFromName,
    class_get_fields: FnClassGetFields,
    field_get_offset: FnFieldGetOffset,
    field_get_type: FnFieldGetType,
    type_get_name: FnTypeGetName,
    class_get_method_from_name: FnClassGetMethodFromName,
    runtime_invoke: FnRuntimeInvoke,
    object_unbox: FnObjectUnbox,
    array_length: FnArrayLength,
    gc_new: unsafe extern "C" fn(Object, bool) -> GcHandle,
    gc_target: unsafe extern "C" fn(GcHandle) -> Object,
    gc_free: unsafe extern "C" fn(GcHandle),
    field_static_get_value: Option<FnFieldStaticGetValue>,
    object_new: Option<FnObjectNew>,
    class_get_type: Option<FnClassGetType>,
    type_get_object: Option<FnTypeGetObject>,
    class_value_size: Option<FnClassValueSize>,
    free: Option<FnFree>,
}

impl Il2CppApi {
    pub fn load() -> Option<Self> {
        let module = memory::get_module_handle("GameAssembly.dll")?;

        macro_rules! sym {
            ($name:literal, $ty:ty) => {{
                let ptr = memory::get_proc_address(module, $name)?;
                unsafe { transmute::<*const c_void, $ty>(ptr) }
            }};
        }

        macro_rules! opt_sym {
            ($name:literal, $ty:ty) => {{
                memory::get_proc_address(module, $name)
                    .map(|ptr| unsafe { transmute::<*const c_void, $ty>(ptr) })
            }};
        }

        Some(Self {
            domain_get: sym!("il2cpp_domain_get", FnDomainGet),
            thread_attach: sym!("il2cpp_thread_attach", FnThreadAttach),
            domain_get_assemblies: sym!("il2cpp_domain_get_assemblies", FnDomainGetAssemblies),
            assembly_get_image: sym!("il2cpp_assembly_get_image", FnAssemblyGetImage),
            image_get_name: sym!("il2cpp_image_get_name", FnImageGetName),
            class_from_name: sym!("il2cpp_class_from_name", FnClassFromName),
            class_get_field_from_name: sym!(
                "il2cpp_class_get_field_from_name",
                FnClassGetFieldFromName
            ),
            class_get_fields: sym!("il2cpp_class_get_fields", FnClassGetFields),
            field_get_offset: sym!("il2cpp_field_get_offset", FnFieldGetOffset),
            field_get_type: sym!("il2cpp_field_get_type", FnFieldGetType),
            type_get_name: sym!("il2cpp_type_get_name", FnTypeGetName),
            class_get_method_from_name: sym!(
                "il2cpp_class_get_method_from_name",
                FnClassGetMethodFromName
            ),
            runtime_invoke: sym!("il2cpp_runtime_invoke", FnRuntimeInvoke),
            object_unbox: sym!("il2cpp_object_unbox", FnObjectUnbox),
            array_length: sym!("il2cpp_array_length", FnArrayLength),
            gc_new: sym!(
                "il2cpp_gchandle_new",
                unsafe extern "C" fn(Object, bool) -> GcHandle
            ),
            gc_target: sym!(
                "il2cpp_gchandle_get_target",
                unsafe extern "C" fn(GcHandle) -> Object
            ),
            gc_free: sym!("il2cpp_gchandle_free", unsafe extern "C" fn(GcHandle)),
            field_static_get_value: opt_sym!(
                "il2cpp_field_static_get_value",
                FnFieldStaticGetValue
            ),
            object_new: opt_sym!("il2cpp_object_new", FnObjectNew),
            class_get_type: opt_sym!("il2cpp_class_get_type", FnClassGetType),
            type_get_object: opt_sym!("il2cpp_type_get_object", FnTypeGetObject),
            class_value_size: opt_sym!("il2cpp_class_value_size", FnClassValueSize),
            free: opt_sym!("il2cpp_free", FnFree),
        })
    }

    pub fn field_from_name(&self, class: Class, name: &str) -> Option<Field> {
        let name = CString::new(name).ok()?;
        let field = unsafe { (self.class_get_field_from_name)(class, name.as_ptr()) };
        if field.is_null() { None } else { Some(field) }
    }

    /// Reads a cached static reference field without per-call symbol lookup or string allocation.
    pub fn static_field_object(&self, field: Field) -> Option<Object> {
        if field.is_null() {
            return None;
        }
        let read = self.field_static_get_value?;
        let mut object = ptr::null_mut();
        unsafe { read(field, &mut object) };
        if object.is_null() { None } else { Some(object) }
    }

    pub fn retain_object(&self, object: Object) -> Option<GcHandle> {
        if object.is_null() {
            return None;
        }
        let handle = unsafe { (self.gc_new)(object, false) };
        if handle == 0 { None } else { Some(handle) }
    }
    pub fn retained_object(&self, handle: GcHandle) -> Option<Object> {
        let object = unsafe { (self.gc_target)(handle) };
        if object.is_null() { None } else { Some(object) }
    }
    pub fn release_object(&self, handle: GcHandle) {
        unsafe { (self.gc_free)(handle) };
    }

    pub fn new_object(&self, class: Class) -> Option<Object> {
        let allocate = self.object_new?;
        let object = unsafe { allocate(class) };
        if object.is_null() { None } else { Some(object) }
    }

    /// Caller must supply arguments matching the managed method signature.
    pub unsafe fn invoke_checked(
        &self,
        method: Method,
        object: Object,
        args: &mut [*mut c_void],
    ) -> bool {
        let mut exception = ptr::null_mut();
        let params = if args.is_empty() {
            ptr::null_mut()
        } else {
            args.as_mut_ptr()
        };
        unsafe { (self.runtime_invoke)(method, object, params, &mut exception) };
        exception.is_null()
    }

    pub fn reflection_type(&self, class: Class) -> Option<Object> {
        let get_type = self.class_get_type?;
        let get_object = self.type_get_object?;
        let object = unsafe { get_object(get_type(class)) };
        if object.is_null() { None } else { Some(object) }
    }

    /// Value payload size from the current runtime, excluding the boxed-object header.
    pub fn value_size(&self, class: Class) -> Option<usize> {
        let get = self.class_value_size?;
        let mut alignment = 0_u32;
        let size = unsafe { get(class, &mut alignment) };
        (size > 0 && size <= 4096).then_some(size as usize)
    }

    pub fn array_len(&self, array: Object) -> usize {
        if array.is_null() {
            return 0;
        }
        unsafe { (self.array_length)(array) as usize }
    }

    /// # Safety
    /// Caller must ensure `array` is a valid IL2CPP reference array and `index < array_len(array)`.
    pub unsafe fn array_get_obj(&self, array: Object, index: usize) -> Object {
        let data_ptr = (array as usize + 0x20) as *const Object;
        unsafe { *data_ptr.add(index) }
    }

    pub fn domain_get(&self) -> Domain {
        unsafe { (self.domain_get)() }
    }

    pub fn thread_attach(&self, domain: Domain) {
        if !domain.is_null() {
            unsafe {
                (self.thread_attach)(domain);
            }
        }
    }

    pub fn find_image(&self, domain: Domain, target_name: &str) -> Option<Image> {
        if domain.is_null() {
            return None;
        }
        let mut count: usize = 0;
        let assemblies = unsafe { (self.domain_get_assemblies)(domain, &mut count) };
        if assemblies.is_null() || count == 0 {
            return None;
        }

        for i in 0..count {
            let asm = unsafe { *assemblies.add(i) };
            if asm.is_null() {
                continue;
            }
            let image = unsafe { (self.assembly_get_image)(asm) };
            if image.is_null() {
                continue;
            }
            let name_ptr = unsafe { (self.image_get_name)(image) };
            if let Some(name) = unsafe { memory::read_cstr(name_ptr) }
                && (name == target_name || name.strip_suffix(".dll") == Some(target_name))
            {
                return Some(image);
            }
        }
        None
    }

    pub fn class_from_name(&self, image: Image, namespace: &str, name: &str) -> Option<Class> {
        let c_ns = CString::new(namespace).ok()?;
        let c_name = CString::new(name).ok()?;
        let klass = unsafe { (self.class_from_name)(image, c_ns.as_ptr(), c_name.as_ptr()) };
        if klass.is_null() { None } else { Some(klass) }
    }

    pub fn field_offset(&self, klass: Class, name: &str) -> Option<usize> {
        let c_name = CString::new(name).ok()?;
        let field = unsafe { (self.class_get_field_from_name)(klass, c_name.as_ptr()) };
        if field.is_null() {
            return None;
        }
        Some(unsafe { (self.field_get_offset)(field) })
    }

    /// Finds the byte offset of the first field on `klass` whose IL2CPP type name matches `type_name`.
    /// Useful when field names are obfuscated but the field's type name is not.
    pub fn field_offset_by_type(&self, klass: Class, type_name: &str) -> Option<usize> {
        let mut iter: *mut c_void = ptr::null_mut();
        loop {
            let field = unsafe { (self.class_get_fields)(klass, &mut iter) };
            if field.is_null() {
                return None;
            }
            let ty = unsafe { (self.field_get_type)(field) };
            if ty.is_null() {
                continue;
            }
            let name_ptr = unsafe { (self.type_get_name)(ty) };
            let matched = if name_ptr.is_null() {
                false
            } else {
                let is_match = unsafe { memory::read_cstr(name_ptr) }.is_some_and(|name| {
                    name == type_name
                        || name
                            .strip_suffix(type_name)
                            .is_some_and(|prefix| prefix.ends_with('.'))
                });
                if let Some(free) = self.free {
                    unsafe { free(name_ptr.cast_mut().cast()) };
                }
                is_match
            };
            if matched {
                return Some(unsafe { (self.field_get_offset)(field) });
            }
        }
    }

    pub fn method_from_name(&self, klass: Class, name: &str, args_count: i32) -> Option<Method> {
        let c_name = CString::new(name).ok()?;
        let method =
            unsafe { (self.class_get_method_from_name)(klass, c_name.as_ptr(), args_count) };
        if method.is_null() { None } else { Some(method) }
    }

    /// Reads `MethodInfo::methodPointer` (offset 0x0 in IL2CPP).
    pub fn method_pointer(&self, method: Method) -> Option<*mut c_void> {
        if method.is_null() {
            return None;
        }
        let ptr = unsafe { *(method as *const *mut c_void) };
        if ptr.is_null() { None } else { Some(ptr) }
    }

    /// # Safety
    /// Caller must ensure `method`, `obj`, and `args` match the IL2CPP method signature.
    pub unsafe fn invoke(&self, method: Method, obj: Object, args: &mut [*mut c_void]) -> Object {
        unsafe { self.try_invoke(method, obj, args) }.unwrap_or(ptr::null_mut())
    }

    /// Unlike invoke, preserves the distinction between a successful null result
    /// and a managed exception, needed for optional component queries.
    /// # Safety
    /// Caller must ensure the object and arguments match the managed signature.
    pub unsafe fn try_invoke(
        &self,
        method: Method,
        obj: Object,
        args: &mut [*mut c_void],
    ) -> Option<Object> {
        let mut exc: Object = ptr::null_mut();
        let params = if args.is_empty() {
            ptr::null_mut()
        } else {
            args.as_mut_ptr()
        };
        let res = unsafe { (self.runtime_invoke)(method, obj, params, &mut exc) };
        if !exc.is_null() {
            return None;
        }
        Some(res)
    }

    /// # Safety
    /// Caller must ensure `obj` is a boxed value of type `T`.
    pub unsafe fn unbox<T: Copy>(&self, obj: Object) -> Option<T> {
        if obj.is_null() {
            return None;
        }
        let ptr = unsafe { (self.object_unbox)(obj) };
        if ptr.is_null() {
            return None;
        }
        Some(unsafe { *(ptr as *const T) })
    }

    /// Reads an `Il2CppString` (`System.String`) into a Rust `String`.
    /// Layout on x86_64: `Il2CppObject` (0x10) + `length: i32` (0x10) + `chars: [u16]` (0x14).
    ///
    /// # Safety
    /// Caller must ensure `obj` is a valid `Il2CppString` pointer or null.
    pub unsafe fn read_string(&self, obj: Object) -> Option<String> {
        if obj.is_null() {
            return None;
        }
        let base = obj as usize;
        let len = unsafe { memory::read::<i32>(base + 0x10) };
        if len <= 0 || len > 128 {
            return None;
        }
        let chars_ptr = (base + 0x14) as *const u16;
        let slice = unsafe { std::slice::from_raw_parts(chars_ptr, len as usize) };
        Some(String::from_utf16_lossy(slice))
    }
}
