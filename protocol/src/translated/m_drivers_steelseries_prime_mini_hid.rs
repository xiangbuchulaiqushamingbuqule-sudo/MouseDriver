// Native Rust port of @openmouse/protocol 0.92.0. AGPL-3.0-or-later. See tools/translate.mjs.
// drivers/steelseries/prime-mini-hid.js
use crate::*;
pub(super) fn init(c:&Ctx)->R{
let this=U;
c.define("m_drivers_steelseries_prime_mini_hid","COMMAND_DELAY_MS",D(50.0));
c.define("m_drivers_steelseries_prime_mini_hid","FIRMWARE_TIMEOUT_MS",D(500.0));
c.define("m_drivers_steelseries_prime_mini_hid","SteelSeriesPrimeMiniHidClient",{let class=c.class("SteelSeriesPrimeMiniHidClient",U,c.func(v_SteelSeriesPrimeMiniHidClient_fields_74,false,None,&[]),c.func(v_SteelSeriesPrimeMiniHidClient_constructor_1,false,None,&[]),&[(true,false,"isSupported",c.func(v_SteelSeriesPrimeMiniHidClient_isSupported_3,false,None,&[])),
(false,true,"pollIntervalMs",c.func(v_SteelSeriesPrimeMiniHidClient_pollIntervalMs_6,false,None,&[])),
(false,true,"supportedPollingRates",c.func(v_SteelSeriesPrimeMiniHidClient_supportedPollingRates_7,false,None,&[])),
(false,false,"getDpiOptions",c.func(v_SteelSeriesPrimeMiniHidClient_getDpiOptions_9,false,None,&[])),
(false,false,"open",c.func(v_SteelSeriesPrimeMiniHidClient_open_10,true,None,&[])),
(false,false,"close",c.func(v_SteelSeriesPrimeMiniHidClient_close_11,true,None,&[])),
(false,false,"readStatus",c.func(v_SteelSeriesPrimeMiniHidClient_readStatus_12,true,None,&[])),
(false,false,"setDpi",c.func(v_SteelSeriesPrimeMiniHidClient_setDpi_19,true,None,&[])),
(false,false,"setDpiStageValue",c.func(v_SteelSeriesPrimeMiniHidClient_setDpiStageValue_21,true,None,&[])),
(false,false,"setActiveDpiStage",c.func(v_SteelSeriesPrimeMiniHidClient_setActiveDpiStage_28,true,None,&[])),
(false,false,"setDpiStages",c.func(v_SteelSeriesPrimeMiniHidClient_setDpiStages_30,true,None,&[])),
(false,false,"setPollingRate",c.func(v_SteelSeriesPrimeMiniHidClient_setPollingRate_34,true,None,&[])),
(false,false,"setButtonsMapping",c.func(v_SteelSeriesPrimeMiniHidClient_setButtonsMapping_36,true,None,&[])),
(false,false,"setZoneColor",c.func(v_SteelSeriesPrimeMiniHidClient_setZoneColor_38,true,None,&[])),
(false,false,"requireStage",c.func(v_SteelSeriesPrimeMiniHidClient_requireStage_42,false,None,&[])),
(false,false,"writePresets",c.func(v_SteelSeriesPrimeMiniHidClient_writePresets_44,true,None,&[])),
(false,false,"commit",c.func(v_SteelSeriesPrimeMiniHidClient_commit_50,true,None,&[])),
(false,false,"probeFirmware",c.func(v_SteelSeriesPrimeMiniHidClient_probeFirmware_53,true,None,&[])),
(false,false,"write",c.func(v_SteelSeriesPrimeMiniHidClient_write_63,true,None,&[])),
(false,false,"delay",c.func(v_SteelSeriesPrimeMiniHidClient_delay_65,false,None,&[])),
(false,false,"run",c.func(v_SteelSeriesPrimeMiniHidClient_run_69,true,None,&[]))]);class});
Ok(U)
}
// SteelSeriesPrimeMiniHidClient_constructor @ 38
fn v_SteelSeriesPrimeMiniHidClient_constructor_1(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_2=Cell::new(U);
store(&v_device_2,arg(args,0));
{

let _={let obj=this;let key=S("device");c.set(obj,key,v_device_2.get())?};
}
Ok(U)
}
// SteelSeriesPrimeMiniHidClient_isSupported @ 41
fn v_SteelSeriesPrimeMiniHidClient_isSupported_3(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_4=Cell::new(U);
store(&v_device_4,arg(args,0));
{

if c.truth(B(!c.eq(c.get(v_device_4.get(),S("vendorId"))?,c.load("m_steelseries_devices",super::m_steelseries_devices::init,"STEELSERIES_VENDOR_ID")?))){return Ok(B(false));}
return Ok(B(c.eq('v_opt_5: {c.get({let optional=c.method(c.load("m_steelseries_devices",super::m_steelseries_devices::init,"STEELSERIES_PRODUCTS")?,S("get"),&[c.get(v_device_4.get(),S("productId"))?])?;if optional.nil(){break 'v_opt_5 U;}optional},S("family"))?},S("prime-mini"))));
}
Ok(U)
}
// SteelSeriesPrimeMiniHidClient_pollIntervalMs @ 46
fn v_SteelSeriesPrimeMiniHidClient_pollIntervalMs_6(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(D(30000.0));
}
Ok(U)
}
// SteelSeriesPrimeMiniHidClient_supportedPollingRates @ 47
fn v_SteelSeriesPrimeMiniHidClient_supportedPollingRates_7(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.list(&{let mut v_v_8=Vec::new();v_v_8.extend(c.items(c.load("m_steelseries_prime_mini",super::m_steelseries_prime_mini::init,"PRIME_MINI_POLLING_RATES")?)?);v_v_8}));
}
Ok(U)
}
// SteelSeriesPrimeMiniHidClient_getDpiOptions @ 48
fn v_SteelSeriesPrimeMiniHidClient_getDpiOptions_9(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.call(c.load("m_steelseries_prime_mini",super::m_steelseries_prime_mini::init,"steelseriesPrimeMiniDpiOptions")?,U,&[])?);
}
Ok(U)
}
// SteelSeriesPrimeMiniHidClient_open @ 49
fn v_SteelSeriesPrimeMiniHidClient_open_10(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

if c.truth(B(!c.truth(c.get(c.get(this,S("device"))?,S("opened"))?))){let _=c.wait(c.method(c.get(this,S("device"))?,S("open"),&[])?)?;}
if c.truth(B(!c.truth(c.get(this,S("listenerAttached"))?))){{

let _=c.method(c.get(this,S("device"))?,S("addEventListener"),&[S("inputreport"),c.get(this,S("onInputReport"))?])?;
let _={let obj=this;let key=S("listenerAttached");c.set(obj,key,B(true))?};
}}
}
Ok(U)
}
// SteelSeriesPrimeMiniHidClient_close @ 57
fn v_SteelSeriesPrimeMiniHidClient_close_11(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

if c.truth(c.get(this,S("listenerAttached"))?){{

let _=c.method(c.get(this,S("device"))?,S("removeEventListener"),&[S("inputreport"),c.get(this,S("onInputReport"))?])?;
let _={let obj=this;let key=S("listenerAttached");c.set(obj,key,B(false))?};
}}
if c.truth(c.get(c.get(this,S("device"))?,S("opened"))?){let _=c.wait(c.method(c.get(this,S("device"))?,S("close"),&[])?)?;}
}
Ok(U)
}
// callback @ 66
fn v_callback_13(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_firmware_14=Cell::new(U);
let v_product_15=Cell::new(U);
let v_name_16=Cell::new(U);
let _=c.wait(c.method(this,S("open"),&[])?)?;
store(&v_firmware_14,c.wait(c.method(this,S("probeFirmware"),&[])?)?);
store(&v_product_15,c.method(c.load("m_steelseries_devices",super::m_steelseries_devices::init,"STEELSERIES_PRODUCTS")?,S("get"),&[c.get(c.get(this,S("device"))?,S("productId"))?])?);
store(&v_name_16,{let left='v_opt_17: {{let recv=c.get(c.get(this,S("device"))?,S("productName"))?;if recv.nil(){break 'v_opt_17 U;}c.method(recv,S("trim"),&[])?}};if !c.truth(left){c.concat(&[S("SteelSeries "),{let left='v_opt_18: {c.get({let optional=v_product_15.get();if optional.nil(){break 'v_opt_18 U;}optional},S("model"))?};if left.nil(){S("Prime Mini")}else{left}},S("")])}else{left}});
return Ok(c.obj(&[(S("brand"),S("SteelSeries")),
(S("name"),v_name_16.get()),
(S("ui"),c.literal("{\"family\":\"steelseries-prime-mini\",\"settingsReady\":true,\"valuesVerified\":false,\"hideUnsupportedPollingRates\":true,\"hideProcessingCard\":true,\"pollingNote\":\"The Prime Mini cannot report its current settings; values shown are the last written by this app, or assumed defaults.\",\"defaultDisplayName\":\"SteelSeries Prime Mini\"}")?),
(S("batteryPercent"),Null),
(S("batteryState"),S("Unknown")),
(S("dpi"),{let left=c.get(c.get(this,S("dpiStages"))?,c.get(this,S("activeDpiStage"))?)?;if left.nil(){c.get(c.load("m_steelseries_prime_mini",super::m_steelseries_prime_mini::init,"PRIME_MINI_DEFAULT_DPI_PRESETS")?,D(0.0))?}else{left}}),
(S("pollingRateHz"),c.get(this,S("pollingRateHz"))?),
(S("supportedPollingRates"),c.get(this,S("supportedPollingRates"))?),
(S("activeProfile"),Null),
(S("connectionType"),S("Wired")),
(S("liftOffDistance"),Null),
(S("firmware"),c.list(&[v_firmware_14.get()]))]));
}
Ok(U)
}
// SteelSeriesPrimeMiniHidClient_readStatus @ 65
fn v_SteelSeriesPrimeMiniHidClient_readStatus_12(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.wait(c.method(this,S("run"),&[c.func(v_callback_13,true,Some(this),&[])])?)?);
}
Ok(U)
}
// SteelSeriesPrimeMiniHidClient_setDpi @ 96
fn v_SteelSeriesPrimeMiniHidClient_setDpi_19(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_dpi_20=Cell::new(U);
store(&v_dpi_20,arg(args,0));
{

return Ok(c.wait(c.method(this,S("setDpiStageValue"),&[c.get(this,S("activeDpiStage"))?,v_dpi_20.get()])?)?);
}
Ok(U)
}
// callback @ 101
fn v_callback_25(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_stage_22=caps[0];
let v_dpi_23=caps[1];
let v_value_26=Cell::new(U);
let v_index_27=Cell::new(U);
store(&v_value_26,arg(args,0));
store(&v_index_27,arg(args,1));
Ok({if c.truth(B(c.eq(v_index_27.get(),c.val(v_stage_22)))){c.val(v_dpi_23)}else{v_value_26.get()}})
}
// SteelSeriesPrimeMiniHidClient_setDpiStageValue @ 99
fn v_SteelSeriesPrimeMiniHidClient_setDpiStageValue_21(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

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
// SteelSeriesPrimeMiniHidClient_setActiveDpiStage @ 105
fn v_SteelSeriesPrimeMiniHidClient_setActiveDpiStage_28(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_stage_29=Cell::new(U);
store(&v_stage_29,arg(args,0));
{

let _=c.method(this,S("requireStage"),&[v_stage_29.get()])?;
let _=c.wait(c.method(this,S("writePresets"),&[c.get(this,S("dpiStages"))?,v_stage_29.get()])?)?;
return Ok(v_stage_29.get());
}
Ok(U)
}
// SteelSeriesPrimeMiniHidClient_setDpiStages @ 110
fn v_SteelSeriesPrimeMiniHidClient_setDpiStages_30(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_stages_31=Cell::new(U);
let v_activeStage_32=Cell::new(U);
store(&v_stages_31,arg(args,0));
let v_v_33=arg(args,1);store(&v_activeStage_32,if v_v_33.undef(){D(0.0)}else{v_v_33});
{

let _=c.wait(c.method(this,S("writePresets"),&[v_stages_31.get(),v_activeStage_32.get()])?)?;
}
Ok(U)
}
// SteelSeriesPrimeMiniHidClient_setPollingRate @ 113
fn v_SteelSeriesPrimeMiniHidClient_setPollingRate_34(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_pollingRateHz_35=Cell::new(U);
store(&v_pollingRateHz_35,arg(args,0));
{

let _=c.wait(c.method(this,S("commit"),&[c.call(c.load("m_steelseries_prime_mini",super::m_steelseries_prime_mini::init,"steelseriesPrimeMiniEncodePollingRate")?,U,&[v_pollingRateHz_35.get()])?])?)?;
let _={let obj=this;let key=S("pollingRateHz");c.set(obj,key,v_pollingRateHz_35.get())?};
return Ok(v_pollingRateHz_35.get());
}
Ok(U)
}
// SteelSeriesPrimeMiniHidClient_setButtonsMapping @ 118
fn v_SteelSeriesPrimeMiniHidClient_setButtonsMapping_36(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_mapping_37=Cell::new(U);
store(&v_mapping_37,arg(args,0));
{

let _=c.wait(c.method(this,S("commit"),&[c.call(c.load("m_steelseries_prime_mini",super::m_steelseries_prime_mini::init,"steelseriesPrimeMiniEncodeButtonsMapping")?,U,&[v_mapping_37.get()])?])?)?;
}
Ok(U)
}
// SteelSeriesPrimeMiniHidClient_setZoneColor @ 121
fn v_SteelSeriesPrimeMiniHidClient_setZoneColor_38(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_r_39=Cell::new(U);
let v_g_40=Cell::new(U);
let v_b_41=Cell::new(U);
store(&v_r_39,arg(args,0));
store(&v_g_40,arg(args,1));
store(&v_b_41,arg(args,2));
{

let _=c.wait(c.method(this,S("commit"),&[c.call(c.load("m_steelseries_prime_mini",super::m_steelseries_prime_mini::init,"steelseriesPrimeMiniEncodeZoneColor")?,U,&[v_r_39.get(),v_g_40.get(),v_b_41.get()])?])?)?;
}
Ok(U)
}
// SteelSeriesPrimeMiniHidClient_requireStage @ 124
fn v_SteelSeriesPrimeMiniHidClient_requireStage_42(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_stage_43=Cell::new(U);
store(&v_stage_43,arg(args,0));
{

if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_stage_43.get()])?));if !c.truth(left){B(c.cmp(v_stage_43.get(),D(0.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_stage_43.get(),c.load("m_steelseries_prime_mini",super::m_steelseries_prime_mini::init,"PRIME_MINI_MAX_DPI_PRESETS")?)>=0.0)}else{left}}){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("The Prime Mini holds "),c.load("m_steelseries_prime_mini",super::m_steelseries_prime_mini::init,"PRIME_MINI_MAX_DPI_PRESETS")?,S(" DPI stages.")])])?);
}}
}
Ok(U)
}
// callback @ 132
fn v_callback_48(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_report_47=caps[0];
let v_stages_45=caps[1];
let v_activeStage_46=caps[2];


{

let _=c.wait(c.method(this,S("open"),&[])?)?;
let _=c.wait(c.method(this,S("write"),&[c.val(v_report_47)])?)?;
let _=c.wait(c.method(this,S("delay"),&[c.load("m_drivers_steelseries_prime_mini_hid",super::m_drivers_steelseries_prime_mini_hid::init,"COMMAND_DELAY_MS")?])?)?;
let _=c.wait(c.method(this,S("write"),&[c.call(c.load("m_steelseries_prime_mini",super::m_steelseries_prime_mini::init,"steelseriesPrimeMiniSaveCommand")?,U,&[])?])?)?;
let _={let obj=this;let key=S("dpiStages");c.set(obj,key,c.list(&{let mut v_v_49=Vec::new();v_v_49.extend(c.items(c.val(v_stages_45))?);v_v_49}))?};
let _={let obj=this;let key=S("activeDpiStage");c.set(obj,key,c.val(v_activeStage_46))?};
}
Ok(U)
}
// SteelSeriesPrimeMiniHidClient_writePresets @ 129
fn v_SteelSeriesPrimeMiniHidClient_writePresets_44(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_stages_45=c.slot(U);
let v_activeStage_46=c.slot(U);
c.assign(v_stages_45,arg(args,0));
c.assign(v_activeStage_46,arg(args,1));
{
let v_report_47=c.slot(U);
let _=c.method(this,S("requireStage"),&[c.val(v_activeStage_46)])?;
c.assign(v_report_47,c.call(c.load("m_steelseries_prime_mini",super::m_steelseries_prime_mini::init,"steelseriesPrimeMiniEncodeDpiPresets")?,U,&[c.val(v_stages_45),c.val(v_activeStage_46)])?);
let _=c.wait(c.method(this,S("run"),&[c.func(v_callback_48,true,Some(this),&[v_report_47,v_stages_45,v_activeStage_46])])?)?;
}
Ok(U)
}
// callback @ 142
fn v_callback_52(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_report_51=caps[0];


{

let _=c.wait(c.method(this,S("open"),&[])?)?;
let _=c.wait(c.method(this,S("write"),&[c.val(v_report_51)])?)?;
let _=c.wait(c.method(this,S("delay"),&[c.load("m_drivers_steelseries_prime_mini_hid",super::m_drivers_steelseries_prime_mini_hid::init,"COMMAND_DELAY_MS")?])?)?;
let _=c.wait(c.method(this,S("write"),&[c.call(c.load("m_steelseries_prime_mini",super::m_steelseries_prime_mini::init,"steelseriesPrimeMiniSaveCommand")?,U,&[])?])?)?;
}
Ok(U)
}
// SteelSeriesPrimeMiniHidClient_commit @ 141
fn v_SteelSeriesPrimeMiniHidClient_commit_50(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_report_51=c.slot(U);
c.assign(v_report_51,arg(args,0));
{

let _=c.wait(c.method(this,S("run"),&[c.func(v_callback_52,true,Some(this),&[v_report_51])])?)?;
}
Ok(U)
}
// callback @ 156
fn v_callback_60(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_timer_58=caps[0];
let v_finish_59=caps[1];
let v_resolve_57=caps[2];
let v_payload_61=Cell::new(U);
store(&v_payload_61,arg(args,0));
{

let _=c.call(c.global("clearTimeout"),U,&[c.val(v_timer_58)])?;
let _=c.method(c.get(this,S("inputWaiters"))?,S("delete"),&[c.val(v_finish_59)])?;
let _=c.call(c.val(v_resolve_57),U,&[v_payload_61.get()])?;
}
Ok(U)
}
// callback @ 161
fn v_callback_62(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_finish_59=caps[0];


Ok(c.call(c.val(v_finish_59),U,&[Null])?)
}
// callback @ 154
fn v_callback_56(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_resolve_57=c.slot(U);
c.assign(v_resolve_57,arg(args,0));
{
let v_timer_58=c.slot(U);
let v_finish_59=c.slot(U);
c.assign(v_timer_58,U);
c.assign(v_finish_59,c.func(v_callback_60,false,Some(this),&[v_timer_58,v_finish_59,v_resolve_57]));
let _={c.assign(v_timer_58,c.call(c.global("setTimeout"),U,&[c.func(v_callback_62,false,Some(this),&[v_finish_59]),c.load("m_drivers_steelseries_prime_mini_hid",super::m_drivers_steelseries_prime_mini_hid::init,"FIRMWARE_TIMEOUT_MS")?])?)};
let _=c.method(c.get(this,S("inputWaiters"))?,S("add"),&[c.val(v_finish_59)])?;
}
Ok(U)
}
// SteelSeriesPrimeMiniHidClient_probeFirmware @ 153
fn v_SteelSeriesPrimeMiniHidClient_probeFirmware_53(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_response_54=Cell::new(U);
let v_payload_55=Cell::new(U);
store(&v_response_54,c.new_(c.global("Promise"),&[c.func(v_callback_56,false,Some(this),&[])])?);
let _=c.wait(c.method(this,S("write"),&[c.call(c.load("m_steelseries_prime_mini",super::m_steelseries_prime_mini::init,"steelseriesPrimeMiniFirmwareQuery")?,U,&[])?])?)?;
store(&v_payload_55,c.wait(v_response_54.get())?);
if c.truth(B(!c.truth(v_payload_55.get()))){{

return Err(c.new_(c.global("Error"),&[S("The Prime Mini did not answer the firmware query on this interface. Add the device again and choose another entry.")])?);
}}
return Ok(c.call(c.load("m_steelseries_prime_mini",super::m_steelseries_prime_mini::init,"steelseriesPrimeMiniDecodeFirmware")?,U,&[v_payload_55.get()])?);
}
Ok(U)
}
// SteelSeriesPrimeMiniHidClient_write @ 171
fn v_SteelSeriesPrimeMiniHidClient_write_63(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_payload_64=Cell::new(U);
store(&v_payload_64,arg(args,0));
{

let _=c.wait(c.method(c.get(this,S("device"))?,S("sendReport"),&[c.load("m_steelseries_prime_mini",super::m_steelseries_prime_mini::init,"PRIME_MINI_REPORT_ID")?,c.get(v_payload_64.get(),S("buffer"))?])?)?;
}
Ok(U)
}
// callback @ 175
fn v_callback_67(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_milliseconds_66=caps[0];
let v_resolve_68=Cell::new(U);
store(&v_resolve_68,arg(args,0));
Ok(c.call(c.global("setTimeout"),U,&[v_resolve_68.get(),c.val(v_milliseconds_66)])?)
}
// SteelSeriesPrimeMiniHidClient_delay @ 174
fn v_SteelSeriesPrimeMiniHidClient_delay_65(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_milliseconds_66=c.slot(U);
c.assign(v_milliseconds_66,arg(args,0));
{

return Ok(c.new_(c.global("Promise"),&[c.func(v_callback_67,false,Some(this),&[v_milliseconds_66])])?);
}
Ok(U)
}
// callback @ 179
fn v_callback_72(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(U)
}
// callback @ 179
fn v_callback_73(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(U)
}
// SteelSeriesPrimeMiniHidClient_run @ 177
fn v_SteelSeriesPrimeMiniHidClient_run_69(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_operation_70=Cell::new(U);
store(&v_operation_70,arg(args,0));
{
let v_result_71=Cell::new(U);
store(&v_result_71,c.method(c.get(this,S("queue"))?,S("then"),&[v_operation_70.get(),v_operation_70.get()])?);
let _={let obj=this;let key=S("queue");c.set(obj,key,c.method(v_result_71.get(),S("then"),&[c.func(v_callback_72,false,Some(this),&[]),c.func(v_callback_73,false,Some(this),&[])])?)?};
return Ok(c.wait(v_result_71.get())?);
}
Ok(U)
}
// callback @ 33
fn v_callback_76(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_event_77=Cell::new(U);
store(&v_event_77,arg(args,0));
{
let v_payload_78=Cell::new(U);
store(&v_payload_78,c.new_(c.global("Uint8Array"),&[c.method(c.get(c.get(v_event_77.get(),S("data"))?,S("buffer"))?,S("slice"),&[c.get(c.get(v_event_77.get(),S("data"))?,S("byteOffset"))?,c.add(c.get(c.get(v_event_77.get(),S("data"))?,S("byteOffset"))?,c.get(c.get(v_event_77.get(),S("data"))?,S("byteLength"))?)])?])?);
{'v_loop_79: for elem in c.items(c.list(&{let mut v_v_81=Vec::new();v_v_81.extend(c.items(c.get(this,S("inputWaiters"))?)?);v_v_81}))?{c.step()?;let v_finish_80=Cell::new(U);store(&v_finish_80,elem);'v_loop_79_next: {let _=c.call(v_finish_80.get(),U,&[v_payload_78.get()])?;}}}
}
Ok(U)
}
// SteelSeriesPrimeMiniHidClient_fields @ 0
fn v_SteelSeriesPrimeMiniHidClient_fields_74(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

let _={let obj=this;let key=S("device");c.set(obj,key,U)?};
let _={let obj=this;let key=S("queue");c.set(obj,key,c.method(c.global("Promise"),S("resolve"),&[])?)?};
let _={let obj=this;let key=S("listenerAttached");c.set(obj,key,B(false))?};
let _={let obj=this;let key=S("inputWaiters");c.set(obj,key,c.new_(c.global("Set"),&[])?)?};
let _={let obj=this;let key=S("dpiStages");c.set(obj,key,c.list(&{let mut v_v_75=Vec::new();v_v_75.extend(c.items(c.load("m_steelseries_prime_mini",super::m_steelseries_prime_mini::init,"PRIME_MINI_DEFAULT_DPI_PRESETS")?)?);v_v_75}))?};
let _={let obj=this;let key=S("activeDpiStage");c.set(obj,key,D(0.0))?};
let _={let obj=this;let key=S("pollingRateHz");c.set(obj,key,c.load("m_steelseries_prime_mini",super::m_steelseries_prime_mini::init,"PRIME_MINI_DEFAULT_POLLING_RATE")?)?};
let _={let obj=this;let key=S("onInputReport");c.set(obj,key,c.func(v_callback_76,false,Some(this),&[]))?};
}
Ok(U)
}
