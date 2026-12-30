// Native Rust port of @openmouse/protocol 0.92.0. AGPL-3.0-or-later. See tools/translate.mjs.
// endgame-gear/op1.js
use crate::*;
pub(super) fn init(c:&Ctx)->R{
let this=U;
c.define("m_endgame_gear_op1","eggBlockWrites",c.func(v_eggBlockWrites_1,false,None,&[]));
c.define("m_endgame_gear_op1","eggNormalizeFeatureReport",c.func(v_eggNormalizeFeatureReport_15,false,None,&[]));
c.define("m_endgame_gear_op1","eggProfileForPid",c.func(v_eggProfileForPid_24,false,None,&[]));
c.define("m_endgame_gear_op1","eggExposedFeatures",c.func(v_eggExposedFeatures_27,false,None,&[]));
c.define("m_endgame_gear_op1","eggDecodeSmoothingTuning",c.func(v_eggDecodeSmoothingTuning_31,false,None,&[]));
c.define("m_endgame_gear_op1","eggEncodeSmoothingTuning",c.func(v_eggEncodeSmoothingTuning_34,false,None,&[]));
c.define("m_endgame_gear_op1","eggDecodeCpiDownshift",c.func(v_eggDecodeCpiDownshift_38,false,None,&[]));
c.define("m_endgame_gear_op1","eggEncodeCpiDownshift",c.func(v_eggEncodeCpiDownshift_41,false,None,&[]));
c.define("m_endgame_gear_op1","eggCpiStep",c.func(v_eggCpiStep_45,false,None,&[]));
c.define("m_endgame_gear_op1","eggClampCpi",c.func(v_eggClampCpi_48,false,None,&[]));
c.define("m_endgame_gear_op1","eggIsValidCpi",c.func(v_eggIsValidCpi_54,false,None,&[]));
c.define("m_endgame_gear_op1","eggDpiOptions",c.func(v_eggDpiOptions_57,false,None,&[]));
c.define("m_endgame_gear_op1","eggLodOptions",c.func(v_eggLodOptions_62,false,None,&[]));
c.define("m_endgame_gear_op1","decodeBcdByte",c.func(v_decodeBcdByte_65,false,None,&[]));
c.define("m_endgame_gear_op1","eggFormatFirmwareVersion",c.func(v_eggFormatFirmwareVersion_69,false,None,&[]));
c.define("m_endgame_gear_op1","eggReadUint16LE",c.func(v_eggReadUint16LE_75,false,None,&[]));
c.define("m_endgame_gear_op1","eggWriteUint16LE",c.func(v_eggWriteUint16LE_78,false,None,&[]));
c.define("m_endgame_gear_op1","eggWriteEnabledCpiStages",c.func(v_eggWriteEnabledCpiStages_82,false,None,&[]));
c.define("m_endgame_gear_op1","eggDecodeButtonAction",c.func(v_eggDecodeButtonAction_90,false,None,&[]));
c.define("m_endgame_gear_op1","eggEncodeButtonAction",c.func(v_eggEncodeButtonAction_101,false,None,&[]));
c.define("m_endgame_gear_op1","eggButtonActionLabel",c.func(v_eggButtonActionLabel_113,false,None,&[]));
c.define("m_endgame_gear_op1","eggIsPlainLeftAction",c.func(v_eggIsPlainLeftAction_126,false,None,&[]));
c.define("m_endgame_gear_op1","eggButtonControlOffset",c.func(v_eggButtonControlOffset_128,false,None,&[]));
c.define("m_endgame_gear_op1","eggButtonMappingOffset",c.func(v_eggButtonMappingOffset_131,false,None,&[]));
c.define("m_endgame_gear_op1","EGG_VENDOR_ID",D(13159.0));
c.define("m_endgame_gear_op1","EGG_4K_DONGLE_PID",D(6512.0));
c.define("m_endgame_gear_op1","EGG_CPI_DOWNSHIFT_OPTIONS",c.list(&[S("Default"),S("Medium Timer Only"),S("Light Timer Only"),S("Force Off")]));
c.define("m_endgame_gear_op1","EGG_SMOOTHING_TUNING_OPTIONS",c.list(&[S("Force Off"),S("Ripple Control Off"),S("Ripple Control On")]));
c.define("m_endgame_gear_op1","LOD_V1",c.list(&[S("0.7 mm"),S("1 mm"),S("2 mm")]));
c.define("m_endgame_gear_op1","LOD_V2",c.list(&[S("0.7 mm"),S("0.8 mm"),S("0.9 mm"),S("1.0 mm"),S("1.1 mm"),S("1.2 mm"),S("1.3 mm"),S("1.4 mm"),S("1.5 mm"),S("1.6 mm"),S("1.7 mm")]));
c.define("m_endgame_gear_op1","LOD_EL1",c.list(&[S("0.7 mm"),S("1.0 mm"),S("1.2 mm"),S("1.5 mm"),S("1.7 mm")]));
c.define("m_endgame_gear_op1","LOD_EL1_WIRE",c.list(&[D(194.0),D(199.0),D(206.0),D(210.0),D(217.0)]));
c.define("m_endgame_gear_op1","LOD_GLASS",c.list(&[S("1.0 mm"),S("2.0 mm")]));
c.define("m_endgame_gear_op1","LOD_4K_V1",c.list(&[S("1 mm"),S("2 mm")]));
c.define("m_endgame_gear_op1","WIRELESS_4K_V1",c.obj(&[(S("configFamily"),S("v1")),
(S("sensorFamily"),S("paw3395")),
(S("cpiMin"),D(50.0)),
(S("cpiMax"),D(26000.0)),
(S("cpiStepLow"),D(50.0)),
(S("cpiStepHigh"),D(50.0)),
(S("lodNormal"),c.load("m_endgame_gear_op1",super::m_endgame_gear_op1::init,"LOD_4K_V1")?),
(S("lodGlass"),Null),
(S("motionSyncAt8k"),B(true)),
(S("maxPollingHz"),D(4000.0)),
(S("wireless4k"),B(true))]));
c.define("m_endgame_gear_op1","WIRELESS_4K_V2",c.obj(&[(S("configFamily"),S("v2")),
(S("sensorFamily"),S("paw3950")),
(S("cpiMin"),D(10.0)),
(S("cpiMax"),D(30000.0)),
(S("cpiStepLow"),D(10.0)),
(S("cpiStepHigh"),D(50.0)),
(S("lodNormal"),c.load("m_endgame_gear_op1",super::m_endgame_gear_op1::init,"LOD_V2")?),
(S("lodGlass"),c.load("m_endgame_gear_op1",super::m_endgame_gear_op1::init,"LOD_GLASS")?),
(S("motionSyncAt8k"),B(true)),
(S("maxPollingHz"),D(4000.0)),
(S("wireless4k"),B(true))]));
c.define("m_endgame_gear_op1","EGG_DEVICE_PROFILES",c.new_(c.global("Map"),&[c.list(&[c.list(&[D(6500.0),c.obj(&[(S("pid"),D(6500.0)),
(S("name"),S("Endgame Gear OP1 8K")),
(S("configFamily"),S("v1")),
(S("sensorFamily"),S("paw3395")),
(S("cpiMin"),D(50.0)),
(S("cpiMax"),D(26000.0)),
(S("cpiStepLow"),D(50.0)),
(S("cpiStepHigh"),D(50.0)),
(S("lodNormal"),c.load("m_endgame_gear_op1",super::m_endgame_gear_op1::init,"LOD_V1")?),
(S("lodGlass"),Null),
(S("motionSyncAt8k"),B(false)),
(S("maxPollingHz"),D(8000.0))])]),c.list(&[D(6502.0),c.obj(&[(S("pid"),D(6502.0)),
(S("name"),S("Endgame Gear XM2 8K")),
(S("configFamily"),S("v1")),
(S("sensorFamily"),S("paw3395")),
(S("cpiMin"),D(50.0)),
(S("cpiMax"),D(26000.0)),
(S("cpiStepLow"),D(50.0)),
(S("cpiStepHigh"),D(50.0)),
(S("lodNormal"),c.load("m_endgame_gear_op1",super::m_endgame_gear_op1::init,"LOD_V1")?),
(S("lodGlass"),Null),
(S("motionSyncAt8k"),B(false)),
(S("maxPollingHz"),D(8000.0))])]),c.list(&[D(6518.0),c.obj(&[(S("pid"),D(6518.0)),
(S("name"),S("Endgame Gear OP1 8K Purple Frost")),
(S("configFamily"),S("v1")),
(S("sensorFamily"),S("paw3950")),
(S("cpiMin"),D(50.0)),
(S("cpiMax"),D(30000.0)),
(S("cpiStepLow"),D(50.0)),
(S("cpiStepHigh"),D(50.0)),
(S("lodNormal"),c.load("m_endgame_gear_op1",super::m_endgame_gear_op1::init,"LOD_V1")?),
(S("lodGlass"),c.load("m_endgame_gear_op1",super::m_endgame_gear_op1::init,"LOD_GLASS")?),
(S("motionSyncAt8k"),B(true)),
(S("maxPollingHz"),D(8000.0))])]),c.list(&[D(6520.0),c.obj(&[(S("pid"),D(6520.0)),
(S("name"),S("Endgame Gear OP1 8K v2")),
(S("configFamily"),S("v2")),
(S("sensorFamily"),S("paw3950")),
(S("cpiMin"),D(10.0)),
(S("cpiMax"),D(30000.0)),
(S("cpiStepLow"),D(10.0)),
(S("cpiStepHigh"),D(50.0)),
(S("lodNormal"),c.load("m_endgame_gear_op1",super::m_endgame_gear_op1::init,"LOD_V2")?),
(S("lodGlass"),c.load("m_endgame_gear_op1",super::m_endgame_gear_op1::init,"LOD_GLASS")?),
(S("motionSyncAt8k"),B(true)),
(S("maxPollingHz"),D(8000.0))])]),c.list(&[D(6528.0),c.obj(&[(S("pid"),D(6528.0)),
(S("name"),S("Endgame Gear XM2 8K v2")),
(S("configFamily"),S("v2")),
(S("sensorFamily"),S("paw3950")),
(S("cpiMin"),D(10.0)),
(S("cpiMax"),D(30000.0)),
(S("cpiStepLow"),D(10.0)),
(S("cpiStepHigh"),D(50.0)),
(S("lodNormal"),c.load("m_endgame_gear_op1",super::m_endgame_gear_op1::init,"LOD_V2")?),
(S("lodGlass"),c.load("m_endgame_gear_op1",super::m_endgame_gear_op1::init,"LOD_GLASS")?),
(S("motionSyncAt8k"),B(true)),
(S("maxPollingHz"),D(8000.0))])]),c.list(&[D(6536.0),c.obj(&[(S("pid"),D(6536.0)),
(S("name"),S("Endgame Gear EL1")),
(S("configFamily"),S("v2")),
(S("sensorFamily"),S("paw3955")),
(S("cpiMin"),D(1.0)),
(S("cpiMax"),D(40000.0)),
(S("cpiStepLow"),D(1.0)),
(S("cpiStepHigh"),D(1.0)),
(S("lodNormal"),c.load("m_endgame_gear_op1",super::m_endgame_gear_op1::init,"LOD_EL1")?),
(S("lodWireValues"),c.load("m_endgame_gear_op1",super::m_endgame_gear_op1::init,"LOD_EL1_WIRE")?),
(S("lodGlass"),Null),
(S("motionSyncAt8k"),B(true)),
(S("maxPollingHz"),D(8000.0)),
(S("noMotionJitterFilter"),B(true)),
(S("advancedSmoothingTuning"),B(true))])]),c.list(&[D(6514.0),{let v_obj_135=c.obj(&[]);c.set(v_obj_135,S("pid"),D(6514.0))?;
c.set(v_obj_135,S("name"),S("Endgame Gear OP1w 4K"))?;
c.copy(v_obj_135,c.load("m_endgame_gear_op1",super::m_endgame_gear_op1::init,"WIRELESS_4K_V1")?)?;v_obj_135}]),c.list(&[D(6504.0),{let v_obj_136=c.obj(&[]);c.set(v_obj_136,S("pid"),D(6504.0))?;
c.set(v_obj_136,S("name"),S("Endgame Gear XM2w 4K"))?;
c.copy(v_obj_136,c.load("m_endgame_gear_op1",super::m_endgame_gear_op1::init,"WIRELESS_4K_V1")?)?;v_obj_136}]),c.list(&[D(6532.0),{let v_obj_137=c.obj(&[]);c.set(v_obj_137,S("pid"),D(6532.0))?;
c.set(v_obj_137,S("name"),S("Endgame Gear OP1w 4K v2"))?;
c.copy(v_obj_137,c.load("m_endgame_gear_op1",super::m_endgame_gear_op1::init,"WIRELESS_4K_V2")?)?;v_obj_137}]),c.list(&[D(6530.0),{let v_obj_138=c.obj(&[]);c.set(v_obj_138,S("pid"),D(6530.0))?;
c.set(v_obj_138,S("name"),S("Endgame Gear XM2w 4K v2"))?;
c.copy(v_obj_138,c.load("m_endgame_gear_op1",super::m_endgame_gear_op1::init,"WIRELESS_4K_V2")?)?;v_obj_138}]),c.list(&[c.load("m_endgame_gear_op1",super::m_endgame_gear_op1::init,"EGG_4K_DONGLE_PID")?,{let v_obj_139=c.obj(&[]);c.set(v_obj_139,S("pid"),c.load("m_endgame_gear_op1",super::m_endgame_gear_op1::init,"EGG_4K_DONGLE_PID")?)?;
c.set(v_obj_139,S("name"),S("Endgame Gear OP1w/XM2w 4K"))?;
c.copy(v_obj_139,c.load("m_endgame_gear_op1",super::m_endgame_gear_op1::init,"WIRELESS_4K_V2")?)?;v_obj_139}])])])?);
c.define("m_endgame_gear_op1","EGG_REPORT",c.obj(&[(S("config"),D(160.0)),
(S("command"),D(161.0)),
(S("event"),D(3.0))]));
c.define("m_endgame_gear_op1","EGG_OPERATION",c.obj(&[(S("firmware"),D(2.0)),
(S("store"),D(17.0)),
(S("load"),D(18.0)),
(S("factoryReset"),D(19.0)),
(S("writeSensor"),D(20.0)),
(S("writePower"),D(21.0)),
(S("writeButtons"),D(22.0)),
(S("mouseInfo"),D(14.0))]));
c.define("m_endgame_gear_op1","EGG_OFFSET",c.literal("{\"pollingDivider\":21,\"filterFlags\":22,\"ledLiftOff\":24,\"lod\":25,\"angleSnapping\":26,\"rippleControl\":27,\"motionSync\":28,\"reserved29\":29,\"cpiLevels\":30,\"firstCpiSplit\":51,\"handedButton\":71,\"firstButton\":77,\"glassMode\":127,\"angleTuning\":128,\"forceMaxFps\":129}")?);
c.define("m_endgame_gear_op1","EGG_4K_OFFSET",c.obj(&[(S("angleTuning"),D(17.0)),
(S("forceMaxFpsFlag"),D(64.0)),
(S("powerSavePolling"),D(128.0))]));
c.define("m_endgame_gear_op1","EGG_4K_POLLING_RATES",c.list(&[D(125.0),D(1000.0),D(2000.0),D(4000.0)]));
c.define("m_endgame_gear_op1","EGG_4K_V1_POLLING_RATES",c.list(&[D(1000.0),D(2000.0),D(4000.0)]));
c.define("m_endgame_gear_op1","EGG_CONFIG_SIZE",D(1041.0));
c.define("m_endgame_gear_op1","EGG_COMMAND_SIZE",D(64.0));
c.define("m_endgame_gear_op1","EGG_POLLING_RATES",c.list(&[D(125.0),D(250.0),D(500.0),D(1000.0),D(2000.0),D(4000.0),D(8000.0)]));
c.define("m_endgame_gear_op1","EGG_BUTTON_ACTION_OPTIONS",c.literal("[{\"group\":\"Mouse\",\"key\":\"mouse-left\",\"label\":\"Left Click\"},{\"group\":\"Mouse\",\"key\":\"mouse-right\",\"label\":\"Right Click\"},{\"group\":\"Mouse\",\"key\":\"mouse-middle\",\"label\":\"Middle Click\"},{\"group\":\"Mouse\",\"key\":\"mouse-back\",\"label\":\"Back\"},{\"group\":\"Mouse\",\"key\":\"mouse-forward\",\"label\":\"Forward\"},{\"group\":\"Scroll\",\"key\":\"scroll-up\",\"label\":\"Wheel Up\"},{\"group\":\"Scroll\",\"key\":\"scroll-down\",\"label\":\"Wheel Down\"},{\"group\":\"Keyboard\",\"key\":\"keyboard\",\"label\":\"Keyboard shortcut\"},{\"group\":\"CPI\",\"key\":\"cpi-loop\",\"label\":\"CPI Loop\"},{\"group\":\"CPI\",\"key\":\"fixed-cpi\",\"label\":\"Fixed CPI\"},{\"group\":\"Media\",\"key\":\"media-play\",\"label\":\"Play / Pause\"},{\"group\":\"Media\",\"key\":\"media-next\",\"label\":\"Next Track\"},{\"group\":\"Media\",\"key\":\"media-previous\",\"label\":\"Previous Track\"},{\"group\":\"Media\",\"key\":\"media-mute\",\"label\":\"Mute\"},{\"group\":\"Media\",\"key\":\"media-volume-up\",\"label\":\"Volume Up\"},{\"group\":\"Media\",\"key\":\"media-volume-down\",\"label\":\"Volume Down\"},{\"group\":\"System\",\"key\":\"browser-home\",\"label\":\"Browser Home\"},{\"group\":\"System\",\"key\":\"file-explorer\",\"label\":\"File Explorer\"},{\"group\":\"Other\",\"key\":\"disabled\",\"label\":\"Disabled\"}]")?);
c.define("m_endgame_gear_op1","BUTTON_CONTROL_INDEX",c.list(&[D(0.0),D(1.0),D(2.0),D(3.0),D(4.0),Null,Null]));
c.define("m_endgame_gear_op1","BUTTON_MAPPING_INDEX",c.list(&[Null,D(0.0),D(1.0),D(2.0),D(3.0),D(5.0),D(6.0)]));
Ok(U)
}
// callback @ 208
fn v_callback_10(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_config_2=caps[0];
let v_offset_11=Cell::new(U);
store(&v_offset_11,arg(args,0));
Ok(c.get(c.val(v_config_2),c.add(D(16.0),v_offset_11.get()))?)
}
// callback @ 212
fn v_callback_12(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_at_5=caps[0];
let v_button_13=Cell::new(U);
store(&v_button_13,arg(args,0));
Ok(c.call(c.val(v_at_5),U,&[c.add(D(61.0),D(c.num(v_button_13.get())*c.num(D(7.0))))])?)
}
// eggBlockWrites @ 207
fn v_eggBlockWrites_1(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_config_2=c.slot(U);
let v_hasGlassMode_3=Cell::new(U);
c.assign(v_config_2,arg(args,0));
let v_v_4=arg(args,1);store(&v_hasGlassMode_3,if v_v_4.undef(){B(true)}else{v_v_4});
{
let v_at_5=c.slot(U);
let v_sensor_6=Cell::new(U);
let v_filters_7=Cell::new(U);
let v_power_8=Cell::new(U);
let v_buttons_9=Cell::new(U);
c.assign(v_at_5,c.func(v_callback_10,false,Some(this),&[v_config_2]));
store(&v_sensor_6,c.new_(c.global("Uint8Array"),&[D(28.0)])?);
let _=c.method(v_sensor_6.get(),S("set"),&[c.list(&[c.call(c.val(v_at_5),U,&[D(7.0)])?,c.call(c.val(v_at_5),U,&[D(8.0)])?,c.call(c.val(v_at_5),U,&[D(9.0)])?,c.call(c.val(v_at_5),U,&[D(10.0)])?,c.call(c.val(v_at_5),U,&[D(11.0)])?,c.call(c.val(v_at_5),U,&[D(1.0)])?,c.call(c.val(v_at_5),U,&[D(14.0)])?,c.call(c.val(v_at_5),U,&[D(13.0)])?])])?;
let _=c.method(v_sensor_6.get(),S("set"),&[c.method(c.val(v_config_2),S("subarray"),&[c.add(D(16.0),D(35.0)),c.add(D(16.0),D(55.0))])?,D(8.0)])?;
store(&v_filters_7,c.method(c.list(&[D(0.0),D(1.0),D(2.0),D(3.0),D(4.0)]),S("map"),&[c.func(v_callback_12,false,Some(this),&[v_at_5])])?);
store(&v_power_8,c.method(c.global("Uint8Array"),S("of"),&{let mut v_v_14=Vec::new();v_v_14.push(c.call(c.val(v_at_5),U,&[D(12.0)])?);v_v_14.push(c.call(c.val(v_at_5),U,&[D(5.0)])?);v_v_14.push(c.call(c.val(v_at_5),U,&[D(6.0)])?);v_v_14.push(c.call(c.val(v_at_5),U,&[D(4.0)])?);v_v_14.extend(c.items(v_filters_7.get())?);v_v_14.push(c.call(c.val(v_at_5),U,&[D(3.0)])?);v_v_14.extend(c.items({if c.truth(v_hasGlassMode_3.get()){c.list(&[c.call(c.val(v_at_5),U,&[D(111.0)])?])}else{c.list(&[])}})?);v_v_14})?);
store(&v_buttons_9,c.method(c.val(v_config_2),S("slice"),&[c.add(D(16.0),D(55.0)),c.add(D(16.0),D(111.0))])?);
return Ok(c.list(&[c.obj(&[(S("command"),c.get(c.load("m_endgame_gear_op1",super::m_endgame_gear_op1::init,"EGG_OPERATION")?,S("writeSensor"))?),
(S("declaredLength"),D(28.0)),
(S("chunk"),D(0.0)),
(S("payload"),v_sensor_6.get())]),c.obj(&[(S("command"),c.get(c.load("m_endgame_gear_op1",super::m_endgame_gear_op1::init,"EGG_OPERATION")?,S("writePower"))?),
(S("declaredLength"),D(10.0)),
(S("chunk"),D(0.0)),
(S("payload"),v_power_8.get())]),c.obj(&[(S("command"),c.get(c.load("m_endgame_gear_op1",super::m_endgame_gear_op1::init,"EGG_OPERATION")?,S("writeButtons"))?),
(S("declaredLength"),D(28.0)),
(S("chunk"),D(1.0)),
(S("payload"),c.method(v_buttons_9.get(),S("subarray"),&[D(0.0),D(28.0)])?)]),c.obj(&[(S("command"),c.get(c.load("m_endgame_gear_op1",super::m_endgame_gear_op1::init,"EGG_OPERATION")?,S("writeButtons"))?),
(S("declaredLength"),D(28.0)),
(S("chunk"),D(2.0)),
(S("payload"),c.method(v_buttons_9.get(),S("subarray"),&[D(28.0)])?)])]));
}
Ok(U)
}
// eggNormalizeFeatureReport @ 225
fn v_eggNormalizeFeatureReport_15(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_raw_16=Cell::new(U);
let v_reportId_17=Cell::new(U);
let v_expectedTotal_18=Cell::new(U);
let v_payloadLength_19=Cell::new(U);
store(&v_raw_16,arg(args,0));
store(&v_reportId_17,arg(args,1));
store(&v_expectedTotal_18,arg(args,2));
store(&v_payloadLength_19,arg(args,3));
{
let v_hasWireHeader_20=Cell::new(U);
let v_includesId_21=Cell::new(U);
let v_result_22=Cell::new(U);
store(&v_hasWireHeader_20,{let left={let left={let left=B(c.eq(c.get(v_raw_16.get(),S("length"))?,v_payloadLength_19.get()));if c.truth(left){B(c.cmp(c.get(v_raw_16.get(),S("length"))?,D(2.0))>=0.0)}else{left}};if c.truth(left){{let left={let left=B(c.eq(c.get(v_raw_16.get(),D(0.0))?,D(0.0)));if !c.truth(left){B(c.eq(c.get(v_raw_16.get(),D(0.0))?,c.get(c.load("m_endgame_gear_op1",super::m_endgame_gear_op1::init,"EGG_REPORT")?,S("config"))?))}else{left}};if !c.truth(left){B(c.eq(c.get(v_raw_16.get(),D(0.0))?,c.get(c.load("m_endgame_gear_op1",super::m_endgame_gear_op1::init,"EGG_REPORT")?,S("command"))?))}else{left}}}else{left}};if c.truth(left){{let left={let left={let left=B(c.eq(c.get(v_raw_16.get(),D(1.0))?,D(1.0)));if !c.truth(left){B(c.eq(c.get(v_raw_16.get(),D(1.0))?,D(3.0)))}else{left}};if !c.truth(left){B(c.eq(c.get(v_raw_16.get(),D(1.0))?,D(7.0)))}else{left}};if !c.truth(left){B(c.eq(c.get(v_raw_16.get(),D(1.0))?,D(8.0)))}else{left}}}else{left}});
if c.truth(v_hasWireHeader_20.get()){{
let v_result_23=Cell::new(U);
store(&v_result_23,c.new_(c.global("Uint8Array"),&[c.method(c.global("Math"),S("max"),&[v_expectedTotal_18.get(),c.get(v_raw_16.get(),S("length"))?])?])?);
let _=c.method(v_result_23.get(),S("set"),&[v_raw_16.get()])?;
let _={let obj=v_result_23.get();let key=D(0.0);c.set(obj,key,v_reportId_17.get())?};
return Ok(v_result_23.get());
}}
store(&v_includesId_21,U);
if c.truth({let left=B(c.cmp(v_payloadLength_19.get(),D(0.0))>0.0);if c.truth(left){B(c.eq(c.get(v_raw_16.get(),S("length"))?,v_payloadLength_19.get()))}else{left}}){let _={store(&v_includesId_21,B(false))};}else{if c.truth({let left={let left=B(c.cmp(v_payloadLength_19.get(),D(0.0))>0.0);if c.truth(left){B(c.eq(c.get(v_raw_16.get(),S("length"))?,c.add(v_payloadLength_19.get(),D(1.0))))}else{left}};if c.truth(left){B(c.eq(c.get(v_raw_16.get(),D(0.0))?,v_reportId_17.get()))}else{left}}){let _={store(&v_includesId_21,B(true))};}else{let _={store(&v_includesId_21,{let left=B(c.cmp(c.get(v_raw_16.get(),S("length"))?,D(0.0))>0.0);if c.truth(left){B(c.eq(c.get(v_raw_16.get(),D(0.0))?,v_reportId_17.get()))}else{left}})};}}
store(&v_result_22,c.new_(c.global("Uint8Array"),&[c.method(c.global("Math"),S("max"),&[v_expectedTotal_18.get(),c.add(c.get(v_raw_16.get(),S("length"))?,{if c.truth(v_includesId_21.get()){D(0.0)}else{D(1.0)}})])?])?);
if c.truth(v_includesId_21.get()){let _=c.method(v_result_22.get(),S("set"),&[v_raw_16.get()])?;}else{{

let _={let obj=v_result_22.get();let key=D(0.0);c.set(obj,key,v_reportId_17.get())?};
let _=c.method(v_result_22.get(),S("set"),&[v_raw_16.get(),D(1.0)])?;
}}
return Ok(v_result_22.get());
}
Ok(U)
}
// eggProfileForPid @ 261
fn v_eggProfileForPid_24(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_pid_25=Cell::new(U);
store(&v_pid_25,arg(args,0));
{
let v_profile_26=Cell::new(U);
store(&v_profile_26,c.method(c.load("m_endgame_gear_op1",super::m_endgame_gear_op1::init,"EGG_DEVICE_PROFILES")?,S("get"),&[v_pid_25.get()])?);
if c.truth(B(!c.truth(v_profile_26.get()))){return Err(c.new_(c.global("Error"),&[c.concat(&[S("Unsupported Endgame Gear product 0x"),c.method(v_pid_25.get(),S("toString"),&[D(16.0)])?,S(".")])])?);}
return Ok(v_profile_26.get());
}
Ok(U)
}
// eggExposedFeatures @ 274
fn v_eggExposedFeatures_27(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_profile_28=Cell::new(U);
store(&v_profile_28,arg(args,0));
{
let v_features_29=Cell::new(U);
store(&v_features_29,c.list(&{let mut v_v_30=Vec::new();v_v_30.push(S("dpi-stages"));v_v_30.push(S("polling-rate"));v_v_30.push(S("lift-off-distance"));v_v_30.push(S("motion-sync"));v_v_30.push(S("angle-snapping"));v_v_30.extend(c.items({if c.truth(c.get(v_profile_28.get(),S("advancedSmoothingTuning"))?){c.list(&[])}else{c.list(&[S("ripple-control")])}})?);v_v_30.push(S("slamclick-filter"));v_v_30.push(S("spdt-mode"));v_v_30.push(S("cpi-levels"));v_v_30.push(S("multiclick-filter"));v_v_30.push(S("button-mapping"));v_v_30.push(S("left-handed-mode"));v_v_30.push(S("factory-reset"));v_v_30.push(S("firmware-version"));v_v_30}));
if c.truth(B(!c.eq(c.get(v_profile_28.get(),S("lodGlass"))?,Null))){let _=c.method(v_features_29.get(),S("push"),&[S("glass-mode")])?;}
if c.truth(B(c.eq(c.get(v_profile_28.get(),S("configFamily"))?,S("v2")))){{

let _=c.method(v_features_29.get(),S("push"),&[S("sensor-angle-tuning"),S("force-max-fps"),S("led-lift-off")])?;
}}
if c.truth(c.get(v_profile_28.get(),S("advancedSmoothingTuning"))?){{

let _=c.method(v_features_29.get(),S("push"),&[S("cpi-downshift-tuning"),S("smoothing-tuning")])?;
}}
if c.truth({let left=B(!c.truth(c.get(v_profile_28.get(),S("noMotionJitterFilter"))?));if c.truth(left){B(!c.truth({let left=B(c.eq(c.get(v_profile_28.get(),S("wireless4k"))?,B(true)));if c.truth(left){B(c.eq(c.get(v_profile_28.get(),S("configFamily"))?,S("v2")))}else{left}}))}else{left}}){{

let _=c.method(v_features_29.get(),S("push"),&[S("motion-jitter-filter")])?;
}}
return Ok(v_features_29.get());
}
Ok(U)
}
// eggDecodeSmoothingTuning @ 304
fn v_eggDecodeSmoothingTuning_31(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_byte_32=Cell::new(U);
store(&v_byte_32,arg(args,0));
{
let v_bits_33=Cell::new(U);
store(&v_bits_33,D((c.int(v_byte_32.get())&c.int(D(3.0)))as f64));
if c.truth(B(c.eq(v_bits_33.get(),D(2.0)))){return Ok(S("Force Off"));}
if c.truth(B(c.eq(v_bits_33.get(),D(1.0)))){return Ok(S("Ripple Control On"));}
return Ok(S("Ripple Control Off"));
}
Ok(U)
}
// eggEncodeSmoothingTuning @ 312
fn v_eggEncodeSmoothingTuning_34(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_byte_35=Cell::new(U);
let v_mode_36=Cell::new(U);
store(&v_byte_35,arg(args,0));
store(&v_mode_36,arg(args,1));
{
let v_bits_37=Cell::new(U);
store(&v_bits_37,{if c.truth(B(c.eq(v_mode_36.get(),S("Force Off")))){D(2.0)}else{{if c.truth(B(c.eq(v_mode_36.get(),S("Ripple Control On")))){D(1.0)}else{D(0.0)}}}});
return Ok(D((c.int(D((c.int(v_byte_35.get())&c.int(D((!c.int(D(3.0)))as f64)))as f64))|c.int(v_bits_37.get()))as f64));
}
Ok(U)
}
// eggDecodeCpiDownshift @ 316
fn v_eggDecodeCpiDownshift_38(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_byte_39=Cell::new(U);
store(&v_byte_39,arg(args,0));
{
let v_bits_40=Cell::new(U);
store(&v_bits_40,D((c.int(D((c.int(v_byte_39.get())>>(c.int(D(2.0))&31))as f64))&c.int(D(3.0)))as f64));
if c.truth(B(c.eq(v_bits_40.get(),D(2.0)))){return Ok(S("Force Off"));}
if c.truth(B(c.eq(v_bits_40.get(),D(3.0)))){return Ok(S("Light Timer Only"));}
if c.truth(B(c.eq(v_bits_40.get(),D(1.0)))){return Ok(S("Medium Timer Only"));}
return Ok(S("Default"));
}
Ok(U)
}
// eggEncodeCpiDownshift @ 326
fn v_eggEncodeCpiDownshift_41(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_byte_42=Cell::new(U);
let v_mode_43=Cell::new(U);
store(&v_byte_42,arg(args,0));
store(&v_mode_43,arg(args,1));
{
let v_bits_44=Cell::new(U);
store(&v_bits_44,{if c.truth(B(c.eq(v_mode_43.get(),S("Force Off")))){D(8.0)}else{{if c.truth(B(c.eq(v_mode_43.get(),S("Light Timer Only")))){D(12.0)}else{{if c.truth(B(c.eq(v_mode_43.get(),S("Medium Timer Only")))){D(4.0)}else{D(0.0)}}}}}});
return Ok(D((c.int(D((c.int(v_byte_42.get())&c.int(D((!c.int(D(12.0)))as f64)))as f64))|c.int(v_bits_44.get()))as f64));
}
Ok(U)
}
// eggCpiStep @ 336
fn v_eggCpiStep_45(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_profile_46=Cell::new(U);
let v_cpi_47=Cell::new(U);
store(&v_profile_46,arg(args,0));
store(&v_cpi_47,arg(args,1));
{

return Ok({if c.truth({let left=B(c.eq(c.get(v_profile_46.get(),S("configFamily"))?,S("v2")));if c.truth(left){B(c.cmp(v_cpi_47.get(),D(10000.0))<=0.0)}else{left}}){c.get(v_profile_46.get(),S("cpiStepLow"))?}else{c.get(v_profile_46.get(),S("cpiStepHigh"))?}});
}
Ok(U)
}
// eggClampCpi @ 341
fn v_eggClampCpi_48(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_profile_49=Cell::new(U);
let v_value_50=Cell::new(U);
store(&v_profile_49,arg(args,0));
store(&v_value_50,arg(args,1));
{
let v_clamped_51=Cell::new(U);
let v_step_52=Cell::new(U);
let v_rounded_53=Cell::new(U);
store(&v_clamped_51,c.method(c.global("Math"),S("max"),&[c.get(v_profile_49.get(),S("cpiMin"))?,c.method(c.global("Math"),S("min"),&[c.get(v_profile_49.get(),S("cpiMax"))?,c.method(c.global("Math"),S("round"),&[v_value_50.get()])?])?])?);
store(&v_step_52,c.call(c.load("m_endgame_gear_op1",super::m_endgame_gear_op1::init,"eggCpiStep")?,U,&[v_profile_49.get(),v_clamped_51.get()])?);
store(&v_rounded_53,D(c.num(c.method(c.global("Math"),S("floor"),&[D(c.num(c.add(v_clamped_51.get(),D(c.num(v_step_52.get())/c.num(D(2.0)))))/c.num(v_step_52.get()))])?)*c.num(v_step_52.get())));
return Ok(c.method(c.global("Math"),S("max"),&[c.get(v_profile_49.get(),S("cpiMin"))?,c.method(c.global("Math"),S("min"),&[c.get(v_profile_49.get(),S("cpiMax"))?,v_rounded_53.get()])?])?);
}
Ok(U)
}
// eggIsValidCpi @ 347
fn v_eggIsValidCpi_54(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_profile_55=Cell::new(U);
let v_value_56=Cell::new(U);
store(&v_profile_55,arg(args,0));
store(&v_value_56,arg(args,1));
{

return Ok({let left=c.method(c.global("Number"),S("isInteger"),&[v_value_56.get()])?;if c.truth(left){B(c.eq(v_value_56.get(),c.call(c.load("m_endgame_gear_op1",super::m_endgame_gear_op1::init,"eggClampCpi")?,U,&[v_profile_55.get(),v_value_56.get()])?))}else{left}});
}
Ok(U)
}
// eggDpiOptions @ 350
fn v_eggDpiOptions_57(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_profile_58=Cell::new(U);
store(&v_profile_58,arg(args,0));
{
let v_values_59=Cell::new(U);
store(&v_values_59,c.list(&[]));
{let v_cpi_61=Cell::new(U);store(&v_cpi_61,c.get(v_profile_58.get(),S("cpiMin"))?);'v_loop_60: while c.truth(B(c.cmp(v_cpi_61.get(),c.get(v_profile_58.get(),S("cpiMax"))?)<=0.0)){c.step()?;'v_loop_60_next: {{

let _=c.method(v_values_59.get(),S("push"),&[v_cpi_61.get()])?;
let _={let old=v_cpi_61.get();let new=c.add(old,c.call(c.load("m_endgame_gear_op1",super::m_endgame_gear_op1::init,"eggCpiStep")?,U,&[v_profile_58.get(),c.add(v_cpi_61.get(),D(1.0))])?);store(&v_cpi_61,new);new};
}}}}
return Ok(v_values_59.get());
}
Ok(U)
}
// eggLodOptions @ 358
fn v_eggLodOptions_62(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_profile_63=Cell::new(U);
let v_glassMode_64=Cell::new(U);
store(&v_profile_63,arg(args,0));
store(&v_glassMode_64,arg(args,1));
{

return Ok({if c.truth({let left=v_glassMode_64.get();if c.truth(left){c.get(v_profile_63.get(),S("lodGlass"))?}else{left}}){c.get(v_profile_63.get(),S("lodGlass"))?}else{c.get(v_profile_63.get(),S("lodNormal"))?}});
}
Ok(U)
}
// decodeBcdByte @ 361
fn v_decodeBcdByte_65(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_value_66=Cell::new(U);
store(&v_value_66,arg(args,0));
{
let v_high_67=Cell::new(U);
let v_low_68=Cell::new(U);
store(&v_high_67,D((c.int(v_value_66.get())>>(c.int(D(4.0))&31))as f64));
store(&v_low_68,D((c.int(v_value_66.get())&c.int(D(15.0)))as f64));
return Ok({if c.truth({let left=B(c.cmp(v_high_67.get(),D(9.0))<=0.0);if c.truth(left){B(c.cmp(v_low_68.get(),D(9.0))<=0.0)}else{left}}){c.add(D(c.num(v_high_67.get())*c.num(D(10.0))),v_low_68.get())}else{Null}});
}
Ok(U)
}
// eggFormatFirmwareVersion @ 367
fn v_eggFormatFirmwareVersion_69(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_bytes_70=Cell::new(U);
store(&v_bytes_70,arg(args,0));
{

{'v_loop_71: for elem in c.items(c.list(&[D(17.0),D(16.0),D(18.0),D(2.0),D(4.0),D(6.0)]))?{c.step()?;let v_offset_72=Cell::new(U);store(&v_offset_72,elem);'v_loop_71_next: {{
let v_patch_73=Cell::new(U);
let v_major_74=Cell::new(U);
store(&v_patch_73,c.call(c.load("m_endgame_gear_op1",super::m_endgame_gear_op1::init,"decodeBcdByte")?,U,&[{let left=c.get(v_bytes_70.get(),v_offset_72.get())?;if left.nil(){D(255.0)}else{left}}])?);
store(&v_major_74,c.call(c.load("m_endgame_gear_op1",super::m_endgame_gear_op1::init,"decodeBcdByte")?,U,&[{let left=c.get(v_bytes_70.get(),c.add(v_offset_72.get(),D(1.0)))?;if left.nil(){D(255.0)}else{left}}])?);
if c.truth({let left={let left=B(!c.eq(v_patch_73.get(),Null));if c.truth(left){B(!c.eq(v_major_74.get(),Null))}else{left}};if c.truth(left){B(c.cmp(v_major_74.get(),D(0.0))>0.0)}else{left}}){{

return Ok(c.concat(&[S("V"),v_major_74.get(),S("."),c.method(c.call(c.global("String"),U,&[v_patch_73.get()])?,S("padStart"),&[D(2.0),S("0")])?,S("")]));
}}
}}}}
return Ok(Null);
}
Ok(U)
}
// eggReadUint16LE @ 377
fn v_eggReadUint16LE_75(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_bytes_76=Cell::new(U);
let v_offset_77=Cell::new(U);
store(&v_bytes_76,arg(args,0));
store(&v_offset_77,arg(args,1));
{

return Ok(D((c.int(c.get(v_bytes_76.get(),v_offset_77.get())?)|c.int(D((c.int(c.get(v_bytes_76.get(),c.add(v_offset_77.get(),D(1.0)))?)<<(c.int(D(8.0))&31))as f64)))as f64));
}
Ok(U)
}
// eggWriteUint16LE @ 380
fn v_eggWriteUint16LE_78(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_bytes_79=Cell::new(U);
let v_offset_80=Cell::new(U);
let v_value_81=Cell::new(U);
store(&v_bytes_79,arg(args,0));
store(&v_offset_80,arg(args,1));
store(&v_value_81,arg(args,2));
{

let _={let obj=v_bytes_79.get();let key=v_offset_80.get();c.set(obj,key,D((c.int(v_value_81.get())&c.int(D(255.0)))as f64))?};
let _={let obj=v_bytes_79.get();let key=c.add(v_offset_80.get(),D(1.0));c.set(obj,key,D((c.int(v_value_81.get())>>(c.int(D(8.0))&31))as f64))?};
}
Ok(U)
}
// eggWriteEnabledCpiStages @ 389
fn v_eggWriteEnabledCpiStages_82(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_bytes_83=Cell::new(U);
let v_x_84=Cell::new(U);
let v_y_85=Cell::new(U);
store(&v_bytes_83,arg(args,0));
store(&v_x_84,arg(args,1));
store(&v_y_85,arg(args,2));
{
let v_levels_86=Cell::new(U);
store(&v_levels_86,c.method(c.global("Math"),S("min"),&[c.method(c.global("Math"),S("max"),&[c.get(v_bytes_83.get(),c.get(c.load("m_endgame_gear_op1",super::m_endgame_gear_op1::init,"EGG_OFFSET")?,S("cpiLevels"))?)?,D(1.0)])?,D(4.0)])?);
{let v_level_88=Cell::new(U);store(&v_level_88,D(0.0));'v_loop_87: while c.truth(B(c.cmp(v_level_88.get(),v_levels_86.get())<0.0)){c.step()?;'v_loop_87_next: {{
let v_offset_89=Cell::new(U);
store(&v_offset_89,c.add(c.get(c.load("m_endgame_gear_op1",super::m_endgame_gear_op1::init,"EGG_OFFSET")?,S("firstCpiSplit"))?,D(c.num(v_level_88.get())*c.num(D(5.0)))));
let _={let obj=v_bytes_83.get();let key=v_offset_89.get();c.set(obj,key,{if c.truth(B(c.eq(v_x_84.get(),v_y_85.get()))){D(0.0)}else{D(1.0)}})?};
let _=c.call(c.load("m_endgame_gear_op1",super::m_endgame_gear_op1::init,"eggWriteUint16LE")?,U,&[v_bytes_83.get(),c.add(v_offset_89.get(),D(1.0)),v_x_84.get()])?;
let _=c.call(c.load("m_endgame_gear_op1",super::m_endgame_gear_op1::init,"eggWriteUint16LE")?,U,&[v_bytes_83.get(),c.add(v_offset_89.get(),D(3.0)),v_y_85.get()])?;
}}let _={let old=v_level_88.get();let new=c.add(old,D(1.0));store(&v_level_88,new);new};}}
}
Ok(U)
}
// callback @ 420
fn v_callback_95(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_params_92=caps[0];
let v_index_96=Cell::new(U);
store(&v_index_96,arg(args,0));
Ok({let left=c.get(c.val(v_params_92),v_index_96.get())?;if left.nil(){D(0.0)}else{left}})
}
// callback @ 459
fn v_callback_98(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_p_93=caps[0];
let v___99=Cell::new(U);
let v_index_100=Cell::new(U);
store(&v___99,arg(args,0));
store(&v_index_100,arg(args,1));
Ok(c.call(c.val(v_p_93),U,&[v_index_100.get()])?)
}
// eggDecodeButtonAction @ 419
fn v_eggDecodeButtonAction_90(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_type_91=Cell::new(U);
let v_params_92=c.slot(U);
store(&v_type_91,arg(args,0));
c.assign(v_params_92,arg(args,1));
{
let v_p_93=c.slot(U);
let v_media_94=Cell::new(U);
c.assign(v_p_93,c.func(v_callback_95,false,Some(this),&[v_params_92]));
if c.truth(B(c.eq(v_type_91.get(),D(0.0)))){{
let v_key_97=Cell::new(U);
store(&v_key_97,c.get(c.obj(&[(S("1"),S("mouse-left")),
(S("2"),S("mouse-right")),
(S("4"),S("mouse-middle")),
(S("8"),S("mouse-back")),
(S("16"),S("mouse-forward"))]),c.call(c.val(v_p_93),U,&[D(0.0)])?)?);
if c.truth(v_key_97.get()){return Ok(c.obj(&[(S("key"),v_key_97.get())]));}
}}
if c.truth({let left=B(c.eq(v_type_91.get(),D(1.0)));if c.truth(left){B(c.eq(c.call(c.val(v_p_93),U,&[D(0.0)])?,D(1.0)))}else{left}}){return Ok(c.obj(&[(S("key"),S("scroll-up"))]));}
if c.truth({let left=B(c.eq(v_type_91.get(),D(1.0)));if c.truth(left){B(c.eq(c.call(c.val(v_p_93),U,&[D(0.0)])?,D(255.0)))}else{left}}){return Ok(c.obj(&[(S("key"),S("scroll-down"))]));}
if c.truth(B(c.eq(v_type_91.get(),D(2.0)))){return Ok(c.obj(&[(S("key"),S("keyboard")),
(S("modifiers"),D((c.int(c.call(c.val(v_p_93),U,&[D(0.0)])?)&c.int(D(15.0)))as f64)),
(S("usage"),c.call(c.val(v_p_93),U,&[D(1.0)])?)]));}
if c.truth(B(c.eq(v_type_91.get(),D(9.0)))){return Ok(c.obj(&[(S("key"),S("cpi-loop"))]));}
if c.truth(B(c.eq(v_type_91.get(),D(12.0)))){{

return Ok(c.obj(&[(S("key"),S("fixed-cpi")),
(S("x"),D((c.int(c.call(c.val(v_p_93),U,&[D(1.0)])?)|c.int(D((c.int(c.call(c.val(v_p_93),U,&[D(2.0)])?)<<(c.int(D(8.0))&31))as f64)))as f64)),
(S("y"),D((c.int(c.call(c.val(v_p_93),U,&[D(3.0)])?)|c.int(D((c.int(c.call(c.val(v_p_93),U,&[D(4.0)])?)<<(c.int(D(8.0))&31))as f64)))as f64))]));
}}
if c.truth({let left=B(c.eq(v_type_91.get(),D(24.0)));if c.truth(left){B(c.eq(c.call(c.val(v_p_93),U,&[D(0.0)])?,D(150.0)))}else{left}}){return Ok(c.obj(&[(S("key"),S("browser-home"))]));}
if c.truth({let left=B(c.eq(v_type_91.get(),D(24.0)));if c.truth(left){B(c.eq(c.call(c.val(v_p_93),U,&[D(0.0)])?,D(148.0)))}else{left}}){return Ok(c.obj(&[(S("key"),S("file-explorer"))]));}
store(&v_media_94,c.get(c.obj(&[(S("205"),S("media-play")),
(S("181"),S("media-next")),
(S("182"),S("media-previous")),
(S("226"),S("media-mute")),
(S("233"),S("media-volume-up")),
(S("234"),S("media-volume-down"))]),c.call(c.val(v_p_93),U,&[D(0.0)])?)?);
if c.truth({let left=B(c.eq(v_type_91.get(),D(32.0)));if c.truth(left){v_media_94.get()}else{left}}){return Ok(c.obj(&[(S("key"),v_media_94.get())]));}
if c.truth(B(c.eq(v_type_91.get(),D(255.0)))){return Ok(c.obj(&[(S("key"),S("disabled"))]));}
return Ok(c.obj(&[(S("key"),S("raw")),
(S("rawType"),v_type_91.get()),
(S("rawParams"),c.method(c.global("Array"),S("from"),&[c.obj(&[(S("length"),D(5.0))]),c.func(v_callback_98,false,Some(this),&[v_p_93])])?)]));
}
Ok(U)
}
// callback @ 464
fn v_callback_107(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_result_106=caps[0];
let v_value_108=Cell::new(U);
let v_index_109=Cell::new(U);
store(&v_value_108,arg(args,0));
store(&v_index_109,arg(args,1));
{

let _={let obj=c.val(v_result_106);let key=v_index_109.get();c.set(obj,key,D((c.int(v_value_108.get())&c.int(D(255.0)))as f64))?};
}
Ok(U)
}
// callback @ 462
fn v_callback_104(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_values_105=Cell::new(U);
store(&v_values_105,c.list(args.get(0..).unwrap_or_default()));
{
let v_result_106=c.slot(U);
c.assign(v_result_106,c.list(&[D(0.0),D(0.0),D(0.0),D(0.0),D(0.0)]));
let _=c.method(c.method(v_values_105.get(),S("slice"),&[D(0.0),D(5.0)])?,S("forEach"),&[c.func(v_callback_107,false,Some(this),&[v_result_106])])?;
return Ok(c.val(v_result_106));
}
Ok(U)
}
// eggEncodeButtonAction @ 461
fn v_eggEncodeButtonAction_101(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_action_102=Cell::new(U);
store(&v_action_102,arg(args,0));
{
let v_params_103=Cell::new(U);
store(&v_params_103,c.func(v_callback_104,false,Some(this),&[]));
'v_switch_110:{let disc=c.get(v_action_102.get(),S("key"))?;let start=if c.eq(disc,S("mouse-left")){0}else if c.eq(disc,S("mouse-right")){1}else if c.eq(disc,S("mouse-middle")){2}else if c.eq(disc,S("mouse-back")){3}else if c.eq(disc,S("mouse-forward")){4}else if c.eq(disc,S("scroll-up")){5}else if c.eq(disc,S("scroll-down")){6}else if c.eq(disc,S("keyboard")){7}else if c.eq(disc,S("cpi-loop")){8}else if c.eq(disc,S("fixed-cpi")){9}else if c.eq(disc,S("browser-home")){10}else if c.eq(disc,S("file-explorer")){11}else if c.eq(disc,S("media-play")){12}else if c.eq(disc,S("media-next")){13}else if c.eq(disc,S("media-previous")){14}else if c.eq(disc,S("media-mute")){15}else if c.eq(disc,S("media-volume-up")){16}else if c.eq(disc,S("media-volume-down")){17}else if c.eq(disc,S("disabled")){18}else if c.eq(disc,S("raw")){19}else {20};if start<=0 {return Ok(c.obj(&[(S("type"),D(0.0)),
(S("params"),c.call(v_params_103.get(),U,&[D(1.0)])?)]));}
if start<=1 {return Ok(c.obj(&[(S("type"),D(0.0)),
(S("params"),c.call(v_params_103.get(),U,&[D(2.0)])?)]));}
if start<=2 {return Ok(c.obj(&[(S("type"),D(0.0)),
(S("params"),c.call(v_params_103.get(),U,&[D(4.0)])?)]));}
if start<=3 {return Ok(c.obj(&[(S("type"),D(0.0)),
(S("params"),c.call(v_params_103.get(),U,&[D(8.0)])?)]));}
if start<=4 {return Ok(c.obj(&[(S("type"),D(0.0)),
(S("params"),c.call(v_params_103.get(),U,&[D(16.0)])?)]));}
if start<=5 {return Ok(c.obj(&[(S("type"),D(1.0)),
(S("params"),c.call(v_params_103.get(),U,&[D(1.0)])?)]));}
if start<=6 {return Ok(c.obj(&[(S("type"),D(1.0)),
(S("params"),c.call(v_params_103.get(),U,&[D(255.0)])?)]));}
if start<=7 {return Ok(c.obj(&[(S("type"),D(2.0)),
(S("params"),c.call(v_params_103.get(),U,&[{let left=c.get(v_action_102.get(),S("modifiers"))?;if left.nil(){D(0.0)}else{left}},{let left=c.get(v_action_102.get(),S("usage"))?;if left.nil(){D(0.0)}else{left}}])?)]));}
if start<=8 {return Ok(c.obj(&[(S("type"),D(9.0)),
(S("params"),c.call(v_params_103.get(),U,&[D(241.0)])?)]));}
if start<=9 {{
let v_x_111=Cell::new(U);
let v_y_112=Cell::new(U);
store(&v_x_111,{let left=c.get(v_action_102.get(),S("x"))?;if left.nil(){D(1600.0)}else{left}});
store(&v_y_112,{let left=c.get(v_action_102.get(),S("y"))?;if left.nil(){v_x_111.get()}else{left}});
return Ok(c.obj(&[(S("type"),D(12.0)),
(S("params"),c.call(v_params_103.get(),U,&[D(0.0),v_x_111.get(),D((c.int(v_x_111.get())>>(c.int(D(8.0))&31))as f64),v_y_112.get(),D((c.int(v_y_112.get())>>(c.int(D(8.0))&31))as f64)])?)]));
}}
if start<=10 {return Ok(c.obj(&[(S("type"),D(24.0)),
(S("params"),c.call(v_params_103.get(),U,&[D(150.0)])?)]));}
if start<=11 {return Ok(c.obj(&[(S("type"),D(24.0)),
(S("params"),c.call(v_params_103.get(),U,&[D(148.0)])?)]));}
if start<=12 {return Ok(c.obj(&[(S("type"),D(32.0)),
(S("params"),c.call(v_params_103.get(),U,&[D(205.0)])?)]));}
if start<=13 {return Ok(c.obj(&[(S("type"),D(32.0)),
(S("params"),c.call(v_params_103.get(),U,&[D(181.0)])?)]));}
if start<=14 {return Ok(c.obj(&[(S("type"),D(32.0)),
(S("params"),c.call(v_params_103.get(),U,&[D(182.0)])?)]));}
if start<=15 {return Ok(c.obj(&[(S("type"),D(32.0)),
(S("params"),c.call(v_params_103.get(),U,&[D(226.0)])?)]));}
if start<=16 {return Ok(c.obj(&[(S("type"),D(32.0)),
(S("params"),c.call(v_params_103.get(),U,&[D(233.0)])?)]));}
if start<=17 {return Ok(c.obj(&[(S("type"),D(32.0)),
(S("params"),c.call(v_params_103.get(),U,&[D(234.0)])?)]));}
if start<=18 {return Ok(c.obj(&[(S("type"),D(255.0)),
(S("params"),c.call(v_params_103.get(),U,&[])?)]));}
if start<=19 {return Ok(Null);}}
}
Ok(U)
}
// callback @ 501
fn v_callback_117(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_label_118=Cell::new(U);
let v_v_119=arg(args,0);store(&v_label_118,c.get(v_v_119,D(1.0))?);
Ok(v_label_118.get())
}
// callback @ 501
fn v_callback_120(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_action_114=caps[0];
let v_mask_121=Cell::new(U);
let v_v_122=arg(args,0);store(&v_mask_121,c.get(v_v_122,D(0.0))?);
Ok(D((c.int({let left=c.get(c.val(v_action_114),S("modifiers"))?;if left.nil(){D(0.0)}else{left}})&c.int(v_mask_121.get()))as f64))
}
// callback @ 508
fn v_callback_124(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_action_114=caps[0];
let v_option_125=Cell::new(U);
store(&v_option_125,arg(args,0));
Ok(B(c.eq(c.get(v_option_125.get(),S("key"))?,c.get(c.val(v_action_114),S("key"))?)))
}
// eggButtonActionLabel @ 494
fn v_eggButtonActionLabel_113(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_action_114=c.slot(U);
c.assign(v_action_114,arg(args,0));
{

if c.truth(B(c.eq(c.get(c.val(v_action_114),S("key"))?,S("raw")))){return Ok(S("Custom (preserved)"));}
if c.truth(B(c.eq(c.get(c.val(v_action_114),S("key"))?,S("keyboard")))){{
let v_modifiers_115=Cell::new(U);
let v_parts_116=Cell::new(U);
store(&v_modifiers_115,c.list(&[c.list(&[D(1.0),S("Ctrl")]),c.list(&[D(2.0),S("Shift")]),c.list(&[D(4.0),S("Alt")]),c.list(&[D(8.0),S("Win")])]));
store(&v_parts_116,c.method(c.method(v_modifiers_115.get(),S("filter"),&[c.func(v_callback_120,false,Some(this),&[v_action_114])])?,S("map"),&[c.func(v_callback_117,false,Some(this),&[])])?);
let _=c.method(v_parts_116.get(),S("push"),&[{if c.truth(c.get(c.val(v_action_114),S("usage"))?){c.concat(&[S("HID 0x"),c.method(c.method(c.get(c.val(v_action_114),S("usage"))?,S("toString"),&[D(16.0)])?,S("padStart"),&[D(2.0),S("0")])?,S("")])}else{S("Unassigned")}}])?;
return Ok(c.method(v_parts_116.get(),S("join"),&[S(" + ")])?);
}}
if c.truth(B(c.eq(c.get(c.val(v_action_114),S("key"))?,S("fixed-cpi")))){{

return Ok({if c.truth(B(c.eq(c.get(c.val(v_action_114),S("x"))?,c.get(c.val(v_action_114),S("y"))?))){c.concat(&[S("CPI "),c.get(c.val(v_action_114),S("x"))?,S("")])}else{c.concat(&[S("X "),c.get(c.val(v_action_114),S("x"))?,S(" / Y "),c.get(c.val(v_action_114),S("y"))?,S("")])}});
}}
return Ok({let left='v_opt_123: {c.get({let optional=c.method(c.load("m_endgame_gear_op1",super::m_endgame_gear_op1::init,"EGG_BUTTON_ACTION_OPTIONS")?,S("find"),&[c.func(v_callback_124,false,Some(this),&[v_action_114])])?;if optional.nil(){break 'v_opt_123 U;}optional},S("label"))?};if left.nil(){c.get(c.val(v_action_114),S("key"))?}else{left}});
}
Ok(U)
}
// eggIsPlainLeftAction @ 510
fn v_eggIsPlainLeftAction_126(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_bytes_127=Cell::new(U);
store(&v_bytes_127,arg(args,0));
{

return Ok({let left={let left=B(c.eq(c.get(v_bytes_127.get(),D(0.0))?,D(0.0)));if c.truth(left){B(c.eq(c.get(v_bytes_127.get(),D(1.0))?,D(1.0)))}else{left}};if c.truth(left){B(!c.truth(c.method(c.method(v_bytes_127.get(),S("slice"),&[D(2.0),D(6.0)])?,S("some"),&[c.global("Boolean")])?))}else{left}});
}
Ok(U)
}
// eggButtonControlOffset @ 515
fn v_eggButtonControlOffset_128(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_button_129=Cell::new(U);
store(&v_button_129,arg(args,0));
{
let v_index_130=Cell::new(U);
store(&v_index_130,c.get(c.load("m_endgame_gear_op1",super::m_endgame_gear_op1::init,"BUTTON_CONTROL_INDEX")?,v_button_129.get())?);
return Ok({if c.truth({let left=B(c.eq(v_index_130.get(),Null));if !c.truth(left){B(c.eq(v_index_130.get(),U))}else{left}}){Null}else{c.add(c.get(c.load("m_endgame_gear_op1",super::m_endgame_gear_op1::init,"EGG_OFFSET")?,S("firstButton"))?,D(c.num(v_index_130.get())*c.num(D(7.0))))}});
}
Ok(U)
}
// eggButtonMappingOffset @ 519
fn v_eggButtonMappingOffset_131(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_button_132=Cell::new(U);
let v_leftHanded_133=Cell::new(U);
store(&v_button_132,arg(args,0));
store(&v_leftHanded_133,arg(args,1));
{
let v_index_134=Cell::new(U);
if c.truth(B(c.eq(v_button_132.get(),D(0.0)))){return Ok({if c.truth(v_leftHanded_133.get()){c.get(c.load("m_endgame_gear_op1",super::m_endgame_gear_op1::init,"EGG_OFFSET")?,S("handedButton"))?}else{Null}});}
if c.truth({let left=B(c.eq(v_button_132.get(),D(1.0)));if c.truth(left){v_leftHanded_133.get()}else{left}}){return Ok(Null);}
store(&v_index_134,c.get(c.load("m_endgame_gear_op1",super::m_endgame_gear_op1::init,"BUTTON_MAPPING_INDEX")?,v_button_132.get())?);
return Ok({if c.truth({let left=B(c.eq(v_index_134.get(),Null));if !c.truth(left){B(c.eq(v_index_134.get(),U))}else{left}}){Null}else{c.add(c.add(c.get(c.load("m_endgame_gear_op1",super::m_endgame_gear_op1::init,"EGG_OFFSET")?,S("firstButton"))?,D(c.num(v_index_134.get())*c.num(D(7.0)))),D(1.0))}});
}
Ok(U)
}
