pub mod pseudo {
    pub type CustomParamInterpFunc = fn(
        *const std::ffi::c_void,
        in_args: CustomParamInterpFuncIn,
        out_args: CustomParamInterpFuncOut,
    ) -> crate::low::OutboundResult;
    #[openfx_internal_macros::low_make_property_set_structs]
    mod __ {
        #[propset(write = "host")]
        struct CustomParamInterpFuncIn {
            #[prop(::kOfxParamPropCustomValue)]
            param_custom_value: [String; 2],
            #[prop(::kOfxParamPropInterpolationAmount)]
            param_interpolation_amount: Double,
            #[prop(::kOfxParamPropInterpolationTime)]
            param_interpolation_time: [Double; 2],
            #[prop(::kOfxPropName)]
            name: String,
            #[prop(::kOfxPropTime)]
            time: Double,
        }
        #[propset(write = "plugin")]
        struct CustomParamInterpFuncOut {
            #[prop(::kOfxParamPropCustomValue)]
            param_custom_value: [String; 2],
        }
    }
}
pub mod core {
    #[openfx_internal_macros::low_make_property_set_structs]
    mod __ {
        #[propset(write = "host")]
        struct ActionBeginInstanceChangedIn {
            #[prop(::kOfxImageEffectPropThumbnailRender)]
            image_effect_thumbnail_render: ty_enum!(ImageEffectPropThumbnailRender),
            #[prop(::kOfxPropChangeReason)]
            change_reason: ty_enum!(PropChangeReason),
        }
    }
    #[openfx_internal_macros::low_make_property_set_structs]
    mod __ {
        #[propset(write = "host")]
        struct ActionEndInstanceChangedIn {
            #[prop(::kOfxPropChangeReason)]
            change_reason: ty_enum!(PropChangeReason),
        }
    }
    #[openfx_internal_macros::low_make_property_set_structs]
    mod __ {
        #[propset(write = "host")]
        struct ActionInstanceChangedIn {
            #[prop(::kOfxImageEffectPropRenderScale)]
            image_effect_render_scale: [Double; 2],
            #[prop(::kOfxImageEffectPropThumbnailRender)]
            image_effect_thumbnail_render: ty_enum!(ImageEffectPropThumbnailRender),
            #[prop(::kOfxPropChangeReason)]
            change_reason: ty_enum!(PropChangeReason),
            #[prop(::kOfxPropName)]
            name: String,
            #[prop(::kOfxPropTime)]
            time: Double,
            #[prop(::kOfxPropType)]
            r#type: String,
        }
    }
}
pub mod image_effect {
    #[openfx_internal_macros::low_make_action_enum]
    enum ImageEffectAction {
        #[action(core, handle(ImageEffectInstance), in_args)]
        BeginInstanceChanged,
        #[action(core, handle(ImageEffectInstance))]
        BeginInstanceEdit,
        #[action(core, handle(ImageEffectInstance))]
        CreateInstance,
        #[action(core, handle(ImageEffectDescriptor))]
        Describe,
        #[action(core, handle(ImageEffectInstance))]
        DestroyInstance,
        #[action(core)]
        Dialog,
        #[action(core, handle(ImageEffectInstance), in_args)]
        EndInstanceChanged,
        #[action(core, handle(ImageEffectInstance))]
        EndInstanceEdit,
        #[action(core, handle(ImageEffectInstance), in_args)]
        InstanceChanged,
        #[action(core)]
        Load,
        #[action(core, handle(ImageEffectInstance))]
        OpenGLContextAttached,
        #[action(core, handle(ImageEffectInstance))]
        OpenGLContextDetached,
        #[action(core, handle(ImageEffectInstance))]
        PurgeCaches,
        #[action(core, handle(ImageEffectInstance))]
        SyncPrivateData,
        #[action(core)]
        Unload,
        #[action(handle(ImageEffectInstance), in_args)]
        BeginSequenceRender,
        #[action(handle(ImageEffectDescriptor), in_args)]
        DescribeInContext,
        #[action(handle(ImageEffectInstance), in_args)]
        EndSequenceRender,
        #[action(handle(ImageEffectInstance), out_args)]
        GetClipPreferences,
        #[action(handle(ImageEffectInstance), in_args)]
        GetFramesNeeded,
        #[action(handle(ImageEffectInstance), in_args, out_args)]
        GetOutputColourspace,
        #[action(handle(ImageEffectInstance), in_args, out_args)]
        GetRegionOfDefinition,
        #[action(handle(ImageEffectInstance), in_args)]
        GetRegionsOfInterest,
        #[action(handle(ImageEffectInstance), out_args)]
        GetTimeDomain,
        #[action(handle(ImageEffectInstance), in_args, out_args)]
        IsIdentity,
        #[action(handle(ImageEffectInstance), in_args)]
        Render,
    }
    #[openfx_internal_macros::low_make_property_set_structs]
    mod __ {
        #[propset(write = "host")]
        struct ActionBeginSequenceRenderIn {
            #[prop(::kOfxImageEffectPropBehaviourWhenUnlicensed)]
            image_effect_behaviour_when_unlicensed:
                ty_enum!(ImageEffectPropBehaviourWhenUnlicensed),
            #[prop(::kOfxImageEffectPropCudaEnabled)]
            image_effect_cuda_enabled: Bool,
            #[prop(::kOfxImageEffectPropCudaRenderSupported)]
            image_effect_cuda_render_supported: ty_enum!(ImageEffectPropCudaRenderSupported),
            #[prop(::kOfxImageEffectPropCudaStream)]
            image_effect_cuda_stream: Pointer,
            #[prop(::kOfxImageEffectPropCudaStreamSupported)]
            image_effect_cuda_stream_supported: ty_enum!(ImageEffectPropCudaStreamSupported),
            #[prop(::kOfxImageEffectPropFrameRange)]
            image_effect_frame_range: [Double; 2],
            #[prop(::kOfxImageEffectPropFrameStep)]
            image_effect_frame_step: Double,
            #[prop(::kOfxImageEffectPropInteractiveRenderStatus)]
            image_effect_interactive_render_status: Bool,
            #[prop(::kOfxImageEffectPropMetalCommandQueue)]
            image_effect_metal_command_queue: Pointer,
            #[prop(::kOfxImageEffectPropMetalEnabled)]
            image_effect_metal_enabled: Bool,
            #[prop(::kOfxImageEffectPropMetalRenderSupported)]
            image_effect_metal_render_supported: ty_enum!(ImageEffectPropMetalRenderSupported),
            #[prop(::kOfxImageEffectPropMetalTextureEnabled)]
            image_effect_metal_texture_enabled: Bool,
            #[prop(::kOfxImageEffectPropNoSpatialAwareness)]
            image_effect_no_spatial_awareness: ty_enum!(ImageEffectPropNoSpatialAwareness),
            #[prop(::kOfxImageEffectPropOpenCLCommandQueue)]
            image_effect_open_cl_command_queue: Pointer,
            #[prop(::kOfxImageEffectPropOpenCLEnabled)]
            image_effect_open_cl_enabled: Bool,
            #[prop(::kOfxImageEffectPropOpenCLImage)]
            image_effect_open_cl_image: Pointer,
            #[prop(::kOfxImageEffectPropOpenCLRenderSupported)]
            image_effect_open_cl_render_supported: ty_enum!(ImageEffectPropOpenCLRenderSupported),
            #[prop(::kOfxImageEffectPropOpenCLSupported)]
            image_effect_open_cl_supported: ty_enum!(ImageEffectPropOpenCLSupported),
            #[prop(::kOfxImageEffectPropOpenGLEnabled)]
            image_effect_open_gl_enabled: Bool,
            #[prop(::kOfxImageEffectPropOpenGLTextureIndex)]
            image_effect_open_gl_texture_index: Int,
            #[prop(::kOfxImageEffectPropOpenGLTextureTarget)]
            image_effect_open_gl_texture_target: Int,
            #[prop(::kOfxImageEffectPropRenderScale)]
            image_effect_render_scale: [Double; 2],
            #[prop(::kOfxImageEffectPropSequentialRenderStatus)]
            image_effect_sequential_render_status: Bool,
            #[prop(::kOfxImageEffectPropThumbnailRender)]
            image_effect_thumbnail_render: ty_enum!(ImageEffectPropThumbnailRender),
            #[prop(::kOfxPropIsInteractive)]
            is_interactive: Bool,
        }
    }
    #[openfx_internal_macros::low_make_property_set_structs]
    mod __ {
        #[propset(write = "host")]
        struct ActionDescribeInContextIn {
            #[prop(::kOfxImageEffectPropContext)]
            image_effect_context: ty_enum!(ImageEffectPropContext),
        }
    }
    #[openfx_internal_macros::low_make_property_set_structs]
    mod __ {
        #[propset(write = "host")]
        struct ActionEndSequenceRenderIn {
            #[prop(::kOfxImageEffectPropCudaEnabled)]
            image_effect_cuda_enabled: Bool,
            #[prop(::kOfxImageEffectPropCudaRenderSupported)]
            image_effect_cuda_render_supported: ty_enum!(ImageEffectPropCudaRenderSupported),
            #[prop(::kOfxImageEffectPropCudaStream)]
            image_effect_cuda_stream: Pointer,
            #[prop(::kOfxImageEffectPropCudaStreamSupported)]
            image_effect_cuda_stream_supported: ty_enum!(ImageEffectPropCudaStreamSupported),
            #[prop(::kOfxImageEffectPropFrameRange)]
            image_effect_frame_range: [Double; 2],
            #[prop(::kOfxImageEffectPropFrameStep)]
            image_effect_frame_step: Double,
            #[prop(::kOfxImageEffectPropInteractiveRenderStatus)]
            image_effect_interactive_render_status: Bool,
            #[prop(::kOfxImageEffectPropMetalCommandQueue)]
            image_effect_metal_command_queue: Pointer,
            #[prop(::kOfxImageEffectPropMetalEnabled)]
            image_effect_metal_enabled: Bool,
            #[prop(::kOfxImageEffectPropMetalRenderSupported)]
            image_effect_metal_render_supported: ty_enum!(ImageEffectPropMetalRenderSupported),
            #[prop(::kOfxImageEffectPropMetalTextureEnabled)]
            image_effect_metal_texture_enabled: Bool,
            #[prop(::kOfxImageEffectPropOpenCLCommandQueue)]
            image_effect_open_cl_command_queue: Pointer,
            #[prop(::kOfxImageEffectPropOpenCLEnabled)]
            image_effect_open_cl_enabled: Bool,
            #[prop(::kOfxImageEffectPropOpenCLImage)]
            image_effect_open_cl_image: Pointer,
            #[prop(::kOfxImageEffectPropOpenCLRenderSupported)]
            image_effect_open_cl_render_supported: ty_enum!(ImageEffectPropOpenCLRenderSupported),
            #[prop(::kOfxImageEffectPropOpenCLSupported)]
            image_effect_open_cl_supported: ty_enum!(ImageEffectPropOpenCLSupported),
            #[prop(::kOfxImageEffectPropOpenGLEnabled)]
            image_effect_open_gl_enabled: Bool,
            #[prop(::kOfxImageEffectPropOpenGLTextureIndex)]
            image_effect_open_gl_texture_index: Int,
            #[prop(::kOfxImageEffectPropOpenGLTextureTarget)]
            image_effect_open_gl_texture_target: Int,
            #[prop(::kOfxImageEffectPropRenderScale)]
            image_effect_render_scale: [Double; 2],
            #[prop(::kOfxImageEffectPropSequentialRenderStatus)]
            image_effect_sequential_render_status: Bool,
            #[prop(::kOfxPropIsInteractive)]
            is_interactive: Bool,
        }
    }
    #[openfx_internal_macros::low_make_property_set_structs]
    mod __ {
        #[propset(write = "plugin")]
        struct ActionGetClipPreferencesOut {
            #[prop(::kOfxImageClipPropContinuousSamples)]
            image_clip_continuous_samples: Bool,
            #[prop(::kOfxImageClipPropFieldOrder)]
            image_clip_field_order: ty_enum!(ImageClipPropFieldOrder),
            #[prop(::kOfxImageEffectFrameVarying)]
            image_effect_frame_varying: Bool,
            #[prop(::kOfxImageEffectPropFrameRate)]
            image_effect_frame_rate: Double,
            #[prop(::kOfxImageEffectPropPreMultiplication)]
            image_effect_pre_multiplication: ty_enum!(ImageEffectPropPreMultiplication),
        }
    }
    #[openfx_internal_macros::low_make_property_set_structs]
    mod __ {
        #[propset(write = "host")]
        struct ActionGetFramesNeededIn {
            #[prop(::kOfxImageEffectPropThumbnailRender)]
            image_effect_thumbnail_render: ty_enum!(ImageEffectPropThumbnailRender),
            #[prop(::kOfxPropTime)]
            time: Double,
        }
    }
    #[openfx_internal_macros::low_make_property_set_structs]
    mod __ {
        #[propset(write = "host")]
        struct ActionGetOutputColourspaceIn {
            #[prop(::kOfxImageClipPropPreferredColourspaces)]
            image_clip_preferred_colourspaces: [String],
        }
        #[propset(write = "plugin")]
        struct ActionGetOutputColourspaceOut {
            #[prop(::kOfxImageClipPropColourspace)]
            image_clip_colourspace: String,
        }
    }
    #[openfx_internal_macros::low_make_property_set_structs]
    mod __ {
        #[propset(write = "host")]
        struct ActionGetRegionOfDefinitionIn {
            #[prop(::kOfxImageEffectPropRenderScale)]
            image_effect_render_scale: [Double; 2],
            #[prop(::kOfxImageEffectPropThumbnailRender)]
            image_effect_thumbnail_render: ty_enum!(ImageEffectPropThumbnailRender),
            #[prop(::kOfxPropTime)]
            time: Double,
        }
        #[propset(write = "plugin")]
        struct ActionGetRegionOfDefinitionOut {
            #[prop(::kOfxImageEffectPropRegionOfDefinition)]
            image_effect_region_of_definition: [Double; 4],
        }
    }
    #[openfx_internal_macros::low_make_property_set_structs]
    mod __ {
        #[propset(write = "host")]
        struct ActionGetRegionsOfInterestIn {
            #[prop(::kOfxImageEffectPropRegionOfInterest)]
            image_effect_region_of_interest: [Double; 4],
            #[prop(::kOfxImageEffectPropRenderScale)]
            image_effect_render_scale: [Double; 2],
            #[prop(::kOfxImageEffectPropThumbnailRender)]
            image_effect_thumbnail_render: ty_enum!(ImageEffectPropThumbnailRender),
            #[prop(::kOfxPropTime)]
            time: Double,
        }
    }
    #[openfx_internal_macros::low_make_property_set_structs]
    mod __ {
        #[propset(write = "plugin")]
        struct ActionGetTimeDomainOut {
            #[prop(::kOfxImageEffectPropFrameRange)]
            image_effect_frame_range: [Double; 2],
        }
    }
    #[openfx_internal_macros::low_make_property_set_structs]
    mod __ {
        #[propset(write = "host")]
        struct ActionIsIdentityIn {
            #[prop(::kOfxImageEffectPropFieldToRender)]
            image_effect_field_to_render: ty_enum!(ImageEffectPropFieldToRender),
            #[prop(::kOfxImageEffectPropRenderScale)]
            image_effect_render_scale: [Double; 2],
            #[prop(::kOfxImageEffectPropRenderWindow)]
            image_effect_render_window: [Int; 4],
            #[prop(::kOfxImageEffectPropThumbnailRender)]
            image_effect_thumbnail_render: ty_enum!(ImageEffectPropThumbnailRender),
            #[prop(::kOfxPropTime)]
            time: Double,
        }
        #[propset(write = "plugin")]
        struct ActionIsIdentityOut {
            #[prop(::kOfxPropName)]
            name: String,
            #[prop(::kOfxPropTime)]
            time: Double,
        }
    }
    #[openfx_internal_macros::low_make_property_set_structs]
    mod __ {
        #[propset(write = "host")]
        struct ActionRenderIn {
            #[prop(::kOfxImageEffectPropBehaviourWhenUnlicensed)]
            image_effect_behaviour_when_unlicensed:
                ty_enum!(ImageEffectPropBehaviourWhenUnlicensed),
            #[prop(::kOfxImageEffectPropCudaEnabled)]
            image_effect_cuda_enabled: Bool,
            #[prop(::kOfxImageEffectPropCudaRenderSupported)]
            image_effect_cuda_render_supported: ty_enum!(ImageEffectPropCudaRenderSupported),
            #[prop(::kOfxImageEffectPropCudaStream)]
            image_effect_cuda_stream: Pointer,
            #[prop(::kOfxImageEffectPropCudaStreamSupported)]
            image_effect_cuda_stream_supported: ty_enum!(ImageEffectPropCudaStreamSupported),
            #[prop(::kOfxImageEffectPropFieldToRender)]
            image_effect_field_to_render: ty_enum!(ImageEffectPropFieldToRender),
            #[prop(::kOfxImageEffectPropInteractiveRenderStatus)]
            image_effect_interactive_render_status: Bool,
            #[prop(::kOfxImageEffectPropMetalCommandQueue)]
            image_effect_metal_command_queue: Pointer,
            #[prop(::kOfxImageEffectPropMetalEnabled)]
            image_effect_metal_enabled: Bool,
            #[prop(::kOfxImageEffectPropMetalRenderSupported)]
            image_effect_metal_render_supported: ty_enum!(ImageEffectPropMetalRenderSupported),
            #[prop(::kOfxImageEffectPropMetalTextureEnabled)]
            image_effect_metal_texture_enabled: Bool,
            #[prop(::kOfxImageEffectPropNoSpatialAwareness)]
            image_effect_no_spatial_awareness: ty_enum!(ImageEffectPropNoSpatialAwareness),
            #[prop(::kOfxImageEffectPropOpenCLCommandQueue)]
            image_effect_open_cl_command_queue: Pointer,
            #[prop(::kOfxImageEffectPropOpenCLEnabled)]
            image_effect_open_cl_enabled: Bool,
            #[prop(::kOfxImageEffectPropOpenCLImage)]
            image_effect_open_cl_image: Pointer,
            #[prop(::kOfxImageEffectPropOpenCLRenderSupported)]
            image_effect_open_cl_render_supported: ty_enum!(ImageEffectPropOpenCLRenderSupported),
            #[prop(::kOfxImageEffectPropOpenCLSupported)]
            image_effect_open_cl_supported: ty_enum!(ImageEffectPropOpenCLSupported),
            #[prop(::kOfxImageEffectPropOpenGLEnabled)]
            image_effect_open_gl_enabled: Bool,
            #[prop(::kOfxImageEffectPropOpenGLTextureIndex)]
            image_effect_open_gl_texture_index: Int,
            #[prop(::kOfxImageEffectPropOpenGLTextureTarget)]
            image_effect_open_gl_texture_target: Int,
            #[prop(::kOfxImageEffectPropRenderQualityDraft)]
            image_effect_render_quality_draft: Bool,
            #[prop(::kOfxImageEffectPropRenderScale)]
            image_effect_render_scale: [Double; 2],
            #[prop(::kOfxImageEffectPropRenderWindow)]
            image_effect_render_window: [Int; 4],
            #[prop(::kOfxImageEffectPropSequentialRenderStatus)]
            image_effect_sequential_render_status: Bool,
            #[prop(::kOfxImageEffectPropThumbnailRender)]
            image_effect_thumbnail_render: ty_enum!(ImageEffectPropThumbnailRender),
            #[prop(::kOfxPropTime)]
            time: Double,
        }
    }
}
pub mod interact {
    #[openfx_internal_macros::low_make_action_enum]
    enum InteractAction {
        #[action(core, handle(InteractInstance))]
        CreateInstance,
        #[action(core, handle(InteractDescriptor))]
        Describe,
        #[action(core, handle(InteractInstance))]
        DestroyInstance,
        #[action(handle(InteractInstance), in_args)]
        Draw,
        #[action(handle(InteractInstance), in_args)]
        GainFocus,
        #[action(handle(InteractInstance), in_args)]
        KeyDown,
        #[action(handle(InteractInstance), in_args)]
        KeyRepeat,
        #[action(handle(InteractInstance), in_args)]
        KeyUp,
        #[action(handle(InteractInstance), in_args)]
        LoseFocus,
        #[action(handle(InteractInstance), in_args)]
        PenDown,
        #[action(handle(InteractInstance), in_args)]
        PenMotion,
        #[action(handle(InteractInstance), in_args)]
        PenUp,
    }
    #[openfx_internal_macros::low_make_property_set_structs]
    mod __ {
        #[propset(write = "host")]
        struct ActionDrawIn {
            #[prop(::kOfxImageEffectPropRenderScale)]
            image_effect_render_scale: [Double; 2],
            #[prop(::kOfxInteractPropBackgroundColour)]
            interact_background_colour: [Double; 3],
            #[prop(::kOfxInteractPropDrawContext)]
            interact_draw_context: Pointer,
            #[prop(::kOfxInteractPropPixelScale)]
            interact_pixel_scale: [Double; 2],
            #[prop(::kOfxPropEffectInstance)]
            effect_instance: Pointer,
            #[prop(::kOfxPropTime)]
            time: Double,
        }
    }
    #[openfx_internal_macros::low_make_property_set_structs]
    mod __ {
        #[propset(write = "host")]
        struct ActionGainFocusIn {
            #[prop(::kOfxImageEffectPropRenderScale)]
            image_effect_render_scale: [Double; 2],
            #[prop(::kOfxInteractPropBackgroundColour)]
            interact_background_colour: [Double; 3],
            #[prop(::kOfxInteractPropPixelScale)]
            interact_pixel_scale: [Double; 2],
            #[prop(::kOfxPropEffectInstance)]
            effect_instance: Pointer,
            #[prop(::kOfxPropTime)]
            time: Double,
        }
    }
    #[openfx_internal_macros::low_make_property_set_structs]
    mod __ {
        #[propset(write = "host")]
        struct ActionKeyDownIn {
            #[prop(::kOfxImageEffectPropRenderScale)]
            image_effect_render_scale: [Double; 2],
            #[prop(::kOfxPropEffectInstance)]
            effect_instance: Pointer,
            #[prop(::kOfxPropKeyString)]
            key_string: String,
            #[prop(::kOfxPropKeySym)]
            key_sym: Int,
            #[prop(::kOfxPropTime)]
            time: Double,
        }
    }
    #[openfx_internal_macros::low_make_property_set_structs]
    mod __ {
        #[propset(write = "host")]
        struct ActionKeyRepeatIn {
            #[prop(::kOfxImageEffectPropRenderScale)]
            image_effect_render_scale: [Double; 2],
            #[prop(::kOfxPropEffectInstance)]
            effect_instance: Pointer,
            #[prop(::kOfxPropKeyString)]
            key_string: String,
            #[prop(::kOfxPropKeySym)]
            key_sym: Int,
            #[prop(::kOfxPropTime)]
            time: Double,
        }
    }
    #[openfx_internal_macros::low_make_property_set_structs]
    mod __ {
        #[propset(write = "host")]
        struct ActionKeyUpIn {
            #[prop(::kOfxImageEffectPropRenderScale)]
            image_effect_render_scale: [Double; 2],
            #[prop(::kOfxPropEffectInstance)]
            effect_instance: Pointer,
            #[prop(::kOfxPropKeyString)]
            key_string: String,
            #[prop(::kOfxPropKeySym)]
            key_sym: Int,
            #[prop(::kOfxPropTime)]
            time: Double,
        }
    }
    #[openfx_internal_macros::low_make_property_set_structs]
    mod __ {
        #[propset(write = "host")]
        struct ActionLoseFocusIn {
            #[prop(::kOfxImageEffectPropRenderScale)]
            image_effect_render_scale: [Double; 2],
            #[prop(::kOfxInteractPropBackgroundColour)]
            interact_background_colour: [Double; 3],
            #[prop(::kOfxInteractPropPixelScale)]
            interact_pixel_scale: [Double; 2],
            #[prop(::kOfxPropEffectInstance)]
            effect_instance: Pointer,
            #[prop(::kOfxPropTime)]
            time: Double,
        }
    }
    #[openfx_internal_macros::low_make_property_set_structs]
    mod __ {
        #[propset(write = "host")]
        struct ActionPenDownIn {
            #[prop(::kOfxImageEffectPropRenderScale)]
            image_effect_render_scale: [Double; 2],
            #[prop(::kOfxInteractPropBackgroundColour)]
            interact_background_colour: [Double; 3],
            #[prop(::kOfxInteractPropPenPosition)]
            interact_pen_position: [Double; 2],
            #[prop(::kOfxInteractPropPenPressure)]
            interact_pen_pressure: Double,
            #[prop(::kOfxInteractPropPenViewportPosition)]
            interact_pen_viewport_position: [Int; 2],
            #[prop(::kOfxInteractPropPixelScale)]
            interact_pixel_scale: [Double; 2],
            #[prop(::kOfxPropEffectInstance)]
            effect_instance: Pointer,
            #[prop(::kOfxPropTime)]
            time: Double,
        }
    }
    #[openfx_internal_macros::low_make_property_set_structs]
    mod __ {
        #[propset(write = "host")]
        struct ActionPenMotionIn {
            #[prop(::kOfxImageEffectPropRenderScale)]
            image_effect_render_scale: [Double; 2],
            #[prop(::kOfxInteractPropBackgroundColour)]
            interact_background_colour: [Double; 3],
            #[prop(::kOfxInteractPropPenPosition)]
            interact_pen_position: [Double; 2],
            #[prop(::kOfxInteractPropPenPressure)]
            interact_pen_pressure: Double,
            #[prop(::kOfxInteractPropPenViewportPosition)]
            interact_pen_viewport_position: [Int; 2],
            #[prop(::kOfxInteractPropPixelScale)]
            interact_pixel_scale: [Double; 2],
            #[prop(::kOfxPropEffectInstance)]
            effect_instance: Pointer,
            #[prop(::kOfxPropTime)]
            time: Double,
        }
    }
    #[openfx_internal_macros::low_make_property_set_structs]
    mod __ {
        #[propset(write = "host")]
        struct ActionPenUpIn {
            #[prop(::kOfxImageEffectPropRenderScale)]
            image_effect_render_scale: [Double; 2],
            #[prop(::kOfxInteractPropBackgroundColour)]
            interact_background_colour: [Double; 3],
            #[prop(::kOfxInteractPropPenPosition)]
            interact_pen_position: [Double; 2],
            #[prop(::kOfxInteractPropPenPressure)]
            interact_pen_pressure: Double,
            #[prop(::kOfxInteractPropPenViewportPosition)]
            interact_pen_viewport_position: [Int; 2],
            #[prop(::kOfxInteractPropPixelScale)]
            interact_pixel_scale: [Double; 2],
            #[prop(::kOfxPropEffectInstance)]
            effect_instance: Pointer,
            #[prop(::kOfxPropTime)]
            time: Double,
        }
    }
}
