// Native Rust port of @openmouse/protocol 0.92.0. AGPL-3.0-or-later. See tools/translate.mjs.
// drivers/keychron/mouse-8k-nordic-hid.js
use crate::*;
pub(super) fn init(c:&Ctx)->R{
let this=U;
c.define("m_drivers_keychron_mouse_8k_nordic_hid","keychronNordicDecodeSensor",c.func(v_keychronNordicDecodeSensor_1,false,None,&[]));
c.define("m_drivers_keychron_mouse_8k_nordic_hid","keychronNordicEncodeSensor",c.func(v_keychronNordicEncodeSensor_8,false,None,&[]));
c.define("m_drivers_keychron_mouse_8k_nordic_hid","keychronNordicDecodeSystem",c.func(v_keychronNordicDecodeSystem_16,false,None,&[]));
c.define("m_drivers_keychron_mouse_8k_nordic_hid","keychronNordicEncodeSystem",c.func(v_keychronNordicEncodeSystem_26,false,None,&[]));
c.define("m_drivers_keychron_mouse_8k_nordic_hid","keychronNordicButtonLabel",c.func(v_keychronNordicButtonLabel_39,false,None,&[]));
c.define("m_drivers_keychron_mouse_8k_nordic_hid","commandPacket",c.func(v_commandPacket_48,false,None,&[]));
c.define("m_drivers_keychron_mouse_8k_nordic_hid","replyTo",c.func(v_replyTo_51,false,None,&[]));
c.define("m_drivers_keychron_mouse_8k_nordic_hid","countBits",c.func(v_countBits_55,false,None,&[]));
c.define("m_drivers_keychron_mouse_8k_nordic_hid","readU16",c.func(v_readU16_60,false,None,&[]));
c.define("m_drivers_keychron_mouse_8k_nordic_hid","writeU16",c.func(v_writeU16_63,false,None,&[]));
c.define("m_drivers_keychron_mouse_8k_nordic_hid","PACKET_LENGTH",D(64.0));
c.define("m_drivers_keychron_mouse_8k_nordic_hid","QUERY_TIMEOUT_MS",D(1000.0));
c.define("m_drivers_keychron_mouse_8k_nordic_hid","RECEIVER_RESENDS",D(3.0));
c.define("m_drivers_keychron_mouse_8k_nordic_hid","DPI_STAGE_COUNT",D(5.0));
c.define("m_drivers_keychron_mouse_8k_nordic_hid","DPI_MIN",D(100.0));
c.define("m_drivers_keychron_mouse_8k_nordic_hid","DPI_MAX",D(30000.0));
c.define("m_drivers_keychron_mouse_8k_nordic_hid","DPI_STEP",D(50.0));
c.define("m_drivers_keychron_mouse_8k_nordic_hid","POLLING_RATES",c.list(&[D(125.0),D(500.0),D(1000.0),D(2000.0),D(4000.0),D(8000.0)]));
c.define("m_drivers_keychron_mouse_8k_nordic_hid","POLLING_GEARS",D(6.0));
c.define("m_drivers_keychron_mouse_8k_nordic_hid","LOD_BY_LEVEL",c.obj(&[(S("Low"),D(0.0)),
(S("Medium"),D(1.0)),
(S("High"),D(2.0))]));
c.define("m_drivers_keychron_mouse_8k_nordic_hid","ANGLE_LIMIT",D(90.0));
c.define("m_drivers_keychron_mouse_8k_nordic_hid","DEBOUNCE_MAX_MS",D(20.0));
c.define("m_drivers_keychron_mouse_8k_nordic_hid","SLEEP_MINUTES",c.list(&[D(1.0),D(3.0),D(5.0),D(10.0),D(15.0),D(30.0),D(60.0),D(120.0),D(240.0)]));
c.define("m_drivers_keychron_mouse_8k_nordic_hid","SLEEP_MAX_MINUTES",D(240.0));
c.define("m_drivers_keychron_mouse_8k_nordic_hid","PROFILE_COUNT",D(5.0));
c.define("m_drivers_keychron_mouse_8k_nordic_hid","SEPARATE_RATES_FIRMWARE",c.list(&[D(1.0),D(6.0),D(0.0)]));
c.define("m_drivers_keychron_mouse_8k_nordic_hid","CMD",c.literal("{\"version\":[0,129,0],\"status\":[1,129,1],\"profile\":[2,130,2],\"readButtons\":[3,129,1],\"writeButton\":[3,133,4],\"readSensor\":[4,129,1],\"writeSensor\":[4,188,2],\"readSystem\":[4,131,3],\"writeSystem\":[4,152,4],\"save\":[10,129,1]}")?);
c.define("m_drivers_keychron_mouse_8k_nordic_hid","BUTTONS",c.list(&[c.obj(&[(S("name"),S("Left")),
(S("index"),D(0.0))]),c.obj(&[(S("name"),S("Right")),
(S("index"),D(1.0))]),c.obj(&[(S("name"),S("Middle")),
(S("index"),D(2.0))]),c.obj(&[(S("name"),S("Back")),
(S("index"),D(4.0))]),c.obj(&[(S("name"),S("Forward")),
(S("index"),D(3.0))])]));
c.define("m_drivers_keychron_mouse_8k_nordic_hid","BUTTON_ACTIONS",c.literal("[[\"Left Click\",[1,0,240,0]],[\"Right Click\",[1,0,241,0]],[\"Middle Click\",[1,0,242,0]],[\"Back\",[1,0,243,0]],[\"Forward\",[1,0,244,0]],[\"DPI Loop\",[7,0,3,0]],[\"DPI +\",[7,0,1,0]],[\"DPI -\",[7,0,2,0]],[\"Disabled\",[0,0,0,0]]]")?);
c.define("m_drivers_keychron_mouse_8k_nordic_hid","MACRO_CODE",D(9.0));
c.define("m_drivers_keychron_mouse_8k_nordic_hid","Keychron8kNordicHidClient",{let class=c.class("Keychron8kNordicHidClient",U,c.func(v_Keychron8kNordicHidClient_fields_291,false,None,&[]),c.func(v_Keychron8kNordicHidClient_constructor_67,false,None,&[]),&[(true,false,"isSupported",c.func(v_Keychron8kNordicHidClient_isSupported_71,false,None,&[])),
(false,false,"open",c.func(v_Keychron8kNordicHidClient_open_75,true,None,&[])),
(false,false,"close",c.func(v_Keychron8kNordicHidClient_close_76,true,None,&[])),
(false,false,"getDpiOptions",c.func(v_Keychron8kNordicHidClient_getDpiOptions_78,false,None,&[])),
(false,false,"getDebounceOptions",c.func(v_Keychron8kNordicHidClient_getDebounceOptions_82,false,None,&[])),
(false,false,"getSleepOptions",c.func(v_Keychron8kNordicHidClient_getSleepOptions_86,false,None,&[])),
(false,false,"readStatus",c.func(v_Keychron8kNordicHidClient_readStatus_89,true,None,&[])),
(false,false,"setDpi",c.func(v_Keychron8kNordicHidClient_setDpi_115,true,None,&[])),
(false,false,"setDpiStageValue",c.func(v_Keychron8kNordicHidClient_setDpiStageValue_117,true,None,&[])),
(false,false,"setActiveDpiStage",c.func(v_Keychron8kNordicHidClient_setActiveDpiStage_129,true,None,&[])),
(false,false,"setDpiStageCount",c.func(v_Keychron8kNordicHidClient_setDpiStageCount_134,true,None,&[])),
(false,false,"setPollingRate",c.func(v_Keychron8kNordicHidClient_setPollingRate_140,true,None,&[])),
(false,false,"setLiftOffDistance",c.func(v_Keychron8kNordicHidClient_setLiftOffDistance_158,true,None,&[])),
(false,false,"setMotionSync",c.func(v_Keychron8kNordicHidClient_setMotionSync_163,true,None,&[])),
(false,false,"setAngleSnapping",c.func(v_Keychron8kNordicHidClient_setAngleSnapping_165,true,None,&[])),
(false,false,"setRippleControl",c.func(v_Keychron8kNordicHidClient_setRippleControl_167,true,None,&[])),
(false,false,"setPerformanceMode",c.func(v_Keychron8kNordicHidClient_setPerformanceMode_169,true,None,&[])),
(false,false,"setAngleTuning",c.func(v_Keychron8kNordicHidClient_setAngleTuning_171,true,None,&[])),
(false,false,"setDebounceTime",c.func(v_Keychron8kNordicHidClient_setDebounceTime_175,true,None,&[])),
(false,false,"setSleepTimeout",c.func(v_Keychron8kNordicHidClient_setSleepTimeout_179,true,None,&[])),
(false,false,"setProfile",c.func(v_Keychron8kNordicHidClient_setProfile_185,true,None,&[])),
(false,false,"setButtonMapping",c.func(v_Keychron8kNordicHidClient_setButtonMapping_193,true,None,&[])),
(false,true,"label",c.func(v_Keychron8kNordicHidClient_label_211,false,None,&[])),
(false,false,"gearSet",c.func(v_Keychron8kNordicHidClient_gearSet_212,false,None,&[])),
(false,false,"unreachableStatus",c.func(v_Keychron8kNordicHidClient_unreachableStatus_214,false,None,&[])),
(false,false,"writeFlag",c.func(v_Keychron8kNordicHidClient_writeFlag_216,true,None,&[])),
(false,false,"writeSensor",c.func(v_Keychron8kNordicHidClient_writeSensor_221,true,None,&[])),
(false,false,"writeSystem",c.func(v_Keychron8kNordicHidClient_writeSystem_223,true,None,&[])),
(false,false,"save",c.func(v_Keychron8kNordicHidClient_save_226,true,None,&[])),
(false,false,"requireDpi",c.func(v_Keychron8kNordicHidClient_requireDpi_229,false,None,&[])),
(false,false,"requireStage",c.func(v_Keychron8kNordicHidClient_requireStage_231,false,None,&[])),
(false,false,"readName",c.func(v_Keychron8kNordicHidClient_readName_234,true,None,&[])),
(false,false,"readIdentity",c.func(v_Keychron8kNordicHidClient_readIdentity_243,true,None,&[])),
(false,false,"readSensor",c.func(v_Keychron8kNordicHidClient_readSensor_250,true,None,&[])),
(false,false,"readSystem",c.func(v_Keychron8kNordicHidClient_readSystem_251,true,None,&[])),
(false,false,"readPower",c.func(v_Keychron8kNordicHidClient_readPower_252,true,None,&[])),
(false,false,"readButtons",c.func(v_Keychron8kNordicHidClient_readButtons_255,true,None,&[])),
(false,false,"request",c.func(v_Keychron8kNordicHidClient_request_265,true,None,&[])),
(false,false,"exchange",c.func(v_Keychron8kNordicHidClient_exchange_276,true,None,&[]))]);class});
Ok(U)
}
// callback @ 542
fn v_callback_5(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_bytes_2=caps[0];
let v___6=Cell::new(U);
let v_stage_7=Cell::new(U);
store(&v___6,arg(args,0));
store(&v_stage_7,arg(args,1));
Ok(c.list(&[c.call(c.load("m_drivers_keychron_mouse_8k_nordic_hid",super::m_drivers_keychron_mouse_8k_nordic_hid::init,"readU16")?,U,&[c.val(v_bytes_2),c.add(D(15.0),D(c.num(v_stage_7.get())*c.num(D(4.0))))])?,c.call(c.load("m_drivers_keychron_mouse_8k_nordic_hid",super::m_drivers_keychron_mouse_8k_nordic_hid::init,"readU16")?,U,&[c.val(v_bytes_2),c.add(D(17.0),D(c.num(v_stage_7.get())*c.num(D(4.0))))])?]))
}
// keychronNordicDecodeSensor @ 528
fn v_keychronNordicDecodeSensor_1(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_bytes_2=c.slot(U);
c.assign(v_bytes_2,arg(args,0));
{
let v_stageCount_3=Cell::new(U);
let v_angle_4=Cell::new(U);
store(&v_stageCount_3,c.method(c.global("Math"),S("min"),&[{let left=c.call(c.load("m_drivers_keychron_mouse_8k_nordic_hid",super::m_drivers_keychron_mouse_8k_nordic_hid::init,"countBits")?,U,&[{let left=c.get(c.val(v_bytes_2),D(14.0))?;if left.nil(){D(0.0)}else{left}}])?;if !c.truth(left){c.load("m_drivers_keychron_mouse_8k_nordic_hid",super::m_drivers_keychron_mouse_8k_nordic_hid::init,"DPI_STAGE_COUNT")?}else{left}},c.load("m_drivers_keychron_mouse_8k_nordic_hid",super::m_drivers_keychron_mouse_8k_nordic_hid::init,"DPI_STAGE_COUNT")?])?);
store(&v_angle_4,{let left=c.get(c.val(v_bytes_2),D(12.0))?;if left.nil(){D(0.0)}else{left}});
return Ok(c.obj(&[(S("angleSnapping"),c.call(c.global("Boolean"),U,&[c.get(c.val(v_bytes_2),D(4.0))?])?),
(S("rippleControl"),c.call(c.global("Boolean"),U,&[c.get(c.val(v_bytes_2),D(5.0))?])?),
(S("motionSync"),c.call(c.global("Boolean"),U,&[c.get(c.val(v_bytes_2),D(6.0))?])?),
(S("maxSpeed"),c.call(c.global("Boolean"),U,&[c.get(c.val(v_bytes_2),D(8.0))?])?),
(S("reserved"),c.list(&[{let left=c.get(c.val(v_bytes_2),D(7.0))?;if left.nil(){D(0.0)}else{left}},{let left=c.get(c.val(v_bytes_2),D(9.0))?;if left.nil(){D(0.0)}else{left}},{let left=c.get(c.val(v_bytes_2),D(10.0))?;if left.nil(){D(0.0)}else{left}}])),
(S("lod"),{let left=c.get(c.val(v_bytes_2),D(11.0))?;if left.nil(){D(0.0)}else{left}}),
(S("angle"),{if c.truth(B(c.cmp(v_angle_4.get(),c.load("m_drivers_keychron_mouse_8k_nordic_hid",super::m_drivers_keychron_mouse_8k_nordic_hid::init,"ANGLE_LIMIT")?)>0.0)){D(c.num(v_angle_4.get())-c.num(D(256.0)))}else{v_angle_4.get()}}),
(S("activeStage"),c.method(c.global("Math"),S("min"),&[{let left=c.get(c.val(v_bytes_2),D(13.0))?;if left.nil(){D(0.0)}else{left}},D(c.num(v_stageCount_3.get())-c.num(D(1.0)))])?),
(S("stageCount"),v_stageCount_3.get()),
(S("stages"),c.method(c.global("Array"),S("from"),&[c.obj(&[(S("length"),c.load("m_drivers_keychron_mouse_8k_nordic_hid",super::m_drivers_keychron_mouse_8k_nordic_hid::init,"DPI_STAGE_COUNT")?)]),c.func(v_callback_5,false,Some(this),&[v_bytes_2])])?),
(S("colors"),c.method(c.global("Array"),S("from"),&[c.method(c.val(v_bytes_2),S("slice"),&[D(43.0),D(58.0)])?])?)]));
}
Ok(U)
}
// callback @ 563
fn v_callback_11(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_packet_10=caps[0];
let v_x_12=Cell::new(U);
let v_y_13=Cell::new(U);
let v_stage_14=Cell::new(U);
let v_v_15=arg(args,0);store(&v_x_12,c.get(v_v_15,D(0.0))?);store(&v_y_13,c.get(v_v_15,D(1.0))?);
store(&v_stage_14,arg(args,1));
{

let _=c.call(c.load("m_drivers_keychron_mouse_8k_nordic_hid",super::m_drivers_keychron_mouse_8k_nordic_hid::init,"writeU16")?,U,&[c.val(v_packet_10),c.add(D(15.0),D(c.num(v_stage_14.get())*c.num(D(4.0)))),v_x_12.get()])?;
let _=c.call(c.load("m_drivers_keychron_mouse_8k_nordic_hid",super::m_drivers_keychron_mouse_8k_nordic_hid::init,"writeU16")?,U,&[c.val(v_packet_10),c.add(D(17.0),D(c.num(v_stage_14.get())*c.num(D(4.0)))),v_y_13.get()])?;
}
Ok(U)
}
// keychronNordicEncodeSensor @ 550
fn v_keychronNordicEncodeSensor_8(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_sensor_9=Cell::new(U);
store(&v_sensor_9,arg(args,0));
{
let v_packet_10=c.slot(U);
c.assign(v_packet_10,c.call(c.load("m_drivers_keychron_mouse_8k_nordic_hid",super::m_drivers_keychron_mouse_8k_nordic_hid::init,"commandPacket")?,U,&[c.get(c.load("m_drivers_keychron_mouse_8k_nordic_hid",super::m_drivers_keychron_mouse_8k_nordic_hid::init,"CMD")?,S("writeSensor"))?])?);
let _={let obj=c.val(v_packet_10);let key=D(4.0);c.set(obj,key,c.call(c.global("Number"),U,&[c.get(v_sensor_9.get(),S("angleSnapping"))?])?)?};
let _={let obj=c.val(v_packet_10);let key=D(5.0);c.set(obj,key,c.call(c.global("Number"),U,&[c.get(v_sensor_9.get(),S("rippleControl"))?])?)?};
let _={let obj=c.val(v_packet_10);let key=D(6.0);c.set(obj,key,c.call(c.global("Number"),U,&[c.get(v_sensor_9.get(),S("motionSync"))?])?)?};
let _={let obj=c.val(v_packet_10);let key=D(7.0);c.set(obj,key,c.get(c.get(v_sensor_9.get(),S("reserved"))?,D(0.0))?)?};
let _={let obj=c.val(v_packet_10);let key=D(8.0);c.set(obj,key,c.call(c.global("Number"),U,&[c.get(v_sensor_9.get(),S("maxSpeed"))?])?)?};
let _={let obj=c.val(v_packet_10);let key=D(9.0);c.set(obj,key,c.get(c.get(v_sensor_9.get(),S("reserved"))?,D(1.0))?)?};
let _={let obj=c.val(v_packet_10);let key=D(10.0);c.set(obj,key,c.get(c.get(v_sensor_9.get(),S("reserved"))?,D(2.0))?)?};
let _={let obj=c.val(v_packet_10);let key=D(11.0);c.set(obj,key,c.get(v_sensor_9.get(),S("lod"))?)?};
let _={let obj=c.val(v_packet_10);let key=D(12.0);c.set(obj,key,D((c.int(c.get(v_sensor_9.get(),S("angle"))?)&c.int(D(255.0)))as f64))?};
let _={let obj=c.val(v_packet_10);let key=D(13.0);c.set(obj,key,c.get(v_sensor_9.get(),S("activeStage"))?)?};
let _={let obj=c.val(v_packet_10);let key=D(14.0);c.set(obj,key,D(c.num(D((c.int(D(1.0))<<(c.int(c.get(v_sensor_9.get(),S("stageCount"))?)&31))as f64))-c.num(D(1.0))))?};
let _=c.method(c.get(v_sensor_9.get(),S("stages"))?,S("forEach"),&[c.func(v_callback_11,false,Some(this),&[v_packet_10])])?;
let _=c.method(c.val(v_packet_10),S("set"),&[c.method(c.get(v_sensor_9.get(),S("colors"))?,S("slice"),&[D(0.0),D(15.0)])?,D(43.0)])?;
return Ok(c.val(v_packet_10));
}
Ok(U)
}
// callback @ 577
fn v_callback_24(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_raw_25=Cell::new(U);
store(&v_raw_25,arg(args,0));
Ok({if c.truth(B(c.cmp(v_raw_25.get(),D(0.0))>0.0)){D(c.num(v_raw_25.get())-c.num(D(1.0)))}else{D(0.0)}})
}
// callback @ 571
fn v_callback_19(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_bytes_17=caps[0];
let v_levelAt_20=Cell::new(U);
let v_maskAt_21=Cell::new(U);
let v_tableAt_22=Cell::new(U);
store(&v_levelAt_20,arg(args,0));
store(&v_maskAt_21,arg(args,1));
store(&v_tableAt_22,arg(args,2));
{
let v_count_23=Cell::new(U);
store(&v_count_23,c.method(c.global("Math"),S("min"),&[{let left=c.call(c.load("m_drivers_keychron_mouse_8k_nordic_hid",super::m_drivers_keychron_mouse_8k_nordic_hid::init,"countBits")?,U,&[{let left=c.get(c.val(v_bytes_17),v_maskAt_21.get())?;if left.nil(){D(0.0)}else{left}}])?;if !c.truth(left){c.load("m_drivers_keychron_mouse_8k_nordic_hid",super::m_drivers_keychron_mouse_8k_nordic_hid::init,"POLLING_GEARS")?}else{left}},c.load("m_drivers_keychron_mouse_8k_nordic_hid",super::m_drivers_keychron_mouse_8k_nordic_hid::init,"POLLING_GEARS")?])?);
return Ok(c.obj(&[(S("level"),c.method(c.global("Math"),S("min"),&[{let left=c.get(c.val(v_bytes_17),v_levelAt_20.get())?;if left.nil(){D(0.0)}else{left}},D(c.num(v_count_23.get())-c.num(D(1.0)))])?),
(S("count"),v_count_23.get()),
(S("rates"),c.method(c.global("Array"),S("from"),&[c.method(c.val(v_bytes_17),S("slice"),&[v_tableAt_22.get(),c.add(v_tableAt_22.get(),c.load("m_drivers_keychron_mouse_8k_nordic_hid",super::m_drivers_keychron_mouse_8k_nordic_hid::init,"POLLING_GEARS")?)])?,c.func(v_callback_24,false,Some(this),&[])])?)]));
}
Ok(U)
}
// keychronNordicDecodeSystem @ 570
fn v_keychronNordicDecodeSystem_16(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_bytes_17=c.slot(U);
c.assign(v_bytes_17,arg(args,0));
{
let v_gears_18=Cell::new(U);
store(&v_gears_18,c.func(v_callback_19,false,Some(this),&[v_bytes_17]));
return Ok(c.obj(&[(S("sleepSeconds"),c.call(c.load("m_drivers_keychron_mouse_8k_nordic_hid",super::m_drivers_keychron_mouse_8k_nordic_hid::init,"readU16")?,U,&[c.val(v_bytes_17),D(4.0)])?),
(S("bleSleepSeconds"),c.call(c.load("m_drivers_keychron_mouse_8k_nordic_hid",super::m_drivers_keychron_mouse_8k_nordic_hid::init,"readU16")?,U,&[c.val(v_bytes_17),D(6.0)])?),
(S("debounceMs"),{let left=c.get(c.val(v_bytes_17),D(9.0))?;if left.nil(){D(0.0)}else{left}}),
(S("reserved"),c.method(c.global("Array"),S("from"),&[c.method(c.val(v_bytes_17),S("slice"),&[D(10.0),D(20.0)])?])?),
(S("gears"),c.list(&[c.call(v_gears_18.get(),U,&[D(8.0),D(20.0),D(21.0)])?,c.call(v_gears_18.get(),U,&[D(28.0),D(29.0),D(30.0)])?]))]));
}
Ok(U)
}
// callback @ 600
fn v_callback_36(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_packet_29=caps[0];
let v_tableAt_35=caps[1];
let v_rate_37=Cell::new(U);
let v_gear_38=Cell::new(U);
store(&v_rate_37,arg(args,0));
store(&v_gear_38,arg(args,1));
{

let _={let obj=c.val(v_packet_29);let key=c.add(c.val(v_tableAt_35),v_gear_38.get());c.set(obj,key,{if c.truth(B(c.cmp(v_rate_37.get(),D(0.0))>0.0)){c.add(v_rate_37.get(),D(1.0))}else{D(0.0)}})?};
}
Ok(U)
}
// callback @ 597
fn v_callback_31(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_packet_29=caps[0];
let v_gears_32=Cell::new(U);
let v_levelAt_33=Cell::new(U);
let v_maskAt_34=Cell::new(U);
let v_tableAt_35=c.slot(U);
store(&v_gears_32,arg(args,0));
store(&v_levelAt_33,arg(args,1));
store(&v_maskAt_34,arg(args,2));
c.assign(v_tableAt_35,arg(args,3));
{

let _={let obj=c.val(v_packet_29);let key=v_levelAt_33.get();c.set(obj,key,c.get(v_gears_32.get(),S("level"))?)?};
let _={let obj=c.val(v_packet_29);let key=v_maskAt_34.get();c.set(obj,key,D(c.num(D((c.int(D(1.0))<<(c.int(c.get(v_gears_32.get(),S("count"))?)&31))as f64))-c.num(D(1.0))))?};
let _=c.method(c.get(v_gears_32.get(),S("rates"))?,S("forEach"),&[c.func(v_callback_36,false,Some(this),&[v_packet_29,v_tableAt_35])])?;
}
Ok(U)
}
// keychronNordicEncodeSystem @ 589
fn v_keychronNordicEncodeSystem_26(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_system_27=Cell::new(U);
let v_separateRates_28=Cell::new(U);
store(&v_system_27,arg(args,0));
store(&v_separateRates_28,arg(args,1));
{
let v_packet_29=c.slot(U);
let v_writeGears_30=Cell::new(U);
c.assign(v_packet_29,c.call(c.load("m_drivers_keychron_mouse_8k_nordic_hid",super::m_drivers_keychron_mouse_8k_nordic_hid::init,"commandPacket")?,U,&[c.get(c.load("m_drivers_keychron_mouse_8k_nordic_hid",super::m_drivers_keychron_mouse_8k_nordic_hid::init,"CMD")?,S("writeSystem"))?])?);
if c.truth(v_separateRates_28.get()){let _={let obj=c.val(v_packet_29);let key=D(2.0);c.set(obj,key,D((c.int(D(128.0))|c.int(D(32.0)))as f64))?};}
let _=c.call(c.load("m_drivers_keychron_mouse_8k_nordic_hid",super::m_drivers_keychron_mouse_8k_nordic_hid::init,"writeU16")?,U,&[c.val(v_packet_29),D(4.0),c.get(v_system_27.get(),S("sleepSeconds"))?])?;
let _=c.call(c.load("m_drivers_keychron_mouse_8k_nordic_hid",super::m_drivers_keychron_mouse_8k_nordic_hid::init,"writeU16")?,U,&[c.val(v_packet_29),D(6.0),c.get(v_system_27.get(),S("bleSleepSeconds"))?])?;
let _={let obj=c.val(v_packet_29);let key=D(9.0);c.set(obj,key,c.get(v_system_27.get(),S("debounceMs"))?)?};
let _=c.method(c.val(v_packet_29),S("set"),&[c.method(c.get(v_system_27.get(),S("reserved"))?,S("slice"),&[D(0.0),D(10.0)])?,D(10.0)])?;
store(&v_writeGears_30,c.func(v_callback_31,false,Some(this),&[v_packet_29]));
let _=c.call(v_writeGears_30.get(),U,&[c.get(c.get(v_system_27.get(),S("gears"))?,D(0.0))?,D(8.0),D(20.0),D(21.0)])?;
if c.truth(v_separateRates_28.get()){let _=c.call(v_writeGears_30.get(),U,&[c.get(c.get(v_system_27.get(),S("gears"))?,D(1.0))?,D(28.0),D(29.0),D(30.0)])?;}
return Ok(c.val(v_packet_29));
}
Ok(U)
}
// callback @ 613
fn v_callback_45(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_code_40=caps[0];
let v_byte_46=Cell::new(U);
let v_index_47=Cell::new(U);
store(&v_byte_46,arg(args,0));
store(&v_index_47,arg(args,1));
Ok(B(c.eq(v_byte_46.get(),c.get(c.val(v_code_40),v_index_47.get())?)))
}
// callback @ 613
fn v_callback_42(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_code_40=caps[0];
let v_bytes_43=Cell::new(U);
let v_v_44=arg(args,0);store(&v_bytes_43,c.get(v_v_44,D(1.0))?);
Ok(c.method(v_bytes_43.get(),S("every"),&[c.func(v_callback_45,false,Some(this),&[v_code_40])])?)
}
// keychronNordicButtonLabel @ 610
fn v_keychronNordicButtonLabel_39(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_code_40=c.slot(U);
c.assign(v_code_40,arg(args,0));
{

if c.truth(B(c.eq(c.get(c.val(v_code_40),D(0.0))?,c.load("m_drivers_keychron_mouse_8k_nordic_hid",super::m_drivers_keychron_mouse_8k_nordic_hid::init,"MACRO_CODE")?))){return Ok(S("Macro"));}
return Ok({let left='v_opt_41: {c.get({let optional=c.method(c.load("m_drivers_keychron_mouse_8k_nordic_hid",super::m_drivers_keychron_mouse_8k_nordic_hid::init,"BUTTON_ACTIONS")?,S("find"),&[c.func(v_callback_42,false,Some(this),&[v_code_40])])?;if optional.nil(){break 'v_opt_41 U;}optional},D(0.0))?};if left.nil(){S("Custom")}else{left}});
}
Ok(U)
}
// commandPacket @ 615
fn v_commandPacket_48(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_command_49=Cell::new(U);
store(&v_command_49,arg(args,0));
{
let v_packet_50=Cell::new(U);
store(&v_packet_50,c.new_(c.global("Uint8Array"),&[c.load("m_drivers_keychron_mouse_8k_nordic_hid",super::m_drivers_keychron_mouse_8k_nordic_hid::init,"PACKET_LENGTH")?])?);
let _={let obj=v_packet_50.get();let key=D(0.0);c.set(obj,key,c.get(v_command_49.get(),D(0.0))?)?};
let _={let obj=v_packet_50.get();let key=D(2.0);c.set(obj,key,c.get(v_command_49.get(),D(1.0))?)?};
let _={let obj=v_packet_50.get();let key=D(3.0);c.set(obj,key,c.get(v_command_49.get(),D(2.0))?)?};
return Ok(v_packet_50.get());
}
Ok(U)
}
// callback @ 624
fn v_callback_53(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_command_52=caps[0];
let v_bytes_54=Cell::new(U);
store(&v_bytes_54,arg(args,0));
Ok({let left=B(c.eq(D((c.int({let left=c.get(v_bytes_54.get(),D(0.0))?;if left.nil(){D(0.0)}else{left}})&c.int(D(191.0)))as f64),c.get(c.val(v_command_52),D(0.0))?));if c.truth(left){B(c.eq(c.get(v_bytes_54.get(),D(3.0))?,c.get(c.val(v_command_52),D(2.0))?))}else{left}})
}
// replyTo @ 623
fn v_replyTo_51(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_command_52=c.slot(U);
c.assign(v_command_52,arg(args,0));
{

return Ok(c.func(v_callback_53,false,Some(this),&[v_command_52]));
}
Ok(U)
}
// countBits @ 626
fn v_countBits_55(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_value_56=Cell::new(U);
store(&v_value_56,arg(args,0));
{
let v_count_57=Cell::new(U);
store(&v_count_57,D(0.0));
{let v_rest_59=Cell::new(U);store(&v_rest_59,v_value_56.get());'v_loop_58: while c.truth(v_rest_59.get()){c.step()?;'v_loop_58_next: {let _={let old=v_count_57.get();let new=c.add(old,D((c.int(v_rest_59.get())&c.int(D(1.0)))as f64));store(&v_count_57,new);new};}let _={let old=v_rest_59.get();let new=D((c.int(old)>>(c.int(D(1.0))&31))as f64);store(&v_rest_59,new);new};}}
return Ok(v_count_57.get());
}
Ok(U)
}
// readU16 @ 632
fn v_readU16_60(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_bytes_61=Cell::new(U);
let v_offset_62=Cell::new(U);
store(&v_bytes_61,arg(args,0));
store(&v_offset_62,arg(args,1));
{

return Ok(D((c.int({let left=c.get(v_bytes_61.get(),v_offset_62.get())?;if left.nil(){D(0.0)}else{left}})|c.int(D((c.int({let left=c.get(v_bytes_61.get(),c.add(v_offset_62.get(),D(1.0)))?;if left.nil(){D(0.0)}else{left}})<<(c.int(D(8.0))&31))as f64)))as f64));
}
Ok(U)
}
// writeU16 @ 635
fn v_writeU16_63(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_bytes_64=Cell::new(U);
let v_offset_65=Cell::new(U);
let v_value_66=Cell::new(U);
store(&v_bytes_64,arg(args,0));
store(&v_offset_65,arg(args,1));
store(&v_value_66,arg(args,2));
{

let _={let obj=v_bytes_64.get();let key=v_offset_65.get();c.set(obj,key,D((c.int(v_value_66.get())&c.int(D(255.0)))as f64))?};
let _={let obj=v_bytes_64.get();let key=c.add(v_offset_65.get(),D(1.0));c.set(obj,key,D((c.int(D((c.int(v_value_66.get())>>(c.int(D(8.0))&31))as f64))&c.int(D(255.0)))as f64))?};
}
Ok(U)
}
// callback @ 115
fn v_callback_69(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_device_68=caps[0];
let v_mouse_70=Cell::new(U);
store(&v_mouse_70,arg(args,0));
Ok(B(c.eq(c.get(v_mouse_70.get(),S("productId"))?,c.get(c.val(v_device_68),S("productId"))?)))
}
// Keychron8kNordicHidClient_constructor @ 113
fn v_Keychron8kNordicHidClient_constructor_67(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_68=c.slot(U);
c.assign(v_device_68,arg(args,0));
{

let _={let obj=this;let key=S("device");c.set(obj,key,c.val(v_device_68))?};
let _={let obj=this;let key=S("receiver");c.set(obj,key,B(!c.truth(c.method(c.load("m_keychron_index",super::m_keychron_index::init,"KEYCHRON_8K_NORDIC_MICE")?,S("some"),&[c.func(v_callback_69,false,Some(this),&[v_device_68])])?)))?};
}
Ok(U)
}
// callback @ 120
fn v_callback_73(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_collection_74=Cell::new(U);
store(&v_collection_74,arg(args,0));
Ok({let left=B(c.eq(c.get(v_collection_74.get(),S("usagePage"))?,c.load("m_keychron_index",super::m_keychron_index::init,"KEYCHRON_4K_USAGE_PAGE")?));if c.truth(left){B(c.eq(c.get(v_collection_74.get(),S("usage"))?,c.load("m_keychron_index",super::m_keychron_index::init,"KEYCHRON_4K_USAGE")?))}else{left}})
}
// Keychron8kNordicHidClient_isSupported @ 117
fn v_Keychron8kNordicHidClient_isSupported_71(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_72=Cell::new(U);
store(&v_device_72,arg(args,0));
{

return Ok({let left={let left=B(c.eq(c.get(v_device_72.get(),S("vendorId"))?,c.load("m_keychron_index",super::m_keychron_index::init,"KEYCHRON_VENDOR_ID")?));if c.truth(left){c.method(c.load("m_keychron_index",super::m_keychron_index::init,"KEYCHRON_8K_NORDIC_PRODUCT_IDS")?,S("includes"),&[c.get(v_device_72.get(),S("productId"))?])?}else{left}};if c.truth(left){c.method(c.get(v_device_72.get(),S("collections"))?,S("some"),&[c.func(v_callback_73,false,Some(this),&[])])?}else{left}});
}
Ok(U)
}
// Keychron8kNordicHidClient_open @ 122
fn v_Keychron8kNordicHidClient_open_75(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

if c.truth(B(!c.truth(c.get(c.get(this,S("device"))?,S("opened"))?))){let _=c.wait(c.method(c.get(this,S("device"))?,S("open"),&[])?)?;}
if c.truth(B(!c.truth(c.get(this,S("listening"))?))){{

let _=c.method(c.get(this,S("device"))?,S("addEventListener"),&[S("inputreport"),c.get(this,S("onInputReport"))?])?;
let _={let obj=this;let key=S("listening");c.set(obj,key,B(true))?};
}}
}
Ok(U)
}
// Keychron8kNordicHidClient_close @ 130
fn v_Keychron8kNordicHidClient_close_76(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

if c.truth(c.get(this,S("listening"))?){{

let _=c.method(c.get(this,S("device"))?,S("removeEventListener"),&[S("inputreport"),c.get(this,S("onInputReport"))?])?;
let _={let obj=this;let key=S("listening");c.set(obj,key,B(false))?};
}}
let _='v_opt_77: {{let recv=c.get(this,S("waiter"))?;if recv.nil(){break 'v_opt_77 U;}c.method(recv,S("reject"),&[c.new_(c.global("Error"),&[c.concat(&[S("The "),c.get(this,S("label"))?,S(" was closed.")])])?])?}};
let _={let obj=this;let key=S("waiter");c.set(obj,key,Null)?};
if c.truth(c.get(c.get(this,S("device"))?,S("opened"))?){let _=c.wait(c.method(c.get(this,S("device"))?,S("close"),&[])?)?;}
}
Ok(U)
}
// callback @ 141
fn v_callback_79(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v___80=Cell::new(U);
let v_index_81=Cell::new(U);
store(&v___80,arg(args,0));
store(&v_index_81,arg(args,1));
Ok(c.add(c.load("m_drivers_keychron_mouse_8k_nordic_hid",super::m_drivers_keychron_mouse_8k_nordic_hid::init,"DPI_MIN")?,D(c.num(v_index_81.get())*c.num(c.load("m_drivers_keychron_mouse_8k_nordic_hid",super::m_drivers_keychron_mouse_8k_nordic_hid::init,"DPI_STEP")?))))
}
// Keychron8kNordicHidClient_getDpiOptions @ 140
fn v_Keychron8kNordicHidClient_getDpiOptions_78(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.method(c.global("Array"),S("from"),&[c.obj(&[(S("length"),c.add(D(c.num(D(c.num(c.load("m_drivers_keychron_mouse_8k_nordic_hid",super::m_drivers_keychron_mouse_8k_nordic_hid::init,"DPI_MAX")?)-c.num(c.load("m_drivers_keychron_mouse_8k_nordic_hid",super::m_drivers_keychron_mouse_8k_nordic_hid::init,"DPI_MIN")?)))/c.num(c.load("m_drivers_keychron_mouse_8k_nordic_hid",super::m_drivers_keychron_mouse_8k_nordic_hid::init,"DPI_STEP")?)),D(1.0)))]),c.func(v_callback_79,false,Some(this),&[])])?);
}
Ok(U)
}
// callback @ 144
fn v_callback_83(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v___84=Cell::new(U);
let v_ms_85=Cell::new(U);
store(&v___84,arg(args,0));
store(&v_ms_85,arg(args,1));
Ok(v_ms_85.get())
}
// Keychron8kNordicHidClient_getDebounceOptions @ 143
fn v_Keychron8kNordicHidClient_getDebounceOptions_82(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.method(c.global("Array"),S("from"),&[c.obj(&[(S("length"),c.add(c.load("m_drivers_keychron_mouse_8k_nordic_hid",super::m_drivers_keychron_mouse_8k_nordic_hid::init,"DEBOUNCE_MAX_MS")?,D(1.0)))]),c.func(v_callback_83,false,Some(this),&[])])?);
}
Ok(U)
}
// callback @ 147
fn v_callback_87(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_minutes_88=Cell::new(U);
store(&v_minutes_88,arg(args,0));
Ok(D(c.num(v_minutes_88.get())*c.num(D(60.0))))
}
// Keychron8kNordicHidClient_getSleepOptions @ 146
fn v_Keychron8kNordicHidClient_getSleepOptions_86(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.method(c.load("m_drivers_keychron_mouse_8k_nordic_hid",super::m_drivers_keychron_mouse_8k_nordic_hid::init,"SLEEP_MINUTES")?,S("map"),&[c.func(v_callback_87,false,Some(this),&[])])?);
}
Ok(U)
}
// callback @ 165
fn v_callback_99(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(Null)
}
// callback @ 169
fn v_callback_100(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_sensor_92=caps[0];
let v_level_101=Cell::new(U);
store(&v_level_101,arg(args,0));
Ok(B(c.eq(c.get(c.load("m_drivers_keychron_mouse_8k_nordic_hid",super::m_drivers_keychron_mouse_8k_nordic_hid::init,"LOD_BY_LEVEL")?,v_level_101.get())?,c.get(c.val(v_sensor_92),S("lod"))?)))
}
// callback @ 190
fn v_callback_104(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_x_105=Cell::new(U);
let v_v_106=arg(args,0);store(&v_x_105,c.get(v_v_106,D(0.0))?);
Ok(v_x_105.get())
}
// callback @ 208
fn v_callback_108(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_buttons_95=caps[0];
let v_button_109=Cell::new(U);
let v_index_110=Cell::new(U);
let v_v_111=arg(args,0);store(&v_button_109,c.get(v_v_111,S("name"))?);store(&v_index_110,c.get(v_v_111,S("index"))?);
Ok(c.list(&[v_button_109.get(),c.call(c.load("m_drivers_keychron_mouse_8k_nordic_hid",super::m_drivers_keychron_mouse_8k_nordic_hid::init,"keychronNordicButtonLabel")?,U,&[c.get(c.val(v_buttons_95),v_index_110.get())?])?]))
}
// callback @ 209
fn v_callback_112(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_label_113=Cell::new(U);
let v_v_114=arg(args,0);store(&v_label_113,c.get(v_v_114,D(0.0))?);
Ok(v_label_113.get())
}
// Keychron8kNordicHidClient_readStatus @ 150
fn v_Keychron8kNordicHidClient_readStatus_89(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_name_90=Cell::new(U);
let v_identity_91=Cell::new(U);
let v_sensor_92=c.slot(U);
let v_system_93=Cell::new(U);
let v_power_94=Cell::new(U);
let v_buttons_95=c.slot(U);
let v_gears_96=Cell::new(U);
let v_pollingRateHz_97=Cell::new(U);
let v_liftOffDistance_98=Cell::new(U);
store(&v_name_90,c.wait(c.method(this,S("readName"),&[])?)?);
store(&v_identity_91,U);
c.assign(v_sensor_92,U);
store(&v_system_93,U);
store(&v_power_94,U);
{let result=match (||->Result<Flow,V>{{

let _={store(&v_identity_91,c.wait(c.method(this,S("readIdentity"),&[])?)?)};
let _={c.assign(v_sensor_92,c.wait(c.method(this,S("readSensor"),&[])?)?)};
let _={store(&v_system_93,c.wait(c.method(this,S("readSystem"),&[])?)?)};
let _={store(&v_power_94,c.wait(c.method(this,S("readPower"),&[])?)?)};
}Ok(Flow::Next)})(){Err(caught)=>(||->Result<Flow,V>{{

return Ok(Flow::Return(c.method(this,S("unreachableStatus"),&[v_name_90.get()])?));
}Ok(Flow::Next)})(),other=>other};match result? {Flow::Next=>{},Flow::Return(v)=>{return Ok(v);},Flow::Break=>{unreachable!();},Flow::Continue=>{unreachable!();}}}
c.assign(v_buttons_95,c.wait(c.method(c.method(this,S("readButtons"),&[])?,S("catch"),&[c.func(v_callback_99,false,Some(this),&[])])?)?);
store(&v_gears_96,c.get(c.get(v_system_93.get(),S("gears"))?,c.method(this,S("gearSet"),&[v_identity_91.get()])?)?);
store(&v_pollingRateHz_97,{let left=c.get(c.load("m_drivers_keychron_mouse_8k_nordic_hid",super::m_drivers_keychron_mouse_8k_nordic_hid::init,"POLLING_RATES")?,{let left=c.get(c.get(v_gears_96.get(),S("rates"))?,c.get(v_gears_96.get(),S("level"))?)?;if left.nil(){D(-c.num(D(1.0)))}else{left}})?;if left.nil(){D(1000.0)}else{left}});
store(&v_liftOffDistance_98,{let left=c.method(c.method(c.global("Object"),S("keys"),&[c.load("m_drivers_keychron_mouse_8k_nordic_hid",super::m_drivers_keychron_mouse_8k_nordic_hid::init,"LOD_BY_LEVEL")?])?,S("find"),&[c.func(v_callback_100,false,Some(this),&[v_sensor_92])])?;if left.nil(){Null}else{left}});
return Ok({let v_obj_102=c.obj(&[]);c.set(v_obj_102,S("brand"),S("Keychron"))?;
c.set(v_obj_102,S("name"),v_name_90.get())?;
c.set(v_obj_102,S("ui"),c.obj(&[(S("family"),S("keychron-8k-nordic")),
(S("defaultDisplayName"),v_name_90.get()),
(S("hideUnsupportedPollingRates"),B(true)),
(S("forceShowBattery"),B(true)),
(S("statusNote"),S("Lift-off: Low is 0.7 mm, Medium is 1 mm, High is 2 mm.")),
(S("dpiStageEditor"),c.obj(&[(S("maxStages"),c.load("m_drivers_keychron_mouse_8k_nordic_hid",super::m_drivers_keychron_mouse_8k_nordic_hid::init,"DPI_STAGE_COUNT")?),
(S("countEditable"),B(true)),
(S("minDpi"),c.load("m_drivers_keychron_mouse_8k_nordic_hid",super::m_drivers_keychron_mouse_8k_nordic_hid::init,"DPI_MIN")?),
(S("maxDpi"),c.load("m_drivers_keychron_mouse_8k_nordic_hid",super::m_drivers_keychron_mouse_8k_nordic_hid::init,"DPI_MAX")?),
(S("stepDpi"),c.load("m_drivers_keychron_mouse_8k_nordic_hid",super::m_drivers_keychron_mouse_8k_nordic_hid::init,"DPI_STEP")?)]))]))?;
c.set(v_obj_102,S("batteryPercent"),{if c.truth(B(c.cmp(c.get(v_power_94.get(),S("percent"))?,D(100.0))<=0.0)){c.get(v_power_94.get(),S("percent"))?}else{Null}})?;
c.set(v_obj_102,S("batteryState"),{if c.truth(B(c.eq(c.get(v_power_94.get(),S("state"))?,D(2.0)))){S("Full")}else{{if c.truth(B(c.eq(c.get(v_power_94.get(),S("state"))?,D(1.0)))){S("Charging")}else{S("Discharging")}}}})?;
c.set(v_obj_102,S("dpi"),{let left='v_opt_103: {c.get({let optional=c.get(c.get(c.val(v_sensor_92),S("stages"))?,c.get(c.val(v_sensor_92),S("activeStage"))?)?;if optional.nil(){break 'v_opt_103 U;}optional},D(0.0))?};if left.nil(){D(800.0)}else{left}})?;
c.set(v_obj_102,S("dpiStages"),c.method(c.method(c.get(c.val(v_sensor_92),S("stages"))?,S("slice"),&[D(0.0),c.get(c.val(v_sensor_92),S("stageCount"))?])?,S("map"),&[c.func(v_callback_104,false,Some(this),&[])])?)?;
c.set(v_obj_102,S("activeDpiStage"),c.get(c.val(v_sensor_92),S("activeStage"))?)?;
c.set(v_obj_102,S("pollingRateHz"),v_pollingRateHz_97.get())?;
c.set(v_obj_102,S("supportedPollingRates"),c.list(&{let mut v_v_107=Vec::new();v_v_107.extend(c.items(c.load("m_drivers_keychron_mouse_8k_nordic_hid",super::m_drivers_keychron_mouse_8k_nordic_hid::init,"POLLING_RATES")?)?);v_v_107}))?;
c.set(v_obj_102,S("activeProfile"),c.add(c.get(v_power_94.get(),S("profile"))?,D(1.0)))?;
c.set(v_obj_102,S("profileCount"),c.load("m_drivers_keychron_mouse_8k_nordic_hid",super::m_drivers_keychron_mouse_8k_nordic_hid::init,"PROFILE_COUNT")?)?;
c.set(v_obj_102,S("connectionType"),{if c.truth(c.get(this,S("receiver"))?){S("Wireless")}else{S("Wired")}})?;
c.set(v_obj_102,S("connectionDetail"),{if c.truth(c.get(this,S("receiver"))?){S("2.4 GHz (Keychron Ultra-Link 8K)")}else{S("Wired USB")}})?;
c.set(v_obj_102,S("liftOffDistance"),v_liftOffDistance_98.get())?;
c.set(v_obj_102,S("supportedLiftOffDistances"),c.method(c.global("Object"),S("keys"),&[c.load("m_drivers_keychron_mouse_8k_nordic_hid",super::m_drivers_keychron_mouse_8k_nordic_hid::init,"LOD_BY_LEVEL")?])?)?;
c.set(v_obj_102,S("motionSync"),c.get(c.val(v_sensor_92),S("motionSync"))?)?;
c.set(v_obj_102,S("angleSnapping"),c.get(c.val(v_sensor_92),S("angleSnapping"))?)?;
c.set(v_obj_102,S("rippleControl"),c.get(c.val(v_sensor_92),S("rippleControl"))?)?;
c.set(v_obj_102,S("performanceMode"),c.get(c.val(v_sensor_92),S("maxSpeed"))?)?;
c.set(v_obj_102,S("angleTuning"),c.get(c.val(v_sensor_92),S("angle"))?)?;
c.set(v_obj_102,S("debounceMs"),c.get(v_system_93.get(),S("debounceMs"))?)?;
c.set(v_obj_102,S("sleepTimeout"),{if c.truth(B(c.cmp(c.get(v_system_93.get(),S("sleepSeconds"))?,D(0.0))>0.0)){c.get(v_system_93.get(),S("sleepSeconds"))?}else{Null}})?;
c.copy(v_obj_102,{if c.truth(c.val(v_buttons_95)){c.obj(&[(S("buttonMappings"),c.method(c.global("Object"),S("fromEntries"),&[c.method(c.load("m_drivers_keychron_mouse_8k_nordic_hid",super::m_drivers_keychron_mouse_8k_nordic_hid::init,"BUTTONS")?,S("map"),&[c.func(v_callback_108,false,Some(this),&[v_buttons_95])])?])?),
(S("buttonOptions"),c.method(c.load("m_drivers_keychron_mouse_8k_nordic_hid",super::m_drivers_keychron_mouse_8k_nordic_hid::init,"BUTTON_ACTIONS")?,S("map"),&[c.func(v_callback_112,false,Some(this),&[])])?)])}else{c.obj(&[])}})?;
c.set(v_obj_102,S("firmware"),c.list(&[c.get(v_identity_91.get(),S("firmware"))?]))?;v_obj_102});
}
Ok(U)
}
// Keychron8kNordicHidClient_setDpi @ 214
fn v_Keychron8kNordicHidClient_setDpi_115(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_dpi_116=Cell::new(U);
store(&v_dpi_116,arg(args,0));
{

let _=c.method(this,S("requireDpi"),&[v_dpi_116.get()])?;
return Ok(c.method(this,S("setDpiStageValue"),&[c.get(c.wait(c.method(this,S("readSensor"),&[])?)?,S("activeStage"))?,v_dpi_116.get()])?);
}
Ok(U)
}
// callback @ 223
fn v_callback_124(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_stage_118=caps[0];
let v_dpi_119=caps[1];
let v_pair_125=Cell::new(U);
let v_index_126=Cell::new(U);
store(&v_pair_125,arg(args,0));
store(&v_index_126,arg(args,1));
Ok({if c.truth(B(c.eq(v_index_126.get(),c.val(v_stage_118)))){c.list(&[c.val(v_dpi_119),c.val(v_dpi_119)])}else{v_pair_125.get()}})
}
// Keychron8kNordicHidClient_setDpiStageValue @ 218
fn v_Keychron8kNordicHidClient_setDpiStageValue_117(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_stage_118=c.slot(U);
let v_dpi_119=c.slot(U);
c.assign(v_stage_118,arg(args,0));
c.assign(v_dpi_119,arg(args,1));
{
let v_sensor_120=Cell::new(U);
let v_stages_121=Cell::new(U);
let v_x_122=Cell::new(U);
let v_y_123=Cell::new(U);
let _=c.method(this,S("requireDpi"),&[c.val(v_dpi_119)])?;
store(&v_sensor_120,c.wait(c.method(this,S("readSensor"),&[])?)?);
let _=c.method(this,S("requireStage"),&[c.val(v_stage_118),c.get(v_sensor_120.get(),S("stageCount"))?])?;
store(&v_stages_121,c.method(c.get(v_sensor_120.get(),S("stages"))?,S("map"),&[c.func(v_callback_124,false,Some(this),&[v_stage_118,v_dpi_119])])?);
let v_v_128={let left=c.get(c.get(c.wait(c.method(this,S("writeSensor"),&[{let v_obj_127=c.obj(&[]);c.copy(v_obj_127,v_sensor_120.get())?;
c.set(v_obj_127,S("stages"),v_stages_121.get())?;v_obj_127}])?)?,S("stages"))?,c.val(v_stage_118))?;if left.nil(){c.list(&[])}else{left}};store(&v_x_122,c.get(v_v_128,D(0.0))?);store(&v_y_123,c.get(v_v_128,D(1.0))?);
if c.truth({let left=B(!c.eq(v_x_122.get(),c.val(v_dpi_119)));if !c.truth(left){B(!c.eq(v_y_123.get(),c.val(v_dpi_119)))}else{left}}){return Err(c.new_(c.global("Error"),&[c.concat(&[S("The "),c.get(this,S("label"))?,S(" kept "),v_x_122.get(),S(" DPI on stage "),c.add(c.val(v_stage_118),D(1.0)),S(" instead of "),c.val(v_dpi_119),S(" DPI.")])])?);}
return Ok(c.val(v_dpi_119));
}
Ok(U)
}
// Keychron8kNordicHidClient_setActiveDpiStage @ 229
fn v_Keychron8kNordicHidClient_setActiveDpiStage_129(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_stage_130=Cell::new(U);
store(&v_stage_130,arg(args,0));
{
let v_sensor_131=Cell::new(U);
let v_confirmed_132=Cell::new(U);
store(&v_sensor_131,c.wait(c.method(this,S("readSensor"),&[])?)?);
let _=c.method(this,S("requireStage"),&[v_stage_130.get(),c.get(v_sensor_131.get(),S("stageCount"))?])?;
store(&v_confirmed_132,c.get(c.wait(c.method(this,S("writeSensor"),&[{let v_obj_133=c.obj(&[]);c.copy(v_obj_133,v_sensor_131.get())?;
c.set(v_obj_133,S("activeStage"),v_stage_130.get())?;v_obj_133}])?)?,S("activeStage"))?);
if c.truth(B(!c.eq(v_confirmed_132.get(),v_stage_130.get()))){return Err(c.new_(c.global("Error"),&[c.concat(&[S("The "),c.get(this,S("label"))?,S(" kept DPI stage "),c.add(v_confirmed_132.get(),D(1.0)),S(".")])])?);}
return Ok(v_confirmed_132.get());
}
Ok(U)
}
// Keychron8kNordicHidClient_setDpiStageCount @ 237
fn v_Keychron8kNordicHidClient_setDpiStageCount_134(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_count_135=Cell::new(U);
store(&v_count_135,arg(args,0));
{
let v_sensor_136=Cell::new(U);
let v_activeStage_137=Cell::new(U);
let v_confirmed_138=Cell::new(U);
if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_count_135.get()])?));if !c.truth(left){B(c.cmp(v_count_135.get(),D(1.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_count_135.get(),c.load("m_drivers_keychron_mouse_8k_nordic_hid",super::m_drivers_keychron_mouse_8k_nordic_hid::init,"DPI_STAGE_COUNT")?)>0.0)}else{left}}){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("The "),c.get(this,S("label"))?,S(" holds between 1 and "),c.load("m_drivers_keychron_mouse_8k_nordic_hid",super::m_drivers_keychron_mouse_8k_nordic_hid::init,"DPI_STAGE_COUNT")?,S(" DPI stages.")])])?);
}}
store(&v_sensor_136,c.wait(c.method(this,S("readSensor"),&[])?)?);
store(&v_activeStage_137,c.method(c.global("Math"),S("min"),&[c.get(v_sensor_136.get(),S("activeStage"))?,D(c.num(v_count_135.get())-c.num(D(1.0)))])?);
store(&v_confirmed_138,c.get(c.wait(c.method(this,S("writeSensor"),&[{let v_obj_139=c.obj(&[]);c.copy(v_obj_139,v_sensor_136.get())?;
c.set(v_obj_139,S("stageCount"),v_count_135.get())?;
c.set(v_obj_139,S("activeStage"),v_activeStage_137.get())?;v_obj_139}])?)?,S("stageCount"))?);
if c.truth(B(!c.eq(v_confirmed_138.get(),v_count_135.get()))){return Err(c.new_(c.global("Error"),&[c.concat(&[S("The "),c.get(this,S("label"))?,S(" kept "),v_confirmed_138.get(),S(" DPI stages instead of "),v_count_135.get(),S(".")])])?);}
return Ok(v_confirmed_138.get());
}
Ok(U)
}
// callback @ 263
fn v_callback_154(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_gears_146=caps[0];
let v_rate_142=caps[1];
let v_value_155=Cell::new(U);
let v_index_156=Cell::new(U);
store(&v_value_155,arg(args,0));
store(&v_index_156,arg(args,1));
Ok({if c.truth(B(c.eq(v_index_156.get(),c.get(c.val(v_gears_146),S("level"))?))){c.val(v_rate_142)}else{v_value_155.get()}})
}
// Keychron8kNordicHidClient_setPollingRate @ 252
fn v_Keychron8kNordicHidClient_setPollingRate_140(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_rateHz_141=Cell::new(U);
store(&v_rateHz_141,arg(args,0));
{
let v_rate_142=c.slot(U);
let v_identity_143=Cell::new(U);
let v_system_144=Cell::new(U);
let v_set_145=Cell::new(U);
let v_gears_146=c.slot(U);
let v_gear_147=Cell::new(U);
let v_next_148=Cell::new(U);
let v_updated_149=Cell::new(U);
let v_confirmed_150=Cell::new(U);
let v_actual_151=Cell::new(U);
c.assign(v_rate_142,c.method(c.load("m_drivers_keychron_mouse_8k_nordic_hid",super::m_drivers_keychron_mouse_8k_nordic_hid::init,"POLLING_RATES")?,S("indexOf"),&[v_rateHz_141.get()])?);
if c.truth(B(c.cmp(c.val(v_rate_142),D(0.0))<0.0)){return Err(c.new_(c.global("Error"),&[c.concat(&[S("The "),c.get(this,S("label"))?,S(" does not support "),v_rateHz_141.get(),S(" Hz.")])])?);}
store(&v_identity_143,c.wait(c.method(this,S("readIdentity"),&[])?)?);
store(&v_system_144,c.wait(c.method(this,S("readSystem"),&[])?)?);
store(&v_set_145,c.method(this,S("gearSet"),&[v_identity_143.get()])?);
c.assign(v_gears_146,c.get(c.get(v_system_144.get(),S("gears"))?,v_set_145.get())?);
store(&v_gear_147,c.method(c.method(c.get(c.val(v_gears_146),S("rates"))?,S("slice"),&[D(0.0),c.get(c.val(v_gears_146),S("count"))?])?,S("indexOf"),&[c.val(v_rate_142)])?);
store(&v_next_148,{if c.truth(B(c.cmp(v_gear_147.get(),D(0.0))>=0.0)){{let v_obj_152=c.obj(&[]);c.copy(v_obj_152,c.val(v_gears_146))?;
c.set(v_obj_152,S("level"),v_gear_147.get())?;v_obj_152}}else{{let v_obj_153=c.obj(&[]);c.copy(v_obj_153,c.val(v_gears_146))?;
c.set(v_obj_153,S("rates"),c.method(c.get(c.val(v_gears_146),S("rates"))?,S("map"),&[c.func(v_callback_154,false,Some(this),&[v_gears_146,v_rate_142])])?)?;v_obj_153}}});
store(&v_updated_149,{let v_obj_157=c.obj(&[]);c.copy(v_obj_157,v_system_144.get())?;
c.set(v_obj_157,S("gears"),{if c.truth(B(c.eq(v_set_145.get(),D(0.0)))){c.list(&[v_next_148.get(),c.get(c.get(v_system_144.get(),S("gears"))?,D(1.0))?])}else{c.list(&[c.get(c.get(v_system_144.get(),S("gears"))?,D(0.0))?,v_next_148.get()])}})?;v_obj_157});
store(&v_confirmed_150,c.get(c.get(c.wait(c.method(this,S("writeSystem"),&[v_updated_149.get()])?)?,S("gears"))?,v_set_145.get())?);
store(&v_actual_151,c.get(c.load("m_drivers_keychron_mouse_8k_nordic_hid",super::m_drivers_keychron_mouse_8k_nordic_hid::init,"POLLING_RATES")?,{let left=c.get(c.get(v_confirmed_150.get(),S("rates"))?,c.get(v_confirmed_150.get(),S("level"))?)?;if left.nil(){D(-c.num(D(1.0)))}else{left}})?);
if c.truth(B(!c.eq(v_actual_151.get(),v_rateHz_141.get()))){return Err(c.new_(c.global("Error"),&[c.concat(&[S("The "),c.get(this,S("label"))?,S(" kept "),{let left=v_actual_151.get();if left.nil(){S("an unknown rate")}else{left}},S(" Hz instead of "),v_rateHz_141.get(),S(" Hz.")])])?);}
return Ok(v_actual_151.get());
}
Ok(U)
}
// Keychron8kNordicHidClient_setLiftOffDistance @ 271
fn v_Keychron8kNordicHidClient_setLiftOffDistance_158(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_lod_159=Cell::new(U);
store(&v_lod_159,arg(args,0));
{
let v_code_160=Cell::new(U);
let v_confirmed_161=Cell::new(U);
store(&v_code_160,c.get(c.load("m_drivers_keychron_mouse_8k_nordic_hid",super::m_drivers_keychron_mouse_8k_nordic_hid::init,"LOD_BY_LEVEL")?,v_lod_159.get())?);
if c.truth(B(c.eq(v_code_160.get(),U))){return Err(c.new_(c.global("Error"),&[c.concat(&[S("The "),c.get(this,S("label"))?,S(" has no "),v_lod_159.get(),S(" lift-off distance.")])])?);}
store(&v_confirmed_161,c.get(c.wait(c.method(this,S("writeSensor"),&[{let v_obj_162=c.obj(&[]);c.copy(v_obj_162,c.wait(c.method(this,S("readSensor"),&[])?)?)?;
c.set(v_obj_162,S("lod"),v_code_160.get())?;v_obj_162}])?)?,S("lod"))?);
if c.truth(B(!c.eq(v_confirmed_161.get(),v_code_160.get()))){return Err(c.new_(c.global("Error"),&[c.concat(&[S("The "),c.get(this,S("label"))?,S(" kept lift-off code "),v_confirmed_161.get(),S(".")])])?);}
return Ok(v_lod_159.get());
}
Ok(U)
}
// Keychron8kNordicHidClient_setMotionSync @ 280
fn v_Keychron8kNordicHidClient_setMotionSync_163(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_enabled_164=Cell::new(U);
store(&v_enabled_164,arg(args,0));
{

return Ok(c.method(this,S("writeFlag"),&[S("motionSync"),v_enabled_164.get()])?);
}
Ok(U)
}
// Keychron8kNordicHidClient_setAngleSnapping @ 283
fn v_Keychron8kNordicHidClient_setAngleSnapping_165(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_enabled_166=Cell::new(U);
store(&v_enabled_166,arg(args,0));
{

return Ok(c.method(this,S("writeFlag"),&[S("angleSnapping"),v_enabled_166.get()])?);
}
Ok(U)
}
// Keychron8kNordicHidClient_setRippleControl @ 286
fn v_Keychron8kNordicHidClient_setRippleControl_167(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_enabled_168=Cell::new(U);
store(&v_enabled_168,arg(args,0));
{

return Ok(c.method(this,S("writeFlag"),&[S("rippleControl"),v_enabled_168.get()])?);
}
Ok(U)
}
// Keychron8kNordicHidClient_setPerformanceMode @ 289
fn v_Keychron8kNordicHidClient_setPerformanceMode_169(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_enabled_170=Cell::new(U);
store(&v_enabled_170,arg(args,0));
{

return Ok(c.method(this,S("writeFlag"),&[S("maxSpeed"),v_enabled_170.get()])?);
}
Ok(U)
}
// Keychron8kNordicHidClient_setAngleTuning @ 292
fn v_Keychron8kNordicHidClient_setAngleTuning_171(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_degrees_172=Cell::new(U);
store(&v_degrees_172,arg(args,0));
{
let v_confirmed_173=Cell::new(U);
if c.truth({let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_degrees_172.get()])?));if !c.truth(left){B(c.cmp(c.method(c.global("Math"),S("abs"),&[v_degrees_172.get()])?,c.load("m_drivers_keychron_mouse_8k_nordic_hid",super::m_drivers_keychron_mouse_8k_nordic_hid::init,"ANGLE_LIMIT")?)>0.0)}else{left}}){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("The "),c.get(this,S("label"))?,S(" angle must be a whole number between -"),c.load("m_drivers_keychron_mouse_8k_nordic_hid",super::m_drivers_keychron_mouse_8k_nordic_hid::init,"ANGLE_LIMIT")?,S(" and "),c.load("m_drivers_keychron_mouse_8k_nordic_hid",super::m_drivers_keychron_mouse_8k_nordic_hid::init,"ANGLE_LIMIT")?,S(" degrees.")])])?);
}}
store(&v_confirmed_173,c.get(c.wait(c.method(this,S("writeSensor"),&[{let v_obj_174=c.obj(&[]);c.copy(v_obj_174,c.wait(c.method(this,S("readSensor"),&[])?)?)?;
c.set(v_obj_174,S("angle"),v_degrees_172.get())?;v_obj_174}])?)?,S("angle"))?);
if c.truth(B(!c.eq(v_confirmed_173.get(),v_degrees_172.get()))){return Err(c.new_(c.global("Error"),&[c.concat(&[S("The "),c.get(this,S("label"))?,S(" kept a "),v_confirmed_173.get(),S("° sensor angle instead of "),v_degrees_172.get(),S("°.")])])?);}
return Ok(v_confirmed_173.get());
}
Ok(U)
}
// Keychron8kNordicHidClient_setDebounceTime @ 301
fn v_Keychron8kNordicHidClient_setDebounceTime_175(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_debounceMs_176=Cell::new(U);
store(&v_debounceMs_176,arg(args,0));
{
let v_confirmed_177=Cell::new(U);
if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_debounceMs_176.get()])?));if !c.truth(left){B(c.cmp(v_debounceMs_176.get(),D(0.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_debounceMs_176.get(),c.load("m_drivers_keychron_mouse_8k_nordic_hid",super::m_drivers_keychron_mouse_8k_nordic_hid::init,"DEBOUNCE_MAX_MS")?)>0.0)}else{left}}){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("The "),c.get(this,S("label"))?,S(" debounce must be between 0 and "),c.load("m_drivers_keychron_mouse_8k_nordic_hid",super::m_drivers_keychron_mouse_8k_nordic_hid::init,"DEBOUNCE_MAX_MS")?,S(" ms.")])])?);
}}
store(&v_confirmed_177,c.get(c.wait(c.method(this,S("writeSystem"),&[{let v_obj_178=c.obj(&[]);c.copy(v_obj_178,c.wait(c.method(this,S("readSystem"),&[])?)?)?;
c.set(v_obj_178,S("debounceMs"),v_debounceMs_176.get())?;v_obj_178}])?)?,S("debounceMs"))?);
if c.truth(B(!c.eq(v_confirmed_177.get(),v_debounceMs_176.get()))){return Err(c.new_(c.global("Error"),&[c.concat(&[S("The "),c.get(this,S("label"))?,S(" kept "),v_confirmed_177.get(),S(" ms debounce instead of "),v_debounceMs_176.get(),S(" ms.")])])?);}
return Ok(v_confirmed_177.get());
}
Ok(U)
}
// Keychron8kNordicHidClient_setSleepTimeout @ 311
fn v_Keychron8kNordicHidClient_setSleepTimeout_179(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_seconds_180=Cell::new(U);
store(&v_seconds_180,arg(args,0));
{
let v_minutes_181=Cell::new(U);
let v_system_182=Cell::new(U);
let v_confirmed_183=Cell::new(U);
store(&v_minutes_181,D(c.num(v_seconds_180.get())/c.num(D(60.0))));
if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_minutes_181.get()])?));if !c.truth(left){B(c.cmp(v_minutes_181.get(),D(1.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_minutes_181.get(),c.load("m_drivers_keychron_mouse_8k_nordic_hid",super::m_drivers_keychron_mouse_8k_nordic_hid::init,"SLEEP_MAX_MINUTES")?)>0.0)}else{left}}){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("The "),c.get(this,S("label"))?,S(" sleeps after 1 to "),c.load("m_drivers_keychron_mouse_8k_nordic_hid",super::m_drivers_keychron_mouse_8k_nordic_hid::init,"SLEEP_MAX_MINUTES")?,S(" whole minutes.")])])?);
}}
store(&v_system_182,c.wait(c.method(this,S("readSystem"),&[])?)?);
store(&v_confirmed_183,c.get(c.wait(c.method(this,S("writeSystem"),&[{let v_obj_184=c.obj(&[]);c.copy(v_obj_184,v_system_182.get())?;
c.set(v_obj_184,S("sleepSeconds"),v_seconds_180.get())?;
c.set(v_obj_184,S("bleSleepSeconds"),v_seconds_180.get())?;v_obj_184}])?)?,S("sleepSeconds"))?);
if c.truth(B(!c.eq(v_confirmed_183.get(),v_seconds_180.get()))){return Err(c.new_(c.global("Error"),&[c.concat(&[S("The "),c.get(this,S("label"))?,S(" kept a "),v_confirmed_183.get(),S(" s sleep timeout instead of "),v_seconds_180.get(),S(" s.")])])?);}
return Ok(v_confirmed_183.get());
}
Ok(U)
}
// callback @ 337
fn v_callback_191(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_resolve_192=Cell::new(U);
store(&v_resolve_192,arg(args,0));
Ok(c.call(c.global("setTimeout"),U,&[v_resolve_192.get(),D(150.0)])?)
}
// Keychron8kNordicHidClient_setProfile @ 323
fn v_Keychron8kNordicHidClient_setProfile_185(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_profile_186=Cell::new(U);
store(&v_profile_186,arg(args,0));
{
let v_packet_187=Cell::new(U);
let v_current_188=Cell::new(U);
if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_profile_186.get()])?));if !c.truth(left){B(c.cmp(v_profile_186.get(),D(1.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_profile_186.get(),c.load("m_drivers_keychron_mouse_8k_nordic_hid",super::m_drivers_keychron_mouse_8k_nordic_hid::init,"PROFILE_COUNT")?)>0.0)}else{left}}){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("The "),c.get(this,S("label"))?,S(" profile must be between 1 and "),c.load("m_drivers_keychron_mouse_8k_nordic_hid",super::m_drivers_keychron_mouse_8k_nordic_hid::init,"PROFILE_COUNT")?,S(".")])])?);
}}
let _=c.wait(c.method(this,S("readIdentity"),&[])?)?;
store(&v_packet_187,c.call(c.load("m_drivers_keychron_mouse_8k_nordic_hid",super::m_drivers_keychron_mouse_8k_nordic_hid::init,"commandPacket")?,U,&[c.get(c.load("m_drivers_keychron_mouse_8k_nordic_hid",super::m_drivers_keychron_mouse_8k_nordic_hid::init,"CMD")?,S("profile"))?])?);
let _={let obj=v_packet_187.get();let key=D(4.0);c.set(obj,key,D(c.num(v_profile_186.get())-c.num(D(1.0))))?};
let _=c.wait(c.method(this,S("request"),&[v_packet_187.get(),c.call(c.load("m_drivers_keychron_mouse_8k_nordic_hid",super::m_drivers_keychron_mouse_8k_nordic_hid::init,"replyTo")?,U,&[c.get(c.load("m_drivers_keychron_mouse_8k_nordic_hid",super::m_drivers_keychron_mouse_8k_nordic_hid::init,"CMD")?,S("profile"))?])?])?)?;
store(&v_current_188,D(-c.num(D(1.0))));
{let v_attempt_190=Cell::new(U);store(&v_attempt_190,D(0.0));'v_loop_189: while c.truth(B(c.cmp(v_attempt_190.get(),D(3.0))<0.0)){c.step()?;'v_loop_189_next: {{

let _={store(&v_current_188,c.get(c.wait(c.method(this,S("readPower"),&[])?)?,S("profile"))?)};
if c.truth(B(c.eq(v_current_188.get(),D(c.num(v_profile_186.get())-c.num(D(1.0)))))){return Ok(v_profile_186.get());}
let _=c.wait(c.new_(c.global("Promise"),&[c.func(v_callback_191,false,Some(this),&[])])?)?;
}}let _={let old=v_attempt_190.get();let new=c.add(old,D(1.0));store(&v_attempt_190,new);new};}}
return Err(c.new_(c.global("Error"),&[c.concat(&[S("The "),c.get(this,S("label"))?,S(" stayed on profile "),c.add(v_current_188.get(),D(1.0)),S(".")])])?);
}
Ok(U)
}
// callback @ 342
fn v_callback_201(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_button_194=caps[0];
let v_entry_202=Cell::new(U);
store(&v_entry_202,arg(args,0));
Ok(B(c.eq(c.get(v_entry_202.get(),S("name"))?,c.val(v_button_194))))
}
// callback @ 345
fn v_callback_204(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_action_195=caps[0];
let v_label_205=Cell::new(U);
let v_v_206=arg(args,0);store(&v_label_205,c.get(v_v_206,D(0.0))?);
Ok(B(c.eq(v_label_205.get(),c.val(v_action_195))))
}
// callback @ 352
fn v_callback_208(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_codes_198=caps[0];
let v_index_209=Cell::new(U);
let v_v_210=arg(args,0);store(&v_index_209,c.get(v_v_210,S("index"))?);
Ok(B(c.eq(c.call(c.load("m_drivers_keychron_mouse_8k_nordic_hid",super::m_drivers_keychron_mouse_8k_nordic_hid::init,"keychronNordicButtonLabel")?,U,&[c.get(c.val(v_codes_198),v_index_209.get())?])?,S("Left Click"))))
}
// Keychron8kNordicHidClient_setButtonMapping @ 341
fn v_Keychron8kNordicHidClient_setButtonMapping_193(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_button_194=c.slot(U);
let v_action_195=c.slot(U);
c.assign(v_button_194,arg(args,0));
c.assign(v_action_195,arg(args,1));
{
let v_slot_196=Cell::new(U);
let v_code_197=Cell::new(U);
let v_codes_198=c.slot(U);
let v_packet_199=Cell::new(U);
let v_confirmed_200=Cell::new(U);
store(&v_slot_196,c.method(c.load("m_drivers_keychron_mouse_8k_nordic_hid",super::m_drivers_keychron_mouse_8k_nordic_hid::init,"BUTTONS")?,S("find"),&[c.func(v_callback_201,false,Some(this),&[v_button_194])])?);
if c.truth(B(!c.truth(v_slot_196.get()))){return Err(c.new_(c.global("Error"),&[c.concat(&[S("The "),c.get(this,S("label"))?,S(" has no \""),c.val(v_button_194),S("\" button.")])])?);}
store(&v_code_197,'v_opt_203: {c.get({let optional=c.method(c.load("m_drivers_keychron_mouse_8k_nordic_hid",super::m_drivers_keychron_mouse_8k_nordic_hid::init,"BUTTON_ACTIONS")?,S("find"),&[c.func(v_callback_204,false,Some(this),&[v_action_195])])?;if optional.nil(){break 'v_opt_203 U;}optional},D(1.0))?});
if c.truth(B(!c.truth(v_code_197.get()))){return Err(c.new_(c.global("Error"),&[c.concat(&[S("Unknown button action \""),c.val(v_action_195),S("\".")])])?);}
c.assign(v_codes_198,c.wait(c.method(this,S("readButtons"),&[])?)?);
if c.truth(B(c.eq(c.call(c.load("m_drivers_keychron_mouse_8k_nordic_hid",super::m_drivers_keychron_mouse_8k_nordic_hid::init,"keychronNordicButtonLabel")?,U,&[c.get(c.val(v_codes_198),c.get(v_slot_196.get(),S("index"))?)?])?,c.val(v_action_195)))){return Ok(U);}
let _={let obj=c.val(v_codes_198);let key=c.get(v_slot_196.get(),S("index"))?;c.set(obj,key,c.list(&{let mut v_v_207=Vec::new();v_v_207.extend(c.items(v_code_197.get())?);v_v_207}))?};
if c.truth(B(!c.truth(c.method(c.load("m_drivers_keychron_mouse_8k_nordic_hid",super::m_drivers_keychron_mouse_8k_nordic_hid::init,"BUTTONS")?,S("some"),&[c.func(v_callback_208,false,Some(this),&[v_codes_198])])?))){{

return Err(c.new_(c.global("Error"),&[S("Keep at least one button as Left Click.")])?);
}}
store(&v_packet_199,c.call(c.load("m_drivers_keychron_mouse_8k_nordic_hid",super::m_drivers_keychron_mouse_8k_nordic_hid::init,"commandPacket")?,U,&[c.get(c.load("m_drivers_keychron_mouse_8k_nordic_hid",super::m_drivers_keychron_mouse_8k_nordic_hid::init,"CMD")?,S("writeButton"))?])?);
let _={let obj=v_packet_199.get();let key=D(4.0);c.set(obj,key,c.get(v_slot_196.get(),S("index"))?)?};
let _=c.method(v_packet_199.get(),S("set"),&[v_code_197.get(),D(5.0)])?;
let _=c.wait(c.method(this,S("request"),&[v_packet_199.get(),c.call(c.load("m_drivers_keychron_mouse_8k_nordic_hid",super::m_drivers_keychron_mouse_8k_nordic_hid::init,"replyTo")?,U,&[c.get(c.load("m_drivers_keychron_mouse_8k_nordic_hid",super::m_drivers_keychron_mouse_8k_nordic_hid::init,"CMD")?,S("writeButton"))?])?])?)?;
let _=c.wait(c.method(this,S("save"),&[])?)?;
store(&v_confirmed_200,c.call(c.load("m_drivers_keychron_mouse_8k_nordic_hid",super::m_drivers_keychron_mouse_8k_nordic_hid::init,"keychronNordicButtonLabel")?,U,&[c.get(c.wait(c.method(this,S("readButtons"),&[])?)?,c.get(v_slot_196.get(),S("index"))?)?])?);
if c.truth(B(!c.eq(v_confirmed_200.get(),c.val(v_action_195)))){return Err(c.new_(c.global("Error"),&[c.concat(&[S("The "),c.get(this,S("label"))?,S(" kept "),v_confirmed_200.get(),S(" on "),c.val(v_button_194),S(" instead of "),c.val(v_action_195),S(".")])])?);}
}
Ok(U)
}
// Keychron8kNordicHidClient_label @ 364
fn v_Keychron8kNordicHidClient_label_211(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok({let left=c.get(this,S("name"))?;if left.nil(){S("Keychron mouse")}else{left}});
}
Ok(U)
}
// Keychron8kNordicHidClient_gearSet @ 368
fn v_Keychron8kNordicHidClient_gearSet_212(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_identity_213=Cell::new(U);
store(&v_identity_213,arg(args,0));
{

return Ok({if c.truth({let left=c.get(this,S("receiver"))?;if c.truth(left){c.get(v_identity_213.get(),S("separateRates"))?}else{left}}){D(1.0)}else{D(0.0)}});
}
Ok(U)
}
// Keychron8kNordicHidClient_unreachableStatus @ 371
fn v_Keychron8kNordicHidClient_unreachableStatus_214(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_name_215=Cell::new(U);
store(&v_name_215,arg(args,0));
{

return Ok(c.obj(&[(S("brand"),S("Keychron")),
(S("name"),v_name_215.get()),
(S("ui"),c.obj(&[(S("family"),S("keychron-8k-nordic")),
(S("defaultDisplayName"),v_name_215.get()),
(S("settingsReady"),B(false)),
(S("statusNote"),{if c.truth(c.get(this,S("receiver"))?){S("The mouse did not answer through the receiver. Wake it and reconnect.")}else{S("The mouse did not answer its settings reads. Reconnect it and try again.")}})])),
(S("batteryPercent"),Null),
(S("batteryState"),S("Unknown")),
(S("dpi"),D(0.0)),
(S("pollingRateHz"),D(0.0)),
(S("activeProfile"),Null),
(S("connectionType"),{if c.truth(c.get(this,S("receiver"))?){S("Wireless")}else{S("Wired")}}),
(S("liftOffDistance"),Null),
(S("firmware"),{if c.truth(c.get(this,S("identity"))?){c.list(&[c.get(c.get(this,S("identity"))?,S("firmware"))?])}else{c.list(&[])}})]));
}
Ok(U)
}
// Keychron8kNordicHidClient_writeFlag @ 393
fn v_Keychron8kNordicHidClient_writeFlag_216(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_flag_217=Cell::new(U);
let v_enabled_218=Cell::new(U);
store(&v_flag_217,arg(args,0));
store(&v_enabled_218,arg(args,1));
{
let v_confirmed_219=Cell::new(U);
store(&v_confirmed_219,c.get(c.wait(c.method(this,S("writeSensor"),&[{let v_obj_220=c.obj(&[]);c.copy(v_obj_220,c.wait(c.method(this,S("readSensor"),&[])?)?)?;
c.set(v_obj_220,v_flag_217.get(),v_enabled_218.get())?;v_obj_220}])?)?,v_flag_217.get())?);
if c.truth(B(!c.eq(v_confirmed_219.get(),v_enabled_218.get()))){return Err(c.new_(c.global("Error"),&[c.concat(&[S("The "),c.get(this,S("label"))?,S(" kept "),v_flag_217.get(),S(" "),{if c.truth(v_confirmed_219.get()){S("on")}else{S("off")}},S(".")])])?);}
return Ok(v_confirmed_219.get());
}
Ok(U)
}
// Keychron8kNordicHidClient_writeSensor @ 399
fn v_Keychron8kNordicHidClient_writeSensor_221(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_next_222=Cell::new(U);
store(&v_next_222,arg(args,0));
{

let _=c.wait(c.method(this,S("request"),&[c.call(c.load("m_drivers_keychron_mouse_8k_nordic_hid",super::m_drivers_keychron_mouse_8k_nordic_hid::init,"keychronNordicEncodeSensor")?,U,&[v_next_222.get()])?,c.call(c.load("m_drivers_keychron_mouse_8k_nordic_hid",super::m_drivers_keychron_mouse_8k_nordic_hid::init,"replyTo")?,U,&[c.get(c.load("m_drivers_keychron_mouse_8k_nordic_hid",super::m_drivers_keychron_mouse_8k_nordic_hid::init,"CMD")?,S("writeSensor"))?])?])?)?;
let _=c.wait(c.method(this,S("save"),&[])?)?;
return Ok(c.wait(c.method(this,S("readSensor"),&[])?)?);
}
Ok(U)
}
// Keychron8kNordicHidClient_writeSystem @ 404
fn v_Keychron8kNordicHidClient_writeSystem_223(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_next_224=Cell::new(U);
store(&v_next_224,arg(args,0));
{
let v_identity_225=Cell::new(U);
store(&v_identity_225,c.wait(c.method(this,S("readIdentity"),&[])?)?);
let _=c.wait(c.method(this,S("request"),&[c.call(c.load("m_drivers_keychron_mouse_8k_nordic_hid",super::m_drivers_keychron_mouse_8k_nordic_hid::init,"keychronNordicEncodeSystem")?,U,&[v_next_224.get(),c.get(v_identity_225.get(),S("separateRates"))?])?,c.call(c.load("m_drivers_keychron_mouse_8k_nordic_hid",super::m_drivers_keychron_mouse_8k_nordic_hid::init,"replyTo")?,U,&[c.get(c.load("m_drivers_keychron_mouse_8k_nordic_hid",super::m_drivers_keychron_mouse_8k_nordic_hid::init,"CMD")?,S("writeSystem"))?])?])?)?;
let _=c.wait(c.method(this,S("save"),&[])?)?;
return Ok(c.wait(c.method(this,S("readSystem"),&[])?)?);
}
Ok(U)
}
// callback @ 411
fn v_callback_227(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_bytes_228=Cell::new(U);
store(&v_bytes_228,arg(args,0));
Ok(B(c.eq(D((c.int({let left=c.get(v_bytes_228.get(),D(0.0))?;if left.nil(){D(0.0)}else{left}})&c.int(D(191.0)))as f64),c.get(c.get(c.load("m_drivers_keychron_mouse_8k_nordic_hid",super::m_drivers_keychron_mouse_8k_nordic_hid::init,"CMD")?,S("save"))?,D(0.0))?)))
}
// Keychron8kNordicHidClient_save @ 410
fn v_Keychron8kNordicHidClient_save_226(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

let _=c.wait(c.method(this,S("request"),&[c.call(c.load("m_drivers_keychron_mouse_8k_nordic_hid",super::m_drivers_keychron_mouse_8k_nordic_hid::init,"commandPacket")?,U,&[c.get(c.load("m_drivers_keychron_mouse_8k_nordic_hid",super::m_drivers_keychron_mouse_8k_nordic_hid::init,"CMD")?,S("save"))?])?,c.func(v_callback_227,false,Some(this),&[])])?)?;
}
Ok(U)
}
// Keychron8kNordicHidClient_requireDpi @ 413
fn v_Keychron8kNordicHidClient_requireDpi_229(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_dpi_230=Cell::new(U);
store(&v_dpi_230,arg(args,0));
{

if c.truth({let left={let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_dpi_230.get()])?));if !c.truth(left){B(c.cmp(v_dpi_230.get(),c.load("m_drivers_keychron_mouse_8k_nordic_hid",super::m_drivers_keychron_mouse_8k_nordic_hid::init,"DPI_MIN")?)<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_dpi_230.get(),c.load("m_drivers_keychron_mouse_8k_nordic_hid",super::m_drivers_keychron_mouse_8k_nordic_hid::init,"DPI_MAX")?)>0.0)}else{left}};if !c.truth(left){B(!c.eq(D(c.num(v_dpi_230.get())%c.num(c.load("m_drivers_keychron_mouse_8k_nordic_hid",super::m_drivers_keychron_mouse_8k_nordic_hid::init,"DPI_STEP")?)),D(0.0)))}else{left}}){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("The "),c.get(this,S("label"))?,S(" DPI must be a multiple of "),c.load("m_drivers_keychron_mouse_8k_nordic_hid",super::m_drivers_keychron_mouse_8k_nordic_hid::init,"DPI_STEP")?,S(" between "),c.load("m_drivers_keychron_mouse_8k_nordic_hid",super::m_drivers_keychron_mouse_8k_nordic_hid::init,"DPI_MIN")?,S(" and "),c.load("m_drivers_keychron_mouse_8k_nordic_hid",super::m_drivers_keychron_mouse_8k_nordic_hid::init,"DPI_MAX")?,S(".")])])?);
}}
}
Ok(U)
}
// Keychron8kNordicHidClient_requireStage @ 418
fn v_Keychron8kNordicHidClient_requireStage_231(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_stage_232=Cell::new(U);
let v_stageCount_233=Cell::new(U);
store(&v_stage_232,arg(args,0));
store(&v_stageCount_233,arg(args,1));
{

if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_stage_232.get()])?));if !c.truth(left){B(c.cmp(v_stage_232.get(),D(0.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_stage_232.get(),v_stageCount_233.get())>=0.0)}else{left}}){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("DPI stage must be between 1 and "),v_stageCount_233.get(),S(".")])])?);
}}
}
Ok(U)
}
// callback @ 437
fn v_callback_238(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_bytes_239=Cell::new(U);
store(&v_bytes_239,arg(args,0));
Ok({let left=B(c.eq(c.get(v_bytes_239.get(),D(0.0))?,c.get(c.get(c.load("m_drivers_keychron_mouse_8k_nordic_hid",super::m_drivers_keychron_mouse_8k_nordic_hid::init,"CMD")?,S("status"))?,D(0.0))?));if c.truth(left){B(c.eq(c.get(v_bytes_239.get(),D(3.0))?,c.get(c.get(c.load("m_drivers_keychron_mouse_8k_nordic_hid",super::m_drivers_keychron_mouse_8k_nordic_hid::init,"CMD")?,S("status"))?,D(2.0))?))}else{left}})
}
// callback @ 444
fn v_callback_241(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_productId_235=caps[0];
let v_mouse_242=Cell::new(U);
store(&v_mouse_242,arg(args,0));
Ok(B(c.eq(c.get(v_mouse_242.get(),S("productId"))?,c.val(v_productId_235))))
}
// Keychron8kNordicHidClient_readName @ 430
fn v_Keychron8kNordicHidClient_readName_234(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_productId_235=c.slot(U);
let _=c.wait(c.method(this,S("open"),&[])?)?;
if c.truth(c.get(this,S("name"))?){return Ok(c.get(this,S("name"))?);}
c.assign(v_productId_235,c.get(c.get(this,S("device"))?,S("productId"))?);
if c.truth(c.get(this,S("receiver"))?){{
let v_handshake_236=Cell::new(U);
let v_vendorId_237=Cell::new(U);
store(&v_handshake_236,c.wait(c.method(this,S("request"),&[c.call(c.load("m_drivers_keychron_mouse_8k_nordic_hid",super::m_drivers_keychron_mouse_8k_nordic_hid::init,"commandPacket")?,U,&[c.get(c.load("m_drivers_keychron_mouse_8k_nordic_hid",super::m_drivers_keychron_mouse_8k_nordic_hid::init,"CMD")?,S("status"))?])?,c.func(v_callback_238,false,Some(this),&[]),B(false)])?)?);
store(&v_vendorId_237,c.call(c.load("m_drivers_keychron_mouse_8k_nordic_hid",super::m_drivers_keychron_mouse_8k_nordic_hid::init,"readU16")?,U,&[v_handshake_236.get(),D(6.0)])?);
if c.truth({let left=B(!c.eq(v_vendorId_237.get(),c.load("m_keychron_index",super::m_keychron_index::init,"KEYCHRON_VENDOR_ID")?));if c.truth(left){B(!c.eq(v_vendorId_237.get(),c.load("m_keychron_index",super::m_keychron_index::init,"LEMOKEY_VENDOR_ID")?))}else{left}}){{

return Err(c.new_(c.global("Error"),&[S("This Keychron receiver did not report a paired 8K Nordic mouse.")])?);
}}
let _={c.assign(v_productId_235,c.call(c.load("m_drivers_keychron_mouse_8k_nordic_hid",super::m_drivers_keychron_mouse_8k_nordic_hid::init,"readU16")?,U,&[v_handshake_236.get(),D(8.0)])?)};
}}
let _={let obj=this;let key=S("name");c.set(obj,key,{let left='v_opt_240: {c.get({let optional=c.method(c.load("m_keychron_index",super::m_keychron_index::init,"KEYCHRON_8K_NORDIC_MICE")?,S("find"),&[c.func(v_callback_241,false,Some(this),&[v_productId_235])])?;if optional.nil(){break 'v_opt_240 U;}optional},S("name"))?};if left.nil(){S("Keychron 8K mouse")}else{left}})?};
return Ok(c.get(this,S("name"))?);
}
Ok(U)
}
// callback @ 454
fn v_callback_247(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_part_248=Cell::new(U);
let v_index_249=Cell::new(U);
store(&v_part_248,arg(args,0));
store(&v_index_249,arg(args,1));
Ok(B(!c.eq(v_part_248.get(),c.get(c.load("m_drivers_keychron_mouse_8k_nordic_hid",super::m_drivers_keychron_mouse_8k_nordic_hid::init,"SEPARATE_RATES_FIRMWARE")?,v_index_249.get())?)))
}
// Keychron8kNordicHidClient_readIdentity @ 448
fn v_Keychron8kNordicHidClient_readIdentity_243(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_reply_244=Cell::new(U);
let v_version_245=Cell::new(U);
let v_newer_246=Cell::new(U);
let _=c.wait(c.method(this,S("readName"),&[])?)?;
if c.truth(c.get(this,S("identity"))?){return Ok(c.get(this,S("identity"))?);}
store(&v_reply_244,c.wait(c.method(this,S("request"),&[c.call(c.load("m_drivers_keychron_mouse_8k_nordic_hid",super::m_drivers_keychron_mouse_8k_nordic_hid::init,"commandPacket")?,U,&[c.get(c.load("m_drivers_keychron_mouse_8k_nordic_hid",super::m_drivers_keychron_mouse_8k_nordic_hid::init,"CMD")?,S("version"))?])?,c.call(c.load("m_drivers_keychron_mouse_8k_nordic_hid",super::m_drivers_keychron_mouse_8k_nordic_hid::init,"replyTo")?,U,&[c.get(c.load("m_drivers_keychron_mouse_8k_nordic_hid",super::m_drivers_keychron_mouse_8k_nordic_hid::init,"CMD")?,S("version"))?])?])?)?);
store(&v_version_245,c.list(&[{let left=c.get(v_reply_244.get(),D(9.0))?;if left.nil(){D(0.0)}else{left}},D((c.int({let left=c.get(v_reply_244.get(),D(8.0))?;if left.nil(){D(0.0)}else{left}})>>(c.int(D(4.0))&31))as f64),D((c.int({let left=c.get(v_reply_244.get(),D(8.0))?;if left.nil(){D(0.0)}else{left}})&c.int(D(15.0)))as f64)]));
store(&v_newer_246,c.method(v_version_245.get(),S("findIndex"),&[c.func(v_callback_247,false,Some(this),&[])])?);
let _={let obj=this;let key=S("identity");c.set(obj,key,c.obj(&[(S("firmware"),c.concat(&[S("v"),c.method(v_version_245.get(),S("join"),&[S(".")])?,S("")])),
(S("separateRates"),{let left=B(c.cmp(v_newer_246.get(),D(0.0))<0.0);if !c.truth(left){B(c.cmp(c.get(v_version_245.get(),v_newer_246.get())?,c.get(c.load("m_drivers_keychron_mouse_8k_nordic_hid",super::m_drivers_keychron_mouse_8k_nordic_hid::init,"SEPARATE_RATES_FIRMWARE")?,v_newer_246.get())?)>0.0)}else{left}})]))?};
return Ok(c.get(this,S("identity"))?);
}
Ok(U)
}
// Keychron8kNordicHidClient_readSensor @ 461
fn v_Keychron8kNordicHidClient_readSensor_250(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

let _=c.wait(c.method(this,S("readName"),&[])?)?;
return Ok(c.call(c.load("m_drivers_keychron_mouse_8k_nordic_hid",super::m_drivers_keychron_mouse_8k_nordic_hid::init,"keychronNordicDecodeSensor")?,U,&[c.wait(c.method(this,S("request"),&[c.call(c.load("m_drivers_keychron_mouse_8k_nordic_hid",super::m_drivers_keychron_mouse_8k_nordic_hid::init,"commandPacket")?,U,&[c.get(c.load("m_drivers_keychron_mouse_8k_nordic_hid",super::m_drivers_keychron_mouse_8k_nordic_hid::init,"CMD")?,S("readSensor"))?])?,c.call(c.load("m_drivers_keychron_mouse_8k_nordic_hid",super::m_drivers_keychron_mouse_8k_nordic_hid::init,"replyTo")?,U,&[c.get(c.load("m_drivers_keychron_mouse_8k_nordic_hid",super::m_drivers_keychron_mouse_8k_nordic_hid::init,"CMD")?,S("readSensor"))?])?])?)?])?);
}
Ok(U)
}
// Keychron8kNordicHidClient_readSystem @ 465
fn v_Keychron8kNordicHidClient_readSystem_251(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

let _=c.wait(c.method(this,S("readName"),&[])?)?;
return Ok(c.call(c.load("m_drivers_keychron_mouse_8k_nordic_hid",super::m_drivers_keychron_mouse_8k_nordic_hid::init,"keychronNordicDecodeSystem")?,U,&[c.wait(c.method(this,S("request"),&[c.call(c.load("m_drivers_keychron_mouse_8k_nordic_hid",super::m_drivers_keychron_mouse_8k_nordic_hid::init,"commandPacket")?,U,&[c.get(c.load("m_drivers_keychron_mouse_8k_nordic_hid",super::m_drivers_keychron_mouse_8k_nordic_hid::init,"CMD")?,S("readSystem"))?])?,c.call(c.load("m_drivers_keychron_mouse_8k_nordic_hid",super::m_drivers_keychron_mouse_8k_nordic_hid::init,"replyTo")?,U,&[c.get(c.load("m_drivers_keychron_mouse_8k_nordic_hid",super::m_drivers_keychron_mouse_8k_nordic_hid::init,"CMD")?,S("readSystem"))?])?])?)?])?);
}
Ok(U)
}
// Keychron8kNordicHidClient_readPower @ 469
fn v_Keychron8kNordicHidClient_readPower_252(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_bytes_253=Cell::new(U);
let v_state_254=Cell::new(U);
let _=c.wait(c.method(this,S("readName"),&[])?)?;
store(&v_bytes_253,c.wait(c.method(this,S("request"),&[c.call(c.load("m_drivers_keychron_mouse_8k_nordic_hid",super::m_drivers_keychron_mouse_8k_nordic_hid::init,"commandPacket")?,U,&[c.get(c.load("m_drivers_keychron_mouse_8k_nordic_hid",super::m_drivers_keychron_mouse_8k_nordic_hid::init,"CMD")?,S("status"))?])?,c.call(c.load("m_drivers_keychron_mouse_8k_nordic_hid",super::m_drivers_keychron_mouse_8k_nordic_hid::init,"replyTo")?,U,&[c.get(c.load("m_drivers_keychron_mouse_8k_nordic_hid",super::m_drivers_keychron_mouse_8k_nordic_hid::init,"CMD")?,S("status"))?])?])?)?);
store(&v_state_254,{let left=c.get(v_bytes_253.get(),D(10.0))?;if left.nil(){D(0.0)}else{left}});
return Ok(c.obj(&[(S("state"),{if c.truth(B(c.eq(v_state_254.get(),D(3.0)))){D(0.0)}else{v_state_254.get()}}),
(S("percent"),{let left=c.get(v_bytes_253.get(),D(11.0))?;if left.nil(){D(0.0)}else{left}}),
(S("profile"),c.method(c.global("Math"),S("min"),&[{let left=c.get(v_bytes_253.get(),D(12.0))?;if left.nil(){D(0.0)}else{left}},D(c.num(c.load("m_drivers_keychron_mouse_8k_nordic_hid",super::m_drivers_keychron_mouse_8k_nordic_hid::init,"PROFILE_COUNT")?)-c.num(D(1.0)))])?)]));
}
Ok(U)
}
// callback @ 483
fn v_callback_259(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_index_260=Cell::new(U);
let v_v_261=arg(args,0);store(&v_index_260,c.get(v_v_261,S("index"))?);
Ok(v_index_260.get())
}
// callback @ 484
fn v_callback_262(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_bytes_256=caps[0];
let v___263=Cell::new(U);
let v_index_264=Cell::new(U);
store(&v___263,arg(args,0));
store(&v_index_264,arg(args,1));
Ok(c.method(c.global("Array"),S("from"),&[c.method(c.val(v_bytes_256),S("slice"),&[c.add(D(4.0),D(c.num(v_index_264.get())*c.num(D(4.0)))),c.add(D(8.0),D(c.num(v_index_264.get())*c.num(D(4.0))))])?])?)
}
// Keychron8kNordicHidClient_readButtons @ 480
fn v_Keychron8kNordicHidClient_readButtons_255(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_bytes_256=c.slot(U);
let v_last_257=Cell::new(U);
let _=c.wait(c.method(this,S("readName"),&[])?)?;
c.assign(v_bytes_256,c.wait(c.method(this,S("request"),&[c.call(c.load("m_drivers_keychron_mouse_8k_nordic_hid",super::m_drivers_keychron_mouse_8k_nordic_hid::init,"commandPacket")?,U,&[c.get(c.load("m_drivers_keychron_mouse_8k_nordic_hid",super::m_drivers_keychron_mouse_8k_nordic_hid::init,"CMD")?,S("readButtons"))?])?,c.call(c.load("m_drivers_keychron_mouse_8k_nordic_hid",super::m_drivers_keychron_mouse_8k_nordic_hid::init,"replyTo")?,U,&[c.get(c.load("m_drivers_keychron_mouse_8k_nordic_hid",super::m_drivers_keychron_mouse_8k_nordic_hid::init,"CMD")?,S("readButtons"))?])?])?)?);
store(&v_last_257,c.method(c.global("Math"),S("max"),&{let mut v_v_258=Vec::new();v_v_258.extend(c.items(c.method(c.load("m_drivers_keychron_mouse_8k_nordic_hid",super::m_drivers_keychron_mouse_8k_nordic_hid::init,"BUTTONS")?,S("map"),&[c.func(v_callback_259,false,Some(this),&[])])?)?);v_v_258})?);
return Ok(c.method(c.global("Array"),S("from"),&[c.obj(&[(S("length"),c.add(v_last_257.get(),D(1.0)))]),c.func(v_callback_262,false,Some(this),&[v_bytes_256])])?);
}
Ok(U)
}
// Keychron8kNordicHidClient_request @ 487
fn v_Keychron8kNordicHidClient_request_265(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_packet_266=Cell::new(U);
let v_match_267=Cell::new(U);
let v_route_268=Cell::new(U);
store(&v_packet_266,arg(args,0));
store(&v_match_267,arg(args,1));
let v_v_269=arg(args,2);store(&v_route_268,if v_v_269.undef(){B(true)}else{v_v_269});
{
let v_routed_270=Cell::new(U);
let v_finished_271=Cell::new(U);
store(&v_routed_270,{let left=c.get(this,S("receiver"))?;if c.truth(left){v_route_268.get()}else{left}});
store(&v_finished_271,c.new_(c.global("Uint8Array"),&[c.call(c.load("m_orbital_index",super::m_orbital_index::init,"orbitalFinishPacket")?,U,&[v_packet_266.get(),v_routed_270.get()])?])?);
{let v_resends_273=Cell::new(U);store(&v_resends_273,{if c.truth(v_routed_270.get()){c.load("m_drivers_keychron_mouse_8k_nordic_hid",super::m_drivers_keychron_mouse_8k_nordic_hid::init,"RECEIVER_RESENDS")?}else{D(0.0)}});'v_loop_272: while true{c.step()?;'v_loop_272_next: {{
let v_reply_274=Cell::new(U);
store(&v_reply_274,c.wait(c.method(this,S("exchange"),&[v_finished_271.get(),v_match_267.get()])?)?);
if c.truth(v_reply_274.get()){return Ok(v_reply_274.get());}
if c.truth(B(c.eq(v_resends_273.get(),D(0.0)))){{

return Err(c.new_(c.global("Error"),&[{if c.truth(v_routed_270.get()){c.concat(&[S("The "),c.get(this,S("label"))?,S(" did not answer through the receiver. Wake the mouse and try again.")])}else{c.concat(&[S("The "),c.get(this,S("label"))?,S(" did not answer command 0x"),'v_opt_275: {{let recv=c.get(v_packet_266.get(),D(0.0))?;if recv.nil(){break 'v_opt_275 U;}c.method(recv,S("toString"),&[D(16.0)])?}},S(".")])}}])?);
}}
}}let _={let old=v_resends_273.get();let new=D(c.num(old)-c.num(D(1.0)));store(&v_resends_273,new);new};}}
}
Ok(U)
}
// callback @ 506
fn v_callback_283(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_resolve_280=caps[0];


{

let _={let obj=this;let key=S("waiter");c.set(obj,key,Null)?};
let _=c.call(c.val(v_resolve_280),U,&[Null])?;
}
Ok(U)
}
// callback @ 512
fn v_callback_284(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_timeout_282=caps[0];
let v_resolve_280=caps[1];
let v_bytes_285=Cell::new(U);
store(&v_bytes_285,arg(args,0));
{

let _=c.call(c.global("clearTimeout"),U,&[c.val(v_timeout_282)])?;
let _=c.call(c.val(v_resolve_280),U,&[v_bytes_285.get()])?;
}
Ok(U)
}
// callback @ 516
fn v_callback_286(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_timeout_282=caps[0];
let v_reject_281=caps[1];
let v_reason_287=Cell::new(U);
store(&v_reason_287,arg(args,0));
{

let _=c.call(c.global("clearTimeout"),U,&[c.val(v_timeout_282)])?;
let _=c.call(c.val(v_reject_281),U,&[v_reason_287.get()])?;
}
Ok(U)
}
// callback @ 521
fn v_callback_288(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_error_289=Cell::new(U);
store(&v_error_289,arg(args,0));
{

let _='v_opt_290: {{let recv=c.get(this,S("waiter"))?;if recv.nil(){break 'v_opt_290 U;}c.method(recv,S("reject"),&[c.new_(c.global("Error"),&[c.concat(&[S("Chrome could not write the "),c.get(this,S("label"))?,S(" HID report. "),{if c.truth(B(c.is_a(v_error_289.get(),c.global("Error")))){c.get(v_error_289.get(),S("message"))?}else{c.call(c.global("String"),U,&[v_error_289.get()])?}},S("")])])?])?}};
let _={let obj=this;let key=S("waiter");c.set(obj,key,Null)?};
}
Ok(U)
}
// callback @ 505
fn v_callback_279(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_match_278=caps[0];
let v_packet_277=caps[1];
let v_resolve_280=c.slot(U);
let v_reject_281=c.slot(U);
c.assign(v_resolve_280,arg(args,0));
c.assign(v_reject_281,arg(args,1));
{
let v_timeout_282=c.slot(U);
c.assign(v_timeout_282,c.call(c.global("setTimeout"),U,&[c.func(v_callback_283,false,Some(this),&[v_resolve_280]),c.load("m_drivers_keychron_mouse_8k_nordic_hid",super::m_drivers_keychron_mouse_8k_nordic_hid::init,"QUERY_TIMEOUT_MS")?])?);
let _={let obj=this;let key=S("waiter");c.set(obj,key,c.obj(&[(S("match"),c.val(v_match_278)),
(S("resolve"),c.func(v_callback_284,false,Some(this),&[v_timeout_282,v_resolve_280])),
(S("reject"),c.func(v_callback_286,false,Some(this),&[v_timeout_282,v_reject_281]))]))?};
let _=c.method(c.method(c.get(this,S("device"))?,S("sendReport"),&[D(0.0),c.val(v_packet_277)])?,S("catch"),&[c.func(v_callback_288,false,Some(this),&[])])?;
}
Ok(U)
}
// Keychron8kNordicHidClient_exchange @ 502
fn v_Keychron8kNordicHidClient_exchange_276(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_packet_277=c.slot(U);
let v_match_278=c.slot(U);
c.assign(v_packet_277,arg(args,0));
c.assign(v_match_278,arg(args,1));
{

if c.truth(c.get(this,S("waiter"))?){return Err(c.new_(c.global("Error"),&[c.concat(&[S("Another "),c.get(this,S("label"))?,S(" request is already in progress.")])])?);}
return Ok(c.wait(c.new_(c.global("Promise"),&[c.func(v_callback_279,false,Some(this),&[v_match_278,v_packet_277])])?)?);
}
Ok(U)
}
// callback @ 103
fn v_callback_292(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_event_293=Cell::new(U);
store(&v_event_293,arg(args,0));
{
let v_bytes_294=Cell::new(U);
let v_waiter_295=Cell::new(U);
if c.truth(B(!c.truth(c.get(this,S("waiter"))?))){return Ok(U);}
store(&v_bytes_294,c.new_(c.global("Uint8Array"),&[c.method(c.get(c.get(v_event_293.get(),S("data"))?,S("buffer"))?,S("slice"),&[c.get(c.get(v_event_293.get(),S("data"))?,S("byteOffset"))?,c.add(c.get(c.get(v_event_293.get(),S("data"))?,S("byteOffset"))?,c.get(c.get(v_event_293.get(),S("data"))?,S("byteLength"))?)])?])?);
if c.truth(B(!c.truth(c.method(c.get(this,S("waiter"))?,S("match"),&[v_bytes_294.get()])?))){return Ok(U);}
store(&v_waiter_295,c.get(this,S("waiter"))?);
let _={let obj=this;let key=S("waiter");c.set(obj,key,Null)?};
let _=c.method(v_waiter_295.get(),S("resolve"),&[v_bytes_294.get()])?;
}
Ok(U)
}
// Keychron8kNordicHidClient_fields @ 0
fn v_Keychron8kNordicHidClient_fields_291(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

let _={let obj=this;let key=S("device");c.set(obj,key,U)?};
let _={let obj=this;let key=S("receiver");c.set(obj,key,U)?};
let _={let obj=this;let key=S("listening");c.set(obj,key,B(false))?};
let _={let obj=this;let key=S("name");c.set(obj,key,Null)?};
let _={let obj=this;let key=S("identity");c.set(obj,key,Null)?};
let _={let obj=this;let key=S("waiter");c.set(obj,key,Null)?};
let _={let obj=this;let key=S("onInputReport");c.set(obj,key,c.func(v_callback_292,false,Some(this),&[]))?};
}
Ok(U)
}
