// Native Rust port of @openmouse/protocol 0.92.0. AGPL-3.0-or-later. See tools/translate.mjs.
// drivers/logitech/shared-receiver.js
use crate::*;
pub(super) fn init(c:&Ctx)->R{
let this=U;
c.define("m_drivers_logitech_shared_receiver","logitechReceiverReportIds",c.func(v_logitechReceiverReportIds_1,false,None,&[]));
c.define("m_drivers_logitech_shared_receiver","SHORT",D(16.0));
c.define("m_drivers_logitech_shared_receiver","LONG",D(17.0));
c.define("m_drivers_logitech_shared_receiver","DEVICE_CONNECTION",D(65.0));
c.define("m_drivers_logitech_shared_receiver","RECEIVER_INDEX",D(255.0));
c.define("m_drivers_logitech_shared_receiver","GET_LONG_REGISTER",D(131.0));
c.define("m_drivers_logitech_shared_receiver","RECEIVER_INFO",D(181.0));
c.define("m_drivers_logitech_shared_receiver","PAIRING_INFO",D(32.0));
c.define("m_drivers_logitech_shared_receiver","DISCOVERY_TIMEOUT",D(350.0));
c.define("m_drivers_logitech_shared_receiver","STALE_REPLY_WINDOW_MS",D(6000.0));
c.define("m_drivers_logitech_shared_receiver","REPORT_LENGTH",c.obj(&[(c.load("m_drivers_logitech_shared_receiver",super::m_drivers_logitech_shared_receiver::init,"SHORT")?,D(6.0)),
(c.load("m_drivers_logitech_shared_receiver",super::m_drivers_logitech_shared_receiver::init,"LONG")?,D(19.0))]));
c.define("m_drivers_logitech_shared_receiver","DEVICE_INFORMATION",D(3.0));
c.define("m_drivers_logitech_shared_receiver","DEVICE_NAME",D(5.0));
c.define("m_drivers_logitech_shared_receiver","DPI_FEATURES",c.list(&[D(8706.0),D(8705.0)]));
c.define("m_drivers_logitech_shared_receiver","LogitechReceiverTimeoutError",{let class=c.class("LogitechReceiverTimeoutError",c.global("Error"),U,U,&[]);class});
c.define("m_drivers_logitech_shared_receiver","LogitechSharedReceiver",{let class=c.class("LogitechSharedReceiver",U,c.func(v_LogitechSharedReceiver_fields_175,false,None,&[]),c.func(v_LogitechSharedReceiver_constructor_15,false,None,&[]),&[(false,false,"supportsReport",c.func(v_LogitechSharedReceiver_supportsReport_25,false,None,&[])),
(false,false,"ownsInterface",c.func(v_LogitechSharedReceiver_ownsInterface_27,false,None,&[])),
(false,false,"open",c.func(v_LogitechSharedReceiver_open_30,false,None,&[])),
(false,false,"openInterfaces",c.func(v_LogitechSharedReceiver_openInterfaces_33,true,None,&[])),
(false,false,"closeInterfaces",c.func(v_LogitechSharedReceiver_closeInterfaces_36,true,None,&[])),
(false,false,"close",c.func(v_LogitechSharedReceiver_close_44,true,None,&[])),
(false,false,"attach",c.func(v_LogitechSharedReceiver_attach_50,false,None,&[])),
(false,false,"detach",c.func(v_LogitechSharedReceiver_detach_52,false,None,&[])),
(false,false,"waitForClaimedAddress",c.func(v_LogitechSharedReceiver_waitForClaimedAddress_54,true,None,&[])),
(false,false,"requestAddress",c.func(v_LogitechSharedReceiver_requestAddress_70,false,None,&[])),
(false,false,"request",c.func(v_LogitechSharedReceiver_request_83,false,None,&[])),
(false,false,"enqueue",c.func(v_LogitechSharedReceiver_enqueue_89,false,None,&[])),
(false,false,"readPairingSlot",c.func(v_LogitechSharedReceiver_readPairingSlot_123,true,None,&[])),
(false,false,"discover",c.func(v_LogitechSharedReceiver_discover_135,true,None,&[]))]);c.set(class,S("slots"),c.load("m_logitech_index",super::m_logitech_index::init,"BOLT_PAIRING_SLOTS")?)?;class});
c.define("m_drivers_logitech_shared_receiver","LogitechReceiverEndpoint",{let class=c.class("LogitechReceiverEndpoint",U,c.func(v_LogitechReceiverEndpoint_fields_223,false,None,&[]),c.func(v_LogitechReceiverEndpoint_constructor_194,false,None,&[]),&[(false,true,"vendorId",c.func(v_LogitechReceiverEndpoint_vendorId_198,false,None,&[])),
(false,true,"productId",c.func(v_LogitechReceiverEndpoint_productId_199,false,None,&[])),
(false,true,"collections",c.func(v_LogitechReceiverEndpoint_collections_200,false,None,&[])),
(false,true,"opened",c.func(v_LogitechReceiverEndpoint_opened_201,false,None,&[])),
(false,true,"isOnline",c.func(v_LogitechReceiverEndpoint_isOnline_202,false,None,&[])),
(false,false,"open",c.func(v_LogitechReceiverEndpoint_open_203,true,None,&[])),
(false,false,"close",c.func(v_LogitechReceiverEndpoint_close_204,true,None,&[])),
(false,false,"setOnline",c.func(v_LogitechReceiverEndpoint_setOnline_206,false,None,&[])),
(false,false,"sendReport",c.func(v_LogitechReceiverEndpoint_sendReport_208,true,None,&[])),
(false,false,"sendFeatureReport",c.func(v_LogitechReceiverEndpoint_sendFeatureReport_209,true,None,&[])),
(false,false,"receiveFeatureReport",c.func(v_LogitechReceiverEndpoint_receiveFeatureReport_210,true,None,&[])),
(false,false,"addEventListener",c.func(v_LogitechReceiverEndpoint_addEventListener_211,false,None,&[])),
(false,false,"removeEventListener",c.func(v_LogitechReceiverEndpoint_removeEventListener_214,false,None,&[])),
(false,false,"notify",c.func(v_LogitechReceiverEndpoint_notify_217,false,None,&[]))]);class});
Ok(U)
}
// visit @ 20
fn v_visit_6(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_reportIds_3=caps[0];
let v_declared_4=caps[1];
let v_visit_5=caps[2];
let v_collections_7=Cell::new(U);
store(&v_collections_7,arg(args,0));
{

{'v_loop_8: for elem in c.items(v_collections_7.get())?{c.step()?;let v_collection_9=Cell::new(U);store(&v_collection_9,elem);'v_loop_8_next: {{

if c.truth(B(c.eq(c.get(v_collection_9.get(),S("usagePage"))?,c.load("m_logitech_index",super::m_logitech_index::init,"HIDPP_USAGE_PAGE")?))){{

if c.truth(B(c.eq(c.get(v_collection_9.get(),S("usage"))?,D(1.0)))){let _=c.method(c.val(v_reportIds_3),S("add"),&[c.load("m_drivers_logitech_shared_receiver",super::m_drivers_logitech_shared_receiver::init,"SHORT")?])?;}
if c.truth(B(c.eq(c.get(v_collection_9.get(),S("usage"))?,D(2.0)))){let _=c.method(c.val(v_reportIds_3),S("add"),&[c.load("m_drivers_logitech_shared_receiver",super::m_drivers_logitech_shared_receiver::init,"LONG")?])?;}
{'v_loop_10: for elem in c.items({let left=c.get(v_collection_9.get(),S("outputReports"))?;if left.nil(){c.list(&[])}else{left}})?{c.step()?;let v_report_11=Cell::new(U);store(&v_report_11,elem);'v_loop_10_next: {let _=c.method(c.val(v_declared_4),S("add"),&[c.get(v_report_11.get(),S("reportId"))?])?;}}}
}}
let _=c.call(c.val(v_visit_5),U,&[{let left=c.get(v_collection_9.get(),S("children"))?;if left.nil(){c.list(&[])}else{left}}])?;
}}}}
}
Ok(U)
}
// callback @ 34
fn v_callback_12(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_id_13=Cell::new(U);
store(&v_id_13,arg(args,0));
Ok(B(c.has(v_id_13.get(),c.load("m_drivers_logitech_shared_receiver",super::m_drivers_logitech_shared_receiver::init,"REPORT_LENGTH")?)))
}
// logitechReceiverReportIds @ 17
fn v_logitechReceiverReportIds_1(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_2=Cell::new(U);
store(&v_device_2,arg(args,0));
{
let v_reportIds_3=c.slot(U);
let v_declared_4=c.slot(U);
let v_visit_5=c.slot(U);
c.assign(v_visit_5,c.func(v_visit_6,false,None,&[v_reportIds_3,v_declared_4,v_visit_5]));
c.assign(v_reportIds_3,c.new_(c.global("Set"),&[])?);
c.assign(v_declared_4,c.new_(c.global("Set"),&[])?);
let _=c.call(c.val(v_visit_5),U,&[c.get(v_device_2.get(),S("collections"))?])?;
return Ok({if c.truth(c.get(c.val(v_declared_4),S("size"))?){c.new_(c.global("Set"),&[c.method(c.list(&{let mut v_v_14=Vec::new();v_v_14.extend(c.items(c.val(v_declared_4))?);v_v_14}),S("filter"),&[c.func(v_callback_12,false,Some(this),&[])])?])?}else{c.val(v_reportIds_3)}});
}
Ok(U)
}
// LogitechSharedReceiver_constructor @ 51
fn v_LogitechSharedReceiver_constructor_15(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_16=Cell::new(U);
let v_interfaces_17=Cell::new(U);
let v_onLink_18=Cell::new(U);
let v_trace_19=Cell::new(U);
store(&v_device_16,arg(args,0));
store(&v_interfaces_17,arg(args,1));
store(&v_onLink_18,arg(args,2));
store(&v_trace_19,arg(args,3));
{

let _={let obj=this;let key=S("device");c.set(obj,key,v_device_16.get())?};
let _={let obj=this;let key=S("onLink");c.set(obj,key,v_onLink_18.get())?};
let _={let obj=this;let key=S("trace");c.set(obj,key,v_trace_19.get())?};
{'v_loop_20: for elem in c.items(c.list(&{let mut v_v_22=Vec::new();v_v_22.push(v_device_16.get());v_v_22.extend(c.items(v_interfaces_17.get())?);v_v_22}))?{c.step()?;let v_member_21=Cell::new(U);store(&v_member_21,elem);'v_loop_20_next: {{

{'v_loop_23: for elem in c.items(c.call(c.load("m_drivers_logitech_shared_receiver",super::m_drivers_logitech_shared_receiver::init,"logitechReceiverReportIds")?,U,&[v_member_21.get()])?)?{c.step()?;let v_id_24=Cell::new(U);store(&v_id_24,elem);'v_loop_23_next: {{

if c.truth(B(!c.truth(c.method(c.get(this,S("reportDevices"))?,S("has"),&[v_id_24.get()])?))){let _=c.method(c.get(this,S("reportDevices"))?,S("set"),&[v_id_24.get(),v_member_21.get()])?;}
}}}}
}}}}
}
Ok(U)
}
// LogitechSharedReceiver_supportsReport @ 62
fn v_LogitechSharedReceiver_supportsReport_25(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_reportId_26=Cell::new(U);
store(&v_reportId_26,arg(args,0));
{

return Ok(c.method(c.get(this,S("reportDevices"))?,S("has"),&[v_reportId_26.get()])?);
}
Ok(U)
}
// LogitechSharedReceiver_ownsInterface @ 65
fn v_LogitechSharedReceiver_ownsInterface_27(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_28=Cell::new(U);
store(&v_device_28,arg(args,0));
{

return Ok(c.method(c.list(&{let mut v_v_29=Vec::new();v_v_29.extend(c.items(c.method(c.get(this,S("reportDevices"))?,S("values"),&[])?)?);v_v_29}),S("includes"),&[v_device_28.get()])?);
}
Ok(U)
}
// callback @ 107
fn v_callback_31(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_error_32=Cell::new(U);
store(&v_error_32,arg(args,0));
{

let _=c.wait(c.method(this,S("closeInterfaces"),&[])?)?;
let _={let obj=this;let key=S("opening");c.set(obj,key,Null)?};
return Err(v_error_32.get());
}
Ok(U)
}
// LogitechSharedReceiver_open @ 103
fn v_LogitechSharedReceiver_open_30(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

if c.truth(c.get(c.get(c.get(this,S("lifetime"))?,S("signal"))?,S("aborted"))?){return Ok(c.method(c.global("Promise"),S("reject"),&[c.get(c.get(c.get(this,S("lifetime"))?,S("signal"))?,S("reason"))?])?);}
if c.truth(B(!c.truth(c.get(this,S("opening"))?))){{

let _={let obj=this;let key=S("opening");c.set(obj,key,c.method(c.method(this,S("openInterfaces"),&[])?,S("catch"),&[c.func(v_callback_31,true,Some(this),&[])])?)?};
}}
return Ok(c.get(this,S("opening"))?);
}
Ok(U)
}
// LogitechSharedReceiver_openInterfaces @ 115
fn v_LogitechSharedReceiver_openInterfaces_33(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

{'v_loop_34: for elem in c.items(c.new_(c.global("Set"),&[c.method(c.get(this,S("reportDevices"))?,S("values"),&[])?])?)?{c.step()?;let v_device_35=Cell::new(U);store(&v_device_35,elem);'v_loop_34_next: {{

let _=c.method(c.get(c.get(this,S("lifetime"))?,S("signal"))?,S("throwIfAborted"),&[])?;
if c.truth(B(!c.truth(c.get(v_device_35.get(),S("opened"))?))){let _=c.wait(c.method(v_device_35.get(),S("open"),&[])?)?;}
let _=c.method(v_device_35.get(),S("addEventListener"),&[S("inputreport"),c.get(this,S("onReport"))?])?;
let _=c.method(c.get(this,S("listening"))?,S("add"),&[v_device_35.get()])?;
}}}}
}
Ok(U)
}
// callback @ 129
fn v_callback_43(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(U)
}
// callback @ 129
fn v_callback_41(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_42=Cell::new(U);
store(&v_device_42,arg(args,0));
Ok({if c.truth(c.get(v_device_42.get(),S("opened"))?){c.method(c.method(v_device_42.get(),S("close"),&[])?,S("catch"),&[c.func(v_callback_43,false,Some(this),&[])])?}else{U}})
}
// LogitechSharedReceiver_closeInterfaces @ 124
fn v_LogitechSharedReceiver_closeInterfaces_36(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_devices_37=Cell::new(U);
store(&v_devices_37,c.list(&{let mut v_v_38=Vec::new();v_v_38.extend(c.items(c.get(this,S("listening"))?)?);v_v_38}));
let _=c.method(c.get(this,S("listening"))?,S("clear"),&[])?;
{'v_loop_39: for elem in c.items(v_devices_37.get())?{c.step()?;let v_device_40=Cell::new(U);store(&v_device_40,elem);'v_loop_39_next: {let _=c.method(v_device_40.get(),S("removeEventListener"),&[S("inputreport"),c.get(this,S("onReport"))?])?;}}}
let _=c.wait(c.method(c.global("Promise"),S("all"),&[c.method(v_devices_37.get(),S("map"),&[c.func(v_callback_41,false,Some(this),&[])])?])?)?;
}
Ok(U)
}
// callback @ 133
fn v_callback_45(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_endpoint_46=Cell::new(U);
store(&v_endpoint_46,arg(args,0));
Ok(c.method(v_endpoint_46.get(),S("close"),&[])?)
}
// callback @ 134
fn v_callback_49(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(U)
}
// LogitechSharedReceiver_close @ 131
fn v_LogitechSharedReceiver_close_44(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

let _=c.method(c.get(this,S("lifetime"))?,S("abort"),&[c.new_(c.global("Error"),&[S("The Logitech receiver disconnected.")])?])?;
let _=c.wait(c.method(c.global("Promise"),S("all"),&[c.method(c.list(&{let mut v_v_47=Vec::new();v_v_47.extend(c.items(c.method(c.get(this,S("endpoints"))?,S("values"),&[])?)?);v_v_47}),S("map"),&[c.func(v_callback_45,false,Some(this),&[])])?])?)?;
let _=c.wait('v_opt_48: {{let recv=c.get(this,S("opening"))?;if recv.nil(){break 'v_opt_48 U;}c.method(recv,S("catch"),&[c.func(v_callback_49,false,Some(this),&[])])?}})?;
let _=c.wait(c.method(this,S("closeInterfaces"),&[])?)?;
}
Ok(U)
}
// LogitechSharedReceiver_attach @ 137
fn v_LogitechSharedReceiver_attach_50(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_endpoint_51=Cell::new(U);
store(&v_endpoint_51,arg(args,0));
{

let _=c.method(c.get(c.get(this,S("lifetime"))?,S("signal"))?,S("throwIfAborted"),&[])?;
if c.truth(c.method(c.get(this,S("endpoints"))?,S("has"),&[c.get(v_endpoint_51.get(),S("slot"))?])?){return Err(c.new_(c.global("Error"),&[S("The Logitech pairing slot is already open.")])?);}
let _=c.method(c.get(this,S("endpoints"))?,S("set"),&[c.get(v_endpoint_51.get(),S("slot"))?,v_endpoint_51.get()])?;
}
Ok(U)
}
// LogitechSharedReceiver_detach @ 143
fn v_LogitechSharedReceiver_detach_52(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_endpoint_53=Cell::new(U);
store(&v_endpoint_53,arg(args,0));
{

if c.truth(B(c.eq(c.method(c.get(this,S("endpoints"))?,S("get"),&[c.get(v_endpoint_53.get(),S("slot"))?])?,v_endpoint_53.get()))){let _=c.method(c.get(this,S("endpoints"))?,S("delete"),&[c.get(v_endpoint_53.get(),S("slot"))?])?;}
}
Ok(U)
}
// callback @ 155
fn v_callback_67(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_timer_66=caps[0];
let v_stop_65=caps[1];
let v_signal_58=caps[2];


{

let _=c.call(c.global("clearTimeout"),U,&[c.val(v_timer_66)])?;
let _=c.method(c.val(v_signal_58),S("removeEventListener"),&[S("abort"),c.val(v_stop_65)])?;
}
Ok(U)
}
// callback @ 159
fn v_callback_68(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_done_64=caps[0];
let v_signal_58=caps[1];
let v_reject_63=caps[2];


{

let _=c.call(c.val(v_done_64),U,&[])?;
let _=c.call(c.val(v_reject_63),U,&[c.get(c.val(v_signal_58),S("reason"))?])?;
}
Ok(U)
}
// callback @ 163
fn v_callback_69(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_done_64=caps[0];
let v_resolve_62=caps[1];


{

let _=c.call(c.val(v_done_64),U,&[])?;
let _=c.call(c.val(v_resolve_62),U,&[])?;
}
Ok(U)
}
// callback @ 154
fn v_callback_61(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_signal_58=caps[0];
let v_wait_60=caps[1];
let v_resolve_62=c.slot(U);
let v_reject_63=c.slot(U);
c.assign(v_resolve_62,arg(args,0));
c.assign(v_reject_63,arg(args,1));
{
let v_done_64=c.slot(U);
let v_stop_65=c.slot(U);
let v_timer_66=c.slot(U);
c.assign(v_done_64,c.func(v_callback_67,false,Some(this),&[v_timer_66,v_stop_65,v_signal_58]));
c.assign(v_stop_65,c.func(v_callback_68,false,Some(this),&[v_done_64,v_signal_58,v_reject_63]));
c.assign(v_timer_66,c.call(c.global("setTimeout"),U,&[c.func(v_callback_69,false,Some(this),&[v_done_64,v_resolve_62]),c.val(v_wait_60)])?);
let _=c.method(c.val(v_signal_58),S("addEventListener"),&[S("abort"),c.val(v_stop_65),c.obj(&[(S("once"),B(true))])])?;
}
Ok(U)
}
// LogitechSharedReceiver_waitForClaimedAddress @ 147
fn v_LogitechSharedReceiver_waitForClaimedAddress_54(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_slot_55=Cell::new(U);
let v_feature_56=Cell::new(U);
let v_fn_57=Cell::new(U);
let v_signal_58=c.slot(U);
store(&v_slot_55,arg(args,0));
store(&v_feature_56,arg(args,1));
store(&v_fn_57,arg(args,2));
c.assign(v_signal_58,arg(args,3));
{
let v_until_59=Cell::new(U);
let v_wait_60=c.slot(U);
if c.truth(B(!c.truth(c.call(c.load("m_logitech_index",super::m_logitech_index::init,"secondarySoftwareIdClaimed")?,U,&[])?))){return Ok(U);}
store(&v_until_59,{let left=c.method(c.get(this,S("staleReplies"))?,S("get"),&[D((c.int(D((c.int(D((c.int(D((c.int(v_slot_55.get())<<(c.int(D(16.0))&31))as f64))|c.int(D((c.int(v_feature_56.get())<<(c.int(D(8.0))&31))as f64)))as f64))|c.int(v_fn_57.get()))as f64))|c.int(c.load("m_logitech_index",super::m_logitech_index::init,"SECONDARY_SOFTWARE_ID")?))as f64)])?;if left.nil(){D(0.0)}else{left}});
c.assign(v_wait_60,c.add(D(c.num(v_until_59.get())-c.num(c.method(c.global("Date"),S("now"),&[])?)),D(1.0)));
if c.truth(B(c.cmp(c.val(v_wait_60),D(0.0))<=0.0)){return Ok(U);}
let _=c.wait(c.new_(c.global("Promise"),&[c.func(v_callback_61,false,Some(this),&[v_signal_58,v_wait_60])])?)?;
let _=c.method(c.val(v_signal_58),S("throwIfAborted"),&[])?;
}
Ok(U)
}
// LogitechSharedReceiver_requestAddress @ 171
fn v_LogitechSharedReceiver_requestAddress_70(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_slot_71=Cell::new(U);
let v_feature_72=Cell::new(U);
let v_fn_73=Cell::new(U);
store(&v_slot_71,arg(args,0));
store(&v_feature_72,arg(args,1));
store(&v_fn_73,arg(args,2));
{
let v_now_74=Cell::new(U);
store(&v_now_74,c.method(c.global("Date"),S("now"),&[])?);
{'v_loop_75: for elem in c.items(c.get(this,S("staleReplies"))?)?{c.step()?;let v_key_76=Cell::new(U);
let v_until_77=Cell::new(U);let v_v_78=elem;store(&v_key_76,c.get(v_v_78,D(0.0))?);store(&v_until_77,c.get(v_v_78,D(1.0))?);'v_loop_75_next: {{

if c.truth(B(c.cmp(v_until_77.get(),v_now_74.get())<=0.0)){let _=c.method(c.get(this,S("staleReplies"))?,S("delete"),&[v_key_76.get()])?;}
}}}}
{let v_attempt_80=Cell::new(U);store(&v_attempt_80,D(0.0));'v_loop_79: while c.truth(B(c.cmp(v_attempt_80.get(),D(15.0))<0.0)){c.step()?;'v_loop_79_next: {{
let v_address_81=Cell::new(U);
let v_key_82=Cell::new(U);
let _={let obj=this;let key=S("softwareId");c.set(obj,key,{if c.truth(c.call(c.load("m_logitech_index",super::m_logitech_index::init,"secondarySoftwareIdClaimed")?,U,&[])?){c.load("m_logitech_index",super::m_logitech_index::init,"SECONDARY_SOFTWARE_ID")?}else{c.add(D(c.num(c.get(this,S("softwareId"))?)%c.num(D(14.0))),D(1.0))}})?};
store(&v_address_81,D((c.int(v_fn_73.get())|c.int(c.get(this,S("softwareId"))?))as f64));
if c.truth({let left=B(c.eq(v_feature_72.get(),c.load("m_drivers_logitech_shared_receiver",super::m_drivers_logitech_shared_receiver::init,"DEVICE_CONNECTION")?));if c.truth(left){{let left=B(c.eq(v_address_81.get(),D(17.0)));if !c.truth(left){B(c.eq(v_address_81.get(),D(12.0)))}else{left}}}else{left}}){break 'v_loop_79_next;}
store(&v_key_82,D((c.int(D((c.int(D((c.int(v_slot_71.get())<<(c.int(D(16.0))&31))as f64))|c.int(D((c.int(v_feature_72.get())<<(c.int(D(8.0))&31))as f64)))as f64))|c.int(v_address_81.get()))as f64));
if c.truth(B(!c.truth(c.method(c.get(this,S("staleReplies"))?,S("has"),&[v_key_82.get()])?))){return Ok(c.obj(&[(S("address"),v_address_81.get()),
(S("key"),v_key_82.get())]));}
}}let _={let old=v_attempt_80.get();let new=c.add(old,D(1.0));store(&v_attempt_80,new);new};}}
return Err(c.new_(c.global("Error"),&[S("The Logitech pairing slot is waiting for late HID++ replies.")])?);
}
Ok(U)
}
// LogitechSharedReceiver_request @ 188
fn v_LogitechSharedReceiver_request_83(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_reportId_84=Cell::new(U);
let v_body_85=Cell::new(U);
let v_timeoutMs_86=Cell::new(U);
let v_owner_87=Cell::new(U);
store(&v_reportId_84,arg(args,0));
store(&v_body_85,arg(args,1));
store(&v_timeoutMs_86,arg(args,2));
let v_v_88=arg(args,3);store(&v_owner_87,if v_v_88.undef(){c.get(c.get(this,S("lifetime"))?,S("signal"))?}else{v_v_88});
{

return Ok(c.method(this,S("enqueue"),&[v_reportId_84.get(),v_body_85.get(),v_timeoutMs_86.get(),v_owner_87.get()])?);
}
Ok(U)
}
// callback @ 212
fn v_callback_109(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_finish_105=caps[0];
let v_timer_108=caps[1];
let v_cancel_107=caps[2];
let v_signal_95=caps[3];
let v_data_100=caps[4];
let v_reject_104=caps[5];
let v_resolve_103=caps[6];
let v_error_110=Cell::new(U);
let v_reply_111=Cell::new(U);
store(&v_error_110,arg(args,0));
store(&v_reply_111,arg(args,1));
{
let v_outcome_112=Cell::new(U);
if c.truth(B(!c.eq('v_opt_113: {c.get({let optional=c.get(this,S("pending"))?;if optional.nil(){break 'v_opt_113 U;}optional},S("finish"))?},c.val(v_finish_105)))){return Ok(U);}
let _={let obj=this;let key=S("pending");c.set(obj,key,Null)?};
let _=c.call(c.global("clearTimeout"),U,&[c.val(v_timer_108)])?;
let _=c.method(c.val(v_signal_95),S("removeEventListener"),&[S("abort"),c.val(v_cancel_107)])?;
store(&v_outcome_112,{if c.truth(B(c.is_a(v_error_110.get(),c.load("m_drivers_logitech_shared_receiver",super::m_drivers_logitech_shared_receiver::init,"LogitechReceiverTimeoutError")?))){S("timeout")}else{{if c.truth(v_error_110.get()){S("rejected")}else{S("reply")}}}});
let _='v_opt_114: {{let recv=this;let meth={let optional=c.get(recv,S("trace"))?;if optional.nil(){break 'v_opt_114 U;}optional};c.call(meth,recv,&[c.obj(&[(S("slot"),c.get(c.val(v_data_100),D(0.0))?),
(S("feature"),c.get(c.val(v_data_100),D(1.0))?),
(S("outcome"),v_outcome_112.get())])])?}};
if c.truth({let left=v_error_110.get();if !c.truth(left){B(!c.truth(v_reply_111.get()))}else{left}}){let _=c.call(c.val(v_reject_104),U,&[v_error_110.get()])?;}else{let _=c.call(c.val(v_resolve_103),U,&[v_reply_111.get()])?;}
}
Ok(U)
}
// callback @ 225
fn v_callback_115(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_transaction_101=caps[0];
let v_finish_105=caps[1];
let v_error_116=Cell::new(U);
store(&v_error_116,arg(args,0));
{
let v_expires_117=Cell::new(U);
store(&v_expires_117,c.add(c.method(c.global("Date"),S("now"),&[])?,c.load("m_drivers_logitech_shared_receiver",super::m_drivers_logitech_shared_receiver::init,"STALE_REPLY_WINDOW_MS")?));
if c.truth(c.val(v_transaction_101)){let _=c.method(c.get(this,S("staleReplies"))?,S("set"),&[c.get(c.val(v_transaction_101),S("key"))?,v_expires_117.get()])?;}else{let _={let obj=this;let key=S("pairingRetryAfter");c.set(obj,key,v_expires_117.get())?};}
let _=c.call(c.val(v_finish_105),U,&[v_error_116.get()])?;
}
Ok(U)
}
// callback @ 233
fn v_callback_118(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_signal_95=caps[0];
let v_expire_106=caps[1];


Ok(c.call(c.val(v_expire_106),U,&[c.get(c.val(v_signal_95),S("reason"))?])?)
}
// callback @ 234
fn v_callback_119(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_data_100=caps[0];
let v_expire_106=caps[1];


Ok(c.call(c.val(v_expire_106),U,&[c.new_(c.load("m_drivers_logitech_shared_receiver",super::m_drivers_logitech_shared_receiver::init,"LogitechReceiverTimeoutError")?,&[c.concat(&[S("Logitech HID++ slot "),c.get(c.val(v_data_100),D(0.0))?,S(" did not answer feature 0x"),c.method(c.get(c.val(v_data_100),D(1.0))?,S("toString"),&[D(16.0)])?,S(".")])])?])?)
}
// callback @ 237
fn v_callback_120(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_finish_105=caps[0];
let v_error_121=Cell::new(U);
store(&v_error_121,arg(args,0));
Ok(c.call(c.val(v_finish_105),U,&[{if c.truth(B(c.is_a(v_error_121.get(),c.global("Error")))){v_error_121.get()}else{c.new_(c.global("Error"),&[c.call(c.global("String"),U,&[v_error_121.get()])?])?}}])?)
}
// callback @ 211
fn v_callback_102(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_signal_95=caps[0];
let v_data_100=caps[1];
let v_transaction_101=caps[2];
let v_timeoutMs_92=caps[3];
let v_pairingSubregister_94=caps[4];
let v_outputId_98=caps[5];
let v_device_99=caps[6];
let v_resolve_103=c.slot(U);
let v_reject_104=c.slot(U);
c.assign(v_resolve_103,arg(args,0));
c.assign(v_reject_104,arg(args,1));
{
let v_finish_105=c.slot(U);
let v_expire_106=c.slot(U);
let v_cancel_107=c.slot(U);
let v_timer_108=c.slot(U);
c.assign(v_finish_105,c.func(v_callback_109,false,Some(this),&[v_finish_105,v_timer_108,v_cancel_107,v_signal_95,v_data_100,v_reject_104,v_resolve_103]));
c.assign(v_expire_106,c.func(v_callback_115,false,Some(this),&[v_transaction_101,v_finish_105]));
c.assign(v_cancel_107,c.func(v_callback_118,false,Some(this),&[v_signal_95,v_expire_106]));
c.assign(v_timer_108,c.call(c.global("setTimeout"),U,&[c.func(v_callback_119,false,Some(this),&[v_data_100,v_expire_106]),c.val(v_timeoutMs_92)])?);
let _={let obj=this;let key=S("pending");c.set(obj,key,c.obj(&[(S("slot"),c.get(c.val(v_data_100),D(0.0))?),
(S("feature"),c.get(c.val(v_data_100),D(1.0))?),
(S("address"),c.get(c.val(v_data_100),D(2.0))?),
(S("pairingSubregister"),c.val(v_pairingSubregister_94)),
(S("finish"),c.val(v_finish_105))]))?};
let _=c.method(c.val(v_signal_95),S("addEventListener"),&[S("abort"),c.val(v_cancel_107),c.obj(&[(S("once"),B(true))])])?;
let _={let _=c.method(c.method(c.val(v_device_99),S("sendReport"),&[c.val(v_outputId_98),c.val(v_data_100)])?,S("catch"),&[c.func(v_callback_120,false,Some(this),&[v_finish_105])])?;U};
}
Ok(U)
}
// callback @ 193
fn v_callback_97(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_signal_95=caps[0];
let v_reportId_90=caps[1];
let v_body_91=caps[2];
let v_pairingSubregister_94=caps[3];
let v_timeoutMs_92=caps[4];


{
let v_outputId_98=c.slot(U);
let v_device_99=c.slot(U);
let v_data_100=c.slot(U);
let v_transaction_101=c.slot(U);
let _=c.method(c.val(v_signal_95),S("throwIfAborted"),&[])?;
let _=c.wait(c.method(this,S("open"),&[])?)?;
let _=c.method(c.val(v_signal_95),S("throwIfAborted"),&[])?;
c.assign(v_outputId_98,{if c.truth({let left=B(c.eq(c.val(v_reportId_90),c.load("m_drivers_logitech_shared_receiver",super::m_drivers_logitech_shared_receiver::init,"SHORT")?));if c.truth(left){B(!c.truth(c.method(c.get(this,S("reportDevices"))?,S("has"),&[c.load("m_drivers_logitech_shared_receiver",super::m_drivers_logitech_shared_receiver::init,"SHORT")?])?))}else{left}}){c.load("m_drivers_logitech_shared_receiver",super::m_drivers_logitech_shared_receiver::init,"LONG")?}else{c.val(v_reportId_90)}});
c.assign(v_device_99,c.method(c.get(this,S("reportDevices"))?,S("get"),&[c.val(v_outputId_98)])?);
if c.truth(B(!c.truth(c.val(v_device_99)))){return Err(c.new_(c.global("Error"),&[c.concat(&[S("The Logitech receiver does not expose HID++ report 0x"),c.method(c.val(v_outputId_98),S("toString"),&[D(16.0)])?,S(".")])])?);}
c.assign(v_data_100,c.new_(c.global("Uint8Array"),&[c.get(c.load("m_drivers_logitech_shared_receiver",super::m_drivers_logitech_shared_receiver::init,"REPORT_LENGTH")?,c.val(v_outputId_98))?])?);
let _=c.method(c.val(v_data_100),S("set"),&[c.val(v_body_91)])?;
if c.truth({let left=B(!c.eq(c.val(v_pairingSubregister_94),U));if c.truth(left){B(c.cmp(c.method(c.global("Date"),S("now"),&[])?,c.get(this,S("pairingRetryAfter"))?)<0.0)}else{left}}){{

return Err(c.new_(c.load("m_drivers_logitech_shared_receiver",super::m_drivers_logitech_shared_receiver::init,"LogitechReceiverTimeoutError")?,&[S("The Logitech receiver pairing register did not answer.")])?);
}}
if c.truth(B(c.eq(c.val(v_pairingSubregister_94),U))){let _=c.wait(c.method(this,S("waitForClaimedAddress"),&[c.get(c.val(v_data_100),D(0.0))?,c.get(c.val(v_data_100),D(1.0))?,D((c.int(c.get(c.val(v_body_91),D(2.0))?)&c.int(D(240.0)))as f64),c.val(v_signal_95)])?)?;}
c.assign(v_transaction_101,{if c.truth(B(c.eq(c.val(v_pairingSubregister_94),U))){c.method(this,S("requestAddress"),&[c.get(c.val(v_data_100),D(0.0))?,c.get(c.val(v_data_100),D(1.0))?,D((c.int(c.get(c.val(v_body_91),D(2.0))?)&c.int(D(240.0)))as f64)])?}else{Null}});
if c.truth(c.val(v_transaction_101)){let _={let obj=c.val(v_data_100);let key=D(2.0);c.set(obj,key,c.get(c.val(v_transaction_101),S("address"))?)?};}
return Ok(c.new_(c.global("Promise"),&[c.func(v_callback_102,false,Some(this),&[v_signal_95,v_data_100,v_transaction_101,v_timeoutMs_92,v_pairingSubregister_94,v_outputId_98,v_device_99])])?);
}
Ok(U)
}
// callback @ 240
fn v_callback_122(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(U)
}
// LogitechSharedReceiver_enqueue @ 191
fn v_LogitechSharedReceiver_enqueue_89(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_reportId_90=c.slot(U);
let v_body_91=c.slot(U);
let v_timeoutMs_92=c.slot(U);
let v_owner_93=Cell::new(U);
let v_pairingSubregister_94=c.slot(U);
c.assign(v_reportId_90,arg(args,0));
c.assign(v_body_91,arg(args,1));
c.assign(v_timeoutMs_92,arg(args,2));
store(&v_owner_93,arg(args,3));
c.assign(v_pairingSubregister_94,arg(args,4));
{
let v_signal_95=c.slot(U);
let v_run_96=Cell::new(U);
c.assign(v_signal_95,{if c.truth(B(c.eq(v_owner_93.get(),c.get(c.get(this,S("lifetime"))?,S("signal"))?))){v_owner_93.get()}else{c.method(c.global("AbortSignal"),S("any"),&[c.list(&[v_owner_93.get(),c.get(c.get(this,S("lifetime"))?,S("signal"))?])])?}});
store(&v_run_96,c.method(c.get(this,S("tail"))?,S("then"),&[c.func(v_callback_97,true,Some(this),&[v_signal_95,v_reportId_90,v_body_91,v_pairingSubregister_94,v_timeoutMs_92])])?);
let _={let obj=this;let key=S("tail");c.set(obj,key,c.method(v_run_96.get(),S("catch"),&[c.func(v_callback_122,false,Some(this),&[])])?)?};
return Ok(v_run_96.get());
}
Ok(U)
}
// callback @ 245
fn v_callback_132(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_index_124=caps[0];
let v_slot_133=Cell::new(U);
store(&v_slot_133,arg(args,0));
Ok(B(c.eq(v_slot_133.get(),c.val(v_index_124))))
}
// callback @ 249
fn v_callback_134(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(Null)
}
// LogitechSharedReceiver_readPairingSlot @ 244
fn v_LogitechSharedReceiver_readPairingSlot_123(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_index_124=c.slot(U);
let v_signal_125=Cell::new(U);
c.assign(v_index_124,arg(args,0));
let v_v_126=arg(args,1);store(&v_signal_125,if v_v_126.undef(){c.get(c.get(this,S("lifetime"))?,S("signal"))?}else{v_v_126});
{
let v_subregister_127=Cell::new(U);
let v_body_128=Cell::new(U);
let v_reply_129=Cell::new(U);
let v_wpid_130=Cell::new(U);
let v_kind_131=Cell::new(U);
if c.truth({let left=B(!c.truth(c.method(this,S("supportsReport"),&[c.load("m_drivers_logitech_shared_receiver",super::m_drivers_logitech_shared_receiver::init,"SHORT")?])?));if !c.truth(left){B(!c.truth(c.method(c.load("m_logitech_index",super::m_logitech_index::init,"BOLT_PAIRING_SLOTS")?,S("some"),&[c.func(v_callback_132,false,Some(this),&[v_index_124])])?))}else{left}}){return Ok(Null);}
store(&v_subregister_127,D(c.num(c.add(c.load("m_drivers_logitech_shared_receiver",super::m_drivers_logitech_shared_receiver::init,"PAIRING_INFO")?,c.val(v_index_124)))-c.num(D(1.0))));
store(&v_body_128,c.method(c.global("Uint8Array"),S("of"),&[c.load("m_drivers_logitech_shared_receiver",super::m_drivers_logitech_shared_receiver::init,"RECEIVER_INDEX")?,c.load("m_drivers_logitech_shared_receiver",super::m_drivers_logitech_shared_receiver::init,"GET_LONG_REGISTER")?,c.load("m_drivers_logitech_shared_receiver",super::m_drivers_logitech_shared_receiver::init,"RECEIVER_INFO")?,v_subregister_127.get(),D(0.0),D(0.0)])?);
store(&v_reply_129,c.wait(c.method(c.method(this,S("enqueue"),&[c.load("m_drivers_logitech_shared_receiver",super::m_drivers_logitech_shared_receiver::init,"SHORT")?,v_body_128.get(),c.load("m_drivers_logitech_shared_receiver",super::m_drivers_logitech_shared_receiver::init,"DISCOVERY_TIMEOUT")?,v_signal_125.get(),v_subregister_127.get()])?,S("catch"),&[c.func(v_callback_134,false,Some(this),&[])])?)?);
if c.truth({let left=B(!c.truth(v_reply_129.get()));if !c.truth(left){B(c.cmp(c.get(v_reply_129.get(),S("length"))?,D(11.0))<0.0)}else{left}}){return Ok(Null);}
store(&v_wpid_130,D((c.int(D((c.int(c.get(v_reply_129.get(),D(6.0))?)<<(c.int(D(8.0))&31))as f64))|c.int(c.get(v_reply_129.get(),D(7.0))?))as f64));
if c.truth(B(!c.truth(v_wpid_130.get()))){return Ok(Null);}
store(&v_kind_131,D((c.int(c.get(v_reply_129.get(),D(10.0))?)&c.int(D(15.0)))as f64));
return Ok(c.obj(&[(S("wpid"),v_wpid_130.get()),
(S("kind"),{if c.truth(B(c.eq(v_kind_131.get(),D(1.0)))){S("keyboard")}else{{if c.truth(B(c.eq(v_kind_131.get(),D(2.0)))){S("mouse")}else{Null}}}})]));
}
Ok(U)
}
// callback @ 259
fn v_callback_147(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_index_136=caps[0];
let v_signal_137=caps[1];
let v_feature_148=Cell::new(U);
let v_fn_149=Cell::new(U);
let v_param_150=Cell::new(U);
let v_param2_151=Cell::new(U);
let v_long_152=Cell::new(U);
store(&v_feature_148,arg(args,0));
store(&v_fn_149,arg(args,1));
let v_v_153=arg(args,2);store(&v_param_150,if v_v_153.undef(){D(0.0)}else{v_v_153});
let v_v_154=arg(args,3);store(&v_param2_151,if v_v_154.undef(){D(0.0)}else{v_v_154});
let v_v_155=arg(args,4);store(&v_long_152,if v_v_155.undef(){B(false)}else{v_v_155});
{
let v_id_156=Cell::new(U);
let v_body_157=Cell::new(U);
store(&v_id_156,{if c.truth({let left=v_long_152.get();if c.truth(left){c.method(c.get(this,S("reportDevices"))?,S("has"),&[c.load("m_drivers_logitech_shared_receiver",super::m_drivers_logitech_shared_receiver::init,"LONG")?])?}else{left}}){c.load("m_drivers_logitech_shared_receiver",super::m_drivers_logitech_shared_receiver::init,"LONG")?}else{c.load("m_drivers_logitech_shared_receiver",super::m_drivers_logitech_shared_receiver::init,"SHORT")?}});
store(&v_body_157,c.new_(c.global("Uint8Array"),&[c.get(c.load("m_drivers_logitech_shared_receiver",super::m_drivers_logitech_shared_receiver::init,"REPORT_LENGTH")?,v_id_156.get())?])?);
let _=c.method(v_body_157.get(),S("set"),&[c.list(&[c.val(v_index_136),v_feature_148.get(),c.call(c.load("m_logitech_index",super::m_logitech_index::init,"withSoftwareId")?,U,&[D((c.int(v_fn_149.get())<<(c.int(D(4.0))&31))as f64)])?,v_param_150.get(),v_param2_151.get()])])?;
return Ok(c.method(c.wait(c.method(this,S("request"),&[v_id_156.get(),v_body_157.get(),c.load("m_drivers_logitech_shared_receiver",super::m_drivers_logitech_shared_receiver::init,"DISCOVERY_TIMEOUT")?,c.val(v_signal_137)])?)?,S("subarray"),&[D(3.0)])?);
}
Ok(U)
}
// callback @ 266
fn v_callback_158(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_query_139=caps[0];
let v_id_159=Cell::new(U);
store(&v_id_159,arg(args,0));
Ok({let left=c.get(c.wait(c.call(c.val(v_query_139),U,&[D(0.0),D(0.0),D((c.int(v_id_159.get())>>(c.int(D(8.0))&31))as f64),D((c.int(v_id_159.get())&c.int(D(255.0)))as f64)])?)?,D(0.0))?;if left.nil(){D(0.0)}else{left}})
}
// callback @ 267
fn v_callback_160(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(D(0.0))
}
// callback @ 270
fn v_callback_161(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(Null)
}
// callback @ 281
fn v_callback_167(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(D(0.0))
}
// callback @ 287
fn v_callback_168(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(D(0.0))
}
// LogitechSharedReceiver_discover @ 258
fn v_LogitechSharedReceiver_discover_135(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_index_136=c.slot(U);
let v_signal_137=c.slot(U);
c.assign(v_index_136,arg(args,0));
let v_v_138=arg(args,1);c.assign(v_signal_137,if v_v_138.undef(){c.get(c.get(this,S("lifetime"))?,S("signal"))?}else{v_v_138});
{
let v_query_139=c.slot(U);
let v_getFeature_140=Cell::new(U);
let v_information_141=Cell::new(U);
let v_identity_142=Cell::new(U);
let v_modelIds_143=Cell::new(U);
let v_hasDpi_144=Cell::new(U);
let v_name_145=Cell::new(U);
let v_nameFeature_146=Cell::new(U);
c.assign(v_query_139,c.func(v_callback_147,true,Some(this),&[v_index_136,v_signal_137]));
store(&v_getFeature_140,c.func(v_callback_158,true,Some(this),&[v_query_139]));
store(&v_information_141,c.wait(c.method(c.call(v_getFeature_140.get(),U,&[c.load("m_drivers_logitech_shared_receiver",super::m_drivers_logitech_shared_receiver::init,"DEVICE_INFORMATION")?])?,S("catch"),&[c.func(v_callback_160,false,Some(this),&[])])?)?);
if c.truth(B(!c.truth(v_information_141.get()))){return Ok(Null);}
store(&v_identity_142,c.wait(c.method(c.call(c.val(v_query_139),U,&[v_information_141.get(),D(0.0),D(0.0),D(0.0),B(true)])?,S("catch"),&[c.func(v_callback_161,false,Some(this),&[])])?)?);
if c.truth({let left=B(!c.truth(v_identity_142.get()));if !c.truth(left){B(c.cmp(c.get(v_identity_142.get(),S("length"))?,D(15.0))<0.0)}else{left}}){return Ok(Null);}
store(&v_modelIds_143,c.list(&[]));
{let v_offset_163=Cell::new(U);store(&v_offset_163,D(7.0));'v_loop_162: while c.truth(B(c.cmp(v_offset_163.get(),D(13.0))<0.0)){c.step()?;'v_loop_162_next: {{
let v_id_164=Cell::new(U);
store(&v_id_164,D((c.int(D((c.int(c.get(v_identity_142.get(),v_offset_163.get())?)<<(c.int(D(8.0))&31))as f64))|c.int(c.get(v_identity_142.get(),c.add(v_offset_163.get(),D(1.0)))?))as f64));
if c.truth(v_id_164.get()){let _=c.method(v_modelIds_143.get(),S("push"),&[v_id_164.get()])?;}
}}let _={let old=v_offset_163.get();let new=c.add(old,D(2.0));store(&v_offset_163,new);new};}}
store(&v_hasDpi_144,B(false));
{'v_loop_165: for elem in c.items(c.load("m_drivers_logitech_shared_receiver",super::m_drivers_logitech_shared_receiver::init,"DPI_FEATURES")?)?{c.step()?;let v_feature_166=Cell::new(U);store(&v_feature_166,elem);'v_loop_165_next: {{

if c.truth(c.wait(c.method(c.call(v_getFeature_140.get(),U,&[v_feature_166.get()])?,S("catch"),&[c.func(v_callback_167,false,Some(this),&[])])?)?){{

let _={store(&v_hasDpi_144,B(true))};
break 'v_loop_165;
}}
}}}}
store(&v_name_145,Null);
store(&v_nameFeature_146,{if c.truth(v_hasDpi_144.get()){c.wait(c.method(c.call(v_getFeature_140.get(),U,&[c.load("m_drivers_logitech_shared_receiver",super::m_drivers_logitech_shared_receiver::init,"DEVICE_NAME")?])?,S("catch"),&[c.func(v_callback_168,false,Some(this),&[])])?)?}else{D(0.0)}});
if c.truth(v_nameFeature_146.get()){{

{let result=match (||->Result<Flow,V>{{
let v_count_169=Cell::new(U);
let v_fragments_170=Cell::new(U);
store(&v_count_169,{let left=c.get(c.wait(c.call(c.val(v_query_139),U,&[v_nameFeature_146.get(),D(0.0)])?)?,D(0.0))?;if left.nil(){D(0.0)}else{left}});
store(&v_fragments_170,c.list(&[]));
{let v_offset_172=Cell::new(U);store(&v_offset_172,D(0.0));'v_loop_171: while c.truth(B(c.cmp(v_offset_172.get(),c.method(c.global("Math"),S("min"),&[v_count_169.get(),D(64.0)])?)<0.0)){c.step()?;'v_loop_171_next: {{
let v_fragment_173=Cell::new(U);
store(&v_fragment_173,c.wait(c.call(c.val(v_query_139),U,&[v_nameFeature_146.get(),D(1.0),v_offset_172.get(),D(0.0),B(true)])?)?);
let _=c.method(v_fragments_170.get(),S("push"),&{let mut v_v_174=Vec::new();v_v_174.extend(c.items(c.method(v_fragment_173.get(),S("subarray"),&[D(0.0),D(c.num(v_count_169.get())-c.num(v_offset_172.get()))])?)?);v_v_174})?;
let _={let old=v_offset_172.get();let new=c.add(old,c.get(v_fragment_173.get(),S("length"))?);store(&v_offset_172,new);new};
}}}}
let _={store(&v_name_145,{let left=c.method(c.method(c.new_(c.global("TextDecoder"),&[])?,S("decode"),&[c.method(c.global("Uint8Array"),S("from"),&[v_fragments_170.get()])?])?,S("trim"),&[])?;if !c.truth(left){Null}else{left}})};
}Ok(Flow::Next)})(){Err(caught)=>(||->Result<Flow,V>{{


}Ok(Flow::Next)})(),other=>other};match result? {Flow::Next=>{},Flow::Return(v)=>{return Ok(v);},Flow::Break=>{unreachable!();},Flow::Continue=>{unreachable!();}}}
}}
return Ok(c.obj(&[(S("index"),c.val(v_index_136)),
(S("modelIds"),v_modelIds_143.get()),
(S("name"),v_name_145.get()),
(S("hasDpi"),v_hasDpi_144.get())]));
}
Ok(U)
}
// callback @ 88
fn v_callback_189(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_slot_180=caps[0];
let v_candidate_190=Cell::new(U);
store(&v_candidate_190,arg(args,0));
Ok(B(c.eq(v_candidate_190.get(),c.val(v_slot_180))))
}
// callback @ 68
fn v_callback_176(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_event_177=Cell::new(U);
store(&v_event_177,arg(args,0));
{
let v_length_178=Cell::new(U);
let v_data_179=Cell::new(U);
let v_slot_180=c.slot(U);
let v_feature_181=Cell::new(U);
let v_address_182=Cell::new(U);
let v_flags_183=Cell::new(U);
let v_wpidLow_184=Cell::new(U);
let v_wpidHigh_185=Cell::new(U);
let v_pending_186=Cell::new(U);
store(&v_length_178,c.get(c.load("m_drivers_logitech_shared_receiver",super::m_drivers_logitech_shared_receiver::init,"REPORT_LENGTH")?,c.get(v_event_177.get(),S("reportId"))?)?);
if c.truth({let left=B(!c.truth(v_length_178.get()));if !c.truth(left){B(c.cmp(c.get(c.get(v_event_177.get(),S("data"))?,S("byteLength"))?,v_length_178.get())<0.0)}else{left}}){return Ok(U);}
store(&v_data_179,c.new_(c.global("Uint8Array"),&[c.get(c.get(v_event_177.get(),S("data"))?,S("buffer"))?,c.get(c.get(v_event_177.get(),S("data"))?,S("byteOffset"))?,v_length_178.get()])?);
let v_v_187=v_data_179.get();c.assign(v_slot_180,c.get(v_v_187,D(0.0))?);store(&v_feature_181,c.get(v_v_187,D(1.0))?);store(&v_address_182,c.get(v_v_187,D(2.0))?);store(&v_flags_183,c.get(v_v_187,D(3.0))?);store(&v_wpidLow_184,c.get(v_v_187,D(4.0))?);store(&v_wpidHigh_185,c.get(v_v_187,D(5.0))?);
store(&v_pending_186,c.get(this,S("pending"))?);
if c.truth({let left=v_pending_186.get();if c.truth(left){B(c.eq(c.get(v_pending_186.get(),S("slot"))?,c.val(v_slot_180)))}else{left}}){{

if c.truth({let left={let left={let left=B(c.eq(v_feature_181.get(),D(143.0)));if !c.truth(left){B(c.eq(v_feature_181.get(),D(255.0)))}else{left}};if c.truth(left){B(c.eq(v_address_182.get(),c.get(v_pending_186.get(),S("feature"))?))}else{left}};if c.truth(left){B(c.eq(v_flags_183.get(),c.get(v_pending_186.get(),S("address"))?))}else{left}}){{
let v_message_188=Cell::new(U);
store(&v_message_188,{if c.truth(B(c.eq(v_feature_181.get(),D(143.0)))){c.call(c.load("m_logitech_index",super::m_logitech_index::init,"hidpp10ErrorMessage")?,U,&[c.get(v_data_179.get(),D(4.0))?])?}else{c.call(c.load("m_logitech_index",super::m_logitech_index::init,"hidppErrorMessage")?,U,&[c.get(v_data_179.get(),D(4.0))?])?}});
let _=c.method(v_pending_186.get(),S("finish"),&[c.new_(c.global("Error"),&[v_message_188.get()])?])?;
return Ok(U);
}}
if c.truth({let left={let left=B(c.eq(v_feature_181.get(),c.get(v_pending_186.get(),S("feature"))?));if c.truth(left){B(c.eq(v_address_182.get(),c.get(v_pending_186.get(),S("address"))?))}else{left}};if c.truth(left){{let left=B(c.eq(c.get(v_pending_186.get(),S("pairingSubregister"))?,U));if !c.truth(left){B(c.eq(v_flags_183.get(),c.get(v_pending_186.get(),S("pairingSubregister"))?))}else{left}}}else{left}}){{

let _=c.method(v_pending_186.get(),S("finish"),&[Null,c.method(v_data_179.get(),S("slice"),&[])?])?;
return Ok(U);
}}
}}
if c.truth({let left={let left={let left=B(c.eq(c.get(v_event_177.get(),S("reportId"))?,c.load("m_drivers_logitech_shared_receiver",super::m_drivers_logitech_shared_receiver::init,"SHORT")?));if c.truth(left){B(c.eq(v_feature_181.get(),c.load("m_drivers_logitech_shared_receiver",super::m_drivers_logitech_shared_receiver::init,"DEVICE_CONNECTION")?))}else{left}};if c.truth(left){{let left=B(c.eq(v_address_182.get(),D(17.0)));if !c.truth(left){B(c.eq(v_address_182.get(),D(12.0)))}else{left}}}else{left}};if c.truth(left){c.method(c.load("m_logitech_index",super::m_logitech_index::init,"BOLT_PAIRING_SLOTS")?,S("some"),&[c.func(v_callback_189,false,Some(this),&[v_slot_180])])?}else{left}}){{

let _=c.method(this,S("onLink"),&[c.obj(&[(S("index"),c.val(v_slot_180)),
(S("wpid"),D((c.int(D((c.int(v_wpidHigh_185.get())<<(c.int(D(8.0))&31))as f64))|c.int(v_wpidLow_184.get()))as f64)),
(S("online"),B(c.eq(D((c.int(v_flags_183.get())&c.int(D(64.0)))as f64),D(0.0))))])])?;
return Ok(U);
}}
if c.truth({let left={let left=B(c.eq(D((c.int(v_address_182.get())&c.int(D(15.0)))as f64),D(0.0)));if c.truth(left){B(!c.eq(v_feature_181.get(),D(143.0)))}else{left}};if c.truth(left){B(!c.eq(v_feature_181.get(),D(255.0)))}else{left}}){{
let v_endpoint_191=Cell::new(U);
store(&v_endpoint_191,c.method(c.get(this,S("endpoints"))?,S("get"),&[c.val(v_slot_180)])?);
if c.truth(v_endpoint_191.get()){{

let _='v_opt_192: {{let recv=this;let meth={let optional=c.get(recv,S("trace"))?;if optional.nil(){break 'v_opt_192 U;}optional};c.call(meth,recv,&[c.obj(&[(S("slot"),c.val(v_slot_180)),
(S("feature"),v_feature_181.get()),
(S("outcome"),S("notification"))])])?}};
let _=c.method(v_endpoint_191.get(),S("notify"),&[v_event_177.get()])?;
}}
}}else{{

let _='v_opt_193: {{let recv=this;let meth={let optional=c.get(recv,S("trace"))?;if optional.nil(){break 'v_opt_193 U;}optional};c.call(meth,recv,&[c.obj(&[(S("slot"),c.val(v_slot_180)),
(S("feature"),v_feature_181.get()),
(S("outcome"),S("ignored"))])])?}};
}}
}
Ok(U)
}
// LogitechSharedReceiver_fields @ 0
fn v_LogitechSharedReceiver_fields_175(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

let _={let obj=this;let key=S("device");c.set(obj,key,U)?};
let _={let obj=this;let key=S("onLink");c.set(obj,key,U)?};
let _={let obj=this;let key=S("trace");c.set(obj,key,U)?};
let _={let obj=this;let key=S("reportDevices");c.set(obj,key,c.new_(c.global("Map"),&[])?)?};
let _={let obj=this;let key=S("listening");c.set(obj,key,c.new_(c.global("Set"),&[])?)?};
let _={let obj=this;let key=S("endpoints");c.set(obj,key,c.new_(c.global("Map"),&[])?)?};
let _={let obj=this;let key=S("lifetime");c.set(obj,key,c.new_(c.global("AbortController"),&[])?)?};
let _={let obj=this;let key=S("opening");c.set(obj,key,Null)?};
let _={let obj=this;let key=S("tail");c.set(obj,key,c.method(c.global("Promise"),S("resolve"),&[])?)?};
let _={let obj=this;let key=S("pending");c.set(obj,key,Null)?};
let _={let obj=this;let key=S("softwareId");c.set(obj,key,D(0.0))?};
let _={let obj=this;let key=S("staleReplies");c.set(obj,key,c.new_(c.global("Map"),&[])?)?};
let _={let obj=this;let key=S("pairingRetryAfter");c.set(obj,key,D(0.0))?};
let _={let obj=this;let key=S("onReport");c.set(obj,key,c.func(v_callback_176,false,Some(this),&[]))?};
}
Ok(U)
}
// LogitechReceiverEndpoint_constructor @ 315
fn v_LogitechReceiverEndpoint_constructor_194(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_receiver_195=Cell::new(U);
let v_slot_196=Cell::new(U);
let v_productName_197=Cell::new(U);
store(&v_receiver_195,arg(args,0));
store(&v_slot_196,arg(args,1));
store(&v_productName_197,arg(args,2));
{

let _={let obj=this;let key=S("receiver");c.set(obj,key,v_receiver_195.get())?};
let _={let obj=this;let key=S("slot");c.set(obj,key,v_slot_196.get())?};
let _={let obj=this;let key=S("productName");c.set(obj,key,v_productName_197.get())?};
}
Ok(U)
}
// LogitechReceiverEndpoint_vendorId @ 320
fn v_LogitechReceiverEndpoint_vendorId_198(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.get(c.get(c.get(this,S("receiver"))?,S("device"))?,S("vendorId"))?);
}
Ok(U)
}
// LogitechReceiverEndpoint_productId @ 321
fn v_LogitechReceiverEndpoint_productId_199(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.get(c.get(c.get(this,S("receiver"))?,S("device"))?,S("productId"))?);
}
Ok(U)
}
// LogitechReceiverEndpoint_collections @ 322
fn v_LogitechReceiverEndpoint_collections_200(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.get(c.get(c.get(this,S("receiver"))?,S("device"))?,S("collections"))?);
}
Ok(U)
}
// LogitechReceiverEndpoint_opened @ 323
fn v_LogitechReceiverEndpoint_opened_201(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(B(!c.eq(c.get(this,S("session"))?,Null)));
}
Ok(U)
}
// LogitechReceiverEndpoint_isOnline @ 324
fn v_LogitechReceiverEndpoint_isOnline_202(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.get(this,S("online"))?);
}
Ok(U)
}
// LogitechReceiverEndpoint_open @ 325
fn v_LogitechReceiverEndpoint_open_203(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

if c.truth(c.get(this,S("session"))?){return Ok(U);}
if c.truth(B(!c.truth(c.get(this,S("online"))?))){return Err(c.new_(c.global("Error"),&[S("The Logitech peripheral is offline.")])?);}
let _=c.method(c.get(this,S("receiver"))?,S("attach"),&[this])?;
let _={let obj=this;let key=S("session");c.set(obj,key,c.new_(c.global("AbortController"),&[])?)?};
}
Ok(U)
}
// LogitechReceiverEndpoint_close @ 333
fn v_LogitechReceiverEndpoint_close_204(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

let _='v_opt_205: {{let recv=c.get(this,S("session"))?;if recv.nil(){break 'v_opt_205 U;}c.method(recv,S("abort"),&[c.new_(c.global("Error"),&[S("The Logitech peripheral disconnected.")])?])?}};
let _={let obj=this;let key=S("session");c.set(obj,key,Null)?};
let _=c.method(c.get(this,S("receiver"))?,S("detach"),&[this])?;
let _=c.method(c.get(this,S("listeners"))?,S("clear"),&[])?;
}
Ok(U)
}
// LogitechReceiverEndpoint_setOnline @ 339
fn v_LogitechReceiverEndpoint_setOnline_206(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_online_207=Cell::new(U);
store(&v_online_207,arg(args,0));
{

let _={let obj=this;let key=S("online");c.set(obj,key,v_online_207.get())?};
if c.truth(B(!c.truth(v_online_207.get()))){{

if c.truth(c.get(this,S("session"))?){{

let _=c.method(c.get(this,S("session"))?,S("abort"),&[c.new_(c.global("Error"),&[S("The Logitech peripheral is offline.")])?])?;
let _={let obj=this;let key=S("session");c.set(obj,key,c.new_(c.global("AbortController"),&[])?)?};
}}
}}
}
Ok(U)
}
// LogitechReceiverEndpoint_sendReport @ 356
fn v_LogitechReceiverEndpoint_sendReport_208(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Err(c.new_(c.global("Error"),&[S("Use the Logitech receiver request queue.")])?);
}
Ok(U)
}
// LogitechReceiverEndpoint_sendFeatureReport @ 357
fn v_LogitechReceiverEndpoint_sendFeatureReport_209(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Err(c.new_(c.global("Error"),&[S("The receiver uses HID++ output reports.")])?);
}
Ok(U)
}
// LogitechReceiverEndpoint_receiveFeatureReport @ 358
fn v_LogitechReceiverEndpoint_receiveFeatureReport_210(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Err(c.new_(c.global("Error"),&[S("The receiver uses HID++ input reports.")])?);
}
Ok(U)
}
// LogitechReceiverEndpoint_addEventListener @ 359
fn v_LogitechReceiverEndpoint_addEventListener_211(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v__type_212=Cell::new(U);
let v_listener_213=Cell::new(U);
store(&v__type_212,arg(args,0));
store(&v_listener_213,arg(args,1));
{

let _=c.method(c.get(this,S("listeners"))?,S("add"),&[v_listener_213.get()])?;
}
Ok(U)
}
// LogitechReceiverEndpoint_removeEventListener @ 360
fn v_LogitechReceiverEndpoint_removeEventListener_214(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v__type_215=Cell::new(U);
let v_listener_216=Cell::new(U);
store(&v__type_215,arg(args,0));
store(&v_listener_216,arg(args,1));
{

let _=c.method(c.get(this,S("listeners"))?,S("delete"),&[v_listener_216.get()])?;
}
Ok(U)
}
// LogitechReceiverEndpoint_notify @ 361
fn v_LogitechReceiverEndpoint_notify_217(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_event_218=Cell::new(U);
store(&v_event_218,arg(args,0));
{
let v_report_219=Cell::new(U);
let v_scoped_220=Cell::new(U);
if c.truth(B(!c.truth(c.get(this,S("online"))?))){return Ok(U);}
store(&v_report_219,c.new_(c.global("Event"),&[S("inputreport")])?);
store(&v_scoped_220,c.method(c.global("Object"),S("assign"),&[v_report_219.get(),c.obj(&[(S("device"),this),
(S("reportId"),c.get(v_event_218.get(),S("reportId"))?),
(S("data"),c.get(v_event_218.get(),S("data"))?)])])?);
{'v_loop_221: for elem in c.items(c.get(this,S("listeners"))?)?{c.step()?;let v_listener_222=Cell::new(U);store(&v_listener_222,elem);'v_loop_221_next: {let _=c.call(v_listener_222.get(),U,&[v_scoped_220.get()])?;}}}
}
Ok(U)
}
// callback @ 350
fn v_callback_224(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_reportId_225=Cell::new(U);
let v_body_226=Cell::new(U);
let v_timeoutMs_227=Cell::new(U);
store(&v_reportId_225,arg(args,0));
store(&v_body_226,arg(args,1));
store(&v_timeoutMs_227,arg(args,2));
{

if c.truth({let left={let left=B(!c.truth(c.get(this,S("session"))?));if !c.truth(left){B(!c.truth(c.get(this,S("online"))?))}else{left}};if !c.truth(left){B(!c.eq(c.get(v_body_226.get(),D(0.0))?,c.get(this,S("slot"))?))}else{left}}){{

return Ok(c.method(c.global("Promise"),S("reject"),&[c.new_(c.global("Error"),&[S("The Logitech peripheral is unavailable on this slot.")])?])?);
}}
return Ok(c.method(c.get(this,S("receiver"))?,S("request"),&[v_reportId_225.get(),v_body_226.get(),v_timeoutMs_227.get(),c.get(c.get(this,S("session"))?,S("signal"))?])?);
}
Ok(U)
}
// LogitechReceiverEndpoint_fields @ 0
fn v_LogitechReceiverEndpoint_fields_223(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

let _={let obj=this;let key=S("receiver");c.set(obj,key,U)?};
let _={let obj=this;let key=S("slot");c.set(obj,key,U)?};
let _={let obj=this;let key=S("productName");c.set(obj,key,U)?};
let _={let obj=this;let key=S("listeners");c.set(obj,key,c.new_(c.global("Set"),&[])?)?};
let _={let obj=this;let key=S("session");c.set(obj,key,Null)?};
let _={let obj=this;let key=S("online");c.set(obj,key,B(true))?};
let _={let obj=this;let key=S("request");c.set(obj,key,c.func(v_callback_224,false,Some(this),&[]))?};
}
Ok(U)
}
