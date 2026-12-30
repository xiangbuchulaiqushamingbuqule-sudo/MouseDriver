// Native Rust port of @openmouse/protocol 0.92.0. AGPL-3.0-or-later. See tools/translate.mjs.
// drivers/incott/hid.js
use crate::*;
pub(super) fn init(c:&Ctx)->R{
let this=U;
c.define("m_drivers_incott_hid","incottProbeCollection",c.func(v_incottProbeCollection_1,true,None,&[]));
c.define("m_drivers_incott_hid","incottSelectCollection",c.func(v_incottSelectCollection_6,true,None,&[]));
c.define("m_drivers_incott_hid","toggleWord",c.func(v_toggleWord_11,false,None,&[]));
c.define("m_drivers_incott_hid","toArrayBuffer",c.func(v_toArrayBuffer_13,false,None,&[]));
c.define("m_drivers_incott_hid","defaultSleep",c.func(v_callback_15,false,Some(this),&[]));
c.define("m_drivers_incott_hid","IncottTransactionQueue",{let class=c.class("IncottTransactionQueue",U,c.func(v_IncottTransactionQueue_fields_61,false,None,&[]),c.func(v_IncottTransactionQueue_constructor_19,false,None,&[]),&[(false,false,"request",c.func(v_IncottTransactionQueue_request_23,false,None,&[])),
(false,false,"send",c.func(v_IncottTransactionQueue_send_32,false,None,&[])),
(false,false,"sendChunk",c.func(v_IncottTransactionQueue_sendChunk_37,false,None,&[])),
(false,false,"exchange",c.func(v_IncottTransactionQueue_exchange_46,true,None,&[])),
(false,false,"read",c.func(v_IncottTransactionQueue_read_55,true,None,&[]))]);class});
c.define("m_drivers_incott_hid","SUB_ECHOING_QUERIES",c.list(&[c.load("m_incott_index",super::m_incott_index::init,"INCOTT_CMD_QUERY_DPI_STAGE_VALUE")?,c.load("m_incott_index",super::m_incott_index::init,"INCOTT_CMD_QUERY_SENSOR")?,c.load("m_incott_index",super::m_incott_index::init,"INCOTT_CMD_QUERY_TIMING")?,c.load("m_incott_index",super::m_incott_index::init,"INCOTT_CMD_QUERY_BUTTON")?]));
c.define("m_drivers_incott_hid","IncottHidClient",{let class=c.class("IncottHidClient",U,c.func(v_IncottHidClient_fields_254,false,None,&[]),c.func(v_IncottHidClient_constructor_62,false,None,&[]),&[(true,false,"isSupported",c.func(v_IncottHidClient_isSupported_65,false,None,&[])),
(true,true,"filters",c.func(v_IncottHidClient_filters_71,false,None,&[])),
(false,false,"getDpiOptions",c.func(v_IncottHidClient_getDpiOptions_74,false,None,&[])),
(false,false,"getDpiDefaultStagePresets",c.func(v_IncottHidClient_getDpiDefaultStagePresets_79,false,None,&[])),
(false,false,"getDebounceMaxMs",c.func(v_IncottHidClient_getDebounceMaxMs_81,false,None,&[])),
(false,false,"getDebounceOptions",c.func(v_IncottHidClient_getDebounceOptions_82,false,None,&[])),
(false,false,"getSleepOptions",c.func(v_IncottHidClient_getSleepOptions_86,false,None,&[])),
(false,false,"open",c.func(v_IncottHidClient_open_88,true,None,&[])),
(false,false,"close",c.func(v_IncottHidClient_close_91,true,None,&[])),
(false,false,"readStatus",c.func(v_IncottHidClient_readStatus_92,true,None,&[])),
(false,false,"setDpi",c.func(v_IncottHidClient_setDpi_144,true,None,&[])),
(false,false,"setAxisDpi",c.func(v_IncottHidClient_setAxisDpi_149,true,None,&[])),
(false,false,"uploadMacro",c.func(v_IncottHidClient_uploadMacro_154,true,None,&[])),
(false,false,"readDpiCycle",c.func(v_IncottHidClient_readDpiCycle_161,true,None,&[])),
(false,false,"setActiveDpiStage",c.func(v_IncottHidClient_setActiveDpiStage_162,true,None,&[])),
(false,false,"setDpiStageCount",c.func(v_IncottHidClient_setDpiStageCount_167,true,None,&[])),
(false,false,"setDpiStageValue",c.func(v_IncottHidClient_setDpiStageValue_174,true,None,&[])),
(false,false,"setPollingRate",c.func(v_IncottHidClient_setPollingRate_178,true,None,&[])),
(false,false,"setLiftOffDistance",c.func(v_IncottHidClient_setLiftOffDistance_181,true,None,&[])),
(false,false,"setMotionSync",c.func(v_IncottHidClient_setMotionSync_186,true,None,&[])),
(false,false,"setAngleSnapping",c.func(v_IncottHidClient_setAngleSnapping_189,true,None,&[])),
(false,false,"setRippleControl",c.func(v_IncottHidClient_setRippleControl_192,true,None,&[])),
(false,false,"setDebounceTime",c.func(v_IncottHidClient_setDebounceTime_195,true,None,&[])),
(false,false,"setSleepTimeout",c.func(v_IncottHidClient_setSleepTimeout_198,true,None,&[])),
(false,false,"readButtonMappings",c.func(v_IncottHidClient_readButtonMappings_201,true,None,&[])),
(false,false,"setButtonMapping",c.func(v_IncottHidClient_setButtonMapping_208,true,None,&[])),
(false,false,"getFireKey",c.func(v_IncottHidClient_getFireKey_217,true,None,&[])),
(false,false,"setFireKey",c.func(v_IncottHidClient_setFireKey_218,true,None,&[])),
(false,false,"setReceiverLed",c.func(v_IncottHidClient_setReceiverLed_222,true,None,&[])),
(false,false,"setPerformanceMode",c.func(v_IncottHidClient_setPerformanceMode_225,true,None,&[])),
(false,false,"getPerformanceMode",c.func(v_IncottHidClient_getPerformanceMode_228,true,None,&[])),
(false,false,"getPowerModes",c.func(v_IncottHidClient_getPowerModes_229,false,None,&[])),
(false,false,"setPowerMode",c.func(v_IncottHidClient_setPowerMode_231,true,None,&[])),
(false,false,"query",c.func(v_IncottHidClient_query_235,true,None,&[])),
(false,false,"queryDpiAxis",c.func(v_IncottHidClient_queryDpiAxis_239,true,None,&[])),
(false,false,"readDpiStageAxis",c.func(v_IncottHidClient_readDpiStageAxis_243,true,None,&[])),
(false,false,"setDpiStageAxis",c.func(v_IncottHidClient_setDpiStageAxis_246,true,None,&[])),
(false,false,"write",c.func(v_IncottHidClient_write_252,true,None,&[]))]);class});
Ok(U)
}
// incottProbeCollection @ 135
fn v_incottProbeCollection_1(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_transport_2=Cell::new(U);
let v_options_3=Cell::new(U);
store(&v_transport_2,arg(args,0));
store(&v_options_3,arg(args,1));
{
let v_queue_4=Cell::new(U);
let v_frame_5=Cell::new(U);
store(&v_queue_4,c.new_(c.load("m_drivers_incott_hid",super::m_drivers_incott_hid::init,"IncottTransactionQueue")?,&[v_transport_2.get(),v_options_3.get()])?);
store(&v_frame_5,c.wait(c.method(v_queue_4.get(),S("request"),&[c.call(c.load("m_incott_index",super::m_incott_index::init,"incottEncodeQuery")?,U,&[c.load("m_incott_index",super::m_incott_index::init,"INCOTT_CMD_QUERY_IDENTITY")?,c.load("m_incott_index",super::m_incott_index::init,"INCOTT_SUB_NONE")?])?,c.load("m_incott_index",super::m_incott_index::init,"INCOTT_CMD_QUERY_IDENTITY")?,Null])?)?);
return Ok({let left={let left=B(!c.eq(v_frame_5.get(),Null));if c.truth(left){B(c.eq(c.get(v_frame_5.get(),D(0.0))?,c.load("m_incott_index",super::m_incott_index::init,"INCOTT_REPORT_ID")?))}else{left}};if c.truth(left){B(c.eq(c.get(v_frame_5.get(),D(1.0))?,c.load("m_incott_index",super::m_incott_index::init,"INCOTT_CMD_QUERY_IDENTITY")?))}else{left}});
}
Ok(U)
}
// incottSelectCollection @ 157
fn v_incottSelectCollection_6(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_candidates_7=Cell::new(U);
let v_options_8=Cell::new(U);
store(&v_candidates_7,arg(args,0));
store(&v_options_8,arg(args,1));
{

{'v_loop_9: for elem in c.items(v_candidates_7.get())?{c.step()?;let v_candidate_10=Cell::new(U);store(&v_candidate_10,elem);'v_loop_9_next: {{

{let result=match (||->Result<Flow,V>{{

if c.truth(c.wait(c.call(c.load("m_drivers_incott_hid",super::m_drivers_incott_hid::init,"incottProbeCollection")?,U,&[v_candidate_10.get(),v_options_8.get()])?)?){return Ok(Flow::Return(v_candidate_10.get()));}
}Ok(Flow::Next)})(){Err(caught)=>(||->Result<Flow,V>{{


}Ok(Flow::Next)})(),other=>other};match result? {Flow::Next=>{},Flow::Return(v)=>{return Ok(v);},Flow::Break=>{break 'v_loop_9;},Flow::Continue=>{break 'v_loop_9_next;}}}
}}}}
return Ok(Null);
}
Ok(U)
}
// toggleWord @ 209
fn v_toggleWord_11(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_value_12=Cell::new(U);
store(&v_value_12,arg(args,0));
{

return Ok({if c.truth(B(c.eq(v_value_12.get(),Null))){S("an unreadable state")}else{{if c.truth(v_value_12.get()){S("on")}else{S("off")}}}});
}
Ok(U)
}
// toArrayBuffer @ 1230
fn v_toArrayBuffer_13(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_payload_14=Cell::new(U);
store(&v_payload_14,arg(args,0));
{

return Ok(c.get(c.new_(c.global("Uint8Array"),&[v_payload_14.get()])?,S("buffer"))?);
}
Ok(U)
}
// callback @ 2
fn v_callback_17(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_ms_16=caps[0];
let v_resolve_18=Cell::new(U);
store(&v_resolve_18,arg(args,0));
Ok(c.call(c.global("setTimeout"),U,&[v_resolve_18.get(),c.val(v_ms_16)])?)
}
// callback @ 2
fn v_callback_15(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_ms_16=c.slot(U);
c.assign(v_ms_16,arg(args,0));
Ok(c.new_(c.global("Promise"),&[c.func(v_callback_17,false,Some(this),&[v_ms_16])])?)
}
// IncottTransactionQueue_constructor @ 22
fn v_IncottTransactionQueue_constructor_19(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_transport_20=Cell::new(U);
let v_options_21=Cell::new(U);
store(&v_transport_20,arg(args,0));
let v_v_22=arg(args,1);store(&v_options_21,if v_v_22.undef(){c.obj(&[])}else{v_v_22});
{

let _={let obj=this;let key=S("transport");c.set(obj,key,v_transport_20.get())?};
let _={let obj=this;let key=S("settleMs");c.set(obj,key,{let left=c.get(v_options_21.get(),S("settleMs"))?;if left.nil(){D(50.0)}else{left}})?};
let _={let obj=this;let key=S("attempts");c.set(obj,key,{let left=c.get(v_options_21.get(),S("attempts"))?;if left.nil(){D(10.0)}else{left}})?};
let _={let obj=this;let key=S("sleep");c.set(obj,key,{let left=c.get(v_options_21.get(),S("sleep"))?;if left.nil(){c.load("m_drivers_incott_hid",super::m_drivers_incott_hid::init,"defaultSleep")?}else{left}})?};
}
Ok(U)
}
// callback @ 34
fn v_callback_30(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_payload_24=caps[0];
let v_cmd_25=caps[1];
let v_sub_26=caps[2];
let v_axis_27=caps[3];


Ok(c.method(this,S("exchange"),&[c.val(v_payload_24),c.val(v_cmd_25),c.val(v_sub_26),c.val(v_axis_27)])?)
}
// callback @ 36
fn v_callback_31(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(U)
}
// IncottTransactionQueue_request @ 33
fn v_IncottTransactionQueue_request_23(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_payload_24=c.slot(U);
let v_cmd_25=c.slot(U);
let v_sub_26=c.slot(U);
let v_axis_27=c.slot(U);
c.assign(v_payload_24,arg(args,0));
c.assign(v_cmd_25,arg(args,1));
c.assign(v_sub_26,arg(args,2));
let v_v_28=arg(args,3);c.assign(v_axis_27,if v_v_28.undef(){Null}else{v_v_28});
{
let v_run_29=Cell::new(U);
store(&v_run_29,c.method(c.get(this,S("tail"))?,S("then"),&[c.func(v_callback_30,false,Some(this),&[v_payload_24,v_cmd_25,v_sub_26,v_axis_27])])?);
let _={let obj=this;let key=S("tail");c.set(obj,key,c.method(v_run_29.get(),S("catch"),&[c.func(v_callback_31,false,Some(this),&[])])?)?};
return Ok(v_run_29.get());
}
Ok(U)
}
// callback @ 45
fn v_callback_35(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_payload_33=caps[0];


{

{let result=match (||->Result<Flow,V>{{

let _=c.wait(c.method(c.get(this,S("transport"))?,S("sendFeatureReport"),&[c.load("m_incott_index",super::m_incott_index::init,"INCOTT_REPORT_ID")?,c.call(c.load("m_drivers_incott_hid",super::m_drivers_incott_hid::init,"toArrayBuffer")?,U,&[c.val(v_payload_33)])?])?)?;
}Ok(Flow::Next)})(){Err(caught)=>(||->Result<Flow,V>{{


}Ok(Flow::Next)})(),other=>other};match result? {Flow::Next=>{},Flow::Return(v)=>{return Ok(v);},Flow::Break=>{unreachable!();},Flow::Continue=>{unreachable!();}}}
}
Ok(U)
}
// callback @ 53
fn v_callback_36(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(U)
}
// IncottTransactionQueue_send @ 44
fn v_IncottTransactionQueue_send_32(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_payload_33=c.slot(U);
c.assign(v_payload_33,arg(args,0));
{
let v_run_34=Cell::new(U);
store(&v_run_34,c.method(c.get(this,S("tail"))?,S("then"),&[c.func(v_callback_35,true,Some(this),&[v_payload_33])])?);
let _={let obj=this;let key=S("tail");c.set(obj,key,c.method(v_run_34.get(),S("catch"),&[c.func(v_callback_36,false,Some(this),&[])])?)?};
return Ok(v_run_34.get());
}
Ok(U)
}
// callback @ 70
fn v_callback_44(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_header_38=caps[0];
let v_settleMs_41=caps[1];
let v_reportId_39=caps[2];
let v_chunk_40=caps[3];


{

if c.truth(B(!c.truth(c.get(c.get(this,S("transport"))?,S("sendReport"))?))){{

return Err(c.new_(c.global("Error"),&[S("This transport cannot send output reports, which the macro upload needs.")])?);
}}
let _=c.wait(c.method(c.get(this,S("transport"))?,S("sendFeatureReport"),&[c.load("m_incott_index",super::m_incott_index::init,"INCOTT_REPORT_ID")?,c.call(c.load("m_drivers_incott_hid",super::m_drivers_incott_hid::init,"toArrayBuffer")?,U,&[c.val(v_header_38)])?])?)?;
let _=c.wait(c.method(this,S("sleep"),&[c.val(v_settleMs_41)])?)?;
let _=c.wait(c.method(c.get(this,S("transport"))?,S("sendReport"),&[c.val(v_reportId_39),c.call(c.load("m_drivers_incott_hid",super::m_drivers_incott_hid::init,"toArrayBuffer")?,U,&[c.val(v_chunk_40)])?])?)?;
}
Ok(U)
}
// callback @ 81
fn v_callback_45(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(U)
}
// IncottTransactionQueue_sendChunk @ 69
fn v_IncottTransactionQueue_sendChunk_37(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_header_38=c.slot(U);
let v_reportId_39=c.slot(U);
let v_chunk_40=c.slot(U);
let v_settleMs_41=c.slot(U);
c.assign(v_header_38,arg(args,0));
c.assign(v_reportId_39,arg(args,1));
c.assign(v_chunk_40,arg(args,2));
let v_v_42=arg(args,3);c.assign(v_settleMs_41,if v_v_42.undef(){c.get(this,S("settleMs"))?}else{v_v_42});
{
let v_run_43=Cell::new(U);
store(&v_run_43,c.method(c.get(this,S("tail"))?,S("then"),&[c.func(v_callback_44,true,Some(this),&[v_header_38,v_settleMs_41,v_reportId_39,v_chunk_40])])?);
let _={let obj=this;let key=S("tail");c.set(obj,key,c.method(v_run_43.get(),S("catch"),&[c.func(v_callback_45,false,Some(this),&[])])?)?};
return Ok(v_run_43.get());
}
Ok(U)
}
// IncottTransactionQueue_exchange @ 84
fn v_IncottTransactionQueue_exchange_46(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_payload_47=Cell::new(U);
let v_cmd_48=Cell::new(U);
let v_sub_49=Cell::new(U);
let v_axis_50=Cell::new(U);
store(&v_payload_47,arg(args,0));
store(&v_cmd_48,arg(args,1));
store(&v_sub_49,arg(args,2));
let v_v_51=arg(args,3);store(&v_axis_50,if v_v_51.undef(){Null}else{v_v_51});
{

{let result=match (||->Result<Flow,V>{{

let _=c.wait(c.method(this,S("read"),&[])?)?;
let _=c.wait(c.method(c.get(this,S("transport"))?,S("sendFeatureReport"),&[c.load("m_incott_index",super::m_incott_index::init,"INCOTT_REPORT_ID")?,c.call(c.load("m_drivers_incott_hid",super::m_drivers_incott_hid::init,"toArrayBuffer")?,U,&[v_payload_47.get()])?])?)?;
{let v_attempt_53=Cell::new(U);store(&v_attempt_53,D(0.0));'v_loop_52: while c.truth(B(c.cmp(v_attempt_53.get(),c.get(this,S("attempts"))?)<0.0)){c.step()?;'v_loop_52_next: {{
let v_frame_54=Cell::new(U);
if c.truth(B(c.cmp(c.get(this,S("settleMs"))?,D(0.0))>0.0)){let _=c.wait(c.method(this,S("sleep"),&[c.get(this,S("settleMs"))?])?)?;}
store(&v_frame_54,c.wait(c.method(this,S("read"),&[])?)?);
if c.truth({let left=v_frame_54.get();if c.truth(left){c.call(c.load("m_incott_index",super::m_incott_index::init,"incottFrameMatches")?,U,&[v_frame_54.get(),v_cmd_48.get(),v_sub_49.get(),v_axis_50.get()])?}else{left}}){return Ok(Flow::Return(v_frame_54.get()));}
}}let _={let old=v_attempt_53.get();let new=c.add(old,D(1.0));store(&v_attempt_53,new);new};}}
return Ok(Flow::Return(Null));
}Ok(Flow::Next)})(){Err(caught)=>(||->Result<Flow,V>{{

return Ok(Flow::Return(Null));
}Ok(Flow::Next)})(),other=>other};match result? {Flow::Next=>{},Flow::Return(v)=>{return Ok(v);},Flow::Break=>{unreachable!();},Flow::Continue=>{unreachable!();}}}
}
Ok(U)
}
// IncottTransactionQueue_read @ 102
fn v_IncottTransactionQueue_read_55(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

{let result=match (||->Result<Flow,V>{{
let v_view_56=Cell::new(U);
let v_out_57=Cell::new(U);
let v_length_58=Cell::new(U);
store(&v_view_56,c.wait(c.method(c.get(this,S("transport"))?,S("receiveFeatureReport"),&[c.load("m_incott_index",super::m_incott_index::init,"INCOTT_REPORT_ID")?])?)?);
store(&v_out_57,c.new_(c.global("Uint8Array"),&[c.load("m_incott_index",super::m_incott_index::init,"INCOTT_RESPONSE_LENGTH")?])?);
store(&v_length_58,c.method(c.global("Math"),S("min"),&[c.get(v_view_56.get(),S("byteLength"))?,c.load("m_incott_index",super::m_incott_index::init,"INCOTT_RESPONSE_LENGTH")?])?);
{let v_index_60=Cell::new(U);store(&v_index_60,D(0.0));'v_loop_59: while c.truth(B(c.cmp(v_index_60.get(),v_length_58.get())<0.0)){c.step()?;'v_loop_59_next: {let _={let obj=v_out_57.get();let key=v_index_60.get();c.set(obj,key,c.method(v_view_56.get(),S("getUint8"),&[v_index_60.get()])?)?};}let _={let old=v_index_60.get();let new=c.add(old,D(1.0));store(&v_index_60,new);new};}}
return Ok(Flow::Return(v_out_57.get()));
}Ok(Flow::Next)})(){Err(caught)=>(||->Result<Flow,V>{{

return Ok(Flow::Return(Null));
}Ok(Flow::Next)})(),other=>other};match result? {Flow::Next=>{},Flow::Return(v)=>{return Ok(v);},Flow::Break=>{unreachable!();},Flow::Continue=>{unreachable!();}}}
}
Ok(U)
}
// IncottTransactionQueue_fields @ 0
fn v_IncottTransactionQueue_fields_61(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

let _={let obj=this;let key=S("transport");c.set(obj,key,U)?};
let _={let obj=this;let key=S("settleMs");c.set(obj,key,U)?};
let _={let obj=this;let key=S("attempts");c.set(obj,key,U)?};
let _={let obj=this;let key=S("sleep");c.set(obj,key,U)?};
let _={let obj=this;let key=S("tail");c.set(obj,key,c.method(c.global("Promise"),S("resolve"),&[])?)?};
}
Ok(U)
}
// IncottHidClient_constructor @ 338
fn v_IncottHidClient_constructor_62(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_63=Cell::new(U);
let v_options_64=Cell::new(U);
store(&v_device_63,arg(args,0));
store(&v_options_64,arg(args,1));
{

let _={let obj=this;let key=S("device");c.set(obj,key,v_device_63.get())?};
let _={let obj=this;let key=S("queue");c.set(obj,key,c.new_(c.load("m_drivers_incott_hid",super::m_drivers_incott_hid::init,"IncottTransactionQueue")?,&[v_device_63.get(),v_options_64.get()])?)?};
}
Ok(U)
}
// callback @ 395
fn v_callback_69(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_report_70=Cell::new(U);
store(&v_report_70,arg(args,0));
Ok(B(c.eq(c.get(v_report_70.get(),S("reportId"))?,c.load("m_incott_index",super::m_incott_index::init,"INCOTT_REPORT_ID")?)))
}
// callback @ 394
fn v_callback_67(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_collection_68=Cell::new(U);
store(&v_collection_68,arg(args,0));
Ok({let left=B(c.eq(c.get(v_collection_68.get(),S("usagePage"))?,c.load("m_incott_index",super::m_incott_index::init,"INCOTT_USAGE_PAGE")?));if c.truth(left){c.method(c.get(v_collection_68.get(),S("featureReports"))?,S("some"),&[c.func(v_callback_69,false,Some(this),&[])])?}else{left}})
}
// IncottHidClient_isSupported @ 382
fn v_IncottHidClient_isSupported_65(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_66=Cell::new(U);
store(&v_device_66,arg(args,0));
{

if c.truth(B(!c.eq(c.get(v_device_66.get(),S("vendorId"))?,c.load("m_incott_index",super::m_incott_index::init,"INCOTT_VENDOR_ID")?))){return Ok(B(false));}
if c.truth(B(!c.truth(c.method(c.load("m_incott_index",super::m_incott_index::init,"INCOTT_PRODUCT_IDS")?,S("includes"),&[c.get(v_device_66.get(),S("productId"))?])?))){return Ok(B(false));}
return Ok(c.method(c.get(v_device_66.get(),S("collections"))?,S("some"),&[c.func(v_callback_67,false,Some(this),&[])])?);
}
Ok(U)
}
// callback @ 404
fn v_callback_72(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_productId_73=Cell::new(U);
store(&v_productId_73,arg(args,0));
Ok(c.obj(&[(S("vendorId"),c.load("m_incott_index",super::m_incott_index::init,"INCOTT_VENDOR_ID")?),
(S("productId"),v_productId_73.get()),
(S("usagePage"),c.load("m_incott_index",super::m_incott_index::init,"INCOTT_USAGE_PAGE")?)]))
}
// IncottHidClient_filters @ 403
fn v_IncottHidClient_filters_71(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.method(c.load("m_incott_index",super::m_incott_index::init,"INCOTT_PRODUCT_IDS")?,S("map"),&[c.func(v_callback_72,false,Some(this),&[])])?);
}
Ok(U)
}
// callback @ 423
fn v_callback_76(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v___77=Cell::new(U);
let v_index_78=Cell::new(U);
store(&v___77,arg(args,0));
store(&v_index_78,arg(args,1));
Ok(c.add(c.load("m_incott_index",super::m_incott_index::init,"INCOTT_DPI_MIN")?,D(c.num(v_index_78.get())*c.num(c.load("m_incott_index",super::m_incott_index::init,"INCOTT_DPI_STEP")?))))
}
// IncottHidClient_getDpiOptions @ 421
fn v_IncottHidClient_getDpiOptions_74(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_count_75=Cell::new(U);
store(&v_count_75,c.add(D(c.num(D(c.num(c.load("m_incott_index",super::m_incott_index::init,"INCOTT_DPI_MAX")?)-c.num(c.load("m_incott_index",super::m_incott_index::init,"INCOTT_DPI_MIN")?)))/c.num(c.load("m_incott_index",super::m_incott_index::init,"INCOTT_DPI_STEP")?)),D(1.0)));
return Ok(c.method(c.global("Array"),S("from"),&[c.obj(&[(S("length"),v_count_75.get())]),c.func(v_callback_76,false,Some(this),&[])])?);
}
Ok(U)
}
// IncottHidClient_getDpiDefaultStagePresets @ 426
fn v_IncottHidClient_getDpiDefaultStagePresets_79(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.list(&{let mut v_v_80=Vec::new();v_v_80.extend(c.items(c.load("m_incott_index",super::m_incott_index::init,"INCOTT_DPI_DEFAULT_STAGE_PRESETS")?)?);v_v_80}));
}
Ok(U)
}
// IncottHidClient_getDebounceMaxMs @ 430
fn v_IncottHidClient_getDebounceMaxMs_81(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.load("m_incott_index",super::m_incott_index::init,"INCOTT_DEBOUNCE_MAX_MS")?);
}
Ok(U)
}
// callback @ 435
fn v_callback_83(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v___84=Cell::new(U);
let v_ms_85=Cell::new(U);
store(&v___84,arg(args,0));
store(&v_ms_85,arg(args,1));
Ok(v_ms_85.get())
}
// IncottHidClient_getDebounceOptions @ 434
fn v_IncottHidClient_getDebounceOptions_82(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.method(c.global("Array"),S("from"),&[c.obj(&[(S("length"),c.add(c.load("m_incott_index",super::m_incott_index::init,"INCOTT_DEBOUNCE_MAX_MS")?,D(1.0)))]),c.func(v_callback_83,false,Some(this),&[])])?);
}
Ok(U)
}
// IncottHidClient_getSleepOptions @ 438
fn v_IncottHidClient_getSleepOptions_86(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.list(&{let mut v_v_87=Vec::new();v_v_87.extend(c.items(c.load("m_incott_index",super::m_incott_index::init,"INCOTT_SLEEP_OPTIONS")?)?);v_v_87}));
}
Ok(U)
}
// IncottHidClient_open @ 470
fn v_IncottHidClient_open_88(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_identity_89=Cell::new(U);
if c.truth(B(!c.truth(c.get(c.get(this,S("device"))?,S("opened"))?))){let _=c.wait(c.method(c.get(this,S("device"))?,S("open"),&[])?)?;}
let _=c.method(c.get(this,S("device"))?,S("addEventListener"),&[S("inputreport"),c.get(this,S("onInputReport"))?])?;
store(&v_identity_89,c.call(c.load("m_incott_index",super::m_incott_index::init,"incottDecodeIdentity")?,U,&[c.wait(c.method(this,S("query"),&[c.load("m_incott_index",super::m_incott_index::init,"INCOTT_CMD_QUERY_IDENTITY")?,c.load("m_incott_index",super::m_incott_index::init,"INCOTT_SUB_NONE")?])?)?])?);
let _={let obj=this;let key=S("collectionVerified");c.set(obj,key,B(!c.eq(v_identity_89.get(),Null)))?};
let _={let obj=this;let key=S("sensorId");c.set(obj,key,{let left='v_opt_90: {c.get({let optional=v_identity_89.get();if optional.nil(){break 'v_opt_90 U;}optional},S("sensorId"))?};if left.nil(){Null}else{left}})?};
}
Ok(U)
}
// IncottHidClient_close @ 478
fn v_IncottHidClient_close_91(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

let _=c.method(c.get(this,S("device"))?,S("removeEventListener"),&[S("inputreport"),c.get(this,S("onInputReport"))?])?;
if c.truth(c.get(c.get(this,S("device"))?,S("opened"))?){let _=c.wait(c.method(c.get(this,S("device"))?,S("close"),&[])?)?;}
}
Ok(U)
}
// callback @ 539
fn v_callback_125(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_value_126=Cell::new(U);
store(&v_value_126,arg(args,0));
Ok(B(!c.eq(v_value_126.get(),Null)))
}
// callback @ 760
fn v_callback_137(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_tenths_138=Cell::new(U);
store(&v_tenths_138,arg(args,0));
Ok(c.call(c.load("m_incott_index",super::m_incott_index::init,"incottLiftOffLabel")?,U,&[v_tenths_138.get()])?)
}
// callback @ 774
fn v_callback_140(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_label_141=Cell::new(U);
let v_v_142=arg(args,0);store(&v_label_141,c.get(v_v_142,D(0.0))?);
Ok(v_label_141.get())
}
// IncottHidClient_readStatus @ 483
fn v_IncottHidClient_readStatus_92(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_wired_93=Cell::new(U);
let v_rawName_94=Cell::new(U);
let v_dead_95=Cell::new(U);
let v_dpiCycle_96=Cell::new(U);
let v_activeDpiStage_97=Cell::new(U);
let v_dpiStageReads_98=Cell::new(U);
let v_dpiStages_99=Cell::new(U);
let v_dpi_100=Cell::new(U);
let v_dpiY_101=Cell::new(U);
let v_pollingRateHz_102=Cell::new(U);
let v_valuesVerified_103=Cell::new(U);
let v_liftOffFrame_104=Cell::new(U);
let v_motionSync_105=Cell::new(U);
let v_rippleControl_106=Cell::new(U);
let v_angleSnapping_107=Cell::new(U);
let v_powerModeWire_108=Cell::new(U);
let v_powerMode_109=Cell::new(U);
let v_debounceMs_110=Cell::new(U);
let v_sleepTimeout_111=Cell::new(U);
let v_batteryPercent_112=Cell::new(U);
let v_batteryCharging_113=Cell::new(U);
let v_identity_114=Cell::new(U);
let v_liftOffTenths_115=Cell::new(U);
let v_name_116=Cell::new(U);
let v_supportedPollingRates_117=Cell::new(U);
let v_receiverLedMode_118=Cell::new(U);
let v_fireKey_119=Cell::new(U);
let v_buttonMappings_120=Cell::new(U);
let v_ui_121=Cell::new(U);
store(&v_wired_93,c.call(c.load("m_incott_index",super::m_incott_index::init,"incottIsWiredProduct")?,U,&[c.get(c.get(this,S("device"))?,S("productId"))?])?);
store(&v_rawName_94,{let left=c.get(c.get(this,S("device"))?,S("productName"))?;if !c.truth(left){S("Incott wireless mouse")}else{left}});
store(&v_dead_95,B(c.eq(c.get(this,S("collectionVerified"))?,B(false))));
store(&v_dpiCycle_96,{if c.truth(v_dead_95.get()){Null}else{c.call(c.load("m_incott_index",super::m_incott_index::init,"incottDecodeDpiCycle")?,U,&[c.wait(c.method(this,S("query"),&[c.load("m_incott_index",super::m_incott_index::init,"INCOTT_CMD_QUERY_DPI_STAGE")?,c.load("m_incott_index",super::m_incott_index::init,"INCOTT_SUB_NONE")?])?)?])?}});
store(&v_activeDpiStage_97,{let left='v_opt_122: {c.get({let optional=v_dpiCycle_96.get();if optional.nil(){break 'v_opt_122 U;}optional},S("active"))?};if left.nil(){Null}else{left}});
store(&v_dpiStageReads_98,c.list(&[]));
{let v_stage_124=Cell::new(U);store(&v_stage_124,D(0.0));'v_loop_123: while c.truth(B(c.cmp(v_stage_124.get(),c.load("m_incott_index",super::m_incott_index::init,"INCOTT_DPI_STAGE_COUNT")?)<0.0)){c.step()?;'v_loop_123_next: {{

let _=c.method(v_dpiStageReads_98.get(),S("push"),&[{if c.truth(v_dead_95.get()){Null}else{c.call(c.load("m_incott_index",super::m_incott_index::init,"incottDecodeDpiStage")?,U,&[c.wait(c.method(this,S("query"),&[c.load("m_incott_index",super::m_incott_index::init,"INCOTT_CMD_QUERY_DPI_STAGE_VALUE")?,v_stage_124.get()])?)?,v_stage_124.get()])?}}])?;
}}let _={let old=v_stage_124.get();let new=c.add(old,D(1.0));store(&v_stage_124,new);new};}}
store(&v_dpiStages_99,{if c.truth(c.method(v_dpiStageReads_98.get(),S("every"),&[c.func(v_callback_125,false,Some(this),&[])])?){c.method(v_dpiStageReads_98.get(),S("slice"),&[D(0.0),{let left='v_opt_127: {c.get({let optional=v_dpiCycle_96.get();if optional.nil(){break 'v_opt_127 U;}optional},S("count"))?};if left.nil(){c.get(v_dpiStageReads_98.get(),S("length"))?}else{left}}])?}else{Null}});
store(&v_dpi_100,{if c.truth(B(c.eq(v_activeDpiStage_97.get(),Null))){Null}else{{let left=c.get(v_dpiStageReads_98.get(),v_activeDpiStage_97.get())?;if left.nil(){Null}else{left}}}});
store(&v_dpiY_101,{if c.truth({let left=v_dead_95.get();if !c.truth(left){B(c.eq(v_activeDpiStage_97.get(),Null))}else{left}}){Null}else{c.wait(c.method(this,S("readDpiStageAxis"),&[v_activeDpiStage_97.get(),S("y")])?)?}});
store(&v_pollingRateHz_102,{if c.truth(v_dead_95.get()){Null}else{c.call(c.load("m_incott_index",super::m_incott_index::init,"incottDecodePollingRate")?,U,&[c.wait(c.method(this,S("query"),&[c.load("m_incott_index",super::m_incott_index::init,"INCOTT_CMD_QUERY_POLLING")?,c.load("m_incott_index",super::m_incott_index::init,"INCOTT_SUB_NONE")?])?)?])?}});
store(&v_valuesVerified_103,{let left=B(!c.eq(v_dpi_100.get(),Null));if c.truth(left){B(!c.eq(v_pollingRateHz_102.get(),Null))}else{left}});
store(&v_liftOffFrame_104,{if c.truth(v_dead_95.get()){Null}else{c.wait(c.method(this,S("query"),&[c.load("m_incott_index",super::m_incott_index::init,"INCOTT_CMD_QUERY_SENSOR")?,c.load("m_incott_index",super::m_incott_index::init,"INCOTT_SUB_LOD")?])?)?}});
store(&v_motionSync_105,{if c.truth(v_dead_95.get()){Null}else{c.call(c.load("m_incott_index",super::m_incott_index::init,"incottDecodeToggle")?,U,&[c.wait(c.method(this,S("query"),&[c.load("m_incott_index",super::m_incott_index::init,"INCOTT_CMD_QUERY_SENSOR")?,c.load("m_incott_index",super::m_incott_index::init,"INCOTT_SUB_MOTION_SYNC")?])?)?,c.load("m_incott_index",super::m_incott_index::init,"INCOTT_SUB_MOTION_SYNC")?])?}});
store(&v_rippleControl_106,{if c.truth(v_dead_95.get()){Null}else{c.call(c.load("m_incott_index",super::m_incott_index::init,"incottDecodeToggle")?,U,&[c.wait(c.method(this,S("query"),&[c.load("m_incott_index",super::m_incott_index::init,"INCOTT_CMD_QUERY_SENSOR")?,c.load("m_incott_index",super::m_incott_index::init,"INCOTT_SUB_RIPPLE")?])?)?,c.load("m_incott_index",super::m_incott_index::init,"INCOTT_SUB_RIPPLE")?])?}});
store(&v_angleSnapping_107,{if c.truth(v_dead_95.get()){Null}else{c.call(c.load("m_incott_index",super::m_incott_index::init,"incottDecodeToggle")?,U,&[c.wait(c.method(this,S("query"),&[c.load("m_incott_index",super::m_incott_index::init,"INCOTT_CMD_QUERY_SENSOR")?,c.load("m_incott_index",super::m_incott_index::init,"INCOTT_SUB_ANGLE_SNAP")?])?)?,c.load("m_incott_index",super::m_incott_index::init,"INCOTT_SUB_ANGLE_SNAP")?])?}});
store(&v_powerModeWire_108,{if c.truth(v_dead_95.get()){Null}else{c.call(c.load("m_incott_index",super::m_incott_index::init,"incottDecodePerformanceMode")?,U,&[c.wait(c.method(this,S("query"),&[c.load("m_incott_index",super::m_incott_index::init,"INCOTT_CMD_QUERY_SENSOR")?,c.load("m_incott_index",super::m_incott_index::init,"INCOTT_SUB_PERFORMANCE")?])?)?])?}});
store(&v_powerMode_109,{if c.truth(B(c.eq(v_powerModeWire_108.get(),Null))){U}else{{let left=c.call(c.load("m_incott_index",super::m_incott_index::init,"incottPerformanceModeFromWire")?,U,&[v_powerModeWire_108.get()])?;if left.nil(){U}else{left}}}});
store(&v_debounceMs_110,{if c.truth(v_dead_95.get()){Null}else{c.call(c.load("m_incott_index",super::m_incott_index::init,"incottDecodeDebounce")?,U,&[c.wait(c.method(this,S("query"),&[c.load("m_incott_index",super::m_incott_index::init,"INCOTT_CMD_QUERY_TIMING")?,c.load("m_incott_index",super::m_incott_index::init,"INCOTT_SUB_DEBOUNCE")?])?)?])?}});
store(&v_sleepTimeout_111,{if c.truth(v_dead_95.get()){Null}else{c.call(c.load("m_incott_index",super::m_incott_index::init,"incottDecodeSleep")?,U,&[c.wait(c.method(this,S("query"),&[c.load("m_incott_index",super::m_incott_index::init,"INCOTT_CMD_QUERY_TIMING")?,c.load("m_incott_index",super::m_incott_index::init,"INCOTT_SUB_SLEEP")?])?)?])?}});
store(&v_batteryPercent_112,{let left='v_opt_128: {c.get({let optional=c.get(this,S("lastInputStatus"))?;if optional.nil(){break 'v_opt_128 U;}optional},S("batteryPercent"))?};if left.nil(){Null}else{left}});
store(&v_batteryCharging_113,{let left='v_opt_129: {c.get({let optional=c.get(this,S("lastInputStatus"))?;if optional.nil(){break 'v_opt_129 U;}optional},S("charging"))?};if left.nil(){Null}else{left}});
store(&v_identity_114,{if c.truth(v_dead_95.get()){Null}else{c.call(c.load("m_incott_index",super::m_incott_index::init,"incottDecodeIdentity")?,U,&[c.wait(c.method(this,S("query"),&[c.load("m_incott_index",super::m_incott_index::init,"INCOTT_CMD_QUERY_IDENTITY")?,c.load("m_incott_index",super::m_incott_index::init,"INCOTT_SUB_NONE")?])?)?])?}});
if c.truth(B(!c.loose('v_opt_130: {c.get({let optional=v_identity_114.get();if optional.nil(){break 'v_opt_130 U;}optional},S("sensorId"))?},Null))){let _={let obj=this;let key=S("sensorId");c.set(obj,key,c.get(v_identity_114.get(),S("sensorId"))?)?};}
store(&v_liftOffTenths_115,{if c.truth(B(c.eq(v_liftOffFrame_104.get(),Null))){Null}else{c.call(c.load("m_incott_index",super::m_incott_index::init,"incottDecodeLiftOffDirect")?,U,&[v_liftOffFrame_104.get(),c.get(this,S("sensorId"))?])?}});
store(&v_name_116,{let left='v_opt_131: {c.get({let optional=v_identity_114.get();if optional.nil(){break 'v_opt_131 U;}optional},S("displayName"))?};if left.nil(){c.call(c.load("m_incott_index",super::m_incott_index::init,"incottNormalizeProductName")?,U,&[v_rawName_94.get()])?}else{left}});
store(&v_supportedPollingRates_117,{if c.truth(v_wired_93.get()){c.list(&{let mut v_v_132=Vec::new();v_v_132.extend(c.items(c.load("m_incott_index",super::m_incott_index::init,"INCOTT_POLLING_STEPS_HZ_WIRED")?)?);v_v_132})}else{c.list(&{let mut v_v_133=Vec::new();v_v_133.extend(c.items(c.load("m_incott_index",super::m_incott_index::init,"INCOTT_POLLING_STEPS_HZ")?)?);v_v_133})}});
store(&v_receiverLedMode_118,{if c.truth({let left=v_dead_95.get();if !c.truth(left){v_wired_93.get()}else{left}}){Null}else{c.call(c.load("m_incott_index",super::m_incott_index::init,"incottDecodeReceiverLed")?,U,&[c.wait(c.method(this,S("query"),&[c.load("m_incott_index",super::m_incott_index::init,"INCOTT_CMD_QUERY_RECEIVER_LED")?,c.load("m_incott_index",super::m_incott_index::init,"INCOTT_SUB_NONE")?])?)?])?}});
store(&v_fireKey_119,{if c.truth(v_dead_95.get()){Null}else{c.wait(c.method(this,S("getFireKey"),&[])?)?}});
store(&v_buttonMappings_120,{if c.truth(v_dead_95.get()){Null}else{c.wait(c.method(this,S("readButtonMappings"),&[])?)?}});
store(&v_ui_121,{let v_obj_134=c.obj(&[]);c.set(v_obj_134,S("family"),S("incott"))?;
c.set(v_obj_134,S("showAdvancedSection"),B(true))?;
c.set(v_obj_134,S("hideSignalCard"),B(true))?;
c.set(v_obj_134,S("defaultDisplayName"),v_name_116.get())?;
c.set(v_obj_134,S("settingsReady"),v_valuesVerified_103.get())?;
c.set(v_obj_134,S("valuesVerified"),v_valuesVerified_103.get())?;
c.set(v_obj_134,S("forceShowBattery"),B(true))?;
c.set(v_obj_134,S("hideUnsupportedPollingRates"),B(true))?;
c.set(v_obj_134,S("pollingNote"),{if c.truth(v_wired_93.get()){S("Up to 1,000 Hz over the cable; 8,000 Hz needs the wireless dongle.")}else{S("Up to 8,000 Hz wireless; 1,000 Hz over the cable.")}})?;
c.copy(v_obj_134,{if c.truth(v_dead_95.get()){c.obj(&[(S("statusNote"),S("This HID collection never answered — wired mice expose a second, identical-looking collection that does not work. Try reconnecting."))])}else{c.obj(&[])}})?;
c.set(v_obj_134,S("dpiStageEditor"),c.obj(&[(S("maxStages"),c.load("m_incott_index",super::m_incott_index::init,"INCOTT_DPI_STAGE_COUNT")?),
(S("countEditable"),B(!c.eq(v_dpiCycle_96.get(),Null))),
(S("minDpi"),c.load("m_incott_index",super::m_incott_index::init,"INCOTT_DPI_MIN")?),
(S("maxDpi"),c.call(c.load("m_incott_index",super::m_incott_index::init,"incottDpiMaxForSensor")?,U,&[{let left='v_opt_135: {c.get({let optional=v_identity_114.get();if optional.nil(){break 'v_opt_135 U;}optional},S("sensorId"))?};if left.nil(){Null}else{left}}])?),
(S("stepDpi"),c.load("m_incott_index",super::m_incott_index::init,"INCOTT_DPI_STEP")?)]))?;v_obj_134});
return Ok({let v_obj_136=c.obj(&[]);c.set(v_obj_136,S("brand"),S("Incott"))?;
c.set(v_obj_136,S("name"),v_name_116.get())?;
c.set(v_obj_136,S("ui"),v_ui_121.get())?;
c.set(v_obj_136,S("dpi"),{let left=v_dpi_100.get();if left.nil(){D(0.0)}else{left}})?;
c.copy(v_obj_136,{if c.truth(B(!c.eq(v_dpiY_101.get(),Null))){c.obj(&[(S("dpiY"),v_dpiY_101.get()),
(S("supportsSeparateDpiAxes"),B(true))])}else{c.obj(&[])}})?;
c.copy(v_obj_136,{if c.truth(B(!c.eq(v_receiverLedMode_118.get(),Null))){c.obj(&[(S("incottReceiverLedMode"),v_receiverLedMode_118.get())])}else{c.obj(&[])}})?;
c.copy(v_obj_136,{if c.truth(B(!c.eq(v_fireKey_119.get(),Null))){c.obj(&[(S("incottFireKeyTimes"),c.get(v_fireKey_119.get(),S("times"))?),
(S("incottFireKeyIntervalMs"),c.get(v_fireKey_119.get(),S("intervalMs"))?)])}else{c.obj(&[])}})?;
c.copy(v_obj_136,{if c.truth(B(!c.eq(v_dpiStages_99.get(),Null))){c.obj(&[(S("dpiStages"),v_dpiStages_99.get())])}else{c.obj(&[])}})?;
c.copy(v_obj_136,{if c.truth(B(!c.eq(v_activeDpiStage_97.get(),Null))){c.obj(&[(S("activeDpiStage"),v_activeDpiStage_97.get())])}else{c.obj(&[])}})?;
c.set(v_obj_136,S("pollingRateHz"),{let left=v_pollingRateHz_102.get();if left.nil(){D(0.0)}else{left}})?;
c.set(v_obj_136,S("supportedPollingRates"),v_supportedPollingRates_117.get())?;
c.set(v_obj_136,S("activeProfile"),Null)?;
c.set(v_obj_136,S("connectionType"),{if c.truth(v_wired_93.get()){S("Wired")}else{S("Wireless")}})?;
c.set(v_obj_136,S("batteryPercent"),v_batteryPercent_112.get())?;
c.set(v_obj_136,S("batteryState"),{if c.truth(B(c.eq(v_batteryCharging_113.get(),Null))){S("Unknown")}else{{if c.truth(v_batteryCharging_113.get()){S("Charging")}else{S("Discharging")}}}})?;
c.set(v_obj_136,S("liftOffDistance"),{if c.truth(B(c.eq(v_liftOffTenths_115.get(),Null))){Null}else{c.call(c.load("m_incott_index",super::m_incott_index::init,"incottLiftOffLabel")?,U,&[v_liftOffTenths_115.get()])?}})?;
c.set(v_obj_136,S("supportedLiftOffDistances"),c.method(c.call(c.load("m_incott_index",super::m_incott_index::init,"incottLiftOffStepsForSensor")?,U,&[c.get(this,S("sensorId"))?])?,S("map"),&[c.func(v_callback_137,false,Some(this),&[])])?)?;
c.copy(v_obj_136,{if c.truth(B(!c.eq(v_buttonMappings_120.get(),Null))){c.obj(&[(S("buttonMappings"),v_buttonMappings_120.get()),
(S("buttonOptions"),c.list(&{let mut v_v_139=Vec::new();v_v_139.extend(c.items(c.method(c.load("m_incott_index",super::m_incott_index::init,"INCOTT_BUTTON_ACTIONS")?,S("map"),&[c.func(v_callback_140,false,Some(this),&[])])?)?);v_v_139.push(c.load("m_incott_index",super::m_incott_index::init,"INCOTT_MACRO_ACTION_LABEL")?);v_v_139}))])}else{c.obj(&[])}})?;
c.set(v_obj_136,S("motionSync"),v_motionSync_105.get())?;
c.set(v_obj_136,S("rippleControl"),v_rippleControl_106.get())?;
c.set(v_obj_136,S("angleSnapping"),v_angleSnapping_107.get())?;
c.set(v_obj_136,S("debounceMs"),v_debounceMs_110.get())?;
c.set(v_obj_136,S("sleepTimeout"),v_sleepTimeout_111.get())?;
c.copy(v_obj_136,{if c.truth(B(!c.eq(v_powerMode_109.get(),U))){c.obj(&[(S("powerMode"),v_powerMode_109.get()),
(S("powerModes"),c.list(&{let mut v_v_143=Vec::new();v_v_143.extend(c.items(c.load("m_incott_index",super::m_incott_index::init,"INCOTT_PERFORMANCE_MODE_NAMES")?)?);v_v_143}))])}else{c.obj(&[])}})?;
c.set(v_obj_136,S("firmware"),c.list(&[{if c.truth(v_identity_114.get()){c.concat(&[S("Identity "),c.get(v_identity_114.get(),S("raw"))?,S("")])}else{S("Identity unavailable")}}]))?;v_obj_136});
}
Ok(U)
}
// IncottHidClient_setDpi @ 802
fn v_IncottHidClient_setDpi_144(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_dpi_145=Cell::new(U);
store(&v_dpi_145,arg(args,0));
{
let v_stage_146=Cell::new(U);
let v_got_147=Cell::new(U);
let _=c.call(c.load("m_incott_index",super::m_incott_index::init,"incottValidateDpi")?,U,&[v_dpi_145.get()])?;
store(&v_stage_146,{let left='v_opt_148: {c.get({let optional=c.wait(c.method(this,S("readDpiCycle"),&[])?)?;if optional.nil(){break 'v_opt_148 U;}optional},S("active"))?};if left.nil(){Null}else{left}});
if c.truth(B(c.eq(v_stage_146.get(),Null))){return Err(c.new_(c.global("Error"),&[S("Could not read the active DPI stage to write.")])?);}
let _=c.wait(c.method(this,S("write"),&[c.call(c.load("m_incott_index",super::m_incott_index::init,"incottEncodeSetDpi")?,U,&[v_stage_146.get(),v_dpi_145.get()])?])?)?;
store(&v_got_147,c.call(c.load("m_incott_index",super::m_incott_index::init,"incottDecodeDpiStage")?,U,&[c.wait(c.method(this,S("query"),&[c.load("m_incott_index",super::m_incott_index::init,"INCOTT_CMD_QUERY_DPI_STAGE_VALUE")?,v_stage_146.get()])?)?,v_stage_146.get()])?);
if c.truth(B(!c.eq(v_got_147.get(),v_dpi_145.get()))){return Err(c.new_(c.global("Error"),&[c.concat(&[S("The mouse kept "),{let left=v_got_147.get();if left.nil(){S("an unreadable")}else{left}},S(" DPI instead of "),v_dpi_145.get(),S(".")])])?);}
return Ok(v_dpi_145.get());
}
Ok(U)
}
// IncottHidClient_setAxisDpi @ 823
fn v_IncottHidClient_setAxisDpi_149(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_dpiX_150=Cell::new(U);
let v_dpiY_151=Cell::new(U);
store(&v_dpiX_150,arg(args,0));
store(&v_dpiY_151,arg(args,1));
{
let v_stage_152=Cell::new(U);
let _=c.call(c.load("m_incott_index",super::m_incott_index::init,"incottValidateDpi")?,U,&[v_dpiX_150.get()])?;
let _=c.call(c.load("m_incott_index",super::m_incott_index::init,"incottValidateDpi")?,U,&[v_dpiY_151.get()])?;
store(&v_stage_152,{let left='v_opt_153: {c.get({let optional=c.wait(c.method(this,S("readDpiCycle"),&[])?)?;if optional.nil(){break 'v_opt_153 U;}optional},S("active"))?};if left.nil(){Null}else{left}});
if c.truth(B(c.eq(v_stage_152.get(),Null))){return Err(c.new_(c.global("Error"),&[S("Could not read the active DPI stage to write.")])?);}
if c.truth(B(c.eq(v_dpiX_150.get(),v_dpiY_151.get()))){{

let _=c.wait(c.method(this,S("setDpiStageAxis"),&[v_stage_152.get(),v_dpiX_150.get(),S("both")])?)?;
return Ok(U);
}}
let _=c.wait(c.method(this,S("setDpiStageAxis"),&[v_stage_152.get(),v_dpiX_150.get(),S("x")])?)?;
let _=c.wait(c.method(this,S("setDpiStageAxis"),&[v_stage_152.get(),v_dpiY_151.get(),S("y")])?)?;
}
Ok(U)
}
// IncottHidClient_uploadMacro @ 861
fn v_IncottHidClient_uploadMacro_154(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_macro_155=Cell::new(U);
store(&v_macro_155,arg(args,0));
{
let v_chunks_156=Cell::new(U);
store(&v_chunks_156,c.call(c.load("m_incott_index",super::m_incott_index::init,"incottMacroChunks")?,U,&[c.call(c.load("m_incott_index",super::m_incott_index::init,"incottEncodeMacroBuffer")?,U,&[v_macro_155.get()])?])?);
{'v_loop_157: for elem in c.items(c.method(v_chunks_156.get(),S("entries"),&[])?)?{c.step()?;let v_index_158=Cell::new(U);
let v_chunk_159=Cell::new(U);let v_v_160=elem;store(&v_index_158,c.get(v_v_160,D(0.0))?);store(&v_chunk_159,c.get(v_v_160,D(1.0))?);'v_loop_157_next: {{

let _=c.wait(c.method(c.get(this,S("queue"))?,S("sendChunk"),&[c.call(c.load("m_incott_index",super::m_incott_index::init,"incottEncodeMacroChunkHeader")?,U,&[v_index_158.get(),c.get(v_macro_155.get(),S("bufferId"))?])?,c.load("m_incott_index",super::m_incott_index::init,"INCOTT_REPORT_ID")?,v_chunk_159.get(),c.load("m_incott_index",super::m_incott_index::init,"INCOTT_MACRO_CHUNK_SETTLE_MS")?])?)?;
}}}}
}
Ok(U)
}
// IncottHidClient_readDpiCycle @ 868
fn v_IncottHidClient_readDpiCycle_161(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.call(c.load("m_incott_index",super::m_incott_index::init,"incottDecodeDpiCycle")?,U,&[c.wait(c.method(this,S("query"),&[c.load("m_incott_index",super::m_incott_index::init,"INCOTT_CMD_QUERY_DPI_STAGE")?,c.load("m_incott_index",super::m_incott_index::init,"INCOTT_SUB_NONE")?])?)?])?);
}
Ok(U)
}
// IncottHidClient_setActiveDpiStage @ 884
fn v_IncottHidClient_setActiveDpiStage_162(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_stage_163=Cell::new(U);
store(&v_stage_163,arg(args,0));
{
let v_cycle_164=Cell::new(U);
let v_got_165=Cell::new(U);
if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_stage_163.get()])?));if !c.truth(left){B(c.cmp(v_stage_163.get(),D(0.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_stage_163.get(),c.load("m_incott_index",super::m_incott_index::init,"INCOTT_DPI_STAGE_COUNT")?)>=0.0)}else{left}}){{

return Err(c.new_(c.global("RangeError"),&[c.concat(&[S("DPI stage out of range: "),v_stage_163.get(),S("")])])?);
}}
store(&v_cycle_164,c.wait(c.method(this,S("readDpiCycle"),&[])?)?);
if c.truth(B(c.eq(v_cycle_164.get(),Null))){return Err(c.new_(c.global("Error"),&[S("Could not read the DPI stage cycle to write.")])?);}
if c.truth(B(c.cmp(v_stage_163.get(),c.get(v_cycle_164.get(),S("count"))?)>=0.0)){{

return Err(c.new_(c.global("RangeError"),&[c.concat(&[S("DPI stage "),v_stage_163.get(),S(" is outside this mouse's "),c.get(v_cycle_164.get(),S("count"))?,S("-stage cycle.")])])?);
}}
let _=c.wait(c.method(this,S("write"),&[c.call(c.load("m_incott_index",super::m_incott_index::init,"incottEncodeSetDpiCycle")?,U,&[c.get(v_cycle_164.get(),S("count"))?,v_stage_163.get()])?])?)?;
store(&v_got_165,{let left='v_opt_166: {c.get({let optional=c.wait(c.method(this,S("readDpiCycle"),&[])?)?;if optional.nil(){break 'v_opt_166 U;}optional},S("active"))?};if left.nil(){Null}else{left}});
if c.truth(B(!c.eq(v_got_165.get(),v_stage_163.get()))){return Err(c.new_(c.global("Error"),&[c.concat(&[S("The mouse kept DPI stage "),{let left=v_got_165.get();if left.nil(){S("an unreadable")}else{left}},S(" instead of "),v_stage_163.get(),S(".")])])?);}
return Ok(v_stage_163.get());
}
Ok(U)
}
// IncottHidClient_setDpiStageCount @ 908
fn v_IncottHidClient_setDpiStageCount_167(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_count_168=Cell::new(U);
store(&v_count_168,arg(args,0));
{
let v_cycle_169=Cell::new(U);
let v_active_170=Cell::new(U);
let v_got_171=Cell::new(U);
if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_count_168.get()])?));if !c.truth(left){B(c.cmp(v_count_168.get(),D(1.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_count_168.get(),c.load("m_incott_index",super::m_incott_index::init,"INCOTT_DPI_STAGE_COUNT")?)>0.0)}else{left}}){{

return Err(c.new_(c.global("RangeError"),&[c.concat(&[S("DPI stage count out of range: "),v_count_168.get(),S("")])])?);
}}
store(&v_cycle_169,c.wait(c.method(this,S("readDpiCycle"),&[])?)?);
if c.truth(B(c.eq(v_cycle_169.get(),Null))){return Err(c.new_(c.global("Error"),&[S("Could not read the DPI stage cycle to write.")])?);}
store(&v_active_170,c.method(c.global("Math"),S("min"),&[c.get(v_cycle_169.get(),S("active"))?,D(c.num(v_count_168.get())-c.num(D(1.0)))])?);
let _=c.wait(c.method(this,S("write"),&[c.call(c.load("m_incott_index",super::m_incott_index::init,"incottEncodeSetDpiCycle")?,U,&[v_count_168.get(),v_active_170.get()])?])?)?;
store(&v_got_171,c.wait(c.method(this,S("readDpiCycle"),&[])?)?);
if c.truth(B(!c.eq('v_opt_172: {c.get({let optional=v_got_171.get();if optional.nil(){break 'v_opt_172 U;}optional},S("count"))?},v_count_168.get()))){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("The mouse kept "),{let left='v_opt_173: {c.get({let optional=v_got_171.get();if optional.nil(){break 'v_opt_173 U;}optional},S("count"))?};if left.nil(){S("an unreadable")}else{left}},S(" DPI stages instead of "),v_count_168.get(),S(".")])])?);
}}
return Ok(v_count_168.get());
}
Ok(U)
}
// IncottHidClient_setDpiStageValue @ 929
fn v_IncottHidClient_setDpiStageValue_174(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_stage_175=Cell::new(U);
let v_dpi_176=Cell::new(U);
store(&v_stage_175,arg(args,0));
store(&v_dpi_176,arg(args,1));
{
let v_got_177=Cell::new(U);
if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_stage_175.get()])?));if !c.truth(left){B(c.cmp(v_stage_175.get(),D(0.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_stage_175.get(),c.load("m_incott_index",super::m_incott_index::init,"INCOTT_DPI_STAGE_COUNT")?)>=0.0)}else{left}}){{

return Err(c.new_(c.global("RangeError"),&[c.concat(&[S("DPI stage out of range: "),v_stage_175.get(),S("")])])?);
}}
let _=c.call(c.load("m_incott_index",super::m_incott_index::init,"incottValidateDpi")?,U,&[v_dpi_176.get()])?;
let _=c.wait(c.method(this,S("write"),&[c.call(c.load("m_incott_index",super::m_incott_index::init,"incottEncodeSetDpi")?,U,&[v_stage_175.get(),v_dpi_176.get()])?])?)?;
store(&v_got_177,c.call(c.load("m_incott_index",super::m_incott_index::init,"incottDecodeDpiStage")?,U,&[c.wait(c.method(this,S("query"),&[c.load("m_incott_index",super::m_incott_index::init,"INCOTT_CMD_QUERY_DPI_STAGE_VALUE")?,v_stage_175.get()])?)?,v_stage_175.get()])?);
if c.truth(B(!c.eq(v_got_177.get(),v_dpi_176.get()))){return Err(c.new_(c.global("Error"),&[c.concat(&[S("The mouse kept "),{let left=v_got_177.get();if left.nil(){S("an unreadable")}else{left}},S(" DPI instead of "),v_dpi_176.get(),S(" on stage "),v_stage_175.get(),S(".")])])?);}
return Ok(v_dpi_176.get());
}
Ok(U)
}
// IncottHidClient_setPollingRate @ 940
fn v_IncottHidClient_setPollingRate_178(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_hz_179=Cell::new(U);
store(&v_hz_179,arg(args,0));
{
let v_got_180=Cell::new(U);
let _=c.wait(c.method(this,S("write"),&[c.call(c.load("m_incott_index",super::m_incott_index::init,"incottEncodeSetPollingRate")?,U,&[v_hz_179.get()])?])?)?;
store(&v_got_180,c.call(c.load("m_incott_index",super::m_incott_index::init,"incottDecodePollingRate")?,U,&[c.wait(c.method(this,S("query"),&[c.load("m_incott_index",super::m_incott_index::init,"INCOTT_CMD_QUERY_POLLING")?,c.load("m_incott_index",super::m_incott_index::init,"INCOTT_SUB_NONE")?])?)?])?);
if c.truth(B(!c.eq(v_got_180.get(),v_hz_179.get()))){return Err(c.new_(c.global("Error"),&[c.concat(&[S("The mouse kept "),{let left=v_got_180.get();if left.nil(){S("an unreadable")}else{left}},S(" Hz instead of "),v_hz_179.get(),S(" Hz.")])])?);}
return Ok(v_hz_179.get());
}
Ok(U)
}
// IncottHidClient_setLiftOffDistance @ 947
fn v_IncottHidClient_setLiftOffDistance_181(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_level_182=Cell::new(U);
store(&v_level_182,arg(args,0));
{
let v_tenths_183=Cell::new(U);
let v_gotTenths_184=Cell::new(U);
let v_got_185=Cell::new(U);
store(&v_tenths_183,c.call(c.load("m_incott_index",super::m_incott_index::init,"incottLiftOffTenths")?,U,&[v_level_182.get()])?);
let _=c.wait(c.method(this,S("write"),&[c.call(c.load("m_incott_index",super::m_incott_index::init,"incottEncodeSetLiftOff")?,U,&[v_tenths_183.get(),c.get(this,S("sensorId"))?])?])?)?;
store(&v_gotTenths_184,c.call(c.load("m_incott_index",super::m_incott_index::init,"incottDecodeLiftOffDirect")?,U,&[c.wait(c.method(this,S("query"),&[c.load("m_incott_index",super::m_incott_index::init,"INCOTT_CMD_QUERY_SENSOR")?,c.load("m_incott_index",super::m_incott_index::init,"INCOTT_SUB_LOD")?])?)?,c.get(this,S("sensorId"))?])?);
store(&v_got_185,{if c.truth(B(c.eq(v_gotTenths_184.get(),Null))){Null}else{c.call(c.load("m_incott_index",super::m_incott_index::init,"incottLiftOffLabel")?,U,&[v_gotTenths_184.get()])?}});
if c.truth(B(!c.eq(v_got_185.get(),v_level_182.get()))){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("The mouse kept a "),{let left=v_got_185.get();if left.nil(){S("unreadable")}else{left}},S(" lift-off distance instead of "),v_level_182.get(),S(".")])])?);
}}
return Ok(v_level_182.get());
}
Ok(U)
}
// IncottHidClient_setMotionSync @ 959
fn v_IncottHidClient_setMotionSync_186(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_on_187=Cell::new(U);
store(&v_on_187,arg(args,0));
{
let v_got_188=Cell::new(U);
let _=c.wait(c.method(this,S("write"),&[c.call(c.load("m_incott_index",super::m_incott_index::init,"incottEncodeSetToggle")?,U,&[S("motionSync"),v_on_187.get()])?])?)?;
store(&v_got_188,c.call(c.load("m_incott_index",super::m_incott_index::init,"incottDecodeToggle")?,U,&[c.wait(c.method(this,S("query"),&[c.load("m_incott_index",super::m_incott_index::init,"INCOTT_CMD_QUERY_SENSOR")?,c.load("m_incott_index",super::m_incott_index::init,"INCOTT_SUB_MOTION_SYNC")?])?)?,c.load("m_incott_index",super::m_incott_index::init,"INCOTT_SUB_MOTION_SYNC")?])?);
if c.truth(B(!c.eq(v_got_188.get(),v_on_187.get()))){return Err(c.new_(c.global("Error"),&[c.concat(&[S("The mouse kept Motion Sync "),c.call(c.load("m_drivers_incott_hid",super::m_drivers_incott_hid::init,"toggleWord")?,U,&[v_got_188.get()])?,S(" instead of "),{if c.truth(v_on_187.get()){S("on")}else{S("off")}},S(".")])])?);}
return Ok(v_on_187.get());
}
Ok(U)
}
// IncottHidClient_setAngleSnapping @ 968
fn v_IncottHidClient_setAngleSnapping_189(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_on_190=Cell::new(U);
store(&v_on_190,arg(args,0));
{
let v_got_191=Cell::new(U);
let _=c.wait(c.method(this,S("write"),&[c.call(c.load("m_incott_index",super::m_incott_index::init,"incottEncodeSetToggle")?,U,&[S("angleSnapping"),v_on_190.get()])?])?)?;
store(&v_got_191,c.call(c.load("m_incott_index",super::m_incott_index::init,"incottDecodeToggle")?,U,&[c.wait(c.method(this,S("query"),&[c.load("m_incott_index",super::m_incott_index::init,"INCOTT_CMD_QUERY_SENSOR")?,c.load("m_incott_index",super::m_incott_index::init,"INCOTT_SUB_ANGLE_SNAP")?])?)?,c.load("m_incott_index",super::m_incott_index::init,"INCOTT_SUB_ANGLE_SNAP")?])?);
if c.truth(B(!c.eq(v_got_191.get(),v_on_190.get()))){return Err(c.new_(c.global("Error"),&[c.concat(&[S("The mouse kept angle snapping "),c.call(c.load("m_drivers_incott_hid",super::m_drivers_incott_hid::init,"toggleWord")?,U,&[v_got_191.get()])?,S(" instead of "),{if c.truth(v_on_190.get()){S("on")}else{S("off")}},S(".")])])?);}
return Ok(v_on_190.get());
}
Ok(U)
}
// IncottHidClient_setRippleControl @ 975
fn v_IncottHidClient_setRippleControl_192(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_on_193=Cell::new(U);
store(&v_on_193,arg(args,0));
{
let v_got_194=Cell::new(U);
let _=c.wait(c.method(this,S("write"),&[c.call(c.load("m_incott_index",super::m_incott_index::init,"incottEncodeSetToggle")?,U,&[S("rippleControl"),v_on_193.get()])?])?)?;
store(&v_got_194,c.call(c.load("m_incott_index",super::m_incott_index::init,"incottDecodeToggle")?,U,&[c.wait(c.method(this,S("query"),&[c.load("m_incott_index",super::m_incott_index::init,"INCOTT_CMD_QUERY_SENSOR")?,c.load("m_incott_index",super::m_incott_index::init,"INCOTT_SUB_RIPPLE")?])?)?,c.load("m_incott_index",super::m_incott_index::init,"INCOTT_SUB_RIPPLE")?])?);
if c.truth(B(!c.eq(v_got_194.get(),v_on_193.get()))){return Err(c.new_(c.global("Error"),&[c.concat(&[S("The mouse kept ripple control "),c.call(c.load("m_drivers_incott_hid",super::m_drivers_incott_hid::init,"toggleWord")?,U,&[v_got_194.get()])?,S(" instead of "),{if c.truth(v_on_193.get()){S("on")}else{S("off")}},S(".")])])?);}
return Ok(v_on_193.get());
}
Ok(U)
}
// IncottHidClient_setDebounceTime @ 982
fn v_IncottHidClient_setDebounceTime_195(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_ms_196=Cell::new(U);
store(&v_ms_196,arg(args,0));
{
let v_got_197=Cell::new(U);
let _=c.wait(c.method(this,S("write"),&[c.call(c.load("m_incott_index",super::m_incott_index::init,"incottEncodeSetDebounce")?,U,&[v_ms_196.get()])?])?)?;
store(&v_got_197,c.call(c.load("m_incott_index",super::m_incott_index::init,"incottDecodeDebounce")?,U,&[c.wait(c.method(this,S("query"),&[c.load("m_incott_index",super::m_incott_index::init,"INCOTT_CMD_QUERY_TIMING")?,c.load("m_incott_index",super::m_incott_index::init,"INCOTT_SUB_DEBOUNCE")?])?)?])?);
if c.truth(B(!c.eq(v_got_197.get(),v_ms_196.get()))){return Err(c.new_(c.global("Error"),&[c.concat(&[S("The mouse kept "),{let left=v_got_197.get();if left.nil(){S("an unreadable")}else{left}},S(" ms debounce instead of "),v_ms_196.get(),S(" ms.")])])?);}
return Ok(v_ms_196.get());
}
Ok(U)
}
// IncottHidClient_setSleepTimeout @ 989
fn v_IncottHidClient_setSleepTimeout_198(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_seconds_199=Cell::new(U);
store(&v_seconds_199,arg(args,0));
{
let v_got_200=Cell::new(U);
let _=c.wait(c.method(this,S("write"),&[c.call(c.load("m_incott_index",super::m_incott_index::init,"incottEncodeSetSleep")?,U,&[v_seconds_199.get()])?])?)?;
store(&v_got_200,c.call(c.load("m_incott_index",super::m_incott_index::init,"incottDecodeSleep")?,U,&[c.wait(c.method(this,S("query"),&[c.load("m_incott_index",super::m_incott_index::init,"INCOTT_CMD_QUERY_TIMING")?,c.load("m_incott_index",super::m_incott_index::init,"INCOTT_SUB_SLEEP")?])?)?])?);
if c.truth(B(!c.eq(v_got_200.get(),v_seconds_199.get()))){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("The mouse kept a "),{let left=v_got_200.get();if left.nil(){S("an unreadable")}else{left}},S(" s sleep timer instead of "),v_seconds_199.get(),S(" s.")])])?);
}}
return Ok(v_seconds_199.get());
}
Ok(U)
}
// IncottHidClient_readButtonMappings @ 1024
fn v_IncottHidClient_readButtonMappings_201(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_mappings_202=Cell::new(U);
store(&v_mappings_202,c.obj(&[]));
{'v_loop_203: for elem in c.items(c.load("m_incott_index",super::m_incott_index::init,"INCOTT_BUTTON_NAMES")?)?{c.step()?;let v_name_204=Cell::new(U);store(&v_name_204,elem);'v_loop_203_next: {{
let v_index_205=Cell::new(U);
let v_binding_206=Cell::new(U);
let v_macroSlot_207=Cell::new(U);
store(&v_index_205,c.get(c.load("m_incott_index",super::m_incott_index::init,"INCOTT_BUTTON_WIRE_INDEX")?,v_name_204.get())?);
store(&v_binding_206,c.call(c.load("m_incott_index",super::m_incott_index::init,"incottDecodeButtonBinding")?,U,&[c.wait(c.method(this,S("query"),&[c.load("m_incott_index",super::m_incott_index::init,"INCOTT_CMD_QUERY_BUTTON")?,v_index_205.get()])?)?,v_index_205.get()])?);
if c.truth(B(c.eq(v_binding_206.get(),Null))){return Ok(Null);}
store(&v_macroSlot_207,c.call(c.load("m_incott_index",super::m_incott_index::init,"incottMacroSlotFromBinding")?,U,&[c.get(v_binding_206.get(),S("code"))?])?);
if c.truth(B(!c.eq(v_macroSlot_207.get(),Null))){{

let _={let obj=v_mappings_202.get();let key=v_name_204.get();c.set(obj,key,{if c.truth(B(c.eq(v_macroSlot_207.get(),c.method(c.load("m_incott_index",super::m_incott_index::init,"INCOTT_BUTTON_NAMES")?,S("indexOf"),&[v_name_204.get()])?))){c.load("m_incott_index",super::m_incott_index::init,"INCOTT_MACRO_ACTION_LABEL")?}else{c.concat(&[S("Macro (buffer "),v_macroSlot_207.get(),S(")")])}})?};
break 'v_loop_203_next;
}}
let _={let obj=v_mappings_202.get();let key=v_name_204.get();c.set(obj,key,{let left=c.get(v_binding_206.get(),S("label"))?;if left.nil(){c.concat(&[S("Unknown (0x"),c.method(c.method(c.get(v_binding_206.get(),S("code"))?,S("toString"),&[D(16.0)])?,S("padStart"),&[D(8.0),S("0")])?,S(")")])}else{left}})?};
}}}}
return Ok(v_mappings_202.get());
}
Ok(U)
}
// callback @ 1056
fn v_callback_215(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_button_209=caps[0];
let v_candidate_216=Cell::new(U);
store(&v_candidate_216,arg(args,0));
Ok(B(c.eq(v_candidate_216.get(),c.val(v_button_209))))
}
// IncottHidClient_setButtonMapping @ 1055
fn v_IncottHidClient_setButtonMapping_208(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_button_209=c.slot(U);
let v_actionLabel_210=Cell::new(U);
c.assign(v_button_209,arg(args,0));
store(&v_actionLabel_210,arg(args,1));
{
let v_name_211=Cell::new(U);
let v_code_212=Cell::new(U);
let v_index_213=Cell::new(U);
let v_applied_214=Cell::new(U);
store(&v_name_211,c.method(c.load("m_incott_index",super::m_incott_index::init,"INCOTT_BUTTON_NAMES")?,S("find"),&[c.func(v_callback_215,false,Some(this),&[v_button_209])])?);
if c.truth(B(c.eq(v_name_211.get(),U))){return Err(c.new_(c.global("Error"),&[c.concat(&[S("This mouse has no \""),c.val(v_button_209),S("\" button.")])])?);}
store(&v_code_212,{if c.truth(B(c.eq(v_actionLabel_210.get(),c.load("m_incott_index",super::m_incott_index::init,"INCOTT_MACRO_ACTION_LABEL")?))){c.call(c.load("m_incott_index",super::m_incott_index::init,"incottMacroBindingForButton")?,U,&[v_name_211.get()])?}else{c.call(c.load("m_incott_index",super::m_incott_index::init,"incottButtonActionCode")?,U,&[v_actionLabel_210.get()])?}});
if c.truth(B(c.eq(v_code_212.get(),Null))){return Err(c.new_(c.global("Error"),&[c.concat(&[S("Unknown button action \""),v_actionLabel_210.get(),S("\".")])])?);}
store(&v_index_213,c.get(c.load("m_incott_index",super::m_incott_index::init,"INCOTT_BUTTON_WIRE_INDEX")?,v_name_211.get())?);
let _=c.wait(c.method(this,S("write"),&[c.call(c.load("m_incott_index",super::m_incott_index::init,"incottEncodeSetButtonBinding")?,U,&[v_index_213.get(),v_code_212.get()])?])?)?;
store(&v_applied_214,c.call(c.load("m_incott_index",super::m_incott_index::init,"incottDecodeButtonBinding")?,U,&[c.wait(c.method(this,S("query"),&[c.load("m_incott_index",super::m_incott_index::init,"INCOTT_CMD_QUERY_BUTTON")?,v_index_213.get()])?)?,v_index_213.get()])?);
if c.truth(B(c.eq(v_applied_214.get(),Null))){return Err(c.new_(c.global("Error"),&[S("The mouse did not confirm the button change.")])?);}
if c.truth(B(!c.eq(c.get(v_applied_214.get(),S("code"))?,v_code_212.get()))){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("The mouse kept "),{let left=c.get(v_applied_214.get(),S("label"))?;if left.nil(){S("another binding")}else{left}},S(" on "),v_name_211.get(),S(" instead of "),v_actionLabel_210.get(),S(".")])])?);
}}
}
Ok(U)
}
// IncottHidClient_getFireKey @ 1080
fn v_IncottHidClient_getFireKey_217(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.call(c.load("m_incott_index",super::m_incott_index::init,"incottDecodeFireKey")?,U,&[c.wait(c.method(this,S("query"),&[c.load("m_incott_index",super::m_incott_index::init,"INCOTT_CMD_QUERY_TIMING")?,c.load("m_incott_index",super::m_incott_index::init,"INCOTT_SUB_FIRE_KEY")?])?)?])?);
}
Ok(U)
}
// IncottHidClient_setFireKey @ 1091
fn v_IncottHidClient_setFireKey_218(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_times_219=Cell::new(U);
let v_intervalMs_220=Cell::new(U);
store(&v_times_219,arg(args,0));
store(&v_intervalMs_220,arg(args,1));
{
let v_got_221=Cell::new(U);
let _=c.wait(c.method(this,S("write"),&[c.call(c.load("m_incott_index",super::m_incott_index::init,"incottEncodeSetFireKey")?,U,&[v_times_219.get(),v_intervalMs_220.get()])?])?)?;
store(&v_got_221,c.wait(c.method(this,S("getFireKey"),&[])?)?);
if c.truth(B(c.eq(v_got_221.get(),Null))){return Err(c.new_(c.global("Error"),&[S("The mouse did not confirm the fire key change.")])?);}
if c.truth({let left=B(!c.eq(c.get(v_got_221.get(),S("times"))?,v_times_219.get()));if !c.truth(left){B(!c.eq(c.get(v_got_221.get(),S("intervalMs"))?,v_intervalMs_220.get()))}else{left}}){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("The mouse kept "),c.get(v_got_221.get(),S("times"))?,S(" clicks at "),c.get(v_got_221.get(),S("intervalMs"))?,S(" ms instead of "),v_times_219.get(),S(" at "),v_intervalMs_220.get(),S(" ms.")])])?);
}}
return Ok(v_got_221.get());
}
Ok(U)
}
// IncottHidClient_setReceiverLed @ 1101
fn v_IncottHidClient_setReceiverLed_222(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_mode_223=Cell::new(U);
store(&v_mode_223,arg(args,0));
{
let v_got_224=Cell::new(U);
let _=c.wait(c.method(this,S("write"),&[c.call(c.load("m_incott_index",super::m_incott_index::init,"incottEncodeSetReceiverLed")?,U,&[v_mode_223.get()])?])?)?;
store(&v_got_224,c.call(c.load("m_incott_index",super::m_incott_index::init,"incottDecodeReceiverLed")?,U,&[c.wait(c.method(this,S("query"),&[c.load("m_incott_index",super::m_incott_index::init,"INCOTT_CMD_QUERY_RECEIVER_LED")?,c.load("m_incott_index",super::m_incott_index::init,"INCOTT_SUB_NONE")?])?)?])?);
if c.truth(B(!c.eq(v_got_224.get(),v_mode_223.get()))){return Err(c.new_(c.global("Error"),&[c.concat(&[S("The mouse kept receiver LED mode "),{let left=v_got_224.get();if left.nil(){S("unreadable")}else{left}},S(" instead of "),v_mode_223.get(),S(".")])])?);}
return Ok(v_mode_223.get());
}
Ok(U)
}
// IncottHidClient_setPerformanceMode @ 1121
fn v_IncottHidClient_setPerformanceMode_225(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_mode_226=Cell::new(U);
store(&v_mode_226,arg(args,0));
{
let v_got_227=Cell::new(U);
let _=c.wait(c.method(this,S("write"),&[c.call(c.load("m_incott_index",super::m_incott_index::init,"incottEncodeSetPerformanceMode")?,U,&[v_mode_226.get()])?])?)?;
store(&v_got_227,c.call(c.load("m_incott_index",super::m_incott_index::init,"incottDecodePerformanceMode")?,U,&[c.wait(c.method(this,S("query"),&[c.load("m_incott_index",super::m_incott_index::init,"INCOTT_CMD_QUERY_SENSOR")?,c.load("m_incott_index",super::m_incott_index::init,"INCOTT_SUB_PERFORMANCE")?])?)?])?);
if c.truth({let left=B(!c.eq(v_got_227.get(),Null));if c.truth(left){B(!c.eq(v_got_227.get(),v_mode_226.get()))}else{left}}){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("The mouse kept performance mode "),v_got_227.get(),S(" instead of "),v_mode_226.get(),S(".")])])?);
}}
return Ok(v_mode_226.get());
}
Ok(U)
}
// IncottHidClient_getPerformanceMode @ 1130
fn v_IncottHidClient_getPerformanceMode_228(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.call(c.load("m_incott_index",super::m_incott_index::init,"incottDecodePerformanceMode")?,U,&[c.wait(c.method(this,S("query"),&[c.load("m_incott_index",super::m_incott_index::init,"INCOTT_CMD_QUERY_SENSOR")?,c.load("m_incott_index",super::m_incott_index::init,"INCOTT_SUB_PERFORMANCE")?])?)?])?);
}
Ok(U)
}
// IncottHidClient_getPowerModes @ 1140
fn v_IncottHidClient_getPowerModes_229(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.list(&{let mut v_v_230=Vec::new();v_v_230.extend(c.items(c.load("m_incott_index",super::m_incott_index::init,"INCOTT_PERFORMANCE_MODE_NAMES")?)?);v_v_230}));
}
Ok(U)
}
// IncottHidClient_setPowerMode @ 1160
fn v_IncottHidClient_setPowerMode_231(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_name_232=Cell::new(U);
store(&v_name_232,arg(args,0));
{
let v_wire_233=Cell::new(U);
let v_got_234=Cell::new(U);
store(&v_wire_233,c.call(c.load("m_incott_index",super::m_incott_index::init,"incottPerformanceModeToWire")?,U,&[v_name_232.get()])?);
if c.truth(B(c.eq(v_wire_233.get(),Null))){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("This mouse has no \""),v_name_232.get(),S("\" performance mode.")])])?);
}}
let _=c.wait(c.method(this,S("write"),&[c.call(c.load("m_incott_index",super::m_incott_index::init,"incottEncodeSetPerformanceMode")?,U,&[v_wire_233.get()])?])?)?;
store(&v_got_234,c.call(c.load("m_incott_index",super::m_incott_index::init,"incottDecodePerformanceMode")?,U,&[c.wait(c.method(this,S("query"),&[c.load("m_incott_index",super::m_incott_index::init,"INCOTT_CMD_QUERY_SENSOR")?,c.load("m_incott_index",super::m_incott_index::init,"INCOTT_SUB_PERFORMANCE")?])?)?])?);
if c.truth(B(c.eq(v_got_234.get(),Null))){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("Could not read back the performance mode to confirm "),v_name_232.get(),S(".")])])?);
}}
if c.truth(B(!c.eq(v_got_234.get(),v_wire_233.get()))){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("The mouse kept performance mode "),{let left=c.call(c.load("m_incott_index",super::m_incott_index::init,"incottPerformanceModeFromWire")?,U,&[v_got_234.get()])?;if left.nil(){v_got_234.get()}else{left}},S(" instead of "),v_name_232.get(),S(".")])])?);
}}
}
Ok(U)
}
// IncottHidClient_query @ 1175
fn v_IncottHidClient_query_235(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_cmd_236=Cell::new(U);
let v_sub_237=Cell::new(U);
store(&v_cmd_236,arg(args,0));
store(&v_sub_237,arg(args,1));
{
let v_matchSub_238=Cell::new(U);
store(&v_matchSub_238,{if c.truth(c.method(c.load("m_drivers_incott_hid",super::m_drivers_incott_hid::init,"SUB_ECHOING_QUERIES")?,S("includes"),&[v_cmd_236.get()])?){v_sub_237.get()}else{Null}});
return Ok({let left=c.wait(c.method(c.get(this,S("queue"))?,S("request"),&[c.call(c.load("m_incott_index",super::m_incott_index::init,"incottEncodeQuery")?,U,&[v_cmd_236.get(),v_sub_237.get()])?,v_cmd_236.get(),v_matchSub_238.get()])?)?;if left.nil(){c.new_(c.global("Uint8Array"),&[c.load("m_incott_index",super::m_incott_index::init,"INCOTT_RESPONSE_LENGTH")?])?}else{left}});
}
Ok(U)
}
// IncottHidClient_queryDpiAxis @ 1185
fn v_IncottHidClient_queryDpiAxis_239(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_stage_240=Cell::new(U);
let v_axis_241=Cell::new(U);
store(&v_stage_240,arg(args,0));
store(&v_axis_241,arg(args,1));
{
let v_frame_242=Cell::new(U);
store(&v_frame_242,c.wait(c.method(c.get(this,S("queue"))?,S("request"),&[c.call(c.load("m_incott_index",super::m_incott_index::init,"incottEncodeQueryDpiAxis")?,U,&[v_stage_240.get(),v_axis_241.get()])?,c.load("m_incott_index",super::m_incott_index::init,"INCOTT_CMD_QUERY_DPI_STAGE_VALUE")?,v_stage_240.get(),c.get(c.load("m_incott_index",super::m_incott_index::init,"INCOTT_DPI_AXIS")?,v_axis_241.get())?])?)?);
return Ok({let left=v_frame_242.get();if left.nil(){c.new_(c.global("Uint8Array"),&[c.load("m_incott_index",super::m_incott_index::init,"INCOTT_RESPONSE_LENGTH")?])?}else{left}});
}
Ok(U)
}
// IncottHidClient_readDpiStageAxis @ 1190
fn v_IncottHidClient_readDpiStageAxis_243(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_stage_244=Cell::new(U);
let v_axis_245=Cell::new(U);
store(&v_stage_244,arg(args,0));
store(&v_axis_245,arg(args,1));
{

if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_stage_244.get()])?));if !c.truth(left){B(c.cmp(v_stage_244.get(),D(0.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_stage_244.get(),c.load("m_incott_index",super::m_incott_index::init,"INCOTT_DPI_STAGE_COUNT")?)>=0.0)}else{left}}){{

return Err(c.new_(c.global("RangeError"),&[c.concat(&[S("DPI stage out of range: "),v_stage_244.get(),S("")])])?);
}}
return Ok(c.call(c.load("m_incott_index",super::m_incott_index::init,"incottDecodeDpiStageAxis")?,U,&[c.wait(c.method(this,S("queryDpiAxis"),&[v_stage_244.get(),v_axis_245.get()])?)?,v_stage_244.get(),v_axis_245.get()])?);
}
Ok(U)
}
// IncottHidClient_setDpiStageAxis @ 1203
fn v_IncottHidClient_setDpiStageAxis_246(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_stage_247=Cell::new(U);
let v_dpi_248=Cell::new(U);
let v_axis_249=Cell::new(U);
store(&v_stage_247,arg(args,0));
store(&v_dpi_248,arg(args,1));
store(&v_axis_249,arg(args,2));
{
let v_readAxis_250=Cell::new(U);
let v_got_251=Cell::new(U);
if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_stage_247.get()])?));if !c.truth(left){B(c.cmp(v_stage_247.get(),D(0.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_stage_247.get(),c.load("m_incott_index",super::m_incott_index::init,"INCOTT_DPI_STAGE_COUNT")?)>=0.0)}else{left}}){{

return Err(c.new_(c.global("RangeError"),&[c.concat(&[S("DPI stage out of range: "),v_stage_247.get(),S("")])])?);
}}
let _=c.call(c.load("m_incott_index",super::m_incott_index::init,"incottValidateDpi")?,U,&[v_dpi_248.get()])?;
let _=c.wait(c.method(this,S("write"),&[c.call(c.load("m_incott_index",super::m_incott_index::init,"incottEncodeSetDpi")?,U,&[v_stage_247.get(),v_dpi_248.get(),v_axis_249.get()])?])?)?;
store(&v_readAxis_250,{if c.truth(B(c.eq(v_axis_249.get(),S("both")))){S("x")}else{v_axis_249.get()}});
store(&v_got_251,c.wait(c.method(this,S("readDpiStageAxis"),&[v_stage_247.get(),v_readAxis_250.get()])?)?);
if c.truth(B(!c.eq(v_got_251.get(),v_dpi_248.get()))){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("The mouse kept "),{let left=v_got_251.get();if left.nil(){S("an unreadable")}else{left}},S(" "),c.method(v_readAxis_250.get(),S("toUpperCase"),&[])?,S(" DPI instead of "),v_dpi_248.get(),S(".")])])?);
}}
return Ok(v_dpi_248.get());
}
Ok(U)
}
// IncottHidClient_write @ 1217
fn v_IncottHidClient_write_252(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_payload_253=Cell::new(U);
store(&v_payload_253,arg(args,0));
{

let _=c.wait(c.method(c.get(this,S("queue"))?,S("send"),&[v_payload_253.get()])?)?;
}
Ok(U)
}
// callback @ 362
fn v_callback_255(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_event_256=Cell::new(U);
store(&v_event_256,arg(args,0));
{
let v_decoded_257=Cell::new(U);
if c.truth(B(!c.eq(c.get(v_event_256.get(),S("reportId"))?,c.load("m_incott_index",super::m_incott_index::init,"INCOTT_INPUT_REPORT_ID")?))){return Ok(U);}
if c.truth(B(c.cmp(c.get(c.get(v_event_256.get(),S("data"))?,S("byteLength"))?,D(2.0))<0.0)){return Ok(U);}
store(&v_decoded_257,c.call(c.load("m_incott_index",super::m_incott_index::init,"incottDecodeInputStatus")?,U,&[c.method(c.get(v_event_256.get(),S("data"))?,S("getUint8"),&[D(0.0)])?,c.method(c.get(v_event_256.get(),S("data"))?,S("getUint8"),&[D(1.0)])?])?);
if c.truth(v_decoded_257.get()){let _={let obj=this;let key=S("lastInputStatus");c.set(obj,key,v_decoded_257.get())?};}
}
Ok(U)
}
// IncottHidClient_fields @ 0
fn v_IncottHidClient_fields_254(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

let _={let obj=this;let key=S("device");c.set(obj,key,U)?};
let _={let obj=this;let key=S("queue");c.set(obj,key,U)?};
let _={let obj=this;let key=S("lastInputStatus");c.set(obj,key,Null)?};
let _={let obj=this;let key=S("collectionVerified");c.set(obj,key,Null)?};
let _={let obj=this;let key=S("sensorId");c.set(obj,key,Null)?};
let _={let obj=this;let key=S("onInputReport");c.set(obj,key,c.func(v_callback_255,false,Some(this),&[]))?};
}
Ok(U)
}
