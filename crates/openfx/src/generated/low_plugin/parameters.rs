#[openfx_internal_macros::low_make_parameter_types]
mod __ {
    #[param_type]
    struct ParamBoolean([Bool; 1]);
    #[param_type]
    struct ParamBytes([Pointer; 1]);
    #[param_type]
    struct ParamChoice([Int; 1]);
    #[param_type]
    struct ParamCustom([String; 1]);
    #[param_type(derivable, integrable)]
    struct ParamDouble([Double; 1]);
    #[param_type(derivable, integrable)]
    struct ParamDouble2D([Double; 2]);
    #[param_type(derivable, integrable)]
    struct ParamDouble3D([Double; 3]);
    #[param_type]
    struct ParamGroup;
    #[param_type]
    struct ParamInteger([Int; 1]);
    #[param_type]
    struct ParamInteger2D([Int; 2]);
    #[param_type]
    struct ParamInteger3D([Int; 3]);
    #[param_type]
    struct ParamPage;
    #[param_type]
    struct ParamPushButton;
    #[param_type(derivable, integrable)]
    struct ParamRGB([Double; 3]);
    #[param_type(derivable, integrable)]
    struct ParamRGBA([Double; 4]);
    #[param_type]
    struct ParamStrChoice([String; 1]);
    #[param_type]
    struct ParamString([String; 1]);
}
#[openfx_internal_macros::low_make_property_set_structs]
mod __ {
    #[propset(
        monomorphization(type(Bool, dim = 1), allow_list(param_default)),
        write = "plugin",
        refs(ParamsAllButGroupPage, ParamsCommon, ParamsValue)
    )]
    struct ParamBooleanPropertySet {}
    #[propset(
        monomorphization(type(Pointer, dim = 1), allow_list(param_default)),
        write = "plugin",
        refs(ParamsAllButGroupPage, ParamsCommon, ParamsValue)
    )]
    struct ParamBytesPropertySet {}
    #[propset(
        monomorphization(type(Int, dim = 1), allow_list(param_default)),
        write = "plugin",
        refs(ParamsAllButGroupPage, ParamsCommon, ParamsValue)
    )]
    struct ParamChoicePropertySet {
        #[prop(::kOfxParamPropChoiceOption)]
        param_choice_option: [String],
        #[prop(::kOfxParamPropChoiceOrder)]
        param_choice_order: [Int],
    }
    #[propset(
        monomorphization(type(String, dim = 1), allow_list(param_default)),
        write = "plugin",
        refs(ParamsAllButGroupPage, ParamsCommon, ParamsValue)
    )]
    struct ParamCustomPropertySet {
        #[prop(::kOfxParamPropCustomInterpCallbackV1)]
        param_custom_interp_callback_v1: Pointer,
    }
    #[propset(
        monomorphization(
            type(Double, dim = 1),
            allow_list(
                param_default,
                param_display_max,
                param_display_min,
                param_max,
                param_min
            )
        ),
        write = "plugin",
        refs(
            ParamsAllButGroupPage,
            ParamsCommon,
            ParamsDouble,
            ParamsNumeric,
            ParamsValue
        )
    )]
    struct ParamDoublePropertySet {
        #[prop(::kOfxParamPropDefaultCoordinateSystem)]
        param_default_coordinate_system: ty_enum!(ParamPropDefaultCoordinateSystem),
        #[prop(::kOfxParamPropDoubleType)]
        param_double_type: ty_enum!(ParamPropDoubleType),
        #[prop(::kOfxParamPropShowTimeMarker)]
        param_show_time_marker: Bool,
    }
    #[propset(
        monomorphization(
            type(Double, dim = 2),
            allow_list(
                param_default,
                param_display_max,
                param_display_min,
                param_max,
                param_min
            )
        ),
        write = "plugin",
        refs(
            ParamsAllButGroupPage,
            ParamsCommon,
            ParamsDouble,
            ParamsNumeric,
            ParamsValue
        )
    )]
    struct ParamDouble2DPropertySet {
        #[prop(::kOfxParamPropDefaultCoordinateSystem)]
        param_default_coordinate_system: ty_enum!(ParamPropDefaultCoordinateSystem),
        #[prop(::kOfxParamPropDimensionLabel)]
        param_dimension_label: [String],
        #[prop(::kOfxParamPropDoubleType)]
        param_double_type: ty_enum!(ParamPropDoubleType),
    }
    #[propset(
        monomorphization(
            type(Double, dim = 3),
            allow_list(
                param_default,
                param_display_max,
                param_display_min,
                param_max,
                param_min
            )
        ),
        write = "plugin",
        refs(
            ParamsAllButGroupPage,
            ParamsCommon,
            ParamsDouble,
            ParamsNumeric,
            ParamsValue
        )
    )]
    struct ParamDouble3DPropertySet {
        #[prop(::kOfxParamPropDefaultCoordinateSystem)]
        param_default_coordinate_system: ty_enum!(ParamPropDefaultCoordinateSystem),
        #[prop(::kOfxParamPropDimensionLabel)]
        param_dimension_label: [String],
        #[prop(::kOfxParamPropDoubleType)]
        param_double_type: ty_enum!(ParamPropDoubleType),
    }
    #[propset(
        monomorphization(type(None), allow_list()),
        write = "plugin",
        refs(ParamsCommon)
    )]
    struct ParamGroupPropertySet {
        #[prop(::kOfxParamPropGroupOpen)]
        param_group_open: Bool,
    }
    #[propset(
        monomorphization(
            type(Int, dim = 1),
            allow_list(
                param_default,
                param_display_max,
                param_display_min,
                param_max,
                param_min
            )
        ),
        write = "plugin",
        refs(ParamsAllButGroupPage, ParamsCommon, ParamsNumeric, ParamsValue)
    )]
    struct ParamIntegerPropertySet {}
    #[propset(
        monomorphization(
            type(Int, dim = 2),
            allow_list(
                param_default,
                param_display_max,
                param_display_min,
                param_max,
                param_min
            )
        ),
        write = "plugin",
        refs(ParamsAllButGroupPage, ParamsCommon, ParamsNumeric, ParamsValue)
    )]
    struct ParamInteger2DPropertySet {
        #[prop(::kOfxParamPropDimensionLabel)]
        param_dimension_label: [String],
    }
    #[propset(
        monomorphization(
            type(Int, dim = 3),
            allow_list(
                param_default,
                param_display_max,
                param_display_min,
                param_max,
                param_min
            )
        ),
        write = "plugin",
        refs(ParamsAllButGroupPage, ParamsCommon, ParamsNumeric, ParamsValue)
    )]
    struct ParamInteger3DPropertySet {
        #[prop(::kOfxParamPropDimensionLabel)]
        param_dimension_label: [String],
    }
    #[propset(
        monomorphization(type(None), allow_list()),
        write = "plugin",
        refs(ParamsCommon)
    )]
    struct ParamPagePropertySet {
        #[prop(::kOfxParamPropPageChild)]
        param_page_child: [String],
    }
    #[propset(
        monomorphization(type(None), allow_list()),
        write = "plugin",
        refs(ParamsAllButGroupPage, ParamsCommon)
    )]
    struct ParamPushButtonPropertySet {}
    #[propset(
        monomorphization(
            type(Double, dim = 3),
            allow_list(
                param_default,
                param_display_max,
                param_display_min,
                param_max,
                param_min
            )
        ),
        write = "plugin",
        refs(ParamsAllButGroupPage, ParamsCommon, ParamsNumeric, ParamsValue)
    )]
    struct ParamRGBPropertySet {
        #[prop(::kOfxParamPropColourManagement)]
        param_colour_management: ty_enum!(ParamPropColourManagement),
    }
    #[propset(
        monomorphization(
            type(Double, dim = 4),
            allow_list(
                param_default,
                param_display_max,
                param_display_min,
                param_max,
                param_min
            )
        ),
        write = "plugin",
        refs(ParamsAllButGroupPage, ParamsCommon, ParamsNumeric, ParamsValue)
    )]
    struct ParamRGBAPropertySet {
        #[prop(::kOfxParamPropColourManagement)]
        param_colour_management: ty_enum!(ParamPropColourManagement),
    }
    #[propset(
        monomorphization(type(String, dim = 1), allow_list(param_default)),
        write = "plugin",
        refs(ParamsAllButGroupPage, ParamsCommon, ParamsValue)
    )]
    struct ParamStrChoicePropertySet {
        #[prop(::kOfxParamPropChoiceEnum)]
        param_choice_enum: [String],
        #[prop(::kOfxParamPropChoiceOption)]
        param_choice_option: [String],
    }
    #[propset(
        monomorphization(type(String, dim = 1), allow_list(param_default)),
        write = "plugin",
        refs(ParamsAllButGroupPage, ParamsCommon, ParamsValue)
    )]
    struct ParamStringPropertySet {
        #[prop(::kOfxParamPropStringFilePathExists)]
        param_string_file_path_exists: Bool,
        #[prop(::kOfxParamPropStringMode)]
        param_string_mode: ty_enum!(ParamPropStringMode),
    }
    #[propsetdefs]
    mod __ {
        #[propsetdef]
        struct ParamsAllButGroupPage {
            #[prop(write = "host", ::kOfxParamPropHasHostOverlayHandle)]
            param_has_host_overlay_handle: Bool,
            #[prop(::kOfxParamPropInteractMinimumSize)]
            param_interact_minimum_size: [Double; 2],
            #[prop(::kOfxParamPropInteractPreferedSize)]
            param_interact_prefered_size: [Int; 2],
            #[prop(::kOfxParamPropInteractSize)]
            param_interact_size: [Double; 2],
            #[prop(::kOfxParamPropInteractSizeAspect)]
            param_interact_size_aspect: Double,
            #[prop(::kOfxParamPropInteractV1)]
            param_interact_v1: Pointer,
            #[prop(::kOfxParamPropUseHostOverlayHandle)]
            param_use_host_overlay_handle: Bool,
        }
        #[propsetdef]
        struct ParamsCommon {
            #[prop(::kOfxParamPropDataPtr)]
            param_data_ptr: Pointer,
            #[prop(::kOfxParamPropEnabled)]
            param_enabled: Bool,
            #[prop(::kOfxParamPropHint)]
            param_hint: String,
            #[prop(::kOfxParamPropParent)]
            param_parent: String,
            #[prop(::kOfxParamPropScriptName)]
            param_script_name: String,
            #[prop(::kOfxParamPropSecret)]
            param_secret: Bool,
            #[prop(::kOfxParamPropType)]
            param_type: String,
            #[prop(::kOfxPropIcon)]
            icon: [String; 2],
            #[prop(::kOfxPropLabel)]
            label: String,
            #[prop(::kOfxPropLongLabel)]
            long_label: String,
            #[prop(::kOfxPropName)]
            name: String,
            #[prop(::kOfxPropShortLabel)]
            short_label: String,
            #[prop(::kOfxPropType)]
            r#type: String,
        }
        #[propsetdef]
        struct ParamsDouble {
            #[prop(::kOfxParamPropDigits)]
            param_digits: Int,
            #[prop(::kOfxParamPropIncrement)]
            param_increment: Double,
        }
        #[propsetdef]
        struct ParamsNumeric {
            #[prop(::kOfxParamPropDisplayMax)]
            param_display_max: [ty_one_of!(Int | Double)],
            #[prop(::kOfxParamPropDisplayMin)]
            param_display_min: [ty_one_of!(Int | Double)],
            #[prop(::kOfxParamPropMax)]
            param_max: [ty_one_of!(Int | Double)],
            #[prop(::kOfxParamPropMin)]
            param_min: [ty_one_of!(Int | Double)],
        }
        #[propsetdef]
        struct ParamsValue {
            #[prop(::kOfxParamPropAnimates)]
            param_animates: Bool,
            #[prop(::kOfxParamPropCacheInvalidation)]
            param_cache_invalidation: ty_enum!(ParamPropCacheInvalidation),
            #[prop(::kOfxParamPropCanUndo)]
            param_can_undo: Bool,
            #[prop(::kOfxParamPropDefault)]
            param_default: [ty_one_of!(Int | Double | String | Pointer)],
            #[prop(::kOfxParamPropEvaluateOnChange)]
            param_evaluate_on_change: Bool,
            #[prop(write = "host", ::kOfxParamPropIsAnimating)]
            param_is_animating: Bool,
            #[prop(write = "host", ::kOfxParamPropIsAutoKeying)]
            param_is_auto_keying: Bool,
            #[prop(::kOfxParamPropPersistant)]
            param_persistant: Bool,
            #[prop(::kOfxParamPropPluginMayWrite)]
            param_plugin_may_write: Bool,
        }
    }
}
#[openfx_internal_macros::low_impl_param_set_descriptor]
impl ParamSetDescriptor {
    #[param_define(kOfxParamTypeBoolean)]
    fn param_define_boolean() -> ParamBooleanPropertySet;
    #[param_define(kOfxParamTypeBytes)]
    fn param_define_bytes() -> ParamBytesPropertySet;
    #[param_define(kOfxParamTypeChoice)]
    fn param_define_choice() -> ParamChoicePropertySet;
    #[param_define(kOfxParamTypeCustom)]
    fn param_define_custom() -> ParamCustomPropertySet;
    #[param_define(kOfxParamTypeDouble)]
    fn param_define_double() -> ParamDoublePropertySet;
    #[param_define(kOfxParamTypeDouble2D)]
    fn param_define_double_2d() -> ParamDouble2DPropertySet;
    #[param_define(kOfxParamTypeDouble3D)]
    fn param_define_double_3d() -> ParamDouble3DPropertySet;
    #[param_define(kOfxParamTypeGroup)]
    fn param_define_group() -> ParamGroupPropertySet;
    #[param_define(kOfxParamTypeInteger)]
    fn param_define_integer() -> ParamIntegerPropertySet;
    #[param_define(kOfxParamTypeInteger2D)]
    fn param_define_integer_2d() -> ParamInteger2DPropertySet;
    #[param_define(kOfxParamTypeInteger3D)]
    fn param_define_integer_3d() -> ParamInteger3DPropertySet;
    #[param_define(kOfxParamTypePage)]
    fn param_define_page() -> ParamPagePropertySet;
    #[param_define(kOfxParamTypePushButton)]
    fn param_define_push_button() -> ParamPushButtonPropertySet;
    #[param_define(kOfxParamTypeRGB)]
    fn param_define_rgb() -> ParamRGBPropertySet;
    #[param_define(kOfxParamTypeRGBA)]
    fn param_define_rgba() -> ParamRGBAPropertySet;
    #[param_define(kOfxParamTypeStrChoice)]
    fn param_define_str_choice() -> ParamStrChoicePropertySet;
    #[param_define(kOfxParamTypeString)]
    fn param_define_string() -> ParamStringPropertySet;
}
#[openfx_internal_macros::low_impl_param_set_instance]
impl ParamSetInstance {
    #[param_get_handle(kOfxParamTypeBoolean)]
    fn param_get_handle_boolean() -> (ParamBoolean, ParamBooleanPropertySet);
    #[param_get_handle(kOfxParamTypeBytes)]
    fn param_get_handle_bytes() -> (ParamBytes, ParamBytesPropertySet);
    #[param_get_handle(kOfxParamTypeChoice)]
    fn param_get_handle_choice() -> (ParamChoice, ParamChoicePropertySet);
    #[param_get_handle(kOfxParamTypeCustom)]
    fn param_get_handle_custom() -> (ParamCustom, ParamCustomPropertySet);
    #[param_get_handle(kOfxParamTypeDouble)]
    fn param_get_handle_double() -> (ParamDouble, ParamDoublePropertySet);
    #[param_get_handle(kOfxParamTypeDouble2D)]
    fn param_get_handle_double_2d() -> (ParamDouble2D, ParamDouble2DPropertySet);
    #[param_get_handle(kOfxParamTypeDouble3D)]
    fn param_get_handle_double_3d() -> (ParamDouble3D, ParamDouble3DPropertySet);
    #[param_get_handle(kOfxParamTypeGroup)]
    fn param_get_handle_group() -> (ParamGroup, ParamGroupPropertySet);
    #[param_get_handle(kOfxParamTypeInteger)]
    fn param_get_handle_integer() -> (ParamInteger, ParamIntegerPropertySet);
    #[param_get_handle(kOfxParamTypeInteger2D)]
    fn param_get_handle_integer_2d() -> (ParamInteger2D, ParamInteger2DPropertySet);
    #[param_get_handle(kOfxParamTypeInteger3D)]
    fn param_get_handle_integer_3d() -> (ParamInteger3D, ParamInteger3DPropertySet);
    #[param_get_handle(kOfxParamTypePage)]
    fn param_get_handle_page() -> (ParamPage, ParamPagePropertySet);
    #[param_get_handle(kOfxParamTypePushButton)]
    fn param_get_handle_push_button() -> (ParamPushButton, ParamPushButtonPropertySet);
    #[param_get_handle(kOfxParamTypeRGB)]
    fn param_get_handle_rgb() -> (ParamRGB, ParamRGBPropertySet);
    #[param_get_handle(kOfxParamTypeRGBA)]
    fn param_get_handle_rgba() -> (ParamRGBA, ParamRGBAPropertySet);
    #[param_get_handle(kOfxParamTypeStrChoice)]
    fn param_get_handle_str_choice() -> (ParamStrChoice, ParamStrChoicePropertySet);
    #[param_get_handle(kOfxParamTypeString)]
    fn param_get_handle_string() -> (ParamString, ParamStringPropertySet);
}
