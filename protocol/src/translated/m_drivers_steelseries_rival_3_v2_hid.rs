// Native Rust port of @openmouse/protocol 0.92.0. AGPL-3.0-or-later. See tools/translate.mjs.
// drivers/steelseries/rival-3-v2-hid.js
use crate::*;
pub(super) fn init(c:&Ctx)->R{
let this=U;
c.define("m_drivers_steelseries_rival_3_v2_hid","COMMAND_DELAY_MS",D(50.0));
c.define("m_drivers_steelseries_rival_3_v2_hid","FIRMWARE_TIMEOUT_MS",D(500.0));
c.define("m_drivers_steelseries_rival_3_v2_hid","SteelSeriesRival3Gen2HidClient",{let class=c.class("SteelSeriesRival3Gen2HidClient",U,c.func(v_SteelSeriesRival3Gen2HidClient_fields_72,false,None,&[]),c.func(v_SteelSeriesRival3Gen2HidClient_constructor_1,false,None,&[]),&[(true,false,"isSupported",c.func(v_SteelSeriesRival3Gen2HidClient_isSupported_3,false,None,&[])),
(false,true,"pollIntervalMs",c.func(v_SteelSeriesRival3Gen2HidClient_pollIntervalMs_6,false,None,&[])),
(false,true,"supportedPollingRates",c.func(v_SteelSeriesRival3Gen2HidClient_supportedPollingRates_7,false,None,&[])),
(false,false,"getDpiOptions",c.func(v_SteelSeriesRival3Gen2HidClient_getDpiOptions_9,false,None,&[])),
(false,false,"open",c.func(v_SteelSeriesRival3Gen2HidClient_open_10,true,None,&[])),
(false,false,"close",c.func(v_SteelSeriesRival3Gen2HidClient_close_11,true,None,&[])),
(false,false,"readStatus",c.func(v_SteelSeriesRival3Gen2HidClient_readStatus_12,true,None,&[])),
(false,false,"setDpi",c.func(v_SteelSeriesRival3Gen2HidClient_setDpi_21,true,None,&[])),
(false,false,"setDpiStageValue",c.func(v_SteelSeriesRival3Gen2HidClient_setDpiStageValue_23,true,None,&[])),
(false,false,"setActiveDpiStage",c.func(v_SteelSeriesRival3Gen2HidClient_setActiveDpiStage_30,true,None,&[])),
(false,false,"setDpiStages",c.func(v_SteelSeriesRival3Gen2HidClient_setDpiStages_32,true,None,&[])),
(false,false,"setPollingRate",c.func(v_SteelSeriesRival3Gen2HidClient_setPollingRate_36,true,None,&[])),
(false,false,"setButtonsMapping",c.func(v_SteelSeriesRival3Gen2HidClient_setButtonsMapping_38,true,None,&[])),
(false,false,"requireStage",c.func(v_SteelSeriesRival3Gen2HidClient_requireStage_40,false,None,&[])),
(false,false,"writePresets",c.func(v_SteelSeriesRival3Gen2HidClient_writePresets_42,true,None,&[])),
(false,false,"commit",c.func(v_SteelSeriesRival3Gen2HidClient_commit_48,true,None,&[])),
(false,false,"probeFirmware",c.func(v_SteelSeriesRival3Gen2HidClient_probeFirmware_51,true,None,&[])),
(false,false,"write",c.func(v_SteelSeriesRival3Gen2HidClient_write_61,true,None,&[])),
(false,false,"delay",c.func(v_SteelSeriesRival3Gen2HidClient_delay_63,false,None,&[])),
(false,false,"run",c.func(v_SteelSeriesRival3Gen2HidClient_run_67,true,None,&[]))]);class});
Ok(U)
}
// SteelSeriesRival3Gen2HidClient_constructor @ 39
fn v_SteelSeriesRival3Gen2HidClient_constructor_1(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_2=Cell::new(U);
store(&v_device_2,arg(args,0));
{

let _={let obj=this;let key=S("device");c.set(obj,key,v_device_2.get())?};
}
Ok(U)
}
// SteelSeriesRival3Gen2HidClient_isSupported @ 42
fn v_SteelSeriesRival3Gen2HidClient_isSupported_3(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_4=Cell::new(U);
store(&v_device_4,arg(args,0));
{

if c.truth(B(!c.eq(c.get(v_device_4.get(),S("vendorId"))?,c.load("m_steelseries_devices",super::m_steelseries_devices::init,"STEELSERIES_VENDOR_ID")?))){return Ok(B(false));}
return Ok(B(c.eq('v_opt_5: {c.get({let optional=c.method(c.load("m_steelseries_devices",super::m_steelseries_devices::init,"STEELSERIES_PRODUCTS")?,S("get"),&[c.get(v_device_4.get(),S("productId"))?])?;if optional.nil(){break 'v_opt_5 U;}optional},S("family"))?},S("rival3-v2"))));
}
Ok(U)
}
// SteelSeriesRival3Gen2HidClient_pollIntervalMs @ 47
fn v_SteelSeriesRival3Gen2HidClient_pollIntervalMs_6(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(D(30000.0));
}
Ok(U)
}
// SteelSeriesRival3Gen2HidClient_supportedPollingRates @ 48
fn v_SteelSeriesRival3Gen2HidClient_supportedPollingRates_7(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.list(&{let mut v_v_8=Vec::new();v_v_8.extend(c.items(c.load("m_steelseries_rival_3_v2",super::m_steelseries_rival_3_v2::init,"RIVAL3_GEN2_POLLING_RATES")?)?);v_v_8}));
}
Ok(U)
}
// SteelSeriesRival3Gen2HidClient_getDpiOptions @ 49
fn v_SteelSeriesRival3Gen2HidClient_getDpiOptions_9(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.call(c.load("m_steelseries_rival_3_v2",super::m_steelseries_rival_3_v2::init,"steelseriesRival3Gen2DpiOptions")?,U,&[])?);
}
Ok(U)
}
// SteelSeriesRival3Gen2HidClient_open @ 50
fn v_SteelSeriesRival3Gen2HidClient_open_10(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

if c.truth(B(!c.truth(c.get(c.get(this,S("device"))?,S("opened"))?))){let _=c.wait(c.method(c.get(this,S("device"))?,S("open"),&[])?)?;}
if c.truth(B(!c.truth(c.get(this,S("listenerAttached"))?))){{

let _=c.method(c.get(this,S("device"))?,S("addEventListener"),&[S("inputreport"),c.get(this,S("onInputReport"))?])?;
let _={let obj=this;let key=S("listenerAttached");c.set(obj,key,B(true))?};
}}
}
Ok(U)
}
// SteelSeriesRival3Gen2HidClient_close @ 58
fn v_SteelSeriesRival3Gen2HidClient_close_11(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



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
let v_active_17=Cell::new(U);
let _=c.wait(c.method(this,S("open"),&[])?)?;
store(&v_firmware_14,c.wait(c.method(this,S("probeFirmware"),&[])?)?);
store(&v_product_15,c.method(c.load("m_steelseries_devices",super::m_steelseries_devices::init,"STEELSERIES_PRODUCTS")?,S("get"),&[c.get(c.get(this,S("device"))?,S("productId"))?])?);
store(&v_name_16,{let left='v_opt_18: {{let recv=c.get(c.get(this,S("device"))?,S("productName"))?;if recv.nil(){break 'v_opt_18 U;}c.method(recv,S("trim"),&[])?}};if !c.truth(left){c.concat(&[S("SteelSeries "),{let left='v_opt_19: {c.get({let optional=v_product_15.get();if optional.nil(){break 'v_opt_19 U;}optional},S("model"))?};if left.nil(){S("Rival 3 Gen 2")}else{left}},S("")])}else{left}});
store(&v_active_17,c.get(c.get(this,S("dpiStages"))?,c.get(this,S("activeDpiStage"))?)?);
return Ok(c.obj(&[(S("brand"),S("SteelSeries")),
(S("name"),v_name_16.get()),
(S("ui"),c.literal("{\"family\":\"steelseries-rival3-v2\",\"settingsReady\":true,\"valuesVerified\":false,\"hideUnsupportedPollingRates\":true,\"hideProcessingCard\":true,\"pollingNote\":\"The Rival 3 Gen 2 cannot report its current settings; values shown are the last written by this app, or assumed defaults.\",\"defaultDisplayName\":\"SteelSeries Rival 3 Gen 2\"}")?),
(S("batteryPercent"),Null),
(S("batteryState"),S("Unknown")),
(S("dpi"),{let left='v_opt_20: {c.get({let optional=v_active_17.get();if optional.nil(){break 'v_opt_20 U;}optional},S("x"))?};if left.nil(){c.get(c.load("m_steelseries_rival_3_v2",super::m_steelseries_rival_3_v2::init,"RIVAL3_GEN2_DEFAULT_DPI_PRESETS")?,D(0.0))?}else{left}}),
(S("pollingRateHz"),c.get(this,S("pollingRateHz"))?),
(S("supportedPollingRates"),c.get(this,S("supportedPollingRates"))?),
(S("activeProfile"),Null),
(S("connectionType"),S("Wired")),
(S("liftOffDistance"),Null),
(S("firmware"),c.list(&[v_firmware_14.get()]))]));
}
Ok(U)
}
// SteelSeriesRival3Gen2HidClient_readStatus @ 66
fn v_SteelSeriesRival3Gen2HidClient_readStatus_12(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.wait(c.method(this,S("run"),&[c.func(v_callback_13,true,Some(this),&[])])?)?);
}
Ok(U)
}
// SteelSeriesRival3Gen2HidClient_setDpi @ 98
fn v_SteelSeriesRival3Gen2HidClient_setDpi_21(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_dpi_22=Cell::new(U);
store(&v_dpi_22,arg(args,0));
{

let _=c.wait(c.method(this,S("setDpiStageValue"),&[c.get(this,S("activeDpiStage"))?,c.obj(&[(S("x"),v_dpi_22.get()),
(S("y"),v_dpi_22.get())])])?)?;
return Ok(v_dpi_22.get());
}
Ok(U)
}
// callback @ 104
fn v_callback_27(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_stage_24=caps[0];
let v_preset_25=caps[1];
let v_value_28=Cell::new(U);
let v_index_29=Cell::new(U);
store(&v_value_28,arg(args,0));
store(&v_index_29,arg(args,1));
Ok({if c.truth(B(c.eq(v_index_29.get(),c.val(v_stage_24)))){c.val(v_preset_25)}else{v_value_28.get()}})
}
// SteelSeriesRival3Gen2HidClient_setDpiStageValue @ 102
fn v_SteelSeriesRival3Gen2HidClient_setDpiStageValue_23(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_stage_24=c.slot(U);
let v_preset_25=c.slot(U);
c.assign(v_stage_24,arg(args,0));
c.assign(v_preset_25,arg(args,1));
{
let v_stages_26=Cell::new(U);
let _=c.method(this,S("requireStage"),&[c.val(v_stage_24)])?;
store(&v_stages_26,c.method(c.get(this,S("dpiStages"))?,S("map"),&[c.func(v_callback_27,false,Some(this),&[v_stage_24,v_preset_25])])?);
let _=c.wait(c.method(this,S("writePresets"),&[v_stages_26.get(),c.get(this,S("activeDpiStage"))?])?)?;
return Ok(c.val(v_preset_25));
}
Ok(U)
}
// SteelSeriesRival3Gen2HidClient_setActiveDpiStage @ 108
fn v_SteelSeriesRival3Gen2HidClient_setActiveDpiStage_30(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_stage_31=Cell::new(U);
store(&v_stage_31,arg(args,0));
{

let _=c.method(this,S("requireStage"),&[v_stage_31.get()])?;
let _=c.wait(c.method(this,S("writePresets"),&[c.get(this,S("dpiStages"))?,v_stage_31.get()])?)?;
return Ok(v_stage_31.get());
}
Ok(U)
}
// SteelSeriesRival3Gen2HidClient_setDpiStages @ 113
fn v_SteelSeriesRival3Gen2HidClient_setDpiStages_32(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_stages_33=Cell::new(U);
let v_activeStage_34=Cell::new(U);
store(&v_stages_33,arg(args,0));
let v_v_35=arg(args,1);store(&v_activeStage_34,if v_v_35.undef(){D(0.0)}else{v_v_35});
{

let _=c.wait(c.method(this,S("writePresets"),&[v_stages_33.get(),v_activeStage_34.get()])?)?;
}
Ok(U)
}
// SteelSeriesRival3Gen2HidClient_setPollingRate @ 116
fn v_SteelSeriesRival3Gen2HidClient_setPollingRate_36(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_pollingRateHz_37=Cell::new(U);
store(&v_pollingRateHz_37,arg(args,0));
{

let _=c.wait(c.method(this,S("commit"),&[c.call(c.load("m_steelseries_rival_3_v2",super::m_steelseries_rival_3_v2::init,"steelseriesRival3Gen2EncodePollingRate")?,U,&[v_pollingRateHz_37.get()])?])?)?;
let _={let obj=this;let key=S("pollingRateHz");c.set(obj,key,v_pollingRateHz_37.get())?};
return Ok(v_pollingRateHz_37.get());
}
Ok(U)
}
// SteelSeriesRival3Gen2HidClient_setButtonsMapping @ 121
fn v_SteelSeriesRival3Gen2HidClient_setButtonsMapping_38(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_mapping_39=Cell::new(U);
store(&v_mapping_39,arg(args,0));
{

let _=c.wait(c.method(this,S("commit"),&[c.call(c.load("m_steelseries_rival_3_v2",super::m_steelseries_rival_3_v2::init,"steelseriesRival3Gen2EncodeButtonsMapping")?,U,&[v_mapping_39.get()])?])?)?;
}
Ok(U)
}
// SteelSeriesRival3Gen2HidClient_requireStage @ 124
fn v_SteelSeriesRival3Gen2HidClient_requireStage_40(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_stage_41=Cell::new(U);
store(&v_stage_41,arg(args,0));
{

if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_stage_41.get()])?));if !c.truth(left){B(c.cmp(v_stage_41.get(),D(0.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_stage_41.get(),c.load("m_steelseries_rival_3_v2",super::m_steelseries_rival_3_v2::init,"RIVAL3_GEN2_MAX_DPI_PRESETS")?)>=0.0)}else{left}}){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("The Rival 3 Gen 2 holds "),c.load("m_steelseries_rival_3_v2",super::m_steelseries_rival_3_v2::init,"RIVAL3_GEN2_MAX_DPI_PRESETS")?,S(" DPI stages.")])])?);
}}
}
Ok(U)
}
// callback @ 132
fn v_callback_46(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_report_45=caps[0];
let v_stages_43=caps[1];
let v_activeStage_44=caps[2];


{

let _=c.wait(c.method(this,S("open"),&[])?)?;
let _=c.wait(c.method(this,S("write"),&[c.val(v_report_45)])?)?;
let _=c.wait(c.method(this,S("delay"),&[c.load("m_drivers_steelseries_rival_3_v2_hid",super::m_drivers_steelseries_rival_3_v2_hid::init,"COMMAND_DELAY_MS")?])?)?;
let _=c.wait(c.method(this,S("write"),&[c.call(c.load("m_steelseries_rival_3_v2",super::m_steelseries_rival_3_v2::init,"steelseriesRival3Gen2SaveCommand")?,U,&[])?])?)?;
let _={let obj=this;let key=S("dpiStages");c.set(obj,key,c.list(&{let mut v_v_47=Vec::new();v_v_47.extend(c.items(c.val(v_stages_43))?);v_v_47}))?};
let _={let obj=this;let key=S("activeDpiStage");c.set(obj,key,c.val(v_activeStage_44))?};
}
Ok(U)
}
// SteelSeriesRival3Gen2HidClient_writePresets @ 129
fn v_SteelSeriesRival3Gen2HidClient_writePresets_42(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_stages_43=c.slot(U);
let v_activeStage_44=c.slot(U);
c.assign(v_stages_43,arg(args,0));
c.assign(v_activeStage_44,arg(args,1));
{
let v_report_45=c.slot(U);
let _=c.method(this,S("requireStage"),&[c.val(v_activeStage_44)])?;
c.assign(v_report_45,c.call(c.load("m_steelseries_rival_3_v2",super::m_steelseries_rival_3_v2::init,"steelseriesRival3Gen2EncodeDpiPresets")?,U,&[c.val(v_stages_43),c.val(v_activeStage_44)])?);
let _=c.wait(c.method(this,S("run"),&[c.func(v_callback_46,true,Some(this),&[v_report_45,v_stages_43,v_activeStage_44])])?)?;
}
Ok(U)
}
// callback @ 142
fn v_callback_50(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_report_49=caps[0];


{

let _=c.wait(c.method(this,S("open"),&[])?)?;
let _=c.wait(c.method(this,S("write"),&[c.val(v_report_49)])?)?;
let _=c.wait(c.method(this,S("delay"),&[c.load("m_drivers_steelseries_rival_3_v2_hid",super::m_drivers_steelseries_rival_3_v2_hid::init,"COMMAND_DELAY_MS")?])?)?;
let _=c.wait(c.method(this,S("write"),&[c.call(c.load("m_steelseries_rival_3_v2",super::m_steelseries_rival_3_v2::init,"steelseriesRival3Gen2SaveCommand")?,U,&[])?])?)?;
}
Ok(U)
}
// SteelSeriesRival3Gen2HidClient_commit @ 141
fn v_SteelSeriesRival3Gen2HidClient_commit_48(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_report_49=c.slot(U);
c.assign(v_report_49,arg(args,0));
{

let _=c.wait(c.method(this,S("run"),&[c.func(v_callback_50,true,Some(this),&[v_report_49])])?)?;
}
Ok(U)
}
// callback @ 156
fn v_callback_58(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_timer_56=caps[0];
let v_finish_57=caps[1];
let v_resolve_55=caps[2];
let v_payload_59=Cell::new(U);
store(&v_payload_59,arg(args,0));
{

let _=c.call(c.global("clearTimeout"),U,&[c.val(v_timer_56)])?;
let _=c.method(c.get(this,S("inputWaiters"))?,S("delete"),&[c.val(v_finish_57)])?;
let _=c.call(c.val(v_resolve_55),U,&[v_payload_59.get()])?;
}
Ok(U)
}
// callback @ 161
fn v_callback_60(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_finish_57=caps[0];


Ok(c.call(c.val(v_finish_57),U,&[Null])?)
}
// callback @ 154
fn v_callback_54(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_resolve_55=c.slot(U);
c.assign(v_resolve_55,arg(args,0));
{
let v_timer_56=c.slot(U);
let v_finish_57=c.slot(U);
c.assign(v_timer_56,U);
c.assign(v_finish_57,c.func(v_callback_58,false,Some(this),&[v_timer_56,v_finish_57,v_resolve_55]));
let _={c.assign(v_timer_56,c.call(c.global("setTimeout"),U,&[c.func(v_callback_60,false,Some(this),&[v_finish_57]),c.load("m_drivers_steelseries_rival_3_v2_hid",super::m_drivers_steelseries_rival_3_v2_hid::init,"FIRMWARE_TIMEOUT_MS")?])?)};
let _=c.method(c.get(this,S("inputWaiters"))?,S("add"),&[c.val(v_finish_57)])?;
}
Ok(U)
}
// SteelSeriesRival3Gen2HidClient_probeFirmware @ 153
fn v_SteelSeriesRival3Gen2HidClient_probeFirmware_51(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_response_52=Cell::new(U);
let v_payload_53=Cell::new(U);
store(&v_response_52,c.new_(c.global("Promise"),&[c.func(v_callback_54,false,Some(this),&[])])?);
let _=c.wait(c.method(this,S("write"),&[c.call(c.load("m_steelseries_rival_3_v2",super::m_steelseries_rival_3_v2::init,"steelseriesRival3Gen2FirmwareQuery")?,U,&[])?])?)?;
store(&v_payload_53,c.wait(v_response_52.get())?);
if c.truth(B(!c.truth(v_payload_53.get()))){{

return Err(c.new_(c.global("Error"),&[S("The Rival 3 Gen 2 did not answer the firmware query on this interface. Add the device again and choose another entry.")])?);
}}
return Ok(c.call(c.load("m_steelseries_rival_3_v2",super::m_steelseries_rival_3_v2::init,"steelseriesRival3Gen2DecodeFirmware")?,U,&[v_payload_53.get()])?);
}
Ok(U)
}
// SteelSeriesRival3Gen2HidClient_write @ 171
fn v_SteelSeriesRival3Gen2HidClient_write_61(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_payload_62=Cell::new(U);
store(&v_payload_62,arg(args,0));
{

let _=c.wait(c.method(c.get(this,S("device"))?,S("sendReport"),&[c.load("m_steelseries_rival_3_v2",super::m_steelseries_rival_3_v2::init,"RIVAL3_GEN2_REPORT_ID")?,c.get(v_payload_62.get(),S("buffer"))?])?)?;
}
Ok(U)
}
// callback @ 175
fn v_callback_65(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_milliseconds_64=caps[0];
let v_resolve_66=Cell::new(U);
store(&v_resolve_66,arg(args,0));
Ok(c.call(c.global("setTimeout"),U,&[v_resolve_66.get(),c.val(v_milliseconds_64)])?)
}
// SteelSeriesRival3Gen2HidClient_delay @ 174
fn v_SteelSeriesRival3Gen2HidClient_delay_63(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_milliseconds_64=c.slot(U);
c.assign(v_milliseconds_64,arg(args,0));
{

return Ok(c.new_(c.global("Promise"),&[c.func(v_callback_65,false,Some(this),&[v_milliseconds_64])])?);
}
Ok(U)
}
// callback @ 179
fn v_callback_70(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(U)
}
// callback @ 179
fn v_callback_71(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(U)
}
// SteelSeriesRival3Gen2HidClient_run @ 177
fn v_SteelSeriesRival3Gen2HidClient_run_67(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_operation_68=Cell::new(U);
store(&v_operation_68,arg(args,0));
{
let v_result_69=Cell::new(U);
store(&v_result_69,c.method(c.get(this,S("queue"))?,S("then"),&[v_operation_68.get(),v_operation_68.get()])?);
let _={let obj=this;let key=S("queue");c.set(obj,key,c.method(v_result_69.get(),S("then"),&[c.func(v_callback_70,false,Some(this),&[]),c.func(v_callback_71,false,Some(this),&[])])?)?};
return Ok(c.wait(v_result_69.get())?);
}
Ok(U)
}
// callback @ 31
fn v_callback_73(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_dpi_74=Cell::new(U);
store(&v_dpi_74,arg(args,0));
Ok(c.obj(&[(S("x"),v_dpi_74.get()),
(S("y"),v_dpi_74.get())]))
}
// callback @ 34
fn v_callback_75(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_event_76=Cell::new(U);
store(&v_event_76,arg(args,0));
{
let v_payload_77=Cell::new(U);
store(&v_payload_77,c.new_(c.global("Uint8Array"),&[c.method(c.get(c.get(v_event_76.get(),S("data"))?,S("buffer"))?,S("slice"),&[c.get(c.get(v_event_76.get(),S("data"))?,S("byteOffset"))?,c.add(c.get(c.get(v_event_76.get(),S("data"))?,S("byteOffset"))?,c.get(c.get(v_event_76.get(),S("data"))?,S("byteLength"))?)])?])?);
{'v_loop_78: for elem in c.items(c.list(&{let mut v_v_80=Vec::new();v_v_80.extend(c.items(c.get(this,S("inputWaiters"))?)?);v_v_80}))?{c.step()?;let v_finish_79=Cell::new(U);store(&v_finish_79,elem);'v_loop_78_next: {let _=c.call(v_finish_79.get(),U,&[v_payload_77.get()])?;}}}
}
Ok(U)
}
// SteelSeriesRival3Gen2HidClient_fields @ 0
fn v_SteelSeriesRival3Gen2HidClient_fields_72(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

let _={let obj=this;let key=S("device");c.set(obj,key,U)?};
let _={let obj=this;let key=S("queue");c.set(obj,key,c.method(c.global("Promise"),S("resolve"),&[])?)?};
let _={let obj=this;let key=S("listenerAttached");c.set(obj,key,B(false))?};
let _={let obj=this;let key=S("inputWaiters");c.set(obj,key,c.new_(c.global("Set"),&[])?)?};
let _={let obj=this;let key=S("dpiStages");c.set(obj,key,c.method(c.load("m_steelseries_rival_3_v2",super::m_steelseries_rival_3_v2::init,"RIVAL3_GEN2_DEFAULT_DPI_PRESETS")?,S("map"),&[c.func(v_callback_73,false,Some(this),&[])])?)?};
let _={let obj=this;let key=S("activeDpiStage");c.set(obj,key,D(0.0))?};
let _={let obj=this;let key=S("pollingRateHz");c.set(obj,key,c.load("m_steelseries_rival_3_v2",super::m_steelseries_rival_3_v2::init,"RIVAL3_GEN2_DEFAULT_POLLING_RATE")?)?};
let _={let obj=this;let key=S("onInputReport");c.set(obj,key,c.func(v_callback_75,false,Some(this),&[]))?};
}
Ok(U)
}
