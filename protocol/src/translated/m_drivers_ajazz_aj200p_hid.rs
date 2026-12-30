// Native Rust port of @openmouse/protocol 0.92.0. AGPL-3.0-or-later. See tools/translate.mjs.
// drivers/ajazz/aj200p-hid.js
use crate::*;
pub(super) fn init(c:&Ctx)->R{
let this=U;
c.define("m_drivers_ajazz_aj200p_hid","pause",c.func(v_callback_1,false,Some(this),&[]));
c.define("m_drivers_ajazz_aj200p_hid","equal",c.func(v_callback_5,false,Some(this),&[]));
c.define("m_drivers_ajazz_aj200p_hid","LODS",c.list(&[S("Low"),S("Medium"),S("High")]));
c.define("m_drivers_ajazz_aj200p_hid","MODES",c.list(&[S("Off"),S("Static"),S("Breathing single")]));
c.define("m_drivers_ajazz_aj200p_hid","AjazzAj200pHidClient",{let class=c.class("AjazzAj200pHidClient",U,c.func(v_AjazzAj200pHidClient_fields_232,false,None,&[]),c.func(v_AjazzAj200pHidClient_constructor_11,false,None,&[]),&[(true,false,"isSupported",c.func(v_AjazzAj200pHidClient_isSupported_15,false,None,&[])),
(false,true,"product",c.func(v_AjazzAj200pHidClient_product_22,false,None,&[])),
(false,true,"buttonNames",c.func(v_AjazzAj200pHidClient_buttonNames_23,false,None,&[])),
(false,true,"supportedPollingRates",c.func(v_AjazzAj200pHidClient_supportedPollingRates_24,false,None,&[])),
(false,false,"getDpiOptions",c.func(v_AjazzAj200pHidClient_getDpiOptions_26,false,None,&[])),
(false,false,"validateDpi",c.func(v_AjazzAj200pHidClient_validateDpi_34,false,None,&[])),
(false,false,"getSleepOptions",c.func(v_AjazzAj200pHidClient_getSleepOptions_36,false,None,&[])),
(false,false,"getDebounceOptions",c.func(v_AjazzAj200pHidClient_getDebounceOptions_38,false,None,&[])),
(false,false,"getDebounceMaxMs",c.func(v_AjazzAj200pHidClient_getDebounceMaxMs_42,false,None,&[])),
(false,false,"open",c.func(v_AjazzAj200pHidClient_open_43,true,None,&[])),
(false,false,"close",c.func(v_AjazzAj200pHidClient_close_44,true,None,&[])),
(false,false,"transaction",c.func(v_AjazzAj200pHidClient_transaction_47,false,None,&[])),
(false,false,"exchange",c.func(v_AjazzAj200pHidClient_exchange_53,false,None,&[])),
(false,false,"info",c.func(v_AjazzAj200pHidClient_info_77,true,None,&[])),
(false,false,"settings",c.func(v_AjazzAj200pHidClient_settings_79,true,None,&[])),
(false,false,"dpiTable",c.func(v_AjazzAj200pHidClient_dpiTable_81,true,None,&[])),
(false,false,"keyTable",c.func(v_AjazzAj200pHidClient_keyTable_83,true,None,&[])),
(false,false,"actions",c.func(v_AjazzAj200pHidClient_actions_85,false,None,&[])),
(false,false,"beginEdit",c.func(v_AjazzAj200pHidClient_beginEdit_89,true,None,&[])),
(false,false,"checkProfile",c.func(v_AjazzAj200pHidClient_checkProfile_91,true,None,&[])),
(false,false,"writeBlock",c.func(v_AjazzAj200pHidClient_writeBlock_93,true,None,&[])),
(false,false,"updateSettings",c.func(v_AjazzAj200pHidClient_updateSettings_99,false,None,&[])),
(false,false,"readStatus",c.func(v_AjazzAj200pHidClient_readStatus_105,true,None,&[])),
(false,false,"lighting",c.func(v_AjazzAj200pHidClient_lighting_131,false,None,&[])),
(false,false,"setProfile",c.func(v_AjazzAj200pHidClient_setProfile_134,true,None,&[])),
(false,false,"setButtonMapping",c.func(v_AjazzAj200pHidClient_setButtonMapping_137,true,None,&[])),
(false,false,"setPollingRate",c.func(v_AjazzAj200pHidClient_setPollingRate_152,true,None,&[])),
(false,false,"setActiveDpiStage",c.func(v_AjazzAj200pHidClient_setActiveDpiStage_159,true,None,&[])),
(false,false,"setDpiStageCount",c.func(v_AjazzAj200pHidClient_setDpiStageCount_164,true,None,&[])),
(false,false,"editDpi",c.func(v_AjazzAj200pHidClient_editDpi_177,false,None,&[])),
(false,false,"setDpi",c.func(v_AjazzAj200pHidClient_setDpi_188,true,None,&[])),
(false,false,"setDpiStageValue",c.func(v_AjazzAj200pHidClient_setDpiStageValue_190,true,None,&[])),
(false,false,"setDpiStageAxes",c.func(v_AjazzAj200pHidClient_setDpiStageAxes_193,true,None,&[])),
(false,false,"setDpiStageColor",c.func(v_AjazzAj200pHidClient_setDpiStageColor_197,true,None,&[])),
(false,false,"setLiftOffDistance",c.func(v_AjazzAj200pHidClient_setLiftOffDistance_200,true,None,&[])),
(false,false,"setDebounceTime",c.func(v_AjazzAj200pHidClient_setDebounceTime_205,true,None,&[])),
(false,false,"setMotionSync",c.func(v_AjazzAj200pHidClient_setMotionSync_209,true,None,&[])),
(false,false,"setAngleSnapping",c.func(v_AjazzAj200pHidClient_setAngleSnapping_213,true,None,&[])),
(false,false,"setPerformanceMode",c.func(v_AjazzAj200pHidClient_setPerformanceMode_217,true,None,&[])),
(false,false,"setSleepTimeout",c.func(v_AjazzAj200pHidClient_setSleepTimeout_222,true,None,&[])),
(false,false,"setLighting",c.func(v_AjazzAj200pHidClient_setLighting_226,true,None,&[]))]);class});
Ok(U)
}
// callback @ 2
fn v_callback_3(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_ms_2=caps[0];
let v_resolve_4=Cell::new(U);
store(&v_resolve_4,arg(args,0));
Ok(c.call(c.global("setTimeout"),U,&[v_resolve_4.get(),c.val(v_ms_2)])?)
}
// callback @ 2
fn v_callback_1(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_ms_2=c.slot(U);
c.assign(v_ms_2,arg(args,0));
Ok(c.new_(c.global("Promise"),&[c.func(v_callback_3,false,Some(this),&[v_ms_2])])?)
}
// callback @ 3
fn v_callback_8(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_b_7=caps[0];
let v_value_9=Cell::new(U);
let v_i_10=Cell::new(U);
store(&v_value_9,arg(args,0));
store(&v_i_10,arg(args,1));
Ok(B(c.eq(v_value_9.get(),c.get(c.val(v_b_7),v_i_10.get())?)))
}
// callback @ 3
fn v_callback_5(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_a_6=Cell::new(U);
let v_b_7=c.slot(U);
store(&v_a_6,arg(args,0));
c.assign(v_b_7,arg(args,1));
Ok({let left=B(c.eq(c.get(v_a_6.get(),S("length"))?,c.get(c.val(v_b_7),S("length"))?));if c.truth(left){c.method(v_a_6.get(),S("every"),&[c.func(v_callback_8,false,Some(this),&[v_b_7])])?}else{left}})
}
// AjazzAj200pHidClient_constructor @ 21
fn v_AjazzAj200pHidClient_constructor_11(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_12=Cell::new(U);
let v_options_13=Cell::new(U);
store(&v_device_12,arg(args,0));
let v_v_14=arg(args,1);store(&v_options_13,if v_v_14.undef(){c.obj(&[])}else{v_v_14});
{

let _={let obj=this;let key=S("device");c.set(obj,key,v_device_12.get())?};
if c.truth(B(!c.truth(c.method(c.load("m_ajazz_aj200p_products",super::m_ajazz_aj200p_products::init,"AJ200P_PRODUCTS")?,S("has"),&[c.get(v_device_12.get(),S("productId"))?])?))){return Err(c.new_(c.global("RangeError"),&[S("Unknown AJ200 AI product id.")])?);}
let _={let obj=this;let key=S("wireless");c.set(obj,key,B(!c.truth(c.get(c.get(this,S("product"))?,S("wired"))?)))?};
let _={let obj=this;let key=S("replyTimeoutMs");c.set(obj,key,{let left=c.get(v_options_13.get(),S("replyTimeoutMs"))?;if left.nil(){D(2000.0)}else{left}})?};
let _={let obj=this;let key=S("settleAfterWriteMs");c.set(obj,key,{let left=c.get(v_options_13.get(),S("settleAfterWriteMs"))?;if left.nil(){D(250.0)}else{left}})?};
}
Ok(U)
}
// callback @ 32
fn v_callback_20(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_find_17=caps[0];
let v_collection_21=Cell::new(U);
store(&v_collection_21,arg(args,0));
Ok({let left={let left=B(c.eq(c.get(v_collection_21.get(),S("usagePage"))?,c.load("m_ajazz_aj200p",super::m_ajazz_aj200p::init,"AJ200P_USAGE_PAGE")?));if c.truth(left){B(c.eq(c.get(v_collection_21.get(),S("usage"))?,c.load("m_ajazz_aj200p",super::m_ajazz_aj200p::init,"AJ200P_USAGE")?))}else{left}};if !c.truth(left){c.call(c.val(v_find_17),U,&[{let left=c.get(v_collection_21.get(),S("children"))?;if left.nil(){c.list(&[])}else{left}}])?}else{left}})
}
// callback @ 32
fn v_callback_18(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_find_17=caps[0];
let v_collections_19=Cell::new(U);
store(&v_collections_19,arg(args,0));
Ok(c.method(v_collections_19.get(),S("some"),&[c.func(v_callback_20,false,Some(this),&[v_find_17])])?)
}
// AjazzAj200pHidClient_isSupported @ 29
fn v_AjazzAj200pHidClient_isSupported_15(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_16=Cell::new(U);
store(&v_device_16,arg(args,0));
{
let v_find_17=c.slot(U);
if c.truth({let left=B(!c.eq(c.get(v_device_16.get(),S("vendorId"))?,c.load("m_ajazz_aj200p",super::m_ajazz_aj200p::init,"AJ200P_VENDOR_ID")?));if !c.truth(left){B(!c.truth(c.method(c.load("m_ajazz_aj200p_products",super::m_ajazz_aj200p_products::init,"AJ200P_PRODUCTS")?,S("has"),&[c.get(v_device_16.get(),S("productId"))?])?))}else{left}}){return Ok(B(false));}
c.assign(v_find_17,c.func(v_callback_18,false,Some(this),&[v_find_17]));
return Ok(c.call(c.val(v_find_17),U,&[c.get(v_device_16.get(),S("collections"))?])?);
}
Ok(U)
}
// AjazzAj200pHidClient_product @ 36
fn v_AjazzAj200pHidClient_product_22(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.method(c.load("m_ajazz_aj200p_products",super::m_ajazz_aj200p_products::init,"AJ200P_PRODUCTS")?,S("get"),&[c.get(c.get(this,S("device"))?,S("productId"))?])?);
}
Ok(U)
}
// AjazzAj200pHidClient_buttonNames @ 39
fn v_AjazzAj200pHidClient_buttonNames_23(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.method(c.load("m_ajazz_aj200p",super::m_ajazz_aj200p::init,"AJ200P_BUTTON_NAMES")?,S("slice"),&[D(0.0),{if c.truth(c.get(c.get(this,S("product"))?,S("flywheel"))?){D(10.0)}else{D(6.0)}}])?);
}
Ok(U)
}
// AjazzAj200pHidClient_supportedPollingRates @ 42
fn v_AjazzAj200pHidClient_supportedPollingRates_24(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.list(&{let mut v_v_25=Vec::new();v_v_25.extend(c.items({if c.truth(c.get(this,S("wireless"))?){c.get(c.get(this,S("product"))?,S("wirelessRates"))?}else{c.get(c.get(this,S("product"))?,S("wiredRates"))?}})?);v_v_25}));
}
Ok(U)
}
// callback @ 47
fn v_callback_31(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_minDpi_27=caps[0];
let v_stepDpi_29=caps[1];
let v___32=Cell::new(U);
let v_i_33=Cell::new(U);
store(&v___32,arg(args,0));
store(&v_i_33,arg(args,1));
Ok(c.add(c.val(v_minDpi_27),D(c.num(v_i_33.get())*c.num(c.val(v_stepDpi_29)))))
}
// AjazzAj200pHidClient_getDpiOptions @ 45
fn v_AjazzAj200pHidClient_getDpiOptions_26(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_minDpi_27=c.slot(U);
let v_maxDpi_28=Cell::new(U);
let v_stepDpi_29=c.slot(U);
let v_v_30=c.get(this,S("product"))?;c.assign(v_minDpi_27,c.get(v_v_30,S("minDpi"))?);store(&v_maxDpi_28,c.get(v_v_30,S("maxDpi"))?);c.assign(v_stepDpi_29,c.get(v_v_30,S("stepDpi"))?);
return Ok({let obj=this;let key=S("dpiOptions");let old=c.get(obj,key)?;let new={let left=old;if left.nil(){c.method(c.global("Array"),S("from"),&[c.obj(&[(S("length"),c.add(D(c.num(D(c.num(v_maxDpi_28.get())-c.num(c.val(v_minDpi_27))))/c.num(c.val(v_stepDpi_29))),D(1.0)))]),c.func(v_callback_31,false,Some(this),&[v_minDpi_27,v_stepDpi_29])])?}else{left}};c.set(obj,key,new)?;new});
}
Ok(U)
}
// AjazzAj200pHidClient_validateDpi @ 49
fn v_AjazzAj200pHidClient_validateDpi_34(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_dpi_35=Cell::new(U);
store(&v_dpi_35,arg(args,0));
{

let _=c.call(c.load("m_ajazz_aj200p",super::m_ajazz_aj200p::init,"aj200pInteger")?,U,&[v_dpi_35.get(),c.get(c.get(this,S("product"))?,S("minDpi"))?,c.get(c.get(this,S("product"))?,S("maxDpi"))?,S("DPI")])?;
if c.truth(B(!c.eq(D(c.num(v_dpi_35.get())%c.num(c.get(c.get(this,S("product"))?,S("stepDpi"))?)),D(0.0)))){return Err(c.new_(c.global("RangeError"),&[c.concat(&[S("This sensor uses "),c.get(c.get(this,S("product"))?,S("stepDpi"))?,S("-DPI steps.")])])?);}
}
Ok(U)
}
// AjazzAj200pHidClient_getSleepOptions @ 54
fn v_AjazzAj200pHidClient_getSleepOptions_36(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.list(&{let mut v_v_37=Vec::new();v_v_37.extend(c.items(c.load("m_ajazz_aj200p",super::m_ajazz_aj200p::init,"AJ200P_SLEEP_SECONDS")?)?);v_v_37}));
}
Ok(U)
}
// callback @ 58
fn v_callback_39(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v___40=Cell::new(U);
let v_i_41=Cell::new(U);
store(&v___40,arg(args,0));
store(&v_i_41,arg(args,1));
Ok(v_i_41.get())
}
// AjazzAj200pHidClient_getDebounceOptions @ 57
fn v_AjazzAj200pHidClient_getDebounceOptions_38(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.method(c.global("Array"),S("from"),&[c.obj(&[(S("length"),D(21.0))]),c.func(v_callback_39,false,Some(this),&[])])?);
}
Ok(U)
}
// AjazzAj200pHidClient_getDebounceMaxMs @ 60
fn v_AjazzAj200pHidClient_getDebounceMaxMs_42(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(D(20.0));
}
Ok(U)
}
// AjazzAj200pHidClient_open @ 63
fn v_AjazzAj200pHidClient_open_43(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

if c.truth(B(!c.truth(c.get(c.get(this,S("device"))?,S("opened"))?))){let _=c.wait(c.method(c.get(this,S("device"))?,S("open"),&[])?)?;}
}
Ok(U)
}
// callback @ 70
fn v_callback_46(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{


}
Ok(U)
}
// AjazzAj200pHidClient_close @ 67
fn v_AjazzAj200pHidClient_close_44(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

let _={let obj=this;let key=S("epoch");let old=c.get(obj,key)?;let new=c.add(old,D(1.0));c.set(obj,key,new)?;old};
let _='v_opt_45: {{let recv=this;let meth={let optional=c.get(recv,S("cancelPending"))?;if optional.nil(){break 'v_opt_45 U;}optional};c.call(meth,recv,&[])?}};
let _=c.wait(c.method(c.get(this,S("queue"))?,S("catch"),&[c.func(v_callback_46,false,Some(this),&[])])?)?;
let _={let obj=this;let key=S("knownProfile");c.set(obj,key,Null)?};
if c.truth(c.get(c.get(this,S("device"))?,S("opened"))?){let _=c.wait(c.method(c.get(this,S("device"))?,S("close"),&[])?)?;}
}
Ok(U)
}
// callback @ 77
fn v_callback_51(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_epoch_49=caps[0];
let v_operation_48=caps[1];


{

if c.truth(B(!c.eq(c.get(this,S("epoch"))?,c.val(v_epoch_49)))){return Err(c.new_(c.global("Error"),&[S("The AJ200P connection was closed.")])?);}
let _=c.wait(c.method(this,S("open"),&[])?)?;
return Ok(c.call(c.val(v_operation_48),U,&[])?);
}
Ok(U)
}
// callback @ 83
fn v_callback_52(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{


}
Ok(U)
}
// AjazzAj200pHidClient_transaction @ 75
fn v_AjazzAj200pHidClient_transaction_47(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_operation_48=c.slot(U);
c.assign(v_operation_48,arg(args,0));
{
let v_epoch_49=c.slot(U);
let v_task_50=Cell::new(U);
c.assign(v_epoch_49,c.get(this,S("epoch"))?);
store(&v_task_50,c.method(c.get(this,S("queue"))?,S("then"),&[c.func(v_callback_51,true,Some(this),&[v_epoch_49,v_operation_48])])?);
let _={let obj=this;let key=S("queue");c.set(obj,key,c.method(v_task_50.get(),S("catch"),&[c.func(v_callback_52,false,Some(this),&[])])?)?};
return Ok(v_task_50.get());
}
Ok(U)
}
// callback @ 90
fn v_callback_66(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_timer_65=caps[0];
let v_listener_64=caps[1];


{

let _=c.call(c.global("clearTimeout"),U,&[c.val(v_timer_65)])?;
let _=c.method(c.get(this,S("device"))?,S("removeEventListener"),&[S("inputreport"),c.val(v_listener_64)])?;
let _={let obj=this;let key=S("cancelPending");c.set(obj,key,Null)?};
}
Ok(U)
}
// callback @ 95
fn v_callback_67(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_settled_61=caps[0];
let v_cleanup_62=caps[1];
let v_reject_60=caps[2];
let v_error_68=Cell::new(U);
store(&v_error_68,arg(args,0));
{

if c.truth(c.val(v_settled_61)){return Ok(U);}
let _={c.assign(v_settled_61,B(true))};
let _=c.call(c.val(v_cleanup_62),U,&[])?;
let _=c.call(c.val(v_reject_60),U,&[v_error_68.get()])?;
}
Ok(U)
}
// callback @ 102
fn v_callback_69(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_settled_61=caps[0];
let v_command_54=caps[1];
let v_cleanup_62=caps[2];
let v_resolve_59=caps[3];
let v_fail_63=caps[4];
let v_event_70=Cell::new(U);
store(&v_event_70,arg(args,0));
{

if c.truth(c.val(v_settled_61)){return Ok(U);}
{let result=match (||->Result<Flow,V>{{
let v_view_71=Cell::new(U);
let v_response_72=Cell::new(U);
store(&v_view_71,c.get(v_event_70.get(),S("data"))?);
store(&v_response_72,c.call(c.load("m_ajazz_aj200p",super::m_ajazz_aj200p::init,"aj200pDecodeReply")?,U,&[c.get(v_event_70.get(),S("reportId"))?,c.new_(c.global("Uint8Array"),&[c.get(v_view_71.get(),S("buffer"))?,c.get(v_view_71.get(),S("byteOffset"))?,c.get(v_view_71.get(),S("byteLength"))?])?,c.val(v_command_54)])?);
if c.truth(B(c.eq(v_response_72.get(),Null))){return Ok(Flow::Return(U));}
let _={c.assign(v_settled_61,B(true))};
let _=c.call(c.val(v_cleanup_62),U,&[])?;
let _=c.call(c.val(v_resolve_59),U,&[v_response_72.get()])?;
}Ok(Flow::Next)})(){Err(caught)=>(||->Result<Flow,V>{let v_error_73=Cell::new(U);store(&v_error_73,caught);{

let _=c.call(c.val(v_fail_63),U,&[v_error_73.get()])?;
}Ok(Flow::Next)})(),other=>other};match result? {Flow::Next=>{},Flow::Return(v)=>{return Ok(v);},Flow::Break=>{unreachable!();},Flow::Continue=>{unreachable!();}}}
}
Ok(U)
}
// callback @ 118
fn v_callback_74(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_command_54=caps[0];
let v_fail_63=caps[1];


Ok(c.call(c.val(v_fail_63),U,&[c.new_(c.global("Error"),&[c.concat(&[S("AJ200P command 0x"),c.method(c.val(v_command_54),S("toString"),&[D(16.0)])?,S(" timed out. Wake the mouse and close other configurators.")])])?])?)
}
// callback @ 119
fn v_callback_75(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_fail_63=caps[0];


Ok(c.call(c.val(v_fail_63),U,&[c.new_(c.global("Error"),&[S("The AJ200P connection was closed.")])?])?)
}
// callback @ 88
fn v_callback_58(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_command_54=caps[0];
let v_body_57=caps[1];
let v_resolve_59=c.slot(U);
let v_reject_60=c.slot(U);
c.assign(v_resolve_59,arg(args,0));
c.assign(v_reject_60,arg(args,1));
{
let v_settled_61=c.slot(U);
let v_cleanup_62=c.slot(U);
let v_fail_63=c.slot(U);
let v_listener_64=c.slot(U);
let v_timer_65=c.slot(U);
c.assign(v_settled_61,B(false));
c.assign(v_cleanup_62,c.func(v_callback_66,false,Some(this),&[v_timer_65,v_listener_64]));
c.assign(v_fail_63,c.func(v_callback_67,false,Some(this),&[v_settled_61,v_cleanup_62,v_reject_60]));
c.assign(v_listener_64,c.func(v_callback_69,false,Some(this),&[v_settled_61,v_command_54,v_cleanup_62,v_resolve_59,v_fail_63]));
c.assign(v_timer_65,c.call(c.global("setTimeout"),U,&[c.func(v_callback_74,false,Some(this),&[v_command_54,v_fail_63]),c.get(this,S("replyTimeoutMs"))?])?);
let _={let obj=this;let key=S("cancelPending");c.set(obj,key,c.func(v_callback_75,false,Some(this),&[v_fail_63]))?};
let _=c.method(c.get(this,S("device"))?,S("addEventListener"),&[S("inputreport"),c.val(v_listener_64)])?;
{let result=match (||->Result<Flow,V>{{

let _=c.method(c.method(c.get(this,S("device"))?,S("sendReport"),&[c.load("m_ajazz_aj200p",super::m_ajazz_aj200p::init,"AJ200P_OUTPUT_REPORT_ID")?,c.get(c.method(c.global("Uint8Array"),S("from"),&[c.val(v_body_57)])?,S("buffer"))?])?,S("catch"),&[c.val(v_fail_63)])?;
}Ok(Flow::Next)})(){Err(caught)=>(||->Result<Flow,V>{let v_error_76=Cell::new(U);store(&v_error_76,caught);{

let _=c.call(c.val(v_fail_63),U,&[v_error_76.get()])?;
}Ok(Flow::Next)})(),other=>other};match result? {Flow::Next=>{},Flow::Return(v)=>{return Ok(v);},Flow::Break=>{unreachable!();},Flow::Continue=>{unreachable!();}}}
}
Ok(U)
}
// AjazzAj200pHidClient_exchange @ 86
fn v_AjazzAj200pHidClient_exchange_53(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_command_54=c.slot(U);
let v_payload_55=Cell::new(U);
c.assign(v_command_54,arg(args,0));
let v_v_56=arg(args,1);store(&v_payload_55,if v_v_56.undef(){c.list(&[])}else{v_v_56});
{
let v_body_57=c.slot(U);
c.assign(v_body_57,c.call(c.load("m_ajazz_aj200p",super::m_ajazz_aj200p::init,"aj200pEncode")?,U,&[c.val(v_command_54),v_payload_55.get()])?);
return Ok(c.new_(c.global("Promise"),&[c.func(v_callback_58,false,Some(this),&[v_command_54,v_body_57])])?);
}
Ok(U)
}
// AjazzAj200pHidClient_info @ 129
fn v_AjazzAj200pHidClient_info_77(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_info_78=Cell::new(U);
store(&v_info_78,c.call(c.load("m_ajazz_aj200p",super::m_ajazz_aj200p::init,"aj200pDecodeInfo")?,U,&[c.wait(c.method(this,S("exchange"),&[c.get(c.load("m_ajazz_aj200p",super::m_ajazz_aj200p::init,"AJ200P_COMMAND")?,S("info"))?])?)?])?);
let _={let obj=this;let key=S("wireless");c.set(obj,key,c.get(v_info_78.get(),S("wireless"))?)?};
return Ok(v_info_78.get());
}
Ok(U)
}
// AjazzAj200pHidClient_settings @ 134
fn v_AjazzAj200pHidClient_settings_79(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_data_80=Cell::new(U);
store(&v_data_80,c.wait(c.method(this,S("exchange"),&[c.get(c.load("m_ajazz_aj200p",super::m_ajazz_aj200p::init,"AJ200P_COMMAND")?,S("settings"))?])?)?);
if c.truth(B(!c.eq(c.get(v_data_80.get(),S("length"))?,c.call(c.load("m_ajazz_aj200p_products",super::m_ajazz_aj200p_products::init,"aj200pSettingsLength")?,U,&[c.get(this,S("product"))?])?))){return Err(c.new_(c.global("Error"),&[S("The settings layout does not match this AJ200 AI model.")])?);}
return Ok(c.call(c.load("m_ajazz_aj200p",super::m_ajazz_aj200p::init,"aj200pDecodeSettings")?,U,&[v_data_80.get()])?);
}
Ok(U)
}
// AjazzAj200pHidClient_dpiTable @ 140
fn v_AjazzAj200pHidClient_dpiTable_81(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_data_82=Cell::new(U);
store(&v_data_82,c.wait(c.method(this,S("exchange"),&[c.get(c.load("m_ajazz_aj200p",super::m_ajazz_aj200p::init,"AJ200P_COMMAND")?,S("dpi"))?])?)?);
if c.truth(B(!c.eq(c.get(v_data_82.get(),S("length"))?,{if c.truth(B(c.eq(c.get(c.get(this,S("product"))?,S("sensor"))?,S("PAW3955")))){D(64.0)}else{D(48.0)}}))){return Err(c.new_(c.global("Error"),&[S("The DPI layout does not match this AJ200 AI sensor.")])?);}
return Ok(v_data_82.get());
}
Ok(U)
}
// AjazzAj200pHidClient_keyTable @ 146
fn v_AjazzAj200pHidClient_keyTable_83(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_data_84=Cell::new(U);
store(&v_data_84,c.wait(c.method(this,S("exchange"),&[c.get(c.load("m_ajazz_aj200p",super::m_ajazz_aj200p::init,"AJ200P_COMMAND")?,S("keys"))?])?)?);
let _=c.call(c.load("m_ajazz_aj200p",super::m_ajazz_aj200p::init,"aj200pDecodeKeys")?,U,&[v_data_84.get()])?;
if c.truth({let left=c.get(c.get(this,S("product"))?,S("flywheel"))?;if c.truth(left){B(!c.eq(c.get(v_data_84.get(),S("length"))?,D(33.0)))}else{left}}){return Err(c.new_(c.global("Error"),&[S("The AJ200 AI flywheel key map is incomplete.")])?);}
return Ok(v_data_84.get());
}
Ok(U)
}
// callback @ 154
fn v_callback_86(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_action_87=Cell::new(U);
store(&v_action_87,arg(args,0));
{
let v_type_88=Cell::new(U);
store(&v_type_88,c.get(c.get(v_action_87.get(),S("binding"))?,D(0.0))?);
return Ok({let left={let left=B(!c.eq(v_type_88.get(),D(7.0)));if !c.truth(left){B(c.eq(c.get(c.get(v_action_87.get(),S("binding"))?,D(1.0))?,D(0.0)))}else{left}};if !c.truth(left){c.method(c.get(this,S("supportedPollingRates"))?,S("includes"),&[{let left=c.call(c.load("m_ajazz_aj200p",super::m_ajazz_aj200p::init,"aj200pDecodeRate")?,U,&[c.get(c.get(v_action_87.get(),S("binding"))?,D(1.0))?])?;if left.nil(){D(-c.num(D(1.0)))}else{left}}])?}else{left}});
}
Ok(U)
}
// AjazzAj200pHidClient_actions @ 153
fn v_AjazzAj200pHidClient_actions_85(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.method(c.load("m_ajazz_aj200p",super::m_ajazz_aj200p::init,"AJ200P_ACTIONS")?,S("filter"),&[c.func(v_callback_86,false,Some(this),&[])])?);
}
Ok(U)
}
// AjazzAj200pHidClient_beginEdit @ 161
fn v_AjazzAj200pHidClient_beginEdit_89(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_info_90=Cell::new(U);
store(&v_info_90,c.wait(c.method(this,S("info"),&[])?)?);
if c.truth({let left=B(!c.eq(c.get(this,S("knownProfile"))?,Null));if c.truth(left){B(!c.eq(c.get(v_info_90.get(),S("profile"))?,c.get(this,S("knownProfile"))?))}else{left}}){{

return Err(c.new_(c.global("Error"),&[S("The onboard profile changed. Refresh the mouse before applying edits.")])?);
}}
return Ok(c.get(v_info_90.get(),S("profile"))?);
}
Ok(U)
}
// AjazzAj200pHidClient_checkProfile @ 168
fn v_AjazzAj200pHidClient_checkProfile_91(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_profile_92=Cell::new(U);
store(&v_profile_92,arg(args,0));
{

if c.truth(B(!c.eq(c.get(c.wait(c.method(this,S("info"),&[])?)?,S("profile"))?,v_profile_92.get()))){return Err(c.new_(c.global("Error"),&[S("The onboard profile changed during the operation. Refresh the mouse.")])?);}
}
Ok(U)
}
// AjazzAj200pHidClient_writeBlock @ 172
fn v_AjazzAj200pHidClient_writeBlock_93(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_command_94=Cell::new(U);
let v_read_95=Cell::new(U);
let v_data_96=Cell::new(U);
let v_profile_97=Cell::new(U);
store(&v_command_94,arg(args,0));
store(&v_read_95,arg(args,1));
store(&v_data_96,arg(args,2));
store(&v_profile_97,arg(args,3));
{
let v_actual_98=Cell::new(U);
let _=c.wait(c.method(this,S("checkProfile"),&[v_profile_97.get()])?)?;
let _=c.wait(c.method(this,S("exchange"),&[v_command_94.get(),v_data_96.get()])?)?;
let _=c.wait(c.call(c.load("m_drivers_ajazz_aj200p_hid",super::m_drivers_ajazz_aj200p_hid::init,"pause")?,U,&[c.get(this,S("settleAfterWriteMs"))?])?)?;
let _=c.wait(c.method(this,S("checkProfile"),&[v_profile_97.get()])?)?;
store(&v_actual_98,c.wait(c.method(this,S("exchange"),&[v_read_95.get()])?)?);
if c.truth(B(!c.truth(c.call(c.load("m_drivers_ajazz_aj200p_hid",super::m_drivers_ajazz_aj200p_hid::init,"equal")?,U,&[v_actual_98.get(),v_data_96.get()])?))){return Err(c.new_(c.global("Error"),&[S("The AJ200P did not keep the new setting; read-back differed.")])?);}
let _=c.wait(c.method(this,S("checkProfile"),&[v_profile_97.get()])?)?;
}
Ok(U)
}
// callback @ 185
fn v_callback_101(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_patch_100=caps[0];


{
let v_profile_102=Cell::new(U);
let v_current_103=Cell::new(U);
let v_next_104=Cell::new(U);
store(&v_profile_102,c.wait(c.method(this,S("beginEdit"),&[])?)?);
store(&v_current_103,c.wait(c.method(this,S("settings"),&[])?)?);
store(&v_next_104,c.method(c.get(v_current_103.get(),S("raw"))?,S("slice"),&[])?);
let _=c.call(c.val(v_patch_100),U,&[v_next_104.get(),v_current_103.get(),c.get(c.wait(c.method(this,S("info"),&[])?)?,S("wireless"))?])?;
let _=c.call(c.load("m_ajazz_aj200p",super::m_ajazz_aj200p::init,"aj200pDecodeSettings")?,U,&[v_next_104.get()])?;
if c.truth(B(!c.truth(c.call(c.load("m_drivers_ajazz_aj200p_hid",super::m_drivers_ajazz_aj200p_hid::init,"equal")?,U,&[v_next_104.get(),c.get(v_current_103.get(),S("raw"))?])?))){let _=c.wait(c.method(this,S("writeBlock"),&[c.get(c.load("m_ajazz_aj200p",super::m_ajazz_aj200p::init,"AJ200P_COMMAND")?,S("setSettings"))?,c.get(c.load("m_ajazz_aj200p",super::m_ajazz_aj200p::init,"AJ200P_COMMAND")?,S("settings"))?,v_next_104.get(),v_profile_102.get()])?)?;}else{let _=c.wait(c.method(this,S("checkProfile"),&[v_profile_102.get()])?)?;}
}
Ok(U)
}
// AjazzAj200pHidClient_updateSettings @ 184
fn v_AjazzAj200pHidClient_updateSettings_99(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_patch_100=c.slot(U);
c.assign(v_patch_100,arg(args,0));
{

return Ok(c.method(this,S("transaction"),&[c.func(v_callback_101,true,Some(this),&[v_patch_100])])?);
}
Ok(U)
}
// callback @ 260
fn v_callback_118(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_stage_119=Cell::new(U);
store(&v_stage_119,arg(args,0));
Ok(c.get(v_stage_119.get(),S("x"))?)
}
// callback @ 261
fn v_callback_120(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_stage_121=Cell::new(U);
store(&v_stage_121,arg(args,0));
Ok(c.get(v_stage_121.get(),S("y"))?)
}
// callback @ 262
fn v_callback_122(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_stage_123=Cell::new(U);
store(&v_stage_123,arg(args,0));
Ok(c.get(v_stage_123.get(),S("color"))?)
}
// callback @ 267
fn v_callback_124(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_code_125=Cell::new(U);
store(&v_code_125,arg(args,0));
Ok(c.get(c.load("m_drivers_ajazz_aj200p_hid",super::m_drivers_ajazz_aj200p_hid::init,"LODS")?,v_code_125.get())?)
}
// callback @ 273
fn v_callback_126(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_keys_112=caps[0];
let v_name_127=Cell::new(U);
let v_i_128=Cell::new(U);
store(&v_name_127,arg(args,0));
store(&v_i_128,arg(args,1));
Ok(c.list(&[v_name_127.get(),c.call(c.load("m_ajazz_aj200p",super::m_ajazz_aj200p::init,"aj200pBindingLabel")?,U,&[c.get(c.val(v_keys_112),c.get(c.load("m_ajazz_aj200p",super::m_ajazz_aj200p::init,"AJ200P_BUTTON_SLOTS")?,v_i_128.get())?)?])?]))
}
// callback @ 277
fn v_callback_129(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_action_130=Cell::new(U);
store(&v_action_130,arg(args,0));
Ok(c.get(v_action_130.get(),S("label"))?)
}
// callback @ 198
fn v_callback_106(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

{let v_attempt_108=Cell::new(U);store(&v_attempt_108,D(0.0));'v_loop_107: while c.truth(B(c.cmp(v_attempt_108.get(),D(2.0))<0.0)){c.step()?;'v_loop_107_next: {{
let v_info_109=Cell::new(U);
let v_config_110=Cell::new(U);
let v_dpi_111=Cell::new(U);
let v_keys_112=c.slot(U);
let v_lighting_113=Cell::new(U);
store(&v_info_109,c.wait(c.method(this,S("info"),&[])?)?);
store(&v_config_110,c.wait(c.method(this,S("settings"),&[])?)?);
store(&v_dpi_111,c.method(c.call(c.load("m_ajazz_aj200p",super::m_ajazz_aj200p::init,"aj200pDecodeDpi")?,U,&[c.wait(c.method(this,S("dpiTable"),&[])?)?])?,S("slice"),&[D(0.0),c.get(v_config_110.get(),S("count"))?])?);
c.assign(v_keys_112,c.call(c.load("m_ajazz_aj200p",super::m_ajazz_aj200p::init,"aj200pDecodeKeys")?,U,&[c.wait(c.method(this,S("keyTable"),&[])?)?])?);
if c.truth(B(!c.eq(c.get(c.wait(c.method(this,S("info"),&[])?)?,S("profile"))?,c.get(v_info_109.get(),S("profile"))?))){break 'v_loop_107_next;}
{'v_loop_114: for elem in c.items(v_dpi_111.get())?{c.step()?;let v_stage_115=Cell::new(U);store(&v_stage_115,elem);'v_loop_114_next: {{

let _=c.method(this,S("validateDpi"),&[c.get(v_stage_115.get(),S("x"))?])?;
let _=c.method(this,S("validateDpi"),&[c.get(v_stage_115.get(),S("y"))?])?;
}}}}
let _={let obj=this;let key=S("knownProfile");c.set(obj,key,c.get(v_info_109.get(),S("profile"))?)?};
store(&v_lighting_113,c.method(this,S("lighting"),&[v_config_110.get()])?);
return Ok(c.obj(&[(S("brand"),S("AJAZZ")),
(S("name"),c.get(c.get(this,S("product"))?,S("name"))?),
(S("ui"),c.obj(&[(S("family"),S("ajazz-aj200p")),
(S("settingsReady"),B(true)),
(S("valuesVerified"),B(true)),
(S("showAdvancedSection"),B(true)),
(S("hideSignalCard"),B(true)),
(S("hideUnsupportedPollingRates"),B(true)),
(S("hideRippleControl"),B(true)),
(S("hideAdvancedLighting"),B(true)),
(S("sleepNote"),S("Saving this timeout also sets deep sleep to one minute later.")),
(S("statusNote"),{if c.truth({let left=c.get(c.get(this,S("product"))?,S("hiddenActionsAnalyzed"))?;if c.truth(left){B(c.eq(c.get(v_info_109.get(),S("mouseVersion"))?,S("3.3.13")))}else{left}}){U}else{S("Profile and polling-rate button actions are experimental on this model and firmware; hardware behavior is unverified.")}}),
(S("dpiStageEditor"),c.obj(&[(S("maxStages"),D(8.0)),
(S("countEditable"),B(true)),
(S("minDpi"),c.get(c.get(this,S("product"))?,S("minDpi"))?),
(S("maxDpi"),c.get(c.get(this,S("product"))?,S("maxDpi"))?),
(S("stepDpi"),c.get(c.get(this,S("product"))?,S("stepDpi"))?)]))])),
(S("batteryPercent"),c.get(v_info_109.get(),S("battery"))?),
(S("batteryState"),{if c.truth(B(c.eq(c.get(v_info_109.get(),S("battery"))?,Null))){S("Unknown")}else{{if c.truth(B(c.eq(c.get(v_info_109.get(),S("battery"))?,D(100.0)))){S("Full")}else{{if c.truth(c.get(v_info_109.get(),S("charging"))?){S("Charging")}else{S("Discharging")}}}}}}),
(S("connectionType"),{if c.truth(c.get(v_info_109.get(),S("wireless"))?){S("Wireless")}else{S("Wired")}}),
(S("connectionDetail"),{if c.truth(c.get(v_info_109.get(),S("wireless"))?){S("2.4 GHz receiver")}else{S("Wired USB")}}),
(S("firmware"),c.list(&{let mut v_v_116=Vec::new();v_v_116.push(c.concat(&[S("Mouse "),c.get(v_info_109.get(),S("mouseVersion"))?,S("")]));v_v_116.extend(c.items({if c.truth('v_opt_117: {c.get({let optional=c.method(c.load("m_ajazz_aj200p_products",super::m_ajazz_aj200p_products::init,"AJ200P_PRODUCTS")?,S("get"),&[c.get(c.get(this,S("device"))?,S("productId"))?])?;if optional.nil(){break 'v_opt_117 U;}optional},S("wired"))?}){c.list(&[])}else{c.list(&[c.concat(&[S("Receiver "),c.get(v_info_109.get(),S("receiverVersion"))?,S("")])])}})?);v_v_116})),
(S("deviceMode"),S("Onboard")),
(S("activeProfile"),c.get(v_info_109.get(),S("profile"))?),
(S("profileCount"),D(5.0)),
(S("dpi"),c.get(c.get(v_dpi_111.get(),c.get(v_config_110.get(),S("active"))?)?,S("x"))?),
(S("dpiY"),c.get(c.get(v_dpi_111.get(),c.get(v_config_110.get(),S("active"))?)?,S("y"))?),
(S("supportsSeparateDpiAxes"),B(true)),
(S("dpiStages"),c.method(v_dpi_111.get(),S("map"),&[c.func(v_callback_118,false,Some(this),&[])])?),
(S("dpiStagesY"),c.method(v_dpi_111.get(),S("map"),&[c.func(v_callback_120,false,Some(this),&[])])?),
(S("dpiStageColors"),c.method(v_dpi_111.get(),S("map"),&[c.func(v_callback_122,false,Some(this),&[])])?),
(S("activeDpiStage"),c.get(v_config_110.get(),S("active"))?),
(S("pollingRateHz"),{let left={if c.truth(c.get(v_info_109.get(),S("wireless"))?){c.get(v_config_110.get(),S("wirelessRate"))?}else{c.get(v_config_110.get(),S("wiredRate"))?}};if left.nil(){D(0.0)}else{left}}),
(S("supportedPollingRates"),c.get(this,S("supportedPollingRates"))?),
(S("liftOffDistance"),{if c.truth(c.method(c.get(c.get(this,S("product"))?,S("lodCodes"))?,S("includes"),&[c.get(v_config_110.get(),S("lod"))?])?){c.get(c.load("m_drivers_ajazz_aj200p_hid",super::m_drivers_ajazz_aj200p_hid::init,"LODS")?,c.get(v_config_110.get(),S("lod"))?)?}else{Null}}),
(S("supportedLiftOffDistances"),c.method(c.get(c.get(this,S("product"))?,S("lodCodes"))?,S("map"),&[c.func(v_callback_124,false,Some(this),&[])])?),
(S("debounceMs"),c.get(v_config_110.get(),S("debounce"))?),
(S("motionSync"),c.get(v_config_110.get(),S("motionSync"))?),
(S("angleSnapping"),c.get(v_config_110.get(),S("angleSnapping"))?),
(S("performanceMode"),c.get(v_config_110.get(),S("performanceMode"))?),
(S("sleepTimeout"),c.get(v_config_110.get(),S("sleepSeconds"))?),
(S("buttonMappings"),c.method(c.global("Object"),S("fromEntries"),&[c.method(c.get(this,S("buttonNames"))?,S("map"),&[c.func(v_callback_126,false,Some(this),&[v_keys_112])])?])?),
(S("buttonOptions"),c.method(c.method(this,S("actions"),&[])?,S("map"),&[c.func(v_callback_129,false,Some(this),&[])])?),
(S("lighting"),v_lighting_113.get())]));
}}let _={let old=v_attempt_108.get();let new=c.add(old,D(1.0));store(&v_attempt_108,new);old};}}
return Err(c.new_(c.global("Error"),&[S("The onboard profile kept changing while reading. Refresh the mouse.")])?);
}
Ok(U)
}
// AjazzAj200pHidClient_readStatus @ 197
fn v_AjazzAj200pHidClient_readStatus_105(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.method(this,S("transaction"),&[c.func(v_callback_106,true,Some(this),&[])])?);
}
Ok(U)
}
// AjazzAj200pHidClient_lighting @ 284
fn v_AjazzAj200pHidClient_lighting_131(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_config_132=Cell::new(U);
store(&v_config_132,arg(args,0));
{

return Ok(c.obj(&[(S("zone"),S("DPI indicator")),
(S("modes"),c.list(&{let mut v_v_133=Vec::new();v_v_133.extend(c.items(c.load("m_drivers_ajazz_aj200p_hid",super::m_drivers_ajazz_aj200p_hid::init,"MODES")?)?);v_v_133})),
(S("mode"),{let left=c.get(c.load("m_drivers_ajazz_aj200p_hid",super::m_drivers_ajazz_aj200p_hid::init,"MODES")?,c.get(v_config_132.get(),S("effect"))?)?;if left.nil(){Null}else{left}}),
(S("color"),c.get(v_config_132.get(),S("color"))?),
(S("color2"),Null),
(S("colorModes"),c.list(&[S("Static"),S("Breathing single")])),
(S("dualColorModes"),c.list(&[])),
(S("reactiveModes"),c.list(&[S("Breathing single")])),
(S("speeds"),c.list(&[D(1.0),D(2.0),D(3.0),D(4.0),D(5.0)])),
(S("speed"),c.get(v_config_132.get(),S("speed"))?),
(S("brightness"),c.method(c.global("Math"),S("round"),&[D(c.num(D(c.num(c.get(v_config_132.get(),S("brightness"))?)*c.num(D(100.0))))/c.num(D(255.0)))])?),
(S("brightnessLevels"),c.list(&[D(0.0),D(20.0),D(40.0),D(60.0),D(80.0),D(100.0)]))]));
}
Ok(U)
}
// callback @ 302
fn v_callback_136(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_profile_135=caps[0];


{

let _=c.wait(c.method(this,S("exchange"),&[c.get(c.load("m_ajazz_aj200p",super::m_ajazz_aj200p::init,"AJ200P_COMMAND")?,S("profile"))?,c.list(&[D(c.num(c.val(v_profile_135))-c.num(D(1.0)))])])?)?;
let _=c.wait(c.call(c.load("m_drivers_ajazz_aj200p_hid",super::m_drivers_ajazz_aj200p_hid::init,"pause")?,U,&[c.get(this,S("settleAfterWriteMs"))?])?)?;
let _=c.wait(c.method(this,S("checkProfile"),&[c.val(v_profile_135)])?)?;
let _={let obj=this;let key=S("knownProfile");c.set(obj,key,c.val(v_profile_135))?};
return Ok(c.val(v_profile_135));
}
Ok(U)
}
// AjazzAj200pHidClient_setProfile @ 300
fn v_AjazzAj200pHidClient_setProfile_134(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_profile_135=c.slot(U);
c.assign(v_profile_135,arg(args,0));
{

let _=c.call(c.load("m_ajazz_aj200p",super::m_ajazz_aj200p::init,"aj200pInteger")?,U,&[c.val(v_profile_135),D(1.0),D(5.0),S("Onboard profile")])?;
return Ok(c.method(this,S("transaction"),&[c.func(v_callback_136,true,Some(this),&[v_profile_135])])?);
}
Ok(U)
}
// callback @ 318
fn v_callback_147(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_action_139=caps[0];
let v_candidate_148=Cell::new(U);
store(&v_candidate_148,arg(args,0));
Ok(B(c.eq(c.get(v_candidate_148.get(),S("label"))?,c.val(v_action_139))))
}
// callback @ 325
fn v_callback_149(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_decoded_146=caps[0];
let v__name_150=Cell::new(U);
let v_i_151=Cell::new(U);
store(&v__name_150,arg(args,0));
store(&v_i_151,arg(args,1));
Ok({let left=B(c.eq(c.get(c.get(c.val(v_decoded_146),c.get(c.load("m_ajazz_aj200p",super::m_ajazz_aj200p::init,"AJ200P_BUTTON_SLOTS")?,v_i_151.get())?)?,D(0.0))?,D(1.0)));if c.truth(left){B(!c.eq(D((c.int(c.get(c.get(c.val(v_decoded_146),c.get(c.load("m_ajazz_aj200p",super::m_ajazz_aj200p::init,"AJ200P_BUTTON_SLOTS")?,v_i_151.get())?)?,D(1.0))?)&c.int(D(1.0)))as f64),D(0.0)))}else{left}})
}
// callback @ 315
fn v_callback_142(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_action_139=caps[0];
let v_binding_141=caps[1];
let v_index_140=caps[2];


{
let v_profile_143=Cell::new(U);
let v_keys_144=Cell::new(U);
let v_next_145=Cell::new(U);
let v_decoded_146=c.slot(U);
store(&v_profile_143,c.wait(c.method(this,S("beginEdit"),&[])?)?);
let _=c.wait(c.method(this,S("info"),&[])?)?;
if c.truth(B(!c.truth(c.method(c.method(this,S("actions"),&[])?,S("some"),&[c.func(v_callback_147,false,Some(this),&[v_action_139])])?))){return Err(c.new_(c.global("Error"),&[S("This polling-rate action exceeds the current connection's supported rates.")])?);}
store(&v_keys_144,c.wait(c.method(this,S("keyTable"),&[])?)?);
store(&v_next_145,c.method(v_keys_144.get(),S("slice"),&[])?);
let _=c.method(v_next_145.get(),S("set"),&[c.val(v_binding_141),D(c.num(c.get(c.load("m_ajazz_aj200p",super::m_ajazz_aj200p::init,"AJ200P_BUTTON_SLOTS")?,c.val(v_index_140))?)*c.num(D(3.0)))])?;
c.assign(v_decoded_146,c.call(c.load("m_ajazz_aj200p",super::m_ajazz_aj200p::init,"aj200pDecodeKeys")?,U,&[v_next_145.get()])?);
if c.truth(B(!c.truth(c.method(c.get(this,S("buttonNames"))?,S("some"),&[c.func(v_callback_149,false,Some(this),&[v_decoded_146])])?))){return Err(c.new_(c.global("Error"),&[S("Keep a left-click action on at least one button.")])?);}
if c.truth(B(!c.truth(c.call(c.load("m_drivers_ajazz_aj200p_hid",super::m_drivers_ajazz_aj200p_hid::init,"equal")?,U,&[v_next_145.get(),v_keys_144.get()])?))){let _=c.wait(c.method(this,S("writeBlock"),&[c.get(c.load("m_ajazz_aj200p",super::m_ajazz_aj200p::init,"AJ200P_COMMAND")?,S("setKeys"))?,c.get(c.load("m_ajazz_aj200p",super::m_ajazz_aj200p::init,"AJ200P_COMMAND")?,S("keys"))?,v_next_145.get(),v_profile_143.get()])?)?;}
}
Ok(U)
}
// AjazzAj200pHidClient_setButtonMapping @ 310
fn v_AjazzAj200pHidClient_setButtonMapping_137(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_button_138=Cell::new(U);
let v_action_139=c.slot(U);
store(&v_button_138,arg(args,0));
c.assign(v_action_139,arg(args,1));
{
let v_index_140=c.slot(U);
let v_binding_141=c.slot(U);
c.assign(v_index_140,c.method(c.get(this,S("buttonNames"))?,S("indexOf"),&[v_button_138.get()])?);
c.assign(v_binding_141,c.call(c.load("m_ajazz_aj200p",super::m_ajazz_aj200p::init,"aj200pFindAction")?,U,&[c.val(v_action_139)])?);
if c.truth({let left=B(c.cmp(c.val(v_index_140),D(0.0))<0.0);if !c.truth(left){B(!c.truth(c.val(v_binding_141)))}else{left}}){return Err(c.new_(c.global("RangeError"),&[S("Unknown AJ200P button or action.")])?);}
return Ok(c.method(this,S("transaction"),&[c.func(v_callback_142,true,Some(this),&[v_action_139,v_binding_141,v_index_140])])?);
}
Ok(U)
}
// callback @ 334
fn v_callback_155(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_hz_153=caps[0];
let v_code_154=caps[1];
let v_raw_156=Cell::new(U);
let v__config_157=Cell::new(U);
let v_wireless_158=Cell::new(U);
store(&v_raw_156,arg(args,0));
store(&v__config_157,arg(args,1));
store(&v_wireless_158,arg(args,2));
{

if c.truth(B(!c.truth(c.method({if c.truth(v_wireless_158.get()){c.get(c.get(this,S("product"))?,S("wirelessRates"))?}else{c.get(c.get(this,S("product"))?,S("wiredRates"))?}},S("includes"),&[c.val(v_hz_153)])?))){return Err(c.new_(c.global("RangeError"),&[S("This model does not support that polling rate on this connection.")])?);}
let _={let obj=v_raw_156.get();let key={if c.truth(v_wireless_158.get()){D(0.0)}else{D(1.0)}};c.set(obj,key,c.val(v_code_154))?};
}
Ok(U)
}
// AjazzAj200pHidClient_setPollingRate @ 332
fn v_AjazzAj200pHidClient_setPollingRate_152(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_hz_153=c.slot(U);
c.assign(v_hz_153,arg(args,0));
{
let v_code_154=c.slot(U);
c.assign(v_code_154,c.call(c.load("m_ajazz_aj200p",super::m_ajazz_aj200p::init,"aj200pEncodeRate")?,U,&[c.val(v_hz_153)])?);
let _=c.wait(c.method(this,S("updateSettings"),&[c.func(v_callback_155,false,Some(this),&[v_hz_153,v_code_154])])?)?;
return Ok(c.val(v_hz_153));
}
Ok(U)
}
// callback @ 342
fn v_callback_161(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_stage_160=caps[0];
let v_raw_162=Cell::new(U);
let v_config_163=Cell::new(U);
store(&v_raw_162,arg(args,0));
store(&v_config_163,arg(args,1));
{

let _={let obj=v_raw_162.get();let key=D(3.0);c.set(obj,key,c.call(c.load("m_ajazz_aj200p",super::m_ajazz_aj200p::init,"aj200pInteger")?,U,&[c.val(v_stage_160),D(0.0),D(c.num(c.get(v_config_163.get(),S("count"))?)-c.num(D(1.0))),S("DPI stage")])?)?};
}
Ok(U)
}
// AjazzAj200pHidClient_setActiveDpiStage @ 341
fn v_AjazzAj200pHidClient_setActiveDpiStage_159(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_stage_160=c.slot(U);
c.assign(v_stage_160,arg(args,0));
{

let _=c.wait(c.method(this,S("updateSettings"),&[c.func(v_callback_161,false,Some(this),&[v_stage_160])])?)?;
return Ok(c.val(v_stage_160));
}
Ok(U)
}
// callback @ 349
fn v_callback_166(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_count_165=caps[0];


{
let v_profile_167=Cell::new(U);
let v_config_168=Cell::new(U);
let v_data_169=Cell::new(U);
let v_table_170=Cell::new(U);
let v_initialized_171=Cell::new(U);
let v_next_172=Cell::new(U);
store(&v_profile_167,c.wait(c.method(this,S("beginEdit"),&[])?)?);
store(&v_config_168,c.wait(c.method(this,S("settings"),&[])?)?);
store(&v_data_169,c.wait(c.method(this,S("dpiTable"),&[])?)?);
store(&v_table_170,c.call(c.load("m_ajazz_aj200p",super::m_ajazz_aj200p::init,"aj200pDecodeDpi")?,U,&[v_data_169.get()])?);
store(&v_initialized_171,v_data_169.get());
{let v_stage_174=Cell::new(U);store(&v_stage_174,D(0.0));'v_loop_173: while c.truth(B(c.cmp(v_stage_174.get(),c.val(v_count_165))<0.0)){c.step()?;'v_loop_173_next: {{

{let result=match (||->Result<Flow,V>{{

let _=c.method(this,S("validateDpi"),&[c.get(c.get(v_table_170.get(),v_stage_174.get())?,S("x"))?])?;
let _=c.method(this,S("validateDpi"),&[c.get(c.get(v_table_170.get(),v_stage_174.get())?,S("y"))?])?;
}Ok(Flow::Next)})(){Err(caught)=>(||->Result<Flow,V>{let v_error_175=Cell::new(U);store(&v_error_175,caught);{

if c.truth(B(c.cmp(v_stage_174.get(),c.get(v_config_168.get(),S("count"))?)<0.0)){return Err(v_error_175.get());}
let _={store(&v_initialized_171,c.call(c.load("m_ajazz_aj200p",super::m_ajazz_aj200p::init,"aj200pPatchDpi")?,U,&[v_initialized_171.get(),v_stage_174.get(),c.get(v_table_170.get(),D(c.num(c.get(v_config_168.get(),S("count"))?)-c.num(D(1.0))))?])?)};
}Ok(Flow::Next)})(),other=>other};match result? {Flow::Next=>{},Flow::Return(v)=>{return Ok(v);},Flow::Break=>{break 'v_loop_173;},Flow::Continue=>{break 'v_loop_173_next;}}}
}}let _={let old=v_stage_174.get();let new=c.add(old,D(1.0));store(&v_stage_174,new);old};}}
if c.truth(B(!c.truth(c.call(c.load("m_drivers_ajazz_aj200p_hid",super::m_drivers_ajazz_aj200p_hid::init,"equal")?,U,&[v_initialized_171.get(),v_data_169.get()])?))){let _=c.wait(c.method(this,S("writeBlock"),&[c.get(c.load("m_ajazz_aj200p",super::m_ajazz_aj200p::init,"AJ200P_COMMAND")?,S("setDpi"))?,c.get(c.load("m_ajazz_aj200p",super::m_ajazz_aj200p::init,"AJ200P_COMMAND")?,S("dpi"))?,v_initialized_171.get(),v_profile_167.get()])?)?;}
store(&v_next_172,c.method(c.get(v_config_168.get(),S("raw"))?,S("slice"),&[])?);
let _={let obj=v_next_172.get();let key=D(2.0);c.set(obj,key,c.val(v_count_165))?};
let _={let obj=v_next_172.get();let key=D(3.0);c.set(obj,key,c.method(c.global("Math"),S("min"),&[c.get(v_config_168.get(),S("active"))?,D(c.num(c.val(v_count_165))-c.num(D(1.0)))])?)?};
if c.truth(B(!c.truth(c.call(c.load("m_drivers_ajazz_aj200p_hid",super::m_drivers_ajazz_aj200p_hid::init,"equal")?,U,&[v_next_172.get(),c.get(v_config_168.get(),S("raw"))?])?))){{

{let result=match (||->Result<Flow,V>{{

let _=c.wait(c.method(this,S("writeBlock"),&[c.get(c.load("m_ajazz_aj200p",super::m_ajazz_aj200p::init,"AJ200P_COMMAND")?,S("setSettings"))?,c.get(c.load("m_ajazz_aj200p",super::m_ajazz_aj200p::init,"AJ200P_COMMAND")?,S("settings"))?,v_next_172.get(),v_profile_167.get()])?)?;
}Ok(Flow::Next)})(){Err(caught)=>(||->Result<Flow,V>{let v_error_176=Cell::new(U);store(&v_error_176,caught);{

if c.truth(B(!c.truth(c.call(c.load("m_drivers_ajazz_aj200p_hid",super::m_drivers_ajazz_aj200p_hid::init,"equal")?,U,&[v_initialized_171.get(),v_data_169.get()])?))){{

return Err(c.new_(c.global("Error"),&[S("The DPI table was updated, but the stage count could not be verified. Refresh the mouse before retrying."),c.obj(&[(S("cause"),v_error_176.get())])])?);
}}
return Err(v_error_176.get());
}Ok(Flow::Next)})(),other=>other};match result? {Flow::Next=>{},Flow::Return(v)=>{return Ok(v);},Flow::Break=>{unreachable!();},Flow::Continue=>{unreachable!();}}}
}}
return Ok(c.val(v_count_165));
}
Ok(U)
}
// AjazzAj200pHidClient_setDpiStageCount @ 347
fn v_AjazzAj200pHidClient_setDpiStageCount_164(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_count_165=c.slot(U);
c.assign(v_count_165,arg(args,0));
{

let _=c.call(c.load("m_ajazz_aj200p",super::m_ajazz_aj200p::init,"aj200pInteger")?,U,&[c.val(v_count_165),D(1.0),D(8.0),S("DPI stage count")])?;
return Ok(c.method(this,S("transaction"),&[c.func(v_callback_166,true,Some(this),&[v_count_165])])?);
}
Ok(U)
}
// callback @ 393
fn v_callback_182(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_stage_178=caps[0];
let v_axesTogether_180=caps[1];
let v_patch_179=caps[2];


{
let v_profile_183=Cell::new(U);
let v_config_184=Cell::new(U);
let v_index_185=Cell::new(U);
let v_data_186=Cell::new(U);
let v_next_187=Cell::new(U);
store(&v_profile_183,c.wait(c.method(this,S("beginEdit"),&[])?)?);
store(&v_config_184,c.wait(c.method(this,S("settings"),&[])?)?);
store(&v_index_185,{let left=c.val(v_stage_178);if left.nil(){c.get(v_config_184.get(),S("active"))?}else{left}});
let _=c.call(c.load("m_ajazz_aj200p",super::m_ajazz_aj200p::init,"aj200pInteger")?,U,&[v_index_185.get(),D(0.0),D(c.num(c.get(v_config_184.get(),S("count"))?)-c.num(D(1.0))),S("DPI stage")])?;
store(&v_data_186,c.wait(c.method(this,S("dpiTable"),&[])?)?);
store(&v_next_187,c.call(c.load("m_ajazz_aj200p",super::m_ajazz_aj200p::init,"aj200pPatchDpi")?,U,&[v_data_186.get(),v_index_185.get(),{if c.truth(c.val(v_axesTogether_180)){c.obj(&[(S("x"),c.get(c.val(v_patch_179),S("x"))?),
(S("y"),c.get(c.val(v_patch_179),S("x"))?)])}else{c.val(v_patch_179)}}])?);
if c.truth(B(!c.truth(c.call(c.load("m_drivers_ajazz_aj200p_hid",super::m_drivers_ajazz_aj200p_hid::init,"equal")?,U,&[v_next_187.get(),v_data_186.get()])?))){let _=c.wait(c.method(this,S("writeBlock"),&[c.get(c.load("m_ajazz_aj200p",super::m_ajazz_aj200p::init,"AJ200P_COMMAND")?,S("setDpi"))?,c.get(c.load("m_ajazz_aj200p",super::m_ajazz_aj200p::init,"AJ200P_COMMAND")?,S("dpi"))?,v_next_187.get(),v_profile_183.get()])?)?;}
}
Ok(U)
}
// AjazzAj200pHidClient_editDpi @ 386
fn v_AjazzAj200pHidClient_editDpi_177(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_stage_178=c.slot(U);
let v_patch_179=c.slot(U);
let v_axesTogether_180=c.slot(U);
c.assign(v_stage_178,arg(args,0));
c.assign(v_patch_179,arg(args,1));
let v_v_181=arg(args,2);c.assign(v_axesTogether_180,if v_v_181.undef(){B(false)}else{v_v_181});
{

if c.truth(B(!c.eq(c.get(c.val(v_patch_179),S("x"))?,U))){let _=c.method(this,S("validateDpi"),&[c.get(c.val(v_patch_179),S("x"))?])?;}
if c.truth(B(!c.eq(c.get(c.val(v_patch_179),S("y"))?,U))){let _=c.method(this,S("validateDpi"),&[c.get(c.val(v_patch_179),S("y"))?])?;}
if c.truth(B(!c.eq(c.get(c.val(v_patch_179),S("color"))?,U))){let _=c.call(c.load("m_ajazz_aj200p",super::m_ajazz_aj200p::init,"aj200pColorBytes")?,U,&[c.get(c.val(v_patch_179),S("color"))?])?;}
return Ok(c.method(this,S("transaction"),&[c.func(v_callback_182,true,Some(this),&[v_stage_178,v_axesTogether_180,v_patch_179])])?);
}
Ok(U)
}
// AjazzAj200pHidClient_setDpi @ 404
fn v_AjazzAj200pHidClient_setDpi_188(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_dpi_189=Cell::new(U);
store(&v_dpi_189,arg(args,0));
{

let _=c.wait(c.method(this,S("editDpi"),&[Null,c.obj(&[(S("x"),v_dpi_189.get())]),B(true)])?)?;
return Ok(v_dpi_189.get());
}
Ok(U)
}
// AjazzAj200pHidClient_setDpiStageValue @ 408
fn v_AjazzAj200pHidClient_setDpiStageValue_190(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_stage_191=Cell::new(U);
let v_dpi_192=Cell::new(U);
store(&v_stage_191,arg(args,0));
store(&v_dpi_192,arg(args,1));
{

let _=c.wait(c.method(this,S("editDpi"),&[v_stage_191.get(),c.obj(&[(S("x"),v_dpi_192.get())]),B(true)])?)?;
return Ok(v_dpi_192.get());
}
Ok(U)
}
// AjazzAj200pHidClient_setDpiStageAxes @ 412
fn v_AjazzAj200pHidClient_setDpiStageAxes_193(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_stage_194=Cell::new(U);
let v_x_195=Cell::new(U);
let v_y_196=Cell::new(U);
store(&v_stage_194,arg(args,0));
store(&v_x_195,arg(args,1));
store(&v_y_196,arg(args,2));
{

let _=c.wait(c.method(this,S("editDpi"),&[v_stage_194.get(),c.obj(&[(S("x"),v_x_195.get()),
(S("y"),v_y_196.get())])])?)?;
}
Ok(U)
}
// AjazzAj200pHidClient_setDpiStageColor @ 415
fn v_AjazzAj200pHidClient_setDpiStageColor_197(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_stage_198=Cell::new(U);
let v_color_199=Cell::new(U);
store(&v_stage_198,arg(args,0));
store(&v_color_199,arg(args,1));
{

let _=c.wait(c.method(this,S("editDpi"),&[v_stage_198.get(),c.obj(&[(S("color"),v_color_199.get())])])?)?;
}
Ok(U)
}
// callback @ 422
fn v_callback_203(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_code_202=caps[0];
let v_raw_204=Cell::new(U);
store(&v_raw_204,arg(args,0));
{

let _={let obj=v_raw_204.get();let key=D(6.0);c.set(obj,key,c.val(v_code_202))?};
}
Ok(U)
}
// AjazzAj200pHidClient_setLiftOffDistance @ 418
fn v_AjazzAj200pHidClient_setLiftOffDistance_200(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_lod_201=Cell::new(U);
store(&v_lod_201,arg(args,0));
{
let v_code_202=c.slot(U);
c.assign(v_code_202,c.method(c.load("m_drivers_ajazz_aj200p_hid",super::m_drivers_ajazz_aj200p_hid::init,"LODS")?,S("indexOf"),&[v_lod_201.get()])?);
if c.truth({let left=B(c.cmp(c.val(v_code_202),D(0.0))<0.0);if !c.truth(left){B(!c.truth(c.method(c.get(c.get(this,S("product"))?,S("lodCodes"))?,S("includes"),&[c.val(v_code_202)])?))}else{left}}){return Err(c.new_(c.global("RangeError"),&[S("Unsupported AJ200P lift-off distance.")])?);}
let _=c.wait(c.method(this,S("updateSettings"),&[c.func(v_callback_203,false,Some(this),&[v_code_202])])?)?;
}
Ok(U)
}
// callback @ 428
fn v_callback_207(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_ms_206=caps[0];
let v_raw_208=Cell::new(U);
store(&v_raw_208,arg(args,0));
{

let _={let obj=v_raw_208.get();let key=D(7.0);c.set(obj,key,c.val(v_ms_206))?};
}
Ok(U)
}
// AjazzAj200pHidClient_setDebounceTime @ 426
fn v_AjazzAj200pHidClient_setDebounceTime_205(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_ms_206=c.slot(U);
c.assign(v_ms_206,arg(args,0));
{

let _=c.call(c.load("m_ajazz_aj200p",super::m_ajazz_aj200p::init,"aj200pInteger")?,U,&[c.val(v_ms_206),D(0.0),D(20.0),S("Debounce time")])?;
let _=c.wait(c.method(this,S("updateSettings"),&[c.func(v_callback_207,false,Some(this),&[v_ms_206])])?)?;
return Ok(c.val(v_ms_206));
}
Ok(U)
}
// callback @ 436
fn v_callback_211(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_enabled_210=caps[0];
let v_raw_212=Cell::new(U);
store(&v_raw_212,arg(args,0));
{

let _={let obj=v_raw_212.get();let key=D(8.0);c.set(obj,key,c.call(c.global("Number"),U,&[c.val(v_enabled_210)])?)?};
}
Ok(U)
}
// AjazzAj200pHidClient_setMotionSync @ 433
fn v_AjazzAj200pHidClient_setMotionSync_209(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_enabled_210=c.slot(U);
c.assign(v_enabled_210,arg(args,0));
{

if c.truth(B(!c.eq(S(c.typeof_(c.val(v_enabled_210))),S("boolean")))){return Err(c.new_(c.global("TypeError"),&[S("Motion Sync must be a boolean.")])?);}
let _=c.wait(c.method(this,S("updateSettings"),&[c.func(v_callback_211,false,Some(this),&[v_enabled_210])])?)?;
return Ok(c.val(v_enabled_210));
}
Ok(U)
}
// callback @ 444
fn v_callback_215(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_enabled_214=caps[0];
let v_raw_216=Cell::new(U);
store(&v_raw_216,arg(args,0));
{

let _={let obj=v_raw_216.get();let key=D(10.0);c.set(obj,key,c.call(c.global("Number"),U,&[c.val(v_enabled_214)])?)?};
}
Ok(U)
}
// AjazzAj200pHidClient_setAngleSnapping @ 441
fn v_AjazzAj200pHidClient_setAngleSnapping_213(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_enabled_214=c.slot(U);
c.assign(v_enabled_214,arg(args,0));
{

if c.truth(B(!c.eq(S(c.typeof_(c.val(v_enabled_214))),S("boolean")))){return Err(c.new_(c.global("TypeError"),&[S("Angle snapping must be a boolean.")])?);}
let _=c.wait(c.method(this,S("updateSettings"),&[c.func(v_callback_215,false,Some(this),&[v_enabled_214])])?)?;
return Ok(c.val(v_enabled_214));
}
Ok(U)
}
// callback @ 452
fn v_callback_219(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_enabled_218=caps[0];
let v_raw_220=Cell::new(U);
let v_config_221=Cell::new(U);
store(&v_raw_220,arg(args,0));
store(&v_config_221,arg(args,1));
{

if c.truth(B(c.eq(c.get(v_config_221.get(),S("performanceMode"))?,Null))){return Err(c.new_(c.global("Error"),&[S("Unknown AJ200P sensor power mode.")])?);}
let _={let obj=v_raw_220.get();let key=D(15.0);c.set(obj,key,c.call(c.global("Number"),U,&[B(!c.truth(c.val(v_enabled_218)))])?)?};
}
Ok(U)
}
// AjazzAj200pHidClient_setPerformanceMode @ 449
fn v_AjazzAj200pHidClient_setPerformanceMode_217(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_enabled_218=c.slot(U);
c.assign(v_enabled_218,arg(args,0));
{

if c.truth(B(!c.eq(S(c.typeof_(c.val(v_enabled_218))),S("boolean")))){return Err(c.new_(c.global("TypeError"),&[S("Performance mode must be a boolean.")])?);}
let _=c.wait(c.method(this,S("updateSettings"),&[c.func(v_callback_219,false,Some(this),&[v_enabled_218])])?)?;
return Ok(c.val(v_enabled_218));
}
Ok(U)
}
// callback @ 462
fn v_callback_224(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_seconds_223=caps[0];
let v_raw_225=Cell::new(U);
store(&v_raw_225,arg(args,0));
{

let _={let obj=v_raw_225.get();let key=D(25.0);c.set(obj,key,D(c.num(c.val(v_seconds_223))/c.num(D(10.0))))?};
let _={let obj=v_raw_225.get();let key=D(26.0);c.set(obj,key,D(c.num(c.add(c.val(v_seconds_223),D(60.0)))/c.num(D(10.0))))?};
}
Ok(U)
}
// AjazzAj200pHidClient_setSleepTimeout @ 459
fn v_AjazzAj200pHidClient_setSleepTimeout_222(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_seconds_223=c.slot(U);
c.assign(v_seconds_223,arg(args,0));
{

if c.truth(B(!c.truth(c.method(c.load("m_ajazz_aj200p",super::m_ajazz_aj200p::init,"AJ200P_SLEEP_SECONDS")?,S("includes"),&[c.val(v_seconds_223)])?))){return Err(c.new_(c.global("RangeError"),&[S("Unsupported AJ200P sleep timeout.")])?);}
let _=c.wait(c.method(this,S("updateSettings"),&[c.func(v_callback_224,false,Some(this),&[v_seconds_223])])?)?;
return Ok(c.val(v_seconds_223));
}
Ok(U)
}
// callback @ 480
fn v_callback_229(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_mode_228=caps[0];
let v_lighting_227=caps[1];
let v_raw_230=Cell::new(U);
let v_current_231=Cell::new(U);
store(&v_raw_230,arg(args,0));
store(&v_current_231,arg(args,1));
{

let _={let obj=v_raw_230.get();let key=D(27.0);c.set(obj,key,c.val(v_mode_228))?};
if c.truth(B(!c.eq(c.get(c.val(v_lighting_227),S("color"))?,Null))){let _=c.method(v_raw_230.get(),S("set"),&[c.call(c.load("m_ajazz_aj200p",super::m_ajazz_aj200p::init,"aj200pColorBytes")?,U,&[c.get(c.val(v_lighting_227),S("color"))?])?,D(21.0)])?;}
if c.truth({let left=B(!c.loose(c.get(c.val(v_lighting_227),S("brightness"))?,Null));if c.truth(left){B(!c.eq(c.get(c.val(v_lighting_227),S("brightness"))?,c.method(c.global("Math"),S("round"),&[D(c.num(D(c.num(c.get(v_current_231.get(),S("brightness"))?)*c.num(D(100.0))))/c.num(D(255.0)))])?))}else{left}}){let _={let obj=v_raw_230.get();let key=D(28.0);c.set(obj,key,c.method(c.global("Math"),S("round"),&[D(c.num(D(c.num(c.get(c.val(v_lighting_227),S("brightness"))?)*c.num(D(255.0))))/c.num(D(100.0)))])?)?};}
if c.truth(B(!c.eq(c.get(c.val(v_lighting_227),S("speed"))?,Null))){let _={let obj=v_raw_230.get();let key=D(29.0);c.set(obj,key,c.get(c.val(v_lighting_227),S("speed"))?)?};}
}
Ok(U)
}
// AjazzAj200pHidClient_setLighting @ 468
fn v_AjazzAj200pHidClient_setLighting_226(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_lighting_227=c.slot(U);
c.assign(v_lighting_227,arg(args,0));
{
let v_mode_228=c.slot(U);
if c.truth({let left=B(!c.eq(c.get(c.val(v_lighting_227),S("zone"))?,S("DPI indicator")));if !c.truth(left){B(c.eq(c.get(c.val(v_lighting_227),S("mode"))?,Null))}else{left}}){return Err(c.new_(c.global("RangeError"),&[S("Unsupported AJ200P lighting zone or mode.")])?);}
c.assign(v_mode_228,c.method(c.load("m_drivers_ajazz_aj200p_hid",super::m_drivers_ajazz_aj200p_hid::init,"MODES")?,S("indexOf"),&[c.get(c.val(v_lighting_227),S("mode"))?])?);
if c.truth(B(c.cmp(c.val(v_mode_228),D(0.0))<0.0)){return Err(c.new_(c.global("RangeError"),&[S("Unsupported AJ200P lighting effect.")])?);}
if c.truth(B(!c.eq(c.get(c.val(v_lighting_227),S("color"))?,Null))){let _=c.call(c.load("m_ajazz_aj200p",super::m_ajazz_aj200p::init,"aj200pColorBytes")?,U,&[c.get(c.val(v_lighting_227),S("color"))?])?;}
if c.truth(B(!c.loose(c.get(c.val(v_lighting_227),S("brightness"))?,Null))){let _=c.call(c.load("m_ajazz_aj200p",super::m_ajazz_aj200p::init,"aj200pInteger")?,U,&[c.get(c.val(v_lighting_227),S("brightness"))?,D(0.0),D(100.0),S("Brightness")])?;}
if c.truth(B(!c.eq(c.get(c.val(v_lighting_227),S("speed"))?,Null))){let _=c.call(c.load("m_ajazz_aj200p",super::m_ajazz_aj200p::init,"aj200pInteger")?,U,&[c.get(c.val(v_lighting_227),S("speed"))?,D(1.0),D(5.0),S("Lighting speed")])?;}
let _=c.wait(c.method(this,S("updateSettings"),&[c.func(v_callback_229,false,Some(this),&[v_mode_228,v_lighting_227])])?)?;
}
Ok(U)
}
// AjazzAj200pHidClient_fields @ 0
fn v_AjazzAj200pHidClient_fields_232(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

let _={let obj=this;let key=S("device");c.set(obj,key,U)?};
let _={let obj=this;let key=S("queue");c.set(obj,key,c.method(c.global("Promise"),S("resolve"),&[])?)?};
let _={let obj=this;let key=S("replyTimeoutMs");c.set(obj,key,U)?};
let _={let obj=this;let key=S("settleAfterWriteMs");c.set(obj,key,U)?};
let _={let obj=this;let key=S("cancelPending");c.set(obj,key,Null)?};
let _={let obj=this;let key=S("epoch");c.set(obj,key,D(0.0))?};
let _={let obj=this;let key=S("knownProfile");c.set(obj,key,Null)?};
let _={let obj=this;let key=S("wireless");c.set(obj,key,U)?};
let _={let obj=this;let key=S("dpiOptions");c.set(obj,key,Null)?};
}
Ok(U)
}
