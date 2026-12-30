// Native Rust port of @openmouse/protocol 0.92.0. AGPL-3.0-or-later. See tools/translate.mjs.
// drivers/steelseries/sensei-rival-pro-hid.js
use crate::*;
pub(super) fn init(c:&Ctx)->R{
let this=U;
c.define("m_drivers_steelseries_sensei_rival_pro_hid","DEFAULT_DPI",D(400.0));
c.define("m_drivers_steelseries_sensei_rival_pro_hid","DEFAULT_POLLING_HZ",D(1000.0));
c.define("m_drivers_steelseries_sensei_rival_pro_hid","DEFAULT_LIFT_OFF_DISTANCE",D(0.0));
c.define("m_drivers_steelseries_sensei_rival_pro_hid","DEFAULT_LANDING_DISTANCE",D(0.0));
c.define("m_drivers_steelseries_sensei_rival_pro_hid","SteelSeriesSenseiRivalProHidClient",{let class=c.class("SteelSeriesSenseiRivalProHidClient",U,c.func(v_SteelSeriesSenseiRivalProHidClient_fields_42,false,None,&[]),c.func(v_SteelSeriesSenseiRivalProHidClient_constructor_1,false,None,&[]),&[(true,false,"isSupported",c.func(v_SteelSeriesSenseiRivalProHidClient_isSupported_3,false,None,&[])),
(false,true,"pollIntervalMs",c.func(v_SteelSeriesSenseiRivalProHidClient_pollIntervalMs_6,false,None,&[])),
(false,true,"supportedPollingRates",c.func(v_SteelSeriesSenseiRivalProHidClient_supportedPollingRates_7,false,None,&[])),
(false,false,"getDpiOptions",c.func(v_SteelSeriesSenseiRivalProHidClient_getDpiOptions_9,false,None,&[])),
(false,false,"open",c.func(v_SteelSeriesSenseiRivalProHidClient_open_10,true,None,&[])),
(false,false,"close",c.func(v_SteelSeriesSenseiRivalProHidClient_close_11,true,None,&[])),
(false,false,"readStatus",c.func(v_SteelSeriesSenseiRivalProHidClient_readStatus_12,true,None,&[])),
(false,false,"setDpi",c.func(v_SteelSeriesSenseiRivalProHidClient_setDpi_18,true,None,&[])),
(false,false,"setPollingRate",c.func(v_SteelSeriesSenseiRivalProHidClient_setPollingRate_23,true,None,&[])),
(false,false,"setButtonsMapping",c.func(v_SteelSeriesSenseiRivalProHidClient_setButtonsMapping_27,true,None,&[])),
(false,false,"write",c.func(v_SteelSeriesSenseiRivalProHidClient_write_31,true,None,&[])),
(false,false,"delay",c.func(v_SteelSeriesSenseiRivalProHidClient_delay_33,false,None,&[])),
(false,false,"run",c.func(v_SteelSeriesSenseiRivalProHidClient_run_37,true,None,&[]))]);class});
Ok(U)
}
// SteelSeriesSenseiRivalProHidClient_constructor @ 35
fn v_SteelSeriesSenseiRivalProHidClient_constructor_1(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_2=Cell::new(U);
store(&v_device_2,arg(args,0));
{

let _={let obj=this;let key=S("device");c.set(obj,key,v_device_2.get())?};
}
Ok(U)
}
// SteelSeriesSenseiRivalProHidClient_isSupported @ 38
fn v_SteelSeriesSenseiRivalProHidClient_isSupported_3(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_4=Cell::new(U);
store(&v_device_4,arg(args,0));
{

if c.truth(B(!c.eq(c.get(v_device_4.get(),S("vendorId"))?,c.load("m_steelseries_devices",super::m_steelseries_devices::init,"STEELSERIES_VENDOR_ID")?))){return Ok(B(false));}
return Ok(B(c.eq('v_opt_5: {c.get({let optional=c.method(c.load("m_steelseries_devices",super::m_steelseries_devices::init,"STEELSERIES_PRODUCTS")?,S("get"),&[c.get(v_device_4.get(),S("productId"))?])?;if optional.nil(){break 'v_opt_5 U;}optional},S("family"))?},S("sensei-rival-pro"))));
}
Ok(U)
}
// SteelSeriesSenseiRivalProHidClient_pollIntervalMs @ 43
fn v_SteelSeriesSenseiRivalProHidClient_pollIntervalMs_6(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(D(30000.0));
}
Ok(U)
}
// SteelSeriesSenseiRivalProHidClient_supportedPollingRates @ 44
fn v_SteelSeriesSenseiRivalProHidClient_supportedPollingRates_7(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.list(&{let mut v_v_8=Vec::new();v_v_8.extend(c.items(c.load("m_steelseries_sensei_rival_pro",super::m_steelseries_sensei_rival_pro::init,"SENSEI_RIVAL_PRO_POLLING_RATES")?)?);v_v_8}));
}
Ok(U)
}
// SteelSeriesSenseiRivalProHidClient_getDpiOptions @ 45
fn v_SteelSeriesSenseiRivalProHidClient_getDpiOptions_9(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.call(c.load("m_steelseries_sensei_rival_pro",super::m_steelseries_sensei_rival_pro::init,"steelseriesSenseiRivalProDpiOptions")?,U,&[])?);
}
Ok(U)
}
// SteelSeriesSenseiRivalProHidClient_open @ 46
fn v_SteelSeriesSenseiRivalProHidClient_open_10(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

if c.truth(B(!c.truth(c.get(c.get(this,S("device"))?,S("opened"))?))){let _=c.wait(c.method(c.get(this,S("device"))?,S("open"),&[])?)?;}
}
Ok(U)
}
// SteelSeriesSenseiRivalProHidClient_close @ 50
fn v_SteelSeriesSenseiRivalProHidClient_close_11(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

if c.truth(c.get(c.get(this,S("device"))?,S("opened"))?){let _=c.wait(c.method(c.get(this,S("device"))?,S("close"),&[])?)?;}
}
Ok(U)
}
// callback @ 55
fn v_callback_13(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_product_14=Cell::new(U);
let v_name_15=Cell::new(U);
let _=c.wait(c.method(this,S("open"),&[])?)?;
store(&v_product_14,c.method(c.load("m_steelseries_devices",super::m_steelseries_devices::init,"STEELSERIES_PRODUCTS")?,S("get"),&[c.get(c.get(this,S("device"))?,S("productId"))?])?);
store(&v_name_15,{let left='v_opt_16: {{let recv=c.get(c.get(this,S("device"))?,S("productName"))?;if recv.nil(){break 'v_opt_16 U;}c.method(recv,S("trim"),&[])?}};if !c.truth(left){c.concat(&[S("SteelSeries "),{let left='v_opt_17: {c.get({let optional=v_product_14.get();if optional.nil(){break 'v_opt_17 U;}optional},S("model"))?};if left.nil(){S("Sensei Pro / Rival Pro")}else{left}},S("")])}else{left}});
return Ok(c.obj(&[(S("brand"),S("SteelSeries")),
(S("name"),v_name_15.get()),
(S("ui"),c.literal("{\"family\":\"steelseries-sensei-rival-pro\",\"settingsReady\":true,\"valuesVerified\":false,\"hideUnsupportedPollingRates\":true,\"hideProcessingCard\":true,\"pollingNote\":\"The Sensei Pro / Rival Pro cannot report its current DPI or polling rate through this driver; values shown are the last written by this app, or assumed defaults.\",\"defaultDisplayName\":\"SteelSeries Sensei Pro / Rival Pro\"}")?),
(S("batteryPercent"),Null),
(S("batteryState"),S("Unknown")),
(S("dpi"),{let left=c.get(c.get(this,S("lastWritten"))?,S("dpi"))?;if left.nil(){c.load("m_drivers_steelseries_sensei_rival_pro_hid",super::m_drivers_steelseries_sensei_rival_pro_hid::init,"DEFAULT_DPI")?}else{left}}),
(S("pollingRateHz"),{let left=c.get(c.get(this,S("lastWritten"))?,S("pollingRateHz"))?;if left.nil(){c.load("m_drivers_steelseries_sensei_rival_pro_hid",super::m_drivers_steelseries_sensei_rival_pro_hid::init,"DEFAULT_POLLING_HZ")?}else{left}}),
(S("supportedPollingRates"),c.get(this,S("supportedPollingRates"))?),
(S("activeProfile"),Null),
(S("connectionType"),S("Wireless")),
(S("liftOffDistance"),Null),
(S("firmware"),c.list(&[]))]));
}
Ok(U)
}
// SteelSeriesSenseiRivalProHidClient_readStatus @ 54
fn v_SteelSeriesSenseiRivalProHidClient_readStatus_12(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.wait(c.method(this,S("run"),&[c.func(v_callback_13,true,Some(this),&[])])?)?);
}
Ok(U)
}
// callback @ 91
fn v_callback_22(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_report_21=caps[0];
let v_dpi_19=caps[1];


{

let _=c.wait(c.method(this,S("open"),&[])?)?;
let _=c.wait(c.method(this,S("write"),&[c.val(v_report_21)])?)?;
let _=c.wait(c.method(this,S("delay"),&[D(50.0)])?)?;
let _=c.wait(c.method(this,S("write"),&[c.call(c.load("m_steelseries_sensei_rival_pro",super::m_steelseries_sensei_rival_pro::init,"steelseriesSenseiRivalProSaveCommand")?,U,&[])?])?)?;
let _={let obj=c.get(this,S("lastWritten"))?;let key=S("dpi");c.set(obj,key,c.val(v_dpi_19))?};
}
Ok(U)
}
// SteelSeriesSenseiRivalProHidClient_setDpi @ 83
fn v_SteelSeriesSenseiRivalProHidClient_setDpi_18(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_dpi_19=c.slot(U);
c.assign(v_dpi_19,arg(args,0));
{
let v_preset_20=Cell::new(U);
let v_report_21=c.slot(U);
store(&v_preset_20,c.obj(&[(S("x"),c.val(v_dpi_19)),
(S("y"),c.val(v_dpi_19)),
(S("liftOffDistance"),c.load("m_drivers_steelseries_sensei_rival_pro_hid",super::m_drivers_steelseries_sensei_rival_pro_hid::init,"DEFAULT_LIFT_OFF_DISTANCE")?),
(S("landingDistance"),c.load("m_drivers_steelseries_sensei_rival_pro_hid",super::m_drivers_steelseries_sensei_rival_pro_hid::init,"DEFAULT_LANDING_DISTANCE")?)]));
c.assign(v_report_21,c.call(c.load("m_steelseries_sensei_rival_pro",super::m_steelseries_sensei_rival_pro::init,"steelseriesSenseiRivalProEncodeDpiPresets")?,U,&[c.list(&[v_preset_20.get(),v_preset_20.get(),v_preset_20.get(),v_preset_20.get(),v_preset_20.get()]),D(0.0)])?);
let _=c.wait(c.method(this,S("run"),&[c.func(v_callback_22,true,Some(this),&[v_report_21,v_dpi_19])])?)?;
return Ok(c.val(v_dpi_19));
}
Ok(U)
}
// callback @ 102
fn v_callback_26(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_report_25=caps[0];
let v_pollingRateHz_24=caps[1];


{

let _=c.wait(c.method(this,S("open"),&[])?)?;
let _=c.wait(c.method(this,S("write"),&[c.val(v_report_25)])?)?;
let _=c.wait(c.method(this,S("delay"),&[D(50.0)])?)?;
let _=c.wait(c.method(this,S("write"),&[c.call(c.load("m_steelseries_sensei_rival_pro",super::m_steelseries_sensei_rival_pro::init,"steelseriesSenseiRivalProSaveCommand")?,U,&[])?])?)?;
let _={let obj=c.get(this,S("lastWritten"))?;let key=S("pollingRateHz");c.set(obj,key,c.val(v_pollingRateHz_24))?};
}
Ok(U)
}
// SteelSeriesSenseiRivalProHidClient_setPollingRate @ 100
fn v_SteelSeriesSenseiRivalProHidClient_setPollingRate_23(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_pollingRateHz_24=c.slot(U);
c.assign(v_pollingRateHz_24,arg(args,0));
{
let v_report_25=c.slot(U);
c.assign(v_report_25,c.call(c.load("m_steelseries_sensei_rival_pro",super::m_steelseries_sensei_rival_pro::init,"steelseriesSenseiRivalProEncodePollingRate")?,U,&[D(0.0),c.val(v_pollingRateHz_24)])?);
let _=c.wait(c.method(this,S("run"),&[c.func(v_callback_26,true,Some(this),&[v_report_25,v_pollingRateHz_24])])?)?;
return Ok(c.val(v_pollingRateHz_24));
}
Ok(U)
}
// callback @ 113
fn v_callback_30(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_report_29=caps[0];


{

let _=c.wait(c.method(this,S("open"),&[])?)?;
let _=c.wait(c.method(this,S("write"),&[c.val(v_report_29)])?)?;
let _=c.wait(c.method(this,S("delay"),&[D(50.0)])?)?;
let _=c.wait(c.method(this,S("write"),&[c.call(c.load("m_steelseries_sensei_rival_pro",super::m_steelseries_sensei_rival_pro::init,"steelseriesSenseiRivalProSaveCommand")?,U,&[])?])?)?;
}
Ok(U)
}
// SteelSeriesSenseiRivalProHidClient_setButtonsMapping @ 111
fn v_SteelSeriesSenseiRivalProHidClient_setButtonsMapping_27(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_mapping_28=Cell::new(U);
store(&v_mapping_28,arg(args,0));
{
let v_report_29=c.slot(U);
c.assign(v_report_29,c.call(c.load("m_steelseries_sensei_rival_pro",super::m_steelseries_sensei_rival_pro::init,"steelseriesSenseiRivalProEncodeButtonsMapping")?,U,&[v_mapping_28.get()])?);
let _=c.wait(c.method(this,S("run"),&[c.func(v_callback_30,true,Some(this),&[v_report_29])])?)?;
}
Ok(U)
}
// SteelSeriesSenseiRivalProHidClient_write @ 120
fn v_SteelSeriesSenseiRivalProHidClient_write_31(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_payload_32=Cell::new(U);
store(&v_payload_32,arg(args,0));
{

let _=c.wait(c.method(c.get(this,S("device"))?,S("sendReport"),&[c.load("m_steelseries_sensei_rival_pro",super::m_steelseries_sensei_rival_pro::init,"SENSEI_RIVAL_PRO_REPORT_ID")?,c.get(v_payload_32.get(),S("buffer"))?])?)?;
}
Ok(U)
}
// callback @ 124
fn v_callback_35(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_milliseconds_34=caps[0];
let v_resolve_36=Cell::new(U);
store(&v_resolve_36,arg(args,0));
Ok(c.call(c.global("setTimeout"),U,&[v_resolve_36.get(),c.val(v_milliseconds_34)])?)
}
// SteelSeriesSenseiRivalProHidClient_delay @ 123
fn v_SteelSeriesSenseiRivalProHidClient_delay_33(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_milliseconds_34=c.slot(U);
c.assign(v_milliseconds_34,arg(args,0));
{

return Ok(c.new_(c.global("Promise"),&[c.func(v_callback_35,false,Some(this),&[v_milliseconds_34])])?);
}
Ok(U)
}
// callback @ 128
fn v_callback_40(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(U)
}
// callback @ 128
fn v_callback_41(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(U)
}
// SteelSeriesSenseiRivalProHidClient_run @ 126
fn v_SteelSeriesSenseiRivalProHidClient_run_37(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_operation_38=Cell::new(U);
store(&v_operation_38,arg(args,0));
{
let v_result_39=Cell::new(U);
store(&v_result_39,c.method(c.get(this,S("queue"))?,S("then"),&[v_operation_38.get(),v_operation_38.get()])?);
let _={let obj=this;let key=S("queue");c.set(obj,key,c.method(v_result_39.get(),S("then"),&[c.func(v_callback_40,false,Some(this),&[]),c.func(v_callback_41,false,Some(this),&[])])?)?};
return Ok(c.wait(v_result_39.get())?);
}
Ok(U)
}
// SteelSeriesSenseiRivalProHidClient_fields @ 0
fn v_SteelSeriesSenseiRivalProHidClient_fields_42(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

let _={let obj=this;let key=S("device");c.set(obj,key,U)?};
let _={let obj=this;let key=S("queue");c.set(obj,key,c.method(c.global("Promise"),S("resolve"),&[])?)?};
let _={let obj=this;let key=S("lastWritten");c.set(obj,key,c.obj(&[(S("dpi"),Null),
(S("pollingRateHz"),Null)]))?};
}
Ok(U)
}
