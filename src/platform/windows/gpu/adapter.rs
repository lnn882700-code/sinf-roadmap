use std::mem::size_of;

use windows::Wdk::Graphics::Direct3D::{
    D3DKMT_ADAPTERADDRESS, D3DKMT_CLOSEADAPTER, D3DKMT_OPENADAPTERFROMLUID,
    D3DKMT_QUERYADAPTERINFO, D3DKMTCloseAdapter, D3DKMTOpenAdapterFromLuid, D3DKMTQueryAdapterInfo,
    KMTQAITYPE_ADAPTERADDRESS,
};
use windows::Win32::Foundation::LUID;

pub(super) struct LUIDAdapter(D3DKMT_OPENADAPTERFROMLUID);

impl LUIDAdapter {
    pub(super) unsafe fn new(luid: LUID) -> Option<Self> {
        let mut adapter = D3DKMT_OPENADAPTERFROMLUID {
            AdapterLuid: luid,
            hAdapter: 0,
        };

        unsafe {
            if D3DKMTOpenAdapterFromLuid(&mut adapter).is_ok() {
                Some(Self(adapter))
            } else {
                None
            }
        }
    }

    pub(super) unsafe fn query(self) -> Option<D3DKMT_ADAPTERADDRESS> {
        let mut address = D3DKMT_ADAPTERADDRESS::default();

        let mut query = D3DKMT_QUERYADAPTERINFO {
            hAdapter: self.0.hAdapter,
            Type: KMTQAITYPE_ADAPTERADDRESS,
            pPrivateDriverData: &mut address as *mut _ as _,
            PrivateDriverDataSize: size_of::<D3DKMT_ADAPTERADDRESS>() as u32,
        };

        unsafe {
            if D3DKMTQueryAdapterInfo(&mut query).is_ok() {
                Some(address)
            } else {
                None
            }
        }
    }
}

impl Drop for LUIDAdapter {
    fn drop(&mut self) {
        unsafe {
            let _ = D3DKMTCloseAdapter(&D3DKMT_CLOSEADAPTER {
                hAdapter: self.0.hAdapter,
            });
        }
    }
}
