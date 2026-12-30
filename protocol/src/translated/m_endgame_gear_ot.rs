// Native Rust port of @openmouse/protocol 0.92.0. AGPL-3.0-or-later. See tools/translate.mjs.
// endgame-gear/ot.js
use crate::*;
pub(super) fn init(c:&Ctx)->R{
let this=U;
c.define("m_endgame_gear_ot","otEncodeSetPasswdPacket",c.func(v_otEncodeSetPasswdPacket_1,false,None,&[]));
c.define("m_endgame_gear_ot","otExposedFeatures",c.func(v_otExposedFeatures_5,false,None,&[]));
c.define("m_endgame_gear_ot","readU16LE",c.func(v_readU16LE_8,false,None,&[]));
c.define("m_endgame_gear_ot","writeU16LE",c.func(v_writeU16LE_11,false,None,&[]));
c.define("m_endgame_gear_ot","readArray",c.func(v_readArray_15,false,None,&[]));
c.define("m_endgame_gear_ot","readU16Array",c.func(v_readU16Array_22,false,None,&[]));
c.define("m_endgame_gear_ot","otDecodeEffect",c.func(v_otDecodeEffect_29,false,None,&[]));
c.define("m_endgame_gear_ot","otEncodeEffect",c.func(v_otEncodeEffect_37,false,None,&[]));
c.define("m_endgame_gear_ot","otProfileBlocks",c.func(v_otProfileBlocks_79,false,None,&[]));
c.define("m_endgame_gear_ot","otEncodeProfilePacket",c.func(v_otEncodeProfilePacket_81,false,None,&[]));
c.define("m_endgame_gear_ot","otEncodeProfilePackets",c.func(v_otEncodeProfilePackets_91,false,None,&[]));
c.define("m_endgame_gear_ot","otReassembleEffect",c.func(v_otReassembleEffect_98,false,None,&[]));
c.define("m_endgame_gear_ot","otEncodeQueryPacket",c.func(v_otEncodeQueryPacket_108,false,None,&[]));
c.define("m_endgame_gear_ot","otParseWirelessTelemetry",c.func(v_otParseWirelessTelemetry_114,false,None,&[]));
c.define("m_endgame_gear_ot","otProfileForPid",c.func(v_otProfileForPid_120,false,None,&[]));
c.define("m_endgame_gear_ot","otCpiStep",c.func(v_otCpiStep_123,false,None,&[]));
c.define("m_endgame_gear_ot","otClampCpi",c.func(v_otClampCpi_125,false,None,&[]));
c.define("m_endgame_gear_ot","otIsValidCpi",c.func(v_otIsValidCpi_131,false,None,&[]));
c.define("m_endgame_gear_ot","otLodLabel",c.func(v_otLodLabel_134,false,None,&[]));
c.define("m_endgame_gear_ot","otLodRaw",c.func(v_otLodRaw_136,false,None,&[]));
c.define("m_endgame_gear_ot","otPollRateHz",c.func(v_otPollRateHz_138,false,None,&[]));
c.define("m_endgame_gear_ot","otDecodeButtonRemap",c.func(v_otDecodeButtonRemap_140,false,None,&[]));
c.define("m_endgame_gear_ot","otEncodeFirmwareSetup",c.func(v_otEncodeFirmwareSetup_144,false,None,&[]));
c.define("m_endgame_gear_ot","otEncodeFirmwarePacket",c.func(v_otEncodeFirmwarePacket_149,false,None,&[]));
c.define("m_endgame_gear_ot","otFirmwarePackets",c.func(v_otFirmwarePackets_155,false,None,&[]));
c.define("m_endgame_gear_ot","otEncodeFirmwareReset",c.func(v_otEncodeFirmwareReset_165,false,None,&[]));
c.define("m_endgame_gear_ot","otNormalizeFeatureReport",c.func(v_otNormalizeFeatureReport_172,false,None,&[]));
c.define("m_endgame_gear_ot","OT_VENDOR_ID",D(13159.0));
c.define("m_endgame_gear_ot","OT_DEVICE_PROFILES",c.new_(c.global("Map"),&[c.literal("[[6403,{\"pid\":6403,\"name\":\"Endgame Gear XM1r\",\"sensorFamily\":\"paw3370\",\"maxCpi\":19000,\"hasRgbEffect\":false,\"wireless\":false}],[6406,{\"pid\":6406,\"name\":\"Endgame Gear OP1\",\"sensorFamily\":\"paw3395\",\"maxCpi\":26000,\"hasRgbEffect\":false,\"wireless\":false}],[6405,{\"pid\":6405,\"name\":\"Endgame Gear OP1 RGB\",\"sensorFamily\":\"paw3395\",\"maxCpi\":26000,\"hasRgbEffect\":true,\"wireless\":false}]]")?])?);
c.define("m_endgame_gear_ot","OT_UNMAPPED_WIRELESS_PID",D(6416.0));
c.define("m_endgame_gear_ot","OT_COMTYPE",c.literal("{\"light\":1,\"queryLight\":2,\"mouse\":3,\"queryMouse\":4,\"keyboard\":5,\"queryKeyboard\":6,\"lcd\":7,\"firmwareDlSetup\":8,\"firmwareDataPacket\":9,\"macroDlSetup\":10,\"macroDataPacket\":11,\"activateProfile\":12,\"queryProfile\":13,\"setMacroKey\":14,\"queryMacroKey\":15,\"setDefaultExePage\":16,\"queryFirmwareVersion\":17,\"resetFirmware\":18,\"setPasswd\":19,\"ack\":20,\"response\":21,\"writeFlash\":22,\"setName\":23,\"exePathSetup\":24,\"exePathDataPacket\":25,\"queryName\":26,\"queryExePathSetup\":27,\"queryExePathDataPacket\":28,\"setSerialTime\":29,\"querySerialTime\":30,\"queryMacroSetup\":31,\"queryMacroDataPacket\":32,\"queryNameSetup\":33,\"nameSetup\":34,\"clearFlash\":35,\"saveSettings\":36,\"resetMouse\":37,\"closeMouse\":38,\"queryMemoryData\":39,\"setLedEffect\":40,\"queryScanData\":41,\"queryMeasurementData\":42,\"setLedGain\":43,\"setBackgroundEffect\":44,\"setSynchronizeLedStart\":45,\"getSupporters\":46,\"getInfo\":47,\"firmwareUpgrade\":48,\"firmwareSetup\":49,\"firmwareUpload\":50,\"queryProfileData\":51,\"setProfileData\":52,\"queryAnalogData\":53}")?);
c.define("m_endgame_gear_ot","OT_REPORT_ID",D(0.0));
c.define("m_endgame_gear_ot","OT_PACKET_SIZE",D(64.0));
c.define("m_endgame_gear_ot","OT_COMTYPE_OFFSET",D(1.0));
c.define("m_endgame_gear_ot","OT_PACKET_ID_OFFSET",D(2.0));
c.define("m_endgame_gear_ot","OT_PAYLOAD_INDEX",D(3.0));
c.define("m_endgame_gear_ot","OT_PAYLOAD_SIZE",D(c.num(c.load("m_endgame_gear_ot",super::m_endgame_gear_ot::init,"OT_PACKET_SIZE")?)-c.num(c.load("m_endgame_gear_ot",super::m_endgame_gear_ot::init,"OT_PAYLOAD_INDEX")?)));
c.define("m_endgame_gear_ot","OT_FW_CHUNK_SIZE",D(57.0));
c.define("m_endgame_gear_ot","OT_WRITE_RETRIES",D(10.0));
c.define("m_endgame_gear_ot","OT_READ_RETRIES",D(10.0));
c.define("m_endgame_gear_ot","OT_USAGE_PAGE",D(65441.0));
c.define("m_endgame_gear_ot","OT_USAGE",D(165.0));
c.define("m_endgame_gear_ot","OT_PASSWORD",S("GEGJGYIKDCGBE9DWDKB27EAA7K9Z5J1P"));
c.define("m_endgame_gear_ot","OT_PASSWORD_LENGTH",D(32.0));
c.define("m_endgame_gear_ot","OT_PROFILE_BLOCK",c.obj(&[(S("main"),D(0.0)),
(S("keyboard"),D(1.0)),
(S("name"),D(2.0)),
(S("cpiY"),D(3.0)),
(S("wireless"),D(4.0)),
(S("rgb"),D(6.0))]));
c.define("m_endgame_gear_ot","OT_EFFECT_SIZE",D(118.0));
c.define("m_endgame_gear_ot","OT_EFFECT_OFFSETS",c.literal("{\"transferFlags\":0,\"profileIndex\":1,\"activeProfile\":2,\"maxProfile\":3,\"cpi\":4,\"profileFlags\":12,\"cpiIndex\":16,\"pollrateIndex\":17,\"pollRates\":18,\"sensitivityX\":21,\"sensitivityY\":22,\"dcuThreshold\":23,\"acceleration\":24,\"angleSnap\":25,\"jitterCorrection\":26,\"red\":27,\"green\":31,\"blue\":35,\"buttonRemap\":39,\"lcdBrightness\":46,\"lcdContrast\":47,\"winPointerSpeed\":48,\"winSpare\":49,\"hidUsage\":50,\"modifier\":64,\"profileName\":71,\"cpiY\":103,\"wirelessMode\":111,\"rgbMode\":112,\"rgbRed\":113,\"rgbGreen\":114,\"rgbBlue\":115,\"rgbBrightness\":116,\"rgbSpeed\":117}")?);
c.define("m_endgame_gear_ot","OT_CPI_COUNT",D(4.0));
c.define("m_endgame_gear_ot","OT_POLL_RATE_COUNT",D(3.0));
c.define("m_endgame_gear_ot","OT_CPI_LED_COUNT",D(4.0));
c.define("m_endgame_gear_ot","OT_BUTTON_COUNT",D(7.0));
c.define("m_endgame_gear_ot","OT_KEY_SLOTS",D(7.0));
c.define("m_endgame_gear_ot","OT_PROFILE_NAME_BYTES",D(32.0));
c.define("m_endgame_gear_ot","OT_MAX_PROFILES",D(5.0));
c.define("m_endgame_gear_ot","OT_POLL_RATE_HZ",c.new_(c.global("Map"),&[c.list(&[c.list(&[D(0.0),D(1000.0)]),c.list(&[D(1.0),D(500.0)]),c.list(&[D(2.0),D(250.0)]),c.list(&[D(3.0),D(125.0)])])])?);
c.define("m_endgame_gear_ot","OT_POLLING_RATES",c.list(&[D(125.0),D(250.0),D(500.0),D(1000.0)]));
c.define("m_endgame_gear_ot","OT_PROFILE_FLAG",c.obj(&[(S("angleSnapping"),D((c.int(D(1.0))<<(c.int(D(3.0))&31))as f64)),
(S("motionSyncSmooth"),D((c.int(D(1.0))<<(c.int(D(5.0))&31))as f64)),
(S("rippleControl"),D((c.int(D(1.0))<<(c.int(D(6.0))&31))as f64)),
(S("rgbEnabled"),D((c.int(D(1.0))<<(c.int(D(12.0))&31))as f64)),
(S("motionSyncResponsive"),D((c.int(D(1.0))<<(c.int(D(14.0))&31))as f64)),
(S("slamClickFilter"),D((c.int(D(1.0))<<(c.int(D(15.0))&31))as f64))]));
c.define("m_endgame_gear_ot","OT_CPI_EVENT",c.obj(&[(S("loop"),D(10.0)),
(S("plus"),D(11.0)),
(S("minus"),D(12.0)),
(S("custom"),D(13.0))]));
c.define("m_endgame_gear_ot","OT_RESET_MAGIC",c.list(&[D(11.0),D(173.0),D(240.0),D(13.0),D(240.0),D(13.0),D(186.0),D(208.0)]));
Ok(U)
}
// otEncodeSetPasswdPacket @ 116
fn v_otEncodeSetPasswdPacket_1(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_out_2=Cell::new(U);
store(&v_out_2,c.new_(c.global("Uint8Array"),&[c.load("m_endgame_gear_ot",super::m_endgame_gear_ot::init,"OT_PACKET_SIZE")?])?);
let _={let obj=v_out_2.get();let key=c.load("m_endgame_gear_ot",super::m_endgame_gear_ot::init,"OT_COMTYPE_OFFSET")?;c.set(obj,key,c.get(c.load("m_endgame_gear_ot",super::m_endgame_gear_ot::init,"OT_COMTYPE")?,S("setPasswd"))?)?};
let _={let obj=v_out_2.get();let key=c.load("m_endgame_gear_ot",super::m_endgame_gear_ot::init,"OT_PACKET_ID_OFFSET")?;c.set(obj,key,D(0.0))?};
{let v_index_4=Cell::new(U);store(&v_index_4,D(0.0));'v_loop_3: while c.truth(B(c.cmp(v_index_4.get(),c.load("m_endgame_gear_ot",super::m_endgame_gear_ot::init,"OT_PASSWORD_LENGTH")?)<0.0)){c.step()?;'v_loop_3_next: {{

let _={let obj=v_out_2.get();let key=c.add(c.load("m_endgame_gear_ot",super::m_endgame_gear_ot::init,"OT_PAYLOAD_INDEX")?,v_index_4.get());c.set(obj,key,c.method(c.load("m_endgame_gear_ot",super::m_endgame_gear_ot::init,"OT_PASSWORD")?,S("charCodeAt"),&[v_index_4.get()])?)?};
}}let _={let old=v_index_4.get();let new=c.add(old,D(1.0));store(&v_index_4,new);new};}}
return Ok(v_out_2.get());
}
Ok(U)
}
// otExposedFeatures @ 186
fn v_otExposedFeatures_5(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_profile_6=Cell::new(U);
store(&v_profile_6,arg(args,0));
{
let v_features_7=Cell::new(U);
store(&v_features_7,c.literal("[\"profiles\",\"dpi-stages\",\"polling-rate\",\"lift-off-distance\",\"angle-snapping\",\"ripple-control\",\"slamclick-filter\",\"motion-sync\",\"sensitivity\",\"acceleration\",\"jitter-correction\",\"led-stages\",\"button-mapping\",\"battery-telemetry\",\"firmware-query\",\"firmware-flash\",\"firmware-reset\"]")?);
if c.truth(c.get(v_profile_6.get(),S("hasRgbEffect"))?){let _=c.method(v_features_7.get(),S("push"),&[S("rgb-effect")])?;}
return Ok(v_features_7.get());
}
Ok(U)
}
// readU16LE @ 229
fn v_readU16LE_8(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_bytes_9=Cell::new(U);
let v_offset_10=Cell::new(U);
store(&v_bytes_9,arg(args,0));
store(&v_offset_10,arg(args,1));
{

return Ok(D((c.int({let left=c.get(v_bytes_9.get(),v_offset_10.get())?;if left.nil(){D(0.0)}else{left}})|c.int(D((c.int({let left=c.get(v_bytes_9.get(),c.add(v_offset_10.get(),D(1.0)))?;if left.nil(){D(0.0)}else{left}})<<(c.int(D(8.0))&31))as f64)))as f64));
}
Ok(U)
}
// writeU16LE @ 232
fn v_writeU16LE_11(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_bytes_12=Cell::new(U);
let v_offset_13=Cell::new(U);
let v_value_14=Cell::new(U);
store(&v_bytes_12,arg(args,0));
store(&v_offset_13,arg(args,1));
store(&v_value_14,arg(args,2));
{

let _={let obj=v_bytes_12.get();let key=v_offset_13.get();c.set(obj,key,D((c.int(v_value_14.get())&c.int(D(255.0)))as f64))?};
let _={let obj=v_bytes_12.get();let key=c.add(v_offset_13.get(),D(1.0));c.set(obj,key,D((c.int(D((c.int(v_value_14.get())>>(c.int(D(8.0))&31))as f64))&c.int(D(255.0)))as f64))?};
}
Ok(U)
}
// callback @ 237
fn v_callback_19(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_bytes_16=caps[0];
let v_offset_17=caps[1];
let v___20=Cell::new(U);
let v_i_21=Cell::new(U);
store(&v___20,arg(args,0));
store(&v_i_21,arg(args,1));
Ok({let left=c.get(c.val(v_bytes_16),c.add(c.val(v_offset_17),v_i_21.get()))?;if left.nil(){D(0.0)}else{left}})
}
// readArray @ 236
fn v_readArray_15(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_bytes_16=c.slot(U);
let v_offset_17=c.slot(U);
let v_count_18=Cell::new(U);
c.assign(v_bytes_16,arg(args,0));
c.assign(v_offset_17,arg(args,1));
store(&v_count_18,arg(args,2));
{

return Ok(c.method(c.global("Array"),S("from"),&[c.obj(&[(S("length"),v_count_18.get())]),c.func(v_callback_19,false,Some(this),&[v_bytes_16,v_offset_17])])?);
}
Ok(U)
}
// callback @ 240
fn v_callback_26(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_bytes_23=caps[0];
let v_offset_24=caps[1];
let v___27=Cell::new(U);
let v_i_28=Cell::new(U);
store(&v___27,arg(args,0));
store(&v_i_28,arg(args,1));
Ok(c.call(c.load("m_endgame_gear_ot",super::m_endgame_gear_ot::init,"readU16LE")?,U,&[c.val(v_bytes_23),c.add(c.val(v_offset_24),D(c.num(v_i_28.get())*c.num(D(2.0))))])?)
}
// readU16Array @ 239
fn v_readU16Array_22(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_bytes_23=c.slot(U);
let v_offset_24=c.slot(U);
let v_count_25=Cell::new(U);
c.assign(v_bytes_23,arg(args,0));
c.assign(v_offset_24,arg(args,1));
store(&v_count_25,arg(args,2));
{

return Ok(c.method(c.global("Array"),S("from"),&[c.obj(&[(S("length"),v_count_25.get())]),c.func(v_callback_26,false,Some(this),&[v_bytes_23,v_offset_24])])?);
}
Ok(U)
}
// otDecodeEffect @ 243
fn v_otDecodeEffect_29(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_bytes_30=Cell::new(U);
store(&v_bytes_30,arg(args,0));
{
let v_o_31=Cell::new(U);
let v_nameBytes_32=Cell::new(U);
let v_name_33=Cell::new(U);
store(&v_o_31,c.load("m_endgame_gear_ot",super::m_endgame_gear_ot::init,"OT_EFFECT_OFFSETS")?);
store(&v_nameBytes_32,c.method(v_bytes_30.get(),S("subarray"),&[c.get(v_o_31.get(),S("profileName"))?,c.add(c.get(v_o_31.get(),S("profileName"))?,c.load("m_endgame_gear_ot",super::m_endgame_gear_ot::init,"OT_PROFILE_NAME_BYTES")?)])?);
store(&v_name_33,S(""));
{let v_i_35=Cell::new(U);store(&v_i_35,D(0.0));'v_loop_34: while c.truth(B(c.cmp(c.add(v_i_35.get(),D(1.0)),c.get(v_nameBytes_32.get(),S("length"))?)<0.0)){c.step()?;'v_loop_34_next: {{
let v_code_36=Cell::new(U);
store(&v_code_36,D((c.int(c.get(v_nameBytes_32.get(),v_i_35.get())?)|c.int(D((c.int(c.get(v_nameBytes_32.get(),c.add(v_i_35.get(),D(1.0)))?)<<(c.int(D(8.0))&31))as f64)))as f64));
if c.truth(B(c.eq(v_code_36.get(),D(0.0)))){break 'v_loop_34;}
let _={let old=v_name_33.get();let new=c.add(old,c.method(c.global("String"),S("fromCharCode"),&[v_code_36.get()])?);store(&v_name_33,new);new};
}}let _={let old=v_i_35.get();let new=c.add(old,D(2.0));store(&v_i_35,new);new};}}
return Ok(c.obj(&[(S("transferFlags"),{let left=c.get(v_bytes_30.get(),c.get(v_o_31.get(),S("transferFlags"))?)?;if left.nil(){D(0.0)}else{left}}),
(S("profileIndex"),{let left=c.get(v_bytes_30.get(),c.get(v_o_31.get(),S("profileIndex"))?)?;if left.nil(){D(0.0)}else{left}}),
(S("activeProfile"),{let left=c.get(v_bytes_30.get(),c.get(v_o_31.get(),S("activeProfile"))?)?;if left.nil(){D(0.0)}else{left}}),
(S("maxProfile"),{let left=c.get(v_bytes_30.get(),c.get(v_o_31.get(),S("maxProfile"))?)?;if left.nil(){D(0.0)}else{left}}),
(S("cpi"),c.call(c.load("m_endgame_gear_ot",super::m_endgame_gear_ot::init,"readU16Array")?,U,&[v_bytes_30.get(),c.get(v_o_31.get(),S("cpi"))?,c.load("m_endgame_gear_ot",super::m_endgame_gear_ot::init,"OT_CPI_COUNT")?])?),
(S("profileFlags"),D((c.int(D((c.int(c.call(c.load("m_endgame_gear_ot",super::m_endgame_gear_ot::init,"readU16LE")?,U,&[v_bytes_30.get(),c.get(v_o_31.get(),S("profileFlags"))?])?)|c.int(D((c.int({let left=c.get(v_bytes_30.get(),c.add(c.get(v_o_31.get(),S("profileFlags"))?,D(2.0)))?;if left.nil(){D(0.0)}else{left}})<<(c.int(D(16.0))&31))as f64)))as f64))|c.int(D((c.int({let left=c.get(v_bytes_30.get(),c.add(c.get(v_o_31.get(),S("profileFlags"))?,D(3.0)))?;if left.nil(){D(0.0)}else{left}})<<(c.int(D(24.0))&31))as f64)))as f64)),
(S("cpiIndex"),{let left=c.get(v_bytes_30.get(),c.get(v_o_31.get(),S("cpiIndex"))?)?;if left.nil(){D(0.0)}else{left}}),
(S("pollrateIndex"),{let left=c.get(v_bytes_30.get(),c.get(v_o_31.get(),S("pollrateIndex"))?)?;if left.nil(){D(0.0)}else{left}}),
(S("pollRates"),c.call(c.load("m_endgame_gear_ot",super::m_endgame_gear_ot::init,"readArray")?,U,&[v_bytes_30.get(),c.get(v_o_31.get(),S("pollRates"))?,c.load("m_endgame_gear_ot",super::m_endgame_gear_ot::init,"OT_POLL_RATE_COUNT")?])?),
(S("sensitivityX"),{let left=c.get(v_bytes_30.get(),c.get(v_o_31.get(),S("sensitivityX"))?)?;if left.nil(){D(0.0)}else{left}}),
(S("sensitivityY"),{let left=c.get(v_bytes_30.get(),c.get(v_o_31.get(),S("sensitivityY"))?)?;if left.nil(){D(0.0)}else{left}}),
(S("dcuThreshold"),{let left=c.get(v_bytes_30.get(),c.get(v_o_31.get(),S("dcuThreshold"))?)?;if left.nil(){D(0.0)}else{left}}),
(S("acceleration"),{let left=c.get(v_bytes_30.get(),c.get(v_o_31.get(),S("acceleration"))?)?;if left.nil(){D(0.0)}else{left}}),
(S("angleSnap"),{let left=c.get(v_bytes_30.get(),c.get(v_o_31.get(),S("angleSnap"))?)?;if left.nil(){D(0.0)}else{left}}),
(S("jitterCorrection"),{let left=c.get(v_bytes_30.get(),c.get(v_o_31.get(),S("jitterCorrection"))?)?;if left.nil(){D(0.0)}else{left}}),
(S("red"),c.call(c.load("m_endgame_gear_ot",super::m_endgame_gear_ot::init,"readArray")?,U,&[v_bytes_30.get(),c.get(v_o_31.get(),S("red"))?,c.load("m_endgame_gear_ot",super::m_endgame_gear_ot::init,"OT_CPI_LED_COUNT")?])?),
(S("green"),c.call(c.load("m_endgame_gear_ot",super::m_endgame_gear_ot::init,"readArray")?,U,&[v_bytes_30.get(),c.get(v_o_31.get(),S("green"))?,c.load("m_endgame_gear_ot",super::m_endgame_gear_ot::init,"OT_CPI_LED_COUNT")?])?),
(S("blue"),c.call(c.load("m_endgame_gear_ot",super::m_endgame_gear_ot::init,"readArray")?,U,&[v_bytes_30.get(),c.get(v_o_31.get(),S("blue"))?,c.load("m_endgame_gear_ot",super::m_endgame_gear_ot::init,"OT_CPI_LED_COUNT")?])?),
(S("buttonRemap"),c.call(c.load("m_endgame_gear_ot",super::m_endgame_gear_ot::init,"readArray")?,U,&[v_bytes_30.get(),c.get(v_o_31.get(),S("buttonRemap"))?,c.load("m_endgame_gear_ot",super::m_endgame_gear_ot::init,"OT_BUTTON_COUNT")?])?),
(S("lcdBrightness"),{let left=c.get(v_bytes_30.get(),c.get(v_o_31.get(),S("lcdBrightness"))?)?;if left.nil(){D(0.0)}else{left}}),
(S("lcdContrast"),{let left=c.get(v_bytes_30.get(),c.get(v_o_31.get(),S("lcdContrast"))?)?;if left.nil(){D(0.0)}else{left}}),
(S("winPointerSpeed"),{let left=c.get(v_bytes_30.get(),c.get(v_o_31.get(),S("winPointerSpeed"))?)?;if left.nil(){D(0.0)}else{left}}),
(S("winSpare"),{let left=c.get(v_bytes_30.get(),c.get(v_o_31.get(),S("winSpare"))?)?;if left.nil(){D(0.0)}else{left}}),
(S("hidUsage"),c.call(c.load("m_endgame_gear_ot",super::m_endgame_gear_ot::init,"readU16Array")?,U,&[v_bytes_30.get(),c.get(v_o_31.get(),S("hidUsage"))?,c.load("m_endgame_gear_ot",super::m_endgame_gear_ot::init,"OT_KEY_SLOTS")?])?),
(S("modifier"),c.call(c.load("m_endgame_gear_ot",super::m_endgame_gear_ot::init,"readArray")?,U,&[v_bytes_30.get(),c.get(v_o_31.get(),S("modifier"))?,c.load("m_endgame_gear_ot",super::m_endgame_gear_ot::init,"OT_KEY_SLOTS")?])?),
(S("profileName"),v_name_33.get()),
(S("cpiY"),c.call(c.load("m_endgame_gear_ot",super::m_endgame_gear_ot::init,"readU16Array")?,U,&[v_bytes_30.get(),c.get(v_o_31.get(),S("cpiY"))?,c.load("m_endgame_gear_ot",super::m_endgame_gear_ot::init,"OT_CPI_COUNT")?])?),
(S("wirelessMode"),{let left=c.get(v_bytes_30.get(),c.get(v_o_31.get(),S("wirelessMode"))?)?;if left.nil(){D(0.0)}else{left}}),
(S("rgbMode"),{let left=c.get(v_bytes_30.get(),c.get(v_o_31.get(),S("rgbMode"))?)?;if left.nil(){D(0.0)}else{left}}),
(S("rgbRed"),{let left=c.get(v_bytes_30.get(),c.get(v_o_31.get(),S("rgbRed"))?)?;if left.nil(){D(0.0)}else{left}}),
(S("rgbGreen"),{let left=c.get(v_bytes_30.get(),c.get(v_o_31.get(),S("rgbGreen"))?)?;if left.nil(){D(0.0)}else{left}}),
(S("rgbBlue"),{let left=c.get(v_bytes_30.get(),c.get(v_o_31.get(),S("rgbBlue"))?)?;if left.nil(){D(0.0)}else{left}}),
(S("rgbBrightness"),{let left=c.get(v_bytes_30.get(),c.get(v_o_31.get(),S("rgbBrightness"))?)?;if left.nil(){D(0.0)}else{left}}),
(S("rgbSpeed"),{let left=c.get(v_bytes_30.get(),c.get(v_o_31.get(),S("rgbSpeed"))?)?;if left.nil(){D(0.0)}else{left}})]));
}
Ok(U)
}
// callback @ 296
fn v_callback_46(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_values_44=caps[0];
let v___47=Cell::new(U);
let v_i_48=Cell::new(U);
store(&v___47,arg(args,0));
store(&v_i_48,arg(args,1));
Ok({let left=c.get(c.val(v_values_44),v_i_48.get())?;if left.nil(){D(0.0)}else{left}})
}
// callback @ 296
fn v_callback_43(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_values_44=c.slot(U);
let v_count_45=Cell::new(U);
c.assign(v_values_44,arg(args,0));
store(&v_count_45,arg(args,1));
Ok(c.method(c.global("Array"),S("from"),&[c.obj(&[(S("length"),v_count_45.get())]),c.func(v_callback_46,false,Some(this),&[v_values_44])])?)
}
// callback @ 301
fn v_callback_49(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_out_40=caps[0];
let v_o_39=caps[1];
let v_v_50=Cell::new(U);
let v_i_51=Cell::new(U);
store(&v_v_50,arg(args,0));
store(&v_i_51,arg(args,1));
Ok(c.call(c.load("m_endgame_gear_ot",super::m_endgame_gear_ot::init,"writeU16LE")?,U,&[c.val(v_out_40),c.add(c.get(c.val(v_o_39),S("cpi"))?,D(c.num(v_i_51.get())*c.num(D(2.0)))),v_v_50.get()])?)
}
// callback @ 309
fn v_callback_52(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_out_40=caps[0];
let v_o_39=caps[1];
let v_v_53=Cell::new(U);
let v_i_54=Cell::new(U);
store(&v_v_53,arg(args,0));
store(&v_i_54,arg(args,1));
{

let _={let obj=c.val(v_out_40);let key=c.add(c.get(c.val(v_o_39),S("pollRates"))?,v_i_54.get());c.set(obj,key,D((c.int(v_v_53.get())&c.int(D(255.0)))as f64))?};
}
Ok(U)
}
// callback @ 316
fn v_callback_55(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_out_40=caps[0];
let v_o_39=caps[1];
let v_v_56=Cell::new(U);
let v_i_57=Cell::new(U);
store(&v_v_56,arg(args,0));
store(&v_i_57,arg(args,1));
{

let _={let obj=c.val(v_out_40);let key=c.add(c.get(c.val(v_o_39),S("red"))?,v_i_57.get());c.set(obj,key,D((c.int(v_v_56.get())&c.int(D(255.0)))as f64))?};
}
Ok(U)
}
// callback @ 317
fn v_callback_58(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_out_40=caps[0];
let v_o_39=caps[1];
let v_v_59=Cell::new(U);
let v_i_60=Cell::new(U);
store(&v_v_59,arg(args,0));
store(&v_i_60,arg(args,1));
{

let _={let obj=c.val(v_out_40);let key=c.add(c.get(c.val(v_o_39),S("green"))?,v_i_60.get());c.set(obj,key,D((c.int(v_v_59.get())&c.int(D(255.0)))as f64))?};
}
Ok(U)
}
// callback @ 318
fn v_callback_61(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_out_40=caps[0];
let v_o_39=caps[1];
let v_v_62=Cell::new(U);
let v_i_63=Cell::new(U);
store(&v_v_62,arg(args,0));
store(&v_i_63,arg(args,1));
{

let _={let obj=c.val(v_out_40);let key=c.add(c.get(c.val(v_o_39),S("blue"))?,v_i_63.get());c.set(obj,key,D((c.int(v_v_62.get())&c.int(D(255.0)))as f64))?};
}
Ok(U)
}
// callback @ 319
fn v_callback_64(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_out_40=caps[0];
let v_o_39=caps[1];
let v_v_65=Cell::new(U);
let v_i_66=Cell::new(U);
store(&v_v_65,arg(args,0));
store(&v_i_66,arg(args,1));
{

let _={let obj=c.val(v_out_40);let key=c.add(c.get(c.val(v_o_39),S("buttonRemap"))?,v_i_66.get());c.set(obj,key,D((c.int(v_v_65.get())&c.int(D(255.0)))as f64))?};
}
Ok(U)
}
// callback @ 324
fn v_callback_67(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_out_40=caps[0];
let v_o_39=caps[1];
let v_v_68=Cell::new(U);
let v_i_69=Cell::new(U);
store(&v_v_68,arg(args,0));
store(&v_i_69,arg(args,1));
Ok(c.call(c.load("m_endgame_gear_ot",super::m_endgame_gear_ot::init,"writeU16LE")?,U,&[c.val(v_out_40),c.add(c.get(c.val(v_o_39),S("hidUsage"))?,D(c.num(v_i_69.get())*c.num(D(2.0)))),v_v_68.get()])?)
}
// callback @ 325
fn v_callback_70(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_out_40=caps[0];
let v_o_39=caps[1];
let v_v_71=Cell::new(U);
let v_i_72=Cell::new(U);
store(&v_v_71,arg(args,0));
store(&v_i_72,arg(args,1));
{

let _={let obj=c.val(v_out_40);let key=c.add(c.get(c.val(v_o_39),S("modifier"))?,v_i_72.get());c.set(obj,key,D((c.int(v_v_71.get())&c.int(D(255.0)))as f64))?};
}
Ok(U)
}
// callback @ 331
fn v_callback_76(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_out_40=caps[0];
let v_o_39=caps[1];
let v_v_77=Cell::new(U);
let v_i_78=Cell::new(U);
store(&v_v_77,arg(args,0));
store(&v_i_78,arg(args,1));
Ok(c.call(c.load("m_endgame_gear_ot",super::m_endgame_gear_ot::init,"writeU16LE")?,U,&[c.val(v_out_40),c.add(c.get(c.val(v_o_39),S("cpiY"))?,D(c.num(v_i_78.get())*c.num(D(2.0)))),v_v_77.get()])?)
}
// otEncodeEffect @ 293
fn v_otEncodeEffect_37(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_effect_38=Cell::new(U);
store(&v_effect_38,arg(args,0));
{
let v_o_39=c.slot(U);
let v_out_40=c.slot(U);
let v_take_41=Cell::new(U);
let v_flags_42=Cell::new(U);
c.assign(v_o_39,c.load("m_endgame_gear_ot",super::m_endgame_gear_ot::init,"OT_EFFECT_OFFSETS")?);
c.assign(v_out_40,c.new_(c.global("Uint8Array"),&[c.load("m_endgame_gear_ot",super::m_endgame_gear_ot::init,"OT_EFFECT_SIZE")?])?);
store(&v_take_41,c.func(v_callback_43,false,Some(this),&[]));
let _={let obj=c.val(v_out_40);let key=c.get(c.val(v_o_39),S("transferFlags"))?;c.set(obj,key,D((c.int(c.get(v_effect_38.get(),S("transferFlags"))?)&c.int(D(255.0)))as f64))?};
let _={let obj=c.val(v_out_40);let key=c.get(c.val(v_o_39),S("profileIndex"))?;c.set(obj,key,D((c.int(c.get(v_effect_38.get(),S("profileIndex"))?)&c.int(D(255.0)))as f64))?};
let _={let obj=c.val(v_out_40);let key=c.get(c.val(v_o_39),S("activeProfile"))?;c.set(obj,key,D((c.int(c.get(v_effect_38.get(),S("activeProfile"))?)&c.int(D(255.0)))as f64))?};
let _={let obj=c.val(v_out_40);let key=c.get(c.val(v_o_39),S("maxProfile"))?;c.set(obj,key,D((c.int(c.get(v_effect_38.get(),S("maxProfile"))?)&c.int(D(255.0)))as f64))?};
let _=c.method(c.call(v_take_41.get(),U,&[c.get(v_effect_38.get(),S("cpi"))?,c.load("m_endgame_gear_ot",super::m_endgame_gear_ot::init,"OT_CPI_COUNT")?])?,S("forEach"),&[c.func(v_callback_49,false,Some(this),&[v_out_40,v_o_39])])?;
store(&v_flags_42,D(((c.int(c.get(v_effect_38.get(),S("profileFlags"))?)as u32)>>(c.int(D(0.0))&31))as f64));
let _={let obj=c.val(v_out_40);let key=c.get(c.val(v_o_39),S("profileFlags"))?;c.set(obj,key,D((c.int(v_flags_42.get())&c.int(D(255.0)))as f64))?};
let _={let obj=c.val(v_out_40);let key=c.add(c.get(c.val(v_o_39),S("profileFlags"))?,D(1.0));c.set(obj,key,D((c.int(D((c.int(v_flags_42.get())>>(c.int(D(8.0))&31))as f64))&c.int(D(255.0)))as f64))?};
let _={let obj=c.val(v_out_40);let key=c.add(c.get(c.val(v_o_39),S("profileFlags"))?,D(2.0));c.set(obj,key,D((c.int(D((c.int(v_flags_42.get())>>(c.int(D(16.0))&31))as f64))&c.int(D(255.0)))as f64))?};
let _={let obj=c.val(v_out_40);let key=c.add(c.get(c.val(v_o_39),S("profileFlags"))?,D(3.0));c.set(obj,key,D((c.int(D((c.int(v_flags_42.get())>>(c.int(D(24.0))&31))as f64))&c.int(D(255.0)))as f64))?};
let _={let obj=c.val(v_out_40);let key=c.get(c.val(v_o_39),S("cpiIndex"))?;c.set(obj,key,D((c.int(c.get(v_effect_38.get(),S("cpiIndex"))?)&c.int(D(255.0)))as f64))?};
let _={let obj=c.val(v_out_40);let key=c.get(c.val(v_o_39),S("pollrateIndex"))?;c.set(obj,key,D((c.int(c.get(v_effect_38.get(),S("pollrateIndex"))?)&c.int(D(255.0)))as f64))?};
let _=c.method(c.call(v_take_41.get(),U,&[c.get(v_effect_38.get(),S("pollRates"))?,c.load("m_endgame_gear_ot",super::m_endgame_gear_ot::init,"OT_POLL_RATE_COUNT")?])?,S("forEach"),&[c.func(v_callback_52,false,Some(this),&[v_out_40,v_o_39])])?;
let _={let obj=c.val(v_out_40);let key=c.get(c.val(v_o_39),S("sensitivityX"))?;c.set(obj,key,D((c.int(c.get(v_effect_38.get(),S("sensitivityX"))?)&c.int(D(255.0)))as f64))?};
let _={let obj=c.val(v_out_40);let key=c.get(c.val(v_o_39),S("sensitivityY"))?;c.set(obj,key,D((c.int(c.get(v_effect_38.get(),S("sensitivityY"))?)&c.int(D(255.0)))as f64))?};
let _={let obj=c.val(v_out_40);let key=c.get(c.val(v_o_39),S("dcuThreshold"))?;c.set(obj,key,D((c.int(c.get(v_effect_38.get(),S("dcuThreshold"))?)&c.int(D(255.0)))as f64))?};
let _={let obj=c.val(v_out_40);let key=c.get(c.val(v_o_39),S("acceleration"))?;c.set(obj,key,D((c.int(c.get(v_effect_38.get(),S("acceleration"))?)&c.int(D(255.0)))as f64))?};
let _={let obj=c.val(v_out_40);let key=c.get(c.val(v_o_39),S("angleSnap"))?;c.set(obj,key,D((c.int(c.get(v_effect_38.get(),S("angleSnap"))?)&c.int(D(255.0)))as f64))?};
let _={let obj=c.val(v_out_40);let key=c.get(c.val(v_o_39),S("jitterCorrection"))?;c.set(obj,key,D((c.int(c.get(v_effect_38.get(),S("jitterCorrection"))?)&c.int(D(255.0)))as f64))?};
let _=c.method(c.call(v_take_41.get(),U,&[c.get(v_effect_38.get(),S("red"))?,c.load("m_endgame_gear_ot",super::m_endgame_gear_ot::init,"OT_CPI_LED_COUNT")?])?,S("forEach"),&[c.func(v_callback_55,false,Some(this),&[v_out_40,v_o_39])])?;
let _=c.method(c.call(v_take_41.get(),U,&[c.get(v_effect_38.get(),S("green"))?,c.load("m_endgame_gear_ot",super::m_endgame_gear_ot::init,"OT_CPI_LED_COUNT")?])?,S("forEach"),&[c.func(v_callback_58,false,Some(this),&[v_out_40,v_o_39])])?;
let _=c.method(c.call(v_take_41.get(),U,&[c.get(v_effect_38.get(),S("blue"))?,c.load("m_endgame_gear_ot",super::m_endgame_gear_ot::init,"OT_CPI_LED_COUNT")?])?,S("forEach"),&[c.func(v_callback_61,false,Some(this),&[v_out_40,v_o_39])])?;
let _=c.method(c.call(v_take_41.get(),U,&[c.get(v_effect_38.get(),S("buttonRemap"))?,c.load("m_endgame_gear_ot",super::m_endgame_gear_ot::init,"OT_BUTTON_COUNT")?])?,S("forEach"),&[c.func(v_callback_64,false,Some(this),&[v_out_40,v_o_39])])?;
let _={let obj=c.val(v_out_40);let key=c.get(c.val(v_o_39),S("lcdBrightness"))?;c.set(obj,key,D((c.int(c.get(v_effect_38.get(),S("lcdBrightness"))?)&c.int(D(255.0)))as f64))?};
let _={let obj=c.val(v_out_40);let key=c.get(c.val(v_o_39),S("lcdContrast"))?;c.set(obj,key,D((c.int(c.get(v_effect_38.get(),S("lcdContrast"))?)&c.int(D(255.0)))as f64))?};
let _={let obj=c.val(v_out_40);let key=c.get(c.val(v_o_39),S("winPointerSpeed"))?;c.set(obj,key,D((c.int(c.get(v_effect_38.get(),S("winPointerSpeed"))?)&c.int(D(255.0)))as f64))?};
let _={let obj=c.val(v_out_40);let key=c.get(c.val(v_o_39),S("winSpare"))?;c.set(obj,key,D((c.int(c.get(v_effect_38.get(),S("winSpare"))?)&c.int(D(255.0)))as f64))?};
let _=c.method(c.call(v_take_41.get(),U,&[c.get(v_effect_38.get(),S("hidUsage"))?,c.load("m_endgame_gear_ot",super::m_endgame_gear_ot::init,"OT_KEY_SLOTS")?])?,S("forEach"),&[c.func(v_callback_67,false,Some(this),&[v_out_40,v_o_39])])?;
let _=c.method(c.call(v_take_41.get(),U,&[c.get(v_effect_38.get(),S("modifier"))?,c.load("m_endgame_gear_ot",super::m_endgame_gear_ot::init,"OT_KEY_SLOTS")?])?,S("forEach"),&[c.func(v_callback_70,false,Some(this),&[v_out_40,v_o_39])])?;
{let v_i_74=Cell::new(U);store(&v_i_74,D(0.0));'v_loop_73: while c.truth(B(c.cmp(v_i_74.get(),D(c.num(c.load("m_endgame_gear_ot",super::m_endgame_gear_ot::init,"OT_PROFILE_NAME_BYTES")?)/c.num(D(2.0))))<0.0)){c.step()?;'v_loop_73_next: {{
let v_code_75=Cell::new(U);
store(&v_code_75,{if c.truth(B(c.cmp(v_i_74.get(),c.get(c.get(v_effect_38.get(),S("profileName"))?,S("length"))?)<0.0)){c.method(c.get(v_effect_38.get(),S("profileName"))?,S("charCodeAt"),&[v_i_74.get()])?}else{D(0.0)}});
let _={let obj=c.val(v_out_40);let key=c.add(c.get(c.val(v_o_39),S("profileName"))?,D(c.num(v_i_74.get())*c.num(D(2.0))));c.set(obj,key,D((c.int(v_code_75.get())&c.int(D(255.0)))as f64))?};
let _={let obj=c.val(v_out_40);let key=c.add(c.add(c.get(c.val(v_o_39),S("profileName"))?,D(c.num(v_i_74.get())*c.num(D(2.0)))),D(1.0));c.set(obj,key,D((c.int(D((c.int(v_code_75.get())>>(c.int(D(8.0))&31))as f64))&c.int(D(255.0)))as f64))?};
}}let _={let old=v_i_74.get();let new=c.add(old,D(1.0));store(&v_i_74,new);new};}}
let _=c.method(c.call(v_take_41.get(),U,&[c.get(v_effect_38.get(),S("cpiY"))?,c.load("m_endgame_gear_ot",super::m_endgame_gear_ot::init,"OT_CPI_COUNT")?])?,S("forEach"),&[c.func(v_callback_76,false,Some(this),&[v_out_40,v_o_39])])?;
let _={let obj=c.val(v_out_40);let key=c.get(c.val(v_o_39),S("wirelessMode"))?;c.set(obj,key,D((c.int(c.get(v_effect_38.get(),S("wirelessMode"))?)&c.int(D(255.0)))as f64))?};
let _={let obj=c.val(v_out_40);let key=c.get(c.val(v_o_39),S("rgbMode"))?;c.set(obj,key,D((c.int(c.get(v_effect_38.get(),S("rgbMode"))?)&c.int(D(255.0)))as f64))?};
let _={let obj=c.val(v_out_40);let key=c.get(c.val(v_o_39),S("rgbRed"))?;c.set(obj,key,D((c.int(c.get(v_effect_38.get(),S("rgbRed"))?)&c.int(D(255.0)))as f64))?};
let _={let obj=c.val(v_out_40);let key=c.get(c.val(v_o_39),S("rgbGreen"))?;c.set(obj,key,D((c.int(c.get(v_effect_38.get(),S("rgbGreen"))?)&c.int(D(255.0)))as f64))?};
let _={let obj=c.val(v_out_40);let key=c.get(c.val(v_o_39),S("rgbBlue"))?;c.set(obj,key,D((c.int(c.get(v_effect_38.get(),S("rgbBlue"))?)&c.int(D(255.0)))as f64))?};
let _={let obj=c.val(v_out_40);let key=c.get(c.val(v_o_39),S("rgbBrightness"))?;c.set(obj,key,D((c.int(c.get(v_effect_38.get(),S("rgbBrightness"))?)&c.int(D(255.0)))as f64))?};
let _={let obj=c.val(v_out_40);let key=c.get(c.val(v_o_39),S("rgbSpeed"))?;c.set(obj,key,D((c.int(c.get(v_effect_38.get(),S("rgbSpeed"))?)&c.int(D(255.0)))as f64))?};
return Ok(c.val(v_out_40));
}
Ok(U)
}
// otProfileBlocks @ 346
fn v_otProfileBlocks_79(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_first_80=Cell::new(U);
store(&v_first_80,D(c.num(c.load("m_endgame_gear_ot",super::m_endgame_gear_ot::init,"OT_EFFECT_SIZE")?)-c.num(D(68.0))));
return Ok(c.list(&[c.obj(&[(S("block"),c.get(c.load("m_endgame_gear_ot",super::m_endgame_gear_ot::init,"OT_PROFILE_BLOCK")?,S("keyboard"))?),
(S("offset"),v_first_80.get()),
(S("length"),D(21.0))]),c.obj(&[(S("block"),c.get(c.load("m_endgame_gear_ot",super::m_endgame_gear_ot::init,"OT_PROFILE_BLOCK")?,S("name"))?),
(S("offset"),c.add(v_first_80.get(),D(21.0))),
(S("length"),D(32.0))]),c.obj(&[(S("block"),c.get(c.load("m_endgame_gear_ot",super::m_endgame_gear_ot::init,"OT_PROFILE_BLOCK")?,S("cpiY"))?),
(S("offset"),c.add(v_first_80.get(),D(53.0))),
(S("length"),D(8.0))]),c.obj(&[(S("block"),c.get(c.load("m_endgame_gear_ot",super::m_endgame_gear_ot::init,"OT_PROFILE_BLOCK")?,S("wireless"))?),
(S("offset"),c.add(v_first_80.get(),D(61.0))),
(S("length"),D(1.0))]),c.obj(&[(S("block"),c.get(c.load("m_endgame_gear_ot",super::m_endgame_gear_ot::init,"OT_PROFILE_BLOCK")?,S("rgb"))?),
(S("offset"),c.add(v_first_80.get(),D(62.0))),
(S("length"),D(6.0))]),c.obj(&[(S("block"),c.get(c.load("m_endgame_gear_ot",super::m_endgame_gear_ot::init,"OT_PROFILE_BLOCK")?,S("main"))?),
(S("offset"),D(0.0)),
(S("length"),v_first_80.get())])]));
}
Ok(U)
}
// callback @ 368
fn v_callback_89(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_block_83=caps[0];
let v_b_90=Cell::new(U);
store(&v_b_90,arg(args,0));
Ok(B(c.eq(c.get(v_b_90.get(),S("block"))?,c.val(v_block_83))))
}
// otEncodeProfilePacket @ 358
fn v_otEncodeProfilePacket_81(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_effectBytes_82=Cell::new(U);
let v_block_83=c.slot(U);
let v_packetId_84=Cell::new(U);
store(&v_effectBytes_82,arg(args,0));
c.assign(v_block_83,arg(args,1));
let v_v_85=arg(args,2);store(&v_packetId_84,if v_v_85.undef(){D(0.0)}else{v_v_85});
{
let v_first_86=Cell::new(U);
let v_out_87=Cell::new(U);
let v_spec_88=Cell::new(U);
store(&v_first_86,D(c.num(c.load("m_endgame_gear_ot",super::m_endgame_gear_ot::init,"OT_EFFECT_SIZE")?)-c.num(D(68.0))));
store(&v_out_87,c.new_(c.global("Uint8Array"),&[c.load("m_endgame_gear_ot",super::m_endgame_gear_ot::init,"OT_PACKET_SIZE")?])?);
let _={let obj=v_out_87.get();let key=c.load("m_endgame_gear_ot",super::m_endgame_gear_ot::init,"OT_COMTYPE_OFFSET")?;c.set(obj,key,c.get(c.load("m_endgame_gear_ot",super::m_endgame_gear_ot::init,"OT_COMTYPE")?,S("setProfileData"))?)?};
let _={let obj=v_out_87.get();let key=c.load("m_endgame_gear_ot",super::m_endgame_gear_ot::init,"OT_PACKET_ID_OFFSET")?;c.set(obj,key,D((c.int(v_packetId_84.get())&c.int(D(255.0)))as f64))?};
let _={let obj=v_out_87.get();let key=c.load("m_endgame_gear_ot",super::m_endgame_gear_ot::init,"OT_PAYLOAD_INDEX")?;c.set(obj,key,D((c.int(c.val(v_block_83))&c.int(D(255.0)))as f64))?};
if c.truth(B(c.eq(c.val(v_block_83),c.get(c.load("m_endgame_gear_ot",super::m_endgame_gear_ot::init,"OT_PROFILE_BLOCK")?,S("main"))?))){{

let _=c.method(v_out_87.get(),S("set"),&[c.method(v_effectBytes_82.get(),S("subarray"),&[D(0.0),v_first_86.get()])?,c.load("m_endgame_gear_ot",super::m_endgame_gear_ot::init,"OT_PAYLOAD_INDEX")?])?;
return Ok(v_out_87.get());
}}
store(&v_spec_88,c.method(c.call(c.load("m_endgame_gear_ot",super::m_endgame_gear_ot::init,"otProfileBlocks")?,U,&[])?,S("find"),&[c.func(v_callback_89,false,Some(this),&[v_block_83])])?);
if c.truth(B(!c.truth(v_spec_88.get()))){return Err(c.new_(c.global("Error"),&[c.concat(&[S("Unknown OT profile block "),c.val(v_block_83),S(".")])])?);}
let _=c.method(v_out_87.get(),S("set"),&[c.method(v_effectBytes_82.get(),S("subarray"),&[D(0.0),D(4.0)])?,c.load("m_endgame_gear_ot",super::m_endgame_gear_ot::init,"OT_PAYLOAD_INDEX")?])?;
let _=c.method(v_out_87.get(),S("set"),&[c.method(v_effectBytes_82.get(),S("subarray"),&[c.get(v_spec_88.get(),S("offset"))?,c.add(c.get(v_spec_88.get(),S("offset"))?,c.get(v_spec_88.get(),S("length"))?)])?,c.add(c.load("m_endgame_gear_ot",super::m_endgame_gear_ot::init,"OT_PAYLOAD_INDEX")?,D(4.0))])?;
let _={let obj=v_out_87.get();let key=c.load("m_endgame_gear_ot",super::m_endgame_gear_ot::init,"OT_PAYLOAD_INDEX")?;c.set(obj,key,D((c.int(c.val(v_block_83))&c.int(D(255.0)))as f64))?};
return Ok(v_out_87.get());
}
Ok(U)
}
// callback @ 379
fn v_callback_95(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_effectBytes_92=caps[0];
let v_packetId_93=caps[1];
let v_block_96=Cell::new(U);
let v_v_97=arg(args,0);store(&v_block_96,c.get(v_v_97,S("block"))?);
Ok(c.call(c.load("m_endgame_gear_ot",super::m_endgame_gear_ot::init,"otEncodeProfilePacket")?,U,&[c.val(v_effectBytes_92),v_block_96.get(),c.val(v_packetId_93)])?)
}
// otEncodeProfilePackets @ 378
fn v_otEncodeProfilePackets_91(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_effectBytes_92=c.slot(U);
let v_packetId_93=c.slot(U);
c.assign(v_effectBytes_92,arg(args,0));
let v_v_94=arg(args,1);c.assign(v_packetId_93,if v_v_94.undef(){D(0.0)}else{v_v_94});
{

return Ok(c.method(c.call(c.load("m_endgame_gear_ot",super::m_endgame_gear_ot::init,"otProfileBlocks")?,U,&[])?,S("map"),&[c.func(v_callback_95,false,Some(this),&[v_effectBytes_92,v_packetId_93])])?);
}
Ok(U)
}
// otReassembleEffect @ 387
fn v_otReassembleEffect_98(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_replies_99=Cell::new(U);
store(&v_replies_99,arg(args,0));
{
let v_out_100=Cell::new(U);
let v_first_101=Cell::new(U);
store(&v_out_100,c.new_(c.global("Uint8Array"),&[c.load("m_endgame_gear_ot",super::m_endgame_gear_ot::init,"OT_EFFECT_SIZE")?])?);
store(&v_first_101,D(c.num(c.load("m_endgame_gear_ot",super::m_endgame_gear_ot::init,"OT_EFFECT_SIZE")?)-c.num(D(68.0))));
{'v_loop_102: for elem in c.items(c.call(c.load("m_endgame_gear_ot",super::m_endgame_gear_ot::init,"otProfileBlocks")?,U,&[])?)?{c.step()?;let v_block_103=Cell::new(U);
let v_offset_104=Cell::new(U);
let v_length_105=Cell::new(U);let v_v_106=elem;store(&v_block_103,c.get(v_v_106,S("block"))?);store(&v_offset_104,c.get(v_v_106,S("offset"))?);store(&v_length_105,c.get(v_v_106,S("length"))?);'v_loop_102_next: {{
let v_reply_107=Cell::new(U);
store(&v_reply_107,c.method(v_replies_99.get(),S("get"),&[v_block_103.get()])?);
if c.truth(B(!c.truth(v_reply_107.get()))){return Err(c.new_(c.global("Error"),&[c.concat(&[S("Missing OT profile block "),v_block_103.get(),S(" reply.")])])?);}
if c.truth(B(c.eq(v_block_103.get(),c.get(c.load("m_endgame_gear_ot",super::m_endgame_gear_ot::init,"OT_PROFILE_BLOCK")?,S("main"))?))){{

let _=c.method(v_out_100.get(),S("set"),&[c.method(v_reply_107.get(),S("subarray"),&[D(0.0),v_first_101.get()])?,D(0.0)])?;
break 'v_loop_102_next;
}}
let _=c.method(v_out_100.get(),S("set"),&[c.method(v_reply_107.get(),S("subarray"),&[D(4.0),c.add(D(4.0),v_length_105.get())])?,v_offset_104.get()])?;
}}}}
return Ok(v_out_100.get());
}
Ok(U)
}
// otEncodeQueryPacket @ 403
fn v_otEncodeQueryPacket_108(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_block_109=Cell::new(U);
let v_profileIndex_110=Cell::new(U);
let v_packetId_111=Cell::new(U);
store(&v_block_109,arg(args,0));
store(&v_profileIndex_110,arg(args,1));
let v_v_112=arg(args,2);store(&v_packetId_111,if v_v_112.undef(){D(0.0)}else{v_v_112});
{
let v_out_113=Cell::new(U);
store(&v_out_113,c.new_(c.global("Uint8Array"),&[c.load("m_endgame_gear_ot",super::m_endgame_gear_ot::init,"OT_PACKET_SIZE")?])?);
let _={let obj=v_out_113.get();let key=c.load("m_endgame_gear_ot",super::m_endgame_gear_ot::init,"OT_COMTYPE_OFFSET")?;c.set(obj,key,c.get(c.load("m_endgame_gear_ot",super::m_endgame_gear_ot::init,"OT_COMTYPE")?,S("queryProfileData"))?)?};
let _={let obj=v_out_113.get();let key=c.load("m_endgame_gear_ot",super::m_endgame_gear_ot::init,"OT_PACKET_ID_OFFSET")?;c.set(obj,key,D((c.int(v_packetId_111.get())&c.int(D(255.0)))as f64))?};
let _={let obj=v_out_113.get();let key=c.load("m_endgame_gear_ot",super::m_endgame_gear_ot::init,"OT_PAYLOAD_INDEX")?;c.set(obj,key,D((c.int(v_block_109.get())&c.int(D(255.0)))as f64))?};
let _={let obj=v_out_113.get();let key=c.add(c.load("m_endgame_gear_ot",super::m_endgame_gear_ot::init,"OT_PAYLOAD_INDEX")?,D(1.0));c.set(obj,key,D((c.int(v_profileIndex_110.get())&c.int(D(255.0)))as f64))?};
return Ok(v_out_113.get());
}
Ok(U)
}
// callback @ 416
fn v_callback_118(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_payload_115=caps[0];
let v_i_119=Cell::new(U);
store(&v_i_119,arg(args,0));
Ok({let left=c.get(c.val(v_payload_115),c.add(D(4.0),v_i_119.get()))?;if left.nil(){D(0.0)}else{left}})
}
// otParseWirelessTelemetry @ 415
fn v_otParseWirelessTelemetry_114(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_payload_115=c.slot(U);
c.assign(v_payload_115,arg(args,0));
{
let v_at_116=Cell::new(U);
let v_batteryRaw_117=Cell::new(U);
store(&v_at_116,c.func(v_callback_118,false,Some(this),&[v_payload_115]));
store(&v_batteryRaw_117,c.call(v_at_116.get(),U,&[D(1.0)])?);
return Ok(c.obj(&[(S("wirelessMode"),c.call(v_at_116.get(),U,&[D(0.0)])?),
(S("batteryRaw"),v_batteryRaw_117.get()),
(S("batteryLevel"),D((c.int(v_batteryRaw_117.get())&c.int(D(127.0)))as f64)),
(S("charging"),B(!c.eq(D((c.int(v_batteryRaw_117.get())&c.int(D(128.0)))as f64),D(0.0)))),
(S("mouseLevel"),c.call(v_at_116.get(),U,&[D(2.0)])?),
(S("dongleLevel"),c.call(v_at_116.get(),U,&[D(3.0)])?),
(S("spacer"),c.call(v_at_116.get(),U,&[D(4.0)])?)]));
}
Ok(U)
}
// otProfileForPid @ 428
fn v_otProfileForPid_120(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_pid_121=Cell::new(U);
store(&v_pid_121,arg(args,0));
{
let v_profile_122=Cell::new(U);
store(&v_profile_122,c.method(c.load("m_endgame_gear_ot",super::m_endgame_gear_ot::init,"OT_DEVICE_PROFILES")?,S("get"),&[v_pid_121.get()])?);
if c.truth(B(!c.truth(v_profile_122.get()))){return Err(c.new_(c.global("Error"),&[c.concat(&[S("Unsupported Endgame Gear OT product 0x"),c.method(v_pid_121.get(),S("toString"),&[D(16.0)])?,S(".")])])?);}
return Ok(v_profile_122.get());
}
Ok(U)
}
// otCpiStep @ 435
fn v_otCpiStep_123(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_cpi_124=Cell::new(U);
store(&v_cpi_124,arg(args,0));
{

return Ok({if c.truth(B(c.cmp(v_cpi_124.get(),D(10000.0))>0.0)){D(100.0)}else{D(50.0)}});
}
Ok(U)
}
// otClampCpi @ 438
fn v_otClampCpi_125(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_profile_126=Cell::new(U);
let v_value_127=Cell::new(U);
store(&v_profile_126,arg(args,0));
store(&v_value_127,arg(args,1));
{
let v_clamped_128=Cell::new(U);
let v_step_129=Cell::new(U);
let v_rounded_130=Cell::new(U);
store(&v_clamped_128,c.method(c.global("Math"),S("max"),&[D(50.0),c.method(c.global("Math"),S("min"),&[c.get(v_profile_126.get(),S("maxCpi"))?,c.method(c.global("Math"),S("round"),&[v_value_127.get()])?])?])?);
store(&v_step_129,c.call(c.load("m_endgame_gear_ot",super::m_endgame_gear_ot::init,"otCpiStep")?,U,&[v_clamped_128.get()])?);
store(&v_rounded_130,D(c.num(c.method(c.global("Math"),S("floor"),&[D(c.num(c.add(v_clamped_128.get(),D(c.num(v_step_129.get())/c.num(D(2.0)))))/c.num(v_step_129.get()))])?)*c.num(v_step_129.get())));
return Ok(c.method(c.global("Math"),S("max"),&[D(50.0),c.method(c.global("Math"),S("min"),&[c.get(v_profile_126.get(),S("maxCpi"))?,v_rounded_130.get()])?])?);
}
Ok(U)
}
// otIsValidCpi @ 444
fn v_otIsValidCpi_131(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_profile_132=Cell::new(U);
let v_value_133=Cell::new(U);
store(&v_profile_132,arg(args,0));
store(&v_value_133,arg(args,1));
{

return Ok({let left=c.method(c.global("Number"),S("isInteger"),&[v_value_133.get()])?;if c.truth(left){B(c.eq(v_value_133.get(),c.call(c.load("m_endgame_gear_ot",super::m_endgame_gear_ot::init,"otClampCpi")?,U,&[v_profile_132.get(),v_value_133.get()])?))}else{left}});
}
Ok(U)
}
// otLodLabel @ 448
fn v_otLodLabel_134(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_raw_135=Cell::new(U);
store(&v_raw_135,arg(args,0));
{

if c.truth(B(c.eq(v_raw_135.get(),D(1.0)))){return Ok(S("1 mm"));}
if c.truth(B(c.eq(v_raw_135.get(),D(2.0)))){return Ok(S("2 mm"));}
return Ok(Null);
}
Ok(U)
}
// otLodRaw @ 455
fn v_otLodRaw_136(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_label_137=Cell::new(U);
store(&v_label_137,arg(args,0));
{

if c.truth(B(c.eq(v_label_137.get(),S("1 mm")))){return Ok(D(1.0));}
if c.truth(B(c.eq(v_label_137.get(),S("2 mm")))){return Ok(D(2.0));}
return Ok(Null);
}
Ok(U)
}
// otPollRateHz @ 462
fn v_otPollRateHz_138(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_index_139=Cell::new(U);
store(&v_index_139,arg(args,0));
{

return Ok({let left=c.method(c.load("m_endgame_gear_ot",super::m_endgame_gear_ot::init,"OT_POLL_RATE_HZ")?,S("get"),&[v_index_139.get()])?;if left.nil(){Null}else{left}});
}
Ok(U)
}
// otDecodeButtonRemap @ 469
fn v_otDecodeButtonRemap_140(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_slot_141=Cell::new(U);
let v_value_142=Cell::new(U);
store(&v_slot_141,arg(args,0));
store(&v_value_142,arg(args,1));
{
let v_id_143=Cell::new(U);
if c.truth(B(c.eq(v_slot_141.get(),D(0.0)))){return Ok(c.obj(&[(S("key"),S("mouse")),
(S("eventId"),D(1.0))]));}
store(&v_id_143,c.add(D((c.int(v_value_142.get())&c.int(D(255.0)))as f64),D(1.0)));
if c.truth(B(c.eq(v_id_143.get(),c.get(c.load("m_endgame_gear_ot",super::m_endgame_gear_ot::init,"OT_CPI_EVENT")?,S("loop"))?))){return Ok(c.obj(&[(S("key"),S("cpi-loop")),
(S("eventId"),v_id_143.get())]));}
if c.truth(B(c.eq(v_id_143.get(),c.get(c.load("m_endgame_gear_ot",super::m_endgame_gear_ot::init,"OT_CPI_EVENT")?,S("plus"))?))){return Ok(c.obj(&[(S("key"),S("cpi-plus")),
(S("eventId"),v_id_143.get())]));}
if c.truth(B(c.eq(v_id_143.get(),c.get(c.load("m_endgame_gear_ot",super::m_endgame_gear_ot::init,"OT_CPI_EVENT")?,S("minus"))?))){return Ok(c.obj(&[(S("key"),S("cpi-minus")),
(S("eventId"),v_id_143.get())]));}
if c.truth(B(c.cmp(v_id_143.get(),c.get(c.load("m_endgame_gear_ot",super::m_endgame_gear_ot::init,"OT_CPI_EVENT")?,S("custom"))?)>=0.0)){return Ok(c.obj(&[(S("key"),S("cpi-custom")),
(S("eventId"),v_id_143.get())]));}
if c.truth({let left=B(c.cmp(v_id_143.get(),D(1.0))>=0.0);if c.truth(left){B(c.cmp(v_id_143.get(),D(9.0))<=0.0)}else{left}}){return Ok(c.obj(&[(S("key"),S("mouse")),
(S("eventId"),v_id_143.get())]));}
return Ok(c.obj(&[(S("key"),S("raw")),
(S("eventId"),v_id_143.get())]));
}
Ok(U)
}
// otEncodeFirmwareSetup @ 490
fn v_otEncodeFirmwareSetup_144(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_setup_145=Cell::new(U);
let v_packetId_146=Cell::new(U);
store(&v_setup_145,arg(args,0));
let v_v_147=arg(args,1);store(&v_packetId_146,if v_v_147.undef(){D(0.0)}else{v_v_147});
{
let v_out_148=Cell::new(U);
store(&v_out_148,c.new_(c.global("Uint8Array"),&[c.load("m_endgame_gear_ot",super::m_endgame_gear_ot::init,"OT_PACKET_SIZE")?])?);
let _={let obj=v_out_148.get();let key=c.load("m_endgame_gear_ot",super::m_endgame_gear_ot::init,"OT_COMTYPE_OFFSET")?;c.set(obj,key,c.get(c.load("m_endgame_gear_ot",super::m_endgame_gear_ot::init,"OT_COMTYPE")?,S("firmwareDlSetup"))?)?};
let _={let obj=v_out_148.get();let key=c.load("m_endgame_gear_ot",super::m_endgame_gear_ot::init,"OT_PACKET_ID_OFFSET")?;c.set(obj,key,D((c.int(v_packetId_146.get())&c.int(D(255.0)))as f64))?};
let _={let obj=v_out_148.get();let key=c.load("m_endgame_gear_ot",super::m_endgame_gear_ot::init,"OT_PAYLOAD_INDEX")?;c.set(obj,key,D(1.0))?};
let _=c.call(c.load("m_endgame_gear_ot",super::m_endgame_gear_ot::init,"writeU16LE")?,U,&[v_out_148.get(),c.add(c.load("m_endgame_gear_ot",super::m_endgame_gear_ot::init,"OT_PAYLOAD_INDEX")?,D(1.0)),c.get(v_setup_145.get(),S("totalSize"))?])?;
let _=c.call(c.load("m_endgame_gear_ot",super::m_endgame_gear_ot::init,"writeU16LE")?,U,&[v_out_148.get(),c.add(c.load("m_endgame_gear_ot",super::m_endgame_gear_ot::init,"OT_PAYLOAD_INDEX")?,D(3.0)),c.get(v_setup_145.get(),S("packetCount"))?])?;
let _={let obj=v_out_148.get();let key=c.add(c.load("m_endgame_gear_ot",super::m_endgame_gear_ot::init,"OT_PAYLOAD_INDEX")?,D(7.0));c.set(obj,key,D((c.int(c.get(v_setup_145.get(),S("chunkSize"))?)&c.int(D(255.0)))as f64))?};
let _=c.call(c.load("m_endgame_gear_ot",super::m_endgame_gear_ot::init,"writeU16LE")?,U,&[v_out_148.get(),c.add(c.load("m_endgame_gear_ot",super::m_endgame_gear_ot::init,"OT_PAYLOAD_INDEX")?,D(8.0)),c.get(v_setup_145.get(),S("crc"))?])?;
let _={let obj=v_out_148.get();let key=c.add(c.load("m_endgame_gear_ot",super::m_endgame_gear_ot::init,"OT_PAYLOAD_INDEX")?,D(11.0));c.set(obj,key,D(1.0))?};
let _={let obj=v_out_148.get();let key=c.add(c.load("m_endgame_gear_ot",super::m_endgame_gear_ot::init,"OT_PAYLOAD_INDEX")?,D(12.0));c.set(obj,key,D((c.int(c.get(v_setup_145.get(),S("major"))?)&c.int(D(255.0)))as f64))?};
let _={let obj=v_out_148.get();let key=c.add(c.load("m_endgame_gear_ot",super::m_endgame_gear_ot::init,"OT_PAYLOAD_INDEX")?,D(13.0));c.set(obj,key,D((c.int(c.get(v_setup_145.get(),S("minor"))?)&c.int(D(255.0)))as f64))?};
let _={let obj=v_out_148.get();let key=c.add(c.load("m_endgame_gear_ot",super::m_endgame_gear_ot::init,"OT_PAYLOAD_INDEX")?,D(14.0));c.set(obj,key,D((c.int(c.get(v_setup_145.get(),S("build"))?)&c.int(D(255.0)))as f64))?};
return Ok(v_out_148.get());
}
Ok(U)
}
// otEncodeFirmwarePacket @ 506
fn v_otEncodeFirmwarePacket_149(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_index_150=Cell::new(U);
let v_chunk_151=Cell::new(U);
let v_packetId_152=Cell::new(U);
store(&v_index_150,arg(args,0));
store(&v_chunk_151,arg(args,1));
let v_v_153=arg(args,2);store(&v_packetId_152,if v_v_153.undef(){D(0.0)}else{v_v_153});
{
let v_out_154=Cell::new(U);
store(&v_out_154,c.new_(c.global("Uint8Array"),&[c.load("m_endgame_gear_ot",super::m_endgame_gear_ot::init,"OT_PACKET_SIZE")?])?);
let _={let obj=v_out_154.get();let key=c.load("m_endgame_gear_ot",super::m_endgame_gear_ot::init,"OT_COMTYPE_OFFSET")?;c.set(obj,key,c.get(c.load("m_endgame_gear_ot",super::m_endgame_gear_ot::init,"OT_COMTYPE")?,S("firmwareDataPacket"))?)?};
let _={let obj=v_out_154.get();let key=c.load("m_endgame_gear_ot",super::m_endgame_gear_ot::init,"OT_PACKET_ID_OFFSET")?;c.set(obj,key,D((c.int(v_packetId_152.get())&c.int(D(255.0)))as f64))?};
let _=c.call(c.load("m_endgame_gear_ot",super::m_endgame_gear_ot::init,"writeU16LE")?,U,&[v_out_154.get(),c.load("m_endgame_gear_ot",super::m_endgame_gear_ot::init,"OT_PAYLOAD_INDEX")?,v_index_150.get()])?;
let _=c.method(v_out_154.get(),S("set"),&[c.method(v_chunk_151.get(),S("subarray"),&[D(0.0),D(c.num(D(c.num(c.load("m_endgame_gear_ot",super::m_endgame_gear_ot::init,"OT_PACKET_SIZE")?)-c.num(c.load("m_endgame_gear_ot",super::m_endgame_gear_ot::init,"OT_PAYLOAD_INDEX")?)))-c.num(D(2.0)))])?,c.add(c.load("m_endgame_gear_ot",super::m_endgame_gear_ot::init,"OT_PAYLOAD_INDEX")?,D(2.0))])?;
return Ok(v_out_154.get());
}
Ok(U)
}
// otFirmwarePackets @ 515
fn v_otFirmwarePackets_155(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_image_156=Cell::new(U);
store(&v_image_156,arg(args,0));
{
let v_chunkSize_157=Cell::new(U);
let v_packetCount_158=Cell::new(U);
let v_chunks_159=Cell::new(U);
let v_crc_160=Cell::new(U);
store(&v_chunkSize_157,c.load("m_endgame_gear_ot",super::m_endgame_gear_ot::init,"OT_FW_CHUNK_SIZE")?);
store(&v_packetCount_158,c.add(c.method(c.global("Math"),S("trunc"),&[D(c.num(c.get(v_image_156.get(),S("length"))?)/c.num(v_chunkSize_157.get()))])?,{if c.truth(B(c.cmp(D(c.num(c.get(v_image_156.get(),S("length"))?)%c.num(v_chunkSize_157.get())),D(0.0))>0.0)){D(1.0)}else{D(0.0)}}));
store(&v_chunks_159,c.list(&[]));
{let v_i_162=Cell::new(U);store(&v_i_162,D(0.0));'v_loop_161: while c.truth(B(c.cmp(v_i_162.get(),v_packetCount_158.get())<0.0)){c.step()?;'v_loop_161_next: {{

let _=c.method(v_chunks_159.get(),S("push"),&[c.method(v_image_156.get(),S("subarray"),&[D(c.num(v_i_162.get())*c.num(v_chunkSize_157.get())),c.method(c.global("Math"),S("min"),&[c.get(v_image_156.get(),S("length"))?,D(c.num(c.add(v_i_162.get(),D(1.0)))*c.num(v_chunkSize_157.get()))])?])?])?;
}}let _={let old=v_i_162.get();let new=c.add(old,D(1.0));store(&v_i_162,new);new};}}
store(&v_crc_160,D(0.0));
{'v_loop_163: for elem in c.items(v_image_156.get())?{c.step()?;let v_byte_164=Cell::new(U);store(&v_byte_164,elem);'v_loop_163_next: {let _={store(&v_crc_160,D((c.int(c.add(v_crc_160.get(),v_byte_164.get()))&c.int(D(65535.0)))as f64))};}}}
return Ok(c.obj(&[(S("setup"),c.obj(&[(S("totalSize"),c.get(v_image_156.get(),S("length"))?),
(S("packetCount"),v_packetCount_158.get()),
(S("chunkSize"),v_chunkSize_157.get()),
(S("crc"),v_crc_160.get()),
(S("major"),D(0.0)),
(S("minor"),D(0.0)),
(S("build"),D(0.0))])),
(S("chunks"),v_chunks_159.get())]));
}
Ok(U)
}
// callback @ 536
fn v_callback_169(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_out_168=caps[0];
let v_b_170=Cell::new(U);
let v_i_171=Cell::new(U);
store(&v_b_170,arg(args,0));
store(&v_i_171,arg(args,1));
{

let _={let obj=c.val(v_out_168);let key=c.add(c.add(c.load("m_endgame_gear_ot",super::m_endgame_gear_ot::init,"OT_PAYLOAD_INDEX")?,D(1.0)),v_i_171.get());c.set(obj,key,v_b_170.get())?};
}
Ok(U)
}
// otEncodeFirmwareReset @ 531
fn v_otEncodeFirmwareReset_165(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_packetId_166=Cell::new(U);
let v_v_167=arg(args,0);store(&v_packetId_166,if v_v_167.undef(){D(0.0)}else{v_v_167});
{
let v_out_168=c.slot(U);
c.assign(v_out_168,c.new_(c.global("Uint8Array"),&[c.load("m_endgame_gear_ot",super::m_endgame_gear_ot::init,"OT_PACKET_SIZE")?])?);
let _={let obj=c.val(v_out_168);let key=c.load("m_endgame_gear_ot",super::m_endgame_gear_ot::init,"OT_COMTYPE_OFFSET")?;c.set(obj,key,c.get(c.load("m_endgame_gear_ot",super::m_endgame_gear_ot::init,"OT_COMTYPE")?,S("resetFirmware"))?)?};
let _={let obj=c.val(v_out_168);let key=c.load("m_endgame_gear_ot",super::m_endgame_gear_ot::init,"OT_PACKET_ID_OFFSET")?;c.set(obj,key,D((c.int(v_packetId_166.get())&c.int(D(255.0)))as f64))?};
let _={let obj=c.val(v_out_168);let key=c.load("m_endgame_gear_ot",super::m_endgame_gear_ot::init,"OT_PAYLOAD_INDEX")?;c.set(obj,key,D(1.0))?};
let _=c.method(c.load("m_endgame_gear_ot",super::m_endgame_gear_ot::init,"OT_RESET_MAGIC")?,S("forEach"),&[c.func(v_callback_169,false,Some(this),&[v_out_168])])?;
return Ok(c.val(v_out_168));
}
Ok(U)
}
// otNormalizeFeatureReport @ 540
fn v_otNormalizeFeatureReport_172(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_raw_173=Cell::new(U);
store(&v_raw_173,arg(args,0));
{
let v_out_174=Cell::new(U);
if c.truth({let left=B(c.eq(c.get(v_raw_173.get(),S("length"))?,c.load("m_endgame_gear_ot",super::m_endgame_gear_ot::init,"OT_PACKET_SIZE")?));if c.truth(left){B(c.eq(c.get(v_raw_173.get(),D(0.0))?,c.load("m_endgame_gear_ot",super::m_endgame_gear_ot::init,"OT_REPORT_ID")?))}else{left}}){return Ok(v_raw_173.get());}
if c.truth(B(c.eq(c.get(v_raw_173.get(),S("length"))?,D(c.num(c.load("m_endgame_gear_ot",super::m_endgame_gear_ot::init,"OT_PACKET_SIZE")?)-c.num(D(1.0)))))){{
let v_out_175=Cell::new(U);
store(&v_out_175,c.new_(c.global("Uint8Array"),&[c.load("m_endgame_gear_ot",super::m_endgame_gear_ot::init,"OT_PACKET_SIZE")?])?);
let _=c.method(v_out_175.get(),S("set"),&[v_raw_173.get(),D(1.0)])?;
return Ok(v_out_175.get());
}}
if c.truth({let left=B(c.eq(c.get(v_raw_173.get(),S("length"))?,c.add(c.load("m_endgame_gear_ot",super::m_endgame_gear_ot::init,"OT_PACKET_SIZE")?,D(1.0))));if c.truth(left){B(c.eq(c.get(v_raw_173.get(),D(0.0))?,c.load("m_endgame_gear_ot",super::m_endgame_gear_ot::init,"OT_REPORT_ID")?))}else{left}}){return Ok(c.method(v_raw_173.get(),S("subarray"),&[D(1.0)])?);}
store(&v_out_174,c.new_(c.global("Uint8Array"),&[c.load("m_endgame_gear_ot",super::m_endgame_gear_ot::init,"OT_PACKET_SIZE")?])?);
let _=c.method(v_out_174.get(),S("set"),&[c.method(v_raw_173.get(),S("subarray"),&[D(0.0),c.load("m_endgame_gear_ot",super::m_endgame_gear_ot::init,"OT_PACKET_SIZE")?])?])?;
return Ok(v_out_174.get());
}
Ok(U)
}
