// Native Rust port of @openmouse/protocol 0.92.0. AGPL-3.0-or-later. See tools/translate.mjs.
// wlmouse/beast-x-v2.js
use crate::*;
pub(super) fn init(c:&Ctx)->R{
let this=U;
c.define("m_wlmouse_beast_x_v2","wlmouseEncodeLodMm",c.func(v_wlmouseEncodeLodMm_1,false,None,&[]));
c.define("m_wlmouse_beast_x_v2","wlmouseDecodeLodMm",c.func(v_wlmouseDecodeLodMm_4,false,None,&[]));
c.define("m_wlmouse_beast_x_v2","wlmouseDecodeLodMode",c.func(v_wlmouseDecodeLodMode_9,false,None,&[]));
c.define("m_wlmouse_beast_x_v2","wlmouseEncodeBhop",c.func(v_wlmouseEncodeBhop_11,false,None,&[]));
c.define("m_wlmouse_beast_x_v2","wlmouseDecodeBhop",c.func(v_wlmouseDecodeBhop_14,false,None,&[]));
c.define("m_wlmouse_beast_x_v2","wlmouseEncodeSensorPosition",c.func(v_wlmouseEncodeSensorPosition_19,false,None,&[]));
c.define("m_wlmouse_beast_x_v2","wlmouseDecodeSensorPosition",c.func(v_wlmouseDecodeSensorPosition_22,false,None,&[]));
c.define("m_wlmouse_beast_x_v2","wlmouseEncodeDynamicDpi",c.func(v_wlmouseEncodeDynamicDpi_27,false,None,&[]));
c.define("m_wlmouse_beast_x_v2","wlmouseDecodeDynamicDpi",c.func(v_wlmouseDecodeDynamicDpi_34,false,None,&[]));
c.define("m_wlmouse_beast_x_v2","wlmouseDecodeDpiColors",c.func(v_wlmouseDecodeDpiColors_44,false,None,&[]));
c.define("m_wlmouse_beast_x_v2","wlmouseEncodeDpiColors",c.func(v_wlmouseEncodeDpiColors_55,false,None,&[]));
c.define("m_wlmouse_beast_x_v2","wlmouseEncodeButtonBinding",c.func(v_wlmouseEncodeButtonBinding_63,false,None,&[]));
c.define("m_wlmouse_beast_x_v2","wlmouseDecodeButtonBinding",c.func(v_wlmouseDecodeButtonBinding_73,false,None,&[]));
c.define("m_wlmouse_beast_x_v2","wlmouseLabelToBinding",c.func(v_wlmouseLabelToBinding_80,false,None,&[]));
c.define("m_wlmouse_beast_x_v2","wlmouseBindingToLabel",c.func(v_wlmouseBindingToLabel_86,false,None,&[]));
c.define("m_wlmouse_beast_x_v2","wlmouseEncodeMacroEvents",c.func(v_wlmouseEncodeMacroEvents_92,false,None,&[]));
c.define("m_wlmouse_beast_x_v2","wlmouseDecodeMacroEvents",c.func(v_wlmouseDecodeMacroEvents_100,false,None,&[]));
c.define("m_wlmouse_beast_x_v2","wlmouseDecodeDongleDefaultScreen",c.func(v_wlmouseDecodeDongleDefaultScreen_113,false,None,&[]));
c.define("m_wlmouse_beast_x_v2","wlmouseDetectImageFormat",c.func(v_wlmouseDetectImageFormat_115,false,None,&[]));
c.define("m_wlmouse_beast_x_v2","wlmouseDecodeImageFormat",c.func(v_wlmouseDecodeImageFormat_118,false,None,&[]));
c.define("m_wlmouse_beast_x_v2","wlmouseEncodeDongleImagePackets",c.func(v_wlmouseEncodeDongleImagePackets_120,false,None,&[]));
c.define("m_wlmouse_beast_x_v2","WLMOUSE_BEAST_X_V2_WIRELESS_PID",D(43094.0));
c.define("m_wlmouse_beast_x_v2","WLMOUSE_BEAST_X_V2_WIRED_PID",D(43095.0));
c.define("m_wlmouse_beast_x_v2","WLMOUSE_BEAST_X_V2_PIDS",c.new_(c.global("Set"),&[c.list(&[c.load("m_wlmouse_beast_x_v2",super::m_wlmouse_beast_x_v2::init,"WLMOUSE_BEAST_X_V2_WIRELESS_PID")?,c.load("m_wlmouse_beast_x_v2",super::m_wlmouse_beast_x_v2::init,"WLMOUSE_BEAST_X_V2_WIRED_PID")?])])?);
c.define("m_wlmouse_beast_x_v2","WLMOUSE_BEAST_X_V2_DPI_MIN",D(50.0));
c.define("m_wlmouse_beast_x_v2","WLMOUSE_BEAST_X_V2_DPI_MAX",D(50000.0));
c.define("m_wlmouse_beast_x_v2","WLMOUSE_BEAST_X_V2_DPI_STEP",D(1.0));
c.define("m_wlmouse_beast_x_v2","WLMOUSE_BEAST_X_V2_PROFILE_COUNT",D(3.0));
c.define("m_wlmouse_beast_x_v2","WLMOUSE_BEAST_X_V2_MACRO_SLOTS",D(4.0));
c.define("m_wlmouse_beast_x_v2","WLMOUSE_BEAST_X_V2_SCREEN",c.obj(&[(S("width"),D(320.0)),
(S("height"),D(170.0)),
(S("cropShape"),S("rect")),
(S("maxBytes"),D(c.num(D(c.num(D(13.0))*c.num(D(1024.0))))*c.num(D(1024.0)))),
(S("maxSlots"),D(6.0)),
(S("randomSlots"),D(5.0)),
(S("uploadChunk512"),D(496.0)),
(S("uploadChunk64"),D(32.0)),
(S("readChunk512"),D(496.0)),
(S("readChunk64"),D(51.0))]));
c.define("m_wlmouse_beast_x_v2","WLMOUSE_LOD_MODE",c.obj(&[(S("standard"),D(3.0)),
(S("precise"),D(11.0))]));
c.define("m_wlmouse_beast_x_v2","WLMOUSE_LOD_HEIGHTS_MM",c.list(&[D(0.7),D(0.8),D(0.9),D(1.0),D(1.1),D(1.2),D(1.3),D(1.4),D(1.5),D(1.6),D(1.7),D(1.8),D(1.9),D(2.0)]));
c.define("m_wlmouse_beast_x_v2","WLMOUSE_STANDARD_LOD_HEIGHTS_MM",c.list(&[D(0.7),D(1.0),D(2.0)]));
c.define("m_wlmouse_beast_x_v2","WLMOUSE_BHOP_DIRECTION",c.obj(&[(S("off"),D(0.0)),
(S("both"),D(1.0)),
(S("up"),D(2.0)),
(S("down"),D(3.0))]));
c.define("m_wlmouse_beast_x_v2","WLMOUSE_BHOP_WINDOW_MIN_MS",D(0.0));
c.define("m_wlmouse_beast_x_v2","WLMOUSE_BHOP_WINDOW_MAX_MS",D(750.0));
c.define("m_wlmouse_beast_x_v2","WLMOUSE_SENSOR_POS_MIN",D(-c.num(D(5.0))));
c.define("m_wlmouse_beast_x_v2","WLMOUSE_SENSOR_POS_MAX",D(5.0));
c.define("m_wlmouse_beast_x_v2","WLMOUSE_DYNAMIC_DPI_SPEED_MIN",D(0.0));
c.define("m_wlmouse_beast_x_v2","WLMOUSE_DYNAMIC_DPI_SPEED_MAX",D(250.0));
c.define("m_wlmouse_beast_x_v2","WLMOUSE_DYNAMIC_DPI_RATIO_MIN",D(0.1));
c.define("m_wlmouse_beast_x_v2","WLMOUSE_DYNAMIC_DPI_RATIO_MAX",D(8.0));
c.define("m_wlmouse_beast_x_v2","WLMOUSE_DEFAULT_DPI_COLORS",c.list(&[S("#ff0000"),S("#0000ff"),S("#00ff00"),S("#ff00ff"),S("#ffff00"),S("#ffffff")]));
c.define("m_wlmouse_beast_x_v2","WLMOUSE_BUTTON_ID",c.obj(&[(S("Left"),D(1.0)),
(S("Right"),D(2.0)),
(S("Middle"),D(3.0)),
(S("Back"),D(4.0)),
(S("Forward"),D(5.0)),
(S("ScrollUp"),D(16.0)),
(S("ScrollDown"),D(17.0))]));
c.define("m_wlmouse_beast_x_v2","WLMOUSE_BUTTON_NAMES",c.list(&[S("Left"),S("Right"),S("Middle"),S("Back"),S("Forward")]));
c.define("m_wlmouse_beast_x_v2","WLMOUSE_BUTTON_ACTION_TYPE",c.obj(&[(S("off"),D(0.0)),
(S("mouseButton"),D(1.0)),
(S("doubleClick"),D(2.0)),
(S("keyboard"),D(4.0)),
(S("consumer"),D(5.0)),
(S("dpi"),D(7.0)),
(S("profile"),D(8.0)),
(S("pollingRate"),D(13.0)),
(S("lod"),D(14.0)),
(S("macroTimes"),D(16.0)),
(S("macroToggle"),D(17.0)),
(S("macroHold"),D(18.0))]));
c.define("m_wlmouse_beast_x_v2","WLMOUSE_DPI_ACTION",c.obj(&[(S("up"),D(1.0)),
(S("down"),D(2.0)),
(S("lock"),D(5.0)),
(S("cycleUp"),D(6.0)),
(S("cycleDown"),D(7.0))]));
c.define("m_wlmouse_beast_x_v2","WLMOUSE_CONSUMER_KEY",c.literal("{\"mediaSelect\":387,\"playPause\":205,\"nextTrack\":181,\"previousTrack\":182,\"volumeUp\":233,\"volumeDown\":234,\"mute\":226,\"stop\":183,\"calculator\":402,\"myComputer\":404,\"wwwHome\":547,\"wwwRefresh\":551,\"email\":394,\"explorer\":406}")?);
c.define("m_wlmouse_beast_x_v2","WLMOUSE_DEFAULT_BUTTON_MAPPINGS",c.obj(&[(S("Left"),S("Left Click")),
(S("Right"),S("Right Click")),
(S("Middle"),S("Middle Click")),
(S("Back"),S("Back")),
(S("Forward"),S("Forward"))]));
c.define("m_wlmouse_beast_x_v2","LABEL_TO_BINDING",c.list(&[c.list(&[S("Left Click"),c.obj(&[(S("type"),S("mouse")),
(S("button"),S("Left"))])]),c.list(&[S("Right Click"),c.obj(&[(S("type"),S("mouse")),
(S("button"),S("Right"))])]),c.list(&[S("Middle Click"),c.obj(&[(S("type"),S("mouse")),
(S("button"),S("Middle"))])]),c.list(&[S("Back"),c.obj(&[(S("type"),S("mouse")),
(S("button"),S("Back"))])]),c.list(&[S("Forward"),c.obj(&[(S("type"),S("mouse")),
(S("button"),S("Forward"))])]),c.list(&[S("Scroll Up"),c.obj(&[(S("type"),S("mouse")),
(S("button"),S("Scroll Up"))])]),c.list(&[S("Scroll Down"),c.obj(&[(S("type"),S("mouse")),
(S("button"),S("Scroll Down"))])]),c.list(&[S("Double Click"),c.obj(&[(S("type"),S("doubleClick"))])]),c.list(&[S("DPI Cycle"),c.obj(&[(S("type"),S("dpi")),
(S("action"),S("cycleUp"))])]),c.list(&[S("DPI Up"),c.obj(&[(S("type"),S("dpi")),
(S("action"),S("up"))])]),c.list(&[S("DPI Down"),c.obj(&[(S("type"),S("dpi")),
(S("action"),S("down"))])]),c.list(&[S("Profile Cycle"),c.obj(&[(S("type"),S("profileCycle"))])]),c.list(&[S("Polling Rate Cycle"),c.obj(&[(S("type"),S("pollingRateCycle"))])]),c.list(&[S("LOD Cycle"),c.obj(&[(S("type"),S("lodCycle"))])]),c.list(&[S("Play/Pause"),c.obj(&[(S("type"),S("consumer")),
(S("usage"),c.get(c.load("m_wlmouse_beast_x_v2",super::m_wlmouse_beast_x_v2::init,"WLMOUSE_CONSUMER_KEY")?,S("playPause"))?)])]),c.list(&[S("Next Track"),c.obj(&[(S("type"),S("consumer")),
(S("usage"),c.get(c.load("m_wlmouse_beast_x_v2",super::m_wlmouse_beast_x_v2::init,"WLMOUSE_CONSUMER_KEY")?,S("nextTrack"))?)])]),c.list(&[S("Previous Track"),c.obj(&[(S("type"),S("consumer")),
(S("usage"),c.get(c.load("m_wlmouse_beast_x_v2",super::m_wlmouse_beast_x_v2::init,"WLMOUSE_CONSUMER_KEY")?,S("previousTrack"))?)])]),c.list(&[S("Stop"),c.obj(&[(S("type"),S("consumer")),
(S("usage"),c.get(c.load("m_wlmouse_beast_x_v2",super::m_wlmouse_beast_x_v2::init,"WLMOUSE_CONSUMER_KEY")?,S("stop"))?)])]),c.list(&[S("Volume Up"),c.obj(&[(S("type"),S("consumer")),
(S("usage"),c.get(c.load("m_wlmouse_beast_x_v2",super::m_wlmouse_beast_x_v2::init,"WLMOUSE_CONSUMER_KEY")?,S("volumeUp"))?)])]),c.list(&[S("Volume Down"),c.obj(&[(S("type"),S("consumer")),
(S("usage"),c.get(c.load("m_wlmouse_beast_x_v2",super::m_wlmouse_beast_x_v2::init,"WLMOUSE_CONSUMER_KEY")?,S("volumeDown"))?)])]),c.list(&[S("Mute"),c.obj(&[(S("type"),S("consumer")),
(S("usage"),c.get(c.load("m_wlmouse_beast_x_v2",super::m_wlmouse_beast_x_v2::init,"WLMOUSE_CONSUMER_KEY")?,S("mute"))?)])]),c.list(&[S("Disabled"),c.obj(&[(S("type"),S("off"))])])]));
c.define("m_wlmouse_beast_x_v2","WLMOUSE_BUTTON_OPTIONS",c.method(c.load("m_wlmouse_beast_x_v2",super::m_wlmouse_beast_x_v2::init,"LABEL_TO_BINDING")?,S("map"),&[c.func(v_callback_133,false,Some(this),&[])])?);
c.define("m_wlmouse_beast_x_v2","MOUSE_BUTTON_TO_CODE",c.obj(&[(S("Left"),c.get(c.load("m_wlmouse_beast_x_v2",super::m_wlmouse_beast_x_v2::init,"WLMOUSE_BUTTON_ID")?,S("Left"))?),
(S("Right"),c.get(c.load("m_wlmouse_beast_x_v2",super::m_wlmouse_beast_x_v2::init,"WLMOUSE_BUTTON_ID")?,S("Right"))?),
(S("Middle"),c.get(c.load("m_wlmouse_beast_x_v2",super::m_wlmouse_beast_x_v2::init,"WLMOUSE_BUTTON_ID")?,S("Middle"))?),
(S("Back"),c.get(c.load("m_wlmouse_beast_x_v2",super::m_wlmouse_beast_x_v2::init,"WLMOUSE_BUTTON_ID")?,S("Back"))?),
(S("Forward"),c.get(c.load("m_wlmouse_beast_x_v2",super::m_wlmouse_beast_x_v2::init,"WLMOUSE_BUTTON_ID")?,S("Forward"))?),
(S("Scroll Up"),c.get(c.load("m_wlmouse_beast_x_v2",super::m_wlmouse_beast_x_v2::init,"WLMOUSE_BUTTON_ID")?,S("ScrollUp"))?),
(S("Scroll Down"),c.get(c.load("m_wlmouse_beast_x_v2",super::m_wlmouse_beast_x_v2::init,"WLMOUSE_BUTTON_ID")?,S("ScrollDown"))?)]));
c.define("m_wlmouse_beast_x_v2","CODE_TO_MOUSE_BUTTON",c.obj(&[(c.get(c.load("m_wlmouse_beast_x_v2",super::m_wlmouse_beast_x_v2::init,"WLMOUSE_BUTTON_ID")?,S("Left"))?,S("Left")),
(c.get(c.load("m_wlmouse_beast_x_v2",super::m_wlmouse_beast_x_v2::init,"WLMOUSE_BUTTON_ID")?,S("Right"))?,S("Right")),
(c.get(c.load("m_wlmouse_beast_x_v2",super::m_wlmouse_beast_x_v2::init,"WLMOUSE_BUTTON_ID")?,S("Middle"))?,S("Middle")),
(c.get(c.load("m_wlmouse_beast_x_v2",super::m_wlmouse_beast_x_v2::init,"WLMOUSE_BUTTON_ID")?,S("Back"))?,S("Back")),
(c.get(c.load("m_wlmouse_beast_x_v2",super::m_wlmouse_beast_x_v2::init,"WLMOUSE_BUTTON_ID")?,S("Forward"))?,S("Forward")),
(c.get(c.load("m_wlmouse_beast_x_v2",super::m_wlmouse_beast_x_v2::init,"WLMOUSE_BUTTON_ID")?,S("ScrollUp"))?,S("Scroll Up")),
(c.get(c.load("m_wlmouse_beast_x_v2",super::m_wlmouse_beast_x_v2::init,"WLMOUSE_BUTTON_ID")?,S("ScrollDown"))?,S("Scroll Down"))]));
c.define("m_wlmouse_beast_x_v2","MACRO_MOUSE_BIT",c.obj(&[(S("Left"),D(1.0)),
(S("Right"),D(2.0)),
(S("Middle"),D(4.0)),
(S("Back"),D(8.0)),
(S("Forward"),D(16.0))]));
c.define("m_wlmouse_beast_x_v2","MACRO_BIT_TO_MOUSE",c.list(&[c.list(&[D(1.0),S("Left")]),c.list(&[D(2.0),S("Right")]),c.list(&[D(4.0),S("Middle")]),c.list(&[D(8.0),S("Back")]),c.list(&[D(16.0),S("Forward")])]));
c.define("m_wlmouse_beast_x_v2","WLMOUSE_DONGLE_DEFAULT_SCREEN",c.obj(&[(S("mouse-stats"),D(1.0)),
(S("usb-monitor"),D(2.0)),
(S("media"),D(3.0))]));
c.define("m_wlmouse_beast_x_v2","WLMOUSE_DONGLE_IMAGE_FORMAT",c.obj(&[(S("rgb565"),D(1.0)),
(S("png"),D(2.0)),
(S("jpeg"),D(3.0)),
(S("gif"),D(4.0))]));
Ok(U)
}
// wlmouseEncodeLodMm @ 50
fn v_wlmouseEncodeLodMm_1(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_millimetres_2=Cell::new(U);
store(&v_millimetres_2,arg(args,0));
{
let v_tenths_3=Cell::new(U);
store(&v_tenths_3,c.method(c.global("Math"),S("round"),&[D(c.num(v_millimetres_2.get())*c.num(D(10.0)))])?);
if c.truth({let left={let left=B(c.cmp(v_tenths_3.get(),D(7.0))<0.0);if !c.truth(left){B(c.cmp(v_tenths_3.get(),D(20.0))>0.0)}else{left}};if !c.truth(left){B(c.cmp(c.method(c.global("Math"),S("abs"),&[D(c.num(D(c.num(v_millimetres_2.get())*c.num(D(10.0))))-c.num(v_tenths_3.get()))])?,D(0.000001))>0.0)}else{left}}){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("Lift-off height must be between 0.7 mm and 2.0 mm in 0.1 mm steps (got "),v_millimetres_2.get(),S(").")])])?);
}}
if c.truth(B(c.cmp(v_tenths_3.get(),D(10.0))<0.0)){return Ok(D((c.int(v_tenths_3.get())|c.int(D(128.0)))as f64));}
if c.truth(B(c.eq(v_tenths_3.get(),D(10.0)))){return Ok(D(1.0));}
if c.truth(B(c.eq(v_tenths_3.get(),D(20.0)))){return Ok(D(2.0));}
return Ok(D((c.int(D((c.int(c.method(c.global("Math"),S("floor"),&[D(c.num(v_tenths_3.get())/c.num(D(10.0)))])?)<<(c.int(D(4.0))&31))as f64))|c.int(D(c.num(v_tenths_3.get())%c.num(D(10.0)))))as f64));
}
Ok(U)
}
// wlmouseDecodeLodMm @ 64
fn v_wlmouseDecodeLodMm_4(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_code_5=Cell::new(U);
store(&v_code_5,arg(args,0));
{
let v_whole_6=Cell::new(U);
let v_frac_7=Cell::new(U);
let v_mm_8=Cell::new(U);
if c.truth(B(!c.truth(v_code_5.get()))){return Ok(Null);}
if c.truth(B(c.cmp(v_code_5.get(),D(128.0))>=0.0)){return Ok(D(c.num(D(c.num(v_code_5.get())-c.num(D(128.0))))/c.num(D(10.0))));}
if c.truth({let left=B(c.eq(v_code_5.get(),D(1.0)));if !c.truth(left){B(c.eq(v_code_5.get(),D(2.0)))}else{left}}){return Ok(v_code_5.get());}
store(&v_whole_6,D((c.int(v_code_5.get())>>(c.int(D(4.0))&31))as f64));
store(&v_frac_7,D((c.int(v_code_5.get())&c.int(D(15.0)))as f64));
store(&v_mm_8,D(c.num(c.add(D(c.num(v_whole_6.get())*c.num(D(10.0))),v_frac_7.get()))/c.num(D(10.0))));
return Ok({if c.truth({let left=B(c.cmp(v_mm_8.get(),D(0.7))>=0.0);if c.truth(left){B(c.cmp(v_mm_8.get(),D(2.0))<=0.0)}else{left}}){v_mm_8.get()}else{Null}});
}
Ok(U)
}
// wlmouseDecodeLodMode @ 76
fn v_wlmouseDecodeLodMode_9(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_modeByte_10=Cell::new(U);
store(&v_modeByte_10,arg(args,0));
{

return Ok({if c.truth(B(c.eq(v_modeByte_10.get(),c.get(c.load("m_wlmouse_beast_x_v2",super::m_wlmouse_beast_x_v2::init,"WLMOUSE_LOD_MODE")?,S("precise"))?))){S("precise")}else{S("standard")}});
}
Ok(U)
}
// wlmouseEncodeBhop @ 90
fn v_wlmouseEncodeBhop_11(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_settings_12=Cell::new(U);
store(&v_settings_12,arg(args,0));
{
let v_dirCode_13=Cell::new(U);
if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[c.get(v_settings_12.get(),S("windowMs"))?])?));if !c.truth(left){B(c.cmp(c.get(v_settings_12.get(),S("windowMs"))?,c.load("m_wlmouse_beast_x_v2",super::m_wlmouse_beast_x_v2::init,"WLMOUSE_BHOP_WINDOW_MIN_MS")?)<0.0)}else{left}};if !c.truth(left){B(c.cmp(c.get(v_settings_12.get(),S("windowMs"))?,c.load("m_wlmouse_beast_x_v2",super::m_wlmouse_beast_x_v2::init,"WLMOUSE_BHOP_WINDOW_MAX_MS")?)>0.0)}else{left}}){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("BHop window must be an integer between "),c.load("m_wlmouse_beast_x_v2",super::m_wlmouse_beast_x_v2::init,"WLMOUSE_BHOP_WINDOW_MIN_MS")?,S(" and "),c.load("m_wlmouse_beast_x_v2",super::m_wlmouse_beast_x_v2::init,"WLMOUSE_BHOP_WINDOW_MAX_MS")?,S(" ms.")])])?);
}}
store(&v_dirCode_13,{if c.truth(c.get(v_settings_12.get(),S("enabled"))?){c.get(c.load("m_wlmouse_beast_x_v2",super::m_wlmouse_beast_x_v2::init,"WLMOUSE_BHOP_DIRECTION")?,c.get(v_settings_12.get(),S("direction"))?)?}else{c.get(c.load("m_wlmouse_beast_x_v2",super::m_wlmouse_beast_x_v2::init,"WLMOUSE_BHOP_DIRECTION")?,S("off"))?}});
return Ok(c.list(&[v_dirCode_13.get(),D(0.0),D((c.int(D((c.int(c.get(v_settings_12.get(),S("windowMs"))?)>>(c.int(D(8.0))&31))as f64))&c.int(D(255.0)))as f64),D((c.int(c.get(v_settings_12.get(),S("windowMs"))?)&c.int(D(255.0)))as f64)]));
}
Ok(U)
}
// wlmouseDecodeBhop @ 99
fn v_wlmouseDecodeBhop_14(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_payload_15=Cell::new(U);
store(&v_payload_15,arg(args,0));
{
let v_dirCode_16=Cell::new(U);
let v_windowMs_17=Cell::new(U);
let v_direction_18=Cell::new(U);
if c.truth({let left=B(!c.truth(v_payload_15.get()));if !c.truth(left){B(c.cmp(c.get(v_payload_15.get(),S("length"))?,D(5.0))<0.0)}else{left}}){return Ok(Null);}
store(&v_dirCode_16,c.get(v_payload_15.get(),D(1.0))?);
store(&v_windowMs_17,D((c.int(D((c.int(c.get(v_payload_15.get(),D(3.0))?)<<(c.int(D(8.0))&31))as f64))|c.int(c.get(v_payload_15.get(),D(4.0))?))as f64));
store(&v_direction_18,{if c.truth(B(c.eq(v_dirCode_16.get(),D(2.0)))){S("up")}else{{if c.truth(B(c.eq(v_dirCode_16.get(),D(3.0)))){S("down")}else{S("both")}}}});
return Ok(c.obj(&[(S("enabled"),B(!c.eq(v_dirCode_16.get(),D(0.0)))),
(S("direction"),v_direction_18.get()),
(S("windowMs"),v_windowMs_17.get())]));
}
Ok(U)
}
// wlmouseEncodeSensorPosition @ 120
fn v_wlmouseEncodeSensorPosition_19(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_x_20=Cell::new(U);
let v_y_21=Cell::new(U);
store(&v_x_20,arg(args,0));
store(&v_y_21,arg(args,1));
{

if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_x_20.get()])?));if !c.truth(left){B(c.cmp(v_x_20.get(),c.load("m_wlmouse_beast_x_v2",super::m_wlmouse_beast_x_v2::init,"WLMOUSE_SENSOR_POS_MIN")?)<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_x_20.get(),c.load("m_wlmouse_beast_x_v2",super::m_wlmouse_beast_x_v2::init,"WLMOUSE_SENSOR_POS_MAX")?)>0.0)}else{left}}){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("Sensor X position must be an integer between "),c.load("m_wlmouse_beast_x_v2",super::m_wlmouse_beast_x_v2::init,"WLMOUSE_SENSOR_POS_MIN")?,S(" and "),c.load("m_wlmouse_beast_x_v2",super::m_wlmouse_beast_x_v2::init,"WLMOUSE_SENSOR_POS_MAX")?,S(".")])])?);
}}
if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_y_21.get()])?));if !c.truth(left){B(c.cmp(v_y_21.get(),c.load("m_wlmouse_beast_x_v2",super::m_wlmouse_beast_x_v2::init,"WLMOUSE_SENSOR_POS_MIN")?)<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_y_21.get(),c.load("m_wlmouse_beast_x_v2",super::m_wlmouse_beast_x_v2::init,"WLMOUSE_SENSOR_POS_MAX")?)>0.0)}else{left}}){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("Sensor Y position must be an integer between "),c.load("m_wlmouse_beast_x_v2",super::m_wlmouse_beast_x_v2::init,"WLMOUSE_SENSOR_POS_MIN")?,S(" and "),c.load("m_wlmouse_beast_x_v2",super::m_wlmouse_beast_x_v2::init,"WLMOUSE_SENSOR_POS_MAX")?,S(".")])])?);
}}
return Ok(c.list(&[D((c.int(v_y_21.get())&c.int(D(255.0)))as f64),D((c.int(v_x_20.get())&c.int(D(255.0)))as f64)]));
}
Ok(U)
}
// callback @ 132
fn v_callback_25(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_byte_26=Cell::new(U);
store(&v_byte_26,arg(args,0));
Ok({if c.truth(B(c.cmp(v_byte_26.get(),D(127.0))>0.0)){D(c.num(v_byte_26.get())-c.num(D(256.0)))}else{v_byte_26.get()}})
}
// wlmouseDecodeSensorPosition @ 129
fn v_wlmouseDecodeSensorPosition_22(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_payload_23=Cell::new(U);
store(&v_payload_23,arg(args,0));
{
let v_signed_24=Cell::new(U);
if c.truth({let left=B(!c.truth(v_payload_23.get()));if !c.truth(left){B(c.cmp(c.get(v_payload_23.get(),S("length"))?,D(3.0))<0.0)}else{left}}){return Ok(Null);}
store(&v_signed_24,c.func(v_callback_25,false,Some(this),&[]));
return Ok(c.obj(&[(S("x"),c.call(v_signed_24.get(),U,&[c.get(v_payload_23.get(),D(2.0))?])?),
(S("y"),c.call(v_signed_24.get(),U,&[c.get(v_payload_23.get(),D(1.0))?])?)]));
}
Ok(U)
}
// wlmouseEncodeDynamicDpi @ 145
fn v_wlmouseEncodeDynamicDpi_27(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_settings_28=Cell::new(U);
store(&v_settings_28,arg(args,0));
{
let v_encodedPoints_29=Cell::new(U);
if c.truth({let left=B(c.eq(c.get(c.get(v_settings_28.get(),S("points"))?,S("length"))?,D(0.0)));if !c.truth(left){B(c.cmp(c.get(c.get(v_settings_28.get(),S("points"))?,S("length"))?,D(12.0))>0.0)}else{left}}){{

return Err(c.new_(c.global("Error"),&[S("Dynamic DPI curve must have between 1 and 12 points.")])?);
}}
store(&v_encodedPoints_29,c.list(&[]));
{'v_loop_30: for elem in c.items(c.get(v_settings_28.get(),S("points"))?)?{c.step()?;let v_point_31=Cell::new(U);store(&v_point_31,elem);'v_loop_30_next: {{
let v_scaled_32=Cell::new(U);
if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[c.get(v_point_31.get(),S("speed"))?])?));if !c.truth(left){B(c.cmp(c.get(v_point_31.get(),S("speed"))?,c.load("m_wlmouse_beast_x_v2",super::m_wlmouse_beast_x_v2::init,"WLMOUSE_DYNAMIC_DPI_SPEED_MIN")?)<0.0)}else{left}};if !c.truth(left){B(c.cmp(c.get(v_point_31.get(),S("speed"))?,c.load("m_wlmouse_beast_x_v2",super::m_wlmouse_beast_x_v2::init,"WLMOUSE_DYNAMIC_DPI_SPEED_MAX")?)>0.0)}else{left}}){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("Dynamic DPI speed must be an integer between "),c.load("m_wlmouse_beast_x_v2",super::m_wlmouse_beast_x_v2::init,"WLMOUSE_DYNAMIC_DPI_SPEED_MIN")?,S(" and "),c.load("m_wlmouse_beast_x_v2",super::m_wlmouse_beast_x_v2::init,"WLMOUSE_DYNAMIC_DPI_SPEED_MAX")?,S(".")])])?);
}}
if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isFinite"),&[c.get(v_point_31.get(),S("ratio"))?])?));if !c.truth(left){B(c.cmp(c.get(v_point_31.get(),S("ratio"))?,c.load("m_wlmouse_beast_x_v2",super::m_wlmouse_beast_x_v2::init,"WLMOUSE_DYNAMIC_DPI_RATIO_MIN")?)<0.0)}else{left}};if !c.truth(left){B(c.cmp(c.get(v_point_31.get(),S("ratio"))?,c.load("m_wlmouse_beast_x_v2",super::m_wlmouse_beast_x_v2::init,"WLMOUSE_DYNAMIC_DPI_RATIO_MAX")?)>0.0)}else{left}}){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("Dynamic DPI ratio must be between "),c.load("m_wlmouse_beast_x_v2",super::m_wlmouse_beast_x_v2::init,"WLMOUSE_DYNAMIC_DPI_RATIO_MIN")?,S(" and "),c.load("m_wlmouse_beast_x_v2",super::m_wlmouse_beast_x_v2::init,"WLMOUSE_DYNAMIC_DPI_RATIO_MAX")?,S(".")])])?);
}}
store(&v_scaled_32,c.method(c.global("Math"),S("round"),&[D(c.num(c.get(v_point_31.get(),S("ratio"))?)*c.num(D(100.0)))])?);
let _=c.method(v_encodedPoints_29.get(),S("push"),&[D((c.int(D((c.int(c.get(v_point_31.get(),S("speed"))?)>>(c.int(D(8.0))&31))as f64))&c.int(D(255.0)))as f64),D((c.int(c.get(v_point_31.get(),S("speed"))?)&c.int(D(255.0)))as f64),D((c.int(D((c.int(v_scaled_32.get())>>(c.int(D(8.0))&31))as f64))&c.int(D(255.0)))as f64),D((c.int(v_scaled_32.get())&c.int(D(255.0)))as f64)])?;
}}}}
return Ok(c.list(&{let mut v_v_33=Vec::new();v_v_33.push({if c.truth(c.get(v_settings_28.get(),S("enabled"))?){D(1.0)}else{D(0.0)}});v_v_33.push(D(0.0));v_v_33.push(c.get(c.get(v_settings_28.get(),S("points"))?,S("length"))?);v_v_33.extend(c.items(v_encodedPoints_29.get())?);v_v_33}));
}
Ok(U)
}
// wlmouseDecodeDynamicDpi @ 166
fn v_wlmouseDecodeDynamicDpi_34(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_payload_35=Cell::new(U);
store(&v_payload_35,arg(args,0));
{
let v_enabled_36=Cell::new(U);
let v_count_37=Cell::new(U);
let v_points_38=Cell::new(U);
if c.truth({let left=B(!c.truth(v_payload_35.get()));if !c.truth(left){B(c.cmp(c.get(v_payload_35.get(),S("length"))?,D(6.0))<0.0)}else{left}}){return Ok(Null);}
store(&v_enabled_36,B(c.eq(c.get(v_payload_35.get(),D(1.0))?,D(1.0))));
store(&v_count_37,c.get(v_payload_35.get(),D(5.0))?);
store(&v_points_38,c.list(&[]));
{let v_index_40=Cell::new(U);store(&v_index_40,D(0.0));'v_loop_39: while c.truth(B(c.cmp(v_index_40.get(),v_count_37.get())<0.0)){c.step()?;'v_loop_39_next: {{
let v_offset_41=Cell::new(U);
let v_speed_42=Cell::new(U);
let v_ratio_43=Cell::new(U);
store(&v_offset_41,c.add(D(6.0),D(c.num(v_index_40.get())*c.num(D(4.0)))));
if c.truth(B(c.cmp(c.add(v_offset_41.get(),D(3.0)),c.get(v_payload_35.get(),S("length"))?)>=0.0)){break 'v_loop_39;}
store(&v_speed_42,D((c.int(D((c.int(c.get(v_payload_35.get(),v_offset_41.get())?)<<(c.int(D(8.0))&31))as f64))|c.int(c.get(v_payload_35.get(),c.add(v_offset_41.get(),D(1.0)))?))as f64));
store(&v_ratio_43,D(c.num(D((c.int(D((c.int(c.get(v_payload_35.get(),c.add(v_offset_41.get(),D(2.0)))?)<<(c.int(D(8.0))&31))as f64))|c.int(c.get(v_payload_35.get(),c.add(v_offset_41.get(),D(3.0)))?))as f64))/c.num(D(100.0))));
let _=c.method(v_points_38.get(),S("push"),&[c.obj(&[(S("speed"),v_speed_42.get()),
(S("ratio"),v_ratio_43.get())])])?;
}}let _={let old=v_index_40.get();let new=c.add(old,D(1.0));store(&v_index_40,new);new};}}
return Ok(c.obj(&[(S("enabled"),v_enabled_36.get()),
(S("points"),v_points_38.get())]));
}
Ok(U)
}
// wlmouseDecodeDpiColors @ 193
fn v_wlmouseDecodeDpiColors_44(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_payload_45=Cell::new(U);
let v_maxStages_46=Cell::new(U);
store(&v_payload_45,arg(args,0));
let v_v_47=arg(args,1);store(&v_maxStages_46,if v_v_47.undef(){D(6.0)}else{v_v_47});
{
let v_colors_48=Cell::new(U);
if c.truth({let left=B(!c.truth(v_payload_45.get()));if !c.truth(left){B(c.cmp(c.get(v_payload_45.get(),S("length"))?,c.add(D(1.0),D(c.num(v_maxStages_46.get())*c.num(D(3.0)))))<0.0)}else{left}}){return Ok(Null);}
store(&v_colors_48,c.list(&[]));
{let v_stage_50=Cell::new(U);store(&v_stage_50,D(0.0));'v_loop_49: while c.truth(B(c.cmp(v_stage_50.get(),v_maxStages_46.get())<0.0)){c.step()?;'v_loop_49_next: {{
let v_offset_51=Cell::new(U);
let v_r_52=Cell::new(U);
let v_g_53=Cell::new(U);
let v_b_54=Cell::new(U);
store(&v_offset_51,c.add(D(1.0),D(c.num(v_stage_50.get())*c.num(D(3.0)))));
store(&v_r_52,c.method(c.method(c.get(v_payload_45.get(),v_offset_51.get())?,S("toString"),&[D(16.0)])?,S("padStart"),&[D(2.0),S("0")])?);
store(&v_g_53,c.method(c.method(c.get(v_payload_45.get(),c.add(v_offset_51.get(),D(1.0)))?,S("toString"),&[D(16.0)])?,S("padStart"),&[D(2.0),S("0")])?);
store(&v_b_54,c.method(c.method(c.get(v_payload_45.get(),c.add(v_offset_51.get(),D(2.0)))?,S("toString"),&[D(16.0)])?,S("padStart"),&[D(2.0),S("0")])?);
let _=c.method(v_colors_48.get(),S("push"),&[c.concat(&[S("#"),v_r_52.get(),S(""),v_g_53.get(),S(""),v_b_54.get(),S("")])])?;
}}let _={let old=v_stage_50.get();let new=c.add(old,D(1.0));store(&v_stage_50,new);new};}}
return Ok(v_colors_48.get());
}
Ok(U)
}
// wlmouseEncodeDpiColors @ 206
fn v_wlmouseEncodeDpiColors_55(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_colors_56=Cell::new(U);
let v_maxStages_57=Cell::new(U);
store(&v_colors_56,arg(args,0));
let v_v_58=arg(args,1);store(&v_maxStages_57,if v_v_58.undef(){D(6.0)}else{v_v_58});
{
let v_bytes_59=Cell::new(U);
if c.truth(B(!c.eq(c.get(v_colors_56.get(),S("length"))?,v_maxStages_57.get()))){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("Expected "),v_maxStages_57.get(),S(" DPI stage colors, got "),c.get(v_colors_56.get(),S("length"))?,S(".")])])?);
}}
store(&v_bytes_59,c.list(&[]));
{'v_loop_60: for elem in c.items(v_colors_56.get())?{c.step()?;let v_hex_61=Cell::new(U);store(&v_hex_61,elem);'v_loop_60_next: {{
let v_match_62=Cell::new(U);
store(&v_match_62,c.method(c.pattern("^#?([0-9a-f]{2})([0-9a-f]{2})([0-9a-f]{2})$","i"),S("exec"),&[c.method(v_hex_61.get(),S("trim"),&[])?])?);
if c.truth(B(!c.truth(v_match_62.get()))){return Err(c.new_(c.global("Error"),&[c.concat(&[S("Invalid hex color \""),v_hex_61.get(),S("\". Expected #rrggbb.")])])?);}
let _=c.method(v_bytes_59.get(),S("push"),&[c.method(c.global("Number"),S("parseInt"),&[c.get(v_match_62.get(),D(1.0))?,D(16.0)])?,c.method(c.global("Number"),S("parseInt"),&[c.get(v_match_62.get(),D(2.0))?,D(16.0)])?,c.method(c.global("Number"),S("parseInt"),&[c.get(v_match_62.get(),D(3.0))?,D(16.0)])?])?;
}}}}
return Ok(v_bytes_59.get());
}
Ok(U)
}
// wlmouseEncodeButtonBinding @ 325
fn v_wlmouseEncodeButtonBinding_63(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_binding_64=Cell::new(U);
store(&v_binding_64,arg(args,0));
{

'v_switch_65:{let disc=c.get(v_binding_64.get(),S("type"))?;let start=if c.eq(disc,S("off")){0}else if c.eq(disc,S("mouse")){1}else if c.eq(disc,S("doubleClick")){2}else if c.eq(disc,S("keyboard")){3}else if c.eq(disc,S("consumer")){4}else if c.eq(disc,S("dpi")){5}else if c.eq(disc,S("dpiLock")){6}else if c.eq(disc,S("profileCycle")){7}else if c.eq(disc,S("pollingRateCycle")){8}else if c.eq(disc,S("lodCycle")){9}else if c.eq(disc,S("macro")){10}else {11};if start<=0 {return Ok(c.obj(&[(S("actionType"),c.get(c.load("m_wlmouse_beast_x_v2",super::m_wlmouse_beast_x_v2::init,"WLMOUSE_BUTTON_ACTION_TYPE")?,S("off"))?),
(S("data"),c.list(&[]))]));}
if start<=1 {return Ok(c.obj(&[(S("actionType"),c.get(c.load("m_wlmouse_beast_x_v2",super::m_wlmouse_beast_x_v2::init,"WLMOUSE_BUTTON_ACTION_TYPE")?,S("mouseButton"))?),
(S("data"),c.list(&[c.get(c.load("m_wlmouse_beast_x_v2",super::m_wlmouse_beast_x_v2::init,"MOUSE_BUTTON_TO_CODE")?,c.get(v_binding_64.get(),S("button"))?)?]))]));}
if start<=2 {{
let v_btn_66=Cell::new(U);
let v_count_67=Cell::new(U);
let v_interval_68=Cell::new(U);
store(&v_btn_66,{let left=c.get(v_binding_64.get(),S("button"))?;if left.nil(){c.get(c.load("m_wlmouse_beast_x_v2",super::m_wlmouse_beast_x_v2::init,"WLMOUSE_BUTTON_ID")?,S("Left"))?}else{left}});
store(&v_count_67,{let left=c.get(v_binding_64.get(),S("count"))?;if left.nil(){D(2.0)}else{left}});
store(&v_interval_68,{let left=c.get(v_binding_64.get(),S("intervalMs"))?;if left.nil(){D(100.0)}else{left}});
return Ok(c.obj(&[(S("actionType"),c.get(c.load("m_wlmouse_beast_x_v2",super::m_wlmouse_beast_x_v2::init,"WLMOUSE_BUTTON_ACTION_TYPE")?,S("doubleClick"))?),
(S("data"),c.list(&[D(1.0),v_btn_66.get(),v_count_67.get(),D((c.int(D((c.int(v_interval_68.get())>>(c.int(D(8.0))&31))as f64))&c.int(D(255.0)))as f64),D((c.int(v_interval_68.get())&c.int(D(255.0)))as f64)]))]));
}}
if start<=3 {return Ok(c.obj(&[(S("actionType"),c.get(c.load("m_wlmouse_beast_x_v2",super::m_wlmouse_beast_x_v2::init,"WLMOUSE_BUTTON_ACTION_TYPE")?,S("keyboard"))?),
(S("data"),c.list(&[D((c.int(c.get(v_binding_64.get(),S("modifiers"))?)&c.int(D(255.0)))as f64),D((c.int(c.get(v_binding_64.get(),S("keyCode"))?)&c.int(D(255.0)))as f64)]))]));}
if start<=4 {return Ok(c.obj(&[(S("actionType"),c.get(c.load("m_wlmouse_beast_x_v2",super::m_wlmouse_beast_x_v2::init,"WLMOUSE_BUTTON_ACTION_TYPE")?,S("consumer"))?),
(S("data"),c.list(&[D((c.int(D((c.int(c.get(v_binding_64.get(),S("usage"))?)>>(c.int(D(8.0))&31))as f64))&c.int(D(255.0)))as f64),D((c.int(c.get(v_binding_64.get(),S("usage"))?)&c.int(D(255.0)))as f64)]))]));}
if start<=5 {{
let v_sub_69=Cell::new(U);
store(&v_sub_69,{if c.truth(B(c.eq(c.get(v_binding_64.get(),S("action"))?,S("up")))){c.get(c.load("m_wlmouse_beast_x_v2",super::m_wlmouse_beast_x_v2::init,"WLMOUSE_DPI_ACTION")?,S("up"))?}else{{if c.truth(B(c.eq(c.get(v_binding_64.get(),S("action"))?,S("down")))){c.get(c.load("m_wlmouse_beast_x_v2",super::m_wlmouse_beast_x_v2::init,"WLMOUSE_DPI_ACTION")?,S("down"))?}else{{if c.truth(B(c.eq(c.get(v_binding_64.get(),S("action"))?,S("cycleDown")))){c.get(c.load("m_wlmouse_beast_x_v2",super::m_wlmouse_beast_x_v2::init,"WLMOUSE_DPI_ACTION")?,S("cycleDown"))?}else{c.get(c.load("m_wlmouse_beast_x_v2",super::m_wlmouse_beast_x_v2::init,"WLMOUSE_DPI_ACTION")?,S("cycleUp"))?}}}}}});
return Ok(c.obj(&[(S("actionType"),c.get(c.load("m_wlmouse_beast_x_v2",super::m_wlmouse_beast_x_v2::init,"WLMOUSE_BUTTON_ACTION_TYPE")?,S("dpi"))?),
(S("data"),c.list(&[v_sub_69.get()]))]));
}}
if start<=6 {{
let v_y_70=Cell::new(U);
store(&v_y_70,{let left=c.get(v_binding_64.get(),S("dpiY"))?;if left.nil(){c.get(v_binding_64.get(),S("dpi"))?}else{left}});
return Ok(c.obj(&[(S("actionType"),c.get(c.load("m_wlmouse_beast_x_v2",super::m_wlmouse_beast_x_v2::init,"WLMOUSE_BUTTON_ACTION_TYPE")?,S("dpi"))?),
(S("data"),c.list(&[c.get(c.load("m_wlmouse_beast_x_v2",super::m_wlmouse_beast_x_v2::init,"WLMOUSE_DPI_ACTION")?,S("lock"))?,D((c.int(D((c.int(c.get(v_binding_64.get(),S("dpi"))?)>>(c.int(D(8.0))&31))as f64))&c.int(D(255.0)))as f64),D((c.int(c.get(v_binding_64.get(),S("dpi"))?)&c.int(D(255.0)))as f64),D((c.int(D((c.int(v_y_70.get())>>(c.int(D(8.0))&31))as f64))&c.int(D(255.0)))as f64),D((c.int(v_y_70.get())&c.int(D(255.0)))as f64)]))]));
}}
if start<=7 {return Ok(c.obj(&[(S("actionType"),c.get(c.load("m_wlmouse_beast_x_v2",super::m_wlmouse_beast_x_v2::init,"WLMOUSE_BUTTON_ACTION_TYPE")?,S("profile"))?),
(S("data"),c.list(&[D(3.0)]))]));}
if start<=8 {return Ok(c.obj(&[(S("actionType"),c.get(c.load("m_wlmouse_beast_x_v2",super::m_wlmouse_beast_x_v2::init,"WLMOUSE_BUTTON_ACTION_TYPE")?,S("pollingRate"))?),
(S("data"),c.list(&[D(3.0)]))]));}
if start<=9 {return Ok(c.obj(&[(S("actionType"),c.get(c.load("m_wlmouse_beast_x_v2",super::m_wlmouse_beast_x_v2::init,"WLMOUSE_BUTTON_ACTION_TYPE")?,S("lod"))?),
(S("data"),c.list(&[D(3.0)]))]));}
if start<=10 {{
let v_idHi_71=Cell::new(U);
let v_idLo_72=Cell::new(U);
store(&v_idHi_71,D((c.int(D((c.int(c.get(v_binding_64.get(),S("macroId"))?)>>(c.int(D(8.0))&31))as f64))&c.int(D(255.0)))as f64));
store(&v_idLo_72,D((c.int(c.get(v_binding_64.get(),S("macroId"))?)&c.int(D(255.0)))as f64));
if c.truth(B(c.eq(c.get(v_binding_64.get(),S("mode"))?,S("times")))){{

return Ok(c.obj(&[(S("actionType"),c.get(c.load("m_wlmouse_beast_x_v2",super::m_wlmouse_beast_x_v2::init,"WLMOUSE_BUTTON_ACTION_TYPE")?,S("macroTimes"))?),
(S("data"),c.list(&[v_idHi_71.get(),v_idLo_72.get(),c.method(c.global("Math"),S("min"),&[D(255.0),c.method(c.global("Math"),S("max"),&[D(1.0),c.method(c.global("Math"),S("round"),&[{let left=c.get(v_binding_64.get(),S("times"))?;if left.nil(){D(1.0)}else{left}}])?])?])?]))]));
}}
return Ok(c.obj(&[(S("actionType"),{if c.truth(B(c.eq(c.get(v_binding_64.get(),S("mode"))?,S("toggle")))){c.get(c.load("m_wlmouse_beast_x_v2",super::m_wlmouse_beast_x_v2::init,"WLMOUSE_BUTTON_ACTION_TYPE")?,S("macroToggle"))?}else{c.get(c.load("m_wlmouse_beast_x_v2",super::m_wlmouse_beast_x_v2::init,"WLMOUSE_BUTTON_ACTION_TYPE")?,S("macroHold"))?}}),
(S("data"),c.list(&[v_idHi_71.get(),v_idLo_72.get()]))]));
}}}
}
Ok(U)
}
// wlmouseDecodeButtonBinding @ 397
fn v_wlmouseDecodeButtonBinding_73(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_payload_74=Cell::new(U);
store(&v_payload_74,arg(args,0));
{
let v_actionType_75=Cell::new(U);
let v_data_76=Cell::new(U);
if c.truth({let left=B(!c.truth(v_payload_74.get()));if !c.truth(left){B(c.cmp(c.get(v_payload_74.get(),S("length"))?,D(5.0))<0.0)}else{left}}){return Ok(Null);}
store(&v_actionType_75,c.get(v_payload_74.get(),D(3.0))?);
store(&v_data_76,c.method(v_payload_74.get(),S("subarray"),&[D(5.0)])?);
'v_switch_77:{let disc=v_actionType_75.get();let start=if c.eq(disc,c.get(c.load("m_wlmouse_beast_x_v2",super::m_wlmouse_beast_x_v2::init,"WLMOUSE_BUTTON_ACTION_TYPE")?,S("off"))?){0}else if c.eq(disc,c.get(c.load("m_wlmouse_beast_x_v2",super::m_wlmouse_beast_x_v2::init,"WLMOUSE_BUTTON_ACTION_TYPE")?,S("mouseButton"))?){1}else if c.eq(disc,c.get(c.load("m_wlmouse_beast_x_v2",super::m_wlmouse_beast_x_v2::init,"WLMOUSE_BUTTON_ACTION_TYPE")?,S("doubleClick"))?){2}else if c.eq(disc,c.get(c.load("m_wlmouse_beast_x_v2",super::m_wlmouse_beast_x_v2::init,"WLMOUSE_BUTTON_ACTION_TYPE")?,S("keyboard"))?){3}else if c.eq(disc,c.get(c.load("m_wlmouse_beast_x_v2",super::m_wlmouse_beast_x_v2::init,"WLMOUSE_BUTTON_ACTION_TYPE")?,S("consumer"))?){4}else if c.eq(disc,c.get(c.load("m_wlmouse_beast_x_v2",super::m_wlmouse_beast_x_v2::init,"WLMOUSE_BUTTON_ACTION_TYPE")?,S("dpi"))?){5}else if c.eq(disc,c.get(c.load("m_wlmouse_beast_x_v2",super::m_wlmouse_beast_x_v2::init,"WLMOUSE_BUTTON_ACTION_TYPE")?,S("profile"))?){6}else if c.eq(disc,c.get(c.load("m_wlmouse_beast_x_v2",super::m_wlmouse_beast_x_v2::init,"WLMOUSE_BUTTON_ACTION_TYPE")?,S("pollingRate"))?){7}else if c.eq(disc,c.get(c.load("m_wlmouse_beast_x_v2",super::m_wlmouse_beast_x_v2::init,"WLMOUSE_BUTTON_ACTION_TYPE")?,S("lod"))?){8}else if c.eq(disc,c.get(c.load("m_wlmouse_beast_x_v2",super::m_wlmouse_beast_x_v2::init,"WLMOUSE_BUTTON_ACTION_TYPE")?,S("macroTimes"))?){9}else if c.eq(disc,c.get(c.load("m_wlmouse_beast_x_v2",super::m_wlmouse_beast_x_v2::init,"WLMOUSE_BUTTON_ACTION_TYPE")?,S("macroToggle"))?){10}else if c.eq(disc,c.get(c.load("m_wlmouse_beast_x_v2",super::m_wlmouse_beast_x_v2::init,"WLMOUSE_BUTTON_ACTION_TYPE")?,S("macroHold"))?){11}else {12};if start<=0 {return Ok(c.obj(&[(S("type"),S("off"))]));}
if start<=1 {{
let v_button_78=Cell::new(U);
store(&v_button_78,c.get(c.load("m_wlmouse_beast_x_v2",super::m_wlmouse_beast_x_v2::init,"CODE_TO_MOUSE_BUTTON")?,c.get(v_data_76.get(),D(0.0))?)?);
return Ok({if c.truth(v_button_78.get()){c.obj(&[(S("type"),S("mouse")),
(S("button"),v_button_78.get())])}else{Null}});
}}
if start<=2 {return Ok(c.obj(&[(S("type"),S("doubleClick")),
(S("button"),{let left=c.get(v_data_76.get(),D(1.0))?;if left.nil(){c.get(c.load("m_wlmouse_beast_x_v2",super::m_wlmouse_beast_x_v2::init,"WLMOUSE_BUTTON_ID")?,S("Left"))?}else{left}}),
(S("count"),{let left=c.get(v_data_76.get(),D(2.0))?;if left.nil(){D(2.0)}else{left}}),
(S("intervalMs"),D((c.int(D((c.int({let left=c.get(v_data_76.get(),D(3.0))?;if left.nil(){D(0.0)}else{left}})<<(c.int(D(8.0))&31))as f64))|c.int({let left=c.get(v_data_76.get(),D(4.0))?;if left.nil(){D(100.0)}else{left}}))as f64))]));}
if start<=3 {return Ok(c.obj(&[(S("type"),S("keyboard")),
(S("modifiers"),{let left=c.get(v_data_76.get(),D(0.0))?;if left.nil(){D(0.0)}else{left}}),
(S("keyCode"),{let left=c.get(v_data_76.get(),D(1.0))?;if left.nil(){D(0.0)}else{left}})]));}
if start<=4 {return Ok(c.obj(&[(S("type"),S("consumer")),
(S("usage"),D((c.int(D((c.int({let left=c.get(v_data_76.get(),D(0.0))?;if left.nil(){D(0.0)}else{left}})<<(c.int(D(8.0))&31))as f64))|c.int({let left=c.get(v_data_76.get(),D(1.0))?;if left.nil(){D(0.0)}else{left}}))as f64))]));}
if start<=5 {{
let v_sub_79=Cell::new(U);
store(&v_sub_79,c.get(v_data_76.get(),D(0.0))?);
if c.truth(B(c.eq(v_sub_79.get(),c.get(c.load("m_wlmouse_beast_x_v2",super::m_wlmouse_beast_x_v2::init,"WLMOUSE_DPI_ACTION")?,S("up"))?))){return Ok(c.obj(&[(S("type"),S("dpi")),
(S("action"),S("up"))]));}
if c.truth(B(c.eq(v_sub_79.get(),c.get(c.load("m_wlmouse_beast_x_v2",super::m_wlmouse_beast_x_v2::init,"WLMOUSE_DPI_ACTION")?,S("down"))?))){return Ok(c.obj(&[(S("type"),S("dpi")),
(S("action"),S("down"))]));}
if c.truth(B(c.eq(v_sub_79.get(),c.get(c.load("m_wlmouse_beast_x_v2",super::m_wlmouse_beast_x_v2::init,"WLMOUSE_DPI_ACTION")?,S("cycleDown"))?))){return Ok(c.obj(&[(S("type"),S("dpi")),
(S("action"),S("cycleDown"))]));}
if c.truth(B(c.eq(v_sub_79.get(),c.get(c.load("m_wlmouse_beast_x_v2",super::m_wlmouse_beast_x_v2::init,"WLMOUSE_DPI_ACTION")?,S("lock"))?))){{

return Ok(c.obj(&[(S("type"),S("dpiLock")),
(S("dpi"),D((c.int(D((c.int({let left=c.get(v_data_76.get(),D(1.0))?;if left.nil(){D(0.0)}else{left}})<<(c.int(D(8.0))&31))as f64))|c.int({let left=c.get(v_data_76.get(),D(2.0))?;if left.nil(){D(0.0)}else{left}}))as f64)),
(S("dpiY"),D((c.int(D((c.int({let left=c.get(v_data_76.get(),D(3.0))?;if left.nil(){D(0.0)}else{left}})<<(c.int(D(8.0))&31))as f64))|c.int({let left=c.get(v_data_76.get(),D(4.0))?;if left.nil(){D(0.0)}else{left}}))as f64))]));
}}
return Ok(c.obj(&[(S("type"),S("dpi")),
(S("action"),S("cycleUp"))]));
}}
if start<=6 {return Ok(c.obj(&[(S("type"),S("profileCycle"))]));}
if start<=7 {return Ok(c.obj(&[(S("type"),S("pollingRateCycle"))]));}
if start<=8 {return Ok(c.obj(&[(S("type"),S("lodCycle"))]));}
if start<=9 {return Ok(c.obj(&[(S("type"),S("macro")),
(S("mode"),S("times")),
(S("macroId"),D((c.int(D((c.int({let left=c.get(v_data_76.get(),D(0.0))?;if left.nil(){D(0.0)}else{left}})<<(c.int(D(8.0))&31))as f64))|c.int({let left=c.get(v_data_76.get(),D(1.0))?;if left.nil(){D(0.0)}else{left}}))as f64)),
(S("times"),{let left=c.get(v_data_76.get(),D(2.0))?;if left.nil(){D(1.0)}else{left}})]));}
if start<=10 {return Ok(c.obj(&[(S("type"),S("macro")),
(S("mode"),S("toggle")),
(S("macroId"),D((c.int(D((c.int({let left=c.get(v_data_76.get(),D(0.0))?;if left.nil(){D(0.0)}else{left}})<<(c.int(D(8.0))&31))as f64))|c.int({let left=c.get(v_data_76.get(),D(1.0))?;if left.nil(){D(0.0)}else{left}}))as f64))]));}
if start<=11 {return Ok(c.obj(&[(S("type"),S("macro")),
(S("mode"),S("hold")),
(S("macroId"),D((c.int(D((c.int({let left=c.get(v_data_76.get(),D(0.0))?;if left.nil(){D(0.0)}else{left}})<<(c.int(D(8.0))&31))as f64))|c.int({let left=c.get(v_data_76.get(),D(1.0))?;if left.nil(){D(0.0)}else{left}}))as f64))]));}
if start<=12 {return Ok(Null);}}
}
Ok(U)
}
// callback @ 467
fn v_callback_83(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_label_81=caps[0];
let v_name_84=Cell::new(U);
let v_v_85=arg(args,0);store(&v_name_84,c.get(v_v_85,D(0.0))?);
Ok(B(c.eq(v_name_84.get(),c.val(v_label_81))))
}
// wlmouseLabelToBinding @ 466
fn v_wlmouseLabelToBinding_80(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_label_81=c.slot(U);
c.assign(v_label_81,arg(args,0));
{

return Ok({let left='v_opt_82: {c.get({let optional=c.method(c.load("m_wlmouse_beast_x_v2",super::m_wlmouse_beast_x_v2::init,"LABEL_TO_BINDING")?,S("find"),&[c.func(v_callback_83,false,Some(this),&[v_label_81])])?;if optional.nil(){break 'v_opt_82 U;}optional},D(1.0))?};if left.nil(){Null}else{left}});
}
Ok(U)
}
// wlmouseBindingToLabel @ 469
fn v_wlmouseBindingToLabel_86(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_binding_87=Cell::new(U);
store(&v_binding_87,arg(args,0));
{

if c.truth(B(!c.truth(v_binding_87.get()))){return Ok(Null);}
if c.truth(B(c.eq(c.get(v_binding_87.get(),S("type"))?,S("off")))){return Ok(S("Disabled"));}
if c.truth(B(c.eq(c.get(v_binding_87.get(),S("type"))?,S("mouse")))){{

if c.truth(B(c.eq(c.get(v_binding_87.get(),S("button"))?,S("Left")))){return Ok(S("Left Click"));}
if c.truth(B(c.eq(c.get(v_binding_87.get(),S("button"))?,S("Right")))){return Ok(S("Right Click"));}
if c.truth(B(c.eq(c.get(v_binding_87.get(),S("button"))?,S("Middle")))){return Ok(S("Middle Click"));}
return Ok(c.get(v_binding_87.get(),S("button"))?);
}}
if c.truth(B(c.eq(c.get(v_binding_87.get(),S("type"))?,S("doubleClick")))){return Ok(S("Double Click"));}
if c.truth(B(c.eq(c.get(v_binding_87.get(),S("type"))?,S("dpi")))){{

if c.truth(B(c.eq(c.get(v_binding_87.get(),S("action"))?,S("up")))){return Ok(S("DPI Up"));}
if c.truth(B(c.eq(c.get(v_binding_87.get(),S("action"))?,S("down")))){return Ok(S("DPI Down"));}
return Ok(S("DPI Cycle"));
}}
if c.truth(B(c.eq(c.get(v_binding_87.get(),S("type"))?,S("profileCycle")))){return Ok(S("Profile Cycle"));}
if c.truth(B(c.eq(c.get(v_binding_87.get(),S("type"))?,S("pollingRateCycle")))){return Ok(S("Polling Rate Cycle"));}
if c.truth(B(c.eq(c.get(v_binding_87.get(),S("type"))?,S("lodCycle")))){return Ok(S("LOD Cycle"));}
if c.truth(B(c.eq(c.get(v_binding_87.get(),S("type"))?,S("consumer")))){{

{'v_loop_88: for elem in c.items(c.load("m_wlmouse_beast_x_v2",super::m_wlmouse_beast_x_v2::init,"LABEL_TO_BINDING")?)?{c.step()?;let v_label_89=Cell::new(U);
let v_candidate_90=Cell::new(U);let v_v_91=elem;store(&v_label_89,c.get(v_v_91,D(0.0))?);store(&v_candidate_90,c.get(v_v_91,D(1.0))?);'v_loop_88_next: {{

if c.truth({let left=B(c.eq(c.get(v_candidate_90.get(),S("type"))?,S("consumer")));if c.truth(left){B(c.eq(c.get(v_candidate_90.get(),S("usage"))?,c.get(v_binding_87.get(),S("usage"))?))}else{left}}){return Ok(v_label_89.get());}
}}}}
}}
return Ok(Null);
}
Ok(U)
}
// wlmouseEncodeMacroEvents @ 520
fn v_wlmouseEncodeMacroEvents_92(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_events_93=Cell::new(U);
store(&v_events_93,arg(args,0));
{
let v_bytes_94=Cell::new(U);
let v_mouseMask_95=Cell::new(U);
store(&v_bytes_94,c.list(&[]));
store(&v_mouseMask_95,D(0.0));
{'v_loop_96: for elem in c.items(v_events_93.get())?{c.step()?;let v_event_97=Cell::new(U);store(&v_event_97,elem);'v_loop_96_next: {{

'v_switch_98:{let disc=c.get(v_event_97.get(),S("type"))?;let start=if c.eq(disc,S("keyDown")){0}else if c.eq(disc,S("keyUp")){1}else if c.eq(disc,S("mouseDown")){2}else if c.eq(disc,S("mouseUp")){3}else if c.eq(disc,S("scroll")){4}else if c.eq(disc,S("delay")){5}else {6};if start<=0 {let _=c.method(v_bytes_94.get(),S("push"),&[{if c.truth(c.get(v_event_97.get(),S("modifier"))?){D(9.0)}else{D(2.0)}},D((c.int(c.get(v_event_97.get(),S("keyCode"))?)&c.int(D(255.0)))as f64)])?;
break 'v_switch_98;}
if start<=1 {let _=c.method(v_bytes_94.get(),S("push"),&[{if c.truth(c.get(v_event_97.get(),S("modifier"))?){D(10.0)}else{D(3.0)}},D((c.int(c.get(v_event_97.get(),S("keyCode"))?)&c.int(D(255.0)))as f64)])?;
break 'v_switch_98;}
if start<=2 {let _={let old=v_mouseMask_95.get();let new=D((c.int(old)|c.int(c.get(c.load("m_wlmouse_beast_x_v2",super::m_wlmouse_beast_x_v2::init,"MACRO_MOUSE_BIT")?,c.get(v_event_97.get(),S("button"))?)?))as f64);store(&v_mouseMask_95,new);new};
let _=c.method(v_bytes_94.get(),S("push"),&[D(1.0),D((c.int(v_mouseMask_95.get())&c.int(D(255.0)))as f64)])?;
break 'v_switch_98;}
if start<=3 {let _={let old=v_mouseMask_95.get();let new=D((c.int(old)&c.int(D((!c.int(c.get(c.load("m_wlmouse_beast_x_v2",super::m_wlmouse_beast_x_v2::init,"MACRO_MOUSE_BIT")?,c.get(v_event_97.get(),S("button"))?)?))as f64)))as f64);store(&v_mouseMask_95,new);new};
let _=c.method(v_bytes_94.get(),S("push"),&[D(1.0),D((c.int(v_mouseMask_95.get())&c.int(D(255.0)))as f64)])?;
break 'v_switch_98;}
if start<=4 {let _=c.method(v_bytes_94.get(),S("push"),&[D(16.0),{if c.truth(B(c.eq(c.get(v_event_97.get(),S("direction"))?,S("down")))){D(255.0)}else{D(1.0)}}])?;
break 'v_switch_98;}
if start<=5 {{
let v_ms_99=Cell::new(U);
store(&v_ms_99,c.method(c.global("Math"),S("max"),&[D(0.0),c.method(c.global("Math"),S("round"),&[c.get(v_event_97.get(),S("ms"))?])?])?);
if c.truth(B(c.cmp(v_ms_99.get(),D(255.0))<=0.0)){{

let _=c.method(v_bytes_94.get(),S("push"),&[D(32.0),v_ms_99.get()])?;
}}else{if c.truth(B(c.cmp(v_ms_99.get(),D(65535.0))<=0.0)){{

let _=c.method(v_bytes_94.get(),S("push"),&[D(33.0),D((c.int(D((c.int(v_ms_99.get())>>(c.int(D(8.0))&31))as f64))&c.int(D(255.0)))as f64),D((c.int(v_ms_99.get())&c.int(D(255.0)))as f64)])?;
}}else{if c.truth(B(c.cmp(v_ms_99.get(),D(16777215.0))<=0.0)){{

let _=c.method(v_bytes_94.get(),S("push"),&[D(34.0),D((c.int(D((c.int(v_ms_99.get())>>(c.int(D(16.0))&31))as f64))&c.int(D(255.0)))as f64),D((c.int(D((c.int(v_ms_99.get())>>(c.int(D(8.0))&31))as f64))&c.int(D(255.0)))as f64),D((c.int(v_ms_99.get())&c.int(D(255.0)))as f64)])?;
}}else{{

let _=c.method(v_bytes_94.get(),S("push"),&[D(35.0),D((c.int(D(((c.int(v_ms_99.get())as u32)>>(c.int(D(24.0))&31))as f64))&c.int(D(255.0)))as f64),D((c.int(D((c.int(v_ms_99.get())>>(c.int(D(16.0))&31))as f64))&c.int(D(255.0)))as f64),D((c.int(D((c.int(v_ms_99.get())>>(c.int(D(8.0))&31))as f64))&c.int(D(255.0)))as f64),D((c.int(v_ms_99.get())&c.int(D(255.0)))as f64)])?;
}}}}
break 'v_switch_98;
}}}
}}}}
return Ok(c.new_(c.global("Uint8Array"),&[v_bytes_94.get()])?);
}
Ok(U)
}
// wlmouseDecodeMacroEvents @ 562
fn v_wlmouseDecodeMacroEvents_100(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_data_101=Cell::new(U);
store(&v_data_101,arg(args,0));
{
let v_events_102=Cell::new(U);
let v_mouseMask_103=Cell::new(U);
let v_offset_104=Cell::new(U);
store(&v_events_102,c.list(&[]));
store(&v_mouseMask_103,D(0.0));
store(&v_offset_104,D(0.0));
{'v_loop_105: while c.truth(B(c.cmp(v_offset_104.get(),c.get(v_data_101.get(),S("length"))?)<0.0)){c.step()?;'v_loop_105_next: {{
let v_opcode_106=Cell::new(U);
store(&v_opcode_106,c.get(v_data_101.get(),v_offset_104.get())?);
if c.truth({let left=B(c.eq(v_opcode_106.get(),D(2.0)));if c.truth(left){B(c.cmp(c.add(v_offset_104.get(),D(1.0)),c.get(v_data_101.get(),S("length"))?)<0.0)}else{left}}){{

let _=c.method(v_events_102.get(),S("push"),&[c.obj(&[(S("type"),S("keyDown")),
(S("keyCode"),c.get(v_data_101.get(),c.add(v_offset_104.get(),D(1.0)))?)])])?;
let _={let old=v_offset_104.get();let new=c.add(old,D(2.0));store(&v_offset_104,new);new};
}}else{if c.truth({let left=B(c.eq(v_opcode_106.get(),D(3.0)));if c.truth(left){B(c.cmp(c.add(v_offset_104.get(),D(1.0)),c.get(v_data_101.get(),S("length"))?)<0.0)}else{left}}){{

let _=c.method(v_events_102.get(),S("push"),&[c.obj(&[(S("type"),S("keyUp")),
(S("keyCode"),c.get(v_data_101.get(),c.add(v_offset_104.get(),D(1.0)))?)])])?;
let _={let old=v_offset_104.get();let new=c.add(old,D(2.0));store(&v_offset_104,new);new};
}}else{if c.truth({let left=B(c.eq(v_opcode_106.get(),D(9.0)));if c.truth(left){B(c.cmp(c.add(v_offset_104.get(),D(1.0)),c.get(v_data_101.get(),S("length"))?)<0.0)}else{left}}){{

let _=c.method(v_events_102.get(),S("push"),&[c.obj(&[(S("type"),S("keyDown")),
(S("keyCode"),c.get(v_data_101.get(),c.add(v_offset_104.get(),D(1.0)))?),
(S("modifier"),B(true))])])?;
let _={let old=v_offset_104.get();let new=c.add(old,D(2.0));store(&v_offset_104,new);new};
}}else{if c.truth({let left=B(c.eq(v_opcode_106.get(),D(10.0)));if c.truth(left){B(c.cmp(c.add(v_offset_104.get(),D(1.0)),c.get(v_data_101.get(),S("length"))?)<0.0)}else{left}}){{

let _=c.method(v_events_102.get(),S("push"),&[c.obj(&[(S("type"),S("keyUp")),
(S("keyCode"),c.get(v_data_101.get(),c.add(v_offset_104.get(),D(1.0)))?),
(S("modifier"),B(true))])])?;
let _={let old=v_offset_104.get();let new=c.add(old,D(2.0));store(&v_offset_104,new);new};
}}else{if c.truth({let left=B(c.eq(v_opcode_106.get(),D(16.0)));if c.truth(left){B(c.cmp(c.add(v_offset_104.get(),D(1.0)),c.get(v_data_101.get(),S("length"))?)<0.0)}else{left}}){{

let _=c.method(v_events_102.get(),S("push"),&[c.obj(&[(S("type"),S("scroll")),
(S("direction"),{if c.truth(B(c.eq(c.get(v_data_101.get(),c.add(v_offset_104.get(),D(1.0)))?,D(255.0)))){S("down")}else{S("up")}})])])?;
let _={let old=v_offset_104.get();let new=c.add(old,D(2.0));store(&v_offset_104,new);new};
}}else{if c.truth({let left=B(c.eq(v_opcode_106.get(),D(1.0)));if c.truth(left){B(c.cmp(c.add(v_offset_104.get(),D(1.0)),c.get(v_data_101.get(),S("length"))?)<0.0)}else{left}}){{
let v_nextMask_107=Cell::new(U);
let v_changed_108=Cell::new(U);
store(&v_nextMask_107,c.get(v_data_101.get(),c.add(v_offset_104.get(),D(1.0)))?);
store(&v_changed_108,D((c.int(v_nextMask_107.get())^c.int(v_mouseMask_103.get()))as f64));
{'v_loop_109: for elem in c.items(c.load("m_wlmouse_beast_x_v2",super::m_wlmouse_beast_x_v2::init,"MACRO_BIT_TO_MOUSE")?)?{c.step()?;let v_bit_110=Cell::new(U);
let v_button_111=Cell::new(U);let v_v_112=elem;store(&v_bit_110,c.get(v_v_112,D(0.0))?);store(&v_button_111,c.get(v_v_112,D(1.0))?);'v_loop_109_next: {{

if c.truth(B(c.eq(D((c.int(v_changed_108.get())&c.int(v_bit_110.get()))as f64),D(0.0)))){break 'v_loop_109_next;}
let _=c.method(v_events_102.get(),S("push"),&[c.obj(&[(S("type"),{if c.truth(B(!c.eq(D((c.int(v_nextMask_107.get())&c.int(v_bit_110.get()))as f64),D(0.0)))){S("mouseDown")}else{S("mouseUp")}}),
(S("button"),v_button_111.get())])])?;
}}}}
let _={store(&v_mouseMask_103,v_nextMask_107.get())};
let _={let old=v_offset_104.get();let new=c.add(old,D(2.0));store(&v_offset_104,new);new};
}}else{if c.truth({let left=B(c.eq(v_opcode_106.get(),D(32.0)));if c.truth(left){B(c.cmp(c.add(v_offset_104.get(),D(1.0)),c.get(v_data_101.get(),S("length"))?)<0.0)}else{left}}){{

let _=c.method(v_events_102.get(),S("push"),&[c.obj(&[(S("type"),S("delay")),
(S("ms"),c.get(v_data_101.get(),c.add(v_offset_104.get(),D(1.0)))?)])])?;
let _={let old=v_offset_104.get();let new=c.add(old,D(2.0));store(&v_offset_104,new);new};
}}else{if c.truth({let left=B(c.eq(v_opcode_106.get(),D(33.0)));if c.truth(left){B(c.cmp(c.add(v_offset_104.get(),D(2.0)),c.get(v_data_101.get(),S("length"))?)<0.0)}else{left}}){{

let _=c.method(v_events_102.get(),S("push"),&[c.obj(&[(S("type"),S("delay")),
(S("ms"),D((c.int(D((c.int(c.get(v_data_101.get(),c.add(v_offset_104.get(),D(1.0)))?)<<(c.int(D(8.0))&31))as f64))|c.int(c.get(v_data_101.get(),c.add(v_offset_104.get(),D(2.0)))?))as f64))])])?;
let _={let old=v_offset_104.get();let new=c.add(old,D(3.0));store(&v_offset_104,new);new};
}}else{if c.truth({let left=B(c.eq(v_opcode_106.get(),D(34.0)));if c.truth(left){B(c.cmp(c.add(v_offset_104.get(),D(3.0)),c.get(v_data_101.get(),S("length"))?)<0.0)}else{left}}){{

let _=c.method(v_events_102.get(),S("push"),&[c.obj(&[(S("type"),S("delay")),
(S("ms"),D((c.int(D((c.int(D((c.int(c.get(v_data_101.get(),c.add(v_offset_104.get(),D(1.0)))?)<<(c.int(D(16.0))&31))as f64))|c.int(D((c.int(c.get(v_data_101.get(),c.add(v_offset_104.get(),D(2.0)))?)<<(c.int(D(8.0))&31))as f64)))as f64))|c.int(c.get(v_data_101.get(),c.add(v_offset_104.get(),D(3.0)))?))as f64))])])?;
let _={let old=v_offset_104.get();let new=c.add(old,D(4.0));store(&v_offset_104,new);new};
}}else{if c.truth({let left=B(c.eq(v_opcode_106.get(),D(35.0)));if c.truth(left){B(c.cmp(c.add(v_offset_104.get(),D(4.0)),c.get(v_data_101.get(),S("length"))?)<0.0)}else{left}}){{

let _=c.method(v_events_102.get(),S("push"),&[c.obj(&[(S("type"),S("delay")),
(S("ms"),c.add(c.add(c.add(D(((c.int(D((c.int(c.get(v_data_101.get(),c.add(v_offset_104.get(),D(1.0)))?)<<(c.int(D(24.0))&31))as f64))as u32)>>(c.int(D(0.0))&31))as f64),D((c.int(c.get(v_data_101.get(),c.add(v_offset_104.get(),D(2.0)))?)<<(c.int(D(16.0))&31))as f64)),D((c.int(c.get(v_data_101.get(),c.add(v_offset_104.get(),D(3.0)))?)<<(c.int(D(8.0))&31))as f64)),c.get(v_data_101.get(),c.add(v_offset_104.get(),D(4.0)))?))])])?;
let _={let old=v_offset_104.get();let new=c.add(old,D(5.0));store(&v_offset_104,new);new};
}}else{{

break 'v_loop_105;
}}}}}}}}}}}
}}}}
return Ok(v_events_102.get());
}
Ok(U)
}
// wlmouseDecodeDongleDefaultScreen @ 632
fn v_wlmouseDecodeDongleDefaultScreen_113(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_code_114=Cell::new(U);
store(&v_code_114,arg(args,0));
{

if c.truth(B(c.eq(v_code_114.get(),D(2.0)))){return Ok(S("usb-monitor"));}
if c.truth(B(c.eq(v_code_114.get(),D(3.0)))){return Ok(S("media"));}
return Ok(S("mouse-stats"));
}
Ok(U)
}
// wlmouseDetectImageFormat @ 645
fn v_wlmouseDetectImageFormat_115(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_data_116=Cell::new(U);
let v_mimeType_117=Cell::new(U);
store(&v_data_116,arg(args,0));
store(&v_mimeType_117,arg(args,1));
{

if c.truth({let left=B(c.eq(v_mimeType_117.get(),S("image/gif")));if !c.truth(left){{let left={let left={let left=B(c.cmp(c.get(v_data_116.get(),S("length"))?,D(3.0))>=0.0);if c.truth(left){B(c.eq(c.get(v_data_116.get(),D(0.0))?,D(71.0)))}else{left}};if c.truth(left){B(c.eq(c.get(v_data_116.get(),D(1.0))?,D(73.0)))}else{left}};if c.truth(left){B(c.eq(c.get(v_data_116.get(),D(2.0))?,D(70.0)))}else{left}}}else{left}}){{

return Ok(S("gif"));
}}
if c.truth({let left=B(c.eq(v_mimeType_117.get(),S("image/jpeg")));if !c.truth(left){{let left={let left=B(c.cmp(c.get(v_data_116.get(),S("length"))?,D(2.0))>=0.0);if c.truth(left){B(c.eq(c.get(v_data_116.get(),D(0.0))?,D(255.0)))}else{left}};if c.truth(left){B(c.eq(c.get(v_data_116.get(),D(1.0))?,D(216.0)))}else{left}}}else{left}}){{

return Ok(S("jpeg"));
}}
if c.truth({let left=B(c.eq(v_mimeType_117.get(),S("image/png")));if !c.truth(left){{let left={let left={let left={let left=B(c.cmp(c.get(v_data_116.get(),S("length"))?,D(4.0))>=0.0);if c.truth(left){B(c.eq(c.get(v_data_116.get(),D(0.0))?,D(137.0)))}else{left}};if c.truth(left){B(c.eq(c.get(v_data_116.get(),D(1.0))?,D(80.0)))}else{left}};if c.truth(left){B(c.eq(c.get(v_data_116.get(),D(2.0))?,D(78.0)))}else{left}};if c.truth(left){B(c.eq(c.get(v_data_116.get(),D(3.0))?,D(71.0)))}else{left}}}else{left}}){{

return Ok(S("png"));
}}
return Ok(S("rgb565"));
}
Ok(U)
}
// wlmouseDecodeImageFormat @ 657
fn v_wlmouseDecodeImageFormat_118(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_code_119=Cell::new(U);
store(&v_code_119,arg(args,0));
{

if c.truth(B(c.eq(v_code_119.get(),c.get(c.load("m_wlmouse_beast_x_v2",super::m_wlmouse_beast_x_v2::init,"WLMOUSE_DONGLE_IMAGE_FORMAT")?,S("gif"))?))){return Ok(S("gif"));}
if c.truth(B(c.eq(v_code_119.get(),c.get(c.load("m_wlmouse_beast_x_v2",super::m_wlmouse_beast_x_v2::init,"WLMOUSE_DONGLE_IMAGE_FORMAT")?,S("jpeg"))?))){return Ok(S("jpeg"));}
if c.truth(B(c.eq(v_code_119.get(),c.get(c.load("m_wlmouse_beast_x_v2",super::m_wlmouse_beast_x_v2::init,"WLMOUSE_DONGLE_IMAGE_FORMAT")?,S("png"))?))){return Ok(S("png"));}
return Ok(S("rgb565"));
}
Ok(U)
}
// wlmouseEncodeDongleImagePackets @ 671
fn v_wlmouseEncodeDongleImagePackets_120(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_image_121=Cell::new(U);
let v_use512Channel_122=Cell::new(U);
store(&v_image_121,arg(args,0));
store(&v_use512Channel_122,arg(args,1));
{
let v_reportLength_123=Cell::new(U);
let v_chunkSize_124=Cell::new(U);
let v_packets_125=Cell::new(U);
let v_header_126=Cell::new(U);
let v_size_127=Cell::new(U);
store(&v_reportLength_123,{if c.truth(v_use512Channel_122.get()){D(512.0)}else{D(64.0)}});
store(&v_chunkSize_124,{if c.truth(v_use512Channel_122.get()){c.get(c.load("m_wlmouse_beast_x_v2",super::m_wlmouse_beast_x_v2::init,"WLMOUSE_BEAST_X_V2_SCREEN")?,S("uploadChunk512"))?}else{c.get(c.load("m_wlmouse_beast_x_v2",super::m_wlmouse_beast_x_v2::init,"WLMOUSE_BEAST_X_V2_SCREEN")?,S("uploadChunk64"))?}});
store(&v_packets_125,c.list(&[]));
store(&v_header_126,c.new_(c.global("Uint8Array"),&[v_reportLength_123.get()])?);
let _={let obj=v_header_126.get();let key=D(2.0);c.set(obj,key,D(0.0))?};
let _={let obj=v_header_126.get();let key=D(3.0);c.set(obj,key,D(13.0))?};
let _={let obj=v_header_126.get();let key=D(4.0);c.set(obj,key,D(5.0))?};
let _={let obj=v_header_126.get();let key=D(5.0);c.set(obj,key,D(0.0))?};
store(&v_size_127,c.get(c.get(v_image_121.get(),S("data"))?,S("length"))?);
let _={let obj=v_header_126.get();let key=D(10.0);c.set(obj,key,D((c.int(D(((c.int(v_size_127.get())as u32)>>(c.int(D(24.0))&31))as f64))&c.int(D(255.0)))as f64))?};
let _={let obj=v_header_126.get();let key=D(11.0);c.set(obj,key,D((c.int(D(((c.int(v_size_127.get())as u32)>>(c.int(D(16.0))&31))as f64))&c.int(D(255.0)))as f64))?};
let _={let obj=v_header_126.get();let key=D(12.0);c.set(obj,key,D((c.int(D(((c.int(v_size_127.get())as u32)>>(c.int(D(8.0))&31))as f64))&c.int(D(255.0)))as f64))?};
let _={let obj=v_header_126.get();let key=D(13.0);c.set(obj,key,D((c.int(v_size_127.get())&c.int(D(255.0)))as f64))?};
let _={let obj=v_header_126.get();let key=D(14.0);c.set(obj,key,D((c.int(D((c.int(c.get(v_image_121.get(),S("width"))?)>>(c.int(D(8.0))&31))as f64))&c.int(D(255.0)))as f64))?};
let _={let obj=v_header_126.get();let key=D(15.0);c.set(obj,key,D((c.int(c.get(v_image_121.get(),S("width"))?)&c.int(D(255.0)))as f64))?};
let _={let obj=v_header_126.get();let key=D(16.0);c.set(obj,key,D((c.int(D((c.int(c.get(v_image_121.get(),S("height"))?)>>(c.int(D(8.0))&31))as f64))&c.int(D(255.0)))as f64))?};
let _={let obj=v_header_126.get();let key=D(17.0);c.set(obj,key,D((c.int(c.get(v_image_121.get(),S("height"))?)&c.int(D(255.0)))as f64))?};
let _={let obj=v_header_126.get();let key=D(18.0);c.set(obj,key,c.get(c.load("m_wlmouse_beast_x_v2",super::m_wlmouse_beast_x_v2::init,"WLMOUSE_DONGLE_IMAGE_FORMAT")?,c.get(v_image_121.get(),S("format"))?)?)?};
let _=c.method(v_packets_125.get(),S("push"),&[v_header_126.get()])?;
{let v_start_129=Cell::new(U);store(&v_start_129,D(0.0));'v_loop_128: while c.truth(B(c.cmp(v_start_129.get(),v_size_127.get())<0.0)){c.step()?;'v_loop_128_next: {{
let v_chunk_130=Cell::new(U);
let v_packet_131=Cell::new(U);
let v_fileOffset_132=Cell::new(U);
store(&v_chunk_130,c.method(c.get(v_image_121.get(),S("data"))?,S("subarray"),&[v_start_129.get(),c.method(c.global("Math"),S("min"),&[c.add(v_start_129.get(),v_chunkSize_124.get()),v_size_127.get()])?])?);
store(&v_packet_131,c.new_(c.global("Uint8Array"),&[v_reportLength_123.get()])?);
store(&v_fileOffset_132,c.add(D(9.0),v_start_129.get()));
let _={let obj=v_packet_131.get();let key=D(2.0);c.set(obj,key,D(0.0))?};
let _={let obj=v_packet_131.get();let key=D(3.0);c.set(obj,key,c.method(c.global("Math"),S("min"),&[c.add(D(4.0),c.get(v_chunk_130.get(),S("length"))?),D(255.0)])?)?};
let _={let obj=v_packet_131.get();let key=D(4.0);c.set(obj,key,D(5.0))?};
let _={let obj=v_packet_131.get();let key=D(5.0);c.set(obj,key,D(0.0))?};
let _={let obj=v_packet_131.get();let key=D(6.0);c.set(obj,key,D((c.int(D(((c.int(v_fileOffset_132.get())as u32)>>(c.int(D(24.0))&31))as f64))&c.int(D(255.0)))as f64))?};
let _={let obj=v_packet_131.get();let key=D(7.0);c.set(obj,key,D((c.int(D(((c.int(v_fileOffset_132.get())as u32)>>(c.int(D(16.0))&31))as f64))&c.int(D(255.0)))as f64))?};
let _={let obj=v_packet_131.get();let key=D(8.0);c.set(obj,key,D((c.int(D(((c.int(v_fileOffset_132.get())as u32)>>(c.int(D(8.0))&31))as f64))&c.int(D(255.0)))as f64))?};
let _={let obj=v_packet_131.get();let key=D(9.0);c.set(obj,key,D((c.int(v_fileOffset_132.get())&c.int(D(255.0)))as f64))?};
let _=c.method(v_packet_131.get(),S("set"),&[v_chunk_130.get(),D(10.0)])?;
let _=c.method(v_packets_125.get(),S("push"),&[v_packet_131.get()])?;
}}let _={let old=v_start_129.get();let new=c.add(old,v_chunkSize_124.get());store(&v_start_129,new);new};}}
return Ok(v_packets_125.get());
}
Ok(U)
}
// callback @ 306
fn v_callback_133(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_label_134=Cell::new(U);
let v_v_135=arg(args,0);store(&v_label_134,c.get(v_v_135,D(0.0))?);
Ok(v_label_134.get())
}
