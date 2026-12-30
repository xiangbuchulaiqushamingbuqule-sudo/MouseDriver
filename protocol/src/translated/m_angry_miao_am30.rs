// Native Rust port of @openmouse/protocol 0.92.0. AGPL-3.0-or-later. See tools/translate.mjs.
// angry-miao/am30.js
use crate::*;
pub(super) fn init(c:&Ctx)->R{
let this=U;
c.define("m_angry_miao_am30","am30BluetoothPacket",c.func(v_am30BluetoothPacket_1,false,None,&[]));
c.define("m_angry_miao_am30","am30EncodeCommand",c.func(v_am30EncodeCommand_4,false,None,&[]));
c.define("m_angry_miao_am30","am30FirmwareLabels",c.func(v_am30FirmwareLabels_10,false,None,&[]));
c.define("m_angry_miao_am30","am30ReceiverFirmwareLabels",c.func(v_am30ReceiverFirmwareLabels_14,false,None,&[]));
c.define("m_angry_miao_am30","am30DecodeSpareBattery",c.func(v_am30DecodeSpareBattery_22,false,None,&[]));
c.define("m_angry_miao_am30","am30DecodeBattery",c.func(v_am30DecodeBattery_25,false,None,&[]));
c.define("m_angry_miao_am30","am30DecodeReceiverLight",c.func(v_am30DecodeReceiverLight_29,false,None,&[]));
c.define("m_angry_miao_am30","am30EncodeReceiverLight",c.func(v_am30EncodeReceiverLight_32,false,None,&[]));
c.define("m_angry_miao_am30","am30DecodeButtonAction",c.func(v_am30DecodeButtonAction_46,false,None,&[]));
c.define("m_angry_miao_am30","am30EncodeButtonAction",c.func(v_am30EncodeButtonAction_56,false,None,&[]));
c.define("m_angry_miao_am30","ANGRY_MIAO_VENDOR_ID",D(12625.0));
c.define("m_angry_miao_am30","ANGRY_MIAO_PRODUCT_NAME",c.pattern("angry\\s*miao|\\bAM\\s+INFINITY\\b","i"));
c.define("m_angry_miao_am30","AM30_REPORT_ID",D(0.0));
c.define("m_angry_miao_am30","AM30_REPORT_SIZE",D(64.0));
c.define("m_angry_miao_am30","AM30_USAGE_PAGE",D(65535.0));
c.define("m_angry_miao_am30","AM30_USAGE",D(2.0));
c.define("m_angry_miao_am30","AM30_BT_USAGE_PAGE",D(65365.0));
c.define("m_angry_miao_am30","AM30_BT_USAGE",D(514.0));
c.define("m_angry_miao_am30","AM30_BT_REPORT_ID",D(6.0));
c.define("m_angry_miao_am30","AM30_BT_REPORT_SIZE",D(65.0));
c.define("m_angry_miao_am30","AM30_BT_ENVELOPE",D(85.0));
c.define("m_angry_miao_am30","AM30_BT_BATTERY",D(119.0));
c.define("m_angry_miao_am30","AM30_BT_SLEEPING",D(136.0));
c.define("m_angry_miao_am30","AM30_CMD",c.obj(&[(S("GET_FIRMWARE"),D(128.0)),
(S("GET_DEVICE_ID"),D(143.0)),
(S("GET_OPTIONS"),D(211.0)),
(S("SET_OPTIONS"),D(83.0)),
(S("GET_DPI"),D(212.0)),
(S("SET_DPI"),D(84.0)),
(S("GET_KEYMATRIX"),D(208.0)),
(S("SET_KEYMATRIX"),D(80.0))]));
c.define("m_angry_miao_am30","AM30_RELAY",c.obj(&[(S("SELECT_TARGET"),D(246.0)),
(S("GET_STATUS"),D(247.0)),
(S("NOTICE_READ"),D(252.0)),
(S("SET_LENGTH"),D(254.0))]));
c.define("m_angry_miao_am30","AM30_TARGET_MOUSE",D(5.0));
c.define("m_angry_miao_am30","AM30_TARGET_NONE",D(0.0));
c.define("m_angry_miao_am30","AM30_RELAY_ATTEMPTS",D(3.0));
c.define("m_angry_miao_am30","AM30_RELAY_LENGTH",D(64.0));
c.define("m_angry_miao_am30","AM30_OPT0_REPORT_RATE",D(9.0));
c.define("m_angry_miao_am30","AM30_OPT0_DEBOUNCE",D(10.0));
c.define("m_angry_miao_am30","AM30_OPT0_FLAGS",D(12.0));
c.define("m_angry_miao_am30","AM30_OPT0_SLEEP_BT",D(40.0));
c.define("m_angry_miao_am30","AM30_OPT0_SLEEP_24G",D(44.0));
c.define("m_angry_miao_am30","AM30_OPT0_LIFT_OFF",D(52.0));
c.define("m_angry_miao_am30","AM30_OPT0_ANGLE_SNAP",D(53.0));
c.define("m_angry_miao_am30","AM30_RATE_ENCODE",c.obj(&[(S("125"),D(8.0)),
(S("250"),D(4.0)),
(S("500"),D(2.0)),
(S("1000"),D(1.0)),
(S("2000"),D(132.0)),
(S("4000"),D(130.0)),
(S("8000"),D(129.0))]));
c.define("m_angry_miao_am30","AM30_RATE_DECODE",c.method(c.global("Object"),S("fromEntries"),&[c.method(c.method(c.global("Object"),S("entries"),&[c.load("m_angry_miao_am30",super::m_angry_miao_am30::init,"AM30_RATE_ENCODE")?])?,S("map"),&[c.func(v_callback_62,false,Some(this),&[])])?])?);
c.define("m_angry_miao_am30","AM30_RATES",c.load("m_angry_miao_shared",super::m_angry_miao_shared::init,"ANGRY_MIAO_RATES")?);
c.define("m_angry_miao_am30","AM30_LIFT_OFF_LEVELS",c.load("m_angry_miao_shared",super::m_angry_miao_shared::init,"ANGRY_MIAO_LIFT_OFF_LEVELS")?);
c.define("m_angry_miao_am30","AM30_MAX_DPI_STAGES",D(8.0));
c.define("m_angry_miao_am30","AM30_DPI_X_OFFSET",D(8.0));
c.define("m_angry_miao_am30","AM30_DPI_Y_OFFSET",D(24.0));
c.define("m_angry_miao_am30","AM30_DPI_RGB_OFFSET",D(40.0));
c.define("m_angry_miao_am30","AM30_OPT0_DEBOUNCE_24G",D(61.0));
c.define("m_angry_miao_am30","AM30_OPT0_DEBOUNCE_BT",D(62.0));
c.define("m_angry_miao_am30","AM30_OPT0_FLAG_RIPPLE",D((c.int(D(1.0))<<(c.int(D(0.0))&31))as f64));
c.define("m_angry_miao_am30","AM30_OPT0_MOTION_SYNC",D(63.0));
c.define("m_angry_miao_am30","AM30_OPT0_LIGHT_COLOR",D(54.0));
c.define("m_angry_miao_am30","AM30_OPT0_LIGHT_COLOR_2",D(57.0));
c.define("m_angry_miao_am30","AM30_OPT0_LIGHT",D(60.0));
c.define("m_angry_miao_am30","AM30_SLEEP_NEVER",D(65535.0));
c.define("m_angry_miao_am30","AM30_SLEEP_OPTIONS",c.load("m_angry_miao_shared",super::m_angry_miao_shared::init,"ANGRY_MIAO_SLEEP_OPTIONS")?);
c.define("m_angry_miao_am30","AM30_DEBOUNCE_GEARS_MS",c.load("m_angry_miao_shared",super::m_angry_miao_shared::init,"ANGRY_MIAO_DEBOUNCE_GEARS_MS")?);
c.define("m_angry_miao_am30","AM30_DEBOUNCE_RAW",c.load("m_angry_miao_shared",super::m_angry_miao_shared::init,"ANGRY_MIAO_DEBOUNCE_RAW")?);
c.define("m_angry_miao_am30","am30DebounceGear",c.load("m_angry_miao_shared",super::m_angry_miao_shared::init,"angryMiaoDebounceGear")?);
c.define("m_angry_miao_am30","am30DebounceRaw",c.load("m_angry_miao_shared",super::m_angry_miao_shared::init,"angryMiaoDebounceRaw")?);
c.define("m_angry_miao_am30","AM30_GET_BATTERY",D(214.0));
c.define("m_angry_miao_am30","AM30_GET_BLAST_MODE",D(226.0));
c.define("m_angry_miao_am30","AM30_SET_BLAST_MODE",D(98.0));
c.define("m_angry_miao_am30","AM30_GET_PROFILE",D(133.0));
c.define("m_angry_miao_am30","AM30_SET_PROFILE",D(5.0));
c.define("m_angry_miao_am30","AM30_PROFILE_COUNT",D(2.0));
c.define("m_angry_miao_am30","AM30_GET_USB_VERSION",D(173.0));
c.define("m_angry_miao_am30","hexCode",c.func(v_callback_66,false,Some(this),&[]));
c.define("m_angry_miao_am30","AM30_RECEIVER_GET_USB_VERSION",D(240.0));
c.define("m_angry_miao_am30","AM30_RECEIVER_GET_RF_VERSION",D(251.0));
c.define("m_angry_miao_am30","AM30_RECEIVER_GET_LED_VERSION",D(174.0));
c.define("m_angry_miao_am30","AM30_STATUS_MOUSE_OFFLINE",D(4.0));
c.define("m_angry_miao_am30","AM30_STATUS_SPARE_BATTERY",D(10.0));
c.define("m_angry_miao_am30","AM30_RECEIVER_GET_LIGHT",D(136.0));
c.define("m_angry_miao_am30","AM30_RECEIVER_SET_LIGHT",D(8.0));
c.define("m_angry_miao_am30","AM30_RECEIVER_GET_LIGHT_SWITCH",D(135.0));
c.define("m_angry_miao_am30","AM30_RECEIVER_SET_LIGHT_SWITCH",D(7.0));
c.define("m_angry_miao_am30","AM30_RECEIVER_EFFECT_COUNT",D(8.0));
c.define("m_angry_miao_am30","AM30_RECEIVER_SPEEDS",c.list(&[D(1.0),D(2.0),D(3.0),D(4.0),D(5.0)]));
c.define("m_angry_miao_am30","AM30_RECEIVER_BRIGHTNESS",c.list(&[D(0.0),D(25.0),D(50.0),D(75.0),D(100.0)]));
c.define("m_angry_miao_am30","RECEIVER_CUSTOM_COLOR",D(7.0));
c.define("m_angry_miao_am30","RECEIVER_PRESETS",c.list(&[S("#ff0000"),S("#ff8800"),S("#ffff00"),S("#00ff00"),S("#00ffff"),S("#0000ff"),S("#8800ff")]));
c.define("m_angry_miao_am30","hex",c.func(v_callback_68,false,Some(this),&[]));
c.define("m_angry_miao_am30","AM30_BUTTON_ACTIONS",c.literal("[[\"Left Click\",[1,0,240,0]],[\"Right Click\",[1,0,241,0]],[\"Middle Click\",[1,0,242,0]],[\"Back\",[1,0,243,0]],[\"Forward\",[1,0,244,0]],[\"Scroll Up\",[1,0,245,1]],[\"Scroll Down\",[1,0,245,255]],[\"DPI Loop\",[20,0,0,0]],[\"DPI +\",[20,0,1,0]],[\"DPI -\",[20,0,2,0]],[\"Volume Up\",[3,0,233,0]],[\"Volume Down\",[3,0,234,0]],[\"Mute\",[3,0,226,0]],[\"Play/Pause\",[3,0,205,0]],[\"Disabled\",[0,0,0,0]]]")?);
c.define("m_angry_miao_am30","AM30_DEFAULT_BUTTON_MAPPINGS",c.obj(&[(S("Left"),S("Left Click")),
(S("Right"),S("Right Click")),
(S("Middle"),S("Middle Click")),
(S("Back"),S("Back")),
(S("Forward"),S("Forward")),
(S("Scroll Up"),S("Scroll Up")),
(S("Scroll Down"),S("Scroll Down"))]));
c.define("m_angry_miao_am30","ANGRY_MIAO_INFINITY_PROFILE",c.obj(&[(S("deviceId"),D(2222.0)),
(S("brand"),S("Angry Miao")),
(S("model"),S("Infinity .100")),
(S("sensor"),S("PixArt PAW3950")),
(S("maxPollingHz"),D(8000.0)),
(S("minDpi"),D(50.0)),
(S("maxDpi"),D(30000.0)),
(S("dpiStep"),D(50.0)),
(S("maxDpiStages"),c.load("m_angry_miao_am30",super::m_angry_miao_am30::init,"AM30_MAX_DPI_STAGES")?),
(S("defaultButtonMappings"),c.load("m_angry_miao_am30",super::m_angry_miao_am30::init,"AM30_DEFAULT_BUTTON_MAPPINGS")?),
(S("buttons"),c.list(&[c.obj(&[(S("name"),S("Left")),
(S("slot"),D(0.0))]),c.obj(&[(S("name"),S("Right")),
(S("slot"),D(1.0))]),c.obj(&[(S("name"),S("Middle")),
(S("slot"),D(2.0))]),c.obj(&[(S("name"),S("Back")),
(S("slot"),D(4.0))]),c.obj(&[(S("name"),S("Forward")),
(S("slot"),D(3.0))]),c.obj(&[(S("name"),S("Scroll Up")),
(S("slot"),D(14.0))]),c.obj(&[(S("name"),S("Scroll Down")),
(S("slot"),D(15.0))])]))]));
c.define("m_angry_miao_am30","ANGRY_MIAO_PROFILES",c.new_(c.global("Map"),&[c.list(&[c.list(&[c.get(c.load("m_angry_miao_am30",super::m_angry_miao_am30::init,"ANGRY_MIAO_INFINITY_PROFILE")?,S("deviceId"))?,c.load("m_angry_miao_am30",super::m_angry_miao_am30::init,"ANGRY_MIAO_INFINITY_PROFILE")?])])])?);
c.define("m_angry_miao_am30","ANGRY_MIAO_PRODUCTS",c.new_(c.global("Map"),&[c.list(&[c.list(&[D(16426.0),c.obj(&[(S("transport"),S("direct")),
(S("usagePage"),c.load("m_angry_miao_am30",super::m_angry_miao_am30::init,"AM30_USAGE_PAGE")?),
(S("usage"),c.load("m_angry_miao_am30",super::m_angry_miao_am30::init,"AM30_USAGE")?)])]),c.list(&[D(20487.0),c.obj(&[(S("transport"),S("dongle")),
(S("usagePage"),c.load("m_angry_miao_am30",super::m_angry_miao_am30::init,"AM30_USAGE_PAGE")?),
(S("usage"),c.load("m_angry_miao_am30",super::m_angry_miao_am30::init,"AM30_USAGE")?)])]),c.list(&[D(16428.0),c.obj(&[(S("transport"),S("bluetooth")),
(S("usagePage"),c.load("m_angry_miao_am30",super::m_angry_miao_am30::init,"AM30_BT_USAGE_PAGE")?),
(S("usage"),c.load("m_angry_miao_am30",super::m_angry_miao_am30::init,"AM30_BT_USAGE")?)])])])])?);
Ok(U)
}
// am30BluetoothPacket @ 30
fn v_am30BluetoothPacket_1(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_encoded_2=Cell::new(U);
store(&v_encoded_2,arg(args,0));
{
let v_packet_3=Cell::new(U);
store(&v_packet_3,c.new_(c.global("Uint8Array"),&[c.load("m_angry_miao_am30",super::m_angry_miao_am30::init,"AM30_BT_REPORT_SIZE")?])?);
let _={let obj=v_packet_3.get();let key=D(0.0);c.set(obj,key,c.load("m_angry_miao_am30",super::m_angry_miao_am30::init,"AM30_BT_ENVELOPE")?)?};
let _=c.method(v_packet_3.get(),S("set"),&[c.method(v_encoded_2.get(),S("subarray"),&[D(0.0),D(c.num(c.load("m_angry_miao_am30",super::m_angry_miao_am30::init,"AM30_BT_REPORT_SIZE")?)-c.num(D(1.0)))])?,D(1.0)])?;
return Ok(v_packet_3.get());
}
Ok(U)
}
// am30EncodeCommand @ 62
fn v_am30EncodeCommand_4(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_bytes_5=Cell::new(U);
store(&v_bytes_5,arg(args,0));
{
let v_out_6=Cell::new(U);
let v_sum_7=Cell::new(U);
store(&v_out_6,c.new_(c.global("Uint8Array"),&[c.method(c.global("Math"),S("max"),&[D(9.0),c.get(v_bytes_5.get(),S("length"))?])?])?);
let _=c.method(v_out_6.get(),S("set"),&[v_bytes_5.get()])?;
store(&v_sum_7,D(0.0));
{let v_i_9=Cell::new(U);store(&v_i_9,D(0.0));'v_loop_8: while c.truth(B(c.cmp(v_i_9.get(),D(7.0))<0.0)){c.step()?;'v_loop_8_next: {let _={store(&v_sum_7,D((c.int(c.add(v_sum_7.get(),c.get(v_out_6.get(),v_i_9.get())?))&c.int(D(255.0)))as f64))};}let _={let old=v_i_9.get();let new=c.add(old,D(1.0));store(&v_i_9,new);old};}}
let _={let obj=v_out_6.get();let key=D(7.0);c.set(obj,key,D((c.int(D(c.num(D(255.0))-c.num(v_sum_7.get())))&c.int(D(255.0)))as f64))?};
return Ok(v_out_6.get());
}
Ok(U)
}
// am30FirmwareLabels @ 126
fn v_am30FirmwareLabels_10(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_usbCode_11=Cell::new(U);
let v_socCode_12=Cell::new(U);
store(&v_usbCode_11,arg(args,0));
store(&v_socCode_12,arg(args,1));
{

return Ok(c.list(&{let mut v_v_13=Vec::new();v_v_13.extend(c.items({if c.truth(B(c.eq(v_socCode_12.get(),Null))){c.list(&[])}else{c.list(&[c.concat(&[S("Mouse SoC "),c.call(c.load("m_angry_miao_am30",super::m_angry_miao_am30::init,"hexCode")?,U,&[v_socCode_12.get()])?,S("")])])}})?);v_v_13.extend(c.items({if c.truth(B(c.eq(v_usbCode_11.get(),Null))){c.list(&[])}else{c.list(&[c.concat(&[S("Mouse USB "),c.call(c.load("m_angry_miao_am30",super::m_angry_miao_am30::init,"hexCode")?,U,&[v_usbCode_11.get()])?,S("")])])}})?);v_v_13}));
}
Ok(U)
}
// callback @ 138
fn v_callback_19(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_reply_20=Cell::new(U);
store(&v_reply_20,arg(args,0));
Ok(D((c.int(c.get(v_reply_20.get(),D(1.0))?)|c.int(D((c.int(c.get(v_reply_20.get(),D(2.0))?)<<(c.int(D(8.0))&31))as f64)))as f64))
}
// am30ReceiverFirmwareLabels @ 137
fn v_am30ReceiverFirmwareLabels_14(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_usb_15=Cell::new(U);
let v_rf_16=Cell::new(U);
let v_led_17=Cell::new(U);
store(&v_usb_15,arg(args,0));
store(&v_rf_16,arg(args,1));
store(&v_led_17,arg(args,2));
{
let v_le16_18=Cell::new(U);
store(&v_le16_18,c.func(v_callback_19,false,Some(this),&[]));
return Ok(c.list(&{let mut v_v_21=Vec::new();v_v_21.extend(c.items({if c.truth(v_usb_15.get()){c.list(&[c.concat(&[S("Receiver USB "),c.call(c.load("m_angry_miao_am30",super::m_angry_miao_am30::init,"hexCode")?,U,&[c.call(v_le16_18.get(),U,&[v_usb_15.get()])?])?,S("")])])}else{c.list(&[])}})?);v_v_21.extend(c.items({if c.truth(v_rf_16.get()){c.list(&[c.concat(&[S("Receiver RF 0x"),c.method(c.method(c.get(v_rf_16.get(),D(3.0))?,S("toString"),&[D(16.0)])?,S("padStart"),&[D(2.0),S("0")])?,S("")])])}else{c.list(&[])}})?);v_v_21.extend(c.items({if c.truth(v_led_17.get()){c.list(&[c.concat(&[S("Receiver LED "),c.call(c.load("m_angry_miao_am30",super::m_angry_miao_am30::init,"hexCode")?,U,&[c.call(v_le16_18.get(),U,&[v_led_17.get()])?])?,S("")])])}else{c.list(&[])}})?);v_v_21}));
}
Ok(U)
}
// am30DecodeSpareBattery @ 150
fn v_am30DecodeSpareBattery_22(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_status_23=Cell::new(U);
store(&v_status_23,arg(args,0));
{
let v_percent_24=Cell::new(U);
store(&v_percent_24,c.get(v_status_23.get(),c.load("m_angry_miao_am30",super::m_angry_miao_am30::init,"AM30_STATUS_SPARE_BATTERY")?)?);
if c.truth({let left=B(!c.truth(v_percent_24.get()));if !c.truth(left){B(c.cmp(v_percent_24.get(),D(100.0))>0.0)}else{left}}){return Ok(Null);}
return Ok(c.obj(&[(S("percent"),v_percent_24.get()),
(S("state"),{if c.truth(B(c.eq(v_percent_24.get(),D(100.0)))){S("Full")}else{S("Charging")}})]));
}
Ok(U)
}
// am30DecodeBattery @ 157
fn v_am30DecodeBattery_25(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_reply_26=Cell::new(U);
store(&v_reply_26,arg(args,0));
{
let v_percent_27=Cell::new(U);
let v_state_28=Cell::new(U);
store(&v_percent_27,{if c.truth({let left=B(!c.eq(c.get(v_reply_26.get(),D(2.0))?,D(0.0)));if c.truth(left){B(c.cmp(c.get(v_reply_26.get(),D(3.0))?,D(100.0))<=0.0)}else{left}}){c.get(v_reply_26.get(),D(3.0))?}else{Null}});
store(&v_state_28,{let left=c.get(c.list(&[S("Discharging"),S("Charging"),S("Full")]),c.get(v_reply_26.get(),D(1.0))?)?;if left.nil(){S("Unknown")}else{left}});
return Ok(c.obj(&[(S("percent"),v_percent_27.get()),
(S("state"),v_state_28.get())]));
}
Ok(U)
}
// am30DecodeReceiverLight @ 179
fn v_am30DecodeReceiverLight_29(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_light_30=Cell::new(U);
let v_power_31=Cell::new(U);
store(&v_light_30,arg(args,0));
store(&v_power_31,arg(args,1));
{

return Ok(c.obj(&[(S("enabled"),B(c.eq(c.get(v_power_31.get(),D(1.0))?,D(1.0)))),
(S("effect"),c.method(c.global("Math"),S("max"),&[D(1.0),c.method(c.global("Math"),S("min"),&[c.load("m_angry_miao_am30",super::m_angry_miao_am30::init,"AM30_RECEIVER_EFFECT_COUNT")?,c.get(v_light_30.get(),D(1.0))?])?])?),
(S("speed"),D(c.num(D(5.0))-c.num(c.method(c.global("Math"),S("min"),&[D(4.0),c.get(v_light_30.get(),D(2.0))?])?))),
(S("brightness"),D(c.num(c.method(c.global("Math"),S("min"),&[D(4.0),c.get(v_light_30.get(),D(3.0))?])?)*c.num(D(25.0)))),
(S("color"),{let left=c.get(c.load("m_angry_miao_am30",super::m_angry_miao_am30::init,"RECEIVER_PRESETS")?,c.get(v_light_30.get(),D(4.0))?)?;if left.nil(){c.call(c.load("m_angry_miao_am30",super::m_angry_miao_am30::init,"hex")?,U,&[c.method(v_light_30.get(),S("subarray"),&[D(5.0),D(8.0)])?])?}else{left}})]));
}
Ok(U)
}
// callback @ 209
fn v_callback_43(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_sum_44=Cell::new(U);
let v_b_45=Cell::new(U);
store(&v_sum_44,arg(args,0));
store(&v_b_45,arg(args,1));
Ok(c.add(v_sum_44.get(),v_b_45.get()))
}
// am30EncodeReceiverLight @ 189
fn v_am30EncodeReceiverLight_32(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_light_33=Cell::new(U);
store(&v_light_33,arg(args,0));
{
let v_effect_34=Cell::new(U);
let v_speed_35=Cell::new(U);
let v_brightness_36=Cell::new(U);
let v_color_37=Cell::new(U);
let v_match_38=Cell::new(U);
let v_rgb_39=Cell::new(U);
let v_fields_40=Cell::new(U);
let v_out_41=Cell::new(U);
let v_v_42=v_light_33.get();store(&v_effect_34,c.get(v_v_42,S("effect"))?);store(&v_speed_35,c.get(v_v_42,S("speed"))?);store(&v_brightness_36,c.get(v_v_42,S("brightness"))?);store(&v_color_37,c.get(v_v_42,S("color"))?);
if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_effect_34.get()])?));if !c.truth(left){B(c.cmp(v_effect_34.get(),D(1.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_effect_34.get(),c.load("m_angry_miao_am30",super::m_angry_miao_am30::init,"AM30_RECEIVER_EFFECT_COUNT")?)>0.0)}else{left}}){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("Receiver light effect must be 1.."),c.load("m_angry_miao_am30",super::m_angry_miao_am30::init,"AM30_RECEIVER_EFFECT_COUNT")?,S(".")])])?);
}}
if c.truth(B(!c.truth(c.method(c.load("m_angry_miao_am30",super::m_angry_miao_am30::init,"AM30_RECEIVER_SPEEDS")?,S("includes"),&[v_speed_35.get()])?))){return Err(c.new_(c.global("Error"),&[S("Receiver light speed must be 1..5.")])?);}
if c.truth(B(!c.truth(c.method(c.load("m_angry_miao_am30",super::m_angry_miao_am30::init,"AM30_RECEIVER_BRIGHTNESS")?,S("includes"),&[v_brightness_36.get()])?))){return Err(c.new_(c.global("Error"),&[S("Receiver light brightness must be 0..100 in 25 % steps.")])?);}
store(&v_match_38,c.method(c.pattern("^#?([0-9a-f]{6})$","i"),S("exec"),&[v_color_37.get()])?);
if c.truth(B(!c.truth(v_match_38.get()))){return Err(c.new_(c.global("Error"),&[c.concat(&[S("Invalid receiver light colour: "),v_color_37.get(),S(".")])])?);}
store(&v_rgb_39,c.call(c.global("parseInt"),U,&[c.get(v_match_38.get(),D(1.0))?,D(16.0)])?);
store(&v_fields_40,c.list(&[c.load("m_angry_miao_am30",super::m_angry_miao_am30::init,"AM30_RECEIVER_SET_LIGHT")?,v_effect_34.get(),{if c.truth(B(c.eq(v_effect_34.get(),D(1.0)))){D(0.0)}else{D(c.num(D(5.0))-c.num(v_speed_35.get()))}},D(c.num(v_brightness_36.get())/c.num(D(25.0))),c.load("m_angry_miao_am30",super::m_angry_miao_am30::init,"RECEIVER_CUSTOM_COLOR")?,D((c.int(D((c.int(v_rgb_39.get())>>(c.int(D(16.0))&31))as f64))&c.int(D(255.0)))as f64),D((c.int(D((c.int(v_rgb_39.get())>>(c.int(D(8.0))&31))as f64))&c.int(D(255.0)))as f64),D((c.int(v_rgb_39.get())&c.int(D(255.0)))as f64)]));
store(&v_out_41,c.new_(c.global("Uint8Array"),&[D(64.0)])?);
let _=c.method(v_out_41.get(),S("set"),&[v_fields_40.get()])?;
let _={let obj=v_out_41.get();let key=D(8.0);c.set(obj,key,D((c.int(D(c.num(D(255.0))-c.num(D((c.int(c.method(v_fields_40.get(),S("reduce"),&[c.func(v_callback_43,false,Some(this),&[]),D(0.0)])?)&c.int(D(255.0)))as f64))))&c.int(D(255.0)))as f64))?};
return Ok(v_out_41.get());
}
Ok(U)
}
// callback @ 235
fn v_callback_52(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_bytes_47=caps[0];
let v_b_53=Cell::new(U);
let v_i_54=Cell::new(U);
store(&v_b_53,arg(args,0));
store(&v_i_54,arg(args,1));
Ok(B(c.eq(v_b_53.get(),c.get(c.val(v_bytes_47),v_i_54.get())?)))
}
// callback @ 235
fn v_callback_49(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_bytes_47=caps[0];
let v_value_50=Cell::new(U);
let v_v_51=arg(args,0);store(&v_value_50,c.get(v_v_51,D(1.0))?);
Ok(c.method(v_value_50.get(),S("every"),&[c.func(v_callback_52,false,Some(this),&[v_bytes_47])])?)
}
// am30DecodeButtonAction @ 234
fn v_am30DecodeButtonAction_46(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_bytes_47=c.slot(U);
c.assign(v_bytes_47,arg(args,0));
{
let v_match_48=Cell::new(U);
store(&v_match_48,c.method(c.load("m_angry_miao_am30",super::m_angry_miao_am30::init,"AM30_BUTTON_ACTIONS")?,S("find"),&[c.func(v_callback_49,false,Some(this),&[v_bytes_47])])?);
return Ok({let left='v_opt_55: {c.get({let optional=v_match_48.get();if optional.nil(){break 'v_opt_55 U;}optional},D(0.0))?};if left.nil(){S("Custom")}else{left}});
}
Ok(U)
}
// callback @ 239
fn v_callback_59(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_label_57=caps[0];
let v_l_60=Cell::new(U);
let v_v_61=arg(args,0);store(&v_l_60,c.get(v_v_61,D(0.0))?);
Ok(B(c.eq(v_l_60.get(),c.val(v_label_57))))
}
// am30EncodeButtonAction @ 238
fn v_am30EncodeButtonAction_56(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_label_57=c.slot(U);
c.assign(v_label_57,arg(args,0));
{

return Ok({let left='v_opt_58: {c.get({let optional=c.method(c.load("m_angry_miao_am30",super::m_angry_miao_am30::init,"AM30_BUTTON_ACTIONS")?,S("find"),&[c.func(v_callback_59,false,Some(this),&[v_label_57])])?;if optional.nil(){break 'v_opt_58 U;}optional},D(1.0))?};if left.nil(){Null}else{left}});
}
Ok(U)
}
// callback @ 83
fn v_callback_62(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_hz_63=Cell::new(U);
let v_code_64=Cell::new(U);
let v_v_65=arg(args,0);store(&v_hz_63,c.get(v_v_65,D(0.0))?);store(&v_code_64,c.get(v_v_65,D(1.0))?);
Ok(c.list(&[v_code_64.get(),c.call(c.global("Number"),U,&[v_hz_63.get()])?]))
}
// callback @ 121
fn v_callback_66(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_code_67=Cell::new(U);
store(&v_code_67,arg(args,0));
Ok(c.concat(&[S("0x"),c.method(c.method(v_code_67.get(),S("toString"),&[D(16.0)])?,S("padStart"),&[D(4.0),S("0")])?,S("")]))
}
// callback @ 178
fn v_callback_70(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_b_71=Cell::new(U);
store(&v_b_71,arg(args,0));
Ok(c.method(c.method(v_b_71.get(),S("toString"),&[D(16.0)])?,S("padStart"),&[D(2.0),S("0")])?)
}
// callback @ 178
fn v_callback_68(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_bytes_69=Cell::new(U);
store(&v_bytes_69,arg(args,0));
Ok(c.concat(&[S("#"),c.method(c.method(c.global("Array"),S("from"),&[v_bytes_69.get(),c.func(v_callback_70,false,Some(this),&[])])?,S("join"),&[S("")])?,S("")]))
}
