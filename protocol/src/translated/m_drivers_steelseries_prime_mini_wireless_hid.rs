// Native Rust port of @openmouse/protocol 0.92.0. AGPL-3.0-or-later. See tools/translate.mjs.
// drivers/steelseries/prime-mini-wireless-hid.js
use crate::*;
pub(super) fn init(c:&Ctx)->R{
let this=U;
c.define("m_drivers_steelseries_prime_mini_wireless_hid","COMMAND_DELAY_MS",D(50.0));
c.define("m_drivers_steelseries_prime_mini_wireless_hid","RESPONSE_TIMEOUT_MS",D(500.0));
c.define("m_drivers_steelseries_prime_mini_wireless_hid","DEFAULT_DPI",D(400.0));
c.define("m_drivers_steelseries_prime_mini_wireless_hid","DEFAULT_POLLING_HZ",D(1000.0));
c.define("m_drivers_steelseries_prime_mini_wireless_hid","SteelSeriesPrimeMiniWirelessHidClient",{let class=c.class("SteelSeriesPrimeMiniWirelessHidClient",U,c.func(v_SteelSeriesPrimeMiniWirelessHidClient_fields_73,false,None,&[]),c.func(v_SteelSeriesPrimeMiniWirelessHidClient_constructor_1,false,None,&[]),&[(true,false,"isSupported",c.func(v_SteelSeriesPrimeMiniWirelessHidClient_isSupported_4,false,None,&[])),
(false,true,"pollIntervalMs",c.func(v_SteelSeriesPrimeMiniWirelessHidClient_pollIntervalMs_7,false,None,&[])),
(false,true,"supportedPollingRates",c.func(v_SteelSeriesPrimeMiniWirelessHidClient_supportedPollingRates_8,false,None,&[])),
(false,false,"getDpiOptions",c.func(v_SteelSeriesPrimeMiniWirelessHidClient_getDpiOptions_10,false,None,&[])),
(false,false,"open",c.func(v_SteelSeriesPrimeMiniWirelessHidClient_open_11,true,None,&[])),
(false,false,"close",c.func(v_SteelSeriesPrimeMiniWirelessHidClient_close_12,true,None,&[])),
(false,false,"readStatus",c.func(v_SteelSeriesPrimeMiniWirelessHidClient_readStatus_13,true,None,&[])),
(false,false,"setDpi",c.func(v_SteelSeriesPrimeMiniWirelessHidClient_setDpi_20,true,None,&[])),
(false,false,"setPollingRate",c.func(v_SteelSeriesPrimeMiniWirelessHidClient_setPollingRate_24,true,None,&[])),
(false,false,"setColor",c.func(v_SteelSeriesPrimeMiniWirelessHidClient_setColor_28,true,None,&[])),
(false,false,"setSleepTimer",c.func(v_SteelSeriesPrimeMiniWirelessHidClient_setSleepTimer_34,true,None,&[])),
(false,false,"setDimTimer",c.func(v_SteelSeriesPrimeMiniWirelessHidClient_setDimTimer_38,true,None,&[])),
(false,false,"setDefaultLighting",c.func(v_SteelSeriesPrimeMiniWirelessHidClient_setDefaultLighting_42,true,None,&[])),
(false,false,"setButtonsMapping",c.func(v_SteelSeriesPrimeMiniWirelessHidClient_setButtonsMapping_46,true,None,&[])),
(false,false,"probeBattery",c.func(v_SteelSeriesPrimeMiniWirelessHidClient_probeBattery_50,true,None,&[])),
(false,false,"awaitResponse",c.func(v_SteelSeriesPrimeMiniWirelessHidClient_awaitResponse_52,true,None,&[])),
(false,false,"write",c.func(v_SteelSeriesPrimeMiniWirelessHidClient_write_62,true,None,&[])),
(false,false,"delay",c.func(v_SteelSeriesPrimeMiniWirelessHidClient_delay_64,false,None,&[])),
(false,false,"run",c.func(v_SteelSeriesPrimeMiniWirelessHidClient_run_68,true,None,&[]))]);class});
c.define("m_drivers_steelseries_prime_mini_wireless_hid","WIRELESS_MODE_PRODUCT_IDS",c.new_(c.global("Set"),&[c.list(&[D(6216.0)])])?);
Ok(U)
}
// SteelSeriesPrimeMiniWirelessHidClient_constructor @ 48
fn v_SteelSeriesPrimeMiniWirelessHidClient_constructor_1(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_2=Cell::new(U);
store(&v_device_2,arg(args,0));
{

let _={let obj=this;let key=S("device");c.set(obj,key,v_device_2.get())?};
let _={let obj=this;let key=S("wireless");c.set(obj,key,{let left=B(c.eq('v_opt_3: {c.get({let optional=c.method(c.load("m_steelseries_devices",super::m_steelseries_devices::init,"STEELSERIES_PRODUCTS")?,S("get"),&[c.get(v_device_2.get(),S("productId"))?])?;if optional.nil(){break 'v_opt_3 U;}optional},S("wireless"))?},B(true)));if c.truth(left){c.method(c.load("m_drivers_steelseries_prime_mini_wireless_hid",super::m_drivers_steelseries_prime_mini_wireless_hid::init,"WIRELESS_MODE_PRODUCT_IDS")?,S("has"),&[c.get(v_device_2.get(),S("productId"))?])?}else{left}})?};
}
Ok(U)
}
// SteelSeriesPrimeMiniWirelessHidClient_isSupported @ 53
fn v_SteelSeriesPrimeMiniWirelessHidClient_isSupported_4(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_5=Cell::new(U);
store(&v_device_5,arg(args,0));
{

if c.truth(B(!c.eq(c.get(v_device_5.get(),S("vendorId"))?,c.load("m_steelseries_devices",super::m_steelseries_devices::init,"STEELSERIES_VENDOR_ID")?))){return Ok(B(false));}
return Ok(B(c.eq('v_opt_6: {c.get({let optional=c.method(c.load("m_steelseries_devices",super::m_steelseries_devices::init,"STEELSERIES_PRODUCTS")?,S("get"),&[c.get(v_device_5.get(),S("productId"))?])?;if optional.nil(){break 'v_opt_6 U;}optional},S("family"))?},S("prime-mini-wireless"))));
}
Ok(U)
}
// SteelSeriesPrimeMiniWirelessHidClient_pollIntervalMs @ 58
fn v_SteelSeriesPrimeMiniWirelessHidClient_pollIntervalMs_7(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(D(30000.0));
}
Ok(U)
}
// SteelSeriesPrimeMiniWirelessHidClient_supportedPollingRates @ 59
fn v_SteelSeriesPrimeMiniWirelessHidClient_supportedPollingRates_8(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.list(&{let mut v_v_9=Vec::new();v_v_9.extend(c.items(c.load("m_steelseries_prime_mini_wireless",super::m_steelseries_prime_mini_wireless::init,"PRIME_MINI_WIRELESS_POLLING_RATES")?)?);v_v_9}));
}
Ok(U)
}
// SteelSeriesPrimeMiniWirelessHidClient_getDpiOptions @ 60
fn v_SteelSeriesPrimeMiniWirelessHidClient_getDpiOptions_10(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.call(c.load("m_steelseries_prime_mini_wireless",super::m_steelseries_prime_mini_wireless::init,"steelseriesPrimeMiniWirelessDpiOptions")?,U,&[])?);
}
Ok(U)
}
// SteelSeriesPrimeMiniWirelessHidClient_open @ 61
fn v_SteelSeriesPrimeMiniWirelessHidClient_open_11(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

if c.truth(B(!c.truth(c.get(c.get(this,S("device"))?,S("opened"))?))){let _=c.wait(c.method(c.get(this,S("device"))?,S("open"),&[])?)?;}
if c.truth(B(!c.truth(c.get(this,S("listenerAttached"))?))){{

let _=c.method(c.get(this,S("device"))?,S("addEventListener"),&[S("inputreport"),c.get(this,S("onInputReport"))?])?;
let _={let obj=this;let key=S("listenerAttached");c.set(obj,key,B(true))?};
}}
}
Ok(U)
}
// SteelSeriesPrimeMiniWirelessHidClient_close @ 69
fn v_SteelSeriesPrimeMiniWirelessHidClient_close_12(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

if c.truth(c.get(this,S("listenerAttached"))?){{

let _=c.method(c.get(this,S("device"))?,S("removeEventListener"),&[S("inputreport"),c.get(this,S("onInputReport"))?])?;
let _={let obj=this;let key=S("listenerAttached");c.set(obj,key,B(false))?};
}}
if c.truth(c.get(c.get(this,S("device"))?,S("opened"))?){let _=c.wait(c.method(c.get(this,S("device"))?,S("close"),&[])?)?;}
}
Ok(U)
}
// callback @ 78
fn v_callback_14(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_battery_15=Cell::new(U);
let v_product_16=Cell::new(U);
let v_name_17=Cell::new(U);
let _=c.wait(c.method(this,S("open"),&[])?)?;
store(&v_battery_15,c.wait(c.method(this,S("probeBattery"),&[])?)?);
store(&v_product_16,c.method(c.load("m_steelseries_devices",super::m_steelseries_devices::init,"STEELSERIES_PRODUCTS")?,S("get"),&[c.get(c.get(this,S("device"))?,S("productId"))?])?);
store(&v_name_17,{let left='v_opt_18: {{let recv=c.get(c.get(this,S("device"))?,S("productName"))?;if recv.nil(){break 'v_opt_18 U;}c.method(recv,S("trim"),&[])?}};if !c.truth(left){c.concat(&[S("SteelSeries "),{let left='v_opt_19: {c.get({let optional=v_product_16.get();if optional.nil(){break 'v_opt_19 U;}optional},S("model"))?};if left.nil(){S("Prime Mini Wireless")}else{left}},S("")])}else{left}});
return Ok(c.obj(&[(S("brand"),S("SteelSeries")),
(S("name"),v_name_17.get()),
(S("ui"),c.literal("{\"family\":\"steelseries-prime-mini-wireless\",\"settingsReady\":true,\"valuesVerified\":false,\"hideUnsupportedPollingRates\":true,\"hideProcessingCard\":true,\"pollingNote\":\"The Prime Mini Wireless cannot report its current DPI or polling rate; values shown are the last written by this app, or assumed defaults.\",\"defaultDisplayName\":\"SteelSeries Prime Mini Wireless\"}")?),
(S("batteryPercent"),c.get(v_battery_15.get(),S("level"))?),
(S("batteryState"),{if c.truth(c.get(v_battery_15.get(),S("isCharging"))?){S("Charging")}else{S("Discharging")}}),
(S("dpi"),{let left=c.get(c.get(this,S("lastWritten"))?,S("dpi"))?;if left.nil(){c.load("m_drivers_steelseries_prime_mini_wireless_hid",super::m_drivers_steelseries_prime_mini_wireless_hid::init,"DEFAULT_DPI")?}else{left}}),
(S("pollingRateHz"),{let left=c.get(c.get(this,S("lastWritten"))?,S("pollingRateHz"))?;if left.nil(){c.load("m_drivers_steelseries_prime_mini_wireless_hid",super::m_drivers_steelseries_prime_mini_wireless_hid::init,"DEFAULT_POLLING_HZ")?}else{left}}),
(S("supportedPollingRates"),c.get(this,S("supportedPollingRates"))?),
(S("activeProfile"),Null),
(S("connectionType"),{if c.truth(c.get(this,S("wireless"))?){S("Wireless")}else{S("Wired")}}),
(S("liftOffDistance"),Null),
(S("firmware"),c.list(&[]))]));
}
Ok(U)
}
// SteelSeriesPrimeMiniWirelessHidClient_readStatus @ 77
fn v_SteelSeriesPrimeMiniWirelessHidClient_readStatus_13(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.wait(c.method(this,S("run"),&[c.func(v_callback_14,true,Some(this),&[])])?)?);
}
Ok(U)
}
// callback @ 114
fn v_callback_23(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_report_22=caps[0];
let v_dpi_21=caps[1];


{

let _=c.wait(c.method(this,S("open"),&[])?)?;
let _=c.wait(c.method(this,S("write"),&[c.val(v_report_22)])?)?;
let _=c.wait(c.method(this,S("delay"),&[c.load("m_drivers_steelseries_prime_mini_wireless_hid",super::m_drivers_steelseries_prime_mini_wireless_hid::init,"COMMAND_DELAY_MS")?])?)?;
let _=c.wait(c.method(this,S("write"),&[c.call(c.load("m_steelseries_prime_mini_wireless",super::m_steelseries_prime_mini_wireless::init,"steelseriesPrimeMiniWirelessSaveCommand")?,U,&[c.get(this,S("wireless"))?])?])?)?;
let _={let obj=c.get(this,S("lastWritten"))?;let key=S("dpi");c.set(obj,key,c.val(v_dpi_21))?};
}
Ok(U)
}
// SteelSeriesPrimeMiniWirelessHidClient_setDpi @ 112
fn v_SteelSeriesPrimeMiniWirelessHidClient_setDpi_20(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_dpi_21=c.slot(U);
c.assign(v_dpi_21,arg(args,0));
{
let v_report_22=c.slot(U);
c.assign(v_report_22,c.call(c.load("m_steelseries_prime_mini_wireless",super::m_steelseries_prime_mini_wireless::init,"steelseriesPrimeMiniWirelessEncodeDpiPresets")?,U,&[c.list(&[c.val(v_dpi_21)]),D(0.0),c.get(this,S("wireless"))?])?);
let _=c.wait(c.method(this,S("run"),&[c.func(v_callback_23,true,Some(this),&[v_report_22,v_dpi_21])])?)?;
return Ok(c.val(v_dpi_21));
}
Ok(U)
}
// callback @ 125
fn v_callback_27(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_report_26=caps[0];
let v_pollingRateHz_25=caps[1];


{

let _=c.wait(c.method(this,S("open"),&[])?)?;
let _=c.wait(c.method(this,S("write"),&[c.val(v_report_26)])?)?;
let _=c.wait(c.method(this,S("delay"),&[c.load("m_drivers_steelseries_prime_mini_wireless_hid",super::m_drivers_steelseries_prime_mini_wireless_hid::init,"COMMAND_DELAY_MS")?])?)?;
let _=c.wait(c.method(this,S("write"),&[c.call(c.load("m_steelseries_prime_mini_wireless",super::m_steelseries_prime_mini_wireless::init,"steelseriesPrimeMiniWirelessSaveCommand")?,U,&[c.get(this,S("wireless"))?])?])?)?;
let _={let obj=c.get(this,S("lastWritten"))?;let key=S("pollingRateHz");c.set(obj,key,c.val(v_pollingRateHz_25))?};
}
Ok(U)
}
// SteelSeriesPrimeMiniWirelessHidClient_setPollingRate @ 123
fn v_SteelSeriesPrimeMiniWirelessHidClient_setPollingRate_24(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_pollingRateHz_25=c.slot(U);
c.assign(v_pollingRateHz_25,arg(args,0));
{
let v_report_26=c.slot(U);
c.assign(v_report_26,c.call(c.load("m_steelseries_prime_mini_wireless",super::m_steelseries_prime_mini_wireless::init,"steelseriesPrimeMiniWirelessEncodePollingRate")?,U,&[c.val(v_pollingRateHz_25),c.get(this,S("wireless"))?])?);
let _=c.wait(c.method(this,S("run"),&[c.func(v_callback_27,true,Some(this),&[v_report_26,v_pollingRateHz_25])])?)?;
return Ok(c.val(v_pollingRateHz_25));
}
Ok(U)
}
// callback @ 136
fn v_callback_33(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_report_32=caps[0];


{

let _=c.wait(c.method(this,S("open"),&[])?)?;
let _=c.wait(c.method(this,S("write"),&[c.val(v_report_32)])?)?;
let _=c.wait(c.method(this,S("delay"),&[c.load("m_drivers_steelseries_prime_mini_wireless_hid",super::m_drivers_steelseries_prime_mini_wireless_hid::init,"COMMAND_DELAY_MS")?])?)?;
let _=c.wait(c.method(this,S("write"),&[c.call(c.load("m_steelseries_prime_mini_wireless",super::m_steelseries_prime_mini_wireless::init,"steelseriesPrimeMiniWirelessSaveCommand")?,U,&[c.get(this,S("wireless"))?])?])?)?;
}
Ok(U)
}
// SteelSeriesPrimeMiniWirelessHidClient_setColor @ 134
fn v_SteelSeriesPrimeMiniWirelessHidClient_setColor_28(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_r_29=Cell::new(U);
let v_g_30=Cell::new(U);
let v_b_31=Cell::new(U);
store(&v_r_29,arg(args,0));
store(&v_g_30,arg(args,1));
store(&v_b_31,arg(args,2));
{
let v_report_32=c.slot(U);
c.assign(v_report_32,c.call(c.load("m_steelseries_prime_mini_wireless",super::m_steelseries_prime_mini_wireless::init,"steelseriesPrimeMiniWirelessEncodeColor")?,U,&[v_r_29.get(),v_g_30.get(),v_b_31.get(),c.get(this,S("wireless"))?])?);
let _=c.wait(c.method(this,S("run"),&[c.func(v_callback_33,true,Some(this),&[v_report_32])])?)?;
}
Ok(U)
}
// callback @ 145
fn v_callback_37(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_report_36=caps[0];


{

let _=c.wait(c.method(this,S("open"),&[])?)?;
let _=c.wait(c.method(this,S("write"),&[c.val(v_report_36)])?)?;
let _=c.wait(c.method(this,S("delay"),&[c.load("m_drivers_steelseries_prime_mini_wireless_hid",super::m_drivers_steelseries_prime_mini_wireless_hid::init,"COMMAND_DELAY_MS")?])?)?;
let _=c.wait(c.method(this,S("write"),&[c.call(c.load("m_steelseries_prime_mini_wireless",super::m_steelseries_prime_mini_wireless::init,"steelseriesPrimeMiniWirelessSaveCommand")?,U,&[c.get(this,S("wireless"))?])?])?)?;
}
Ok(U)
}
// SteelSeriesPrimeMiniWirelessHidClient_setSleepTimer @ 143
fn v_SteelSeriesPrimeMiniWirelessHidClient_setSleepTimer_34(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_minutes_35=Cell::new(U);
store(&v_minutes_35,arg(args,0));
{
let v_report_36=c.slot(U);
c.assign(v_report_36,c.call(c.load("m_steelseries_prime_mini_wireless",super::m_steelseries_prime_mini_wireless::init,"steelseriesPrimeMiniWirelessEncodeSleepTimer")?,U,&[v_minutes_35.get(),c.get(this,S("wireless"))?])?);
let _=c.wait(c.method(this,S("run"),&[c.func(v_callback_37,true,Some(this),&[v_report_36])])?)?;
}
Ok(U)
}
// callback @ 154
fn v_callback_41(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_report_40=caps[0];


{

let _=c.wait(c.method(this,S("open"),&[])?)?;
let _=c.wait(c.method(this,S("write"),&[c.val(v_report_40)])?)?;
let _=c.wait(c.method(this,S("delay"),&[c.load("m_drivers_steelseries_prime_mini_wireless_hid",super::m_drivers_steelseries_prime_mini_wireless_hid::init,"COMMAND_DELAY_MS")?])?)?;
let _=c.wait(c.method(this,S("write"),&[c.call(c.load("m_steelseries_prime_mini_wireless",super::m_steelseries_prime_mini_wireless::init,"steelseriesPrimeMiniWirelessSaveCommand")?,U,&[c.get(this,S("wireless"))?])?])?)?;
}
Ok(U)
}
// SteelSeriesPrimeMiniWirelessHidClient_setDimTimer @ 152
fn v_SteelSeriesPrimeMiniWirelessHidClient_setDimTimer_38(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_seconds_39=Cell::new(U);
store(&v_seconds_39,arg(args,0));
{
let v_report_40=c.slot(U);
c.assign(v_report_40,c.call(c.load("m_steelseries_prime_mini_wireless",super::m_steelseries_prime_mini_wireless::init,"steelseriesPrimeMiniWirelessEncodeDimTimer")?,U,&[v_seconds_39.get(),c.get(this,S("wireless"))?])?);
let _=c.wait(c.method(this,S("run"),&[c.func(v_callback_41,true,Some(this),&[v_report_40])])?)?;
}
Ok(U)
}
// callback @ 163
fn v_callback_45(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_report_44=caps[0];


{

let _=c.wait(c.method(this,S("open"),&[])?)?;
let _=c.wait(c.method(this,S("write"),&[c.val(v_report_44)])?)?;
let _=c.wait(c.method(this,S("delay"),&[c.load("m_drivers_steelseries_prime_mini_wireless_hid",super::m_drivers_steelseries_prime_mini_wireless_hid::init,"COMMAND_DELAY_MS")?])?)?;
let _=c.wait(c.method(this,S("write"),&[c.call(c.load("m_steelseries_prime_mini_wireless",super::m_steelseries_prime_mini_wireless::init,"steelseriesPrimeMiniWirelessSaveCommand")?,U,&[c.get(this,S("wireless"))?])?])?)?;
}
Ok(U)
}
// SteelSeriesPrimeMiniWirelessHidClient_setDefaultLighting @ 161
fn v_SteelSeriesPrimeMiniWirelessHidClient_setDefaultLighting_42(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_mode_43=Cell::new(U);
store(&v_mode_43,arg(args,0));
{
let v_report_44=c.slot(U);
c.assign(v_report_44,c.call(c.load("m_steelseries_prime_mini_wireless",super::m_steelseries_prime_mini_wireless::init,"steelseriesPrimeMiniWirelessEncodeDefaultLighting")?,U,&[v_mode_43.get(),c.get(this,S("wireless"))?])?);
let _=c.wait(c.method(this,S("run"),&[c.func(v_callback_45,true,Some(this),&[v_report_44])])?)?;
}
Ok(U)
}
// callback @ 172
fn v_callback_49(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_report_48=caps[0];


{

let _=c.wait(c.method(this,S("open"),&[])?)?;
let _=c.wait(c.method(this,S("write"),&[c.val(v_report_48)])?)?;
let _=c.wait(c.method(this,S("delay"),&[c.load("m_drivers_steelseries_prime_mini_wireless_hid",super::m_drivers_steelseries_prime_mini_wireless_hid::init,"COMMAND_DELAY_MS")?])?)?;
let _=c.wait(c.method(this,S("write"),&[c.call(c.load("m_steelseries_prime_mini_wireless",super::m_steelseries_prime_mini_wireless::init,"steelseriesPrimeMiniWirelessSaveCommand")?,U,&[c.get(this,S("wireless"))?])?])?)?;
}
Ok(U)
}
// SteelSeriesPrimeMiniWirelessHidClient_setButtonsMapping @ 170
fn v_SteelSeriesPrimeMiniWirelessHidClient_setButtonsMapping_46(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_mapping_47=Cell::new(U);
store(&v_mapping_47,arg(args,0));
{
let v_report_48=c.slot(U);
c.assign(v_report_48,c.call(c.load("m_steelseries_prime_mini_wireless",super::m_steelseries_prime_mini_wireless::init,"steelseriesPrimeMiniWirelessEncodeButtonsMapping")?,U,&[v_mapping_47.get(),c.get(this,S("wireless"))?])?);
let _=c.wait(c.method(this,S("run"),&[c.func(v_callback_49,true,Some(this),&[v_report_48])])?)?;
}
Ok(U)
}
// SteelSeriesPrimeMiniWirelessHidClient_probeBattery @ 180
fn v_SteelSeriesPrimeMiniWirelessHidClient_probeBattery_50(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_payload_51=Cell::new(U);
store(&v_payload_51,c.wait(c.method(this,S("awaitResponse"),&[c.call(c.load("m_steelseries_prime_mini_wireless",super::m_steelseries_prime_mini_wireless::init,"steelseriesPrimeMiniWirelessBatteryQuery")?,U,&[c.get(this,S("wireless"))?])?])?)?);
if c.truth(B(!c.truth(v_payload_51.get()))){{

return Err(c.new_(c.global("Error"),&[S("The Prime Mini Wireless did not answer on this interface. Close SteelSeries GG (and the SteelSeriesEngine service); if it still does not answer, add the device again and choose another entry.")])?);
}}
return Ok(c.call(c.load("m_steelseries_prime_mini_wireless",super::m_steelseries_prime_mini_wireless::init,"steelseriesPrimeMiniWirelessDecodeBattery")?,U,&[v_payload_51.get()])?);
}
Ok(U)
}
// callback @ 190
fn v_callback_59(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_timer_57=caps[0];
let v_finish_58=caps[1];
let v_resolve_56=caps[2];
let v_payload_60=Cell::new(U);
store(&v_payload_60,arg(args,0));
{

let _=c.call(c.global("clearTimeout"),U,&[c.val(v_timer_57)])?;
let _=c.method(c.get(this,S("inputWaiters"))?,S("delete"),&[c.val(v_finish_58)])?;
let _=c.call(c.val(v_resolve_56),U,&[v_payload_60.get()])?;
}
Ok(U)
}
// callback @ 195
fn v_callback_61(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_finish_58=caps[0];


Ok(c.call(c.val(v_finish_58),U,&[Null])?)
}
// callback @ 188
fn v_callback_55(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_resolve_56=c.slot(U);
c.assign(v_resolve_56,arg(args,0));
{
let v_timer_57=c.slot(U);
let v_finish_58=c.slot(U);
c.assign(v_timer_57,U);
c.assign(v_finish_58,c.func(v_callback_59,false,Some(this),&[v_timer_57,v_finish_58,v_resolve_56]));
let _={c.assign(v_timer_57,c.call(c.global("setTimeout"),U,&[c.func(v_callback_61,false,Some(this),&[v_finish_58]),c.load("m_drivers_steelseries_prime_mini_wireless_hid",super::m_drivers_steelseries_prime_mini_wireless_hid::init,"RESPONSE_TIMEOUT_MS")?])?)};
let _=c.method(c.get(this,S("inputWaiters"))?,S("add"),&[c.val(v_finish_58)])?;
}
Ok(U)
}
// SteelSeriesPrimeMiniWirelessHidClient_awaitResponse @ 187
fn v_SteelSeriesPrimeMiniWirelessHidClient_awaitResponse_52(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_query_53=Cell::new(U);
store(&v_query_53,arg(args,0));
{
let v_response_54=Cell::new(U);
store(&v_response_54,c.new_(c.global("Promise"),&[c.func(v_callback_55,false,Some(this),&[])])?);
let _=c.wait(c.method(this,S("write"),&[v_query_53.get()])?)?;
return Ok(c.wait(v_response_54.get())?);
}
Ok(U)
}
// SteelSeriesPrimeMiniWirelessHidClient_write @ 201
fn v_SteelSeriesPrimeMiniWirelessHidClient_write_62(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_payload_63=Cell::new(U);
store(&v_payload_63,arg(args,0));
{

let _=c.wait(c.method(c.get(this,S("device"))?,S("sendReport"),&[c.load("m_steelseries_prime_mini_wireless",super::m_steelseries_prime_mini_wireless::init,"PRIME_MINI_WIRELESS_REPORT_ID")?,c.get(v_payload_63.get(),S("buffer"))?])?)?;
}
Ok(U)
}
// callback @ 205
fn v_callback_66(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_milliseconds_65=caps[0];
let v_resolve_67=Cell::new(U);
store(&v_resolve_67,arg(args,0));
Ok(c.call(c.global("setTimeout"),U,&[v_resolve_67.get(),c.val(v_milliseconds_65)])?)
}
// SteelSeriesPrimeMiniWirelessHidClient_delay @ 204
fn v_SteelSeriesPrimeMiniWirelessHidClient_delay_64(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_milliseconds_65=c.slot(U);
c.assign(v_milliseconds_65,arg(args,0));
{

return Ok(c.new_(c.global("Promise"),&[c.func(v_callback_66,false,Some(this),&[v_milliseconds_65])])?);
}
Ok(U)
}
// callback @ 209
fn v_callback_71(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(U)
}
// callback @ 209
fn v_callback_72(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(U)
}
// SteelSeriesPrimeMiniWirelessHidClient_run @ 207
fn v_SteelSeriesPrimeMiniWirelessHidClient_run_68(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_operation_69=Cell::new(U);
store(&v_operation_69,arg(args,0));
{
let v_result_70=Cell::new(U);
store(&v_result_70,c.method(c.get(this,S("queue"))?,S("then"),&[v_operation_69.get(),v_operation_69.get()])?);
let _={let obj=this;let key=S("queue");c.set(obj,key,c.method(v_result_70.get(),S("then"),&[c.func(v_callback_71,false,Some(this),&[]),c.func(v_callback_72,false,Some(this),&[])])?)?};
return Ok(c.wait(v_result_70.get())?);
}
Ok(U)
}
// callback @ 43
fn v_callback_74(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_event_75=Cell::new(U);
store(&v_event_75,arg(args,0));
{
let v_payload_76=Cell::new(U);
store(&v_payload_76,c.new_(c.global("Uint8Array"),&[c.method(c.get(c.get(v_event_75.get(),S("data"))?,S("buffer"))?,S("slice"),&[c.get(c.get(v_event_75.get(),S("data"))?,S("byteOffset"))?,c.add(c.get(c.get(v_event_75.get(),S("data"))?,S("byteOffset"))?,c.get(c.get(v_event_75.get(),S("data"))?,S("byteLength"))?)])?])?);
{'v_loop_77: for elem in c.items(c.list(&{let mut v_v_79=Vec::new();v_v_79.extend(c.items(c.get(this,S("inputWaiters"))?)?);v_v_79}))?{c.step()?;let v_finish_78=Cell::new(U);store(&v_finish_78,elem);'v_loop_77_next: {let _=c.call(v_finish_78.get(),U,&[v_payload_76.get()])?;}}}
}
Ok(U)
}
// SteelSeriesPrimeMiniWirelessHidClient_fields @ 0
fn v_SteelSeriesPrimeMiniWirelessHidClient_fields_73(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

let _={let obj=this;let key=S("device");c.set(obj,key,U)?};
let _={let obj=this;let key=S("wireless");c.set(obj,key,U)?};
let _={let obj=this;let key=S("queue");c.set(obj,key,c.method(c.global("Promise"),S("resolve"),&[])?)?};
let _={let obj=this;let key=S("listenerAttached");c.set(obj,key,B(false))?};
let _={let obj=this;let key=S("inputWaiters");c.set(obj,key,c.new_(c.global("Set"),&[])?)?};
let _={let obj=this;let key=S("lastWritten");c.set(obj,key,c.obj(&[(S("dpi"),Null),
(S("pollingRateHz"),Null)]))?};
let _={let obj=this;let key=S("onInputReport");c.set(obj,key,c.func(v_callback_74,false,Some(this),&[]))?};
}
Ok(U)
}
