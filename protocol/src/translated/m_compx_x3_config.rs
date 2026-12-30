// Native Rust port of @openmouse/protocol 0.92.0. AGPL-3.0-or-later. See tools/translate.mjs.
// compx/x3-config.js
use crate::*;
pub(super) fn init(c:&Ctx)->R{
let this=U;
c.define("m_compx_x3_config","defaultX3Settings",c.func(v_defaultX3Settings_1,false,None,&[]));
c.define("m_compx_x3_config","sum",c.func(v_sum_8,false,None,&[]));
c.define("m_compx_x3_config","putBe16",c.func(v_putBe16_15,false,None,&[]));
c.define("m_compx_x3_config","header",c.func(v_header_19,false,None,&[]));
c.define("m_compx_x3_config","x3DpiToRaw",c.func(v_x3DpiToRaw_23,false,None,&[]));
c.define("m_compx_x3_config","x3RawToDpi",c.func(v_x3RawToDpi_25,false,None,&[]));
c.define("m_compx_x3_config","x3EnabledMask",c.func(v_x3EnabledMask_27,false,None,&[]));
c.define("m_compx_x3_config","buildX3Commit",c.func(v_buildX3Commit_29,false,None,&[]));
c.define("m_compx_x3_config","buildX3Sensor",c.func(v_buildX3Sensor_31,false,None,&[]));
c.define("m_compx_x3_config","buildX3Power",c.func(v_buildX3Power_44,false,None,&[]));
c.define("m_compx_x3_config","buildX3Polling",c.func(v_buildX3Polling_50,false,None,&[]));
c.define("m_compx_x3_config","buildX3Buttons",c.func(v_buildX3Buttons_54,false,None,&[]));
c.define("m_compx_x3_config","buildX3Burst",c.func(v_buildX3Burst_62,false,None,&[]));
c.define("m_compx_x3_config","x3SimpleAction",c.func(v_x3SimpleAction_64,false,None,&[]));
c.define("m_compx_x3_config","x3KeyboardAction",c.func(v_x3KeyboardAction_66,false,None,&[]));
c.define("m_compx_x3_config","x3MacroAction",c.func(v_x3MacroAction_69,false,None,&[]));
c.define("m_compx_x3_config","buildX3MacroChunks",c.func(v_buildX3MacroChunks_71,false,None,&[]));
c.define("m_compx_x3_config","x3VoltageToPercent",c.func(v_x3VoltageToPercent_86,false,None,&[]));
c.define("m_compx_x3_config","parseX3Battery",c.func(v_parseX3Battery_95,false,None,&[]));
c.define("m_compx_x3_config","keyCode",c.func(v_keyCode_98,false,None,&[]));
c.define("m_compx_x3_config","keyName",c.func(v_keyName_105,false,None,&[]));
c.define("m_compx_x3_config","x3ParseActionLabel",c.func(v_x3ParseActionLabel_111,false,None,&[]));
c.define("m_compx_x3_config","x3ActionLabel",c.func(v_x3ActionLabel_129,false,None,&[]));
c.define("m_compx_x3_config","X3_REPORT",c.obj(&[(S("commit"),D(12.0)),
(S("sensor"),D(4.0)),
(S("power"),D(5.0)),
(S("polling"),D(6.0)),
(S("buttons"),D(8.0)),
(S("macro"),D(9.0))]));
c.define("m_compx_x3_config","X3_DPI_MIN",D(50.0));
c.define("m_compx_x3_config","X3_DPI_MAX",D(26000.0));
c.define("m_compx_x3_config","X3_DPI_STEP",D(50.0));
c.define("m_compx_x3_config","X3_MAX_STAGES",D(8.0));
c.define("m_compx_x3_config","X3_BUTTON_SLOTS",D(18.0));
c.define("m_compx_x3_config","X3_MACRO_MAX_EVENTS",D(50.0));
c.define("m_compx_x3_config","X3_RECEIVER_GAP_MS",D(500.0));
c.define("m_compx_x3_config","X3_WIRED_GAP_MS",D(15.0));
c.define("m_compx_x3_config","X3_MACRO_GAP_MS",D(15.0));
c.define("m_compx_x3_config","X3_DEFAULT_COLORS",c.list(&[c.list(&[D(255.0),D(0.0),D(0.0)]),c.list(&[D(0.0),D(255.0),D(0.0)]),c.list(&[D(0.0),D(0.0),D(255.0)]),c.list(&[D(255.0),D(255.0),D(0.0)]),c.list(&[D(0.0),D(255.0),D(255.0)]),c.list(&[D(255.0),D(0.0),D(255.0)]),c.list(&[D(255.0),D(64.0),D(0.0)]),c.list(&[D(255.0),D(255.0),D(255.0)])]));
c.define("m_compx_x3_config","X3_FACTORY_BUTTONS",c.literal("[[2,0,0],[3,0,0],[4,0,0],[13,0,0],[60,0,0],[15,0,0],[6,0,0],[5,0,0],[60,0,0],[1,0,0],[1,0,0],[1,0,0],[1,0,0],[1,0,0],[1,0,0],[1,0,0],[10,0,0],[9,0,0]]")?);
c.define("m_compx_x3_config","POLLING_CODES",c.obj(&[(S("1000"),D(1.0)),
(S("500"),D(2.0)),
(S("250"),D(4.0)),
(S("125"),D(8.0))]));
c.define("m_compx_x3_config","X3_ACTION",c.literal("{\"off\":1,\"left\":2,\"right\":3,\"middle\":4,\"backward\":5,\"forward\":6,\"doubleClick\":7,\"fire\":8,\"scrollUp\":9,\"scrollDown\":10,\"dpiCycle\":13,\"dpiUp\":14,\"dpiDown\":15,\"easyAim\":16,\"mediaPlayer\":21,\"nextTrack\":23,\"playPause\":24,\"mute\":26,\"volumeUp\":27,\"myComputer\":35,\"browserHome\":37}")?);
c.define("m_compx_x3_config","X3_MOD",c.obj(&[(S("ctrl"),D(1.0)),
(S("shift"),D(2.0)),
(S("alt"),D(4.0)),
(S("win"),D(8.0))]));
c.define("m_compx_x3_config","f",c.get(c.global("Math"),S("fround"))?);
c.define("m_compx_x3_config","X3_BUTTON_SLOT",c.obj(&[(S("Left"),D(0.0)),
(S("Right"),D(1.0)),
(S("Middle"),D(2.0)),
(S("Forward"),D(6.0)),
(S("Back"),D(7.0))]));
c.define("m_compx_x3_config","X3_MACRO_LABEL",S("Macro"));
c.define("m_compx_x3_config","NAMED_ACTIONS",c.list(&[c.list(&[S("Off"),c.get(c.load("m_compx_x3_config",super::m_compx_x3_config::init,"X3_ACTION")?,S("off"))?]),c.list(&[S("Left Click"),c.get(c.load("m_compx_x3_config",super::m_compx_x3_config::init,"X3_ACTION")?,S("left"))?]),c.list(&[S("Right Click"),c.get(c.load("m_compx_x3_config",super::m_compx_x3_config::init,"X3_ACTION")?,S("right"))?]),c.list(&[S("Middle Click"),c.get(c.load("m_compx_x3_config",super::m_compx_x3_config::init,"X3_ACTION")?,S("middle"))?]),c.list(&[S("Backward"),c.get(c.load("m_compx_x3_config",super::m_compx_x3_config::init,"X3_ACTION")?,S("backward"))?]),c.list(&[S("Forward"),c.get(c.load("m_compx_x3_config",super::m_compx_x3_config::init,"X3_ACTION")?,S("forward"))?]),c.list(&[S("Double Click"),c.get(c.load("m_compx_x3_config",super::m_compx_x3_config::init,"X3_ACTION")?,S("doubleClick"))?]),c.list(&[S("Fire Button"),c.get(c.load("m_compx_x3_config",super::m_compx_x3_config::init,"X3_ACTION")?,S("fire"))?]),c.list(&[S("Scroll Up"),c.get(c.load("m_compx_x3_config",super::m_compx_x3_config::init,"X3_ACTION")?,S("scrollUp"))?]),c.list(&[S("Scroll Down"),c.get(c.load("m_compx_x3_config",super::m_compx_x3_config::init,"X3_ACTION")?,S("scrollDown"))?]),c.list(&[S("DPI Cycle"),c.get(c.load("m_compx_x3_config",super::m_compx_x3_config::init,"X3_ACTION")?,S("dpiCycle"))?]),c.list(&[S("DPI+"),c.get(c.load("m_compx_x3_config",super::m_compx_x3_config::init,"X3_ACTION")?,S("dpiUp"))?]),c.list(&[S("DPI-"),c.get(c.load("m_compx_x3_config",super::m_compx_x3_config::init,"X3_ACTION")?,S("dpiDown"))?]),c.list(&[S("Easy Aim"),c.get(c.load("m_compx_x3_config",super::m_compx_x3_config::init,"X3_ACTION")?,S("easyAim"))?]),c.list(&[S("Media Player"),c.get(c.load("m_compx_x3_config",super::m_compx_x3_config::init,"X3_ACTION")?,S("mediaPlayer"))?]),c.list(&[S("Next Track"),c.get(c.load("m_compx_x3_config",super::m_compx_x3_config::init,"X3_ACTION")?,S("nextTrack"))?]),c.list(&[S("Play/Pause"),c.get(c.load("m_compx_x3_config",super::m_compx_x3_config::init,"X3_ACTION")?,S("playPause"))?]),c.list(&[S("Mute"),c.get(c.load("m_compx_x3_config",super::m_compx_x3_config::init,"X3_ACTION")?,S("mute"))?]),c.list(&[S("Volume Up"),c.get(c.load("m_compx_x3_config",super::m_compx_x3_config::init,"X3_ACTION")?,S("volumeUp"))?]),c.list(&[S("My Computer"),c.get(c.load("m_compx_x3_config",super::m_compx_x3_config::init,"X3_ACTION")?,S("myComputer"))?]),c.list(&[S("Browser Home"),c.get(c.load("m_compx_x3_config",super::m_compx_x3_config::init,"X3_ACTION")?,S("browserHome"))?])]));
c.define("m_compx_x3_config","X3_BUTTON_OPTIONS",c.list(&{let mut v_v_143=Vec::new();v_v_143.extend(c.items(c.method(c.load("m_compx_x3_config",super::m_compx_x3_config::init,"NAMED_ACTIONS")?,S("map"),&[c.func(v_callback_144,false,Some(this),&[])])?)?);v_v_143.push(c.load("m_compx_x3_config",super::m_compx_x3_config::init,"X3_MACRO_LABEL")?);v_v_143}));
c.define("m_compx_x3_config","MODS",c.list(&[c.list(&[S("Ctrl"),D(1.0)]),c.list(&[S("Shift"),D(2.0)]),c.list(&[S("Alt"),D(4.0)]),c.list(&[S("Win"),D(8.0)])]));
c.define("m_compx_x3_config","NAMED_KEYS",c.list(&[c.list(&[S("Enter"),D(40.0)]),c.list(&[S("Esc"),D(41.0)]),c.list(&[S("Backspace"),D(42.0)]),c.list(&[S("Tab"),D(43.0)]),c.list(&[S("Space"),D(44.0)])]));
Ok(U)
}
// callback @ 45
fn v_callback_2(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_c_3=Cell::new(U);
store(&v_c_3,arg(args,0));
Ok(c.list(&{let mut v_v_4=Vec::new();v_v_4.extend(c.items(v_c_3.get())?);v_v_4}))
}
// callback @ 54
fn v_callback_5(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_s_6=Cell::new(U);
store(&v_s_6,arg(args,0));
Ok(c.list(&{let mut v_v_7=Vec::new();v_v_7.extend(c.items(v_s_6.get())?);v_v_7}))
}
// defaultX3Settings @ 41
fn v_defaultX3Settings_1(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.obj(&[(S("dpiStages"),c.list(&[D(800.0),D(1600.0),D(2400.0),D(3200.0),D(5000.0),D(26000.0)])),
(S("activeStage"),D(0.0)),
(S("stageColors"),c.method(c.load("m_compx_x3_config",super::m_compx_x3_config::init,"X3_DEFAULT_COLORS")?,S("map"),&[c.func(v_callback_2,false,Some(this),&[])])?),
(S("lod"),D(1.0)),
(S("ripple"),B(false)),
(S("angleSnap"),B(false)),
(S("motionSync"),B(false)),
(S("pollingHz"),D(1000.0)),
(S("sleepMinutes"),D(5.0)),
(S("deepSleepMinutes"),D(30.0)),
(S("debounceMs"),D(4.0)),
(S("buttons"),c.method(c.load("m_compx_x3_config",super::m_compx_x3_config::init,"X3_FACTORY_BUTTONS")?,S("map"),&[c.func(v_callback_5,false,Some(this),&[])])?)]));
}
Ok(U)
}
// sum @ 57
fn v_sum_8(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_data_9=Cell::new(U);
let v_from_10=Cell::new(U);
let v_to_11=Cell::new(U);
store(&v_data_9,arg(args,0));
store(&v_from_10,arg(args,1));
store(&v_to_11,arg(args,2));
{
let v_s_12=Cell::new(U);
store(&v_s_12,D(0.0));
{let v_i_14=Cell::new(U);store(&v_i_14,v_from_10.get());'v_loop_13: while c.truth(B(c.cmp(v_i_14.get(),v_to_11.get())<=0.0)){c.step()?;'v_loop_13_next: {let _={let old=v_s_12.get();let new=c.add(old,c.get(v_data_9.get(),v_i_14.get())?);store(&v_s_12,new);new};}let _={let old=v_i_14.get();let new=c.add(old,D(1.0));store(&v_i_14,new);old};}}
return Ok(D((c.int(v_s_12.get())&c.int(D(65535.0)))as f64));
}
Ok(U)
}
// putBe16 @ 63
fn v_putBe16_15(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_data_16=Cell::new(U);
let v_offset_17=Cell::new(U);
let v_value_18=Cell::new(U);
store(&v_data_16,arg(args,0));
store(&v_offset_17,arg(args,1));
store(&v_value_18,arg(args,2));
{

let _={let obj=v_data_16.get();let key=v_offset_17.get();c.set(obj,key,D((c.int(D((c.int(v_value_18.get())>>(c.int(D(8.0))&31))as f64))&c.int(D(255.0)))as f64))?};
let _={let obj=v_data_16.get();let key=c.add(v_offset_17.get(),D(1.0));c.set(obj,key,D((c.int(v_value_18.get())&c.int(D(255.0)))as f64))?};
}
Ok(U)
}
// header @ 67
fn v_header_19(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_id_20=Cell::new(U);
let v_length_21=Cell::new(U);
store(&v_id_20,arg(args,0));
store(&v_length_21,arg(args,1));
{
let v_out_22=Cell::new(U);
store(&v_out_22,c.new_(c.global("Uint8Array"),&[v_length_21.get()])?);
let _={let obj=v_out_22.get();let key=D(0.0);c.set(obj,key,v_id_20.get())?};
let _={let obj=v_out_22.get();let key=D(1.0);c.set(obj,key,v_length_21.get())?};
let _={let obj=v_out_22.get();let key=D(2.0);c.set(obj,key,D(1.0))?};
return Ok(v_out_22.get());
}
Ok(U)
}
// x3DpiToRaw @ 74
fn v_x3DpiToRaw_23(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_dpi_24=Cell::new(U);
store(&v_dpi_24,arg(args,0));
{

if c.truth({let left={let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_dpi_24.get()])?));if !c.truth(left){B(c.cmp(v_dpi_24.get(),c.load("m_compx_x3_config",super::m_compx_x3_config::init,"X3_DPI_MIN")?)<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_dpi_24.get(),c.load("m_compx_x3_config",super::m_compx_x3_config::init,"X3_DPI_MAX")?)>0.0)}else{left}};if !c.truth(left){B(!c.eq(D(c.num(v_dpi_24.get())%c.num(c.load("m_compx_x3_config",super::m_compx_x3_config::init,"X3_DPI_STEP")?)),D(0.0)))}else{left}}){{

return Err(c.new_(c.global("RangeError"),&[c.concat(&[S("X3 DPI must be "),c.load("m_compx_x3_config",super::m_compx_x3_config::init,"X3_DPI_MIN")?,S(".."),c.load("m_compx_x3_config",super::m_compx_x3_config::init,"X3_DPI_MAX")?,S(" in steps of "),c.load("m_compx_x3_config",super::m_compx_x3_config::init,"X3_DPI_STEP")?,S(", got "),v_dpi_24.get(),S("")])])?);
}}
return Ok(D(c.num(D(c.num(v_dpi_24.get())/c.num(c.load("m_compx_x3_config",super::m_compx_x3_config::init,"X3_DPI_STEP")?)))-c.num(D(1.0))));
}
Ok(U)
}
// x3RawToDpi @ 80
fn v_x3RawToDpi_25(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_raw_26=Cell::new(U);
store(&v_raw_26,arg(args,0));
{

return Ok(D(c.num(c.add(v_raw_26.get(),D(1.0)))*c.num(c.load("m_compx_x3_config",super::m_compx_x3_config::init,"X3_DPI_STEP")?)));
}
Ok(U)
}
// x3EnabledMask @ 83
fn v_x3EnabledMask_27(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_s_28=Cell::new(U);
store(&v_s_28,arg(args,0));
{

return Ok({let left=c.get(v_s_28.get(),S("enabledMask"))?;if left.nil(){D(c.num(D((c.int(D(1.0))<<(c.int(c.method(c.global("Math"),S("min"),&[c.get(c.get(v_s_28.get(),S("dpiStages"))?,S("length"))?,c.load("m_compx_x3_config",super::m_compx_x3_config::init,"X3_MAX_STAGES")?])?)&31))as f64))-c.num(D(1.0)))}else{left}});
}
Ok(U)
}
// buildX3Commit @ 86
fn v_buildX3Commit_29(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_out_30=Cell::new(U);
store(&v_out_30,c.new_(c.global("Uint8Array"),&[D(10.0)])?);
let _=c.method(v_out_30.get(),S("set"),&[c.list(&[D(12.0),D(10.0),D(1.0),D(254.0),D(1.0),D(254.0)])])?;
return Ok(v_out_30.get());
}
Ok(U)
}
// callback @ 101
fn v_callback_35(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_out_34=caps[0];
let v_dpi_36=Cell::new(U);
let v_i_37=Cell::new(U);
store(&v_dpi_36,arg(args,0));
store(&v_i_37,arg(args,1));
{
let v_raw_38=Cell::new(U);
store(&v_raw_38,c.call(c.load("m_compx_x3_config",super::m_compx_x3_config::init,"x3DpiToRaw")?,U,&[v_dpi_36.get()])?);
let _={let obj=c.val(v_out_34);let key=c.add(D(8.0),v_i_37.get());c.set(obj,key,D((c.int(v_raw_38.get())&c.int(D(255.0)))as f64))?};
let _={let obj=c.val(v_out_34);let key=c.add(D(16.0),v_i_37.get());c.set(obj,key,D((c.int(v_raw_38.get())>>(c.int(D(8.0))&31))as f64))?};
}
Ok(U)
}
// callback @ 107
fn v_callback_39(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_out_34=caps[0];
let v_c_40=Cell::new(U);
let v_i_41=Cell::new(U);
store(&v_c_40,arg(args,0));
store(&v_i_41,arg(args,1));
{

{let v_k_43=Cell::new(U);store(&v_k_43,D(0.0));'v_loop_42: while c.truth(B(c.cmp(v_k_43.get(),D(3.0))<0.0)){c.step()?;'v_loop_42_next: {{

if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[c.get(v_c_40.get(),v_k_43.get())?])?));if !c.truth(left){B(c.cmp(c.get(v_c_40.get(),v_k_43.get())?,D(0.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(c.get(v_c_40.get(),v_k_43.get())?,D(255.0))>0.0)}else{left}}){return Err(c.new_(c.global("RangeError"),&[S("X3 colour channel must be 0..255")])?);}
let _={let obj=c.val(v_out_34);let key=c.add(c.add(D(25.0),D(c.num(D(3.0))*c.num(v_i_41.get()))),v_k_43.get());c.set(obj,key,c.get(v_c_40.get(),v_k_43.get())?)?};
}}let _={let old=v_k_43.get();let new=c.add(old,D(1.0));store(&v_k_43,new);old};}}
}
Ok(U)
}
// buildX3Sensor @ 91
fn v_buildX3Sensor_31(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_s_32=Cell::new(U);
store(&v_s_32,arg(args,0));
{
let v_count_33=Cell::new(U);
let v_out_34=c.slot(U);
store(&v_count_33,c.get(c.get(v_s_32.get(),S("dpiStages"))?,S("length"))?);
if c.truth(B(c.cmp(v_count_33.get(),D(1.0))<0.0)){return Err(c.new_(c.global("RangeError"),&[S("X3 needs at least one DPI stage")])?);}
c.assign(v_out_34,c.call(c.load("m_compx_x3_config",super::m_compx_x3_config::init,"header")?,U,&[c.get(c.load("m_compx_x3_config",super::m_compx_x3_config::init,"X3_REPORT")?,S("sensor"))?,D(56.0)])?);
let _={let obj=c.val(v_out_34);let key=D(3.0);c.set(obj,key,{if c.truth(c.get(v_s_32.get(),S("lod"))?){D(1.0)}else{D(0.0)}})?};
let _={let obj=c.val(v_out_34);let key=D(4.0);c.set(obj,key,{if c.truth(c.get(v_s_32.get(),S("ripple"))?){D(1.0)}else{D(0.0)}})?};
let _={let obj=c.val(v_out_34);let key=D(5.0);c.set(obj,key,D((c.int(c.call(c.load("m_compx_x3_config",super::m_compx_x3_config::init,"x3EnabledMask")?,U,&[v_s_32.get()])?)&c.int(D(255.0)))as f64))?};
let _={let obj=c.val(v_out_34);let key=D(6.0);c.set(obj,key,{if c.truth(c.get(v_s_32.get(),S("angleSnap"))?){D(1.0)}else{D(0.0)}})?};
let _={let obj=c.val(v_out_34);let key=D(7.0);c.set(obj,key,{if c.truth(c.get(v_s_32.get(),S("motionSync"))?){D(1.0)}else{D(0.0)}})?};
let _=c.method(c.method(c.get(v_s_32.get(),S("dpiStages"))?,S("slice"),&[D(0.0),c.load("m_compx_x3_config",super::m_compx_x3_config::init,"X3_MAX_STAGES")?])?,S("forEach"),&[c.func(v_callback_35,false,Some(this),&[v_out_34])])?;
let _={let obj=c.val(v_out_34);let key=D(24.0);c.set(obj,key,c.add(D(c.num(c.get(v_s_32.get(),S("activeStage"))?)%c.num(v_count_33.get())),D(1.0)))?};
let _=c.method(c.method(c.get(v_s_32.get(),S("stageColors"))?,S("slice"),&[D(0.0),c.load("m_compx_x3_config",super::m_compx_x3_config::init,"X3_MAX_STAGES")?])?,S("forEach"),&[c.func(v_callback_39,false,Some(this),&[v_out_34])])?;
let _={let obj=c.val(v_out_34);let key=D(49.0);c.set(obj,key,D(1.0))?};
let _=c.call(c.load("m_compx_x3_config",super::m_compx_x3_config::init,"putBe16")?,U,&[c.val(v_out_34),D(50.0),c.call(c.load("m_compx_x3_config",super::m_compx_x3_config::init,"sum")?,U,&[c.val(v_out_34),D(3.0),D(49.0)])?])?;
return Ok(c.val(v_out_34));
}
Ok(U)
}
// buildX3Power @ 118
fn v_buildX3Power_44(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_s_45=Cell::new(U);
store(&v_s_45,arg(args,0));
{
let v_sleepRaw_46=Cell::new(U);
let v_deep_47=Cell::new(U);
let v_debounceRaw_48=Cell::new(U);
let v_out_49=Cell::new(U);
store(&v_sleepRaw_46,c.method(c.global("Math"),S("round"),&[D(c.num(c.get(v_s_45.get(),S("sleepMinutes"))?)*c.num(D(2.0)))])?);
if c.truth({let left=B(c.cmp(v_sleepRaw_46.get(),D(1.0))<0.0);if !c.truth(left){B(c.cmp(v_sleepRaw_46.get(),D(60.0))>0.0)}else{left}}){return Err(c.new_(c.global("RangeError"),&[S("X3 sleep must be 0.5..30 minutes")])?);}
store(&v_deep_47,c.get(v_s_45.get(),S("deepSleepMinutes"))?);
if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_deep_47.get()])?));if !c.truth(left){B(c.cmp(v_deep_47.get(),D(1.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_deep_47.get(),D(60.0))>0.0)}else{left}}){return Err(c.new_(c.global("RangeError"),&[S("X3 deep sleep must be 1..60 minutes")])?);}
store(&v_debounceRaw_48,c.method(c.global("Math"),S("trunc"),&[D(c.num(c.get(v_s_45.get(),S("debounceMs"))?)/c.num(D(2.0)))])?);
if c.truth({let left=B(c.cmp(v_debounceRaw_48.get(),D(1.0))<0.0);if !c.truth(left){B(c.cmp(v_debounceRaw_48.get(),D(25.0))>0.0)}else{left}}){return Err(c.new_(c.global("RangeError"),&[S("X3 debounce must be 2..51 ms")])?);}
store(&v_out_49,c.call(c.load("m_compx_x3_config",super::m_compx_x3_config::init,"header")?,U,&[c.get(c.load("m_compx_x3_config",super::m_compx_x3_config::init,"X3_REPORT")?,S("power"))?,D(15.0)])?);
let _={let obj=v_out_49.get();let key=D(3.0);c.set(obj,key,D(0.0))?};
let _={let obj=v_out_49.get();let key=D(4.0);c.set(obj,key,D((c.int(D((c.int(v_deep_47.get())&c.int(D(240.0)))as f64))|c.int(D(3.0)))as f64))?};
let _={let obj=v_out_49.get();let key=D(5.0);c.set(obj,key,D((c.int(D((c.int(D((c.int(v_deep_47.get())&c.int(D(15.0)))as f64))<<(c.int(D(4.0))&31))as f64))|c.int(D(8.0)))as f64))?};
let _={let obj=v_out_49.get();let key=D(8.0);c.set(obj,key,D(255.0))?};
let _={let obj=v_out_49.get();let key=D(9.0);c.set(obj,key,v_sleepRaw_46.get())?};
let _={let obj=v_out_49.get();let key=D(10.0);c.set(obj,key,v_debounceRaw_48.get())?};
let _=c.call(c.load("m_compx_x3_config",super::m_compx_x3_config::init,"putBe16")?,U,&[v_out_49.get(),D(11.0),c.call(c.load("m_compx_x3_config",super::m_compx_x3_config::init,"sum")?,U,&[v_out_49.get(),D(3.0),D(10.0)])?])?;
return Ok(v_out_49.get());
}
Ok(U)
}
// buildX3Polling @ 139
fn v_buildX3Polling_50(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_hz_51=Cell::new(U);
store(&v_hz_51,arg(args,0));
{
let v_code_52=Cell::new(U);
let v_out_53=Cell::new(U);
store(&v_code_52,c.get(c.load("m_compx_x3_config",super::m_compx_x3_config::init,"POLLING_CODES")?,v_hz_51.get())?);
if c.truth(B(c.eq(v_code_52.get(),U))){return Err(c.new_(c.global("RangeError"),&[c.concat(&[S("X3 polling rate must be 125, 250, 500 or 1000, got "),v_hz_51.get(),S("")])])?);}
store(&v_out_53,c.call(c.load("m_compx_x3_config",super::m_compx_x3_config::init,"header")?,U,&[c.get(c.load("m_compx_x3_config",super::m_compx_x3_config::init,"X3_REPORT")?,S("polling"))?,D(9.0)])?);
let _={let obj=v_out_53.get();let key=D(3.0);c.set(obj,key,v_code_52.get())?};
let _={let obj=v_out_53.get();let key=D(4.0);c.set(obj,key,D(c.num(D(255.0))-c.num(v_code_52.get())))?};
return Ok(v_out_53.get());
}
Ok(U)
}
// callback @ 151
fn v_callback_57(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_b_58=Cell::new(U);
store(&v_b_58,arg(args,0));
Ok(B(c.eq(c.get(v_b_58.get(),D(0.0))?,D(2.0))))
}
// callback @ 154
fn v_callback_59(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_out_56=caps[0];
let v_b_60=Cell::new(U);
let v_i_61=Cell::new(U);
store(&v_b_60,arg(args,0));
store(&v_i_61,arg(args,1));
Ok(c.method(c.val(v_out_56),S("set"),&[v_b_60.get(),c.add(D(3.0),D(c.num(D(3.0))*c.num(v_i_61.get())))])?)
}
// buildX3Buttons @ 148
fn v_buildX3Buttons_54(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_buttons_55=Cell::new(U);
store(&v_buttons_55,arg(args,0));
{
let v_out_56=c.slot(U);
if c.truth(B(!c.eq(c.get(v_buttons_55.get(),S("length"))?,c.load("m_compx_x3_config",super::m_compx_x3_config::init,"X3_BUTTON_SLOTS")?))){return Err(c.new_(c.global("RangeError"),&[c.concat(&[S("X3 needs "),c.load("m_compx_x3_config",super::m_compx_x3_config::init,"X3_BUTTON_SLOTS")?,S(" button slots")])])?);}
if c.truth(B(!c.truth(c.method(v_buttons_55.get(),S("some"),&[c.func(v_callback_57,false,Some(this),&[])])?))){return Err(c.new_(c.global("RangeError"),&[S("X3 needs at least one slot set to Left click")])?);}
c.assign(v_out_56,c.call(c.load("m_compx_x3_config",super::m_compx_x3_config::init,"header")?,U,&[c.get(c.load("m_compx_x3_config",super::m_compx_x3_config::init,"X3_REPORT")?,S("buttons"))?,D(59.0)])?);
let _=c.method(v_buttons_55.get(),S("forEach"),&[c.func(v_callback_59,false,Some(this),&[v_out_56])])?;
let _=c.call(c.load("m_compx_x3_config",super::m_compx_x3_config::init,"putBe16")?,U,&[c.val(v_out_56),D(57.0),c.call(c.load("m_compx_x3_config",super::m_compx_x3_config::init,"sum")?,U,&[c.val(v_out_56),D(3.0),D(56.0)])?])?;
return Ok(c.val(v_out_56));
}
Ok(U)
}
// buildX3Burst @ 158
fn v_buildX3Burst_62(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_s_63=Cell::new(U);
store(&v_s_63,arg(args,0));
{

return Ok(c.list(&[c.call(c.load("m_compx_x3_config",super::m_compx_x3_config::init,"buildX3Commit")?,U,&[])?,c.call(c.load("m_compx_x3_config",super::m_compx_x3_config::init,"buildX3Sensor")?,U,&[v_s_63.get()])?,c.call(c.load("m_compx_x3_config",super::m_compx_x3_config::init,"buildX3Power")?,U,&[v_s_63.get()])?,c.call(c.load("m_compx_x3_config",super::m_compx_x3_config::init,"buildX3Polling")?,U,&[c.get(v_s_63.get(),S("pollingHz"))?])?,c.call(c.load("m_compx_x3_config",super::m_compx_x3_config::init,"buildX3Buttons")?,U,&[c.get(v_s_63.get(),S("buttons"))?])?]));
}
Ok(U)
}
// x3SimpleAction @ 185
fn v_x3SimpleAction_64(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_code_65=Cell::new(U);
store(&v_code_65,arg(args,0));
{

return Ok(c.list(&[v_code_65.get(),D(0.0),D(0.0)]));
}
Ok(U)
}
// x3KeyboardAction @ 188
fn v_x3KeyboardAction_66(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_modifiers_67=Cell::new(U);
let v_hidKey_68=Cell::new(U);
store(&v_modifiers_67,arg(args,0));
store(&v_hidKey_68,arg(args,1));
{

if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_modifiers_67.get()])?));if !c.truth(left){B(c.cmp(v_modifiers_67.get(),D(0.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_modifiers_67.get(),D(15.0))>0.0)}else{left}}){return Err(c.new_(c.global("RangeError"),&[S("X3 modifiers must be 0..15")])?);}
if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_hidKey_68.get()])?));if !c.truth(left){B(c.cmp(v_hidKey_68.get(),D(0.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_hidKey_68.get(),D(255.0))>0.0)}else{left}}){return Err(c.new_(c.global("RangeError"),&[S("X3 HID key must be 0..255")])?);}
return Ok(c.list(&[D(17.0),v_modifiers_67.get(),v_hidKey_68.get()]));
}
Ok(U)
}
// x3MacroAction @ 195
fn v_x3MacroAction_69(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_slot_70=Cell::new(U);
store(&v_slot_70,arg(args,0));
{

if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_slot_70.get()])?));if !c.truth(left){B(c.cmp(v_slot_70.get(),D(1.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_slot_70.get(),D(255.0))>0.0)}else{left}}){return Err(c.new_(c.global("RangeError"),&[S("X3 macro slot must be 1..255")])?);}
return Ok(c.list(&[D(18.0),D(0.0),v_slot_70.get()]));
}
Ok(U)
}
// callback @ 209
fn v_callback_77(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_block_75=caps[0];
let v_e_78=Cell::new(U);
let v_i_79=Cell::new(U);
store(&v_e_78,arg(args,0));
store(&v_i_79,arg(args,1));
{

if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[c.get(v_e_78.get(),S("usage"))?])?));if !c.truth(left){B(c.cmp(c.get(v_e_78.get(),S("usage"))?,D(0.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(c.get(v_e_78.get(),S("usage"))?,D(127.0))>0.0)}else{left}}){return Err(c.new_(c.global("RangeError"),&[S("X3 macro usage must be 0..127")])?);}
let _={let obj=c.val(v_block_75);let key=c.add(D(26.0),D(c.num(D(2.0))*c.num(v_i_79.get())));c.set(obj,key,{if c.truth(c.get(v_e_78.get(),S("down"))?){D(1.0)}else{D(129.0)}})?};
let _={let obj=c.val(v_block_75);let key=c.add(D(27.0),D(c.num(D(2.0))*c.num(v_i_79.get())));c.set(obj,key,c.get(v_e_78.get(),S("usage"))?)?};
}
Ok(U)
}
// callback @ 216
fn v_callback_80(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_block_75=caps[0];
let v_length_81=Cell::new(U);
let v_index_82=Cell::new(U);
let v_from_83=Cell::new(U);
let v_to_84=Cell::new(U);
store(&v_length_81,arg(args,0));
store(&v_index_82,arg(args,1));
store(&v_from_83,arg(args,2));
store(&v_to_84,arg(args,3));
{
let v_out_85=Cell::new(U);
store(&v_out_85,c.new_(c.global("Uint8Array"),&[v_length_81.get()])?);
let _=c.method(v_out_85.get(),S("set"),&[c.list(&[D(9.0),v_length_81.get(),D(8.0),v_index_82.get()])])?;
let _=c.method(v_out_85.get(),S("set"),&[c.method(c.val(v_block_75),S("subarray"),&[v_from_83.get(),v_to_84.get()])?,D(4.0)])?;
return Ok(v_out_85.get());
}
Ok(U)
}
// buildX3MacroChunks @ 200
fn v_buildX3MacroChunks_71(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_events_72=Cell::new(U);
let v_slot_73=Cell::new(U);
store(&v_events_72,arg(args,0));
let v_v_74=arg(args,1);store(&v_slot_73,if v_v_74.undef(){D(2.0)}else{v_v_74});
{
let v_block_75=c.slot(U);
let v_chunk_76=Cell::new(U);
if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_slot_73.get()])?));if !c.truth(left){B(c.cmp(v_slot_73.get(),D(1.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_slot_73.get(),D(255.0))>0.0)}else{left}}){return Err(c.new_(c.global("RangeError"),&[S("X3 macro slot must be 1..255")])?);}
if c.truth(B(c.cmp(c.get(v_events_72.get(),S("length"))?,c.load("m_compx_x3_config",super::m_compx_x3_config::init,"X3_MACRO_MAX_EVENTS")?)>0.0)){return Err(c.new_(c.global("RangeError"),&[c.concat(&[S("X3 macro holds at most "),c.load("m_compx_x3_config",super::m_compx_x3_config::init,"X3_MACRO_MAX_EVENTS")?,S(" events")])])?);}
c.assign(v_block_75,c.new_(c.global("Uint8Array"),&[D(128.0)])?);
let _={let obj=c.val(v_block_75);let key=D(0.0);c.set(obj,key,v_slot_73.get())?};
let _={let obj=c.val(v_block_75);let key=D(4.0);c.set(obj,key,D(1.0))?};
let _={let obj=c.val(v_block_75);let key=D(25.0);c.set(obj,key,c.get(v_events_72.get(),S("length"))?)?};
let _=c.method(v_events_72.get(),S("forEach"),&[c.func(v_callback_77,false,Some(this),&[v_block_75])])?;
let _=c.call(c.load("m_compx_x3_config",super::m_compx_x3_config::init,"putBe16")?,U,&[c.val(v_block_75),D(126.0),c.call(c.load("m_compx_x3_config",super::m_compx_x3_config::init,"sum")?,U,&[c.val(v_block_75),D(0.0),D(125.0)])?])?;
store(&v_chunk_76,c.func(v_callback_80,false,Some(this),&[v_block_75]));
return Ok(c.list(&[c.call(v_chunk_76.get(),U,&[D(64.0),D(0.0),D(0.0),D(60.0)])?,c.call(v_chunk_76.get(),U,&[D(64.0),D(1.0),D(60.0),D(120.0)])?,c.call(v_chunk_76.get(),U,&[D(12.0),D(2.0),D(120.0),D(128.0)])?]));
}
Ok(U)
}
// callback @ 227
fn v_callback_90(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_v_88=caps[0];
let v_lo_91=Cell::new(U);
let v_span_92=Cell::new(U);
let v_base_93=Cell::new(U);
let v_gain_94=Cell::new(U);
store(&v_lo_91,arg(args,0));
store(&v_span_92,arg(args,1));
store(&v_base_93,arg(args,2));
store(&v_gain_94,arg(args,3));
Ok(c.add(v_base_93.get(),c.method(c.global("Math"),S("trunc"),&[c.call(c.load("m_compx_x3_config",super::m_compx_x3_config::init,"f")?,U,&[D(c.num(c.call(c.load("m_compx_x3_config",super::m_compx_x3_config::init,"f")?,U,&[D(c.num(c.call(c.load("m_compx_x3_config",super::m_compx_x3_config::init,"f")?,U,&[D(c.num(c.val(v_v_88))-c.num(c.call(c.load("m_compx_x3_config",super::m_compx_x3_config::init,"f")?,U,&[v_lo_91.get()])?))])?)/c.num(c.call(c.load("m_compx_x3_config",super::m_compx_x3_config::init,"f")?,U,&[v_span_92.get()])?))])?)*c.num(c.call(c.load("m_compx_x3_config",super::m_compx_x3_config::init,"f")?,U,&[v_gain_94.get()])?))])?])?))
}
// x3VoltageToPercent @ 225
fn v_x3VoltageToPercent_86(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_voltage_87=Cell::new(U);
store(&v_voltage_87,arg(args,0));
{
let v_v_88=c.slot(U);
let v_seg_89=Cell::new(U);
c.assign(v_v_88,c.call(c.load("m_compx_x3_config",super::m_compx_x3_config::init,"f")?,U,&[v_voltage_87.get()])?);
store(&v_seg_89,c.func(v_callback_90,false,Some(this),&[v_v_88]));
if c.truth(B(c.cmp(c.val(v_v_88),c.call(c.load("m_compx_x3_config",super::m_compx_x3_config::init,"f")?,U,&[D(4.18)])?)>=0.0)){return Ok(D(100.0));}
if c.truth(B(c.cmp(c.val(v_v_88),c.call(c.load("m_compx_x3_config",super::m_compx_x3_config::init,"f")?,U,&[D(4.08)])?)>=0.0)){return Ok(c.call(v_seg_89.get(),U,&[D(4.08),D(0.1),D(90.0),D(10.0)])?);}
if c.truth(B(c.cmp(c.val(v_v_88),c.call(c.load("m_compx_x3_config",super::m_compx_x3_config::init,"f")?,U,&[D(3.98)])?)>=0.0)){return Ok(c.call(v_seg_89.get(),U,&[D(3.98),D(0.1),D(75.0),D(15.0)])?);}
if c.truth(B(c.cmp(c.val(v_v_88),c.call(c.load("m_compx_x3_config",super::m_compx_x3_config::init,"f")?,U,&[D(3.88)])?)>=0.0)){return Ok(c.call(v_seg_89.get(),U,&[D(3.88),D(0.1),D(60.0),D(15.0)])?);}
if c.truth(B(c.cmp(c.val(v_v_88),c.call(c.load("m_compx_x3_config",super::m_compx_x3_config::init,"f")?,U,&[D(3.78)])?)>=0.0)){return Ok(c.call(v_seg_89.get(),U,&[D(3.78),D(0.1),D(40.0),D(20.0)])?);}
if c.truth(B(c.cmp(c.val(v_v_88),c.call(c.load("m_compx_x3_config",super::m_compx_x3_config::init,"f")?,U,&[D(3.68)])?)>=0.0)){return Ok(c.call(v_seg_89.get(),U,&[D(3.68),D(0.1),D(20.0),D(20.0)])?);}
if c.truth(B(c.cmp(c.val(v_v_88),c.call(c.load("m_compx_x3_config",super::m_compx_x3_config::init,"f")?,U,&[D(3.55)])?)>=0.0)){return Ok(c.call(v_seg_89.get(),U,&[D(3.55),D(0.13),D(5.0),D(15.0)])?);}
if c.truth(B(c.cmp(c.val(v_v_88),c.call(c.load("m_compx_x3_config",super::m_compx_x3_config::init,"f")?,U,&[D(3.4)])?)>=0.0)){return Ok(c.call(v_seg_89.get(),U,&[D(3.4),D(0.15),D(0.0),D(5.0)])?);}
return Ok(D(0.0));
}
Ok(U)
}
// parseX3Battery @ 246
fn v_parseX3Battery_95(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_data_96=Cell::new(U);
store(&v_data_96,arg(args,0));
{
let v_voltage_97=Cell::new(U);
if c.truth({let left={let left=B(c.cmp(c.get(v_data_96.get(),S("length"))?,D(5.0))<0.0);if !c.truth(left){B(!c.eq(c.get(v_data_96.get(),D(0.0))?,D(3.0)))}else{left}};if !c.truth(left){B(!c.eq(c.get(v_data_96.get(),D(1.0))?,D(16.0)))}else{left}}){return Ok(Null);}
store(&v_voltage_97,c.call(c.load("m_compx_x3_config",super::m_compx_x3_config::init,"f")?,U,&[D(c.num(c.get(v_data_96.get(),D(2.0))?)/c.num(D(16.0)))])?);
return Ok(c.obj(&[(S("rawByte"),c.get(v_data_96.get(),D(2.0))?),
(S("voltage"),v_voltage_97.get()),
(S("percent"),c.call(c.load("m_compx_x3_config",super::m_compx_x3_config::init,"x3VoltageToPercent")?,U,&[v_voltage_97.get()])?),
(S("charging"),B(!c.eq(D((c.int(c.get(v_data_96.get(),D(3.0))?)&c.int(D(2.0)))as f64),D(0.0))))]));
}
Ok(U)
}
// callback @ 292
fn v_callback_102(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_name_99=caps[0];
let v_n_103=Cell::new(U);
let v_v_104=arg(args,0);store(&v_n_103,c.get(v_v_104,D(0.0))?);
Ok(B(c.eq(v_n_103.get(),c.val(v_name_99))))
}
// keyCode @ 282
fn v_keyCode_98(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_name_99=c.slot(U);
c.assign(v_name_99,arg(args,0));
{
let v_f_100=Cell::new(U);
if c.truth(c.method(c.pattern("^[A-Z]$",""),S("test"),&[c.val(v_name_99)])?){return Ok(D(c.num(c.add(D(4.0),c.method(c.val(v_name_99),S("charCodeAt"),&[D(0.0)])?))-c.num(D(65.0))));}
if c.truth(c.method(c.pattern("^[1-9]$",""),S("test"),&[c.val(v_name_99)])?){return Ok(D(c.num(c.add(D(30.0),c.call(c.global("Number"),U,&[c.val(v_name_99)])?))-c.num(D(1.0))));}
if c.truth(B(c.eq(c.val(v_name_99),S("0")))){return Ok(D(39.0));}
store(&v_f_100,c.method(c.pattern("^F(\\d{1,2})$",""),S("exec"),&[c.val(v_name_99)])?);
if c.truth({let left={let left=v_f_100.get();if c.truth(left){B(c.cmp(c.call(c.global("Number"),U,&[c.get(v_f_100.get(),D(1.0))?])?,D(1.0))>=0.0)}else{left}};if c.truth(left){B(c.cmp(c.call(c.global("Number"),U,&[c.get(v_f_100.get(),D(1.0))?])?,D(12.0))<=0.0)}else{left}}){return Ok(D(c.num(c.add(D(58.0),c.call(c.global("Number"),U,&[c.get(v_f_100.get(),D(1.0))?])?))-c.num(D(1.0))));}
return Ok('v_opt_101: {c.get({let optional=c.method(c.load("m_compx_x3_config",super::m_compx_x3_config::init,"NAMED_KEYS")?,S("find"),&[c.func(v_callback_102,false,Some(this),&[v_name_99])])?;if optional.nil(){break 'v_opt_101 U;}optional},D(1.0))?});
}
Ok(U)
}
// callback @ 303
fn v_callback_108(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_code_106=caps[0];
let v_c_109=Cell::new(U);
let v_v_110=arg(args,0);store(&v_c_109,c.get(v_v_110,D(1.0))?);
Ok(B(c.eq(v_c_109.get(),c.val(v_code_106))))
}
// keyName @ 294
fn v_keyName_105(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_code_106=c.slot(U);
c.assign(v_code_106,arg(args,0));
{

if c.truth({let left=B(c.cmp(c.val(v_code_106),D(4.0))>=0.0);if c.truth(left){B(c.cmp(c.val(v_code_106),D(29.0))<=0.0)}else{left}}){return Ok(c.method(c.global("String"),S("fromCharCode"),&[D(c.num(c.add(D(65.0),c.val(v_code_106)))-c.num(D(4.0)))])?);}
if c.truth({let left=B(c.cmp(c.val(v_code_106),D(30.0))>=0.0);if c.truth(left){B(c.cmp(c.val(v_code_106),D(38.0))<=0.0)}else{left}}){return Ok(c.call(c.global("String"),U,&[D(c.num(c.val(v_code_106))-c.num(D(29.0)))])?);}
if c.truth(B(c.eq(c.val(v_code_106),D(39.0)))){return Ok(S("0"));}
if c.truth({let left=B(c.cmp(c.val(v_code_106),D(58.0))>=0.0);if c.truth(left){B(c.cmp(c.val(v_code_106),D(69.0))<=0.0)}else{left}}){return Ok(c.concat(&[S("F"),D(c.num(c.val(v_code_106))-c.num(D(57.0))),S("")]));}
return Ok('v_opt_107: {c.get({let optional=c.method(c.load("m_compx_x3_config",super::m_compx_x3_config::init,"NAMED_KEYS")?,S("find"),&[c.func(v_callback_108,false,Some(this),&[v_code_106])])?;if optional.nil(){break 'v_opt_107 U;}optional},D(0.0))?});
}
Ok(U)
}
// callback @ 308
fn v_callback_120(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_label_112=caps[0];
let v_l_121=Cell::new(U);
let v_v_122=arg(args,0);store(&v_l_121,c.get(v_v_122,D(0.0))?);
Ok(B(c.eq(v_l_121.get(),c.val(v_label_112))))
}
// callback @ 315
fn v_callback_126(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_p_124=caps[0];
let v_n_127=Cell::new(U);
let v_v_128=arg(args,0);store(&v_n_127,c.get(v_v_128,D(0.0))?);
Ok(B(c.eq(v_n_127.get(),c.val(v_p_124))))
}
// x3ParseActionLabel @ 305
fn v_x3ParseActionLabel_111(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_label_112=c.slot(U);
let v_macroSlot_113=Cell::new(U);
c.assign(v_label_112,arg(args,0));
let v_v_114=arg(args,1);store(&v_macroSlot_113,if v_v_114.undef(){D(2.0)}else{v_v_114});
{
let v_named_115=Cell::new(U);
let v_parts_116=Cell::new(U);
let v_last_117=Cell::new(U);
let v_mods_118=Cell::new(U);
let v_key_119=Cell::new(U);
if c.truth(B(c.eq(c.val(v_label_112),c.load("m_compx_x3_config",super::m_compx_x3_config::init,"X3_MACRO_LABEL")?))){return Ok(c.call(c.load("m_compx_x3_config",super::m_compx_x3_config::init,"x3MacroAction")?,U,&[v_macroSlot_113.get()])?);}
store(&v_named_115,c.method(c.load("m_compx_x3_config",super::m_compx_x3_config::init,"NAMED_ACTIONS")?,S("find"),&[c.func(v_callback_120,false,Some(this),&[v_label_112])])?);
if c.truth(v_named_115.get()){return Ok(c.call(c.load("m_compx_x3_config",super::m_compx_x3_config::init,"x3SimpleAction")?,U,&[c.get(v_named_115.get(),D(1.0))?])?);}
store(&v_parts_116,c.method(c.val(v_label_112),S("split"),&[S("+")])?);
store(&v_last_117,c.method(v_parts_116.get(),S("pop"),&[])?);
store(&v_mods_118,D(0.0));
{'v_loop_123: for elem in c.items(v_parts_116.get())?{c.step()?;let v_p_124=c.slot(U);c.assign(v_p_124,elem);'v_loop_123_next: {{
let v_m_125=Cell::new(U);
store(&v_m_125,c.method(c.load("m_compx_x3_config",super::m_compx_x3_config::init,"MODS")?,S("find"),&[c.func(v_callback_126,false,Some(this),&[v_p_124])])?);
if c.truth({let left=B(!c.truth(v_m_125.get()));if !c.truth(left){D((c.int(v_mods_118.get())&c.int(c.get(v_m_125.get(),D(1.0))?))as f64)}else{left}}){return Ok(Null);}
let _={let old=v_mods_118.get();let new=D((c.int(old)|c.int(c.get(v_m_125.get(),D(1.0))?))as f64);store(&v_mods_118,new);new};
}}}}
store(&v_key_119,c.call(c.load("m_compx_x3_config",super::m_compx_x3_config::init,"keyCode")?,U,&[v_last_117.get()])?);
return Ok({if c.truth(B(c.eq(v_key_119.get(),U))){Null}else{c.call(c.load("m_compx_x3_config",super::m_compx_x3_config::init,"x3KeyboardAction")?,U,&[v_mods_118.get(),v_key_119.get()])?}});
}
Ok(U)
}
// callback @ 330
fn v_callback_133(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_n_134=Cell::new(U);
let v_v_135=arg(args,0);store(&v_n_134,c.get(v_v_135,D(0.0))?);
Ok(v_n_134.get())
}
// callback @ 330
fn v_callback_136(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_slot_130=caps[0];
let v_b_137=Cell::new(U);
let v_v_138=arg(args,0);store(&v_b_137,c.get(v_v_138,D(1.0))?);
Ok(D((c.int(c.get(c.val(v_slot_130),D(1.0))?)&c.int(v_b_137.get()))as f64))
}
// callback @ 332
fn v_callback_140(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_slot_130=caps[0];
let v_c_141=Cell::new(U);
let v_v_142=arg(args,0);store(&v_c_141,c.get(v_v_142,D(1.0))?);
Ok(B(c.eq(v_c_141.get(),c.get(c.val(v_slot_130),D(0.0))?)))
}
// x3ActionLabel @ 323
fn v_x3ActionLabel_129(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_slot_130=c.slot(U);
c.assign(v_slot_130,arg(args,0));
{

if c.truth(B(c.eq(c.get(c.val(v_slot_130),D(0.0))?,D(18.0)))){return Ok(c.load("m_compx_x3_config",super::m_compx_x3_config::init,"X3_MACRO_LABEL")?);}
if c.truth(B(c.eq(c.get(c.val(v_slot_130),D(0.0))?,D(17.0)))){{
let v_key_131=Cell::new(U);
store(&v_key_131,c.call(c.load("m_compx_x3_config",super::m_compx_x3_config::init,"keyName")?,U,&[c.get(c.val(v_slot_130),D(2.0))?])?);
if c.truth({let left=B(c.eq(v_key_131.get(),U));if !c.truth(left){B(c.cmp(c.get(c.val(v_slot_130),D(1.0))?,D(15.0))>0.0)}else{left}}){return Ok(Null);}
return Ok(c.method(c.list(&{let mut v_v_132=Vec::new();v_v_132.extend(c.items(c.method(c.method(c.load("m_compx_x3_config",super::m_compx_x3_config::init,"MODS")?,S("filter"),&[c.func(v_callback_136,false,Some(this),&[v_slot_130])])?,S("map"),&[c.func(v_callback_133,false,Some(this),&[])])?)?);v_v_132.push(v_key_131.get());v_v_132}),S("join"),&[S("+")])?);
}}
return Ok({let left='v_opt_139: {c.get({let optional=c.method(c.load("m_compx_x3_config",super::m_compx_x3_config::init,"NAMED_ACTIONS")?,S("find"),&[c.func(v_callback_140,false,Some(this),&[v_slot_130])])?;if optional.nil(){break 'v_opt_139 U;}optional},D(0.0))?};if left.nil(){Null}else{left}});
}
Ok(U)
}
// callback @ 277
fn v_callback_144(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_l_145=Cell::new(U);
let v_v_146=arg(args,0);store(&v_l_145,c.get(v_v_146,D(0.0))?);
Ok(v_l_145.get())
}
