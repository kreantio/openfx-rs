use std::{
    collections::HashSet,
    ffi::{CStr, c_uint, c_void},
    marker::PhantomData,
    ptr::NonNull,
    sync::{Arc, OnceLock},
};

use openfx::{low::StatusError, low_plugin::actions::image_effect::ImageEffectAction};

use crate::{
    actions::{
        self, CommonActionError, CommonActionOutput, CommonActionResult,
        image_effect::BaseActionSurroundings,
    },
    host::Host,
    plugin_instance::{
        PluginInstance, PluginInstanceCreator, PluginInstanceDestroyer, PluginInstanceRetriever,
    },
};

#[cfg(feature = "tracing")]
use crate::__TRACING_DISPATCH;

pub struct PluginManager<T: Plugin> {
    _plugin: PhantomData<T>,

    instance_tracker: PluginInstanceTracker,

    host: OnceLock<Host>,
}

/// `#[derive(Default)]` would require `T: Default` for [`PluginManager<T>`] to
/// implement [`Default`].
impl<T: Plugin> Default for PluginManager<T> {
    fn default() -> Self {
        Self {
            _plugin: PhantomData,
            instance_tracker: PluginInstanceTracker::default(),
            host: OnceLock::new(),
        }
    }
}

impl<T: Plugin> PluginManager<T> {
    /// The [`crate::plugin_struct_ex`] macro internally wires this function to
    /// the host.
    ///
    /// ## Safety
    ///
    /// This function is meant to be exposed to the host and called by it. We
    /// hope the host behaves correctly, but that is outside our control.
    pub unsafe fn __set_host(&self, host: openfx::low_plugin::Host) {
        cfg_select! {
            feature = "tracing" => match __TRACING_DISPATCH.get() {
                Some(dispatch) => {
                    let _guard = tracing::dispatcher::set_default(dispatch);
                    self.set_host(host);
                }
                None => {
                    self.set_host(host);
                }
            },
            _ => {
                self.set_host(host);
            }
        }
    }

    /// The [`crate::plugin_struct_ex`] macro internally wires this function to
    /// the host.
    ///
    /// ## Safety
    ///
    /// This function is meant to be exposed to the host and called by it. We
    /// hope the host behaves correctly, but that is outside our control.
    pub unsafe fn __main_entry(&self, action: ImageEffectAction) -> openfx::low::OutboundResult {
        cfg_select! {
            feature = "tracing" => match __TRACING_DISPATCH.get() {
                Some(dispatch) => {
                    let _guard = tracing::dispatcher::set_default(dispatch);
                    self.main_entry(action)
                }
                None => self.main_entry(action),
            },
            _ => self.main_entry(action),
        }
    }

    fn set_host(&self, host: openfx::low_plugin::Host) {
        if self.host.set(unsafe { Host::from_low(host) }).is_err() {
            #[cfg(feature = "tracing")]
            tracing::warn!("`OfxPlugin::setHost` has been called more than once! Ignoring.");
        }
    }
    fn main_entry(&self, action: ImageEffectAction) -> openfx::low::OutboundResult {
        let Some(host) = self.host.get() else {
            #[cfg(feature = "tracing")]
            tracing::warn!(
                "`OfxPlugin::setHost` has not been called before `OfxPlugin::mainEntry`. Ignoring the incoming action."
            );
            return openfx::low::OutboundResult::Err(StatusError::Failed);
        };
        let s = actions::image_effect::BaseActionSurroundings::new(host, &action);

        let result = self.handle_action(host, &s, &action);

        let result = T::handle_post_all(&s, action, result);

        let status = match result {
            Ok(output) => output.status(),
            Err(err) => err.status(),
        };

        // TODO: Add a convenient function in `openfx`.
        if let Some(status_err) = StatusError::try_from_sys(status.sys()) {
            Err(status_err)
        } else {
            Ok(status)
        }
    }

    fn handle_action(
        &self,
        host: &Host,
        s: &BaseActionSurroundings,
        action: &ImageEffectAction,
    ) -> CommonActionResult {
        match action {
            ImageEffectAction::BeginInstanceChanged {
                handle: _,
                in_args: _,
                sys_out_args: _,
            } => T::handle_begin_instance_changed(s),
            ImageEffectAction::BeginInstanceEdit {
                handle: _,
                sys_in_args: _,
                sys_out_args: _,
            } => T::handle_begin_instance_edit(s),
            ImageEffectAction::CreateInstance {
                handle,
                sys_in_args: _,
                sys_out_args: _,
            } => {
                let s_prop = host
                    .low_property_suite_v1()
                    .map_err(CommonActionError::from)?;
                let s_ifx = host.low_image_effect_suite_v1()?;
                let s = actions::image_effect::ActionCreateInstanceSurroundings::new(s, handle);
                let instance_creator =
                    PluginInstanceCreator::new(s_prop, s_ifx, handle, &self.instance_tracker);
                T::handle_create_instance(&s, &instance_creator)
            }
            ImageEffectAction::Describe {
                handle,
                sys_in_args: _,
                sys_out_args: _,
            } => {
                let s = actions::image_effect::ActionDescribeSurroundings::new(s, handle);
                T::handle_describe(&s)
            }
            ImageEffectAction::DestroyInstance {
                handle,
                sys_in_args: _,
                sys_out_args: _,
            } => {
                let s_prop = host
                    .low_property_suite_v1()
                    .map_err(CommonActionError::from)?;
                let s_ifx = host.low_image_effect_suite_v1()?;
                let s = actions::image_effect::ActionDestroyInstanceSurroundings::new(s, handle);
                let instance_destroyer =
                    PluginInstanceDestroyer::new(s_prop, s_ifx, handle, &self.instance_tracker);
                T::handle_destroy_instance(&s, &instance_destroyer)
            }
            ImageEffectAction::Dialog {
                sys_handle: _,
                sys_in_args: _,
                sys_out_args: _,
            } => T::handle_dialog(s),
            ImageEffectAction::EndInstanceChanged {
                handle: _,
                in_args: _,
                sys_out_args: _,
            } => T::handle_end_instance_changed(s),
            ImageEffectAction::EndInstanceEdit {
                handle: _,
                sys_in_args: _,
                sys_out_args: _,
            } => T::handle_end_instance_edit(s),
            ImageEffectAction::InstanceChanged {
                handle: _,
                in_args: _,
                sys_out_args: _,
            } => T::handle_instance_changed(s),
            ImageEffectAction::Load {
                sys_handle: _,
                sys_in_args: _,
                sys_out_args: _,
            } => T::handle_load(s),
            ImageEffectAction::OpenGLContextAttached {
                handle: _,
                sys_in_args: _,
                sys_out_args: _,
            } => T::handle_opengl_context_attached(s),
            ImageEffectAction::OpenGLContextDetached {
                handle: _,
                sys_in_args: _,
                sys_out_args: _,
            } => T::handle_opengl_context_detached(s),
            ImageEffectAction::PurgeCaches {
                handle: _,
                sys_in_args: _,
                sys_out_args: _,
            } => T::handle_purge_caches(s),
            ImageEffectAction::SyncPrivateData {
                handle: _,
                sys_in_args: _,
                sys_out_args: _,
            } => T::handle_sync_private_data(s),
            ImageEffectAction::Unload {
                sys_handle: _,
                sys_in_args: _,
                sys_out_args: _,
            } => T::handle_unload(s),
            ImageEffectAction::BeginSequenceRender {
                handle: _,
                in_args: _,
                sys_out_args: _,
            } => T::handle_begin_sequence_render(s),
            ImageEffectAction::DescribeInContext {
                handle,
                in_args,
                sys_out_args: _,
            } => {
                let s = actions::image_effect::ActionDescribeInContextSurroundings::new(
                    s, handle, in_args,
                );
                T::handle_describe_in_context(&s)
            }
            ImageEffectAction::EndSequenceRender {
                handle: _,
                in_args: _,
                sys_out_args: _,
            } => T::handle_end_sequence_render(s),
            ImageEffectAction::GetClipPreferences {
                handle: _,
                sys_in_args: _,
                out_args: _,
            } => T::handle_get_clip_preferences(s),
            ImageEffectAction::GetFramesNeeded {
                handle: _,
                in_args: _,
                sys_out_args: _,
            } => T::handle_get_frames_needed(s),
            ImageEffectAction::GetOutputColourspace {
                handle: _,
                in_args: _,
                out_args: _,
            } => T::handle_get_output_colourspace(s),
            ImageEffectAction::GetRegionOfDefinition {
                handle: _,
                in_args: _,
                out_args: _,
            } => T::handle_get_region_of_definition(s),
            ImageEffectAction::GetRegionsOfInterest {
                handle: _,
                in_args: _,
                sys_out_args: _,
            } => T::handle_get_regions_of_interest(s),
            ImageEffectAction::GetTimeDomain {
                handle: _,
                sys_in_args: _,
                out_args: _,
            } => T::handle_get_time_domain(s),
            ImageEffectAction::IsIdentity {
                handle,
                in_args,
                out_args,
            } => {
                let s_prop = host
                    .low_property_suite_v1()
                    .map_err(CommonActionError::from)?;
                let s_ifx = host.low_image_effect_suite_v1()?;
                let s = actions::image_effect::ActionIsIdentitySurroundings::new(
                    s, handle, in_args, out_args,
                );
                let instance_retriever =
                    PluginInstanceRetriever::new(s_prop, s_ifx, handle, &self.instance_tracker);
                T::handle_is_identity(&s, &instance_retriever)
            }
            ImageEffectAction::Render {
                handle: _,
                in_args: _,
                sys_out_args: _,
            } => T::handle_render(s),
            _ => CommonActionResult::Ok(CommonActionOutput::ReplyDefault),
        }
    }
}

#[derive(Default)]
pub(crate) struct PluginInstanceTracker(Arc<parking_lot::RwLock<HashSet<PluginInstancePointer>>>);

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
struct PluginInstancePointer(NonNull<c_void>);
unsafe impl Send for PluginInstancePointer {}
unsafe impl Sync for PluginInstancePointer {}

impl PluginInstanceTracker {
    pub fn insert(&self, ptr: NonNull<c_void>) {
        let mut tracker = self.0.write();
        tracker.insert(PluginInstancePointer(ptr));
    }
    pub fn remove(&self, ptr: NonNull<c_void>) -> bool {
        let mut tracker = self.0.write();
        tracker.remove(&PluginInstancePointer(ptr))
    }
    pub fn contains(&self, ptr: NonNull<c_void>) -> bool {
        let tracker = self.0.read();
        tracker.contains(&PluginInstancePointer(ptr))
    }
}

pub trait Plugin {
    const PLUGIN_IDENTIFIER: &'static CStr;
    const PLUGIN_VERSION_MAJOR: c_uint;
    const PLUGIN_VERSION_MINOR: c_uint;

    type Instance: PluginInstance;

    fn handle_begin_instance_changed(
        #[allow(unused_variables)]
        s: &actions::image_effect::ActionBeginInstanceChangedSurroundings,
    ) -> actions::image_effect::ActionBeginInstanceChangedResult {
        Ok(CommonActionOutput::ReplyDefault)
    }
    fn handle_begin_instance_edit(
        #[allow(unused_variables)] s: &actions::image_effect::ActionBeginInstanceEditSurroundings,
    ) -> actions::image_effect::ActionBeginInstanceEditResult {
        Ok(CommonActionOutput::ReplyDefault)
    }
    fn handle_create_instance(
        s: &actions::image_effect::ActionCreateInstanceSurroundings,
        instance_creator: &PluginInstanceCreator<'_, Self::Instance>,
    ) -> actions::image_effect::ActionCreateInstanceResult;
    fn handle_describe(
        #[allow(unused_variables)] s: &actions::image_effect::ActionDescribeSurroundings,
    ) -> actions::image_effect::ActionDescribeResult {
        Ok(CommonActionOutput::ReplyDefault)
    }
    fn handle_destroy_instance(
        #[allow(unused_variables)] s: &actions::image_effect::ActionDestroyInstanceSurroundings,
        instance_destroyer: &PluginInstanceDestroyer<'_, Self::Instance>,
    ) -> actions::image_effect::ActionDestroyInstanceResult {
        let Some(instance) = instance_destroyer.destroy()? else {
            return Ok(CommonActionOutput::ReplyDefault);
        };
        instance.handle_destroy_instance(s)
    }
    fn handle_dialog(
        #[allow(unused_variables)] s: &actions::image_effect::ActionDialogSurroundings,
    ) -> actions::image_effect::ActionDialogResult {
        Ok(CommonActionOutput::ReplyDefault)
    }
    fn handle_end_instance_changed(
        #[allow(unused_variables)] s: &actions::image_effect::ActionEndInstanceChangedSurroundings,
    ) -> actions::image_effect::ActionEndInstanceChangedResult {
        Ok(CommonActionOutput::ReplyDefault)
    }
    fn handle_end_instance_edit(
        #[allow(unused_variables)] s: &actions::image_effect::ActionEndInstanceEditSurroundings,
    ) -> actions::image_effect::ActionEndInstanceEditResult {
        Ok(CommonActionOutput::ReplyDefault)
    }
    fn handle_instance_changed(
        #[allow(unused_variables)] s: &actions::image_effect::ActionInstanceChangedSurroundings,
    ) -> actions::image_effect::ActionInstanceChangedResult {
        Ok(CommonActionOutput::ReplyDefault)
    }
    fn handle_load(
        #[allow(unused_variables)] s: &actions::image_effect::ActionLoadSurroundings,
    ) -> actions::image_effect::ActionLoadResult {
        Ok(CommonActionOutput::ReplyDefault)
    }
    fn handle_opengl_context_attached(
        #[allow(unused_variables)]
        s: &actions::image_effect::ActionOpenGLContextAttachedSurroundings,
    ) -> actions::image_effect::ActionOpenGLContextAttachedResult {
        Ok(CommonActionOutput::ReplyDefault)
    }
    fn handle_opengl_context_detached(
        #[allow(unused_variables)]
        s: &actions::image_effect::ActionOpenGLContextDetachedSurroundings,
    ) -> actions::image_effect::ActionOpenGLContextDetachedResult {
        Ok(CommonActionOutput::ReplyDefault)
    }
    fn handle_purge_caches(
        #[allow(unused_variables)] s: &actions::image_effect::ActionPurgeCachesSurroundings,
    ) -> actions::image_effect::ActionPurgeCachesResult {
        Ok(CommonActionOutput::ReplyDefault)
    }
    fn handle_sync_private_data(
        #[allow(unused_variables)] s: &actions::image_effect::ActionSyncPrivateDataSurroundings,
    ) -> actions::image_effect::ActionSyncPrivateDataResult {
        Ok(CommonActionOutput::ReplyDefault)
    }
    fn handle_unload(
        #[allow(unused_variables)] s: &actions::image_effect::ActionUnloadSurroundings,
    ) -> actions::image_effect::ActionUnloadResult {
        Ok(CommonActionOutput::ReplyDefault)
    }
    fn handle_begin_sequence_render(
        #[allow(unused_variables)] s: &actions::image_effect::ActionBeginSequenceRenderSurroundings,
    ) -> actions::image_effect::ActionBeginSequenceRenderResult {
        Ok(CommonActionOutput::ReplyDefault)
    }
    fn handle_describe_in_context(
        #[allow(unused_variables)] s: &actions::image_effect::ActionDescribeInContextSurroundings,
    ) -> actions::image_effect::ActionDescribeInContextResult {
        Ok(CommonActionOutput::ReplyDefault)
    }
    fn handle_end_sequence_render(
        #[allow(unused_variables)] s: &actions::image_effect::ActionEndSequenceRenderSurroundings,
    ) -> actions::image_effect::ActionEndSequenceRenderResult {
        Ok(CommonActionOutput::ReplyDefault)
    }
    fn handle_get_clip_preferences(
        #[allow(unused_variables)] s: &actions::image_effect::ActionGetClipPreferencesSurroundings,
    ) -> actions::image_effect::ActionGetClipPreferencesResult {
        Ok(CommonActionOutput::ReplyDefault)
    }
    fn handle_get_frames_needed(
        #[allow(unused_variables)] s: &actions::image_effect::ActionGetFramesNeededSurroundings,
    ) -> actions::image_effect::ActionGetFramesNeededResult {
        Ok(CommonActionOutput::ReplyDefault)
    }
    fn handle_get_output_colourspace(
        #[allow(unused_variables)]
        s: &actions::image_effect::ActionGetOutputColourspaceSurroundings,
    ) -> actions::image_effect::ActionGetOutputColourspaceResult {
        Ok(CommonActionOutput::ReplyDefault)
    }
    fn handle_get_region_of_definition(
        #[allow(unused_variables)]
        s: &actions::image_effect::ActionGetRegionOfDefinitionSurroundings,
    ) -> actions::image_effect::ActionGetRegionOfDefinitionResult {
        Ok(CommonActionOutput::ReplyDefault)
    }
    fn handle_get_regions_of_interest(
        #[allow(unused_variables)]
        s: &actions::image_effect::ActionGetRegionsOfInterestSurroundings,
    ) -> actions::image_effect::ActionGetRegionsOfInterestResult {
        Ok(CommonActionOutput::ReplyDefault)
    }
    fn handle_get_time_domain(
        #[allow(unused_variables)] s: &actions::image_effect::ActionGetTimeDomainSurroundings,
    ) -> actions::image_effect::ActionGetTimeDomainResult {
        Ok(CommonActionOutput::ReplyDefault)
    }
    fn handle_is_identity(
        #[allow(unused_variables)] s: &actions::image_effect::ActionIsIdentitySurroundings,
        instance_retriever: &PluginInstanceRetriever<'_, Self::Instance>,
    ) -> actions::image_effect::ActionIsIdentityResult {
        let Some(instance) = instance_retriever.retrieve()? else {
            return Ok(CommonActionOutput::ReplyDefault);
        };
        instance.handle_is_identity(s)
    }
    fn handle_render(
        #[allow(unused_variables)] s: &actions::image_effect::ActionRenderSurroundings,
    ) -> actions::image_effect::ActionRenderResult {
        Ok(CommonActionOutput::ReplyDefault)
    }

    fn handle_post_all(
        #[allow(unused_variables)] s: &actions::image_effect::BaseActionSurroundings,
        #[allow(unused_variables)] action: ImageEffectAction,
        previous_result: CommonActionResult,
    ) -> CommonActionResult {
        previous_result
    }
}
