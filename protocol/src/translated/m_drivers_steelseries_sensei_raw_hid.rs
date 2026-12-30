// Native Rust port of @openmouse/protocol 0.92.0. AGPL-3.0-or-later. See tools/translate.mjs.
// drivers/steelseries/sensei-raw-hid.js
use crate::*;
pub(super) fn init(c:&Ctx)->R{
let this=U;
c.define("m_drivers_steelseries_sensei_raw_hid","COMMAND_DELAY_MS",D(50.0));
c.define("m_drivers_steelseries_sensei_raw_hid","RESPONSE_TIMEOUT_MS",D(500.0));
c.define("m_drivers_steelseries_sensei_raw_hid","DEFAULT_POLLING_HZ",D(1000.0));
c.define("m_drivers_steelseries_sensei_raw_hid","SteelSeriesSenseiRawHidClient",{let class=c.class("SteelSeriesSenseiRawHidClient",U,c.func(v_SteelSeriesSenseiRawHidClient_fields_65,false,None,&[]),c.func(v_SteelSeriesSenseiRawHidClient_constructor_1,false,None,&[]),&[(true,false,"isSupported",c.func(v_SteelSeriesSenseiRawHidClient_isSupported_3,false,None,&[])),
(false,true,"pollIntervalMs",c.func(v_SteelSeriesSenseiRawHidClient_pollIntervalMs_6,false,None,&[])),
(false,true,"supportedPollingRates",c.func(v_SteelSeriesSenseiRawHidClient_supportedPollingRates_7,false,None,&[])),
(false,false,"getDpiOptions",c.func(v_SteelSeriesSenseiRawHidClient_getDpiOptions_9,false,None,&[])),
(false,false,"open",c.func(v_SteelSeriesSenseiRawHidClient_open_10,true,None,&[])),
(false,false,"close",c.func(v_SteelSeriesSenseiRawHidClient_close_11,true,None,&[])),
(false,false,"readStatus",c.func(v_SteelSeriesSenseiRawHidClient_readStatus_12,true,None,&[])),
(false,false,"setDpi",c.func(v_SteelSeriesSenseiRawHidClient_setDpi_20,true,None,&[])),
(false,false,"setDpiPreset2",c.func(v_SteelSeriesSenseiRawHidClient_setDpiPreset2_24,true,None,&[])),
(false,false,"setPollingRate",c.func(v_SteelSeriesSenseiRawHidClient_setPollingRate_26,true,None,&[])),
(false,false,"setLedBrightness",c.func(v_SteelSeriesSenseiRawHidClient_setLedBrightness_28,true,None,&[])),
(false,false,"setLedEffect",c.func(v_SteelSeriesSenseiRawHidClient_setLedEffect_30,true,None,&[])),
(false,false,"setButtonsMapping",c.func(v_SteelSeriesSenseiRawHidClient_setButtonsMapping_32,true,None,&[])),
(false,false,"dpiForPreset",c.func(v_SteelSeriesSenseiRawHidClient_dpiForPreset_34,false,None,&[])),
(false,false,"commit",c.func(v_SteelSeriesSenseiRawHidClient_commit_36,true,None,&[])),
(false,false,"probeFirmware",c.func(v_SteelSeriesSenseiRawHidClient_probeFirmware_39,true,None,&[])),
(false,false,"readActivePreset",c.func(v_SteelSeriesSenseiRawHidClient_readActivePreset_41,true,None,&[])),
(false,false,"awaitResponse",c.func(v_SteelSeriesSenseiRawHidClient_awaitResponse_44,true,None,&[])),
(false,false,"write",c.func(v_SteelSeriesSenseiRawHidClient_write_54,true,None,&[])),
(false,false,"delay",c.func(v_SteelSeriesSenseiRawHidClient_delay_56,false,None,&[])),
(false,false,"run",c.func(v_SteelSeriesSenseiRawHidClient_run_60,true,None,&[]))]);class});
Ok(U)
}
// SteelSeriesSenseiRawHidClient_constructor @ 43
fn v_SteelSeriesSenseiRawHidClient_constructor_1(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_2=Cell::new(U);
store(&v_device_2,arg(args,0));
{

let _={let obj=this;let key=S("device");c.set(obj,key,v_device_2.get())?};
}
Ok(U)
}
// SteelSeriesSenseiRawHidClient_isSupported @ 46
fn v_SteelSeriesSenseiRawHidClient_isSupported_3(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_4=Cell::new(U);
store(&v_device_4,arg(args,0));
{

if c.truth(B(!c.eq(c.get(v_device_4.get(),S("vendorId"))?,c.load("m_steelseries_devices",super::m_steelseries_devices::init,"STEELSERIES_VENDOR_ID")?))){return Ok(B(false));}
return Ok(B(c.eq('v_opt_5: {c.get({let optional=c.method(c.load("m_steelseries_devices",super::m_steelseries_devices::init,"STEELSERIES_PRODUCTS")?,S("get"),&[c.get(v_device_4.get(),S("productId"))?])?;if optional.nil(){break 'v_opt_5 U;}optional},S("family"))?},S("sensei-raw"))));
}
Ok(U)
}
// SteelSeriesSenseiRawHidClient_pollIntervalMs @ 51
fn v_SteelSeriesSenseiRawHidClient_pollIntervalMs_6(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(D(30000.0));
}
Ok(U)
}
// SteelSeriesSenseiRawHidClient_supportedPollingRates @ 52
fn v_SteelSeriesSenseiRawHidClient_supportedPollingRates_7(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.list(&{let mut v_v_8=Vec::new();v_v_8.extend(c.items(c.load("m_steelseries_sensei_raw",super::m_steelseries_sensei_raw::init,"SENSEI_RAW_POLLING_RATES")?)?);v_v_8}));
}
Ok(U)
}
// SteelSeriesSenseiRawHidClient_getDpiOptions @ 53
fn v_SteelSeriesSenseiRawHidClient_getDpiOptions_9(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.call(c.load("m_steelseries_sensei_raw",super::m_steelseries_sensei_raw::init,"steelseriesSenseiRawDpiOptions")?,U,&[])?);
}
Ok(U)
}
// SteelSeriesSenseiRawHidClient_open @ 54
fn v_SteelSeriesSenseiRawHidClient_open_10(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

if c.truth(B(!c.truth(c.get(c.get(this,S("device"))?,S("opened"))?))){let _=c.wait(c.method(c.get(this,S("device"))?,S("open"),&[])?)?;}
if c.truth(B(!c.truth(c.get(this,S("listenerAttached"))?))){{

let _=c.method(c.get(this,S("device"))?,S("addEventListener"),&[S("inputreport"),c.get(this,S("onInputReport"))?])?;
let _={let obj=this;let key=S("listenerAttached");c.set(obj,key,B(true))?};
}}
}
Ok(U)
}
// SteelSeriesSenseiRawHidClient_close @ 62
fn v_SteelSeriesSenseiRawHidClient_close_11(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

if c.truth(c.get(this,S("listenerAttached"))?){{

let _=c.method(c.get(this,S("device"))?,S("removeEventListener"),&[S("inputreport"),c.get(this,S("onInputReport"))?])?;
let _={let obj=this;let key=S("listenerAttached");c.set(obj,key,B(false))?};
}}
if c.truth(c.get(c.get(this,S("device"))?,S("opened"))?){let _=c.wait(c.method(c.get(this,S("device"))?,S("close"),&[])?)?;}
}
Ok(U)
}
// callback @ 71
fn v_callback_13(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_firmware_14=Cell::new(U);
let v_activePreset_15=Cell::new(U);
let v_product_16=Cell::new(U);
let v_name_17=Cell::new(U);
let _=c.wait(c.method(this,S("open"),&[])?)?;
store(&v_firmware_14,c.wait(c.method(this,S("probeFirmware"),&[])?)?);
store(&v_activePreset_15,c.wait(c.method(this,S("readActivePreset"),&[])?)?);
store(&v_product_16,c.method(c.load("m_steelseries_devices",super::m_steelseries_devices::init,"STEELSERIES_PRODUCTS")?,S("get"),&[c.get(c.get(this,S("device"))?,S("productId"))?])?);
store(&v_name_17,{let left='v_opt_18: {{let recv=c.get(c.get(this,S("device"))?,S("productName"))?;if recv.nil(){break 'v_opt_18 U;}c.method(recv,S("trim"),&[])?}};if !c.truth(left){c.concat(&[S("SteelSeries "),{let left='v_opt_19: {c.get({let optional=v_product_16.get();if optional.nil(){break 'v_opt_19 U;}optional},S("model"))?};if left.nil(){S("Sensei [RAW]")}else{left}},S("")])}else{left}});
return Ok(c.obj(&[(S("brand"),S("SteelSeries")),
(S("name"),v_name_17.get()),
(S("ui"),c.obj(&[(S("family"),S("steelseries-sensei-raw")),
(S("settingsReady"),B(true)),
(S("valuesVerified"),B(false)),
(S("hideUnsupportedPollingRates"),B(true)),
(S("hideProcessingCard"),B(true)),
(S("pollingNote"),c.concat(&[S("The Sensei [RAW] cannot report the DPI of a preset this app has not written; the value shown is the last written by this app for the active preset ("),v_activePreset_15.get(),S("), or that preset's assumed default.")])),
(S("defaultDisplayName"),S("SteelSeries Sensei [RAW]"))])),
(S("batteryPercent"),Null),
(S("batteryState"),S("Unknown")),
(S("dpi"),c.method(this,S("dpiForPreset"),&[v_activePreset_15.get()])?),
(S("pollingRateHz"),{let left=c.get(this,S("pollingRateHz"))?;if left.nil(){c.load("m_drivers_steelseries_sensei_raw_hid",super::m_drivers_steelseries_sensei_raw_hid::init,"DEFAULT_POLLING_HZ")?}else{left}}),
(S("supportedPollingRates"),c.get(this,S("supportedPollingRates"))?),
(S("activeProfile"),Null),
(S("connectionType"),S("Wired")),
(S("liftOffDistance"),Null),
(S("firmware"),c.list(&[c.get(v_firmware_14.get(),S("display"))?]))]));
}
Ok(U)
}
// SteelSeriesSenseiRawHidClient_readStatus @ 70
fn v_SteelSeriesSenseiRawHidClient_readStatus_12(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.wait(c.method(this,S("run"),&[c.func(v_callback_13,true,Some(this),&[])])?)?);
}
Ok(U)
}
// callback @ 108
fn v_callback_22(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_dpi_21=caps[0];


{
let v_preset_23=Cell::new(U);
let _=c.wait(c.method(this,S("open"),&[])?)?;
store(&v_preset_23,c.wait(c.method(this,S("readActivePreset"),&[])?)?);
let _=c.wait(c.method(this,S("write"),&[{if c.truth(B(c.eq(v_preset_23.get(),D(2.0)))){c.call(c.load("m_steelseries_sensei_raw",super::m_steelseries_sensei_raw::init,"steelseriesSenseiRawEncodeSensitivity2")?,U,&[c.val(v_dpi_21)])?}else{c.call(c.load("m_steelseries_sensei_raw",super::m_steelseries_sensei_raw::init,"steelseriesSenseiRawEncodeSensitivity1")?,U,&[c.val(v_dpi_21)])?}}])?)?;
let _=c.wait(c.method(this,S("delay"),&[c.load("m_drivers_steelseries_sensei_raw_hid",super::m_drivers_steelseries_sensei_raw_hid::init,"COMMAND_DELAY_MS")?])?)?;
let _=c.wait(c.method(this,S("write"),&[c.call(c.load("m_steelseries_sensei_raw",super::m_steelseries_sensei_raw::init,"steelseriesSenseiRawSaveCommand")?,U,&[])?])?)?;
let _={let obj=c.get(this,S("presetDpi"))?;let key=v_preset_23.get();c.set(obj,key,c.val(v_dpi_21))?};
}
Ok(U)
}
// SteelSeriesSenseiRawHidClient_setDpi @ 107
fn v_SteelSeriesSenseiRawHidClient_setDpi_20(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_dpi_21=c.slot(U);
c.assign(v_dpi_21,arg(args,0));
{

let _=c.wait(c.method(this,S("run"),&[c.func(v_callback_22,true,Some(this),&[v_dpi_21])])?)?;
return Ok(c.val(v_dpi_21));
}
Ok(U)
}
// SteelSeriesSenseiRawHidClient_setDpiPreset2 @ 119
fn v_SteelSeriesSenseiRawHidClient_setDpiPreset2_24(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_dpi_25=Cell::new(U);
store(&v_dpi_25,arg(args,0));
{

let _=c.wait(c.method(this,S("commit"),&[c.call(c.load("m_steelseries_sensei_raw",super::m_steelseries_sensei_raw::init,"steelseriesSenseiRawEncodeSensitivity2")?,U,&[v_dpi_25.get()])?])?)?;
let _={let obj=c.get(this,S("presetDpi"))?;let key=D(2.0);c.set(obj,key,v_dpi_25.get())?};
return Ok(v_dpi_25.get());
}
Ok(U)
}
// SteelSeriesSenseiRawHidClient_setPollingRate @ 124
fn v_SteelSeriesSenseiRawHidClient_setPollingRate_26(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_pollingRateHz_27=Cell::new(U);
store(&v_pollingRateHz_27,arg(args,0));
{

let _=c.wait(c.method(this,S("commit"),&[c.call(c.load("m_steelseries_sensei_raw",super::m_steelseries_sensei_raw::init,"steelseriesSenseiRawEncodePollingRate")?,U,&[v_pollingRateHz_27.get()])?])?)?;
let _={let obj=this;let key=S("pollingRateHz");c.set(obj,key,v_pollingRateHz_27.get())?};
return Ok(v_pollingRateHz_27.get());
}
Ok(U)
}
// SteelSeriesSenseiRawHidClient_setLedBrightness @ 129
fn v_SteelSeriesSenseiRawHidClient_setLedBrightness_28(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_brightness_29=Cell::new(U);
store(&v_brightness_29,arg(args,0));
{

let _=c.wait(c.method(this,S("commit"),&[c.call(c.load("m_steelseries_sensei_raw",super::m_steelseries_sensei_raw::init,"steelseriesSenseiRawEncodeLedBrightness")?,U,&[v_brightness_29.get()])?])?)?;
}
Ok(U)
}
// SteelSeriesSenseiRawHidClient_setLedEffect @ 132
fn v_SteelSeriesSenseiRawHidClient_setLedEffect_30(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_effect_31=Cell::new(U);
store(&v_effect_31,arg(args,0));
{

let _=c.wait(c.method(this,S("commit"),&[c.call(c.load("m_steelseries_sensei_raw",super::m_steelseries_sensei_raw::init,"steelseriesSenseiRawEncodeLedEffect")?,U,&[v_effect_31.get()])?])?)?;
}
Ok(U)
}
// SteelSeriesSenseiRawHidClient_setButtonsMapping @ 135
fn v_SteelSeriesSenseiRawHidClient_setButtonsMapping_32(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_mapping_33=Cell::new(U);
store(&v_mapping_33,arg(args,0));
{

let _=c.wait(c.method(this,S("commit"),&[c.call(c.load("m_steelseries_sensei_raw",super::m_steelseries_sensei_raw::init,"steelseriesSenseiRawEncodeButtonsMapping")?,U,&[v_mapping_33.get()])?])?)?;
}
Ok(U)
}
// SteelSeriesSenseiRawHidClient_dpiForPreset @ 139
fn v_SteelSeriesSenseiRawHidClient_dpiForPreset_34(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_preset_35=Cell::new(U);
store(&v_preset_35,arg(args,0));
{

return Ok({let left=c.get(c.get(this,S("presetDpi"))?,v_preset_35.get())?;if left.nil(){{if c.truth(B(c.eq(v_preset_35.get(),D(2.0)))){c.load("m_steelseries_sensei_raw",super::m_steelseries_sensei_raw::init,"SENSEI_RAW_DEFAULT_DPI_PRESET_2")?}else{c.load("m_steelseries_sensei_raw",super::m_steelseries_sensei_raw::init,"SENSEI_RAW_DEFAULT_DPI_PRESET_1")?}}}else{left}});
}
Ok(U)
}
// callback @ 143
fn v_callback_38(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_report_37=caps[0];


{

let _=c.wait(c.method(this,S("open"),&[])?)?;
let _=c.wait(c.method(this,S("write"),&[c.val(v_report_37)])?)?;
let _=c.wait(c.method(this,S("delay"),&[c.load("m_drivers_steelseries_sensei_raw_hid",super::m_drivers_steelseries_sensei_raw_hid::init,"COMMAND_DELAY_MS")?])?)?;
let _=c.wait(c.method(this,S("write"),&[c.call(c.load("m_steelseries_sensei_raw",super::m_steelseries_sensei_raw::init,"steelseriesSenseiRawSaveCommand")?,U,&[])?])?)?;
}
Ok(U)
}
// SteelSeriesSenseiRawHidClient_commit @ 142
fn v_SteelSeriesSenseiRawHidClient_commit_36(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_report_37=c.slot(U);
c.assign(v_report_37,arg(args,0));
{

let _=c.wait(c.method(this,S("run"),&[c.func(v_callback_38,true,Some(this),&[v_report_37])])?)?;
}
Ok(U)
}
// SteelSeriesSenseiRawHidClient_probeFirmware @ 154
fn v_SteelSeriesSenseiRawHidClient_probeFirmware_39(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_payload_40=Cell::new(U);
store(&v_payload_40,c.wait(c.method(this,S("awaitResponse"),&[c.call(c.load("m_steelseries_sensei_raw",super::m_steelseries_sensei_raw::init,"steelseriesSenseiRawFirmwareQuery")?,U,&[])?])?)?);
if c.truth(B(!c.truth(v_payload_40.get()))){{

return Err(c.new_(c.global("Error"),&[S("The Sensei [RAW] did not answer the firmware query on this interface. Add the device again and choose another entry.")])?);
}}
return Ok(c.call(c.load("m_steelseries_sensei_raw",super::m_steelseries_sensei_raw::init,"steelseriesSenseiRawDecodeFirmware")?,U,&[v_payload_40.get()])?);
}
Ok(U)
}
// SteelSeriesSenseiRawHidClient_readActivePreset @ 165
fn v_SteelSeriesSenseiRawHidClient_readActivePreset_41(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_payload_42=Cell::new(U);
let v_level_43=Cell::new(U);
store(&v_payload_42,c.wait(c.method(this,S("awaitResponse"),&[c.call(c.load("m_steelseries_sensei_raw",super::m_steelseries_sensei_raw::init,"steelseriesSenseiRawActiveCpiQuery")?,U,&[])?])?)?);
if c.truth(B(!c.truth(v_payload_42.get()))){return Ok(D(1.0));}
store(&v_level_43,c.get(v_payload_42.get(),D(0.0))?);
return Ok({if c.truth(B(c.eq(v_level_43.get(),D(2.0)))){D(2.0)}else{D(1.0)}});
}
Ok(U)
}
// callback @ 176
fn v_callback_51(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_timer_49=caps[0];
let v_finish_50=caps[1];
let v_resolve_48=caps[2];
let v_payload_52=Cell::new(U);
store(&v_payload_52,arg(args,0));
{

let _=c.call(c.global("clearTimeout"),U,&[c.val(v_timer_49)])?;
let _=c.method(c.get(this,S("inputWaiters"))?,S("delete"),&[c.val(v_finish_50)])?;
let _=c.call(c.val(v_resolve_48),U,&[v_payload_52.get()])?;
}
Ok(U)
}
// callback @ 181
fn v_callback_53(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_finish_50=caps[0];


Ok(c.call(c.val(v_finish_50),U,&[Null])?)
}
// callback @ 174
fn v_callback_47(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_resolve_48=c.slot(U);
c.assign(v_resolve_48,arg(args,0));
{
let v_timer_49=c.slot(U);
let v_finish_50=c.slot(U);
c.assign(v_timer_49,U);
c.assign(v_finish_50,c.func(v_callback_51,false,Some(this),&[v_timer_49,v_finish_50,v_resolve_48]));
let _={c.assign(v_timer_49,c.call(c.global("setTimeout"),U,&[c.func(v_callback_53,false,Some(this),&[v_finish_50]),c.load("m_drivers_steelseries_sensei_raw_hid",super::m_drivers_steelseries_sensei_raw_hid::init,"RESPONSE_TIMEOUT_MS")?])?)};
let _=c.method(c.get(this,S("inputWaiters"))?,S("add"),&[c.val(v_finish_50)])?;
}
Ok(U)
}
// SteelSeriesSenseiRawHidClient_awaitResponse @ 173
fn v_SteelSeriesSenseiRawHidClient_awaitResponse_44(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_query_45=Cell::new(U);
store(&v_query_45,arg(args,0));
{
let v_response_46=Cell::new(U);
store(&v_response_46,c.new_(c.global("Promise"),&[c.func(v_callback_47,false,Some(this),&[])])?);
let _=c.wait(c.method(this,S("write"),&[v_query_45.get()])?)?;
return Ok(c.wait(v_response_46.get())?);
}
Ok(U)
}
// SteelSeriesSenseiRawHidClient_write @ 187
fn v_SteelSeriesSenseiRawHidClient_write_54(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_payload_55=Cell::new(U);
store(&v_payload_55,arg(args,0));
{

let _=c.wait(c.method(c.get(this,S("device"))?,S("sendReport"),&[c.load("m_steelseries_sensei_raw",super::m_steelseries_sensei_raw::init,"SENSEI_RAW_REPORT_ID")?,c.get(v_payload_55.get(),S("buffer"))?])?)?;
}
Ok(U)
}
// callback @ 191
fn v_callback_58(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_milliseconds_57=caps[0];
let v_resolve_59=Cell::new(U);
store(&v_resolve_59,arg(args,0));
Ok(c.call(c.global("setTimeout"),U,&[v_resolve_59.get(),c.val(v_milliseconds_57)])?)
}
// SteelSeriesSenseiRawHidClient_delay @ 190
fn v_SteelSeriesSenseiRawHidClient_delay_56(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_milliseconds_57=c.slot(U);
c.assign(v_milliseconds_57,arg(args,0));
{

return Ok(c.new_(c.global("Promise"),&[c.func(v_callback_58,false,Some(this),&[v_milliseconds_57])])?);
}
Ok(U)
}
// callback @ 195
fn v_callback_63(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(U)
}
// callback @ 195
fn v_callback_64(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(U)
}
// SteelSeriesSenseiRawHidClient_run @ 193
fn v_SteelSeriesSenseiRawHidClient_run_60(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_operation_61=Cell::new(U);
store(&v_operation_61,arg(args,0));
{
let v_result_62=Cell::new(U);
store(&v_result_62,c.method(c.get(this,S("queue"))?,S("then"),&[v_operation_61.get(),v_operation_61.get()])?);
let _={let obj=this;let key=S("queue");c.set(obj,key,c.method(v_result_62.get(),S("then"),&[c.func(v_callback_63,false,Some(this),&[]),c.func(v_callback_64,false,Some(this),&[])])?)?};
return Ok(c.wait(v_result_62.get())?);
}
Ok(U)
}
// callback @ 38
fn v_callback_66(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_event_67=Cell::new(U);
store(&v_event_67,arg(args,0));
{
let v_payload_68=Cell::new(U);
store(&v_payload_68,c.new_(c.global("Uint8Array"),&[c.method(c.get(c.get(v_event_67.get(),S("data"))?,S("buffer"))?,S("slice"),&[c.get(c.get(v_event_67.get(),S("data"))?,S("byteOffset"))?,c.add(c.get(c.get(v_event_67.get(),S("data"))?,S("byteOffset"))?,c.get(c.get(v_event_67.get(),S("data"))?,S("byteLength"))?)])?])?);
{'v_loop_69: for elem in c.items(c.list(&{let mut v_v_71=Vec::new();v_v_71.extend(c.items(c.get(this,S("inputWaiters"))?)?);v_v_71}))?{c.step()?;let v_finish_70=Cell::new(U);store(&v_finish_70,elem);'v_loop_69_next: {let _=c.call(v_finish_70.get(),U,&[v_payload_68.get()])?;}}}
}
Ok(U)
}
// SteelSeriesSenseiRawHidClient_fields @ 0
fn v_SteelSeriesSenseiRawHidClient_fields_65(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

let _={let obj=this;let key=S("device");c.set(obj,key,U)?};
let _={let obj=this;let key=S("queue");c.set(obj,key,c.method(c.global("Promise"),S("resolve"),&[])?)?};
let _={let obj=this;let key=S("listenerAttached");c.set(obj,key,B(false))?};
let _={let obj=this;let key=S("inputWaiters");c.set(obj,key,c.new_(c.global("Set"),&[])?)?};
let _={let obj=this;let key=S("presetDpi");c.set(obj,key,c.obj(&[(S("1"),Null),
(S("2"),Null)]))?};
let _={let obj=this;let key=S("pollingRateHz");c.set(obj,key,Null)?};
let _={let obj=this;let key=S("onInputReport");c.set(obj,key,c.func(v_callback_66,false,Some(this),&[]))?};
}
Ok(U)
}
