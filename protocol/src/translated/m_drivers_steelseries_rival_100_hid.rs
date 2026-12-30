// Native Rust port of @openmouse/protocol 0.92.0. AGPL-3.0-or-later. See tools/translate.mjs.
// drivers/steelseries/rival-100-hid.js
use crate::*;
pub(super) fn init(c:&Ctx)->R{
let this=U;
c.define("m_drivers_steelseries_rival_100_hid","COMMAND_DELAY_MS",D(50.0));
c.define("m_drivers_steelseries_rival_100_hid","RESPONSE_TIMEOUT_MS",D(500.0));
c.define("m_drivers_steelseries_rival_100_hid","DEFAULT_DPI",D(1000.0));
c.define("m_drivers_steelseries_rival_100_hid","DEFAULT_POLLING_HZ",D(1000.0));
c.define("m_drivers_steelseries_rival_100_hid","PC_BANG_PRODUCT_ID",D(5896.0));
c.define("m_drivers_steelseries_rival_100_hid","SteelSeriesRival100HidClient",{let class=c.class("SteelSeriesRival100HidClient",U,c.func(v_SteelSeriesRival100HidClient_fields_60,false,None,&[]),c.func(v_SteelSeriesRival100HidClient_constructor_1,false,None,&[]),&[(true,false,"isSupported",c.func(v_SteelSeriesRival100HidClient_isSupported_3,false,None,&[])),
(false,true,"pollIntervalMs",c.func(v_SteelSeriesRival100HidClient_pollIntervalMs_6,false,None,&[])),
(false,true,"supportedPollingRates",c.func(v_SteelSeriesRival100HidClient_supportedPollingRates_7,false,None,&[])),
(false,false,"getDpiOptions",c.func(v_SteelSeriesRival100HidClient_getDpiOptions_9,false,None,&[])),
(false,false,"open",c.func(v_SteelSeriesRival100HidClient_open_10,true,None,&[])),
(false,false,"close",c.func(v_SteelSeriesRival100HidClient_close_11,true,None,&[])),
(false,false,"readStatus",c.func(v_SteelSeriesRival100HidClient_readStatus_12,true,None,&[])),
(false,false,"setDpi",c.func(v_SteelSeriesRival100HidClient_setDpi_19,true,None,&[])),
(false,false,"setDpiPreset2",c.func(v_SteelSeriesRival100HidClient_setDpiPreset2_21,true,None,&[])),
(false,false,"setPollingRate",c.func(v_SteelSeriesRival100HidClient_setPollingRate_23,true,None,&[])),
(false,false,"setLedColor",c.func(v_SteelSeriesRival100HidClient_setLedColor_25,true,None,&[])),
(false,false,"setLightEffect",c.func(v_SteelSeriesRival100HidClient_setLightEffect_29,true,None,&[])),
(false,false,"setButton6Mode",c.func(v_SteelSeriesRival100HidClient_setButton6Mode_31,true,None,&[])),
(false,false,"commit",c.func(v_SteelSeriesRival100HidClient_commit_36,true,None,&[])),
(false,false,"probeFirmware",c.func(v_SteelSeriesRival100HidClient_probeFirmware_39,true,None,&[])),
(false,false,"write",c.func(v_SteelSeriesRival100HidClient_write_49,true,None,&[])),
(false,false,"delay",c.func(v_SteelSeriesRival100HidClient_delay_51,false,None,&[])),
(false,false,"run",c.func(v_SteelSeriesRival100HidClient_run_55,true,None,&[]))]);class});
Ok(U)
}
// SteelSeriesRival100HidClient_constructor @ 45
fn v_SteelSeriesRival100HidClient_constructor_1(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_2=Cell::new(U);
store(&v_device_2,arg(args,0));
{

let _={let obj=this;let key=S("device");c.set(obj,key,v_device_2.get())?};
}
Ok(U)
}
// SteelSeriesRival100HidClient_isSupported @ 48
fn v_SteelSeriesRival100HidClient_isSupported_3(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_4=Cell::new(U);
store(&v_device_4,arg(args,0));
{

if c.truth(B(!c.eq(c.get(v_device_4.get(),S("vendorId"))?,c.load("m_steelseries_devices",super::m_steelseries_devices::init,"STEELSERIES_VENDOR_ID")?))){return Ok(B(false));}
return Ok(B(c.eq('v_opt_5: {c.get({let optional=c.method(c.load("m_steelseries_devices",super::m_steelseries_devices::init,"STEELSERIES_PRODUCTS")?,S("get"),&[c.get(v_device_4.get(),S("productId"))?])?;if optional.nil(){break 'v_opt_5 U;}optional},S("family"))?},S("rival-100"))));
}
Ok(U)
}
// SteelSeriesRival100HidClient_pollIntervalMs @ 53
fn v_SteelSeriesRival100HidClient_pollIntervalMs_6(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(D(30000.0));
}
Ok(U)
}
// SteelSeriesRival100HidClient_supportedPollingRates @ 54
fn v_SteelSeriesRival100HidClient_supportedPollingRates_7(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.list(&{let mut v_v_8=Vec::new();v_v_8.extend(c.items(c.load("m_steelseries_rival_100",super::m_steelseries_rival_100::init,"RIVAL100_POLLING_RATES")?)?);v_v_8}));
}
Ok(U)
}
// SteelSeriesRival100HidClient_getDpiOptions @ 55
fn v_SteelSeriesRival100HidClient_getDpiOptions_9(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.call(c.load("m_steelseries_rival_100",super::m_steelseries_rival_100::init,"steelseriesRival100DpiOptions")?,U,&[])?);
}
Ok(U)
}
// SteelSeriesRival100HidClient_open @ 56
fn v_SteelSeriesRival100HidClient_open_10(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

if c.truth(B(!c.truth(c.get(c.get(this,S("device"))?,S("opened"))?))){let _=c.wait(c.method(c.get(this,S("device"))?,S("open"),&[])?)?;}
if c.truth(B(!c.truth(c.get(this,S("listenerAttached"))?))){{

let _=c.method(c.get(this,S("device"))?,S("addEventListener"),&[S("inputreport"),c.get(this,S("onInputReport"))?])?;
let _={let obj=this;let key=S("listenerAttached");c.set(obj,key,B(true))?};
}}
}
Ok(U)
}
// SteelSeriesRival100HidClient_close @ 64
fn v_SteelSeriesRival100HidClient_close_11(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

if c.truth(c.get(this,S("listenerAttached"))?){{

let _=c.method(c.get(this,S("device"))?,S("removeEventListener"),&[S("inputreport"),c.get(this,S("onInputReport"))?])?;
let _={let obj=this;let key=S("listenerAttached");c.set(obj,key,B(false))?};
}}
if c.truth(c.get(c.get(this,S("device"))?,S("opened"))?){let _=c.wait(c.method(c.get(this,S("device"))?,S("close"),&[])?)?;}
}
Ok(U)
}
// callback @ 73
fn v_callback_13(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_firmware_14=Cell::new(U);
let v_product_15=Cell::new(U);
let v_name_16=Cell::new(U);
let _=c.wait(c.method(this,S("open"),&[])?)?;
store(&v_firmware_14,c.wait(c.method(this,S("probeFirmware"),&[])?)?);
store(&v_product_15,c.method(c.load("m_steelseries_devices",super::m_steelseries_devices::init,"STEELSERIES_PRODUCTS")?,S("get"),&[c.get(c.get(this,S("device"))?,S("productId"))?])?);
store(&v_name_16,{let left='v_opt_17: {{let recv=c.get(c.get(this,S("device"))?,S("productName"))?;if recv.nil(){break 'v_opt_17 U;}c.method(recv,S("trim"),&[])?}};if !c.truth(left){c.concat(&[S("SteelSeries "),{let left='v_opt_18: {c.get({let optional=v_product_15.get();if optional.nil(){break 'v_opt_18 U;}optional},S("model"))?};if left.nil(){S("Rival 100")}else{left}},S("")])}else{left}});
return Ok(c.obj(&[(S("brand"),S("SteelSeries")),
(S("name"),v_name_16.get()),
(S("ui"),c.literal("{\"family\":\"steelseries-rival-100\",\"settingsReady\":true,\"valuesVerified\":false,\"hideUnsupportedPollingRates\":true,\"hideProcessingCard\":true,\"pollingNote\":\"The Rival 100 cannot report its current DPI or polling rate; values shown are the last written by this app, or assumed defaults.\",\"defaultDisplayName\":\"SteelSeries Rival 100\"}")?),
(S("batteryPercent"),Null),
(S("batteryState"),S("Unknown")),
(S("dpi"),{let left=c.get(c.get(this,S("lastWritten"))?,S("dpi"))?;if left.nil(){c.load("m_drivers_steelseries_rival_100_hid",super::m_drivers_steelseries_rival_100_hid::init,"DEFAULT_DPI")?}else{left}}),
(S("pollingRateHz"),{let left=c.get(c.get(this,S("lastWritten"))?,S("pollingRateHz"))?;if left.nil(){c.load("m_drivers_steelseries_rival_100_hid",super::m_drivers_steelseries_rival_100_hid::init,"DEFAULT_POLLING_HZ")?}else{left}}),
(S("supportedPollingRates"),c.get(this,S("supportedPollingRates"))?),
(S("activeProfile"),Null),
(S("connectionType"),S("Wired")),
(S("liftOffDistance"),Null),
(S("firmware"),c.list(&[c.get(v_firmware_14.get(),S("display"))?]))]));
}
Ok(U)
}
// SteelSeriesRival100HidClient_readStatus @ 72
fn v_SteelSeriesRival100HidClient_readStatus_12(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.wait(c.method(this,S("run"),&[c.func(v_callback_13,true,Some(this),&[])])?)?);
}
Ok(U)
}
// SteelSeriesRival100HidClient_setDpi @ 103
fn v_SteelSeriesRival100HidClient_setDpi_19(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_dpi_20=Cell::new(U);
store(&v_dpi_20,arg(args,0));
{

let _=c.wait(c.method(this,S("commit"),&[c.call(c.load("m_steelseries_rival_100",super::m_steelseries_rival_100::init,"steelseriesRival100EncodeSensitivity1")?,U,&[v_dpi_20.get()])?])?)?;
let _={let obj=c.get(this,S("lastWritten"))?;let key=S("dpi");c.set(obj,key,v_dpi_20.get())?};
return Ok(v_dpi_20.get());
}
Ok(U)
}
// SteelSeriesRival100HidClient_setDpiPreset2 @ 109
fn v_SteelSeriesRival100HidClient_setDpiPreset2_21(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_dpi_22=Cell::new(U);
store(&v_dpi_22,arg(args,0));
{

let _=c.wait(c.method(this,S("commit"),&[c.call(c.load("m_steelseries_rival_100",super::m_steelseries_rival_100::init,"steelseriesRival100EncodeSensitivity2")?,U,&[v_dpi_22.get()])?])?)?;
return Ok(v_dpi_22.get());
}
Ok(U)
}
// SteelSeriesRival100HidClient_setPollingRate @ 113
fn v_SteelSeriesRival100HidClient_setPollingRate_23(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_pollingRateHz_24=Cell::new(U);
store(&v_pollingRateHz_24,arg(args,0));
{

let _=c.wait(c.method(this,S("commit"),&[c.call(c.load("m_steelseries_rival_100",super::m_steelseries_rival_100::init,"steelseriesRival100EncodePollingRate")?,U,&[v_pollingRateHz_24.get()])?])?)?;
let _={let obj=c.get(this,S("lastWritten"))?;let key=S("pollingRateHz");c.set(obj,key,v_pollingRateHz_24.get())?};
return Ok(v_pollingRateHz_24.get());
}
Ok(U)
}
// SteelSeriesRival100HidClient_setLedColor @ 118
fn v_SteelSeriesRival100HidClient_setLedColor_25(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_r_26=Cell::new(U);
let v_g_27=Cell::new(U);
let v_b_28=Cell::new(U);
store(&v_r_26,arg(args,0));
store(&v_g_27,arg(args,1));
store(&v_b_28,arg(args,2));
{

let _=c.wait(c.method(this,S("commit"),&[c.call(c.load("m_steelseries_rival_100",super::m_steelseries_rival_100::init,"steelseriesRival100EncodeLedColor")?,U,&[v_r_26.get(),v_g_27.get(),v_b_28.get()])?])?)?;
}
Ok(U)
}
// SteelSeriesRival100HidClient_setLightEffect @ 121
fn v_SteelSeriesRival100HidClient_setLightEffect_29(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_effect_30=Cell::new(U);
store(&v_effect_30,arg(args,0));
{

let _=c.wait(c.method(this,S("commit"),&[c.call(c.load("m_steelseries_rival_100",super::m_steelseries_rival_100::init,"steelseriesRival100EncodeLightEffect")?,U,&[v_effect_30.get()])?])?)?;
}
Ok(U)
}
// callback @ 128
fn v_callback_35(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_isPcBang_34=caps[0];
let v_report_33=caps[1];


{

let _=c.wait(c.method(this,S("open"),&[])?)?;
if c.truth(c.val(v_isPcBang_34)){{

let _=c.wait(c.method(this,S("write"),&[c.new_(c.global("Uint8Array"),&[c.load("m_steelseries_rival_100",super::m_steelseries_rival_100::init,"RIVAL100_PC_BANG_BUTTON6_PREFIX")?])?])?)?;
let _=c.wait(c.method(this,S("delay"),&[c.load("m_drivers_steelseries_rival_100_hid",super::m_drivers_steelseries_rival_100_hid::init,"COMMAND_DELAY_MS")?])?)?;
}}
let _=c.wait(c.method(this,S("write"),&[c.val(v_report_33)])?)?;
let _=c.wait(c.method(this,S("delay"),&[c.load("m_drivers_steelseries_rival_100_hid",super::m_drivers_steelseries_rival_100_hid::init,"COMMAND_DELAY_MS")?])?)?;
let _=c.wait(c.method(this,S("write"),&[c.call(c.load("m_steelseries_rival_100",super::m_steelseries_rival_100::init,"steelseriesRival100SaveCommand")?,U,&[])?])?)?;
}
Ok(U)
}
// SteelSeriesRival100HidClient_setButton6Mode @ 125
fn v_SteelSeriesRival100HidClient_setButton6Mode_31(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_mode_32=Cell::new(U);
store(&v_mode_32,arg(args,0));
{
let v_report_33=c.slot(U);
let v_isPcBang_34=c.slot(U);
c.assign(v_report_33,c.call(c.load("m_steelseries_rival_100",super::m_steelseries_rival_100::init,"steelseriesRival100EncodeButton6Mode")?,U,&[v_mode_32.get()])?);
c.assign(v_isPcBang_34,B(c.eq(c.get(c.get(this,S("device"))?,S("productId"))?,c.load("m_drivers_steelseries_rival_100_hid",super::m_drivers_steelseries_rival_100_hid::init,"PC_BANG_PRODUCT_ID")?)));
let _=c.wait(c.method(this,S("run"),&[c.func(v_callback_35,true,Some(this),&[v_isPcBang_34,v_report_33])])?)?;
}
Ok(U)
}
// callback @ 140
fn v_callback_38(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_report_37=caps[0];


{

let _=c.wait(c.method(this,S("open"),&[])?)?;
let _=c.wait(c.method(this,S("write"),&[c.val(v_report_37)])?)?;
let _=c.wait(c.method(this,S("delay"),&[c.load("m_drivers_steelseries_rival_100_hid",super::m_drivers_steelseries_rival_100_hid::init,"COMMAND_DELAY_MS")?])?)?;
let _=c.wait(c.method(this,S("write"),&[c.call(c.load("m_steelseries_rival_100",super::m_steelseries_rival_100::init,"steelseriesRival100SaveCommand")?,U,&[])?])?)?;
}
Ok(U)
}
// SteelSeriesRival100HidClient_commit @ 139
fn v_SteelSeriesRival100HidClient_commit_36(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_report_37=c.slot(U);
c.assign(v_report_37,arg(args,0));
{

let _=c.wait(c.method(this,S("run"),&[c.func(v_callback_38,true,Some(this),&[v_report_37])])?)?;
}
Ok(U)
}
// callback @ 154
fn v_callback_46(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_timer_44=caps[0];
let v_finish_45=caps[1];
let v_resolve_43=caps[2];
let v_payload_47=Cell::new(U);
store(&v_payload_47,arg(args,0));
{

let _=c.call(c.global("clearTimeout"),U,&[c.val(v_timer_44)])?;
let _=c.method(c.get(this,S("inputWaiters"))?,S("delete"),&[c.val(v_finish_45)])?;
let _=c.call(c.val(v_resolve_43),U,&[v_payload_47.get()])?;
}
Ok(U)
}
// callback @ 159
fn v_callback_48(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_finish_45=caps[0];


Ok(c.call(c.val(v_finish_45),U,&[Null])?)
}
// callback @ 152
fn v_callback_42(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_resolve_43=c.slot(U);
c.assign(v_resolve_43,arg(args,0));
{
let v_timer_44=c.slot(U);
let v_finish_45=c.slot(U);
c.assign(v_timer_44,U);
c.assign(v_finish_45,c.func(v_callback_46,false,Some(this),&[v_timer_44,v_finish_45,v_resolve_43]));
let _={c.assign(v_timer_44,c.call(c.global("setTimeout"),U,&[c.func(v_callback_48,false,Some(this),&[v_finish_45]),c.load("m_drivers_steelseries_rival_100_hid",super::m_drivers_steelseries_rival_100_hid::init,"RESPONSE_TIMEOUT_MS")?])?)};
let _=c.method(c.get(this,S("inputWaiters"))?,S("add"),&[c.val(v_finish_45)])?;
}
Ok(U)
}
// SteelSeriesRival100HidClient_probeFirmware @ 151
fn v_SteelSeriesRival100HidClient_probeFirmware_39(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_response_40=Cell::new(U);
let v_payload_41=Cell::new(U);
store(&v_response_40,c.new_(c.global("Promise"),&[c.func(v_callback_42,false,Some(this),&[])])?);
let _=c.wait(c.method(this,S("write"),&[c.call(c.load("m_steelseries_rival_100",super::m_steelseries_rival_100::init,"steelseriesRival100FirmwareQuery")?,U,&[])?])?)?;
store(&v_payload_41,c.wait(v_response_40.get())?);
if c.truth(B(!c.truth(v_payload_41.get()))){{

return Err(c.new_(c.global("Error"),&[S("The Rival 100 did not answer the firmware query on this interface. Add the device again and choose another entry.")])?);
}}
return Ok(c.call(c.load("m_steelseries_rival_100",super::m_steelseries_rival_100::init,"steelseriesRival100DecodeFirmware")?,U,&[v_payload_41.get()])?);
}
Ok(U)
}
// SteelSeriesRival100HidClient_write @ 169
fn v_SteelSeriesRival100HidClient_write_49(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_payload_50=Cell::new(U);
store(&v_payload_50,arg(args,0));
{

let _=c.wait(c.method(c.get(this,S("device"))?,S("sendReport"),&[c.load("m_steelseries_rival_100",super::m_steelseries_rival_100::init,"RIVAL100_REPORT_ID")?,c.get(v_payload_50.get(),S("buffer"))?])?)?;
}
Ok(U)
}
// callback @ 173
fn v_callback_53(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_milliseconds_52=caps[0];
let v_resolve_54=Cell::new(U);
store(&v_resolve_54,arg(args,0));
Ok(c.call(c.global("setTimeout"),U,&[v_resolve_54.get(),c.val(v_milliseconds_52)])?)
}
// SteelSeriesRival100HidClient_delay @ 172
fn v_SteelSeriesRival100HidClient_delay_51(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_milliseconds_52=c.slot(U);
c.assign(v_milliseconds_52,arg(args,0));
{

return Ok(c.new_(c.global("Promise"),&[c.func(v_callback_53,false,Some(this),&[v_milliseconds_52])])?);
}
Ok(U)
}
// callback @ 177
fn v_callback_58(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(U)
}
// callback @ 177
fn v_callback_59(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(U)
}
// SteelSeriesRival100HidClient_run @ 175
fn v_SteelSeriesRival100HidClient_run_55(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_operation_56=Cell::new(U);
store(&v_operation_56,arg(args,0));
{
let v_result_57=Cell::new(U);
store(&v_result_57,c.method(c.get(this,S("queue"))?,S("then"),&[v_operation_56.get(),v_operation_56.get()])?);
let _={let obj=this;let key=S("queue");c.set(obj,key,c.method(v_result_57.get(),S("then"),&[c.func(v_callback_58,false,Some(this),&[]),c.func(v_callback_59,false,Some(this),&[])])?)?};
return Ok(c.wait(v_result_57.get())?);
}
Ok(U)
}
// callback @ 40
fn v_callback_61(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_event_62=Cell::new(U);
store(&v_event_62,arg(args,0));
{
let v_payload_63=Cell::new(U);
store(&v_payload_63,c.new_(c.global("Uint8Array"),&[c.method(c.get(c.get(v_event_62.get(),S("data"))?,S("buffer"))?,S("slice"),&[c.get(c.get(v_event_62.get(),S("data"))?,S("byteOffset"))?,c.add(c.get(c.get(v_event_62.get(),S("data"))?,S("byteOffset"))?,c.get(c.get(v_event_62.get(),S("data"))?,S("byteLength"))?)])?])?);
{'v_loop_64: for elem in c.items(c.list(&{let mut v_v_66=Vec::new();v_v_66.extend(c.items(c.get(this,S("inputWaiters"))?)?);v_v_66}))?{c.step()?;let v_finish_65=Cell::new(U);store(&v_finish_65,elem);'v_loop_64_next: {let _=c.call(v_finish_65.get(),U,&[v_payload_63.get()])?;}}}
}
Ok(U)
}
// SteelSeriesRival100HidClient_fields @ 0
fn v_SteelSeriesRival100HidClient_fields_60(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

let _={let obj=this;let key=S("device");c.set(obj,key,U)?};
let _={let obj=this;let key=S("queue");c.set(obj,key,c.method(c.global("Promise"),S("resolve"),&[])?)?};
let _={let obj=this;let key=S("listenerAttached");c.set(obj,key,B(false))?};
let _={let obj=this;let key=S("inputWaiters");c.set(obj,key,c.new_(c.global("Set"),&[])?)?};
let _={let obj=this;let key=S("lastWritten");c.set(obj,key,c.obj(&[(S("dpi"),Null),
(S("pollingRateHz"),Null)]))?};
let _={let obj=this;let key=S("onInputReport");c.set(obj,key,c.func(v_callback_61,false,Some(this),&[]))?};
}
Ok(U)
}
