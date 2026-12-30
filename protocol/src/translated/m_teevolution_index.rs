// Native Rust port of @openmouse/protocol 0.92.0. AGPL-3.0-or-later. See tools/translate.mjs.
// teevolution/index.js
use crate::*;
pub(super) fn init(c:&Ctx)->R{
let this=U;
c.define("m_teevolution_index","teevolutionProfileForCid",c.func(v_teevolutionProfileForCid_1,false,None,&[]));
c.define("m_teevolution_index","teevolutionKeyFunctionAddress",c.func(v_teevolutionKeyFunctionAddress_3,false,None,&[]));
c.define("m_teevolution_index","teevolutionEncodeKeyFunction",c.func(v_teevolutionEncodeKeyFunction_7,false,None,&[]));
c.define("m_teevolution_index","teevolutionDecodeKeyFunction",c.func(v_teevolutionDecodeKeyFunction_12,false,None,&[]));
c.define("m_teevolution_index","teevolutionFindButtonAction",c.func(v_teevolutionFindButtonAction_17,false,None,&[]));
c.define("m_teevolution_index","teevolutionFindButton",c.func(v_teevolutionFindButton_21,false,None,&[]));
c.define("m_teevolution_index","teevolutionKeyFunctionLabel",c.func(v_teevolutionKeyFunctionLabel_25,false,None,&[]));
c.define("m_teevolution_index","teevolutionIsLeftClick",c.func(v_teevolutionIsLeftClick_33,false,None,&[]));
c.define("m_teevolution_index","teevolutionKeyTableHasLeftClick",c.func(v_teevolutionKeyTableHasLeftClick_36,false,None,&[]));
c.define("m_teevolution_index","teevolutionDecodeButtonMappings",c.func(v_teevolutionDecodeButtonMappings_46,false,None,&[]));
c.define("m_teevolution_index","teevolutionReadKeyTable",c.func(v_teevolutionReadKeyTable_58,true,None,&[]));
c.define("m_teevolution_index","teevolutionRemapButton",c.func(v_teevolutionRemapButton_66,true,None,&[]));
c.define("m_teevolution_index","assertByte",c.func(v_assertByte_88,false,None,&[]));
c.define("m_teevolution_index","teevolutionPacketChecksum",c.func(v_teevolutionPacketChecksum_91,false,None,&[]));
c.define("m_teevolution_index","teevolutionPacketChecksumIsValid",c.func(v_teevolutionPacketChecksumIsValid_97,false,None,&[]));
c.define("m_teevolution_index","teevolutionDataChecksum",c.func(v_teevolutionDataChecksum_99,false,None,&[]));
c.define("m_teevolution_index","finalize",c.func(v_finalize_104,false,None,&[]));
c.define("m_teevolution_index","teevolutionBuildSimplePayload",c.func(v_teevolutionBuildSimplePayload_106,false,None,&[]));
c.define("m_teevolution_index","teevolutionBuildReadPayload",c.func(v_teevolutionBuildReadPayload_109,false,None,&[]));
c.define("m_teevolution_index","teevolutionBuildWritePayload",c.func(v_teevolutionBuildWritePayload_113,false,None,&[]));
c.define("m_teevolution_index","teevolutionBuildWriteScalarPayload",c.func(v_teevolutionBuildWriteScalarPayload_119,false,None,&[]));
c.define("m_teevolution_index","teevolutionBuildOnlinePayload",c.func(v_teevolutionBuildOnlinePayload_122,false,None,&[]));
c.define("m_teevolution_index","teevolutionBuildSetCurrentProfile",c.func(v_teevolutionBuildSetCurrentProfile_125,false,None,&[]));
c.define("m_teevolution_index","teevolutionDecodeCurrentProfile",c.func(v_teevolutionDecodeCurrentProfile_128,false,None,&[]));
c.define("m_teevolution_index","teevolutionParseReadResponse",c.func(v_teevolutionParseReadResponse_131,false,None,&[]));
c.define("m_teevolution_index","teevolutionParseBattery",c.func(v_teevolutionParseBattery_135,false,None,&[]));
c.define("m_teevolution_index","teevolutionEncodePollingRate",c.func(v_teevolutionEncodePollingRate_138,false,None,&[]));
c.define("m_teevolution_index","teevolutionDecodePollingRate",c.func(v_teevolutionDecodePollingRate_141,false,None,&[]));
c.define("m_teevolution_index","teevolutionEncodeDpi",c.func(v_teevolutionEncodeDpi_143,false,None,&[]));
c.define("m_teevolution_index","teevolutionDecodeDpi",c.func(v_teevolutionDecodeDpi_151,false,None,&[]));
c.define("m_teevolution_index","teevolutionDecodeLiftOff",c.func(v_teevolutionDecodeLiftOff_157,false,None,&[]));
c.define("m_teevolution_index","teevolutionEncodeLiftOff",c.func(v_teevolutionEncodeLiftOff_159,false,None,&[]));
c.define("m_teevolution_index","teevolutionDecodeFirmwareVersion",c.func(v_teevolutionDecodeFirmwareVersion_161,false,None,&[]));
c.define("m_teevolution_index","teevolutionDpiOptions",c.func(v_teevolutionDpiOptions_164,false,None,&[]));
c.define("m_teevolution_index","teevolutionEncodeDpiLightBrightness",c.func(v_teevolutionEncodeDpiLightBrightness_171,false,None,&[]));
c.define("m_teevolution_index","teevolutionDecodeDpiLightBrightness",c.func(v_teevolutionDecodeDpiLightBrightness_173,false,None,&[]));
c.define("m_teevolution_index","teevolutionDecodeDpiLightMode",c.func(v_teevolutionDecodeDpiLightMode_176,false,None,&[]));
c.define("m_teevolution_index","teevolutionEncodeSensorMode",c.func(v_teevolutionEncodeSensorMode_179,false,None,&[]));
c.define("m_teevolution_index","teevolutionDecodeSensorModeStored",c.func(v_teevolutionDecodeSensorModeStored_181,false,None,&[]));
c.define("m_teevolution_index","teevolutionSensorModeUi",c.func(v_teevolutionSensorModeUi_183,false,None,&[]));
c.define("m_teevolution_index","teevolutionLcdChecksum",c.func(v_teevolutionLcdChecksum_186,false,None,&[]));
c.define("m_teevolution_index","teevolutionBuildLcdTimePacket",c.func(v_teevolutionBuildLcdTimePacket_191,false,None,&[]));
c.define("m_teevolution_index","TEEVOLUTION_REPORT_ID",D(8.0));
c.define("m_teevolution_index","TEEVOLUTION_PACKET_LENGTH",D(16.0));
c.define("m_teevolution_index","TEEVOLUTION_LCD_REPORT_ID",D(10.0));
c.define("m_teevolution_index","TEEVOLUTION_LCD_PACKET_LENGTH",D(40.0));
c.define("m_teevolution_index","TEEVOLUTION_LCD_USAGE_PAGE",D(65288.0));
c.define("m_teevolution_index","TEEVOLUTION_LCD_USAGE",D(2.0));
c.define("m_teevolution_index","TEEVOLUTION_LCD_SET_TIME",D(16.0));
c.define("m_teevolution_index","TEEVOLUTION_MAX_CHUNK",D(10.0));
c.define("m_teevolution_index","TEEVOLUTION_DPI_MAX",D(42000.0));
c.define("m_teevolution_index","TEEVOLUTION_PRODUCT_IDS",c.new_(c.global("Set"),&[c.list(&[D(62752.0),D(62755.0),D(62907.0),D(62754.0)])])?);
c.define("m_teevolution_index","TEEVOLUTION_POLLING_RATES",c.list(&[D(125.0),D(250.0),D(500.0),D(1000.0),D(2000.0),D(4000.0),D(8000.0)]));
c.define("m_teevolution_index","TEEVOLUTION_SLEEP_OPTIONS",c.list(&[D(1.0),D(3.0),D(6.0),D(12.0),D(30.0),D(60.0),D(180.0)]));
c.define("m_teevolution_index","TEEVOLUTION_PERFORMANCE_TIME_OPTIONS",c.list(&[D(1.0),D(3.0),D(6.0),D(12.0),D(30.0),D(60.0),D(90.0)]));
c.define("m_teevolution_index","TEEVOLUTION_PERFORMANCE_TIME_LABELS",c.list(&[c.list(&[D(1.0),S("10 seconds")]),c.list(&[D(3.0),S("30 seconds")]),c.list(&[D(6.0),S("1 minute")]),c.list(&[D(12.0),S("2 minutes")]),c.list(&[D(30.0),S("5 minutes")]),c.list(&[D(60.0),S("10 minutes")]),c.list(&[D(90.0),S("15 minutes")])]));
c.define("m_teevolution_index","TEEVOLUTION_DPI_LIGHT_MODES",c.list(&[D(0.0),D(1.0),D(2.0)]));
c.define("m_teevolution_index","TEEVOLUTION_DEVICE_PROFILES",c.new_(c.global("Map"),&[c.list(&[c.list(&[D(14.0),c.obj(&[(S("cid"),D(14.0)),
(S("name"),S("Terra Pro")),
(S("protocol"),S("compX-terra-v1")),
(S("dpiStageCount"),D(4.0)),
(S("dpi"),c.obj(&[(S("min"),D(50.0)),
(S("standardMax"),D(30000.0)),
(S("max"),c.load("m_teevolution_index",super::m_teevolution_index::init,"TEEVOLUTION_DPI_MAX")?),
(S("standardStep"),D(50.0)),
(S("highStep"),D(100.0))])),
(S("pollingRates"),c.load("m_teevolution_index",super::m_teevolution_index::init,"TEEVOLUTION_POLLING_RATES")?),
(S("liftOffDistances"),c.list(&[S("Low"),S("Medium"),S("High")])),
(S("debounce"),c.obj(&[(S("min"),D(0.0)),
(S("max"),D(20.0))])),
(S("sleepOptions"),c.load("m_teevolution_index",super::m_teevolution_index::init,"TEEVOLUTION_SLEEP_OPTIONS")?),
(S("performanceTimeOptions"),c.load("m_teevolution_index",super::m_teevolution_index::init,"TEEVOLUTION_PERFORMANCE_TIME_OPTIONS")?),
(S("sensorModes"),c.list(&[S("Eco"),S("High")])),
(S("dpiLighting"),c.obj(&[(S("modes"),c.load("m_teevolution_index",super::m_teevolution_index::init,"TEEVOLUTION_DPI_LIGHT_MODES")?),
(S("brightness"),c.obj(&[(S("min"),D(1.0)),
(S("max"),D(10.0))])),
(S("speed"),c.obj(&[(S("min"),D(1.0)),
(S("max"),D(5.0))]))]))])])])])?);
c.define("m_teevolution_index","TEEVOLUTION_COMMAND",c.obj(&[(S("encryptionData"),D(1.0)),
(S("deviceOnline"),D(3.0)),
(S("batteryLevel"),D(4.0)),
(S("writeFlashData"),D(7.0)),
(S("readFlashData"),D(8.0)),
(S("getCurrentConfig"),D(14.0)),
(S("setCurrentConfig"),D(15.0)),
(S("readVersionId"),D(18.0)),
(S("getDongleVersion"),D(29.0)),
(S("getRssi"),D(43.0))]));
c.define("m_teevolution_index","TEEVOLUTION_FLASH",c.literal("{\"reportRate\":0,\"maxDpiStage\":2,\"currentDpi\":4,\"liftOffDistance\":10,\"dpiValues\":12,\"dpiLightMode\":76,\"dpiLightBrightness\":78,\"dpiLightSpeed\":80,\"dpiLightState\":82,\"keyFunction\":96,\"debounceTime\":169,\"motionSync\":171,\"sleepTime\":173,\"angleSnapping\":175,\"rippleControl\":177,\"performanceState\":181,\"performanceTime\":183,\"sensorMode\":185}")?);
c.define("m_teevolution_index","TEEVOLUTION_KEY_CLASS",c.obj(&[(S("disable"),D(0.0)),
(S("mouse"),D(1.0)),
(S("dpi"),D(2.0)),
(S("tilt"),D(3.0))]));
c.define("m_teevolution_index","TEEVOLUTION_BUTTONS",c.list(&[c.obj(&[(S("name"),S("Left")),
(S("index"),D(0.0))]),c.obj(&[(S("name"),S("Right")),
(S("index"),D(1.0))]),c.obj(&[(S("name"),S("Middle")),
(S("index"),D(2.0))]),c.obj(&[(S("name"),S("Back")),
(S("index"),D(3.0))]),c.obj(&[(S("name"),S("Forward")),
(S("index"),D(4.0))]),c.obj(&[(S("name"),S("DPI")),
(S("index"),D(5.0))])]));
c.define("m_teevolution_index","TEEVOLUTION_BUTTON_ACTIONS",c.list(&[c.obj(&[(S("label"),S("Left Click")),
(S("cls"),c.get(c.load("m_teevolution_index",super::m_teevolution_index::init,"TEEVOLUTION_KEY_CLASS")?,S("mouse"))?),
(S("param"),D(256.0))]),c.obj(&[(S("label"),S("Right Click")),
(S("cls"),c.get(c.load("m_teevolution_index",super::m_teevolution_index::init,"TEEVOLUTION_KEY_CLASS")?,S("mouse"))?),
(S("param"),D(512.0))]),c.obj(&[(S("label"),S("Middle Click")),
(S("cls"),c.get(c.load("m_teevolution_index",super::m_teevolution_index::init,"TEEVOLUTION_KEY_CLASS")?,S("mouse"))?),
(S("param"),D(1024.0))]),c.obj(&[(S("label"),S("Backward")),
(S("cls"),c.get(c.load("m_teevolution_index",super::m_teevolution_index::init,"TEEVOLUTION_KEY_CLASS")?,S("mouse"))?),
(S("param"),D(2048.0))]),c.obj(&[(S("label"),S("Forward")),
(S("cls"),c.get(c.load("m_teevolution_index",super::m_teevolution_index::init,"TEEVOLUTION_KEY_CLASS")?,S("mouse"))?),
(S("param"),D(4096.0))]),c.obj(&[(S("label"),S("DPI Loop")),
(S("cls"),c.get(c.load("m_teevolution_index",super::m_teevolution_index::init,"TEEVOLUTION_KEY_CLASS")?,S("dpi"))?),
(S("param"),D(256.0))]),c.obj(&[(S("label"),S("DPI+")),
(S("cls"),c.get(c.load("m_teevolution_index",super::m_teevolution_index::init,"TEEVOLUTION_KEY_CLASS")?,S("dpi"))?),
(S("param"),D(512.0))]),c.obj(&[(S("label"),S("DPI-")),
(S("cls"),c.get(c.load("m_teevolution_index",super::m_teevolution_index::init,"TEEVOLUTION_KEY_CLASS")?,S("dpi"))?),
(S("param"),D(768.0))]),c.obj(&[(S("label"),S("Scroll Left")),
(S("cls"),c.get(c.load("m_teevolution_index",super::m_teevolution_index::init,"TEEVOLUTION_KEY_CLASS")?,S("tilt"))?),
(S("param"),D(256.0))]),c.obj(&[(S("label"),S("Scroll Right")),
(S("cls"),c.get(c.load("m_teevolution_index",super::m_teevolution_index::init,"TEEVOLUTION_KEY_CLASS")?,S("tilt"))?),
(S("param"),D(512.0))]),c.obj(&[(S("label"),S("Disable")),
(S("cls"),c.get(c.load("m_teevolution_index",super::m_teevolution_index::init,"TEEVOLUTION_KEY_CLASS")?,S("disable"))?),
(S("param"),D(0.0))])]));
c.define("m_teevolution_index","TEEVOLUTION_BUTTON_OPTIONS",c.method(c.load("m_teevolution_index",super::m_teevolution_index::init,"TEEVOLUTION_BUTTON_ACTIONS")?,S("map"),&[c.func(v_callback_194,false,Some(this),&[])])?);
c.define("m_teevolution_index","TEEVOLUTION_SHARED_BUTTON_OPTIONS",c.method(c.method(c.load("m_teevolution_index",super::m_teevolution_index::init,"TEEVOLUTION_BUTTON_ACTIONS")?,S("filter"),&[c.func(v_callback_198,false,Some(this),&[])])?,S("map"),&[c.func(v_callback_196,false,Some(this),&[])])?);
c.define("m_teevolution_index","TEEVOLUTION_KEY_RECORD_LENGTH",D(4.0));
c.define("m_teevolution_index","TEEVOLUTION_KEY_TABLE_LENGTH",D(c.num(c.get(c.load("m_teevolution_index",super::m_teevolution_index::init,"TEEVOLUTION_BUTTONS")?,S("length"))?)*c.num(c.load("m_teevolution_index",super::m_teevolution_index::init,"TEEVOLUTION_KEY_RECORD_LENGTH")?)));
c.define("m_teevolution_index","TEEVOLUTION_PROFILE_COUNT",D(4.0));
c.define("m_teevolution_index","TEEVOLUTION_TYPE_MAX_POLL",c.obj(&[(S("0"),D(1000.0)),
(S("1"),D(4000.0)),
(S("2"),D(1000.0)),
(S("3"),D(8000.0)),
(S("4"),D(2000.0)),
(S("5"),D(8000.0))]));
Ok(U)
}
// teevolutionProfileForCid @ 47
fn v_teevolutionProfileForCid_1(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_cid_2=Cell::new(U);
store(&v_cid_2,arg(args,0));
{

return Ok({let left=c.method(c.load("m_teevolution_index",super::m_teevolution_index::init,"TEEVOLUTION_DEVICE_PROFILES")?,S("get"),&[v_cid_2.get()])?;if left.nil(){Null}else{left}});
}
Ok(U)
}
// teevolutionKeyFunctionAddress @ 129
fn v_teevolutionKeyFunctionAddress_3(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_index_4=Cell::new(U);
let v_buttons_5=Cell::new(U);
store(&v_index_4,arg(args,0));
let v_v_6=arg(args,1);store(&v_buttons_5,if v_v_6.undef(){c.get(c.load("m_teevolution_index",super::m_teevolution_index::init,"TEEVOLUTION_BUTTONS")?,S("length"))?}else{v_v_6});
{

if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_index_4.get()])?));if !c.truth(left){B(c.cmp(v_index_4.get(),D(0.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_index_4.get(),v_buttons_5.get())>=0.0)}else{left}}){{

return Err(c.new_(c.global("Error"),&[S("Teevolution button index is out of range.")])?);
}}
return Ok(c.add(c.get(c.load("m_teevolution_index",super::m_teevolution_index::init,"TEEVOLUTION_FLASH")?,S("keyFunction"))?,D(c.num(v_index_4.get())*c.num(c.load("m_teevolution_index",super::m_teevolution_index::init,"TEEVOLUTION_KEY_RECORD_LENGTH")?))));
}
Ok(U)
}
// teevolutionEncodeKeyFunction @ 135
fn v_teevolutionEncodeKeyFunction_7(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_cls_8=Cell::new(U);
let v_param_9=Cell::new(U);
store(&v_cls_8,arg(args,0));
store(&v_param_9,arg(args,1));
{
let v_bytes_10=Cell::new(U);
if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_cls_8.get()])?));if !c.truth(left){B(c.cmp(v_cls_8.get(),D(0.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_cls_8.get(),D(255.0))>0.0)}else{left}}){{

return Err(c.new_(c.global("Error"),&[S("Teevolution key class must be one byte.")])?);
}}
if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_param_9.get()])?));if !c.truth(left){B(c.cmp(v_param_9.get(),D(0.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_param_9.get(),D(65535.0))>0.0)}else{left}}){{

return Err(c.new_(c.global("Error"),&[S("Teevolution key parameter must be a 16-bit value.")])?);
}}
store(&v_bytes_10,c.list(&[v_cls_8.get(),D((c.int(D((c.int(v_param_9.get())>>(c.int(D(8.0))&31))as f64))&c.int(D(255.0)))as f64),D((c.int(v_param_9.get())&c.int(D(255.0)))as f64)]));
return Ok(c.new_(c.global("Uint8Array"),&[c.list(&{let mut v_v_11=Vec::new();v_v_11.extend(c.items(v_bytes_10.get())?);v_v_11.push(c.call(c.load("m_teevolution_index",super::m_teevolution_index::init,"teevolutionDataChecksum")?,U,&[v_bytes_10.get()])?);v_v_11})])?);
}
Ok(U)
}
// teevolutionDecodeKeyFunction @ 145
fn v_teevolutionDecodeKeyFunction_12(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_data_13=Cell::new(U);
store(&v_data_13,arg(args,0));
{
let v_cls_14=Cell::new(U);
let v_param_15=Cell::new(U);
let v_checksumValid_16=Cell::new(U);
store(&v_cls_14,{let left=c.get(v_data_13.get(),D(0.0))?;if left.nil(){D(0.0)}else{left}});
store(&v_param_15,D((c.int(D((c.int({let left=c.get(v_data_13.get(),D(1.0))?;if left.nil(){D(0.0)}else{left}})<<(c.int(D(8.0))&31))as f64))|c.int({let left=c.get(v_data_13.get(),D(2.0))?;if left.nil(){D(0.0)}else{left}}))as f64));
store(&v_checksumValid_16,{let left=B(c.cmp(c.get(v_data_13.get(),S("length"))?,D(4.0))>=0.0);if c.truth(left){B(c.eq({let left=c.get(v_data_13.get(),D(3.0))?;if left.nil(){D(0.0)}else{left}},c.call(c.load("m_teevolution_index",super::m_teevolution_index::init,"teevolutionDataChecksum")?,U,&[c.list(&[v_cls_14.get(),D((c.int(D((c.int(v_param_15.get())>>(c.int(D(8.0))&31))as f64))&c.int(D(255.0)))as f64),D((c.int(v_param_15.get())&c.int(D(255.0)))as f64)])])?))}else{left}});
return Ok(c.obj(&[(S("cls"),v_cls_14.get()),
(S("param"),v_param_15.get()),
(S("checksumValid"),v_checksumValid_16.get())]));
}
Ok(U)
}
// callback @ 153
fn v_callback_19(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_label_18=caps[0];
let v_action_20=Cell::new(U);
store(&v_action_20,arg(args,0));
Ok(B(c.eq(c.get(v_action_20.get(),S("label"))?,c.val(v_label_18))))
}
// teevolutionFindButtonAction @ 152
fn v_teevolutionFindButtonAction_17(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_label_18=c.slot(U);
c.assign(v_label_18,arg(args,0));
{

return Ok({let left=c.method(c.load("m_teevolution_index",super::m_teevolution_index::init,"TEEVOLUTION_BUTTON_ACTIONS")?,S("find"),&[c.func(v_callback_19,false,Some(this),&[v_label_18])])?;if left.nil(){Null}else{left}});
}
Ok(U)
}
// callback @ 156
fn v_callback_23(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_name_22=caps[0];
let v_button_24=Cell::new(U);
store(&v_button_24,arg(args,0));
Ok(B(c.eq(c.get(v_button_24.get(),S("name"))?,c.val(v_name_22))))
}
// teevolutionFindButton @ 155
fn v_teevolutionFindButton_21(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_name_22=c.slot(U);
c.assign(v_name_22,arg(args,0));
{

return Ok({let left=c.method(c.load("m_teevolution_index",super::m_teevolution_index::init,"TEEVOLUTION_BUTTONS")?,S("find"),&[c.func(v_callback_23,false,Some(this),&[v_name_22])])?;if left.nil(){Null}else{left}});
}
Ok(U)
}
// callback @ 160
fn v_callback_31(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_cls_27=caps[0];
let v_param_28=caps[1];
let v_action_32=Cell::new(U);
store(&v_action_32,arg(args,0));
Ok({let left=B(c.eq(c.get(v_action_32.get(),S("cls"))?,c.val(v_cls_27)));if c.truth(left){B(c.eq(c.get(v_action_32.get(),S("param"))?,c.val(v_param_28)))}else{left}})
}
// teevolutionKeyFunctionLabel @ 158
fn v_teevolutionKeyFunctionLabel_25(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_data_26=Cell::new(U);
store(&v_data_26,arg(args,0));
{
let v_cls_27=c.slot(U);
let v_param_28=c.slot(U);
let v_v_29=c.call(c.load("m_teevolution_index",super::m_teevolution_index::init,"teevolutionDecodeKeyFunction")?,U,&[v_data_26.get()])?;c.assign(v_cls_27,c.get(v_v_29,S("cls"))?);c.assign(v_param_28,c.get(v_v_29,S("param"))?);
return Ok({let left='v_opt_30: {c.get({let optional=c.method(c.load("m_teevolution_index",super::m_teevolution_index::init,"TEEVOLUTION_BUTTON_ACTIONS")?,S("find"),&[c.func(v_callback_31,false,Some(this),&[v_cls_27,v_param_28])])?;if optional.nil(){break 'v_opt_30 U;}optional},S("label"))?};if left.nil(){S("Custom")}else{left}});
}
Ok(U)
}
// teevolutionIsLeftClick @ 163
fn v_teevolutionIsLeftClick_33(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_cls_34=Cell::new(U);
let v_param_35=Cell::new(U);
store(&v_cls_34,arg(args,0));
store(&v_param_35,arg(args,1));
{

return Ok({let left=B(c.eq(v_cls_34.get(),c.get(c.load("m_teevolution_index",super::m_teevolution_index::init,"TEEVOLUTION_KEY_CLASS")?,S("mouse"))?));if c.truth(left){B(c.eq(v_param_35.get(),D(256.0)))}else{left}});
}
Ok(U)
}
// teevolutionKeyTableHasLeftClick @ 166
fn v_teevolutionKeyTableHasLeftClick_36(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_table_37=Cell::new(U);
let v_buttons_38=Cell::new(U);
store(&v_table_37,arg(args,0));
let v_v_39=arg(args,1);store(&v_buttons_38,if v_v_39.undef(){c.get(c.load("m_teevolution_index",super::m_teevolution_index::init,"TEEVOLUTION_BUTTONS")?,S("length"))?}else{v_v_39});
{

{let v_index_41=Cell::new(U);store(&v_index_41,D(0.0));'v_loop_40: while c.truth(B(c.cmp(v_index_41.get(),v_buttons_38.get())<0.0)){c.step()?;'v_loop_40_next: {{
let v_offset_42=Cell::new(U);
let v_cls_43=Cell::new(U);
let v_param_44=Cell::new(U);
store(&v_offset_42,D(c.num(v_index_41.get())*c.num(c.load("m_teevolution_index",super::m_teevolution_index::init,"TEEVOLUTION_KEY_RECORD_LENGTH")?)));
let v_v_45=c.call(c.load("m_teevolution_index",super::m_teevolution_index::init,"teevolutionDecodeKeyFunction")?,U,&[c.method(v_table_37.get(),S("slice"),&[v_offset_42.get(),c.add(v_offset_42.get(),c.load("m_teevolution_index",super::m_teevolution_index::init,"TEEVOLUTION_KEY_RECORD_LENGTH")?)])?])?;store(&v_cls_43,c.get(v_v_45,S("cls"))?);store(&v_param_44,c.get(v_v_45,S("param"))?);
if c.truth(c.call(c.load("m_teevolution_index",super::m_teevolution_index::init,"teevolutionIsLeftClick")?,U,&[v_cls_43.get(),v_param_44.get()])?){return Ok(B(true));}
}}let _={let old=v_index_41.get();let new=c.add(old,D(1.0));store(&v_index_41,new);new};}}
return Ok(B(false));
}
Ok(U)
}
// teevolutionDecodeButtonMappings @ 180
fn v_teevolutionDecodeButtonMappings_46(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_flash_47=Cell::new(U);
let v_base_48=Cell::new(U);
let v_buttons_49=Cell::new(U);
store(&v_flash_47,arg(args,0));
let v_v_50=arg(args,1);store(&v_base_48,if v_v_50.undef(){c.get(c.load("m_teevolution_index",super::m_teevolution_index::init,"TEEVOLUTION_FLASH")?,S("keyFunction"))?}else{v_v_50});
let v_v_51=arg(args,2);store(&v_buttons_49,if v_v_51.undef(){c.get(c.load("m_teevolution_index",super::m_teevolution_index::init,"TEEVOLUTION_BUTTONS")?,S("length"))?}else{v_v_51});
{
let v_mappings_52=Cell::new(U);
store(&v_mappings_52,c.obj(&[]));
{'v_loop_53: for elem in c.items(c.method(c.load("m_teevolution_index",super::m_teevolution_index::init,"TEEVOLUTION_BUTTONS")?,S("slice"),&[D(0.0),v_buttons_49.get()])?)?{c.step()?;let v_name_54=Cell::new(U);
let v_index_55=Cell::new(U);let v_v_56=elem;store(&v_name_54,c.get(v_v_56,S("name"))?);store(&v_index_55,c.get(v_v_56,S("index"))?);'v_loop_53_next: {{
let v_offset_57=Cell::new(U);
store(&v_offset_57,c.add(v_base_48.get(),D(c.num(v_index_55.get())*c.num(c.load("m_teevolution_index",super::m_teevolution_index::init,"TEEVOLUTION_KEY_RECORD_LENGTH")?))));
let _={let obj=v_mappings_52.get();let key=v_name_54.get();c.set(obj,key,{if c.truth(B(c.cmp(c.get(v_flash_47.get(),S("length"))?,c.add(v_offset_57.get(),c.load("m_teevolution_index",super::m_teevolution_index::init,"TEEVOLUTION_KEY_RECORD_LENGTH")?))>=0.0)){c.call(c.load("m_teevolution_index",super::m_teevolution_index::init,"teevolutionKeyFunctionLabel")?,U,&[c.method(v_flash_47.get(),S("slice"),&[v_offset_57.get(),c.add(v_offset_57.get(),c.load("m_teevolution_index",super::m_teevolution_index::init,"TEEVOLUTION_KEY_RECORD_LENGTH")?)])?])?}else{S("Custom")}})?};
}}}}
return Ok(v_mappings_52.get());
}
Ok(U)
}
// teevolutionReadKeyTable @ 194
fn v_teevolutionReadKeyTable_58(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_read_59=Cell::new(U);
let v_buttons_60=Cell::new(U);
store(&v_read_59,arg(args,0));
let v_v_61=arg(args,1);store(&v_buttons_60,if v_v_61.undef(){c.get(c.load("m_teevolution_index",super::m_teevolution_index::init,"TEEVOLUTION_BUTTONS")?,S("length"))?}else{v_v_61});
{
let v_table_62=Cell::new(U);
store(&v_table_62,c.new_(c.global("Uint8Array"),&[D(c.num(v_buttons_60.get())*c.num(c.load("m_teevolution_index",super::m_teevolution_index::init,"TEEVOLUTION_KEY_RECORD_LENGTH")?))])?);
{let v_offset_64=Cell::new(U);store(&v_offset_64,D(0.0));'v_loop_63: while c.truth(B(c.cmp(v_offset_64.get(),c.get(v_table_62.get(),S("length"))?)<0.0)){c.step()?;'v_loop_63_next: {{
let v_length_65=Cell::new(U);
store(&v_length_65,c.method(c.global("Math"),S("min"),&[D(c.num(D(2.0))*c.num(c.load("m_teevolution_index",super::m_teevolution_index::init,"TEEVOLUTION_KEY_RECORD_LENGTH")?)),D(c.num(c.get(v_table_62.get(),S("length"))?)-c.num(v_offset_64.get()))])?);
let _=c.method(v_table_62.get(),S("set"),&[c.wait(c.call(v_read_59.get(),U,&[c.add(c.get(c.load("m_teevolution_index",super::m_teevolution_index::init,"TEEVOLUTION_FLASH")?,S("keyFunction"))?,v_offset_64.get()),v_length_65.get()])?)?,v_offset_64.get()])?;
}}let _={let old=v_offset_64.get();let new=c.add(old,D(c.num(D(2.0))*c.num(c.load("m_teevolution_index",super::m_teevolution_index::init,"TEEVOLUTION_KEY_RECORD_LENGTH")?)));store(&v_offset_64,new);new};}}
return Ok(v_table_62.get());
}
Ok(U)
}
// callback @ 210
fn v_callback_79(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_slot_80=Cell::new(U);
store(&v_slot_80,arg(args,0));
Ok(c.get(v_slot_80.get(),S("name"))?)
}
// teevolutionRemapButton @ 210
fn v_teevolutionRemapButton_66(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_read_67=Cell::new(U);
let v_write_68=Cell::new(U);
let v_button_69=Cell::new(U);
let v_action_70=Cell::new(U);
let v_buttons_71=Cell::new(U);
let v_actions_72=Cell::new(U);
let v_names_73=Cell::new(U);
store(&v_read_67,arg(args,0));
store(&v_write_68,arg(args,1));
store(&v_button_69,arg(args,2));
store(&v_action_70,arg(args,3));
let v_v_74=arg(args,4);let v_v_75=if v_v_74.undef(){c.obj(&[])}else{v_v_74};let v_v_76=c.get(v_v_75,S("buttons"))?;store(&v_buttons_71,if v_v_76.undef(){c.get(c.load("m_teevolution_index",super::m_teevolution_index::init,"TEEVOLUTION_BUTTONS")?,S("length"))?}else{v_v_76});let v_v_77=c.get(v_v_75,S("actions"))?;store(&v_actions_72,if v_v_77.undef(){c.load("m_teevolution_index",super::m_teevolution_index::init,"TEEVOLUTION_BUTTON_OPTIONS")?}else{v_v_77});let v_v_78=c.get(v_v_75,S("names"))?;store(&v_names_73,if v_v_78.undef(){c.method(c.load("m_teevolution_index",super::m_teevolution_index::init,"TEEVOLUTION_BUTTONS")?,S("map"),&[c.func(v_callback_79,false,Some(this),&[])])?}else{v_v_78});
{
let v_index_81=Cell::new(U);
let v_table_82=Cell::new(U);
let v_offset_83=Cell::new(U);
let v_assigned_84=Cell::new(U);
let v_payload_85=Cell::new(U);
let v_address_86=Cell::new(U);
let v_confirmed_87=Cell::new(U);
store(&v_index_81,c.method(v_names_73.get(),S("indexOf"),&[v_button_69.get()])?);
if c.truth({let left=B(c.cmp(v_index_81.get(),D(0.0))<0.0);if !c.truth(left){B(c.cmp(v_index_81.get(),v_buttons_71.get())>=0.0)}else{left}}){return Err(c.new_(c.global("Error"),&[c.concat(&[S("This mouse has no \""),v_button_69.get(),S("\" button.")])])?);}
store(&v_table_82,c.wait(c.call(c.load("m_teevolution_index",super::m_teevolution_index::init,"teevolutionReadKeyTable")?,U,&[v_read_67.get(),v_buttons_71.get()])?)?);
store(&v_offset_83,D(c.num(v_index_81.get())*c.num(c.load("m_teevolution_index",super::m_teevolution_index::init,"TEEVOLUTION_KEY_RECORD_LENGTH")?)));
if c.truth(B(c.eq(c.call(c.load("m_teevolution_index",super::m_teevolution_index::init,"teevolutionKeyFunctionLabel")?,U,&[c.method(v_table_82.get(),S("slice"),&[v_offset_83.get(),c.add(v_offset_83.get(),c.load("m_teevolution_index",super::m_teevolution_index::init,"TEEVOLUTION_KEY_RECORD_LENGTH")?)])?])?,v_action_70.get()))){return Ok(Null);}
store(&v_assigned_84,{if c.truth(c.method(v_actions_72.get(),S("includes"),&[v_action_70.get()])?){c.call(c.load("m_teevolution_index",super::m_teevolution_index::init,"teevolutionFindButtonAction")?,U,&[v_action_70.get()])?}else{Null}});
if c.truth(B(!c.truth(v_assigned_84.get()))){return Err(c.new_(c.global("Error"),&[c.concat(&[S("Unknown button action \""),v_action_70.get(),S("\".")])])?);}
store(&v_payload_85,c.call(c.load("m_teevolution_index",super::m_teevolution_index::init,"teevolutionEncodeKeyFunction")?,U,&[c.get(v_assigned_84.get(),S("cls"))?,c.get(v_assigned_84.get(),S("param"))?])?);
let _=c.method(v_table_82.get(),S("set"),&[v_payload_85.get(),v_offset_83.get()])?;
if c.truth(B(!c.truth(c.call(c.load("m_teevolution_index",super::m_teevolution_index::init,"teevolutionKeyTableHasLeftClick")?,U,&[v_table_82.get(),v_buttons_71.get()])?))){return Err(c.new_(c.global("Error"),&[S("Keep at least one button as Left Click.")])?);}
store(&v_address_86,c.call(c.load("m_teevolution_index",super::m_teevolution_index::init,"teevolutionKeyFunctionAddress")?,U,&[v_index_81.get(),v_buttons_71.get()])?);
let _=c.wait(c.call(v_write_68.get(),U,&[v_address_86.get(),v_payload_85.get()])?)?;
store(&v_confirmed_87,c.call(c.load("m_teevolution_index",super::m_teevolution_index::init,"teevolutionKeyFunctionLabel")?,U,&[c.wait(c.call(v_read_67.get(),U,&[v_address_86.get(),c.get(v_payload_85.get(),S("length"))?])?)?])?);
if c.truth(B(!c.eq(v_confirmed_87.get(),c.get(v_assigned_84.get(),S("label"))?))){return Err(c.new_(c.global("Error"),&[c.concat(&[S("The mouse kept "),v_confirmed_87.get(),S(" on "),v_button_69.get(),S(" instead of "),c.get(v_assigned_84.get(),S("label"))?,S(".")])])?);}
return Ok(v_confirmed_87.get());
}
Ok(U)
}
// assertByte @ 240
fn v_assertByte_88(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_value_89=Cell::new(U);
let v_label_90=Cell::new(U);
store(&v_value_89,arg(args,0));
store(&v_label_90,arg(args,1));
{

if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_value_89.get()])?));if !c.truth(left){B(c.cmp(v_value_89.get(),D(0.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_value_89.get(),D(255.0))>0.0)}else{left}}){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S(""),v_label_90.get(),S(" must be one byte.")])])?);
}}
}
Ok(U)
}
// teevolutionPacketChecksum @ 245
fn v_teevolutionPacketChecksum_91(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_packet_92=Cell::new(U);
store(&v_packet_92,arg(args,0));
{
let v_sum_93=Cell::new(U);
let v_limit_94=Cell::new(U);
store(&v_sum_93,D(0.0));
store(&v_limit_94,c.method(c.global("Math"),S("min"),&[c.get(v_packet_92.get(),S("length"))?,D(c.num(c.load("m_teevolution_index",super::m_teevolution_index::init,"TEEVOLUTION_PACKET_LENGTH")?)-c.num(D(1.0)))])?);
{let v_index_96=Cell::new(U);store(&v_index_96,D(0.0));'v_loop_95: while c.truth(B(c.cmp(v_index_96.get(),v_limit_94.get())<0.0)){c.step()?;'v_loop_95_next: {let _={let old=v_sum_93.get();let new=c.add(old,D((c.int(c.get(v_packet_92.get(),v_index_96.get())?)&c.int(D(255.0)))as f64));store(&v_sum_93,new);new};}let _={let old=v_index_96.get();let new=c.add(old,D(1.0));store(&v_index_96,new);new};}}
return Ok(D((c.int(D(c.num(D(c.num(D(85.0))-c.num(D((c.int(v_sum_93.get())&c.int(D(255.0)))as f64))))-c.num(c.load("m_teevolution_index",super::m_teevolution_index::init,"TEEVOLUTION_REPORT_ID")?)))&c.int(D(255.0)))as f64));
}
Ok(U)
}
// teevolutionPacketChecksumIsValid @ 252
fn v_teevolutionPacketChecksumIsValid_97(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_payload_98=Cell::new(U);
store(&v_payload_98,arg(args,0));
{

if c.truth(B(!c.eq(c.get(v_payload_98.get(),S("length"))?,c.load("m_teevolution_index",super::m_teevolution_index::init,"TEEVOLUTION_PACKET_LENGTH")?))){return Ok(B(false));}
return Ok(B(c.eq(c.call(c.load("m_teevolution_index",super::m_teevolution_index::init,"teevolutionPacketChecksum")?,U,&[v_payload_98.get()])?,D((c.int(c.get(v_payload_98.get(),D(15.0))?)&c.int(D(255.0)))as f64))));
}
Ok(U)
}
// teevolutionDataChecksum @ 257
fn v_teevolutionDataChecksum_99(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_data_100=Cell::new(U);
store(&v_data_100,arg(args,0));
{
let v_sum_101=Cell::new(U);
store(&v_sum_101,D(0.0));
{'v_loop_102: for elem in c.items(v_data_100.get())?{c.step()?;let v_value_103=Cell::new(U);store(&v_value_103,elem);'v_loop_102_next: {let _={let old=v_sum_101.get();let new=c.add(old,D((c.int(v_value_103.get())&c.int(D(255.0)))as f64));store(&v_sum_101,new);new};}}}
return Ok(D((c.int(D(c.num(D(85.0))-c.num(D((c.int(v_sum_101.get())&c.int(D(255.0)))as f64))))&c.int(D(255.0)))as f64));
}
Ok(U)
}
// finalize @ 263
fn v_finalize_104(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_payload_105=Cell::new(U);
store(&v_payload_105,arg(args,0));
{

let _={let obj=v_payload_105.get();let key=D(15.0);c.set(obj,key,c.call(c.load("m_teevolution_index",super::m_teevolution_index::init,"teevolutionPacketChecksum")?,U,&[v_payload_105.get()])?)?};
return Ok(v_payload_105.get());
}
Ok(U)
}
// teevolutionBuildSimplePayload @ 267
fn v_teevolutionBuildSimplePayload_106(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_command_107=Cell::new(U);
store(&v_command_107,arg(args,0));
{
let v_payload_108=Cell::new(U);
let _=c.call(c.load("m_teevolution_index",super::m_teevolution_index::init,"assertByte")?,U,&[v_command_107.get(),S("Teevolution command")])?;
store(&v_payload_108,c.new_(c.global("Uint8Array"),&[c.load("m_teevolution_index",super::m_teevolution_index::init,"TEEVOLUTION_PACKET_LENGTH")?])?);
let _={let obj=v_payload_108.get();let key=D(0.0);c.set(obj,key,v_command_107.get())?};
return Ok(c.call(c.load("m_teevolution_index",super::m_teevolution_index::init,"finalize")?,U,&[v_payload_108.get()])?);
}
Ok(U)
}
// teevolutionBuildReadPayload @ 273
fn v_teevolutionBuildReadPayload_109(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_address_110=Cell::new(U);
let v_length_111=Cell::new(U);
store(&v_address_110,arg(args,0));
store(&v_length_111,arg(args,1));
{
let v_payload_112=Cell::new(U);
if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_address_110.get()])?));if !c.truth(left){B(c.cmp(v_address_110.get(),D(0.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_address_110.get(),D(65535.0))>0.0)}else{left}}){{

return Err(c.new_(c.global("Error"),&[S("Teevolution address is out of range.")])?);
}}
if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_length_111.get()])?));if !c.truth(left){B(c.cmp(v_length_111.get(),D(1.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_length_111.get(),c.load("m_teevolution_index",super::m_teevolution_index::init,"TEEVOLUTION_MAX_CHUNK")?)>0.0)}else{left}}){{

return Err(c.new_(c.global("Error"),&[S("Teevolution read length must be 1–10 bytes.")])?);
}}
store(&v_payload_112,c.call(c.load("m_teevolution_index",super::m_teevolution_index::init,"teevolutionBuildSimplePayload")?,U,&[c.get(c.load("m_teevolution_index",super::m_teevolution_index::init,"TEEVOLUTION_COMMAND")?,S("readFlashData"))?])?);
let _={let obj=v_payload_112.get();let key=D(2.0);c.set(obj,key,D((c.int(v_address_110.get())>>(c.int(D(8.0))&31))as f64))?};
let _={let obj=v_payload_112.get();let key=D(3.0);c.set(obj,key,D((c.int(v_address_110.get())&c.int(D(255.0)))as f64))?};
let _={let obj=v_payload_112.get();let key=D(4.0);c.set(obj,key,v_length_111.get())?};
return Ok(c.call(c.load("m_teevolution_index",super::m_teevolution_index::init,"finalize")?,U,&[v_payload_112.get()])?);
}
Ok(U)
}
// callback @ 297
fn v_callback_117(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_byte_118=Cell::new(U);
store(&v_byte_118,arg(args,0));
Ok(D((c.int(v_byte_118.get())&c.int(D(255.0)))as f64))
}
// teevolutionBuildWritePayload @ 286
fn v_teevolutionBuildWritePayload_113(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_address_114=Cell::new(U);
let v_data_115=Cell::new(U);
store(&v_address_114,arg(args,0));
store(&v_data_115,arg(args,1));
{
let v_payload_116=Cell::new(U);
if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_address_114.get()])?));if !c.truth(left){B(c.cmp(v_address_114.get(),D(0.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_address_114.get(),D(65535.0))>0.0)}else{left}}){{

return Err(c.new_(c.global("Error"),&[S("Teevolution address is out of range.")])?);
}}
if c.truth({let left=B(c.cmp(c.get(v_data_115.get(),S("length"))?,D(1.0))<0.0);if !c.truth(left){B(c.cmp(c.get(v_data_115.get(),S("length"))?,c.load("m_teevolution_index",super::m_teevolution_index::init,"TEEVOLUTION_MAX_CHUNK")?)>0.0)}else{left}}){{

return Err(c.new_(c.global("Error"),&[S("Teevolution write length must be 1–10 bytes.")])?);
}}
store(&v_payload_116,c.call(c.load("m_teevolution_index",super::m_teevolution_index::init,"teevolutionBuildSimplePayload")?,U,&[c.get(c.load("m_teevolution_index",super::m_teevolution_index::init,"TEEVOLUTION_COMMAND")?,S("writeFlashData"))?])?);
let _={let obj=v_payload_116.get();let key=D(2.0);c.set(obj,key,D((c.int(v_address_114.get())>>(c.int(D(8.0))&31))as f64))?};
let _={let obj=v_payload_116.get();let key=D(3.0);c.set(obj,key,D((c.int(v_address_114.get())&c.int(D(255.0)))as f64))?};
let _={let obj=v_payload_116.get();let key=D(4.0);c.set(obj,key,c.get(v_data_115.get(),S("length"))?)?};
let _=c.method(v_payload_116.get(),S("set"),&[c.method(v_data_115.get(),S("map"),&[c.func(v_callback_117,false,Some(this),&[])])?,D(5.0)])?;
return Ok(c.call(c.load("m_teevolution_index",super::m_teevolution_index::init,"finalize")?,U,&[v_payload_116.get()])?);
}
Ok(U)
}
// teevolutionBuildWriteScalarPayload @ 300
fn v_teevolutionBuildWriteScalarPayload_119(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_address_120=Cell::new(U);
let v_value_121=Cell::new(U);
store(&v_address_120,arg(args,0));
store(&v_value_121,arg(args,1));
{

let _=c.call(c.load("m_teevolution_index",super::m_teevolution_index::init,"assertByte")?,U,&[v_value_121.get(),S("Teevolution scalar")])?;
return Ok(c.call(c.load("m_teevolution_index",super::m_teevolution_index::init,"teevolutionBuildWritePayload")?,U,&[v_address_120.get(),c.list(&[v_value_121.get(),D((c.int(D(c.num(D(85.0))-c.num(v_value_121.get())))&c.int(D(255.0)))as f64)])])?);
}
Ok(U)
}
// teevolutionBuildOnlinePayload @ 304
fn v_teevolutionBuildOnlinePayload_122(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_enabled_123=Cell::new(U);
store(&v_enabled_123,arg(args,0));
{
let v_payload_124=Cell::new(U);
store(&v_payload_124,c.call(c.load("m_teevolution_index",super::m_teevolution_index::init,"teevolutionBuildSimplePayload")?,U,&[c.get(c.load("m_teevolution_index",super::m_teevolution_index::init,"TEEVOLUTION_COMMAND")?,S("deviceOnline"))?])?);
let _={let obj=v_payload_124.get();let key=D(5.0);c.set(obj,key,{if c.truth(v_enabled_123.get()){D(1.0)}else{D(0.0)}})?};
return Ok(c.call(c.load("m_teevolution_index",super::m_teevolution_index::init,"finalize")?,U,&[v_payload_124.get()])?);
}
Ok(U)
}
// teevolutionBuildSetCurrentProfile @ 310
fn v_teevolutionBuildSetCurrentProfile_125(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_profile_126=Cell::new(U);
store(&v_profile_126,arg(args,0));
{
let v_payload_127=Cell::new(U);
if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_profile_126.get()])?));if !c.truth(left){B(c.cmp(v_profile_126.get(),D(0.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_profile_126.get(),c.load("m_teevolution_index",super::m_teevolution_index::init,"TEEVOLUTION_PROFILE_COUNT")?)>=0.0)}else{left}}){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("Teevolution profile must be between 0 and "),D(c.num(c.load("m_teevolution_index",super::m_teevolution_index::init,"TEEVOLUTION_PROFILE_COUNT")?)-c.num(D(1.0))),S(".")])])?);
}}
store(&v_payload_127,c.call(c.load("m_teevolution_index",super::m_teevolution_index::init,"teevolutionBuildSimplePayload")?,U,&[c.get(c.load("m_teevolution_index",super::m_teevolution_index::init,"TEEVOLUTION_COMMAND")?,S("setCurrentConfig"))?])?);
let _={let obj=v_payload_127.get();let key=D(4.0);c.set(obj,key,D(1.0))?};
let _={let obj=v_payload_127.get();let key=D(5.0);c.set(obj,key,v_profile_126.get())?};
return Ok(c.call(c.load("m_teevolution_index",super::m_teevolution_index::init,"finalize")?,U,&[v_payload_127.get()])?);
}
Ok(U)
}
// teevolutionDecodeCurrentProfile @ 323
fn v_teevolutionDecodeCurrentProfile_128(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_response_129=Cell::new(U);
store(&v_response_129,arg(args,0));
{
let v_profile_130=Cell::new(U);
if c.truth(B(!c.truth(c.call(c.load("m_teevolution_index",super::m_teevolution_index::init,"teevolutionPacketChecksumIsValid")?,U,&[v_response_129.get()])?))){return Ok(Null);}
if c.truth({let left=B(!c.eq(c.get(v_response_129.get(),D(0.0))?,c.get(c.load("m_teevolution_index",super::m_teevolution_index::init,"TEEVOLUTION_COMMAND")?,S("getCurrentConfig"))?));if !c.truth(left){B(!c.eq(c.get(v_response_129.get(),D(1.0))?,D(0.0)))}else{left}}){return Ok(Null);}
store(&v_profile_130,{let left=c.get(v_response_129.get(),D(5.0))?;if left.nil(){D(0.0)}else{left}});
return Ok({if c.truth(B(c.cmp(v_profile_130.get(),c.load("m_teevolution_index",super::m_teevolution_index::init,"TEEVOLUTION_PROFILE_COUNT")?)<0.0)){v_profile_130.get()}else{Null}});
}
Ok(U)
}
// teevolutionParseReadResponse @ 331
fn v_teevolutionParseReadResponse_131(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_response_132=Cell::new(U);
let v_address_133=Cell::new(U);
let v_length_134=Cell::new(U);
store(&v_response_132,arg(args,0));
store(&v_address_133,arg(args,1));
store(&v_length_134,arg(args,2));
{

if c.truth(B(!c.truth(c.call(c.load("m_teevolution_index",super::m_teevolution_index::init,"teevolutionPacketChecksumIsValid")?,U,&[v_response_132.get()])?))){return Ok(Null);}
if c.truth({let left=B(!c.eq(c.get(v_response_132.get(),D(0.0))?,c.get(c.load("m_teevolution_index",super::m_teevolution_index::init,"TEEVOLUTION_COMMAND")?,S("readFlashData"))?));if !c.truth(left){B(!c.eq(c.get(v_response_132.get(),D(1.0))?,D(0.0)))}else{left}}){return Ok(Null);}
if c.truth({let left=B(!c.eq(c.get(v_response_132.get(),D(2.0))?,D((c.int(D((c.int(v_address_133.get())>>(c.int(D(8.0))&31))as f64))&c.int(D(255.0)))as f64)));if !c.truth(left){B(!c.eq(c.get(v_response_132.get(),D(3.0))?,D((c.int(v_address_133.get())&c.int(D(255.0)))as f64)))}else{left}}){return Ok(Null);}
if c.truth({let left=B(!c.eq(c.get(v_response_132.get(),D(4.0))?,v_length_134.get()));if !c.truth(left){B(c.cmp(c.get(v_response_132.get(),S("length"))?,c.add(D(5.0),v_length_134.get()))<0.0)}else{left}}){return Ok(Null);}
return Ok(c.method(v_response_132.get(),S("slice"),&[D(5.0),c.add(D(5.0),v_length_134.get())])?);
}
Ok(U)
}
// teevolutionParseBattery @ 342
fn v_teevolutionParseBattery_135(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_response_136=Cell::new(U);
store(&v_response_136,arg(args,0));
{
let v_raw_137=Cell::new(U);
if c.truth(B(!c.truth(c.call(c.load("m_teevolution_index",super::m_teevolution_index::init,"teevolutionPacketChecksumIsValid")?,U,&[v_response_136.get()])?))){return Ok(Null);}
if c.truth({let left=B(!c.eq(c.get(v_response_136.get(),D(0.0))?,c.get(c.load("m_teevolution_index",super::m_teevolution_index::init,"TEEVOLUTION_COMMAND")?,S("batteryLevel"))?));if !c.truth(left){B(!c.eq(c.get(v_response_136.get(),D(1.0))?,D(0.0)))}else{left}}){return Ok(Null);}
store(&v_raw_137,{let left=c.get(v_response_136.get(),D(5.0))?;if left.nil(){D(255.0)}else{left}});
return Ok(c.obj(&[(S("percent"),{if c.truth(B(c.cmp(v_raw_137.get(),D(100.0))<=0.0)){v_raw_137.get()}else{Null}}),
(S("charging"),B(c.eq(c.get(v_response_136.get(),D(6.0))?,D(1.0))))]));
}
Ok(U)
}
// teevolutionEncodePollingRate @ 353
fn v_teevolutionEncodePollingRate_138(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_rate_139=Cell::new(U);
store(&v_rate_139,arg(args,0));
{
let v_encoded_140=Cell::new(U);
if c.truth(B(!c.truth(c.method(c.load("m_teevolution_index",super::m_teevolution_index::init,"TEEVOLUTION_POLLING_RATES")?,S("includes"),&[v_rate_139.get()])?))){{

return Err(c.new_(c.global("Error"),&[S("Unsupported Teevolution polling rate.")])?);
}}
store(&v_encoded_140,{if c.truth(B(c.cmp(v_rate_139.get(),D(1000.0))<=0.0)){D(c.num(D(1000.0))/c.num(v_rate_139.get()))}else{D(c.num(D(c.num(v_rate_139.get())/c.num(D(2000.0))))*c.num(D(16.0)))}});
if c.truth(B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_encoded_140.get()])?))){return Err(c.new_(c.global("Error"),&[S("Unsupported Teevolution polling rate.")])?);}
return Ok(v_encoded_140.get());
}
Ok(U)
}
// teevolutionDecodePollingRate @ 362
fn v_teevolutionDecodePollingRate_141(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_encoded_142=Cell::new(U);
store(&v_encoded_142,arg(args,0));
{

return Ok({if c.truth(B(c.cmp(v_encoded_142.get(),D(16.0))>=0.0)){D(c.num(D(c.num(v_encoded_142.get())/c.num(D(16.0))))*c.num(D(2000.0)))}else{D(c.num(D(1000.0))/c.num(v_encoded_142.get()))}});
}
Ok(U)
}
// teevolutionEncodeDpi @ 369
fn v_teevolutionEncodeDpi_143(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_dpi_144=Cell::new(U);
store(&v_dpi_144,arg(args,0));
{
let v_dpiEx_145=Cell::new(U);
let v_scaled_146=Cell::new(U);
let v_raw_147=Cell::new(U);
let v_high_148=Cell::new(U);
let v_flags_149=Cell::new(U);
let v_low_150=Cell::new(U);
store(&v_dpiEx_145,D(0.0));
store(&v_scaled_146,v_dpi_144.get());
if c.truth(B(c.cmp(v_dpi_144.get(),D(30100.0))>=0.0)){{

let _={store(&v_dpiEx_145,D(17.0))};
let _={store(&v_scaled_146,D(c.num(v_dpi_144.get())/c.num(D(2.0))))};
}}
store(&v_raw_147,D(c.num(D(c.num(v_scaled_146.get())/c.num(D(50.0))))-c.num(D(1.0))));
if c.truth({let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_raw_147.get()])?));if !c.truth(left){B(c.cmp(v_raw_147.get(),D(0.0))<0.0)}else{left}}){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S(""),v_dpi_144.get(),S(" DPI cannot be encoded for the Terra Pro.")])])?);
}}
store(&v_high_148,D((c.int(v_raw_147.get())>>(c.int(D(8.0))&31))as f64));
store(&v_flags_149,D((c.int(D((c.int(D((c.int(D((c.int(v_high_148.get())<<(c.int(D(2.0))&31))as f64))|c.int(D((c.int(v_high_148.get())<<(c.int(D(6.0))&31))as f64)))as f64))|c.int(v_dpiEx_145.get()))as f64))|c.int(D((c.int(v_dpiEx_145.get())<<(c.int(D(4.0))&31))as f64)))as f64));
store(&v_low_150,D((c.int(v_raw_147.get())&c.int(D(255.0)))as f64));
return Ok(c.new_(c.global("Uint8Array"),&[c.list(&[v_low_150.get(),v_low_150.get(),D((c.int(v_flags_149.get())&c.int(D(255.0)))as f64),c.call(c.load("m_teevolution_index",super::m_teevolution_index::init,"teevolutionDataChecksum")?,U,&[c.list(&[v_low_150.get(),v_low_150.get(),D((c.int(v_flags_149.get())&c.int(D(255.0)))as f64)])])?])])?);
}
Ok(U)
}
// teevolutionDecodeDpi @ 385
fn v_teevolutionDecodeDpi_151(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_data_152=Cell::new(U);
store(&v_data_152,arg(args,0));
{
let v_flags_153=Cell::new(U);
let v_raw_154=Cell::new(U);
let v_dpiEx_155=Cell::new(U);
let v_dpi_156=Cell::new(U);
store(&v_flags_153,{let left=c.get(v_data_152.get(),D(2.0))?;if left.nil(){D(0.0)}else{left}});
store(&v_raw_154,c.add({let left=c.get(v_data_152.get(),D(0.0))?;if left.nil(){D(0.0)}else{left}},D((c.int(D((c.int(D((c.int(v_flags_153.get())&c.int(D(12.0)))as f64))>>(c.int(D(2.0))&31))as f64))<<(c.int(D(8.0))&31))as f64)));
store(&v_dpiEx_155,D((c.int(v_flags_153.get())&c.int(D(3.0)))as f64));
store(&v_dpi_156,D(c.num(c.add(v_raw_154.get(),D(1.0)))*c.num(D(50.0))));
if c.truth(B(!c.eq(D((c.int(v_dpiEx_155.get())&c.int(D(1.0)))as f64),D(0.0)))){let _={let old=v_dpi_156.get();let new=D(c.num(old)*c.num(D(2.0)));store(&v_dpi_156,new);new};}
if c.truth(B(!c.eq(D((c.int(v_dpiEx_155.get())&c.int(D(2.0)))as f64),D(0.0)))){let _={let old=v_dpi_156.get();let new=D(c.num(old)*c.num(D(2.0)));store(&v_dpi_156,new);new};}
return Ok(v_dpi_156.get());
}
Ok(U)
}
// teevolutionDecodeLiftOff @ 396
fn v_teevolutionDecodeLiftOff_157(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_value_158=Cell::new(U);
store(&v_value_158,arg(args,0));
{

return Ok({if c.truth(B(c.eq(v_value_158.get(),D(3.0)))){S("Low")}else{{if c.truth(B(c.eq(v_value_158.get(),D(1.0)))){S("Medium")}else{{if c.truth(B(c.eq(v_value_158.get(),D(2.0)))){S("High")}else{Null}}}}}});
}
Ok(U)
}
// teevolutionEncodeLiftOff @ 399
fn v_teevolutionEncodeLiftOff_159(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_liftOffDistance_160=Cell::new(U);
store(&v_liftOffDistance_160,arg(args,0));
{

return Ok(c.get(c.obj(&[(S("Low"),D(3.0)),
(S("Medium"),D(1.0)),
(S("High"),D(2.0))]),v_liftOffDistance_160.get())?);
}
Ok(U)
}
// teevolutionDecodeFirmwareVersion @ 402
fn v_teevolutionDecodeFirmwareVersion_161(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_label_162=Cell::new(U);
let v_response_163=Cell::new(U);
store(&v_label_162,arg(args,0));
store(&v_response_163,arg(args,1));
{

return Ok(c.concat(&[S(""),v_label_162.get(),S(" v"),{let left=c.get(v_response_163.get(),D(5.0))?;if left.nil(){D(0.0)}else{left}},S("."),c.method(c.method({let left=c.get(v_response_163.get(),D(6.0))?;if left.nil(){D(0.0)}else{left}},S("toString"),&[D(16.0)])?,S("padStart"),&[D(2.0),S("0")])?,S("")]));
}
Ok(U)
}
// teevolutionDpiOptions @ 405
fn v_teevolutionDpiOptions_164(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_profile_165=Cell::new(U);
store(&v_profile_165,arg(args,0));
{
let v_options_166=Cell::new(U);
store(&v_options_166,c.list(&[]));
{let v_dpi_168=Cell::new(U);store(&v_dpi_168,c.get(c.get(v_profile_165.get(),S("dpi"))?,S("min"))?);'v_loop_167: while c.truth(B(c.cmp(v_dpi_168.get(),c.get(c.get(v_profile_165.get(),S("dpi"))?,S("standardMax"))?)<=0.0)){c.step()?;'v_loop_167_next: {{

let _=c.method(v_options_166.get(),S("push"),&[v_dpi_168.get()])?;
}}let _={let old=v_dpi_168.get();let new=c.add(old,c.get(c.get(v_profile_165.get(),S("dpi"))?,S("standardStep"))?);store(&v_dpi_168,new);new};}}
{let v_dpi_170=Cell::new(U);store(&v_dpi_170,c.add(c.get(c.get(v_profile_165.get(),S("dpi"))?,S("standardMax"))?,c.get(c.get(v_profile_165.get(),S("dpi"))?,S("highStep"))?));'v_loop_169: while c.truth(B(c.cmp(v_dpi_170.get(),c.get(c.get(v_profile_165.get(),S("dpi"))?,S("max"))?)<=0.0)){c.step()?;'v_loop_169_next: {{

let _=c.method(v_options_166.get(),S("push"),&[v_dpi_170.get()])?;
}}let _={let old=v_dpi_170.get();let new=c.add(old,c.get(c.get(v_profile_165.get(),S("dpi"))?,S("highStep"))?);store(&v_dpi_170,new);new};}}
return Ok(v_options_166.get());
}
Ok(U)
}
// teevolutionEncodeDpiLightBrightness @ 416
fn v_teevolutionEncodeDpiLightBrightness_171(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_level_172=Cell::new(U);
store(&v_level_172,arg(args,0));
{

if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_level_172.get()])?));if !c.truth(left){B(c.cmp(v_level_172.get(),D(1.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_level_172.get(),D(10.0))>0.0)}else{left}}){{

return Err(c.new_(c.global("Error"),&[S("Teevolution DPI light brightness must be from 1 to 10.")])?);
}}
if c.truth(B(c.eq(v_level_172.get(),D(1.0)))){return Ok(D(16.0));}
if c.truth(c.method(c.list(&[D(2.0),D(3.0),D(4.0),D(6.0),D(7.0),D(8.0)]),S("includes"),&[v_level_172.get()])?){return Ok(D(c.num(D(30.0))*c.num(D(c.num(v_level_172.get())-c.num(D(1.0))))));}
if c.truth(B(c.eq(v_level_172.get(),D(5.0)))){return Ok(D(128.0));}
if c.truth(B(c.eq(v_level_172.get(),D(9.0)))){return Ok(D(230.0));}
return Ok(D(255.0));
}
Ok(U)
}
// teevolutionDecodeDpiLightBrightness @ 431
fn v_teevolutionDecodeDpiLightBrightness_173(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_value_174=Cell::new(U);
store(&v_value_174,arg(args,0));
{

if c.truth({let left=B(!c.eq(v_value_174.get(),D(0.0)));if c.truth(left){B(c.eq(D(c.num(v_value_174.get())%c.num(D(30.0))),D(0.0)))}else{left}}){{
let v_level_175=Cell::new(U);
store(&v_level_175,c.add(D(c.num(v_value_174.get())/c.num(D(30.0))),D(1.0)));
if c.truth({let left={let left=c.method(c.global("Number"),S("isInteger"),&[v_level_175.get()])?;if c.truth(left){B(c.cmp(v_level_175.get(),D(2.0))>=0.0)}else{left}};if c.truth(left){B(c.cmp(v_level_175.get(),D(8.0))<=0.0)}else{left}}){return Ok(v_level_175.get());}
}}
if c.truth(B(c.eq(v_value_174.get(),D(16.0)))){return Ok(D(1.0));}
if c.truth(B(c.eq(v_value_174.get(),D(128.0)))){return Ok(D(5.0));}
if c.truth(B(c.eq(v_value_174.get(),D(230.0)))){return Ok(D(9.0));}
if c.truth(B(c.eq(v_value_174.get(),D(255.0)))){return Ok(D(10.0));}
return Ok(D(5.0));
}
Ok(U)
}
// teevolutionDecodeDpiLightMode @ 447
fn v_teevolutionDecodeDpiLightMode_176(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_mode_177=Cell::new(U);
let v_state_178=Cell::new(U);
store(&v_mode_177,arg(args,0));
store(&v_state_178,arg(args,1));
{

if c.truth(B(!c.eq(v_state_178.get(),D(1.0)))){return Ok(D(0.0));}
return Ok({if c.truth(B(c.eq(v_mode_177.get(),D(2.0)))){D(2.0)}else{D(1.0)}});
}
Ok(U)
}
// teevolutionEncodeSensorMode @ 452
fn v_teevolutionEncodeSensorMode_179(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_mode_180=Cell::new(U);
store(&v_mode_180,arg(args,0));
{

if c.truth(B(c.eq(v_mode_180.get(),S("High")))){return Ok(D(1.0));}
if c.truth(B(c.eq(v_mode_180.get(),S("Eco")))){return Ok(D(0.0));}
return Err(c.new_(c.global("Error"),&[S("Ultra sensor mode is enforced by the link and cannot be written.")])?);
}
Ok(U)
}
// teevolutionDecodeSensorModeStored @ 459
fn v_teevolutionDecodeSensorModeStored_181(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_value_182=Cell::new(U);
store(&v_value_182,arg(args,0));
{

return Ok({if c.truth(B(c.eq(v_value_182.get(),D(1.0)))){S("High")}else{S("Eco")}});
}
Ok(U)
}
// teevolutionSensorModeUi @ 466
fn v_teevolutionSensorModeUi_183(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_options_184=Cell::new(U);
store(&v_options_184,arg(args,0));
{
let v_storedValue_185=Cell::new(U);
store(&v_storedValue_185,{if c.truth(B(c.eq(c.get(v_options_184.get(),S("storedMode"))?,D(1.0)))){D(1.0)}else{D(0.0)}});
if c.truth({let left=B(c.eq(c.get(v_options_184.get(),S("connection"))?,S("Wired")));if !c.truth(left){c.get(v_options_184.get(),S("fps20k"))?}else{left}}){{

return Ok(c.obj(&[(S("mode"),S("Ultra")),
(S("editable"),B(false)),
(S("storedValue"),v_storedValue_185.get())]));
}}
if c.truth(B(c.cmp(c.get(v_options_184.get(),S("pollingRateHz"))?,D(2000.0))<0.0)){{

return Ok(c.obj(&[(S("mode"),{if c.truth(B(c.eq(v_storedValue_185.get(),D(1.0)))){S("High")}else{S("Eco")}}),
(S("editable"),B(true)),
(S("storedValue"),v_storedValue_185.get())]));
}}
if c.truth(B(c.eq(c.get(v_options_184.get(),S("pollingRateHz"))?,D(8000.0)))){{

return Ok(c.obj(&[(S("mode"),S("Ultra")),
(S("editable"),B(false)),
(S("storedValue"),v_storedValue_185.get())]));
}}
return Ok(c.obj(&[(S("mode"),S("Ultra")),
(S("editable"),B(false)),
(S("storedValue"),v_storedValue_185.get())]));
}
Ok(U)
}
// teevolutionLcdChecksum @ 484
fn v_teevolutionLcdChecksum_186(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_packet_187=Cell::new(U);
store(&v_packet_187,arg(args,0));
{
let v_sum_188=Cell::new(U);
if c.truth(B(c.cmp(c.get(v_packet_187.get(),S("length"))?,D(2.0))<0.0)){return Err(c.new_(c.global("Error"),&[S("Teevolution LCD packets need a checksum byte.")])?);}
store(&v_sum_188,D(0.0));
{let v_index_190=Cell::new(U);store(&v_index_190,D(0.0));'v_loop_189: while c.truth(B(c.cmp(v_index_190.get(),D(c.num(c.get(v_packet_187.get(),S("length"))?)-c.num(D(1.0))))<0.0)){c.step()?;'v_loop_189_next: {let _={let old=v_sum_188.get();let new=c.add(old,D((c.int(c.get(v_packet_187.get(),v_index_190.get())?)&c.int(D(255.0)))as f64));store(&v_sum_188,new);new};}let _={let old=v_index_190.get();let new=c.add(old,D(1.0));store(&v_index_190,new);new};}}
return Ok(D((c.int(D(c.num(D(85.0))-c.num(D((c.int(v_sum_188.get())&c.int(D(255.0)))as f64))))&c.int(D(255.0)))as f64));
}
Ok(U)
}
// teevolutionBuildLcdTimePacket @ 497
fn v_teevolutionBuildLcdTimePacket_191(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_now_192=Cell::new(U);
store(&v_now_192,arg(args,0));
{
let v_packet_193=Cell::new(U);
store(&v_packet_193,c.new_(c.global("Uint8Array"),&[c.load("m_teevolution_index",super::m_teevolution_index::init,"TEEVOLUTION_LCD_PACKET_LENGTH")?])?);
let _={let obj=v_packet_193.get();let key=D(0.0);c.set(obj,key,c.load("m_teevolution_index",super::m_teevolution_index::init,"TEEVOLUTION_LCD_REPORT_ID")?)?};
let _={let obj=v_packet_193.get();let key=D(1.0);c.set(obj,key,D((c.int(c.load("m_teevolution_index",super::m_teevolution_index::init,"TEEVOLUTION_LCD_SET_TIME")?)>>(c.int(D(8.0))&31))as f64))?};
let _={let obj=v_packet_193.get();let key=D(2.0);c.set(obj,key,D((c.int(c.load("m_teevolution_index",super::m_teevolution_index::init,"TEEVOLUTION_LCD_SET_TIME")?)&c.int(D(255.0)))as f64))?};
let _={let obj=v_packet_193.get();let key=D(3.0);c.set(obj,key,D((c.int(D((c.int(c.method(v_now_192.get(),S("getFullYear"),&[])?)>>(c.int(D(8.0))&31))as f64))&c.int(D(255.0)))as f64))?};
let _={let obj=v_packet_193.get();let key=D(4.0);c.set(obj,key,D((c.int(c.method(v_now_192.get(),S("getFullYear"),&[])?)&c.int(D(255.0)))as f64))?};
let _={let obj=v_packet_193.get();let key=D(5.0);c.set(obj,key,c.add(c.method(v_now_192.get(),S("getMonth"),&[])?,D(1.0)))?};
let _={let obj=v_packet_193.get();let key=D(6.0);c.set(obj,key,c.method(v_now_192.get(),S("getDate"),&[])?)?};
let _={let obj=v_packet_193.get();let key=D(7.0);c.set(obj,key,c.method(v_now_192.get(),S("getHours"),&[])?)?};
let _={let obj=v_packet_193.get();let key=D(8.0);c.set(obj,key,c.method(v_now_192.get(),S("getMinutes"),&[])?)?};
let _={let obj=v_packet_193.get();let key=D(9.0);c.set(obj,key,c.method(v_now_192.get(),S("getSeconds"),&[])?)?};
let _={let obj=v_packet_193.get();let key=D(10.0);c.set(obj,key,c.method(v_now_192.get(),S("getDay"),&[])?)?};
let _={let obj=v_packet_193.get();let key=D(c.num(c.load("m_teevolution_index",super::m_teevolution_index::init,"TEEVOLUTION_LCD_PACKET_LENGTH")?)-c.num(D(1.0)));c.set(obj,key,c.call(c.load("m_teevolution_index",super::m_teevolution_index::init,"teevolutionLcdChecksum")?,U,&[v_packet_193.get()])?)?};
return Ok(v_packet_193.get());
}
Ok(U)
}
// callback @ 116
fn v_callback_194(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_action_195=Cell::new(U);
store(&v_action_195,arg(args,0));
Ok(c.get(v_action_195.get(),S("label"))?)
}
// callback @ 124
fn v_callback_196(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_action_197=Cell::new(U);
store(&v_action_197,arg(args,0));
Ok(c.get(v_action_197.get(),S("label"))?)
}
// callback @ 123
fn v_callback_198(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_action_199=Cell::new(U);
store(&v_action_199,arg(args,0));
Ok(B(!c.eq(c.get(v_action_199.get(),S("cls"))?,c.get(c.load("m_teevolution_index",super::m_teevolution_index::init,"TEEVOLUTION_KEY_CLASS")?,S("tilt"))?)))
}
