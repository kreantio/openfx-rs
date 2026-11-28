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

pub type ActionBeginInstanceChangedSurroundings<'a> = BaseActionSurroundings<'a>;
pub type ActionBeginInstanceChangedResult = CommonActionResult;

pub type ActionBeginInstanceEditSurroundings<'a> = BaseActionSurroundings<'a>;
pub type ActionBeginInstanceEditResult = CommonActionResult;

pub struct ActionCreateInstanceSurroundings<'a> {
    base: &'a BaseActionSurroundings<'a>,

    low_image_effect_instance: &'a openfx::low_plugin::objects::ImageEffectInstance,
}
impl<'a> ActionCreateInstanceSurroundings<'a> {
    pub fn new(
        base: &'a BaseActionSurroundings<'a>,
        low_handle: &'a openfx::low_plugin::objects::ImageEffectInstance,
    ) -> Self {
        Self {
            base,
            low_image_effect_instance: low_handle,
        }
    }

    pub fn host(&self) -> &Host {
        self.base.host()
    }

    pub fn low_image_effect_instance(
        &self,
    ) -> &'a openfx::low_plugin::objects::ImageEffectInstance {
        self.low_image_effect_instance
    }
    pub fn sys_in_args(&self) -> *mut OfxPropertySetStruct {
        self.base.sys_in_args()
    }
    pub fn sys_out_args(&self) -> *mut OfxPropertySetStruct {
        self.base.sys_out_args()
    }
}
pub type ActionCreateInstanceResult = CommonActionResult;

pub struct ActionDescribeSurroundings<'a> {
    base: &'a BaseActionSurroundings<'a>,

    low_image_effect_descriptor: &'a openfx::low_plugin::objects::ImageEffectDescriptor,
}
impl<'a> ActionDescribeSurroundings<'a> {
    pub fn new(
        base: &'a BaseActionSurroundings<'a>,
        low_handle: &'a openfx::low_plugin::objects::ImageEffectDescriptor,
    ) -> Self {
        Self {
            base,
            low_image_effect_descriptor: low_handle,
        }
    }

    pub fn host(&self) -> &Host {
        self.base.host()
    }

    pub fn low_image_effect_descriptor(
        &self,
    ) -> &'a openfx::low_plugin::objects::ImageEffectDescriptor {
        self.low_image_effect_descriptor
    }
    pub fn sys_in_args(&self) -> *mut OfxPropertySetStruct {
        self.base.sys_in_args()
    }
    pub fn sys_out_args(&self) -> *mut OfxPropertySetStruct {
        self.base.sys_out_args()
    }
}
pub type ActionDescribeResult = CommonActionResult;

pub struct ActionDestroyInstanceSurroundings<'a> {
    base: &'a BaseActionSurroundings<'a>,

    low_image_effect_instance: &'a openfx::low_plugin::objects::ImageEffectInstance,
}
impl<'a> ActionDestroyInstanceSurroundings<'a> {
    pub fn new(
        base: &'a BaseActionSurroundings<'a>,
        low_handle: &'a openfx::low_plugin::objects::ImageEffectInstance,
    ) -> Self {
        Self {
            base,
            low_image_effect_instance: low_handle,
        }
    }

    pub fn host(&self) -> &Host {
        self.base.host()
    }

    pub fn low_image_effect_instance(
        &self,
    ) -> &'a openfx::low_plugin::objects::ImageEffectInstance {
        self.low_image_effect_instance
    }
    pub fn sys_in_args(&self) -> *mut OfxPropertySetStruct {
        self.base.sys_in_args()
    }
    pub fn sys_out_args(&self) -> *mut OfxPropertySetStruct {
        self.base.sys_out_args()
    }
}
pub type ActionDestroyInstanceResult = CommonActionResult;

pub type ActionDialogSurroundings<'a> = BaseActionSurroundings<'a>;
pub type ActionDialogResult = CommonActionResult;

pub type ActionEndInstanceChangedSurroundings<'a> = BaseActionSurroundings<'a>;
pub type ActionEndInstanceChangedResult = CommonActionResult;

pub type ActionEndInstanceEditSurroundings<'a> = BaseActionSurroundings<'a>;
pub type ActionEndInstanceEditResult = CommonActionResult;

pub type ActionInstanceChangedSurroundings<'a> = BaseActionSurroundings<'a>;
pub type ActionInstanceChangedResult = CommonActionResult;

pub type ActionLoadSurroundings<'a> = BaseActionSurroundings<'a>;
pub type ActionLoadResult = CommonActionResult;

pub type ActionOpenGLContextAttachedSurroundings<'a> = BaseActionSurroundings<'a>;
pub type ActionOpenGLContextAttachedResult = CommonActionResult;

pub type ActionOpenGLContextDetachedSurroundings<'a> = BaseActionSurroundings<'a>;
pub type ActionOpenGLContextDetachedResult = CommonActionResult;

pub type ActionPurgeCachesSurroundings<'a> = BaseActionSurroundings<'a>;
pub type ActionPurgeCachesResult = CommonActionResult;

pub type ActionSyncPrivateDataSurroundings<'a> = BaseActionSurroundings<'a>;
pub type ActionSyncPrivateDataResult = CommonActionResult;

pub type ActionUnloadSurroundings<'a> = BaseActionSurroundings<'a>;
pub type ActionUnloadResult = CommonActionResult;

pub type ActionBeginSequenceRenderSurroundings<'a> = BaseActionSurroundings<'a>;
pub type ActionBeginSequenceRenderResult = CommonActionResult;

pub struct ActionDescribeInContextSurroundings<'a> {
    base: &'a BaseActionSurroundings<'a>,

    low_image_effect_descriptor: &'a openfx::low_plugin::objects::ImageEffectDescriptor,
    low_in_args: &'a openfx::low_plugin::actions::image_effect::ActionDescribeInContextIn,
}
impl<'a> ActionDescribeInContextSurroundings<'a> {
    pub fn new(
        base: &'a BaseActionSurroundings<'a>,
        low_handle: &'a openfx::low_plugin::objects::ImageEffectDescriptor,
        low_in_args: &'a openfx::low_plugin::actions::image_effect::ActionDescribeInContextIn,
    ) -> Self {
        Self {
            base,
            low_image_effect_descriptor: low_handle,
            low_in_args,
        }
    }

    pub fn host(&self) -> &Host {
        self.base.host()
    }

    pub fn low_image_effect_descriptor(
        &self,
    ) -> &'a openfx::low_plugin::objects::ImageEffectDescriptor {
        self.low_image_effect_descriptor
    }
    pub fn low_in_args(
        &self,
    ) -> &'a openfx::low_plugin::actions::image_effect::ActionDescribeInContextIn {
        self.low_in_args
    }
    pub fn sys_out_args(&self) -> *mut OfxPropertySetStruct {
        self.base.sys_out_args()
    }
}
pub type ActionDescribeInContextResult = CommonActionResult;

pub type ActionEndSequenceRenderSurroundings<'a> = BaseActionSurroundings<'a>;
pub type ActionEndSequenceRenderResult = CommonActionResult;

pub type ActionGetClipPreferencesSurroundings<'a> = BaseActionSurroundings<'a>;
pub type ActionGetClipPreferencesResult = CommonActionResult;

pub type ActionGetFramesNeededSurroundings<'a> = BaseActionSurroundings<'a>;
pub type ActionGetFramesNeededResult = CommonActionResult;

pub type ActionGetOutputColourspaceSurroundings<'a> = BaseActionSurroundings<'a>;
pub type ActionGetOutputColourspaceResult = CommonActionResult;

pub type ActionGetRegionOfDefinitionSurroundings<'a> = BaseActionSurroundings<'a>;
pub type ActionGetRegionOfDefinitionResult = CommonActionResult;

pub type ActionGetRegionsOfInterestSurroundings<'a> = BaseActionSurroundings<'a>;
pub type ActionGetRegionsOfInterestResult = CommonActionResult;

pub type ActionGetTimeDomainSurroundings<'a> = BaseActionSurroundings<'a>;
pub type ActionGetTimeDomainResult = CommonActionResult;

pub struct ActionIsIdentitySurroundings<'a> {
    base: &'a BaseActionSurroundings<'a>,

    low_image_effect_instance: &'a openfx::low_plugin::objects::ImageEffectInstance,
    low_in_args: &'a openfx::low_plugin::actions::image_effect::ActionIsIdentityIn,
    low_out_args: &'a openfx::low_plugin::actions::image_effect::ActionIsIdentityOut,
}
impl<'a> ActionIsIdentitySurroundings<'a> {
    pub fn new(
        base: &'a BaseActionSurroundings<'a>,
        low_handle: &'a openfx::low_plugin::objects::ImageEffectInstance,
        low_in_args: &'a openfx::low_plugin::actions::image_effect::ActionIsIdentityIn,
        low_out_args: &'a openfx::low_plugin::actions::image_effect::ActionIsIdentityOut,
    ) -> Self {
        Self {
            base,
            low_image_effect_instance: low_handle,
            low_in_args,
            low_out_args,
        }
    }

    pub fn host(&self) -> &Host {
        self.base.host()
    }

    pub fn low_image_effect_instance(
        &self,
    ) -> &'a openfx::low_plugin::objects::ImageEffectInstance {
        self.low_image_effect_instance
    }
    pub fn low_in_args(&self) -> &'a openfx::low_plugin::actions::image_effect::ActionIsIdentityIn {
        self.low_in_args
    }
    pub fn low_out_args(
        &self,
    ) -> &'a openfx::low_plugin::actions::image_effect::ActionIsIdentityOut {
        self.low_out_args
    }
}
pub type ActionIsIdentityResult = CommonActionResult;

pub type ActionRenderSurroundings<'a> = BaseActionSurroundings<'a>;
pub type ActionRenderResult = CommonActionResult;
