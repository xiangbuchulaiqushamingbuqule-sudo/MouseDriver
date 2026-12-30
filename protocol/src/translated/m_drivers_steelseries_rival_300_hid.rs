// Native Rust port of @openmouse/protocol 0.92.0. AGPL-3.0-or-later. See tools/translate.mjs.
// drivers/steelseries/rival-300-hid.js
use crate::*;
pub(super) fn init(c:&Ctx)->R{
let this=U;
c.define("m_drivers_steelseries_rival_300_hid","COMMAND_DELAY_MS",D(50.0));
c.define("m_drivers_steelseries_rival_300_hid","RESPONSE_TIMEOUT_MS",D(500.0));
c.define("m_drivers_steelseries_rival_300_hid","DEFAULT_POLLING_HZ",D(1000.0));
c.define("m_drivers_steelseries_rival_300_hid","SteelSeriesRival300HidClient",{let class=c.class("SteelSeriesRival300HidClient",U,c.func(v_SteelSeriesRival300HidClient_fields_68,false,None,&[]),c.func(v_SteelSeriesRival300HidClient_constructor_1,false,None,&[]),&[(true,false,"isSupported",c.func(v_SteelSeriesRival300HidClient_isSupported_3,false,None,&[])),
(false,true,"pollIntervalMs",c.func(v_SteelSeriesRival300HidClient_pollIntervalMs_6,false,None,&[])),
(false,true,"supportedPollingRates",c.func(v_SteelSeriesRival300HidClient_supportedPollingRates_7,false,None,&[])),
(false,false,"getDpiOptions",c.func(v_SteelSeriesRival300HidClient_getDpiOptions_9,false,None,&[])),
(false,false,"open",c.func(v_SteelSeriesRival300HidClient_open_10,true,None,&[])),
(false,false,"close",c.func(v_SteelSeriesRival300HidClient_close_11,true,None,&[])),
(false,false,"readStatus",c.func(v_SteelSeriesRival300HidClient_readStatus_12,true,None,&[])),
(false,false,"setDpi",c.func(v_SteelSeriesRival300HidClient_setDpi_20,true,None,&[])),
(false,false,"setDpiPreset2",c.func(v_SteelSeriesRival300HidClient_setDpiPreset2_24,true,None,&[])),
(false,false,"setPollingRate",c.func(v_SteelSeriesRival300HidClient_setPollingRate_26,true,None,&[])),
(false,false,"setLedColor",c.func(v_SteelSeriesRival300HidClient_setLedColor_28,true,None,&[])),
(false,false,"setLedEffect",c.func(v_SteelSeriesRival300HidClient_setLedEffect_33,true,None,&[])),
(false,false,"setButtonsMapping",c.func(v_SteelSeriesRival300HidClient_setButtonsMapping_36,true,None,&[])),
(false,false,"commit",c.func(v_SteelSeriesRival300HidClient_commit_38,true,None,&[])),
(false,false,"dpiForPreset",c.func(v_SteelSeriesRival300HidClient_dpiForPreset_41,false,None,&[])),
(false,false,"probeFirmware",c.func(v_SteelSeriesRival300HidClient_probeFirmware_43,true,None,&[])),
(false,false,"readActivePreset",c.func(v_SteelSeriesRival300HidClient_readActivePreset_45,true,None,&[])),
(false,false,"awaitResponse",c.func(v_SteelSeriesRival300HidClient_awaitResponse_47,true,None,&[])),
(false,false,"write",c.func(v_SteelSeriesRival300HidClient_write_57,true,None,&[])),
(false,false,"delay",c.func(v_SteelSeriesRival300HidClient_delay_59,false,None,&[])),
(false,false,"run",c.func(v_SteelSeriesRival300HidClient_run_63,true,None,&[]))]);class});
Ok(U)
}
// SteelSeriesRival300HidClient_constructor @ 46
fn v_SteelSeriesRival300HidClient_constructor_1(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_2=Cell::new(U);
store(&v_device_2,arg(args,0));
{

let _={let obj=this;let key=S("device");c.set(obj,key,v_device_2.get())?};
}
Ok(U)
}
// SteelSeriesRival300HidClient_isSupported @ 49
fn v_SteelSeriesRival300HidClient_isSupported_3(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_4=Cell::new(U);
store(&v_device_4,arg(args,0));
{

if c.truth(B(!c.eq(c.get(v_device_4.get(),S("vendorId"))?,c.load("m_steelseries_devices",super::m_steelseries_devices::init,"STEELSERIES_VENDOR_ID")?))){return Ok(B(false));}
return Ok(B(c.eq('v_opt_5: {c.get({let optional=c.method(c.load("m_steelseries_devices",super::m_steelseries_devices::init,"STEELSERIES_PRODUCTS")?,S("get"),&[c.get(v_device_4.get(),S("productId"))?])?;if optional.nil(){break 'v_opt_5 U;}optional},S("family"))?},S("rival-300"))));
}
Ok(U)
}
// SteelSeriesRival300HidClient_pollIntervalMs @ 54
fn v_SteelSeriesRival300HidClient_pollIntervalMs_6(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(D(30000.0));
}
Ok(U)
}
// SteelSeriesRival300HidClient_supportedPollingRates @ 55
fn v_SteelSeriesRival300HidClient_supportedPollingRates_7(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.list(&{let mut v_v_8=Vec::new();v_v_8.extend(c.items(c.load("m_steelseries_rival_300",super::m_steelseries_rival_300::init,"RIVAL300_POLLING_RATES")?)?);v_v_8}));
}
Ok(U)
}
// SteelSeriesRival300HidClient_getDpiOptions @ 56
fn v_SteelSeriesRival300HidClient_getDpiOptions_9(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.call(c.load("m_steelseries_rival_300",super::m_steelseries_rival_300::init,"steelseriesRival300DpiOptions")?,U,&[])?);
}
Ok(U)
}
// SteelSeriesRival300HidClient_open @ 57
fn v_SteelSeriesRival300HidClient_open_10(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

if c.truth(B(!c.truth(c.get(c.get(this,S("device"))?,S("opened"))?))){let _=c.wait(c.method(c.get(this,S("device"))?,S("open"),&[])?)?;}
if c.truth(B(!c.truth(c.get(this,S("listenerAttached"))?))){{

let _=c.method(c.get(this,S("device"))?,S("addEventListener"),&[S("inputreport"),c.get(this,S("onInputReport"))?])?;
let _={let obj=this;let key=S("listenerAttached");c.set(obj,key,B(true))?};
}}
}
Ok(U)
}
// SteelSeriesRival300HidClient_close @ 65
fn v_SteelSeriesRival300HidClient_close_11(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

if c.truth(c.get(this,S("listenerAttached"))?){{

let _=c.method(c.get(this,S("device"))?,S("removeEventListener"),&[S("inputreport"),c.get(this,S("onInputReport"))?])?;
let _={let obj=this;let key=S("listenerAttached");c.set(obj,key,B(false))?};
}}
if c.truth(c.get(c.get(this,S("device"))?,S("opened"))?){let _=c.wait(c.method(c.get(this,S("device"))?,S("close"),&[])?)?;}
}
Ok(U)
}
// callback @ 74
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
store(&v_name_17,{let left='v_opt_18: {{let recv=c.get(c.get(this,S("device"))?,S("productName"))?;if recv.nil(){break 'v_opt_18 U;}c.method(recv,S("trim"),&[])?}};if !c.truth(left){c.concat(&[S("SteelSeries "),{let left='v_opt_19: {c.get({let optional=v_product_16.get();if optional.nil(){break 'v_opt_19 U;}optional},S("model"))?};if left.nil(){S("Rival 300")}else{left}},S("")])}else{left}});
return Ok(c.obj(&[(S("brand"),S("SteelSeries")),
(S("name"),v_name_17.get()),
(S("ui"),c.obj(&[(S("family"),S("steelseries-rival-300")),
(S("settingsReady"),B(true)),
(S("valuesVerified"),B(false)),
(S("hideUnsupportedPollingRates"),B(true)),
(S("hideProcessingCard"),B(true)),
(S("pollingNote"),c.concat(&[S("The Rival 300 cannot report the DPI of a preset this app has not written; the value shown is the last written by this app for the active preset ("),v_activePreset_15.get(),S("), or that preset's assumed default.")])),
(S("defaultDisplayName"),S("SteelSeries Rival 300"))])),
(S("batteryPercent"),Null),
(S("batteryState"),S("Unknown")),
(S("dpi"),c.method(this,S("dpiForPreset"),&[v_activePreset_15.get()])?),
(S("pollingRateHz"),{let left=c.get(this,S("pollingRateHz"))?;if left.nil(){c.load("m_drivers_steelseries_rival_300_hid",super::m_drivers_steelseries_rival_300_hid::init,"DEFAULT_POLLING_HZ")?}else{left}}),
(S("supportedPollingRates"),c.get(this,S("supportedPollingRates"))?),
(S("activeProfile"),Null),
(S("connectionType"),S("Wired")),
(S("liftOffDistance"),Null),
(S("firmware"),c.list(&[c.get(v_firmware_14.get(),S("display"))?]))]));
}
Ok(U)
}
// SteelSeriesRival300HidClient_readStatus @ 73
fn v_SteelSeriesRival300HidClient_readStatus_12(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.wait(c.method(this,S("run"),&[c.func(v_callback_13,true,Some(this),&[])])?)?);
}
Ok(U)
}
// callback @ 111
fn v_callback_22(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_dpi_21=caps[0];


{
let v_preset_23=Cell::new(U);
let _=c.wait(c.method(this,S("open"),&[])?)?;
store(&v_preset_23,c.wait(c.method(this,S("readActivePreset"),&[])?)?);
let _=c.wait(c.method(this,S("write"),&[{if c.truth(B(c.eq(v_preset_23.get(),D(2.0)))){c.call(c.load("m_steelseries_rival_300",super::m_steelseries_rival_300::init,"steelseriesRival300EncodeSensitivity2")?,U,&[c.val(v_dpi_21)])?}else{c.call(c.load("m_steelseries_rival_300",super::m_steelseries_rival_300::init,"steelseriesRival300EncodeSensitivity1")?,U,&[c.val(v_dpi_21)])?}}])?)?;
let _=c.wait(c.method(this,S("delay"),&[c.load("m_drivers_steelseries_rival_300_hid",super::m_drivers_steelseries_rival_300_hid::init,"COMMAND_DELAY_MS")?])?)?;
let _=c.wait(c.method(this,S("write"),&[c.call(c.load("m_steelseries_rival_300",super::m_steelseries_rival_300::init,"steelseriesRival300SaveCommand")?,U,&[])?])?)?;
let _={let obj=c.get(this,S("presetDpi"))?;let key=v_preset_23.get();c.set(obj,key,c.val(v_dpi_21))?};
}
Ok(U)
}
// SteelSeriesRival300HidClient_setDpi @ 110
fn v_SteelSeriesRival300HidClient_setDpi_20(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_dpi_21=c.slot(U);
c.assign(v_dpi_21,arg(args,0));
{

let _=c.wait(c.method(this,S("run"),&[c.func(v_callback_22,true,Some(this),&[v_dpi_21])])?)?;
return Ok(c.val(v_dpi_21));
}
Ok(U)
}
// SteelSeriesRival300HidClient_setDpiPreset2 @ 122
fn v_SteelSeriesRival300HidClient_setDpiPreset2_24(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_dpi_25=Cell::new(U);
store(&v_dpi_25,arg(args,0));
{

let _=c.wait(c.method(this,S("commit"),&[c.call(c.load("m_steelseries_rival_300",super::m_steelseries_rival_300::init,"steelseriesRival300EncodeSensitivity2")?,U,&[v_dpi_25.get()])?])?)?;
let _={let obj=c.get(this,S("presetDpi"))?;let key=D(2.0);c.set(obj,key,v_dpi_25.get())?};
return Ok(v_dpi_25.get());
}
Ok(U)
}
// SteelSeriesRival300HidClient_setPollingRate @ 127
fn v_SteelSeriesRival300HidClient_setPollingRate_26(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_pollingRateHz_27=Cell::new(U);
store(&v_pollingRateHz_27,arg(args,0));
{

let _=c.wait(c.method(this,S("commit"),&[c.call(c.load("m_steelseries_rival_300",super::m_steelseries_rival_300::init,"steelseriesRival300EncodePollingRate")?,U,&[v_pollingRateHz_27.get()])?])?)?;
let _={let obj=this;let key=S("pollingRateHz");c.set(obj,key,v_pollingRateHz_27.get())?};
return Ok(v_pollingRateHz_27.get());
}
Ok(U)
}
// SteelSeriesRival300HidClient_setLedColor @ 132
fn v_SteelSeriesRival300HidClient_setLedColor_28(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_led_29=Cell::new(U);
let v_r_30=Cell::new(U);
let v_g_31=Cell::new(U);
let v_b_32=Cell::new(U);
store(&v_led_29,arg(args,0));
store(&v_r_30,arg(args,1));
store(&v_g_31,arg(args,2));
store(&v_b_32,arg(args,3));
{

let _=c.wait(c.method(this,S("commit"),&[c.call(c.load("m_steelseries_rival_300",super::m_steelseries_rival_300::init,"steelseriesRival300EncodeLedColor")?,U,&[v_led_29.get(),v_r_30.get(),v_g_31.get(),v_b_32.get()])?])?)?;
}
Ok(U)
}
// SteelSeriesRival300HidClient_setLedEffect @ 135
fn v_SteelSeriesRival300HidClient_setLedEffect_33(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_led_34=Cell::new(U);
let v_effect_35=Cell::new(U);
store(&v_led_34,arg(args,0));
store(&v_effect_35,arg(args,1));
{

let _=c.wait(c.method(this,S("commit"),&[c.call(c.load("m_steelseries_rival_300",super::m_steelseries_rival_300::init,"steelseriesRival300EncodeLedEffect")?,U,&[v_led_34.get(),v_effect_35.get()])?])?)?;
}
Ok(U)
}
// SteelSeriesRival300HidClient_setButtonsMapping @ 138
fn v_SteelSeriesRival300HidClient_setButtonsMapping_36(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_mapping_37=Cell::new(U);
store(&v_mapping_37,arg(args,0));
{

let _=c.wait(c.method(this,S("commit"),&[c.call(c.load("m_steelseries_rival_300",super::m_steelseries_rival_300::init,"steelseriesRival300EncodeButtonsMapping")?,U,&[v_mapping_37.get()])?])?)?;
}
Ok(U)
}
// callback @ 142
fn v_callback_40(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_report_39=caps[0];


{

let _=c.wait(c.method(this,S("open"),&[])?)?;
let _=c.wait(c.method(this,S("write"),&[c.val(v_report_39)])?)?;
let _=c.wait(c.method(this,S("delay"),&[c.load("m_drivers_steelseries_rival_300_hid",super::m_drivers_steelseries_rival_300_hid::init,"COMMAND_DELAY_MS")?])?)?;
let _=c.wait(c.method(this,S("write"),&[c.call(c.load("m_steelseries_rival_300",super::m_steelseries_rival_300::init,"steelseriesRival300SaveCommand")?,U,&[])?])?)?;
}
Ok(U)
}
// SteelSeriesRival300HidClient_commit @ 141
fn v_SteelSeriesRival300HidClient_commit_38(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_report_39=c.slot(U);
c.assign(v_report_39,arg(args,0));
{

let _=c.wait(c.method(this,S("run"),&[c.func(v_callback_40,true,Some(this),&[v_report_39])])?)?;
}
Ok(U)
}
// SteelSeriesRival300HidClient_dpiForPreset @ 150
fn v_SteelSeriesRival300HidClient_dpiForPreset_41(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_preset_42=Cell::new(U);
store(&v_preset_42,arg(args,0));
{

return Ok({let left=c.get(c.get(this,S("presetDpi"))?,v_preset_42.get())?;if left.nil(){{if c.truth(B(c.eq(v_preset_42.get(),D(2.0)))){c.load("m_steelseries_rival_300",super::m_steelseries_rival_300::init,"RIVAL300_DEFAULT_DPI_PRESET_2")?}else{c.load("m_steelseries_rival_300",super::m_steelseries_rival_300::init,"RIVAL300_DEFAULT_DPI_PRESET_1")?}}}else{left}});
}
Ok(U)
}
// SteelSeriesRival300HidClient_probeFirmware @ 157
fn v_SteelSeriesRival300HidClient_probeFirmware_43(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_payload_44=Cell::new(U);
store(&v_payload_44,c.wait(c.method(this,S("awaitResponse"),&[c.call(c.load("m_steelseries_rival_300",super::m_steelseries_rival_300::init,"steelseriesRival300FirmwareQuery")?,U,&[])?])?)?);
if c.truth(B(!c.truth(v_payload_44.get()))){{

return Err(c.new_(c.global("Error"),&[S("The Rival 300 did not answer the firmware query on this interface. Add the device again and choose another entry.")])?);
}}
return Ok(c.call(c.load("m_steelseries_rival_300",super::m_steelseries_rival_300::init,"steelseriesRival300DecodeFirmware")?,U,&[v_payload_44.get()])?);
}
Ok(U)
}
// SteelSeriesRival300HidClient_readActivePreset @ 168
fn v_SteelSeriesRival300HidClient_readActivePreset_45(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_payload_46=Cell::new(U);
store(&v_payload_46,c.wait(c.method(this,S("awaitResponse"),&[c.call(c.load("m_steelseries_rival_300",super::m_steelseries_rival_300::init,"steelseriesRival300ActiveCpiQuery")?,U,&[])?])?)?);
if c.truth(B(!c.truth(v_payload_46.get()))){return Ok(D(1.0));}
{let result=match (||->Result<Flow,V>{{

return Ok(Flow::Return(c.call(c.load("m_steelseries_rival_300",super::m_steelseries_rival_300::init,"steelseriesRival300DecodeActivePreset")?,U,&[v_payload_46.get()])?));
}Ok(Flow::Next)})(){Err(caught)=>(||->Result<Flow,V>{{

return Ok(Flow::Return(D(1.0)));
}Ok(Flow::Next)})(),other=>other};match result? {Flow::Next=>{},Flow::Return(v)=>{return Ok(v);},Flow::Break=>{unreachable!();},Flow::Continue=>{unreachable!();}}}
}
Ok(U)
}
// callback @ 183
fn v_callback_54(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_timer_52=caps[0];
let v_finish_53=caps[1];
let v_resolve_51=caps[2];
let v_payload_55=Cell::new(U);
store(&v_payload_55,arg(args,0));
{

let _=c.call(c.global("clearTimeout"),U,&[c.val(v_timer_52)])?;
let _=c.method(c.get(this,S("inputWaiters"))?,S("delete"),&[c.val(v_finish_53)])?;
let _=c.call(c.val(v_resolve_51),U,&[v_payload_55.get()])?;
}
Ok(U)
}
// callback @ 188
fn v_callback_56(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_finish_53=caps[0];


Ok(c.call(c.val(v_finish_53),U,&[Null])?)
}
// callback @ 181
fn v_callback_50(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_resolve_51=c.slot(U);
c.assign(v_resolve_51,arg(args,0));
{
let v_timer_52=c.slot(U);
let v_finish_53=c.slot(U);
c.assign(v_timer_52,U);
c.assign(v_finish_53,c.func(v_callback_54,false,Some(this),&[v_timer_52,v_finish_53,v_resolve_51]));
let _={c.assign(v_timer_52,c.call(c.global("setTimeout"),U,&[c.func(v_callback_56,false,Some(this),&[v_finish_53]),c.load("m_drivers_steelseries_rival_300_hid",super::m_drivers_steelseries_rival_300_hid::init,"RESPONSE_TIMEOUT_MS")?])?)};
let _=c.method(c.get(this,S("inputWaiters"))?,S("add"),&[c.val(v_finish_53)])?;
}
Ok(U)
}
// SteelSeriesRival300HidClient_awaitResponse @ 180
fn v_SteelSeriesRival300HidClient_awaitResponse_47(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_query_48=Cell::new(U);
store(&v_query_48,arg(args,0));
{
let v_response_49=Cell::new(U);
store(&v_response_49,c.new_(c.global("Promise"),&[c.func(v_callback_50,false,Some(this),&[])])?);
let _=c.wait(c.method(this,S("write"),&[v_query_48.get()])?)?;
return Ok(c.wait(v_response_49.get())?);
}
Ok(U)
}
// SteelSeriesRival300HidClient_write @ 194
fn v_SteelSeriesRival300HidClient_write_57(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_payload_58=Cell::new(U);
store(&v_payload_58,arg(args,0));
{

let _=c.wait(c.method(c.get(this,S("device"))?,S("sendReport"),&[c.load("m_steelseries_rival_300",super::m_steelseries_rival_300::init,"RIVAL300_REPORT_ID")?,c.get(v_payload_58.get(),S("buffer"))?])?)?;
}
Ok(U)
}
// callback @ 198
fn v_callback_61(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_milliseconds_60=caps[0];
let v_resolve_62=Cell::new(U);
store(&v_resolve_62,arg(args,0));
Ok(c.call(c.global("setTimeout"),U,&[v_resolve_62.get(),c.val(v_milliseconds_60)])?)
}
// SteelSeriesRival300HidClient_delay @ 197
fn v_SteelSeriesRival300HidClient_delay_59(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_milliseconds_60=c.slot(U);
c.assign(v_milliseconds_60,arg(args,0));
{

return Ok(c.new_(c.global("Promise"),&[c.func(v_callback_61,false,Some(this),&[v_milliseconds_60])])?);
}
Ok(U)
}
// callback @ 202
fn v_callback_66(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(U)
}
// callback @ 202
fn v_callback_67(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(U)
}
// SteelSeriesRival300HidClient_run @ 200
fn v_SteelSeriesRival300HidClient_run_63(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_operation_64=Cell::new(U);
store(&v_operation_64,arg(args,0));
{
let v_result_65=Cell::new(U);
store(&v_result_65,c.method(c.get(this,S("queue"))?,S("then"),&[v_operation_64.get(),v_operation_64.get()])?);
let _={let obj=this;let key=S("queue");c.set(obj,key,c.method(v_result_65.get(),S("then"),&[c.func(v_callback_66,false,Some(this),&[]),c.func(v_callback_67,false,Some(this),&[])])?)?};
return Ok(c.wait(v_result_65.get())?);
}
Ok(U)
}
// callback @ 41
fn v_callback_69(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_event_70=Cell::new(U);
store(&v_event_70,arg(args,0));
{
let v_payload_71=Cell::new(U);
store(&v_payload_71,c.new_(c.global("Uint8Array"),&[c.method(c.get(c.get(v_event_70.get(),S("data"))?,S("buffer"))?,S("slice"),&[c.get(c.get(v_event_70.get(),S("data"))?,S("byteOffset"))?,c.add(c.get(c.get(v_event_70.get(),S("data"))?,S("byteOffset"))?,c.get(c.get(v_event_70.get(),S("data"))?,S("byteLength"))?)])?])?);
{'v_loop_72: for elem in c.items(c.list(&{let mut v_v_74=Vec::new();v_v_74.extend(c.items(c.get(this,S("inputWaiters"))?)?);v_v_74}))?{c.step()?;let v_finish_73=Cell::new(U);store(&v_finish_73,elem);'v_loop_72_next: {let _=c.call(v_finish_73.get(),U,&[v_payload_71.get()])?;}}}
}
Ok(U)
}
// SteelSeriesRival300HidClient_fields @ 0
fn v_SteelSeriesRival300HidClient_fields_68(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

let _={let obj=this;let key=S("device");c.set(obj,key,U)?};
let _={let obj=this;let key=S("queue");c.set(obj,key,c.method(c.global("Promise"),S("resolve"),&[])?)?};
let _={let obj=this;let key=S("listenerAttached");c.set(obj,key,B(false))?};
let _={let obj=this;let key=S("inputWaiters");c.set(obj,key,c.new_(c.global("Set"),&[])?)?};
let _={let obj=this;let key=S("presetDpi");c.set(obj,key,c.obj(&[(S("1"),Null),
(S("2"),Null)]))?};
let _={let obj=this;let key=S("pollingRateHz");c.set(obj,key,Null)?};
let _={let obj=this;let key=S("onInputReport");c.set(obj,key,c.func(v_callback_69,false,Some(this),&[]))?};
}
Ok(U)
}
