#[openfx_internal_macros::low_make_property_set_structs]
mod __ {
    #[propset(write = "plugin")]
    struct ImageClipDescriptorPropertySet {
        #[prop(::kOfxImageClipPropFieldExtraction)]
        image_clip_field_extraction: ty_enum!(ImageClipPropFieldExtraction),
        #[prop(::kOfxImageClipPropIsMask)]
        image_clip_is_mask: Bool,
        #[prop(::kOfxImageClipPropOptional)]
        image_clip_optional: Bool,
        #[prop(::kOfxImageEffectPropSupportedComponents)]
        image_effect_supported_components: [ty_enum!(ImageEffectPropSupportedComponents)],
        #[prop(::kOfxImageEffectPropSupportsTiles)]
        image_effect_supports_tiles: Bool,
        #[prop(::kOfxImageEffectPropTemporalClipAccess)]
        image_effect_temporal_clip_access: Bool,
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
    #[propset(write = "host")]
    struct ImageClipInstancePropertySet {
        #[prop(::kOfxImageClipPropColourspace)]
        image_clip_colourspace: String,
        #[prop(::kOfxImageClipPropConnected)]
        image_clip_connected: Bool,
        #[prop(::kOfxImageClipPropContinuousSamples)]
        image_clip_continuous_samples: Bool,
        #[prop(::kOfxImageClipPropDisplayTimeOffset)]
        image_clip_display_time_offset: Double,
        #[prop(::kOfxImageClipPropFieldExtraction)]
        image_clip_field_extraction: ty_enum!(ImageClipPropFieldExtraction),
        #[prop(::kOfxImageClipPropFieldOrder)]
        image_clip_field_order: ty_enum!(ImageClipPropFieldOrder),
        #[prop(::kOfxImageClipPropIsMask)]
        image_clip_is_mask: Bool,
        #[prop(::kOfxImageClipPropOptional)]
        image_clip_optional: Bool,
        #[prop(::kOfxImageClipPropPreferredColourspaces)]
        image_clip_preferred_colourspaces: [String],
        #[prop(::kOfxImageClipPropUnmappedComponents)]
        image_clip_unmapped_components: ty_enum!(ImageClipPropUnmappedComponents),
        #[prop(::kOfxImageClipPropUnmappedPixelDepth)]
        image_clip_unmapped_pixel_depth: ty_enum!(ImageClipPropUnmappedPixelDepth),
        #[prop(::kOfxImageEffectPropComponents)]
        image_effect_components: ty_enum!(ImageEffectPropComponents),
        #[prop(::kOfxImageEffectPropFrameRange)]
        image_effect_frame_range: [Double; 2],
        #[prop(::kOfxImageEffectPropFrameRate)]
        image_effect_frame_rate: Double,
        #[prop(::kOfxImageEffectPropPixelDepth)]
        image_effect_pixel_depth: ty_enum!(ImageEffectPropPixelDepth),
        #[prop(::kOfxImageEffectPropPreMultiplication)]
        image_effect_pre_multiplication: ty_enum!(ImageEffectPropPreMultiplication),
        #[prop(::kOfxImageEffectPropSupportedComponents)]
        image_effect_supported_components: [ty_enum!(ImageEffectPropSupportedComponents)],
        #[prop(::kOfxImageEffectPropSupportsTiles)]
        image_effect_supports_tiles: Bool,
        #[prop(::kOfxImageEffectPropTemporalClipAccess)]
        image_effect_temporal_clip_access: Bool,
        #[prop(::kOfxImageEffectPropUnmappedFrameRange)]
        image_effect_unmapped_frame_range: [Double; 2],
        #[prop(::kOfxImageEffectPropUnmappedFrameRate)]
        image_effect_unmapped_frame_rate: Double,
        #[prop(::kOfxImagePropPixelAspectRatio)]
        image_pixel_aspect_ratio: Double,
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
    #[propset(write = "plugin")]
    struct ImageEffectDescriptorPropertySet {
        #[prop(::kOfxImageEffectInstancePropSequentialRender)]
        image_effect_instance_sequential_render: Int,
        #[prop(::kOfxImageEffectPluginPropFieldRenderTwiceAlways)]
        image_effect_plugin_field_render_twice_always: Bool,
        #[prop(::kOfxImageEffectPluginPropGrouping)]
        image_effect_plugin_grouping: String,
        #[prop(::kOfxImageEffectPluginPropHostFrameThreading)]
        image_effect_plugin_host_frame_threading: Bool,
        #[prop(::kOfxImageEffectPluginPropObsolete)]
        image_effect_plugin_obsolete: Bool,
        #[prop(::kOfxImageEffectPluginPropOverlayInteractV1)]
        image_effect_plugin_overlay_interact_v1: Pointer,
        #[prop(::kOfxImageEffectPluginPropOverlayInteractV2)]
        image_effect_plugin_overlay_interact_v2: Pointer,
        #[prop(::kOfxImageEffectPluginPropSingleInstance)]
        image_effect_plugin_single_instance: Bool,
        #[prop(::kOfxImageEffectPluginRenderThreadSafety)]
        image_effect_plugin_render_thread_safety: ty_enum!(ImageEffectPluginRenderThreadSafety),
        #[prop(::kOfxImageEffectPropCPURenderSupported)]
        image_effect_cpu_render_supported: ty_enum!(ImageEffectPropCPURenderSupported),
        #[prop(::kOfxImageEffectPropClipPreferencesSlaveParam)]
        image_effect_clip_preferences_slave_param: [String],
        #[prop(::kOfxImageEffectPropColourManagementAvailableConfigs)]
        image_effect_colour_management_available_configs: [String],
        #[prop(::kOfxImageEffectPropColourManagementStyle)]
        image_effect_colour_management_style: ty_enum!(ImageEffectPropColourManagementStyle),
        #[prop(::kOfxImageEffectPropMetalTextureSupported)]
        image_effect_metal_texture_supported: ty_enum!(ImageEffectPropMetalTextureSupported),
        #[prop(::kOfxImageEffectPropNoSpatialAwareness)]
        image_effect_no_spatial_awareness: ty_enum!(ImageEffectPropNoSpatialAwareness),
        #[prop(::kOfxImageEffectPropOpenCLSupported)]
        image_effect_open_cl_supported: ty_enum!(ImageEffectPropOpenCLSupported),
        #[prop(::kOfxImageEffectPropOpenGLRenderSupported)]
        image_effect_open_gl_render_supported: ty_enum!(ImageEffectPropOpenGLRenderSupported),
        #[prop(::kOfxImageEffectPropSupportedContexts)]
        image_effect_supported_contexts: [ty_enum!(ImageEffectPropSupportedContexts)],
        #[prop(::kOfxImageEffectPropSupportedPixelDepths)]
        image_effect_supported_pixel_depths: [ty_enum!(ImageEffectPropSupportedPixelDepths)],
        #[prop(::kOfxImageEffectPropSupportsMultiResolution)]
        image_effect_supports_multi_resolution: Bool,
        #[prop(::kOfxImageEffectPropSupportsMultipleClipDepths)]
        image_effect_supports_multiple_clip_depths: Bool,
        #[prop(::kOfxImageEffectPropSupportsMultipleClipPARs)]
        image_effect_supports_multiple_clip_pa_rs: Bool,
        #[prop(::kOfxImageEffectPropSupportsTiles)]
        image_effect_supports_tiles: Bool,
        #[prop(::kOfxImageEffectPropTemporalClipAccess)]
        image_effect_temporal_clip_access: Bool,
        #[prop(::kOfxOpenGLPropPixelDepth)]
        open_gl_pixel_depth: [ty_enum!(OpenGLPropPixelDepth)],
        #[prop(write = "host", ::kOfxPluginPropFilePath)]
        plugin_file_path: String,
        #[prop(::kOfxPropLabel)]
        label: String,
        #[prop(::kOfxPropLongLabel)]
        long_label: String,
        #[prop(::kOfxPropPluginDescription)]
        plugin_description: String,
        #[prop(::kOfxPropShortLabel)]
        short_label: String,
        #[prop(::kOfxPropType)]
        r#type: String,
        #[prop(::kOfxPropVersion)]
        version: [Int],
        #[prop(::kOfxPropVersionLabel)]
        version_label: String,
    }
    #[propset(write = "host")]
    struct ImageEffectInstancePropertySet {
        #[prop(::kOfxImageEffectInstancePropEffectDuration)]
        image_effect_instance_effect_duration: Double,
        #[prop(::kOfxImageEffectInstancePropSequentialRender)]
        image_effect_instance_sequential_render: Int,
        #[prop(::kOfxImageEffectPropCPURenderSupported)]
        image_effect_cpu_render_supported: ty_enum!(ImageEffectPropCPURenderSupported),
        #[prop(::kOfxImageEffectPropColourManagementConfig)]
        image_effect_colour_management_config: String,
        #[prop(::kOfxImageEffectPropColourManagementStyle)]
        image_effect_colour_management_style: ty_enum!(ImageEffectPropColourManagementStyle),
        #[prop(::kOfxImageEffectPropContext)]
        image_effect_context: ty_enum!(ImageEffectPropContext),
        #[prop(::kOfxImageEffectPropDisplayColourspace)]
        image_effect_display_colourspace: String,
        #[prop(::kOfxImageEffectPropFrameRate)]
        image_effect_frame_rate: Double,
        #[prop(::kOfxImageEffectPropOCIOConfig)]
        image_effect_ocio_config: String,
        #[prop(::kOfxImageEffectPropOCIODisplay)]
        image_effect_ocio_display: String,
        #[prop(::kOfxImageEffectPropOCIOView)]
        image_effect_ocio_view: String,
        #[prop(::kOfxImageEffectPropOpenGLRenderSupported)]
        image_effect_open_gl_render_supported: ty_enum!(ImageEffectPropOpenGLRenderSupported),
        #[prop(::kOfxImageEffectPropPluginHandle)]
        image_effect_plugin_handle: Pointer,
        #[prop(::kOfxImageEffectPropProjectExtent)]
        image_effect_project_extent: [Double; 2],
        #[prop(::kOfxImageEffectPropProjectOffset)]
        image_effect_project_offset: [Double; 2],
        #[prop(::kOfxImageEffectPropProjectPixelAspectRatio)]
        image_effect_project_pixel_aspect_ratio: Double,
        #[prop(::kOfxImageEffectPropProjectSize)]
        image_effect_project_size: [Double; 2],
        #[prop(::kOfxImageEffectPropSupportsTiles)]
        image_effect_supports_tiles: Bool,
        #[prop(write = "all", ::kOfxPropInstanceData)]
        instance_data: Pointer,
        #[prop(::kOfxPropIsInteractive)]
        is_interactive: Bool,
        #[prop(::kOfxPropType)]
        r#type: String,
    }
    #[propset(write = "host")]
    struct ImageInstancePropertySet {
        #[prop(::kOfxImageEffectPropComponents)]
        image_effect_components: ty_enum!(ImageEffectPropComponents),
        #[prop(::kOfxImageEffectPropPixelDepth)]
        image_effect_pixel_depth: ty_enum!(ImageEffectPropPixelDepth),
        #[prop(::kOfxImageEffectPropPreMultiplication)]
        image_effect_pre_multiplication: ty_enum!(ImageEffectPropPreMultiplication),
        #[prop(::kOfxImageEffectPropRenderScale)]
        image_effect_render_scale: [Double; 2],
        #[prop(::kOfxImagePropBounds)]
        image_bounds: [Int; 4],
        #[prop(::kOfxImagePropData)]
        image_data: Pointer,
        #[prop(::kOfxImagePropField)]
        image_field: ty_enum!(ImagePropField),
        #[prop(::kOfxImagePropPixelAspectRatio)]
        image_pixel_aspect_ratio: Double,
        #[prop(::kOfxImagePropRegionOfDefinition)]
        image_region_of_definition: [Int; 4],
        #[prop(::kOfxImagePropRowBytes)]
        image_row_bytes: Int,
        #[prop(::kOfxImagePropUniqueIdentifier)]
        image_unique_identifier: String,
        #[prop(::kOfxPropType)]
        r#type: String,
    }
    #[propset(write = "host")]
    struct ImageEffectHostDescriptorPropertySet {
        #[prop(::kOfxImageEffectHostPropIsBackground)]
        image_effect_host_is_background: Bool,
        #[prop(::kOfxImageEffectHostPropNativeOrigin)]
        image_effect_host_native_origin: ty_enum!(ImageEffectHostPropNativeOrigin),
        #[prop(::kOfxImageEffectInstancePropSequentialRender)]
        image_effect_instance_sequential_render: Int,
        #[prop(::kOfxImageEffectPropCPURenderSupported)]
        image_effect_cpu_render_supported: ty_enum!(ImageEffectPropCPURenderSupported),
        #[prop(::kOfxImageEffectPropColourManagementAvailableConfigs)]
        image_effect_colour_management_available_configs: [String],
        #[prop(::kOfxImageEffectPropColourManagementStyle)]
        image_effect_colour_management_style: ty_enum!(ImageEffectPropColourManagementStyle),
        #[prop(::kOfxImageEffectPropMetalTextureSupported)]
        image_effect_metal_texture_supported: ty_enum!(ImageEffectPropMetalTextureSupported),
        #[prop(::kOfxImageEffectPropOpenCLSupported)]
        image_effect_open_cl_supported: ty_enum!(ImageEffectPropOpenCLSupported),
        #[prop(::kOfxImageEffectPropOpenGLRenderSupported)]
        image_effect_open_gl_render_supported: ty_enum!(ImageEffectPropOpenGLRenderSupported),
        #[prop(::kOfxImageEffectPropRenderQualityDraft)]
        image_effect_render_quality_draft: Bool,
        #[prop(::kOfxImageEffectPropSetableFielding)]
        image_effect_setable_fielding: Bool,
        #[prop(::kOfxImageEffectPropSetableFrameRate)]
        image_effect_setable_frame_rate: Bool,
        #[prop(::kOfxImageEffectPropSupportedComponents)]
        image_effect_supported_components: [ty_enum!(ImageEffectPropSupportedComponents)],
        #[prop(::kOfxImageEffectPropSupportedContexts)]
        image_effect_supported_contexts: [ty_enum!(ImageEffectPropSupportedContexts)],
        #[prop(::kOfxImageEffectPropSupportsMultiResolution)]
        image_effect_supports_multi_resolution: Bool,
        #[prop(::kOfxImageEffectPropSupportsMultipleClipDepths)]
        image_effect_supports_multiple_clip_depths: Bool,
        #[prop(::kOfxImageEffectPropSupportsMultipleClipPARs)]
        image_effect_supports_multiple_clip_pa_rs: Bool,
        #[prop(::kOfxImageEffectPropSupportsOverlays)]
        image_effect_supports_overlays: Bool,
        #[prop(::kOfxImageEffectPropSupportsTiles)]
        image_effect_supports_tiles: Bool,
        #[prop(::kOfxImageEffectPropTemporalClipAccess)]
        image_effect_temporal_clip_access: Bool,
        #[prop(::kOfxParamHostPropMaxPages)]
        param_host_max_pages: Int,
        #[prop(::kOfxParamHostPropMaxParameters)]
        param_host_max_parameters: Int,
        #[prop(::kOfxParamHostPropPageRowColumnCount)]
        param_host_page_row_column_count: [Int; 2],
        #[prop(::kOfxParamHostPropSupportsBooleanAnimation)]
        param_host_supports_boolean_animation: Bool,
        #[prop(::kOfxParamHostPropSupportsChoiceAnimation)]
        param_host_supports_choice_animation: Bool,
        #[prop(::kOfxParamHostPropSupportsCustomAnimation)]
        param_host_supports_custom_animation: Bool,
        #[prop(::kOfxParamHostPropSupportsCustomInteract)]
        param_host_supports_custom_interact: Bool,
        #[prop(::kOfxParamHostPropSupportsParametricAnimation)]
        param_host_supports_parametric_animation: Bool,
        #[prop(::kOfxParamHostPropSupportsStrChoice)]
        param_host_supports_str_choice: Bool,
        #[prop(::kOfxParamHostPropSupportsStrChoiceAnimation)]
        param_host_supports_str_choice_animation: Bool,
        #[prop(::kOfxParamHostPropSupportsStringAnimation)]
        param_host_supports_string_animation: Bool,
        #[prop(::kOfxPropAPIVersion)]
        api_version: [Int],
        #[prop(::kOfxPropHostOSHandle)]
        host_os_handle: Pointer,
        #[prop(::kOfxPropLabel)]
        label: String,
        #[prop(::kOfxPropName)]
        name: String,
        #[prop(::kOfxPropType)]
        r#type: String,
        #[prop(::kOfxPropVersion)]
        version: [Int],
        #[prop(::kOfxPropVersionLabel)]
        version_label: String,
    }
    #[propset(write = "host")]
    struct InteractDescriptorPropertySet {
        #[prop(::kOfxInteractPropBitDepth)]
        interact_bit_depth: Int,
        #[prop(::kOfxInteractPropHasAlpha)]
        interact_has_alpha: Bool,
    }
    #[propset(write = "host")]
    struct InteractInstancePropertySet {
        #[prop(::kOfxInteractPropBackgroundColour)]
        interact_background_colour: [Double; 3],
        #[prop(::kOfxInteractPropBitDepth)]
        interact_bit_depth: Int,
        #[prop(::kOfxInteractPropHasAlpha)]
        interact_has_alpha: Bool,
        #[prop(::kOfxInteractPropPixelScale)]
        interact_pixel_scale: [Double; 2],
        #[prop(write = "plugin", ::kOfxInteractPropSlaveToParam)]
        interact_slave_to_param: [String],
        #[prop(::kOfxInteractPropSuggestedColour)]
        interact_suggested_colour: [Double; 3],
        #[prop(::kOfxPropEffectInstance)]
        effect_instance: Pointer,
        #[prop(write = "all", ::kOfxPropInstanceData)]
        instance_data: Pointer,
    }
    #[propset(write = "host")]
    struct OpenGLTexturePropertySet {
        #[prop(::kOfxImageEffectPropComponents)]
        image_effect_components: ty_enum!(ImageEffectPropComponents),
        #[prop(::kOfxImageEffectPropOpenGLTextureIndex)]
        image_effect_open_gl_texture_index: Int,
        #[prop(::kOfxImageEffectPropOpenGLTextureTarget)]
        image_effect_open_gl_texture_target: Int,
        #[prop(::kOfxImageEffectPropPixelDepth)]
        image_effect_pixel_depth: ty_enum!(ImageEffectPropPixelDepth),
        #[prop(::kOfxImageEffectPropPreMultiplication)]
        image_effect_pre_multiplication: ty_enum!(ImageEffectPropPreMultiplication),
        #[prop(::kOfxImageEffectPropRenderScale)]
        image_effect_render_scale: [Double; 2],
        #[prop(::kOfxImagePropBounds)]
        image_bounds: [Int; 4],
        #[prop(::kOfxImagePropField)]
        image_field: ty_enum!(ImagePropField),
        #[prop(::kOfxImagePropPixelAspectRatio)]
        image_pixel_aspect_ratio: Double,
        #[prop(::kOfxImagePropRegionOfDefinition)]
        image_region_of_definition: [Int; 4],
        #[prop(::kOfxImagePropRowBytes)]
        image_row_bytes: Int,
        #[prop(::kOfxImagePropUniqueIdentifier)]
        image_unique_identifier: String,
        #[prop(::kOfxPropType)]
        r#type: String,
    }
    #[propset(write = "plugin")]
    struct ParamSetPropertySet {
        #[prop(::kOfxPluginPropParamPageOrder)]
        plugin_param_page_order: [String],
        #[prop(::kOfxPropParamSetNeedsSyncing)]
        param_set_needs_syncing: Bool,
    }
}
