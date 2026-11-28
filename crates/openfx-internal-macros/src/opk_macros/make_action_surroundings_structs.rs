use proc_macro::TokenStream;
use quote::quote;

use crate::shared::utils;

pub fn make_action_surroundings_structs(attr: TokenStream, item: TokenStream) -> TokenStream {
    if let Err(error) = utils::err_if_attribute_is_not_empty(attr) {
        return error;
    }

    let input = syn::parse_macro_input!(item as Input);

    let mut output = proc_macro2::TokenStream::new();

    for s in input.structs {
        let struct_name = &s.name;

        if s.is_empty() {
            output.extend(quote! {
                pub type #struct_name<'a> = BaseActionSurroundings<'a>;
            });
            continue;
        }

        struct Field {
            definition: proc_macro2::TokenStream,
            constructor_parameter: proc_macro2::TokenStream,
            construction_item: proc_macro2::TokenStream,
        }

        let mut fields = vec![Field {
            definition: quote! { base: &'a BaseActionSurroundings<'a> },
            constructor_parameter: quote! { base: &'a BaseActionSurroundings<'a> },
            construction_item: quote! { base },
        }];
        let mut impl_body = quote! {
            pub fn host(&self) -> &Host {
                self.base.host()
            }
            pub fn sys_handle(&self) -> *const c_void {
                self.base.sys_handle()
            }
            pub fn sys_in_args(&self) -> *mut OfxPropertySetStruct {
                self.base.sys_in_args()
            }
            pub fn sys_out_args(&self) -> *mut OfxPropertySetStruct {
                self.base.sys_out_args()
            }
        };

        if let Some(handle) = &s.handle {
            let InputStructHandleItem { name, type_name } = handle;
            let low_name = syn::Ident::new(&format!("low_{name}"), name.span());
            fields.push(Field {
                definition: quote! { #low_name: &'a openfx::low_plugin::objects::#type_name },
                constructor_parameter: quote! { low_handle: &'a openfx::low_plugin::objects::#type_name },
                construction_item: quote! { #low_name: low_handle },
            });
            impl_body.extend(quote! {
                pub fn #low_name(&self) -> &openfx::low_plugin::objects::#type_name {
                    self.#low_name
                }
            });
        }

        if let Some(InputStructHArgsItem { name, type_name }) = &s.in_args {
            let low_name = syn::Ident::new("low_in_args", name.span());
            fields.push(Field {
                definition: quote! { #low_name: &'a openfx::low_plugin::actions::image_effect::#type_name },
                constructor_parameter: quote! { #low_name: &'a openfx::low_plugin::actions::image_effect::#type_name },
                construction_item: quote! { #low_name },
            });
            impl_body.extend(quote! {
                pub fn #low_name(&self) -> &openfx::low_plugin::actions::image_effect::#type_name {
                    self.#low_name
                }
            });
        }

        if let Some(InputStructHArgsItem { name, type_name }) = &s.out_args {
            let low_name = syn::Ident::new("low_out_args", name.span());
            fields.push(Field {
                definition: quote! { #low_name: &'a openfx::low_plugin::actions::image_effect::#type_name },
                constructor_parameter: quote! { #low_name: &'a openfx::low_plugin::actions::image_effect::#type_name },
                construction_item: quote! { #low_name },
            });
            impl_body.extend(quote! {
                pub fn #low_name(&self) -> &openfx::low_plugin::actions::image_effect::#type_name {
                    self.#low_name
                }
            });
        }

        let field_definitions = fields.iter().map(|f| &f.definition);
        let constructor_parameters = fields.iter().map(|f| &f.constructor_parameter);
        let construction_items = fields.iter().map(|f| &f.construction_item);

        output.extend(quote! {
            pub struct #struct_name<'a> {
                #( #field_definitions, )*
            }
            impl<'a> #struct_name<'a> {
                pub fn new( #( #constructor_parameters, )* ) -> Self {
                    Self {
                        #( #construction_items, )*
                    }
                }
                #impl_body
            }
        });
    }

    output.into()
}

struct Input {
    structs: Vec<InputStruct>,
}

impl syn::parse::Parse for Input {
    fn parse(input: syn::parse::ParseStream) -> syn::Result<Self> {
        let content = utils::extract_dummy_mod_content(input)?;

        let mut structs = Vec::new();
        while !content.is_empty() {
            structs.push(content.parse()?);
        }
        Ok(Input { structs })
    }
}

struct InputStruct {
    name: syn::Ident,
    handle: Option<InputStructHandleItem>,
    in_args: Option<InputStructHArgsItem>,
    out_args: Option<InputStructHArgsItem>,
}

impl syn::parse::Parse for InputStruct {
    fn parse(input: syn::parse::ParseStream) -> syn::Result<Self> {
        let _: syn::Token![struct] = input.parse()?;
        let name: syn::Ident = input.parse()?;

        let mut s = InputStruct {
            name,
            handle: None,
            in_args: None,
            out_args: None,
        };

        if input.peek(syn::Token![;]) {
            let _: syn::Token![;] = input.parse()?;
            return Ok(s);
        }

        let body;
        let _ = syn::braced!(body in input);

        while !body.is_empty() {
            if utils::peek_attribute(&body, "handle") {
                if s.handle.is_some() {
                    return Err(body.error("duplicate field for `handle`"));
                }
                s.handle = Some(body.parse()?);
            } else {
                let name: syn::Ident = body.parse()?;
                if name == "in_args" {
                    if s.in_args.is_some() {
                        return Err(body.error("duplicate `in_args` field"));
                    }

                    let _: syn::Token![:] = body.parse()?;
                    let type_name: syn::Type = body.parse()?;
                    s.in_args = Some(InputStructHArgsItem { name, type_name });
                } else if name == "out_args" {
                    if s.out_args.is_some() {
                        return Err(body.error("duplicate `out_args` field"));
                    }

                    let _: syn::Token![:] = body.parse()?;
                    let type_name: syn::Type = body.parse()?;
                    s.out_args = Some(InputStructHArgsItem { name, type_name });
                } else {
                    return Err(body.error(format!("unexpected field `{name}`")));
                }

                if !body.is_empty() {
                    let _: syn::Token![,] = body.parse()?;
                }
            }
        }

        Ok(s)
    }
}

impl InputStruct {
    fn is_empty(&self) -> bool {
        self.handle.is_none() && self.in_args.is_none() && self.out_args.is_none()
    }
}

struct InputStructHandleItem {
    name: syn::Ident,
    type_name: syn::Type,
}

impl syn::parse::Parse for InputStructHandleItem {
    fn parse(input: syn::parse::ParseStream) -> syn::Result<Self> {
        input.parse::<syn::Token![#]>()?;
        let meta_content;
        syn::bracketed!(meta_content in input);
        let attr_name = meta_content.parse::<syn::Ident>()?;
        if attr_name != "handle" {
            return Err(syn::Error::new_spanned(attr_name, "expected `handle`"));
        }
        if !meta_content.is_empty() {
            return Err(meta_content.error("unexpected tokens in `handle` attribute"));
        }

        let name: syn::Ident = input.parse()?;
        let _: syn::Token![:] = input.parse()?;
        let type_name: syn::Type = input.parse()?;

        if !input.is_empty() {
            let _: syn::Token![,] = input.parse()?;
        }

        Ok(InputStructHandleItem { name, type_name })
    }
}

struct InputStructHArgsItem {
    name: syn::Ident,
    type_name: syn::Type,
}
