// Native Rust port of @openmouse/protocol 0.92.0. AGPL-3.0-or-later. See tools/translate.mjs.
// drivers/darmoshark/hid.js
use crate::*;
pub(super) fn init(c:&Ctx)->R{
let this=U;
c.define("m_drivers_darmoshark_hid","replyMatcher",c.func(v_replyMatcher_1,false,None,&[]));
c.define("m_drivers_darmoshark_hid","QUERY_TIMEOUT_MS",D(1000.0));
c.define("m_drivers_darmoshark_hid","RECEIVER_RESENDS",D(3.0));
c.define("m_drivers_darmoshark_hid","DarmosharkHidClient",{let class=c.class("DarmosharkHidClient",U,c.func(v_DarmosharkHidClient_fields_248,false,None,&[]),c.func(v_DarmosharkHidClient_constructor_5,false,None,&[]),&[(true,false,"isSupported",c.func(v_DarmosharkHidClient_isSupported_11,false,None,&[])),
(false,false,"open",c.func(v_DarmosharkHidClient_open_15,true,None,&[])),
(false,false,"close",c.func(v_DarmosharkHidClient_close_16,true,None,&[])),
(false,false,"getDpiOptions",c.func(v_DarmosharkHidClient_getDpiOptions_18,false,None,&[])),
(false,false,"getDebounceOptions",c.func(v_DarmosharkHidClient_getDebounceOptions_22,false,None,&[])),
(false,false,"getSleepOptions",c.func(v_DarmosharkHidClient_getSleepOptions_26,false,None,&[])),
(false,false,"readStatus",c.func(v_DarmosharkHidClient_readStatus_29,true,None,&[])),
(false,false,"setDpi",c.func(v_DarmosharkHidClient_setDpi_55,true,None,&[])),
(false,false,"setDpiStageValue",c.func(v_DarmosharkHidClient_setDpiStageValue_58,true,None,&[])),
(false,false,"setActiveDpiStage",c.func(v_DarmosharkHidClient_setActiveDpiStage_62,true,None,&[])),
(false,false,"setDpiStageCount",c.func(v_DarmosharkHidClient_setDpiStageCount_67,true,None,&[])),
(false,false,"setPollingRate",c.func(v_DarmosharkHidClient_setPollingRate_78,true,None,&[])),
(false,false,"setLiftOffDistance",c.func(v_DarmosharkHidClient_setLiftOffDistance_84,true,None,&[])),
(false,false,"setMotionSync",c.func(v_DarmosharkHidClient_setMotionSync_90,true,None,&[])),
(false,false,"setAngleSnapping",c.func(v_DarmosharkHidClient_setAngleSnapping_92,true,None,&[])),
(false,false,"setRippleControl",c.func(v_DarmosharkHidClient_setRippleControl_94,true,None,&[])),
(false,false,"setPowerMode",c.func(v_DarmosharkHidClient_setPowerMode_96,true,None,&[])),
(false,false,"setAngleTuning",c.func(v_DarmosharkHidClient_setAngleTuning_102,true,None,&[])),
(false,false,"setDebounceTime",c.func(v_DarmosharkHidClient_setDebounceTime_107,true,None,&[])),
(false,false,"setSleepTimeout",c.func(v_DarmosharkHidClient_setSleepTimeout_112,true,None,&[])),
(false,false,"setProfile",c.func(v_DarmosharkHidClient_setProfile_118,true,None,&[])),
(false,false,"setButtonMapping",c.func(v_DarmosharkHidClient_setButtonMapping_128,true,None,&[])),
(false,true,"label",c.func(v_DarmosharkHidClient_label_149,false,None,&[])),
(false,false,"unreachableStatus",c.func(v_DarmosharkHidClient_unreachableStatus_150,false,None,&[])),
(false,false,"ensureIdentified",c.func(v_DarmosharkHidClient_ensureIdentified_153,true,None,&[])),
(false,false,"readHandshake",c.func(v_DarmosharkHidClient_readHandshake_154,true,None,&[])),
(false,false,"readRoutedPower",c.func(v_DarmosharkHidClient_readRoutedPower_163,true,None,&[])),
(false,false,"readReceiverVersion",c.func(v_DarmosharkHidClient_readReceiverVersion_166,true,None,&[])),
(false,false,"readMouseVersion",c.func(v_DarmosharkHidClient_readMouseVersion_170,true,None,&[])),
(false,false,"readSensor",c.func(v_DarmosharkHidClient_readSensor_173,true,None,&[])),
(false,false,"writeSensor",c.func(v_DarmosharkHidClient_writeSensor_176,true,None,&[])),
(false,false,"writeStageValue",c.func(v_DarmosharkHidClient_writeStageValue_179,true,None,&[])),
(false,false,"writeSensorToggle",c.func(v_DarmosharkHidClient_writeSensorToggle_191,true,None,&[])),
(false,false,"readSystem",c.func(v_DarmosharkHidClient_readSystem_197,true,None,&[])),
(false,false,"writeSystem",c.func(v_DarmosharkHidClient_writeSystem_200,true,None,&[])),
(false,false,"readSingleButton",c.func(v_DarmosharkHidClient_readSingleButton_203,true,None,&[])),
(false,false,"readButtons",c.func(v_DarmosharkHidClient_readButtons_209,true,None,&[])),
(false,false,"save",c.func(v_DarmosharkHidClient_save_214,true,None,&[])),
(false,false,"requireDpi",c.func(v_DarmosharkHidClient_requireDpi_218,false,None,&[])),
(false,false,"requireStage",c.func(v_DarmosharkHidClient_requireStage_220,false,None,&[])),
(false,false,"send",c.func(v_DarmosharkHidClient_send_223,true,None,&[])),
(false,false,"exchange",c.func(v_DarmosharkHidClient_exchange_232,true,None,&[]))]);class});
Ok(U)
}
// callback @ 548
fn v_callback_3(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_header_2=caps[0];
let v_bytes_4=Cell::new(U);
store(&v_bytes_4,arg(args,0));
Ok({let left=B(c.eq(D((c.int({let left=c.get(v_bytes_4.get(),D(0.0))?;if left.nil(){D(0.0)}else{left}})&c.int(D((!c.int(c.load("m_darmoshark_index",super::m_darmoshark_index::init,"DARMOSHARK_ROUTE_BIT")?))as f64)))as f64),c.get(c.val(v_header_2),D(0.0))?));if c.truth(left){B(c.eq(c.get(v_bytes_4.get(),D(3.0))?,c.get(c.val(v_header_2),D(2.0))?))}else{left}})
}
// replyMatcher @ 547
fn v_replyMatcher_1(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_header_2=c.slot(U);
c.assign(v_header_2,arg(args,0));
{

return Ok(c.func(v_callback_3,false,Some(this),&[v_header_2]));
}
Ok(U)
}
// DarmosharkHidClient_constructor @ 39
fn v_DarmosharkHidClient_constructor_5(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_6=Cell::new(U);
store(&v_device_6,arg(args,0));
{
let v_receiverDef_7=Cell::new(U);
let v_mouseDef_8=Cell::new(U);
let _={let obj=this;let key=S("device");c.set(obj,key,v_device_6.get())?};
store(&v_receiverDef_7,c.method(c.load("m_darmoshark_index",super::m_darmoshark_index::init,"DARMOSHARK_RECEIVER_BY_PID")?,S("get"),&[c.get(v_device_6.get(),S("productId"))?])?);
let _={let obj=this;let key=S("receiver");c.set(obj,key,B(!c.eq(v_receiverDef_7.get(),U)))?};
let _={let obj=this;let key=S("receiverName");c.set(obj,key,{let left='v_opt_9: {c.get({let optional=v_receiverDef_7.get();if optional.nil(){break 'v_opt_9 U;}optional},S("name"))?};if left.nil(){S("Darmoshark 8K Receiver")}else{left}})?};
store(&v_mouseDef_8,c.method(c.load("m_darmoshark_index",super::m_darmoshark_index::init,"DARMOSHARK_MOUSE_BY_PID")?,S("get"),&[c.get(v_device_6.get(),S("productId"))?])?);
let _={let obj=this;let key=S("maxDpi");c.set(obj,key,{let left='v_opt_10: {c.get({let optional=v_mouseDef_8.get();if optional.nil(){break 'v_opt_10 U;}optional},S("maxDpi"))?};if left.nil(){c.load("m_darmoshark_index",super::m_darmoshark_index::init,"DARMOSHARK_DEFAULT_MAX_DPI")?}else{left}})?};
if c.truth(v_mouseDef_8.get()){{

let _={let obj=this;let key=S("name");c.set(obj,key,c.get(v_mouseDef_8.get(),S("name"))?)?};
}}
}
Ok(U)
}
// callback @ 53
fn v_callback_13(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_collection_14=Cell::new(U);
store(&v_collection_14,arg(args,0));
Ok({let left=B(c.eq(c.get(v_collection_14.get(),S("usagePage"))?,c.load("m_darmoshark_index",super::m_darmoshark_index::init,"DARMOSHARK_USAGE_PAGE")?));if c.truth(left){B(c.eq(c.get(v_collection_14.get(),S("usage"))?,c.load("m_darmoshark_index",super::m_darmoshark_index::init,"DARMOSHARK_USAGE")?))}else{left}})
}
// DarmosharkHidClient_isSupported @ 50
fn v_DarmosharkHidClient_isSupported_11(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_12=Cell::new(U);
store(&v_device_12,arg(args,0));
{

return Ok({let left={let left=B(c.eq(c.get(v_device_12.get(),S("vendorId"))?,c.load("m_darmoshark_index",super::m_darmoshark_index::init,"DARMOSHARK_VENDOR_ID")?));if c.truth(left){c.method(c.load("m_darmoshark_index",super::m_darmoshark_index::init,"DARMOSHARK_PRODUCT_IDS")?,S("includes"),&[c.get(v_device_12.get(),S("productId"))?])?}else{left}};if c.truth(left){c.method(c.get(v_device_12.get(),S("collections"))?,S("some"),&[c.func(v_callback_13,false,Some(this),&[])])?}else{left}});
}
Ok(U)
}
// DarmosharkHidClient_open @ 56
fn v_DarmosharkHidClient_open_15(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

if c.truth(B(!c.truth(c.get(c.get(this,S("device"))?,S("opened"))?))){{

let _=c.wait(c.method(c.get(this,S("device"))?,S("open"),&[])?)?;
}}
if c.truth(B(!c.truth(c.get(this,S("listening"))?))){{

let _=c.method(c.get(this,S("device"))?,S("addEventListener"),&[S("inputreport"),c.get(this,S("onInputReport"))?])?;
let _={let obj=this;let key=S("listening");c.set(obj,key,B(true))?};
}}
}
Ok(U)
}
// DarmosharkHidClient_close @ 65
fn v_DarmosharkHidClient_close_16(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

if c.truth(c.get(this,S("listening"))?){{

let _=c.method(c.get(this,S("device"))?,S("removeEventListener"),&[S("inputreport"),c.get(this,S("onInputReport"))?])?;
let _={let obj=this;let key=S("listening");c.set(obj,key,B(false))?};
}}
let _='v_opt_17: {{let recv=c.get(this,S("waiter"))?;if recv.nil(){break 'v_opt_17 U;}c.method(recv,S("reject"),&[c.new_(c.global("Error"),&[c.concat(&[S("The "),c.get(this,S("label"))?,S(" was closed.")])])?])?}};
let _={let obj=this;let key=S("waiter");c.set(obj,key,Null)?};
if c.truth(c.get(c.get(this,S("device"))?,S("opened"))?){{

let _=c.wait(c.method(c.get(this,S("device"))?,S("close"),&[])?)?;
}}
}
Ok(U)
}
// callback @ 77
fn v_callback_19(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v___20=Cell::new(U);
let v_index_21=Cell::new(U);
store(&v___20,arg(args,0));
store(&v_index_21,arg(args,1));
Ok(c.add(c.load("m_darmoshark_index",super::m_darmoshark_index::init,"DARMOSHARK_DPI_MIN")?,D(c.num(v_index_21.get())*c.num(c.load("m_darmoshark_index",super::m_darmoshark_index::init,"DARMOSHARK_DPI_STEP")?))))
}
// DarmosharkHidClient_getDpiOptions @ 76
fn v_DarmosharkHidClient_getDpiOptions_18(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.method(c.global("Array"),S("from"),&[c.obj(&[(S("length"),c.add(D(c.num(D(c.num(c.get(this,S("maxDpi"))?)-c.num(c.load("m_darmoshark_index",super::m_darmoshark_index::init,"DARMOSHARK_DPI_MIN")?)))/c.num(c.load("m_darmoshark_index",super::m_darmoshark_index::init,"DARMOSHARK_DPI_STEP")?)),D(1.0)))]),c.func(v_callback_19,false,Some(this),&[])])?);
}
Ok(U)
}
// callback @ 80
fn v_callback_23(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v___24=Cell::new(U);
let v_ms_25=Cell::new(U);
store(&v___24,arg(args,0));
store(&v_ms_25,arg(args,1));
Ok(v_ms_25.get())
}
// DarmosharkHidClient_getDebounceOptions @ 79
fn v_DarmosharkHidClient_getDebounceOptions_22(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.method(c.global("Array"),S("from"),&[c.obj(&[(S("length"),c.add(c.load("m_darmoshark_index",super::m_darmoshark_index::init,"DARMOSHARK_DEBOUNCE_MAX_MS")?,D(1.0)))]),c.func(v_callback_23,false,Some(this),&[])])?);
}
Ok(U)
}
// callback @ 83
fn v_callback_27(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_minutes_28=Cell::new(U);
store(&v_minutes_28,arg(args,0));
Ok(D(c.num(v_minutes_28.get())*c.num(D(60.0))))
}
// DarmosharkHidClient_getSleepOptions @ 82
fn v_DarmosharkHidClient_getSleepOptions_26(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.method(c.load("m_darmoshark_index",super::m_darmoshark_index::init,"DARMOSHARK_SLEEP_MINUTES")?,S("map"),&[c.func(v_callback_27,false,Some(this),&[])])?);
}
Ok(U)
}
// callback @ 95
fn v_callback_37(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(Null)
}
// callback @ 103
fn v_callback_38(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(Null)
}
// callback @ 110
fn v_callback_39(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(Null)
}
// callback @ 111
fn v_callback_40(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_sensor_31=caps[0];
let v_level_41=Cell::new(U);
store(&v_level_41,arg(args,0));
Ok(B(c.eq(c.get(c.load("m_darmoshark_index",super::m_darmoshark_index::init,"DARMOSHARK_LOD_BY_LEVEL")?,v_level_41.get())?,c.get(c.val(v_sensor_31),S("lodCode"))?)))
}
// callback @ 143
fn v_callback_44(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_x_45=Cell::new(U);
let v_v_46=arg(args,0);store(&v_x_45,c.get(v_v_46,D(0.0))?);
Ok(v_x_45.get())
}
// callback @ 163
fn v_callback_48(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_buttons_33=caps[0];
let v_buttonName_49=Cell::new(U);
let v_index_50=Cell::new(U);
let v_v_51=arg(args,0);store(&v_buttonName_49,c.get(v_v_51,S("name"))?);store(&v_index_50,c.get(v_v_51,S("index"))?);
Ok(c.list(&[v_buttonName_49.get(),c.call(c.load("m_darmoshark_index",super::m_darmoshark_index::init,"darmosharkButtonLabel")?,U,&[{let left=c.method(c.val(v_buttons_33),S("get"),&[v_index_50.get()])?;if left.nil(){c.list(&[D(0.0),D(0.0),D(0.0),D(0.0)])}else{left}}])?]))
}
// callback @ 167
fn v_callback_52(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_label_53=Cell::new(U);
let v_v_54=arg(args,0);store(&v_label_53,c.get(v_v_54,D(0.0))?);
Ok(v_label_53.get())
}
// DarmosharkHidClient_readStatus @ 85
fn v_DarmosharkHidClient_readStatus_29(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_status_30=Cell::new(U);
let v_sensor_31=c.slot(U);
let v_system_32=Cell::new(U);
let v_buttons_33=c.slot(U);
let v_liftOffDistance_34=Cell::new(U);
let v_firmware_35=Cell::new(U);
let v_name_36=Cell::new(U);
let _=c.wait(c.method(this,S("open"),&[])?)?;
store(&v_status_30,U);
{let result=match (||->Result<Flow,V>{{

let _={store(&v_status_30,c.wait(c.method(this,S("readHandshake"),&[])?)?)};
}Ok(Flow::Next)})(){Err(caught)=>(||->Result<Flow,V>{{

return Ok(Flow::Return(c.method(this,S("unreachableStatus"),&[c.get(this,S("label"))?])?));
}Ok(Flow::Next)})(),other=>other};match result? {Flow::Next=>{},Flow::Return(v)=>{return Ok(v);},Flow::Break=>{unreachable!();},Flow::Continue=>{unreachable!();}}}
if c.truth(c.get(this,S("receiver"))?){{

let _=c.wait(c.method(c.method(this,S("readReceiverVersion"),&[])?,S("catch"),&[c.func(v_callback_37,false,Some(this),&[])])?)?;
if c.truth(B(!c.truth(c.get(v_status_30.get(),S("online"))?))){{

return Ok(c.method(this,S("unreachableStatus"),&[c.get(this,S("label"))?])?);
}}
}}
c.assign(v_sensor_31,U);
store(&v_system_32,U);
{let result=match (||->Result<Flow,V>{{

let _=c.wait(c.method(c.method(this,S("readMouseVersion"),&[])?,S("catch"),&[c.func(v_callback_38,false,Some(this),&[])])?)?;
let _={c.assign(v_sensor_31,c.wait(c.method(this,S("readSensor"),&[])?)?)};
let _={store(&v_system_32,c.wait(c.method(this,S("readSystem"),&[])?)?)};
}Ok(Flow::Next)})(){Err(caught)=>(||->Result<Flow,V>{{

return Ok(Flow::Return(c.method(this,S("unreachableStatus"),&[c.get(this,S("label"))?])?));
}Ok(Flow::Next)})(),other=>other};match result? {Flow::Next=>{},Flow::Return(v)=>{return Ok(v);},Flow::Break=>{unreachable!();},Flow::Continue=>{unreachable!();}}}
c.assign(v_buttons_33,c.wait(c.method(c.method(this,S("readButtons"),&[])?,S("catch"),&[c.func(v_callback_39,false,Some(this),&[])])?)?);
store(&v_liftOffDistance_34,{let left=c.method(c.method(c.global("Object"),S("keys"),&[c.load("m_darmoshark_index",super::m_darmoshark_index::init,"DARMOSHARK_LOD_BY_LEVEL")?])?,S("find"),&[c.func(v_callback_40,false,Some(this),&[v_sensor_31])])?;if left.nil(){Null}else{left}});
store(&v_firmware_35,c.list(&[]));
if c.truth(c.get(this,S("mouseFirmware"))?){let _=c.method(v_firmware_35.get(),S("push"),&[c.get(this,S("mouseFirmware"))?])?;}
if c.truth({let left=c.get(this,S("receiver"))?;if c.truth(left){c.get(this,S("receiverFirmware"))?}else{left}}){{

let _=c.method(v_firmware_35.get(),S("push"),&[c.concat(&[S("Receiver "),c.get(this,S("receiverFirmware"))?,S("")])])?;
}}
store(&v_name_36,c.get(this,S("label"))?);
return Ok({let v_obj_42=c.obj(&[]);c.set(v_obj_42,S("brand"),S("Darmoshark"))?;
c.set(v_obj_42,S("name"),v_name_36.get())?;
c.set(v_obj_42,S("ui"),c.obj(&[(S("family"),S("darmoshark")),
(S("defaultDisplayName"),v_name_36.get()),
(S("hideUnsupportedPollingRates"),B(true)),
(S("forceShowBattery"),B(true)),
(S("angleTuningRange"),c.obj(&[(S("min"),c.load("m_darmoshark_index",super::m_darmoshark_index::init,"DARMOSHARK_ANGLE_MIN")?),
(S("max"),c.load("m_darmoshark_index",super::m_darmoshark_index::init,"DARMOSHARK_ANGLE_MAX")?)])),
(S("dpiStageEditor"),c.obj(&[(S("maxStages"),c.load("m_darmoshark_index",super::m_darmoshark_index::init,"DARMOSHARK_DPI_STAGE_COUNT")?),
(S("countEditable"),B(true)),
(S("minDpi"),c.load("m_darmoshark_index",super::m_darmoshark_index::init,"DARMOSHARK_DPI_MIN")?),
(S("maxDpi"),c.get(this,S("maxDpi"))?),
(S("stepDpi"),c.load("m_darmoshark_index",super::m_darmoshark_index::init,"DARMOSHARK_DPI_STEP")?)]))]))?;
c.set(v_obj_42,S("batteryPercent"),{if c.truth(B(c.cmp(c.get(v_status_30.get(),S("batteryPercent"))?,D(100.0))<=0.0)){c.get(v_status_30.get(),S("batteryPercent"))?}else{Null}})?;
c.set(v_obj_42,S("batteryState"),{if c.truth(B(c.eq(c.get(v_status_30.get(),S("chargeState"))?,D(2.0)))){S("Full")}else{{if c.truth(B(c.eq(c.get(v_status_30.get(),S("chargeState"))?,D(1.0)))){S("Charging")}else{S("Discharging")}}}})?;
c.set(v_obj_42,S("dpi"),{let left='v_opt_43: {c.get({let optional=c.get(c.get(c.val(v_sensor_31),S("stages"))?,c.get(c.val(v_sensor_31),S("activeStage"))?)?;if optional.nil(){break 'v_opt_43 U;}optional},D(0.0))?};if left.nil(){D(800.0)}else{left}})?;
c.set(v_obj_42,S("dpiStages"),c.method(c.method(c.get(c.val(v_sensor_31),S("stages"))?,S("slice"),&[D(0.0),c.get(c.val(v_sensor_31),S("stageCount"))?])?,S("map"),&[c.func(v_callback_44,false,Some(this),&[])])?)?;
c.set(v_obj_42,S("activeDpiStage"),c.get(c.val(v_sensor_31),S("activeStage"))?)?;
c.set(v_obj_42,S("pollingRateHz"),c.get(v_system_32.get(),S("pollingRateHz"))?)?;
c.set(v_obj_42,S("supportedPollingRates"),c.method(c.load("m_darmoshark_index",super::m_darmoshark_index::init,"DARMOSHARK_POLLING_RATES")?,S("slice"),&[D(0.0),c.get(this,S("maxPollingRateCount"))?])?)?;
c.set(v_obj_42,S("activeProfile"),c.add(c.get(v_status_30.get(),S("profileIndex"))?,D(1.0)))?;
c.set(v_obj_42,S("profileCount"),c.load("m_darmoshark_index",super::m_darmoshark_index::init,"DARMOSHARK_PROFILE_COUNT")?)?;
c.set(v_obj_42,S("connectionType"),{if c.truth(c.get(this,S("receiver"))?){S("Wireless")}else{S("Wired")}})?;
c.set(v_obj_42,S("connectionDetail"),{if c.truth(c.get(this,S("receiver"))?){c.concat(&[S("2.4 GHz ("),c.get(this,S("receiverName"))?,S(")")])}else{S("Wired USB")}})?;
c.set(v_obj_42,S("liftOffDistance"),v_liftOffDistance_34.get())?;
c.set(v_obj_42,S("supportedLiftOffDistances"),c.method(c.global("Object"),S("keys"),&[c.load("m_darmoshark_index",super::m_darmoshark_index::init,"DARMOSHARK_LOD_BY_LEVEL")?])?)?;
c.set(v_obj_42,S("motionSync"),c.get(c.val(v_sensor_31),S("motionSync"))?)?;
c.set(v_obj_42,S("angleSnapping"),c.get(c.val(v_sensor_31),S("angleSnapping"))?)?;
c.set(v_obj_42,S("rippleControl"),c.get(c.val(v_sensor_31),S("rippleControl"))?)?;
c.set(v_obj_42,S("powerMode"),c.get(c.val(v_sensor_31),S("powerMode"))?)?;
c.set(v_obj_42,S("powerModes"),c.list(&{let mut v_v_47=Vec::new();v_v_47.extend(c.items(c.load("m_darmoshark_index",super::m_darmoshark_index::init,"DARMOSHARK_POWER_MODES")?)?);v_v_47}))?;
c.set(v_obj_42,S("angleTuning"),c.get(c.val(v_sensor_31),S("angleTuning"))?)?;
c.set(v_obj_42,S("debounceMs"),c.get(v_system_32.get(),S("debounceMs"))?)?;
c.set(v_obj_42,S("sleepTimeout"),{if c.truth(B(c.cmp(c.get(v_system_32.get(),S("sleepSeconds"))?,D(0.0))>0.0)){c.get(v_system_32.get(),S("sleepSeconds"))?}else{Null}})?;
c.copy(v_obj_42,{if c.truth(c.val(v_buttons_33)){c.obj(&[(S("buttonMappings"),c.method(c.global("Object"),S("fromEntries"),&[c.method(c.load("m_darmoshark_index",super::m_darmoshark_index::init,"DARMOSHARK_BUTTONS")?,S("map"),&[c.func(v_callback_48,false,Some(this),&[v_buttons_33])])?])?),
(S("buttonOptions"),c.method(c.load("m_darmoshark_index",super::m_darmoshark_index::init,"DARMOSHARK_BUTTON_ACTIONS")?,S("map"),&[c.func(v_callback_52,false,Some(this),&[])])?)])}else{c.obj(&[])}})?;
c.set(v_obj_42,S("firmware"),v_firmware_35.get())?;v_obj_42});
}
Ok(U)
}
// DarmosharkHidClient_setDpi @ 173
fn v_DarmosharkHidClient_setDpi_55(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_dpi_56=Cell::new(U);
store(&v_dpi_56,arg(args,0));
{
let v_sensor_57=Cell::new(U);
let _=c.wait(c.method(this,S("ensureIdentified"),&[])?)?;
let _=c.method(this,S("requireDpi"),&[v_dpi_56.get()])?;
store(&v_sensor_57,c.wait(c.method(this,S("readSensor"),&[])?)?);
return Ok(c.method(this,S("writeStageValue"),&[v_sensor_57.get(),c.get(v_sensor_57.get(),S("activeStage"))?,v_dpi_56.get()])?);
}
Ok(U)
}
// DarmosharkHidClient_setDpiStageValue @ 179
fn v_DarmosharkHidClient_setDpiStageValue_58(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_stage_59=Cell::new(U);
let v_dpi_60=Cell::new(U);
store(&v_stage_59,arg(args,0));
store(&v_dpi_60,arg(args,1));
{
let v_sensor_61=Cell::new(U);
let _=c.wait(c.method(this,S("ensureIdentified"),&[])?)?;
let _=c.method(this,S("requireDpi"),&[v_dpi_60.get()])?;
store(&v_sensor_61,c.wait(c.method(this,S("readSensor"),&[])?)?);
let _=c.method(this,S("requireStage"),&[v_stage_59.get(),c.get(v_sensor_61.get(),S("stageCount"))?])?;
return Ok(c.method(this,S("writeStageValue"),&[v_sensor_61.get(),v_stage_59.get(),v_dpi_60.get()])?);
}
Ok(U)
}
// DarmosharkHidClient_setActiveDpiStage @ 186
fn v_DarmosharkHidClient_setActiveDpiStage_62(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_stage_63=Cell::new(U);
store(&v_stage_63,arg(args,0));
{
let v_sensor_64=Cell::new(U);
let v_confirmed_65=Cell::new(U);
let _=c.wait(c.method(this,S("ensureIdentified"),&[])?)?;
store(&v_sensor_64,c.wait(c.method(this,S("readSensor"),&[])?)?);
let _=c.method(this,S("requireStage"),&[v_stage_63.get(),c.get(v_sensor_64.get(),S("stageCount"))?])?;
store(&v_confirmed_65,c.get(c.wait(c.method(this,S("writeSensor"),&[{let v_obj_66=c.obj(&[]);c.copy(v_obj_66,v_sensor_64.get())?;
c.set(v_obj_66,S("activeStage"),v_stage_63.get())?;v_obj_66}])?)?,S("activeStage"))?);
if c.truth(B(!c.eq(v_confirmed_65.get(),v_stage_63.get()))){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("The "),c.get(this,S("label"))?,S(" kept DPI stage "),c.add(v_confirmed_65.get(),D(1.0)),S(".")])])?);
}}
return Ok(v_confirmed_65.get());
}
Ok(U)
}
// callback @ 204
fn v_callback_73(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_count_68=caps[0];
let v_pair_74=Cell::new(U);
let v_index_75=Cell::new(U);
store(&v_pair_74,arg(args,0));
store(&v_index_75,arg(args,1));
{

if c.truth({let left=B(c.cmp(v_index_75.get(),c.val(v_count_68))<0.0);if c.truth(left){B(c.cmp(c.get(v_pair_74.get(),D(0.0))?,c.load("m_darmoshark_index",super::m_darmoshark_index::init,"DARMOSHARK_DPI_MIN")?)<0.0)}else{left}}){{
let v_fallback_76=Cell::new(U);
store(&v_fallback_76,{let left=c.get(c.load("m_darmoshark_index",super::m_darmoshark_index::init,"DARMOSHARK_DEFAULT_DPI_STAGES")?,v_index_75.get())?;if left.nil(){D(1600.0)}else{left}});
return Ok(c.list(&[v_fallback_76.get(),v_fallback_76.get()]));
}}
return Ok(v_pair_74.get());
}
Ok(U)
}
// DarmosharkHidClient_setDpiStageCount @ 196
fn v_DarmosharkHidClient_setDpiStageCount_67(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_count_68=c.slot(U);
c.assign(v_count_68,arg(args,0));
{
let v_sensor_69=Cell::new(U);
let v_activeStage_70=Cell::new(U);
let v_stages_71=Cell::new(U);
let v_confirmed_72=Cell::new(U);
let _=c.wait(c.method(this,S("ensureIdentified"),&[])?)?;
if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[c.val(v_count_68)])?));if !c.truth(left){B(c.cmp(c.val(v_count_68),D(1.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(c.val(v_count_68),c.load("m_darmoshark_index",super::m_darmoshark_index::init,"DARMOSHARK_DPI_STAGE_COUNT")?)>0.0)}else{left}}){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("The "),c.get(this,S("label"))?,S(" holds between 1 and "),c.load("m_darmoshark_index",super::m_darmoshark_index::init,"DARMOSHARK_DPI_STAGE_COUNT")?,S(" DPI stages.")])])?);
}}
store(&v_sensor_69,c.wait(c.method(this,S("readSensor"),&[])?)?);
store(&v_activeStage_70,c.method(c.global("Math"),S("min"),&[c.get(v_sensor_69.get(),S("activeStage"))?,D(c.num(c.val(v_count_68))-c.num(D(1.0)))])?);
store(&v_stages_71,c.method(c.get(v_sensor_69.get(),S("stages"))?,S("map"),&[c.func(v_callback_73,false,Some(this),&[v_count_68])])?);
store(&v_confirmed_72,c.get(c.wait(c.method(this,S("writeSensor"),&[{let v_obj_77=c.obj(&[]);c.copy(v_obj_77,v_sensor_69.get())?;
c.set(v_obj_77,S("stages"),v_stages_71.get())?;
c.set(v_obj_77,S("stageCount"),c.val(v_count_68))?;
c.set(v_obj_77,S("activeStage"),v_activeStage_70.get())?;v_obj_77}])?)?,S("stageCount"))?);
if c.truth(B(!c.eq(v_confirmed_72.get(),c.val(v_count_68)))){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("The "),c.get(this,S("label"))?,S(" kept "),v_confirmed_72.get(),S(" DPI stages instead of "),c.val(v_count_68),S(".")])])?);
}}
return Ok(v_confirmed_72.get());
}
Ok(U)
}
// DarmosharkHidClient_setPollingRate @ 217
fn v_DarmosharkHidClient_setPollingRate_78(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_rateHz_79=Cell::new(U);
store(&v_rateHz_79,arg(args,0));
{
let v_allowed_80=Cell::new(U);
let v_system_81=Cell::new(U);
let v_confirmed_82=Cell::new(U);
let _=c.wait(c.method(this,S("ensureIdentified"),&[])?)?;
store(&v_allowed_80,c.method(c.load("m_darmoshark_index",super::m_darmoshark_index::init,"DARMOSHARK_POLLING_RATES")?,S("slice"),&[D(0.0),c.get(this,S("maxPollingRateCount"))?])?);
if c.truth(B(!c.truth(c.method(v_allowed_80.get(),S("includes"),&[v_rateHz_79.get()])?))){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("The "),c.get(this,S("label"))?,S(" does not support "),v_rateHz_79.get(),S(" Hz.")])])?);
}}
store(&v_system_81,c.wait(c.method(this,S("readSystem"),&[])?)?);
store(&v_confirmed_82,c.get(c.wait(c.method(this,S("writeSystem"),&[{let v_obj_83=c.obj(&[]);c.copy(v_obj_83,v_system_81.get())?;
c.set(v_obj_83,S("pollingRateHz"),v_rateHz_79.get())?;v_obj_83}])?)?,S("pollingRateHz"))?);
if c.truth(B(!c.eq(v_confirmed_82.get(),v_rateHz_79.get()))){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("The "),c.get(this,S("label"))?,S(" kept "),v_confirmed_82.get(),S(" Hz instead of "),v_rateHz_79.get(),S(" Hz.")])])?);
}}
return Ok(v_confirmed_82.get());
}
Ok(U)
}
// DarmosharkHidClient_setLiftOffDistance @ 230
fn v_DarmosharkHidClient_setLiftOffDistance_84(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_lod_85=Cell::new(U);
store(&v_lod_85,arg(args,0));
{
let v_lodCode_86=Cell::new(U);
let v_sensor_87=Cell::new(U);
let v_confirmed_88=Cell::new(U);
let _=c.wait(c.method(this,S("ensureIdentified"),&[])?)?;
store(&v_lodCode_86,c.get(c.load("m_darmoshark_index",super::m_darmoshark_index::init,"DARMOSHARK_LOD_BY_LEVEL")?,v_lod_85.get())?);
if c.truth(B(c.eq(v_lodCode_86.get(),U))){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("The "),c.get(this,S("label"))?,S(" has no "),v_lod_85.get(),S(" lift-off distance.")])])?);
}}
store(&v_sensor_87,c.wait(c.method(this,S("readSensor"),&[])?)?);
store(&v_confirmed_88,c.get(c.wait(c.method(this,S("writeSensor"),&[{let v_obj_89=c.obj(&[]);c.copy(v_obj_89,v_sensor_87.get())?;
c.set(v_obj_89,S("lodCode"),v_lodCode_86.get())?;v_obj_89}])?)?,S("lodCode"))?);
if c.truth(B(!c.eq(v_confirmed_88.get(),v_lodCode_86.get()))){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("The "),c.get(this,S("label"))?,S(" kept lift-off code "),v_confirmed_88.get(),S(".")])])?);
}}
return Ok(v_lod_85.get());
}
Ok(U)
}
// DarmosharkHidClient_setMotionSync @ 243
fn v_DarmosharkHidClient_setMotionSync_90(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_enabled_91=Cell::new(U);
store(&v_enabled_91,arg(args,0));
{

return Ok(c.method(this,S("writeSensorToggle"),&[S("motionSync"),v_enabled_91.get()])?);
}
Ok(U)
}
// DarmosharkHidClient_setAngleSnapping @ 246
fn v_DarmosharkHidClient_setAngleSnapping_92(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_enabled_93=Cell::new(U);
store(&v_enabled_93,arg(args,0));
{

return Ok(c.method(this,S("writeSensorToggle"),&[S("angleSnapping"),v_enabled_93.get()])?);
}
Ok(U)
}
// DarmosharkHidClient_setRippleControl @ 249
fn v_DarmosharkHidClient_setRippleControl_94(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_enabled_95=Cell::new(U);
store(&v_enabled_95,arg(args,0));
{

return Ok(c.method(this,S("writeSensorToggle"),&[S("rippleControl"),v_enabled_95.get()])?);
}
Ok(U)
}
// DarmosharkHidClient_setPowerMode @ 252
fn v_DarmosharkHidClient_setPowerMode_96(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_mode_97=Cell::new(U);
store(&v_mode_97,arg(args,0));
{
let v_target_98=Cell::new(U);
let v_sensor_99=Cell::new(U);
let v_confirmed_100=Cell::new(U);
let _=c.wait(c.method(this,S("ensureIdentified"),&[])?)?;
if c.truth(B(!c.truth(c.method(c.load("m_darmoshark_index",super::m_darmoshark_index::init,"DARMOSHARK_POWER_MODES")?,S("includes"),&[v_mode_97.get()])?))){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("The "),c.get(this,S("label"))?,S(" has no \""),v_mode_97.get(),S("\" mode.")])])?);
}}
store(&v_target_98,v_mode_97.get());
store(&v_sensor_99,c.wait(c.method(this,S("readSensor"),&[])?)?);
store(&v_confirmed_100,c.get(c.wait(c.method(this,S("writeSensor"),&[{let v_obj_101=c.obj(&[]);c.copy(v_obj_101,v_sensor_99.get())?;
c.set(v_obj_101,S("powerMode"),v_target_98.get())?;v_obj_101}])?)?,S("powerMode"))?);
if c.truth(B(!c.eq(v_confirmed_100.get(),v_target_98.get()))){{

if c.truth(B(c.eq(v_target_98.get(),S("Off")))){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("The "),c.get(this,S("label"))?,S(" kept "),v_confirmed_100.get(),S(" (Esports Mode stays active when polling rate exceeds 2000 Hz).")])])?);
}}
return Err(c.new_(c.global("Error"),&[c.concat(&[S("The "),c.get(this,S("label"))?,S(" kept "),v_confirmed_100.get(),S(" instead of "),v_target_98.get(),S(".")])])?);
}}
return Ok(v_confirmed_100.get());
}
Ok(U)
}
// DarmosharkHidClient_setAngleTuning @ 268
fn v_DarmosharkHidClient_setAngleTuning_102(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_degrees_103=Cell::new(U);
store(&v_degrees_103,arg(args,0));
{
let v_sensor_104=Cell::new(U);
let v_confirmed_105=Cell::new(U);
let _=c.wait(c.method(this,S("ensureIdentified"),&[])?)?;
if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_degrees_103.get()])?));if !c.truth(left){B(c.cmp(v_degrees_103.get(),c.load("m_darmoshark_index",super::m_darmoshark_index::init,"DARMOSHARK_ANGLE_MIN")?)<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_degrees_103.get(),c.load("m_darmoshark_index",super::m_darmoshark_index::init,"DARMOSHARK_ANGLE_MAX")?)>0.0)}else{left}}){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("The "),c.get(this,S("label"))?,S(" angle must be a whole number between "),c.load("m_darmoshark_index",super::m_darmoshark_index::init,"DARMOSHARK_ANGLE_MIN")?,S(" and "),c.load("m_darmoshark_index",super::m_darmoshark_index::init,"DARMOSHARK_ANGLE_MAX")?,S(" degrees.")])])?);
}}
store(&v_sensor_104,c.wait(c.method(this,S("readSensor"),&[])?)?);
store(&v_confirmed_105,c.get(c.wait(c.method(this,S("writeSensor"),&[{let v_obj_106=c.obj(&[]);c.copy(v_obj_106,v_sensor_104.get())?;
c.set(v_obj_106,S("angleTuning"),v_degrees_103.get())?;v_obj_106}])?)?,S("angleTuning"))?);
if c.truth(B(!c.eq(v_confirmed_105.get(),v_degrees_103.get()))){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("The "),c.get(this,S("label"))?,S(" kept a "),v_confirmed_105.get(),S("° sensor angle instead of "),v_degrees_103.get(),S("°.")])])?);
}}
return Ok(v_confirmed_105.get());
}
Ok(U)
}
// DarmosharkHidClient_setDebounceTime @ 280
fn v_DarmosharkHidClient_setDebounceTime_107(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_debounceMs_108=Cell::new(U);
store(&v_debounceMs_108,arg(args,0));
{
let v_system_109=Cell::new(U);
let v_confirmed_110=Cell::new(U);
let _=c.wait(c.method(this,S("ensureIdentified"),&[])?)?;
if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_debounceMs_108.get()])?));if !c.truth(left){B(c.cmp(v_debounceMs_108.get(),D(0.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_debounceMs_108.get(),c.load("m_darmoshark_index",super::m_darmoshark_index::init,"DARMOSHARK_DEBOUNCE_MAX_MS")?)>0.0)}else{left}}){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("The "),c.get(this,S("label"))?,S(" debounce must be between 0 and "),c.load("m_darmoshark_index",super::m_darmoshark_index::init,"DARMOSHARK_DEBOUNCE_MAX_MS")?,S(" ms.")])])?);
}}
store(&v_system_109,c.wait(c.method(this,S("readSystem"),&[])?)?);
store(&v_confirmed_110,c.get(c.wait(c.method(this,S("writeSystem"),&[{let v_obj_111=c.obj(&[]);c.copy(v_obj_111,v_system_109.get())?;
c.set(v_obj_111,S("debounceMs"),v_debounceMs_108.get())?;v_obj_111}])?)?,S("debounceMs"))?);
if c.truth(B(!c.eq(v_confirmed_110.get(),v_debounceMs_108.get()))){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("The "),c.get(this,S("label"))?,S(" kept "),v_confirmed_110.get(),S(" ms debounce instead of "),v_debounceMs_108.get(),S(" ms.")])])?);
}}
return Ok(v_confirmed_110.get());
}
Ok(U)
}
// DarmosharkHidClient_setSleepTimeout @ 293
fn v_DarmosharkHidClient_setSleepTimeout_112(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_seconds_113=Cell::new(U);
store(&v_seconds_113,arg(args,0));
{
let v_minutes_114=Cell::new(U);
let v_system_115=Cell::new(U);
let v_confirmed_116=Cell::new(U);
let _=c.wait(c.method(this,S("ensureIdentified"),&[])?)?;
store(&v_minutes_114,D(c.num(v_seconds_113.get())/c.num(D(60.0))));
if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_minutes_114.get()])?));if !c.truth(left){B(c.cmp(v_minutes_114.get(),D(1.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_minutes_114.get(),c.load("m_darmoshark_index",super::m_darmoshark_index::init,"DARMOSHARK_SLEEP_MAX_MINUTES")?)>0.0)}else{left}}){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("The "),c.get(this,S("label"))?,S(" sleeps after 1 to "),c.load("m_darmoshark_index",super::m_darmoshark_index::init,"DARMOSHARK_SLEEP_MAX_MINUTES")?,S(" whole minutes.")])])?);
}}
store(&v_system_115,c.wait(c.method(this,S("readSystem"),&[])?)?);
store(&v_confirmed_116,c.get(c.wait(c.method(this,S("writeSystem"),&[{let v_obj_117=c.obj(&[]);c.copy(v_obj_117,v_system_115.get())?;
c.set(v_obj_117,S("sleepSeconds"),v_seconds_113.get())?;
c.set(v_obj_117,S("bleSleepSeconds"),v_seconds_113.get())?;v_obj_117}])?)?,S("sleepSeconds"))?);
if c.truth(B(!c.eq(v_confirmed_116.get(),v_seconds_113.get()))){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("The "),c.get(this,S("label"))?,S(" kept a "),v_confirmed_116.get(),S(" s sleep timeout instead of "),v_seconds_113.get(),S(" s.")])])?);
}}
return Ok(v_confirmed_116.get());
}
Ok(U)
}
// callback @ 322
fn v_callback_126(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_resolve_127=Cell::new(U);
store(&v_resolve_127,arg(args,0));
Ok(c.call(c.global("setTimeout"),U,&[v_resolve_127.get(),D(120.0)])?)
}
// DarmosharkHidClient_setProfile @ 307
fn v_DarmosharkHidClient_setProfile_118(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_profile_119=Cell::new(U);
store(&v_profile_119,arg(args,0));
{
let v_target_120=Cell::new(U);
let v_routed_121=Cell::new(U);
let v_current_122=Cell::new(U);
let _=c.wait(c.method(this,S("ensureIdentified"),&[])?)?;
if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_profile_119.get()])?));if !c.truth(left){B(c.cmp(v_profile_119.get(),D(1.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_profile_119.get(),c.load("m_darmoshark_index",super::m_darmoshark_index::init,"DARMOSHARK_PROFILE_COUNT")?)>0.0)}else{left}}){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("The "),c.get(this,S("label"))?,S(" profile must be between 1 and "),c.load("m_darmoshark_index",super::m_darmoshark_index::init,"DARMOSHARK_PROFILE_COUNT")?,S(".")])])?);
}}
store(&v_target_120,D(c.num(v_profile_119.get())-c.num(D(1.0))));
store(&v_routed_121,c.get(this,S("receiver"))?);
let _=c.wait(c.method(this,S("send"),&[c.call(c.load("m_darmoshark_index",super::m_darmoshark_index::init,"darmosharkEncodeProfileSwitch")?,U,&[v_target_120.get(),v_routed_121.get()])?,c.call(c.load("m_drivers_darmoshark_hid",super::m_drivers_darmoshark_hid::init,"replyMatcher")?,U,&[c.get(c.load("m_darmoshark_index",super::m_darmoshark_index::init,"DARMOSHARK_COMMAND")?,S("switchProfile"))?])?,v_routed_121.get()])?)?;
let _=c.wait(c.method(this,S("save"),&[])?)?;
store(&v_current_122,D(-c.num(D(1.0))));
{let v_attempt_124=Cell::new(U);store(&v_attempt_124,D(0.0));'v_loop_123: while c.truth(B(c.cmp(v_attempt_124.get(),D(3.0))<0.0)){c.step()?;'v_loop_123_next: {{
let v_power_125=Cell::new(U);
store(&v_power_125,c.wait(c.method(this,S("readRoutedPower"),&[])?)?);
let _={store(&v_current_122,c.get(v_power_125.get(),S("profileIndex"))?)};
if c.truth(B(c.eq(v_current_122.get(),v_target_120.get()))){return Ok(v_profile_119.get());}
let _=c.wait(c.new_(c.global("Promise"),&[c.func(v_callback_126,false,Some(this),&[])])?)?;
}}let _={let old=v_attempt_124.get();let new=c.add(old,D(1.0));store(&v_attempt_124,new);new};}}
return Err(c.new_(c.global("Error"),&[c.concat(&[S("The "),c.get(this,S("label"))?,S(" stayed on profile "),c.add(v_current_122.get(),D(1.0)),S(".")])])?);
}
Ok(U)
}
// callback @ 328
fn v_callback_139(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_button_129=caps[0];
let v_entry_140=Cell::new(U);
store(&v_entry_140,arg(args,0));
Ok(B(c.eq(c.get(v_entry_140.get(),S("name"))?,c.val(v_button_129))))
}
// callback @ 332
fn v_callback_142(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_action_130=caps[0];
let v_label_143=Cell::new(U);
let v_v_144=arg(args,0);store(&v_label_143,c.get(v_v_144,D(0.0))?);
Ok(B(c.eq(v_label_143.get(),c.val(v_action_130))))
}
// callback @ 341
fn v_callback_146(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_buttons_133=caps[0];
let v_index_147=Cell::new(U);
let v_v_148=arg(args,0);store(&v_index_147,c.get(v_v_148,S("index"))?);
Ok(B(c.eq(c.call(c.load("m_darmoshark_index",super::m_darmoshark_index::init,"darmosharkButtonLabel")?,U,&[{let left=c.method(c.val(v_buttons_133),S("get"),&[v_index_147.get()])?;if left.nil(){c.list(&[D(0.0),D(0.0),D(0.0),D(0.0)])}else{left}}])?,S("Left Click"))))
}
// DarmosharkHidClient_setButtonMapping @ 326
fn v_DarmosharkHidClient_setButtonMapping_128(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_button_129=c.slot(U);
let v_action_130=c.slot(U);
c.assign(v_button_129,arg(args,0));
c.assign(v_action_130,arg(args,1));
{
let v_slot_131=Cell::new(U);
let v_code_132=Cell::new(U);
let v_buttons_133=c.slot(U);
let v_existing_134=Cell::new(U);
let v_hasLeftClick_135=Cell::new(U);
let v_routed_136=Cell::new(U);
let v_confirmedCode_137=Cell::new(U);
let v_confirmed_138=Cell::new(U);
let _=c.wait(c.method(this,S("ensureIdentified"),&[])?)?;
store(&v_slot_131,c.method(c.load("m_darmoshark_index",super::m_darmoshark_index::init,"DARMOSHARK_BUTTONS")?,S("find"),&[c.func(v_callback_139,false,Some(this),&[v_button_129])])?);
if c.truth(B(!c.truth(v_slot_131.get()))){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("The "),c.get(this,S("label"))?,S(" has no \""),c.val(v_button_129),S("\" button.")])])?);
}}
store(&v_code_132,'v_opt_141: {c.get({let optional=c.method(c.load("m_darmoshark_index",super::m_darmoshark_index::init,"DARMOSHARK_BUTTON_ACTIONS")?,S("find"),&[c.func(v_callback_142,false,Some(this),&[v_action_130])])?;if optional.nil(){break 'v_opt_141 U;}optional},D(1.0))?});
if c.truth(B(!c.truth(v_code_132.get()))){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("Unknown button action \""),c.val(v_action_130),S("\".")])])?);
}}
c.assign(v_buttons_133,c.wait(c.method(this,S("readButtons"),&[])?)?);
store(&v_existing_134,c.method(c.val(v_buttons_133),S("get"),&[c.get(v_slot_131.get(),S("index"))?])?);
if c.truth({let left=v_existing_134.get();if c.truth(left){B(c.eq(c.call(c.load("m_darmoshark_index",super::m_darmoshark_index::init,"darmosharkButtonLabel")?,U,&[v_existing_134.get()])?,c.val(v_action_130)))}else{left}}){return Ok(U);}
let _=c.method(c.val(v_buttons_133),S("set"),&[c.get(v_slot_131.get(),S("index"))?,c.list(&{let mut v_v_145=Vec::new();v_v_145.extend(c.items(v_code_132.get())?);v_v_145})])?;
store(&v_hasLeftClick_135,c.method(c.load("m_darmoshark_index",super::m_darmoshark_index::init,"DARMOSHARK_BUTTONS")?,S("some"),&[c.func(v_callback_146,false,Some(this),&[v_buttons_133])])?);
if c.truth(B(!c.truth(v_hasLeftClick_135.get()))){{

return Err(c.new_(c.global("Error"),&[S("Keep at least one button as Left Click.")])?);
}}
store(&v_routed_136,c.get(this,S("receiver"))?);
let _=c.wait(c.method(this,S("send"),&[c.call(c.load("m_darmoshark_index",super::m_darmoshark_index::init,"darmosharkEncodeButtonWrite")?,U,&[c.get(v_slot_131.get(),S("index"))?,v_code_132.get(),v_routed_136.get()])?,c.call(c.load("m_drivers_darmoshark_hid",super::m_drivers_darmoshark_hid::init,"replyMatcher")?,U,&[c.get(c.load("m_darmoshark_index",super::m_darmoshark_index::init,"DARMOSHARK_COMMAND")?,S("writeButton"))?])?,v_routed_136.get()])?)?;
let _=c.wait(c.method(this,S("save"),&[])?)?;
store(&v_confirmedCode_137,c.wait(c.method(this,S("readSingleButton"),&[c.get(v_slot_131.get(),S("index"))?])?)?);
store(&v_confirmed_138,c.call(c.load("m_darmoshark_index",super::m_darmoshark_index::init,"darmosharkButtonLabel")?,U,&[v_confirmedCode_137.get()])?);
if c.truth(B(!c.eq(v_confirmed_138.get(),c.val(v_action_130)))){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("The "),c.get(this,S("label"))?,S(" kept "),v_confirmed_138.get(),S(" on "),c.val(v_button_129),S(" instead of "),c.val(v_action_130),S(".")])])?);
}}
}
Ok(U)
}
// DarmosharkHidClient_label @ 354
fn v_DarmosharkHidClient_label_149(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok({let left=c.get(this,S("name"))?;if left.nil(){S("Darmoshark mouse")}else{left}});
}
Ok(U)
}
// DarmosharkHidClient_unreachableStatus @ 357
fn v_DarmosharkHidClient_unreachableStatus_150(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_name_151=Cell::new(U);
store(&v_name_151,arg(args,0));
{
let v_firmware_152=Cell::new(U);
store(&v_firmware_152,c.list(&[]));
if c.truth(c.get(this,S("mouseFirmware"))?){let _=c.method(v_firmware_152.get(),S("push"),&[c.get(this,S("mouseFirmware"))?])?;}
if c.truth({let left=c.get(this,S("receiver"))?;if c.truth(left){c.get(this,S("receiverFirmware"))?}else{left}}){{

let _=c.method(v_firmware_152.get(),S("push"),&[c.concat(&[S("Receiver "),c.get(this,S("receiverFirmware"))?,S("")])])?;
}}
return Ok(c.obj(&[(S("brand"),S("Darmoshark")),
(S("name"),v_name_151.get()),
(S("ui"),c.obj(&[(S("family"),S("darmoshark")),
(S("defaultDisplayName"),v_name_151.get()),
(S("settingsReady"),B(false)),
(S("statusNote"),{if c.truth(c.get(this,S("receiver"))?){S("The mouse did not answer through the receiver. Wake it and reconnect.")}else{S("The mouse did not answer its settings reads. Reconnect it and try again.")}})])),
(S("batteryPercent"),Null),
(S("batteryState"),S("Unknown")),
(S("dpi"),D(0.0)),
(S("pollingRateHz"),D(0.0)),
(S("activeProfile"),Null),
(S("connectionType"),{if c.truth(c.get(this,S("receiver"))?){S("Wireless")}else{S("Wired")}}),
(S("connectionDetail"),{if c.truth(c.get(this,S("receiver"))?){c.concat(&[S("2.4 GHz ("),c.get(this,S("receiverName"))?,S(")")])}else{S("Wired USB")}}),
(S("liftOffDistance"),Null),
(S("firmware"),v_firmware_152.get())]));
}
Ok(U)
}
// DarmosharkHidClient_ensureIdentified @ 386
fn v_DarmosharkHidClient_ensureIdentified_153(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

let _=c.wait(c.method(this,S("open"),&[])?)?;
if c.truth(B(!c.truth(c.get(this,S("name"))?))){{

let _=c.wait(c.method(this,S("readHandshake"),&[])?)?;
}}
}
Ok(U)
}
// callback @ 394
fn v_callback_159(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_bytes_160=Cell::new(U);
store(&v_bytes_160,arg(args,0));
Ok({let left={let left=B(c.eq(c.get(v_bytes_160.get(),D(0.0))?,D(1.0)));if c.truth(left){B(c.eq(c.get(v_bytes_160.get(),D(3.0))?,D(1.0)))}else{left}};if !c.truth(left){{let left={let left=B(c.eq(c.get(v_bytes_160.get(),D(0.0))?,D(1.0)));if c.truth(left){B(c.eq(c.get(v_bytes_160.get(),D(2.0))?,D(135.0)))}else{left}};if c.truth(left){B(c.eq(c.get(v_bytes_160.get(),D(3.0))?,D(3.0)))}else{left}}}else{left}})
}
// DarmosharkHidClient_readHandshake @ 392
fn v_DarmosharkHidClient_readHandshake_154(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_reply_155=Cell::new(U);
let v_status_156=Cell::new(U);
let v_mousePid_157=Cell::new(U);
let v_mouseDef_158=Cell::new(U);
let _=c.wait(c.method(this,S("open"),&[])?)?;
store(&v_reply_155,c.wait(c.method(this,S("send"),&[c.call(c.load("m_darmoshark_index",super::m_darmoshark_index::init,"darmosharkBuildCommand")?,U,&[c.get(c.load("m_darmoshark_index",super::m_darmoshark_index::init,"DARMOSHARK_COMMAND")?,S("status"))?,c.list(&[]),B(false)])?,c.func(v_callback_159,false,Some(this),&[]),B(false)])?)?);
store(&v_status_156,c.call(c.load("m_darmoshark_index",super::m_darmoshark_index::init,"darmosharkDecodeStatus")?,U,&[v_reply_155.get()])?);
if c.truth(B(!c.eq(c.get(v_status_156.get(),S("pairedVendorId"))?,c.load("m_darmoshark_index",super::m_darmoshark_index::init,"DARMOSHARK_VENDOR_ID")?))){{

return Err(c.new_(c.global("Error"),&[S("This Darmoshark device did not report a dms_v2 mouse identity.")])?);
}}
store(&v_mousePid_157,{if c.truth(c.get(this,S("receiver"))?){c.get(v_status_156.get(),S("pairedProductId"))?}else{c.get(c.get(this,S("device"))?,S("productId"))?}});
if c.truth({let left=B(!c.eq(c.get(this,S("pairedMousePid"))?,Null));if c.truth(left){B(!c.eq(c.get(this,S("pairedMousePid"))?,v_mousePid_157.get()))}else{left}}){{

let _={let obj=this;let key=S("mouseFirmware");c.set(obj,key,Null)?};
}}
let _={let obj=this;let key=S("pairedMousePid");c.set(obj,key,v_mousePid_157.get())?};
store(&v_mouseDef_158,c.method(c.load("m_darmoshark_index",super::m_darmoshark_index::init,"DARMOSHARK_MOUSE_BY_PID")?,S("get"),&[v_mousePid_157.get()])?);
let _={let obj=this;let key=S("name");c.set(obj,key,{let left='v_opt_161: {c.get({let optional=v_mouseDef_158.get();if optional.nil(){break 'v_opt_161 U;}optional},S("name"))?};if left.nil(){{let left=c.get(c.get(this,S("device"))?,S("productName"))?;if !c.truth(left){S("Darmoshark mouse")}else{left}}}else{left}})?};
let _={let obj=this;let key=S("maxDpi");c.set(obj,key,{let left='v_opt_162: {c.get({let optional=v_mouseDef_158.get();if optional.nil(){break 'v_opt_162 U;}optional},S("maxDpi"))?};if left.nil(){c.load("m_darmoshark_index",super::m_darmoshark_index::init,"DARMOSHARK_DEFAULT_MAX_DPI")?}else{left}})?};
let _={let obj=this;let key=S("maxPollingRateCount");c.set(obj,key,c.get(v_status_156.get(),S("maxPollingRateCount"))?)?};
return Ok(v_status_156.get());
}
Ok(U)
}
// DarmosharkHidClient_readRoutedPower @ 411
fn v_DarmosharkHidClient_readRoutedPower_163(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_routed_164=Cell::new(U);
let v_reply_165=Cell::new(U);
store(&v_routed_164,c.get(this,S("receiver"))?);
store(&v_reply_165,c.wait(c.method(this,S("send"),&[c.call(c.load("m_darmoshark_index",super::m_darmoshark_index::init,"darmosharkBuildCommand")?,U,&[c.get(c.load("m_darmoshark_index",super::m_darmoshark_index::init,"DARMOSHARK_COMMAND")?,S("status"))?,c.list(&[]),v_routed_164.get()])?,c.call(c.load("m_drivers_darmoshark_hid",super::m_drivers_darmoshark_hid::init,"replyMatcher")?,U,&[c.get(c.load("m_darmoshark_index",super::m_darmoshark_index::init,"DARMOSHARK_COMMAND")?,S("status"))?])?,v_routed_164.get()])?)?);
return Ok(c.call(c.load("m_darmoshark_index",super::m_darmoshark_index::init,"darmosharkDecodeStatus")?,U,&[v_reply_165.get()])?);
}
Ok(U)
}
// callback @ 419
fn v_callback_168(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_bytes_169=Cell::new(U);
store(&v_bytes_169,arg(args,0));
Ok({let left=B(c.eq(c.get(v_bytes_169.get(),D(0.0))?,D(0.0)));if c.truth(left){B(c.eq(c.get(v_bytes_169.get(),D(3.0))?,D(0.0)))}else{left}})
}
// DarmosharkHidClient_readReceiverVersion @ 416
fn v_DarmosharkHidClient_readReceiverVersion_166(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_reply_167=Cell::new(U);
if c.truth(c.get(this,S("receiverFirmware"))?){return Ok(c.get(this,S("receiverFirmware"))?);}
store(&v_reply_167,c.wait(c.method(this,S("send"),&[c.call(c.load("m_darmoshark_index",super::m_darmoshark_index::init,"darmosharkBuildCommand")?,U,&[c.get(c.load("m_darmoshark_index",super::m_darmoshark_index::init,"DARMOSHARK_COMMAND")?,S("version"))?,c.list(&[]),B(false)])?,c.func(v_callback_168,false,Some(this),&[]),B(false)])?)?);
let _={let obj=this;let key=S("receiverFirmware");c.set(obj,key,c.get(c.call(c.load("m_darmoshark_index",super::m_darmoshark_index::init,"darmosharkDecodeVersion")?,U,&[v_reply_167.get()])?,S("firmware"))?)?};
return Ok(c.get(this,S("receiverFirmware"))?);
}
Ok(U)
}
// DarmosharkHidClient_readMouseVersion @ 423
fn v_DarmosharkHidClient_readMouseVersion_170(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_routed_171=Cell::new(U);
let v_reply_172=Cell::new(U);
if c.truth(c.get(this,S("mouseFirmware"))?){return Ok(c.get(this,S("mouseFirmware"))?);}
store(&v_routed_171,c.get(this,S("receiver"))?);
store(&v_reply_172,c.wait(c.method(this,S("send"),&[c.call(c.load("m_darmoshark_index",super::m_darmoshark_index::init,"darmosharkBuildCommand")?,U,&[c.get(c.load("m_darmoshark_index",super::m_darmoshark_index::init,"DARMOSHARK_COMMAND")?,S("version"))?,c.list(&[]),v_routed_171.get()])?,c.call(c.load("m_drivers_darmoshark_hid",super::m_drivers_darmoshark_hid::init,"replyMatcher")?,U,&[c.get(c.load("m_darmoshark_index",super::m_darmoshark_index::init,"DARMOSHARK_COMMAND")?,S("version"))?])?,v_routed_171.get()])?)?);
let _={let obj=this;let key=S("mouseFirmware");c.set(obj,key,c.get(c.call(c.load("m_darmoshark_index",super::m_darmoshark_index::init,"darmosharkDecodeVersion")?,U,&[v_reply_172.get()])?,S("firmware"))?)?};
return Ok(c.get(this,S("mouseFirmware"))?);
}
Ok(U)
}
// DarmosharkHidClient_readSensor @ 431
fn v_DarmosharkHidClient_readSensor_173(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_routed_174=Cell::new(U);
let v_reply_175=Cell::new(U);
store(&v_routed_174,c.get(this,S("receiver"))?);
store(&v_reply_175,c.wait(c.method(this,S("send"),&[c.call(c.load("m_darmoshark_index",super::m_darmoshark_index::init,"darmosharkBuildCommand")?,U,&[c.get(c.load("m_darmoshark_index",super::m_darmoshark_index::init,"DARMOSHARK_COMMAND")?,S("readSensor"))?,c.list(&[]),v_routed_174.get()])?,c.call(c.load("m_drivers_darmoshark_hid",super::m_drivers_darmoshark_hid::init,"replyMatcher")?,U,&[c.get(c.load("m_darmoshark_index",super::m_darmoshark_index::init,"DARMOSHARK_COMMAND")?,S("readSensor"))?])?,v_routed_174.get()])?)?);
return Ok(c.call(c.load("m_darmoshark_index",super::m_darmoshark_index::init,"darmosharkDecodeSensor")?,U,&[v_reply_175.get()])?);
}
Ok(U)
}
// DarmosharkHidClient_writeSensor @ 436
fn v_DarmosharkHidClient_writeSensor_176(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_next_177=Cell::new(U);
store(&v_next_177,arg(args,0));
{
let v_routed_178=Cell::new(U);
store(&v_routed_178,c.get(this,S("receiver"))?);
let _=c.wait(c.method(this,S("send"),&[c.call(c.load("m_darmoshark_index",super::m_darmoshark_index::init,"darmosharkEncodeSensor")?,U,&[v_next_177.get(),v_routed_178.get()])?,c.call(c.load("m_drivers_darmoshark_hid",super::m_drivers_darmoshark_hid::init,"replyMatcher")?,U,&[c.get(c.load("m_darmoshark_index",super::m_darmoshark_index::init,"DARMOSHARK_COMMAND")?,S("writeSensor"))?])?,v_routed_178.get()])?)?;
let _=c.wait(c.method(this,S("save"),&[])?)?;
return Ok(c.method(this,S("readSensor"),&[])?);
}
Ok(U)
}
// callback @ 443
fn v_callback_186(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_stage_181=caps[0];
let v_dpi_182=caps[1];
let v_pair_187=Cell::new(U);
let v_index_188=Cell::new(U);
store(&v_pair_187,arg(args,0));
store(&v_index_188,arg(args,1));
Ok({if c.truth(B(c.eq(v_index_188.get(),c.val(v_stage_181)))){c.list(&[c.val(v_dpi_182),c.val(v_dpi_182)])}else{v_pair_187.get()}})
}
// DarmosharkHidClient_writeStageValue @ 442
fn v_DarmosharkHidClient_writeStageValue_179(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_sensor_180=Cell::new(U);
let v_stage_181=c.slot(U);
let v_dpi_182=c.slot(U);
store(&v_sensor_180,arg(args,0));
c.assign(v_stage_181,arg(args,1));
c.assign(v_dpi_182,arg(args,2));
{
let v_stages_183=Cell::new(U);
let v_x_184=Cell::new(U);
let v_y_185=Cell::new(U);
store(&v_stages_183,c.method(c.get(v_sensor_180.get(),S("stages"))?,S("map"),&[c.func(v_callback_186,false,Some(this),&[v_stage_181,v_dpi_182])])?);
let v_v_190={let left=c.get(c.get(c.wait(c.method(this,S("writeSensor"),&[{let v_obj_189=c.obj(&[]);c.copy(v_obj_189,v_sensor_180.get())?;
c.set(v_obj_189,S("stages"),v_stages_183.get())?;v_obj_189}])?)?,S("stages"))?,c.val(v_stage_181))?;if left.nil(){c.list(&[])}else{left}};store(&v_x_184,c.get(v_v_190,D(0.0))?);store(&v_y_185,c.get(v_v_190,D(1.0))?);
if c.truth({let left=B(!c.eq(v_x_184.get(),c.val(v_dpi_182)));if !c.truth(left){B(!c.eq(v_y_185.get(),c.val(v_dpi_182)))}else{left}}){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("The "),c.get(this,S("label"))?,S(" kept "),v_x_184.get(),S(" DPI on stage "),c.add(c.val(v_stage_181),D(1.0)),S(" instead of "),c.val(v_dpi_182),S(" DPI.")])])?);
}}
return Ok(c.val(v_dpi_182));
}
Ok(U)
}
// DarmosharkHidClient_writeSensorToggle @ 450
fn v_DarmosharkHidClient_writeSensorToggle_191(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_flag_192=Cell::new(U);
let v_enabled_193=Cell::new(U);
store(&v_flag_192,arg(args,0));
store(&v_enabled_193,arg(args,1));
{
let v_sensor_194=Cell::new(U);
let v_confirmed_195=Cell::new(U);
let _=c.wait(c.method(this,S("ensureIdentified"),&[])?)?;
store(&v_sensor_194,c.wait(c.method(this,S("readSensor"),&[])?)?);
store(&v_confirmed_195,c.get(c.wait(c.method(this,S("writeSensor"),&[{let v_obj_196=c.obj(&[]);c.copy(v_obj_196,v_sensor_194.get())?;
c.set(v_obj_196,v_flag_192.get(),v_enabled_193.get())?;v_obj_196}])?)?,v_flag_192.get())?);
if c.truth(B(!c.eq(v_confirmed_195.get(),v_enabled_193.get()))){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("The "),c.get(this,S("label"))?,S(" kept "),v_flag_192.get(),S(" "),{if c.truth(v_confirmed_195.get()){S("on")}else{S("off")}},S(".")])])?);
}}
return Ok(v_confirmed_195.get());
}
Ok(U)
}
// DarmosharkHidClient_readSystem @ 459
fn v_DarmosharkHidClient_readSystem_197(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_routed_198=Cell::new(U);
let v_reply_199=Cell::new(U);
store(&v_routed_198,c.get(this,S("receiver"))?);
store(&v_reply_199,c.wait(c.method(this,S("send"),&[c.call(c.load("m_darmoshark_index",super::m_darmoshark_index::init,"darmosharkBuildCommand")?,U,&[c.get(c.load("m_darmoshark_index",super::m_darmoshark_index::init,"DARMOSHARK_COMMAND")?,S("readSystem"))?,c.list(&[]),v_routed_198.get()])?,c.call(c.load("m_drivers_darmoshark_hid",super::m_drivers_darmoshark_hid::init,"replyMatcher")?,U,&[c.get(c.load("m_darmoshark_index",super::m_darmoshark_index::init,"DARMOSHARK_COMMAND")?,S("readSystem"))?])?,v_routed_198.get()])?)?);
return Ok(c.call(c.load("m_darmoshark_index",super::m_darmoshark_index::init,"darmosharkDecodeSystem")?,U,&[v_reply_199.get()])?);
}
Ok(U)
}
// DarmosharkHidClient_writeSystem @ 464
fn v_DarmosharkHidClient_writeSystem_200(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_next_201=Cell::new(U);
store(&v_next_201,arg(args,0));
{
let v_routed_202=Cell::new(U);
store(&v_routed_202,c.get(this,S("receiver"))?);
let _=c.wait(c.method(this,S("send"),&[c.call(c.load("m_darmoshark_index",super::m_darmoshark_index::init,"darmosharkEncodeSystem")?,U,&[v_next_201.get(),v_routed_202.get()])?,c.call(c.load("m_drivers_darmoshark_hid",super::m_drivers_darmoshark_hid::init,"replyMatcher")?,U,&[c.get(c.load("m_darmoshark_index",super::m_darmoshark_index::init,"DARMOSHARK_COMMAND")?,S("writeSystem"))?])?,v_routed_202.get()])?)?;
let _=c.wait(c.method(this,S("save"),&[])?)?;
return Ok(c.method(this,S("readSystem"),&[])?);
}
Ok(U)
}
// callback @ 472
fn v_callback_207(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_buttonIndex_204=caps[0];
let v_bytes_208=Cell::new(U);
store(&v_bytes_208,arg(args,0));
Ok({let left={let left=B(c.eq(D((c.int({let left=c.get(v_bytes_208.get(),D(0.0))?;if left.nil(){D(0.0)}else{left}})&c.int(D((!c.int(c.load("m_darmoshark_index",super::m_darmoshark_index::init,"DARMOSHARK_ROUTE_BIT")?))as f64)))as f64),c.get(c.get(c.load("m_darmoshark_index",super::m_darmoshark_index::init,"DARMOSHARK_COMMAND")?,S("readButton"))?,D(0.0))?));if c.truth(left){B(c.eq(c.get(v_bytes_208.get(),D(3.0))?,c.get(c.get(c.load("m_darmoshark_index",super::m_darmoshark_index::init,"DARMOSHARK_COMMAND")?,S("readButton"))?,D(2.0))?))}else{left}};if c.truth(left){B(c.eq(c.get(v_bytes_208.get(),D(4.0))?,c.val(v_buttonIndex_204)))}else{left}})
}
// DarmosharkHidClient_readSingleButton @ 470
fn v_DarmosharkHidClient_readSingleButton_203(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_buttonIndex_204=c.slot(U);
c.assign(v_buttonIndex_204,arg(args,0));
{
let v_routed_205=Cell::new(U);
let v_reply_206=Cell::new(U);
store(&v_routed_205,c.get(this,S("receiver"))?);
store(&v_reply_206,c.wait(c.method(this,S("send"),&[c.call(c.load("m_darmoshark_index",super::m_darmoshark_index::init,"darmosharkEncodeButtonRead")?,U,&[c.val(v_buttonIndex_204),v_routed_205.get()])?,c.func(v_callback_207,false,Some(this),&[v_buttonIndex_204]),v_routed_205.get()])?)?);
return Ok(c.call(c.load("m_darmoshark_index",super::m_darmoshark_index::init,"darmosharkDecodeButtonReply")?,U,&[v_reply_206.get(),c.val(v_buttonIndex_204)])?);
}
Ok(U)
}
// DarmosharkHidClient_readButtons @ 477
fn v_DarmosharkHidClient_readButtons_209(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_table_210=Cell::new(U);
store(&v_table_210,c.new_(c.global("Map"),&[])?);
{'v_loop_211: for elem in c.items(c.load("m_darmoshark_index",super::m_darmoshark_index::init,"DARMOSHARK_BUTTONS")?)?{c.step()?;let v_index_212=Cell::new(U);let v_v_213=elem;store(&v_index_212,c.get(v_v_213,S("index"))?);'v_loop_211_next: {{

let _=c.method(v_table_210.get(),S("set"),&[v_index_212.get(),c.wait(c.method(this,S("readSingleButton"),&[v_index_212.get()])?)?])?;
}}}}
return Ok(v_table_210.get());
}
Ok(U)
}
// callback @ 486
fn v_callback_216(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_bytes_217=Cell::new(U);
store(&v_bytes_217,arg(args,0));
Ok(B(c.eq(D((c.int({let left=c.get(v_bytes_217.get(),D(0.0))?;if left.nil(){D(0.0)}else{left}})&c.int(D((!c.int(c.load("m_darmoshark_index",super::m_darmoshark_index::init,"DARMOSHARK_ROUTE_BIT")?))as f64)))as f64),c.get(c.get(c.load("m_darmoshark_index",super::m_darmoshark_index::init,"DARMOSHARK_COMMAND")?,S("save"))?,D(0.0))?)))
}
// DarmosharkHidClient_save @ 484
fn v_DarmosharkHidClient_save_214(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_routed_215=Cell::new(U);
store(&v_routed_215,c.get(this,S("receiver"))?);
let _=c.wait(c.method(this,S("send"),&[c.call(c.load("m_darmoshark_index",super::m_darmoshark_index::init,"darmosharkEncodeSave")?,U,&[v_routed_215.get()])?,c.func(v_callback_216,false,Some(this),&[]),v_routed_215.get()])?)?;
}
Ok(U)
}
// DarmosharkHidClient_requireDpi @ 488
fn v_DarmosharkHidClient_requireDpi_218(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_dpi_219=Cell::new(U);
store(&v_dpi_219,arg(args,0));
{

if c.truth({let left={let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_dpi_219.get()])?));if !c.truth(left){B(c.cmp(v_dpi_219.get(),c.load("m_darmoshark_index",super::m_darmoshark_index::init,"DARMOSHARK_DPI_MIN")?)<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_dpi_219.get(),c.get(this,S("maxDpi"))?)>0.0)}else{left}};if !c.truth(left){B(!c.eq(D(c.num(v_dpi_219.get())%c.num(c.load("m_darmoshark_index",super::m_darmoshark_index::init,"DARMOSHARK_DPI_STEP")?)),D(0.0)))}else{left}}){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("The "),c.get(this,S("label"))?,S(" DPI must be a multiple of "),c.load("m_darmoshark_index",super::m_darmoshark_index::init,"DARMOSHARK_DPI_STEP")?,S(" between "),c.load("m_darmoshark_index",super::m_darmoshark_index::init,"DARMOSHARK_DPI_MIN")?,S(" and "),c.get(this,S("maxDpi"))?,S(".")])])?);
}}
}
Ok(U)
}
// DarmosharkHidClient_requireStage @ 496
fn v_DarmosharkHidClient_requireStage_220(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_stage_221=Cell::new(U);
let v_stageCount_222=Cell::new(U);
store(&v_stage_221,arg(args,0));
store(&v_stageCount_222,arg(args,1));
{

if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_stage_221.get()])?));if !c.truth(left){B(c.cmp(v_stage_221.get(),D(0.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_stage_221.get(),v_stageCount_222.get())>=0.0)}else{left}}){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("DPI stage must be between 1 and "),v_stageCount_222.get(),S(".")])])?);
}}
}
Ok(U)
}
// DarmosharkHidClient_send @ 501
fn v_DarmosharkHidClient_send_223(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_packet_224=Cell::new(U);
let v_match_225=Cell::new(U);
let v_routed_226=Cell::new(U);
store(&v_packet_224,arg(args,0));
store(&v_match_225,arg(args,1));
store(&v_routed_226,arg(args,2));
{
let v_wire_227=Cell::new(U);
store(&v_wire_227,c.new_(c.global("Uint8Array"),&[v_packet_224.get()])?);
{let v_resends_229=Cell::new(U);store(&v_resends_229,{if c.truth(v_routed_226.get()){c.load("m_drivers_darmoshark_hid",super::m_drivers_darmoshark_hid::init,"RECEIVER_RESENDS")?}else{D(0.0)}});'v_loop_228: while true{c.step()?;'v_loop_228_next: {{
let v_reply_230=Cell::new(U);
store(&v_reply_230,c.wait(c.method(this,S("exchange"),&[v_wire_227.get(),v_match_225.get(),v_routed_226.get()])?)?);
if c.truth(v_reply_230.get()){return Ok(v_reply_230.get());}
if c.truth(B(c.eq(v_resends_229.get(),D(0.0)))){{

return Err(c.new_(c.global("Error"),&[{if c.truth(v_routed_226.get()){c.concat(&[S("The "),c.get(this,S("label"))?,S(" did not answer through the receiver. Wake the mouse and try again.")])}else{c.concat(&[S("The "),c.get(this,S("label"))?,S(" did not answer command 0x"),'v_opt_231: {{let recv=c.get(v_packet_224.get(),D(0.0))?;if recv.nil(){break 'v_opt_231 U;}c.method(recv,S("toString"),&[D(16.0)])?}},S(".")])}}])?);
}}
}}let _={let old=v_resends_229.get();let new=D(c.num(old)-c.num(D(1.0)));store(&v_resends_229,new);new};}}
}
Ok(U)
}
// callback @ 522
fn v_callback_241(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_timeout_240=caps[0];
let v_resolve_237=caps[1];
let v_bytes_242=Cell::new(U);
store(&v_bytes_242,arg(args,0));
{

let _=c.call(c.global("clearTimeout"),U,&[c.val(v_timeout_240)])?;
let _=c.call(c.val(v_resolve_237),U,&[v_bytes_242.get()])?;
}
Ok(U)
}
// callback @ 526
fn v_callback_243(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_timeout_240=caps[0];
let v_reject_238=caps[1];
let v_reason_244=Cell::new(U);
store(&v_reason_244,arg(args,0));
{

let _=c.call(c.global("clearTimeout"),U,&[c.val(v_timeout_240)])?;
let _=c.call(c.val(v_reject_238),U,&[v_reason_244.get()])?;
}
Ok(U)
}
// callback @ 531
fn v_callback_245(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_waiter_239=caps[0];
let v_resolve_237=caps[1];


{

if c.truth(B(c.eq(c.get(this,S("waiter"))?,c.val(v_waiter_239)))){{

let _={let obj=this;let key=S("waiter");c.set(obj,key,Null)?};
}}
let _=c.call(c.val(v_resolve_237),U,&[Null])?;
}
Ok(U)
}
// callback @ 538
fn v_callback_246(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_waiter_239=caps[0];
let v_error_247=Cell::new(U);
store(&v_error_247,arg(args,0));
{

if c.truth(B(!c.eq(c.get(this,S("waiter"))?,c.val(v_waiter_239)))){return Ok(U);}
let _={let obj=this;let key=S("waiter");c.set(obj,key,Null)?};
let _=c.method(c.val(v_waiter_239),S("reject"),&[c.new_(c.global("Error"),&[c.concat(&[S("Chrome could not write the "),c.get(this,S("label"))?,S(" HID report. "),{if c.truth(B(c.is_a(v_error_247.get(),c.global("Error")))){c.get(v_error_247.get(),S("message"))?}else{c.call(c.global("String"),U,&[v_error_247.get()])?}},S("")])])?])?;
}
Ok(U)
}
// callback @ 518
fn v_callback_236(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_routed_235=caps[0];
let v_match_234=caps[1];
let v_packet_233=caps[2];
let v_resolve_237=c.slot(U);
let v_reject_238=c.slot(U);
c.assign(v_resolve_237,arg(args,0));
c.assign(v_reject_238,arg(args,1));
{
let v_waiter_239=c.slot(U);
let v_timeout_240=c.slot(U);
c.assign(v_waiter_239,c.obj(&[(S("routed"),c.val(v_routed_235)),
(S("match"),c.val(v_match_234)),
(S("resolve"),c.func(v_callback_241,false,Some(this),&[v_timeout_240,v_resolve_237])),
(S("reject"),c.func(v_callback_243,false,Some(this),&[v_timeout_240,v_reject_238]))]));
c.assign(v_timeout_240,c.call(c.global("setTimeout"),U,&[c.func(v_callback_245,false,Some(this),&[v_waiter_239,v_resolve_237]),c.load("m_drivers_darmoshark_hid",super::m_drivers_darmoshark_hid::init,"QUERY_TIMEOUT_MS")?])?);
let _={let obj=this;let key=S("waiter");c.set(obj,key,c.val(v_waiter_239))?};
let _=c.method(c.method(c.get(this,S("device"))?,S("sendReport"),&[c.load("m_darmoshark_index",super::m_darmoshark_index::init,"DARMOSHARK_REPORT_ID")?,c.val(v_packet_233)])?,S("catch"),&[c.func(v_callback_246,false,Some(this),&[v_waiter_239])])?;
}
Ok(U)
}
// DarmosharkHidClient_exchange @ 514
fn v_DarmosharkHidClient_exchange_232(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_packet_233=c.slot(U);
let v_match_234=c.slot(U);
let v_routed_235=c.slot(U);
c.assign(v_packet_233,arg(args,0));
c.assign(v_match_234,arg(args,1));
c.assign(v_routed_235,arg(args,2));
{

if c.truth(c.get(this,S("waiter"))?){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("Another "),c.get(this,S("label"))?,S(" request is already in progress.")])])?);
}}
return Ok(c.wait(c.new_(c.global("Promise"),&[c.func(v_callback_236,false,Some(this),&[v_routed_235,v_match_234,v_packet_233])])?)?);
}
Ok(U)
}
// callback @ 16
fn v_callback_249(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_event_250=Cell::new(U);
store(&v_event_250,arg(args,0));
{
let v_bytes_251=Cell::new(U);
if c.truth(B(!c.truth(c.get(this,S("waiter"))?))){return Ok(U);}
store(&v_bytes_251,c.new_(c.global("Uint8Array"),&[c.method(c.get(c.get(v_event_250.get(),S("data"))?,S("buffer"))?,S("slice"),&[c.get(c.get(v_event_250.get(),S("data"))?,S("byteOffset"))?,c.add(c.get(c.get(v_event_250.get(),S("data"))?,S("byteOffset"))?,c.get(c.get(v_event_250.get(),S("data"))?,S("byteLength"))?)])?])?);
if c.truth(c.method(c.get(this,S("waiter"))?,S("match"),&[v_bytes_251.get()])?){{
let v_active_252=Cell::new(U);
store(&v_active_252,c.get(this,S("waiter"))?);
let _={let obj=this;let key=S("waiter");c.set(obj,key,Null)?};
let _=c.method(v_active_252.get(),S("resolve"),&[v_bytes_251.get()])?;
return Ok(U);
}}
if c.truth({let left={let left={let left={let left={let left=c.get(this,S("receiver"))?;if c.truth(left){c.get(c.get(this,S("waiter"))?,S("routed"))?}else{left}};if c.truth(left){B(c.eq(c.get(v_bytes_251.get(),D(0.0))?,D(1.0)))}else{left}};if c.truth(left){B(c.eq(c.get(v_bytes_251.get(),D(2.0))?,D(135.0)))}else{left}};if c.truth(left){B(c.eq(c.get(v_bytes_251.get(),D(3.0))?,D(3.0)))}else{left}};if c.truth(left){B(c.eq(c.get(v_bytes_251.get(),D(4.0))?,D(0.0)))}else{left}}){{
let v_active_253=Cell::new(U);
store(&v_active_253,c.get(this,S("waiter"))?);
let _={let obj=this;let key=S("waiter");c.set(obj,key,Null)?};
let _=c.method(v_active_253.get(),S("reject"),&[c.new_(c.global("Error"),&[c.concat(&[S("The "),c.get(this,S("label"))?,S(" is asleep behind its receiver. Wake the mouse and try again.")])])?])?;
}}
}
Ok(U)
}
// DarmosharkHidClient_fields @ 0
fn v_DarmosharkHidClient_fields_248(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

let _={let obj=this;let key=S("device");c.set(obj,key,U)?};
let _={let obj=this;let key=S("receiver");c.set(obj,key,U)?};
let _={let obj=this;let key=S("receiverName");c.set(obj,key,U)?};
let _={let obj=this;let key=S("listening");c.set(obj,key,B(false))?};
let _={let obj=this;let key=S("name");c.set(obj,key,Null)?};
let _={let obj=this;let key=S("maxDpi");c.set(obj,key,U)?};
let _={let obj=this;let key=S("maxPollingRateCount");c.set(obj,key,c.get(c.load("m_darmoshark_index",super::m_darmoshark_index::init,"DARMOSHARK_POLLING_RATES")?,S("length"))?)?};
let _={let obj=this;let key=S("pairedMousePid");c.set(obj,key,Null)?};
let _={let obj=this;let key=S("mouseFirmware");c.set(obj,key,Null)?};
let _={let obj=this;let key=S("receiverFirmware");c.set(obj,key,Null)?};
let _={let obj=this;let key=S("waiter");c.set(obj,key,Null)?};
let _={let obj=this;let key=S("onInputReport");c.set(obj,key,c.func(v_callback_249,false,Some(this),&[]))?};
}
Ok(U)
}
