// Native Rust port of @openmouse/protocol 0.92.0. AGPL-3.0-or-later. See tools/translate.mjs.
// drivers/steelseries/rival650-hid.js
use crate::*;
pub(super) fn init(c:&Ctx)->R{
let this=U;
c.define("m_drivers_steelseries_rival650_hid","isBatteryReport",c.func(v_isBatteryReport_1,false,None,&[]));
c.define("m_drivers_steelseries_rival650_hid","encodeCompleteButtonMap",c.func(v_encodeCompleteButtonMap_3,false,None,&[]));
c.define("m_drivers_steelseries_rival650_hid","COMMAND_DELAY_MS",D(50.0));
c.define("m_drivers_steelseries_rival650_hid","RESPONSE_TIMEOUT_MS",D(500.0));
c.define("m_drivers_steelseries_rival650_hid","DEFAULT_DPI",D(800.0));
c.define("m_drivers_steelseries_rival650_hid","DEFAULT_POLLING_HZ",D(1000.0));
c.define("m_drivers_steelseries_rival650_hid","SteelSeriesRival650HidClient",{let class=c.class("SteelSeriesRival650HidClient",U,c.func(v_SteelSeriesRival650HidClient_fields_110,false,None,&[]),c.func(v_SteelSeriesRival650HidClient_constructor_7,false,None,&[]),&[(true,false,"isSupported",c.func(v_SteelSeriesRival650HidClient_isSupported_9,false,None,&[])),
(false,true,"pollIntervalMs",c.func(v_SteelSeriesRival650HidClient_pollIntervalMs_12,false,None,&[])),
(false,true,"supportedPollingRates",c.func(v_SteelSeriesRival650HidClient_supportedPollingRates_13,false,None,&[])),
(false,false,"getDpiOptions",c.func(v_SteelSeriesRival650HidClient_getDpiOptions_15,false,None,&[])),
(false,false,"open",c.func(v_SteelSeriesRival650HidClient_open_16,true,None,&[])),
(false,false,"close",c.func(v_SteelSeriesRival650HidClient_close_17,true,None,&[])),
(false,false,"readStatus",c.func(v_SteelSeriesRival650HidClient_readStatus_18,true,None,&[])),
(false,false,"setDpi",c.func(v_SteelSeriesRival650HidClient_setDpi_27,true,None,&[])),
(false,false,"setPollingRate",c.func(v_SteelSeriesRival650HidClient_setPollingRate_31,true,None,&[])),
(false,false,"setLiftOffDistanceMm",c.func(v_SteelSeriesRival650HidClient_setLiftOffDistanceMm_35,true,None,&[])),
(false,false,"setSleepTimer",c.func(v_SteelSeriesRival650HidClient_setSleepTimer_39,true,None,&[])),
(false,false,"setButtonsMapping",c.func(v_SteelSeriesRival650HidClient_setButtonsMapping_43,true,None,&[])),
(false,false,"setVerifiedButtonsMapping",c.func(v_SteelSeriesRival650HidClient_setVerifiedButtonsMapping_47,true,None,&[])),
(false,false,"updateVerifiedButtonsMapping",c.func(v_SteelSeriesRival650HidClient_updateVerifiedButtonsMapping_50,true,None,&[])),
(false,false,"writeVerifiedButtonReport",c.func(v_SteelSeriesRival650HidClient_writeVerifiedButtonReport_56,true,None,&[])),
(false,false,"writeAndSaveButtons",c.func(v_SteelSeriesRival650HidClient_writeAndSaveButtons_62,true,None,&[])),
(false,false,"readButtons",c.func(v_SteelSeriesRival650HidClient_readButtons_64,true,None,&[])),
(false,false,"probeBattery",c.func(v_SteelSeriesRival650HidClient_probeBattery_86,true,None,&[])),
(false,false,"awaitResponse",c.func(v_SteelSeriesRival650HidClient_awaitResponse_88,true,None,&[])),
(false,false,"write",c.func(v_SteelSeriesRival650HidClient_write_99,true,None,&[])),
(false,false,"delay",c.func(v_SteelSeriesRival650HidClient_delay_101,false,None,&[])),
(false,false,"run",c.func(v_SteelSeriesRival650HidClient_run_105,true,None,&[]))]);class});
Ok(U)
}
// isBatteryReport @ 9
fn v_isBatteryReport_1(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_payload_2=Cell::new(U);
store(&v_payload_2,arg(args,0));
{

return Ok({let left=B(c.cmp(c.get(v_payload_2.get(),S("length"))?,D(3.0))>=0.0);if c.truth(left){B(!c.truth(c.method(c.method(v_payload_2.get(),S("subarray"),&[D(3.0)])?,S("some"),&[c.global("Boolean")])?))}else{left}});
}
Ok(U)
}
// encodeCompleteButtonMap @ 12
fn v_encodeCompleteButtonMap_3(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_mapping_4=Cell::new(U);
store(&v_mapping_4,arg(args,0));
{

{'v_loop_5: for elem in c.items(c.method(c.global("Object"),S("keys"),&[c.load("m_steelseries_rival650",super::m_steelseries_rival650::init,"RIVAL650_BUTTONS")?])?)?{c.step()?;let v_name_6=Cell::new(U);store(&v_name_6,elem);'v_loop_5_next: {{

if c.truth({let left=B(!c.truth(c.method(c.global("Object"),S("hasOwn"),&[v_mapping_4.get(),v_name_6.get()])?));if !c.truth(left){B(!c.truth(c.get(v_mapping_4.get(),v_name_6.get())?))}else{left}}){{

return Err(c.new_(c.global("Error"),&[S("A verified Rival 650 button map requires all seven assignments.")])?);
}}
}}}}
return Ok(c.call(c.load("m_steelseries_rival650",super::m_steelseries_rival650::init,"steelseriesRival650EncodeButtonsMapping")?,U,&[v_mapping_4.get()])?);
}
Ok(U)
}
// SteelSeriesRival650HidClient_constructor @ 59
fn v_SteelSeriesRival650HidClient_constructor_7(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_8=Cell::new(U);
store(&v_device_8,arg(args,0));
{

let _={let obj=this;let key=S("device");c.set(obj,key,v_device_8.get())?};
}
Ok(U)
}
// SteelSeriesRival650HidClient_isSupported @ 62
fn v_SteelSeriesRival650HidClient_isSupported_9(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_10=Cell::new(U);
store(&v_device_10,arg(args,0));
{

if c.truth(B(!c.eq(c.get(v_device_10.get(),S("vendorId"))?,c.load("m_steelseries_devices",super::m_steelseries_devices::init,"STEELSERIES_VENDOR_ID")?))){return Ok(B(false));}
return Ok(B(c.eq('v_opt_11: {c.get({let optional=c.method(c.load("m_steelseries_devices",super::m_steelseries_devices::init,"STEELSERIES_PRODUCTS")?,S("get"),&[c.get(v_device_10.get(),S("productId"))?])?;if optional.nil(){break 'v_opt_11 U;}optional},S("family"))?},S("rival650"))));
}
Ok(U)
}
// SteelSeriesRival650HidClient_pollIntervalMs @ 67
fn v_SteelSeriesRival650HidClient_pollIntervalMs_12(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(D(30000.0));
}
Ok(U)
}
// SteelSeriesRival650HidClient_supportedPollingRates @ 68
fn v_SteelSeriesRival650HidClient_supportedPollingRates_13(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.list(&{let mut v_v_14=Vec::new();v_v_14.extend(c.items(c.load("m_steelseries_rival650",super::m_steelseries_rival650::init,"RIVAL650_POLLING_RATES")?)?);v_v_14}));
}
Ok(U)
}
// SteelSeriesRival650HidClient_getDpiOptions @ 69
fn v_SteelSeriesRival650HidClient_getDpiOptions_15(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.call(c.load("m_steelseries_rival650",super::m_steelseries_rival650::init,"steelseriesRival650DpiOptions")?,U,&[])?);
}
Ok(U)
}
// SteelSeriesRival650HidClient_open @ 70
fn v_SteelSeriesRival650HidClient_open_16(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

if c.truth(B(!c.truth(c.get(c.get(this,S("device"))?,S("opened"))?))){let _=c.wait(c.method(c.get(this,S("device"))?,S("open"),&[])?)?;}
if c.truth(B(!c.truth(c.get(this,S("listenerAttached"))?))){{

let _=c.method(c.get(this,S("device"))?,S("addEventListener"),&[S("inputreport"),c.get(this,S("onInputReport"))?])?;
let _={let obj=this;let key=S("listenerAttached");c.set(obj,key,B(true))?};
}}
}
Ok(U)
}
// SteelSeriesRival650HidClient_close @ 78
fn v_SteelSeriesRival650HidClient_close_17(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

if c.truth(c.get(this,S("listenerAttached"))?){{

let _=c.method(c.get(this,S("device"))?,S("removeEventListener"),&[S("inputreport"),c.get(this,S("onInputReport"))?])?;
let _={let obj=this;let key=S("listenerAttached");c.set(obj,key,B(false))?};
}}
if c.truth(c.get(c.get(this,S("device"))?,S("opened"))?){let _=c.wait(c.method(c.get(this,S("device"))?,S("close"),&[])?)?;}
}
Ok(U)
}
// callback @ 90
fn v_callback_24(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(Null)
}
// callback @ 87
fn v_callback_19(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_battery_20=Cell::new(U);
let v_buttons_21=Cell::new(U);
let v_product_22=Cell::new(U);
let v_name_23=Cell::new(U);
let _=c.wait(c.method(this,S("open"),&[])?)?;
store(&v_battery_20,c.wait(c.method(this,S("probeBattery"),&[])?)?);
store(&v_buttons_21,c.wait(c.method(c.method(this,S("readButtons"),&[])?,S("catch"),&[c.func(v_callback_24,false,Some(this),&[])])?)?);
store(&v_product_22,c.method(c.load("m_steelseries_devices",super::m_steelseries_devices::init,"STEELSERIES_PRODUCTS")?,S("get"),&[c.get(c.get(this,S("device"))?,S("productId"))?])?);
store(&v_name_23,{let left='v_opt_25: {{let recv=c.get(c.get(this,S("device"))?,S("productName"))?;if recv.nil(){break 'v_opt_25 U;}c.method(recv,S("trim"),&[])?}};if !c.truth(left){c.concat(&[S("SteelSeries "),{let left='v_opt_26: {c.get({let optional=v_product_22.get();if optional.nil(){break 'v_opt_26 U;}optional},S("model"))?};if left.nil(){S("Rival 650 Wireless")}else{left}},S("")])}else{left}});
return Ok(c.obj(&[(S("brand"),S("SteelSeries")),
(S("name"),v_name_23.get()),
(S("ui"),c.literal("{\"family\":\"steelseries-rival650\",\"settingsReady\":true,\"valuesVerified\":false,\"hideUnsupportedPollingRates\":true,\"hideProcessingCard\":true,\"pollingNote\":\"The Rival 650 Wireless cannot report its current DPI, polling rate, or lift-off distance; values shown are the last written by this app, or assumed defaults.\",\"defaultDisplayName\":\"SteelSeries Rival 650 Wireless\"}")?),
(S("batteryPercent"),c.get(v_battery_20.get(),S("level"))?),
(S("batteryState"),{if c.truth(c.get(v_battery_20.get(),S("isCharging"))?){S("Charging")}else{S("Discharging")}}),
(S("dpi"),{let left=c.get(c.get(this,S("lastWritten"))?,S("dpi"))?;if left.nil(){c.load("m_drivers_steelseries_rival650_hid",super::m_drivers_steelseries_rival650_hid::init,"DEFAULT_DPI")?}else{left}}),
(S("pollingRateHz"),{let left=c.get(c.get(this,S("lastWritten"))?,S("pollingRateHz"))?;if left.nil(){c.load("m_drivers_steelseries_rival650_hid",super::m_drivers_steelseries_rival650_hid::init,"DEFAULT_POLLING_HZ")?}else{left}}),
(S("supportedPollingRates"),c.get(this,S("supportedPollingRates"))?),
(S("activeProfile"),Null),
(S("connectionType"),{if c.truth(B(c.eq(c.get(c.get(this,S("device"))?,S("productId"))?,D(5931.0)))){S("Wired")}else{S("Wireless")}}),
(S("liftOffDistance"),Null),
(S("firmware"),c.list(&[])),
(S("rival650ButtonMappings"),{if c.truth(v_buttons_21.get()){c.call(c.load("m_steelseries_rival650",super::m_steelseries_rival650::init,"steelseriesRival650DecodeButtonsMapping")?,U,&[v_buttons_21.get()])?}else{U}})]));
}
Ok(U)
}
// SteelSeriesRival650HidClient_readStatus @ 86
fn v_SteelSeriesRival650HidClient_readStatus_18(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.wait(c.method(this,S("run"),&[c.func(v_callback_19,true,Some(this),&[])])?)?);
}
Ok(U)
}
// callback @ 126
fn v_callback_30(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_report_29=caps[0];
let v_dpi_28=caps[1];


{

let _=c.wait(c.method(this,S("open"),&[])?)?;
let _=c.wait(c.method(this,S("write"),&[c.val(v_report_29)])?)?;
let _=c.wait(c.method(this,S("delay"),&[c.load("m_drivers_steelseries_rival650_hid",super::m_drivers_steelseries_rival650_hid::init,"COMMAND_DELAY_MS")?])?)?;
let _=c.wait(c.method(this,S("write"),&[c.call(c.load("m_steelseries_rival650",super::m_steelseries_rival650::init,"steelseriesRival650SaveCommand")?,U,&[])?])?)?;
let _={let obj=c.get(this,S("lastWritten"))?;let key=S("dpi");c.set(obj,key,c.val(v_dpi_28))?};
}
Ok(U)
}
// SteelSeriesRival650HidClient_setDpi @ 124
fn v_SteelSeriesRival650HidClient_setDpi_27(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_dpi_28=c.slot(U);
c.assign(v_dpi_28,arg(args,0));
{
let v_report_29=c.slot(U);
c.assign(v_report_29,c.call(c.load("m_steelseries_rival650",super::m_steelseries_rival650::init,"steelseriesRival650EncodeSensitivity1")?,U,&[c.val(v_dpi_28)])?);
let _=c.wait(c.method(this,S("run"),&[c.func(v_callback_30,true,Some(this),&[v_report_29,v_dpi_28])])?)?;
return Ok(c.val(v_dpi_28));
}
Ok(U)
}
// callback @ 137
fn v_callback_34(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_report_33=caps[0];
let v_pollingRateHz_32=caps[1];


{

let _=c.wait(c.method(this,S("open"),&[])?)?;
let _=c.wait(c.method(this,S("write"),&[c.val(v_report_33)])?)?;
let _=c.wait(c.method(this,S("delay"),&[c.load("m_drivers_steelseries_rival650_hid",super::m_drivers_steelseries_rival650_hid::init,"COMMAND_DELAY_MS")?])?)?;
let _=c.wait(c.method(this,S("write"),&[c.call(c.load("m_steelseries_rival650",super::m_steelseries_rival650::init,"steelseriesRival650SaveCommand")?,U,&[])?])?)?;
let _={let obj=c.get(this,S("lastWritten"))?;let key=S("pollingRateHz");c.set(obj,key,c.val(v_pollingRateHz_32))?};
}
Ok(U)
}
// SteelSeriesRival650HidClient_setPollingRate @ 135
fn v_SteelSeriesRival650HidClient_setPollingRate_31(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_pollingRateHz_32=c.slot(U);
c.assign(v_pollingRateHz_32,arg(args,0));
{
let v_report_33=c.slot(U);
c.assign(v_report_33,c.call(c.load("m_steelseries_rival650",super::m_steelseries_rival650::init,"steelseriesRival650EncodePollingRate")?,U,&[c.val(v_pollingRateHz_32)])?);
let _=c.wait(c.method(this,S("run"),&[c.func(v_callback_34,true,Some(this),&[v_report_33,v_pollingRateHz_32])])?)?;
return Ok(c.val(v_pollingRateHz_32));
}
Ok(U)
}
// callback @ 158
fn v_callback_38(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_report_37=caps[0];
let v_millimeters_36=caps[1];


{

let _=c.wait(c.method(this,S("open"),&[])?)?;
let _=c.wait(c.method(this,S("write"),&[c.val(v_report_37)])?)?;
let _=c.wait(c.method(this,S("delay"),&[c.load("m_drivers_steelseries_rival650_hid",super::m_drivers_steelseries_rival650_hid::init,"COMMAND_DELAY_MS")?])?)?;
let _=c.wait(c.method(this,S("write"),&[c.call(c.load("m_steelseries_rival650",super::m_steelseries_rival650::init,"steelseriesRival650SaveCommand")?,U,&[])?])?)?;
let _={let obj=c.get(this,S("lastWritten"))?;let key=S("liftOffDistance");c.set(obj,key,c.val(v_millimeters_36))?};
}
Ok(U)
}
// SteelSeriesRival650HidClient_setLiftOffDistanceMm @ 156
fn v_SteelSeriesRival650HidClient_setLiftOffDistanceMm_35(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_millimeters_36=c.slot(U);
c.assign(v_millimeters_36,arg(args,0));
{
let v_report_37=c.slot(U);
c.assign(v_report_37,c.call(c.load("m_steelseries_rival650",super::m_steelseries_rival650::init,"steelseriesRival650EncodeLiftOffDistance")?,U,&[c.val(v_millimeters_36)])?);
let _=c.wait(c.method(this,S("run"),&[c.func(v_callback_38,true,Some(this),&[v_report_37,v_millimeters_36])])?)?;
return Ok(c.val(v_millimeters_36));
}
Ok(U)
}
// callback @ 170
fn v_callback_42(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_report_41=caps[0];


{

let _=c.wait(c.method(this,S("open"),&[])?)?;
let _=c.wait(c.method(this,S("write"),&[c.val(v_report_41)])?)?;
let _=c.wait(c.method(this,S("delay"),&[c.load("m_drivers_steelseries_rival650_hid",super::m_drivers_steelseries_rival650_hid::init,"COMMAND_DELAY_MS")?])?)?;
let _=c.wait(c.method(this,S("write"),&[c.call(c.load("m_steelseries_rival650",super::m_steelseries_rival650::init,"steelseriesRival650SaveCommand")?,U,&[])?])?)?;
}
Ok(U)
}
// SteelSeriesRival650HidClient_setSleepTimer @ 168
fn v_SteelSeriesRival650HidClient_setSleepTimer_39(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_minutes_40=Cell::new(U);
store(&v_minutes_40,arg(args,0));
{
let v_report_41=c.slot(U);
c.assign(v_report_41,c.call(c.load("m_steelseries_rival650",super::m_steelseries_rival650::init,"steelseriesRival650EncodeSleepTimer")?,U,&[v_minutes_40.get()])?);
let _=c.wait(c.method(this,S("run"),&[c.func(v_callback_42,true,Some(this),&[v_report_41])])?)?;
}
Ok(U)
}
// callback @ 179
fn v_callback_46(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_report_45=caps[0];


{

let _=c.wait(c.method(this,S("open"),&[])?)?;
let _=c.wait(c.method(this,S("writeAndSaveButtons"),&[c.val(v_report_45)])?)?;
}
Ok(U)
}
// SteelSeriesRival650HidClient_setButtonsMapping @ 177
fn v_SteelSeriesRival650HidClient_setButtonsMapping_43(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_mapping_44=Cell::new(U);
store(&v_mapping_44,arg(args,0));
{
let v_report_45=c.slot(U);
c.assign(v_report_45,c.call(c.load("m_steelseries_rival650",super::m_steelseries_rival650::init,"steelseriesRival650EncodeButtonsMapping")?,U,&[v_mapping_44.get()])?);
let _=c.wait(c.method(this,S("run"),&[c.func(v_callback_46,true,Some(this),&[v_report_45])])?)?;
}
Ok(U)
}
// callback @ 186
fn v_callback_49(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_mapping_48=caps[0];


{

let _=c.wait(c.method(this,S("open"),&[])?)?;
let _=c.wait(c.method(this,S("writeVerifiedButtonReport"),&[c.call(c.load("m_drivers_steelseries_rival650_hid",super::m_drivers_steelseries_rival650_hid::init,"encodeCompleteButtonMap")?,U,&[c.val(v_mapping_48)])?])?)?;
}
Ok(U)
}
// SteelSeriesRival650HidClient_setVerifiedButtonsMapping @ 185
fn v_SteelSeriesRival650HidClient_setVerifiedButtonsMapping_47(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_mapping_48=c.slot(U);
c.assign(v_mapping_48,arg(args,0));
{

let _=c.wait(c.method(this,S("run"),&[c.func(v_callback_49,true,Some(this),&[v_mapping_48])])?)?;
}
Ok(U)
}
// callback @ 193
fn v_callback_52(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_edit_51=caps[0];


{
let v_before_53=Cell::new(U);
let v_current_54=Cell::new(U);
let v_report_55=Cell::new(U);
let _=c.wait(c.method(this,S("open"),&[])?)?;
store(&v_before_53,c.wait(c.method(this,S("readButtons"),&[c.obj(&[(S("requireUnambiguous"),B(true))])])?)?);
store(&v_current_54,{let left=v_before_53.get();if c.truth(left){c.call(c.load("m_steelseries_rival650",super::m_steelseries_rival650::init,"steelseriesRival650DecodeButtonsMapping")?,U,&[v_before_53.get()])?}else{left}});
if c.truth(B(!c.truth(v_current_54.get()))){return Err(c.new_(c.global("Error"),&[S("Could not read the current Rival 650 button assignments.")])?);}
store(&v_report_55,c.call(c.load("m_drivers_steelseries_rival650_hid",super::m_drivers_steelseries_rival650_hid::init,"encodeCompleteButtonMap")?,U,&[c.call(c.val(v_edit_51),U,&[v_current_54.get()])?])?);
let _=c.wait(c.method(this,S("writeVerifiedButtonReport"),&[v_report_55.get()])?)?;
}
Ok(U)
}
// SteelSeriesRival650HidClient_updateVerifiedButtonsMapping @ 192
fn v_SteelSeriesRival650HidClient_updateVerifiedButtonsMapping_50(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_edit_51=c.slot(U);
c.assign(v_edit_51,arg(args,0));
{

let _=c.wait(c.method(this,S("run"),&[c.func(v_callback_52,true,Some(this),&[v_edit_51])])?)?;
}
Ok(U)
}
// callback @ 210
fn v_callback_59(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_actual_58=caps[0];
let v_byte_60=Cell::new(U);
let v_index_61=Cell::new(U);
store(&v_byte_60,arg(args,0));
store(&v_index_61,arg(args,1));
Ok(B(!c.eq(v_byte_60.get(),c.get(c.val(v_actual_58),v_index_61.get())?)))
}
// SteelSeriesRival650HidClient_writeVerifiedButtonReport @ 204
fn v_SteelSeriesRival650HidClient_writeVerifiedButtonReport_56(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_report_57=Cell::new(U);
store(&v_report_57,arg(args,0));
{
let v_actual_58=c.slot(U);
let _=c.wait(c.method(this,S("writeAndSaveButtons"),&[v_report_57.get()])?)?;
let _=c.wait(c.method(this,S("delay"),&[c.load("m_drivers_steelseries_rival650_hid",super::m_drivers_steelseries_rival650_hid::init,"COMMAND_DELAY_MS")?])?)?;
c.assign(v_actual_58,c.wait(c.method(this,S("readButtons"),&[])?)?);
if c.truth(B(!c.truth(c.val(v_actual_58)))){return Err(c.new_(c.global("Error"),&[S("Could not read back the requested Rival 650 button assignments.")])?);}
if c.truth(c.method(c.method(v_report_57.get(),S("subarray"),&[D(1.0)])?,S("some"),&[c.func(v_callback_59,false,Some(this),&[v_actual_58])])?){{

return Err(c.new_(c.global("Error"),&[S("The Rival 650 button readback does not match the requested assignments.")])?);
}}
}
Ok(U)
}
// SteelSeriesRival650HidClient_writeAndSaveButtons @ 214
fn v_SteelSeriesRival650HidClient_writeAndSaveButtons_62(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_report_63=Cell::new(U);
store(&v_report_63,arg(args,0));
{

let _=c.wait(c.method(this,S("write"),&[v_report_63.get()])?)?;
let _=c.wait(c.method(this,S("delay"),&[c.load("m_drivers_steelseries_rival650_hid",super::m_drivers_steelseries_rival650_hid::init,"COMMAND_DELAY_MS")?])?)?;
let _=c.wait(c.method(this,S("write"),&[c.call(c.load("m_steelseries_rival650",super::m_steelseries_rival650::init,"steelseriesRival650SaveCommand")?,U,&[])?])?)?;
}
Ok(U)
}
// callback @ 222
fn v_callback_77(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_provisional_75=caps[0];
let v_payload_78=Cell::new(U);
store(&v_payload_78,arg(args,0));
{
let v_mapping_79=Cell::new(U);
store(&v_mapping_79,c.call(c.load("m_steelseries_rival650",super::m_steelseries_rival650::init,"steelseriesRival650DecodeButtonsMapping")?,U,&[v_payload_78.get()])?);
if c.truth(B(!c.truth(v_mapping_79.get()))){return Ok(B(false));}
if c.truth(c.method(c.method(v_payload_78.get(),S("subarray"),&[D(3.0)])?,S("some"),&[c.global("Boolean")])?){return Ok(B(true));}
if c.truth({let left=B(!c.eq(c.get(c.get(v_mapping_79.get(),S("button1"))?,S("type"))?,S("disabled")));if c.truth(left){B(!c.eq(c.get(c.get(v_mapping_79.get(),S("button1"))?,S("type"))?,S("raw")))}else{left}}){{

let _={let obj=c.val(v_provisional_75);let key=S("sparse");c.set(obj,key,v_payload_78.get())?};
}}
return Ok(B(false));
}
Ok(U)
}
// callback @ 220
fn v_callback_74(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_provisional_75=c.slot(U);
let v_full_76=Cell::new(U);
c.assign(v_provisional_75,c.obj(&[(S("sparse"),Null)]));
store(&v_full_76,c.wait(c.method(this,S("awaitResponse"),&[c.call(c.load("m_steelseries_rival650",super::m_steelseries_rival650::init,"steelseriesRival650ButtonsQuery")?,U,&[])?,c.func(v_callback_77,false,Some(this),&[v_provisional_75])])?)?);
return Ok(c.obj(&[(S("full"),v_full_76.get()),
(S("sparse"),c.get(c.val(v_provisional_75),S("sparse"))?)]));
}
Ok(U)
}
// callback @ 248
fn v_callback_80(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_battery_71=caps[0];
let v_byte_81=Cell::new(U);
let v_index_82=Cell::new(U);
store(&v_byte_81,arg(args,0));
store(&v_index_82,arg(args,1));
Ok(B(c.eq(v_byte_81.get(),c.get(c.val(v_battery_71),v_index_82.get())?)))
}
// callback @ 251
fn v_callback_83(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_confirmed_73=caps[0];
let v_byte_84=Cell::new(U);
let v_index_85=Cell::new(U);
store(&v_byte_84,arg(args,0));
store(&v_index_85,arg(args,1));
Ok(B(c.eq(v_byte_84.get(),c.get(c.val(v_confirmed_73),v_index_85.get())?)))
}
// SteelSeriesRival650HidClient_readButtons @ 219
fn v_SteelSeriesRival650HidClient_readButtons_64(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_requireUnambiguous_65=Cell::new(U);
let v_v_66=arg(args,0);let v_v_67=if v_v_66.undef(){c.obj(&[])}else{v_v_66};let v_v_68=c.get(v_v_67,S("requireUnambiguous"))?;store(&v_requireUnambiguous_65,if v_v_68.undef(){B(false)}else{v_v_68});
{
let v_read_69=Cell::new(U);
let v_first_70=Cell::new(U);
let v_battery_71=c.slot(U);
let v_second_72=Cell::new(U);
let v_confirmed_73=c.slot(U);
store(&v_read_69,c.func(v_callback_74,true,Some(this),&[]));
store(&v_first_70,c.wait(c.call(v_read_69.get(),U,&[])?)?);
if c.truth({let left={let left=v_requireUnambiguous_65.get();if !c.truth(left){c.get(v_first_70.get(),S("full"))?}else{left}};if !c.truth(left){B(!c.truth(c.get(v_first_70.get(),S("sparse"))?))}else{left}}){return Ok(c.get(v_first_70.get(),S("full"))?);}
c.assign(v_battery_71,c.wait(c.method(this,S("awaitResponse"),&[c.call(c.load("m_steelseries_rival650",super::m_steelseries_rival650::init,"steelseriesRival650BatteryQuery")?,U,&[])?,c.load("m_drivers_steelseries_rival650_hid",super::m_drivers_steelseries_rival650_hid::init,"isBatteryReport")?])?)?);
store(&v_second_72,c.wait(c.call(v_read_69.get(),U,&[])?)?);
if c.truth(c.get(v_second_72.get(),S("full"))?){return Ok(c.get(v_second_72.get(),S("full"))?);}
c.assign(v_confirmed_73,c.get(v_second_72.get(),S("sparse"))?);
if c.truth({let left={let left=B(!c.truth(c.val(v_confirmed_73)));if !c.truth(left){B(!c.truth(c.val(v_battery_71)))}else{left}};if !c.truth(left){c.method(c.method(c.val(v_confirmed_73),S("subarray"),&[D(0.0),D(3.0)])?,S("every"),&[c.func(v_callback_80,false,Some(this),&[v_battery_71])])?}else{left}}){{

return Ok(Null);
}}
return Ok({if c.truth(c.method(c.get(v_first_70.get(),S("sparse"))?,S("every"),&[c.func(v_callback_83,false,Some(this),&[v_confirmed_73])])?){c.val(v_confirmed_73)}else{Null}});
}
Ok(U)
}
// SteelSeriesRival650HidClient_probeBattery @ 258
fn v_SteelSeriesRival650HidClient_probeBattery_86(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_payload_87=Cell::new(U);
store(&v_payload_87,c.wait(c.method(this,S("awaitResponse"),&[c.call(c.load("m_steelseries_rival650",super::m_steelseries_rival650::init,"steelseriesRival650BatteryQuery")?,U,&[])?,c.load("m_drivers_steelseries_rival650_hid",super::m_drivers_steelseries_rival650_hid::init,"isBatteryReport")?])?)?);
if c.truth(B(!c.truth(v_payload_87.get()))){{

return Err(c.new_(c.global("Error"),&[S("The Rival 650 Wireless did not answer on this interface. Close SteelSeries GG (and the SteelSeriesEngine service); if it still does not answer, add the device again and choose another entry.")])?);
}}
return Ok(c.call(c.load("m_steelseries_rival650",super::m_steelseries_rival650::init,"steelseriesRival650DecodeBattery")?,U,&[v_payload_87.get()])?);
}
Ok(U)
}
// callback @ 269
fn v_callback_96(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_accept_90=caps[0];
let v_resolve_95=caps[1];
let v_payload_97=Cell::new(U);
store(&v_payload_97,arg(args,0));
{

if c.truth(c.call(c.val(v_accept_90),U,&[v_payload_97.get()])?){let _=c.call(c.val(v_resolve_95),U,&[v_payload_97.get()])?;}
}
Ok(U)
}
// callback @ 271
fn v_callback_98(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_resolve_95=caps[0];


Ok(c.call(c.val(v_resolve_95),U,&[Null])?)
}
// callback @ 268
fn v_callback_94(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_accept_90=caps[0];
let v_listener_91=caps[1];
let v_timer_92=caps[2];
let v_resolve_95=c.slot(U);
c.assign(v_resolve_95,arg(args,0));
{

let _={c.assign(v_listener_91,c.func(v_callback_96,false,Some(this),&[v_accept_90,v_resolve_95]))};
let _={c.assign(v_timer_92,c.call(c.global("setTimeout"),U,&[c.func(v_callback_98,false,Some(this),&[v_resolve_95]),c.load("m_drivers_steelseries_rival650_hid",super::m_drivers_steelseries_rival650_hid::init,"RESPONSE_TIMEOUT_MS")?])?)};
let _=c.method(c.get(this,S("inputWaiters"))?,S("add"),&[c.val(v_listener_91)])?;
}
Ok(U)
}
// SteelSeriesRival650HidClient_awaitResponse @ 265
fn v_SteelSeriesRival650HidClient_awaitResponse_88(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_query_89=Cell::new(U);
let v_accept_90=c.slot(U);
store(&v_query_89,arg(args,0));
c.assign(v_accept_90,arg(args,1));
{
let v_listener_91=c.slot(U);
let v_timer_92=c.slot(U);
let v_response_93=Cell::new(U);
c.assign(v_listener_91,U);
c.assign(v_timer_92,U);
store(&v_response_93,c.new_(c.global("Promise"),&[c.func(v_callback_94,false,Some(this),&[v_accept_90,v_listener_91,v_timer_92])])?);
{let result=(||->Result<Flow,V>{{

let _=c.wait(c.method(this,S("write"),&[v_query_89.get()])?)?;
return Ok(Flow::Return(c.wait(v_response_93.get())?));
}Ok(Flow::Next)})();{

let _=c.call(c.global("clearTimeout"),U,&[c.val(v_timer_92)])?;
let _=c.method(c.get(this,S("inputWaiters"))?,S("delete"),&[c.val(v_listener_91)])?;
}match result? {Flow::Next=>{},Flow::Return(v)=>{return Ok(v);},Flow::Break=>{unreachable!();},Flow::Continue=>{unreachable!();}}}
}
Ok(U)
}
// SteelSeriesRival650HidClient_write @ 283
fn v_SteelSeriesRival650HidClient_write_99(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_payload_100=Cell::new(U);
store(&v_payload_100,arg(args,0));
{

let _=c.wait(c.method(c.get(this,S("device"))?,S("sendReport"),&[c.load("m_steelseries_rival650",super::m_steelseries_rival650::init,"RIVAL650_REPORT_ID")?,c.get(v_payload_100.get(),S("buffer"))?])?)?;
}
Ok(U)
}
// callback @ 287
fn v_callback_103(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_milliseconds_102=caps[0];
let v_resolve_104=Cell::new(U);
store(&v_resolve_104,arg(args,0));
Ok(c.call(c.global("setTimeout"),U,&[v_resolve_104.get(),c.val(v_milliseconds_102)])?)
}
// SteelSeriesRival650HidClient_delay @ 286
fn v_SteelSeriesRival650HidClient_delay_101(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_milliseconds_102=c.slot(U);
c.assign(v_milliseconds_102,arg(args,0));
{

return Ok(c.new_(c.global("Promise"),&[c.func(v_callback_103,false,Some(this),&[v_milliseconds_102])])?);
}
Ok(U)
}
// callback @ 291
fn v_callback_108(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(U)
}
// callback @ 291
fn v_callback_109(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(U)
}
// SteelSeriesRival650HidClient_run @ 289
fn v_SteelSeriesRival650HidClient_run_105(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_operation_106=Cell::new(U);
store(&v_operation_106,arg(args,0));
{
let v_result_107=Cell::new(U);
store(&v_result_107,c.method(c.get(this,S("queue"))?,S("then"),&[v_operation_106.get(),v_operation_106.get()])?);
let _={let obj=this;let key=S("queue");c.set(obj,key,c.method(v_result_107.get(),S("then"),&[c.func(v_callback_108,false,Some(this),&[]),c.func(v_callback_109,false,Some(this),&[])])?)?};
return Ok(c.wait(v_result_107.get())?);
}
Ok(U)
}
// callback @ 52
fn v_callback_111(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_event_112=Cell::new(U);
store(&v_event_112,arg(args,0));
{
let v_payload_113=Cell::new(U);
if c.truth(B(!c.eq(c.get(v_event_112.get(),S("reportId"))?,c.load("m_steelseries_rival650",super::m_steelseries_rival650::init,"RIVAL650_REPORT_ID")?))){return Ok(U);}
store(&v_payload_113,c.new_(c.global("Uint8Array"),&[c.method(c.get(c.get(v_event_112.get(),S("data"))?,S("buffer"))?,S("slice"),&[c.get(c.get(v_event_112.get(),S("data"))?,S("byteOffset"))?,c.add(c.get(c.get(v_event_112.get(),S("data"))?,S("byteOffset"))?,c.get(c.get(v_event_112.get(),S("data"))?,S("byteLength"))?)])?])?);
{'v_loop_114: for elem in c.items(c.list(&{let mut v_v_116=Vec::new();v_v_116.extend(c.items(c.get(this,S("inputWaiters"))?)?);v_v_116}))?{c.step()?;let v_finish_115=Cell::new(U);store(&v_finish_115,elem);'v_loop_114_next: {let _=c.call(v_finish_115.get(),U,&[v_payload_113.get()])?;}}}
}
Ok(U)
}
// SteelSeriesRival650HidClient_fields @ 0
fn v_SteelSeriesRival650HidClient_fields_110(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

let _={let obj=this;let key=S("device");c.set(obj,key,U)?};
let _={let obj=this;let key=S("queue");c.set(obj,key,c.method(c.global("Promise"),S("resolve"),&[])?)?};
let _={let obj=this;let key=S("listenerAttached");c.set(obj,key,B(false))?};
let _={let obj=this;let key=S("inputWaiters");c.set(obj,key,c.new_(c.global("Set"),&[])?)?};
let _={let obj=this;let key=S("lastWritten");c.set(obj,key,c.obj(&[(S("dpi"),Null),
(S("pollingRateHz"),Null),
(S("liftOffDistance"),Null)]))?};
let _={let obj=this;let key=S("onInputReport");c.set(obj,key,c.func(v_callback_111,false,Some(this),&[]))?};
}
Ok(U)
}
