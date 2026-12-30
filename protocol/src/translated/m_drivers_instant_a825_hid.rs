// Native Rust port of @openmouse/protocol 0.92.0. AGPL-3.0-or-later. See tools/translate.mjs.
// drivers/instant/a825-hid.js
use crate::*;
pub(super) fn init(c:&Ctx)->R{
let this=U;
c.define("m_drivers_instant_a825_hid","sleep",c.func(v_sleep_1,false,None,&[]));
c.define("m_drivers_instant_a825_hid","hasConfigCollection",c.func(v_hasConfigCollection_5,false,None,&[]));
c.define("m_drivers_instant_a825_hid","statusBytes",c.func(v_statusBytes_11,false,None,&[]));
c.define("m_drivers_instant_a825_hid","InstantA825HidClient",{let class=c.class("InstantA825HidClient",U,c.func(v_InstantA825HidClient_fields_206,false,None,&[]),c.func(v_InstantA825HidClient_constructor_16,false,None,&[]),&[(true,false,"isSupported",c.func(v_InstantA825HidClient_isSupported_18,false,None,&[])),
(false,false,"getDpiOptions",c.func(v_InstantA825HidClient_getDpiOptions_20,false,None,&[])),
(false,false,"getPollingRateOptions",c.func(v_InstantA825HidClient_getPollingRateOptions_22,false,None,&[])),
(false,false,"open",c.func(v_InstantA825HidClient_open_24,true,None,&[])),
(false,false,"close",c.func(v_InstantA825HidClient_close_28,true,None,&[])),
(false,false,"getRawStatusReport",c.func(v_InstantA825HidClient_getRawStatusReport_33,false,None,&[])),
(false,false,"getConfigImage",c.func(v_InstantA825HidClient_getConfigImage_35,false,None,&[])),
(false,false,"serialize",c.func(v_InstantA825HidClient_serialize_37,false,None,&[])),
(false,false,"send",c.func(v_InstantA825HidClient_send_44,true,None,&[])),
(false,false,"readStatusReport",c.func(v_InstantA825HidClient_readStatusReport_46,true,None,&[])),
(false,false,"readByte",c.func(v_InstantA825HidClient_readByte_48,true,None,&[])),
(false,false,"readRange",c.func(v_InstantA825HidClient_readRange_59,true,None,&[])),
(false,false,"writeBlock",c.func(v_InstantA825HidClient_writeBlock_67,true,None,&[])),
(false,false,"runWithDevice",c.func(v_InstantA825HidClient_runWithDevice_74,true,None,&[])),
(false,false,"commitSaveMode",c.func(v_InstantA825HidClient_commitSaveMode_81,true,None,&[])),
(false,false,"readConfigImage",c.func(v_InstantA825HidClient_readConfigImage_87,true,None,&[])),
(false,false,"readStatus",c.func(v_InstantA825HidClient_readStatus_95,true,None,&[])),
(false,false,"setPollingRate",c.func(v_InstantA825HidClient_setPollingRate_118,true,None,&[])),
(false,false,"writeStageDpi",c.func(v_InstantA825HidClient_writeStageDpi_124,true,None,&[])),
(false,false,"setDpiStageValue",c.func(v_InstantA825HidClient_setDpiStageValue_141,true,None,&[])),
(false,false,"setDpi",c.func(v_InstantA825HidClient_setDpi_145,true,None,&[])),
(false,false,"setActiveDpiStage",c.func(v_InstantA825HidClient_setActiveDpiStage_149,true,None,&[])),
(false,false,"setDpiStageCount",c.func(v_InstantA825HidClient_setDpiStageCount_159,true,None,&[])),
(false,false,"setDpiStageColor",c.func(v_InstantA825HidClient_setDpiStageColor_170,true,None,&[])),
(false,false,"setLighting",c.func(v_InstantA825HidClient_setLighting_179,true,None,&[])),
(false,false,"setProfile",c.func(v_InstantA825HidClient_setProfile_190,true,None,&[])),
(false,false,"setLiveDpi",c.func(v_InstantA825HidClient_setLiveDpi_198,true,None,&[]))]);class});
Ok(U)
}
// callback @ 3
fn v_callback_3(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_ms_2=caps[0];
let v_resolve_4=Cell::new(U);
store(&v_resolve_4,arg(args,0));
Ok(c.call(c.global("setTimeout"),U,&[v_resolve_4.get(),c.val(v_ms_2)])?)
}
// sleep @ 2
fn v_sleep_1(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_ms_2=c.slot(U);
c.assign(v_ms_2,arg(args,0));
{

return Ok(c.new_(c.global("Promise"),&[c.func(v_callback_3,false,Some(this),&[v_ms_2])])?);
}
Ok(U)
}
// callback @ 8
fn v_callback_9(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_report_10=Cell::new(U);
store(&v_report_10,arg(args,0));
Ok(B(c.eq(c.get(v_report_10.get(),S("reportId"))?,c.load("m_instant_protocol",super::m_instant_protocol::init,"INSTANT_REPORT_ID")?)))
}
// callback @ 6
fn v_callback_7(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_collection_8=Cell::new(U);
store(&v_collection_8,arg(args,0));
Ok({let left={let left={let left=B(c.eq(c.get(v_collection_8.get(),S("usagePage"))?,c.load("m_instant_protocol",super::m_instant_protocol::init,"INSTANT_USAGE_PAGE")?));if c.truth(left){B(c.eq(c.get(v_collection_8.get(),S("usage"))?,c.load("m_instant_protocol",super::m_instant_protocol::init,"INSTANT_USAGE")?))}else{left}};if c.truth(left){c.method(c.get(v_collection_8.get(),S("featureReports"))?,S("some"),&[c.func(v_callback_9,false,Some(this),&[])])?}else{left}};if !c.truth(left){c.call(c.load("m_drivers_instant_a825_hid",super::m_drivers_instant_a825_hid::init,"hasConfigCollection")?,U,&[c.get(v_collection_8.get(),S("children"))?])?}else{left}})
}
// hasConfigCollection @ 5
fn v_hasConfigCollection_5(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_collections_6=Cell::new(U);
store(&v_collections_6,arg(args,0));
{

return Ok(c.method(v_collections_6.get(),S("some"),&[c.func(v_callback_7,false,Some(this),&[])])?);
}
Ok(U)
}
// statusBytes @ 11
fn v_statusBytes_11(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_view_12=Cell::new(U);
let v_reportId_13=Cell::new(U);
store(&v_view_12,arg(args,0));
store(&v_reportId_13,arg(args,1));
{
let v_bytes_14=Cell::new(U);
let v_numbered_15=Cell::new(U);
store(&v_bytes_14,c.new_(c.global("Uint8Array"),&[c.get(v_view_12.get(),S("buffer"))?,c.get(v_view_12.get(),S("byteOffset"))?,c.get(v_view_12.get(),S("byteLength"))?])?);
store(&v_numbered_15,{let left=B(c.eq(c.get(v_bytes_14.get(),S("length"))?,c.load("m_instant_protocol",super::m_instant_protocol::init,"INSTANT_FRAME_LENGTH")?));if !c.truth(left){B(c.eq(c.get(v_bytes_14.get(),S("length"))?,c.load("m_instant_protocol",super::m_instant_protocol::init,"INSTANT_STATUS_LENGTH")?))}else{left}});
if c.truth(v_numbered_15.get()){{

if c.truth(B(!c.eq(c.get(v_bytes_14.get(),D(0.0))?,v_reportId_13.get()))){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("Unexpected A825 report ID: "),c.get(v_bytes_14.get(),D(0.0))?,S("")])])?);
}}
return Ok(c.method(v_bytes_14.get(),S("slice"),&[D(1.0)])?);
}}
return Ok(c.method(v_bytes_14.get(),S("slice"),&[])?);
}
Ok(U)
}
// InstantA825HidClient_constructor @ 39
fn v_InstantA825HidClient_constructor_16(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_17=Cell::new(U);
store(&v_device_17,arg(args,0));
{

let _={let obj=this;let key=S("device");c.set(obj,key,v_device_17.get())?};
}
Ok(U)
}
// InstantA825HidClient_isSupported @ 42
fn v_InstantA825HidClient_isSupported_18(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_19=Cell::new(U);
store(&v_device_19,arg(args,0));
{

return Ok({let left={let left=B(c.eq(c.get(v_device_19.get(),S("vendorId"))?,c.load("m_instant_protocol",super::m_instant_protocol::init,"INSTANT_VENDOR_ID")?));if c.truth(left){c.method(c.load("m_instant_protocol",super::m_instant_protocol::init,"INSTANT_PRODUCT_IDS")?,S("has"),&[c.get(v_device_19.get(),S("productId"))?])?}else{left}};if c.truth(left){c.call(c.load("m_drivers_instant_a825_hid",super::m_drivers_instant_a825_hid::init,"hasConfigCollection")?,U,&[c.get(v_device_19.get(),S("collections"))?])?}else{left}});
}
Ok(U)
}
// InstantA825HidClient_getDpiOptions @ 47
fn v_InstantA825HidClient_getDpiOptions_20(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.list(&{let mut v_v_21=Vec::new();v_v_21.extend(c.items(c.load("m_instant_protocol",super::m_instant_protocol::init,"INSTANT_DPI_GEARS")?)?);v_v_21}));
}
Ok(U)
}
// InstantA825HidClient_getPollingRateOptions @ 50
fn v_InstantA825HidClient_getPollingRateOptions_22(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.list(&{let mut v_v_23=Vec::new();v_v_23.extend(c.items(c.load("m_instant_protocol",super::m_instant_protocol::init,"INSTANT_POLLING_RATES")?)?);v_v_23}));
}
Ok(U)
}
// callback @ 64
fn v_callback_27(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_generation_25=caps[0];


{

let _=c.wait(c.method(c.get(this,S("device"))?,S("open"),&[])?)?;
if c.truth(B(!c.eq(c.val(v_generation_25),c.get(this,S("generation"))?))){{

if c.truth(c.get(c.get(this,S("device"))?,S("opened"))?){let _=c.wait(c.method(c.get(this,S("device"))?,S("close"),&[])?)?;}
return Err(c.new_(c.global("Error"),&[S("A825 disconnected while opening")])?);
}}
}
Ok(U)
}
// InstantA825HidClient_open @ 53
fn v_InstantA825HidClient_open_24(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_generation_25=c.slot(U);
let v_task_26=Cell::new(U);
if c.truth(B(!c.truth(c.method(c.load("m_drivers_instant_a825_hid",super::m_drivers_instant_a825_hid::init,"InstantA825HidClient")?,S("isSupported"),&[c.get(this,S("device"))?])?))){{

return Err(c.new_(c.global("Error"),&[S("Unsupported A825 HID interface")])?);
}}
if c.truth(c.get(this,S("closing"))?){let _=c.wait(c.get(this,S("closing"))?)?;}
if c.truth(c.get(this,S("opening"))?){return Ok(c.get(this,S("opening"))?);}
if c.truth(c.get(c.get(this,S("device"))?,S("opened"))?){return Ok(U);}
c.assign(v_generation_25,c.get(this,S("generation"))?);
store(&v_task_26,c.call(c.func(v_callback_27,true,Some(this),&[v_generation_25]),U,&[])?);
let _={let obj=this;let key=S("opening");c.set(obj,key,v_task_26.get())?};
{let result=(||->Result<Flow,V>{{

let _=c.wait(v_task_26.get())?;
}Ok(Flow::Next)})();{

if c.truth(B(c.eq(c.get(this,S("opening"))?,v_task_26.get()))){let _={let obj=this;let key=S("opening");c.set(obj,key,Null)?};}
}match result? {Flow::Next=>{},Flow::Return(v)=>{return Ok(v);},Flow::Break=>{unreachable!();},Flow::Continue=>{unreachable!();}}}
}
Ok(U)
}
// callback @ 87
fn v_callback_32(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(U)
}
// callback @ 86
fn v_callback_30(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

let _=c.wait('v_opt_31: {{let recv=c.get(this,S("opening"))?;if recv.nil(){break 'v_opt_31 U;}c.method(recv,S("catch"),&[c.func(v_callback_32,false,Some(this),&[])])?}})?;
if c.truth(c.get(c.get(this,S("device"))?,S("opened"))?){let _=c.wait(c.method(c.get(this,S("device"))?,S("close"),&[])?)?;}
}
Ok(U)
}
// InstantA825HidClient_close @ 81
fn v_InstantA825HidClient_close_28(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_task_29=Cell::new(U);
let _={let obj=this;let key=S("generation");let old=c.get(obj,key)?;let new=c.add(old,D(1.0));c.set(obj,key,new)?;new};
let _={let obj=this;let key=S("config");c.set(obj,key,Null)?};
let _={let obj=this;let key=S("status");c.set(obj,key,Null)?};
let _={let obj=this;let key=S("queue");c.set(obj,key,c.method(c.global("Promise"),S("resolve"),&[])?)?};
store(&v_task_29,c.call(c.func(v_callback_30,true,Some(this),&[]),U,&[])?);
let _={let obj=this;let key=S("closing");c.set(obj,key,v_task_29.get())?};
{let result=(||->Result<Flow,V>{{

let _=c.wait(v_task_29.get())?;
}Ok(Flow::Next)})();{

if c.truth(B(c.eq(c.get(this,S("closing"))?,v_task_29.get()))){let _={let obj=this;let key=S("closing");c.set(obj,key,Null)?};}
}match result? {Flow::Next=>{},Flow::Return(v)=>{return Ok(v);},Flow::Break=>{unreachable!();},Flow::Continue=>{unreachable!();}}}
}
Ok(U)
}
// InstantA825HidClient_getRawStatusReport @ 101
fn v_InstantA825HidClient_getRawStatusReport_33(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok({let left='v_opt_34: {{let recv=c.get(this,S("status"))?;if recv.nil(){break 'v_opt_34 U;}c.method(recv,S("slice"),&[])?}};if left.nil(){Null}else{left}});
}
Ok(U)
}
// InstantA825HidClient_getConfigImage @ 105
fn v_InstantA825HidClient_getConfigImage_35(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok({if c.truth(c.get(this,S("config"))?){{let v_obj_36=c.obj(&[]);c.copy(v_obj_36,c.get(this,S("config"))?)?;
c.set(v_obj_36,S("bytes"),c.method(c.get(c.get(this,S("config"))?,S("bytes"))?,S("slice"),&[])?)?;v_obj_36}}else{Null}});
}
Ok(U)
}
// callback @ 115
fn v_callback_41(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_generation_39=caps[0];
let v_action_38=caps[1];


{

if c.truth(B(!c.eq(c.val(v_generation_39),c.get(this,S("generation"))?))){{

return Err(c.new_(c.global("Error"),&[S("A825 disconnected before queued transfer")])?);
}}
return Ok(c.call(c.val(v_action_38),U,&[])?);
}
Ok(U)
}
// callback @ 121
fn v_callback_42(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(U)
}
// callback @ 121
fn v_callback_43(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(U)
}
// InstantA825HidClient_serialize @ 113
fn v_InstantA825HidClient_serialize_37(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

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
// InstantA825HidClient_send @ 124
fn v_InstantA825HidClient_send_44(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_frame_45=Cell::new(U);
store(&v_frame_45,arg(args,0));
{

let _=c.wait(c.method(c.get(this,S("device"))?,S("sendFeatureReport"),&[c.load("m_instant_protocol",super::m_instant_protocol::init,"INSTANT_REPORT_ID")?,c.get(c.method(v_frame_45.get(),S("slice"),&[D(1.0)])?,S("buffer"))?])?)?;
}
Ok(U)
}
// InstantA825HidClient_readStatusReport @ 127
fn v_InstantA825HidClient_readStatusReport_46(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_view_47=Cell::new(U);
store(&v_view_47,c.wait(c.method(c.get(this,S("device"))?,S("receiveFeatureReport"),&[c.load("m_instant_protocol",super::m_instant_protocol::init,"INSTANT_REPORT_ID")?])?)?);
return Ok(c.call(c.load("m_drivers_instant_a825_hid",super::m_drivers_instant_a825_hid::init,"statusBytes")?,U,&[v_view_47.get(),c.load("m_instant_protocol",super::m_instant_protocol::init,"INSTANT_REPORT_ID")?])?);
}
Ok(U)
}
// callback @ 152
fn v_callback_58(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(U)
}
// InstantA825HidClient_readByte @ 132
fn v_InstantA825HidClient_readByte_48(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_address_49=Cell::new(U);
store(&v_address_49,arg(args,0));
{
let v_setup_50=Cell::new(U);
let v_closeWindow_51=Cell::new(U);
let v_report_52=Cell::new(U);
let v_full_53=Cell::new(U);
let v_value_54=Cell::new(U);
store(&v_setup_50,c.call(c.load("m_instant_protocol",super::m_instant_protocol::init,"instantBlockReadFrames")?,U,&[v_address_49.get(),D(1.0)])?);
{'v_loop_55: for elem in c.items(v_setup_50.get())?{c.step()?;let v_frame_56=Cell::new(U);store(&v_frame_56,elem);'v_loop_55_next: {let _=c.wait(c.method(this,S("send"),&[v_frame_56.get()])?)?;}}}
let _=c.wait(c.method(this,S("send"),&[c.call(c.load("m_instant_protocol",super::m_instant_protocol::init,"instantBlockReadByteFrame")?,U,&[v_address_49.get(),D(0.0),D(1.0)])?])?)?;
store(&v_closeWindow_51,c.call(c.load("m_instant_protocol",super::m_instant_protocol::init,"instantFrame")?,U,&[c.get(c.load("m_instant_protocol",super::m_instant_protocol::init,"INSTANT_COMMAND")?,S("block"))?,c.list(&[c.get(c.load("m_instant_protocol",super::m_instant_protocol::init,"INSTANT_BLOCK")?,S("commit"))?,D(0.0),D((c.int(v_address_49.get())&c.int(D(255.0)))as f64),D((c.int(D(((c.int(v_address_49.get())as u32)>>(c.int(D(8.0))&31))as f64))&c.int(D(255.0)))as f64),D(0.0),D(0.0)])])?);
store(&v_report_52,U);
{let result=match (||->Result<Flow,V>{{

let _={store(&v_report_52,c.wait(c.method(this,S("readStatusReport"),&[])?)?)};
}Ok(Flow::Next)})(){Err(caught)=>(||->Result<Flow,V>{let v_error_57=Cell::new(U);store(&v_error_57,caught);{

let _=c.wait(c.method(c.method(this,S("send"),&[v_closeWindow_51.get()])?,S("catch"),&[c.func(v_callback_58,false,Some(this),&[])])?)?;
return Err(v_error_57.get());
}Ok(Flow::Next)})(),other=>other};match result? {Flow::Next=>{},Flow::Return(v)=>{return Ok(v);},Flow::Break=>{unreachable!();},Flow::Continue=>{unreachable!();}}}
let _=c.wait(c.method(this,S("send"),&[v_closeWindow_51.get()])?)?;
store(&v_full_53,c.new_(c.global("Uint8Array"),&[c.add(c.get(v_report_52.get(),S("length"))?,D(1.0))])?);
let _={let obj=v_full_53.get();let key=D(0.0);c.set(obj,key,c.load("m_instant_protocol",super::m_instant_protocol::init,"INSTANT_REPORT_ID")?)?};
let _=c.method(v_full_53.get(),S("set"),&[v_report_52.get(),D(1.0)])?;
store(&v_value_54,{if c.truth(B(c.cmp(c.get(v_full_53.get(),S("length"))?,D(1.0))>0.0)){c.get(v_full_53.get(),D(1.0))?}else{Null}});
if c.truth(B(c.loose(v_value_54.get(),Null))){return Err(c.new_(c.global("Error"),&[S("A825 config read returned no data")])?);}
return Ok(v_value_54.get());
}
Ok(U)
}
// InstantA825HidClient_readRange @ 166
fn v_InstantA825HidClient_readRange_59(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_address_60=Cell::new(U);
let v_length_61=Cell::new(U);
let v_checkAlive_62=Cell::new(U);
store(&v_address_60,arg(args,0));
store(&v_length_61,arg(args,1));
store(&v_checkAlive_62,arg(args,2));
{
let v_bytes_63=Cell::new(U);
store(&v_bytes_63,c.new_(c.global("Uint8Array"),&[v_length_61.get()])?);
{let v_i_65=Cell::new(U);store(&v_i_65,D(0.0));'v_loop_64: while c.truth(B(c.cmp(v_i_65.get(),v_length_61.get())<0.0)){c.step()?;'v_loop_64_next: {{

let _='v_opt_66: {c.call({let optional=v_checkAlive_62.get();if optional.nil(){break 'v_opt_66 U;}optional},U,&[S("during config read")])?};
let _={let obj=v_bytes_63.get();let key=v_i_65.get();c.set(obj,key,c.wait(c.method(this,S("readByte"),&[c.add(v_address_60.get(),v_i_65.get())])?)?)?};
}}let _={let old=v_i_65.get();let new=c.add(old,D(1.0));store(&v_i_65,new);new};}}
return Ok(v_bytes_63.get());
}
Ok(U)
}
// InstantA825HidClient_writeBlock @ 174
fn v_InstantA825HidClient_writeBlock_67(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_address_68=Cell::new(U);
let v_data_69=Cell::new(U);
let v_checkAlive_70=Cell::new(U);
store(&v_address_68,arg(args,0));
store(&v_data_69,arg(args,1));
store(&v_checkAlive_70,arg(args,2));
{
let v_frames_71=Cell::new(U);
store(&v_frames_71,c.call(c.load("m_instant_protocol",super::m_instant_protocol::init,"instantBlockWriteFrames")?,U,&[v_address_68.get(),v_data_69.get()])?);
{let v_i_73=Cell::new(U);store(&v_i_73,D(0.0));'v_loop_72: while c.truth(B(c.cmp(v_i_73.get(),D(c.num(c.get(v_frames_71.get(),S("length"))?)-c.num(D(1.0))))<0.0)){c.step()?;'v_loop_72_next: {{

let _=c.call(v_checkAlive_70.get(),U,&[S("during block write")])?;
let _=c.wait(c.method(this,S("send"),&[c.get(v_frames_71.get(),v_i_73.get())?])?)?;
}}let _={let old=v_i_73.get();let new=c.add(old,D(1.0));store(&v_i_73,new);new};}}
let _=c.wait(c.call(c.load("m_drivers_instant_a825_hid",super::m_drivers_instant_a825_hid::init,"sleep")?,U,&[D(12.0)])?)?;
let _=c.call(v_checkAlive_70.get(),U,&[S("before block commit")])?;
let _=c.wait(c.method(this,S("send"),&[c.get(v_frames_71.get(),D(c.num(c.get(v_frames_71.get(),S("length"))?)-c.num(D(1.0))))?])?)?;
}
Ok(U)
}
// callback @ 188
fn v_callback_79(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_generation_77=caps[0];
let v_phase_80=Cell::new(U);
store(&v_phase_80,arg(args,0));
{

if c.truth(B(!c.eq(c.val(v_generation_77),c.get(this,S("generation"))?))){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("A825 disconnected "),v_phase_80.get(),S("")])])?);
}}
}
Ok(U)
}
// callback @ 186
fn v_callback_76(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_action_75=caps[0];


{
let v_generation_77=c.slot(U);
let v_checkAlive_78=Cell::new(U);
c.assign(v_generation_77,c.get(this,S("generation"))?);
store(&v_checkAlive_78,c.func(v_callback_79,false,Some(this),&[v_generation_77]));
let _=c.wait(c.method(this,S("open"),&[])?)?;
let _=c.call(v_checkAlive_78.get(),U,&[S("while opening")])?;
return Ok(c.call(c.val(v_action_75),U,&[v_checkAlive_78.get()])?);
}
Ok(U)
}
// InstantA825HidClient_runWithDevice @ 185
fn v_InstantA825HidClient_runWithDevice_74(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_action_75=c.slot(U);
c.assign(v_action_75,arg(args,0));
{

return Ok(c.method(this,S("serialize"),&[c.func(v_callback_76,true,Some(this),&[v_action_75])])?);
}
Ok(U)
}
// InstantA825HidClient_commitSaveMode @ 198
fn v_InstantA825HidClient_commitSaveMode_81(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_checkAlive_82=Cell::new(U);
store(&v_checkAlive_82,arg(args,0));
{

{'v_loop_83: for elem in c.items(c.call(c.load("m_instant_protocol",super::m_instant_protocol::init,"instantModeFrames")?,U,&[B(true)])?)?{c.step()?;let v_frame_84=Cell::new(U);store(&v_frame_84,elem);'v_loop_83_next: {let _=c.wait(c.method(this,S("send"),&[v_frame_84.get()])?)?;}}}
let _=c.wait(c.call(c.load("m_drivers_instant_a825_hid",super::m_drivers_instant_a825_hid::init,"sleep")?,U,&[D(5.0)])?)?;
let _=c.call(v_checkAlive_82.get(),U,&[S("during save mode")])?;
{'v_loop_85: for elem in c.items(c.call(c.load("m_instant_protocol",super::m_instant_protocol::init,"instantModeFrames")?,U,&[B(false)])?)?{c.step()?;let v_frame_86=Cell::new(U);store(&v_frame_86,elem);'v_loop_85_next: {let _=c.wait(c.method(this,S("send"),&[v_frame_86.get()])?)?;}}}
let _=c.wait(c.call(c.load("m_drivers_instant_a825_hid",super::m_drivers_instant_a825_hid::init,"sleep")?,U,&[D(50.0)])?)?;
let _=c.call(v_checkAlive_82.get(),U,&[S("after save mode")])?;
}
Ok(U)
}
// callback @ 222
fn v_callback_94(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_generation_91=caps[0];


{

if c.truth(B(!c.eq(c.val(v_generation_91),c.get(this,S("generation"))?))){{

return Err(c.new_(c.global("Error"),&[S("A825 disconnected during the configuration read")])?);
}}
}
Ok(U)
}
// callback @ 216
fn v_callback_90(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_length_88=caps[0];


{
let v_generation_91=c.slot(U);
let v_bytes_92=Cell::new(U);
let v_image_93=Cell::new(U);
c.assign(v_generation_91,c.get(this,S("generation"))?);
let _=c.wait(c.method(this,S("open"),&[])?)?;
if c.truth(B(!c.eq(c.val(v_generation_91),c.get(this,S("generation"))?))){{

return Err(c.new_(c.global("Error"),&[S("A825 disconnected while opening")])?);
}}
store(&v_bytes_92,c.wait(c.method(this,S("readRange"),&[D(0.0),c.val(v_length_88),c.func(v_callback_94,false,Some(this),&[v_generation_91])])?)?);
if c.truth(B(!c.eq(c.val(v_generation_91),c.get(this,S("generation"))?))){{

return Err(c.new_(c.global("Error"),&[S("A825 disconnected during the configuration read")])?);
}}
store(&v_image_93,c.call(c.load("m_instant_protocol",super::m_instant_protocol::init,"decodeInstantConfig")?,U,&[v_bytes_92.get()])?);
if c.truth(B(c.eq(c.val(v_length_88),c.load("m_instant_protocol",super::m_instant_protocol::init,"INSTANT_CONFIG_LENGTH")?))){let _={let obj=this;let key=S("config");c.set(obj,key,v_image_93.get())?};}
return Ok(c.obj(&[(S("bytes"),c.method(c.get(v_image_93.get(),S("bytes"))?,S("slice"),&[])?),
(S("lightingDirectionByte"),c.get(v_image_93.get(),S("lightingDirectionByte"))?)]));
}
Ok(U)
}
// InstantA825HidClient_readConfigImage @ 212
fn v_InstantA825HidClient_readConfigImage_87(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_length_88=c.slot(U);
let v_v_89=arg(args,0);c.assign(v_length_88,if v_v_89.undef(){c.load("m_instant_protocol",super::m_instant_protocol::init,"INSTANT_CONFIG_LENGTH")?}else{v_v_89});
{

if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[c.val(v_length_88)])?));if !c.truth(left){B(c.cmp(c.val(v_length_88),D(1.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(c.val(v_length_88),c.load("m_instant_protocol",super::m_instant_protocol::init,"INSTANT_CONFIG_LENGTH")?)>0.0)}else{left}}){{

return Err(c.new_(c.global("RangeError"),&[c.concat(&[S("Invalid A825 config length: "),c.val(v_length_88),S("")])])?);
}}
return Ok(c.method(this,S("serialize"),&[c.func(v_callback_90,true,Some(this),&[v_length_88])])?);
}
Ok(U)
}
// callback @ 254
fn v_callback_112(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_generation_97=caps[0];


{

if c.truth(B(!c.eq(c.val(v_generation_97),c.get(this,S("generation"))?))){{

return Err(c.new_(c.global("Error"),&[S("A825 disconnected during the settings read")])?);
}}
}
Ok(U)
}
// callback @ 240
fn v_callback_96(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_generation_97=c.slot(U);
let v_report_98=Cell::new(U);
let v_decoded_99=Cell::new(U);
let v_settings_100=Cell::new(U);
let v_dpiInfo_101=Cell::new(U);
let v_pollingCode_102=Cell::new(U);
let v_pollingRateHz_103=Cell::new(U);
let v_dpiStages_104=Cell::new(U);
let v_allColors_105=Cell::new(U);
let v_dpiStageColors_106=Cell::new(U);
let v_activeDpiStage_107=Cell::new(U);
let v_dpi_108=Cell::new(U);
let v_lightInfo_109=Cell::new(U);
let v_lighting_110=Cell::new(U);
let v_activeProfile_111=Cell::new(U);
c.assign(v_generation_97,c.get(this,S("generation"))?);
let _=c.wait(c.method(this,S("open"),&[])?)?;
if c.truth(B(!c.eq(c.val(v_generation_97),c.get(this,S("generation"))?))){{

return Err(c.new_(c.global("Error"),&[S("A825 disconnected while opening")])?);
}}
store(&v_report_98,c.wait(c.method(this,S("readStatusReport"),&[])?)?);
if c.truth(B(!c.eq(c.val(v_generation_97),c.get(this,S("generation"))?))){{

return Err(c.new_(c.global("Error"),&[S("A825 disconnected during the status read")])?);
}}
let _={let obj=this;let key=S("status");c.set(obj,key,c.new_(c.global("Uint8Array"),&[c.add(c.get(v_report_98.get(),S("length"))?,D(1.0))])?)?};
let _={let obj=c.get(this,S("status"))?;let key=D(0.0);c.set(obj,key,c.load("m_instant_protocol",super::m_instant_protocol::init,"INSTANT_REPORT_ID")?)?};
let _=c.method(c.get(this,S("status"))?,S("set"),&[v_report_98.get(),D(1.0)])?;
store(&v_decoded_99,c.call(c.load("m_instant_protocol",super::m_instant_protocol::init,"decodeInstantStatus")?,U,&[c.get(this,S("status"))?])?);
store(&v_settings_100,c.wait(c.method(this,S("readRange"),&[c.get(c.load("m_instant_protocol",super::m_instant_protocol::init,"INSTANT_SETTINGS_ADDR")?,S("rangeStart"))?,c.get(c.load("m_instant_protocol",super::m_instant_protocol::init,"INSTANT_SETTINGS_ADDR")?,S("rangeLength"))?,c.func(v_callback_112,false,Some(this),&[v_generation_97])])?)?);
if c.truth(B(!c.eq(c.val(v_generation_97),c.get(this,S("generation"))?))){{

return Err(c.new_(c.global("Error"),&[S("A825 disconnected during the settings read")])?);
}}
store(&v_dpiInfo_101,c.call(c.load("m_instant_protocol",super::m_instant_protocol::init,"decodeInstantDpiStages")?,U,&[v_settings_100.get(),c.get(c.load("m_instant_protocol",super::m_instant_protocol::init,"INSTANT_SETTINGS_ADDR")?,S("rangeStart"))?])?);
store(&v_pollingCode_102,c.get(v_settings_100.get(),D(c.num(c.get(c.load("m_instant_protocol",super::m_instant_protocol::init,"INSTANT_SETTINGS_ADDR")?,S("pollingRate"))?)-c.num(c.get(c.load("m_instant_protocol",super::m_instant_protocol::init,"INSTANT_SETTINGS_ADDR")?,S("rangeStart"))?)))?);
store(&v_pollingRateHz_103,{let left=c.call(c.load("m_instant_protocol",super::m_instant_protocol::init,"decodeInstantPollingRate")?,U,&[v_pollingCode_102.get()])?;if left.nil(){D(0.0)}else{left}});
store(&v_dpiStages_104,{if c.truth(v_dpiInfo_101.get()){c.method(c.get(v_dpiInfo_101.get(),S("stages"))?,S("slice"),&[D(0.0),c.get(v_dpiInfo_101.get(),S("enabledCount"))?])?}else{U}});
store(&v_allColors_105,c.call(c.load("m_instant_protocol",super::m_instant_protocol::init,"decodeInstantDpiStageColors")?,U,&[v_settings_100.get(),c.get(c.load("m_instant_protocol",super::m_instant_protocol::init,"INSTANT_SETTINGS_ADDR")?,S("rangeStart"))?])?);
store(&v_dpiStageColors_106,{if c.truth({let left=v_allColors_105.get();if c.truth(left){v_dpiStages_104.get()}else{left}}){c.method(v_allColors_105.get(),S("slice"),&[D(0.0),c.get(v_dpiStages_104.get(),S("length"))?])?}else{U}});
store(&v_activeDpiStage_107,'v_opt_113: {c.get({let optional=v_dpiInfo_101.get();if optional.nil(){break 'v_opt_113 U;}optional},S("activeStage"))?});
store(&v_dpi_108,{if c.truth({let left=v_dpiStages_104.get();if c.truth(left){B(!c.eq(v_activeDpiStage_107.get(),U))}else{left}}){{let left=c.get(v_dpiStages_104.get(),v_activeDpiStage_107.get())?;if left.nil(){D(0.0)}else{left}}}else{D(0.0)}});
store(&v_lightInfo_109,c.call(c.load("m_instant_protocol",super::m_instant_protocol::init,"decodeInstantLighting")?,U,&[v_settings_100.get(),c.get(c.load("m_instant_protocol",super::m_instant_protocol::init,"INSTANT_SETTINGS_ADDR")?,S("rangeStart"))?])?);
store(&v_lighting_110,{if c.truth(v_lightInfo_109.get()){c.obj(&[(S("zone"),S("Logo")),
(S("modes"),c.method(c.global("Object"),S("keys"),&[c.load("m_instant_protocol",super::m_instant_protocol::init,"INSTANT_LIGHTING_MODES")?])?),
(S("mode"),c.get(v_lightInfo_109.get(),S("mode"))?),
(S("color"),Null),
(S("color2"),Null),
(S("colorModes"),c.list(&[])),
(S("dualColorModes"),c.list(&[])),
(S("reactiveModes"),c.list(&[S("Breathing single"),S("Breathing Loop"),S("Neon"),S("Wave")])),
(S("speeds"),c.list(&{let mut v_v_114=Vec::new();v_v_114.extend(c.items(c.load("m_instant_protocol",super::m_instant_protocol::init,"INSTANT_SPEEDS")?)?);v_v_114})),
(S("speed"),c.get(v_lightInfo_109.get(),S("speed"))?),
(S("brightness"),c.get(v_lightInfo_109.get(),S("brightness"))?),
(S("brightnessLevels"),c.list(&{let mut v_v_115=Vec::new();v_v_115.extend(c.items(c.load("m_instant_protocol",super::m_instant_protocol::init,"INSTANT_BRIGHTNESS_LEVELS")?)?);v_v_115})),
(S("brightnessModes"),c.list(&[S("Breathing single"),S("Breathing Loop"),S("Static DPI"),S("Neon"),S("Wave")]))])}else{U}});
store(&v_activeProfile_111,c.add(D((c.int(D((c.int(c.get(v_settings_100.get(),D(c.num(c.get(c.load("m_instant_protocol",super::m_instant_protocol::init,"INSTANT_SETTINGS_ADDR")?,S("profile"))?)-c.num(c.get(c.load("m_instant_protocol",super::m_instant_protocol::init,"INSTANT_SETTINGS_ADDR")?,S("rangeStart"))?)))?)>>(c.int(D(5.0))&31))as f64))&c.int(D(3.0)))as f64),D(1.0)));
return Ok(c.obj(&[(S("brand"),S("Sades")),
(S("name"),{let left=c.get(c.get(this,S("device"))?,S("productName"))?;if !c.truth(left){S("Sades Kaze")}else{left}}),
(S("ui"),c.obj(&[(S("family"),S("sades-a825")),
(S("settingsReady"),B(true)),
(S("valuesVerified"),B(true)),
(S("pollingReadOnly"),B(false)),
(S("hideProcessingCard"),B(true)),
(S("hideSignalCard"),B(true)),
(S("hideSleepCard"),B(true)),
(S("defaultDisplayName"),S("Sades Kaze")),
(S("dpiStageEditor"),c.obj(&[(S("maxStages"),c.load("m_instant_protocol",super::m_instant_protocol::init,"INSTANT_MAX_DPI_STAGES")?),
(S("countEditable"),B(true)),
(S("minDpi"),c.get(c.load("m_instant_protocol",super::m_instant_protocol::init,"INSTANT_DPI_GEARS")?,D(0.0))?),
(S("maxDpi"),c.get(c.load("m_instant_protocol",super::m_instant_protocol::init,"INSTANT_DPI_GEARS")?,D(c.num(c.get(c.load("m_instant_protocol",super::m_instant_protocol::init,"INSTANT_DPI_GEARS")?,S("length"))?)-c.num(D(1.0))))?),
(S("stepDpi"),D(200.0)),
(S("dpiValues"),c.load("m_instant_protocol",super::m_instant_protocol::init,"INSTANT_DPI_GEARS")?)]))])),
(S("batteryPercent"),Null),
(S("batteryState"),S("Unknown")),
(S("dpi"),v_dpi_108.get()),
(S("dpiStages"),v_dpiStages_104.get()),
(S("dpiStageColors"),v_dpiStageColors_106.get()),
(S("activeDpiStage"),v_activeDpiStage_107.get()),
(S("pollingRateHz"),v_pollingRateHz_103.get()),
(S("supportedPollingRates"),c.list(&{let mut v_v_116=Vec::new();v_v_116.extend(c.items(c.load("m_instant_protocol",super::m_instant_protocol::init,"INSTANT_POLLING_RATES")?)?);v_v_116})),
(S("lighting"),v_lighting_110.get()),
(S("activeProfile"),v_activeProfile_111.get()),
(S("profileCount"),D(4.0)),
(S("connectionType"),S("Wired")),
(S("connectionDetail"),S("USB")),
(S("liftOffDistance"),Null),
(S("firmware"),{if c.truth('v_opt_117: {c.get({let optional=v_decoded_99.get();if optional.nil(){break 'v_opt_117 U;}optional},S("magicOk"))?}){c.list(&[c.concat(&[S("Build 0x"),c.method(c.method(c.get(v_decoded_99.get(),S("firmware"))?,S("toString"),&[D(16.0)])?,S("padStart"),&[D(4.0),S("0")])?,S("")])])}else{c.list(&[])}})]));
}
Ok(U)
}
// InstantA825HidClient_readStatus @ 239
fn v_InstantA825HidClient_readStatus_95(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.method(this,S("serialize"),&[c.func(v_callback_96,true,Some(this),&[])])?);
}
Ok(U)
}
// callback @ 336
fn v_callback_121(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_code_120=caps[0];
let v_hz_119=caps[1];
let v_checkAlive_122=Cell::new(U);
store(&v_checkAlive_122,arg(args,0));
{
let v_readBack_123=Cell::new(U);
let _={let obj=this;let key=S("config");c.set(obj,key,Null)?};
let _=c.wait(c.method(this,S("writeBlock"),&[c.get(c.load("m_instant_protocol",super::m_instant_protocol::init,"INSTANT_SETTINGS_ADDR")?,S("pollingRate"))?,c.list(&[c.val(v_code_120)]),v_checkAlive_122.get()])?)?;
let _=c.wait(c.method(this,S("commitSaveMode"),&[v_checkAlive_122.get()])?)?;
store(&v_readBack_123,c.wait(c.method(this,S("readByte"),&[c.get(c.load("m_instant_protocol",super::m_instant_protocol::init,"INSTANT_SETTINGS_ADDR")?,S("pollingRate"))?])?)?);
let _=c.call(v_checkAlive_122.get(),U,&[S("during polling rate verification")])?;
if c.truth(B(!c.eq(v_readBack_123.get(),c.val(v_code_120)))){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("A825 polling rate write failed: expected 0x"),c.method(c.val(v_code_120),S("toString"),&[D(16.0)])?,S(", got 0x"),c.method(v_readBack_123.get(),S("toString"),&[D(16.0)])?,S("")])])?);
}}
return Ok(c.val(v_hz_119));
}
Ok(U)
}
// InstantA825HidClient_setPollingRate @ 334
fn v_InstantA825HidClient_setPollingRate_118(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_hz_119=c.slot(U);
c.assign(v_hz_119,arg(args,0));
{
let v_code_120=c.slot(U);
c.assign(v_code_120,c.call(c.load("m_instant_protocol",super::m_instant_protocol::init,"encodeInstantPollingRate")?,U,&[c.val(v_hz_119)])?);
return Ok(c.method(this,S("runWithDevice"),&[c.func(v_callback_121,true,Some(this),&[v_code_120,v_hz_119])])?);
}
Ok(U)
}
// callback @ 352
fn v_callback_127(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_resolveStage_125=caps[0];
let v_dpi_126=caps[1];
let v_checkAlive_128=Cell::new(U);
store(&v_checkAlive_128,arg(args,0));
{
let v_dpiRangeLen_129=Cell::new(U);
let v_settings_130=Cell::new(U);
let v_current_131=Cell::new(U);
let v_targetStage_132=Cell::new(U);
let v_code_133=Cell::new(U);
let v_prevHigh_134=Cell::new(U);
let v_nextHigh_135=Cell::new(U);
let v_lowOffset_136=Cell::new(U);
let v_nextLow_137=Cell::new(U);
let v_byteIdx_138=Cell::new(U);
let v_nibble_139=Cell::new(U);
let v_verified_140=Cell::new(U);
let _={let obj=this;let key=S("config");c.set(obj,key,Null)?};
store(&v_dpiRangeLen_129,c.add(D(c.num(c.get(c.load("m_instant_protocol",super::m_instant_protocol::init,"INSTANT_SETTINGS_ADDR")?,S("dpiStageEnable"))?)-c.num(c.get(c.load("m_instant_protocol",super::m_instant_protocol::init,"INSTANT_SETTINGS_ADDR")?,S("dpiHighBits"))?)),D(1.0)));
store(&v_settings_130,c.wait(c.method(this,S("readRange"),&[c.get(c.load("m_instant_protocol",super::m_instant_protocol::init,"INSTANT_SETTINGS_ADDR")?,S("dpiHighBits"))?,v_dpiRangeLen_129.get(),v_checkAlive_128.get()])?)?);
let _=c.call(v_checkAlive_128.get(),U,&[S("during DPI read")])?;
store(&v_current_131,c.call(c.load("m_instant_protocol",super::m_instant_protocol::init,"decodeInstantDpiStages")?,U,&[v_settings_130.get(),c.get(c.load("m_instant_protocol",super::m_instant_protocol::init,"INSTANT_SETTINGS_ADDR")?,S("dpiHighBits"))?])?);
if c.truth(B(!c.truth(v_current_131.get()))){{

return Err(c.new_(c.global("Error"),&[S("Failed to decode current A825 DPI stages")])?);
}}
store(&v_targetStage_132,c.call(c.val(v_resolveStage_125),U,&[c.get(v_current_131.get(),S("activeStage"))?])?);
store(&v_code_133,c.call(c.load("m_instant_protocol",super::m_instant_protocol::init,"instantDpiCode")?,U,&[c.val(v_dpi_126)])?);
if c.truth(B(c.loose(v_code_133.get(),Null))){{

return Err(c.new_(c.global("RangeError"),&[c.concat(&[S("Unsupported A825 DPI: "),c.val(v_dpi_126),S("")])])?);
}}
store(&v_prevHigh_134,c.get(v_settings_130.get(),D(0.0))?);
store(&v_nextHigh_135,{if c.truth(D((c.int(D(((c.int(v_code_133.get())as u32)>>(c.int(D(4.0))&31))as f64))&c.int(D(1.0)))as f64)){D((c.int(v_prevHigh_134.get())|c.int(D((c.int(D(1.0))<<(c.int(v_targetStage_132.get())&31))as f64)))as f64)}else{D((c.int(v_prevHigh_134.get())&c.int(D((!c.int(D((c.int(D(1.0))<<(c.int(v_targetStage_132.get())&31))as f64)))as f64)))as f64)}});
store(&v_lowOffset_136,D(c.num(c.get(c.load("m_instant_protocol",super::m_instant_protocol::init,"INSTANT_SETTINGS_ADDR")?,S("dpiStagesLow"))?)-c.num(c.get(c.load("m_instant_protocol",super::m_instant_protocol::init,"INSTANT_SETTINGS_ADDR")?,S("dpiHighBits"))?)));
store(&v_nextLow_137,c.list(&[c.get(v_settings_130.get(),v_lowOffset_136.get())?,c.get(v_settings_130.get(),c.add(v_lowOffset_136.get(),D(1.0)))?,c.get(v_settings_130.get(),c.add(v_lowOffset_136.get(),D(2.0)))?]));
store(&v_byteIdx_138,D((c.int(v_targetStage_132.get())>>(c.int(D(1.0))&31))as f64));
store(&v_nibble_139,D((c.int(v_code_133.get())&c.int(D(15.0)))as f64));
let _={let obj=v_nextLow_137.get();let key=v_byteIdx_138.get();c.set(obj,key,{if c.truth(B(c.eq(D(c.num(v_targetStage_132.get())%c.num(D(2.0))),D(0.0)))){D((c.int(D((c.int(c.get(v_nextLow_137.get(),v_byteIdx_138.get())?)&c.int(D(15.0)))as f64))|c.int(D((c.int(v_nibble_139.get())<<(c.int(D(4.0))&31))as f64)))as f64)}else{D((c.int(D((c.int(c.get(v_nextLow_137.get(),v_byteIdx_138.get())?)&c.int(D(240.0)))as f64))|c.int(v_nibble_139.get()))as f64)}})?};
let _=c.wait(c.method(this,S("writeBlock"),&[c.get(c.load("m_instant_protocol",super::m_instant_protocol::init,"INSTANT_SETTINGS_ADDR")?,S("dpiHighBits"))?,c.list(&[v_nextHigh_135.get()]),v_checkAlive_128.get()])?)?;
let _=c.wait(c.method(this,S("writeBlock"),&[c.get(c.load("m_instant_protocol",super::m_instant_protocol::init,"INSTANT_SETTINGS_ADDR")?,S("dpiStagesLow"))?,v_nextLow_137.get(),v_checkAlive_128.get()])?)?;
let _=c.wait(c.method(this,S("commitSaveMode"),&[v_checkAlive_128.get()])?)?;
store(&v_verified_140,c.call(c.load("m_instant_protocol",super::m_instant_protocol::init,"decodeInstantDpiStages")?,U,&[c.wait(c.method(this,S("readRange"),&[c.get(c.load("m_instant_protocol",super::m_instant_protocol::init,"INSTANT_SETTINGS_ADDR")?,S("dpiHighBits"))?,v_dpiRangeLen_129.get(),v_checkAlive_128.get()])?)?,c.get(c.load("m_instant_protocol",super::m_instant_protocol::init,"INSTANT_SETTINGS_ADDR")?,S("dpiHighBits"))?])?);
let _=c.call(v_checkAlive_128.get(),U,&[S("during DPI verification")])?;
if c.truth({let left=B(!c.truth(v_verified_140.get()));if !c.truth(left){B(!c.eq(c.get(c.get(v_verified_140.get(),S("stages"))?,v_targetStage_132.get())?,c.val(v_dpi_126)))}else{left}}){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("A825 DPI stage "),v_targetStage_132.get(),S(" write failed to verify")])])?);
}}
return Ok(c.val(v_dpi_126));
}
Ok(U)
}
// InstantA825HidClient_writeStageDpi @ 348
fn v_InstantA825HidClient_writeStageDpi_124(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_resolveStage_125=c.slot(U);
let v_dpi_126=c.slot(U);
c.assign(v_resolveStage_125,arg(args,0));
c.assign(v_dpi_126,arg(args,1));
{

if c.truth(B(c.loose(c.call(c.load("m_instant_protocol",super::m_instant_protocol::init,"instantDpiCode")?,U,&[c.val(v_dpi_126)])?,Null))){{

return Err(c.new_(c.global("RangeError"),&[c.concat(&[S("Unsupported A825 DPI: "),c.val(v_dpi_126),S("")])])?);
}}
return Ok(c.method(this,S("runWithDevice"),&[c.func(v_callback_127,true,Some(this),&[v_resolveStage_125,v_dpi_126])])?);
}
Ok(U)
}
// callback @ 398
fn v_callback_144(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_stage_142=caps[0];


Ok(c.val(v_stage_142))
}
// InstantA825HidClient_setDpiStageValue @ 394
fn v_InstantA825HidClient_setDpiStageValue_141(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_stage_142=c.slot(U);
let v_dpi_143=Cell::new(U);
c.assign(v_stage_142,arg(args,0));
store(&v_dpi_143,arg(args,1));
{

if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[c.val(v_stage_142)])?));if !c.truth(left){B(c.cmp(c.val(v_stage_142),D(0.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(c.val(v_stage_142),c.load("m_instant_protocol",super::m_instant_protocol::init,"INSTANT_MAX_DPI_STAGES")?)>=0.0)}else{left}}){{

return Err(c.new_(c.global("RangeError"),&[c.concat(&[S("Invalid A825 DPI stage: "),c.val(v_stage_142),S("")])])?);
}}
return Ok(c.method(this,S("writeStageDpi"),&[c.func(v_callback_144,false,Some(this),&[v_stage_142]),v_dpi_143.get()])?);
}
Ok(U)
}
// callback @ 401
fn v_callback_147(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_activeStage_148=Cell::new(U);
store(&v_activeStage_148,arg(args,0));
Ok(v_activeStage_148.get())
}
// InstantA825HidClient_setDpi @ 400
fn v_InstantA825HidClient_setDpi_145(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_dpi_146=Cell::new(U);
store(&v_dpi_146,arg(args,0));
{

return Ok(c.method(this,S("writeStageDpi"),&[c.func(v_callback_147,false,Some(this),&[]),v_dpi_146.get()])?);
}
Ok(U)
}
// callback @ 407
fn v_callback_151(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_stage_150=caps[0];
let v_checkAlive_152=Cell::new(U);
store(&v_checkAlive_152,arg(args,0));
{
let v_dpiRangeLen_153=Cell::new(U);
let v_settings_154=Cell::new(U);
let v_decoded_155=Cell::new(U);
let v_prev_156=Cell::new(U);
let v_next_157=Cell::new(U);
let v_readBack_158=Cell::new(U);
let _={let obj=this;let key=S("config");c.set(obj,key,Null)?};
store(&v_dpiRangeLen_153,c.add(D(c.num(c.get(c.load("m_instant_protocol",super::m_instant_protocol::init,"INSTANT_SETTINGS_ADDR")?,S("dpiStageEnable"))?)-c.num(c.get(c.load("m_instant_protocol",super::m_instant_protocol::init,"INSTANT_SETTINGS_ADDR")?,S("dpiHighBits"))?)),D(1.0)));
store(&v_settings_154,c.wait(c.method(this,S("readRange"),&[c.get(c.load("m_instant_protocol",super::m_instant_protocol::init,"INSTANT_SETTINGS_ADDR")?,S("dpiHighBits"))?,v_dpiRangeLen_153.get(),v_checkAlive_152.get()])?)?);
store(&v_decoded_155,c.call(c.load("m_instant_protocol",super::m_instant_protocol::init,"decodeInstantDpiStages")?,U,&[v_settings_154.get(),c.get(c.load("m_instant_protocol",super::m_instant_protocol::init,"INSTANT_SETTINGS_ADDR")?,S("dpiHighBits"))?])?);
if c.truth(B(!c.truth(v_decoded_155.get()))){{

return Err(c.new_(c.global("Error"),&[S("Failed to decode current A825 DPI stages")])?);
}}
if c.truth(B(c.cmp(c.val(v_stage_150),c.get(v_decoded_155.get(),S("enabledCount"))?)>=0.0)){{

return Err(c.new_(c.global("RangeError"),&[c.concat(&[S("A825 DPI stage "),c.val(v_stage_150),S(" is disabled (enabled count: "),c.get(v_decoded_155.get(),S("enabledCount"))?,S(")")])])?);
}}
store(&v_prev_156,c.get(v_settings_154.get(),D(c.num(c.get(c.load("m_instant_protocol",super::m_instant_protocol::init,"INSTANT_SETTINGS_ADDR")?,S("activeDpiStage"))?)-c.num(c.get(c.load("m_instant_protocol",super::m_instant_protocol::init,"INSTANT_SETTINGS_ADDR")?,S("dpiHighBits"))?)))?);
let _=c.call(v_checkAlive_152.get(),U,&[S("during active DPI stage read")])?;
store(&v_next_157,D((c.int(D((c.int(v_prev_156.get())&c.int(D((!c.int(D(7.0)))as f64)))as f64))|c.int(c.val(v_stage_150)))as f64));
let _=c.wait(c.method(this,S("writeBlock"),&[c.get(c.load("m_instant_protocol",super::m_instant_protocol::init,"INSTANT_SETTINGS_ADDR")?,S("activeDpiStage"))?,c.list(&[v_next_157.get()]),v_checkAlive_152.get()])?)?;
let _=c.wait(c.method(this,S("commitSaveMode"),&[v_checkAlive_152.get()])?)?;
store(&v_readBack_158,c.wait(c.method(this,S("readByte"),&[c.get(c.load("m_instant_protocol",super::m_instant_protocol::init,"INSTANT_SETTINGS_ADDR")?,S("activeDpiStage"))?])?)?);
let _=c.call(v_checkAlive_152.get(),U,&[S("during active DPI stage verification")])?;
if c.truth(B(!c.eq(D((c.int(v_readBack_158.get())&c.int(D(7.0)))as f64),c.val(v_stage_150)))){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("A825 active DPI stage write failed: got "),D((c.int(v_readBack_158.get())&c.int(D(7.0)))as f64),S("")])])?);
}}
return Ok(c.val(v_stage_150));
}
Ok(U)
}
// InstantA825HidClient_setActiveDpiStage @ 403
fn v_InstantA825HidClient_setActiveDpiStage_149(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_stage_150=c.slot(U);
c.assign(v_stage_150,arg(args,0));
{

if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[c.val(v_stage_150)])?));if !c.truth(left){B(c.cmp(c.val(v_stage_150),D(0.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(c.val(v_stage_150),c.load("m_instant_protocol",super::m_instant_protocol::init,"INSTANT_MAX_DPI_STAGES")?)>=0.0)}else{left}}){{

return Err(c.new_(c.global("RangeError"),&[c.concat(&[S("Invalid A825 DPI stage: "),c.val(v_stage_150),S("")])])?);
}}
return Ok(c.method(this,S("runWithDevice"),&[c.func(v_callback_151,true,Some(this),&[v_stage_150])])?);
}
Ok(U)
}
// callback @ 435
fn v_callback_161(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_count_160=caps[0];
let v_checkAlive_162=Cell::new(U);
store(&v_checkAlive_162,arg(args,0));
{
let v_mask_163=Cell::new(U);
let v_prevActive_164=Cell::new(U);
let v_prevMask_165=Cell::new(U);
let v_activeStage_166=Cell::new(U);
let v_clampedStage_167=Cell::new(U);
let v_readMask_168=Cell::new(U);
let v_readActive_169=Cell::new(U);
let _={let obj=this;let key=S("config");c.set(obj,key,Null)?};
store(&v_mask_163,D(c.num(D((c.int(D(1.0))<<(c.int(c.val(v_count_160))&31))as f64))-c.num(D(1.0))));
store(&v_prevActive_164,c.wait(c.method(this,S("readByte"),&[c.get(c.load("m_instant_protocol",super::m_instant_protocol::init,"INSTANT_SETTINGS_ADDR")?,S("activeDpiStage"))?])?)?);
store(&v_prevMask_165,c.wait(c.method(this,S("readByte"),&[c.get(c.load("m_instant_protocol",super::m_instant_protocol::init,"INSTANT_SETTINGS_ADDR")?,S("dpiStageEnable"))?])?)?);
let _=c.call(v_checkAlive_162.get(),U,&[S("during DPI stage count read")])?;
store(&v_activeStage_166,D((c.int(v_prevActive_164.get())&c.int(D(7.0)))as f64));
store(&v_clampedStage_167,{if c.truth(B(c.cmp(v_activeStage_166.get(),c.val(v_count_160))>=0.0)){D(c.num(c.val(v_count_160))-c.num(D(1.0)))}else{v_activeStage_166.get()}});
if c.truth(B(!c.eq(v_clampedStage_167.get(),v_activeStage_166.get()))){{

let _=c.wait(c.method(this,S("writeBlock"),&[c.get(c.load("m_instant_protocol",super::m_instant_protocol::init,"INSTANT_SETTINGS_ADDR")?,S("activeDpiStage"))?,c.list(&[D((c.int(D((c.int(v_prevActive_164.get())&c.int(D((!c.int(D(7.0)))as f64)))as f64))|c.int(v_clampedStage_167.get()))as f64)]),v_checkAlive_162.get()])?)?;
}}
let _=c.wait(c.method(this,S("writeBlock"),&[c.get(c.load("m_instant_protocol",super::m_instant_protocol::init,"INSTANT_SETTINGS_ADDR")?,S("dpiStageEnable"))?,c.list(&[D((c.int(D((c.int(v_prevMask_165.get())&c.int(D((!c.int(D(63.0)))as f64)))as f64))|c.int(v_mask_163.get()))as f64)]),v_checkAlive_162.get()])?)?;
let _=c.wait(c.method(this,S("commitSaveMode"),&[v_checkAlive_162.get()])?)?;
store(&v_readMask_168,c.wait(c.method(this,S("readByte"),&[c.get(c.load("m_instant_protocol",super::m_instant_protocol::init,"INSTANT_SETTINGS_ADDR")?,S("dpiStageEnable"))?])?)?);
store(&v_readActive_169,c.wait(c.method(this,S("readByte"),&[c.get(c.load("m_instant_protocol",super::m_instant_protocol::init,"INSTANT_SETTINGS_ADDR")?,S("activeDpiStage"))?])?)?);
let _=c.call(v_checkAlive_162.get(),U,&[S("during DPI stage count verification")])?;
if c.truth(B(!c.eq(D((c.int(v_readMask_168.get())&c.int(D(63.0)))as f64),v_mask_163.get()))){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("A825 DPI stage count write failed: got 0x"),c.method(v_readMask_168.get(),S("toString"),&[D(16.0)])?,S("")])])?);
}}
if c.truth(B(!c.eq(D((c.int(v_readActive_169.get())&c.int(D(7.0)))as f64),v_clampedStage_167.get()))){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("A825 active stage clamp failed: got "),D((c.int(v_readActive_169.get())&c.int(D(7.0)))as f64),S("")])])?);
}}
return Ok(c.val(v_count_160));
}
Ok(U)
}
// InstantA825HidClient_setDpiStageCount @ 431
fn v_InstantA825HidClient_setDpiStageCount_159(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_count_160=c.slot(U);
c.assign(v_count_160,arg(args,0));
{

if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[c.val(v_count_160)])?));if !c.truth(left){B(c.cmp(c.val(v_count_160),D(1.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(c.val(v_count_160),c.load("m_instant_protocol",super::m_instant_protocol::init,"INSTANT_MAX_DPI_STAGES")?)>0.0)}else{left}}){{

return Err(c.new_(c.global("RangeError"),&[c.concat(&[S("Invalid A825 DPI stage count: "),c.val(v_count_160),S("")])])?);
}}
return Ok(c.method(this,S("runWithDevice"),&[c.func(v_callback_161,true,Some(this),&[v_count_160])])?);
}
Ok(U)
}
// callback @ 465
fn v_callback_173(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_stage_171=caps[0];
let v_color_172=caps[1];
let v_checkAlive_174=Cell::new(U);
store(&v_checkAlive_174,arg(args,0));
{
let v_addr_175=Cell::new(U);
let v_prev_176=Cell::new(U);
let v_next_177=Cell::new(U);
let v_readBack_178=Cell::new(U);
let _={let obj=this;let key=S("config");c.set(obj,key,Null)?};
store(&v_addr_175,c.add(c.get(c.load("m_instant_protocol",super::m_instant_protocol::init,"INSTANT_SETTINGS_ADDR")?,S("stageColors"))?,D(c.num(c.val(v_stage_171))*c.num(D(3.0)))));
store(&v_prev_176,c.wait(c.method(this,S("readRange"),&[v_addr_175.get(),D(3.0),v_checkAlive_174.get()])?)?);
let _=c.call(v_checkAlive_174.get(),U,&[S("during DPI stage color read")])?;
store(&v_next_177,c.call(c.load("m_instant_protocol",super::m_instant_protocol::init,"encodeInstantDpiStageColor")?,U,&[c.list(&[c.get(v_prev_176.get(),D(0.0))?,c.get(v_prev_176.get(),D(1.0))?,c.get(v_prev_176.get(),D(2.0))?]),c.val(v_color_172)])?);
let _=c.wait(c.method(this,S("writeBlock"),&[v_addr_175.get(),v_next_177.get(),v_checkAlive_174.get()])?)?;
let _=c.wait(c.method(this,S("commitSaveMode"),&[v_checkAlive_174.get()])?)?;
store(&v_readBack_178,c.wait(c.method(this,S("readRange"),&[v_addr_175.get(),D(3.0),v_checkAlive_174.get()])?)?);
let _=c.call(v_checkAlive_174.get(),U,&[S("during DPI stage color verification")])?;
if c.truth({let left={let left=B(!c.eq(c.get(v_readBack_178.get(),D(0.0))?,c.get(v_next_177.get(),D(0.0))?));if !c.truth(left){B(!c.eq(c.get(v_readBack_178.get(),D(1.0))?,c.get(v_next_177.get(),D(1.0))?))}else{left}};if !c.truth(left){B(!c.eq(c.get(v_readBack_178.get(),D(2.0))?,c.get(v_next_177.get(),D(2.0))?))}else{left}}){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("A825 DPI stage "),c.val(v_stage_171),S(" color write failed to verify")])])?);
}}
return Ok(c.val(v_color_172));
}
Ok(U)
}
// InstantA825HidClient_setDpiStageColor @ 460
fn v_InstantA825HidClient_setDpiStageColor_170(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_stage_171=c.slot(U);
let v_color_172=c.slot(U);
c.assign(v_stage_171,arg(args,0));
c.assign(v_color_172,arg(args,1));
{

if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[c.val(v_stage_171)])?));if !c.truth(left){B(c.cmp(c.val(v_stage_171),D(0.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(c.val(v_stage_171),c.load("m_instant_protocol",super::m_instant_protocol::init,"INSTANT_MAX_DPI_STAGES")?)>=0.0)}else{left}}){{

return Err(c.new_(c.global("RangeError"),&[c.concat(&[S("Invalid A825 DPI stage: "),c.val(v_stage_171),S("")])])?);
}}
let _=c.call(c.load("m_instant_protocol",super::m_instant_protocol::init,"encodeInstantDpiStageColor")?,U,&[c.list(&[D(0.0),D(0.0),D(0.0)]),c.val(v_color_172)])?;
return Ok(c.method(this,S("runWithDevice"),&[c.func(v_callback_173,true,Some(this),&[v_stage_171,v_color_172])])?);
}
Ok(U)
}
// callback @ 486
fn v_callback_182(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_mode_181=caps[0];
let v_lighting_180=caps[1];
let v_checkAlive_183=Cell::new(U);
store(&v_checkAlive_183,arg(args,0));
{
let v_prevEnable_184=Cell::new(U);
let v_prevBright_185=Cell::new(U);
let v_encoded_186=Cell::new(U);
let v_readMode_187=Cell::new(U);
let v_readEnable_188=Cell::new(U);
let v_readBright_189=Cell::new(U);
let _={let obj=this;let key=S("config");c.set(obj,key,Null)?};
store(&v_prevEnable_184,c.wait(c.method(this,S("readByte"),&[c.get(c.load("m_instant_protocol",super::m_instant_protocol::init,"INSTANT_SETTINGS_ADDR")?,S("lightingEnable"))?])?)?);
store(&v_prevBright_185,c.wait(c.method(this,S("readByte"),&[c.get(c.load("m_instant_protocol",super::m_instant_protocol::init,"INSTANT_SETTINGS_ADDR")?,S("lightingBrightness"))?])?)?);
let _=c.call(v_checkAlive_183.get(),U,&[S("during lighting read")])?;
store(&v_encoded_186,c.call(c.load("m_instant_protocol",super::m_instant_protocol::init,"encodeInstantLighting")?,U,&[c.obj(&[(S("mode"),c.val(v_mode_181)),
(S("speed"),{let left=c.get(c.val(v_lighting_180),S("speed"))?;if left.nil(){D(3.0)}else{left}}),
(S("brightness"),{let left=c.get(c.val(v_lighting_180),S("brightness"))?;if left.nil(){D(100.0)}else{left}}),
(S("prevEnableByte"),v_prevEnable_184.get()),
(S("prevBrightnessByte"),v_prevBright_185.get())])])?);
let _=c.wait(c.method(this,S("writeBlock"),&[c.get(c.load("m_instant_protocol",super::m_instant_protocol::init,"INSTANT_SETTINGS_ADDR")?,S("lightingMode"))?,c.list(&[c.get(v_encoded_186.get(),S("modeByte"))?]),v_checkAlive_183.get()])?)?;
let _=c.wait(c.method(this,S("writeBlock"),&[c.get(c.load("m_instant_protocol",super::m_instant_protocol::init,"INSTANT_SETTINGS_ADDR")?,S("lightingEnable"))?,c.list(&[c.get(v_encoded_186.get(),S("enableByte"))?]),v_checkAlive_183.get()])?)?;
let _=c.wait(c.method(this,S("writeBlock"),&[c.get(c.load("m_instant_protocol",super::m_instant_protocol::init,"INSTANT_SETTINGS_ADDR")?,S("lightingBrightness"))?,c.list(&[c.get(v_encoded_186.get(),S("brightnessByte"))?]),v_checkAlive_183.get()])?)?;
let _=c.call(v_checkAlive_183.get(),U,&[S("before live lighting frame")])?;
let _=c.wait(c.method(this,S("send"),&[c.get(v_encoded_186.get(),S("liveFrame"))?])?)?;
let _=c.wait(c.method(this,S("commitSaveMode"),&[v_checkAlive_183.get()])?)?;
store(&v_readMode_187,c.wait(c.method(this,S("readByte"),&[c.get(c.load("m_instant_protocol",super::m_instant_protocol::init,"INSTANT_SETTINGS_ADDR")?,S("lightingMode"))?])?)?);
store(&v_readEnable_188,c.wait(c.method(this,S("readByte"),&[c.get(c.load("m_instant_protocol",super::m_instant_protocol::init,"INSTANT_SETTINGS_ADDR")?,S("lightingEnable"))?])?)?);
store(&v_readBright_189,c.wait(c.method(this,S("readByte"),&[c.get(c.load("m_instant_protocol",super::m_instant_protocol::init,"INSTANT_SETTINGS_ADDR")?,S("lightingBrightness"))?])?)?);
let _=c.call(v_checkAlive_183.get(),U,&[S("during lighting verification")])?;
if c.truth({let left={let left=B(!c.eq(v_readMode_187.get(),c.get(v_encoded_186.get(),S("modeByte"))?));if !c.truth(left){B(!c.eq(v_readEnable_188.get(),c.get(v_encoded_186.get(),S("enableByte"))?))}else{left}};if !c.truth(left){B(!c.eq(v_readBright_189.get(),c.get(v_encoded_186.get(),S("brightnessByte"))?))}else{left}}){{

return Err(c.new_(c.global("Error"),&[S("A825 lighting write failed to verify")])?);
}}
return Ok(c.val(v_lighting_180));
}
Ok(U)
}
// InstantA825HidClient_setLighting @ 481
fn v_InstantA825HidClient_setLighting_179(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_lighting_180=c.slot(U);
c.assign(v_lighting_180,arg(args,0));
{
let v_mode_181=c.slot(U);
c.assign(v_mode_181,c.get(c.val(v_lighting_180),S("mode"))?);
if c.truth({let left=B(!c.truth(c.val(v_mode_181)));if !c.truth(left){B(!c.truth(c.method(c.global("Object"),S("hasOwn"),&[c.load("m_instant_protocol",super::m_instant_protocol::init,"INSTANT_LIGHTING_MODES")?,c.val(v_mode_181)])?))}else{left}}){{

return Err(c.new_(c.global("RangeError"),&[c.concat(&[S("Unsupported A825 lighting mode: "),c.get(c.val(v_lighting_180),S("mode"))?,S("")])])?);
}}
return Ok(c.method(this,S("runWithDevice"),&[c.func(v_callback_182,true,Some(this),&[v_mode_181,v_lighting_180])])?);
}
Ok(U)
}
// callback @ 521
fn v_callback_193(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_zeroBased_192=caps[0];
let v_profile_191=caps[1];
let v_checkAlive_194=Cell::new(U);
store(&v_checkAlive_194,arg(args,0));
{
let v_prev_195=Cell::new(U);
let v_next_196=Cell::new(U);
let v_readBack_197=Cell::new(U);
let _={let obj=this;let key=S("config");c.set(obj,key,Null)?};
store(&v_prev_195,c.wait(c.method(this,S("readByte"),&[c.get(c.load("m_instant_protocol",super::m_instant_protocol::init,"INSTANT_SETTINGS_ADDR")?,S("profile"))?])?)?);
let _=c.call(v_checkAlive_194.get(),U,&[S("during profile read")])?;
store(&v_next_196,D((c.int(D((c.int(v_prev_195.get())&c.int(D((!c.int(D(96.0)))as f64)))as f64))|c.int(D((c.int(D((c.int(c.val(v_zeroBased_192))&c.int(D(3.0)))as f64))<<(c.int(D(5.0))&31))as f64)))as f64));
let _=c.wait(c.method(this,S("writeBlock"),&[c.get(c.load("m_instant_protocol",super::m_instant_protocol::init,"INSTANT_SETTINGS_ADDR")?,S("profile"))?,c.list(&[v_next_196.get()]),v_checkAlive_194.get()])?)?;
let _=c.wait(c.method(this,S("commitSaveMode"),&[v_checkAlive_194.get()])?)?;
store(&v_readBack_197,c.wait(c.method(this,S("readByte"),&[c.get(c.load("m_instant_protocol",super::m_instant_protocol::init,"INSTANT_SETTINGS_ADDR")?,S("profile"))?])?)?);
let _=c.call(v_checkAlive_194.get(),U,&[S("during profile verification")])?;
if c.truth(B(!c.eq(D((c.int(D((c.int(v_readBack_197.get())>>(c.int(D(5.0))&31))as f64))&c.int(D(3.0)))as f64),c.val(v_zeroBased_192)))){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("A825 profile write failed: got "),c.add(D((c.int(D((c.int(v_readBack_197.get())>>(c.int(D(5.0))&31))as f64))&c.int(D(3.0)))as f64),D(1.0)),S("")])])?);
}}
return Ok(c.val(v_profile_191));
}
Ok(U)
}
// InstantA825HidClient_setProfile @ 516
fn v_InstantA825HidClient_setProfile_190(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_profile_191=c.slot(U);
c.assign(v_profile_191,arg(args,0));
{
let v_zeroBased_192=c.slot(U);
if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[c.val(v_profile_191)])?));if !c.truth(left){B(c.cmp(c.val(v_profile_191),D(1.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(c.val(v_profile_191),D(4.0))>0.0)}else{left}}){{

return Err(c.new_(c.global("RangeError"),&[c.concat(&[S("Invalid A825 profile: "),c.val(v_profile_191),S("")])])?);
}}
c.assign(v_zeroBased_192,D(c.num(c.val(v_profile_191))-c.num(D(1.0))));
return Ok(c.method(this,S("runWithDevice"),&[c.func(v_callback_193,true,Some(this),&[v_zeroBased_192,v_profile_191])])?);
}
Ok(U)
}
// callback @ 541
fn v_callback_202(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_dpi_199=caps[0];
let v_mode_200=caps[1];
let v_checkAlive_203=Cell::new(U);
store(&v_checkAlive_203,arg(args,0));
{

let _={let obj=this;let key=S("config");c.set(obj,key,Null)?};
{'v_loop_204: for elem in c.items(c.call(c.load("m_instant_protocol",super::m_instant_protocol::init,"instantDpiFrames")?,U,&[c.val(v_dpi_199),c.val(v_mode_200)])?)?{c.step()?;let v_frame_205=Cell::new(U);store(&v_frame_205,elem);'v_loop_204_next: {{

let _=c.wait(c.method(this,S("send"),&[v_frame_205.get()])?)?;
let _=c.call(v_checkAlive_203.get(),U,&[S("during live DPI write")])?;
}}}}
return Ok(c.val(v_dpi_199));
}
Ok(U)
}
// InstantA825HidClient_setLiveDpi @ 540
fn v_InstantA825HidClient_setLiveDpi_198(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_dpi_199=c.slot(U);
let v_mode_200=c.slot(U);
c.assign(v_dpi_199,arg(args,0));
let v_v_201=arg(args,1);c.assign(v_mode_200,if v_v_201.undef(){D(0.0)}else{v_v_201});
{

return Ok(c.method(this,S("runWithDevice"),&[c.func(v_callback_202,true,Some(this),&[v_dpi_199,v_mode_200])])?);
}
Ok(U)
}
// InstantA825HidClient_fields @ 0
fn v_InstantA825HidClient_fields_206(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

let _={let obj=this;let key=S("device");c.set(obj,key,U)?};
let _={let obj=this;let key=S("config");c.set(obj,key,Null)?};
let _={let obj=this;let key=S("status");c.set(obj,key,Null)?};
let _={let obj=this;let key=S("queue");c.set(obj,key,c.method(c.global("Promise"),S("resolve"),&[])?)?};
let _={let obj=this;let key=S("generation");c.set(obj,key,D(0.0))?};
let _={let obj=this;let key=S("opening");c.set(obj,key,Null)?};
let _={let obj=this;let key=S("closing");c.set(obj,key,Null)?};
}
Ok(U)
}
