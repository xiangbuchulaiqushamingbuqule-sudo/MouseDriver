// Native Rust port of @openmouse/protocol 0.92.0. AGPL-3.0-or-later. See tools/translate.mjs.
// drivers/ryunix/kyu-pro-mx1-hid.js
use crate::*;
pub(super) fn init(c:&Ctx)->R{
let this=U;
c.define("m_drivers_ryunix_kyu_pro_mx1_hid","hasControlCollection",c.func(v_hasControlCollection_1,false,None,&[]));
c.define("m_drivers_ryunix_kyu_pro_mx1_hid","KyuProMx1Client",{let class=c.class("KyuProMx1Client",U,c.func(v_KyuProMx1Client_fields_22,false,None,&[]),c.func(v_KyuProMx1Client_constructor_7,false,None,&[]),&[(true,false,"isSupported",c.func(v_KyuProMx1Client_isSupported_9,false,None,&[])),
(false,false,"open",c.func(v_KyuProMx1Client_open_11,true,None,&[])),
(false,false,"close",c.func(v_KyuProMx1Client_close_12,true,None,&[])),
(false,false,"getDpiOptions",c.func(v_KyuProMx1Client_getDpiOptions_13,false,None,&[])),
(false,false,"getPollingRateOptions",c.func(v_KyuProMx1Client_getPollingRateOptions_14,false,None,&[])),
(false,false,"readStatus",c.func(v_KyuProMx1Client_readStatus_15,true,None,&[]))]);class});
Ok(U)
}
// callback @ 5
fn v_callback_5(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_report_6=Cell::new(U);
store(&v_report_6,arg(args,0));
Ok(B(c.eq(c.get(v_report_6.get(),S("reportId"))?,c.load("m_ryunix_kyu_pro_mx1",super::m_ryunix_kyu_pro_mx1::init,"RYUNIX_CONFIG_REPORT_ID")?)))
}
// callback @ 3
fn v_callback_3(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_collection_4=Cell::new(U);
store(&v_collection_4,arg(args,0));
Ok({let left={let left={let left=B(c.eq(c.get(v_collection_4.get(),S("usagePage"))?,c.load("m_ryunix_kyu_pro_mx1",super::m_ryunix_kyu_pro_mx1::init,"RYUNIX_USAGE_PAGE")?));if c.truth(left){B(c.eq(c.get(v_collection_4.get(),S("usage"))?,c.load("m_ryunix_kyu_pro_mx1",super::m_ryunix_kyu_pro_mx1::init,"RYUNIX_USAGE")?))}else{left}};if c.truth(left){c.method(c.get(v_collection_4.get(),S("featureReports"))?,S("some"),&[c.func(v_callback_5,false,Some(this),&[])])?}else{left}};if !c.truth(left){c.call(c.load("m_drivers_ryunix_kyu_pro_mx1_hid",super::m_drivers_ryunix_kyu_pro_mx1_hid::init,"hasControlCollection")?,U,&[c.get(v_collection_4.get(),S("children"))?])?}else{left}})
}
// hasControlCollection @ 2
fn v_hasControlCollection_1(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_collections_2=Cell::new(U);
store(&v_collections_2,arg(args,0));
{

return Ok(c.method(v_collections_2.get(),S("some"),&[c.func(v_callback_3,false,Some(this),&[])])?);
}
Ok(U)
}
// KyuProMx1Client_constructor @ 12
fn v_KyuProMx1Client_constructor_7(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_8=Cell::new(U);
store(&v_device_8,arg(args,0));
{

let _={let obj=this;let key=S("device");c.set(obj,key,v_device_8.get())?};
}
Ok(U)
}
// KyuProMx1Client_isSupported @ 15
fn v_KyuProMx1Client_isSupported_9(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_10=Cell::new(U);
store(&v_device_10,arg(args,0));
{

return Ok({let left={let left=B(c.eq(c.get(v_device_10.get(),S("vendorId"))?,c.load("m_ryunix_kyu_pro_mx1",super::m_ryunix_kyu_pro_mx1::init,"RYUNIX_VENDOR_ID")?));if c.truth(left){c.method(c.load("m_ryunix_kyu_pro_mx1",super::m_ryunix_kyu_pro_mx1::init,"RYUNIX_PRODUCT_IDS")?,S("has"),&[c.get(v_device_10.get(),S("productId"))?])?}else{left}};if c.truth(left){c.call(c.load("m_drivers_ryunix_kyu_pro_mx1_hid",super::m_drivers_ryunix_kyu_pro_mx1_hid::init,"hasControlCollection")?,U,&[c.get(v_device_10.get(),S("collections"))?])?}else{left}});
}
Ok(U)
}
// KyuProMx1Client_open @ 26
fn v_KyuProMx1Client_open_11(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

if c.truth(B(!c.truth(c.method(c.load("m_drivers_ryunix_kyu_pro_mx1_hid",super::m_drivers_ryunix_kyu_pro_mx1_hid::init,"KyuProMx1Client")?,S("isSupported"),&[c.get(this,S("device"))?])?))){{

return Err(c.new_(c.global("Error"),&[S("The Ryunix configuration collection is unavailable.")])?);
}}
if c.truth(B(!c.truth(c.get(c.get(this,S("device"))?,S("opened"))?))){let _=c.wait(c.method(c.get(this,S("device"))?,S("open"),&[])?)?;}
if c.truth(B(!c.truth(c.get(this,S("listening"))?))){{

let _=c.method(c.get(this,S("device"))?,S("addEventListener"),&[S("inputreport"),c.get(this,S("onInputReport"))?])?;
let _={let obj=this;let key=S("listening");c.set(obj,key,B(true))?};
}}
}
Ok(U)
}
// KyuProMx1Client_close @ 37
fn v_KyuProMx1Client_close_12(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

if c.truth(c.get(this,S("listening"))?){{

let _=c.method(c.get(this,S("device"))?,S("removeEventListener"),&[S("inputreport"),c.get(this,S("onInputReport"))?])?;
let _={let obj=this;let key=S("listening");c.set(obj,key,B(false))?};
}}
if c.truth(c.get(c.get(this,S("device"))?,S("opened"))?){let _=c.wait(c.method(c.get(this,S("device"))?,S("close"),&[])?)?;}
}
Ok(U)
}
// KyuProMx1Client_getDpiOptions @ 45
fn v_KyuProMx1Client_getDpiOptions_13(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.list(&[]));
}
Ok(U)
}
// KyuProMx1Client_getPollingRateOptions @ 48
fn v_KyuProMx1Client_getPollingRateOptions_14(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.list(&[]));
}
Ok(U)
}
// KyuProMx1Client_readStatus @ 51
fn v_KyuProMx1Client_readStatus_15(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_telemetry_16=Cell::new(U);
let v_wireless_17=Cell::new(U);
let _=c.wait(c.method(this,S("open"),&[])?)?;
store(&v_telemetry_16,c.get(this,S("telemetry"))?);
store(&v_wireless_17,B(c.eq(c.get(c.get(this,S("device"))?,S("productId"))?,c.load("m_ryunix_kyu_pro_mx1",super::m_ryunix_kyu_pro_mx1::init,"RYUNIX_WIRELESS_PRODUCT_ID")?)));
return Ok({let v_obj_18=c.obj(&[]);c.set(v_obj_18,S("brand"),S("Ryunix"))?;
c.set(v_obj_18,S("name"),{let left=c.get(c.get(this,S("device"))?,S("productName"))?;if !c.truth(left){S("Kyu Pro MX1")}else{left}})?;
c.set(v_obj_18,S("ui"),c.obj(&[(S("family"),S("ryunix")),
(S("settingsReady"),B(false)),
(S("valuesVerified"),B(false)),
(S("pollingReadOnly"),B(true)),
(S("hideUnsupportedPollingRates"),B(true)),
(S("hideProcessingCard"),B(true)),
(S("hideSignalCard"),B(true)),
(S("hideSleepCard"),B(true)),
(S("forceShowBattery"),B(true)),
(S("defaultDisplayName"),S("Kyu Pro MX1")),
(S("statusNote"),{if c.truth(v_telemetry_16.get()){c.concat(&[S("Read-only telemetry; the mouse is "),{if c.truth(c.get(v_telemetry_16.get(),S("active"))?){S("active")}else{S("inactive")}},S(".")])}else{S("Read-only telemetry appears after the mouse sends a status report.")}})]))?;
c.set(v_obj_18,S("batteryPercent"),{let left='v_opt_19: {c.get({let optional=v_telemetry_16.get();if optional.nil(){break 'v_opt_19 U;}optional},S("batteryPercent"))?};if left.nil(){Null}else{left}})?;
c.set(v_obj_18,S("batteryState"),{if c.truth(v_telemetry_16.get()){{if c.truth(B(c.eq(c.get(v_telemetry_16.get(),S("batteryStatusCode"))?,D(2.0)))){{if c.truth(B(c.eq(c.get(v_telemetry_16.get(),S("batteryPercent"))?,D(100.0)))){S("Full")}else{S("Unknown")}}}else{{if c.truth(c.get(v_telemetry_16.get(),S("charging"))?){S("Charging")}else{S("Discharging")}}}}}else{S("Unknown")}})?;
c.set(v_obj_18,S("dpi"),D(0.0))?;
c.set(v_obj_18,S("pollingRateHz"),{let left='v_opt_20: {c.get({let optional=v_telemetry_16.get();if optional.nil(){break 'v_opt_20 U;}optional},S("pollingRateHz"))?};if left.nil(){D(0.0)}else{left}})?;
c.set(v_obj_18,S("activeProfile"),Null)?;
c.set(v_obj_18,S("connectionType"),{if c.truth(v_wireless_17.get()){S("Wireless")}else{S("Wired")}})?;
c.set(v_obj_18,S("connectionDetail"),{if c.truth(v_wireless_17.get()){S("2.4 GHz receiver")}else{S("USB")}})?;
c.set(v_obj_18,S("liftOffDistance"),Null)?;
c.copy(v_obj_18,{if c.truth('v_opt_21: {c.get({let optional=v_telemetry_16.get();if optional.nil(){break 'v_opt_21 U;}optional},S("ledMode"))?}){c.obj(&[(S("lighting"),c.obj(&[(S("zone"),S("Logo & Scroll")),
(S("modes"),c.list(&[c.get(v_telemetry_16.get(),S("ledMode"))?])),
(S("mode"),c.get(v_telemetry_16.get(),S("ledMode"))?),
(S("color"),Null),
(S("color2"),Null),
(S("colorModes"),c.list(&[])),
(S("dualColorModes"),c.list(&[])),
(S("reactiveModes"),c.list(&[])),
(S("speeds"),c.list(&[])),
(S("speed"),Null)]))])}else{c.obj(&[])}})?;
c.set(v_obj_18,S("firmware"),c.list(&[]))?;v_obj_18});
}
Ok(U)
}
// callback @ 20
fn v_callback_23(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_event_24=Cell::new(U);
store(&v_event_24,arg(args,0));
{
let v_bytes_25=Cell::new(U);
let v_telemetry_26=Cell::new(U);
store(&v_bytes_25,c.new_(c.global("Uint8Array"),&[c.get(c.get(v_event_24.get(),S("data"))?,S("buffer"))?,c.get(c.get(v_event_24.get(),S("data"))?,S("byteOffset"))?,c.get(c.get(v_event_24.get(),S("data"))?,S("byteLength"))?])?);
store(&v_telemetry_26,c.call(c.load("m_ryunix_kyu_pro_mx1",super::m_ryunix_kyu_pro_mx1::init,"decodeKyuProMx1Telemetry")?,U,&[v_bytes_25.get(),c.get(v_event_24.get(),S("reportId"))?])?);
if c.truth(v_telemetry_26.get()){let _={let obj=this;let key=S("telemetry");c.set(obj,key,v_telemetry_26.get())?};}
}
Ok(U)
}
// KyuProMx1Client_fields @ 0
fn v_KyuProMx1Client_fields_22(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

let _={let obj=this;let key=S("device");c.set(obj,key,U)?};
let _={let obj=this;let key=S("telemetry");c.set(obj,key,Null)?};
let _={let obj=this;let key=S("listening");c.set(obj,key,B(false))?};
let _={let obj=this;let key=S("onInputReport");c.set(obj,key,c.func(v_callback_23,false,Some(this),&[]))?};
}
Ok(U)
}
