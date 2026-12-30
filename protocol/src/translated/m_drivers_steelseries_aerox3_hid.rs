// Native Rust port of @openmouse/protocol 0.92.0. AGPL-3.0-or-later. See tools/translate.mjs.
// drivers/steelseries/aerox3-hid.js
use crate::*;
pub(super) fn init(c:&Ctx)->R{
let this=U;
c.define("m_drivers_steelseries_aerox3_hid","COMMAND_DELAY_MS",D(50.0));
c.define("m_drivers_steelseries_aerox3_hid","DEFAULT_DPI",D(800.0));
c.define("m_drivers_steelseries_aerox3_hid","DEFAULT_POLLING_HZ",D(1000.0));
c.define("m_drivers_steelseries_aerox3_hid","SteelSeriesAerox3HidClient",{let class=c.class("SteelSeriesAerox3HidClient",U,c.func(v_SteelSeriesAerox3HidClient_fields_63,false,None,&[]),c.func(v_SteelSeriesAerox3HidClient_constructor_1,false,None,&[]),&[(true,false,"isSupported",c.func(v_SteelSeriesAerox3HidClient_isSupported_3,false,None,&[])),
(false,true,"pollIntervalMs",c.func(v_SteelSeriesAerox3HidClient_pollIntervalMs_7,false,None,&[])),
(false,true,"supportedPollingRates",c.func(v_SteelSeriesAerox3HidClient_supportedPollingRates_8,false,None,&[])),
(false,false,"getDpiOptions",c.func(v_SteelSeriesAerox3HidClient_getDpiOptions_10,false,None,&[])),
(false,false,"open",c.func(v_SteelSeriesAerox3HidClient_open_11,true,None,&[])),
(false,false,"close",c.func(v_SteelSeriesAerox3HidClient_close_12,true,None,&[])),
(false,false,"readStatus",c.func(v_SteelSeriesAerox3HidClient_readStatus_13,true,None,&[])),
(false,false,"setDpi",c.func(v_SteelSeriesAerox3HidClient_setDpi_17,true,None,&[])),
(false,false,"setPollingRate",c.func(v_SteelSeriesAerox3HidClient_setPollingRate_21,true,None,&[])),
(false,false,"setZoneColor",c.func(v_SteelSeriesAerox3HidClient_setZoneColor_25,true,None,&[])),
(false,false,"setReactiveColor",c.func(v_SteelSeriesAerox3HidClient_setReactiveColor_32,true,None,&[])),
(false,false,"setLedBrightness",c.func(v_SteelSeriesAerox3HidClient_setLedBrightness_36,true,None,&[])),
(false,false,"setRainbowEffect",c.func(v_SteelSeriesAerox3HidClient_setRainbowEffect_40,true,None,&[])),
(false,false,"setDefaultLighting",c.func(v_SteelSeriesAerox3HidClient_setDefaultLighting_44,true,None,&[])),
(false,false,"setButtonsMapping",c.func(v_SteelSeriesAerox3HidClient_setButtonsMapping_48,true,None,&[])),
(false,false,"write",c.func(v_SteelSeriesAerox3HidClient_write_52,true,None,&[])),
(false,false,"delay",c.func(v_SteelSeriesAerox3HidClient_delay_54,false,None,&[])),
(false,false,"run",c.func(v_SteelSeriesAerox3HidClient_run_58,true,None,&[]))]);class});
Ok(U)
}
// SteelSeriesAerox3HidClient_constructor @ 31
fn v_SteelSeriesAerox3HidClient_constructor_1(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_2=Cell::new(U);
store(&v_device_2,arg(args,0));
{

let _={let obj=this;let key=S("device");c.set(obj,key,v_device_2.get())?};
}
Ok(U)
}
// SteelSeriesAerox3HidClient_isSupported @ 34
fn v_SteelSeriesAerox3HidClient_isSupported_3(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_4=Cell::new(U);
store(&v_device_4,arg(args,0));
{
let v_product_5=Cell::new(U);
if c.truth(B(!c.eq(c.get(v_device_4.get(),S("vendorId"))?,c.load("m_steelseries_devices",super::m_steelseries_devices::init,"STEELSERIES_VENDOR_ID")?))){return Ok(B(false));}
store(&v_product_5,c.method(c.load("m_steelseries_devices",super::m_steelseries_devices::init,"STEELSERIES_PRODUCTS")?,S("get"),&[c.get(v_device_4.get(),S("productId"))?])?);
return Ok(B(c.eq('v_opt_6: {c.get({let optional=v_product_5.get();if optional.nil(){break 'v_opt_6 U;}optional},S("family"))?},S("aerox3"))));
}
Ok(U)
}
// SteelSeriesAerox3HidClient_pollIntervalMs @ 40
fn v_SteelSeriesAerox3HidClient_pollIntervalMs_7(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(D(30000.0));
}
Ok(U)
}
// SteelSeriesAerox3HidClient_supportedPollingRates @ 41
fn v_SteelSeriesAerox3HidClient_supportedPollingRates_8(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.list(&{let mut v_v_9=Vec::new();v_v_9.extend(c.items(c.load("m_steelseries_aerox3",super::m_steelseries_aerox3::init,"AEROX3_POLLING_RATES")?)?);v_v_9}));
}
Ok(U)
}
// SteelSeriesAerox3HidClient_getDpiOptions @ 42
fn v_SteelSeriesAerox3HidClient_getDpiOptions_10(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.call(c.load("m_steelseries_aerox3",super::m_steelseries_aerox3::init,"steelseriesAerox3DpiOptions")?,U,&[])?);
}
Ok(U)
}
// SteelSeriesAerox3HidClient_open @ 43
fn v_SteelSeriesAerox3HidClient_open_11(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

if c.truth(B(!c.truth(c.get(c.get(this,S("device"))?,S("opened"))?))){let _=c.wait(c.method(c.get(this,S("device"))?,S("open"),&[])?)?;}
}
Ok(U)
}
// SteelSeriesAerox3HidClient_close @ 47
fn v_SteelSeriesAerox3HidClient_close_12(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

if c.truth(c.get(c.get(this,S("device"))?,S("opened"))?){let _=c.wait(c.method(c.get(this,S("device"))?,S("close"),&[])?)?;}
}
Ok(U)
}
// callback @ 52
fn v_callback_14(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_name_15=Cell::new(U);
let _=c.wait(c.method(this,S("open"),&[])?)?;
store(&v_name_15,{let left='v_opt_16: {{let recv=c.get(c.get(this,S("device"))?,S("productName"))?;if recv.nil(){break 'v_opt_16 U;}c.method(recv,S("trim"),&[])?}};if !c.truth(left){S("SteelSeries Aerox 3")}else{left}});
return Ok(c.obj(&[(S("brand"),S("SteelSeries")),
(S("name"),v_name_15.get()),
(S("ui"),c.literal("{\"family\":\"steelseries-aerox3\",\"settingsReady\":true,\"valuesVerified\":false,\"hideUnsupportedPollingRates\":true,\"hideProcessingCard\":true,\"pollingNote\":\"The Aerox 3 cannot report its current settings; values shown are the last written by this app, or assumed defaults.\",\"defaultDisplayName\":\"SteelSeries Aerox 3\"}")?),
(S("batteryPercent"),Null),
(S("batteryState"),S("Unknown")),
(S("dpi"),{let left=c.get(c.get(this,S("lastWritten"))?,S("dpi"))?;if left.nil(){c.load("m_drivers_steelseries_aerox3_hid",super::m_drivers_steelseries_aerox3_hid::init,"DEFAULT_DPI")?}else{left}}),
(S("pollingRateHz"),{let left=c.get(c.get(this,S("lastWritten"))?,S("pollingRateHz"))?;if left.nil(){c.load("m_drivers_steelseries_aerox3_hid",super::m_drivers_steelseries_aerox3_hid::init,"DEFAULT_POLLING_HZ")?}else{left}}),
(S("supportedPollingRates"),c.get(this,S("supportedPollingRates"))?),
(S("activeProfile"),Null),
(S("connectionType"),S("Wired")),
(S("liftOffDistance"),Null),
(S("firmware"),c.list(&[]))]));
}
Ok(U)
}
// SteelSeriesAerox3HidClient_readStatus @ 51
fn v_SteelSeriesAerox3HidClient_readStatus_13(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.wait(c.method(this,S("run"),&[c.func(v_callback_14,true,Some(this),&[])])?)?);
}
Ok(U)
}
// callback @ 86
fn v_callback_20(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_report_19=caps[0];
let v_dpi_18=caps[1];


{

let _=c.wait(c.method(this,S("open"),&[])?)?;
let _=c.wait(c.method(this,S("write"),&[c.val(v_report_19)])?)?;
let _=c.wait(c.method(this,S("delay"),&[c.load("m_drivers_steelseries_aerox3_hid",super::m_drivers_steelseries_aerox3_hid::init,"COMMAND_DELAY_MS")?])?)?;
let _=c.wait(c.method(this,S("write"),&[c.call(c.load("m_steelseries_aerox3",super::m_steelseries_aerox3::init,"steelseriesAerox3SaveCommand")?,U,&[])?])?)?;
let _={let obj=c.get(this,S("lastWritten"))?;let key=S("dpi");c.set(obj,key,c.val(v_dpi_18))?};
}
Ok(U)
}
// SteelSeriesAerox3HidClient_setDpi @ 84
fn v_SteelSeriesAerox3HidClient_setDpi_17(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_dpi_18=c.slot(U);
c.assign(v_dpi_18,arg(args,0));
{
let v_report_19=c.slot(U);
c.assign(v_report_19,c.call(c.load("m_steelseries_aerox3",super::m_steelseries_aerox3::init,"steelseriesAerox3EncodeDpiPresets")?,U,&[c.list(&[c.val(v_dpi_18)]),D(0.0)])?);
let _=c.wait(c.method(this,S("run"),&[c.func(v_callback_20,true,Some(this),&[v_report_19,v_dpi_18])])?)?;
return Ok(c.val(v_dpi_18));
}
Ok(U)
}
// callback @ 97
fn v_callback_24(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_report_23=caps[0];
let v_pollingRateHz_22=caps[1];


{

let _=c.wait(c.method(this,S("open"),&[])?)?;
let _=c.wait(c.method(this,S("write"),&[c.val(v_report_23)])?)?;
let _=c.wait(c.method(this,S("delay"),&[c.load("m_drivers_steelseries_aerox3_hid",super::m_drivers_steelseries_aerox3_hid::init,"COMMAND_DELAY_MS")?])?)?;
let _=c.wait(c.method(this,S("write"),&[c.call(c.load("m_steelseries_aerox3",super::m_steelseries_aerox3::init,"steelseriesAerox3SaveCommand")?,U,&[])?])?)?;
let _={let obj=c.get(this,S("lastWritten"))?;let key=S("pollingRateHz");c.set(obj,key,c.val(v_pollingRateHz_22))?};
}
Ok(U)
}
// SteelSeriesAerox3HidClient_setPollingRate @ 95
fn v_SteelSeriesAerox3HidClient_setPollingRate_21(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_pollingRateHz_22=c.slot(U);
c.assign(v_pollingRateHz_22,arg(args,0));
{
let v_report_23=c.slot(U);
c.assign(v_report_23,c.call(c.load("m_steelseries_aerox3",super::m_steelseries_aerox3::init,"steelseriesAerox3EncodePollingRate")?,U,&[c.val(v_pollingRateHz_22)])?);
let _=c.wait(c.method(this,S("run"),&[c.func(v_callback_24,true,Some(this),&[v_report_23,v_pollingRateHz_22])])?)?;
return Ok(c.val(v_pollingRateHz_22));
}
Ok(U)
}
// callback @ 108
fn v_callback_31(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_report_30=caps[0];


{

let _=c.wait(c.method(this,S("open"),&[])?)?;
let _=c.wait(c.method(this,S("write"),&[c.val(v_report_30)])?)?;
let _=c.wait(c.method(this,S("delay"),&[c.load("m_drivers_steelseries_aerox3_hid",super::m_drivers_steelseries_aerox3_hid::init,"COMMAND_DELAY_MS")?])?)?;
let _=c.wait(c.method(this,S("write"),&[c.call(c.load("m_steelseries_aerox3",super::m_steelseries_aerox3::init,"steelseriesAerox3SaveCommand")?,U,&[])?])?)?;
}
Ok(U)
}
// SteelSeriesAerox3HidClient_setZoneColor @ 106
fn v_SteelSeriesAerox3HidClient_setZoneColor_25(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_zone_26=Cell::new(U);
let v_r_27=Cell::new(U);
let v_g_28=Cell::new(U);
let v_b_29=Cell::new(U);
store(&v_zone_26,arg(args,0));
store(&v_r_27,arg(args,1));
store(&v_g_28,arg(args,2));
store(&v_b_29,arg(args,3));
{
let v_report_30=c.slot(U);
c.assign(v_report_30,c.call(c.load("m_steelseries_aerox3",super::m_steelseries_aerox3::init,"steelseriesAerox3EncodeZoneColor")?,U,&[v_zone_26.get(),v_r_27.get(),v_g_28.get(),v_b_29.get()])?);
let _=c.wait(c.method(this,S("run"),&[c.func(v_callback_31,true,Some(this),&[v_report_30])])?)?;
}
Ok(U)
}
// callback @ 117
fn v_callback_35(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_report_34=caps[0];


{

let _=c.wait(c.method(this,S("open"),&[])?)?;
let _=c.wait(c.method(this,S("write"),&[c.val(v_report_34)])?)?;
let _=c.wait(c.method(this,S("delay"),&[c.load("m_drivers_steelseries_aerox3_hid",super::m_drivers_steelseries_aerox3_hid::init,"COMMAND_DELAY_MS")?])?)?;
let _=c.wait(c.method(this,S("write"),&[c.call(c.load("m_steelseries_aerox3",super::m_steelseries_aerox3::init,"steelseriesAerox3SaveCommand")?,U,&[])?])?)?;
}
Ok(U)
}
// SteelSeriesAerox3HidClient_setReactiveColor @ 115
fn v_SteelSeriesAerox3HidClient_setReactiveColor_32(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_color_33=Cell::new(U);
store(&v_color_33,arg(args,0));
{
let v_report_34=c.slot(U);
c.assign(v_report_34,c.call(c.load("m_steelseries_aerox3",super::m_steelseries_aerox3::init,"steelseriesAerox3EncodeReactiveColor")?,U,&[v_color_33.get()])?);
let _=c.wait(c.method(this,S("run"),&[c.func(v_callback_35,true,Some(this),&[v_report_34])])?)?;
}
Ok(U)
}
// callback @ 126
fn v_callback_39(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_report_38=caps[0];


{

let _=c.wait(c.method(this,S("open"),&[])?)?;
let _=c.wait(c.method(this,S("write"),&[c.val(v_report_38)])?)?;
let _=c.wait(c.method(this,S("delay"),&[c.load("m_drivers_steelseries_aerox3_hid",super::m_drivers_steelseries_aerox3_hid::init,"COMMAND_DELAY_MS")?])?)?;
let _=c.wait(c.method(this,S("write"),&[c.call(c.load("m_steelseries_aerox3",super::m_steelseries_aerox3::init,"steelseriesAerox3SaveCommand")?,U,&[])?])?)?;
}
Ok(U)
}
// SteelSeriesAerox3HidClient_setLedBrightness @ 124
fn v_SteelSeriesAerox3HidClient_setLedBrightness_36(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_percent_37=Cell::new(U);
store(&v_percent_37,arg(args,0));
{
let v_report_38=c.slot(U);
c.assign(v_report_38,c.call(c.load("m_steelseries_aerox3",super::m_steelseries_aerox3::init,"steelseriesAerox3EncodeLedBrightness")?,U,&[v_percent_37.get()])?);
let _=c.wait(c.method(this,S("run"),&[c.func(v_callback_39,true,Some(this),&[v_report_38])])?)?;
}
Ok(U)
}
// callback @ 135
fn v_callback_43(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_report_42=caps[0];


{

let _=c.wait(c.method(this,S("open"),&[])?)?;
let _=c.wait(c.method(this,S("write"),&[c.val(v_report_42)])?)?;
let _=c.wait(c.method(this,S("delay"),&[c.load("m_drivers_steelseries_aerox3_hid",super::m_drivers_steelseries_aerox3_hid::init,"COMMAND_DELAY_MS")?])?)?;
let _=c.wait(c.method(this,S("write"),&[c.call(c.load("m_steelseries_aerox3",super::m_steelseries_aerox3::init,"steelseriesAerox3SaveCommand")?,U,&[])?])?)?;
}
Ok(U)
}
// SteelSeriesAerox3HidClient_setRainbowEffect @ 133
fn v_SteelSeriesAerox3HidClient_setRainbowEffect_40(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_zones_41=Cell::new(U);
store(&v_zones_41,arg(args,0));
{
let v_report_42=c.slot(U);
c.assign(v_report_42,c.call(c.load("m_steelseries_aerox3",super::m_steelseries_aerox3::init,"steelseriesAerox3EncodeRainbowEffect")?,U,&[v_zones_41.get()])?);
let _=c.wait(c.method(this,S("run"),&[c.func(v_callback_43,true,Some(this),&[v_report_42])])?)?;
}
Ok(U)
}
// callback @ 144
fn v_callback_47(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_report_46=caps[0];


{

let _=c.wait(c.method(this,S("open"),&[])?)?;
let _=c.wait(c.method(this,S("write"),&[c.val(v_report_46)])?)?;
let _=c.wait(c.method(this,S("delay"),&[c.load("m_drivers_steelseries_aerox3_hid",super::m_drivers_steelseries_aerox3_hid::init,"COMMAND_DELAY_MS")?])?)?;
let _=c.wait(c.method(this,S("write"),&[c.call(c.load("m_steelseries_aerox3",super::m_steelseries_aerox3::init,"steelseriesAerox3SaveCommand")?,U,&[])?])?)?;
}
Ok(U)
}
// SteelSeriesAerox3HidClient_setDefaultLighting @ 142
fn v_SteelSeriesAerox3HidClient_setDefaultLighting_44(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_mode_45=Cell::new(U);
store(&v_mode_45,arg(args,0));
{
let v_report_46=c.slot(U);
c.assign(v_report_46,c.call(c.load("m_steelseries_aerox3",super::m_steelseries_aerox3::init,"steelseriesAerox3EncodeDefaultLighting")?,U,&[v_mode_45.get()])?);
let _=c.wait(c.method(this,S("run"),&[c.func(v_callback_47,true,Some(this),&[v_report_46])])?)?;
}
Ok(U)
}
// callback @ 153
fn v_callback_51(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_report_50=caps[0];


{

let _=c.wait(c.method(this,S("open"),&[])?)?;
let _=c.wait(c.method(this,S("write"),&[c.val(v_report_50)])?)?;
let _=c.wait(c.method(this,S("delay"),&[c.load("m_drivers_steelseries_aerox3_hid",super::m_drivers_steelseries_aerox3_hid::init,"COMMAND_DELAY_MS")?])?)?;
let _=c.wait(c.method(this,S("write"),&[c.call(c.load("m_steelseries_aerox3",super::m_steelseries_aerox3::init,"steelseriesAerox3SaveCommand")?,U,&[])?])?)?;
}
Ok(U)
}
// SteelSeriesAerox3HidClient_setButtonsMapping @ 151
fn v_SteelSeriesAerox3HidClient_setButtonsMapping_48(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_mapping_49=Cell::new(U);
store(&v_mapping_49,arg(args,0));
{
let v_report_50=c.slot(U);
c.assign(v_report_50,c.call(c.load("m_steelseries_aerox3",super::m_steelseries_aerox3::init,"steelseriesAerox3EncodeButtonsMapping")?,U,&[v_mapping_49.get()])?);
let _=c.wait(c.method(this,S("run"),&[c.func(v_callback_51,true,Some(this),&[v_report_50])])?)?;
}
Ok(U)
}
// SteelSeriesAerox3HidClient_write @ 160
fn v_SteelSeriesAerox3HidClient_write_52(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_payload_53=Cell::new(U);
store(&v_payload_53,arg(args,0));
{

let _=c.wait(c.method(c.get(this,S("device"))?,S("sendReport"),&[c.load("m_steelseries_aerox3",super::m_steelseries_aerox3::init,"AEROX3_REPORT_ID")?,c.get(v_payload_53.get(),S("buffer"))?])?)?;
}
Ok(U)
}
// callback @ 164
fn v_callback_56(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_milliseconds_55=caps[0];
let v_resolve_57=Cell::new(U);
store(&v_resolve_57,arg(args,0));
Ok(c.call(c.global("setTimeout"),U,&[v_resolve_57.get(),c.val(v_milliseconds_55)])?)
}
// SteelSeriesAerox3HidClient_delay @ 163
fn v_SteelSeriesAerox3HidClient_delay_54(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_milliseconds_55=c.slot(U);
c.assign(v_milliseconds_55,arg(args,0));
{

return Ok(c.new_(c.global("Promise"),&[c.func(v_callback_56,false,Some(this),&[v_milliseconds_55])])?);
}
Ok(U)
}
// callback @ 168
fn v_callback_61(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(U)
}
// callback @ 168
fn v_callback_62(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(U)
}
// SteelSeriesAerox3HidClient_run @ 166
fn v_SteelSeriesAerox3HidClient_run_58(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_operation_59=Cell::new(U);
store(&v_operation_59,arg(args,0));
{
let v_result_60=Cell::new(U);
store(&v_result_60,c.method(c.get(this,S("queue"))?,S("then"),&[v_operation_59.get(),v_operation_59.get()])?);
let _={let obj=this;let key=S("queue");c.set(obj,key,c.method(v_result_60.get(),S("then"),&[c.func(v_callback_61,false,Some(this),&[]),c.func(v_callback_62,false,Some(this),&[])])?)?};
return Ok(c.wait(v_result_60.get())?);
}
Ok(U)
}
// SteelSeriesAerox3HidClient_fields @ 0
fn v_SteelSeriesAerox3HidClient_fields_63(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

let _={let obj=this;let key=S("device");c.set(obj,key,U)?};
let _={let obj=this;let key=S("queue");c.set(obj,key,c.method(c.global("Promise"),S("resolve"),&[])?)?};
let _={let obj=this;let key=S("lastWritten");c.set(obj,key,c.obj(&[(S("dpi"),Null),
(S("pollingRateHz"),Null)]))?};
}
Ok(U)
}
