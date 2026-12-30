// Native Rust port of @openmouse/protocol 0.92.0. AGPL-3.0-or-later. See tools/translate.mjs.
// gearhub/index.js
use crate::*;
pub(super) fn init(c:&Ctx)->R{
let this=U;
c.define("m_gearhub_index","gearHubBluetoothPacket",c.func(v_gearHubBluetoothPacket_1,false,None,&[]));
c.define("m_gearhub_index","decodeButtonAction",c.func(v_decodeButtonAction_4,false,None,&[]));
c.define("m_gearhub_index","encodeButtonAction",c.func(v_encodeButtonAction_13,false,None,&[]));
c.define("m_gearhub_index","encodeCommand",c.func(v_encodeCommand_19,false,None,&[]));
c.define("m_gearhub_index","gearHubProfileFor",c.func(v_gearHubProfileFor_25,false,None,&[]));
c.define("m_gearhub_index","GEARHUB_VENDOR_ID",D(12625.0));
c.define("m_gearhub_index","GEARHUB_REPORT_ID",D(0.0));
c.define("m_gearhub_index","GEARHUB_REPORT_SIZE",D(64.0));
c.define("m_gearhub_index","GEARHUB_CMD_SIZE",D(9.0));
c.define("m_gearhub_index","GEARHUB_BLUETOOTH_USAGE_PAGE",D(65365.0));
c.define("m_gearhub_index","GEARHUB_BLUETOOTH_USAGE",D(514.0));
c.define("m_gearhub_index","GEARHUB_BLUETOOTH_REPORT_ID",D(6.0));
c.define("m_gearhub_index","GEARHUB_BLUETOOTH_REPORT_SIZE",D(65.0));
c.define("m_gearhub_index","GEARHUB_BLUETOOTH_ENVELOPE",D(85.0));
c.define("m_gearhub_index","GEARHUB_BLUETOOTH_BATTERY",D(119.0));
c.define("m_gearhub_index","GEARHUB_BLUETOOTH_SLEEPING",D(136.0));
c.define("m_gearhub_index","GEARHUB_MAX_DPI_STAGES",D(8.0));
c.define("m_gearhub_index","CMD",c.literal("{\"GET_FIRMWARE\":128,\"GET_USB_VERSION\":143,\"GET_OPTIONPARAM0\":211,\"SET_OPTIONPARAM0\":83,\"GET_DPI\":212,\"SET_DPI\":84,\"GET_KEYMATRIX\":208,\"SET_KEYMATRIX\":80}")?);
c.define("m_gearhub_index","DONGLE_CMD",c.obj(&[(S("SELECT_TARGET"),D(246.0)),
(S("GET_STATUS"),D(247.0)),
(S("NOTICE_READ"),D(252.0))]));
c.define("m_gearhub_index","TARGET_MOUSE",D(5.0));
c.define("m_gearhub_index","REPORT_RATE_ENCODE",c.obj(&[(S("8000"),D(129.0)),
(S("4000"),D(130.0)),
(S("2000"),D(132.0)),
(S("1000"),D(1.0)),
(S("500"),D(2.0)),
(S("250"),D(4.0)),
(S("125"),D(8.0))]));
c.define("m_gearhub_index","REPORT_RATE_DECODE",c.method(c.global("Object"),S("fromEntries"),&[c.method(c.method(c.global("Object"),S("entries"),&[c.load("m_gearhub_index",super::m_gearhub_index::init,"REPORT_RATE_ENCODE")?])?,S("map"),&[c.func(v_callback_27,false,Some(this),&[])])?])?);
c.define("m_gearhub_index","GEARHUB_RATES",c.method(c.method(c.method(c.global("Object"),S("keys"),&[c.load("m_gearhub_index",super::m_gearhub_index::init,"REPORT_RATE_ENCODE")?])?,S("map"),&[c.global("Number")])?,S("sort"),&[c.func(v_callback_31,false,Some(this),&[])])?);
c.define("m_gearhub_index","OPT0_REPORT_RATE",D(9.0));
c.define("m_gearhub_index","OPT0_DEBOUNCE",D(10.0));
c.define("m_gearhub_index","OPT0_FLAGS",D(12.0));
c.define("m_gearhub_index","OPT0_FLAG_RIPPLE",D((c.int(D(1.0))<<(c.int(D(2.0))&31))as f64));
c.define("m_gearhub_index","OPT0_SLEEP_BT",D(40.0));
c.define("m_gearhub_index","OPT0_SLEEP_24G",D(44.0));
c.define("m_gearhub_index","OPT0_STRAIGHT_CORRECTION",D(53.0));
c.define("m_gearhub_index","OPT0_SILENT_HEIGHT",D(52.0));
c.define("m_gearhub_index","GEARHUB_DEBOUNCE_MAX_MS",D(10.0));
c.define("m_gearhub_index","GEARHUB_SLEEP_OPTIONS",c.list(&[D(0.0),D(15.0),D(30.0),D(60.0),D(120.0),D(300.0)]));
c.define("m_gearhub_index","DPI_X_OFFSET",D(8.0));
c.define("m_gearhub_index","DPI_Y_OFFSET",D(24.0));
c.define("m_gearhub_index","DPI_RGB_OFFSET",D(40.0));
c.define("m_gearhub_index","GEARHUB_LIFT_OFF_LEVELS",c.literal("{\"PixArt PAW3950\":[\"Low\",\"Medium\",\"High\"],\"PixArt PAW3955\":[\"Low\",\"Medium\",\"High\"],\"PixArt PAW3395\":[\"Low\",\"High\"],\"PixArt (GearHub-V5)\":[\"Low\",\"Medium\",\"High\"]}")?);
c.define("m_gearhub_index","GEARHUB_BUTTONS",c.list(&[c.obj(&[(S("name"),S("Left")),
(S("slot"),D(0.0))]),c.obj(&[(S("name"),S("Right")),
(S("slot"),D(1.0))]),c.obj(&[(S("name"),S("Middle")),
(S("slot"),D(2.0))]),c.obj(&[(S("name"),S("Back")),
(S("slot"),D(3.0))]),c.obj(&[(S("name"),S("Forward")),
(S("slot"),D(4.0))]),c.obj(&[(S("name"),S("DPI")),
(S("slot"),D(5.0))])]));
c.define("m_gearhub_index","GEARHUB_BUTTON_ACTIONS",c.literal("[[\"Left Click\",[1,0,240,0]],[\"Right Click\",[1,0,241,0]],[\"Middle Click\",[1,0,242,0]],[\"Back\",[1,0,243,0]],[\"Forward\",[1,0,244,0]],[\"DPI Loop\",[20,0,0,0]],[\"DPI +\",[20,0,1,0]],[\"DPI -\",[0,2,0,20]],[\"Disabled\",[0,0,0,0]]]")?);
c.define("m_gearhub_index","GEARHUB_PRODUCTS",c.new_(c.global("Map"),&[c.list(&[c.list(&[D(16429.0),c.obj(&[(S("transport"),S("dongle"))])]),c.list(&[D(20487.0),c.obj(&[(S("transport"),S("dongle"))])]),c.list(&[D(16422.0),c.obj(&[(S("transport"),S("direct")),
(S("wiredPollingCeilingHz"),D(1000.0))])]),c.list(&[D(16428.0),c.obj(&[(S("transport"),S("bluetooth"))])])])])?);
c.define("m_gearhub_index","GEARHUB_RY6601_PRODUCTS",c.new_(c.global("Map"),&[c.list(&[c.list(&[D(20547.0),c.obj(&[(S("transport"),S("direct")),
(S("maxPollingHz"),D(1000.0))])]),c.list(&[D(20549.0),c.obj(&[(S("transport"),S("dongle")),
(S("maxPollingHz"),D(1000.0))])]),c.list(&[D(20540.0),c.obj(&[(S("transport"),S("bluetooth")),
(S("maxPollingHz"),D(1000.0))])])])])?);
c.define("m_gearhub_index","LINGBAO_M5_PRO_PROFILE",c.obj(&[(S("deviceId"),D(2285.0)),
(S("brand"),S("Lingbao")),
(S("model"),S("M5 Pro")),
(S("sensor"),S("PixArt PAW3395")),
(S("maxPollingHz"),D(8000.0)),
(S("minDpi"),D(50.0)),
(S("maxDpi"),D(26000.0)),
(S("dpiStep"),D(50.0))]));
c.define("m_gearhub_index","ATTACK_SHARK_R2_PROFILE",c.obj(&[(S("deviceId"),D(1893.0)),
(S("brand"),S("Attack Shark")),
(S("model"),S("R2")),
(S("sensor"),S("PixArt PAW3950")),
(S("maxPollingHz"),D(8000.0)),
(S("minDpi"),D(50.0)),
(S("maxDpi"),D(42000.0)),
(S("dpiStep"),D(50.0))]));
c.define("m_gearhub_index","ATTACK_SHARK_R3_PROFILE",c.obj(&[(S("deviceId"),D(1643.0)),
(S("brand"),S("Attack Shark")),
(S("model"),S("R3")),
(S("sensor"),S("PixArt PAW3395")),
(S("maxPollingHz"),D(8000.0)),
(S("minDpi"),D(50.0)),
(S("maxDpi"),D(26000.0)),
(S("dpiStep"),D(50.0))]));
c.define("m_gearhub_index","ATTACK_SHARK_R3_3950_PROFILE",{let v_obj_34=c.obj(&[]);c.copy(v_obj_34,c.load("m_gearhub_index",super::m_gearhub_index::init,"ATTACK_SHARK_R3_PROFILE")?)?;
c.set(v_obj_34,S("deviceId"),D(3309.0))?;
c.set(v_obj_34,S("sensor"),S("PixArt PAW3950"))?;
c.set(v_obj_34,S("maxDpi"),D(42000.0))?;v_obj_34});
c.define("m_gearhub_index","ATTACK_SHARK_X3_PRO_PROFILE",c.obj(&[(S("deviceId"),D(1660.0)),
(S("brand"),S("Attack Shark")),
(S("model"),S("X3 Pro")),
(S("sensor"),S("PixArt PAW3395")),
(S("maxPollingHz"),D(8000.0)),
(S("minDpi"),D(50.0)),
(S("maxDpi"),D(26000.0)),
(S("dpiStep"),D(50.0))]));
c.define("m_gearhub_index","AJAZZ_AJ159_APEX_PROFILE",c.obj(&[(S("deviceId"),D(1755.0)),
(S("brand"),S("AJAZZ")),
(S("model"),S("AJ159 Apex")),
(S("sensor"),S("PixArt PAW3950")),
(S("maxPollingHz"),D(8000.0)),
(S("minDpi"),D(50.0)),
(S("maxDpi"),D(42000.0)),
(S("dpiStep"),D(50.0)),
(S("buttons"),c.method(c.load("m_gearhub_index",super::m_gearhub_index::init,"GEARHUB_BUTTONS")?,S("map"),&[c.func(v_callback_35,false,Some(this),&[])])?),
(S("dpiStageCountIsCapacity"),B(true)),
(S("batteryPercentageOnly"),B(true))]));
c.define("m_gearhub_index","AJAZZ_AJ179_PRO_PROFILE",c.obj(&[(S("deviceId"),D(1851.0)),
(S("brand"),S("AJAZZ")),
(S("model"),S("AJ179 PRO")),
(S("sensor"),S("PixArt PAW3395")),
(S("maxPollingHz"),D(8000.0)),
(S("minDpi"),D(50.0)),
(S("maxDpi"),D(26000.0)),
(S("dpiStep"),D(50.0)),
(S("buttons"),c.method(c.load("m_gearhub_index",super::m_gearhub_index::init,"GEARHUB_BUTTONS")?,S("map"),&[c.func(v_callback_38,false,Some(this),&[])])?),
(S("dpiStageCountIsCapacity"),B(true)),
(S("batteryPercentageOnly"),B(true))]));
c.define("m_gearhub_index","GEARHUB_DEVICE_PROFILES",c.new_(c.global("Map"),&[c.list(&[c.list(&[c.get(c.load("m_gearhub_index",super::m_gearhub_index::init,"AJAZZ_AJ159_APEX_PROFILE")?,S("deviceId"))?,c.load("m_gearhub_index",super::m_gearhub_index::init,"AJAZZ_AJ159_APEX_PROFILE")?]),c.list(&[c.get(c.load("m_gearhub_index",super::m_gearhub_index::init,"AJAZZ_AJ179_PRO_PROFILE")?,S("deviceId"))?,c.load("m_gearhub_index",super::m_gearhub_index::init,"AJAZZ_AJ179_PRO_PROFILE")?]),c.list(&[c.get(c.load("m_gearhub_index",super::m_gearhub_index::init,"LINGBAO_M5_PRO_PROFILE")?,S("deviceId"))?,c.load("m_gearhub_index",super::m_gearhub_index::init,"LINGBAO_M5_PRO_PROFILE")?]),c.list(&[c.get(c.load("m_gearhub_index",super::m_gearhub_index::init,"ATTACK_SHARK_R2_PROFILE")?,S("deviceId"))?,c.load("m_gearhub_index",super::m_gearhub_index::init,"ATTACK_SHARK_R2_PROFILE")?]),c.list(&[D(3009.0),c.load("m_gearhub_index",super::m_gearhub_index::init,"ATTACK_SHARK_R2_PROFILE")?]),c.list(&[c.get(c.load("m_gearhub_index",super::m_gearhub_index::init,"ATTACK_SHARK_R3_PROFILE")?,S("deviceId"))?,c.load("m_gearhub_index",super::m_gearhub_index::init,"ATTACK_SHARK_R3_PROFILE")?]),c.list(&[D(3485.0),c.load("m_gearhub_index",super::m_gearhub_index::init,"ATTACK_SHARK_R3_PROFILE")?]),c.list(&[c.get(c.load("m_gearhub_index",super::m_gearhub_index::init,"ATTACK_SHARK_R3_3950_PROFILE")?,S("deviceId"))?,c.load("m_gearhub_index",super::m_gearhub_index::init,"ATTACK_SHARK_R3_3950_PROFILE")?]),c.list(&[D(3310.0),c.load("m_gearhub_index",super::m_gearhub_index::init,"ATTACK_SHARK_R3_3950_PROFILE")?]),c.list(&[c.get(c.load("m_gearhub_index",super::m_gearhub_index::init,"ATTACK_SHARK_X3_PRO_PROFILE")?,S("deviceId"))?,c.load("m_gearhub_index",super::m_gearhub_index::init,"ATTACK_SHARK_X3_PRO_PROFILE")?])])])?);
c.define("m_gearhub_index","GEARHUB_FALLBACK_PROFILE",c.obj(&[(S("deviceId"),D(0.0)),
(S("brand"),S("GearHub")),
(S("model"),S("V5 mouse")),
(S("sensor"),S("PixArt (GearHub-V5)")),
(S("maxPollingHz"),D(8000.0)),
(S("minDpi"),D(50.0)),
(S("maxDpi"),D(42000.0)),
(S("dpiStep"),D(50.0))]));
Ok(U)
}
// gearHubBluetoothPacket @ 33
fn v_gearHubBluetoothPacket_1(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_encoded_2=Cell::new(U);
store(&v_encoded_2,arg(args,0));
{
let v_packet_3=Cell::new(U);
if c.truth(B(c.cmp(c.get(v_encoded_2.get(),S("length"))?,c.load("m_gearhub_index",super::m_gearhub_index::init,"GEARHUB_REPORT_SIZE")?)>0.0)){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("GearHub Bluetooth command exceeds "),c.load("m_gearhub_index",super::m_gearhub_index::init,"GEARHUB_REPORT_SIZE")?,S(" bytes.")])])?);
}}
store(&v_packet_3,c.new_(c.global("Uint8Array"),&[c.load("m_gearhub_index",super::m_gearhub_index::init,"GEARHUB_BLUETOOTH_REPORT_SIZE")?])?);
let _={let obj=v_packet_3.get();let key=D(0.0);c.set(obj,key,c.load("m_gearhub_index",super::m_gearhub_index::init,"GEARHUB_BLUETOOTH_ENVELOPE")?)?};
let _=c.method(v_packet_3.get(),S("set"),&[v_encoded_2.get(),D(1.0)])?;
return Ok(v_packet_3.get());
}
Ok(U)
}
// callback @ 168
fn v_callback_10(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_bytes_5=caps[0];
let v_b_11=Cell::new(U);
let v_i_12=Cell::new(U);
store(&v_b_11,arg(args,0));
store(&v_i_12,arg(args,1));
Ok(B(c.eq(v_b_11.get(),c.get(c.val(v_bytes_5),v_i_12.get())?)))
}
// decodeButtonAction @ 166
fn v_decodeButtonAction_4(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_bytes_5=c.slot(U);
c.assign(v_bytes_5,arg(args,0));
{

{'v_loop_6: for elem in c.items(c.load("m_gearhub_index",super::m_gearhub_index::init,"GEARHUB_BUTTON_ACTIONS")?)?{c.step()?;let v_label_7=Cell::new(U);
let v_value_8=Cell::new(U);let v_v_9=elem;store(&v_label_7,c.get(v_v_9,D(0.0))?);store(&v_value_8,c.get(v_v_9,D(1.0))?);'v_loop_6_next: {{

if c.truth(c.method(v_value_8.get(),S("every"),&[c.func(v_callback_10,false,Some(this),&[v_bytes_5])])?){return Ok(v_label_7.get());}
}}}}
return Ok(S("Custom"));
}
Ok(U)
}
// callback @ 175
fn v_callback_16(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_label_14=caps[0];
let v_l_17=Cell::new(U);
let v_v_18=arg(args,0);store(&v_l_17,c.get(v_v_18,D(0.0))?);
Ok(B(c.eq(v_l_17.get(),c.val(v_label_14))))
}
// encodeButtonAction @ 174
fn v_encodeButtonAction_13(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_label_14=c.slot(U);
c.assign(v_label_14,arg(args,0));
{

return Ok({let left='v_opt_15: {c.get({let optional=c.method(c.load("m_gearhub_index",super::m_gearhub_index::init,"GEARHUB_BUTTON_ACTIONS")?,S("find"),&[c.func(v_callback_16,false,Some(this),&[v_label_14])])?;if optional.nil(){break 'v_opt_15 U;}optional},D(1.0))?};if left.nil(){Null}else{left}});
}
Ok(U)
}
// encodeCommand @ 178
fn v_encodeCommand_19(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_bytes_20=Cell::new(U);
store(&v_bytes_20,arg(args,0));
{
let v_out_21=Cell::new(U);
let v_sum_22=Cell::new(U);
store(&v_out_21,c.new_(c.global("Uint8Array"),&[c.method(c.global("Math"),S("max"),&[c.load("m_gearhub_index",super::m_gearhub_index::init,"GEARHUB_CMD_SIZE")?,c.get(v_bytes_20.get(),S("length"))?])?])?);
let _=c.method(v_out_21.get(),S("set"),&[v_bytes_20.get()])?;
store(&v_sum_22,D(0.0));
{let v_i_24=Cell::new(U);store(&v_i_24,D(0.0));'v_loop_23: while c.truth(B(c.cmp(v_i_24.get(),D(7.0))<0.0)){c.step()?;'v_loop_23_next: {let _={store(&v_sum_22,D((c.int(c.add(v_sum_22.get(),c.get(v_out_21.get(),v_i_24.get())?))&c.int(D(255.0)))as f64))};}let _={let old=v_i_24.get();let new=c.add(old,D(1.0));store(&v_i_24,new);old};}}
let _={let obj=v_out_21.get();let key=D(7.0);c.set(obj,key,D((c.int(D(c.num(D(255.0))-c.num(v_sum_22.get())))&c.int(D(255.0)))as f64))?};
return Ok(v_out_21.get());
}
Ok(U)
}
// gearHubProfileFor @ 369
fn v_gearHubProfileFor_25(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_deviceId_26=Cell::new(U);
store(&v_deviceId_26,arg(args,0));
{

return Ok({let left={let left=B(!c.loose(v_deviceId_26.get(),Null));if c.truth(left){c.method(c.load("m_gearhub_index",super::m_gearhub_index::init,"GEARHUB_DEVICE_PROFILES")?,S("get"),&[v_deviceId_26.get()])?}else{left}};if !c.truth(left){c.load("m_gearhub_index",super::m_gearhub_index::init,"GEARHUB_FALLBACK_PROFILE")?}else{left}});
}
Ok(U)
}
// callback @ 90
fn v_callback_27(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_hz_28=Cell::new(U);
let v_code_29=Cell::new(U);
let v_v_30=arg(args,0);store(&v_hz_28,c.get(v_v_30,D(0.0))?);store(&v_code_29,c.get(v_v_30,D(1.0))?);
Ok(c.list(&[v_code_29.get(),c.call(c.global("Number"),U,&[v_hz_28.get()])?]))
}
// callback @ 94
fn v_callback_31(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_a_32=Cell::new(U);
let v_b_33=Cell::new(U);
store(&v_a_32,arg(args,0));
store(&v_b_33,arg(args,1));
Ok(D(c.num(v_a_32.get())-c.num(v_b_33.get())))
}
// callback @ 310
fn v_callback_35(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_button_36=Cell::new(U);
store(&v_button_36,arg(args,0));
Ok({let v_obj_37=c.obj(&[]);c.copy(v_obj_37,v_button_36.get())?;
c.set(v_obj_37,S("slot"),{if c.truth(B(c.eq(c.get(v_button_36.get(),S("name"))?,S("Back")))){D(4.0)}else{{if c.truth(B(c.eq(c.get(v_button_36.get(),S("name"))?,S("Forward")))){D(3.0)}else{c.get(v_button_36.get(),S("slot"))?}}}})?;v_obj_37})
}
// callback @ 329
fn v_callback_38(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_button_39=Cell::new(U);
store(&v_button_39,arg(args,0));
Ok({let v_obj_40=c.obj(&[]);c.copy(v_obj_40,v_button_39.get())?;
c.set(v_obj_40,S("slot"),{if c.truth(B(c.eq(c.get(v_button_39.get(),S("name"))?,S("Back")))){D(4.0)}else{{if c.truth(B(c.eq(c.get(v_button_39.get(),S("name"))?,S("Forward")))){D(3.0)}else{c.get(v_button_39.get(),S("slot"))?}}}})?;v_obj_40})
}
