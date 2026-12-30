// Native Rust port of @openmouse/protocol 0.92.0. AGPL-3.0-or-later. See tools/translate.mjs.
// drivers/steelseries/sensei-310-hid.js
use crate::*;
pub(super) fn init(c:&Ctx)->R{
let this=U;
c.define("m_drivers_steelseries_sensei_310_hid","COMMAND_DELAY_MS",D(50.0));
c.define("m_drivers_steelseries_sensei_310_hid","FIRMWARE_TIMEOUT_MS",D(500.0));
c.define("m_drivers_steelseries_sensei_310_hid","DEFAULT_DPI",D(800.0));
c.define("m_drivers_steelseries_sensei_310_hid","DEFAULT_POLLING_HZ",D(1000.0));
c.define("m_drivers_steelseries_sensei_310_hid","SteelSeriesSensei310HidClient",{let class=c.class("SteelSeriesSensei310HidClient",U,c.func(v_SteelSeriesSensei310HidClient_fields_59,false,None,&[]),c.func(v_SteelSeriesSensei310HidClient_constructor_1,false,None,&[]),&[(true,false,"isSupported",c.func(v_SteelSeriesSensei310HidClient_isSupported_3,false,None,&[])),
(false,true,"pollIntervalMs",c.func(v_SteelSeriesSensei310HidClient_pollIntervalMs_6,false,None,&[])),
(false,true,"supportedPollingRates",c.func(v_SteelSeriesSensei310HidClient_supportedPollingRates_7,false,None,&[])),
(false,false,"getDpiOptions",c.func(v_SteelSeriesSensei310HidClient_getDpiOptions_9,false,None,&[])),
(false,false,"open",c.func(v_SteelSeriesSensei310HidClient_open_10,true,None,&[])),
(false,false,"close",c.func(v_SteelSeriesSensei310HidClient_close_11,true,None,&[])),
(false,false,"readStatus",c.func(v_SteelSeriesSensei310HidClient_readStatus_12,true,None,&[])),
(false,false,"setDpi",c.func(v_SteelSeriesSensei310HidClient_setDpi_19,true,None,&[])),
(false,false,"setPollingRate",c.func(v_SteelSeriesSensei310HidClient_setPollingRate_23,true,None,&[])),
(false,false,"setLedColor",c.func(v_SteelSeriesSensei310HidClient_setLedColor_27,true,None,&[])),
(false,false,"setButtonsMapping",c.func(v_SteelSeriesSensei310HidClient_setButtonsMapping_34,true,None,&[])),
(false,false,"probeFirmware",c.func(v_SteelSeriesSensei310HidClient_probeFirmware_38,true,None,&[])),
(false,false,"write",c.func(v_SteelSeriesSensei310HidClient_write_48,true,None,&[])),
(false,false,"delay",c.func(v_SteelSeriesSensei310HidClient_delay_50,false,None,&[])),
(false,false,"run",c.func(v_SteelSeriesSensei310HidClient_run_54,true,None,&[]))]);class});
Ok(U)
}
// SteelSeriesSensei310HidClient_constructor @ 41
fn v_SteelSeriesSensei310HidClient_constructor_1(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_2=Cell::new(U);
store(&v_device_2,arg(args,0));
{

let _={let obj=this;let key=S("device");c.set(obj,key,v_device_2.get())?};
}
Ok(U)
}
// SteelSeriesSensei310HidClient_isSupported @ 44
fn v_SteelSeriesSensei310HidClient_isSupported_3(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_4=Cell::new(U);
store(&v_device_4,arg(args,0));
{

if c.truth(B(!c.eq(c.get(v_device_4.get(),S("vendorId"))?,c.load("m_steelseries_devices",super::m_steelseries_devices::init,"STEELSERIES_VENDOR_ID")?))){return Ok(B(false));}
return Ok(B(c.eq('v_opt_5: {c.get({let optional=c.method(c.load("m_steelseries_devices",super::m_steelseries_devices::init,"STEELSERIES_PRODUCTS")?,S("get"),&[c.get(v_device_4.get(),S("productId"))?])?;if optional.nil(){break 'v_opt_5 U;}optional},S("family"))?},S("sensei-310"))));
}
Ok(U)
}
// SteelSeriesSensei310HidClient_pollIntervalMs @ 49
fn v_SteelSeriesSensei310HidClient_pollIntervalMs_6(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(D(30000.0));
}
Ok(U)
}
// SteelSeriesSensei310HidClient_supportedPollingRates @ 50
fn v_SteelSeriesSensei310HidClient_supportedPollingRates_7(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.list(&{let mut v_v_8=Vec::new();v_v_8.extend(c.items(c.load("m_steelseries_sensei_310",super::m_steelseries_sensei_310::init,"SENSEI310_POLLING_RATES")?)?);v_v_8}));
}
Ok(U)
}
// SteelSeriesSensei310HidClient_getDpiOptions @ 51
fn v_SteelSeriesSensei310HidClient_getDpiOptions_9(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.call(c.load("m_steelseries_sensei_310",super::m_steelseries_sensei_310::init,"steelseriesSensei310DpiOptions")?,U,&[])?);
}
Ok(U)
}
// SteelSeriesSensei310HidClient_open @ 52
fn v_SteelSeriesSensei310HidClient_open_10(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

if c.truth(B(!c.truth(c.get(c.get(this,S("device"))?,S("opened"))?))){let _=c.wait(c.method(c.get(this,S("device"))?,S("open"),&[])?)?;}
if c.truth(B(!c.truth(c.get(this,S("listenerAttached"))?))){{

let _=c.method(c.get(this,S("device"))?,S("addEventListener"),&[S("inputreport"),c.get(this,S("onInputReport"))?])?;
let _={let obj=this;let key=S("listenerAttached");c.set(obj,key,B(true))?};
}}
}
Ok(U)
}
// SteelSeriesSensei310HidClient_close @ 60
fn v_SteelSeriesSensei310HidClient_close_11(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

if c.truth(c.get(this,S("listenerAttached"))?){{

let _=c.method(c.get(this,S("device"))?,S("removeEventListener"),&[S("inputreport"),c.get(this,S("onInputReport"))?])?;
let _={let obj=this;let key=S("listenerAttached");c.set(obj,key,B(false))?};
}}
if c.truth(c.get(c.get(this,S("device"))?,S("opened"))?){let _=c.wait(c.method(c.get(this,S("device"))?,S("close"),&[])?)?;}
}
Ok(U)
}
// callback @ 69
fn v_callback_13(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_firmware_14=Cell::new(U);
let v_product_15=Cell::new(U);
let v_name_16=Cell::new(U);
let _=c.wait(c.method(this,S("open"),&[])?)?;
store(&v_firmware_14,c.wait(c.method(this,S("probeFirmware"),&[])?)?);
store(&v_product_15,c.method(c.load("m_steelseries_devices",super::m_steelseries_devices::init,"STEELSERIES_PRODUCTS")?,S("get"),&[c.get(c.get(this,S("device"))?,S("productId"))?])?);
store(&v_name_16,{let left='v_opt_17: {{let recv=c.get(c.get(this,S("device"))?,S("productName"))?;if recv.nil(){break 'v_opt_17 U;}c.method(recv,S("trim"),&[])?}};if !c.truth(left){c.concat(&[S("SteelSeries "),{let left='v_opt_18: {c.get({let optional=v_product_15.get();if optional.nil(){break 'v_opt_18 U;}optional},S("model"))?};if left.nil(){S("Sensei 310")}else{left}},S("")])}else{left}});
return Ok(c.obj(&[(S("brand"),S("SteelSeries")),
(S("name"),v_name_16.get()),
(S("ui"),c.literal("{\"family\":\"steelseries-sensei-310\",\"settingsReady\":true,\"valuesVerified\":false,\"hideUnsupportedPollingRates\":true,\"hideProcessingCard\":true,\"pollingNote\":\"The Sensei 310 cannot report its current settings; values shown are the last written by this app, or assumed defaults.\",\"defaultDisplayName\":\"SteelSeries Sensei 310\"}")?),
(S("batteryPercent"),Null),
(S("batteryState"),S("Unknown")),
(S("dpi"),{let left=c.get(c.get(this,S("lastWritten"))?,S("dpi"))?;if left.nil(){c.load("m_drivers_steelseries_sensei_310_hid",super::m_drivers_steelseries_sensei_310_hid::init,"DEFAULT_DPI")?}else{left}}),
(S("pollingRateHz"),{let left=c.get(c.get(this,S("lastWritten"))?,S("pollingRateHz"))?;if left.nil(){c.load("m_drivers_steelseries_sensei_310_hid",super::m_drivers_steelseries_sensei_310_hid::init,"DEFAULT_POLLING_HZ")?}else{left}}),
(S("supportedPollingRates"),c.get(this,S("supportedPollingRates"))?),
(S("activeProfile"),Null),
(S("connectionType"),S("Wired")),
(S("liftOffDistance"),Null),
(S("firmware"),c.list(&[c.get(v_firmware_14.get(),S("display"))?]))]));
}
Ok(U)
}
// SteelSeriesSensei310HidClient_readStatus @ 68
fn v_SteelSeriesSensei310HidClient_readStatus_12(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.wait(c.method(this,S("run"),&[c.func(v_callback_13,true,Some(this),&[])])?)?);
}
Ok(U)
}
// callback @ 105
fn v_callback_22(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_report_21=caps[0];
let v_dpi_20=caps[1];


{

let _=c.wait(c.method(this,S("open"),&[])?)?;
let _=c.wait(c.method(this,S("write"),&[c.val(v_report_21)])?)?;
let _=c.wait(c.method(this,S("delay"),&[c.load("m_drivers_steelseries_sensei_310_hid",super::m_drivers_steelseries_sensei_310_hid::init,"COMMAND_DELAY_MS")?])?)?;
let _=c.wait(c.method(this,S("write"),&[c.call(c.load("m_steelseries_sensei_310",super::m_steelseries_sensei_310::init,"steelseriesSensei310SaveCommand")?,U,&[])?])?)?;
let _={let obj=c.get(this,S("lastWritten"))?;let key=S("dpi");c.set(obj,key,c.val(v_dpi_20))?};
}
Ok(U)
}
// SteelSeriesSensei310HidClient_setDpi @ 103
fn v_SteelSeriesSensei310HidClient_setDpi_19(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_dpi_20=c.slot(U);
c.assign(v_dpi_20,arg(args,0));
{
let v_report_21=c.slot(U);
c.assign(v_report_21,c.call(c.load("m_steelseries_sensei_310",super::m_steelseries_sensei_310::init,"steelseriesSensei310EncodeSensitivity1")?,U,&[c.val(v_dpi_20)])?);
let _=c.wait(c.method(this,S("run"),&[c.func(v_callback_22,true,Some(this),&[v_report_21,v_dpi_20])])?)?;
return Ok(c.val(v_dpi_20));
}
Ok(U)
}
// callback @ 116
fn v_callback_26(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_report_25=caps[0];
let v_pollingRateHz_24=caps[1];


{

let _=c.wait(c.method(this,S("open"),&[])?)?;
let _=c.wait(c.method(this,S("write"),&[c.val(v_report_25)])?)?;
let _=c.wait(c.method(this,S("delay"),&[c.load("m_drivers_steelseries_sensei_310_hid",super::m_drivers_steelseries_sensei_310_hid::init,"COMMAND_DELAY_MS")?])?)?;
let _=c.wait(c.method(this,S("write"),&[c.call(c.load("m_steelseries_sensei_310",super::m_steelseries_sensei_310::init,"steelseriesSensei310SaveCommand")?,U,&[])?])?)?;
let _={let obj=c.get(this,S("lastWritten"))?;let key=S("pollingRateHz");c.set(obj,key,c.val(v_pollingRateHz_24))?};
}
Ok(U)
}
// SteelSeriesSensei310HidClient_setPollingRate @ 114
fn v_SteelSeriesSensei310HidClient_setPollingRate_23(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_pollingRateHz_24=c.slot(U);
c.assign(v_pollingRateHz_24,arg(args,0));
{
let v_report_25=c.slot(U);
c.assign(v_report_25,c.call(c.load("m_steelseries_sensei_310",super::m_steelseries_sensei_310::init,"steelseriesSensei310EncodePollingRate")?,U,&[c.val(v_pollingRateHz_24)])?);
let _=c.wait(c.method(this,S("run"),&[c.func(v_callback_26,true,Some(this),&[v_report_25,v_pollingRateHz_24])])?)?;
return Ok(c.val(v_pollingRateHz_24));
}
Ok(U)
}
// callback @ 127
fn v_callback_33(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_report_32=caps[0];


{

let _=c.wait(c.method(this,S("open"),&[])?)?;
let _=c.wait(c.method(c.get(this,S("device"))?,S("sendFeatureReport"),&[c.load("m_steelseries_sensei_310",super::m_steelseries_sensei_310::init,"STEELSERIES_SENSEI310_REPORT_ID")?,c.get(c.val(v_report_32),S("buffer"))?])?)?;
let _=c.wait(c.method(this,S("delay"),&[c.load("m_drivers_steelseries_sensei_310_hid",super::m_drivers_steelseries_sensei_310_hid::init,"COMMAND_DELAY_MS")?])?)?;
let _=c.wait(c.method(this,S("write"),&[c.call(c.load("m_steelseries_sensei_310",super::m_steelseries_sensei_310::init,"steelseriesSensei310SaveCommand")?,U,&[])?])?)?;
}
Ok(U)
}
// SteelSeriesSensei310HidClient_setLedColor @ 125
fn v_SteelSeriesSensei310HidClient_setLedColor_27(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_led_28=Cell::new(U);
let v_r_29=Cell::new(U);
let v_g_30=Cell::new(U);
let v_b_31=Cell::new(U);
store(&v_led_28,arg(args,0));
store(&v_r_29,arg(args,1));
store(&v_g_30,arg(args,2));
store(&v_b_31,arg(args,3));
{
let v_report_32=c.slot(U);
c.assign(v_report_32,c.call(c.load("m_steelseries_sensei_310",super::m_steelseries_sensei_310::init,"steelseriesSensei310EncodeLedColor")?,U,&[v_led_28.get(),v_r_29.get(),v_g_30.get(),v_b_31.get()])?);
let _=c.wait(c.method(this,S("run"),&[c.func(v_callback_33,true,Some(this),&[v_report_32])])?)?;
}
Ok(U)
}
// callback @ 136
fn v_callback_37(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_report_36=caps[0];


{

let _=c.wait(c.method(this,S("open"),&[])?)?;
let _=c.wait(c.method(this,S("write"),&[c.val(v_report_36)])?)?;
let _=c.wait(c.method(this,S("delay"),&[c.load("m_drivers_steelseries_sensei_310_hid",super::m_drivers_steelseries_sensei_310_hid::init,"COMMAND_DELAY_MS")?])?)?;
let _=c.wait(c.method(this,S("write"),&[c.call(c.load("m_steelseries_sensei_310",super::m_steelseries_sensei_310::init,"steelseriesSensei310SaveCommand")?,U,&[])?])?)?;
}
Ok(U)
}
// SteelSeriesSensei310HidClient_setButtonsMapping @ 134
fn v_SteelSeriesSensei310HidClient_setButtonsMapping_34(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_mapping_35=Cell::new(U);
store(&v_mapping_35,arg(args,0));
{
let v_report_36=c.slot(U);
c.assign(v_report_36,c.call(c.load("m_steelseries_sensei_310",super::m_steelseries_sensei_310::init,"steelseriesSensei310EncodeButtonsMapping")?,U,&[v_mapping_35.get()])?);
let _=c.wait(c.method(this,S("run"),&[c.func(v_callback_37,true,Some(this),&[v_report_36])])?)?;
}
Ok(U)
}
// callback @ 150
fn v_callback_45(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_timer_43=caps[0];
let v_finish_44=caps[1];
let v_resolve_42=caps[2];
let v_payload_46=Cell::new(U);
store(&v_payload_46,arg(args,0));
{

let _=c.call(c.global("clearTimeout"),U,&[c.val(v_timer_43)])?;
let _=c.method(c.get(this,S("inputWaiters"))?,S("delete"),&[c.val(v_finish_44)])?;
let _=c.call(c.val(v_resolve_42),U,&[v_payload_46.get()])?;
}
Ok(U)
}
// callback @ 155
fn v_callback_47(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_finish_44=caps[0];


Ok(c.call(c.val(v_finish_44),U,&[Null])?)
}
// callback @ 148
fn v_callback_41(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_resolve_42=c.slot(U);
c.assign(v_resolve_42,arg(args,0));
{
let v_timer_43=c.slot(U);
let v_finish_44=c.slot(U);
c.assign(v_timer_43,U);
c.assign(v_finish_44,c.func(v_callback_45,false,Some(this),&[v_timer_43,v_finish_44,v_resolve_42]));
let _={c.assign(v_timer_43,c.call(c.global("setTimeout"),U,&[c.func(v_callback_47,false,Some(this),&[v_finish_44]),c.load("m_drivers_steelseries_sensei_310_hid",super::m_drivers_steelseries_sensei_310_hid::init,"FIRMWARE_TIMEOUT_MS")?])?)};
let _=c.method(c.get(this,S("inputWaiters"))?,S("add"),&[c.val(v_finish_44)])?;
}
Ok(U)
}
// SteelSeriesSensei310HidClient_probeFirmware @ 147
fn v_SteelSeriesSensei310HidClient_probeFirmware_38(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_response_39=Cell::new(U);
let v_payload_40=Cell::new(U);
store(&v_response_39,c.new_(c.global("Promise"),&[c.func(v_callback_41,false,Some(this),&[])])?);
let _=c.wait(c.method(this,S("write"),&[c.call(c.load("m_steelseries_sensei_310",super::m_steelseries_sensei_310::init,"steelseriesSensei310FirmwareQuery")?,U,&[])?])?)?;
store(&v_payload_40,c.wait(v_response_39.get())?);
if c.truth(B(!c.truth(v_payload_40.get()))){{

return Err(c.new_(c.global("Error"),&[S("The Sensei 310 did not answer the firmware query on this interface. Add the device again and choose another entry.")])?);
}}
return Ok(c.call(c.load("m_steelseries_sensei_310",super::m_steelseries_sensei_310::init,"steelseriesSensei310DecodeFirmware")?,U,&[v_payload_40.get()])?);
}
Ok(U)
}
// SteelSeriesSensei310HidClient_write @ 165
fn v_SteelSeriesSensei310HidClient_write_48(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_payload_49=Cell::new(U);
store(&v_payload_49,arg(args,0));
{

let _=c.wait(c.method(c.get(this,S("device"))?,S("sendReport"),&[c.load("m_steelseries_sensei_310",super::m_steelseries_sensei_310::init,"STEELSERIES_SENSEI310_REPORT_ID")?,c.get(v_payload_49.get(),S("buffer"))?])?)?;
}
Ok(U)
}
// callback @ 169
fn v_callback_52(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_milliseconds_51=caps[0];
let v_resolve_53=Cell::new(U);
store(&v_resolve_53,arg(args,0));
Ok(c.call(c.global("setTimeout"),U,&[v_resolve_53.get(),c.val(v_milliseconds_51)])?)
}
// SteelSeriesSensei310HidClient_delay @ 168
fn v_SteelSeriesSensei310HidClient_delay_50(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_milliseconds_51=c.slot(U);
c.assign(v_milliseconds_51,arg(args,0));
{

return Ok(c.new_(c.global("Promise"),&[c.func(v_callback_52,false,Some(this),&[v_milliseconds_51])])?);
}
Ok(U)
}
// callback @ 173
fn v_callback_57(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(U)
}
// callback @ 173
fn v_callback_58(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(U)
}
// SteelSeriesSensei310HidClient_run @ 171
fn v_SteelSeriesSensei310HidClient_run_54(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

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
// callback @ 36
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
// SteelSeriesSensei310HidClient_fields @ 0
fn v_SteelSeriesSensei310HidClient_fields_59(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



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
