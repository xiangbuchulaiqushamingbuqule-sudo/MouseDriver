// Native Rust port of @openmouse/protocol 0.92.0. AGPL-3.0-or-later. See tools/translate.mjs.
// drivers/keychron/launcher-mouse.js
use crate::*;
pub(super) fn init(c:&Ctx)->R{
let this=U;
c.define("m_drivers_keychron_launcher_mouse","keychronLauncherMouse",c.func(v_keychronLauncherMouse_1,false,None,&[]));
c.define("m_drivers_keychron_launcher_mouse","keychronDecodeSettings",c.func(v_keychronDecodeSettings_5,false,None,&[]));
c.define("m_drivers_keychron_launcher_mouse","keychronActiveStage",c.func(v_keychronActiveStage_12,false,None,&[]));
c.define("m_drivers_keychron_launcher_mouse","keychronActiveGear",c.func(v_keychronActiveGear_15,false,None,&[]));
c.define("m_drivers_keychron_launcher_mouse","keychronEncodeDpi",c.func(v_keychronEncodeDpi_18,false,None,&[]));
c.define("m_drivers_keychron_launcher_mouse","keychronEncodeSensor",c.func(v_keychronEncodeSensor_26,false,None,&[]));
c.define("m_drivers_keychron_launcher_mouse","keychronEncodeAngle",c.func(v_keychronEncodeAngle_29,false,None,&[]));
c.define("m_drivers_keychron_launcher_mouse","keychronEncodeDebounce",c.func(v_keychronEncodeDebounce_32,false,None,&[]));
c.define("m_drivers_keychron_launcher_mouse","keychronDecodeConnectedMouse",c.func(v_keychronDecodeConnectedMouse_35,false,None,&[]));
c.define("m_drivers_keychron_launcher_mouse","keychronLauncherFirmware",c.func(v_keychronLauncherFirmware_41,false,None,&[]));
c.define("m_drivers_keychron_launcher_mouse","buttonActions",c.func(v_buttonActions_49,false,None,&[]));
c.define("m_drivers_keychron_launcher_mouse","keychronButtonOptions",c.func(v_keychronButtonOptions_57,false,None,&[]));
c.define("m_drivers_keychron_launcher_mouse","keychronEncodeButton",c.func(v_keychronEncodeButton_64,false,None,&[]));
c.define("m_drivers_keychron_launcher_mouse","keychronDecodeButton",c.func(v_keychronDecodeButton_71,false,None,&[]));
c.define("m_drivers_keychron_launcher_mouse","keychronButtons",c.func(v_keychronButtons_79,false,None,&[]));
c.define("m_drivers_keychron_launcher_mouse","keychronLiftOff",c.func(v_keychronLiftOff_89,false,None,&[]));
c.define("m_drivers_keychron_launcher_mouse","keychronLiftOffStops",c.func(v_keychronLiftOffStops_121,false,None,&[]));
c.define("m_drivers_keychron_launcher_mouse","keychronLighting",c.func(v_keychronLighting_134,false,None,&[]));
c.define("m_drivers_keychron_launcher_mouse","keychronEncodeLighting",c.func(v_keychronEncodeLighting_157,false,None,&[]));
c.define("m_drivers_keychron_launcher_mouse","nearest",c.func(v_nearest_170,false,None,&[]));
c.define("m_drivers_keychron_launcher_mouse","readU16",c.func(v_readU16_176,false,None,&[]));
c.define("m_drivers_keychron_launcher_mouse","writeU16",c.func(v_writeU16_179,false,None,&[]));
c.define("m_drivers_keychron_launcher_mouse","KEYCHRON_DPI_STAGE_COUNT",D(5.0));
c.define("m_drivers_keychron_launcher_mouse","KEYCHRON_POLLING_RATES",c.list(&[D(125.0),D(500.0),D(1000.0),D(2000.0),D(4000.0),D(8000.0)]));
c.define("m_drivers_keychron_launcher_mouse","KEYCHRON_DEBOUNCE_MAX_MS",D(20.0));
c.define("m_drivers_keychron_launcher_mouse","KEYCHRON_SLEEP_MINUTES",c.list(&[D(1.0),D(3.0),D(5.0),D(10.0),D(15.0),D(30.0),D(60.0),D(120.0),D(240.0)]));
c.define("m_drivers_keychron_launcher_mouse","KEYCHRON_DPI_STEP",D(50.0));
c.define("m_drivers_keychron_launcher_mouse","KEYCHRON_DEFAULT_DPI",c.list(&[D(100.0),D(26000.0)]));
c.define("m_drivers_keychron_launcher_mouse","KEYCHRON_SET",c.obj(&[(S("receiverState"),D(3.0)),
(S("firmware"),D(4.0)),
(S("dpi"),D(64.0)),
(S("polling"),D(65.0)),
(S("sensor"),D(66.0)),
(S("debounce"),D(67.0)),
(S("readButton"),D(98.0)),
(S("writeButton"),D(82.0))]));
c.define("m_drivers_keychron_launcher_mouse","BUTTON_TYPE",c.obj(&[(S("default"),D(0.0)),
(S("mouse"),D(1.0)),
(S("media"),D(3.0)),
(S("macro"),D(4.0)),
(S("dpi"),D(5.0)),
(S("shortcut"),D(8.0)),
(S("disabled"),D(9.0)),
(S("pollingRate"),D(13.0))]));
c.define("m_drivers_keychron_launcher_mouse","SHORTCUT_CODE",c.literal("{\"copy\":459014,\"cut\":459035,\"paste\":459033,\"screenshot\":461334,\"showDesktop\":460807,\"zoomIn\":459054,\"zoomOut\":459053,\"copyMac\":460806,\"cutMac\":460827,\"pasteMac\":460825,\"screenshotMac\":461345,\"launchpad\":827394,\"missionControl\":827138,\"zoomInMac\":460846,\"zoomOutMac\":460845,\"brightnessUp\":814848,\"brightnessDown\":815104}")?);
c.define("m_drivers_keychron_launcher_mouse","MOUSE_CODE",c.obj(&[(S("left"),D(65536.0)),
(S("right"),D(131072.0)),
(S("middle"),D(262144.0)),
(S("back8k"),D(524288.0)),
(S("forward8k"),D(1048576.0)),
(S("doubleClick"),D(8388608.0)),
(S("scrollUp"),D(512.0)),
(S("scrollDown"),D(65024.0)),
(S("scrollLeft"),D(254.0)),
(S("scrollRight"),D(2.0))]));
c.define("m_drivers_keychron_launcher_mouse","BUTTON_NAME",c.literal("{\"left\":\"Left\",\"right\":\"Right\",\"middle\":\"Middle\",\"backward\":\"Back\",\"forward\":\"Forward\",\"leftTilt\":\"Tilt Left\",\"rightTilt\":\"Tilt Right\",\"upScroll\":\"Scroll Up\",\"downScroll\":\"Scroll Down\",\"leftScroll\":\"Scroll Left\",\"rightScroll\":\"Scroll Right\",\"dpiLoop\":\"DPI\",\"pageUp\":\"Page Up\",\"pageDown\":\"Page Down\",\"swichLight\":\"Lighting\"}")?);
c.define("m_drivers_keychron_launcher_mouse","DEFAULT_ACTION",c.obj(&[(S("left"),S("Left Click")),
(S("right"),S("Right Click")),
(S("middle"),S("Middle Click")),
(S("backward"),S("Back")),
(S("forward"),S("Forward")),
(S("upScroll"),S("Scroll Up")),
(S("downScroll"),S("Scroll Down")),
(S("leftScroll"),S("Scroll Left")),
(S("rightScroll"),S("Scroll Right")),
(S("dpiLoop"),S("DPI Loop"))]));
c.define("m_drivers_keychron_launcher_mouse","KEYCHRON_STANDARD_LOD",c.list(&[c.list(&[D(3.0),D(0.7)]),c.list(&[D(1.0),D(1.0)]),c.list(&[D(2.0),D(2.0)])]));
c.define("m_drivers_keychron_launcher_mouse","LIGHT_MODE",c.list(&[c.list(&[D(0.0),S("Off")]),c.list(&[D(1.0),S("Static")]),c.list(&[D(2.0),S("Breathing single")]),c.list(&[D(3.0),S("Spectrum")]),c.list(&[D(4.0),S("Wave")])]));
c.define("m_drivers_keychron_launcher_mouse","LIGHT_BRIGHTNESS",c.list(&[D(25.0),D(50.0),D(75.0),D(100.0)]));
c.define("m_drivers_keychron_launcher_mouse","LIGHT_SPEEDS",c.list(&[D(1.0),D(2.0),D(3.0),D(4.0),D(5.0)]));
Ok(U)
}
// callback @ 29
fn v_callback_3(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_productId_2=caps[0];
let v_mouse_4=Cell::new(U);
store(&v_mouse_4,arg(args,0));
Ok(B(c.eq(c.get(v_mouse_4.get(),S("productId"))?,c.val(v_productId_2))))
}
// keychronLauncherMouse @ 28
fn v_keychronLauncherMouse_1(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_productId_2=c.slot(U);
c.assign(v_productId_2,arg(args,0));
{

return Ok(c.method(c.load("m_keychron_index",super::m_keychron_index::init,"KEYCHRON_LAUNCHER_MICE")?,S("find"),&[c.func(v_callback_3,false,Some(this),&[v_productId_2])])?);
}
Ok(U)
}
// callback @ 37
fn v_callback_9(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_bytes_6=caps[0];
let v___10=Cell::new(U);
let v_stage_11=Cell::new(U);
store(&v___10,arg(args,0));
store(&v_stage_11,arg(args,1));
Ok(c.call(c.load("m_drivers_keychron_launcher_mouse",super::m_drivers_keychron_launcher_mouse::init,"readU16")?,U,&[c.val(v_bytes_6),c.add(D(5.0),D(c.num(v_stage_11.get())*c.num(D(2.0))))])?)
}
// keychronDecodeSettings @ 31
fn v_keychronDecodeSettings_5(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_bytes_6=c.slot(U);
c.assign(v_bytes_6,arg(args,0));
{
let v_flags_7=Cell::new(U);
let v_stageCount_8=Cell::new(U);
store(&v_flags_7,{let left=c.get(c.val(v_bytes_6),D(15.0))?;if left.nil(){D(0.0)}else{left}});
store(&v_stageCount_8,c.method(c.global("Math"),S("min"),&[{let left=c.get(c.val(v_bytes_6),D(16.0))?;if !c.truth(left){c.load("m_drivers_keychron_launcher_mouse",super::m_drivers_keychron_launcher_mouse::init,"KEYCHRON_DPI_STAGE_COUNT")?}else{left}},c.load("m_drivers_keychron_launcher_mouse",super::m_drivers_keychron_launcher_mouse::init,"KEYCHRON_DPI_STAGE_COUNT")?])?);
return Ok(c.obj(&[(S("profile"),{let left=c.get(c.val(v_bytes_6),D(1.0))?;if left.nil(){D(0.0)}else{left}}),
(S("levels"),c.list(&[{let left=c.get(c.val(v_bytes_6),D(2.0))?;if left.nil(){D(0.0)}else{left}},{let left=c.get(c.val(v_bytes_6),D(3.0))?;if left.nil(){D(0.0)}else{left}},{let left=c.get(c.val(v_bytes_6),D(4.0))?;if left.nil(){D(0.0)}else{left}}])),
(S("dpiStages"),c.method(c.global("Array"),S("from"),&[c.obj(&[(S("length"),c.load("m_drivers_keychron_launcher_mouse",super::m_drivers_keychron_launcher_mouse::init,"KEYCHRON_DPI_STAGE_COUNT")?)]),c.func(v_callback_9,false,Some(this),&[v_bytes_6])])?),
(S("stageCount"),v_stageCount_8.get()),
(S("lod"),D((c.int(v_flags_7.get())&c.int(D(3.0)))as f64)),
(S("rippleControl"),B(!c.eq(D((c.int(v_flags_7.get())&c.int(D(4.0)))as f64),D(0.0)))),
(S("angleSnapping"),B(!c.eq(D((c.int(v_flags_7.get())&c.int(D(8.0)))as f64),D(0.0)))),
(S("motionSync"),B(!c.eq(D((c.int(v_flags_7.get())&c.int(D(16.0)))as f64),D(0.0)))),
(S("scrollReversed"),B(!c.eq(D((c.int(v_flags_7.get())&c.int(D(64.0)))as f64),D(0.0)))),
(S("debounceMs"),{let left=c.get(c.val(v_bytes_6),D(17.0))?;if left.nil(){D(0.0)}else{left}})]));
}
Ok(U)
}
// keychronActiveStage @ 48
fn v_keychronActiveStage_12(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_settings_13=Cell::new(U);
let v_workMode_14=Cell::new(U);
store(&v_settings_13,arg(args,0));
store(&v_workMode_14,arg(args,1));
{

return Ok(c.method(c.global("Math"),S("min"),&[D((c.int({let left=c.get(c.get(v_settings_13.get(),S("levels"))?,c.method(c.global("Math"),S("min"),&[v_workMode_14.get(),D(2.0)])?)?;if left.nil(){D(0.0)}else{left}})&c.int(D(15.0)))as f64),D(c.num(c.get(v_settings_13.get(),S("stageCount"))?)-c.num(D(1.0)))])?);
}
Ok(U)
}
// keychronActiveGear @ 52
fn v_keychronActiveGear_15(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_settings_16=Cell::new(U);
let v_workMode_17=Cell::new(U);
store(&v_settings_16,arg(args,0));
store(&v_workMode_17,arg(args,1));
{

return Ok(D((c.int(D((c.int({let left=c.get(c.get(v_settings_16.get(),S("levels"))?,c.method(c.global("Math"),S("min"),&[v_workMode_17.get(),D(2.0)])?)?;if left.nil(){D(0.0)}else{left}})>>(c.int(D(4.0))&31))as f64))&c.int(D(15.0)))as f64));
}
Ok(U)
}
// callback @ 63
fn v_callback_23(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_packet_22=caps[0];
let v_dpi_24=Cell::new(U);
let v_stage_25=Cell::new(U);
store(&v_dpi_24,arg(args,0));
store(&v_stage_25,arg(args,1));
Ok(c.call(c.load("m_drivers_keychron_launcher_mouse",super::m_drivers_keychron_launcher_mouse::init,"writeU16")?,U,&[c.val(v_packet_22),c.add(D(4.0),D(c.num(v_stage_25.get())*c.num(D(2.0)))),v_dpi_24.get()])?)
}
// keychronEncodeDpi @ 59
fn v_keychronEncodeDpi_18(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_activeStage_19=Cell::new(U);
let v_dpiStages_20=Cell::new(U);
let v_stageCount_21=Cell::new(U);
store(&v_activeStage_19,arg(args,0));
store(&v_dpiStages_20,arg(args,1));
store(&v_stageCount_21,arg(args,2));
{
let v_packet_22=c.slot(U);
c.assign(v_packet_22,c.new_(c.global("Uint8Array"),&[D(20.0)])?);
let _={let obj=c.val(v_packet_22);let key=D(0.0);c.set(obj,key,c.get(c.load("m_drivers_keychron_launcher_mouse",super::m_drivers_keychron_launcher_mouse::init,"KEYCHRON_SET")?,S("dpi"))?)?};
let _=c.method(c.val(v_packet_22),S("fill"),&[v_activeStage_19.get(),D(1.0),D(4.0)])?;
let _=c.method(c.method(v_dpiStages_20.get(),S("slice"),&[D(0.0),c.load("m_drivers_keychron_launcher_mouse",super::m_drivers_keychron_launcher_mouse::init,"KEYCHRON_DPI_STAGE_COUNT")?])?,S("forEach"),&[c.func(v_callback_23,false,Some(this),&[v_packet_22])])?;
let _={let obj=c.val(v_packet_22);let key=D(14.0);c.set(obj,key,v_stageCount_21.get())?};
return Ok(c.val(v_packet_22));
}
Ok(U)
}
// keychronEncodeSensor @ 68
fn v_keychronEncodeSensor_26(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_sensor_27=Cell::new(U);
store(&v_sensor_27,arg(args,0));
{
let v_packet_28=Cell::new(U);
store(&v_packet_28,c.new_(c.global("Uint8Array"),&[D(20.0)])?);
let _={let obj=v_packet_28.get();let key=D(0.0);c.set(obj,key,c.get(c.load("m_drivers_keychron_launcher_mouse",super::m_drivers_keychron_launcher_mouse::init,"KEYCHRON_SET")?,S("sensor"))?)?};
let _={let obj=v_packet_28.get();let key=D(1.0);c.set(obj,key,c.get(v_sensor_27.get(),S("lod"))?)?};
let _={let obj=v_packet_28.get();let key=D(2.0);c.set(obj,key,{if c.truth(c.get(v_sensor_27.get(),S("rippleControl"))?){D(1.0)}else{D(2.0)}})?};
let _={let obj=v_packet_28.get();let key=D(3.0);c.set(obj,key,{if c.truth(c.get(v_sensor_27.get(),S("angleSnapping"))?){D(1.0)}else{D(2.0)}})?};
let _={let obj=v_packet_28.get();let key=D(4.0);c.set(obj,key,{if c.truth(c.get(v_sensor_27.get(),S("motionSync"))?){D(1.0)}else{D(2.0)}})?};
let _={let obj=v_packet_28.get();let key=D(6.0);c.set(obj,key,{if c.truth(c.get(v_sensor_27.get(),S("scrollReversed"))?){D(2.0)}else{D(1.0)}})?};
if c.truth(B(!c.eq(c.get(v_sensor_27.get(),S("maxSpeed"))?,U))){let _={let obj=v_packet_28.get();let key=D(8.0);c.set(obj,key,{if c.truth(c.get(v_sensor_27.get(),S("maxSpeed"))?){D(2.0)}else{D(1.0)}})?};}
if c.truth(B(!c.eq(c.get(v_sensor_27.get(),S("lodLevel"))?,U))){let _={let obj=v_packet_28.get();let key=D(11.0);c.set(obj,key,c.get(v_sensor_27.get(),S("lodLevel"))?)?};}
return Ok(v_packet_28.get());
}
Ok(U)
}
// keychronEncodeAngle @ 83
fn v_keychronEncodeAngle_29(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_degrees_30=Cell::new(U);
store(&v_degrees_30,arg(args,0));
{
let v_packet_31=Cell::new(U);
store(&v_packet_31,c.new_(c.global("Uint8Array"),&[D(20.0)])?);
let _={let obj=v_packet_31.get();let key=D(0.0);c.set(obj,key,c.get(c.load("m_drivers_keychron_launcher_mouse",super::m_drivers_keychron_launcher_mouse::init,"KEYCHRON_SET")?,S("sensor"))?)?};
let _={let obj=v_packet_31.get();let key=D(9.0);c.set(obj,key,D(2.0))?};
let _={let obj=v_packet_31.get();let key=D(10.0);c.set(obj,key,D((c.int(v_degrees_30.get())&c.int(D(255.0)))as f64))?};
return Ok(v_packet_31.get());
}
Ok(U)
}
// keychronEncodeDebounce @ 90
fn v_keychronEncodeDebounce_32(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_debounceMs_33=Cell::new(U);
store(&v_debounceMs_33,arg(args,0));
{
let v_packet_34=Cell::new(U);
store(&v_packet_34,c.new_(c.global("Uint8Array"),&[D(20.0)])?);
let _={let obj=v_packet_34.get();let key=D(0.0);c.set(obj,key,c.get(c.load("m_drivers_keychron_launcher_mouse",super::m_drivers_keychron_launcher_mouse::init,"KEYCHRON_SET")?,S("debounce"))?)?};
let _={let obj=v_packet_34.get();let key=D(1.0);c.set(obj,key,v_debounceMs_33.get())?};
return Ok(v_packet_34.get());
}
Ok(U)
}
// keychronDecodeConnectedMouse @ 97
fn v_keychronDecodeConnectedMouse_35(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_bytes_36=Cell::new(U);
store(&v_bytes_36,arg(args,0));
{
let v_count_37=Cell::new(U);
store(&v_count_37,c.method(c.global("Math"),S("min"),&[{let left=c.get(v_bytes_36.get(),D(1.0))?;if left.nil(){D(0.0)}else{left}},c.method(c.global("Math"),S("floor"),&[D(c.num(D(c.num(c.get(v_bytes_36.get(),S("length"))?)-c.num(D(2.0))))/c.num(D(5.0)))])?])?);
{let v_entry_39=Cell::new(U);store(&v_entry_39,D(0.0));'v_loop_38: while c.truth(B(c.cmp(v_entry_39.get(),v_count_37.get())<0.0)){c.step()?;'v_loop_38_next: {{
let v_offset_40=Cell::new(U);
store(&v_offset_40,c.add(D(2.0),D(c.num(v_entry_39.get())*c.num(D(5.0)))));
if c.truth(B(c.eq(c.get(v_bytes_36.get(),c.add(v_offset_40.get(),D(4.0)))?,D(1.0)))){return Ok(c.call(c.load("m_drivers_keychron_launcher_mouse",super::m_drivers_keychron_launcher_mouse::init,"readU16")?,U,&[v_bytes_36.get(),c.add(v_offset_40.get(),D(2.0))])?);}
}}let _={let old=v_entry_39.get();let new=c.add(old,D(1.0));store(&v_entry_39,new);new};}}
return Ok(Null);
}
Ok(U)
}
// callback @ 111
fn v_callback_45(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_byte_46=Cell::new(U);
store(&v_byte_46,arg(args,0));
Ok(c.method(c.global("String"),S("fromCharCode"),&[v_byte_46.get()])?)
}
// callback @ 110
fn v_callback_47(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_byte_48=Cell::new(U);
store(&v_byte_48,arg(args,0));
Ok({let left=B(c.cmp(v_byte_48.get(),D(32.0))>=0.0);if c.truth(left){B(c.cmp(v_byte_48.get(),D(127.0))<0.0)}else{left}})
}
// keychronLauncherFirmware @ 107
fn v_keychronLauncherFirmware_41(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_bytes_42=Cell::new(U);
store(&v_bytes_42,arg(args,0));
{
let v_length_43=Cell::new(U);
let v_text_44=Cell::new(U);
store(&v_length_43,c.method(c.global("Math"),S("min"),&[{let left=c.get(v_bytes_42.get(),D(1.0))?;if left.nil(){D(0.0)}else{left}},D(c.num(c.get(v_bytes_42.get(),S("length"))?)-c.num(D(2.0)))])?);
store(&v_text_44,c.method(c.method(c.method(c.method(c.method(c.global("Array"),S("from"),&[c.method(v_bytes_42.get(),S("slice"),&[D(2.0),c.add(D(2.0),v_length_43.get())])?])?,S("filter"),&[c.func(v_callback_47,false,Some(this),&[])])?,S("map"),&[c.func(v_callback_45,false,Some(this),&[])])?,S("join"),&[S("")])?,S("trim"),&[])?);
if c.truth(B(!c.truth(v_text_44.get()))){return Ok(Null);}
return Ok({if c.truth(c.method(v_text_44.get(),S("startsWith"),&[S("v")])?){v_text_44.get()}else{c.concat(&[S("v"),v_text_44.get(),S("")])}});
}
Ok(U)
}
// buttonActions @ 167
fn v_buttonActions_49(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_protocol_50=Cell::new(U);
let v_pollingKeys_51=Cell::new(U);
store(&v_protocol_50,arg(args,0));
let v_v_52=arg(args,1);store(&v_pollingKeys_51,if v_v_52.undef(){B(true)}else{v_v_52});
{
let v_back_53=Cell::new(U);
let v_forward_54=Cell::new(U);
let v_v_55={if c.truth(B(c.eq(v_protocol_50.get(),S("8k")))){c.list(&[c.get(c.load("m_drivers_keychron_launcher_mouse",super::m_drivers_keychron_launcher_mouse::init,"MOUSE_CODE")?,S("back8k"))?,c.get(c.load("m_drivers_keychron_launcher_mouse",super::m_drivers_keychron_launcher_mouse::init,"MOUSE_CODE")?,S("forward8k"))?])}else{c.list(&[c.get(c.load("m_drivers_keychron_launcher_mouse",super::m_drivers_keychron_launcher_mouse::init,"MOUSE_CODE")?,S("forward8k"))?,c.get(c.load("m_drivers_keychron_launcher_mouse",super::m_drivers_keychron_launcher_mouse::init,"MOUSE_CODE")?,S("back8k"))?])}};store(&v_back_53,c.get(v_v_55,D(0.0))?);store(&v_forward_54,c.get(v_v_55,D(1.0))?);
return Ok(c.list(&{let mut v_v_56=Vec::new();v_v_56.push(c.obj(&[(S("label"),S("Left Click")),
(S("type"),c.get(c.load("m_drivers_keychron_launcher_mouse",super::m_drivers_keychron_launcher_mouse::init,"BUTTON_TYPE")?,S("mouse"))?),
(S("value"),c.get(c.load("m_drivers_keychron_launcher_mouse",super::m_drivers_keychron_launcher_mouse::init,"MOUSE_CODE")?,S("left"))?)]));v_v_56.push(c.obj(&[(S("label"),S("Right Click")),
(S("type"),c.get(c.load("m_drivers_keychron_launcher_mouse",super::m_drivers_keychron_launcher_mouse::init,"BUTTON_TYPE")?,S("mouse"))?),
(S("value"),c.get(c.load("m_drivers_keychron_launcher_mouse",super::m_drivers_keychron_launcher_mouse::init,"MOUSE_CODE")?,S("right"))?)]));v_v_56.push(c.obj(&[(S("label"),S("Middle Click")),
(S("type"),c.get(c.load("m_drivers_keychron_launcher_mouse",super::m_drivers_keychron_launcher_mouse::init,"BUTTON_TYPE")?,S("mouse"))?),
(S("value"),c.get(c.load("m_drivers_keychron_launcher_mouse",super::m_drivers_keychron_launcher_mouse::init,"MOUSE_CODE")?,S("middle"))?)]));v_v_56.push(c.obj(&[(S("label"),S("Back")),
(S("type"),c.get(c.load("m_drivers_keychron_launcher_mouse",super::m_drivers_keychron_launcher_mouse::init,"BUTTON_TYPE")?,S("mouse"))?),
(S("value"),v_back_53.get())]));v_v_56.push(c.obj(&[(S("label"),S("Forward")),
(S("type"),c.get(c.load("m_drivers_keychron_launcher_mouse",super::m_drivers_keychron_launcher_mouse::init,"BUTTON_TYPE")?,S("mouse"))?),
(S("value"),v_forward_54.get())]));v_v_56.push(c.obj(&[(S("label"),S("Double Click")),
(S("type"),c.get(c.load("m_drivers_keychron_launcher_mouse",super::m_drivers_keychron_launcher_mouse::init,"BUTTON_TYPE")?,S("mouse"))?),
(S("value"),c.get(c.load("m_drivers_keychron_launcher_mouse",super::m_drivers_keychron_launcher_mouse::init,"MOUSE_CODE")?,S("doubleClick"))?)]));v_v_56.push(c.obj(&[(S("label"),S("Scroll Up")),
(S("type"),c.get(c.load("m_drivers_keychron_launcher_mouse",super::m_drivers_keychron_launcher_mouse::init,"BUTTON_TYPE")?,S("mouse"))?),
(S("value"),c.get(c.load("m_drivers_keychron_launcher_mouse",super::m_drivers_keychron_launcher_mouse::init,"MOUSE_CODE")?,S("scrollUp"))?)]));v_v_56.push(c.obj(&[(S("label"),S("Scroll Down")),
(S("type"),c.get(c.load("m_drivers_keychron_launcher_mouse",super::m_drivers_keychron_launcher_mouse::init,"BUTTON_TYPE")?,S("mouse"))?),
(S("value"),c.get(c.load("m_drivers_keychron_launcher_mouse",super::m_drivers_keychron_launcher_mouse::init,"MOUSE_CODE")?,S("scrollDown"))?)]));v_v_56.push(c.obj(&[(S("label"),S("Scroll Left")),
(S("type"),c.get(c.load("m_drivers_keychron_launcher_mouse",super::m_drivers_keychron_launcher_mouse::init,"BUTTON_TYPE")?,S("mouse"))?),
(S("value"),c.get(c.load("m_drivers_keychron_launcher_mouse",super::m_drivers_keychron_launcher_mouse::init,"MOUSE_CODE")?,S("scrollLeft"))?)]));v_v_56.push(c.obj(&[(S("label"),S("Scroll Right")),
(S("type"),c.get(c.load("m_drivers_keychron_launcher_mouse",super::m_drivers_keychron_launcher_mouse::init,"BUTTON_TYPE")?,S("mouse"))?),
(S("value"),c.get(c.load("m_drivers_keychron_launcher_mouse",super::m_drivers_keychron_launcher_mouse::init,"MOUSE_CODE")?,S("scrollRight"))?)]));v_v_56.push(c.obj(&[(S("label"),S("DPI Loop")),
(S("type"),c.get(c.load("m_drivers_keychron_launcher_mouse",super::m_drivers_keychron_launcher_mouse::init,"BUTTON_TYPE")?,S("dpi"))?),
(S("value"),D(1.0))]));v_v_56.push(c.obj(&[(S("label"),S("DPI +")),
(S("type"),c.get(c.load("m_drivers_keychron_launcher_mouse",super::m_drivers_keychron_launcher_mouse::init,"BUTTON_TYPE")?,S("dpi"))?),
(S("value"),D(2.0))]));v_v_56.push(c.obj(&[(S("label"),S("DPI -")),
(S("type"),c.get(c.load("m_drivers_keychron_launcher_mouse",super::m_drivers_keychron_launcher_mouse::init,"BUTTON_TYPE")?,S("dpi"))?),
(S("value"),D(3.0))]));v_v_56.extend(c.items({if c.truth(v_pollingKeys_51.get()){c.list(&[c.obj(&[(S("label"),S("Polling Loop")),
(S("type"),c.get(c.load("m_drivers_keychron_launcher_mouse",super::m_drivers_keychron_launcher_mouse::init,"BUTTON_TYPE")?,S("pollingRate"))?),
(S("value"),D(1.0))]),c.obj(&[(S("label"),S("Polling +")),
(S("type"),c.get(c.load("m_drivers_keychron_launcher_mouse",super::m_drivers_keychron_launcher_mouse::init,"BUTTON_TYPE")?,S("pollingRate"))?),
(S("value"),D(2.0))]),c.obj(&[(S("label"),S("Polling -")),
(S("type"),c.get(c.load("m_drivers_keychron_launcher_mouse",super::m_drivers_keychron_launcher_mouse::init,"BUTTON_TYPE")?,S("pollingRate"))?),
(S("value"),D(3.0))])])}else{c.list(&[])}})?);v_v_56.push(c.obj(&[(S("label"),S("Volume Up")),
(S("type"),c.get(c.load("m_drivers_keychron_launcher_mouse",super::m_drivers_keychron_launcher_mouse::init,"BUTTON_TYPE")?,S("media"))?),
(S("value"),D(233.0))]));v_v_56.push(c.obj(&[(S("label"),S("Volume Down")),
(S("type"),c.get(c.load("m_drivers_keychron_launcher_mouse",super::m_drivers_keychron_launcher_mouse::init,"BUTTON_TYPE")?,S("media"))?),
(S("value"),D(234.0))]));v_v_56.push(c.obj(&[(S("label"),S("Mute")),
(S("type"),c.get(c.load("m_drivers_keychron_launcher_mouse",super::m_drivers_keychron_launcher_mouse::init,"BUTTON_TYPE")?,S("media"))?),
(S("value"),D(226.0))]));v_v_56.push(c.obj(&[(S("label"),S("Play/Pause")),
(S("type"),c.get(c.load("m_drivers_keychron_launcher_mouse",super::m_drivers_keychron_launcher_mouse::init,"BUTTON_TYPE")?,S("media"))?),
(S("value"),D(205.0))]));v_v_56.push(c.obj(&[(S("label"),S("Next Track")),
(S("type"),c.get(c.load("m_drivers_keychron_launcher_mouse",super::m_drivers_keychron_launcher_mouse::init,"BUTTON_TYPE")?,S("media"))?),
(S("value"),D(181.0))]));v_v_56.push(c.obj(&[(S("label"),S("Previous Track")),
(S("type"),c.get(c.load("m_drivers_keychron_launcher_mouse",super::m_drivers_keychron_launcher_mouse::init,"BUTTON_TYPE")?,S("media"))?),
(S("value"),D(182.0))]));v_v_56.push(c.obj(&[(S("label"),S("Copy (Ctrl+C)")),
(S("type"),c.get(c.load("m_drivers_keychron_launcher_mouse",super::m_drivers_keychron_launcher_mouse::init,"BUTTON_TYPE")?,S("shortcut"))?),
(S("value"),c.get(c.load("m_drivers_keychron_launcher_mouse",super::m_drivers_keychron_launcher_mouse::init,"SHORTCUT_CODE")?,S("copy"))?)]));v_v_56.push(c.obj(&[(S("label"),S("Cut (Ctrl+X)")),
(S("type"),c.get(c.load("m_drivers_keychron_launcher_mouse",super::m_drivers_keychron_launcher_mouse::init,"BUTTON_TYPE")?,S("shortcut"))?),
(S("value"),c.get(c.load("m_drivers_keychron_launcher_mouse",super::m_drivers_keychron_launcher_mouse::init,"SHORTCUT_CODE")?,S("cut"))?)]));v_v_56.push(c.obj(&[(S("label"),S("Paste (Ctrl+V)")),
(S("type"),c.get(c.load("m_drivers_keychron_launcher_mouse",super::m_drivers_keychron_launcher_mouse::init,"BUTTON_TYPE")?,S("shortcut"))?),
(S("value"),c.get(c.load("m_drivers_keychron_launcher_mouse",super::m_drivers_keychron_launcher_mouse::init,"SHORTCUT_CODE")?,S("paste"))?)]));v_v_56.push(c.obj(&[(S("label"),S("Screenshot (Win+Shift+S)")),
(S("type"),c.get(c.load("m_drivers_keychron_launcher_mouse",super::m_drivers_keychron_launcher_mouse::init,"BUTTON_TYPE")?,S("shortcut"))?),
(S("value"),c.get(c.load("m_drivers_keychron_launcher_mouse",super::m_drivers_keychron_launcher_mouse::init,"SHORTCUT_CODE")?,S("screenshot"))?)]));v_v_56.push(c.obj(&[(S("label"),S("Show Desktop (Win+D)")),
(S("type"),c.get(c.load("m_drivers_keychron_launcher_mouse",super::m_drivers_keychron_launcher_mouse::init,"BUTTON_TYPE")?,S("shortcut"))?),
(S("value"),c.get(c.load("m_drivers_keychron_launcher_mouse",super::m_drivers_keychron_launcher_mouse::init,"SHORTCUT_CODE")?,S("showDesktop"))?)]));v_v_56.push(c.obj(&[(S("label"),S("Zoom In (Ctrl+=)")),
(S("type"),c.get(c.load("m_drivers_keychron_launcher_mouse",super::m_drivers_keychron_launcher_mouse::init,"BUTTON_TYPE")?,S("shortcut"))?),
(S("value"),c.get(c.load("m_drivers_keychron_launcher_mouse",super::m_drivers_keychron_launcher_mouse::init,"SHORTCUT_CODE")?,S("zoomIn"))?)]));v_v_56.push(c.obj(&[(S("label"),S("Zoom Out (Ctrl+-)")),
(S("type"),c.get(c.load("m_drivers_keychron_launcher_mouse",super::m_drivers_keychron_launcher_mouse::init,"BUTTON_TYPE")?,S("shortcut"))?),
(S("value"),c.get(c.load("m_drivers_keychron_launcher_mouse",super::m_drivers_keychron_launcher_mouse::init,"SHORTCUT_CODE")?,S("zoomOut"))?)]));v_v_56.push(c.obj(&[(S("label"),S("Copy (Cmd+C)")),
(S("type"),c.get(c.load("m_drivers_keychron_launcher_mouse",super::m_drivers_keychron_launcher_mouse::init,"BUTTON_TYPE")?,S("shortcut"))?),
(S("value"),c.get(c.load("m_drivers_keychron_launcher_mouse",super::m_drivers_keychron_launcher_mouse::init,"SHORTCUT_CODE")?,S("copyMac"))?)]));v_v_56.push(c.obj(&[(S("label"),S("Cut (Cmd+X)")),
(S("type"),c.get(c.load("m_drivers_keychron_launcher_mouse",super::m_drivers_keychron_launcher_mouse::init,"BUTTON_TYPE")?,S("shortcut"))?),
(S("value"),c.get(c.load("m_drivers_keychron_launcher_mouse",super::m_drivers_keychron_launcher_mouse::init,"SHORTCUT_CODE")?,S("cutMac"))?)]));v_v_56.push(c.obj(&[(S("label"),S("Paste (Cmd+V)")),
(S("type"),c.get(c.load("m_drivers_keychron_launcher_mouse",super::m_drivers_keychron_launcher_mouse::init,"BUTTON_TYPE")?,S("shortcut"))?),
(S("value"),c.get(c.load("m_drivers_keychron_launcher_mouse",super::m_drivers_keychron_launcher_mouse::init,"SHORTCUT_CODE")?,S("pasteMac"))?)]));v_v_56.push(c.obj(&[(S("label"),S("Screenshot (Cmd+Shift+4)")),
(S("type"),c.get(c.load("m_drivers_keychron_launcher_mouse",super::m_drivers_keychron_launcher_mouse::init,"BUTTON_TYPE")?,S("shortcut"))?),
(S("value"),c.get(c.load("m_drivers_keychron_launcher_mouse",super::m_drivers_keychron_launcher_mouse::init,"SHORTCUT_CODE")?,S("screenshotMac"))?)]));v_v_56.push(c.obj(&[(S("label"),S("Launchpad")),
(S("type"),c.get(c.load("m_drivers_keychron_launcher_mouse",super::m_drivers_keychron_launcher_mouse::init,"BUTTON_TYPE")?,S("shortcut"))?),
(S("value"),c.get(c.load("m_drivers_keychron_launcher_mouse",super::m_drivers_keychron_launcher_mouse::init,"SHORTCUT_CODE")?,S("launchpad"))?)]));v_v_56.push(c.obj(&[(S("label"),S("Mission Control")),
(S("type"),c.get(c.load("m_drivers_keychron_launcher_mouse",super::m_drivers_keychron_launcher_mouse::init,"BUTTON_TYPE")?,S("shortcut"))?),
(S("value"),c.get(c.load("m_drivers_keychron_launcher_mouse",super::m_drivers_keychron_launcher_mouse::init,"SHORTCUT_CODE")?,S("missionControl"))?)]));v_v_56.push(c.obj(&[(S("label"),S("Zoom In (Cmd+=)")),
(S("type"),c.get(c.load("m_drivers_keychron_launcher_mouse",super::m_drivers_keychron_launcher_mouse::init,"BUTTON_TYPE")?,S("shortcut"))?),
(S("value"),c.get(c.load("m_drivers_keychron_launcher_mouse",super::m_drivers_keychron_launcher_mouse::init,"SHORTCUT_CODE")?,S("zoomInMac"))?)]));v_v_56.push(c.obj(&[(S("label"),S("Zoom Out (Cmd+-)")),
(S("type"),c.get(c.load("m_drivers_keychron_launcher_mouse",super::m_drivers_keychron_launcher_mouse::init,"BUTTON_TYPE")?,S("shortcut"))?),
(S("value"),c.get(c.load("m_drivers_keychron_launcher_mouse",super::m_drivers_keychron_launcher_mouse::init,"SHORTCUT_CODE")?,S("zoomOutMac"))?)]));v_v_56.push(c.obj(&[(S("label"),S("Brightness Up")),
(S("type"),c.get(c.load("m_drivers_keychron_launcher_mouse",super::m_drivers_keychron_launcher_mouse::init,"BUTTON_TYPE")?,S("shortcut"))?),
(S("value"),c.get(c.load("m_drivers_keychron_launcher_mouse",super::m_drivers_keychron_launcher_mouse::init,"SHORTCUT_CODE")?,S("brightnessUp"))?)]));v_v_56.push(c.obj(&[(S("label"),S("Brightness Down")),
(S("type"),c.get(c.load("m_drivers_keychron_launcher_mouse",super::m_drivers_keychron_launcher_mouse::init,"BUTTON_TYPE")?,S("shortcut"))?),
(S("value"),c.get(c.load("m_drivers_keychron_launcher_mouse",super::m_drivers_keychron_launcher_mouse::init,"SHORTCUT_CODE")?,S("brightnessDown"))?)]));v_v_56.push(c.obj(&[(S("label"),S("Disabled")),
(S("type"),c.get(c.load("m_drivers_keychron_launcher_mouse",super::m_drivers_keychron_launcher_mouse::init,"BUTTON_TYPE")?,S("disabled"))?),
(S("value"),D(0.0))]));v_v_56.push(c.obj(&[(S("label"),S("Default")),
(S("type"),c.get(c.load("m_drivers_keychron_launcher_mouse",super::m_drivers_keychron_launcher_mouse::init,"BUTTON_TYPE")?,S("default"))?),
(S("value"),D(0.0))]));v_v_56}));
}
Ok(U)
}
// callback @ 220
fn v_callback_61(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_label_62=Cell::new(U);
let v_v_63=arg(args,0);store(&v_label_62,c.get(v_v_63,S("label"))?);
Ok(v_label_62.get())
}
// keychronButtonOptions @ 219
fn v_keychronButtonOptions_57(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_protocol_58=Cell::new(U);
let v_pollingKeys_59=Cell::new(U);
store(&v_protocol_58,arg(args,0));
let v_v_60=arg(args,1);store(&v_pollingKeys_59,if v_v_60.undef(){B(false)}else{v_v_60});
{

return Ok(c.method(c.call(c.load("m_drivers_keychron_launcher_mouse",super::m_drivers_keychron_launcher_mouse::init,"buttonActions")?,U,&[v_protocol_58.get(),v_pollingKeys_59.get()])?,S("map"),&[c.func(v_callback_61,false,Some(this),&[])])?);
}
Ok(U)
}
// callback @ 228
fn v_callback_68(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_label_65=caps[0];
let v_entry_69=Cell::new(U);
store(&v_entry_69,arg(args,0));
Ok(B(c.eq(c.get(v_entry_69.get(),S("label"))?,c.val(v_label_65))))
}
// keychronEncodeButton @ 227
fn v_keychronEncodeButton_64(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_label_65=c.slot(U);
let v_protocol_66=Cell::new(U);
c.assign(v_label_65,arg(args,0));
store(&v_protocol_66,arg(args,1));
{
let v_action_67=Cell::new(U);
store(&v_action_67,c.method(c.call(c.load("m_drivers_keychron_launcher_mouse",super::m_drivers_keychron_launcher_mouse::init,"buttonActions")?,U,&[v_protocol_66.get()])?,S("find"),&[c.func(v_callback_68,false,Some(this),&[v_label_65])])?);
if c.truth(B(!c.truth(v_action_67.get()))){return Ok(Null);}
'v_switch_70:{let disc=c.get(v_action_67.get(),S("type"))?;let start=if c.eq(disc,c.get(c.load("m_drivers_keychron_launcher_mouse",super::m_drivers_keychron_launcher_mouse::init,"BUTTON_TYPE")?,S("mouse"))?){0}else if c.eq(disc,c.get(c.load("m_drivers_keychron_launcher_mouse",super::m_drivers_keychron_launcher_mouse::init,"BUTTON_TYPE")?,S("shortcut"))?){1}else if c.eq(disc,c.get(c.load("m_drivers_keychron_launcher_mouse",super::m_drivers_keychron_launcher_mouse::init,"BUTTON_TYPE")?,S("media"))?){2}else if c.eq(disc,c.get(c.load("m_drivers_keychron_launcher_mouse",super::m_drivers_keychron_launcher_mouse::init,"BUTTON_TYPE")?,S("dpi"))?){3}else if c.eq(disc,c.get(c.load("m_drivers_keychron_launcher_mouse",super::m_drivers_keychron_launcher_mouse::init,"BUTTON_TYPE")?,S("pollingRate"))?){4}else {5};if start<=0 {}
if start<=1 {return Ok(c.list(&[c.get(v_action_67.get(),S("type"))?,D((c.int(D((c.int(c.get(v_action_67.get(),S("value"))?)>>(c.int(D(16.0))&31))as f64))&c.int(D(255.0)))as f64),D((c.int(D((c.int(c.get(v_action_67.get(),S("value"))?)>>(c.int(D(8.0))&31))as f64))&c.int(D(255.0)))as f64),D((c.int(c.get(v_action_67.get(),S("value"))?)&c.int(D(255.0)))as f64)]));}
if start<=2 {return Ok(c.list(&[c.get(v_action_67.get(),S("type"))?,D((c.int(c.get(v_action_67.get(),S("value"))?)&c.int(D(255.0)))as f64),D((c.int(D((c.int(c.get(v_action_67.get(),S("value"))?)>>(c.int(D(8.0))&31))as f64))&c.int(D(255.0)))as f64)]));}
if start<=3 {}
if start<=4 {return Ok(c.list(&[c.get(v_action_67.get(),S("type"))?,c.get(v_action_67.get(),S("value"))?]));}
if start<=5 {return Ok(c.list(&[c.get(v_action_67.get(),S("type"))?]));}}
}
Ok(U)
}
// callback @ 260
fn v_callback_77(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_type_74=caps[0];
let v_value_75=caps[1];
let v_action_78=Cell::new(U);
store(&v_action_78,arg(args,0));
Ok({let left=B(c.eq(c.get(v_action_78.get(),S("type"))?,c.val(v_type_74)));if c.truth(left){B(c.eq(c.get(v_action_78.get(),S("value"))?,c.val(v_value_75)))}else{left}})
}
// keychronDecodeButton @ 249
fn v_keychronDecodeButton_71(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_bytes_72=Cell::new(U);
let v_protocol_73=Cell::new(U);
store(&v_bytes_72,arg(args,0));
store(&v_protocol_73,arg(args,1));
{
let v_type_74=c.slot(U);
let v_value_75=c.slot(U);
c.assign(v_type_74,{let left=c.get(v_bytes_72.get(),D(3.0))?;if left.nil(){D(0.0)}else{left}});
if c.truth(B(c.eq(c.val(v_type_74),c.get(c.load("m_drivers_keychron_launcher_mouse",super::m_drivers_keychron_launcher_mouse::init,"BUTTON_TYPE")?,S("default"))?))){return Ok(Null);}
if c.truth(B(c.eq(c.val(v_type_74),c.get(c.load("m_drivers_keychron_launcher_mouse",super::m_drivers_keychron_launcher_mouse::init,"BUTTON_TYPE")?,S("macro"))?))){return Ok(S("Macro"));}
c.assign(v_value_75,{if c.truth({let left=B(c.eq(c.val(v_type_74),c.get(c.load("m_drivers_keychron_launcher_mouse",super::m_drivers_keychron_launcher_mouse::init,"BUTTON_TYPE")?,S("mouse"))?));if !c.truth(left){B(c.eq(c.val(v_type_74),c.get(c.load("m_drivers_keychron_launcher_mouse",super::m_drivers_keychron_launcher_mouse::init,"BUTTON_TYPE")?,S("shortcut"))?))}else{left}}){D((c.int(D((c.int(D((c.int({let left=c.get(v_bytes_72.get(),D(4.0))?;if left.nil(){D(0.0)}else{left}})<<(c.int(D(16.0))&31))as f64))|c.int(D((c.int({let left=c.get(v_bytes_72.get(),D(5.0))?;if left.nil(){D(0.0)}else{left}})<<(c.int(D(8.0))&31))as f64)))as f64))|c.int({let left=c.get(v_bytes_72.get(),D(6.0))?;if left.nil(){D(0.0)}else{left}}))as f64)}else{{if c.truth(B(c.eq(c.val(v_type_74),c.get(c.load("m_drivers_keychron_launcher_mouse",super::m_drivers_keychron_launcher_mouse::init,"BUTTON_TYPE")?,S("media"))?))){D((c.int({let left=c.get(v_bytes_72.get(),D(4.0))?;if left.nil(){D(0.0)}else{left}})|c.int(D((c.int({let left=c.get(v_bytes_72.get(),D(5.0))?;if left.nil(){D(0.0)}else{left}})<<(c.int(D(8.0))&31))as f64)))as f64)}else{{if c.truth({let left=B(c.eq(c.val(v_type_74),c.get(c.load("m_drivers_keychron_launcher_mouse",super::m_drivers_keychron_launcher_mouse::init,"BUTTON_TYPE")?,S("dpi"))?));if !c.truth(left){B(c.eq(c.val(v_type_74),c.get(c.load("m_drivers_keychron_launcher_mouse",super::m_drivers_keychron_launcher_mouse::init,"BUTTON_TYPE")?,S("pollingRate"))?))}else{left}}){{let left=c.get(v_bytes_72.get(),D(4.0))?;if left.nil(){D(0.0)}else{left}}}else{D(0.0)}}}}}});
return Ok({let left='v_opt_76: {c.get({let optional=c.method(c.call(c.load("m_drivers_keychron_launcher_mouse",super::m_drivers_keychron_launcher_mouse::init,"buttonActions")?,U,&[v_protocol_73.get()])?,S("find"),&[c.func(v_callback_77,false,Some(this),&[v_type_74,v_value_75])])?;if optional.nil(){break 'v_opt_76 U;}optional},S("label"))?};if left.nil(){S("Custom")}else{left}});
}
Ok(U)
}
// callback @ 295
fn v_callback_82(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_seen_81=caps[0];
let v_index_83=Cell::new(U);
let v_id_84=Cell::new(U);
let v_v_85=arg(args,0);store(&v_index_83,c.get(v_v_85,D(0.0))?);store(&v_id_84,c.get(v_v_85,D(1.0))?);
{
let v_base_86=Cell::new(U);
let v_count_87=Cell::new(U);
store(&v_base_86,c.get(c.load("m_drivers_keychron_launcher_mouse",super::m_drivers_keychron_launcher_mouse::init,"BUTTON_NAME")?,v_id_84.get())?);
store(&v_count_87,c.add({let left=c.method(c.val(v_seen_81),S("get"),&[v_base_86.get()])?;if left.nil(){D(0.0)}else{left}},D(1.0)));
let _=c.method(c.val(v_seen_81),S("set"),&[v_base_86.get(),v_count_87.get()])?;
return Ok(c.obj(&[(S("name"),{if c.truth(B(c.cmp(v_count_87.get(),D(1.0))>0.0)){c.concat(&[S(""),v_base_86.get(),S(" "),v_count_87.get(),S("")])}else{v_base_86.get()}}),
(S("index"),v_index_83.get()),
(S("defaultAction"),{let left=c.get(c.load("m_drivers_keychron_launcher_mouse",super::m_drivers_keychron_launcher_mouse::init,"DEFAULT_ACTION")?,v_id_84.get())?;if left.nil(){S("Default")}else{left}})]));
}
Ok(U)
}
// keychronButtons @ 293
fn v_keychronButtons_79(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_model_80=Cell::new(U);
store(&v_model_80,arg(args,0));
{
let v_seen_81=c.slot(U);
c.assign(v_seen_81,c.new_(c.global("Map"),&[])?);
return Ok(c.method({let left='v_opt_88: {c.get({let optional=v_model_80.get();if optional.nil(){break 'v_opt_88 U;}optional},S("buttons"))?};if left.nil(){c.list(&[])}else{left}},S("map"),&[c.func(v_callback_82,false,Some(this),&[v_seen_81])])?);
}
Ok(U)
}
// callback @ 310
fn v_callback_95(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_a_96=Cell::new(U);
let v_b_97=Cell::new(U);
store(&v_a_96,arg(args,0));
store(&v_b_97,arg(args,1));
Ok(D(c.num(c.get(v_a_96.get(),D(1.0))?)-c.num(c.get(v_b_97.get(),D(1.0))?)))
}
// callback @ 314
fn v_callback_103(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_a_104=Cell::new(U);
let v_b_105=Cell::new(U);
store(&v_a_104,arg(args,0));
store(&v_b_105,arg(args,1));
Ok(D(c.num(c.get(v_a_104.get(),D(0.0))?)-c.num(c.get(v_b_105.get(),D(0.0))?)))
}
// callback @ 317
fn v_callback_107(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_current_91=caps[0];
let v_code_108=Cell::new(U);
let v_v_109=arg(args,0);store(&v_code_108,c.get(v_v_109,D(0.0))?);
Ok(B(c.eq(v_code_108.get(),c.val(v_current_91))))
}
// callback @ 331
fn v_callback_111(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_current_91=caps[0];
let v_code_112=Cell::new(U);
let v_v_113=arg(args,0);store(&v_code_112,c.get(v_v_113,D(1.0))?);
Ok(B(c.eq(v_code_112.get(),c.val(v_current_91))))
}
// callback @ 334
fn v_callback_114(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_name_115=Cell::new(U);
let v_v_116=arg(args,0);store(&v_name_115,c.get(v_v_116,D(0.0))?);
Ok(v_name_115.get())
}
// callback @ 335
fn v_callback_117(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_name_118=Cell::new(U);
let v_mm_119=Cell::new(U);
let v_v_120=arg(args,0);store(&v_name_118,c.get(v_v_120,D(0.0))?);store(&v_mm_119,c.get(v_v_120,D(2.0))?);
Ok(c.concat(&[S(""),v_name_118.get(),S(" is "),v_mm_119.get(),S(" mm")]))
}
// keychronLiftOff @ 309
fn v_keychronLiftOff_89(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_choices_90=Cell::new(U);
let v_current_91=c.slot(U);
store(&v_choices_90,arg(args,0));
c.assign(v_current_91,arg(args,1));
{
let v_sorted_92=Cell::new(U);
let v_stops_93=Cell::new(U);
let v_level_94=Cell::new(U);
store(&v_sorted_92,c.method(c.list(&{let mut v_v_98=Vec::new();v_v_98.extend(c.items(v_choices_90.get())?);v_v_98}),S("sort"),&[c.func(v_callback_95,false,Some(this),&[])])?);
if c.truth(B(!c.truth(c.get(v_sorted_92.get(),S("length"))?))){return Ok(c.obj(&[(S("liftOffDistance"),Null)]));}
if c.truth(B(c.cmp(c.get(v_sorted_92.get(),S("length"))?,D(3.0))>0.0)){{
let v_byLevel_99=Cell::new(U);
let v_first_100=Cell::new(U);
let v_last_101=Cell::new(U);
let v_value_102=Cell::new(U);
store(&v_byLevel_99,c.method(c.list(&{let mut v_v_106=Vec::new();v_v_106.extend(c.items(v_choices_90.get())?);v_v_106}),S("sort"),&[c.func(v_callback_103,false,Some(this),&[])])?);
store(&v_first_100,c.get(v_byLevel_99.get(),D(0.0))?);
store(&v_last_101,c.get(v_byLevel_99.get(),D(c.num(c.get(v_byLevel_99.get(),S("length"))?)-c.num(D(1.0))))?);
store(&v_value_102,{let left=c.method(v_choices_90.get(),S("find"),&[c.func(v_callback_107,false,Some(this),&[v_current_91])])?;if left.nil(){v_first_100.get()}else{left}});
return Ok(c.obj(&[(S("liftOffDistance"),Null),
(S("liftOffScale"),c.obj(&[(S("value"),c.get(v_value_102.get(),D(0.0))?),
(S("min"),c.get(v_first_100.get(),D(0.0))?),
(S("max"),c.get(v_last_101.get(),D(0.0))?),
(S("millimetres"),c.get(v_value_102.get(),D(1.0))?),
(S("minMillimetres"),c.get(v_first_100.get(),D(1.0))?),
(S("maxMillimetres"),c.get(v_last_101.get(),D(1.0))?)]))]));
}}
store(&v_stops_93,c.call(c.load("m_drivers_keychron_launcher_mouse",super::m_drivers_keychron_launcher_mouse::init,"keychronLiftOffStops")?,U,&[v_sorted_92.get()])?);
store(&v_level_94,{let left='v_opt_110: {c.get({let optional=c.method(v_stops_93.get(),S("find"),&[c.func(v_callback_111,false,Some(this),&[v_current_91])])?;if optional.nil(){break 'v_opt_110 U;}optional},D(0.0))?};if left.nil(){Null}else{left}});
return Ok(c.obj(&[(S("liftOffDistance"),v_level_94.get()),
(S("supportedLiftOffDistances"),c.method(v_stops_93.get(),S("map"),&[c.func(v_callback_114,false,Some(this),&[])])?),
(S("note"),c.concat(&[S("Lift-off: "),c.method(c.method(v_stops_93.get(),S("map"),&[c.func(v_callback_117,false,Some(this),&[])])?,S("join"),&[S(", ")])?,S(".")]))]));
}
Ok(U)
}
// callback @ 340
fn v_callback_125(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_a_126=Cell::new(U);
let v_b_127=Cell::new(U);
store(&v_a_126,arg(args,0));
store(&v_b_127,arg(args,1));
Ok(D(c.num(c.get(v_a_126.get(),D(1.0))?)-c.num(c.get(v_b_127.get(),D(1.0))?)))
}
// callback @ 342
fn v_callback_129(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_names_124=caps[0];
let v_code_130=Cell::new(U);
let v_mm_131=Cell::new(U);
let v_index_132=Cell::new(U);
let v_v_133=arg(args,0);store(&v_code_130,c.get(v_v_133,D(0.0))?);store(&v_mm_131,c.get(v_v_133,D(1.0))?);
store(&v_index_132,arg(args,1));
Ok(c.list(&[c.get(c.val(v_names_124),v_index_132.get())?,v_code_130.get(),v_mm_131.get()]))
}
// keychronLiftOffStops @ 339
fn v_keychronLiftOffStops_121(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_choices_122=Cell::new(U);
store(&v_choices_122,arg(args,0));
{
let v_sorted_123=Cell::new(U);
let v_names_124=c.slot(U);
store(&v_sorted_123,c.method(c.list(&{let mut v_v_128=Vec::new();v_v_128.extend(c.items(v_choices_122.get())?);v_v_128}),S("sort"),&[c.func(v_callback_125,false,Some(this),&[])])?);
c.assign(v_names_124,{if c.truth(B(c.eq(c.get(v_sorted_123.get(),S("length"))?,D(3.0)))){c.list(&[S("Low"),S("Medium"),S("High")])}else{{if c.truth(B(c.eq(c.get(v_sorted_123.get(),S("length"))?,D(2.0)))){c.list(&[S("Low"),S("High")])}else{c.list(&[S("Medium")])}}}});
return Ok(c.method(v_sorted_123.get(),S("map"),&[c.func(v_callback_129,false,Some(this),&[v_names_124])])?);
}
Ok(U)
}
// callback @ 357
fn v_callback_139(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_mode_140=Cell::new(U);
let v_v_141=arg(args,0);store(&v_mode_140,c.get(v_v_141,D(1.0))?);
Ok(v_mode_140.get())
}
// callback @ 357
fn v_callback_142(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_offered_136=caps[0];
let v_code_143=Cell::new(U);
let v_v_144=arg(args,0);store(&v_code_143,c.get(v_v_144,D(0.0))?);
Ok({let left=B(c.eq(v_code_143.get(),D(0.0)));if !c.truth(left){c.method(c.val(v_offered_136),S("includes"),&[v_code_143.get()])?}else{left}})
}
// callback @ 358
fn v_callback_146(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_light_135=caps[0];
let v_code_147=Cell::new(U);
let v_v_148=arg(args,0);store(&v_code_147,c.get(v_v_148,D(0.0))?);
Ok(B(c.eq(v_code_147.get(),c.get(c.val(v_light_135),S("mode"))?)))
}
// callback @ 363
fn v_callback_149(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_value_150=Cell::new(U);
store(&v_value_150,arg(args,0));
Ok(c.method(c.method(v_value_150.get(),S("toString"),&[D(16.0)])?,S("padStart"),&[D(2.0),S("0")])?)
}
// callback @ 365
fn v_callback_151(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_entry_152=Cell::new(U);
store(&v_entry_152,arg(args,0));
Ok({let left=B(c.eq(v_entry_152.get(),S("Static")));if !c.truth(left){B(c.eq(v_entry_152.get(),S("Breathing single")))}else{left}})
}
// callback @ 367
fn v_callback_153(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_entry_154=Cell::new(U);
store(&v_entry_154,arg(args,0));
Ok({let left=B(!c.eq(v_entry_154.get(),S("Off")));if c.truth(left){B(!c.eq(v_entry_154.get(),S("Static")))}else{left}})
}
// keychronLighting @ 356
fn v_keychronLighting_134(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_light_135=c.slot(U);
let v_offered_136=c.slot(U);
c.assign(v_light_135,arg(args,0));
c.assign(v_offered_136,arg(args,1));
{
let v_modes_137=Cell::new(U);
let v_mode_138=Cell::new(U);
store(&v_modes_137,c.method(c.method(c.load("m_drivers_keychron_launcher_mouse",super::m_drivers_keychron_launcher_mouse::init,"LIGHT_MODE")?,S("filter"),&[c.func(v_callback_142,false,Some(this),&[v_offered_136])])?,S("map"),&[c.func(v_callback_139,false,Some(this),&[])])?);
store(&v_mode_138,{let left='v_opt_145: {c.get({let optional=c.method(c.load("m_drivers_keychron_launcher_mouse",super::m_drivers_keychron_launcher_mouse::init,"LIGHT_MODE")?,S("find"),&[c.func(v_callback_146,false,Some(this),&[v_light_135])])?;if optional.nil(){break 'v_opt_145 U;}optional},D(1.0))?};if left.nil(){Null}else{left}});
return Ok(c.obj(&[(S("zone"),S("Mouse")),
(S("modes"),v_modes_137.get()),
(S("mode"),v_mode_138.get()),
(S("color"),c.concat(&[S("#"),c.method(c.method(c.get(c.val(v_light_135),S("rgb"))?,S("map"),&[c.func(v_callback_149,false,Some(this),&[])])?,S("join"),&[S("")])?,S("")])),
(S("color2"),Null),
(S("colorModes"),c.method(v_modes_137.get(),S("filter"),&[c.func(v_callback_151,false,Some(this),&[])])?),
(S("dualColorModes"),c.list(&[])),
(S("reactiveModes"),c.method(v_modes_137.get(),S("filter"),&[c.func(v_callback_153,false,Some(this),&[])])?),
(S("speeds"),c.list(&{let mut v_v_155=Vec::new();v_v_155.extend(c.items(c.load("m_drivers_keychron_launcher_mouse",super::m_drivers_keychron_launcher_mouse::init,"LIGHT_SPEEDS")?)?);v_v_155})),
(S("speed"),c.method(c.global("Math"),S("max"),&[D(1.0),c.method(c.global("Math"),S("round"),&[D(c.num(D(c.num(c.get(c.val(v_light_135),S("speed"))?)*c.num(c.get(c.load("m_drivers_keychron_launcher_mouse",super::m_drivers_keychron_launcher_mouse::init,"LIGHT_SPEEDS")?,S("length"))?)))/c.num(D(255.0)))])?])?),
(S("brightness"),c.call(c.load("m_drivers_keychron_launcher_mouse",super::m_drivers_keychron_launcher_mouse::init,"nearest")?,U,&[c.load("m_drivers_keychron_launcher_mouse",super::m_drivers_keychron_launcher_mouse::init,"LIGHT_BRIGHTNESS")?,c.method(c.global("Math"),S("round"),&[D(c.num(D(c.num(c.get(c.val(v_light_135),S("brightness"))?)*c.num(D(100.0))))/c.num(D(255.0)))])?])?),
(S("brightnessLevels"),c.list(&{let mut v_v_156=Vec::new();v_v_156.extend(c.items(c.load("m_drivers_keychron_launcher_mouse",super::m_drivers_keychron_launcher_mouse::init,"LIGHT_BRIGHTNESS")?)?);v_v_156}))]));
}
Ok(U)
}
// callback @ 376
fn v_callback_163(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_lighting_158=caps[0];
let v_offered_159=caps[1];
let v_code_164=Cell::new(U);
let v_name_165=Cell::new(U);
let v_v_166=arg(args,0);store(&v_code_164,c.get(v_v_166,D(0.0))?);store(&v_name_165,c.get(v_v_166,D(1.0))?);
Ok({let left=B(c.eq(v_name_165.get(),c.get(c.val(v_lighting_158),S("mode"))?));if c.truth(left){{let left=B(c.eq(v_code_164.get(),D(0.0)));if !c.truth(left){c.method(c.val(v_offered_159),S("includes"),&[v_code_164.get()])?}else{left}}}else{left}})
}
// callback @ 384
fn v_callback_168(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_hex_161=caps[0];
let v_offset_169=Cell::new(U);
store(&v_offset_169,arg(args,0));
Ok(c.method(c.global("Number"),S("parseInt"),&[c.method(c.val(v_hex_161),S("slice"),&[v_offset_169.get(),c.add(v_offset_169.get(),D(2.0))])?,D(16.0)])?)
}
// keychronEncodeLighting @ 375
fn v_keychronEncodeLighting_157(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_lighting_158=c.slot(U);
let v_offered_159=c.slot(U);
c.assign(v_lighting_158,arg(args,0));
c.assign(v_offered_159,arg(args,1));
{
let v_mode_160=Cell::new(U);
let v_hex_161=c.slot(U);
store(&v_mode_160,'v_opt_162: {c.get({let optional=c.method(c.load("m_drivers_keychron_launcher_mouse",super::m_drivers_keychron_launcher_mouse::init,"LIGHT_MODE")?,S("find"),&[c.func(v_callback_163,false,Some(this),&[v_lighting_158,v_offered_159])])?;if optional.nil(){break 'v_opt_162 U;}optional},D(0.0))?});
if c.truth(B(c.eq(v_mode_160.get(),U))){return Err(c.new_(c.global("Error"),&[c.concat(&[S("This Keychron mouse has no "),{let left=c.get(c.val(v_lighting_158),S("mode"))?;if left.nil(){S("unknown")}else{left}},S(" lighting effect.")])])?);}
c.assign(v_hex_161,{let left='v_opt_167: {c.get({let optional=c.method(c.pattern("^#([0-9a-f]{6})$","i"),S("exec"),&[{let left=c.get(c.val(v_lighting_158),S("color"))?;if left.nil(){S("")}else{left}}])?;if optional.nil(){break 'v_opt_167 U;}optional},D(1.0))?};if left.nil(){S("ffffff")}else{left}});
return Ok(c.obj(&[(S("mode"),v_mode_160.get()),
(S("brightness"),c.method(c.global("Math"),S("round"),&[D(c.num(D(c.num({let left=c.get(c.val(v_lighting_158),S("brightness"))?;if left.nil(){D(100.0)}else{left}})*c.num(D(255.0))))/c.num(D(100.0)))])?),
(S("speed"),c.method(c.global("Math"),S("round"),&[D(c.num(D(c.num({let left=c.get(c.val(v_lighting_158),S("speed"))?;if left.nil(){c.get(c.load("m_drivers_keychron_launcher_mouse",super::m_drivers_keychron_launcher_mouse::init,"LIGHT_SPEEDS")?,S("length"))?}else{left}})*c.num(D(255.0))))/c.num(c.get(c.load("m_drivers_keychron_launcher_mouse",super::m_drivers_keychron_launcher_mouse::init,"LIGHT_SPEEDS")?,S("length"))?))])?),
(S("rgb"),c.method(c.list(&[D(0.0),D(2.0),D(4.0)]),S("map"),&[c.func(v_callback_168,false,Some(this),&[v_hex_161])])?)]));
}
Ok(U)
}
// callback @ 388
fn v_callback_173(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_target_172=caps[0];
let v_best_174=Cell::new(U);
let v_value_175=Cell::new(U);
store(&v_best_174,arg(args,0));
store(&v_value_175,arg(args,1));
Ok({if c.truth(B(c.cmp(c.method(c.global("Math"),S("abs"),&[D(c.num(v_value_175.get())-c.num(c.val(v_target_172)))])?,c.method(c.global("Math"),S("abs"),&[D(c.num(v_best_174.get())-c.num(c.val(v_target_172)))])?)<0.0)){v_value_175.get()}else{v_best_174.get()}})
}
// nearest @ 387
fn v_nearest_170(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_values_171=Cell::new(U);
let v_target_172=c.slot(U);
store(&v_values_171,arg(args,0));
c.assign(v_target_172,arg(args,1));
{

return Ok(c.method(v_values_171.get(),S("reduce"),&[c.func(v_callback_173,false,Some(this),&[v_target_172]),c.get(v_values_171.get(),D(0.0))?])?);
}
Ok(U)
}
// readU16 @ 390
fn v_readU16_176(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_bytes_177=Cell::new(U);
let v_offset_178=Cell::new(U);
store(&v_bytes_177,arg(args,0));
store(&v_offset_178,arg(args,1));
{

return Ok(D((c.int({let left=c.get(v_bytes_177.get(),v_offset_178.get())?;if left.nil(){D(0.0)}else{left}})|c.int(D((c.int({let left=c.get(v_bytes_177.get(),c.add(v_offset_178.get(),D(1.0)))?;if left.nil(){D(0.0)}else{left}})<<(c.int(D(8.0))&31))as f64)))as f64));
}
Ok(U)
}
// writeU16 @ 393
fn v_writeU16_179(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_bytes_180=Cell::new(U);
let v_offset_181=Cell::new(U);
let v_value_182=Cell::new(U);
store(&v_bytes_180,arg(args,0));
store(&v_offset_181,arg(args,1));
store(&v_value_182,arg(args,2));
{

let _={let obj=v_bytes_180.get();let key=v_offset_181.get();c.set(obj,key,D((c.int(v_value_182.get())&c.int(D(255.0)))as f64))?};
let _={let obj=v_bytes_180.get();let key=c.add(v_offset_181.get(),D(1.0));c.set(obj,key,D((c.int(D((c.int(v_value_182.get())>>(c.int(D(8.0))&31))as f64))&c.int(D(255.0)))as f64))?};
}
Ok(U)
}
