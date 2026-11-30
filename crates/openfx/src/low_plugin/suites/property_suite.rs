//! ## Accessor variants
//!
//! ### `get` / `set`
//!
//! Get or set the first value of a property. These variants call their
//! corresponding `get_at`/`set_at` variants internally.
//!
//! ###  `get_at` / `set_at`
//!
//! Get or set the value of a property at a given index. The signatures of these
//! variants resemble those of the raw OpenFX functions without the `N` suffix.
//!
//! ### `get_array` / `set_array`
//!
//! Get or set the first `N` (const generic parameter) values of a property.
//! These variants call the raw OpenFX functions with the `N` suffix.
//!
//! ### `get_n` / `set_n`
//!
//! Get or set the first `N` (the runtime length of the given slice) values of a
//! property. The signatures of these variants are closer to those of the raw
//! OpenFX functions with the `N` suffix than the `get_array`/`set_array`
//! variants.

#![allow(unused_parens, reason = "false positive")]

use std::{
    ffi::{CStr, CString, c_char, c_int, c_void},
    ptr::NonNull,
};

use crate::{
    low::InboundResult, low_plugin::suites::PropertySuiteV1, sys_umbrella::OfxPropertySetHandle,
};

/// ## Note
///
/// Unlike most of the suites in [`crate::low_plugin::suites`], methods in this
/// suite:
///
/// - Operate directly on [`OfxPropertySetHandle`]s from [`crate::sys`] rather
///   than wrapped objects from [`crate::low_plugin::objects`], since the
///   wrappers for property sets live in [`crate::low_plugin::property_sets`],
///   and it doesn't make sense to create these methods for each property set
///   wrapper individually.
/// - Are `pub` instead of `pub(crate)`, allowing library users to call them
///   freely when the property set (or the property on a property set) that they
///   want to interact with is not available in
///   [`crate::low_plugin::property_sets`].
#[openfx_internal_macros::low_impl_suite]
impl PropertySuiteV1 {
    /// See: [`crate::sys_umbrella::OfxPropertySuiteV1::propGetDimension`]
    ///
    /// ## Safety
    ///
    /// `self` and `properties` must be valid.
    pub unsafe fn prop_get_dimension(
        &self,
        properties: OfxPropertySetHandle,
        property: &CStr,
    ) -> InboundResult<c_int> {
        let sys_fn = unsafe { sys_fn!() };

        let mut count = std::mem::MaybeUninit::<c_int>::uninit();

        InboundResult::from_sys(unsafe {
            sys_fn(properties, property.as_ptr(), count.as_mut_ptr())
        })
        .map_ok(|()| unsafe { count.assume_init() })
    }

    /// See: [`crate::sys_umbrella::OfxPropertySuiteV1::propReset`]
    ///
    /// ## Safety
    ///
    /// `self` and `properties` must be valid.
    pub unsafe fn prop_reset(
        &self,
        properties: OfxPropertySetHandle,
        property: &CStr,
    ) -> InboundResult<()> {
        let sys_fn = unsafe { sys_fn!() };

        InboundResult::from_sys(unsafe { sys_fn(properties, property.as_ptr()) })
    }
}

macro_rules! impl_accessor_methods {
    (@doc) => {
        // TODO: add `See: [`crate::sys_umbrella::OfxPropertySuiteV1::…`]`.
        r#"## Safety

 - `self.0` must be a valid pointer to
   [`crate::sys_umbrella::OfxPropertySuiteV1`].
 - `properties` must be a valid handle of
   [`crate::sys_umbrella::OfxPropertySetHandle`].
 - The type of `property`'s value must match the type this function
   is specialized for."#
    };
    (@doc_additional string_and_then) => {
r#"

The value passed to `f` is a value string managed by the host,
therefore, host functions must not be called inside `f`.
[According to the OpenFX reference](https://openfx.readthedocs.io/en/main/Reference/ofxCoreAPI.html):
> The scope of the \[value\] string’s validity is until the next
> OFX API function is called."#
    };
    (@convert_fn @sys_get_to_low { sys_get_to_low = { $sys_get_to_low:expr }, low_to_sys_set = { $low_to_sys_set:expr }, }) => {
        $sys_get_to_low
    };
    (@convert_fn @low_to_sys_set { sys_get_to_low = { $sys_get_to_low:expr }, low_to_sys_set = { $low_to_sys_set:expr }, }) => {
        $low_to_sys_set
    };
    (@convert[$($_:tt)*] false $value:ident) => {
        $value
    };
    (@convert[sys_get_to_low,scalar] $c:tt $value:ident) => {
        impl_accessor_methods!(@convert_fn @sys_get_to_low $c)($value)
    };
    (@convert[low_to_sys_set,scalar] $c:tt $value:ident) => {
        impl_accessor_methods!(@convert_fn @low_to_sys_set $c)($value)
    };
    (@convert[sys_get_to_low,array] $c:tt $value:ident) => {
        $value.map(impl_accessor_methods!(@convert_fn @sys_get_to_low $c))
    };
    (@convert[low_to_sys_set,array] $c:tt $value:ident) => {
        $value.map(impl_accessor_methods!(@convert_fn @low_to_sys_set $c))
    };
    (@convert:pre[sys_get_to_low,slice] false values=$values:ident tmp_values=$tmp_values:ident ty_get=$ty_get:ty) => {
        let $tmp_values = $values;
    };
    (@convert:post[sys_get_to_low,slice] false values=$values:ident tmp_values=$tmp_values:ident) => {};
    (@convert:pre[sys_get_to_low,slice] $c:tt values=$values:ident tmp_values=$tmp_values:ident ty_get=$ty_get:ty) => {
        let mut $tmp_values = vec![Default::default(); $values.len()];
    };
    (@convert:post[sys_get_to_low,slice] $c:tt values=$values:ident tmp_values=$tmp_values:ident) => {
        for (i, tmp) in $tmp_values.iter().enumerate() {
            ($values)[i] = impl_accessor_methods!(@convert_fn @sys_get_to_low $c)(*tmp);
        }
    };
    (@convert[low_to_sys_set,slice] $c:tt $value:ident) => {
        $value.iter().copied().map(impl_accessor_methods!(@convert_fn @low_to_sys_set $c)).collect::<Vec<_>>()
    };
    (
        type = { sys_get = $ty_get:ty, sys_set = $ty_set:ty, low = $ty_low:ty },
        names = {
            get = $name_get:ident, get_at = $name_get_at:ident, get_array = $name_get_array:ident, get_n = $name_get_n:ident,
            set = $name_set:ident, set_at = $name_set_at:ident, set_array = $name_set_array:ident, set_n = $name_set_n:ident,
        },
        sys_fn_names = {
            get = $get_sys_fn:literal, get_n = $get_n_sys_fn:literal,
            set = $set_sys_fn:literal, set_n = $set_n_sys_fn:literal,
        },
        conversions = $conversions:tt,
    ) => {
        impl_accessor_methods!(
            @get
            type = { sys_get = $ty_get, low = $ty_low },
            names = {
                get = $name_get, get_at = $name_get_at, get_array = $name_get_array, get_n = $name_get_n,
            },
            sys_fn_names = {
                get = $get_sys_fn, get_n = $get_n_sys_fn,
            },
            conversions = $conversions,
        );
        impl_accessor_methods!(
            @set
            type = { sys_set = $ty_set, low = $ty_low },
            names = {
                set = $name_set, set_at = $name_set_at, set_array = $name_set_array, set_n = $name_set_n,
            },
            sys_fn_names = {
                set = $set_sys_fn, set_n = $set_n_sys_fn,
            },
            conversions = $conversions,
        );
    };
    (
        @get
        type = { sys_get = $ty_get:ty, low = $ty_low:ty },
        names = {
            get = $name_get:ident, get_at = $name_get_at:ident, get_array = $name_get_array:ident, get_n = $name_get_n:ident,
        },
        sys_fn_names = {
            get = $get_sys_fn:literal, get_n = $get_n_sys_fn:literal,
        },
        conversions = $conversions:tt,
    ) => {
        #[openfx_internal_macros::low_impl_suite]
        impl PropertySuiteV1 {
            #[doc = impl_accessor_methods!(@doc)]
            #[no_sys_fn]
            pub unsafe fn $name_get(
                &self,
                properties: OfxPropertySetHandle,
                property: &CStr,
            ) -> InboundResult<$ty_low> {
                unsafe { self.$name_get_at(properties, property, 0) }
            }

            #[doc = impl_accessor_methods!(@doc)]
            pub unsafe fn $name_get_at(
                &self,
                properties: OfxPropertySetHandle,
                property: &CStr,
                index: c_int,
            ) -> InboundResult<$ty_low> {
                let sys_fn = unsafe { sys_fn!($get_sys_fn) };

                let mut value = std::mem::MaybeUninit::<$ty_get>::uninit();

                InboundResult::from_sys(unsafe {
                    sys_fn(properties, property.as_ptr(), index, value.as_mut_ptr())
                })
                .map_ok(|()| {
                    let value = unsafe { value.assume_init() };
                    impl_accessor_methods!(@convert[sys_get_to_low,scalar] $conversions value)
                })
            }

            #[doc = impl_accessor_methods!(@doc)]
            pub unsafe fn $name_get_array<const N: usize>(
                &self,
                properties: OfxPropertySetHandle,
                property: &CStr,
            ) -> InboundResult<[$ty_low; N]> {
                let sys_fn = unsafe { sys_fn!($get_n_sys_fn) };

                let mut values = std::mem::MaybeUninit::<[$ty_get; N]>::uninit();

                InboundResult::from_sys(unsafe {
                    sys_fn(
                        properties,
                        property.as_ptr(),
                        N as c_int,
                        values.as_mut_ptr() as *mut _,
                    )
                })
                .map_ok(|()| {
                    let values = unsafe { values.assume_init() };
                    impl_accessor_methods!(@convert[sys_get_to_low,array] $conversions values)
                })
            }

            #[doc = impl_accessor_methods!(@doc)]
            pub unsafe fn $name_get_n(
                &self,
                properties: OfxPropertySetHandle,
                property: &CStr,
                values: &mut [$ty_low],
            ) -> InboundResult<()> {
                let sys_fn = unsafe { sys_fn!($get_n_sys_fn) };

                impl_accessor_methods!(@convert:pre[sys_get_to_low,slice] $conversions values=values tmp_values=tmp_values ty_get=$ty_get);

                InboundResult::from_sys(unsafe {
                    sys_fn(
                        properties,
                        property.as_ptr(),
                        tmp_values.len() as c_int,
                        tmp_values.as_mut_ptr(),
                    )
                })
                .map_ok(|()| {
                    impl_accessor_methods!(@convert:post[sys_get_to_low,slice] $conversions values=values tmp_values=tmp_values);
                })
            }
        }
    };
    (
        @set
        type = { sys_set = $ty_set:ty, low = $ty_low:ty },
        names = {
            set = $name_set:ident, set_at = $name_set_at:ident, set_array = $name_set_array:ident, set_n = $name_set_n:ident,
        },
        sys_fn_names = {
            set = $set_sys_fn:literal, set_n = $set_n_sys_fn:literal,
        },
        conversions = $conversions:tt,
    ) => {
        #[openfx_internal_macros::low_impl_suite]
        impl PropertySuiteV1 {
            #[doc = impl_accessor_methods!(@doc)]
            #[no_sys_fn]
            pub unsafe fn $name_set(
                &self,
                properties: OfxPropertySetHandle,
                property: &CStr,
                value: $ty_low,
            ) -> InboundResult<()> {
                unsafe { self.$name_set_at(properties, property, 0, value) }
            }

            #[doc = impl_accessor_methods!(@doc)]
            pub unsafe fn $name_set_at(
                &self,
                properties: OfxPropertySetHandle,
                property: &CStr,
                index: c_int,
                value: $ty_low,
            ) -> InboundResult<()> {
                let sys_fn = unsafe { sys_fn!($set_sys_fn) };

                let value = impl_accessor_methods!(@convert[low_to_sys_set,scalar] $conversions value);

                InboundResult::from_sys(unsafe {
                    sys_fn(properties, property.as_ptr(), index, value)
                })
            }

            #[doc = impl_accessor_methods!(@doc)]
            pub unsafe fn $name_set_array<const N: usize>(
                &self,
                properties: OfxPropertySetHandle,
                property: &CStr,
                values: [$ty_low; N],
            ) -> InboundResult<()> {
                let sys_fn = unsafe { sys_fn!($set_n_sys_fn) };

                let values = impl_accessor_methods!(@convert[low_to_sys_set,array] $conversions values);

                InboundResult::from_sys(unsafe {
                    sys_fn(properties, property.as_ptr(), N as c_int, values.as_ptr())
                })
            }

            #[doc = impl_accessor_methods!(@doc)]
            pub unsafe fn $name_set_n(
                &self,
                properties: OfxPropertySetHandle,
                property: &CStr,
                values: &[$ty_low],
            ) -> InboundResult<()> {
                let sys_fn = unsafe { sys_fn!($set_n_sys_fn) };

                let values = impl_accessor_methods!(@convert[low_to_sys_set,slice] $conversions values);

                InboundResult::from_sys(unsafe {
                    sys_fn(
                        properties,
                        property.as_ptr(),
                        values.len() as c_int,
                        values.as_ptr(),
                    )
                })
            }
        }
    };
}

impl_accessor_methods!(
    type = { sys_get = c_int, sys_set = c_int, low = c_int },
    names = {
        get = prop_get_int, get_at = prop_get_int_at, get_array = prop_get_int_array, get_n = prop_get_int_n,
        set = prop_set_int, set_at = prop_set_int_at, set_array = prop_set_int_array, set_n = prop_set_int_n,
    },
    sys_fn_names = {
        get = "propGetInt", get_n = "propGetIntN",
        set = "propSetInt", set_n = "propSetIntN",
    },
    conversions = false,
);

impl_accessor_methods!(
    type = { sys_get = f64, sys_set = f64, low = f64 },
    names = {
        get = prop_get_double, get_at = prop_get_double_at, get_array = prop_get_double_array, get_n = prop_get_double_n,
        set = prop_set_double, set_at = prop_set_double_at, set_array = prop_set_double_array, set_n = prop_set_double_n,
    },
    sys_fn_names = {
        get = "propGetDouble", get_n = "propGetDoubleN",
        set = "propSetDouble", set_n = "propSetDoubleN",
    },
    conversions = false,
);

impl_accessor_methods!(
    @get
    type = { sys_get = *mut c_char, low = Option<NonNull<c_char>> },
    names = {
        get = prop_get_string_ptr, get_at = prop_get_string_ptr_at, get_array = prop_get_string_ptr_array, get_n = prop_get_string_ptr_n,
    },
    sys_fn_names = {
        get = "propGetString", get_n = "propGetStringN",
    },
    conversions = {
        sys_get_to_low = { (|x: *mut c_char| NonNull::new(x) ) },
        low_to_sys_set = { () },
    },
);

impl_accessor_methods!(
    @get
    type = { sys_get = *mut c_char, low = Option<CString> },
    names = {
        get = prop_get_string_owned, get_at = prop_get_string_owned_at, get_array = prop_get_string_owned_array, get_n = prop_get_string_owned_n,
    },
    sys_fn_names = {
        get = "propGetString", get_n = "propGetStringN",
    },
    conversions = {
        sys_get_to_low = { (|x: *mut c_char| if x.is_null() { None } else { Some((unsafe { CStr::from_ptr(x) }).to_owned()) }) },
        low_to_sys_set = { () },
    },
);

impl_accessor_methods!(
    @set
    type = { sys_set = *const c_char, low = Option<&CStr> },
    names = {
        set = prop_set_string, set_at = prop_set_string_at, set_array = prop_set_string_array, set_n = prop_set_string_n,
    },
    sys_fn_names = {
        set = "propSetString", set_n = "propSetStringN",
    },
    conversions = {
        sys_get_to_low = { () },
        low_to_sys_set = { (|s: Option<&CStr>| s.map_or(std::ptr::null(), |s| s.as_ptr())) },
    },
);

impl_accessor_methods!(
    @set
    type = { sys_set = *const c_char, low = Option<NonNull<c_char>> },
    names = {
        set = prop_set_string_ptr, set_at = prop_set_string_ptr_at, set_array = prop_set_string_ptr_array, set_n = prop_set_string_ptr_n,
    },
    sys_fn_names = {
        set = "propSetString", set_n = "propSetStringN",
    },
    conversions = {
        sys_get_to_low = { () },
        low_to_sys_set = { (|s: Option<NonNull<c_char>>| s.map_or(std::ptr::null(), |s| s.as_ptr())) },
    },
);

impl_accessor_methods!(
    type = { sys_get = *mut c_void, sys_set = *mut c_void, low = Option<std::ptr::NonNull<::std::ffi::c_void>> },
    names = {
        get = prop_get_pointer, get_at = prop_get_pointer_at, get_array = prop_get_pointer_array, get_n = prop_get_pointer_n,
        set = prop_set_pointer, set_at = prop_set_pointer_at, set_array = prop_set_pointer_array, set_n = prop_set_pointer_n,
    },
    sys_fn_names = {
        get = "propGetPointer", get_n = "propGetPointerN",
        set = "propSetPointer", set_n = "propSetPointerN",
    },
    conversions = {
        sys_get_to_low = { (|x: *mut c_void| std::ptr::NonNull::new(x)) },
        low_to_sys_set = { (|x: Option<std::ptr::NonNull<::std::ffi::c_void>>| x.map_or(std::ptr::null_mut(), |s| s.as_ptr())) },
    },
);

#[openfx_internal_macros::low_impl_suite]
impl PropertySuiteV1 {
    #[doc = impl_accessor_methods!(@doc)]
    #[doc = impl_accessor_methods!(@doc_additional string_and_then)]
    #[no_sys_fn]
    pub unsafe fn prop_get_string_ref_and_then<T>(
        &self,
        properties: OfxPropertySetHandle,
        property: &CStr,
        f: impl FnOnce(Option<&CStr>) -> T,
    ) -> InboundResult<T> {
        unsafe { self.prop_get_string_ref_at_and_then(properties, property, 0, f) }
    }

    #[doc = impl_accessor_methods!(@doc)]
    #[doc = impl_accessor_methods!(@doc_additional string_and_then)]
    pub unsafe fn prop_get_string_ref_at_and_then<T>(
        &self,
        properties: OfxPropertySetHandle,
        property: &CStr,
        index: c_int,
        f: impl FnOnce(Option<&CStr>) -> T,
    ) -> InboundResult<T> {
        let sys_fn = unsafe { sys_fn!("propGetString") };

        let mut value = std::mem::MaybeUninit::<*mut c_char>::uninit();

        InboundResult::from_sys(unsafe {
            sys_fn(properties, property.as_ptr(), index, value.as_mut_ptr())
        })
        .map_ok(|()| {
            let value = unsafe { value.assume_init() };
            let value = if value.is_null() {
                None
            } else {
                Some(unsafe { CStr::from_ptr(value) })
            };
            f(value)
        })
    }

    #[doc = impl_accessor_methods!(@doc)]
    #[doc = impl_accessor_methods!(@doc_additional string_and_then)]
    pub unsafe fn prop_get_string_ref_array_and_then<T, const N: usize>(
        &self,
        properties: OfxPropertySetHandle,
        property: &CStr,
        f: impl FnOnce([Option<&CStr>; N]) -> T,
    ) -> InboundResult<T> {
        let sys_fn = unsafe { sys_fn!("propGetStringN") };

        let mut values = std::mem::MaybeUninit::<[*mut c_char; N]>::uninit();

        InboundResult::from_sys(unsafe {
            sys_fn(
                properties,
                property.as_ptr(),
                N as c_int,
                values.as_mut_ptr() as *mut _,
            )
        })
        .map_ok(|()| {
            let values = unsafe { values.assume_init() };
            let values = values.map(|v| {
                if v.is_null() {
                    None
                } else {
                    Some(unsafe { CStr::from_ptr(v) })
                }
            });
            f(values)
        })
    }

    // The `get_n` variant retrieves values in place, which does not make sense
    // for `*_and_then`.
}
