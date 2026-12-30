// Native Rust port of @openmouse/protocol 0.92.0. AGPL-3.0-or-later. See tools/translate.mjs.
// ryunix/protocol.js
use crate::*;
pub(super) fn init(c:&Ctx)->R{
let this=U;
c.define("m_ryunix_protocol","ryunixNextSequence",c.func(v_ryunixNextSequence_1,false,None,&[]));
c.define("m_ryunix_protocol","ryunixFrame",c.func(v_ryunixFrame_3,false,None,&[]));
c.define("m_ryunix_protocol","ryunixAckOk",c.func(v_ryunixAckOk_19,false,None,&[]));
c.define("m_ryunix_protocol","ryunixPollingHz",c.func(v_ryunixPollingHz_21,false,None,&[]));
c.define("m_ryunix_protocol","ryunixSupportedPollingRates",c.func(v_ryunixSupportedPollingRates_27,false,None,&[]));
c.define("m_ryunix_protocol","ryunixSetPollingRateFrame",c.func(v_ryunixSetPollingRateFrame_34,false,None,&[]));
c.define("m_ryunix_protocol","ryunixSetLiftOffFrame",c.func(v_ryunixSetLiftOffFrame_41,false,None,&[]));
c.define("m_ryunix_protocol","ryunixSensor",c.func(v_ryunixSensor_44,false,None,&[]));
c.define("m_ryunix_protocol","ryunixDefaultDpiStages",c.func(v_ryunixDefaultDpiStages_46,false,None,&[]));
c.define("m_ryunix_protocol","ryunixClampDpi",c.func(v_ryunixClampDpi_50,false,None,&[]));
c.define("m_ryunix_protocol","dpiWire",c.func(v_dpiWire_54,false,None,&[]));
c.define("m_ryunix_protocol","ryunixSetDpiFrame",c.func(v_ryunixSetDpiFrame_57,false,None,&[]));
c.define("m_ryunix_protocol","ryunixParseColor",c.func(v_ryunixParseColor_69,false,None,&[]));
c.define("m_ryunix_protocol","ryunixSetDpiColorsFrame",c.func(v_ryunixSetDpiColorsFrame_73,false,None,&[]));
c.define("m_ryunix_protocol","ryunixSetLightingFrame",c.func(v_ryunixSetLightingFrame_80,false,None,&[]));
c.define("m_ryunix_protocol","ryunixSetPowerFrame",c.func(v_ryunixSetPowerFrame_86,false,None,&[]));
c.define("m_ryunix_protocol","ryunixSetSensorOptionsFrame",c.func(v_ryunixSetSensorOptionsFrame_89,false,None,&[]));
c.define("m_ryunix_protocol","ryunixResetFrame",c.func(v_ryunixResetFrame_92,false,None,&[]));
c.define("m_ryunix_protocol","ryunixButtonActionName",c.func(v_ryunixButtonActionName_94,false,None,&[]));
c.define("m_ryunix_protocol","ryunixSetButtonsFrames",c.func(v_ryunixSetButtonsFrames_100,false,None,&[]));
c.define("m_ryunix_protocol","RYUNIX_COMMAND_REPORT_ID",D(6.0));
c.define("m_ryunix_protocol","RYUNIX_COMMAND_FRAME_LENGTH",D(31.0));
c.define("m_ryunix_protocol","RYUNIX_COMMAND",c.obj(&[(S("buttons"),D(1.0)),
(S("dpi"),D(2.0)),
(S("dpiColors"),D(3.0)),
(S("pollingRate"),D(4.0)),
(S("liftOffDistance"),D(5.0)),
(S("lighting"),D(6.0)),
(S("power"),D(7.0)),
(S("sensorOptions"),D(8.0)),
(S("macroWrite"),D(16.0)),
(S("macroErase"),D(17.0)),
(S("reset"),D(15.0))]));
c.define("m_ryunix_protocol","DPI_SUB_X",D(2.0));
c.define("m_ryunix_protocol","DPI_SUB_Y",D(18.0));
c.define("m_ryunix_protocol","RYUNIX_DPI_SLOTS",D(8.0));
c.define("m_ryunix_protocol","RYUNIX_DPI_MAX_STAGES",D(7.0));
c.define("m_ryunix_protocol","RYUNIX_DPI_MIN",D(200.0));
c.define("m_ryunix_protocol","RYUNIX_DPI_STEP",D(100.0));
c.define("m_ryunix_protocol","RYUNIX_POLLING_CODES",c.list(&[c.list(&[D(8.0),D(125.0)]),c.list(&[D(4.0),D(250.0)]),c.list(&[D(2.0),D(500.0)]),c.list(&[D(1.0),D(1000.0)]),c.list(&[D(17.0),D(2000.0)]),c.list(&[D(18.0),D(4000.0)]),c.list(&[D(20.0),D(8000.0)])]));
c.define("m_ryunix_protocol","RYUNIX_LIFT_OFF_MM",c.list(&[D(1.0),D(2.0)]));
c.define("m_ryunix_protocol","RYUNIX_SENSORS",c.new_(c.global("Map"),&[c.literal("[[17,{\"name\":\"3311\",\"maxDpi\":12000,\"step\":100,\"defaultStages\":[400,800,1600,2400,3200,6400,12000,12000]}],[149,{\"name\":\"3395\",\"maxDpi\":26000,\"step\":50,\"defaultStages\":[400,800,1600,3200,6400,26000,26000,26000]}],[80,{\"name\":\"3950\",\"maxDpi\":30000,\"step\":50,\"defaultStages\":[400,800,1600,3200,6400,30000,30000,30000]}],[32,{\"name\":\"3220\",\"maxDpi\":8000,\"step\":100,\"defaultStages\":[400,800,1600,2400,3200,6400,8000,8000]}],[18,{\"name\":\"3212\",\"maxDpi\":4800,\"step\":100,\"defaultStages\":[400,800,1200,1600,2400,3200,4800,4800]}],[9,{\"name\":\"3809\",\"maxDpi\":6000,\"step\":100,\"defaultStages\":[400,800,1600,2400,3200,4800,6000,6000]}],[3,{\"name\":\"S203\",\"maxDpi\":6400,\"step\":100,\"defaultStages\":[400,800,1200,1600,2400,3200,6400,6400]}],[6,{\"name\":\"S205\",\"maxDpi\":12800,\"step\":100,\"defaultStages\":[400,800,1600,2400,3200,6400,12800,12800]}],[112,{\"name\":\"OM70\",\"maxDpi\":30000,\"step\":100,\"defaultStages\":[400,800,1600,3200,6400,30000,30000,30000]}]]")?])?);
c.define("m_ryunix_protocol","RYUNIX_DEFAULT_SENSOR_TYPE",D(32.0));
c.define("m_ryunix_protocol","RYUNIX_DEFAULT_DPI_COLORS",c.list(&[S("#ff0000"),S("#00ff00"),S("#0000ff"),S("#ffff00"),S("#00ffff"),S("#ff00ff"),S("#ffffff"),S("#ffffff")]));
c.define("m_ryunix_protocol","RYUNIX_LIGHTING_EFFECTS",c.new_(c.global("Map"),&[c.literal("[[0,{\"code\":0,\"name\":\"Off\",\"brightness\":false,\"speed\":false,\"direction\":false}],[1,{\"code\":1,\"name\":\"Rainbow flow\",\"brightness\":false,\"speed\":true,\"direction\":true}],[2,{\"code\":2,\"name\":\"Breathe\",\"brightness\":false,\"speed\":true,\"direction\":false}],[3,{\"code\":3,\"name\":\"Steady\",\"brightness\":true,\"speed\":false,\"direction\":false}],[4,{\"code\":4,\"name\":\"Neon\",\"brightness\":false,\"speed\":true,\"direction\":false}],[5,{\"code\":5,\"name\":\"Marquee\",\"brightness\":false,\"speed\":true,\"direction\":false}],[6,{\"code\":6,\"name\":\"Rainbow steady\",\"brightness\":true,\"speed\":false,\"direction\":false}],[7,{\"code\":7,\"name\":\"Wave\",\"brightness\":false,\"speed\":true,\"direction\":false}]]")?])?);
c.define("m_ryunix_protocol","RYUNIX_LIGHTING_SCHEMES",c.obj(&[(S("1"),c.list(&[D(3.0),D(2.0),D(0.0)])),
(S("2"),c.list(&[D(3.0),D(2.0),D(4.0),D(0.0)])),
(S("3"),c.list(&[D(1.0),D(2.0),D(3.0),D(4.0),D(5.0),D(6.0),D(7.0),D(0.0)])),
(S("4"),c.list(&[]))]));
c.define("m_ryunix_protocol","RYUNIX_BRIGHTNESS_LEVELS",c.list(&[D(1.0),D(2.0),D(3.0),D(4.0)]));
c.define("m_ryunix_protocol","RYUNIX_SPEED_LEVELS",c.list(&[D(1.0),D(2.0),D(3.0)]));
c.define("m_ryunix_protocol","RYUNIX_SLEEP_MIN_MINUTES",D(1.0));
c.define("m_ryunix_protocol","RYUNIX_SLEEP_MAX_MINUTES",D(15.0));
c.define("m_ryunix_protocol","RYUNIX_BUTTON_ACTIONS",c.new_(c.global("Map"),&[c.literal("[[\"Left click\",[16,1,0]],[\"Right click\",[16,2,0]],[\"Middle click\",[16,4,0]],[\"Back\",[16,8,0]],[\"Forward\",[16,16,0]],[\"Scroll up\",[16,32,0]],[\"Scroll down\",[16,64,0]],[\"Fire key\",[48,50,0]],[\"Triple fire\",[48,50,3]],[\"DPI cycle\",[64,1,0]],[\"DPI up\",[64,2,0]],[\"DPI down\",[64,3,0]],[\"Disabled\",[96,0,0]],[\"Mode switch\",[96,1,0]],[\"Lighting toggle\",[96,4,0]],[\"Tilt left\",[96,6,0]],[\"Tilt right\",[96,7,0]],[\"Show desktop\",[96,8,0]],[\"Select all\",[112,1,4]],[\"Copy\",[112,1,6]],[\"New\",[112,1,17]],[\"Print\",[112,1,19]],[\"Save\",[112,1,22]],[\"Paste\",[112,1,25]],[\"Cut\",[112,1,27]],[\"Undo\",[112,1,29]],[\"Open\",[112,8,8]],[\"Media player\",[128,131,1]],[\"Email\",[128,138,1]],[\"Calculator\",[128,146,1]],[\"Next track\",[128,181,0]],[\"Previous track\",[128,182,0]],[\"Stop\",[128,183,0]],[\"Play or pause\",[128,205,0]],[\"Mute\",[128,226,0]],[\"Volume up\",[128,233,0]],[\"Volume down\",[128,234,0]]]")?])?);
c.define("m_ryunix_protocol","RYUNIX_BUTTON_SLOTS",c.literal("[{\"id\":\"Left\",\"name\":\"Left button\",\"factory\":\"Left click\"},{\"id\":\"Right\",\"name\":\"Right button\",\"factory\":\"Right click\"},{\"id\":\"Middle\",\"name\":\"Wheel button\",\"factory\":\"Middle click\"},{\"id\":\"Back\",\"name\":\"Back button\",\"factory\":\"Back\"},{\"id\":\"Forward\",\"name\":\"Forward button\",\"factory\":\"Forward\"},{\"id\":\"Upper\",\"name\":\"Upper centre button\",\"factory\":\"Show desktop\"},{\"id\":\"Dpi\",\"name\":\"DPI button\",\"factory\":\"DPI cycle\"},{\"id\":\"TiltLeft\",\"name\":\"Wheel tilt left\",\"factory\":\"Tilt left\"},{\"id\":\"TiltRight\",\"name\":\"Wheel tilt right\",\"factory\":\"Tilt right\"}]")?);
c.define("m_ryunix_protocol","RYUNIX_BUTTON_POSITIONS",D(10.0));
c.define("m_ryunix_protocol","RYUNIX_BUTTON_FACTORY_CODES",c.list(&[c.list(&[D(16.0),D(1.0),D(0.0)]),c.list(&[D(16.0),D(2.0),D(0.0)]),c.list(&[D(16.0),D(4.0),D(0.0)]),c.list(&[D(16.0),D(8.0),D(0.0)]),c.list(&[D(16.0),D(16.0),D(0.0)]),c.list(&[D(96.0),D(8.0),D(0.0)]),c.list(&[D(64.0),D(1.0),D(0.0)]),c.list(&[D(96.0),D(6.0),D(0.0)]),c.list(&[D(96.0),D(7.0),D(0.0)]),c.list(&[D(96.0),D(1.0),D(0.0)])]));
Ok(U)
}
// ryunixNextSequence @ 49
fn v_ryunixNextSequence_1(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_current_2=Cell::new(U);
store(&v_current_2,arg(args,0));
{

return Ok(D((c.int(c.add(v_current_2.get(),D(1.0)))&c.int(D(255.0)))as f64));
}
Ok(U)
}
// callback @ 65
fn v_callback_14(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_body_11=caps[0];
let v_byte_15=Cell::new(U);
let v_index_16=Cell::new(U);
store(&v_byte_15,arg(args,0));
store(&v_index_16,arg(args,1));
{

if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_byte_15.get()])?));if !c.truth(left){B(c.cmp(v_byte_15.get(),D(0.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_byte_15.get(),D(255.0))>0.0)}else{left}}){{

return Err(c.new_(c.global("RangeError"),&[c.concat(&[S("Ryunix payload byte "),v_index_16.get(),S(" ("),v_byte_15.get(),S(") is not a byte.")])])?);
}}
let _={let obj=c.val(v_body_11);let key=c.add(D(3.0),v_index_16.get());c.set(obj,key,v_byte_15.get())?};
}
Ok(U)
}
// ryunixFrame @ 56
fn v_ryunixFrame_3(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_command_4=Cell::new(U);
let v_sequence_5=Cell::new(U);
let v_sub_6=Cell::new(U);
let v_payload_7=Cell::new(U);
let v_pad_8=Cell::new(U);
store(&v_command_4,arg(args,0));
store(&v_sequence_5,arg(args,1));
store(&v_sub_6,arg(args,2));
store(&v_payload_7,arg(args,3));
let v_v_9=arg(args,4);store(&v_pad_8,if v_v_9.undef(){D(255.0)}else{v_v_9});
{
let v_bodyLength_10=Cell::new(U);
let v_body_11=c.slot(U);
let v_checksum_12=Cell::new(U);
let v_frame_13=Cell::new(U);
store(&v_bodyLength_10,D(c.num(c.load("m_ryunix_protocol",super::m_ryunix_protocol::init,"RYUNIX_COMMAND_FRAME_LENGTH")?)-c.num(D(1.0))));
if c.truth(B(c.cmp(c.get(v_payload_7.get(),S("length"))?,D(c.num(v_bodyLength_10.get())-c.num(D(3.0))))>0.0)){{

return Err(c.new_(c.global("RangeError"),&[c.concat(&[S("Ryunix payload is "),c.get(v_payload_7.get(),S("length"))?,S(" bytes; at most "),D(c.num(v_bodyLength_10.get())-c.num(D(3.0))),S(" fit.")])])?);
}}
c.assign(v_body_11,c.method(c.new_(c.global("Uint8Array"),&[v_bodyLength_10.get()])?,S("fill"),&[v_pad_8.get()])?);
let _={let obj=c.val(v_body_11);let key=D(0.0);c.set(obj,key,v_command_4.get())?};
let _={let obj=c.val(v_body_11);let key=D(1.0);c.set(obj,key,D((c.int(v_sequence_5.get())&c.int(D(255.0)))as f64))?};
let _={let obj=c.val(v_body_11);let key=D(2.0);c.set(obj,key,v_sub_6.get())?};
let _=c.method(v_payload_7.get(),S("forEach"),&[c.func(v_callback_14,false,Some(this),&[v_body_11])])?;
store(&v_checksum_12,D(6.0));
{'v_loop_17: for elem in c.items(c.val(v_body_11))?{c.step()?;let v_byte_18=Cell::new(U);store(&v_byte_18,elem);'v_loop_17_next: {let _={let old=v_checksum_12.get();let new=c.add(old,v_byte_18.get());store(&v_checksum_12,new);new};}}}
store(&v_frame_13,c.new_(c.global("Uint8Array"),&[c.load("m_ryunix_protocol",super::m_ryunix_protocol::init,"RYUNIX_COMMAND_FRAME_LENGTH")?])?);
let _=c.method(v_frame_13.get(),S("set"),&[c.method(c.val(v_body_11),S("subarray"),&[D(0.0),D(3.0)])?,D(0.0)])?;
let _={let obj=v_frame_13.get();let key=D(3.0);c.set(obj,key,D((c.int(v_checksum_12.get())&c.int(D(255.0)))as f64))?};
let _=c.method(v_frame_13.get(),S("set"),&[c.method(c.val(v_body_11),S("subarray"),&[D(3.0)])?,D(4.0)])?;
return Ok(v_frame_13.get());
}
Ok(U)
}
// ryunixAckOk @ 81
fn v_ryunixAckOk_19(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_ack_20=Cell::new(U);
store(&v_ack_20,arg(args,0));
{

return Ok({let left=B(c.cmp(c.get(v_ack_20.get(),S("length"))?,D(1.0))>0.0);if c.truth(left){B(c.eq(c.get(v_ack_20.get(),D(1.0))?,D(1.0)))}else{left}});
}
Ok(U)
}
// callback @ 95
fn v_callback_24(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_code_22=caps[0];
let v_value_25=Cell::new(U);
let v_v_26=arg(args,0);store(&v_value_25,c.get(v_v_26,D(0.0))?);
Ok(B(c.eq(v_value_25.get(),c.val(v_code_22))))
}
// ryunixPollingHz @ 94
fn v_ryunixPollingHz_21(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_code_22=c.slot(U);
c.assign(v_code_22,arg(args,0));
{

return Ok({let left='v_opt_23: {c.get({let optional=c.method(c.load("m_ryunix_protocol",super::m_ryunix_protocol::init,"RYUNIX_POLLING_CODES")?,S("find"),&[c.func(v_callback_24,false,Some(this),&[v_code_22])])?;if optional.nil(){break 'v_opt_23 U;}optional},D(1.0))?};if left.nil(){Null}else{left}});
}
Ok(U)
}
// ryunixSupportedPollingRates @ 102
fn v_ryunixSupportedPollingRates_27(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_maxRateCode_28=Cell::new(U);
store(&v_maxRateCode_28,arg(args,0));
{
let v_base_29=Cell::new(U);
store(&v_base_29,c.list(&[D(125.0),D(250.0),D(500.0),D(1000.0)]));
'v_switch_30:{let disc=v_maxRateCode_28.get();let start=if c.eq(disc,D(8.0)){0}else if c.eq(disc,D(4.0)){1}else if c.eq(disc,D(2.0)){2}else if c.eq(disc,D(49.0)){3}else {4};if start<=0 {return Ok(c.list(&{let mut v_v_31=Vec::new();v_v_31.extend(c.items(v_base_29.get())?);v_v_31.push(D(2000.0));v_v_31.push(D(4000.0));v_v_31.push(D(8000.0));v_v_31}));}
if start<=1 {return Ok(c.list(&{let mut v_v_32=Vec::new();v_v_32.extend(c.items(v_base_29.get())?);v_v_32.push(D(2000.0));v_v_32.push(D(4000.0));v_v_32}));}
if start<=2 {return Ok(c.list(&{let mut v_v_33=Vec::new();v_v_33.extend(c.items(v_base_29.get())?);v_v_33.push(D(2000.0));v_v_33}));}
if start<=3 {return Ok(c.list(&[D(125.0),D(250.0)]));}
if start<=4 {return Ok(v_base_29.get());}}
}
Ok(U)
}
// callback @ 113
fn v_callback_38(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_hz_36=caps[0];
let v_rate_39=Cell::new(U);
let v_v_40=arg(args,0);store(&v_rate_39,c.get(v_v_40,D(1.0))?);
Ok(B(c.eq(v_rate_39.get(),c.val(v_hz_36))))
}
// ryunixSetPollingRateFrame @ 112
fn v_ryunixSetPollingRateFrame_34(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_sequence_35=Cell::new(U);
let v_hz_36=c.slot(U);
store(&v_sequence_35,arg(args,0));
c.assign(v_hz_36,arg(args,1));
{
let v_entry_37=Cell::new(U);
store(&v_entry_37,c.method(c.load("m_ryunix_protocol",super::m_ryunix_protocol::init,"RYUNIX_POLLING_CODES")?,S("find"),&[c.func(v_callback_38,false,Some(this),&[v_hz_36])])?);
if c.truth(B(!c.truth(v_entry_37.get()))){return Err(c.new_(c.global("RangeError"),&[c.concat(&[S("Unsupported polling rate "),c.val(v_hz_36),S(" Hz.")])])?);}
return Ok(c.call(c.load("m_ryunix_protocol",super::m_ryunix_protocol::init,"ryunixFrame")?,U,&[c.get(c.load("m_ryunix_protocol",super::m_ryunix_protocol::init,"RYUNIX_COMMAND")?,S("pollingRate"))?,v_sequence_35.get(),D(1.0),c.list(&[c.get(v_entry_37.get(),D(0.0))?]),D(0.0)])?);
}
Ok(U)
}
// ryunixSetLiftOffFrame @ 120
fn v_ryunixSetLiftOffFrame_41(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_sequence_42=Cell::new(U);
let v_millimetres_43=Cell::new(U);
store(&v_sequence_42,arg(args,0));
store(&v_millimetres_43,arg(args,1));
{

if c.truth(B(!c.truth(c.method(c.load("m_ryunix_protocol",super::m_ryunix_protocol::init,"RYUNIX_LIFT_OFF_MM")?,S("includes"),&[v_millimetres_43.get()])?))){{

return Err(c.new_(c.global("RangeError"),&[c.concat(&[S("Unsupported lift-off distance "),v_millimetres_43.get(),S(" mm.")])])?);
}}
return Ok(c.call(c.load("m_ryunix_protocol",super::m_ryunix_protocol::init,"ryunixFrame")?,U,&[c.get(c.load("m_ryunix_protocol",super::m_ryunix_protocol::init,"RYUNIX_COMMAND")?,S("liftOffDistance"))?,v_sequence_42.get(),D(1.0),c.list(&[v_millimetres_43.get()])])?);
}
Ok(U)
}
// ryunixSensor @ 140
fn v_ryunixSensor_44(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_sensorType_45=Cell::new(U);
store(&v_sensorType_45,arg(args,0));
{

return Ok({let left=c.method(c.load("m_ryunix_protocol",super::m_ryunix_protocol::init,"RYUNIX_SENSORS")?,S("get"),&[{let left=v_sensorType_45.get();if left.nil(){c.load("m_ryunix_protocol",super::m_ryunix_protocol::init,"RYUNIX_DEFAULT_SENSOR_TYPE")?}else{left}}])?;if left.nil(){c.method(c.load("m_ryunix_protocol",super::m_ryunix_protocol::init,"RYUNIX_SENSORS")?,S("get"),&[c.load("m_ryunix_protocol",super::m_ryunix_protocol::init,"RYUNIX_DEFAULT_SENSOR_TYPE")?])?}else{left}});
}
Ok(U)
}
// ryunixDefaultDpiStages @ 148
fn v_ryunixDefaultDpiStages_46(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_sensor_47=Cell::new(U);
let v_count_48=Cell::new(U);
store(&v_sensor_47,arg(args,0));
let v_v_49=arg(args,1);store(&v_count_48,if v_v_49.undef(){c.load("m_ryunix_protocol",super::m_ryunix_protocol::init,"RYUNIX_DPI_MAX_STAGES")?}else{v_v_49});
{

return Ok(c.method(c.get(v_sensor_47.get(),S("defaultStages"))?,S("slice"),&[D(0.0),v_count_48.get()])?);
}
Ok(U)
}
// ryunixClampDpi @ 151
fn v_ryunixClampDpi_50(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_dpi_51=Cell::new(U);
let v_sensor_52=Cell::new(U);
store(&v_dpi_51,arg(args,0));
store(&v_sensor_52,arg(args,1));
{
let v_stepped_53=Cell::new(U);
store(&v_stepped_53,D(c.num(c.method(c.global("Math"),S("round"),&[D(c.num(v_dpi_51.get())/c.num(c.load("m_ryunix_protocol",super::m_ryunix_protocol::init,"RYUNIX_DPI_STEP")?))])?)*c.num(c.load("m_ryunix_protocol",super::m_ryunix_protocol::init,"RYUNIX_DPI_STEP")?)));
return Ok(c.method(c.global("Math"),S("min"),&[c.get(v_sensor_52.get(),S("maxDpi"))?,c.method(c.global("Math"),S("max"),&[c.load("m_ryunix_protocol",super::m_ryunix_protocol::init,"RYUNIX_DPI_MIN")?,v_stepped_53.get()])?])?);
}
Ok(U)
}
// dpiWire @ 155
fn v_dpiWire_54(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_dpi_55=Cell::new(U);
let v_sensor_56=Cell::new(U);
store(&v_dpi_55,arg(args,0));
store(&v_sensor_56,arg(args,1));
{

return Ok(D(c.num(c.method(c.global("Math"),S("floor"),&[D(c.num(v_dpi_55.get())/c.num(c.get(v_sensor_56.get(),S("step"))?))])?)-c.num(D(1.0))));
}
Ok(U)
}
// ryunixSetDpiFrame @ 159
fn v_ryunixSetDpiFrame_57(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_sequence_58=Cell::new(U);
let v_table_59=Cell::new(U);
let v_sensor_60=Cell::new(U);
let v_axis_61=Cell::new(U);
store(&v_sequence_58,arg(args,0));
store(&v_table_59,arg(args,1));
store(&v_sensor_60,arg(args,2));
let v_v_62=arg(args,3);store(&v_axis_61,if v_v_62.undef(){S("x")}else{v_v_62});
{
let v_count_63=Cell::new(U);
let v_payload_64=Cell::new(U);
store(&v_count_63,c.get(c.get(v_table_59.get(),S("stages"))?,S("length"))?);
if c.truth({let left=B(c.cmp(v_count_63.get(),D(1.0))<0.0);if !c.truth(left){B(c.cmp(v_count_63.get(),c.load("m_ryunix_protocol",super::m_ryunix_protocol::init,"RYUNIX_DPI_MAX_STAGES")?)>0.0)}else{left}}){{

return Err(c.new_(c.global("RangeError"),&[c.concat(&[S("A DPI table needs 1 to "),c.load("m_ryunix_protocol",super::m_ryunix_protocol::init,"RYUNIX_DPI_MAX_STAGES")?,S(" stages, not "),v_count_63.get(),S(".")])])?);
}}
if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[c.get(v_table_59.get(),S("activeStage"))?])?));if !c.truth(left){B(c.cmp(c.get(v_table_59.get(),S("activeStage"))?,D(0.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(c.get(v_table_59.get(),S("activeStage"))?,v_count_63.get())>=0.0)}else{left}}){{

return Err(c.new_(c.global("RangeError"),&[c.concat(&[S("Active DPI stage "),c.get(v_table_59.get(),S("activeStage"))?,S(" is outside 0-"),D(c.num(v_count_63.get())-c.num(D(1.0))),S(".")])])?);
}}
store(&v_payload_64,c.list(&[c.get(v_table_59.get(),S("activeStage"))?,D(c.num(D((c.int(D(1.0))<<(c.int(v_count_63.get())&31))as f64))-c.num(D(1.0)))]));
{let v_slot_66=Cell::new(U);store(&v_slot_66,D(0.0));'v_loop_65: while c.truth(B(c.cmp(v_slot_66.get(),c.load("m_ryunix_protocol",super::m_ryunix_protocol::init,"RYUNIX_DPI_SLOTS")?)<0.0)){c.step()?;'v_loop_65_next: {{
let v_dpi_67=Cell::new(U);
let v_wire_68=Cell::new(U);
if c.truth(B(c.cmp(v_slot_66.get(),v_count_63.get())>=0.0)){{

let _=c.method(v_payload_64.get(),S("push"),&[D(255.0),D(255.0)])?;
break 'v_loop_65_next;
}}
store(&v_dpi_67,c.get(c.get(v_table_59.get(),S("stages"))?,v_slot_66.get())?);
if c.truth({let left={let left=B(c.cmp(v_dpi_67.get(),c.load("m_ryunix_protocol",super::m_ryunix_protocol::init,"RYUNIX_DPI_MIN")?)<0.0);if !c.truth(left){B(c.cmp(v_dpi_67.get(),c.get(v_sensor_60.get(),S("maxDpi"))?)>0.0)}else{left}};if !c.truth(left){B(!c.eq(D(c.num(v_dpi_67.get())%c.num(c.load("m_ryunix_protocol",super::m_ryunix_protocol::init,"RYUNIX_DPI_STEP")?)),D(0.0)))}else{left}}){{

return Err(c.new_(c.global("RangeError"),&[c.concat(&[S("DPI "),v_dpi_67.get(),S(" is not a multiple of "),c.load("m_ryunix_protocol",super::m_ryunix_protocol::init,"RYUNIX_DPI_STEP")?,S(" within "),c.load("m_ryunix_protocol",super::m_ryunix_protocol::init,"RYUNIX_DPI_MIN")?,S("-"),c.get(v_sensor_60.get(),S("maxDpi"))?,S(".")])])?);
}}
store(&v_wire_68,c.call(c.load("m_ryunix_protocol",super::m_ryunix_protocol::init,"dpiWire")?,U,&[v_dpi_67.get(),v_sensor_60.get()])?);
let _=c.method(v_payload_64.get(),S("push"),&[D((c.int(v_wire_68.get())&c.int(D(255.0)))as f64),D((c.int(D((c.int(v_wire_68.get())>>(c.int(D(8.0))&31))as f64))&c.int(D(255.0)))as f64)])?;
}}let _={let old=v_slot_66.get();let new=c.add(old,D(1.0));store(&v_slot_66,new);old};}}
return Ok(c.call(c.load("m_ryunix_protocol",super::m_ryunix_protocol::init,"ryunixFrame")?,U,&[c.get(c.load("m_ryunix_protocol",super::m_ryunix_protocol::init,"RYUNIX_COMMAND")?,S("dpi"))?,v_sequence_58.get(),{if c.truth(B(c.eq(v_axis_61.get(),S("x")))){c.load("m_ryunix_protocol",super::m_ryunix_protocol::init,"DPI_SUB_X")?}else{c.load("m_ryunix_protocol",super::m_ryunix_protocol::init,"DPI_SUB_Y")?}},v_payload_64.get()])?);
}
Ok(U)
}
// ryunixParseColor @ 187
fn v_ryunixParseColor_69(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_color_70=Cell::new(U);
store(&v_color_70,arg(args,0));
{
let v_match_71=Cell::new(U);
let v_value_72=Cell::new(U);
store(&v_match_71,c.method(c.pattern("^#([0-9a-f]{6})$","i"),S("exec"),&[v_color_70.get()])?);
if c.truth(B(!c.truth(v_match_71.get()))){return Err(c.new_(c.global("RangeError"),&[c.concat(&[S("\""),v_color_70.get(),S("\" is not a #rrggbb colour.")])])?);}
store(&v_value_72,c.call(c.global("parseInt"),U,&[c.get(v_match_71.get(),D(1.0))?,D(16.0)])?);
return Ok(c.list(&[D((c.int(D((c.int(v_value_72.get())>>(c.int(D(16.0))&31))as f64))&c.int(D(255.0)))as f64),D((c.int(D((c.int(v_value_72.get())>>(c.int(D(8.0))&31))as f64))&c.int(D(255.0)))as f64),D((c.int(v_value_72.get())&c.int(D(255.0)))as f64)]));
}
Ok(U)
}
// ryunixSetDpiColorsFrame @ 195
fn v_ryunixSetDpiColorsFrame_73(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_sequence_74=Cell::new(U);
let v_colors_75=Cell::new(U);
store(&v_sequence_74,arg(args,0));
store(&v_colors_75,arg(args,1));
{
let v_payload_76=Cell::new(U);
store(&v_payload_76,c.list(&[]));
{let v_slot_78=Cell::new(U);store(&v_slot_78,D(0.0));'v_loop_77: while c.truth(B(c.cmp(v_slot_78.get(),c.load("m_ryunix_protocol",super::m_ryunix_protocol::init,"RYUNIX_DPI_SLOTS")?)<0.0)){c.step()?;'v_loop_77_next: {{

let _=c.method(v_payload_76.get(),S("push"),&{let mut v_v_79=Vec::new();v_v_79.extend(c.items(c.call(c.load("m_ryunix_protocol",super::m_ryunix_protocol::init,"ryunixParseColor")?,U,&[{let left=c.get(v_colors_75.get(),v_slot_78.get())?;if left.nil(){c.get(c.load("m_ryunix_protocol",super::m_ryunix_protocol::init,"RYUNIX_DEFAULT_DPI_COLORS")?,v_slot_78.get())?}else{left}}])?)?);v_v_79})?;
}}let _={let old=v_slot_78.get();let new=c.add(old,D(1.0));store(&v_slot_78,new);old};}}
return Ok(c.call(c.load("m_ryunix_protocol",super::m_ryunix_protocol::init,"ryunixFrame")?,U,&[c.get(c.load("m_ryunix_protocol",super::m_ryunix_protocol::init,"RYUNIX_COMMAND")?,S("dpiColors"))?,v_sequence_74.get(),D(1.0),v_payload_76.get()])?);
}
Ok(U)
}
// ryunixSetLightingFrame @ 222
fn v_ryunixSetLightingFrame_80(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_sequence_81=Cell::new(U);
let v_setting_82=Cell::new(U);
store(&v_sequence_81,arg(args,0));
store(&v_setting_82,arg(args,1));
{
let v_effect_83=Cell::new(U);
let v_brightness_84=Cell::new(U);
let v_speed_85=Cell::new(U);
store(&v_effect_83,c.method(c.load("m_ryunix_protocol",super::m_ryunix_protocol::init,"RYUNIX_LIGHTING_EFFECTS")?,S("get"),&[c.get(v_setting_82.get(),S("effect"))?])?);
if c.truth(B(!c.truth(v_effect_83.get()))){return Err(c.new_(c.global("RangeError"),&[c.concat(&[S("Unknown lighting effect "),c.get(v_setting_82.get(),S("effect"))?,S(".")])])?);}
store(&v_brightness_84,{if c.truth(c.get(v_effect_83.get(),S("brightness"))?){D((c.int(c.method(c.global("Math"),S("min"),&[c.method(c.global("Math"),S("max"),&[{let left=c.get(v_setting_82.get(),S("brightness"))?;if left.nil(){D(4.0)}else{left}},D(1.0)])?,D(4.0)])?)<<(c.int(D(4.0))&31))as f64)}else{D(0.0)}});
store(&v_speed_85,{if c.truth(c.get(v_effect_83.get(),S("speed"))?){c.method(c.global("Math"),S("min"),&[c.method(c.global("Math"),S("max"),&[{let left=c.get(v_setting_82.get(),S("speed"))?;if left.nil(){D(3.0)}else{left}},D(1.0)])?,D(3.0)])?}else{D(0.0)}});
return Ok(c.call(c.load("m_ryunix_protocol",super::m_ryunix_protocol::init,"ryunixFrame")?,U,&[c.get(c.load("m_ryunix_protocol",super::m_ryunix_protocol::init,"RYUNIX_COMMAND")?,S("lighting"))?,v_sequence_81.get(),D(1.0),c.list(&[D(255.0),c.get(v_effect_83.get(),S("code"))?,D((c.int(v_brightness_84.get())|c.int(v_speed_85.get()))as f64),{let left=c.get(v_setting_82.get(),S("direction"))?;if left.nil(){D(0.0)}else{left}}])])?);
}
Ok(U)
}
// ryunixSetPowerFrame @ 239
fn v_ryunixSetPowerFrame_86(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_sequence_87=Cell::new(U);
let v_setting_88=Cell::new(U);
store(&v_sequence_87,arg(args,0));
store(&v_setting_88,arg(args,1));
{

if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[c.get(v_setting_88.get(),S("sleepMinutes"))?])?));if !c.truth(left){B(c.cmp(c.get(v_setting_88.get(),S("sleepMinutes"))?,c.load("m_ryunix_protocol",super::m_ryunix_protocol::init,"RYUNIX_SLEEP_MIN_MINUTES")?)<0.0)}else{left}};if !c.truth(left){B(c.cmp(c.get(v_setting_88.get(),S("sleepMinutes"))?,c.load("m_ryunix_protocol",super::m_ryunix_protocol::init,"RYUNIX_SLEEP_MAX_MINUTES")?)>0.0)}else{left}}){{

return Err(c.new_(c.global("RangeError"),&[c.concat(&[S("Sleep time must be "),c.load("m_ryunix_protocol",super::m_ryunix_protocol::init,"RYUNIX_SLEEP_MIN_MINUTES")?,S("-"),c.load("m_ryunix_protocol",super::m_ryunix_protocol::init,"RYUNIX_SLEEP_MAX_MINUTES")?,S(" minutes.")])])?);
}}
return Ok(c.call(c.load("m_ryunix_protocol",super::m_ryunix_protocol::init,"ryunixFrame")?,U,&[c.get(c.load("m_ryunix_protocol",super::m_ryunix_protocol::init,"RYUNIX_COMMAND")?,S("power"))?,v_sequence_87.get(),D(1.0),c.list(&[c.get(v_setting_88.get(),S("sleepMinutes"))?,{if c.truth(c.get(v_setting_88.get(),S("wakeOnMove"))?){D(1.0)}else{D(0.0)}},{if c.truth(c.get(v_setting_88.get(),S("lightOnMove"))?){D(1.0)}else{D(0.0)}}])])?);
}
Ok(U)
}
// ryunixSetSensorOptionsFrame @ 251
fn v_ryunixSetSensorOptionsFrame_89(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_sequence_90=Cell::new(U);
let v_options_91=Cell::new(U);
store(&v_sequence_90,arg(args,0));
store(&v_options_91,arg(args,1));
{

return Ok(c.call(c.load("m_ryunix_protocol",super::m_ryunix_protocol::init,"ryunixFrame")?,U,&[c.get(c.load("m_ryunix_protocol",super::m_ryunix_protocol::init,"RYUNIX_COMMAND")?,S("sensorOptions"))?,v_sequence_90.get(),D(1.0),c.list(&[{if c.truth(c.get(v_options_91.get(),S("angleSnapping"))?){D(1.0)}else{D(0.0)}},{if c.truth(c.get(v_options_91.get(),S("motionSync"))?){D(1.0)}else{D(0.0)}},{if c.truth(c.get(v_options_91.get(),S("rippleControl"))?){D(1.0)}else{D(0.0)}}])])?);
}
Ok(U)
}
// ryunixResetFrame @ 259
fn v_ryunixResetFrame_92(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_sequence_93=Cell::new(U);
store(&v_sequence_93,arg(args,0));
{

return Ok(c.call(c.load("m_ryunix_protocol",super::m_ryunix_protocol::init,"ryunixFrame")?,U,&[c.get(c.load("m_ryunix_protocol",super::m_ryunix_protocol::init,"RYUNIX_COMMAND")?,S("reset"))?,v_sequence_93.get(),D(1.0),c.list(&[D(255.0)]),D(0.0)])?);
}
Ok(U)
}
// ryunixButtonActionName @ 302
fn v_ryunixButtonActionName_94(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_code_95=Cell::new(U);
store(&v_code_95,arg(args,0));
{

{'v_loop_96: for elem in c.items(c.load("m_ryunix_protocol",super::m_ryunix_protocol::init,"RYUNIX_BUTTON_ACTIONS")?)?{c.step()?;let v_name_97=Cell::new(U);
let v_value_98=Cell::new(U);let v_v_99=elem;store(&v_name_97,c.get(v_v_99,D(0.0))?);store(&v_value_98,c.get(v_v_99,D(1.0))?);'v_loop_96_next: {{

if c.truth({let left={let left=B(c.eq(c.get(v_value_98.get(),D(0.0))?,c.get(v_code_95.get(),D(0.0))?));if c.truth(left){B(c.eq(c.get(v_value_98.get(),D(1.0))?,c.get(v_code_95.get(),D(1.0))?))}else{left}};if c.truth(left){B(c.eq(c.get(v_value_98.get(),D(2.0))?,c.get(v_code_95.get(),D(2.0))?))}else{left}}){return Ok(v_name_97.get());}
}}}}
return Ok(Null);
}
Ok(U)
}
// callback @ 357
fn v_callback_106(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_positions_102=caps[0];
let v_unset_103=caps[1];
let v_index_107=Cell::new(U);
store(&v_index_107,arg(args,0));
Ok({let left=c.get(c.val(v_positions_102),v_index_107.get())?;if left.nil(){c.val(v_unset_103)}else{left}})
}
// ryunixSetButtonsFrames @ 355
fn v_ryunixSetButtonsFrames_100(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_sequences_101=Cell::new(U);
let v_positions_102=c.slot(U);
store(&v_sequences_101,arg(args,0));
c.assign(v_positions_102,arg(args,1));
{
let v_unset_103=c.slot(U);
let v_at_104=Cell::new(U);
let v_first_105=Cell::new(U);
c.assign(v_unset_103,c.list(&[D(255.0),D(255.0),D(255.0)]));
store(&v_at_104,c.func(v_callback_106,false,Some(this),&[v_positions_102,v_unset_103]));
store(&v_first_105,c.list(&[]));
{let v_index_109=Cell::new(U);store(&v_index_109,D(0.0));'v_loop_108: while c.truth(B(c.cmp(v_index_109.get(),D(9.0))<0.0)){c.step()?;'v_loop_108_next: {let _=c.method(v_first_105.get(),S("push"),&{let mut v_v_110=Vec::new();v_v_110.extend(c.items(c.call(v_at_104.get(),U,&[v_index_109.get()])?)?);v_v_110})?;}let _={let old=v_index_109.get();let new=c.add(old,D(1.0));store(&v_index_109,new);old};}}
return Ok(c.list(&[c.call(c.load("m_ryunix_protocol",super::m_ryunix_protocol::init,"ryunixFrame")?,U,&[c.get(c.load("m_ryunix_protocol",super::m_ryunix_protocol::init,"RYUNIX_COMMAND")?,S("buttons"))?,c.get(v_sequences_101.get(),D(0.0))?,D(2.0),v_first_105.get()])?,c.call(c.load("m_ryunix_protocol",super::m_ryunix_protocol::init,"ryunixFrame")?,U,&[c.get(c.load("m_ryunix_protocol",super::m_ryunix_protocol::init,"RYUNIX_COMMAND")?,S("buttons"))?,c.get(v_sequences_101.get(),D(1.0))?,D(18.0),c.list(&{let mut v_v_111=Vec::new();v_v_111.extend(c.items(c.call(v_at_104.get(),U,&[D(9.0)])?)?);v_v_111})])?]));
}
Ok(U)
}
