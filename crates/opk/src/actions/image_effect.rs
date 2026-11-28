use std::ffi::c_void;

use openfx::{
    low_plugin::actions::image_effect::ImageEffectAction, sys::core::OfxPropertySetStruct,
};

use crate::{actions::CommonActionResult, host::Host};

pub struct BaseActionSurroundings<'a> {
    host: &'a Host,

    sys_handle: *const c_void,
    sys_in_args: *mut OfxPropertySetStruct,
    sys_out_args: *mut OfxPropertySetStruct,
}

impl<'a> BaseActionSurroundings<'a> {
    pub fn new(host: &'a Host, action: &ImageEffectAction) -> Self {
        Self {
            host,
            sys_handle: action.sys_handle(),
            sys_in_args: action.sys_in_args(),
            sys_out_args: action.sys_out_args(),
        }
    }

    pub fn host(&self) -> &Host {
        self.host
    }

    pub fn sys_handle(&self) -> *const c_void {
        self.sys_handle
    }
    pub fn sys_in_args(&self) -> *mut OfxPropertySetStruct {
        self.sys_in_args
    }
    pub fn sys_out_args(&self) -> *mut OfxPropertySetStruct {
        self.sys_out_args
    }
}

#[openfx_internal_macros::opk_make_action_surroundings_structs]
mod __ {
    struct ActionBeginInstanceChangedSurroundings;
    struct ActionBeginInstanceEditSurroundings;
    struct ActionCreateInstanceSurroundings {
        #[handle]
        image_effect_instance: ImageEffectInstance,
    }
    struct ActionDescribeSurroundings {
        #[handle]
        image_effect_descriptor: ImageEffectDescriptor,
    }
    struct ActionDestroyInstanceSurroundings {
        #[handle]
        image_effect_instance: ImageEffectInstance,
    }
    struct ActionDialogSurroundings;
    struct ActionEndInstanceChangedSurroundings;
    struct ActionEndInstanceEditSurroundings;
    struct ActionInstanceChangedSurroundings;
    struct ActionLoadSurroundings;
    struct ActionOpenGLContextAttachedSurroundings;
    struct ActionOpenGLContextDetachedSurroundings;
    struct ActionPurgeCachesSurroundings;
    struct ActionSyncPrivateDataSurroundings;
    struct ActionUnloadSurroundings;
    struct ActionBeginSequenceRenderSurroundings;
    struct ActionDescribeInContextSurroundings {
        #[handle]
        image_effect_descriptor: ImageEffectDescriptor,
        in_args: ActionDescribeInContextIn,
    }
    struct ActionEndSequenceRenderSurroundings;
    struct ActionGetClipPreferencesSurroundings;
    struct ActionGetFramesNeededSurroundings;
    struct ActionGetOutputColourspaceSurroundings;
    struct ActionGetRegionOfDefinitionSurroundings;
    struct ActionGetRegionsOfInterestSurroundings;
    struct ActionGetTimeDomainSurroundings;
    struct ActionIsIdentitySurroundings {
        #[handle]
        image_effect_instance: ImageEffectInstance,
        in_args: ActionIsIdentityIn,
        out_args: ActionIsIdentityOut,
    }
    struct ActionRenderSurroundings;
}

pub type ActionBeginInstanceChangedResult = CommonActionResult;
pub type ActionBeginInstanceEditResult = CommonActionResult;
pub type ActionCreateInstanceResult = CommonActionResult;
pub type ActionDescribeResult = CommonActionResult;
pub type ActionDestroyInstanceResult = CommonActionResult;
pub type ActionDialogResult = CommonActionResult;
pub type ActionEndInstanceChangedResult = CommonActionResult;
pub type ActionEndInstanceEditResult = CommonActionResult;
pub type ActionInstanceChangedResult = CommonActionResult;
pub type ActionLoadResult = CommonActionResult;
pub type ActionOpenGLContextAttachedResult = CommonActionResult;
pub type ActionOpenGLContextDetachedResult = CommonActionResult;
pub type ActionPurgeCachesResult = CommonActionResult;
pub type ActionSyncPrivateDataResult = CommonActionResult;
pub type ActionUnloadResult = CommonActionResult;
pub type ActionBeginSequenceRenderResult = CommonActionResult;
pub type ActionDescribeInContextResult = CommonActionResult;
pub type ActionEndSequenceRenderResult = CommonActionResult;
pub type ActionGetClipPreferencesResult = CommonActionResult;
pub type ActionGetFramesNeededResult = CommonActionResult;
pub type ActionGetOutputColourspaceResult = CommonActionResult;
pub type ActionGetRegionOfDefinitionResult = CommonActionResult;
pub type ActionGetRegionsOfInterestResult = CommonActionResult;
pub type ActionGetTimeDomainResult = CommonActionResult;
pub type ActionIsIdentityResult = CommonActionResult;
pub type ActionRenderResult = CommonActionResult;
