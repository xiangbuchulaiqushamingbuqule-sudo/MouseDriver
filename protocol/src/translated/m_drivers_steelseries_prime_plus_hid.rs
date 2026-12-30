// Native Rust port of @openmouse/protocol 0.92.0. AGPL-3.0-or-later. See tools/translate.mjs.
// drivers/steelseries/prime-plus-hid.js
use crate::*;
pub(super) fn init(c:&Ctx)->R{
let this=U;
c.define("m_drivers_steelseries_prime_plus_hid","COMMAND_DELAY_MS",D(50.0));
c.define("m_drivers_steelseries_prime_plus_hid","DEFAULT_DPI",D(400.0));
c.define("m_drivers_steelseries_prime_plus_hid","DEFAULT_POLLING_HZ",D(1000.0));
c.define("m_drivers_steelseries_prime_plus_hid","SteelSeriesPrimePlusHidClient",{let class=c.class("SteelSeriesPrimePlusHidClient",U,c.func(v_SteelSeriesPrimePlusHidClient_fields_50,false,None,&[]),c.func(v_SteelSeriesPrimePlusHidClient_constructor_1,false,None,&[]),&[(true,false,"isSupported",c.func(v_SteelSeriesPrimePlusHidClient_isSupported_3,false,None,&[])),
(false,true,"pollIntervalMs",c.func(v_SteelSeriesPrimePlusHidClient_pollIntervalMs_7,false,None,&[])),
(false,true,"supportedPollingRates",c.func(v_SteelSeriesPrimePlusHidClient_supportedPollingRates_8,false,None,&[])),
(false,false,"getDpiOptions",c.func(v_SteelSeriesPrimePlusHidClient_getDpiOptions_10,false,None,&[])),
(false,false,"open",c.func(v_SteelSeriesPrimePlusHidClient_open_11,true,None,&[])),
(false,false,"close",c.func(v_SteelSeriesPrimePlusHidClient_close_12,true,None,&[])),
(false,false,"readStatus",c.func(v_SteelSeriesPrimePlusHidClient_readStatus_13,true,None,&[])),
(false,false,"setDpi",c.func(v_SteelSeriesPrimePlusHidClient_setDpi_17,true,None,&[])),
(false,false,"setPollingRate",c.func(v_SteelSeriesPrimePlusHidClient_setPollingRate_21,true,None,&[])),
(false,false,"setColor",c.func(v_SteelSeriesPrimePlusHidClient_setColor_25,true,None,&[])),
(false,false,"setLedBrightness",c.func(v_SteelSeriesPrimePlusHidClient_setLedBrightness_31,true,None,&[])),
(false,false,"setButtonsMapping",c.func(v_SteelSeriesPrimePlusHidClient_setButtonsMapping_35,true,None,&[])),
(false,false,"write",c.func(v_SteelSeriesPrimePlusHidClient_write_39,true,None,&[])),
(false,false,"delay",c.func(v_SteelSeriesPrimePlusHidClient_delay_41,false,None,&[])),
(false,false,"run",c.func(v_SteelSeriesPrimePlusHidClient_run_45,true,None,&[]))]);class});
Ok(U)
}
// SteelSeriesPrimePlusHidClient_constructor @ 36
fn v_SteelSeriesPrimePlusHidClient_constructor_1(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_2=Cell::new(U);
store(&v_device_2,arg(args,0));
{

let _={let obj=this;let key=S("device");c.set(obj,key,v_device_2.get())?};
}
Ok(U)
}
// SteelSeriesPrimePlusHidClient_isSupported @ 39
fn v_SteelSeriesPrimePlusHidClient_isSupported_3(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_4=Cell::new(U);
store(&v_device_4,arg(args,0));
{
let v_product_5=Cell::new(U);
if c.truth(B(!c.eq(c.get(v_device_4.get(),S("vendorId"))?,c.load("m_steelseries_devices",super::m_steelseries_devices::init,"STEELSERIES_VENDOR_ID")?))){return Ok(B(false));}
store(&v_product_5,c.method(c.load("m_steelseries_devices",super::m_steelseries_devices::init,"STEELSERIES_PRODUCTS")?,S("get"),&[c.get(v_device_4.get(),S("productId"))?])?);
return Ok(B(c.eq('v_opt_6: {c.get({let optional=v_product_5.get();if optional.nil(){break 'v_opt_6 U;}optional},S("family"))?},S("prime-plus"))));
}
Ok(U)
}
// SteelSeriesPrimePlusHidClient_pollIntervalMs @ 45
fn v_SteelSeriesPrimePlusHidClient_pollIntervalMs_7(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(D(30000.0));
}
Ok(U)
}
// SteelSeriesPrimePlusHidClient_supportedPollingRates @ 46
fn v_SteelSeriesPrimePlusHidClient_supportedPollingRates_8(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.list(&{let mut v_v_9=Vec::new();v_v_9.extend(c.items(c.load("m_steelseries_prime_plus",super::m_steelseries_prime_plus::init,"PRIME_PLUS_POLLING_RATES")?)?);v_v_9}));
}
Ok(U)
}
// SteelSeriesPrimePlusHidClient_getDpiOptions @ 47
fn v_SteelSeriesPrimePlusHidClient_getDpiOptions_10(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.call(c.load("m_steelseries_prime_plus",super::m_steelseries_prime_plus::init,"steelseriesPrimePlusDpiOptions")?,U,&[])?);
}
Ok(U)
}
// SteelSeriesPrimePlusHidClient_open @ 48
fn v_SteelSeriesPrimePlusHidClient_open_11(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

if c.truth(B(!c.truth(c.get(c.get(this,S("device"))?,S("opened"))?))){let _=c.wait(c.method(c.get(this,S("device"))?,S("open"),&[])?)?;}
}
Ok(U)
}
// SteelSeriesPrimePlusHidClient_close @ 52
fn v_SteelSeriesPrimePlusHidClient_close_12(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

if c.truth(c.get(c.get(this,S("device"))?,S("opened"))?){let _=c.wait(c.method(c.get(this,S("device"))?,S("close"),&[])?)?;}
}
Ok(U)
}
// callback @ 57
fn v_callback_14(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_name_15=Cell::new(U);
let _=c.wait(c.method(this,S("open"),&[])?)?;
store(&v_name_15,{let left='v_opt_16: {{let recv=c.get(c.get(this,S("device"))?,S("productName"))?;if recv.nil(){break 'v_opt_16 U;}c.method(recv,S("trim"),&[])?}};if !c.truth(left){S("SteelSeries Prime+")}else{left}});
return Ok(c.obj(&[(S("brand"),S("SteelSeries")),
(S("name"),v_name_15.get()),
(S("ui"),c.literal("{\"family\":\"steelseries-prime-plus\",\"settingsReady\":true,\"valuesVerified\":false,\"hideUnsupportedPollingRates\":true,\"hideProcessingCard\":true,\"pollingNote\":\"The Prime+ cannot report its current settings; values shown are the last written by this app, or assumed defaults.\",\"defaultDisplayName\":\"SteelSeries Prime+\"}")?),
(S("batteryPercent"),Null),
(S("batteryState"),S("Unknown")),
(S("dpi"),{let left=c.get(c.get(this,S("lastWritten"))?,S("dpi"))?;if left.nil(){c.load("m_drivers_steelseries_prime_plus_hid",super::m_drivers_steelseries_prime_plus_hid::init,"DEFAULT_DPI")?}else{left}}),
(S("pollingRateHz"),{let left=c.get(c.get(this,S("lastWritten"))?,S("pollingRateHz"))?;if left.nil(){c.load("m_drivers_steelseries_prime_plus_hid",super::m_drivers_steelseries_prime_plus_hid::init,"DEFAULT_POLLING_HZ")?}else{left}}),
(S("supportedPollingRates"),c.get(this,S("supportedPollingRates"))?),
(S("activeProfile"),Null),
(S("connectionType"),S("Wired")),
(S("liftOffDistance"),Null),
(S("firmware"),c.list(&[]))]));
}
Ok(U)
}
// SteelSeriesPrimePlusHidClient_readStatus @ 56
fn v_SteelSeriesPrimePlusHidClient_readStatus_13(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.wait(c.method(this,S("run"),&[c.func(v_callback_14,true,Some(this),&[])])?)?);
}
Ok(U)
}
// callback @ 91
fn v_callback_20(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_report_19=caps[0];
let v_dpi_18=caps[1];


{

let _=c.wait(c.method(this,S("open"),&[])?)?;
let _=c.wait(c.method(this,S("write"),&[c.val(v_report_19)])?)?;
let _=c.wait(c.method(this,S("delay"),&[c.load("m_drivers_steelseries_prime_plus_hid",super::m_drivers_steelseries_prime_plus_hid::init,"COMMAND_DELAY_MS")?])?)?;
let _=c.wait(c.method(this,S("write"),&[c.call(c.load("m_steelseries_prime_plus",super::m_steelseries_prime_plus::init,"steelseriesPrimePlusSaveCommand")?,U,&[])?])?)?;
let _={let obj=c.get(this,S("lastWritten"))?;let key=S("dpi");c.set(obj,key,c.val(v_dpi_18))?};
}
Ok(U)
}
// SteelSeriesPrimePlusHidClient_setDpi @ 89
fn v_SteelSeriesPrimePlusHidClient_setDpi_17(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_dpi_18=c.slot(U);
c.assign(v_dpi_18,arg(args,0));
{
let v_report_19=c.slot(U);
c.assign(v_report_19,c.call(c.load("m_steelseries_prime_plus",super::m_steelseries_prime_plus::init,"steelseriesPrimePlusEncodeDpiPresets")?,U,&[c.list(&[c.val(v_dpi_18)]),D(0.0)])?);
let _=c.wait(c.method(this,S("run"),&[c.func(v_callback_20,true,Some(this),&[v_report_19,v_dpi_18])])?)?;
return Ok(c.val(v_dpi_18));
}
Ok(U)
}
// callback @ 102
fn v_callback_24(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_report_23=caps[0];
let v_pollingRateHz_22=caps[1];


{

let _=c.wait(c.method(this,S("open"),&[])?)?;
let _=c.wait(c.method(this,S("write"),&[c.val(v_report_23)])?)?;
let _=c.wait(c.method(this,S("delay"),&[c.load("m_drivers_steelseries_prime_plus_hid",super::m_drivers_steelseries_prime_plus_hid::init,"COMMAND_DELAY_MS")?])?)?;
let _=c.wait(c.method(this,S("write"),&[c.call(c.load("m_steelseries_prime_plus",super::m_steelseries_prime_plus::init,"steelseriesPrimePlusSaveCommand")?,U,&[])?])?)?;
let _={let obj=c.get(this,S("lastWritten"))?;let key=S("pollingRateHz");c.set(obj,key,c.val(v_pollingRateHz_22))?};
}
Ok(U)
}
// SteelSeriesPrimePlusHidClient_setPollingRate @ 100
fn v_SteelSeriesPrimePlusHidClient_setPollingRate_21(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_pollingRateHz_22=c.slot(U);
c.assign(v_pollingRateHz_22,arg(args,0));
{
let v_report_23=c.slot(U);
c.assign(v_report_23,c.call(c.load("m_steelseries_prime_plus",super::m_steelseries_prime_plus::init,"steelseriesPrimePlusEncodePollingRate")?,U,&[c.val(v_pollingRateHz_22)])?);
let _=c.wait(c.method(this,S("run"),&[c.func(v_callback_24,true,Some(this),&[v_report_23,v_pollingRateHz_22])])?)?;
return Ok(c.val(v_pollingRateHz_22));
}
Ok(U)
}
// callback @ 113
fn v_callback_30(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_report_29=caps[0];


{

let _=c.wait(c.method(this,S("open"),&[])?)?;
let _=c.wait(c.method(this,S("write"),&[c.val(v_report_29)])?)?;
let _=c.wait(c.method(this,S("delay"),&[c.load("m_drivers_steelseries_prime_plus_hid",super::m_drivers_steelseries_prime_plus_hid::init,"COMMAND_DELAY_MS")?])?)?;
let _=c.wait(c.method(this,S("write"),&[c.call(c.load("m_steelseries_prime_plus",super::m_steelseries_prime_plus::init,"steelseriesPrimePlusSaveCommand")?,U,&[])?])?)?;
}
Ok(U)
}
// SteelSeriesPrimePlusHidClient_setColor @ 111
fn v_SteelSeriesPrimePlusHidClient_setColor_25(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_r_26=Cell::new(U);
let v_g_27=Cell::new(U);
let v_b_28=Cell::new(U);
store(&v_r_26,arg(args,0));
store(&v_g_27,arg(args,1));
store(&v_b_28,arg(args,2));
{
let v_report_29=c.slot(U);
c.assign(v_report_29,c.call(c.load("m_steelseries_prime_plus",super::m_steelseries_prime_plus::init,"steelseriesPrimePlusEncodeColor")?,U,&[v_r_26.get(),v_g_27.get(),v_b_28.get()])?);
let _=c.wait(c.method(this,S("run"),&[c.func(v_callback_30,true,Some(this),&[v_report_29])])?)?;
}
Ok(U)
}
// callback @ 122
fn v_callback_34(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_report_33=caps[0];


{

let _=c.wait(c.method(this,S("open"),&[])?)?;
let _=c.wait(c.method(this,S("write"),&[c.val(v_report_33)])?)?;
let _=c.wait(c.method(this,S("delay"),&[c.load("m_drivers_steelseries_prime_plus_hid",super::m_drivers_steelseries_prime_plus_hid::init,"COMMAND_DELAY_MS")?])?)?;
let _=c.wait(c.method(this,S("write"),&[c.call(c.load("m_steelseries_prime_plus",super::m_steelseries_prime_plus::init,"steelseriesPrimePlusSaveCommand")?,U,&[])?])?)?;
}
Ok(U)
}
// SteelSeriesPrimePlusHidClient_setLedBrightness @ 120
fn v_SteelSeriesPrimePlusHidClient_setLedBrightness_31(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_level_32=Cell::new(U);
store(&v_level_32,arg(args,0));
{
let v_report_33=c.slot(U);
c.assign(v_report_33,c.call(c.load("m_steelseries_prime_plus",super::m_steelseries_prime_plus::init,"steelseriesPrimePlusEncodeLedBrightness")?,U,&[v_level_32.get()])?);
let _=c.wait(c.method(this,S("run"),&[c.func(v_callback_34,true,Some(this),&[v_report_33])])?)?;
}
Ok(U)
}
// callback @ 131
fn v_callback_38(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_report_37=caps[0];


{

let _=c.wait(c.method(this,S("open"),&[])?)?;
let _=c.wait(c.method(this,S("write"),&[c.val(v_report_37)])?)?;
let _=c.wait(c.method(this,S("delay"),&[c.load("m_drivers_steelseries_prime_plus_hid",super::m_drivers_steelseries_prime_plus_hid::init,"COMMAND_DELAY_MS")?])?)?;
let _=c.wait(c.method(this,S("write"),&[c.call(c.load("m_steelseries_prime_plus",super::m_steelseries_prime_plus::init,"steelseriesPrimePlusSaveCommand")?,U,&[])?])?)?;
}
Ok(U)
}
// SteelSeriesPrimePlusHidClient_setButtonsMapping @ 129
fn v_SteelSeriesPrimePlusHidClient_setButtonsMapping_35(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_mapping_36=Cell::new(U);
store(&v_mapping_36,arg(args,0));
{
let v_report_37=c.slot(U);
c.assign(v_report_37,c.call(c.load("m_steelseries_prime_plus",super::m_steelseries_prime_plus::init,"steelseriesPrimePlusEncodeButtonsMapping")?,U,&[v_mapping_36.get()])?);
let _=c.wait(c.method(this,S("run"),&[c.func(v_callback_38,true,Some(this),&[v_report_37])])?)?;
}
Ok(U)
}
// SteelSeriesPrimePlusHidClient_write @ 138
fn v_SteelSeriesPrimePlusHidClient_write_39(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_payload_40=Cell::new(U);
store(&v_payload_40,arg(args,0));
{

let _=c.wait(c.method(c.get(this,S("device"))?,S("sendReport"),&[c.load("m_steelseries_prime_plus",super::m_steelseries_prime_plus::init,"PRIME_PLUS_REPORT_ID")?,c.get(v_payload_40.get(),S("buffer"))?])?)?;
}
Ok(U)
}
// callback @ 142
fn v_callback_43(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_milliseconds_42=caps[0];
let v_resolve_44=Cell::new(U);
store(&v_resolve_44,arg(args,0));
Ok(c.call(c.global("setTimeout"),U,&[v_resolve_44.get(),c.val(v_milliseconds_42)])?)
}
// SteelSeriesPrimePlusHidClient_delay @ 141
fn v_SteelSeriesPrimePlusHidClient_delay_41(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_milliseconds_42=c.slot(U);
c.assign(v_milliseconds_42,arg(args,0));
{

return Ok(c.new_(c.global("Promise"),&[c.func(v_callback_43,false,Some(this),&[v_milliseconds_42])])?);
}
Ok(U)
}
// callback @ 146
fn v_callback_48(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(U)
}
// callback @ 146
fn v_callback_49(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(U)
}
// SteelSeriesPrimePlusHidClient_run @ 144
fn v_SteelSeriesPrimePlusHidClient_run_45(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_operation_46=Cell::new(U);
store(&v_operation_46,arg(args,0));
{
let v_result_47=Cell::new(U);
store(&v_result_47,c.method(c.get(this,S("queue"))?,S("then"),&[v_operation_46.get(),v_operation_46.get()])?);
let _={let obj=this;let key=S("queue");c.set(obj,key,c.method(v_result_47.get(),S("then"),&[c.func(v_callback_48,false,Some(this),&[]),c.func(v_callback_49,false,Some(this),&[])])?)?};
return Ok(c.wait(v_result_47.get())?);
}
Ok(U)
}
// SteelSeriesPrimePlusHidClient_fields @ 0
fn v_SteelSeriesPrimePlusHidClient_fields_50(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

let _={let obj=this;let key=S("device");c.set(obj,key,U)?};
let _={let obj=this;let key=S("queue");c.set(obj,key,c.method(c.global("Promise"),S("resolve"),&[])?)?};
let _={let obj=this;let key=S("lastWritten");c.set(obj,key,c.obj(&[(S("dpi"),Null),
(S("pollingRateHz"),Null)]))?};
}
Ok(U)
}
