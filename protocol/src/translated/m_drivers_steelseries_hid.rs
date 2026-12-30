// Native Rust port of @openmouse/protocol 0.92.0. AGPL-3.0-or-later. See tools/translate.mjs.
// drivers/steelseries/hid.js
use crate::*;
pub(super) fn init(c:&Ctx)->R{
let this=U;
c.define("m_drivers_steelseries_hid","COMMAND_DELAY_MS",D(50.0));
c.define("m_drivers_steelseries_hid","FIRMWARE_TIMEOUT_MS",D(500.0));
c.define("m_drivers_steelseries_hid","DEFAULT_DPI",D(800.0));
c.define("m_drivers_steelseries_hid","DEFAULT_POLLING_HZ",D(1000.0));
c.define("m_drivers_steelseries_hid","SteelSeriesRival3HidClient",{let class=c.class("SteelSeriesRival3HidClient",U,c.func(v_SteelSeriesRival3HidClient_fields_48,false,None,&[]),c.func(v_SteelSeriesRival3HidClient_constructor_1,false,None,&[]),&[(true,false,"isSupported",c.func(v_SteelSeriesRival3HidClient_isSupported_3,false,None,&[])),
(false,true,"pollIntervalMs",c.func(v_SteelSeriesRival3HidClient_pollIntervalMs_6,false,None,&[])),
(false,true,"supportedPollingRates",c.func(v_SteelSeriesRival3HidClient_supportedPollingRates_7,false,None,&[])),
(false,false,"getDpiOptions",c.func(v_SteelSeriesRival3HidClient_getDpiOptions_9,false,None,&[])),
(false,false,"open",c.func(v_SteelSeriesRival3HidClient_open_10,true,None,&[])),
(false,false,"close",c.func(v_SteelSeriesRival3HidClient_close_11,true,None,&[])),
(false,false,"readStatus",c.func(v_SteelSeriesRival3HidClient_readStatus_12,true,None,&[])),
(false,false,"setDpi",c.func(v_SteelSeriesRival3HidClient_setDpi_19,true,None,&[])),
(false,false,"setPollingRate",c.func(v_SteelSeriesRival3HidClient_setPollingRate_23,true,None,&[])),
(false,false,"probeFirmware",c.func(v_SteelSeriesRival3HidClient_probeFirmware_27,true,None,&[])),
(false,false,"write",c.func(v_SteelSeriesRival3HidClient_write_37,true,None,&[])),
(false,false,"delay",c.func(v_SteelSeriesRival3HidClient_delay_39,false,None,&[])),
(false,false,"run",c.func(v_SteelSeriesRival3HidClient_run_43,true,None,&[]))]);class});
Ok(U)
}
// SteelSeriesRival3HidClient_constructor @ 39
fn v_SteelSeriesRival3HidClient_constructor_1(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_2=Cell::new(U);
store(&v_device_2,arg(args,0));
{

let _={let obj=this;let key=S("device");c.set(obj,key,v_device_2.get())?};
}
Ok(U)
}
// SteelSeriesRival3HidClient_isSupported @ 42
fn v_SteelSeriesRival3HidClient_isSupported_3(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_4=Cell::new(U);
store(&v_device_4,arg(args,0));
{

if c.truth(B(!c.eq(c.get(v_device_4.get(),S("vendorId"))?,c.load("m_steelseries_devices",super::m_steelseries_devices::init,"STEELSERIES_VENDOR_ID")?))){return Ok(B(false));}
return Ok(B(c.eq('v_opt_5: {c.get({let optional=c.method(c.load("m_steelseries_devices",super::m_steelseries_devices::init,"STEELSERIES_PRODUCTS")?,S("get"),&[c.get(v_device_4.get(),S("productId"))?])?;if optional.nil(){break 'v_opt_5 U;}optional},S("family"))?},S("rival3"))));
}
Ok(U)
}
// SteelSeriesRival3HidClient_pollIntervalMs @ 47
fn v_SteelSeriesRival3HidClient_pollIntervalMs_6(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(D(30000.0));
}
Ok(U)
}
// SteelSeriesRival3HidClient_supportedPollingRates @ 48
fn v_SteelSeriesRival3HidClient_supportedPollingRates_7(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.list(&{let mut v_v_8=Vec::new();v_v_8.extend(c.items(c.load("m_steelseries_rival3",super::m_steelseries_rival3::init,"RIVAL3_POLLING_RATES")?)?);v_v_8}));
}
Ok(U)
}
// SteelSeriesRival3HidClient_getDpiOptions @ 49
fn v_SteelSeriesRival3HidClient_getDpiOptions_9(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.call(c.load("m_steelseries_rival3",super::m_steelseries_rival3::init,"steelseriesRival3DpiOptions")?,U,&[])?);
}
Ok(U)
}
// SteelSeriesRival3HidClient_open @ 50
fn v_SteelSeriesRival3HidClient_open_10(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

if c.truth(B(!c.truth(c.get(c.get(this,S("device"))?,S("opened"))?))){let _=c.wait(c.method(c.get(this,S("device"))?,S("open"),&[])?)?;}
if c.truth(B(!c.truth(c.get(this,S("listenerAttached"))?))){{

let _=c.method(c.get(this,S("device"))?,S("addEventListener"),&[S("inputreport"),c.get(this,S("onInputReport"))?])?;
let _={let obj=this;let key=S("listenerAttached");c.set(obj,key,B(true))?};
}}
}
Ok(U)
}
// SteelSeriesRival3HidClient_close @ 58
fn v_SteelSeriesRival3HidClient_close_11(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

if c.truth(c.get(this,S("listenerAttached"))?){{

let _=c.method(c.get(this,S("device"))?,S("removeEventListener"),&[S("inputreport"),c.get(this,S("onInputReport"))?])?;
let _={let obj=this;let key=S("listenerAttached");c.set(obj,key,B(false))?};
}}
if c.truth(c.get(c.get(this,S("device"))?,S("opened"))?){let _=c.wait(c.method(c.get(this,S("device"))?,S("close"),&[])?)?;}
}
Ok(U)
}
// callback @ 67
fn v_callback_13(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_firmware_14=Cell::new(U);
let v_product_15=Cell::new(U);
let v_name_16=Cell::new(U);
let _=c.wait(c.method(this,S("open"),&[])?)?;
store(&v_firmware_14,c.wait(c.method(this,S("probeFirmware"),&[])?)?);
store(&v_product_15,c.method(c.load("m_steelseries_devices",super::m_steelseries_devices::init,"STEELSERIES_PRODUCTS")?,S("get"),&[c.get(c.get(this,S("device"))?,S("productId"))?])?);
store(&v_name_16,{let left='v_opt_17: {{let recv=c.get(c.get(this,S("device"))?,S("productName"))?;if recv.nil(){break 'v_opt_17 U;}c.method(recv,S("trim"),&[])?}};if !c.truth(left){c.concat(&[S("SteelSeries "),{let left='v_opt_18: {c.get({let optional=v_product_15.get();if optional.nil(){break 'v_opt_18 U;}optional},S("model"))?};if left.nil(){S("Rival 3")}else{left}},S("")])}else{left}});
return Ok(c.obj(&[(S("brand"),S("SteelSeries")),
(S("name"),v_name_16.get()),
(S("ui"),c.literal("{\"family\":\"steelseries-rival3\",\"settingsReady\":true,\"valuesVerified\":false,\"hideUnsupportedPollingRates\":true,\"hideProcessingCard\":true,\"pollingNote\":\"The Rival 3 cannot report its current settings; values shown are the last written by this app, or assumed defaults.\",\"defaultDisplayName\":\"SteelSeries Rival 3\"}")?),
(S("batteryPercent"),Null),
(S("batteryState"),S("Unknown")),
(S("dpi"),{let left=c.get(c.get(this,S("lastWritten"))?,S("dpi"))?;if left.nil(){c.load("m_drivers_steelseries_hid",super::m_drivers_steelseries_hid::init,"DEFAULT_DPI")?}else{left}}),
(S("pollingRateHz"),{let left=c.get(c.get(this,S("lastWritten"))?,S("pollingRateHz"))?;if left.nil(){c.load("m_drivers_steelseries_hid",super::m_drivers_steelseries_hid::init,"DEFAULT_POLLING_HZ")?}else{left}}),
(S("supportedPollingRates"),c.get(this,S("supportedPollingRates"))?),
(S("activeProfile"),Null),
(S("connectionType"),S("Wired")),
(S("liftOffDistance"),Null),
(S("firmware"),c.list(&[c.get(v_firmware_14.get(),S("display"))?]))]));
}
Ok(U)
}
// SteelSeriesRival3HidClient_readStatus @ 66
fn v_SteelSeriesRival3HidClient_readStatus_12(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.wait(c.method(this,S("run"),&[c.func(v_callback_13,true,Some(this),&[])])?)?);
}
Ok(U)
}
// callback @ 103
fn v_callback_22(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_report_21=caps[0];
let v_dpi_20=caps[1];


{

let _=c.wait(c.method(this,S("open"),&[])?)?;
let _=c.wait(c.method(this,S("write"),&[c.val(v_report_21)])?)?;
let _=c.wait(c.method(this,S("delay"),&[c.load("m_drivers_steelseries_hid",super::m_drivers_steelseries_hid::init,"COMMAND_DELAY_MS")?])?)?;
let _=c.wait(c.method(this,S("write"),&[c.call(c.load("m_steelseries_rival3",super::m_steelseries_rival3::init,"steelseriesRival3SaveCommand")?,U,&[])?])?)?;
let _={let obj=c.get(this,S("lastWritten"))?;let key=S("dpi");c.set(obj,key,c.val(v_dpi_20))?};
}
Ok(U)
}
// SteelSeriesRival3HidClient_setDpi @ 101
fn v_SteelSeriesRival3HidClient_setDpi_19(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_dpi_20=c.slot(U);
c.assign(v_dpi_20,arg(args,0));
{
let v_report_21=c.slot(U);
c.assign(v_report_21,c.call(c.load("m_steelseries_rival3",super::m_steelseries_rival3::init,"steelseriesRival3EncodeDpiPresets")?,U,&[c.list(&[c.val(v_dpi_20)]),D(0.0)])?);
let _=c.wait(c.method(this,S("run"),&[c.func(v_callback_22,true,Some(this),&[v_report_21,v_dpi_20])])?)?;
return Ok(c.val(v_dpi_20));
}
Ok(U)
}
// callback @ 114
fn v_callback_26(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_report_25=caps[0];
let v_pollingRateHz_24=caps[1];


{

let _=c.wait(c.method(this,S("open"),&[])?)?;
let _=c.wait(c.method(this,S("write"),&[c.val(v_report_25)])?)?;
let _=c.wait(c.method(this,S("delay"),&[c.load("m_drivers_steelseries_hid",super::m_drivers_steelseries_hid::init,"COMMAND_DELAY_MS")?])?)?;
let _=c.wait(c.method(this,S("write"),&[c.call(c.load("m_steelseries_rival3",super::m_steelseries_rival3::init,"steelseriesRival3SaveCommand")?,U,&[])?])?)?;
let _={let obj=c.get(this,S("lastWritten"))?;let key=S("pollingRateHz");c.set(obj,key,c.val(v_pollingRateHz_24))?};
}
Ok(U)
}
// SteelSeriesRival3HidClient_setPollingRate @ 112
fn v_SteelSeriesRival3HidClient_setPollingRate_23(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_pollingRateHz_24=c.slot(U);
c.assign(v_pollingRateHz_24,arg(args,0));
{
let v_report_25=c.slot(U);
c.assign(v_report_25,c.call(c.load("m_steelseries_rival3",super::m_steelseries_rival3::init,"steelseriesRival3EncodePollingRate")?,U,&[c.val(v_pollingRateHz_24)])?);
let _=c.wait(c.method(this,S("run"),&[c.func(v_callback_26,true,Some(this),&[v_report_25,v_pollingRateHz_24])])?)?;
return Ok(c.val(v_pollingRateHz_24));
}
Ok(U)
}
// callback @ 130
fn v_callback_34(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_timer_32=caps[0];
let v_finish_33=caps[1];
let v_resolve_31=caps[2];
let v_payload_35=Cell::new(U);
store(&v_payload_35,arg(args,0));
{

let _=c.call(c.global("clearTimeout"),U,&[c.val(v_timer_32)])?;
let _=c.method(c.get(this,S("inputWaiters"))?,S("delete"),&[c.val(v_finish_33)])?;
let _=c.call(c.val(v_resolve_31),U,&[v_payload_35.get()])?;
}
Ok(U)
}
// callback @ 135
fn v_callback_36(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_finish_33=caps[0];


Ok(c.call(c.val(v_finish_33),U,&[Null])?)
}
// callback @ 128
fn v_callback_30(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_resolve_31=c.slot(U);
c.assign(v_resolve_31,arg(args,0));
{
let v_timer_32=c.slot(U);
let v_finish_33=c.slot(U);
c.assign(v_timer_32,U);
c.assign(v_finish_33,c.func(v_callback_34,false,Some(this),&[v_timer_32,v_finish_33,v_resolve_31]));
let _={c.assign(v_timer_32,c.call(c.global("setTimeout"),U,&[c.func(v_callback_36,false,Some(this),&[v_finish_33]),c.load("m_drivers_steelseries_hid",super::m_drivers_steelseries_hid::init,"FIRMWARE_TIMEOUT_MS")?])?)};
let _=c.method(c.get(this,S("inputWaiters"))?,S("add"),&[c.val(v_finish_33)])?;
}
Ok(U)
}
// SteelSeriesRival3HidClient_probeFirmware @ 127
fn v_SteelSeriesRival3HidClient_probeFirmware_27(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_response_28=Cell::new(U);
let v_payload_29=Cell::new(U);
store(&v_response_28,c.new_(c.global("Promise"),&[c.func(v_callback_30,false,Some(this),&[])])?);
let _=c.wait(c.method(this,S("write"),&[c.call(c.load("m_steelseries_rival3",super::m_steelseries_rival3::init,"steelseriesRival3FirmwareQuery")?,U,&[])?])?)?;
store(&v_payload_29,c.wait(v_response_28.get())?);
if c.truth(B(!c.truth(v_payload_29.get()))){{

return Err(c.new_(c.global("Error"),&[S("The Rival 3 did not answer on this interface. Close SteelSeries GG (and the SteelSeriesEngine service); if it still does not answer, add the device again and choose another entry.")])?);
}}
return Ok(c.call(c.load("m_steelseries_rival3",super::m_steelseries_rival3::init,"steelseriesRival3DecodeFirmware")?,U,&[v_payload_29.get()])?);
}
Ok(U)
}
// SteelSeriesRival3HidClient_write @ 145
fn v_SteelSeriesRival3HidClient_write_37(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_payload_38=Cell::new(U);
store(&v_payload_38,arg(args,0));
{

let _=c.wait(c.method(c.get(this,S("device"))?,S("sendReport"),&[c.load("m_steelseries_rival3",super::m_steelseries_rival3::init,"STEELSERIES_REPORT_ID")?,c.get(v_payload_38.get(),S("buffer"))?])?)?;
}
Ok(U)
}
// callback @ 149
fn v_callback_41(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_milliseconds_40=caps[0];
let v_resolve_42=Cell::new(U);
store(&v_resolve_42,arg(args,0));
Ok(c.call(c.global("setTimeout"),U,&[v_resolve_42.get(),c.val(v_milliseconds_40)])?)
}
// SteelSeriesRival3HidClient_delay @ 148
fn v_SteelSeriesRival3HidClient_delay_39(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_milliseconds_40=c.slot(U);
c.assign(v_milliseconds_40,arg(args,0));
{

return Ok(c.new_(c.global("Promise"),&[c.func(v_callback_41,false,Some(this),&[v_milliseconds_40])])?);
}
Ok(U)
}
// callback @ 153
fn v_callback_46(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(U)
}
// callback @ 153
fn v_callback_47(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(U)
}
// SteelSeriesRival3HidClient_run @ 151
fn v_SteelSeriesRival3HidClient_run_43(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_operation_44=Cell::new(U);
store(&v_operation_44,arg(args,0));
{
let v_result_45=Cell::new(U);
store(&v_result_45,c.method(c.get(this,S("queue"))?,S("then"),&[v_operation_44.get(),v_operation_44.get()])?);
let _={let obj=this;let key=S("queue");c.set(obj,key,c.method(v_result_45.get(),S("then"),&[c.func(v_callback_46,false,Some(this),&[]),c.func(v_callback_47,false,Some(this),&[])])?)?};
return Ok(c.wait(v_result_45.get())?);
}
Ok(U)
}
// callback @ 34
fn v_callback_49(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_event_50=Cell::new(U);
store(&v_event_50,arg(args,0));
{
let v_payload_51=Cell::new(U);
store(&v_payload_51,c.new_(c.global("Uint8Array"),&[c.method(c.get(c.get(v_event_50.get(),S("data"))?,S("buffer"))?,S("slice"),&[c.get(c.get(v_event_50.get(),S("data"))?,S("byteOffset"))?,c.add(c.get(c.get(v_event_50.get(),S("data"))?,S("byteOffset"))?,c.get(c.get(v_event_50.get(),S("data"))?,S("byteLength"))?)])?])?);
{'v_loop_52: for elem in c.items(c.list(&{let mut v_v_54=Vec::new();v_v_54.extend(c.items(c.get(this,S("inputWaiters"))?)?);v_v_54}))?{c.step()?;let v_finish_53=Cell::new(U);store(&v_finish_53,elem);'v_loop_52_next: {let _=c.call(v_finish_53.get(),U,&[v_payload_51.get()])?;}}}
}
Ok(U)
}
// SteelSeriesRival3HidClient_fields @ 0
fn v_SteelSeriesRival3HidClient_fields_48(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

let _={let obj=this;let key=S("device");c.set(obj,key,U)?};
let _={let obj=this;let key=S("queue");c.set(obj,key,c.method(c.global("Promise"),S("resolve"),&[])?)?};
let _={let obj=this;let key=S("listenerAttached");c.set(obj,key,B(false))?};
let _={let obj=this;let key=S("inputWaiters");c.set(obj,key,c.new_(c.global("Set"),&[])?)?};
let _={let obj=this;let key=S("lastWritten");c.set(obj,key,c.obj(&[(S("dpi"),Null),
(S("pollingRateHz"),Null)]))?};
let _={let obj=this;let key=S("onInputReport");c.set(obj,key,c.func(v_callback_49,false,Some(this),&[]))?};
}
Ok(U)
}
