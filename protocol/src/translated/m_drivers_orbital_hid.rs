// Native Rust port of @openmouse/protocol 0.92.0. AGPL-3.0-or-later. See tools/translate.mjs.
// drivers/orbital/hid.js
use crate::*;
pub(super) fn init(c:&Ctx)->R{
let this=U;
c.define("m_drivers_orbital_hid","protocol",c.func(v_protocol_1,false,None,&[]));
c.define("m_drivers_orbital_hid","OrbitalHidClient",{let class=c.class("OrbitalHidClient",U,c.func(v_OrbitalHidClient_fields_50,false,None,&[]),c.func(v_OrbitalHidClient_constructor_3,false,None,&[]),&[(true,false,"isSupported",c.func(v_OrbitalHidClient_isSupported_5,false,None,&[])),
(false,false,"open",c.func(v_OrbitalHidClient_open_9,true,None,&[])),
(false,false,"close",c.func(v_OrbitalHidClient_close_10,true,None,&[])),
(false,false,"getDpiOptions",c.func(v_OrbitalHidClient_getDpiOptions_12,false,None,&[])),
(false,false,"readStatus",c.func(v_OrbitalHidClient_readStatus_16,true,None,&[])),
(false,false,"apply",c.func(v_OrbitalHidClient_apply_24,true,None,&[])),
(false,false,"setDpi",c.func(v_OrbitalHidClient_setDpi_26,true,None,&[])),
(false,false,"setPollingRate",c.func(v_OrbitalHidClient_setPollingRate_34,true,None,&[])),
(false,false,"setLiftOffDistance",c.func(v_OrbitalHidClient_setLiftOffDistance_36,true,None,&[])),
(false,false,"setMotionSync",c.func(v_OrbitalHidClient_setMotionSync_38,true,None,&[])),
(false,false,"setAngleSnapping",c.func(v_OrbitalHidClient_setAngleSnapping_40,true,None,&[])),
(false,false,"setRippleControl",c.func(v_OrbitalHidClient_setRippleControl_42,true,None,&[])),
(false,false,"setPerformanceMode",c.func(v_OrbitalHidClient_setPerformanceMode_44,true,None,&[])),
(false,false,"setDebounceTime",c.func(v_OrbitalHidClient_setDebounceTime_46,true,None,&[])),
(false,false,"setSleepTimeout",c.func(v_OrbitalHidClient_setSleepTimeout_48,true,None,&[]))]);class});
Ok(U)
}
// protocol @ 3
fn v_protocol_1(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_value_2=Cell::new(U);
store(&v_value_2,c.load("m_drivers_orbital_host_protocol",super::m_drivers_orbital_host_protocol::init,"OrbitalHostProtocol")?);
if c.truth(B(!c.truth(v_value_2.get()))){return Err(c.new_(c.global("Error"),&[S("Orbital host protocol did not load.")])?);}
return Ok(v_value_2.get());
}
Ok(U)
}
// OrbitalHidClient_constructor @ 13
fn v_OrbitalHidClient_constructor_3(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_4=Cell::new(U);
store(&v_device_4,arg(args,0));
{

let _={let obj=this;let key=S("device");c.set(obj,key,v_device_4.get())?};
}
Ok(U)
}
// callback @ 19
fn v_callback_7(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_collection_8=Cell::new(U);
store(&v_collection_8,arg(args,0));
Ok({let left=B(c.eq(c.get(v_collection_8.get(),S("usagePage"))?,D(65290.0)));if c.truth(left){B(c.eq(c.get(v_collection_8.get(),S("usage"))?,D(1.0)))}else{left}})
}
// OrbitalHidClient_isSupported @ 16
fn v_OrbitalHidClient_isSupported_5(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_6=Cell::new(U);
store(&v_device_6,arg(args,0));
{

return Ok({let left={let left=B(c.eq(c.get(v_device_6.get(),S("vendorId"))?,c.load("m_orbital_index",super::m_orbital_index::init,"ORBITAL_VENDOR_ID")?));if c.truth(left){c.method(c.load("m_orbital_index",super::m_orbital_index::init,"ORBITAL_DEVICES")?,S("has"),&[c.get(v_device_6.get(),S("productId"))?])?}else{left}};if c.truth(left){c.method(c.get(v_device_6.get(),S("collections"))?,S("some"),&[c.func(v_callback_7,false,Some(this),&[])])?}else{left}});
}
Ok(U)
}
// OrbitalHidClient_open @ 21
fn v_OrbitalHidClient_open_9(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

if c.truth(B(!c.truth(c.get(this,S("client"))?))){let _={let obj=this;let key=S("client");c.set(obj,key,c.new_(c.get(c.call(c.load("m_drivers_orbital_hid",super::m_drivers_orbital_hid::init,"protocol")?,U,&[])?,S("OrbitalMouseClient"))?,&[c.get(this,S("device"))?])?)?};}
let _=c.wait(c.method(c.get(this,S("client"))?,S("open"),&[])?)?;
}
Ok(U)
}
// OrbitalHidClient_close @ 26
fn v_OrbitalHidClient_close_10(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

let _=c.wait('v_opt_11: {{let recv=c.get(this,S("client"))?;if recv.nil(){break 'v_opt_11 U;}c.method(recv,S("close"),&[])?}})?;
}
Ok(U)
}
// OrbitalHidClient_getDpiOptions @ 29
fn v_OrbitalHidClient_getDpiOptions_12(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_values_13=Cell::new(U);
store(&v_values_13,c.list(&[]));
{let v_dpi_15=Cell::new(U);store(&v_dpi_15,D(50.0));'v_loop_14: while c.truth(B(c.cmp(v_dpi_15.get(),D(30000.0))<=0.0)){c.step()?;'v_loop_14_next: {let _=c.method(v_values_13.get(),S("push"),&[v_dpi_15.get()])?;}let _={let old=v_dpi_15.get();let new=c.add(old,D(50.0));store(&v_dpi_15,new);new};}}
return Ok(v_values_13.get());
}
Ok(U)
}
// OrbitalHidClient_readStatus @ 35
fn v_OrbitalHidClient_readStatus_16(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_snapshot_17=Cell::new(U);
let v_identity_18=Cell::new(U);
let v_settings_19=Cell::new(U);
let v_power_20=Cell::new(U);
let v_stage_21=Cell::new(U);
let v_definition_22=Cell::new(U);
let _=c.wait(c.method(this,S("open"),&[])?)?;
store(&v_snapshot_17,c.wait(c.method(c.get(this,S("client"))?,S("readEverything"),&[])?)?);
let v_v_23=v_snapshot_17.get();store(&v_identity_18,c.get(v_v_23,S("identity"))?);store(&v_settings_19,c.get(v_v_23,S("settings"))?);store(&v_power_20,c.get(v_v_23,S("power"))?);
let _={let obj=this;let key=S("settings");c.set(obj,key,v_settings_19.get())?};
store(&v_stage_21,{let left=c.get(c.get(v_settings_19.get(),S("dpiStages"))?,c.get(v_settings_19.get(),S("activeDpiStage"))?)?;if left.nil(){c.list(&[D(800.0),D(800.0)])}else{left}});
store(&v_definition_22,c.method(c.load("m_orbital_index",super::m_orbital_index::init,"ORBITAL_DEVICES")?,S("get"),&[c.get(c.get(this,S("device"))?,S("productId"))?])?);
return Ok(c.obj(&[(S("brand"),S("Orbital")),
(S("name"),{let left=c.get(v_identity_18.get(),S("productName"))?;if !c.truth(left){c.get(v_definition_22.get(),S("name"))?}else{left}}),
(S("ui"),c.obj(&[(S("defaultDisplayName"),c.get(v_definition_22.get(),S("name"))?),
(S("hideLodLow"),B(false)),
(S("hideUnsupportedPollingRates"),B(true))])),
(S("batteryPercent"),{if c.truth(c.get(v_definition_22.get(),S("receiver"))?){c.get(v_power_20.get(),S("percent"))?}else{Null}}),
(S("batteryState"),{if c.truth(B(c.eq(c.get(v_power_20.get(),S("state"))?,D(2.0)))){S("Full")}else{{if c.truth({let left=B(c.eq(c.get(v_power_20.get(),S("state"))?,D(1.0)));if !c.truth(left){B(c.eq(c.get(v_power_20.get(),S("state"))?,D(3.0)))}else{left}}){S("Charging")}else{S("Discharging")}}}}),
(S("dpi"),c.get(v_stage_21.get(),D(0.0))?),
(S("dpiY"),c.get(v_stage_21.get(),D(1.0))?),
(S("supportsSeparateDpiAxes"),B(true)),
(S("pollingRateHz"),c.get(v_settings_19.get(),S("reportRateHz"))?),
(S("supportedPollingRates"),c.method(c.load("m_orbital_index",super::m_orbital_index::init,"ORBITAL_REPORT_RATES_HZ")?,S("slice"),&[D(0.0),c.add(c.get(c.get(v_identity_18.get(),S("definition"))?,S("maxReportRateIndex"))?,D(1.0))])?),
(S("activeProfile"),c.add(c.get(v_power_20.get(),S("profile"))?,D(1.0))),
(S("connectionType"),{if c.truth(c.get(v_definition_22.get(),S("receiver"))?){S("Wireless")}else{S("Wired")}}),
(S("motionSync"),c.get(c.get(v_settings_19.get(),S("sensor"))?,S("motionSync"))?),
(S("debounceMs"),c.get(v_settings_19.get(),S("debounceMs"))?),
(S("sleepTimeout"),c.get(v_settings_19.get(),S("sleepSeconds"))?),
(S("angleSnapping"),c.get(c.get(v_settings_19.get(),S("sensor"))?,S("angleSnapping"))?),
(S("rippleControl"),c.get(c.get(v_settings_19.get(),S("sensor"))?,S("rippleControl"))?),
(S("performanceMode"),c.get(c.get(v_settings_19.get(),S("sensor"))?,S("maxSpeedMode"))?),
(S("angleTuning"),c.get(c.get(v_settings_19.get(),S("sensor"))?,S("angleTuning"))?),
(S("liftOffDistance"),c.get(c.list(&[S("Low"),S("Medium"),S("High")]),c.get(c.get(v_settings_19.get(),S("sensor"))?,S("liftOffDistance"))?)?),
(S("firmware"),c.list(&[c.concat(&[S(""),c.method(c.get(v_settings_19.get(),S("protocol"))?,S("toUpperCase"),&[])?,S(" protocol")])]))]));
}
Ok(U)
}
// OrbitalHidClient_apply @ 66
fn v_OrbitalHidClient_apply_24(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_changes_25=Cell::new(U);
store(&v_changes_25,arg(args,0));
{

let _=c.wait(c.method(this,S("open"),&[])?)?;
let _=c.wait(c.method(c.get(this,S("client"))?,S("applySettings"),&[v_changes_25.get()])?)?;
let _={let obj=this;let key=S("settings");c.set(obj,key,Null)?};
}
Ok(U)
}
// callback @ 73
fn v_callback_31(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_dpi_27=caps[0];
let v_dpiY_28=caps[1];
let v_pair_32=Cell::new(U);
let v_index_33=Cell::new(U);
store(&v_pair_32,arg(args,0));
store(&v_index_33,arg(args,1));
Ok({if c.truth(B(c.eq(v_index_33.get(),c.get(c.get(this,S("settings"))?,S("activeDpiStage"))?))){c.list(&[c.val(v_dpi_27),c.val(v_dpiY_28)])}else{v_pair_32.get()}})
}
// OrbitalHidClient_setDpi @ 71
fn v_OrbitalHidClient_setDpi_26(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_dpi_27=c.slot(U);
let v_dpiY_28=c.slot(U);
c.assign(v_dpi_27,arg(args,0));
let v_v_29=arg(args,1);c.assign(v_dpiY_28,if v_v_29.undef(){c.val(v_dpi_27)}else{v_v_29});
{
let v_stages_30=Cell::new(U);
let _=c.wait(c.method(this,S("readStatus"),&[])?)?;
store(&v_stages_30,c.method(c.get(c.get(this,S("settings"))?,S("dpiStages"))?,S("map"),&[c.func(v_callback_31,false,Some(this),&[v_dpi_27,v_dpiY_28])])?);
let _=c.wait(c.method(this,S("apply"),&[c.obj(&[(S("dpiStages"),v_stages_30.get()),
(S("activeDpiStage"),c.get(c.get(this,S("settings"))?,S("activeDpiStage"))?)])])?)?;
}
Ok(U)
}
// OrbitalHidClient_setPollingRate @ 76
fn v_OrbitalHidClient_setPollingRate_34(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_rate_35=Cell::new(U);
store(&v_rate_35,arg(args,0));
{

let _=c.wait(c.method(this,S("apply"),&[c.obj(&[(S("reportRateIndex"),c.method(c.load("m_orbital_index",super::m_orbital_index::init,"ORBITAL_REPORT_RATES_HZ")?,S("indexOf"),&[v_rate_35.get()])?)])])?)?;
}
Ok(U)
}
// OrbitalHidClient_setLiftOffDistance @ 77
fn v_OrbitalHidClient_setLiftOffDistance_36(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_lod_37=Cell::new(U);
store(&v_lod_37,arg(args,0));
{

let _=c.wait(c.method(this,S("apply"),&[c.obj(&[(S("liftOffDistance"),c.method(c.list(&[S("Low"),S("Medium"),S("High")]),S("indexOf"),&[v_lod_37.get()])?)])])?)?;
}
Ok(U)
}
// OrbitalHidClient_setMotionSync @ 78
fn v_OrbitalHidClient_setMotionSync_38(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_enabled_39=Cell::new(U);
store(&v_enabled_39,arg(args,0));
{

let _=c.wait(c.method(this,S("apply"),&[c.obj(&[(S("motionSync"),v_enabled_39.get())])])?)?;
}
Ok(U)
}
// OrbitalHidClient_setAngleSnapping @ 79
fn v_OrbitalHidClient_setAngleSnapping_40(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_enabled_41=Cell::new(U);
store(&v_enabled_41,arg(args,0));
{

let _=c.wait(c.method(this,S("apply"),&[c.obj(&[(S("angleSnapping"),v_enabled_41.get())])])?)?;
}
Ok(U)
}
// OrbitalHidClient_setRippleControl @ 80
fn v_OrbitalHidClient_setRippleControl_42(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_enabled_43=Cell::new(U);
store(&v_enabled_43,arg(args,0));
{

let _=c.wait(c.method(this,S("apply"),&[c.obj(&[(S("rippleControl"),v_enabled_43.get())])])?)?;
}
Ok(U)
}
// OrbitalHidClient_setPerformanceMode @ 81
fn v_OrbitalHidClient_setPerformanceMode_44(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_enabled_45=Cell::new(U);
store(&v_enabled_45,arg(args,0));
{

let _=c.wait(c.method(this,S("apply"),&[c.obj(&[(S("highPerformance"),v_enabled_45.get())])])?)?;
}
Ok(U)
}
// OrbitalHidClient_setDebounceTime @ 82
fn v_OrbitalHidClient_setDebounceTime_46(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_value_47=Cell::new(U);
store(&v_value_47,arg(args,0));
{

let _=c.wait(c.method(this,S("apply"),&[c.obj(&[(S("debounceMs"),v_value_47.get())])])?)?;
}
Ok(U)
}
// OrbitalHidClient_setSleepTimeout @ 83
fn v_OrbitalHidClient_setSleepTimeout_48(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_value_49=Cell::new(U);
store(&v_value_49,arg(args,0));
{

let _=c.wait(c.method(this,S("apply"),&[c.obj(&[(S("sleepSeconds"),v_value_49.get())])])?)?;
}
Ok(U)
}
// OrbitalHidClient_fields @ 0
fn v_OrbitalHidClient_fields_50(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

let _={let obj=this;let key=S("client");c.set(obj,key,Null)?};
let _={let obj=this;let key=S("settings");c.set(obj,key,Null)?};
let _={let obj=this;let key=S("device");c.set(obj,key,U)?};
}
Ok(U)
}
