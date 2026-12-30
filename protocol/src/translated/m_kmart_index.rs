// Native Rust port of @openmouse/protocol 0.92.0. AGPL-3.0-or-later. See tools/translate.mjs.
// kmart/index.js
use crate::*;
pub(super) fn init(c:&Ctx)->R{
let this=U;
c.define("m_kmart_index","kmartRequest",c.func(v_kmartRequest_1,false,None,&[]));
c.define("m_kmart_index","kmartPayload",c.func(v_kmartPayload_14,false,None,&[]));
c.define("m_kmart_index","kmartPollingInterval",c.func(v_kmartPollingInterval_17,false,None,&[]));
c.define("m_kmart_index","kmartPollingRate",c.func(v_kmartPollingRate_20,false,None,&[]));
c.define("m_kmart_index","kmartDecodeStatus",c.func(v_kmartDecodeStatus_26,false,None,&[]));
c.define("m_kmart_index","kmartPmw3325DpiCode",c.func(v_kmartPmw3325DpiCode_33,false,None,&[]));
c.define("m_kmart_index","kmartPaw3370DpiCode",c.func(v_kmartPaw3370DpiCode_36,false,None,&[]));
c.define("m_kmart_index","kmartDpiValuesForSensor",c.func(v_kmartDpiValuesForSensor_39,false,None,&[]));
c.define("m_kmart_index","kmartDpiStagesData",c.func(v_kmartDpiStagesData_41,false,None,&[]));
c.define("m_kmart_index","kmartLiftOffData",c.func(v_kmartLiftOffData_54,false,None,&[]));
c.define("m_kmart_index","kmartDebounceData",c.func(v_kmartDebounceData_56,false,None,&[]));
c.define("m_kmart_index","kmartSleepData",c.func(v_kmartSleepData_58,false,None,&[]));
c.define("m_kmart_index","kmartParseHexColor",c.func(v_kmartParseHexColor_63,false,None,&[]));
c.define("m_kmart_index","kmartDpiColorsData",c.func(v_kmartDpiColorsData_67,false,None,&[]));
c.define("m_kmart_index","kmartLightingData",c.func(v_kmartLightingData_77,false,None,&[]));
c.define("m_kmart_index","kmartMotionWakeData",c.func(v_kmartMotionWakeData_92,false,None,&[]));
c.define("m_kmart_index","kmartIn9LightingData",c.func(v_kmartIn9LightingData_94,false,None,&[]));
c.define("m_kmart_index","kmartIn9ButtonActionCode",c.func(v_kmartIn9ButtonActionCode_112,false,None,&[]));
c.define("m_kmart_index","kmartM802ButtonActionCode",c.func(v_kmartM802ButtonActionCode_117,false,None,&[]));
c.define("m_kmart_index","kmartButtonMappingData",c.func(v_kmartButtonMappingData_122,false,None,&[]));
c.define("m_kmart_index","kmartMacroButtonAction",c.func(v_kmartMacroButtonAction_125,false,None,&[]));
c.define("m_kmart_index","kmartMacroEventBytes",c.func(v_kmartMacroEventBytes_129,false,None,&[]));
c.define("m_kmart_index","kmartMacroChunks",c.func(v_kmartMacroChunks_133,false,None,&[]));
c.define("m_kmart_index","KMART_VENDOR_ID",D(9354.0));
c.define("m_kmart_index","KMART_WIRED_PRODUCT_ID",D(23342.0));
c.define("m_kmart_index","KMART_RECEIVER_PRODUCT_ID",D(23343.0));
c.define("m_kmart_index","KMART_PRODUCT_IDS",c.list(&[c.load("m_kmart_index",super::m_kmart_index::init,"KMART_WIRED_PRODUCT_ID")?,c.load("m_kmart_index",super::m_kmart_index::init,"KMART_RECEIVER_PRODUCT_ID")?]));
c.define("m_kmart_index","KMART_USAGE_PAGE",D(65280.0));
c.define("m_kmart_index","KMART_USAGE",D(1.0));
c.define("m_kmart_index","KMART_REPORT_ID",D(12.0));
c.define("m_kmart_index","KMART_REPORT_SIZE",D(32.0));
c.define("m_kmart_index","KMART_MAX_DATA",D(c.num(c.load("m_kmart_index",super::m_kmart_index::init,"KMART_REPORT_SIZE")?)-c.num(D(6.0))));
c.define("m_kmart_index","KMART_COMMAND",c.literal("{\"status\":32,\"dpiStages\":5,\"buttons\":4,\"dpiColors\":6,\"pollingInterval\":7,\"lighting\":8,\"liftOff\":9,\"debounce\":10,\"power\":11,\"motionWakeup\":12,\"macro\":14}")?);
c.define("m_kmart_index","KMART_MODEL_DELUX_M800_PRO",S("M802"));
c.define("m_kmart_index","KMART_MODEL_INPHIC_IN9",S("M9094"));
c.define("m_kmart_index","KMART_SENSOR_PMW3325",D(37.0));
c.define("m_kmart_index","KMART_SENSOR_PAW3370",D(112.0));
c.define("m_kmart_index","KMART_PMW3325_DPI_VALUES",c.list(&{let mut v_v_145=Vec::new();v_v_145.extend(c.items(c.method(c.global("Array"),S("from"),&[c.obj(&[(S("length"),D(49.0))]),c.func(v_callback_146,false,Some(this),&[])])?)?);v_v_145.push(D(c.num(D(110.0))*c.num(D(50.0))));v_v_145.push(D(c.num(D(120.0))*c.num(D(50.0))));v_v_145.push(D(c.num(D(128.0))*c.num(D(50.0))));v_v_145.push(D(c.num(D(140.0))*c.num(D(50.0))));v_v_145.push(D(c.num(D(150.0))*c.num(D(50.0))));v_v_145.push(D(c.num(D(160.0))*c.num(D(50.0))));v_v_145.push(D(c.num(D(170.0))*c.num(D(50.0))));v_v_145.push(D(c.num(D(180.0))*c.num(D(50.0))));v_v_145.push(D(c.num(D(190.0))*c.num(D(50.0))));v_v_145.push(D(c.num(D(200.0))*c.num(D(50.0))));v_v_145}));
c.define("m_kmart_index","KMART_PAW3370_DPI_VALUES",c.list(&{let mut v_v_149=Vec::new();v_v_149.extend(c.items(c.method(c.global("Array"),S("from"),&[c.obj(&[(S("length"),D(200.0))]),c.func(v_callback_150,false,Some(this),&[])])?)?);v_v_149.extend(c.items(c.method(c.global("Array"),S("from"),&[c.obj(&[(S("length"),D(90.0))]),c.func(v_callback_153,false,Some(this),&[])])?)?);v_v_149}));
c.define("m_kmart_index","KMART_DPI_STAGE_COUNT",D(6.0));
c.define("m_kmart_index","KMART_M802_DEBOUNCE_OPTIONS",c.method(c.global("Array"),S("from"),&[c.obj(&[(S("length"),D(16.0))]),c.func(v_callback_156,false,Some(this),&[])])?);
c.define("m_kmart_index","KMART_M802_SLEEP_MINUTES_MIN",D(3.0));
c.define("m_kmart_index","KMART_M802_SLEEP_MINUTES_MAX",D(10.0));
c.define("m_kmart_index","KMART_M802_SLEEP_OPTIONS",c.method(c.global("Array"),S("from"),&[c.obj(&[(S("length"),c.add(D(c.num(c.load("m_kmart_index",super::m_kmart_index::init,"KMART_M802_SLEEP_MINUTES_MAX")?)-c.num(c.load("m_kmart_index",super::m_kmart_index::init,"KMART_M802_SLEEP_MINUTES_MIN")?)),D(1.0)))]),c.func(v_callback_159,false,Some(this),&[])])?);
c.define("m_kmart_index","KMART_M802_LIFT_OFF_LEVELS",c.list(&[S("Low"),S("High")]));
c.define("m_kmart_index","KMART_M802_LIGHTING_MODES",c.list(&[S("Off"),S("Static"),S("Breathing single"),S("Cycling"),S("Neon"),S("Wave")]));
c.define("m_kmart_index","KMART_M802_LIGHTING_BRIGHTNESS_LEVELS",c.list(&[D(25.0),D(50.0),D(75.0),D(100.0)]));
c.define("m_kmart_index","KMART_M802_LIGHTING_SPEEDS",c.list(&[D(1.0),D(2.0),D(3.0)]));
c.define("m_kmart_index","KMART_M802_DEFAULT_DPI_COLORS",c.list(&[S("#ff0000"),S("#0000ff"),S("#00ff00"),S("#ffff00"),S("#ff00ff"),S("#00ffff")]));
c.define("m_kmart_index","KMART_IN9_DEFAULT_STAGES",c.list(&[D(800.0),D(1600.0),D(2400.0),D(3200.0),D(6400.0),D(10000.0)]));
c.define("m_kmart_index","KMART_IN9_DEFAULT_DPI_COLORS",c.list(&[S("#ff0000"),S("#0000ff"),S("#00ff00"),S("#ffff00"),S("#00ffff"),S("#ff00ff")]));
c.define("m_kmart_index","KMART_IN9_BREATHING_PALETTE",c.list(&[S("#ff0000"),S("#00ff00"),S("#0000ff"),S("#00ffff"),S("#ffff00"),S("#ff00ff"),S("#ffffff")]));
c.define("m_kmart_index","KMART_IN9_LIGHTING_MODES",c.list(&[S("Off"),S("Static"),S("Breathing Loop"),S("Neon")]));
c.define("m_kmart_index","KMART_IN9_DEFAULT_SLEEP_MINUTES",D(6.0));
c.define("m_kmart_index","KMART_IN9_BUTTON_ACTIONS",c.literal("[{\"label\":\"Left click\",\"code\":[16,1,0]},{\"label\":\"Right click\",\"code\":[16,2,0]},{\"label\":\"Middle click\",\"code\":[16,4,0]},{\"label\":\"Back\",\"code\":[16,8,0]},{\"label\":\"Forward\",\"code\":[16,16,0]},{\"label\":\"DPI cycle\",\"code\":[64,1,0]}]")?);
c.define("m_kmart_index","KMART_M802_BUTTON_NAMES",c.list(&[S("Left"),S("Right"),S("Middle"),S("Back"),S("Forward"),S("DPI")]));
c.define("m_kmart_index","KMART_M802_DEFAULT_BUTTONS",c.obj(&[(S("Left"),S("Left click")),
(S("Right"),S("Right click")),
(S("Middle"),S("Middle click")),
(S("Back"),S("Back")),
(S("Forward"),S("Forward")),
(S("DPI"),S("DPI cycle"))]));
c.define("m_kmart_index","KMART_M802_BUTTON_ACTIONS",c.literal("[{\"label\":\"Left click\",\"code\":[16,1,0]},{\"label\":\"Right click\",\"code\":[16,2,0]},{\"label\":\"Middle click\",\"code\":[16,4,0]},{\"label\":\"Back\",\"code\":[16,8,0]},{\"label\":\"Forward\",\"code\":[16,16,0]},{\"label\":\"Triple click\",\"code\":[48,50,3]},{\"label\":\"DPI cycle\",\"code\":[64,1,0]},{\"label\":\"DPI +\",\"code\":[64,2,0]},{\"label\":\"DPI -\",\"code\":[64,3,0]},{\"label\":\"Lighting switch\",\"code\":[96,4,0]},{\"label\":\"Play / Pause\",\"code\":[128,205,0]},{\"label\":\"Stop\",\"code\":[128,183,0]},{\"label\":\"Next track\",\"code\":[128,181,0]},{\"label\":\"Previous track\",\"code\":[128,182,0]},{\"label\":\"Mute\",\"code\":[128,226,0]},{\"label\":\"Volume +\",\"code\":[128,233,0]},{\"label\":\"Volume -\",\"code\":[128,234,0]},{\"label\":\"Media player\",\"code\":[128,131,1]},{\"label\":\"Mail\",\"code\":[128,138,1]},{\"label\":\"Calculator\",\"code\":[128,146,1]},{\"label\":\"My Computer\",\"code\":[128,148,1]},{\"label\":\"Copy (Ctrl+C)\",\"code\":[112,1,6]},{\"label\":\"Paste (Ctrl+V)\",\"code\":[112,1,25]},{\"label\":\"Cut (Ctrl+X)\",\"code\":[112,1,27]},{\"label\":\"Undo (Ctrl+Z)\",\"code\":[112,1,29]},{\"label\":\"Select all (Ctrl+A)\",\"code\":[112,1,4]},{\"label\":\"Save (Ctrl+S)\",\"code\":[112,1,22]},{\"label\":\"Close window (Alt+F4)\",\"code\":[112,4,61]},{\"label\":\"Desktop (Win+D)\",\"code\":[112,8,7]},{\"label\":\"Explorer (Win+E)\",\"code\":[112,8,8]},{\"label\":\"Disabled\",\"code\":[0,0,0]}]")?);
c.define("m_kmart_index","KMART_M802_MACRO_MAX_SLOTS",D(15.0));
c.define("m_kmart_index","KMART_M802_MACRO_MAX_EVENTS",D(125.0));
c.define("m_kmart_index","M802_LIGHTING_MODE_CODE",c.obj(&[(S("Off"),D(0.0)),
(S("Cycling"),D(1.0)),
(S("Breathing single"),D(2.0)),
(S("Static"),D(3.0)),
(S("Neon"),D(4.0)),
(S("Wave"),D(9.0))]));
c.define("m_kmart_index","IN9_LIGHTING_MODE_CODE",c.obj(&[(S("Off"),D(0.0)),
(S("Breathing Loop"),D(2.0)),
(S("Static"),D(3.0)),
(S("Neon"),D(4.0))]));
c.define("m_kmart_index","POLLING_INTERVALS",c.obj(&[(S("125"),D(8.0)),
(S("250"),D(4.0)),
(S("500"),D(2.0)),
(S("1000"),D(1.0))]));
c.define("m_kmart_index","KMART_POLLING_RATES",c.list(&[D(125.0),D(250.0),D(500.0),D(1000.0)]));
Ok(U)
}
// callback @ 210
fn v_callback_11(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_bytes_10=caps[0];
let v_value_12=Cell::new(U);
let v_index_13=Cell::new(U);
store(&v_value_12,arg(args,0));
store(&v_index_13,arg(args,1));
{

if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_value_12.get()])?));if !c.truth(left){B(c.cmp(v_value_12.get(),D(0.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_value_12.get(),D(255.0))>0.0)}else{left}}){return Err(c.new_(c.global("RangeError"),&[S("Invalid Kmart payload byte.")])?);}
let _={let obj=c.val(v_bytes_10);let key=c.add(D(6.0),v_index_13.get());c.set(obj,key,v_value_12.get())?};
}
Ok(U)
}
// kmartRequest @ 198
fn v_kmartRequest_1(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_command_2=Cell::new(U);
let v_sequence_3=Cell::new(U);
let v_data_4=Cell::new(U);
let v_write_5=Cell::new(U);
let v_chunk_6=Cell::new(U);
store(&v_command_2,arg(args,0));
store(&v_sequence_3,arg(args,1));
let v_v_7=arg(args,2);store(&v_data_4,if v_v_7.undef(){c.list(&[])}else{v_v_7});
let v_v_8=arg(args,3);store(&v_write_5,if v_v_8.undef(){B(false)}else{v_v_8});
let v_v_9=arg(args,4);store(&v_chunk_6,if v_v_9.undef(){D(1.0)}else{v_v_9});
{
let v_bytes_10=c.slot(U);
if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_command_2.get()])?));if !c.truth(left){B(c.cmp(v_command_2.get(),D(1.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_command_2.get(),D(255.0))>0.0)}else{left}}){return Err(c.new_(c.global("RangeError"),&[S("Invalid Kmart command.")])?);}
if c.truth(B(c.cmp(c.get(v_data_4.get(),S("length"))?,c.load("m_kmart_index",super::m_kmart_index::init,"KMART_MAX_DATA")?)>0.0)){return Err(c.new_(c.global("RangeError"),&[S("Kmart payload too long.")])?);}
c.assign(v_bytes_10,c.new_(c.global("Uint8Array"),&[c.load("m_kmart_index",super::m_kmart_index::init,"KMART_REPORT_SIZE")?])?);
let _={let obj=c.val(v_bytes_10);let key=D(0.0);c.set(obj,key,D(1.0))?};
let _={let obj=c.val(v_bytes_10);let key=D(1.0);c.set(obj,key,v_command_2.get())?};
let _={let obj=c.val(v_bytes_10);let key=D(3.0);c.set(obj,key,D((c.int(v_sequence_3.get())&c.int(D(255.0)))as f64))?};
if c.truth(v_write_5.get()){{

let _={let obj=c.val(v_bytes_10);let key=D(4.0);c.set(obj,key,D((c.int(v_chunk_6.get())&c.int(D(255.0)))as f64))?};
let _={let obj=c.val(v_bytes_10);let key=D(5.0);c.set(obj,key,c.get(v_data_4.get(),S("length"))?)?};
let _=c.method(v_data_4.get(),S("forEach"),&[c.func(v_callback_11,false,Some(this),&[v_bytes_10])])?;
}}
return Ok(c.val(v_bytes_10));
}
Ok(U)
}
// kmartPayload @ 219
fn v_kmartPayload_14(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_source_15=Cell::new(U);
store(&v_source_15,arg(args,0));
{
let v_bytes_16=Cell::new(U);
store(&v_bytes_16,{if c.truth(B(c.is_a(v_source_15.get(),c.global("Uint8Array")))){v_source_15.get()}else{c.new_(c.global("Uint8Array"),&[c.get(v_source_15.get(),S("buffer"))?,c.get(v_source_15.get(),S("byteOffset"))?,c.get(v_source_15.get(),S("byteLength"))?])?}});
return Ok({if c.truth({let left=B(c.eq(c.get(v_bytes_16.get(),D(0.0))?,c.load("m_kmart_index",super::m_kmart_index::init,"KMART_REPORT_ID")?));if c.truth(left){B(c.eq(c.get(v_bytes_16.get(),D(1.0))?,D(1.0)))}else{left}}){c.method(v_bytes_16.get(),S("subarray"),&[D(1.0)])?}else{v_bytes_16.get()}});
}
Ok(U)
}
// kmartPollingInterval @ 225
fn v_kmartPollingInterval_17(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_rateHz_18=Cell::new(U);
store(&v_rateHz_18,arg(args,0));
{
let v_interval_19=Cell::new(U);
store(&v_interval_19,c.get(c.load("m_kmart_index",super::m_kmart_index::init,"POLLING_INTERVALS")?,v_rateHz_18.get())?);
if c.truth(B(!c.truth(v_interval_19.get()))){return Err(c.new_(c.global("RangeError"),&[c.concat(&[S("Unsupported Kmart polling rate "),v_rateHz_18.get(),S(".")])])?);}
return Ok(v_interval_19.get());
}
Ok(U)
}
// callback @ 232
fn v_callback_23(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_intervalMs_21=caps[0];
let v_interval_24=Cell::new(U);
let v_v_25=arg(args,0);store(&v_interval_24,c.get(v_v_25,D(1.0))?);
Ok(B(c.eq(v_interval_24.get(),c.val(v_intervalMs_21))))
}
// kmartPollingRate @ 231
fn v_kmartPollingRate_20(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_intervalMs_21=c.slot(U);
c.assign(v_intervalMs_21,arg(args,0));
{
let v_entry_22=Cell::new(U);
store(&v_entry_22,c.method(c.method(c.global("Object"),S("entries"),&[c.load("m_kmart_index",super::m_kmart_index::init,"POLLING_INTERVALS")?])?,S("find"),&[c.func(v_callback_23,false,Some(this),&[v_intervalMs_21])])?);
return Ok({if c.truth(v_entry_22.get()){c.call(c.global("Number"),U,&[c.get(v_entry_22.get(),D(0.0))?])?}else{Null}});
}
Ok(U)
}
// kmartDecodeStatus @ 235
fn v_kmartDecodeStatus_26(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_source_27=Cell::new(U);
store(&v_source_27,arg(args,0));
{
let v_bytes_28=Cell::new(U);
let v_tag_29=Cell::new(U);
let v_extraByte_30=Cell::new(U);
let v_extraChar_31=Cell::new(U);
let v_stageByte_32=Cell::new(U);
store(&v_bytes_28,c.call(c.load("m_kmart_index",super::m_kmart_index::init,"kmartPayload")?,U,&[v_source_27.get()])?);
if c.truth({let left=B(c.cmp(c.get(v_bytes_28.get(),S("length"))?,D(21.0))<0.0);if !c.truth(left){B(!c.eq(c.get(v_bytes_28.get(),D(1.0))?,c.get(c.load("m_kmart_index",super::m_kmart_index::init,"KMART_COMMAND")?,S("status"))?))}else{left}}){return Err(c.new_(c.global("Error"),&[S("Invalid Kmart status reply.")])?);}
store(&v_tag_29,c.method(c.global("String"),S("fromCharCode"),&[c.get(v_bytes_28.get(),D(7.0))?,c.get(v_bytes_28.get(),D(8.0))?,c.get(v_bytes_28.get(),D(9.0))?,c.get(v_bytes_28.get(),D(10.0))?])?);
if c.truth(B(!c.eq(c.get(v_tag_29.get(),D(0.0))?,S("M")))){return Err(c.new_(c.global("Error"),&[S("Kmart status reply has an unknown signature.")])?);}
store(&v_extraByte_30,c.get(v_bytes_28.get(),D(11.0))?);
store(&v_extraChar_31,{if c.truth({let left={let left={let left=B(c.cmp(v_extraByte_30.get(),D(48.0))>=0.0);if c.truth(left){B(c.cmp(v_extraByte_30.get(),D(57.0))<=0.0)}else{left}};if !c.truth(left){{let left=B(c.cmp(v_extraByte_30.get(),D(65.0))>=0.0);if c.truth(left){B(c.cmp(v_extraByte_30.get(),D(90.0))<=0.0)}else{left}}}else{left}};if !c.truth(left){{let left=B(c.cmp(v_extraByte_30.get(),D(97.0))>=0.0);if c.truth(left){B(c.cmp(v_extraByte_30.get(),D(122.0))<=0.0)}else{left}}}else{left}}){c.method(c.global("String"),S("fromCharCode"),&[v_extraByte_30.get()])?}else{S("")}});
store(&v_stageByte_32,c.get(v_bytes_28.get(),D(15.0))?);
return Ok(c.obj(&[(S("linked"),{let left=B(c.eq(c.get(v_bytes_28.get(),D(2.0))?,D(0.0)));if c.truth(left){B(c.eq(c.get(v_bytes_28.get(),D(20.0))?,D(1.0)))}else{left}}),
(S("modelTag"),v_tag_29.get()),
(S("firmwareTag"),c.add(v_tag_29.get(),v_extraChar_31.get())),
(S("sensor"),c.get(v_bytes_28.get(),D(14.0))?),
(S("activeStage"),c.method(c.global("Math"),S("max"),&[D(0.0),D(c.num(D((c.int(v_stageByte_32.get())>>(c.int(D(4.0))&31))as f64))-c.num(D(1.0)))])?),
(S("enabledStageCount"),D((c.int(v_stageByte_32.get())&c.int(D(15.0)))as f64)),
(S("pollingRateHz"),c.call(c.load("m_kmart_index",super::m_kmart_index::init,"kmartPollingRate")?,U,&[c.get(v_bytes_28.get(),D(16.0))?])?),
(S("batteryPercent"),{if c.truth(B(c.eq(c.get(v_bytes_28.get(),D(18.0))?,D(2.0)))){D(100.0)}else{c.method(c.global("Math"),S("min"),&[D(100.0),c.get(v_bytes_28.get(),D(17.0))?])?}}),
(S("chargeState"),c.get(v_bytes_28.get(),D(18.0))?)]));
}
Ok(U)
}
// kmartPmw3325DpiCode @ 263
fn v_kmartPmw3325DpiCode_33(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_dpi_34=Cell::new(U);
store(&v_dpi_34,arg(args,0));
{
let v_index_35=Cell::new(U);
store(&v_index_35,c.method(c.load("m_kmart_index",super::m_kmart_index::init,"KMART_PMW3325_DPI_VALUES")?,S("indexOf"),&[v_dpi_34.get()])?);
if c.truth(B(c.cmp(v_index_35.get(),D(0.0))<0.0)){return Err(c.new_(c.global("RangeError"),&[c.concat(&[S("DPI "),v_dpi_34.get(),S(" is not on the Kmart PMW3325 ladder.")])])?);}
return Ok(c.add(v_index_35.get(),D(1.0)));
}
Ok(U)
}
// kmartPaw3370DpiCode @ 270
fn v_kmartPaw3370DpiCode_36(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_dpi_37=Cell::new(U);
store(&v_dpi_37,arg(args,0));
{
let v_index_38=Cell::new(U);
store(&v_index_38,c.method(c.load("m_kmart_index",super::m_kmart_index::init,"KMART_PAW3370_DPI_VALUES")?,S("indexOf"),&[v_dpi_37.get()])?);
if c.truth(B(c.cmp(v_index_38.get(),D(0.0))<0.0)){return Err(c.new_(c.global("RangeError"),&[c.concat(&[S("DPI "),v_dpi_37.get(),S(" is not on the PAW3370 / M802 ladder.")])])?);}
return Ok(v_index_38.get());
}
Ok(U)
}
// kmartDpiValuesForSensor @ 277
fn v_kmartDpiValuesForSensor_39(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_sensor_40=Cell::new(U);
store(&v_sensor_40,arg(args,0));
{

if c.truth(B(c.eq(v_sensor_40.get(),c.load("m_kmart_index",super::m_kmart_index::init,"KMART_SENSOR_PMW3325")?))){return Ok(c.load("m_kmart_index",super::m_kmart_index::init,"KMART_PMW3325_DPI_VALUES")?);}
if c.truth(B(c.eq(v_sensor_40.get(),c.load("m_kmart_index",super::m_kmart_index::init,"KMART_SENSOR_PAW3370")?))){return Ok(c.load("m_kmart_index",super::m_kmart_index::init,"KMART_PAW3370_DPI_VALUES")?);}
return Ok(Null);
}
Ok(U)
}
// callback @ 307
fn v_callback_50(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_encodeDpi_48=caps[0];
let v_data_49=caps[1];
let v_dpi_51=Cell::new(U);
let v_index_52=Cell::new(U);
store(&v_dpi_51,arg(args,0));
store(&v_index_52,arg(args,1));
{
let v_code_53=Cell::new(U);
store(&v_code_53,c.call(c.val(v_encodeDpi_48),U,&[v_dpi_51.get()])?);
let _={let obj=c.val(v_data_49);let key=c.add(D(2.0),D(c.num(v_index_52.get())*c.num(D(2.0))));c.set(obj,key,D((c.int(v_code_53.get())&c.int(D(255.0)))as f64))?};
let _={let obj=c.val(v_data_49);let key=c.add(D(3.0),D(c.num(v_index_52.get())*c.num(D(2.0))));c.set(obj,key,D((c.int(v_code_53.get())>>(c.int(D(8.0))&31))as f64))?};
}
Ok(U)
}
// kmartDpiStagesData @ 288
fn v_kmartDpiStagesData_41(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_stagesDpi_42=Cell::new(U);
let v_activeStage_43=Cell::new(U);
let v_enabledCount_44=Cell::new(U);
let v_sensor_45=Cell::new(U);
store(&v_stagesDpi_42,arg(args,0));
store(&v_activeStage_43,arg(args,1));
let v_v_46=arg(args,2);store(&v_enabledCount_44,if v_v_46.undef(){c.get(v_stagesDpi_42.get(),S("length"))?}else{v_v_46});
let v_v_47=arg(args,3);store(&v_sensor_45,if v_v_47.undef(){c.load("m_kmart_index",super::m_kmart_index::init,"KMART_SENSOR_PMW3325")?}else{v_v_47});
{
let v_encodeDpi_48=c.slot(U);
let v_data_49=c.slot(U);
if c.truth({let left=B(c.cmp(c.get(v_stagesDpi_42.get(),S("length"))?,D(1.0))<0.0);if !c.truth(left){B(c.cmp(c.get(v_stagesDpi_42.get(),S("length"))?,c.load("m_kmart_index",super::m_kmart_index::init,"KMART_DPI_STAGE_COUNT")?)>0.0)}else{left}}){return Err(c.new_(c.global("RangeError"),&[S("Kmart supports 1–6 DPI stages.")])?);}
if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_enabledCount_44.get()])?));if !c.truth(left){B(c.cmp(v_enabledCount_44.get(),D(1.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_enabledCount_44.get(),c.get(v_stagesDpi_42.get(),S("length"))?)>0.0)}else{left}}){{

return Err(c.new_(c.global("RangeError"),&[S("Enabled DPI stage count is out of range.")])?);
}}
if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_activeStage_43.get()])?));if !c.truth(left){B(c.cmp(v_activeStage_43.get(),D(0.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_activeStage_43.get(),v_enabledCount_44.get())>=0.0)}else{left}}){{

return Err(c.new_(c.global("RangeError"),&[S("Active DPI stage is out of range.")])?);
}}
c.assign(v_encodeDpi_48,{if c.truth(B(c.eq(v_sensor_45.get(),c.load("m_kmart_index",super::m_kmart_index::init,"KMART_SENSOR_PAW3370")?))){c.load("m_kmart_index",super::m_kmart_index::init,"kmartPaw3370DpiCode")?}else{{if c.truth(B(c.eq(v_sensor_45.get(),c.load("m_kmart_index",super::m_kmart_index::init,"KMART_SENSOR_PMW3325")?))){c.load("m_kmart_index",super::m_kmart_index::init,"kmartPmw3325DpiCode")?}else{Null}}}});
if c.truth(B(!c.truth(c.val(v_encodeDpi_48)))){return Err(c.new_(c.global("RangeError"),&[c.concat(&[S("Unsupported sensor code 0x"),c.method(v_sensor_45.get(),S("toString"),&[D(16.0)])?,S(".")])])?);}
c.assign(v_data_49,c.method(c.new_(c.global("Array"),&[D(18.0)])?,S("fill"),&[D(0.0)])?);
let _={let obj=c.val(v_data_49);let key=D(0.0);c.set(obj,key,D((c.int(D((c.int(c.add(v_activeStage_43.get(),D(1.0)))<<(c.int(D(4.0))&31))as f64))|c.int(v_enabledCount_44.get()))as f64))?};
let _={let obj=c.val(v_data_49);let key=D(1.0);c.set(obj,key,D(c.num(D((c.int(D(1.0))<<(c.int(v_enabledCount_44.get())&31))as f64))-c.num(D(1.0))))?};
let _=c.method(v_stagesDpi_42.get(),S("forEach"),&[c.func(v_callback_50,false,Some(this),&[v_encodeDpi_48,v_data_49])])?;
return Ok(c.val(v_data_49));
}
Ok(U)
}
// kmartLiftOffData @ 315
fn v_kmartLiftOffData_54(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_level_55=Cell::new(U);
store(&v_level_55,arg(args,0));
{

if c.truth(B(c.eq(v_level_55.get(),S("Low")))){return Ok(c.list(&[D(1.0)]));}
if c.truth(B(c.eq(v_level_55.get(),S("High")))){return Ok(c.list(&[D(2.0)]));}
return Err(c.new_(c.global("RangeError"),&[c.concat(&[S("Unsupported M802 lift-off distance "),c.call(c.global("String"),U,&[v_level_55.get()])?,S(".")])])?);
}
Ok(U)
}
// kmartDebounceData @ 323
fn v_kmartDebounceData_56(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_ms_57=Cell::new(U);
store(&v_ms_57,arg(args,0));
{

if c.truth({let left={let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_ms_57.get()])?));if !c.truth(left){B(c.cmp(v_ms_57.get(),D(0.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_ms_57.get(),D(30.0))>0.0)}else{left}};if !c.truth(left){B(!c.eq(D(c.num(v_ms_57.get())%c.num(D(2.0))),D(0.0)))}else{left}}){{

return Err(c.new_(c.global("RangeError"),&[c.concat(&[S("Unsupported M802 debounce time "),v_ms_57.get(),S(" ms (expected even 0–30 ms).")])])?);
}}
return Ok(c.list(&[v_ms_57.get()]));
}
Ok(U)
}
// kmartSleepData @ 330
fn v_kmartSleepData_58(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_seconds_59=Cell::new(U);
let v_lightOffWhileMoving_60=Cell::new(U);
store(&v_seconds_59,arg(args,0));
let v_v_61=arg(args,1);store(&v_lightOffWhileMoving_60,if v_v_61.undef(){B(false)}else{v_v_61});
{
let v_minutes_62=Cell::new(U);
store(&v_minutes_62,D(c.num(v_seconds_59.get())/c.num(D(60.0))));
if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_minutes_62.get()])?));if !c.truth(left){B(c.cmp(v_minutes_62.get(),c.load("m_kmart_index",super::m_kmart_index::init,"KMART_M802_SLEEP_MINUTES_MIN")?)<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_minutes_62.get(),c.load("m_kmart_index",super::m_kmart_index::init,"KMART_M802_SLEEP_MINUTES_MAX")?)>0.0)}else{left}}){{

return Err(c.new_(c.global("RangeError"),&[c.concat(&[S("Unsupported M802 sleep timeout "),v_seconds_59.get(),S(" s (expected "),c.load("m_kmart_index",super::m_kmart_index::init,"KMART_M802_SLEEP_MINUTES_MIN")?,S("–"),c.load("m_kmart_index",super::m_kmart_index::init,"KMART_M802_SLEEP_MINUTES_MAX")?,S(" whole minutes).")])])?);
}}
return Ok(c.list(&[v_minutes_62.get(),{if c.truth(v_lightOffWhileMoving_60.get()){D(1.0)}else{D(0.0)}}]));
}
Ok(U)
}
// kmartParseHexColor @ 340
fn v_kmartParseHexColor_63(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_hex_64=Cell::new(U);
store(&v_hex_64,arg(args,0));
{
let v_match_65=Cell::new(U);
let v_value_66=Cell::new(U);
store(&v_match_65,c.method(c.pattern("^#?([0-9a-f]{6})$","i"),S("exec"),&[c.method(v_hex_64.get(),S("trim"),&[])?])?);
if c.truth(B(!c.truth(v_match_65.get()))){return Err(c.new_(c.global("RangeError"),&[c.concat(&[S("Invalid RGB hex colour \""),v_hex_64.get(),S("\".")])])?);}
store(&v_value_66,c.method(c.global("Number"),S("parseInt"),&[c.get(v_match_65.get(),D(1.0))?,D(16.0)])?);
return Ok(c.list(&[D((c.int(D((c.int(v_value_66.get())>>(c.int(D(16.0))&31))as f64))&c.int(D(255.0)))as f64),D((c.int(D((c.int(v_value_66.get())>>(c.int(D(8.0))&31))as f64))&c.int(D(255.0)))as f64),D((c.int(v_value_66.get())&c.int(D(255.0)))as f64)]));
}
Ok(U)
}
// callback @ 353
fn v_callback_70(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_data_69=caps[0];
let v_hex_71=Cell::new(U);
let v_index_72=Cell::new(U);
store(&v_hex_71,arg(args,0));
store(&v_index_72,arg(args,1));
{
let v_r_73=Cell::new(U);
let v_g_74=Cell::new(U);
let v_b_75=Cell::new(U);
let v_v_76=c.call(c.load("m_kmart_index",super::m_kmart_index::init,"kmartParseHexColor")?,U,&[v_hex_71.get()])?;store(&v_r_73,c.get(v_v_76,D(0.0))?);store(&v_g_74,c.get(v_v_76,D(1.0))?);store(&v_b_75,c.get(v_v_76,D(2.0))?);
let _={let obj=c.val(v_data_69);let key=D(c.num(v_index_72.get())*c.num(D(3.0)));c.set(obj,key,v_r_73.get())?};
let _={let obj=c.val(v_data_69);let key=c.add(D(c.num(v_index_72.get())*c.num(D(3.0))),D(1.0));c.set(obj,key,v_g_74.get())?};
let _={let obj=c.val(v_data_69);let key=c.add(D(c.num(v_index_72.get())*c.num(D(3.0))),D(2.0));c.set(obj,key,v_b_75.get())?};
}
Ok(U)
}
// kmartDpiColorsData @ 348
fn v_kmartDpiColorsData_67(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_colorsHex_68=Cell::new(U);
store(&v_colorsHex_68,arg(args,0));
{
let v_data_69=c.slot(U);
if c.truth({let left=B(c.cmp(c.get(v_colorsHex_68.get(),S("length"))?,D(1.0))<0.0);if !c.truth(left){B(c.cmp(c.get(v_colorsHex_68.get(),S("length"))?,D(8.0))>0.0)}else{left}}){{

return Err(c.new_(c.global("RangeError"),&[S("M802 DPI colours accept 1–8 entries.")])?);
}}
c.assign(v_data_69,c.method(c.new_(c.global("Array"),&[D(24.0)])?,S("fill"),&[D(255.0)])?);
let _=c.method(v_colorsHex_68.get(),S("forEach"),&[c.func(v_callback_70,false,Some(this),&[v_data_69])])?;
return Ok(c.val(v_data_69));
}
Ok(U)
}
// kmartLightingData @ 365
fn v_kmartLightingData_77(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_options_78=Cell::new(U);
store(&v_options_78,arg(args,0));
{
let v_code_79=Cell::new(U);
let v_brightnessPct_80=Cell::new(U);
let v_brightnessIndex_81=Cell::new(U);
let v_speed_82=Cell::new(U);
let v_levelByte_83=Cell::new(U);
store(&v_code_79,c.get(c.load("m_kmart_index",super::m_kmart_index::init,"M802_LIGHTING_MODE_CODE")?,c.get(v_options_78.get(),S("mode"))?)?);
if c.truth(B(c.eq(v_code_79.get(),U))){{

return Err(c.new_(c.global("RangeError"),&[c.concat(&[S("Unsupported M802 lighting mode \""),c.call(c.global("String"),U,&[c.get(v_options_78.get(),S("mode"))?])?,S("\".")])])?);
}}
store(&v_brightnessPct_80,{let left=c.get(v_options_78.get(),S("brightness"))?;if left.nil(){D(100.0)}else{left}});
store(&v_brightnessIndex_81,c.method(c.load("m_kmart_index",super::m_kmart_index::init,"KMART_M802_LIGHTING_BRIGHTNESS_LEVELS")?,S("indexOf"),&[v_brightnessPct_80.get()])?);
if c.truth(B(c.cmp(v_brightnessIndex_81.get(),D(0.0))<0.0)){{

return Err(c.new_(c.global("RangeError"),&[c.concat(&[S("Unsupported M802 lighting brightness "),v_brightnessPct_80.get(),S("%.")])])?);
}}
store(&v_speed_82,{let left=c.get(v_options_78.get(),S("speed"))?;if left.nil(){D(2.0)}else{left}});
if c.truth(B(!c.truth(c.method(c.load("m_kmart_index",super::m_kmart_index::init,"KMART_M802_LIGHTING_SPEEDS")?,S("includes"),&[v_speed_82.get()])?))){{

return Err(c.new_(c.global("RangeError"),&[c.concat(&[S("Unsupported M802 lighting speed "),v_speed_82.get(),S(".")])])?);
}}
store(&v_levelByte_83,D((c.int(D((c.int(c.add(v_brightnessIndex_81.get(),D(1.0)))<<(c.int(D(4.0))&31))as f64))|c.int(v_speed_82.get()))as f64));
if c.truth(B(c.eq(c.get(v_options_78.get(),S("mode"))?,S("Cycling")))){return Ok(c.list(&[v_code_79.get(),v_levelByte_83.get(),D(0.0)]));}
if c.truth(B(c.eq(c.get(v_options_78.get(),S("mode"))?,S("Static")))){{
let v_r_84=Cell::new(U);
let v_g_85=Cell::new(U);
let v_b_86=Cell::new(U);
let v_v_87=c.call(c.load("m_kmart_index",super::m_kmart_index::init,"kmartParseHexColor")?,U,&[{let left=c.get(v_options_78.get(),S("color"))?;if left.nil(){S("#ff0000")}else{left}}])?;store(&v_r_84,c.get(v_v_87,D(0.0))?);store(&v_g_85,c.get(v_v_87,D(1.0))?);store(&v_b_86,c.get(v_v_87,D(2.0))?);
return Ok(c.list(&[v_code_79.get(),v_levelByte_83.get(),v_r_84.get(),v_g_85.get(),v_b_86.get()]));
}}
if c.truth(B(c.eq(c.get(v_options_78.get(),S("mode"))?,S("Breathing single")))){{
let v_r_88=Cell::new(U);
let v_g_89=Cell::new(U);
let v_b_90=Cell::new(U);
let v_v_91=c.call(c.load("m_kmart_index",super::m_kmart_index::init,"kmartParseHexColor")?,U,&[{let left=c.get(v_options_78.get(),S("color"))?;if left.nil(){S("#ff0000")}else{left}}])?;store(&v_r_88,c.get(v_v_91,D(0.0))?);store(&v_g_89,c.get(v_v_91,D(1.0))?);store(&v_b_90,c.get(v_v_91,D(2.0))?);
return Ok(c.list(&[v_code_79.get(),v_levelByte_83.get(),D(1.0),v_r_88.get(),v_g_89.get(),v_b_90.get()]));
}}
return Ok(c.list(&[v_code_79.get(),v_levelByte_83.get()]));
}
Ok(U)
}
// kmartMotionWakeData @ 393
fn v_kmartMotionWakeData_92(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_enabled_93=Cell::new(U);
store(&v_enabled_93,arg(args,0));
{

return Ok(c.list(&[{if c.truth(v_enabled_93.get()){D(1.0)}else{D(0.0)}}]));
}
Ok(U)
}
// kmartIn9LightingData @ 403
fn v_kmartIn9LightingData_94(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_options_95=Cell::new(U);
store(&v_options_95,arg(args,0));
{
let v_code_96=Cell::new(U);
let v_defaultBrightness_97=Cell::new(U);
let v_brightnessPct_98=Cell::new(U);
let v_brightnessIndex_99=Cell::new(U);
let v_speed_100=Cell::new(U);
let v_levelByte_101=Cell::new(U);
store(&v_code_96,c.get(c.load("m_kmart_index",super::m_kmart_index::init,"IN9_LIGHTING_MODE_CODE")?,c.get(v_options_95.get(),S("mode"))?)?);
if c.truth(B(c.eq(v_code_96.get(),U))){{

return Err(c.new_(c.global("RangeError"),&[c.concat(&[S("Unsupported INPHIC IN9 lighting mode \""),c.call(c.global("String"),U,&[c.get(v_options_95.get(),S("mode"))?])?,S("\".")])])?);
}}
store(&v_defaultBrightness_97,{if c.truth(B(c.eq(c.get(v_options_95.get(),S("mode"))?,S("Static")))){D(100.0)}else{D(50.0)}});
store(&v_brightnessPct_98,{let left=c.get(v_options_95.get(),S("brightness"))?;if left.nil(){v_defaultBrightness_97.get()}else{left}});
store(&v_brightnessIndex_99,c.method(c.load("m_kmart_index",super::m_kmart_index::init,"KMART_M802_LIGHTING_BRIGHTNESS_LEVELS")?,S("indexOf"),&[v_brightnessPct_98.get()])?);
if c.truth(B(c.cmp(v_brightnessIndex_99.get(),D(0.0))<0.0)){{

return Err(c.new_(c.global("RangeError"),&[c.concat(&[S("Unsupported INPHIC IN9 lighting brightness "),v_brightnessPct_98.get(),S("%.")])])?);
}}
store(&v_speed_100,{let left=c.get(v_options_95.get(),S("speed"))?;if left.nil(){D(2.0)}else{left}});
if c.truth(B(!c.truth(c.method(c.load("m_kmart_index",super::m_kmart_index::init,"KMART_M802_LIGHTING_SPEEDS")?,S("includes"),&[v_speed_100.get()])?))){{

return Err(c.new_(c.global("RangeError"),&[c.concat(&[S("Unsupported INPHIC IN9 lighting speed "),v_speed_100.get(),S(".")])])?);
}}
store(&v_levelByte_101,D((c.int(D((c.int(c.add(v_brightnessIndex_99.get(),D(1.0)))<<(c.int(D(4.0))&31))as f64))|c.int(v_speed_100.get()))as f64));
if c.truth(B(c.eq(c.get(v_options_95.get(),S("mode"))?,S("Static")))){{
let v_r_102=Cell::new(U);
let v_g_103=Cell::new(U);
let v_b_104=Cell::new(U);
let v_v_105=c.call(c.load("m_kmart_index",super::m_kmart_index::init,"kmartParseHexColor")?,U,&[{let left=c.get(v_options_95.get(),S("color"))?;if left.nil(){S("#ff00ff")}else{left}}])?;store(&v_r_102,c.get(v_v_105,D(0.0))?);store(&v_g_103,c.get(v_v_105,D(1.0))?);store(&v_b_104,c.get(v_v_105,D(2.0))?);
return Ok(c.list(&[v_code_96.get(),v_levelByte_101.get(),v_r_102.get(),v_g_103.get(),v_b_104.get()]));
}}
if c.truth(B(c.eq(c.get(v_options_95.get(),S("mode"))?,S("Breathing Loop")))){{
let v_palette_106=Cell::new(U);
let v_rgb_107=Cell::new(U);
store(&v_palette_106,{if c.truth({let left=c.get(v_options_95.get(),S("palette"))?;if c.truth(left){B(c.cmp(c.get(c.get(v_options_95.get(),S("palette"))?,S("length"))?,D(0.0))>0.0)}else{left}}){c.get(v_options_95.get(),S("palette"))?}else{c.load("m_kmart_index",super::m_kmart_index::init,"KMART_IN9_BREATHING_PALETTE")?}});
if c.truth(B(c.cmp(c.get(v_palette_106.get(),S("length"))?,D(7.0))>0.0)){{

return Err(c.new_(c.global("RangeError"),&[S("INPHIC IN9 breathing palette supports 1–7 colours.")])?);
}}
store(&v_rgb_107,c.list(&[]));
{'v_loop_108: for elem in c.items(v_palette_106.get())?{c.step()?;let v_hex_109=Cell::new(U);store(&v_hex_109,elem);'v_loop_108_next: {let _=c.method(v_rgb_107.get(),S("push"),&{let mut v_v_110=Vec::new();v_v_110.extend(c.items(c.call(c.load("m_kmart_index",super::m_kmart_index::init,"kmartParseHexColor")?,U,&[v_hex_109.get()])?)?);v_v_110})?;}}}
return Ok(c.list(&{let mut v_v_111=Vec::new();v_v_111.push(v_code_96.get());v_v_111.push(v_levelByte_101.get());v_v_111.push(c.get(v_palette_106.get(),S("length"))?);v_v_111.extend(c.items(v_rgb_107.get())?);v_v_111}));
}}
return Ok(c.list(&[v_code_96.get(),v_levelByte_101.get()]));
}
Ok(U)
}
// callback @ 437
fn v_callback_115(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_label_113=caps[0];
let v_entry_116=Cell::new(U);
store(&v_entry_116,arg(args,0));
Ok(B(c.eq(c.get(v_entry_116.get(),S("label"))?,c.val(v_label_113))))
}
// kmartIn9ButtonActionCode @ 436
fn v_kmartIn9ButtonActionCode_112(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_label_113=c.slot(U);
c.assign(v_label_113,arg(args,0));
{

return Ok({let left='v_opt_114: {c.get({let optional=c.method(c.load("m_kmart_index",super::m_kmart_index::init,"KMART_IN9_BUTTON_ACTIONS")?,S("find"),&[c.func(v_callback_115,false,Some(this),&[v_label_113])])?;if optional.nil(){break 'v_opt_114 U;}optional},S("code"))?};if left.nil(){Null}else{left}});
}
Ok(U)
}
// callback @ 441
fn v_callback_120(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_label_118=caps[0];
let v_entry_121=Cell::new(U);
store(&v_entry_121,arg(args,0));
Ok(B(c.eq(c.get(v_entry_121.get(),S("label"))?,c.val(v_label_118))))
}
// kmartM802ButtonActionCode @ 440
fn v_kmartM802ButtonActionCode_117(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_label_118=c.slot(U);
c.assign(v_label_118,arg(args,0));
{

return Ok({let left='v_opt_119: {c.get({let optional=c.method(c.load("m_kmart_index",super::m_kmart_index::init,"KMART_M802_BUTTON_ACTIONS")?,S("find"),&[c.func(v_callback_120,false,Some(this),&[v_label_118])])?;if optional.nil(){break 'v_opt_119 U;}optional},S("code"))?};if left.nil(){Null}else{left}});
}
Ok(U)
}
// kmartButtonMappingData @ 444
fn v_kmartButtonMappingData_122(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_buttonIndex_123=Cell::new(U);
let v_action_124=Cell::new(U);
store(&v_buttonIndex_123,arg(args,0));
store(&v_action_124,arg(args,1));
{

if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_buttonIndex_123.get()])?));if !c.truth(left){B(c.cmp(v_buttonIndex_123.get(),D(0.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_buttonIndex_123.get(),c.get(c.load("m_kmart_index",super::m_kmart_index::init,"KMART_M802_BUTTON_NAMES")?,S("length"))?)>=0.0)}else{left}}){{

return Err(c.new_(c.global("RangeError"),&[c.concat(&[S("Invalid M802 button index "),v_buttonIndex_123.get(),S(".")])])?);
}}
return Ok(c.list(&[v_buttonIndex_123.get(),c.get(v_action_124.get(),D(0.0))?,c.get(v_action_124.get(),D(1.0))?,c.get(v_action_124.get(),D(2.0))?]));
}
Ok(U)
}
// kmartMacroButtonAction @ 454
fn v_kmartMacroButtonAction_125(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_slot_126=Cell::new(U);
let v_repeat_127=Cell::new(U);
store(&v_slot_126,arg(args,0));
let v_v_128=arg(args,1);store(&v_repeat_127,if v_v_128.undef(){D(1.0)}else{v_v_128});
{

if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_slot_126.get()])?));if !c.truth(left){B(c.cmp(v_slot_126.get(),D(1.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_slot_126.get(),c.load("m_kmart_index",super::m_kmart_index::init,"KMART_M802_MACRO_MAX_SLOTS")?)>0.0)}else{left}}){{

return Err(c.new_(c.global("RangeError"),&[c.concat(&[S("M802 macro slot must be 1–"),c.load("m_kmart_index",super::m_kmart_index::init,"KMART_M802_MACRO_MAX_SLOTS")?,S(".")])])?);
}}
if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_repeat_127.get()])?));if !c.truth(left){B(c.cmp(v_repeat_127.get(),D(1.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_repeat_127.get(),D(255.0))>0.0)}else{left}}){{

return Err(c.new_(c.global("RangeError"),&[S("M802 macro repeat count must be 1–255.")])?);
}}
return Ok(c.list(&[D(144.0),D((c.int(D(32.0))|c.int(v_slot_126.get()))as f64),v_repeat_127.get()]));
}
Ok(U)
}
// kmartMacroEventBytes @ 464
fn v_kmartMacroEventBytes_129(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_event_130=Cell::new(U);
store(&v_event_130,arg(args,0));
{
let v_b0_131=Cell::new(U);
let v_b1_132=Cell::new(U);
if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[c.get(v_event_130.get(),S("delayMs"))?])?));if !c.truth(left){B(c.cmp(c.get(v_event_130.get(),S("delayMs"))?,D(0.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(c.get(v_event_130.get(),S("delayMs"))?,D(4095.0))>0.0)}else{left}}){{

return Err(c.new_(c.global("RangeError"),&[c.concat(&[S("M802 macro delay "),c.get(v_event_130.get(),S("delayMs"))?,S(" ms is out of range (0–4095).")])])?);
}}
if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[c.get(v_event_130.get(),S("code"))?])?));if !c.truth(left){B(c.cmp(c.get(v_event_130.get(),S("code"))?,D(0.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(c.get(v_event_130.get(),S("code"))?,D(255.0))>0.0)}else{left}}){{

return Err(c.new_(c.global("RangeError"),&[c.concat(&[S("M802 macro code "),c.get(v_event_130.get(),S("code"))?,S(" is out of range (0–255).")])])?);
}}
store(&v_b0_131,D((c.int(D((c.int({if c.truth(c.get(v_event_130.get(),S("release"))?){D(128.0)}else{D(0.0)}})|c.int(D((c.int(D((c.int(c.get(v_event_130.get(),S("kind"))?)&c.int(D(7.0)))as f64))<<(c.int(D(4.0))&31))as f64)))as f64))|c.int(D((c.int(D((c.int(c.get(v_event_130.get(),S("delayMs"))?)>>(c.int(D(8.0))&31))as f64))&c.int(D(15.0)))as f64)))as f64));
store(&v_b1_132,D((c.int(c.get(v_event_130.get(),S("delayMs"))?)&c.int(D(255.0)))as f64));
return Ok(c.list(&[v_b0_131.get(),v_b1_132.get(),c.get(v_event_130.get(),S("code"))?]));
}
Ok(U)
}
// kmartMacroChunks @ 479
fn v_kmartMacroChunks_133(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_slot_134=Cell::new(U);
let v_events_135=Cell::new(U);
store(&v_slot_134,arg(args,0));
store(&v_events_135,arg(args,1));
{
let v_raw_136=Cell::new(U);
let v_total_137=Cell::new(U);
let v_chunks_138=Cell::new(U);
if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_slot_134.get()])?));if !c.truth(left){B(c.cmp(v_slot_134.get(),D(1.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_slot_134.get(),c.load("m_kmart_index",super::m_kmart_index::init,"KMART_M802_MACRO_MAX_SLOTS")?)>0.0)}else{left}}){{

return Err(c.new_(c.global("RangeError"),&[c.concat(&[S("M802 macro slot must be 1–"),c.load("m_kmart_index",super::m_kmart_index::init,"KMART_M802_MACRO_MAX_SLOTS")?,S(".")])])?);
}}
if c.truth(B(c.cmp(c.get(v_events_135.get(),S("length"))?,c.load("m_kmart_index",super::m_kmart_index::init,"KMART_M802_MACRO_MAX_EVENTS")?)>0.0)){{

return Err(c.new_(c.global("RangeError"),&[c.concat(&[S("M802 supports at most "),c.load("m_kmart_index",super::m_kmart_index::init,"KMART_M802_MACRO_MAX_EVENTS")?,S(" macro events.")])])?);
}}
store(&v_raw_136,c.list(&[]));
{'v_loop_139: for elem in c.items(v_events_135.get())?{c.step()?;let v_event_140=Cell::new(U);store(&v_event_140,elem);'v_loop_139_next: {let _=c.method(v_raw_136.get(),S("push"),&{let mut v_v_141=Vec::new();v_v_141.extend(c.items(c.call(c.load("m_kmart_index",super::m_kmart_index::init,"kmartMacroEventBytes")?,U,&[v_event_140.get()])?)?);v_v_141})?;}}}
store(&v_total_137,c.method(c.global("Math"),S("max"),&[D(1.0),c.method(c.global("Math"),S("ceil"),&[D(c.num(c.get(v_raw_136.get(),S("length"))?)/c.num(D(25.0)))])?])?);
store(&v_chunks_138,c.list(&[]));
{let v_index_143=Cell::new(U);store(&v_index_143,D(0.0));'v_loop_142: while c.truth(B(c.cmp(v_index_143.get(),v_total_137.get())<0.0)){c.step()?;'v_loop_142_next: {{

let _=c.method(v_chunks_138.get(),S("push"),&[c.obj(&[(S("chunk"),D((c.int(D((c.int(v_index_143.get())<<(c.int(D(4.0))&31))as f64))|c.int(v_total_137.get()))as f64)),
(S("data"),c.list(&{let mut v_v_144=Vec::new();v_v_144.push(v_slot_134.get());v_v_144.extend(c.items(c.method(v_raw_136.get(),S("slice"),&[D(c.num(v_index_143.get())*c.num(D(25.0))),D(c.num(c.add(v_index_143.get(),D(1.0)))*c.num(D(25.0)))])?)?);v_v_144}))])])?;
}}let _={let old=v_index_143.get();let new=c.add(old,D(1.0));store(&v_index_143,new);new};}}
return Ok(v_chunks_138.get());
}
Ok(U)
}
// callback @ 59
fn v_callback_146(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v___147=Cell::new(U);
let v_index_148=Cell::new(U);
store(&v___147,arg(args,0));
store(&v_index_148,arg(args,1));
Ok(D(c.num(c.add(D(4.0),D(c.num(v_index_148.get())*c.num(D(2.0)))))*c.num(D(50.0))))
}
// callback @ 68
fn v_callback_150(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v___151=Cell::new(U);
let v_index_152=Cell::new(U);
store(&v___151,arg(args,0));
store(&v_index_152,arg(args,1));
Ok(D(c.num(c.add(v_index_152.get(),D(1.0)))*c.num(D(50.0))))
}
// callback @ 69
fn v_callback_153(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v___154=Cell::new(U);
let v_index_155=Cell::new(U);
store(&v___154,arg(args,0));
store(&v_index_155,arg(args,1));
Ok(c.add(D(10100.0),D(c.num(v_index_155.get())*c.num(D(100.0)))))
}
// callback @ 72
fn v_callback_156(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v___157=Cell::new(U);
let v_index_158=Cell::new(U);
store(&v___157,arg(args,0));
store(&v_index_158,arg(args,1));
Ok(D(c.num(v_index_158.get())*c.num(D(2.0))))
}
// callback @ 75
fn v_callback_159(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v___160=Cell::new(U);
let v_index_161=Cell::new(U);
store(&v___160,arg(args,0));
store(&v_index_161,arg(args,1));
Ok(D(c.num(c.add(c.load("m_kmart_index",super::m_kmart_index::init,"KMART_M802_SLEEP_MINUTES_MIN")?,v_index_161.get()))*c.num(D(60.0))))
}
