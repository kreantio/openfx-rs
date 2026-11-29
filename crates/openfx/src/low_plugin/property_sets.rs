use std::{
    ffi::{CStr, CString, c_char},
    ptr::NonNull,
};

pub use crate::generated::low_plugin::meta_property_sets::*;

pub trait KnownEnumProperty: Sized + Clone + Copy + PartialEq + Eq {
    /// ## Safety
    ///
    /// `ptr` must be valid and point to a null-terminated C string.
    unsafe fn try_from_ptr(ptr: NonNull<c_char>) -> Option<Self>;
    fn as_c_str(&self) -> &CStr;
}

#[derive(Clone, Copy)]
pub struct EnumPropertyPtr<T: KnownEnumProperty> {
    inner: Option<NonNull<c_char>>,
    _marker: std::marker::PhantomData<T>,
}

impl<T: KnownEnumProperty> EnumPropertyPtr<T> {
    pub fn new(inner: Option<NonNull<c_char>>) -> Self {
        Self {
            inner,
            _marker: std::marker::PhantomData,
        }
    }

    pub fn as_ptr(&self) -> Option<NonNull<c_char>> {
        self.inner
    }
}

/// ## Safety
///
/// If an enum variant is unknown to this crate, a pointer to that variant's
/// value is stored. The underlying data is controlled by the openFX host, and
/// it is the caller's responsibility to ensure that the pointer remains valid
/// while it is in use.
///
/// To keep the unknown variant value around, call [`Self::to_owned`] while this
/// pointer is still valid.
#[derive(Clone, Copy)]
pub enum LosslessEnumProperty<T: KnownEnumProperty> {
    Known(T),
    /// Use [`Self::matches`] instead. Even if matching this variant for
    /// unrecognized values works now, it will break when this crate adds
    /// dedicated variants for those values in a future release.
    UnknownDontUseThisDirectly(Option<NonNull<c_char>>),
}

#[derive(Clone, PartialEq, Eq)]
pub enum LosslessEnumPropertyRef<'a, T: KnownEnumProperty> {
    Known(T),
    /// Use [`Self::matches`] instead. Even if matching this variant for
    /// unrecognized values works now, it will break when this crate adds
    /// dedicated variants for those values in a future release.
    UnknownDontUseThisDirectly(Option<&'a CStr>),
}

#[derive(Clone, PartialEq, Eq)]
pub enum LosslessEnumPropertyOwned<T: KnownEnumProperty> {
    Known(T),
    /// Use [`Self::matches`] instead. Even if matching this variant for
    /// unrecognized values works now, it will break when this crate adds
    /// dedicated variants for those values in a future release.
    UnknownDontUseThisDirectly(Option<CString>),
}

mod impl_lossless_enum_property {
    use std::{
        ffi::{CStr, c_char},
        ptr::NonNull,
    };

    use crate::low_plugin::property_sets::{
        EnumPropertyPtr, KnownEnumProperty, LosslessEnumProperty, LosslessEnumPropertyOwned,
    };

    impl<T: KnownEnumProperty> LosslessEnumProperty<T> {
        /// ## Safety
        ///
        /// `ptr` must either:
        /// - be `None`, or
        /// - be valid and point to a null-terminated C string.
        ///
        /// See the Safety section of [`LosslessEnumProperty`] for more information.
        pub unsafe fn from_ptr(ptr: Option<NonNull<c_char>>) -> Self {
            let Some(ptr) = ptr else {
                return Self::UnknownDontUseThisDirectly(None);
            };

            if let Some(value) = unsafe { T::try_from_ptr(ptr) } {
                Self::Known(value)
            } else {
                Self::UnknownDontUseThisDirectly(Some(ptr))
            }
        }

        /// ## Safety
        ///
        /// See [`Self::from_ptr`] for more information.
        pub unsafe fn from_raw_ptr(ptr: *const c_char) -> Self {
            unsafe { Self::from_ptr(NonNull::new(ptr as *mut c_char)) }
        }

        pub fn known(&self) -> Option<T> {
            match self {
                Self::Known(value) => Some(*value),
                _ => None,
            }
        }

        /// ## Safety
        ///
        /// If the enum variant is unknown to this crate, the caller must ensure
        /// that the pointer to the unknown variant remains valid for the duration
        /// of this call.
        ///
        /// See the Safety section of [`LosslessEnumProperty`] for more information.
        pub unsafe fn to_owned(&self) -> LosslessEnumPropertyOwned<T> {
            match self {
                Self::Known(value) => LosslessEnumPropertyOwned::Known(*value),
                Self::UnknownDontUseThisDirectly(ptr) => {
                    LosslessEnumPropertyOwned::UnknownDontUseThisDirectly(
                        ptr.map(|p| unsafe { CStr::from_ptr(p.as_ptr()).to_owned() }),
                    )
                }
            }
        }

        /// ## Safety
        ///
        /// If the comparison involves a variant unknown to this crate, the caller
        /// must ensure that the pointer to the unknown variant remains valid for
        /// the duration of this call.
        ///
        /// See the Safety section of [`LosslessEnumProperty`] for more information.
        pub unsafe fn matches(&self, val: &std::ffi::CStr) -> bool {
            match self {
                Self::Known(value) => value.as_c_str() == val,
                Self::UnknownDontUseThisDirectly(ptr) => {
                    ptr.is_some_and(|p| unsafe { std::ffi::CStr::from_ptr(p.as_ptr()) } == val)
                }
            }
        }
    }

    impl<T: KnownEnumProperty> PartialEq<T> for LosslessEnumProperty<T> {
        fn eq(&self, other: &T) -> bool {
            match self {
                Self::Known(value) => value == other,
                Self::UnknownDontUseThisDirectly(_) => false,
            }
        }
    }

    impl<T: KnownEnumProperty> From<&LosslessEnumProperty<T>> for EnumPropertyPtr<T> {
        fn from(value: &LosslessEnumProperty<T>) -> Self {
            match value {
                LosslessEnumProperty::Known(v) => {
                    Self::new(NonNull::new(v.as_c_str().as_ptr() as *mut c_char))
                }
                LosslessEnumProperty::UnknownDontUseThisDirectly(ptr) => Self::new(*ptr),
            }
        }
    }
}

mod impl_lossless_enum_property_ref {
    use std::{
        ffi::{CStr, c_char},
        ptr::NonNull,
    };

    use crate::low_plugin::property_sets::{
        EnumPropertyPtr, KnownEnumProperty, LosslessEnumPropertyOwned, LosslessEnumPropertyRef,
    };

    impl<'a, T: KnownEnumProperty> LosslessEnumPropertyRef<'a, T> {
        /// ## Safety
        ///
        /// `ptr` must either:
        /// - be `None`, or
        /// - point to a null-terminated C string and remain valid for the
        ///   entire lifetime `'a`.
        ///
        /// See the Safety section of [`LosslessEnumProperty`] for more information.
        pub unsafe fn from_ptr(ptr: Option<NonNull<c_char>>) -> Self {
            let Some(ptr) = ptr else {
                return Self::UnknownDontUseThisDirectly(None);
            };

            if let Some(value) = unsafe { T::try_from_ptr(ptr) } {
                Self::Known(value)
            } else {
                Self::UnknownDontUseThisDirectly(Some(unsafe { CStr::from_ptr(ptr.as_ptr()) }))
            }
        }

        /// ## Safety
        ///
        /// See [`Self::from_ptr`] for more information.
        pub unsafe fn from_raw_ptr(ptr: *const c_char) -> Self {
            unsafe { Self::from_ptr(NonNull::new(ptr as *mut c_char)) }
        }

        pub fn from_ref(cstr: Option<&'a CStr>) -> Self {
            unsafe {
                Self::from_ptr(cstr.and_then(|cstr| NonNull::new(cstr.as_ptr() as *mut c_char)))
            }
        }

        pub fn known(&self) -> Option<T> {
            match self {
                Self::Known(value) => Some(*value),
                _ => None,
            }
        }

        pub fn as_c_str(&self) -> Option<&CStr> {
            match self {
                Self::Known(value) => Some(value.as_c_str()),
                Self::UnknownDontUseThisDirectly(cstr) => *cstr,
            }
        }

        pub fn to_owned(&self) -> LosslessEnumPropertyOwned<T> {
            match self {
                Self::Known(value) => LosslessEnumPropertyOwned::Known(*value),
                Self::UnknownDontUseThisDirectly(cstr) => {
                    LosslessEnumPropertyOwned::UnknownDontUseThisDirectly(
                        cstr.map(|cstr| cstr.to_owned()),
                    )
                }
            }
        }

        pub fn matches(&self, val: &std::ffi::CStr) -> bool {
            match self {
                Self::Known(value) => value.as_c_str() == val,
                Self::UnknownDontUseThisDirectly(cstr) => cstr.is_some_and(|cstr| cstr == val),
            }
        }
    }

    impl<T: KnownEnumProperty> PartialEq<T> for LosslessEnumPropertyRef<'_, T> {
        fn eq(&self, other: &T) -> bool {
            match self {
                Self::Known(value) => value == other,
                Self::UnknownDontUseThisDirectly(_) => false,
            }
        }
    }

    impl<'a, T: KnownEnumProperty> From<&LosslessEnumPropertyRef<'a, T>> for EnumPropertyPtr<T> {
        fn from(value: &LosslessEnumPropertyRef<'a, T>) -> Self {
            match value {
                LosslessEnumPropertyRef::Known(v) => {
                    Self::new(NonNull::new(v.as_c_str().as_ptr() as *mut c_char))
                }
                LosslessEnumPropertyRef::UnknownDontUseThisDirectly(cstr) => {
                    Self::new(cstr.and_then(|cstr| NonNull::new(cstr.as_ptr() as *mut c_char)))
                }
            }
        }
    }
}

mod impl_lossless_enum_property_owned {
    use std::{
        ffi::{CStr, c_char},
        ptr::NonNull,
    };

    use crate::low_plugin::property_sets::{
        EnumPropertyPtr, KnownEnumProperty, LosslessEnumPropertyOwned,
    };

    impl<T: KnownEnumProperty> LosslessEnumPropertyOwned<T> {
        /// ## Safety
        ///
        /// `ptr` must either:
        /// - be `None`, or
        /// - be valid and point to a null-terminated C string.
        ///
        /// See the Safety section of [`LosslessEnumProperty`] for more information.
        pub unsafe fn from_ptr(ptr: Option<NonNull<c_char>>) -> Self {
            let Some(ptr) = ptr else {
                return Self::UnknownDontUseThisDirectly(None);
            };

            if let Some(value) = unsafe { T::try_from_ptr(ptr) } {
                Self::Known(value)
            } else {
                Self::UnknownDontUseThisDirectly(Some(unsafe {
                    CStr::from_ptr(ptr.as_ptr()).to_owned()
                }))
            }
        }

        pub fn known(&self) -> Option<T> {
            match self {
                Self::Known(value) => Some(*value),
                _ => None,
            }
        }

        pub fn as_c_str(&self) -> Option<&CStr> {
            match self {
                Self::Known(value) => Some(value.as_c_str()),
                Self::UnknownDontUseThisDirectly(cstring) => {
                    cstring.as_ref().map(|cstring| cstring.as_c_str())
                }
            }
        }

        pub fn matches(&self, val: &std::ffi::CStr) -> bool {
            match self {
                Self::Known(value) => value.as_c_str() == val,
                Self::UnknownDontUseThisDirectly(cstring) => {
                    cstring.as_ref().is_some_and(|cstring| cstring == val)
                }
            }
        }
    }

    impl<T: KnownEnumProperty> PartialEq<T> for LosslessEnumPropertyOwned<T> {
        fn eq(&self, other: &T) -> bool {
            match self {
                Self::Known(value) => value == other,
                Self::UnknownDontUseThisDirectly(_) => false,
            }
        }
    }

    impl<T: KnownEnumProperty> From<&LosslessEnumPropertyOwned<T>> for EnumPropertyPtr<T> {
        fn from(value: &LosslessEnumPropertyOwned<T>) -> Self {
            match value {
                LosslessEnumPropertyOwned::Known(v) => {
                    Self::new(NonNull::new(v.as_c_str().as_ptr() as *mut c_char))
                }
                LosslessEnumPropertyOwned::UnknownDontUseThisDirectly(cstring) => Self::new(
                    cstring
                        .as_ref()
                        .and_then(|cstring| NonNull::new(cstring.as_ptr() as *mut c_char)),
                ),
            }
        }
    }
}
