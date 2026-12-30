// Native Rust port of @openmouse/protocol 0.92.0. AGPL-3.0-or-later. See tools/translate.mjs.
// drivers/steelseries/aerox-3-wireless-gen2-hid.js
use crate::*;
pub(super) fn init(c:&Ctx)->R{
let this=U;
c.define("m_drivers_steelseries_aerox_3_wireless_gen2_hid","COMMAND_DELAY_MS",D(50.0));
c.define("m_drivers_steelseries_aerox_3_wireless_gen2_hid","RESPONSE_TIMEOUT_MS",D(500.0));
c.define("m_drivers_steelseries_aerox_3_wireless_gen2_hid","DEFAULT_LIFT_OFF_DISTANCE",D(0.0));
c.define("m_drivers_steelseries_aerox_3_wireless_gen2_hid","SteelSeriesAerox3WirelessGen2HidClient",{let class=c.class("SteelSeriesAerox3WirelessGen2HidClient",U,c.func(v_SteelSeriesAerox3WirelessGen2HidClient_fields_77,false,None,&[]),c.func(v_SteelSeriesAerox3WirelessGen2HidClient_constructor_1,false,None,&[]),&[(true,false,"isSupported",c.func(v_SteelSeriesAerox3WirelessGen2HidClient_isSupported_3,false,None,&[])),
(false,true,"pollIntervalMs",c.func(v_SteelSeriesAerox3WirelessGen2HidClient_pollIntervalMs_6,false,None,&[])),
(false,true,"supportedPollingRates",c.func(v_SteelSeriesAerox3WirelessGen2HidClient_supportedPollingRates_7,false,None,&[])),
(false,false,"getDpiOptions",c.func(v_SteelSeriesAerox3WirelessGen2HidClient_getDpiOptions_9,false,None,&[])),
(false,false,"open",c.func(v_SteelSeriesAerox3WirelessGen2HidClient_open_10,true,None,&[])),
(false,false,"close",c.func(v_SteelSeriesAerox3WirelessGen2HidClient_close_11,true,None,&[])),
(false,false,"readStatus",c.func(v_SteelSeriesAerox3WirelessGen2HidClient_readStatus_12,true,None,&[])),
(false,false,"setDpi",c.func(v_SteelSeriesAerox3WirelessGen2HidClient_setDpi_22,true,None,&[])),
(false,false,"setDpiStageValue",c.func(v_SteelSeriesAerox3WirelessGen2HidClient_setDpiStageValue_24,true,None,&[])),
(false,false,"setActiveDpiStage",c.func(v_SteelSeriesAerox3WirelessGen2HidClient_setActiveDpiStage_31,true,None,&[])),
(false,false,"setDpiStages",c.func(v_SteelSeriesAerox3WirelessGen2HidClient_setDpiStages_33,true,None,&[])),
(false,false,"setPollingRate",c.func(v_SteelSeriesAerox3WirelessGen2HidClient_setPollingRate_37,true,None,&[])),
(false,false,"setButtonsMapping",c.func(v_SteelSeriesAerox3WirelessGen2HidClient_setButtonsMapping_39,true,None,&[])),
(false,false,"probeBattery",c.func(v_SteelSeriesAerox3WirelessGen2HidClient_probeBattery_41,true,None,&[])),
(false,false,"probeFirmware",c.func(v_SteelSeriesAerox3WirelessGen2HidClient_probeFirmware_43,true,None,&[])),
(false,false,"awaitResponse",c.func(v_SteelSeriesAerox3WirelessGen2HidClient_awaitResponse_45,true,None,&[])),
(false,false,"requireStage",c.func(v_SteelSeriesAerox3WirelessGen2HidClient_requireStage_55,false,None,&[])),
(false,false,"writePresets",c.func(v_SteelSeriesAerox3WirelessGen2HidClient_writePresets_57,true,None,&[])),
(false,false,"commit",c.func(v_SteelSeriesAerox3WirelessGen2HidClient_commit_63,true,None,&[])),
(false,false,"write",c.func(v_SteelSeriesAerox3WirelessGen2HidClient_write_66,true,None,&[])),
(false,false,"delay",c.func(v_SteelSeriesAerox3WirelessGen2HidClient_delay_68,false,None,&[])),
(false,false,"run",c.func(v_SteelSeriesAerox3WirelessGen2HidClient_run_72,true,None,&[]))]);class});
Ok(U)
}
// SteelSeriesAerox3WirelessGen2HidClient_constructor @ 47
fn v_SteelSeriesAerox3WirelessGen2HidClient_constructor_1(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_2=Cell::new(U);
store(&v_device_2,arg(args,0));
{

let _={let obj=this;let key=S("device");c.set(obj,key,v_device_2.get())?};
let _={let obj=this;let key=S("wireless");c.set(obj,key,B(!c.eq(c.get(v_device_2.get(),S("productId"))?,D(6290.0))))?};
}
Ok(U)
}
// SteelSeriesAerox3WirelessGen2HidClient_isSupported @ 51
fn v_SteelSeriesAerox3WirelessGen2HidClient_isSupported_3(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_4=Cell::new(U);
store(&v_device_4,arg(args,0));
{

if c.truth(B(!c.eq(c.get(v_device_4.get(),S("vendorId"))?,c.load("m_steelseries_devices",super::m_steelseries_devices::init,"STEELSERIES_VENDOR_ID")?))){return Ok(B(false));}
return Ok(B(c.eq('v_opt_5: {c.get({let optional=c.method(c.load("m_steelseries_devices",super::m_steelseries_devices::init,"STEELSERIES_PRODUCTS")?,S("get"),&[c.get(v_device_4.get(),S("productId"))?])?;if optional.nil(){break 'v_opt_5 U;}optional},S("family"))?},S("aerox3-wireless-gen2"))));
}
Ok(U)
}
// SteelSeriesAerox3WirelessGen2HidClient_pollIntervalMs @ 56
fn v_SteelSeriesAerox3WirelessGen2HidClient_pollIntervalMs_6(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(D(30000.0));
}
Ok(U)
}
// SteelSeriesAerox3WirelessGen2HidClient_supportedPollingRates @ 57
fn v_SteelSeriesAerox3WirelessGen2HidClient_supportedPollingRates_7(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.list(&{let mut v_v_8=Vec::new();v_v_8.extend(c.items(c.load("m_steelseries_aerox_3_wireless_gen2",super::m_steelseries_aerox_3_wireless_gen2::init,"AEROX3_WIRELESS_GEN2_POLLING_RATES")?)?);v_v_8}));
}
Ok(U)
}
// SteelSeriesAerox3WirelessGen2HidClient_getDpiOptions @ 58
fn v_SteelSeriesAerox3WirelessGen2HidClient_getDpiOptions_9(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.call(c.load("m_steelseries_aerox_3_wireless_gen2",super::m_steelseries_aerox_3_wireless_gen2::init,"steelseriesAerox3WirelessGen2DpiOptions")?,U,&[])?);
}
Ok(U)
}
// SteelSeriesAerox3WirelessGen2HidClient_open @ 59
fn v_SteelSeriesAerox3WirelessGen2HidClient_open_10(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

if c.truth(B(!c.truth(c.get(c.get(this,S("device"))?,S("opened"))?))){let _=c.wait(c.method(c.get(this,S("device"))?,S("open"),&[])?)?;}
if c.truth(B(!c.truth(c.get(this,S("listenerAttached"))?))){{

let _=c.method(c.get(this,S("device"))?,S("addEventListener"),&[S("inputreport"),c.get(this,S("onInputReport"))?])?;
let _={let obj=this;let key=S("listenerAttached");c.set(obj,key,B(true))?};
}}
}
Ok(U)
}
// SteelSeriesAerox3WirelessGen2HidClient_close @ 67
fn v_SteelSeriesAerox3WirelessGen2HidClient_close_11(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

if c.truth(c.get(this,S("listenerAttached"))?){{

let _=c.method(c.get(this,S("device"))?,S("removeEventListener"),&[S("inputreport"),c.get(this,S("onInputReport"))?])?;
let _={let obj=this;let key=S("listenerAttached");c.set(obj,key,B(false))?};
}}
if c.truth(c.get(c.get(this,S("device"))?,S("opened"))?){let _=c.wait(c.method(c.get(this,S("device"))?,S("close"),&[])?)?;}
}
Ok(U)
}
// callback @ 76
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
store(&v_name_17,{let left='v_opt_19: {{let recv=c.get(c.get(this,S("device"))?,S("productName"))?;if recv.nil(){break 'v_opt_19 U;}c.method(recv,S("trim"),&[])?}};if !c.truth(left){c.concat(&[S("SteelSeries "),{let left='v_opt_20: {c.get({let optional=v_product_16.get();if optional.nil(){break 'v_opt_20 U;}optional},S("model"))?};if left.nil(){S("Aerox 3 Wireless Gen 2")}else{left}},S("")])}else{left}});
store(&v_active_18,c.get(c.get(this,S("dpiStages"))?,c.get(this,S("activeDpiStage"))?)?);
return Ok(c.obj(&[(S("brand"),S("SteelSeries")),
(S("name"),v_name_17.get()),
(S("ui"),c.literal("{\"family\":\"steelseries-aerox3-wireless-gen2\",\"settingsReady\":true,\"valuesVerified\":false,\"hideUnsupportedPollingRates\":true,\"hideProcessingCard\":true,\"pollingNote\":\"The Aerox 3 Wireless Gen 2 cannot report its current DPI or polling rate; values shown are the last written by this app, or assumed defaults.\",\"defaultDisplayName\":\"SteelSeries Aerox 3 Wireless Gen 2\"}")?),
(S("batteryPercent"),c.get(v_battery_14.get(),S("level"))?),
(S("batteryState"),S("Unknown")),
(S("dpi"),{let left='v_opt_21: {c.get({let optional=v_active_18.get();if optional.nil(){break 'v_opt_21 U;}optional},S("x"))?};if left.nil(){c.get(c.load("m_steelseries_aerox_3_wireless_gen2",super::m_steelseries_aerox_3_wireless_gen2::init,"AEROX3_WIRELESS_GEN2_DEFAULT_DPI_PRESETS")?,D(0.0))?}else{left}}),
(S("pollingRateHz"),c.get(this,S("pollingRateHz"))?),
(S("supportedPollingRates"),c.get(this,S("supportedPollingRates"))?),
(S("activeProfile"),Null),
(S("connectionType"),S("Wireless")),
(S("liftOffDistance"),Null),
(S("firmware"),c.list(&[v_firmware_15.get()]))]));
}
Ok(U)
}
// SteelSeriesAerox3WirelessGen2HidClient_readStatus @ 75
fn v_SteelSeriesAerox3WirelessGen2HidClient_readStatus_12(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.wait(c.method(this,S("run"),&[c.func(v_callback_13,true,Some(this),&[])])?)?);
}
Ok(U)
}
// SteelSeriesAerox3WirelessGen2HidClient_setDpi @ 108
fn v_SteelSeriesAerox3WirelessGen2HidClient_setDpi_22(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_dpi_23=Cell::new(U);
store(&v_dpi_23,arg(args,0));
{

let _=c.wait(c.method(this,S("setDpiStageValue"),&[c.get(this,S("activeDpiStage"))?,c.obj(&[(S("x"),v_dpi_23.get()),
(S("y"),v_dpi_23.get()),
(S("liftOffDistance"),c.load("m_drivers_steelseries_aerox_3_wireless_gen2_hid",super::m_drivers_steelseries_aerox_3_wireless_gen2_hid::init,"DEFAULT_LIFT_OFF_DISTANCE")?)])])?)?;
return Ok(v_dpi_23.get());
}
Ok(U)
}
// callback @ 114
fn v_callback_28(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_stage_25=caps[0];
let v_preset_26=caps[1];
let v_value_29=Cell::new(U);
let v_index_30=Cell::new(U);
store(&v_value_29,arg(args,0));
store(&v_index_30,arg(args,1));
Ok({if c.truth(B(c.eq(v_index_30.get(),c.val(v_stage_25)))){c.val(v_preset_26)}else{v_value_29.get()}})
}
// SteelSeriesAerox3WirelessGen2HidClient_setDpiStageValue @ 112
fn v_SteelSeriesAerox3WirelessGen2HidClient_setDpiStageValue_24(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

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
// SteelSeriesAerox3WirelessGen2HidClient_setActiveDpiStage @ 118
fn v_SteelSeriesAerox3WirelessGen2HidClient_setActiveDpiStage_31(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_stage_32=Cell::new(U);
store(&v_stage_32,arg(args,0));
{

let _=c.method(this,S("requireStage"),&[v_stage_32.get()])?;
let _=c.wait(c.method(this,S("writePresets"),&[c.get(this,S("dpiStages"))?,v_stage_32.get()])?)?;
return Ok(v_stage_32.get());
}
Ok(U)
}
// SteelSeriesAerox3WirelessGen2HidClient_setDpiStages @ 123
fn v_SteelSeriesAerox3WirelessGen2HidClient_setDpiStages_33(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_stages_34=Cell::new(U);
let v_activeStage_35=Cell::new(U);
store(&v_stages_34,arg(args,0));
let v_v_36=arg(args,1);store(&v_activeStage_35,if v_v_36.undef(){D(0.0)}else{v_v_36});
{

let _=c.wait(c.method(this,S("writePresets"),&[v_stages_34.get(),v_activeStage_35.get()])?)?;
}
Ok(U)
}
// SteelSeriesAerox3WirelessGen2HidClient_setPollingRate @ 126
fn v_SteelSeriesAerox3WirelessGen2HidClient_setPollingRate_37(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_pollingRateHz_38=Cell::new(U);
store(&v_pollingRateHz_38,arg(args,0));
{

let _=c.wait(c.method(this,S("commit"),&[c.call(c.load("m_steelseries_aerox_3_wireless_gen2",super::m_steelseries_aerox_3_wireless_gen2::init,"steelseriesAerox3WirelessGen2EncodePollingRateSingle")?,U,&[v_pollingRateHz_38.get(),c.get(this,S("wireless"))?])?])?)?;
let _={let obj=this;let key=S("pollingRateHz");c.set(obj,key,v_pollingRateHz_38.get())?};
return Ok(v_pollingRateHz_38.get());
}
Ok(U)
}
// SteelSeriesAerox3WirelessGen2HidClient_setButtonsMapping @ 131
fn v_SteelSeriesAerox3WirelessGen2HidClient_setButtonsMapping_39(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_mapping_40=Cell::new(U);
store(&v_mapping_40,arg(args,0));
{

let _=c.wait(c.method(this,S("commit"),&[c.call(c.load("m_steelseries_aerox_3_wireless_gen2",super::m_steelseries_aerox_3_wireless_gen2::init,"steelseriesAerox3WirelessGen2EncodeButtonsMapping")?,U,&[v_mapping_40.get(),c.get(this,S("wireless"))?])?])?)?;
}
Ok(U)
}
// SteelSeriesAerox3WirelessGen2HidClient_probeBattery @ 139
fn v_SteelSeriesAerox3WirelessGen2HidClient_probeBattery_41(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_payload_42=Cell::new(U);
store(&v_payload_42,c.wait(c.method(this,S("awaitResponse"),&[c.call(c.load("m_steelseries_aerox_3_wireless_gen2",super::m_steelseries_aerox_3_wireless_gen2::init,"steelseriesAerox3WirelessGen2BatteryQuery")?,U,&[c.get(this,S("wireless"))?])?])?)?);
if c.truth(B(!c.truth(v_payload_42.get()))){{

return Err(c.new_(c.global("Error"),&[S("The Aerox 3 Wireless Gen 2 did not answer on this interface. Close SteelSeries GG (and the SteelSeriesEngine service); if it still does not answer, add the device again and choose another entry.")])?);
}}
return Ok(c.call(c.load("m_steelseries_aerox_3_wireless_gen2",super::m_steelseries_aerox_3_wireless_gen2::init,"steelseriesAerox3WirelessGen2DecodeBattery")?,U,&[v_payload_42.get()])?);
}
Ok(U)
}
// SteelSeriesAerox3WirelessGen2HidClient_probeFirmware @ 147
fn v_SteelSeriesAerox3WirelessGen2HidClient_probeFirmware_43(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_payload_44=Cell::new(U);
store(&v_payload_44,c.wait(c.method(this,S("awaitResponse"),&[c.call(c.load("m_steelseries_aerox_3_wireless_gen2",super::m_steelseries_aerox_3_wireless_gen2::init,"steelseriesAerox3WirelessGen2FirmwareQuery")?,U,&[c.get(this,S("wireless"))?])?])?)?);
if c.truth(B(!c.truth(v_payload_44.get()))){{

return Err(c.new_(c.global("Error"),&[S("The Aerox 3 Wireless Gen 2 did not answer the firmware query on this interface.")])?);
}}
return Ok(c.call(c.load("m_steelseries_aerox_3_wireless_gen2",super::m_steelseries_aerox_3_wireless_gen2::init,"steelseriesAerox3WirelessGen2DecodeFirmware")?,U,&[v_payload_44.get()])?);
}
Ok(U)
}
// callback @ 157
fn v_callback_52(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_timer_50=caps[0];
let v_finish_51=caps[1];
let v_resolve_49=caps[2];
let v_payload_53=Cell::new(U);
store(&v_payload_53,arg(args,0));
{

let _=c.call(c.global("clearTimeout"),U,&[c.val(v_timer_50)])?;
let _=c.method(c.get(this,S("inputWaiters"))?,S("delete"),&[c.val(v_finish_51)])?;
let _=c.call(c.val(v_resolve_49),U,&[v_payload_53.get()])?;
}
Ok(U)
}
// callback @ 162
fn v_callback_54(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_finish_51=caps[0];


Ok(c.call(c.val(v_finish_51),U,&[Null])?)
}
// callback @ 155
fn v_callback_48(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_resolve_49=c.slot(U);
c.assign(v_resolve_49,arg(args,0));
{
let v_timer_50=c.slot(U);
let v_finish_51=c.slot(U);
c.assign(v_timer_50,U);
c.assign(v_finish_51,c.func(v_callback_52,false,Some(this),&[v_timer_50,v_finish_51,v_resolve_49]));
let _={c.assign(v_timer_50,c.call(c.global("setTimeout"),U,&[c.func(v_callback_54,false,Some(this),&[v_finish_51]),c.load("m_drivers_steelseries_aerox_3_wireless_gen2_hid",super::m_drivers_steelseries_aerox_3_wireless_gen2_hid::init,"RESPONSE_TIMEOUT_MS")?])?)};
let _=c.method(c.get(this,S("inputWaiters"))?,S("add"),&[c.val(v_finish_51)])?;
}
Ok(U)
}
// SteelSeriesAerox3WirelessGen2HidClient_awaitResponse @ 154
fn v_SteelSeriesAerox3WirelessGen2HidClient_awaitResponse_45(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_query_46=Cell::new(U);
store(&v_query_46,arg(args,0));
{
let v_response_47=Cell::new(U);
store(&v_response_47,c.new_(c.global("Promise"),&[c.func(v_callback_48,false,Some(this),&[])])?);
let _=c.wait(c.method(this,S("write"),&[v_query_46.get()])?)?;
return Ok(c.wait(v_response_47.get())?);
}
Ok(U)
}
// SteelSeriesAerox3WirelessGen2HidClient_requireStage @ 168
fn v_SteelSeriesAerox3WirelessGen2HidClient_requireStage_55(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_stage_56=Cell::new(U);
store(&v_stage_56,arg(args,0));
{

if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_stage_56.get()])?));if !c.truth(left){B(c.cmp(v_stage_56.get(),D(0.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_stage_56.get(),c.load("m_steelseries_aerox_3_wireless_gen2",super::m_steelseries_aerox_3_wireless_gen2::init,"AEROX3_WIRELESS_GEN2_MAX_DPI_PRESETS")?)>=0.0)}else{left}}){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("The Aerox 3 Wireless Gen 2 holds "),c.load("m_steelseries_aerox_3_wireless_gen2",super::m_steelseries_aerox_3_wireless_gen2::init,"AEROX3_WIRELESS_GEN2_MAX_DPI_PRESETS")?,S(" DPI stages.")])])?);
}}
}
Ok(U)
}
// callback @ 176
fn v_callback_61(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_report_60=caps[0];
let v_stages_58=caps[1];
let v_activeStage_59=caps[2];


{

let _=c.wait(c.method(this,S("open"),&[])?)?;
let _=c.wait(c.method(this,S("write"),&[c.val(v_report_60)])?)?;
let _=c.wait(c.method(this,S("delay"),&[c.load("m_drivers_steelseries_aerox_3_wireless_gen2_hid",super::m_drivers_steelseries_aerox_3_wireless_gen2_hid::init,"COMMAND_DELAY_MS")?])?)?;
let _=c.wait(c.method(this,S("write"),&[c.call(c.load("m_steelseries_aerox_3_wireless_gen2",super::m_steelseries_aerox_3_wireless_gen2::init,"steelseriesAerox3WirelessGen2SaveCommand")?,U,&[c.get(this,S("wireless"))?])?])?)?;
let _={let obj=this;let key=S("dpiStages");c.set(obj,key,c.list(&{let mut v_v_62=Vec::new();v_v_62.extend(c.items(c.val(v_stages_58))?);v_v_62}))?};
let _={let obj=this;let key=S("activeDpiStage");c.set(obj,key,c.val(v_activeStage_59))?};
}
Ok(U)
}
// SteelSeriesAerox3WirelessGen2HidClient_writePresets @ 173
fn v_SteelSeriesAerox3WirelessGen2HidClient_writePresets_57(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_stages_58=c.slot(U);
let v_activeStage_59=c.slot(U);
c.assign(v_stages_58,arg(args,0));
c.assign(v_activeStage_59,arg(args,1));
{
let v_report_60=c.slot(U);
let _=c.method(this,S("requireStage"),&[c.val(v_activeStage_59)])?;
c.assign(v_report_60,c.call(c.load("m_steelseries_aerox_3_wireless_gen2",super::m_steelseries_aerox_3_wireless_gen2::init,"steelseriesAerox3WirelessGen2EncodeDpiPresets")?,U,&[c.val(v_stages_58),c.val(v_activeStage_59),c.get(this,S("wireless"))?])?);
let _=c.wait(c.method(this,S("run"),&[c.func(v_callback_61,true,Some(this),&[v_report_60,v_stages_58,v_activeStage_59])])?)?;
}
Ok(U)
}
// callback @ 186
fn v_callback_65(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_report_64=caps[0];


{

let _=c.wait(c.method(this,S("open"),&[])?)?;
let _=c.wait(c.method(this,S("write"),&[c.val(v_report_64)])?)?;
let _=c.wait(c.method(this,S("delay"),&[c.load("m_drivers_steelseries_aerox_3_wireless_gen2_hid",super::m_drivers_steelseries_aerox_3_wireless_gen2_hid::init,"COMMAND_DELAY_MS")?])?)?;
let _=c.wait(c.method(this,S("write"),&[c.call(c.load("m_steelseries_aerox_3_wireless_gen2",super::m_steelseries_aerox_3_wireless_gen2::init,"steelseriesAerox3WirelessGen2SaveCommand")?,U,&[c.get(this,S("wireless"))?])?])?)?;
}
Ok(U)
}
// SteelSeriesAerox3WirelessGen2HidClient_commit @ 185
fn v_SteelSeriesAerox3WirelessGen2HidClient_commit_63(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_report_64=c.slot(U);
c.assign(v_report_64,arg(args,0));
{

let _=c.wait(c.method(this,S("run"),&[c.func(v_callback_65,true,Some(this),&[v_report_64])])?)?;
}
Ok(U)
}
// SteelSeriesAerox3WirelessGen2HidClient_write @ 193
fn v_SteelSeriesAerox3WirelessGen2HidClient_write_66(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_payload_67=Cell::new(U);
store(&v_payload_67,arg(args,0));
{

let _=c.wait(c.method(c.get(this,S("device"))?,S("sendReport"),&[c.load("m_steelseries_aerox_3_wireless_gen2",super::m_steelseries_aerox_3_wireless_gen2::init,"AEROX3_WIRELESS_GEN2_REPORT_ID")?,c.get(v_payload_67.get(),S("buffer"))?])?)?;
}
Ok(U)
}
// callback @ 197
fn v_callback_70(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_milliseconds_69=caps[0];
let v_resolve_71=Cell::new(U);
store(&v_resolve_71,arg(args,0));
Ok(c.call(c.global("setTimeout"),U,&[v_resolve_71.get(),c.val(v_milliseconds_69)])?)
}
// SteelSeriesAerox3WirelessGen2HidClient_delay @ 196
fn v_SteelSeriesAerox3WirelessGen2HidClient_delay_68(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_milliseconds_69=c.slot(U);
c.assign(v_milliseconds_69,arg(args,0));
{

return Ok(c.new_(c.global("Promise"),&[c.func(v_callback_70,false,Some(this),&[v_milliseconds_69])])?);
}
Ok(U)
}
// callback @ 201
fn v_callback_75(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(U)
}
// callback @ 201
fn v_callback_76(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(U)
}
// SteelSeriesAerox3WirelessGen2HidClient_run @ 199
fn v_SteelSeriesAerox3WirelessGen2HidClient_run_72(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_operation_73=Cell::new(U);
store(&v_operation_73,arg(args,0));
{
let v_result_74=Cell::new(U);
store(&v_result_74,c.method(c.get(this,S("queue"))?,S("then"),&[v_operation_73.get(),v_operation_73.get()])?);
let _={let obj=this;let key=S("queue");c.set(obj,key,c.method(v_result_74.get(),S("then"),&[c.func(v_callback_75,false,Some(this),&[]),c.func(v_callback_76,false,Some(this),&[])])?)?};
return Ok(c.wait(v_result_74.get())?);
}
Ok(U)
}
// callback @ 35
fn v_callback_78(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_dpi_79=Cell::new(U);
store(&v_dpi_79,arg(args,0));
Ok(c.obj(&[(S("x"),v_dpi_79.get()),
(S("y"),v_dpi_79.get()),
(S("liftOffDistance"),c.load("m_drivers_steelseries_aerox_3_wireless_gen2_hid",super::m_drivers_steelseries_aerox_3_wireless_gen2_hid::init,"DEFAULT_LIFT_OFF_DISTANCE")?)]))
}
// callback @ 42
fn v_callback_80(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_event_81=Cell::new(U);
store(&v_event_81,arg(args,0));
{
let v_payload_82=Cell::new(U);
store(&v_payload_82,c.new_(c.global("Uint8Array"),&[c.method(c.get(c.get(v_event_81.get(),S("data"))?,S("buffer"))?,S("slice"),&[c.get(c.get(v_event_81.get(),S("data"))?,S("byteOffset"))?,c.add(c.get(c.get(v_event_81.get(),S("data"))?,S("byteOffset"))?,c.get(c.get(v_event_81.get(),S("data"))?,S("byteLength"))?)])?])?);
{'v_loop_83: for elem in c.items(c.list(&{let mut v_v_85=Vec::new();v_v_85.extend(c.items(c.get(this,S("inputWaiters"))?)?);v_v_85}))?{c.step()?;let v_finish_84=Cell::new(U);store(&v_finish_84,elem);'v_loop_83_next: {let _=c.call(v_finish_84.get(),U,&[v_payload_82.get()])?;}}}
}
Ok(U)
}
// SteelSeriesAerox3WirelessGen2HidClient_fields @ 0
fn v_SteelSeriesAerox3WirelessGen2HidClient_fields_77(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

let _={let obj=this;let key=S("device");c.set(obj,key,U)?};
let _={let obj=this;let key=S("queue");c.set(obj,key,c.method(c.global("Promise"),S("resolve"),&[])?)?};
let _={let obj=this;let key=S("listenerAttached");c.set(obj,key,B(false))?};
let _={let obj=this;let key=S("inputWaiters");c.set(obj,key,c.new_(c.global("Set"),&[])?)?};
let _={let obj=this;let key=S("wireless");c.set(obj,key,U)?};
let _={let obj=this;let key=S("dpiStages");c.set(obj,key,c.method(c.load("m_steelseries_aerox_3_wireless_gen2",super::m_steelseries_aerox_3_wireless_gen2::init,"AEROX3_WIRELESS_GEN2_DEFAULT_DPI_PRESETS")?,S("map"),&[c.func(v_callback_78,false,Some(this),&[])])?)?};
let _={let obj=this;let key=S("activeDpiStage");c.set(obj,key,D(0.0))?};
let _={let obj=this;let key=S("pollingRateHz");c.set(obj,key,c.load("m_steelseries_aerox_3_wireless_gen2",super::m_steelseries_aerox_3_wireless_gen2::init,"AEROX3_WIRELESS_GEN2_DEFAULT_POLLING_RATE")?)?};
let _={let obj=this;let key=S("onInputReport");c.set(obj,key,c.func(v_callback_80,false,Some(this),&[]))?};
}
Ok(U)
}
