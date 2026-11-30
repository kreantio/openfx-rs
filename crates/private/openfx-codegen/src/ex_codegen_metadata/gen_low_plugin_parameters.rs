use std::{
    collections::{BTreeSet, HashSet},
    path::Path,
};

use quote::quote;

use openfx_codegen_config::{CodegenConfig, CodegenConfigParameterMappingEntryType};

use crate::{
    ex_codegen_metadata::common::{
        PropertyNames, process_property_set, process_property_set_definitions,
    },
    input_metadata::InputMetadata,
    utils::{new_ident, to_snake_case},
};

pub fn gen_low_plugin_parameters(
    config: &CodegenConfig,
    output_file: &Path,
    metadata: &InputMetadata,
) -> Result<(), Box<dyn std::error::Error>> {
    let mut output = proc_macro2::TokenStream::new();

    {
        let output_make_structs = process_make_parameter_structs(config)?;
        output.extend(output_make_structs);
    }
    {
        let output_property_sets = process_parameter_property_sets(config, metadata)?;
        output.extend(output_property_sets);
    }
    {
        let output_impl = process_impl_param_set_descriptor(config)?;
        output.extend(output_impl);
    }

    std::fs::write(output_file, output.to_string())?;

    Ok(())
}

fn process_make_parameter_structs(
    config: &CodegenConfig,
) -> Result<proc_macro2::TokenStream, Box<dyn std::error::Error>> {
    let mut output_inner = proc_macro2::TokenStream::new();

    for (parameter_type_name, entry) in &config.parameters.mapping {
        let ty = entry.r#type.as_ref().map(quote_type);
        let struct_name = new_ident(format!("Param{parameter_type_name}"));

        let mut meta_args: Vec<proc_macro2::TokenStream> = vec![];
        if entry.flags.is_derivable {
            meta_args.push(quote! { derivable });
        }
        if entry.flags.is_integrable {
            meta_args.push(quote! { integrable });
        }

        let attr = if meta_args.is_empty() {
            quote! { #[param_type] }
        } else {
            quote! { #[param_type( #( #meta_args ),* )] }
        };

        if let Some(ty) = &ty {
            output_inner.extend(quote! {
                #attr
                struct #struct_name(#ty);
            });
        } else {
            output_inner.extend(quote! {
                #attr
                struct #struct_name;
            });
        }
    }

    Ok(quote! {
        #[openfx_internal_macros::low_make_parameter_types]
        mod __ {
            #output_inner
        }
    })
}

fn process_parameter_property_sets(
    config: &CodegenConfig,
    metadata: &InputMetadata,
) -> Result<proc_macro2::TokenStream, Box<dyn std::error::Error>> {
    let mut output_inner = proc_macro2::TokenStream::new();

    let mut used_refs: HashSet<String> = HashSet::new();

    for (parameter_type_name, entry) in &config.parameters.mapping {
        let Some(set) = metadata.raw.propset_map.get(&entry.property_set) else {
            return Err(format!("Missing property set: {}", entry.property_set).into());
        };

        let set_name = format!("Param{parameter_type_name}");

        let mut extra_meta_args: Vec<proc_macro2::TokenStream> = vec![];

        used_refs.extend(set.props_refs.iter().cloned());
        let refs = set.props_refs.iter().map(new_ident).collect::<Vec<_>>();

        let mut m_allow_list: BTreeSet<String> = BTreeSet::new();
        for prop_name in set.props.keys() {
            if config.parameters.generic_properties.contains(prop_name) {
                m_allow_list.insert(prop_name.clone());
            }
        }
        for ref_name in &set.props_refs {
            let Some(def) = metadata.raw.propsetdef_map.get(ref_name) else {
                return Err(format!("Missing propsetdef: {ref_name}").into());
            };
            for prop_name in def.props.keys() {
                if config.parameters.generic_properties.contains(prop_name) {
                    m_allow_list.insert(prop_name.clone());
                }
            }
        }
        {
            let ty = if let Some(ty) = &entry.r#type {
                let el_ty = quote_element_type(&ty.element_type);
                let dim =
                    syn::LitInt::new(&ty.dimensions.to_string(), proc_macro2::Span::call_site());
                quote! { #el_ty, dim = #dim }
            } else {
                tracing::warn!(
                    "Valueless parameter type `{}`'s property set has generic properties: {}",
                    parameter_type_name,
                    m_allow_list.iter().cloned().collect::<Vec<_>>().join(", ")
                );
                quote! { None }
            };

            let mut m_allow_list_idents: Vec<syn::Ident> = vec![];
            for cname in &m_allow_list {
                let mut names = PropertyNames::new(cname);
                m_allow_list_idents.push(new_ident(names.snake_name()?.as_str()));
            }
            extra_meta_args
                .push(quote! { monomorphization(type(#ty), allow_list(#(#m_allow_list_idents),*)) })
        }

        output_inner.extend(process_property_set(
            metadata,
            &set_name,
            set,
            &refs,
            &extra_meta_args,
        )?);
    }

    if let Some(output_def) = process_property_set_definitions(metadata, &used_refs)? {
        output_inner.extend(output_def);
    }

    Ok(quote! {
        #[openfx_internal_macros::low_make_property_set_structs]
        mod __ {
            #output_inner
        }
    })
}

fn process_impl_param_set_descriptor(
    config: &CodegenConfig,
) -> Result<proc_macro2::TokenStream, Box<dyn std::error::Error>> {
    let mut output_inner_descriptor = proc_macro2::TokenStream::new();
    let mut output_inner_instance = proc_macro2::TokenStream::new();

    for parameter_type_name in config.parameters.mapping.keys() {
        let object_name = new_ident(format!("Param{parameter_type_name}"));
        let set_name = new_ident(format!("Param{parameter_type_name}PropertySet"));
        let type_key = new_ident(format!("kOfxParamType{parameter_type_name}"));

        let param_name_snake = to_snake_case(parameter_type_name);
        let param_define_fn_name = new_ident(format!("param_define_{param_name_snake}"));
        let param_get_handle_fn_name = new_ident(format!("param_get_handle_{param_name_snake}"));

        output_inner_descriptor.extend(quote! {
            #[param_define(#type_key)]
            fn #param_define_fn_name() -> #set_name;
        });
        output_inner_instance.extend(quote! {
            #[param_get_handle(#type_key)]
            fn #param_get_handle_fn_name() -> (#object_name, #set_name);
        });
    }

    Ok(quote! {
        #[openfx_internal_macros::low_impl_param_set_descriptor]
        impl ParamSetDescriptor{
            #output_inner_descriptor
        }
        #[openfx_internal_macros::low_impl_param_set_instance]
        impl ParamSetInstance {
            #output_inner_instance
        }
    })
}

fn quote_type(ty: &CodegenConfigParameterMappingEntryType) -> proc_macro2::TokenStream {
    let el_ty = quote_element_type(&ty.element_type);
    let dim = syn::LitInt::new(&ty.dimensions.to_string(), proc_macro2::Span::call_site());
    quote! { [#el_ty; #dim] }
}

fn quote_element_type(
    ty: &openfx_codegen_config::CodegenConfigParameterMappingEntryElementType,
) -> proc_macro2::TokenStream {
    match ty {
        openfx_codegen_config::CodegenConfigParameterMappingEntryElementType::Int => quote! { Int },
        openfx_codegen_config::CodegenConfigParameterMappingEntryElementType::Double => {
            quote! { Double }
        }
        openfx_codegen_config::CodegenConfigParameterMappingEntryElementType::String => {
            quote! { String }
        }
        openfx_codegen_config::CodegenConfigParameterMappingEntryElementType::Pointer => {
            quote! { Pointer }
        }
        openfx_codegen_config::CodegenConfigParameterMappingEntryElementType::Bool => {
            quote! { Bool }
        }
    }
}
