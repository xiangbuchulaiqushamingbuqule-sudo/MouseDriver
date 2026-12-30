// Native Rust port of @openmouse/protocol 0.92.0. AGPL-3.0-or-later. See tools/translate.mjs.
// drivers/razer/viper-v4-pro-hid.js
use crate::*;
pub(super) fn init(c:&Ctx)->R{
let this=U;
c.define("m_drivers_razer_viper_v4_pro_hid","readU16BE",c.func(v_readU16BE_1,false,None,&[]));
c.define("m_drivers_razer_viper_v4_pro_hid","sleep",c.func(v_sleep_4,false,None,&[]));
c.define("m_drivers_razer_viper_v4_pro_hid","RAZER_VENDOR_ID",D(5426.0));
c.define("m_drivers_razer_viper_v4_pro_hid","RESPONSE_ATTEMPTS",D(16.0));
c.define("m_drivers_razer_viper_v4_pro_hid","RESPONSE_DELAY_MS",D(35.0));
c.define("m_drivers_razer_viper_v4_pro_hid","RazerViperV4ProHidClient",{let class=c.class("RazerViperV4ProHidClient",U,c.func(v_RazerViperV4ProHidClient_fields_76,false,None,&[]),c.func(v_RazerViperV4ProHidClient_constructor_8,false,None,&[]),&[(true,false,"isSupported",c.func(v_RazerViperV4ProHidClient_isSupported_10,false,None,&[])),
(false,false,"open",c.func(v_RazerViperV4ProHidClient_open_19,true,None,&[])),
(false,false,"close",c.func(v_RazerViperV4ProHidClient_close_20,true,None,&[])),
(false,false,"getDpiOptions",c.func(v_RazerViperV4ProHidClient_getDpiOptions_21,false,None,&[])),
(false,false,"getSleepOptions",c.func(v_RazerViperV4ProHidClient_getSleepOptions_25,false,None,&[])),
(false,false,"readStatus",c.func(v_RazerViperV4ProHidClient_readStatus_26,true,None,&[])),
(false,false,"setDpi",c.func(v_RazerViperV4ProHidClient_setDpi_37,true,None,&[])),
(false,false,"setPollingRate",c.func(v_RazerViperV4ProHidClient_setPollingRate_44,true,None,&[])),
(false,false,"setSleepTimeout",c.func(v_RazerViperV4ProHidClient_setSleepTimeout_48,true,None,&[])),
(false,false,"setLiftOffDistance",c.func(v_RazerViperV4ProHidClient_setLiftOffDistance_51,true,None,&[])),
(false,false,"setDebounceTime",c.func(v_RazerViperV4ProHidClient_setDebounceTime_52,true,None,&[])),
(false,false,"setMotionSync",c.func(v_RazerViperV4ProHidClient_setMotionSync_53,true,None,&[])),
(false,false,"setAngleSnapping",c.func(v_RazerViperV4ProHidClient_setAngleSnapping_54,true,None,&[])),
(false,false,"setRippleControl",c.func(v_RazerViperV4ProHidClient_setRippleControl_55,true,None,&[])),
(false,false,"readDpi",c.func(v_RazerViperV4ProHidClient_readDpi_56,true,None,&[])),
(false,false,"writeDpi",c.func(v_RazerViperV4ProHidClient_writeDpi_57,true,None,&[])),
(false,false,"command",c.func(v_RazerViperV4ProHidClient_command_64,true,None,&[]))]);class});
Ok(U)
}
// readU16BE @ 7
fn v_readU16BE_1(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_bytes_2=Cell::new(U);
let v_offset_3=Cell::new(U);
store(&v_bytes_2,arg(args,0));
store(&v_offset_3,arg(args,1));
{

return Ok(D((c.int(D((c.int({let left=c.get(v_bytes_2.get(),v_offset_3.get())?;if left.nil(){D(0.0)}else{left}})<<(c.int(D(8.0))&31))as f64))|c.int({let left=c.get(v_bytes_2.get(),c.add(v_offset_3.get(),D(1.0)))?;if left.nil(){D(0.0)}else{left}}))as f64));
}
Ok(U)
}
// callback @ 11
fn v_callback_6(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_milliseconds_5=caps[0];
let v_resolve_7=Cell::new(U);
store(&v_resolve_7,arg(args,0));
Ok(c.method(c.global("window"),S("setTimeout"),&[v_resolve_7.get(),c.val(v_milliseconds_5)])?)
}
// sleep @ 10
fn v_sleep_4(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_milliseconds_5=c.slot(U);
c.assign(v_milliseconds_5,arg(args,0));
{

return Ok(c.new_(c.global("Promise"),&[c.func(v_callback_6,false,Some(this),&[v_milliseconds_5])])?);
}
Ok(U)
}
// RazerViperV4ProHidClient_constructor @ 15
fn v_RazerViperV4ProHidClient_constructor_8(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_9=Cell::new(U);
store(&v_device_9,arg(args,0));
{

let _={let obj=this;let key=S("device");c.set(obj,key,v_device_9.get())?};
}
Ok(U)
}
// callback @ 22
fn v_callback_17(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_report_18=Cell::new(U);
store(&v_report_18,arg(args,0));
Ok(B(c.eq(c.get(v_report_18.get(),S("reportId"))?,c.load("m_razer_v4",super::m_razer_v4::init,"RAZER_V4_REPORT_ID")?)))
}
// RazerViperV4ProHidClient_isSupported @ 18
fn v_RazerViperV4ProHidClient_isSupported_10(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_11=Cell::new(U);
store(&v_device_11,arg(args,0));
{
let v_collection_12=Cell::new(U);
let v_hasControlCollection_13=Cell::new(U);
let v_v_14=c.get(v_device_11.get(),S("collections"))?;store(&v_collection_12,c.get(v_v_14,D(0.0))?);
store(&v_hasControlCollection_13,{let left={let left=B(c.eq(c.get(c.get(v_device_11.get(),S("collections"))?,S("length"))?,D(1.0)));if c.truth(left){{let left=B(c.eq('v_opt_15: {c.get({let optional=v_collection_12.get();if optional.nil(){break 'v_opt_15 U;}optional},S("usagePage"))?},D(1.0)));if !c.truth(left){B(c.eq('v_opt_16: {c.get({let optional=v_collection_12.get();if optional.nil(){break 'v_opt_16 U;}optional},S("usagePage"))?},D(12.0)))}else{left}}}else{left}};if c.truth(left){c.method(c.get(v_collection_12.get(),S("featureReports"))?,S("some"),&[c.func(v_callback_17,false,Some(this),&[])])?}else{left}});
return Ok({let left={let left=B(c.eq(c.get(v_device_11.get(),S("vendorId"))?,c.load("m_drivers_razer_viper_v4_pro_hid",super::m_drivers_razer_viper_v4_pro_hid::init,"RAZER_VENDOR_ID")?));if c.truth(left){c.method(c.load("m_razer_v4",super::m_razer_v4::init,"RAZER_V4_PRODUCTS")?,S("has"),&[c.get(v_device_11.get(),S("productId"))?])?}else{left}};if c.truth(left){v_hasControlCollection_13.get()}else{left}});
}
Ok(U)
}
// RazerViperV4ProHidClient_open @ 27
fn v_RazerViperV4ProHidClient_open_19(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

let _=c.wait(c.call(c.load("m_drivers_razer_hid_open",super::m_drivers_razer_hid_open::init,"openRazerDevice")?,U,&[c.get(this,S("device"))?])?)?;
}
Ok(U)
}
// RazerViperV4ProHidClient_close @ 30
fn v_RazerViperV4ProHidClient_close_20(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

if c.truth(c.get(c.get(this,S("device"))?,S("opened"))?){let _=c.wait(c.method(c.get(this,S("device"))?,S("close"),&[])?)?;}
}
Ok(U)
}
// RazerViperV4ProHidClient_getDpiOptions @ 34
fn v_RazerViperV4ProHidClient_getDpiOptions_21(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_options_22=Cell::new(U);
store(&v_options_22,c.list(&[]));
{let v_dpi_24=Cell::new(U);store(&v_dpi_24,D(100.0));'v_loop_23: while c.truth(B(c.cmp(v_dpi_24.get(),D(50000.0))<=0.0)){c.step()?;'v_loop_23_next: {let _=c.method(v_options_22.get(),S("push"),&[v_dpi_24.get()])?;}let _={let old=v_dpi_24.get();let new=c.add(old,D(50.0));store(&v_dpi_24,new);new};}}
return Ok(v_options_22.get());
}
Ok(U)
}
// RazerViperV4ProHidClient_getSleepOptions @ 40
fn v_RazerViperV4ProHidClient_getSleepOptions_25(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.list(&[D(60.0),D(300.0),D(600.0),D(900.0)]));
}
Ok(U)
}
// RazerViperV4ProHidClient_readStatus @ 41
fn v_RazerViperV4ProHidClient_readStatus_26(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_dpi_27=Cell::new(U);
let v_polling_28=Cell::new(U);
let v_battery_29=Cell::new(U);
let v_charging_30=Cell::new(U);
let v_sleepTimeout_31=Cell::new(U);
let v_lowPower_32=Cell::new(U);
let v_current_33=Cell::new(U);
let v_wireless_34=Cell::new(U);
let _=c.wait(c.method(this,S("open"),&[])?)?;
store(&v_dpi_27,c.wait(c.method(this,S("readDpi"),&[])?)?);
store(&v_polling_28,c.wait(c.method(this,S("command"),&[D(0.0),D(192.0),D(2.0),c.new_(c.global("Uint8Array"),&[c.list(&[D(1.0)])])?])?)?);
store(&v_battery_29,c.wait(c.method(this,S("command"),&[D(7.0),D(128.0),D(2.0),c.new_(c.global("Uint8Array"),&[c.list(&[D(0.0),D(0.0)])])?])?)?);
store(&v_charging_30,c.wait(c.method(this,S("command"),&[D(7.0),D(132.0),D(2.0),c.new_(c.global("Uint8Array"),&[c.list(&[D(0.0),D(0.0)])])?])?)?);
store(&v_sleepTimeout_31,c.wait(c.method(this,S("command"),&[D(7.0),D(131.0),D(2.0)])?)?);
store(&v_lowPower_32,c.wait(c.method(this,S("command"),&[D(7.0),D(129.0),D(1.0)])?)?);
store(&v_current_33,c.get(c.get(v_dpi_27.get(),S("stages"))?,c.get(v_dpi_27.get(),S("activeStage"))?)?);
store(&v_wireless_34,{let left='v_opt_35: {c.get({let optional=c.method(c.load("m_razer_v4",super::m_razer_v4::init,"RAZER_V4_PRODUCTS")?,S("get"),&[c.get(c.get(this,S("device"))?,S("productId"))?])?;if optional.nil(){break 'v_opt_35 U;}optional},S("wireless"))?};if left.nil(){B(false)}else{left}});
return Ok(c.obj(&[(S("brand"),S("Razer")),
(S("name"),S("Razer Viper V4 Pro")),
(S("ui"),c.obj(&[(S("family"),S("razer-viper-v4-pro")),
(S("hideUnsupportedPollingRates"),B(true)),
(S("hideProcessingCard"),B(true)),
(S("forceShowBattery"),B(true))])),
(S("batteryPercent"),c.method(c.global("Math"),S("round"),&[D(c.num(D(c.num({let left=c.get(v_battery_29.get(),D(1.0))?;if left.nil(){D(0.0)}else{left}})*c.num(D(100.0))))/c.num(D(255.0)))])?),
(S("batteryState"),{if c.truth(B(c.eq({let left=c.get(v_charging_30.get(),D(1.0))?;if left.nil(){D(0.0)}else{left}},D(1.0)))){S("Charging")}else{S("Discharging")}}),
(S("dpi"),c.get(v_current_33.get(),S("x"))?),
(S("dpiY"),c.get(v_current_33.get(),S("y"))?),
(S("supportsSeparateDpiAxes"),B(true)),
(S("pollingRateHz"),c.call(c.load("m_razer_v4",super::m_razer_v4::init,"decodeRazerV4PollingCode")?,U,&[c.get(v_polling_28.get(),D(1.0))?])?),
(S("supportedPollingRates"),c.list(&{let mut v_v_36=Vec::new();v_v_36.extend(c.items(c.method(c.load("m_razer_v4",super::m_razer_v4::init,"RAZER_V4_POLLING_CODES")?,S("keys"),&[])?)?);v_v_36})),
(S("activeProfile"),c.add(c.get(v_dpi_27.get(),S("activeStage"))?,D(1.0))),
(S("connectionType"),{if c.truth(v_wireless_34.get()){S("Wireless")}else{S("Wired")}}),
(S("connectionDetail"),{if c.truth(v_wireless_34.get()){S("HyperSpeed receiver")}else{S("Wired USB")}}),
(S("sleepTimeout"),c.call(c.load("m_drivers_razer_viper_v4_pro_hid",super::m_drivers_razer_viper_v4_pro_hid::init,"readU16BE")?,U,&[v_sleepTimeout_31.get(),D(0.0)])?),
(S("lowBatteryWarning"),c.method(c.global("Math"),S("round"),&[D(c.num(D(c.num({let left=c.get(v_lowPower_32.get(),D(0.0))?;if left.nil(){D(0.0)}else{left}})*c.num(D(100.0))))/c.num(D(255.0)))])?),
(S("liftOffDistance"),Null),
(S("firmware"),c.list(&[]))]));
}
Ok(U)
}
// RazerViperV4ProHidClient_setDpi @ 73
fn v_RazerViperV4ProHidClient_setDpi_37(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_dpi_38=Cell::new(U);
let v_dpiY_39=Cell::new(U);
store(&v_dpi_38,arg(args,0));
let v_v_40=arg(args,1);store(&v_dpiY_39,if v_v_40.undef(){v_dpi_38.get()}else{v_v_40});
{
let v_state_41=Cell::new(U);
let v_confirmed_42=Cell::new(U);
let v_current_43=Cell::new(U);
if c.truth({let left=B(!c.truth(c.method(c.method(this,S("getDpiOptions"),&[])?,S("includes"),&[v_dpi_38.get()])?));if !c.truth(left){B(!c.truth(c.method(c.method(this,S("getDpiOptions"),&[])?,S("includes"),&[v_dpiY_39.get()])?))}else{left}}){return Err(c.new_(c.global("Error"),&[S("Viper V4 Pro DPI must be 100–50,000 in 50-DPI increments.")])?);}
store(&v_state_41,c.wait(c.method(this,S("readDpi"),&[])?)?);
let _={let obj=c.get(v_state_41.get(),S("stages"))?;let key=c.get(v_state_41.get(),S("activeStage"))?;c.set(obj,key,c.obj(&[(S("x"),v_dpi_38.get()),
(S("y"),v_dpiY_39.get())]))?};
let _=c.wait(c.method(this,S("writeDpi"),&[v_state_41.get()])?)?;
store(&v_confirmed_42,c.wait(c.method(this,S("readDpi"),&[])?)?);
store(&v_current_43,c.get(c.get(v_confirmed_42.get(),S("stages"))?,c.get(v_confirmed_42.get(),S("activeStage"))?)?);
if c.truth({let left=B(!c.eq(c.get(v_current_43.get(),S("x"))?,v_dpi_38.get()));if !c.truth(left){B(!c.eq(c.get(v_current_43.get(),S("y"))?,v_dpiY_39.get()))}else{left}}){return Err(c.new_(c.global("Error"),&[S("The Viper V4 Pro did not confirm the requested DPI.")])?);}
return Ok(c.get(v_current_43.get(),S("x"))?);
}
Ok(U)
}
// RazerViperV4ProHidClient_setPollingRate @ 85
fn v_RazerViperV4ProHidClient_setPollingRate_44(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_rate_45=Cell::new(U);
store(&v_rate_45,arg(args,0));
{
let v_code_46=Cell::new(U);
let v_confirmed_47=Cell::new(U);
store(&v_code_46,c.method(c.load("m_razer_v4",super::m_razer_v4::init,"RAZER_V4_POLLING_CODES")?,S("get"),&[v_rate_45.get()])?);
if c.truth(B(c.eq(v_code_46.get(),U))){return Err(c.new_(c.global("Error"),&[S("Unsupported Viper V4 Pro polling rate.")])?);}
let _=c.wait(c.method(this,S("command"),&[D(0.0),D(64.0),D(2.0),c.new_(c.global("Uint8Array"),&[c.list(&[D(1.0),v_code_46.get()])])?])?)?;
let _=c.wait(c.call(c.load("m_drivers_razer_viper_v4_pro_hid",super::m_drivers_razer_viper_v4_pro_hid::init,"sleep")?,U,&[D(150.0)])?)?;
store(&v_confirmed_47,c.call(c.load("m_razer_v4",super::m_razer_v4::init,"decodeRazerV4PollingCode")?,U,&[c.get(c.wait(c.method(this,S("command"),&[D(0.0),D(192.0),D(2.0),c.new_(c.global("Uint8Array"),&[c.list(&[D(1.0)])])?])?)?,D(1.0))?])?);
if c.truth(B(!c.eq(v_confirmed_47.get(),v_rate_45.get()))){return Err(c.new_(c.global("Error"),&[c.concat(&[S("The Viper V4 Pro kept "),v_confirmed_47.get(),S(" Hz instead of "),v_rate_45.get(),S(" Hz.")])])?);}
return Ok(v_confirmed_47.get());
}
Ok(U)
}
// RazerViperV4ProHidClient_setSleepTimeout @ 97
fn v_RazerViperV4ProHidClient_setSleepTimeout_48(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_seconds_49=Cell::new(U);
store(&v_seconds_49,arg(args,0));
{
let v_confirmed_50=Cell::new(U);
if c.truth(B(!c.truth(c.method(c.method(this,S("getSleepOptions"),&[])?,S("includes"),&[v_seconds_49.get()])?))){return Err(c.new_(c.global("Error"),&[S("Viper V4 Pro sleep timeout must be 1, 5, 10, or 15 minutes.")])?);}
let _=c.wait(c.method(this,S("command"),&[D(7.0),D(3.0),D(2.0),c.new_(c.global("Uint8Array"),&[c.list(&[D((c.int(v_seconds_49.get())>>(c.int(D(8.0))&31))as f64),D((c.int(v_seconds_49.get())&c.int(D(255.0)))as f64)])])?])?)?;
store(&v_confirmed_50,c.call(c.load("m_drivers_razer_viper_v4_pro_hid",super::m_drivers_razer_viper_v4_pro_hid::init,"readU16BE")?,U,&[c.wait(c.method(this,S("command"),&[D(7.0),D(131.0),D(2.0)])?)?,D(0.0)])?);
if c.truth(B(!c.eq(v_confirmed_50.get(),v_seconds_49.get()))){return Err(c.new_(c.global("Error"),&[c.concat(&[S("The Viper V4 Pro kept a "),v_confirmed_50.get(),S("-second sleep timeout.")])])?);}
return Ok(v_confirmed_50.get());
}
Ok(U)
}
// RazerViperV4ProHidClient_setLiftOffDistance @ 109
fn v_RazerViperV4ProHidClient_setLiftOffDistance_51(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Err(c.new_(c.global("Error"),&[S("Lift-off distance is not mapped for the Viper V4 Pro yet.")])?);
}
Ok(U)
}
// RazerViperV4ProHidClient_setDebounceTime @ 110
fn v_RazerViperV4ProHidClient_setDebounceTime_52(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Err(c.new_(c.global("Error"),&[S("Debounce tuning is not mapped for the Viper V4 Pro yet.")])?);
}
Ok(U)
}
// RazerViperV4ProHidClient_setMotionSync @ 111
fn v_RazerViperV4ProHidClient_setMotionSync_53(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Err(c.new_(c.global("Error"),&[S("Motion Sync is not mapped for the Viper V4 Pro yet.")])?);
}
Ok(U)
}
// RazerViperV4ProHidClient_setAngleSnapping @ 112
fn v_RazerViperV4ProHidClient_setAngleSnapping_54(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Err(c.new_(c.global("Error"),&[S("Angle snapping is not mapped for the Viper V4 Pro yet.")])?);
}
Ok(U)
}
// RazerViperV4ProHidClient_setRippleControl @ 113
fn v_RazerViperV4ProHidClient_setRippleControl_55(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Err(c.new_(c.global("Error"),&[S("Ripple control is not mapped for the Viper V4 Pro yet.")])?);
}
Ok(U)
}
// RazerViperV4ProHidClient_readDpi @ 114
fn v_RazerViperV4ProHidClient_readDpi_56(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.call(c.load("m_razer_v4",super::m_razer_v4::init,"decodeRazerV4DpiState")?,U,&[c.wait(c.method(this,S("command"),&[D(4.0),D(134.0),D(80.0)])?)?])?);
}
Ok(U)
}
// callback @ 122
fn v_callback_60(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_args_59=caps[0];
let v_stage_61=Cell::new(U);
let v_index_62=Cell::new(U);
store(&v_stage_61,arg(args,0));
store(&v_index_62,arg(args,1));
{
let v_offset_63=Cell::new(U);
store(&v_offset_63,c.add(D(3.0),D(c.num(v_index_62.get())*c.num(D(7.0)))));
let _={let obj=c.val(v_args_59);let key=v_offset_63.get();c.set(obj,key,v_index_62.get())?};
let _={let obj=c.val(v_args_59);let key=c.add(v_offset_63.get(),D(1.0));c.set(obj,key,D((c.int(c.get(v_stage_61.get(),S("x"))?)>>(c.int(D(8.0))&31))as f64))?};
let _={let obj=c.val(v_args_59);let key=c.add(v_offset_63.get(),D(2.0));c.set(obj,key,D((c.int(c.get(v_stage_61.get(),S("x"))?)&c.int(D(255.0)))as f64))?};
let _={let obj=c.val(v_args_59);let key=c.add(v_offset_63.get(),D(3.0));c.set(obj,key,D((c.int(c.get(v_stage_61.get(),S("y"))?)>>(c.int(D(8.0))&31))as f64))?};
let _={let obj=c.val(v_args_59);let key=c.add(v_offset_63.get(),D(4.0));c.set(obj,key,D((c.int(c.get(v_stage_61.get(),S("y"))?)&c.int(D(255.0)))as f64))?};
}
Ok(U)
}
// RazerViperV4ProHidClient_writeDpi @ 117
fn v_RazerViperV4ProHidClient_writeDpi_57(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_state_58=Cell::new(U);
store(&v_state_58,arg(args,0));
{
let v_args_59=c.slot(U);
c.assign(v_args_59,c.new_(c.global("Uint8Array"),&[c.add(D(3.0),D(c.num(c.get(c.get(v_state_58.get(),S("stages"))?,S("length"))?)*c.num(D(7.0))))])?);
let _={let obj=c.val(v_args_59);let key=D(0.0);c.set(obj,key,D(1.0))?};
let _={let obj=c.val(v_args_59);let key=D(1.0);c.set(obj,key,c.add(c.get(v_state_58.get(),S("activeStage"))?,D(1.0)))?};
let _={let obj=c.val(v_args_59);let key=D(2.0);c.set(obj,key,c.get(c.get(v_state_58.get(),S("stages"))?,S("length"))?)?};
let _=c.method(c.get(v_state_58.get(),S("stages"))?,S("forEach"),&[c.func(v_callback_60,false,Some(this),&[v_args_59])])?;
let _=c.wait(c.method(this,S("command"),&[D(4.0),D(6.0),c.get(c.val(v_args_59),S("length"))?,c.val(v_args_59)])?)?;
}
Ok(U)
}
// RazerViperV4ProHidClient_command @ 132
fn v_RazerViperV4ProHidClient_command_64(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_commandClass_65=Cell::new(U);
let v_commandId_66=Cell::new(U);
let v_dataSize_67=Cell::new(U);
let v_args_68=Cell::new(U);
store(&v_commandClass_65,arg(args,0));
store(&v_commandId_66,arg(args,1));
store(&v_dataSize_67,arg(args,2));
let v_v_69=arg(args,3);store(&v_args_68,if v_v_69.undef(){c.new_(c.global("Uint8Array"),&[])?}else{v_v_69});
{
let v_request_70=Cell::new(U);
let _=c.wait(c.method(this,S("open"),&[])?)?;
store(&v_request_70,c.call(c.load("m_razer_v4",super::m_razer_v4::init,"buildRazerV4Report")?,U,&[v_commandClass_65.get(),v_commandId_66.get(),v_dataSize_67.get(),v_args_68.get()])?);
let _=c.wait(c.method(c.get(this,S("device"))?,S("sendFeatureReport"),&[c.load("m_razer_v4",super::m_razer_v4::init,"RAZER_V4_REPORT_ID")?,c.get(v_request_70.get(),S("buffer"))?])?)?;
{let v_attempt_72=Cell::new(U);store(&v_attempt_72,D(0.0));'v_loop_71: while c.truth(B(c.cmp(v_attempt_72.get(),c.load("m_drivers_razer_viper_v4_pro_hid",super::m_drivers_razer_viper_v4_pro_hid::init,"RESPONSE_ATTEMPTS")?)<0.0)){c.step()?;'v_loop_71_next: {{
let v_view_73=Cell::new(U);
let v_response_74=Cell::new(U);
store(&v_view_73,c.wait(c.method(c.get(this,S("device"))?,S("receiveFeatureReport"),&[c.load("m_razer_v4",super::m_razer_v4::init,"RAZER_V4_REPORT_ID")?])?)?);
store(&v_response_74,c.new_(c.global("Uint8Array"),&[c.method(c.get(v_view_73.get(),S("buffer"))?,S("slice"),&[c.get(v_view_73.get(),S("byteOffset"))?,c.add(c.get(v_view_73.get(),S("byteOffset"))?,c.get(v_view_73.get(),S("byteLength"))?)])?])?);
if c.truth({let left=B(!c.eq(c.get(v_response_74.get(),S("byteLength"))?,c.load("m_razer_v4",super::m_razer_v4::init,"RAZER_V4_REPORT_LENGTH")?));if !c.truth(left){B(!c.eq(c.get(v_response_74.get(),D(88.0))?,c.call(c.load("m_razer_v4",super::m_razer_v4::init,"razerV4Crc")?,U,&[v_response_74.get()])?))}else{left}}){return Err(c.new_(c.global("Error"),&[S("The Viper V4 Pro returned an invalid Razer control report.")])?);}
if c.truth(B(c.eq(c.get(v_response_74.get(),D(0.0))?,D(2.0)))){{

if c.truth({let left=B(!c.eq(c.get(v_response_74.get(),D(6.0))?,v_commandClass_65.get()));if !c.truth(left){B(!c.eq(c.get(v_response_74.get(),D(7.0))?,v_commandId_66.get()))}else{left}}){{

return Err(c.new_(c.global("Error"),&[S("The Viper V4 Pro returned a response for a different command.")])?);
}}
return Ok(c.method(v_response_74.get(),S("slice"),&[D(8.0),c.add(D(8.0),{let left=c.get(v_response_74.get(),D(5.0))?;if left.nil(){D(0.0)}else{left}})])?);
}}
if c.truth(B(!c.eq(c.get(v_response_74.get(),D(0.0))?,D(1.0)))){return Err(c.new_(c.global("Error"),&[c.concat(&[S("The Viper V4 Pro rejected command "),c.method(v_commandClass_65.get(),S("toString"),&[D(16.0)])?,S("/"),c.method(v_commandId_66.get(),S("toString"),&[D(16.0)])?,S(" (status 0x"),'v_opt_75: {{let recv=c.get(v_response_74.get(),D(0.0))?;if recv.nil(){break 'v_opt_75 U;}c.method(recv,S("toString"),&[D(16.0)])?}},S(").")])])?);}
let _=c.wait(c.call(c.load("m_drivers_razer_viper_v4_pro_hid",super::m_drivers_razer_viper_v4_pro_hid::init,"sleep")?,U,&[c.load("m_drivers_razer_viper_v4_pro_hid",super::m_drivers_razer_viper_v4_pro_hid::init,"RESPONSE_DELAY_MS")?])?)?;
}}let _={let old=v_attempt_72.get();let new=c.add(old,D(1.0));store(&v_attempt_72,new);new};}}
return Err(c.new_(c.global("Error"),&[S("The Viper V4 Pro remained busy. Wait a moment and retry.")])?);
}
Ok(U)
}
// RazerViperV4ProHidClient_fields @ 0
fn v_RazerViperV4ProHidClient_fields_76(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

let _={let obj=this;let key=S("device");c.set(obj,key,U)?};
}
Ok(U)
}
