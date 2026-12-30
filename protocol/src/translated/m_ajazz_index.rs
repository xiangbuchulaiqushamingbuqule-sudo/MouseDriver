// Native Rust port of @openmouse/protocol 0.92.0. AGPL-3.0-or-later. See tools/translate.mjs.
// ajazz/index.js
use crate::*;
pub(super) fn init(c:&Ctx)->R{
let this=U;
c.define("m_ajazz_index","ajazzIsValidDpi",c.func(v_ajazzIsValidDpi_1,false,None,&[]));
c.define("m_ajazz_index","ajazzEncodePollingRate",c.func(v_ajazzEncodePollingRate_4,false,None,&[]));
c.define("m_ajazz_index","ajazzDecodePollingRate",c.func(v_ajazzDecodePollingRate_7,false,None,&[]));
c.define("m_ajazz_index","ajazzIsValidSleepSeconds",c.func(v_ajazzIsValidSleepSeconds_9,false,None,&[]));
c.define("m_ajazz_index","body",c.func(v_body_11,false,None,&[]));
c.define("m_ajazz_index","le16",c.func(v_le16_14,false,None,&[]));
c.define("m_ajazz_index","ajazzGetVersionRequest",c.func(v_ajazzGetVersionRequest_17,false,None,&[]));
c.define("m_ajazz_index","ajazzGetBatteryRequest",c.func(v_ajazzGetBatteryRequest_18,false,None,&[]));
c.define("m_ajazz_index","ajazzGetConfigRequest",c.func(v_ajazzGetConfigRequest_19,false,None,&[]));
c.define("m_ajazz_index","ajazzDecodeVersion",c.func(v_ajazzDecodeVersion_20,false,None,&[]));
c.define("m_ajazz_index","ajazzDecodeBattery",c.func(v_ajazzDecodeBattery_27,false,None,&[]));
c.define("m_ajazz_index","ajazzDecodeConfig",c.func(v_ajazzDecodeConfig_29,false,None,&[]));
c.define("m_ajazz_index","ajazzEncodeSetConfig",c.func(v_ajazzEncodeSetConfig_41,false,None,&[]));
c.define("m_ajazz_index","ajazzIsKnownKeyType",c.func(v_ajazzIsKnownKeyType_47,false,None,&[]));
c.define("m_ajazz_index","ajazzGetKeysRequest",c.func(v_ajazzGetKeysRequest_49,false,None,&[]));
c.define("m_ajazz_index","ajazzDecodeKeys",c.func(v_ajazzDecodeKeys_50,false,None,&[]));
c.define("m_ajazz_index","ajazzKeysLookPlausible",c.func(v_ajazzKeysLookPlausible_55,false,None,&[]));
c.define("m_ajazz_index","ajazzApplyKeyDefaults",c.func(v_ajazzApplyKeyDefaults_59,false,None,&[]));
c.define("m_ajazz_index","ajazzEncodeSetKeys",c.func(v_ajazzEncodeSetKeys_66,false,None,&[]));
c.define("m_ajazz_index","ajazzBindingLabel",c.func(v_ajazzBindingLabel_76,false,None,&[]));
c.define("m_ajazz_index","ajazzFindButtonAction",c.func(v_ajazzFindButtonAction_81,false,None,&[]));
c.define("m_ajazz_index","AJAZZ_USB_VENDOR_ID",D(43172.0));
c.define("m_ajazz_index","AJAZZ_DONGLE_VENDOR_ID",D(43173.0));
c.define("m_ajazz_index","AJAZZ_USAGE_PAGE",D(65281.0));
c.define("m_ajazz_index","AJAZZ_USAGE",D(16.0));
c.define("m_ajazz_index","AJAZZ_REPORT_ID",D(240.0));
c.define("m_ajazz_index","AJAZZ_BODY_BYTES",D(63.0));
c.define("m_ajazz_index","AJAZZ_PRODUCTS",c.new_(c.global("Map"),&[c.literal("[[8535,{\"model\":\"NJ07\",\"maxDpi\":12800}],[8536,{\"model\":\"NJ08\",\"maxDpi\":12800}],[8551,{\"model\":\"NJ07 MC\",\"maxDpi\":24000}],[8552,{\"model\":\"NJ08 MC\",\"maxDpi\":24000}],[8567,{\"model\":\"NJ07 MC PRO\",\"maxDpi\":24000}],[8568,{\"model\":\"NJ08 MC PRO\",\"maxDpi\":24000}]]")?])?);
c.define("m_ajazz_index","AJAZZ_DPI_MIN",D(50.0));
c.define("m_ajazz_index","AJAZZ_DPI_STEP",D(50.0));
c.define("m_ajazz_index","AJAZZ_DPI_STAGES",D(6.0));
c.define("m_ajazz_index","AJAZZ_POLLING_RATES",c.list(&[D(125.0),D(250.0),D(500.0),D(1000.0)]));
c.define("m_ajazz_index","AJAZZ_OFFERED_POLLING_RATES",c.list(&[D(125.0),D(500.0),D(1000.0)]));
c.define("m_ajazz_index","AJAZZ_SLEEP_OPTIONS",c.list(&[D(0.0),D(60.0),D(180.0),D(300.0),D(600.0),D(1200.0),D(1800.0),D(3600.0)]));
c.define("m_ajazz_index","AJAZZ_SLEEP_MAX_MINUTES",D(100.0));
c.define("m_ajazz_index","CMD",c.obj(&[(S("GET_VERSION"),D(4.0)),
(S("GET_KEYS"),D(8.0)),
(S("SET_KEYS"),D(9.0)),
(S("GET_CONFIG"),D(14.0)),
(S("SET_CONFIG"),D(15.0)),
(S("GET_BATTERY"),D(48.0))]));
c.define("m_ajazz_index","AJAZZ_CMD",c.load("m_ajazz_index",super::m_ajazz_index::init,"CMD")?);
c.define("m_ajazz_index","AJAZZ_BLANK_CONFIG",c.obj(&[(S("lightMode"),D(0.0)),
(S("reportRate"),D(3.0)),
(S("dpiCount"),D(6.0)),
(S("dpiIndex"),D(2.0)),
(S("stages"),c.list(&[D(800.0),D(1600.0),D(2400.0),D(3200.0),D(5000.0),D(12000.0)])),
(S("scrollFlag"),D(0.0)),
(S("lodValue"),D(1.0)),
(S("sensorFlag"),D(53.0)),
(S("keyRespond"),D(8.0)),
(S("sleepMinutes"),D(10.0)),
(S("highspeedMode"),D(0.0)),
(S("wakeByte"),D(16.0))]));
c.define("m_ajazz_index","AJAZZ_BUTTON_NAMES",c.list(&[S("Left"),S("Right"),S("Middle"),S("Backward"),S("Forward"),S("DPI")]));
c.define("m_ajazz_index","AJAZZ_KEY_SLOTS",D(6.0));
c.define("m_ajazz_index","AJAZZ_KEY_WIRE_SLOTS",D(8.0));
c.define("m_ajazz_index","AJAZZ_KEY_TYPE",c.obj(&[(S("keyboard"),D(16.0)),
(S("mouse"),D(32.0)),
(S("special"),D(33.0)),
(S("media"),D(48.0)),
(S("macro"),D(112.0))]));
c.define("m_ajazz_index","AJAZZ_DEFAULT_KEYS",c.literal("[{\"type\":32,\"code1\":1,\"code2\":0,\"code3\":0},{\"type\":32,\"code1\":2,\"code2\":0,\"code3\":0},{\"type\":32,\"code1\":4,\"code2\":0,\"code3\":0},{\"type\":32,\"code1\":8,\"code2\":0,\"code3\":0},{\"type\":32,\"code1\":16,\"code2\":0,\"code3\":0},{\"type\":33,\"code1\":85,\"code2\":0,\"code3\":0}]")?);
c.define("m_ajazz_index","AJAZZ_FIXED_WHEEL_KEYS",c.list(&[c.obj(&[(S("type"),D(33.0)),
(S("code1"),D(56.0)),
(S("code2"),D(1.0)),
(S("code3"),D(0.0))]),c.obj(&[(S("type"),D(33.0)),
(S("code1"),D(56.0)),
(S("code2"),D(255.0)),
(S("code3"),D(0.0))])]));
c.define("m_ajazz_index","AJAZZ_BUTTON_ACTIONS",c.literal("[{\"label\":\"Escape\",\"type\":16,\"code1\":0,\"code2\":41,\"code3\":0},{\"label\":\"Tab\",\"type\":16,\"code1\":0,\"code2\":43,\"code3\":0},{\"label\":\"Caps Lock\",\"type\":16,\"code1\":0,\"code2\":57,\"code3\":0},{\"label\":\"Enter\",\"type\":16,\"code1\":0,\"code2\":40,\"code3\":0},{\"label\":\"Space\",\"type\":16,\"code1\":0,\"code2\":44,\"code3\":0},{\"label\":\"Backspace\",\"type\":16,\"code1\":0,\"code2\":42,\"code3\":0},{\"label\":\"Insert\",\"type\":16,\"code1\":0,\"code2\":73,\"code3\":0},{\"label\":\"Delete\",\"type\":16,\"code1\":0,\"code2\":76,\"code3\":0},{\"label\":\"Home\",\"type\":16,\"code1\":0,\"code2\":74,\"code3\":0},{\"label\":\"End\",\"type\":16,\"code1\":0,\"code2\":77,\"code3\":0},{\"label\":\"Page Up\",\"type\":16,\"code1\":0,\"code2\":75,\"code3\":0},{\"label\":\"Page Down\",\"type\":16,\"code1\":0,\"code2\":78,\"code3\":0},{\"label\":\"Left Arrow\",\"type\":16,\"code1\":0,\"code2\":80,\"code3\":0},{\"label\":\"Right Arrow\",\"type\":16,\"code1\":0,\"code2\":79,\"code3\":0},{\"label\":\"Up Arrow\",\"type\":16,\"code1\":0,\"code2\":82,\"code3\":0},{\"label\":\"Down Arrow\",\"type\":16,\"code1\":0,\"code2\":81,\"code3\":0},{\"label\":\"F1\",\"type\":16,\"code1\":0,\"code2\":58,\"code3\":0},{\"label\":\"F2\",\"type\":16,\"code1\":0,\"code2\":59,\"code3\":0},{\"label\":\"F3\",\"type\":16,\"code1\":0,\"code2\":60,\"code3\":0},{\"label\":\"F4\",\"type\":16,\"code1\":0,\"code2\":61,\"code3\":0},{\"label\":\"F5\",\"type\":16,\"code1\":0,\"code2\":62,\"code3\":0},{\"label\":\"F6\",\"type\":16,\"code1\":0,\"code2\":63,\"code3\":0},{\"label\":\"F7\",\"type\":16,\"code1\":0,\"code2\":64,\"code3\":0},{\"label\":\"F8\",\"type\":16,\"code1\":0,\"code2\":65,\"code3\":0},{\"label\":\"F9\",\"type\":16,\"code1\":0,\"code2\":66,\"code3\":0},{\"label\":\"F10\",\"type\":16,\"code1\":0,\"code2\":67,\"code3\":0},{\"label\":\"F11\",\"type\":16,\"code1\":0,\"code2\":68,\"code3\":0},{\"label\":\"F12\",\"type\":16,\"code1\":0,\"code2\":69,\"code3\":0},{\"label\":\"A\",\"type\":16,\"code1\":0,\"code2\":4,\"code3\":0},{\"label\":\"B\",\"type\":16,\"code1\":0,\"code2\":5,\"code3\":0},{\"label\":\"C\",\"type\":16,\"code1\":0,\"code2\":6,\"code3\":0},{\"label\":\"D\",\"type\":16,\"code1\":0,\"code2\":7,\"code3\":0},{\"label\":\"E\",\"type\":16,\"code1\":0,\"code2\":8,\"code3\":0},{\"label\":\"F\",\"type\":16,\"code1\":0,\"code2\":9,\"code3\":0},{\"label\":\"G\",\"type\":16,\"code1\":0,\"code2\":10,\"code3\":0},{\"label\":\"H\",\"type\":16,\"code1\":0,\"code2\":11,\"code3\":0},{\"label\":\"I\",\"type\":16,\"code1\":0,\"code2\":12,\"code3\":0},{\"label\":\"J\",\"type\":16,\"code1\":0,\"code2\":13,\"code3\":0},{\"label\":\"K\",\"type\":16,\"code1\":0,\"code2\":14,\"code3\":0},{\"label\":\"L\",\"type\":16,\"code1\":0,\"code2\":15,\"code3\":0},{\"label\":\"M\",\"type\":16,\"code1\":0,\"code2\":16,\"code3\":0},{\"label\":\"N\",\"type\":16,\"code1\":0,\"code2\":17,\"code3\":0},{\"label\":\"O\",\"type\":16,\"code1\":0,\"code2\":18,\"code3\":0},{\"label\":\"P\",\"type\":16,\"code1\":0,\"code2\":19,\"code3\":0},{\"label\":\"Q\",\"type\":16,\"code1\":0,\"code2\":20,\"code3\":0},{\"label\":\"R\",\"type\":16,\"code1\":0,\"code2\":21,\"code3\":0},{\"label\":\"S\",\"type\":16,\"code1\":0,\"code2\":22,\"code3\":0},{\"label\":\"T\",\"type\":16,\"code1\":0,\"code2\":23,\"code3\":0},{\"label\":\"U\",\"type\":16,\"code1\":0,\"code2\":24,\"code3\":0},{\"label\":\"V\",\"type\":16,\"code1\":0,\"code2\":25,\"code3\":0},{\"label\":\"W\",\"type\":16,\"code1\":0,\"code2\":26,\"code3\":0},{\"label\":\"X\",\"type\":16,\"code1\":0,\"code2\":27,\"code3\":0},{\"label\":\"Y\",\"type\":16,\"code1\":0,\"code2\":28,\"code3\":0},{\"label\":\"Z\",\"type\":16,\"code1\":0,\"code2\":29,\"code3\":0},{\"label\":\"1\",\"type\":16,\"code1\":0,\"code2\":30,\"code3\":0},{\"label\":\"2\",\"type\":16,\"code1\":0,\"code2\":31,\"code3\":0},{\"label\":\"3\",\"type\":16,\"code1\":0,\"code2\":32,\"code3\":0},{\"label\":\"4\",\"type\":16,\"code1\":0,\"code2\":33,\"code3\":0},{\"label\":\"5\",\"type\":16,\"code1\":0,\"code2\":34,\"code3\":0},{\"label\":\"6\",\"type\":16,\"code1\":0,\"code2\":35,\"code3\":0},{\"label\":\"7\",\"type\":16,\"code1\":0,\"code2\":36,\"code3\":0},{\"label\":\"8\",\"type\":16,\"code1\":0,\"code2\":37,\"code3\":0},{\"label\":\"9\",\"type\":16,\"code1\":0,\"code2\":38,\"code3\":0},{\"label\":\"0\",\"type\":16,\"code1\":0,\"code2\":39,\"code3\":0},{\"label\":\"Minus\",\"type\":16,\"code1\":0,\"code2\":45,\"code3\":0},{\"label\":\"Equals\",\"type\":16,\"code1\":0,\"code2\":46,\"code3\":0},{\"label\":\"Left Bracket\",\"type\":16,\"code1\":0,\"code2\":47,\"code3\":0},{\"label\":\"Right Bracket\",\"type\":16,\"code1\":0,\"code2\":48,\"code3\":0},{\"label\":\"Backslash\",\"type\":16,\"code1\":0,\"code2\":49,\"code3\":0},{\"label\":\"Semicolon\",\"type\":16,\"code1\":0,\"code2\":51,\"code3\":0},{\"label\":\"Quote\",\"type\":16,\"code1\":0,\"code2\":52,\"code3\":0},{\"label\":\"Backtick\",\"type\":16,\"code1\":0,\"code2\":53,\"code3\":0},{\"label\":\"Comma\",\"type\":16,\"code1\":0,\"code2\":54,\"code3\":0},{\"label\":\"Period\",\"type\":16,\"code1\":0,\"code2\":55,\"code3\":0},{\"label\":\"Slash\",\"type\":16,\"code1\":0,\"code2\":56,\"code3\":0},{\"label\":\"Num Lock\",\"type\":16,\"code1\":0,\"code2\":83,\"code3\":0},{\"label\":\"Num /\",\"type\":16,\"code1\":0,\"code2\":84,\"code3\":0},{\"label\":\"Num *\",\"type\":16,\"code1\":0,\"code2\":85,\"code3\":0},{\"label\":\"Num -\",\"type\":16,\"code1\":0,\"code2\":86,\"code3\":0},{\"label\":\"Num +\",\"type\":16,\"code1\":0,\"code2\":87,\"code3\":0},{\"label\":\"Num Enter\",\"type\":16,\"code1\":0,\"code2\":88,\"code3\":0},{\"label\":\"Num 1\",\"type\":16,\"code1\":0,\"code2\":89,\"code3\":0},{\"label\":\"Num 2\",\"type\":16,\"code1\":0,\"code2\":90,\"code3\":0},{\"label\":\"Num 3\",\"type\":16,\"code1\":0,\"code2\":91,\"code3\":0},{\"label\":\"Num 4\",\"type\":16,\"code1\":0,\"code2\":92,\"code3\":0},{\"label\":\"Num 5\",\"type\":16,\"code1\":0,\"code2\":93,\"code3\":0},{\"label\":\"Num 6\",\"type\":16,\"code1\":0,\"code2\":94,\"code3\":0},{\"label\":\"Num 7\",\"type\":16,\"code1\":0,\"code2\":95,\"code3\":0},{\"label\":\"Num 8\",\"type\":16,\"code1\":0,\"code2\":96,\"code3\":0},{\"label\":\"Num 9\",\"type\":16,\"code1\":0,\"code2\":97,\"code3\":0},{\"label\":\"Num 0\",\"type\":16,\"code1\":0,\"code2\":98,\"code3\":0},{\"label\":\"Num Del\",\"type\":16,\"code1\":0,\"code2\":99,\"code3\":0},{\"label\":\"Left Ctrl\",\"type\":16,\"code1\":0,\"code2\":224,\"code3\":0},{\"label\":\"Left Shift\",\"type\":16,\"code1\":0,\"code2\":225,\"code3\":0},{\"label\":\"Left Alt\",\"type\":16,\"code1\":0,\"code2\":226,\"code3\":0},{\"label\":\"Left Windows\",\"type\":16,\"code1\":0,\"code2\":227,\"code3\":0},{\"label\":\"Right Ctrl\",\"type\":16,\"code1\":0,\"code2\":228,\"code3\":0},{\"label\":\"Right Shift\",\"type\":16,\"code1\":0,\"code2\":229,\"code3\":0},{\"label\":\"Right Alt\",\"type\":16,\"code1\":0,\"code2\":230,\"code3\":0},{\"label\":\"Right Windows\",\"type\":16,\"code1\":0,\"code2\":231,\"code3\":0},{\"label\":\"Scroll Lock\",\"type\":16,\"code1\":0,\"code2\":71,\"code3\":0},{\"label\":\"Pause\",\"type\":16,\"code1\":0,\"code2\":72,\"code3\":0},{\"label\":\"Left click\",\"type\":32,\"code1\":1,\"code2\":0,\"code3\":0},{\"label\":\"Right click\",\"type\":32,\"code1\":2,\"code2\":0,\"code3\":0},{\"label\":\"Middle click\",\"type\":32,\"code1\":4,\"code2\":0,\"code3\":0},{\"label\":\"Backward\",\"type\":32,\"code1\":8,\"code2\":0,\"code3\":0},{\"label\":\"Forward\",\"type\":32,\"code1\":16,\"code2\":0,\"code3\":0},{\"label\":\"Disabled\",\"type\":32,\"code1\":0,\"code2\":0,\"code3\":0},{\"label\":\"DPI loop\",\"type\":33,\"code1\":85,\"code2\":0,\"code3\":0},{\"label\":\"Scroll up\",\"type\":33,\"code1\":56,\"code2\":1,\"code3\":0},{\"label\":\"Scroll down\",\"type\":33,\"code1\":56,\"code2\":255,\"code3\":0},{\"label\":\"Volume +\",\"type\":48,\"code1\":233,\"code2\":0,\"code3\":0},{\"label\":\"Volume −\",\"type\":48,\"code1\":234,\"code2\":0,\"code3\":0},{\"label\":\"Mute\",\"type\":48,\"code1\":226,\"code2\":0,\"code3\":0},{\"label\":\"Play/Pause\",\"type\":48,\"code1\":205,\"code2\":0,\"code3\":0},{\"label\":\"Stop\",\"type\":48,\"code1\":183,\"code2\":0,\"code3\":0},{\"label\":\"Prev track\",\"type\":48,\"code1\":182,\"code2\":0,\"code3\":0},{\"label\":\"Next track\",\"type\":48,\"code1\":181,\"code2\":0,\"code3\":0},{\"label\":\"Multimedia\",\"type\":48,\"code1\":131,\"code2\":1,\"code3\":0},{\"label\":\"Homepage\",\"type\":48,\"code1\":35,\"code2\":2,\"code3\":0},{\"label\":\"Web refresh\",\"type\":48,\"code1\":39,\"code2\":2,\"code3\":0},{\"label\":\"Web stop\",\"type\":48,\"code1\":38,\"code2\":2,\"code3\":0},{\"label\":\"Web forward\",\"type\":48,\"code1\":37,\"code2\":2,\"code3\":0},{\"label\":\"Web backward\",\"type\":48,\"code1\":36,\"code2\":2,\"code3\":0},{\"label\":\"Web favorites\",\"type\":48,\"code1\":42,\"code2\":2,\"code3\":0},{\"label\":\"Web search\",\"type\":48,\"code1\":33,\"code2\":2,\"code3\":0},{\"label\":\"Calculator\",\"type\":48,\"code1\":146,\"code2\":1,\"code3\":0},{\"label\":\"My Computer\",\"type\":48,\"code1\":148,\"code2\":1,\"code3\":0},{\"label\":\"Mail\",\"type\":48,\"code1\":138,\"code2\":1,\"code3\":0}]")?);
Ok(U)
}
// ajazzIsValidDpi @ 49
fn v_ajazzIsValidDpi_1(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_dpi_2=Cell::new(U);
let v_maxDpi_3=Cell::new(U);
store(&v_dpi_2,arg(args,0));
store(&v_maxDpi_3,arg(args,1));
{

return Ok({let left={let left=c.method(c.global("Number"),S("isInteger"),&[v_dpi_2.get()])?;if c.truth(left){B(c.cmp(v_dpi_2.get(),c.load("m_ajazz_index",super::m_ajazz_index::init,"AJAZZ_DPI_MIN")?)>=0.0)}else{left}};if c.truth(left){B(c.cmp(v_dpi_2.get(),v_maxDpi_3.get())<=0.0)}else{left}});
}
Ok(U)
}
// ajazzEncodePollingRate @ 56
fn v_ajazzEncodePollingRate_4(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_hz_5=Cell::new(U);
store(&v_hz_5,arg(args,0));
{
let v_index_6=Cell::new(U);
store(&v_index_6,c.method(c.load("m_ajazz_index",super::m_ajazz_index::init,"AJAZZ_POLLING_RATES")?,S("indexOf"),&[v_hz_5.get()])?);
return Ok({if c.truth(B(c.eq(v_index_6.get(),D(-c.num(D(1.0)))))){Null}else{v_index_6.get()}});
}
Ok(U)
}
// ajazzDecodePollingRate @ 60
fn v_ajazzDecodePollingRate_7(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_index_8=Cell::new(U);
store(&v_index_8,arg(args,0));
{

return Ok({if c.truth({let left=B(c.cmp(v_index_8.get(),D(0.0))>=0.0);if c.truth(left){B(c.cmp(v_index_8.get(),c.get(c.load("m_ajazz_index",super::m_ajazz_index::init,"AJAZZ_POLLING_RATES")?,S("length"))?)<0.0)}else{left}}){c.get(c.load("m_ajazz_index",super::m_ajazz_index::init,"AJAZZ_POLLING_RATES")?,v_index_8.get())?}else{Null}});
}
Ok(U)
}
// ajazzIsValidSleepSeconds @ 67
fn v_ajazzIsValidSleepSeconds_9(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_seconds_10=Cell::new(U);
store(&v_seconds_10,arg(args,0));
{

if c.truth(B(c.eq(v_seconds_10.get(),D(0.0)))){return Ok(B(true));}
return Ok({let left={let left={let left=c.method(c.global("Number"),S("isInteger"),&[v_seconds_10.get()])?;if c.truth(left){B(c.cmp(v_seconds_10.get(),D(60.0))>=0.0)}else{left}};if c.truth(left){B(c.eq(D(c.num(v_seconds_10.get())%c.num(D(60.0))),D(0.0)))}else{left}};if c.truth(left){B(c.cmp(D(c.num(v_seconds_10.get())/c.num(D(60.0))),c.load("m_ajazz_index",super::m_ajazz_index::init,"AJAZZ_SLEEP_MAX_MINUTES")?)<=0.0)}else{left}});
}
Ok(U)
}
// body @ 99
fn v_body_11(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_head_12=Cell::new(U);
store(&v_head_12,c.list(args.get(0..).unwrap_or_default()));
{
let v_out_13=Cell::new(U);
store(&v_out_13,c.new_(c.global("Uint8Array"),&[c.load("m_ajazz_index",super::m_ajazz_index::init,"AJAZZ_BODY_BYTES")?])?);
let _=c.method(v_out_13.get(),S("set"),&[v_head_12.get()])?;
return Ok(v_out_13.get());
}
Ok(U)
}
// le16 @ 104
fn v_le16_14(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_lo_15=Cell::new(U);
let v_hi_16=Cell::new(U);
store(&v_lo_15,arg(args,0));
store(&v_hi_16,arg(args,1));
{

return Ok(D((c.int(D((c.int(D((c.int(v_hi_16.get())&c.int(D(255.0)))as f64))<<(c.int(D(8.0))&31))as f64))|c.int(D((c.int(v_lo_15.get())&c.int(D(255.0)))as f64)))as f64));
}
Ok(U)
}
// ajazzGetVersionRequest @ 107
fn v_ajazzGetVersionRequest_17(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.call(c.load("m_ajazz_index",super::m_ajazz_index::init,"body")?,U,&[c.get(c.load("m_ajazz_index",super::m_ajazz_index::init,"CMD")?,S("GET_VERSION"))?,D(1.0)])?);
}
Ok(U)
}
// ajazzGetBatteryRequest @ 110
fn v_ajazzGetBatteryRequest_18(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.call(c.load("m_ajazz_index",super::m_ajazz_index::init,"body")?,U,&[c.get(c.load("m_ajazz_index",super::m_ajazz_index::init,"CMD")?,S("GET_BATTERY"))?,D(1.0)])?);
}
Ok(U)
}
// ajazzGetConfigRequest @ 113
fn v_ajazzGetConfigRequest_19(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.call(c.load("m_ajazz_index",super::m_ajazz_index::init,"body")?,U,&[c.get(c.load("m_ajazz_index",super::m_ajazz_index::init,"CMD")?,S("GET_CONFIG"))?,D(1.0),D(11.0),D(46.0)])?);
}
Ok(U)
}
// callback @ 123
fn v_callback_23(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_b_24=Cell::new(U);
store(&v_b_24,arg(args,0));
Ok({let left=B(c.cmp(v_b_24.get(),D(32.0))>=0.0);if c.truth(left){B(c.cmp(v_b_24.get(),D(126.0))<=0.0)}else{left}})
}
// ajazzDecodeVersion @ 120
fn v_ajazzDecodeVersion_20(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_reply_21=Cell::new(U);
store(&v_reply_21,arg(args,0));
{
let v_printable_22=Cell::new(U);
if c.truth(B(!c.eq(c.get(v_reply_21.get(),D(0.0))?,c.get(c.load("m_ajazz_index",super::m_ajazz_index::init,"CMD")?,S("GET_VERSION"))?))){return Ok(Null);}
store(&v_printable_22,c.method(c.list(&{let mut v_v_25=Vec::new();v_v_25.extend(c.items(c.method(v_reply_21.get(),S("slice"),&[D(2.0)])?)?);v_v_25}),S("filter"),&[c.func(v_callback_23,false,Some(this),&[])])?);
return Ok({if c.truth(c.get(v_printable_22.get(),S("length"))?){c.method(c.global("String"),S("fromCharCode"),&{let mut v_v_26=Vec::new();v_v_26.extend(c.items(c.method(v_printable_22.get(),S("slice"),&[D(-c.num(D(5.0)))])?)?);v_v_26})?}else{Null}});
}
Ok(U)
}
// ajazzDecodeBattery @ 127
fn v_ajazzDecodeBattery_27(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_reply_28=Cell::new(U);
store(&v_reply_28,arg(args,0));
{

if c.truth({let left=B(!c.eq(c.get(v_reply_28.get(),D(0.0))?,c.get(c.load("m_ajazz_index",super::m_ajazz_index::init,"CMD")?,S("GET_BATTERY"))?));if !c.truth(left){B(c.cmp(c.get(v_reply_28.get(),S("length"))?,D(9.0))<0.0)}else{left}}){return Ok(Null);}
return Ok(c.obj(&[(S("percent"),c.get(v_reply_28.get(),D(7.0))?),
(S("charging"),B(!c.eq(c.get(v_reply_28.get(),D(8.0))?,D(0.0))))]));
}
Ok(U)
}
// callback @ 140
fn v_callback_32(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_b_33=Cell::new(U);
store(&v_b_33,arg(args,0));
Ok(B(c.eq(v_b_33.get(),D(0.0))))
}
// callback @ 140
fn v_callback_34(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_b_35=Cell::new(U);
store(&v_b_35,arg(args,0));
Ok(B(c.eq(v_b_35.get(),D(255.0))))
}
// callback @ 148
fn v_callback_38(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_reply_30=caps[0];
let v___39=Cell::new(U);
let v_i_40=Cell::new(U);
store(&v___39,arg(args,0));
store(&v_i_40,arg(args,1));
Ok(c.call(c.load("m_ajazz_index",super::m_ajazz_index::init,"le16")?,U,&[c.get(c.val(v_reply_30),c.add(D(12.0),D(c.num(v_i_40.get())*c.num(D(2.0)))))?,c.get(c.val(v_reply_30),c.add(D(13.0),D(c.num(v_i_40.get())*c.num(D(2.0)))))?])?)
}
// ajazzDecodeConfig @ 136
fn v_ajazzDecodeConfig_29(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_reply_30=c.slot(U);
c.assign(v_reply_30,arg(args,0));
{
let v_run_31=Cell::new(U);
if c.truth({let left=B(!c.eq(c.get(c.val(v_reply_30),D(0.0))?,c.get(c.load("m_ajazz_index",super::m_ajazz_index::init,"CMD")?,S("GET_CONFIG"))?));if !c.truth(left){B(c.cmp(c.get(c.val(v_reply_30),S("length"))?,D(54.0))<0.0)}else{left}}){return Ok(Null);}
store(&v_run_31,c.list(&[c.get(c.val(v_reply_30),D(13.0))?,c.get(c.val(v_reply_30),D(14.0))?,c.get(c.val(v_reply_30),D(15.0))?]));
if c.truth({let left=c.method(v_run_31.get(),S("every"),&[c.func(v_callback_32,false,Some(this),&[])])?;if !c.truth(left){c.method(v_run_31.get(),S("every"),&[c.func(v_callback_34,false,Some(this),&[])])?}else{left}}){{

return Ok({let v_obj_36=c.obj(&[]);c.copy(v_obj_36,c.load("m_ajazz_index",super::m_ajazz_index::init,"AJAZZ_BLANK_CONFIG")?)?;
c.set(v_obj_36,S("stages"),c.list(&{let mut v_v_37=Vec::new();v_v_37.extend(c.items(c.get(c.load("m_ajazz_index",super::m_ajazz_index::init,"AJAZZ_BLANK_CONFIG")?,S("stages"))?)?);v_v_37}))?;v_obj_36});
}}
return Ok(c.obj(&[(S("lightMode"),c.get(c.val(v_reply_30),D(8.0))?),
(S("reportRate"),D(c.num(c.get(c.val(v_reply_30),D(9.0))?)-c.num(D(1.0)))),
(S("dpiCount"),c.get(c.val(v_reply_30),D(10.0))?),
(S("dpiIndex"),c.method(c.global("Math"),S("max"),&[D(c.num(c.get(c.val(v_reply_30),D(11.0))?)-c.num(D(1.0))),D(0.0)])?),
(S("stages"),c.method(c.global("Array"),S("from"),&[c.obj(&[(S("length"),c.load("m_ajazz_index",super::m_ajazz_index::init,"AJAZZ_DPI_STAGES")?)]),c.func(v_callback_38,false,Some(this),&[v_reply_30])])?),
(S("scrollFlag"),c.get(c.val(v_reply_30),D(47.0))?),
(S("lodValue"),c.get(c.val(v_reply_30),D(48.0))?),
(S("sensorFlag"),c.get(c.val(v_reply_30),D(49.0))?),
(S("keyRespond"),c.get(c.val(v_reply_30),D(50.0))?),
(S("sleepMinutes"),c.get(c.val(v_reply_30),D(51.0))?),
(S("highspeedMode"),c.get(c.val(v_reply_30),D(52.0))?),
(S("wakeByte"),c.get(c.val(v_reply_30),D(53.0))?)]));
}
Ok(U)
}
// callback @ 168
fn v_callback_44(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_out_43=caps[0];
let v_dpi_45=Cell::new(U);
let v_i_46=Cell::new(U);
store(&v_dpi_45,arg(args,0));
store(&v_i_46,arg(args,1));
{

let _={let obj=c.val(v_out_43);let key=c.add(D(12.0),D(c.num(v_i_46.get())*c.num(D(2.0))));c.set(obj,key,D((c.int(v_dpi_45.get())&c.int(D(255.0)))as f64))?};
let _={let obj=c.val(v_out_43);let key=c.add(D(13.0),D(c.num(v_i_46.get())*c.num(D(2.0))));c.set(obj,key,D((c.int(D((c.int(v_dpi_45.get())>>(c.int(D(8.0))&31))as f64))&c.int(D(255.0)))as f64))?};
}
Ok(U)
}
// ajazzEncodeSetConfig @ 162
fn v_ajazzEncodeSetConfig_41(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_config_42=Cell::new(U);
store(&v_config_42,arg(args,0));
{
let v_out_43=c.slot(U);
c.assign(v_out_43,c.call(c.load("m_ajazz_index",super::m_ajazz_index::init,"body")?,U,&[c.get(c.load("m_ajazz_index",super::m_ajazz_index::init,"CMD")?,S("SET_CONFIG"))?,D(1.0),D(10.0),D(47.0)])?);
let _={let obj=c.val(v_out_43);let key=D(8.0);c.set(obj,key,c.get(v_config_42.get(),S("lightMode"))?)?};
let _={let obj=c.val(v_out_43);let key=D(9.0);c.set(obj,key,c.add(c.get(v_config_42.get(),S("reportRate"))?,D(1.0)))?};
let _={let obj=c.val(v_out_43);let key=D(10.0);c.set(obj,key,c.get(v_config_42.get(),S("dpiCount"))?)?};
let _={let obj=c.val(v_out_43);let key=D(11.0);c.set(obj,key,c.add(c.get(v_config_42.get(),S("dpiIndex"))?,D(1.0)))?};
let _=c.method(c.method(c.get(v_config_42.get(),S("stages"))?,S("slice"),&[D(0.0),c.load("m_ajazz_index",super::m_ajazz_index::init,"AJAZZ_DPI_STAGES")?])?,S("forEach"),&[c.func(v_callback_44,false,Some(this),&[v_out_43])])?;
let _={let obj=c.val(v_out_43);let key=D(47.0);c.set(obj,key,c.get(v_config_42.get(),S("scrollFlag"))?)?};
let _={let obj=c.val(v_out_43);let key=D(48.0);c.set(obj,key,c.get(v_config_42.get(),S("lodValue"))?)?};
let _={let obj=c.val(v_out_43);let key=D(49.0);c.set(obj,key,c.get(v_config_42.get(),S("sensorFlag"))?)?};
let _={let obj=c.val(v_out_43);let key=D(50.0);c.set(obj,key,c.get(v_config_42.get(),S("keyRespond"))?)?};
let _={let obj=c.val(v_out_43);let key=D(51.0);c.set(obj,key,c.get(v_config_42.get(),S("sleepMinutes"))?)?};
let _={let obj=c.val(v_out_43);let key=D(52.0);c.set(obj,key,c.get(v_config_42.get(),S("highspeedMode"))?)?};
let _={let obj=c.val(v_out_43);let key=D(53.0);c.set(obj,key,c.get(v_config_42.get(),S("wakeByte"))?)?};
return Ok(c.val(v_out_43));
}
Ok(U)
}
// ajazzIsKnownKeyType @ 211
fn v_ajazzIsKnownKeyType_47(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_type_48=Cell::new(U);
store(&v_type_48,arg(args,0));
{

return Ok({let left={let left={let left={let left=B(c.eq(v_type_48.get(),c.get(c.load("m_ajazz_index",super::m_ajazz_index::init,"AJAZZ_KEY_TYPE")?,S("keyboard"))?));if !c.truth(left){B(c.eq(v_type_48.get(),c.get(c.load("m_ajazz_index",super::m_ajazz_index::init,"AJAZZ_KEY_TYPE")?,S("mouse"))?))}else{left}};if !c.truth(left){B(c.eq(v_type_48.get(),c.get(c.load("m_ajazz_index",super::m_ajazz_index::init,"AJAZZ_KEY_TYPE")?,S("special"))?))}else{left}};if !c.truth(left){B(c.eq(v_type_48.get(),c.get(c.load("m_ajazz_index",super::m_ajazz_index::init,"AJAZZ_KEY_TYPE")?,S("media"))?))}else{left}};if !c.truth(left){B(c.eq(v_type_48.get(),c.get(c.load("m_ajazz_index",super::m_ajazz_index::init,"AJAZZ_KEY_TYPE")?,S("macro"))?))}else{left}});
}
Ok(U)
}
// ajazzGetKeysRequest @ 233
fn v_ajazzGetKeysRequest_49(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.call(c.load("m_ajazz_index",super::m_ajazz_index::init,"body")?,U,&[c.get(c.load("m_ajazz_index",super::m_ajazz_index::init,"CMD")?,S("GET_KEYS"))?,D(1.0),D(11.0),D(44.0)])?);
}
Ok(U)
}
// ajazzDecodeKeys @ 240
fn v_ajazzDecodeKeys_50(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_reply_51=Cell::new(U);
store(&v_reply_51,arg(args,0));
{
let v_bindings_52=Cell::new(U);
if c.truth({let left=B(!c.eq(c.get(v_reply_51.get(),D(0.0))?,c.get(c.load("m_ajazz_index",super::m_ajazz_index::init,"CMD")?,S("GET_KEYS"))?));if !c.truth(left){B(c.cmp(c.get(v_reply_51.get(),S("length"))?,c.add(D(7.0),D(c.num(c.load("m_ajazz_index",super::m_ajazz_index::init,"AJAZZ_KEY_SLOTS")?)*c.num(D(4.0)))))<0.0)}else{left}}){return Ok(Null);}
store(&v_bindings_52,c.list(&[]));
{let v_i_54=Cell::new(U);store(&v_i_54,D(0.0));'v_loop_53: while c.truth(B(c.cmp(v_i_54.get(),c.load("m_ajazz_index",super::m_ajazz_index::init,"AJAZZ_KEY_SLOTS")?)<0.0)){c.step()?;'v_loop_53_next: {{

let _=c.method(v_bindings_52.get(),S("push"),&[c.obj(&[(S("type"),c.get(v_reply_51.get(),c.add(D(7.0),D(c.num(v_i_54.get())*c.num(D(4.0)))))?),
(S("code1"),c.get(v_reply_51.get(),c.add(D(8.0),D(c.num(v_i_54.get())*c.num(D(4.0)))))?),
(S("code2"),c.get(v_reply_51.get(),c.add(D(9.0),D(c.num(v_i_54.get())*c.num(D(4.0)))))?),
(S("code3"),c.get(v_reply_51.get(),c.add(D(10.0),D(c.num(v_i_54.get())*c.num(D(4.0)))))?)])])?;
}}let _={let old=v_i_54.get();let new=c.add(old,D(1.0));store(&v_i_54,new);old};}}
return Ok(v_bindings_52.get());
}
Ok(U)
}
// callback @ 263
fn v_callback_57(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_key_58=Cell::new(U);
store(&v_key_58,arg(args,0));
Ok({let left={let left=B(c.eq(c.get(v_key_58.get(),S("type"))?,D(0.0)));if !c.truth(left){B(c.eq(c.get(v_key_58.get(),S("type"))?,D(255.0)))}else{left}};if !c.truth(left){c.call(c.load("m_ajazz_index",super::m_ajazz_index::init,"ajazzIsKnownKeyType")?,U,&[c.get(v_key_58.get(),S("type"))?])?}else{left}})
}
// ajazzKeysLookPlausible @ 261
fn v_ajazzKeysLookPlausible_55(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_keys_56=Cell::new(U);
store(&v_keys_56,arg(args,0));
{

return Ok({let left=B(c.eq(c.get(v_keys_56.get(),S("length"))?,c.load("m_ajazz_index",super::m_ajazz_index::init,"AJAZZ_KEY_SLOTS")?));if c.truth(left){c.method(v_keys_56.get(),S("every"),&[c.func(v_callback_57,false,Some(this),&[])])?}else{left}});
}
Ok(U)
}
// callback @ 271
fn v_callback_61(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_key_62=Cell::new(U);
let v_index_63=Cell::new(U);
store(&v_key_62,arg(args,0));
store(&v_index_63,arg(args,1));
{

if c.truth({let left={let left=B(c.eq(c.get(v_key_62.get(),S("type"))?,D(0.0)));if !c.truth(left){B(c.eq(c.get(v_key_62.get(),S("type"))?,D(255.0)))}else{left}};if c.truth(left){B(c.cmp(v_index_63.get(),c.get(c.load("m_ajazz_index",super::m_ajazz_index::init,"AJAZZ_DEFAULT_KEYS")?,S("length"))?)<0.0)}else{left}}){{

return Ok({let v_obj_64=c.obj(&[]);c.copy(v_obj_64,c.get(c.load("m_ajazz_index",super::m_ajazz_index::init,"AJAZZ_DEFAULT_KEYS")?,v_index_63.get())?)?;v_obj_64});
}}
return Ok({let v_obj_65=c.obj(&[]);c.copy(v_obj_65,v_key_62.get())?;v_obj_65});
}
Ok(U)
}
// ajazzApplyKeyDefaults @ 270
fn v_ajazzApplyKeyDefaults_59(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_keys_60=Cell::new(U);
store(&v_keys_60,arg(args,0));
{

return Ok(c.method(v_keys_60.get(),S("map"),&[c.func(v_callback_61,false,Some(this),&[])])?);
}
Ok(U)
}
// callback @ 288
fn v_callback_72(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_out_69=caps[0];
let v_key_73=Cell::new(U);
let v_n_74=Cell::new(U);
store(&v_key_73,arg(args,0));
store(&v_n_74,arg(args,1));
{

let _={let obj=c.val(v_out_69);let key=c.add(D(7.0),D(c.num(v_n_74.get())*c.num(D(4.0))));c.set(obj,key,D((c.int(c.get(v_key_73.get(),S("type"))?)&c.int(D(255.0)))as f64))?};
let _={let obj=c.val(v_out_69);let key=c.add(D(8.0),D(c.num(v_n_74.get())*c.num(D(4.0))));c.set(obj,key,D((c.int(c.get(v_key_73.get(),S("code1"))?)&c.int(D(255.0)))as f64))?};
let _={let obj=c.val(v_out_69);let key=c.add(D(9.0),D(c.num(v_n_74.get())*c.num(D(4.0))));c.set(obj,key,D((c.int(c.get(v_key_73.get(),S("code2"))?)&c.int(D(255.0)))as f64))?};
let _={let obj=c.val(v_out_69);let key=c.add(D(10.0),D(c.num(v_n_74.get())*c.num(D(4.0))));c.set(obj,key,D((c.int(c.get(v_key_73.get(),S("code3"))?)&c.int(D(255.0)))as f64))?};
}
Ok(U)
}
// ajazzEncodeSetKeys @ 283
fn v_ajazzEncodeSetKeys_66(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_keys_67=Cell::new(U);
store(&v_keys_67,arg(args,0));
{
let v_slots_68=Cell::new(U);
let v_out_69=c.slot(U);
store(&v_slots_68,c.method(c.list(&{let mut v_v_70=Vec::new();v_v_70.extend(c.items(v_keys_67.get())?);v_v_70}),S("slice"),&[D(0.0),c.load("m_ajazz_index",super::m_ajazz_index::init,"AJAZZ_KEY_SLOTS")?])?);
{'v_loop_71: while c.truth(B(c.cmp(c.get(v_slots_68.get(),S("length"))?,c.load("m_ajazz_index",super::m_ajazz_index::init,"AJAZZ_KEY_SLOTS")?)<0.0)){c.step()?;'v_loop_71_next: {let _=c.method(v_slots_68.get(),S("push"),&[c.obj(&[(S("type"),D(32.0)),
(S("code1"),D(0.0)),
(S("code2"),D(0.0)),
(S("code3"),D(0.0))])])?;}}}
c.assign(v_out_69,c.call(c.load("m_ajazz_index",super::m_ajazz_index::init,"body")?,U,&[c.get(c.load("m_ajazz_index",super::m_ajazz_index::init,"CMD")?,S("SET_KEYS"))?,D(1.0),D(34.0),D(48.0)])?);
let _=c.method(c.list(&{let mut v_v_75=Vec::new();v_v_75.extend(c.items(v_slots_68.get())?);v_v_75.extend(c.items(c.load("m_ajazz_index",super::m_ajazz_index::init,"AJAZZ_FIXED_WHEEL_KEYS")?)?);v_v_75}),S("forEach"),&[c.func(v_callback_72,false,Some(this),&[v_out_69])])?;
return Ok(c.val(v_out_69));
}
Ok(U)
}
// callback @ 442
fn v_callback_79(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_binding_77=caps[0];
let v_action_80=Cell::new(U);
store(&v_action_80,arg(args,0));
Ok({let left={let left={let left=B(c.eq(c.get(v_action_80.get(),S("type"))?,c.get(c.val(v_binding_77),S("type"))?));if c.truth(left){B(c.eq(c.get(v_action_80.get(),S("code1"))?,c.get(c.val(v_binding_77),S("code1"))?))}else{left}};if c.truth(left){B(c.eq(c.get(v_action_80.get(),S("code2"))?,c.get(c.val(v_binding_77),S("code2"))?))}else{left}};if c.truth(left){B(c.eq(c.get(v_action_80.get(),S("code3"))?,c.get(c.val(v_binding_77),S("code3"))?))}else{left}})
}
// ajazzBindingLabel @ 438
fn v_ajazzBindingLabel_76(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_binding_77=c.slot(U);
c.assign(v_binding_77,arg(args,0));
{

if c.truth({let left={let left=B(c.eq(c.get(c.val(v_binding_77),S("type"))?,c.get(c.load("m_ajazz_index",super::m_ajazz_index::init,"AJAZZ_KEY_TYPE")?,S("macro"))?));if c.truth(left){c.method(c.global("Number"),S("isInteger"),&[c.get(c.val(v_binding_77),S("code1"))?])?}else{left}};if c.truth(left){B(c.cmp(c.get(c.val(v_binding_77),S("code1"))?,D(0.0))>=0.0)}else{left}}){{

return Ok(c.concat(&[S("Macro "),c.add(c.get(c.val(v_binding_77),S("code1"))?,D(1.0)),S("")]));
}}
return Ok({let left='v_opt_78: {c.get({let optional=c.method(c.load("m_ajazz_index",super::m_ajazz_index::init,"AJAZZ_BUTTON_ACTIONS")?,S("find"),&[c.func(v_callback_79,false,Some(this),&[v_binding_77])])?;if optional.nil(){break 'v_opt_78 U;}optional},S("label"))?};if left.nil(){Null}else{left}});
}
Ok(U)
}
// callback @ 449
fn v_callback_84(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_label_82=caps[0];
let v_entry_85=Cell::new(U);
store(&v_entry_85,arg(args,0));
Ok(B(c.eq(c.get(v_entry_85.get(),S("label"))?,c.val(v_label_82))))
}
// ajazzFindButtonAction @ 448
fn v_ajazzFindButtonAction_81(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_label_82=c.slot(U);
c.assign(v_label_82,arg(args,0));
{
let v_action_83=Cell::new(U);
store(&v_action_83,c.method(c.load("m_ajazz_index",super::m_ajazz_index::init,"AJAZZ_BUTTON_ACTIONS")?,S("find"),&[c.func(v_callback_84,false,Some(this),&[v_label_82])])?);
return Ok({if c.truth(v_action_83.get()){c.obj(&[(S("type"),c.get(v_action_83.get(),S("type"))?),
(S("code1"),c.get(v_action_83.get(),S("code1"))?),
(S("code2"),c.get(v_action_83.get(),S("code2"))?),
(S("code3"),c.get(v_action_83.get(),S("code3"))?)])}else{Null}});
}
Ok(U)
}
