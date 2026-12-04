use objc2_core_foundation::{
    CFArray, CFDictionary, CFNumber, CFRetained, CFString, kCFAllocatorDefault,
};
use objc2_io_kit::{IOHIDEventSystemClient, IOHIDServiceClient};

use crate::sys::inner::ffi::{
    HID_DEVICE_PROPERTY_PRIMARY_USAGE, HID_DEVICE_PROPERTY_PRIMARY_USAGE_PAGE,
    HID_DEVICE_PROPERTY_PRODUCT, IOHIDEventSystemClientCreate, IOHIDEventSystemClientSetMatching,
    kHIDPage_AppleVendor, kHIDUsage_AppleVendor_TemperatureSensor, kIOHIDSerialNumberKey,
};
use crate::{Component, Error};

use super::ComponentInner;

pub(crate) struct ComponentsInner {
    pub(crate) components: Vec<Component>,
    client: Option<CFRetained<IOHIDEventSystemClient>>,
}

// SAFETY: `ComponentsInner::client` is never updated in a `&self` context.
unsafe impl Send for ComponentsInner {}
unsafe impl Sync for ComponentsInner {}

impl ComponentsInner {
    pub(crate) fn new() -> Result<Self, Error> {
        Ok(Self {
            components: vec![],
            client: None,
        })
    }

    pub(crate) fn list(&self) -> &[Component] {
        &self.components
    }

    pub(crate) fn list_mut(&mut self) -> &mut [Component] {
        &mut self.components
    }

    pub(crate) fn refresh(&mut self) {
        let keys = [
            &*CFString::from_static_str(HID_DEVICE_PROPERTY_PRIMARY_USAGE_PAGE),
            &*CFString::from_static_str(HID_DEVICE_PROPERTY_PRIMARY_USAGE),
        ];

        let nums = [
            &*CFNumber::new_i32(kHIDPage_AppleVendor),
            &*CFNumber::new_i32(kHIDUsage_AppleVendor_TemperatureSensor),
        ];

        let matches = CFDictionary::from_slices(&keys, &nums);
        let matches = matches.as_opaque();

        unsafe {
            if self.client.is_none() {
                let Some(client) = IOHIDEventSystemClientCreate(kCFAllocatorDefault) else {
                    return;
                };
                // SAFETY: `IOHIDEventSystemClientCreate` returns a +1 retained value.
                self.client = Some(CFRetained::from_raw(client));
            }

            let Some(client) = self.client.as_ref() else {
                return;
            };

            let _ = IOHIDEventSystemClientSetMatching(client, matches);

            let Some(services) = client.services() else {
                return;
            };

            // SAFETY: The return type is documented to be a CFArray of IOHIDServiceClient.
            let services = CFRetained::cast_unchecked::<CFArray<IOHIDServiceClient>>(services);

            let key = CFString::from_static_str(HID_DEVICE_PROPERTY_PRODUCT);
            let serial_key = CFString::from_static_str(kIOHIDSerialNumberKey);

            for service in services {
                let Some(name) = service.property(&key) else {
                    continue;
                };
                let serial = service
                    .property(&serial_key)
                    .and_then(|value| value.downcast::<CFString>().ok())
                    .as_deref()
                    .map(CFString::to_string);
                let Ok(name) = name.downcast::<CFString>() else {
                    continue;
                };
                let name_str = name.to_string();

                if let Some(component) = self
                    .components
                    .iter_mut()
                    .find(|component| component.label() == name_str.as_str())
                {
                    component.refresh();
                    component.inner.updated = true;
                    continue;
                }

                let mut component = ComponentInner::new(serial, name_str, None, None, service);
                component.refresh();

                self.components.push(Component { inner: component });
            }
        }
    }
}
