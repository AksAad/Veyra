//! WMI fallback for a single active integrated display.
use windows::Win32::System::{Com::*, Variant::VARIANT, Wmi::*};
use windows::core::{BSTR, HRESULT, PCWSTR, w};

fn only(service: &IWbemServices, query: &str) -> Option<IWbemClassObject> {
    unsafe {
        let cursor = service
            .ExecQuery(
                &BSTR::from("WQL"),
                &BSTR::from(query),
                WBEM_FLAG_FORWARD_ONLY | WBEM_FLAG_RETURN_IMMEDIATELY,
                None,
            )
            .ok()?;
        let mut rows = [None, None];
        let mut n = 0;
        // S_FALSE means the enumeration ended before filling both slots.
        if cursor.Next(1500, &mut rows, &mut n) != HRESULT(1) || n != 1 {
            return None;
        }
        rows[0].take()
    }
}
fn get(row: &IWbemClassObject, prop: PCWSTR) -> Option<VARIANT> {
    let mut v = VARIANT::default();
    unsafe {
        row.Get(prop, 0, &mut v, None, None).ok()?;
    }
    Some(v)
}
pub(super) fn brightness(set: Option<u32>) -> Option<u32> {
    unsafe {
        let locator: IWbemLocator =
            CoCreateInstance(&WbemLocator, None, CLSCTX_INPROC_SERVER).ok()?;
        let blank = BSTR::new();
        let svc = locator
            .ConnectServer(
                &BSTR::from(r"ROOT\WMI"),
                &blank,
                &blank,
                &blank,
                0,
                &blank,
                None,
            )
            .ok()?;
        // RPC_C_AUTHN_WINNT and RPC_C_AUTHZ_NONE on the local WMI proxy.
        CoSetProxyBlanket(
            &svc,
            10,
            0,
            PCWSTR::null(),
            RPC_C_AUTHN_LEVEL_CALL,
            RPC_C_IMP_LEVEL_IMPERSONATE,
            None,
            EOAC_NONE,
        )
        .ok()?;
        let monitor = only(&svc, "SELECT * FROM WmiMonitorBrightness WHERE Active=TRUE")?;
        if let Some(value) = set {
            let methods = only(
                &svc,
                "SELECT * FROM WmiMonitorBrightnessMethods WHERE Active=TRUE",
            )?;
            let id = |o| BSTR::try_from(&get(o, w!("InstanceName"))?).ok();
            if id(&methods)? != id(&monitor)? {
                return None;
            }
            let path = BSTR::try_from(&get(&methods, w!("__RELPATH"))?).ok()?;
            let mut class = None;
            svc.GetObject(
                &BSTR::from("WmiMonitorBrightnessMethods"),
                WBEM_FLAG_RETURN_WBEM_COMPLETE,
                None,
                Some(&mut class),
                None,
            )
            .ok()?;
            let mut params = None;
            class?
                .GetMethod(w!("WmiSetBrightness"), 0, &mut params, std::ptr::null_mut())
                .ok()?;
            let input = params?.SpawnInstance(0).ok()?;
            input.Put(w!("Timeout"), 0, &VARIANT::from(0i32), 0).ok()?;
            input
                .Put(w!("Brightness"), 0, &VARIANT::from(value.min(100) as u8), 0)
                .ok()?;
            let mut response = None;
            svc.ExecMethod(
                &path,
                &BSTR::from("WmiSetBrightness"),
                WBEM_FLAG_RETURN_WBEM_COMPLETE,
                None,
                &input,
                Some(&mut response),
                None,
            )
            .ok()?;
            return (u32::try_from(&get(&response?, w!("ReturnValue"))?).ok()? == 0)
                .then_some(value.min(100));
        }
        u32::try_from(&get(&monitor, w!("CurrentBrightness"))?)
            .ok()
            .filter(|&n| n <= 100)
    }
}
