// Native Rust port of @openmouse/protocol 0.92.0. AGPL-3.0-or-later. See tools/translate.mjs.
// drivers/steelseries/rival-3-wireless-v2-hid.js
use crate::*;
pub(super) fn init(c:&Ctx)->R{
let this=U;
c.define("m_drivers_steelseries_rival_3_wireless_v2_hid","COMMAND_DELAY_MS",D(50.0));
c.define("m_drivers_steelseries_rival_3_wireless_v2_hid","RESPONSE_TIMEOUT_MS",D(500.0));
c.define("m_drivers_steelseries_rival_3_wireless_v2_hid","SteelSeriesRival3WirelessV2HidClient",{let class=c.class("SteelSeriesRival3WirelessV2HidClient",U,c.func(v_SteelSeriesRival3WirelessV2HidClient_fields_79,false,None,&[]),c.func(v_SteelSeriesRival3WirelessV2HidClient_constructor_1,false,None,&[]),&[(true,false,"isSupported",c.func(v_SteelSeriesRival3WirelessV2HidClient_isSupported_3,false,None,&[])),
(false,true,"pollIntervalMs",c.func(v_SteelSeriesRival3WirelessV2HidClient_pollIntervalMs_6,false,None,&[])),
(false,true,"supportedPollingRates",c.func(v_SteelSeriesRival3WirelessV2HidClient_supportedPollingRates_7,false,None,&[])),
(false,false,"getDpiOptions",c.func(v_SteelSeriesRival3WirelessV2HidClient_getDpiOptions_9,false,None,&[])),
(false,false,"open",c.func(v_SteelSeriesRival3WirelessV2HidClient_open_10,true,None,&[])),
(false,false,"close",c.func(v_SteelSeriesRival3WirelessV2HidClient_close_11,true,None,&[])),
(false,false,"readStatus",c.func(v_SteelSeriesRival3WirelessV2HidClient_readStatus_12,true,None,&[])),
(false,false,"setDpi",c.func(v_SteelSeriesRival3WirelessV2HidClient_setDpi_22,true,None,&[])),
(false,false,"setDpiStageValue",c.func(v_SteelSeriesRival3WirelessV2HidClient_setDpiStageValue_24,true,None,&[])),
(false,false,"setActiveDpiStage",c.func(v_SteelSeriesRival3WirelessV2HidClient_setActiveDpiStage_31,true,None,&[])),
(false,false,"setDpiStages",c.func(v_SteelSeriesRival3WirelessV2HidClient_setDpiStages_33,true,None,&[])),
(false,false,"setPollingRate",c.func(v_SteelSeriesRival3WirelessV2HidClient_setPollingRate_37,true,None,&[])),
(false,false,"setButtonsMapping",c.func(v_SteelSeriesRival3WirelessV2HidClient_setButtonsMapping_39,true,None,&[])),
(false,false,"setWheelMapping",c.func(v_SteelSeriesRival3WirelessV2HidClient_setWheelMapping_41,true,None,&[])),
(false,false,"probeBattery",c.func(v_SteelSeriesRival3WirelessV2HidClient_probeBattery_43,true,None,&[])),
(false,false,"probeFirmware",c.func(v_SteelSeriesRival3WirelessV2HidClient_probeFirmware_45,true,None,&[])),
(false,false,"awaitResponse",c.func(v_SteelSeriesRival3WirelessV2HidClient_awaitResponse_47,true,None,&[])),
(false,false,"requireStage",c.func(v_SteelSeriesRival3WirelessV2HidClient_requireStage_57,false,None,&[])),
(false,false,"writePresets",c.func(v_SteelSeriesRival3WirelessV2HidClient_writePresets_59,true,None,&[])),
(false,false,"commit",c.func(v_SteelSeriesRival3WirelessV2HidClient_commit_65,true,None,&[])),
(false,false,"write",c.func(v_SteelSeriesRival3WirelessV2HidClient_write_68,true,None,&[])),
(false,false,"delay",c.func(v_SteelSeriesRival3WirelessV2HidClient_delay_70,false,None,&[])),
(false,false,"run",c.func(v_SteelSeriesRival3WirelessV2HidClient_run_74,true,None,&[]))]);class});
Ok(U)
}
// SteelSeriesRival3WirelessV2HidClient_constructor @ 39
fn v_SteelSeriesRival3WirelessV2HidClient_constructor_1(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_2=Cell::new(U);
store(&v_device_2,arg(args,0));
{

let _={let obj=this;let key=S("device");c.set(obj,key,v_device_2.get())?};
}
Ok(U)
}
// SteelSeriesRival3WirelessV2HidClient_isSupported @ 42
fn v_SteelSeriesRival3WirelessV2HidClient_isSupported_3(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_4=Cell::new(U);
store(&v_device_4,arg(args,0));
{

if c.truth(B(!c.eq(c.get(v_device_4.get(),S("vendorId"))?,c.load("m_steelseries_devices",super::m_steelseries_devices::init,"STEELSERIES_VENDOR_ID")?))){return Ok(B(false));}
return Ok(B(c.eq('v_opt_5: {c.get({let optional=c.method(c.load("m_steelseries_devices",super::m_steelseries_devices::init,"STEELSERIES_PRODUCTS")?,S("get"),&[c.get(v_device_4.get(),S("productId"))?])?;if optional.nil(){break 'v_opt_5 U;}optional},S("family"))?},S("rival3-wireless-v2"))));
}
Ok(U)
}
// SteelSeriesRival3WirelessV2HidClient_pollIntervalMs @ 47
fn v_SteelSeriesRival3WirelessV2HidClient_pollIntervalMs_6(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(D(30000.0));
}
Ok(U)
}
// SteelSeriesRival3WirelessV2HidClient_supportedPollingRates @ 48
fn v_SteelSeriesRival3WirelessV2HidClient_supportedPollingRates_7(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.list(&{let mut v_v_8=Vec::new();v_v_8.extend(c.items(c.load("m_steelseries_rival_3_wireless_v2",super::m_steelseries_rival_3_wireless_v2::init,"RIVAL3_WIRELESS_V2_POLLING_RATES")?)?);v_v_8}));
}
Ok(U)
}
// SteelSeriesRival3WirelessV2HidClient_getDpiOptions @ 49
fn v_SteelSeriesRival3WirelessV2HidClient_getDpiOptions_9(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.call(c.load("m_steelseries_rival_3_wireless_v2",super::m_steelseries_rival_3_wireless_v2::init,"steelseriesRival3WirelessV2DpiOptions")?,U,&[])?);
}
Ok(U)
}
// SteelSeriesRival3WirelessV2HidClient_open @ 50
fn v_SteelSeriesRival3WirelessV2HidClient_open_10(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

if c.truth(B(!c.truth(c.get(c.get(this,S("device"))?,S("opened"))?))){let _=c.wait(c.method(c.get(this,S("device"))?,S("open"),&[])?)?;}
if c.truth(B(!c.truth(c.get(this,S("listenerAttached"))?))){{

let _=c.method(c.get(this,S("device"))?,S("addEventListener"),&[S("inputreport"),c.get(this,S("onInputReport"))?])?;
let _={let obj=this;let key=S("listenerAttached");c.set(obj,key,B(true))?};
}}
}
Ok(U)
}
// SteelSeriesRival3WirelessV2HidClient_close @ 58
fn v_SteelSeriesRival3WirelessV2HidClient_close_11(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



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
let v_battery_14=Cell::new(U);
let v_firmware_15=Cell::new(U);
let v_product_16=Cell::new(U);
let v_name_17=Cell::new(U);
let v_active_18=Cell::new(U);
let _=c.wait(c.method(this,S("open"),&[])?)?;
store(&v_battery_14,c.wait(c.method(this,S("probeBattery"),&[])?)?);
store(&v_firmware_15,c.wait(c.method(this,S("probeFirmware"),&[])?)?);
store(&v_product_16,c.method(c.load("m_steelseries_devices",super::m_steelseries_devices::init,"STEELSERIES_PRODUCTS")?,S("get"),&[c.get(c.get(this,S("device"))?,S("productId"))?])?);
store(&v_name_17,{let left='v_opt_19: {{let recv=c.get(c.get(this,S("device"))?,S("productName"))?;if recv.nil(){break 'v_opt_19 U;}c.method(recv,S("trim"),&[])?}};if !c.truth(left){c.concat(&[S("SteelSeries "),{let left='v_opt_20: {c.get({let optional=v_product_16.get();if optional.nil(){break 'v_opt_20 U;}optional},S("model"))?};if left.nil(){S("Rival 3 Wireless Gen 2")}else{left}},S("")])}else{left}});
store(&v_active_18,c.get(c.get(this,S("dpiStages"))?,c.get(this,S("activeDpiStage"))?)?);
return Ok(c.obj(&[(S("brand"),S("SteelSeries")),
(S("name"),v_name_17.get()),
(S("ui"),c.literal("{\"family\":\"steelseries-rival3-wireless-v2\",\"settingsReady\":true,\"valuesVerified\":false,\"hideUnsupportedPollingRates\":true,\"hideProcessingCard\":true,\"pollingNote\":\"The Rival 3 Wireless Gen 2 cannot report its current DPI or polling rate; values shown are the last written by this app, or assumed defaults.\",\"defaultDisplayName\":\"SteelSeries Rival 3 Wireless Gen 2\"}")?),
(S("batteryPercent"),c.get(v_battery_14.get(),S("level"))?),
(S("batteryState"),S("Unknown")),
(S("dpi"),{let left='v_opt_21: {c.get({let optional=v_active_18.get();if optional.nil(){break 'v_opt_21 U;}optional},S("x"))?};if left.nil(){c.get(c.load("m_steelseries_rival_3_wireless_v2",super::m_steelseries_rival_3_wireless_v2::init,"RIVAL3_WIRELESS_V2_DEFAULT_DPI_PRESETS")?,D(0.0))?}else{left}}),
(S("pollingRateHz"),c.get(this,S("pollingRateHz"))?),
(S("supportedPollingRates"),c.get(this,S("supportedPollingRates"))?),
(S("activeProfile"),Null),
(S("connectionType"),S("Wireless")),
(S("liftOffDistance"),Null),
(S("firmware"),c.list(&[c.get(v_firmware_15.get(),S("display"))?]))]));
}
Ok(U)
}
// SteelSeriesRival3WirelessV2HidClient_readStatus @ 66
fn v_SteelSeriesRival3WirelessV2HidClient_readStatus_12(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.wait(c.method(this,S("run"),&[c.func(v_callback_13,true,Some(this),&[])])?)?);
}
Ok(U)
}
// SteelSeriesRival3WirelessV2HidClient_setDpi @ 99
fn v_SteelSeriesRival3WirelessV2HidClient_setDpi_22(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_dpi_23=Cell::new(U);
store(&v_dpi_23,arg(args,0));
{

let _=c.wait(c.method(this,S("setDpiStageValue"),&[c.get(this,S("activeDpiStage"))?,c.obj(&[(S("x"),v_dpi_23.get()),
(S("y"),v_dpi_23.get())])])?)?;
return Ok(v_dpi_23.get());
}
Ok(U)
}
// callback @ 105
fn v_callback_28(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_stage_25=caps[0];
let v_preset_26=caps[1];
let v_value_29=Cell::new(U);
let v_index_30=Cell::new(U);
store(&v_value_29,arg(args,0));
store(&v_index_30,arg(args,1));
Ok({if c.truth(B(c.eq(v_index_30.get(),c.val(v_stage_25)))){c.val(v_preset_26)}else{v_value_29.get()}})
}
// SteelSeriesRival3WirelessV2HidClient_setDpiStageValue @ 103
fn v_SteelSeriesRival3WirelessV2HidClient_setDpiStageValue_24(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_stage_25=c.slot(U);
let v_preset_26=c.slot(U);
c.assign(v_stage_25,arg(args,0));
c.assign(v_preset_26,arg(args,1));
{
let v_stages_27=Cell::new(U);
let _=c.method(this,S("requireStage"),&[c.val(v_stage_25)])?;
store(&v_stages_27,c.method(c.get(this,S("dpiStages"))?,S("map"),&[c.func(v_callback_28,false,Some(this),&[v_stage_25,v_preset_26])])?);
let _=c.wait(c.method(this,S("writePresets"),&[v_stages_27.get(),c.get(this,S("activeDpiStage"))?])?)?;
return Ok(c.val(v_preset_26));
}
Ok(U)
}
// SteelSeriesRival3WirelessV2HidClient_setActiveDpiStage @ 109
fn v_SteelSeriesRival3WirelessV2HidClient_setActiveDpiStage_31(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_stage_32=Cell::new(U);
store(&v_stage_32,arg(args,0));
{

let _=c.method(this,S("requireStage"),&[v_stage_32.get()])?;
let _=c.wait(c.method(this,S("writePresets"),&[c.get(this,S("dpiStages"))?,v_stage_32.get()])?)?;
return Ok(v_stage_32.get());
}
Ok(U)
}
// SteelSeriesRival3WirelessV2HidClient_setDpiStages @ 114
fn v_SteelSeriesRival3WirelessV2HidClient_setDpiStages_33(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_stages_34=Cell::new(U);
let v_activeStage_35=Cell::new(U);
store(&v_stages_34,arg(args,0));
let v_v_36=arg(args,1);store(&v_activeStage_35,if v_v_36.undef(){D(0.0)}else{v_v_36});
{

let _=c.wait(c.method(this,S("writePresets"),&[v_stages_34.get(),v_activeStage_35.get()])?)?;
}
Ok(U)
}
// SteelSeriesRival3WirelessV2HidClient_setPollingRate @ 117
fn v_SteelSeriesRival3WirelessV2HidClient_setPollingRate_37(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_pollingRateHz_38=Cell::new(U);
store(&v_pollingRateHz_38,arg(args,0));
{

let _=c.wait(c.method(this,S("commit"),&[c.call(c.load("m_steelseries_rival_3_wireless_v2",super::m_steelseries_rival_3_wireless_v2::init,"steelseriesRival3WirelessV2EncodePollingRate")?,U,&[v_pollingRateHz_38.get()])?])?)?;
let _={let obj=this;let key=S("pollingRateHz");c.set(obj,key,v_pollingRateHz_38.get())?};
return Ok(v_pollingRateHz_38.get());
}
Ok(U)
}
// SteelSeriesRival3WirelessV2HidClient_setButtonsMapping @ 122
fn v_SteelSeriesRival3WirelessV2HidClient_setButtonsMapping_39(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_mapping_40=Cell::new(U);
store(&v_mapping_40,arg(args,0));
{

let _=c.wait(c.method(this,S("commit"),&[c.call(c.load("m_steelseries_rival_3_wireless_v2",super::m_steelseries_rival_3_wireless_v2::init,"steelseriesRival3WirelessV2EncodeButtonsMapping")?,U,&[v_mapping_40.get()])?])?)?;
}
Ok(U)
}
// SteelSeriesRival3WirelessV2HidClient_setWheelMapping @ 125
fn v_SteelSeriesRival3WirelessV2HidClient_setWheelMapping_41(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_mapping_42=Cell::new(U);
store(&v_mapping_42,arg(args,0));
{

let _=c.wait(c.method(this,S("commit"),&[c.call(c.load("m_steelseries_rival_3_wireless_v2",super::m_steelseries_rival_3_wireless_v2::init,"steelseriesRival3WirelessV2EncodeWheelMapping")?,U,&[v_mapping_42.get()])?])?)?;
}
Ok(U)
}
// SteelSeriesRival3WirelessV2HidClient_probeBattery @ 133
fn v_SteelSeriesRival3WirelessV2HidClient_probeBattery_43(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_payload_44=Cell::new(U);
store(&v_payload_44,c.wait(c.method(this,S("awaitResponse"),&[c.call(c.load("m_steelseries_rival_3_wireless_v2",super::m_steelseries_rival_3_wireless_v2::init,"steelseriesRival3WirelessV2BatteryQuery")?,U,&[])?])?)?);
if c.truth(B(!c.truth(v_payload_44.get()))){{

return Err(c.new_(c.global("Error"),&[S("The Rival 3 Wireless Gen 2 did not answer on this interface. Close SteelSeries GG (and the SteelSeriesEngine service); if it still does not answer, add the device again and choose another entry.")])?);
}}
return Ok(c.call(c.load("m_steelseries_rival_3_wireless_v2",super::m_steelseries_rival_3_wireless_v2::init,"steelseriesRival3WirelessV2DecodeBattery")?,U,&[v_payload_44.get()])?);
}
Ok(U)
}
// SteelSeriesRival3WirelessV2HidClient_probeFirmware @ 141
fn v_SteelSeriesRival3WirelessV2HidClient_probeFirmware_45(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_payload_46=Cell::new(U);
store(&v_payload_46,c.wait(c.method(this,S("awaitResponse"),&[c.call(c.load("m_steelseries_rival_3_wireless_v2",super::m_steelseries_rival_3_wireless_v2::init,"steelseriesRival3WirelessV2FirmwareQuery")?,U,&[])?])?)?);
if c.truth(B(!c.truth(v_payload_46.get()))){{

return Err(c.new_(c.global("Error"),&[S("The Rival 3 Wireless Gen 2 did not answer the firmware query on this interface.")])?);
}}
return Ok(c.call(c.load("m_steelseries_rival_3_wireless_v2",super::m_steelseries_rival_3_wireless_v2::init,"steelseriesRival3WirelessV2DecodeFirmware")?,U,&[v_payload_46.get()])?);
}
Ok(U)
}
// callback @ 151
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
// callback @ 156
fn v_callback_56(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_finish_53=caps[0];


Ok(c.call(c.val(v_finish_53),U,&[Null])?)
}
// callback @ 149
fn v_callback_50(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_resolve_51=c.slot(U);
c.assign(v_resolve_51,arg(args,0));
{
let v_timer_52=c.slot(U);
let v_finish_53=c.slot(U);
c.assign(v_timer_52,U);
c.assign(v_finish_53,c.func(v_callback_54,false,Some(this),&[v_timer_52,v_finish_53,v_resolve_51]));
let _={c.assign(v_timer_52,c.call(c.global("setTimeout"),U,&[c.func(v_callback_56,false,Some(this),&[v_finish_53]),c.load("m_drivers_steelseries_rival_3_wireless_v2_hid",super::m_drivers_steelseries_rival_3_wireless_v2_hid::init,"RESPONSE_TIMEOUT_MS")?])?)};
let _=c.method(c.get(this,S("inputWaiters"))?,S("add"),&[c.val(v_finish_53)])?;
}
Ok(U)
}
// SteelSeriesRival3WirelessV2HidClient_awaitResponse @ 148
fn v_SteelSeriesRival3WirelessV2HidClient_awaitResponse_47(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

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
// SteelSeriesRival3WirelessV2HidClient_requireStage @ 162
fn v_SteelSeriesRival3WirelessV2HidClient_requireStage_57(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_stage_58=Cell::new(U);
store(&v_stage_58,arg(args,0));
{

if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_stage_58.get()])?));if !c.truth(left){B(c.cmp(v_stage_58.get(),D(0.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_stage_58.get(),c.load("m_steelseries_rival_3_wireless_v2",super::m_steelseries_rival_3_wireless_v2::init,"RIVAL3_WIRELESS_V2_MAX_DPI_PRESETS")?)>=0.0)}else{left}}){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("The Rival 3 Wireless Gen 2 holds "),c.load("m_steelseries_rival_3_wireless_v2",super::m_steelseries_rival_3_wireless_v2::init,"RIVAL3_WIRELESS_V2_MAX_DPI_PRESETS")?,S(" DPI stages.")])])?);
}}
}
Ok(U)
}
// callback @ 170
fn v_callback_63(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_report_62=caps[0];
let v_stages_60=caps[1];
let v_activeStage_61=caps[2];


{

let _=c.wait(c.method(this,S("open"),&[])?)?;
let _=c.wait(c.method(this,S("write"),&[c.val(v_report_62)])?)?;
let _=c.wait(c.method(this,S("delay"),&[c.load("m_drivers_steelseries_rival_3_wireless_v2_hid",super::m_drivers_steelseries_rival_3_wireless_v2_hid::init,"COMMAND_DELAY_MS")?])?)?;
let _=c.wait(c.method(this,S("write"),&[c.call(c.load("m_steelseries_rival_3_wireless_v2",super::m_steelseries_rival_3_wireless_v2::init,"steelseriesRival3WirelessV2SaveCommand")?,U,&[])?])?)?;
let _={let obj=this;let key=S("dpiStages");c.set(obj,key,c.list(&{let mut v_v_64=Vec::new();v_v_64.extend(c.items(c.val(v_stages_60))?);v_v_64}))?};
let _={let obj=this;let key=S("activeDpiStage");c.set(obj,key,c.val(v_activeStage_61))?};
}
Ok(U)
}
// SteelSeriesRival3WirelessV2HidClient_writePresets @ 167
fn v_SteelSeriesRival3WirelessV2HidClient_writePresets_59(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_stages_60=c.slot(U);
let v_activeStage_61=c.slot(U);
c.assign(v_stages_60,arg(args,0));
c.assign(v_activeStage_61,arg(args,1));
{
let v_report_62=c.slot(U);
let _=c.method(this,S("requireStage"),&[c.val(v_activeStage_61)])?;
c.assign(v_report_62,c.call(c.load("m_steelseries_rival_3_wireless_v2",super::m_steelseries_rival_3_wireless_v2::init,"steelseriesRival3WirelessV2EncodeDpiPresets")?,U,&[c.val(v_stages_60),c.val(v_activeStage_61)])?);
let _=c.wait(c.method(this,S("run"),&[c.func(v_callback_63,true,Some(this),&[v_report_62,v_stages_60,v_activeStage_61])])?)?;
}
Ok(U)
}
// callback @ 180
fn v_callback_67(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_report_66=caps[0];


{

let _=c.wait(c.method(this,S("open"),&[])?)?;
let _=c.wait(c.method(this,S("write"),&[c.val(v_report_66)])?)?;
let _=c.wait(c.method(this,S("delay"),&[c.load("m_drivers_steelseries_rival_3_wireless_v2_hid",super::m_drivers_steelseries_rival_3_wireless_v2_hid::init,"COMMAND_DELAY_MS")?])?)?;
let _=c.wait(c.method(this,S("write"),&[c.call(c.load("m_steelseries_rival_3_wireless_v2",super::m_steelseries_rival_3_wireless_v2::init,"steelseriesRival3WirelessV2SaveCommand")?,U,&[])?])?)?;
}
Ok(U)
}
// SteelSeriesRival3WirelessV2HidClient_commit @ 179
fn v_SteelSeriesRival3WirelessV2HidClient_commit_65(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_report_66=c.slot(U);
c.assign(v_report_66,arg(args,0));
{

let _=c.wait(c.method(this,S("run"),&[c.func(v_callback_67,true,Some(this),&[v_report_66])])?)?;
}
Ok(U)
}
// SteelSeriesRival3WirelessV2HidClient_write @ 187
fn v_SteelSeriesRival3WirelessV2HidClient_write_68(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_payload_69=Cell::new(U);
store(&v_payload_69,arg(args,0));
{

let _=c.wait(c.method(c.get(this,S("device"))?,S("sendReport"),&[c.load("m_steelseries_rival_3_wireless_v2",super::m_steelseries_rival_3_wireless_v2::init,"RIVAL3_WIRELESS_V2_REPORT_ID")?,c.get(v_payload_69.get(),S("buffer"))?])?)?;
}
Ok(U)
}
// callback @ 191
fn v_callback_72(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_milliseconds_71=caps[0];
let v_resolve_73=Cell::new(U);
store(&v_resolve_73,arg(args,0));
Ok(c.call(c.global("setTimeout"),U,&[v_resolve_73.get(),c.val(v_milliseconds_71)])?)
}
// SteelSeriesRival3WirelessV2HidClient_delay @ 190
fn v_SteelSeriesRival3WirelessV2HidClient_delay_70(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_milliseconds_71=c.slot(U);
c.assign(v_milliseconds_71,arg(args,0));
{

return Ok(c.new_(c.global("Promise"),&[c.func(v_callback_72,false,Some(this),&[v_milliseconds_71])])?);
}
Ok(U)
}
// callback @ 195
fn v_callback_77(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(U)
}
// callback @ 195
fn v_callback_78(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(U)
}
// SteelSeriesRival3WirelessV2HidClient_run @ 193
fn v_SteelSeriesRival3WirelessV2HidClient_run_74(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_operation_75=Cell::new(U);
store(&v_operation_75,arg(args,0));
{
let v_result_76=Cell::new(U);
store(&v_result_76,c.method(c.get(this,S("queue"))?,S("then"),&[v_operation_75.get(),v_operation_75.get()])?);
let _={let obj=this;let key=S("queue");c.set(obj,key,c.method(v_result_76.get(),S("then"),&[c.func(v_callback_77,false,Some(this),&[]),c.func(v_callback_78,false,Some(this),&[])])?)?};
return Ok(c.wait(v_result_76.get())?);
}
Ok(U)
}
// callback @ 31
fn v_callback_80(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_dpi_81=Cell::new(U);
store(&v_dpi_81,arg(args,0));
Ok(c.obj(&[(S("x"),v_dpi_81.get()),
(S("y"),v_dpi_81.get())]))
}
// callback @ 34
fn v_callback_82(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_event_83=Cell::new(U);
store(&v_event_83,arg(args,0));
{
let v_payload_84=Cell::new(U);
store(&v_payload_84,c.new_(c.global("Uint8Array"),&[c.method(c.get(c.get(v_event_83.get(),S("data"))?,S("buffer"))?,S("slice"),&[c.get(c.get(v_event_83.get(),S("data"))?,S("byteOffset"))?,c.add(c.get(c.get(v_event_83.get(),S("data"))?,S("byteOffset"))?,c.get(c.get(v_event_83.get(),S("data"))?,S("byteLength"))?)])?])?);
{'v_loop_85: for elem in c.items(c.list(&{let mut v_v_87=Vec::new();v_v_87.extend(c.items(c.get(this,S("inputWaiters"))?)?);v_v_87}))?{c.step()?;let v_finish_86=Cell::new(U);store(&v_finish_86,elem);'v_loop_85_next: {let _=c.call(v_finish_86.get(),U,&[v_payload_84.get()])?;}}}
}
Ok(U)
}
// SteelSeriesRival3WirelessV2HidClient_fields @ 0
fn v_SteelSeriesRival3WirelessV2HidClient_fields_79(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

let _={let obj=this;let key=S("device");c.set(obj,key,U)?};
let _={let obj=this;let key=S("queue");c.set(obj,key,c.method(c.global("Promise"),S("resolve"),&[])?)?};
let _={let obj=this;let key=S("listenerAttached");c.set(obj,key,B(false))?};
let _={let obj=this;let key=S("inputWaiters");c.set(obj,key,c.new_(c.global("Set"),&[])?)?};
let _={let obj=this;let key=S("dpiStages");c.set(obj,key,c.method(c.load("m_steelseries_rival_3_wireless_v2",super::m_steelseries_rival_3_wireless_v2::init,"RIVAL3_WIRELESS_V2_DEFAULT_DPI_PRESETS")?,S("map"),&[c.func(v_callback_80,false,Some(this),&[])])?)?};
let _={let obj=this;let key=S("activeDpiStage");c.set(obj,key,D(0.0))?};
let _={let obj=this;let key=S("pollingRateHz");c.set(obj,key,c.load("m_steelseries_rival_3_wireless_v2",super::m_steelseries_rival_3_wireless_v2::init,"RIVAL3_WIRELESS_V2_DEFAULT_POLLING_RATE")?)?};
let _={let obj=this;let key=S("onInputReport");c.set(obj,key,c.func(v_callback_82,false,Some(this),&[]))?};
}
Ok(U)
}
