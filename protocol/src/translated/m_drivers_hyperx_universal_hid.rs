// Native Rust port of @openmouse/protocol 0.92.0. AGPL-3.0-or-later. See tools/translate.mjs.
// drivers/hyperx/universal-hid.js
use crate::*;
pub(super) fn init(c:&Ctx)->R{
let this=U;
c.define("m_drivers_hyperx_universal_hid","hex",c.func(v_hex_1,false,None,&[]));
c.define("m_drivers_hyperx_universal_hid","hasUniversalCollection",c.func(v_hasUniversalCollection_3,false,None,&[]));
c.define("m_drivers_hyperx_universal_hid","RESPONSE_TIMEOUT_MS",D(600.0));
c.define("m_drivers_hyperx_universal_hid","RESPONSE_POLL_MS",D(5.0));
c.define("m_drivers_hyperx_universal_hid","MIN_SEND_INTERVAL_MS",D(15.0));
c.define("m_drivers_hyperx_universal_hid","WRITE_SETTLE_MS",D(30.0));
c.define("m_drivers_hyperx_universal_hid","WRITE_CONFIRM_ATTEMPTS",D(4.0));
c.define("m_drivers_hyperx_universal_hid","DEFAULT_STAGE_COLORS",c.list(&[S("#ff0000"),S("#0000ff"),S("#ffff00"),S("#00ff00"),S("#ff00ff")]));
c.define("m_drivers_hyperx_universal_hid","HyperXUniversalHidClient",{let class=c.class("HyperXUniversalHidClient",U,c.func(v_HyperXUniversalHidClient_fields_397,false,None,&[]),c.func(v_HyperXUniversalHidClient_constructor_15,false,None,&[]),&[(true,false,"isSupported",c.func(v_HyperXUniversalHidClient_isSupported_18,false,None,&[])),
(false,true,"supportedPollingRates",c.func(v_HyperXUniversalHidClient_supportedPollingRates_21,false,None,&[])),
(false,false,"getDpiOptions",c.func(v_HyperXUniversalHidClient_getDpiOptions_23,false,None,&[])),
(false,false,"open",c.func(v_HyperXUniversalHidClient_open_27,false,None,&[])),
(false,false,"close",c.func(v_HyperXUniversalHidClient_close_29,false,None,&[])),
(false,false,"enqueue",c.func(v_HyperXUniversalHidClient_enqueue_31,false,None,&[])),
(false,false,"openDevice",c.func(v_HyperXUniversalHidClient_openDevice_36,true,None,&[])),
(false,false,"delay",c.func(v_HyperXUniversalHidClient_delay_40,false,None,&[])),
(false,false,"sendRaw",c.func(v_HyperXUniversalHidClient_sendRaw_44,true,None,&[])),
(false,false,"query",c.func(v_HyperXUniversalHidClient_query_47,true,None,&[])),
(false,false,"write",c.func(v_HyperXUniversalHidClient_write_56,true,None,&[])),
(false,false,"validateDpi",c.func(v_HyperXUniversalHidClient_validateDpi_70,false,None,&[])),
(false,false,"readDpiTable",c.func(v_HyperXUniversalHidClient_readDpiTable_72,true,None,&[])),
(false,false,"readSensor",c.func(v_HyperXUniversalHidClient_readSensor_75,true,None,&[])),
(false,false,"readBrightness",c.func(v_HyperXUniversalHidClient_readBrightness_78,true,None,&[])),
(false,false,"readLightingPreset",c.func(v_HyperXUniversalHidClient_readLightingPreset_81,true,None,&[])),
(false,false,"readKeyEntries",c.func(v_HyperXUniversalHidClient_readKeyEntries_84,true,None,&[])),
(false,false,"confirm",c.func(v_HyperXUniversalHidClient_confirm_93,true,None,&[])),
(false,false,"buildLightingStatus",c.func(v_HyperXUniversalHidClient_buildLightingStatus_99,false,None,&[])),
(false,false,"readStatus",c.func(v_HyperXUniversalHidClient_readStatus_120,false,None,&[])),
(false,false,"updateDpiTable",c.func(v_HyperXUniversalHidClient_updateDpiTable_159,true,None,&[])),
(false,false,"setDpi",c.func(v_HyperXUniversalHidClient_setDpi_168,true,None,&[])),
(false,false,"setDpiStageValue",c.func(v_HyperXUniversalHidClient_setDpiStageValue_186,true,None,&[])),
(false,false,"setDpiStageColor",c.func(v_HyperXUniversalHidClient_setDpiStageColor_205,false,None,&[])),
(false,false,"setDpiStageCount",c.func(v_HyperXUniversalHidClient_setDpiStageCount_225,false,None,&[])),
(false,false,"setActiveDpiStage",c.func(v_HyperXUniversalHidClient_setActiveDpiStage_251,false,None,&[])),
(false,false,"setPollingRate",c.func(v_HyperXUniversalHidClient_setPollingRate_263,false,None,&[])),
(false,false,"updateSensor",c.func(v_HyperXUniversalHidClient_updateSensor_275,true,None,&[])),
(false,false,"setLiftOffDistance",c.func(v_HyperXUniversalHidClient_setLiftOffDistance_283,false,None,&[])),
(false,false,"setAngleSnapping",c.func(v_HyperXUniversalHidClient_setAngleSnapping_294,false,None,&[])),
(false,false,"setMotionSync",c.func(v_HyperXUniversalHidClient_setMotionSync_304,true,None,&[])),
(false,false,"setAngleTuning",c.func(v_HyperXUniversalHidClient_setAngleTuning_314,true,None,&[])),
(false,false,"setLowBatteryWarning",c.func(v_HyperXUniversalHidClient_setLowBatteryWarning_326,true,None,&[])),
(false,false,"setLighting",c.func(v_HyperXUniversalHidClient_setLighting_336,false,None,&[])),
(false,false,"setButtonMapping",c.func(v_HyperXUniversalHidClient_setButtonMapping_358,false,None,&[])),
(false,false,"resetButtonMappings",c.func(v_HyperXUniversalHidClient_resetButtonMappings_391,false,None,&[]))]);class});
Ok(U)
}
// hex @ 14
fn v_hex_1(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_value_2=Cell::new(U);
store(&v_value_2,arg(args,0));
{

return Ok(c.concat(&[S("0x"),c.method(c.method(v_value_2.get(),S("toString"),&[D(16.0)])?,S("padStart"),&[D(2.0),S("0")])?,S("")]));
}
Ok(U)
}
// callback @ 20
fn v_callback_10(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_r_11=Cell::new(U);
store(&v_r_11,arg(args,0));
Ok(B(c.eq(c.get(v_r_11.get(),S("reportId"))?,c.get(c.get(c.load("m_hyperx_universal",super::m_hyperx_universal::init,"HYPERX_UNIVERSAL_CMD")?,S("DEVICE_INFO"))?,S("reportId"))?)))
}
// callback @ 21
fn v_callback_13(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_r_14=Cell::new(U);
store(&v_r_14,arg(args,0));
Ok(B(c.eq(c.get(v_r_14.get(),S("reportId"))?,c.get(c.get(c.load("m_hyperx_universal",super::m_hyperx_universal::init,"HYPERX_UNIVERSAL_CMD")?,S("DEVICE_INFO"))?,S("replyId"))?)))
}
// callback @ 18
fn v_callback_7(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_usagePage_5=caps[0];
let v_usage_6=caps[1];
let v_collection_8=Cell::new(U);
store(&v_collection_8,arg(args,0));
Ok({let left={let left={let left={let left=B(c.eq(c.get(v_collection_8.get(),S("usagePage"))?,c.val(v_usagePage_5)));if c.truth(left){B(c.eq(c.get(v_collection_8.get(),S("usage"))?,c.val(v_usage_6)))}else{left}};if c.truth(left){B(c.eq('v_opt_9: {{let recv=c.get(v_collection_8.get(),S("outputReports"))?;if recv.nil(){break 'v_opt_9 U;}c.method(recv,S("some"),&[c.func(v_callback_10,false,Some(this),&[])])?}},B(true)))}else{left}};if c.truth(left){B(c.eq('v_opt_12: {{let recv=c.get(v_collection_8.get(),S("inputReports"))?;if recv.nil(){break 'v_opt_12 U;}c.method(recv,S("some"),&[c.func(v_callback_13,false,Some(this),&[])])?}},B(true)))}else{left}};if !c.truth(left){c.call(c.load("m_drivers_hyperx_universal_hid",super::m_drivers_hyperx_universal_hid::init,"hasUniversalCollection")?,U,&[{let left=c.get(v_collection_8.get(),S("children"))?;if left.nil(){c.list(&[])}else{left}},c.val(v_usagePage_5),c.val(v_usage_6)])?}else{left}})
}
// hasUniversalCollection @ 17
fn v_hasUniversalCollection_3(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_collections_4=Cell::new(U);
let v_usagePage_5=c.slot(U);
let v_usage_6=c.slot(U);
store(&v_collections_4,arg(args,0));
c.assign(v_usagePage_5,arg(args,1));
c.assign(v_usage_6,arg(args,2));
{

return Ok(c.method(v_collections_4.get(),S("some"),&[c.func(v_callback_7,false,Some(this),&[v_usagePage_5,v_usage_6])])?);
}
Ok(U)
}
// HyperXUniversalHidClient_constructor @ 41
fn v_HyperXUniversalHidClient_constructor_15(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_16=Cell::new(U);
store(&v_device_16,arg(args,0));
{
let v_product_17=Cell::new(U);
let _={let obj=this;let key=S("device");c.set(obj,key,v_device_16.get())?};
store(&v_product_17,c.method(c.load("m_hyperx_universal",super::m_hyperx_universal::init,"HYPERX_UNIVERSAL_PRODUCTS")?,S("get"),&[c.get(v_device_16.get(),S("productId"))?])?);
if c.truth(B(!c.truth(v_product_17.get()))){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("Unsupported HyperX universal product ID "),c.call(c.load("m_drivers_hyperx_universal_hid",super::m_drivers_hyperx_universal_hid::init,"hex")?,U,&[c.get(v_device_16.get(),S("productId"))?])?,S(".")])])?);
}}
let _={let obj=this;let key=S("product");c.set(obj,key,v_product_17.get())?};
}
Ok(U)
}
// HyperXUniversalHidClient_isSupported @ 49
fn v_HyperXUniversalHidClient_isSupported_18(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_19=Cell::new(U);
store(&v_device_19,arg(args,0));
{
let v_product_20=Cell::new(U);
if c.truth(B(!c.eq(c.get(v_device_19.get(),S("vendorId"))?,c.load("m_hyperx_universal",super::m_hyperx_universal::init,"HYPERX_UNIVERSAL_VENDOR_ID")?))){return Ok(B(false));}
store(&v_product_20,c.method(c.load("m_hyperx_universal",super::m_hyperx_universal::init,"HYPERX_UNIVERSAL_PRODUCTS")?,S("get"),&[c.get(v_device_19.get(),S("productId"))?])?);
if c.truth(B(!c.truth(v_product_20.get()))){return Ok(B(false));}
return Ok(c.call(c.load("m_drivers_hyperx_universal_hid",super::m_drivers_hyperx_universal_hid::init,"hasUniversalCollection")?,U,&[c.get(v_device_19.get(),S("collections"))?,c.get(v_product_20.get(),S("usagePage"))?,c.get(v_product_20.get(),S("usage"))?])?);
}
Ok(U)
}
// HyperXUniversalHidClient_supportedPollingRates @ 57
fn v_HyperXUniversalHidClient_supportedPollingRates_21(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.list(&{let mut v_v_22=Vec::new();v_v_22.extend(c.items(c.get(c.get(this,S("product"))?,S("pollingRates"))?)?);v_v_22}));
}
Ok(U)
}
// HyperXUniversalHidClient_getDpiOptions @ 60
fn v_HyperXUniversalHidClient_getDpiOptions_23(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_options_24=Cell::new(U);
store(&v_options_24,c.list(&[]));
{let v_dpi_26=Cell::new(U);store(&v_dpi_26,c.get(c.get(this,S("product"))?,S("dpiMin"))?);'v_loop_25: while c.truth(B(c.cmp(v_dpi_26.get(),c.get(c.get(this,S("product"))?,S("dpiMax"))?)<=0.0)){c.step()?;'v_loop_25_next: {{

let _=c.method(v_options_24.get(),S("push"),&[v_dpi_26.get()])?;
}}let _={let old=v_dpi_26.get();let new=c.add(old,c.get(c.get(this,S("product"))?,S("dpiStep"))?);store(&v_dpi_26,new);new};}}
return Ok(v_options_24.get());
}
Ok(U)
}
// callback @ 68
fn v_callback_28(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(c.method(this,S("openDevice"),&[])?)
}
// HyperXUniversalHidClient_open @ 67
fn v_HyperXUniversalHidClient_open_27(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.method(this,S("enqueue"),&[c.func(v_callback_28,false,Some(this),&[])])?);
}
Ok(U)
}
// callback @ 71
fn v_callback_30(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

if c.truth(c.get(this,S("onReport"))?){{

let _=c.method(c.get(this,S("device"))?,S("removeEventListener"),&[S("inputreport"),c.get(this,S("onReport"))?])?;
let _={let obj=this;let key=S("onReport");c.set(obj,key,Null)?};
}}
let _={let obj=this;let key=S("inbox");c.set(obj,key,c.list(&[]))?};
if c.truth(c.get(c.get(this,S("device"))?,S("opened"))?){let _=c.wait(c.method(c.get(this,S("device"))?,S("close"),&[])?)?;}
}
Ok(U)
}
// HyperXUniversalHidClient_close @ 70
fn v_HyperXUniversalHidClient_close_29(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.method(this,S("enqueue"),&[c.func(v_callback_30,true,Some(this),&[])])?);
}
Ok(U)
}
// callback @ 86
fn v_callback_34(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(U)
}
// callback @ 86
fn v_callback_35(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(U)
}
// HyperXUniversalHidClient_enqueue @ 84
fn v_HyperXUniversalHidClient_enqueue_31(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_task_32=Cell::new(U);
store(&v_task_32,arg(args,0));
{
let v_run_33=Cell::new(U);
store(&v_run_33,c.method(c.get(this,S("queue"))?,S("then"),&[v_task_32.get(),v_task_32.get()])?);
let _={let obj=this;let key=S("queue");c.set(obj,key,c.method(v_run_33.get(),S("then"),&[c.func(v_callback_34,false,Some(this),&[]),c.func(v_callback_35,false,Some(this),&[])])?)?};
return Ok(v_run_33.get());
}
Ok(U)
}
// callback @ 94
fn v_callback_37(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_event_38=Cell::new(U);
store(&v_event_38,arg(args,0));
{
let v_view_39=Cell::new(U);
store(&v_view_39,c.new_(c.global("Uint8Array"),&[c.get(c.get(v_event_38.get(),S("data"))?,S("buffer"))?,c.get(c.get(v_event_38.get(),S("data"))?,S("byteOffset"))?,c.get(c.get(v_event_38.get(),S("data"))?,S("byteLength"))?])?);
let _=c.method(c.get(this,S("inbox"))?,S("push"),&[c.obj(&[(S("reportId"),c.get(v_event_38.get(),S("reportId"))?),
(S("data"),c.method(v_view_39.get(),S("slice"),&[])?)])])?;
}
Ok(U)
}
// HyperXUniversalHidClient_openDevice @ 89
fn v_HyperXUniversalHidClient_openDevice_36(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

if c.truth(B(!c.truth(c.get(c.get(this,S("device"))?,S("opened"))?))){let _=c.wait(c.method(c.get(this,S("device"))?,S("open"),&[])?)?;}
if c.truth(B(!c.truth(c.get(this,S("onReport"))?))){{

let _={let obj=this;let key=S("inbox");c.set(obj,key,c.list(&[]))?};
let _={let obj=this;let key=S("onReport");c.set(obj,key,c.func(v_callback_37,false,Some(this),&[]))?};
let _=c.method(c.get(this,S("device"))?,S("addEventListener"),&[S("inputreport"),c.get(this,S("onReport"))?])?;
}}
}
Ok(U)
}
// callback @ 102
fn v_callback_42(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_ms_41=caps[0];
let v_resolve_43=Cell::new(U);
store(&v_resolve_43,arg(args,0));
Ok(c.call(c.global("setTimeout"),U,&[v_resolve_43.get(),c.val(v_ms_41)])?)
}
// HyperXUniversalHidClient_delay @ 101
fn v_HyperXUniversalHidClient_delay_40(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_ms_41=c.slot(U);
c.assign(v_ms_41,arg(args,0));
{

return Ok(c.new_(c.global("Promise"),&[c.func(v_callback_42,false,Some(this),&[v_ms_41])])?);
}
Ok(U)
}
// HyperXUniversalHidClient_sendRaw @ 104
fn v_HyperXUniversalHidClient_sendRaw_44(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_packet_45=Cell::new(U);
store(&v_packet_45,arg(args,0));
{
let v_wait_46=Cell::new(U);
let _=c.wait(c.method(this,S("openDevice"),&[])?)?;
store(&v_wait_46,D(c.num(c.add(c.get(this,S("lastSendAt"))?,c.load("m_drivers_hyperx_universal_hid",super::m_drivers_hyperx_universal_hid::init,"MIN_SEND_INTERVAL_MS")?))-c.num(c.method(c.global("performance"),S("now"),&[])?)));
if c.truth(B(c.cmp(v_wait_46.get(),D(0.0))>0.0)){let _=c.wait(c.method(this,S("delay"),&[v_wait_46.get()])?)?;}
let _=c.wait(c.method(c.get(this,S("device"))?,S("sendReport"),&[c.get(v_packet_45.get(),S("reportId"))?,c.get(v_packet_45.get(),S("data"))?])?)?;
let _={let obj=this;let key=S("lastSendAt");c.set(obj,key,c.method(c.global("performance"),S("now"),&[])?)?};
}
Ok(U)
}
// callback @ 117
fn v_callback_54(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_command_48=caps[0];
let v_report_55=Cell::new(U);
store(&v_report_55,arg(args,0));
Ok(c.call(c.load("m_hyperx_universal",super::m_hyperx_universal::init,"hyperxUniversalIsReply")?,U,&[c.get(v_report_55.get(),S("reportId"))?,c.get(v_report_55.get(),S("data"))?,c.val(v_command_48)])?)
}
// HyperXUniversalHidClient_query @ 112
fn v_HyperXUniversalHidClient_query_47(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_command_48=c.slot(U);
let v_packet_49=Cell::new(U);
c.assign(v_command_48,arg(args,0));
let v_v_50=arg(args,1);store(&v_packet_49,if v_v_50.undef(){c.call(c.load("m_hyperx_universal",super::m_hyperx_universal::init,"hyperxUniversalEncodeCommand")?,U,&[c.val(v_command_48)])?}else{v_v_50});
{
let v_deadline_51=Cell::new(U);
let _={let obj=this;let key=S("inbox");c.set(obj,key,c.list(&[]))?};
let _=c.wait(c.method(this,S("sendRaw"),&[v_packet_49.get()])?)?;
store(&v_deadline_51,c.add(c.method(c.global("performance"),S("now"),&[])?,c.load("m_drivers_hyperx_universal_hid",super::m_drivers_hyperx_universal_hid::init,"RESPONSE_TIMEOUT_MS")?));
{'v_loop_52: while c.truth(B(c.cmp(c.method(c.global("performance"),S("now"),&[])?,v_deadline_51.get())<0.0)){c.step()?;'v_loop_52_next: {{
let v_index_53=Cell::new(U);
store(&v_index_53,c.method(c.get(this,S("inbox"))?,S("findIndex"),&[c.func(v_callback_54,false,Some(this),&[v_command_48])])?);
if c.truth(B(!c.eq(v_index_53.get(),D(-c.num(D(1.0)))))){return Ok(c.get(c.method(c.get(this,S("inbox"))?,S("splice"),&[v_index_53.get(),D(1.0)])?,D(0.0))?);}
let _=c.wait(c.method(this,S("delay"),&[c.load("m_drivers_hyperx_universal_hid",super::m_drivers_hyperx_universal_hid::init,"RESPONSE_POLL_MS")?])?)?;
}}}}
return Err(c.new_(c.global("Error"),&[c.concat(&[S("HyperX command "),c.call(c.load("m_drivers_hyperx_universal_hid",super::m_drivers_hyperx_universal_hid::init,"hex")?,U,&[c.get(c.val(v_command_48),S("reportId"))?])?,S(" "),c.call(c.load("m_drivers_hyperx_universal_hid",super::m_drivers_hyperx_universal_hid::init,"hex")?,U,&[c.get(c.val(v_command_48),S("sub"))?])?,S(" was not answered.")])])?);
}
Ok(U)
}
// HyperXUniversalHidClient_write @ 124
fn v_HyperXUniversalHidClient_write_56(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_command_57=Cell::new(U);
let v_packet_58=Cell::new(U);
let v_options_59=Cell::new(U);
store(&v_command_57,arg(args,0));
store(&v_packet_58,arg(args,1));
let v_v_60=arg(args,2);store(&v_options_59,if v_v_60.undef(){c.obj(&[])}else{v_v_60});
{
let v_awaitReply_61=Cell::new(U);
let v_requireAck_62=Cell::new(U);
let v_deadline_63=Cell::new(U);
let v_acked_64=Cell::new(U);
store(&v_awaitReply_61,{let left=c.get(v_options_59.get(),S("awaitReply"))?;if left.nil(){B(false)}else{left}});
store(&v_requireAck_62,{let left=c.get(v_options_59.get(),S("requireAck"))?;if left.nil(){B(!c.truth(c.get(c.get(this,S("product"))?,S("writeAckOptional"))?))}else{left}});
let _={let obj=this;let key=S("inbox");c.set(obj,key,c.list(&[]))?};
let _=c.wait(c.method(this,S("sendRaw"),&[v_packet_58.get()])?)?;
store(&v_deadline_63,c.add(c.method(c.global("performance"),S("now"),&[])?,{if c.truth(v_requireAck_62.get()){c.load("m_drivers_hyperx_universal_hid",super::m_drivers_hyperx_universal_hid::init,"RESPONSE_TIMEOUT_MS")?}else{D(120.0)}}));
store(&v_acked_64,B(false));
{'v_loop_65: while c.truth(B(c.cmp(c.method(c.global("performance"),S("now"),&[])?,v_deadline_63.get())<0.0)){c.step()?;'v_loop_65_next: {{

{let v_i_67=Cell::new(U);store(&v_i_67,D(0.0));'v_loop_66: while c.truth(B(c.cmp(v_i_67.get(),c.get(c.get(this,S("inbox"))?,S("length"))?)<0.0)){c.step()?;'v_loop_66_next: {{
let v_report_68=Cell::new(U);
let v_ack_69=Cell::new(U);
store(&v_report_68,c.get(c.get(this,S("inbox"))?,v_i_67.get())?);
store(&v_ack_69,c.call(c.load("m_hyperx_universal",super::m_hyperx_universal::init,"hyperxUniversalMatchAck")?,U,&[c.get(v_report_68.get(),S("reportId"))?,c.get(v_report_68.get(),S("data"))?,v_command_57.get()])?);
if c.truth(c.get(v_ack_69.get(),S("matched"))?){{

let _=c.method(c.get(this,S("inbox"))?,S("splice"),&[v_i_67.get(),D(1.0)])?;
let _={let old=v_i_67.get();let new=D(c.num(old)-c.num(D(1.0)));store(&v_i_67,new);new};
if c.truth(B(!c.eq(c.get(v_ack_69.get(),S("status"))?,D(0.0)))){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("HyperX mouse rejected command "),c.call(c.load("m_drivers_hyperx_universal_hid",super::m_drivers_hyperx_universal_hid::init,"hex")?,U,&[c.get(v_command_57.get(),S("reportId"))?])?,S(" "),c.call(c.load("m_drivers_hyperx_universal_hid",super::m_drivers_hyperx_universal_hid::init,"hex")?,U,&[c.get(v_command_57.get(),S("sub"))?])?,S(" (status "),c.call(c.load("m_drivers_hyperx_universal_hid",super::m_drivers_hyperx_universal_hid::init,"hex")?,U,&[c.get(v_ack_69.get(),S("status"))?])?,S(").")])])?);
}}
let _={store(&v_acked_64,B(true))};
if c.truth(B(!c.truth(v_awaitReply_61.get()))){return Ok(U);}
}}else{if c.truth({let left=v_awaitReply_61.get();if c.truth(left){c.call(c.load("m_hyperx_universal",super::m_hyperx_universal::init,"hyperxUniversalIsReply")?,U,&[c.get(v_report_68.get(),S("reportId"))?,c.get(v_report_68.get(),S("data"))?,v_command_57.get()])?}else{left}}){{

let _=c.method(c.get(this,S("inbox"))?,S("splice"),&[v_i_67.get(),D(1.0)])?;
return Ok(U);
}}}
}}let _={let old=v_i_67.get();let new=c.add(old,D(1.0));store(&v_i_67,new);new};}}
let _=c.wait(c.method(this,S("delay"),&[c.load("m_drivers_hyperx_universal_hid",super::m_drivers_hyperx_universal_hid::init,"RESPONSE_POLL_MS")?])?)?;
}}}}
if c.truth({let left=v_requireAck_62.get();if c.truth(left){B(!c.truth(v_acked_64.get()))}else{left}}){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("HyperX command "),c.call(c.load("m_drivers_hyperx_universal_hid",super::m_drivers_hyperx_universal_hid::init,"hex")?,U,&[c.get(v_command_57.get(),S("reportId"))?])?,S(" "),c.call(c.load("m_drivers_hyperx_universal_hid",super::m_drivers_hyperx_universal_hid::init,"hex")?,U,&[c.get(v_command_57.get(),S("sub"))?])?,S(" was not acknowledged.")])])?);
}}
if c.truth({let left=v_awaitReply_61.get();if c.truth(left){v_requireAck_62.get()}else{left}}){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("HyperX command "),c.call(c.load("m_drivers_hyperx_universal_hid",super::m_drivers_hyperx_universal_hid::init,"hex")?,U,&[c.get(v_command_57.get(),S("reportId"))?])?,S(" "),c.call(c.load("m_drivers_hyperx_universal_hid",super::m_drivers_hyperx_universal_hid::init,"hex")?,U,&[c.get(v_command_57.get(),S("sub"))?])?,S(" was not confirmed by the mouse.")])])?);
}}
}
Ok(U)
}
// HyperXUniversalHidClient_validateDpi @ 159
fn v_HyperXUniversalHidClient_validateDpi_70(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_dpi_71=Cell::new(U);
store(&v_dpi_71,arg(args,0));
{

if c.truth({let left={let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_dpi_71.get()])?));if !c.truth(left){B(c.cmp(v_dpi_71.get(),c.get(c.get(this,S("product"))?,S("dpiMin"))?)<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_dpi_71.get(),c.get(c.get(this,S("product"))?,S("dpiMax"))?)>0.0)}else{left}};if !c.truth(left){B(!c.eq(D(c.num(v_dpi_71.get())%c.num(c.get(c.get(this,S("product"))?,S("dpiStep"))?)),D(0.0)))}else{left}}){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S(""),c.get(c.get(this,S("product"))?,S("name"))?,S(" DPI must be "),c.get(c.get(this,S("product"))?,S("dpiMin"))?,S("–"),c.get(c.get(this,S("product"))?,S("dpiMax"))?,S(" in "),c.get(c.get(this,S("product"))?,S("dpiStep"))?,S(" DPI steps.")])])?);
}}
}
Ok(U)
}
// HyperXUniversalHidClient_readDpiTable @ 170
fn v_HyperXUniversalHidClient_readDpiTable_72(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_report_73=Cell::new(U);
let v_table_74=Cell::new(U);
store(&v_report_73,c.wait(c.method(this,S("query"),&[c.get(c.load("m_hyperx_universal",super::m_hyperx_universal::init,"HYPERX_UNIVERSAL_CMD")?,S("DPI_TABLE_READ"))?,c.call(c.load("m_hyperx_universal",super::m_hyperx_universal::init,"hyperxUniversalEncodeProfileQuery")?,U,&[c.get(c.load("m_hyperx_universal",super::m_hyperx_universal::init,"HYPERX_UNIVERSAL_CMD")?,S("DPI_TABLE_READ"))?,c.load("m_hyperx_universal",super::m_hyperx_universal::init,"HYPERX_UNIVERSAL_LIVE_SLOT")?])?])?)?);
store(&v_table_74,c.call(c.load("m_hyperx_universal",super::m_hyperx_universal::init,"hyperxUniversalDecodeDpiTable")?,U,&[c.get(v_report_73.get(),S("reportId"))?,c.get(v_report_73.get(),S("data"))?,c.get(c.get(this,S("product"))?,S("maxDpiStages"))?])?);
if c.truth(B(!c.truth(v_table_74.get()))){return Err(c.new_(c.global("Error"),&[S("Failed to decode HyperX DPI table.")])?);}
return Ok(v_table_74.get());
}
Ok(U)
}
// HyperXUniversalHidClient_readSensor @ 177
fn v_HyperXUniversalHidClient_readSensor_75(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_report_76=Cell::new(U);
let v_settings_77=Cell::new(U);
store(&v_report_76,c.wait(c.method(this,S("query"),&[c.get(c.load("m_hyperx_universal",super::m_hyperx_universal::init,"HYPERX_UNIVERSAL_CMD")?,S("SENSOR_READ"))?,c.call(c.load("m_hyperx_universal",super::m_hyperx_universal::init,"hyperxUniversalEncodeProfileQuery")?,U,&[c.get(c.load("m_hyperx_universal",super::m_hyperx_universal::init,"HYPERX_UNIVERSAL_CMD")?,S("SENSOR_READ"))?,c.load("m_hyperx_universal",super::m_hyperx_universal::init,"HYPERX_UNIVERSAL_LIVE_SLOT")?])?])?)?);
store(&v_settings_77,c.call(c.load("m_hyperx_universal",super::m_hyperx_universal::init,"hyperxUniversalDecodeSensor")?,U,&[c.get(v_report_76.get(),S("reportId"))?,c.get(v_report_76.get(),S("data"))?])?);
if c.truth(B(!c.truth(v_settings_77.get()))){return Err(c.new_(c.global("Error"),&[S("Failed to decode HyperX sensor settings.")])?);}
return Ok(v_settings_77.get());
}
Ok(U)
}
// HyperXUniversalHidClient_readBrightness @ 184
fn v_HyperXUniversalHidClient_readBrightness_78(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_report_79=Cell::new(U);
let v_brightness_80=Cell::new(U);
store(&v_report_79,c.wait(c.method(this,S("query"),&[c.get(c.load("m_hyperx_universal",super::m_hyperx_universal::init,"HYPERX_UNIVERSAL_CMD")?,S("BRIGHTNESS_READ"))?,c.call(c.load("m_hyperx_universal",super::m_hyperx_universal::init,"hyperxUniversalEncodeProfileQuery")?,U,&[c.get(c.load("m_hyperx_universal",super::m_hyperx_universal::init,"HYPERX_UNIVERSAL_CMD")?,S("BRIGHTNESS_READ"))?,c.load("m_hyperx_universal",super::m_hyperx_universal::init,"HYPERX_UNIVERSAL_LIVE_SLOT")?])?])?)?);
store(&v_brightness_80,c.call(c.load("m_hyperx_universal",super::m_hyperx_universal::init,"hyperxUniversalDecodeBrightness")?,U,&[c.get(v_report_79.get(),S("reportId"))?,c.get(v_report_79.get(),S("data"))?])?);
if c.truth(B(c.eq(v_brightness_80.get(),Null))){return Err(c.new_(c.global("Error"),&[S("Failed to decode HyperX LED brightness.")])?);}
return Ok(v_brightness_80.get());
}
Ok(U)
}
// HyperXUniversalHidClient_readLightingPreset @ 191
fn v_HyperXUniversalHidClient_readLightingPreset_81(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_report_82=Cell::new(U);
let v_preset_83=Cell::new(U);
store(&v_report_82,c.wait(c.method(this,S("query"),&[c.get(c.load("m_hyperx_universal",super::m_hyperx_universal::init,"HYPERX_UNIVERSAL_CMD")?,S("LIGHTING_READ"))?,c.call(c.load("m_hyperx_universal",super::m_hyperx_universal::init,"hyperxUniversalEncodeProfileQuery")?,U,&[c.get(c.load("m_hyperx_universal",super::m_hyperx_universal::init,"HYPERX_UNIVERSAL_CMD")?,S("LIGHTING_READ"))?,c.load("m_hyperx_universal",super::m_hyperx_universal::init,"HYPERX_UNIVERSAL_LIVE_SLOT")?])?])?)?);
store(&v_preset_83,c.call(c.load("m_hyperx_universal",super::m_hyperx_universal::init,"hyperxUniversalDecodeLighting")?,U,&[c.get(v_report_82.get(),S("reportId"))?,c.get(v_report_82.get(),S("data"))?])?);
if c.truth(B(!c.truth(v_preset_83.get()))){return Err(c.new_(c.global("Error"),&[S("Failed to decode HyperX lighting preset.")])?);}
return Ok(v_preset_83.get());
}
Ok(U)
}
// HyperXUniversalHidClient_readKeyEntries @ 198
fn v_HyperXUniversalHidClient_readKeyEntries_84(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_pagesReport_85=Cell::new(U);
let v_pageCount_86=Cell::new(U);
let v_entries_87=Cell::new(U);
store(&v_pagesReport_85,c.wait(c.method(this,S("query"),&[c.get(c.load("m_hyperx_universal",super::m_hyperx_universal::init,"HYPERX_UNIVERSAL_CMD")?,S("KEY_PAGES_READ"))?,c.call(c.load("m_hyperx_universal",super::m_hyperx_universal::init,"hyperxUniversalEncodeKeyPagesQuery")?,U,&[c.load("m_hyperx_universal",super::m_hyperx_universal::init,"HYPERX_UNIVERSAL_LIVE_SLOT")?])?])?)?);
store(&v_pageCount_86,c.call(c.load("m_hyperx_universal",super::m_hyperx_universal::init,"hyperxUniversalDecodeKeyPageCount")?,U,&[c.get(v_pagesReport_85.get(),S("reportId"))?,c.get(v_pagesReport_85.get(),S("data"))?])?);
if c.truth(B(c.eq(v_pageCount_86.get(),Null))){return Err(c.new_(c.global("Error"),&[S("Failed to decode HyperX button page count.")])?);}
store(&v_entries_87,c.list(&[]));
{let v_page_89=Cell::new(U);store(&v_page_89,D(0.0));'v_loop_88: while c.truth(B(c.cmp(v_page_89.get(),v_pageCount_86.get())<0.0)){c.step()?;'v_loop_88_next: {{
let v_pageReport_90=Cell::new(U);
let v_decoded_91=Cell::new(U);
store(&v_pageReport_90,c.wait(c.method(this,S("query"),&[c.get(c.load("m_hyperx_universal",super::m_hyperx_universal::init,"HYPERX_UNIVERSAL_CMD")?,S("KEY_PAGE_READ"))?,c.call(c.load("m_hyperx_universal",super::m_hyperx_universal::init,"hyperxUniversalEncodeKeyPageQuery")?,U,&[v_page_89.get(),c.load("m_hyperx_universal",super::m_hyperx_universal::init,"HYPERX_UNIVERSAL_LIVE_SLOT")?])?])?)?);
store(&v_decoded_91,c.call(c.load("m_hyperx_universal",super::m_hyperx_universal::init,"hyperxUniversalDecodeKeyPage")?,U,&[c.get(v_pageReport_90.get(),S("reportId"))?,c.get(v_pageReport_90.get(),S("data"))?])?);
if c.truth(B(!c.truth(v_decoded_91.get()))){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("Failed to decode HyperX button mapping page "),v_page_89.get(),S(".")])])?);
}}
let _=c.method(v_entries_87.get(),S("push"),&{let mut v_v_92=Vec::new();v_v_92.extend(c.items(v_decoded_91.get())?);v_v_92})?;
}}let _={let old=v_page_89.get();let new=c.add(old,D(1.0));store(&v_page_89,new);new};}}
return Ok(v_entries_87.get());
}
Ok(U)
}
// HyperXUniversalHidClient_confirm @ 214
fn v_HyperXUniversalHidClient_confirm_93(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_read_94=Cell::new(U);
let v_matches_95=Cell::new(U);
store(&v_read_94,arg(args,0));
store(&v_matches_95,arg(args,1));
{
let v_value_96=Cell::new(U);
let _=c.wait(c.method(this,S("delay"),&[c.load("m_drivers_hyperx_universal_hid",super::m_drivers_hyperx_universal_hid::init,"WRITE_SETTLE_MS")?])?)?;
store(&v_value_96,c.wait(c.call(v_read_94.get(),U,&[])?)?);
{let v_attempt_98=Cell::new(U);store(&v_attempt_98,D(1.0));'v_loop_97: while c.truth({let left=B(c.cmp(v_attempt_98.get(),c.load("m_drivers_hyperx_universal_hid",super::m_drivers_hyperx_universal_hid::init,"WRITE_CONFIRM_ATTEMPTS")?)<0.0);if c.truth(left){B(!c.truth(c.call(v_matches_95.get(),U,&[v_value_96.get()])?))}else{left}}){c.step()?;'v_loop_97_next: {{

let _=c.wait(c.method(this,S("delay"),&[c.load("m_drivers_hyperx_universal_hid",super::m_drivers_hyperx_universal_hid::init,"WRITE_SETTLE_MS")?])?)?;
let _={store(&v_value_96,c.wait(c.call(v_read_94.get(),U,&[])?)?)};
}}let _={let old=v_attempt_98.get();let new=c.add(old,D(1.0));store(&v_attempt_98,new);new};}}
return Ok(v_value_96.get());
}
Ok(U)
}
// callback @ 225
fn v_callback_109(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_brightness_101=caps[0];
let v_lvl_110=Cell::new(U);
store(&v_lvl_110,arg(args,0));
Ok(B(c.cmp(c.method(c.global("Math"),S("abs"),&[D(c.num(v_lvl_110.get())-c.num(c.val(v_brightness_101)))])?,D(2.0))<=0.0))
}
// callback @ 229
fn v_callback_112(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_m_113=Cell::new(U);
store(&v_m_113,arg(args,0));
Ok({let left={let left=B(c.eq(v_m_113.get(),S("Static")));if !c.truth(left){B(c.eq(v_m_113.get(),S("Breathing single")))}else{left}};if !c.truth(left){B(c.eq(v_m_113.get(),S("Reactive")))}else{left}})
}
// callback @ 230
fn v_callback_114(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_m_115=Cell::new(U);
store(&v_m_115,arg(args,0));
Ok({let left={let left={let left=B(c.eq(v_m_115.get(),S("Breathing single")));if !c.truth(left){B(c.eq(v_m_115.get(),S("Wave")))}else{left}};if !c.truth(left){B(c.eq(v_m_115.get(),S("Cycling")))}else{left}};if !c.truth(left){B(c.eq(v_m_115.get(),S("Reactive")))}else{left}})
}
// callback @ 231
fn v_callback_116(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_m_117=Cell::new(U);
store(&v_m_117,arg(args,0));
Ok(B(!c.eq(v_m_117.get(),S("Off"))))
}
// HyperXUniversalHidClient_buildLightingStatus @ 223
fn v_HyperXUniversalHidClient_buildLightingStatus_99(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_preset_100=Cell::new(U);
let v_brightness_101=c.slot(U);
store(&v_preset_100,arg(args,0));
c.assign(v_brightness_101,arg(args,1));
{
let v_snapped_102=Cell::new(U);
let v_modes_103=Cell::new(U);
let v_mode_104=Cell::new(U);
let v_usesColor_105=Cell::new(U);
let v_colorModes_106=Cell::new(U);
let v_reactiveModes_107=Cell::new(U);
let v_brightnessModes_108=Cell::new(U);
store(&v_snapped_102,c.method(c.load("m_hyperx_universal",super::m_hyperx_universal::init,"HYPERX_UNIVERSAL_BRIGHTNESS_LEVELS")?,S("find"),&[c.func(v_callback_109,false,Some(this),&[v_brightness_101])])?);
store(&v_modes_103,c.list(&{let mut v_v_111=Vec::new();v_v_111.extend(c.items(c.get(c.get(this,S("product"))?,S("lightingModes"))?)?);v_v_111}));
store(&v_mode_104,{if c.truth(c.method(v_modes_103.get(),S("includes"),&[c.get(v_preset_100.get(),S("mode"))?])?){c.get(v_preset_100.get(),S("mode"))?}else{S("Cycling")}});
store(&v_usesColor_105,{let left={let left=B(c.eq(v_mode_104.get(),S("Static")));if !c.truth(left){B(c.eq(v_mode_104.get(),S("Breathing single")))}else{left}};if !c.truth(left){B(c.eq(v_mode_104.get(),S("Reactive")))}else{left}});
store(&v_colorModes_106,c.method(v_modes_103.get(),S("filter"),&[c.func(v_callback_112,false,Some(this),&[])])?);
store(&v_reactiveModes_107,c.method(v_modes_103.get(),S("filter"),&[c.func(v_callback_114,false,Some(this),&[])])?);
store(&v_brightnessModes_108,c.method(v_modes_103.get(),S("filter"),&[c.func(v_callback_116,false,Some(this),&[])])?);
return Ok(c.obj(&[(S("zone"),S("Scroll wheel")),
(S("modes"),v_modes_103.get()),
(S("mode"),v_mode_104.get()),
(S("color"),{if c.truth(v_usesColor_105.get()){c.get(v_preset_100.get(),S("color"))?}else{S("#ff0000")}}),
(S("color2"),Null),
(S("colorModes"),v_colorModes_106.get()),
(S("dualColorModes"),c.list(&[])),
(S("reactiveModes"),v_reactiveModes_107.get()),
(S("speeds"),c.list(&{let mut v_v_118=Vec::new();v_v_118.extend(c.items(c.load("m_hyperx_universal",super::m_hyperx_universal::init,"HYPERX_UNIVERSAL_LIGHTING_SPEEDS")?)?);v_v_118})),
(S("speed"),c.get(v_preset_100.get(),S("speed"))?),
(S("brightness"),{let left=v_snapped_102.get();if left.nil(){c.val(v_brightness_101)}else{left}}),
(S("brightnessLevels"),c.list(&{let mut v_v_119=Vec::new();v_v_119.extend(c.items(c.load("m_hyperx_universal",super::m_hyperx_universal::init,"HYPERX_UNIVERSAL_BRIGHTNESS_LEVELS")?)?);v_v_119})),
(S("brightnessModes"),v_brightnessModes_108.get())]));
}
Ok(U)
}
// callback @ 267
fn v_callback_137(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(Null)
}
// callback @ 301
fn v_callback_138(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(Null)
}
// callback @ 306
fn v_callback_139(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(Null)
}
// callback @ 307
fn v_callback_140(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(Null)
}
// callback @ 309
fn v_callback_141(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(Null)
}
// callback @ 311
fn v_callback_142(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(Null)
}
// callback @ 345
fn v_callback_147(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_s_148=Cell::new(U);
store(&v_s_148,arg(args,0));
Ok(c.get(v_s_148.get(),S("dpi"))?)
}
// callback @ 346
fn v_callback_149(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_s_150=Cell::new(U);
store(&v_s_150,arg(args,0));
Ok(c.get(v_s_150.get(),S("dpi"))?)
}
// callback @ 347
fn v_callback_151(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_s_152=Cell::new(U);
store(&v_s_152,arg(args,0));
Ok(c.get(v_s_152.get(),S("color"))?)
}
// callback @ 252
fn v_callback_121(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_infoReport_122=Cell::new(U);
let v_info_123=Cell::new(U);
let v_isWired_124=Cell::new(U);
let v_firmware_125=Cell::new(U);
let v_connReport_126=Cell::new(U);
let v_awake_127=Cell::new(U);
let v_batteryReport_128=Cell::new(U);
let v_battery_129=Cell::new(U);
let v_dpiTable_130=Cell::new(U);
let v_sensor_131=Cell::new(U);
let v_brightness_132=Cell::new(U);
let v_lightingPreset_133=Cell::new(U);
let v_keyEntries_134=Cell::new(U);
let v_buttons_135=Cell::new(U);
let v_activeStage_136=Cell::new(U);
let _=c.wait(c.method(this,S("openDevice"),&[])?)?;
store(&v_infoReport_122,c.wait(c.method(this,S("query"),&[c.get(c.load("m_hyperx_universal",super::m_hyperx_universal::init,"HYPERX_UNIVERSAL_CMD")?,S("DEVICE_INFO"))?])?)?);
store(&v_info_123,c.call(c.load("m_hyperx_universal",super::m_hyperx_universal::init,"hyperxUniversalDecodeDeviceInfo")?,U,&[c.get(v_infoReport_122.get(),S("reportId"))?,c.get(v_infoReport_122.get(),S("data"))?])?);
if c.truth({let left=B(!c.truth(v_info_123.get()));if !c.truth(left){B(!c.eq(c.get(v_info_123.get(),S("vendorId"))?,c.load("m_hyperx_universal",super::m_hyperx_universal::init,"HYPERX_UNIVERSAL_VENDOR_ID")?))}else{left}}){{

return Err(c.new_(c.global("Error"),&[S("HyperX control interface returned invalid device information.")])?);
}}
store(&v_isWired_124,B(c.eq(c.get(c.get(this,S("product"))?,S("connectionType"))?,S("Wired"))));
store(&v_firmware_125,c.list(&[]));
if c.truth(c.get(v_info_123.get(),S("secondaryFirmware"))?){let _=c.method(v_firmware_125.get(),S("push"),&[c.concat(&[S("Mouse v"),c.get(v_info_123.get(),S("secondaryFirmware"))?,S("")])])?;}
if c.truth({let left=B(!c.truth(v_isWired_124.get()));if c.truth(left){c.get(v_info_123.get(),S("firmware"))?}else{left}}){let _=c.method(v_firmware_125.get(),S("push"),&[c.concat(&[S("Receiver v"),c.get(v_info_123.get(),S("firmware"))?,S("")])])?;}
store(&v_connReport_126,{if c.truth(v_isWired_124.get()){Null}else{c.wait(c.method(c.method(this,S("query"),&[c.get(c.load("m_hyperx_universal",super::m_hyperx_universal::init,"HYPERX_UNIVERSAL_CMD")?,S("CONNECTION"))?])?,S("catch"),&[c.func(v_callback_137,false,Some(this),&[])])?)?}});
store(&v_awake_127,{if c.truth(v_isWired_124.get()){B(true)}else{{if c.truth(v_connReport_126.get()){B(!c.eq(c.call(c.load("m_hyperx_universal",super::m_hyperx_universal::init,"hyperxUniversalDecodeConnection")?,U,&[c.get(v_connReport_126.get(),S("reportId"))?,c.get(v_connReport_126.get(),S("data"))?])?,B(false)))}else{B(true)}}}});
if c.truth(B(!c.truth(v_awake_127.get()))){{

return Ok(c.obj(&[(S("brand"),S("HyperX")),
(S("name"),c.get(c.get(this,S("product"))?,S("name"))?),
(S("ui"),c.obj(&[(S("family"),S("hyperx-universal")),
(S("defaultDisplayName"),c.get(c.get(this,S("product"))?,S("name"))?),
(S("receiverOnly"),B(true)),
(S("settingsReady"),B(false)),
(S("statusNote"),S("Move the mouse to wake it before changing settings.")),
(S("hideUnsupportedPollingRates"),B(true)),
(S("hideRippleControl"),B(true)),
(S("hideAdvancedLighting"),B(true))])),
(S("batteryPercent"),Null),
(S("batteryState"),S("Unknown")),
(S("dpi"),D(800.0)),
(S("dpiY"),D(800.0)),
(S("pollingRateHz"),D(1000.0)),
(S("supportedPollingRates"),c.get(this,S("supportedPollingRates"))?),
(S("activeProfile"),Null),
(S("connectionType"),S("Wireless")),
(S("connectionDetail"),S("2.4 GHz receiver")),
(S("liftOffDistance"),Null),
(S("supportedLiftOffDistances"),c.list(&[S("Low"),S("High")])),
(S("firmware"),v_firmware_125.get())]));
}}
store(&v_batteryReport_128,c.wait(c.method(c.method(this,S("query"),&[c.get(c.load("m_hyperx_universal",super::m_hyperx_universal::init,"HYPERX_UNIVERSAL_CMD")?,S("BATTERY"))?])?,S("catch"),&[c.func(v_callback_138,false,Some(this),&[])])?)?);
store(&v_battery_129,{if c.truth(v_batteryReport_128.get()){c.call(c.load("m_hyperx_universal",super::m_hyperx_universal::init,"hyperxUniversalDecodeBattery")?,U,&[c.get(v_batteryReport_128.get(),S("reportId"))?,c.get(v_batteryReport_128.get(),S("data"))?])?}else{Null}});
store(&v_dpiTable_130,c.wait(c.method(this,S("readDpiTable"),&[])?)?);
store(&v_sensor_131,c.wait(c.method(c.method(this,S("readSensor"),&[])?,S("catch"),&[c.func(v_callback_139,false,Some(this),&[])])?)?);
store(&v_brightness_132,{if c.truth(c.get(c.get(this,S("product"))?,S("hasLighting"))?){c.wait(c.method(c.method(this,S("readBrightness"),&[])?,S("catch"),&[c.func(v_callback_140,false,Some(this),&[])])?)?}else{Null}});
store(&v_lightingPreset_133,{if c.truth(c.get(c.get(this,S("product"))?,S("hasLighting"))?){c.wait(c.method(c.method(this,S("readLightingPreset"),&[])?,S("catch"),&[c.func(v_callback_141,false,Some(this),&[])])?)?}else{Null}});
store(&v_keyEntries_134,c.wait(c.method(c.method(this,S("readKeyEntries"),&[])?,S("catch"),&[c.func(v_callback_142,false,Some(this),&[])])?)?);
store(&v_buttons_135,{if c.truth(v_keyEntries_134.get()){c.call(c.load("m_hyperx_universal",super::m_hyperx_universal::init,"hyperxUniversalDecodeButtonMappings")?,U,&[v_keyEntries_134.get()])?}else{Null}});
store(&v_activeStage_136,{let left=c.get(c.get(v_dpiTable_130.get(),S("stages"))?,c.get(v_dpiTable_130.get(),S("activeStage"))?)?;if left.nil(){c.get(c.get(v_dpiTable_130.get(),S("stages"))?,D(0.0))?}else{left}});
return Ok(c.obj(&[(S("brand"),S("HyperX")),
(S("name"),c.get(c.get(this,S("product"))?,S("name"))?),
(S("ui"),c.obj(&[(S("family"),S("hyperx-universal")),
(S("defaultDisplayName"),c.get(c.get(this,S("product"))?,S("name"))?),
(S("settingsReady"),B(true)),
(S("valuesVerified"),B(true)),
(S("showAdvancedSection"),B(true)),
(S("hideUnsupportedPollingRates"),B(true)),
(S("hideMotionSync"),B(!c.truth(c.get(c.get(this,S("product"))?,S("hasMotionSync"))?))),
(S("hideRippleControl"),B(true)),
(S("hideAdvancedLighting"),B(true)),
(S("angleTuningRange"),c.obj(&[(S("min"),c.load("m_hyperx_universal",super::m_hyperx_universal::init,"HYPERX_UNIVERSAL_ANGLE_TUNE_MIN")?),
(S("max"),c.load("m_hyperx_universal",super::m_hyperx_universal::init,"HYPERX_UNIVERSAL_ANGLE_TUNE_MAX")?)])),
(S("dpiStageEditor"),c.obj(&[(S("maxStages"),c.get(c.get(this,S("product"))?,S("maxDpiStages"))?),
(S("countEditable"),B(true)),
(S("minDpi"),c.get(c.get(this,S("product"))?,S("dpiMin"))?),
(S("maxDpi"),c.get(c.get(this,S("product"))?,S("dpiMax"))?),
(S("stepDpi"),c.get(c.get(this,S("product"))?,S("dpiStep"))?)]))])),
(S("batteryPercent"),{let left='v_opt_143: {c.get({let optional=v_battery_129.get();if optional.nil(){break 'v_opt_143 U;}optional},S("percent"))?};if left.nil(){Null}else{left}}),
(S("batteryVoltageMv"),{let left='v_opt_144: {c.get({let optional=v_battery_129.get();if optional.nil(){break 'v_opt_144 U;}optional},S("voltageMv"))?};if left.nil(){Null}else{left}}),
(S("batteryState"),{let left='v_opt_145: {c.get({let optional=v_battery_129.get();if optional.nil(){break 'v_opt_145 U;}optional},S("state"))?};if left.nil(){S("Unknown")}else{left}}),
(S("lowBatteryWarning"),{let left='v_opt_146: {c.get({let optional=v_battery_129.get();if optional.nil(){break 'v_opt_146 U;}optional},S("lowBatteryWarning"))?};if left.nil(){Null}else{left}}),
(S("dpi"),c.get(v_activeStage_136.get(),S("dpi"))?),
(S("dpiY"),c.get(v_activeStage_136.get(),S("dpi"))?),
(S("dpiStages"),c.method(c.get(v_dpiTable_130.get(),S("stages"))?,S("map"),&[c.func(v_callback_147,false,Some(this),&[])])?),
(S("dpiStoredStages"),c.method(c.get(v_dpiTable_130.get(),S("storedStages"))?,S("map"),&[c.func(v_callback_149,false,Some(this),&[])])?),
(S("dpiStageColors"),c.method(c.get(v_dpiTable_130.get(),S("stages"))?,S("map"),&[c.func(v_callback_151,false,Some(this),&[])])?),
(S("activeDpiStage"),c.get(v_dpiTable_130.get(),S("activeStage"))?),
(S("pollingRateHz"),c.get(v_dpiTable_130.get(),S("pollingRateHz"))?),
(S("supportedPollingRates"),c.get(this,S("supportedPollingRates"))?),
(S("activeProfile"),Null),
(S("connectionType"),c.get(c.get(this,S("product"))?,S("connectionType"))?),
(S("connectionDetail"),c.get(c.get(this,S("product"))?,S("connectionDetail"))?),
(S("liftOffDistance"),{let left='v_opt_153: {c.get({let optional=v_sensor_131.get();if optional.nil(){break 'v_opt_153 U;}optional},S("liftOffDistance"))?};if left.nil(){Null}else{left}}),
(S("supportedLiftOffDistances"),c.list(&[S("Low"),S("High")])),
(S("angleSnapping"),{let left='v_opt_154: {c.get({let optional=v_sensor_131.get();if optional.nil(){break 'v_opt_154 U;}optional},S("angleSnapping"))?};if left.nil(){Null}else{left}}),
(S("angleTuning"),{if c.truth(v_sensor_131.get()){{if c.truth(c.get(v_sensor_131.get(),S("angleTuneEnable"))?){c.get(v_sensor_131.get(),S("angleTune"))?}else{D(0.0)}}}else{Null}}),
(S("motionSync"),{if c.truth(c.get(c.get(this,S("product"))?,S("hasMotionSync"))?){{let left='v_opt_155: {c.get({let optional=v_sensor_131.get();if optional.nil(){break 'v_opt_155 U;}optional},S("motionSync"))?};if left.nil(){Null}else{left}}}else{Null}}),
(S("lighting"),{if c.truth({let left=v_lightingPreset_133.get();if c.truth(left){B(!c.eq(v_brightness_132.get(),Null))}else{left}}){c.method(this,S("buildLightingStatus"),&[v_lightingPreset_133.get(),v_brightness_132.get()])?}else{U}}),
(S("buttonMappings"),'v_opt_156: {c.get({let optional=v_buttons_135.get();if optional.nil(){break 'v_opt_156 U;}optional},S("mappings"))?}),
(S("buttonOptions"),{if c.truth(v_buttons_135.get()){c.list(&{let mut v_v_157=Vec::new();v_v_157.extend(c.items(c.load("m_hyperx_universal",super::m_hyperx_universal::init,"HYPERX_UNIVERSAL_BUTTON_OPTIONS")?)?);v_v_157})}else{U}}),
(S("defaultButtonMappings"),{if c.truth(v_buttons_135.get()){{let v_obj_158=c.obj(&[]);c.copy(v_obj_158,c.load("m_hyperx_universal",super::m_hyperx_universal::init,"HYPERX_UNIVERSAL_DEFAULT_BUTTON_MAPPINGS")?)?;v_obj_158}}else{U}}),
(S("fixedButtons"),{if c.truth({let left=v_buttons_135.get();if c.truth(left){B(c.cmp(c.get(c.get(v_buttons_135.get(),S("fixedButtons"))?,S("length"))?,D(0.0))>0.0)}else{left}}){c.get(v_buttons_135.get(),S("fixedButtons"))?}else{U}}),
(S("firmware"),v_firmware_125.get())]));
}
Ok(U)
}
// HyperXUniversalHidClient_readStatus @ 251
fn v_HyperXUniversalHidClient_readStatus_120(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.method(this,S("enqueue"),&[c.func(v_callback_121,true,Some(this),&[])])?);
}
Ok(U)
}
// callback @ 380
fn v_callback_167(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(c.method(this,S("readDpiTable"),&[])?)
}
// HyperXUniversalHidClient_updateDpiTable @ 373
fn v_HyperXUniversalHidClient_updateDpiTable_159(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_mutate_160=Cell::new(U);
let v_matches_161=Cell::new(U);
let v_mismatchMessage_162=Cell::new(U);
store(&v_mutate_160,arg(args,0));
store(&v_matches_161,arg(args,1));
store(&v_mismatchMessage_162,arg(args,2));
{
let v_current_163=Cell::new(U);
let v_next_164=Cell::new(U);
let v_packet_165=Cell::new(U);
let v_confirmed_166=Cell::new(U);
store(&v_current_163,c.wait(c.method(this,S("readDpiTable"),&[])?)?);
store(&v_next_164,c.call(v_mutate_160.get(),U,&[v_current_163.get()])?);
store(&v_packet_165,c.call(c.load("m_hyperx_universal",super::m_hyperx_universal::init,"hyperxUniversalEncodeDpiTable")?,U,&[v_next_164.get(),c.load("m_hyperx_universal",super::m_hyperx_universal::init,"HYPERX_UNIVERSAL_ONBOARD_SLOT")?])?);
if c.truth(B(!c.truth(v_packet_165.get()))){return Err(c.new_(c.global("Error"),&[S("Failed to encode HyperX DPI table.")])?);}
let _=c.wait(c.method(this,S("write"),&[c.get(c.load("m_hyperx_universal",super::m_hyperx_universal::init,"HYPERX_UNIVERSAL_CMD")?,S("DPI_TABLE"))?,v_packet_165.get()])?)?;
store(&v_confirmed_166,c.wait(c.method(this,S("confirm"),&[c.func(v_callback_167,false,Some(this),&[]),v_matches_161.get()])?)?);
if c.truth(B(!c.truth(c.call(v_matches_161.get(),U,&[v_confirmed_166.get()])?))){return Err(c.new_(c.global("Error"),&[c.call(v_mismatchMessage_162.get(),U,&[v_confirmed_166.get()])?])?);}
return Ok(v_confirmed_166.get());
}
Ok(U)
}
// callback @ 389
fn v_callback_175(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_current_173=caps[0];
let v_dpi_169=caps[1];
let v_stage_176=Cell::new(U);
let v_i_177=Cell::new(U);
store(&v_stage_176,arg(args,0));
store(&v_i_177,arg(args,1));
Ok({if c.truth(B(c.eq(v_i_177.get(),c.get(c.val(v_current_173),S("activeStage"))?))){{let v_obj_178=c.obj(&[]);c.copy(v_obj_178,v_stage_176.get())?;
c.set(v_obj_178,S("dpi"),c.val(v_dpi_169))?;v_obj_178}}else{v_stage_176.get()}})
}
// callback @ 388
fn v_callback_172(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_dpi_169=caps[0];
let v_current_173=c.slot(U);
c.assign(v_current_173,arg(args,0));
{
let v_stages_174=Cell::new(U);
store(&v_stages_174,c.method(c.get(c.val(v_current_173),S("stages"))?,S("map"),&[c.func(v_callback_175,false,Some(this),&[v_current_173,v_dpi_169])])?);
return Ok(c.obj(&[(S("pollingRateHz"),c.get(c.val(v_current_173),S("pollingRateHz"))?),
(S("activeStage"),c.get(c.val(v_current_173),S("activeStage"))?),
(S("stages"),v_stages_174.get()),
(S("storedStages"),c.list(&{let mut v_v_179=Vec::new();v_v_179.extend(c.items(c.get(c.val(v_current_173),S("storedStages"))?)?);v_v_179})),
(S("enabledMask"),c.get(c.val(v_current_173),S("enabledMask"))?)]));
}
Ok(U)
}
// callback @ 397
fn v_callback_180(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_dpi_169=caps[0];
let v_table_181=Cell::new(U);
store(&v_table_181,arg(args,0));
Ok(B(c.eq('v_opt_182: {c.get({let optional=c.get(c.get(v_table_181.get(),S("stages"))?,c.get(v_table_181.get(),S("activeStage"))?)?;if optional.nil(){break 'v_opt_182 U;}optional},S("dpi"))?},c.val(v_dpi_169))))
}
// callback @ 397
fn v_callback_183(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_dpi_169=caps[0];
let v_table_184=Cell::new(U);
store(&v_table_184,arg(args,0));
Ok(c.concat(&[S("The mouse kept "),{let left='v_opt_185: {c.get({let optional=c.get(c.get(v_table_184.get(),S("stages"))?,c.get(v_table_184.get(),S("activeStage"))?)?;if optional.nil(){break 'v_opt_185 U;}optional},S("dpi"))?};if left.nil(){S("unknown")}else{left}},S(" DPI instead of "),c.val(v_dpi_169),S(".")]))
}
// callback @ 387
fn v_callback_170(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_dpi_169=caps[0];


{
let v_confirmed_171=Cell::new(U);
store(&v_confirmed_171,c.wait(c.method(this,S("updateDpiTable"),&[c.func(v_callback_172,false,Some(this),&[v_dpi_169]),c.func(v_callback_180,false,Some(this),&[v_dpi_169]),c.func(v_callback_183,false,Some(this),&[v_dpi_169])])?)?);
return Ok(c.get(c.get(c.get(v_confirmed_171.get(),S("stages"))?,c.get(v_confirmed_171.get(),S("activeStage"))?)?,S("dpi"))?);
}
Ok(U)
}
// HyperXUniversalHidClient_setDpi @ 385
fn v_HyperXUniversalHidClient_setDpi_168(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_dpi_169=c.slot(U);
c.assign(v_dpi_169,arg(args,0));
{

let _=c.method(this,S("validateDpi"),&[c.val(v_dpi_169)])?;
return Ok(c.method(this,S("enqueue"),&[c.func(v_callback_170,true,Some(this),&[v_dpi_169])])?);
}
Ok(U)
}
// callback @ 408
fn v_callback_194(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_stage_187=caps[0];
let v_dpi_188=caps[1];
let v_entry_195=Cell::new(U);
let v_i_196=Cell::new(U);
store(&v_entry_195,arg(args,0));
store(&v_i_196,arg(args,1));
Ok({if c.truth(B(c.eq(v_i_196.get(),c.val(v_stage_187)))){{let v_obj_197=c.obj(&[]);c.copy(v_obj_197,v_entry_195.get())?;
c.set(v_obj_197,S("dpi"),c.val(v_dpi_188))?;v_obj_197}}else{v_entry_195.get()}})
}
// callback @ 404
fn v_callback_191(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_stage_187=caps[0];
let v_dpi_188=caps[1];
let v_current_192=Cell::new(U);
store(&v_current_192,arg(args,0));
{
let v_stages_193=Cell::new(U);
if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[c.val(v_stage_187)])?));if !c.truth(left){B(c.cmp(c.val(v_stage_187),D(0.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(c.val(v_stage_187),c.get(c.get(v_current_192.get(),S("stages"))?,S("length"))?)>=0.0)}else{left}}){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("DPI stage "),c.add(c.val(v_stage_187),D(1.0)),S(" is out of range.")])])?);
}}
store(&v_stages_193,c.method(c.get(v_current_192.get(),S("stages"))?,S("map"),&[c.func(v_callback_194,false,Some(this),&[v_stage_187,v_dpi_188])])?);
return Ok(c.obj(&[(S("pollingRateHz"),c.get(v_current_192.get(),S("pollingRateHz"))?),
(S("activeStage"),c.get(v_current_192.get(),S("activeStage"))?),
(S("stages"),v_stages_193.get()),
(S("storedStages"),c.list(&{let mut v_v_198=Vec::new();v_v_198.extend(c.items(c.get(v_current_192.get(),S("storedStages"))?)?);v_v_198})),
(S("enabledMask"),c.get(v_current_192.get(),S("enabledMask"))?)]));
}
Ok(U)
}
// callback @ 416
fn v_callback_199(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_stage_187=caps[0];
let v_dpi_188=caps[1];
let v_table_200=Cell::new(U);
store(&v_table_200,arg(args,0));
Ok(B(c.eq('v_opt_201: {c.get({let optional=c.get(c.get(v_table_200.get(),S("stages"))?,c.val(v_stage_187))?;if optional.nil(){break 'v_opt_201 U;}optional},S("dpi"))?},c.val(v_dpi_188))))
}
// callback @ 416
fn v_callback_202(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_stage_187=caps[0];
let v_table_203=Cell::new(U);
store(&v_table_203,arg(args,0));
Ok(c.concat(&[S("The mouse kept stage "),c.add(c.val(v_stage_187),D(1.0)),S(" at "),{let left='v_opt_204: {c.get({let optional=c.get(c.get(v_table_203.get(),S("stages"))?,c.val(v_stage_187))?;if optional.nil(){break 'v_opt_204 U;}optional},S("dpi"))?};if left.nil(){S("unknown")}else{left}},S(" DPI.")]))
}
// callback @ 403
fn v_callback_189(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_stage_187=caps[0];
let v_dpi_188=caps[1];


{
let v_confirmed_190=Cell::new(U);
store(&v_confirmed_190,c.wait(c.method(this,S("updateDpiTable"),&[c.func(v_callback_191,false,Some(this),&[v_stage_187,v_dpi_188]),c.func(v_callback_199,false,Some(this),&[v_stage_187,v_dpi_188]),c.func(v_callback_202,false,Some(this),&[v_stage_187])])?)?);
return Ok(c.get(c.get(c.get(v_confirmed_190.get(),S("stages"))?,c.val(v_stage_187))?,S("dpi"))?);
}
Ok(U)
}
// HyperXUniversalHidClient_setDpiStageValue @ 401
fn v_HyperXUniversalHidClient_setDpiStageValue_186(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_stage_187=c.slot(U);
let v_dpi_188=c.slot(U);
c.assign(v_stage_187,arg(args,0));
c.assign(v_dpi_188,arg(args,1));
{

let _=c.method(this,S("validateDpi"),&[c.val(v_dpi_188)])?;
return Ok(c.method(this,S("enqueue"),&[c.func(v_callback_189,true,Some(this),&[v_stage_187,v_dpi_188])])?);
}
Ok(U)
}
// callback @ 430
fn v_callback_214(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_stage_206=caps[0];
let v_normalized_208=caps[1];
let v_entry_215=Cell::new(U);
let v_i_216=Cell::new(U);
store(&v_entry_215,arg(args,0));
store(&v_i_216,arg(args,1));
Ok({if c.truth(B(c.eq(v_i_216.get(),c.val(v_stage_206)))){{let v_obj_217=c.obj(&[]);c.copy(v_obj_217,v_entry_215.get())?;
c.set(v_obj_217,S("color"),c.val(v_normalized_208))?;v_obj_217}}else{v_entry_215.get()}})
}
// callback @ 426
fn v_callback_211(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_stage_206=caps[0];
let v_normalized_208=caps[1];
let v_current_212=Cell::new(U);
store(&v_current_212,arg(args,0));
{
let v_stages_213=Cell::new(U);
if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[c.val(v_stage_206)])?));if !c.truth(left){B(c.cmp(c.val(v_stage_206),D(0.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(c.val(v_stage_206),c.get(c.get(v_current_212.get(),S("stages"))?,S("length"))?)>=0.0)}else{left}}){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("DPI stage "),c.add(c.val(v_stage_206),D(1.0)),S(" is out of range.")])])?);
}}
store(&v_stages_213,c.method(c.get(v_current_212.get(),S("stages"))?,S("map"),&[c.func(v_callback_214,false,Some(this),&[v_stage_206,v_normalized_208])])?);
return Ok(c.obj(&[(S("pollingRateHz"),c.get(v_current_212.get(),S("pollingRateHz"))?),
(S("activeStage"),c.get(v_current_212.get(),S("activeStage"))?),
(S("stages"),v_stages_213.get()),
(S("storedStages"),c.list(&{let mut v_v_218=Vec::new();v_v_218.extend(c.items(c.get(v_current_212.get(),S("storedStages"))?)?);v_v_218})),
(S("enabledMask"),c.get(v_current_212.get(),S("enabledMask"))?)]));
}
Ok(U)
}
// callback @ 438
fn v_callback_219(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_stage_206=caps[0];
let v_normalized_208=caps[1];
let v_table_220=Cell::new(U);
store(&v_table_220,arg(args,0));
Ok(B(c.eq('v_opt_221: {c.get({let optional=c.get(c.get(v_table_220.get(),S("stages"))?,c.val(v_stage_206))?;if optional.nil(){break 'v_opt_221 U;}optional},S("color"))?},c.val(v_normalized_208))))
}
// callback @ 438
fn v_callback_222(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_stage_206=caps[0];
let v_normalized_208=caps[1];
let v_table_223=Cell::new(U);
store(&v_table_223,arg(args,0));
Ok(c.concat(&[S("The mouse kept stage "),c.add(c.val(v_stage_206),D(1.0)),S(" color "),{let left='v_opt_224: {c.get({let optional=c.get(c.get(v_table_223.get(),S("stages"))?,c.val(v_stage_206))?;if optional.nil(){break 'v_opt_224 U;}optional},S("color"))?};if left.nil(){S("unknown")}else{left}},S(" instead of "),c.val(v_normalized_208),S(".")]))
}
// callback @ 425
fn v_callback_209(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_stage_206=caps[0];
let v_normalized_208=caps[1];


{
let v_confirmed_210=Cell::new(U);
store(&v_confirmed_210,c.wait(c.method(this,S("updateDpiTable"),&[c.func(v_callback_211,false,Some(this),&[v_stage_206,v_normalized_208]),c.func(v_callback_219,false,Some(this),&[v_stage_206,v_normalized_208]),c.func(v_callback_222,false,Some(this),&[v_stage_206,v_normalized_208])])?)?);
return Ok(c.get(c.get(c.get(v_confirmed_210.get(),S("stages"))?,c.val(v_stage_206))?,S("color"))?);
}
Ok(U)
}
// HyperXUniversalHidClient_setDpiStageColor @ 420
fn v_HyperXUniversalHidClient_setDpiStageColor_205(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_stage_206=c.slot(U);
let v_color_207=Cell::new(U);
c.assign(v_stage_206,arg(args,0));
store(&v_color_207,arg(args,1));
{
let v_normalized_208=c.slot(U);
c.assign(v_normalized_208,c.method(c.method(v_color_207.get(),S("trim"),&[])?,S("toLowerCase"),&[])?);
if c.truth(B(!c.truth(c.call(c.load("m_hyperx_universal",super::m_hyperx_universal::init,"hyperxUniversalParseHexColor")?,U,&[c.val(v_normalized_208)])?))){{

return Ok(c.method(c.global("Promise"),S("reject"),&[c.new_(c.global("Error"),&[c.concat(&[S("Invalid hex color \""),v_color_207.get(),S("\".")])])?])?);
}}
return Ok(c.method(this,S("enqueue"),&[c.func(v_callback_209,true,Some(this),&[v_stage_206,v_normalized_208])])?);
}
Ok(U)
}
// callback @ 472
fn v_callback_244(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_stages_231=caps[0];
let v_entry_245=Cell::new(U);
let v_i_246=Cell::new(U);
store(&v_entry_245,arg(args,0));
store(&v_i_246,arg(args,1));
Ok({if c.truth(B(c.cmp(v_i_246.get(),c.get(c.val(v_stages_231),S("length"))?)<0.0)){c.get(c.val(v_stages_231),v_i_246.get())?}else{v_entry_245.get()}})
}
// callback @ 447
fn v_callback_229(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_count_226=caps[0];
let v_current_230=Cell::new(U);
store(&v_current_230,arg(args,0));
{
let v_stages_231=c.slot(U);
let v_fallbackDpi_232=Cell::new(U);
let v_storedStages_233=Cell::new(U);
let v_activeStage_234=Cell::new(U);
if c.truth(B(c.eq(c.val(v_count_226),c.get(c.get(v_current_230.get(),S("stages"))?,S("length"))?))){{

return Ok(c.obj(&[(S("pollingRateHz"),c.get(v_current_230.get(),S("pollingRateHz"))?),
(S("activeStage"),c.get(v_current_230.get(),S("activeStage"))?),
(S("stages"),c.list(&{let mut v_v_235=Vec::new();v_v_235.extend(c.items(c.get(v_current_230.get(),S("stages"))?)?);v_v_235})),
(S("storedStages"),c.list(&{let mut v_v_236=Vec::new();v_v_236.extend(c.items(c.get(v_current_230.get(),S("storedStages"))?)?);v_v_236})),
(S("enabledMask"),c.get(v_current_230.get(),S("enabledMask"))?)]));
}}
c.assign(v_stages_231,c.list(&[]));
store(&v_fallbackDpi_232,{let left='v_opt_237: {c.get({let optional=c.method(c.get(v_current_230.get(),S("stages"))?,S("at"),&[D(-c.num(D(1.0)))])?;if optional.nil(){break 'v_opt_237 U;}optional},S("dpi"))?};if left.nil(){D(800.0)}else{left}});
{let v_i_239=Cell::new(U);store(&v_i_239,D(0.0));'v_loop_238: while c.truth(B(c.cmp(v_i_239.get(),c.val(v_count_226))<0.0)){c.step()?;'v_loop_238_next: {{

if c.truth(B(c.cmp(v_i_239.get(),c.get(c.get(v_current_230.get(),S("stages"))?,S("length"))?)<0.0)){{

let _=c.method(c.val(v_stages_231),S("push"),&[c.get(c.get(v_current_230.get(),S("stages"))?,v_i_239.get())?])?;
}}else{{
let v_stored_240=Cell::new(U);
let v_dpi_241=Cell::new(U);
let v_color_242=Cell::new(U);
store(&v_stored_240,c.get(c.get(v_current_230.get(),S("storedStages"))?,v_i_239.get())?);
store(&v_dpi_241,{if c.truth({let left={let left=v_stored_240.get();if c.truth(left){B(c.cmp(c.get(v_stored_240.get(),S("dpi"))?,c.get(c.get(this,S("product"))?,S("dpiMin"))?)>=0.0)}else{left}};if c.truth(left){B(c.cmp(c.get(v_stored_240.get(),S("dpi"))?,c.get(c.get(this,S("product"))?,S("dpiMax"))?)<=0.0)}else{left}}){c.get(v_stored_240.get(),S("dpi"))?}else{v_fallbackDpi_232.get()}});
store(&v_color_242,{let left={let left='v_opt_243: {c.get({let optional=v_stored_240.get();if optional.nil(){break 'v_opt_243 U;}optional},S("color"))?};if left.nil(){c.get(c.load("m_drivers_hyperx_universal_hid",super::m_drivers_hyperx_universal_hid::init,"DEFAULT_STAGE_COLORS")?,v_i_239.get())?}else{left}};if left.nil(){S("#ffffff")}else{left}});
let _=c.method(c.val(v_stages_231),S("push"),&[c.obj(&[(S("dpi"),v_dpi_241.get()),
(S("color"),v_color_242.get())])])?;
}}
}}let _={let old=v_i_239.get();let new=c.add(old,D(1.0));store(&v_i_239,new);new};}}
store(&v_storedStages_233,c.method(c.get(v_current_230.get(),S("storedStages"))?,S("map"),&[c.func(v_callback_244,false,Some(this),&[v_stages_231])])?);
store(&v_activeStage_234,c.method(c.global("Math"),S("min"),&[c.get(v_current_230.get(),S("activeStage"))?,D(c.num(c.val(v_count_226))-c.num(D(1.0)))])?);
return Ok(c.obj(&[(S("pollingRateHz"),c.get(v_current_230.get(),S("pollingRateHz"))?),
(S("activeStage"),v_activeStage_234.get()),
(S("stages"),c.val(v_stages_231)),
(S("storedStages"),v_storedStages_233.get())]));
}
Ok(U)
}
// callback @ 480
fn v_callback_247(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_count_226=caps[0];
let v_table_248=Cell::new(U);
store(&v_table_248,arg(args,0));
Ok(B(c.eq(c.get(c.get(v_table_248.get(),S("stages"))?,S("length"))?,c.val(v_count_226))))
}
// callback @ 480
fn v_callback_249(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_count_226=caps[0];
let v_table_250=Cell::new(U);
store(&v_table_250,arg(args,0));
Ok(c.concat(&[S("The mouse kept "),c.get(c.get(v_table_250.get(),S("stages"))?,S("length"))?,S(" DPI stages instead of "),c.val(v_count_226),S(".")]))
}
// callback @ 446
fn v_callback_227(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_count_226=caps[0];


{
let v_confirmed_228=Cell::new(U);
store(&v_confirmed_228,c.wait(c.method(this,S("updateDpiTable"),&[c.func(v_callback_229,false,Some(this),&[v_count_226]),c.func(v_callback_247,false,Some(this),&[v_count_226]),c.func(v_callback_249,false,Some(this),&[v_count_226])])?)?);
return Ok(c.get(c.get(v_confirmed_228.get(),S("stages"))?,S("length"))?);
}
Ok(U)
}
// HyperXUniversalHidClient_setDpiStageCount @ 442
fn v_HyperXUniversalHidClient_setDpiStageCount_225(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_count_226=c.slot(U);
c.assign(v_count_226,arg(args,0));
{

if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[c.val(v_count_226)])?));if !c.truth(left){B(c.cmp(c.val(v_count_226),D(1.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(c.val(v_count_226),c.get(c.get(this,S("product"))?,S("maxDpiStages"))?)>0.0)}else{left}}){{

return Ok(c.method(c.global("Promise"),S("reject"),&[c.new_(c.global("Error"),&[c.concat(&[S(""),c.get(c.get(this,S("product"))?,S("name"))?,S(" supports 1–"),c.get(c.get(this,S("product"))?,S("maxDpiStages"))?,S(" DPI stages.")])])?])?);
}}
return Ok(c.method(this,S("enqueue"),&[c.func(v_callback_227,true,Some(this),&[v_count_226])])?);
}
Ok(U)
}
// callback @ 486
fn v_callback_255(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_stage_252=caps[0];
let v_current_256=Cell::new(U);
store(&v_current_256,arg(args,0));
{

if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[c.val(v_stage_252)])?));if !c.truth(left){B(c.cmp(c.val(v_stage_252),D(0.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(c.val(v_stage_252),c.get(c.get(v_current_256.get(),S("stages"))?,S("length"))?)>=0.0)}else{left}}){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("DPI stage "),c.add(c.val(v_stage_252),D(1.0)),S(" is out of range.")])])?);
}}
return Ok(c.obj(&[(S("pollingRateHz"),c.get(v_current_256.get(),S("pollingRateHz"))?),
(S("activeStage"),c.val(v_stage_252)),
(S("stages"),c.list(&{let mut v_v_257=Vec::new();v_v_257.extend(c.items(c.get(v_current_256.get(),S("stages"))?)?);v_v_257})),
(S("storedStages"),c.list(&{let mut v_v_258=Vec::new();v_v_258.extend(c.items(c.get(v_current_256.get(),S("storedStages"))?)?);v_v_258})),
(S("enabledMask"),c.get(v_current_256.get(),S("enabledMask"))?)]));
}
Ok(U)
}
// callback @ 497
fn v_callback_259(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_stage_252=caps[0];
let v_table_260=Cell::new(U);
store(&v_table_260,arg(args,0));
Ok(B(c.eq(c.get(v_table_260.get(),S("activeStage"))?,c.val(v_stage_252))))
}
// callback @ 497
fn v_callback_261(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_stage_252=caps[0];
let v_table_262=Cell::new(U);
store(&v_table_262,arg(args,0));
Ok(c.concat(&[S("The mouse kept active stage "),c.add(c.get(v_table_262.get(),S("activeStage"))?,D(1.0)),S(" instead of "),c.add(c.val(v_stage_252),D(1.0)),S(".")]))
}
// callback @ 485
fn v_callback_253(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_stage_252=caps[0];


{
let v_confirmed_254=Cell::new(U);
store(&v_confirmed_254,c.wait(c.method(this,S("updateDpiTable"),&[c.func(v_callback_255,false,Some(this),&[v_stage_252]),c.func(v_callback_259,false,Some(this),&[v_stage_252]),c.func(v_callback_261,false,Some(this),&[v_stage_252])])?)?);
return Ok(c.get(v_confirmed_254.get(),S("activeStage"))?);
}
Ok(U)
}
// HyperXUniversalHidClient_setActiveDpiStage @ 484
fn v_HyperXUniversalHidClient_setActiveDpiStage_251(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_stage_252=c.slot(U);
c.assign(v_stage_252,arg(args,0));
{

return Ok(c.method(this,S("enqueue"),&[c.func(v_callback_253,true,Some(this),&[v_stage_252])])?);
}
Ok(U)
}
// callback @ 506
fn v_callback_267(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_rate_264=caps[0];
let v_current_268=Cell::new(U);
store(&v_current_268,arg(args,0));
Ok(c.obj(&[(S("pollingRateHz"),c.val(v_rate_264)),
(S("activeStage"),c.get(v_current_268.get(),S("activeStage"))?),
(S("stages"),c.list(&{let mut v_v_269=Vec::new();v_v_269.extend(c.items(c.get(v_current_268.get(),S("stages"))?)?);v_v_269})),
(S("storedStages"),c.list(&{let mut v_v_270=Vec::new();v_v_270.extend(c.items(c.get(v_current_268.get(),S("storedStages"))?)?);v_v_270})),
(S("enabledMask"),c.get(v_current_268.get(),S("enabledMask"))?)]))
}
// callback @ 512
fn v_callback_271(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_rate_264=caps[0];
let v_table_272=Cell::new(U);
store(&v_table_272,arg(args,0));
Ok(B(c.eq(c.get(v_table_272.get(),S("pollingRateHz"))?,c.val(v_rate_264))))
}
// callback @ 512
fn v_callback_273(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_rate_264=caps[0];
let v_table_274=Cell::new(U);
store(&v_table_274,arg(args,0));
Ok(c.concat(&[S("The mouse kept "),c.get(v_table_274.get(),S("pollingRateHz"))?,S(" Hz instead of "),c.val(v_rate_264),S(" Hz.")]))
}
// callback @ 505
fn v_callback_265(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_rate_264=caps[0];


{
let v_confirmed_266=Cell::new(U);
store(&v_confirmed_266,c.wait(c.method(this,S("updateDpiTable"),&[c.func(v_callback_267,false,Some(this),&[v_rate_264]),c.func(v_callback_271,false,Some(this),&[v_rate_264]),c.func(v_callback_273,false,Some(this),&[v_rate_264])])?)?);
return Ok(c.get(v_confirmed_266.get(),S("pollingRateHz"))?);
}
Ok(U)
}
// HyperXUniversalHidClient_setPollingRate @ 501
fn v_HyperXUniversalHidClient_setPollingRate_263(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_rate_264=c.slot(U);
c.assign(v_rate_264,arg(args,0));
{

if c.truth(B(!c.truth(c.method(c.get(c.get(this,S("product"))?,S("pollingRates"))?,S("includes"),&[c.val(v_rate_264)])?))){{

return Ok(c.method(c.global("Promise"),S("reject"),&[c.new_(c.global("Error"),&[c.concat(&[S(""),c.get(c.get(this,S("product"))?,S("name"))?,S(" supports "),c.method(c.get(c.get(this,S("product"))?,S("pollingRates"))?,S("join"),&[S(", ")])?,S(" Hz.")])])?])?);
}}
return Ok(c.method(this,S("enqueue"),&[c.func(v_callback_265,true,Some(this),&[v_rate_264])])?);
}
Ok(U)
}
// callback @ 523
fn v_callback_282(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(c.method(this,S("readSensor"),&[])?)
}
// HyperXUniversalHidClient_updateSensor @ 519
fn v_HyperXUniversalHidClient_updateSensor_275(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_mutate_276=Cell::new(U);
let v_matches_277=Cell::new(U);
let v_mismatchMessage_278=Cell::new(U);
store(&v_mutate_276,arg(args,0));
store(&v_matches_277,arg(args,1));
store(&v_mismatchMessage_278,arg(args,2));
{
let v_current_279=Cell::new(U);
let v_next_280=Cell::new(U);
let v_confirmed_281=Cell::new(U);
store(&v_current_279,c.wait(c.method(this,S("readSensor"),&[])?)?);
store(&v_next_280,c.call(v_mutate_276.get(),U,&[v_current_279.get()])?);
let _=c.wait(c.method(this,S("write"),&[c.get(c.load("m_hyperx_universal",super::m_hyperx_universal::init,"HYPERX_UNIVERSAL_CMD")?,S("SENSOR"))?,c.call(c.load("m_hyperx_universal",super::m_hyperx_universal::init,"hyperxUniversalEncodeSensor")?,U,&[v_next_280.get(),c.load("m_hyperx_universal",super::m_hyperx_universal::init,"HYPERX_UNIVERSAL_ONBOARD_SLOT")?])?])?)?;
store(&v_confirmed_281,c.wait(c.method(this,S("confirm"),&[c.func(v_callback_282,false,Some(this),&[]),v_matches_277.get()])?)?);
if c.truth(B(!c.truth(c.call(v_matches_277.get(),U,&[v_confirmed_281.get()])?))){return Err(c.new_(c.global("Error"),&[c.call(v_mismatchMessage_278.get(),U,&[v_confirmed_281.get()])?])?);}
return Ok(v_confirmed_281.get());
}
Ok(U)
}
// callback @ 534
fn v_callback_287(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_target_285=caps[0];
let v_current_288=Cell::new(U);
store(&v_current_288,arg(args,0));
Ok({let v_obj_289=c.obj(&[]);c.copy(v_obj_289,v_current_288.get())?;
c.set(v_obj_289,S("liftOffDistance"),c.val(v_target_285))?;v_obj_289})
}
// callback @ 534
fn v_callback_290(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_target_285=caps[0];
let v_sensor_291=Cell::new(U);
store(&v_sensor_291,arg(args,0));
Ok(B(c.eq(c.get(v_sensor_291.get(),S("liftOffDistance"))?,c.val(v_target_285))))
}
// callback @ 534
fn v_callback_292(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_target_285=caps[0];
let v_sensor_293=Cell::new(U);
store(&v_sensor_293,arg(args,0));
Ok(c.concat(&[S("The mouse kept "),c.get(v_sensor_293.get(),S("liftOffDistance"))?,S(" lift-off distance instead of "),c.val(v_target_285),S(".")]))
}
// callback @ 533
fn v_callback_286(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_target_285=caps[0];


{

let _=c.wait(c.method(this,S("updateSensor"),&[c.func(v_callback_287,false,Some(this),&[v_target_285]),c.func(v_callback_290,false,Some(this),&[v_target_285]),c.func(v_callback_292,false,Some(this),&[v_target_285])])?)?;
}
Ok(U)
}
// HyperXUniversalHidClient_setLiftOffDistance @ 528
fn v_HyperXUniversalHidClient_setLiftOffDistance_283(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_value_284=Cell::new(U);
store(&v_value_284,arg(args,0));
{
let v_target_285=c.slot(U);
if c.truth({let left=B(!c.eq(v_value_284.get(),S("Low")));if c.truth(left){B(!c.eq(v_value_284.get(),S("High")))}else{left}}){{

return Ok(c.method(c.global("Promise"),S("reject"),&[c.new_(c.global("Error"),&[c.concat(&[S(""),c.get(c.get(this,S("product"))?,S("name"))?,S(" supports Low (1 mm) or High (2 mm) lift-off distance.")])])?])?);
}}
c.assign(v_target_285,v_value_284.get());
return Ok(c.method(this,S("enqueue"),&[c.func(v_callback_286,true,Some(this),&[v_target_285])])?);
}
Ok(U)
}
// callback @ 539
fn v_callback_297(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_enabled_295=caps[0];
let v_current_298=Cell::new(U);
store(&v_current_298,arg(args,0));
Ok({let v_obj_299=c.obj(&[]);c.copy(v_obj_299,v_current_298.get())?;
c.set(v_obj_299,S("angleSnapping"),c.val(v_enabled_295))?;v_obj_299})
}
// callback @ 539
fn v_callback_300(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_enabled_295=caps[0];
let v_sensor_301=Cell::new(U);
store(&v_sensor_301,arg(args,0));
Ok(B(c.eq(c.get(v_sensor_301.get(),S("angleSnapping"))?,c.val(v_enabled_295))))
}
// callback @ 539
fn v_callback_302(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_enabled_295=caps[0];
let v_sensor_303=Cell::new(U);
store(&v_sensor_303,arg(args,0));
Ok(c.concat(&[S("The mouse kept angle snapping "),{if c.truth(c.get(v_sensor_303.get(),S("angleSnapping"))?){S("on")}else{S("off")}},S(" instead of "),{if c.truth(c.val(v_enabled_295)){S("on")}else{S("off")}},S(".")]))
}
// callback @ 538
fn v_callback_296(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_enabled_295=caps[0];


{

let _=c.wait(c.method(this,S("updateSensor"),&[c.func(v_callback_297,false,Some(this),&[v_enabled_295]),c.func(v_callback_300,false,Some(this),&[v_enabled_295]),c.func(v_callback_302,false,Some(this),&[v_enabled_295])])?)?;
}
Ok(U)
}
// HyperXUniversalHidClient_setAngleSnapping @ 537
fn v_HyperXUniversalHidClient_setAngleSnapping_294(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_enabled_295=c.slot(U);
c.assign(v_enabled_295,arg(args,0));
{

return Ok(c.method(this,S("enqueue"),&[c.func(v_callback_296,true,Some(this),&[v_enabled_295])])?);
}
Ok(U)
}
// callback @ 547
fn v_callback_307(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_enabled_305=caps[0];
let v_current_308=Cell::new(U);
store(&v_current_308,arg(args,0));
Ok({let v_obj_309=c.obj(&[]);c.copy(v_obj_309,v_current_308.get())?;
c.set(v_obj_309,S("motionSync"),c.val(v_enabled_305))?;v_obj_309})
}
// callback @ 547
fn v_callback_310(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_enabled_305=caps[0];
let v_sensor_311=Cell::new(U);
store(&v_sensor_311,arg(args,0));
Ok(B(c.eq(c.get(v_sensor_311.get(),S("motionSync"))?,c.val(v_enabled_305))))
}
// callback @ 547
fn v_callback_312(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_enabled_305=caps[0];
let v_sensor_313=Cell::new(U);
store(&v_sensor_313,arg(args,0));
Ok(c.concat(&[S("The mouse kept Motion Sync "),{if c.truth(c.get(v_sensor_313.get(),S("motionSync"))?){S("on")}else{S("off")}},S(" instead of "),{if c.truth(c.val(v_enabled_305)){S("on")}else{S("off")}},S(".")]))
}
// callback @ 546
fn v_callback_306(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_enabled_305=caps[0];


{

let _=c.wait(c.method(this,S("updateSensor"),&[c.func(v_callback_307,false,Some(this),&[v_enabled_305]),c.func(v_callback_310,false,Some(this),&[v_enabled_305]),c.func(v_callback_312,false,Some(this),&[v_enabled_305])])?)?;
}
Ok(U)
}
// HyperXUniversalHidClient_setMotionSync @ 542
fn v_HyperXUniversalHidClient_setMotionSync_304(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_enabled_305=c.slot(U);
c.assign(v_enabled_305,arg(args,0));
{

if c.truth(B(!c.truth(c.get(c.get(this,S("product"))?,S("hasMotionSync"))?))){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S(""),c.get(c.get(this,S("product"))?,S("name"))?,S(" does not support Motion Sync.")])])?);
}}
return Ok(c.method(this,S("enqueue"),&[c.func(v_callback_306,true,Some(this),&[v_enabled_305])])?);
}
Ok(U)
}
// callback @ 558
fn v_callback_319(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_degrees_315=caps[0];
let v_enabled_317=caps[1];
let v_current_320=Cell::new(U);
store(&v_current_320,arg(args,0));
Ok({let v_obj_321=c.obj(&[]);c.copy(v_obj_321,v_current_320.get())?;
c.set(v_obj_321,S("angleTune"),c.val(v_degrees_315))?;
c.set(v_obj_321,S("angleTuneEnable"),c.val(v_enabled_317))?;v_obj_321})
}
// callback @ 558
fn v_callback_322(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_degrees_315=caps[0];
let v_sensor_323=Cell::new(U);
store(&v_sensor_323,arg(args,0));
Ok(B(c.eq({if c.truth(c.get(v_sensor_323.get(),S("angleTuneEnable"))?){c.get(v_sensor_323.get(),S("angleTune"))?}else{D(0.0)}},c.val(v_degrees_315))))
}
// callback @ 558
fn v_callback_324(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_degrees_315=caps[0];
let v_sensor_325=Cell::new(U);
store(&v_sensor_325,arg(args,0));
Ok(c.concat(&[S("The mouse kept angle tuning at "),{if c.truth(c.get(v_sensor_325.get(),S("angleTuneEnable"))?){c.get(v_sensor_325.get(),S("angleTune"))?}else{D(0.0)}},S("° instead of "),c.val(v_degrees_315),S("°.")]))
}
// callback @ 556
fn v_callback_316(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_degrees_315=caps[0];


{
let v_enabled_317=c.slot(U);
let v_confirmed_318=Cell::new(U);
c.assign(v_enabled_317,B(!c.eq(c.val(v_degrees_315),D(0.0))));
store(&v_confirmed_318,c.wait(c.method(this,S("updateSensor"),&[c.func(v_callback_319,false,Some(this),&[v_degrees_315,v_enabled_317]),c.func(v_callback_322,false,Some(this),&[v_degrees_315]),c.func(v_callback_324,false,Some(this),&[v_degrees_315])])?)?);
return Ok({if c.truth(c.get(v_confirmed_318.get(),S("angleTuneEnable"))?){c.get(v_confirmed_318.get(),S("angleTune"))?}else{D(0.0)}});
}
Ok(U)
}
// HyperXUniversalHidClient_setAngleTuning @ 550
fn v_HyperXUniversalHidClient_setAngleTuning_314(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_degrees_315=c.slot(U);
c.assign(v_degrees_315,arg(args,0));
{

if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[c.val(v_degrees_315)])?));if !c.truth(left){B(c.cmp(c.val(v_degrees_315),c.load("m_hyperx_universal",super::m_hyperx_universal::init,"HYPERX_UNIVERSAL_ANGLE_TUNE_MIN")?)<0.0)}else{left}};if !c.truth(left){B(c.cmp(c.val(v_degrees_315),c.load("m_hyperx_universal",super::m_hyperx_universal::init,"HYPERX_UNIVERSAL_ANGLE_TUNE_MAX")?)>0.0)}else{left}}){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S(""),c.get(c.get(this,S("product"))?,S("name"))?,S(" angle tuning must be an integer between "),c.load("m_hyperx_universal",super::m_hyperx_universal::init,"HYPERX_UNIVERSAL_ANGLE_TUNE_MIN")?,S("° and "),c.load("m_hyperx_universal",super::m_hyperx_universal::init,"HYPERX_UNIVERSAL_ANGLE_TUNE_MAX")?,S("°.")])])?);
}}
return Ok(c.method(this,S("enqueue"),&[c.func(v_callback_316,true,Some(this),&[v_degrees_315])])?);
}
Ok(U)
}
// callback @ 569
fn v_callback_331(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_rep_332=Cell::new(U);
store(&v_rep_332,c.wait(c.method(this,S("query"),&[c.get(c.load("m_hyperx_universal",super::m_hyperx_universal::init,"HYPERX_UNIVERSAL_CMD")?,S("BATTERY"))?])?)?);
return Ok({let left='v_opt_333: {c.get({let optional=c.call(c.load("m_hyperx_universal",super::m_hyperx_universal::init,"hyperxUniversalDecodeBattery")?,U,&[c.get(v_rep_332.get(),S("reportId"))?,c.get(v_rep_332.get(),S("data"))?])?;if optional.nil(){break 'v_opt_333 U;}optional},S("lowBatteryWarning"))?};if left.nil(){Null}else{left}});
}
Ok(U)
}
// callback @ 572
fn v_callback_334(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_percent_327=caps[0];
let v_val_335=Cell::new(U);
store(&v_val_335,arg(args,0));
Ok(B(c.eq(v_val_335.get(),c.val(v_percent_327))))
}
// callback @ 567
fn v_callback_329(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_packet_328=caps[0];
let v_percent_327=caps[1];


{
let v_confirmed_330=Cell::new(U);
let _=c.wait(c.method(this,S("write"),&[c.get(c.load("m_hyperx_universal",super::m_hyperx_universal::init,"HYPERX_UNIVERSAL_CMD")?,S("BATTERY_ALERT"))?,c.val(v_packet_328)])?)?;
store(&v_confirmed_330,c.wait(c.method(this,S("confirm"),&[c.func(v_callback_331,true,Some(this),&[]),c.func(v_callback_334,false,Some(this),&[v_percent_327])])?)?);
if c.truth(B(!c.eq(v_confirmed_330.get(),c.val(v_percent_327)))){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("The mouse kept low-battery warning at "),{let left=v_confirmed_330.get();if left.nil(){S("unknown")}else{left}},S("% instead of "),c.val(v_percent_327),S("%.")])])?);
}}
return Ok(v_confirmed_330.get());
}
Ok(U)
}
// HyperXUniversalHidClient_setLowBatteryWarning @ 562
fn v_HyperXUniversalHidClient_setLowBatteryWarning_326(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_percent_327=c.slot(U);
c.assign(v_percent_327,arg(args,0));
{
let v_packet_328=c.slot(U);
c.assign(v_packet_328,c.call(c.load("m_hyperx_universal",super::m_hyperx_universal::init,"hyperxUniversalEncodeBatteryAlert")?,U,&[c.val(v_percent_327),B(true)])?);
if c.truth(B(!c.truth(c.val(v_packet_328)))){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S(""),c.get(c.get(this,S("product"))?,S("name"))?,S(" low-battery warning must be "),c.load("m_hyperx_universal",super::m_hyperx_universal::init,"HYPERX_UNIVERSAL_BATTERY_ALERT_MIN")?,S("–"),c.load("m_hyperx_universal",super::m_hyperx_universal::init,"HYPERX_UNIVERSAL_BATTERY_ALERT_MAX")?,S("%.")])])?);
}}
return Ok(c.method(this,S("enqueue"),&[c.func(v_callback_329,true,Some(this),&[v_packet_328,v_percent_327])])?);
}
Ok(U)
}
// callback @ 616
fn v_callback_352(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_mode_338=caps[0];
let v_usesColor_344=caps[1];
let v_expectedColor_347=caps[2];
let v_usesSpeed_345=caps[3];
let v_expectedSpeed_348=caps[4];
let v_preset_353=Cell::new(U);
store(&v_preset_353,arg(args,0));
{

if c.truth(B(!c.eq(c.get(v_preset_353.get(),S("mode"))?,c.val(v_mode_338)))){return Ok(B(false));}
if c.truth({let left=c.val(v_usesColor_344);if c.truth(left){B(!c.eq(c.get(v_preset_353.get(),S("color"))?,c.val(v_expectedColor_347)))}else{left}}){return Ok(B(false));}
if c.truth({let left=c.val(v_usesSpeed_345);if c.truth(left){B(!c.eq(c.get(v_preset_353.get(),S("speed"))?,c.val(v_expectedSpeed_348)))}else{left}}){return Ok(B(false));}
return Ok(B(true));
}
Ok(U)
}
// callback @ 625
fn v_callback_354(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(c.method(this,S("readLightingPreset"),&[])?)
}
// callback @ 636
fn v_callback_355(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(c.method(this,S("readBrightness"),&[])?)
}
// callback @ 636
fn v_callback_356(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_expectedBrightness_343=caps[0];
let v_val_357=Cell::new(U);
store(&v_val_357,arg(args,0));
Ok(B(c.eq(v_val_357.get(),c.val(v_expectedBrightness_343))))
}
// callback @ 590
fn v_callback_339(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_mode_338=caps[0];
let v_lighting_337=caps[1];


{
let v_currentBrightness_340=Cell::new(U);
let v_targetBrightness_341=Cell::new(U);
let v_wroteBrightness_342=Cell::new(U);
let v_expectedBrightness_343=c.slot(U);
let v_usesColor_344=c.slot(U);
let v_usesSpeed_345=c.slot(U);
let v_expectedRgb_346=Cell::new(U);
let v_expectedColor_347=c.slot(U);
let v_expectedSpeed_348=c.slot(U);
let v_presetMatches_349=Cell::new(U);
let v_confirmedPreset_350=Cell::new(U);
let v_confirmedBrightness_351=Cell::new(U);
store(&v_currentBrightness_340,c.wait(c.method(this,S("readBrightness"),&[])?)?);
store(&v_targetBrightness_341,{if c.truth(B(c.eq(c.val(v_mode_338),S("Off")))){v_currentBrightness_340.get()}else{{if c.truth(B(!c.loose(c.get(c.val(v_lighting_337),S("brightness"))?,Null))){c.method(c.global("Math"),S("max"),&[D(0.0),c.method(c.global("Math"),S("min"),&[D(100.0),c.method(c.global("Math"),S("round"),&[c.get(c.val(v_lighting_337),S("brightness"))?])?])?])?}else{{if c.truth(B(c.eq(v_currentBrightness_340.get(),D(0.0)))){D(100.0)}else{v_currentBrightness_340.get()}}}}}});
store(&v_wroteBrightness_342,{let left=B(!c.eq(c.val(v_mode_338),S("Off")));if c.truth(left){B(!c.eq(v_targetBrightness_341.get(),v_currentBrightness_340.get()))}else{left}});
c.assign(v_expectedBrightness_343,c.call(c.load("m_hyperx_universal",super::m_hyperx_universal::init,"hyperxUniversalBrightnessRawToPercent")?,U,&[c.call(c.load("m_hyperx_universal",super::m_hyperx_universal::init,"hyperxUniversalPercentToBrightnessRaw")?,U,&[v_targetBrightness_341.get()])?])?);
if c.truth(v_wroteBrightness_342.get()){{

let _=c.wait(c.method(this,S("write"),&[c.get(c.load("m_hyperx_universal",super::m_hyperx_universal::init,"HYPERX_UNIVERSAL_CMD")?,S("BRIGHTNESS"))?,c.call(c.load("m_hyperx_universal",super::m_hyperx_universal::init,"hyperxUniversalEncodeBrightness")?,U,&[v_targetBrightness_341.get(),c.load("m_hyperx_universal",super::m_hyperx_universal::init,"HYPERX_UNIVERSAL_ONBOARD_SLOT")?])?,c.obj(&[(S("requireAck"),B(false))])])?)?;
}}
let _=c.wait(c.method(this,S("write"),&[c.get(c.load("m_hyperx_universal",super::m_hyperx_universal::init,"HYPERX_UNIVERSAL_CMD")?,S("LIGHTING_PRESET"))?,c.call(c.load("m_hyperx_universal",super::m_hyperx_universal::init,"hyperxUniversalEncodeLighting")?,U,&[c.obj(&[(S("mode"),c.val(v_mode_338)),
(S("color"),c.get(c.val(v_lighting_337),S("color"))?),
(S("speed"),c.get(c.val(v_lighting_337),S("speed"))?)]),c.load("m_hyperx_universal",super::m_hyperx_universal::init,"HYPERX_UNIVERSAL_ONBOARD_SLOT")?])?])?)?;
c.assign(v_usesColor_344,{let left={let left=B(c.eq(c.val(v_mode_338),S("Static")));if !c.truth(left){B(c.eq(c.val(v_mode_338),S("Breathing single")))}else{left}};if !c.truth(left){B(c.eq(c.val(v_mode_338),S("Reactive")))}else{left}});
c.assign(v_usesSpeed_345,{let left={let left={let left=B(c.eq(c.val(v_mode_338),S("Breathing single")));if !c.truth(left){B(c.eq(c.val(v_mode_338),S("Wave")))}else{left}};if !c.truth(left){B(c.eq(c.val(v_mode_338),S("Cycling")))}else{left}};if !c.truth(left){B(c.eq(c.val(v_mode_338),S("Reactive")))}else{left}});
store(&v_expectedRgb_346,{let left={if c.truth(c.get(c.val(v_lighting_337),S("color"))?){c.call(c.load("m_hyperx_universal",super::m_hyperx_universal::init,"hyperxUniversalParseHexColor")?,U,&[c.get(c.val(v_lighting_337),S("color"))?])?}else{Null}};if left.nil(){c.list(&[D(255.0),D(0.0),D(0.0)])}else{left}});
c.assign(v_expectedColor_347,c.call(c.load("m_hyperx_universal",super::m_hyperx_universal::init,"hyperxUniversalFormatHexColor")?,U,&[c.get(v_expectedRgb_346.get(),D(0.0))?,c.get(v_expectedRgb_346.get(),D(1.0))?,c.get(v_expectedRgb_346.get(),D(2.0))?])?);
c.assign(v_expectedSpeed_348,c.call(c.load("m_hyperx_universal",super::m_hyperx_universal::init,"hyperxUniversalDurationToSpeed")?,U,&[c.call(c.load("m_hyperx_universal",super::m_hyperx_universal::init,"hyperxUniversalSpeedToDuration")?,U,&[{let left=c.get(c.val(v_lighting_337),S("speed"))?;if left.nil(){D(4.0)}else{left}}])?])?);
store(&v_presetMatches_349,c.func(v_callback_352,false,Some(this),&[v_mode_338,v_usesColor_344,v_expectedColor_347,v_usesSpeed_345,v_expectedSpeed_348]));
store(&v_confirmedPreset_350,c.wait(c.method(this,S("confirm"),&[c.func(v_callback_354,false,Some(this),&[]),v_presetMatches_349.get()])?)?);
if c.truth(B(!c.eq(c.get(v_confirmedPreset_350.get(),S("mode"))?,c.val(v_mode_338)))){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("The mouse kept lighting mode \""),c.get(v_confirmedPreset_350.get(),S("mode"))?,S("\" instead of \""),c.val(v_mode_338),S("\".")])])?);
}}
if c.truth({let left=c.val(v_usesColor_344);if c.truth(left){B(!c.eq(c.get(v_confirmedPreset_350.get(),S("color"))?,c.val(v_expectedColor_347)))}else{left}}){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("The mouse kept lighting color \""),c.get(v_confirmedPreset_350.get(),S("color"))?,S("\" instead of \""),c.val(v_expectedColor_347),S("\".")])])?);
}}
if c.truth({let left=c.val(v_usesSpeed_345);if c.truth(left){B(!c.eq(c.get(v_confirmedPreset_350.get(),S("speed"))?,c.val(v_expectedSpeed_348)))}else{left}}){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("The mouse kept lighting speed "),c.get(v_confirmedPreset_350.get(),S("speed"))?,S(" instead of "),c.val(v_expectedSpeed_348),S(".")])])?);
}}
store(&v_confirmedBrightness_351,{if c.truth(v_wroteBrightness_342.get()){c.wait(c.method(this,S("confirm"),&[c.func(v_callback_355,false,Some(this),&[]),c.func(v_callback_356,false,Some(this),&[v_expectedBrightness_343])])?)?}else{c.wait(c.method(this,S("readBrightness"),&[])?)?}});
if c.truth({let left=v_wroteBrightness_342.get();if c.truth(left){B(!c.eq(v_confirmedBrightness_351.get(),c.val(v_expectedBrightness_343)))}else{left}}){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("The mouse kept LED brightness at "),v_confirmedBrightness_351.get(),S("% instead of "),c.val(v_expectedBrightness_343),S("%.")])])?);
}}
return Ok(c.method(this,S("buildLightingStatus"),&[v_confirmedPreset_350.get(),v_confirmedBrightness_351.get()])?);
}
Ok(U)
}
// HyperXUniversalHidClient_setLighting @ 582
fn v_HyperXUniversalHidClient_setLighting_336(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_lighting_337=c.slot(U);
c.assign(v_lighting_337,arg(args,0));
{
let v_mode_338=c.slot(U);
c.assign(v_mode_338,c.get(c.val(v_lighting_337),S("mode"))?);
if c.truth({let left=B(!c.truth(c.val(v_mode_338)));if !c.truth(left){B(!c.truth(c.method(c.get(c.get(this,S("product"))?,S("lightingModes"))?,S("includes"),&[c.val(v_mode_338)])?))}else{left}}){{

return Ok(c.method(c.global("Promise"),S("reject"),&[c.new_(c.global("Error"),&[c.concat(&[S(""),c.get(c.get(this,S("product"))?,S("name"))?,S(" has no \""),c.get(c.val(v_lighting_337),S("mode"))?,S("\" lighting mode.")])])?])?);
}}
if c.truth({let left=c.get(c.val(v_lighting_337),S("color"))?;if c.truth(left){B(!c.truth(c.call(c.load("m_hyperx_universal",super::m_hyperx_universal::init,"hyperxUniversalParseHexColor")?,U,&[c.get(c.val(v_lighting_337),S("color"))?])?))}else{left}}){{

return Ok(c.method(c.global("Promise"),S("reject"),&[c.new_(c.global("Error"),&[c.concat(&[S("Invalid lighting color \""),c.get(c.val(v_lighting_337),S("color"))?,S("\".")])])?])?);
}}
return Ok(c.method(this,S("enqueue"),&[c.func(v_callback_339,true,Some(this),&[v_mode_338,v_lighting_337])])?);
}
Ok(U)
}
// callback @ 662
fn v_callback_372(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_decoded_364=caps[0];
let v_nextMappings_365=caps[1];
let v_name_373=Cell::new(U);
store(&v_name_373,arg(args,0));
Ok({let left=B(!c.truth(c.method(c.get(c.val(v_decoded_364),S("fixedButtons"))?,S("includes"),&[v_name_373.get()])?));if c.truth(left){B(c.eq(c.get(c.val(v_nextMappings_365),v_name_373.get())?,S("Left click")))}else{left}})
}
// callback @ 690
fn v_callback_382(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_decoded_364=caps[0];
let v_name_383=Cell::new(U);
store(&v_name_383,arg(args,0));
Ok(B(!c.truth(c.method(c.get(c.val(v_decoded_364),S("fixedButtons"))?,S("includes"),&[v_name_383.get()])?)))
}
// callback @ 691
fn v_callback_384(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(c.get(c.call(c.load("m_hyperx_universal",super::m_hyperx_universal::init,"hyperxUniversalDecodeButtonMappings")?,U,&[c.wait(c.method(this,S("readKeyEntries"),&[])?)?])?,S("mappings"))?)
}
// callback @ 691
fn v_callback_387(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_mappings_386=caps[0];
let v_nextMappings_365=caps[1];
let v_name_388=Cell::new(U);
store(&v_name_388,arg(args,0));
Ok(B(c.eq(c.get(c.val(v_mappings_386),v_name_388.get())?,c.get(c.val(v_nextMappings_365),v_name_388.get())?)))
}
// callback @ 691
fn v_callback_385(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_nextMappings_365=caps[0];
let v_editableButtons_368=caps[1];
let v_mappings_386=c.slot(U);
c.assign(v_mappings_386,arg(args,0));
Ok(c.method(c.val(v_editableButtons_368),S("every"),&[c.func(v_callback_387,false,Some(this),&[v_mappings_386,v_nextMappings_365])])?)
}
// callback @ 692
fn v_callback_389(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_confirmed_369=caps[0];
let v_nextMappings_365=caps[1];
let v_name_390=Cell::new(U);
store(&v_name_390,arg(args,0));
Ok(B(!c.eq(c.get(c.val(v_confirmed_369),v_name_390.get())?,c.get(c.val(v_nextMappings_365),v_name_390.get())?)))
}
// callback @ 655
fn v_callback_362(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_buttonName_361=caps[0];
let v_action_360=caps[1];


{
let v_currentEntries_363=Cell::new(U);
let v_decoded_364=c.slot(U);
let v_nextMappings_365=c.slot(U);
let v_hasEffectiveLeftClick_366=Cell::new(U);
let v_nextEntries_367=Cell::new(U);
let v_editableButtons_368=c.slot(U);
let v_confirmed_369=c.slot(U);
let v_mismatch_370=Cell::new(U);
store(&v_currentEntries_363,c.wait(c.method(this,S("readKeyEntries"),&[])?)?);
c.assign(v_decoded_364,c.call(c.load("m_hyperx_universal",super::m_hyperx_universal::init,"hyperxUniversalDecodeButtonMappings")?,U,&[v_currentEntries_363.get()])?);
if c.truth(c.method(c.get(c.val(v_decoded_364),S("fixedButtons"))?,S("includes"),&[c.val(v_buttonName_361)])?){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("Button \""),c.val(v_buttonName_361),S("\" has a custom vendor/macro binding that cannot be edited here.")])])?);
}}
c.assign(v_nextMappings_365,{let v_obj_371=c.obj(&[]);c.copy(v_obj_371,c.get(c.val(v_decoded_364),S("mappings"))?)?;
c.set(v_obj_371,c.val(v_buttonName_361),c.val(v_action_360))?;v_obj_371});
store(&v_hasEffectiveLeftClick_366,c.method(c.load("m_hyperx_universal",super::m_hyperx_universal::init,"HYPERX_UNIVERSAL_BUTTON_NAMES")?,S("some"),&[c.func(v_callback_372,false,Some(this),&[v_decoded_364,v_nextMappings_365])])?);
if c.truth(B(!c.truth(v_hasEffectiveLeftClick_366.get()))){{

return Err(c.new_(c.global("Error"),&[S("Keep Left click on at least one button, or the mouse cannot click.")])?);
}}
store(&v_nextEntries_367,c.list(&{let mut v_v_374=Vec::new();v_v_374.extend(c.items(c.get(c.val(v_decoded_364),S("unknownEntries"))?)?);v_v_374}));
{'v_loop_375: for elem in c.items(c.load("m_hyperx_universal",super::m_hyperx_universal::init,"HYPERX_UNIVERSAL_BUTTON_NAMES")?)?{c.step()?;let v_name_376=Cell::new(U);store(&v_name_376,elem);'v_loop_375_next: {{
let v_desired_377=Cell::new(U);
if c.truth(c.method(c.get(c.val(v_decoded_364),S("fixedButtons"))?,S("includes"),&[v_name_376.get()])?){break 'v_loop_375_next;}
store(&v_desired_377,c.get(c.val(v_nextMappings_365),v_name_376.get())?);
if c.truth(B(!c.eq(v_desired_377.get(),c.get(c.load("m_hyperx_universal",super::m_hyperx_universal::init,"HYPERX_UNIVERSAL_DEFAULT_BUTTON_MAPPINGS")?,v_name_376.get())?))){{
let v_entry_378=Cell::new(U);
store(&v_entry_378,c.call(c.load("m_hyperx_universal",super::m_hyperx_universal::init,"hyperxUniversalLabelToKeyEntry")?,U,&[v_name_376.get(),v_desired_377.get()])?);
if c.truth(v_entry_378.get()){let _=c.method(v_nextEntries_367.get(),S("push"),&[v_entry_378.get()])?;}
}}
}}}}
let _=c.wait(c.method(this,S("write"),&[c.get(c.load("m_hyperx_universal",super::m_hyperx_universal::init,"HYPERX_UNIVERSAL_CMD")?,S("KEY_RESET"))?,c.call(c.load("m_hyperx_universal",super::m_hyperx_universal::init,"hyperxUniversalEncodeKeyReset")?,U,&[c.load("m_hyperx_universal",super::m_hyperx_universal::init,"HYPERX_UNIVERSAL_ONBOARD_SLOT")?,B(true)])?])?)?;
if c.truth(B(c.eq(c.get(v_nextEntries_367.get(),S("length"))?,D(0.0)))){{

let _=c.wait(c.method(this,S("write"),&[c.get(c.load("m_hyperx_universal",super::m_hyperx_universal::init,"HYPERX_UNIVERSAL_CMD")?,S("KEY_RESET"))?,c.call(c.load("m_hyperx_universal",super::m_hyperx_universal::init,"hyperxUniversalEncodeKeyReset")?,U,&[c.load("m_hyperx_universal",super::m_hyperx_universal::init,"HYPERX_UNIVERSAL_LIVE_SLOT")?,B(false)])?])?)?;
}}else{{
let v_packets_379=Cell::new(U);
store(&v_packets_379,c.call(c.load("m_hyperx_universal",super::m_hyperx_universal::init,"hyperxUniversalEncodeKeyAssignments")?,U,&[v_nextEntries_367.get(),c.load("m_hyperx_universal",super::m_hyperx_universal::init,"HYPERX_UNIVERSAL_ONBOARD_SLOT")?])?);
let _=c.wait(c.method(this,S("write"),&[c.get(c.load("m_hyperx_universal",super::m_hyperx_universal::init,"HYPERX_UNIVERSAL_CMD")?,S("KEY_HEADER"))?,c.get(v_packets_379.get(),D(0.0))?])?)?;
{let v_i_381=Cell::new(U);store(&v_i_381,D(1.0));'v_loop_380: while c.truth(B(c.cmp(v_i_381.get(),c.get(v_packets_379.get(),S("length"))?)<0.0)){c.step()?;'v_loop_380_next: {{

let _=c.wait(c.method(this,S("write"),&[c.get(c.load("m_hyperx_universal",super::m_hyperx_universal::init,"HYPERX_UNIVERSAL_CMD")?,S("KEY_PAGE"))?,c.get(v_packets_379.get(),v_i_381.get())?,c.obj(&[(S("awaitReply"),B(true))])])?)?;
}}let _={let old=v_i_381.get();let new=c.add(old,D(1.0));store(&v_i_381,new);new};}}
}}
c.assign(v_editableButtons_368,c.method(c.load("m_hyperx_universal",super::m_hyperx_universal::init,"HYPERX_UNIVERSAL_BUTTON_NAMES")?,S("filter"),&[c.func(v_callback_382,false,Some(this),&[v_decoded_364])])?);
c.assign(v_confirmed_369,c.wait(c.method(this,S("confirm"),&[c.func(v_callback_384,true,Some(this),&[]),c.func(v_callback_385,false,Some(this),&[v_nextMappings_365,v_editableButtons_368])])?)?);
store(&v_mismatch_370,c.method(c.val(v_editableButtons_368),S("find"),&[c.func(v_callback_389,false,Some(this),&[v_confirmed_369,v_nextMappings_365])])?);
if c.truth(v_mismatch_370.get()){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("The mouse kept "),v_mismatch_370.get(),S(" mapped to \""),c.get(c.val(v_confirmed_369),v_mismatch_370.get())?,S("\" instead of \""),c.get(c.val(v_nextMappings_365),v_mismatch_370.get())?,S("\".")])])?);
}}
}
Ok(U)
}
// HyperXUniversalHidClient_setButtonMapping @ 647
fn v_HyperXUniversalHidClient_setButtonMapping_358(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_button_359=Cell::new(U);
let v_action_360=c.slot(U);
store(&v_button_359,arg(args,0));
c.assign(v_action_360,arg(args,1));
{
let v_buttonName_361=c.slot(U);
if c.truth(B(!c.truth(c.method(c.load("m_hyperx_universal",super::m_hyperx_universal::init,"HYPERX_UNIVERSAL_BUTTON_NAMES")?,S("includes"),&[v_button_359.get()])?))){{

return Ok(c.method(c.global("Promise"),S("reject"),&[c.new_(c.global("Error"),&[c.concat(&[S("Unknown HyperX button \""),v_button_359.get(),S("\".")])])?])?);
}}
c.assign(v_buttonName_361,v_button_359.get());
if c.truth(B(!c.truth(c.call(c.load("m_hyperx_universal",super::m_hyperx_universal::init,"hyperxUniversalLabelToKeyEntry")?,U,&[c.val(v_buttonName_361),c.val(v_action_360)])?))){{

return Ok(c.method(c.global("Promise"),S("reject"),&[c.new_(c.global("Error"),&[c.concat(&[S("Unsupported HyperX button action \""),c.val(v_action_360),S("\".")])])?])?);
}}
return Ok(c.method(this,S("enqueue"),&[c.func(v_callback_362,true,Some(this),&[v_buttonName_361,v_action_360])])?);
}
Ok(U)
}
// callback @ 702
fn v_callback_394(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(c.method(this,S("readKeyEntries"),&[])?)
}
// callback @ 702
fn v_callback_395(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_entries_396=Cell::new(U);
store(&v_entries_396,arg(args,0));
Ok(B(c.eq(c.get(v_entries_396.get(),S("length"))?,D(0.0))))
}
// callback @ 699
fn v_callback_392(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_confirmed_393=Cell::new(U);
let _=c.wait(c.method(this,S("write"),&[c.get(c.load("m_hyperx_universal",super::m_hyperx_universal::init,"HYPERX_UNIVERSAL_CMD")?,S("KEY_RESET"))?,c.call(c.load("m_hyperx_universal",super::m_hyperx_universal::init,"hyperxUniversalEncodeKeyReset")?,U,&[c.load("m_hyperx_universal",super::m_hyperx_universal::init,"HYPERX_UNIVERSAL_ONBOARD_SLOT")?,B(true)])?])?)?;
let _=c.wait(c.method(this,S("write"),&[c.get(c.load("m_hyperx_universal",super::m_hyperx_universal::init,"HYPERX_UNIVERSAL_CMD")?,S("KEY_RESET"))?,c.call(c.load("m_hyperx_universal",super::m_hyperx_universal::init,"hyperxUniversalEncodeKeyReset")?,U,&[c.load("m_hyperx_universal",super::m_hyperx_universal::init,"HYPERX_UNIVERSAL_LIVE_SLOT")?,B(false)])?])?)?;
store(&v_confirmed_393,c.wait(c.method(this,S("confirm"),&[c.func(v_callback_394,false,Some(this),&[]),c.func(v_callback_395,false,Some(this),&[])])?)?);
if c.truth(B(c.cmp(c.get(v_confirmed_393.get(),S("length"))?,D(0.0))>0.0)){{

return Err(c.new_(c.global("Error"),&[S("The mouse did not clear its custom button assignments.")])?);
}}
}
Ok(U)
}
// HyperXUniversalHidClient_resetButtonMappings @ 698
fn v_HyperXUniversalHidClient_resetButtonMappings_391(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.method(this,S("enqueue"),&[c.func(v_callback_392,true,Some(this),&[])])?);
}
Ok(U)
}
// HyperXUniversalHidClient_fields @ 0
fn v_HyperXUniversalHidClient_fields_397(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

let _={let obj=this;let key=S("device");c.set(obj,key,U)?};
let _={let obj=this;let key=S("product");c.set(obj,key,U)?};
let _={let obj=this;let key=S("queue");c.set(obj,key,c.method(c.global("Promise"),S("resolve"),&[])?)?};
let _={let obj=this;let key=S("onReport");c.set(obj,key,Null)?};
let _={let obj=this;let key=S("inbox");c.set(obj,key,c.list(&[]))?};
let _={let obj=this;let key=S("lastSendAt");c.set(obj,key,D(0.0))?};
}
Ok(U)
}
