// Native Rust port of @openmouse/protocol 0.92.0. AGPL-3.0-or-later. See tools/translate.mjs.
// drivers/steelseries/rival-600-hid.js
use crate::*;
pub(super) fn init(c:&Ctx)->R{
let this=U;
c.define("m_drivers_steelseries_rival_600_hid","COMMAND_DELAY_MS",D(50.0));
c.define("m_drivers_steelseries_rival_600_hid","RESPONSE_TIMEOUT_MS",D(500.0));
c.define("m_drivers_steelseries_rival_600_hid","DEFAULT_DPI",D(800.0));
c.define("m_drivers_steelseries_rival_600_hid","DEFAULT_POLLING_HZ",D(1000.0));
c.define("m_drivers_steelseries_rival_600_hid","SteelSeriesRival600HidClient",{let class=c.class("SteelSeriesRival600HidClient",U,c.func(v_SteelSeriesRival600HidClient_fields_61,false,None,&[]),c.func(v_SteelSeriesRival600HidClient_constructor_1,false,None,&[]),&[(true,false,"isSupported",c.func(v_SteelSeriesRival600HidClient_isSupported_3,false,None,&[])),
(false,true,"pollIntervalMs",c.func(v_SteelSeriesRival600HidClient_pollIntervalMs_6,false,None,&[])),
(false,true,"supportedPollingRates",c.func(v_SteelSeriesRival600HidClient_supportedPollingRates_7,false,None,&[])),
(false,false,"getDpiOptions",c.func(v_SteelSeriesRival600HidClient_getDpiOptions_9,false,None,&[])),
(false,false,"open",c.func(v_SteelSeriesRival600HidClient_open_10,true,None,&[])),
(false,false,"close",c.func(v_SteelSeriesRival600HidClient_close_11,true,None,&[])),
(false,false,"readStatus",c.func(v_SteelSeriesRival600HidClient_readStatus_12,true,None,&[])),
(false,false,"setDpi",c.func(v_SteelSeriesRival600HidClient_setDpi_19,true,None,&[])),
(false,false,"setDpiPreset2",c.func(v_SteelSeriesRival600HidClient_setDpiPreset2_22,true,None,&[])),
(false,false,"setPollingRate",c.func(v_SteelSeriesRival600HidClient_setPollingRate_25,true,None,&[])),
(false,false,"setButtonsMapping",c.func(v_SteelSeriesRival600HidClient_setButtonsMapping_28,true,None,&[])),
(false,false,"setProximity",c.func(v_SteelSeriesRival600HidClient_setProximity_32,true,None,&[])),
(false,false,"commit",c.func(v_SteelSeriesRival600HidClient_commit_37,true,None,&[])),
(false,false,"probeFirmware",c.func(v_SteelSeriesRival600HidClient_probeFirmware_40,true,None,&[])),
(false,false,"write",c.func(v_SteelSeriesRival600HidClient_write_50,true,None,&[])),
(false,false,"delay",c.func(v_SteelSeriesRival600HidClient_delay_52,false,None,&[])),
(false,false,"run",c.func(v_SteelSeriesRival600HidClient_run_56,true,None,&[]))]);class});
Ok(U)
}
// SteelSeriesRival600HidClient_constructor @ 49
fn v_SteelSeriesRival600HidClient_constructor_1(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_2=Cell::new(U);
store(&v_device_2,arg(args,0));
{

let _={let obj=this;let key=S("device");c.set(obj,key,v_device_2.get())?};
}
Ok(U)
}
// SteelSeriesRival600HidClient_isSupported @ 52
fn v_SteelSeriesRival600HidClient_isSupported_3(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_4=Cell::new(U);
store(&v_device_4,arg(args,0));
{

if c.truth(B(!c.eq(c.get(v_device_4.get(),S("vendorId"))?,c.load("m_steelseries_devices",super::m_steelseries_devices::init,"STEELSERIES_VENDOR_ID")?))){return Ok(B(false));}
return Ok(B(c.eq('v_opt_5: {c.get({let optional=c.method(c.load("m_steelseries_devices",super::m_steelseries_devices::init,"STEELSERIES_PRODUCTS")?,S("get"),&[c.get(v_device_4.get(),S("productId"))?])?;if optional.nil(){break 'v_opt_5 U;}optional},S("family"))?},S("rival-600"))));
}
Ok(U)
}
// SteelSeriesRival600HidClient_pollIntervalMs @ 57
fn v_SteelSeriesRival600HidClient_pollIntervalMs_6(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(D(30000.0));
}
Ok(U)
}
// SteelSeriesRival600HidClient_supportedPollingRates @ 58
fn v_SteelSeriesRival600HidClient_supportedPollingRates_7(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.list(&{let mut v_v_8=Vec::new();v_v_8.extend(c.items(c.load("m_steelseries_rival_600",super::m_steelseries_rival_600::init,"RIVAL600_POLLING_RATES")?)?);v_v_8}));
}
Ok(U)
}
// SteelSeriesRival600HidClient_getDpiOptions @ 59
fn v_SteelSeriesRival600HidClient_getDpiOptions_9(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.call(c.load("m_steelseries_rival_600",super::m_steelseries_rival_600::init,"steelseriesRival600DpiOptions")?,U,&[])?);
}
Ok(U)
}
// SteelSeriesRival600HidClient_open @ 60
fn v_SteelSeriesRival600HidClient_open_10(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

if c.truth(B(!c.truth(c.get(c.get(this,S("device"))?,S("opened"))?))){let _=c.wait(c.method(c.get(this,S("device"))?,S("open"),&[])?)?;}
if c.truth(B(!c.truth(c.get(this,S("listenerAttached"))?))){{

let _=c.method(c.get(this,S("device"))?,S("addEventListener"),&[S("inputreport"),c.get(this,S("onInputReport"))?])?;
let _={let obj=this;let key=S("listenerAttached");c.set(obj,key,B(true))?};
}}
}
Ok(U)
}
// SteelSeriesRival600HidClient_close @ 68
fn v_SteelSeriesRival600HidClient_close_11(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

if c.truth(c.get(this,S("listenerAttached"))?){{

let _=c.method(c.get(this,S("device"))?,S("removeEventListener"),&[S("inputreport"),c.get(this,S("onInputReport"))?])?;
let _={let obj=this;let key=S("listenerAttached");c.set(obj,key,B(false))?};
}}
if c.truth(c.get(c.get(this,S("device"))?,S("opened"))?){let _=c.wait(c.method(c.get(this,S("device"))?,S("close"),&[])?)?;}
}
Ok(U)
}
// callback @ 77
fn v_callback_13(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_firmware_14=Cell::new(U);
let v_product_15=Cell::new(U);
let v_name_16=Cell::new(U);
let _=c.wait(c.method(this,S("open"),&[])?)?;
store(&v_firmware_14,c.wait(c.method(this,S("probeFirmware"),&[])?)?);
store(&v_product_15,c.method(c.load("m_steelseries_devices",super::m_steelseries_devices::init,"STEELSERIES_PRODUCTS")?,S("get"),&[c.get(c.get(this,S("device"))?,S("productId"))?])?);
store(&v_name_16,{let left='v_opt_17: {{let recv=c.get(c.get(this,S("device"))?,S("productName"))?;if recv.nil(){break 'v_opt_17 U;}c.method(recv,S("trim"),&[])?}};if !c.truth(left){c.concat(&[S("SteelSeries "),{let left='v_opt_18: {c.get({let optional=v_product_15.get();if optional.nil(){break 'v_opt_18 U;}optional},S("model"))?};if left.nil(){S("Rival 600")}else{left}},S("")])}else{left}});
return Ok(c.obj(&[(S("brand"),S("SteelSeries")),
(S("name"),v_name_16.get()),
(S("ui"),c.literal("{\"family\":\"steelseries-rival-600\",\"settingsReady\":true,\"valuesVerified\":false,\"hideUnsupportedPollingRates\":true,\"hideProcessingCard\":true,\"pollingNote\":\"The Rival 600 cannot report its current DPI or polling rate; values shown are the last written by this app, or assumed defaults.\",\"defaultDisplayName\":\"SteelSeries Rival 600\"}")?),
(S("batteryPercent"),Null),
(S("batteryState"),S("Unknown")),
(S("dpi"),{let left=c.get(c.get(this,S("lastWritten"))?,S("dpi"))?;if left.nil(){c.load("m_drivers_steelseries_rival_600_hid",super::m_drivers_steelseries_rival_600_hid::init,"DEFAULT_DPI")?}else{left}}),
(S("pollingRateHz"),{let left=c.get(c.get(this,S("lastWritten"))?,S("pollingRateHz"))?;if left.nil(){c.load("m_drivers_steelseries_rival_600_hid",super::m_drivers_steelseries_rival_600_hid::init,"DEFAULT_POLLING_HZ")?}else{left}}),
(S("supportedPollingRates"),c.get(this,S("supportedPollingRates"))?),
(S("activeProfile"),Null),
(S("connectionType"),S("Wired")),
(S("liftOffDistance"),Null),
(S("firmware"),c.list(&[c.get(v_firmware_14.get(),S("display"))?]))]));
}
Ok(U)
}
// SteelSeriesRival600HidClient_readStatus @ 76
fn v_SteelSeriesRival600HidClient_readStatus_12(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.wait(c.method(this,S("run"),&[c.func(v_callback_13,true,Some(this),&[])])?)?);
}
Ok(U)
}
// SteelSeriesRival600HidClient_setDpi @ 110
fn v_SteelSeriesRival600HidClient_setDpi_19(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_dpi_20=Cell::new(U);
store(&v_dpi_20,arg(args,0));
{
let v_report_21=Cell::new(U);
store(&v_report_21,c.call(c.load("m_steelseries_rival_600",super::m_steelseries_rival_600::init,"steelseriesRival600EncodeSensitivity1")?,U,&[v_dpi_20.get()])?);
let _=c.wait(c.method(this,S("commit"),&[v_report_21.get()])?)?;
let _={let obj=c.get(this,S("lastWritten"))?;let key=S("dpi");c.set(obj,key,v_dpi_20.get())?};
return Ok(v_dpi_20.get());
}
Ok(U)
}
// SteelSeriesRival600HidClient_setDpiPreset2 @ 117
fn v_SteelSeriesRival600HidClient_setDpiPreset2_22(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_dpi_23=Cell::new(U);
store(&v_dpi_23,arg(args,0));
{
let v_report_24=Cell::new(U);
store(&v_report_24,c.call(c.load("m_steelseries_rival_600",super::m_steelseries_rival_600::init,"steelseriesRival600EncodeSensitivity2")?,U,&[v_dpi_23.get()])?);
let _=c.wait(c.method(this,S("commit"),&[v_report_24.get()])?)?;
return Ok(v_dpi_23.get());
}
Ok(U)
}
// SteelSeriesRival600HidClient_setPollingRate @ 122
fn v_SteelSeriesRival600HidClient_setPollingRate_25(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_pollingRateHz_26=Cell::new(U);
store(&v_pollingRateHz_26,arg(args,0));
{
let v_report_27=Cell::new(U);
store(&v_report_27,c.call(c.load("m_steelseries_rival_600",super::m_steelseries_rival_600::init,"steelseriesRival600EncodePollingRate")?,U,&[v_pollingRateHz_26.get()])?);
let _=c.wait(c.method(this,S("commit"),&[v_report_27.get()])?)?;
let _={let obj=c.get(this,S("lastWritten"))?;let key=S("pollingRateHz");c.set(obj,key,v_pollingRateHz_26.get())?};
return Ok(v_pollingRateHz_26.get());
}
Ok(U)
}
// callback @ 130
fn v_callback_31(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_report_30=caps[0];


{

let _=c.wait(c.method(this,S("open"),&[])?)?;
let _=c.wait(c.method(c.get(this,S("device"))?,S("sendFeatureReport"),&[c.load("m_steelseries_rival_600",super::m_steelseries_rival_600::init,"RIVAL600_REPORT_ID")?,c.get(c.val(v_report_30),S("buffer"))?])?)?;
let _=c.wait(c.method(this,S("delay"),&[c.load("m_drivers_steelseries_rival_600_hid",super::m_drivers_steelseries_rival_600_hid::init,"COMMAND_DELAY_MS")?])?)?;
let _=c.wait(c.method(this,S("write"),&[c.call(c.load("m_steelseries_rival_600",super::m_steelseries_rival_600::init,"steelseriesRival600SaveCommand")?,U,&[])?])?)?;
}
Ok(U)
}
// SteelSeriesRival600HidClient_setButtonsMapping @ 128
fn v_SteelSeriesRival600HidClient_setButtonsMapping_28(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_mapping_29=Cell::new(U);
store(&v_mapping_29,arg(args,0));
{
let v_report_30=c.slot(U);
c.assign(v_report_30,c.call(c.load("m_steelseries_rival_600",super::m_steelseries_rival_600::init,"steelseriesRival600EncodeButtonsMapping")?,U,&[v_mapping_29.get()])?);
let _=c.wait(c.method(this,S("run"),&[c.func(v_callback_31,true,Some(this),&[v_report_30])])?)?;
}
Ok(U)
}
// SteelSeriesRival600HidClient_setProximity @ 138
fn v_SteelSeriesRival600HidClient_setProximity_32(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_enable_33=Cell::new(U);
let v_low_34=Cell::new(U);
let v_high_35=Cell::new(U);
store(&v_enable_33,arg(args,0));
store(&v_low_34,arg(args,1));
store(&v_high_35,arg(args,2));
{
let v_report_36=Cell::new(U);
store(&v_report_36,c.call(c.load("m_steelseries_rival_600",super::m_steelseries_rival_600::init,"steelseriesRival600EncodeProximity")?,U,&[v_enable_33.get(),v_low_34.get(),v_high_35.get()])?);
let _=c.wait(c.method(this,S("commit"),&[v_report_36.get()])?)?;
}
Ok(U)
}
// callback @ 143
fn v_callback_39(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_report_38=caps[0];


{

let _=c.wait(c.method(this,S("open"),&[])?)?;
let _=c.wait(c.method(this,S("write"),&[c.val(v_report_38)])?)?;
let _=c.wait(c.method(this,S("delay"),&[c.load("m_drivers_steelseries_rival_600_hid",super::m_drivers_steelseries_rival_600_hid::init,"COMMAND_DELAY_MS")?])?)?;
let _=c.wait(c.method(this,S("write"),&[c.call(c.load("m_steelseries_rival_600",super::m_steelseries_rival_600::init,"steelseriesRival600SaveCommand")?,U,&[])?])?)?;
}
Ok(U)
}
// SteelSeriesRival600HidClient_commit @ 142
fn v_SteelSeriesRival600HidClient_commit_37(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_report_38=c.slot(U);
c.assign(v_report_38,arg(args,0));
{

let _=c.wait(c.method(this,S("run"),&[c.func(v_callback_39,true,Some(this),&[v_report_38])])?)?;
}
Ok(U)
}
// callback @ 157
fn v_callback_47(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_timer_45=caps[0];
let v_finish_46=caps[1];
let v_resolve_44=caps[2];
let v_payload_48=Cell::new(U);
store(&v_payload_48,arg(args,0));
{

let _=c.call(c.global("clearTimeout"),U,&[c.val(v_timer_45)])?;
let _=c.method(c.get(this,S("inputWaiters"))?,S("delete"),&[c.val(v_finish_46)])?;
let _=c.call(c.val(v_resolve_44),U,&[v_payload_48.get()])?;
}
Ok(U)
}
// callback @ 162
fn v_callback_49(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_finish_46=caps[0];


Ok(c.call(c.val(v_finish_46),U,&[Null])?)
}
// callback @ 155
fn v_callback_43(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_resolve_44=c.slot(U);
c.assign(v_resolve_44,arg(args,0));
{
let v_timer_45=c.slot(U);
let v_finish_46=c.slot(U);
c.assign(v_timer_45,U);
c.assign(v_finish_46,c.func(v_callback_47,false,Some(this),&[v_timer_45,v_finish_46,v_resolve_44]));
let _={c.assign(v_timer_45,c.call(c.global("setTimeout"),U,&[c.func(v_callback_49,false,Some(this),&[v_finish_46]),c.load("m_drivers_steelseries_rival_600_hid",super::m_drivers_steelseries_rival_600_hid::init,"RESPONSE_TIMEOUT_MS")?])?)};
let _=c.method(c.get(this,S("inputWaiters"))?,S("add"),&[c.val(v_finish_46)])?;
}
Ok(U)
}
// SteelSeriesRival600HidClient_probeFirmware @ 154
fn v_SteelSeriesRival600HidClient_probeFirmware_40(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_response_41=Cell::new(U);
let v_payload_42=Cell::new(U);
store(&v_response_41,c.new_(c.global("Promise"),&[c.func(v_callback_43,false,Some(this),&[])])?);
let _=c.wait(c.method(this,S("write"),&[c.call(c.load("m_steelseries_rival_600",super::m_steelseries_rival_600::init,"steelseriesRival600FirmwareQuery")?,U,&[])?])?)?;
store(&v_payload_42,c.wait(v_response_41.get())?);
if c.truth(B(!c.truth(v_payload_42.get()))){{

return Err(c.new_(c.global("Error"),&[S("The Rival 600 did not answer the firmware query on this interface. Add the device again and choose another entry.")])?);
}}
return Ok(c.call(c.load("m_steelseries_rival_600",super::m_steelseries_rival_600::init,"steelseriesRival600DecodeFirmware")?,U,&[v_payload_42.get()])?);
}
Ok(U)
}
// SteelSeriesRival600HidClient_write @ 172
fn v_SteelSeriesRival600HidClient_write_50(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_payload_51=Cell::new(U);
store(&v_payload_51,arg(args,0));
{

let _=c.wait(c.method(c.get(this,S("device"))?,S("sendReport"),&[c.load("m_steelseries_rival_600",super::m_steelseries_rival_600::init,"RIVAL600_REPORT_ID")?,c.get(v_payload_51.get(),S("buffer"))?])?)?;
}
Ok(U)
}
// callback @ 176
fn v_callback_54(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_milliseconds_53=caps[0];
let v_resolve_55=Cell::new(U);
store(&v_resolve_55,arg(args,0));
Ok(c.call(c.global("setTimeout"),U,&[v_resolve_55.get(),c.val(v_milliseconds_53)])?)
}
// SteelSeriesRival600HidClient_delay @ 175
fn v_SteelSeriesRival600HidClient_delay_52(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_milliseconds_53=c.slot(U);
c.assign(v_milliseconds_53,arg(args,0));
{

return Ok(c.new_(c.global("Promise"),&[c.func(v_callback_54,false,Some(this),&[v_milliseconds_53])])?);
}
Ok(U)
}
// callback @ 180
fn v_callback_59(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(U)
}
// callback @ 180
fn v_callback_60(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(U)
}
// SteelSeriesRival600HidClient_run @ 178
fn v_SteelSeriesRival600HidClient_run_56(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_operation_57=Cell::new(U);
store(&v_operation_57,arg(args,0));
{
let v_result_58=Cell::new(U);
store(&v_result_58,c.method(c.get(this,S("queue"))?,S("then"),&[v_operation_57.get(),v_operation_57.get()])?);
let _={let obj=this;let key=S("queue");c.set(obj,key,c.method(v_result_58.get(),S("then"),&[c.func(v_callback_59,false,Some(this),&[]),c.func(v_callback_60,false,Some(this),&[])])?)?};
return Ok(c.wait(v_result_58.get())?);
}
Ok(U)
}
// callback @ 44
fn v_callback_62(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_event_63=Cell::new(U);
store(&v_event_63,arg(args,0));
{
let v_payload_64=Cell::new(U);
store(&v_payload_64,c.new_(c.global("Uint8Array"),&[c.method(c.get(c.get(v_event_63.get(),S("data"))?,S("buffer"))?,S("slice"),&[c.get(c.get(v_event_63.get(),S("data"))?,S("byteOffset"))?,c.add(c.get(c.get(v_event_63.get(),S("data"))?,S("byteOffset"))?,c.get(c.get(v_event_63.get(),S("data"))?,S("byteLength"))?)])?])?);
{'v_loop_65: for elem in c.items(c.list(&{let mut v_v_67=Vec::new();v_v_67.extend(c.items(c.get(this,S("inputWaiters"))?)?);v_v_67}))?{c.step()?;let v_finish_66=Cell::new(U);store(&v_finish_66,elem);'v_loop_65_next: {let _=c.call(v_finish_66.get(),U,&[v_payload_64.get()])?;}}}
}
Ok(U)
}
// SteelSeriesRival600HidClient_fields @ 0
fn v_SteelSeriesRival600HidClient_fields_61(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

let _={let obj=this;let key=S("device");c.set(obj,key,U)?};
let _={let obj=this;let key=S("queue");c.set(obj,key,c.method(c.global("Promise"),S("resolve"),&[])?)?};
let _={let obj=this;let key=S("listenerAttached");c.set(obj,key,B(false))?};
let _={let obj=this;let key=S("inputWaiters");c.set(obj,key,c.new_(c.global("Set"),&[])?)?};
let _={let obj=this;let key=S("lastWritten");c.set(obj,key,c.obj(&[(S("dpi"),Null),
(S("pollingRateHz"),Null)]))?};
let _={let obj=this;let key=S("onInputReport");c.set(obj,key,c.func(v_callback_62,false,Some(this),&[]))?};
}
Ok(U)
}
