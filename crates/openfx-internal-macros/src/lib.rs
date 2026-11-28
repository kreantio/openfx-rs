mod common;
mod low_macros;
mod opk_macros;
mod utils;

extern crate proc_macro;
use proc_macro::TokenStream;

#[proc_macro_attribute]
pub fn low_make_property_enums(attr: TokenStream, item: TokenStream) -> TokenStream {
    low_macros::make_property_enums::make_property_enums(attr, item)
}

#[proc_macro_attribute]
pub fn low_make_property_set_structs(attr: TokenStream, item: TokenStream) -> TokenStream {
    low_macros::make_property_set_structs::make_property_set_structs(attr, item)
}

#[proc_macro_attribute]
pub fn low_make_property_enums_from_c(attr: TokenStream, item: TokenStream) -> TokenStream {
    low_macros::make_property_enums_from_c::make_property_enums_from_c(attr, item)
}

#[proc_macro_attribute]
pub fn low_make_action_enum(attr: TokenStream, item: TokenStream) -> TokenStream {
    low_macros::make_action_enum::make_action_enum(attr, item)
}

#[proc_macro]
pub fn low_make_suite_struct(tokens: TokenStream) -> TokenStream {
    low_macros::make_suite_struct::make_suite_struct(tokens)
}

#[proc_macro]
pub fn low_make_object_struct(tokens: TokenStream) -> TokenStream {
    low_macros::make_object_struct::make_object_struct(tokens)
}

#[proc_macro_attribute]
pub fn low_make_parameter_types(attr: TokenStream, item: TokenStream) -> TokenStream {
    low_macros::make_parameter_types::make_parameter_types(attr, item)
}

#[proc_macro_attribute]
pub fn low_impl_param_set_descriptor(attr: TokenStream, item: TokenStream) -> TokenStream {
    low_macros::impl_param_set_descriptor::impl_param_set_descriptor(attr, item)
}

#[proc_macro_attribute]
pub fn low_impl_param_set_instance(attr: TokenStream, item: TokenStream) -> TokenStream {
    low_macros::impl_param_set_instance::impl_param_set_instance(attr, item)
}

#[proc_macro_attribute]
pub fn low_impl_suite(attr: TokenStream, item: TokenStream) -> TokenStream {
    low_macros::impl_suite::impl_suite(attr, item)
}

#[proc_macro_attribute]
pub fn opk_make_action_surroundings_structs(attr: TokenStream, item: TokenStream) -> TokenStream {
    opk_macros::make_action_surroundings_structs::make_action_surroundings_structs(attr, item)
}
