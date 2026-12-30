// Native Rust port of @openmouse/protocol 0.92.0. AGPL-3.0-or-later. See tools/translate.mjs.
// drivers/hitscan/hid.js
use crate::*;
pub(super) fn init(c:&Ctx)->R{
let this=U;
c.define("m_drivers_hitscan_hid","MODEL",c.method(c.load("m_hitscan_index",super::m_hitscan_index::init,"HITSCAN_MODELS")?,S("get"),&[D(1.0)])?);
c.define("m_drivers_hitscan_hid","STAGE_STRIDE",D(4.0));
c.define("m_drivers_hitscan_hid","LIFT_OFF_STOPS",c.obj(&[(S("1"),S("Low")),
(S("2"),S("High"))]));
c.define("m_drivers_hitscan_hid","HitscanHidClient",{let class=c.class("HitscanHidClient",U,c.func(v_HitscanHidClient_fields_257,false,None,&[]),c.func(v_HitscanHidClient_constructor_1,false,None,&[]),&[(true,false,"isSupported",c.func(v_HitscanHidClient_isSupported_5,false,None,&[])),
(false,false,"open",c.func(v_HitscanHidClient_open_20,false,None,&[])),
(false,false,"openOnce",c.func(v_HitscanHidClient_openOnce_23,true,None,&[])),
(false,false,"run",c.func(v_HitscanHidClient_run_24,false,None,&[])),
(false,false,"exchangeNow",c.func(v_HitscanHidClient_exchangeNow_28,true,None,&[])),
(false,false,"exchange",c.func(v_HitscanHidClient_exchange_55,false,None,&[])),
(false,false,"readNow",c.func(v_HitscanHidClient_readNow_59,true,None,&[])),
(false,false,"readFlash",c.func(v_HitscanHidClient_readFlash_70,false,None,&[])),
(false,false,"writeNow",c.func(v_HitscanHidClient_writeNow_74,true,None,&[])),
(false,false,"writeFlash",c.func(v_HitscanHidClient_writeFlash_83,false,None,&[])),
(false,false,"close",c.func(v_HitscanHidClient_close_88,true,None,&[])),
(false,false,"startNotifications",c.func(v_HitscanHidClient_startNotifications_92,true,None,&[])),
(false,false,"transport",c.func(v_HitscanHidClient_transport_93,false,None,&[])),
(false,false,"displayName",c.func(v_HitscanHidClient_displayName_95,false,None,&[])),
(false,false,"deviceBrand",c.func(v_HitscanHidClient_deviceBrand_96,false,None,&[])),
(false,false,"isWireless",c.func(v_HitscanHidClient_isWireless_97,false,None,&[])),
(false,false,"maxDpi",c.func(v_HitscanHidClient_maxDpi_98,false,None,&[])),
(false,false,"getDpiOptions",c.func(v_HitscanHidClient_getDpiOptions_99,false,None,&[])),
(false,false,"getSupportedPollingRates",c.func(v_HitscanHidClient_getSupportedPollingRates_101,false,None,&[])),
(false,false,"getDebounceMaxMs",c.func(v_HitscanHidClient_getDebounceMaxMs_103,false,None,&[])),
(false,false,"getSleepOptions",c.func(v_HitscanHidClient_getSleepOptions_104,false,None,&[])),
(false,false,"readStatus",c.func(v_HitscanHidClient_readStatus_106,false,None,&[])),
(false,false,"readLiveStatus",c.func(v_HitscanHidClient_readLiveStatus_149,true,None,&[])),
(false,false,"readHead",c.func(v_HitscanHidClient_readHead_160,true,None,&[])),
(false,false,"readActiveStage",c.func(v_HitscanHidClient_readActiveStage_162,true,None,&[])),
(false,false,"readBattery",c.func(v_HitscanHidClient_readBattery_164,true,None,&[])),
(false,false,"liftOffScale",c.func(v_HitscanHidClient_liftOffScale_169,false,None,&[])),
(false,false,"patch",c.func(v_HitscanHidClient_patch_172,false,None,&[])),
(false,false,"writeScalar",c.func(v_HitscanHidClient_writeScalar_175,true,None,&[])),
(false,false,"setSleepTimeout",c.func(v_HitscanHidClient_setSleepTimeout_178,false,None,&[])),
(false,false,"setPollingRate",c.func(v_HitscanHidClient_setPollingRate_182,false,None,&[])),
(false,false,"setDpi",c.func(v_HitscanHidClient_setDpi_185,false,None,&[])),
(false,false,"setDpiStageValue",c.func(v_HitscanHidClient_setDpiStageValue_189,false,None,&[])),
(false,false,"writeStage",c.func(v_HitscanHidClient_writeStage_193,true,None,&[])),
(false,false,"setActiveDpiStage",c.func(v_HitscanHidClient_setActiveDpiStage_203,false,None,&[])),
(false,false,"setDpiStageCount",c.func(v_HitscanHidClient_setDpiStageCount_211,false,None,&[])),
(false,false,"setDpiStageColor",c.func(v_HitscanHidClient_setDpiStageColor_215,false,None,&[])),
(false,false,"setLiftOffDistance",c.func(v_HitscanHidClient_setLiftOffDistance_226,false,None,&[])),
(false,false,"setLiftOffScale",c.func(v_HitscanHidClient_setLiftOffScale_230,false,None,&[])),
(false,false,"setDebounceTime",c.func(v_HitscanHidClient_setDebounceTime_234,false,None,&[])),
(false,false,"setMotionSync",c.func(v_HitscanHidClient_setMotionSync_237,false,None,&[])),
(false,false,"setAngleSnapping",c.func(v_HitscanHidClient_setAngleSnapping_239,false,None,&[])),
(false,false,"setRippleControl",c.func(v_HitscanHidClient_setRippleControl_241,false,None,&[])),
(false,false,"setFlag",c.func(v_HitscanHidClient_setFlag_243,false,None,&[])),
(false,false,"setButtonMapping",c.func(v_HitscanHidClient_setButtonMapping_248,false,None,&[]))]);class});
Ok(U)
}
// HitscanHidClient_constructor @ 29
fn v_HitscanHidClient_constructor_1(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_2=Cell::new(U);
let v_options_3=Cell::new(U);
store(&v_device_2,arg(args,0));
let v_v_4=arg(args,1);store(&v_options_3,if v_v_4.undef(){c.obj(&[])}else{v_v_4});
{

let _={let obj=this;let key=S("device");c.set(obj,key,v_device_2.get())?};
let _={let obj=this;let key=S("timeoutMs");c.set(obj,key,{let left=c.get(v_options_3.get(),S("replyTimeoutMs"))?;if left.nil(){D(100.0)}else{left}})?};
let _={let obj=this;let key=S("attempts");c.set(obj,key,{let left=c.get(v_options_3.get(),S("attempts"))?;if left.nil(){D(3.0)}else{left}})?};
if c.truth({let left=B(!c.truth(c.method(c.global("Number"),S("isFinite"),&[c.get(this,S("timeoutMs"))?])?));if !c.truth(left){B(c.cmp(c.get(this,S("timeoutMs"))?,D(0.0))<=0.0)}else{left}}){return Err(c.new_(c.global("RangeError"),&[S("Invalid Hitscan timeout.")])?);}
if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[c.get(this,S("attempts"))?])?));if !c.truth(left){B(c.cmp(c.get(this,S("attempts"))?,D(1.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(c.get(this,S("attempts"))?,D(5.0))>0.0)}else{left}}){return Err(c.new_(c.global("RangeError"),&[S("Invalid Hitscan attempt count.")])?);}
let _={let obj=this;let key=S("notify");c.set(obj,key,c.get(v_options_3.get(),S("onNotification"))?)?};
}
Ok(U)
}
// callback @ 42
fn v_callback_13(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_bits_14=Cell::new(U);
let v_item_15=Cell::new(U);
store(&v_bits_14,arg(args,0));
store(&v_item_15,arg(args,1));
Ok(c.add(v_bits_14.get(),D(c.num(c.get(v_item_15.get(),S("reportSize"))?)*c.num(c.get(v_item_15.get(),S("reportCount"))?))))
}
// callback @ 42
fn v_callback_11(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_report_12=Cell::new(U);
store(&v_report_12,arg(args,0));
Ok({let left=B(c.eq(c.get(v_report_12.get(),S("reportId"))?,c.load("m_hitscan_index",super::m_hitscan_index::init,"HITSCAN_REPORT_ID")?));if c.truth(left){B(c.eq(c.method(c.get(v_report_12.get(),S("items"))?,S("reduce"),&[c.func(v_callback_13,false,Some(this),&[]),D(0.0)])?,D(128.0)))}else{left}})
}
// callback @ 42
fn v_callback_9(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_reports_10=Cell::new(U);
store(&v_reports_10,arg(args,0));
Ok(c.method(v_reports_10.get(),S("some"),&[c.func(v_callback_11,false,Some(this),&[])])?)
}
// callback @ 43
fn v_callback_18(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_hasReport_7=caps[0];
let v_find_8=caps[1];
let v_collection_19=Cell::new(U);
store(&v_collection_19,arg(args,0));
Ok({let left={let left=c.call(c.val(v_hasReport_7),U,&[c.get(v_collection_19.get(),S("inputReports"))?])?;if c.truth(left){c.call(c.val(v_hasReport_7),U,&[c.get(v_collection_19.get(),S("outputReports"))?])?}else{left}};if !c.truth(left){c.call(c.val(v_find_8),U,&[c.get(v_collection_19.get(),S("children"))?])?}else{left}})
}
// callback @ 43
fn v_callback_16(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_hasReport_7=caps[0];
let v_find_8=caps[1];
let v_collections_17=Cell::new(U);
store(&v_collections_17,arg(args,0));
Ok(c.method(v_collections_17.get(),S("some"),&[c.func(v_callback_18,false,Some(this),&[v_hasReport_7,v_find_8])])?)
}
// HitscanHidClient_isSupported @ 39
fn v_HitscanHidClient_isSupported_5(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_6=Cell::new(U);
store(&v_device_6,arg(args,0));
{
let v_hasReport_7=c.slot(U);
let v_find_8=c.slot(U);
if c.truth({let left=B(!c.eq(c.get(v_device_6.get(),S("vendorId"))?,c.load("m_hitscan_index",super::m_hitscan_index::init,"HITSCAN_VENDOR_ID")?));if !c.truth(left){B(!c.truth(c.method(c.load("m_hitscan_index",super::m_hitscan_index::init,"HITSCAN_PRODUCTS")?,S("has"),&[c.get(v_device_6.get(),S("productId"))?])?))}else{left}}){return Ok(B(false));}
c.assign(v_hasReport_7,c.func(v_callback_9,false,Some(this),&[]));
c.assign(v_find_8,c.func(v_callback_16,false,Some(this),&[v_hasReport_7,v_find_8]));
return Ok(c.call(c.val(v_find_8),U,&[c.get(v_device_6.get(),S("collections"))?])?);
}
Ok(U)
}
// callback @ 67
fn v_callback_21(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_error_22=Cell::new(U);
store(&v_error_22,arg(args,0));
{

let _={let obj=this;let key=S("opening");c.set(obj,key,Null)?};
return Err(v_error_22.get());
}
Ok(U)
}
// HitscanHidClient_open @ 64
fn v_HitscanHidClient_open_20(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

if c.truth(c.get(this,S("disposed"))?){return Ok(c.method(c.global("Promise"),S("reject"),&[c.new_(c.global("Error"),&[S("The Hitscan client is closed.")])?])?);}
let _={let obj=this;let key=S("opening");let old=c.get(obj,key)?;let new={let left=old;if left.nil(){c.method(c.method(this,S("openOnce"),&[])?,S("catch"),&[c.func(v_callback_21,false,Some(this),&[])])?}else{left}};c.set(obj,key,new)?;new};
return Ok(c.get(this,S("opening"))?);
}
Ok(U)
}
// HitscanHidClient_openOnce @ 73
fn v_HitscanHidClient_openOnce_23(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

if c.truth(B(!c.truth(c.get(c.get(this,S("device"))?,S("opened"))?))){let _=c.wait(c.method(c.get(this,S("device"))?,S("open"),&[])?)?;}
if c.truth(c.get(this,S("disposed"))?){return Err(c.new_(c.global("Error"),&[S("The Hitscan client is closed.")])?);}
if c.truth(B(!c.truth(c.get(this,S("listening"))?))){{

let _=c.method(c.get(this,S("device"))?,S("addEventListener"),&[S("inputreport"),c.get(this,S("onInput"))?])?;
let _={let obj=this;let key=S("listening");c.set(obj,key,B(true))?};
}}
}
Ok(U)
}
// callback @ 86
fn v_callback_27(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(U)
}
// HitscanHidClient_run @ 84
fn v_HitscanHidClient_run_24(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_task_25=Cell::new(U);
store(&v_task_25,arg(args,0));
{
let v_operation_26=Cell::new(U);
store(&v_operation_26,c.method(c.get(this,S("queue"))?,S("then"),&[v_task_25.get()])?);
let _={let obj=this;let key=S("queue");c.set(obj,key,c.method(v_operation_26.get(),S("catch"),&[c.func(v_callback_27,false,Some(this),&[])])?)?};
return Ok(v_operation_26.get());
}
Ok(U)
}
// callback @ 93
fn v_callback_35(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_resolve_36=Cell::new(U);
store(&v_resolve_36,arg(args,0));
Ok(c.call(c.global("setTimeout"),U,&[v_resolve_36.get(),D(8.0)])?)
}
// callback @ 98
fn v_callback_42(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_timer_41=caps[0];
let v_reject_39=caps[1];
let v_resolve_38=caps[2];
let v_result_43=Cell::new(U);
store(&v_result_43,arg(args,0));
{

let _=c.call(c.global("clearTimeout"),U,&[c.val(v_timer_41)])?;
let _={let obj=this;let key=S("pending");c.set(obj,key,Null)?};
if c.truth(B(c.is_a(v_result_43.get(),c.global("Error")))){let _=c.call(c.val(v_reject_39),U,&[v_result_43.get()])?;}else{let _=c.call(c.val(v_resolve_38),U,&[v_result_43.get()])?;}
}
Ok(U)
}
// callback @ 106
fn v_callback_44(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_finish_40=caps[0];


Ok(c.call(c.val(v_finish_40),U,&[c.new_(c.global("Error"),&[S("The Hitscan device did not answer.")])?])?)
}
// callback @ 107
fn v_callback_45(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_finish_40=caps[0];
let v_value_46=Cell::new(U);
store(&v_value_46,arg(args,0));
Ok(c.call(c.val(v_finish_40),U,&[v_value_46.get()])?)
}
// callback @ 107
fn v_callback_47(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_finish_40=caps[0];
let v_error_48=Cell::new(U);
store(&v_error_48,arg(args,0));
Ok(c.call(c.val(v_finish_40),U,&[v_error_48.get()])?)
}
// callback @ 97
fn v_callback_37(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_request_29=caps[0];
let v_resolve_38=c.slot(U);
let v_reject_39=c.slot(U);
c.assign(v_resolve_38,arg(args,0));
c.assign(v_reject_39,arg(args,1));
{
let v_finish_40=c.slot(U);
let v_timer_41=c.slot(U);
c.assign(v_finish_40,c.func(v_callback_42,false,Some(this),&[v_timer_41,v_reject_39,v_resolve_38]));
c.assign(v_timer_41,c.call(c.global("setTimeout"),U,&[c.func(v_callback_44,false,Some(this),&[v_finish_40]),c.get(this,S("timeoutMs"))?])?);
let _={let obj=this;let key=S("pending");c.set(obj,key,c.obj(&[(S("request"),c.val(v_request_29)),
(S("resolve"),c.func(v_callback_45,false,Some(this),&[v_finish_40])),
(S("reject"),c.func(v_callback_47,false,Some(this),&[v_finish_40]))]))?};
}
Ok(U)
}
// callback @ 110
fn v_callback_49(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_value_50=Cell::new(U);
store(&v_value_50,arg(args,0));
Ok(c.obj(&[(S("value"),v_value_50.get())]))
}
// callback @ 110
fn v_callback_51(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_error_52=Cell::new(U);
store(&v_error_52,arg(args,0));
Ok(c.obj(&[(S("error"),v_error_52.get())]))
}
// HitscanHidClient_exchangeNow @ 89
fn v_HitscanHidClient_exchangeNow_28(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_request_29=c.slot(U);
c.assign(v_request_29,arg(args,0));
{

let _=c.wait(c.method(this,S("open"),&[])?)?;
{let v_attempt_31=Cell::new(U);store(&v_attempt_31,D(0.0));'v_loop_30: while c.truth(B(c.cmp(v_attempt_31.get(),c.get(this,S("attempts"))?)<0.0)){c.step()?;'v_loop_30_next: {{
let v_reply_32=Cell::new(U);
let v_outcome_33=Cell::new(U);
let v_result_34=Cell::new(U);
if c.truth(v_attempt_31.get()){let _=c.wait(c.new_(c.global("Promise"),&[c.func(v_callback_35,false,Some(this),&[])])?)?;}
if c.truth(c.get(this,S("disposed"))?){return Err(c.new_(c.global("Error"),&[S("The Hitscan client is closed.")])?);}
store(&v_reply_32,c.new_(c.global("Promise"),&[c.func(v_callback_37,false,Some(this),&[v_request_29])])?);
store(&v_outcome_33,c.method(v_reply_32.get(),S("then"),&[c.func(v_callback_49,false,Some(this),&[]),c.func(v_callback_51,false,Some(this),&[])])?);
{let result=match (||->Result<Flow,V>{{

let _=c.wait(c.method(c.get(this,S("device"))?,S("sendReport"),&[c.load("m_hitscan_index",super::m_hitscan_index::init,"HITSCAN_REPORT_ID")?,c.val(v_request_29)])?)?;
}Ok(Flow::Next)})(){Err(caught)=>(||->Result<Flow,V>{let v_error_53=Cell::new(U);store(&v_error_53,caught);{

let _='v_opt_54: {{let recv=c.get(this,S("pending"))?;if recv.nil(){break 'v_opt_54 U;}c.method(recv,S("reject"),&[{if c.truth(B(c.is_a(v_error_53.get(),c.global("Error")))){v_error_53.get()}else{c.new_(c.global("Error"),&[c.call(c.global("String"),U,&[v_error_53.get()])?])?}}])?}};
let _=c.wait(v_outcome_33.get())?;
return Err(v_error_53.get());
}Ok(Flow::Next)})(),other=>other};match result? {Flow::Next=>{},Flow::Return(v)=>{return Ok(v);},Flow::Break=>{break 'v_loop_30;},Flow::Continue=>{break 'v_loop_30_next;}}}
store(&v_result_34,c.wait(v_outcome_33.get())?);
if c.truth(B(c.has(S("value"),v_result_34.get()))){return Ok(c.get(v_result_34.get(),S("value"))?);}
if c.truth({let left=c.get(this,S("disposed"))?;if !c.truth(left){B(c.eq(v_attempt_31.get(),D(c.num(c.get(this,S("attempts"))?)-c.num(D(1.0)))))}else{left}}){return Err(c.get(v_result_34.get(),S("error"))?);}
}}let _={let old=v_attempt_31.get();let new=c.add(old,D(1.0));store(&v_attempt_31,new);old};}}
return Err(c.new_(c.global("Error"),&[S("Hitscan exchange failed.")])?);
}
Ok(U)
}
// callback @ 132
fn v_callback_58(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_request_57=caps[0];


Ok(c.method(this,S("exchangeNow"),&[c.val(v_request_57)])?)
}
// HitscanHidClient_exchange @ 128
fn v_HitscanHidClient_exchange_55(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_payload_56=Cell::new(U);
store(&v_payload_56,arg(args,0));
{
let v_request_57=c.slot(U);
if c.truth({let left=B(!c.eq(c.get(v_payload_56.get(),S("length"))?,c.load("m_hitscan_index",super::m_hitscan_index::init,"HITSCAN_PAYLOAD_LENGTH")?));if !c.truth(left){B(!c.truth(c.call(c.load("m_hitscan_index",super::m_hitscan_index::init,"hitscanChecksumIsValid")?,U,&[v_payload_56.get()])?))}else{left}}){return Err(c.new_(c.global("Error"),&[S("Invalid Hitscan request.")])?);}
c.assign(v_request_57,c.method(c.global("Uint8Array"),S("from"),&[v_payload_56.get()])?);
return Ok(c.method(this,S("run"),&[c.func(v_callback_58,false,Some(this),&[v_request_57])])?);
}
Ok(U)
}
// HitscanHidClient_readNow @ 134
fn v_HitscanHidClient_readNow_59(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_address_60=Cell::new(U);
let v_length_61=Cell::new(U);
store(&v_address_60,arg(args,0));
store(&v_length_61,arg(args,1));
{
let v_packets_62=Cell::new(U);
let v_result_63=Cell::new(U);
let v_offset_64=Cell::new(U);
store(&v_packets_62,c.call(c.load("m_hitscan_index",super::m_hitscan_index::init,"hitscanBuildReadChunks")?,U,&[v_address_60.get(),v_length_61.get()])?);
store(&v_result_63,c.new_(c.global("Uint8Array"),&[v_length_61.get()])?);
store(&v_offset_64,D(0.0));
{'v_loop_65: for elem in c.items(v_packets_62.get())?{c.step()?;let v_request_66=Cell::new(U);store(&v_request_66,elem);'v_loop_65_next: {{
let v_chunkAddress_67=Cell::new(U);
let v_reply_68=Cell::new(U);
let v_chunk_69=Cell::new(U);
store(&v_chunkAddress_67,D((c.int(D((c.int(c.get(v_request_66.get(),D(2.0))?)<<(c.int(D(8.0))&31))as f64))|c.int(c.get(v_request_66.get(),D(3.0))?))as f64));
store(&v_reply_68,c.wait(c.method(this,S("exchangeNow"),&[v_request_66.get()])?)?);
store(&v_chunk_69,c.call(c.load("m_hitscan_index",super::m_hitscan_index::init,"hitscanParseReadResponse")?,U,&[v_reply_68.get(),v_chunkAddress_67.get(),c.get(v_request_66.get(),D(4.0))?])?);
if c.truth(B(!c.truth(v_chunk_69.get()))){return Err(c.new_(c.global("Error"),&[c.concat(&[S("Invalid Hitscan flash reply at "),v_chunkAddress_67.get(),S(".")])])?);}
let _=c.method(v_result_63.get(),S("set"),&[v_chunk_69.get(),v_offset_64.get()])?;
let _={let old=v_offset_64.get();let new=c.add(old,c.get(v_chunk_69.get(),S("length"))?);store(&v_offset_64,new);new};
}}}}
return Ok(v_result_63.get());
}
Ok(U)
}
// callback @ 151
fn v_callback_73(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_address_71=caps[0];
let v_length_72=caps[1];


Ok(c.method(this,S("readNow"),&[c.val(v_address_71),c.val(v_length_72)])?)
}
// HitscanHidClient_readFlash @ 149
fn v_HitscanHidClient_readFlash_70(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_address_71=c.slot(U);
let v_length_72=c.slot(U);
c.assign(v_address_71,arg(args,0));
c.assign(v_length_72,arg(args,1));
{

let _=c.call(c.load("m_hitscan_index",super::m_hitscan_index::init,"hitscanBuildReadChunks")?,U,&[c.val(v_address_71),c.val(v_length_72)])?;
return Ok(c.method(this,S("run"),&[c.func(v_callback_73,false,Some(this),&[v_address_71,v_length_72])])?);
}
Ok(U)
}
// callback @ 157
fn v_callback_80(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_data_76=caps[0];
let v_value_81=Cell::new(U);
let v_index_82=Cell::new(U);
store(&v_value_81,arg(args,0));
store(&v_index_82,arg(args,1));
Ok(B(!c.eq(v_value_81.get(),c.get(c.val(v_data_76),v_index_82.get())?)))
}
// HitscanHidClient_writeNow @ 153
fn v_HitscanHidClient_writeNow_74(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_address_75=Cell::new(U);
let v_data_76=c.slot(U);
store(&v_address_75,arg(args,0));
c.assign(v_data_76,arg(args,1));
{
let v_readback_77=Cell::new(U);
{'v_loop_78: for elem in c.items(c.call(c.load("m_hitscan_index",super::m_hitscan_index::init,"hitscanBuildWriteChunks")?,U,&[v_address_75.get(),c.val(v_data_76)])?)?{c.step()?;let v_request_79=Cell::new(U);store(&v_request_79,elem);'v_loop_78_next: {let _=c.wait(c.method(this,S("exchangeNow"),&[v_request_79.get()])?)?;}}}
store(&v_readback_77,c.wait(c.method(this,S("readNow"),&[v_address_75.get(),c.get(c.val(v_data_76),S("length"))?])?)?);
if c.truth(c.method(v_readback_77.get(),S("some"),&[c.func(v_callback_80,false,Some(this),&[v_data_76])])?){return Err(c.new_(c.global("Error"),&[S("The Hitscan device did not retain the requested bytes.")])?);}
}
Ok(U)
}
// callback @ 164
fn v_callback_87(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_address_84=caps[0];
let v_copy_86=caps[1];


Ok(c.method(this,S("writeNow"),&[c.val(v_address_84),c.val(v_copy_86)])?)
}
// HitscanHidClient_writeFlash @ 161
fn v_HitscanHidClient_writeFlash_83(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_address_84=c.slot(U);
let v_data_85=Cell::new(U);
c.assign(v_address_84,arg(args,0));
store(&v_data_85,arg(args,1));
{
let v_copy_86=c.slot(U);
c.assign(v_copy_86,c.method(c.global("Uint8Array"),S("from"),&[v_data_85.get()])?);
let _=c.call(c.load("m_hitscan_index",super::m_hitscan_index::init,"hitscanBuildWriteChunks")?,U,&[c.val(v_address_84),c.val(v_copy_86)])?;
return Ok(c.method(this,S("run"),&[c.func(v_callback_87,false,Some(this),&[v_address_84,v_copy_86])])?);
}
Ok(U)
}
// callback @ 170
fn v_callback_91(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(U)
}
// HitscanHidClient_close @ 166
fn v_HitscanHidClient_close_88(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

let _={let obj=this;let key=S("disposed");c.set(obj,key,B(true))?};
let _={let obj=this;let key=S("lastStatus");c.set(obj,key,Null)?};
let _='v_opt_89: {{let recv=c.get(this,S("pending"))?;if recv.nil(){break 'v_opt_89 U;}c.method(recv,S("reject"),&[c.new_(c.global("Error"),&[S("The Hitscan client is closed.")])?])?}};
let _=c.wait('v_opt_90: {{let recv=c.get(this,S("opening"))?;if recv.nil(){break 'v_opt_90 U;}c.method(recv,S("catch"),&[c.func(v_callback_91,false,Some(this),&[])])?}})?;
let _={let obj=this;let key=S("opening");c.set(obj,key,Null)?};
let _=c.wait(c.get(this,S("queue"))?)?;
if c.truth(c.get(this,S("listening"))?){let _=c.method(c.get(this,S("device"))?,S("removeEventListener"),&[S("inputreport"),c.get(this,S("onInput"))?])?;}
let _={let obj=this;let key=S("listening");c.set(obj,key,B(false))?};
if c.truth(c.get(c.get(this,S("device"))?,S("opened"))?){let _=c.wait(c.method(c.get(this,S("device"))?,S("close"),&[])?)?;}
}
Ok(U)
}
// HitscanHidClient_startNotifications @ 183
fn v_HitscanHidClient_startNotifications_92(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(B(false));
}
Ok(U)
}
// HitscanHidClient_transport @ 186
fn v_HitscanHidClient_transport_93(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok({let left='v_opt_94: {c.get({let optional=c.method(c.load("m_hitscan_index",super::m_hitscan_index::init,"HITSCAN_PRODUCTS")?,S("get"),&[c.get(c.get(this,S("device"))?,S("productId"))?])?;if optional.nil(){break 'v_opt_94 U;}optional},S("transport"))?};if left.nil(){S("wired")}else{left}});
}
Ok(U)
}
// HitscanHidClient_displayName @ 189
fn v_HitscanHidClient_displayName_95(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok({let left=c.get(c.get(this,S("device"))?,S("productName"))?;if !c.truth(left){S("Hitscan mouse")}else{left}});
}
Ok(U)
}
// HitscanHidClient_deviceBrand @ 192
fn v_HitscanHidClient_deviceBrand_96(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(S("Hitscan"));
}
Ok(U)
}
// HitscanHidClient_isWireless @ 195
fn v_HitscanHidClient_isWireless_97(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(B(!c.eq(c.method(this,S("transport"),&[])?,S("wired"))));
}
Ok(U)
}
// HitscanHidClient_maxDpi @ 198
fn v_HitscanHidClient_maxDpi_98(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.get(c.load("m_drivers_hitscan_hid",super::m_drivers_hitscan_hid::init,"MODEL")?,S("maxDpi"))?);
}
Ok(U)
}
// HitscanHidClient_getDpiOptions @ 202
fn v_HitscanHidClient_getDpiOptions_99(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.list(&{let mut v_v_100=Vec::new();v_v_100.extend(c.items(c.load("m_hitscan_settings",super::m_hitscan_settings::init,"HITSCAN_3395_DPI_VALUES")?)?);v_v_100}));
}
Ok(U)
}
// HitscanHidClient_getSupportedPollingRates @ 205
fn v_HitscanHidClient_getSupportedPollingRates_101(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.list(&{let mut v_v_102=Vec::new();v_v_102.extend(c.items(c.call(c.load("m_hitscan_settings",super::m_hitscan_settings::init,"hitscanPollingRatesFor")?,U,&[c.method(this,S("transport"),&[])?])?)?);v_v_102}));
}
Ok(U)
}
// HitscanHidClient_getDebounceMaxMs @ 208
fn v_HitscanHidClient_getDebounceMaxMs_103(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.load("m_hitscan_settings",super::m_hitscan_settings::init,"HITSCAN_DEBOUNCE_MAX_MS")?);
}
Ok(U)
}
// HitscanHidClient_getSleepOptions @ 211
fn v_HitscanHidClient_getSleepOptions_104(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.list(&{let mut v_v_105=Vec::new();v_v_105.extend(c.items(c.load("m_hitscan_settings",super::m_hitscan_settings::init,"HITSCAN_SLEEP_SECONDS")?)?);v_v_105}));
}
Ok(U)
}
// callback @ 222
fn v_callback_123(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_reply_124=Cell::new(U);
store(&v_reply_124,arg(args,0));
Ok(c.call(c.load("m_hitscan_index",super::m_hitscan_index::init,"hitscanDecodeVersion")?,U,&[v_reply_124.get()])?)
}
// callback @ 222
fn v_callback_125(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(Null)
}
// callback @ 239
fn v_callback_131(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_value_132=Cell::new(U);
store(&v_value_132,arg(args,0));
Ok(c.method(c.method(v_value_132.get(),S("toString"),&[D(16.0)])?,S("padStart"),&[D(2.0),S("0")])?)
}
// callback @ 242
fn v_callback_134(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_config_110=caps[0];
let v_address_135=Cell::new(U);
store(&v_address_135,arg(args,0));
{
let v_value_136=Cell::new(U);
store(&v_value_136,c.method(c.val(v_config_110),S("scalar"),&[v_address_135.get()])?);
return Ok({if c.truth({let left=B(c.eq(v_value_136.get(),D(0.0)));if !c.truth(left){B(c.eq(v_value_136.get(),D(1.0)))}else{left}}){B(c.eq(v_value_136.get(),D(1.0)))}else{Null}});
}
Ok(U)
}
// callback @ 248
fn v_callback_137(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_config_110=caps[0];
let v_buttonMappings_119=caps[1];
let v_fixedButtons_120=caps[2];
let v_name_138=Cell::new(U);
let v_index_139=Cell::new(U);
store(&v_name_138,arg(args,0));
store(&v_index_139,arg(args,1));
{
let v_record_140=Cell::new(U);
let v_action_141=Cell::new(U);
store(&v_record_140,c.method(c.val(v_config_110),S("button"),&[v_index_139.get()])?);
store(&v_action_141,{if c.truth(v_record_140.get()){c.call(c.load("m_hitscan_buttons",super::m_hitscan_buttons::init,"hitscanDecodeButton")?,U,&[v_record_140.get()])?}else{Null}});
let _={let obj=c.val(v_buttonMappings_119);let key=v_name_138.get();c.set(obj,key,{if c.truth(v_action_141.get()){c.call(c.load("m_hitscan_buttons",super::m_hitscan_buttons::init,"hitscanButtonLabel")?,U,&[v_action_141.get()])?}else{S("Unknown")}})?};
if c.truth({let left=B(!c.eq(v_name_138.get(),S("Left")));if c.truth(left){{let left=B(!c.truth(v_action_141.get()));if !c.truth(left){B(!c.truth(c.call(c.load("m_hitscan_buttons",super::m_hitscan_buttons::init,"hitscanButtonActionForLabel")?,U,&[c.get(c.val(v_buttonMappings_119),v_name_138.get())?])?))}else{left}}}else{left}}){let _=c.method(c.val(v_fixedButtons_120),S("push"),&[v_name_138.get()])?;}
}
Ok(U)
}
// callback @ 300
fn v_callback_146(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_label_147=Cell::new(U);
let v_v_148=arg(args,0);store(&v_label_147,c.get(v_v_148,D(0.0))?);
Ok(v_label_147.get())
}
// callback @ 215
fn v_callback_109(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_live_107=caps[0];


{
let v_config_110=c.slot(U);
let v_battery_111=Cell::new(U);
let v_pollingRaw_112=Cell::new(U);
let v_stageCount_113=Cell::new(U);
let v_stageIndex_114=Cell::new(U);
let v_stages_115=Cell::new(U);
let v_colors_116=Cell::new(U);
let v_liftOffCode_117=Cell::new(U);
let v_flag_118=Cell::new(U);
let v_buttonMappings_119=c.slot(U);
let v_fixedButtons_120=c.slot(U);
let v_wireless_121=Cell::new(U);
if c.truth({let left=c.val(v_live_107);if c.truth(left){c.get(this,S("lastStatus"))?}else{left}}){return Ok(c.wait(c.method(this,S("readLiveStatus"),&[c.get(this,S("lastStatus"))?])?)?);}
c.assign(v_config_110,c.new_(c.load("m_hitscan_index",super::m_hitscan_index::init,"HitscanConfig")?,&[c.wait(c.method(this,S("readNow"),&[D(0.0),c.load("m_hitscan_index",super::m_hitscan_index::init,"HITSCAN_CONFIG_LENGTH")?])?)?])?);
store(&v_battery_111,c.wait(c.method(this,S("readBattery"),&[])?)?);
if c.truth(B(c.eq(c.get(this,S("firmware"))?,Null))){{
let v_version_122=Cell::new(U);
store(&v_version_122,c.wait(c.method(c.method(this,S("exchangeNow"),&[c.call(c.load("m_hitscan_index",super::m_hitscan_index::init,"hitscanBuildCommand")?,U,&[c.get(c.load("m_hitscan_index",super::m_hitscan_index::init,"HITSCAN_COMMAND")?,S("firmware"))?])?])?,S("then"),&[c.func(v_callback_123,false,Some(this),&[]),c.func(v_callback_125,false,Some(this),&[])])?)?);
let _={let obj=this;let key=S("firmware");c.set(obj,key,{if c.truth(B(c.eq(v_version_122.get(),Null))){S("Firmware unavailable")}else{c.concat(&[S("Mouse "),c.call(c.load("m_hitscan_index",super::m_hitscan_index::init,"hitscanFormatVersion")?,U,&[v_version_122.get()])?,S("")])}})?};
}}
store(&v_pollingRaw_112,c.method(c.val(v_config_110),S("scalar"),&[c.get(c.load("m_hitscan_settings",super::m_hitscan_settings::init,"HITSCAN_SETTING_ADDRESS")?,S("pollingRate"))?])?);
store(&v_stageCount_113,c.method(c.global("Math"),S("min"),&[c.method(c.global("Math"),S("max"),&[{let left=c.method(c.val(v_config_110),S("scalar"),&[c.get(c.load("m_hitscan_settings",super::m_hitscan_settings::init,"HITSCAN_SETTING_ADDRESS")?,S("dpiStageCount"))?])?;if left.nil(){D(1.0)}else{left}},D(1.0)])?,c.get(c.load("m_drivers_hitscan_hid",super::m_drivers_hitscan_hid::init,"MODEL")?,S("maxDpiStages"))?])?);
store(&v_stageIndex_114,c.method(c.global("Math"),S("min"),&[{let left=c.method(c.val(v_config_110),S("scalar"),&[c.get(c.load("m_hitscan_settings",super::m_hitscan_settings::init,"HITSCAN_SETTING_ADDRESS")?,S("activeDpiStage"))?])?;if left.nil(){D(0.0)}else{left}},D(c.num(v_stageCount_113.get())-c.num(D(1.0)))])?);
store(&v_stages_115,c.list(&[]));
store(&v_colors_116,c.list(&[]));
{let v_stage_127=Cell::new(U);store(&v_stage_127,D(0.0));'v_loop_126: while c.truth(B(c.cmp(v_stage_127.get(),v_stageCount_113.get())<0.0)){c.step()?;'v_loop_126_next: {{
let v_record_128=Cell::new(U);
let v_dpi_129=Cell::new(U);
let v_color_130=Cell::new(U);
store(&v_record_128,c.method(c.val(v_config_110),S("dpiStage"),&[v_stage_127.get()])?);
store(&v_dpi_129,{if c.truth(v_record_128.get()){c.call(c.load("m_hitscan_settings",super::m_hitscan_settings::init,"hitscanDecode3395Dpi")?,U,&[v_record_128.get()])?}else{Null}});
if c.truth(B(c.eq(v_dpi_129.get(),Null))){return Err(c.new_(c.global("Error"),&[c.concat(&[S("The mouse returned an unrecognized DPI stage "),c.add(v_stage_127.get(),D(1.0)),S(".")])])?);}
let _=c.method(v_stages_115.get(),S("push"),&[v_dpi_129.get()])?;
store(&v_color_130,c.method(c.val(v_config_110),S("dpiColor"),&[v_stage_127.get()])?);
let _=c.method(v_colors_116.get(),S("push"),&[{if c.truth(v_color_130.get()){c.concat(&[S("#"),c.method(c.method(c.list(&{let mut v_v_133=Vec::new();v_v_133.extend(c.items(v_color_130.get())?);v_v_133}),S("map"),&[c.func(v_callback_131,false,Some(this),&[])])?,S("join"),&[S("")])?,S("")])}else{S("#ffffff")}}])?;
}}let _={let old=v_stage_127.get();let new=c.add(old,D(1.0));store(&v_stage_127,new);old};}}
store(&v_liftOffCode_117,c.call(c.load("m_hitscan_settings",super::m_hitscan_settings::init,"hitscanDecodeLiftOff")?,U,&[{let left=c.method(c.val(v_config_110),S("scalar"),&[c.get(c.load("m_hitscan_settings",super::m_hitscan_settings::init,"HITSCAN_SETTING_ADDRESS")?,S("liftOffDistance"))?])?;if left.nil(){D(0.0)}else{left}}])?);
store(&v_flag_118,c.func(v_callback_134,false,Some(this),&[v_config_110]));
c.assign(v_buttonMappings_119,c.obj(&[]));
c.assign(v_fixedButtons_120,c.list(&[S("Left")]));
let _=c.method(c.load("m_hitscan_buttons",super::m_hitscan_buttons::init,"HITSCAN_BUTTON_NAMES")?,S("forEach"),&[c.func(v_callback_137,false,Some(this),&[v_config_110,v_buttonMappings_119,v_fixedButtons_120])])?;
store(&v_wireless_121,c.method(this,S("isWireless"),&[])?);
return Ok({let obj=this;let key=S("lastStatus");c.set(obj,key,c.obj(&[(S("brand"),c.method(this,S("deviceBrand"),&[])?),
(S("name"),c.method(this,S("displayName"),&[])?),
(S("ui"),{let v_obj_142=c.obj(&[]);c.set(v_obj_142,S("family"),S("hitscan"))?;
c.set(v_obj_142,S("hideUnsupportedPollingRates"),B(true))?;
c.set(v_obj_142,S("hideSignalCard"),B(true))?;
c.set(v_obj_142,S("showAdvancedSection"),B(true))?;
c.copy(v_obj_142,{if c.truth(v_wireless_121.get()){c.obj(&[(S("forceShowBattery"),B(true))])}else{c.obj(&[])}})?;
c.copy(v_obj_142,{if c.truth('v_opt_143: {c.get({let optional=c.method(c.load("m_hitscan_index",super::m_hitscan_index::init,"HITSCAN_PRODUCTS")?,S("get"),&[c.get(c.get(this,S("device"))?,S("productId"))?])?;if optional.nil(){break 'v_opt_143 U;}optional},S("verified"))?}){c.obj(&[])}else{c.obj(&[(S("statusNote"),S("Hitscan support was recovered from the vendor utility and has not been tested on hardware yet."))])}})?;
c.set(v_obj_142,S("dpiStageEditor"),c.obj(&[(S("maxStages"),c.get(c.load("m_drivers_hitscan_hid",super::m_drivers_hitscan_hid::init,"MODEL")?,S("maxDpiStages"))?),
(S("countEditable"),B(true)),
(S("minDpi"),c.get(c.load("m_drivers_hitscan_hid",super::m_drivers_hitscan_hid::init,"MODEL")?,S("minDpi"))?),
(S("maxDpi"),c.get(c.load("m_drivers_hitscan_hid",super::m_drivers_hitscan_hid::init,"MODEL")?,S("maxDpi"))?),
(S("stepDpi"),c.get(c.load("m_drivers_hitscan_hid",super::m_drivers_hitscan_hid::init,"MODEL")?,S("dpiStep"))?)]))?;v_obj_142}),
(S("batteryPercent"),{let left='v_opt_144: {c.get({let optional=v_battery_111.get();if optional.nil(){break 'v_opt_144 U;}optional},S("percent"))?};if left.nil(){Null}else{left}}),
(S("batteryVoltageMv"),{let left='v_opt_145: {c.get({let optional=v_battery_111.get();if optional.nil(){break 'v_opt_145 U;}optional},S("millivolts"))?};if left.nil(){Null}else{left}}),
(S("batteryState"),{if c.truth(v_battery_111.get()){{if c.truth(c.get(v_battery_111.get(),S("charging"))?){S("Charging")}else{S("Discharging")}}}else{S("Unknown")}}),
(S("dpi"),c.get(v_stages_115.get(),v_stageIndex_114.get())?),
(S("dpiStages"),v_stages_115.get()),
(S("dpiStageColors"),v_colors_116.get()),
(S("activeDpiStage"),v_stageIndex_114.get()),
(S("pollingRateHz"),{let left={if c.truth(B(c.eq(v_pollingRaw_112.get(),Null))){Null}else{c.call(c.load("m_hitscan_settings",super::m_hitscan_settings::init,"hitscanDecodePollingRate")?,U,&[v_pollingRaw_112.get()])?}};if left.nil(){c.get(c.method(this,S("getSupportedPollingRates"),&[])?,D(3.0))?}else{left}}),
(S("supportedPollingRates"),c.method(this,S("getSupportedPollingRates"),&[])?),
(S("activeProfile"),Null),
(S("connectionType"),{if c.truth(v_wireless_121.get()){S("Wireless")}else{S("Wired")}}),
(S("connectionDetail"),{if c.truth(v_wireless_121.get()){{if c.truth(B(c.eq(c.method(this,S("transport"),&[])?,S("8k-receiver")))){S("8K receiver")}else{S("2.4 GHz receiver")}}}else{S("Wired USB")}}),
(S("debounceMs"),c.method(c.val(v_config_110),S("scalar"),&[c.get(c.load("m_hitscan_settings",super::m_hitscan_settings::init,"HITSCAN_SETTING_ADDRESS")?,S("debounce"))?])?),
(S("liftOffDistance"),{if c.truth(B(c.eq(v_liftOffCode_117.get(),Null))){Null}else{c.get(c.load("m_drivers_hitscan_hid",super::m_drivers_hitscan_hid::init,"LIFT_OFF_STOPS")?,v_liftOffCode_117.get())?}}),
(S("supportedLiftOffDistances"),c.list(&[S("Low"),S("High")])),
(S("liftOffScale"),{if c.truth(B(c.eq(v_liftOffCode_117.get(),Null))){Null}else{c.method(this,S("liftOffScale"),&[v_liftOffCode_117.get()])?}}),
(S("motionSync"),c.call(v_flag_118.get(),U,&[c.get(c.load("m_hitscan_settings",super::m_hitscan_settings::init,"HITSCAN_SETTING_ADDRESS")?,S("motionSync"))?])?),
(S("angleSnapping"),c.call(v_flag_118.get(),U,&[c.get(c.load("m_hitscan_settings",super::m_hitscan_settings::init,"HITSCAN_SETTING_ADDRESS")?,S("angleSnapping"))?])?),
(S("rippleControl"),c.call(v_flag_118.get(),U,&[c.get(c.load("m_hitscan_settings",super::m_hitscan_settings::init,"HITSCAN_SETTING_ADDRESS")?,S("rippleControl"))?])?),
(S("sleepTimeout"),{if c.truth(B(c.eq(c.call(v_flag_118.get(),U,&[c.get(c.load("m_hitscan_settings",super::m_hitscan_settings::init,"HITSCAN_SETTING_ADDRESS")?,S("autoSleep"))?])?,B(true)))){{let left=D(c.num({let left=c.method(c.val(v_config_110),S("scalar"),&[c.get(c.load("m_hitscan_settings",super::m_hitscan_settings::init,"HITSCAN_SETTING_ADDRESS")?,S("sleepSelection"))?])?;if left.nil(){D(0.0)}else{left}})*c.num(c.load("m_hitscan_settings",super::m_hitscan_settings::init,"HITSCAN_SLEEP_UNIT_SECONDS")?));if !c.truth(left){Null}else{left}}}else{Null}}),
(S("buttonMappings"),c.val(v_buttonMappings_119)),
(S("fixedButtons"),c.val(v_fixedButtons_120)),
(S("buttonOptions"),c.method(c.load("m_hitscan_buttons",super::m_hitscan_buttons::init,"HITSCAN_BUTTON_OPTIONS")?,S("map"),&[c.func(v_callback_146,false,Some(this),&[])])?),
(S("firmware"),c.list(&[c.get(this,S("firmware"))?]))]))?});
}
Ok(U)
}
// HitscanHidClient_readStatus @ 214
fn v_HitscanHidClient_readStatus_106(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_live_107=c.slot(U);
let v_v_108=arg(args,0);c.assign(v_live_107,if v_v_108.undef(){B(false)}else{v_v_108});
{

return Ok(c.method(this,S("run"),&[c.func(v_callback_109,true,Some(this),&[v_live_107])])?);
}
Ok(U)
}
// HitscanHidClient_readLiveStatus @ 305
fn v_HitscanHidClient_readLiveStatus_149(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_previous_150=Cell::new(U);
store(&v_previous_150,arg(args,0));
{
let v_battery_151=Cell::new(U);
let v_head_152=Cell::new(U);
let v_stages_153=Cell::new(U);
let v_stageIndex_154=Cell::new(U);
let v_pollingRaw_155=Cell::new(U);
let v_dpi_156=Cell::new(U);
store(&v_battery_151,c.wait(c.method(this,S("readBattery"),&[])?)?);
store(&v_head_152,c.wait(c.method(this,S("readHead"),&[])?)?);
store(&v_stages_153,{let left=c.get(v_previous_150.get(),S("dpiStages"))?;if left.nil(){c.list(&[])}else{left}});
store(&v_stageIndex_154,c.method(v_head_152.get(),S("scalar"),&[c.get(c.load("m_hitscan_settings",super::m_hitscan_settings::init,"HITSCAN_SETTING_ADDRESS")?,S("activeDpiStage"))?])?);
store(&v_pollingRaw_155,c.method(v_head_152.get(),S("scalar"),&[c.get(c.load("m_hitscan_settings",super::m_hitscan_settings::init,"HITSCAN_SETTING_ADDRESS")?,S("pollingRate"))?])?);
store(&v_dpi_156,{if c.truth(B(c.eq(v_stageIndex_154.get(),Null))){U}else{c.get(v_stages_153.get(),v_stageIndex_154.get())?}});
return Ok({let obj=this;let key=S("lastStatus");c.set(obj,key,{let v_obj_157=c.obj(&[]);c.copy(v_obj_157,v_previous_150.get())?;
c.set(v_obj_157,S("batteryPercent"),{let left='v_opt_158: {c.get({let optional=v_battery_151.get();if optional.nil(){break 'v_opt_158 U;}optional},S("percent"))?};if left.nil(){Null}else{left}})?;
c.set(v_obj_157,S("batteryVoltageMv"),{let left='v_opt_159: {c.get({let optional=v_battery_151.get();if optional.nil(){break 'v_opt_159 U;}optional},S("millivolts"))?};if left.nil(){Null}else{left}})?;
c.set(v_obj_157,S("batteryState"),{if c.truth(v_battery_151.get()){{if c.truth(c.get(v_battery_151.get(),S("charging"))?){S("Charging")}else{S("Discharging")}}}else{S("Unknown")}})?;
c.set(v_obj_157,S("pollingRateHz"),{let left={if c.truth(B(c.eq(v_pollingRaw_155.get(),Null))){Null}else{c.call(c.load("m_hitscan_settings",super::m_hitscan_settings::init,"hitscanDecodePollingRate")?,U,&[v_pollingRaw_155.get()])?}};if left.nil(){c.get(v_previous_150.get(),S("pollingRateHz"))?}else{left}})?;
c.copy(v_obj_157,{if c.truth(B(c.eq(v_dpi_156.get(),U))){c.obj(&[])}else{c.obj(&[(S("activeDpiStage"),v_stageIndex_154.get()),
(S("dpi"),v_dpi_156.get())])}})?;v_obj_157})?});
}
Ok(U)
}
// HitscanHidClient_readHead @ 323
fn v_HitscanHidClient_readHead_160(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_padded_161=Cell::new(U);
store(&v_padded_161,c.new_(c.global("Uint8Array"),&[c.load("m_hitscan_index",super::m_hitscan_index::init,"HITSCAN_CONFIG_LENGTH")?])?);
let _=c.method(v_padded_161.get(),S("set"),&[c.wait(c.method(this,S("readNow"),&[D(0.0),c.add(c.get(c.load("m_hitscan_settings",super::m_hitscan_settings::init,"HITSCAN_SETTING_ADDRESS")?,S("activeDpiStage"))?,D(2.0))])?)?])?;
return Ok(c.new_(c.load("m_hitscan_index",super::m_hitscan_index::init,"HitscanConfig")?,&[v_padded_161.get()])?);
}
Ok(U)
}
// HitscanHidClient_readActiveStage @ 329
fn v_HitscanHidClient_readActiveStage_162(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_stage_163=Cell::new(U);
store(&v_stage_163,c.method(c.wait(c.method(this,S("readHead"),&[])?)?,S("scalar"),&[c.get(c.load("m_hitscan_settings",super::m_hitscan_settings::init,"HITSCAN_SETTING_ADDRESS")?,S("activeDpiStage"))?])?);
if c.truth(B(c.eq(v_stage_163.get(),Null))){return Err(c.new_(c.global("Error"),&[S("The mouse returned a corrupt active DPI stage.")])?);}
return Ok(v_stage_163.get());
}
Ok(U)
}
// callback @ 345
fn v_callback_166(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_reply_167=Cell::new(U);
store(&v_reply_167,arg(args,0));
Ok(c.call(c.load("m_hitscan_index",super::m_hitscan_index::init,"hitscanDecodeBattery")?,U,&[v_reply_167.get()])?)
}
// callback @ 345
fn v_callback_168(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_wired_165=caps[0];


{

if c.truth(c.val(v_wired_165)){let _={let obj=this;let key=S("wiredBattery");c.set(obj,key,B(false))?};}
return Ok(Null);
}
Ok(U)
}
// HitscanHidClient_readBattery @ 340
fn v_HitscanHidClient_readBattery_164(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_wired_165=c.slot(U);
c.assign(v_wired_165,B(!c.truth(c.method(this,S("isWireless"),&[])?)));
if c.truth({let left=c.val(v_wired_165);if c.truth(left){B(!c.truth(c.get(this,S("wiredBattery"))?))}else{left}}){return Ok(Null);}
return Ok(c.wait(c.method(c.method(this,S("exchangeNow"),&[c.call(c.load("m_hitscan_index",super::m_hitscan_index::init,"hitscanBuildCommand")?,U,&[c.get(c.load("m_hitscan_index",super::m_hitscan_index::init,"HITSCAN_COMMAND")?,S("battery"))?])?])?,S("then"),&[c.func(v_callback_166,false,Some(this),&[]),c.func(v_callback_168,false,Some(this),&[v_wired_165])])?)?);
}
Ok(U)
}
// HitscanHidClient_liftOffScale @ 351
fn v_HitscanHidClient_liftOffScale_169(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_code_170=Cell::new(U);
store(&v_code_170,arg(args,0));
{

return Ok(c.obj(&[(S("value"),v_code_170.get()),
(S("min"),D(1.0)),
(S("max"),D(2.0)),
(S("millimetres"),c.get(c.load("m_hitscan_settings",super::m_hitscan_settings::init,"HITSCAN_LIFT_OFF_MILLIMETRES")?,D(c.num(v_code_170.get())-c.num(D(1.0))))?),
(S("minMillimetres"),c.get(c.load("m_hitscan_settings",super::m_hitscan_settings::init,"HITSCAN_LIFT_OFF_MILLIMETRES")?,D(0.0))?),
(S("maxMillimetres"),c.get(c.load("m_hitscan_settings",super::m_hitscan_settings::init,"HITSCAN_LIFT_OFF_MILLIMETRES")?,D(1.0))?),
(S("millimetresByCode"),c.list(&{let mut v_v_171=Vec::new();v_v_171.extend(c.items(c.load("m_hitscan_settings",super::m_hitscan_settings::init,"HITSCAN_LIFT_OFF_MILLIMETRES")?)?);v_v_171}))]));
}
Ok(U)
}
// HitscanHidClient_patch @ 359
fn v_HitscanHidClient_patch_172(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_changes_173=Cell::new(U);
store(&v_changes_173,arg(args,0));
{

if c.truth(c.get(this,S("lastStatus"))?){let _={let obj=this;let key=S("lastStatus");c.set(obj,key,{let v_obj_174=c.obj(&[]);c.copy(v_obj_174,c.get(this,S("lastStatus"))?)?;
c.copy(v_obj_174,v_changes_173.get())?;v_obj_174})?};}
}
Ok(U)
}
// HitscanHidClient_writeScalar @ 364
fn v_HitscanHidClient_writeScalar_175(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_address_176=Cell::new(U);
let v_value_177=Cell::new(U);
store(&v_address_176,arg(args,0));
store(&v_value_177,arg(args,1));
{

let _=c.wait(c.method(this,S("writeNow"),&[v_address_176.get(),c.call(c.load("m_hitscan_index",super::m_hitscan_index::init,"hitscanEncodeScalar")?,U,&[v_value_177.get()])?])?)?;
}
Ok(U)
}
// callback @ 368
fn v_callback_180(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_seconds_179=caps[0];


{

if c.truth(B(!c.truth(c.method(c.load("m_hitscan_settings",super::m_hitscan_settings::init,"HITSCAN_SLEEP_SECONDS")?,S("includes"),&[c.val(v_seconds_179)])?))){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("Auto sleep must be one of "),c.method(c.load("m_hitscan_settings",super::m_hitscan_settings::init,"HITSCAN_SLEEP_SECONDS")?,S("join"),&[S(", ")])?,S(" seconds.")])])?);
}}
let _=c.wait(c.method(this,S("writeScalar"),&[c.get(c.load("m_hitscan_settings",super::m_hitscan_settings::init,"HITSCAN_SETTING_ADDRESS")?,S("sleepSelection"))?,D(c.num(c.val(v_seconds_179))/c.num(c.load("m_hitscan_settings",super::m_hitscan_settings::init,"HITSCAN_SLEEP_UNIT_SECONDS")?))])?)?;
if c.truth(B(!c.eq('v_opt_181: {c.get({let optional=c.get(this,S("lastStatus"))?;if optional.nil(){break 'v_opt_181 U;}optional},S("sleepTimeout"))?},Null))){let _=c.method(this,S("patch"),&[c.obj(&[(S("sleepTimeout"),c.val(v_seconds_179))])])?;}
return Ok(c.val(v_seconds_179));
}
Ok(U)
}
// HitscanHidClient_setSleepTimeout @ 367
fn v_HitscanHidClient_setSleepTimeout_178(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_seconds_179=c.slot(U);
c.assign(v_seconds_179,arg(args,0));
{

return Ok(c.method(this,S("run"),&[c.func(v_callback_180,true,Some(this),&[v_seconds_179])])?);
}
Ok(U)
}
// callback @ 379
fn v_callback_184(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_pollingRateHz_183=caps[0];


{

if c.truth(B(!c.truth(c.method(c.method(this,S("getSupportedPollingRates"),&[])?,S("includes"),&[c.val(v_pollingRateHz_183)])?))){return Err(c.new_(c.global("Error"),&[c.concat(&[S("This mouse does not support "),c.val(v_pollingRateHz_183),S(" Hz.")])])?);}
let _=c.wait(c.method(this,S("writeScalar"),&[c.get(c.load("m_hitscan_settings",super::m_hitscan_settings::init,"HITSCAN_SETTING_ADDRESS")?,S("pollingRate"))?,c.call(c.load("m_hitscan_settings",super::m_hitscan_settings::init,"hitscanEncodePollingRate")?,U,&[c.val(v_pollingRateHz_183)])?])?)?;
let _=c.method(this,S("patch"),&[c.obj(&[(S("pollingRateHz"),c.val(v_pollingRateHz_183))])])?;
return Ok(c.val(v_pollingRateHz_183));
}
Ok(U)
}
// HitscanHidClient_setPollingRate @ 378
fn v_HitscanHidClient_setPollingRate_182(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_pollingRateHz_183=c.slot(U);
c.assign(v_pollingRateHz_183,arg(args,0));
{

return Ok(c.method(this,S("run"),&[c.func(v_callback_184,true,Some(this),&[v_pollingRateHz_183])])?);
}
Ok(U)
}
// callback @ 388
fn v_callback_187(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_dpi_186=caps[0];


{
let v_stage_188=Cell::new(U);
store(&v_stage_188,c.wait(c.method(this,S("readActiveStage"),&[])?)?);
let _=c.method(this,S("patch"),&[c.obj(&[(S("activeDpiStage"),v_stage_188.get())])])?;
return Ok(c.wait(c.method(this,S("writeStage"),&[v_stage_188.get(),c.val(v_dpi_186)])?)?);
}
Ok(U)
}
// HitscanHidClient_setDpi @ 387
fn v_HitscanHidClient_setDpi_185(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_dpi_186=c.slot(U);
c.assign(v_dpi_186,arg(args,0));
{

return Ok(c.method(this,S("run"),&[c.func(v_callback_187,true,Some(this),&[v_dpi_186])])?);
}
Ok(U)
}
// callback @ 397
fn v_callback_192(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_stage_190=caps[0];
let v_dpi_191=caps[1];


Ok(c.method(this,S("writeStage"),&[c.val(v_stage_190),c.val(v_dpi_191)])?)
}
// HitscanHidClient_setDpiStageValue @ 396
fn v_HitscanHidClient_setDpiStageValue_189(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_stage_190=c.slot(U);
let v_dpi_191=c.slot(U);
c.assign(v_stage_190,arg(args,0));
c.assign(v_dpi_191,arg(args,1));
{

return Ok(c.method(this,S("run"),&[c.func(v_callback_192,false,Some(this),&[v_stage_190,v_dpi_191])])?);
}
Ok(U)
}
// HitscanHidClient_writeStage @ 399
fn v_HitscanHidClient_writeStage_193(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_stage_194=Cell::new(U);
let v_dpi_195=Cell::new(U);
store(&v_stage_194,arg(args,0));
store(&v_dpi_195,arg(args,1));
{
let v_record_196=Cell::new(U);
let v_effectiveDpi_197=Cell::new(U);
let v_stages_198=Cell::new(U);
if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_stage_194.get()])?));if !c.truth(left){B(c.cmp(v_stage_194.get(),D(0.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_stage_194.get(),c.get(c.load("m_drivers_hitscan_hid",super::m_drivers_hitscan_hid::init,"MODEL")?,S("maxDpiStages"))?)>=0.0)}else{left}}){return Err(c.new_(c.global("Error"),&[c.concat(&[S("This mouse has no DPI stage "),c.add(v_stage_194.get(),D(1.0)),S(".")])])?);}
if c.truth(B(!c.truth(c.method(c.load("m_hitscan_settings",super::m_hitscan_settings::init,"HITSCAN_3395_DPI_VALUES")?,S("includes"),&[v_dpi_195.get()])?))){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("DPI must be "),c.get(c.load("m_drivers_hitscan_hid",super::m_drivers_hitscan_hid::init,"MODEL")?,S("minDpi"))?,S("–4,050 in 50-DPI steps or 4,100–"),c.method(c.get(c.load("m_drivers_hitscan_hid",super::m_drivers_hitscan_hid::init,"MODEL")?,S("maxDpi"))?,S("toLocaleString"),&[S("en-US")])?,S(" in 100-DPI steps.")])])?);
}}
let v_v_199=c.call(c.load("m_hitscan_settings",super::m_hitscan_settings::init,"hitscanEncode3395Dpi")?,U,&[v_dpi_195.get()])?;store(&v_record_196,c.get(v_v_199,S("record"))?);store(&v_effectiveDpi_197,c.get(v_v_199,S("effectiveDpi"))?);
let _=c.wait(c.method(this,S("writeNow"),&[c.add(c.get(c.load("m_hitscan_index",super::m_hitscan_index::init,"HITSCAN_ADDRESS")?,S("dpiStages"))?,D(c.num(v_stage_194.get())*c.num(c.load("m_drivers_hitscan_hid",super::m_drivers_hitscan_hid::init,"STAGE_STRIDE")?))),v_record_196.get()])?)?;
store(&v_stages_198,'v_opt_200: {{let recv=c.get({let optional=c.get(this,S("lastStatus"))?;if optional.nil(){break 'v_opt_200 U;}optional},S("dpiStages"))?;if recv.nil(){break 'v_opt_200 U;}c.method(recv,S("slice"),&[])?}});
if c.truth({let left=v_stages_198.get();if c.truth(left){B(c.cmp(v_stage_194.get(),c.get(v_stages_198.get(),S("length"))?)<0.0)}else{left}}){let _={let obj=v_stages_198.get();let key=v_stage_194.get();c.set(obj,key,v_effectiveDpi_197.get())?};}
let _=c.method(this,S("patch"),&[{let v_obj_201=c.obj(&[]);c.copy(v_obj_201,{if c.truth(v_stages_198.get()){c.obj(&[(S("dpiStages"),v_stages_198.get())])}else{c.obj(&[])}})?;
c.copy(v_obj_201,{if c.truth(B(c.eq('v_opt_202: {c.get({let optional=c.get(this,S("lastStatus"))?;if optional.nil(){break 'v_opt_202 U;}optional},S("activeDpiStage"))?},v_stage_194.get()))){c.obj(&[(S("dpi"),v_effectiveDpi_197.get())])}else{c.obj(&[])}})?;v_obj_201}])?;
return Ok(v_effectiveDpi_197.get());
}
Ok(U)
}
// callback @ 417
fn v_callback_205(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_stage_204=caps[0];


{
let v_count_206=Cell::new(U);
let v_dpi_207=Cell::new(U);
store(&v_count_206,{let left={let left='v_opt_208: {c.get({let optional=c.get({let optional=c.get(this,S("lastStatus"))?;if optional.nil(){break 'v_opt_208 U;}optional},S("dpiStages"))?;if optional.nil(){break 'v_opt_208 U;}optional},S("length"))?};if left.nil(){c.method(c.wait(c.method(this,S("readHead"),&[])?)?,S("scalar"),&[c.get(c.load("m_hitscan_settings",super::m_hitscan_settings::init,"HITSCAN_SETTING_ADDRESS")?,S("dpiStageCount"))?])?}else{left}};if left.nil(){D(1.0)}else{left}});
if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[c.val(v_stage_204)])?));if !c.truth(left){B(c.cmp(c.val(v_stage_204),D(0.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(c.val(v_stage_204),v_count_206.get())>=0.0)}else{left}}){return Err(c.new_(c.global("Error"),&[c.concat(&[S("This mouse has no DPI stage "),c.add(c.val(v_stage_204),D(1.0)),S(".")])])?);}
let _=c.wait(c.method(this,S("writeScalar"),&[c.get(c.load("m_hitscan_settings",super::m_hitscan_settings::init,"HITSCAN_SETTING_ADDRESS")?,S("activeDpiStage"))?,c.val(v_stage_204)])?)?;
store(&v_dpi_207,'v_opt_209: {c.get({let optional=c.get({let optional=c.get(this,S("lastStatus"))?;if optional.nil(){break 'v_opt_209 U;}optional},S("dpiStages"))?;if optional.nil(){break 'v_opt_209 U;}optional},c.val(v_stage_204))?});
let _=c.method(this,S("patch"),&[{let v_obj_210=c.obj(&[]);c.set(v_obj_210,S("activeDpiStage"),c.val(v_stage_204))?;
c.copy(v_obj_210,{if c.truth(B(c.eq(v_dpi_207.get(),U))){c.obj(&[])}else{c.obj(&[(S("dpi"),v_dpi_207.get())])}})?;v_obj_210}])?;
return Ok(c.val(v_stage_204));
}
Ok(U)
}
// HitscanHidClient_setActiveDpiStage @ 416
fn v_HitscanHidClient_setActiveDpiStage_203(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_stage_204=c.slot(U);
c.assign(v_stage_204,arg(args,0));
{

return Ok(c.method(this,S("run"),&[c.func(v_callback_205,true,Some(this),&[v_stage_204])])?);
}
Ok(U)
}
// callback @ 429
fn v_callback_213(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_count_212=caps[0];


{
let v_active_214=Cell::new(U);
if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[c.val(v_count_212)])?));if !c.truth(left){B(c.cmp(c.val(v_count_212),D(1.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(c.val(v_count_212),c.get(c.load("m_drivers_hitscan_hid",super::m_drivers_hitscan_hid::init,"MODEL")?,S("maxDpiStages"))?)>0.0)}else{left}}){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("This mouse supports between 1 and "),c.get(c.load("m_drivers_hitscan_hid",super::m_drivers_hitscan_hid::init,"MODEL")?,S("maxDpiStages"))?,S(" DPI stages.")])])?);
}}
store(&v_active_214,c.wait(c.method(this,S("readActiveStage"),&[])?)?);
let _={let obj=this;let key=S("lastStatus");c.set(obj,key,Null)?};
if c.truth(B(c.cmp(v_active_214.get(),c.val(v_count_212))>=0.0)){let _=c.wait(c.method(this,S("writeScalar"),&[c.get(c.load("m_hitscan_settings",super::m_hitscan_settings::init,"HITSCAN_SETTING_ADDRESS")?,S("activeDpiStage"))?,D(c.num(c.val(v_count_212))-c.num(D(1.0)))])?)?;}
let _=c.wait(c.method(this,S("writeScalar"),&[c.get(c.load("m_hitscan_settings",super::m_hitscan_settings::init,"HITSCAN_SETTING_ADDRESS")?,S("dpiStageCount"))?,c.val(v_count_212)])?)?;
return Ok(c.val(v_count_212));
}
Ok(U)
}
// HitscanHidClient_setDpiStageCount @ 428
fn v_HitscanHidClient_setDpiStageCount_211(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_count_212=c.slot(U);
c.assign(v_count_212,arg(args,0));
{

return Ok(c.method(this,S("run"),&[c.func(v_callback_213,true,Some(this),&[v_count_212])])?);
}
Ok(U)
}
// callback @ 451
fn v_callback_223(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_hex_220=caps[0];
let v_offset_224=Cell::new(U);
store(&v_offset_224,arg(args,0));
Ok(c.method(c.global("Number"),S("parseInt"),&[c.method(c.val(v_hex_220),S("slice"),&[v_offset_224.get(),c.add(v_offset_224.get(),D(2.0))])?,D(16.0)])?)
}
// callback @ 444
fn v_callback_218(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_stage_216=caps[0];
let v_color_217=caps[1];


{
let v_match_219=Cell::new(U);
let v_hex_220=c.slot(U);
let v_rgb_221=Cell::new(U);
let v_colors_222=Cell::new(U);
if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[c.val(v_stage_216)])?));if !c.truth(left){B(c.cmp(c.val(v_stage_216),D(0.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(c.val(v_stage_216),c.get(c.load("m_drivers_hitscan_hid",super::m_drivers_hitscan_hid::init,"MODEL")?,S("maxDpiStages"))?)>=0.0)}else{left}}){return Err(c.new_(c.global("Error"),&[c.concat(&[S("This mouse has no DPI stage "),c.add(c.val(v_stage_216),D(1.0)),S(".")])])?);}
store(&v_match_219,c.method(c.pattern("^#?([0-9a-f]{6})$","i"),S("exec"),&[c.method(c.val(v_color_217),S("trim"),&[])?])?);
if c.truth(B(!c.truth(v_match_219.get()))){return Err(c.new_(c.global("Error"),&[c.concat(&[S(""),c.val(v_color_217),S(" is not a #rrggbb colour.")])])?);}
c.assign(v_hex_220,c.method(c.get(v_match_219.get(),D(1.0))?,S("toLowerCase"),&[])?);
store(&v_rgb_221,c.method(c.list(&[D(0.0),D(2.0),D(4.0)]),S("map"),&[c.func(v_callback_223,false,Some(this),&[v_hex_220])])?);
let _=c.wait(c.method(this,S("writeNow"),&[c.add(c.get(c.load("m_hitscan_index",super::m_hitscan_index::init,"HITSCAN_ADDRESS")?,S("dpiColors"))?,D(c.num(c.val(v_stage_216))*c.num(c.load("m_drivers_hitscan_hid",super::m_drivers_hitscan_hid::init,"STAGE_STRIDE")?))),c.call(c.load("m_hitscan_index",super::m_hitscan_index::init,"hitscanEncodeRecord")?,U,&[v_rgb_221.get()])?])?)?;
store(&v_colors_222,'v_opt_225: {{let recv=c.get({let optional=c.get(this,S("lastStatus"))?;if optional.nil(){break 'v_opt_225 U;}optional},S("dpiStageColors"))?;if recv.nil(){break 'v_opt_225 U;}c.method(recv,S("slice"),&[])?}});
if c.truth({let left=v_colors_222.get();if c.truth(left){B(c.cmp(c.val(v_stage_216),c.get(v_colors_222.get(),S("length"))?)<0.0)}else{left}}){{

let _={let obj=v_colors_222.get();let key=c.val(v_stage_216);c.set(obj,key,c.concat(&[S("#"),c.val(v_hex_220),S("")]))?};
let _=c.method(this,S("patch"),&[c.obj(&[(S("dpiStageColors"),v_colors_222.get())])])?;
}}
return Ok(c.concat(&[S("#"),c.val(v_hex_220),S("")]));
}
Ok(U)
}
// HitscanHidClient_setDpiStageColor @ 443
fn v_HitscanHidClient_setDpiStageColor_215(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_stage_216=c.slot(U);
let v_color_217=c.slot(U);
c.assign(v_stage_216,arg(args,0));
c.assign(v_color_217,arg(args,1));
{

return Ok(c.method(this,S("run"),&[c.func(v_callback_218,true,Some(this),&[v_stage_216,v_color_217])])?);
}
Ok(U)
}
// callback @ 465
fn v_callback_229(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_value_227=caps[0];


Ok(c.val(v_value_227))
}
// HitscanHidClient_setLiftOffDistance @ 461
fn v_HitscanHidClient_setLiftOffDistance_226(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_value_227=c.slot(U);
c.assign(v_value_227,arg(args,0));
{
let v_code_228=Cell::new(U);
store(&v_code_228,{if c.truth(B(c.eq(c.val(v_value_227),S("Low")))){D(1.0)}else{{if c.truth(B(c.eq(c.val(v_value_227),S("High")))){D(2.0)}else{Null}}}});
if c.truth(B(c.eq(v_code_228.get(),Null))){return Ok(c.method(c.global("Promise"),S("reject"),&[c.new_(c.global("Error"),&[c.concat(&[S("This mouse does not support a "),c.method(c.val(v_value_227),S("toLowerCase"),&[])?,S(" lift-off distance.")])])?])?);}
return Ok(c.method(c.method(this,S("setLiftOffScale"),&[v_code_228.get()])?,S("then"),&[c.func(v_callback_229,false,Some(this),&[v_value_227])])?);
}
Ok(U)
}
// callback @ 468
fn v_callback_232(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_code_231=caps[0];


{
let v_known_233=Cell::new(U);
store(&v_known_233,c.call(c.load("m_hitscan_settings",super::m_hitscan_settings::init,"hitscanDecodeLiftOff")?,U,&[c.val(v_code_231)])?);
if c.truth(B(c.eq(v_known_233.get(),Null))){return Err(c.new_(c.global("Error"),&[S("Lift-off must be code 1 (1 mm) or 2 (2 mm).")])?);}
let _=c.wait(c.method(this,S("writeScalar"),&[c.get(c.load("m_hitscan_settings",super::m_hitscan_settings::init,"HITSCAN_SETTING_ADDRESS")?,S("liftOffDistance"))?,v_known_233.get()])?)?;
let _=c.method(this,S("patch"),&[c.obj(&[(S("liftOffDistance"),c.get(c.load("m_drivers_hitscan_hid",super::m_drivers_hitscan_hid::init,"LIFT_OFF_STOPS")?,v_known_233.get())?),
(S("liftOffScale"),c.method(this,S("liftOffScale"),&[v_known_233.get()])?)])])?;
return Ok(v_known_233.get());
}
Ok(U)
}
// HitscanHidClient_setLiftOffScale @ 467
fn v_HitscanHidClient_setLiftOffScale_230(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_code_231=c.slot(U);
c.assign(v_code_231,arg(args,0));
{

return Ok(c.method(this,S("run"),&[c.func(v_callback_232,true,Some(this),&[v_code_231])])?);
}
Ok(U)
}
// callback @ 478
fn v_callback_236(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_milliseconds_235=caps[0];


{

if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[c.val(v_milliseconds_235)])?));if !c.truth(left){B(c.cmp(c.val(v_milliseconds_235),D(0.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(c.val(v_milliseconds_235),c.load("m_hitscan_settings",super::m_hitscan_settings::init,"HITSCAN_DEBOUNCE_MAX_MS")?)>0.0)}else{left}}){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("Debounce must be a whole number of milliseconds between 0 and "),c.load("m_hitscan_settings",super::m_hitscan_settings::init,"HITSCAN_DEBOUNCE_MAX_MS")?,S(".")])])?);
}}
let _=c.wait(c.method(this,S("writeScalar"),&[c.get(c.load("m_hitscan_settings",super::m_hitscan_settings::init,"HITSCAN_SETTING_ADDRESS")?,S("debounce"))?,c.val(v_milliseconds_235)])?)?;
let _=c.method(this,S("patch"),&[c.obj(&[(S("debounceMs"),c.val(v_milliseconds_235))])])?;
return Ok(c.val(v_milliseconds_235));
}
Ok(U)
}
// HitscanHidClient_setDebounceTime @ 477
fn v_HitscanHidClient_setDebounceTime_234(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_milliseconds_235=c.slot(U);
c.assign(v_milliseconds_235,arg(args,0));
{

return Ok(c.method(this,S("run"),&[c.func(v_callback_236,true,Some(this),&[v_milliseconds_235])])?);
}
Ok(U)
}
// HitscanHidClient_setMotionSync @ 487
fn v_HitscanHidClient_setMotionSync_237(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_enabled_238=Cell::new(U);
store(&v_enabled_238,arg(args,0));
{

return Ok(c.method(this,S("setFlag"),&[c.get(c.load("m_hitscan_settings",super::m_hitscan_settings::init,"HITSCAN_SETTING_ADDRESS")?,S("motionSync"))?,S("motionSync"),v_enabled_238.get()])?);
}
Ok(U)
}
// HitscanHidClient_setAngleSnapping @ 490
fn v_HitscanHidClient_setAngleSnapping_239(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_enabled_240=Cell::new(U);
store(&v_enabled_240,arg(args,0));
{

return Ok(c.method(this,S("setFlag"),&[c.get(c.load("m_hitscan_settings",super::m_hitscan_settings::init,"HITSCAN_SETTING_ADDRESS")?,S("angleSnapping"))?,S("angleSnapping"),v_enabled_240.get()])?);
}
Ok(U)
}
// HitscanHidClient_setRippleControl @ 493
fn v_HitscanHidClient_setRippleControl_241(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_enabled_242=Cell::new(U);
store(&v_enabled_242,arg(args,0));
{

return Ok(c.method(this,S("setFlag"),&[c.get(c.load("m_hitscan_settings",super::m_hitscan_settings::init,"HITSCAN_SETTING_ADDRESS")?,S("rippleControl"))?,S("rippleControl"),v_enabled_242.get()])?);
}
Ok(U)
}
// callback @ 497
fn v_callback_247(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_address_244=caps[0];
let v_enabled_246=caps[1];
let v_field_245=caps[2];


{

let _=c.wait(c.method(this,S("writeScalar"),&[c.val(v_address_244),{if c.truth(c.val(v_enabled_246)){D(1.0)}else{D(0.0)}}])?)?;
let _=c.method(this,S("patch"),&[c.obj(&[(c.val(v_field_245),c.val(v_enabled_246))])])?;
return Ok(c.val(v_enabled_246));
}
Ok(U)
}
// HitscanHidClient_setFlag @ 496
fn v_HitscanHidClient_setFlag_243(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_address_244=c.slot(U);
let v_field_245=c.slot(U);
let v_enabled_246=c.slot(U);
c.assign(v_address_244,arg(args,0));
c.assign(v_field_245,arg(args,1));
c.assign(v_enabled_246,arg(args,2));
{

return Ok(c.method(this,S("run"),&[c.func(v_callback_247,true,Some(this),&[v_address_244,v_enabled_246,v_field_245])])?);
}
Ok(U)
}
// callback @ 509
fn v_callback_251(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_button_249=caps[0];
let v_action_250=caps[1];


{
let v_index_252=Cell::new(U);
let v_decoded_253=Cell::new(U);
let v_mappings_254=Cell::new(U);
store(&v_index_252,c.method(c.load("m_hitscan_buttons",super::m_hitscan_buttons::init,"HITSCAN_BUTTON_NAMES")?,S("indexOf"),&[c.val(v_button_249)])?);
if c.truth(B(c.cmp(v_index_252.get(),D(0.0))<0.0)){return Err(c.new_(c.global("Error"),&[c.concat(&[S("This mouse has no "),c.val(v_button_249),S(" button.")])])?);}
if c.truth(B(c.eq(v_index_252.get(),D(0.0)))){return Err(c.new_(c.global("Error"),&[S("The left button cannot be remapped.")])?);}
store(&v_decoded_253,c.call(c.load("m_hitscan_buttons",super::m_hitscan_buttons::init,"hitscanButtonActionForLabel")?,U,&[c.val(v_action_250)])?);
if c.truth(B(!c.truth(v_decoded_253.get()))){return Err(c.new_(c.global("Error"),&[c.concat(&[S(""),c.val(v_action_250),S(" is not an action this mouse accepts.")])])?);}
let _=c.wait(c.method(this,S("writeNow"),&[c.add(c.get(c.load("m_hitscan_index",super::m_hitscan_index::init,"HITSCAN_ADDRESS")?,S("buttons"))?,D(c.num(v_index_252.get())*c.num(c.load("m_drivers_hitscan_hid",super::m_drivers_hitscan_hid::init,"STAGE_STRIDE")?))),c.call(c.load("m_hitscan_index",super::m_hitscan_index::init,"hitscanEncodeRecord")?,U,&[c.call(c.load("m_hitscan_buttons",super::m_hitscan_buttons::init,"hitscanEncodeButton")?,U,&[v_decoded_253.get()])?])?])?)?;
store(&v_mappings_254,'v_opt_255: {c.get({let optional=c.get(this,S("lastStatus"))?;if optional.nil(){break 'v_opt_255 U;}optional},S("buttonMappings"))?});
if c.truth(v_mappings_254.get()){let _=c.method(this,S("patch"),&[c.obj(&[(S("buttonMappings"),{let v_obj_256=c.obj(&[]);c.copy(v_obj_256,v_mappings_254.get())?;
c.set(v_obj_256,c.val(v_button_249),c.val(v_action_250))?;v_obj_256})])])?;}
}
Ok(U)
}
// HitscanHidClient_setButtonMapping @ 508
fn v_HitscanHidClient_setButtonMapping_248(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_button_249=c.slot(U);
let v_action_250=c.slot(U);
c.assign(v_button_249,arg(args,0));
c.assign(v_action_250,arg(args,1));
{

return Ok(c.method(this,S("run"),&[c.func(v_callback_251,true,Some(this),&[v_button_249,v_action_250])])?);
}
Ok(U)
}
// callback @ 46
fn v_callback_258(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_event_259=Cell::new(U);
store(&v_event_259,arg(args,0));
{
let v_reply_260=Cell::new(U);
let v_pending_261=Cell::new(U);
if c.truth({let left=B(!c.eq(c.get(v_event_259.get(),S("reportId"))?,c.load("m_hitscan_index",super::m_hitscan_index::init,"HITSCAN_REPORT_ID")?));if !c.truth(left){B(!c.eq(c.get(v_event_259.get(),S("device"))?,c.get(this,S("device"))?))}else{left}}){return Ok(U);}
store(&v_reply_260,c.method(c.new_(c.global("Uint8Array"),&[c.get(c.get(v_event_259.get(),S("data"))?,S("buffer"))?,c.get(c.get(v_event_259.get(),S("data"))?,S("byteOffset"))?,c.get(c.get(v_event_259.get(),S("data"))?,S("byteLength"))?])?,S("slice"),&[])?);
if c.truth(B(!c.truth(c.call(c.load("m_hitscan_index",super::m_hitscan_index::init,"hitscanChecksumIsValid")?,U,&[v_reply_260.get()])?))){return Ok(U);}
if c.truth(B(c.eq(c.get(v_reply_260.get(),D(0.0))?,D(10.0)))){{

let _='v_opt_262: {{let recv=this;let meth={let optional=c.get(recv,S("notify"))?;if optional.nil(){break 'v_opt_262 U;}optional};c.call(meth,recv,&[v_reply_260.get()])?}};
return Ok(U);
}}
store(&v_pending_261,c.get(this,S("pending"))?);
if c.truth({let left=B(!c.truth(v_pending_261.get()));if !c.truth(left){B(!c.truth(c.call(c.load("m_hitscan_index",super::m_hitscan_index::init,"hitscanMatchesResponse")?,U,&[c.get(v_pending_261.get(),S("request"))?,v_reply_260.get()])?))}else{left}}){return Ok(U);}
if c.truth({let left=B(c.eq(c.get(c.get(v_pending_261.get(),S("request"))?,D(0.0))?,c.get(c.load("m_hitscan_index",super::m_hitscan_index::init,"HITSCAN_COMMAND")?,S("read"))?));if c.truth(left){B(!c.truth(c.call(c.load("m_hitscan_index",super::m_hitscan_index::init,"hitscanParseReadResponse")?,U,&[v_reply_260.get(),D((c.int(D((c.int(c.get(c.get(v_pending_261.get(),S("request"))?,D(2.0))?)<<(c.int(D(8.0))&31))as f64))|c.int(c.get(c.get(v_pending_261.get(),S("request"))?,D(3.0))?))as f64),c.get(c.get(v_pending_261.get(),S("request"))?,D(4.0))?])?))}else{left}}){return Ok(U);}
let _=c.method(v_pending_261.get(),S("resolve"),&[v_reply_260.get()])?;
}
Ok(U)
}
// HitscanHidClient_fields @ 0
fn v_HitscanHidClient_fields_257(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

let _={let obj=this;let key=S("device");c.set(obj,key,U)?};
let _={let obj=this;let key=S("queue");c.set(obj,key,c.method(c.global("Promise"),S("resolve"),&[])?)?};
let _={let obj=this;let key=S("opening");c.set(obj,key,Null)?};
let _={let obj=this;let key=S("disposed");c.set(obj,key,B(false))?};
let _={let obj=this;let key=S("listening");c.set(obj,key,B(false))?};
let _={let obj=this;let key=S("pending");c.set(obj,key,Null)?};
let _={let obj=this;let key=S("timeoutMs");c.set(obj,key,U)?};
let _={let obj=this;let key=S("attempts");c.set(obj,key,U)?};
let _={let obj=this;let key=S("notify");c.set(obj,key,U)?};
let _={let obj=this;let key=S("lastStatus");c.set(obj,key,Null)?};
let _={let obj=this;let key=S("wiredBattery");c.set(obj,key,B(true))?};
let _={let obj=this;let key=S("firmware");c.set(obj,key,Null)?};
let _={let obj=this;let key=S("onInput");c.set(obj,key,c.func(v_callback_258,false,Some(this),&[]))?};
}
Ok(U)
}
