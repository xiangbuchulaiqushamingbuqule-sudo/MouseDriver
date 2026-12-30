// Native Rust port of @openmouse/protocol 0.92.0. AGPL-3.0-or-later. See tools/translate.mjs.
// drivers/steelseries/sensei-ten-hid.js
use crate::*;
pub(super) fn init(c:&Ctx)->R{
let this=U;
c.define("m_drivers_steelseries_sensei_ten_hid","COMMAND_DELAY_MS",D(50.0));
c.define("m_drivers_steelseries_sensei_ten_hid","FIRMWARE_TIMEOUT_MS",D(500.0));
c.define("m_drivers_steelseries_sensei_ten_hid","DEFAULT_DPI",D(400.0));
c.define("m_drivers_steelseries_sensei_ten_hid","DEFAULT_POLLING_HZ",D(1000.0));
c.define("m_drivers_steelseries_sensei_ten_hid","SteelSeriesSenseiTenHidClient",{let class=c.class("SteelSeriesSenseiTenHidClient",U,c.func(v_SteelSeriesSenseiTenHidClient_fields_59,false,None,&[]),c.func(v_SteelSeriesSenseiTenHidClient_constructor_1,false,None,&[]),&[(true,false,"isSupported",c.func(v_SteelSeriesSenseiTenHidClient_isSupported_3,false,None,&[])),
(false,true,"pollIntervalMs",c.func(v_SteelSeriesSenseiTenHidClient_pollIntervalMs_6,false,None,&[])),
(false,true,"supportedPollingRates",c.func(v_SteelSeriesSenseiTenHidClient_supportedPollingRates_7,false,None,&[])),
(false,false,"getDpiOptions",c.func(v_SteelSeriesSenseiTenHidClient_getDpiOptions_9,false,None,&[])),
(false,false,"open",c.func(v_SteelSeriesSenseiTenHidClient_open_10,true,None,&[])),
(false,false,"close",c.func(v_SteelSeriesSenseiTenHidClient_close_11,true,None,&[])),
(false,false,"readStatus",c.func(v_SteelSeriesSenseiTenHidClient_readStatus_12,true,None,&[])),
(false,false,"setDpi",c.func(v_SteelSeriesSenseiTenHidClient_setDpi_17,true,None,&[])),
(false,false,"setPollingRate",c.func(v_SteelSeriesSenseiTenHidClient_setPollingRate_21,true,None,&[])),
(false,false,"setLedColor",c.func(v_SteelSeriesSenseiTenHidClient_setLedColor_25,true,None,&[])),
(false,false,"setButtonsMapping",c.func(v_SteelSeriesSenseiTenHidClient_setButtonsMapping_31,true,None,&[])),
(false,false,"probeFirmware",c.func(v_SteelSeriesSenseiTenHidClient_probeFirmware_36,true,None,&[])),
(false,false,"write",c.func(v_SteelSeriesSenseiTenHidClient_write_46,true,None,&[])),
(false,false,"writeFeature",c.func(v_SteelSeriesSenseiTenHidClient_writeFeature_48,true,None,&[])),
(false,false,"delay",c.func(v_SteelSeriesSenseiTenHidClient_delay_50,false,None,&[])),
(false,false,"run",c.func(v_SteelSeriesSenseiTenHidClient_run_54,true,None,&[]))]);class});
Ok(U)
}
// SteelSeriesSenseiTenHidClient_constructor @ 47
fn v_SteelSeriesSenseiTenHidClient_constructor_1(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_2=Cell::new(U);
store(&v_device_2,arg(args,0));
{

let _={let obj=this;let key=S("device");c.set(obj,key,v_device_2.get())?};
}
Ok(U)
}
// SteelSeriesSenseiTenHidClient_isSupported @ 50
fn v_SteelSeriesSenseiTenHidClient_isSupported_3(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_4=Cell::new(U);
store(&v_device_4,arg(args,0));
{

if c.truth(B(!c.eq(c.get(v_device_4.get(),S("vendorId"))?,c.load("m_steelseries_devices",super::m_steelseries_devices::init,"STEELSERIES_VENDOR_ID")?))){return Ok(B(false));}
return Ok(B(c.eq('v_opt_5: {c.get({let optional=c.method(c.load("m_steelseries_devices",super::m_steelseries_devices::init,"STEELSERIES_PRODUCTS")?,S("get"),&[c.get(v_device_4.get(),S("productId"))?])?;if optional.nil(){break 'v_opt_5 U;}optional},S("family"))?},S("sensei-ten"))));
}
Ok(U)
}
// SteelSeriesSenseiTenHidClient_pollIntervalMs @ 55
fn v_SteelSeriesSenseiTenHidClient_pollIntervalMs_6(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(D(30000.0));
}
Ok(U)
}
// SteelSeriesSenseiTenHidClient_supportedPollingRates @ 56
fn v_SteelSeriesSenseiTenHidClient_supportedPollingRates_7(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.list(&{let mut v_v_8=Vec::new();v_v_8.extend(c.items(c.load("m_steelseries_sensei_ten",super::m_steelseries_sensei_ten::init,"SENSEI_TEN_POLLING_RATES")?)?);v_v_8}));
}
Ok(U)
}
// SteelSeriesSenseiTenHidClient_getDpiOptions @ 57
fn v_SteelSeriesSenseiTenHidClient_getDpiOptions_9(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.call(c.load("m_steelseries_sensei_ten",super::m_steelseries_sensei_ten::init,"steelseriesSenseiTenDpiOptions")?,U,&[])?);
}
Ok(U)
}
// SteelSeriesSenseiTenHidClient_open @ 58
fn v_SteelSeriesSenseiTenHidClient_open_10(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

if c.truth(B(!c.truth(c.get(c.get(this,S("device"))?,S("opened"))?))){let _=c.wait(c.method(c.get(this,S("device"))?,S("open"),&[])?)?;}
if c.truth(B(!c.truth(c.get(this,S("listenerAttached"))?))){{

let _=c.method(c.get(this,S("device"))?,S("addEventListener"),&[S("inputreport"),c.get(this,S("onInputReport"))?])?;
let _={let obj=this;let key=S("listenerAttached");c.set(obj,key,B(true))?};
}}
}
Ok(U)
}
// SteelSeriesSenseiTenHidClient_close @ 66
fn v_SteelSeriesSenseiTenHidClient_close_11(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

if c.truth(c.get(this,S("listenerAttached"))?){{

let _=c.method(c.get(this,S("device"))?,S("removeEventListener"),&[S("inputreport"),c.get(this,S("onInputReport"))?])?;
let _={let obj=this;let key=S("listenerAttached");c.set(obj,key,B(false))?};
}}
if c.truth(c.get(c.get(this,S("device"))?,S("opened"))?){let _=c.wait(c.method(c.get(this,S("device"))?,S("close"),&[])?)?;}
}
Ok(U)
}
// callback @ 75
fn v_callback_13(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_firmware_14=Cell::new(U);
let v_name_15=Cell::new(U);
let _=c.wait(c.method(this,S("open"),&[])?)?;
store(&v_firmware_14,c.wait(c.method(this,S("probeFirmware"),&[])?)?);
store(&v_name_15,{let left='v_opt_16: {{let recv=c.get(c.get(this,S("device"))?,S("productName"))?;if recv.nil(){break 'v_opt_16 U;}c.method(recv,S("trim"),&[])?}};if !c.truth(left){S("SteelSeries Sensei TEN")}else{left}});
return Ok(c.obj(&[(S("brand"),S("SteelSeries")),
(S("name"),v_name_15.get()),
(S("ui"),c.literal("{\"family\":\"steelseries-sensei-ten\",\"settingsReady\":true,\"valuesVerified\":false,\"hideUnsupportedPollingRates\":true,\"hideProcessingCard\":true,\"pollingNote\":\"The Sensei TEN cannot report its current settings; values shown are the last written by this app, or assumed defaults.\",\"defaultDisplayName\":\"SteelSeries Sensei TEN\"}")?),
(S("batteryPercent"),Null),
(S("batteryState"),S("Unknown")),
(S("dpi"),{let left=c.get(c.get(this,S("lastWritten"))?,S("dpi"))?;if left.nil(){c.load("m_drivers_steelseries_sensei_ten_hid",super::m_drivers_steelseries_sensei_ten_hid::init,"DEFAULT_DPI")?}else{left}}),
(S("pollingRateHz"),{let left=c.get(c.get(this,S("lastWritten"))?,S("pollingRateHz"))?;if left.nil(){c.load("m_drivers_steelseries_sensei_ten_hid",super::m_drivers_steelseries_sensei_ten_hid::init,"DEFAULT_POLLING_HZ")?}else{left}}),
(S("supportedPollingRates"),c.get(this,S("supportedPollingRates"))?),
(S("activeProfile"),Null),
(S("connectionType"),S("Wired")),
(S("liftOffDistance"),Null),
(S("firmware"),c.list(&[c.get(v_firmware_14.get(),S("display"))?]))]));
}
Ok(U)
}
// SteelSeriesSenseiTenHidClient_readStatus @ 74
fn v_SteelSeriesSenseiTenHidClient_readStatus_12(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.wait(c.method(this,S("run"),&[c.func(v_callback_13,true,Some(this),&[])])?)?);
}
Ok(U)
}
// callback @ 110
fn v_callback_20(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_report_19=caps[0];
let v_dpi_18=caps[1];


{

let _=c.wait(c.method(this,S("open"),&[])?)?;
let _=c.wait(c.method(this,S("write"),&[c.val(v_report_19)])?)?;
let _=c.wait(c.method(this,S("delay"),&[c.load("m_drivers_steelseries_sensei_ten_hid",super::m_drivers_steelseries_sensei_ten_hid::init,"COMMAND_DELAY_MS")?])?)?;
let _=c.wait(c.method(this,S("write"),&[c.call(c.load("m_steelseries_sensei_ten",super::m_steelseries_sensei_ten::init,"steelseriesSenseiTenSaveCommand")?,U,&[])?])?)?;
let _={let obj=c.get(this,S("lastWritten"))?;let key=S("dpi");c.set(obj,key,c.val(v_dpi_18))?};
}
Ok(U)
}
// SteelSeriesSenseiTenHidClient_setDpi @ 108
fn v_SteelSeriesSenseiTenHidClient_setDpi_17(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_dpi_18=c.slot(U);
c.assign(v_dpi_18,arg(args,0));
{
let v_report_19=c.slot(U);
c.assign(v_report_19,c.call(c.load("m_steelseries_sensei_ten",super::m_steelseries_sensei_ten::init,"steelseriesSenseiTenEncodeDpiPresets")?,U,&[c.list(&[c.val(v_dpi_18)]),D(0.0)])?);
let _=c.wait(c.method(this,S("run"),&[c.func(v_callback_20,true,Some(this),&[v_report_19,v_dpi_18])])?)?;
return Ok(c.val(v_dpi_18));
}
Ok(U)
}
// callback @ 121
fn v_callback_24(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_report_23=caps[0];
let v_pollingRateHz_22=caps[1];


{

let _=c.wait(c.method(this,S("open"),&[])?)?;
let _=c.wait(c.method(this,S("write"),&[c.val(v_report_23)])?)?;
let _=c.wait(c.method(this,S("delay"),&[c.load("m_drivers_steelseries_sensei_ten_hid",super::m_drivers_steelseries_sensei_ten_hid::init,"COMMAND_DELAY_MS")?])?)?;
let _=c.wait(c.method(this,S("write"),&[c.call(c.load("m_steelseries_sensei_ten",super::m_steelseries_sensei_ten::init,"steelseriesSenseiTenSaveCommand")?,U,&[])?])?)?;
let _={let obj=c.get(this,S("lastWritten"))?;let key=S("pollingRateHz");c.set(obj,key,c.val(v_pollingRateHz_22))?};
}
Ok(U)
}
// SteelSeriesSenseiTenHidClient_setPollingRate @ 119
fn v_SteelSeriesSenseiTenHidClient_setPollingRate_21(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_pollingRateHz_22=c.slot(U);
c.assign(v_pollingRateHz_22,arg(args,0));
{
let v_report_23=c.slot(U);
c.assign(v_report_23,c.call(c.load("m_steelseries_sensei_ten",super::m_steelseries_sensei_ten::init,"steelseriesSenseiTenEncodePollingRate")?,U,&[c.val(v_pollingRateHz_22)])?);
let _=c.wait(c.method(this,S("run"),&[c.func(v_callback_24,true,Some(this),&[v_report_23,v_pollingRateHz_22])])?)?;
return Ok(c.val(v_pollingRateHz_22));
}
Ok(U)
}
// callback @ 133
fn v_callback_30(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_report_29=caps[0];


{

let _=c.wait(c.method(this,S("open"),&[])?)?;
let _=c.wait(c.method(this,S("writeFeature"),&[c.val(v_report_29)])?)?;
let _=c.wait(c.method(this,S("delay"),&[c.load("m_drivers_steelseries_sensei_ten_hid",super::m_drivers_steelseries_sensei_ten_hid::init,"COMMAND_DELAY_MS")?])?)?;
let _=c.wait(c.method(this,S("write"),&[c.call(c.load("m_steelseries_sensei_ten",super::m_steelseries_sensei_ten::init,"steelseriesSenseiTenSaveCommand")?,U,&[])?])?)?;
}
Ok(U)
}
// SteelSeriesSenseiTenHidClient_setLedColor @ 131
fn v_SteelSeriesSenseiTenHidClient_setLedColor_25(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_led_26=Cell::new(U);
let v_stops_27=Cell::new(U);
let v_durationMs_28=Cell::new(U);
store(&v_led_26,arg(args,0));
store(&v_stops_27,arg(args,1));
store(&v_durationMs_28,arg(args,2));
{
let v_report_29=c.slot(U);
c.assign(v_report_29,c.call(c.load("m_steelseries_sensei_ten",super::m_steelseries_sensei_ten::init,"steelseriesSenseiTenEncodeLedColor")?,U,&[v_led_26.get(),v_stops_27.get(),v_durationMs_28.get()])?);
let _=c.wait(c.method(this,S("run"),&[c.func(v_callback_30,true,Some(this),&[v_report_29])])?)?;
}
Ok(U)
}
// callback @ 142
fn v_callback_35(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_report_34=caps[0];


{

let _=c.wait(c.method(this,S("open"),&[])?)?;
let _=c.wait(c.method(this,S("write"),&[c.val(v_report_34)])?)?;
let _=c.wait(c.method(this,S("delay"),&[c.load("m_drivers_steelseries_sensei_ten_hid",super::m_drivers_steelseries_sensei_ten_hid::init,"COMMAND_DELAY_MS")?])?)?;
let _=c.wait(c.method(this,S("write"),&[c.call(c.load("m_steelseries_sensei_ten",super::m_steelseries_sensei_ten::init,"steelseriesSenseiTenSaveCommand")?,U,&[])?])?)?;
}
Ok(U)
}
// SteelSeriesSenseiTenHidClient_setButtonsMapping @ 140
fn v_SteelSeriesSenseiTenHidClient_setButtonsMapping_31(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_mapping_32=Cell::new(U);
let v_v_33=arg(args,0);store(&v_mapping_32,if v_v_33.undef(){c.load("m_steelseries_sensei_ten",super::m_steelseries_sensei_ten::init,"SENSEI_TEN_DEFAULT_BUTTONS_MAPPING")?}else{v_v_33});
{
let v_report_34=c.slot(U);
c.assign(v_report_34,c.call(c.load("m_steelseries_sensei_ten",super::m_steelseries_sensei_ten::init,"steelseriesSenseiTenEncodeButtonsMapping")?,U,&[v_mapping_32.get()])?);
let _=c.wait(c.method(this,S("run"),&[c.func(v_callback_35,true,Some(this),&[v_report_34])])?)?;
}
Ok(U)
}
// callback @ 156
fn v_callback_43(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_timer_41=caps[0];
let v_finish_42=caps[1];
let v_resolve_40=caps[2];
let v_payload_44=Cell::new(U);
store(&v_payload_44,arg(args,0));
{

let _=c.call(c.global("clearTimeout"),U,&[c.val(v_timer_41)])?;
let _=c.method(c.get(this,S("inputWaiters"))?,S("delete"),&[c.val(v_finish_42)])?;
let _=c.call(c.val(v_resolve_40),U,&[v_payload_44.get()])?;
}
Ok(U)
}
// callback @ 161
fn v_callback_45(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_finish_42=caps[0];


Ok(c.call(c.val(v_finish_42),U,&[Null])?)
}
// callback @ 154
fn v_callback_39(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_resolve_40=c.slot(U);
c.assign(v_resolve_40,arg(args,0));
{
let v_timer_41=c.slot(U);
let v_finish_42=c.slot(U);
c.assign(v_timer_41,U);
c.assign(v_finish_42,c.func(v_callback_43,false,Some(this),&[v_timer_41,v_finish_42,v_resolve_40]));
let _={c.assign(v_timer_41,c.call(c.global("setTimeout"),U,&[c.func(v_callback_45,false,Some(this),&[v_finish_42]),c.load("m_drivers_steelseries_sensei_ten_hid",super::m_drivers_steelseries_sensei_ten_hid::init,"FIRMWARE_TIMEOUT_MS")?])?)};
let _=c.method(c.get(this,S("inputWaiters"))?,S("add"),&[c.val(v_finish_42)])?;
}
Ok(U)
}
// SteelSeriesSenseiTenHidClient_probeFirmware @ 153
fn v_SteelSeriesSenseiTenHidClient_probeFirmware_36(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_response_37=Cell::new(U);
let v_payload_38=Cell::new(U);
store(&v_response_37,c.new_(c.global("Promise"),&[c.func(v_callback_39,false,Some(this),&[])])?);
let _=c.wait(c.method(this,S("write"),&[c.call(c.load("m_steelseries_sensei_ten",super::m_steelseries_sensei_ten::init,"steelseriesSenseiTenFirmwareQuery")?,U,&[])?])?)?;
store(&v_payload_38,c.wait(v_response_37.get())?);
if c.truth(B(!c.truth(v_payload_38.get()))){{

return Err(c.new_(c.global("Error"),&[S("The Sensei TEN did not answer on this interface. Close SteelSeries GG (and the SteelSeriesEngine service); if it still does not answer, add the device again and choose another entry.")])?);
}}
return Ok(c.call(c.load("m_steelseries_sensei_ten",super::m_steelseries_sensei_ten::init,"steelseriesSenseiTenDecodeFirmware")?,U,&[v_payload_38.get()])?);
}
Ok(U)
}
// SteelSeriesSenseiTenHidClient_write @ 171
fn v_SteelSeriesSenseiTenHidClient_write_46(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_payload_47=Cell::new(U);
store(&v_payload_47,arg(args,0));
{

let _=c.wait(c.method(c.get(this,S("device"))?,S("sendReport"),&[c.load("m_steelseries_sensei_ten",super::m_steelseries_sensei_ten::init,"SENSEI_TEN_REPORT_ID")?,c.get(v_payload_47.get(),S("buffer"))?])?)?;
}
Ok(U)
}
// SteelSeriesSenseiTenHidClient_writeFeature @ 174
fn v_SteelSeriesSenseiTenHidClient_writeFeature_48(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_payload_49=Cell::new(U);
store(&v_payload_49,arg(args,0));
{

let _=c.wait(c.method(c.get(this,S("device"))?,S("sendFeatureReport"),&[c.load("m_steelseries_sensei_ten",super::m_steelseries_sensei_ten::init,"SENSEI_TEN_REPORT_ID")?,c.get(v_payload_49.get(),S("buffer"))?])?)?;
}
Ok(U)
}
// callback @ 178
fn v_callback_52(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_milliseconds_51=caps[0];
let v_resolve_53=Cell::new(U);
store(&v_resolve_53,arg(args,0));
Ok(c.call(c.global("setTimeout"),U,&[v_resolve_53.get(),c.val(v_milliseconds_51)])?)
}
// SteelSeriesSenseiTenHidClient_delay @ 177
fn v_SteelSeriesSenseiTenHidClient_delay_50(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_milliseconds_51=c.slot(U);
c.assign(v_milliseconds_51,arg(args,0));
{

return Ok(c.new_(c.global("Promise"),&[c.func(v_callback_52,false,Some(this),&[v_milliseconds_51])])?);
}
Ok(U)
}
// callback @ 182
fn v_callback_57(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(U)
}
// callback @ 182
fn v_callback_58(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(U)
}
// SteelSeriesSenseiTenHidClient_run @ 180
fn v_SteelSeriesSenseiTenHidClient_run_54(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_operation_55=Cell::new(U);
store(&v_operation_55,arg(args,0));
{
let v_result_56=Cell::new(U);
store(&v_result_56,c.method(c.get(this,S("queue"))?,S("then"),&[v_operation_55.get(),v_operation_55.get()])?);
let _={let obj=this;let key=S("queue");c.set(obj,key,c.method(v_result_56.get(),S("then"),&[c.func(v_callback_57,false,Some(this),&[]),c.func(v_callback_58,false,Some(this),&[])])?)?};
return Ok(c.wait(v_result_56.get())?);
}
Ok(U)
}
// callback @ 42
fn v_callback_60(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_event_61=Cell::new(U);
store(&v_event_61,arg(args,0));
{
let v_payload_62=Cell::new(U);
store(&v_payload_62,c.new_(c.global("Uint8Array"),&[c.method(c.get(c.get(v_event_61.get(),S("data"))?,S("buffer"))?,S("slice"),&[c.get(c.get(v_event_61.get(),S("data"))?,S("byteOffset"))?,c.add(c.get(c.get(v_event_61.get(),S("data"))?,S("byteOffset"))?,c.get(c.get(v_event_61.get(),S("data"))?,S("byteLength"))?)])?])?);
{'v_loop_63: for elem in c.items(c.list(&{let mut v_v_65=Vec::new();v_v_65.extend(c.items(c.get(this,S("inputWaiters"))?)?);v_v_65}))?{c.step()?;let v_finish_64=Cell::new(U);store(&v_finish_64,elem);'v_loop_63_next: {let _=c.call(v_finish_64.get(),U,&[v_payload_62.get()])?;}}}
}
Ok(U)
}
// SteelSeriesSenseiTenHidClient_fields @ 0
fn v_SteelSeriesSenseiTenHidClient_fields_59(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

let _={let obj=this;let key=S("device");c.set(obj,key,U)?};
let _={let obj=this;let key=S("queue");c.set(obj,key,c.method(c.global("Promise"),S("resolve"),&[])?)?};
let _={let obj=this;let key=S("listenerAttached");c.set(obj,key,B(false))?};
let _={let obj=this;let key=S("inputWaiters");c.set(obj,key,c.new_(c.global("Set"),&[])?)?};
let _={let obj=this;let key=S("lastWritten");c.set(obj,key,c.obj(&[(S("dpi"),Null),
(S("pollingRateHz"),Null)]))?};
let _={let obj=this;let key=S("onInputReport");c.set(obj,key,c.func(v_callback_60,false,Some(this),&[]))?};
}
Ok(U)
}
