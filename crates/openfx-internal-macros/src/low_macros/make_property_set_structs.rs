use std::collections::HashMap;

use proc_macro::TokenStream;
use quote::{quote, quote_spanned};

use crate::shared::{
    common_types::{ParameterElementType, SimpleType},
    utils,
};

mod inputs;
use inputs::*;

pub fn make_property_set_structs(attr: TokenStream, item: TokenStream) -> TokenStream {
    if let Err(error) = utils::err_if_attribute_is_not_empty(attr) {
        return error;
    }

    let mut output_inner = proc_macro2::TokenStream::new();

    let input = syn::parse_macro_input!(item as Input);

    let propsetdefs: HashMap<&syn::Ident, &InputPropsetdef> =
        input.defs.iter().map(|def| (&def.name, def)).collect();

    for set in &input.sets {
        match make_property_set_struct(&mut output_inner, &propsetdefs, set) {
            Ok(()) => {}
            Err(error) => return error.to_compile_error().into(),
        }
    }

    output_inner.into()
}

fn make_property_set_struct(
    output: &mut proc_macro2::TokenStream,
    propsetdefs: &HashMap<&syn::Ident, &InputPropsetdef>,
    set: &InputPropertySet,
) -> syn::Result<()> {
    let mut output_inner = proc_macro2::TokenStream::new();

    for (prop, write) in set.resolved_props(propsetdefs)? {
        make_property_accessors(&mut output_inner, set, prop, write)?;
    }

    let struct_name = &set.name;

    output.extend(quote! {
        #[derive(Clone, Copy)]
        pub struct #struct_name(crate::sys::core::OfxPropertySetHandle);

        impl #struct_name {
            pub fn sys_handle(&self) -> crate::sys::core::OfxPropertySetHandle {
                self.0
            }
        }

        impl From<crate::sys::core::OfxPropertySetHandle> for #struct_name {
            fn from(handle: crate::sys::core::OfxPropertySetHandle) -> Self {
                Self(handle)
            }
        }

        impl #struct_name {
            #output_inner
        }
    });

    Ok(())
}

fn make_property_accessors(
    output: &mut proc_macro2::TokenStream,
    set: &InputPropertySet,
    prop: &InputPropertyItem,
    write: &InputWriteSide,
) -> syn::Result<()> {
    let cname = syn::Ident::new(
        &format!("k{}", prop.canonical_name),
        prop.canonical_name.span(),
    );

    let ty = if let Some(ref m) = set.monomorphization
        && m.allow_list.contains_key(&prop.simple_name.to_string())
    {
        prop.ty.monomorphize(m, &prop.simple_name)?
    } else if let Some(ty) = prop.ty.only()? {
        ty
    } else {
        return Err(syn::Error::new_spanned(
            &prop.simple_name,
            "This generic property is not in the monomorphization allow list.",
        ));
    };

    let fn_name_suffix = prop
        .simple_name
        .to_string()
        .trim_start_matches("r#")
        .to_owned();

    if write.is_plugin() {
        make_property_setter(output, &prop.simple_name, &cname, &ty, &fn_name_suffix);
        make_property_resetter(output, prop, &cname);
    }
    if write.is_host() {
        make_property_getter_for_regular(output, &prop.simple_name, &cname, &ty, &fn_name_suffix);
        make_property_getter_for_and_then(output, &prop.simple_name, &cname, &ty, &fn_name_suffix);
        make_property_dimensions_getter(output, prop, &cname);
    }

    Ok(())
}

fn make_property_setter(
    output: &mut proc_macro2::TokenStream,
    simple_name: &syn::Ident,
    cname: &syn::Ident,
    ty: &MonomorphizedContainerType,
    fn_name_suffix: &str,
) {
    let el_type = ty.element_type();

    let doc_see_sys = utils::make_doc_see_sys(&[&cname.to_string()]);
    let doc = quote! {
            #doc_see_sys
            ///
            /// ## Safety
            ///
            /// - `self.0` must be a valid handle of
            ///   [`crate::sys_umbrella::OfxPropertySetHandle`].
            /// - `suite` must be valid.
    };

    for preset in el_type.make_impl_setter_presets() {
        let fn_name = syn::Ident::new(
            &format!(
                "set_{}{}",
                fn_name_suffix,
                preset
                    .fn_name_suffix()
                    .map_or(String::new(), |s| format!("_{s}"))
            ),
            simple_name.span(),
        );

        let fn_name_on_suite = syn::Ident::new(
            &format!(
                "prop_set_{}{}{}",
                el_type.simple().name_snake_case().to_owned(),
                preset
                    .simple_type_suffix()
                    .map_or(String::new(), |s| format!("_{s}")),
                ty.as_name_suffix(),
            ),
            proc_macro2::Span::call_site(),
        );

        let expressive_ty = preset.expressive_type(el_type.ident());
        let expressive_container_ty = match ty {
            MonomorphizedContainerType::Scalar(_) => expressive_ty.clone(),
            MonomorphizedContainerType::Array(_, size) => {
                quote! { [#expressive_ty; #size] }
            }
            MonomorphizedContainerType::Slice(_) => quote! { &[#expressive_ty] },
        };

        let expressive_value_to_simple_quote = match preset
            .expressive_type_to_simple_type(quote! { value })
        {
            Some(expressive_to_simple_quote) => match ty {
                MonomorphizedContainerType::Scalar(_) => expressive_to_simple_quote,
                MonomorphizedContainerType::Array(_, _) => {
                    quote! { value.map(|value| #expressive_to_simple_quote) }
                }
                MonomorphizedContainerType::Slice(_) => {
                    quote! { &value.iter().map(|value| #expressive_to_simple_quote).collect::<Vec<_>>() }
                }
            },
            _ => quote! { value },
        };

        let mut doc = doc.clone();
        if let Some(additional_safety_doc) = preset.additional_safety_doc() {
            doc.extend(quote! {
                ///
            });
            doc.extend(additional_safety_doc);
        }

        output.extend(
            quote! {
                #doc
                pub unsafe fn #fn_name(&self, suite: &crate::low_plugin::suites::PropertySuiteV1, value: #expressive_container_ty) -> crate::low::InboundResult<()> {
                    let value_simple = #expressive_value_to_simple_quote;
                    suite.#fn_name_on_suite(self.sys_handle(), crate::sys_umbrella::#cname, value_simple)
                }
            }
        );
    }
}

fn make_property_getter_for_regular(
    output: &mut proc_macro2::TokenStream,
    simple_name: &syn::Ident,
    cname: &syn::Ident,
    ty: &MonomorphizedContainerType,
    fn_name_suffix: &str,
) {
    let el_type = ty.element_type();

    let doc_see_sys = utils::make_doc_see_sys(&[&cname.to_string()]);
    let doc = quote! {
        #doc_see_sys
        ///
        /// ## Safety
        ///
        /// - `self.0` must be a valid handle of
        ///   [`crate::sys_umbrella::OfxPropertySetHandle`].
        /// - `suite` must be valid.
    };

    for preset in el_type.make_impl_getter_presets() {
        let fn_name = syn::Ident::new(
            &format!(
                "get_{}{}",
                fn_name_suffix,
                preset
                    .fn_name_suffix()
                    .map_or(String::new(), |s| format!("_{s}"))
            ),
            simple_name.span(),
        );

        let fn_name_on_suite = syn::Ident::new(
            &format!(
                "prop_get_{}{}{}",
                el_type.simple().name_snake_case().to_owned(),
                preset
                    .simple_type_suffix()
                    .map_or(String::new(), |s| format!("_{s}")),
                ty.as_name_suffix(),
            ),
            proc_macro2::Span::call_site(),
        );

        let expressive_ty = preset.expressive_type(el_type.ident());

        let simple_to_expressive_quote =
            preset.simple_type_to_expressive_type(quote! { value_simple });
        let simple_value_to_expressive_quote = match simple_to_expressive_quote {
            Some(simple_to_expressive_quote) => match &ty {
                MonomorphizedContainerType::Scalar(_) => quote! { #simple_to_expressive_quote },
                MonomorphizedContainerType::Array(_, _) => {
                    quote! { value_simple.map(|value_simple| #simple_to_expressive_quote) }
                }
                MonomorphizedContainerType::Slice(_) => {
                    quote! { value_simple.into_iter().map(|value_simple| #simple_to_expressive_quote).collect() }
                }
            },
            _ => quote! { value_simple },
        };

        let mut doc = doc.clone();
        if let Some(additional_safety_doc) = preset.additional_safety_doc() {
            doc.extend(quote! {
                ///
            });
            doc.extend(additional_safety_doc);
        }

        match &ty {
            MonomorphizedContainerType::Scalar(_) => output.extend(
                quote! {
                    #doc
                    pub unsafe fn #fn_name(&self, suite: &crate::low_plugin::suites::PropertySuiteV1) -> crate::low::InboundResult<#expressive_ty> {
                        suite.#fn_name_on_suite(self.sys_handle(), crate::sys_umbrella::#cname)
                            .map_ok(|value_simple| #simple_value_to_expressive_quote)
                    }
                },
            ),
            MonomorphizedContainerType::Array(_, size) => output.extend(
                quote! {
                    #doc
                    pub unsafe fn #fn_name(&self, suite: &crate::low_plugin::suites::PropertySuiteV1) -> crate::low::InboundResult<[#expressive_ty; #size]> {
                        suite.#fn_name_on_suite::<#size>(self.sys_handle(), crate::sys_umbrella::#cname)
                            .map_ok(|value_simple| #simple_value_to_expressive_quote)
                    }
                },
            ),
            MonomorphizedContainerType::Slice(_) => output.extend(
                quote! {
                    #doc
                    pub unsafe fn #fn_name(&self, suite: &crate::low_plugin::suites::PropertySuiteV1) -> crate::low::InboundResult<::std::vec::Vec<#expressive_ty>> {
                        suite.prop_get_dimension(self.sys_handle(), crate::sys_umbrella::#cname)
                            .ok_and_then(|dimensions| {
                                let mut value_simple = vec![Default::default(); dimensions as usize];
                                suite.#fn_name_on_suite(self.sys_handle(), crate::sys_umbrella::#cname, &mut value_simple)
                                    .map_ok(|()| #simple_value_to_expressive_quote)
                            })
                    }
                },
            ),
        }
    }
}

fn make_property_getter_for_and_then(
    output: &mut proc_macro2::TokenStream,
    simple_name: &syn::Ident,
    cname: &syn::Ident,
    ty: &MonomorphizedContainerType,
    fn_name_suffix: &str,
) {
    let el_type = ty.element_type();

    let doc_see_sys = utils::make_doc_see_sys(&[&cname.to_string()]);
    let doc = quote! {
        #doc_see_sys
        ///
        /// ## Safety
        ///
        /// - `self.0` must be a valid handle of
        ///   [`crate::sys_umbrella::OfxPropertySetHandle`].
        /// - `suite` must be valid.
    };

    for preset in el_type.make_impl_getter_and_then_presets() {
        let fn_name = syn::Ident::new(
            &format!("get_{}_ref_and_then", fn_name_suffix,),
            simple_name.span(),
        );

        let fn_name_on_suite = syn::Ident::new(
            &format!(
                "prop_get_{}{}{}",
                el_type.simple().name_snake_case().to_owned(),
                preset
                    .simple_type_suffix()
                    .map_or(String::new(), |s| format!("_{s}")),
                ty.as_name_suffix(),
            ),
            proc_macro2::Span::call_site(),
        );

        let expressive_ty = preset.expressive_ref_type(el_type.ident(), None);
        let callback_lifetime = syn::Lifetime::new("'a", proc_macro2::Span::call_site());
        let simple_ty = preset.simple_type().quote_rust_type();

        let simple_to_expressive_ref_quote =
            preset.simple_type_to_expressive_ref_type(quote! { value_simple });
        let simple_value_to_expressive_ref_quote = match simple_to_expressive_ref_quote {
            Some(simple_to_expressive_quote) => match &ty {
                MonomorphizedContainerType::Scalar(_) => quote! { #simple_to_expressive_quote },
                MonomorphizedContainerType::Array(_, _) => {
                    quote! { value_simple.map(|value_simple| #simple_to_expressive_quote) }
                }
                MonomorphizedContainerType::Slice(_) => {
                    quote! {
                        value_simple.into_iter().map(
                            (|value_simple: #simple_ty| #simple_to_expressive_quote) as fn(_) -> _,
                        )
                    }
                }
            },
            _ => quote! { value_simple },
        };

        let mut doc = doc.clone();
        if let Some(additional_safety_doc) = preset.additional_safety_doc(ty) {
            doc.extend(quote! {
                ///
            });
            doc.extend(additional_safety_doc);
        }

        match &ty {
            MonomorphizedContainerType::Scalar(_) => output.extend(quote! {
                #doc
                pub unsafe fn #fn_name<T>(
                    &self,
                    suite: &crate::low_plugin::suites::PropertySuiteV1,
                    f: impl FnOnce(#expressive_ty) -> T,
                ) -> crate::low::InboundResult<T> {
                    suite.#fn_name_on_suite(self.sys_handle(), crate::sys_umbrella::#cname)
                        .map_ok(|value_simple| {
                            let value_ref = #simple_value_to_expressive_ref_quote;
                            f(value_ref)
                        })
                }
            }),
            MonomorphizedContainerType::Array(_, size) => output.extend(quote! {
                #doc
                pub unsafe fn #fn_name<T>(
                    &self,
                    suite: &crate::low_plugin::suites::PropertySuiteV1,
                    f: impl FnOnce([#expressive_ty; #size]) -> T,
                ) -> crate::low::InboundResult<T> {
                    suite.#fn_name_on_suite::<#size>(self.sys_handle(), crate::sys_umbrella::#cname)
                        .map_ok(|value_simple| {
                            let value_ref = #simple_value_to_expressive_ref_quote;
                            f(value_ref)
                        })
                }
            }),
            MonomorphizedContainerType::Slice(_) => {
                let expressive_ty_with_lifetime =
                    preset.expressive_ref_type(el_type.ident(), Some(&callback_lifetime));
                let value_ref_iter_ty = quote! {
                    ::std::iter::Map<
                        ::std::vec::IntoIter<#simple_ty>,
                        fn(#simple_ty) -> #expressive_ty_with_lifetime,
                    >
                };
                output.extend(
                quote! {
                    #doc
                    pub unsafe fn #fn_name<T>(
                        &self,
                        suite: &crate::low_plugin::suites::PropertySuiteV1,
                        f: impl for<#callback_lifetime> FnOnce(#value_ref_iter_ty) -> T,
                    ) -> crate::low::InboundResult<T> {
                        suite.prop_get_dimension(self.sys_handle(), crate::sys_umbrella::#cname)
                            .ok_and_then(|dimensions| {
                                let mut value_simple = vec![Default::default(); dimensions as usize];
                                suite.#fn_name_on_suite(self.sys_handle(), crate::sys_umbrella::#cname, &mut value_simple)
                                    .map_ok(|()| {
                                        let value_ref_iter = #simple_value_to_expressive_ref_quote;
                                        f(value_ref_iter)
                                    })
                            })
                    }
                })
            }
        }
    }
}

fn make_property_resetter(
    output: &mut proc_macro2::TokenStream,
    prop: &InputPropertyItem,
    cname: &syn::Ident,
) {
    let fn_name = syn::Ident::new(
        &format!(
            "reset_{}",
            prop.simple_name.to_string().trim_start_matches("r#")
        ),
        prop.simple_name.span(),
    );

    let doc_see_sys = utils::make_doc_see_sys(&[&cname.to_string()]);

    output.extend(
        quote! {
            #doc_see_sys
            ///
            /// ## Safety
            ///
            /// - `self.0` must be a valid handle of
            ///   [`crate::sys_umbrella::OfxPropertySetHandle`].
            /// - `suite` must be valid.
            pub unsafe fn #fn_name(&self, suite: &crate::low_plugin::suites::PropertySuiteV1) -> crate::low::InboundResult<()> {
                unsafe {
                    suite.prop_reset(self.sys_handle(), crate::sys_umbrella::#cname)
                }
            }
        }
    );
}

fn make_property_dimensions_getter(
    output: &mut proc_macro2::TokenStream,
    prop: &InputPropertyItem,
    cname: &syn::Ident,
) {
    let fn_name = syn::Ident::new(
        &format!(
            "len_{}",
            prop.simple_name.to_string().trim_start_matches("r#")
        ),
        prop.simple_name.span(),
    );

    let doc_see_sys = utils::make_doc_see_sys(&[&cname.to_string()]);

    output.extend(
        quote! {
            #doc_see_sys
            ///
            /// ## Safety
            ///
            /// - `self.0` must be a valid handle of
            ///   [`crate::sys_umbrella::OfxPropertySetHandle`].
            /// - `suite` must be valid.
            pub unsafe fn #fn_name(&self, suite: &crate::low_plugin::suites::PropertySuiteV1) -> crate::low::InboundResult<::std::ffi::c_int> {
                unsafe {
                    suite.prop_get_dimension(self.sys_handle(), crate::sys_umbrella::#cname)
                }
            }
        }
    );
}

impl ExpressiveType {
    fn make_impl_setter_presets(&self) -> Vec<Box<dyn ImplSetterPreset>> {
        match self {
            ExpressiveType::Int(_) => vec![Box::new(ImplAccessorsPresetInt)],
            ExpressiveType::Double(_) => vec![Box::new(ImplAccessorsPresetDouble)],
            ExpressiveType::Enum(_, name) => {
                vec![Box::new(ImplAccessorsPresetEnum { name: name.clone() })]
            }
            ExpressiveType::Bool(_) => vec![Box::new(ImplAccessorsPresetBool)],
            ExpressiveType::String(_) => vec![Box::new(ImplAccessorsPresetString)],
            ExpressiveType::Pointer(_) => vec![Box::new(ImplAccessorsPresetPointer)],
        }
    }
    fn make_impl_getter_presets(&self) -> Vec<Box<dyn ImplGetterPreset>> {
        match self {
            ExpressiveType::Int(_) => vec![Box::new(ImplAccessorsPresetInt)],
            ExpressiveType::Double(_) => vec![Box::new(ImplAccessorsPresetDouble)],
            ExpressiveType::Enum(_, name) => {
                vec![
                    Box::new(ImplAccessorsPresetEnum { name: name.clone() }),
                    Box::new(ImplGetterPresetEnumKnown { name: name.clone() }),
                    Box::new(ImplGetterPresetEnumOwned { name: name.clone() }),
                ]
            }
            ExpressiveType::Bool(_) => vec![Box::new(ImplAccessorsPresetBool)],
            ExpressiveType::String(_) => vec![
                Box::new(ImplAccessorsPresetString),
                Box::new(ImplGetterPresetStringOwned),
            ],
            ExpressiveType::Pointer(_) => vec![Box::new(ImplAccessorsPresetPointer)],
        }
    }
    fn make_impl_getter_and_then_presets(&self) -> Vec<Box<dyn ImplGetterAndThenPreset>> {
        match self {
            ExpressiveType::Int(_) => vec![],
            ExpressiveType::Double(_) => vec![],
            ExpressiveType::Enum(_, name) => {
                vec![Box::new(ImplGetterAndThenPresetEnum { name: name.clone() })]
            }
            ExpressiveType::Bool(_) => vec![],
            ExpressiveType::String(_) => vec![Box::new(ImplGetterAndThenPresetString)],
            ExpressiveType::Pointer(_) => vec![],
        }
    }
}

trait ImplSetterPreset {
    /// Determines which setter functions on
    /// [`openfx::low_plugin::suites::PropertySuiteV1`] to use, by adding a
    /// suffix to the simple type's name if the returned value is `Some`.
    ///
    /// For example, if the simple type is
    /// [`crate::common::OpenFXTypeSimple::String`], the setter functions would
    /// normally be `prop_set_string{,_at,_array,_n}`, but if this function
    /// returns `Some("ptr")`, the setter functions become
    /// `prop_set_string_ptr{,_at,_array,_n}`.
    fn simple_type_suffix(&self) -> Option<&'static str> {
        None
    }
    /// Determines what the setter function added by this preset should be
    /// called. If the returned value is `Some`, a suffix is appended to the
    /// setter function's name.
    fn fn_name_suffix(&self) -> Option<&'static str> {
        None
    }
    fn additional_safety_doc(&self) -> Option<proc_macro2::TokenStream> {
        None
    }
    /// The expressive type used in the `low` layer, i.e., the type of the value
    /// passed to the setter function that this preset adds.
    fn expressive_type(&self, ident: &syn::Ident) -> proc_macro2::TokenStream;
    /// A quote of the expression that converts the expressive type into the
    /// simple type.
    ///
    /// Returning `None` means that the two types are identical, therefore no
    /// conversion is needed.
    fn expressive_type_to_simple_type(
        &self,
        _expressive_val: proc_macro2::TokenStream,
    ) -> Option<proc_macro2::TokenStream> {
        None
    }
}

trait ImplGetterPreset {
    /// See [`ImplSetterPreset::simple_type_suffix`].
    fn simple_type_suffix(&self) -> Option<&'static str> {
        None
    }
    /// See [`ImplSetterPreset::fn_name_suffix`].
    fn fn_name_suffix(&self) -> Option<&'static str> {
        None
    }
    fn additional_safety_doc(&self) -> Option<proc_macro2::TokenStream> {
        None
    }
    #[expect(unused)]
    fn simple_type(&self) -> SimpleType;
    /// The expressive type used in the `low` layer, i.e., the type of the value
    /// retrieved from the getter function that this preset adds.
    fn expressive_type(&self, ident: &syn::Ident) -> proc_macro2::TokenStream;
    /// A quote of the expression that converts the simple type into the
    /// expressive type.
    ///
    /// Returning `None` means that the two types are identical, therefore no
    /// conversion is needed.
    fn simple_type_to_expressive_type(
        &self,
        _simple_val: proc_macro2::TokenStream,
    ) -> Option<proc_macro2::TokenStream> {
        None
    }
}

trait ImplGetterAndThenPreset {
    /// See [`ImplSetterPreset::simple_type_suffix`].
    fn simple_type_suffix(&self) -> Option<&'static str> {
        None
    }
    fn additional_safety_doc(
        &self,
        _container_type: &MonomorphizedContainerType,
    ) -> Option<proc_macro2::TokenStream> {
        None
    }
    fn simple_type(&self) -> SimpleType;
    /// A type holding a reference to the expressive type used in the `low`
    /// layer, i.e., the type of the value retrieved from the getter function
    /// that this preset adds.
    fn expressive_ref_type(
        &self,
        ident: &syn::Ident,
        lifetime: Option<&syn::Lifetime>,
    ) -> proc_macro2::TokenStream;
    /// A quote of the expression that converts the simple type into the
    /// reference of the expressive type.
    ///
    /// Returning `None` means that the two types are identical, therefore no
    /// conversion is needed.
    fn simple_type_to_expressive_ref_type(
        &self,
        _simple_val: proc_macro2::TokenStream,
    ) -> Option<proc_macro2::TokenStream> {
        None
    }
}

struct ImplAccessorsPresetInt;
impl ImplAccessorsPresetInt {
    fn expressive_type(&self, ident: &syn::Ident) -> proc_macro2::TokenStream {
        let c_int = quote_spanned! { ident.span() => c_int };
        quote! { ::std::ffi::#c_int }
    }
}
impl ImplSetterPreset for ImplAccessorsPresetInt {
    fn expressive_type(&self, ident: &syn::Ident) -> proc_macro2::TokenStream {
        self.expressive_type(ident)
    }
}
impl ImplGetterPreset for ImplAccessorsPresetInt {
    fn simple_type(&self) -> SimpleType {
        SimpleType::new_int()
    }
    fn expressive_type(&self, ident: &syn::Ident) -> proc_macro2::TokenStream {
        self.expressive_type(ident)
    }
}

struct ImplAccessorsPresetDouble;
impl ImplAccessorsPresetDouble {
    fn expressive_type(&self, ident: &syn::Ident) -> proc_macro2::TokenStream {
        let f64 = quote_spanned! { ident.span() => f64 };
        quote! { ::std::primitive::#f64 }
    }
}
impl ImplSetterPreset for ImplAccessorsPresetDouble {
    fn expressive_type(&self, ident: &syn::Ident) -> proc_macro2::TokenStream {
        self.expressive_type(ident)
    }
}
impl ImplGetterPreset for ImplAccessorsPresetDouble {
    fn simple_type(&self) -> SimpleType {
        SimpleType::new_double()
    }
    fn expressive_type(&self, ident: &syn::Ident) -> proc_macro2::TokenStream {
        self.expressive_type(ident)
    }
}

struct ImplAccessorsPresetBool;
impl ImplAccessorsPresetBool {
    fn expressive_type(&self, ident: &syn::Ident) -> proc_macro2::TokenStream {
        let bool = quote_spanned! { ident.span() => bool };
        quote! { ::std::primitive::#bool }
    }
}
impl ImplSetterPreset for ImplAccessorsPresetBool {
    fn expressive_type(&self, ident: &syn::Ident) -> proc_macro2::TokenStream {
        self.expressive_type(ident)
    }
    fn expressive_type_to_simple_type(
        &self,
        expressive_val: proc_macro2::TokenStream,
    ) -> Option<proc_macro2::TokenStream> {
        Some(quote! { #expressive_val as ::std::ffi::c_int })
    }
}
impl ImplGetterPreset for ImplAccessorsPresetBool {
    fn simple_type(&self) -> SimpleType {
        SimpleType::new_int()
    }
    fn expressive_type(&self, ident: &syn::Ident) -> proc_macro2::TokenStream {
        self.expressive_type(ident)
    }
    fn simple_type_to_expressive_type(
        &self,
        simple_val: proc_macro2::TokenStream,
    ) -> Option<proc_macro2::TokenStream> {
        Some(quote! { #simple_val != 0 })
    }
}

struct ImplAccessorsPresetPointer;
impl ImplAccessorsPresetPointer {
    fn expressive_type(&self, ident: &syn::Ident) -> proc_macro2::TokenStream {
        let c_void = quote_spanned! { ident.span() => c_void };
        quote! { ::std::option::Option<::std::ptr::NonNull<::std::ffi::#c_void>> }
    }
}
impl ImplSetterPreset for ImplAccessorsPresetPointer {
    fn expressive_type(&self, ident: &syn::Ident) -> proc_macro2::TokenStream {
        self.expressive_type(ident)
    }
}
impl ImplGetterPreset for ImplAccessorsPresetPointer {
    fn additional_safety_doc(&self) -> Option<proc_macro2::TokenStream> {
        Some(quote! {
            /// The lifetime of the retrieved pointer(s) is controlled by the
            /// host.
        })
    }
    fn simple_type(&self) -> SimpleType {
        SimpleType::new_pointer()
    }
    fn expressive_type(&self, ident: &syn::Ident) -> proc_macro2::TokenStream {
        self.expressive_type(ident)
    }
}

struct ImplAccessorsPresetString;
impl ImplAccessorsPresetString {
    const SIMPLE_TYPE_SUFFIX: Option<&'static str> = Some("ptr");
}
impl ImplSetterPreset for ImplAccessorsPresetString {
    fn simple_type_suffix(&self) -> Option<&'static str> {
        Self::SIMPLE_TYPE_SUFFIX
    }
    fn expressive_type(&self, ident: &syn::Ident) -> proc_macro2::TokenStream {
        let cstr = quote_spanned! { ident.span() => CStr };
        quote! { ::std::option::Option<&::std::ffi::#cstr> }
    }
    fn expressive_type_to_simple_type(
        &self,
        expressive_val: proc_macro2::TokenStream,
    ) -> Option<proc_macro2::TokenStream> {
        Some(
            quote! { #expressive_val.and_then(|s| ::std::ptr::NonNull::new(s.as_ptr() as *mut _)) },
        )
    }
}
impl ImplGetterPreset for ImplAccessorsPresetString {
    fn simple_type_suffix(&self) -> Option<&'static str> {
        Self::SIMPLE_TYPE_SUFFIX
    }
    fn additional_safety_doc(&self) -> Option<proc_macro2::TokenStream> {
        Some(quote! {
            /// The lifetime of the retrieved string(s) is controlled by the
            /// host.
        })
    }
    fn simple_type(&self) -> SimpleType {
        SimpleType::new_string()
    }
    fn expressive_type(&self, ident: &syn::Ident) -> proc_macro2::TokenStream {
        let c_char = quote_spanned! { ident.span() => c_char };
        quote! { ::std::option::Option<::std::ptr::NonNull<::std::ffi::#c_char>> }
    }
}

struct ImplGetterPresetStringOwned;
impl ImplGetterPreset for ImplGetterPresetStringOwned {
    fn simple_type_suffix(&self) -> Option<&'static str> {
        ImplAccessorsPresetString::SIMPLE_TYPE_SUFFIX
    }
    fn fn_name_suffix(&self) -> Option<&'static str> {
        Some("owned")
    }
    fn simple_type(&self) -> SimpleType {
        SimpleType::new_string()
    }
    fn expressive_type(&self, ident: &syn::Ident) -> proc_macro2::TokenStream {
        let cstring = quote_spanned! { ident.span() => CString };
        quote! { ::std::option::Option<::std::ffi::#cstring> }
    }
    fn simple_type_to_expressive_type(
        &self,
        simple_val: proc_macro2::TokenStream,
    ) -> Option<proc_macro2::TokenStream> {
        Some(
            quote! { #simple_val.map(|s| unsafe { ::std::ffi::CStr::from_ptr(s.as_ptr()).to_owned() }) },
        )
    }
}

struct ImplGetterAndThenPresetString;
impl ImplGetterAndThenPresetString {
    fn additional_safety_doc_according_to_the_openfx_reference() -> proc_macro2::TokenStream {
        quote! {
            /// [According to the OpenFX reference](https://openfx.readthedocs.io/en/main/Reference/ofxCoreAPI.html):
            /// > The scope of the \[value\] string’s validity is until the next
            /// > OFX API function is called.
        }
    }
}
impl ImplGetterAndThenPreset for ImplGetterAndThenPresetString {
    fn simple_type_suffix(&self) -> Option<&'static str> {
        ImplAccessorsPresetString::SIMPLE_TYPE_SUFFIX
    }
    fn additional_safety_doc(
        &self,
        container_type: &MonomorphizedContainerType,
    ) -> Option<proc_macro2::TokenStream> {
        let additional_safety_doc_according_to_the_openfx_reference =
            Self::additional_safety_doc_according_to_the_openfx_reference();
        match container_type {
            MonomorphizedContainerType::Scalar(_) => Some(quote! {
                /// The value passed to `f` is a value string managed by the
                /// host, therefore, host functions must not be called
                /// inside `f`.
                #additional_safety_doc_according_to_the_openfx_reference
            }),

            MonomorphizedContainerType::Array(_, _) | MonomorphizedContainerType::Slice(_) => {
                Some(quote! {
                    /// The values passed to `f` are value strings managed by
                    /// the host, therefore, host functions must not be called
                    /// inside `f`.
                    #additional_safety_doc_according_to_the_openfx_reference
                })
            }
        }
    }
    fn simple_type(&self) -> SimpleType {
        SimpleType::new_string()
    }
    fn expressive_ref_type(
        &self,
        ident: &syn::Ident,
        lifetime: Option<&syn::Lifetime>,
    ) -> proc_macro2::TokenStream {
        let cstr = quote_spanned! { ident.span() => CStr };
        let lifetime = lifetime.map_or_else(|| quote! {}, |lifetime| quote! { #lifetime });
        quote! { ::std::option::Option<&#lifetime ::std::ffi::#cstr> }
    }
    fn simple_type_to_expressive_ref_type(
        &self,
        simple_val: proc_macro2::TokenStream,
    ) -> Option<proc_macro2::TokenStream> {
        Some(quote! { #simple_val.map(|s| unsafe { ::std::ffi::CStr::from_ptr(s.as_ptr()) }) })
    }
}

struct ImplAccessorsPresetEnum {
    name: syn::Ident,
}
impl ImplAccessorsPresetEnum {
    const SIMPLE_TYPE_SUFFIX: Option<&'static str> = ImplAccessorsPresetString::SIMPLE_TYPE_SUFFIX;
}
impl ImplSetterPreset for ImplAccessorsPresetEnum {
    fn simple_type_suffix(&self) -> Option<&'static str> {
        Self::SIMPLE_TYPE_SUFFIX
    }
    fn expressive_type(&self, ident: &syn::Ident) -> proc_macro2::TokenStream {
        let name = &self.name;
        let known = quote_spanned! { ident.span() => crate::low::enums::#name };
        quote! { crate::low_plugin::property_sets::EnumPropertyPtr<#known> }
    }
    fn expressive_type_to_simple_type(
        &self,
        expressive_val: proc_macro2::TokenStream,
    ) -> Option<proc_macro2::TokenStream> {
        Some(quote! { #expressive_val.as_ptr() })
    }
}
impl ImplGetterPreset for ImplAccessorsPresetEnum {
    fn simple_type_suffix(&self) -> Option<&'static str> {
        Self::SIMPLE_TYPE_SUFFIX
    }
    fn simple_type(&self) -> SimpleType {
        SimpleType::new_string()
    }
    fn expressive_type(&self, ident: &syn::Ident) -> proc_macro2::TokenStream {
        let name = &self.name;
        let known = quote_spanned! { ident.span() => crate::low::enums::#name };
        quote! { crate::low_plugin::property_sets::LosslessEnumProperty<#known> }
    }
    fn simple_type_to_expressive_type(
        &self,
        simple_val: proc_macro2::TokenStream,
    ) -> Option<proc_macro2::TokenStream> {
        let name = &self.name;
        let known = quote_spanned! { name.span() => crate::low::enums::#name };
        Some(
            quote! { unsafe { crate::low_plugin::property_sets::LosslessEnumProperty::<#known>::from_ptr(#simple_val) } },
        )
    }
}

struct ImplGetterAndThenPresetEnum {
    name: syn::Ident,
}
impl ImplGetterAndThenPreset for ImplGetterAndThenPresetEnum {
    fn simple_type_suffix(&self) -> Option<&'static str> {
        ImplAccessorsPresetString::SIMPLE_TYPE_SUFFIX
    }
    fn additional_safety_doc(
        &self,
        container_type: &MonomorphizedContainerType,
    ) -> Option<proc_macro2::TokenStream> {
        let additional_safety_doc_according_to_the_openfx_reference =
            ImplGetterAndThenPresetString::additional_safety_doc_according_to_the_openfx_reference(
            );
        match container_type {
            MonomorphizedContainerType::Scalar(_) => Some(quote! {
                /// If the unknown variant, which internally holds a value
                /// string managed by the host, is involved, host functions must
                /// not be called inside `f`.
                #additional_safety_doc_according_to_the_openfx_reference
            }),
            MonomorphizedContainerType::Array(_, _) => Some(quote! {
                /// If the unknown variants, which internally hold value strings
                /// managed by the host, are involved, host functions must not
                /// be called inside `f`.
                #additional_safety_doc_according_to_the_openfx_reference
            }),
            MonomorphizedContainerType::Slice(_) => Some(quote! {
                /// Host functions must not be called inside `f` if either:
                /// - The unknown variants, which internally hold value strings
                ///   managed by the host, are involved;
                /// - The provided iterator argument has not been consumed
                ///   beforehand.
                #additional_safety_doc_according_to_the_openfx_reference
            }),
        }
    }
    fn simple_type(&self) -> SimpleType {
        SimpleType::new_string()
    }
    fn expressive_ref_type(
        &self,
        ident: &syn::Ident,
        lifetime: Option<&syn::Lifetime>,
    ) -> proc_macro2::TokenStream {
        let name = &self.name;
        let known = quote_spanned! { ident.span() => crate::low::enums::#name };
        let lifetime = lifetime.map_or_else(|| quote! { '_ }, |lifetime| quote! { #lifetime });
        quote! { crate::low_plugin::property_sets::LosslessEnumPropertyRef<#lifetime, #known> }
    }
    fn simple_type_to_expressive_ref_type(
        &self,
        simple_val: proc_macro2::TokenStream,
    ) -> Option<proc_macro2::TokenStream> {
        let name = &self.name;
        let known = quote_spanned! { name.span() => crate::low::enums::#name };
        Some(
            quote! { unsafe { crate::low_plugin::property_sets::LosslessEnumPropertyRef::<'_, #known>::from_ptr(#simple_val) } },
        )
    }
}

struct ImplGetterPresetEnumKnown {
    name: syn::Ident,
}
impl ImplGetterPreset for ImplGetterPresetEnumKnown {
    fn simple_type_suffix(&self) -> Option<&'static str> {
        ImplAccessorsPresetString::SIMPLE_TYPE_SUFFIX
    }
    fn fn_name_suffix(&self) -> Option<&'static str> {
        Some("known")
    }
    fn simple_type(&self) -> SimpleType {
        SimpleType::new_string()
    }
    fn expressive_type(&self, ident: &syn::Ident) -> proc_macro2::TokenStream {
        let name = &self.name;
        let known = quote_spanned! { ident.span() => crate::low::enums::#name };
        quote! { ::std::option::Option<#known> }
    }
    fn simple_type_to_expressive_type(
        &self,
        simple_val: proc_macro2::TokenStream,
    ) -> Option<proc_macro2::TokenStream> {
        let name = &self.name;
        let known = quote_spanned! { name.span() => crate::low::enums::#name };
        Some(
            quote! { unsafe { #simple_val.and_then(|simple_val| <#known as crate::low_plugin::property_sets::KnownEnumProperty>::try_from_ptr(simple_val)) } },
        )
    }
}

struct ImplGetterPresetEnumOwned {
    name: syn::Ident,
}
impl ImplGetterPreset for ImplGetterPresetEnumOwned {
    fn simple_type_suffix(&self) -> Option<&'static str> {
        ImplAccessorsPresetString::SIMPLE_TYPE_SUFFIX
    }
    fn fn_name_suffix(&self) -> Option<&'static str> {
        Some("owned")
    }
    fn simple_type(&self) -> SimpleType {
        SimpleType::new_string()
    }
    fn expressive_type(&self, ident: &syn::Ident) -> proc_macro2::TokenStream {
        let name = &self.name;
        let known = quote_spanned! { ident.span() => crate::low::enums::#name };
        quote! { crate::low_plugin::property_sets::LosslessEnumPropertyOwned<#known> }
    }
    fn simple_type_to_expressive_type(
        &self,
        simple_val: proc_macro2::TokenStream,
    ) -> Option<proc_macro2::TokenStream> {
        let name = &self.name;
        let known = quote_spanned! { name.span() => crate::low::enums::#name };
        Some(
            quote! { unsafe { crate::low_plugin::property_sets::LosslessEnumPropertyOwned::<#known>::from_ptr(#simple_val) } },
        )
    }
}

enum MonomorphizedContainerType {
    Scalar(ExpressiveType),
    Array(ExpressiveType, usize),
    Slice(ExpressiveType),
}

impl MonomorphizedContainerType {
    fn element_type(&self) -> &ExpressiveType {
        match self {
            Self::Scalar(ty) => ty,
            Self::Array(ty, _) => ty,
            Self::Slice(ty) => ty,
        }
    }

    fn as_name_suffix(&self) -> &str {
        match self {
            Self::Scalar(_) => "",
            Self::Array(_, _) => "_array",
            Self::Slice(_) => "_n",
        }
    }
}

impl InputContainerType {
    fn monomorphize(
        &self,
        m: &InputPropertySetMonomorphization,
        ident: &syn::Ident,
    ) -> Result<MonomorphizedContainerType, syn::Error> {
        match self {
            InputContainerType::Scalar(ty) | InputContainerType::Slice(ty) => {
                let Some(m_ty) = &m.ty else {
                    return Err(syn::Error::new_spanned(
                        ident,
                        "Properites on typeless parameters cannot be monomorphized.",
                    ));
                };
                let ty = match m_ty.element_type {
                    ParameterElementType::Int(_) => ty.int.clone().map(ExpressiveType::Int),
                    ParameterElementType::Double(_) => {
                        ty.double.clone().map(ExpressiveType::Double)
                    }
                    ParameterElementType::String(_) => {
                        ty.string.clone().map(ExpressiveType::String)
                    }
                    ParameterElementType::Pointer(_) => {
                        ty.pointer.clone().map(ExpressiveType::Pointer)
                    }
                    ParameterElementType::Bool(_) => ty
                        .bool
                        .as_ref()
                        .or(ty.int.as_ref())
                        .cloned()
                        .map(ExpressiveType::Bool),
                };
                let Some(ty) = ty else {
                    return Err(syn::Error::new_spanned(
                        ident,
                        format!(
                            "This generic property cannot be monomorphized as {}",
                            m_ty.element_type
                        ),
                    ));
                };
                if matches!(self, InputContainerType::Scalar(_)) || m_ty.dimensions == 1 {
                    Ok(MonomorphizedContainerType::Scalar(ty))
                } else {
                    Ok(MonomorphizedContainerType::Array(ty, m_ty.dimensions))
                }
            }
            InputContainerType::Array(..) => Err(syn::Error::new_spanned(
                ident,
                "Monomorphization for array properties is currently not supported.",
            )),
        }
    }

    fn only(&self) -> Result<Option<MonomorphizedContainerType>, syn::Error> {
        let ty = match self {
            InputContainerType::Scalar(ty) if let Some(ty) = ty.only() => {
                Some(MonomorphizedContainerType::Scalar(ty))
            }
            InputContainerType::Array(ty, d) if let Some(ty) = ty.only() => {
                if *d == 1 {
                    return Err(syn::Error::new_spanned(
                        ty.ident(),
                        "Consider using a scalar instead, since the array is 1D.",
                    ));
                }
                Some(MonomorphizedContainerType::Array(ty, *d))
            }
            InputContainerType::Slice(ty) if let Some(ty) = ty.only() => {
                Some(MonomorphizedContainerType::Slice(ty))
            }
            _ => None,
        };
        Ok(ty)
    }
}
