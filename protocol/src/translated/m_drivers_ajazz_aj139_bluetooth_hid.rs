// Native Rust port of @openmouse/protocol 0.92.0. AGPL-3.0-or-later. See tools/translate.mjs.
// drivers/ajazz/aj139-bluetooth-hid.js
use crate::*;
pub(super) fn init(c:&Ctx)->R{
let this=U;
c.define("m_drivers_ajazz_aj139_bluetooth_hid","AjazzAj139BluetoothHidClient",{let class=c.class("AjazzAj139BluetoothHidClient",U,c.func(v_AjazzAj139BluetoothHidClient_fields_10,false,None,&[]),c.func(v_AjazzAj139BluetoothHidClient_constructor_1,false,None,&[]),&[(true,false,"isSupported",c.func(v_AjazzAj139BluetoothHidClient_isSupported_3,false,None,&[])),
(false,false,"open",c.func(v_AjazzAj139BluetoothHidClient_open_5,true,None,&[])),
(false,false,"close",c.func(v_AjazzAj139BluetoothHidClient_close_6,true,None,&[])),
(false,false,"getDpiOptions",c.func(v_AjazzAj139BluetoothHidClient_getDpiOptions_7,false,None,&[])),
(false,false,"getPollingRateOptions",c.func(v_AjazzAj139BluetoothHidClient_getPollingRateOptions_8,false,None,&[])),
(false,false,"readStatus",c.func(v_AjazzAj139BluetoothHidClient_readStatus_9,true,None,&[]))]);class});
Ok(U)
}
// AjazzAj139BluetoothHidClient_constructor @ 12
fn v_AjazzAj139BluetoothHidClient_constructor_1(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_2=Cell::new(U);
store(&v_device_2,arg(args,0));
{

let _={let obj=this;let key=S("device");c.set(obj,key,v_device_2.get())?};
}
Ok(U)
}
// AjazzAj139BluetoothHidClient_isSupported @ 15
fn v_AjazzAj139BluetoothHidClient_isSupported_3(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_4=Cell::new(U);
store(&v_device_4,arg(args,0));
{

return Ok({let left={let left=B(c.eq(c.get(v_device_4.get(),S("vendorId"))?,c.get(c.load("m_drivers_vendors",super::m_drivers_vendors::init,"VENDOR_ID")?,S("xiaomi"))?));if c.truth(left){B(c.eq(c.get(v_device_4.get(),S("productId"))?,c.load("m_drivers_vendors",super::m_drivers_vendors::init,"AJAZZ_AJ139_BLUETOOTH_PRODUCT_ID")?))}else{left}};if c.truth(left){c.call(c.load("m_ksnake_index",super::m_ksnake_index::init,"isAjazzAj139V2McDevice")?,U,&[v_device_4.get()])?}else{left}});
}
Ok(U)
}
// AjazzAj139BluetoothHidClient_open @ 20
fn v_AjazzAj139BluetoothHidClient_open_5(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

if c.truth(B(!c.truth(c.method(c.load("m_drivers_ajazz_aj139_bluetooth_hid",super::m_drivers_ajazz_aj139_bluetooth_hid::init,"AjazzAj139BluetoothHidClient")?,S("isSupported"),&[c.get(this,S("device"))?])?))){{

return Err(c.new_(c.global("Error"),&[S("This is not an AJAZZ AJ139 V2 MC on Bluetooth.")])?);
}}
}
Ok(U)
}
// AjazzAj139BluetoothHidClient_close @ 25
fn v_AjazzAj139BluetoothHidClient_close_6(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{


}
Ok(U)
}
// AjazzAj139BluetoothHidClient_getDpiOptions @ 26
fn v_AjazzAj139BluetoothHidClient_getDpiOptions_7(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.list(&[]));
}
Ok(U)
}
// AjazzAj139BluetoothHidClient_getPollingRateOptions @ 29
fn v_AjazzAj139BluetoothHidClient_getPollingRateOptions_8(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.list(&[]));
}
Ok(U)
}
// AjazzAj139BluetoothHidClient_readStatus @ 32
fn v_AjazzAj139BluetoothHidClient_readStatus_9(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

let _=c.wait(c.method(this,S("open"),&[])?)?;
return Ok(c.obj(&[(S("brand"),c.load("m_ksnake_index",super::m_ksnake_index::init,"AJAZZ_AJ139_V2_MC_BRAND")?),
(S("name"),c.load("m_ksnake_index",super::m_ksnake_index::init,"AJAZZ_AJ139_V2_MC_MODEL")?),
(S("ui"),c.obj(&[(S("family"),S("ajazz-aj139-bluetooth")),
(S("settingsReady"),B(true)),
(S("valuesVerified"),B(false)),
(S("hidePollingCard"),B(true)),
(S("hideProcessingCard"),B(true)),
(S("hideSignalCard"),B(true)),
(S("hideSleepCard"),B(true)),
(S("hideSingleDpi"),B(true)),
(S("defaultDisplayName"),c.load("m_ksnake_index",super::m_ksnake_index::init,"AJAZZ_AJ139_V2_MC_MODEL")?),
(S("statusNote"),S("Over Bluetooth this mouse does not give access to its settings. Use the USB cable to change them."))])),
(S("batteryPercent"),Null),
(S("batteryState"),S("Unknown")),
(S("dpi"),D(0.0)),
(S("pollingRateHz"),D(0.0)),
(S("activeProfile"),Null),
(S("liftOffDistance"),Null),
(S("connectionType"),S("Wireless")),
(S("connectionDetail"),S("Bluetooth")),
(S("firmware"),c.list(&[]))]));
}
Ok(U)
}
// AjazzAj139BluetoothHidClient_fields @ 0
fn v_AjazzAj139BluetoothHidClient_fields_10(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

let _={let obj=this;let key=S("device");c.set(obj,key,U)?};
}
Ok(U)
}
