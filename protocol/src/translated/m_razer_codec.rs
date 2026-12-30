// Native Rust port of @openmouse/protocol 0.92.0. AGPL-3.0-or-later. See tools/translate.mjs.
// razer/codec.js
use crate::*;
pub(super) fn init(c:&Ctx)->R{
let this=U;
c.define("m_razer_codec","razerSetDpiCommand",c.func(v_razerSetDpiCommand_1,false,None,&[]));
c.define("m_razer_codec","razerReadDpiCommand",c.func(v_razerReadDpiCommand_7,false,None,&[]));
c.define("m_razer_codec","razerReadDpiStagesCommand",c.func(v_razerReadDpiStagesCommand_11,false,None,&[]));
c.define("m_razer_codec","razerSetDpiStagesCommand",c.func(v_razerSetDpiStagesCommand_15,false,None,&[]));
c.define("m_razer_codec","razerSetSleepTimeoutCommand",c.func(v_razerSetSleepTimeoutCommand_30,false,None,&[]));
c.define("m_razer_codec","razerSetLowPowerThresholdCommand",c.func(v_razerSetLowPowerThresholdCommand_33,false,None,&[]));
c.define("m_razer_codec","pollingDivisor",c.func(v_pollingDivisor_36,false,None,&[]));
c.define("m_razer_codec","razerSetLegacyPollingCommand",c.func(v_razerSetLegacyPollingCommand_40,false,None,&[]));
c.define("m_razer_codec","razerSetExtendedPollingCommand",c.func(v_razerSetExtendedPollingCommand_43,false,None,&[]));
c.define("m_razer_codec","parseRazerColor",c.func(v_parseRazerColor_46,false,None,&[]));
c.define("m_razer_codec","razerSetExtendedEffectCommand",c.func(v_razerSetExtendedEffectCommand_50,false,None,&[]));
c.define("m_razer_codec","razerSetStandardEffectCommand",c.func(v_razerSetStandardEffectCommand_60,false,None,&[]));
c.define("m_razer_codec","razerSetStandardCustomEffectCommand",c.func(v_razerSetStandardCustomEffectCommand_77,false,None,&[]));
c.define("m_razer_codec","razerSetOneRowCustomFrameCommand",c.func(v_razerSetOneRowCustomFrameCommand_78,false,None,&[]));
c.define("m_razer_codec","razerSetBacklightBrightnessCommand",c.func(v_razerSetBacklightBrightnessCommand_84,false,None,&[]));
c.define("m_razer_codec","decodeBacklightBrightness",c.func(v_decodeBacklightBrightness_86,false,None,&[]));
c.define("m_razer_codec","razerReadExtendedBrightnessCommand",c.func(v_razerReadExtendedBrightnessCommand_88,false,None,&[]));
c.define("m_razer_codec","razerSetExtendedBrightnessCommand",c.func(v_razerSetExtendedBrightnessCommand_92,false,None,&[]));
c.define("m_razer_codec","razerReadExtendedEffectCommand",c.func(v_razerReadExtendedEffectCommand_97,false,None,&[]));
c.define("m_razer_codec","formatHexColor",c.func(v_formatHexColor_101,false,None,&[]));
c.define("m_razer_codec","decodeExtendedEffect",c.func(v_decodeExtendedEffect_107,false,None,&[]));
c.define("m_razer_codec","razerSetExtendedCustomFrameCommand",c.func(v_razerSetExtendedCustomFrameCommand_113,false,None,&[]));
c.define("m_razer_codec","razerSetExtendedCustomEffectCommand",c.func(v_razerSetExtendedCustomEffectCommand_124,false,None,&[]));
c.define("m_razer_codec","isRazerGetter",c.func(v_isRazerGetter_125,false,None,&[]));
c.define("m_razer_codec","razerChecksum",c.func(v_razerChecksum_127,false,None,&[]));
c.define("m_razer_codec","encodeRazerRequest",c.func(v_encodeRazerRequest_132,false,None,&[]));
c.define("m_razer_codec","describe",c.func(v_describe_137,false,None,&[]));
c.define("m_razer_codec","decodeRazerResponse",c.func(v_decodeRazerResponse_143,false,None,&[]));
c.define("m_razer_codec","decodeFirmwareVersion",c.func(v_decodeFirmwareVersion_148,false,None,&[]));
c.define("m_razer_codec","decodeSerial",c.func(v_decodeSerial_150,false,None,&[]));
c.define("m_razer_codec","decodeBatteryPercent",c.func(v_decodeBatteryPercent_155,false,None,&[]));
c.define("m_razer_codec","decodeLowPowerThreshold",c.func(v_decodeLowPowerThreshold_157,false,None,&[]));
c.define("m_razer_codec","encodeBatteryLevel",c.func(v_encodeBatteryLevel_159,false,None,&[]));
c.define("m_razer_codec","decodeCharging",c.func(v_decodeCharging_161,false,None,&[]));
c.define("m_razer_codec","decodeSleepTimeout",c.func(v_decodeSleepTimeout_163,false,None,&[]));
c.define("m_razer_codec","decodeDpi",c.func(v_decodeDpi_165,false,None,&[]));
c.define("m_razer_codec","decodeDpiStages",c.func(v_decodeDpiStages_167,false,None,&[]));
c.define("m_razer_codec","decodeLiftOff",c.func(v_decodeLiftOff_174,false,None,&[]));
c.define("m_razer_codec","razerMaxLanding",c.func(v_razerMaxLanding_176,false,None,&[]));
c.define("m_razer_codec","razerSetTrackingDistanceCommand",c.func(v_razerSetTrackingDistanceCommand_178,false,None,&[]));
c.define("m_razer_codec","razerEnableAsymmetricLiftOffCommand",c.func(v_razerEnableAsymmetricLiftOffCommand_182,false,None,&[]));
c.define("m_razer_codec","razerEnableAsymmetricLiftOffCanonicalCommand",c.func(v_razerEnableAsymmetricLiftOffCanonicalCommand_184,false,None,&[]));
c.define("m_razer_codec","razerEnableSensorCalibrationCommand",c.func(v_razerEnableSensorCalibrationCommand_186,false,None,&[]));
c.define("m_razer_codec","razerSetLiftOffCommand",c.func(v_razerSetLiftOffCommand_187,false,None,&[]));
c.define("m_razer_codec","decodeLegacyPollingRate",c.func(v_decodeLegacyPollingRate_191,false,None,&[]));
c.define("m_razer_codec","decodeExtendedPollingRate",c.func(v_decodeExtendedPollingRate_193,false,None,&[]));
c.define("m_razer_codec","razerButtonControlIndex",c.func(v_razerButtonControlIndex_195,false,None,&[]));
c.define("m_razer_codec","razerEncodeButtonMapping",c.func(v_razerEncodeButtonMapping_198,false,None,&[]));
c.define("m_razer_codec","razerDecodeButtonMapping",c.func(v_razerDecodeButtonMapping_201,false,None,&[]));
c.define("m_razer_codec","razerReadKeymapTableCommand",c.func(v_razerReadKeymapTableCommand_210,false,None,&[]));
c.define("m_razer_codec","razerDecodeKeymapTable",c.func(v_razerDecodeKeymapTable_215,false,None,&[]));
c.define("m_razer_codec","razerReadButtonMappingCommand",c.func(v_razerReadButtonMappingCommand_234,false,None,&[]));
c.define("m_razer_codec","razerSetButtonMappingCommand",c.func(v_razerSetButtonMappingCommand_239,false,None,&[]));
c.define("m_razer_codec","razerKeyLabel",c.func(v_razerKeyLabel_249,false,None,&[]));
c.define("m_razer_codec","razerSetKeyboardMappingCommand",c.func(v_razerSetKeyboardMappingCommand_253,false,None,&[]));
c.define("m_razer_codec","razerDecodeDpiAction",c.func(v_razerDecodeDpiAction_259,false,None,&[]));
c.define("m_razer_codec","razerDecodeKeyboardMapping",c.func(v_razerDecodeKeyboardMapping_261,false,None,&[]));
c.define("m_razer_codec","razerButtonRecordIsFor",c.func(v_razerButtonRecordIsFor_263,false,None,&[]));
c.define("m_razer_codec","razerButtonActionMatches",c.func(v_razerButtonActionMatches_266,false,None,&[]));
c.define("m_razer_codec","razerDecodeNagaButtonAction",c.func(v_razerDecodeNagaButtonAction_272,false,None,&[]));
c.define("m_razer_codec","assertNagaControl",c.func(v_assertNagaControl_290,false,None,&[]));
c.define("m_razer_codec","razerSetNagaButtonCommand",c.func(v_razerSetNagaButtonCommand_293,false,None,&[]));
c.define("m_razer_codec","razerSetNagaKeyboardCommand",c.func(v_razerSetNagaKeyboardCommand_303,false,None,&[]));
c.define("m_razer_codec","razerReadToggleControlCommand",c.func(v_razerReadToggleControlCommand_308,false,None,&[]));
c.define("m_razer_codec","razerDecodeToggleControl",c.func(v_razerDecodeToggleControl_311,false,None,&[]));
c.define("m_razer_codec","razerSetToggleControlCommand",c.func(v_razerSetToggleControlCommand_322,false,None,&[]));
c.define("m_razer_codec","razerReadAngleTuningCommand",c.func(v_razerReadAngleTuningCommand_332,false,None,&[]));
c.define("m_razer_codec","razerSetAngleTuningCommand",c.func(v_razerSetAngleTuningCommand_335,false,None,&[]));
c.define("m_razer_codec","decodeAngleTuning",c.func(v_decodeAngleTuning_341,false,None,&[]));
c.define("m_razer_codec","razerReadDynamicSensitivityStateCommand",c.func(v_razerReadDynamicSensitivityStateCommand_344,false,None,&[]));
c.define("m_razer_codec","razerSetDynamicSensitivityStateCommand",c.func(v_razerSetDynamicSensitivityStateCommand_347,false,None,&[]));
c.define("m_razer_codec","decodeDynamicSensitivityState",c.func(v_decodeDynamicSensitivityState_351,false,None,&[]));
c.define("m_razer_codec","razerReadDynamicSensitivityModeCommand",c.func(v_razerReadDynamicSensitivityModeCommand_353,false,None,&[]));
c.define("m_razer_codec","razerSetDynamicSensitivityModeCommand",c.func(v_razerSetDynamicSensitivityModeCommand_356,false,None,&[]));
c.define("m_razer_codec","decodeDynamicSensitivityMode",c.func(v_decodeDynamicSensitivityMode_360,false,None,&[]));
c.define("m_razer_codec","razerReadDynamicSensitivityCurveChunkCommand",c.func(v_razerReadDynamicSensitivityCurveChunkCommand_362,false,None,&[]));
c.define("m_razer_codec","razerSetDynamicSensitivityCurveChunkCommand",c.func(v_razerSetDynamicSensitivityCurveChunkCommand_370,false,None,&[]));
c.define("m_razer_codec","decodeDynamicSensitivityCurveChunk",c.func(v_decodeDynamicSensitivityCurveChunk_383,false,None,&[]));
c.define("m_razer_codec","validateRazerDynamicSensitivityPoints",c.func(v_validateRazerDynamicSensitivityPoints_393,false,None,&[]));
c.define("m_razer_codec","fritschCarlsonEndSlope",c.func(v_fritschCarlsonEndSlope_399,false,None,&[]));
c.define("m_razer_codec","razerSampleDynamicSensitivityCurve",c.func(v_razerSampleDynamicSensitivityCurve_405,false,None,&[]));
c.define("m_razer_codec","razerApproximateControlPointsFromCurve",c.func(v_razerApproximateControlPointsFromCurve_446,false,None,&[]));
c.define("m_razer_codec","RAZER_REPORT_ID",D(0.0));
c.define("m_razer_codec","RAZER_PACKET_LENGTH",D(90.0));
c.define("m_razer_codec","RAZER_TRANSACTION_ID_FF",D(255.0));
c.define("m_razer_codec","RAZER_TRANSACTION_ID_3F",D(63.0));
c.define("m_razer_codec","RAZER_TRANSACTION_ID_1F",D(31.0));
c.define("m_razer_codec","RAZER_TRANSACTION_ID",c.load("m_razer_codec",super::m_razer_codec::init,"RAZER_TRANSACTION_ID_1F")?);
c.define("m_razer_codec","RAZER_BUTTON_TRANSACTION_ID",D(16.0));
c.define("m_razer_codec","ARGS_OFFSET",D(8.0));
c.define("m_razer_codec","CHECKSUM_INDEX",D(88.0));
c.define("m_razer_codec","CHECKSUM_FIRST",D(2.0));
c.define("m_razer_codec","CHECKSUM_LAST",D(88.0));
c.define("m_razer_codec","STAGE_OFFSET",D(3.0));
c.define("m_razer_codec","STAGE_LENGTH",D(7.0));
c.define("m_razer_codec","BATTERY_SCALE",D(255.0));
c.define("m_razer_codec","RAZER_STATUS",c.obj(&[(S("busy"),D(1.0)),
(S("ok"),D(2.0)),
(S("failure"),D(3.0)),
(S("timeout"),D(4.0)),
(S("unsupported"),D(5.0))]));
c.define("m_razer_codec","RAZER_STORAGE",D(1.0));
c.define("m_razer_codec","RAZER_LED",c.obj(&[(S("all"),D(0.0)),
(S("scrollWheel"),D(1.0)),
(S("logo"),D(4.0)),
(S("underglow"),D(10.0))]));
c.define("m_razer_codec","RAZER_LED_LOGO",c.get(c.load("m_razer_codec",super::m_razer_codec::init,"RAZER_LED")?,S("logo"))?);
c.define("m_razer_codec","RAZER_READ",c.obj(&[(S("firmware"),c.obj(&[(S("commandClass"),D(0.0)),
(S("commandId"),D(129.0)),
(S("dataSize"),D(2.0))])),
(S("serial"),c.obj(&[(S("commandClass"),D(0.0)),
(S("commandId"),D(130.0)),
(S("dataSize"),D(22.0))])),
(S("battery"),c.obj(&[(S("commandClass"),D(7.0)),
(S("commandId"),D(128.0)),
(S("dataSize"),D(2.0))])),
(S("charging"),c.obj(&[(S("commandClass"),D(7.0)),
(S("commandId"),D(132.0)),
(S("dataSize"),D(2.0))])),
(S("sleepTimeout"),c.obj(&[(S("commandClass"),D(7.0)),
(S("commandId"),D(131.0)),
(S("dataSize"),D(2.0))])),
(S("lowPowerThreshold"),c.obj(&[(S("commandClass"),D(7.0)),
(S("commandId"),D(129.0)),
(S("dataSize"),D(2.0))])),
(S("dpi"),c.obj(&[(S("commandClass"),D(4.0)),
(S("commandId"),D(133.0)),
(S("dataSize"),D(7.0)),
(S("args"),c.list(&[c.load("m_razer_codec",super::m_razer_codec::init,"RAZER_STORAGE")?]))])),
(S("dpiStages"),c.obj(&[(S("commandClass"),D(4.0)),
(S("commandId"),D(134.0)),
(S("dataSize"),D(38.0)),
(S("args"),c.list(&[D(0.0)]))])),
(S("pollingRate"),c.obj(&[(S("commandClass"),D(0.0)),
(S("commandId"),D(133.0)),
(S("dataSize"),D(1.0))])),
(S("pollingRateExtended"),c.obj(&[(S("commandClass"),D(0.0)),
(S("commandId"),D(192.0)),
(S("dataSize"),D(2.0)),
(S("args"),c.list(&[D(0.0)]))])),
(S("liftOff"),c.obj(&[(S("commandClass"),D(11.0)),
(S("commandId"),D(133.0)),
(S("dataSize"),D(5.0))])),
(S("buttonMapping"),c.obj(&[(S("commandClass"),D(2.0)),
(S("commandId"),D(140.0)),
(S("dataSize"),D(10.0))]))]));
c.define("m_razer_codec","RAZER_WRITE",c.obj(&[(S("dpi"),c.obj(&[(S("commandClass"),D(4.0)),
(S("commandId"),D(5.0)),
(S("dataSize"),D(7.0))])),
(S("dpiStages"),c.obj(&[(S("commandClass"),D(4.0)),
(S("commandId"),D(6.0)),
(S("dataSize"),D(38.0))])),
(S("pollingRate"),c.obj(&[(S("commandClass"),D(0.0)),
(S("commandId"),D(5.0)),
(S("dataSize"),D(1.0))])),
(S("pollingRateExtended"),c.obj(&[(S("commandClass"),D(0.0)),
(S("commandId"),D(64.0)),
(S("dataSize"),D(2.0))])),
(S("liftOff"),c.obj(&[(S("commandClass"),D(11.0)),
(S("commandId"),D(5.0)),
(S("dataSize"),D(10.0))])),
(S("sensorSetting"),c.obj(&[(S("commandClass"),D(11.0)),
(S("commandId"),D(11.0)),
(S("dataSize"),D(4.0))])),
(S("sleepTimeout"),c.obj(&[(S("commandClass"),D(7.0)),
(S("commandId"),D(3.0)),
(S("dataSize"),D(2.0))])),
(S("lowPowerThreshold"),c.obj(&[(S("commandClass"),D(7.0)),
(S("commandId"),D(1.0)),
(S("dataSize"),D(2.0))])),
(S("buttonMapping"),c.obj(&[(S("commandClass"),D(2.0)),
(S("commandId"),D(12.0)),
(S("dataSize"),D(10.0)),
(S("transactionId"),c.load("m_razer_codec",super::m_razer_codec::init,"RAZER_BUTTON_TRANSACTION_ID")?)]))]));
c.define("m_razer_codec","RAZER_MAX_DPI_STAGES",D(5.0));
c.define("m_razer_codec","RAZER_EFFECT",c.obj(&[(S("off"),D(0.0)),
(S("static"),D(1.0)),
(S("spectrum"),D(3.0)),
(S("wave"),D(4.0)),
(S("reactive"),D(5.0)),
(S("breathing-random"),D(2.0)),
(S("breathing-single"),D(2.0)),
(S("breathing-dual"),D(2.0))]));
c.define("m_razer_codec","RAZER_EFFECT_SPEED",c.obj(&[(S("1"),D(1.0)),
(S("2"),D(2.0)),
(S("3"),D(3.0)),
(S("4"),D(4.0))]));
c.define("m_razer_codec","RAZER_STANDARD_EFFECT",c.obj(&[(S("off"),D(0.0)),
(S("wave"),D(1.0)),
(S("reactive"),D(2.0)),
(S("breathing"),D(3.0)),
(S("spectrum"),D(4.0)),
(S("static"),D(6.0))]));
c.define("m_razer_codec","BREATHING_SINGLE",D(1.0));
c.define("m_razer_codec","BREATHING_DUAL",D(2.0));
c.define("m_razer_codec","BREATHING_RANDOM",D(3.0));
c.define("m_razer_codec","WAVE_DIRECTION",D(1.0));
c.define("m_razer_codec","WAVE_SPEED",D(40.0));
c.define("m_razer_codec","RAZER_LED_BACKLIGHT",D(5.0));
c.define("m_razer_codec","BRIGHTNESS_SCALE",D(255.0));
c.define("m_razer_codec","RAZER_BACKLIGHT_BRIGHTNESS_READ",c.obj(&[(S("commandClass"),D(3.0)),
(S("commandId"),D(131.0)),
(S("dataSize"),D(3.0)),
(S("args"),c.list(&[c.load("m_razer_codec",super::m_razer_codec::init,"RAZER_STORAGE")?,c.load("m_razer_codec",super::m_razer_codec::init,"RAZER_LED_BACKLIGHT")?]))]));
c.define("m_razer_codec","RazerProtocolError",{let class=c.class("RazerProtocolError",c.global("Error"),c.func(v_RazerProtocolError_fields_470,false,None,&[]),c.func(v_RazerProtocolError_constructor_464,false,None,&[]),&[]);class});
c.define("m_razer_codec","RAZER_TRACKING_DISTANCES",c.list(&[S("Low"),S("Medium"),S("High")]));
c.define("m_razer_codec","RAZER_LIFT_OFF_MIN",D(2.0));
c.define("m_razer_codec","RAZER_LIFT_OFF_MAX",D(26.0));
c.define("m_razer_codec","RAZER_LANDING_MIN",D(1.0));
c.define("m_razer_codec","RAZER_LANDING_MAX",D(25.0));
c.define("m_razer_codec","RAZER_SENSOR_SELECTOR",D(4.0));
c.define("m_razer_codec","RAZER_SENSOR_SETTING",c.obj(&[(S("trackingDistance"),D(1.0)),
(S("asymmetric"),D(4.0))]));
c.define("m_razer_codec","RAZER_STANDARD_LAYER",D(0.0));
c.define("m_razer_codec","RAZER_HYPERSHIFT_LAYER",D(1.0));
c.define("m_razer_codec","RAZER_BUTTON_CONTROLS",c.list(&[S("leftClick"),S("rightClick"),S("mouse4"),S("mouse5")]));
c.define("m_razer_codec","VIPER_MINI_BUTTON_CONTROLS",c.list(&[S("leftClick"),S("scrollClick"),S("rightClick"),S("mouse4"),S("mouse5"),S("dpiButton")]));
c.define("m_razer_codec","RAZER_BUTTON_CONTROL_INDEX",c.literal("{\"leftClick\":1,\"scrollClick\":3,\"rightClick\":2,\"mouse4\":4,\"mouse5\":5,\"dpiButton\":96,\"wheelUp\":9,\"wheelDown\":10,\"topButton1\":11,\"topButton2\":12,\"tiltLeft\":52,\"tiltRight\":53,\"side1\":64,\"side2\":65,\"side3\":66,\"side4\":67,\"side5\":68,\"side6\":69,\"side7\":70,\"side8\":71,\"side9\":72,\"side10\":73,\"side11\":74,\"side12\":75}")?);
c.define("m_razer_codec","RAZER_BUTTON_MAPPINGS",c.list(&[S("Left Click"),S("Right Click"),S("Mouse Button 4"),S("Mouse Button 5"),S("Disabled")]));
c.define("m_razer_codec","VIPER_MINI_BUTTON_MAPPINGS",c.list(&[S("Left Click"),S("Middle Click"),S("Right Click"),S("Mouse Button 4"),S("Mouse Button 5"),S("Hypershift"),S("Disabled")]));
c.define("m_razer_codec","RAZER_BUTTON_CONTROL_LABEL",c.literal("{\"leftClick\":\"Left Click\",\"scrollClick\":\"Middle Click\",\"rightClick\":\"Right Click\",\"mouse4\":\"Mouse Button 4\",\"mouse5\":\"Mouse Button 5\",\"dpiButton\":\"DPI Button\",\"wheelUp\":\"Wheel Up\",\"wheelDown\":\"Wheel Down\",\"tiltLeft\":\"Wheel Tilt Left\",\"tiltRight\":\"Wheel Tilt Right\",\"topButton1\":\"Top Button 1\",\"topButton2\":\"Top Button 2\",\"side1\":\"Side Button 1\",\"side2\":\"Side Button 2\",\"side3\":\"Side Button 3\",\"side4\":\"Side Button 4\",\"side5\":\"Side Button 5\",\"side6\":\"Side Button 6\",\"side7\":\"Side Button 7\",\"side8\":\"Side Button 8\",\"side9\":\"Side Button 9\",\"side10\":\"Side Button 10\",\"side11\":\"Side Button 11\",\"side12\":\"Side Button 12\"}")?);
c.define("m_razer_codec","RAZER_CONTROL_MAPPING_LABEL",c.obj(&[(S("leftClick"),S("Left Click")),
(S("scrollClick"),S("Middle Click")),
(S("rightClick"),S("Right Click")),
(S("mouse4"),S("Mouse Button 4")),
(S("mouse5"),S("Mouse Button 5"))]));
c.define("m_razer_codec","RAZER_MAPPING_CONTROL",c.method(c.global("Object"),S("fromEntries"),&[c.method(c.method(c.global("Object"),S("entries"),&[c.load("m_razer_codec",super::m_razer_codec::init,"RAZER_CONTROL_MAPPING_LABEL")?])?,S("map"),&[c.func(v_callback_471,false,Some(this),&[])])?])?);
c.define("m_razer_codec","KEYMAP_CONTROL_IDS",c.new_(c.global("Set"),&[c.list(&[D(1.0),D(2.0),D(3.0),D(4.0),D(5.0),D(96.0),D(9.0),D(10.0)])])?);
c.define("m_razer_codec","RAZER_KEYMAP_TABLE_START",D(11.0));
c.define("m_razer_codec","RAZER_LOCKED_BUTTON_CONTROL",S("leftClick"));
c.define("m_razer_codec","RAZER_KEY_MODIFIERS",c.obj(&[(S("ctrl"),D(1.0)),
(S("shift"),D(2.0)),
(S("alt"),D(4.0)),
(S("meta"),D(8.0))]));
c.define("m_razer_codec","RAZER_KEY_NAMES",c.call(c.func(v_callback_475,false,Some(this),&[]),U,&[])?);
c.define("m_razer_codec","RAZER_DPI_ACTION_LABELS",c.obj(&[(S("1"),S("DPI Up")),
(S("2"),S("DPI Down")),
(S("6"),S("DPI Up Wrap")),
(S("7"),S("DPI Down Wrap"))]));
c.define("m_razer_codec","NAGA_V2_HYPERSPEED_BUTTON_CONTROLS",c.literal("[\"leftClick\",\"scrollClick\",\"rightClick\",\"wheelUp\",\"wheelDown\",\"tiltLeft\",\"tiltRight\",\"topButton1\",\"topButton2\",\"side1\",\"side2\",\"side3\",\"side4\",\"side5\",\"side6\",\"side7\",\"side8\",\"side9\",\"side10\",\"side11\",\"side12\"]")?);
c.define("m_razer_codec","NAGA_ACTIONS",c.literal("[[\"Left Click\",[1,1,1]],[\"Right Click\",[1,1,2]],[\"Middle Click\",[1,1,3]],[\"Mouse Button 4\",[1,1,4]],[\"Mouse Button 5\",[1,1,5]],[\"Scroll Up\",[1,1,9]],[\"Scroll Down\",[1,1,10]],[\"Tilt Left\",[14,1,104,0,20]],[\"Tilt Right\",[14,1,105,0,20]],[\"Volume Up\",[10,2,0,233]],[\"Volume Down\",[10,2,0,234]],[\"Mute\",[10,2,0,226]],[\"Play/Pause\",[10,2,0,205]],[\"Next Track\",[10,2,0,181]],[\"Previous Track\",[10,2,0,182]],[\"DPI Up\",[6,1,1]],[\"DPI Down\",[6,1,2]],[\"DPI Up Wrap\",[6,1,6]],[\"Hypershift\",[12,1,1]],[\"Disabled\",[0,0]]]")?);
c.define("m_razer_codec","NAGA_ACTION_BYTES",c.new_(c.global("Map"),&[c.load("m_razer_codec",super::m_razer_codec::init,"NAGA_ACTIONS")?])?);
c.define("m_razer_codec","NAGA_V2_HYPERSPEED_BUTTON_MAPPINGS",c.method(c.load("m_razer_codec",super::m_razer_codec::init,"NAGA_ACTIONS")?,S("map"),&[c.func(v_callback_485,false,Some(this),&[])])?);
c.define("m_razer_codec","BUTTON_ACTION_LENGTH",D(7.0));
c.define("m_razer_codec","BUTTON_RECORD_LENGTH",c.add(D(3.0),c.load("m_razer_codec",super::m_razer_codec::init,"BUTTON_ACTION_LENGTH")?));
c.define("m_razer_codec","RAZER_TOGGLE_CONTROLS",c.list(&[S("scrollUp"),S("scrollDown"),S("sensitivityButton")]));
c.define("m_razer_codec","RAZER_TOGGLE_CONTROL_INFO",c.literal("{\"scrollUp\":{\"index\":9,\"label\":\"Scroll Up\",\"enabledLabel\":\"Scroll Up\",\"enabledArgs\":[1,1,9]},\"scrollDown\":{\"index\":10,\"label\":\"Scroll Down\",\"enabledLabel\":\"Scroll Down\",\"enabledArgs\":[1,1,10]},\"sensitivityButton\":{\"index\":96,\"label\":\"Sensitivity Button\",\"enabledLabel\":\"Cycle Up Sensitivity Stages\",\"enabledArgs\":[6,1,6]}}")?);
c.define("m_razer_codec","RAZER_ANGLE_TUNING_MIN",D(-c.num(D(44.0))));
c.define("m_razer_codec","RAZER_ANGLE_TUNING_MAX",D(44.0));
c.define("m_razer_codec","RAZER_DYNAMIC_SENSITIVITY_POINTS",D(250.0));
c.define("m_razer_codec","RAZER_DYNAMIC_SENSITIVITY_CHUNK",D(8.0));
c.define("m_razer_codec","RAZER_DYNAMIC_SENSITIVITY_MIN_GAIN",D(0.1));
c.define("m_razer_codec","RAZER_DYNAMIC_SENSITIVITY_MAX_GAIN",D(1.5));
c.define("m_razer_codec","RAZER_DYNAMIC_SENSITIVITY_MAX_SPEED",D(105.0));
c.define("m_razer_codec","RAZER_DYNAMIC_SENSITIVITY_MAX_CONTROL_POINTS",D(8.0));
c.define("m_razer_codec","RAZER_DYNAMIC_SENSITIVITY_MODE_TO_BYTE",c.obj(&[(S("classic"),D(0.0)),
(S("natural"),D(1.0)),
(S("jump"),D(2.0)),
(S("custom"),D(3.0))]));
c.define("m_razer_codec","RAZER_DYNAMIC_SENSITIVITY_BYTE_TO_MODE",c.list(&[S("classic"),S("natural"),S("jump"),S("custom")]));
c.define("m_razer_codec","RAZER_DYNAMIC_SENSITIVITY_TEMPLATES",c.literal("{\"classic\":[{\"speed\":0,\"gain\":1},{\"speed\":20,\"gain\":1.1},{\"speed\":40,\"gain\":1.2},{\"speed\":70,\"gain\":1.35},{\"speed\":100,\"gain\":1.5}],\"natural\":[{\"speed\":0,\"gain\":1},{\"speed\":11,\"gain\":1.45},{\"speed\":20,\"gain\":1.5},{\"speed\":35,\"gain\":1.5},{\"speed\":100,\"gain\":1.5}],\"jump\":[{\"speed\":0,\"gain\":1},{\"speed\":9,\"gain\":1},{\"speed\":21,\"gain\":1.5},{\"speed\":24,\"gain\":1.5},{\"speed\":100,\"gain\":1.5}],\"custom\":[{\"speed\":0,\"gain\":1},{\"speed\":20,\"gain\":1.1},{\"speed\":40,\"gain\":1.2},{\"speed\":70,\"gain\":1.35},{\"speed\":100,\"gain\":1.5}]}")?);
Ok(U)
}
// razerSetDpiCommand @ 150
fn v_razerSetDpiCommand_1(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_x_2=Cell::new(U);
let v_y_3=Cell::new(U);
let v_storageByte_4=Cell::new(U);
store(&v_x_2,arg(args,0));
store(&v_y_3,arg(args,1));
let v_v_5=arg(args,2);store(&v_storageByte_4,if v_v_5.undef(){c.load("m_razer_codec",super::m_razer_codec::init,"RAZER_STORAGE")?}else{v_v_5});
{

return Ok({let v_obj_6=c.obj(&[]);c.copy(v_obj_6,c.get(c.load("m_razer_codec",super::m_razer_codec::init,"RAZER_WRITE")?,S("dpi"))?)?;
c.set(v_obj_6,S("args"),c.list(&[v_storageByte_4.get(),D((c.int(D((c.int(v_x_2.get())>>(c.int(D(8.0))&31))as f64))&c.int(D(255.0)))as f64),D((c.int(v_x_2.get())&c.int(D(255.0)))as f64),D((c.int(D((c.int(v_y_3.get())>>(c.int(D(8.0))&31))as f64))&c.int(D(255.0)))as f64),D((c.int(v_y_3.get())&c.int(D(255.0)))as f64),D(0.0),D(0.0)]))?;v_obj_6});
}
Ok(U)
}
// razerReadDpiCommand @ 162
fn v_razerReadDpiCommand_7(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_storageByte_8=Cell::new(U);
let v_v_9=arg(args,0);store(&v_storageByte_8,if v_v_9.undef(){c.load("m_razer_codec",super::m_razer_codec::init,"RAZER_STORAGE")?}else{v_v_9});
{

return Ok({let v_obj_10=c.obj(&[]);c.copy(v_obj_10,c.get(c.load("m_razer_codec",super::m_razer_codec::init,"RAZER_READ")?,S("dpi"))?)?;
c.set(v_obj_10,S("args"),c.list(&[v_storageByte_8.get()]))?;v_obj_10});
}
Ok(U)
}
// razerReadDpiStagesCommand @ 166
fn v_razerReadDpiStagesCommand_11(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_storageByte_12=Cell::new(U);
let v_v_13=arg(args,0);store(&v_storageByte_12,if v_v_13.undef(){c.load("m_razer_codec",super::m_razer_codec::init,"RAZER_STORAGE")?}else{v_v_13});
{

return Ok({let v_obj_14=c.obj(&[]);c.copy(v_obj_14,c.get(c.load("m_razer_codec",super::m_razer_codec::init,"RAZER_READ")?,S("dpiStages"))?)?;
c.set(v_obj_14,S("args"),c.list(&[v_storageByte_12.get()]))?;v_obj_14});
}
Ok(U)
}
// callback @ 197
fn v_callback_25(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_args_20=caps[0];
let v_stage_26=Cell::new(U);
let v_index_27=Cell::new(U);
store(&v_stage_26,arg(args,0));
store(&v_index_27,arg(args,1));
{
let v_offset_28=Cell::new(U);
store(&v_offset_28,c.add(c.load("m_razer_codec",super::m_razer_codec::init,"STAGE_OFFSET")?,D(c.num(v_index_27.get())*c.num(c.load("m_razer_codec",super::m_razer_codec::init,"STAGE_LENGTH")?))));
let _={let obj=c.val(v_args_20);let key=v_offset_28.get();c.set(obj,key,v_index_27.get())?};
let _={let obj=c.val(v_args_20);let key=c.add(v_offset_28.get(),D(1.0));c.set(obj,key,D((c.int(D((c.int(c.get(v_stage_26.get(),S("x"))?)>>(c.int(D(8.0))&31))as f64))&c.int(D(255.0)))as f64))?};
let _={let obj=c.val(v_args_20);let key=c.add(v_offset_28.get(),D(2.0));c.set(obj,key,D((c.int(c.get(v_stage_26.get(),S("x"))?)&c.int(D(255.0)))as f64))?};
let _={let obj=c.val(v_args_20);let key=c.add(v_offset_28.get(),D(3.0));c.set(obj,key,D((c.int(D((c.int(c.get(v_stage_26.get(),S("y"))?)>>(c.int(D(8.0))&31))as f64))&c.int(D(255.0)))as f64))?};
let _={let obj=c.val(v_args_20);let key=c.add(v_offset_28.get(),D(4.0));c.set(obj,key,D((c.int(c.get(v_stage_26.get(),S("y"))?)&c.int(D(255.0)))as f64))?};
}
Ok(U)
}
// razerSetDpiStagesCommand @ 179
fn v_razerSetDpiStagesCommand_15(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_active_16=Cell::new(U);
let v_stages_17=Cell::new(U);
let v_storageByte_18=Cell::new(U);
store(&v_active_16,arg(args,0));
store(&v_stages_17,arg(args,1));
let v_v_19=arg(args,2);store(&v_storageByte_18,if v_v_19.undef(){c.load("m_razer_codec",super::m_razer_codec::init,"RAZER_STORAGE")?}else{v_v_19});
{
let v_args_20=c.slot(U);
if c.truth({let left=B(c.cmp(c.get(v_stages_17.get(),S("length"))?,D(1.0))<0.0);if !c.truth(left){B(c.cmp(c.get(v_stages_17.get(),S("length"))?,c.load("m_razer_codec",super::m_razer_codec::init,"RAZER_MAX_DPI_STAGES")?)>0.0)}else{left}}){{

return Err(c.new_(c.load("m_razer_codec",super::m_razer_codec::init,"RazerProtocolError")?,&[c.concat(&[S("A Razer mouse holds between 1 and "),c.load("m_razer_codec",super::m_razer_codec::init,"RAZER_MAX_DPI_STAGES")?,S(" DPI stages.")])])?);
}}
if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_active_16.get()])?));if !c.truth(left){B(c.cmp(v_active_16.get(),D(1.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_active_16.get(),c.get(v_stages_17.get(),S("length"))?)>0.0)}else{left}}){{

return Err(c.new_(c.load("m_razer_codec",super::m_razer_codec::init,"RazerProtocolError")?,&[c.concat(&[S("Active DPI stage must be between 1 and "),c.get(v_stages_17.get(),S("length"))?,S(".")])])?);
}}
{'v_loop_21: for elem in c.items(v_stages_17.get())?{c.step()?;let v_stage_22=Cell::new(U);store(&v_stage_22,elem);'v_loop_21_next: {{

{'v_loop_23: for elem in c.items(c.list(&[c.get(v_stage_22.get(),S("x"))?,c.get(v_stage_22.get(),S("y"))?]))?{c.step()?;let v_axis_24=Cell::new(U);store(&v_axis_24,elem);'v_loop_23_next: {{

if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_axis_24.get()])?));if !c.truth(left){B(c.cmp(v_axis_24.get(),D(0.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_axis_24.get(),D(65535.0))>0.0)}else{left}}){{

return Err(c.new_(c.load("m_razer_codec",super::m_razer_codec::init,"RazerProtocolError")?,&[S("DPI stage values must be whole numbers between 0 and 65535.")])?);
}}
}}}}
}}}}
c.assign(v_args_20,c.method(c.new_(c.global("Array"),&[c.get(c.get(c.load("m_razer_codec",super::m_razer_codec::init,"RAZER_READ")?,S("dpiStages"))?,S("dataSize"))?])?,S("fill"),&[D(0.0)])?);
let _={let obj=c.val(v_args_20);let key=D(0.0);c.set(obj,key,v_storageByte_18.get())?};
let _={let obj=c.val(v_args_20);let key=D(1.0);c.set(obj,key,v_active_16.get())?};
let _={let obj=c.val(v_args_20);let key=D(2.0);c.set(obj,key,c.get(v_stages_17.get(),S("length"))?)?};
let _=c.method(v_stages_17.get(),S("forEach"),&[c.func(v_callback_25,false,Some(this),&[v_args_20])])?;
return Ok({let v_obj_29=c.obj(&[]);c.copy(v_obj_29,c.get(c.load("m_razer_codec",super::m_razer_codec::init,"RAZER_WRITE")?,S("dpiStages"))?)?;
c.set(v_obj_29,S("args"),c.val(v_args_20))?;v_obj_29});
}
Ok(U)
}
// razerSetSleepTimeoutCommand @ 208
fn v_razerSetSleepTimeoutCommand_30(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_seconds_31=Cell::new(U);
store(&v_seconds_31,arg(args,0));
{

return Ok({let v_obj_32=c.obj(&[]);c.copy(v_obj_32,c.get(c.load("m_razer_codec",super::m_razer_codec::init,"RAZER_WRITE")?,S("sleepTimeout"))?)?;
c.set(v_obj_32,S("args"),c.list(&[D((c.int(D((c.int(v_seconds_31.get())>>(c.int(D(8.0))&31))as f64))&c.int(D(255.0)))as f64),D((c.int(v_seconds_31.get())&c.int(D(255.0)))as f64)]))?;v_obj_32});
}
Ok(U)
}
// razerSetLowPowerThresholdCommand @ 216
fn v_razerSetLowPowerThresholdCommand_33(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_percent_34=Cell::new(U);
store(&v_percent_34,arg(args,0));
{

return Ok({let v_obj_35=c.obj(&[]);c.copy(v_obj_35,c.get(c.load("m_razer_codec",super::m_razer_codec::init,"RAZER_WRITE")?,S("lowPowerThreshold"))?)?;
c.set(v_obj_35,S("args"),c.list(&[c.call(c.load("m_razer_codec",super::m_razer_codec::init,"encodeBatteryLevel")?,U,&[v_percent_34.get()])?,D(0.0)]))?;v_obj_35});
}
Ok(U)
}
// pollingDivisor @ 219
fn v_pollingDivisor_36(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_ceiling_37=Cell::new(U);
let v_pollingRateHz_38=Cell::new(U);
store(&v_ceiling_37,arg(args,0));
store(&v_pollingRateHz_38,arg(args,1));
{
let v_divisor_39=Cell::new(U);
store(&v_divisor_39,D(c.num(v_ceiling_37.get())/c.num(v_pollingRateHz_38.get())));
if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_divisor_39.get()])?));if !c.truth(left){B(c.cmp(v_divisor_39.get(),D(1.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_divisor_39.get(),D(255.0))>0.0)}else{left}}){{

return Err(c.new_(c.load("m_razer_codec",super::m_razer_codec::init,"RazerProtocolError")?,&[c.concat(&[S(""),v_pollingRateHz_38.get(),S(" Hz is not a rate this mouse can encode.")])])?);
}}
return Ok(v_divisor_39.get());
}
Ok(U)
}
// razerSetLegacyPollingCommand @ 226
fn v_razerSetLegacyPollingCommand_40(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_pollingRateHz_41=Cell::new(U);
store(&v_pollingRateHz_41,arg(args,0));
{

return Ok({let v_obj_42=c.obj(&[]);c.copy(v_obj_42,c.get(c.load("m_razer_codec",super::m_razer_codec::init,"RAZER_WRITE")?,S("pollingRate"))?)?;
c.set(v_obj_42,S("args"),c.list(&[c.call(c.load("m_razer_codec",super::m_razer_codec::init,"pollingDivisor")?,U,&[D(1000.0),v_pollingRateHz_41.get()])?]))?;v_obj_42});
}
Ok(U)
}
// razerSetExtendedPollingCommand @ 230
fn v_razerSetExtendedPollingCommand_43(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_pollingRateHz_44=Cell::new(U);
store(&v_pollingRateHz_44,arg(args,0));
{

return Ok({let v_obj_45=c.obj(&[]);c.copy(v_obj_45,c.get(c.load("m_razer_codec",super::m_razer_codec::init,"RAZER_WRITE")?,S("pollingRateExtended"))?)?;
c.set(v_obj_45,S("args"),c.list(&[D(0.0),c.call(c.load("m_razer_codec",super::m_razer_codec::init,"pollingDivisor")?,U,&[D(8000.0),v_pollingRateHz_44.get()])?]))?;v_obj_45});
}
Ok(U)
}
// parseRazerColor @ 246
fn v_parseRazerColor_46(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_hex_47=Cell::new(U);
store(&v_hex_47,arg(args,0));
{
let v_match_48=Cell::new(U);
let v_value_49=Cell::new(U);
store(&v_match_48,c.method(c.pattern("^#?([0-9a-f]{6})$","i"),S("exec"),&[c.method(v_hex_47.get(),S("trim"),&[])?])?);
if c.truth(B(!c.truth(v_match_48.get()))){return Err(c.new_(c.load("m_razer_codec",super::m_razer_codec::init,"RazerProtocolError")?,&[c.concat(&[S(""),v_hex_47.get(),S(" is not a \"#rrggbb\" colour.")])])?);}
store(&v_value_49,c.method(c.global("Number"),S("parseInt"),&[c.get(v_match_48.get(),D(1.0))?,D(16.0)])?);
return Ok(c.list(&[D((c.int(D((c.int(v_value_49.get())>>(c.int(D(16.0))&31))as f64))&c.int(D(255.0)))as f64),D((c.int(D((c.int(v_value_49.get())>>(c.int(D(8.0))&31))as f64))&c.int(D(255.0)))as f64),D((c.int(v_value_49.get())&c.int(D(255.0)))as f64)]));
}
Ok(U)
}
// razerSetExtendedEffectCommand @ 265
fn v_razerSetExtendedEffectCommand_50(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_effect_51=Cell::new(U);
let v_options_52=Cell::new(U);
store(&v_effect_51,arg(args,0));
let v_v_53=arg(args,1);store(&v_options_52,if v_v_53.undef(){c.obj(&[])}else{v_v_53});
{
let v_args_54=Cell::new(U);
store(&v_args_54,c.list(&[{let left=c.get(v_options_52.get(),S("storage"))?;if left.nil(){c.load("m_razer_codec",super::m_razer_codec::init,"RAZER_STORAGE")?}else{left}},{let left=c.get(v_options_52.get(),S("led"))?;if left.nil(){c.load("m_razer_codec",super::m_razer_codec::init,"RAZER_LED_LOGO")?}else{left}},c.get(c.load("m_razer_codec",super::m_razer_codec::init,"RAZER_EFFECT")?,v_effect_51.get())?]));
'v_switch_55:{let disc=v_effect_51.get();let start=if c.eq(disc,S("off")){0}else if c.eq(disc,S("spectrum")){1}else if c.eq(disc,S("breathing-random")){2}else if c.eq(disc,S("wave")){3}else if c.eq(disc,S("static")){4}else if c.eq(disc,S("reactive")){5}else if c.eq(disc,S("breathing-single")){6}else if c.eq(disc,S("breathing-dual")){7}else {8};if start<=0 {}
if start<=1 {}
if start<=2 {let _=c.method(v_args_54.get(),S("push"),&[D(0.0),D(0.0),D(0.0)])?;
break 'v_switch_55;}
if start<=3 {let _=c.method(v_args_54.get(),S("push"),&[c.load("m_razer_codec",super::m_razer_codec::init,"WAVE_DIRECTION")?,c.load("m_razer_codec",super::m_razer_codec::init,"WAVE_SPEED")?,D(0.0)])?;
break 'v_switch_55;}
if start<=4 {if c.truth(B(!c.truth(c.get(v_options_52.get(),S("color"))?))){return Err(c.new_(c.load("m_razer_codec",super::m_razer_codec::init,"RazerProtocolError")?,&[c.concat(&[S(""),v_effect_51.get(),S(" needs a colour.")])])?);}
let _=c.method(v_args_54.get(),S("push"),&{let mut v_v_56=Vec::new();v_v_56.push(D(0.0));v_v_56.push(D(0.0));v_v_56.push(D(1.0));v_v_56.extend(c.items(c.call(c.load("m_razer_codec",super::m_razer_codec::init,"parseRazerColor")?,U,&[c.get(v_options_52.get(),S("color"))?])?)?);v_v_56})?;
break 'v_switch_55;}
if start<=5 {if c.truth(B(!c.truth(c.get(v_options_52.get(),S("color"))?))){return Err(c.new_(c.load("m_razer_codec",super::m_razer_codec::init,"RazerProtocolError")?,&[c.concat(&[S(""),v_effect_51.get(),S(" needs a colour.")])])?);}
if c.truth(B(!c.truth(c.get(v_options_52.get(),S("speed"))?))){return Err(c.new_(c.load("m_razer_codec",super::m_razer_codec::init,"RazerProtocolError")?,&[S("Reactive needs a speed.")])?);}
let _=c.method(v_args_54.get(),S("push"),&{let mut v_v_57=Vec::new();v_v_57.push(D(0.0));v_v_57.push(c.get(c.load("m_razer_codec",super::m_razer_codec::init,"RAZER_EFFECT_SPEED")?,c.get(v_options_52.get(),S("speed"))?)?);v_v_57.push(D(1.0));v_v_57.extend(c.items(c.call(c.load("m_razer_codec",super::m_razer_codec::init,"parseRazerColor")?,U,&[c.get(v_options_52.get(),S("color"))?])?)?);v_v_57})?;
break 'v_switch_55;}
if start<=6 {if c.truth(B(!c.truth(c.get(v_options_52.get(),S("color"))?))){return Err(c.new_(c.load("m_razer_codec",super::m_razer_codec::init,"RazerProtocolError")?,&[S("Breathing single needs a colour.")])?);}
let _=c.method(v_args_54.get(),S("push"),&{let mut v_v_58=Vec::new();v_v_58.push(D(1.0));v_v_58.push(D(0.0));v_v_58.push(D(1.0));v_v_58.extend(c.items(c.call(c.load("m_razer_codec",super::m_razer_codec::init,"parseRazerColor")?,U,&[c.get(v_options_52.get(),S("color"))?])?)?);v_v_58})?;
break 'v_switch_55;}
if start<=7 {if c.truth({let left=B(!c.truth(c.get(v_options_52.get(),S("color"))?));if !c.truth(left){B(!c.truth(c.get(v_options_52.get(),S("color2"))?))}else{left}}){return Err(c.new_(c.load("m_razer_codec",super::m_razer_codec::init,"RazerProtocolError")?,&[S("Breathing dual needs two colours.")])?);}
let _=c.method(v_args_54.get(),S("push"),&{let mut v_v_59=Vec::new();v_v_59.push(D(2.0));v_v_59.push(D(0.0));v_v_59.push(D(2.0));v_v_59.extend(c.items(c.call(c.load("m_razer_codec",super::m_razer_codec::init,"parseRazerColor")?,U,&[c.get(v_options_52.get(),S("color"))?])?)?);v_v_59.extend(c.items(c.call(c.load("m_razer_codec",super::m_razer_codec::init,"parseRazerColor")?,U,&[c.get(v_options_52.get(),S("color2"))?])?)?);v_v_59})?;
break 'v_switch_55;}}
return Ok(c.obj(&[(S("commandClass"),D(15.0)),
(S("commandId"),D(2.0)),
(S("dataSize"),c.get(v_args_54.get(),S("length"))?),
(S("args"),v_args_54.get())]));
}
Ok(U)
}
// callback @ 338
fn v_callback_66(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_dataSize_67=Cell::new(U);
let v_args_68=Cell::new(U);
store(&v_dataSize_67,arg(args,0));
store(&v_args_68,arg(args,1));
Ok(c.obj(&[(S("commandClass"),D(3.0)),
(S("commandId"),D(10.0)),
(S("dataSize"),v_dataSize_67.get()),
(S("args"),v_args_68.get())]))
}
// callback @ 344
fn v_callback_69(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_value_70=Cell::new(U);
let v_message_71=Cell::new(U);
store(&v_value_70,arg(args,0));
store(&v_message_71,arg(args,1));
{

if c.truth(B(!c.truth(v_value_70.get()))){return Err(c.new_(c.load("m_razer_codec",super::m_razer_codec::init,"RazerProtocolError")?,&[v_message_71.get()])?);}
return Ok(c.call(c.load("m_razer_codec",super::m_razer_codec::init,"parseRazerColor")?,U,&[v_value_70.get()])?);
}
Ok(U)
}
// razerSetStandardEffectCommand @ 337
fn v_razerSetStandardEffectCommand_60(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_effect_61=Cell::new(U);
let v_options_62=Cell::new(U);
store(&v_effect_61,arg(args,0));
let v_v_63=arg(args,1);store(&v_options_62,if v_v_63.undef(){c.obj(&[])}else{v_v_63});
{
let v_command_64=Cell::new(U);
let v_color_65=Cell::new(U);
store(&v_command_64,c.func(v_callback_66,false,Some(this),&[]));
store(&v_color_65,c.func(v_callback_69,false,Some(this),&[]));
'v_switch_72:{let disc=v_effect_61.get();let start=if c.eq(disc,S("off")){0}else if c.eq(disc,S("spectrum")){1}else if c.eq(disc,S("wave")){2}else if c.eq(disc,S("static")){3}else if c.eq(disc,S("reactive")){4}else if c.eq(disc,S("breathing-random")){5}else if c.eq(disc,S("breathing-single")){6}else if c.eq(disc,S("breathing-dual")){7}else {8};if start<=0 {return Ok(c.call(v_command_64.get(),U,&[D(1.0),c.list(&[c.get(c.load("m_razer_codec",super::m_razer_codec::init,"RAZER_STANDARD_EFFECT")?,S("off"))?])])?);}
if start<=1 {return Ok(c.call(v_command_64.get(),U,&[D(1.0),c.list(&[c.get(c.load("m_razer_codec",super::m_razer_codec::init,"RAZER_STANDARD_EFFECT")?,S("spectrum"))?])])?);}
if start<=2 {return Ok(c.call(v_command_64.get(),U,&[D(2.0),c.list(&[c.get(c.load("m_razer_codec",super::m_razer_codec::init,"RAZER_STANDARD_EFFECT")?,S("wave"))?,c.load("m_razer_codec",super::m_razer_codec::init,"WAVE_DIRECTION")?])])?);}
if start<=3 {return Ok(c.call(v_command_64.get(),U,&[D(4.0),c.list(&{let mut v_v_73=Vec::new();v_v_73.push(c.get(c.load("m_razer_codec",super::m_razer_codec::init,"RAZER_STANDARD_EFFECT")?,S("static"))?);v_v_73.extend(c.items(c.call(v_color_65.get(),U,&[c.get(v_options_62.get(),S("color"))?,S("static needs a colour.")])?)?);v_v_73})])?);}
if start<=4 {if c.truth(B(!c.truth(c.get(v_options_62.get(),S("speed"))?))){return Err(c.new_(c.load("m_razer_codec",super::m_razer_codec::init,"RazerProtocolError")?,&[S("Reactive needs a speed.")])?);}
return Ok(c.call(v_command_64.get(),U,&[D(5.0),c.list(&{let mut v_v_74=Vec::new();v_v_74.push(c.get(c.load("m_razer_codec",super::m_razer_codec::init,"RAZER_STANDARD_EFFECT")?,S("reactive"))?);v_v_74.push(c.get(c.load("m_razer_codec",super::m_razer_codec::init,"RAZER_EFFECT_SPEED")?,c.get(v_options_62.get(),S("speed"))?)?);v_v_74.extend(c.items(c.call(v_color_65.get(),U,&[c.get(v_options_62.get(),S("color"))?,S("reactive needs a colour.")])?)?);v_v_74})])?);}
if start<=5 {return Ok(c.call(v_command_64.get(),U,&[D(8.0),c.list(&[c.get(c.load("m_razer_codec",super::m_razer_codec::init,"RAZER_STANDARD_EFFECT")?,S("breathing"))?,c.load("m_razer_codec",super::m_razer_codec::init,"BREATHING_RANDOM")?])])?);}
if start<=6 {return Ok(c.call(v_command_64.get(),U,&[D(8.0),c.list(&{let mut v_v_75=Vec::new();v_v_75.push(c.get(c.load("m_razer_codec",super::m_razer_codec::init,"RAZER_STANDARD_EFFECT")?,S("breathing"))?);v_v_75.push(c.load("m_razer_codec",super::m_razer_codec::init,"BREATHING_SINGLE")?);v_v_75.extend(c.items(c.call(v_color_65.get(),U,&[c.get(v_options_62.get(),S("color"))?,S("Breathing single needs a colour.")])?)?);v_v_75})])?);}
if start<=7 {return Ok(c.call(v_command_64.get(),U,&[D(8.0),c.list(&{let mut v_v_76=Vec::new();v_v_76.push(c.get(c.load("m_razer_codec",super::m_razer_codec::init,"RAZER_STANDARD_EFFECT")?,S("breathing"))?);v_v_76.push(c.load("m_razer_codec",super::m_razer_codec::init,"BREATHING_DUAL")?);v_v_76.extend(c.items(c.call(v_color_65.get(),U,&[c.get(v_options_62.get(),S("color"))?,S("Breathing dual needs two colours.")])?)?);v_v_76.extend(c.items(c.call(v_color_65.get(),U,&[c.get(v_options_62.get(),S("color2"))?,S("Breathing dual needs two colours.")])?)?);v_v_76})])?);}}
}
Ok(U)
}
// razerSetStandardCustomEffectCommand @ 384
fn v_razerSetStandardCustomEffectCommand_77(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.obj(&[(S("commandClass"),D(3.0)),
(S("commandId"),D(10.0)),
(S("dataSize"),D(2.0)),
(S("args"),c.list(&[D(5.0),D(0.0)]))]));
}
Ok(U)
}
// callback @ 406
fn v_callback_82(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_color_83=Cell::new(U);
store(&v_color_83,arg(args,0));
Ok(c.call(c.load("m_razer_codec",super::m_razer_codec::init,"parseRazerColor")?,U,&[v_color_83.get()])?)
}
// razerSetOneRowCustomFrameCommand @ 395
fn v_razerSetOneRowCustomFrameCommand_78(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_startColumn_79=Cell::new(U);
let v_colors_80=Cell::new(U);
store(&v_startColumn_79,arg(args,0));
store(&v_colors_80,arg(args,1));
{

if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_startColumn_79.get()])?));if !c.truth(left){B(c.cmp(v_startColumn_79.get(),D(0.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_startColumn_79.get(),D(255.0))>0.0)}else{left}}){{

return Err(c.new_(c.load("m_razer_codec",super::m_razer_codec::init,"RazerProtocolError")?,&[S("The start column must be a whole byte from 0 to 255.")])?);
}}
if c.truth({let left={let left=B(c.cmp(c.get(v_colors_80.get(),S("length"))?,D(1.0))<0.0);if !c.truth(left){B(c.cmp(c.get(v_colors_80.get(),S("length"))?,D(26.0))>0.0)}else{left}};if !c.truth(left){B(c.cmp(D(c.num(c.add(v_startColumn_79.get(),c.get(v_colors_80.get(),S("length"))?))-c.num(D(1.0))),D(255.0))>0.0)}else{left}}){{

return Err(c.new_(c.load("m_razer_codec",super::m_razer_codec::init,"RazerProtocolError")?,&[S("A single-row frame needs 1 to 26 colours within columns 0 to 255.")])?);
}}
return Ok(c.obj(&[(S("commandClass"),D(3.0)),
(S("commandId"),D(12.0)),
(S("dataSize"),D(50.0)),
(S("args"),c.list(&{let mut v_v_81=Vec::new();v_v_81.push(v_startColumn_79.get());v_v_81.push(D(c.num(c.add(v_startColumn_79.get(),c.get(v_colors_80.get(),S("length"))?))-c.num(D(1.0))));v_v_81.extend(c.items(c.method(v_colors_80.get(),S("flatMap"),&[c.func(v_callback_82,false,Some(this),&[])])?)?);v_v_81}))]));
}
Ok(U)
}
// razerSetBacklightBrightnessCommand @ 417
fn v_razerSetBacklightBrightnessCommand_84(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_percent_85=Cell::new(U);
store(&v_percent_85,arg(args,0));
{

if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_percent_85.get()])?));if !c.truth(left){B(c.cmp(v_percent_85.get(),D(0.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_percent_85.get(),D(100.0))>0.0)}else{left}}){{

return Err(c.new_(c.load("m_razer_codec",super::m_razer_codec::init,"RazerProtocolError")?,&[S("Brightness must be a whole percentage from 0 to 100.")])?);
}}
return Ok(c.obj(&[(S("commandClass"),D(3.0)),
(S("commandId"),D(3.0)),
(S("dataSize"),D(3.0)),
(S("args"),c.list(&[c.load("m_razer_codec",super::m_razer_codec::init,"RAZER_STORAGE")?,c.load("m_razer_codec",super::m_razer_codec::init,"RAZER_LED_BACKLIGHT")?,c.method(c.global("Math"),S("round"),&[D(c.num(D(c.num(v_percent_85.get())*c.num(c.load("m_razer_codec",super::m_razer_codec::init,"BRIGHTNESS_SCALE")?)))/c.num(D(100.0)))])?]))]));
}
Ok(U)
}
// decodeBacklightBrightness @ 432
fn v_decodeBacklightBrightness_86(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_args_87=Cell::new(U);
store(&v_args_87,arg(args,0));
{

return Ok(c.method(c.global("Math"),S("round"),&[D(c.num(D(c.num(c.get(v_args_87.get(),D(2.0))?)*c.num(D(100.0))))/c.num(c.load("m_razer_codec",super::m_razer_codec::init,"BRIGHTNESS_SCALE")?))])?);
}
Ok(U)
}
// razerReadExtendedBrightnessCommand @ 440
fn v_razerReadExtendedBrightnessCommand_88(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_led_89=Cell::new(U);
let v_storage_90=Cell::new(U);
store(&v_led_89,arg(args,0));
let v_v_91=arg(args,1);store(&v_storage_90,if v_v_91.undef(){c.load("m_razer_codec",super::m_razer_codec::init,"RAZER_STORAGE")?}else{v_v_91});
{

return Ok(c.obj(&[(S("commandClass"),D(15.0)),
(S("commandId"),D(132.0)),
(S("dataSize"),D(3.0)),
(S("args"),c.list(&[v_storage_90.get(),v_led_89.get()]))]));
}
Ok(U)
}
// razerSetExtendedBrightnessCommand @ 444
fn v_razerSetExtendedBrightnessCommand_92(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_led_93=Cell::new(U);
let v_percent_94=Cell::new(U);
let v_storage_95=Cell::new(U);
store(&v_led_93,arg(args,0));
store(&v_percent_94,arg(args,1));
let v_v_96=arg(args,2);store(&v_storage_95,if v_v_96.undef(){c.load("m_razer_codec",super::m_razer_codec::init,"RAZER_STORAGE")?}else{v_v_96});
{

if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_percent_94.get()])?));if !c.truth(left){B(c.cmp(v_percent_94.get(),D(0.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_percent_94.get(),D(100.0))>0.0)}else{left}}){{

return Err(c.new_(c.load("m_razer_codec",super::m_razer_codec::init,"RazerProtocolError")?,&[S("Brightness must be a whole percentage from 0 to 100.")])?);
}}
return Ok(c.obj(&[(S("commandClass"),D(15.0)),
(S("commandId"),D(4.0)),
(S("dataSize"),D(3.0)),
(S("args"),c.list(&[v_storage_95.get(),v_led_93.get(),c.method(c.global("Math"),S("round"),&[D(c.num(D(c.num(v_percent_94.get())*c.num(c.load("m_razer_codec",super::m_razer_codec::init,"BRIGHTNESS_SCALE")?)))/c.num(D(100.0)))])?]))]));
}
Ok(U)
}
// razerReadExtendedEffectCommand @ 460
fn v_razerReadExtendedEffectCommand_97(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_led_98=Cell::new(U);
let v_storage_99=Cell::new(U);
store(&v_led_98,arg(args,0));
let v_v_100=arg(args,1);store(&v_storage_99,if v_v_100.undef(){c.load("m_razer_codec",super::m_razer_codec::init,"RAZER_STORAGE")?}else{v_v_100});
{

return Ok(c.obj(&[(S("commandClass"),D(15.0)),
(S("commandId"),D(130.0)),
(S("dataSize"),D(12.0)),
(S("args"),c.list(&[v_storage_99.get(),v_led_98.get()]))]));
}
Ok(U)
}
// callback @ 464
fn v_callback_105(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_channel_106=Cell::new(U);
store(&v_channel_106,arg(args,0));
Ok(c.method(c.method(D((c.int(v_channel_106.get())&c.int(D(255.0)))as f64),S("toString"),&[D(16.0)])?,S("padStart"),&[D(2.0),S("0")])?)
}
// formatHexColor @ 463
fn v_formatHexColor_101(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_r_102=Cell::new(U);
let v_g_103=Cell::new(U);
let v_b_104=Cell::new(U);
store(&v_r_102,arg(args,0));
store(&v_g_103,arg(args,1));
store(&v_b_104,arg(args,2));
{

return Ok(c.concat(&[S("#"),c.method(c.method(c.list(&[v_r_102.get(),v_g_103.get(),v_b_104.get()]),S("map"),&[c.func(v_callback_105,false,Some(this),&[])])?,S("join"),&[S("")])?,S("")]));
}
Ok(U)
}
// decodeExtendedEffect @ 466
fn v_decodeExtendedEffect_107(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_args_108=Cell::new(U);
store(&v_args_108,arg(args,0));
{
let v_effectId_109=Cell::new(U);
let v_colorCount_110=Cell::new(U);
let v_color_111=Cell::new(U);
store(&v_effectId_109,c.get(v_args_108.get(),D(2.0))?);
store(&v_colorCount_110,{let left=c.get(v_args_108.get(),D(5.0))?;if left.nil(){D(0.0)}else{left}});
store(&v_color_111,{if c.truth({let left=B(c.cmp(v_colorCount_110.get(),D(1.0))>=0.0);if c.truth(left){B(c.cmp(c.get(v_args_108.get(),S("length"))?,D(9.0))>=0.0)}else{left}}){c.call(c.load("m_razer_codec",super::m_razer_codec::init,"formatHexColor")?,U,&[{let left=c.get(v_args_108.get(),D(6.0))?;if left.nil(){D(0.0)}else{left}},{let left=c.get(v_args_108.get(),D(7.0))?;if left.nil(){D(0.0)}else{left}},{let left=c.get(v_args_108.get(),D(8.0))?;if left.nil(){D(0.0)}else{left}}])?}else{Null}});
'v_switch_112:{let disc=v_effectId_109.get();let start=if c.eq(disc,c.get(c.load("m_razer_codec",super::m_razer_codec::init,"RAZER_EFFECT")?,S("off"))?){0}else if c.eq(disc,c.get(c.load("m_razer_codec",super::m_razer_codec::init,"RAZER_EFFECT")?,S("static"))?){1}else if c.eq(disc,c.get(c.load("m_razer_codec",super::m_razer_codec::init,"RAZER_EFFECT")?,S("spectrum"))?){2}else if c.eq(disc,c.get(c.load("m_razer_codec",super::m_razer_codec::init,"RAZER_EFFECT")?,S("wave"))?){3}else if c.eq(disc,c.get(c.load("m_razer_codec",super::m_razer_codec::init,"RAZER_EFFECT")?,S("reactive"))?){4}else {5};if start<=0 {return Ok(c.obj(&[(S("effect"),S("off")),
(S("color"),Null)]));}
if start<=1 {return Ok(c.obj(&[(S("effect"),S("static")),
(S("color"),v_color_111.get())]));}
if start<=2 {return Ok(c.obj(&[(S("effect"),S("spectrum")),
(S("color"),Null)]));}
if start<=3 {return Ok(c.obj(&[(S("effect"),S("wave")),
(S("color"),Null)]));}
if start<=4 {return Ok(c.obj(&[(S("effect"),S("reactive")),
(S("color"),v_color_111.get())]));}
if start<=5 {return Ok(Null);}}
}
Ok(U)
}
// razerSetExtendedCustomFrameCommand @ 487
fn v_razerSetExtendedCustomFrameCommand_113(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_startColumn_114=Cell::new(U);
let v_colors_115=Cell::new(U);
let v_row_116=Cell::new(U);
store(&v_startColumn_114,arg(args,0));
store(&v_colors_115,arg(args,1));
let v_v_117=arg(args,2);store(&v_row_116,if v_v_117.undef(){D(0.0)}else{v_v_117});
{
let v_stopColumn_118=Cell::new(U);
let v_maxCols_119=Cell::new(U);
let v_args_120=Cell::new(U);
if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_row_116.get()])?));if !c.truth(left){B(c.cmp(v_row_116.get(),D(0.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_row_116.get(),D(255.0))>0.0)}else{left}}){{

return Err(c.new_(c.load("m_razer_codec",super::m_razer_codec::init,"RazerProtocolError")?,&[c.concat(&[S("Extended custom-frame row "),v_row_116.get(),S(" must be 0..255.")])])?);
}}
if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_startColumn_114.get()])?));if !c.truth(left){B(c.cmp(v_startColumn_114.get(),D(0.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_startColumn_114.get(),D(255.0))>0.0)}else{left}}){{

return Err(c.new_(c.load("m_razer_codec",super::m_razer_codec::init,"RazerProtocolError")?,&[c.concat(&[S("Extended custom-frame start column "),v_startColumn_114.get(),S(" must be 0..255.")])])?);
}}
if c.truth(B(c.eq(c.get(v_colors_115.get(),S("length"))?,D(0.0)))){{

return Err(c.new_(c.load("m_razer_codec",super::m_razer_codec::init,"RazerProtocolError")?,&[S("Extended custom frame needs at least one LED colour.")])?);
}}
store(&v_stopColumn_118,D(c.num(c.add(v_startColumn_114.get(),c.get(v_colors_115.get(),S("length"))?))-c.num(D(1.0))));
store(&v_maxCols_119,c.method(c.global("Math"),S("floor"),&[D(c.num(D(c.num(D(71.0))-c.num(D(5.0))))/c.num(D(3.0)))])?);
if c.truth({let left=B(c.cmp(v_stopColumn_118.get(),D(255.0))>0.0);if !c.truth(left){B(c.cmp(c.get(v_colors_115.get(),S("length"))?,v_maxCols_119.get())>0.0)}else{left}}){{

return Err(c.new_(c.load("m_razer_codec",super::m_razer_codec::init,"RazerProtocolError")?,&[c.concat(&[S("Extended custom frame supports at most "),v_maxCols_119.get(),S(" LEDs per row.")])])?);
}}
store(&v_args_120,c.list(&[D(0.0),D(0.0),v_row_116.get(),v_startColumn_114.get(),v_stopColumn_118.get()]));
{'v_loop_121: for elem in c.items(v_colors_115.get())?{c.step()?;let v_hex_122=Cell::new(U);store(&v_hex_122,elem);'v_loop_121_next: {{

let _=c.method(v_args_120.get(),S("push"),&{let mut v_v_123=Vec::new();v_v_123.extend(c.items(c.call(c.load("m_razer_codec",super::m_razer_codec::init,"parseRazerColor")?,U,&[v_hex_122.get()])?)?);v_v_123})?;
}}}}
return Ok(c.obj(&[(S("commandClass"),D(15.0)),
(S("commandId"),D(3.0)),
(S("dataSize"),D(71.0)),
(S("args"),v_args_120.get()),
(S("acceptBusy"),B(true))]));
}
Ok(U)
}
// razerSetExtendedCustomEffectCommand @ 519
fn v_razerSetExtendedCustomEffectCommand_124(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.obj(&[(S("commandClass"),D(15.0)),
(S("commandId"),D(2.0)),
(S("dataSize"),D(12.0)),
(S("args"),c.list(&[D(0.0),D(0.0),D(8.0)]))]));
}
Ok(U)
}
// isRazerGetter @ 547
fn v_isRazerGetter_125(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_command_126=Cell::new(U);
store(&v_command_126,arg(args,0));
{

return Ok(B(!c.eq(D((c.int(c.get(v_command_126.get(),S("commandId"))?)&c.int(D(128.0)))as f64),D(0.0))));
}
Ok(U)
}
// razerChecksum @ 550
fn v_razerChecksum_127(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_packet_128=Cell::new(U);
store(&v_packet_128,arg(args,0));
{
let v_checksum_129=Cell::new(U);
store(&v_checksum_129,D(0.0));
{let v_index_131=Cell::new(U);store(&v_index_131,c.load("m_razer_codec",super::m_razer_codec::init,"CHECKSUM_FIRST")?);'v_loop_130: while c.truth(B(c.cmp(v_index_131.get(),c.load("m_razer_codec",super::m_razer_codec::init,"CHECKSUM_LAST")?)<0.0)){c.step()?;'v_loop_130_next: {let _={let old=v_checksum_129.get();let new=D((c.int(old)^c.int(c.get(v_packet_128.get(),v_index_131.get())?))as f64);store(&v_checksum_129,new);new};}let _={let old=v_index_131.get();let new=c.add(old,D(1.0));store(&v_index_131,new);new};}}
return Ok(v_checksum_129.get());
}
Ok(U)
}
// encodeRazerRequest @ 556
fn v_encodeRazerRequest_132(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_command_133=Cell::new(U);
let v_transactionId_134=Cell::new(U);
store(&v_command_133,arg(args,0));
let v_v_135=arg(args,1);store(&v_transactionId_134,if v_v_135.undef(){c.load("m_razer_codec",super::m_razer_codec::init,"RAZER_TRANSACTION_ID")?}else{v_v_135});
{
let v_packet_136=Cell::new(U);
store(&v_packet_136,c.new_(c.global("Uint8Array"),&[c.load("m_razer_codec",super::m_razer_codec::init,"RAZER_PACKET_LENGTH")?])?);
let _={let obj=v_packet_136.get();let key=D(1.0);c.set(obj,key,v_transactionId_134.get())?};
let _={let obj=v_packet_136.get();let key=D(5.0);c.set(obj,key,c.get(v_command_133.get(),S("dataSize"))?)?};
let _={let obj=v_packet_136.get();let key=D(6.0);c.set(obj,key,c.get(v_command_133.get(),S("commandClass"))?)?};
let _={let obj=v_packet_136.get();let key=D(7.0);c.set(obj,key,c.get(v_command_133.get(),S("commandId"))?)?};
let _=c.method(v_packet_136.get(),S("set"),&[{let left=c.get(v_command_133.get(),S("args"))?;if left.nil(){c.list(&[])}else{left}},c.load("m_razer_codec",super::m_razer_codec::init,"ARGS_OFFSET")?])?;
let _={let obj=v_packet_136.get();let key=c.load("m_razer_codec",super::m_razer_codec::init,"CHECKSUM_INDEX")?;c.set(obj,key,c.call(c.load("m_razer_codec",super::m_razer_codec::init,"razerChecksum")?,U,&[v_packet_136.get()])?)?};
return Ok(v_packet_136.get());
}
Ok(U)
}
// callback @ 567
fn v_callback_141(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_value_142=Cell::new(U);
store(&v_value_142,arg(args,0));
Ok(c.concat(&[S("0x"),c.method(c.method(v_value_142.get(),S("toString"),&[D(16.0)])?,S("padStart"),&[D(2.0),S("0")])?,S("")]))
}
// describe @ 566
fn v_describe_137(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_command_138=Cell::new(U);
let v_problem_139=Cell::new(U);
store(&v_command_138,arg(args,0));
store(&v_problem_139,arg(args,1));
{
let v_hex_140=Cell::new(U);
store(&v_hex_140,c.func(v_callback_141,false,Some(this),&[]));
return Ok(c.concat(&[S("Class "),c.call(v_hex_140.get(),U,&[c.get(v_command_138.get(),S("commandClass"))?])?,S(" command "),c.call(v_hex_140.get(),U,&[c.get(v_command_138.get(),S("commandId"))?])?,S(" "),v_problem_139.get(),S(".")]));
}
Ok(U)
}
// decodeRazerResponse @ 571
fn v_decodeRazerResponse_143(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_packet_144=Cell::new(U);
let v_command_145=Cell::new(U);
store(&v_packet_144,arg(args,0));
store(&v_command_145,arg(args,1));
{
let v_status_146=Cell::new(U);
let v_length_147=Cell::new(U);
if c.truth(B(!c.eq(c.get(v_packet_144.get(),S("length"))?,c.load("m_razer_codec",super::m_razer_codec::init,"RAZER_PACKET_LENGTH")?))){{

return Err(c.new_(c.load("m_razer_codec",super::m_razer_codec::init,"RazerProtocolError")?,&[c.call(c.load("m_razer_codec",super::m_razer_codec::init,"describe")?,U,&[v_command_145.get(),c.concat(&[S("returned "),c.get(v_packet_144.get(),S("length"))?,S(" bytes instead of "),c.load("m_razer_codec",super::m_razer_codec::init,"RAZER_PACKET_LENGTH")?,S("")])])?])?);
}}
if c.truth(B(!c.eq(c.get(v_packet_144.get(),c.load("m_razer_codec",super::m_razer_codec::init,"CHECKSUM_INDEX")?)?,c.call(c.load("m_razer_codec",super::m_razer_codec::init,"razerChecksum")?,U,&[v_packet_144.get()])?))){{

return Err(c.new_(c.load("m_razer_codec",super::m_razer_codec::init,"RazerProtocolError")?,&[c.call(c.load("m_razer_codec",super::m_razer_codec::init,"describe")?,U,&[v_command_145.get(),S("returned a reply with a bad checksum")])?])?);
}}
store(&v_status_146,c.get(v_packet_144.get(),D(0.0))?);
if c.truth(B(c.eq(v_status_146.get(),c.get(c.load("m_razer_codec",super::m_razer_codec::init,"RAZER_STATUS")?,S("unsupported"))?))){{

return Err(c.new_(c.load("m_razer_codec",super::m_razer_codec::init,"RazerProtocolError")?,&[c.call(c.load("m_razer_codec",super::m_razer_codec::init,"describe")?,U,&[v_command_145.get(),S("is not supported by this mouse")])?,v_status_146.get()])?);
}}
if c.truth({let left=B(!c.eq(v_status_146.get(),c.get(c.load("m_razer_codec",super::m_razer_codec::init,"RAZER_STATUS")?,S("ok"))?));if c.truth(left){B(!c.truth({let left=c.get(v_command_145.get(),S("acceptBusy"))?;if c.truth(left){B(c.eq(v_status_146.get(),c.get(c.load("m_razer_codec",super::m_razer_codec::init,"RAZER_STATUS")?,S("busy"))?))}else{left}}))}else{left}}){{

return Err(c.new_(c.load("m_razer_codec",super::m_razer_codec::init,"RazerProtocolError")?,&[c.call(c.load("m_razer_codec",super::m_razer_codec::init,"describe")?,U,&[v_command_145.get(),c.concat(&[S("returned status "),c.concat(&[S("0x"),c.method(c.method(v_status_146.get(),S("toString"),&[D(16.0)])?,S("padStart"),&[D(2.0),S("0")])?,S("")]),S("")])])?,v_status_146.get()])?);
}}
if c.truth({let left=B(!c.eq(c.get(v_packet_144.get(),D(6.0))?,c.get(v_command_145.get(),S("commandClass"))?));if !c.truth(left){B(!c.eq(c.get(v_packet_144.get(),D(7.0))?,c.get(v_command_145.get(),S("commandId"))?))}else{left}}){{

return Err(c.new_(c.load("m_razer_codec",super::m_razer_codec::init,"RazerProtocolError")?,&[c.call(c.load("m_razer_codec",super::m_razer_codec::init,"describe")?,U,&[v_command_145.get(),S("was answered by a different command")])?,v_status_146.get(),B(true)])?);
}}
store(&v_length_147,c.method(c.global("Math"),S("min"),&[c.get(v_packet_144.get(),D(5.0))?,D(c.num(c.load("m_razer_codec",super::m_razer_codec::init,"RAZER_PACKET_LENGTH")?)-c.num(c.load("m_razer_codec",super::m_razer_codec::init,"ARGS_OFFSET")?))])?);
return Ok(c.method(v_packet_144.get(),S("slice"),&[c.load("m_razer_codec",super::m_razer_codec::init,"ARGS_OFFSET")?,c.add(c.load("m_razer_codec",super::m_razer_codec::init,"ARGS_OFFSET")?,v_length_147.get())])?);
}
Ok(U)
}
// decodeFirmwareVersion @ 591
fn v_decodeFirmwareVersion_148(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_args_149=Cell::new(U);
store(&v_args_149,arg(args,0));
{

return Ok(c.concat(&[S(""),c.get(v_args_149.get(),D(0.0))?,S("."),c.get(v_args_149.get(),D(1.0))?,S("")]));
}
Ok(U)
}
// decodeSerial @ 594
fn v_decodeSerial_150(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_args_151=Cell::new(U);
store(&v_args_151,arg(args,0));
{
let v_text_152=Cell::new(U);
store(&v_text_152,S(""));
{'v_loop_153: for elem in c.items(v_args_151.get())?{c.step()?;let v_byte_154=Cell::new(U);store(&v_byte_154,elem);'v_loop_153_next: {{

if c.truth(B(c.eq(v_byte_154.get(),D(0.0)))){break 'v_loop_153;}
let _={let old=v_text_152.get();let new=c.add(old,c.method(c.global("String"),S("fromCharCode"),&[v_byte_154.get()])?);store(&v_text_152,new);new};
}}}}
return Ok(c.method(v_text_152.get(),S("trim"),&[])?);
}
Ok(U)
}
// decodeBatteryPercent @ 603
fn v_decodeBatteryPercent_155(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_args_156=Cell::new(U);
store(&v_args_156,arg(args,0));
{

return Ok(c.method(c.global("Math"),S("round"),&[D(c.num(D(c.num(c.get(v_args_156.get(),D(1.0))?)*c.num(D(100.0))))/c.num(c.load("m_razer_codec",super::m_razer_codec::init,"BATTERY_SCALE")?))])?);
}
Ok(U)
}
// decodeLowPowerThreshold @ 616
fn v_decodeLowPowerThreshold_157(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_args_158=Cell::new(U);
store(&v_args_158,arg(args,0));
{

return Ok(c.method(c.global("Math"),S("round"),&[D(c.num(D(c.num(c.get(v_args_158.get(),D(0.0))?)*c.num(D(100.0))))/c.num(c.load("m_razer_codec",super::m_razer_codec::init,"BATTERY_SCALE")?))])?);
}
Ok(U)
}
// encodeBatteryLevel @ 619
fn v_encodeBatteryLevel_159(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_percent_160=Cell::new(U);
store(&v_percent_160,arg(args,0));
{

return Ok(c.method(c.global("Math"),S("round"),&[D(c.num(D(c.num(v_percent_160.get())*c.num(c.load("m_razer_codec",super::m_razer_codec::init,"BATTERY_SCALE")?)))/c.num(D(100.0)))])?);
}
Ok(U)
}
// decodeCharging @ 622
fn v_decodeCharging_161(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_args_162=Cell::new(U);
store(&v_args_162,arg(args,0));
{

return Ok(B(c.eq(c.get(v_args_162.get(),D(1.0))?,D(1.0))));
}
Ok(U)
}
// decodeSleepTimeout @ 629
fn v_decodeSleepTimeout_163(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_args_164=Cell::new(U);
store(&v_args_164,arg(args,0));
{

return Ok(D((c.int(D((c.int(c.get(v_args_164.get(),D(0.0))?)<<(c.int(D(8.0))&31))as f64))|c.int(c.get(v_args_164.get(),D(1.0))?))as f64));
}
Ok(U)
}
// decodeDpi @ 632
fn v_decodeDpi_165(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_args_166=Cell::new(U);
store(&v_args_166,arg(args,0));
{

return Ok(c.obj(&[(S("x"),D((c.int(D((c.int(c.get(v_args_166.get(),D(1.0))?)<<(c.int(D(8.0))&31))as f64))|c.int(c.get(v_args_166.get(),D(2.0))?))as f64)),
(S("y"),D((c.int(D((c.int(c.get(v_args_166.get(),D(3.0))?)<<(c.int(D(8.0))&31))as f64))|c.int(c.get(v_args_166.get(),D(4.0))?))as f64))]));
}
Ok(U)
}
// decodeDpiStages @ 635
fn v_decodeDpiStages_167(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_args_168=Cell::new(U);
store(&v_args_168,arg(args,0));
{
let v_count_169=Cell::new(U);
let v_stages_170=Cell::new(U);
store(&v_count_169,c.get(v_args_168.get(),D(2.0))?);
store(&v_stages_170,c.list(&[]));
{let v_index_172=Cell::new(U);store(&v_index_172,D(0.0));'v_loop_171: while c.truth(B(c.cmp(v_index_172.get(),v_count_169.get())<0.0)){c.step()?;'v_loop_171_next: {{
let v_offset_173=Cell::new(U);
store(&v_offset_173,c.add(c.load("m_razer_codec",super::m_razer_codec::init,"STAGE_OFFSET")?,D(c.num(v_index_172.get())*c.num(c.load("m_razer_codec",super::m_razer_codec::init,"STAGE_LENGTH")?))));
if c.truth(B(c.cmp(c.add(v_offset_173.get(),D(4.0)),c.get(v_args_168.get(),S("length"))?)>=0.0)){break 'v_loop_171;}
let _=c.method(v_stages_170.get(),S("push"),&[c.obj(&[(S("x"),D((c.int(D((c.int(c.get(v_args_168.get(),c.add(v_offset_173.get(),D(1.0)))?)<<(c.int(D(8.0))&31))as f64))|c.int(c.get(v_args_168.get(),c.add(v_offset_173.get(),D(2.0)))?))as f64)),
(S("y"),D((c.int(D((c.int(c.get(v_args_168.get(),c.add(v_offset_173.get(),D(3.0)))?)<<(c.int(D(8.0))&31))as f64))|c.int(c.get(v_args_168.get(),c.add(v_offset_173.get(),D(4.0)))?))as f64))])])?;
}}let _={let old=v_index_172.get();let new=c.add(old,D(1.0));store(&v_index_172,new);new};}}
return Ok(c.obj(&[(S("active"),c.get(v_args_168.get(),D(1.0))?),
(S("stages"),v_stages_170.get())]));
}
Ok(U)
}
// decodeLiftOff @ 680
fn v_decodeLiftOff_174(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_args_175=Cell::new(U);
store(&v_args_175,arg(args,0));
{

return Ok(c.obj(&[(S("tracking"),{let left=c.get(c.load("m_razer_codec",super::m_razer_codec::init,"RAZER_TRACKING_DISTANCES")?,c.get(v_args_175.get(),D(2.0))?)?;if left.nil(){Null}else{left}}),
(S("liftOff"),c.add(c.get(v_args_175.get(),D(3.0))?,D(1.0))),
(S("landing"),c.add(c.get(v_args_175.get(),D(4.0))?,D(1.0)))]));
}
Ok(U)
}
// razerMaxLanding @ 697
fn v_razerMaxLanding_176(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_liftOff_177=Cell::new(U);
store(&v_liftOff_177,arg(args,0));
{

return Ok(c.method(c.global("Math"),S("min"),&[c.load("m_razer_codec",super::m_razer_codec::init,"RAZER_LANDING_MAX")?,c.method(c.global("Math"),S("max"),&[c.load("m_razer_codec",super::m_razer_codec::init,"RAZER_LANDING_MIN")?,D(c.num(v_liftOff_177.get())-c.num(D(1.0)))])?])?);
}
Ok(U)
}
// razerSetTrackingDistanceCommand @ 709
fn v_razerSetTrackingDistanceCommand_178(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_distance_179=Cell::new(U);
store(&v_distance_179,arg(args,0));
{
let v_level_180=Cell::new(U);
store(&v_level_180,c.method(c.load("m_razer_codec",super::m_razer_codec::init,"RAZER_TRACKING_DISTANCES")?,S("indexOf"),&[v_distance_179.get()])?);
if c.truth(B(c.cmp(v_level_180.get(),D(0.0))<0.0)){return Err(c.new_(c.load("m_razer_codec",super::m_razer_codec::init,"RazerProtocolError")?,&[c.concat(&[S(""),v_distance_179.get(),S(" is not a tracking distance this mouse offers.")])])?);}
return Ok({let v_obj_181=c.obj(&[]);c.copy(v_obj_181,c.get(c.load("m_razer_codec",super::m_razer_codec::init,"RAZER_WRITE")?,S("sensorSetting"))?)?;
c.set(v_obj_181,S("args"),c.list(&[D(0.0),c.load("m_razer_codec",super::m_razer_codec::init,"RAZER_SENSOR_SELECTOR")?,c.get(c.load("m_razer_codec",super::m_razer_codec::init,"RAZER_SENSOR_SETTING")?,S("trackingDistance"))?,v_level_180.get()]))?;v_obj_181});
}
Ok(U)
}
// razerEnableAsymmetricLiftOffCommand @ 728
fn v_razerEnableAsymmetricLiftOffCommand_182(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok({let v_obj_183=c.obj(&[]);c.copy(v_obj_183,c.get(c.load("m_razer_codec",super::m_razer_codec::init,"RAZER_WRITE")?,S("sensorSetting"))?)?;
c.set(v_obj_183,S("args"),c.list(&[D(0.0),c.load("m_razer_codec",super::m_razer_codec::init,"RAZER_SENSOR_SELECTOR")?,c.get(c.load("m_razer_codec",super::m_razer_codec::init,"RAZER_SENSOR_SETTING")?,S("asymmetric"))?,D(1.0)]))?;v_obj_183});
}
Ok(U)
}
// razerEnableAsymmetricLiftOffCanonicalCommand @ 740
fn v_razerEnableAsymmetricLiftOffCanonicalCommand_184(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok({let v_obj_185=c.obj(&[]);c.copy(v_obj_185,c.get(c.load("m_razer_codec",super::m_razer_codec::init,"RAZER_WRITE")?,S("sensorSetting"))?)?;
c.set(v_obj_185,S("args"),c.list(&[D(0.0),c.load("m_razer_codec",super::m_razer_codec::init,"RAZER_SENSOR_SELECTOR")?,c.get(c.load("m_razer_codec",super::m_razer_codec::init,"RAZER_SENSOR_SETTING")?,S("asymmetric"))?,D(0.0)]))?;v_obj_185});
}
Ok(U)
}
// razerEnableSensorCalibrationCommand @ 754
fn v_razerEnableSensorCalibrationCommand_186(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.obj(&[(S("commandClass"),D(11.0)),
(S("commandId"),D(3.0)),
(S("dataSize"),D(3.0)),
(S("args"),c.list(&[D(0.0),c.load("m_razer_codec",super::m_razer_codec::init,"RAZER_SENSOR_SELECTOR")?,D(1.0)]))]));
}
Ok(U)
}
// razerSetLiftOffCommand @ 773
fn v_razerSetLiftOffCommand_187(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_liftOff_188=Cell::new(U);
let v_landing_189=Cell::new(U);
store(&v_liftOff_188,arg(args,0));
store(&v_landing_189,arg(args,1));
{

if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_liftOff_188.get()])?));if !c.truth(left){B(c.cmp(v_liftOff_188.get(),c.load("m_razer_codec",super::m_razer_codec::init,"RAZER_LIFT_OFF_MIN")?)<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_liftOff_188.get(),c.load("m_razer_codec",super::m_razer_codec::init,"RAZER_LIFT_OFF_MAX")?)>0.0)}else{left}}){{

return Err(c.new_(c.load("m_razer_codec",super::m_razer_codec::init,"RazerProtocolError")?,&[c.concat(&[S("Lift-off must be a whole number between "),c.load("m_razer_codec",super::m_razer_codec::init,"RAZER_LIFT_OFF_MIN")?,S(" and "),c.load("m_razer_codec",super::m_razer_codec::init,"RAZER_LIFT_OFF_MAX")?,S(".")])])?);
}}
if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_landing_189.get()])?));if !c.truth(left){B(c.cmp(v_landing_189.get(),c.load("m_razer_codec",super::m_razer_codec::init,"RAZER_LANDING_MIN")?)<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_landing_189.get(),c.load("m_razer_codec",super::m_razer_codec::init,"RAZER_LANDING_MAX")?)>0.0)}else{left}}){{

return Err(c.new_(c.load("m_razer_codec",super::m_razer_codec::init,"RazerProtocolError")?,&[c.concat(&[S("Landing must be a whole number between "),c.load("m_razer_codec",super::m_razer_codec::init,"RAZER_LANDING_MIN")?,S(" and "),c.load("m_razer_codec",super::m_razer_codec::init,"RAZER_LANDING_MAX")?,S(".")])])?);
}}
if c.truth(B(c.cmp(v_landing_189.get(),v_liftOff_188.get())>=0.0)){{

return Err(c.new_(c.load("m_razer_codec",super::m_razer_codec::init,"RazerProtocolError")?,&[c.concat(&[S("Landing ("),v_landing_189.get(),S(") must be below lift-off ("),v_liftOff_188.get(),S(").")])])?);
}}
return Ok({let v_obj_190=c.obj(&[]);c.copy(v_obj_190,c.get(c.load("m_razer_codec",super::m_razer_codec::init,"RAZER_WRITE")?,S("liftOff"))?)?;
c.set(v_obj_190,S("args"),c.list(&[D(0.0),c.load("m_razer_codec",super::m_razer_codec::init,"RAZER_SENSOR_SELECTOR")?,D(c.num(v_liftOff_188.get())-c.num(D(1.0))),D(c.num(v_landing_189.get())-c.num(D(1.0))),D(0.0),D(0.0),D(0.0),D(0.0),D(0.0),D(0.0)]))?;v_obj_190});
}
Ok(U)
}
// decodeLegacyPollingRate @ 795
fn v_decodeLegacyPollingRate_191(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_args_192=Cell::new(U);
store(&v_args_192,arg(args,0));
{

if c.truth(B(!c.truth(c.get(v_args_192.get(),D(0.0))?))){return Err(c.new_(c.load("m_razer_codec",super::m_razer_codec::init,"RazerProtocolError")?,&[S("The mouse reported an unknown polling rate.")])?);}
return Ok(c.method(c.global("Math"),S("round"),&[D(c.num(D(1000.0))/c.num(c.get(v_args_192.get(),D(0.0))?))])?);
}
Ok(U)
}
// decodeExtendedPollingRate @ 805
fn v_decodeExtendedPollingRate_193(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_args_194=Cell::new(U);
store(&v_args_194,arg(args,0));
{

if c.truth(B(!c.truth(c.get(v_args_194.get(),D(1.0))?))){return Err(c.new_(c.load("m_razer_codec",super::m_razer_codec::init,"RazerProtocolError")?,&[S("The mouse reported an unknown polling rate.")])?);}
return Ok(c.method(c.global("Math"),S("round"),&[D(c.num(D(8000.0))/c.num(c.get(v_args_194.get(),D(1.0))?))])?);
}
Ok(U)
}
// razerButtonControlIndex @ 836
fn v_razerButtonControlIndex_195(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_control_196=Cell::new(U);
store(&v_control_196,arg(args,0));
{
let v_index_197=Cell::new(U);
store(&v_index_197,c.get(c.load("m_razer_codec",super::m_razer_codec::init,"RAZER_BUTTON_CONTROL_INDEX")?,v_control_196.get())?);
if c.truth(B(c.eq(v_index_197.get(),U))){return Err(c.new_(c.load("m_razer_codec",super::m_razer_codec::init,"RazerProtocolError")?,&[c.concat(&[S("\""),c.call(c.global("String"),U,&[v_control_196.get()])?,S("\" is not a button control.")])])?);}
return Ok(v_index_197.get());
}
Ok(U)
}
// razerEncodeButtonMapping @ 941
fn v_razerEncodeButtonMapping_198(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_mapping_199=Cell::new(U);
store(&v_mapping_199,arg(args,0));
{
let v_control_200=Cell::new(U);
if c.truth(B(c.eq(v_mapping_199.get(),S("Disabled")))){return Ok(c.list(&[D(0.0),D(0.0),D(0.0)]));}
if c.truth(B(c.eq(v_mapping_199.get(),S("Hypershift")))){return Ok(c.list(&[D(12.0),D(1.0),D(1.0)]));}
store(&v_control_200,c.get(c.load("m_razer_codec",super::m_razer_codec::init,"RAZER_MAPPING_CONTROL")?,v_mapping_199.get())?);
if c.truth(B(!c.truth(v_control_200.get()))){return Err(c.new_(c.load("m_razer_codec",super::m_razer_codec::init,"RazerProtocolError")?,&[c.concat(&[S("\""),v_mapping_199.get(),S("\" is not a button mapping this driver can send.")])])?);}
return Ok(c.list(&[D(1.0),D(1.0),c.get(c.load("m_razer_codec",super::m_razer_codec::init,"RAZER_BUTTON_CONTROL_INDEX")?,v_control_200.get())?]));
}
Ok(U)
}
// callback @ 969
fn v_callback_207(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_value_205=caps[0];
let v_control_208=Cell::new(U);
let v_v_209=arg(args,0);store(&v_control_208,c.get(v_v_209,D(0.0))?);
Ok(B(c.eq(c.get(c.load("m_razer_codec",super::m_razer_codec::init,"RAZER_BUTTON_CONTROL_INDEX")?,v_control_208.get())?,c.val(v_value_205))))
}
// razerDecodeButtonMapping @ 958
fn v_razerDecodeButtonMapping_201(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_args_202=Cell::new(U);
store(&v_args_202,arg(args,0));
{
let v_type_203=Cell::new(U);
let v_len_204=Cell::new(U);
let v_value_205=c.slot(U);
let v_entry_206=Cell::new(U);
store(&v_type_203,c.get(v_args_202.get(),D(3.0))?);
store(&v_len_204,c.get(v_args_202.get(),D(4.0))?);
c.assign(v_value_205,c.get(v_args_202.get(),D(5.0))?);
if c.truth(B(c.eq(v_type_203.get(),D(0.0)))){return Ok(S("Disabled"));}
if c.truth({let left={let left=B(c.eq(v_type_203.get(),D(12.0)));if c.truth(left){B(c.eq(v_len_204.get(),D(1.0)))}else{left}};if c.truth(left){B(c.eq(c.val(v_value_205),D(1.0)))}else{left}}){return Ok(S("Hypershift"));}
if c.truth(B(!c.eq(v_type_203.get(),D(1.0)))){return Ok(Null);}
store(&v_entry_206,c.method(c.method(c.global("Object"),S("entries"),&[c.load("m_razer_codec",super::m_razer_codec::init,"RAZER_CONTROL_MAPPING_LABEL")?])?,S("find"),&[c.func(v_callback_207,false,Some(this),&[v_value_205])])?);
return Ok({if c.truth(v_entry_206.get()){c.get(v_entry_206.get(),D(1.0))?}else{Null}});
}
Ok(U)
}
// razerReadKeymapTableCommand @ 987
fn v_razerReadKeymapTableCommand_210(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_profile_211=Cell::new(U);
let v_layer_212=Cell::new(U);
let v_v_213=arg(args,0);store(&v_profile_211,if v_v_213.undef(){c.load("m_razer_codec",super::m_razer_codec::init,"RAZER_STORAGE")?}else{v_v_213});
let v_v_214=arg(args,1);store(&v_layer_212,if v_v_214.undef(){c.load("m_razer_codec",super::m_razer_codec::init,"RAZER_STANDARD_LAYER")?}else{v_v_214});
{

return Ok(c.obj(&[(S("commandClass"),D(2.0)),
(S("commandId"),D(142.0)),
(S("dataSize"),D(80.0)),
(S("args"),c.list(&[v_profile_211.get(),D(0.0),v_layer_212.get()]))]));
}
Ok(U)
}
// razerDecodeKeymapTable @ 998
fn v_razerDecodeKeymapTable_215(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_args_216=Cell::new(U);
let v_profile_217=Cell::new(U);
let v_layer_218=Cell::new(U);
let v_tableStart_219=Cell::new(U);
store(&v_args_216,arg(args,0));
let v_v_220=arg(args,1);store(&v_profile_217,if v_v_220.undef(){c.load("m_razer_codec",super::m_razer_codec::init,"RAZER_STORAGE")?}else{v_v_220});
let v_v_221=arg(args,2);store(&v_layer_218,if v_v_221.undef(){c.load("m_razer_codec",super::m_razer_codec::init,"RAZER_STANDARD_LAYER")?}else{v_v_221});
let v_v_222=arg(args,3);store(&v_tableStart_219,if v_v_222.undef(){c.load("m_razer_codec",super::m_razer_codec::init,"RAZER_KEYMAP_TABLE_START")?}else{v_v_222});
{
let v_RECORD_LENGTH_223=Cell::new(U);
let v_table_224=Cell::new(U);
let v_seen_225=Cell::new(U);
store(&v_RECORD_LENGTH_223,D(8.0));
if c.truth(B(c.cmp(c.get(v_args_216.get(),S("length"))?,c.add(v_tableStart_219.get(),v_RECORD_LENGTH_223.get()))<0.0)){return Ok(Null);}
store(&v_table_224,c.new_(c.global("Map"),&[])?);
store(&v_seen_225,D(0.0));
{let v_at_227=Cell::new(U);store(&v_at_227,v_tableStart_219.get());'v_loop_226: while c.truth(B(c.cmp(c.add(v_at_227.get(),v_RECORD_LENGTH_223.get()),D(c.num(c.get(v_args_216.get(),S("length"))?)-c.num(D(1.0))))<=0.0)){c.step()?;'v_loop_226_next: {{
let v_control_228=Cell::new(U);
let v_type_229=Cell::new(U);
let v_action_230=Cell::new(U);
let v_mapping_231=Cell::new(U);
let v_key_232=Cell::new(U);
let v_label_233=Cell::new(U);
store(&v_control_228,c.get(v_args_216.get(),v_at_227.get())?);
store(&v_type_229,c.get(v_args_216.get(),c.add(v_at_227.get(),D(1.0)))?);
if c.truth({let left=B(c.eq(v_control_228.get(),D(0.0)));if c.truth(left){B(c.eq(v_type_229.get(),D(0.0)))}else{left}}){break 'v_loop_226;}
if c.truth(B(!c.truth(c.method(c.load("m_razer_codec",super::m_razer_codec::init,"KEYMAP_CONTROL_IDS")?,S("has"),&[v_control_228.get()])?))){return Ok(Null);}
if c.truth({let left={let left={let left={let left=B(!c.eq(v_type_229.get(),D(0.0)));if c.truth(left){B(!c.eq(v_type_229.get(),D(1.0)))}else{left}};if c.truth(left){B(!c.eq(v_type_229.get(),D(2.0)))}else{left}};if c.truth(left){B(!c.eq(v_type_229.get(),D(6.0)))}else{left}};if c.truth(left){B(!c.eq(v_type_229.get(),D(12.0)))}else{left}}){return Ok(Null);}
store(&v_action_230,c.new_(c.global("Uint8Array"),&[D(8.0)])?);
let _={let obj=v_action_230.get();let key=D(0.0);c.set(obj,key,v_profile_217.get())?};
let _={let obj=v_action_230.get();let key=D(1.0);c.set(obj,key,v_control_228.get())?};
let _={let obj=v_action_230.get();let key=D(2.0);c.set(obj,key,v_layer_218.get())?};
let _={let obj=v_action_230.get();let key=D(3.0);c.set(obj,key,v_type_229.get())?};
let _={let obj=v_action_230.get();let key=D(4.0);c.set(obj,key,{if c.truth(B(c.eq(v_type_229.get(),D(2.0)))){D(2.0)}else{D(1.0)}})?};
let _={let obj=v_action_230.get();let key=D(5.0);c.set(obj,key,c.get(v_args_216.get(),c.add(v_at_227.get(),D(3.0)))?)?};
let _={let obj=v_action_230.get();let key=D(6.0);c.set(obj,key,c.get(v_args_216.get(),c.add(v_at_227.get(),D(4.0)))?)?};
store(&v_mapping_231,c.call(c.load("m_razer_codec",super::m_razer_codec::init,"razerDecodeButtonMapping")?,U,&[v_action_230.get()])?);
store(&v_key_232,{if c.truth(v_mapping_231.get()){Null}else{c.call(c.load("m_razer_codec",super::m_razer_codec::init,"razerDecodeKeyboardMapping")?,U,&[v_action_230.get()])?}});
store(&v_label_233,{let left=v_mapping_231.get();if left.nil(){{if c.truth(v_key_232.get()){c.call(c.load("m_razer_codec",super::m_razer_codec::init,"razerKeyLabel")?,U,&[v_key_232.get()])?}else{c.call(c.load("m_razer_codec",super::m_razer_codec::init,"razerDecodeDpiAction")?,U,&[v_action_230.get()])?}}}else{left}});
if c.truth({let left=v_label_233.get();if c.truth(left){B(!c.truth(c.method(v_table_224.get(),S("has"),&[v_control_228.get()])?))}else{left}}){let _=c.method(v_table_224.get(),S("set"),&[v_control_228.get(),v_label_233.get()])?;}
let _={let old=v_seen_225.get();let new=c.add(old,D(1.0));store(&v_seen_225,new);new};
}}let _={let old=v_at_227.get();let new=c.add(old,v_RECORD_LENGTH_223.get());store(&v_at_227,new);new};}}
return Ok({if c.truth({let left=B(c.cmp(v_seen_225.get(),D(2.0))>=0.0);if c.truth(left){B(c.cmp(c.get(v_table_224.get(),S("size"))?,D(0.0))>0.0)}else{left}}){v_table_224.get()}else{Null}});
}
Ok(U)
}
// razerReadButtonMappingCommand @ 1034
fn v_razerReadButtonMappingCommand_234(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_control_235=Cell::new(U);
let v_layer_236=Cell::new(U);
store(&v_control_235,arg(args,0));
let v_v_237=arg(args,1);store(&v_layer_236,if v_v_237.undef(){c.load("m_razer_codec",super::m_razer_codec::init,"RAZER_STANDARD_LAYER")?}else{v_v_237});
{

return Ok({let v_obj_238=c.obj(&[]);c.copy(v_obj_238,c.get(c.load("m_razer_codec",super::m_razer_codec::init,"RAZER_READ")?,S("buttonMapping"))?)?;
c.set(v_obj_238,S("args"),c.list(&[D(1.0),c.call(c.load("m_razer_codec",super::m_razer_codec::init,"razerButtonControlIndex")?,U,&[v_control_235.get()])?,v_layer_236.get()]))?;v_obj_238});
}
Ok(U)
}
// razerSetButtonMappingCommand @ 1045
fn v_razerSetButtonMappingCommand_239(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_control_240=Cell::new(U);
let v_mapping_241=Cell::new(U);
let v_layer_242=Cell::new(U);
store(&v_control_240,arg(args,0));
store(&v_mapping_241,arg(args,1));
let v_v_243=arg(args,2);store(&v_layer_242,if v_v_243.undef(){c.load("m_razer_codec",super::m_razer_codec::init,"RAZER_STANDARD_LAYER")?}else{v_v_243});
{
let v_type_244=Cell::new(U);
let v_len_245=Cell::new(U);
let v_value_246=Cell::new(U);
if c.truth({let left=B(c.eq(v_control_240.get(),c.load("m_razer_codec",super::m_razer_codec::init,"RAZER_LOCKED_BUTTON_CONTROL")?));if c.truth(left){B(!c.eq(v_mapping_241.get(),c.get(c.load("m_razer_codec",super::m_razer_codec::init,"RAZER_BUTTON_CONTROL_LABEL")?,c.load("m_razer_codec",super::m_razer_codec::init,"RAZER_LOCKED_BUTTON_CONTROL")?)?))}else{left}}){{

return Err(c.new_(c.load("m_razer_codec",super::m_razer_codec::init,"RazerProtocolError")?,&[c.concat(&[S(""),c.get(c.load("m_razer_codec",super::m_razer_codec::init,"RAZER_BUTTON_CONTROL_LABEL")?,c.load("m_razer_codec",super::m_razer_codec::init,"RAZER_LOCKED_BUTTON_CONTROL")?)?,S(" is fixed on the Standard layer and cannot be reassigned or disabled.")])])?);
}}
let v_v_247=c.call(c.load("m_razer_codec",super::m_razer_codec::init,"razerEncodeButtonMapping")?,U,&[v_mapping_241.get()])?;store(&v_type_244,c.get(v_v_247,D(0.0))?);store(&v_len_245,c.get(v_v_247,D(1.0))?);store(&v_value_246,c.get(v_v_247,D(2.0))?);
return Ok({let v_obj_248=c.obj(&[]);c.copy(v_obj_248,c.get(c.load("m_razer_codec",super::m_razer_codec::init,"RAZER_WRITE")?,S("buttonMapping"))?)?;
c.set(v_obj_248,S("args"),c.list(&[D(1.0),c.call(c.load("m_razer_codec",super::m_razer_codec::init,"razerButtonControlIndex")?,U,&[v_control_240.get()])?,v_layer_242.get(),v_type_244.get(),v_len_245.get(),v_value_246.get(),D(0.0),D(0.0),D(0.0),D(0.0)]))?;v_obj_248});
}
Ok(U)
}
// razerKeyLabel @ 1128
fn v_razerKeyLabel_249(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_key_250=Cell::new(U);
store(&v_key_250,arg(args,0));
{
let v_parts_251=Cell::new(U);
let v_name_252=Cell::new(U);
store(&v_parts_251,c.list(&[]));
if c.truth(D((c.int(c.get(v_key_250.get(),S("mods"))?)&c.int(c.get(c.load("m_razer_codec",super::m_razer_codec::init,"RAZER_KEY_MODIFIERS")?,S("ctrl"))?))as f64)){let _=c.method(v_parts_251.get(),S("push"),&[S("Ctrl")])?;}
if c.truth(D((c.int(c.get(v_key_250.get(),S("mods"))?)&c.int(c.get(c.load("m_razer_codec",super::m_razer_codec::init,"RAZER_KEY_MODIFIERS")?,S("shift"))?))as f64)){let _=c.method(v_parts_251.get(),S("push"),&[S("Shift")])?;}
if c.truth(D((c.int(c.get(v_key_250.get(),S("mods"))?)&c.int(c.get(c.load("m_razer_codec",super::m_razer_codec::init,"RAZER_KEY_MODIFIERS")?,S("alt"))?))as f64)){let _=c.method(v_parts_251.get(),S("push"),&[S("Alt")])?;}
if c.truth(D((c.int(c.get(v_key_250.get(),S("mods"))?)&c.int(c.get(c.load("m_razer_codec",super::m_razer_codec::init,"RAZER_KEY_MODIFIERS")?,S("meta"))?))as f64)){let _=c.method(v_parts_251.get(),S("push"),&[S("Meta")])?;}
store(&v_name_252,{let left=c.get(c.load("m_razer_codec",super::m_razer_codec::init,"RAZER_KEY_NAMES")?,c.get(v_key_250.get(),S("usage"))?)?;if left.nil(){c.concat(&[S("0x"),c.method(c.method(c.get(v_key_250.get(),S("usage"))?,S("toString"),&[D(16.0)])?,S("padStart"),&[D(2.0),S("0")])?,S("")])}else{left}});
let _=c.method(v_parts_251.get(),S("push"),&[{if c.truth({let left=B(c.cmp(c.get(v_key_250.get(),S("usage"))?,D(89.0))>=0.0);if c.truth(left){B(c.cmp(c.get(v_key_250.get(),S("usage"))?,D(97.0))<=0.0)}else{left}}){c.concat(&[S("Numpad "),c.add(D(c.num(c.get(v_key_250.get(),S("usage"))?)-c.num(D(89.0))),D(1.0)),S("")])}else{v_name_252.get()}}])?;
return Ok(c.method(v_parts_251.get(),S("join"),&[S("+")])?);
}
Ok(U)
}
// razerSetKeyboardMappingCommand @ 1142
fn v_razerSetKeyboardMappingCommand_253(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_control_254=Cell::new(U);
let v_key_255=Cell::new(U);
let v_layer_256=Cell::new(U);
store(&v_control_254,arg(args,0));
store(&v_key_255,arg(args,1));
let v_v_257=arg(args,2);store(&v_layer_256,if v_v_257.undef(){c.load("m_razer_codec",super::m_razer_codec::init,"RAZER_STANDARD_LAYER")?}else{v_v_257});
{

if c.truth(B(c.eq(v_control_254.get(),c.load("m_razer_codec",super::m_razer_codec::init,"RAZER_LOCKED_BUTTON_CONTROL")?))){{

return Err(c.new_(c.load("m_razer_codec",super::m_razer_codec::init,"RazerProtocolError")?,&[c.concat(&[S(""),c.get(c.load("m_razer_codec",super::m_razer_codec::init,"RAZER_BUTTON_CONTROL_LABEL")?,c.load("m_razer_codec",super::m_razer_codec::init,"RAZER_LOCKED_BUTTON_CONTROL")?)?,S(" is fixed on the Standard layer and cannot be reassigned or disabled.")])])?);
}}
if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[c.get(v_key_255.get(),S("usage"))?])?));if !c.truth(left){B(c.cmp(c.get(v_key_255.get(),S("usage"))?,D(1.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(c.get(v_key_255.get(),S("usage"))?,D(255.0))>0.0)}else{left}}){{

return Err(c.new_(c.load("m_razer_codec",super::m_razer_codec::init,"RazerProtocolError")?,&[c.concat(&[S("Key usage "),c.get(v_key_255.get(),S("usage"))?,S(" is not a single HID keyboard usage.")])])?);
}}
if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[c.get(v_key_255.get(),S("mods"))?])?));if !c.truth(left){B(c.cmp(c.get(v_key_255.get(),S("mods"))?,D(0.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(c.get(v_key_255.get(),S("mods"))?,D(15.0))>0.0)}else{left}}){{

return Err(c.new_(c.load("m_razer_codec",super::m_razer_codec::init,"RazerProtocolError")?,&[c.concat(&[S("Modifier mask "),c.get(v_key_255.get(),S("mods"))?,S(" is outside Ctrl, Shift, Alt and Meta.")])])?);
}}
return Ok({let v_obj_258=c.obj(&[]);c.copy(v_obj_258,c.get(c.load("m_razer_codec",super::m_razer_codec::init,"RAZER_WRITE")?,S("buttonMapping"))?)?;
c.set(v_obj_258,S("args"),c.list(&[D(1.0),c.call(c.load("m_razer_codec",super::m_razer_codec::init,"razerButtonControlIndex")?,U,&[v_control_254.get()])?,v_layer_256.get(),D(2.0),D(2.0),c.get(v_key_255.get(),S("mods"))?,c.get(v_key_255.get(),S("usage"))?,D(0.0),D(0.0),D(0.0)]))?;v_obj_258});
}
Ok(U)
}
// razerDecodeDpiAction @ 1174
fn v_razerDecodeDpiAction_259(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_args_260=Cell::new(U);
store(&v_args_260,arg(args,0));
{

if c.truth(B(!c.eq(c.get(v_args_260.get(),D(3.0))?,D(6.0)))){return Ok(Null);}
return Ok({let left=c.get(c.load("m_razer_codec",super::m_razer_codec::init,"RAZER_DPI_ACTION_LABELS")?,{let left=c.get(v_args_260.get(),D(5.0))?;if left.nil(){D(-c.num(D(1.0)))}else{left}})?;if left.nil(){Null}else{left}});
}
Ok(U)
}
// razerDecodeKeyboardMapping @ 1184
fn v_razerDecodeKeyboardMapping_261(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_args_262=Cell::new(U);
store(&v_args_262,arg(args,0));
{

if c.truth(B(!c.eq(c.get(v_args_262.get(),D(3.0))?,D(2.0)))){return Ok(Null);}
return Ok(c.obj(&[(S("mods"),{let left=c.get(v_args_262.get(),D(5.0))?;if left.nil(){D(0.0)}else{left}}),
(S("usage"),{let left=c.get(v_args_262.get(),D(6.0))?;if left.nil(){D(0.0)}else{left}})]));
}
Ok(U)
}
// razerButtonRecordIsFor @ 1281
fn v_razerButtonRecordIsFor_263(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_record_264=Cell::new(U);
let v_control_265=Cell::new(U);
store(&v_record_264,arg(args,0));
store(&v_control_265,arg(args,1));
{

return Ok({let left={let left=B(c.cmp(c.get(v_record_264.get(),S("length"))?,c.load("m_razer_codec",super::m_razer_codec::init,"BUTTON_RECORD_LENGTH")?)>=0.0);if c.truth(left){B(c.eq(c.get(v_record_264.get(),D(0.0))?,D(1.0)))}else{left}};if c.truth(left){B(c.eq(c.get(v_record_264.get(),D(1.0))?,c.call(c.load("m_razer_codec",super::m_razer_codec::init,"razerButtonControlIndex")?,U,&[v_control_265.get()])?))}else{left}});
}
Ok(U)
}
// razerButtonActionMatches @ 1285
fn v_razerButtonActionMatches_266(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_command_267=Cell::new(U);
let v_record_268=Cell::new(U);
store(&v_command_267,arg(args,0));
store(&v_record_268,arg(args,1));
{
let v_sent_269=Cell::new(U);
store(&v_sent_269,{let left=c.get(v_command_267.get(),S("args"))?;if left.nil(){c.list(&[])}else{left}});
{let v_index_271=Cell::new(U);store(&v_index_271,D(3.0));'v_loop_270: while c.truth(B(c.cmp(v_index_271.get(),c.load("m_razer_codec",super::m_razer_codec::init,"BUTTON_RECORD_LENGTH")?)<0.0)){c.step()?;'v_loop_270_next: {{

if c.truth(B(!c.eq(c.get(v_record_268.get(),v_index_271.get())?,{let left=c.get(v_sent_269.get(),v_index_271.get())?;if left.nil(){D(0.0)}else{left}}))){return Ok(B(false));}
}}let _={let old=v_index_271.get();let new=c.add(old,D(1.0));store(&v_index_271,new);new};}}
return Ok(B(true));
}
Ok(U)
}
// callback @ 1315
fn v_callback_281(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_byte_282=Cell::new(U);
store(&v_byte_282,arg(args,0));
Ok(B(c.eq(v_byte_282.get(),D(0.0))))
}
// callback @ 1320
fn v_callback_287(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_bytes_285=caps[0];
let v_byte_288=Cell::new(U);
let v_index_289=Cell::new(U);
store(&v_byte_288,arg(args,0));
store(&v_index_289,arg(args,1));
Ok(B(c.eq(v_byte_288.get(),{let left=c.get(c.val(v_bytes_285),v_index_289.get())?;if left.nil(){D(0.0)}else{left}})))
}
// razerDecodeNagaButtonAction @ 1307
fn v_razerDecodeNagaButtonAction_272(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_args_273=Cell::new(U);
store(&v_args_273,arg(args,0));
{
let v_action_274=Cell::new(U);
if c.truth(B(c.cmp(c.get(v_args_273.get(),S("length"))?,c.load("m_razer_codec",super::m_razer_codec::init,"BUTTON_RECORD_LENGTH")?)<0.0)){return Ok(Null);}
store(&v_action_274,c.method(v_args_273.get(),S("subarray"),&[D(3.0),c.load("m_razer_codec",super::m_razer_codec::init,"BUTTON_RECORD_LENGTH")?])?);
if c.truth(B(c.eq(c.get(v_action_274.get(),D(0.0))?,D(2.0)))){{
let v_length_275=Cell::new(U);
let v_mods_276=Cell::new(U);
let v_usage_277=Cell::new(U);
let v_shortForm_278=Cell::new(U);
let v_longForm_279=Cell::new(U);
let v_v_280=v_action_274.get();store(&v_length_275,c.get(v_v_280,D(1.0))?);store(&v_mods_276,c.get(v_v_280,D(2.0))?);store(&v_usage_277,c.get(v_v_280,D(3.0))?);
store(&v_shortForm_278,{let left=B(c.eq(v_length_275.get(),D(1.0)));if c.truth(left){B(c.eq(v_mods_276.get(),D(0.0)))}else{left}});
store(&v_longForm_279,{let left=B(c.eq(v_length_275.get(),D(2.0)));if c.truth(left){B(c.eq(D((c.int(v_mods_276.get())&c.int(D(240.0)))as f64),D(0.0)))}else{left}});
if c.truth({let left={let left=B(!c.truth({let left=v_shortForm_278.get();if !c.truth(left){v_longForm_279.get()}else{left}}));if !c.truth(left){B(c.eq(v_usage_277.get(),D(0.0)))}else{left}};if !c.truth(left){B(!c.truth(c.method(c.method(v_action_274.get(),S("subarray"),&[D(4.0)])?,S("every"),&[c.func(v_callback_281,false,Some(this),&[])])?))}else{left}}){return Ok(Null);}
return Ok(c.call(c.load("m_razer_codec",super::m_razer_codec::init,"razerKeyLabel")?,U,&[c.obj(&[(S("mods"),v_mods_276.get()),
(S("usage"),v_usage_277.get())])])?);
}}
{'v_loop_283: for elem in c.items(c.load("m_razer_codec",super::m_razer_codec::init,"NAGA_ACTIONS")?)?{c.step()?;let v_label_284=Cell::new(U);
let v_bytes_285=c.slot(U);let v_v_286=elem;store(&v_label_284,c.get(v_v_286,D(0.0))?);c.assign(v_bytes_285,c.get(v_v_286,D(1.0))?);'v_loop_283_next: {{

if c.truth(c.method(v_action_274.get(),S("every"),&[c.func(v_callback_287,false,Some(this),&[v_bytes_285])])?){return Ok(v_label_284.get());}
}}}}
return Ok(Null);
}
Ok(U)
}
// assertNagaControl @ 1325
fn v_assertNagaControl_290(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_control_291=Cell::new(U);
let v_layer_292=Cell::new(U);
store(&v_control_291,arg(args,0));
store(&v_layer_292,arg(args,1));
{

if c.truth(B(!c.truth(c.method(c.load("m_razer_codec",super::m_razer_codec::init,"NAGA_V2_HYPERSPEED_BUTTON_CONTROLS")?,S("includes"),&[v_control_291.get()])?))){{

return Err(c.new_(c.load("m_razer_codec",super::m_razer_codec::init,"RazerProtocolError")?,&[c.concat(&[S("The Naga V2 HyperSpeed has no "),{let left=c.get(c.load("m_razer_codec",super::m_razer_codec::init,"RAZER_BUTTON_CONTROL_LABEL")?,v_control_291.get())?;if left.nil(){c.call(c.global("String"),U,&[v_control_291.get()])?}else{left}},S(".")])])?);
}}
if c.truth({let left=B(!c.eq(v_layer_292.get(),c.load("m_razer_codec",super::m_razer_codec::init,"RAZER_STANDARD_LAYER")?));if c.truth(left){B(!c.eq(v_layer_292.get(),c.load("m_razer_codec",super::m_razer_codec::init,"RAZER_HYPERSHIFT_LAYER")?))}else{left}}){{

return Err(c.new_(c.load("m_razer_codec",super::m_razer_codec::init,"RazerProtocolError")?,&[c.concat(&[S("Layer "),v_layer_292.get(),S(" is neither Standard nor Hypershift.")])])?);
}}
}
Ok(U)
}
// razerSetNagaButtonCommand @ 1339
fn v_razerSetNagaButtonCommand_293(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_control_294=Cell::new(U);
let v_mapping_295=Cell::new(U);
let v_layer_296=Cell::new(U);
store(&v_control_294,arg(args,0));
store(&v_mapping_295,arg(args,1));
let v_v_297=arg(args,2);store(&v_layer_296,if v_v_297.undef(){c.load("m_razer_codec",super::m_razer_codec::init,"RAZER_STANDARD_LAYER")?}else{v_v_297});
{
let v_action_298=Cell::new(U);
let v_args_299=Cell::new(U);
let _=c.call(c.load("m_razer_codec",super::m_razer_codec::init,"assertNagaControl")?,U,&[v_control_294.get(),v_layer_296.get()])?;
if c.truth({let left=B(c.eq(v_control_294.get(),c.load("m_razer_codec",super::m_razer_codec::init,"RAZER_LOCKED_BUTTON_CONTROL")?));if c.truth(left){{let left=B(!c.eq(v_mapping_295.get(),S("Left Click")));if !c.truth(left){B(!c.eq(v_layer_296.get(),c.load("m_razer_codec",super::m_razer_codec::init,"RAZER_STANDARD_LAYER")?))}else{left}}}else{left}}){{

return Err(c.new_(c.load("m_razer_codec",super::m_razer_codec::init,"RazerProtocolError")?,&[S("Left Click is fixed and cannot be reassigned or disabled.")])?);
}}
store(&v_action_298,c.method(c.load("m_razer_codec",super::m_razer_codec::init,"NAGA_ACTION_BYTES")?,S("get"),&[v_mapping_295.get()])?);
if c.truth(B(!c.truth(v_action_298.get()))){return Err(c.new_(c.load("m_razer_codec",super::m_razer_codec::init,"RazerProtocolError")?,&[c.concat(&[S("\""),v_mapping_295.get(),S("\" is not a button mapping this driver can send.")])])?);}
store(&v_args_299,c.list(&{let mut v_v_300=Vec::new();v_v_300.push(D(1.0));v_v_300.push(c.call(c.load("m_razer_codec",super::m_razer_codec::init,"razerButtonControlIndex")?,U,&[v_control_294.get()])?);v_v_300.push(v_layer_296.get());v_v_300.extend(c.items(v_action_298.get())?);v_v_300}));
{'v_loop_301: while c.truth(B(c.cmp(c.get(v_args_299.get(),S("length"))?,c.load("m_razer_codec",super::m_razer_codec::init,"BUTTON_RECORD_LENGTH")?)<0.0)){c.step()?;'v_loop_301_next: {let _=c.method(v_args_299.get(),S("push"),&[D(0.0)])?;}}}
return Ok({let v_obj_302=c.obj(&[]);c.copy(v_obj_302,c.get(c.load("m_razer_codec",super::m_razer_codec::init,"RAZER_WRITE")?,S("buttonMapping"))?)?;
c.set(v_obj_302,S("args"),v_args_299.get())?;v_obj_302});
}
Ok(U)
}
// razerSetNagaKeyboardCommand @ 1353
fn v_razerSetNagaKeyboardCommand_303(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_control_304=Cell::new(U);
let v_key_305=Cell::new(U);
let v_layer_306=Cell::new(U);
store(&v_control_304,arg(args,0));
store(&v_key_305,arg(args,1));
let v_v_307=arg(args,2);store(&v_layer_306,if v_v_307.undef(){c.load("m_razer_codec",super::m_razer_codec::init,"RAZER_STANDARD_LAYER")?}else{v_v_307});
{

let _=c.call(c.load("m_razer_codec",super::m_razer_codec::init,"assertNagaControl")?,U,&[v_control_304.get(),v_layer_306.get()])?;
return Ok(c.call(c.load("m_razer_codec",super::m_razer_codec::init,"razerSetKeyboardMappingCommand")?,U,&[v_control_304.get(),v_key_305.get(),v_layer_306.get()])?);
}
Ok(U)
}
// razerReadToggleControlCommand @ 1369
fn v_razerReadToggleControlCommand_308(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_control_309=Cell::new(U);
store(&v_control_309,arg(args,0));
{

return Ok({let v_obj_310=c.obj(&[]);c.copy(v_obj_310,c.get(c.load("m_razer_codec",super::m_razer_codec::init,"RAZER_READ")?,S("buttonMapping"))?)?;
c.set(v_obj_310,S("args"),c.list(&[D(1.0),c.get(c.get(c.load("m_razer_codec",super::m_razer_codec::init,"RAZER_TOGGLE_CONTROL_INFO")?,v_control_309.get())?,S("index"))?,D(0.0)]))?;v_obj_310});
}
Ok(U)
}
// razerDecodeToggleControl @ 1378
fn v_razerDecodeToggleControl_311(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_control_312=Cell::new(U);
let v_args_313=Cell::new(U);
store(&v_control_312,arg(args,0));
store(&v_args_313,arg(args,1));
{
let v_type_314=Cell::new(U);
let v_len_315=Cell::new(U);
let v_value_316=Cell::new(U);
let v_info_317=Cell::new(U);
let v_enabledType_318=Cell::new(U);
let v_enabledLen_319=Cell::new(U);
let v_enabledValue_320=Cell::new(U);
store(&v_type_314,c.get(v_args_313.get(),D(3.0))?);
store(&v_len_315,c.get(v_args_313.get(),D(4.0))?);
store(&v_value_316,c.get(v_args_313.get(),D(5.0))?);
if c.truth({let left={let left=B(c.eq(v_type_314.get(),D(0.0)));if c.truth(left){B(c.eq(v_len_315.get(),D(0.0)))}else{left}};if c.truth(left){B(c.eq(v_value_316.get(),D(0.0)))}else{left}}){return Ok(S("Disabled"));}
store(&v_info_317,c.get(c.load("m_razer_codec",super::m_razer_codec::init,"RAZER_TOGGLE_CONTROL_INFO")?,v_control_312.get())?);
let v_v_321=c.get(v_info_317.get(),S("enabledArgs"))?;store(&v_enabledType_318,c.get(v_v_321,D(0.0))?);store(&v_enabledLen_319,c.get(v_v_321,D(1.0))?);store(&v_enabledValue_320,c.get(v_v_321,D(2.0))?);
if c.truth({let left={let left=B(c.eq(v_type_314.get(),v_enabledType_318.get()));if c.truth(left){B(c.eq(v_len_315.get(),v_enabledLen_319.get()))}else{left}};if c.truth(left){B(c.eq(v_value_316.get(),v_enabledValue_320.get()))}else{left}}){return Ok(c.get(v_info_317.get(),S("enabledLabel"))?);}
return Ok(Null);
}
Ok(U)
}
// razerSetToggleControlCommand @ 1390
fn v_razerSetToggleControlCommand_322(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_control_323=Cell::new(U);
let v_label_324=Cell::new(U);
store(&v_control_323,arg(args,0));
store(&v_label_324,arg(args,1));
{
let v_info_325=Cell::new(U);
let v_type_326=Cell::new(U);
let v_len_327=Cell::new(U);
let v_value_328=Cell::new(U);
store(&v_info_325,c.get(c.load("m_razer_codec",super::m_razer_codec::init,"RAZER_TOGGLE_CONTROL_INFO")?,v_control_323.get())?);
store(&v_type_326,U);
store(&v_len_327,U);
store(&v_value_328,U);
if c.truth(B(c.eq(v_label_324.get(),S("Disabled")))){{

let _={let val=c.list(&[D(0.0),D(0.0),D(0.0)]);let v_v_329=val;store(&v_type_326,c.get(v_v_329,D(0.0))?);store(&v_len_327,c.get(v_v_329,D(1.0))?);store(&v_value_328,c.get(v_v_329,D(2.0))?);val};
}}else{if c.truth(B(c.eq(v_label_324.get(),c.get(v_info_325.get(),S("enabledLabel"))?))){{

let _={let val=c.get(v_info_325.get(),S("enabledArgs"))?;let v_v_330=val;store(&v_type_326,c.get(v_v_330,D(0.0))?);store(&v_len_327,c.get(v_v_330,D(1.0))?);store(&v_value_328,c.get(v_v_330,D(2.0))?);val};
}}else{{

return Err(c.new_(c.load("m_razer_codec",super::m_razer_codec::init,"RazerProtocolError")?,&[c.concat(&[S(""),c.get(v_info_325.get(),S("label"))?,S(" only supports \""),c.get(v_info_325.get(),S("enabledLabel"))?,S("\" or \"Disabled\".")])])?);
}}}
return Ok({let v_obj_331=c.obj(&[]);c.copy(v_obj_331,c.get(c.load("m_razer_codec",super::m_razer_codec::init,"RAZER_WRITE")?,S("buttonMapping"))?)?;
c.set(v_obj_331,S("args"),c.list(&[D(1.0),c.get(v_info_325.get(),S("index"))?,D(0.0),v_type_326.get(),v_len_327.get(),v_value_328.get(),D(0.0),D(0.0),D(0.0),D(0.0)]))?;v_obj_331});
}
Ok(U)
}
// razerReadAngleTuningCommand @ 1415
fn v_razerReadAngleTuningCommand_332(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_storage_333=Cell::new(U);
let v_v_334=arg(args,0);store(&v_storage_333,if v_v_334.undef(){c.load("m_razer_codec",super::m_razer_codec::init,"RAZER_STORAGE")?}else{v_v_334});
{

return Ok(c.obj(&[(S("commandClass"),D(11.0)),
(S("commandId"),D(148.0)),
(S("dataSize"),D(3.0)),
(S("args"),c.list(&[v_storage_333.get(),D(0.0),D(0.0)]))]));
}
Ok(U)
}
// razerSetAngleTuningCommand @ 1428
fn v_razerSetAngleTuningCommand_335(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_degrees_336=Cell::new(U);
let v_storage_337=Cell::new(U);
store(&v_degrees_336,arg(args,0));
let v_v_338=arg(args,1);store(&v_storage_337,if v_v_338.undef(){c.load("m_razer_codec",super::m_razer_codec::init,"RAZER_STORAGE")?}else{v_v_338});
{
let v_enabled_339=Cell::new(U);
let v_signedByte_340=Cell::new(U);
if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_degrees_336.get()])?));if !c.truth(left){B(c.cmp(v_degrees_336.get(),c.load("m_razer_codec",super::m_razer_codec::init,"RAZER_ANGLE_TUNING_MIN")?)<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_degrees_336.get(),c.load("m_razer_codec",super::m_razer_codec::init,"RAZER_ANGLE_TUNING_MAX")?)>0.0)}else{left}}){{

return Err(c.new_(c.load("m_razer_codec",super::m_razer_codec::init,"RazerProtocolError")?,&[c.concat(&[S("Sensor rotation must be a whole angle from "),c.load("m_razer_codec",super::m_razer_codec::init,"RAZER_ANGLE_TUNING_MIN")?,S("° to +"),c.load("m_razer_codec",super::m_razer_codec::init,"RAZER_ANGLE_TUNING_MAX")?,S("°.")])])?);
}}
store(&v_enabled_339,{if c.truth(B(c.eq(v_degrees_336.get(),D(0.0)))){D(0.0)}else{D(1.0)}});
store(&v_signedByte_340,D((c.int(v_degrees_336.get())&c.int(D(255.0)))as f64));
return Ok(c.obj(&[(S("commandClass"),D(11.0)),
(S("commandId"),D(20.0)),
(S("dataSize"),D(3.0)),
(S("args"),c.list(&[v_storage_337.get(),v_enabled_339.get(),v_signedByte_340.get()]))]));
}
Ok(U)
}
// decodeAngleTuning @ 1441
fn v_decodeAngleTuning_341(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_args_342=Cell::new(U);
store(&v_args_342,arg(args,0));
{
let v_raw_343=Cell::new(U);
if c.truth(B(c.eq({let left=c.get(v_args_342.get(),D(1.0))?;if left.nil(){D(0.0)}else{left}},D(0.0)))){return Ok(D(0.0));}
store(&v_raw_343,D((c.int({let left=c.get(v_args_342.get(),D(2.0))?;if left.nil(){D(0.0)}else{left}})&c.int(D(255.0)))as f64));
return Ok({if c.truth(B(c.cmp(v_raw_343.get(),D(127.0))>0.0)){D(c.num(v_raw_343.get())-c.num(D(256.0)))}else{v_raw_343.get()}});
}
Ok(U)
}
// razerReadDynamicSensitivityStateCommand @ 1496
fn v_razerReadDynamicSensitivityStateCommand_344(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_storage_345=Cell::new(U);
let v_v_346=arg(args,0);store(&v_storage_345,if v_v_346.undef(){c.load("m_razer_codec",super::m_razer_codec::init,"RAZER_STORAGE")?}else{v_v_346});
{

return Ok(c.obj(&[(S("commandClass"),D(11.0)),
(S("commandId"),D(144.0)),
(S("dataSize"),D(2.0)),
(S("args"),c.list(&[v_storage_345.get()]))]));
}
Ok(U)
}
// razerSetDynamicSensitivityStateCommand @ 1499
fn v_razerSetDynamicSensitivityStateCommand_347(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_enabled_348=Cell::new(U);
let v_storage_349=Cell::new(U);
store(&v_enabled_348,arg(args,0));
let v_v_350=arg(args,1);store(&v_storage_349,if v_v_350.undef(){c.load("m_razer_codec",super::m_razer_codec::init,"RAZER_STORAGE")?}else{v_v_350});
{

return Ok(c.obj(&[(S("commandClass"),D(11.0)),
(S("commandId"),D(16.0)),
(S("dataSize"),D(2.0)),
(S("args"),c.list(&[v_storage_349.get(),{if c.truth(v_enabled_348.get()){D(1.0)}else{D(0.0)}}]))]));
}
Ok(U)
}
// decodeDynamicSensitivityState @ 1502
fn v_decodeDynamicSensitivityState_351(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_args_352=Cell::new(U);
store(&v_args_352,arg(args,0));
{

return Ok(B(c.eq({let left=c.get(v_args_352.get(),D(1.0))?;if left.nil(){D(0.0)}else{left}},D(1.0))));
}
Ok(U)
}
// razerReadDynamicSensitivityModeCommand @ 1505
fn v_razerReadDynamicSensitivityModeCommand_353(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_storage_354=Cell::new(U);
let v_v_355=arg(args,0);store(&v_storage_354,if v_v_355.undef(){c.load("m_razer_codec",super::m_razer_codec::init,"RAZER_STORAGE")?}else{v_v_355});
{

return Ok(c.obj(&[(S("commandClass"),D(11.0)),
(S("commandId"),D(145.0)),
(S("dataSize"),D(2.0)),
(S("args"),c.list(&[v_storage_354.get()]))]));
}
Ok(U)
}
// razerSetDynamicSensitivityModeCommand @ 1508
fn v_razerSetDynamicSensitivityModeCommand_356(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_mode_357=Cell::new(U);
let v_storage_358=Cell::new(U);
store(&v_mode_357,arg(args,0));
let v_v_359=arg(args,1);store(&v_storage_358,if v_v_359.undef(){c.load("m_razer_codec",super::m_razer_codec::init,"RAZER_STORAGE")?}else{v_v_359});
{

return Ok(c.obj(&[(S("commandClass"),D(11.0)),
(S("commandId"),D(17.0)),
(S("dataSize"),D(2.0)),
(S("args"),c.list(&[v_storage_358.get(),c.get(c.load("m_razer_codec",super::m_razer_codec::init,"RAZER_DYNAMIC_SENSITIVITY_MODE_TO_BYTE")?,v_mode_357.get())?]))]));
}
Ok(U)
}
// decodeDynamicSensitivityMode @ 1516
fn v_decodeDynamicSensitivityMode_360(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_args_361=Cell::new(U);
store(&v_args_361,arg(args,0));
{

return Ok({let left=c.get(c.load("m_razer_codec",super::m_razer_codec::init,"RAZER_DYNAMIC_SENSITIVITY_BYTE_TO_MODE")?,{let left=c.get(v_args_361.get(),D(1.0))?;if left.nil(){D(-c.num(D(1.0)))}else{left}})?;if left.nil(){Null}else{left}});
}
Ok(U)
}
// razerReadDynamicSensitivityCurveChunkCommand @ 1519
fn v_razerReadDynamicSensitivityCurveChunkCommand_362(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_offset_363=Cell::new(U);
let v_count_364=Cell::new(U);
let v_storage_365=Cell::new(U);
let v_mode_366=Cell::new(U);
store(&v_offset_363,arg(args,0));
store(&v_count_364,arg(args,1));
let v_v_367=arg(args,2);store(&v_storage_365,if v_v_367.undef(){c.load("m_razer_codec",super::m_razer_codec::init,"RAZER_STORAGE")?}else{v_v_367});
let v_v_368=arg(args,3);store(&v_mode_366,if v_v_368.undef(){S("custom")}else{v_v_368});
{
let v_clampedCount_369=Cell::new(U);
store(&v_clampedCount_369,c.method(c.global("Math"),S("max"),&[D(1.0),c.method(c.global("Math"),S("min"),&[c.load("m_razer_codec",super::m_razer_codec::init,"RAZER_DYNAMIC_SENSITIVITY_CHUNK")?,c.method(c.global("Math"),S("floor"),&[v_count_364.get()])?])?])?);
return Ok(c.obj(&[(S("commandClass"),D(11.0)),
(S("commandId"),D(147.0)),
(S("dataSize"),D(37.0)),
(S("args"),c.list(&[v_storage_365.get(),c.get(c.load("m_razer_codec",super::m_razer_codec::init,"RAZER_DYNAMIC_SENSITIVITY_MODE_TO_BYTE")?,v_mode_366.get())?,c.load("m_razer_codec",super::m_razer_codec::init,"RAZER_DYNAMIC_SENSITIVITY_POINTS")?,v_offset_363.get(),v_clampedCount_369.get()]))]));
}
Ok(U)
}
// razerSetDynamicSensitivityCurveChunkCommand @ 1528
fn v_razerSetDynamicSensitivityCurveChunkCommand_370(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_offset_371=Cell::new(U);
let v_values_372=Cell::new(U);
let v_storage_373=Cell::new(U);
let v_mode_374=Cell::new(U);
store(&v_offset_371,arg(args,0));
store(&v_values_372,arg(args,1));
let v_v_375=arg(args,2);store(&v_storage_373,if v_v_375.undef(){c.load("m_razer_codec",super::m_razer_codec::init,"RAZER_STORAGE")?}else{v_v_375});
let v_v_376=arg(args,3);store(&v_mode_374,if v_v_376.undef(){S("custom")}else{v_v_376});
{
let v_count_377=Cell::new(U);
let v_args_378=Cell::new(U);
let v_floatBytes_379=Cell::new(U);
let v_view_380=Cell::new(U);
store(&v_count_377,c.method(c.global("Math"),S("min"),&[c.get(v_values_372.get(),S("length"))?,c.load("m_razer_codec",super::m_razer_codec::init,"RAZER_DYNAMIC_SENSITIVITY_CHUNK")?])?);
if c.truth(B(c.eq(v_count_377.get(),D(0.0)))){{

return Err(c.new_(c.load("m_razer_codec",super::m_razer_codec::init,"RazerProtocolError")?,&[S("Dynamic sensitivity curve chunk must contain at least one value.")])?);
}}
store(&v_args_378,c.list(&[v_storage_373.get(),c.get(c.load("m_razer_codec",super::m_razer_codec::init,"RAZER_DYNAMIC_SENSITIVITY_MODE_TO_BYTE")?,v_mode_374.get())?,c.load("m_razer_codec",super::m_razer_codec::init,"RAZER_DYNAMIC_SENSITIVITY_POINTS")?,v_offset_371.get(),v_count_377.get()]));
store(&v_floatBytes_379,c.new_(c.global("Uint8Array"),&[D(4.0)])?);
store(&v_view_380,c.new_(c.global("DataView"),&[c.get(v_floatBytes_379.get(),S("buffer"))?])?);
{let v_i_382=Cell::new(U);store(&v_i_382,D(0.0));'v_loop_381: while c.truth(B(c.cmp(v_i_382.get(),v_count_377.get())<0.0)){c.step()?;'v_loop_381_next: {{

let _=c.method(v_view_380.get(),S("setFloat32"),&[D(0.0),c.get(v_values_372.get(),v_i_382.get())?,B(true)])?;
let _=c.method(v_args_378.get(),S("push"),&[c.get(v_floatBytes_379.get(),D(0.0))?,c.get(v_floatBytes_379.get(),D(1.0))?,c.get(v_floatBytes_379.get(),D(2.0))?,c.get(v_floatBytes_379.get(),D(3.0))?])?;
}}let _={let old=v_i_382.get();let new=c.add(old,D(1.0));store(&v_i_382,new);new};}}
return Ok(c.obj(&[(S("commandClass"),D(11.0)),
(S("commandId"),D(19.0)),
(S("dataSize"),D(37.0)),
(S("args"),v_args_378.get())]));
}
Ok(U)
}
// decodeDynamicSensitivityCurveChunk @ 1553
fn v_decodeDynamicSensitivityCurveChunk_383(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_args_384=Cell::new(U);
store(&v_args_384,arg(args,0));
{
let v_count_385=Cell::new(U);
let v_bytes_386=Cell::new(U);
let v_view_387=Cell::new(U);
let v_out_388=Cell::new(U);
store(&v_count_385,c.method(c.global("Math"),S("min"),&[{let left=c.get(v_args_384.get(),D(4.0))?;if left.nil(){D(0.0)}else{left}},c.load("m_razer_codec",super::m_razer_codec::init,"RAZER_DYNAMIC_SENSITIVITY_CHUNK")?])?);
store(&v_bytes_386,c.new_(c.global("Uint8Array"),&[D(c.num(v_count_385.get())*c.num(D(4.0)))])?);
{let v_i_390=Cell::new(U);store(&v_i_390,D(0.0));'v_loop_389: while c.truth(B(c.cmp(v_i_390.get(),c.get(v_bytes_386.get(),S("length"))?)<0.0)){c.step()?;'v_loop_389_next: {{

let _={let obj=v_bytes_386.get();let key=v_i_390.get();c.set(obj,key,{let left=c.get(v_args_384.get(),c.add(D(5.0),v_i_390.get()))?;if left.nil(){D(0.0)}else{left}})?};
}}let _={let old=v_i_390.get();let new=c.add(old,D(1.0));store(&v_i_390,new);new};}}
store(&v_view_387,c.new_(c.global("DataView"),&[c.get(v_bytes_386.get(),S("buffer"))?])?);
store(&v_out_388,c.list(&[]));
{let v_i_392=Cell::new(U);store(&v_i_392,D(0.0));'v_loop_391: while c.truth(B(c.cmp(v_i_392.get(),v_count_385.get())<0.0)){c.step()?;'v_loop_391_next: {{

let _=c.method(v_out_388.get(),S("push"),&[c.method(v_view_387.get(),S("getFloat32"),&[D(c.num(v_i_392.get())*c.num(D(4.0))),B(true)])?])?;
}}let _={let old=v_i_392.get();let new=c.add(old,D(1.0));store(&v_i_392,new);new};}}
return Ok(v_out_388.get());
}
Ok(U)
}
// validateRazerDynamicSensitivityPoints @ 1566
fn v_validateRazerDynamicSensitivityPoints_393(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_points_394=Cell::new(U);
store(&v_points_394,arg(args,0));
{

if c.truth(B(c.cmp(c.get(v_points_394.get(),S("length"))?,D(2.0))<0.0)){{

return Err(c.new_(c.load("m_razer_codec",super::m_razer_codec::init,"RazerProtocolError")?,&[S("Dynamic sensitivity curve needs at least 2 control points.")])?);
}}
if c.truth(B(c.cmp(c.get(v_points_394.get(),S("length"))?,c.load("m_razer_codec",super::m_razer_codec::init,"RAZER_DYNAMIC_SENSITIVITY_MAX_CONTROL_POINTS")?)>0.0)){{

return Err(c.new_(c.load("m_razer_codec",super::m_razer_codec::init,"RazerProtocolError")?,&[c.concat(&[S("Dynamic sensitivity curve supports at most "),c.load("m_razer_codec",super::m_razer_codec::init,"RAZER_DYNAMIC_SENSITIVITY_MAX_CONTROL_POINTS")?,S(" control points.")])])?);
}}
if c.truth(B(!c.eq(c.get(c.get(v_points_394.get(),D(0.0))?,S("speed"))?,D(0.0)))){{

return Err(c.new_(c.load("m_razer_codec",super::m_razer_codec::init,"RazerProtocolError")?,&[S("The first control point must start at speed 0.")])?);
}}
{let v_i_396=Cell::new(U);store(&v_i_396,D(1.0));'v_loop_395: while c.truth(B(c.cmp(v_i_396.get(),c.get(v_points_394.get(),S("length"))?)<0.0)){c.step()?;'v_loop_395_next: {{

if c.truth(B(c.cmp(c.get(c.get(v_points_394.get(),v_i_396.get())?,S("speed"))?,c.get(c.get(v_points_394.get(),D(c.num(v_i_396.get())-c.num(D(1.0))))?,S("speed"))?)<=0.0)){{

return Err(c.new_(c.load("m_razer_codec",super::m_razer_codec::init,"RazerProtocolError")?,&[S("Control point speeds must strictly increase.")])?);
}}
}}let _={let old=v_i_396.get();let new=c.add(old,D(1.0));store(&v_i_396,new);new};}}
{'v_loop_397: for elem in c.items(v_points_394.get())?{c.step()?;let v_point_398=Cell::new(U);store(&v_point_398,elem);'v_loop_397_next: {{

if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[c.get(v_point_398.get(),S("speed"))?])?));if !c.truth(left){B(c.cmp(c.get(v_point_398.get(),S("speed"))?,D(0.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(c.get(v_point_398.get(),S("speed"))?,c.load("m_razer_codec",super::m_razer_codec::init,"RAZER_DYNAMIC_SENSITIVITY_MAX_SPEED")?)>0.0)}else{left}}){{

return Err(c.new_(c.load("m_razer_codec",super::m_razer_codec::init,"RazerProtocolError")?,&[c.concat(&[S("Control point speed must be a whole number from 0 to "),c.load("m_razer_codec",super::m_razer_codec::init,"RAZER_DYNAMIC_SENSITIVITY_MAX_SPEED")?,S(".")])])?);
}}
if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isFinite"),&[c.get(v_point_398.get(),S("gain"))?])?));if !c.truth(left){B(c.cmp(c.get(v_point_398.get(),S("gain"))?,c.load("m_razer_codec",super::m_razer_codec::init,"RAZER_DYNAMIC_SENSITIVITY_MIN_GAIN")?)<0.0)}else{left}};if !c.truth(left){B(c.cmp(c.get(v_point_398.get(),S("gain"))?,c.load("m_razer_codec",super::m_razer_codec::init,"RAZER_DYNAMIC_SENSITIVITY_MAX_GAIN")?)>0.0)}else{left}}){{

return Err(c.new_(c.load("m_razer_codec",super::m_razer_codec::init,"RazerProtocolError")?,&[c.concat(&[S("Multiplier must be between "),c.load("m_razer_codec",super::m_razer_codec::init,"RAZER_DYNAMIC_SENSITIVITY_MIN_GAIN")?,S(" and "),c.load("m_razer_codec",super::m_razer_codec::init,"RAZER_DYNAMIC_SENSITIVITY_MAX_GAIN")?,S(".")])])?);
}}
}}}}
}
Ok(U)
}
// fritschCarlsonEndSlope @ 1592
fn v_fritschCarlsonEndSlope_399(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_h0_400=Cell::new(U);
let v_h1_401=Cell::new(U);
let v_d0_402=Cell::new(U);
let v_d1_403=Cell::new(U);
store(&v_h0_400,arg(args,0));
store(&v_h1_401,arg(args,1));
store(&v_d0_402,arg(args,2));
store(&v_d1_403,arg(args,3));
{
let v_s_404=Cell::new(U);
store(&v_s_404,D(c.num(D(c.num(D(c.num(c.add(D(c.num(D(2.0))*c.num(v_h0_400.get())),v_h1_401.get()))*c.num(v_d0_402.get())))-c.num(D(c.num(v_h0_400.get())*c.num(v_d1_403.get())))))/c.num(c.add(v_h0_400.get(),v_h1_401.get()))));
if c.truth(B(!c.eq(c.method(c.global("Math"),S("sign"),&[v_s_404.get()])?,c.method(c.global("Math"),S("sign"),&[v_d0_402.get()])?))){return Ok(D(0.0));}
if c.truth({let left=B(!c.eq(c.method(c.global("Math"),S("sign"),&[v_d0_402.get()])?,c.method(c.global("Math"),S("sign"),&[v_d1_403.get()])?));if c.truth(left){B(c.cmp(c.method(c.global("Math"),S("abs"),&[v_s_404.get()])?,D(c.num(D(3.0))*c.num(c.method(c.global("Math"),S("abs"),&[v_d0_402.get()])?)))>0.0)}else{left}}){return Ok(D(c.num(D(3.0))*c.num(v_d0_402.get())));}
return Ok(v_s_404.get());
}
Ok(U)
}
// callback @ 1607
fn v_callback_419(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_p_420=Cell::new(U);
store(&v_p_420,arg(args,0));
Ok(c.get(v_p_420.get(),S("speed"))?)
}
// callback @ 1608
fn v_callback_421(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_p_422=Cell::new(U);
store(&v_p_422,arg(args,0));
Ok(c.get(v_p_422.get(),S("gain"))?)
}
// callback @ 1650
fn v_callback_436(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_c0_412=caps[0];
let v_xs_407=caps[1];
let v_c1_413=caps[2];
let v_c2_414=caps[3];
let v_c3_415=caps[4];
let v_x_437=Cell::new(U);
store(&v_x_437,arg(args,0));
{
let v_seg_438=Cell::new(U);
let v_dx_439=Cell::new(U);
store(&v_seg_438,D(0.0));
{'v_loop_440: while c.truth({let left=B(c.cmp(c.add(v_seg_438.get(),D(1.0)),c.get(c.val(v_c0_412),S("length"))?)<0.0);if c.truth(left){B(c.cmp(v_x_437.get(),c.get(c.val(v_xs_407),c.add(v_seg_438.get(),D(1.0)))?)>=0.0)}else{left}}){c.step()?;'v_loop_440_next: {let _={let old=v_seg_438.get();let new=c.add(old,D(1.0));store(&v_seg_438,new);new};}}}
store(&v_dx_439,D(c.num(v_x_437.get())-c.num(c.get(c.val(v_xs_407),v_seg_438.get())?)));
return Ok(c.add(c.get(c.val(v_c0_412),v_seg_438.get())?,D(c.num(v_dx_439.get())*c.num(c.add(c.get(c.val(v_c1_413),v_seg_438.get())?,D(c.num(v_dx_439.get())*c.num(c.add(c.get(c.val(v_c2_414),v_seg_438.get())?,D(c.num(v_dx_439.get())*c.num(c.get(c.val(v_c3_415),v_seg_438.get())?))))))))));
}
Ok(U)
}
// razerSampleDynamicSensitivityCurve @ 1605
fn v_razerSampleDynamicSensitivityCurve_405(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_points_406=Cell::new(U);
store(&v_points_406,arg(args,0));
{
let v_xs_407=c.slot(U);
let v_ys_408=Cell::new(U);
let v_n_409=Cell::new(U);
let v_d_410=Cell::new(U);
let v_t_411=Cell::new(U);
let v_c0_412=c.slot(U);
let v_c1_413=c.slot(U);
let v_c2_414=c.slot(U);
let v_c3_415=c.slot(U);
let v_interpolate_416=Cell::new(U);
let v_lastX_417=Cell::new(U);
let v_out_418=Cell::new(U);
let _=c.call(c.load("m_razer_codec",super::m_razer_codec::init,"validateRazerDynamicSensitivityPoints")?,U,&[v_points_406.get()])?;
c.assign(v_xs_407,c.method(v_points_406.get(),S("map"),&[c.func(v_callback_419,false,Some(this),&[])])?);
store(&v_ys_408,c.method(v_points_406.get(),S("map"),&[c.func(v_callback_421,false,Some(this),&[])])?);
store(&v_n_409,c.get(c.val(v_xs_407),S("length"))?);
store(&v_d_410,c.list(&[]));
{let v_i_424=Cell::new(U);store(&v_i_424,D(0.0));'v_loop_423: while c.truth(B(c.cmp(v_i_424.get(),D(c.num(v_n_409.get())-c.num(D(1.0))))<0.0)){c.step()?;'v_loop_423_next: {{

let _=c.method(v_d_410.get(),S("push"),&[D(c.num(D(c.num(c.get(v_ys_408.get(),c.add(v_i_424.get(),D(1.0)))?)-c.num(c.get(v_ys_408.get(),v_i_424.get())?)))/c.num(D(c.num(c.get(c.val(v_xs_407),c.add(v_i_424.get(),D(1.0)))?)-c.num(c.get(c.val(v_xs_407),v_i_424.get())?))))])?;
}}let _={let old=v_i_424.get();let new=c.add(old,D(1.0));store(&v_i_424,new);new};}}
store(&v_t_411,c.method(c.new_(c.global("Array"),&[v_n_409.get()])?,S("fill"),&[D(0.0)])?);
if c.truth(B(c.eq(v_n_409.get(),D(2.0)))){{

let _={let obj=v_t_411.get();let key=D(0.0);c.set(obj,key,c.get(v_d_410.get(),D(0.0))?)?};
let _={let obj=v_t_411.get();let key=D(1.0);c.set(obj,key,c.get(v_d_410.get(),D(0.0))?)?};
}}else{{
let v_hPrev_425=Cell::new(U);
let v_prevZero_426=Cell::new(U);
store(&v_hPrev_425,D(c.num(c.get(c.val(v_xs_407),D(1.0))?)-c.num(c.get(c.val(v_xs_407),D(0.0))?)));
store(&v_prevZero_426,B(c.cmp(c.method(c.global("Math"),S("abs"),&[c.get(v_d_410.get(),D(0.0))?])?,c.get(c.global("Number"),S("EPSILON"))?)<0.0));
{let v_i_428=Cell::new(U);store(&v_i_428,D(1.0));'v_loop_427: while c.truth(B(c.cmp(v_i_428.get(),D(c.num(v_n_409.get())-c.num(D(1.0))))<0.0)){c.step()?;'v_loop_427_next: {{
let v_hNext_429=Cell::new(U);
let v_zero_430=Cell::new(U);
store(&v_hNext_429,D(c.num(c.get(c.val(v_xs_407),c.add(v_i_428.get(),D(1.0)))?)-c.num(c.get(c.val(v_xs_407),v_i_428.get())?)));
store(&v_zero_430,B(c.cmp(c.method(c.global("Math"),S("abs"),&[c.get(v_d_410.get(),v_i_428.get())?])?,c.get(c.global("Number"),S("EPSILON"))?)<0.0));
if c.truth({let left={let left=v_zero_430.get();if !c.truth(left){v_prevZero_426.get()}else{left}};if !c.truth(left){B(!c.eq(c.method(c.global("Math"),S("sign"),&[c.get(v_d_410.get(),v_i_428.get())?])?,c.method(c.global("Math"),S("sign"),&[c.get(v_d_410.get(),D(c.num(v_i_428.get())-c.num(D(1.0))))?])?))}else{left}}){{

let _={let obj=v_t_411.get();let key=v_i_428.get();c.set(obj,key,D(0.0))?};
}}else{{
let v_w1_431=Cell::new(U);
let v_w2_432=Cell::new(U);
store(&v_w1_431,c.add(D(c.num(D(2.0))*c.num(v_hNext_429.get())),v_hPrev_425.get()));
store(&v_w2_432,c.add(v_hNext_429.get(),D(c.num(D(2.0))*c.num(v_hPrev_425.get()))));
let _={let obj=v_t_411.get();let key=v_i_428.get();c.set(obj,key,D(c.num(c.add(v_w1_431.get(),v_w2_432.get()))/c.num(c.add(D(c.num(v_w1_431.get())/c.num(c.get(v_d_410.get(),D(c.num(v_i_428.get())-c.num(D(1.0))))?)),D(c.num(v_w2_432.get())/c.num(c.get(v_d_410.get(),v_i_428.get())?))))))?};
}}
let _={store(&v_hPrev_425,v_hNext_429.get())};
let _={store(&v_prevZero_426,v_zero_430.get())};
}}let _={let old=v_i_428.get();let new=c.add(old,D(1.0));store(&v_i_428,new);new};}}
let _={let obj=v_t_411.get();let key=D(0.0);c.set(obj,key,c.call(c.load("m_razer_codec",super::m_razer_codec::init,"fritschCarlsonEndSlope")?,U,&[D(c.num(c.get(c.val(v_xs_407),D(1.0))?)-c.num(c.get(c.val(v_xs_407),D(0.0))?)),D(c.num(c.get(c.val(v_xs_407),D(2.0))?)-c.num(c.get(c.val(v_xs_407),D(1.0))?)),c.get(v_d_410.get(),D(0.0))?,c.get(v_d_410.get(),D(1.0))?])?)?};
let _={let obj=v_t_411.get();let key=D(c.num(v_n_409.get())-c.num(D(1.0)));c.set(obj,key,c.call(c.load("m_razer_codec",super::m_razer_codec::init,"fritschCarlsonEndSlope")?,U,&[D(c.num(c.get(c.val(v_xs_407),D(c.num(v_n_409.get())-c.num(D(1.0))))?)-c.num(c.get(c.val(v_xs_407),D(c.num(v_n_409.get())-c.num(D(2.0))))?)),D(c.num(c.get(c.val(v_xs_407),D(c.num(v_n_409.get())-c.num(D(2.0))))?)-c.num(c.get(c.val(v_xs_407),D(c.num(v_n_409.get())-c.num(D(3.0))))?)),c.get(v_d_410.get(),D(c.num(v_n_409.get())-c.num(D(2.0))))?,c.get(v_d_410.get(),D(c.num(v_n_409.get())-c.num(D(3.0))))?])?)?};
}}
c.assign(v_c0_412,c.list(&[]));
c.assign(v_c1_413,c.list(&[]));
c.assign(v_c2_414,c.list(&[]));
c.assign(v_c3_415,c.list(&[]));
{let v_i_434=Cell::new(U);store(&v_i_434,D(0.0));'v_loop_433: while c.truth(B(c.cmp(v_i_434.get(),D(c.num(v_n_409.get())-c.num(D(1.0))))<0.0)){c.step()?;'v_loop_433_next: {{
let v_h_435=Cell::new(U);
store(&v_h_435,D(c.num(c.get(c.val(v_xs_407),c.add(v_i_434.get(),D(1.0)))?)-c.num(c.get(c.val(v_xs_407),v_i_434.get())?)));
let _=c.method(c.val(v_c0_412),S("push"),&[c.get(v_ys_408.get(),v_i_434.get())?])?;
let _=c.method(c.val(v_c1_413),S("push"),&[c.get(v_t_411.get(),v_i_434.get())?])?;
let _=c.method(c.val(v_c2_414),S("push"),&[D(c.num(D(c.num(D(c.num(D(c.num(D(c.num(D(3.0))*c.num(D(c.num(c.get(v_ys_408.get(),c.add(v_i_434.get(),D(1.0)))?)-c.num(c.get(v_ys_408.get(),v_i_434.get())?)))))/c.num(v_h_435.get())))-c.num(D(c.num(D(2.0))*c.num(c.get(v_t_411.get(),v_i_434.get())?)))))-c.num(c.get(v_t_411.get(),c.add(v_i_434.get(),D(1.0)))?)))/c.num(v_h_435.get()))])?;
let _=c.method(c.val(v_c3_415),S("push"),&[D(c.num(c.add(c.add(D(c.num(D(c.num(D(2.0))*c.num(D(c.num(c.get(v_ys_408.get(),v_i_434.get())?)-c.num(c.get(v_ys_408.get(),c.add(v_i_434.get(),D(1.0)))?)))))/c.num(v_h_435.get())),c.get(v_t_411.get(),v_i_434.get())?),c.get(v_t_411.get(),c.add(v_i_434.get(),D(1.0)))?))/c.num(D(c.num(v_h_435.get())*c.num(v_h_435.get()))))])?;
}}let _={let old=v_i_434.get();let new=c.add(old,D(1.0));store(&v_i_434,new);new};}}
store(&v_interpolate_416,c.func(v_callback_436,false,Some(this),&[v_c0_412,v_xs_407,v_c1_413,v_c2_414,v_c3_415]));
store(&v_lastX_417,c.get(c.val(v_xs_407),D(c.num(v_n_409.get())-c.num(D(1.0))))?);
store(&v_out_418,c.new_(c.global("Array"),&[c.load("m_razer_codec",super::m_razer_codec::init,"RAZER_DYNAMIC_SENSITIVITY_POINTS")?])?);
{let v_i_442=Cell::new(U);store(&v_i_442,D(0.0));'v_loop_441: while c.truth(B(c.cmp(v_i_442.get(),c.load("m_razer_codec",super::m_razer_codec::init,"RAZER_DYNAMIC_SENSITIVITY_POINTS")?)<0.0)){c.step()?;'v_loop_441_next: {{
let v_speed_443=Cell::new(U);
let v_raw_444=Cell::new(U);
let v_clamped_445=Cell::new(U);
store(&v_speed_443,c.add(v_i_442.get(),D(1.0)));
store(&v_raw_444,{if c.truth(B(c.cmp(v_speed_443.get(),v_lastX_417.get())>=0.0)){c.get(v_ys_408.get(),D(c.num(v_n_409.get())-c.num(D(1.0))))?}else{c.call(v_interpolate_416.get(),U,&[v_speed_443.get()])?}});
store(&v_clamped_445,c.method(c.global("Math"),S("min"),&[c.load("m_razer_codec",super::m_razer_codec::init,"RAZER_DYNAMIC_SENSITIVITY_MAX_GAIN")?,c.method(c.global("Math"),S("max"),&[c.load("m_razer_codec",super::m_razer_codec::init,"RAZER_DYNAMIC_SENSITIVITY_MIN_GAIN")?,v_raw_444.get()])?])?);
let _={let obj=v_out_418.get();let key=v_i_442.get();c.set(obj,key,c.method(c.global("Math"),S("fround"),&[v_clamped_445.get()])?)?};
}}let _={let old=v_i_442.get();let new=c.add(old,D(1.0));store(&v_i_442,new);new};}}
return Ok(v_out_418.get());
}
Ok(U)
}
// callback @ 1675
fn v_callback_451(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_samples_447=caps[0];
let v_speed_452=Cell::new(U);
store(&v_speed_452,arg(args,0));
{
let v_index_453=Cell::new(U);
store(&v_index_453,{if c.truth(B(c.eq(v_speed_452.get(),D(0.0)))){D(0.0)}else{D(c.num(v_speed_452.get())-c.num(D(1.0)))}});
return Ok(c.get(c.val(v_samples_447),v_index_453.get())?);
}
Ok(U)
}
// callback @ 1679
fn v_callback_454(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_value_455=Cell::new(U);
store(&v_value_455,arg(args,0));
Ok(B(c.eq(v_value_455.get(),D(0.0))))
}
// callback @ 1681
fn v_callback_456(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_point_457=Cell::new(U);
store(&v_point_457,arg(args,0));
Ok({let v_obj_458=c.obj(&[]);c.copy(v_obj_458,v_point_457.get())?;v_obj_458})
}
// callback @ 1683
fn v_callback_459(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_anchorValues_449=caps[0];
let v_speed_460=Cell::new(U);
let v_idx_461=Cell::new(U);
store(&v_speed_460,arg(args,0));
store(&v_idx_461,arg(args,1));
{
let v_raw_462=Cell::new(U);
let v_clamped_463=Cell::new(U);
store(&v_raw_462,c.get(c.val(v_anchorValues_449),v_idx_461.get())?);
if c.truth({let left={let left=B(c.eq(v_raw_462.get(),U));if !c.truth(left){B(!c.truth(c.method(c.global("Number"),S("isFinite"),&[v_raw_462.get()])?))}else{left}};if !c.truth(left){B(c.cmp(v_raw_462.get(),c.load("m_razer_codec",super::m_razer_codec::init,"RAZER_DYNAMIC_SENSITIVITY_MIN_GAIN")?)<0.0)}else{left}}){{

return Err(c.new_(c.load("m_razer_codec",super::m_razer_codec::init,"RazerProtocolError")?,&[c.concat(&[S("The mouse reported an invalid custom curve sample at speed "),v_speed_460.get(),S(".")])])?);
}}
store(&v_clamped_463,c.method(c.global("Math"),S("min"),&[c.load("m_razer_codec",super::m_razer_codec::init,"RAZER_DYNAMIC_SENSITIVITY_MAX_GAIN")?,v_raw_462.get()])?);
return Ok(c.obj(&[(S("speed"),v_speed_460.get()),
(S("gain"),D(c.num(c.method(c.global("Math"),S("round"),&[D(c.num(v_clamped_463.get())*c.num(D(100.0)))])?)/c.num(D(100.0))))]));
}
Ok(U)
}
// razerApproximateControlPointsFromCurve @ 1673
fn v_razerApproximateControlPointsFromCurve_446(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_samples_447=c.slot(U);
c.assign(v_samples_447,arg(args,0));
{
let v_anchorSpeeds_448=Cell::new(U);
let v_anchorValues_449=c.slot(U);
let v_allZero_450=Cell::new(U);
store(&v_anchorSpeeds_448,c.list(&[D(0.0),D(20.0),D(40.0),D(70.0),D(100.0)]));
c.assign(v_anchorValues_449,c.method(v_anchorSpeeds_448.get(),S("map"),&[c.func(v_callback_451,false,Some(this),&[v_samples_447])])?);
store(&v_allZero_450,c.method(c.val(v_anchorValues_449),S("every"),&[c.func(v_callback_454,false,Some(this),&[])])?);
if c.truth(v_allZero_450.get()){{

return Ok(c.method(c.get(c.load("m_razer_codec",super::m_razer_codec::init,"RAZER_DYNAMIC_SENSITIVITY_TEMPLATES")?,S("custom"))?,S("map"),&[c.func(v_callback_456,false,Some(this),&[])])?);
}}
return Ok(c.method(v_anchorSpeeds_448.get(),S("map"),&[c.func(v_callback_459,false,Some(this),&[v_anchorValues_449])])?);
}
Ok(U)
}
// RazerProtocolError_constructor @ 534
fn v_RazerProtocolError_constructor_464(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_message_465=Cell::new(U);
let v_status_466=Cell::new(U);
let v_stale_467=Cell::new(U);
store(&v_message_465,arg(args,0));
let v_v_468=arg(args,1);store(&v_status_466,if v_v_468.undef(){Null}else{v_v_468});
let v_v_469=arg(args,2);store(&v_stale_467,if v_v_469.undef(){B(false)}else{v_v_469});
{

let _=c.base(c.load("m_razer_codec",super::m_razer_codec::init,"RazerProtocolError")?,this,&[v_message_465.get()])?;
let _={let obj=this;let key=S("name");c.set(obj,key,S("RazerProtocolError"))?};
let _={let obj=this;let key=S("status");c.set(obj,key,v_status_466.get())?};
let _={let obj=this;let key=S("stale");c.set(obj,key,v_stale_467.get())?};
}
Ok(U)
}
// RazerProtocolError_fields @ 0
fn v_RazerProtocolError_fields_470(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

let _={let obj=this;let key=S("status");c.set(obj,key,U)?};
let _={let obj=this;let key=S("stale");c.set(obj,key,U)?};
}
Ok(U)
}
// callback @ 933
fn v_callback_471(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_control_472=Cell::new(U);
let v_label_473=Cell::new(U);
let v_v_474=arg(args,0);store(&v_control_472,c.get(v_v_474,D(0.0))?);store(&v_label_473,c.get(v_v_474,D(1.0))?);
Ok(c.list(&[v_label_473.get(),v_control_472.get()]))
}
// callback @ 1061
fn v_callback_475(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_names_476=Cell::new(U);
store(&v_names_476,c.obj(&[]));
{let v_i_478=Cell::new(U);store(&v_i_478,D(0.0));'v_loop_477: while c.truth(B(c.cmp(v_i_478.get(),D(26.0))<0.0)){c.step()?;'v_loop_477_next: {let _={let obj=v_names_476.get();let key=c.add(D(4.0),v_i_478.get());c.set(obj,key,c.method(c.global("String"),S("fromCharCode"),&[c.add(D(65.0),v_i_478.get())])?)?};}let _={let old=v_i_478.get();let new=c.add(old,D(1.0));store(&v_i_478,new);new};}}
{let v_i_480=Cell::new(U);store(&v_i_480,D(0.0));'v_loop_479: while c.truth(B(c.cmp(v_i_480.get(),D(10.0))<0.0)){c.step()?;'v_loop_479_next: {let _={let obj=v_names_476.get();let key=c.add(D(30.0),v_i_480.get());c.set(obj,key,c.call(c.global("String"),U,&[D(c.num(c.add(v_i_480.get(),D(1.0)))%c.num(D(10.0)))])?)?};}let _={let old=v_i_480.get();let new=c.add(old,D(1.0));store(&v_i_480,new);new};}}
{let v_i_482=Cell::new(U);store(&v_i_482,D(0.0));'v_loop_481: while c.truth(B(c.cmp(v_i_482.get(),D(12.0))<0.0)){c.step()?;'v_loop_481_next: {let _={let obj=v_names_476.get();let key=c.add(D(58.0),v_i_482.get());c.set(obj,key,c.concat(&[S("F"),c.add(v_i_482.get(),D(1.0)),S("")]))?};}let _={let old=v_i_482.get();let new=c.add(old,D(1.0));store(&v_i_482,new);new};}}
{let v_i_484=Cell::new(U);store(&v_i_484,D(0.0));'v_loop_483: while c.truth(B(c.cmp(v_i_484.get(),D(12.0))<0.0)){c.step()?;'v_loop_483_next: {let _={let obj=v_names_476.get();let key=c.add(D(104.0),v_i_484.get());c.set(obj,key,c.concat(&[S("F"),c.add(v_i_484.get(),D(13.0)),S("")]))?};}let _={let old=v_i_484.get();let new=c.add(old,D(1.0));store(&v_i_484,new);new};}}
return Ok(c.method(c.global("Object"),S("assign"),&[v_names_476.get(),c.literal("{\"40\":\"Enter\",\"41\":\"Esc\",\"42\":\"Backspace\",\"43\":\"Tab\",\"44\":\"Space\",\"45\":\"Minus\",\"46\":\"Equals\",\"47\":\"[\",\"48\":\"]\",\"49\":\"\\\\\",\"51\":\";\",\"52\":\"'\",\"53\":\"`\",\"54\":\",\",\"55\":\".\",\"56\":\"/\",\"57\":\"Caps Lock\",\"70\":\"Print Screen\",\"71\":\"Scroll Lock\",\"72\":\"Pause\",\"73\":\"Insert\",\"74\":\"Home\",\"75\":\"Page Up\",\"76\":\"Delete\",\"77\":\"End\",\"78\":\"Page Down\",\"79\":\"Right\",\"80\":\"Left\",\"81\":\"Down\",\"82\":\"Up\",\"83\":\"Num Lock\",\"84\":\"Numpad /\",\"85\":\"Numpad *\",\"86\":\"Numpad -\",\"87\":\"Numpad +\",\"88\":\"Numpad Enter\",\"98\":\"Numpad 0\",\"99\":\"Numpad .\",\"224\":\"Ctrl\",\"225\":\"Shift\",\"226\":\"Alt\",\"227\":\"Meta\",\"228\":\"Right Ctrl\",\"229\":\"Right Shift\",\"230\":\"Right Alt\",\"231\":\"Right Meta\"}")?])?);
}
Ok(U)
}
// callback @ 1272
fn v_callback_485(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_label_486=Cell::new(U);
let v_v_487=arg(args,0);store(&v_label_486,c.get(v_v_487,D(0.0))?);
Ok(v_label_486.get())
}
