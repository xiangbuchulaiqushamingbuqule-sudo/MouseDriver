// Native Rust port of @openmouse/protocol 0.92.0. AGPL-3.0-or-later. See tools/translate.mjs.
// hyperx/universal.js
use crate::*;
pub(super) fn init(c:&Ctx)->R{
let this=U;
c.define("m_hyperx_universal","cmd",c.func(v_cmd_1,false,None,&[]));
c.define("m_hyperx_universal","hyperxUniversalEncodeCommand",c.func(v_hyperxUniversalEncodeCommand_4,false,None,&[]));
c.define("m_hyperx_universal","hyperxUniversalMatchAck",c.func(v_hyperxUniversalMatchAck_12,false,None,&[]));
c.define("m_hyperx_universal","hyperxUniversalIsReply",c.func(v_hyperxUniversalIsReply_16,false,None,&[]));
c.define("m_hyperx_universal","decodeBcdVersion16",c.func(v_decodeBcdVersion16_20,false,None,&[]));
c.define("m_hyperx_universal","hyperxUniversalDecodeDeviceInfo",c.func(v_hyperxUniversalDecodeDeviceInfo_27,false,None,&[]));
c.define("m_hyperx_universal","hyperxUniversalDecodeConnection",c.func(v_hyperxUniversalDecodeConnection_35,false,None,&[]));
c.define("m_hyperx_universal","hyperxUniversalDecodeBattery",c.func(v_hyperxUniversalDecodeBattery_38,false,None,&[]));
c.define("m_hyperx_universal","hyperxUniversalEncodeBatteryAlert",c.func(v_hyperxUniversalEncodeBatteryAlert_49,false,None,&[]));
c.define("m_hyperx_universal","hyperxUniversalDpiToCode",c.func(v_hyperxUniversalDpiToCode_53,false,None,&[]));
c.define("m_hyperx_universal","hyperxUniversalCodeToDpi",c.func(v_hyperxUniversalCodeToDpi_55,false,None,&[]));
c.define("m_hyperx_universal","hyperxUniversalFormatHexColor",c.func(v_hyperxUniversalFormatHexColor_57,false,None,&[]));
c.define("m_hyperx_universal","hyperxUniversalParseHexColor",c.func(v_hyperxUniversalParseHexColor_64,false,None,&[]));
c.define("m_hyperx_universal","hyperxUniversalEncodeProfileQuery",c.func(v_hyperxUniversalEncodeProfileQuery_67,false,None,&[]));
c.define("m_hyperx_universal","hyperxUniversalDecodeDpiTable",c.func(v_hyperxUniversalDecodeDpiTable_71,false,None,&[]));
c.define("m_hyperx_universal","hyperxUniversalEncodeDpiTable",c.func(v_hyperxUniversalEncodeDpiTable_90,false,None,&[]));
c.define("m_hyperx_universal","hyperxUniversalDecodeSensor",c.func(v_hyperxUniversalDecodeSensor_122,false,None,&[]));
c.define("m_hyperx_universal","hyperxUniversalEncodeSensor",c.func(v_hyperxUniversalEncodeSensor_128,false,None,&[]));
c.define("m_hyperx_universal","hyperxUniversalPercentToBrightnessRaw",c.func(v_hyperxUniversalPercentToBrightnessRaw_133,false,None,&[]));
c.define("m_hyperx_universal","hyperxUniversalBrightnessRawToPercent",c.func(v_hyperxUniversalBrightnessRawToPercent_136,false,None,&[]));
c.define("m_hyperx_universal","hyperxUniversalDecodeBrightness",c.func(v_hyperxUniversalDecodeBrightness_138,false,None,&[]));
c.define("m_hyperx_universal","hyperxUniversalEncodeBrightness",c.func(v_hyperxUniversalEncodeBrightness_141,false,None,&[]));
c.define("m_hyperx_universal","hyperxUniversalSpeedToDuration",c.func(v_hyperxUniversalSpeedToDuration_145,false,None,&[]));
c.define("m_hyperx_universal","hyperxUniversalDurationToSpeed",c.func(v_hyperxUniversalDurationToSpeed_148,false,None,&[]));
c.define("m_hyperx_universal","hyperxUniversalDecodeLighting",c.func(v_hyperxUniversalDecodeLighting_155,false,None,&[]));
c.define("m_hyperx_universal","hyperxUniversalEncodeLighting",c.func(v_hyperxUniversalEncodeLighting_167,false,None,&[]));
c.define("m_hyperx_universal","hyperxUniversalEncodeKeyPagesQuery",c.func(v_hyperxUniversalEncodeKeyPagesQuery_174,false,None,&[]));
c.define("m_hyperx_universal","hyperxUniversalEncodeKeyPageQuery",c.func(v_hyperxUniversalEncodeKeyPageQuery_179,false,None,&[]));
c.define("m_hyperx_universal","hyperxUniversalDecodeKeyPageCount",c.func(v_hyperxUniversalDecodeKeyPageCount_183,false,None,&[]));
c.define("m_hyperx_universal","hyperxUniversalDecodeKeyPage",c.func(v_hyperxUniversalDecodeKeyPage_186,false,None,&[]));
c.define("m_hyperx_universal","hyperxUniversalKeyEntryToLabel",c.func(v_hyperxUniversalKeyEntryToLabel_194,false,None,&[]));
c.define("m_hyperx_universal","hyperxUniversalLabelToKeyEntry",c.func(v_hyperxUniversalLabelToKeyEntry_198,false,None,&[]));
c.define("m_hyperx_universal","hyperxUniversalDecodeButtonMappings",c.func(v_hyperxUniversalDecodeButtonMappings_202,false,None,&[]));
c.define("m_hyperx_universal","hyperxUniversalEncodeKeyReset",c.func(v_hyperxUniversalEncodeKeyReset_212,false,None,&[]));
c.define("m_hyperx_universal","hyperxUniversalEncodeKeyAssignments",c.func(v_hyperxUniversalEncodeKeyAssignments_217,false,None,&[]));
c.define("m_hyperx_universal","HYPERX_UNIVERSAL_VENDOR_ID",D(1008.0));
c.define("m_hyperx_universal","HYPERX_HASTE_2_S_WIRED_PID",D(2744.0));
c.define("m_hyperx_universal","HYPERX_HASTE_2_S_PID",D(3000.0));
c.define("m_hyperx_universal","HYPERX_HASTE_2_WIRELESS_WIRED_PID",D(3479.0));
c.define("m_hyperx_universal","HYPERX_HASTE_2_WIRELESS_PID",D(3992.0));
c.define("m_hyperx_universal","HYPERX_UNIVERSAL_USAGE_PAGE",D(65424.0));
c.define("m_hyperx_universal","HYPERX_UNIVERSAL_USAGE",D(65280.0));
c.define("m_hyperx_universal","HYPERX_HASTE_2_WIRELESS_USAGE_PAGE",D(65280.0));
c.define("m_hyperx_universal","HYPERX_HASTE_2_WIRELESS_USAGE",D(1.0));
c.define("m_hyperx_universal","HYPERX_UNIVERSAL_PAYLOAD_SIZE",D(63.0));
c.define("m_hyperx_universal","HYPERX_UNIVERSAL_LIVE_SLOT",D(0.0));
c.define("m_hyperx_universal","HYPERX_UNIVERSAL_ONBOARD_SLOT",D(1.0));
c.define("m_hyperx_universal","HYPERX_UNIVERSAL_BASE_LAYER",D(1.0));
c.define("m_hyperx_universal","HYPERX_UNIVERSAL_ACK_REPORT_ID",D(255.0));
c.define("m_hyperx_universal","HYPERX_UNIVERSAL_ACK_SUB",D(1.0));
c.define("m_hyperx_universal","HYPERX_UNIVERSAL_EVENT_REPORT_ID",D(251.0));
c.define("m_hyperx_universal","HYPERX_UNIVERSAL_PRODUCTS",c.new_(c.global("Map"),&[c.list(&[c.list(&[c.load("m_hyperx_universal",super::m_hyperx_universal::init,"HYPERX_HASTE_2_S_WIRED_PID")?,c.obj(&[(S("productId"),c.load("m_hyperx_universal",super::m_hyperx_universal::init,"HYPERX_HASTE_2_S_WIRED_PID")?),
(S("name"),S("HyperX Pulsefire Haste 2 S")),
(S("verified"),B(true)),
(S("connectionType"),S("Wired")),
(S("connectionDetail"),S("USB-C")),
(S("usagePage"),c.load("m_hyperx_universal",super::m_hyperx_universal::init,"HYPERX_UNIVERSAL_USAGE_PAGE")?),
(S("usage"),c.load("m_hyperx_universal",super::m_hyperx_universal::init,"HYPERX_UNIVERSAL_USAGE")?),
(S("dpiMin"),D(50.0)),
(S("dpiMax"),D(26000.0)),
(S("dpiStep"),D(50.0)),
(S("maxDpiStages"),D(5.0)),
(S("pollingRates"),c.list(&[D(125.0),D(250.0),D(500.0),D(1000.0)])),
(S("hasMotionSync"),B(true)),
(S("hasLighting"),B(true)),
(S("lightingModes"),c.list(&[S("Off"),S("Static"),S("Breathing single"),S("Wave"),S("Cycling"),S("Reactive")]))])]),c.list(&[c.load("m_hyperx_universal",super::m_hyperx_universal::init,"HYPERX_HASTE_2_S_PID")?,c.obj(&[(S("productId"),c.load("m_hyperx_universal",super::m_hyperx_universal::init,"HYPERX_HASTE_2_S_PID")?),
(S("name"),S("HyperX Pulsefire Haste 2 S")),
(S("verified"),B(true)),
(S("connectionType"),S("Wireless")),
(S("connectionDetail"),S("2.4 GHz receiver")),
(S("usagePage"),c.load("m_hyperx_universal",super::m_hyperx_universal::init,"HYPERX_UNIVERSAL_USAGE_PAGE")?),
(S("usage"),c.load("m_hyperx_universal",super::m_hyperx_universal::init,"HYPERX_UNIVERSAL_USAGE")?),
(S("dpiMin"),D(50.0)),
(S("dpiMax"),D(26000.0)),
(S("dpiStep"),D(50.0)),
(S("maxDpiStages"),D(5.0)),
(S("pollingRates"),c.list(&[D(125.0),D(250.0),D(500.0),D(1000.0)])),
(S("hasMotionSync"),B(true)),
(S("hasLighting"),B(true)),
(S("lightingModes"),c.list(&[S("Off"),S("Static"),S("Breathing single"),S("Wave"),S("Cycling"),S("Reactive")]))])]),c.list(&[c.load("m_hyperx_universal",super::m_hyperx_universal::init,"HYPERX_HASTE_2_WIRELESS_WIRED_PID")?,c.obj(&[(S("productId"),c.load("m_hyperx_universal",super::m_hyperx_universal::init,"HYPERX_HASTE_2_WIRELESS_WIRED_PID")?),
(S("name"),S("HyperX Pulsefire Haste 2 Wireless")),
(S("verified"),B(true)),
(S("connectionType"),S("Wired")),
(S("connectionDetail"),S("USB-C")),
(S("usagePage"),c.load("m_hyperx_universal",super::m_hyperx_universal::init,"HYPERX_HASTE_2_WIRELESS_USAGE_PAGE")?),
(S("usage"),c.load("m_hyperx_universal",super::m_hyperx_universal::init,"HYPERX_HASTE_2_WIRELESS_USAGE")?),
(S("dpiMin"),D(50.0)),
(S("dpiMax"),D(26000.0)),
(S("dpiStep"),D(50.0)),
(S("maxDpiStages"),D(5.0)),
(S("pollingRates"),c.list(&[D(125.0),D(250.0),D(500.0),D(1000.0)])),
(S("hasMotionSync"),B(false)),
(S("writeAckOptional"),B(true)),
(S("hasLighting"),B(true)),
(S("lightingModes"),c.list(&[S("Off"),S("Static"),S("Breathing single"),S("Cycling"),S("Reactive")]))])]),c.list(&[c.load("m_hyperx_universal",super::m_hyperx_universal::init,"HYPERX_HASTE_2_WIRELESS_PID")?,c.obj(&[(S("productId"),c.load("m_hyperx_universal",super::m_hyperx_universal::init,"HYPERX_HASTE_2_WIRELESS_PID")?),
(S("name"),S("HyperX Pulsefire Haste 2 Wireless")),
(S("verified"),B(true)),
(S("connectionType"),S("Wireless")),
(S("connectionDetail"),S("2.4 GHz receiver")),
(S("usagePage"),c.load("m_hyperx_universal",super::m_hyperx_universal::init,"HYPERX_HASTE_2_WIRELESS_USAGE_PAGE")?),
(S("usage"),c.load("m_hyperx_universal",super::m_hyperx_universal::init,"HYPERX_HASTE_2_WIRELESS_USAGE")?),
(S("dpiMin"),D(50.0)),
(S("dpiMax"),D(26000.0)),
(S("dpiStep"),D(50.0)),
(S("maxDpiStages"),D(5.0)),
(S("pollingRates"),c.list(&[D(125.0),D(250.0),D(500.0),D(1000.0)])),
(S("hasMotionSync"),B(false)),
(S("hasLighting"),B(true)),
(S("lightingModes"),c.list(&[S("Off"),S("Static"),S("Breathing single"),S("Cycling"),S("Reactive")]))])])])])?);
c.define("m_hyperx_universal","HYPERX_UNIVERSAL_PIDS",c.new_(c.global("Set"),&[c.method(c.load("m_hyperx_universal",super::m_hyperx_universal::init,"HYPERX_UNIVERSAL_PRODUCTS")?,S("keys"),&[])?])?);
c.define("m_hyperx_universal","HYPERX_UNIVERSAL_CMD",c.obj(&[(S("DEVICE_INFO"),c.call(c.load("m_hyperx_universal",super::m_hyperx_universal::init,"cmd")?,U,&[D(16.0),D(1.0)])?),
(S("KEY_HEADER"),c.call(c.load("m_hyperx_universal",super::m_hyperx_universal::init,"cmd")?,U,&[D(32.0),D(1.0)])?),
(S("KEY_PAGE"),c.call(c.load("m_hyperx_universal",super::m_hyperx_universal::init,"cmd")?,U,&[D(32.0),D(2.0)])?),
(S("KEY_PAGES_READ"),c.call(c.load("m_hyperx_universal",super::m_hyperx_universal::init,"cmd")?,U,&[D(32.0),D(3.0)])?),
(S("KEY_PAGE_READ"),c.call(c.load("m_hyperx_universal",super::m_hyperx_universal::init,"cmd")?,U,&[D(32.0),D(4.0)])?),
(S("KEY_RESET"),c.call(c.load("m_hyperx_universal",super::m_hyperx_universal::init,"cmd")?,U,&[D(32.0),D(5.0)])?),
(S("DPI_TABLE"),c.call(c.load("m_hyperx_universal",super::m_hyperx_universal::init,"cmd")?,U,&[D(50.0),D(1.0)])?),
(S("DPI_TABLE_READ"),c.call(c.load("m_hyperx_universal",super::m_hyperx_universal::init,"cmd")?,U,&[D(50.0),D(2.0)])?),
(S("SENSOR"),c.call(c.load("m_hyperx_universal",super::m_hyperx_universal::init,"cmd")?,U,&[D(54.0),D(1.0)])?),
(S("SENSOR_READ"),c.call(c.load("m_hyperx_universal",super::m_hyperx_universal::init,"cmd")?,U,&[D(54.0),D(2.0)])?),
(S("BRIGHTNESS"),c.call(c.load("m_hyperx_universal",super::m_hyperx_universal::init,"cmd")?,U,&[D(64.0),D(1.0)])?),
(S("BRIGHTNESS_READ"),c.call(c.load("m_hyperx_universal",super::m_hyperx_universal::init,"cmd")?,U,&[D(64.0),D(2.0)])?),
(S("LIGHTING_PRESET"),c.call(c.load("m_hyperx_universal",super::m_hyperx_universal::init,"cmd")?,U,&[D(66.0),D(2.0)])?),
(S("LIGHTING_READ"),c.call(c.load("m_hyperx_universal",super::m_hyperx_universal::init,"cmd")?,U,&[D(66.0),D(3.0)])?),
(S("BATTERY_ALERT"),c.call(c.load("m_hyperx_universal",super::m_hyperx_universal::init,"cmd")?,U,&[D(80.0),D(1.0)])?),
(S("BATTERY"),c.call(c.load("m_hyperx_universal",super::m_hyperx_universal::init,"cmd")?,U,&[D(80.0),D(2.0)])?),
(S("CONNECTION"),c.call(c.load("m_hyperx_universal",super::m_hyperx_universal::init,"cmd")?,U,&[D(82.0),D(1.0)])?)]));
c.define("m_hyperx_universal","HYPERX_UNIVERSAL_BATTERY_ALERT_MIN",D(5.0));
c.define("m_hyperx_universal","HYPERX_UNIVERSAL_BATTERY_ALERT_MAX",D(25.0));
c.define("m_hyperx_universal","HYPERX_UNIVERSAL_POLLING_ENCODE",c.new_(c.global("Map"),&[c.list(&[c.list(&[D(125.0),D(64.0)]),c.list(&[D(250.0),D(32.0)]),c.list(&[D(500.0),D(16.0)]),c.list(&[D(1000.0),D(8.0)]),c.list(&[D(2000.0),D(4.0)]),c.list(&[D(4000.0),D(2.0)]),c.list(&[D(8000.0),D(1.0)])])])?);
c.define("m_hyperx_universal","HYPERX_UNIVERSAL_POLLING_DECODE",c.new_(c.global("Map"),&[c.method(c.list(&{let mut v_v_237=Vec::new();v_v_237.extend(c.items(c.load("m_hyperx_universal",super::m_hyperx_universal::init,"HYPERX_UNIVERSAL_POLLING_ENCODE")?)?);v_v_237}),S("map"),&[c.func(v_callback_233,false,Some(this),&[])])?])?);
c.define("m_hyperx_universal","HYPERX_UNIVERSAL_DPI_STEP",D(50.0));
c.define("m_hyperx_universal","HYPERX_UNIVERSAL_MAX_STAGES",D(5.0));
c.define("m_hyperx_universal","HYPERX_UNIVERSAL_ANGLE_TUNE_MIN",D(-c.num(D(30.0))));
c.define("m_hyperx_universal","HYPERX_UNIVERSAL_ANGLE_TUNE_MAX",D(30.0));
c.define("m_hyperx_universal","HYPERX_UNIVERSAL_BRIGHTNESS_LEVELS",c.list(&[D(0.0),D(25.0),D(50.0),D(75.0),D(100.0)]));
c.define("m_hyperx_universal","HYPERX_UNIVERSAL_LIGHTING_MODES",c.list(&[S("Off"),S("Static"),S("Breathing single"),S("Wave"),S("Cycling"),S("Reactive")]));
c.define("m_hyperx_universal","HYPERX_UNIVERSAL_LIGHTING_SPEEDS",c.list(&[D(1.0),D(2.0),D(3.0),D(4.0),D(5.0)]));
c.define("m_hyperx_universal","SPEED_TO_DURATION",c.list(&[D(160.0),D(100.0),D(50.0),D(20.0),D(10.0)]));
c.define("m_hyperx_universal","HYPERX_UNIVERSAL_BUTTON_NAMES",c.list(&[S("Left"),S("Right"),S("Middle"),S("Back"),S("Forward"),S("DPI")]));
c.define("m_hyperx_universal","HYPERX_UNIVERSAL_BUTTON_CODES",c.obj(&[(S("Left"),D(1.0)),
(S("Right"),D(2.0)),
(S("Middle"),D(4.0)),
(S("Back"),D(8.0)),
(S("Forward"),D(16.0)),
(S("DPI"),D(32.0))]));
c.define("m_hyperx_universal","CODE_TO_BUTTON",c.new_(c.global("Map"),&[c.method(c.load("m_hyperx_universal",super::m_hyperx_universal::init,"HYPERX_UNIVERSAL_BUTTON_NAMES")?,S("map"),&[c.func(v_callback_238,false,Some(this),&[])])?])?);
c.define("m_hyperx_universal","HYPERX_UNIVERSAL_DEFAULT_BUTTON_MAPPINGS",c.obj(&[(S("Left"),S("Left click")),
(S("Right"),S("Right click")),
(S("Middle"),S("Middle click")),
(S("Back"),S("Back")),
(S("Forward"),S("Forward")),
(S("DPI"),S("DPI cycle"))]));
c.define("m_hyperx_universal","KEY_ACTION_SPECS",c.literal("[{\"label\":\"Left click\",\"type\":1,\"a\":1,\"b\":1},{\"label\":\"Right click\",\"type\":1,\"a\":2,\"b\":1},{\"label\":\"Middle click\",\"type\":1,\"a\":4,\"b\":1},{\"label\":\"Back\",\"type\":1,\"a\":8,\"b\":1},{\"label\":\"Forward\",\"type\":1,\"a\":16,\"b\":1},{\"label\":\"DPI cycle\",\"type\":1,\"a\":32,\"b\":1},{\"label\":\"Double click\",\"type\":1,\"a\":1,\"b\":2},{\"label\":\"DPI +\",\"type\":4,\"a\":1,\"b\":0},{\"label\":\"DPI -\",\"type\":4,\"a\":2,\"b\":0},{\"label\":\"DPI cycle up\",\"type\":4,\"a\":3,\"b\":0},{\"label\":\"DPI cycle down\",\"type\":4,\"a\":4,\"b\":0},{\"label\":\"DPI sniper\",\"type\":4,\"a\":5,\"b\":0},{\"label\":\"Disabled\",\"type\":4,\"a\":0,\"b\":0},{\"label\":\"Play / Pause\",\"type\":3,\"a\":205,\"b\":0},{\"label\":\"Next track\",\"type\":3,\"a\":181,\"b\":0},{\"label\":\"Previous track\",\"type\":3,\"a\":182,\"b\":0},{\"label\":\"Stop\",\"type\":3,\"a\":183,\"b\":0},{\"label\":\"Mute\",\"type\":3,\"a\":226,\"b\":0},{\"label\":\"Volume up\",\"type\":3,\"a\":233,\"b\":0},{\"label\":\"Volume down\",\"type\":3,\"a\":234,\"b\":0}]")?);
c.define("m_hyperx_universal","HYPERX_UNIVERSAL_BUTTON_OPTIONS",c.method(c.load("m_hyperx_universal",super::m_hyperx_universal::init,"KEY_ACTION_SPECS")?,S("map"),&[c.func(v_callback_240,false,Some(this),&[])])?);
c.define("m_hyperx_universal","SPEC_BY_LABEL",c.new_(c.global("Map"),&[c.method(c.load("m_hyperx_universal",super::m_hyperx_universal::init,"KEY_ACTION_SPECS")?,S("map"),&[c.func(v_callback_242,false,Some(this),&[])])?])?);
c.define("m_hyperx_universal","HYPERX_UNIVERSAL_KEY_ENTRIES_PER_PAGE",D(15.0));
Ok(U)
}
// cmd @ 129
fn v_cmd_1(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_reportId_2=Cell::new(U);
let v_sub_3=Cell::new(U);
store(&v_reportId_2,arg(args,0));
store(&v_sub_3,arg(args,1));
{

return Ok(c.obj(&[(S("reportId"),v_reportId_2.get()),
(S("sub"),v_sub_3.get()),
(S("replyId"),c.add(v_reportId_2.get(),D(1.0)))]));
}
Ok(U)
}
// hyperxUniversalEncodeCommand @ 152
fn v_hyperxUniversalEncodeCommand_4(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_command_5=Cell::new(U);
let v_payload_6=Cell::new(U);
store(&v_command_5,arg(args,0));
let v_v_7=arg(args,1);store(&v_payload_6,if v_v_7.undef(){c.list(&[])}else{v_v_7});
{
let v_data_8=Cell::new(U);
let v_maxCopy_9=Cell::new(U);
store(&v_data_8,c.new_(c.global("Uint8Array"),&[c.load("m_hyperx_universal",super::m_hyperx_universal::init,"HYPERX_UNIVERSAL_PAYLOAD_SIZE")?])?);
let _={let obj=v_data_8.get();let key=D(0.0);c.set(obj,key,c.get(v_command_5.get(),S("sub"))?)?};
store(&v_maxCopy_9,c.method(c.global("Math"),S("min"),&[c.get(v_payload_6.get(),S("length"))?,D(c.num(c.load("m_hyperx_universal",super::m_hyperx_universal::init,"HYPERX_UNIVERSAL_PAYLOAD_SIZE")?)-c.num(D(1.0)))])?);
{let v_i_11=Cell::new(U);store(&v_i_11,D(0.0));'v_loop_10: while c.truth(B(c.cmp(v_i_11.get(),v_maxCopy_9.get())<0.0)){c.step()?;'v_loop_10_next: {{

let _={let obj=v_data_8.get();let key=c.add(D(1.0),v_i_11.get());c.set(obj,key,D((c.int(c.get(v_payload_6.get(),v_i_11.get())?)&c.int(D(255.0)))as f64))?};
}}let _={let old=v_i_11.get();let new=c.add(old,D(1.0));store(&v_i_11,new);new};}}
return Ok(c.obj(&[(S("reportId"),c.get(v_command_5.get(),S("reportId"))?),
(S("data"),v_data_8.get())]));
}
Ok(U)
}
// hyperxUniversalMatchAck @ 162
fn v_hyperxUniversalMatchAck_12(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_reportId_13=Cell::new(U);
let v_data_14=Cell::new(U);
let v_command_15=Cell::new(U);
store(&v_reportId_13,arg(args,0));
store(&v_data_14,arg(args,1));
store(&v_command_15,arg(args,2));
{

if c.truth({let left={let left={let left={let left=B(!c.eq(v_reportId_13.get(),c.load("m_hyperx_universal",super::m_hyperx_universal::init,"HYPERX_UNIVERSAL_ACK_REPORT_ID")?));if !c.truth(left){B(c.cmp(c.get(v_data_14.get(),S("length"))?,D(16.0))<0.0)}else{left}};if !c.truth(left){B(!c.eq(c.get(v_data_14.get(),D(0.0))?,c.load("m_hyperx_universal",super::m_hyperx_universal::init,"HYPERX_UNIVERSAL_ACK_SUB")?))}else{left}};if !c.truth(left){{let left=B(!c.eq(c.get(v_data_14.get(),D(13.0))?,c.get(v_command_15.get(),S("reportId"))?));if c.truth(left){B(!c.eq(c.get(v_data_14.get(),D(13.0))?,c.get(v_command_15.get(),S("replyId"))?))}else{left}}}else{left}};if !c.truth(left){B(!c.eq(c.get(v_data_14.get(),D(14.0))?,c.get(v_command_15.get(),S("sub"))?))}else{left}}){{

return Ok(c.obj(&[(S("matched"),B(false))]));
}}
return Ok(c.obj(&[(S("matched"),B(true)),
(S("status"),c.get(v_data_14.get(),D(15.0))?)]));
}
Ok(U)
}
// hyperxUniversalIsReply @ 179
fn v_hyperxUniversalIsReply_16(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_reportId_17=Cell::new(U);
let v_data_18=Cell::new(U);
let v_command_19=Cell::new(U);
store(&v_reportId_17,arg(args,0));
store(&v_data_18,arg(args,1));
store(&v_command_19,arg(args,2));
{

return Ok({let left={let left=B(c.eq(v_reportId_17.get(),c.get(v_command_19.get(),S("replyId"))?));if c.truth(left){B(c.cmp(c.get(v_data_18.get(),S("length"))?,D(1.0))>=0.0)}else{left}};if c.truth(left){B(c.eq(c.get(v_data_18.get(),D(0.0))?,c.get(v_command_19.get(),S("sub"))?))}else{left}});
}
Ok(U)
}
// decodeBcdVersion16 @ 182
fn v_decodeBcdVersion16_20(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_lo_21=Cell::new(U);
let v_hi_22=Cell::new(U);
store(&v_lo_21,arg(args,0));
store(&v_hi_22,arg(args,1));
{
let v_d0_23=Cell::new(U);
let v_d1_24=Cell::new(U);
let v_d2_25=Cell::new(U);
let v_d3_26=Cell::new(U);
if c.truth({let left=B(c.eq(v_lo_21.get(),D(0.0)));if c.truth(left){B(c.eq(v_hi_22.get(),D(0.0)))}else{left}}){return Ok(Null);}
store(&v_d0_23,D((c.int(D((c.int(v_hi_22.get())>>(c.int(D(4.0))&31))as f64))&c.int(D(15.0)))as f64));
store(&v_d1_24,D((c.int(v_hi_22.get())&c.int(D(15.0)))as f64));
store(&v_d2_25,D((c.int(D((c.int(v_lo_21.get())>>(c.int(D(4.0))&31))as f64))&c.int(D(15.0)))as f64));
store(&v_d3_26,D((c.int(v_lo_21.get())&c.int(D(15.0)))as f64));
if c.truth({let left={let left={let left=B(c.cmp(v_d0_23.get(),D(9.0))>0.0);if !c.truth(left){B(c.cmp(v_d1_24.get(),D(9.0))>0.0)}else{left}};if !c.truth(left){B(c.cmp(v_d2_25.get(),D(9.0))>0.0)}else{left}};if !c.truth(left){B(c.cmp(v_d3_26.get(),D(9.0))>0.0)}else{left}}){return Ok(Null);}
return Ok(c.concat(&[S(""),v_d0_23.get(),S("."),v_d1_24.get(),S("."),v_d2_25.get(),S("."),v_d3_26.get(),S("")]));
}
Ok(U)
}
// hyperxUniversalDecodeDeviceInfo @ 207
fn v_hyperxUniversalDecodeDeviceInfo_27(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_reportId_28=Cell::new(U);
let v_data_29=Cell::new(U);
store(&v_reportId_28,arg(args,0));
store(&v_data_29,arg(args,1));
{
let v_vendorId_30=Cell::new(U);
let v_productIds_31=Cell::new(U);
if c.truth({let left=B(!c.truth(c.call(c.load("m_hyperx_universal",super::m_hyperx_universal::init,"hyperxUniversalIsReply")?,U,&[v_reportId_28.get(),v_data_29.get(),c.get(c.load("m_hyperx_universal",super::m_hyperx_universal::init,"HYPERX_UNIVERSAL_CMD")?,S("DEVICE_INFO"))?])?));if !c.truth(left){B(c.cmp(c.get(v_data_29.get(),S("length"))?,D(48.0))<0.0)}else{left}}){{

return Ok(Null);
}}
store(&v_vendorId_30,D((c.int(c.get(v_data_29.get(),D(34.0))?)|c.int(D((c.int(c.get(v_data_29.get(),D(35.0))?)<<(c.int(D(8.0))&31))as f64)))as f64));
store(&v_productIds_31,c.list(&[]));
{'v_loop_32: for elem in c.items(c.list(&[D(36.0),D(38.0),D(40.0),D(44.0)]))?{c.step()?;let v_offset_33=Cell::new(U);store(&v_offset_33,elem);'v_loop_32_next: {{
let v_pid_34=Cell::new(U);
store(&v_pid_34,D((c.int(c.get(v_data_29.get(),v_offset_33.get())?)|c.int(D((c.int(c.get(v_data_29.get(),c.add(v_offset_33.get(),D(1.0)))?)<<(c.int(D(8.0))&31))as f64)))as f64));
if c.truth(B(!c.eq(v_pid_34.get(),D(0.0)))){let _=c.method(v_productIds_31.get(),S("push"),&[v_pid_34.get()])?;}
}}}}
return Ok(c.obj(&[(S("vendorId"),v_vendorId_30.get()),
(S("productIds"),v_productIds_31.get()),
(S("category"),c.get(v_data_29.get(),D(30.0))?),
(S("firmware"),c.call(c.load("m_hyperx_universal",super::m_hyperx_universal::init,"decodeBcdVersion16")?,U,&[c.get(v_data_29.get(),D(42.0))?,c.get(v_data_29.get(),D(43.0))?])?),
(S("secondaryFirmware"),c.call(c.load("m_hyperx_universal",super::m_hyperx_universal::init,"decodeBcdVersion16")?,U,&[c.get(v_data_29.get(),D(46.0))?,c.get(v_data_29.get(),D(47.0))?])?)]));
}
Ok(U)
}
// hyperxUniversalDecodeConnection @ 227
fn v_hyperxUniversalDecodeConnection_35(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_reportId_36=Cell::new(U);
let v_data_37=Cell::new(U);
store(&v_reportId_36,arg(args,0));
store(&v_data_37,arg(args,1));
{

if c.truth({let left=B(!c.truth(c.call(c.load("m_hyperx_universal",super::m_hyperx_universal::init,"hyperxUniversalIsReply")?,U,&[v_reportId_36.get(),v_data_37.get(),c.get(c.load("m_hyperx_universal",super::m_hyperx_universal::init,"HYPERX_UNIVERSAL_CMD")?,S("CONNECTION"))?])?));if !c.truth(left){B(c.cmp(c.get(v_data_37.get(),S("length"))?,D(2.0))<0.0)}else{left}}){{

return Ok(Null);
}}
return Ok(B(c.eq(c.get(v_data_37.get(),D(1.0))?,D(1.0))));
}
Ok(U)
}
// hyperxUniversalDecodeBattery @ 244
fn v_hyperxUniversalDecodeBattery_38(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_reportId_39=Cell::new(U);
let v_data_40=Cell::new(U);
store(&v_reportId_39,arg(args,0));
store(&v_data_40,arg(args,1));
{
let v_rawPercent_41=Cell::new(U);
let v_chargeCode_42=Cell::new(U);
let v_rawTemp_43=Cell::new(U);
let v_temperatureC_44=Cell::new(U);
let v_rawVoltage_45=Cell::new(U);
let v_rawLowWarning_46=Cell::new(U);
let v_percent_47=Cell::new(U);
let v_state_48=Cell::new(U);
if c.truth({let left=B(!c.truth(c.call(c.load("m_hyperx_universal",super::m_hyperx_universal::init,"hyperxUniversalIsReply")?,U,&[v_reportId_39.get(),v_data_40.get(),c.get(c.load("m_hyperx_universal",super::m_hyperx_universal::init,"HYPERX_UNIVERSAL_CMD")?,S("BATTERY"))?])?));if !c.truth(left){B(c.cmp(c.get(v_data_40.get(),S("length"))?,D(10.0))<0.0)}else{left}}){{

return Ok(Null);
}}
store(&v_rawPercent_41,c.get(v_data_40.get(),D(1.0))?);
store(&v_chargeCode_42,c.get(v_data_40.get(),D(2.0))?);
store(&v_rawTemp_43,D((c.int(c.get(v_data_40.get(),D(3.0))?)|c.int(D((c.int(c.get(v_data_40.get(),D(4.0))?)<<(c.int(D(8.0))&31))as f64)))as f64));
store(&v_temperatureC_44,{if c.truth(B(c.cmp(v_rawTemp_43.get(),D(32768.0))>=0.0)){D(c.num(v_rawTemp_43.get())-c.num(D(65536.0)))}else{v_rawTemp_43.get()}});
store(&v_rawVoltage_45,D((c.int(c.get(v_data_40.get(),D(5.0))?)|c.int(D((c.int(c.get(v_data_40.get(),D(6.0))?)<<(c.int(D(8.0))&31))as f64)))as f64));
store(&v_rawLowWarning_46,c.get(v_data_40.get(),D(9.0))?);
store(&v_percent_47,{if c.truth(B(c.cmp(v_rawPercent_41.get(),D(100.0))<=0.0)){v_rawPercent_41.get()}else{Null}});
store(&v_state_48,U);
if c.truth(B(c.eq(v_chargeCode_42.get(),D(1.0)))){let _={store(&v_state_48,S("Charging"))};}else{if c.truth(B(c.eq(v_chargeCode_42.get(),D(2.0)))){let _={store(&v_state_48,S("Full"))};}else{if c.truth(B(c.eq(v_chargeCode_42.get(),D(0.0)))){let _={store(&v_state_48,S("Discharging"))};}else{let _={store(&v_state_48,S("Unknown"))};}}}
return Ok(c.obj(&[(S("percent"),v_percent_47.get()),
(S("state"),v_state_48.get()),
(S("temperatureC"),v_temperatureC_44.get()),
(S("voltageMv"),{if c.truth(B(c.cmp(v_rawVoltage_45.get(),D(0.0))>0.0)){v_rawVoltage_45.get()}else{Null}}),
(S("lowBatteryWarning"),{if c.truth({let left=B(c.cmp(v_rawLowWarning_46.get(),D(5.0))>=0.0);if c.truth(left){B(c.cmp(v_rawLowWarning_46.get(),D(25.0))<=0.0)}else{left}}){v_rawLowWarning_46.get()}else{Null}})]));
}
Ok(U)
}
// hyperxUniversalEncodeBatteryAlert @ 277
fn v_hyperxUniversalEncodeBatteryAlert_49(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_percent_50=Cell::new(U);
let v_save_51=Cell::new(U);
store(&v_percent_50,arg(args,0));
let v_v_52=arg(args,1);store(&v_save_51,if v_v_52.undef(){B(true)}else{v_v_52});
{

if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_percent_50.get()])?));if !c.truth(left){B(c.cmp(v_percent_50.get(),c.load("m_hyperx_universal",super::m_hyperx_universal::init,"HYPERX_UNIVERSAL_BATTERY_ALERT_MIN")?)<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_percent_50.get(),c.load("m_hyperx_universal",super::m_hyperx_universal::init,"HYPERX_UNIVERSAL_BATTERY_ALERT_MAX")?)>0.0)}else{left}}){{

return Ok(Null);
}}
return Ok(c.call(c.load("m_hyperx_universal",super::m_hyperx_universal::init,"hyperxUniversalEncodeCommand")?,U,&[c.get(c.load("m_hyperx_universal",super::m_hyperx_universal::init,"HYPERX_UNIVERSAL_CMD")?,S("BATTERY_ALERT"))?,c.list(&[D((c.int(v_percent_50.get())&c.int(D(255.0)))as f64),{if c.truth(v_save_51.get()){D(1.0)}else{D(0.0)}}])])?);
}
Ok(U)
}
// hyperxUniversalDpiToCode @ 301
fn v_hyperxUniversalDpiToCode_53(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_dpi_54=Cell::new(U);
store(&v_dpi_54,arg(args,0));
{

return Ok(D(c.num(c.method(c.global("Math"),S("round"),&[D(c.num(v_dpi_54.get())/c.num(c.load("m_hyperx_universal",super::m_hyperx_universal::init,"HYPERX_UNIVERSAL_DPI_STEP")?))])?)-c.num(D(1.0))));
}
Ok(U)
}
// hyperxUniversalCodeToDpi @ 304
fn v_hyperxUniversalCodeToDpi_55(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_code_56=Cell::new(U);
store(&v_code_56,arg(args,0));
{

return Ok(D(c.num(c.add(v_code_56.get(),D(1.0)))*c.num(c.load("m_hyperx_universal",super::m_hyperx_universal::init,"HYPERX_UNIVERSAL_DPI_STEP")?)));
}
Ok(U)
}
// callback @ 308
fn v_callback_62(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_v_63=Cell::new(U);
store(&v_v_63,arg(args,0));
Ok(c.method(c.method(c.method(c.global("Math"),S("max"),&[D(0.0),c.method(c.global("Math"),S("min"),&[D(255.0),c.method(c.global("Math"),S("round"),&[v_v_63.get()])?])?])?,S("toString"),&[D(16.0)])?,S("padStart"),&[D(2.0),S("0")])?)
}
// hyperxUniversalFormatHexColor @ 307
fn v_hyperxUniversalFormatHexColor_57(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_r_58=Cell::new(U);
let v_g_59=Cell::new(U);
let v_b_60=Cell::new(U);
store(&v_r_58,arg(args,0));
store(&v_g_59,arg(args,1));
store(&v_b_60,arg(args,2));
{
let v_hex_61=Cell::new(U);
store(&v_hex_61,c.func(v_callback_62,false,Some(this),&[]));
return Ok(c.concat(&[S("#"),c.call(v_hex_61.get(),U,&[v_r_58.get()])?,S(""),c.call(v_hex_61.get(),U,&[v_g_59.get()])?,S(""),c.call(v_hex_61.get(),U,&[v_b_60.get()])?,S("")]));
}
Ok(U)
}
// hyperxUniversalParseHexColor @ 311
fn v_hyperxUniversalParseHexColor_64(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_color_65=Cell::new(U);
store(&v_color_65,arg(args,0));
{
let v_match_66=Cell::new(U);
store(&v_match_66,c.method(c.pattern("^#([0-9a-f]{2})([0-9a-f]{2})([0-9a-f]{2})$","i"),S("exec"),&[c.method(v_color_65.get(),S("trim"),&[])?])?);
if c.truth(B(!c.truth(v_match_66.get()))){return Ok(Null);}
return Ok(c.list(&[c.method(c.global("Number"),S("parseInt"),&[c.get(v_match_66.get(),D(1.0))?,D(16.0)])?,c.method(c.global("Number"),S("parseInt"),&[c.get(v_match_66.get(),D(2.0))?,D(16.0)])?,c.method(c.global("Number"),S("parseInt"),&[c.get(v_match_66.get(),D(3.0))?,D(16.0)])?]));
}
Ok(U)
}
// hyperxUniversalEncodeProfileQuery @ 321
fn v_hyperxUniversalEncodeProfileQuery_67(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_command_68=Cell::new(U);
let v_slot_69=Cell::new(U);
store(&v_command_68,arg(args,0));
let v_v_70=arg(args,1);store(&v_slot_69,if v_v_70.undef(){c.load("m_hyperx_universal",super::m_hyperx_universal::init,"HYPERX_UNIVERSAL_LIVE_SLOT")?}else{v_v_70});
{

return Ok(c.call(c.load("m_hyperx_universal",super::m_hyperx_universal::init,"hyperxUniversalEncodeCommand")?,U,&[v_command_68.get(),c.list(&[D((c.int(v_slot_69.get())&c.int(D(255.0)))as f64)])])?);
}
Ok(U)
}
// hyperxUniversalDecodeDpiTable @ 334
fn v_hyperxUniversalDecodeDpiTable_71(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_reportId_72=Cell::new(U);
let v_data_73=Cell::new(U);
let v_maxStages_74=Cell::new(U);
store(&v_reportId_72,arg(args,0));
store(&v_data_73,arg(args,1));
let v_v_75=arg(args,2);store(&v_maxStages_74,if v_v_75.undef(){c.load("m_hyperx_universal",super::m_hyperx_universal::init,"HYPERX_UNIVERSAL_MAX_STAGES")?}else{v_v_75});
{
let v_pollingRateHz_76=Cell::new(U);
let v_enabledMask_77=Cell::new(U);
let v_rawActive_78=Cell::new(U);
let v_storedStages_79=Cell::new(U);
let v_enabledIndices_80=Cell::new(U);
let v_stages_81=Cell::new(U);
let v_activeStage_82=Cell::new(U);
if c.truth({let left=B(!c.truth(c.call(c.load("m_hyperx_universal",super::m_hyperx_universal::init,"hyperxUniversalIsReply")?,U,&[v_reportId_72.get(),v_data_73.get(),c.get(c.load("m_hyperx_universal",super::m_hyperx_universal::init,"HYPERX_UNIVERSAL_CMD")?,S("DPI_TABLE_READ"))?])?));if !c.truth(left){B(c.cmp(c.get(v_data_73.get(),S("length"))?,c.add(D(4.0),D(c.num(v_maxStages_74.get())*c.num(D(5.0)))))<0.0)}else{left}}){{

return Ok(Null);
}}
store(&v_pollingRateHz_76,c.method(c.load("m_hyperx_universal",super::m_hyperx_universal::init,"HYPERX_UNIVERSAL_POLLING_DECODE")?,S("get"),&[c.get(v_data_73.get(),D(1.0))?])?);
if c.truth(B(c.eq(v_pollingRateHz_76.get(),U))){return Ok(Null);}
store(&v_enabledMask_77,c.get(v_data_73.get(),D(2.0))?);
store(&v_rawActive_78,c.get(v_data_73.get(),D(3.0))?);
store(&v_storedStages_79,c.list(&[]));
store(&v_enabledIndices_80,c.list(&[]));
store(&v_stages_81,c.list(&[]));
{let v_i_84=Cell::new(U);store(&v_i_84,D(0.0));'v_loop_83: while c.truth(B(c.cmp(v_i_84.get(),v_maxStages_74.get())<0.0)){c.step()?;'v_loop_83_next: {{
let v_offset_85=Cell::new(U);
let v_code_86=Cell::new(U);
let v_dpi_87=Cell::new(U);
let v_color_88=Cell::new(U);
let v_entry_89=Cell::new(U);
store(&v_offset_85,c.add(D(4.0),D(c.num(v_i_84.get())*c.num(D(5.0)))));
store(&v_code_86,D((c.int(c.get(v_data_73.get(),v_offset_85.get())?)|c.int(D((c.int(c.get(v_data_73.get(),c.add(v_offset_85.get(),D(1.0)))?)<<(c.int(D(8.0))&31))as f64)))as f64));
store(&v_dpi_87,c.call(c.load("m_hyperx_universal",super::m_hyperx_universal::init,"hyperxUniversalCodeToDpi")?,U,&[v_code_86.get()])?);
store(&v_color_88,c.call(c.load("m_hyperx_universal",super::m_hyperx_universal::init,"hyperxUniversalFormatHexColor")?,U,&[c.get(v_data_73.get(),c.add(v_offset_85.get(),D(2.0)))?,c.get(v_data_73.get(),c.add(v_offset_85.get(),D(3.0)))?,c.get(v_data_73.get(),c.add(v_offset_85.get(),D(4.0)))?])?);
store(&v_entry_89,c.obj(&[(S("dpi"),v_dpi_87.get()),
(S("color"),v_color_88.get())]));
let _=c.method(v_storedStages_79.get(),S("push"),&[v_entry_89.get()])?;
if c.truth(D((c.int(D((c.int(v_enabledMask_77.get())>>(c.int(v_i_84.get())&31))as f64))&c.int(D(1.0)))as f64)){{

let _=c.method(v_enabledIndices_80.get(),S("push"),&[v_i_84.get()])?;
let _=c.method(v_stages_81.get(),S("push"),&[v_entry_89.get()])?;
}}
}}let _={let old=v_i_84.get();let new=c.add(old,D(1.0));store(&v_i_84,new);new};}}
if c.truth(B(c.eq(c.get(v_stages_81.get(),S("length"))?,D(0.0)))){return Ok(Null);}
store(&v_activeStage_82,{if c.truth(c.method(v_enabledIndices_80.get(),S("includes"),&[v_rawActive_78.get()])?){c.method(v_enabledIndices_80.get(),S("indexOf"),&[v_rawActive_78.get()])?}else{D(0.0)}});
return Ok(c.obj(&[(S("pollingRateHz"),v_pollingRateHz_76.get()),
(S("enabledMask"),v_enabledMask_77.get()),
(S("activeStage"),v_activeStage_82.get()),
(S("stages"),v_stages_81.get()),
(S("storedStages"),v_storedStages_79.get())]));
}
Ok(U)
}
// hyperxUniversalEncodeDpiTable @ 380
fn v_hyperxUniversalEncodeDpiTable_90(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_table_91=Cell::new(U);
let v_slot_92=Cell::new(U);
store(&v_table_91,arg(args,0));
let v_v_93=arg(args,1);store(&v_slot_92,if v_v_93.undef(){c.load("m_hyperx_universal",super::m_hyperx_universal::init,"HYPERX_UNIVERSAL_ONBOARD_SLOT")?}else{v_v_93});
{
let v_rateCode_94=Cell::new(U);
let v_fullMask_95=Cell::new(U);
let v_preservedSlots_96=Cell::new(U);
let v_preservePhysicalLayout_97=Cell::new(U);
let v_enabledMask_98=Cell::new(U);
let v_activePhysicalSlot_99=Cell::new(U);
let v_allStages_100=Cell::new(U);
let v_payload_101=Cell::new(U);
store(&v_rateCode_94,c.method(c.load("m_hyperx_universal",super::m_hyperx_universal::init,"HYPERX_UNIVERSAL_POLLING_ENCODE")?,S("get"),&[c.get(v_table_91.get(),S("pollingRateHz"))?])?);
if c.truth(B(c.eq(v_rateCode_94.get(),U))){return Ok(Null);}
if c.truth({let left=B(c.cmp(c.get(c.get(v_table_91.get(),S("stages"))?,S("length"))?,D(1.0))<0.0);if !c.truth(left){B(c.cmp(c.get(c.get(v_table_91.get(),S("stages"))?,S("length"))?,c.load("m_hyperx_universal",super::m_hyperx_universal::init,"HYPERX_UNIVERSAL_MAX_STAGES")?)>0.0)}else{left}}){return Ok(Null);}
if c.truth({let left=B(c.cmp(c.get(v_table_91.get(),S("activeStage"))?,D(0.0))<0.0);if !c.truth(left){B(c.cmp(c.get(v_table_91.get(),S("activeStage"))?,c.get(c.get(v_table_91.get(),S("stages"))?,S("length"))?)>=0.0)}else{left}}){return Ok(Null);}
store(&v_fullMask_95,D(c.num(D((c.int(D(1.0))<<(c.int(c.load("m_hyperx_universal",super::m_hyperx_universal::init,"HYPERX_UNIVERSAL_MAX_STAGES")?)&31))as f64))-c.num(D(1.0))));
store(&v_preservedSlots_96,c.list(&[]));
if c.truth(B(!c.eq(c.get(v_table_91.get(),S("enabledMask"))?,U))){{
let v_masked_102=Cell::new(U);
store(&v_masked_102,D((c.int(c.get(v_table_91.get(),S("enabledMask"))?)&c.int(v_fullMask_95.get()))as f64));
{let v_i_104=Cell::new(U);store(&v_i_104,D(0.0));'v_loop_103: while c.truth(B(c.cmp(v_i_104.get(),c.load("m_hyperx_universal",super::m_hyperx_universal::init,"HYPERX_UNIVERSAL_MAX_STAGES")?)<0.0)){c.step()?;'v_loop_103_next: {{

if c.truth(D((c.int(D((c.int(v_masked_102.get())>>(c.int(v_i_104.get())&31))as f64))&c.int(D(1.0)))as f64)){let _=c.method(v_preservedSlots_96.get(),S("push"),&[v_i_104.get()])?;}
}}let _={let old=v_i_104.get();let new=c.add(old,D(1.0));store(&v_i_104,new);new};}}
}}
store(&v_preservePhysicalLayout_97,B(c.eq(c.get(v_preservedSlots_96.get(),S("length"))?,c.get(c.get(v_table_91.get(),S("stages"))?,S("length"))?)));
store(&v_enabledMask_98,{if c.truth(v_preservePhysicalLayout_97.get()){D((c.int(c.get(v_table_91.get(),S("enabledMask"))?)&c.int(v_fullMask_95.get()))as f64)}else{D(c.num(D((c.int(D(1.0))<<(c.int(c.get(c.get(v_table_91.get(),S("stages"))?,S("length"))?)&31))as f64))-c.num(D(1.0)))}});
store(&v_activePhysicalSlot_99,{if c.truth(v_preservePhysicalLayout_97.get()){c.get(v_preservedSlots_96.get(),c.get(v_table_91.get(),S("activeStage"))?)?}else{c.get(v_table_91.get(),S("activeStage"))?}});
store(&v_allStages_100,c.list(&[]));
if c.truth(v_preservePhysicalLayout_97.get()){{
let v_highestSlot_105=Cell::new(U);
let v_totalSlots_106=Cell::new(U);
let v_slotToOrdinal_107=Cell::new(U);
store(&v_highestSlot_105,c.get(v_preservedSlots_96.get(),D(c.num(c.get(v_preservedSlots_96.get(),S("length"))?)-c.num(D(1.0))))?);
store(&v_totalSlots_106,c.method(c.global("Math"),S("min"),&[c.load("m_hyperx_universal",super::m_hyperx_universal::init,"HYPERX_UNIVERSAL_MAX_STAGES")?,c.method(c.global("Math"),S("max"),&[{let left='v_opt_108: {c.get({let optional=c.get(v_table_91.get(),S("storedStages"))?;if optional.nil(){break 'v_opt_108 U;}optional},S("length"))?};if left.nil(){D(0.0)}else{left}},c.add(v_highestSlot_105.get(),D(1.0))])?])?);
store(&v_slotToOrdinal_107,c.new_(c.global("Map"),&[])?);
{let v_ordinal_110=Cell::new(U);store(&v_ordinal_110,D(0.0));'v_loop_109: while c.truth(B(c.cmp(v_ordinal_110.get(),c.get(v_preservedSlots_96.get(),S("length"))?)<0.0)){c.step()?;'v_loop_109_next: {{

let _=c.method(v_slotToOrdinal_107.get(),S("set"),&[c.get(v_preservedSlots_96.get(),v_ordinal_110.get())?,v_ordinal_110.get()])?;
}}let _={let old=v_ordinal_110.get();let new=c.add(old,D(1.0));store(&v_ordinal_110,new);new};}}
{let v_i_112=Cell::new(U);store(&v_i_112,D(0.0));'v_loop_111: while c.truth(B(c.cmp(v_i_112.get(),v_totalSlots_106.get())<0.0)){c.step()?;'v_loop_111_next: {{
let v_ordinal_113=Cell::new(U);
store(&v_ordinal_113,c.method(v_slotToOrdinal_107.get(),S("get"),&[v_i_112.get()])?);
if c.truth(B(!c.eq(v_ordinal_113.get(),U))){{

let _=c.method(v_allStages_100.get(),S("push"),&[c.get(c.get(v_table_91.get(),S("stages"))?,v_ordinal_113.get())?])?;
}}else{if c.truth({let left=c.get(v_table_91.get(),S("storedStages"))?;if c.truth(left){B(c.cmp(v_i_112.get(),c.get(c.get(v_table_91.get(),S("storedStages"))?,S("length"))?)<0.0)}else{left}}){{

let _=c.method(v_allStages_100.get(),S("push"),&[c.get(c.get(v_table_91.get(),S("storedStages"))?,v_i_112.get())?])?;
}}else{{

let _=c.method(v_allStages_100.get(),S("push"),&[c.obj(&[(S("dpi"),D(800.0)),
(S("color"),S("#ffffff"))])])?;
}}}
}}let _={let old=v_i_112.get();let new=c.add(old,D(1.0));store(&v_i_112,new);new};}}
}}else{{

{let v_i_115=Cell::new(U);store(&v_i_115,D(0.0));'v_loop_114: while c.truth(B(c.cmp(v_i_115.get(),c.load("m_hyperx_universal",super::m_hyperx_universal::init,"HYPERX_UNIVERSAL_MAX_STAGES")?)<0.0)){c.step()?;'v_loop_114_next: {{

if c.truth(B(c.cmp(v_i_115.get(),c.get(c.get(v_table_91.get(),S("stages"))?,S("length"))?)<0.0)){{

let _=c.method(v_allStages_100.get(),S("push"),&[c.get(c.get(v_table_91.get(),S("stages"))?,v_i_115.get())?])?;
}}else{if c.truth({let left=c.get(v_table_91.get(),S("storedStages"))?;if c.truth(left){B(c.cmp(v_i_115.get(),c.get(c.get(v_table_91.get(),S("storedStages"))?,S("length"))?)<0.0)}else{left}}){{

let _=c.method(v_allStages_100.get(),S("push"),&[c.get(c.get(v_table_91.get(),S("storedStages"))?,v_i_115.get())?])?;
}}}
}}let _={let old=v_i_115.get();let new=c.add(old,D(1.0));store(&v_i_115,new);new};}}
}}
store(&v_payload_101,c.new_(c.global("Uint8Array"),&[c.add(D(5.0),D(c.num(c.get(v_allStages_100.get(),S("length"))?)*c.num(D(5.0))))])?);
let _={let obj=v_payload_101.get();let key=D(0.0);c.set(obj,key,D((c.int(v_slot_92.get())&c.int(D(255.0)))as f64))?};
let _={let obj=v_payload_101.get();let key=D(1.0);c.set(obj,key,D((c.int(D((c.int(v_slot_92.get())>>(c.int(D(8.0))&31))as f64))&c.int(D(255.0)))as f64))?};
let _={let obj=v_payload_101.get();let key=D(2.0);c.set(obj,key,v_rateCode_94.get())?};
let _={let obj=v_payload_101.get();let key=D(3.0);c.set(obj,key,v_enabledMask_98.get())?};
let _={let obj=v_payload_101.get();let key=D(4.0);c.set(obj,key,v_activePhysicalSlot_99.get())?};
{let v_i_117=Cell::new(U);store(&v_i_117,D(0.0));'v_loop_116: while c.truth(B(c.cmp(v_i_117.get(),c.get(v_allStages_100.get(),S("length"))?)<0.0)){c.step()?;'v_loop_116_next: {{
let v_stage_118=Cell::new(U);
let v_code_119=Cell::new(U);
let v_rgb_120=Cell::new(U);
let v_offset_121=Cell::new(U);
store(&v_stage_118,c.get(v_allStages_100.get(),v_i_117.get())?);
store(&v_code_119,c.call(c.load("m_hyperx_universal",super::m_hyperx_universal::init,"hyperxUniversalDpiToCode")?,U,&[c.get(v_stage_118.get(),S("dpi"))?])?);
store(&v_rgb_120,{let left=c.call(c.load("m_hyperx_universal",super::m_hyperx_universal::init,"hyperxUniversalParseHexColor")?,U,&[c.get(v_stage_118.get(),S("color"))?])?;if left.nil(){c.list(&[D(255.0),D(255.0),D(255.0)])}else{left}});
store(&v_offset_121,c.add(D(5.0),D(c.num(v_i_117.get())*c.num(D(5.0)))));
let _={let obj=v_payload_101.get();let key=v_offset_121.get();c.set(obj,key,D((c.int(v_code_119.get())&c.int(D(255.0)))as f64))?};
let _={let obj=v_payload_101.get();let key=c.add(v_offset_121.get(),D(1.0));c.set(obj,key,D((c.int(D((c.int(v_code_119.get())>>(c.int(D(8.0))&31))as f64))&c.int(D(255.0)))as f64))?};
let _={let obj=v_payload_101.get();let key=c.add(v_offset_121.get(),D(2.0));c.set(obj,key,c.get(v_rgb_120.get(),D(0.0))?)?};
let _={let obj=v_payload_101.get();let key=c.add(v_offset_121.get(),D(3.0));c.set(obj,key,c.get(v_rgb_120.get(),D(1.0))?)?};
let _={let obj=v_payload_101.get();let key=c.add(v_offset_121.get(),D(4.0));c.set(obj,key,c.get(v_rgb_120.get(),D(2.0))?)?};
}}let _={let old=v_i_117.get();let new=c.add(old,D(1.0));store(&v_i_117,new);new};}}
return Ok(c.call(c.load("m_hyperx_universal",super::m_hyperx_universal::init,"hyperxUniversalEncodeCommand")?,U,&[c.get(c.load("m_hyperx_universal",super::m_hyperx_universal::init,"HYPERX_UNIVERSAL_CMD")?,S("DPI_TABLE"))?,v_payload_101.get()])?);
}
Ok(U)
}
// hyperxUniversalDecodeSensor @ 467
fn v_hyperxUniversalDecodeSensor_122(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_reportId_123=Cell::new(U);
let v_data_124=Cell::new(U);
store(&v_reportId_123,arg(args,0));
store(&v_data_124,arg(args,1));
{
let v_lodByte_125=Cell::new(U);
let v_rawAngle_126=Cell::new(U);
let v_signedAngle_127=Cell::new(U);
if c.truth({let left=B(!c.truth(c.call(c.load("m_hyperx_universal",super::m_hyperx_universal::init,"hyperxUniversalIsReply")?,U,&[v_reportId_123.get(),v_data_124.get(),c.get(c.load("m_hyperx_universal",super::m_hyperx_universal::init,"HYPERX_UNIVERSAL_CMD")?,S("SENSOR_READ"))?])?));if !c.truth(left){B(c.cmp(c.get(v_data_124.get(),S("length"))?,D(6.0))<0.0)}else{left}}){{

return Ok(Null);
}}
store(&v_lodByte_125,c.get(v_data_124.get(),D(4.0))?);
if c.truth({let left=B(!c.eq(v_lodByte_125.get(),D(0.0)));if c.truth(left){B(!c.eq(v_lodByte_125.get(),D(2.0)))}else{left}}){return Ok(Null);}
store(&v_rawAngle_126,c.get(v_data_124.get(),D(2.0))?);
store(&v_signedAngle_127,{if c.truth(B(c.cmp(v_rawAngle_126.get(),D(128.0))>=0.0)){D(c.num(v_rawAngle_126.get())-c.num(D(256.0)))}else{v_rawAngle_126.get()}});
return Ok(c.obj(&[(S("angleSnapping"),B(!c.eq(c.get(v_data_124.get(),D(1.0))?,D(0.0)))),
(S("angleTune"),v_signedAngle_127.get()),
(S("angleTuneEnable"),B(!c.eq(c.get(v_data_124.get(),D(3.0))?,D(0.0)))),
(S("liftOffDistance"),{if c.truth(B(c.eq(v_lodByte_125.get(),D(2.0)))){S("High")}else{S("Low")}}),
(S("motionSync"),B(!c.eq(c.get(v_data_124.get(),D(5.0))?,D(0.0))))]));
}
Ok(U)
}
// hyperxUniversalEncodeSensor @ 484
fn v_hyperxUniversalEncodeSensor_128(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_settings_129=Cell::new(U);
let v_slot_130=Cell::new(U);
store(&v_settings_129,arg(args,0));
let v_v_131=arg(args,1);store(&v_slot_130,if v_v_131.undef(){c.load("m_hyperx_universal",super::m_hyperx_universal::init,"HYPERX_UNIVERSAL_ONBOARD_SLOT")?}else{v_v_131});
{
let v_angleByte_132=Cell::new(U);
store(&v_angleByte_132,{if c.truth(B(c.cmp(c.get(v_settings_129.get(),S("angleTune"))?,D(0.0))<0.0)){D((c.int(c.add(D(256.0),c.get(v_settings_129.get(),S("angleTune"))?))&c.int(D(255.0)))as f64)}else{D((c.int(c.get(v_settings_129.get(),S("angleTune"))?)&c.int(D(255.0)))as f64)}});
return Ok(c.call(c.load("m_hyperx_universal",super::m_hyperx_universal::init,"hyperxUniversalEncodeCommand")?,U,&[c.get(c.load("m_hyperx_universal",super::m_hyperx_universal::init,"HYPERX_UNIVERSAL_CMD")?,S("SENSOR"))?,c.list(&[D((c.int(v_slot_130.get())&c.int(D(255.0)))as f64),D((c.int(D((c.int(v_slot_130.get())>>(c.int(D(8.0))&31))as f64))&c.int(D(255.0)))as f64),{if c.truth(c.get(v_settings_129.get(),S("angleSnapping"))?){D(1.0)}else{D(0.0)}},v_angleByte_132.get(),{if c.truth(c.get(v_settings_129.get(),S("angleTuneEnable"))?){D(1.0)}else{D(0.0)}},{if c.truth(B(c.eq(c.get(v_settings_129.get(),S("liftOffDistance"))?,S("High")))){D(2.0)}else{D(0.0)}},{if c.truth(c.get(v_settings_129.get(),S("motionSync"))?){D(1.0)}else{D(0.0)}}])])?);
}
Ok(U)
}
// hyperxUniversalPercentToBrightnessRaw @ 498
fn v_hyperxUniversalPercentToBrightnessRaw_133(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_percent_134=Cell::new(U);
store(&v_percent_134,arg(args,0));
{
let v_clamped_135=Cell::new(U);
store(&v_clamped_135,c.method(c.global("Math"),S("max"),&[D(0.0),c.method(c.global("Math"),S("min"),&[D(100.0),c.method(c.global("Math"),S("round"),&[v_percent_134.get()])?])?])?);
return Ok(c.method(c.global("Math"),S("floor"),&[D(c.num(D(c.num(v_clamped_135.get())*c.num(D(255.0))))/c.num(D(100.0)))])?);
}
Ok(U)
}
// hyperxUniversalBrightnessRawToPercent @ 502
fn v_hyperxUniversalBrightnessRawToPercent_136(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_raw_137=Cell::new(U);
store(&v_raw_137,arg(args,0));
{

return Ok(c.method(c.global("Math"),S("round"),&[D(c.num(D(c.num(c.method(c.global("Math"),S("max"),&[D(0.0),c.method(c.global("Math"),S("min"),&[D(255.0),v_raw_137.get()])?])?)*c.num(D(100.0))))/c.num(D(255.0)))])?);
}
Ok(U)
}
// hyperxUniversalDecodeBrightness @ 505
fn v_hyperxUniversalDecodeBrightness_138(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_reportId_139=Cell::new(U);
let v_data_140=Cell::new(U);
store(&v_reportId_139,arg(args,0));
store(&v_data_140,arg(args,1));
{

if c.truth({let left=B(!c.truth(c.call(c.load("m_hyperx_universal",super::m_hyperx_universal::init,"hyperxUniversalIsReply")?,U,&[v_reportId_139.get(),v_data_140.get(),c.get(c.load("m_hyperx_universal",super::m_hyperx_universal::init,"HYPERX_UNIVERSAL_CMD")?,S("BRIGHTNESS_READ"))?])?));if !c.truth(left){B(c.cmp(c.get(v_data_140.get(),S("length"))?,D(2.0))<0.0)}else{left}}){{

return Ok(Null);
}}
return Ok(c.call(c.load("m_hyperx_universal",super::m_hyperx_universal::init,"hyperxUniversalBrightnessRawToPercent")?,U,&[c.get(v_data_140.get(),D(1.0))?])?);
}
Ok(U)
}
// hyperxUniversalEncodeBrightness @ 511
fn v_hyperxUniversalEncodeBrightness_141(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_percent_142=Cell::new(U);
let v_slot_143=Cell::new(U);
store(&v_percent_142,arg(args,0));
let v_v_144=arg(args,1);store(&v_slot_143,if v_v_144.undef(){c.load("m_hyperx_universal",super::m_hyperx_universal::init,"HYPERX_UNIVERSAL_ONBOARD_SLOT")?}else{v_v_144});
{

return Ok(c.call(c.load("m_hyperx_universal",super::m_hyperx_universal::init,"hyperxUniversalEncodeCommand")?,U,&[c.get(c.load("m_hyperx_universal",super::m_hyperx_universal::init,"HYPERX_UNIVERSAL_CMD")?,S("BRIGHTNESS"))?,c.list(&[D((c.int(v_slot_143.get())&c.int(D(255.0)))as f64),D((c.int(D((c.int(v_slot_143.get())>>(c.int(D(8.0))&31))as f64))&c.int(D(255.0)))as f64),c.call(c.load("m_hyperx_universal",super::m_hyperx_universal::init,"hyperxUniversalPercentToBrightnessRaw")?,U,&[v_percent_142.get()])?])])?);
}
Ok(U)
}
// hyperxUniversalSpeedToDuration @ 530
fn v_hyperxUniversalSpeedToDuration_145(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_speed_146=Cell::new(U);
store(&v_speed_146,arg(args,0));
{
let v_index_147=Cell::new(U);
store(&v_index_147,c.method(c.global("Math"),S("max"),&[D(0.0),c.method(c.global("Math"),S("min"),&[D(c.num(c.get(c.load("m_hyperx_universal",super::m_hyperx_universal::init,"SPEED_TO_DURATION")?,S("length"))?)-c.num(D(1.0))),D(c.num(c.method(c.global("Math"),S("round"),&[v_speed_146.get()])?)-c.num(D(1.0)))])?])?);
return Ok(c.get(c.load("m_hyperx_universal",super::m_hyperx_universal::init,"SPEED_TO_DURATION")?,v_index_147.get())?);
}
Ok(U)
}
// hyperxUniversalDurationToSpeed @ 534
fn v_hyperxUniversalDurationToSpeed_148(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_duration_149=Cell::new(U);
store(&v_duration_149,arg(args,0));
{
let v_bestIndex_150=Cell::new(U);
let v_bestDiff_151=Cell::new(U);
store(&v_bestIndex_150,D(3.0));
store(&v_bestDiff_151,c.get(c.global("Number"),S("POSITIVE_INFINITY"))?);
{let v_i_153=Cell::new(U);store(&v_i_153,D(0.0));'v_loop_152: while c.truth(B(c.cmp(v_i_153.get(),c.get(c.load("m_hyperx_universal",super::m_hyperx_universal::init,"SPEED_TO_DURATION")?,S("length"))?)<0.0)){c.step()?;'v_loop_152_next: {{
let v_diff_154=Cell::new(U);
store(&v_diff_154,c.method(c.global("Math"),S("abs"),&[D(c.num(c.get(c.load("m_hyperx_universal",super::m_hyperx_universal::init,"SPEED_TO_DURATION")?,v_i_153.get())?)-c.num(v_duration_149.get()))])?);
if c.truth(B(c.cmp(v_diff_154.get(),v_bestDiff_151.get())<0.0)){{

let _={store(&v_bestDiff_151,v_diff_154.get())};
let _={store(&v_bestIndex_150,v_i_153.get())};
}}
}}let _={let old=v_i_153.get();let new=c.add(old,D(1.0));store(&v_i_153,new);new};}}
return Ok(c.add(v_bestIndex_150.get(),D(1.0)));
}
Ok(U)
}
// hyperxUniversalDecodeLighting @ 561
fn v_hyperxUniversalDecodeLighting_155(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_reportId_156=Cell::new(U);
let v_data_157=Cell::new(U);
store(&v_reportId_156,arg(args,0));
store(&v_data_157,arg(args,1));
{
let v_rawMode_158=Cell::new(U);
let v_triggerMode_159=Cell::new(U);
let v_duration_160=Cell::new(U);
let v_direction_161=Cell::new(U);
let v_colorType_162=Cell::new(U);
let v_color_163=Cell::new(U);
let v_mode_164=Cell::new(U);
if c.truth({let left=B(!c.truth(c.call(c.load("m_hyperx_universal",super::m_hyperx_universal::init,"hyperxUniversalIsReply")?,U,&[v_reportId_156.get(),v_data_157.get(),c.get(c.load("m_hyperx_universal",super::m_hyperx_universal::init,"HYPERX_UNIVERSAL_CMD")?,S("LIGHTING_READ"))?])?));if !c.truth(left){B(c.cmp(c.get(v_data_157.get(),S("length"))?,D(23.0))<0.0)}else{left}}){{

return Ok(Null);
}}
store(&v_rawMode_158,c.get(v_data_157.get(),D(1.0))?);
store(&v_triggerMode_159,c.get(v_data_157.get(),D(15.0))?);
if c.truth({let left=B(c.eq(v_rawMode_158.get(),D(0.0)));if c.truth(left){B(c.cmp(v_triggerMode_159.get(),D(128.0))>=0.0)}else{left}}){{
let v_duration_165=Cell::new(U);
let v_color_166=Cell::new(U);
store(&v_duration_165,D((c.int(c.get(v_data_157.get(),D(16.0))?)|c.int(D((c.int(c.get(v_data_157.get(),D(17.0))?)<<(c.int(D(8.0))&31))as f64)))as f64));
store(&v_color_166,c.call(c.load("m_hyperx_universal",super::m_hyperx_universal::init,"hyperxUniversalFormatHexColor")?,U,&[c.get(v_data_157.get(),D(20.0))?,c.get(v_data_157.get(),D(21.0))?,c.get(v_data_157.get(),D(22.0))?])?);
return Ok(c.obj(&[(S("mode"),S("Reactive")),
(S("rawMode"),v_triggerMode_159.get()),
(S("duration"),v_duration_165.get()),
(S("speed"),c.call(c.load("m_hyperx_universal",super::m_hyperx_universal::init,"hyperxUniversalDurationToSpeed")?,U,&[D((c.int(v_duration_165.get())&c.int(D(255.0)))as f64)])?),
(S("direction"),c.get(v_data_157.get(),D(18.0))?),
(S("colorType"),c.get(v_data_157.get(),D(19.0))?),
(S("color"),v_color_166.get())]));
}}
store(&v_duration_160,D((c.int(c.get(v_data_157.get(),D(2.0))?)|c.int(D((c.int(c.get(v_data_157.get(),D(3.0))?)<<(c.int(D(8.0))&31))as f64)))as f64));
store(&v_direction_161,c.get(v_data_157.get(),D(4.0))?);
store(&v_colorType_162,c.get(v_data_157.get(),D(5.0))?);
store(&v_color_163,c.call(c.load("m_hyperx_universal",super::m_hyperx_universal::init,"hyperxUniversalFormatHexColor")?,U,&[c.get(v_data_157.get(),D(6.0))?,c.get(v_data_157.get(),D(7.0))?,c.get(v_data_157.get(),D(8.0))?])?);
store(&v_mode_164,U);
if c.truth(B(c.eq(v_rawMode_158.get(),D(0.0)))){let _={store(&v_mode_164,S("Off"))};}else{if c.truth(B(c.eq(v_rawMode_158.get(),D(1.0)))){let _={store(&v_mode_164,S("Static"))};}else{if c.truth(B(c.eq(v_rawMode_158.get(),D(2.0)))){let _={store(&v_mode_164,S("Breathing single"))};}else{if c.truth(B(c.eq(v_rawMode_158.get(),D(3.0)))){let _={store(&v_mode_164,S("Wave"))};}else{let _={store(&v_mode_164,S("Cycling"))};}}}}
return Ok(c.obj(&[(S("mode"),v_mode_164.get()),
(S("rawMode"),v_rawMode_158.get()),
(S("duration"),v_duration_160.get()),
(S("speed"),c.call(c.load("m_hyperx_universal",super::m_hyperx_universal::init,"hyperxUniversalDurationToSpeed")?,U,&[D((c.int(v_duration_160.get())&c.int(D(255.0)))as f64)])?),
(S("direction"),v_direction_161.get()),
(S("colorType"),v_colorType_162.get()),
(S("color"),v_color_163.get())]));
}
Ok(U)
}
// hyperxUniversalEncodeLighting @ 608
fn v_hyperxUniversalEncodeLighting_167(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_preset_168=Cell::new(U);
let v_slot_169=Cell::new(U);
store(&v_preset_168,arg(args,0));
let v_v_170=arg(args,1);store(&v_slot_169,if v_v_170.undef(){c.load("m_hyperx_universal",super::m_hyperx_universal::init,"HYPERX_UNIVERSAL_ONBOARD_SLOT")?}else{v_v_170});
{
let v_rgb_171=Cell::new(U);
let v_duration_172=Cell::new(U);
let v_payload_173=Cell::new(U);
store(&v_rgb_171,{let left={if c.truth(c.get(v_preset_168.get(),S("color"))?){c.call(c.load("m_hyperx_universal",super::m_hyperx_universal::init,"hyperxUniversalParseHexColor")?,U,&[c.get(v_preset_168.get(),S("color"))?])?}else{Null}};if left.nil(){c.list(&[D(255.0),D(0.0),D(0.0)])}else{left}});
store(&v_duration_172,c.call(c.load("m_hyperx_universal",super::m_hyperx_universal::init,"hyperxUniversalSpeedToDuration")?,U,&[{let left=c.get(v_preset_168.get(),S("speed"))?;if left.nil(){D(4.0)}else{left}}])?);
store(&v_payload_173,c.new_(c.global("Uint8Array"),&[D(30.0)])?);
let _={let obj=v_payload_173.get();let key=D(0.0);c.set(obj,key,D((c.int(v_slot_169.get())&c.int(D(255.0)))as f64))?};
let _={let obj=v_payload_173.get();let key=D(1.0);c.set(obj,key,D((c.int(D((c.int(v_slot_169.get())>>(c.int(D(8.0))&31))as f64))&c.int(D(255.0)))as f64))?};
if c.truth(B(c.eq(c.get(v_preset_168.get(),S("mode"))?,S("Off")))){{

let _={let obj=v_payload_173.get();let key=D(2.0);c.set(obj,key,D(0.0))?};
}}else{if c.truth(B(c.eq(c.get(v_preset_168.get(),S("mode"))?,S("Static")))){{

let _={let obj=v_payload_173.get();let key=D(2.0);c.set(obj,key,D(1.0))?};
let _={let obj=v_payload_173.get();let key=D(6.0);c.set(obj,key,D(1.0))?};
let _={let obj=v_payload_173.get();let key=D(7.0);c.set(obj,key,c.get(v_rgb_171.get(),D(0.0))?)?};
let _={let obj=v_payload_173.get();let key=D(8.0);c.set(obj,key,c.get(v_rgb_171.get(),D(1.0))?)?};
let _={let obj=v_payload_173.get();let key=D(9.0);c.set(obj,key,c.get(v_rgb_171.get(),D(2.0))?)?};
}}else{if c.truth(B(c.eq(c.get(v_preset_168.get(),S("mode"))?,S("Breathing single")))){{

let _={let obj=v_payload_173.get();let key=D(2.0);c.set(obj,key,D(2.0))?};
let _={let obj=v_payload_173.get();let key=D(3.0);c.set(obj,key,D((c.int(v_duration_172.get())&c.int(D(255.0)))as f64))?};
let _={let obj=v_payload_173.get();let key=D(6.0);c.set(obj,key,D(1.0))?};
let _={let obj=v_payload_173.get();let key=D(7.0);c.set(obj,key,c.get(v_rgb_171.get(),D(0.0))?)?};
let _={let obj=v_payload_173.get();let key=D(8.0);c.set(obj,key,c.get(v_rgb_171.get(),D(1.0))?)?};
let _={let obj=v_payload_173.get();let key=D(9.0);c.set(obj,key,c.get(v_rgb_171.get(),D(2.0))?)?};
}}else{if c.truth(B(c.eq(c.get(v_preset_168.get(),S("mode"))?,S("Wave")))){{

let _={let obj=v_payload_173.get();let key=D(2.0);c.set(obj,key,D(3.0))?};
let _={let obj=v_payload_173.get();let key=D(3.0);c.set(obj,key,D((c.int(v_duration_172.get())&c.int(D(255.0)))as f64))?};
let _={let obj=v_payload_173.get();let key=D(6.0);c.set(obj,key,D(254.0))?};
}}else{if c.truth(B(c.eq(c.get(v_preset_168.get(),S("mode"))?,S("Reactive")))){{

let _={let obj=v_payload_173.get();let key=D(2.0);c.set(obj,key,D(0.0))?};
let _={let obj=v_payload_173.get();let key=D(16.0);c.set(obj,key,D(128.0))?};
let _={let obj=v_payload_173.get();let key=D(17.0);c.set(obj,key,D((c.int(v_duration_172.get())&c.int(D(255.0)))as f64))?};
let _={let obj=v_payload_173.get();let key=D(20.0);c.set(obj,key,D(1.0))?};
let _={let obj=v_payload_173.get();let key=D(21.0);c.set(obj,key,c.get(v_rgb_171.get(),D(0.0))?)?};
let _={let obj=v_payload_173.get();let key=D(22.0);c.set(obj,key,c.get(v_rgb_171.get(),D(1.0))?)?};
let _={let obj=v_payload_173.get();let key=D(23.0);c.set(obj,key,c.get(v_rgb_171.get(),D(2.0))?)?};
}}else{{

let _={let obj=v_payload_173.get();let key=D(2.0);c.set(obj,key,D(4.0))?};
let _={let obj=v_payload_173.get();let key=D(3.0);c.set(obj,key,D((c.int(v_duration_172.get())&c.int(D(255.0)))as f64))?};
let _={let obj=v_payload_173.get();let key=D(6.0);c.set(obj,key,D(254.0))?};
}}}}}}
return Ok(c.call(c.load("m_hyperx_universal",super::m_hyperx_universal::init,"hyperxUniversalEncodeCommand")?,U,&[c.get(c.load("m_hyperx_universal",super::m_hyperx_universal::init,"HYPERX_UNIVERSAL_CMD")?,S("LIGHTING_PRESET"))?,v_payload_173.get()])?);
}
Ok(U)
}
// hyperxUniversalEncodeKeyPagesQuery @ 709
fn v_hyperxUniversalEncodeKeyPagesQuery_174(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_slot_175=Cell::new(U);
let v_layer_176=Cell::new(U);
let v_v_177=arg(args,0);store(&v_slot_175,if v_v_177.undef(){c.load("m_hyperx_universal",super::m_hyperx_universal::init,"HYPERX_UNIVERSAL_LIVE_SLOT")?}else{v_v_177});
let v_v_178=arg(args,1);store(&v_layer_176,if v_v_178.undef(){c.load("m_hyperx_universal",super::m_hyperx_universal::init,"HYPERX_UNIVERSAL_BASE_LAYER")?}else{v_v_178});
{

return Ok(c.call(c.load("m_hyperx_universal",super::m_hyperx_universal::init,"hyperxUniversalEncodeCommand")?,U,&[c.get(c.load("m_hyperx_universal",super::m_hyperx_universal::init,"HYPERX_UNIVERSAL_CMD")?,S("KEY_PAGES_READ"))?,c.list(&[D((c.int(v_slot_175.get())&c.int(D(255.0)))as f64),D((c.int(v_layer_176.get())&c.int(D(255.0)))as f64)])])?);
}
Ok(U)
}
// hyperxUniversalEncodeKeyPageQuery @ 712
fn v_hyperxUniversalEncodeKeyPageQuery_179(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_page_180=Cell::new(U);
let v_slot_181=Cell::new(U);
store(&v_page_180,arg(args,0));
let v_v_182=arg(args,1);store(&v_slot_181,if v_v_182.undef(){c.load("m_hyperx_universal",super::m_hyperx_universal::init,"HYPERX_UNIVERSAL_LIVE_SLOT")?}else{v_v_182});
{

return Ok(c.call(c.load("m_hyperx_universal",super::m_hyperx_universal::init,"hyperxUniversalEncodeCommand")?,U,&[c.get(c.load("m_hyperx_universal",super::m_hyperx_universal::init,"HYPERX_UNIVERSAL_CMD")?,S("KEY_PAGE_READ"))?,c.list(&[D((c.int(v_slot_181.get())&c.int(D(255.0)))as f64),D((c.int(v_page_180.get())&c.int(D(255.0)))as f64)])])?);
}
Ok(U)
}
// hyperxUniversalDecodeKeyPageCount @ 715
fn v_hyperxUniversalDecodeKeyPageCount_183(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_reportId_184=Cell::new(U);
let v_data_185=Cell::new(U);
store(&v_reportId_184,arg(args,0));
store(&v_data_185,arg(args,1));
{

if c.truth({let left=B(!c.truth(c.call(c.load("m_hyperx_universal",super::m_hyperx_universal::init,"hyperxUniversalIsReply")?,U,&[v_reportId_184.get(),v_data_185.get(),c.get(c.load("m_hyperx_universal",super::m_hyperx_universal::init,"HYPERX_UNIVERSAL_CMD")?,S("KEY_PAGES_READ"))?])?));if !c.truth(left){B(c.cmp(c.get(v_data_185.get(),S("length"))?,D(2.0))<0.0)}else{left}}){{

return Ok(Null);
}}
return Ok(c.get(v_data_185.get(),D(1.0))?);
}
Ok(U)
}
// hyperxUniversalDecodeKeyPage @ 730
fn v_hyperxUniversalDecodeKeyPage_186(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_reportId_187=Cell::new(U);
let v_data_188=Cell::new(U);
store(&v_reportId_187,arg(args,0));
store(&v_data_188,arg(args,1));
{
let v_entries_189=Cell::new(U);
if c.truth({let left=B(!c.truth(c.call(c.load("m_hyperx_universal",super::m_hyperx_universal::init,"hyperxUniversalIsReply")?,U,&[v_reportId_187.get(),v_data_188.get(),c.get(c.load("m_hyperx_universal",super::m_hyperx_universal::init,"HYPERX_UNIVERSAL_CMD")?,S("KEY_PAGE_READ"))?])?));if !c.truth(left){B(c.cmp(c.get(v_data_188.get(),S("length"))?,D(3.0))<0.0)}else{left}}){{

return Ok(Null);
}}
store(&v_entries_189,c.list(&[]));
{let v_i_191=Cell::new(U);store(&v_i_191,D(0.0));'v_loop_190: while c.truth(B(c.cmp(v_i_191.get(),c.load("m_hyperx_universal",super::m_hyperx_universal::init,"HYPERX_UNIVERSAL_KEY_ENTRIES_PER_PAGE")?)<0.0)){c.step()?;'v_loop_190_next: {{
let v_offset_192=Cell::new(U);
let v_type_193=Cell::new(U);
store(&v_offset_192,c.add(D(3.0),D(c.num(v_i_191.get())*c.num(D(4.0)))));
if c.truth(B(c.cmp(c.add(v_offset_192.get(),D(4.0)),c.get(v_data_188.get(),S("length"))?)>0.0)){break 'v_loop_190;}
store(&v_type_193,c.get(v_data_188.get(),v_offset_192.get())?);
if c.truth(B(c.eq(v_type_193.get(),D(0.0)))){break 'v_loop_190;}
let _=c.method(v_entries_189.get(),S("push"),&[c.obj(&[(S("type"),v_type_193.get()),
(S("buttonCode"),c.get(v_data_188.get(),c.add(v_offset_192.get(),D(1.0)))?),
(S("a"),c.get(v_data_188.get(),c.add(v_offset_192.get(),D(2.0)))?),
(S("b"),c.get(v_data_188.get(),c.add(v_offset_192.get(),D(3.0)))?)])])?;
}}let _={let old=v_i_191.get();let new=c.add(old,D(1.0));store(&v_i_191,new);new};}}
return Ok(v_entries_189.get());
}
Ok(U)
}
// hyperxUniversalKeyEntryToLabel @ 751
fn v_hyperxUniversalKeyEntryToLabel_194(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_entry_195=Cell::new(U);
store(&v_entry_195,arg(args,0));
{

{'v_loop_196: for elem in c.items(c.load("m_hyperx_universal",super::m_hyperx_universal::init,"KEY_ACTION_SPECS")?)?{c.step()?;let v_spec_197=Cell::new(U);store(&v_spec_197,elem);'v_loop_196_next: {{

if c.truth({let left={let left=B(c.eq(c.get(v_spec_197.get(),S("type"))?,c.get(v_entry_195.get(),S("type"))?));if c.truth(left){B(c.eq(c.get(v_spec_197.get(),S("a"))?,c.get(v_entry_195.get(),S("a"))?))}else{left}};if c.truth(left){B(c.eq(c.get(v_spec_197.get(),S("b"))?,c.get(v_entry_195.get(),S("b"))?))}else{left}}){{

return Ok(c.get(v_spec_197.get(),S("label"))?);
}}
}}}}
return Ok(Null);
}
Ok(U)
}
// hyperxUniversalLabelToKeyEntry @ 759
fn v_hyperxUniversalLabelToKeyEntry_198(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_button_199=Cell::new(U);
let v_label_200=Cell::new(U);
store(&v_button_199,arg(args,0));
store(&v_label_200,arg(args,1));
{
let v_spec_201=Cell::new(U);
store(&v_spec_201,c.method(c.load("m_hyperx_universal",super::m_hyperx_universal::init,"SPEC_BY_LABEL")?,S("get"),&[v_label_200.get()])?);
if c.truth(B(!c.truth(v_spec_201.get()))){return Ok(Null);}
return Ok(c.obj(&[(S("type"),c.get(v_spec_201.get(),S("type"))?),
(S("buttonCode"),c.get(c.load("m_hyperx_universal",super::m_hyperx_universal::init,"HYPERX_UNIVERSAL_BUTTON_CODES")?,v_button_199.get())?),
(S("a"),c.get(v_spec_201.get(),S("a"))?),
(S("b"),c.get(v_spec_201.get(),S("b"))?)]));
}
Ok(U)
}
// hyperxUniversalDecodeButtonMappings @ 770
fn v_hyperxUniversalDecodeButtonMappings_202(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_entries_203=Cell::new(U);
store(&v_entries_203,arg(args,0));
{
let v_mappings_204=Cell::new(U);
let v_fixedButtons_205=Cell::new(U);
let v_unknownEntries_206=Cell::new(U);
store(&v_mappings_204,{let v_obj_207=c.obj(&[]);c.copy(v_obj_207,c.load("m_hyperx_universal",super::m_hyperx_universal::init,"HYPERX_UNIVERSAL_DEFAULT_BUTTON_MAPPINGS")?)?;v_obj_207});
store(&v_fixedButtons_205,c.list(&[]));
store(&v_unknownEntries_206,c.list(&[]));
{'v_loop_208: for elem in c.items(v_entries_203.get())?{c.step()?;let v_entry_209=Cell::new(U);store(&v_entry_209,elem);'v_loop_208_next: {{
let v_buttonName_210=Cell::new(U);
let v_label_211=Cell::new(U);
store(&v_buttonName_210,c.method(c.load("m_hyperx_universal",super::m_hyperx_universal::init,"CODE_TO_BUTTON")?,S("get"),&[c.get(v_entry_209.get(),S("buttonCode"))?])?);
if c.truth(B(!c.truth(v_buttonName_210.get()))){{

let _=c.method(v_unknownEntries_206.get(),S("push"),&[v_entry_209.get()])?;
break 'v_loop_208_next;
}}
store(&v_label_211,c.call(c.load("m_hyperx_universal",super::m_hyperx_universal::init,"hyperxUniversalKeyEntryToLabel")?,U,&[v_entry_209.get()])?);
if c.truth(v_label_211.get()){{

let _={let obj=v_mappings_204.get();let key=v_buttonName_210.get();c.set(obj,key,v_label_211.get())?};
}}else{{

let _=c.method(v_unknownEntries_206.get(),S("push"),&[v_entry_209.get()])?;
if c.truth(B(!c.truth(c.method(v_fixedButtons_205.get(),S("includes"),&[v_buttonName_210.get()])?))){let _=c.method(v_fixedButtons_205.get(),S("push"),&[v_buttonName_210.get()])?;}
}}
}}}}
return Ok(c.obj(&[(S("mappings"),v_mappings_204.get()),
(S("fixedButtons"),v_fixedButtons_205.get()),
(S("unknownEntries"),v_unknownEntries_206.get())]));
}
Ok(U)
}
// hyperxUniversalEncodeKeyReset @ 792
fn v_hyperxUniversalEncodeKeyReset_212(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_slot_213=Cell::new(U);
let v_resetMcu_214=Cell::new(U);
let v_v_215=arg(args,0);store(&v_slot_213,if v_v_215.undef(){c.load("m_hyperx_universal",super::m_hyperx_universal::init,"HYPERX_UNIVERSAL_ONBOARD_SLOT")?}else{v_v_215});
let v_v_216=arg(args,1);store(&v_resetMcu_214,if v_v_216.undef(){B(!c.eq(v_slot_213.get(),c.load("m_hyperx_universal",super::m_hyperx_universal::init,"HYPERX_UNIVERSAL_LIVE_SLOT")?))}else{v_v_216});
{

return Ok(c.call(c.load("m_hyperx_universal",super::m_hyperx_universal::init,"hyperxUniversalEncodeCommand")?,U,&[c.get(c.load("m_hyperx_universal",super::m_hyperx_universal::init,"HYPERX_UNIVERSAL_CMD")?,S("KEY_RESET"))?,c.list(&[D((c.int(v_slot_213.get())&c.int(D(255.0)))as f64),D((c.int(D((c.int(v_slot_213.get())>>(c.int(D(8.0))&31))as f64))&c.int(D(255.0)))as f64),{if c.truth(v_resetMcu_214.get()){D(1.0)}else{D(0.0)}}])])?);
}
Ok(U)
}
// hyperxUniversalEncodeKeyAssignments @ 803
fn v_hyperxUniversalEncodeKeyAssignments_217(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_entries_218=Cell::new(U);
let v_slot_219=Cell::new(U);
let v_layer_220=Cell::new(U);
store(&v_entries_218,arg(args,0));
let v_v_221=arg(args,1);store(&v_slot_219,if v_v_221.undef(){c.load("m_hyperx_universal",super::m_hyperx_universal::init,"HYPERX_UNIVERSAL_ONBOARD_SLOT")?}else{v_v_221});
let v_v_222=arg(args,2);store(&v_layer_220,if v_v_222.undef(){c.load("m_hyperx_universal",super::m_hyperx_universal::init,"HYPERX_UNIVERSAL_BASE_LAYER")?}else{v_v_222});
{
let v_totalPages_223=Cell::new(U);
let v_packets_224=Cell::new(U);
if c.truth(B(c.eq(c.get(v_entries_218.get(),S("length"))?,D(0.0)))){return Ok(c.list(&[]));}
store(&v_totalPages_223,c.method(c.global("Math"),S("ceil"),&[D(c.num(c.get(v_entries_218.get(),S("length"))?)/c.num(c.load("m_hyperx_universal",super::m_hyperx_universal::init,"HYPERX_UNIVERSAL_KEY_ENTRIES_PER_PAGE")?))])?);
store(&v_packets_224,c.list(&[c.call(c.load("m_hyperx_universal",super::m_hyperx_universal::init,"hyperxUniversalEncodeCommand")?,U,&[c.get(c.load("m_hyperx_universal",super::m_hyperx_universal::init,"HYPERX_UNIVERSAL_CMD")?,S("KEY_HEADER"))?,c.list(&[D((c.int(v_slot_219.get())&c.int(D(255.0)))as f64),D((c.int(D((c.int(v_slot_219.get())>>(c.int(D(8.0))&31))as f64))&c.int(D(255.0)))as f64),D((c.int(v_totalPages_223.get())&c.int(D(255.0)))as f64),D((c.int(v_layer_220.get())&c.int(D(255.0)))as f64),D((c.int(c.get(v_entries_218.get(),S("length"))?)&c.int(D(255.0)))as f64)])])?]));
{let v_page_226=Cell::new(U);store(&v_page_226,D(0.0));'v_loop_225: while c.truth(B(c.cmp(v_page_226.get(),v_totalPages_223.get())<0.0)){c.step()?;'v_loop_225_next: {{
let v_slice_227=Cell::new(U);
let v_payload_228=Cell::new(U);
store(&v_slice_227,c.method(v_entries_218.get(),S("slice"),&[D(c.num(v_page_226.get())*c.num(c.load("m_hyperx_universal",super::m_hyperx_universal::init,"HYPERX_UNIVERSAL_KEY_ENTRIES_PER_PAGE")?)),D(c.num(c.add(v_page_226.get(),D(1.0)))*c.num(c.load("m_hyperx_universal",super::m_hyperx_universal::init,"HYPERX_UNIVERSAL_KEY_ENTRIES_PER_PAGE")?))])?);
store(&v_payload_228,c.new_(c.global("Uint8Array"),&[c.add(D(2.0),D(c.num(c.get(v_slice_227.get(),S("length"))?)*c.num(D(4.0))))])?);
let _={let obj=v_payload_228.get();let key=D(0.0);c.set(obj,key,D((c.int(v_page_226.get())&c.int(D(255.0)))as f64))?};
let _={let obj=v_payload_228.get();let key=D(1.0);c.set(obj,key,D(0.0))?};
{let v_i_230=Cell::new(U);store(&v_i_230,D(0.0));'v_loop_229: while c.truth(B(c.cmp(v_i_230.get(),c.get(v_slice_227.get(),S("length"))?)<0.0)){c.step()?;'v_loop_229_next: {{
let v_entry_231=Cell::new(U);
let v_offset_232=Cell::new(U);
store(&v_entry_231,c.get(v_slice_227.get(),v_i_230.get())?);
store(&v_offset_232,c.add(D(2.0),D(c.num(v_i_230.get())*c.num(D(4.0)))));
let _={let obj=v_payload_228.get();let key=v_offset_232.get();c.set(obj,key,D((c.int(c.get(v_entry_231.get(),S("type"))?)&c.int(D(255.0)))as f64))?};
let _={let obj=v_payload_228.get();let key=c.add(v_offset_232.get(),D(1.0));c.set(obj,key,D((c.int(c.get(v_entry_231.get(),S("buttonCode"))?)&c.int(D(255.0)))as f64))?};
let _={let obj=v_payload_228.get();let key=c.add(v_offset_232.get(),D(2.0));c.set(obj,key,D((c.int(c.get(v_entry_231.get(),S("a"))?)&c.int(D(255.0)))as f64))?};
let _={let obj=v_payload_228.get();let key=c.add(v_offset_232.get(),D(3.0));c.set(obj,key,D((c.int(c.get(v_entry_231.get(),S("b"))?)&c.int(D(255.0)))as f64))?};
}}let _={let old=v_i_230.get();let new=c.add(old,D(1.0));store(&v_i_230,new);new};}}
let _=c.method(v_packets_224.get(),S("push"),&[c.call(c.load("m_hyperx_universal",super::m_hyperx_universal::init,"hyperxUniversalEncodeCommand")?,U,&[c.get(c.load("m_hyperx_universal",super::m_hyperx_universal::init,"HYPERX_UNIVERSAL_CMD")?,S("KEY_PAGE"))?,v_payload_228.get()])?])?;
}}let _={let old=v_page_226.get();let new=c.add(old,D(1.0));store(&v_page_226,new);new};}}
return Ok(v_packets_224.get());
}
Ok(U)
}
// callback @ 298
fn v_callback_233(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_hz_234=Cell::new(U);
let v_code_235=Cell::new(U);
let v_v_236=arg(args,0);store(&v_hz_234,c.get(v_v_236,D(0.0))?);store(&v_code_235,c.get(v_v_236,D(1.0))?);
Ok(c.list(&[v_code_235.get(),v_hz_234.get()]))
}
// callback @ 672
fn v_callback_238(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_name_239=Cell::new(U);
store(&v_name_239,arg(args,0));
Ok(c.list(&[c.get(c.load("m_hyperx_universal",super::m_hyperx_universal::init,"HYPERX_UNIVERSAL_BUTTON_CODES")?,v_name_239.get())?,v_name_239.get()]))
}
// callback @ 706
fn v_callback_240(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_spec_241=Cell::new(U);
store(&v_spec_241,arg(args,0));
Ok(c.get(v_spec_241.get(),S("label"))?)
}
// callback @ 707
fn v_callback_242(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_spec_243=Cell::new(U);
store(&v_spec_243,arg(args,0));
Ok(c.list(&[c.get(v_spec_243.get(),S("label"))?,v_spec_243.get()]))
}
