// Native Rust port of @openmouse/protocol 0.92.0. AGPL-3.0-or-later. See tools/translate.mjs.
// drivers/steelseries/aerox5-wireless-hid.js
use crate::*;
pub(super) fn init(c:&Ctx)->R{
let this=U;
c.define("m_drivers_steelseries_aerox5_wireless_hid","COMMAND_DELAY_MS",D(50.0));
c.define("m_drivers_steelseries_aerox5_wireless_hid","RESPONSE_TIMEOUT_MS",D(500.0));
c.define("m_drivers_steelseries_aerox5_wireless_hid","DEFAULT_DPI",D(400.0));
c.define("m_drivers_steelseries_aerox5_wireless_hid","DEFAULT_POLLING_HZ",D(1000.0));
c.define("m_drivers_steelseries_aerox5_wireless_hid","SteelSeriesAerox5WirelessHidClient",{let class=c.class("SteelSeriesAerox5WirelessHidClient",U,c.func(v_SteelSeriesAerox5WirelessHidClient_fields_81,false,None,&[]),c.func(v_SteelSeriesAerox5WirelessHidClient_constructor_1,false,None,&[]),&[(true,false,"isSupported",c.func(v_SteelSeriesAerox5WirelessHidClient_isSupported_4,false,None,&[])),
(false,true,"pollIntervalMs",c.func(v_SteelSeriesAerox5WirelessHidClient_pollIntervalMs_7,false,None,&[])),
(false,true,"supportedPollingRates",c.func(v_SteelSeriesAerox5WirelessHidClient_supportedPollingRates_8,false,None,&[])),
(false,false,"getDpiOptions",c.func(v_SteelSeriesAerox5WirelessHidClient_getDpiOptions_10,false,None,&[])),
(false,false,"open",c.func(v_SteelSeriesAerox5WirelessHidClient_open_11,true,None,&[])),
(false,false,"close",c.func(v_SteelSeriesAerox5WirelessHidClient_close_12,true,None,&[])),
(false,false,"readStatus",c.func(v_SteelSeriesAerox5WirelessHidClient_readStatus_13,true,None,&[])),
(false,false,"setDpi",c.func(v_SteelSeriesAerox5WirelessHidClient_setDpi_20,true,None,&[])),
(false,false,"setPollingRate",c.func(v_SteelSeriesAerox5WirelessHidClient_setPollingRate_24,true,None,&[])),
(false,false,"setZoneColor",c.func(v_SteelSeriesAerox5WirelessHidClient_setZoneColor_28,true,None,&[])),
(false,false,"setReactiveColor",c.func(v_SteelSeriesAerox5WirelessHidClient_setReactiveColor_35,true,None,&[])),
(false,false,"setSleepTimer",c.func(v_SteelSeriesAerox5WirelessHidClient_setSleepTimer_39,true,None,&[])),
(false,false,"setDimTimer",c.func(v_SteelSeriesAerox5WirelessHidClient_setDimTimer_43,true,None,&[])),
(false,false,"setRainbowEffect",c.func(v_SteelSeriesAerox5WirelessHidClient_setRainbowEffect_47,true,None,&[])),
(false,false,"setDefaultLighting",c.func(v_SteelSeriesAerox5WirelessHidClient_setDefaultLighting_50,true,None,&[])),
(false,false,"setButtonsMapping",c.func(v_SteelSeriesAerox5WirelessHidClient_setButtonsMapping_54,true,None,&[])),
(false,false,"probeBattery",c.func(v_SteelSeriesAerox5WirelessHidClient_probeBattery_58,true,None,&[])),
(false,false,"awaitResponse",c.func(v_SteelSeriesAerox5WirelessHidClient_awaitResponse_60,true,None,&[])),
(false,false,"write",c.func(v_SteelSeriesAerox5WirelessHidClient_write_70,true,None,&[])),
(false,false,"delay",c.func(v_SteelSeriesAerox5WirelessHidClient_delay_72,false,None,&[])),
(false,false,"run",c.func(v_SteelSeriesAerox5WirelessHidClient_run_76,true,None,&[]))]);class});
c.define("m_drivers_steelseries_aerox5_wireless_hid","WIRELESS_MODE_PRODUCT_IDS",c.new_(c.global("Set"),&[c.list(&[D(6226.0),D(6236.0),D(6240.0)])])?);
Ok(U)
}
// SteelSeriesAerox5WirelessHidClient_constructor @ 49
fn v_SteelSeriesAerox5WirelessHidClient_constructor_1(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_2=Cell::new(U);
store(&v_device_2,arg(args,0));
{

let _={let obj=this;let key=S("device");c.set(obj,key,v_device_2.get())?};
let _={let obj=this;let key=S("wireless");c.set(obj,key,{let left=B(c.eq('v_opt_3: {c.get({let optional=c.method(c.load("m_steelseries_devices",super::m_steelseries_devices::init,"STEELSERIES_PRODUCTS")?,S("get"),&[c.get(v_device_2.get(),S("productId"))?])?;if optional.nil(){break 'v_opt_3 U;}optional},S("wireless"))?},B(true)));if c.truth(left){c.method(c.load("m_drivers_steelseries_aerox5_wireless_hid",super::m_drivers_steelseries_aerox5_wireless_hid::init,"WIRELESS_MODE_PRODUCT_IDS")?,S("has"),&[c.get(v_device_2.get(),S("productId"))?])?}else{left}})?};
}
Ok(U)
}
// SteelSeriesAerox5WirelessHidClient_isSupported @ 54
fn v_SteelSeriesAerox5WirelessHidClient_isSupported_4(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_5=Cell::new(U);
store(&v_device_5,arg(args,0));
{

if c.truth(B(!c.eq(c.get(v_device_5.get(),S("vendorId"))?,c.load("m_steelseries_devices",super::m_steelseries_devices::init,"STEELSERIES_VENDOR_ID")?))){return Ok(B(false));}
return Ok(B(c.eq('v_opt_6: {c.get({let optional=c.method(c.load("m_steelseries_devices",super::m_steelseries_devices::init,"STEELSERIES_PRODUCTS")?,S("get"),&[c.get(v_device_5.get(),S("productId"))?])?;if optional.nil(){break 'v_opt_6 U;}optional},S("family"))?},S("aerox5-wireless"))));
}
Ok(U)
}
// SteelSeriesAerox5WirelessHidClient_pollIntervalMs @ 59
fn v_SteelSeriesAerox5WirelessHidClient_pollIntervalMs_7(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(D(30000.0));
}
Ok(U)
}
// SteelSeriesAerox5WirelessHidClient_supportedPollingRates @ 60
fn v_SteelSeriesAerox5WirelessHidClient_supportedPollingRates_8(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.list(&{let mut v_v_9=Vec::new();v_v_9.extend(c.items(c.load("m_steelseries_aerox5_wireless",super::m_steelseries_aerox5_wireless::init,"AEROX5_WIRELESS_POLLING_RATES")?)?);v_v_9}));
}
Ok(U)
}
// SteelSeriesAerox5WirelessHidClient_getDpiOptions @ 61
fn v_SteelSeriesAerox5WirelessHidClient_getDpiOptions_10(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.call(c.load("m_steelseries_aerox5_wireless",super::m_steelseries_aerox5_wireless::init,"steelseriesAerox5WirelessDpiOptions")?,U,&[])?);
}
Ok(U)
}
// SteelSeriesAerox5WirelessHidClient_open @ 62
fn v_SteelSeriesAerox5WirelessHidClient_open_11(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

if c.truth(B(!c.truth(c.get(c.get(this,S("device"))?,S("opened"))?))){let _=c.wait(c.method(c.get(this,S("device"))?,S("open"),&[])?)?;}
if c.truth(B(!c.truth(c.get(this,S("listenerAttached"))?))){{

let _=c.method(c.get(this,S("device"))?,S("addEventListener"),&[S("inputreport"),c.get(this,S("onInputReport"))?])?;
let _={let obj=this;let key=S("listenerAttached");c.set(obj,key,B(true))?};
}}
}
Ok(U)
}
// SteelSeriesAerox5WirelessHidClient_close @ 70
fn v_SteelSeriesAerox5WirelessHidClient_close_12(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

if c.truth(c.get(this,S("listenerAttached"))?){{

let _=c.method(c.get(this,S("device"))?,S("removeEventListener"),&[S("inputreport"),c.get(this,S("onInputReport"))?])?;
let _={let obj=this;let key=S("listenerAttached");c.set(obj,key,B(false))?};
}}
if c.truth(c.get(c.get(this,S("device"))?,S("opened"))?){let _=c.wait(c.method(c.get(this,S("device"))?,S("close"),&[])?)?;}
}
Ok(U)
}
// callback @ 79
fn v_callback_14(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_battery_15=Cell::new(U);
let v_product_16=Cell::new(U);
let v_name_17=Cell::new(U);
let _=c.wait(c.method(this,S("open"),&[])?)?;
store(&v_battery_15,c.wait(c.method(this,S("probeBattery"),&[])?)?);
store(&v_product_16,c.method(c.load("m_steelseries_devices",super::m_steelseries_devices::init,"STEELSERIES_PRODUCTS")?,S("get"),&[c.get(c.get(this,S("device"))?,S("productId"))?])?);
store(&v_name_17,{let left='v_opt_18: {{let recv=c.get(c.get(this,S("device"))?,S("productName"))?;if recv.nil(){break 'v_opt_18 U;}c.method(recv,S("trim"),&[])?}};if !c.truth(left){c.concat(&[S("SteelSeries "),{let left='v_opt_19: {c.get({let optional=v_product_16.get();if optional.nil(){break 'v_opt_19 U;}optional},S("model"))?};if left.nil(){S("Aerox 5 Wireless")}else{left}},S("")])}else{left}});
return Ok(c.obj(&[(S("brand"),S("SteelSeries")),
(S("name"),v_name_17.get()),
(S("ui"),c.literal("{\"family\":\"steelseries-aerox5-wireless\",\"settingsReady\":true,\"valuesVerified\":false,\"hideUnsupportedPollingRates\":true,\"hideProcessingCard\":true,\"pollingNote\":\"The Aerox 5 Wireless cannot report its current DPI or polling rate; values shown are the last written by this app, or assumed defaults.\",\"defaultDisplayName\":\"SteelSeries Aerox 5 Wireless\"}")?),
(S("batteryPercent"),c.get(v_battery_15.get(),S("level"))?),
(S("batteryState"),{if c.truth(c.get(v_battery_15.get(),S("isCharging"))?){S("Charging")}else{S("Discharging")}}),
(S("dpi"),{let left=c.get(c.get(this,S("lastWritten"))?,S("dpi"))?;if left.nil(){c.load("m_drivers_steelseries_aerox5_wireless_hid",super::m_drivers_steelseries_aerox5_wireless_hid::init,"DEFAULT_DPI")?}else{left}}),
(S("pollingRateHz"),{let left=c.get(c.get(this,S("lastWritten"))?,S("pollingRateHz"))?;if left.nil(){c.load("m_drivers_steelseries_aerox5_wireless_hid",super::m_drivers_steelseries_aerox5_wireless_hid::init,"DEFAULT_POLLING_HZ")?}else{left}}),
(S("supportedPollingRates"),c.get(this,S("supportedPollingRates"))?),
(S("activeProfile"),Null),
(S("connectionType"),{if c.truth(c.get(this,S("wireless"))?){S("Wireless")}else{S("Wired")}}),
(S("liftOffDistance"),Null),
(S("firmware"),c.list(&[]))]));
}
Ok(U)
}
// SteelSeriesAerox5WirelessHidClient_readStatus @ 78
fn v_SteelSeriesAerox5WirelessHidClient_readStatus_13(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.wait(c.method(this,S("run"),&[c.func(v_callback_14,true,Some(this),&[])])?)?);
}
Ok(U)
}
// callback @ 115
fn v_callback_23(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_report_22=caps[0];
let v_dpi_21=caps[1];


{

let _=c.wait(c.method(this,S("open"),&[])?)?;
let _=c.wait(c.method(this,S("write"),&[c.val(v_report_22)])?)?;
let _=c.wait(c.method(this,S("delay"),&[c.load("m_drivers_steelseries_aerox5_wireless_hid",super::m_drivers_steelseries_aerox5_wireless_hid::init,"COMMAND_DELAY_MS")?])?)?;
let _=c.wait(c.method(this,S("write"),&[c.call(c.load("m_steelseries_aerox5_wireless",super::m_steelseries_aerox5_wireless::init,"steelseriesAerox5WirelessSaveCommand")?,U,&[c.get(this,S("wireless"))?])?])?)?;
let _={let obj=c.get(this,S("lastWritten"))?;let key=S("dpi");c.set(obj,key,c.val(v_dpi_21))?};
}
Ok(U)
}
// SteelSeriesAerox5WirelessHidClient_setDpi @ 113
fn v_SteelSeriesAerox5WirelessHidClient_setDpi_20(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_dpi_21=c.slot(U);
c.assign(v_dpi_21,arg(args,0));
{
let v_report_22=c.slot(U);
c.assign(v_report_22,c.call(c.load("m_steelseries_aerox5_wireless",super::m_steelseries_aerox5_wireless::init,"steelseriesAerox5WirelessEncodeDpiPresets")?,U,&[c.list(&[c.val(v_dpi_21)]),D(0.0),c.get(this,S("wireless"))?])?);
let _=c.wait(c.method(this,S("run"),&[c.func(v_callback_23,true,Some(this),&[v_report_22,v_dpi_21])])?)?;
return Ok(c.val(v_dpi_21));
}
Ok(U)
}
// callback @ 126
fn v_callback_27(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_report_26=caps[0];
let v_pollingRateHz_25=caps[1];


{

let _=c.wait(c.method(this,S("open"),&[])?)?;
let _=c.wait(c.method(this,S("write"),&[c.val(v_report_26)])?)?;
let _=c.wait(c.method(this,S("delay"),&[c.load("m_drivers_steelseries_aerox5_wireless_hid",super::m_drivers_steelseries_aerox5_wireless_hid::init,"COMMAND_DELAY_MS")?])?)?;
let _=c.wait(c.method(this,S("write"),&[c.call(c.load("m_steelseries_aerox5_wireless",super::m_steelseries_aerox5_wireless::init,"steelseriesAerox5WirelessSaveCommand")?,U,&[c.get(this,S("wireless"))?])?])?)?;
let _={let obj=c.get(this,S("lastWritten"))?;let key=S("pollingRateHz");c.set(obj,key,c.val(v_pollingRateHz_25))?};
}
Ok(U)
}
// SteelSeriesAerox5WirelessHidClient_setPollingRate @ 124
fn v_SteelSeriesAerox5WirelessHidClient_setPollingRate_24(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_pollingRateHz_25=c.slot(U);
c.assign(v_pollingRateHz_25,arg(args,0));
{
let v_report_26=c.slot(U);
c.assign(v_report_26,c.call(c.load("m_steelseries_aerox5_wireless",super::m_steelseries_aerox5_wireless::init,"steelseriesAerox5WirelessEncodePollingRate")?,U,&[c.val(v_pollingRateHz_25),c.get(this,S("wireless"))?])?);
let _=c.wait(c.method(this,S("run"),&[c.func(v_callback_27,true,Some(this),&[v_report_26,v_pollingRateHz_25])])?)?;
return Ok(c.val(v_pollingRateHz_25));
}
Ok(U)
}
// callback @ 137
fn v_callback_34(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_report_33=caps[0];


{

let _=c.wait(c.method(this,S("open"),&[])?)?;
let _=c.wait(c.method(this,S("write"),&[c.val(v_report_33)])?)?;
let _=c.wait(c.method(this,S("delay"),&[c.load("m_drivers_steelseries_aerox5_wireless_hid",super::m_drivers_steelseries_aerox5_wireless_hid::init,"COMMAND_DELAY_MS")?])?)?;
let _=c.wait(c.method(this,S("write"),&[c.call(c.load("m_steelseries_aerox5_wireless",super::m_steelseries_aerox5_wireless::init,"steelseriesAerox5WirelessSaveCommand")?,U,&[c.get(this,S("wireless"))?])?])?)?;
}
Ok(U)
}
// SteelSeriesAerox5WirelessHidClient_setZoneColor @ 135
fn v_SteelSeriesAerox5WirelessHidClient_setZoneColor_28(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_zone_29=Cell::new(U);
let v_r_30=Cell::new(U);
let v_g_31=Cell::new(U);
let v_b_32=Cell::new(U);
store(&v_zone_29,arg(args,0));
store(&v_r_30,arg(args,1));
store(&v_g_31,arg(args,2));
store(&v_b_32,arg(args,3));
{
let v_report_33=c.slot(U);
c.assign(v_report_33,c.call(c.load("m_steelseries_aerox5_wireless",super::m_steelseries_aerox5_wireless::init,"steelseriesAerox5WirelessEncodeZoneColor")?,U,&[v_zone_29.get(),v_r_30.get(),v_g_31.get(),v_b_32.get(),c.get(this,S("wireless"))?])?);
let _=c.wait(c.method(this,S("run"),&[c.func(v_callback_34,true,Some(this),&[v_report_33])])?)?;
}
Ok(U)
}
// callback @ 146
fn v_callback_38(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_report_37=caps[0];


{

let _=c.wait(c.method(this,S("open"),&[])?)?;
let _=c.wait(c.method(this,S("write"),&[c.val(v_report_37)])?)?;
let _=c.wait(c.method(this,S("delay"),&[c.load("m_drivers_steelseries_aerox5_wireless_hid",super::m_drivers_steelseries_aerox5_wireless_hid::init,"COMMAND_DELAY_MS")?])?)?;
let _=c.wait(c.method(this,S("write"),&[c.call(c.load("m_steelseries_aerox5_wireless",super::m_steelseries_aerox5_wireless::init,"steelseriesAerox5WirelessSaveCommand")?,U,&[c.get(this,S("wireless"))?])?])?)?;
}
Ok(U)
}
// SteelSeriesAerox5WirelessHidClient_setReactiveColor @ 144
fn v_SteelSeriesAerox5WirelessHidClient_setReactiveColor_35(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_color_36=Cell::new(U);
store(&v_color_36,arg(args,0));
{
let v_report_37=c.slot(U);
c.assign(v_report_37,c.call(c.load("m_steelseries_aerox5_wireless",super::m_steelseries_aerox5_wireless::init,"steelseriesAerox5WirelessEncodeReactiveColor")?,U,&[v_color_36.get(),c.get(this,S("wireless"))?])?);
let _=c.wait(c.method(this,S("run"),&[c.func(v_callback_38,true,Some(this),&[v_report_37])])?)?;
}
Ok(U)
}
// callback @ 155
fn v_callback_42(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_report_41=caps[0];


{

let _=c.wait(c.method(this,S("open"),&[])?)?;
let _=c.wait(c.method(this,S("write"),&[c.val(v_report_41)])?)?;
let _=c.wait(c.method(this,S("delay"),&[c.load("m_drivers_steelseries_aerox5_wireless_hid",super::m_drivers_steelseries_aerox5_wireless_hid::init,"COMMAND_DELAY_MS")?])?)?;
let _=c.wait(c.method(this,S("write"),&[c.call(c.load("m_steelseries_aerox5_wireless",super::m_steelseries_aerox5_wireless::init,"steelseriesAerox5WirelessSaveCommand")?,U,&[c.get(this,S("wireless"))?])?])?)?;
}
Ok(U)
}
// SteelSeriesAerox5WirelessHidClient_setSleepTimer @ 153
fn v_SteelSeriesAerox5WirelessHidClient_setSleepTimer_39(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_minutes_40=Cell::new(U);
store(&v_minutes_40,arg(args,0));
{
let v_report_41=c.slot(U);
c.assign(v_report_41,c.call(c.load("m_steelseries_aerox5_wireless",super::m_steelseries_aerox5_wireless::init,"steelseriesAerox5WirelessEncodeSleepTimer")?,U,&[v_minutes_40.get(),c.get(this,S("wireless"))?])?);
let _=c.wait(c.method(this,S("run"),&[c.func(v_callback_42,true,Some(this),&[v_report_41])])?)?;
}
Ok(U)
}
// callback @ 164
fn v_callback_46(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_report_45=caps[0];


{

let _=c.wait(c.method(this,S("open"),&[])?)?;
let _=c.wait(c.method(this,S("write"),&[c.val(v_report_45)])?)?;
let _=c.wait(c.method(this,S("delay"),&[c.load("m_drivers_steelseries_aerox5_wireless_hid",super::m_drivers_steelseries_aerox5_wireless_hid::init,"COMMAND_DELAY_MS")?])?)?;
let _=c.wait(c.method(this,S("write"),&[c.call(c.load("m_steelseries_aerox5_wireless",super::m_steelseries_aerox5_wireless::init,"steelseriesAerox5WirelessSaveCommand")?,U,&[c.get(this,S("wireless"))?])?])?)?;
}
Ok(U)
}
// SteelSeriesAerox5WirelessHidClient_setDimTimer @ 162
fn v_SteelSeriesAerox5WirelessHidClient_setDimTimer_43(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_seconds_44=Cell::new(U);
store(&v_seconds_44,arg(args,0));
{
let v_report_45=c.slot(U);
c.assign(v_report_45,c.call(c.load("m_steelseries_aerox5_wireless",super::m_steelseries_aerox5_wireless::init,"steelseriesAerox5WirelessEncodeDimTimer")?,U,&[v_seconds_44.get(),c.get(this,S("wireless"))?])?);
let _=c.wait(c.method(this,S("run"),&[c.func(v_callback_46,true,Some(this),&[v_report_45])])?)?;
}
Ok(U)
}
// callback @ 173
fn v_callback_49(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_report_48=caps[0];


{

let _=c.wait(c.method(this,S("open"),&[])?)?;
let _=c.wait(c.method(this,S("write"),&[c.val(v_report_48)])?)?;
let _=c.wait(c.method(this,S("delay"),&[c.load("m_drivers_steelseries_aerox5_wireless_hid",super::m_drivers_steelseries_aerox5_wireless_hid::init,"COMMAND_DELAY_MS")?])?)?;
let _=c.wait(c.method(this,S("write"),&[c.call(c.load("m_steelseries_aerox5_wireless",super::m_steelseries_aerox5_wireless::init,"steelseriesAerox5WirelessSaveCommand")?,U,&[c.get(this,S("wireless"))?])?])?)?;
}
Ok(U)
}
// SteelSeriesAerox5WirelessHidClient_setRainbowEffect @ 171
fn v_SteelSeriesAerox5WirelessHidClient_setRainbowEffect_47(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_report_48=c.slot(U);
c.assign(v_report_48,c.call(c.load("m_steelseries_aerox5_wireless",super::m_steelseries_aerox5_wireless::init,"steelseriesAerox5WirelessEncodeRainbowEffect")?,U,&[c.get(this,S("wireless"))?])?);
let _=c.wait(c.method(this,S("run"),&[c.func(v_callback_49,true,Some(this),&[v_report_48])])?)?;
}
Ok(U)
}
// callback @ 182
fn v_callback_53(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_report_52=caps[0];


{

let _=c.wait(c.method(this,S("open"),&[])?)?;
let _=c.wait(c.method(this,S("write"),&[c.val(v_report_52)])?)?;
let _=c.wait(c.method(this,S("delay"),&[c.load("m_drivers_steelseries_aerox5_wireless_hid",super::m_drivers_steelseries_aerox5_wireless_hid::init,"COMMAND_DELAY_MS")?])?)?;
let _=c.wait(c.method(this,S("write"),&[c.call(c.load("m_steelseries_aerox5_wireless",super::m_steelseries_aerox5_wireless::init,"steelseriesAerox5WirelessSaveCommand")?,U,&[c.get(this,S("wireless"))?])?])?)?;
}
Ok(U)
}
// SteelSeriesAerox5WirelessHidClient_setDefaultLighting @ 180
fn v_SteelSeriesAerox5WirelessHidClient_setDefaultLighting_50(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_mode_51=Cell::new(U);
store(&v_mode_51,arg(args,0));
{
let v_report_52=c.slot(U);
c.assign(v_report_52,c.call(c.load("m_steelseries_aerox5_wireless",super::m_steelseries_aerox5_wireless::init,"steelseriesAerox5WirelessEncodeDefaultLighting")?,U,&[v_mode_51.get(),c.get(this,S("wireless"))?])?);
let _=c.wait(c.method(this,S("run"),&[c.func(v_callback_53,true,Some(this),&[v_report_52])])?)?;
}
Ok(U)
}
// callback @ 191
fn v_callback_57(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_report_56=caps[0];


{

let _=c.wait(c.method(this,S("open"),&[])?)?;
let _=c.wait(c.method(this,S("write"),&[c.val(v_report_56)])?)?;
let _=c.wait(c.method(this,S("delay"),&[c.load("m_drivers_steelseries_aerox5_wireless_hid",super::m_drivers_steelseries_aerox5_wireless_hid::init,"COMMAND_DELAY_MS")?])?)?;
let _=c.wait(c.method(this,S("write"),&[c.call(c.load("m_steelseries_aerox5_wireless",super::m_steelseries_aerox5_wireless::init,"steelseriesAerox5WirelessSaveCommand")?,U,&[c.get(this,S("wireless"))?])?])?)?;
}
Ok(U)
}
// SteelSeriesAerox5WirelessHidClient_setButtonsMapping @ 189
fn v_SteelSeriesAerox5WirelessHidClient_setButtonsMapping_54(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_mapping_55=Cell::new(U);
store(&v_mapping_55,arg(args,0));
{
let v_report_56=c.slot(U);
c.assign(v_report_56,c.call(c.load("m_steelseries_aerox5_wireless",super::m_steelseries_aerox5_wireless::init,"steelseriesAerox5WirelessEncodeButtonsMapping")?,U,&[v_mapping_55.get(),c.get(this,S("wireless"))?])?);
let _=c.wait(c.method(this,S("run"),&[c.func(v_callback_57,true,Some(this),&[v_report_56])])?)?;
}
Ok(U)
}
// SteelSeriesAerox5WirelessHidClient_probeBattery @ 199
fn v_SteelSeriesAerox5WirelessHidClient_probeBattery_58(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_payload_59=Cell::new(U);
store(&v_payload_59,c.wait(c.method(this,S("awaitResponse"),&[c.call(c.load("m_steelseries_aerox5_wireless",super::m_steelseries_aerox5_wireless::init,"steelseriesAerox5WirelessBatteryQuery")?,U,&[c.get(this,S("wireless"))?])?])?)?);
if c.truth(B(!c.truth(v_payload_59.get()))){{

return Err(c.new_(c.global("Error"),&[S("The Aerox 5 Wireless did not answer on this interface. Close SteelSeries GG (and the SteelSeriesEngine service); if it still does not answer, add the device again and choose another entry.")])?);
}}
return Ok(c.call(c.load("m_steelseries_aerox5_wireless",super::m_steelseries_aerox5_wireless::init,"steelseriesAerox5WirelessDecodeBattery")?,U,&[v_payload_59.get()])?);
}
Ok(U)
}
// callback @ 209
fn v_callback_67(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_timer_65=caps[0];
let v_finish_66=caps[1];
let v_resolve_64=caps[2];
let v_payload_68=Cell::new(U);
store(&v_payload_68,arg(args,0));
{

let _=c.call(c.global("clearTimeout"),U,&[c.val(v_timer_65)])?;
let _=c.method(c.get(this,S("inputWaiters"))?,S("delete"),&[c.val(v_finish_66)])?;
let _=c.call(c.val(v_resolve_64),U,&[v_payload_68.get()])?;
}
Ok(U)
}
// callback @ 214
fn v_callback_69(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_finish_66=caps[0];


Ok(c.call(c.val(v_finish_66),U,&[Null])?)
}
// callback @ 207
fn v_callback_63(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_resolve_64=c.slot(U);
c.assign(v_resolve_64,arg(args,0));
{
let v_timer_65=c.slot(U);
let v_finish_66=c.slot(U);
c.assign(v_timer_65,U);
c.assign(v_finish_66,c.func(v_callback_67,false,Some(this),&[v_timer_65,v_finish_66,v_resolve_64]));
let _={c.assign(v_timer_65,c.call(c.global("setTimeout"),U,&[c.func(v_callback_69,false,Some(this),&[v_finish_66]),c.load("m_drivers_steelseries_aerox5_wireless_hid",super::m_drivers_steelseries_aerox5_wireless_hid::init,"RESPONSE_TIMEOUT_MS")?])?)};
let _=c.method(c.get(this,S("inputWaiters"))?,S("add"),&[c.val(v_finish_66)])?;
}
Ok(U)
}
// SteelSeriesAerox5WirelessHidClient_awaitResponse @ 206
fn v_SteelSeriesAerox5WirelessHidClient_awaitResponse_60(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_query_61=Cell::new(U);
store(&v_query_61,arg(args,0));
{
let v_response_62=Cell::new(U);
store(&v_response_62,c.new_(c.global("Promise"),&[c.func(v_callback_63,false,Some(this),&[])])?);
let _=c.wait(c.method(this,S("write"),&[v_query_61.get()])?)?;
return Ok(c.wait(v_response_62.get())?);
}
Ok(U)
}
// SteelSeriesAerox5WirelessHidClient_write @ 220
fn v_SteelSeriesAerox5WirelessHidClient_write_70(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_payload_71=Cell::new(U);
store(&v_payload_71,arg(args,0));
{

let _=c.wait(c.method(c.get(this,S("device"))?,S("sendReport"),&[c.load("m_steelseries_aerox5_wireless",super::m_steelseries_aerox5_wireless::init,"AEROX5_WIRELESS_REPORT_ID")?,c.get(v_payload_71.get(),S("buffer"))?])?)?;
}
Ok(U)
}
// callback @ 224
fn v_callback_74(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_milliseconds_73=caps[0];
let v_resolve_75=Cell::new(U);
store(&v_resolve_75,arg(args,0));
Ok(c.call(c.global("setTimeout"),U,&[v_resolve_75.get(),c.val(v_milliseconds_73)])?)
}
// SteelSeriesAerox5WirelessHidClient_delay @ 223
fn v_SteelSeriesAerox5WirelessHidClient_delay_72(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_milliseconds_73=c.slot(U);
c.assign(v_milliseconds_73,arg(args,0));
{

return Ok(c.new_(c.global("Promise"),&[c.func(v_callback_74,false,Some(this),&[v_milliseconds_73])])?);
}
Ok(U)
}
// callback @ 228
fn v_callback_79(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(U)
}
// callback @ 228
fn v_callback_80(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(U)
}
// SteelSeriesAerox5WirelessHidClient_run @ 226
fn v_SteelSeriesAerox5WirelessHidClient_run_76(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_operation_77=Cell::new(U);
store(&v_operation_77,arg(args,0));
{
let v_result_78=Cell::new(U);
store(&v_result_78,c.method(c.get(this,S("queue"))?,S("then"),&[v_operation_77.get(),v_operation_77.get()])?);
let _={let obj=this;let key=S("queue");c.set(obj,key,c.method(v_result_78.get(),S("then"),&[c.func(v_callback_79,false,Some(this),&[]),c.func(v_callback_80,false,Some(this),&[])])?)?};
return Ok(c.wait(v_result_78.get())?);
}
Ok(U)
}
// callback @ 44
fn v_callback_82(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_event_83=Cell::new(U);
store(&v_event_83,arg(args,0));
{
let v_payload_84=Cell::new(U);
store(&v_payload_84,c.new_(c.global("Uint8Array"),&[c.method(c.get(c.get(v_event_83.get(),S("data"))?,S("buffer"))?,S("slice"),&[c.get(c.get(v_event_83.get(),S("data"))?,S("byteOffset"))?,c.add(c.get(c.get(v_event_83.get(),S("data"))?,S("byteOffset"))?,c.get(c.get(v_event_83.get(),S("data"))?,S("byteLength"))?)])?])?);
{'v_loop_85: for elem in c.items(c.list(&{let mut v_v_87=Vec::new();v_v_87.extend(c.items(c.get(this,S("inputWaiters"))?)?);v_v_87}))?{c.step()?;let v_finish_86=Cell::new(U);store(&v_finish_86,elem);'v_loop_85_next: {let _=c.call(v_finish_86.get(),U,&[v_payload_84.get()])?;}}}
}
Ok(U)
}
// SteelSeriesAerox5WirelessHidClient_fields @ 0
fn v_SteelSeriesAerox5WirelessHidClient_fields_81(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

let _={let obj=this;let key=S("device");c.set(obj,key,U)?};
let _={let obj=this;let key=S("wireless");c.set(obj,key,U)?};
let _={let obj=this;let key=S("queue");c.set(obj,key,c.method(c.global("Promise"),S("resolve"),&[])?)?};
let _={let obj=this;let key=S("listenerAttached");c.set(obj,key,B(false))?};
let _={let obj=this;let key=S("inputWaiters");c.set(obj,key,c.new_(c.global("Set"),&[])?)?};
let _={let obj=this;let key=S("lastWritten");c.set(obj,key,c.obj(&[(S("dpi"),Null),
(S("pollingRateHz"),Null)]))?};
let _={let obj=this;let key=S("onInputReport");c.set(obj,key,c.func(v_callback_82,false,Some(this),&[]))?};
}
Ok(U)
}
