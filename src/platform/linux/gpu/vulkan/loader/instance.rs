use std::ffi::c_char;
use std::ptr::{null, null_mut};

use super::super::types::*;

pub(super) unsafe fn try_create_instance(
    create_instance: PfnVkCreateInstance,
    extensions: &[*const c_char],
    app_info: &VkApplicationInfo,
) -> Option<VkInstance> {
    let mut instance: VkInstance = null_mut();
    let create_info = VkInstanceCreateInfo {
        s_type: 1,
        p_next: null(),
        flags: 0,
        p_application_info: app_info,
        enabled_layer_count: 0,
        pp_enabled_layer_names: null(),
        enabled_extension_count: extensions.len() as _,
        pp_enabled_extension_names: extensions.as_ptr(),
    };
    unsafe {
        let res = create_instance(&create_info, null(), &mut instance);
        if res != VK_SUCCESS {
            sinf_debug!("vkCreateInstance failed: {res}");
            None
        } else {
            Some(instance)
        }
    }
}
