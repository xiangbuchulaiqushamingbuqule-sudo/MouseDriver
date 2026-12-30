// Native Rust port of @openmouse/protocol 0.92.0. AGPL-3.0-or-later. See tools/translate.mjs.
// drivers/bytech/hid.js
use crate::*;
pub(super) fn init(c:&Ctx)->R{
let this=U;
c.define("m_drivers_bytech_hid","BytechHidClient",{let class=c.class("BytechHidClient",U,c.func(v_BytechHidClient_fields_119,false,None,&[]),c.func(v_BytechHidClient_constructor_1,false,None,&[]),&[(true,false,"isSupported",c.func(v_BytechHidClient_isSupported_3,false,None,&[])),
(false,false,"open",c.func(v_BytechHidClient_open_10,true,None,&[])),
(false,false,"close",c.func(v_BytechHidClient_close_11,true,None,&[])),
(false,false,"startNotifications",c.func(v_BytechHidClient_startNotifications_12,true,None,&[])),
(false,false,"displayName",c.func(v_BytechHidClient_displayName_13,false,None,&[])),
(false,false,"deviceBrand",c.func(v_BytechHidClient_deviceBrand_14,false,None,&[])),
(false,false,"isWireless",c.func(v_BytechHidClient_isWireless_15,false,None,&[])),
(false,false,"getSupportedPollingRates",c.func(v_BytechHidClient_getSupportedPollingRates_16,false,None,&[])),
(false,false,"getDpiOptions",c.func(v_BytechHidClient_getDpiOptions_17,false,None,&[])),
(false,false,"getDebounceMaxMs",c.func(v_BytechHidClient_getDebounceMaxMs_18,false,None,&[])),
(false,false,"getDebounceOptions",c.func(v_BytechHidClient_getDebounceOptions_19,false,None,&[])),
(false,false,"getSleepOptions",c.func(v_BytechHidClient_getSleepOptions_23,false,None,&[])),
(false,false,"exchange",c.func(v_BytechHidClient_exchange_24,true,None,&[])),
(false,false,"run",c.func(v_BytechHidClient_run_37,false,None,&[])),
(false,false,"delay",c.func(v_BytechHidClient_delay_41,false,None,&[])),
(false,false,"readStatus",c.func(v_BytechHidClient_readStatus_45,true,None,&[])),
(false,false,"setPollingRate",c.func(v_BytechHidClient_setPollingRate_71,true,None,&[])),
(false,false,"setDpi",c.func(v_BytechHidClient_setDpi_76,true,None,&[])),
(false,false,"setActiveDpiStage",c.func(v_BytechHidClient_setActiveDpiStage_78,true,None,&[])),
(false,false,"setDpiStageValue",c.func(v_BytechHidClient_setDpiStageValue_83,true,None,&[])),
(false,false,"setDpiStageCount",c.func(v_BytechHidClient_setDpiStageCount_88,true,None,&[])),
(false,false,"setLiftOffDistance",c.func(v_BytechHidClient_setLiftOffDistance_93,true,None,&[])),
(false,false,"setMotionSync",c.func(v_BytechHidClient_setMotionSync_96,true,None,&[])),
(false,false,"setAngleSnapping",c.func(v_BytechHidClient_setAngleSnapping_99,true,None,&[])),
(false,false,"setRippleControl",c.func(v_BytechHidClient_setRippleControl_102,true,None,&[])),
(false,false,"setDebounceTime",c.func(v_BytechHidClient_setDebounceTime_105,true,None,&[])),
(false,false,"setSleepTimeout",c.func(v_BytechHidClient_setSleepTimeout_108,true,None,&[])),
(false,false,"setPowerMode",c.func(v_BytechHidClient_setPowerMode_113,true,None,&[])),
(false,false,"syncSensorOptions",c.func(v_BytechHidClient_syncSensorOptions_117,true,None,&[]))]);class});
Ok(U)
}
// BytechHidClient_constructor @ 19
fn v_BytechHidClient_constructor_1(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_2=Cell::new(U);
store(&v_device_2,arg(args,0));
{

let _={let obj=this;let key=S("device");c.set(obj,key,v_device_2.get())?};
}
Ok(U)
}
// callback @ 27
fn v_callback_8(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_r_9=Cell::new(U);
store(&v_r_9,arg(args,0));
Ok(B(c.eq(c.get(v_r_9.get(),S("reportId"))?,c.load("m_bytech_index",super::m_bytech_index::init,"BYTECH_REPORT_ID")?)))
}
// callback @ 25
fn v_callback_6(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_search_5=caps[0];
let v_collection_7=Cell::new(U);
store(&v_collection_7,arg(args,0));
Ok({let left={let left={let left=B(c.eq(c.get(v_collection_7.get(),S("usagePage"))?,c.load("m_bytech_index",super::m_bytech_index::init,"BYTECH_USAGE_PAGE")?));if c.truth(left){B(c.eq(c.get(v_collection_7.get(),S("usage"))?,c.load("m_bytech_index",super::m_bytech_index::init,"BYTECH_USAGE")?))}else{left}};if c.truth(left){c.method(c.get(v_collection_7.get(),S("featureReports"))?,S("some"),&[c.func(v_callback_8,false,Some(this),&[])])?}else{left}};if !c.truth(left){c.method(c.get(v_collection_7.get(),S("children"))?,S("some"),&[c.val(v_search_5)])?}else{left}})
}
// BytechHidClient_isSupported @ 22
fn v_BytechHidClient_isSupported_3(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_4=Cell::new(U);
store(&v_device_4,arg(args,0));
{
let v_search_5=c.slot(U);
if c.truth(B(!c.eq(c.get(v_device_4.get(),S("vendorId"))?,c.load("m_bytech_index",super::m_bytech_index::init,"BYTECH_VENDOR_ID")?))){return Ok(B(false));}
c.assign(v_search_5,c.func(v_callback_6,false,Some(this),&[v_search_5]));
return Ok(c.method(c.get(v_device_4.get(),S("collections"))?,S("some"),&[c.val(v_search_5)])?);
}
Ok(U)
}
// BytechHidClient_open @ 31
fn v_BytechHidClient_open_10(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

if c.truth(B(!c.truth(c.get(c.get(this,S("device"))?,S("opened"))?))){let _=c.wait(c.method(c.get(this,S("device"))?,S("open"),&[])?)?;}
}
Ok(U)
}
// BytechHidClient_close @ 35
fn v_BytechHidClient_close_11(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

let _={let obj=this;let key=S("lastStatus");c.set(obj,key,Null)?};
let _={let obj=this;let key=S("dpiStagesLoaded");c.set(obj,key,B(false))?};
if c.truth(c.get(c.get(this,S("device"))?,S("opened"))?){let _=c.wait(c.method(c.get(this,S("device"))?,S("close"),&[])?)?;}
}
Ok(U)
}
// BytechHidClient_startNotifications @ 41
fn v_BytechHidClient_startNotifications_12(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(B(false));
}
Ok(U)
}
// BytechHidClient_displayName @ 44
fn v_BytechHidClient_displayName_13(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

if c.truth(B(c.eq(c.get(c.get(this,S("device"))?,S("productId"))?,D(4117.0)))){return Ok(S("IPI Float 88 (Wired)"));}
if c.truth(B(c.eq(c.get(c.get(this,S("device"))?,S("productId"))?,D(4116.0)))){return Ok(S("IPI Float 88 (Wireless)"));}
return Ok(S("IPI Float 88"));
}
Ok(U)
}
// BytechHidClient_deviceBrand @ 51
fn v_BytechHidClient_deviceBrand_14(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(S("IPI"));
}
Ok(U)
}
// BytechHidClient_isWireless @ 54
fn v_BytechHidClient_isWireless_15(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(B(c.eq(c.get(c.get(this,S("device"))?,S("productId"))?,D(4116.0))));
}
Ok(U)
}
// BytechHidClient_getSupportedPollingRates @ 57
fn v_BytechHidClient_getSupportedPollingRates_16(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.list(&[D(125.0),D(250.0),D(500.0),D(1000.0),D(2000.0),D(4000.0),D(8000.0)]));
}
Ok(U)
}
// BytechHidClient_getDpiOptions @ 60
fn v_BytechHidClient_getDpiOptions_17(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.list(&[D(400.0),D(800.0),D(1200.0),D(1600.0),D(2400.0),D(3200.0),D(6400.0),D(12000.0),D(26000.0),D(42000.0)]));
}
Ok(U)
}
// BytechHidClient_getDebounceMaxMs @ 63
fn v_BytechHidClient_getDebounceMaxMs_18(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(D(60.0));
}
Ok(U)
}
// callback @ 67
fn v_callback_20(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v___21=Cell::new(U);
let v_i_22=Cell::new(U);
store(&v___21,arg(args,0));
store(&v_i_22,arg(args,1));
Ok(v_i_22.get())
}
// BytechHidClient_getDebounceOptions @ 66
fn v_BytechHidClient_getDebounceOptions_19(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.method(c.global("Array"),S("from"),&[c.obj(&[(S("length"),D(61.0))]),c.func(v_callback_20,false,Some(this),&[])])?);
}
Ok(U)
}
// BytechHidClient_getSleepOptions @ 69
fn v_BytechHidClient_getSleepOptions_23(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.list(&[D(60.0),D(120.0),D(180.0),D(300.0),D(600.0),D(900.0),D(1800.0)]));
}
Ok(U)
}
// callback @ 74
fn v_callback_29(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_requestPayload_25=caps[0];


Ok(c.method(c.get(this,S("device"))?,S("sendFeatureReport"),&[c.load("m_bytech_index",super::m_bytech_index::init,"BYTECH_REPORT_ID")?,c.val(v_requestPayload_25)])?)
}
// callback @ 78
fn v_callback_35(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(c.method(c.get(this,S("device"))?,S("receiveFeatureReport"),&[c.load("m_bytech_index",super::m_bytech_index::init,"BYTECH_REPORT_ID")?])?)
}
// callback @ 85
fn v_callback_36(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(c.method(c.get(this,S("device"))?,S("receiveFeatureReport"),&[c.load("m_bytech_index",super::m_bytech_index::init,"BYTECH_REPORT_ID")?])?)
}
// BytechHidClient_exchange @ 72
fn v_BytechHidClient_exchange_24(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_requestPayload_25=c.slot(U);
c.assign(v_requestPayload_25,arg(args,0));
{
let v_expectedEcho_26=Cell::new(U);
let v_view_27=Cell::new(U);
let v_full_28=Cell::new(U);
let _=c.wait(c.method(this,S("open"),&[])?)?;
let _=c.wait(c.method(this,S("run"),&[c.func(v_callback_29,false,Some(this),&[v_requestPayload_25])])?)?;
store(&v_expectedEcho_26,c.get(c.val(v_requestPayload_25),D(3.0))?);
{let v_attempt_31=Cell::new(U);store(&v_attempt_31,D(0.0));'v_loop_30: while c.truth(B(c.cmp(v_attempt_31.get(),D(5.0))<0.0)){c.step()?;'v_loop_30_next: {{
let v_view_32=Cell::new(U);
let v_full_33=Cell::new(U);
let v_payload_34=Cell::new(U);
let _=c.wait(c.method(this,S("delay"),&[{if c.truth(B(c.eq(v_attempt_31.get(),D(0.0)))){D(30.0)}else{D(40.0)}}])?)?;
store(&v_view_32,c.wait(c.method(this,S("run"),&[c.func(v_callback_35,false,Some(this),&[])])?)?);
store(&v_full_33,c.new_(c.global("Uint8Array"),&[c.get(v_view_32.get(),S("buffer"))?,c.get(v_view_32.get(),S("byteOffset"))?,c.get(v_view_32.get(),S("byteLength"))?])?);
store(&v_payload_34,{if c.truth({let left=B(c.cmp(c.get(v_full_33.get(),S("length"))?,D(0.0))>0.0);if c.truth(left){B(c.eq(c.get(v_full_33.get(),D(0.0))?,c.load("m_bytech_index",super::m_bytech_index::init,"BYTECH_REPORT_ID")?))}else{left}}){c.method(v_full_33.get(),S("subarray"),&[D(1.0)])?}else{v_full_33.get()}});
if c.truth({let left=B(c.eq(v_expectedEcho_26.get(),U));if !c.truth(left){{let left=B(c.cmp(c.get(v_payload_34.get(),S("length"))?,D(3.0))>0.0);if c.truth(left){B(c.eq(c.get(v_payload_34.get(),D(3.0))?,v_expectedEcho_26.get()))}else{left}}}else{left}}){{

return Ok(v_payload_34.get());
}}
}}let _={let old=v_attempt_31.get();let new=c.add(old,D(1.0));store(&v_attempt_31,new);old};}}
store(&v_view_27,c.wait(c.method(this,S("run"),&[c.func(v_callback_36,false,Some(this),&[])])?)?);
store(&v_full_28,c.new_(c.global("Uint8Array"),&[c.get(v_view_27.get(),S("buffer"))?,c.get(v_view_27.get(),S("byteOffset"))?,c.get(v_view_27.get(),S("byteLength"))?])?);
return Ok({if c.truth({let left=B(c.cmp(c.get(v_full_28.get(),S("length"))?,D(0.0))>0.0);if c.truth(left){B(c.eq(c.get(v_full_28.get(),D(0.0))?,c.load("m_bytech_index",super::m_bytech_index::init,"BYTECH_REPORT_ID")?))}else{left}}){c.method(v_full_28.get(),S("subarray"),&[D(1.0)])?}else{v_full_28.get()}});
}
Ok(U)
}
// callback @ 91
fn v_callback_40(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(U)
}
// BytechHidClient_run @ 89
fn v_BytechHidClient_run_37(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_task_38=Cell::new(U);
store(&v_task_38,arg(args,0));
{
let v_next_39=Cell::new(U);
store(&v_next_39,c.method(c.get(this,S("queue"))?,S("then"),&[v_task_38.get(),v_task_38.get()])?);
let _={let obj=this;let key=S("queue");c.set(obj,key,c.method(v_next_39.get(),S("catch"),&[c.func(v_callback_40,false,Some(this),&[])])?)?};
return Ok(v_next_39.get());
}
Ok(U)
}
// callback @ 95
fn v_callback_43(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_ms_42=caps[0];
let v_resolve_44=Cell::new(U);
store(&v_resolve_44,arg(args,0));
Ok(c.call(c.global("setTimeout"),U,&[v_resolve_44.get(),c.val(v_ms_42)])?)
}
// BytechHidClient_delay @ 94
fn v_BytechHidClient_delay_41(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_ms_42=c.slot(U);
c.assign(v_ms_42,arg(args,0));
{

return Ok(c.new_(c.global("Promise"),&[c.func(v_callback_43,false,Some(this),&[v_ms_42])])?);
}
Ok(U)
}
// BytechHidClient_readStatus @ 97
fn v_BytechHidClient_readStatus_45(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_sensorResp_46=Cell::new(U);
let v_pollingRateHz_47=Cell::new(U);
let v_lod_48=Cell::new(U);
let v_batteryPercent_49=Cell::new(U);
let v_activeDpi_50=Cell::new(U);
let v_powerMode_51=Cell::new(U);
let _=c.wait(c.method(this,S("open"),&[])?)?;
store(&v_sensorResp_46,c.wait(c.method(this,S("exchange"),&[c.call(c.load("m_bytech_index",super::m_bytech_index::init,"bytechBuildSensorQuery")?,U,&[])?])?)?);
store(&v_pollingRateHz_47,D(1000.0));
store(&v_lod_48,S("Low"));
if c.truth(B(c.cmp(c.get(v_sensorResp_46.get(),S("length"))?,D(14.0))>0.0)){{
let v_isWireless_52=Cell::new(U);
let v_rateCode_53=Cell::new(U);
let v_activeProfileVal_54=Cell::new(U);
let v_highNibble_55=Cell::new(U);
let v_lowNibble_56=Cell::new(U);
let v_flags_57=Cell::new(U);
store(&v_isWireless_52,c.method(this,S("isWireless"),&[])?);
store(&v_rateCode_53,{if c.truth(v_isWireless_52.get()){D((c.int(c.get(v_sensorResp_46.get(),D(6.0))?)&c.int(D(7.0)))as f64)}else{D((c.int(D((c.int(c.get(v_sensorResp_46.get(),D(6.0))?)&c.int(D(112.0)))as f64))>>(c.int(D(4.0))&31))as f64)}});
let _={store(&v_pollingRateHz_47,c.call(c.load("m_bytech_index",super::m_bytech_index::init,"bytechPollingCodeToHz")?,U,&[v_rateCode_53.get()])?)};
store(&v_activeProfileVal_54,{let left=c.get(v_sensorResp_46.get(),D(7.0))?;if left.nil(){D(0.0)}else{left}});
store(&v_highNibble_55,D((c.int(D((c.int(v_activeProfileVal_54.get())>>(c.int(D(4.0))&31))as f64))&c.int(D(15.0)))as f64));
let _={let obj=this;let key=S("cachedActiveStage");c.set(obj,key,c.method(c.global("Math"),S("max"),&[D(0.0),c.method(c.global("Math"),S("min"),&[D(5.0),{if c.truth(B(c.cmp(v_highNibble_55.get(),D(0.0))>0.0)){D(c.num(v_highNibble_55.get())-c.num(D(1.0)))}else{D(0.0)}}])?])?)?};
store(&v_lowNibble_56,D((c.int(v_activeProfileVal_54.get())&c.int(D(15.0)))as f64));
if c.truth({let left=B(c.cmp(v_lowNibble_56.get(),D(1.0))>=0.0);if c.truth(left){B(c.cmp(v_lowNibble_56.get(),D(6.0))<=0.0)}else{left}}){{

let _={let obj=this;let key=S("cachedStageCount");c.set(obj,key,v_lowNibble_56.get())?};
}}
let _={let obj=this;let key=S("cachedLod");c.set(obj,key,{let left=c.get(v_sensorResp_46.get(),D(8.0))?;if left.nil(){D(1.0)}else{left}})?};
let _={store(&v_lod_48,{if c.truth(B(c.eq(c.get(this,S("cachedLod"))?,D(2.0)))){S("High")}else{S("Low")}})};
let _={let obj=this;let key=S("cachedDebounce");c.set(obj,key,{let left=c.get(v_sensorResp_46.get(),D(9.0))?;if left.nil(){D(2.0)}else{left}})?};
store(&v_flags_57,{let left=c.get(v_sensorResp_46.get(),D(10.0))?;if left.nil(){D(0.0)}else{left}});
let _={let obj=this;let key=S("cachedAngleSnap");c.set(obj,key,B(c.eq(D((c.int(v_flags_57.get())&c.int(D(1.0)))as f64),D(1.0))))?};
let _={let obj=this;let key=S("cachedGlassMode");c.set(obj,key,B(c.eq(D((c.int(D((c.int(v_flags_57.get())&c.int(D(2.0)))as f64))>>(c.int(D(1.0))&31))as f64),D(1.0))))?};
let _={let obj=this;let key=S("cachedRippleControl");c.set(obj,key,B(c.eq(D((c.int(D((c.int(v_flags_57.get())&c.int(D(16.0)))as f64))>>(c.int(D(4.0))&31))as f64),D(1.0))))?};
let _={let obj=this;let key=S("cachedMotionSync");c.set(obj,key,B(c.eq(D((c.int(D((c.int(v_flags_57.get())&c.int(D(32.0)))as f64))>>(c.int(D(5.0))&31))as f64),D(1.0))))?};
let _={let obj=this;let key=S("cachedWorkSpeedMode");c.set(obj,key,D((c.int(D((c.int(v_flags_57.get())&c.int(D(192.0)))as f64))>>(c.int(D(6.0))&31))as f64))?};
let _={let obj=this;let key=S("cachedSleepSeconds");c.set(obj,key,{if c.truth({let left=B(c.cmp(c.get(v_sensorResp_46.get(),S("length"))?,D(13.0))>0.0);if c.truth(left){B(c.cmp(c.get(v_sensorResp_46.get(),D(13.0))?,D(0.0))>0.0)}else{left}}){D(c.num(c.get(v_sensorResp_46.get(),D(13.0))?)*c.num(D(30.0)))}else{D(60.0)}})?};
}}
store(&v_batteryPercent_49,Null);
{let result=match (||->Result<Flow,V>{{
let v_basicResp_58=Cell::new(U);
store(&v_basicResp_58,c.wait(c.method(this,S("exchange"),&[c.call(c.load("m_bytech_index",super::m_bytech_index::init,"bytechBuildBasicInfoQuery")?,U,&[])?])?)?);
if c.truth(B(c.cmp(c.get(v_basicResp_58.get(),S("length"))?,D(5.0))>0.0)){{
let v_rawBat_59=Cell::new(U);
store(&v_rawBat_59,c.get(v_basicResp_58.get(),D(5.0))?);
if c.truth(B(c.cmp(v_rawBat_59.get(),D(100.0))<=0.0)){{

let _={store(&v_batteryPercent_49,v_rawBat_59.get())};
}}else{if c.truth(B(c.eq(v_rawBat_59.get(),D(228.0)))){{

let _={store(&v_batteryPercent_49,D(100.0))};
}}}
}}
}Ok(Flow::Next)})(){Err(caught)=>(||->Result<Flow,V>{{


}Ok(Flow::Next)})(),other=>other};match result? {Flow::Next=>{},Flow::Return(v)=>{return Ok(v);},Flow::Break=>{unreachable!();},Flow::Continue=>{unreachable!();}}}
if c.truth(B(!c.truth(c.get(this,S("dpiStagesLoaded"))?))){{

{let result=match (||->Result<Flow,V>{{
let v_allChunks_60=Cell::new(U);
let v_decodedStages_61=Cell::new(U);
store(&v_allChunks_60,c.list(&[]));
{let v_step_63=Cell::new(U);store(&v_step_63,D(0.0));'v_loop_62: while c.truth(B(c.cmp(v_step_63.get(),D(6.0))<0.0)){c.step()?;'v_loop_62_next: {{
let v_chunkResp_64=Cell::new(U);
let v_startOffset_65=Cell::new(U);
store(&v_chunkResp_64,c.wait(c.method(this,S("exchange"),&[c.call(c.load("m_bytech_index",super::m_bytech_index::init,"bytechBuildDpiStagesQuery")?,U,&[v_step_63.get()])?])?)?);
store(&v_startOffset_65,{if c.truth(B(c.eq(v_step_63.get(),D(0.0)))){D(6.0)}else{D(5.0)}});
{let v_i_67=Cell::new(U);store(&v_i_67,v_startOffset_65.get());'v_loop_66: while c.truth(B(c.cmp(v_i_67.get(),c.method(c.global("Math"),S("min"),&[c.get(v_chunkResp_64.get(),S("length"))?,D(15.0)])?)<0.0)){c.step()?;'v_loop_66_next: {{

let _=c.method(v_allChunks_60.get(),S("push"),&[c.get(v_chunkResp_64.get(),v_i_67.get())?])?;
}}let _={let old=v_i_67.get();let new=c.add(old,D(1.0));store(&v_i_67,new);old};}}
}}let _={let old=v_step_63.get();let new=c.add(old,D(1.0));store(&v_step_63,new);old};}}
store(&v_decodedStages_61,c.list(&[]));
{let v_o_69=Cell::new(U);store(&v_o_69,D(0.0));'v_loop_68: while c.truth(B(c.cmp(v_o_69.get(),D(12.0))<0.0)){c.step()?;'v_loop_68_next: {{

if c.truth(B(c.cmp(c.add(v_o_69.get(),D(1.0)),c.get(v_allChunks_60.get(),S("length"))?)<0.0)){{
let v_val_70=Cell::new(U);
store(&v_val_70,c.call(c.load("m_bytech_index",super::m_bytech_index::init,"bytechDecodeDpiValue")?,U,&[c.get(v_allChunks_60.get(),v_o_69.get())?,c.get(v_allChunks_60.get(),c.add(v_o_69.get(),D(1.0)))?])?);
if c.truth({let left=B(c.cmp(v_val_70.get(),D(50.0))>=0.0);if c.truth(left){B(c.cmp(v_val_70.get(),D(42000.0))<=0.0)}else{left}}){{

let _=c.method(v_decodedStages_61.get(),S("push"),&[v_val_70.get()])?;
}}
}}
}}let _={let old=v_o_69.get();let new=c.add(old,D(2.0));store(&v_o_69,new);new};}}
if c.truth(B(c.cmp(c.get(v_decodedStages_61.get(),S("length"))?,D(6.0))>=0.0)){{

let _={let obj=this;let key=S("cachedDpiStages");c.set(obj,key,c.method(v_decodedStages_61.get(),S("slice"),&[D(0.0),D(6.0)])?)?};
let _={let obj=this;let key=S("dpiStagesLoaded");c.set(obj,key,B(true))?};
}}
}Ok(Flow::Next)})(){Err(caught)=>(||->Result<Flow,V>{{


}Ok(Flow::Next)})(),other=>other};match result? {Flow::Next=>{},Flow::Return(v)=>{return Ok(v);},Flow::Break=>{unreachable!();},Flow::Continue=>{unreachable!();}}}
}}
store(&v_activeDpi_50,{let left=c.get(c.get(this,S("cachedDpiStages"))?,c.get(this,S("cachedActiveStage"))?)?;if left.nil(){D(800.0)}else{left}});
store(&v_powerMode_51,{if c.truth(B(c.eq(c.get(this,S("cachedWorkSpeedMode"))?,D(2.0)))){S("Game")}else{{if c.truth(B(c.eq(c.get(this,S("cachedWorkSpeedMode"))?,D(1.0)))){S("High Speed")}else{S("Normal")}}}});
return Ok({let obj=this;let key=S("lastStatus");c.set(obj,key,c.obj(&[(S("brand"),S("IPI")),
(S("name"),c.method(this,S("displayName"),&[])?),
(S("ui"),c.literal("{\"family\":\"bytech\",\"hideUnsupportedPollingRates\":true,\"forceShowBattery\":true,\"dpiStageEditor\":{\"maxStages\":6,\"countEditable\":true,\"minDpi\":50,\"maxDpi\":42000,\"stepDpi\":50}}")?),
(S("batteryPercent"),v_batteryPercent_49.get()),
(S("batteryState"),{if c.truth(B(!c.eq(v_batteryPercent_49.get(),Null))){{if c.truth(c.method(this,S("isWireless"),&[])?){S("Discharging")}else{S("Charging")}}}else{S("Unknown")}}),
(S("dpi"),v_activeDpi_50.get()),
(S("dpiStages"),c.method(c.get(this,S("cachedDpiStages"))?,S("slice"),&[D(0.0),c.get(this,S("cachedStageCount"))?])?),
(S("activeDpiStage"),c.get(this,S("cachedActiveStage"))?),
(S("pollingRateHz"),v_pollingRateHz_47.get()),
(S("supportedPollingRates"),c.method(this,S("getSupportedPollingRates"),&[])?),
(S("connectionType"),{if c.truth(c.method(this,S("isWireless"),&[])?){S("Wireless")}else{S("Wired")}}),
(S("liftOffDistance"),v_lod_48.get()),
(S("supportedLiftOffDistances"),c.list(&[S("Low"),S("High")])),
(S("angleSnapping"),c.get(this,S("cachedAngleSnap"))?),
(S("motionSync"),c.get(this,S("cachedMotionSync"))?),
(S("rippleControl"),c.get(this,S("cachedRippleControl"))?),
(S("activeProfile"),D(1.0)),
(S("powerMode"),v_powerMode_51.get()),
(S("powerModes"),c.list(&[S("Game"),S("High Speed"),S("Normal")])),
(S("debounceMs"),c.get(this,S("cachedDebounce"))?),
(S("sleepTimeout"),c.get(this,S("cachedSleepSeconds"))?),
(S("firmware"),c.list(&[S("v0117")]))]))?});
}
Ok(U)
}
// BytechHidClient_setPollingRate @ 211
fn v_BytechHidClient_setPollingRate_71(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_hz_72=Cell::new(U);
store(&v_hz_72,arg(args,0));
{
let v_code_73=Cell::new(U);
let v_packet_74=Cell::new(U);
store(&v_code_73,c.call(c.load("m_bytech_index",super::m_bytech_index::init,"bytechPollingHzToCode")?,U,&[v_hz_72.get()])?);
store(&v_packet_74,c.call(c.load("m_bytech_index",super::m_bytech_index::init,"bytechBuildSetPollingRate")?,U,&[v_code_73.get(),c.method(this,S("isWireless"),&[])?])?);
let _=c.wait(c.method(this,S("exchange"),&[v_packet_74.get()])?)?;
let _=c.wait(c.method(this,S("delay"),&[D(100.0)])?)?;
if c.truth(c.get(this,S("lastStatus"))?){let _={let obj=this;let key=S("lastStatus");c.set(obj,key,{let v_obj_75=c.obj(&[]);c.copy(v_obj_75,c.get(this,S("lastStatus"))?)?;
c.set(v_obj_75,S("pollingRateHz"),v_hz_72.get())?;v_obj_75})?};}
return Ok(v_hz_72.get());
}
Ok(U)
}
// BytechHidClient_setDpi @ 220
fn v_BytechHidClient_setDpi_76(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_dpi_77=Cell::new(U);
store(&v_dpi_77,arg(args,0));
{

let _=c.wait(c.method(this,S("setDpiStageValue"),&[c.get(this,S("cachedActiveStage"))?,v_dpi_77.get()])?)?;
return Ok(v_dpi_77.get());
}
Ok(U)
}
// BytechHidClient_setActiveDpiStage @ 224
fn v_BytechHidClient_setActiveDpiStage_78(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_stage_79=Cell::new(U);
store(&v_stage_79,arg(args,0));
{
let v_dpi_80=Cell::new(U);
let v_packet_81=Cell::new(U);
if c.truth({let left=B(c.cmp(v_stage_79.get(),D(0.0))<0.0);if !c.truth(left){B(c.cmp(v_stage_79.get(),c.get(this,S("cachedStageCount"))?)>=0.0)}else{left}}){return Err(c.new_(c.global("RangeError"),&[c.concat(&[S("DPI stage "),v_stage_79.get(),S(" out of range")])])?);}
let _={let obj=this;let key=S("cachedActiveStage");c.set(obj,key,v_stage_79.get())?};
store(&v_dpi_80,{let left=c.get(c.get(this,S("cachedDpiStages"))?,v_stage_79.get())?;if left.nil(){D(800.0)}else{left}});
store(&v_packet_81,c.call(c.load("m_bytech_index",super::m_bytech_index::init,"bytechBuildSetDpi")?,U,&[v_stage_79.get(),v_dpi_80.get(),c.get(this,S("cachedStageCount"))?])?);
let _=c.wait(c.method(this,S("exchange"),&[v_packet_81.get()])?)?;
if c.truth(c.get(this,S("lastStatus"))?){{

let _={let obj=this;let key=S("lastStatus");c.set(obj,key,{let v_obj_82=c.obj(&[]);c.copy(v_obj_82,c.get(this,S("lastStatus"))?)?;
c.set(v_obj_82,S("activeDpiStage"),v_stage_79.get())?;
c.set(v_obj_82,S("dpi"),v_dpi_80.get())?;v_obj_82})?};
}}
return Ok(v_stage_79.get());
}
Ok(U)
}
// BytechHidClient_setDpiStageValue @ 240
fn v_BytechHidClient_setDpiStageValue_83(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_stage_84=Cell::new(U);
let v_dpi_85=Cell::new(U);
store(&v_stage_84,arg(args,0));
store(&v_dpi_85,arg(args,1));
{
let v_packet_86=Cell::new(U);
if c.truth({let left=B(c.cmp(v_stage_84.get(),D(0.0))<0.0);if !c.truth(left){B(c.cmp(v_stage_84.get(),D(6.0))>=0.0)}else{left}}){return Err(c.new_(c.global("RangeError"),&[c.concat(&[S("DPI stage "),v_stage_84.get(),S(" out of range")])])?);}
let _={let obj=c.get(this,S("cachedDpiStages"))?;let key=v_stage_84.get();c.set(obj,key,v_dpi_85.get())?};
store(&v_packet_86,c.call(c.load("m_bytech_index",super::m_bytech_index::init,"bytechBuildSetDpi")?,U,&[c.get(this,S("cachedActiveStage"))?,{let left=c.get(c.get(this,S("cachedDpiStages"))?,c.get(this,S("cachedActiveStage"))?)?;if left.nil(){v_dpi_85.get()}else{left}},c.get(this,S("cachedStageCount"))?])?);
let _=c.wait(c.method(this,S("exchange"),&[v_packet_86.get()])?)?;
if c.truth(c.get(this,S("lastStatus"))?){{

let _={let obj=this;let key=S("lastStatus");c.set(obj,key,{let v_obj_87=c.obj(&[]);c.copy(v_obj_87,c.get(this,S("lastStatus"))?)?;
c.set(v_obj_87,S("dpiStages"),c.method(c.get(this,S("cachedDpiStages"))?,S("slice"),&[D(0.0),c.get(this,S("cachedStageCount"))?])?)?;
c.set(v_obj_87,S("dpi"),{let left=c.get(c.get(this,S("cachedDpiStages"))?,c.get(this,S("cachedActiveStage"))?)?;if left.nil(){v_dpi_85.get()}else{left}})?;v_obj_87})?};
}}
return Ok(v_dpi_85.get());
}
Ok(U)
}
// BytechHidClient_setDpiStageCount @ 255
fn v_BytechHidClient_setDpiStageCount_88(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_count_89=Cell::new(U);
store(&v_count_89,arg(args,0));
{
let v_dpi_90=Cell::new(U);
let v_packet_91=Cell::new(U);
if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_count_89.get()])?));if !c.truth(left){B(c.cmp(v_count_89.get(),D(1.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_count_89.get(),D(6.0))>0.0)}else{left}}){{

return Err(c.new_(c.global("RangeError"),&[S("This mouse holds between 1 and 6 DPI stages.")])?);
}}
let _={let obj=this;let key=S("cachedStageCount");c.set(obj,key,v_count_89.get())?};
if c.truth(B(c.cmp(c.get(this,S("cachedActiveStage"))?,v_count_89.get())>=0.0)){{

let _={let obj=this;let key=S("cachedActiveStage");c.set(obj,key,D(c.num(v_count_89.get())-c.num(D(1.0))))?};
}}
store(&v_dpi_90,{let left=c.get(c.get(this,S("cachedDpiStages"))?,c.get(this,S("cachedActiveStage"))?)?;if left.nil(){D(800.0)}else{left}});
store(&v_packet_91,c.call(c.load("m_bytech_index",super::m_bytech_index::init,"bytechBuildSetDpi")?,U,&[c.get(this,S("cachedActiveStage"))?,v_dpi_90.get(),v_count_89.get()])?);
let _=c.wait(c.method(this,S("exchange"),&[v_packet_91.get()])?)?;
if c.truth(c.get(this,S("lastStatus"))?){{

let _={let obj=this;let key=S("lastStatus");c.set(obj,key,{let v_obj_92=c.obj(&[]);c.copy(v_obj_92,c.get(this,S("lastStatus"))?)?;
c.set(v_obj_92,S("activeDpiStage"),c.get(this,S("cachedActiveStage"))?)?;
c.set(v_obj_92,S("dpi"),v_dpi_90.get())?;
c.set(v_obj_92,S("dpiStages"),c.method(c.get(this,S("cachedDpiStages"))?,S("slice"),&[D(0.0),v_count_89.get()])?)?;v_obj_92})?};
}}
return Ok(v_count_89.get());
}
Ok(U)
}
// BytechHidClient_setLiftOffDistance @ 276
fn v_BytechHidClient_setLiftOffDistance_93(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_lod_94=Cell::new(U);
store(&v_lod_94,arg(args,0));
{

if c.truth(B(c.eq(v_lod_94.get(),S("Medium")))){{

return Err(c.new_(c.global("RangeError"),&[S("This mouse only supports Low (1 mm) and High (2 mm) lift-off distances.")])?);
}}
let _={let obj=this;let key=S("cachedLod");c.set(obj,key,{if c.truth(B(c.eq(v_lod_94.get(),S("High")))){D(2.0)}else{D(1.0)}})?};
let _=c.wait(c.method(this,S("syncSensorOptions"),&[])?)?;
if c.truth(c.get(this,S("lastStatus"))?){let _={let obj=this;let key=S("lastStatus");c.set(obj,key,{let v_obj_95=c.obj(&[]);c.copy(v_obj_95,c.get(this,S("lastStatus"))?)?;
c.set(v_obj_95,S("liftOffDistance"),v_lod_94.get())?;v_obj_95})?};}
return Ok(v_lod_94.get());
}
Ok(U)
}
// BytechHidClient_setMotionSync @ 286
fn v_BytechHidClient_setMotionSync_96(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_enabled_97=Cell::new(U);
store(&v_enabled_97,arg(args,0));
{

let _={let obj=this;let key=S("cachedMotionSync");c.set(obj,key,v_enabled_97.get())?};
let _=c.wait(c.method(this,S("syncSensorOptions"),&[])?)?;
if c.truth(c.get(this,S("lastStatus"))?){let _={let obj=this;let key=S("lastStatus");c.set(obj,key,{let v_obj_98=c.obj(&[]);c.copy(v_obj_98,c.get(this,S("lastStatus"))?)?;
c.set(v_obj_98,S("motionSync"),v_enabled_97.get())?;v_obj_98})?};}
return Ok(v_enabled_97.get());
}
Ok(U)
}
// BytechHidClient_setAngleSnapping @ 293
fn v_BytechHidClient_setAngleSnapping_99(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_enabled_100=Cell::new(U);
store(&v_enabled_100,arg(args,0));
{

let _={let obj=this;let key=S("cachedAngleSnap");c.set(obj,key,v_enabled_100.get())?};
let _=c.wait(c.method(this,S("syncSensorOptions"),&[])?)?;
if c.truth(c.get(this,S("lastStatus"))?){let _={let obj=this;let key=S("lastStatus");c.set(obj,key,{let v_obj_101=c.obj(&[]);c.copy(v_obj_101,c.get(this,S("lastStatus"))?)?;
c.set(v_obj_101,S("angleSnapping"),v_enabled_100.get())?;v_obj_101})?};}
return Ok(v_enabled_100.get());
}
Ok(U)
}
// BytechHidClient_setRippleControl @ 300
fn v_BytechHidClient_setRippleControl_102(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_enabled_103=Cell::new(U);
store(&v_enabled_103,arg(args,0));
{

let _={let obj=this;let key=S("cachedRippleControl");c.set(obj,key,v_enabled_103.get())?};
let _=c.wait(c.method(this,S("syncSensorOptions"),&[])?)?;
if c.truth(c.get(this,S("lastStatus"))?){let _={let obj=this;let key=S("lastStatus");c.set(obj,key,{let v_obj_104=c.obj(&[]);c.copy(v_obj_104,c.get(this,S("lastStatus"))?)?;
c.set(v_obj_104,S("rippleControl"),v_enabled_103.get())?;v_obj_104})?};}
return Ok(v_enabled_103.get());
}
Ok(U)
}
// BytechHidClient_setDebounceTime @ 307
fn v_BytechHidClient_setDebounceTime_105(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_ms_106=Cell::new(U);
store(&v_ms_106,arg(args,0));
{

let _={let obj=this;let key=S("cachedDebounce");c.set(obj,key,c.method(c.global("Math"),S("max"),&[D(0.0),c.method(c.global("Math"),S("min"),&[D(60.0),v_ms_106.get()])?])?)?};
let _=c.wait(c.method(this,S("syncSensorOptions"),&[])?)?;
if c.truth(c.get(this,S("lastStatus"))?){let _={let obj=this;let key=S("lastStatus");c.set(obj,key,{let v_obj_107=c.obj(&[]);c.copy(v_obj_107,c.get(this,S("lastStatus"))?)?;
c.set(v_obj_107,S("debounceMs"),c.get(this,S("cachedDebounce"))?)?;v_obj_107})?};}
return Ok(c.get(this,S("cachedDebounce"))?);
}
Ok(U)
}
// BytechHidClient_setSleepTimeout @ 314
fn v_BytechHidClient_setSleepTimeout_108(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_seconds_109=Cell::new(U);
store(&v_seconds_109,arg(args,0));
{
let v_units_110=Cell::new(U);
let v_packet_111=Cell::new(U);
store(&v_units_110,c.method(c.global("Math"),S("max"),&[D(1.0),c.method(c.global("Math"),S("round"),&[D(c.num(v_seconds_109.get())/c.num(D(30.0)))])?])?);
let _={let obj=this;let key=S("cachedSleepSeconds");c.set(obj,key,D(c.num(v_units_110.get())*c.num(D(30.0))))?};
store(&v_packet_111,c.call(c.load("m_bytech_index",super::m_bytech_index::init,"bytechBuildSetSleep")?,U,&[v_units_110.get()])?);
let _=c.wait(c.method(this,S("exchange"),&[v_packet_111.get()])?)?;
if c.truth(c.get(this,S("lastStatus"))?){let _={let obj=this;let key=S("lastStatus");c.set(obj,key,{let v_obj_112=c.obj(&[]);c.copy(v_obj_112,c.get(this,S("lastStatus"))?)?;
c.set(v_obj_112,S("sleepTimeout"),c.get(this,S("cachedSleepSeconds"))?)?;v_obj_112})?};}
return Ok(c.get(this,S("cachedSleepSeconds"))?);
}
Ok(U)
}
// BytechHidClient_setPowerMode @ 323
fn v_BytechHidClient_setPowerMode_113(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_mode_114=Cell::new(U);
store(&v_mode_114,arg(args,0));
{
let v_code_115=Cell::new(U);
store(&v_code_115,{if c.truth(B(c.eq(v_mode_114.get(),S("Game")))){D(2.0)}else{{if c.truth(B(c.eq(v_mode_114.get(),S("High Speed")))){D(1.0)}else{D(0.0)}}}});
let _={let obj=this;let key=S("cachedWorkSpeedMode");c.set(obj,key,v_code_115.get())?};
let _=c.wait(c.method(this,S("syncSensorOptions"),&[])?)?;
if c.truth(c.get(this,S("lastStatus"))?){let _={let obj=this;let key=S("lastStatus");c.set(obj,key,{let v_obj_116=c.obj(&[]);c.copy(v_obj_116,c.get(this,S("lastStatus"))?)?;
c.set(v_obj_116,S("powerMode"),v_mode_114.get())?;v_obj_116})?};}
return Ok(v_mode_114.get());
}
Ok(U)
}
// BytechHidClient_syncSensorOptions @ 331
fn v_BytechHidClient_syncSensorOptions_117(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_packet_118=Cell::new(U);
store(&v_packet_118,c.call(c.load("m_bytech_index",super::m_bytech_index::init,"bytechBuildSetSensor")?,U,&[c.obj(&[(S("lod"),c.get(this,S("cachedLod"))?),
(S("debounce"),c.get(this,S("cachedDebounce"))?),
(S("angleSnap"),c.get(this,S("cachedAngleSnap"))?),
(S("glassMode"),c.get(this,S("cachedGlassMode"))?),
(S("rippleControl"),c.get(this,S("cachedRippleControl"))?),
(S("motionSync"),c.get(this,S("cachedMotionSync"))?),
(S("workSpeedMode"),c.get(this,S("cachedWorkSpeedMode"))?)])])?);
let _=c.wait(c.method(this,S("exchange"),&[v_packet_118.get()])?)?;
}
Ok(U)
}
// BytechHidClient_fields @ 0
fn v_BytechHidClient_fields_119(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

let _={let obj=this;let key=S("device");c.set(obj,key,U)?};
let _={let obj=this;let key=S("queue");c.set(obj,key,c.method(c.global("Promise"),S("resolve"),&[])?)?};
let _={let obj=this;let key=S("lastStatus");c.set(obj,key,Null)?};
let _={let obj=this;let key=S("dpiStagesLoaded");c.set(obj,key,B(false))?};
let _={let obj=this;let key=S("cachedLod");c.set(obj,key,D(1.0))?};
let _={let obj=this;let key=S("cachedDebounce");c.set(obj,key,D(2.0))?};
let _={let obj=this;let key=S("cachedAngleSnap");c.set(obj,key,B(false))?};
let _={let obj=this;let key=S("cachedGlassMode");c.set(obj,key,B(false))?};
let _={let obj=this;let key=S("cachedRippleControl");c.set(obj,key,B(false))?};
let _={let obj=this;let key=S("cachedMotionSync");c.set(obj,key,B(true))?};
let _={let obj=this;let key=S("cachedWorkSpeedMode");c.set(obj,key,D(2.0))?};
let _={let obj=this;let key=S("cachedDpiStages");c.set(obj,key,c.list(&[D(800.0),D(1600.0),D(2400.0),D(3200.0),D(6400.0),D(26000.0)]))?};
let _={let obj=this;let key=S("cachedActiveStage");c.set(obj,key,D(0.0))?};
let _={let obj=this;let key=S("cachedStageCount");c.set(obj,key,D(6.0))?};
let _={let obj=this;let key=S("cachedSleepSeconds");c.set(obj,key,D(60.0))?};
}
Ok(U)
}
