// Native Rust port of @openmouse/protocol 0.92.0. AGPL-3.0-or-later. See tools/translate.mjs.
// drivers/steelseries/rival-5-hid.js
use crate::*;
pub(super) fn init(c:&Ctx)->R{
let this=U;
c.define("m_drivers_steelseries_rival_5_hid","COMMAND_DELAY_MS",D(50.0));
c.define("m_drivers_steelseries_rival_5_hid","FIRMWARE_TIMEOUT_MS",D(500.0));
c.define("m_drivers_steelseries_rival_5_hid","SteelSeriesRival5HidClient",{let class=c.class("SteelSeriesRival5HidClient",U,c.func(v_SteelSeriesRival5HidClient_fields_70,false,None,&[]),c.func(v_SteelSeriesRival5HidClient_constructor_1,false,None,&[]),&[(true,false,"isSupported",c.func(v_SteelSeriesRival5HidClient_isSupported_3,false,None,&[])),
(false,true,"pollIntervalMs",c.func(v_SteelSeriesRival5HidClient_pollIntervalMs_6,false,None,&[])),
(false,true,"supportedPollingRates",c.func(v_SteelSeriesRival5HidClient_supportedPollingRates_7,false,None,&[])),
(false,false,"getDpiOptions",c.func(v_SteelSeriesRival5HidClient_getDpiOptions_9,false,None,&[])),
(false,false,"open",c.func(v_SteelSeriesRival5HidClient_open_10,true,None,&[])),
(false,false,"close",c.func(v_SteelSeriesRival5HidClient_close_11,true,None,&[])),
(false,false,"readStatus",c.func(v_SteelSeriesRival5HidClient_readStatus_12,true,None,&[])),
(false,false,"setDpi",c.func(v_SteelSeriesRival5HidClient_setDpi_19,true,None,&[])),
(false,false,"setDpiStageValue",c.func(v_SteelSeriesRival5HidClient_setDpiStageValue_21,true,None,&[])),
(false,false,"setActiveDpiStage",c.func(v_SteelSeriesRival5HidClient_setActiveDpiStage_28,true,None,&[])),
(false,false,"setDpiStages",c.func(v_SteelSeriesRival5HidClient_setDpiStages_30,true,None,&[])),
(false,false,"setPollingRate",c.func(v_SteelSeriesRival5HidClient_setPollingRate_34,true,None,&[])),
(false,false,"setButtonsMapping",c.func(v_SteelSeriesRival5HidClient_setButtonsMapping_36,true,None,&[])),
(false,false,"requireStage",c.func(v_SteelSeriesRival5HidClient_requireStage_38,false,None,&[])),
(false,false,"writePresets",c.func(v_SteelSeriesRival5HidClient_writePresets_40,true,None,&[])),
(false,false,"commit",c.func(v_SteelSeriesRival5HidClient_commit_46,true,None,&[])),
(false,false,"probeFirmware",c.func(v_SteelSeriesRival5HidClient_probeFirmware_49,true,None,&[])),
(false,false,"write",c.func(v_SteelSeriesRival5HidClient_write_59,true,None,&[])),
(false,false,"delay",c.func(v_SteelSeriesRival5HidClient_delay_61,false,None,&[])),
(false,false,"run",c.func(v_SteelSeriesRival5HidClient_run_65,true,None,&[]))]);class});
Ok(U)
}
// SteelSeriesRival5HidClient_constructor @ 35
fn v_SteelSeriesRival5HidClient_constructor_1(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_2=Cell::new(U);
store(&v_device_2,arg(args,0));
{

let _={let obj=this;let key=S("device");c.set(obj,key,v_device_2.get())?};
}
Ok(U)
}
// SteelSeriesRival5HidClient_isSupported @ 38
fn v_SteelSeriesRival5HidClient_isSupported_3(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_4=Cell::new(U);
store(&v_device_4,arg(args,0));
{

if c.truth(B(!c.eq(c.get(v_device_4.get(),S("vendorId"))?,c.load("m_steelseries_devices",super::m_steelseries_devices::init,"STEELSERIES_VENDOR_ID")?))){return Ok(B(false));}
return Ok(B(c.eq('v_opt_5: {c.get({let optional=c.method(c.load("m_steelseries_devices",super::m_steelseries_devices::init,"STEELSERIES_PRODUCTS")?,S("get"),&[c.get(v_device_4.get(),S("productId"))?])?;if optional.nil(){break 'v_opt_5 U;}optional},S("family"))?},S("rival-5"))));
}
Ok(U)
}
// SteelSeriesRival5HidClient_pollIntervalMs @ 43
fn v_SteelSeriesRival5HidClient_pollIntervalMs_6(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(D(30000.0));
}
Ok(U)
}
// SteelSeriesRival5HidClient_supportedPollingRates @ 44
fn v_SteelSeriesRival5HidClient_supportedPollingRates_7(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.list(&{let mut v_v_8=Vec::new();v_v_8.extend(c.items(c.load("m_steelseries_rival_5",super::m_steelseries_rival_5::init,"RIVAL5_POLLING_RATES")?)?);v_v_8}));
}
Ok(U)
}
// SteelSeriesRival5HidClient_getDpiOptions @ 45
fn v_SteelSeriesRival5HidClient_getDpiOptions_9(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.call(c.load("m_steelseries_rival_5",super::m_steelseries_rival_5::init,"steelseriesRival5DpiOptions")?,U,&[])?);
}
Ok(U)
}
// SteelSeriesRival5HidClient_open @ 46
fn v_SteelSeriesRival5HidClient_open_10(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

if c.truth(B(!c.truth(c.get(c.get(this,S("device"))?,S("opened"))?))){let _=c.wait(c.method(c.get(this,S("device"))?,S("open"),&[])?)?;}
if c.truth(B(!c.truth(c.get(this,S("listenerAttached"))?))){{

let _=c.method(c.get(this,S("device"))?,S("addEventListener"),&[S("inputreport"),c.get(this,S("onInputReport"))?])?;
let _={let obj=this;let key=S("listenerAttached");c.set(obj,key,B(true))?};
}}
}
Ok(U)
}
// SteelSeriesRival5HidClient_close @ 54
fn v_SteelSeriesRival5HidClient_close_11(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

if c.truth(c.get(this,S("listenerAttached"))?){{

let _=c.method(c.get(this,S("device"))?,S("removeEventListener"),&[S("inputreport"),c.get(this,S("onInputReport"))?])?;
let _={let obj=this;let key=S("listenerAttached");c.set(obj,key,B(false))?};
}}
if c.truth(c.get(c.get(this,S("device"))?,S("opened"))?){let _=c.wait(c.method(c.get(this,S("device"))?,S("close"),&[])?)?;}
}
Ok(U)
}
// callback @ 63
fn v_callback_13(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_firmware_14=Cell::new(U);
let v_product_15=Cell::new(U);
let v_name_16=Cell::new(U);
let _=c.wait(c.method(this,S("open"),&[])?)?;
store(&v_firmware_14,c.wait(c.method(this,S("probeFirmware"),&[])?)?);
store(&v_product_15,c.method(c.load("m_steelseries_devices",super::m_steelseries_devices::init,"STEELSERIES_PRODUCTS")?,S("get"),&[c.get(c.get(this,S("device"))?,S("productId"))?])?);
store(&v_name_16,{let left='v_opt_17: {{let recv=c.get(c.get(this,S("device"))?,S("productName"))?;if recv.nil(){break 'v_opt_17 U;}c.method(recv,S("trim"),&[])?}};if !c.truth(left){c.concat(&[S("SteelSeries "),{let left='v_opt_18: {c.get({let optional=v_product_15.get();if optional.nil(){break 'v_opt_18 U;}optional},S("model"))?};if left.nil(){S("Rival 5")}else{left}},S("")])}else{left}});
return Ok(c.obj(&[(S("brand"),S("SteelSeries")),
(S("name"),v_name_16.get()),
(S("ui"),c.literal("{\"family\":\"steelseries-rival-5\",\"settingsReady\":true,\"valuesVerified\":false,\"hideUnsupportedPollingRates\":true,\"hideProcessingCard\":true,\"pollingNote\":\"The Rival 5 cannot report its current settings; values shown are the last written by this app, or assumed defaults.\",\"defaultDisplayName\":\"SteelSeries Rival 5\"}")?),
(S("batteryPercent"),Null),
(S("batteryState"),S("Unknown")),
(S("dpi"),{let left=c.get(c.get(this,S("dpiStages"))?,c.get(this,S("activeDpiStage"))?)?;if left.nil(){c.get(c.load("m_steelseries_rival_5",super::m_steelseries_rival_5::init,"RIVAL5_DEFAULT_DPI_PRESETS")?,D(0.0))?}else{left}}),
(S("pollingRateHz"),c.get(this,S("pollingRateHz"))?),
(S("supportedPollingRates"),c.get(this,S("supportedPollingRates"))?),
(S("activeProfile"),Null),
(S("connectionType"),S("Wired")),
(S("liftOffDistance"),Null),
(S("firmware"),c.list(&[v_firmware_14.get()]))]));
}
Ok(U)
}
// SteelSeriesRival5HidClient_readStatus @ 62
fn v_SteelSeriesRival5HidClient_readStatus_12(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.wait(c.method(this,S("run"),&[c.func(v_callback_13,true,Some(this),&[])])?)?);
}
Ok(U)
}
// SteelSeriesRival5HidClient_setDpi @ 93
fn v_SteelSeriesRival5HidClient_setDpi_19(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_dpi_20=Cell::new(U);
store(&v_dpi_20,arg(args,0));
{

return Ok(c.wait(c.method(this,S("setDpiStageValue"),&[c.get(this,S("activeDpiStage"))?,v_dpi_20.get()])?)?);
}
Ok(U)
}
// callback @ 98
fn v_callback_25(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_stage_22=caps[0];
let v_dpi_23=caps[1];
let v_value_26=Cell::new(U);
let v_index_27=Cell::new(U);
store(&v_value_26,arg(args,0));
store(&v_index_27,arg(args,1));
Ok({if c.truth(B(c.eq(v_index_27.get(),c.val(v_stage_22)))){c.val(v_dpi_23)}else{v_value_26.get()}})
}
// SteelSeriesRival5HidClient_setDpiStageValue @ 96
fn v_SteelSeriesRival5HidClient_setDpiStageValue_21(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_stage_22=c.slot(U);
let v_dpi_23=c.slot(U);
c.assign(v_stage_22,arg(args,0));
c.assign(v_dpi_23,arg(args,1));
{
let v_stages_24=Cell::new(U);
let _=c.method(this,S("requireStage"),&[c.val(v_stage_22)])?;
store(&v_stages_24,c.method(c.get(this,S("dpiStages"))?,S("map"),&[c.func(v_callback_25,false,Some(this),&[v_stage_22,v_dpi_23])])?);
let _=c.wait(c.method(this,S("writePresets"),&[v_stages_24.get(),c.get(this,S("activeDpiStage"))?])?)?;
return Ok(c.val(v_dpi_23));
}
Ok(U)
}
// SteelSeriesRival5HidClient_setActiveDpiStage @ 102
fn v_SteelSeriesRival5HidClient_setActiveDpiStage_28(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_stage_29=Cell::new(U);
store(&v_stage_29,arg(args,0));
{

let _=c.method(this,S("requireStage"),&[v_stage_29.get()])?;
let _=c.wait(c.method(this,S("writePresets"),&[c.get(this,S("dpiStages"))?,v_stage_29.get()])?)?;
return Ok(v_stage_29.get());
}
Ok(U)
}
// SteelSeriesRival5HidClient_setDpiStages @ 107
fn v_SteelSeriesRival5HidClient_setDpiStages_30(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_stages_31=Cell::new(U);
let v_activeStage_32=Cell::new(U);
store(&v_stages_31,arg(args,0));
let v_v_33=arg(args,1);store(&v_activeStage_32,if v_v_33.undef(){D(0.0)}else{v_v_33});
{

let _=c.wait(c.method(this,S("writePresets"),&[v_stages_31.get(),v_activeStage_32.get()])?)?;
}
Ok(U)
}
// SteelSeriesRival5HidClient_setPollingRate @ 110
fn v_SteelSeriesRival5HidClient_setPollingRate_34(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_pollingRateHz_35=Cell::new(U);
store(&v_pollingRateHz_35,arg(args,0));
{

let _=c.wait(c.method(this,S("commit"),&[c.call(c.load("m_steelseries_rival_5",super::m_steelseries_rival_5::init,"steelseriesRival5EncodePollingRate")?,U,&[v_pollingRateHz_35.get()])?])?)?;
let _={let obj=this;let key=S("pollingRateHz");c.set(obj,key,v_pollingRateHz_35.get())?};
return Ok(v_pollingRateHz_35.get());
}
Ok(U)
}
// SteelSeriesRival5HidClient_setButtonsMapping @ 115
fn v_SteelSeriesRival5HidClient_setButtonsMapping_36(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_mapping_37=Cell::new(U);
store(&v_mapping_37,arg(args,0));
{

let _=c.wait(c.method(this,S("commit"),&[c.call(c.load("m_steelseries_rival_5",super::m_steelseries_rival_5::init,"steelseriesRival5EncodeButtonsMapping")?,U,&[v_mapping_37.get()])?])?)?;
}
Ok(U)
}
// SteelSeriesRival5HidClient_requireStage @ 118
fn v_SteelSeriesRival5HidClient_requireStage_38(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_stage_39=Cell::new(U);
store(&v_stage_39,arg(args,0));
{

if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_stage_39.get()])?));if !c.truth(left){B(c.cmp(v_stage_39.get(),D(0.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_stage_39.get(),c.load("m_steelseries_rival_5",super::m_steelseries_rival_5::init,"RIVAL5_MAX_DPI_PRESETS")?)>=0.0)}else{left}}){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("The Rival 5 holds "),c.load("m_steelseries_rival_5",super::m_steelseries_rival_5::init,"RIVAL5_MAX_DPI_PRESETS")?,S(" DPI stages.")])])?);
}}
}
Ok(U)
}
// callback @ 126
fn v_callback_44(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_report_43=caps[0];
let v_stages_41=caps[1];
let v_activeStage_42=caps[2];


{

let _=c.wait(c.method(this,S("open"),&[])?)?;
let _=c.wait(c.method(this,S("write"),&[c.val(v_report_43)])?)?;
let _=c.wait(c.method(this,S("delay"),&[c.load("m_drivers_steelseries_rival_5_hid",super::m_drivers_steelseries_rival_5_hid::init,"COMMAND_DELAY_MS")?])?)?;
let _=c.wait(c.method(this,S("write"),&[c.call(c.load("m_steelseries_rival_5",super::m_steelseries_rival_5::init,"steelseriesRival5SaveCommand")?,U,&[])?])?)?;
let _={let obj=this;let key=S("dpiStages");c.set(obj,key,c.list(&{let mut v_v_45=Vec::new();v_v_45.extend(c.items(c.val(v_stages_41))?);v_v_45}))?};
let _={let obj=this;let key=S("activeDpiStage");c.set(obj,key,c.val(v_activeStage_42))?};
}
Ok(U)
}
// SteelSeriesRival5HidClient_writePresets @ 123
fn v_SteelSeriesRival5HidClient_writePresets_40(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_stages_41=c.slot(U);
let v_activeStage_42=c.slot(U);
c.assign(v_stages_41,arg(args,0));
c.assign(v_activeStage_42,arg(args,1));
{
let v_report_43=c.slot(U);
let _=c.method(this,S("requireStage"),&[c.val(v_activeStage_42)])?;
c.assign(v_report_43,c.call(c.load("m_steelseries_rival_5",super::m_steelseries_rival_5::init,"steelseriesRival5EncodeDpiPresets")?,U,&[c.val(v_stages_41),c.val(v_activeStage_42)])?);
let _=c.wait(c.method(this,S("run"),&[c.func(v_callback_44,true,Some(this),&[v_report_43,v_stages_41,v_activeStage_42])])?)?;
}
Ok(U)
}
// callback @ 136
fn v_callback_48(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_report_47=caps[0];


{

let _=c.wait(c.method(this,S("open"),&[])?)?;
let _=c.wait(c.method(this,S("write"),&[c.val(v_report_47)])?)?;
let _=c.wait(c.method(this,S("delay"),&[c.load("m_drivers_steelseries_rival_5_hid",super::m_drivers_steelseries_rival_5_hid::init,"COMMAND_DELAY_MS")?])?)?;
let _=c.wait(c.method(this,S("write"),&[c.call(c.load("m_steelseries_rival_5",super::m_steelseries_rival_5::init,"steelseriesRival5SaveCommand")?,U,&[])?])?)?;
}
Ok(U)
}
// SteelSeriesRival5HidClient_commit @ 135
fn v_SteelSeriesRival5HidClient_commit_46(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_report_47=c.slot(U);
c.assign(v_report_47,arg(args,0));
{

let _=c.wait(c.method(this,S("run"),&[c.func(v_callback_48,true,Some(this),&[v_report_47])])?)?;
}
Ok(U)
}
// callback @ 150
fn v_callback_56(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_timer_54=caps[0];
let v_finish_55=caps[1];
let v_resolve_53=caps[2];
let v_payload_57=Cell::new(U);
store(&v_payload_57,arg(args,0));
{

let _=c.call(c.global("clearTimeout"),U,&[c.val(v_timer_54)])?;
let _=c.method(c.get(this,S("inputWaiters"))?,S("delete"),&[c.val(v_finish_55)])?;
let _=c.call(c.val(v_resolve_53),U,&[v_payload_57.get()])?;
}
Ok(U)
}
// callback @ 155
fn v_callback_58(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_finish_55=caps[0];


Ok(c.call(c.val(v_finish_55),U,&[Null])?)
}
// callback @ 148
fn v_callback_52(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_resolve_53=c.slot(U);
c.assign(v_resolve_53,arg(args,0));
{
let v_timer_54=c.slot(U);
let v_finish_55=c.slot(U);
c.assign(v_timer_54,U);
c.assign(v_finish_55,c.func(v_callback_56,false,Some(this),&[v_timer_54,v_finish_55,v_resolve_53]));
let _={c.assign(v_timer_54,c.call(c.global("setTimeout"),U,&[c.func(v_callback_58,false,Some(this),&[v_finish_55]),c.load("m_drivers_steelseries_rival_5_hid",super::m_drivers_steelseries_rival_5_hid::init,"FIRMWARE_TIMEOUT_MS")?])?)};
let _=c.method(c.get(this,S("inputWaiters"))?,S("add"),&[c.val(v_finish_55)])?;
}
Ok(U)
}
// SteelSeriesRival5HidClient_probeFirmware @ 147
fn v_SteelSeriesRival5HidClient_probeFirmware_49(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_response_50=Cell::new(U);
let v_payload_51=Cell::new(U);
store(&v_response_50,c.new_(c.global("Promise"),&[c.func(v_callback_52,false,Some(this),&[])])?);
let _=c.wait(c.method(this,S("write"),&[c.call(c.load("m_steelseries_rival_5",super::m_steelseries_rival_5::init,"steelseriesRival5FirmwareQuery")?,U,&[])?])?)?;
store(&v_payload_51,c.wait(v_response_50.get())?);
if c.truth(B(!c.truth(v_payload_51.get()))){{

return Err(c.new_(c.global("Error"),&[S("The Rival 5 did not answer the firmware query on this interface. Add the device again and choose another entry.")])?);
}}
return Ok(c.call(c.load("m_steelseries_rival_5",super::m_steelseries_rival_5::init,"steelseriesRival5DecodeFirmware")?,U,&[v_payload_51.get()])?);
}
Ok(U)
}
// SteelSeriesRival5HidClient_write @ 165
fn v_SteelSeriesRival5HidClient_write_59(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_payload_60=Cell::new(U);
store(&v_payload_60,arg(args,0));
{

let _=c.wait(c.method(c.get(this,S("device"))?,S("sendReport"),&[c.load("m_steelseries_rival_5",super::m_steelseries_rival_5::init,"RIVAL5_REPORT_ID")?,c.get(v_payload_60.get(),S("buffer"))?])?)?;
}
Ok(U)
}
// callback @ 169
fn v_callback_63(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_milliseconds_62=caps[0];
let v_resolve_64=Cell::new(U);
store(&v_resolve_64,arg(args,0));
Ok(c.call(c.global("setTimeout"),U,&[v_resolve_64.get(),c.val(v_milliseconds_62)])?)
}
// SteelSeriesRival5HidClient_delay @ 168
fn v_SteelSeriesRival5HidClient_delay_61(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_milliseconds_62=c.slot(U);
c.assign(v_milliseconds_62,arg(args,0));
{

return Ok(c.new_(c.global("Promise"),&[c.func(v_callback_63,false,Some(this),&[v_milliseconds_62])])?);
}
Ok(U)
}
// callback @ 173
fn v_callback_68(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(U)
}
// callback @ 173
fn v_callback_69(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(U)
}
// SteelSeriesRival5HidClient_run @ 171
fn v_SteelSeriesRival5HidClient_run_65(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_operation_66=Cell::new(U);
store(&v_operation_66,arg(args,0));
{
let v_result_67=Cell::new(U);
store(&v_result_67,c.method(c.get(this,S("queue"))?,S("then"),&[v_operation_66.get(),v_operation_66.get()])?);
let _={let obj=this;let key=S("queue");c.set(obj,key,c.method(v_result_67.get(),S("then"),&[c.func(v_callback_68,false,Some(this),&[]),c.func(v_callback_69,false,Some(this),&[])])?)?};
return Ok(c.wait(v_result_67.get())?);
}
Ok(U)
}
// callback @ 30
fn v_callback_72(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_event_73=Cell::new(U);
store(&v_event_73,arg(args,0));
{
let v_payload_74=Cell::new(U);
store(&v_payload_74,c.new_(c.global("Uint8Array"),&[c.method(c.get(c.get(v_event_73.get(),S("data"))?,S("buffer"))?,S("slice"),&[c.get(c.get(v_event_73.get(),S("data"))?,S("byteOffset"))?,c.add(c.get(c.get(v_event_73.get(),S("data"))?,S("byteOffset"))?,c.get(c.get(v_event_73.get(),S("data"))?,S("byteLength"))?)])?])?);
{'v_loop_75: for elem in c.items(c.list(&{let mut v_v_77=Vec::new();v_v_77.extend(c.items(c.get(this,S("inputWaiters"))?)?);v_v_77}))?{c.step()?;let v_finish_76=Cell::new(U);store(&v_finish_76,elem);'v_loop_75_next: {let _=c.call(v_finish_76.get(),U,&[v_payload_74.get()])?;}}}
}
Ok(U)
}
// SteelSeriesRival5HidClient_fields @ 0
fn v_SteelSeriesRival5HidClient_fields_70(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

let _={let obj=this;let key=S("device");c.set(obj,key,U)?};
let _={let obj=this;let key=S("queue");c.set(obj,key,c.method(c.global("Promise"),S("resolve"),&[])?)?};
let _={let obj=this;let key=S("listenerAttached");c.set(obj,key,B(false))?};
let _={let obj=this;let key=S("inputWaiters");c.set(obj,key,c.new_(c.global("Set"),&[])?)?};
let _={let obj=this;let key=S("dpiStages");c.set(obj,key,c.list(&{let mut v_v_71=Vec::new();v_v_71.extend(c.items(c.load("m_steelseries_rival_5",super::m_steelseries_rival_5::init,"RIVAL5_DEFAULT_DPI_PRESETS")?)?);v_v_71}))?};
let _={let obj=this;let key=S("activeDpiStage");c.set(obj,key,D(0.0))?};
let _={let obj=this;let key=S("pollingRateHz");c.set(obj,key,c.load("m_steelseries_rival_5",super::m_steelseries_rival_5::init,"RIVAL5_DEFAULT_POLLING_RATE")?)?};
let _={let obj=this;let key=S("onInputReport");c.set(obj,key,c.func(v_callback_72,false,Some(this),&[]))?};
}
Ok(U)
}
