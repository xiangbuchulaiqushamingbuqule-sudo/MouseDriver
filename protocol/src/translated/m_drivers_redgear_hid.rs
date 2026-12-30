// Native Rust port of @openmouse/protocol 0.92.0. AGPL-3.0-or-later. See tools/translate.mjs.
// drivers/redgear/hid.js
use crate::*;
pub(super) fn init(c:&Ctx)->R{
let this=U;
c.define("m_drivers_redgear_hid","featurePayload",c.func(v_featurePayload_1,false,None,&[]));
c.define("m_drivers_redgear_hid","hasStatusCollection",c.func(v_hasStatusCollection_6,false,None,&[]));
c.define("m_drivers_redgear_hid","RedgearX13HidClient",{let class=c.class("RedgearX13HidClient",U,c.func(v_RedgearX13HidClient_fields_144,false,None,&[]),c.func(v_RedgearX13HidClient_constructor_15,false,None,&[]),&[(true,false,"isSupported",c.func(v_RedgearX13HidClient_isSupported_17,false,None,&[])),
(false,false,"getDpiOptions",c.func(v_RedgearX13HidClient_getDpiOptions_19,false,None,&[])),
(false,false,"setActiveDpiStage",c.func(v_RedgearX13HidClient_setActiveDpiStage_21,false,None,&[])),
(false,false,"open",c.func(v_RedgearX13HidClient_open_23,true,None,&[])),
(false,false,"close",c.func(v_RedgearX13HidClient_close_27,true,None,&[])),
(false,false,"getRawStatusReport",c.func(v_RedgearX13HidClient_getRawStatusReport_30,false,None,&[])),
(false,false,"readStatus",c.func(v_RedgearX13HidClient_readStatus_32,false,None,&[])),
(false,false,"serialize",c.func(v_RedgearX13HidClient_serialize_37,false,None,&[])),
(false,false,"transfer",c.func(v_RedgearX13HidClient_transfer_44,true,None,&[])),
(false,false,"freshPayload",c.func(v_RedgearX13HidClient_freshPayload_57,true,None,&[])),
(false,false,"setDpi",c.func(v_RedgearX13HidClient_setDpi_62,false,None,&[])),
(false,false,"setPollingRate",c.func(v_RedgearX13HidClient_setPollingRate_66,false,None,&[])),
(false,false,"setLighting",c.func(v_RedgearX13HidClient_setLighting_70,false,None,&[])),
(false,false,"freshButtons",c.func(v_RedgearX13HidClient_freshButtons_75,true,None,&[])),
(false,false,"setButtonMapping",c.func(v_RedgearX13HidClient_setButtonMapping_81,false,None,&[])),
(false,false,"writeSetting",c.func(v_RedgearX13HidClient_writeSetting_96,false,None,&[])),
(false,false,"readStatusNow",c.func(v_RedgearX13HidClient_readStatusNow_111,true,None,&[]))]);class});
Ok(U)
}
// featurePayload @ 2
fn v_featurePayload_1(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_view_2=Cell::new(U);
let v_reportId_3=Cell::new(U);
let v_payloadLength_4=Cell::new(U);
store(&v_view_2,arg(args,0));
store(&v_reportId_3,arg(args,1));
store(&v_payloadLength_4,arg(args,2));
{
let v_bytes_5=Cell::new(U);
store(&v_bytes_5,c.new_(c.global("Uint8Array"),&[c.get(v_view_2.get(),S("buffer"))?,c.get(v_view_2.get(),S("byteOffset"))?,c.get(v_view_2.get(),S("byteLength"))?])?);
if c.truth(B(!c.eq(c.get(v_bytes_5.get(),S("length"))?,c.add(v_payloadLength_4.get(),D(1.0))))){return Ok(v_bytes_5.get());}
if c.truth(B(!c.eq(c.get(v_bytes_5.get(),D(0.0))?,v_reportId_3.get()))){return Err(c.new_(c.global("Error"),&[S("Unexpected X13 Pro report ID")])?);}
return Ok(c.method(v_bytes_5.get(),S("subarray"),&[D(1.0)])?);
}
Ok(U)
}
// callback @ 14
fn v_callback_12(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_bits_13=Cell::new(U);
let v_item_14=Cell::new(U);
store(&v_bits_13,arg(args,0));
store(&v_item_14,arg(args,1));
Ok(c.add(v_bits_13.get(),D(c.num(c.get(v_item_14.get(),S("reportSize"))?)*c.num(c.get(v_item_14.get(),S("reportCount"))?))))
}
// callback @ 13
fn v_callback_10(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_report_11=Cell::new(U);
store(&v_report_11,arg(args,0));
Ok({let left=B(c.eq(c.get(v_report_11.get(),S("reportId"))?,c.load("m_redgear_index",super::m_redgear_index::init,"REDGEAR_X13_STATUS_REPORT_ID")?));if c.truth(left){B(c.eq(c.method(c.get(v_report_11.get(),S("items"))?,S("reduce"),&[c.func(v_callback_12,false,Some(this),&[]),D(0.0)])?,D(c.num(D(c.num(c.load("m_redgear_index",super::m_redgear_index::init,"REDGEAR_X13_STATUS_BYTES")?)-c.num(D(1.0))))*c.num(D(8.0)))))}else{left}})
}
// callback @ 11
fn v_callback_8(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_collection_9=Cell::new(U);
store(&v_collection_9,arg(args,0));
Ok({let left={let left={let left=B(c.eq(c.get(v_collection_9.get(),S("usagePage"))?,c.load("m_redgear_index",super::m_redgear_index::init,"REDGEAR_X13_USAGE_PAGE")?));if c.truth(left){B(c.eq(c.get(v_collection_9.get(),S("usage"))?,c.load("m_redgear_index",super::m_redgear_index::init,"REDGEAR_X13_USAGE")?))}else{left}};if c.truth(left){c.method(c.get(v_collection_9.get(),S("featureReports"))?,S("some"),&[c.func(v_callback_10,false,Some(this),&[])])?}else{left}};if !c.truth(left){c.call(c.load("m_drivers_redgear_hid",super::m_drivers_redgear_hid::init,"hasStatusCollection")?,U,&[c.get(v_collection_9.get(),S("children"))?])?}else{left}})
}
// hasStatusCollection @ 10
fn v_hasStatusCollection_6(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_collections_7=Cell::new(U);
store(&v_collections_7,arg(args,0));
{

return Ok(c.method(v_collections_7.get(),S("some"),&[c.func(v_callback_8,false,Some(this),&[])])?);
}
Ok(U)
}
// RedgearX13HidClient_constructor @ 29
fn v_RedgearX13HidClient_constructor_15(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_16=Cell::new(U);
store(&v_device_16,arg(args,0));
{

let _={let obj=this;let key=S("device");c.set(obj,key,v_device_16.get())?};
}
Ok(U)
}
// RedgearX13HidClient_isSupported @ 32
fn v_RedgearX13HidClient_isSupported_17(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_18=Cell::new(U);
store(&v_device_18,arg(args,0));
{

return Ok({let left={let left=B(c.eq(c.get(v_device_18.get(),S("vendorId"))?,c.load("m_redgear_index",super::m_redgear_index::init,"REDGEAR_X13_VENDOR_ID")?));if c.truth(left){B(c.eq(c.get(v_device_18.get(),S("productId"))?,c.load("m_redgear_index",super::m_redgear_index::init,"REDGEAR_X13_PRODUCT_ID")?))}else{left}};if c.truth(left){c.call(c.load("m_drivers_redgear_hid",super::m_drivers_redgear_hid::init,"hasStatusCollection")?,U,&[c.get(v_device_18.get(),S("collections"))?])?}else{left}});
}
Ok(U)
}
// RedgearX13HidClient_getDpiOptions @ 37
fn v_RedgearX13HidClient_getDpiOptions_19(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.list(&{let mut v_v_20=Vec::new();v_v_20.extend(c.items(c.load("m_redgear_index",super::m_redgear_index::init,"REDGEAR_X13_DPI")?)?);v_v_20}));
}
Ok(U)
}
// RedgearX13HidClient_setActiveDpiStage @ 40
fn v_RedgearX13HidClient_setActiveDpiStage_21(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_stage_22=Cell::new(U);
store(&v_stage_22,arg(args,0));
{

if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_stage_22.get()])?));if !c.truth(left){B(c.cmp(v_stage_22.get(),D(0.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_stage_22.get(),c.get(c.load("m_redgear_index",super::m_redgear_index::init,"REDGEAR_X13_DPI")?,S("length"))?)>=0.0)}else{left}}){return Ok(c.method(c.global("Promise"),S("reject"),&[c.new_(c.global("RangeError"),&[S("Invalid X13 Pro DPI stage")])?])?);}
return Ok(c.method(this,S("setDpi"),&[c.get(c.load("m_redgear_index",super::m_redgear_index::init,"REDGEAR_X13_DPI")?,v_stage_22.get())?])?);
}
Ok(U)
}
// callback @ 55
fn v_callback_26(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_generation_24=caps[0];


{

let _=c.wait(c.method(c.get(this,S("device"))?,S("open"),&[])?)?;
if c.truth(B(!c.eq(c.val(v_generation_24),c.get(this,S("generation"))?))){{

if c.truth(c.get(c.get(this,S("device"))?,S("opened"))?){let _=c.wait(c.method(c.get(this,S("device"))?,S("close"),&[])?)?;}
return Err(c.new_(c.global("Error"),&[S("X13 Pro disconnected while opening")])?);
}}
}
Ok(U)
}
// RedgearX13HidClient_open @ 47
fn v_RedgearX13HidClient_open_23(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_generation_24=c.slot(U);
let v_task_25=Cell::new(U);
if c.truth(B(!c.truth(c.method(c.load("m_drivers_redgear_hid",super::m_drivers_redgear_hid::init,"RedgearX13HidClient")?,S("isSupported"),&[c.get(this,S("device"))?])?))){return Err(c.new_(c.global("Error"),&[S("Unsupported X13 Pro HID interface")])?);}
if c.truth(c.get(this,S("opening"))?){return Ok(c.get(this,S("opening"))?);}
if c.truth(c.get(c.get(this,S("device"))?,S("opened"))?){return Ok(U);}
c.assign(v_generation_24,c.get(this,S("generation"))?);
store(&v_task_25,c.call(c.func(v_callback_26,true,Some(this),&[v_generation_24]),U,&[])?);
let _={let obj=this;let key=S("opening");c.set(obj,key,v_task_25.get())?};
{let result=(||->Result<Flow,V>{{

let _=c.wait(v_task_25.get())?;
}Ok(Flow::Next)})();{

if c.truth(B(c.eq(c.get(this,S("opening"))?,v_task_25.get()))){let _={let obj=this;let key=S("opening");c.set(obj,key,Null)?};}
}match result? {Flow::Next=>{},Flow::Return(v)=>{return Ok(v);},Flow::Break=>{unreachable!();},Flow::Continue=>{unreachable!();}}}
}
Ok(U)
}
// callback @ 80
fn v_callback_29(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(U)
}
// RedgearX13HidClient_close @ 72
fn v_RedgearX13HidClient_close_27(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

let _={let obj=this;let key=S("generation");let old=c.get(obj,key)?;let new=c.add(old,D(1.0));c.set(obj,key,new)?;old};
let _={let obj=this;let key=S("pending");c.set(obj,key,Null)?};
let _={let obj=this;let key=S("queue");c.set(obj,key,c.method(c.global("Promise"),S("resolve"),&[])?)?};
let _={let obj=this;let key=S("rawStatus");c.set(obj,key,Null)?};
let _={let obj=this;let key=S("readFailed");c.set(obj,key,B(false))?};
let _={let obj=this;let key=S("lastError");c.set(obj,key,Null)?};
let _={let obj=this;let key=S("buttons");c.set(obj,key,Null)?};
let _=c.wait('v_opt_28: {{let recv=c.get(this,S("opening"))?;if recv.nil(){break 'v_opt_28 U;}c.method(recv,S("catch"),&[c.func(v_callback_29,false,Some(this),&[])])?}})?;
if c.truth(c.get(c.get(this,S("device"))?,S("opened"))?){let _=c.wait(c.method(c.get(this,S("device"))?,S("close"),&[])?)?;}
}
Ok(U)
}
// RedgearX13HidClient_getRawStatusReport @ 85
fn v_RedgearX13HidClient_getRawStatusReport_30(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok({let left='v_opt_31: {{let recv=c.get(this,S("rawStatus"))?;if recv.nil(){break 'v_opt_31 U;}c.method(recv,S("slice"),&[])?}};if left.nil(){Null}else{left}});
}
Ok(U)
}
// callback @ 91
fn v_callback_34(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(c.method(this,S("readStatusNow"),&[])?)
}
// callback @ 98
fn v_callback_35(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(U)
}
// callback @ 94
fn v_callback_36(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_task_33=caps[0];


{

if c.truth(B(c.eq(c.get(this,S("pending"))?,c.val(v_task_33)))){let _={let obj=this;let key=S("pending");c.set(obj,key,Null)?};}
}
Ok(U)
}
// RedgearX13HidClient_readStatus @ 88
fn v_RedgearX13HidClient_readStatus_32(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_task_33=c.slot(U);
if c.truth(c.get(this,S("pending"))?){return Ok(c.get(this,S("pending"))?);}
c.assign(v_task_33,c.method(this,S("serialize"),&[c.func(v_callback_34,false,Some(this),&[])])?);
let _={let obj=this;let key=S("pending");c.set(obj,key,c.val(v_task_33))?};
let _={let _=c.method(c.method(c.val(v_task_33),S("finally"),&[c.func(v_callback_36,false,Some(this),&[v_task_33])])?,S("catch"),&[c.func(v_callback_35,false,Some(this),&[])])?;U};
return Ok(c.val(v_task_33));
}
Ok(U)
}
// callback @ 103
fn v_callback_41(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_generation_39=caps[0];
let v_action_38=caps[1];


{

if c.truth(B(!c.eq(c.val(v_generation_39),c.get(this,S("generation"))?))){return Err(c.new_(c.global("Error"),&[S("X13 Pro disconnected before queued transfer")])?);}
return Ok(c.call(c.val(v_action_38),U,&[])?);
}
Ok(U)
}
// callback @ 108
fn v_callback_42(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(U)
}
// callback @ 108
fn v_callback_43(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(U)
}
// RedgearX13HidClient_serialize @ 101
fn v_RedgearX13HidClient_serialize_37(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_action_38=c.slot(U);
c.assign(v_action_38,arg(args,0));
{
let v_generation_39=c.slot(U);
let v_task_40=Cell::new(U);
c.assign(v_generation_39,c.get(this,S("generation"))?);
store(&v_task_40,c.method(c.get(this,S("queue"))?,S("then"),&[c.func(v_callback_41,false,Some(this),&[v_generation_39,v_action_38])])?);
let _={let obj=this;let key=S("queue");c.set(obj,key,c.method(v_task_40.get(),S("then"),&[c.func(v_callback_42,false,Some(this),&[]),c.func(v_callback_43,false,Some(this),&[])])?)?};
return Ok(v_task_40.get());
}
Ok(U)
}
// callback @ 121
fn v_callback_55(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_timedOut_50=caps[0];
let v_reject_54=caps[1];


{

let _={c.assign(v_timedOut_50,B(true))};
let _=c.call(c.val(v_reject_54),U,&[c.new_(c.global("Error"),&[S("X13 Pro transfer timed out; reconnect before retrying")])?])?;
}
Ok(U)
}
// callback @ 120
fn v_callback_52(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_timedOut_50=caps[0];
let v_timer_49=caps[1];
let v___53=Cell::new(U);
let v_reject_54=c.slot(U);
store(&v___53,arg(args,0));
c.assign(v_reject_54,arg(args,1));
{

let _={c.assign(v_timer_49,c.call(c.global("setTimeout"),U,&[c.func(v_callback_55,false,Some(this),&[v_timedOut_50,v_reject_54]),D(2000.0)])?)};
}
Ok(U)
}
// RedgearX13HidClient_transfer @ 111
fn v_RedgearX13HidClient_transfer_44(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_action_45=Cell::new(U);
let v_optional_46=Cell::new(U);
store(&v_action_45,arg(args,0));
let v_v_47=arg(args,1);store(&v_optional_46,if v_v_47.undef(){B(false)}else{v_v_47});
{
let v_generation_48=Cell::new(U);
let v_timer_49=c.slot(U);
let v_timedOut_50=c.slot(U);
store(&v_generation_48,c.get(this,S("generation"))?);
if c.truth(c.get(this,S("readFailed"))?){return Err(c.new_(c.global("Error"),&[S("X13 Pro transport unavailable; reconnect before changing settings")])?);}
c.assign(v_timer_49,U);
c.assign(v_timedOut_50,B(false));
{let result=match (||->Result<Flow,V>{{
let v_value_51=Cell::new(U);
store(&v_value_51,c.wait(c.method(c.global("Promise"),S("race"),&[c.list(&[c.call(v_action_45.get(),U,&[])?,c.new_(c.global("Promise"),&[c.func(v_callback_52,false,Some(this),&[v_timedOut_50,v_timer_49])])?])])?)?);
if c.truth(B(!c.eq(v_generation_48.get(),c.get(this,S("generation"))?))){return Err(c.new_(c.global("Error"),&[S("X13 Pro disconnected during transfer")])?);}
return Ok(Flow::Return(v_value_51.get()));
}Ok(Flow::Next)})(){Err(caught)=>(||->Result<Flow,V>{let v_error_56=Cell::new(U);store(&v_error_56,caught);{

if c.truth({let left=B(c.eq(v_generation_48.get(),c.get(this,S("generation"))?));if c.truth(left){{let left=B(!c.truth(v_optional_46.get()));if !c.truth(left){c.val(v_timedOut_50)}else{left}}}else{left}}){{

let _={let obj=this;let key=S("readFailed");c.set(obj,key,B(true))?};
let _={let obj=this;let key=S("rawStatus");c.set(obj,key,Null)?};
let _={let obj=this;let key=S("buttons");c.set(obj,key,Null)?};
let _={let obj=this;let key=S("lastError");c.set(obj,key,{if c.truth(B(c.is_a(v_error_56.get(),c.global("Error")))){c.get(v_error_56.get(),S("message"))?}else{c.call(c.global("String"),U,&[v_error_56.get()])?}})?};
}}
return Err(v_error_56.get());
}Ok(Flow::Next)})(),other=>other};{

if c.truth(B(!c.eq(c.val(v_timer_49),U))){let _=c.call(c.global("clearTimeout"),U,&[c.val(v_timer_49)])?;}
}match result? {Flow::Next=>{},Flow::Return(v)=>{return Ok(v);},Flow::Break=>{unreachable!();},Flow::Continue=>{unreachable!();}}}
}
Ok(U)
}
// callback @ 146
fn v_callback_58(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_view_59=Cell::new(U);
let v_payload_60=Cell::new(U);
store(&v_view_59,c.wait(c.method(c.get(this,S("device"))?,S("receiveFeatureReport"),&[c.load("m_redgear_index",super::m_redgear_index::init,"REDGEAR_X13_STATUS_REPORT_ID")?])?)?);
let v_v_61=c.call(c.load("m_redgear_index",super::m_redgear_index::init,"redgearDecodeStatusPayload")?,U,&[c.call(c.load("m_drivers_redgear_hid",super::m_drivers_redgear_hid::init,"featurePayload")?,U,&[v_view_59.get(),c.load("m_redgear_index",super::m_redgear_index::init,"REDGEAR_X13_STATUS_REPORT_ID")?,D(c.num(c.load("m_redgear_index",super::m_redgear_index::init,"REDGEAR_X13_STATUS_BYTES")?)-c.num(D(1.0)))])?])?;store(&v_payload_60,c.get(v_v_61,S("payload"))?);
let _=c.call(c.load("m_redgear_index",super::m_redgear_index::init,"redgearDecodeSettings")?,U,&[v_payload_60.get()])?;
return Ok(v_payload_60.get());
}
Ok(U)
}
// RedgearX13HidClient_freshPayload @ 145
fn v_RedgearX13HidClient_freshPayload_57(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.method(this,S("transfer"),&[c.func(v_callback_58,true,Some(this),&[])])?);
}
Ok(U)
}
// callback @ 156
fn v_callback_64(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_dpi_63=caps[0];
let v_payload_65=Cell::new(U);
store(&v_payload_65,arg(args,0));
Ok(c.call(c.load("m_redgear_index",super::m_redgear_index::init,"redgearEncodeDpi")?,U,&[v_payload_65.get(),c.val(v_dpi_63)])?)
}
// RedgearX13HidClient_setDpi @ 153
fn v_RedgearX13HidClient_setDpi_62(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_dpi_63=c.slot(U);
c.assign(v_dpi_63,arg(args,0));
{

if c.truth(B(!c.truth(c.method(c.load("m_redgear_index",super::m_redgear_index::init,"REDGEAR_X13_DPI")?,S("includes"),&[c.val(v_dpi_63)])?))){return Ok(c.method(c.global("Promise"),S("reject"),&[c.new_(c.global("RangeError"),&[S("Unsupported X13 Pro DPI")])?])?);}
return Ok(c.method(this,S("writeSetting"),&[c.func(v_callback_64,false,Some(this),&[v_dpi_63]),c.val(v_dpi_63)])?);
}
Ok(U)
}
// callback @ 161
fn v_callback_68(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_rate_67=caps[0];
let v_payload_69=Cell::new(U);
store(&v_payload_69,arg(args,0));
Ok(c.call(c.load("m_redgear_index",super::m_redgear_index::init,"redgearEncodePollingRate")?,U,&[v_payload_69.get(),c.val(v_rate_67)])?)
}
// RedgearX13HidClient_setPollingRate @ 158
fn v_RedgearX13HidClient_setPollingRate_66(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_rate_67=c.slot(U);
c.assign(v_rate_67,arg(args,0));
{

if c.truth(B(!c.truth(c.method(c.load("m_redgear_index",super::m_redgear_index::init,"REDGEAR_X13_RATES")?,S("includes"),&[c.val(v_rate_67)])?))){return Ok(c.method(c.global("Promise"),S("reject"),&[c.new_(c.global("RangeError"),&[S("Unsupported X13 Pro polling rate")])?])?);}
return Ok(c.method(this,S("writeSetting"),&[c.func(v_callback_68,false,Some(this),&[v_rate_67]),c.val(v_rate_67)])?);
}
Ok(U)
}
// callback @ 171
fn v_callback_73(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_color_72=caps[0];
let v_payload_74=Cell::new(U);
store(&v_payload_74,arg(args,0));
Ok(c.call(c.load("m_redgear_index",super::m_redgear_index::init,"redgearEncodeStaticColor")?,U,&[v_payload_74.get(),c.val(v_color_72)])?)
}
// RedgearX13HidClient_setLighting @ 163
fn v_RedgearX13HidClient_setLighting_70(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_lighting_71=Cell::new(U);
store(&v_lighting_71,arg(args,0));
{
let v_color_72=c.slot(U);
if c.truth({let left={let left={let left={let left=B(!c.eq(c.get(v_lighting_71.get(),S("mode"))?,S("Static")));if !c.truth(left){B(!c.truth(c.get(v_lighting_71.get(),S("color"))?))}else{left}};if !c.truth(left){B(!c.truth(c.method(c.pattern("^#[0-9a-f]{6}$","i"),S("test"),&[c.get(v_lighting_71.get(),S("color"))?])?))}else{left}};if !c.truth(left){B(!c.loose(c.get(v_lighting_71.get(),S("brightness"))?,Null))}else{left}};if !c.truth(left){B(!c.loose(c.get(v_lighting_71.get(),S("speed"))?,Null))}else{left}}){return Ok(c.method(c.global("Promise"),S("reject"),&[c.new_(c.global("RangeError"),&[S("X13 Pro supports only static #rrggbb lighting; brightness/speed are unavailable")])?])?);}
c.assign(v_color_72,c.get(v_lighting_71.get(),S("color"))?);
return Ok(c.method(this,S("writeSetting"),&[c.func(v_callback_73,false,Some(this),&[v_color_72]),U])?);
}
Ok(U)
}
// callback @ 174
fn v_callback_78(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_view_79=Cell::new(U);
let v_payload_80=Cell::new(U);
store(&v_view_79,c.wait(c.method(c.get(this,S("device"))?,S("receiveFeatureReport"),&[D(4.0)])?)?);
store(&v_payload_80,c.method(c.call(c.load("m_drivers_redgear_hid",super::m_drivers_redgear_hid::init,"featurePayload")?,U,&[v_view_79.get(),D(4.0),D(2048.0)])?,S("slice"),&[])?);
let _=c.call(c.load("m_redgear_buttons",super::m_redgear_buttons::init,"redgearDecodeButtons")?,U,&[v_payload_80.get()])?;
return Ok(v_payload_80.get());
}
Ok(U)
}
// RedgearX13HidClient_freshButtons @ 173
fn v_RedgearX13HidClient_freshButtons_75(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_optional_76=Cell::new(U);
let v_v_77=arg(args,0);store(&v_optional_76,if v_v_77.undef(){B(false)}else{v_v_77});
{

return Ok(c.method(this,S("transfer"),&[c.func(v_callback_78,true,Some(this),&[]),v_optional_76.get()])?);
}
Ok(U)
}
// callback @ 194
fn v_callback_88(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_original_86=caps[0];
let v_byte_89=Cell::new(U);
let v_i_90=Cell::new(U);
store(&v_byte_89,arg(args,0));
store(&v_i_90,arg(args,1));
Ok(B(!c.eq(v_byte_89.get(),c.get(c.val(v_original_86),v_i_90.get())?)))
}
// callback @ 195
fn v_callback_92(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_target_87=caps[0];


Ok(c.method(c.get(this,S("device"))?,S("sendFeatureReport"),&[D(4.0),c.get(c.new_(c.global("Uint8Array"),&[c.val(v_target_87)])?,S("buffer"))?])?)
}
// callback @ 197
fn v_callback_93(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_target_87=caps[0];
let v_byte_94=Cell::new(U);
let v_i_95=Cell::new(U);
store(&v_byte_94,arg(args,0));
store(&v_i_95,arg(args,1));
Ok(B(!c.eq(v_byte_94.get(),c.get(c.val(v_target_87),v_i_95.get())?)))
}
// callback @ 185
fn v_callback_84(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_button_82=caps[0];
let v_action_83=caps[1];


{
let v_generation_85=Cell::new(U);
let v_original_86=c.slot(U);
let v_target_87=c.slot(U);
store(&v_generation_85,c.get(this,S("generation"))?);
let _=c.wait(c.method(this,S("open"),&[])?)?;
if c.truth(B(!c.eq(v_generation_85.get(),c.get(this,S("generation"))?))){return Err(c.new_(c.global("Error"),&[S("X13 Pro disconnected before button read")])?);}
c.assign(v_original_86,c.wait(c.method(this,S("freshButtons"),&[])?)?);
if c.truth(B(!c.eq(v_generation_85.get(),c.get(this,S("generation"))?))){return Err(c.new_(c.global("Error"),&[S("X13 Pro disconnected before button write")])?);}
c.assign(v_target_87,c.call(c.load("m_redgear_buttons",super::m_redgear_buttons::init,"redgearEncodeButton")?,U,&[c.val(v_original_86),c.val(v_button_82),c.val(v_action_83)])?);
if c.truth(c.method(c.val(v_target_87),S("some"),&[c.func(v_callback_88,false,Some(this),&[v_original_86])])?){{
let v_actual_91=Cell::new(U);
let _=c.wait(c.method(this,S("transfer"),&[c.func(v_callback_92,false,Some(this),&[v_target_87])])?)?;
store(&v_actual_91,c.wait(c.method(this,S("freshButtons"),&[])?)?);
if c.truth(c.method(v_actual_91.get(),S("some"),&[c.func(v_callback_93,false,Some(this),&[v_target_87])])?){{

let _={let obj=this;let key=S("readFailed");c.set(obj,key,B(true))?};
let _={let obj=this;let key=S("rawStatus");c.set(obj,key,Null)?};
let _={let obj=this;let key=S("buttons");c.set(obj,key,Null)?};
let _={let obj=this;let key=S("lastError");c.set(obj,key,S("Button read-back mismatch"))?};
return Err(c.new_(c.global("Error"),&[S("X13 Pro button read-back mismatch; reconnect and inspect the mouse")])?);
}}
}}
let _={let obj=this;let key=S("buttons");c.set(obj,key,c.call(c.load("m_redgear_buttons",super::m_redgear_buttons::init,"redgearDecodeButtons")?,U,&[c.val(v_target_87)])?)?};
}
Ok(U)
}
// RedgearX13HidClient_setButtonMapping @ 181
fn v_RedgearX13HidClient_setButtonMapping_81(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_button_82=c.slot(U);
let v_action_83=c.slot(U);
c.assign(v_button_82,arg(args,0));
c.assign(v_action_83,arg(args,1));
{

if c.truth({let left=B(!c.truth(c.method(c.load("m_redgear_buttons",super::m_redgear_buttons::init,"X13_BUTTON_NAMES")?,S("includes"),&[c.val(v_button_82)])?));if !c.truth(left){B(!c.truth(c.method(c.load("m_redgear_buttons",super::m_redgear_buttons::init,"X13_BUTTON_ACTIONS")?,S("includes"),&[c.val(v_action_83)])?))}else{left}}){return Ok(c.method(c.global("Promise"),S("reject"),&[c.new_(c.global("RangeError"),&[S("Unsupported X13 Pro button/action")])?])?);}
return Ok(c.method(this,S("serialize"),&[c.func(v_callback_84,true,Some(this),&[v_button_82,v_action_83])])?);
}
Ok(U)
}
// callback @ 218
fn v_callback_103(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_original_101=caps[0];
let v_byte_104=Cell::new(U);
let v_index_105=Cell::new(U);
store(&v_byte_104,arg(args,0));
store(&v_index_105,arg(args,1));
Ok(B(!c.eq(v_byte_104.get(),c.get(c.val(v_original_101),v_index_105.get())?)))
}
// callback @ 219
fn v_callback_107(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_target_102=caps[0];


Ok(c.method(c.get(this,S("device"))?,S("sendFeatureReport"),&[c.load("m_redgear_index",super::m_redgear_index::init,"REDGEAR_X13_STATUS_REPORT_ID")?,c.get(c.new_(c.global("Uint8Array"),&[c.val(v_target_102)])?,S("buffer"))?])?)
}
// callback @ 221
fn v_callback_108(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_target_102=caps[0];
let v_byte_109=Cell::new(U);
let v_index_110=Cell::new(U);
store(&v_byte_109,arg(args,0));
store(&v_index_110,arg(args,1));
Ok(B(!c.eq(v_byte_109.get(),c.get(c.val(v_target_102),v_index_110.get())?)))
}
// callback @ 209
fn v_callback_99(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_encode_97=caps[0];
let v_result_98=caps[1];


{
let v_generation_100=Cell::new(U);
let v_original_101=c.slot(U);
let v_target_102=c.slot(U);
store(&v_generation_100,c.get(this,S("generation"))?);
let _=c.wait(c.method(this,S("open"),&[])?)?;
if c.truth(B(!c.eq(v_generation_100.get(),c.get(this,S("generation"))?))){return Err(c.new_(c.global("Error"),&[S("X13 Pro disconnected while opening")])?);}
c.assign(v_original_101,c.wait(c.method(this,S("freshPayload"),&[])?)?);
if c.truth(B(!c.eq(v_generation_100.get(),c.get(this,S("generation"))?))){return Err(c.new_(c.global("Error"),&[S("X13 Pro disconnected before settings write")])?);}
c.assign(v_target_102,c.call(c.val(v_encode_97),U,&[c.val(v_original_101)])?);
if c.truth(c.method(c.val(v_target_102),S("some"),&[c.func(v_callback_103,false,Some(this),&[v_original_101])])?){{
let v_actual_106=Cell::new(U);
let _=c.wait(c.method(this,S("transfer"),&[c.func(v_callback_107,false,Some(this),&[v_target_102])])?)?;
store(&v_actual_106,c.wait(c.method(this,S("freshPayload"),&[])?)?);
if c.truth(c.method(v_actual_106.get(),S("some"),&[c.func(v_callback_108,false,Some(this),&[v_target_102])])?){{

let _={let obj=this;let key=S("readFailed");c.set(obj,key,B(true))?};
let _={let obj=this;let key=S("rawStatus");c.set(obj,key,Null)?};
let _={let obj=this;let key=S("lastError");c.set(obj,key,S("Settings read-back mismatch"))?};
return Err(c.new_(c.global("Error"),&[S("X13 Pro settings read-back mismatch; reconnect and inspect the mouse before retrying")])?);
}}
}}
let _={let obj=this;let key=S("rawStatus");c.set(obj,key,c.new_(c.global("Uint8Array"),&[c.load("m_redgear_index",super::m_redgear_index::init,"REDGEAR_X13_STATUS_BYTES")?])?)?};
let _={let obj=c.get(this,S("rawStatus"))?;let key=D(0.0);c.set(obj,key,c.load("m_redgear_index",super::m_redgear_index::init,"REDGEAR_X13_STATUS_REPORT_ID")?)?};
let _=c.method(c.get(this,S("rawStatus"))?,S("set"),&[c.val(v_target_102),D(1.0)])?;
return Ok(c.val(v_result_98));
}
Ok(U)
}
// RedgearX13HidClient_writeSetting @ 208
fn v_RedgearX13HidClient_writeSetting_96(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_encode_97=c.slot(U);
let v_result_98=c.slot(U);
c.assign(v_encode_97,arg(args,0));
c.assign(v_result_98,arg(args,1));
{

return Ok(c.method(this,S("serialize"),&[c.func(v_callback_99,true,Some(this),&[v_encode_97,v_result_98])])?);
}
Ok(U)
}
// callback @ 246
fn v_callback_123(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_reject_122=caps[0];


Ok(c.call(c.val(v_reject_122),U,&[c.new_(c.global("Error"),&[S("Status read timed out")])?])?)
}
// callback @ 245
fn v_callback_120(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_timer_115=caps[0];
let v___121=Cell::new(U);
let v_reject_122=c.slot(U);
store(&v___121,arg(args,0));
c.assign(v_reject_122,arg(args,1));
{

let _={c.assign(v_timer_115,c.call(c.global("setTimeout"),U,&[c.func(v_callback_123,false,Some(this),&[v_reject_122]),D(2000.0)])?)};
}
Ok(U)
}
// callback @ 259
fn v_callback_131(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_n_132=Cell::new(U);
let v_item_133=Cell::new(U);
store(&v_n_132,arg(args,0));
store(&v_item_133,arg(args,1));
Ok(c.add(v_n_132.get(),D(c.num(c.get(v_item_133.get(),S("reportSize"))?)*c.num(c.get(v_item_133.get(),S("reportCount"))?))))
}
// callback @ 258
fn v_callback_129(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_r_130=Cell::new(U);
store(&v_r_130,arg(args,0));
Ok({let left=B(c.eq(c.get(v_r_130.get(),S("reportId"))?,D(4.0)));if c.truth(left){B(c.eq(c.method(c.get(v_r_130.get(),S("items"))?,S("reduce"),&[c.func(v_callback_131,false,Some(this),&[]),D(0.0)])?,D(c.num(D(2048.0))*c.num(D(8.0)))))}else{left}})
}
// callback @ 258
fn v_callback_127(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_offersButtons_119=caps[0];
let v_c_128=Cell::new(U);
store(&v_c_128,arg(args,0));
Ok({let left=c.method(c.get(v_c_128.get(),S("featureReports"))?,S("some"),&[c.func(v_callback_129,false,Some(this),&[])])?;if !c.truth(left){c.call(c.val(v_offersButtons_119),U,&[c.get(v_c_128.get(),S("children"))?])?}else{left}})
}
// callback @ 258
fn v_callback_125(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_offersButtons_119=caps[0];
let v_collections_126=Cell::new(U);
store(&v_collections_126,arg(args,0));
Ok(c.method(v_collections_126.get(),S("some"),&[c.func(v_callback_127,false,Some(this),&[v_offersButtons_119])])?)
}
// RedgearX13HidClient_readStatusNow @ 234
fn v_RedgearX13HidClient_readStatusNow_111(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_generation_112=Cell::new(U);
let v_note_113=Cell::new(U);
let v_settings_114=Cell::new(U);
store(&v_generation_112,c.get(this,S("generation"))?);
let _=c.wait(c.method(this,S("open"),&[])?)?;
if c.truth(B(!c.eq(v_generation_112.get(),c.get(this,S("generation"))?))){return Err(c.new_(c.global("Error"),&[S("X13 Pro disconnected while opening")])?);}
store(&v_note_113,S("DPI, polling, static RGB and standard buttons supported through OpenMouse Bridge. Green/blue channels corrected. Close the vendor app before use. Macros and hardware profiles are unavailable."));
if c.truth(B(!c.truth(c.get(this,S("readFailed"))?))){{
let v_timer_115=c.slot(U);
c.assign(v_timer_115,U);
{let result=match (||->Result<Flow,V>{{
let v_view_116=Cell::new(U);
let v_bytes_117=Cell::new(U);
let v_payload_118=Cell::new(U);
let v_offersButtons_119=c.slot(U);
store(&v_view_116,c.wait(c.method(c.global("Promise"),S("race"),&[c.list(&[c.method(c.get(this,S("device"))?,S("receiveFeatureReport"),&[c.load("m_redgear_index",super::m_redgear_index::init,"REDGEAR_X13_STATUS_REPORT_ID")?])?,c.new_(c.global("Promise"),&[c.func(v_callback_120,false,Some(this),&[v_timer_115])])?])])?)?);
if c.truth(B(!c.eq(v_generation_112.get(),c.get(this,S("generation"))?))){return Err(c.new_(c.global("Error"),&[S("X13 Pro disconnected during status read")])?);}
store(&v_bytes_117,c.call(c.load("m_drivers_redgear_hid",super::m_drivers_redgear_hid::init,"featurePayload")?,U,&[v_view_116.get(),c.load("m_redgear_index",super::m_redgear_index::init,"REDGEAR_X13_STATUS_REPORT_ID")?,D(c.num(c.load("m_redgear_index",super::m_redgear_index::init,"REDGEAR_X13_STATUS_BYTES")?)-c.num(D(1.0)))])?);
let v_v_124=c.call(c.load("m_redgear_index",super::m_redgear_index::init,"redgearDecodeStatusPayload")?,U,&[v_bytes_117.get()])?;store(&v_payload_118,c.get(v_v_124,S("payload"))?);
let _=c.call(c.load("m_redgear_index",super::m_redgear_index::init,"redgearDecodeSettings")?,U,&[v_payload_118.get()])?;
let _={let obj=this;let key=S("rawStatus");c.set(obj,key,c.new_(c.global("Uint8Array"),&[c.load("m_redgear_index",super::m_redgear_index::init,"REDGEAR_X13_STATUS_BYTES")?])?)?};
let _={let obj=c.get(this,S("rawStatus"))?;let key=D(0.0);c.set(obj,key,c.load("m_redgear_index",super::m_redgear_index::init,"REDGEAR_X13_STATUS_REPORT_ID")?)?};
let _=c.method(c.get(this,S("rawStatus"))?,S("set"),&[v_payload_118.get(),D(1.0)])?;
c.assign(v_offersButtons_119,c.func(v_callback_125,false,Some(this),&[v_offersButtons_119]));
if c.truth(c.call(c.val(v_offersButtons_119),U,&[c.get(c.get(this,S("device"))?,S("collections"))?])?){{

{let result=match (||->Result<Flow,V>{{

let _={let obj=this;let key=S("buttons");c.set(obj,key,c.call(c.load("m_redgear_buttons",super::m_redgear_buttons::init,"redgearDecodeButtons")?,U,&[c.wait(c.method(this,S("freshButtons"),&[B(true)])?)?])?)?};
}Ok(Flow::Next)})(){Err(caught)=>(||->Result<Flow,V>{let v_error_134=Cell::new(U);store(&v_error_134,caught);{

if c.truth(B(!c.eq(v_generation_112.get(),c.get(this,S("generation"))?))){return Err(v_error_134.get());}
let _={let obj=this;let key=S("buttons");c.set(obj,key,Null)?};
}Ok(Flow::Next)})(),other=>other};match result? {Flow::Next=>{},Flow::Return(v)=>{return Ok(Flow::Return(v));},Flow::Break=>{return Ok(Flow::Break);},Flow::Continue=>{return Ok(Flow::Continue);}}}
}}
}Ok(Flow::Next)})(){Err(caught)=>(||->Result<Flow,V>{let v_error_135=Cell::new(U);store(&v_error_135,caught);{

if c.truth(B(!c.eq(v_generation_112.get(),c.get(this,S("generation"))?))){return Err(v_error_135.get());}
let _={let obj=this;let key=S("readFailed");c.set(obj,key,B(true))?};
let _={let obj=this;let key=S("rawStatus");c.set(obj,key,Null)?};
let _={let obj=this;let key=S("lastError");c.set(obj,key,{if c.truth(B(c.is_a(v_error_135.get(),c.global("Error")))){c.get(v_error_135.get(),S("message"))?}else{c.call(c.global("String"),U,&[v_error_135.get()])?}})?};
}Ok(Flow::Next)})(),other=>other};{

if c.truth(B(!c.eq(c.val(v_timer_115),U))){let _=c.call(c.global("clearTimeout"),U,&[c.val(v_timer_115)])?;}
}match result? {Flow::Next=>{},Flow::Return(v)=>{return Ok(v);},Flow::Break=>{unreachable!();},Flow::Continue=>{unreachable!();}}}
}}
if c.truth(B(!c.eq(v_generation_112.get(),c.get(this,S("generation"))?))){return Err(c.new_(c.global("Error"),&[S("X13 Pro disconnected during status read")])?);}
if c.truth(c.get(this,S("readFailed"))?){let _={store(&v_note_113,c.concat(&[S("Identity only; status read unavailable"),{if c.truth(c.get(this,S("lastError"))?){c.concat(&[S(" ("),c.get(this,S("lastError"))?,S(")")])}else{S("")}},S(". Reconnect to retry. Settings are disabled.")]))};}
store(&v_settings_114,{if c.truth(c.get(this,S("rawStatus"))?){c.call(c.load("m_redgear_index",super::m_redgear_index::init,"redgearDecodeSettings")?,U,&[c.method(c.get(this,S("rawStatus"))?,S("subarray"),&[D(1.0)])?])?}else{Null}});
return Ok({let v_obj_136=c.obj(&[]);c.set(v_obj_136,S("brand"),S("Redgear"))?;
c.set(v_obj_136,S("name"),c.get(c.load("m_redgear_index",super::m_redgear_index::init,"REDGEAR_X13_SUPPORT")?,S("name"))?)?;
c.set(v_obj_136,S("ui"),c.obj(&[(S("family"),S("redgear-x13")),
(S("settingsReady"),B(!c.eq(v_settings_114.get(),Null))),
(S("valuesVerified"),B(!c.eq(v_settings_114.get(),Null))),
(S("hideUnsupportedPollingRates"),B(true)),
(S("hideProcessingCard"),B(true)),
(S("hideSignalCard"),B(true)),
(S("hideSleepCard"),B(true)),
(S("dpiStageEditor"),c.obj(&[(S("maxStages"),D(7.0)),
(S("countEditable"),B(false)),
(S("minDpi"),D(400.0)),
(S("maxDpi"),D(4800.0)),
(S("stepDpi"),D(400.0))])),
(S("defaultDisplayName"),c.get(c.load("m_redgear_index",super::m_redgear_index::init,"REDGEAR_X13_SUPPORT")?,S("name"))?),
(S("statusNote"),v_note_113.get())]))?;
c.set(v_obj_136,S("batteryPercent"),Null)?;
c.set(v_obj_136,S("batteryState"),S("Unknown"))?;
c.set(v_obj_136,S("dpi"),{let left='v_opt_137: {c.get({let optional=v_settings_114.get();if optional.nil(){break 'v_opt_137 U;}optional},S("dpi"))?};if left.nil(){D(0.0)}else{left}})?;
c.set(v_obj_136,S("pollingRateHz"),{let left='v_opt_138: {c.get({let optional=v_settings_114.get();if optional.nil(){break 'v_opt_138 U;}optional},S("pollingRateHz"))?};if left.nil(){D(0.0)}else{left}})?;
c.copy(v_obj_136,{if c.truth(v_settings_114.get()){c.obj(&[(S("dpiStages"),c.list(&{let mut v_v_139=Vec::new();v_v_139.extend(c.items(c.load("m_redgear_index",super::m_redgear_index::init,"REDGEAR_X13_DPI")?)?);v_v_139})),
(S("activeDpiStage"),c.get(c.get(this,S("rawStatus"))?,D(1.0))?)])}else{c.obj(&[])}})?;
c.copy(v_obj_136,{if c.truth(v_settings_114.get()){c.obj(&[(S("lighting"),{let v_obj_140=c.obj(&[]);c.set(v_obj_140,S("zone"),S("Shell"))?;
c.set(v_obj_140,S("modes"),c.list(&[S("Static")]))?;
c.copy(v_obj_140,c.call(c.load("m_redgear_index",super::m_redgear_index::init,"redgearDecodeStaticColor")?,U,&[c.method(c.get(this,S("rawStatus"))?,S("subarray"),&[D(1.0)])?])?)?;
c.set(v_obj_140,S("color2"),Null)?;
c.set(v_obj_140,S("colorModes"),c.list(&[S("Static")]))?;
c.set(v_obj_140,S("dualColorModes"),c.list(&[]))?;
c.set(v_obj_140,S("reactiveModes"),c.list(&[]))?;
c.set(v_obj_140,S("speeds"),c.list(&[]))?;
c.set(v_obj_140,S("speed"),Null)?;v_obj_140})])}else{c.obj(&[])}})?;
c.copy(v_obj_136,{if c.truth({let left=v_settings_114.get();if c.truth(left){c.get(this,S("buttons"))?}else{left}}){{let v_obj_141=c.obj(&[]);c.copy(v_obj_141,c.get(this,S("buttons"))?)?;
c.set(v_obj_141,S("buttonOptions"),c.list(&{let mut v_v_142=Vec::new();v_v_142.extend(c.items(c.load("m_redgear_buttons",super::m_redgear_buttons::init,"X13_BUTTON_ACTIONS")?)?);v_v_142}))?;v_obj_141}}else{c.obj(&[])}})?;
c.set(v_obj_136,S("supportedPollingRates"),c.list(&{let mut v_v_143=Vec::new();v_v_143.extend(c.items(c.load("m_redgear_index",super::m_redgear_index::init,"REDGEAR_X13_RATES")?)?);v_v_143}))?;
c.set(v_obj_136,S("activeProfile"),Null)?;
c.set(v_obj_136,S("liftOffDistance"),Null)?;
c.set(v_obj_136,S("connectionType"),S("Wired"))?;
c.set(v_obj_136,S("connectionDetail"),S("USB"))?;
c.set(v_obj_136,S("firmware"),c.list(&[]))?;v_obj_136});
}
Ok(U)
}
// RedgearX13HidClient_fields @ 0
fn v_RedgearX13HidClient_fields_144(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

let _={let obj=this;let key=S("device");c.set(obj,key,U)?};
let _={let obj=this;let key=S("pending");c.set(obj,key,Null)?};
let _={let obj=this;let key=S("opening");c.set(obj,key,Null)?};
let _={let obj=this;let key=S("generation");c.set(obj,key,D(0.0))?};
let _={let obj=this;let key=S("readFailed");c.set(obj,key,B(false))?};
let _={let obj=this;let key=S("rawStatus");c.set(obj,key,Null)?};
let _={let obj=this;let key=S("queue");c.set(obj,key,c.method(c.global("Promise"),S("resolve"),&[])?)?};
let _={let obj=this;let key=S("lastError");c.set(obj,key,Null)?};
let _={let obj=this;let key=S("buttons");c.set(obj,key,Null)?};
}
Ok(U)
}
