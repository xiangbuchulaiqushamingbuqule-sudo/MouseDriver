// Native Rust port of @openmouse/protocol 0.92.0. AGPL-3.0-or-later. See tools/translate.mjs.
// drivers/angry-miao/am30-hid.js
use crate::*;
pub(super) fn init(c:&Ctx)->R{
let this=U;
c.define("m_drivers_angry_miao_am30_hid","delay",c.func(v_callback_1,false,Some(this),&[]));
c.define("m_drivers_angry_miao_am30_hid","RECEIVER_EFFECTS",c.list(&[S("Static"),S("Breathing single"),S("Neon"),S("Wave"),S("Marquee"),S("Ring"),S("Buffer"),S("Chase")]));
c.define("m_drivers_angry_miao_am30_hid","AngryMiaoAm30HidClient",{let class=c.class("AngryMiaoAm30HidClient",c.load("m_drivers_angry_miao_base",super::m_drivers_angry_miao_base::init,"AngryMiaoHidClient")?,c.func(v_AngryMiaoAm30HidClient_fields_336,false,None,&[]),c.func(v_AngryMiaoAm30HidClient_constructor_5,false,None,&[]),&[(true,false,"isSupported",c.func(v_AngryMiaoAm30HidClient_isSupported_7,false,None,&[])),
(false,true,"transport",c.func(v_AngryMiaoAm30HidClient_transport_15,false,None,&[])),
(false,true,"profile",c.func(v_AngryMiaoAm30HidClient_profile_17,false,None,&[])),
(false,true,"model",c.func(v_AngryMiaoAm30HidClient_model_18,false,None,&[])),
(false,false,"rawSend",c.func(v_AngryMiaoAm30HidClient_rawSend_19,true,None,&[])),
(false,false,"rawRead",c.func(v_AngryMiaoAm30HidClient_rawRead_22,true,None,&[])),
(false,false,"pollStatus",c.func(v_AngryMiaoAm30HidClient_pollStatus_24,true,None,&[])),
(false,false,"waitReady",c.func(v_AngryMiaoAm30HidClient_waitReady_25,true,None,&[])),
(false,false,"prepareRelay",c.func(v_AngryMiaoAm30HidClient_prepareRelay_29,true,None,&[])),
(false,false,"verifyReply",c.func(v_AngryMiaoAm30HidClient_verifyReply_30,false,None,&[])),
(false,false,"relay",c.func(v_AngryMiaoAm30HidClient_relay_37,true,None,&[])),
(false,false,"command",c.func(v_AngryMiaoAm30HidClient_command_44,true,None,&[])),
(false,false,"exchange",c.func(v_AngryMiaoAm30HidClient_exchange_52,true,None,&[])),
(false,false,"sendWrite",c.func(v_AngryMiaoAm30HidClient_sendWrite_57,true,None,&[])),
(false,false,"transmit",c.func(v_AngryMiaoAm30HidClient_transmit_60,true,None,&[])),
(false,false,"assertModelVerified",c.func(v_AngryMiaoAm30HidClient_assertModelVerified_67,false,None,&[])),
(false,true,"modelVerified",c.func(v_AngryMiaoAm30HidClient_modelVerified_68,false,None,&[])),
(false,false,"requestBluetooth",c.func(v_AngryMiaoAm30HidClient_requestBluetooth_69,false,None,&[])),
(false,false,"exchangeBluetooth",c.func(v_AngryMiaoAm30HidClient_exchangeBluetooth_87,false,None,&[])),
(false,false,"bluetoothBattery",c.func(v_AngryMiaoAm30HidClient_bluetoothBattery_94,false,None,&[])),
(false,false,"getDeviceId",c.func(v_AngryMiaoAm30HidClient_getDeviceId_99,true,None,&[])),
(false,false,"getFirmwareVersion",c.func(v_AngryMiaoAm30HidClient_getFirmwareVersion_101,true,None,&[])),
(false,false,"getOptionParam0",c.func(v_AngryMiaoAm30HidClient_getOptionParam0_103,true,None,&[])),
(false,false,"getReportRate",c.func(v_AngryMiaoAm30HidClient_getReportRate_104,true,None,&[])),
(false,false,"getKeyMatrix",c.func(v_AngryMiaoAm30HidClient_getKeyMatrix_107,true,None,&[])),
(false,false,"patchOptions",c.func(v_AngryMiaoAm30HidClient_patchOptions_115,true,None,&[])),
(false,false,"buttonSlots",c.func(v_AngryMiaoAm30HidClient_buttonSlots_128,false,None,&[])),
(false,false,"readProfile",c.func(v_AngryMiaoAm30HidClient_readProfile_129,true,None,&[])),
(false,false,"setProfile",c.func(v_AngryMiaoAm30HidClient_setProfile_131,false,None,&[])),
(false,false,"switchProfile",c.func(v_AngryMiaoAm30HidClient_switchProfile_134,true,None,&[])),
(false,false,"confirmedProfile",c.func(v_AngryMiaoAm30HidClient_confirmedProfile_139,false,None,&[])),
(false,false,"getButtonOptions",c.func(v_AngryMiaoAm30HidClient_getButtonOptions_140,false,None,&[])),
(false,false,"writeButtonMapping",c.func(v_AngryMiaoAm30HidClient_writeButtonMapping_144,false,None,&[])),
(false,false,"writeButton",c.func(v_AngryMiaoAm30HidClient_writeButton_147,true,None,&[])),
(false,false,"readButtonMappings",c.func(v_AngryMiaoAm30HidClient_readButtonMappings_156,true,None,&[])),
(false,false,"getDpi",c.func(v_AngryMiaoAm30HidClient_getDpi_162,true,None,&[])),
(false,false,"writeStageTable",c.func(v_AngryMiaoAm30HidClient_writeStageTable_169,true,None,&[])),
(false,false,"writeDpiStage",c.func(v_AngryMiaoAm30HidClient_writeDpiStage_177,true,None,&[])),
(false,false,"setDpiStageColor",c.func(v_AngryMiaoAm30HidClient_setDpiStageColor_187,false,None,&[])),
(false,false,"writeActiveDpiStage",c.func(v_AngryMiaoAm30HidClient_writeActiveDpiStage_199,true,None,&[])),
(false,false,"writeDpiStageCount",c.func(v_AngryMiaoAm30HidClient_writeDpiStageCount_205,true,None,&[])),
(false,false,"applySettings",c.func(v_AngryMiaoAm30HidClient_applySettings_213,true,None,&[])),
(false,true,"sleepOffset",c.func(v_AngryMiaoAm30HidClient_sleepOffset_236,false,None,&[])),
(false,false,"writeBlastMode",c.func(v_AngryMiaoAm30HidClient_writeBlastMode_237,true,None,&[])),
(false,false,"mouseLight",c.func(v_AngryMiaoAm30HidClient_mouseLight_239,false,None,&[])),
(false,false,"setLighting",c.func(v_AngryMiaoAm30HidClient_setLighting_244,false,None,&[])),
(false,false,"writeLighting",c.func(v_AngryMiaoAm30HidClient_writeLighting_247,true,None,&[])),
(false,false,"receiverCommand",c.func(v_AngryMiaoAm30HidClient_receiverCommand_255,false,None,&[])),
(false,false,"readReceiverStatus",c.func(v_AngryMiaoAm30HidClient_readReceiverStatus_261,false,None,&[])),
(false,false,"readReceiverFirmware",c.func(v_AngryMiaoAm30HidClient_readReceiverFirmware_263,true,None,&[])),
(false,false,"receiverOnlyStatus",c.func(v_AngryMiaoAm30HidClient_receiverOnlyStatus_270,true,None,&[])),
(false,false,"readReceiverLight",c.func(v_AngryMiaoAm30HidClient_readReceiverLight_279,true,None,&[])),
(false,false,"setReceiverLight",c.func(v_AngryMiaoAm30HidClient_setReceiverLight_290,true,None,&[])),
(false,false,"readStatus",c.func(v_AngryMiaoAm30HidClient_readStatus_293,false,None,&[])),
(false,false,"readStatusNow",c.func(v_AngryMiaoAm30HidClient_readStatusNow_295,true,None,&[]))]);class});
Ok(U)
}
// callback @ 3
fn v_callback_3(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_ms_2=caps[0];
let v_resolve_4=Cell::new(U);
store(&v_resolve_4,arg(args,0));
Ok(c.call(c.global("setTimeout"),U,&[v_resolve_4.get(),c.val(v_ms_2)])?)
}
// callback @ 3
fn v_callback_1(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_ms_2=c.slot(U);
c.assign(v_ms_2,arg(args,0));
Ok(c.new_(c.global("Promise"),&[c.func(v_callback_3,false,Some(this),&[v_ms_2])])?)
}
// AngryMiaoAm30HidClient_constructor @ 32
fn v_AngryMiaoAm30HidClient_constructor_5(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_6=Cell::new(U);
store(&v_device_6,arg(args,0));
{

let _=c.base(c.load("m_drivers_angry_miao_am30_hid",super::m_drivers_angry_miao_am30_hid::init,"AngryMiaoAm30HidClient")?,this,&[v_device_6.get()])?;
let _={let obj=this;let key=S("transportEntry");c.set(obj,key,c.method(c.load("m_angry_miao_am30",super::m_angry_miao_am30::init,"ANGRY_MIAO_PRODUCTS")?,S("get"),&[c.get(v_device_6.get(),S("productId"))?])?)?};
}
Ok(U)
}
// callback @ 43
fn v_callback_13(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_entry_9=caps[0];
let v_hasControl_10=caps[1];
let v_c_14=Cell::new(U);
store(&v_c_14,arg(args,0));
Ok({let left={let left=B(c.eq(c.get(v_c_14.get(),S("usagePage"))?,c.get(c.val(v_entry_9),S("usagePage"))?));if c.truth(left){B(c.eq(c.get(v_c_14.get(),S("usage"))?,c.get(c.val(v_entry_9),S("usage"))?))}else{left}};if !c.truth(left){c.call(c.val(v_hasControl_10),U,&[{let left=c.get(v_c_14.get(),S("children"))?;if left.nil(){c.list(&[])}else{left}}])?}else{left}})
}
// callback @ 43
fn v_callback_11(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_entry_9=caps[0];
let v_hasControl_10=caps[1];
let v_collections_12=Cell::new(U);
store(&v_collections_12,arg(args,0));
Ok(c.method(v_collections_12.get(),S("some"),&[c.func(v_callback_13,false,Some(this),&[v_entry_9,v_hasControl_10])])?)
}
// AngryMiaoAm30HidClient_isSupported @ 36
fn v_AngryMiaoAm30HidClient_isSupported_7(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_8=Cell::new(U);
store(&v_device_8,arg(args,0));
{
let v_entry_9=c.slot(U);
let v_hasControl_10=c.slot(U);
c.assign(v_entry_9,c.method(c.load("m_angry_miao_am30",super::m_angry_miao_am30::init,"ANGRY_MIAO_PRODUCTS")?,S("get"),&[c.get(v_device_8.get(),S("productId"))?])?);
if c.truth({let left=B(!c.eq(c.get(v_device_8.get(),S("vendorId"))?,c.load("m_angry_miao_am30",super::m_angry_miao_am30::init,"ANGRY_MIAO_VENDOR_ID")?));if !c.truth(left){B(!c.truth(c.val(v_entry_9)))}else{left}}){return Ok(B(false));}
if c.truth(B(!c.truth(c.method(c.load("m_angry_miao_am30",super::m_angry_miao_am30::init,"ANGRY_MIAO_PRODUCT_NAME")?,S("test"),&[{let left=c.get(v_device_8.get(),S("productName"))?;if left.nil(){S("")}else{left}}])?))){return Ok(B(false));}
c.assign(v_hasControl_10,c.func(v_callback_11,false,Some(this),&[v_entry_9,v_hasControl_10]));
return Ok(c.call(c.val(v_hasControl_10),U,&[c.get(v_device_8.get(),S("collections"))?])?);
}
Ok(U)
}
// AngryMiaoAm30HidClient_transport @ 46
fn v_AngryMiaoAm30HidClient_transport_15(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok({let left='v_opt_16: {c.get({let optional=c.get(this,S("transportEntry"))?;if optional.nil(){break 'v_opt_16 U;}optional},S("transport"))?};if left.nil(){S("direct")}else{left}});
}
Ok(U)
}
// AngryMiaoAm30HidClient_profile @ 49
fn v_AngryMiaoAm30HidClient_profile_17(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok({let left=c.get(this,S("resolvedProfile"))?;if left.nil(){c.load("m_angry_miao_am30",super::m_angry_miao_am30::init,"ANGRY_MIAO_INFINITY_PROFILE")?}else{left}});
}
Ok(U)
}
// AngryMiaoAm30HidClient_model @ 52
fn v_AngryMiaoAm30HidClient_model_18(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.get(this,S("profile"))?);
}
Ok(U)
}
// AngryMiaoAm30HidClient_rawSend @ 56
fn v_AngryMiaoAm30HidClient_rawSend_19(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_bytes_20=Cell::new(U);
store(&v_bytes_20,arg(args,0));
{
let v_buf_21=Cell::new(U);
store(&v_buf_21,c.new_(c.global("Uint8Array"),&[c.load("m_angry_miao_am30",super::m_angry_miao_am30::init,"AM30_REPORT_SIZE")?])?);
let _=c.method(v_buf_21.get(),S("set"),&[{if c.truth(B(c.is_a(v_bytes_20.get(),c.global("Uint8Array")))){c.method(v_bytes_20.get(),S("subarray"),&[D(0.0),c.load("m_angry_miao_am30",super::m_angry_miao_am30::init,"AM30_REPORT_SIZE")?])?}else{c.method(v_bytes_20.get(),S("slice"),&[D(0.0),c.load("m_angry_miao_am30",super::m_angry_miao_am30::init,"AM30_REPORT_SIZE")?])?}}])?;
let _=c.wait(c.method(c.get(this,S("device"))?,S("sendFeatureReport"),&[c.load("m_angry_miao_am30",super::m_angry_miao_am30::init,"AM30_REPORT_ID")?,v_buf_21.get()])?)?;
}
Ok(U)
}
// AngryMiaoAm30HidClient_rawRead @ 61
fn v_AngryMiaoAm30HidClient_rawRead_22(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_view_23=Cell::new(U);
store(&v_view_23,c.wait(c.method(c.get(this,S("device"))?,S("receiveFeatureReport"),&[c.load("m_angry_miao_am30",super::m_angry_miao_am30::init,"AM30_REPORT_ID")?])?)?);
return Ok(c.new_(c.global("Uint8Array"),&[c.method(c.get(v_view_23.get(),S("buffer"))?,S("slice"),&[c.get(v_view_23.get(),S("byteOffset"))?,c.add(c.get(v_view_23.get(),S("byteOffset"))?,c.get(v_view_23.get(),S("byteLength"))?)])?])?);
}
Ok(U)
}
// AngryMiaoAm30HidClient_pollStatus @ 66
fn v_AngryMiaoAm30HidClient_pollStatus_24(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

let _=c.wait(c.method(this,S("rawSend"),&[c.list(&[c.get(c.load("m_angry_miao_am30",super::m_angry_miao_am30::init,"AM30_RELAY")?,S("GET_STATUS"))?])])?)?;
let _=c.wait(c.call(c.load("m_drivers_angry_miao_am30_hid",super::m_drivers_angry_miao_am30_hid::init,"delay")?,U,&[D(10.0)])?)?;
return Ok(c.method(this,S("rawRead"),&[])?);
}
Ok(U)
}
// AngryMiaoAm30HidClient_waitReady @ 71
fn v_AngryMiaoAm30HidClient_waitReady_25(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_byte_26=Cell::new(U);
store(&v_byte_26,arg(args,0));
{

{let v_attempt_28=Cell::new(U);store(&v_attempt_28,D(0.0));'v_loop_27: while c.truth(B(c.cmp(v_attempt_28.get(),D(8.0))<0.0)){c.step()?;'v_loop_27_next: {{

let _=c.wait(c.call(c.load("m_drivers_angry_miao_am30_hid",super::m_drivers_angry_miao_am30_hid::init,"delay")?,U,&[D(100.0)])?)?;
if c.truth(B(c.eq(c.get(c.wait(c.method(this,S("pollStatus"),&[])?)?,v_byte_26.get())?,D(1.0)))){return Ok(B(true));}
}}let _={let old=v_attempt_28.get();let new=c.add(old,D(1.0));store(&v_attempt_28,new);old};}}
return Ok(B(false));
}
Ok(U)
}
// AngryMiaoAm30HidClient_prepareRelay @ 80
fn v_AngryMiaoAm30HidClient_prepareRelay_29(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

let _=c.wait(c.method(this,S("rawSend"),&[c.list(&[c.get(c.load("m_angry_miao_am30",super::m_angry_miao_am30::init,"AM30_RELAY")?,S("SELECT_TARGET"))?,c.load("m_angry_miao_am30",super::m_angry_miao_am30::init,"AM30_TARGET_MOUSE")?])])?)?;
let _=c.wait(c.call(c.load("m_drivers_angry_miao_am30_hid",super::m_drivers_angry_miao_am30_hid::init,"delay")?,U,&[D(50.0)])?)?;
if c.truth(B(!c.truth(c.wait(c.method(this,S("waitReady"),&[D(5.0)])?)?))){return Err(c.new_(c.global("Error"),&[S("The 2.4 GHz receiver never became ready to send.")])?);}
let _=c.wait(c.method(this,S("rawSend"),&[c.list(&[c.get(c.load("m_angry_miao_am30",super::m_angry_miao_am30::init,"AM30_RELAY")?,S("SET_LENGTH"))?,c.load("m_angry_miao_am30",super::m_angry_miao_am30::init,"AM30_RELAY_LENGTH")?])])?)?;
let _=c.wait(c.call(c.load("m_drivers_angry_miao_am30_hid",super::m_drivers_angry_miao_am30_hid::init,"delay")?,U,&[D(10.0)])?)?;
}
Ok(U)
}
// callback @ 93
fn v_callback_35(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_byte_36=Cell::new(U);
store(&v_byte_36,arg(args,0));
Ok(B(c.eq(v_byte_36.get(),D(0.0))))
}
// AngryMiaoAm30HidClient_verifyReply @ 89
fn v_AngryMiaoAm30HidClient_verifyReply_30(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_resp_31=Cell::new(U);
let v_cmd_32=Cell::new(U);
let v_echoes_33=Cell::new(U);
store(&v_resp_31,arg(args,0));
store(&v_cmd_32,arg(args,1));
store(&v_echoes_33,arg(args,2));
{
let v_id_34=Cell::new(U);
store(&v_id_34,c.concat(&[S("0x"),c.method(v_cmd_32.get(),S("toString"),&[D(16.0)])?,S("")]));
if c.truth(B(c.cmp(c.get(v_resp_31.get(),S("length"))?,c.load("m_angry_miao_am30",super::m_angry_miao_am30::init,"AM30_REPORT_SIZE")?)<0.0)){return Err(c.new_(c.global("Error"),&[c.concat(&[S("Command "),v_id_34.get(),S(" returned "),c.get(v_resp_31.get(),S("length"))?,S(" bytes, expected "),c.load("m_angry_miao_am30",super::m_angry_miao_am30::init,"AM30_REPORT_SIZE")?,S(".")])])?);}
if c.truth(c.method(v_resp_31.get(),S("every"),&[c.func(v_callback_35,false,Some(this),&[])])?){return Err(c.new_(c.global("Error"),&[c.concat(&[S("Command "),v_id_34.get(),S(" was not answered (all-zero response).")])])?);}
if c.truth({let left=v_echoes_33.get();if c.truth(left){B(!c.eq(c.get(v_resp_31.get(),D(0.0))?,v_cmd_32.get()))}else{left}}){return Err(c.new_(c.global("Error"),&[c.concat(&[S("Command "),v_id_34.get(),S(" answered with id 0x"),c.method(c.get(v_resp_31.get(),D(0.0))?,S("toString"),&[D(16.0)])?,S(".")])])?);}
return Ok(v_resp_31.get());
}
Ok(U)
}
// callback @ 112
fn v_callback_43(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(U)
}
// AngryMiaoAm30HidClient_relay @ 100
fn v_AngryMiaoAm30HidClient_relay_37(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_exchange_38=Cell::new(U);
store(&v_exchange_38,arg(args,0));
{
let v_failure_39=Cell::new(U);
store(&v_failure_39,U);
{let v_attempt_41=Cell::new(U);store(&v_attempt_41,D(0.0));'v_loop_40: while c.truth(B(c.cmp(v_attempt_41.get(),c.load("m_angry_miao_am30",super::m_angry_miao_am30::init,"AM30_RELAY_ATTEMPTS")?)<0.0)){c.step()?;'v_loop_40_next: {{

if c.truth(B(c.cmp(v_attempt_41.get(),D(0.0))>0.0)){let _=c.wait(c.call(c.load("m_drivers_angry_miao_am30_hid",super::m_drivers_angry_miao_am30_hid::init,"delay")?,U,&[D(100.0)])?)?;}
{let result=match (||->Result<Flow,V>{{

return Ok(Flow::Return(c.wait(c.call(v_exchange_38.get(),U,&[])?)?));
}Ok(Flow::Next)})(){Err(caught)=>(||->Result<Flow,V>{let v_error_42=Cell::new(U);store(&v_error_42,caught);{

let _={store(&v_failure_39,v_error_42.get())};
}Ok(Flow::Next)})(),other=>other};match result? {Flow::Next=>{},Flow::Return(v)=>{return Ok(v);},Flow::Break=>{break 'v_loop_40;},Flow::Continue=>{break 'v_loop_40_next;}}}
}}let _={let old=v_attempt_41.get();let new=c.add(old,D(1.0));store(&v_attempt_41,new);old};}}
let _=c.wait(c.method(c.method(this,S("rawSend"),&[c.list(&[c.get(c.load("m_angry_miao_am30",super::m_angry_miao_am30::init,"AM30_RELAY")?,S("SELECT_TARGET"))?,c.load("m_angry_miao_am30",super::m_angry_miao_am30::init,"AM30_TARGET_NONE")?])])?,S("catch"),&[c.func(v_callback_43,false,Some(this),&[])])?)?;
return Err(v_failure_39.get());
}
Ok(U)
}
// callback @ 120
fn v_callback_51(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_request_48=caps[0];
let v_echoes_49=caps[1];


Ok(c.method(this,S("exchange"),&[c.val(v_request_48),c.val(v_echoes_49)])?)
}
// AngryMiaoAm30HidClient_command @ 116
fn v_AngryMiaoAm30HidClient_command_44(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_bytes_45=Cell::new(U);
let v_opts_46=Cell::new(U);
store(&v_bytes_45,arg(args,0));
let v_v_47=arg(args,1);store(&v_opts_46,if v_v_47.undef(){c.obj(&[])}else{v_v_47});
{
let v_request_48=c.slot(U);
let v_echoes_49=c.slot(U);
c.assign(v_request_48,c.list(&{let mut v_v_50=Vec::new();v_v_50.extend(c.items(v_bytes_45.get())?);v_v_50}));
c.assign(v_echoes_49,{let left=c.get(v_opts_46.get(),S("echoes"))?;if left.nil(){B(true)}else{left}});
return Ok(c.method(this,S("enqueue"),&[c.func(v_callback_51,false,Some(this),&[v_request_48,v_echoes_49])])?);
}
Ok(U)
}
// callback @ 133
fn v_callback_56(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_encoded_55=caps[0];
let v_bytes_53=caps[1];
let v_echoes_54=caps[2];


{

let _=c.wait(c.method(this,S("prepareRelay"),&[])?)?;
let _=c.wait(c.method(this,S("rawSend"),&[c.val(v_encoded_55)])?)?;
if c.truth(B(!c.truth(c.wait(c.method(this,S("waitReady"),&[D(0.0)])?)?))){return Err(c.new_(c.global("Error"),&[S("The 2.4 GHz receiver never became ready to read.")])?);}
let _=c.wait(c.method(this,S("rawSend"),&[c.list(&[c.get(c.load("m_angry_miao_am30",super::m_angry_miao_am30::init,"AM30_RELAY")?,S("NOTICE_READ"))?])])?)?;
let _=c.wait(c.call(c.load("m_drivers_angry_miao_am30_hid",super::m_drivers_angry_miao_am30_hid::init,"delay")?,U,&[D(10.0)])?)?;
return Ok(c.method(this,S("verifyReply"),&[c.wait(c.method(this,S("rawRead"),&[])?)?,c.get(c.val(v_bytes_53),D(0.0))?,c.val(v_echoes_54)])?);
}
Ok(U)
}
// AngryMiaoAm30HidClient_exchange @ 123
fn v_AngryMiaoAm30HidClient_exchange_52(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_bytes_53=c.slot(U);
let v_echoes_54=c.slot(U);
c.assign(v_bytes_53,arg(args,0));
c.assign(v_echoes_54,arg(args,1));
{
let v_encoded_55=c.slot(U);
c.assign(v_encoded_55,c.call(c.load("m_angry_miao_am30",super::m_angry_miao_am30::init,"am30EncodeCommand")?,U,&[c.val(v_bytes_53)])?);
let _=c.wait(c.method(this,S("open"),&[])?)?;
if c.truth(B(c.eq(c.get(this,S("transport"))?,S("bluetooth")))){return Ok(c.method(this,S("exchangeBluetooth"),&[c.val(v_encoded_55),c.get(c.val(v_bytes_53),D(0.0))?,c.val(v_echoes_54)])?);}
if c.truth(B(c.eq(c.get(this,S("transport"))?,S("direct")))){{

let _=c.wait(c.method(this,S("rawSend"),&[c.val(v_encoded_55)])?)?;
let _=c.wait(c.call(c.load("m_drivers_angry_miao_am30_hid",super::m_drivers_angry_miao_am30_hid::init,"delay")?,U,&[D(10.0)])?)?;
return Ok(c.method(this,S("verifyReply"),&[c.wait(c.method(this,S("rawRead"),&[])?)?,c.get(c.val(v_bytes_53),D(0.0))?,c.val(v_echoes_54)])?);
}}
return Ok(c.method(this,S("relay"),&[c.func(v_callback_56,true,Some(this),&[v_encoded_55,v_bytes_53,v_echoes_54])])?);
}
Ok(U)
}
// callback @ 146
fn v_callback_59(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_cmd_58=caps[0];


Ok(c.method(this,S("transmit"),&[c.val(v_cmd_58)])?)
}
// AngryMiaoAm30HidClient_sendWrite @ 144
fn v_AngryMiaoAm30HidClient_sendWrite_57(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_cmd_58=c.slot(U);
c.assign(v_cmd_58,arg(args,0));
{

let _=c.method(this,S("assertModelVerified"),&[])?;
return Ok(c.method(this,S("enqueue"),&[c.func(v_callback_59,false,Some(this),&[v_cmd_58])])?);
}
Ok(U)
}
// callback @ 163
fn v_callback_64(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(c.method(this,S("prepareRelay"),&[])?)
}
// callback @ 169
fn v_callback_66(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(U)
}
// AngryMiaoAm30HidClient_transmit @ 149
fn v_AngryMiaoAm30HidClient_transmit_60(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_cmd_61=Cell::new(U);
store(&v_cmd_61,arg(args,0));
{
let v_encoded_62=Cell::new(U);
store(&v_encoded_62,c.call(c.load("m_angry_miao_am30",super::m_angry_miao_am30::init,"am30EncodeCommand")?,U,&[c.list(&{let mut v_v_63=Vec::new();v_v_63.extend(c.items(v_cmd_61.get())?);v_v_63})])?);
let _=c.wait(c.method(this,S("open"),&[])?)?;
if c.truth(B(c.eq(c.get(this,S("transport"))?,S("bluetooth")))){{

let _=c.wait(c.method(c.get(this,S("device"))?,S("sendReport"),&[c.load("m_angry_miao_am30",super::m_angry_miao_am30::init,"AM30_BT_REPORT_ID")?,c.call(c.load("m_angry_miao_am30",super::m_angry_miao_am30::init,"am30BluetoothPacket")?,U,&[v_encoded_62.get()])?])?)?;
let _=c.wait(c.call(c.load("m_drivers_angry_miao_am30_hid",super::m_drivers_angry_miao_am30_hid::init,"delay")?,U,&[D(60.0)])?)?;
return Ok(U);
}}
if c.truth(B(c.eq(c.get(this,S("transport"))?,S("direct")))){{

let _=c.wait(c.method(this,S("rawSend"),&[v_encoded_62.get()])?)?;
let _=c.wait(c.call(c.load("m_drivers_angry_miao_am30_hid",super::m_drivers_angry_miao_am30_hid::init,"delay")?,U,&[D(10.0)])?)?;
return Ok(U);
}}
let _=c.wait(c.method(this,S("relay"),&[c.func(v_callback_64,false,Some(this),&[])])?)?;
{let result=match (||->Result<Flow,V>{{

let _=c.wait(c.method(this,S("rawSend"),&[v_encoded_62.get()])?)?;
}Ok(Flow::Next)})(){Err(caught)=>(||->Result<Flow,V>{let v_error_65=Cell::new(U);store(&v_error_65,caught);{

let _=c.wait(c.method(c.method(this,S("rawSend"),&[c.list(&[c.get(c.load("m_angry_miao_am30",super::m_angry_miao_am30::init,"AM30_RELAY")?,S("SELECT_TARGET"))?,c.load("m_angry_miao_am30",super::m_angry_miao_am30::init,"AM30_TARGET_NONE")?])])?,S("catch"),&[c.func(v_callback_66,false,Some(this),&[])])?)?;
return Err(v_error_65.get());
}Ok(Flow::Next)})(),other=>other};match result? {Flow::Next=>{},Flow::Return(v)=>{return Ok(v);},Flow::Break=>{unreachable!();},Flow::Continue=>{unreachable!();}}}
let _=c.wait(c.call(c.load("m_drivers_angry_miao_am30_hid",super::m_drivers_angry_miao_am30_hid::init,"delay")?,U,&[D(50.0)])?)?;
}
Ok(U)
}
// AngryMiaoAm30HidClient_assertModelVerified @ 174
fn v_AngryMiaoAm30HidClient_assertModelVerified_67(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

if c.truth(B(!c.truth(c.get(this,S("modelVerified"))?))){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("Device id "),{let left=c.get(this,S("deviceId"))?;if left.nil(){S("unknown")}else{left}},S(" is not a verified Angry Miao model; settings are read-only.")])])?);
}}
}
Ok(U)
}
// AngryMiaoAm30HidClient_modelVerified @ 179
fn v_AngryMiaoAm30HidClient_modelVerified_68(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok({let left=B(!c.eq(c.get(this,S("deviceId"))?,Null));if c.truth(left){c.method(c.load("m_angry_miao_am30",super::m_angry_miao_am30::init,"ANGRY_MIAO_PROFILES")?,S("has"),&[c.get(this,S("deviceId"))?])?}else{left}});
}
Ok(U)
}
// callback @ 185
fn v_callback_78(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_timer_77=caps[0];
let v_onReport_76=caps[1];


{

let _=c.call(c.global("clearTimeout"),U,&[c.val(v_timer_77)])?;
let _=c.method(c.get(this,S("device"))?,S("removeEventListener"),&[S("inputreport"),c.val(v_onReport_76)])?;
}
Ok(U)
}
// callback @ 189
fn v_callback_79(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_decode_71=caps[0];
let v_cleanup_75=caps[1];
let v_resolve_73=caps[2];
let v_reject_74=caps[3];
let v_event_80=Cell::new(U);
store(&v_event_80,arg(args,0));
{
let v_packet_81=Cell::new(U);
if c.truth(B(!c.eq(c.get(v_event_80.get(),S("reportId"))?,c.load("m_angry_miao_am30",super::m_angry_miao_am30::init,"AM30_BT_REPORT_ID")?))){return Ok(U);}
store(&v_packet_81,c.new_(c.global("Uint8Array"),&[c.get(c.get(v_event_80.get(),S("data"))?,S("buffer"))?,c.get(c.get(v_event_80.get(),S("data"))?,S("byteOffset"))?,c.get(c.get(v_event_80.get(),S("data"))?,S("byteLength"))?])?);
if c.truth(B(!c.eq(c.get(v_packet_81.get(),S("length"))?,c.load("m_angry_miao_am30",super::m_angry_miao_am30::init,"AM30_BT_REPORT_SIZE")?))){return Ok(U);}
{let result=match (||->Result<Flow,V>{{
let v_result_82=Cell::new(U);
store(&v_result_82,c.call(c.val(v_decode_71),U,&[v_packet_81.get()])?);
if c.truth(B(c.eq(v_result_82.get(),Null))){return Ok(Flow::Return(U));}
let _=c.call(c.val(v_cleanup_75),U,&[])?;
let _=c.call(c.val(v_resolve_73),U,&[v_result_82.get()])?;
}Ok(Flow::Next)})(){Err(caught)=>(||->Result<Flow,V>{let v_error_83=Cell::new(U);store(&v_error_83,caught);{

let _=c.call(c.val(v_cleanup_75),U,&[])?;
let _=c.call(c.val(v_reject_74),U,&[v_error_83.get()])?;
}Ok(Flow::Next)})(),other=>other};match result? {Flow::Next=>{},Flow::Return(v)=>{return Ok(v);},Flow::Break=>{unreachable!();},Flow::Continue=>{unreachable!();}}}
}
Ok(U)
}
// callback @ 207
fn v_callback_84(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_cleanup_75=caps[0];
let v_reject_74=caps[1];


{

let _=c.call(c.val(v_cleanup_75),U,&[])?;
let _=c.call(c.val(v_reject_74),U,&[c.new_(c.global("Error"),&[S("The mouse did not answer over Bluetooth. Move it and try again.")])?])?;
}
Ok(U)
}
// callback @ 212
fn v_callback_85(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_cleanup_75=caps[0];
let v_reject_74=caps[1];
let v_error_86=Cell::new(U);
store(&v_error_86,arg(args,0));
{

let _=c.call(c.val(v_cleanup_75),U,&[])?;
let _=c.call(c.val(v_reject_74),U,&[v_error_86.get()])?;
}
Ok(U)
}
// callback @ 184
fn v_callback_72(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_decode_71=caps[0];
let v_request_70=caps[1];
let v_resolve_73=c.slot(U);
let v_reject_74=c.slot(U);
c.assign(v_resolve_73,arg(args,0));
c.assign(v_reject_74,arg(args,1));
{
let v_cleanup_75=c.slot(U);
let v_onReport_76=c.slot(U);
let v_timer_77=c.slot(U);
c.assign(v_cleanup_75,c.func(v_callback_78,false,Some(this),&[v_timer_77,v_onReport_76]));
c.assign(v_onReport_76,c.func(v_callback_79,false,Some(this),&[v_decode_71,v_cleanup_75,v_resolve_73,v_reject_74]));
c.assign(v_timer_77,c.call(c.global("setTimeout"),U,&[c.func(v_callback_84,false,Some(this),&[v_cleanup_75,v_reject_74]),D(2000.0)])?);
let _=c.method(c.get(this,S("device"))?,S("addEventListener"),&[S("inputreport"),c.val(v_onReport_76)])?;
let _=c.method(c.method(c.get(this,S("device"))?,S("sendReport"),&[c.load("m_angry_miao_am30",super::m_angry_miao_am30::init,"AM30_BT_REPORT_ID")?,c.val(v_request_70)])?,S("catch"),&[c.func(v_callback_85,false,Some(this),&[v_cleanup_75,v_reject_74])])?;
}
Ok(U)
}
// AngryMiaoAm30HidClient_requestBluetooth @ 183
fn v_AngryMiaoAm30HidClient_requestBluetooth_69(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_request_70=c.slot(U);
let v_decode_71=c.slot(U);
c.assign(v_request_70,arg(args,0));
c.assign(v_decode_71,arg(args,1));
{

return Ok(c.new_(c.global("Promise"),&[c.func(v_callback_72,false,Some(this),&[v_decode_71,v_request_70])])?);
}
Ok(U)
}
// callback @ 219
fn v_callback_91(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_echoes_90=caps[0];
let v_cmd_89=caps[1];
let v_packet_92=Cell::new(U);
store(&v_packet_92,arg(args,0));
{
let v_reply_93=Cell::new(U);
if c.truth(B(!c.eq(c.get(v_packet_92.get(),D(0.0))?,c.load("m_angry_miao_am30",super::m_angry_miao_am30::init,"AM30_BT_ENVELOPE")?))){return Ok(Null);}
store(&v_reply_93,c.method(v_packet_92.get(),S("slice"),&[D(1.0)])?);
if c.truth({let left=c.val(v_echoes_90);if c.truth(left){B(!c.eq(c.get(v_reply_93.get(),D(0.0))?,c.val(v_cmd_89)))}else{left}}){return Ok(Null);}
return Ok(c.method(this,S("verifyReply"),&[v_reply_93.get(),c.val(v_cmd_89),c.val(v_echoes_90)])?);
}
Ok(U)
}
// AngryMiaoAm30HidClient_exchangeBluetooth @ 218
fn v_AngryMiaoAm30HidClient_exchangeBluetooth_87(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_encoded_88=Cell::new(U);
let v_cmd_89=c.slot(U);
let v_echoes_90=c.slot(U);
store(&v_encoded_88,arg(args,0));
c.assign(v_cmd_89,arg(args,1));
c.assign(v_echoes_90,arg(args,2));
{

return Ok(c.method(this,S("requestBluetooth"),&[c.call(c.load("m_angry_miao_am30",super::m_angry_miao_am30::init,"am30BluetoothPacket")?,U,&[v_encoded_88.get()])?,c.func(v_callback_91,false,Some(this),&[v_echoes_90,v_cmd_89])])?);
}
Ok(U)
}
// callback @ 234
fn v_callback_97(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_packet_98=Cell::new(U);
store(&v_packet_98,arg(args,0));
{

if c.truth(B(c.eq(c.get(v_packet_98.get(),D(0.0))?,c.load("m_angry_miao_am30",super::m_angry_miao_am30::init,"AM30_BT_SLEEPING")?))){return Err(c.new_(c.global("Error"),&[S("The mouse is asleep.")])?);}
if c.truth(B(!c.eq(c.get(v_packet_98.get(),D(0.0))?,c.load("m_angry_miao_am30",super::m_angry_miao_am30::init,"AM30_BT_BATTERY")?))){return Ok(Null);}
if c.truth(B(c.cmp(c.get(v_packet_98.get(),D(1.0))?,D(100.0))>0.0)){return Err(c.new_(c.global("Error"),&[S("The mouse returned an invalid battery percentage.")])?);}
return Ok(c.get(v_packet_98.get(),D(1.0))?);
}
Ok(U)
}
// callback @ 230
fn v_callback_95(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_request_96=Cell::new(U);
let _=c.wait(c.method(this,S("open"),&[])?)?;
store(&v_request_96,c.new_(c.global("Uint8Array"),&[c.load("m_angry_miao_am30",super::m_angry_miao_am30::init,"AM30_BT_REPORT_SIZE")?])?);
let _={let obj=v_request_96.get();let key=D(0.0);c.set(obj,key,c.load("m_angry_miao_am30",super::m_angry_miao_am30::init,"AM30_BT_BATTERY")?)?};
return Ok(c.method(this,S("requestBluetooth"),&[v_request_96.get(),c.func(v_callback_97,false,Some(this),&[])])?);
}
Ok(U)
}
// AngryMiaoAm30HidClient_bluetoothBattery @ 229
fn v_AngryMiaoAm30HidClient_bluetoothBattery_94(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.method(this,S("enqueue"),&[c.func(v_callback_95,true,Some(this),&[])])?);
}
Ok(U)
}
// AngryMiaoAm30HidClient_getDeviceId @ 247
fn v_AngryMiaoAm30HidClient_getDeviceId_99(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_resp_100=Cell::new(U);
store(&v_resp_100,c.wait(c.method(this,S("command"),&[c.list(&[c.get(c.load("m_angry_miao_am30",super::m_angry_miao_am30::init,"AM30_CMD")?,S("GET_DEVICE_ID"))?])])?)?);
return Ok(D(((c.int(D((c.int(D((c.int(D((c.int(c.get(v_resp_100.get(),D(1.0))?)|c.int(D((c.int(c.get(v_resp_100.get(),D(2.0))?)<<(c.int(D(8.0))&31))as f64)))as f64))|c.int(D((c.int(c.get(v_resp_100.get(),D(3.0))?)<<(c.int(D(16.0))&31))as f64)))as f64))|c.int(D((c.int(c.get(v_resp_100.get(),D(4.0))?)<<(c.int(D(24.0))&31))as f64)))as f64))as u32)>>(c.int(D(0.0))&31))as f64));
}
Ok(U)
}
// AngryMiaoAm30HidClient_getFirmwareVersion @ 251
fn v_AngryMiaoAm30HidClient_getFirmwareVersion_101(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_resp_102=Cell::new(U);
store(&v_resp_102,c.wait(c.method(this,S("command"),&[c.list(&[c.get(c.load("m_angry_miao_am30",super::m_angry_miao_am30::init,"AM30_CMD")?,S("GET_FIRMWARE"))?])])?)?);
let _={let obj=this;let key=S("firmwareCode");c.set(obj,key,D((c.int(D((c.int(c.get(v_resp_102.get(),D(2.0))?)<<(c.int(D(8.0))&31))as f64))|c.int(c.get(v_resp_102.get(),D(1.0))?))as f64))?};
return Ok(c.get(this,S("firmwareCode"))?);
}
Ok(U)
}
// AngryMiaoAm30HidClient_getOptionParam0 @ 256
fn v_AngryMiaoAm30HidClient_getOptionParam0_103(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.method(this,S("command"),&[c.list(&[c.get(c.load("m_angry_miao_am30",super::m_angry_miao_am30::init,"AM30_CMD")?,S("GET_OPTIONS"))?])])?);
}
Ok(U)
}
// AngryMiaoAm30HidClient_getReportRate @ 259
fn v_AngryMiaoAm30HidClient_getReportRate_104(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_code_105=Cell::new(U);
let v_hz_106=Cell::new(U);
store(&v_code_105,c.get(c.wait(c.method(this,S("getOptionParam0"),&[])?)?,c.load("m_angry_miao_am30",super::m_angry_miao_am30::init,"AM30_OPT0_REPORT_RATE")?)?);
store(&v_hz_106,c.get(c.load("m_angry_miao_am30",super::m_angry_miao_am30::init,"AM30_RATE_DECODE")?,v_code_105.get())?);
if c.truth(B(c.eq(v_hz_106.get(),U))){return Err(c.new_(c.global("Error"),&[c.concat(&[S("Unknown report-rate code "),v_code_105.get(),S(".")])])?);}
return Ok(v_hz_106.get());
}
Ok(U)
}
// callback @ 268
fn v_callback_112(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_reply_113=Cell::new(U);
store(&v_reply_113,arg(args,0));
{

if c.truth(B(c.cmp(c.get(v_reply_113.get(),D(0.0))?,D(128.0))>=0.0)){return Err(c.new_(c.global("Error"),&[S("The mouse returned a stale command instead of button mappings.")])?);}
return Ok(v_reply_113.get());
}
Ok(U)
}
// callback @ 268
fn v_callback_111(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_profile_108=caps[0];


Ok(c.method(c.method(this,S("command"),&[c.list(&[c.get(c.load("m_angry_miao_am30",super::m_angry_miao_am30::init,"AM30_CMD")?,S("GET_KEYMATRIX"))?,c.val(v_profile_108)]),c.obj(&[(S("echoes"),B(false))])])?,S("then"),&[c.func(v_callback_112,false,Some(this),&[])])?)
}
// callback @ 273
fn v_callback_114(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_read_110=caps[0];


Ok(c.call(c.val(v_read_110),U,&[])?)
}
// AngryMiaoAm30HidClient_getKeyMatrix @ 267
fn v_AngryMiaoAm30HidClient_getKeyMatrix_107(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_profile_108=c.slot(U);
let v_v_109=arg(args,0);c.assign(v_profile_108,if v_v_109.undef(){D(0.0)}else{v_v_109});
{
let v_read_110=c.slot(U);
c.assign(v_read_110,c.func(v_callback_111,false,Some(this),&[v_profile_108]));
return Ok(c.method(c.call(c.val(v_read_110),U,&[])?,S("catch"),&[c.func(v_callback_114,false,Some(this),&[v_read_110])])?);
}
Ok(U)
}
// callback @ 292
fn v_callback_126(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_kept_119=caps[0];
let v_block_118=caps[1];
let v_i_127=Cell::new(U);
store(&v_i_127,arg(args,0));
Ok(B(!c.eq(c.get(c.val(v_kept_119),v_i_127.get())?,c.get(c.val(v_block_118),v_i_127.get())?)))
}
// AngryMiaoAm30HidClient_patchOptions @ 279
fn v_AngryMiaoAm30HidClient_patchOptions_115(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_overrides_116=Cell::new(U);
store(&v_overrides_116,arg(args,0));
{
let v_current_117=Cell::new(U);
let v_block_118=c.slot(U);
let v_kept_119=c.slot(U);
let v_lost_120=Cell::new(U);
let _=c.method(this,S("assertModelVerified"),&[])?;
store(&v_current_117,c.wait(c.method(this,S("getOptionParam0"),&[])?)?);
c.assign(v_block_118,c.new_(c.global("Uint8Array"),&[c.load("m_angry_miao_am30",super::m_angry_miao_am30::init,"AM30_REPORT_SIZE")?])?);
let _=c.method(c.val(v_block_118),S("set"),&[c.method(v_current_117.get(),S("subarray"),&[D(8.0),c.load("m_angry_miao_am30",super::m_angry_miao_am30::init,"AM30_REPORT_SIZE")?])?,D(8.0)])?;
let _={let obj=c.val(v_block_118);let key=D(0.0);c.set(obj,key,c.get(c.load("m_angry_miao_am30",super::m_angry_miao_am30::init,"AM30_CMD")?,S("SET_OPTIONS"))?)?};
{'v_loop_121: for elem in c.items(c.method(c.global("Object"),S("entries"),&[v_overrides_116.get()])?)?{c.step()?;let v_offset_122=Cell::new(U);
let v_value_123=Cell::new(U);let v_v_124=elem;store(&v_offset_122,c.get(v_v_124,D(0.0))?);store(&v_value_123,c.get(v_v_124,D(1.0))?);'v_loop_121_next: {{
let v_i_125=Cell::new(U);
store(&v_i_125,c.call(c.global("Number"),U,&[v_offset_122.get()])?);
let _={let obj=c.val(v_block_118);let key=v_i_125.get();c.set(obj,key,D((c.int({if c.truth(B(c.eq(S(c.typeof_(v_value_123.get())),S("function")))){c.call(v_value_123.get(),U,&[c.get(v_current_117.get(),v_i_125.get())?,v_current_117.get()])?}else{v_value_123.get()}})&c.int(D(255.0)))as f64))?};
}}}}
let _=c.wait(c.method(this,S("sendWrite"),&[c.val(v_block_118)])?)?;
c.assign(v_kept_119,c.wait(c.method(this,S("getOptionParam0"),&[])?)?);
store(&v_lost_120,c.method(c.method(c.method(c.global("Object"),S("keys"),&[v_overrides_116.get()])?,S("map"),&[c.global("Number")])?,S("find"),&[c.func(v_callback_126,false,Some(this),&[v_kept_119,v_block_118])])?);
if c.truth(B(!c.eq(v_lost_120.get(),U))){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("The mouse did not keep the change: options byte "),v_lost_120.get(),S(" reads "),c.get(c.val(v_kept_119),v_lost_120.get())?,S(", not "),c.get(c.val(v_block_118),v_lost_120.get())?,S(".")])])?);
}}
}
Ok(U)
}
// AngryMiaoAm30HidClient_buttonSlots @ 298
fn v_AngryMiaoAm30HidClient_buttonSlots_128(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.get(c.get(this,S("profile"))?,S("buttons"))?);
}
Ok(U)
}
// AngryMiaoAm30HidClient_readProfile @ 302
fn v_AngryMiaoAm30HidClient_readProfile_129(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_active_130=Cell::new(U);
store(&v_active_130,c.get(c.wait(c.method(this,S("command"),&[c.list(&[c.load("m_angry_miao_am30",super::m_angry_miao_am30::init,"AM30_GET_PROFILE")?])])?)?,D(1.0))?);
return Ok({if c.truth(B(c.cmp(v_active_130.get(),c.load("m_angry_miao_am30",super::m_angry_miao_am30::init,"AM30_PROFILE_COUNT")?)<0.0)){v_active_130.get()}else{Null}});
}
Ok(U)
}
// callback @ 308
fn v_callback_133(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_profile_132=caps[0];


Ok(c.method(this,S("switchProfile"),&[c.val(v_profile_132)])?)
}
// AngryMiaoAm30HidClient_setProfile @ 307
fn v_AngryMiaoAm30HidClient_setProfile_131(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_profile_132=c.slot(U);
c.assign(v_profile_132,arg(args,0));
{

return Ok(c.method(this,S("exclusive"),&[c.func(v_callback_133,false,Some(this),&[v_profile_132])])?);
}
Ok(U)
}
// AngryMiaoAm30HidClient_switchProfile @ 310
fn v_AngryMiaoAm30HidClient_switchProfile_134(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_profile_135=Cell::new(U);
store(&v_profile_135,arg(args,0));
{
let v_active_136=Cell::new(U);
if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_profile_135.get()])?));if !c.truth(left){B(c.cmp(v_profile_135.get(),D(1.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_profile_135.get(),c.load("m_angry_miao_am30",super::m_angry_miao_am30::init,"AM30_PROFILE_COUNT")?)>0.0)}else{left}}){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("The Angry Miao Infinity .100 has onboard profiles 1 to "),c.load("m_angry_miao_am30",super::m_angry_miao_am30::init,"AM30_PROFILE_COUNT")?,S(".")])])?);
}}
let _={let obj=this;let key=S("profileConfirmed");c.set(obj,key,B(false))?};
let _=c.wait(c.method(this,S("sendWrite"),&[c.method(c.global("Uint8Array"),S("from"),&[c.list(&[c.load("m_angry_miao_am30",super::m_angry_miao_am30::init,"AM30_SET_PROFILE")?,D(c.num(v_profile_135.get())-c.num(D(1.0))),c.load("m_angry_miao_am30",super::m_angry_miao_am30::init,"AM30_PROFILE_COUNT")?])])?])?)?;
store(&v_active_136,Null);
{let v_attempt_138=Cell::new(U);store(&v_attempt_138,D(0.0));'v_loop_137: while c.truth({let left=B(c.cmp(v_attempt_138.get(),D(3.0))<0.0);if c.truth(left){B(!c.eq(v_active_136.get(),D(c.num(v_profile_135.get())-c.num(D(1.0)))))}else{left}}){c.step()?;'v_loop_137_next: {{

if c.truth(B(c.cmp(v_attempt_138.get(),D(0.0))>0.0)){let _=c.wait(c.call(c.load("m_drivers_angry_miao_am30_hid",super::m_drivers_angry_miao_am30_hid::init,"delay")?,U,&[D(100.0)])?)?;}
{let result=match (||->Result<Flow,V>{{

let _={store(&v_active_136,c.wait(c.method(this,S("readProfile"),&[])?)?)};
}Ok(Flow::Next)})(){Err(caught)=>(||->Result<Flow,V>{{

let _={store(&v_active_136,Null)};
}Ok(Flow::Next)})(),other=>other};match result? {Flow::Next=>{},Flow::Return(v)=>{return Ok(v);},Flow::Break=>{break 'v_loop_137;},Flow::Continue=>{break 'v_loop_137_next;}}}
}}let _={let old=v_attempt_138.get();let new=c.add(old,D(1.0));store(&v_attempt_138,new);old};}}
if c.truth(B(!c.eq(v_active_136.get(),D(c.num(v_profile_135.get())-c.num(D(1.0)))))){{

let _={let obj=this;let key=S("profileConfirmed");c.set(obj,key,B(!c.eq(v_active_136.get(),Null)))?};
if c.truth(B(!c.eq(v_active_136.get(),Null))){let _={let obj=this;let key=S("currentProfile");c.set(obj,key,v_active_136.get())?};}
return Err(c.new_(c.global("Error"),&[{if c.truth(B(c.eq(v_active_136.get(),Null))){c.concat(&[S("The mouse did not confirm the switch to profile "),v_profile_135.get(),S(". Read the status again.")])}else{c.concat(&[S("The mouse stayed on profile "),c.add(v_active_136.get(),D(1.0)),S(".")])}}])?);
}}
let _={let obj=this;let key=S("currentProfile");c.set(obj,key,v_active_136.get())?};
let _={let obj=this;let key=S("profileConfirmed");c.set(obj,key,B(true))?};
let _=c.wait(c.method(this,S("writeBlastMode"),&[B(false)])?)?;
return Ok(v_profile_135.get());
}
Ok(U)
}
// AngryMiaoAm30HidClient_confirmedProfile @ 343
fn v_AngryMiaoAm30HidClient_confirmedProfile_139(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

if c.truth(B(!c.truth(c.get(this,S("profileConfirmed"))?))){{

return Err(c.new_(c.global("Error"),&[S("The active profile is unknown, so button mappings are read-only. Read the status again.")])?);
}}
return Ok(c.get(this,S("currentProfile"))?);
}
Ok(U)
}
// callback @ 350
fn v_callback_141(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_label_142=Cell::new(U);
let v_v_143=arg(args,0);store(&v_label_142,c.get(v_v_143,D(0.0))?);
Ok(v_label_142.get())
}
// AngryMiaoAm30HidClient_getButtonOptions @ 349
fn v_AngryMiaoAm30HidClient_getButtonOptions_140(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.method(c.load("m_angry_miao_am30",super::m_angry_miao_am30::init,"AM30_BUTTON_ACTIONS")?,S("map"),&[c.func(v_callback_141,false,Some(this),&[])])?);
}
Ok(U)
}
// AngryMiaoAm30HidClient_writeButtonMapping @ 353
fn v_AngryMiaoAm30HidClient_writeButtonMapping_144(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_button_145=Cell::new(U);
let v_action_146=Cell::new(U);
store(&v_button_145,arg(args,0));
store(&v_action_146,arg(args,1));
{

return Ok(c.method(this,S("writeButton"),&[c.method(this,S("confirmedProfile"),&[])?,v_button_145.get(),v_action_146.get()])?);
}
Ok(U)
}
// callback @ 357
fn v_callback_154(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_button_149=caps[0];
let v_b_155=Cell::new(U);
store(&v_b_155,arg(args,0));
Ok(B(c.eq(c.get(v_b_155.get(),S("name"))?,c.val(v_button_149))))
}
// AngryMiaoAm30HidClient_writeButton @ 356
fn v_AngryMiaoAm30HidClient_writeButton_147(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_profile_148=Cell::new(U);
let v_button_149=c.slot(U);
let v_action_150=Cell::new(U);
store(&v_profile_148,arg(args,0));
c.assign(v_button_149,arg(args,1));
store(&v_action_150,arg(args,2));
{
let v_target_151=Cell::new(U);
let v_value_152=Cell::new(U);
let v_cmd_153=Cell::new(U);
store(&v_target_151,c.method(c.method(this,S("buttonSlots"),&[])?,S("find"),&[c.func(v_callback_154,false,Some(this),&[v_button_149])])?);
if c.truth(B(!c.truth(v_target_151.get()))){return Err(c.new_(c.global("Error"),&[c.concat(&[S("Unknown button \""),c.val(v_button_149),S("\".")])])?);}
store(&v_value_152,c.call(c.load("m_angry_miao_am30",super::m_angry_miao_am30::init,"am30EncodeButtonAction")?,U,&[{if c.truth(B(c.eq(c.val(v_button_149),S("Left")))){S("Left Click")}else{v_action_150.get()}}])?);
if c.truth(B(!c.truth(v_value_152.get()))){return Err(c.new_(c.global("Error"),&[c.concat(&[S("Unsupported button action \""),v_action_150.get(),S("\".")])])?);}
store(&v_cmd_153,c.new_(c.global("Uint8Array"),&[c.load("m_angry_miao_am30",super::m_angry_miao_am30::init,"AM30_REPORT_SIZE")?])?);
let _=c.method(v_cmd_153.get(),S("set"),&[c.list(&[c.get(c.load("m_angry_miao_am30",super::m_angry_miao_am30::init,"AM30_CMD")?,S("SET_KEYMATRIX"))?,v_profile_148.get(),c.get(v_target_151.get(),S("slot"))?])])?;
let _=c.method(v_cmd_153.get(),S("set"),&[v_value_152.get(),D(8.0)])?;
let _=c.wait(c.method(this,S("sendWrite"),&[v_cmd_153.get()])?)?;
}
Ok(U)
}
// callback @ 371
fn v_callback_158(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_matrix_157=caps[0];
let v_name_159=Cell::new(U);
let v_slot_160=Cell::new(U);
let v_v_161=arg(args,0);store(&v_name_159,c.get(v_v_161,S("name"))?);store(&v_slot_160,c.get(v_v_161,S("slot"))?);
Ok(c.list(&[v_name_159.get(),c.call(c.load("m_angry_miao_am30",super::m_angry_miao_am30::init,"am30DecodeButtonAction")?,U,&[c.method(c.val(v_matrix_157),S("subarray"),&[D(c.num(v_slot_160.get())*c.num(D(4.0))),c.add(D(c.num(v_slot_160.get())*c.num(D(4.0))),D(4.0))])?])?]))
}
// AngryMiaoAm30HidClient_readButtonMappings @ 369
fn v_AngryMiaoAm30HidClient_readButtonMappings_156(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_matrix_157=c.slot(U);
c.assign(v_matrix_157,c.wait(c.method(this,S("getKeyMatrix"),&[c.method(this,S("confirmedProfile"),&[])?])?)?);
return Ok(c.method(c.global("Object"),S("fromEntries"),&[c.method(c.method(this,S("buttonSlots"),&[])?,S("map"),&[c.func(v_callback_158,false,Some(this),&[v_matrix_157])])?])?);
}
Ok(U)
}
// AngryMiaoAm30HidClient_getDpi @ 376
fn v_AngryMiaoAm30HidClient_getDpi_162(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_resp_163=Cell::new(U);
let v_count_164=Cell::new(U);
let v_stages_165=Cell::new(U);
store(&v_resp_163,c.wait(c.method(this,S("command"),&[c.list(&[c.get(c.load("m_angry_miao_am30",super::m_angry_miao_am30::init,"AM30_CMD")?,S("GET_DPI"))?])])?)?);
store(&v_count_164,c.method(c.global("Math"),S("min"),&[c.get(v_resp_163.get(),D(3.0))?,c.load("m_angry_miao_am30",super::m_angry_miao_am30::init,"AM30_MAX_DPI_STAGES")?])?);
if c.truth(B(c.eq(v_count_164.get(),D(0.0)))){return Err(c.new_(c.global("Error"),&[S("The Angry Miao Infinity .100 reported no DPI stages.")])?);}
store(&v_stages_165,c.list(&[]));
{let v_i_167=Cell::new(U);store(&v_i_167,D(0.0));'v_loop_166: while c.truth(B(c.cmp(v_i_167.get(),c.load("m_angry_miao_am30",super::m_angry_miao_am30::init,"AM30_MAX_DPI_STAGES")?)<0.0)){c.step()?;'v_loop_166_next: {{
let v_rgb_168=Cell::new(U);
store(&v_rgb_168,c.add(c.load("m_angry_miao_am30",super::m_angry_miao_am30::init,"AM30_DPI_RGB_OFFSET")?,D(c.num(v_i_167.get())*c.num(D(3.0)))));
let _=c.method(v_stages_165.get(),S("push"),&[c.obj(&[(S("x"),D((c.int(c.get(v_resp_163.get(),c.add(c.load("m_angry_miao_am30",super::m_angry_miao_am30::init,"AM30_DPI_X_OFFSET")?,D(c.num(v_i_167.get())*c.num(D(2.0)))))?)|c.int(D((c.int(c.get(v_resp_163.get(),c.add(c.add(c.load("m_angry_miao_am30",super::m_angry_miao_am30::init,"AM30_DPI_X_OFFSET")?,D(1.0)),D(c.num(v_i_167.get())*c.num(D(2.0)))))?)<<(c.int(D(8.0))&31))as f64)))as f64)),
(S("y"),D((c.int(c.get(v_resp_163.get(),c.add(c.load("m_angry_miao_am30",super::m_angry_miao_am30::init,"AM30_DPI_Y_OFFSET")?,D(c.num(v_i_167.get())*c.num(D(2.0)))))?)|c.int(D((c.int(c.get(v_resp_163.get(),c.add(c.add(c.load("m_angry_miao_am30",super::m_angry_miao_am30::init,"AM30_DPI_Y_OFFSET")?,D(1.0)),D(c.num(v_i_167.get())*c.num(D(2.0)))))?)<<(c.int(D(8.0))&31))as f64)))as f64)),
(S("rgb"),D((c.int(D((c.int(D((c.int(c.get(v_resp_163.get(),v_rgb_168.get())?)<<(c.int(D(16.0))&31))as f64))|c.int(D((c.int(c.get(v_resp_163.get(),c.add(v_rgb_168.get(),D(1.0)))?)<<(c.int(D(8.0))&31))as f64)))as f64))|c.int(c.get(v_resp_163.get(),c.add(v_rgb_168.get(),D(2.0)))?))as f64))])])?;
}}let _={let old=v_i_167.get();let new=c.add(old,D(1.0));store(&v_i_167,new);old};}}
return Ok(c.obj(&[(S("stages"),v_stages_165.get()),
(S("activeIndex"),c.method(c.global("Math"),S("min"),&[c.get(v_resp_163.get(),D(2.0))?,D(c.num(v_count_164.get())-c.num(D(1.0)))])?),
(S("count"),v_count_164.get())]));
}
Ok(U)
}
// callback @ 397
fn v_callback_174(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_cmd_173=caps[0];
let v_stage_175=Cell::new(U);
let v_i_176=Cell::new(U);
store(&v_stage_175,arg(args,0));
store(&v_i_176,arg(args,1));
{

let _=c.method(c.val(v_cmd_173),S("set"),&[c.list(&[D((c.int(c.get(v_stage_175.get(),S("x"))?)&c.int(D(255.0)))as f64),D((c.int(c.get(v_stage_175.get(),S("x"))?)>>(c.int(D(8.0))&31))as f64)]),c.add(c.load("m_angry_miao_am30",super::m_angry_miao_am30::init,"AM30_DPI_X_OFFSET")?,D(c.num(v_i_176.get())*c.num(D(2.0))))])?;
let _=c.method(c.val(v_cmd_173),S("set"),&[c.list(&[D((c.int(c.get(v_stage_175.get(),S("y"))?)&c.int(D(255.0)))as f64),D((c.int(c.get(v_stage_175.get(),S("y"))?)>>(c.int(D(8.0))&31))as f64)]),c.add(c.load("m_angry_miao_am30",super::m_angry_miao_am30::init,"AM30_DPI_Y_OFFSET")?,D(c.num(v_i_176.get())*c.num(D(2.0))))])?;
let _=c.method(c.val(v_cmd_173),S("set"),&[c.list(&[D((c.int(D((c.int(c.get(v_stage_175.get(),S("rgb"))?)>>(c.int(D(16.0))&31))as f64))&c.int(D(255.0)))as f64),D((c.int(D((c.int(c.get(v_stage_175.get(),S("rgb"))?)>>(c.int(D(8.0))&31))as f64))&c.int(D(255.0)))as f64),D((c.int(c.get(v_stage_175.get(),S("rgb"))?)&c.int(D(255.0)))as f64)]),c.add(c.load("m_angry_miao_am30",super::m_angry_miao_am30::init,"AM30_DPI_RGB_OFFSET")?,D(c.num(v_i_176.get())*c.num(D(3.0))))])?;
}
Ok(U)
}
// AngryMiaoAm30HidClient_writeStageTable @ 394
fn v_AngryMiaoAm30HidClient_writeStageTable_169(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_stages_170=Cell::new(U);
let v_active_171=Cell::new(U);
let v_count_172=Cell::new(U);
store(&v_stages_170,arg(args,0));
store(&v_active_171,arg(args,1));
store(&v_count_172,arg(args,2));
{
let v_cmd_173=c.slot(U);
c.assign(v_cmd_173,c.new_(c.global("Uint8Array"),&[c.load("m_angry_miao_am30",super::m_angry_miao_am30::init,"AM30_REPORT_SIZE")?])?);
let _=c.method(c.val(v_cmd_173),S("set"),&[c.list(&[c.get(c.load("m_angry_miao_am30",super::m_angry_miao_am30::init,"AM30_CMD")?,S("SET_DPI"))?,D(0.0),v_active_171.get(),v_count_172.get()])])?;
let _=c.method(v_stages_170.get(),S("forEach"),&[c.func(v_callback_174,false,Some(this),&[v_cmd_173])])?;
let _=c.wait(c.method(this,S("sendWrite"),&[c.val(v_cmd_173)])?)?;
}
Ok(U)
}
// AngryMiaoAm30HidClient_writeDpiStage @ 405
fn v_AngryMiaoAm30HidClient_writeDpiStage_177(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_x_178=Cell::new(U);
let v_y_179=Cell::new(U);
let v_index_180=Cell::new(U);
store(&v_x_178,arg(args,0));
store(&v_y_179,arg(args,1));
store(&v_index_180,arg(args,2));
{
let v_stages_181=Cell::new(U);
let v_activeIndex_182=Cell::new(U);
let v_count_183=Cell::new(U);
let v_target_184=Cell::new(U);
let v_v_185=c.wait(c.method(this,S("getDpi"),&[])?)?;store(&v_stages_181,c.get(v_v_185,S("stages"))?);store(&v_activeIndex_182,c.get(v_v_185,S("activeIndex"))?);store(&v_count_183,c.get(v_v_185,S("count"))?);
store(&v_target_184,{if c.truth({let left=B(c.cmp(v_index_180.get(),D(0.0))>=0.0);if c.truth(left){B(c.cmp(v_index_180.get(),v_count_183.get())<0.0)}else{left}}){v_index_180.get()}else{v_activeIndex_182.get()}});
let _={let obj=v_stages_181.get();let key=v_target_184.get();c.set(obj,key,{let v_obj_186=c.obj(&[]);c.copy(v_obj_186,c.get(v_stages_181.get(),v_target_184.get())?)?;
c.set(v_obj_186,S("x"),v_x_178.get())?;
c.set(v_obj_186,S("y"),v_y_179.get())?;v_obj_186})?};
let _=c.wait(c.method(this,S("writeStageTable"),&[v_stages_181.get(),v_activeIndex_182.get(),v_count_183.get()])?)?;
}
Ok(U)
}
// callback @ 413
fn v_callback_190(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_color_189=caps[0];
let v_index_188=caps[1];


{
let v_match_191=Cell::new(U);
let v_rgb_192=Cell::new(U);
let v_stages_193=Cell::new(U);
let v_activeIndex_194=Cell::new(U);
let v_count_195=Cell::new(U);
let v_target_196=Cell::new(U);
store(&v_match_191,c.method(c.pattern("^#?([0-9a-f]{6})$","i"),S("exec"),&[c.val(v_color_189)])?);
if c.truth(B(!c.truth(v_match_191.get()))){return Err(c.new_(c.global("Error"),&[c.concat(&[S("Invalid DPI stage colour \""),c.val(v_color_189),S("\".")])])?);}
store(&v_rgb_192,c.call(c.global("parseInt"),U,&[c.get(v_match_191.get(),D(1.0))?,D(16.0)])?);
let v_v_197=c.wait(c.method(this,S("getDpi"),&[])?)?;store(&v_stages_193,c.get(v_v_197,S("stages"))?);store(&v_activeIndex_194,c.get(v_v_197,S("activeIndex"))?);store(&v_count_195,c.get(v_v_197,S("count"))?);
store(&v_target_196,{if c.truth({let left=B(c.cmp(c.val(v_index_188),D(0.0))>=0.0);if c.truth(left){B(c.cmp(c.val(v_index_188),v_count_195.get())<0.0)}else{left}}){c.val(v_index_188)}else{v_activeIndex_194.get()}});
let _={let obj=v_stages_193.get();let key=v_target_196.get();c.set(obj,key,{let v_obj_198=c.obj(&[]);c.copy(v_obj_198,c.get(v_stages_193.get(),v_target_196.get())?)?;
c.set(v_obj_198,S("rgb"),v_rgb_192.get())?;v_obj_198})?};
let _=c.wait(c.method(this,S("writeStageTable"),&[v_stages_193.get(),v_activeIndex_194.get(),v_count_195.get()])?)?;
return Ok(c.concat(&[S("#"),c.method(c.get(v_match_191.get(),D(1.0))?,S("toLowerCase"),&[])?,S("")]));
}
Ok(U)
}
// AngryMiaoAm30HidClient_setDpiStageColor @ 412
fn v_AngryMiaoAm30HidClient_setDpiStageColor_187(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_index_188=c.slot(U);
let v_color_189=c.slot(U);
c.assign(v_index_188,arg(args,0));
c.assign(v_color_189,arg(args,1));
{

return Ok(c.method(this,S("exclusive"),&[c.func(v_callback_190,true,Some(this),&[v_color_189,v_index_188])])?);
}
Ok(U)
}
// AngryMiaoAm30HidClient_writeActiveDpiStage @ 425
fn v_AngryMiaoAm30HidClient_writeActiveDpiStage_199(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_index_200=Cell::new(U);
store(&v_index_200,arg(args,0));
{
let v_stages_201=Cell::new(U);
let v_count_202=Cell::new(U);
let v_target_203=Cell::new(U);
let v_v_204=c.wait(c.method(this,S("getDpi"),&[])?)?;store(&v_stages_201,c.get(v_v_204,S("stages"))?);store(&v_count_202,c.get(v_v_204,S("count"))?);
store(&v_target_203,c.method(c.global("Math"),S("max"),&[D(0.0),c.method(c.global("Math"),S("min"),&[v_index_200.get(),D(c.num(v_count_202.get())-c.num(D(1.0)))])?])?);
let _=c.wait(c.method(this,S("writeStageTable"),&[v_stages_201.get(),v_target_203.get(),v_count_202.get()])?)?;
return Ok(v_target_203.get());
}
Ok(U)
}
// callback @ 435
fn v_callback_211(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_stage_212=Cell::new(U);
store(&v_stage_212,arg(args,0));
Ok({if c.truth(B(c.eq(c.get(v_stage_212.get(),S("x"))?,D(0.0)))){c.obj(&[(S("x"),D(800.0)),
(S("y"),D(800.0)),
(S("rgb"),D(16711680.0))])}else{v_stage_212.get()}})
}
// AngryMiaoAm30HidClient_writeDpiStageCount @ 432
fn v_AngryMiaoAm30HidClient_writeDpiStageCount_205(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_count_206=Cell::new(U);
store(&v_count_206,arg(args,0));
{
let v_stages_207=Cell::new(U);
let v_activeIndex_208=Cell::new(U);
let v_filled_209=Cell::new(U);
let v_v_210=c.wait(c.method(this,S("getDpi"),&[])?)?;store(&v_stages_207,c.get(v_v_210,S("stages"))?);store(&v_activeIndex_208,c.get(v_v_210,S("activeIndex"))?);
store(&v_filled_209,c.method(v_stages_207.get(),S("map"),&[c.func(v_callback_211,false,Some(this),&[])])?);
let _=c.wait(c.method(this,S("writeStageTable"),&[v_filled_209.get(),c.method(c.global("Math"),S("min"),&[v_activeIndex_208.get(),D(c.num(v_count_206.get())-c.num(D(1.0)))])?,v_count_206.get()])?)?;
return Ok(v_count_206.get());
}
Ok(U)
}
// callback @ 445
fn v_callback_220(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_reportRateHz_216=caps[0];
let v_debounceGear_217=caps[1];
let v_block_221=Cell::new(U);
store(&v_block_221,arg(args,0));
{
let v_currentRate_222=Cell::new(U);
store(&v_currentRate_222,c.get(c.load("m_angry_miao_am30",super::m_angry_miao_am30::init,"AM30_RATE_DECODE")?,c.get(v_block_221.get(),c.load("m_angry_miao_am30",super::m_angry_miao_am30::init,"AM30_OPT0_REPORT_RATE")?)?)?);
return Ok(c.call(c.load("m_angry_miao_am30",super::m_angry_miao_am30::init,"am30DebounceRaw")?,U,&[{let left=c.val(v_reportRateHz_216);if left.nil(){v_currentRate_222.get()}else{left}},{let left=c.val(v_debounceGear_217);if left.nil(){c.call(c.load("m_angry_miao_am30",super::m_angry_miao_am30::init,"am30DebounceGear")?,U,&[v_currentRate_222.get(),c.get(v_block_221.get(),c.load("m_angry_miao_am30",super::m_angry_miao_am30::init,"AM30_OPT0_DEBOUNCE")?)?])?}else{left}}])?);
}
Ok(U)
}
// callback @ 451
fn v_callback_223(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_raw_219=caps[0];
let v___224=Cell::new(U);
let v_block_225=Cell::new(U);
store(&v___224,arg(args,0));
store(&v_block_225,arg(args,1));
Ok(c.get(c.call(c.val(v_raw_219),U,&[v_block_225.get()])?,S("usb"))?)
}
// callback @ 452
fn v_callback_226(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_raw_219=caps[0];
let v___227=Cell::new(U);
let v_block_228=Cell::new(U);
store(&v___227,arg(args,0));
store(&v_block_228,arg(args,1));
Ok(c.get(c.call(c.val(v_raw_219),U,&[v_block_228.get()])?,S("rf"))?)
}
// callback @ 453
fn v_callback_229(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_raw_219=caps[0];
let v___230=Cell::new(U);
let v_block_231=Cell::new(U);
store(&v___230,arg(args,0));
store(&v_block_231,arg(args,1));
Ok(c.get(c.call(c.val(v_raw_219),U,&[v_block_231.get()])?,S("bt"))?)
}
// callback @ 461
fn v_callback_233(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_on_232=caps[0];
let v_current_234=Cell::new(U);
store(&v_current_234,arg(args,0));
Ok({if c.truth(c.val(v_on_232)){D((c.int(v_current_234.get())|c.int(c.load("m_angry_miao_am30",super::m_angry_miao_am30::init,"AM30_OPT0_FLAG_RIPPLE")?))as f64)}else{D((c.int(v_current_234.get())&c.int(D((!c.int(c.load("m_angry_miao_am30",super::m_angry_miao_am30::init,"AM30_OPT0_FLAG_RIPPLE")?))as f64)))as f64)}})
}
// AngryMiaoAm30HidClient_applySettings @ 440
fn v_AngryMiaoAm30HidClient_applySettings_213(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_change_214=Cell::new(U);
store(&v_change_214,arg(args,0));
{
let v_overrides_215=Cell::new(U);
let v_reportRateHz_216=c.slot(U);
let v_debounceGear_217=c.slot(U);
store(&v_overrides_215,c.obj(&[]));
let v_v_218=v_change_214.get();c.assign(v_reportRateHz_216,c.get(v_v_218,S("reportRateHz"))?);c.assign(v_debounceGear_217,c.get(v_v_218,S("debounceGear"))?);
if c.truth({let left=B(!c.eq(c.val(v_reportRateHz_216),U));if !c.truth(left){B(!c.eq(c.val(v_debounceGear_217),U))}else{left}}){{
let v_raw_219=c.slot(U);
c.assign(v_raw_219,c.func(v_callback_220,false,Some(this),&[v_reportRateHz_216,v_debounceGear_217]));
if c.truth(B(!c.eq(c.val(v_reportRateHz_216),U))){let _={let obj=v_overrides_215.get();let key=c.load("m_angry_miao_am30",super::m_angry_miao_am30::init,"AM30_OPT0_REPORT_RATE")?;c.set(obj,key,c.get(c.load("m_angry_miao_am30",super::m_angry_miao_am30::init,"AM30_RATE_ENCODE")?,c.val(v_reportRateHz_216))?)?};}
let _={let obj=v_overrides_215.get();let key=c.load("m_angry_miao_am30",super::m_angry_miao_am30::init,"AM30_OPT0_DEBOUNCE")?;c.set(obj,key,c.func(v_callback_223,false,Some(this),&[v_raw_219]))?};
let _={let obj=v_overrides_215.get();let key=c.load("m_angry_miao_am30",super::m_angry_miao_am30::init,"AM30_OPT0_DEBOUNCE_24G")?;c.set(obj,key,c.func(v_callback_226,false,Some(this),&[v_raw_219]))?};
let _={let obj=v_overrides_215.get();let key=c.load("m_angry_miao_am30",super::m_angry_miao_am30::init,"AM30_OPT0_DEBOUNCE_BT")?;c.set(obj,key,c.func(v_callback_229,false,Some(this),&[v_raw_219]))?};
}}
if c.truth(B(!c.eq(c.get(v_change_214.get(),S("liftOff"))?,U))){let _={let obj=v_overrides_215.get();let key=c.load("m_angry_miao_am30",super::m_angry_miao_am30::init,"AM30_OPT0_LIFT_OFF")?;c.set(obj,key,c.method(c.load("m_angry_miao_am30",super::m_angry_miao_am30::init,"AM30_LIFT_OFF_LEVELS")?,S("indexOf"),&[c.get(v_change_214.get(),S("liftOff"))?])?)?};}
if c.truth(B(!c.eq(c.get(v_change_214.get(),S("angleSnapping"))?,U))){let _={let obj=v_overrides_215.get();let key=c.load("m_angry_miao_am30",super::m_angry_miao_am30::init,"AM30_OPT0_ANGLE_SNAP")?;c.set(obj,key,{if c.truth(c.get(v_change_214.get(),S("angleSnapping"))?){D(1.0)}else{D(0.0)}})?};}
if c.truth(B(!c.eq(c.get(v_change_214.get(),S("rippleControl"))?,U))){{
let v_on_232=c.slot(U);
c.assign(v_on_232,c.get(v_change_214.get(),S("rippleControl"))?);
let _={let obj=v_overrides_215.get();let key=c.load("m_angry_miao_am30",super::m_angry_miao_am30::init,"AM30_OPT0_FLAGS")?;c.set(obj,key,c.func(v_callback_233,false,Some(this),&[v_on_232]))?};
}}
if c.truth(B(!c.eq(c.get(v_change_214.get(),S("motionSync"))?,U))){let _={let obj=v_overrides_215.get();let key=c.load("m_angry_miao_am30",super::m_angry_miao_am30::init,"AM30_OPT0_MOTION_SYNC")?;c.set(obj,key,{if c.truth(c.get(v_change_214.get(),S("motionSync"))?){D(1.0)}else{D(0.0)}})?};}
if c.truth(B(!c.eq(c.get(v_change_214.get(),S("sleepSeconds"))?,U))){{
let v_raw_235=Cell::new(U);
store(&v_raw_235,{if c.truth(B(c.eq(c.get(v_change_214.get(),S("sleepSeconds"))?,D(0.0)))){c.load("m_angry_miao_am30",super::m_angry_miao_am30::init,"AM30_SLEEP_NEVER")?}else{c.get(v_change_214.get(),S("sleepSeconds"))?}});
let _={let obj=v_overrides_215.get();let key=c.get(this,S("sleepOffset"))?;c.set(obj,key,D((c.int(v_raw_235.get())&c.int(D(255.0)))as f64))?};
let _={let obj=v_overrides_215.get();let key=c.add(c.get(this,S("sleepOffset"))?,D(1.0));c.set(obj,key,D((c.int(D((c.int(v_raw_235.get())>>(c.int(D(8.0))&31))as f64))&c.int(D(255.0)))as f64))?};
}}
let _=c.wait(c.method(this,S("patchOptions"),&[v_overrides_215.get()])?)?;
}
Ok(U)
}
// AngryMiaoAm30HidClient_sleepOffset @ 473
fn v_AngryMiaoAm30HidClient_sleepOffset_236(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok({if c.truth(B(c.eq(c.get(this,S("transport"))?,S("bluetooth")))){c.load("m_angry_miao_am30",super::m_angry_miao_am30::init,"AM30_OPT0_SLEEP_BT")?}else{c.load("m_angry_miao_am30",super::m_angry_miao_am30::init,"AM30_OPT0_SLEEP_24G")?}});
}
Ok(U)
}
// AngryMiaoAm30HidClient_writeBlastMode @ 476
fn v_AngryMiaoAm30HidClient_writeBlastMode_237(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_enabled_238=Cell::new(U);
store(&v_enabled_238,arg(args,0));
{

let _=c.wait(c.method(this,S("sendWrite"),&[c.method(c.global("Uint8Array"),S("from"),&[c.list(&[c.load("m_angry_miao_am30",super::m_angry_miao_am30::init,"AM30_SET_BLAST_MODE")?,{if c.truth(v_enabled_238.get()){D(1.0)}else{D(0.0)}}])])?])?)?;
let _={let obj=this;let key=S("blastMode");c.set(obj,key,v_enabled_238.get())?};
return Ok(v_enabled_238.get());
}
Ok(U)
}
// callback @ 487
fn v_callback_242(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_b_243=Cell::new(U);
store(&v_b_243,arg(args,0));
Ok(c.method(c.method(v_b_243.get(),S("toString"),&[D(16.0)])?,S("padStart"),&[D(2.0),S("0")])?)
}
// AngryMiaoAm30HidClient_mouseLight @ 481
fn v_AngryMiaoAm30HidClient_mouseLight_239(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_opt0_240=Cell::new(U);
store(&v_opt0_240,arg(args,0));
{
let v_rgb_241=Cell::new(U);
store(&v_rgb_241,c.method(v_opt0_240.get(),S("subarray"),&[c.load("m_angry_miao_am30",super::m_angry_miao_am30::init,"AM30_OPT0_LIGHT_COLOR")?,c.add(c.load("m_angry_miao_am30",super::m_angry_miao_am30::init,"AM30_OPT0_LIGHT_COLOR")?,D(3.0))])?);
return Ok(c.obj(&[(S("zone"),S("Mouse")),
(S("modes"),c.list(&[S("Off"),S("Static")])),
(S("mode"),{if c.truth(c.get(v_opt0_240.get(),c.load("m_angry_miao_am30",super::m_angry_miao_am30::init,"AM30_OPT0_LIGHT")?)?){S("Static")}else{S("Off")}}),
(S("color"),c.concat(&[S("#"),c.method(c.method(c.global("Array"),S("from"),&[v_rgb_241.get(),c.func(v_callback_242,false,Some(this),&[])])?,S("join"),&[S("")])?,S("")])),
(S("color2"),Null),
(S("colorModes"),c.list(&[S("Static")])),
(S("dualColorModes"),c.list(&[])),
(S("reactiveModes"),c.list(&[])),
(S("speeds"),c.list(&[])),
(S("speed"),Null)]));
}
Ok(U)
}
// callback @ 498
fn v_callback_246(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_lighting_245=caps[0];


Ok(c.method(this,S("writeLighting"),&[c.val(v_lighting_245)])?)
}
// AngryMiaoAm30HidClient_setLighting @ 497
fn v_AngryMiaoAm30HidClient_setLighting_244(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_lighting_245=c.slot(U);
c.assign(v_lighting_245,arg(args,0));
{

return Ok(c.method(this,S("exclusive"),&[c.func(v_callback_246,false,Some(this),&[v_lighting_245])])?);
}
Ok(U)
}
// callback @ 512
fn v_callback_252(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_overrides_249=caps[0];
let v_byte_253=Cell::new(U);
let v_i_254=Cell::new(U);
store(&v_byte_253,arg(args,0));
store(&v_i_254,arg(args,1));
{

let _={let obj=c.val(v_overrides_249);let key=c.add(c.load("m_angry_miao_am30",super::m_angry_miao_am30::init,"AM30_OPT0_LIGHT_COLOR")?,v_i_254.get());c.set(obj,key,v_byte_253.get())?};
let _={let obj=c.val(v_overrides_249);let key=c.add(c.load("m_angry_miao_am30",super::m_angry_miao_am30::init,"AM30_OPT0_LIGHT_COLOR_2")?,v_i_254.get());c.set(obj,key,v_byte_253.get())?};
}
Ok(U)
}
// AngryMiaoAm30HidClient_writeLighting @ 500
fn v_AngryMiaoAm30HidClient_writeLighting_247(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_lighting_248=Cell::new(U);
store(&v_lighting_248,arg(args,0));
{
let v_overrides_249=c.slot(U);
if c.truth(B(c.eq(c.get(v_lighting_248.get(),S("zone"))?,S("Receiver")))){return Ok(c.method(this,S("setReceiverLight"),&[v_lighting_248.get()])?);}
if c.truth({let left=B(!c.eq(c.get(v_lighting_248.get(),S("mode"))?,S("Off")));if c.truth(left){B(!c.eq(c.get(v_lighting_248.get(),S("mode"))?,S("Static")))}else{left}}){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("Unsupported lighting mode: "),c.get(v_lighting_248.get(),S("mode"))?,S(".")])])?);
}}
c.assign(v_overrides_249,c.obj(&[(c.load("m_angry_miao_am30",super::m_angry_miao_am30::init,"AM30_OPT0_LIGHT")?,{if c.truth(B(c.eq(c.get(v_lighting_248.get(),S("mode"))?,S("Static")))){D(1.0)}else{D(0.0)}})]));
if c.truth({let left=B(c.eq(c.get(v_lighting_248.get(),S("mode"))?,S("Static")));if c.truth(left){c.get(v_lighting_248.get(),S("color"))?}else{left}}){{
let v_match_250=Cell::new(U);
let v_value_251=Cell::new(U);
store(&v_match_250,c.method(c.pattern("^#?([0-9a-f]{6})$","i"),S("exec"),&[c.get(v_lighting_248.get(),S("color"))?])?);
if c.truth(B(!c.truth(v_match_250.get()))){return Err(c.new_(c.global("Error"),&[c.concat(&[S("Invalid lighting colour: "),c.get(v_lighting_248.get(),S("color"))?,S(".")])])?);}
store(&v_value_251,c.call(c.global("parseInt"),U,&[c.get(v_match_250.get(),D(1.0))?,D(16.0)])?);
let _=c.method(c.list(&[D((c.int(D((c.int(v_value_251.get())>>(c.int(D(16.0))&31))as f64))&c.int(D(255.0)))as f64),D((c.int(D((c.int(v_value_251.get())>>(c.int(D(8.0))&31))as f64))&c.int(D(255.0)))as f64),D((c.int(v_value_251.get())&c.int(D(255.0)))as f64)]),S("forEach"),&[c.func(v_callback_252,false,Some(this),&[v_overrides_249])])?;
}}
let _=c.wait(c.method(this,S("patchOptions"),&[c.val(v_overrides_249)])?)?;
return Ok(c.method(this,S("mouseLight"),&[c.wait(c.method(this,S("getOptionParam0"),&[])?)?])?);
}
Ok(U)
}
// callback @ 522
fn v_callback_260(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_packet_256=caps[0];
let v_expectReply_257=caps[1];
let v_echoes_258=caps[2];


{

let _=c.wait(c.method(this,S("open"),&[])?)?;
let _=c.wait(c.method(this,S("rawSend"),&[c.val(v_packet_256)])?)?;
let _=c.wait(c.call(c.load("m_drivers_angry_miao_am30_hid",super::m_drivers_angry_miao_am30_hid::init,"delay")?,U,&[D(10.0)])?)?;
return Ok({if c.truth(c.val(v_expectReply_257)){c.method(this,S("verifyReply"),&[c.wait(c.method(this,S("rawRead"),&[])?)?,c.get(c.val(v_packet_256),D(0.0))?,c.val(v_echoes_258)])?}else{Null}});
}
Ok(U)
}
// AngryMiaoAm30HidClient_receiverCommand @ 521
fn v_AngryMiaoAm30HidClient_receiverCommand_255(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_packet_256=c.slot(U);
let v_expectReply_257=c.slot(U);
let v_echoes_258=c.slot(U);
c.assign(v_packet_256,arg(args,0));
c.assign(v_expectReply_257,arg(args,1));
let v_v_259=arg(args,2);c.assign(v_echoes_258,if v_v_259.undef(){B(true)}else{v_v_259});
{

return Ok(c.method(this,S("enqueue"),&[c.func(v_callback_260,true,Some(this),&[v_packet_256,v_expectReply_257,v_echoes_258])])?);
}
Ok(U)
}
// callback @ 531
fn v_callback_262(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

let _=c.wait(c.method(this,S("open"),&[])?)?;
let _=c.wait(c.method(this,S("rawSend"),&[c.list(&[c.get(c.load("m_angry_miao_am30",super::m_angry_miao_am30::init,"AM30_RELAY")?,S("GET_STATUS"))?])])?)?;
let _=c.wait(c.call(c.load("m_drivers_angry_miao_am30_hid",super::m_drivers_angry_miao_am30_hid::init,"delay")?,U,&[D(10.0)])?)?;
return Ok(c.method(this,S("rawRead"),&[])?);
}
Ok(U)
}
// AngryMiaoAm30HidClient_readReceiverStatus @ 530
fn v_AngryMiaoAm30HidClient_readReceiverStatus_261(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.method(this,S("enqueue"),&[c.func(v_callback_262,true,Some(this),&[])])?);
}
Ok(U)
}
// callback @ 541
fn v_callback_266(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_command_267=Cell::new(U);
let v_echoes_268=Cell::new(U);
store(&v_command_267,arg(args,0));
let v_v_269=arg(args,1);store(&v_echoes_268,if v_v_269.undef(){B(true)}else{v_v_269});
{

{let result=match (||->Result<Flow,V>{{

return Ok(Flow::Return(c.wait(c.method(this,S("receiverCommand"),&[c.call(c.load("m_angry_miao_am30",super::m_angry_miao_am30::init,"am30EncodeCommand")?,U,&[c.list(&[v_command_267.get()])])?,B(true),v_echoes_268.get()])?)?));
}Ok(Flow::Next)})(){Err(caught)=>(||->Result<Flow,V>{{

return Ok(Flow::Return(Null));
}Ok(Flow::Next)})(),other=>other};match result? {Flow::Next=>{},Flow::Return(v)=>{return Ok(v);},Flow::Break=>{unreachable!();},Flow::Continue=>{unreachable!();}}}
}
Ok(U)
}
// AngryMiaoAm30HidClient_readReceiverFirmware @ 539
fn v_AngryMiaoAm30HidClient_readReceiverFirmware_263(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_known_264=Cell::new(U);
let v_read_265=Cell::new(U);
store(&v_known_264,c.get(this,S("receiverFirmware"))?);
store(&v_read_265,c.func(v_callback_266,true,Some(this),&[]));
if c.truth(B(!c.truth(c.get(v_known_264.get(),S("usb"))?))){{

let _={let obj=v_known_264.get();let key=S("usb");c.set(obj,key,{let left=c.wait(c.call(v_read_265.get(),U,&[c.load("m_angry_miao_am30",super::m_angry_miao_am30::init,"AM30_RECEIVER_GET_USB_VERSION")?])?)?;if left.nil(){c.get(v_known_264.get(),S("usb"))?}else{left}})?};
if c.truth(B(!c.truth(c.get(v_known_264.get(),S("rf"))?))){let _=c.wait(c.call(c.load("m_drivers_angry_miao_am30_hid",super::m_drivers_angry_miao_am30_hid::init,"delay")?,U,&[D(500.0)])?)?;}
}}
if c.truth(B(!c.truth(c.get(v_known_264.get(),S("rf"))?))){let _={let obj=v_known_264.get();let key=S("rf");c.set(obj,key,{let left=c.wait(c.call(v_read_265.get(),U,&[c.load("m_angry_miao_am30",super::m_angry_miao_am30::init,"AM30_RECEIVER_GET_RF_VERSION")?,B(false)])?)?;if left.nil(){c.get(v_known_264.get(),S("rf"))?}else{left}})?};}
if c.truth(B(!c.truth(c.get(v_known_264.get(),S("led"))?))){let _={let obj=v_known_264.get();let key=S("led");c.set(obj,key,{let left=c.wait(c.call(v_read_265.get(),U,&[c.load("m_angry_miao_am30",super::m_angry_miao_am30::init,"AM30_RECEIVER_GET_LED_VERSION")?])?)?;if left.nil(){c.get(v_known_264.get(),S("led"))?}else{left}})?};}
return Ok(c.call(c.load("m_angry_miao_am30",super::m_angry_miao_am30::init,"am30ReceiverFirmwareLabels")?,U,&[c.get(v_known_264.get(),S("usb"))?,c.get(v_known_264.get(),S("rf"))?,c.get(v_known_264.get(),S("led"))?])?);
}
Ok(U)
}
// AngryMiaoAm30HidClient_receiverOnlyStatus @ 562
fn v_AngryMiaoAm30HidClient_receiverOnlyStatus_270(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_receiverStatus_271=Cell::new(U);
store(&v_receiverStatus_271,arg(args,0));
{
let v_receiverLight_272=Cell::new(U);
let v_firmware_273=Cell::new(U);
let v_spareBattery_274=Cell::new(U);
let v_brand_275=Cell::new(U);
let v_name_276=Cell::new(U);
store(&v_receiverLight_272,U);
{let result=match (||->Result<Flow,V>{{

let _={store(&v_receiverLight_272,c.wait(c.method(this,S("readReceiverLight"),&[])?)?)};
}Ok(Flow::Next)})(){Err(caught)=>(||->Result<Flow,V>{{


}Ok(Flow::Next)})(),other=>other};match result? {Flow::Next=>{},Flow::Return(v)=>{return Ok(v);},Flow::Break=>{unreachable!();},Flow::Continue=>{unreachable!();}}}
store(&v_firmware_273,c.wait(c.method(this,S("readReceiverFirmware"),&[])?)?);
store(&v_spareBattery_274,c.call(c.load("m_angry_miao_am30",super::m_angry_miao_am30::init,"am30DecodeSpareBattery")?,U,&[v_receiverStatus_271.get()])?);
let v_v_277=c.load("m_angry_miao_am30",super::m_angry_miao_am30::init,"ANGRY_MIAO_INFINITY_PROFILE")?;store(&v_brand_275,c.get(v_v_277,S("brand"))?);
store(&v_name_276,c.concat(&[S(""),v_brand_275.get(),S(" Receiver")]));
return Ok({let v_obj_278=c.obj(&[]);c.set(v_obj_278,S("brand"),v_brand_275.get())?;
c.set(v_obj_278,S("name"),v_name_276.get())?;
c.set(v_obj_278,S("ui"),c.obj(&[(S("family"),S("angry-miao")),
(S("settingsReady"),B(false)),
(S("receiverOnly"),B(true)),
(S("defaultDisplayName"),v_name_276.get()),
(S("hideAdvancedLighting"),B(true)),
(S("separateLightingZones"),B(true)),
(S("statusNote"),S("The receiver is connected, but the mouse is not answering. Wake it, or switch it to 2.4 GHz."))]))?;
c.set(v_obj_278,S("batteryPercent"),Null)?;
c.set(v_obj_278,S("batteryState"),S("Unknown"))?;
c.set(v_obj_278,S("dpi"),D(0.0))?;
c.set(v_obj_278,S("pollingRateHz"),D(0.0))?;
c.set(v_obj_278,S("activeProfile"),Null)?;
c.set(v_obj_278,S("liftOffDistance"),Null)?;
c.set(v_obj_278,S("connectionType"),S("Wireless"))?;
c.set(v_obj_278,S("connectionDetail"),S("2.4 GHz"))?;
c.set(v_obj_278,S("firmware"),v_firmware_273.get())?;
c.copy(v_obj_278,{if c.truth(v_spareBattery_274.get()){c.obj(&[(S("spareBattery"),v_spareBattery_274.get())])}else{c.obj(&[])}})?;
c.copy(v_obj_278,{if c.truth(v_receiverLight_272.get()){c.obj(&[(S("lightingZones"),c.list(&[v_receiverLight_272.get()]))])}else{c.obj(&[])}})?;v_obj_278});
}
Ok(U)
}
// callback @ 609
fn v_callback_284(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_mode_285=Cell::new(U);
store(&v_mode_285,arg(args,0));
Ok(B(!c.eq(v_mode_285.get(),S("Neon"))))
}
// callback @ 611
fn v_callback_286(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_mode_287=Cell::new(U);
store(&v_mode_287,arg(args,0));
Ok(B(!c.eq(v_mode_287.get(),S("Static"))))
}
// AngryMiaoAm30HidClient_readReceiverLight @ 598
fn v_AngryMiaoAm30HidClient_readReceiverLight_279(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_light_280=Cell::new(U);
let v_power_281=Cell::new(U);
let v_decoded_282=Cell::new(U);
store(&v_light_280,c.wait(c.method(this,S("receiverCommand"),&[c.call(c.load("m_angry_miao_am30",super::m_angry_miao_am30::init,"am30EncodeCommand")?,U,&[c.list(&[c.load("m_angry_miao_am30",super::m_angry_miao_am30::init,"AM30_RECEIVER_GET_LIGHT")?])])?,B(true)])?)?);
store(&v_power_281,c.wait(c.method(this,S("receiverCommand"),&[c.call(c.load("m_angry_miao_am30",super::m_angry_miao_am30::init,"am30EncodeCommand")?,U,&[c.list(&[c.load("m_angry_miao_am30",super::m_angry_miao_am30::init,"AM30_RECEIVER_GET_LIGHT_SWITCH")?])])?,B(true)])?)?);
store(&v_decoded_282,c.call(c.load("m_angry_miao_am30",super::m_angry_miao_am30::init,"am30DecodeReceiverLight")?,U,&[v_light_280.get(),v_power_281.get()])?);
return Ok(c.obj(&[(S("zone"),S("Receiver")),
(S("modes"),c.list(&{let mut v_v_283=Vec::new();v_v_283.push(S("Off"));v_v_283.extend(c.items(c.load("m_drivers_angry_miao_am30_hid",super::m_drivers_angry_miao_am30_hid::init,"RECEIVER_EFFECTS")?)?);v_v_283})),
(S("mode"),{if c.truth(c.get(v_decoded_282.get(),S("enabled"))?){c.get(c.load("m_drivers_angry_miao_am30_hid",super::m_drivers_angry_miao_am30_hid::init,"RECEIVER_EFFECTS")?,D(c.num(c.get(v_decoded_282.get(),S("effect"))?)-c.num(D(1.0))))?}else{S("Off")}}),
(S("color"),c.get(v_decoded_282.get(),S("color"))?),
(S("color2"),Null),
(S("colorModes"),c.method(c.load("m_drivers_angry_miao_am30_hid",super::m_drivers_angry_miao_am30_hid::init,"RECEIVER_EFFECTS")?,S("filter"),&[c.func(v_callback_284,false,Some(this),&[])])?),
(S("dualColorModes"),c.list(&[])),
(S("reactiveModes"),c.method(c.load("m_drivers_angry_miao_am30_hid",super::m_drivers_angry_miao_am30_hid::init,"RECEIVER_EFFECTS")?,S("filter"),&[c.func(v_callback_286,false,Some(this),&[])])?),
(S("speeds"),c.list(&{let mut v_v_288=Vec::new();v_v_288.extend(c.items(c.load("m_angry_miao_am30",super::m_angry_miao_am30::init,"AM30_RECEIVER_SPEEDS")?)?);v_v_288})),
(S("speed"),c.get(v_decoded_282.get(),S("speed"))?),
(S("brightness"),c.get(v_decoded_282.get(),S("brightness"))?),
(S("brightnessLevels"),c.list(&{let mut v_v_289=Vec::new();v_v_289.extend(c.items(c.load("m_angry_miao_am30",super::m_angry_miao_am30::init,"AM30_RECEIVER_BRIGHTNESS")?)?);v_v_289}))]));
}
Ok(U)
}
// AngryMiaoAm30HidClient_setReceiverLight @ 618
fn v_AngryMiaoAm30HidClient_setReceiverLight_290(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_lighting_291=Cell::new(U);
store(&v_lighting_291,arg(args,0));
{

if c.truth(B(!c.eq(c.get(this,S("transport"))?,S("dongle")))){return Err(c.new_(c.global("Error"),&[S("The receiver light needs the 2.4 GHz receiver.")])?);}
if c.truth(B(!c.eq(c.get(v_lighting_291.get(),S("mode"))?,S("Off")))){{
let v_effect_292=Cell::new(U);
store(&v_effect_292,{if c.truth(c.get(v_lighting_291.get(),S("mode"))?){c.add(c.method(c.load("m_drivers_angry_miao_am30_hid",super::m_drivers_angry_miao_am30_hid::init,"RECEIVER_EFFECTS")?,S("indexOf"),&[c.get(v_lighting_291.get(),S("mode"))?])?,D(1.0))}else{D(0.0)}});
if c.truth(B(c.cmp(v_effect_292.get(),D(1.0))<0.0)){return Err(c.new_(c.global("Error"),&[c.concat(&[S("Unsupported receiver light effect: "),c.get(v_lighting_291.get(),S("mode"))?,S(".")])])?);}
let _=c.wait(c.method(this,S("receiverCommand"),&[c.call(c.load("m_angry_miao_am30",super::m_angry_miao_am30::init,"am30EncodeReceiverLight")?,U,&[c.obj(&[(S("effect"),v_effect_292.get()),
(S("speed"),{let left=c.get(v_lighting_291.get(),S("speed"))?;if left.nil(){D(1.0)}else{left}}),
(S("brightness"),{let left=c.get(v_lighting_291.get(),S("brightness"))?;if left.nil(){D(100.0)}else{left}}),
(S("color"),{let left=c.get(v_lighting_291.get(),S("color"))?;if left.nil(){S("#ffffff")}else{left}})])])?,B(false)])?)?;
let _=c.wait(c.call(c.load("m_drivers_angry_miao_am30_hid",super::m_drivers_angry_miao_am30_hid::init,"delay")?,U,&[D(30.0)])?)?;
}}
let _=c.wait(c.method(this,S("receiverCommand"),&[c.call(c.load("m_angry_miao_am30",super::m_angry_miao_am30::init,"am30EncodeCommand")?,U,&[c.list(&[c.load("m_angry_miao_am30",super::m_angry_miao_am30::init,"AM30_RECEIVER_SET_LIGHT_SWITCH")?,{if c.truth(B(c.eq(c.get(v_lighting_291.get(),S("mode"))?,S("Off")))){D(0.0)}else{D(1.0)}}])])?,B(false)])?)?;
return Ok(c.method(this,S("readReceiverLight"),&[])?);
}
Ok(U)
}
// callback @ 637
fn v_callback_294(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(c.method(this,S("readStatusNow"),&[])?)
}
// AngryMiaoAm30HidClient_readStatus @ 636
fn v_AngryMiaoAm30HidClient_readStatus_293(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.method(this,S("exclusive"),&[c.func(v_callback_294,false,Some(this),&[])])?);
}
Ok(U)
}
// callback @ 686
fn v_callback_320(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_matrix_306=caps[0];
let v_name_321=Cell::new(U);
let v_slot_322=Cell::new(U);
let v_v_323=arg(args,0);store(&v_name_321,c.get(v_v_323,S("name"))?);store(&v_slot_322,c.get(v_v_323,S("slot"))?);
Ok(c.list(&[v_name_321.get(),c.call(c.load("m_angry_miao_am30",super::m_angry_miao_am30::init,"am30DecodeButtonAction")?,U,&[c.method(c.val(v_matrix_306),S("subarray"),&[D(c.num(v_slot_322.get())*c.num(D(4.0))),c.add(D(c.num(v_slot_322.get())*c.num(D(4.0))),D(4.0))])?])?]))
}
// callback @ 754
fn v_callback_329(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_stage_330=Cell::new(U);
store(&v_stage_330,arg(args,0));
Ok(c.get(v_stage_330.get(),S("x"))?)
}
// callback @ 755
fn v_callback_331(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_stage_332=Cell::new(U);
store(&v_stage_332,arg(args,0));
Ok(c.concat(&[S("#"),c.method(c.method(c.get(v_stage_332.get(),S("rgb"))?,S("toString"),&[D(16.0)])?,S("padStart"),&[D(6.0),S("0")])?,S("")]))
}
// AngryMiaoAm30HidClient_readStatusNow @ 639
fn v_AngryMiaoAm30HidClient_readStatusNow_295(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_receiverStatus_296=Cell::new(U);
let v_profile_297=Cell::new(U);
let v_deviceId_298=Cell::new(U);
let v_model_299=Cell::new(U);
let v_name_300=Cell::new(U);
let v_dpi_301=Cell::new(U);
let v_active_302=Cell::new(U);
let v_opt0Result_303=Cell::new(U);
let v_matrixResult_304=Cell::new(U);
let v_opt0_305=Cell::new(U);
let v_matrix_306=c.slot(U);
let v_buttonMappings_307=Cell::new(U);
let v_count_308=Cell::new(U);
let v_battery_309=Cell::new(U);
let v_turboMode_310=Cell::new(U);
let v_usbCode_311=Cell::new(U);
let v_firmware_312=Cell::new(U);
let v_receiverLight_313=Cell::new(U);
let v_spareBattery_314=Cell::new(U);
let v_mouseLight_315=Cell::new(U);
let v_rawSleep_316=Cell::new(U);
let v_wireless_317=Cell::new(U);
let _=c.wait(c.method(this,S("open"),&[])?)?;
let _={let obj=this;let key=S("firmwareCode");c.set(obj,key,Null)?};
store(&v_receiverStatus_296,Null);
if c.truth(B(c.eq(c.get(this,S("transport"))?,S("dongle")))){{

let _={store(&v_receiverStatus_296,c.wait(c.method(this,S("readReceiverStatus"),&[])?)?)};
if c.truth(B(!c.eq(c.get(v_receiverStatus_296.get(),c.load("m_angry_miao_am30",super::m_angry_miao_am30::init,"AM30_STATUS_MOUSE_OFFLINE")?)?,D(0.0)))){{

let _={let obj=this;let key=S("deviceId");c.set(obj,key,Null)?};
let _={let obj=this;let key=S("resolvedProfile");c.set(obj,key,Null)?};
let _={let obj=this;let key=S("profileConfirmed");c.set(obj,key,B(false))?};
return Ok(c.method(this,S("receiverOnlyStatus"),&[v_receiverStatus_296.get()])?);
}}
}}
store(&v_profile_297,Null);
{let result=match (||->Result<Flow,V>{{

let _={store(&v_profile_297,c.wait(c.method(this,S("readProfile"),&[])?)?)};
}Ok(Flow::Next)})(){Err(caught)=>(||->Result<Flow,V>{{


}Ok(Flow::Next)})(),other=>other};match result? {Flow::Next=>{},Flow::Return(v)=>{return Ok(v);},Flow::Break=>{unreachable!();},Flow::Continue=>{unreachable!();}}}
let _={let obj=this;let key=S("profileConfirmed");c.set(obj,key,B(!c.eq(v_profile_297.get(),Null)))?};
if c.truth(B(!c.eq(v_profile_297.get(),Null))){let _={let obj=this;let key=S("currentProfile");c.set(obj,key,v_profile_297.get())?};}
store(&v_deviceId_298,Null);
{let result=match (||->Result<Flow,V>{{

let _={store(&v_deviceId_298,c.wait(c.method(this,S("getDeviceId"),&[])?)?)};
}Ok(Flow::Next)})(){Err(caught)=>(||->Result<Flow,V>{{


}Ok(Flow::Next)})(),other=>other};match result? {Flow::Next=>{},Flow::Return(v)=>{return Ok(v);},Flow::Break=>{unreachable!();},Flow::Continue=>{unreachable!();}}}
let _={let obj=this;let key=S("deviceId");c.set(obj,key,v_deviceId_298.get())?};
let _={let obj=this;let key=S("resolvedProfile");c.set(obj,key,{if c.truth(B(c.eq(c.get(this,S("deviceId"))?,Null))){Null}else{{let left=c.method(c.load("m_angry_miao_am30",super::m_angry_miao_am30::init,"ANGRY_MIAO_PROFILES")?,S("get"),&[c.get(this,S("deviceId"))?])?;if left.nil(){Null}else{left}}}})?};
store(&v_model_299,c.get(this,S("profile"))?);
store(&v_name_300,{if c.truth(c.get(this,S("resolvedProfile"))?){c.concat(&[S(""),c.get(v_model_299.get(),S("brand"))?,S(" "),c.get(v_model_299.get(),S("model"))?,S("")])}else{{let left='v_opt_318: {{let recv=c.get(c.get(this,S("device"))?,S("productName"))?;if recv.nil(){break 'v_opt_318 U;}c.method(recv,S("trim"),&[])?}};if !c.truth(left){S("Angry Miao mouse")}else{left}}}});
store(&v_dpi_301,c.wait(c.method(this,S("getDpi"),&[])?)?);
store(&v_active_302,{let left=c.get(c.get(v_dpi_301.get(),S("stages"))?,c.get(v_dpi_301.get(),S("activeIndex"))?)?;if left.nil(){c.get(c.get(v_dpi_301.get(),S("stages"))?,D(0.0))?}else{left}});
let v_v_319=c.wait(c.method(c.global("Promise"),S("allSettled"),&[c.list(&[c.method(this,S("getOptionParam0"),&[])?,{if c.truth(B(!c.eq(v_profile_297.get(),Null))){c.method(this,S("getKeyMatrix"),&[v_profile_297.get()])?}else{c.method(c.global("Promise"),S("resolve"),&[Null])?}},c.method(this,S("getFirmwareVersion"),&[])?])])?)?;store(&v_opt0Result_303,c.get(v_v_319,D(0.0))?);store(&v_matrixResult_304,c.get(v_v_319,D(1.0))?);
store(&v_opt0_305,{if c.truth(B(c.eq(c.get(v_opt0Result_303.get(),S("status"))?,S("fulfilled")))){c.get(v_opt0Result_303.get(),S("value"))?}else{Null}});
c.assign(v_matrix_306,{if c.truth(B(c.eq(c.get(v_matrixResult_304.get(),S("status"))?,S("fulfilled")))){c.get(v_matrixResult_304.get(),S("value"))?}else{Null}});
store(&v_buttonMappings_307,{let left=c.val(v_matrix_306);if c.truth(left){c.method(c.global("Object"),S("fromEntries"),&[c.method(c.method(this,S("buttonSlots"),&[])?,S("map"),&[c.func(v_callback_320,false,Some(this),&[v_matrix_306])])?])?}else{left}});
let v_v_324=v_dpi_301.get();store(&v_count_308,c.get(v_v_324,S("count"))?);
store(&v_battery_309,c.obj(&[(S("percent"),Null),
(S("state"),S("Unknown"))]));
{let result=match (||->Result<Flow,V>{{

let _={store(&v_battery_309,c.call(c.load("m_angry_miao_am30",super::m_angry_miao_am30::init,"am30DecodeBattery")?,U,&[c.wait(c.method(this,S("command"),&[c.list(&[c.load("m_angry_miao_am30",super::m_angry_miao_am30::init,"AM30_GET_BATTERY")?])])?)?])?)};
}Ok(Flow::Next)})(){Err(caught)=>(||->Result<Flow,V>{{


}Ok(Flow::Next)})(),other=>other};match result? {Flow::Next=>{},Flow::Return(v)=>{return Ok(v);},Flow::Break=>{unreachable!();},Flow::Continue=>{unreachable!();}}}
if c.truth({let left=B(c.eq(c.get(v_battery_309.get(),S("percent"))?,Null));if c.truth(left){B(c.eq(c.get(this,S("transport"))?,S("bluetooth")))}else{left}}){{

{let result=match (||->Result<Flow,V>{{

let _={store(&v_battery_309,c.obj(&[(S("percent"),c.wait(c.method(this,S("bluetoothBattery"),&[])?)?),
(S("state"),S("Unknown"))]))};
}Ok(Flow::Next)})(){Err(caught)=>(||->Result<Flow,V>{{


}Ok(Flow::Next)})(),other=>other};match result? {Flow::Next=>{},Flow::Return(v)=>{return Ok(v);},Flow::Break=>{unreachable!();},Flow::Continue=>{unreachable!();}}}
}}
store(&v_turboMode_310,U);
{let result=match (||->Result<Flow,V>{{

let _={store(&v_turboMode_310,{let left=c.get(this,S("blastMode"))?;if left.nil(){B(c.eq(c.get(c.wait(c.method(this,S("command"),&[c.list(&[c.load("m_angry_miao_am30",super::m_angry_miao_am30::init,"AM30_GET_BLAST_MODE")?])])?)?,D(1.0))?,D(1.0)))}else{left}})};
}Ok(Flow::Next)})(){Err(caught)=>(||->Result<Flow,V>{{


}Ok(Flow::Next)})(),other=>other};match result? {Flow::Next=>{},Flow::Return(v)=>{return Ok(v);},Flow::Break=>{unreachable!();},Flow::Continue=>{unreachable!();}}}
store(&v_usbCode_311,Null);
if c.truth(B(c.eq(c.get(this,S("transport"))?,S("direct")))){{

{let result=match (||->Result<Flow,V>{{
let v_reply_325=Cell::new(U);
store(&v_reply_325,c.wait(c.method(this,S("command"),&[c.list(&[c.load("m_angry_miao_am30",super::m_angry_miao_am30::init,"AM30_GET_USB_VERSION")?])])?)?);
let _={store(&v_usbCode_311,D((c.int(c.get(v_reply_325.get(),D(1.0))?)|c.int(D((c.int(c.get(v_reply_325.get(),D(2.0))?)<<(c.int(D(8.0))&31))as f64)))as f64))};
}Ok(Flow::Next)})(){Err(caught)=>(||->Result<Flow,V>{{


}Ok(Flow::Next)})(),other=>other};match result? {Flow::Next=>{},Flow::Return(v)=>{return Ok(v);},Flow::Break=>{unreachable!();},Flow::Continue=>{unreachable!();}}}
}}
store(&v_firmware_312,c.call(c.load("m_angry_miao_am30",super::m_angry_miao_am30::init,"am30FirmwareLabels")?,U,&[v_usbCode_311.get(),{let left=c.get(this,S("firmwareCode"))?;if !c.truth(left){Null}else{left}}])?);
store(&v_receiverLight_313,U);
store(&v_spareBattery_314,Null);
if c.truth(B(c.eq(c.get(this,S("transport"))?,S("dongle")))){{

{let result=match (||->Result<Flow,V>{{

let _={store(&v_receiverLight_313,c.wait(c.method(this,S("readReceiverLight"),&[])?)?)};
}Ok(Flow::Next)})(){Err(caught)=>(||->Result<Flow,V>{{


}Ok(Flow::Next)})(),other=>other};match result? {Flow::Next=>{},Flow::Return(v)=>{return Ok(v);},Flow::Break=>{unreachable!();},Flow::Continue=>{unreachable!();}}}
let _=c.method(v_firmware_312.get(),S("push"),&{let mut v_v_326=Vec::new();v_v_326.extend(c.items(c.wait(c.method(this,S("readReceiverFirmware"),&[])?)?)?);v_v_326})?;
if c.truth(v_receiverStatus_296.get()){let _={store(&v_spareBattery_314,c.call(c.load("m_angry_miao_am30",super::m_angry_miao_am30::init,"am30DecodeSpareBattery")?,U,&[v_receiverStatus_296.get()])?)};}
}}
store(&v_mouseLight_315,{if c.truth(v_opt0_305.get()){c.method(this,S("mouseLight"),&[v_opt0_305.get()])?}else{U}});
store(&v_rawSleep_316,{if c.truth(v_opt0_305.get()){D((c.int(c.get(v_opt0_305.get(),c.get(this,S("sleepOffset"))?)?)|c.int(D((c.int(c.get(v_opt0_305.get(),c.add(c.get(this,S("sleepOffset"))?,D(1.0)))?)<<(c.int(D(8.0))&31))as f64)))as f64)}else{Null}});
store(&v_wireless_317,B(!c.eq(c.get(this,S("transport"))?,S("direct"))));
return Ok({let v_obj_327=c.obj(&[]);c.set(v_obj_327,S("brand"),c.get(v_model_299.get(),S("brand"))?)?;
c.set(v_obj_327,S("name"),v_name_300.get())?;
c.set(v_obj_327,S("ui"),{let v_obj_328=c.obj(&[]);c.set(v_obj_328,S("family"),S("angry-miao"))?;
c.set(v_obj_328,S("settingsReady"),c.get(this,S("modelVerified"))?)?;
c.set(v_obj_328,S("defaultDisplayName"),v_name_300.get())?;
c.set(v_obj_328,S("hideAdvancedLighting"),B(true))?;
c.set(v_obj_328,S("separateLightingZones"),B(true))?;
c.set(v_obj_328,S("dpiStageEditor"),c.obj(&[(S("maxStages"),c.load("m_angry_miao_am30",super::m_angry_miao_am30::init,"AM30_MAX_DPI_STAGES")?),
(S("minDpi"),c.get(v_model_299.get(),S("minDpi"))?),
(S("maxDpi"),c.get(v_model_299.get(),S("maxDpi"))?),
(S("stepDpi"),c.get(v_model_299.get(),S("dpiStep"))?),
(S("countEditable"),B(true))]))?;
c.copy(v_obj_328,{if c.truth(c.get(this,S("modelVerified"))?){c.obj(&[])}else{c.obj(&[(S("statusNote"),c.concat(&[S("This mouse reports device id "),{let left=c.get(this,S("deviceId"))?;if left.nil(){S("unknown")}else{left}},S(", which OpenMouse has not verified, so its settings are read-only.")]))])}})?;v_obj_328})?;
c.set(v_obj_327,S("dpi"),c.get(v_active_302.get(),S("x"))?)?;
c.set(v_obj_327,S("dpiY"),c.get(v_active_302.get(),S("y"))?)?;
c.set(v_obj_327,S("supportsSeparateDpiAxes"),B(true))?;
c.set(v_obj_327,S("dpiStages"),c.method(c.method(c.get(v_dpi_301.get(),S("stages"))?,S("slice"),&[D(0.0),v_count_308.get()])?,S("map"),&[c.func(v_callback_329,false,Some(this),&[])])?)?;
c.set(v_obj_327,S("dpiStageColors"),c.method(c.method(c.get(v_dpi_301.get(),S("stages"))?,S("slice"),&[D(0.0),v_count_308.get()])?,S("map"),&[c.func(v_callback_331,false,Some(this),&[])])?)?;
c.set(v_obj_327,S("activeDpiStage"),c.get(v_dpi_301.get(),S("activeIndex"))?)?;
c.set(v_obj_327,S("pollingRateHz"),{let left={let left=v_opt0_305.get();if c.truth(left){c.get(c.load("m_angry_miao_am30",super::m_angry_miao_am30::init,"AM30_RATE_DECODE")?,c.get(v_opt0_305.get(),c.load("m_angry_miao_am30",super::m_angry_miao_am30::init,"AM30_OPT0_REPORT_RATE")?)?)?}else{left}};if !c.truth(left){D(1000.0)}else{left}})?;
c.set(v_obj_327,S("supportedPollingRates"),c.get(this,S("supportedPollingRates"))?)?;
c.set(v_obj_327,S("connectionType"),{if c.truth(v_wireless_317.get()){S("Wireless")}else{S("Wired")}})?;
c.set(v_obj_327,S("connectionDetail"),c.get(c.obj(&[(S("bluetooth"),S("Bluetooth")),
(S("dongle"),S("2.4 GHz")),
(S("direct"),S("USB"))]),c.get(this,S("transport"))?)?)?;
c.set(v_obj_327,S("liftOffDistance"),{if c.truth(v_opt0_305.get()){{let left=c.get(c.load("m_angry_miao_am30",super::m_angry_miao_am30::init,"AM30_LIFT_OFF_LEVELS")?,c.get(v_opt0_305.get(),c.load("m_angry_miao_am30",super::m_angry_miao_am30::init,"AM30_OPT0_LIFT_OFF")?)?)?;if left.nil(){c.get(c.load("m_angry_miao_am30",super::m_angry_miao_am30::init,"AM30_LIFT_OFF_LEVELS")?,D(0.0))?}else{left}}}else{Null}})?;
c.set(v_obj_327,S("angleSnapping"),{if c.truth(v_opt0_305.get()){B(!c.eq(c.get(v_opt0_305.get(),c.load("m_angry_miao_am30",super::m_angry_miao_am30::init,"AM30_OPT0_ANGLE_SNAP")?)?,D(0.0)))}else{Null}})?;
c.set(v_obj_327,S("debounceMs"),Null)?;
c.set(v_obj_327,S("rippleControl"),Null)?;
c.set(v_obj_327,S("sleepTimeout"),{if c.truth(B(c.eq(v_rawSleep_316.get(),c.load("m_angry_miao_am30",super::m_angry_miao_am30::init,"AM30_SLEEP_NEVER")?))){D(0.0)}else{v_rawSleep_316.get()}})?;
c.set(v_obj_327,S("activeProfile"),{if c.truth(B(c.eq(v_profile_297.get(),Null))){Null}else{c.add(v_profile_297.get(),D(1.0))}})?;
c.copy(v_obj_327,{if c.truth(B(!c.eq(v_profile_297.get(),Null))){c.obj(&[(S("profileCount"),c.load("m_angry_miao_am30",super::m_angry_miao_am30::init,"AM30_PROFILE_COUNT")?)])}else{c.obj(&[])}})?;
c.set(v_obj_327,S("firmware"),c.list(&{let mut v_v_333=Vec::new();v_v_333.extend(c.items(v_firmware_312.get())?);v_v_333.push(c.get(v_model_299.get(),S("sensor"))?);v_v_333}))?;
c.set(v_obj_327,S("batteryPercent"),c.get(v_battery_309.get(),S("percent"))?)?;
c.set(v_obj_327,S("batteryState"),c.get(v_battery_309.get(),S("state"))?)?;
c.copy(v_obj_327,{if c.truth(v_spareBattery_314.get()){c.obj(&[(S("spareBattery"),v_spareBattery_314.get())])}else{c.obj(&[])}})?;
c.copy(v_obj_327,{if c.truth(v_opt0_305.get()){c.obj(&[(S("debounceMs"),c.get(c.load("m_angry_miao_am30",super::m_angry_miao_am30::init,"AM30_DEBOUNCE_GEARS_MS")?,c.call(c.load("m_angry_miao_am30",super::m_angry_miao_am30::init,"am30DebounceGear")?,U,&[c.get(c.load("m_angry_miao_am30",super::m_angry_miao_am30::init,"AM30_RATE_DECODE")?,c.get(v_opt0_305.get(),c.load("m_angry_miao_am30",super::m_angry_miao_am30::init,"AM30_OPT0_REPORT_RATE")?)?)?,c.get(v_opt0_305.get(),c.load("m_angry_miao_am30",super::m_angry_miao_am30::init,"AM30_OPT0_DEBOUNCE")?)?])?)?),
(S("rippleControl"),B(!c.eq(D((c.int(c.get(v_opt0_305.get(),c.load("m_angry_miao_am30",super::m_angry_miao_am30::init,"AM30_OPT0_FLAGS")?)?)&c.int(c.load("m_angry_miao_am30",super::m_angry_miao_am30::init,"AM30_OPT0_FLAG_RIPPLE")?))as f64),D(0.0)))),
(S("motionSync"),B(c.eq(c.get(v_opt0_305.get(),c.load("m_angry_miao_am30",super::m_angry_miao_am30::init,"AM30_OPT0_MOTION_SYNC")?)?,D(1.0)))),
(S("lighting"),v_mouseLight_315.get())])}else{c.obj(&[])}})?;
c.copy(v_obj_327,{if c.truth(v_receiverLight_313.get()){c.obj(&[(S("lightingZones"),c.list(&{let mut v_v_334=Vec::new();v_v_334.extend(c.items({if c.truth(v_mouseLight_315.get()){c.list(&[v_mouseLight_315.get()])}else{c.list(&[])}})?);v_v_334.push(v_receiverLight_313.get());v_v_334}))])}else{c.obj(&[])}})?;
c.copy(v_obj_327,{if c.truth(B(!c.eq(v_turboMode_310.get(),U))){c.obj(&[(S("turboMode"),v_turboMode_310.get())])}else{c.obj(&[])}})?;
c.copy(v_obj_327,{if c.truth(v_buttonMappings_307.get()){c.obj(&[(S("buttonMappings"),v_buttonMappings_307.get()),
(S("buttonOptions"),c.method(this,S("getButtonOptions"),&[])?),
(S("defaultButtonMappings"),{let v_obj_335=c.obj(&[]);c.copy(v_obj_335,c.load("m_angry_miao_am30",super::m_angry_miao_am30::init,"AM30_DEFAULT_BUTTON_MAPPINGS")?)?;v_obj_335}),
(S("fixedButtons"),c.list(&[S("Left")]))])}else{c.obj(&[])}})?;v_obj_327});
}
Ok(U)
}
// AngryMiaoAm30HidClient_fields @ 0
fn v_AngryMiaoAm30HidClient_fields_336(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

let _={let obj=this;let key=S("currentProfile");c.set(obj,key,D(0.0))?};
let _={let obj=this;let key=S("transportEntry");c.set(obj,key,U)?};
let _={let obj=this;let key=S("profileConfirmed");c.set(obj,key,B(false))?};
let _={let obj=this;let key=S("resolvedProfile");c.set(obj,key,Null)?};
let _={let obj=this;let key=S("blastMode");c.set(obj,key,Null)?};
let _={let obj=this;let key=S("firmwareCode");c.set(obj,key,Null)?};
let _={let obj=this;let key=S("receiverFirmware");c.set(obj,key,c.obj(&[(S("usb"),Null),
(S("rf"),Null),
(S("led"),Null)]))?};
let _={let obj=this;let key=S("deviceId");c.set(obj,key,Null)?};
}
Ok(U)
}
