// Native Rust port of @openmouse/protocol 0.92.0. AGPL-3.0-or-later. See tools/translate.mjs.
// drivers/logitech/hidpp.js
use crate::*;
pub(super) fn init(c:&Ctx)->R{
let this=U;
c.define("m_drivers_logitech_hidpp","isPowerOnlyModeStatus",c.func(v_isPowerOnlyModeStatus_1,false,None,&[]));
c.define("m_drivers_logitech_hidpp","hasLightforceModeControl",c.func(v_hasLightforceModeControl_3,false,None,&[]));
c.define("m_drivers_logitech_hidpp","hasLiftOffControl",c.func(v_hasLiftOffControl_7,false,None,&[]));
c.define("m_drivers_logitech_hidpp","nextRequestAddress",c.func(v_nextRequestAddress_10,false,None,&[]));
c.define("m_drivers_logitech_hidpp","supportsLiveLiftOffControl",c.func(v_supportsLiveLiftOffControl_12,false,None,&[]));
c.define("m_drivers_logitech_hidpp","isWiredHidppConnection",c.func(v_isWiredHidppConnection_15,false,None,&[]));
c.define("m_drivers_logitech_hidpp","connectionDetailFor",c.func(v_connectionDetailFor_25,false,None,&[]));
c.define("m_drivers_logitech_hidpp","PROFILE_DPI_WRITES_ENABLED",B(true));
c.define("m_drivers_logitech_hidpp","HidppTimeoutError",{let class=c.class("HidppTimeoutError",c.global("Error"),U,c.func(v_HidppTimeoutError_constructor_27,false,None,&[]),&[]);class});
c.define("m_drivers_logitech_hidpp","LiveRateWriteRejectedError",{let class=c.class("LiveRateWriteRejectedError",c.global("Error"),U,c.func(v_LiveRateWriteRejectedError_constructor_29,false,None,&[]),&[]);class});
c.define("m_drivers_logitech_hidpp","NotAMouseError",{let class=c.class("NotAMouseError",c.global("Error"),U,c.func(v_NotAMouseError_constructor_31,false,None,&[]),&[]);class});
c.define("m_drivers_logitech_hidpp","LOGITECH_VENDOR_ID",D(1133.0));
c.define("m_drivers_logitech_hidpp","KNOWN_RECEIVER_PRODUCT_IDS",c.new_(c.global("Set"),&[c.load("m_drivers_vendors",super::m_drivers_vendors::init,"LOGITECH_RECEIVER_PRODUCT_IDS")?])?);
c.define("m_drivers_logitech_hidpp","MODE_STATUS_POWER_ONLY_MODEL_IDS",c.new_(c.global("Set"),&[c.list(&[S("407400000000")])])?);
c.define("m_drivers_logitech_hidpp","LIGHTFORCE_MODE_WITHOUT_LIFT_OFF_MODEL_IDS",c.new_(c.global("Set"),&[c.list(&[S("B03C40B10000")])])?);
c.define("m_drivers_logitech_hidpp","SHORT_REPORT_ID",D(16.0));
c.define("m_drivers_logitech_hidpp","LONG_REPORT_ID",D(17.0));
c.define("m_drivers_logitech_hidpp","REQUEST_TIMEOUT_MS",D(6000.0));
c.define("m_drivers_logitech_hidpp","FREE_SOFTWARE_IDS",c.list(&[D(2.0),D(3.0),D(4.0),D(6.0),D(9.0),D(14.0)]));
c.define("m_drivers_logitech_hidpp","softwareIdTurn",c.method(c.global("Math"),S("floor"),&[D(c.num(c.method(c.global("Math"),S("random"),&[])?)*c.num(c.get(c.load("m_drivers_logitech_hidpp",super::m_drivers_logitech_hidpp::init,"FREE_SOFTWARE_IDS")?,S("length"))?))])?);
c.define("m_drivers_logitech_hidpp","HOST_SWITCH_ACK_TIMEOUT_MS",D(1500.0));
c.define("m_drivers_logitech_hidpp","FEATURE",c.literal("{\"deviceName\":5,\"firmware\":3,\"unifiedBattery\":4100,\"batteryStatus\":4096,\"batteryVoltage\":4097,\"adcMeasurement\":7968,\"extendedDpi\":8706,\"extendedReportRate\":32865,\"modeStatus\":32912,\"rgbEffects\":32881,\"perKeyLightingV2\":32897,\"colorLedEffects\":32880,\"adjustableDpi\":8705,\"reportRate\":32864,\"onboardProfiles\":33024,\"analogButtons\":6924,\"haptic\":6576,\"forceSensingButton\":6592,\"smartShift\":8465,\"smartShiftLegacy\":8464,\"hiresWheel\":8481,\"hiresScrollingLegacy\":8480,\"thumbWheel\":8528,\"pointerSpeed\":8709,\"angleSnapping\":8752,\"friendlyName\":7,\"hostsInfo\":6165,\"changeHost\":6164,\"reprogControls\":6916,\"persistentRemappableAction\":7168,\"hostBunnyHop\":32992,\"buttonListener\":33040}")?);
c.define("m_drivers_logitech_hidpp","RECEIVER_DEVICE_INDEX",D(255.0));
c.define("m_drivers_logitech_hidpp","HIDPP1_GET_REGISTER",D(129.0));
c.define("m_drivers_logitech_hidpp","RECEIVER_FIRMWARE_REGISTER",D(241.0));
c.define("m_drivers_logitech_hidpp","REPORT_RATE_HZ",c.list(&[D(125.0),D(250.0),D(500.0),D(1000.0),D(2000.0),D(4000.0),D(8000.0)]));
c.define("m_drivers_logitech_hidpp","BATTERY_VOLTAGE_CURVE",c.list(&[c.list(&[D(4186.0),D(100.0)]),c.list(&[D(4067.0),D(90.0)]),c.list(&[D(3989.0),D(80.0)]),c.list(&[D(3922.0),D(70.0)]),c.list(&[D(3859.0),D(60.0)]),c.list(&[D(3811.0),D(50.0)]),c.list(&[D(3778.0),D(40.0)]),c.list(&[D(3751.0),D(30.0)]),c.list(&[D(3717.0),D(20.0)]),c.list(&[D(3671.0),D(10.0)]),c.list(&[D(3646.0),D(5.0)]),c.list(&[D(3579.0),D(2.0)]),c.list(&[D(3500.0),D(0.0)])]));
c.define("m_drivers_logitech_hidpp","LogitechHidppClient",{let class=c.class("LogitechHidppClient",U,c.func(v_LogitechHidppClient_fields_1359,false,None,&[]),c.func(v_LogitechHidppClient_constructor_33,false,None,&[]),&[(false,true,"isDirectConnect",c.func(v_LogitechHidppClient_isDirectConnect_36,false,None,&[])),
(false,true,"isBoltReceiver",c.func(v_LogitechHidppClient_isBoltReceiver_37,false,None,&[])),
(false,true,"isBluetooth",c.func(v_LogitechHidppClient_isBluetooth_38,false,None,&[])),
(false,true,"deviceIndex",c.func(v_LogitechHidppClient_deviceIndex_39,false,None,&[])),
(false,true,"reportDevice",c.func(v_LogitechHidppClient_reportDevice_40,false,None,&[])),
(false,false,"resolveDeviceIndex",c.func(v_LogitechHidppClient_resolveDeviceIndex_41,true,None,&[])),
(false,false,"probeHidpp20Root",c.func(v_LogitechHidppClient_probeHidpp20Root_55,true,None,&[])),
(false,false,"hasDpiFeature",c.func(v_LogitechHidppClient_hasDpiFeature_58,true,None,&[])),
(true,false,"isSupported",c.func(v_LogitechHidppClient_isSupported_65,false,None,&[])),
(true,false,"supportScore",c.func(v_LogitechHidppClient_supportScore_67,false,None,&[])),
(true,false,"collapseBoltPeers",c.func(v_LogitechHidppClient_collapseBoltPeers_69,false,None,&[])),
(true,false,"isKnownReceiver",c.func(v_LogitechHidppClient_isKnownReceiver_71,false,None,&[])),
(true,false,"requestReceiver",c.func(v_LogitechHidppClient_requestReceiver_73,true,None,&[])),
(true,false,"reconnectAuthorizedReceiver",c.func(v_LogitechHidppClient_reconnectAuthorizedReceiver_84,true,None,&[])),
(false,false,"readStatus",c.func(v_LogitechHidppClient_readStatus_94,true,None,&[])),
(false,false,"close",c.func(v_LogitechHidppClient_close_170,true,None,&[])),
(false,false,"setLighting",c.func(v_LogitechHidppClient_setLighting_178,true,None,&[])),
(false,false,"readColorLedLighting",c.func(v_LogitechHidppClient_readColorLedLighting_199,true,None,&[])),
(false,false,"setPollingRate",c.func(v_LogitechHidppClient_setPollingRate_218,true,None,&[])),
(false,false,"setExtendedReportRate",c.func(v_LogitechHidppClient_setExtendedReportRate_224,true,None,&[])),
(false,false,"getDpiOptions",c.func(v_LogitechHidppClient_getDpiOptions_231,true,None,&[])),
(false,false,"setDpi",c.func(v_LogitechHidppClient_setDpi_256,true,None,&[])),
(false,false,"setLiftOffDistance",c.func(v_LogitechHidppClient_setLiftOffDistance_269,true,None,&[])),
(false,false,"setAnalogButtonTuning",c.func(v_LogitechHidppClient_setAnalogButtonTuning_277,true,None,&[])),
(false,false,"onAnalogPress",c.func(v_LogitechHidppClient_onAnalogPress_287,false,None,&[])),
(false,false,"startAnalogPressStream",c.func(v_LogitechHidppClient_startAnalogPressStream_290,true,None,&[])),
(false,false,"stopAnalogPressStream",c.func(v_LogitechHidppClient_stopAnalogPressStream_292,true,None,&[])),
(false,false,"onButtonChange",c.func(v_LogitechHidppClient_onButtonChange_295,false,None,&[])),
(false,false,"onDpiStageChange",c.func(v_LogitechHidppClient_onDpiStageChange_298,false,None,&[])),
(false,false,"readCurrentDpi",c.func(v_LogitechHidppClient_readCurrentDpi_301,true,None,&[])),
(false,false,"startButtonListener",c.func(v_LogitechHidppClient_startButtonListener_303,true,None,&[])),
(false,false,"stopButtonListener",c.func(v_LogitechHidppClient_stopButtonListener_310,true,None,&[])),
(false,false,"assertAnalogTuningInRange",c.func(v_LogitechHidppClient_assertAnalogTuningInRange_313,false,None,&[])),
(false,false,"persistAnalogButtonTuning",c.func(v_LogitechHidppClient_persistAnalogButtonTuning_316,true,None,&[])),
(false,false,"setOnboardMode",c.func(v_LogitechHidppClient_setOnboardMode_322,true,None,&[])),
(false,false,"setCurrentProfile",c.func(v_LogitechHidppClient_setCurrentProfile_327,true,None,&[])),
(false,false,"setProfileEnabled",c.func(v_LogitechHidppClient_setProfileEnabled_330,true,None,&[])),
(false,false,"resetAllOnboardProfiles",c.func(v_LogitechHidppClient_resetAllOnboardProfiles_346,true,None,&[])),
(false,false,"initializeBlankOnboardProfiles",c.func(v_LogitechHidppClient_initializeBlankOnboardProfiles_381,true,None,&[])),
(false,false,"openActiveProfile",c.func(v_LogitechHidppClient_openActiveProfile_405,true,None,&[])),
(false,false,"ensureProfileLinkContext",c.func(v_LogitechHidppClient_ensureProfileLinkContext_414,true,None,&[])),
(false,false,"writeActiveProfile",c.func(v_LogitechHidppClient_writeActiveProfile_419,true,None,&[])),
(false,false,"leaveRemovedDpiStage",c.func(v_LogitechHidppClient_leaveRemovedDpiStage_522,true,None,&[])),
(false,false,"restoreButton",c.func(v_LogitechHidppClient_restoreButton_534,true,None,&[])),
(false,false,"setBunnyHoppingMs",c.func(v_LogitechHidppClient_setBunnyHoppingMs_549,true,None,&[])),
(false,false,"setHostBunnyHopMs",c.func(v_LogitechHidppClient_setHostBunnyHopMs_551,true,None,&[])),
(false,false,"setProfileDpiStages",c.func(v_LogitechHidppClient_setProfileDpiStages_555,true,None,&[])),
(false,false,"writeProfileSector",c.func(v_LogitechHidppClient_writeProfileSector_557,true,None,&[])),
(false,false,"probeProfileWriteSequence",c.func(v_LogitechHidppClient_probeProfileWriteSequence_565,true,None,&[])),
(false,false,"prepareProfileContentWriteProbe",c.func(v_LogitechHidppClient_prepareProfileContentWriteProbe_596,true,None,&[])),
(false,false,"runProfileContentWriteProbe",c.func(v_LogitechHidppClient_runProfileContentWriteProbe_611,true,None,&[])),
(false,false,"readOnboardProfiles",c.func(v_LogitechHidppClient_readOnboardProfiles_667,true,None,&[])),
(false,false,"readOnboardProfileVerification",c.func(v_LogitechHidppClient_readOnboardProfileVerification_684,true,None,&[])),
(false,false,"verificationFeature",c.func(v_LogitechHidppClient_verificationFeature_702,true,None,&[])),
(false,false,"readDpiVerificationCapability",c.func(v_LogitechHidppClient_readDpiVerificationCapability_711,true,None,&[])),
(false,false,"readReportRateVerificationCapability",c.func(v_LogitechHidppClient_readReportRateVerificationCapability_723,true,None,&[])),
(false,false,"readProfileSector",c.func(v_LogitechHidppClient_readProfileSector_730,true,None,&[])),
(false,false,"readHapticConfig",c.func(v_LogitechHidppClient_readHapticConfig_741,true,None,&[])),
(false,false,"writeHapticConfig",c.func(v_LogitechHidppClient_writeHapticConfig_745,true,None,&[])),
(false,false,"readWheelState",c.func(v_LogitechHidppClient_readWheelState_754,true,None,&[])),
(false,false,"readThumbWheelState",c.func(v_LogitechHidppClient_readThumbWheelState_781,true,None,&[])),
(false,false,"getSmartShift",c.func(v_LogitechHidppClient_getSmartShift_791,true,None,&[])),
(false,false,"writeRatchetControl",c.func(v_LogitechHidppClient_writeRatchetControl_796,true,None,&[])),
(false,false,"setWheelMode",c.func(v_LogitechHidppClient_setWheelMode_802,true,None,&[])),
(false,false,"setSmartShiftThreshold",c.func(v_LogitechHidppClient_setSmartShiftThreshold_805,true,None,&[])),
(false,false,"writeWheelModeBit",c.func(v_LogitechHidppClient_writeWheelModeBit_809,true,None,&[])),
(false,false,"setHiResScroll",c.func(v_LogitechHidppClient_setHiResScroll_815,true,None,&[])),
(false,false,"setInvertScroll",c.func(v_LogitechHidppClient_setInvertScroll_823,true,None,&[])),
(false,false,"setThumbWheelInverted",c.func(v_LogitechHidppClient_setThumbWheelInverted_826,true,None,&[])),
(false,false,"readFriendlyName",c.func(v_LogitechHidppClient_readFriendlyName_833,true,None,&[])),
(false,false,"setFriendlyName",c.func(v_LogitechHidppClient_setFriendlyName_843,true,None,&[])),
(false,false,"readHostState",c.func(v_LogitechHidppClient_readHostState_852,true,None,&[])),
(false,false,"requestHostSwitch",c.func(v_LogitechHidppClient_requestHostSwitch_862,true,None,&[])),
(false,false,"readButtons",c.func(v_LogitechHidppClient_readButtons_870,true,None,&[])),
(false,false,"setButtonMapping",c.func(v_LogitechHidppClient_setButtonMapping_885,true,None,&[])),
(false,false,"divertButtons",c.func(v_LogitechHidppClient_divertButtons_899,true,None,&[])),
(false,false,"readOnboardMacroSupport",c.func(v_LogitechHidppClient_readOnboardMacroSupport_924,true,None,&[])),
(false,false,"clearButtonDiversion",c.func(v_LogitechHidppClient_clearButtonDiversion_928,true,None,&[])),
(false,false,"setButtonDiversion",c.func(v_LogitechHidppClient_setButtonDiversion_947,true,None,&[])),
(false,false,"onDivertedButtons",c.func(v_LogitechHidppClient_onDivertedButtons_953,false,None,&[])),
(false,false,"onDivertedRawXy",c.func(v_LogitechHidppClient_onDivertedRawXy_956,false,None,&[])),
(false,false,"readPersistentButtonCapabilities",c.func(v_LogitechHidppClient_readPersistentButtonCapabilities_959,true,None,&[])),
(false,false,"readPersistentButtons",c.func(v_LogitechHidppClient_readPersistentButtons_962,true,None,&[])),
(false,false,"setPersistentButtonAction",c.func(v_LogitechHidppClient_setPersistentButtonAction_975,true,None,&[])),
(false,false,"resetPersistentButtonAction",c.func(v_LogitechHidppClient_resetPersistentButtonAction_989,true,None,&[])),
(false,false,"readForceButtons",c.func(v_LogitechHidppClient_readForceButtons_995,true,None,&[])),
(false,false,"setForceButton",c.func(v_LogitechHidppClient_setForceButton_1007,true,None,&[])),
(false,false,"readPointerSpeed",c.func(v_LogitechHidppClient_readPointerSpeed_1018,true,None,&[])),
(false,false,"setPointerSpeed",c.func(v_LogitechHidppClient_setPointerSpeed_1021,true,None,&[])),
(false,false,"readAngleSnapping",c.func(v_LogitechHidppClient_readAngleSnapping_1027,true,None,&[])),
(false,false,"setAngleSnapping",c.func(v_LogitechHidppClient_setAngleSnapping_1030,true,None,&[])),
(false,false,"setHapticIntensity",c.func(v_LogitechHidppClient_setHapticIntensity_1036,true,None,&[])),
(false,false,"setHapticEnabled",c.func(v_LogitechHidppClient_setHapticEnabled_1039,true,None,&[])),
(false,false,"setHapticBatterySaving",c.func(v_LogitechHidppClient_setHapticBatterySaving_1042,true,None,&[])),
(false,false,"playHapticEffect",c.func(v_LogitechHidppClient_playHapticEffect_1045,true,None,&[])),
(false,false,"setGamingSurfaceMode",c.func(v_LogitechHidppClient_setGamingSurfaceMode_1049,true,None,&[])),
(false,false,"setLightforceSwitchMode",c.func(v_LogitechHidppClient_setLightforceSwitchMode_1051,true,None,&[])),
(false,false,"setModeStatus",c.func(v_LogitechHidppClient_setModeStatus_1053,true,None,&[])),
(false,false,"readModeStatus",c.func(v_LogitechHidppClient_readModeStatus_1068,true,None,&[])),
(false,false,"open",c.func(v_LogitechHidppClient_open_1072,true,None,&[])),
(false,false,"bindBoltIoDevice",c.func(v_LogitechHidppClient_bindBoltIoDevice_1076,true,None,&[])),
(false,false,"resolveDpiFeature",c.func(v_LogitechHidppClient_resolveDpiFeature_1078,true,None,&[])),
(false,false,"resolveReportRateFeature",c.func(v_LogitechHidppClient_resolveReportRateFeature_1081,true,None,&[])),
(false,false,"readLegacyDpi",c.func(v_LogitechHidppClient_readLegacyDpi_1084,true,None,&[])),
(false,false,"readLegacyDpiList",c.func(v_LogitechHidppClient_readLegacyDpiList_1088,true,None,&[])),
(false,false,"setLegacyDpi",c.func(v_LogitechHidppClient_setLegacyDpi_1102,true,None,&[])),
(false,false,"readLegacyReportRates",c.func(v_LogitechHidppClient_readLegacyReportRates_1106,true,None,&[])),
(false,false,"getSupportedPollingRateOptions",c.func(v_LogitechHidppClient_getSupportedPollingRateOptions_1109,true,None,&[])),
(false,false,"readLegacyReportRate",c.func(v_LogitechHidppClient_readLegacyReportRate_1112,true,None,&[])),
(false,false,"setLegacyReportRate",c.func(v_LogitechHidppClient_setLegacyReportRate_1116,true,None,&[])),
(false,false,"getFeature",c.func(v_LogitechHidppClient_getFeature_1122,true,None,&[])),
(false,false,"readName",c.func(v_LogitechHidppClient_readName_1126,true,None,&[])),
(false,false,"readBattery",c.func(v_LogitechHidppClient_readBattery_1135,true,None,&[])),
(false,false,"readBatteryLevelStatus",c.func(v_LogitechHidppClient_readBatteryLevelStatus_1139,true,None,&[])),
(false,false,"readBatteryVoltage",c.func(v_LogitechHidppClient_readBatteryVoltage_1143,true,None,&[])),
(false,false,"readAdcMeasurement",c.func(v_LogitechHidppClient_readAdcMeasurement_1151,true,None,&[])),
(false,false,"estimateBatteryPercent",c.func(v_LogitechHidppClient_estimateBatteryPercent_1156,false,None,&[])),
(false,false,"readDpi",c.func(v_LogitechHidppClient_readDpi_1166,true,None,&[])),
(false,false,"readAnalogButtonTuning",c.func(v_LogitechHidppClient_readAnalogButtonTuning_1169,true,None,&[])),
(false,false,"readDpiCapabilities",c.func(v_LogitechHidppClient_readDpiCapabilities_1180,true,None,&[])),
(false,false,"readRgbLighting",c.func(v_LogitechHidppClient_readRgbLighting_1184,true,None,&[])),
(false,false,"readPerLedLighting",c.func(v_LogitechHidppClient_readPerLedLighting_1196,true,None,&[])),
(false,false,"readDpiConfiguration",c.func(v_LogitechHidppClient_readDpiConfiguration_1209,true,None,&[])),
(false,false,"reportRateConnection",c.func(v_LogitechHidppClient_reportRateConnection_1214,false,None,&[])),
(false,false,"decodeExtendedReportRateMask",c.func(v_LogitechHidppClient_decodeExtendedReportRateMask_1215,false,None,&[])),
(false,false,"readSupportedPollingRates",c.func(v_LogitechHidppClient_readSupportedPollingRates_1221,true,None,&[])),
(false,false,"readPollingRate",c.func(v_LogitechHidppClient_readPollingRate_1230,true,None,&[])),
(false,false,"waitForRateChange",c.func(v_LogitechHidppClient_waitForRateChange_1234,false,None,&[])),
(false,false,"readProfileState",c.func(v_LogitechHidppClient_readProfileState_1245,true,None,&[])),
(false,false,"readIdentity",c.func(v_LogitechHidppClient_readIdentity_1249,true,None,&[])),
(false,false,"ensureHostControl",c.func(v_LogitechHidppClient_ensureHostControl_1268,true,None,&[])),
(false,false,"readFirmware",c.func(v_LogitechHidppClient_readFirmware_1277,true,None,&[])),
(false,false,"readReceiverFirmware",c.func(v_LogitechHidppClient_readReceiverFirmware_1289,true,None,&[])),
(false,false,"waitForRegisterReply",c.func(v_LogitechHidppClient_waitForRegisterReply_1298,false,None,&[])),
(false,false,"request",c.func(v_LogitechHidppClient_request_1313,true,None,&[])),
(false,false,"requestWithOptions",c.func(v_LogitechHidppClient_requestWithOptions_1317,true,None,&[])),
(false,false,"requestLong",c.func(v_LogitechHidppClient_requestLong_1328,true,None,&[])),
(false,false,"requestReceiver",c.func(v_LogitechHidppClient_requestReceiver_1338,true,None,&[])),
(false,false,"waitForResponse",c.func(v_LogitechHidppClient_waitForResponse_1344,false,None,&[]))]);class});
Ok(U)
}
// isPowerOnlyModeStatus @ 67
fn v_isPowerOnlyModeStatus_1(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_modelId_2=Cell::new(U);
store(&v_modelId_2,arg(args,0));
{

return Ok(c.method(c.load("m_drivers_logitech_hidpp",super::m_drivers_logitech_hidpp::init,"MODE_STATUS_POWER_ONLY_MODEL_IDS")?,S("has"),&[{let left=v_modelId_2.get();if left.nil(){S("")}else{left}}])?);
}
Ok(U)
}
// hasLightforceModeControl @ 71
fn v_hasLightforceModeControl_3(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_modelId_4=Cell::new(U);
let v_hasLiveLiftOffControl_5=Cell::new(U);
let v_hasAnalogButtons_6=Cell::new(U);
store(&v_modelId_4,arg(args,0));
store(&v_hasLiveLiftOffControl_5,arg(args,1));
store(&v_hasAnalogButtons_6,arg(args,2));
{

return Ok({let left={let left=B(!c.truth(c.call(c.load("m_drivers_logitech_hidpp",super::m_drivers_logitech_hidpp::init,"isPowerOnlyModeStatus")?,U,&[v_modelId_4.get()])?));if c.truth(left){B(!c.truth(v_hasAnalogButtons_6.get()))}else{left}};if c.truth(left){{let left=v_hasLiveLiftOffControl_5.get();if !c.truth(left){c.method(c.load("m_drivers_logitech_hidpp",super::m_drivers_logitech_hidpp::init,"LIGHTFORCE_MODE_WITHOUT_LIFT_OFF_MODEL_IDS")?,S("has"),&[{let left=v_modelId_4.get();if left.nil(){S("")}else{left}}])?}else{left}}}else{left}});
}
Ok(U)
}
// hasLiftOffControl @ 81
fn v_hasLiftOffControl_7(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_legacyDpi_8=Cell::new(U);
let v_lodByte_9=Cell::new(U);
store(&v_legacyDpi_8,arg(args,0));
store(&v_lodByte_9,arg(args,1));
{

return Ok({let left={let left=B(!c.truth(v_legacyDpi_8.get()));if c.truth(left){B(!c.eq(v_lodByte_9.get(),Null))}else{left}};if c.truth(left){B(!c.eq(v_lodByte_9.get(),D(0.0)))}else{left}});
}
Ok(U)
}
// nextRequestAddress @ 89
fn v_nextRequestAddress_10(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_functionId_11=Cell::new(U);
store(&v_functionId_11,arg(args,0));
{

if c.truth(c.call(c.load("m_logitech_index",super::m_logitech_index::init,"secondarySoftwareIdClaimed")?,U,&[])?){return Ok(c.call(c.load("m_logitech_index",super::m_logitech_index::init,"withSoftwareId")?,U,&[v_functionId_11.get()])?);}
let _={c.define("m_drivers_logitech_hidpp","softwareIdTurn",D(c.num(c.add(c.load("m_drivers_logitech_hidpp",super::m_drivers_logitech_hidpp::init,"softwareIdTurn")?,D(1.0)))%c.num(c.get(c.load("m_drivers_logitech_hidpp",super::m_drivers_logitech_hidpp::init,"FREE_SOFTWARE_IDS")?,S("length"))?)))};
return Ok(D((c.int(D((c.int(v_functionId_11.get())&c.int(D(240.0)))as f64))|c.int(c.get(c.load("m_drivers_logitech_hidpp",super::m_drivers_logitech_hidpp::init,"FREE_SOFTWARE_IDS")?,c.load("m_drivers_logitech_hidpp",super::m_drivers_logitech_hidpp::init,"softwareIdTurn")?)?))as f64));
}
Ok(U)
}
// supportsLiveLiftOffControl @ 152
fn v_supportsLiveLiftOffControl_12(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_legacyDpi_13=Cell::new(U);
let v_liftOffDistance_14=Cell::new(U);
store(&v_legacyDpi_13,arg(args,0));
store(&v_liftOffDistance_14,arg(args,1));
{

return Ok({let left=B(!c.truth(v_legacyDpi_13.get()));if c.truth(left){B(!c.eq(v_liftOffDistance_14.get(),Null))}else{left}});
}
Ok(U)
}
// callback @ 164
fn v_callback_22(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_activeId_19=caps[0];
let v_transportId_23=Cell::new(U);
let v_v_24=arg(args,0);store(&v_transportId_23,c.get(v_v_24,D(1.0))?);
Ok(B(c.eq(c.method(v_transportId_23.get(),S("toUpperCase"),&[])?,c.val(v_activeId_19))))
}
// isWiredHidppConnection @ 161
fn v_isWiredHidppConnection_15(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_productId_16=Cell::new(U);
let v_transportIds_17=Cell::new(U);
let v_directIndex_18=Cell::new(U);
store(&v_productId_16,arg(args,0));
store(&v_transportIds_17,arg(args,1));
store(&v_directIndex_18,arg(args,2));
{
let v_activeId_19=c.slot(U);
let v_activeTransport_20=Cell::new(U);
c.assign(v_activeId_19,c.method(c.method(c.method(v_productId_16.get(),S("toString"),&[D(16.0)])?,S("padStart"),&[D(4.0),S("0")])?,S("toUpperCase"),&[])?);
store(&v_activeTransport_20,'v_opt_21: {c.get({let optional=c.method(c.method(c.global("Object"),S("entries"),&[v_transportIds_17.get()])?,S("find"),&[c.func(v_callback_22,false,Some(this),&[v_activeId_19])])?;if optional.nil(){break 'v_opt_21 U;}optional},D(0.0))?});
if c.truth(B(!c.eq(v_activeTransport_20.get(),U))){return Ok(B(c.eq(v_activeTransport_20.get(),S("USB"))));}
return Ok(v_directIndex_18.get());
}
Ok(U)
}
// connectionDetailFor @ 179
fn v_connectionDetailFor_25(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_connection_26=Cell::new(U);
store(&v_connection_26,arg(args,0));
{

if c.truth({let left=c.get(v_connection_26.get(),S("wired"))?;if !c.truth(left){c.get(v_connection_26.get(),S("directConnect"))?}else{left}}){return Ok(S("Wired USB"));}
if c.truth({let left=c.get(v_connection_26.get(),S("bluetoothPage"))?;if c.truth(left){B(!c.truth(c.get(v_connection_26.get(),S("knownUsbProduct"))?))}else{left}}){return Ok(S("Bluetooth"));}
if c.truth(c.get(v_connection_26.get(),S("boltReceiver"))?){return Ok(S("Logi Bolt"));}
return Ok(U);
}
Ok(U)
}
// HidppTimeoutError_constructor @ 27
fn v_HidppTimeoutError_constructor_27(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_message_28=Cell::new(U);
store(&v_message_28,arg(args,0));
{

let _=c.base(c.load("m_drivers_logitech_hidpp",super::m_drivers_logitech_hidpp::init,"HidppTimeoutError")?,this,&[v_message_28.get()])?;
let _={let obj=this;let key=S("name");c.set(obj,key,S("HidppTimeoutError"))?};
}
Ok(U)
}
// LiveRateWriteRejectedError_constructor @ 40
fn v_LiveRateWriteRejectedError_constructor_29(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_cause_30=Cell::new(U);
store(&v_cause_30,arg(args,0));
{

let _=c.base(c.load("m_drivers_logitech_hidpp",super::m_drivers_logitech_hidpp::init,"LiveRateWriteRejectedError")?,this,&[{if c.truth(B(c.is_a(v_cause_30.get(),c.global("Error")))){c.get(v_cause_30.get(),S("message"))?}else{S("The mouse rejected the live report-rate write.")}}])?;
let _={let obj=this;let key=S("name");c.set(obj,key,S("LiveRateWriteRejectedError"))?};
}
Ok(U)
}
// NotAMouseError_constructor @ 46
fn v_NotAMouseError_constructor_31(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_name_32=Cell::new(U);
store(&v_name_32,arg(args,0));
{

let _=c.base(c.load("m_drivers_logitech_hidpp",super::m_drivers_logitech_hidpp::init,"NotAMouseError")?,this,&[c.concat(&[S(""),v_name_32.get(),S(" is not a mouse — it speaks Logitech's protocol but has no sensor to configure. Pick your mouse, or its receiver, instead.")])])?;
let _={let obj=this;let key=S("name");c.set(obj,key,S("NotAMouseError"))?};
}
Ok(U)
}
// LogitechHidppClient_constructor @ 315
fn v_LogitechHidppClient_constructor_33(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_34=Cell::new(U);
let v_receiver_35=Cell::new(U);
store(&v_device_34,arg(args,0));
store(&v_receiver_35,arg(args,1));
{

let _={let obj=this;let key=S("receiver");c.set(obj,key,v_receiver_35.get())?};
let _={let obj=this;let key=S("device");c.set(obj,key,v_device_34.get())?};
}
Ok(U)
}
// LogitechHidppClient_isDirectConnect @ 324
fn v_LogitechHidppClient_isDirectConnect_36(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok({let left=B(!c.truth(c.get(this,S("isBluetooth"))?));if c.truth(left){c.call(c.load("m_logitech_index",super::m_logitech_index::init,"isDirectConnection")?,U,&[c.get(this,S("resolvedDeviceIndex"))?])?}else{left}});
}
Ok(U)
}
// LogitechHidppClient_isBoltReceiver @ 331
fn v_LogitechHidppClient_isBoltReceiver_37(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.call(c.load("m_logitech_index",super::m_logitech_index::init,"isBoltReceiverProduct")?,U,&[c.get(c.get(this,S("device"))?,S("productId"))?])?);
}
Ok(U)
}
// LogitechHidppClient_isBluetooth @ 335
fn v_LogitechHidppClient_isBluetooth_38(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.call(c.load("m_drivers_logitech_bolt",super::m_drivers_logitech_bolt::init,"hasHidppBluetoothCollection")?,U,&[c.get(this,S("device"))?])?);
}
Ok(U)
}
// LogitechHidppClient_deviceIndex @ 339
fn v_LogitechHidppClient_deviceIndex_39(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok({let left=c.get(this,S("resolvedDeviceIndex"))?;if left.nil(){c.load("m_logitech_index",super::m_logitech_index::init,"DEVICE_INDEX_DIRECT")?}else{left}});
}
Ok(U)
}
// LogitechHidppClient_reportDevice @ 342
fn v_LogitechHidppClient_reportDevice_40(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok({let left=c.get(this,S("ioDevice"))?;if left.nil(){c.get(this,S("device"))?}else{left}});
}
Ok(U)
}
// callback @ 372
fn v_callback_49(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_excluded_42=caps[0];
let v_candidate_50=Cell::new(U);
store(&v_candidate_50,arg(args,0));
Ok(B(!c.truth('v_opt_51: {{let recv=c.val(v_excluded_42);if recv.nil(){break 'v_opt_51 U;}c.method(recv,S("has"),&[v_candidate_50.get()])?}})))
}
// LogitechHidppClient_resolveDeviceIndex @ 361
fn v_LogitechHidppClient_resolveDeviceIndex_41(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_excluded_42=c.slot(U);
let v_priorAnsweredWithoutSensor_43=Cell::new(U);
c.assign(v_excluded_42,arg(args,0));
let v_v_44=arg(args,1);store(&v_priorAnsweredWithoutSensor_43,if v_v_44.undef(){B(false)}else{v_v_44});
{
let v_receiverAttached_45=Cell::new(U);
let v_candidates_46=Cell::new(U);
let v_answeredWithoutSensor_47=Cell::new(U);
if c.truth(c.get(this,S("receiver"))?){{

if c.truth('v_opt_48: {{let recv=c.val(v_excluded_42);if recv.nil(){break 'v_opt_48 U;}c.method(recv,S("has"),&[c.get(c.get(this,S("receiver"))?,S("slot"))?])?}}){return Err(c.new_(c.load("m_drivers_logitech_hidpp",super::m_drivers_logitech_hidpp::init,"NotAMouseError")?,&[c.get(c.get(this,S("device"))?,S("productName"))?])?);}
let _={let obj=this;let key=S("resolvedDeviceIndex");c.set(obj,key,c.get(c.get(this,S("receiver"))?,S("slot"))?)?};
return Ok(U);
}}
if c.truth(B(!c.eq(c.get(this,S("resolvedDeviceIndex"))?,Null))){return Ok(U);}
store(&v_receiverAttached_45,c.method(c.load("m_drivers_logitech_hidpp",super::m_drivers_logitech_hidpp::init,"KNOWN_RECEIVER_PRODUCT_IDS")?,S("has"),&[c.get(c.get(this,S("device"))?,S("productId"))?])?);
store(&v_candidates_46,c.method(c.call(c.load("m_logitech_index",super::m_logitech_index::init,"hidppDeviceIndexCandidates")?,U,&[v_receiverAttached_45.get()])?,S("filter"),&[c.func(v_callback_49,false,Some(this),&[v_excluded_42])])?);
store(&v_answeredWithoutSensor_47,v_priorAnsweredWithoutSensor_43.get());
{'v_loop_52: for elem in c.items(v_candidates_46.get())?{c.step()?;let v_candidate_53=Cell::new(U);store(&v_candidate_53,elem);'v_loop_52_next: {{
let v_outcome_54=Cell::new(U);
let _={let obj=this;let key=S("resolvedDeviceIndex");c.set(obj,key,v_candidate_53.get())?};
store(&v_outcome_54,c.wait(c.method(this,S("probeHidpp20Root"),&[])?)?);
if c.truth(B(!c.eq(v_outcome_54.get(),S("hidpp20")))){break 'v_loop_52_next;}
if c.truth({let left=B(!c.truth(v_receiverAttached_45.get()));if c.truth(left){B(!c.truth(c.val(v_excluded_42)))}else{left}}){return Ok(U);}
if c.truth(c.wait(c.method(this,S("hasDpiFeature"),&[])?)?){return Ok(U);}
if c.truth({let left=B(!c.truth(v_receiverAttached_45.get()));if !c.truth(left){B(!c.eq(v_candidate_53.get(),c.load("m_logitech_index",super::m_logitech_index::init,"DEVICE_INDEX_DIRECT")?))}else{left}}){let _={store(&v_answeredWithoutSensor_47,B(true))};}
}}}}
let _={let obj=this;let key=S("resolvedDeviceIndex");c.set(obj,key,Null)?};
if c.truth(v_answeredWithoutSensor_47.get()){{

return Err(c.new_(c.load("m_drivers_logitech_hidpp",super::m_drivers_logitech_hidpp::init,"NotAMouseError")?,&[{let left=c.get(c.get(this,S("device"))?,S("productName"))?;if !c.truth(left){S("That Logitech device")}else{left}}])?);
}}
return Err(c.new_(c.global("Error"),&[{if c.truth(c.get(this,S("isBoltReceiver"))?){S("No mouse answered on this Logi Bolt receiver. Move the mouse, then try again. Close Logi Options+ if it is open.")}else{S("The mouse did not answer on any HID++ device index.")}}])?);
}
Ok(U)
}
// LogitechHidppClient_probeHidpp20Root @ 412
fn v_LogitechHidppClient_probeHidpp20Root_55(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

{let result=match (||->Result<Flow,V>{{

let _=c.wait(c.method(this,S("requestWithOptions"),&[D(0.0),D(0.0),c.list(&[D((c.int(c.get(c.load("m_drivers_logitech_hidpp",super::m_drivers_logitech_hidpp::init,"FEATURE")?,S("firmware"))?)>>(c.int(D(8.0))&31))as f64),D((c.int(c.get(c.load("m_drivers_logitech_hidpp",super::m_drivers_logitech_hidpp::init,"FEATURE")?,S("firmware"))?)&c.int(D(255.0)))as f64)]),c.obj(&[(S("timeoutMs"),{if c.truth(c.get(this,S("isBoltReceiver"))?){c.load("m_drivers_logitech_bolt",super::m_drivers_logitech_bolt::init,"BOLT_INDEX_PROBE_TIMEOUT_MS")?}else{c.load("m_drivers_logitech_hidpp",super::m_drivers_logitech_hidpp::init,"REQUEST_TIMEOUT_MS")?}})])])?)?;
return Ok(Flow::Return(S("hidpp20")));
}Ok(Flow::Next)})(){Err(caught)=>(||->Result<Flow,V>{let v_error_56=Cell::new(U);store(&v_error_56,caught);{
let v_outcome_57=Cell::new(U);
store(&v_outcome_57,c.call(c.load("m_drivers_logitech_bolt",super::m_drivers_logitech_bolt::init,"classifyHidpp20Probe")?,U,&[v_error_56.get(),B(c.is_a(v_error_56.get(),c.load("m_drivers_logitech_hidpp",super::m_drivers_logitech_hidpp::init,"HidppTimeoutError")?))])?);
if c.truth(B(c.eq(v_outcome_57.get(),S("unreachable")))){return Err(v_error_56.get());}
return Ok(Flow::Return(v_outcome_57.get()));
}Ok(Flow::Next)})(),other=>other};match result? {Flow::Next=>{},Flow::Return(v)=>{return Ok(v);},Flow::Break=>{unreachable!();},Flow::Continue=>{unreachable!();}}}
}
Ok(U)
}
// callback @ 432
fn v_callback_61(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(Null)
}
// callback @ 435
fn v_callback_63(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(Null)
}
// LogitechHidppClient_hasDpiFeature @ 431
fn v_LogitechHidppClient_hasDpiFeature_58(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_extended_59=Cell::new(U);
let v_legacy_60=Cell::new(U);
store(&v_extended_59,c.wait(c.method(c.method(this,S("getFeature"),&[c.get(c.load("m_drivers_logitech_hidpp",super::m_drivers_logitech_hidpp::init,"FEATURE")?,S("extendedDpi"))?])?,S("catch"),&[c.func(v_callback_61,false,Some(this),&[])])?)?);
if c.truth('v_opt_62: {c.get({let optional=v_extended_59.get();if optional.nil(){break 'v_opt_62 U;}optional},S("index"))?}){return Ok(B(true));}
store(&v_legacy_60,c.wait(c.method(c.method(this,S("getFeature"),&[c.get(c.load("m_drivers_logitech_hidpp",super::m_drivers_logitech_hidpp::init,"FEATURE")?,S("adjustableDpi"))?])?,S("catch"),&[c.func(v_callback_63,false,Some(this),&[])])?)?);
return Ok(B(!c.eq({let left='v_opt_64: {c.get({let optional=v_legacy_60.get();if optional.nil(){break 'v_opt_64 U;}optional},S("index"))?};if left.nil(){D(0.0)}else{left}},D(0.0))));
}
Ok(U)
}
// LogitechHidppClient_isSupported @ 444
fn v_LogitechHidppClient_isSupported_65(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_66=Cell::new(U);
store(&v_device_66,arg(args,0));
{

if c.truth(B(!c.eq(c.get(v_device_66.get(),S("vendorId"))?,c.load("m_drivers_logitech_hidpp",super::m_drivers_logitech_hidpp::init,"LOGITECH_VENDOR_ID")?))){return Ok(B(false));}
return Ok({let left={let left=c.call(c.load("m_drivers_logitech_bolt",super::m_drivers_logitech_bolt::init,"hasHidppShortCollection")?,U,&[v_device_66.get()])?;if !c.truth(left){c.call(c.load("m_drivers_logitech_bolt",super::m_drivers_logitech_bolt::init,"hasHidppLongCollection")?,U,&[v_device_66.get()])?}else{left}};if !c.truth(left){c.call(c.load("m_drivers_logitech_bolt",super::m_drivers_logitech_bolt::init,"hasHidppBluetoothCollection")?,U,&[v_device_66.get()])?}else{left}});
}
Ok(U)
}
// LogitechHidppClient_supportScore @ 455
fn v_LogitechHidppClient_supportScore_67(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_68=Cell::new(U);
store(&v_device_68,arg(args,0));
{

return Ok(c.call(c.load("m_drivers_logitech_bolt",super::m_drivers_logitech_bolt::init,"boltSupportScore")?,U,&[v_device_68.get(),c.method(this,S("isSupported"),&[v_device_68.get()])?])?);
}
Ok(U)
}
// LogitechHidppClient_collapseBoltPeers @ 459
fn v_LogitechHidppClient_collapseBoltPeers_69(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_devices_70=Cell::new(U);
store(&v_devices_70,arg(args,0));
{

return Ok(c.call(c.load("m_drivers_logitech_bolt",super::m_drivers_logitech_bolt::init,"collapseBoltPeers")?,U,&[v_devices_70.get()])?);
}
Ok(U)
}
// LogitechHidppClient_isKnownReceiver @ 463
fn v_LogitechHidppClient_isKnownReceiver_71(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_72=Cell::new(U);
store(&v_device_72,arg(args,0));
{

return Ok({let left=B(c.eq(c.get(v_device_72.get(),S("vendorId"))?,c.load("m_drivers_logitech_hidpp",super::m_drivers_logitech_hidpp::init,"LOGITECH_VENDOR_ID")?));if c.truth(left){{let left=c.method(c.load("m_drivers_logitech_hidpp",super::m_drivers_logitech_hidpp::init,"KNOWN_RECEIVER_PRODUCT_IDS")?,S("has"),&[c.get(v_device_72.get(),S("productId"))?])?;if !c.truth(left){c.call(c.load("m_logitech_index",super::m_logitech_index::init,"isDirectConnectProduct")?,U,&[c.get(v_device_72.get(),S("productId"))?])?}else{left}}}else{left}});
}
Ok(U)
}
// callback @ 478
fn v_callback_78(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_left_79=Cell::new(U);
let v_right_80=Cell::new(U);
store(&v_left_79,arg(args,0));
store(&v_right_80,arg(args,1));
Ok(D(c.num(c.method(this,S("supportScore"),&[v_right_80.get()])?)-c.num(c.method(this,S("supportScore"),&[v_left_79.get()])?)))
}
// callback @ 477
fn v_callback_81(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_82=Cell::new(U);
store(&v_device_82,arg(args,0));
Ok(c.method(this,S("isSupported"),&[v_device_82.get()])?)
}
// LogitechHidppClient_requestReceiver @ 467
fn v_LogitechHidppClient_requestReceiver_73(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_devices_74=Cell::new(U);
let v_ranked_75=Cell::new(U);
let v_device_76=Cell::new(U);
if c.truth(B(!c.truth(c.get(c.global("navigator"),S("hid"))?))){{

return Err(c.new_(c.global("Error"),&[S("WebHID is unavailable. Use Chrome or Edge on desktop.")])?);
}}
store(&v_devices_74,c.wait(c.method(c.get(c.global("navigator"),S("hid"))?,S("requestDevice"),&[c.obj(&[(S("filters"),c.list(&{let mut v_v_77=Vec::new();v_v_77.extend(c.items(c.load("m_drivers_vendors",super::m_drivers_vendors::init,"LOGITECH_RECEIVER_FILTERS")?)?);v_v_77.extend(c.items(c.load("m_drivers_vendors",super::m_drivers_vendors::init,"LOGITECH_BLUETOOTH_FILTERS")?)?);v_v_77}))])])?)?);
store(&v_ranked_75,c.method(c.method(c.list(&{let mut v_v_83=Vec::new();v_v_83.extend(c.items(v_devices_74.get())?);v_v_83}),S("filter"),&[c.func(v_callback_81,false,Some(this),&[])])?,S("sort"),&[c.func(v_callback_78,false,Some(this),&[])])?);
store(&v_device_76,c.get(v_ranked_75.get(),D(0.0))?);
return Ok({if c.truth(v_device_76.get()){c.new_(c.load("m_drivers_logitech_hidpp",super::m_drivers_logitech_hidpp::init,"LogitechHidppClient")?,&[v_device_76.get()])?}else{Null}});
}
Ok(U)
}
// callback @ 486
fn v_callback_88(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_candidate_89=Cell::new(U);
store(&v_candidate_89,arg(args,0));
Ok(c.method(this,S("isSupported"),&[v_candidate_89.get()])?)
}
// callback @ 487
fn v_callback_90(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_left_91=Cell::new(U);
let v_right_92=Cell::new(U);
store(&v_left_91,arg(args,0));
store(&v_right_92,arg(args,1));
Ok(D(c.num(c.method(this,S("supportScore"),&[v_right_92.get()])?)-c.num(c.method(this,S("supportScore"),&[v_left_91.get()])?)))
}
// LogitechHidppClient_reconnectAuthorizedReceiver @ 482
fn v_LogitechHidppClient_reconnectAuthorizedReceiver_84(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_devices_85=Cell::new(U);
let v_ranked_86=Cell::new(U);
let v_device_87=Cell::new(U);
if c.truth(B(!c.truth(c.get(c.global("navigator"),S("hid"))?))){{

return Ok(Null);
}}
store(&v_devices_85,c.method(this,S("collapseBoltPeers"),&[c.method(c.wait(c.method(c.get(c.global("navigator"),S("hid"))?,S("getDevices"),&[])?)?,S("filter"),&[c.func(v_callback_88,false,Some(this),&[])])?])?);
store(&v_ranked_86,c.method(c.list(&{let mut v_v_93=Vec::new();v_v_93.extend(c.items(v_devices_85.get())?);v_v_93}),S("sort"),&[c.func(v_callback_90,false,Some(this),&[])])?);
store(&v_device_87,c.get(v_ranked_86.get(),D(0.0))?);
return Ok({if c.truth(v_device_87.get()){c.new_(c.load("m_drivers_logitech_hidpp",super::m_drivers_logitech_hidpp::init,"LogitechHidppClient")?,&[v_device_87.get()])?}else{Null}});
}
Ok(U)
}
// callback @ 575
fn v_callback_142(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(c.list(&[]))
}
// callback @ 576
fn v_callback_143(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(Null)
}
// callback @ 577
fn v_callback_144(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(Null)
}
// callback @ 578
fn v_callback_145(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(c.obj(&[(S("index"),D(0.0)),
(S("version"),D(0.0))]))
}
// callback @ 588
fn v_callback_146(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(Null)
}
// callback @ 587
fn v_callback_147(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_reply_148=Cell::new(U);
store(&v_reply_148,arg(args,0));
Ok(c.call(c.load("m_drivers_logitech_onboard_profiles",super::m_drivers_logitech_onboard_profiles::init,"describeProfileFormat")?,U,&[c.get(c.call(c.load("m_drivers_logitech_onboard_profiles",super::m_drivers_logitech_onboard_profiles::init,"parseProfilesInfo")?,U,&[v_reply_148.get()])?,S("profileFormatId"))?])?)
}
// callback @ 620
fn v_callback_156(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_zone_157=Cell::new(U);
store(&v_zone_157,arg(args,0));
Ok(B(!c.eq(v_zone_157.get(),Null)))
}
// callback @ 631
fn v_callback_159(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_connectionRateCeiling_139=caps[0];
let v_rate_160=Cell::new(U);
store(&v_rate_160,arg(args,0));
Ok(B(c.cmp(v_rate_160.get(),c.val(v_connectionRateCeiling_139))<=0.0))
}
// LogitechHidppClient_readStatus @ 491
fn v_LogitechHidppClient_readStatus_94(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_nameFeature_95=Cell::new(U);
let v_firmwareFeature_96=Cell::new(U);
let v_batteryFeature_97=Cell::new(U);
let v_batteryStatusFeature_98=Cell::new(U);
let v_batteryVoltageFeature_99=Cell::new(U);
let v_adcMeasurementFeature_100=Cell::new(U);
let v_dpiFeature_101=Cell::new(U);
let v_reportRateFeature_102=Cell::new(U);
let v_profilesFeature_103=Cell::new(U);
let v_analogButtonsFeature_104=Cell::new(U);
let v_name_105=Cell::new(U);
let v_identity_106=Cell::new(U);
let v_battery_107=Cell::new(U);
let v_dpiState_108=Cell::new(U);
let v_dpiCapabilities_109=Cell::new(U);
let v_supportsSeparateDpiAxes_110=Cell::new(U);
let v_supportedPollingRates_111=Cell::new(U);
let v_pollingRateHz_112=Cell::new(U);
let v_profileState_113=Cell::new(U);
let v_firmware_114=Cell::new(U);
let v_analogButtonTuning_115=Cell::new(U);
let v_haptics_116=Cell::new(U);
let v_forceButtons_117=Cell::new(U);
let v_pointerSpeed_118=Cell::new(U);
let v_standaloneAngleSnapping_119=Cell::new(U);
let v_persistentButtonsFeature_120=Cell::new(U);
let v_friendly_121=Cell::new(U);
let v_hosts_122=Cell::new(U);
let v_wheel_123=Cell::new(U);
let v_modeStatusFeature_124=Cell::new(U);
let v_modeStatus_125=Cell::new(U);
let v_onboardProfileFormat_126=Cell::new(U);
let v_wired_127=Cell::new(U);
let v_profileRateWritable_128=Cell::new(U);
let v_liftOffDistance_129=Cell::new(U);
let v_hasLiveLiftOffControl_130=Cell::new(U);
let v_rgbFeature_131=Cell::new(U);
let v_colorLedFeature_132=Cell::new(U);
let v_effectZones_133=Cell::new(U);
let v_perLedFeature_134=Cell::new(U);
let v_perLedZones_135=Cell::new(U);
let v_lightingZones_136=Cell::new(U);
let v_lighting_137=Cell::new(U);
let v_rateLimits_138=Cell::new(U);
let v_connectionRateCeiling_139=c.slot(U);
let v_effectiveSupportedPollingRates_140=Cell::new(U);
let _=c.wait(c.method(this,S("open"),&[])?)?;
let _=c.wait(c.method(this,S("resolveDeviceIndex"),&[])?)?;
store(&v_nameFeature_95,c.wait(c.method(this,S("getFeature"),&[c.get(c.load("m_drivers_logitech_hidpp",super::m_drivers_logitech_hidpp::init,"FEATURE")?,S("deviceName"))?])?)?);
store(&v_firmwareFeature_96,c.wait(c.method(this,S("getFeature"),&[c.get(c.load("m_drivers_logitech_hidpp",super::m_drivers_logitech_hidpp::init,"FEATURE")?,S("firmware"))?])?)?);
store(&v_batteryFeature_97,c.wait(c.method(this,S("getFeature"),&[c.get(c.load("m_drivers_logitech_hidpp",super::m_drivers_logitech_hidpp::init,"FEATURE")?,S("unifiedBattery"))?])?)?);
store(&v_batteryStatusFeature_98,c.wait(c.method(this,S("getFeature"),&[c.get(c.load("m_drivers_logitech_hidpp",super::m_drivers_logitech_hidpp::init,"FEATURE")?,S("batteryStatus"))?])?)?);
store(&v_batteryVoltageFeature_99,c.wait(c.method(this,S("getFeature"),&[c.get(c.load("m_drivers_logitech_hidpp",super::m_drivers_logitech_hidpp::init,"FEATURE")?,S("batteryVoltage"))?])?)?);
store(&v_adcMeasurementFeature_100,c.wait(c.method(this,S("getFeature"),&[c.get(c.load("m_drivers_logitech_hidpp",super::m_drivers_logitech_hidpp::init,"FEATURE")?,S("adcMeasurement"))?])?)?);
store(&v_dpiFeature_101,c.wait(c.method(this,S("resolveDpiFeature"),&[])?)?);
if c.truth(B(!c.truth(c.get(v_dpiFeature_101.get(),S("index"))?))){{
let v_sensorless_141=Cell::new(U);
store(&v_sensorless_141,c.get(this,S("resolvedDeviceIndex"))?);
let _={let obj=this;let key=S("resolvedDeviceIndex");c.set(obj,key,Null)?};
let _=c.wait(c.method(this,S("resolveDeviceIndex"),&[{if c.truth(B(c.eq(v_sensorless_141.get(),Null))){U}else{c.new_(c.global("Set"),&[c.list(&[v_sensorless_141.get()])])?}},B(!c.eq(v_sensorless_141.get(),Null))])?)?;
return Ok(c.method(this,S("readStatus"),&[])?);
}}
store(&v_reportRateFeature_102,c.wait(c.method(this,S("resolveReportRateFeature"),&[])?)?);
store(&v_profilesFeature_103,c.wait(c.method(this,S("getFeature"),&[c.get(c.load("m_drivers_logitech_hidpp",super::m_drivers_logitech_hidpp::init,"FEATURE")?,S("onboardProfiles"))?])?)?);
store(&v_analogButtonsFeature_104,c.wait(c.method(this,S("getFeature"),&[c.get(c.load("m_drivers_logitech_hidpp",super::m_drivers_logitech_hidpp::init,"FEATURE")?,S("analogButtons"))?])?)?);
store(&v_name_105,c.wait(c.method(this,S("readName"),&[c.get(v_nameFeature_95.get(),S("index"))?])?)?);
store(&v_identity_106,c.wait(c.method(this,S("readIdentity"),&[c.get(v_firmwareFeature_96.get(),S("index"))?])?)?);
let _={let obj=this;let key=S("wiredConnection");c.set(obj,key,c.call(c.load("m_drivers_logitech_hidpp",super::m_drivers_logitech_hidpp::init,"isWiredHidppConnection")?,U,&[c.get(c.get(this,S("device"))?,S("productId"))?,c.get(v_identity_106.get(),S("transportIds"))?,c.get(this,S("isDirectConnect"))?])?)?};
let _={let obj=this;let key=S("usbTransportId");c.set(obj,key,{let left=c.get(c.get(v_identity_106.get(),S("transportIds"))?,S("USB"))?;if left.nil(){Null}else{left}})?};
let _={let obj=this;let key=S("linkIdentityRead");c.set(obj,key,B(true))?};
store(&v_battery_107,{if c.truth(c.get(v_batteryFeature_97.get(),S("index"))?){c.wait(c.method(this,S("readBattery"),&[c.get(v_batteryFeature_97.get(),S("index"))?])?)?}else{{if c.truth(c.get(v_batteryStatusFeature_98.get(),S("index"))?){c.wait(c.method(this,S("readBatteryLevelStatus"),&[c.get(v_batteryStatusFeature_98.get(),S("index"))?])?)?}else{{if c.truth(c.get(v_batteryVoltageFeature_99.get(),S("index"))?){c.wait(c.method(this,S("readBatteryVoltage"),&[c.get(v_batteryVoltageFeature_99.get(),S("index"))?])?)?}else{{if c.truth(c.get(v_adcMeasurementFeature_100.get(),S("index"))?){c.wait(c.method(this,S("readAdcMeasurement"),&[c.get(v_adcMeasurementFeature_100.get(),S("index"))?])?)?}else{c.obj(&[(S("percent"),Null),
(S("state"),S("Unknown")),
(S("voltageMv"),Null)])}}}}}}}});
if c.truth({let left=c.get(v_batteryVoltageFeature_99.get(),S("index"))?;if c.truth(left){B(c.eq(c.get(v_battery_107.get(),S("voltageMv"))?,U))}else{left}}){{

let _={let obj=v_battery_107.get();let key=S("voltageMv");c.set(obj,key,c.get(c.wait(c.method(this,S("readBatteryVoltage"),&[c.get(v_batteryVoltageFeature_99.get(),S("index"))?])?)?,S("voltageMv"))?)?};
}}else{if c.truth({let left=c.get(v_adcMeasurementFeature_100.get(),S("index"))?;if c.truth(left){B(c.eq(c.get(v_battery_107.get(),S("voltageMv"))?,U))}else{left}}){{

let _={let obj=v_battery_107.get();let key=S("voltageMv");c.set(obj,key,c.get(c.wait(c.method(this,S("readAdcMeasurement"),&[c.get(v_adcMeasurementFeature_100.get(),S("index"))?])?)?,S("voltageMv"))?)?};
}}}
store(&v_dpiState_108,{if c.truth(c.get(v_dpiFeature_101.get(),S("legacy"))?){c.wait(c.method(this,S("readLegacyDpi"),&[c.get(v_dpiFeature_101.get(),S("index"))?])?)?}else{c.wait(c.method(this,S("readDpi"),&[c.get(v_dpiFeature_101.get(),S("index"))?])?)?}});
store(&v_dpiCapabilities_109,{if c.truth(c.get(v_dpiFeature_101.get(),S("legacy"))?){c.obj(&[(S("separateAxes"),B(false)),
(S("liftOff"),B(false))])}else{c.wait(c.method(this,S("readDpiCapabilities"),&[c.get(v_dpiFeature_101.get(),S("index"))?])?)?}});
store(&v_supportsSeparateDpiAxes_110,c.get(v_dpiCapabilities_109.get(),S("separateAxes"))?);
store(&v_supportedPollingRates_111,{if c.truth(c.get(v_reportRateFeature_102.get(),S("index"))?){{if c.truth(c.get(v_reportRateFeature_102.get(),S("legacy"))?){c.wait(c.method(this,S("readLegacyReportRates"),&[c.get(v_reportRateFeature_102.get(),S("index"))?])?)?}else{c.wait(c.method(this,S("readSupportedPollingRates"),&[c.get(v_reportRateFeature_102.get(),S("index"))?])?)?}}}else{c.list(&[])}});
store(&v_pollingRateHz_112,{if c.truth(c.get(v_reportRateFeature_102.get(),S("index"))?){{if c.truth(c.get(v_reportRateFeature_102.get(),S("legacy"))?){c.wait(c.method(this,S("readLegacyReportRate"),&[c.get(v_reportRateFeature_102.get(),S("index"))?])?)?}else{c.wait(c.method(this,S("readPollingRate"),&[c.get(v_reportRateFeature_102.get(),S("index"))?])?)?}}}else{D(0.0)}});
store(&v_profileState_113,c.wait(c.method(this,S("readProfileState"),&[c.get(v_profilesFeature_103.get(),S("index"))?])?)?);
let _={let obj=this;let key=S("rgbOriginalMode");c.set(obj,key,c.get(v_profileState_113.get(),S("deviceMode"))?)?};
store(&v_firmware_114,c.wait(c.method(this,S("readFirmware"),&[c.get(v_firmwareFeature_96.get(),S("index"))?])?)?);
store(&v_analogButtonTuning_115,{if c.truth(c.get(v_analogButtonsFeature_104.get(),S("index"))?){c.wait(c.method(this,S("readAnalogButtonTuning"),&[c.get(v_analogButtonsFeature_104.get(),S("index"))?])?)?}else{U}});
store(&v_haptics_116,c.wait(c.method(this,S("readHapticConfig"),&[])?)?);
store(&v_forceButtons_117,c.wait(c.method(c.method(this,S("readForceButtons"),&[])?,S("catch"),&[c.func(v_callback_142,false,Some(this),&[])])?)?);
store(&v_pointerSpeed_118,c.wait(c.method(c.method(this,S("readPointerSpeed"),&[])?,S("catch"),&[c.func(v_callback_143,false,Some(this),&[])])?)?);
store(&v_standaloneAngleSnapping_119,c.wait(c.method(c.method(this,S("readAngleSnapping"),&[])?,S("catch"),&[c.func(v_callback_144,false,Some(this),&[])])?)?);
store(&v_persistentButtonsFeature_120,c.wait(c.method(c.method(this,S("getFeature"),&[c.get(c.load("m_drivers_logitech_hidpp",super::m_drivers_logitech_hidpp::init,"FEATURE")?,S("persistentRemappableAction"))?])?,S("catch"),&[c.func(v_callback_145,false,Some(this),&[])])?)?);
store(&v_friendly_121,c.wait(c.method(this,S("readFriendlyName"),&[])?)?);
store(&v_hosts_122,c.wait(c.method(this,S("readHostState"),&[])?)?);
store(&v_wheel_123,c.wait(c.method(this,S("readWheelState"),&[])?)?);
store(&v_modeStatusFeature_124,c.wait(c.method(this,S("getFeature"),&[c.get(c.load("m_drivers_logitech_hidpp",super::m_drivers_logitech_hidpp::init,"FEATURE")?,S("modeStatus"))?])?)?);
store(&v_modeStatus_125,{if c.truth(c.get(v_modeStatusFeature_124.get(),S("index"))?){c.wait(c.method(this,S("readModeStatus"),&[c.get(v_modeStatusFeature_124.get(),S("index"))?])?)?}else{Null}});
store(&v_onboardProfileFormat_126,{if c.truth(c.get(v_profilesFeature_103.get(),S("index"))?){c.wait(c.method(c.method(c.method(this,S("request"),&[c.get(v_profilesFeature_103.get(),S("index"))?,c.get(c.load("m_drivers_logitech_onboard_profiles",super::m_drivers_logitech_onboard_profiles::init,"PROFILE_FN")?,S("getInfo"))?])?,S("then"),&[c.func(v_callback_147,false,Some(this),&[])])?,S("catch"),&[c.func(v_callback_146,false,Some(this),&[])])?)?}else{Null}});
let _={let obj=this;let key=S("profileFormatId");c.set(obj,key,{let left='v_opt_149: {c.get({let optional=v_onboardProfileFormat_126.get();if optional.nil(){break 'v_opt_149 U;}optional},S("id"))?};if left.nil(){Null}else{left}})?};
let _={let obj=this;let key=S("lodCapabilities");c.set(obj,key,c.call(c.load("m_drivers_logitech_onboard_profiles",super::m_drivers_logitech_onboard_profiles::init,"capabilitiesForFormat")?,U,&['v_opt_150: {c.get({let optional=v_onboardProfileFormat_126.get();if optional.nil(){break 'v_opt_150 U;}optional},S("id"))?}])?)?};
if c.truth({let left=c.get(v_dpiCapabilities_109.get(),S("liftOff"))?;if c.truth(left){B(!c.truth(c.method(c.list(&[D(7.0),D(8.0)]),S("includes"),&[{let left='v_opt_151: {c.get({let optional=v_onboardProfileFormat_126.get();if optional.nil(){break 'v_opt_151 U;}optional},S("id"))?};if left.nil(){D(-c.num(D(1.0)))}else{left}}])?))}else{left}}){{

let _={let obj=this;let key=S("lodCapabilities");c.set(obj,key,{let v_obj_152=c.obj(&[]);c.copy(v_obj_152,c.get(this,S("lodCapabilities"))?)?;
c.set(v_obj_152,S("supportedLods"),c.list(&[S("Low"),S("Medium"),S("High")]))?;
c.set(v_obj_152,S("lodEncoding"),c.obj(&[(S("Low"),D(0.0)),
(S("Medium"),D(1.0)),
(S("High"),D(2.0))]))?;v_obj_152})?};
}}
let _={let obj=this;let key=S("supportedLods");c.set(obj,key,c.list(&{let mut v_v_153=Vec::new();v_v_153.extend(c.items(c.get(c.get(this,S("lodCapabilities"))?,S("supportedLods"))?)?);v_v_153}))?};
store(&v_wired_127,c.get(this,S("wiredConnection"))?);
let _={let obj=this;let key=S("lodCapabilities");c.set(obj,key,{let v_obj_154=c.obj(&[]);c.copy(v_obj_154,c.get(this,S("lodCapabilities"))?)?;
c.set(v_obj_154,S("reportRates"),c.call(c.load("m_drivers_logitech_onboard_profiles",super::m_drivers_logitech_onboard_profiles::init,"reportRateCapabilitiesFor")?,U,&['v_opt_155: {c.get({let optional=v_onboardProfileFormat_126.get();if optional.nil(){break 'v_opt_155 U;}optional},S("id"))?},c.get(this,S("usbTransportId"))?])?)?;v_obj_154})?};
store(&v_profileRateWritable_128,{let left={let left=c.get(this,S("isDirectConnect"))?;if c.truth(left){c.call(c.load("m_drivers_logitech_onboard_profiles",super::m_drivers_logitech_onboard_profiles::init,"isProfileWritable")?,U,&[c.get(this,S("profileFormatId"))?])?}else{left}};if c.truth(left){B(!c.eq(c.get(c.call(c.load("m_drivers_logitech_onboard_profiles",super::m_drivers_logitech_onboard_profiles::init,"capabilitiesForFormat")?,U,&[c.get(this,S("profileFormatId"))?])?,S("reportRates"))?,Null))}else{left}});
store(&v_liftOffDistance_129,c.call(c.load("m_drivers_logitech_onboard_profiles",super::m_drivers_logitech_onboard_profiles::init,"decodeLiftOffLevel")?,U,&[c.get(v_dpiState_108.get(),S("lod"))?,c.get(this,S("lodCapabilities"))?])?);
store(&v_hasLiveLiftOffControl_130,{let left=B(!c.truth(c.get(v_dpiFeature_101.get(),S("legacy"))?));if c.truth(left){c.get(v_dpiCapabilities_109.get(),S("liftOff"))?}else{left}});
store(&v_rgbFeature_131,c.wait(c.method(this,S("getFeature"),&[c.get(c.load("m_drivers_logitech_hidpp",super::m_drivers_logitech_hidpp::init,"FEATURE")?,S("rgbEffects"))?])?)?);
store(&v_colorLedFeature_132,c.wait(c.method(this,S("getFeature"),&[c.get(c.load("m_drivers_logitech_hidpp",super::m_drivers_logitech_hidpp::init,"FEATURE")?,S("colorLedEffects"))?])?)?);
store(&v_effectZones_133,{if c.truth(c.get(v_rgbFeature_131.get(),S("index"))?){c.method(c.list(&[c.wait(c.method(this,S("readRgbLighting"),&[c.get(v_rgbFeature_131.get(),S("index"))?])?)?]),S("filter"),&[c.func(v_callback_156,false,Some(this),&[])])?}else{{if c.truth(c.get(v_colorLedFeature_132.get(),S("index"))?){c.wait(c.method(this,S("readColorLedLighting"),&[c.get(v_colorLedFeature_132.get(),S("index"))?])?)?}else{c.list(&[])}}}});
store(&v_perLedFeature_134,c.wait(c.method(this,S("getFeature"),&[c.get(c.load("m_drivers_logitech_hidpp",super::m_drivers_logitech_hidpp::init,"FEATURE")?,S("perKeyLightingV2"))?])?)?);
store(&v_perLedZones_135,{if c.truth(c.get(v_perLedFeature_134.get(),S("index"))?){c.wait(c.method(this,S("readPerLedLighting"),&[c.get(v_perLedFeature_134.get(),S("index"))?,v_name_105.get()])?)?}else{c.list(&[])}});
store(&v_lightingZones_136,c.list(&{let mut v_v_158=Vec::new();v_v_158.extend(c.items(v_effectZones_133.get())?);v_v_158.extend(c.items(v_perLedZones_135.get())?);v_v_158}));
store(&v_lighting_137,{let left=c.get(v_lightingZones_136.get(),D(0.0))?;if left.nil(){Null}else{left}});
store(&v_rateLimits_138,c.get(c.get(this,S("lodCapabilities"))?,S("reportRates"))?);
c.assign(v_connectionRateCeiling_139,{if c.truth(v_rateLimits_138.get()){{if c.truth(v_wired_127.get()){c.get(v_rateLimits_138.get(),S("wiredMaxHz"))?}else{c.get(v_rateLimits_138.get(),S("wirelessMaxHz"))?}}}else{Null}});
store(&v_effectiveSupportedPollingRates_140,{if c.truth(c.val(v_connectionRateCeiling_139)){c.method(v_supportedPollingRates_111.get(),S("filter"),&[c.func(v_callback_159,false,Some(this),&[v_connectionRateCeiling_139])])?}else{v_supportedPollingRates_111.get()}});
return Ok({let v_obj_161=c.obj(&[]);c.set(v_obj_161,S("brand"),S("Logitech"))?;
c.set(v_obj_161,S("name"),v_name_105.get())?;
c.set(v_obj_161,S("ui"),c.obj(&[(S("family"),S("logitech-hidpp")),
(S("lodRequiresSurface"),B(true)),
(S("pollingReadOnly"),{if c.truth({let left=B(!c.truth(c.get(v_reportRateFeature_102.get(),S("index"))?));if !c.truth(left){{let left=c.get(this,S("isDirectConnect"))?;if c.truth(left){B(!c.truth(v_profileRateWritable_128.get()))}else{left}}}else{left}}){B(true)}else{U}}),
(S("pollingNote"),{if c.truth(c.get(this,S("isDirectConnect"))?){{if c.truth(v_profileRateWritable_128.get()){S("Stored in this mouse's onboard profile — OpenMouse writes it there.")}else{S("This mouse stores its polling rate in the onboard profile, so OpenMouse reads it without changing it.")}}}else{{if c.truth(B(!c.truth(c.get(v_reportRateFeature_102.get(),S("index"))?))){S("This mouse does not expose a HID++ polling-rate control.")}else{U}}}}),
(S("hideUnsupportedPollingRates"),{if c.truth(B(!c.truth(c.get(v_reportRateFeature_102.get(),S("index"))?))){B(true)}else{U}})]))?;
c.set(v_obj_161,S("batteryPercent"),c.get(v_battery_107.get(),S("percent"))?)?;
c.set(v_obj_161,S("batteryVoltageMv"),{let left=c.get(v_battery_107.get(),S("voltageMv"))?;if left.nil(){Null}else{left}})?;
c.set(v_obj_161,S("batteryState"),c.get(v_battery_107.get(),S("state"))?)?;
c.set(v_obj_161,S("dpi"),c.get(v_dpiState_108.get(),S("dpi"))?)?;
c.set(v_obj_161,S("dpiY"),c.get(v_dpiState_108.get(),S("dpiY"))?)?;
c.set(v_obj_161,S("supportsSeparateDpiAxes"),v_supportsSeparateDpiAxes_110.get())?;
c.set(v_obj_161,S("analogButtonTuning"),v_analogButtonTuning_115.get())?;
c.set(v_obj_161,S("liftOffDistance"),v_liftOffDistance_129.get())?;
c.set(v_obj_161,S("onboardProfileFormat"),v_onboardProfileFormat_126.get())?;
c.copy(v_obj_161,v_wheel_123.get())?;
c.set(v_obj_161,S("friendlyName"),{let left='v_opt_162: {c.get({let optional=v_friendly_121.get();if optional.nil(){break 'v_opt_162 U;}optional},S("name"))?};if left.nil(){Null}else{left}})?;
c.set(v_obj_161,S("friendlyNameMaxLength"),{let left='v_opt_163: {c.get({let optional=v_friendly_121.get();if optional.nil(){break 'v_opt_163 U;}optional},S("maxLength"))?};if left.nil(){Null}else{left}})?;
c.set(v_obj_161,S("hostCount"),{let left='v_opt_164: {c.get(c.get({let optional=v_hosts_122.get();if optional.nil(){break 'v_opt_164 U;}optional},S("info"))?,S("hostCount"))?};if left.nil(){Null}else{left}})?;
c.set(v_obj_161,S("currentHost"),{let left='v_opt_165: {c.get(c.get({let optional=v_hosts_122.get();if optional.nil(){break 'v_opt_165 U;}optional},S("info"))?,S("currentHost"))?};if left.nil(){Null}else{left}})?;
c.set(v_obj_161,S("hostSlotsPaired"),{let left='v_opt_166: {c.get({let optional=v_hosts_122.get();if optional.nil(){break 'v_opt_166 U;}optional},S("paired"))?};if left.nil(){Null}else{left}})?;
c.set(v_obj_161,S("hapticIntensity"),{let left='v_opt_167: {c.get({let optional=v_haptics_116.get();if optional.nil(){break 'v_opt_167 U;}optional},S("intensity"))?};if left.nil(){Null}else{left}})?;
c.set(v_obj_161,S("hapticEnabled"),{let left='v_opt_168: {c.get({let optional=v_haptics_116.get();if optional.nil(){break 'v_opt_168 U;}optional},S("enabled"))?};if left.nil(){Null}else{left}})?;
c.set(v_obj_161,S("hapticBatterySaving"),{let left='v_opt_169: {c.get({let optional=v_haptics_116.get();if optional.nil(){break 'v_opt_169 U;}optional},S("batterySaving"))?};if left.nil(){Null}else{left}})?;
c.copy(v_obj_161,{if c.truth(c.get(v_persistentButtonsFeature_120.get(),S("index"))?){c.obj(&[(S("logitechPersistentButtonsSupported"),B(true))])}else{c.obj(&[])}})?;
c.copy(v_obj_161,{if c.truth(c.get(v_forceButtons_117.get(),S("length"))?){c.obj(&[(S("logitechForceButtons"),v_forceButtons_117.get())])}else{c.obj(&[])}})?;
c.copy(v_obj_161,{if c.truth(B(!c.eq(v_pointerSpeed_118.get(),Null))){c.obj(&[(S("logitechPointerSpeed"),v_pointerSpeed_118.get())])}else{c.obj(&[])}})?;
c.copy(v_obj_161,{if c.truth(B(!c.eq(v_standaloneAngleSnapping_119.get(),Null))){c.obj(&[(S("angleSnapping"),v_standaloneAngleSnapping_119.get())])}else{c.obj(&[])}})?;
c.set(v_obj_161,S("gamingSurfaceMode"),{if c.truth({let left={let left=B(c.eq(v_modeStatus_125.get(),Null));if !c.truth(left){B(!c.truth(v_hasLiveLiftOffControl_130.get()))}else{left}};if !c.truth(left){c.call(c.load("m_drivers_logitech_hidpp",super::m_drivers_logitech_hidpp::init,"isPowerOnlyModeStatus")?,U,&[c.get(v_identity_106.get(),S("modelId"))?])?}else{left}}){Null}else{c.call(c.load("m_drivers_logitech_mode_status",super::m_drivers_logitech_mode_status::init,"decodeModeStatus")?,U,&[v_modeStatus_125.get(),c.get(c.load("m_drivers_logitech_mode_status",super::m_drivers_logitech_mode_status::init,"MODE_STATUS")?,S("gamingSurface"))?])?}})?;
c.set(v_obj_161,S("lightforceSwitchMode"),{if c.truth({let left=B(c.eq(v_modeStatus_125.get(),Null));if !c.truth(left){B(!c.truth(c.call(c.load("m_drivers_logitech_hidpp",super::m_drivers_logitech_hidpp::init,"hasLightforceModeControl")?,U,&[c.get(v_identity_106.get(),S("modelId"))?,v_hasLiveLiftOffControl_130.get(),c.call(c.global("Boolean"),U,&[c.get(v_analogButtonsFeature_104.get(),S("index"))?])?])?))}else{left}}){Null}else{c.call(c.load("m_drivers_logitech_mode_status",super::m_drivers_logitech_mode_status::init,"decodeModeStatus")?,U,&[v_modeStatus_125.get(),c.get(c.load("m_drivers_logitech_mode_status",super::m_drivers_logitech_mode_status::init,"MODE_STATUS")?,S("lightforce"))?])?}})?;
c.set(v_obj_161,S("lighting"),{let left=v_lighting_137.get();if left.nil(){U}else{left}})?;
c.set(v_obj_161,S("lightingZones"),{if c.truth(c.get(v_lightingZones_136.get(),S("length"))?){v_lightingZones_136.get()}else{U}})?;
c.set(v_obj_161,S("pollingRateHz"),{if c.truth(c.val(v_connectionRateCeiling_139)){c.method(c.global("Math"),S("min"),&[v_pollingRateHz_112.get(),c.val(v_connectionRateCeiling_139)])?}else{v_pollingRateHz_112.get()}})?;
c.set(v_obj_161,S("supportedPollingRates"),v_effectiveSupportedPollingRates_140.get())?;
c.set(v_obj_161,S("supportedLiftOffDistances"),{if c.truth(v_hasLiveLiftOffControl_130.get()){c.get(this,S("supportedLods"))?}else{c.list(&[])}})?;
c.set(v_obj_161,S("connectionType"),{if c.truth(v_wired_127.get()){S("Wired")}else{S("Wireless")}})?;
c.set(v_obj_161,S("connectionDetail"),c.call(c.load("m_drivers_logitech_hidpp",super::m_drivers_logitech_hidpp::init,"connectionDetailFor")?,U,&[c.obj(&[(S("wired"),v_wired_127.get()),
(S("directConnect"),c.get(this,S("isDirectConnect"))?),
(S("bluetoothPage"),c.get(this,S("isBluetooth"))?),
(S("knownUsbProduct"),{let left=c.method(c.load("m_drivers_logitech_hidpp",super::m_drivers_logitech_hidpp::init,"KNOWN_RECEIVER_PRODUCT_IDS")?,S("has"),&[c.get(c.get(this,S("device"))?,S("productId"))?])?;if !c.truth(left){c.call(c.load("m_logitech_index",super::m_logitech_index::init,"isDirectConnectProduct")?,U,&[c.get(c.get(this,S("device"))?,S("productId"))?])?}else{left}}),
(S("boltReceiver"),c.get(this,S("isBoltReceiver"))?)])])?)?;
c.set(v_obj_161,S("activeProfile"),c.get(v_profileState_113.get(),S("activeProfile"))?)?;
c.set(v_obj_161,S("deviceMode"),c.get(v_profileState_113.get(),S("deviceMode"))?)?;
c.set(v_obj_161,S("unitId"),c.get(v_identity_106.get(),S("unitId"))?)?;
c.set(v_obj_161,S("modelId"),c.get(v_identity_106.get(),S("modelId"))?)?;
c.set(v_obj_161,S("transportIds"),c.get(v_identity_106.get(),S("transportIds"))?)?;
c.set(v_obj_161,S("firmware"),v_firmware_114.get())?;v_obj_161});
}
Ok(U)
}
// callback @ 721
fn v_callback_172(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(c.obj(&[(S("index"),D(0.0)),
(S("version"),D(0.0))]))
}
// callback @ 723
fn v_callback_173(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(U)
}
// callback @ 725
fn v_callback_174(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(U)
}
// callback @ 731
fn v_callback_177(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(U)
}
// LogitechHidppClient_close @ 717
fn v_LogitechHidppClient_close_170(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

let _={let obj=this;let key=S("buttonListenerFeatureIndex");c.set(obj,key,Null)?};
let _={let obj=this;let key=S("reprogControlsFeatureIndex");c.set(obj,key,Null)?};
if c.truth(c.get(this,S("rgbClaimed"))?){{
let v_rgb_171=Cell::new(U);
store(&v_rgb_171,c.wait(c.method(c.method(this,S("getFeature"),&[c.get(c.load("m_drivers_logitech_hidpp",super::m_drivers_logitech_hidpp::init,"FEATURE")?,S("rgbEffects"))?])?,S("catch"),&[c.func(v_callback_172,false,Some(this),&[])])?)?);
if c.truth(c.get(v_rgb_171.get(),S("index"))?){let _=c.wait(c.method(c.method(this,S("request"),&[c.get(v_rgb_171.get(),S("index"))?,D(80.0),D(1.0),D(0.0),D(0.0)])?,S("catch"),&[c.func(v_callback_173,false,Some(this),&[])])?)?;}
if c.truth(B(c.eq(c.get(this,S("rgbOriginalMode"))?,S("Onboard")))){let _=c.wait(c.method(c.method(this,S("setOnboardMode"),&[S("Onboard")])?,S("catch"),&[c.func(v_callback_174,false,Some(this),&[])])?)?;}
let _={let obj=this;let key=S("rgbClaimed");c.set(obj,key,B(false))?};
}}
{'v_loop_175: for elem in c.items(c.get(this,S("listeningDevices"))?)?{c.step()?;let v_device_176=Cell::new(U);store(&v_device_176,elem);'v_loop_175_next: {{

let _=c.method(v_device_176.get(),S("removeEventListener"),&[S("inputreport"),c.get(this,S("onInputReport"))?])?;
if c.truth(c.get(v_device_176.get(),S("opened"))?){{

let _=c.wait(c.method(c.method(v_device_176.get(),S("close"),&[])?,S("catch"),&[c.func(v_callback_177,false,Some(this),&[])])?)?;
}}
}}}}
let _=c.method(c.get(this,S("listeningDevices"))?,S("clear"),&[])?;
let _={let obj=this;let key=S("ioDevice");c.set(obj,key,Null)?};
let _={let obj=this;let key=S("hostStateCache");c.set(obj,key,U)?};
let _={let obj=this;let key=S("controlInfoCache");c.set(obj,key,U)?};
let _={let obj=this;let key=S("friendlyNameCache");c.set(obj,key,U)?};
let _={let obj=this;let key=S("wheelCapabilityCache");c.set(obj,key,U)?};
let _={let obj=this;let key=S("rgbZone");c.set(obj,key,Null)?};
let _={let obj=this;let key=S("colorLedZones");c.set(obj,key,c.list(&[]))?};
let _={let obj=this;let key=S("rgbLighting");c.set(obj,key,Null)?};
}
Ok(U)
}
// callback @ 786
fn v_callback_191(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_lighting_179=caps[0];
let v_zone_192=Cell::new(U);
store(&v_zone_192,arg(args,0));
Ok(B(c.eq('v_opt_193: {c.get({let optional=c.call(c.load("m_drivers_logitech_rgb_effects",super::m_drivers_logitech_rgb_effects::init,"logitechColorLedLighting")?,U,&[v_zone_192.get()])?;if optional.nil(){break 'v_opt_193 U;}optional},S("zone"))?},c.get(c.val(v_lighting_179),S("zone"))?)))
}
// LogitechHidppClient_setLighting @ 746
fn v_LogitechHidppClient_setLighting_178(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_lighting_179=c.slot(U);
c.assign(v_lighting_179,arg(args,0));
{
let v_colorFeature_180=Cell::new(U);
let v_colorZone_181=Cell::new(U);
let v_feature_182=Cell::new(U);
let v_payload_183=Cell::new(U);
if c.truth(B(!c.eq(c.get(c.val(v_lighting_179),S("hardwareZoneId"))?,U))){{
let v_feature_184=Cell::new(U);
let v_effects_185=Cell::new(U);
let v_color_186=Cell::new(U);
let v_enabledColor_187=Cell::new(U);
store(&v_feature_184,c.wait(c.method(this,S("getFeature"),&[c.get(c.load("m_drivers_logitech_hidpp",super::m_drivers_logitech_hidpp::init,"FEATURE")?,S("perKeyLightingV2"))?])?)?);
if c.truth(B(!c.truth(c.get(v_feature_184.get(),S("index"))?))){return Err(c.new_(c.global("Error"),&[S("This mouse does not expose per-LED lighting controls.")])?);}
store(&v_effects_185,c.wait(c.method(this,S("getFeature"),&[c.get(c.load("m_drivers_logitech_hidpp",super::m_drivers_logitech_hidpp::init,"FEATURE")?,S("rgbEffects"))?])?)?);
if c.truth({let left=c.get(v_effects_185.get(),S("index"))?;if c.truth(left){B(!c.truth(c.get(this,S("rgbClaimed"))?))}else{left}}){{
let v_profiles_188=Cell::new(U);
store(&v_profiles_188,c.wait(c.method(this,S("getFeature"),&[c.get(c.load("m_drivers_logitech_hidpp",super::m_drivers_logitech_hidpp::init,"FEATURE")?,S("onboardProfiles"))?])?)?);
if c.truth(c.get(v_profiles_188.get(),S("index"))?){let _=c.wait(c.method(this,S("setOnboardMode"),&[S("Host")])?)?;}
let _=c.wait(c.method(this,S("request"),&[c.get(v_effects_185.get(),S("index"))?,D(80.0),D(1.0),D(3.0),D(4.0)])?)?;
if c.truth(B(!c.truth(c.get(this,S("rgbZone"))?))){let _=c.wait(c.method(this,S("readRgbLighting"),&[c.get(v_effects_185.get(),S("index"))?])?)?;}
let _=c.wait(c.method(this,S("requestLong"),&[c.get(v_effects_185.get(),S("index"))?,D(16.0),c.list(&[D(255.0),{let left='v_opt_189: {c.get(c.get({let optional=c.get(this,S("rgbZone"))?;if optional.nil(){break 'v_opt_189 U;}optional},S("effects"))?,S("length"))?};if left.nil(){D(0.0)}else{left}},D(0.0),D(0.0),D(0.0),D(0.0),D(0.0),D(0.0),D(0.0),D(0.0),D(0.0),D(0.0),D(1.0)])])?)?;
let _={let obj=this;let key=S("rgbClaimed");c.set(obj,key,B(true))?};
}}
store(&v_color_186,c.method(c.global("Number"),S("parseInt"),&[c.method({let left=c.get(c.val(v_lighting_179),S("color"))?;if left.nil(){S("#000000")}else{left}},S("slice"),&[D(1.0)])?,D(16.0)])?);
store(&v_enabledColor_187,{if c.truth(B(c.eq(c.get(c.val(v_lighting_179),S("mode"))?,S("Off")))){D(0.0)}else{v_color_186.get()}});
let _=c.wait(c.method(this,S("requestLong"),&[c.get(v_feature_184.get(),S("index"))?,D(16.0),c.list(&[c.get(c.val(v_lighting_179),S("hardwareZoneId"))?,D((c.int(D((c.int(v_enabledColor_187.get())>>(c.int(D(16.0))&31))as f64))&c.int(D(255.0)))as f64),D((c.int(D((c.int(v_enabledColor_187.get())>>(c.int(D(8.0))&31))as f64))&c.int(D(255.0)))as f64),D((c.int(v_enabledColor_187.get())&c.int(D(255.0)))as f64)])])?)?;
let _=c.wait(c.method(this,S("request"),&[c.get(v_feature_184.get(),S("index"))?,D(112.0),D(0.0)])?)?;
return Ok({let v_obj_190=c.obj(&[]);c.copy(v_obj_190,c.val(v_lighting_179))?;
c.set(v_obj_190,S("mode"),{if c.truth(B(c.eq(c.get(c.val(v_lighting_179),S("mode"))?,S("Off")))){S("Off")}else{S("Static")}})?;
c.set(v_obj_190,S("writeOnly"),B(true))?;v_obj_190});
}}
store(&v_colorFeature_180,c.wait(c.method(this,S("getFeature"),&[c.get(c.load("m_drivers_logitech_hidpp",super::m_drivers_logitech_hidpp::init,"FEATURE")?,S("colorLedEffects"))?])?)?);
if c.truth({let left={let left=c.get(v_colorFeature_180.get(),S("index"))?;if c.truth(left){B(c.eq(c.get(c.get(this,S("colorLedZones"))?,S("length"))?,D(0.0)))}else{left}};if c.truth(left){B(!c.truth(c.get(c.wait(c.method(this,S("getFeature"),&[c.get(c.load("m_drivers_logitech_hidpp",super::m_drivers_logitech_hidpp::init,"FEATURE")?,S("rgbEffects"))?])?)?,S("index"))?))}else{left}}){{

let _=c.wait(c.method(this,S("readColorLedLighting"),&[c.get(v_colorFeature_180.get(),S("index"))?])?)?;
}}
store(&v_colorZone_181,c.method(c.get(this,S("colorLedZones"))?,S("find"),&[c.func(v_callback_191,false,Some(this),&[v_lighting_179])])?);
if c.truth({let left=c.get(v_colorFeature_180.get(),S("index"))?;if c.truth(left){v_colorZone_181.get()}else{left}}){{
let v_payload_194=Cell::new(U);
store(&v_payload_194,c.call(c.load("m_drivers_logitech_rgb_effects",super::m_drivers_logitech_rgb_effects::init,"encodeLogitechColorLedEffect")?,U,&[v_colorZone_181.get(),c.val(v_lighting_179)])?);
if c.truth(B(!c.truth(v_payload_194.get()))){return Err(c.new_(c.global("Error"),&[S("That lighting effect was not advertised for this zone.")])?);}
let _=c.wait(c.method(this,S("requestLong"),&[c.get(v_colorFeature_180.get(),S("index"))?,D(48.0),v_payload_194.get()])?)?;
return Ok({let v_obj_195=c.obj(&[]);c.copy(v_obj_195,c.val(v_lighting_179))?;
c.set(v_obj_195,S("writeOnly"),B(!c.truth(c.get(v_colorZone_181.get(),S("readable"))?)))?;v_obj_195});
}}
store(&v_feature_182,c.wait(c.method(this,S("getFeature"),&[c.get(c.load("m_drivers_logitech_hidpp",super::m_drivers_logitech_hidpp::init,"FEATURE")?,S("rgbEffects"))?])?)?);
if c.truth(B(!c.truth(c.get(v_feature_182.get(),S("index"))?))){return Err(c.new_(c.global("Error"),&[S("This mouse does not expose RGB Effects controls.")])?);}
if c.truth(B(!c.truth(c.get(this,S("rgbZone"))?))){let _=c.wait(c.method(this,S("readRgbLighting"),&[c.get(v_feature_182.get(),S("index"))?])?)?;}
if c.truth({let left=B(!c.truth(c.get(this,S("rgbZone"))?));if !c.truth(left){B(!c.eq(c.get(c.val(v_lighting_179),S("zone"))?,'v_opt_196: {c.get({let optional=c.get(this,S("rgbLighting"))?;if optional.nil(){break 'v_opt_196 U;}optional},S("zone"))?}))}else{left}}){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("This mouse has no \""),c.get(c.val(v_lighting_179),S("zone"))?,S("\" lighting zone.")])])?);
}}
store(&v_payload_183,c.call(c.load("m_drivers_logitech_rgb_effects",super::m_drivers_logitech_rgb_effects::init,"encodeLogitechRgbEffect")?,U,&[c.get(this,S("rgbZone"))?,c.val(v_lighting_179)])?);
if c.truth(B(!c.truth(v_payload_183.get()))){return Err(c.new_(c.global("Error"),&[S("That RGB effect was not advertised by this mouse.")])?);}
if c.truth(B(!c.truth(c.get(this,S("rgbClaimed"))?))){{
let v_profiles_197=Cell::new(U);
store(&v_profiles_197,c.wait(c.method(this,S("getFeature"),&[c.get(c.load("m_drivers_logitech_hidpp",super::m_drivers_logitech_hidpp::init,"FEATURE")?,S("onboardProfiles"))?])?)?);
if c.truth(c.get(v_profiles_197.get(),S("index"))?){let _=c.wait(c.method(this,S("setOnboardMode"),&[S("Host")])?)?;}
let _=c.wait(c.method(this,S("request"),&[c.get(v_feature_182.get(),S("index"))?,D(80.0),D(1.0),D(3.0),D(4.0)])?)?;
let _={let obj=this;let key=S("rgbClaimed");c.set(obj,key,B(true))?};
}}
let _=c.wait(c.method(this,S("requestLong"),&[c.get(v_feature_182.get(),S("index"))?,D(16.0),v_payload_183.get()])?)?;
let _={let obj=this;let key=S("rgbLighting");c.set(obj,key,{let v_obj_198=c.obj(&[]);c.copy(v_obj_198,c.val(v_lighting_179))?;v_obj_198})?};
return Ok(c.get(this,S("rgbLighting"))?);
}
Ok(U)
}
// callback @ 826
fn v_callback_205(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(Null)
}
// callback @ 851
fn v_callback_216(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(Null)
}
// LogitechHidppClient_readColorLedLighting @ 817
fn v_LogitechHidppClient_readColorLedLighting_199(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_featureIndex_200=Cell::new(U);
store(&v_featureIndex_200,arg(args,0));
{
let v_info_201=Cell::new(U);
let v_count_202=Cell::new(U);
let v_readable_203=Cell::new(U);
let v_lighting_204=Cell::new(U);
store(&v_info_201,c.wait(c.method(c.method(this,S("request"),&[v_featureIndex_200.get(),D(0.0)])?,S("catch"),&[c.func(v_callback_205,false,Some(this),&[])])?)?);
if c.truth(B(!c.truth(v_info_201.get()))){return Ok(c.list(&[]));}
store(&v_count_202,c.method(c.global("Math"),S("min"),&[{let left=c.get(v_info_201.get(),D(3.0))?;if left.nil(){D(0.0)}else{left}},D(8.0)])?);
store(&v_readable_203,B(!c.eq(D((c.int(D((c.int(D((c.int({let left=c.get(v_info_201.get(),D(6.0))?;if left.nil(){D(0.0)}else{left}})<<(c.int(D(8.0))&31))as f64))|c.int({let left=c.get(v_info_201.get(),D(7.0))?;if left.nil(){D(0.0)}else{left}}))as f64))&c.int(D(1.0)))as f64),D(0.0))));
let _={let obj=this;let key=S("colorLedZones");c.set(obj,key,c.list(&[]))?};
store(&v_lighting_204,c.list(&[]));
{let v_index_207=Cell::new(U);store(&v_index_207,D(0.0));'v_loop_206: while c.truth(B(c.cmp(v_index_207.get(),v_count_202.get())<0.0)){c.step()?;'v_loop_206_next: {{
let v_zoneReply_208=Cell::new(U);
let v_zone_209=Cell::new(U);
let v_effectCount_210=Cell::new(U);
let v_current_211=Cell::new(U);
let v_mapped_212=Cell::new(U);
store(&v_zoneReply_208,c.wait(c.method(this,S("request"),&[v_featureIndex_200.get(),D(16.0),v_index_207.get(),D(255.0),D(0.0)])?)?);
store(&v_zone_209,c.obj(&[(S("index"),v_index_207.get()),
(S("location"),D((c.int(D((c.int({let left=c.get(v_zoneReply_208.get(),D(4.0))?;if left.nil(){D(0.0)}else{left}})<<(c.int(D(8.0))&31))as f64))|c.int({let left=c.get(v_zoneReply_208.get(),D(5.0))?;if left.nil(){D(0.0)}else{left}}))as f64)),
(S("readable"),v_readable_203.get()),
(S("effects"),c.list(&[]))]));
store(&v_effectCount_210,c.method(c.global("Math"),S("min"),&[{let left=c.get(v_zoneReply_208.get(),D(6.0))?;if left.nil(){D(0.0)}else{left}},D(32.0)])?);
{let v_effectIndex_214=Cell::new(U);store(&v_effectIndex_214,D(0.0));'v_loop_213: while c.truth(B(c.cmp(v_effectIndex_214.get(),v_effectCount_210.get())<0.0)){c.step()?;'v_loop_213_next: {{
let v_effect_215=Cell::new(U);
store(&v_effect_215,c.wait(c.method(this,S("request"),&[v_featureIndex_200.get(),D(32.0),v_index_207.get(),v_effectIndex_214.get(),D(0.0)])?)?);
let _=c.method(c.get(v_zone_209.get(),S("effects"))?,S("push"),&[c.obj(&[(S("index"),{let left=c.get(v_effect_215.get(),D(4.0))?;if left.nil(){v_effectIndex_214.get()}else{left}}),
(S("id"),D((c.int(D((c.int({let left=c.get(v_effect_215.get(),D(5.0))?;if left.nil(){D(0.0)}else{left}})<<(c.int(D(8.0))&31))as f64))|c.int({let left=c.get(v_effect_215.get(),D(6.0))?;if left.nil(){D(0.0)}else{left}}))as f64)),
(S("period"),D((c.int(D((c.int({let left=c.get(v_effect_215.get(),D(9.0))?;if left.nil(){D(0.0)}else{left}})<<(c.int(D(8.0))&31))as f64))|c.int({let left=c.get(v_effect_215.get(),D(10.0))?;if left.nil(){D(0.0)}else{left}}))as f64))])])?;
}}let _={let old=v_effectIndex_214.get();let new=c.add(old,D(1.0));store(&v_effectIndex_214,new);new};}}
let _=c.method(c.get(this,S("colorLedZones"))?,S("push"),&[v_zone_209.get()])?;
store(&v_current_211,{if c.truth(v_readable_203.get()){c.wait(c.method(c.method(this,S("request"),&[v_featureIndex_200.get(),D(224.0),v_index_207.get()])?,S("catch"),&[c.func(v_callback_216,false,Some(this),&[])])?)?}else{Null}});
store(&v_mapped_212,c.call(c.load("m_drivers_logitech_rgb_effects",super::m_drivers_logitech_rgb_effects::init,"logitechColorLedLighting")?,U,&[v_zone_209.get(),{if c.truth(v_current_211.get()){c.list(&{let mut v_v_217=Vec::new();v_v_217.extend(c.items(c.method(v_current_211.get(),S("slice"),&[D(4.0),D(15.0)])?)?);v_v_217})}else{U}}])?);
if c.truth(v_mapped_212.get()){let _=c.method(v_lighting_204.get(),S("push"),&[v_mapped_212.get()])?;}
}}let _={let old=v_index_207.get();let new=c.add(old,D(1.0));store(&v_index_207,new);new};}}
return Ok(v_lighting_204.get());
}
Ok(U)
}
// LogitechHidppClient_setPollingRate @ 858
fn v_LogitechHidppClient_setPollingRate_218(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_pollingRateHz_219=Cell::new(U);
store(&v_pollingRateHz_219,arg(args,0));
{
let v_rateLimits_220=Cell::new(U);
let v_connectionRateCeiling_221=Cell::new(U);
let v_resolved_222=Cell::new(U);
store(&v_rateLimits_220,c.get(c.get(this,S("lodCapabilities"))?,S("reportRates"))?);
store(&v_connectionRateCeiling_221,{if c.truth(v_rateLimits_220.get()){{if c.truth(c.get(this,S("wiredConnection"))?){c.get(v_rateLimits_220.get(),S("wiredMaxHz"))?}else{c.get(v_rateLimits_220.get(),S("wirelessMaxHz"))?}}}else{Null}});
if c.truth({let left=B(!c.eq(v_connectionRateCeiling_221.get(),Null));if c.truth(left){B(c.cmp(v_pollingRateHz_219.get(),v_connectionRateCeiling_221.get())>0.0)}else{left}}){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("This connection supports up to "),v_connectionRateCeiling_221.get(),S(" Hz.")])])?);
}}
store(&v_resolved_222,c.wait(c.method(this,S("resolveReportRateFeature"),&[])?)?);
if c.truth(B(!c.truth(c.get(this,S("isDirectConnect"))?))){{

if c.truth(c.get(v_resolved_222.get(),S("legacy"))?){{

return Ok(c.method(this,S("setLegacyReportRate"),&[c.get(v_resolved_222.get(),S("index"))?,v_pollingRateHz_219.get()])?);
}}
return Ok(c.method(this,S("setExtendedReportRate"),&[c.get(v_resolved_222.get(),S("index"))?,v_pollingRateHz_219.get()])?);
}}
if c.truth(c.get(v_resolved_222.get(),S("index"))?){{

{let result=match (||->Result<Flow,V>{{

if c.truth(c.get(v_resolved_222.get(),S("legacy"))?){{

return Ok(Flow::Return(c.wait(c.method(this,S("setLegacyReportRate"),&[c.get(v_resolved_222.get(),S("index"))?,v_pollingRateHz_219.get()])?)?));
}}
return Ok(Flow::Return(c.wait(c.method(this,S("setExtendedReportRate"),&[c.get(v_resolved_222.get(),S("index"))?,v_pollingRateHz_219.get()])?)?));
}Ok(Flow::Next)})(){Err(caught)=>(||->Result<Flow,V>{let v_error_223=Cell::new(U);store(&v_error_223,caught);{

if c.truth(B(!c.truth(B(c.is_a(v_error_223.get(),c.load("m_drivers_logitech_hidpp",super::m_drivers_logitech_hidpp::init,"LiveRateWriteRejectedError")?))))){return Err(v_error_223.get());}
}Ok(Flow::Next)})(),other=>other};match result? {Flow::Next=>{},Flow::Return(v)=>{return Ok(v);},Flow::Break=>{unreachable!();},Flow::Continue=>{unreachable!();}}}
}}
let _=c.wait(c.method(this,S("writeActiveProfile"),&[c.obj(&[(S("reportRateWiredHz"),v_pollingRateHz_219.get())])])?)?;
return Ok(v_pollingRateHz_219.get());
}
Ok(U)
}
// LogitechHidppClient_setExtendedReportRate @ 909
fn v_LogitechHidppClient_setExtendedReportRate_224(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_featureIndex_225=Cell::new(U);
let v_pollingRateHz_226=Cell::new(U);
store(&v_featureIndex_225,arg(args,0));
store(&v_pollingRateHz_226,arg(args,1));
{
let v_rateIndex_227=Cell::new(U);
let v_feature_228=Cell::new(U);
let v_confirmation_229=Cell::new(U);
store(&v_rateIndex_227,c.method(c.load("m_drivers_logitech_hidpp",super::m_drivers_logitech_hidpp::init,"REPORT_RATE_HZ")?,S("indexOf"),&[v_pollingRateHz_226.get()])?);
if c.truth(B(c.cmp(v_rateIndex_227.get(),D(0.0))<0.0)){{

return Err(c.new_(c.global("Error"),&[S("Unsupported polling rate.")])?);
}}
let _=c.wait(c.method(this,S("ensureHostControl"),&[])?)?;
store(&v_feature_228,{let left=v_featureIndex_225.get();if !c.truth(left){c.get(c.wait(c.method(this,S("getFeature"),&[c.get(c.load("m_drivers_logitech_hidpp",super::m_drivers_logitech_hidpp::init,"FEATURE")?,S("extendedReportRate"))?])?)?,S("index"))?}else{left}});
if c.truth(B(!c.truth(v_feature_228.get()))){{

return Err(c.new_(c.global("Error"),&[S("This mouse does not expose report-rate controls.")])?);
}}
store(&v_confirmation_229,c.method(this,S("waitForRateChange"),&[v_pollingRateHz_226.get()])?);
{let result=match (||->Result<Flow,V>{{

let _=c.wait(c.method(this,S("request"),&[v_feature_228.get(),D(48.0),v_rateIndex_227.get()])?)?;
}Ok(Flow::Next)})(){Err(caught)=>(||->Result<Flow,V>{let v_error_230=Cell::new(U);store(&v_error_230,caught);{

return Err({if c.truth(B(c.is_a(v_error_230.get(),c.load("m_drivers_logitech_hidpp",super::m_drivers_logitech_hidpp::init,"HidppTimeoutError")?))){v_error_230.get()}else{c.new_(c.load("m_drivers_logitech_hidpp",super::m_drivers_logitech_hidpp::init,"LiveRateWriteRejectedError")?,&[v_error_230.get()])?}});
}Ok(Flow::Next)})(),other=>other};match result? {Flow::Next=>{},Flow::Return(v)=>{return Ok(v);},Flow::Break=>{unreachable!();},Flow::Continue=>{unreachable!();}}}
let _=c.wait(v_confirmation_229.get())?;
return Ok(v_pollingRateHz_226.get());
}
Ok(U)
}
// callback @ 943
fn v_callback_238(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_formatLimits_237=caps[0];
let v___239=Cell::new(U);
let v_step_240=Cell::new(U);
store(&v___239,arg(args,0));
store(&v_step_240,arg(args,1));
Ok(c.add(c.get(c.val(v_formatLimits_237),S("minDpi"))?,D(c.num(v_step_240.get())*c.num(c.get(c.val(v_formatLimits_237),S("stepDpi"))?))))
}
// callback @ 952
fn v_callback_245(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_bytes_234=caps[0];
let v_value_246=Cell::new(U);
let v_index_247=Cell::new(U);
store(&v_value_246,arg(args,0));
store(&v_index_247,arg(args,1));
Ok({let left={let left=B(c.cmp(v_index_247.get(),D(0.0))>0.0);if c.truth(left){B(c.eq(c.get(c.val(v_bytes_234),D(c.num(v_index_247.get())-c.num(D(1.0))))?,D(0.0)))}else{left}};if c.truth(left){B(c.eq(v_value_246.get(),D(0.0)))}else{left}})
}
// LogitechHidppClient_getDpiOptions @ 929
fn v_LogitechHidppClient_getDpiOptions_231(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_resolved_232=Cell::new(U);
let v_feature_233=Cell::new(U);
let v_bytes_234=c.slot(U);
let v_options_235=Cell::new(U);
if c.truth(c.get(this,S("dpiOptionsCache"))?){{

return Ok(c.get(this,S("dpiOptionsCache"))?);
}}
store(&v_resolved_232,c.wait(c.method(this,S("resolveDpiFeature"),&[])?)?);
if c.truth(B(!c.truth(c.get(v_resolved_232.get(),S("index"))?))){{

return Err(c.new_(c.global("Error"),&[S("This mouse does not expose DPI controls.")])?);
}}
if c.truth(c.get(v_resolved_232.get(),S("legacy"))?){{
let v_advertised_236=Cell::new(U);
let v_formatLimits_237=c.slot(U);
store(&v_advertised_236,c.wait(c.method(this,S("readLegacyDpiList"),&[c.get(v_resolved_232.get(),S("index"))?])?)?);
c.assign(v_formatLimits_237,c.get(c.call(c.load("m_drivers_logitech_onboard_profiles",super::m_drivers_logitech_onboard_profiles::init,"capabilitiesForFormat")?,U,&[c.get(this,S("profileFormatId"))?])?,S("dpiStages"))?);
let _={let obj=this;let key=S("dpiOptionsCache");c.set(obj,key,{if c.truth({let left=B(c.eq(c.get(v_advertised_236.get(),S("length"))?,D(0.0)));if c.truth(left){c.val(v_formatLimits_237)}else{left}}){c.method(c.global("Array"),S("from"),&[c.obj(&[(S("length"),c.add(c.method(c.global("Math"),S("floor"),&[D(c.num(D(c.num(c.get(c.val(v_formatLimits_237),S("maxDpi"))?)-c.num(c.get(c.val(v_formatLimits_237),S("minDpi"))?)))/c.num(c.get(c.val(v_formatLimits_237),S("stepDpi"))?))])?,D(1.0)))]),c.func(v_callback_238,false,Some(this),&[v_formatLimits_237])])?}else{v_advertised_236.get()}})?};
return Ok(c.get(this,S("dpiOptionsCache"))?);
}}
store(&v_feature_233,c.obj(&[(S("index"),c.get(v_resolved_232.get(),S("index"))?)]));
c.assign(v_bytes_234,c.list(&[]));
{let v_page_242=Cell::new(U);store(&v_page_242,D(0.0));'v_loop_241: while c.truth(B(c.cmp(v_page_242.get(),D(32.0))<0.0)){c.step()?;'v_loop_241_next: {{
let v_reply_243=Cell::new(U);
store(&v_reply_243,c.wait(c.method(this,S("request"),&[c.get(v_feature_233.get(),S("index"))?,D(32.0),D(0.0),D(0.0),v_page_242.get()])?)?);
let _=c.method(c.val(v_bytes_234),S("push"),&{let mut v_v_244=Vec::new();v_v_244.extend(c.items(c.method(v_reply_243.get(),S("slice"),&[D(6.0)])?)?);v_v_244})?;
if c.truth(c.method(c.val(v_bytes_234),S("some"),&[c.func(v_callback_245,false,Some(this),&[v_bytes_234])])?){{

break 'v_loop_241;
}}
}}let _={let old=v_page_242.get();let new=c.add(old,D(1.0));store(&v_page_242,new);new};}}
store(&v_options_235,c.list(&[]));
{let v_index_249=Cell::new(U);store(&v_index_249,D(0.0));'v_loop_248: while c.truth(B(c.cmp(c.add(v_index_249.get(),D(1.0)),c.get(c.val(v_bytes_234),S("length"))?)<0.0)){c.step()?;'v_loop_248_next: {{
let v_value_250=Cell::new(U);
store(&v_value_250,D((c.int(D((c.int(c.get(c.val(v_bytes_234),v_index_249.get())?)<<(c.int(D(8.0))&31))as f64))|c.int(c.get(c.val(v_bytes_234),c.add(v_index_249.get(),D(1.0)))?))as f64));
if c.truth(B(c.eq(v_value_250.get(),D(0.0)))){break 'v_loop_248;}
if c.truth(B(c.eq(D((c.int(v_value_250.get())>>(c.int(D(13.0))&31))as f64),D(7.0)))){{
let v_step_251=Cell::new(U);
let v_last_252=Cell::new(U);
let v_first_253=Cell::new(U);
store(&v_step_251,D((c.int(v_value_250.get())&c.int(D(8191.0)))as f64));
store(&v_last_252,D((c.int(D((c.int({let left=c.get(c.val(v_bytes_234),c.add(v_index_249.get(),D(2.0)))?;if left.nil(){D(0.0)}else{left}})<<(c.int(D(8.0))&31))as f64))|c.int({let left=c.get(c.val(v_bytes_234),c.add(v_index_249.get(),D(3.0)))?;if left.nil(){D(0.0)}else{left}}))as f64));
store(&v_first_253,c.method(v_options_235.get(),S("at"),&[D(-c.num(D(1.0)))])?);
if c.truth({let left={let left=B(!c.truth(v_first_253.get()));if !c.truth(left){B(!c.truth(v_last_252.get()))}else{left}};if !c.truth(left){B(c.cmp(v_last_252.get(),v_first_253.get())<=0.0)}else{left}}){{

return Err(c.new_(c.global("Error"),&[S("The mouse returned an invalid DPI range.")])?);
}}
{let v_dpi_255=Cell::new(U);store(&v_dpi_255,c.add(v_first_253.get(),v_step_251.get()));'v_loop_254: while c.truth(B(c.cmp(v_dpi_255.get(),v_last_252.get())<=0.0)){c.step()?;'v_loop_254_next: {let _=c.method(v_options_235.get(),S("push"),&[v_dpi_255.get()])?;}let _={let old=v_dpi_255.get();let new=c.add(old,v_step_251.get());store(&v_dpi_255,new);new};}}
let _={let old=v_index_249.get();let new=c.add(old,D(4.0));store(&v_index_249,new);new};
}}else{{

let _=c.method(v_options_235.get(),S("push"),&[v_value_250.get()])?;
let _={let old=v_index_249.get();let new=c.add(old,D(2.0));store(&v_index_249,new);new};
}}
}}}}
let _={let obj=this;let key=S("dpiOptionsCache");c.set(obj,key,v_options_235.get())?};
return Ok(v_options_235.get());
}
Ok(U)
}
// LogitechHidppClient_setDpi @ 980
fn v_LogitechHidppClient_setDpi_256(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_dpi_257=Cell::new(U);
let v_dpiY_258=Cell::new(U);
store(&v_dpi_257,arg(args,0));
let v_v_259=arg(args,1);store(&v_dpiY_258,if v_v_259.undef(){v_dpi_257.get()}else{v_v_259});
{
let v_resolved_260=Cell::new(U);
let v_options_261=Cell::new(U);
let v_feature_262=Cell::new(U);
let v_current_263=Cell::new(U);
let v_capabilities_264=Cell::new(U);
let v_writeDpiY_265=Cell::new(U);
let v_writeLod_266=Cell::new(U);
let v_confirmed_267=Cell::new(U);
store(&v_resolved_260,c.wait(c.method(this,S("resolveDpiFeature"),&[])?)?);
if c.truth(c.get(v_resolved_260.get(),S("legacy"))?){{
let v_legacyOptions_268=Cell::new(U);
store(&v_legacyOptions_268,c.wait(c.method(this,S("getDpiOptions"),&[])?)?);
if c.truth(B(!c.truth(c.method(v_legacyOptions_268.get(),S("includes"),&[v_dpi_257.get()])?))){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S(""),v_dpi_257.get(),S(" DPI is not advertised by this mouse.")])])?);
}}
return Ok(c.method(this,S("setLegacyDpi"),&[c.get(v_resolved_260.get(),S("index"))?,v_dpi_257.get()])?);
}}
store(&v_options_261,c.wait(c.method(this,S("getDpiOptions"),&[])?)?);
if c.truth({let left=B(!c.truth(c.method(v_options_261.get(),S("includes"),&[v_dpi_257.get()])?));if !c.truth(left){B(!c.truth(c.method(v_options_261.get(),S("includes"),&[v_dpiY_258.get()])?))}else{left}}){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S(""),v_dpi_257.get(),S("/"),v_dpiY_258.get(),S(" DPI is not advertised by this mouse.")])])?);
}}
let _=c.wait(c.method(this,S("ensureHostControl"),&[])?)?;
store(&v_feature_262,c.wait(c.method(this,S("getFeature"),&[c.get(c.load("m_drivers_logitech_hidpp",super::m_drivers_logitech_hidpp::init,"FEATURE")?,S("extendedDpi"))?])?)?);
store(&v_current_263,c.wait(c.method(this,S("readDpiConfiguration"),&[c.get(v_feature_262.get(),S("index"))?])?)?);
store(&v_capabilities_264,c.wait(c.method(this,S("readDpiCapabilities"),&[c.get(v_feature_262.get(),S("index"))?])?)?);
store(&v_writeDpiY_265,{if c.truth(c.get(v_capabilities_264.get(),S("separateAxes"))?){v_dpiY_258.get()}else{D(0.0)}});
store(&v_writeLod_266,{if c.truth(c.get(v_capabilities_264.get(),S("liftOff"))?){c.get(v_current_263.get(),S("lod"))?}else{D(0.0)}});
let _=c.wait(c.method(this,S("requestLong"),&[c.get(v_feature_262.get(),S("index"))?,D(96.0),c.list(&[D(0.0),D((c.int(v_dpi_257.get())>>(c.int(D(8.0))&31))as f64),D((c.int(v_dpi_257.get())&c.int(D(255.0)))as f64),D((c.int(v_writeDpiY_265.get())>>(c.int(D(8.0))&31))as f64),D((c.int(v_writeDpiY_265.get())&c.int(D(255.0)))as f64),v_writeLod_266.get()])])?)?;
store(&v_confirmed_267,c.wait(c.method(this,S("readDpiConfiguration"),&[c.get(v_feature_262.get(),S("index"))?])?)?);
if c.truth({let left=B(!c.eq(c.get(v_confirmed_267.get(),S("x"))?,v_dpi_257.get()));if !c.truth(left){{let left=c.get(v_capabilities_264.get(),S("separateAxes"))?;if c.truth(left){B(!c.eq(c.get(v_confirmed_267.get(),S("y"))?,v_dpiY_258.get()))}else{left}}}else{left}}){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("The mouse kept "),c.get(v_confirmed_267.get(),S("x"))?,S("/"),c.get(v_confirmed_267.get(),S("y"))?,S(" DPI instead of "),v_dpi_257.get(),S("/"),v_dpiY_258.get(),S(" DPI.")])])?);
}}
return Ok(c.get(v_confirmed_267.get(),S("x"))?);
}
Ok(U)
}
// LogitechHidppClient_setLiftOffDistance @ 1013
fn v_LogitechHidppClient_setLiftOffDistance_269(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_liftOffDistance_270=Cell::new(U);
store(&v_liftOffDistance_270,arg(args,0));
{
let v_lod_271=Cell::new(U);
let v_feature_272=Cell::new(U);
let v_current_273=Cell::new(U);
let v_capabilities_274=Cell::new(U);
let v_confirmed_275=Cell::new(U);
let v_result_276=Cell::new(U);
if c.truth(B(!c.truth(c.method(c.get(this,S("supportedLods"))?,S("includes"),&[v_liftOffDistance_270.get()])?))){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("This mouse supports only "),c.method(c.get(this,S("supportedLods"))?,S("join"),&[S(" and ")])?,S(" lift-off distance.")])])?);
}}
store(&v_lod_271,c.get(c.get(c.get(this,S("lodCapabilities"))?,S("lodEncoding"))?,v_liftOffDistance_270.get())?);
let _=c.wait(c.method(this,S("ensureHostControl"),&[])?)?;
store(&v_feature_272,c.wait(c.method(this,S("getFeature"),&[c.get(c.load("m_drivers_logitech_hidpp",super::m_drivers_logitech_hidpp::init,"FEATURE")?,S("extendedDpi"))?])?)?);
if c.truth(B(!c.truth(c.get(v_feature_272.get(),S("index"))?))){{

return Err(c.new_(c.global("Error"),&[S("This mouse does not expose lift-off-distance controls.")])?);
}}
store(&v_current_273,c.wait(c.method(this,S("readDpiConfiguration"),&[c.get(v_feature_272.get(),S("index"))?])?)?);
store(&v_capabilities_274,c.wait(c.method(this,S("readDpiCapabilities"),&[c.get(v_feature_272.get(),S("index"))?])?)?);
let _=c.wait(c.method(this,S("requestLong"),&[c.get(v_feature_272.get(),S("index"))?,D(96.0),c.list(&[D(0.0),D((c.int(c.get(v_current_273.get(),S("x"))?)>>(c.int(D(8.0))&31))as f64),D((c.int(c.get(v_current_273.get(),S("x"))?)&c.int(D(255.0)))as f64),{if c.truth(c.get(v_capabilities_274.get(),S("separateAxes"))?){D((c.int(c.get(v_current_273.get(),S("y"))?)>>(c.int(D(8.0))&31))as f64)}else{D(0.0)}},{if c.truth(c.get(v_capabilities_274.get(),S("separateAxes"))?){D((c.int(c.get(v_current_273.get(),S("y"))?)&c.int(D(255.0)))as f64)}else{D(0.0)}},v_lod_271.get()])])?)?;
store(&v_confirmed_275,c.wait(c.method(this,S("readDpiConfiguration"),&[c.get(v_feature_272.get(),S("index"))?])?)?);
store(&v_result_276,c.call(c.load("m_drivers_logitech_onboard_profiles",super::m_drivers_logitech_onboard_profiles::init,"decodeLiftOffLevel")?,U,&[c.get(v_confirmed_275.get(),S("lod"))?,c.get(this,S("lodCapabilities"))?])?);
if c.truth(B(!c.eq(v_result_276.get(),v_liftOffDistance_270.get()))){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("The mouse kept "),{let left=v_result_276.get();if left.nil(){S("an unknown")}else{left}},S(" lift-off distance instead of "),v_liftOffDistance_270.get(),S(".")])])?);
}}
return Ok(v_result_276.get());
}
Ok(U)
}
// LogitechHidppClient_setAnalogButtonTuning @ 1047
fn v_LogitechHidppClient_setAnalogButtonTuning_277(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_button_278=Cell::new(U);
let v_tuning_279=Cell::new(U);
store(&v_button_278,arg(args,0));
store(&v_tuning_279,arg(args,1));
{
let v_feature_280=Cell::new(U);
let v_current_281=Cell::new(U);
let v_capabilities_282=Cell::new(U);
let v_currentWire_283=Cell::new(U);
let v_enabledBit_284=Cell::new(U);
let v_confirmed_285=Cell::new(U);
let v_result_286=Cell::new(U);
store(&v_feature_280,c.wait(c.method(this,S("getFeature"),&[c.get(c.load("m_drivers_logitech_hidpp",super::m_drivers_logitech_hidpp::init,"FEATURE")?,S("analogButtons"))?])?)?);
if c.truth(B(!c.truth(c.get(v_feature_280.get(),S("index"))?))){{

return Err(c.new_(c.global("Error"),&[S("This Logitech mouse does not expose hall-effect button tuning.")])?);
}}
store(&v_current_281,c.wait(c.method(this,S("readAnalogButtonTuning"),&[c.get(v_feature_280.get(),S("index"))?])?)?);
store(&v_capabilities_282,c.get(c.get(v_current_281.get(),S("buttons"))?,v_button_278.get())?);
if c.truth(B(!c.truth(v_capabilities_282.get()))){{

return Err(c.new_(c.global("Error"),&[S("This mouse does not expose tuning for that button.")])?);
}}
let _=c.method(this,S("assertAnalogTuningInRange"),&[v_current_281.get(),v_tuning_279.get()])?;
store(&v_currentWire_283,c.wait(c.method(this,S("request"),&[c.get(v_feature_280.get(),S("index"))?,D(32.0),v_button_278.get()])?)?);
store(&v_enabledBit_284,{if c.truth(B(c.eq(c.get(v_tuning_279.get(),S("rapidTriggerEnabled"))?,U))){D((c.int({let left=c.get(v_currentWire_283.get(),D(5.0))?;if left.nil(){D(0.0)}else{left}})&c.int(D(1.0)))as f64)}else{{if c.truth(c.get(v_tuning_279.get(),S("rapidTriggerEnabled"))?){D(1.0)}else{D(0.0)}}}});
let _=c.wait(c.method(this,S("requestLong"),&[c.get(v_feature_280.get(),S("index"))?,D(16.0),c.list(&[v_button_278.get(),D((c.int(c.get(v_tuning_279.get(),S("actuation"))?)<<(c.int(D(2.0))&31))as f64),D((c.int(D((c.int(c.get(v_tuning_279.get(),S("rapidTrigger"))?)<<(c.int(D(2.0))&31))as f64))|c.int(v_enabledBit_284.get()))as f64),D((c.int(c.get(v_tuning_279.get(),S("haptics"))?)<<(c.int(D(2.0))&31))as f64)])])?)?;
store(&v_confirmed_285,c.wait(c.method(this,S("readAnalogButtonTuning"),&[c.get(v_feature_280.get(),S("index"))?])?)?);
store(&v_result_286,c.get(c.get(v_confirmed_285.get(),S("buttons"))?,v_button_278.get())?);
if c.truth({let left={let left={let left={let left=B(!c.truth(v_result_286.get()));if !c.truth(left){B(!c.eq(c.get(v_result_286.get(),S("actuation"))?,c.get(v_tuning_279.get(),S("actuation"))?))}else{left}};if !c.truth(left){B(!c.eq(c.get(v_result_286.get(),S("rapidTrigger"))?,c.get(v_tuning_279.get(),S("rapidTrigger"))?))}else{left}};if !c.truth(left){B(!c.eq(c.get(v_result_286.get(),S("haptics"))?,c.get(v_tuning_279.get(),S("haptics"))?))}else{left}};if !c.truth(left){{let left=B(!c.eq(c.get(v_tuning_279.get(),S("rapidTriggerEnabled"))?,U));if c.truth(left){B(!c.eq(c.get(v_result_286.get(),S("rapidTriggerEnabled"))?,c.get(v_tuning_279.get(),S("rapidTriggerEnabled"))?))}else{left}}}else{left}}){{

return Err(c.new_(c.global("Error"),&[S("The mouse did not confirm the hall-effect button settings.")])?);
}}
}
Ok(U)
}
// callback @ 1086
fn v_callback_289(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_listener_288=caps[0];


Ok(c.method(c.get(this,S("analogPressListeners"))?,S("delete"),&[c.val(v_listener_288)])?)
}
// LogitechHidppClient_onAnalogPress @ 1084
fn v_LogitechHidppClient_onAnalogPress_287(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_listener_288=c.slot(U);
c.assign(v_listener_288,arg(args,0));
{

let _=c.method(c.get(this,S("analogPressListeners"))?,S("add"),&[c.val(v_listener_288)])?;
return Ok(c.func(v_callback_289,false,Some(this),&[v_listener_288]));
}
Ok(U)
}
// LogitechHidppClient_startAnalogPressStream @ 1095
fn v_LogitechHidppClient_startAnalogPressStream_290(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_feature_291=Cell::new(U);
store(&v_feature_291,c.wait(c.method(this,S("getFeature"),&[c.get(c.load("m_drivers_logitech_hidpp",super::m_drivers_logitech_hidpp::init,"FEATURE")?,S("analogButtons"))?])?)?);
if c.truth(B(!c.truth(c.get(v_feature_291.get(),S("index"))?))){return Err(c.new_(c.global("Error"),&[S("This Logitech mouse does not expose hall-effect button tuning.")])?);}
let _=c.wait(c.method(this,S("request"),&[c.get(v_feature_291.get(),S("index"))?,D(48.0),D(1.0),D(60.0),D(0.0)])?)?;
}
Ok(U)
}
// callback @ 1110
fn v_callback_294(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(U)
}
// LogitechHidppClient_stopAnalogPressStream @ 1106
fn v_LogitechHidppClient_stopAnalogPressStream_292(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_feature_293=Cell::new(U);
store(&v_feature_293,c.wait(c.method(this,S("getFeature"),&[c.get(c.load("m_drivers_logitech_hidpp",super::m_drivers_logitech_hidpp::init,"FEATURE")?,S("analogButtons"))?])?)?);
if c.truth(B(!c.truth(c.get(v_feature_293.get(),S("index"))?))){return Ok(U);}
let _=c.wait(c.method(c.method(this,S("request"),&[c.get(v_feature_293.get(),S("index"))?,D(48.0),D(0.0),D(0.0),D(0.0)])?,S("catch"),&[c.func(v_callback_294,false,Some(this),&[])])?)?;
}
Ok(U)
}
// callback @ 1120
fn v_callback_297(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_listener_296=caps[0];


Ok(c.method(c.get(this,S("buttonChangeListeners"))?,S("delete"),&[c.val(v_listener_296)])?)
}
// LogitechHidppClient_onButtonChange @ 1118
fn v_LogitechHidppClient_onButtonChange_295(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_listener_296=c.slot(U);
c.assign(v_listener_296,arg(args,0));
{

let _=c.method(c.get(this,S("buttonChangeListeners"))?,S("add"),&[c.val(v_listener_296)])?;
return Ok(c.func(v_callback_297,false,Some(this),&[v_listener_296]));
}
Ok(U)
}
// callback @ 1133
fn v_callback_300(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_listener_299=caps[0];


Ok(c.method(c.get(this,S("dpiStageListeners"))?,S("delete"),&[c.val(v_listener_299)])?)
}
// LogitechHidppClient_onDpiStageChange @ 1131
fn v_LogitechHidppClient_onDpiStageChange_298(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_listener_299=c.slot(U);
c.assign(v_listener_299,arg(args,0));
{

let _=c.method(c.get(this,S("dpiStageListeners"))?,S("add"),&[c.val(v_listener_299)])?;
return Ok(c.func(v_callback_300,false,Some(this),&[v_listener_299]));
}
Ok(U)
}
// LogitechHidppClient_readCurrentDpi @ 1139
fn v_LogitechHidppClient_readCurrentDpi_301(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_feature_302=Cell::new(U);
store(&v_feature_302,c.wait(c.method(this,S("resolveDpiFeature"),&[])?)?);
return Ok(c.get({if c.truth(c.get(v_feature_302.get(),S("legacy"))?){c.wait(c.method(this,S("readLegacyDpi"),&[c.get(v_feature_302.get(),S("index"))?])?)?}else{c.wait(c.method(this,S("readDpi"),&[c.get(v_feature_302.get(),S("index"))?])?)?}},S("dpi"))?);
}
Ok(U)
}
// callback @ 1165
fn v_callback_309(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(U)
}
// LogitechHidppClient_startButtonListener @ 1151
fn v_LogitechHidppClient_startButtonListener_303(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_feature_304=Cell::new(U);
let v_count_305=Cell::new(U);
let v_list_306=Cell::new(U);
store(&v_feature_304,c.wait(c.method(this,S("getFeature"),&[c.get(c.load("m_drivers_logitech_hidpp",super::m_drivers_logitech_hidpp::init,"FEATURE")?,S("buttonListener"))?])?)?);
if c.truth(B(!c.truth(c.get(v_feature_304.get(),S("index"))?))){return Err(c.new_(c.global("Error"),&[S("This Logitech mouse does not report its buttons.")])?);}
let _={let obj=this;let key=S("buttonListenerFeatureIndex");c.set(obj,key,c.get(v_feature_304.get(),S("index"))?)?};
store(&v_count_305,{let left=c.get(c.wait(c.method(this,S("request"),&[c.get(v_feature_304.get(),S("index"))?,D(0.0)])?)?,D(3.0))?;if left.nil(){D(0.0)}else{left}});
store(&v_list_306,c.list(&{let mut v_v_307=Vec::new();v_v_307.extend(c.items(c.method(c.wait(c.method(this,S("request"),&[c.get(v_feature_304.get(),S("index"))?,D(48.0)])?)?,S("slice"),&[D(3.0),c.add(D(3.0),v_count_305.get())])?)?);v_v_307}));
let _=c.wait(c.method(this,S("request"),&[c.get(v_feature_304.get(),S("index"))?,D(16.0)])?)?;
{let result=match (||->Result<Flow,V>{{

let _=c.wait(c.method(this,S("requestLong"),&[c.get(v_feature_304.get(),S("index"))?,D(64.0),v_list_306.get()])?)?;
}Ok(Flow::Next)})(){Err(caught)=>(||->Result<Flow,V>{let v_error_308=Cell::new(U);store(&v_error_308,caught);{

let _={let obj=this;let key=S("buttonListenerFeatureIndex");c.set(obj,key,Null)?};
let _=c.wait(c.method(c.method(this,S("request"),&[c.get(v_feature_304.get(),S("index"))?,D(32.0)])?,S("catch"),&[c.func(v_callback_309,false,Some(this),&[])])?)?;
return Err(v_error_308.get());
}Ok(Flow::Next)})(),other=>other};match result? {Flow::Next=>{},Flow::Return(v)=>{return Ok(v);},Flow::Break=>{unreachable!();},Flow::Continue=>{unreachable!();}}}
return Ok(v_list_306.get());
}
Ok(U)
}
// callback @ 1176
fn v_callback_312(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(U)
}
// LogitechHidppClient_stopButtonListener @ 1171
fn v_LogitechHidppClient_stopButtonListener_310(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_feature_311=Cell::new(U);
let _={let obj=this;let key=S("buttonListenerFeatureIndex");c.set(obj,key,Null)?};
store(&v_feature_311,c.wait(c.method(this,S("getFeature"),&[c.get(c.load("m_drivers_logitech_hidpp",super::m_drivers_logitech_hidpp::init,"FEATURE")?,S("buttonListener"))?])?)?);
if c.truth(B(!c.truth(c.get(v_feature_311.get(),S("index"))?))){return Ok(U);}
let _=c.wait(c.method(c.method(this,S("request"),&[c.get(v_feature_311.get(),S("index"))?,D(32.0)])?,S("catch"),&[c.func(v_callback_312,false,Some(this),&[])])?)?;
}
Ok(U)
}
// LogitechHidppClient_assertAnalogTuningInRange @ 1178
fn v_LogitechHidppClient_assertAnalogTuningInRange_313(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_limits_314=Cell::new(U);
let v_tuning_315=Cell::new(U);
store(&v_limits_314,arg(args,0));
store(&v_tuning_315,arg(args,1));
{

if c.truth({let left={let left={let left={let left={let left={let left={let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[c.get(v_tuning_315.get(),S("actuation"))?])?));if !c.truth(left){B(c.cmp(c.get(v_tuning_315.get(),S("actuation"))?,D(1.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(c.get(v_tuning_315.get(),S("actuation"))?,c.get(v_limits_314.get(),S("maxActuation"))?)>0.0)}else{left}};if !c.truth(left){B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[c.get(v_tuning_315.get(),S("rapidTrigger"))?])?))}else{left}};if !c.truth(left){B(c.cmp(c.get(v_tuning_315.get(),S("rapidTrigger"))?,D(1.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(c.get(v_tuning_315.get(),S("rapidTrigger"))?,c.get(v_limits_314.get(),S("maxRapidTrigger"))?)>0.0)}else{left}};if !c.truth(left){B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[c.get(v_tuning_315.get(),S("haptics"))?])?))}else{left}};if !c.truth(left){B(c.cmp(c.get(v_tuning_315.get(),S("haptics"))?,D(0.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(c.get(v_tuning_315.get(),S("haptics"))?,c.get(v_limits_314.get(),S("maxHaptics"))?)>0.0)}else{left}}){{

return Err(c.new_(c.global("Error"),&[S("One or more hall-effect button values are outside the mouse's supported range.")])?);
}}
}
Ok(U)
}
// LogitechHidppClient_persistAnalogButtonTuning @ 1191
fn v_LogitechHidppClient_persistAnalogButtonTuning_316(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_buttons_317=Cell::new(U);
store(&v_buttons_317,arg(args,0));
{
let v_feature_318=Cell::new(U);
let v_current_319=Cell::new(U);
store(&v_feature_318,c.wait(c.method(this,S("getFeature"),&[c.get(c.load("m_drivers_logitech_hidpp",super::m_drivers_logitech_hidpp::init,"FEATURE")?,S("analogButtons"))?])?)?);
if c.truth(B(!c.truth(c.get(v_feature_318.get(),S("index"))?))){{

return Err(c.new_(c.global("Error"),&[S("This Logitech mouse does not expose hall-effect button tuning.")])?);
}}
store(&v_current_319,c.wait(c.method(this,S("readAnalogButtonTuning"),&[c.get(v_feature_318.get(),S("index"))?])?)?);
{'v_loop_320: for elem in c.items(v_buttons_317.get())?{c.step()?;let v_entry_321=Cell::new(U);store(&v_entry_321,elem);'v_loop_320_next: {{

if c.truth(B(!c.truth(c.get(c.get(v_current_319.get(),S("buttons"))?,c.get(v_entry_321.get(),S("button"))?)?))){return Err(c.new_(c.global("Error"),&[S("This mouse does not expose tuning for that button.")])?);}
let _=c.method(this,S("assertAnalogTuningInRange"),&[v_current_319.get(),v_entry_321.get()])?;
}}}}
let _=c.wait(c.method(this,S("writeActiveProfile"),&[c.obj(&[(S("analogButtons"),v_buttons_317.get())])])?)?;
}
Ok(U)
}
// LogitechHidppClient_setOnboardMode @ 1208
fn v_LogitechHidppClient_setOnboardMode_322(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_mode_323=Cell::new(U);
store(&v_mode_323,arg(args,0));
{
let v_feature_324=Cell::new(U);
let v_target_325=Cell::new(U);
let v_confirmed_326=Cell::new(U);
store(&v_feature_324,c.wait(c.method(this,S("getFeature"),&[c.get(c.load("m_drivers_logitech_hidpp",super::m_drivers_logitech_hidpp::init,"FEATURE")?,S("onboardProfiles"))?])?)?);
if c.truth(B(!c.truth(c.get(v_feature_324.get(),S("index"))?))){{

return Err(c.new_(c.global("Error"),&[S("This mouse does not expose onboard-profile controls.")])?);
}}
store(&v_target_325,{if c.truth(B(c.eq(v_mode_323.get(),S("Onboard")))){c.get(c.load("m_drivers_logitech_onboard_profiles",super::m_drivers_logitech_onboard_profiles::init,"ONBOARD_MODE")?,S("onboard"))?}else{c.get(c.load("m_drivers_logitech_onboard_profiles",super::m_drivers_logitech_onboard_profiles::init,"ONBOARD_MODE")?,S("host"))?}});
let _=c.wait(c.method(this,S("request"),&[c.get(v_feature_324.get(),S("index"))?,c.get(c.load("m_drivers_logitech_onboard_profiles",super::m_drivers_logitech_onboard_profiles::init,"PROFILE_FN")?,S("setMode"))?,v_target_325.get()])?)?;
store(&v_confirmed_326,c.get(c.wait(c.method(this,S("request"),&[c.get(v_feature_324.get(),S("index"))?,c.get(c.load("m_drivers_logitech_onboard_profiles",super::m_drivers_logitech_onboard_profiles::init,"PROFILE_FN")?,S("getMode"))?])?)?,D(3.0))?);
if c.truth(B(!c.eq(v_confirmed_326.get(),v_target_325.get()))){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("The mouse stayed in "),{if c.truth(B(c.eq(v_confirmed_326.get(),c.get(c.load("m_drivers_logitech_onboard_profiles",super::m_drivers_logitech_onboard_profiles::init,"ONBOARD_MODE")?,S("onboard"))?))){S("onboard")}else{S("host")}},S(" mode.")])])?);
}}
return Ok(v_mode_323.get());
}
Ok(U)
}
// LogitechHidppClient_setCurrentProfile @ 1222
fn v_LogitechHidppClient_setCurrentProfile_327(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_sector_328=Cell::new(U);
store(&v_sector_328,arg(args,0));
{
let v_feature_329=Cell::new(U);
store(&v_feature_329,c.wait(c.method(this,S("getFeature"),&[c.get(c.load("m_drivers_logitech_hidpp",super::m_drivers_logitech_hidpp::init,"FEATURE")?,S("onboardProfiles"))?])?)?);
if c.truth(B(!c.truth(c.get(v_feature_329.get(),S("index"))?))){{

return Err(c.new_(c.global("Error"),&[S("This mouse does not expose onboard-profile controls.")])?);
}}
let _=c.wait(c.method(this,S("request"),&[c.get(v_feature_329.get(),S("index"))?,c.get(c.load("m_drivers_logitech_onboard_profiles",super::m_drivers_logitech_onboard_profiles::init,"PROFILE_FN")?,S("setCurrentProfile"))?,D((c.int(D((c.int(v_sector_328.get())>>(c.int(D(8.0))&31))as f64))&c.int(D(255.0)))as f64),D((c.int(v_sector_328.get())&c.int(D(255.0)))as f64)])?)?;
}
Ok(U)
}
// callback @ 1254
fn v_callback_341(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_directory_337=caps[0];
let v_byte_342=Cell::new(U);
let v_index_343=Cell::new(U);
store(&v_byte_342,arg(args,0));
store(&v_index_343,arg(args,1));
Ok(B(c.eq(v_byte_342.get(),c.get(c.val(v_directory_337),v_index_343.get())?)))
}
// callback @ 1259
fn v_callback_344(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_sector_331=caps[0];
let v_candidate_345=Cell::new(U);
store(&v_candidate_345,arg(args,0));
Ok(B(c.eq(c.get(v_candidate_345.get(),S("sector"))?,c.val(v_sector_331))))
}
// LogitechHidppClient_setProfileEnabled @ 1238
fn v_LogitechHidppClient_setProfileEnabled_330(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_sector_331=c.slot(U);
let v_enabled_332=Cell::new(U);
c.assign(v_sector_331,arg(args,0));
store(&v_enabled_332,arg(args,1));
{
let v_feature_333=Cell::new(U);
let v_info_334=Cell::new(U);
let v_format_335=Cell::new(U);
let v_sectorSize_336=Cell::new(U);
let v_directory_337=c.slot(U);
let v_updated_338=Cell::new(U);
let v_confirmed_339=Cell::new(U);
let v_entry_340=Cell::new(U);
store(&v_feature_333,c.wait(c.method(this,S("getFeature"),&[c.get(c.load("m_drivers_logitech_hidpp",super::m_drivers_logitech_hidpp::init,"FEATURE")?,S("onboardProfiles"))?])?)?);
if c.truth(B(!c.truth(c.get(v_feature_333.get(),S("index"))?))){{

return Err(c.new_(c.global("Error"),&[S("This mouse does not expose onboard-profile controls.")])?);
}}
store(&v_info_334,c.call(c.load("m_drivers_logitech_onboard_profiles",super::m_drivers_logitech_onboard_profiles::init,"parseProfilesInfo")?,U,&[c.wait(c.method(this,S("request"),&[c.get(v_feature_333.get(),S("index"))?,c.get(c.load("m_drivers_logitech_onboard_profiles",super::m_drivers_logitech_onboard_profiles::init,"PROFILE_FN")?,S("getInfo"))?])?)?])?);
store(&v_format_335,c.call(c.load("m_drivers_logitech_onboard_profiles",super::m_drivers_logitech_onboard_profiles::init,"describeProfileFormat")?,U,&[c.get(v_info_334.get(),S("profileFormatId"))?])?);
if c.truth(B(!c.truth(c.get(v_format_335.get(),S("verified"))?))){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("Profile format "),c.get(v_format_335.get(),S("id"))?,S(" has not been verified on hardware; refusing to write.")])])?);
}}
store(&v_sectorSize_336,{if c.truth({let left=B(c.cmp(c.get(v_info_334.get(),S("sectorSize"))?,D(0.0))>0.0);if c.truth(left){B(c.cmp(c.get(v_info_334.get(),S("sectorSize"))?,D(1024.0))<=0.0)}else{left}}){c.get(v_info_334.get(),S("sectorSize"))?}else{D(255.0)}});
c.assign(v_directory_337,c.wait(c.method(this,S("readProfileSector"),&[c.get(v_feature_333.get(),S("index"))?,D(0.0),v_sectorSize_336.get()])?)?);
if c.truth(B(!c.eq(c.call(c.load("m_drivers_logitech_onboard_profiles",super::m_drivers_logitech_onboard_profiles::init,"profileCrc")?,U,&[c.val(v_directory_337)])?,c.call(c.load("m_drivers_logitech_onboard_profiles",super::m_drivers_logitech_onboard_profiles::init,"storedCrc")?,U,&[c.val(v_directory_337)])?))){{

return Err(c.new_(c.global("Error"),&[S("The profile directory failed its checksum; refusing to write.")])?);
}}
store(&v_updated_338,c.call(c.load("m_drivers_logitech_onboard_profiles",super::m_drivers_logitech_onboard_profiles::init,"setDirectoryEnabled")?,U,&[c.val(v_directory_337),c.val(v_sector_331),v_enabled_332.get()])?);
if c.truth(c.method(v_updated_338.get(),S("every"),&[c.func(v_callback_341,false,Some(this),&[v_directory_337])])?){{

return Ok(U);
}}
let _=c.wait(c.method(this,S("writeProfileSector"),&[c.get(v_feature_333.get(),S("index"))?,D(0.0),v_updated_338.get()])?)?;
store(&v_confirmed_339,c.wait(c.method(this,S("readProfileSector"),&[c.get(v_feature_333.get(),S("index"))?,D(0.0),v_sectorSize_336.get()])?)?);
store(&v_entry_340,c.method(c.call(c.load("m_drivers_logitech_onboard_profiles",super::m_drivers_logitech_onboard_profiles::init,"parseDirectory")?,U,&[v_confirmed_339.get()])?,S("find"),&[c.func(v_callback_344,false,Some(this),&[v_sector_331])])?);
if c.truth({let left=B(!c.truth(v_entry_340.get()));if !c.truth(left){B(!c.eq(c.get(v_entry_340.get(),S("enabled"))?,v_enabled_332.get()))}else{left}}){{

return Err(c.new_(c.global("Error"),&[S("The mouse did not confirm the new profile state.")])?);
}}
}
Ok(U)
}
// callback @ 1303
fn v_callback_363(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_factoryProfile_350=caps[0];
let v_byte_364=Cell::new(U);
let v_index_365=Cell::new(U);
store(&v_byte_364,arg(args,0));
store(&v_index_365,arg(args,1));
Ok(B(c.eq(v_byte_364.get(),c.get(c.val(v_factoryProfile_350),v_index_365.get())?)))
}
// callback @ 1307
fn v_callback_366(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_factoryProfile_350=caps[0];
let v_byte_367=Cell::new(U);
let v_index_368=Cell::new(U);
store(&v_byte_367,arg(args,0));
store(&v_index_368,arg(args,1));
Ok(B(c.eq(v_byte_367.get(),c.get(c.val(v_factoryProfile_350),v_index_368.get())?)))
}
// callback @ 1313
fn v_callback_369(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_directory_351=caps[0];
let v_byte_370=Cell::new(U);
let v_index_371=Cell::new(U);
store(&v_byte_370,arg(args,0));
store(&v_index_371,arg(args,1));
Ok(B(c.eq(v_byte_370.get(),c.get(c.val(v_directory_351),v_index_371.get())?)))
}
// callback @ 1320
fn v_callback_374(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_directory_351=caps[0];
let v_byte_375=Cell::new(U);
let v_index_376=Cell::new(U);
store(&v_byte_375,arg(args,0));
store(&v_index_376,arg(args,1));
Ok(B(c.eq(v_byte_375.get(),c.get(c.val(v_directory_351),v_index_376.get())?)))
}
// callback @ 1324
fn v_callback_377(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_updatedDirectory_355=caps[0];
let v_byte_378=Cell::new(U);
let v_index_379=Cell::new(U);
store(&v_byte_378,arg(args,0));
store(&v_index_379,arg(args,1));
Ok(B(c.eq(v_byte_378.get(),c.get(c.val(v_updatedDirectory_355),v_index_379.get())?)))
}
// callback @ 1339
fn v_callback_380(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(U)
}
// LogitechHidppClient_resetAllOnboardProfiles @ 1272
fn v_LogitechHidppClient_resetAllOnboardProfiles_346(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_feature_347=Cell::new(U);
let v_info_348=Cell::new(U);
let v_sectorSize_349=Cell::new(U);
let v_factoryProfile_350=c.slot(U);
let v_directory_351=c.slot(U);
let v_entries_352=Cell::new(U);
let v_firstSector_353=Cell::new(U);
let v_finished_354=Cell::new(U);
let _=c.wait(c.method(this,S("open"),&[])?)?;
store(&v_feature_347,c.wait(c.method(this,S("getFeature"),&[c.get(c.load("m_drivers_logitech_hidpp",super::m_drivers_logitech_hidpp::init,"FEATURE")?,S("onboardProfiles"))?])?)?);
if c.truth(B(!c.truth(c.get(v_feature_347.get(),S("index"))?))){{

return Err(c.new_(c.global("Error"),&[S("This Logitech mouse does not expose onboard-profile controls.")])?);
}}
store(&v_info_348,c.call(c.load("m_drivers_logitech_onboard_profiles",super::m_drivers_logitech_onboard_profiles::init,"parseProfilesInfo")?,U,&[c.wait(c.method(this,S("request"),&[c.get(v_feature_347.get(),S("index"))?,c.get(c.load("m_drivers_logitech_onboard_profiles",super::m_drivers_logitech_onboard_profiles::init,"PROFILE_FN")?,S("getInfo"))?])?)?])?);
store(&v_sectorSize_349,{if c.truth({let left=B(c.cmp(c.get(v_info_348.get(),S("sectorSize"))?,D(0.0))>0.0);if c.truth(left){B(c.cmp(c.get(v_info_348.get(),S("sectorSize"))?,D(1024.0))<=0.0)}else{left}}){c.get(v_info_348.get(),S("sectorSize"))?}else{D(255.0)}});
c.assign(v_factoryProfile_350,c.call(c.load("m_drivers_logitech_onboard_profiles",super::m_drivers_logitech_onboard_profiles::init,"factoryProfileForFormat")?,U,&[c.get(v_info_348.get(),S("profileFormatId"))?,v_sectorSize_349.get()])?);
if c.truth(B(!c.truth(c.val(v_factoryProfile_350)))){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("A complete factory reset has not been captured for profile format "),c.get(v_info_348.get(),S("profileFormatId"))?,S(".")])])?);
}}
if c.truth(B(!c.eq(c.call(c.load("m_drivers_logitech_onboard_profiles",super::m_drivers_logitech_onboard_profiles::init,"profileCrc")?,U,&[c.val(v_factoryProfile_350)])?,c.call(c.load("m_drivers_logitech_onboard_profiles",super::m_drivers_logitech_onboard_profiles::init,"storedCrc")?,U,&[c.val(v_factoryProfile_350)])?))){{

return Err(c.new_(c.global("Error"),&[S("The built-in factory profile failed its checksum; refusing to write.")])?);
}}
c.assign(v_directory_351,c.wait(c.method(this,S("readProfileSector"),&[c.get(v_feature_347.get(),S("index"))?,D(0.0),v_sectorSize_349.get()])?)?);
if c.truth(B(!c.eq(c.call(c.load("m_drivers_logitech_onboard_profiles",super::m_drivers_logitech_onboard_profiles::init,"profileCrc")?,U,&[c.val(v_directory_351)])?,c.call(c.load("m_drivers_logitech_onboard_profiles",super::m_drivers_logitech_onboard_profiles::init,"storedCrc")?,U,&[c.val(v_directory_351)])?))){{

return Err(c.new_(c.global("Error"),&[S("The profile directory failed its checksum; refusing to reset.")])?);
}}
store(&v_entries_352,c.call(c.load("m_drivers_logitech_onboard_profiles",super::m_drivers_logitech_onboard_profiles::init,"parseDirectory")?,U,&[c.val(v_directory_351)])?);
if c.truth(B(c.eq(c.get(v_entries_352.get(),S("length"))?,D(0.0)))){return Err(c.new_(c.global("Error"),&[S("The mouse reported no onboard profiles to reset.")])?);}
store(&v_firstSector_353,c.get(c.get(v_entries_352.get(),D(0.0))?,S("sector"))?);
let _=c.wait(c.method(this,S("setOnboardMode"),&[S("Host")])?)?;
store(&v_finished_354,B(false));
{let result=(||->Result<Flow,V>{{
let v_updatedDirectory_355=c.slot(U);
let v_confirmedDirectory_356=Cell::new(U);
let v_current_357=Cell::new(U);
let v_currentSector_358=Cell::new(U);
{'v_loop_359: for elem in c.items(v_entries_352.get())?{c.step()?;let v_entry_360=Cell::new(U);store(&v_entry_360,elem);'v_loop_359_next: {{
let v_existing_361=Cell::new(U);
let v_confirmed_362=Cell::new(U);
store(&v_existing_361,c.wait(c.method(this,S("readProfileSector"),&[c.get(v_feature_347.get(),S("index"))?,c.get(v_entry_360.get(),S("sector"))?,v_sectorSize_349.get()])?)?);
if c.truth(B(!c.truth(c.method(v_existing_361.get(),S("every"),&[c.func(v_callback_363,false,Some(this),&[v_factoryProfile_350])])?))){{

let _=c.wait(c.method(this,S("writeProfileSector"),&[c.get(v_feature_347.get(),S("index"))?,c.get(v_entry_360.get(),S("sector"))?,c.val(v_factoryProfile_350)])?)?;
}}
store(&v_confirmed_362,c.wait(c.method(this,S("readProfileSector"),&[c.get(v_feature_347.get(),S("index"))?,c.get(v_entry_360.get(),S("sector"))?,v_sectorSize_349.get()])?)?);
if c.truth(B(!c.truth(c.method(v_confirmed_362.get(),S("every"),&[c.func(v_callback_366,false,Some(this),&[v_factoryProfile_350])])?))){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("Profile "),c.get(v_entry_360.get(),S("sector"))?,S(" did not confirm its factory reset.")])])?);
}}
}}}}
c.assign(v_updatedDirectory_355,c.call(c.load("m_drivers_logitech_onboard_profiles",super::m_drivers_logitech_onboard_profiles::init,"setDirectoryEnabled")?,U,&[c.val(v_directory_351),v_firstSector_353.get(),B(true)])?);
if c.truth(B(!c.truth(c.method(c.val(v_updatedDirectory_355),S("every"),&[c.func(v_callback_369,false,Some(this),&[v_directory_351])])?))){{

let _=c.wait(c.method(this,S("writeProfileSector"),&[c.get(v_feature_347.get(),S("index"))?,D(0.0),c.val(v_updatedDirectory_355)])?)?;
}}
let _=c.wait(c.method(this,S("request"),&[c.get(v_feature_347.get(),S("index"))?,c.get(c.load("m_drivers_logitech_onboard_profiles",super::m_drivers_logitech_onboard_profiles::init,"PROFILE_FN")?,S("setCurrentProfile"))?,D((c.int(D((c.int(v_firstSector_353.get())>>(c.int(D(8.0))&31))as f64))&c.int(D(255.0)))as f64),D((c.int(v_firstSector_353.get())&c.int(D(255.0)))as f64)])?)?;
{'v_loop_372: for elem in c.items(v_entries_352.get())?{c.step()?;let v_entry_373=Cell::new(U);store(&v_entry_373,elem);'v_loop_372_next: {{

let _={c.assign(v_updatedDirectory_355,c.call(c.load("m_drivers_logitech_onboard_profiles",super::m_drivers_logitech_onboard_profiles::init,"setDirectoryEnabled")?,U,&[c.val(v_updatedDirectory_355),c.get(v_entry_373.get(),S("sector"))?,B(c.eq(c.get(v_entry_373.get(),S("sector"))?,v_firstSector_353.get()))])?)};
}}}}
if c.truth(B(!c.truth(c.method(c.val(v_updatedDirectory_355),S("every"),&[c.func(v_callback_374,false,Some(this),&[v_directory_351])])?))){{

let _=c.wait(c.method(this,S("writeProfileSector"),&[c.get(v_feature_347.get(),S("index"))?,D(0.0),c.val(v_updatedDirectory_355)])?)?;
}}
store(&v_confirmedDirectory_356,c.wait(c.method(this,S("readProfileSector"),&[c.get(v_feature_347.get(),S("index"))?,D(0.0),v_sectorSize_349.get()])?)?);
if c.truth(B(!c.truth(c.method(v_confirmedDirectory_356.get(),S("every"),&[c.func(v_callback_377,false,Some(this),&[v_updatedDirectory_355])])?))){{

return Err(c.new_(c.global("Error"),&[S("The mouse did not confirm the reset profile directory.")])?);
}}
let _=c.wait(c.method(this,S("setOnboardMode"),&[S("Onboard")])?)?;
store(&v_current_357,c.wait(c.method(this,S("request"),&[c.get(v_feature_347.get(),S("index"))?,c.get(c.load("m_drivers_logitech_onboard_profiles",super::m_drivers_logitech_onboard_profiles::init,"PROFILE_FN")?,S("getCurrentProfile"))?])?)?);
store(&v_currentSector_358,D((c.int(D((c.int({let left=c.get(v_current_357.get(),D(3.0))?;if left.nil(){D(0.0)}else{left}})<<(c.int(D(8.0))&31))as f64))|c.int({let left=c.get(v_current_357.get(),D(4.0))?;if left.nil(){D(0.0)}else{left}}))as f64));
if c.truth(B(!c.eq(v_currentSector_358.get(),v_firstSector_353.get()))){{

return Err(c.new_(c.global("Error"),&[S("The profiles were reset, but the mouse did not select the first profile.")])?);
}}
let _={store(&v_finished_354,B(true))};
}Ok(Flow::Next)})();{

if c.truth(B(!c.truth(v_finished_354.get()))){let _=c.wait(c.method(c.method(this,S("setOnboardMode"),&[S("Onboard")])?,S("catch"),&[c.func(v_callback_380,false,Some(this),&[])])?)?;}
}match result? {Flow::Next=>{},Flow::Return(v)=>{return Ok(v);},Flow::Break=>{unreachable!();},Flow::Continue=>{unreachable!();}}}
}
Ok(U)
}
// callback @ 1375
fn v_callback_391(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_entry_392=Cell::new(U);
store(&v_entry_392,arg(args,0));
Ok(c.get(v_entry_392.get(),S("sector"))?)
}
// callback @ 1389
fn v_callback_398(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_factoryProfile_385=caps[0];
let v_byte_399=Cell::new(U);
let v_index_400=Cell::new(U);
store(&v_byte_399,arg(args,0));
store(&v_index_400,arg(args,1));
Ok(B(c.eq(v_byte_399.get(),c.get(c.val(v_factoryProfile_385),v_index_400.get())?)))
}
// callback @ 1395
fn v_callback_401(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_factoryDirectory_386=caps[0];
let v_byte_402=Cell::new(U);
let v_index_403=Cell::new(U);
store(&v_byte_402,arg(args,0));
store(&v_index_403,arg(args,1));
Ok(B(c.eq(v_byte_402.get(),c.get(c.val(v_factoryDirectory_386),v_index_403.get())?)))
}
// callback @ 1408
fn v_callback_404(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(U)
}
// LogitechHidppClient_initializeBlankOnboardProfiles @ 1355
fn v_LogitechHidppClient_initializeBlankOnboardProfiles_381(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_feature_382=Cell::new(U);
let v_info_383=Cell::new(U);
let v_sectorSize_384=Cell::new(U);
let v_factoryProfile_385=c.slot(U);
let v_factoryDirectory_386=c.slot(U);
let v_existing_387=Cell::new(U);
let v_sectors_388=Cell::new(U);
let v_firstSector_389=Cell::new(U);
let v_finished_390=Cell::new(U);
let _=c.wait(c.method(this,S("open"),&[])?)?;
store(&v_feature_382,c.wait(c.method(this,S("getFeature"),&[c.get(c.load("m_drivers_logitech_hidpp",super::m_drivers_logitech_hidpp::init,"FEATURE")?,S("onboardProfiles"))?])?)?);
if c.truth(B(!c.truth(c.get(v_feature_382.get(),S("index"))?))){{

return Err(c.new_(c.global("Error"),&[S("This Logitech mouse does not expose onboard-profile controls.")])?);
}}
store(&v_info_383,c.call(c.load("m_drivers_logitech_onboard_profiles",super::m_drivers_logitech_onboard_profiles::init,"parseProfilesInfo")?,U,&[c.wait(c.method(this,S("request"),&[c.get(v_feature_382.get(),S("index"))?,c.get(c.load("m_drivers_logitech_onboard_profiles",super::m_drivers_logitech_onboard_profiles::init,"PROFILE_FN")?,S("getInfo"))?])?)?])?);
store(&v_sectorSize_384,{if c.truth({let left=B(c.cmp(c.get(v_info_383.get(),S("sectorSize"))?,D(0.0))>0.0);if c.truth(left){B(c.cmp(c.get(v_info_383.get(),S("sectorSize"))?,D(1024.0))<=0.0)}else{left}}){c.get(v_info_383.get(),S("sectorSize"))?}else{D(255.0)}});
c.assign(v_factoryProfile_385,c.call(c.load("m_drivers_logitech_onboard_profiles",super::m_drivers_logitech_onboard_profiles::init,"factoryProfileForFormat")?,U,&[c.get(v_info_383.get(),S("profileFormatId"))?,v_sectorSize_384.get()])?);
c.assign(v_factoryDirectory_386,c.call(c.load("m_drivers_logitech_onboard_profiles",super::m_drivers_logitech_onboard_profiles::init,"factoryDirectoryForFormat")?,U,&[c.get(v_info_383.get(),S("profileFormatId"))?,v_sectorSize_384.get()])?);
if c.truth({let left=B(!c.truth(c.val(v_factoryProfile_385)));if !c.truth(left){B(!c.truth(c.val(v_factoryDirectory_386)))}else{left}}){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("Factory profiles have not been captured for profile format "),c.get(v_info_383.get(),S("profileFormatId"))?,S(".")])])?);
}}
if c.truth({let left=B(!c.eq(c.call(c.load("m_drivers_logitech_onboard_profiles",super::m_drivers_logitech_onboard_profiles::init,"profileCrc")?,U,&[c.val(v_factoryProfile_385)])?,c.call(c.load("m_drivers_logitech_onboard_profiles",super::m_drivers_logitech_onboard_profiles::init,"storedCrc")?,U,&[c.val(v_factoryProfile_385)])?));if !c.truth(left){B(!c.eq(c.call(c.load("m_drivers_logitech_onboard_profiles",super::m_drivers_logitech_onboard_profiles::init,"profileCrc")?,U,&[c.val(v_factoryDirectory_386)])?,c.call(c.load("m_drivers_logitech_onboard_profiles",super::m_drivers_logitech_onboard_profiles::init,"storedCrc")?,U,&[c.val(v_factoryDirectory_386)])?))}else{left}}){{

return Err(c.new_(c.global("Error"),&[S("The built-in factory profiles failed their checksum; refusing to write.")])?);
}}
store(&v_existing_387,c.wait(c.method(this,S("readProfileSector"),&[c.get(v_feature_382.get(),S("index"))?,D(0.0),v_sectorSize_384.get()])?)?);
if c.truth(B(!c.truth(c.call(c.load("m_drivers_logitech_onboard_profiles",super::m_drivers_logitech_onboard_profiles::init,"isBlankDirectory")?,U,&[v_existing_387.get()])?))){{

return Err(c.new_(c.global("Error"),&[S("This mouse already has onboard profiles; use reset instead.")])?);
}}
store(&v_sectors_388,c.method(c.call(c.load("m_drivers_logitech_onboard_profiles",super::m_drivers_logitech_onboard_profiles::init,"parseDirectory")?,U,&[c.val(v_factoryDirectory_386)])?,S("map"),&[c.func(v_callback_391,false,Some(this),&[])])?);
if c.truth(B(c.cmp(c.get(v_info_383.get(),S("profileCount"))?,c.get(v_sectors_388.get(),S("length"))?)<0.0)){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("This mouse reports "),c.get(v_info_383.get(),S("profileCount"))?,S(" profiles but the captured factory layout has "),c.get(v_sectors_388.get(),S("length"))?,S("; refusing to write it.")])])?);
}}
store(&v_firstSector_389,c.get(v_sectors_388.get(),D(0.0))?);
let _=c.wait(c.method(this,S("setOnboardMode"),&[S("Host")])?)?;
store(&v_finished_390,B(false));
{let result=(||->Result<Flow,V>{{
let v_confirmedDirectory_393=Cell::new(U);
let v_current_394=Cell::new(U);
{'v_loop_395: for elem in c.items(v_sectors_388.get())?{c.step()?;let v_sector_396=Cell::new(U);store(&v_sector_396,elem);'v_loop_395_next: {{
let v_confirmed_397=Cell::new(U);
let _=c.wait(c.method(this,S("writeProfileSector"),&[c.get(v_feature_382.get(),S("index"))?,v_sector_396.get(),c.val(v_factoryProfile_385)])?)?;
store(&v_confirmed_397,c.wait(c.method(this,S("readProfileSector"),&[c.get(v_feature_382.get(),S("index"))?,v_sector_396.get(),v_sectorSize_384.get()])?)?);
if c.truth(B(!c.truth(c.method(v_confirmed_397.get(),S("every"),&[c.func(v_callback_398,false,Some(this),&[v_factoryProfile_385])])?))){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("Profile "),v_sector_396.get(),S(" did not confirm its factory image.")])])?);
}}
}}}}
let _=c.wait(c.method(this,S("writeProfileSector"),&[c.get(v_feature_382.get(),S("index"))?,D(0.0),c.val(v_factoryDirectory_386)])?)?;
store(&v_confirmedDirectory_393,c.wait(c.method(this,S("readProfileSector"),&[c.get(v_feature_382.get(),S("index"))?,D(0.0),v_sectorSize_384.get()])?)?);
if c.truth(B(!c.truth(c.method(v_confirmedDirectory_393.get(),S("every"),&[c.func(v_callback_401,false,Some(this),&[v_factoryDirectory_386])])?))){{

return Err(c.new_(c.global("Error"),&[S("The mouse did not confirm the new profile directory.")])?);
}}
let _=c.wait(c.method(this,S("request"),&[c.get(v_feature_382.get(),S("index"))?,c.get(c.load("m_drivers_logitech_onboard_profiles",super::m_drivers_logitech_onboard_profiles::init,"PROFILE_FN")?,S("setCurrentProfile"))?,D((c.int(D((c.int(v_firstSector_389.get())>>(c.int(D(8.0))&31))as f64))&c.int(D(255.0)))as f64),D((c.int(v_firstSector_389.get())&c.int(D(255.0)))as f64)])?)?;
let _=c.wait(c.method(this,S("setOnboardMode"),&[S("Onboard")])?)?;
store(&v_current_394,c.wait(c.method(this,S("request"),&[c.get(v_feature_382.get(),S("index"))?,c.get(c.load("m_drivers_logitech_onboard_profiles",super::m_drivers_logitech_onboard_profiles::init,"PROFILE_FN")?,S("getCurrentProfile"))?])?)?);
if c.truth(B(!c.eq(D((c.int(D((c.int({let left=c.get(v_current_394.get(),D(3.0))?;if left.nil(){D(0.0)}else{left}})<<(c.int(D(8.0))&31))as f64))|c.int({let left=c.get(v_current_394.get(),D(4.0))?;if left.nil(){D(0.0)}else{left}}))as f64),v_firstSector_389.get()))){{

return Err(c.new_(c.global("Error"),&[S("The profiles were created, but the mouse did not select the first one.")])?);
}}
let _={store(&v_finished_390,B(true))};
}Ok(Flow::Next)})();{

if c.truth(B(!c.truth(v_finished_390.get()))){let _=c.wait(c.method(c.method(this,S("setOnboardMode"),&[S("Onboard")])?,S("catch"),&[c.func(v_callback_404,false,Some(this),&[])])?)?;}
}match result? {Flow::Next=>{},Flow::Return(v)=>{return Ok(v);},Flow::Break=>{unreachable!();},Flow::Continue=>{unreachable!();}}}
}
Ok(U)
}
// LogitechHidppClient_openActiveProfile @ 1423
fn v_LogitechHidppClient_openActiveProfile_405(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_targetSector_406=Cell::new(U);
store(&v_targetSector_406,arg(args,0));
{
let v_feature_407=Cell::new(U);
let v_info_408=Cell::new(U);
let v_format_409=Cell::new(U);
let v_sector_410=Cell::new(U);
let v_sectorSize_411=Cell::new(U);
let v_profile_412=Cell::new(U);
store(&v_feature_407,c.wait(c.method(this,S("getFeature"),&[c.get(c.load("m_drivers_logitech_hidpp",super::m_drivers_logitech_hidpp::init,"FEATURE")?,S("onboardProfiles"))?])?)?);
if c.truth(B(!c.truth(c.get(v_feature_407.get(),S("index"))?))){{

return Err(c.new_(c.global("Error"),&[S("This mouse does not expose onboard-profile controls.")])?);
}}
store(&v_info_408,c.call(c.load("m_drivers_logitech_onboard_profiles",super::m_drivers_logitech_onboard_profiles::init,"parseProfilesInfo")?,U,&[c.wait(c.method(this,S("request"),&[c.get(v_feature_407.get(),S("index"))?,c.get(c.load("m_drivers_logitech_onboard_profiles",super::m_drivers_logitech_onboard_profiles::init,"PROFILE_FN")?,S("getInfo"))?])?)?])?);
store(&v_format_409,c.call(c.load("m_drivers_logitech_onboard_profiles",super::m_drivers_logitech_onboard_profiles::init,"describeProfileFormat")?,U,&[c.get(v_info_408.get(),S("profileFormatId"))?])?);
if c.truth(B(!c.truth(c.call(c.load("m_drivers_logitech_onboard_profiles",super::m_drivers_logitech_onboard_profiles::init,"isProfileWritable")?,U,&[c.get(v_format_409.get(),S("id"))?])?))){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("Profile format "),c.get(v_format_409.get(),S("id"))?,S(" profile-content writes have not been verified on hardware.")])])?);
}}
store(&v_sector_410,v_targetSector_406.get());
if c.truth(B(c.eq(v_sector_410.get(),U))){{
let v_active_413=Cell::new(U);
store(&v_active_413,c.wait(c.method(this,S("request"),&[c.get(v_feature_407.get(),S("index"))?,c.get(c.load("m_drivers_logitech_onboard_profiles",super::m_drivers_logitech_onboard_profiles::init,"PROFILE_FN")?,S("getCurrentProfile"))?])?)?);
let _={store(&v_sector_410,D((c.int(D((c.int({let left=c.get(v_active_413.get(),D(3.0))?;if left.nil(){D(0.0)}else{left}})<<(c.int(D(8.0))&31))as f64))|c.int({let left=c.get(v_active_413.get(),D(4.0))?;if left.nil(){D(0.0)}else{left}}))as f64))};
}}
if c.truth(B(!c.truth(v_sector_410.get()))){return Err(c.new_(c.global("Error"),&[S("The mouse reports no running profile.")])?);}
store(&v_sectorSize_411,{if c.truth({let left=B(c.cmp(c.get(v_info_408.get(),S("sectorSize"))?,D(0.0))>0.0);if c.truth(left){B(c.cmp(c.get(v_info_408.get(),S("sectorSize"))?,D(1024.0))<=0.0)}else{left}}){c.get(v_info_408.get(),S("sectorSize"))?}else{D(255.0)}});
store(&v_profile_412,c.wait(c.method(this,S("readProfileSector"),&[c.get(v_feature_407.get(),S("index"))?,v_sector_410.get(),v_sectorSize_411.get()])?)?);
if c.truth(B(!c.eq(c.call(c.load("m_drivers_logitech_onboard_profiles",super::m_drivers_logitech_onboard_profiles::init,"profileCrc")?,U,&[v_profile_412.get()])?,c.call(c.load("m_drivers_logitech_onboard_profiles",super::m_drivers_logitech_onboard_profiles::init,"storedCrc")?,U,&[v_profile_412.get()])?))){{

return Err(c.new_(c.global("Error"),&[S("The profile failed its checksum; refusing to write.")])?);
}}
return Ok(c.obj(&[(S("featureIndex"),c.get(v_feature_407.get(),S("index"))?),
(S("sector"),v_sector_410.get()),
(S("sectorSize"),v_sectorSize_411.get()),
(S("formatId"),c.get(v_format_409.get(),S("id"))?),
(S("profile"),v_profile_412.get())]));
}
Ok(U)
}
// LogitechHidppClient_ensureProfileLinkContext @ 1457
fn v_LogitechHidppClient_ensureProfileLinkContext_414(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_formatId_415=Cell::new(U);
store(&v_formatId_415,arg(args,0));
{
let v_firmware_416=Cell::new(U);
let v_identity_417=Cell::new(U);
if c.truth(B(c.eq(c.get(this,S("profileFormatId"))?,Null))){{

let _={let obj=this;let key=S("profileFormatId");c.set(obj,key,v_formatId_415.get())?};
if c.truth(B(c.eq('v_opt_418: {c.get({let optional=c.get(this,S("dpiOptionsCache"))?;if optional.nil(){break 'v_opt_418 U;}optional},S("length"))?},D(0.0)))){let _={let obj=this;let key=S("dpiOptionsCache");c.set(obj,key,Null)?};}
}}
if c.truth(c.get(this,S("linkIdentityRead"))?){return Ok(U);}
store(&v_firmware_416,c.wait(c.method(this,S("getFeature"),&[c.get(c.load("m_drivers_logitech_hidpp",super::m_drivers_logitech_hidpp::init,"FEATURE")?,S("firmware"))?])?)?);
if c.truth(B(!c.truth(c.get(v_firmware_416.get(),S("index"))?))){return Ok(U);}
store(&v_identity_417,c.wait(c.method(this,S("readIdentity"),&[c.get(v_firmware_416.get(),S("index"))?])?)?);
let _={let obj=this;let key=S("wiredConnection");c.set(obj,key,c.call(c.load("m_drivers_logitech_hidpp",super::m_drivers_logitech_hidpp::init,"isWiredHidppConnection")?,U,&[c.get(c.get(this,S("device"))?,S("productId"))?,c.get(v_identity_417.get(),S("transportIds"))?,c.get(this,S("isDirectConnect"))?])?)?};
let _={let obj=this;let key=S("usbTransportId");c.set(obj,key,{let left=c.get(c.get(v_identity_417.get(),S("transportIds"))?,S("USB"))?;if left.nil(){Null}else{left}})?};
let _={let obj=this;let key=S("linkIdentityRead");c.set(obj,key,B(true))?};
}
Ok(U)
}
// callback @ 1495
fn v_callback_450(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_entry_451=Cell::new(U);
store(&v_entry_451,arg(args,0));
Ok(c.get(v_entry_451.get(),S("sector"))?)
}
// callback @ 1515
fn v_callback_464(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_ownSector_443=caps[0];
let v_owner_444=caps[1];
let v_key_465=Cell::new(U);
let v_target_466=Cell::new(U);
let v_v_467=arg(args,0);store(&v_key_465,c.get(v_v_467,D(0.0))?);store(&v_target_466,c.get(v_v_467,D(1.0))?);
Ok({let left=B(c.eq(v_target_466.get(),c.val(v_ownSector_443)));if c.truth(left){B(!c.eq(v_key_465.get(),c.val(v_owner_444)))}else{left}})
}
// callback @ 1523
fn v_callback_478(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_candidate_475=caps[0];
let v_write_479=Cell::new(U);
store(&v_write_479,arg(args,0));
Ok(B(c.eq(c.get(v_write_479.get(),S("sector"))?,c.val(v_candidate_475))))
}
// callback @ 1554
fn v_callback_485(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_inUse_471=caps[0];
let v_candidate_486=Cell::new(U);
store(&v_candidate_486,arg(args,0));
Ok(B(!c.truth(c.method(c.val(v_inUse_471),S("has"),&[v_candidate_486.get()])?)))
}
// callback @ 1616
fn v_callback_504(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_profile_425=caps[0];
let v_byte_505=Cell::new(U);
let v_index_506=Cell::new(U);
store(&v_byte_505,arg(args,0));
store(&v_index_506,arg(args,1));
Ok(B(c.eq(v_byte_505.get(),c.get(c.val(v_profile_425),v_index_506.get())?)))
}
// callback @ 1624
fn v_callback_510(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_write_508=caps[0];
let v_byte_511=Cell::new(U);
let v_index_512=Cell::new(U);
store(&v_byte_511,arg(args,0));
store(&v_index_512,arg(args,1));
Ok(B(c.eq(v_byte_511.get(),c.get(c.get(c.val(v_write_508),S("bytes"))?,v_index_512.get())?)))
}
// callback @ 1631
fn v_callback_514(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_updated_427=caps[0];
let v_byte_515=Cell::new(U);
let v_index_516=Cell::new(U);
store(&v_byte_515,arg(args,0));
store(&v_index_516,arg(args,1));
Ok(B(c.eq(v_byte_515.get(),c.get(c.val(v_updated_427),v_index_516.get())?)))
}
// callback @ 1640
fn v_callback_518(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(U)
}
// callback @ 1642
fn v_callback_521(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(U)
}
// LogitechHidppClient_writeActiveProfile @ 1473
fn v_LogitechHidppClient_writeActiveProfile_419(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_values_420=Cell::new(U);
store(&v_values_420,arg(args,0));
{
let v_featureIndex_421=Cell::new(U);
let v_sector_422=Cell::new(U);
let v_sectorSize_423=Cell::new(U);
let v_formatId_424=Cell::new(U);
let v_profile_425=c.slot(U);
let v_rateLayout_426=Cell::new(U);
let v_updated_427=c.slot(U);
let v_macroWrites_428=Cell::new(U);
let v_profileChanged_429=Cell::new(U);
let v_attempted_430=Cell::new(U);
let v_profileAttempted_431=Cell::new(U);
let v_v_432=c.wait(c.method(this,S("openActiveProfile"),&[c.get(v_values_420.get(),S("sector"))?])?)?;store(&v_featureIndex_421,c.get(v_v_432,S("featureIndex"))?);store(&v_sector_422,c.get(v_v_432,S("sector"))?);store(&v_sectorSize_423,c.get(v_v_432,S("sectorSize"))?);store(&v_formatId_424,c.get(v_v_432,S("formatId"))?);c.assign(v_profile_425,c.get(v_v_432,S("profile"))?);
store(&v_rateLayout_426,c.call(c.load("m_drivers_logitech_onboard_profiles",super::m_drivers_logitech_onboard_profiles::init,"layoutForFormat")?,U,&[v_formatId_424.get()])?);
if c.truth({let left={let left={let left=c.get(v_values_420.get(),S("reportRateWirelessHz"))?;if c.truth(left){c.get(v_values_420.get(),S("reportRateWiredHz"))?}else{left}};if c.truth(left){B(!c.eq(c.get(v_values_420.get(),S("reportRateWirelessHz"))?,c.get(v_values_420.get(),S("reportRateWiredHz"))?))}else{left}};if c.truth(left){B(c.eq(c.get(v_rateLayout_426.get(),S("reportRateWireless"))?,c.get(v_rateLayout_426.get(),S("reportRateWired"))?))}else{left}}){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("Profile format "),v_formatId_424.get(),S(" stores one report rate for both links, so the wireless and wired rates must match.")])])?);
}}
if c.truth({let left={let left=c.get(v_values_420.get(),S("dpiStages"))?;if !c.truth(left){c.get(v_values_420.get(),S("reportRateWirelessHz"))?}else{left}};if !c.truth(left){c.get(v_values_420.get(),S("reportRateWiredHz"))?}else{left}}){{

let _=c.wait(c.method(this,S("ensureProfileLinkContext"),&[v_formatId_424.get()])?)?;
}}
if c.truth({let left='v_opt_433: {c.get({let optional=c.get(v_values_420.get(),S("buttonMacros"))?;if optional.nil(){break 'v_opt_433 U;}optional},S("length"))?};if c.truth(left){B(!c.truth(c.call(c.load("m_drivers_logitech_onboard_profiles",super::m_drivers_logitech_onboard_profiles::init,"supportsOnboardMacros")?,U,&[v_formatId_424.get()])?))}else{left}}){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("Onboard macros have not been verified on profile format "),v_formatId_424.get(),S(".")])])?);
}}
c.assign(v_updated_427,c.method(c.val(v_profile_425),S("slice"),&[])?);
store(&v_macroWrites_428,c.list(&[]));
{'v_loop_434: for elem in c.items({let left=c.get(v_values_420.get(),S("buttonMacros"))?;if left.nil(){c.list(&[])}else{left}})?{c.step()?;let v_macro_435=Cell::new(U);store(&v_macro_435,elem);'v_loop_434_next: {{
let v_info_436=Cell::new(U);
let v_directoryBytes_437=Cell::new(U);
let v_profileSectors_438=Cell::new(U);
let v_references_439=Cell::new(U);
let v_referenced_440=Cell::new(U);
let v_currentAssignments_441=Cell::new(U);
let v_currentMacro_442=Cell::new(U);
let v_ownSector_443=c.slot(U);
let v_owner_444=c.slot(U);
let v_shared_445=Cell::new(U);
let v_macroSector_446=Cell::new(U);
let v_rejected_447=Cell::new(U);
let v_backup_448=Cell::new(U);
let v_encoded_449=Cell::new(U);
store(&v_info_436,c.call(c.load("m_drivers_logitech_onboard_profiles",super::m_drivers_logitech_onboard_profiles::init,"parseProfilesInfo")?,U,&[c.wait(c.method(this,S("request"),&[v_featureIndex_421.get(),c.get(c.load("m_drivers_logitech_onboard_profiles",super::m_drivers_logitech_onboard_profiles::init,"PROFILE_FN")?,S("getInfo"))?])?)?])?);
if c.truth(B(c.eq(c.get(v_info_436.get(),S("macroFormatId"))?,D(0.0)))){return Err(c.new_(c.global("Error"),&[S("This mouse does not advertise onboard macro storage.")])?);}
store(&v_directoryBytes_437,c.wait(c.method(this,S("readProfileSector"),&[v_featureIndex_421.get(),D(0.0),c.method(c.global("Math"),S("min"),&[v_sectorSize_423.get(),D(64.0)])?])?)?);
store(&v_profileSectors_438,c.new_(c.global("Set"),&[c.method(c.call(c.load("m_drivers_logitech_onboard_profiles",super::m_drivers_logitech_onboard_profiles::init,"parseDirectory")?,U,&[v_directoryBytes_437.get()])?,S("map"),&[c.func(v_callback_450,false,Some(this),&[])])?])?);
store(&v_references_439,c.new_(c.global("Map"),&[])?);
{'v_loop_452: for elem in c.items(v_profileSectors_438.get())?{c.step()?;let v_profileSector_453=Cell::new(U);store(&v_profileSector_453,elem);'v_loop_452_next: {{
let v_raw_454=Cell::new(U);
let v_decoded_455=Cell::new(U);
store(&v_raw_454,c.wait(c.method(this,S("readProfileSector"),&[v_featureIndex_421.get(),v_profileSector_453.get(),v_sectorSize_423.get()])?)?);
store(&v_decoded_455,c.call(c.load("m_drivers_logitech_onboard_profiles",super::m_drivers_logitech_onboard_profiles::init,"decodeOnboardProfile")?,U,&[v_raw_454.get(),v_formatId_424.get(),c.obj(&[(S("sector"),v_profileSector_453.get()),
(S("enabled"),B(true))]),B(false)])?);
{'v_loop_456: for elem in c.items(c.list(&[c.list(&[S("primary"),c.get(v_decoded_455.get(),S("buttonAssignments"))?]),c.list(&[S("g-shift"),c.get(v_decoded_455.get(),S("gShiftAssignments"))?])]))?{c.step()?;let v_layer_457=Cell::new(U);
let v_assignments_458=Cell::new(U);let v_v_459=elem;store(&v_layer_457,c.get(v_v_459,D(0.0))?);store(&v_assignments_458,c.get(v_v_459,D(1.0))?);'v_loop_456_next: {{

{'v_loop_460: for elem in c.items(v_assignments_458.get())?{c.step()?;let v_assignment_461=Cell::new(U);store(&v_assignment_461,elem);'v_loop_460_next: {{
let v_target_462=Cell::new(U);
store(&v_target_462,c.call(c.load("m_drivers_logitech_onboard_profiles",super::m_drivers_logitech_onboard_profiles::init,"macroSectorOf")?,U,&[c.get(v_assignment_461.get(),S("raw"))?])?);
if c.truth(v_target_462.get()){let _=c.method(v_references_439.get(),S("set"),&[c.concat(&[S(""),v_profileSector_453.get(),S(":"),v_layer_457.get(),S(":"),c.get(v_assignment_461.get(),S("button"))?,S("")]),v_target_462.get()])?;}
}}}}
}}}}
}}}}
store(&v_referenced_440,c.new_(c.global("Set"),&[c.method(v_references_439.get(),S("values"),&[])?])?);
store(&v_currentAssignments_441,{if c.truth(B(c.eq(c.get(v_macro_435.get(),S("layer"))?,S("primary")))){c.get(c.call(c.load("m_drivers_logitech_onboard_profiles",super::m_drivers_logitech_onboard_profiles::init,"decodeOnboardProfile")?,U,&[c.val(v_updated_427),v_formatId_424.get(),c.obj(&[(S("sector"),v_sector_422.get()),
(S("enabled"),B(true))]),B(false)])?,S("buttonAssignments"))?}else{c.get(c.call(c.load("m_drivers_logitech_onboard_profiles",super::m_drivers_logitech_onboard_profiles::init,"decodeOnboardProfile")?,U,&[c.val(v_updated_427),v_formatId_424.get(),c.obj(&[(S("sector"),v_sector_422.get()),
(S("enabled"),B(true))]),B(false)])?,S("gShiftAssignments"))?}});
store(&v_currentMacro_442,'v_opt_463: {c.get({let optional=c.get(v_currentAssignments_441.get(),c.get(v_macro_435.get(),S("button"))?)?;if optional.nil(){break 'v_opt_463 U;}optional},S("raw"))?});
c.assign(v_ownSector_443,c.call(c.load("m_drivers_logitech_onboard_profiles",super::m_drivers_logitech_onboard_profiles::init,"macroSectorOf")?,U,&[v_currentMacro_442.get()])?);
c.assign(v_owner_444,c.concat(&[S(""),v_sector_422.get(),S(":"),c.get(v_macro_435.get(),S("layer"))?,S(":"),c.get(v_macro_435.get(),S("button"))?,S("")]));
store(&v_shared_445,c.method(c.list(&{let mut v_v_468=Vec::new();v_v_468.extend(c.items(v_references_439.get())?);v_v_468}),S("some"),&[c.func(v_callback_464,false,Some(this),&[v_ownSector_443,v_owner_444])])?);
store(&v_macroSector_446,{if c.truth({let left={let left={let left={let left={let left=c.val(v_ownSector_443);if c.truth(left){B(c.cmp(c.val(v_ownSector_443),c.get(v_info_436.get(),S("profileCount"))?)>0.0)}else{left}};if c.truth(left){B(c.cmp(c.val(v_ownSector_443),c.get(v_info_436.get(),S("sectorCount"))?)<0.0)}else{left}};if c.truth(left){B(c.eq('v_opt_469: {c.get({let optional=v_currentMacro_442.get();if optional.nil(){break 'v_opt_469 U;}optional},D(3.0))?},D(0.0)))}else{left}};if c.truth(left){B(!c.truth(v_shared_445.get()))}else{left}};if c.truth(left){B(!c.truth(c.method(v_profileSectors_438.get(),S("has"),&[c.val(v_ownSector_443)])?))}else{left}}){c.val(v_ownSector_443)}else{U}});
store(&v_rejected_447,c.list(&[]));
if c.truth(B(!c.truth(v_macroSector_446.get()))){{
let v_dead_470=Cell::new(U);
let v_inUse_471=c.slot(U);
let v_queue_472=Cell::new(U);
let v_readable_473=Cell::new(U);
store(&v_dead_470,c.list(&[]));
{let v_candidate_475=c.slot(U);c.assign(v_candidate_475,c.add(c.get(v_info_436.get(),S("profileCount"))?,D(1.0)));'v_loop_474: while c.truth(B(c.cmp(c.val(v_candidate_475),c.get(v_info_436.get(),S("sectorCount"))?)<0.0)){c.step()?;'v_loop_474_next: {{
let v_reason_476=Cell::new(U);
let v_bytes_477=Cell::new(U);
store(&v_reason_476,{if c.truth(c.method(v_profileSectors_438.get(),S("has"),&[c.val(v_candidate_475)])?){S("is a profile")}else{{if c.truth(c.method(v_referenced_440.get(),S("has"),&[c.val(v_candidate_475)])?){S("in use")}else{{if c.truth(c.method(v_macroWrites_428.get(),S("some"),&[c.func(v_callback_478,false,Some(this),&[v_candidate_475])])?){S("taken by this save")}else{Null}}}}}});
if c.truth(v_reason_476.get()){{

let _=c.method(v_rejected_447.get(),S("push"),&[c.concat(&[S(""),c.val(v_candidate_475),S(" "),v_reason_476.get(),S("")])])?;
break 'v_loop_474_next;
}}
store(&v_bytes_477,c.wait(c.method(this,S("readProfileSector"),&[v_featureIndex_421.get(),c.val(v_candidate_475),v_sectorSize_423.get()])?)?);
if c.truth(c.call(c.load("m_drivers_logitech_onboard_profiles",super::m_drivers_logitech_onboard_profiles::init,"isBlankSector")?,U,&[v_bytes_477.get()])?){{

let _={store(&v_macroSector_446,c.val(v_candidate_475))};
break 'v_loop_474;
}}
if c.truth(c.call(c.load("m_drivers_logitech_onboard_profiles",super::m_drivers_logitech_onboard_profiles::init,"macroJumpTargets")?,U,&[v_bytes_477.get()])?){let _=c.method(v_dead_470.get(),S("push"),&[c.val(v_candidate_475)])?;}
let _=c.method(v_rejected_447.get(),S("push"),&[c.concat(&[S(""),c.val(v_candidate_475),S(" holds data")])])?;
}}let _={let old=c.val(v_candidate_475);let new=c.add(old,D(1.0));c.assign(v_candidate_475,new);new};}}
c.assign(v_inUse_471,c.new_(c.global("Set"),&[])?);
store(&v_queue_472,c.list(&{let mut v_v_480=Vec::new();v_v_480.extend(c.items(v_referenced_440.get())?);v_v_480}));
store(&v_readable_473,{let left=B(!c.truth(v_macroSector_446.get()));if c.truth(left){B(c.cmp(c.get(v_dead_470.get(),S("length"))?,D(0.0))>0.0)}else{left}});
{'v_loop_481: while c.truth({let left=v_readable_473.get();if c.truth(left){c.get(v_queue_472.get(),S("length"))?}else{left}}){c.step()?;'v_loop_481_next: {{
let v_next_482=Cell::new(U);
let v_targets_483=Cell::new(U);
store(&v_next_482,c.method(v_queue_472.get(),S("pop"),&[])?);
if c.truth(c.method(c.val(v_inUse_471),S("has"),&[v_next_482.get()])?){break 'v_loop_481_next;}
let _=c.method(c.val(v_inUse_471),S("add"),&[v_next_482.get()])?;
if c.truth({let left={let left=B(c.cmp(v_next_482.get(),c.get(v_info_436.get(),S("profileCount"))?)<=0.0);if !c.truth(left){B(c.cmp(v_next_482.get(),c.get(v_info_436.get(),S("sectorCount"))?)>=0.0)}else{left}};if !c.truth(left){c.method(v_profileSectors_438.get(),S("has"),&[v_next_482.get()])?}else{left}}){break 'v_loop_481_next;}
store(&v_targets_483,c.call(c.load("m_drivers_logitech_onboard_profiles",super::m_drivers_logitech_onboard_profiles::init,"macroJumpTargets")?,U,&[c.wait(c.method(this,S("readProfileSector"),&[v_featureIndex_421.get(),v_next_482.get(),v_sectorSize_423.get()])?)?])?);
if c.truth(v_targets_483.get()){let _=c.method(v_queue_472.get(),S("push"),&{let mut v_v_484=Vec::new();v_v_484.extend(c.items(v_targets_483.get())?);v_v_484})?;}else{let _={store(&v_readable_473,B(false))};}
}}}}
if c.truth(v_readable_473.get()){let _={store(&v_macroSector_446,c.method(v_dead_470.get(),S("find"),&[c.func(v_callback_485,false,Some(this),&[v_inUse_471])])?)};}
}}
if c.truth(B(!c.truth(v_macroSector_446.get()))){return Err(c.new_(c.global("Error"),&[c.concat(&[S("No free onboard macro sector is available"),{if c.truth(c.get(v_rejected_447.get(),S("length"))?){c.concat(&[S(" ("),c.method(v_rejected_447.get(),S("join"),&[S(", ")])?,S(")")])}else{S("")}},S(".")])])?);}
store(&v_backup_448,c.wait(c.method(this,S("readProfileSector"),&[v_featureIndex_421.get(),v_macroSector_446.get(),v_sectorSize_423.get()])?)?);
store(&v_encoded_449,c.call(c.load("m_drivers_logitech_onboard_profiles",super::m_drivers_logitech_onboard_profiles::init,"encodeMacroSector")?,U,&[v_sectorSize_423.get(),c.get(v_macro_435.get(),S("steps"))?,v_macro_435.get()])?);
let _={c.assign(v_updated_427,c.call(c.load("m_drivers_logitech_onboard_profiles",super::m_drivers_logitech_onboard_profiles::init,"encodeMacroButtonAssignment")?,U,&[c.val(v_updated_427),v_formatId_424.get(),c.get(v_macro_435.get(),S("layer"))?,c.get(v_macro_435.get(),S("button"))?,v_macroSector_446.get()])?)};
let _=c.method(v_macroWrites_428.get(),S("push"),&[c.obj(&[(S("sector"),v_macroSector_446.get()),
(S("bytes"),v_encoded_449.get()),
(S("backup"),v_backup_448.get())])])?;
}}}}
if c.truth({let left=B(!c.eq(c.get(v_values_420.get(),S("bunnyHoppingMs"))?,Null));if c.truth(left){B(!c.eq(c.get(v_values_420.get(),S("bunnyHoppingMs"))?,U))}else{left}}){{
let v_invalid_487=Cell::new(U);
let v_offset_488=Cell::new(U);
store(&v_invalid_487,c.call(c.load("m_drivers_logitech_onboard_profiles",super::m_drivers_logitech_onboard_profiles::init,"validateBunnyHoppingMs")?,U,&[c.get(v_values_420.get(),S("bunnyHoppingMs"))?])?);
if c.truth(v_invalid_487.get()){return Err(c.new_(c.global("Error"),&[v_invalid_487.get()])?);}
store(&v_offset_488,c.get(c.call(c.load("m_drivers_logitech_onboard_profiles",super::m_drivers_logitech_onboard_profiles::init,"layoutForFormat")?,U,&[v_formatId_424.get()])?,S("bunnyHopping"))?);
if c.truth(B(c.eq(v_offset_488.get(),Null))){{

return Err(c.new_(c.global("Error"),&[S("This profile format has no bunny-hop setting.")])?);
}}
let _={let obj=c.val(v_updated_427);let key=v_offset_488.get();c.set(obj,key,D(c.num(c.get(v_values_420.get(),S("bunnyHoppingMs"))?)/c.num(D(10.0))))?};
}}
if c.truth(c.get(v_values_420.get(),S("dpiStages"))?){{
let v_liveDpiOptions_489=Cell::new(U);
let v_dpiCapabilities_490=Cell::new(U);
let v_invalid_491=Cell::new(U);
let v_writeLod_492=Cell::new(U);
store(&v_liveDpiOptions_489,c.wait(c.method(this,S("getDpiOptions"),&[])?)?);
store(&v_dpiCapabilities_490,c.call(c.load("m_drivers_logitech_onboard_profiles",super::m_drivers_logitech_onboard_profiles::init,"dpiStageCapabilitiesForOptions")?,U,&[c.get(c.call(c.load("m_drivers_logitech_onboard_profiles",super::m_drivers_logitech_onboard_profiles::init,"capabilitiesForFormat")?,U,&[v_formatId_424.get()])?,S("dpiStages"))?,v_liveDpiOptions_489.get()])?);
store(&v_invalid_491,c.call(c.load("m_drivers_logitech_onboard_profiles",super::m_drivers_logitech_onboard_profiles::init,"validateDpiStagePlan")?,U,&[c.get(v_values_420.get(),S("dpiStages"))?,v_dpiCapabilities_490.get(),B(!c.truth(c.call(c.load("m_drivers_logitech_onboard_profiles",super::m_drivers_logitech_onboard_profiles::init,"isBaseV6")?,U,&[v_formatId_424.get()])?)),B(!c.eq(c.get(c.call(c.load("m_drivers_logitech_onboard_profiles",super::m_drivers_logitech_onboard_profiles::init,"layoutForFormat")?,U,&[v_formatId_424.get()])?,S("dpiY"))?,Null))])?);
if c.truth(v_invalid_491.get()){return Err(c.new_(c.global("Error"),&[v_invalid_491.get()])?);}
{'v_loop_493: for elem in c.items(c.method(c.get(c.get(v_values_420.get(),S("dpiStages"))?,S("stages"))?,S("entries"),&[])?)?{c.step()?;let v_index_494=Cell::new(U);
let v_stage_495=Cell::new(U);let v_v_496=elem;store(&v_index_494,c.get(v_v_496,D(0.0))?);store(&v_stage_495,c.get(v_v_496,D(1.0))?);'v_loop_493_next: {{

if c.truth({let left=B(!c.truth(c.method(v_liveDpiOptions_489.get(),S("includes"),&[c.get(v_stage_495.get(),S("x"))?])?));if !c.truth(left){B(!c.truth(c.method(v_liveDpiOptions_489.get(),S("includes"),&[c.get(v_stage_495.get(),S("y"))?])?))}else{left}}){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("Slot "),c.add(v_index_494.get(),D(1.0)),S(" uses a DPI value the connected mouse did not advertise.")])])?);
}}
}}}}
store(&v_writeLod_492,c.call(c.load("m_drivers_logitech_onboard_profiles",super::m_drivers_logitech_onboard_profiles::init,"isLodWritableForProduct")?,U,&[v_formatId_424.get(),c.get(c.get(this,S("device"))?,S("productId"))?])?);
let _={c.assign(v_updated_427,c.call(c.load("m_drivers_logitech_onboard_profiles",super::m_drivers_logitech_onboard_profiles::init,"encodeDpiStages")?,U,&[c.val(v_updated_427),v_formatId_424.get(),c.get(v_values_420.get(),S("dpiStages"))?,v_dpiCapabilities_490.get(),v_writeLod_492.get()])?)};
}}
if c.truth(c.get(v_values_420.get(),S("reportRateWirelessHz"))?){{
let v_liveRates_497=Cell::new(U);
let v_allowed_498=Cell::new(U);
store(&v_liveRates_497,c.wait(c.method(this,S("getSupportedPollingRateOptions"),&[])?)?);
store(&v_allowed_498,c.call(c.load("m_drivers_logitech_onboard_profiles",super::m_drivers_logitech_onboard_profiles::init,"reportRatesForDevice")?,U,&[c.call(c.load("m_drivers_logitech_onboard_profiles",super::m_drivers_logitech_onboard_profiles::init,"reportRateCapabilitiesFor")?,U,&[v_formatId_424.get(),c.get(this,S("usbTransportId"))?])?,S("wireless"),v_liveRates_497.get(),{if c.truth(c.get(this,S("wiredConnection"))?){S("wired")}else{S("wireless")}},B(!c.truth(c.call(c.load("m_drivers_logitech_onboard_profiles",super::m_drivers_logitech_onboard_profiles::init,"isBaseV6")?,U,&[v_formatId_424.get()])?))])?);
if c.truth(B(!c.truth(c.method(v_allowed_498.get(),S("includes"),&[c.get(v_values_420.get(),S("reportRateWirelessHz"))?])?))){{

return Err(c.new_(c.global("Error"),&[S("The connected mouse did not advertise that profile report rate.")])?);
}}
let _={c.assign(v_updated_427,c.call(c.load("m_drivers_logitech_onboard_profiles",super::m_drivers_logitech_onboard_profiles::init,"encodeReportRate")?,U,&[c.val(v_updated_427),v_formatId_424.get(),S("wireless"),c.get(v_values_420.get(),S("reportRateWirelessHz"))?,c.call(c.load("m_drivers_logitech_onboard_profiles",super::m_drivers_logitech_onboard_profiles::init,"reportRateCapabilitiesFor")?,U,&[v_formatId_424.get(),c.get(this,S("usbTransportId"))?])?])?)};
}}
if c.truth(c.get(v_values_420.get(),S("reportRateWiredHz"))?){{
let v_liveRates_499=Cell::new(U);
let v_allowed_500=Cell::new(U);
store(&v_liveRates_499,c.wait(c.method(this,S("getSupportedPollingRateOptions"),&[])?)?);
store(&v_allowed_500,c.call(c.load("m_drivers_logitech_onboard_profiles",super::m_drivers_logitech_onboard_profiles::init,"reportRatesForDevice")?,U,&[c.call(c.load("m_drivers_logitech_onboard_profiles",super::m_drivers_logitech_onboard_profiles::init,"reportRateCapabilitiesFor")?,U,&[v_formatId_424.get(),c.get(this,S("usbTransportId"))?])?,S("wired"),v_liveRates_499.get(),{if c.truth(c.get(this,S("wiredConnection"))?){S("wired")}else{S("wireless")}},B(!c.truth(c.call(c.load("m_drivers_logitech_onboard_profiles",super::m_drivers_logitech_onboard_profiles::init,"isBaseV6")?,U,&[v_formatId_424.get()])?))])?);
if c.truth(B(!c.truth(c.method(v_allowed_500.get(),S("includes"),&[c.get(v_values_420.get(),S("reportRateWiredHz"))?])?))){{

return Err(c.new_(c.global("Error"),&[S("The connected mouse did not advertise that profile report rate.")])?);
}}
let _={c.assign(v_updated_427,c.call(c.load("m_drivers_logitech_onboard_profiles",super::m_drivers_logitech_onboard_profiles::init,"encodeReportRate")?,U,&[c.val(v_updated_427),v_formatId_424.get(),S("wired"),c.get(v_values_420.get(),S("reportRateWiredHz"))?,c.call(c.load("m_drivers_logitech_onboard_profiles",super::m_drivers_logitech_onboard_profiles::init,"reportRateCapabilitiesFor")?,U,&[v_formatId_424.get(),c.get(this,S("usbTransportId"))?])?])?)};
}}
if c.truth({let left=B(!c.eq(c.get(v_values_420.get(),S("name"))?,Null));if c.truth(left){B(!c.eq(c.get(v_values_420.get(),S("name"))?,U))}else{left}}){{

let _={c.assign(v_updated_427,c.call(c.load("m_drivers_logitech_onboard_profiles",super::m_drivers_logitech_onboard_profiles::init,"encodeProfileName")?,U,&[c.val(v_updated_427),v_formatId_424.get(),c.get(v_values_420.get(),S("name"))?])?)};
}}
{'v_loop_501: for elem in c.items({let left=c.get(v_values_420.get(),S("buttonAssignments"))?;if left.nil(){c.list(&[])}else{left}})?{c.step()?;let v_assignment_502=Cell::new(U);store(&v_assignment_502,elem);'v_loop_501_next: {{

let _={c.assign(v_updated_427,c.call(c.load("m_drivers_logitech_onboard_profiles",super::m_drivers_logitech_onboard_profiles::init,"encodeButtonAssignment")?,U,&[c.val(v_updated_427),v_formatId_424.get(),c.get(v_assignment_502.get(),S("layer"))?,c.get(v_assignment_502.get(),S("button"))?,c.get(v_assignment_502.get(),S("binding"))?])?)};
}}}}
if c.truth('v_opt_503: {c.get({let optional=c.get(v_values_420.get(),S("analogButtons"))?;if optional.nil(){break 'v_opt_503 U;}optional},S("length"))?}){{

let _={c.assign(v_updated_427,c.call(c.load("m_drivers_logitech_onboard_profiles",super::m_drivers_logitech_onboard_profiles::init,"encodeAnalogButtons")?,U,&[c.val(v_updated_427),v_formatId_424.get(),c.get(v_values_420.get(),S("analogButtons"))?])?)};
}}
let _=c.call(c.load("m_drivers_logitech_onboard_profiles",super::m_drivers_logitech_onboard_profiles::init,"applyCrc")?,U,&[c.val(v_updated_427)])?;
store(&v_profileChanged_429,B(!c.truth(c.method(c.val(v_updated_427),S("every"),&[c.func(v_callback_504,false,Some(this),&[v_profile_425])])?)));
store(&v_attempted_430,c.list(&[]));
store(&v_profileAttempted_431,B(false));
{let result=match (||->Result<Flow,V>{{

{'v_loop_507: for elem in c.items(v_macroWrites_428.get())?{c.step()?;let v_write_508=c.slot(U);c.assign(v_write_508,elem);'v_loop_507_next: {{
let v_stored_509=Cell::new(U);
let _=c.method(v_attempted_430.get(),S("unshift"),&[c.val(v_write_508)])?;
let _=c.wait(c.method(this,S("writeProfileSector"),&[v_featureIndex_421.get(),c.get(c.val(v_write_508),S("sector"))?,c.get(c.val(v_write_508),S("bytes"))?])?)?;
store(&v_stored_509,c.wait(c.method(this,S("readProfileSector"),&[v_featureIndex_421.get(),c.get(c.val(v_write_508),S("sector"))?,v_sectorSize_423.get()])?)?);
if c.truth(B(!c.truth(c.method(v_stored_509.get(),S("every"),&[c.func(v_callback_510,false,Some(this),&[v_write_508])])?))){return Err(c.new_(c.global("Error"),&[S("The mouse did not store the macro as written.")])?);}
}}}}
if c.truth(v_profileChanged_429.get()){{
let v_confirmed_513=Cell::new(U);
let _={store(&v_profileAttempted_431,B(true))};
let _=c.wait(c.method(this,S("writeProfileSector"),&[v_featureIndex_421.get(),v_sector_422.get(),c.val(v_updated_427)])?)?;
store(&v_confirmed_513,c.wait(c.method(this,S("readProfileSector"),&[v_featureIndex_421.get(),v_sector_422.get(),v_sectorSize_423.get()])?)?);
if c.truth(B(!c.truth(c.method(v_confirmed_513.get(),S("every"),&[c.func(v_callback_514,false,Some(this),&[v_updated_427])])?))){{

return Err(c.new_(c.global("Error"),&[S("The mouse did not store the profile as written.")])?);
}}
}}
}Ok(Flow::Next)})(){Err(caught)=>(||->Result<Flow,V>{let v_error_517=Cell::new(U);store(&v_error_517,caught);{

if c.truth(v_profileAttempted_431.get()){let _=c.wait(c.method(c.method(this,S("writeProfileSector"),&[v_featureIndex_421.get(),v_sector_422.get(),c.val(v_profile_425)])?,S("catch"),&[c.func(v_callback_518,false,Some(this),&[])])?)?;}
{'v_loop_519: for elem in c.items(v_attempted_430.get())?{c.step()?;let v_write_520=Cell::new(U);store(&v_write_520,elem);'v_loop_519_next: {{

let _=c.wait(c.method(c.method(this,S("writeProfileSector"),&[v_featureIndex_421.get(),c.get(v_write_520.get(),S("sector"))?,c.get(v_write_520.get(),S("backup"))?])?,S("catch"),&[c.func(v_callback_521,false,Some(this),&[])])?)?;
}}}}
return Err(v_error_517.get());
}Ok(Flow::Next)})(),other=>other};match result? {Flow::Next=>{},Flow::Return(v)=>{return Ok(v);},Flow::Break=>{unreachable!();},Flow::Continue=>{unreachable!();}}}
if c.truth(c.get(v_values_420.get(),S("dpiStages"))?){let _=c.wait(c.method(this,S("leaveRemovedDpiStage"),&[v_featureIndex_421.get(),v_sector_422.get(),c.get(v_values_420.get(),S("dpiStages"))?])?)?;}
}
Ok(U)
}
// callback @ 1655
fn v_callback_529(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(Null)
}
// callback @ 1658
fn v_callback_530(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(Null)
}
// callback @ 1662
fn v_callback_532(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_cause_533=Cell::new(U);
store(&v_cause_533,arg(args,0));
{

return Err(c.new_(c.global("Error"),&[S("The profile was saved, but the mouse is still on a DPI stage that no longer exists. Press its DPI button to leave it."),c.obj(&[(S("cause"),v_cause_533.get())])])?);
}
Ok(U)
}
// LogitechHidppClient_leaveRemovedDpiStage @ 1654
fn v_LogitechHidppClient_leaveRemovedDpiStage_522(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_featureIndex_523=Cell::new(U);
let v_sector_524=Cell::new(U);
let v_plan_525=Cell::new(U);
store(&v_featureIndex_523,arg(args,0));
store(&v_sector_524,arg(args,1));
store(&v_plan_525,arg(args,2));
{
let v_current_526=Cell::new(U);
let v_reply_527=Cell::new(U);
let v_index_528=Cell::new(U);
store(&v_current_526,c.wait(c.method(c.method(this,S("request"),&[v_featureIndex_523.get(),c.get(c.load("m_drivers_logitech_onboard_profiles",super::m_drivers_logitech_onboard_profiles::init,"PROFILE_FN")?,S("getCurrentProfile"))?])?,S("catch"),&[c.func(v_callback_529,false,Some(this),&[])])?)?);
if c.truth({let left=B(!c.truth(v_current_526.get()));if !c.truth(left){B(!c.eq(D((c.int(D((c.int({let left=c.get(v_current_526.get(),D(3.0))?;if left.nil(){D(0.0)}else{left}})<<(c.int(D(8.0))&31))as f64))|c.int({let left=c.get(v_current_526.get(),D(4.0))?;if left.nil(){D(0.0)}else{left}}))as f64),v_sector_524.get()))}else{left}}){return Ok(U);}
store(&v_reply_527,c.wait(c.method(c.method(this,S("request"),&[v_featureIndex_523.get(),c.get(c.load("m_drivers_logitech_onboard_profiles",super::m_drivers_logitech_onboard_profiles::init,"PROFILE_FN")?,S("getCurrentDpiIndex"))?])?,S("catch"),&[c.func(v_callback_530,false,Some(this),&[])])?)?);
store(&v_index_528,'v_opt_531: {c.get({let optional=v_reply_527.get();if optional.nil(){break 'v_opt_531 U;}optional},D(3.0))?});
if c.truth({let left=B(c.eq(v_index_528.get(),U));if !c.truth(left){B(c.cmp(v_index_528.get(),c.get(c.get(v_plan_525.get(),S("stages"))?,S("length"))?)<0.0)}else{left}}){return Ok(U);}
let _=c.wait(c.method(c.method(this,S("request"),&[v_featureIndex_523.get(),c.get(c.load("m_drivers_logitech_onboard_profiles",super::m_drivers_logitech_onboard_profiles::init,"PROFILE_FN")?,S("setCurrentDpiIndex"))?,c.get(v_plan_525.get(),S("defaultIndex"))?])?,S("catch"),&[c.func(v_callback_532,false,Some(this),&[])])?)?;
}
Ok(U)
}
// callback @ 1672
fn v_callback_547(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_macro_540=caps[0];
let v_entry_548=Cell::new(U);
store(&v_entry_548,arg(args,0));
Ok(B(c.eq(c.get(v_entry_548.get(),S("sector"))?,c.val(v_macro_540))))
}
// LogitechHidppClient_restoreButton @ 1666
fn v_LogitechHidppClient_restoreButton_534(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_target_535=Cell::new(U);
store(&v_target_535,arg(args,0));
{
let v_sector_536=Cell::new(U);
let v_layer_537=Cell::new(U);
let v_button_538=Cell::new(U);
let v_raw_539=Cell::new(U);
let v_macro_540=c.slot(U);
let v_v_541=v_target_535.get();store(&v_sector_536,c.get(v_v_541,S("sector"))?);store(&v_layer_537,c.get(v_v_541,S("layer"))?);store(&v_button_538,c.get(v_v_541,S("button"))?);store(&v_raw_539,c.get(v_v_541,S("raw"))?);
c.assign(v_macro_540,c.call(c.load("m_drivers_logitech_onboard_profiles",super::m_drivers_logitech_onboard_profiles::init,"macroSectorOf")?,U,&[v_raw_539.get()])?);
if c.truth(c.val(v_macro_540)){{
let v_featureIndex_542=Cell::new(U);
let v_sectorSize_543=Cell::new(U);
let v_directory_544=Cell::new(U);
let v_bytes_545=Cell::new(U);
let v_v_546=c.wait(c.method(this,S("openActiveProfile"),&[v_sector_536.get()])?)?;store(&v_featureIndex_542,c.get(v_v_546,S("featureIndex"))?);store(&v_sectorSize_543,c.get(v_v_546,S("sectorSize"))?);
store(&v_directory_544,c.call(c.load("m_drivers_logitech_onboard_profiles",super::m_drivers_logitech_onboard_profiles::init,"parseDirectory")?,U,&[c.wait(c.method(this,S("readProfileSector"),&[v_featureIndex_542.get(),D(0.0),c.method(c.global("Math"),S("min"),&[v_sectorSize_543.get(),D(64.0)])?])?)?])?);
if c.truth(c.method(v_directory_544.get(),S("some"),&[c.func(v_callback_547,false,Some(this),&[v_macro_540])])?){return Ok(B(false));}
store(&v_bytes_545,c.wait(c.method(this,S("readProfileSector"),&[v_featureIndex_542.get(),c.val(v_macro_540),v_sectorSize_543.get()])?)?);
if c.truth({let left=c.call(c.load("m_drivers_logitech_onboard_profiles",super::m_drivers_logitech_onboard_profiles::init,"isBlankSector")?,U,&[v_bytes_545.get()])?;if !c.truth(left){B(!c.truth(c.call(c.load("m_drivers_logitech_onboard_profiles",super::m_drivers_logitech_onboard_profiles::init,"macroJumpTargets")?,U,&[v_bytes_545.get()])?))}else{left}}){return Ok(B(false));}
}}
let _=c.wait(c.method(this,S("writeActiveProfile"),&[c.obj(&[(S("sector"),v_sector_536.get()),
(S("buttonAssignments"),c.list(&[c.obj(&[(S("layer"),v_layer_537.get()),
(S("button"),v_button_538.get()),
(S("binding"),c.obj(&[(S("kind"),S("stored")),
(S("raw"),v_raw_539.get())]))])]))])])?)?;
return Ok(B(true));
}
Ok(U)
}
// LogitechHidppClient_setBunnyHoppingMs @ 1681
fn v_LogitechHidppClient_setBunnyHoppingMs_549(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_milliseconds_550=Cell::new(U);
store(&v_milliseconds_550,arg(args,0));
{

let _=c.wait(c.method(this,S("writeActiveProfile"),&[c.obj(&[(S("bunnyHoppingMs"),v_milliseconds_550.get())])])?)?;
}
Ok(U)
}
// LogitechHidppClient_setHostBunnyHopMs @ 1693
fn v_LogitechHidppClient_setHostBunnyHopMs_551(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_milliseconds_552=Cell::new(U);
store(&v_milliseconds_552,arg(args,0));
{
let v_invalid_553=Cell::new(U);
let v_feature_554=Cell::new(U);
store(&v_invalid_553,c.call(c.load("m_drivers_logitech_onboard_profiles",super::m_drivers_logitech_onboard_profiles::init,"validateBunnyHoppingMs")?,U,&[v_milliseconds_552.get()])?);
if c.truth(v_invalid_553.get()){return Err(c.new_(c.global("Error"),&[v_invalid_553.get()])?);}
store(&v_feature_554,c.wait(c.method(this,S("getFeature"),&[c.get(c.load("m_drivers_logitech_hidpp",super::m_drivers_logitech_hidpp::init,"FEATURE")?,S("hostBunnyHop"))?])?)?);
if c.truth(B(!c.truth(c.get(v_feature_554.get(),S("index"))?))){{

return Err(c.new_(c.global("Error"),&[S("This mouse does not expose a Host mode bunny hop setting.")])?);
}}
let _=c.wait(c.method(this,S("request"),&[c.get(v_feature_554.get(),S("index"))?,D(32.0),D(c.num(v_milliseconds_552.get())/c.num(D(10.0)))])?)?;
}
Ok(U)
}
// LogitechHidppClient_setProfileDpiStages @ 1703
fn v_LogitechHidppClient_setProfileDpiStages_555(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_plan_556=Cell::new(U);
store(&v_plan_556,arg(args,0));
{

let _=c.wait(c.method(this,S("writeActiveProfile"),&[c.obj(&[(S("dpiStages"),v_plan_556.get())])])?)?;
}
Ok(U)
}
// LogitechHidppClient_writeProfileSector @ 1710
fn v_LogitechHidppClient_writeProfileSector_557(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_featureIndex_558=Cell::new(U);
let v_sector_559=Cell::new(U);
let v_bytes_560=Cell::new(U);
store(&v_featureIndex_558,arg(args,0));
store(&v_sector_559,arg(args,1));
store(&v_bytes_560,arg(args,2));
{

let _=c.wait(c.method(this,S("requestLong"),&[v_featureIndex_558.get(),c.get(c.load("m_drivers_logitech_onboard_profiles",super::m_drivers_logitech_onboard_profiles::init,"PROFILE_FN")?,S("memoryAddrWrite"))?,c.list(&[D((c.int(D((c.int(v_sector_559.get())>>(c.int(D(8.0))&31))as f64))&c.int(D(255.0)))as f64),D((c.int(v_sector_559.get())&c.int(D(255.0)))as f64),D(0.0),D(0.0),D((c.int(D((c.int(c.get(v_bytes_560.get(),S("length"))?)>>(c.int(D(8.0))&31))as f64))&c.int(D(255.0)))as f64),D((c.int(c.get(v_bytes_560.get(),S("length"))?)&c.int(D(255.0)))as f64)])])?)?;
{let v_offset_562=Cell::new(U);store(&v_offset_562,D(0.0));'v_loop_561: while c.truth(B(c.cmp(v_offset_562.get(),c.get(v_bytes_560.get(),S("length"))?)<0.0)){c.step()?;'v_loop_561_next: {{
let v_chunk_563=Cell::new(U);
store(&v_chunk_563,c.method(c.new_(c.global("Uint8Array"),&[D(16.0)])?,S("fill"),&[D(255.0)])?);
let _=c.method(v_chunk_563.get(),S("set"),&[c.method(v_bytes_560.get(),S("slice"),&[v_offset_562.get(),c.add(v_offset_562.get(),D(16.0))])?])?;
let _=c.wait(c.method(this,S("requestLong"),&[v_featureIndex_558.get(),c.get(c.load("m_drivers_logitech_onboard_profiles",super::m_drivers_logitech_onboard_profiles::init,"PROFILE_FN")?,S("memoryWrite"))?,c.list(&{let mut v_v_564=Vec::new();v_v_564.extend(c.items(v_chunk_563.get())?);v_v_564})])?)?;
}}let _={let old=v_offset_562.get();let new=c.add(old,D(16.0));store(&v_offset_562,new);new};}}
let _=c.wait(c.method(this,S("request"),&[v_featureIndex_558.get(),c.get(c.load("m_drivers_logitech_onboard_profiles",super::m_drivers_logitech_onboard_profiles::init,"PROFILE_FN")?,S("memoryWriteEnd"))?])?)?;
}
Ok(U)
}
// callback @ 1750
fn v_callback_582(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_currentSector_570=caps[0];
let v_entry_583=Cell::new(U);
store(&v_entry_583,arg(args,0));
Ok({let left=B(!c.truth(c.get(v_entry_583.get(),S("enabled"))?));if c.truth(left){B(!c.eq(c.get(v_entry_583.get(),S("sector"))?,c.val(v_currentSector_570)))}else{left}})
}
// callback @ 1775
fn v_callback_586(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_feature_566=caps[0];
let v_target_572=caps[1];
let v_sectorSize_568=caps[2];
let v_steps_578=caps[3];
let v_name_587=Cell::new(U);
let v_expected_588=Cell::new(U);
store(&v_name_587,arg(args,0));
store(&v_expected_588,arg(args,1));
{
let v_readBack_589=Cell::new(U);
let v_mismatches_590=Cell::new(U);
let v_checksumValid_591=Cell::new(U);
let _=c.wait(c.method(this,S("writeProfileSector"),&[c.get(c.val(v_feature_566),S("index"))?,c.get(c.val(v_target_572),S("sector"))?,v_expected_588.get()])?)?;
store(&v_readBack_589,c.wait(c.method(this,S("readProfileSector"),&[c.get(c.val(v_feature_566),S("index"))?,c.get(c.val(v_target_572),S("sector"))?,c.val(v_sectorSize_568)])?)?);
store(&v_mismatches_590,c.list(&[]));
{let v_index_593=Cell::new(U);store(&v_index_593,D(0.0));'v_loop_592: while c.truth(B(c.cmp(v_index_593.get(),c.get(v_expected_588.get(),S("length"))?)<0.0)){c.step()?;'v_loop_592_next: {{
let v_want_594=Cell::new(U);
let v_got_595=Cell::new(U);
store(&v_want_594,{let left=c.get(v_expected_588.get(),v_index_593.get())?;if left.nil(){D(0.0)}else{left}});
store(&v_got_595,{let left=c.get(v_readBack_589.get(),v_index_593.get())?;if left.nil(){D(0.0)}else{left}});
if c.truth({let left=B(!c.eq(v_want_594.get(),v_got_595.get()));if c.truth(left){B(c.cmp(c.get(v_mismatches_590.get(),S("length"))?,D(16.0))<0.0)}else{left}}){let _=c.method(v_mismatches_590.get(),S("push"),&[c.obj(&[(S("offset"),v_index_593.get()),
(S("expected"),v_want_594.get()),
(S("actual"),v_got_595.get())])])?;}
}}let _={let old=v_index_593.get();let new=c.add(old,D(1.0));store(&v_index_593,new);new};}}
store(&v_checksumValid_591,B(c.eq(c.call(c.load("m_drivers_logitech_onboard_profiles",super::m_drivers_logitech_onboard_profiles::init,"profileCrc")?,U,&[v_readBack_589.get()])?,c.call(c.load("m_drivers_logitech_onboard_profiles",super::m_drivers_logitech_onboard_profiles::init,"storedCrc")?,U,&[v_readBack_589.get()])?)));
let _=c.method(c.val(v_steps_578),S("push"),&[c.obj(&[(S("name"),v_name_587.get()),
(S("ok"),{let left=B(c.eq(c.get(v_mismatches_590.get(),S("length"))?,D(0.0)));if c.truth(left){v_checksumValid_591.get()}else{left}}),
(S("checksumValid"),v_checksumValid_591.get()),
(S("mismatches"),v_mismatches_590.get())])])?;
return Ok(B(c.eq(c.get(v_mismatches_590.get(),S("length"))?,D(0.0))));
}
Ok(U)
}
// LogitechHidppClient_probeProfileWriteSequence @ 1739
fn v_LogitechHidppClient_probeProfileWriteSequence_565(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_feature_566=c.slot(U);
let v_info_567=Cell::new(U);
let v_sectorSize_568=c.slot(U);
let v_active_569=Cell::new(U);
let v_currentSector_570=c.slot(U);
let v_directory_571=Cell::new(U);
let v_target_572=c.slot(U);
let v_original_573=Cell::new(U);
let v_offset_574=Cell::new(U);
let v_originalByte_575=Cell::new(U);
let v_probeByte_576=Cell::new(U);
let v_probe_577=Cell::new(U);
let v_steps_578=c.slot(U);
let v_runStep_579=Cell::new(U);
let v_changed_580=Cell::new(U);
let v_restored_581=Cell::new(U);
let _=c.wait(c.method(this,S("open"),&[])?)?;
c.assign(v_feature_566,c.wait(c.method(this,S("getFeature"),&[c.get(c.load("m_drivers_logitech_hidpp",super::m_drivers_logitech_hidpp::init,"FEATURE")?,S("onboardProfiles"))?])?)?);
if c.truth(B(!c.truth(c.get(c.val(v_feature_566),S("index"))?))){{

return Err(c.new_(c.global("Error"),&[S("This mouse does not expose onboard-profile controls.")])?);
}}
store(&v_info_567,c.call(c.load("m_drivers_logitech_onboard_profiles",super::m_drivers_logitech_onboard_profiles::init,"parseProfilesInfo")?,U,&[c.wait(c.method(this,S("request"),&[c.get(c.val(v_feature_566),S("index"))?,c.get(c.load("m_drivers_logitech_onboard_profiles",super::m_drivers_logitech_onboard_profiles::init,"PROFILE_FN")?,S("getInfo"))?])?)?])?);
c.assign(v_sectorSize_568,{if c.truth({let left=B(c.cmp(c.get(v_info_567.get(),S("sectorSize"))?,D(0.0))>0.0);if c.truth(left){B(c.cmp(c.get(v_info_567.get(),S("sectorSize"))?,D(1024.0))<=0.0)}else{left}}){c.get(v_info_567.get(),S("sectorSize"))?}else{D(255.0)}});
store(&v_active_569,c.wait(c.method(this,S("request"),&[c.get(c.val(v_feature_566),S("index"))?,c.get(c.load("m_drivers_logitech_onboard_profiles",super::m_drivers_logitech_onboard_profiles::init,"PROFILE_FN")?,S("getCurrentProfile"))?])?)?);
c.assign(v_currentSector_570,D((c.int(D((c.int({let left=c.get(v_active_569.get(),D(3.0))?;if left.nil(){D(0.0)}else{left}})<<(c.int(D(8.0))&31))as f64))|c.int({let left=c.get(v_active_569.get(),D(4.0))?;if left.nil(){D(0.0)}else{left}}))as f64));
store(&v_directory_571,c.call(c.load("m_drivers_logitech_onboard_profiles",super::m_drivers_logitech_onboard_profiles::init,"parseDirectory")?,U,&[c.wait(c.method(this,S("readProfileSector"),&[c.get(c.val(v_feature_566),S("index"))?,D(0.0),c.val(v_sectorSize_568)])?)?])?);
c.assign(v_target_572,c.method(v_directory_571.get(),S("find"),&[c.func(v_callback_582,false,Some(this),&[v_currentSector_570])])?);
if c.truth(B(!c.truth(c.val(v_target_572)))){{

return Err(c.new_(c.global("Error"),&[S("No spare profile to test on. Disable a profile you are not using, then run this again.")])?);
}}
store(&v_original_573,c.wait(c.method(this,S("readProfileSector"),&[c.get(c.val(v_feature_566),S("index"))?,c.get(c.val(v_target_572),S("sector"))?,c.val(v_sectorSize_568)])?)?);
if c.truth(B(!c.eq(c.call(c.load("m_drivers_logitech_onboard_profiles",super::m_drivers_logitech_onboard_profiles::init,"profileCrc")?,U,&[v_original_573.get()])?,c.call(c.load("m_drivers_logitech_onboard_profiles",super::m_drivers_logitech_onboard_profiles::init,"storedCrc")?,U,&[v_original_573.get()])?))){{

return Err(c.new_(c.global("Error"),&[S("The spare profile failed its checksum; refusing to write to it.")])?);
}}
store(&v_offset_574,D(-c.num(D(1.0))));
{let v_index_585=Cell::new(U);store(&v_index_585,D(c.num(c.get(v_original_573.get(),S("length"))?)-c.num(D(3.0))));'v_loop_584: while c.truth(B(c.cmp(v_index_585.get(),D(0.0))>=0.0)){c.step()?;'v_loop_584_next: {{

if c.truth(B(c.eq(c.get(v_original_573.get(),v_index_585.get())?,D(255.0)))){{

let _={store(&v_offset_574,v_index_585.get())};
break 'v_loop_584;
}}
}}let _={let old=v_index_585.get();let new=D(c.num(old)-c.num(D(1.0)));store(&v_index_585,new);new};}}
if c.truth(B(c.cmp(v_offset_574.get(),D(0.0))<0.0)){let _={store(&v_offset_574,D(c.num(c.get(v_original_573.get(),S("length"))?)-c.num(D(3.0))))};}
store(&v_originalByte_575,{let left=c.get(v_original_573.get(),v_offset_574.get())?;if left.nil(){D(255.0)}else{left}});
store(&v_probeByte_576,D((c.int(v_originalByte_575.get())^c.int(D(1.0)))as f64));
store(&v_probe_577,c.method(v_original_573.get(),S("slice"),&[])?);
let _={let obj=v_probe_577.get();let key=v_offset_574.get();c.set(obj,key,v_probeByte_576.get())?};
let _=c.call(c.load("m_drivers_logitech_onboard_profiles",super::m_drivers_logitech_onboard_profiles::init,"applyCrc")?,U,&[v_probe_577.get()])?;
c.assign(v_steps_578,c.list(&[]));
store(&v_runStep_579,c.func(v_callback_586,true,Some(this),&[v_feature_566,v_target_572,v_sectorSize_568,v_steps_578]));
store(&v_changed_580,c.wait(c.call(v_runStep_579.get(),U,&[S("write probe byte"),v_probe_577.get()])?)?);
store(&v_restored_581,c.wait(c.call(v_runStep_579.get(),U,&[S("restore original"),v_original_573.get()])?)?);
return Ok(c.obj(&[(S("sector"),c.get(c.val(v_target_572),S("sector"))?),
(S("sectorSize"),c.val(v_sectorSize_568)),
(S("offset"),v_offset_574.get()),
(S("originalByte"),v_originalByte_575.get()),
(S("probeByte"),v_probeByte_576.get()),
(S("steps"),c.val(v_steps_578)),
(S("ok"),{let left=v_changed_580.get();if c.truth(left){v_restored_581.get()}else{left}}),
(S("restored"),v_restored_581.get())]));
}
Ok(U)
}
// callback @ 1825
fn v_callback_609(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_entry_610=Cell::new(U);
store(&v_entry_610,arg(args,0));
Ok(c.get(v_entry_610.get(),S("enabled"))?)
}
// LogitechHidppClient_prepareProfileContentWriteProbe @ 1808
fn v_LogitechHidppClient_prepareProfileContentWriteProbe_596(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_feature_597=Cell::new(U);
let v_info_598=Cell::new(U);
let v_sectorSize_599=Cell::new(U);
let v_modeReply_600=Cell::new(U);
let v_originalMode_601=Cell::new(U);
let v_currentReply_602=Cell::new(U);
let v_originalCurrentSector_603=Cell::new(U);
let v_directory_604=Cell::new(U);
let v_target_605=Cell::new(U);
let v_profile_606=Cell::new(U);
let v_dpiFeature_607=Cell::new(U);
let v_rateFeature_608=Cell::new(U);
let _=c.wait(c.method(this,S("open"),&[])?)?;
store(&v_feature_597,c.wait(c.method(this,S("getFeature"),&[c.get(c.load("m_drivers_logitech_hidpp",super::m_drivers_logitech_hidpp::init,"FEATURE")?,S("onboardProfiles"))?])?)?);
if c.truth(B(!c.truth(c.get(v_feature_597.get(),S("index"))?))){return Err(c.new_(c.global("Error"),&[S("This mouse does not expose onboard-profile controls.")])?);}
store(&v_info_598,c.call(c.load("m_drivers_logitech_onboard_profiles",super::m_drivers_logitech_onboard_profiles::init,"parseProfilesInfo")?,U,&[c.wait(c.method(this,S("request"),&[c.get(v_feature_597.get(),S("index"))?,c.get(c.load("m_drivers_logitech_onboard_profiles",super::m_drivers_logitech_onboard_profiles::init,"PROFILE_FN")?,S("getInfo"))?])?)?])?);
if c.truth(B(!c.truth(c.call(c.load("m_drivers_logitech_onboard_profiles",super::m_drivers_logitech_onboard_profiles::init,"supportsProfileWriteProbe")?,U,&[c.get(v_info_598.get(),S("profileFormatId"))?])?))){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("The guided content probe currently supports profile formats 2, 3, 4, and 5, not "),c.get(v_info_598.get(),S("profileFormatId"))?,S(".")])])?);
}}
store(&v_sectorSize_599,{if c.truth({let left=B(c.cmp(c.get(v_info_598.get(),S("sectorSize"))?,D(0.0))>0.0);if c.truth(left){B(c.cmp(c.get(v_info_598.get(),S("sectorSize"))?,D(1024.0))<=0.0)}else{left}}){c.get(v_info_598.get(),S("sectorSize"))?}else{D(255.0)}});
store(&v_modeReply_600,c.wait(c.method(this,S("request"),&[c.get(v_feature_597.get(),S("index"))?,c.get(c.load("m_drivers_logitech_onboard_profiles",super::m_drivers_logitech_onboard_profiles::init,"PROFILE_FN")?,S("getMode"))?])?)?);
store(&v_originalMode_601,{if c.truth(B(c.eq(c.get(v_modeReply_600.get(),D(3.0))?,c.get(c.load("m_drivers_logitech_onboard_profiles",super::m_drivers_logitech_onboard_profiles::init,"ONBOARD_MODE")?,S("onboard"))?))){S("Onboard")}else{S("Host")}});
store(&v_currentReply_602,c.wait(c.method(this,S("request"),&[c.get(v_feature_597.get(),S("index"))?,c.get(c.load("m_drivers_logitech_onboard_profiles",super::m_drivers_logitech_onboard_profiles::init,"PROFILE_FN")?,S("getCurrentProfile"))?])?)?);
store(&v_originalCurrentSector_603,D((c.int(D((c.int({let left=c.get(v_currentReply_602.get(),D(3.0))?;if left.nil(){D(0.0)}else{left}})<<(c.int(D(8.0))&31))as f64))|c.int({let left=c.get(v_currentReply_602.get(),D(4.0))?;if left.nil(){D(0.0)}else{left}}))as f64));
store(&v_directory_604,c.wait(c.method(this,S("readProfileSector"),&[c.get(v_feature_597.get(),S("index"))?,D(0.0),v_sectorSize_599.get()])?)?);
if c.truth(B(!c.eq(c.call(c.load("m_drivers_logitech_onboard_profiles",super::m_drivers_logitech_onboard_profiles::init,"profileCrc")?,U,&[v_directory_604.get()])?,c.call(c.load("m_drivers_logitech_onboard_profiles",super::m_drivers_logitech_onboard_profiles::init,"storedCrc")?,U,&[v_directory_604.get()])?))){return Err(c.new_(c.global("Error"),&[S("The profile directory checksum is invalid.")])?);}
store(&v_target_605,{let left=c.method(c.call(c.load("m_drivers_logitech_onboard_profiles",super::m_drivers_logitech_onboard_profiles::init,"parseDirectory")?,U,&[v_directory_604.get()])?,S("find"),&[c.func(v_callback_609,false,Some(this),&[])])?;if left.nil(){c.get(c.call(c.load("m_drivers_logitech_onboard_profiles",super::m_drivers_logitech_onboard_profiles::init,"parseDirectory")?,U,&[v_directory_604.get()])?,D(0.0))?}else{left}});
if c.truth(B(!c.truth(v_target_605.get()))){return Err(c.new_(c.global("Error"),&[S("The mouse reported no profile to test.")])?);}
store(&v_profile_606,c.wait(c.method(this,S("readProfileSector"),&[c.get(v_feature_597.get(),S("index"))?,c.get(v_target_605.get(),S("sector"))?,v_sectorSize_599.get()])?)?);
if c.truth(B(!c.eq(c.call(c.load("m_drivers_logitech_onboard_profiles",super::m_drivers_logitech_onboard_profiles::init,"profileCrc")?,U,&[v_profile_606.get()])?,c.call(c.load("m_drivers_logitech_onboard_profiles",super::m_drivers_logitech_onboard_profiles::init,"storedCrc")?,U,&[v_profile_606.get()])?))){return Err(c.new_(c.global("Error"),&[S("The profile checksum is invalid.")])?);}
store(&v_dpiFeature_607,c.wait(c.method(this,S("resolveDpiFeature"),&[])?)?);
store(&v_rateFeature_608,c.wait(c.method(this,S("resolveReportRateFeature"),&[])?)?);
if c.truth({let left={let left={let left=B(!c.truth(c.get(v_dpiFeature_607.get(),S("index"))?));if !c.truth(left){B(!c.truth(c.get(v_dpiFeature_607.get(),S("legacy"))?))}else{left}};if !c.truth(left){B(!c.truth(c.get(v_rateFeature_608.get(),S("index"))?))}else{left}};if !c.truth(left){B(!c.truth(c.get(v_rateFeature_608.get(),S("legacy"))?))}else{left}}){{

return Err(c.new_(c.global("Error"),&[S("This verification requires legacy DPI and report-rate features.")])?);
}}
return Ok(c.obj(&[(S("formatId"),c.get(v_info_598.get(),S("profileFormatId"))?),
(S("sector"),c.get(v_target_605.get(),S("sector"))?),
(S("sectorSize"),v_sectorSize_599.get()),
(S("originalMode"),v_originalMode_601.get()),
(S("originalCurrentSector"),v_originalCurrentSector_603.get()),
(S("directory"),v_directory_604.get()),
(S("profile"),v_profile_606.get()),
(S("dpiOptions"),c.wait(c.method(this,S("getDpiOptions"),&[])?)?),
(S("reportRates"),c.wait(c.method(this,S("readLegacyReportRates"),&[c.get(v_rateFeature_608.get(),S("index"))?])?)?)]));
}
Ok(U)
}
// callback @ 1865
fn v_callback_639(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_right_638=caps[0];
let v_byte_640=Cell::new(U);
let v_index_641=Cell::new(U);
store(&v_byte_640,arg(args,0));
store(&v_index_641,arg(args,1));
Ok(B(c.eq(v_byte_640.get(),c.get(c.val(v_right_638),v_index_641.get())?)))
}
// callback @ 1865
fn v_callback_636(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_left_637=Cell::new(U);
let v_right_638=c.slot(U);
store(&v_left_637,arg(args,0));
c.assign(v_right_638,arg(args,1));
Ok({let left=B(c.eq(c.get(v_left_637.get(),S("length"))?,c.get(c.val(v_right_638),S("length"))?));if c.truth(left){c.method(v_left_637.get(),S("every"),&[c.func(v_callback_639,false,Some(this),&[v_right_638])])?}else{left}})
}
// callback @ 1881
fn v_callback_643(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_currentDpi_622=caps[0];
let v_dpi_644=Cell::new(U);
store(&v_dpi_644,arg(args,0));
Ok(B(!c.eq(v_dpi_644.get(),c.val(v_currentDpi_622))))
}
// callback @ 1885
fn v_callback_645(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_currentRate_624=caps[0];
let v_rate_646=Cell::new(U);
store(&v_rate_646,arg(args,0));
Ok(B(!c.eq(v_rate_646.get(),c.val(v_currentRate_624))))
}
// callback @ 1889
fn v_callback_647(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_stage_648=Cell::new(U);
store(&v_stage_648,arg(args,0));
Ok({let v_obj_649=c.obj(&[]);c.copy(v_obj_649,v_stage_648.get())?;v_obj_649})
}
// callback @ 1912
fn v_callback_653(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_dpiFeature_618=caps[0];
let v_temporaryDpi_623=caps[1];


Ok(B(c.eq(c.get(c.wait(c.method(this,S("readLegacyDpi"),&[c.get(c.val(v_dpiFeature_618),S("index"))?])?)?,S("dpi"))?,c.val(v_temporaryDpi_623))))
}
// callback @ 1918
fn v_callback_654(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_rateFeature_619=caps[0];
let v_temporaryRate_625=caps[1];


Ok(B(c.eq(c.wait(c.method(this,S("readLegacyReportRate"),&[c.get(c.val(v_rateFeature_619),S("index"))?])?)?,c.val(v_temporaryRate_625))))
}
// callback @ 1953
fn v_callback_660(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(U)
}
// callback @ 1984
fn v_callback_664(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(Null)
}
// callback @ 1988
fn v_callback_665(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_step_666=Cell::new(U);
store(&v_step_666,arg(args,0));
Ok({let left={let left={let left=c.get(v_step_666.get(),S("storedExactly"))?;if c.truth(left){c.get(v_step_666.get(),S("restored"))?}else{left}};if c.truth(left){B(c.eq(c.get(v_step_666.get(),S("error"))?,Null))}else{left}};if c.truth(left){{let left=B(c.eq(c.get(v_step_666.get(),S("liveConfirmed"))?,Null));if !c.truth(left){c.get(v_step_666.get(),S("liveConfirmed"))?}else{left}}}else{left}})
}
// LogitechHidppClient_runProfileContentWriteProbe @ 1853
fn v_LogitechHidppClient_runProfileContentWriteProbe_611(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_backup_612=Cell::new(U);
store(&v_backup_612,arg(args,0));
{
let v_feature_613=Cell::new(U);
let v_info_614=Cell::new(U);
let v_sameBytes_615=Cell::new(U);
let v_currentDirectory_616=Cell::new(U);
let v_currentProfile_617=Cell::new(U);
let v_dpiFeature_618=c.slot(U);
let v_rateFeature_619=c.slot(U);
let v_original_620=Cell::new(U);
let v_temporaryName_621=Cell::new(U);
let v_currentDpi_622=c.slot(U);
let v_temporaryDpi_623=c.slot(U);
let v_currentRate_624=c.slot(U);
let v_temporaryRate_625=c.slot(U);
let v_dpiStages_626=Cell::new(U);
let v_runtimeDpiLimits_627=Cell::new(U);
let v_maximumRate_628=Cell::new(U);
let v_runtimeRateLimits_629=Cell::new(U);
let v_candidates_630=Cell::new(U);
let v_steps_631=Cell::new(U);
let v_modeRestored_632=Cell::new(U);
let v_finalProfile_633=Cell::new(U);
let v_restored_634=Cell::new(U);
let v_ok_635=Cell::new(U);
let _=c.wait(c.method(this,S("open"),&[])?)?;
if c.truth(B(!c.truth(c.call(c.load("m_drivers_logitech_onboard_profiles",super::m_drivers_logitech_onboard_profiles::init,"supportsProfileWriteProbe")?,U,&[c.get(v_backup_612.get(),S("formatId"))?])?))){{

return Err(c.new_(c.global("Error"),&[S("Only profile formats 2, 3, 4, and 5 are supported by this probe.")])?);
}}
store(&v_feature_613,c.wait(c.method(this,S("getFeature"),&[c.get(c.load("m_drivers_logitech_hidpp",super::m_drivers_logitech_hidpp::init,"FEATURE")?,S("onboardProfiles"))?])?)?);
if c.truth(B(!c.truth(c.get(v_feature_613.get(),S("index"))?))){return Err(c.new_(c.global("Error"),&[S("This mouse does not expose onboard-profile controls.")])?);}
store(&v_info_614,c.call(c.load("m_drivers_logitech_onboard_profiles",super::m_drivers_logitech_onboard_profiles::init,"parseProfilesInfo")?,U,&[c.wait(c.method(this,S("request"),&[c.get(v_feature_613.get(),S("index"))?,c.get(c.load("m_drivers_logitech_onboard_profiles",super::m_drivers_logitech_onboard_profiles::init,"PROFILE_FN")?,S("getInfo"))?])?)?])?);
if c.truth({let left=B(!c.eq(c.get(v_info_614.get(),S("profileFormatId"))?,c.get(v_backup_612.get(),S("formatId"))?));if !c.truth(left){B(!c.eq(c.get(v_info_614.get(),S("sectorSize"))?,c.get(v_backup_612.get(),S("sectorSize"))?))}else{left}}){{

return Err(c.new_(c.global("Error"),&[S("The connected mouse no longer matches the copied backup.")])?);
}}
store(&v_sameBytes_615,c.func(v_callback_636,false,Some(this),&[]));
store(&v_currentDirectory_616,c.wait(c.method(this,S("readProfileSector"),&[c.get(v_feature_613.get(),S("index"))?,D(0.0),c.get(v_backup_612.get(),S("sectorSize"))?])?)?);
store(&v_currentProfile_617,c.wait(c.method(this,S("readProfileSector"),&[c.get(v_feature_613.get(),S("index"))?,c.get(v_backup_612.get(),S("sector"))?,c.get(v_backup_612.get(),S("sectorSize"))?])?)?);
if c.truth({let left=B(!c.truth(c.call(v_sameBytes_615.get(),U,&[v_currentDirectory_616.get(),c.get(v_backup_612.get(),S("directory"))?])?));if !c.truth(left){B(!c.truth(c.call(v_sameBytes_615.get(),U,&[v_currentProfile_617.get(),c.get(v_backup_612.get(),S("profile"))?])?))}else{left}}){{

return Err(c.new_(c.global("Error"),&[S("The profile changed after the recovery backup was copied; take a new backup.")])?);
}}
c.assign(v_dpiFeature_618,c.wait(c.method(this,S("resolveDpiFeature"),&[])?)?);
c.assign(v_rateFeature_619,c.wait(c.method(this,S("resolveReportRateFeature"),&[])?)?);
if c.truth({let left={let left={let left=B(!c.truth(c.get(c.val(v_dpiFeature_618),S("index"))?));if !c.truth(left){B(!c.truth(c.get(c.val(v_dpiFeature_618),S("legacy"))?))}else{left}};if !c.truth(left){B(!c.truth(c.get(c.val(v_rateFeature_619),S("index"))?))}else{left}};if !c.truth(left){B(!c.truth(c.get(c.val(v_rateFeature_619),S("legacy"))?))}else{left}}){{

return Err(c.new_(c.global("Error"),&[S("The required legacy DPI or report-rate feature disappeared.")])?);
}}
store(&v_original_620,c.call(c.load("m_drivers_logitech_onboard_profiles",super::m_drivers_logitech_onboard_profiles::init,"decodeOnboardProfile")?,U,&[c.get(v_backup_612.get(),S("profile"))?,c.get(v_backup_612.get(),S("formatId"))?,c.obj(&[(S("sector"),c.get(v_backup_612.get(),S("sector"))?),
(S("enabled"),B(true))]),B(false)])?);
store(&v_temporaryName_621,{if c.truth(B(c.eq(c.get(v_original_620.get(),S("name"))?,S("OM_VERIFY")))){S("OM_VERIFY_2")}else{S("OM_VERIFY")}});
c.assign(v_currentDpi_622,'v_opt_642: {c.get({let optional=c.get(c.get(v_original_620.get(),S("dpiStages"))?,{let left=c.get(v_original_620.get(),S("defaultDpiIndex"))?;if left.nil(){D(0.0)}else{left}})?;if optional.nil(){break 'v_opt_642 U;}optional},S("x"))?});
c.assign(v_temporaryDpi_623,{if c.truth({let left=c.method(c.get(v_backup_612.get(),S("dpiOptions"))?,S("includes"),&[D(1000.0)])?;if c.truth(left){B(!c.eq(c.val(v_currentDpi_622),D(1000.0)))}else{left}}){D(1000.0)}else{c.method(c.get(v_backup_612.get(),S("dpiOptions"))?,S("find"),&[c.func(v_callback_643,false,Some(this),&[v_currentDpi_622])])?}});
c.assign(v_currentRate_624,c.get(v_original_620.get(),S("reportRateWired"))?);
c.assign(v_temporaryRate_625,{if c.truth({let left=c.method(c.get(v_backup_612.get(),S("reportRates"))?,S("includes"),&[D(500.0)])?;if c.truth(left){B(!c.eq(c.val(v_currentRate_624),D(500.0)))}else{left}}){D(500.0)}else{c.method(c.get(v_backup_612.get(),S("reportRates"))?,S("find"),&[c.func(v_callback_645,false,Some(this),&[v_currentRate_624])])?}});
if c.truth({let left={let left={let left=B(!c.truth(c.val(v_temporaryDpi_623)));if !c.truth(left){B(!c.truth(c.val(v_temporaryRate_625)))}else{left}};if !c.truth(left){B(c.eq(c.get(v_original_620.get(),S("defaultDpiIndex"))?,Null))}else{left}};if !c.truth(left){B(c.eq(c.get(c.get(v_original_620.get(),S("dpiStages"))?,S("length"))?,D(0.0)))}else{left}}){{

return Err(c.new_(c.global("Error"),&[S("The mouse did not advertise an alternate safe DPI and polling rate.")])?);
}}
store(&v_dpiStages_626,c.method(c.get(v_original_620.get(),S("dpiStages"))?,S("map"),&[c.func(v_callback_647,false,Some(this),&[])])?);
let _={let obj=v_dpiStages_626.get();let key=c.get(v_original_620.get(),S("defaultDpiIndex"))?;c.set(obj,key,c.obj(&[(S("x"),c.val(v_temporaryDpi_623)),
(S("y"),c.val(v_temporaryDpi_623)),
(S("lod"),D(0.0))]))?};
store(&v_runtimeDpiLimits_627,c.obj(&[(S("maxStages"),D(5.0)),
(S("minDpi"),c.method(c.global("Math"),S("min"),&{let mut v_v_650=Vec::new();v_v_650.extend(c.items(c.get(v_backup_612.get(),S("dpiOptions"))?)?);v_v_650})?),
(S("maxDpi"),c.method(c.global("Math"),S("max"),&{let mut v_v_651=Vec::new();v_v_651.extend(c.items(c.get(v_backup_612.get(),S("dpiOptions"))?)?);v_v_651})?),
(S("stepDpi"),D(1.0))]));
store(&v_maximumRate_628,c.method(c.global("Math"),S("max"),&{let mut v_v_652=Vec::new();v_v_652.extend(c.items(c.get(v_backup_612.get(),S("reportRates"))?)?);v_v_652})?);
store(&v_runtimeRateLimits_629,c.obj(&[(S("wirelessMaxHz"),v_maximumRate_628.get()),
(S("wiredMaxHz"),v_maximumRate_628.get())]));
store(&v_candidates_630,c.list(&[c.obj(&[(S("setting"),S("name")),
(S("intended"),v_temporaryName_621.get()),
(S("bytes"),c.call(c.load("m_drivers_logitech_onboard_profiles",super::m_drivers_logitech_onboard_profiles::init,"encodeProfileName")?,U,&[c.get(v_backup_612.get(),S("profile"))?,c.get(v_backup_612.get(),S("formatId"))?,v_temporaryName_621.get(),c.load("m_drivers_logitech_onboard_profiles",super::m_drivers_logitech_onboard_profiles::init,"PROFILE_NAME_MAX_CHARS")?])?),
(S("confirmLive"),Null)]),c.obj(&[(S("setting"),S("dpi")),
(S("intended"),c.concat(&[S(""),c.val(v_temporaryDpi_623),S(" DPI")])),
(S("bytes"),c.call(c.load("m_drivers_logitech_onboard_profiles",super::m_drivers_logitech_onboard_profiles::init,"encodeDpiStages")?,U,&[c.get(v_backup_612.get(),S("profile"))?,c.get(v_backup_612.get(),S("formatId"))?,c.obj(&[(S("stages"),v_dpiStages_626.get()),
(S("defaultIndex"),c.get(v_original_620.get(),S("defaultDpiIndex"))?)]),v_runtimeDpiLimits_627.get()])?),
(S("confirmLive"),c.func(v_callback_653,true,Some(this),&[v_dpiFeature_618,v_temporaryDpi_623]))]),c.obj(&[(S("setting"),S("polling")),
(S("intended"),c.concat(&[S(""),c.val(v_temporaryRate_625),S(" Hz")])),
(S("bytes"),c.call(c.load("m_drivers_logitech_onboard_profiles",super::m_drivers_logitech_onboard_profiles::init,"encodeReportRate")?,U,&[c.get(v_backup_612.get(),S("profile"))?,c.get(v_backup_612.get(),S("formatId"))?,S("wired"),c.val(v_temporaryRate_625),v_runtimeRateLimits_629.get()])?),
(S("confirmLive"),c.func(v_callback_654,true,Some(this),&[v_rateFeature_619,v_temporaryRate_625]))])]));
store(&v_steps_631,c.list(&[]));
{'v_loop_655: for elem in c.items(v_candidates_630.get())?{c.step()?;let v_candidate_656=Cell::new(U);store(&v_candidate_656,elem);'v_loop_655_next: {{
let v_step_657=Cell::new(U);
store(&v_step_657,c.obj(&[(S("setting"),c.get(v_candidate_656.get(),S("setting"))?),
(S("intended"),c.get(v_candidate_656.get(),S("intended"))?),
(S("storedExactly"),B(false)),
(S("liveConfirmed"),Null),
(S("restored"),B(false)),
(S("error"),Null)]));
{let result=match (||->Result<Flow,V>{{
let v_readBack_658=Cell::new(U);
let _=c.wait(c.method(this,S("setOnboardMode"),&[S("Host")])?)?;
let _=c.wait(c.method(this,S("writeProfileSector"),&[c.get(v_feature_613.get(),S("index"))?,c.get(v_backup_612.get(),S("sector"))?,c.get(v_candidate_656.get(),S("bytes"))?])?)?;
store(&v_readBack_658,c.wait(c.method(this,S("readProfileSector"),&[c.get(v_feature_613.get(),S("index"))?,c.get(v_backup_612.get(),S("sector"))?,c.get(v_backup_612.get(),S("sectorSize"))?])?)?);
let _={let obj=v_step_657.get();let key=S("storedExactly");c.set(obj,key,{let left=c.call(v_sameBytes_615.get(),U,&[v_readBack_658.get(),c.get(v_candidate_656.get(),S("bytes"))?])?;if c.truth(left){B(c.eq(c.call(c.load("m_drivers_logitech_onboard_profiles",super::m_drivers_logitech_onboard_profiles::init,"profileCrc")?,U,&[v_readBack_658.get()])?,c.call(c.load("m_drivers_logitech_onboard_profiles",super::m_drivers_logitech_onboard_profiles::init,"storedCrc")?,U,&[v_readBack_658.get()])?))}else{left}})?};
if c.truth(B(!c.truth(c.get(v_step_657.get(),S("storedExactly"))?))){return Err(c.new_(c.global("Error"),&[S("The temporary sector did not read back exactly.")])?);}
if c.truth(c.get(v_candidate_656.get(),S("confirmLive"))?){{

let _=c.wait(c.method(this,S("setOnboardMode"),&[S("Onboard")])?)?;
let _=c.wait(c.method(this,S("setCurrentProfile"),&[c.get(v_backup_612.get(),S("sector"))?])?)?;
let _={let obj=v_step_657.get();let key=S("liveConfirmed");c.set(obj,key,c.wait(c.method(v_candidate_656.get(),S("confirmLive"),&[])?)?)?};
if c.truth(B(!c.truth(c.get(v_step_657.get(),S("liveConfirmed"))?))){return Err(c.new_(c.global("Error"),&[S("The live HID++ value did not match the temporary profile value.")])?);}
}}
}Ok(Flow::Next)})(){Err(caught)=>(||->Result<Flow,V>{let v_error_659=Cell::new(U);store(&v_error_659,caught);{

let _={let obj=v_step_657.get();let key=S("error");c.set(obj,key,{if c.truth(B(c.is_a(v_error_659.get(),c.global("Error")))){c.get(v_error_659.get(),S("message"))?}else{S("The verification step failed.")}})?};
}Ok(Flow::Next)})(),other=>other};{

let _=c.wait(c.method(c.method(this,S("setOnboardMode"),&[S("Host")])?,S("catch"),&[c.func(v_callback_660,false,Some(this),&[])])?)?;
{let result=match (||->Result<Flow,V>{{
let v_restored_661=Cell::new(U);
let _=c.wait(c.method(this,S("writeProfileSector"),&[c.get(v_feature_613.get(),S("index"))?,c.get(v_backup_612.get(),S("sector"))?,c.get(v_backup_612.get(),S("profile"))?])?)?;
store(&v_restored_661,c.wait(c.method(this,S("readProfileSector"),&[c.get(v_feature_613.get(),S("index"))?,c.get(v_backup_612.get(),S("sector"))?,c.get(v_backup_612.get(),S("sectorSize"))?])?)?);
let _={let obj=v_step_657.get();let key=S("restored");c.set(obj,key,{let left=c.call(v_sameBytes_615.get(),U,&[v_restored_661.get(),c.get(v_backup_612.get(),S("profile"))?])?;if c.truth(left){B(c.eq(c.call(c.load("m_drivers_logitech_onboard_profiles",super::m_drivers_logitech_onboard_profiles::init,"profileCrc")?,U,&[v_restored_661.get()])?,c.call(c.load("m_drivers_logitech_onboard_profiles",super::m_drivers_logitech_onboard_profiles::init,"storedCrc")?,U,&[v_restored_661.get()])?))}else{left}})?};
}Ok(Flow::Next)})(){Err(caught)=>(||->Result<Flow,V>{let v_error_662=Cell::new(U);store(&v_error_662,caught);{

let _={let obj=v_step_657.get();let key=S("error");let old=c.get(obj,key)?;let new={let left=old;if left.nil(){{if c.truth(B(c.is_a(v_error_662.get(),c.global("Error")))){c.get(v_error_662.get(),S("message"))?}else{S("Could not restore the original profile.")}}}else{left}};c.set(obj,key,new)?;new};
}Ok(Flow::Next)})(),other=>other};match result? {Flow::Next=>{},Flow::Return(v)=>{return Ok(v);},Flow::Break=>{break 'v_loop_655;},Flow::Continue=>{break 'v_loop_655_next;}}}
}match result? {Flow::Next=>{},Flow::Return(v)=>{return Ok(v);},Flow::Break=>{break 'v_loop_655;},Flow::Continue=>{break 'v_loop_655_next;}}}
let _=c.method(v_steps_631.get(),S("push"),&[v_step_657.get()])?;
if c.truth(B(!c.truth(c.get(v_step_657.get(),S("restored"))?))){break 'v_loop_655;}
}}}}
store(&v_modeRestored_632,B(false));
{let result=match (||->Result<Flow,V>{{
let v_mode_663=Cell::new(U);
let _=c.wait(c.method(this,S("setOnboardMode"),&[S("Onboard")])?)?;
if c.truth(B(c.cmp(c.get(v_backup_612.get(),S("originalCurrentSector"))?,D(0.0))>0.0)){let _=c.wait(c.method(this,S("setCurrentProfile"),&[c.get(v_backup_612.get(),S("originalCurrentSector"))?])?)?;}
if c.truth(B(c.eq(c.get(v_backup_612.get(),S("originalMode"))?,S("Host")))){let _=c.wait(c.method(this,S("setOnboardMode"),&[S("Host")])?)?;}
store(&v_mode_663,c.wait(c.method(this,S("request"),&[c.get(v_feature_613.get(),S("index"))?,c.get(c.load("m_drivers_logitech_onboard_profiles",super::m_drivers_logitech_onboard_profiles::init,"PROFILE_FN")?,S("getMode"))?])?)?);
let _={store(&v_modeRestored_632,B(c.eq(c.get(v_mode_663.get(),D(3.0))?,{if c.truth(B(c.eq(c.get(v_backup_612.get(),S("originalMode"))?,S("Onboard")))){c.get(c.load("m_drivers_logitech_onboard_profiles",super::m_drivers_logitech_onboard_profiles::init,"ONBOARD_MODE")?,S("onboard"))?}else{c.get(c.load("m_drivers_logitech_onboard_profiles",super::m_drivers_logitech_onboard_profiles::init,"ONBOARD_MODE")?,S("host"))?}})))};
}Ok(Flow::Next)})(){Err(caught)=>(||->Result<Flow,V>{{

let _={store(&v_modeRestored_632,B(false))};
}Ok(Flow::Next)})(),other=>other};match result? {Flow::Next=>{},Flow::Return(v)=>{return Ok(v);},Flow::Break=>{unreachable!();},Flow::Continue=>{unreachable!();}}}
store(&v_finalProfile_633,c.wait(c.method(c.method(this,S("readProfileSector"),&[c.get(v_feature_613.get(),S("index"))?,c.get(v_backup_612.get(),S("sector"))?,c.get(v_backup_612.get(),S("sectorSize"))?])?,S("catch"),&[c.func(v_callback_664,false,Some(this),&[])])?)?);
store(&v_restored_634,{let left={let left=B(!c.eq(v_finalProfile_633.get(),Null));if c.truth(left){c.call(v_sameBytes_615.get(),U,&[v_finalProfile_633.get(),c.get(v_backup_612.get(),S("profile"))?])?}else{left}};if c.truth(left){B(c.eq(c.call(c.load("m_drivers_logitech_onboard_profiles",super::m_drivers_logitech_onboard_profiles::init,"profileCrc")?,U,&[v_finalProfile_633.get()])?,c.call(c.load("m_drivers_logitech_onboard_profiles",super::m_drivers_logitech_onboard_profiles::init,"storedCrc")?,U,&[v_finalProfile_633.get()])?))}else{left}});
store(&v_ok_635,{let left={let left={let left=B(c.eq(c.get(v_steps_631.get(),S("length"))?,c.get(v_candidates_630.get(),S("length"))?));if c.truth(left){c.method(v_steps_631.get(),S("every"),&[c.func(v_callback_665,false,Some(this),&[])])?}else{left}};if c.truth(left){v_restored_634.get()}else{left}};if c.truth(left){v_modeRestored_632.get()}else{left}});
return Ok(c.obj(&[(S("backup"),v_backup_612.get()),
(S("steps"),v_steps_631.get()),
(S("restored"),v_restored_634.get()),
(S("modeRestored"),v_modeRestored_632.get()),
(S("ok"),v_ok_635.get())]));
}
Ok(U)
}
// callback @ 2011
fn v_callback_678(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_error_679=Cell::new(U);
store(&v_error_679,arg(args,0));
{

if c.truth({let left=B(c.is_a(v_error_679.get(),c.global("Error")));if c.truth(left){c.method(c.get(v_error_679.get(),S("message"))?,S("startsWith"),&[c.call(c.load("m_logitech_index",super::m_logitech_index::init,"hidppErrorMessage")?,U,&[D(2.0)])?])?}else{left}}){return Ok(Null);}
return Err(v_error_679.get());
}
Ok(U)
}
// LogitechHidppClient_readOnboardProfiles @ 1998
fn v_LogitechHidppClient_readOnboardProfiles_667(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_feature_668=Cell::new(U);
let v_infoReply_669=Cell::new(U);
let v_info_670=Cell::new(U);
let v_buttonCount_671=Cell::new(U);
let v_active_672=Cell::new(U);
let v_currentSector_673=Cell::new(U);
let v_sectorSize_674=Cell::new(U);
let v_directoryBytes_675=Cell::new(U);
let v_directory_676=Cell::new(U);
let v_profiles_677=Cell::new(U);
let _=c.wait(c.method(this,S("open"),&[])?)?;
store(&v_feature_668,c.wait(c.method(this,S("getFeature"),&[c.get(c.load("m_drivers_logitech_hidpp",super::m_drivers_logitech_hidpp::init,"FEATURE")?,S("onboardProfiles"))?])?)?);
if c.truth(B(!c.truth(c.get(v_feature_668.get(),S("index"))?))){return Ok(c.list(&[]));}
store(&v_infoReply_669,c.wait(c.method(this,S("request"),&[c.get(v_feature_668.get(),S("index"))?,c.get(c.load("m_drivers_logitech_onboard_profiles",super::m_drivers_logitech_onboard_profiles::init,"PROFILE_FN")?,S("getInfo"))?])?)?);
store(&v_info_670,c.call(c.load("m_drivers_logitech_onboard_profiles",super::m_drivers_logitech_onboard_profiles::init,"parseProfilesInfo")?,U,&[v_infoReply_669.get()])?);
store(&v_buttonCount_671,c.method(c.global("Math"),S("min"),&[{let left=c.get(v_infoReply_669.get(),D(8.0))?;if left.nil(){D(0.0)}else{left}},D(16.0)])?);
if c.truth(B(!c.truth(c.get(v_info_670.get(),S("profileFormatId"))?))){return Ok(c.list(&[]));}
store(&v_active_672,c.wait(c.method(this,S("request"),&[c.get(v_feature_668.get(),S("index"))?,c.get(c.load("m_drivers_logitech_onboard_profiles",super::m_drivers_logitech_onboard_profiles::init,"PROFILE_FN")?,S("getCurrentProfile"))?])?)?);
store(&v_currentSector_673,D((c.int(D((c.int({let left=c.get(v_active_672.get(),D(3.0))?;if left.nil(){D(0.0)}else{left}})<<(c.int(D(8.0))&31))as f64))|c.int({let left=c.get(v_active_672.get(),D(4.0))?;if left.nil(){D(0.0)}else{left}}))as f64));
store(&v_sectorSize_674,{if c.truth({let left=B(c.cmp(c.get(v_info_670.get(),S("sectorSize"))?,D(0.0))>0.0);if c.truth(left){B(c.cmp(c.get(v_info_670.get(),S("sectorSize"))?,D(1024.0))<=0.0)}else{left}}){c.get(v_info_670.get(),S("sectorSize"))?}else{D(255.0)}});
store(&v_directoryBytes_675,c.wait(c.method(c.method(this,S("readProfileSector"),&[c.get(v_feature_668.get(),S("index"))?,D(0.0),c.method(c.global("Math"),S("min"),&[v_sectorSize_674.get(),D(64.0)])?])?,S("catch"),&[c.func(v_callback_678,false,Some(this),&[])])?)?);
if c.truth(B(!c.truth(v_directoryBytes_675.get()))){return Ok(c.list(&[]));}
store(&v_directory_676,c.call(c.load("m_drivers_logitech_onboard_profiles",super::m_drivers_logitech_onboard_profiles::init,"parseDirectory")?,U,&[v_directoryBytes_675.get()])?);
store(&v_profiles_677,c.list(&[]));
{'v_loop_680: for elem in c.items(v_directory_676.get())?{c.step()?;let v_entry_681=Cell::new(U);store(&v_entry_681,elem);'v_loop_680_next: {{
let v_bytes_682=Cell::new(U);
let v_profile_683=Cell::new(U);
store(&v_bytes_682,c.wait(c.method(this,S("readProfileSector"),&[c.get(v_feature_668.get(),S("index"))?,c.get(v_entry_681.get(),S("sector"))?,v_sectorSize_674.get()])?)?);
store(&v_profile_683,c.call(c.load("m_drivers_logitech_onboard_profiles",super::m_drivers_logitech_onboard_profiles::init,"decodeOnboardProfile")?,U,&[v_bytes_682.get(),c.get(v_info_670.get(),S("profileFormatId"))?,v_entry_681.get(),B(c.eq(c.get(v_entry_681.get(),S("sector"))?,v_currentSector_673.get()))])?);
if c.truth(B(c.cmp(v_buttonCount_671.get(),D(0.0))>0.0)){{

let _={let obj=v_profile_683.get();let key=S("buttonAssignments");c.set(obj,key,c.method(c.get(v_profile_683.get(),S("buttonAssignments"))?,S("slice"),&[D(0.0),v_buttonCount_671.get()])?)?};
let _={let obj=v_profile_683.get();let key=S("gShiftAssignments");c.set(obj,key,c.method(c.get(v_profile_683.get(),S("gShiftAssignments"))?,S("slice"),&[D(0.0),v_buttonCount_671.get()])?)?};
}}
let _=c.method(v_profiles_677.get(),S("push"),&[v_profile_683.get()])?;
}}}}
return Ok(v_profiles_677.get());
}
Ok(U)
}
// LogitechHidppClient_readOnboardProfileVerification @ 2037
fn v_LogitechHidppClient_readOnboardProfileVerification_684(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_feature_685=Cell::new(U);
let v_infoReply_686=Cell::new(U);
let v_info_687=Cell::new(U);
let v_sectorSize_688=Cell::new(U);
let v_modeReply_689=Cell::new(U);
let v_modeValue_690=Cell::new(U);
let v_mode_691=Cell::new(U);
let v_currentProfileReply_692=Cell::new(U);
let v_currentSector_693=Cell::new(U);
let v_directory_694=Cell::new(U);
let v_entries_695=Cell::new(U);
let v_profiles_696=Cell::new(U);
let v_dpiCapabilities_697=Cell::new(U);
let v_reportRateCapabilities_698=Cell::new(U);
let _=c.wait(c.method(this,S("open"),&[])?)?;
store(&v_feature_685,c.wait(c.method(this,S("getFeature"),&[c.get(c.load("m_drivers_logitech_hidpp",super::m_drivers_logitech_hidpp::init,"FEATURE")?,S("onboardProfiles"))?])?)?);
if c.truth(B(!c.truth(c.get(v_feature_685.get(),S("index"))?))){{

return Err(c.new_(c.global("Error"),&[S("This mouse does not expose onboard-profile controls.")])?);
}}
store(&v_infoReply_686,c.wait(c.method(this,S("request"),&[c.get(v_feature_685.get(),S("index"))?,c.get(c.load("m_drivers_logitech_onboard_profiles",super::m_drivers_logitech_onboard_profiles::init,"PROFILE_FN")?,S("getInfo"))?])?)?);
store(&v_info_687,c.call(c.load("m_drivers_logitech_onboard_profiles",super::m_drivers_logitech_onboard_profiles::init,"parseProfilesInfo")?,U,&[v_infoReply_686.get()])?);
if c.truth(B(!c.truth(c.get(v_info_687.get(),S("profileFormatId"))?))){{

return Err(c.new_(c.global("Error"),&[S("The mouse did not report an onboard-profile format.")])?);
}}
store(&v_sectorSize_688,{if c.truth({let left=B(c.cmp(c.get(v_info_687.get(),S("sectorSize"))?,D(0.0))>0.0);if c.truth(left){B(c.cmp(c.get(v_info_687.get(),S("sectorSize"))?,D(1024.0))<=0.0)}else{left}}){c.get(v_info_687.get(),S("sectorSize"))?}else{D(255.0)}});
store(&v_modeReply_689,c.wait(c.method(this,S("request"),&[c.get(v_feature_685.get(),S("index"))?,c.get(c.load("m_drivers_logitech_onboard_profiles",super::m_drivers_logitech_onboard_profiles::init,"PROFILE_FN")?,S("getMode"))?])?)?);
store(&v_modeValue_690,{let left=c.get(v_modeReply_689.get(),D(3.0))?;if left.nil(){D(0.0)}else{left}});
store(&v_mode_691,{if c.truth(B(c.eq(v_modeValue_690.get(),c.get(c.load("m_drivers_logitech_onboard_profiles",super::m_drivers_logitech_onboard_profiles::init,"ONBOARD_MODE")?,S("onboard"))?))){S("Onboard")}else{{if c.truth(B(c.eq(v_modeValue_690.get(),c.get(c.load("m_drivers_logitech_onboard_profiles",super::m_drivers_logitech_onboard_profiles::init,"ONBOARD_MODE")?,S("host"))?))){S("Host")}else{S("Unknown")}}}});
store(&v_currentProfileReply_692,c.wait(c.method(this,S("request"),&[c.get(v_feature_685.get(),S("index"))?,c.get(c.load("m_drivers_logitech_onboard_profiles",super::m_drivers_logitech_onboard_profiles::init,"PROFILE_FN")?,S("getCurrentProfile"))?])?)?);
store(&v_currentSector_693,D((c.int(D((c.int({let left=c.get(v_currentProfileReply_692.get(),D(3.0))?;if left.nil(){D(0.0)}else{left}})<<(c.int(D(8.0))&31))as f64))|c.int({let left=c.get(v_currentProfileReply_692.get(),D(4.0))?;if left.nil(){D(0.0)}else{left}}))as f64));
store(&v_directory_694,c.wait(c.method(this,S("readProfileSector"),&[c.get(v_feature_685.get(),S("index"))?,D(0.0),v_sectorSize_688.get()])?)?);
store(&v_entries_695,c.call(c.load("m_drivers_logitech_onboard_profiles",super::m_drivers_logitech_onboard_profiles::init,"parseDirectory")?,U,&[v_directory_694.get()])?);
store(&v_profiles_696,c.list(&[]));
{'v_loop_699: for elem in c.items(v_entries_695.get())?{c.step()?;let v_entry_700=Cell::new(U);store(&v_entry_700,elem);'v_loop_699_next: {{
let v_bytes_701=Cell::new(U);
store(&v_bytes_701,c.wait(c.method(this,S("readProfileSector"),&[c.get(v_feature_685.get(),S("index"))?,c.get(v_entry_700.get(),S("sector"))?,v_sectorSize_688.get()])?)?);
let _=c.method(v_profiles_696.get(),S("push"),&[c.call(c.load("m_drivers_logitech_onboard_profiles",super::m_drivers_logitech_onboard_profiles::init,"decodeOnboardProfile")?,U,&[v_bytes_701.get(),c.get(v_info_687.get(),S("profileFormatId"))?,v_entry_700.get(),B(c.eq(c.get(v_entry_700.get(),S("sector"))?,v_currentSector_693.get()))])?])?;
}}}}
store(&v_dpiCapabilities_697,c.wait(c.method(this,S("readDpiVerificationCapability"),&[])?)?);
store(&v_reportRateCapabilities_698,c.wait(c.method(this,S("readReportRateVerificationCapability"),&[])?)?);
return Ok(c.obj(&[(S("info"),v_info_687.get()),
(S("infoReply"),v_infoReply_686.get()),
(S("mode"),v_mode_691.get()),
(S("modeValue"),v_modeValue_690.get()),
(S("modeReply"),v_modeReply_689.get()),
(S("currentSector"),v_currentSector_693.get()),
(S("currentProfileReply"),v_currentProfileReply_692.get()),
(S("directory"),v_directory_694.get()),
(S("directoryCrcValid"),B(c.eq(c.call(c.load("m_drivers_logitech_onboard_profiles",super::m_drivers_logitech_onboard_profiles::init,"profileCrc")?,U,&[v_directory_694.get()])?,c.call(c.load("m_drivers_logitech_onboard_profiles",super::m_drivers_logitech_onboard_profiles::init,"storedCrc")?,U,&[v_directory_694.get()])?))),
(S("profiles"),v_profiles_696.get()),
(S("dpiCapabilities"),v_dpiCapabilities_697.get()),
(S("reportRateCapabilities"),v_reportRateCapabilities_698.get())]));
}
Ok(U)
}
// LogitechHidppClient_verificationFeature @ 2084
fn v_LogitechHidppClient_verificationFeature_702(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_extendedId_703=Cell::new(U);
let v_legacyId_704=Cell::new(U);
store(&v_extendedId_703,arg(args,0));
store(&v_legacyId_704,arg(args,1));
{

{'v_loop_705: for elem in c.items(c.list(&[c.list(&[v_extendedId_703.get(),S("extended")]),c.list(&[v_legacyId_704.get(),S("legacy")])]))?{c.step()?;let v_featureId_706=Cell::new(U);
let v_kind_707=Cell::new(U);let v_v_708=elem;store(&v_featureId_706,c.get(v_v_708,D(0.0))?);store(&v_kind_707,c.get(v_v_708,D(1.0))?);'v_loop_705_next: {{

{let result=match (||->Result<Flow,V>{{
let v_featureReply_709=Cell::new(U);
let v_featureIndex_710=Cell::new(U);
store(&v_featureReply_709,c.wait(c.method(this,S("request"),&[D(0.0),D(0.0),D((c.int(v_featureId_706.get())>>(c.int(D(8.0))&31))as f64),D((c.int(v_featureId_706.get())&c.int(D(255.0)))as f64)])?)?);
store(&v_featureIndex_710,{let left=c.get(v_featureReply_709.get(),D(3.0))?;if left.nil(){D(0.0)}else{left}});
if c.truth(B(!c.truth(v_featureIndex_710.get()))){return Ok(Flow::Continue);}
return Ok(Flow::Return(c.obj(&[(S("featureId"),v_featureId_706.get()),
(S("featureIndex"),v_featureIndex_710.get()),
(S("featureVersion"),{let left=c.get(v_featureReply_709.get(),D(6.0))?;if left.nil(){D(0.0)}else{left}}),
(S("kind"),v_kind_707.get()),
(S("replies"),c.list(&[c.obj(&[(S("name"),S("getFeature")),
(S("bytes"),v_featureReply_709.get())])])),
(S("decodedValues"),c.list(&[])),
(S("error"),Null)])));
}Ok(Flow::Next)})(){Err(caught)=>(||->Result<Flow,V>{{


}Ok(Flow::Next)})(),other=>other};match result? {Flow::Next=>{},Flow::Return(v)=>{return Ok(v);},Flow::Break=>{break 'v_loop_705;},Flow::Continue=>{break 'v_loop_705_next;}}}
}}}}
return Ok(Null);
}
Ok(U)
}
// callback @ 2133
fn v_callback_719(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_listBytes_714=caps[0];
let v_value_720=Cell::new(U);
let v_index_721=Cell::new(U);
store(&v_value_720,arg(args,0));
store(&v_index_721,arg(args,1));
Ok({let left={let left=B(c.cmp(v_index_721.get(),D(0.0))>0.0);if c.truth(left){B(c.eq(c.get(c.val(v_listBytes_714),D(c.num(v_index_721.get())-c.num(D(1.0))))?,D(0.0)))}else{left}};if c.truth(left){B(c.eq(v_value_720.get(),D(0.0)))}else{left}})
}
// LogitechHidppClient_readDpiVerificationCapability @ 2107
fn v_LogitechHidppClient_readDpiVerificationCapability_711(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_resolved_712=Cell::new(U);
let v_result_713=Cell::new(U);
store(&v_resolved_712,c.wait(c.method(this,S("verificationFeature"),&[c.get(c.load("m_drivers_logitech_hidpp",super::m_drivers_logitech_hidpp::init,"FEATURE")?,S("extendedDpi"))?,c.get(c.load("m_drivers_logitech_hidpp",super::m_drivers_logitech_hidpp::init,"FEATURE")?,S("adjustableDpi"))?])?)?);
if c.truth(B(!c.truth(v_resolved_712.get()))){return Ok(Null);}
store(&v_result_713,v_resolved_712.get());
{let result=match (||->Result<Flow,V>{{

if c.truth(B(c.eq(c.get(v_result_713.get(),S("kind"))?,S("legacy")))){{

let _=c.method(c.get(v_result_713.get(),S("replies"))?,S("push"),&[c.obj(&[(S("name"),S("getSensorDpiList")),
(S("bytes"),c.wait(c.method(this,S("request"),&[c.get(v_result_713.get(),S("featureIndex"))?,D(16.0),D(0.0)])?)?)])])?;
let _=c.method(c.get(v_result_713.get(),S("replies"))?,S("push"),&[c.obj(&[(S("name"),S("getSensorDpi")),
(S("bytes"),c.wait(c.method(this,S("request"),&[c.get(v_result_713.get(),S("featureIndex"))?,D(32.0),D(0.0)])?)?)])])?;
}}else{{
let v_listBytes_714=c.slot(U);
let _=c.method(c.get(v_result_713.get(),S("replies"))?,S("push"),&[c.obj(&[(S("name"),S("getSensorCapabilities")),
(S("bytes"),c.wait(c.method(this,S("request"),&[c.get(v_result_713.get(),S("featureIndex"))?,D(16.0),D(0.0)])?)?)])])?;
c.assign(v_listBytes_714,c.list(&[]));
{let v_page_716=Cell::new(U);store(&v_page_716,D(0.0));'v_loop_715: while c.truth(B(c.cmp(v_page_716.get(),D(32.0))<0.0)){c.step()?;'v_loop_715_next: {{
let v_reply_717=Cell::new(U);
store(&v_reply_717,c.wait(c.method(this,S("request"),&[c.get(v_result_713.get(),S("featureIndex"))?,D(32.0),D(0.0),D(0.0),v_page_716.get()])?)?);
let _=c.method(c.get(v_result_713.get(),S("replies"))?,S("push"),&[c.obj(&[(S("name"),c.concat(&[S("getSensorDpiList page "),v_page_716.get(),S("")])),
(S("bytes"),v_reply_717.get())])])?;
let _=c.method(c.val(v_listBytes_714),S("push"),&{let mut v_v_718=Vec::new();v_v_718.extend(c.items(c.method(v_reply_717.get(),S("slice"),&[D(6.0)])?)?);v_v_718})?;
if c.truth(c.method(c.val(v_listBytes_714),S("some"),&[c.func(v_callback_719,false,Some(this),&[v_listBytes_714])])?){break 'v_loop_715;}
}}let _={let old=v_page_716.get();let new=c.add(old,D(1.0));store(&v_page_716,new);new};}}
let _=c.method(c.get(v_result_713.get(),S("replies"))?,S("push"),&[c.obj(&[(S("name"),S("getSensorDpi")),
(S("bytes"),c.wait(c.method(this,S("request"),&[c.get(v_result_713.get(),S("featureIndex"))?,D(80.0)])?)?)])])?;
}}
let _={let obj=v_result_713.get();let key=S("decodedValues");c.set(obj,key,c.wait(c.method(this,S("getDpiOptions"),&[])?)?)?};
}Ok(Flow::Next)})(){Err(caught)=>(||->Result<Flow,V>{let v_error_722=Cell::new(U);store(&v_error_722,caught);{

let _={let obj=v_result_713.get();let key=S("error");c.set(obj,key,{if c.truth(B(c.is_a(v_error_722.get(),c.global("Error")))){c.get(v_error_722.get(),S("message"))?}else{S("Could not read DPI capabilities.")}})?};
}Ok(Flow::Next)})(),other=>other};match result? {Flow::Next=>{},Flow::Return(v)=>{return Ok(v);},Flow::Break=>{unreachable!();},Flow::Continue=>{unreachable!();}}}
return Ok(v_result_713.get());
}
Ok(U)
}
// LogitechHidppClient_readReportRateVerificationCapability @ 2148
fn v_LogitechHidppClient_readReportRateVerificationCapability_723(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_resolved_724=Cell::new(U);
let v_result_725=Cell::new(U);
store(&v_resolved_724,c.wait(c.method(this,S("verificationFeature"),&[c.get(c.load("m_drivers_logitech_hidpp",super::m_drivers_logitech_hidpp::init,"FEATURE")?,S("extendedReportRate"))?,c.get(c.load("m_drivers_logitech_hidpp",super::m_drivers_logitech_hidpp::init,"FEATURE")?,S("reportRate"))?])?)?);
if c.truth(B(!c.truth(v_resolved_724.get()))){return Ok(Null);}
store(&v_result_725,v_resolved_724.get());
{let result=match (||->Result<Flow,V>{{

if c.truth(B(c.eq(c.get(v_result_725.get(),S("kind"))?,S("legacy")))){{
let v_listReply_726=Cell::new(U);
store(&v_listReply_726,c.wait(c.method(this,S("request"),&[c.get(v_result_725.get(),S("featureIndex"))?,D(0.0)])?)?);
let _=c.method(c.get(v_result_725.get(),S("replies"))?,S("push"),&[c.obj(&[(S("name"),S("getReportRateList")),
(S("bytes"),v_listReply_726.get())])])?;
let _=c.method(c.get(v_result_725.get(),S("replies"))?,S("push"),&[c.obj(&[(S("name"),S("getReportRate")),
(S("bytes"),c.wait(c.method(this,S("request"),&[c.get(v_result_725.get(),S("featureIndex"))?,D(16.0)])?)?)])])?;
let _={let obj=v_result_725.get();let key=S("decodedValues");c.set(obj,key,c.call(c.load("m_logitech_index",super::m_logitech_index::init,"decodeReportRateBitmap")?,U,&[{let left=c.get(v_listReply_726.get(),D(3.0))?;if left.nil(){D(0.0)}else{left}}])?)?};
}}else{{
let v_connection_727=Cell::new(U);
let v_listReply_728=Cell::new(U);
store(&v_connection_727,c.method(this,S("reportRateConnection"),&[])?);
store(&v_listReply_728,c.wait(c.method(this,S("request"),&[c.get(v_result_725.get(),S("featureIndex"))?,D(16.0),v_connection_727.get()])?)?);
let _=c.method(c.get(v_result_725.get(),S("replies"))?,S("push"),&[c.obj(&[(S("name"),S("getSupportedReportRates")),
(S("bytes"),v_listReply_728.get())])])?;
let _=c.method(c.get(v_result_725.get(),S("replies"))?,S("push"),&[c.obj(&[(S("name"),S("getReportRate")),
(S("bytes"),c.wait(c.method(this,S("request"),&[c.get(v_result_725.get(),S("featureIndex"))?,D(32.0),v_connection_727.get()])?)?)])])?;
let _={let obj=v_result_725.get();let key=S("decodedValues");c.set(obj,key,c.method(this,S("decodeExtendedReportRateMask"),&[v_listReply_728.get()])?)?};
}}
}Ok(Flow::Next)})(){Err(caught)=>(||->Result<Flow,V>{let v_error_729=Cell::new(U);store(&v_error_729,caught);{

let _={let obj=v_result_725.get();let key=S("error");c.set(obj,key,{if c.truth(B(c.is_a(v_error_729.get(),c.global("Error")))){c.get(v_error_729.get(),S("message"))?}else{S("Could not read report-rate capabilities.")}})?};
}Ok(Flow::Next)})(),other=>other};match result? {Flow::Next=>{},Flow::Return(v)=>{return Ok(v);},Flow::Break=>{unreachable!();},Flow::Continue=>{unreachable!();}}}
return Ok(v_result_725.get());
}
Ok(U)
}
// callback @ 2186
fn v_callback_737(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_featureIndex_731=caps[0];
let v_sector_732=caps[1];
let v_length_733=caps[2];
let v_buffer_734=caps[3];
let v_offset_738=Cell::new(U);
store(&v_offset_738,arg(args,0));
{
let v_reply_739=Cell::new(U);
store(&v_reply_739,c.wait(c.method(this,S("requestLong"),&[c.val(v_featureIndex_731),c.get(c.load("m_drivers_logitech_onboard_profiles",super::m_drivers_logitech_onboard_profiles::init,"PROFILE_FN")?,S("memoryRead"))?,c.list(&[D((c.int(D((c.int(c.val(v_sector_732))>>(c.int(D(8.0))&31))as f64))&c.int(D(255.0)))as f64),D((c.int(c.val(v_sector_732))&c.int(D(255.0)))as f64),D((c.int(D((c.int(v_offset_738.get())>>(c.int(D(8.0))&31))as f64))&c.int(D(255.0)))as f64),D((c.int(v_offset_738.get())&c.int(D(255.0)))as f64)])])?)?);
let _=c.method(c.val(v_buffer_734),S("set"),&[c.method(v_reply_739.get(),S("slice"),&[D(3.0),c.add(D(3.0),c.method(c.global("Math"),S("min"),&[D(16.0),D(c.num(c.val(v_length_733))-c.num(v_offset_738.get()))])?)])?,v_offset_738.get()])?;
}
Ok(U)
}
// LogitechHidppClient_readProfileSector @ 2184
fn v_LogitechHidppClient_readProfileSector_730(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_featureIndex_731=c.slot(U);
let v_sector_732=c.slot(U);
let v_length_733=c.slot(U);
c.assign(v_featureIndex_731,arg(args,0));
c.assign(v_sector_732,arg(args,1));
c.assign(v_length_733,arg(args,2));
{
let v_buffer_734=c.slot(U);
let v_readChunk_735=Cell::new(U);
let v_offset_736=Cell::new(U);
c.assign(v_buffer_734,c.new_(c.global("Uint8Array"),&[c.val(v_length_733)])?);
store(&v_readChunk_735,c.func(v_callback_737,true,Some(this),&[v_featureIndex_731,v_sector_732,v_length_733,v_buffer_734]));
store(&v_offset_736,D(0.0));
{'v_loop_740: while c.truth(B(c.cmp(c.add(v_offset_736.get(),D(16.0)),c.val(v_length_733))<=0.0)){c.step()?;'v_loop_740_next: {{

let _=c.wait(c.call(v_readChunk_735.get(),U,&[v_offset_736.get()])?)?;
}}let _={let old=v_offset_736.get();let new=c.add(old,D(16.0));store(&v_offset_736,new);new};}}
if c.truth(B(c.cmp(v_offset_736.get(),c.val(v_length_733))<0.0)){{

let _=c.wait(c.call(v_readChunk_735.get(),U,&[D(c.num(c.val(v_length_733))-c.num(D(16.0)))])?)?;
}}
return Ok(c.val(v_buffer_734));
}
Ok(U)
}
// callback @ 2212
fn v_callback_744(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(Null)
}
// LogitechHidppClient_readHapticConfig @ 2208
fn v_LogitechHidppClient_readHapticConfig_741(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_feature_742=Cell::new(U);
let v_reply_743=Cell::new(U);
store(&v_feature_742,c.wait(c.method(this,S("getFeature"),&[c.get(c.load("m_drivers_logitech_hidpp",super::m_drivers_logitech_hidpp::init,"FEATURE")?,S("haptic"))?])?)?);
if c.truth(B(!c.truth(c.get(v_feature_742.get(),S("index"))?))){return Ok(Null);}
store(&v_reply_743,c.wait(c.method(c.method(this,S("request"),&[c.get(v_feature_742.get(),S("index"))?,c.get(c.load("m_logitech_haptics",super::m_logitech_haptics::init,"LOGITECH_HAPTIC")?,S("get"))?])?,S("catch"),&[c.func(v_callback_744,false,Some(this),&[])])?)?);
return Ok({if c.truth(v_reply_743.get()){c.call(c.load("m_logitech_haptics",super::m_logitech_haptics::init,"decodeHapticConfig")?,U,&[c.method(v_reply_743.get(),S("slice"),&[D(3.0)])?])?}else{Null}});
}
Ok(U)
}
// LogitechHidppClient_writeHapticConfig @ 2220
fn v_LogitechHidppClient_writeHapticConfig_745(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_change_746=Cell::new(U);
store(&v_change_746,arg(args,0));
{
let v_feature_747=Cell::new(U);
let v_current_748=Cell::new(U);
let v_flagByte_749=Cell::new(U);
let v_intensity_750=Cell::new(U);
let v_reply_751=Cell::new(U);
let v_confirmed_752=Cell::new(U);
store(&v_feature_747,c.wait(c.method(this,S("getFeature"),&[c.get(c.load("m_drivers_logitech_hidpp",super::m_drivers_logitech_hidpp::init,"FEATURE")?,S("haptic"))?])?)?);
if c.truth(B(!c.truth(c.get(v_feature_747.get(),S("index"))?))){return Err(c.new_(c.global("Error"),&[S("This mouse has no haptic feature.")])?);}
store(&v_current_748,c.call(c.load("m_logitech_haptics",super::m_logitech_haptics::init,"decodeHapticConfig")?,U,&[c.method(c.wait(c.method(this,S("request"),&[c.get(v_feature_747.get(),S("index"))?,c.get(c.load("m_logitech_haptics",super::m_logitech_haptics::init,"LOGITECH_HAPTIC")?,S("get"))?])?)?,S("slice"),&[D(3.0)])?])?);
if c.truth(B(!c.truth(v_current_748.get()))){return Err(c.new_(c.global("Error"),&[S("The mouse gave no answer when its haptic settings were read.")])?);}
store(&v_flagByte_749,{if c.truth(c.get(v_change_746.get(),S("flag"))?){c.call(c.load("m_logitech_haptics",super::m_logitech_haptics::init,"encodeHapticFlags")?,U,&[c.get(v_current_748.get(),S("flagByte"))?,c.get(c.get(v_change_746.get(),S("flag"))?,S("name"))?,c.get(c.get(v_change_746.get(),S("flag"))?,S("on"))?])?}else{c.get(v_current_748.get(),S("flagByte"))?}});
store(&v_intensity_750,{let left=c.get(v_change_746.get(),S("intensity"))?;if left.nil(){c.get(v_current_748.get(),S("intensity"))?}else{left}});
store(&v_reply_751,c.wait(c.method(this,S("request"),&{let mut v_v_753=Vec::new();v_v_753.push(c.get(v_feature_747.get(),S("index"))?);v_v_753.push(c.get(c.load("m_logitech_haptics",super::m_logitech_haptics::init,"LOGITECH_HAPTIC")?,S("set"))?);v_v_753.extend(c.items(c.call(c.load("m_logitech_haptics",super::m_logitech_haptics::init,"buildHapticConfigWrite")?,U,&[v_flagByte_749.get(),v_intensity_750.get()])?)?);v_v_753})?)?);
store(&v_confirmed_752,c.call(c.load("m_logitech_haptics",super::m_logitech_haptics::init,"decodeHapticConfig")?,U,&[c.method(v_reply_751.get(),S("slice"),&[D(3.0)])?])?);
if c.truth(B(!c.truth(v_confirmed_752.get()))){return Err(c.new_(c.global("Error"),&[S("The mouse gave no answer to the haptic write.")])?);}
return Ok(v_confirmed_752.get());
}
Ok(U)
}
// callback @ 2245
fn v_callback_764(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(Null)
}
// callback @ 2257
fn v_callback_770(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(Null)
}
// callback @ 2261
fn v_callback_772(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(Null)
}
// callback @ 2267
fn v_callback_774(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(Null)
}
// callback @ 2273
fn v_callback_777(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(Null)
}
// LogitechHidppClient_readWheelState @ 2242
fn v_LogitechHidppClient_readWheelState_754(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_smartShift_755=Cell::new(U);
let v_ratchetReply_756=Cell::new(U);
let v_ratchet_757=Cell::new(U);
let v_wheel_758=Cell::new(U);
let v_hiResScroll_759=Cell::new(U);
let v_invertScroll_760=Cell::new(U);
let v_supportsInvertScroll_761=Cell::new(U);
let v_wheelRatchetEngaged_762=Cell::new(U);
let v_thumb_763=Cell::new(U);
store(&v_smartShift_755,c.wait(c.method(this,S("getSmartShift"),&[])?)?);
store(&v_ratchetReply_756,{if c.truth(c.get(v_smartShift_755.get(),S("index"))?){c.wait(c.method(c.method(this,S("request"),&[c.get(v_smartShift_755.get(),S("index"))?,c.get(v_smartShift_755.get(),S("get"))?])?,S("catch"),&[c.func(v_callback_764,false,Some(this),&[])])?)?}else{Null}});
store(&v_ratchet_757,{if c.truth(v_ratchetReply_756.get()){c.call(c.load("m_logitech_wheel",super::m_logitech_wheel::init,"decodeRatchetControl")?,U,&[c.method(v_ratchetReply_756.get(),S("slice"),&[D(3.0)])?])?}else{Null}});
store(&v_wheel_758,c.wait(c.method(this,S("getFeature"),&[c.get(c.load("m_drivers_logitech_hidpp",super::m_drivers_logitech_hidpp::init,"FEATURE")?,S("hiresWheel"))?])?)?);
store(&v_hiResScroll_759,Null);
store(&v_invertScroll_760,Null);
store(&v_supportsInvertScroll_761,{let left='v_opt_765: {c.get({let optional=c.get(this,S("wheelCapabilityCache"))?;if optional.nil(){break 'v_opt_765 U;}optional},S("supportsInvertScroll"))?};if left.nil(){B(false)}else{left}});
store(&v_wheelRatchetEngaged_762,Null);
if c.truth(c.get(v_wheel_758.get(),S("index"))?){{
let v_modeReply_766=Cell::new(U);
let v_stateReply_767=Cell::new(U);
if c.truth(B(c.eq(c.get(this,S("wheelCapabilityCache"))?,U))){{
let v_capabilityReply_768=Cell::new(U);
let v_capabilities_769=Cell::new(U);
store(&v_capabilityReply_768,c.wait(c.method(c.method(this,S("request"),&[c.get(v_wheel_758.get(),S("index"))?,c.get(c.load("m_logitech_wheel",super::m_logitech_wheel::init,"LOGITECH_HIRES_WHEEL")?,S("capabilities"))?])?,S("catch"),&[c.func(v_callback_770,false,Some(this),&[])])?)?);
store(&v_capabilities_769,{if c.truth(v_capabilityReply_768.get()){c.call(c.load("m_logitech_wheel",super::m_logitech_wheel::init,"decodeHiresWheelCapabilities")?,U,&[c.method(v_capabilityReply_768.get(),S("slice"),&[D(3.0)])?])?}else{Null}});
let _={store(&v_supportsInvertScroll_761,{let left='v_opt_771: {c.get({let optional=v_capabilities_769.get();if optional.nil(){break 'v_opt_771 U;}optional},S("supportsInvert"))?};if left.nil(){B(false)}else{left}})};
}}
store(&v_modeReply_766,c.wait(c.method(c.method(this,S("request"),&[c.get(v_wheel_758.get(),S("index"))?,c.get(c.load("m_logitech_wheel",super::m_logitech_wheel::init,"LOGITECH_HIRES_WHEEL")?,S("get"))?])?,S("catch"),&[c.func(v_callback_772,false,Some(this),&[])])?)?);
if c.truth(v_modeReply_766.get()){{
let v_mode_773=Cell::new(U);
store(&v_mode_773,c.call(c.load("m_logitech_wheel",super::m_logitech_wheel::init,"decodeHiresWheelMode")?,U,&[{let left=c.get(v_modeReply_766.get(),D(3.0))?;if left.nil(){D(0.0)}else{left}}])?);
let _={store(&v_hiResScroll_759,c.get(v_mode_773.get(),S("hiRes"))?)};
let _={store(&v_invertScroll_760,{if c.truth(v_supportsInvertScroll_761.get()){c.get(v_mode_773.get(),S("inverted"))?}else{Null}})};
}}
store(&v_stateReply_767,c.wait(c.method(c.method(this,S("request"),&[c.get(v_wheel_758.get(),S("index"))?,c.get(c.load("m_logitech_wheel",super::m_logitech_wheel::init,"LOGITECH_HIRES_WHEEL")?,S("ratchetState"))?])?,S("catch"),&[c.func(v_callback_774,false,Some(this),&[])])?)?);
let _={store(&v_wheelRatchetEngaged_762,{if c.truth(v_stateReply_767.get()){B(c.eq({let left=c.get(v_stateReply_767.get(),D(3.0))?;if left.nil(){D(0.0)}else{left}},D(1.0)))}else{Null}})};
}}else{{
let v_legacyWheel_775=Cell::new(U);
store(&v_legacyWheel_775,c.wait(c.method(this,S("getFeature"),&[c.get(c.load("m_drivers_logitech_hidpp",super::m_drivers_logitech_hidpp::init,"FEATURE")?,S("hiresScrollingLegacy"))?])?)?);
if c.truth(c.get(v_legacyWheel_775.get(),S("index"))?){{
let v_reply_776=Cell::new(U);
store(&v_reply_776,c.wait(c.method(c.method(this,S("request"),&[c.get(v_legacyWheel_775.get(),S("index"))?,c.get(c.load("m_logitech_options",super::m_logitech_options::init,"LOGITECH_HIRES_SCROLLING_LEGACY")?,S("get"))?])?,S("catch"),&[c.func(v_callback_777,false,Some(this),&[])])?)?);
let _={store(&v_hiResScroll_759,{if c.truth(v_reply_776.get()){c.call(c.load("m_logitech_options",super::m_logitech_options::init,"decodeLegacyHiresScrolling")?,U,&[c.method(v_reply_776.get(),S("slice"),&[D(3.0)])?])?}else{Null}})};
}}
}}
store(&v_thumb_763,c.wait(c.method(this,S("readThumbWheelState"),&[])?)?);
let _={let obj=this;let key=S("wheelCapabilityCache");let old=c.get(obj,key)?;let new={let left=old;if left.nil(){c.obj(&[(S("supportsInvertScroll"),v_supportsInvertScroll_761.get()),
(S("supportsThumbWheelInvert"),c.get(v_thumb_763.get(),S("supportsThumbWheelInvert"))?)])}else{left}};c.set(obj,key,new)?;new};
return Ok({let v_obj_778=c.obj(&[]);c.set(v_obj_778,S("wheelMode"),{let left='v_opt_779: {c.get({let optional=v_ratchet_757.get();if optional.nil(){break 'v_opt_779 U;}optional},S("mode"))?};if left.nil(){Null}else{left}})?;
c.set(v_obj_778,S("smartShiftThreshold"),{let left='v_opt_780: {c.get({let optional=v_ratchet_757.get();if optional.nil(){break 'v_opt_780 U;}optional},S("threshold"))?};if left.nil(){Null}else{left}})?;
c.set(v_obj_778,S("hiResScroll"),v_hiResScroll_759.get())?;
c.set(v_obj_778,S("invertScroll"),v_invertScroll_760.get())?;
c.set(v_obj_778,S("supportsInvertScroll"),v_supportsInvertScroll_761.get())?;
c.set(v_obj_778,S("wheelRatchetEngaged"),v_wheelRatchetEngaged_762.get())?;
c.copy(v_obj_778,v_thumb_763.get())?;v_obj_778});
}
Ok(U)
}
// callback @ 2299
fn v_callback_788(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(Null)
}
// callback @ 2302
fn v_callback_789(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(Null)
}
// LogitechHidppClient_readThumbWheelState @ 2293
fn v_LogitechHidppClient_readThumbWheelState_781(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_feature_782=Cell::new(U);
let v_supports_783=Cell::new(U);
let v_status_784=Cell::new(U);
let v_decoded_785=Cell::new(U);
store(&v_feature_782,c.wait(c.method(this,S("getFeature"),&[c.get(c.load("m_drivers_logitech_hidpp",super::m_drivers_logitech_hidpp::init,"FEATURE")?,S("thumbWheel"))?])?)?);
if c.truth(B(!c.truth(c.get(v_feature_782.get(),S("index"))?))){return Ok(c.obj(&[(S("thumbWheelInverted"),Null),
(S("supportsThumbWheelInvert"),B(false))]));}
store(&v_supports_783,{let left='v_opt_786: {c.get({let optional=c.get(this,S("wheelCapabilityCache"))?;if optional.nil(){break 'v_opt_786 U;}optional},S("supportsThumbWheelInvert"))?};if left.nil(){B(false)}else{left}});
if c.truth(B(c.eq(c.get(this,S("wheelCapabilityCache"))?,U))){{
let v_info_787=Cell::new(U);
store(&v_info_787,c.wait(c.method(c.method(this,S("request"),&[c.get(v_feature_782.get(),S("index"))?,c.get(c.load("m_logitech_wheel",super::m_logitech_wheel::init,"LOGITECH_THUMB_WHEEL")?,S("info"))?])?,S("catch"),&[c.func(v_callback_788,false,Some(this),&[])])?)?);
let _={store(&v_supports_783,{if c.truth(v_info_787.get()){B(c.eq(c.call(c.load("m_logitech_wheel",super::m_logitech_wheel::init,"decodeThumbWheelSupportsInvert")?,U,&[c.method(v_info_787.get(),S("slice"),&[D(3.0)])?])?,B(true)))}else{B(false)}})};
}}
store(&v_status_784,c.wait(c.method(c.method(this,S("request"),&[c.get(v_feature_782.get(),S("index"))?,c.get(c.load("m_logitech_wheel",super::m_logitech_wheel::init,"LOGITECH_THUMB_WHEEL")?,S("get"))?])?,S("catch"),&[c.func(v_callback_789,false,Some(this),&[])])?)?);
store(&v_decoded_785,{if c.truth(v_status_784.get()){c.call(c.load("m_logitech_wheel",super::m_logitech_wheel::init,"decodeThumbWheelStatus")?,U,&[c.method(v_status_784.get(),S("slice"),&[D(3.0)])?])?}else{Null}});
return Ok(c.obj(&[(S("thumbWheelInverted"),{let left='v_opt_790: {c.get({let optional=v_decoded_785.get();if optional.nil(){break 'v_opt_790 U;}optional},S("inverted"))?};if left.nil(){Null}else{left}}),
(S("supportsThumbWheelInvert"),v_supports_783.get())]));
}
Ok(U)
}
// LogitechHidppClient_getSmartShift @ 2307
fn v_LogitechHidppClient_getSmartShift_791(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_enhanced_792=Cell::new(U);
let v_legacy_793=Cell::new(U);
store(&v_enhanced_792,c.wait(c.method(this,S("getFeature"),&[c.get(c.load("m_drivers_logitech_hidpp",super::m_drivers_logitech_hidpp::init,"FEATURE")?,S("smartShift"))?])?)?);
if c.truth(c.get(v_enhanced_792.get(),S("index"))?){return Ok({let v_obj_794=c.obj(&[]);c.set(v_obj_794,S("index"),c.get(v_enhanced_792.get(),S("index"))?)?;
c.copy(v_obj_794,c.load("m_logitech_wheel",super::m_logitech_wheel::init,"LOGITECH_SMART_SHIFT")?)?;v_obj_794});}
store(&v_legacy_793,c.wait(c.method(this,S("getFeature"),&[c.get(c.load("m_drivers_logitech_hidpp",super::m_drivers_logitech_hidpp::init,"FEATURE")?,S("smartShiftLegacy"))?])?)?);
return Ok({let v_obj_795=c.obj(&[]);c.set(v_obj_795,S("index"),c.get(v_legacy_793.get(),S("index"))?)?;
c.copy(v_obj_795,c.load("m_logitech_wheel",super::m_logitech_wheel::init,"LOGITECH_SMART_SHIFT_LEGACY")?)?;v_obj_795});
}
Ok(U)
}
// LogitechHidppClient_writeRatchetControl @ 2315
fn v_LogitechHidppClient_writeRatchetControl_796(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_change_797=Cell::new(U);
store(&v_change_797,arg(args,0));
{
let v_feature_798=Cell::new(U);
let v_current_799=Cell::new(U);
let v_confirmed_800=Cell::new(U);
store(&v_feature_798,c.wait(c.method(this,S("getSmartShift"),&[])?)?);
if c.truth(B(!c.truth(c.get(v_feature_798.get(),S("index"))?))){return Err(c.new_(c.global("Error"),&[S("This mouse has no SmartShift feature.")])?);}
store(&v_current_799,c.call(c.load("m_logitech_wheel",super::m_logitech_wheel::init,"decodeRatchetControl")?,U,&[c.method(c.wait(c.method(this,S("request"),&[c.get(v_feature_798.get(),S("index"))?,c.get(v_feature_798.get(),S("get"))?])?)?,S("slice"),&[D(3.0)])?])?);
if c.truth(B(!c.truth(v_current_799.get()))){return Err(c.new_(c.global("Error"),&[S("The mouse gave no answer when its wheel settings were read.")])?);}
let _=c.wait(c.method(this,S("request"),&{let mut v_v_801=Vec::new();v_v_801.push(c.get(v_feature_798.get(),S("index"))?);v_v_801.push(c.get(v_feature_798.get(),S("set"))?);v_v_801.extend(c.items(c.call(c.load("m_logitech_wheel",super::m_logitech_wheel::init,"buildRatchetControlWrite")?,U,&[v_current_799.get(),v_change_797.get()])?)?);v_v_801})?)?;
store(&v_confirmed_800,c.call(c.load("m_logitech_wheel",super::m_logitech_wheel::init,"decodeRatchetControl")?,U,&[c.method(c.wait(c.method(this,S("request"),&[c.get(v_feature_798.get(),S("index"))?,c.get(v_feature_798.get(),S("get"))?])?)?,S("slice"),&[D(3.0)])?])?);
if c.truth(B(!c.truth(v_confirmed_800.get()))){return Err(c.new_(c.global("Error"),&[S("The mouse gave no answer when its wheel settings were read back.")])?);}
return Ok(v_confirmed_800.get());
}
Ok(U)
}
// LogitechHidppClient_setWheelMode @ 2330
fn v_LogitechHidppClient_setWheelMode_802(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_mode_803=Cell::new(U);
store(&v_mode_803,arg(args,0));
{
let v_confirmed_804=Cell::new(U);
store(&v_confirmed_804,c.wait(c.method(this,S("writeRatchetControl"),&[c.obj(&[(S("mode"),v_mode_803.get())])])?)?);
if c.truth(B(!c.eq(c.get(v_confirmed_804.get(),S("mode"))?,v_mode_803.get()))){return Err(c.new_(c.global("Error"),&[c.concat(&[S("The mouse kept the wheel in "),c.get(v_confirmed_804.get(),S("mode"))?,S(" mode.")])])?);}
return Ok(v_mode_803.get());
}
Ok(U)
}
// LogitechHidppClient_setSmartShiftThreshold @ 2337
fn v_LogitechHidppClient_setSmartShiftThreshold_805(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_threshold_806=Cell::new(U);
store(&v_threshold_806,arg(args,0));
{
let v_value_807=Cell::new(U);
let v_confirmed_808=Cell::new(U);
store(&v_value_807,{if c.truth(B(c.eq(v_threshold_806.get(),Null))){c.load("m_logitech_wheel",super::m_logitech_wheel::init,"LOGITECH_SMART_SHIFT_OFF")?}else{c.method(c.global("Math"),S("round"),&[v_threshold_806.get()])?}});
if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_value_807.get()])?));if !c.truth(left){B(c.cmp(v_value_807.get(),D(0.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_value_807.get(),D(255.0))>0.0)}else{left}}){{

return Err(c.new_(c.global("Error"),&[S("A SmartShift threshold must be a whole number between 0 and 255.")])?);
}}
store(&v_confirmed_808,c.wait(c.method(this,S("writeRatchetControl"),&[c.obj(&[(S("threshold"),v_value_807.get())])])?)?);
if c.truth(B(!c.eq(c.get(v_confirmed_808.get(),S("threshold"))?,v_value_807.get()))){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("The mouse kept a SmartShift threshold of "),c.get(v_confirmed_808.get(),S("threshold"))?,S(".")])])?);
}}
return Ok(c.get(v_confirmed_808.get(),S("threshold"))?);
}
Ok(U)
}
// LogitechHidppClient_writeWheelModeBit @ 2353
fn v_LogitechHidppClient_writeWheelModeBit_809(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_bit_810=Cell::new(U);
let v_on_811=Cell::new(U);
store(&v_bit_810,arg(args,0));
store(&v_on_811,arg(args,1));
{
let v_feature_812=Cell::new(U);
let v_current_813=Cell::new(U);
let v_reply_814=Cell::new(U);
store(&v_feature_812,c.wait(c.method(this,S("getFeature"),&[c.get(c.load("m_drivers_logitech_hidpp",super::m_drivers_logitech_hidpp::init,"FEATURE")?,S("hiresWheel"))?])?)?);
if c.truth(B(!c.truth(c.get(v_feature_812.get(),S("index"))?))){return Err(c.new_(c.global("Error"),&[S("This mouse has no hi-resolution wheel feature.")])?);}
store(&v_current_813,{let left=c.get(c.wait(c.method(this,S("request"),&[c.get(v_feature_812.get(),S("index"))?,c.get(c.load("m_logitech_wheel",super::m_logitech_wheel::init,"LOGITECH_HIRES_WHEEL")?,S("get"))?])?)?,D(3.0))?;if left.nil(){D(0.0)}else{left}});
store(&v_reply_814,c.wait(c.method(this,S("request"),&[c.get(v_feature_812.get(),S("index"))?,c.get(c.load("m_logitech_wheel",super::m_logitech_wheel::init,"LOGITECH_HIRES_WHEEL")?,S("set"))?,c.call(c.load("m_logitech_wheel",super::m_logitech_wheel::init,"encodeHiresWheelMode")?,U,&[v_current_813.get(),v_bit_810.get(),v_on_811.get()])?])?)?);
return Ok({let left=c.get(v_reply_814.get(),D(3.0))?;if left.nil(){D(0.0)}else{left}});
}
Ok(U)
}
// LogitechHidppClient_setHiResScroll @ 2361
fn v_LogitechHidppClient_setHiResScroll_815(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_enabled_816=Cell::new(U);
store(&v_enabled_816,arg(args,0));
{
let v_wheel_817=Cell::new(U);
let v_legacy_818=Cell::new(U);
let v_reply_819=Cell::new(U);
let v_confirmed_820=Cell::new(U);
store(&v_wheel_817,c.wait(c.method(this,S("getFeature"),&[c.get(c.load("m_drivers_logitech_hidpp",super::m_drivers_logitech_hidpp::init,"FEATURE")?,S("hiresWheel"))?])?)?);
if c.truth(c.get(v_wheel_817.get(),S("index"))?){{
let v_mode_821=Cell::new(U);
store(&v_mode_821,c.call(c.load("m_logitech_wheel",super::m_logitech_wheel::init,"decodeHiresWheelMode")?,U,&[c.wait(c.method(this,S("writeWheelModeBit"),&[c.get(c.load("m_logitech_wheel",super::m_logitech_wheel::init,"LOGITECH_HIRES_WHEEL_BIT")?,S("hiRes"))?,v_enabled_816.get()])?)?])?);
if c.truth(B(!c.eq(c.get(v_mode_821.get(),S("hiRes"))?,v_enabled_816.get()))){return Err(c.new_(c.global("Error"),&[S("The mouse kept its previous scrolling mode.")])?);}
return Ok(c.get(v_mode_821.get(),S("hiRes"))?);
}}
store(&v_legacy_818,c.wait(c.method(this,S("getFeature"),&[c.get(c.load("m_drivers_logitech_hidpp",super::m_drivers_logitech_hidpp::init,"FEATURE")?,S("hiresScrollingLegacy"))?])?)?);
if c.truth(B(!c.truth(c.get(v_legacy_818.get(),S("index"))?))){return Err(c.new_(c.global("Error"),&[S("This mouse has no hi-resolution wheel feature.")])?);}
let _=c.wait(c.method(this,S("request"),&{let mut v_v_822=Vec::new();v_v_822.push(c.get(v_legacy_818.get(),S("index"))?);v_v_822.push(c.get(c.load("m_logitech_options",super::m_logitech_options::init,"LOGITECH_HIRES_SCROLLING_LEGACY")?,S("set"))?);v_v_822.extend(c.items(c.call(c.load("m_logitech_options",super::m_logitech_options::init,"buildLegacyHiresScrollingWrite")?,U,&[v_enabled_816.get()])?)?);v_v_822})?)?;
store(&v_reply_819,c.wait(c.method(this,S("request"),&[c.get(v_legacy_818.get(),S("index"))?,c.get(c.load("m_logitech_options",super::m_logitech_options::init,"LOGITECH_HIRES_SCROLLING_LEGACY")?,S("get"))?])?)?);
store(&v_confirmed_820,c.call(c.load("m_logitech_options",super::m_logitech_options::init,"decodeLegacyHiresScrolling")?,U,&[c.method(v_reply_819.get(),S("slice"),&[D(3.0)])?])?);
if c.truth(B(!c.eq(v_confirmed_820.get(),v_enabled_816.get()))){return Err(c.new_(c.global("Error"),&[S("The mouse kept its previous scrolling mode.")])?);}
return Ok(v_confirmed_820.get());
}
Ok(U)
}
// LogitechHidppClient_setInvertScroll @ 2379
fn v_LogitechHidppClient_setInvertScroll_823(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_inverted_824=Cell::new(U);
store(&v_inverted_824,arg(args,0));
{
let v_mode_825=Cell::new(U);
store(&v_mode_825,c.call(c.load("m_logitech_wheel",super::m_logitech_wheel::init,"decodeHiresWheelMode")?,U,&[c.wait(c.method(this,S("writeWheelModeBit"),&[c.get(c.load("m_logitech_wheel",super::m_logitech_wheel::init,"LOGITECH_HIRES_WHEEL_BIT")?,S("invert"))?,v_inverted_824.get()])?)?])?);
if c.truth(B(!c.eq(c.get(v_mode_825.get(),S("inverted"))?,v_inverted_824.get()))){return Err(c.new_(c.global("Error"),&[S("The mouse kept its previous scroll direction.")])?);}
return Ok(c.get(v_mode_825.get(),S("inverted"))?);
}
Ok(U)
}
// LogitechHidppClient_setThumbWheelInverted @ 2389
fn v_LogitechHidppClient_setThumbWheelInverted_826(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_inverted_827=Cell::new(U);
store(&v_inverted_827,arg(args,0));
{
let v_feature_828=Cell::new(U);
let v_status_829=Cell::new(U);
let v_after_830=Cell::new(U);
store(&v_feature_828,c.wait(c.method(this,S("getFeature"),&[c.get(c.load("m_drivers_logitech_hidpp",super::m_drivers_logitech_hidpp::init,"FEATURE")?,S("thumbWheel"))?])?)?);
if c.truth(B(!c.truth(c.get(v_feature_828.get(),S("index"))?))){return Err(c.new_(c.global("Error"),&[S("This mouse has no thumb wheel.")])?);}
store(&v_status_829,c.call(c.load("m_logitech_wheel",super::m_logitech_wheel::init,"decodeThumbWheelStatus")?,U,&[c.method(c.wait(c.method(this,S("request"),&[c.get(v_feature_828.get(),S("index"))?,c.get(c.load("m_logitech_wheel",super::m_logitech_wheel::init,"LOGITECH_THUMB_WHEEL")?,S("get"))?])?)?,S("slice"),&[D(3.0)])?])?);
if c.truth(B(!c.truth(v_status_829.get()))){return Err(c.new_(c.global("Error"),&[S("The mouse gave no answer when its thumb wheel was read.")])?);}
let _=c.wait(c.method(this,S("request"),&{let mut v_v_831=Vec::new();v_v_831.push(c.get(v_feature_828.get(),S("index"))?);v_v_831.push(c.get(c.load("m_logitech_wheel",super::m_logitech_wheel::init,"LOGITECH_THUMB_WHEEL")?,S("set"))?);v_v_831.extend(c.items(c.call(c.load("m_logitech_wheel",super::m_logitech_wheel::init,"buildThumbWheelWrite")?,U,&[v_status_829.get(),v_inverted_827.get()])?)?);v_v_831})?)?;
store(&v_after_830,c.call(c.load("m_logitech_wheel",super::m_logitech_wheel::init,"decodeThumbWheelStatus")?,U,&[c.method(c.wait(c.method(this,S("request"),&[c.get(v_feature_828.get(),S("index"))?,c.get(c.load("m_logitech_wheel",super::m_logitech_wheel::init,"LOGITECH_THUMB_WHEEL")?,S("get"))?])?)?,S("slice"),&[D(3.0)])?])?);
if c.truth(B(!c.eq('v_opt_832: {c.get({let optional=v_after_830.get();if optional.nil(){break 'v_opt_832 U;}optional},S("inverted"))?},v_inverted_827.get()))){{

return Err(c.new_(c.global("Error"),&[S("The mouse kept its previous thumb-wheel direction.")])?);
}}
return Ok(c.get(v_after_830.get(),S("inverted"))?);
}
Ok(U)
}
// callback @ 2417
fn v_callback_838(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(Null)
}
// LogitechHidppClient_readFriendlyName @ 2411
fn v_LogitechHidppClient_readFriendlyName_833(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_feature_834=Cell::new(U);
let v_header_835=Cell::new(U);
let v_lengths_836=Cell::new(U);
let v_characters_837=Cell::new(U);
if c.truth(B(!c.eq(c.get(this,S("friendlyNameCache"))?,U))){return Ok(c.get(this,S("friendlyNameCache"))?);}
store(&v_feature_834,c.wait(c.method(this,S("getFeature"),&[c.get(c.load("m_drivers_logitech_hidpp",super::m_drivers_logitech_hidpp::init,"FEATURE")?,S("friendlyName"))?])?)?);
if c.truth(B(!c.truth(c.get(v_feature_834.get(),S("index"))?))){return Ok({let obj=this;let key=S("friendlyNameCache");c.set(obj,key,Null)?});}
store(&v_header_835,c.wait(c.method(c.method(this,S("request"),&[c.get(v_feature_834.get(),S("index"))?,c.get(c.load("m_logitech_friendly_name",super::m_logitech_friendly_name::init,"LOGITECH_FRIENDLY_NAME")?,S("lengths"))?])?,S("catch"),&[c.func(v_callback_838,false,Some(this),&[])])?)?);
store(&v_lengths_836,{if c.truth(v_header_835.get()){c.call(c.load("m_logitech_friendly_name",super::m_logitech_friendly_name::init,"decodeFriendlyNameLengths")?,U,&[c.method(v_header_835.get(),S("slice"),&[D(3.0)])?])?}else{Null}});
if c.truth(B(!c.truth(v_lengths_836.get()))){return Ok(Null);}
if c.truth(B(c.eq(c.get(v_lengths_836.get(),S("length"))?,D(0.0)))){return Ok({let obj=this;let key=S("friendlyNameCache");c.set(obj,key,c.obj(&[(S("name"),S("")),
(S("maxLength"),c.get(v_lengths_836.get(),S("maxLength"))?)]))?});}
store(&v_characters_837,c.list(&[]));
{'v_loop_839: while c.truth(B(c.cmp(c.get(v_characters_837.get(),S("length"))?,c.get(v_lengths_836.get(),S("length"))?)<0.0)){c.step()?;'v_loop_839_next: {{
let v_chunk_840=Cell::new(U);
let v_decoded_841=Cell::new(U);
store(&v_chunk_840,c.wait(c.method(this,S("request"),&[c.get(v_feature_834.get(),S("index"))?,c.get(c.load("m_logitech_friendly_name",super::m_logitech_friendly_name::init,"LOGITECH_FRIENDLY_NAME")?,S("get"))?,c.get(v_characters_837.get(),S("length"))?])?)?);
store(&v_decoded_841,c.call(c.load("m_logitech_friendly_name",super::m_logitech_friendly_name::init,"decodeFriendlyNameChunk")?,U,&[c.method(v_chunk_840.get(),S("slice"),&[D(3.0)])?,D(c.num(c.get(v_lengths_836.get(),S("length"))?)-c.num(c.get(v_characters_837.get(),S("length"))?))])?);
if c.truth(B(c.eq(c.get(v_decoded_841.get(),S("length"))?,D(0.0)))){break 'v_loop_839;}
let _=c.method(v_characters_837.get(),S("push"),&{let mut v_v_842=Vec::new();v_v_842.extend(c.items(v_decoded_841.get())?);v_v_842})?;
}}}}
return Ok({let obj=this;let key=S("friendlyNameCache");c.set(obj,key,c.obj(&[(S("name"),c.call(c.load("m_logitech_friendly_name",super::m_logitech_friendly_name::init,"decodeFriendlyNameText")?,U,&[v_characters_837.get()])?),
(S("maxLength"),c.get(v_lengths_836.get(),S("maxLength"))?)]))?});
}
Ok(U)
}
// LogitechHidppClient_setFriendlyName @ 2438
fn v_LogitechHidppClient_setFriendlyName_843(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_name_844=Cell::new(U);
store(&v_name_844,arg(args,0));
{
let v_feature_845=Cell::new(U);
let v_header_846=Cell::new(U);
let v_lengths_847=Cell::new(U);
let v_rejection_848=Cell::new(U);
let v_confirmed_849=Cell::new(U);
store(&v_feature_845,c.wait(c.method(this,S("getFeature"),&[c.get(c.load("m_drivers_logitech_hidpp",super::m_drivers_logitech_hidpp::init,"FEATURE")?,S("friendlyName"))?])?)?);
if c.truth(B(!c.truth(c.get(v_feature_845.get(),S("index"))?))){return Err(c.new_(c.global("Error"),&[S("This mouse cannot be renamed.")])?);}
store(&v_header_846,c.wait(c.method(this,S("request"),&[c.get(v_feature_845.get(),S("index"))?,c.get(c.load("m_logitech_friendly_name",super::m_logitech_friendly_name::init,"LOGITECH_FRIENDLY_NAME")?,S("lengths"))?])?)?);
store(&v_lengths_847,c.call(c.load("m_logitech_friendly_name",super::m_logitech_friendly_name::init,"decodeFriendlyNameLengths")?,U,&[c.method(v_header_846.get(),S("slice"),&[D(3.0)])?])?);
if c.truth(B(!c.truth(v_lengths_847.get()))){return Err(c.new_(c.global("Error"),&[S("This mouse did not report how long a name it accepts.")])?);}
store(&v_rejection_848,c.call(c.load("m_logitech_friendly_name",super::m_logitech_friendly_name::init,"rejectFriendlyName")?,U,&[v_name_844.get(),c.get(v_lengths_847.get(),S("maxLength"))?])?);
if c.truth(B(c.eq(v_rejection_848.get(),S("empty")))){return Err(c.new_(c.global("Error"),&[S("A name cannot be empty.")])?);}
if c.truth(B(c.eq(v_rejection_848.get(),S("non-ascii")))){return Err(c.new_(c.global("Error"),&[S("A name may only contain plain ASCII characters.")])?);}
if c.truth(B(!c.eq(v_rejection_848.get(),Null))){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("This mouse allows at most "),c.get(v_lengths_847.get(),S("maxLength"))?,S(" characters.")])])?);
}}
let _=c.wait(c.method(this,S("requestLong"),&[c.get(v_feature_845.get(),S("index"))?,c.get(c.load("m_logitech_friendly_name",super::m_logitech_friendly_name::init,"LOGITECH_FRIENDLY_NAME")?,S("set"))?,c.call(c.load("m_logitech_friendly_name",super::m_logitech_friendly_name::init,"buildFriendlyNameWrite")?,U,&[v_name_844.get()])?])?)?;
let _={let obj=this;let key=S("friendlyNameCache");c.set(obj,key,U)?};
store(&v_confirmed_849,c.wait(c.method(this,S("readFriendlyName"),&[])?)?);
if c.truth(B(!c.eq('v_opt_850: {c.get({let optional=v_confirmed_849.get();if optional.nil(){break 'v_opt_850 U;}optional},S("name"))?},c.method(v_name_844.get(),S("trim"),&[])?))){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("The mouse kept the name \""),{let left='v_opt_851: {c.get({let optional=v_confirmed_849.get();if optional.nil(){break 'v_opt_851 U;}optional},S("name"))?};if left.nil(){S("")}else{left}},S("\".")])])?);
}}
return Ok(c.get(v_confirmed_849.get(),S("name"))?);
}
Ok(U)
}
// callback @ 2475
fn v_callback_857(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(Null)
}
// callback @ 2483
fn v_callback_861(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(Null)
}
// LogitechHidppClient_readHostState @ 2469
fn v_LogitechHidppClient_readHostState_852(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_feature_853=Cell::new(U);
let v_reply_854=Cell::new(U);
let v_info_855=Cell::new(U);
let v_paired_856=Cell::new(U);
if c.truth(B(!c.eq(c.get(this,S("hostStateCache"))?,U))){return Ok(c.get(this,S("hostStateCache"))?);}
store(&v_feature_853,c.wait(c.method(this,S("getFeature"),&[c.get(c.load("m_drivers_logitech_hidpp",super::m_drivers_logitech_hidpp::init,"FEATURE")?,S("hostsInfo"))?])?)?);
if c.truth(B(!c.truth(c.get(v_feature_853.get(),S("index"))?))){return Ok({let obj=this;let key=S("hostStateCache");c.set(obj,key,Null)?});}
store(&v_reply_854,c.wait(c.method(c.method(this,S("request"),&[c.get(v_feature_853.get(),S("index"))?,c.get(c.load("m_logitech_hosts",super::m_logitech_hosts::init,"LOGITECH_HOSTS")?,S("info"))?])?,S("catch"),&[c.func(v_callback_857,false,Some(this),&[])])?)?);
store(&v_info_855,{if c.truth(v_reply_854.get()){c.call(c.load("m_logitech_hosts",super::m_logitech_hosts::init,"decodeHostsInfo")?,U,&[c.method(v_reply_854.get(),S("slice"),&[D(3.0)])?])?}else{Null}});
if c.truth(B(!c.truth(v_info_855.get()))){return Ok(Null);}
store(&v_paired_856,c.list(&[]));
{let v_slot_859=Cell::new(U);store(&v_slot_859,D(0.0));'v_loop_858: while c.truth(B(c.cmp(v_slot_859.get(),c.get(v_info_855.get(),S("hostCount"))?)<0.0)){c.step()?;'v_loop_858_next: {{
let v_entry_860=Cell::new(U);
store(&v_entry_860,c.wait(c.method(c.method(this,S("request"),&[c.get(v_feature_853.get(),S("index"))?,c.get(c.load("m_logitech_hosts",super::m_logitech_hosts::init,"LOGITECH_HOSTS")?,S("host"))?,v_slot_859.get()])?,S("catch"),&[c.func(v_callback_861,false,Some(this),&[])])?)?);
let _=c.method(v_paired_856.get(),S("push"),&[{if c.truth(v_entry_860.get()){B(c.eq(c.call(c.load("m_logitech_hosts",super::m_logitech_hosts::init,"decodeHostPaired")?,U,&[c.method(v_entry_860.get(),S("slice"),&[D(3.0)])?])?,B(true)))}else{B(false)}}])?;
}}let _={let old=v_slot_859.get();let new=c.add(old,D(1.0));store(&v_slot_859,new);new};}}
return Ok({let obj=this;let key=S("hostStateCache");c.set(obj,key,c.obj(&[(S("info"),v_info_855.get()),
(S("paired"),v_paired_856.get())]))?});
}
Ok(U)
}
// LogitechHidppClient_requestHostSwitch @ 2503
fn v_LogitechHidppClient_requestHostSwitch_862(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_slot_863=Cell::new(U);
store(&v_slot_863,arg(args,0));
{
let v_state_864=Cell::new(U);
let v_rejection_865=Cell::new(U);
let v_feature_866=Cell::new(U);
store(&v_state_864,c.wait(c.method(this,S("readHostState"),&[])?)?);
store(&v_rejection_865,c.call(c.load("m_logitech_hosts",super::m_logitech_hosts::init,"rejectHostSwitch")?,U,&[v_slot_863.get(),{let left='v_opt_867: {c.get({let optional=v_state_864.get();if optional.nil(){break 'v_opt_867 U;}optional},S("info"))?};if left.nil(){Null}else{left}},{let left='v_opt_868: {c.get({let optional=v_state_864.get();if optional.nil(){break 'v_opt_868 U;}optional},S("paired"))?};if left.nil(){c.list(&[])}else{left}}])?);
if c.truth(B(c.eq(v_rejection_865.get(),S("no-hosts")))){return Err(c.new_(c.global("Error"),&[S("This mouse does not report Easy-Switch hosts.")])?);}
if c.truth(B(c.eq(v_rejection_865.get(),S("already-current")))){return Err(c.new_(c.global("Error"),&[S("The mouse is already on that computer.")])?);}
if c.truth(B(c.eq(v_rejection_865.get(),S("empty-slot")))){{

return Err(c.new_(c.global("Error"),&[c.add(c.concat(&[S("Computer "),c.add(v_slot_863.get(),D(1.0)),S(" has nothing paired to it. Switching there would leave the mouse ")]),S("unreachable until you press the button underneath it."))])?);
}}
if c.truth(B(!c.eq(v_rejection_865.get(),Null))){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("Computer "),c.add(v_slot_863.get(),D(1.0)),S(" is not one of this mouse's slots.")])])?);
}}
store(&v_feature_866,c.wait(c.method(this,S("getFeature"),&[c.get(c.load("m_drivers_logitech_hidpp",super::m_drivers_logitech_hidpp::init,"FEATURE")?,S("changeHost"))?])?)?);
if c.truth(B(!c.truth(c.get(v_feature_866.get(),S("index"))?))){return Err(c.new_(c.global("Error"),&[S("This mouse has no 0x1814 CHANGE HOST feature.")])?);}
{let result=match (||->Result<Flow,V>{{

let _=c.wait(c.method(this,S("requestWithOptions"),&[c.get(v_feature_866.get(),S("index"))?,c.get(c.load("m_logitech_hosts",super::m_logitech_hosts::init,"LOGITECH_CHANGE_HOST")?,S("set"))?,c.call(c.load("m_logitech_hosts",super::m_logitech_hosts::init,"buildHostSwitchWrite")?,U,&[v_slot_863.get()])?,c.obj(&[(S("timeoutMs"),c.load("m_drivers_logitech_hidpp",super::m_drivers_logitech_hidpp::init,"HOST_SWITCH_ACK_TIMEOUT_MS")?)])])?)?;
}Ok(Flow::Next)})(){Err(caught)=>(||->Result<Flow,V>{let v_error_869=Cell::new(U);store(&v_error_869,caught);{

if c.truth(B(c.is_a(v_error_869.get(),c.load("m_drivers_logitech_hidpp",super::m_drivers_logitech_hidpp::init,"HidppTimeoutError")?))){return Ok(Flow::Return(U));}
return Err(v_error_869.get());
}Ok(Flow::Next)})(),other=>other};match result? {Flow::Next=>{},Flow::Return(v)=>{return Ok(v);},Flow::Break=>{unreachable!();},Flow::Continue=>{unreachable!();}}}
}
Ok(U)
}
// LogitechHidppClient_readButtons @ 2547
fn v_LogitechHidppClient_readButtons_870(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_feature_871=Cell::new(U);
let v_infos_872=Cell::new(U);
let v_controls_873=Cell::new(U);
store(&v_feature_871,c.wait(c.method(this,S("getFeature"),&[c.get(c.load("m_drivers_logitech_hidpp",super::m_drivers_logitech_hidpp::init,"FEATURE")?,S("reprogControls"))?])?)?);
if c.truth(B(!c.truth(c.get(v_feature_871.get(),S("index"))?))){return Ok(c.list(&[]));}
let _={let obj=this;let key=S("reprogControlsFeatureIndex");c.set(obj,key,c.get(v_feature_871.get(),S("index"))?)?};
if c.truth(B(c.eq(c.get(this,S("controlInfoCache"))?,U))){{
let v_count_874=Cell::new(U);
let v_infos_875=Cell::new(U);
store(&v_count_874,{let left=c.get(c.wait(c.method(this,S("request"),&[c.get(v_feature_871.get(),S("index"))?,c.get(c.load("m_logitech_controls",super::m_logitech_controls::init,"LOGITECH_REPROG_CONTROLS")?,S("count"))?])?)?,D(3.0))?;if left.nil(){D(0.0)}else{left}});
store(&v_infos_875,c.list(&[]));
{let v_index_877=Cell::new(U);store(&v_index_877,D(0.0));'v_loop_876: while c.truth(B(c.cmp(v_index_877.get(),v_count_874.get())<0.0)){c.step()?;'v_loop_876_next: {{
let v_reply_878=Cell::new(U);
let v_info_879=Cell::new(U);
store(&v_reply_878,c.wait(c.method(this,S("request"),&[c.get(v_feature_871.get(),S("index"))?,c.get(c.load("m_logitech_controls",super::m_logitech_controls::init,"LOGITECH_REPROG_CONTROLS")?,S("info"))?,v_index_877.get()])?)?);
store(&v_info_879,c.call(c.load("m_logitech_controls",super::m_logitech_controls::init,"decodeControlInfo")?,U,&[c.method(v_reply_878.get(),S("slice"),&[D(3.0)])?])?);
if c.truth(v_info_879.get()){let _=c.method(v_infos_875.get(),S("push"),&[v_info_879.get()])?;}
}}let _={let old=v_index_877.get();let new=c.add(old,D(1.0));store(&v_index_877,new);new};}}
let _={let obj=this;let key=S("controlInfoCache");c.set(obj,key,v_infos_875.get())?};
}}
store(&v_infos_872,c.get(this,S("controlInfoCache"))?);
store(&v_controls_873,c.list(&[]));
{'v_loop_880: for elem in c.items(v_infos_872.get())?{c.step()?;let v_info_881=Cell::new(U);store(&v_info_881,elem);'v_loop_880_next: {{
let v_reply_882=Cell::new(U);
let v_reporting_883=Cell::new(U);
store(&v_reply_882,c.wait(c.method(this,S("request"),&[c.get(v_feature_871.get(),S("index"))?,c.get(c.load("m_logitech_controls",super::m_logitech_controls::init,"LOGITECH_REPROG_CONTROLS")?,S("reporting"))?,D((c.int(c.get(v_info_881.get(),S("controlId"))?)>>(c.int(D(8.0))&31))as f64),D((c.int(c.get(v_info_881.get(),S("controlId"))?)&c.int(D(255.0)))as f64)])?)?);
store(&v_reporting_883,c.call(c.load("m_logitech_controls",super::m_logitech_controls::init,"decodeControlReporting")?,U,&[c.method(v_reply_882.get(),S("slice"),&[D(3.0)])?])?);
if c.truth(B(!c.truth(v_reporting_883.get()))){break 'v_loop_880_next;}
let _=c.method(v_controls_873.get(),S("push"),&[{let v_obj_884=c.obj(&[]);c.copy(v_obj_884,v_info_881.get())?;
c.copy(v_obj_884,v_reporting_883.get())?;
c.set(v_obj_884,S("name"),c.call(c.load("m_logitech_controls",super::m_logitech_controls::init,"logitechControlName")?,U,&[c.get(v_info_881.get(),S("controlId"))?])?)?;
c.set(v_obj_884,S("taskName"),c.call(c.load("m_logitech_controls",super::m_logitech_controls::init,"logitechTaskName")?,U,&[c.get(v_info_881.get(),S("taskId"))?])?)?;
c.set(v_obj_884,S("reprogrammable"),B(!c.eq(D((c.int(c.get(v_info_881.get(),S("flags"))?)&c.int(c.get(c.load("m_logitech_controls",super::m_logitech_controls::init,"LOGITECH_KEY_FLAG")?,S("reprogrammable"))?))as f64),D(0.0))))?;
c.set(v_obj_884,S("virtual"),B(!c.eq(D((c.int(c.get(v_info_881.get(),S("flags"))?)&c.int(c.get(c.load("m_logitech_controls",super::m_logitech_controls::init,"LOGITECH_KEY_FLAG")?,S("virtual"))?))as f64),D(0.0))))?;
c.set(v_obj_884,S("remappableTo"),c.call(c.load("m_logitech_controls",super::m_logitech_controls::init,"remappableControlTargets")?,U,&[v_info_881.get(),v_infos_872.get()])?)?;v_obj_884}])?;
}}}}
return Ok(v_controls_873.get());
}
Ok(U)
}
// callback @ 2598
fn v_callback_893(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_controlId_886=caps[0];
let v_candidate_894=Cell::new(U);
store(&v_candidate_894,arg(args,0));
Ok(B(c.eq(c.get(v_candidate_894.get(),S("controlId"))?,c.val(v_controlId_886))))
}
// callback @ 2606
fn v_callback_895(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_controlId_886=caps[0];
let v_candidate_896=Cell::new(U);
store(&v_candidate_896,arg(args,0));
Ok(B(c.eq(c.get(v_candidate_896.get(),S("controlId"))?,c.val(v_controlId_886))))
}
// LogitechHidppClient_setButtonMapping @ 2593
fn v_LogitechHidppClient_setButtonMapping_885(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_controlId_886=c.slot(U);
let v_targetControlId_887=Cell::new(U);
c.assign(v_controlId_886,arg(args,0));
store(&v_targetControlId_887,arg(args,1));
{
let v_feature_888=Cell::new(U);
let v_before_889=Cell::new(U);
let v_control_890=Cell::new(U);
let v_after_891=Cell::new(U);
let v_confirmed_892=Cell::new(U);
store(&v_feature_888,c.wait(c.method(this,S("getFeature"),&[c.get(c.load("m_drivers_logitech_hidpp",super::m_drivers_logitech_hidpp::init,"FEATURE")?,S("reprogControls"))?])?)?);
if c.truth(B(!c.truth(c.get(v_feature_888.get(),S("index"))?))){return Err(c.new_(c.global("Error"),&[S("This mouse does not expose reprogrammable controls.")])?);}
store(&v_before_889,c.wait(c.method(this,S("readButtons"),&[])?)?);
store(&v_control_890,c.method(v_before_889.get(),S("find"),&[c.func(v_callback_893,false,Some(this),&[v_controlId_886])])?);
if c.truth(B(!c.truth(v_control_890.get()))){return Err(c.new_(c.global("Error"),&[S("That control is not present on this mouse.")])?);}
if c.truth({let left=B(!c.truth(c.get(v_control_890.get(),S("reprogrammable"))?));if !c.truth(left){B(!c.truth(c.method(c.get(v_control_890.get(),S("remappableTo"))?,S("includes"),&[v_targetControlId_887.get()])?))}else{left}}){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S(""),c.get(v_control_890.get(),S("name"))?,S(" cannot be remapped to "),c.call(c.load("m_logitech_controls",super::m_logitech_controls::init,"logitechControlName")?,U,&[v_targetControlId_887.get()])?,S(".")])])?);
}}
let _=c.wait(c.method(this,S("requestLong"),&[c.get(v_feature_888.get(),S("index"))?,c.get(c.load("m_logitech_controls",super::m_logitech_controls::init,"LOGITECH_REPROG_CONTROLS")?,S("setReporting"))?,c.call(c.load("m_logitech_controls",super::m_logitech_controls::init,"buildControlRemapWrite")?,U,&[c.val(v_controlId_886),v_targetControlId_887.get()])?])?)?;
store(&v_after_891,c.wait(c.method(this,S("readButtons"),&[])?)?);
store(&v_confirmed_892,c.method(v_after_891.get(),S("find"),&[c.func(v_callback_895,false,Some(this),&[v_controlId_886])])?);
if c.truth(B(!c.eq('v_opt_897: {c.get({let optional=v_confirmed_892.get();if optional.nil(){break 'v_opt_897 U;}optional},S("mappedTo"))?},v_targetControlId_887.get()))){{

return Err(c.new_(c.global("Error"),&[c.add(c.concat(&[S("The mouse kept "),c.get(v_control_890.get(),S("name"))?,S(" pointing at ")]),c.concat(&[S(""),c.call(c.load("m_logitech_controls",super::m_logitech_controls::init,"logitechControlName")?,U,&[{let left='v_opt_898: {c.get({let optional=v_confirmed_892.get();if optional.nil(){break 'v_opt_898 U;}optional},S("mappedTo"))?};if left.nil(){D(0.0)}else{left}}])?,S(".")]))])?);
}}
return Ok(v_after_891.get());
}
Ok(U)
}
// callback @ 2619
fn v_callback_908(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_controlId_906=caps[0];
let v_candidate_909=Cell::new(U);
store(&v_candidate_909,arg(args,0));
Ok(B(c.eq(c.get(v_candidate_909.get(),S("controlId"))?,c.val(v_controlId_906))))
}
// callback @ 2618
fn v_callback_905(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_before_902=caps[0];
let v_controlId_906=c.slot(U);
c.assign(v_controlId_906,arg(args,0));
{
let v_control_907=Cell::new(U);
store(&v_control_907,c.method(c.val(v_before_902),S("find"),&[c.func(v_callback_908,false,Some(this),&[v_controlId_906])])?);
if c.truth({let left=B(!c.truth(v_control_907.get()));if !c.truth(left){B(c.eq(D((c.int(c.get(v_control_907.get(),S("flags"))?)&c.int(c.get(c.load("m_logitech_controls",super::m_logitech_controls::init,"LOGITECH_KEY_FLAG")?,S("divertable"))?))as f64),D(0.0)))}else{left}}){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S(""),{let left='v_opt_910: {c.get({let optional=v_control_907.get();if optional.nil(){break 'v_opt_910 U;}optional},S("name"))?};if left.nil(){c.call(c.load("m_logitech_controls",super::m_logitech_controls::init,"logitechControlName")?,U,&[c.val(v_controlId_906)])?}else{left}},S(" cannot be taken over by OpenMouse.")])])?);
}}
return Ok(v_control_907.get());
}
Ok(U)
}
// callback @ 2636
fn v_callback_917(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_control_915=caps[0];
let v_candidate_918=Cell::new(U);
store(&v_candidate_918,arg(args,0));
Ok(B(c.eq(c.get(v_candidate_918.get(),S("controlId"))?,c.get(c.val(v_control_915),S("controlId"))?)))
}
// callback @ 2644
fn v_callback_923(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(U)
}
// LogitechHidppClient_divertButtons @ 2613
fn v_LogitechHidppClient_divertButtons_899(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_controlIds_900=Cell::new(U);
store(&v_controlIds_900,arg(args,0));
{
let v_feature_901=Cell::new(U);
let v_before_902=c.slot(U);
let v_wanted_903=Cell::new(U);
let v_acquired_904=Cell::new(U);
store(&v_feature_901,c.wait(c.method(this,S("getFeature"),&[c.get(c.load("m_drivers_logitech_hidpp",super::m_drivers_logitech_hidpp::init,"FEATURE")?,S("reprogControls"))?])?)?);
if c.truth(B(!c.truth(c.get(v_feature_901.get(),S("index"))?))){return Err(c.new_(c.global("Error"),&[S("This mouse does not expose reprogrammable controls.")])?);}
c.assign(v_before_902,c.wait(c.method(this,S("readButtons"),&[])?)?);
store(&v_wanted_903,c.method(v_controlIds_900.get(),S("map"),&[c.func(v_callback_905,false,Some(this),&[v_before_902])])?);
let _={let obj=this;let key=S("reprogControlsFeatureIndex");c.set(obj,key,c.get(v_feature_901.get(),S("index"))?)?};
store(&v_acquired_904,c.list(&[]));
{let result=match (||->Result<Flow,V>{{
let v_after_911=Cell::new(U);
{'v_loop_912: for elem in c.items(v_wanted_903.get())?{c.step()?;let v_control_913=Cell::new(U);store(&v_control_913,elem);'v_loop_912_next: {{

if c.truth(c.get(v_control_913.get(),S("diverted"))?){break 'v_loop_912_next;}
let _=c.method(v_acquired_904.get(),S("push"),&[c.get(v_control_913.get(),S("controlId"))?])?;
let _=c.wait(c.method(this,S("requestLong"),&[c.get(v_feature_901.get(),S("index"))?,c.get(c.load("m_logitech_controls",super::m_logitech_controls::init,"LOGITECH_REPROG_CONTROLS")?,S("setReporting"))?,c.call(c.load("m_logitech_controls",super::m_logitech_controls::init,"buildControlDiversionSetWrite")?,U,&[c.get(v_control_913.get(),S("controlId"))?])?])?)?;
}}}}
store(&v_after_911,c.wait(c.method(this,S("readButtons"),&[])?)?);
{'v_loop_914: for elem in c.items(v_wanted_903.get())?{c.step()?;let v_control_915=c.slot(U);c.assign(v_control_915,elem);'v_loop_914_next: {{
let v_now_916=Cell::new(U);
store(&v_now_916,c.method(v_after_911.get(),S("find"),&[c.func(v_callback_917,false,Some(this),&[v_control_915])])?);
if c.truth(B(!c.truth('v_opt_919: {c.get({let optional=v_now_916.get();if optional.nil(){break 'v_opt_919 U;}optional},S("diverted"))?}))){return Err(c.new_(c.global("Error"),&[c.concat(&[S("The mouse did not hand "),c.get(c.val(v_control_915),S("name"))?,S(" over.")])])?);}
}}}}
return Ok(Flow::Return(v_after_911.get()));
}Ok(Flow::Next)})(){Err(caught)=>(||->Result<Flow,V>{let v_error_920=Cell::new(U);store(&v_error_920,caught);{

{'v_loop_921: for elem in c.items(v_acquired_904.get())?{c.step()?;let v_controlId_922=Cell::new(U);store(&v_controlId_922,elem);'v_loop_921_next: {{

let _=c.wait(c.method(c.method(this,S("requestLong"),&[c.get(v_feature_901.get(),S("index"))?,c.get(c.load("m_logitech_controls",super::m_logitech_controls::init,"LOGITECH_REPROG_CONTROLS")?,S("setReporting"))?,c.call(c.load("m_logitech_controls",super::m_logitech_controls::init,"buildControlDiversionClearWrite")?,U,&[v_controlId_922.get()])?])?,S("catch"),&[c.func(v_callback_923,false,Some(this),&[])])?)?;
}}}}
return Err(v_error_920.get());
}Ok(Flow::Next)})(),other=>other};match result? {Flow::Next=>{},Flow::Return(v)=>{return Ok(v);},Flow::Break=>{unreachable!();},Flow::Continue=>{unreachable!();}}}
}
Ok(U)
}
// LogitechHidppClient_readOnboardMacroSupport @ 2649
fn v_LogitechHidppClient_readOnboardMacroSupport_924(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_feature_925=Cell::new(U);
let v_info_926=Cell::new(U);
let v_sectorSize_927=Cell::new(U);
store(&v_feature_925,c.wait(c.method(this,S("getFeature"),&[c.get(c.load("m_drivers_logitech_hidpp",super::m_drivers_logitech_hidpp::init,"FEATURE")?,S("onboardProfiles"))?])?)?);
if c.truth(B(!c.truth(c.get(v_feature_925.get(),S("index"))?))){return Ok(Null);}
store(&v_info_926,c.call(c.load("m_drivers_logitech_onboard_profiles",super::m_drivers_logitech_onboard_profiles::init,"parseProfilesInfo")?,U,&[c.wait(c.method(this,S("request"),&[c.get(v_feature_925.get(),S("index"))?,c.get(c.load("m_drivers_logitech_onboard_profiles",super::m_drivers_logitech_onboard_profiles::init,"PROFILE_FN")?,S("getInfo"))?])?)?])?);
if c.truth({let left=B(c.eq(c.get(v_info_926.get(),S("macroFormatId"))?,D(0.0)));if !c.truth(left){B(!c.truth(c.call(c.load("m_drivers_logitech_onboard_profiles",super::m_drivers_logitech_onboard_profiles::init,"supportsOnboardMacros")?,U,&[c.get(v_info_926.get(),S("profileFormatId"))?])?))}else{left}}){return Ok(Null);}
store(&v_sectorSize_927,{if c.truth({let left=B(c.cmp(c.get(v_info_926.get(),S("sectorSize"))?,D(0.0))>0.0);if c.truth(left){B(c.cmp(c.get(v_info_926.get(),S("sectorSize"))?,D(1024.0))<=0.0)}else{left}}){c.get(v_info_926.get(),S("sectorSize"))?}else{D(255.0)}});
return Ok(c.obj(&[(S("sectorSize"),v_sectorSize_927.get()),
(S("buttonCount"),c.get(v_info_926.get(),S("buttonCount"))?)]));
}
Ok(U)
}
// callback @ 2673
fn v_callback_934(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_control_935=Cell::new(U);
store(&v_control_935,arg(args,0));
Ok(c.get(v_control_935.get(),S("diverted"))?)
}
// callback @ 2680
fn v_callback_938(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_control_939=Cell::new(U);
store(&v_control_939,arg(args,0));
Ok(c.get(v_control_939.get(),S("diverted"))?)
}
// callback @ 2682
fn v_callback_940(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_control_941=Cell::new(U);
store(&v_control_941,arg(args,0));
Ok(c.get(v_control_941.get(),S("name"))?)
}
// callback @ 2686
fn v_callback_945(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_control_943=caps[0];
let v_candidate_946=Cell::new(U);
store(&v_candidate_946,arg(args,0));
Ok(B(c.eq(c.get(v_candidate_946.get(),S("controlId"))?,c.get(c.val(v_control_943),S("controlId"))?)))
}
// LogitechHidppClient_clearButtonDiversion @ 2668
fn v_LogitechHidppClient_clearButtonDiversion_928(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_feature_929=Cell::new(U);
let v_before_930=Cell::new(U);
let v_diverted_931=Cell::new(U);
let v_after_932=Cell::new(U);
let v_stuck_933=Cell::new(U);
store(&v_feature_929,c.wait(c.method(this,S("getFeature"),&[c.get(c.load("m_drivers_logitech_hidpp",super::m_drivers_logitech_hidpp::init,"FEATURE")?,S("reprogControls"))?])?)?);
if c.truth(B(!c.truth(c.get(v_feature_929.get(),S("index"))?))){return Err(c.new_(c.global("Error"),&[S("This mouse does not expose reprogrammable controls.")])?);}
store(&v_before_930,c.wait(c.method(this,S("readButtons"),&[])?)?);
store(&v_diverted_931,c.method(v_before_930.get(),S("filter"),&[c.func(v_callback_934,false,Some(this),&[])])?);
if c.truth(B(!c.truth(c.get(v_diverted_931.get(),S("length"))?))){return Ok(v_before_930.get());}
{'v_loop_936: for elem in c.items(v_diverted_931.get())?{c.step()?;let v_control_937=Cell::new(U);store(&v_control_937,elem);'v_loop_936_next: {{

let _=c.wait(c.method(this,S("requestLong"),&[c.get(v_feature_929.get(),S("index"))?,c.get(c.load("m_logitech_controls",super::m_logitech_controls::init,"LOGITECH_REPROG_CONTROLS")?,S("setReporting"))?,c.call(c.load("m_logitech_controls",super::m_logitech_controls::init,"buildControlDiversionClearWrite")?,U,&[c.get(v_control_937.get(),S("controlId"))?])?])?)?;
}}}}
store(&v_after_932,c.wait(c.method(this,S("readButtons"),&[])?)?);
store(&v_stuck_933,c.method(v_after_932.get(),S("filter"),&[c.func(v_callback_938,false,Some(this),&[])])?);
if c.truth(c.get(v_stuck_933.get(),S("length"))?){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("The mouse kept "),c.method(c.method(v_stuck_933.get(),S("map"),&[c.func(v_callback_940,false,Some(this),&[])])?,S("join"),&[S(", ")])?,S(" diverted.")])])?);
}}
{'v_loop_942: for elem in c.items(v_before_930.get())?{c.step()?;let v_control_943=c.slot(U);c.assign(v_control_943,elem);'v_loop_942_next: {{
let v_now_944=Cell::new(U);
store(&v_now_944,c.method(v_after_932.get(),S("find"),&[c.func(v_callback_945,false,Some(this),&[v_control_943])])?);
if c.truth({let left=v_now_944.get();if c.truth(left){B(!c.eq(c.get(v_now_944.get(),S("mappedTo"))?,c.get(c.val(v_control_943),S("mappedTo"))?))}else{left}}){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("Restoring "),c.get(c.val(v_control_943),S("name"))?,S(" unexpectedly changed what it does.")])])?);
}}
}}}}
return Ok(v_after_932.get());
}
Ok(U)
}
// LogitechHidppClient_setButtonDiversion @ 2698
fn v_LogitechHidppClient_setButtonDiversion_947(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_controlId_948=Cell::new(U);
let v_options_949=Cell::new(U);
store(&v_controlId_948,arg(args,0));
store(&v_options_949,arg(args,1));
{
let v_feature_950=Cell::new(U);
let v_setFlags_951=Cell::new(U);
let v_clearFlags_952=Cell::new(U);
store(&v_feature_950,c.wait(c.method(this,S("getFeature"),&[c.get(c.load("m_drivers_logitech_hidpp",super::m_drivers_logitech_hidpp::init,"FEATURE")?,S("reprogControls"))?])?)?);
if c.truth(B(!c.truth(c.get(v_feature_950.get(),S("index"))?))){return Err(c.new_(c.global("Error"),&[S("This mouse does not expose reprogrammable controls.")])?);}
let _={let obj=this;let key=S("reprogControlsFeatureIndex");c.set(obj,key,c.get(v_feature_950.get(),S("index"))?)?};
store(&v_setFlags_951,D(0.0));
store(&v_clearFlags_952,D(0.0));
if c.truth(c.get(v_options_949.get(),S("diverted"))?){let _={let old=v_setFlags_951.get();let new=D((c.int(old)|c.int(c.get(c.load("m_logitech_controls",super::m_logitech_controls::init,"LOGITECH_MAPPING_FLAG")?,S("diverted"))?))as f64);store(&v_setFlags_951,new);new};}else{let _={let old=v_clearFlags_952.get();let new=D((c.int(old)|c.int(c.get(c.load("m_logitech_controls",super::m_logitech_controls::init,"LOGITECH_MAPPING_FLAG")?,S("diverted"))?))as f64);store(&v_clearFlags_952,new);new};}
if c.truth(B(c.eq(c.get(v_options_949.get(),S("rawXy"))?,B(true)))){let _={let old=v_setFlags_951.get();let new=D((c.int(old)|c.int(c.get(c.load("m_logitech_controls",super::m_logitech_controls::init,"LOGITECH_MAPPING_FLAG")?,S("rawXy"))?))as f64);store(&v_setFlags_951,new);new};}else{if c.truth(B(c.eq(c.get(v_options_949.get(),S("rawXy"))?,B(false)))){let _={let old=v_clearFlags_952.get();let new=D((c.int(old)|c.int(c.get(c.load("m_logitech_controls",super::m_logitech_controls::init,"LOGITECH_MAPPING_FLAG")?,S("rawXy"))?))as f64);store(&v_clearFlags_952,new);new};}}
let _=c.wait(c.method(this,S("requestLong"),&[c.get(v_feature_950.get(),S("index"))?,c.get(c.load("m_logitech_controls",super::m_logitech_controls::init,"LOGITECH_REPROG_CONTROLS")?,S("setReporting"))?,c.call(c.load("m_logitech_controls",super::m_logitech_controls::init,"buildControlReportingWrite")?,U,&[v_controlId_948.get(),c.obj(&[(S("setFlags"),v_setFlags_951.get()),
(S("clearFlags"),v_clearFlags_952.get())])])?])?)?;
return Ok(c.method(this,S("readButtons"),&[])?);
}
Ok(U)
}
// callback @ 2719
fn v_callback_955(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_listener_954=caps[0];


{

let _=c.method(c.get(this,S("divertedButtonsListeners"))?,S("delete"),&[c.val(v_listener_954)])?;
}
Ok(U)
}
// LogitechHidppClient_onDivertedButtons @ 2717
fn v_LogitechHidppClient_onDivertedButtons_953(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_listener_954=c.slot(U);
c.assign(v_listener_954,arg(args,0));
{

let _=c.method(c.get(this,S("divertedButtonsListeners"))?,S("add"),&[c.val(v_listener_954)])?;
return Ok(c.func(v_callback_955,false,Some(this),&[v_listener_954]));
}
Ok(U)
}
// callback @ 2726
fn v_callback_958(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_listener_957=caps[0];


{

let _=c.method(c.get(this,S("divertedRawXyListeners"))?,S("delete"),&[c.val(v_listener_957)])?;
}
Ok(U)
}
// LogitechHidppClient_onDivertedRawXy @ 2724
fn v_LogitechHidppClient_onDivertedRawXy_956(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_listener_957=c.slot(U);
c.assign(v_listener_957,arg(args,0));
{

let _=c.method(c.get(this,S("divertedRawXyListeners"))?,S("add"),&[c.val(v_listener_957)])?;
return Ok(c.func(v_callback_958,false,Some(this),&[v_listener_957]));
}
Ok(U)
}
// LogitechHidppClient_readPersistentButtonCapabilities @ 2734
fn v_LogitechHidppClient_readPersistentButtonCapabilities_959(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_feature_960=Cell::new(U);
let v_reply_961=Cell::new(U);
store(&v_feature_960,c.wait(c.method(this,S("getFeature"),&[c.get(c.load("m_drivers_logitech_hidpp",super::m_drivers_logitech_hidpp::init,"FEATURE")?,S("persistentRemappableAction"))?])?)?);
if c.truth(B(!c.truth(c.get(v_feature_960.get(),S("index"))?))){return Ok(Null);}
store(&v_reply_961,c.wait(c.method(this,S("request"),&[c.get(v_feature_960.get(),S("index"))?,c.get(c.load("m_logitech_persistent_remapping",super::m_logitech_persistent_remapping::init,"LOGITECH_PERSISTENT_REMAP")?,S("capabilities"))?])?)?);
return Ok(c.call(c.load("m_logitech_persistent_remapping",super::m_logitech_persistent_remapping::init,"decodePersistentRemapCapabilities")?,U,&[c.method(v_reply_961.get(),S("slice"),&[D(3.0)])?])?);
}
Ok(U)
}
// LogitechHidppClient_readPersistentButtons @ 2746
fn v_LogitechHidppClient_readPersistentButtons_962(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_host_963=Cell::new(U);
let v_v_964=arg(args,0);store(&v_host_963,if v_v_964.undef(){c.load("m_logitech_persistent_remapping",super::m_logitech_persistent_remapping::init,"LOGITECH_PERSISTENT_CURRENT_HOST")?}else{v_v_964});
{
let v_feature_965=Cell::new(U);
let v_countReply_966=Cell::new(U);
let v_count_967=Cell::new(U);
let v_entries_968=Cell::new(U);
store(&v_feature_965,c.wait(c.method(this,S("getFeature"),&[c.get(c.load("m_drivers_logitech_hidpp",super::m_drivers_logitech_hidpp::init,"FEATURE")?,S("persistentRemappableAction"))?])?)?);
if c.truth(B(!c.truth(c.get(v_feature_965.get(),S("index"))?))){return Ok(c.list(&[]));}
store(&v_countReply_966,c.wait(c.method(this,S("request"),&[c.get(v_feature_965.get(),S("index"))?,c.get(c.load("m_logitech_persistent_remapping",super::m_logitech_persistent_remapping::init,"LOGITECH_PERSISTENT_REMAP")?,S("count"))?])?)?);
store(&v_count_967,{let left=c.call(c.load("m_logitech_persistent_remapping",super::m_logitech_persistent_remapping::init,"decodePersistentRemapCount")?,U,&[c.method(v_countReply_966.get(),S("slice"),&[D(3.0)])?])?;if left.nil(){D(0.0)}else{left}});
store(&v_entries_968,c.list(&[]));
{let v_index_970=Cell::new(U);store(&v_index_970,D(0.0));'v_loop_969: while c.truth(B(c.cmp(v_index_970.get(),v_count_967.get())<0.0)){c.step()?;'v_loop_969_next: {{
let v_cidReply_971=Cell::new(U);
let v_cid_972=Cell::new(U);
let v_actionReply_973=Cell::new(U);
let v_entry_974=Cell::new(U);
store(&v_cidReply_971,c.wait(c.method(this,S("requestLong"),&[c.get(v_feature_965.get(),S("index"))?,c.get(c.load("m_logitech_persistent_remapping",super::m_logitech_persistent_remapping::init,"LOGITECH_PERSISTENT_REMAP")?,S("controlId"))?,c.call(c.load("m_logitech_persistent_remapping",super::m_logitech_persistent_remapping::init,"buildPersistentRemapControlIdRead")?,U,&[v_index_970.get(),v_host_963.get()])?])?)?);
store(&v_cid_972,c.call(c.load("m_logitech_persistent_remapping",super::m_logitech_persistent_remapping::init,"decodePersistentRemapControlId")?,U,&[c.method(v_cidReply_971.get(),S("slice"),&[D(3.0)])?])?);
if c.truth(B(c.eq(v_cid_972.get(),Null))){break 'v_loop_969_next;}
store(&v_actionReply_973,c.wait(c.method(this,S("requestLong"),&[c.get(v_feature_965.get(),S("index"))?,c.get(c.load("m_logitech_persistent_remapping",super::m_logitech_persistent_remapping::init,"LOGITECH_PERSISTENT_REMAP")?,S("getAction"))?,c.call(c.load("m_logitech_persistent_remapping",super::m_logitech_persistent_remapping::init,"buildPersistentRemapActionRead")?,U,&[v_cid_972.get(),v_host_963.get()])?])?)?);
store(&v_entry_974,c.call(c.load("m_logitech_persistent_remapping",super::m_logitech_persistent_remapping::init,"decodePersistentRemapAction")?,U,&[c.method(v_actionReply_973.get(),S("slice"),&[D(3.0)])?,v_cid_972.get()])?);
if c.truth(v_entry_974.get()){let _=c.method(v_entries_968.get(),S("push"),&[v_entry_974.get()])?;}
}}let _={let old=v_index_970.get();let new=c.add(old,D(1.0));store(&v_index_970,new);new};}}
return Ok(v_entries_968.get());
}
Ok(U)
}
// LogitechHidppClient_setPersistentButtonAction @ 2769
fn v_LogitechHidppClient_setPersistentButtonAction_975(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_controlId_976=Cell::new(U);
let v_action_977=Cell::new(U);
let v_host_978=Cell::new(U);
store(&v_controlId_976,arg(args,0));
store(&v_action_977,arg(args,1));
let v_v_979=arg(args,2);store(&v_host_978,if v_v_979.undef(){c.load("m_logitech_persistent_remapping",super::m_logitech_persistent_remapping::init,"LOGITECH_PERSISTENT_CURRENT_HOST")?}else{v_v_979});
{
let v_feature_980=Cell::new(U);
let v_reply_981=Cell::new(U);
let v_confirmed_982=Cell::new(U);
let v_expectedActionId_983=Cell::new(U);
let v_expectedHi_984=Cell::new(U);
let v_expectedLo_985=Cell::new(U);
let v_expectedMods_986=Cell::new(U);
let v_expectedValue_987=Cell::new(U);
store(&v_feature_980,c.wait(c.method(this,S("getFeature"),&[c.get(c.load("m_drivers_logitech_hidpp",super::m_drivers_logitech_hidpp::init,"FEATURE")?,S("persistentRemappableAction"))?])?)?);
if c.truth(B(!c.truth(c.get(v_feature_980.get(),S("index"))?))){{

return Err(c.new_(c.global("Error"),&[S("This mouse does not expose 0x1C00 persistent button remapping.")])?);
}}
let _=c.wait(c.method(this,S("requestLong"),&[c.get(v_feature_980.get(),S("index"))?,c.get(c.load("m_logitech_persistent_remapping",super::m_logitech_persistent_remapping::init,"LOGITECH_PERSISTENT_REMAP")?,S("setAction"))?,c.call(c.load("m_logitech_persistent_remapping",super::m_logitech_persistent_remapping::init,"buildPersistentRemapWrite")?,U,&[v_controlId_976.get(),v_action_977.get(),v_host_978.get()])?])?)?;
store(&v_reply_981,c.wait(c.method(this,S("requestLong"),&[c.get(v_feature_980.get(),S("index"))?,c.get(c.load("m_logitech_persistent_remapping",super::m_logitech_persistent_remapping::init,"LOGITECH_PERSISTENT_REMAP")?,S("getAction"))?,c.call(c.load("m_logitech_persistent_remapping",super::m_logitech_persistent_remapping::init,"buildPersistentRemapActionRead")?,U,&[v_controlId_976.get(),v_host_978.get()])?])?)?);
store(&v_confirmed_982,c.call(c.load("m_logitech_persistent_remapping",super::m_logitech_persistent_remapping::init,"decodePersistentRemapAction")?,U,&[c.method(v_reply_981.get(),S("slice"),&[D(3.0)])?,v_controlId_976.get()])?);
if c.truth(B(!c.truth(v_confirmed_982.get()))){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("The mouse did not confirm the persistent remap for "),c.call(c.load("m_logitech_controls",super::m_logitech_controls::init,"logitechControlName")?,U,&[v_controlId_976.get()])?,S(".")])])?);
}}
let v_v_988=c.call(c.load("m_logitech_persistent_remapping",super::m_logitech_persistent_remapping::init,"encodePersistentRemapActionBytes")?,U,&[v_action_977.get()])?;store(&v_expectedActionId_983,c.get(v_v_988,D(0.0))?);store(&v_expectedHi_984,c.get(v_v_988,D(1.0))?);store(&v_expectedLo_985,c.get(v_v_988,D(2.0))?);store(&v_expectedMods_986,c.get(v_v_988,D(3.0))?);
store(&v_expectedValue_987,D((c.int(D((c.int(v_expectedHi_984.get())<<(c.int(D(8.0))&31))as f64))|c.int(v_expectedLo_985.get()))as f64));
if c.truth({let left={let left=B(!c.eq(c.get(v_confirmed_982.get(),S("actionId"))?,v_expectedActionId_983.get()));if !c.truth(left){B(!c.eq(c.get(v_confirmed_982.get(),S("value"))?,v_expectedValue_987.get()))}else{left}};if !c.truth(left){B(!c.eq(c.get(v_confirmed_982.get(),S("modifiers"))?,v_expectedMods_986.get()))}else{left}}){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("The mouse kept "),c.get(v_confirmed_982.get(),S("label"))?,S(" for "),c.call(c.load("m_logitech_controls",super::m_logitech_controls::init,"logitechControlName")?,U,&[v_controlId_976.get()])?,S(" instead of the requested action.")])])?);
}}
return Ok(v_confirmed_982.get());
}
Ok(U)
}
// LogitechHidppClient_resetPersistentButtonAction @ 2793
fn v_LogitechHidppClient_resetPersistentButtonAction_989(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_controlId_990=Cell::new(U);
let v_host_991=Cell::new(U);
store(&v_controlId_990,arg(args,0));
let v_v_992=arg(args,1);store(&v_host_991,if v_v_992.undef(){c.load("m_logitech_persistent_remapping",super::m_logitech_persistent_remapping::init,"LOGITECH_PERSISTENT_CURRENT_HOST")?}else{v_v_992});
{
let v_feature_993=Cell::new(U);
let v_reply_994=Cell::new(U);
store(&v_feature_993,c.wait(c.method(this,S("getFeature"),&[c.get(c.load("m_drivers_logitech_hidpp",super::m_drivers_logitech_hidpp::init,"FEATURE")?,S("persistentRemappableAction"))?])?)?);
if c.truth(B(!c.truth(c.get(v_feature_993.get(),S("index"))?))){{

return Err(c.new_(c.global("Error"),&[S("This mouse does not expose 0x1C00 persistent button remapping.")])?);
}}
let _=c.wait(c.method(this,S("requestLong"),&[c.get(v_feature_993.get(),S("index"))?,c.get(c.load("m_logitech_persistent_remapping",super::m_logitech_persistent_remapping::init,"LOGITECH_PERSISTENT_REMAP")?,S("resetAction"))?,c.call(c.load("m_logitech_persistent_remapping",super::m_logitech_persistent_remapping::init,"buildPersistentRemapReset")?,U,&[v_controlId_990.get(),v_host_991.get()])?])?)?;
store(&v_reply_994,c.wait(c.method(this,S("requestLong"),&[c.get(v_feature_993.get(),S("index"))?,c.get(c.load("m_logitech_persistent_remapping",super::m_logitech_persistent_remapping::init,"LOGITECH_PERSISTENT_REMAP")?,S("getAction"))?,c.call(c.load("m_logitech_persistent_remapping",super::m_logitech_persistent_remapping::init,"buildPersistentRemapActionRead")?,U,&[v_controlId_990.get(),v_host_991.get()])?])?)?);
return Ok(c.call(c.load("m_logitech_persistent_remapping",super::m_logitech_persistent_remapping::init,"decodePersistentRemapAction")?,U,&[c.method(v_reply_994.get(),S("slice"),&[D(3.0)])?,v_controlId_990.get()])?);
}
Ok(U)
}
// LogitechHidppClient_readForceButtons @ 2806
fn v_LogitechHidppClient_readForceButtons_995(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_feature_996=Cell::new(U);
let v_countReply_997=Cell::new(U);
let v_count_998=Cell::new(U);
let v_buttons_999=Cell::new(U);
store(&v_feature_996,c.wait(c.method(this,S("getFeature"),&[c.get(c.load("m_drivers_logitech_hidpp",super::m_drivers_logitech_hidpp::init,"FEATURE")?,S("forceSensingButton"))?])?)?);
if c.truth(B(!c.truth(c.get(v_feature_996.get(),S("index"))?))){return Ok(c.list(&[]));}
store(&v_countReply_997,c.wait(c.method(this,S("request"),&[c.get(v_feature_996.get(),S("index"))?,c.get(c.load("m_logitech_options",super::m_logitech_options::init,"LOGITECH_FORCE_BUTTON")?,S("count"))?])?)?);
store(&v_count_998,{let left=c.call(c.load("m_logitech_options",super::m_logitech_options::init,"decodeForceButtonCount")?,U,&[c.method(v_countReply_997.get(),S("slice"),&[D(3.0)])?])?;if left.nil(){D(0.0)}else{left}});
store(&v_buttons_999,c.list(&[]));
{let v_index_1001=Cell::new(U);store(&v_index_1001,D(0.0));'v_loop_1000: while c.truth(B(c.cmp(v_index_1001.get(),v_count_998.get())<0.0)){c.step()?;'v_loop_1000_next: {{
let v_infoReply_1002=Cell::new(U);
let v_info_1003=Cell::new(U);
let v_valueReply_1004=Cell::new(U);
let v_currentForce_1005=Cell::new(U);
store(&v_infoReply_1002,c.wait(c.method(this,S("request"),&[c.get(v_feature_996.get(),S("index"))?,c.get(c.load("m_logitech_options",super::m_logitech_options::init,"LOGITECH_FORCE_BUTTON")?,S("info"))?,v_index_1001.get()])?)?);
store(&v_info_1003,c.call(c.load("m_logitech_options",super::m_logitech_options::init,"decodeForceButtonInfo")?,U,&[v_index_1001.get(),c.method(v_infoReply_1002.get(),S("slice"),&[D(3.0)])?])?);
if c.truth(B(!c.truth(v_info_1003.get()))){break 'v_loop_1000_next;}
store(&v_valueReply_1004,c.wait(c.method(this,S("request"),&[c.get(v_feature_996.get(),S("index"))?,c.get(c.load("m_logitech_options",super::m_logitech_options::init,"LOGITECH_FORCE_BUTTON")?,S("get"))?,v_index_1001.get()])?)?);
store(&v_currentForce_1005,c.call(c.load("m_logitech_options",super::m_logitech_options::init,"decodeForceButtonValue")?,U,&[c.method(v_valueReply_1004.get(),S("slice"),&[D(3.0)])?])?);
if c.truth(B(c.eq(v_currentForce_1005.get(),Null))){break 'v_loop_1000_next;}
let _=c.method(v_buttons_999.get(),S("push"),&[{let v_obj_1006=c.obj(&[]);c.copy(v_obj_1006,v_info_1003.get())?;
c.set(v_obj_1006,S("currentForce"),v_currentForce_1005.get())?;v_obj_1006}])?;
}}let _={let old=v_index_1001.get();let new=c.add(old,D(1.0));store(&v_index_1001,new);new};}}
return Ok(v_buttons_999.get());
}
Ok(U)
}
// callback @ 2832
fn v_callback_1015(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_index_1008=caps[0];
let v_candidate_1016=Cell::new(U);
store(&v_candidate_1016,arg(args,0));
Ok(B(c.eq(c.get(v_candidate_1016.get(),S("index"))?,c.val(v_index_1008))))
}
// LogitechHidppClient_setForceButton @ 2827
fn v_LogitechHidppClient_setForceButton_1007(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_index_1008=c.slot(U);
let v_force_1009=Cell::new(U);
c.assign(v_index_1008,arg(args,0));
store(&v_force_1009,arg(args,1));
{
let v_feature_1010=Cell::new(U);
let v_buttons_1011=Cell::new(U);
let v_target_1012=Cell::new(U);
let v_reply_1013=Cell::new(U);
let v_confirmed_1014=Cell::new(U);
store(&v_feature_1010,c.wait(c.method(this,S("getFeature"),&[c.get(c.load("m_drivers_logitech_hidpp",super::m_drivers_logitech_hidpp::init,"FEATURE")?,S("forceSensingButton"))?])?)?);
if c.truth(B(!c.truth(c.get(v_feature_1010.get(),S("index"))?))){return Err(c.new_(c.global("Error"),&[S("This mouse has no 0x19C0 force-sensing button feature.")])?);}
store(&v_buttons_1011,c.wait(c.method(this,S("readForceButtons"),&[])?)?);
store(&v_target_1012,c.method(v_buttons_1011.get(),S("find"),&[c.func(v_callback_1015,false,Some(this),&[v_index_1008])])?);
if c.truth(B(!c.truth(v_target_1012.get()))){return Err(c.new_(c.global("Error"),&[c.concat(&[S("Force-sensing button "),c.val(v_index_1008),S(" does not exist on this mouse.")])])?);}
if c.truth(B(!c.truth(c.get(v_target_1012.get(),S("changeable"))?))){return Err(c.new_(c.global("Error"),&[c.concat(&[S("Force-sensing button "),c.val(v_index_1008),S(" is not adjustable.")])])?);}
if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_force_1009.get()])?));if !c.truth(left){B(c.cmp(v_force_1009.get(),c.get(v_target_1012.get(),S("minForce"))?)<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_force_1009.get(),c.get(v_target_1012.get(),S("maxForce"))?)>0.0)}else{left}}){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("Force threshold must be between "),c.get(v_target_1012.get(),S("minForce"))?,S(" and "),c.get(v_target_1012.get(),S("maxForce"))?,S(".")])])?);
}}
let _=c.wait(c.method(this,S("request"),&{let mut v_v_1017=Vec::new();v_v_1017.push(c.get(v_feature_1010.get(),S("index"))?);v_v_1017.push(c.get(c.load("m_logitech_options",super::m_logitech_options::init,"LOGITECH_FORCE_BUTTON")?,S("set"))?);v_v_1017.extend(c.items(c.call(c.load("m_logitech_options",super::m_logitech_options::init,"buildForceButtonWrite")?,U,&[c.val(v_index_1008),v_force_1009.get()])?)?);v_v_1017})?)?;
store(&v_reply_1013,c.wait(c.method(this,S("request"),&[c.get(v_feature_1010.get(),S("index"))?,c.get(c.load("m_logitech_options",super::m_logitech_options::init,"LOGITECH_FORCE_BUTTON")?,S("get"))?,c.val(v_index_1008)])?)?);
store(&v_confirmed_1014,c.call(c.load("m_logitech_options",super::m_logitech_options::init,"decodeForceButtonValue")?,U,&[c.method(v_reply_1013.get(),S("slice"),&[D(3.0)])?])?);
if c.truth(B(!c.eq(v_confirmed_1014.get(),v_force_1009.get()))){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("The mouse kept force threshold "),{let left=v_confirmed_1014.get();if left.nil(){S("unknown")}else{left}},S(" instead of "),v_force_1009.get(),S(".")])])?);
}}
return Ok(v_confirmed_1014.get());
}
Ok(U)
}
// LogitechHidppClient_readPointerSpeed @ 2849
fn v_LogitechHidppClient_readPointerSpeed_1018(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_feature_1019=Cell::new(U);
let v_reply_1020=Cell::new(U);
store(&v_feature_1019,c.wait(c.method(this,S("getFeature"),&[c.get(c.load("m_drivers_logitech_hidpp",super::m_drivers_logitech_hidpp::init,"FEATURE")?,S("pointerSpeed"))?])?)?);
if c.truth(B(!c.truth(c.get(v_feature_1019.get(),S("index"))?))){return Ok(Null);}
store(&v_reply_1020,c.wait(c.method(this,S("request"),&[c.get(v_feature_1019.get(),S("index"))?,c.get(c.load("m_logitech_options",super::m_logitech_options::init,"LOGITECH_POINTER_SPEED")?,S("get"))?])?)?);
return Ok(c.call(c.load("m_logitech_options",super::m_logitech_options::init,"decodePointerSpeed")?,U,&[c.method(v_reply_1020.get(),S("slice"),&[D(3.0)])?])?);
}
Ok(U)
}
// LogitechHidppClient_setPointerSpeed @ 2857
fn v_LogitechHidppClient_setPointerSpeed_1021(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_speed_1022=Cell::new(U);
store(&v_speed_1022,arg(args,0));
{
let v_feature_1023=Cell::new(U);
let v_reply_1024=Cell::new(U);
let v_confirmed_1025=Cell::new(U);
store(&v_feature_1023,c.wait(c.method(this,S("getFeature"),&[c.get(c.load("m_drivers_logitech_hidpp",super::m_drivers_logitech_hidpp::init,"FEATURE")?,S("pointerSpeed"))?])?)?);
if c.truth(B(!c.truth(c.get(v_feature_1023.get(),S("index"))?))){return Err(c.new_(c.global("Error"),&[S("This mouse has no 0x2205 pointer-speed feature.")])?);}
let _=c.wait(c.method(this,S("request"),&{let mut v_v_1026=Vec::new();v_v_1026.push(c.get(v_feature_1023.get(),S("index"))?);v_v_1026.push(c.get(c.load("m_logitech_options",super::m_logitech_options::init,"LOGITECH_POINTER_SPEED")?,S("set"))?);v_v_1026.extend(c.items(c.call(c.load("m_logitech_options",super::m_logitech_options::init,"buildPointerSpeedWrite")?,U,&[v_speed_1022.get()])?)?);v_v_1026})?)?;
store(&v_reply_1024,c.wait(c.method(this,S("request"),&[c.get(v_feature_1023.get(),S("index"))?,c.get(c.load("m_logitech_options",super::m_logitech_options::init,"LOGITECH_POINTER_SPEED")?,S("get"))?])?)?);
store(&v_confirmed_1025,c.call(c.load("m_logitech_options",super::m_logitech_options::init,"decodePointerSpeed")?,U,&[c.method(v_reply_1024.get(),S("slice"),&[D(3.0)])?])?);
if c.truth(B(!c.eq(v_confirmed_1025.get(),v_speed_1022.get()))){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("The mouse kept pointer speed "),{let left=v_confirmed_1025.get();if left.nil(){S("unknown")}else{left}},S(" instead of "),v_speed_1022.get(),S(".")])])?);
}}
return Ok(v_confirmed_1025.get());
}
Ok(U)
}
// LogitechHidppClient_readAngleSnapping @ 2870
fn v_LogitechHidppClient_readAngleSnapping_1027(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_feature_1028=Cell::new(U);
let v_reply_1029=Cell::new(U);
store(&v_feature_1028,c.wait(c.method(this,S("getFeature"),&[c.get(c.load("m_drivers_logitech_hidpp",super::m_drivers_logitech_hidpp::init,"FEATURE")?,S("angleSnapping"))?])?)?);
if c.truth(B(!c.truth(c.get(v_feature_1028.get(),S("index"))?))){return Ok(Null);}
store(&v_reply_1029,c.wait(c.method(this,S("request"),&[c.get(v_feature_1028.get(),S("index"))?,c.get(c.load("m_logitech_options",super::m_logitech_options::init,"LOGITECH_ANGLE_SNAPPING")?,S("get"))?])?)?);
return Ok(c.call(c.load("m_logitech_options",super::m_logitech_options::init,"decodeAngleSnapping")?,U,&[c.method(v_reply_1029.get(),S("slice"),&[D(3.0)])?])?);
}
Ok(U)
}
// LogitechHidppClient_setAngleSnapping @ 2878
fn v_LogitechHidppClient_setAngleSnapping_1030(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_enabled_1031=Cell::new(U);
store(&v_enabled_1031,arg(args,0));
{
let v_feature_1032=Cell::new(U);
let v_reply_1033=Cell::new(U);
let v_confirmed_1034=Cell::new(U);
store(&v_feature_1032,c.wait(c.method(this,S("getFeature"),&[c.get(c.load("m_drivers_logitech_hidpp",super::m_drivers_logitech_hidpp::init,"FEATURE")?,S("angleSnapping"))?])?)?);
if c.truth(B(!c.truth(c.get(v_feature_1032.get(),S("index"))?))){return Err(c.new_(c.global("Error"),&[S("This mouse has no 0x2230 angle-snapping feature.")])?);}
let _=c.wait(c.method(this,S("request"),&{let mut v_v_1035=Vec::new();v_v_1035.push(c.get(v_feature_1032.get(),S("index"))?);v_v_1035.push(c.get(c.load("m_logitech_options",super::m_logitech_options::init,"LOGITECH_ANGLE_SNAPPING")?,S("set"))?);v_v_1035.extend(c.items(c.call(c.load("m_logitech_options",super::m_logitech_options::init,"buildAngleSnappingWrite")?,U,&[v_enabled_1031.get()])?)?);v_v_1035})?)?;
store(&v_reply_1033,c.wait(c.method(this,S("request"),&[c.get(v_feature_1032.get(),S("index"))?,c.get(c.load("m_logitech_options",super::m_logitech_options::init,"LOGITECH_ANGLE_SNAPPING")?,S("get"))?])?)?);
store(&v_confirmed_1034,c.call(c.load("m_logitech_options",super::m_logitech_options::init,"decodeAngleSnapping")?,U,&[c.method(v_reply_1033.get(),S("slice"),&[D(3.0)])?])?);
if c.truth(B(!c.eq(v_confirmed_1034.get(),v_enabled_1031.get()))){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("The mouse kept angle snapping "),{if c.truth(v_confirmed_1034.get()){S("on")}else{S("off")}},S(".")])])?);
}}
return Ok(v_confirmed_1034.get());
}
Ok(U)
}
// LogitechHidppClient_setHapticIntensity @ 2891
fn v_LogitechHidppClient_setHapticIntensity_1036(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_intensity_1037=Cell::new(U);
store(&v_intensity_1037,arg(args,0));
{
let v_confirmed_1038=Cell::new(U);
if c.truth(B(!c.truth(c.call(c.load("m_logitech_haptics",super::m_logitech_haptics::init,"isLogitechHapticIntensity")?,U,&[v_intensity_1037.get()])?))){{

return Err(c.new_(c.global("Error"),&[S("Haptic strength must be a whole number between 0 and 100.")])?);
}}
store(&v_confirmed_1038,c.wait(c.method(this,S("writeHapticConfig"),&[c.obj(&[(S("intensity"),v_intensity_1037.get())])])?)?);
if c.truth(B(!c.eq(c.get(v_confirmed_1038.get(),S("intensity"))?,v_intensity_1037.get()))){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("The mouse kept a haptic strength of "),c.get(v_confirmed_1038.get(),S("intensity"))?,S(".")])])?);
}}
return Ok(c.get(v_confirmed_1038.get(),S("intensity"))?);
}
Ok(U)
}
// LogitechHidppClient_setHapticEnabled @ 2901
fn v_LogitechHidppClient_setHapticEnabled_1039(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_enabled_1040=Cell::new(U);
store(&v_enabled_1040,arg(args,0));
{
let v_confirmed_1041=Cell::new(U);
store(&v_confirmed_1041,c.wait(c.method(this,S("writeHapticConfig"),&[c.obj(&[(S("flag"),c.obj(&[(S("name"),S("enabled")),
(S("on"),v_enabled_1040.get())]))])])?)?);
if c.truth(B(!c.eq(c.get(v_confirmed_1041.get(),S("enabled"))?,v_enabled_1040.get()))){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("The mouse kept haptics "),{if c.truth(c.get(v_confirmed_1041.get(),S("enabled"))?){S("on")}else{S("off")}},S(".")])])?);
}}
return Ok(c.get(v_confirmed_1041.get(),S("enabled"))?);
}
Ok(U)
}
// LogitechHidppClient_setHapticBatterySaving @ 2908
fn v_LogitechHidppClient_setHapticBatterySaving_1042(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_enabled_1043=Cell::new(U);
store(&v_enabled_1043,arg(args,0));
{
let v_confirmed_1044=Cell::new(U);
store(&v_confirmed_1044,c.wait(c.method(this,S("writeHapticConfig"),&[c.obj(&[(S("flag"),c.obj(&[(S("name"),S("batterySaving")),
(S("on"),v_enabled_1043.get())]))])])?)?);
if c.truth(B(!c.eq(c.get(v_confirmed_1044.get(),S("batterySaving"))?,v_enabled_1043.get()))){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("The mouse kept haptic battery saving "),{if c.truth(c.get(v_confirmed_1044.get(),S("batterySaving"))?){S("on")}else{S("off")}},S(".")])])?);
}}
return Ok(c.get(v_confirmed_1044.get(),S("batterySaving"))?);
}
Ok(U)
}
// LogitechHidppClient_playHapticEffect @ 2920
fn v_LogitechHidppClient_playHapticEffect_1045(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_effect_1046=Cell::new(U);
let v_v_1047=arg(args,0);store(&v_effect_1046,if v_v_1047.undef(){c.get(c.load("m_logitech_haptics",super::m_logitech_haptics::init,"LOGITECH_HAPTIC_EFFECTS")?,S("strengthSample"))?}else{v_v_1047});
{
let v_feature_1048=Cell::new(U);
if c.truth(B(!c.truth(c.call(c.load("m_logitech_haptics",super::m_logitech_haptics::init,"isLogitechHapticEffect")?,U,&[v_effect_1046.get()])?))){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("This mouse has no haptic effect 0x"),c.method(v_effect_1046.get(),S("toString"),&[D(16.0)])?,S(".")])])?);
}}
store(&v_feature_1048,c.wait(c.method(this,S("getFeature"),&[c.get(c.load("m_drivers_logitech_hidpp",super::m_drivers_logitech_hidpp::init,"FEATURE")?,S("haptic"))?])?)?);
if c.truth(B(!c.truth(c.get(v_feature_1048.get(),S("index"))?))){return Err(c.new_(c.global("Error"),&[S("This mouse has no haptic feature.")])?);}
let _=c.wait(c.method(this,S("request"),&[c.get(v_feature_1048.get(),S("index"))?,c.get(c.load("m_logitech_haptics",super::m_logitech_haptics::init,"LOGITECH_HAPTIC")?,S("play"))?,v_effect_1046.get()])?)?;
}
Ok(U)
}
// LogitechHidppClient_setGamingSurfaceMode @ 2929
fn v_LogitechHidppClient_setGamingSurfaceMode_1049(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_mode_1050=Cell::new(U);
store(&v_mode_1050,arg(args,0));
{

let _=c.wait(c.method(this,S("setModeStatus"),&[c.obj(&[(S("gamingSurface"),v_mode_1050.get())])])?)?;
return Ok(v_mode_1050.get());
}
Ok(U)
}
// LogitechHidppClient_setLightforceSwitchMode @ 2933
fn v_LogitechHidppClient_setLightforceSwitchMode_1051(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_mode_1052=Cell::new(U);
store(&v_mode_1052,arg(args,0));
{

let _=c.wait(c.method(this,S("setModeStatus"),&[c.obj(&[(S("lightforce"),v_mode_1052.get())])])?)?;
return Ok(v_mode_1052.get());
}
Ok(U)
}
// callback @ 2968
fn v_callback_1063(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_current_1058=caps[0];
let v_update_1064=Cell::new(U);
store(&v_update_1064,arg(args,0));
Ok(B(!c.eq(c.call(c.load("m_drivers_logitech_mode_status",super::m_drivers_logitech_mode_status::init,"decodeModeStatus")?,U,&[c.val(v_current_1058),c.get(v_update_1064.get(),S("field"))?])?,c.get(v_update_1064.get(),S("mode"))?)))
}
// LogitechHidppClient_setModeStatus @ 2943
fn v_LogitechHidppClient_setModeStatus_1053(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_values_1054=Cell::new(U);
store(&v_values_1054,arg(args,0));
{
let v_requested_1055=Cell::new(U);
let v_label_1056=Cell::new(U);
let v_feature_1057=Cell::new(U);
let v_current_1058=c.slot(U);
let v_changes_1059=Cell::new(U);
let v_readBack_1060=Cell::new(U);
store(&v_requested_1055,c.list(&[]));
if c.truth(c.get(v_values_1054.get(),S("gamingSurface"))?){{

let _=c.method(v_requested_1055.get(),S("push"),&[c.obj(&[(S("field"),c.get(c.load("m_drivers_logitech_mode_status",super::m_drivers_logitech_mode_status::init,"MODE_STATUS")?,S("gamingSurface"))?),
(S("mode"),c.get(v_values_1054.get(),S("gamingSurface"))?),
(S("label"),S("gaming surface mode"))])])?;
}}
if c.truth(c.get(v_values_1054.get(),S("lightforce"))?){{
let v_hits_1061=Cell::new(U);
store(&v_hits_1061,c.wait(c.method(this,S("getFeature"),&[c.get(c.load("m_drivers_logitech_hidpp",super::m_drivers_logitech_hidpp::init,"FEATURE")?,S("analogButtons"))?])?)?);
if c.truth(B(!c.truth(c.call(c.load("m_drivers_logitech_mode_status",super::m_drivers_logitech_mode_status::init,"hasLightforceSwitches")?,U,&[c.call(c.global("Boolean"),U,&[c.get(v_hits_1061.get(),S("index"))?])?])?))){{

return Err(c.new_(c.global("Error"),&[S("This mouse has no LightForce switches (its buttons are HITS), so there is no switch mode to change.")])?);
}}
let _=c.method(v_requested_1055.get(),S("push"),&[c.obj(&[(S("field"),c.get(c.load("m_drivers_logitech_mode_status",super::m_drivers_logitech_mode_status::init,"MODE_STATUS")?,S("lightforce"))?),
(S("mode"),c.get(v_values_1054.get(),S("lightforce"))?),
(S("label"),S("LightForce switch mode"))])])?;
}}
if c.truth(B(c.eq(c.get(v_requested_1055.get(),S("length"))?,D(0.0)))){return Ok(U);}
store(&v_label_1056,{let left='v_opt_1062: {c.get({let optional=c.get(v_requested_1055.get(),D(0.0))?;if optional.nil(){break 'v_opt_1062 U;}optional},S("label"))?};if left.nil(){S("mode status")}else{left}});
store(&v_feature_1057,c.wait(c.method(this,S("getFeature"),&[c.get(c.load("m_drivers_logitech_hidpp",super::m_drivers_logitech_hidpp::init,"FEATURE")?,S("modeStatus"))?])?)?);
if c.truth(B(!c.truth(c.get(v_feature_1057.get(),S("index"))?))){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("This mouse does not expose "),v_label_1056.get(),S(" controls.")])])?);
}}
c.assign(v_current_1058,c.wait(c.method(this,S("readModeStatus"),&[c.get(v_feature_1057.get(),S("index"))?])?)?);
if c.truth(B(c.eq(c.val(v_current_1058),Null))){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("The mouse did not report its current "),v_label_1056.get(),S(".")])])?);
}}
store(&v_changes_1059,c.method(v_requested_1055.get(),S("filter"),&[c.func(v_callback_1063,false,Some(this),&[v_current_1058])])?);
if c.truth(B(c.eq(c.get(v_changes_1059.get(),S("length"))?,D(0.0)))){return Ok(U);}
let _=c.wait(c.method(this,S("requestLong"),&[c.get(v_feature_1057.get(),S("index"))?,c.get(c.load("m_drivers_logitech_mode_status",super::m_drivers_logitech_mode_status::init,"MODE_STATUS")?,S("set"))?,c.call(c.load("m_drivers_logitech_mode_status",super::m_drivers_logitech_mode_status::init,"buildModeStatusWriteMany")?,U,&[c.val(v_current_1058),v_changes_1059.get()])?])?)?;
store(&v_readBack_1060,c.wait(c.method(this,S("readModeStatus"),&[c.get(v_feature_1057.get(),S("index"))?])?)?);
{'v_loop_1065: for elem in c.items(v_changes_1059.get())?{c.step()?;let v_update_1066=Cell::new(U);store(&v_update_1066,elem);'v_loop_1065_next: {{
let v_confirmed_1067=Cell::new(U);
store(&v_confirmed_1067,{if c.truth(B(c.eq(v_readBack_1060.get(),Null))){Null}else{c.call(c.load("m_drivers_logitech_mode_status",super::m_drivers_logitech_mode_status::init,"decodeModeStatus")?,U,&[v_readBack_1060.get(),c.get(v_update_1066.get(),S("field"))?])?}});
if c.truth(B(!c.eq(v_confirmed_1067.get(),c.get(v_update_1066.get(),S("mode"))?))){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("The mouse kept "),{let left=v_confirmed_1067.get();if left.nil(){S("an unknown")}else{left}},S(" "),c.get(v_update_1066.get(),S("label"))?,S(" instead of "),c.get(v_update_1066.get(),S("mode"))?,S(".")])])?);
}}
}}}}
}
Ok(U)
}
// callback @ 2982
fn v_callback_1071(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(Null)
}
// LogitechHidppClient_readModeStatus @ 2981
fn v_LogitechHidppClient_readModeStatus_1068(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_featureIndex_1069=Cell::new(U);
store(&v_featureIndex_1069,arg(args,0));
{
let v_reply_1070=Cell::new(U);
store(&v_reply_1070,c.wait(c.method(c.method(this,S("request"),&[v_featureIndex_1069.get(),c.get(c.load("m_drivers_logitech_mode_status",super::m_drivers_logitech_mode_status::init,"MODE_STATUS")?,S("get"))?])?,S("catch"),&[c.func(v_callback_1071,false,Some(this),&[])])?)?);
return Ok({if c.truth(v_reply_1070.get()){{let left=c.get(v_reply_1070.get(),D(4.0))?;if left.nil(){D(0.0)}else{left}}}else{Null}});
}
Ok(U)
}
// LogitechHidppClient_open @ 2985
fn v_LogitechHidppClient_open_1072(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_devices_1073=Cell::new(U);
if c.truth(B(!c.truth(c.get(this,S("receiver"))?))){let _=c.wait(c.method(this,S("bindBoltIoDevice"),&[])?)?;}
store(&v_devices_1073,{if c.truth(c.get(this,S("receiver"))?){c.list(&[c.get(this,S("receiver"))?])}else{c.new_(c.global("Set"),&[c.list(&[c.get(this,S("device"))?,c.get(this,S("reportDevice"))?])])?}});
{'v_loop_1074: for elem in c.items(v_devices_1073.get())?{c.step()?;let v_device_1075=Cell::new(U);store(&v_device_1075,elem);'v_loop_1074_next: {{

if c.truth(B(!c.truth(c.get(v_device_1075.get(),S("opened"))?))){{

let _=c.wait(c.method(v_device_1075.get(),S("open"),&[])?)?;
}}
if c.truth(B(!c.truth(c.method(c.get(this,S("listeningDevices"))?,S("has"),&[v_device_1075.get()])?))){{

let _=c.method(v_device_1075.get(),S("addEventListener"),&[S("inputreport"),c.get(this,S("onInputReport"))?])?;
let _=c.method(c.get(this,S("listeningDevices"))?,S("add"),&[v_device_1075.get()])?;
}}
}}}}
}
Ok(U)
}
// LogitechHidppClient_bindBoltIoDevice @ 2999
fn v_LogitechHidppClient_bindBoltIoDevice_1076(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_peers_1077=Cell::new(U);
store(&v_peers_1077,{if c.truth({let left=B(!c.eq(S(c.typeof_(c.global("navigator"))),S("undefined")));if c.truth(left){c.get(c.global("navigator"),S("hid"))?}else{left}}){c.wait(c.method(c.get(c.global("navigator"),S("hid"))?,S("getDevices"),&[])?)?}else{c.list(&[])}});
let _={let obj=this;let key=S("ioDevice");c.set(obj,key,c.call(c.load("m_drivers_logitech_bolt",super::m_drivers_logitech_bolt::init,"resolveBoltReportDevice")?,U,&[c.get(this,S("device"))?,v_peers_1077.get()])?)?};
}
Ok(U)
}
// LogitechHidppClient_resolveDpiFeature @ 3006
fn v_LogitechHidppClient_resolveDpiFeature_1078(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_extended_1079=Cell::new(U);
let v_legacy_1080=Cell::new(U);
if c.truth(c.get(this,S("dpiFeatureResolved"))?){return Ok(c.get(this,S("dpiFeatureResolved"))?);}
store(&v_extended_1079,c.wait(c.method(this,S("getFeature"),&[c.get(c.load("m_drivers_logitech_hidpp",super::m_drivers_logitech_hidpp::init,"FEATURE")?,S("extendedDpi"))?])?)?);
if c.truth(c.get(v_extended_1079.get(),S("index"))?){{

return Ok({let obj=this;let key=S("dpiFeatureResolved");c.set(obj,key,c.obj(&[(S("index"),c.get(v_extended_1079.get(),S("index"))?),
(S("legacy"),B(false))]))?});
}}
store(&v_legacy_1080,c.wait(c.method(this,S("getFeature"),&[c.get(c.load("m_drivers_logitech_hidpp",super::m_drivers_logitech_hidpp::init,"FEATURE")?,S("adjustableDpi"))?])?)?);
return Ok({let obj=this;let key=S("dpiFeatureResolved");c.set(obj,key,c.obj(&[(S("index"),c.get(v_legacy_1080.get(),S("index"))?),
(S("legacy"),B(true))]))?});
}
Ok(U)
}
// LogitechHidppClient_resolveReportRateFeature @ 3017
fn v_LogitechHidppClient_resolveReportRateFeature_1081(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_extended_1082=Cell::new(U);
let v_legacy_1083=Cell::new(U);
if c.truth(c.get(this,S("rateFeatureResolved"))?){return Ok(c.get(this,S("rateFeatureResolved"))?);}
store(&v_extended_1082,c.wait(c.method(this,S("getFeature"),&[c.get(c.load("m_drivers_logitech_hidpp",super::m_drivers_logitech_hidpp::init,"FEATURE")?,S("extendedReportRate"))?])?)?);
if c.truth(c.get(v_extended_1082.get(),S("index"))?){{

return Ok({let obj=this;let key=S("rateFeatureResolved");c.set(obj,key,c.obj(&[(S("index"),c.get(v_extended_1082.get(),S("index"))?),
(S("legacy"),B(false))]))?});
}}
store(&v_legacy_1083,c.wait(c.method(this,S("getFeature"),&[c.get(c.load("m_drivers_logitech_hidpp",super::m_drivers_logitech_hidpp::init,"FEATURE")?,S("reportRate"))?])?)?);
return Ok({let obj=this;let key=S("rateFeatureResolved");c.set(obj,key,c.obj(&[(S("index"),c.get(v_legacy_1083.get(),S("index"))?),
(S("legacy"),B(true))]))?});
}
Ok(U)
}
// LogitechHidppClient_readLegacyDpi @ 3029
fn v_LogitechHidppClient_readLegacyDpi_1084(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_featureIndex_1085=Cell::new(U);
store(&v_featureIndex_1085,arg(args,0));
{
let v_reply_1086=Cell::new(U);
let v_dpi_1087=Cell::new(U);
if c.truth(B(!c.truth(v_featureIndex_1085.get()))){{

return Err(c.new_(c.global("Error"),&[S("This Logitech mouse does not expose DPI controls.")])?);
}}
store(&v_reply_1086,c.wait(c.method(this,S("request"),&[v_featureIndex_1085.get(),D(32.0),D(0.0)])?)?);
store(&v_dpi_1087,D((c.int(D((c.int({let left=c.get(v_reply_1086.get(),D(4.0))?;if left.nil(){D(0.0)}else{left}})<<(c.int(D(8.0))&31))as f64))|c.int({let left=c.get(v_reply_1086.get(),D(5.0))?;if left.nil(){D(0.0)}else{left}}))as f64));
return Ok(c.obj(&[(S("dpi"),v_dpi_1087.get()),
(S("dpiY"),v_dpi_1087.get()),
(S("lod"),Null)]));
}
Ok(U)
}
// LogitechHidppClient_readLegacyDpiList @ 3038
fn v_LogitechHidppClient_readLegacyDpiList_1088(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_featureIndex_1089=Cell::new(U);
store(&v_featureIndex_1089,arg(args,0));
{
let v_reply_1090=Cell::new(U);
let v_bytes_1091=Cell::new(U);
let v_options_1092=Cell::new(U);
if c.truth(B(!c.truth(v_featureIndex_1089.get()))){return Ok(c.list(&[]));}
store(&v_reply_1090,c.wait(c.method(this,S("request"),&[v_featureIndex_1089.get(),D(16.0),D(0.0)])?)?);
store(&v_bytes_1091,c.list(&{let mut v_v_1093=Vec::new();v_v_1093.extend(c.items(c.method(v_reply_1090.get(),S("slice"),&[D(4.0)])?)?);v_v_1093}));
store(&v_options_1092,c.list(&[]));
{let v_index_1095=Cell::new(U);store(&v_index_1095,D(0.0));'v_loop_1094: while c.truth(B(c.cmp(c.add(v_index_1095.get(),D(1.0)),c.get(v_bytes_1091.get(),S("length"))?)<0.0)){c.step()?;'v_loop_1094_next: {{
let v_value_1096=Cell::new(U);
store(&v_value_1096,D((c.int(D((c.int(c.get(v_bytes_1091.get(),v_index_1095.get())?)<<(c.int(D(8.0))&31))as f64))|c.int(c.get(v_bytes_1091.get(),c.add(v_index_1095.get(),D(1.0)))?))as f64));
if c.truth(B(c.eq(v_value_1096.get(),D(0.0)))){break 'v_loop_1094;}
if c.truth(B(c.eq(D((c.int(v_value_1096.get())>>(c.int(D(13.0))&31))as f64),D(7.0)))){{
let v_step_1097=Cell::new(U);
let v_last_1098=Cell::new(U);
let v_first_1099=Cell::new(U);
store(&v_step_1097,D((c.int(v_value_1096.get())&c.int(D(8191.0)))as f64));
store(&v_last_1098,D((c.int(D((c.int({let left=c.get(v_bytes_1091.get(),c.add(v_index_1095.get(),D(2.0)))?;if left.nil(){D(0.0)}else{left}})<<(c.int(D(8.0))&31))as f64))|c.int({let left=c.get(v_bytes_1091.get(),c.add(v_index_1095.get(),D(3.0)))?;if left.nil(){D(0.0)}else{left}}))as f64));
store(&v_first_1099,c.method(v_options_1092.get(),S("at"),&[D(-c.num(D(1.0)))])?);
if c.truth({let left={let left=B(!c.truth(v_first_1099.get()));if !c.truth(left){B(!c.truth(v_last_1098.get()))}else{left}};if !c.truth(left){B(c.cmp(v_last_1098.get(),v_first_1099.get())<=0.0)}else{left}}){break 'v_loop_1094;}
{let v_dpi_1101=Cell::new(U);store(&v_dpi_1101,c.add(v_first_1099.get(),v_step_1097.get()));'v_loop_1100: while c.truth(B(c.cmp(v_dpi_1101.get(),v_last_1098.get())<=0.0)){c.step()?;'v_loop_1100_next: {let _=c.method(v_options_1092.get(),S("push"),&[v_dpi_1101.get()])?;}let _={let old=v_dpi_1101.get();let new=c.add(old,v_step_1097.get());store(&v_dpi_1101,new);new};}}
let _={let old=v_index_1095.get();let new=c.add(old,D(4.0));store(&v_index_1095,new);new};
}}else{{

let _=c.method(v_options_1092.get(),S("push"),&[v_value_1096.get()])?;
let _={let old=v_index_1095.get();let new=c.add(old,D(2.0));store(&v_index_1095,new);new};
}}
}}}}
return Ok(v_options_1092.get());
}
Ok(U)
}
// LogitechHidppClient_setLegacyDpi @ 3068
fn v_LogitechHidppClient_setLegacyDpi_1102(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_featureIndex_1103=Cell::new(U);
let v_dpi_1104=Cell::new(U);
store(&v_featureIndex_1103,arg(args,0));
store(&v_dpi_1104,arg(args,1));
{
let v_confirmed_1105=Cell::new(U);
let _=c.wait(c.method(this,S("ensureHostControl"),&[])?)?;
if c.truth(c.get(this,S("isDirectConnect"))?){{

let _=c.wait(c.method(this,S("request"),&[v_featureIndex_1103.get(),D(48.0),D(0.0),D((c.int(v_dpi_1104.get())>>(c.int(D(8.0))&31))as f64),D((c.int(v_dpi_1104.get())&c.int(D(255.0)))as f64)])?)?;
}}else{{

let _=c.wait(c.method(this,S("requestLong"),&[v_featureIndex_1103.get(),D(48.0),c.list(&[D(0.0),D((c.int(v_dpi_1104.get())>>(c.int(D(8.0))&31))as f64),D((c.int(v_dpi_1104.get())&c.int(D(255.0)))as f64)])])?)?;
}}
store(&v_confirmed_1105,c.wait(c.method(this,S("readLegacyDpi"),&[v_featureIndex_1103.get()])?)?);
if c.truth(B(!c.eq(c.get(v_confirmed_1105.get(),S("dpi"))?,v_dpi_1104.get()))){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("The mouse kept "),c.get(v_confirmed_1105.get(),S("dpi"))?,S(" DPI instead of "),v_dpi_1104.get(),S(" DPI.")])])?);
}}
return Ok(c.get(v_confirmed_1105.get(),S("dpi"))?);
}
Ok(U)
}
// LogitechHidppClient_readLegacyReportRates @ 3086
fn v_LogitechHidppClient_readLegacyReportRates_1106(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_featureIndex_1107=Cell::new(U);
store(&v_featureIndex_1107,arg(args,0));
{
let v_reply_1108=Cell::new(U);
if c.truth(B(!c.truth(v_featureIndex_1107.get()))){return Ok(c.list(&[]));}
store(&v_reply_1108,c.wait(c.method(this,S("request"),&[v_featureIndex_1107.get(),D(0.0)])?)?);
return Ok(c.call(c.load("m_logitech_index",super::m_logitech_index::init,"decodeReportRateBitmap")?,U,&[{let left=c.get(v_reply_1108.get(),D(3.0))?;if left.nil(){D(0.0)}else{left}}])?);
}
Ok(U)
}
// LogitechHidppClient_getSupportedPollingRateOptions @ 3093
fn v_LogitechHidppClient_getSupportedPollingRateOptions_1109(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_feature_1110=Cell::new(U);
let v_rates_1111=Cell::new(U);
if c.truth(B(!c.eq(c.get(this,S("supportedPollingRatesCache"))?,Null))){return Ok(c.get(this,S("supportedPollingRatesCache"))?);}
store(&v_feature_1110,c.wait(c.method(this,S("resolveReportRateFeature"),&[])?)?);
store(&v_rates_1111,{if c.truth(c.get(v_feature_1110.get(),S("legacy"))?){c.wait(c.method(this,S("readLegacyReportRates"),&[c.get(v_feature_1110.get(),S("index"))?])?)?}else{c.wait(c.method(this,S("readSupportedPollingRates"),&[c.get(v_feature_1110.get(),S("index"))?])?)?}});
let _={let obj=this;let key=S("supportedPollingRatesCache");c.set(obj,key,v_rates_1111.get())?};
return Ok(v_rates_1111.get());
}
Ok(U)
}
// LogitechHidppClient_readLegacyReportRate @ 3103
fn v_LogitechHidppClient_readLegacyReportRate_1112(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_featureIndex_1113=Cell::new(U);
store(&v_featureIndex_1113,arg(args,0));
{
let v_reply_1114=Cell::new(U);
let v_rateMs_1115=Cell::new(U);
if c.truth(B(!c.truth(v_featureIndex_1113.get()))){{

return Err(c.new_(c.global("Error"),&[S("This Logitech mouse does not expose report-rate controls.")])?);
}}
store(&v_reply_1114,c.wait(c.method(this,S("request"),&[v_featureIndex_1113.get(),D(16.0)])?)?);
store(&v_rateMs_1115,{let left=c.get(v_reply_1114.get(),D(3.0))?;if left.nil(){D(0.0)}else{left}});
if c.truth(B(!c.truth(v_rateMs_1115.get()))){{

return Err(c.new_(c.global("Error"),&[S("The mouse returned an unknown report-rate value.")])?);
}}
return Ok(c.method(c.global("Math"),S("round"),&[D(c.num(D(1000.0))/c.num(v_rateMs_1115.get()))])?);
}
Ok(U)
}
// LogitechHidppClient_setLegacyReportRate @ 3115
fn v_LogitechHidppClient_setLegacyReportRate_1116(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_featureIndex_1117=Cell::new(U);
let v_pollingRateHz_1118=Cell::new(U);
store(&v_featureIndex_1117,arg(args,0));
store(&v_pollingRateHz_1118,arg(args,1));
{
let v_rateMs_1119=Cell::new(U);
let v_confirmed_1120=Cell::new(U);
if c.truth(B(!c.truth(v_featureIndex_1117.get()))){{

return Err(c.new_(c.global("Error"),&[S("This mouse does not expose report-rate controls.")])?);
}}
store(&v_rateMs_1119,c.method(c.global("Math"),S("round"),&[D(c.num(D(1000.0))/c.num(v_pollingRateHz_1118.get()))])?);
if c.truth({let left=B(c.cmp(v_rateMs_1119.get(),D(1.0))<0.0);if !c.truth(left){B(c.cmp(v_rateMs_1119.get(),D(8.0))>0.0)}else{left}}){{

return Err(c.new_(c.global("Error"),&[S("Unsupported polling rate.")])?);
}}
let _=c.wait(c.method(this,S("ensureHostControl"),&[])?)?;
{let result=match (||->Result<Flow,V>{{

let _=c.wait(c.method(this,S("request"),&[v_featureIndex_1117.get(),D(32.0),v_rateMs_1119.get()])?)?;
}Ok(Flow::Next)})(){Err(caught)=>(||->Result<Flow,V>{let v_error_1121=Cell::new(U);store(&v_error_1121,caught);{

return Err({if c.truth(B(c.is_a(v_error_1121.get(),c.load("m_drivers_logitech_hidpp",super::m_drivers_logitech_hidpp::init,"HidppTimeoutError")?))){v_error_1121.get()}else{c.new_(c.load("m_drivers_logitech_hidpp",super::m_drivers_logitech_hidpp::init,"LiveRateWriteRejectedError")?,&[v_error_1121.get()])?}});
}Ok(Flow::Next)})(),other=>other};match result? {Flow::Next=>{},Flow::Return(v)=>{return Ok(v);},Flow::Break=>{unreachable!();},Flow::Continue=>{unreachable!();}}}
store(&v_confirmed_1120,c.wait(c.method(this,S("readLegacyReportRate"),&[v_featureIndex_1117.get()])?)?);
if c.truth(B(!c.eq(v_confirmed_1120.get(),v_pollingRateHz_1118.get()))){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("The mouse kept "),v_confirmed_1120.get(),S(" Hz instead of "),v_pollingRateHz_1118.get(),S(" Hz.")])])?);
}}
return Ok(v_confirmed_1120.get());
}
Ok(U)
}
// LogitechHidppClient_getFeature @ 3153
fn v_LogitechHidppClient_getFeature_1122(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_featureId_1123=Cell::new(U);
store(&v_featureId_1123,arg(args,0));
{
let v_reply_1124=Cell::new(U);
let v_feature_1125=Cell::new(U);
store(&v_reply_1124,c.wait(c.method(this,S("request"),&[D(0.0),D(0.0),D((c.int(v_featureId_1123.get())>>(c.int(D(8.0))&31))as f64),D((c.int(v_featureId_1123.get())&c.int(D(255.0)))as f64)])?)?);
store(&v_feature_1125,c.obj(&[(S("index"),{let left=c.get(v_reply_1124.get(),D(3.0))?;if left.nil(){D(0.0)}else{left}}),
(S("version"),{let left=c.get(v_reply_1124.get(),D(6.0))?;if left.nil(){D(0.0)}else{left}})]));
if c.truth(B(c.eq(v_featureId_1123.get(),c.get(c.load("m_drivers_logitech_hidpp",super::m_drivers_logitech_hidpp::init,"FEATURE")?,S("extendedReportRate"))?))){let _={let obj=this;let key=S("reportRateFeatureIndex");c.set(obj,key,c.get(v_feature_1125.get(),S("index"))?)?};}
if c.truth({let left=B(c.eq(v_featureId_1123.get(),c.get(c.load("m_drivers_logitech_hidpp",super::m_drivers_logitech_hidpp::init,"FEATURE")?,S("analogButtons"))?));if c.truth(left){c.get(v_feature_1125.get(),S("index"))?}else{left}}){let _={let obj=this;let key=S("analogButtonsFeatureIndex");c.set(obj,key,c.get(v_feature_1125.get(),S("index"))?)?};}
if c.truth({let left=B(c.eq(v_featureId_1123.get(),c.get(c.load("m_drivers_logitech_hidpp",super::m_drivers_logitech_hidpp::init,"FEATURE")?,S("onboardProfiles"))?));if c.truth(left){c.get(v_feature_1125.get(),S("index"))?}else{left}}){let _={let obj=this;let key=S("onboardProfilesFeatureIndex");c.set(obj,key,c.get(v_feature_1125.get(),S("index"))?)?};}
return Ok(v_feature_1125.get());
}
Ok(U)
}
// LogitechHidppClient_readName @ 3164
fn v_LogitechHidppClient_readName_1126(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_featureIndex_1127=Cell::new(U);
store(&v_featureIndex_1127,arg(args,0));
{
let v_header_1128=Cell::new(U);
let v_nameLength_1129=Cell::new(U);
let v_fragments_1130=Cell::new(U);
store(&v_header_1128,c.wait(c.method(this,S("request"),&[v_featureIndex_1127.get(),D(0.0)])?)?);
store(&v_nameLength_1129,{let left=c.get(v_header_1128.get(),D(3.0))?;if left.nil(){D(0.0)}else{left}});
store(&v_fragments_1130,c.list(&[]));
{let v_offset_1132=Cell::new(U);store(&v_offset_1132,D(0.0));'v_loop_1131: while c.truth(B(c.cmp(v_offset_1132.get(),v_nameLength_1129.get())<0.0)){c.step()?;'v_loop_1131_next: {{
let v_reply_1133=Cell::new(U);
store(&v_reply_1133,c.wait(c.method(this,S("request"),&[v_featureIndex_1127.get(),D(16.0),v_offset_1132.get()])?)?);
let _=c.method(v_fragments_1130.get(),S("push"),&{let mut v_v_1134=Vec::new();v_v_1134.extend(c.items(c.method(v_reply_1133.get(),S("slice"),&[D(3.0),c.add(D(3.0),c.method(c.global("Math"),S("min"),&[D(16.0),D(c.num(v_nameLength_1129.get())-c.num(v_offset_1132.get()))])?)])?)?);v_v_1134})?;
}}let _={let old=v_offset_1132.get();let new=c.add(old,D(16.0));store(&v_offset_1132,new);new};}}
return Ok(c.method(c.new_(c.global("TextDecoder"),&[])?,S("decode"),&[c.new_(c.global("Uint8Array"),&[v_fragments_1130.get()])?])?);
}
Ok(U)
}
// LogitechHidppClient_readBattery @ 3183
fn v_LogitechHidppClient_readBattery_1135(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_featureIndex_1136=Cell::new(U);
store(&v_featureIndex_1136,arg(args,0));
{
let v_reply_1137=Cell::new(U);
let v_percentage_1138=Cell::new(U);
store(&v_reply_1137,c.wait(c.method(this,S("request"),&[v_featureIndex_1136.get(),D(16.0)])?)?);
store(&v_percentage_1138,c.get(v_reply_1137.get(),D(3.0))?);
return Ok(c.obj(&[(S("percent"),{if c.truth(B(c.cmp(v_percentage_1138.get(),D(100.0))<=0.0)){v_percentage_1138.get()}else{Null}}),
(S("state"),c.call(c.load("m_logitech_index",super::m_logitech_index::init,"decodeUnifiedBatteryState")?,U,&[{let left=c.get(v_reply_1137.get(),D(5.0))?;if left.nil(){D(-c.num(D(1.0)))}else{left}}])?)]));
}
Ok(U)
}
// LogitechHidppClient_readBatteryLevelStatus @ 3198
fn v_LogitechHidppClient_readBatteryLevelStatus_1139(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_featureIndex_1140=Cell::new(U);
store(&v_featureIndex_1140,arg(args,0));
{
let v_reply_1141=Cell::new(U);
let v_percentage_1142=Cell::new(U);
store(&v_reply_1141,c.wait(c.method(this,S("request"),&[v_featureIndex_1140.get(),D(0.0)])?)?);
store(&v_percentage_1142,{let left=c.get(v_reply_1141.get(),D(3.0))?;if left.nil(){D(255.0)}else{left}});
return Ok(c.obj(&[(S("percent"),{if c.truth(B(c.cmp(v_percentage_1142.get(),D(100.0))<=0.0)){v_percentage_1142.get()}else{Null}}),
(S("state"),c.call(c.load("m_logitech_index",super::m_logitech_index::init,"decodeBatteryLevelState")?,U,&[{let left=c.get(v_reply_1141.get(),D(5.0))?;if left.nil(){D(-c.num(D(1.0)))}else{left}}])?)]));
}
Ok(U)
}
// LogitechHidppClient_readBatteryVoltage @ 3208
fn v_LogitechHidppClient_readBatteryVoltage_1143(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_featureIndex_1144=Cell::new(U);
store(&v_featureIndex_1144,arg(args,0));
{
let v_reply_1145=Cell::new(U);
let v_voltageMv_1146=Cell::new(U);
let v_flags_1147=Cell::new(U);
let v_charging_1148=Cell::new(U);
let v_full_1149=Cell::new(U);
let v_state_1150=Cell::new(U);
store(&v_reply_1145,c.wait(c.method(this,S("request"),&[v_featureIndex_1144.get(),D(0.0)])?)?);
store(&v_voltageMv_1146,D((c.int(D((c.int({let left=c.get(v_reply_1145.get(),D(3.0))?;if left.nil(){D(0.0)}else{left}})<<(c.int(D(8.0))&31))as f64))|c.int({let left=c.get(v_reply_1145.get(),D(4.0))?;if left.nil(){D(0.0)}else{left}}))as f64));
store(&v_flags_1147,{let left=c.get(v_reply_1145.get(),D(5.0))?;if left.nil(){D(0.0)}else{left}});
store(&v_charging_1148,B(!c.eq(D((c.int(v_flags_1147.get())&c.int(D(128.0)))as f64),D(0.0))));
store(&v_full_1149,{let left=v_charging_1148.get();if c.truth(left){B(c.eq(D((c.int(v_flags_1147.get())&c.int(D(3.0)))as f64),D(2.0)))}else{left}});
store(&v_state_1150,{if c.truth(v_full_1149.get()){S("Full")}else{{if c.truth(B(!c.eq(D((c.int(v_flags_1147.get())&c.int(D(16.0)))as f64),D(0.0)))){S("Charging slowly")}else{{if c.truth(v_charging_1148.get()){S("Charging")}else{S("Discharging")}}}}}});
return Ok(c.obj(&[(S("percent"),{if c.truth(v_voltageMv_1146.get()){c.method(this,S("estimateBatteryPercent"),&[v_voltageMv_1146.get()])?}else{Null}}),
(S("state"),v_state_1150.get()),
(S("voltageMv"),{let left=v_voltageMv_1146.get();if !c.truth(left){Null}else{left}})]));
}
Ok(U)
}
// LogitechHidppClient_readAdcMeasurement @ 3227
fn v_LogitechHidppClient_readAdcMeasurement_1151(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_featureIndex_1152=Cell::new(U);
store(&v_featureIndex_1152,arg(args,0));
{
let v_reply_1153=Cell::new(U);
let v_voltageMv_1154=Cell::new(U);
let v_flags_1155=Cell::new(U);
store(&v_reply_1153,c.wait(c.method(this,S("request"),&[v_featureIndex_1152.get(),D(0.0)])?)?);
store(&v_voltageMv_1154,D((c.int(D((c.int({let left=c.get(v_reply_1153.get(),D(3.0))?;if left.nil(){D(0.0)}else{left}})<<(c.int(D(8.0))&31))as f64))|c.int({let left=c.get(v_reply_1153.get(),D(4.0))?;if left.nil(){D(0.0)}else{left}}))as f64));
store(&v_flags_1155,{let left=c.get(v_reply_1153.get(),D(5.0))?;if left.nil(){D(0.0)}else{left}});
if c.truth({let left=B(c.eq(D((c.int(v_flags_1155.get())&c.int(D(1.0)))as f64),D(0.0)));if !c.truth(left){B(c.eq(v_voltageMv_1154.get(),D(0.0)))}else{left}}){{

return Ok(c.obj(&[(S("percent"),Null),
(S("state"),S("Unknown")),
(S("voltageMv"),Null)]));
}}
return Ok(c.obj(&[(S("percent"),c.method(this,S("estimateBatteryPercent"),&[v_voltageMv_1154.get()])?),
(S("state"),{if c.truth(B(!c.eq(D((c.int(v_flags_1155.get())&c.int(D(2.0)))as f64),D(0.0)))){S("Charging")}else{S("Discharging")}}),
(S("voltageMv"),v_voltageMv_1154.get())]));
}
Ok(U)
}
// LogitechHidppClient_estimateBatteryPercent @ 3240
fn v_LogitechHidppClient_estimateBatteryPercent_1156(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_voltageMv_1157=Cell::new(U);
store(&v_voltageMv_1157,arg(args,0));
{

if c.truth(B(c.cmp(v_voltageMv_1157.get(),c.get(c.get(c.load("m_drivers_logitech_hidpp",super::m_drivers_logitech_hidpp::init,"BATTERY_VOLTAGE_CURVE")?,D(0.0))?,D(0.0))?)>=0.0)){return Ok(D(100.0));}
if c.truth(B(c.cmp(v_voltageMv_1157.get(),c.get(c.method(c.load("m_drivers_logitech_hidpp",super::m_drivers_logitech_hidpp::init,"BATTERY_VOLTAGE_CURVE")?,S("at"),&[D(-c.num(D(1.0)))])?,D(0.0))?)<=0.0)){return Ok(D(0.0));}
{let v_index_1159=Cell::new(U);store(&v_index_1159,D(0.0));'v_loop_1158: while c.truth(B(c.cmp(v_index_1159.get(),D(c.num(c.get(c.load("m_drivers_logitech_hidpp",super::m_drivers_logitech_hidpp::init,"BATTERY_VOLTAGE_CURVE")?,S("length"))?)-c.num(D(1.0))))<0.0)){c.step()?;'v_loop_1158_next: {{
let v_highMv_1160=Cell::new(U);
let v_highPercent_1161=Cell::new(U);
let v_lowMv_1162=Cell::new(U);
let v_lowPercent_1163=Cell::new(U);
let v_v_1164=c.get(c.load("m_drivers_logitech_hidpp",super::m_drivers_logitech_hidpp::init,"BATTERY_VOLTAGE_CURVE")?,v_index_1159.get())?;store(&v_highMv_1160,c.get(v_v_1164,D(0.0))?);store(&v_highPercent_1161,c.get(v_v_1164,D(1.0))?);
let v_v_1165=c.get(c.load("m_drivers_logitech_hidpp",super::m_drivers_logitech_hidpp::init,"BATTERY_VOLTAGE_CURVE")?,c.add(v_index_1159.get(),D(1.0)))?;store(&v_lowMv_1162,c.get(v_v_1165,D(0.0))?);store(&v_lowPercent_1163,c.get(v_v_1165,D(1.0))?);
if c.truth(B(c.cmp(v_voltageMv_1157.get(),v_lowMv_1162.get())>=0.0)){{

return Ok(c.method(c.global("Math"),S("round"),&[c.add(v_lowPercent_1163.get(),D(c.num(D(c.num(D(c.num(v_highPercent_1161.get())-c.num(v_lowPercent_1163.get())))*c.num(D(c.num(v_voltageMv_1157.get())-c.num(v_lowMv_1162.get())))))/c.num(D(c.num(v_highMv_1160.get())-c.num(v_lowMv_1162.get())))))])?);
}}
}}let _={let old=v_index_1159.get();let new=c.add(old,D(1.0));store(&v_index_1159,new);new};}}
return Ok(D(0.0));
}
Ok(U)
}
// LogitechHidppClient_readDpi @ 3254
fn v_LogitechHidppClient_readDpi_1166(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_featureIndex_1167=Cell::new(U);
store(&v_featureIndex_1167,arg(args,0));
{
let v_configuration_1168=Cell::new(U);
if c.truth(B(!c.truth(v_featureIndex_1167.get()))){{

return Err(c.new_(c.global("Error"),&[S("This Logitech mouse does not expose extended DPI controls.")])?);
}}
store(&v_configuration_1168,c.wait(c.method(this,S("readDpiConfiguration"),&[v_featureIndex_1167.get()])?)?);
return Ok(c.obj(&[(S("dpi"),c.get(v_configuration_1168.get(),S("x"))?),
(S("dpiY"),c.get(v_configuration_1168.get(),S("y"))?),
(S("lod"),c.get(v_configuration_1168.get(),S("lod"))?)]));
}
Ok(U)
}
// LogitechHidppClient_readAnalogButtonTuning @ 3263
fn v_LogitechHidppClient_readAnalogButtonTuning_1169(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_featureIndex_1170=Cell::new(U);
store(&v_featureIndex_1170,arg(args,0));
{
let v_capabilities_1171=Cell::new(U);
let v_buttonCount_1172=Cell::new(U);
let v_maxActuation_1173=Cell::new(U);
let v_maxRapidTrigger_1174=Cell::new(U);
let v_maxHaptics_1175=Cell::new(U);
let v_buttons_1176=Cell::new(U);
store(&v_capabilities_1171,c.wait(c.method(this,S("request"),&[v_featureIndex_1170.get(),D(0.0)])?)?);
store(&v_buttonCount_1172,c.method(c.global("Math"),S("min"),&[{let left=c.get(v_capabilities_1171.get(),D(4.0))?;if left.nil(){D(0.0)}else{left}},D(2.0)])?);
store(&v_maxActuation_1173,D((c.int({let left=c.get(v_capabilities_1171.get(),D(5.0))?;if left.nil(){D(0.0)}else{left}})>>(c.int(D(2.0))&31))as f64));
store(&v_maxRapidTrigger_1174,D((c.int({let left=c.get(v_capabilities_1171.get(),D(6.0))?;if left.nil(){D(0.0)}else{left}})>>(c.int(D(2.0))&31))as f64));
store(&v_maxHaptics_1175,D((c.int({let left=c.get(v_capabilities_1171.get(),D(7.0))?;if left.nil(){D(0.0)}else{left}})>>(c.int(D(2.0))&31))as f64));
if c.truth({let left={let left=B(!c.truth(v_buttonCount_1172.get()));if !c.truth(left){B(!c.truth(v_maxActuation_1173.get()))}else{left}};if !c.truth(left){B(!c.truth(v_maxRapidTrigger_1174.get()))}else{left}}){{

return Err(c.new_(c.global("Error"),&[S("The mouse returned invalid hall-effect button capabilities.")])?);
}}
store(&v_buttons_1176,c.list(&[]));
{let v_button_1178=Cell::new(U);store(&v_button_1178,D(0.0));'v_loop_1177: while c.truth(B(c.cmp(v_button_1178.get(),v_buttonCount_1172.get())<0.0)){c.step()?;'v_loop_1177_next: {{
let v_reply_1179=Cell::new(U);
store(&v_reply_1179,c.wait(c.method(this,S("request"),&[v_featureIndex_1170.get(),D(32.0),v_button_1178.get()])?)?);
let _=c.method(v_buttons_1176.get(),S("push"),&[c.obj(&[(S("actuation"),D((c.int({let left=c.get(v_reply_1179.get(),D(4.0))?;if left.nil(){D(0.0)}else{left}})>>(c.int(D(2.0))&31))as f64)),
(S("rapidTrigger"),D((c.int({let left=c.get(v_reply_1179.get(),D(5.0))?;if left.nil(){D(0.0)}else{left}})>>(c.int(D(2.0))&31))as f64)),
(S("haptics"),D((c.int({let left=c.get(v_reply_1179.get(),D(6.0))?;if left.nil(){D(0.0)}else{left}})>>(c.int(D(2.0))&31))as f64)),
(S("rapidTriggerEnabled"),B(c.eq(D((c.int({let left=c.get(v_reply_1179.get(),D(5.0))?;if left.nil(){D(0.0)}else{left}})&c.int(D(1.0)))as f64),D(1.0))))])])?;
}}let _={let old=v_button_1178.get();let new=c.add(old,D(1.0));store(&v_button_1178,new);new};}}
return Ok(c.obj(&[(S("maxActuation"),v_maxActuation_1173.get()),
(S("maxRapidTrigger"),v_maxRapidTrigger_1174.get()),
(S("maxHaptics"),v_maxHaptics_1175.get()),
(S("buttons"),v_buttons_1176.get())]));
}
Ok(U)
}
// LogitechHidppClient_readDpiCapabilities @ 3284
fn v_LogitechHidppClient_readDpiCapabilities_1180(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_featureIndex_1181=Cell::new(U);
store(&v_featureIndex_1181,arg(args,0));
{
let v_reply_1182=Cell::new(U);
let v_flags_1183=Cell::new(U);
if c.truth(B(!c.truth(v_featureIndex_1181.get()))){return Ok(c.obj(&[(S("separateAxes"),B(false)),
(S("liftOff"),B(false))]));}
store(&v_reply_1182,c.wait(c.method(this,S("request"),&[v_featureIndex_1181.get(),D(16.0),D(0.0)])?)?);
store(&v_flags_1183,{let left=c.get(v_reply_1182.get(),D(5.0))?;if left.nil(){D(0.0)}else{left}});
return Ok(c.obj(&[(S("separateAxes"),B(!c.eq(D((c.int(v_flags_1183.get())&c.int(D(1.0)))as f64),D(0.0)))),
(S("liftOff"),B(!c.eq(D((c.int(v_flags_1183.get())&c.int(D(2.0)))as f64),D(0.0))))]));
}
Ok(U)
}
// callback @ 3294
fn v_callback_1191(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(Null)
}
// LogitechHidppClient_readRgbLighting @ 3291
fn v_LogitechHidppClient_readRgbLighting_1184(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_featureIndex_1185=Cell::new(U);
store(&v_featureIndex_1185,arg(args,0));
{
let v_info_1186=Cell::new(U);
let v_zoneCount_1187=Cell::new(U);
let v_zoneReply_1188=Cell::new(U);
let v_effectCount_1189=Cell::new(U);
let v_zone_1190=Cell::new(U);
if c.truth(c.get(this,S("rgbZone"))?){return Ok(c.get(this,S("rgbLighting"))?);}
store(&v_info_1186,c.wait(c.method(c.method(this,S("request"),&[v_featureIndex_1185.get(),D(0.0),D(255.0),D(255.0),D(0.0)])?,S("catch"),&[c.func(v_callback_1191,false,Some(this),&[])])?)?);
store(&v_zoneCount_1187,c.method(c.global("Math"),S("min"),&[{let left='v_opt_1192: {c.get({let optional=v_info_1186.get();if optional.nil(){break 'v_opt_1192 U;}optional},D(5.0))?};if left.nil(){D(0.0)}else{left}},D(8.0)])?);
if c.truth(B(c.eq(v_zoneCount_1187.get(),D(0.0)))){return Ok(Null);}
store(&v_zoneReply_1188,c.wait(c.method(this,S("request"),&[v_featureIndex_1185.get(),D(0.0),D(0.0),D(255.0),D(0.0)])?)?);
store(&v_effectCount_1189,c.method(c.global("Math"),S("min"),&[{let left=c.get(v_zoneReply_1188.get(),D(6.0))?;if left.nil(){D(0.0)}else{left}},D(32.0)])?);
store(&v_zone_1190,c.obj(&[(S("index"),{let left=c.get(v_zoneReply_1188.get(),D(3.0))?;if left.nil(){D(0.0)}else{left}}),
(S("location"),D((c.int(D((c.int({let left=c.get(v_zoneReply_1188.get(),D(4.0))?;if left.nil(){D(0.0)}else{left}})<<(c.int(D(8.0))&31))as f64))|c.int({let left=c.get(v_zoneReply_1188.get(),D(5.0))?;if left.nil(){D(0.0)}else{left}}))as f64)),
(S("effects"),c.list(&[]))]));
{let v_effectIndex_1194=Cell::new(U);store(&v_effectIndex_1194,D(0.0));'v_loop_1193: while c.truth(B(c.cmp(v_effectIndex_1194.get(),v_effectCount_1189.get())<0.0)){c.step()?;'v_loop_1193_next: {{
let v_effect_1195=Cell::new(U);
store(&v_effect_1195,c.wait(c.method(this,S("request"),&[v_featureIndex_1185.get(),D(0.0),c.get(v_zone_1190.get(),S("index"))?,v_effectIndex_1194.get(),D(0.0)])?)?);
let _=c.method(c.get(v_zone_1190.get(),S("effects"))?,S("push"),&[c.obj(&[(S("index"),{let left=c.get(v_effect_1195.get(),D(4.0))?;if left.nil(){v_effectIndex_1194.get()}else{left}}),
(S("id"),D((c.int(D((c.int({let left=c.get(v_effect_1195.get(),D(5.0))?;if left.nil(){D(0.0)}else{left}})<<(c.int(D(8.0))&31))as f64))|c.int({let left=c.get(v_effect_1195.get(),D(6.0))?;if left.nil(){D(0.0)}else{left}}))as f64)),
(S("period"),D((c.int(D((c.int({let left=c.get(v_effect_1195.get(),D(9.0))?;if left.nil(){D(0.0)}else{left}})<<(c.int(D(8.0))&31))as f64))|c.int({let left=c.get(v_effect_1195.get(),D(10.0))?;if left.nil(){D(0.0)}else{left}}))as f64))])])?;
}}let _={let old=v_effectIndex_1194.get();let new=c.add(old,D(1.0));store(&v_effectIndex_1194,new);new};}}
let _={let obj=this;let key=S("rgbZone");c.set(obj,key,v_zone_1190.get())?};
let _={let obj=this;let key=S("rgbLighting");c.set(obj,key,c.call(c.load("m_drivers_logitech_rgb_effects",super::m_drivers_logitech_rgb_effects::init,"logitechRgbLighting")?,U,&[v_zone_1190.get()])?)?};
return Ok(c.get(this,S("rgbLighting"))?);
}
Ok(U)
}
// callback @ 3336
fn v_callback_1207(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_id_1208=Cell::new(U);
store(&v_id_1208,arg(args,0));
Ok(c.obj(&[(S("zone"),c.concat(&[S("LED "),v_id_1208.get(),S("")])),
(S("group"),S("Lightstrip")),
(S("hardwareZoneId"),v_id_1208.get()),
(S("modes"),c.list(&[S("Off"),S("Static")])),
(S("mode"),S("Static")),
(S("color"),S("#7c5cff")),
(S("color2"),Null),
(S("colorModes"),c.list(&[S("Static")])),
(S("dualColorModes"),c.list(&[])),
(S("reactiveModes"),c.list(&[])),
(S("speeds"),c.list(&[])),
(S("speed"),Null),
(S("writeOnly"),B(true))]))
}
// LogitechHidppClient_readPerLedLighting @ 3320
fn v_LogitechHidppClient_readPerLedLighting_1196(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_featureIndex_1197=Cell::new(U);
let v_deviceName_1198=Cell::new(U);
store(&v_featureIndex_1197,arg(args,0));
store(&v_deviceName_1198,arg(args,1));
{
let v_bitmap_1199=Cell::new(U);
let v_ids_1200=Cell::new(U);
if c.truth(B(!c.truth(c.method(c.method(v_deviceName_1198.get(),S("toUpperCase"),&[])?,S("includes"),&[S("G502 X")])?))){return Ok(c.list(&[]));}
store(&v_bitmap_1199,c.list(&[]));
{let v_page_1202=Cell::new(U);store(&v_page_1202,D(0.0));'v_loop_1201: while c.truth(B(c.cmp(v_page_1202.get(),D(3.0))<0.0)){c.step()?;'v_loop_1201_next: {{
let v_reply_1203=Cell::new(U);
store(&v_reply_1203,c.wait(c.method(this,S("request"),&[v_featureIndex_1197.get(),D(0.0),D(0.0),D(0.0),v_page_1202.get()])?)?);
let _=c.method(v_bitmap_1199.get(),S("push"),&{let mut v_v_1204=Vec::new();v_v_1204.extend(c.items(c.method(v_reply_1203.get(),S("slice"),&[D(5.0)])?)?);v_v_1204})?;
}}let _={let old=v_page_1202.get();let new=c.add(old,D(1.0));store(&v_page_1202,new);new};}}
store(&v_ids_1200,c.list(&[]));
{let v_id_1206=Cell::new(U);store(&v_id_1206,D(1.0));'v_loop_1205: while c.truth(B(c.cmp(v_id_1206.get(),c.method(c.global("Math"),S("min"),&[D(255.0),D(c.num(c.get(v_bitmap_1199.get(),S("length"))?)*c.num(D(8.0)))])?)<0.0)){c.step()?;'v_loop_1205_next: {{

if c.truth(B(!c.eq(D((c.int({let left=c.get(v_bitmap_1199.get(),D((c.int(v_id_1206.get())>>(c.int(D(3.0))&31))as f64))?;if left.nil(){D(0.0)}else{left}})&c.int(D((c.int(D(1.0))<<(c.int(D((c.int(v_id_1206.get())&c.int(D(7.0)))as f64))&31))as f64)))as f64),D(0.0)))){let _=c.method(v_ids_1200.get(),S("push"),&[v_id_1206.get()])?;}
}}let _={let old=v_id_1206.get();let new=c.add(old,D(1.0));store(&v_id_1206,new);new};}}
return Ok(c.method(v_ids_1200.get(),S("map"),&[c.func(v_callback_1207,false,Some(this),&[])])?);
}
Ok(U)
}
// LogitechHidppClient_readDpiConfiguration @ 3352
fn v_LogitechHidppClient_readDpiConfiguration_1209(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_featureIndex_1210=Cell::new(U);
store(&v_featureIndex_1210,arg(args,0));
{
let v_reply_1211=Cell::new(U);
let v_x_1212=Cell::new(U);
let v_y_1213=Cell::new(U);
store(&v_reply_1211,c.wait(c.method(this,S("request"),&[v_featureIndex_1210.get(),D(80.0)])?)?);
store(&v_x_1212,D((c.int(D((c.int({let left=c.get(v_reply_1211.get(),D(4.0))?;if left.nil(){D(0.0)}else{left}})<<(c.int(D(8.0))&31))as f64))|c.int({let left=c.get(v_reply_1211.get(),D(5.0))?;if left.nil(){D(0.0)}else{left}}))as f64));
store(&v_y_1213,D((c.int(D((c.int({let left=c.get(v_reply_1211.get(),D(8.0))?;if left.nil(){D(0.0)}else{left}})<<(c.int(D(8.0))&31))as f64))|c.int({let left=c.get(v_reply_1211.get(),D(9.0))?;if left.nil(){D(0.0)}else{left}}))as f64));
return Ok(c.obj(&[(S("x"),v_x_1212.get()),
(S("y"),v_y_1213.get()),
(S("lod"),{let left=c.get(v_reply_1211.get(),D(12.0))?;if left.nil(){D(0.0)}else{left}})]));
}
Ok(U)
}
// LogitechHidppClient_reportRateConnection @ 3362
fn v_LogitechHidppClient_reportRateConnection_1214(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok({if c.truth(c.get(this,S("wiredConnection"))?){D(0.0)}else{D(1.0)}});
}
Ok(U)
}
// callback @ 3368
fn v_callback_1218(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_flags_1217=caps[0];
let v__rate_1219=Cell::new(U);
let v_index_1220=Cell::new(U);
store(&v__rate_1219,arg(args,0));
store(&v_index_1220,arg(args,1));
Ok(B(!c.eq(D((c.int(c.val(v_flags_1217))&c.int(D((c.int(D(1.0))<<(c.int(v_index_1220.get())&31))as f64)))as f64),D(0.0))))
}
// LogitechHidppClient_decodeExtendedReportRateMask @ 3366
fn v_LogitechHidppClient_decodeExtendedReportRateMask_1215(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_reply_1216=Cell::new(U);
store(&v_reply_1216,arg(args,0));
{
let v_flags_1217=c.slot(U);
c.assign(v_flags_1217,D((c.int(D((c.int({let left=c.get(v_reply_1216.get(),D(3.0))?;if left.nil(){D(0.0)}else{left}})<<(c.int(D(8.0))&31))as f64))|c.int({let left=c.get(v_reply_1216.get(),D(4.0))?;if left.nil(){D(0.0)}else{left}}))as f64));
return Ok(c.method(c.load("m_drivers_logitech_hidpp",super::m_drivers_logitech_hidpp::init,"REPORT_RATE_HZ")?,S("filter"),&[c.func(v_callback_1218,false,Some(this),&[v_flags_1217])])?);
}
Ok(U)
}
// callback @ 3377
fn v_callback_1225(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_rate_1226=Cell::new(U);
store(&v_rate_1226,arg(args,0));
Ok(B(c.cmp(v_rate_1226.get(),D(1000.0))>0.0))
}
// callback @ 3384
fn v_callback_1228(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_rate_1229=Cell::new(U);
store(&v_rate_1229,arg(args,0));
Ok(B(c.cmp(v_rate_1229.get(),D(1000.0))>0.0))
}
// LogitechHidppClient_readSupportedPollingRates @ 3370
fn v_LogitechHidppClient_readSupportedPollingRates_1221(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_featureIndex_1222=Cell::new(U);
store(&v_featureIndex_1222,arg(args,0));
{
let v_connection_1223=Cell::new(U);
let v_listed_1224=Cell::new(U);
if c.truth(B(!c.truth(v_featureIndex_1222.get()))){return Ok(c.list(&[]));}
store(&v_connection_1223,c.method(this,S("reportRateConnection"),&[])?);
store(&v_listed_1224,c.method(this,S("decodeExtendedReportRateMask"),&[c.wait(c.method(this,S("request"),&[v_featureIndex_1222.get(),D(16.0),v_connection_1223.get()])?)?])?);
if c.truth({let left=B(c.eq(v_connection_1223.get(),D(0.0)));if !c.truth(left){c.method(v_listed_1224.get(),S("some"),&[c.func(v_callback_1225,false,Some(this),&[])])?}else{left}}){return Ok(v_listed_1224.get());}
{let result=match (||->Result<Flow,V>{{
let v_capabilities_1227=Cell::new(U);
store(&v_capabilities_1227,c.method(this,S("decodeExtendedReportRateMask"),&[c.wait(c.method(this,S("request"),&[v_featureIndex_1222.get(),D(0.0),v_connection_1223.get()])?)?])?);
if c.truth(c.method(v_capabilities_1227.get(),S("some"),&[c.func(v_callback_1228,false,Some(this),&[])])?){return Ok(Flow::Return(v_capabilities_1227.get()));}
}Ok(Flow::Next)})(){Err(caught)=>(||->Result<Flow,V>{{


}Ok(Flow::Next)})(),other=>other};match result? {Flow::Next=>{},Flow::Return(v)=>{return Ok(v);},Flow::Break=>{unreachable!();},Flow::Continue=>{unreachable!();}}}
return Ok(v_listed_1224.get());
}
Ok(U)
}
// LogitechHidppClient_readPollingRate @ 3392
fn v_LogitechHidppClient_readPollingRate_1230(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_featureIndex_1231=Cell::new(U);
store(&v_featureIndex_1231,arg(args,0));
{
let v_reply_1232=Cell::new(U);
let v_rate_1233=Cell::new(U);
if c.truth(B(!c.truth(v_featureIndex_1231.get()))){{

return Err(c.new_(c.global("Error"),&[S("This Logitech mouse does not expose extended report-rate controls.")])?);
}}
store(&v_reply_1232,c.wait(c.method(this,S("request"),&[v_featureIndex_1231.get(),D(32.0),c.method(this,S("reportRateConnection"),&[])?])?)?);
store(&v_rate_1233,c.get(c.load("m_drivers_logitech_hidpp",super::m_drivers_logitech_hidpp::init,"REPORT_RATE_HZ")?,{let left=c.get(v_reply_1232.get(),D(3.0))?;if left.nil(){D(-c.num(D(1.0)))}else{left}})?);
if c.truth(B(!c.truth(v_rate_1233.get()))){{

return Err(c.new_(c.global("Error"),&[S("The mouse returned an unknown report-rate value.")])?);
}}
return Ok({let left=c.get(this,S("livePollingRateHz"))?;if left.nil(){v_rate_1233.get()}else{left}});
}
Ok(U)
}
// callback @ 3406
fn v_callback_1242(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_reject_1238=caps[0];
let v_waiter_1243=Cell::new(U);
store(&v_waiter_1243,arg(args,0));
Ok(B(c.eq(c.get(v_waiter_1243.get(),S("reject"))?,c.val(v_reject_1238))))
}
// callback @ 3405
fn v_callback_1240(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_reject_1238=caps[0];


{
let v_index_1241=Cell::new(U);
store(&v_index_1241,c.method(c.get(this,S("rateChangeWaiters"))?,S("findIndex"),&[c.func(v_callback_1242,false,Some(this),&[v_reject_1238])])?);
if c.truth(B(c.cmp(v_index_1241.get(),D(0.0))>=0.0)){let _=c.method(c.get(this,S("rateChangeWaiters"))?,S("splice"),&[v_index_1241.get(),D(1.0)])?;}
let _=c.call(c.val(v_reject_1238),U,&[c.new_(c.global("Error"),&[S("The mouse acknowledged the rate write but did not confirm the new active rate.")])?])?;
}
Ok(U)
}
// callback @ 3413
fn v_callback_1244(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_timeout_1239=caps[0];
let v_resolve_1237=caps[1];


{

let _=c.method(c.global("window"),S("clearTimeout"),&[c.val(v_timeout_1239)])?;
let _=c.call(c.val(v_resolve_1237),U,&[])?;
}
Ok(U)
}
// callback @ 3404
fn v_callback_1236(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_rate_1235=caps[0];
let v_resolve_1237=c.slot(U);
let v_reject_1238=c.slot(U);
c.assign(v_resolve_1237,arg(args,0));
c.assign(v_reject_1238,arg(args,1));
{
let v_timeout_1239=c.slot(U);
c.assign(v_timeout_1239,c.method(c.global("window"),S("setTimeout"),&[c.func(v_callback_1240,false,Some(this),&[v_reject_1238]),D(6000.0)])?);
let _=c.method(c.get(this,S("rateChangeWaiters"))?,S("push"),&[c.obj(&[(S("rate"),c.val(v_rate_1235)),
(S("resolve"),c.func(v_callback_1244,false,Some(this),&[v_timeout_1239,v_resolve_1237])),
(S("reject"),c.val(v_reject_1238))])])?;
}
Ok(U)
}
// LogitechHidppClient_waitForRateChange @ 3403
fn v_LogitechHidppClient_waitForRateChange_1234(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_rate_1235=c.slot(U);
c.assign(v_rate_1235,arg(args,0));
{

return Ok(c.new_(c.global("Promise"),&[c.func(v_callback_1236,false,Some(this),&[v_rate_1235])])?);
}
Ok(U)
}
// LogitechHidppClient_readProfileState @ 3421
fn v_LogitechHidppClient_readProfileState_1245(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_featureIndex_1246=Cell::new(U);
store(&v_featureIndex_1246,arg(args,0));
{
let v_mode_1247=Cell::new(U);
let v_active_1248=Cell::new(U);
if c.truth(B(!c.truth(v_featureIndex_1246.get()))){{

return Ok(c.obj(&[(S("activeProfile"),Null),
(S("deviceMode"),S("Unknown"))]));
}}
store(&v_mode_1247,c.wait(c.method(this,S("request"),&[v_featureIndex_1246.get(),D(32.0)])?)?);
if c.truth(B(!c.eq(c.get(v_mode_1247.get(),D(3.0))?,D(1.0)))){{

return Ok(c.obj(&[(S("activeProfile"),Null),
(S("deviceMode"),{if c.truth(B(c.eq(c.get(v_mode_1247.get(),D(3.0))?,D(2.0)))){S("Host")}else{S("Unknown")}})]));
}}
store(&v_active_1248,c.wait(c.method(this,S("request"),&[v_featureIndex_1246.get(),D(64.0)])?)?);
return Ok(c.obj(&[(S("activeProfile"),D((c.int(D((c.int({let left=c.get(v_active_1248.get(),D(3.0))?;if left.nil(){D(0.0)}else{left}})<<(c.int(D(8.0))&31))as f64))|c.int({let left=c.get(v_active_1248.get(),D(4.0))?;if left.nil(){D(0.0)}else{left}}))as f64)),
(S("deviceMode"),S("Onboard"))]));
}
Ok(U)
}
// callback @ 3442
fn v_callback_1261(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_byte_1262=Cell::new(U);
store(&v_byte_1262,arg(args,0));
Ok(c.method(c.method(v_byte_1262.get(),S("toString"),&[D(16.0)])?,S("padStart"),&[D(2.0),S("0")])?)
}
// callback @ 3442
fn v_callback_1259(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_bytes_1260=Cell::new(U);
store(&v_bytes_1260,arg(args,0));
Ok(c.method(c.method(c.method(c.list(&{let mut v_v_1263=Vec::new();v_v_1263.extend(c.items(v_bytes_1260.get())?);v_v_1263}),S("map"),&[c.func(v_callback_1261,false,Some(this),&[])])?,S("join"),&[S("")])?,S("toUpperCase"),&[])?)
}
// LogitechHidppClient_readIdentity @ 3435
fn v_LogitechHidppClient_readIdentity_1249(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_featureIndex_1250=Cell::new(U);
store(&v_featureIndex_1250,arg(args,0));
{
let v_reply_1251=Cell::new(U);
let v_payload_1252=Cell::new(U);
let v_hex_1253=Cell::new(U);
let v_unitId_1254=Cell::new(U);
let v_modelBytes_1255=Cell::new(U);
let v_modelId_1256=Cell::new(U);
let v_transportIds_1257=Cell::new(U);
let v_offset_1258=Cell::new(U);
if c.truth(B(!c.truth(v_featureIndex_1250.get()))){return Ok(c.obj(&[(S("unitId"),Null),
(S("modelId"),Null),
(S("transportIds"),c.obj(&[]))]));}
store(&v_reply_1251,c.wait(c.method(this,S("request"),&[v_featureIndex_1250.get(),D(0.0)])?)?);
store(&v_payload_1252,c.method(v_reply_1251.get(),S("slice"),&[D(3.0)])?);
if c.truth(B(c.cmp(c.get(v_payload_1252.get(),S("length"))?,D(13.0))<0.0)){return Ok(c.obj(&[(S("unitId"),Null),
(S("modelId"),Null),
(S("transportIds"),c.obj(&[]))]));}
store(&v_hex_1253,c.func(v_callback_1259,false,Some(this),&[]));
store(&v_unitId_1254,c.call(v_hex_1253.get(),U,&[c.method(v_payload_1252.get(),S("slice"),&[D(1.0),D(5.0)])?])?);
store(&v_modelBytes_1255,c.method(v_payload_1252.get(),S("slice"),&[D(7.0),D(13.0)])?);
store(&v_modelId_1256,c.call(v_hex_1253.get(),U,&[v_modelBytes_1255.get()])?);
store(&v_transportIds_1257,c.obj(&[]));
store(&v_offset_1258,D(0.0));
{'v_loop_1264: for elem in c.items(c.list(&[c.list(&[S("Bluetooth"),D(1.0)]),c.list(&[S("Bluetooth LE"),D(2.0)]),c.list(&[S("Wireless"),D(4.0)]),c.list(&[S("USB"),D(8.0)])]))?{c.step()?;let v_name_1265=Cell::new(U);
let v_flag_1266=Cell::new(U);let v_v_1267=elem;store(&v_name_1265,c.get(v_v_1267,D(0.0))?);store(&v_flag_1266,c.get(v_v_1267,D(1.0))?);'v_loop_1264_next: {{

if c.truth({let left=B(!c.eq(D((c.int(c.get(v_payload_1252.get(),D(6.0))?)&c.int(v_flag_1266.get()))as f64),D(0.0)));if c.truth(left){B(c.cmp(c.add(v_offset_1258.get(),D(2.0)),c.get(v_modelBytes_1255.get(),S("length"))?)<=0.0)}else{left}}){{

let _={let obj=v_transportIds_1257.get();let key=v_name_1265.get();c.set(obj,key,c.call(v_hex_1253.get(),U,&[c.method(v_modelBytes_1255.get(),S("slice"),&[v_offset_1258.get(),c.add(v_offset_1258.get(),D(2.0))])?])?)?};
let _={let old=v_offset_1258.get();let new=c.add(old,D(2.0));store(&v_offset_1258,new);new};
}}
}}}}
return Ok(c.obj(&[(S("unitId"),{if c.truth(B(c.eq(v_unitId_1254.get(),S("00000000")))){Null}else{v_unitId_1254.get()}}),
(S("modelId"),v_modelId_1256.get()),
(S("transportIds"),v_transportIds_1257.get())]));
}
Ok(U)
}
// callback @ 3474
fn v_callback_1273(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(B(false))
}
// callback @ 3474
fn v_callback_1274(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(B(true))
}
// callback @ 3475
fn v_callback_1275(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(Null)
}
// LogitechHidppClient_ensureHostControl @ 3456
fn v_LogitechHidppClient_ensureHostControl_1268(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_profiles_1269=Cell::new(U);
let v_mode_1270=Cell::new(U);
let v_refused_1271=Cell::new(U);
let v_confirmed_1272=Cell::new(U);
if c.truth(c.get(this,S("isDirectConnect"))?){return Ok(U);}
store(&v_profiles_1269,c.wait(c.method(this,S("getFeature"),&[c.get(c.load("m_drivers_logitech_hidpp",super::m_drivers_logitech_hidpp::init,"FEATURE")?,S("onboardProfiles"))?])?)?);
if c.truth(B(!c.truth(c.get(v_profiles_1269.get(),S("index"))?))){return Ok(U);}
store(&v_mode_1270,c.wait(c.method(this,S("request"),&[c.get(v_profiles_1269.get(),S("index"))?,D(32.0)])?)?);
if c.truth(B(c.eq(c.get(v_mode_1270.get(),D(3.0))?,D(2.0)))){return Ok(U);}
store(&v_refused_1271,c.wait(c.method(c.method(this,S("request"),&[c.get(v_profiles_1269.get(),S("index"))?,D(16.0),D(2.0)])?,S("then"),&[c.func(v_callback_1273,false,Some(this),&[]),c.func(v_callback_1274,false,Some(this),&[])])?)?);
store(&v_confirmed_1272,{if c.truth(v_refused_1271.get()){Null}else{c.wait(c.method(c.method(this,S("request"),&[c.get(v_profiles_1269.get(),S("index"))?,D(32.0)])?,S("catch"),&[c.func(v_callback_1275,false,Some(this),&[])])?)?}});
if c.truth({let left=v_refused_1271.get();if !c.truth(left){B(!c.eq('v_opt_1276: {c.get({let optional=v_confirmed_1272.get();if optional.nil(){break 'v_opt_1276 U;}optional},D(3.0))?},D(2.0)))}else{left}}){{

return Err(c.new_(c.load("m_logitech_index",super::m_logitech_index::init,"OnboardOnlyError")?,&[c.get(this,S("profileFormatId"))?])?);
}}
}
Ok(U)
}
// LogitechHidppClient_readFirmware @ 3480
fn v_LogitechHidppClient_readFirmware_1277(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_featureIndex_1278=Cell::new(U);
store(&v_featureIndex_1278,arg(args,0));
{
let v_countReply_1279=Cell::new(U);
let v_count_1280=Cell::new(U);
let v_decoder_1281=Cell::new(U);
let v_firmware_1282=Cell::new(U);
if c.truth(B(!c.truth(v_featureIndex_1278.get()))){{

return Ok(c.list(&[]));
}}
store(&v_countReply_1279,c.wait(c.method(this,S("request"),&[v_featureIndex_1278.get(),D(0.0)])?)?);
store(&v_count_1280,{let left=c.get(v_countReply_1279.get(),D(3.0))?;if left.nil(){D(0.0)}else{left}});
store(&v_decoder_1281,c.new_(c.global("TextDecoder"),&[])?);
store(&v_firmware_1282,c.list(&[]));
{let v_item_1284=Cell::new(U);store(&v_item_1284,D(0.0));'v_loop_1283: while c.truth(B(c.cmp(v_item_1284.get(),v_count_1280.get())<0.0)){c.step()?;'v_loop_1283_next: {{
let v_reply_1285=Cell::new(U);
let v_name_1286=Cell::new(U);
let v_major_1287=Cell::new(U);
let v_minor_1288=Cell::new(U);
store(&v_reply_1285,c.wait(c.method(this,S("request"),&[v_featureIndex_1278.get(),D(16.0),v_item_1284.get()])?)?);
store(&v_name_1286,c.method(c.method(v_decoder_1281.get(),S("decode"),&[c.method(v_reply_1285.get(),S("slice"),&[D(4.0),D(7.0)])?])?,S("replace"),&[c.pattern("\\0","g"),S("")])?);
store(&v_major_1287,c.method(c.method(c.method({let left=c.get(v_reply_1285.get(),D(7.0))?;if left.nil(){D(0.0)}else{left}},S("toString"),&[D(16.0)])?,S("padStart"),&[D(2.0),S("0")])?,S("toUpperCase"),&[])?);
store(&v_minor_1288,c.method(c.method(c.method({let left=c.get(v_reply_1285.get(),D(8.0))?;if left.nil(){D(0.0)}else{left}},S("toString"),&[D(16.0)])?,S("padStart"),&[D(2.0),S("0")])?,S("toUpperCase"),&[])?);
let _=c.method(v_firmware_1282.get(),S("push"),&[c.concat(&[S(""),v_name_1286.get(),S(" "),v_major_1287.get(),S("."),v_minor_1288.get(),S("")])])?;
}}let _={let old=v_item_1284.get();let new=c.add(old,D(1.0));store(&v_item_1284,new);new};}}
return Ok(v_firmware_1282.get());
}
Ok(U)
}
// callback @ 3517
fn v_callback_1296(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(U)
}
// LogitechHidppClient_readReceiverFirmware @ 3506
fn v_LogitechHidppClient_readReceiverFirmware_1289(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_mcu_1290=Cell::new(U);
let v_v_1291=arg(args,0);store(&v_mcu_1290,if v_v_1291.undef(){D(2.0)}else{v_v_1291});
{
let v_report_1292=Cell::new(U);
let v_response_1293=Cell::new(U);
let v_reply_1294=Cell::new(U);
let v_payload_1295=Cell::new(U);
let _=c.wait(c.method(this,S("open"),&[])?)?;
store(&v_report_1292,c.new_(c.global("Uint8Array"),&[c.list(&[c.load("m_drivers_logitech_hidpp",super::m_drivers_logitech_hidpp::init,"RECEIVER_DEVICE_INDEX")?,c.load("m_drivers_logitech_hidpp",super::m_drivers_logitech_hidpp::init,"HIDPP1_GET_REGISTER")?,c.load("m_drivers_logitech_hidpp",super::m_drivers_logitech_hidpp::init,"RECEIVER_FIRMWARE_REGISTER")?,v_mcu_1290.get(),D(0.0),D(0.0)])])?);
store(&v_response_1293,c.method(this,S("waitForRegisterReply"),&[])?);
let _={let _=c.method(v_response_1293.get(),S("catch"),&[c.func(v_callback_1296,false,Some(this),&[])])?;U};
let _=c.wait(c.method(c.get(this,S("reportDevice"))?,S("sendReport"),&[c.load("m_drivers_logitech_hidpp",super::m_drivers_logitech_hidpp::init,"SHORT_REPORT_ID")?,v_report_1292.get()])?)?;
store(&v_reply_1294,c.wait(v_response_1293.get())?);
store(&v_payload_1295,c.list(&{let mut v_v_1297=Vec::new();v_v_1297.extend(c.items(c.method(v_reply_1294.get(),S("subarray"),&[D(3.0),D(7.0)])?)?);v_v_1297}));
if c.truth(B(!c.eq(c.get(v_payload_1295.get(),D(0.0))?,v_mcu_1290.get()))){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("Receiver register 0xF1 answered for MCU "),{let left=c.get(v_payload_1295.get(),D(0.0))?;if left.nil(){S("?")}else{left}},S(", expected "),v_mcu_1290.get(),S(".")])])?);
}}
return Ok(c.obj(&[(S("version"),Null),
(S("raw"),v_payload_1295.get())]));
}
Ok(U)
}
// callback @ 3529
fn v_callback_1307(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_reject_1303=caps[0];
let v_waiter_1308=Cell::new(U);
store(&v_waiter_1308,arg(args,0));
Ok(B(c.eq(c.get(v_waiter_1308.get(),S("reject"))?,c.val(v_reject_1303))))
}
// callback @ 3528
fn v_callback_1305(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_reject_1303=caps[0];


{
let v_index_1306=Cell::new(U);
store(&v_index_1306,c.method(c.get(this,S("registerWaiters"))?,S("findIndex"),&[c.func(v_callback_1307,false,Some(this),&[v_reject_1303])])?);
if c.truth(B(c.cmp(v_index_1306.get(),D(0.0))>=0.0)){{

let _=c.method(c.get(this,S("registerWaiters"))?,S("splice"),&[v_index_1306.get(),D(1.0)])?;
}}
let _=c.call(c.val(v_reject_1303),U,&[c.new_(c.load("m_drivers_logitech_hidpp",super::m_drivers_logitech_hidpp::init,"HidppTimeoutError")?,&[S("The receiver did not answer its firmware register.")])?])?;
}
Ok(U)
}
// callback @ 3536
fn v_callback_1309(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_timeout_1304=caps[0];
let v_resolve_1302=caps[1];
let v_report_1310=Cell::new(U);
store(&v_report_1310,arg(args,0));
{

let _=c.method(c.global("window"),S("clearTimeout"),&[c.val(v_timeout_1304)])?;
let _=c.call(c.val(v_resolve_1302),U,&[v_report_1310.get()])?;
}
Ok(U)
}
// callback @ 3540
fn v_callback_1311(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_timeout_1304=caps[0];
let v_reject_1303=caps[1];
let v_reason_1312=Cell::new(U);
store(&v_reason_1312,arg(args,0));
{

let _=c.method(c.global("window"),S("clearTimeout"),&[c.val(v_timeout_1304)])?;
let _=c.call(c.val(v_reject_1303),U,&[v_reason_1312.get()])?;
}
Ok(U)
}
// callback @ 3527
fn v_callback_1301(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_timeoutMs_1299=caps[0];
let v_resolve_1302=c.slot(U);
let v_reject_1303=c.slot(U);
c.assign(v_resolve_1302,arg(args,0));
c.assign(v_reject_1303,arg(args,1));
{
let v_timeout_1304=c.slot(U);
c.assign(v_timeout_1304,c.method(c.global("window"),S("setTimeout"),&[c.func(v_callback_1305,false,Some(this),&[v_reject_1303]),c.val(v_timeoutMs_1299)])?);
let _=c.method(c.get(this,S("registerWaiters"))?,S("push"),&[c.obj(&[(S("resolve"),c.func(v_callback_1309,false,Some(this),&[v_timeout_1304,v_resolve_1302])),
(S("reject"),c.func(v_callback_1311,false,Some(this),&[v_timeout_1304,v_reject_1303]))])])?;
}
Ok(U)
}
// LogitechHidppClient_waitForRegisterReply @ 3526
fn v_LogitechHidppClient_waitForRegisterReply_1298(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_timeoutMs_1299=c.slot(U);
let v_v_1300=arg(args,0);c.assign(v_timeoutMs_1299,if v_v_1300.undef(){c.load("m_drivers_logitech_hidpp",super::m_drivers_logitech_hidpp::init,"REQUEST_TIMEOUT_MS")?}else{v_v_1300});
{

return Ok(c.new_(c.global("Promise"),&[c.func(v_callback_1301,false,Some(this),&[v_timeoutMs_1299])])?);
}
Ok(U)
}
// LogitechHidppClient_request @ 3547
fn v_LogitechHidppClient_request_1313(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_featureIndex_1314=Cell::new(U);
let v_functionId_1315=Cell::new(U);
let v_parameters_1316=Cell::new(U);
store(&v_featureIndex_1314,arg(args,0));
store(&v_functionId_1315,arg(args,1));
store(&v_parameters_1316,c.list(args.get(2..).unwrap_or_default()));
{

return Ok(c.method(this,S("requestWithOptions"),&[v_featureIndex_1314.get(),v_functionId_1315.get(),v_parameters_1316.get()])?);
}
Ok(U)
}
// callback @ 3583
fn v_callback_1327(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(U)
}
// LogitechHidppClient_requestWithOptions @ 3550
fn v_LogitechHidppClient_requestWithOptions_1317(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_featureIndex_1318=Cell::new(U);
let v_functionId_1319=Cell::new(U);
let v_parameters_1320=Cell::new(U);
let v_options_1321=Cell::new(U);
store(&v_featureIndex_1318,arg(args,0));
store(&v_functionId_1319,arg(args,1));
store(&v_parameters_1320,arg(args,2));
let v_v_1322=arg(args,3);store(&v_options_1321,if v_v_1322.undef(){c.obj(&[])}else{v_v_1322});
{
let v_shortAvailable_1323=Cell::new(U);
let v_address_1324=Cell::new(U);
let v_report_1325=Cell::new(U);
let v_response_1326=Cell::new(U);
store(&v_shortAvailable_1323,{if c.truth(c.get(this,S("receiver"))?){c.method(c.get(c.get(this,S("receiver"))?,S("receiver"))?,S("supportsReport"),&[c.load("m_drivers_logitech_hidpp",super::m_drivers_logitech_hidpp::init,"SHORT_REPORT_ID")?])?}else{c.call(c.load("m_drivers_logitech_bolt",super::m_drivers_logitech_bolt::init,"hasHidppShortCollection")?,U,&[c.get(this,S("reportDevice"))?])?}});
if c.truth({let left={let left=c.get(this,S("isBoltReceiver"))?;if !c.truth(left){c.get(this,S("isBluetooth"))?}else{left}};if !c.truth(left){B(!c.truth(v_shortAvailable_1323.get()))}else{left}}){{

return Ok(c.method(this,S("requestLong"),&[v_featureIndex_1318.get(),v_functionId_1319.get(),v_parameters_1320.get(),c.get(v_options_1321.get(),S("timeoutMs"))?])?);
}}
if c.truth(B(c.cmp(c.get(v_parameters_1320.get(),S("length"))?,D(3.0))>0.0)){{

return Err(c.new_(c.global("Error"),&[S("This WebHID client only sends short, read-only HID++ requests.")])?);
}}
store(&v_address_1324,c.call(c.load("m_drivers_logitech_hidpp",super::m_drivers_logitech_hidpp::init,"nextRequestAddress")?,U,&[v_functionId_1319.get()])?);
store(&v_report_1325,c.new_(c.global("Uint8Array"),&[c.list(&[c.get(this,S("deviceIndex"))?,v_featureIndex_1318.get(),v_address_1324.get(),{let left=c.get(v_parameters_1320.get(),D(0.0))?;if left.nil(){D(0.0)}else{left}},{let left=c.get(v_parameters_1320.get(),D(1.0))?;if left.nil(){D(0.0)}else{left}},{let left=c.get(v_parameters_1320.get(),D(2.0))?;if left.nil(){D(0.0)}else{left}}])])?);
if c.truth(c.get(this,S("receiver"))?){return Ok(c.method(this,S("requestReceiver"),&[c.load("m_drivers_logitech_hidpp",super::m_drivers_logitech_hidpp::init,"SHORT_REPORT_ID")?,v_report_1325.get(),c.get(v_options_1321.get(),S("timeoutMs"))?])?);}
store(&v_response_1326,c.method(this,S("waitForResponse"),&[v_featureIndex_1318.get(),v_address_1324.get(),c.get(v_options_1321.get(),S("timeoutMs"))?])?);
let _={let _=c.method(v_response_1326.get(),S("catch"),&[c.func(v_callback_1327,false,Some(this),&[])])?;U};
let _=c.wait(c.method(c.get(this,S("reportDevice"))?,S("sendReport"),&[c.load("m_drivers_logitech_hidpp",super::m_drivers_logitech_hidpp::init,"SHORT_REPORT_ID")?,v_report_1325.get()])?)?;
return Ok(c.wait(v_response_1326.get())?);
}
Ok(U)
}
// callback @ 3600
fn v_callback_1337(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(U)
}
// LogitechHidppClient_requestLong @ 3587
fn v_LogitechHidppClient_requestLong_1328(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_featureIndex_1329=Cell::new(U);
let v_functionId_1330=Cell::new(U);
let v_parameters_1331=Cell::new(U);
let v_timeoutMs_1332=Cell::new(U);
store(&v_featureIndex_1329,arg(args,0));
store(&v_functionId_1330,arg(args,1));
store(&v_parameters_1331,arg(args,2));
let v_v_1333=arg(args,3);store(&v_timeoutMs_1332,if v_v_1333.undef(){c.load("m_drivers_logitech_hidpp",super::m_drivers_logitech_hidpp::init,"REQUEST_TIMEOUT_MS")?}else{v_v_1333});
{
let v_address_1334=Cell::new(U);
let v_report_1335=Cell::new(U);
let v_response_1336=Cell::new(U);
if c.truth(B(c.cmp(c.get(v_parameters_1331.get(),S("length"))?,D(16.0))>0.0)){{

return Err(c.new_(c.global("Error"),&[S("HID++ long requests support at most 16 parameter bytes.")])?);
}}
store(&v_address_1334,c.call(c.load("m_drivers_logitech_hidpp",super::m_drivers_logitech_hidpp::init,"nextRequestAddress")?,U,&[v_functionId_1330.get()])?);
store(&v_report_1335,c.new_(c.global("Uint8Array"),&[D(19.0)])?);
let _={let obj=v_report_1335.get();let key=D(0.0);c.set(obj,key,c.get(this,S("deviceIndex"))?)?};
let _={let obj=v_report_1335.get();let key=D(1.0);c.set(obj,key,v_featureIndex_1329.get())?};
let _={let obj=v_report_1335.get();let key=D(2.0);c.set(obj,key,v_address_1334.get())?};
let _=c.method(v_report_1335.get(),S("set"),&[v_parameters_1331.get(),D(3.0)])?;
if c.truth(c.get(this,S("receiver"))?){return Ok(c.method(this,S("requestReceiver"),&[c.load("m_drivers_logitech_hidpp",super::m_drivers_logitech_hidpp::init,"LONG_REPORT_ID")?,v_report_1335.get(),v_timeoutMs_1332.get()])?);}
store(&v_response_1336,c.method(this,S("waitForResponse"),&[v_featureIndex_1329.get(),v_address_1334.get(),v_timeoutMs_1332.get()])?);
let _={let _=c.method(v_response_1336.get(),S("catch"),&[c.func(v_callback_1337,false,Some(this),&[])])?;U};
let _=c.wait(c.method(c.get(this,S("reportDevice"))?,S("sendReport"),&[c.load("m_drivers_logitech_hidpp",super::m_drivers_logitech_hidpp::init,"LONG_REPORT_ID")?,v_report_1335.get()])?)?;
return Ok(c.wait(v_response_1336.get())?);
}
Ok(U)
}
// LogitechHidppClient_requestReceiver @ 3604
fn v_LogitechHidppClient_requestReceiver_1338(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_reportId_1339=Cell::new(U);
let v_report_1340=Cell::new(U);
let v_timeoutMs_1341=Cell::new(U);
store(&v_reportId_1339,arg(args,0));
store(&v_report_1340,arg(args,1));
let v_v_1342=arg(args,2);store(&v_timeoutMs_1341,if v_v_1342.undef(){c.load("m_drivers_logitech_hidpp",super::m_drivers_logitech_hidpp::init,"REQUEST_TIMEOUT_MS")?}else{v_v_1342});
{

{let result=match (||->Result<Flow,V>{{

return Ok(Flow::Return(c.wait(c.method(c.get(this,S("receiver"))?,S("request"),&[v_reportId_1339.get(),v_report_1340.get(),v_timeoutMs_1341.get()])?)?));
}Ok(Flow::Next)})(){Err(caught)=>(||->Result<Flow,V>{let v_error_1343=Cell::new(U);store(&v_error_1343,caught);{

if c.truth(B(c.is_a(v_error_1343.get(),c.load("m_drivers_logitech_shared_receiver",super::m_drivers_logitech_shared_receiver::init,"LogitechReceiverTimeoutError")?))){return Err(c.new_(c.load("m_drivers_logitech_hidpp",super::m_drivers_logitech_hidpp::init,"HidppTimeoutError")?,&[c.get(v_error_1343.get(),S("message"))?])?);}
return Err(v_error_1343.get());
}Ok(Flow::Next)})(),other=>other};match result? {Flow::Next=>{},Flow::Return(v)=>{return Ok(v);},Flow::Break=>{unreachable!();},Flow::Continue=>{unreachable!();}}}
}
Ok(U)
}
// callback @ 3617
fn v_callback_1355(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_reject_1351=caps[0];
let v_waiter_1356=Cell::new(U);
store(&v_waiter_1356,arg(args,0));
Ok(B(c.eq(c.get(v_waiter_1356.get(),S("reject"))?,c.val(v_reject_1351))))
}
// callback @ 3616
fn v_callback_1353(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_reject_1351=caps[0];


{
let v_index_1354=Cell::new(U);
store(&v_index_1354,c.method(c.get(this,S("waiters"))?,S("findIndex"),&[c.func(v_callback_1355,false,Some(this),&[v_reject_1351])])?);
if c.truth(B(c.cmp(v_index_1354.get(),D(0.0))>=0.0)){{

let _=c.method(c.get(this,S("waiters"))?,S("splice"),&[v_index_1354.get(),D(1.0)])?;
}}
let _=c.call(c.val(v_reject_1351),U,&[c.new_(c.load("m_drivers_logitech_hidpp",super::m_drivers_logitech_hidpp::init,"HidppTimeoutError")?,&[{if c.truth(c.get(this,S("isDirectConnect"))?){S("The mouse did not answer. Close Logitech G HUB or Logitech Gaming Software, then try again.")}else{{if c.truth({let left=c.get(this,S("isBoltReceiver"))?;if !c.truth(left){c.get(this,S("isBluetooth"))?}else{left}}){S("The mouse did not answer. Move it, close Logi Options+, then try again.")}else{S("The mouse did not answer. Move it or click a button, then try again.")}}}}])?])?;
}
Ok(U)
}
// callback @ 3630
fn v_callback_1357(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_timeout_1352=caps[0];
let v_resolve_1350=caps[1];
let v_report_1358=Cell::new(U);
store(&v_report_1358,arg(args,0));
{

let _=c.method(c.global("window"),S("clearTimeout"),&[c.val(v_timeout_1352)])?;
let _=c.call(c.val(v_resolve_1350),U,&[v_report_1358.get()])?;
}
Ok(U)
}
// callback @ 3615
fn v_callback_1349(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_timeoutMs_1347=caps[0];
let v_featureIndex_1345=caps[1];
let v_address_1346=caps[2];
let v_resolve_1350=c.slot(U);
let v_reject_1351=c.slot(U);
c.assign(v_resolve_1350,arg(args,0));
c.assign(v_reject_1351,arg(args,1));
{
let v_timeout_1352=c.slot(U);
c.assign(v_timeout_1352,c.method(c.global("window"),S("setTimeout"),&[c.func(v_callback_1353,false,Some(this),&[v_reject_1351]),c.val(v_timeoutMs_1347)])?);
let _=c.method(c.get(this,S("waiters"))?,S("push"),&[c.obj(&[(S("featureIndex"),c.val(v_featureIndex_1345)),
(S("address"),c.val(v_address_1346)),
(S("resolve"),c.func(v_callback_1357,false,Some(this),&[v_timeout_1352,v_resolve_1350])),
(S("reject"),c.val(v_reject_1351))])])?;
}
Ok(U)
}
// LogitechHidppClient_waitForResponse @ 3614
fn v_LogitechHidppClient_waitForResponse_1344(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_featureIndex_1345=c.slot(U);
let v_address_1346=c.slot(U);
let v_timeoutMs_1347=c.slot(U);
c.assign(v_featureIndex_1345,arg(args,0));
c.assign(v_address_1346,arg(args,1));
let v_v_1348=arg(args,2);c.assign(v_timeoutMs_1347,if v_v_1348.undef(){c.load("m_drivers_logitech_hidpp",super::m_drivers_logitech_hidpp::init,"REQUEST_TIMEOUT_MS")?}else{v_v_1348});
{

return Ok(c.new_(c.global("Promise"),&[c.func(v_callback_1349,false,Some(this),&[v_timeoutMs_1347,v_featureIndex_1345,v_address_1346])])?);
}
Ok(U)
}
// callback @ 238
fn v_callback_1366(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_report_1362=caps[0];


Ok({let left={let left=B(c.eq(c.get(c.val(v_report_1362),D(0.0))?,c.load("m_drivers_logitech_hidpp",super::m_drivers_logitech_hidpp::init,"RECEIVER_DEVICE_INDEX")?));if c.truth(left){B(c.eq(c.get(c.val(v_report_1362),D(1.0))?,c.load("m_drivers_logitech_hidpp",super::m_drivers_logitech_hidpp::init,"HIDPP1_GET_REGISTER")?))}else{left}};if c.truth(left){B(c.eq(c.get(c.val(v_report_1362),D(2.0))?,c.load("m_drivers_logitech_hidpp",super::m_drivers_logitech_hidpp::init,"RECEIVER_FIRMWARE_REGISTER")?))}else{left}})
}
// callback @ 245
fn v_callback_1368(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_report_1362=caps[0];


Ok({let left={let left={let left=B(c.eq(c.get(c.val(v_report_1362),D(0.0))?,c.load("m_drivers_logitech_hidpp",super::m_drivers_logitech_hidpp::init,"RECEIVER_DEVICE_INDEX")?));if c.truth(left){B(c.eq(c.get(c.val(v_report_1362),D(1.0))?,D(143.0)))}else{left}};if c.truth(left){B(c.eq(c.get(c.val(v_report_1362),D(2.0))?,c.load("m_drivers_logitech_hidpp",super::m_drivers_logitech_hidpp::init,"HIDPP1_GET_REGISTER")?))}else{left}};if c.truth(left){B(c.eq(c.get(c.val(v_report_1362),D(3.0))?,c.load("m_drivers_logitech_hidpp",super::m_drivers_logitech_hidpp::init,"RECEIVER_FIRMWARE_REGISTER")?))}else{left}})
}
// callback @ 257
fn v_callback_1372(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_rate_1370=caps[0];
let v_waiter_1373=Cell::new(U);
store(&v_waiter_1373,arg(args,0));
Ok(B(c.eq(c.get(v_waiter_1373.get(),S("rate"))?,c.val(v_rate_1370))))
}
// callback @ 258
fn v_callback_1375(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_rate_1370=caps[0];
let v_waiter_1376=Cell::new(U);
store(&v_waiter_1376,arg(args,0));
Ok(B(!c.eq(c.get(v_waiter_1376.get(),S("rate"))?,c.val(v_rate_1370))))
}
// callback @ 259
fn v_callback_1377(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_waiter_1378=Cell::new(U);
store(&v_waiter_1378,arg(args,0));
Ok(c.method(v_waiter_1378.get(),S("resolve"),&[])?)
}
// callback @ 264
fn v_callback_1379(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_report_1362=caps[0];
let v_listener_1380=Cell::new(U);
store(&v_listener_1380,arg(args,0));
Ok(c.call(v_listener_1380.get(),U,&[{let left=c.get(c.val(v_report_1362),D(3.0))?;if left.nil(){D(0.0)}else{left}},{let left=c.get(c.val(v_report_1362),D(4.0))?;if left.nil(){D(0.0)}else{left}}])?)
}
// callback @ 268
fn v_callback_1381(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_report_1362=caps[0];
let v_listener_1382=Cell::new(U);
store(&v_listener_1382,arg(args,0));
Ok(c.call(v_listener_1382.get(),U,&[{let left=c.get(c.val(v_report_1362),D(4.0))?;if left.nil(){D(0.0)}else{left}}])?)
}
// callback @ 274
fn v_callback_1384(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_pressed_1383=caps[0];
let v_listener_1385=Cell::new(U);
store(&v_listener_1385,arg(args,0));
Ok(c.call(v_listener_1385.get(),U,&[c.val(v_pressed_1383)])?)
}
// callback @ 279
fn v_callback_1387(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_delta_1386=caps[0];
let v_listener_1388=Cell::new(U);
store(&v_listener_1388,arg(args,0));
Ok(c.call(v_listener_1388.get(),U,&[c.val(v_delta_1386)])?)
}
// callback @ 284
fn v_callback_1389(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_report_1362=caps[0];
let v_listener_1390=Cell::new(U);
store(&v_listener_1390,arg(args,0));
Ok(c.call(v_listener_1390.get(),U,&[{let left=c.get(c.val(v_report_1362),D(3.0))?;if left.nil(){D(0.0)}else{left}}])?)
}
// callback @ 286
fn v_callback_1391(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_report_1362=caps[0];
let v_waiter_1392=Cell::new(U);
store(&v_waiter_1392,arg(args,0));
Ok({let left={let left=B(c.eq(c.get(c.val(v_report_1362),D(0.0))?,c.get(this,S("deviceIndex"))?));if c.truth(left){B(c.eq(c.get(c.val(v_report_1362),D(1.0))?,c.get(v_waiter_1392.get(),S("featureIndex"))?))}else{left}};if c.truth(left){B(c.eq(c.get(c.val(v_report_1362),D(2.0))?,c.get(v_waiter_1392.get(),S("address"))?))}else{left}})
}
// callback @ 296
fn v_callback_1394(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_report_1362=caps[0];
let v_waiter_1395=Cell::new(U);
store(&v_waiter_1395,arg(args,0));
Ok({let left=B(c.eq(c.get(c.val(v_report_1362),D(2.0))?,c.get(v_waiter_1395.get(),S("featureIndex"))?));if c.truth(left){B(c.eq(c.get(c.val(v_report_1362),D(3.0))?,c.get(v_waiter_1395.get(),S("address"))?))}else{left}})
}
// callback @ 233
fn v_callback_1360(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_event_1361=Cell::new(U);
store(&v_event_1361,arg(args,0));
{
let v_report_1362=c.slot(U);
let v_registerIndex_1363=Cell::new(U);
let v_registerErrorIndex_1364=Cell::new(U);
let v_matchingIndex_1365=Cell::new(U);
if c.truth({let left=B(!c.eq(c.get(v_event_1361.get(),S("reportId"))?,c.load("m_drivers_logitech_hidpp",super::m_drivers_logitech_hidpp::init,"SHORT_REPORT_ID")?));if c.truth(left){B(!c.eq(c.get(v_event_1361.get(),S("reportId"))?,c.load("m_drivers_logitech_hidpp",super::m_drivers_logitech_hidpp::init,"LONG_REPORT_ID")?))}else{left}}){{

return Ok(U);
}}
c.assign(v_report_1362,c.new_(c.global("Uint8Array"),&[c.method(c.get(c.get(v_event_1361.get(),S("data"))?,S("buffer"))?,S("slice"),&[c.get(c.get(v_event_1361.get(),S("data"))?,S("byteOffset"))?,c.add(c.get(c.get(v_event_1361.get(),S("data"))?,S("byteOffset"))?,c.get(c.get(v_event_1361.get(),S("data"))?,S("byteLength"))?)])?])?);
store(&v_registerIndex_1363,c.method(c.get(this,S("registerWaiters"))?,S("findIndex"),&[c.func(v_callback_1366,false,Some(this),&[v_report_1362])])?);
if c.truth(B(c.cmp(v_registerIndex_1363.get(),D(0.0))>=0.0)){{

let _='v_opt_1367: {{let recv=c.get(c.method(c.get(this,S("registerWaiters"))?,S("splice"),&[v_registerIndex_1363.get(),D(1.0)])?,D(0.0))?;if recv.nil(){break 'v_opt_1367 U;}c.method(recv,S("resolve"),&[c.val(v_report_1362)])?}};
return Ok(U);
}}
store(&v_registerErrorIndex_1364,c.method(c.get(this,S("registerWaiters"))?,S("findIndex"),&[c.func(v_callback_1368,false,Some(this),&[v_report_1362])])?);
if c.truth(B(c.cmp(v_registerErrorIndex_1364.get(),D(0.0))>=0.0)){{

let _='v_opt_1369: {{let recv=c.get(c.method(c.get(this,S("registerWaiters"))?,S("splice"),&[v_registerErrorIndex_1364.get(),D(1.0)])?,D(0.0))?;if recv.nil(){break 'v_opt_1369 U;}c.method(recv,S("reject"),&[c.new_(c.global("Error"),&[c.concat(&[S("The receiver rejected register 0xF1 (HID++ error 0x"),c.method({let left=c.get(c.val(v_report_1362),D(4.0))?;if left.nil(){D(0.0)}else{left}},S("toString"),&[D(16.0)])?,S(").")])])?])?}};
return Ok(U);
}}
if c.truth({let left={let left={let left=B(c.eq(c.get(c.val(v_report_1362),D(0.0))?,c.get(this,S("deviceIndex"))?));if c.truth(left){B(c.eq(c.get(c.val(v_report_1362),D(1.0))?,c.get(this,S("reportRateFeatureIndex"))?))}else{left}};if c.truth(left){B(c.eq(c.get(c.val(v_report_1362),D(2.0))?,D(0.0)))}else{left}};if c.truth(left){B(c.eq(c.get(c.val(v_report_1362),D(3.0))?,D(1.0)))}else{left}}){{
let v_rate_1370=c.slot(U);
c.assign(v_rate_1370,c.get(c.load("m_drivers_logitech_hidpp",super::m_drivers_logitech_hidpp::init,"REPORT_RATE_HZ")?,{let left=c.get(c.val(v_report_1362),D(4.0))?;if left.nil(){D(-c.num(D(1.0)))}else{left}})?);
if c.truth(c.val(v_rate_1370)){{
let v_matchingRateWaiters_1371=Cell::new(U);
let _={let obj=this;let key=S("livePollingRateHz");c.set(obj,key,c.val(v_rate_1370))?};
store(&v_matchingRateWaiters_1371,c.method(c.get(this,S("rateChangeWaiters"))?,S("filter"),&[c.func(v_callback_1372,false,Some(this),&[v_rate_1370])])?);
let _=c.method(c.get(this,S("rateChangeWaiters"))?,S("splice"),&{let mut v_v_1374=Vec::new();v_v_1374.push(D(0.0));v_v_1374.push(c.get(c.get(this,S("rateChangeWaiters"))?,S("length"))?);v_v_1374.extend(c.items(c.method(c.get(this,S("rateChangeWaiters"))?,S("filter"),&[c.func(v_callback_1375,false,Some(this),&[v_rate_1370])])?)?);v_v_1374})?;
let _=c.method(v_matchingRateWaiters_1371.get(),S("forEach"),&[c.func(v_callback_1377,false,Some(this),&[])])?;
}}
}}
if c.truth({let left={let left=B(c.eq(c.get(c.val(v_report_1362),D(0.0))?,c.get(this,S("deviceIndex"))?));if c.truth(left){B(c.eq(c.get(c.val(v_report_1362),D(1.0))?,c.get(this,S("analogButtonsFeatureIndex"))?))}else{left}};if c.truth(left){B(c.eq(c.get(c.val(v_report_1362),D(2.0))?,D(0.0)))}else{left}}){{

let _=c.method(c.get(this,S("analogPressListeners"))?,S("forEach"),&[c.func(v_callback_1379,false,Some(this),&[v_report_1362])])?;
}}
if c.truth({let left={let left=B(c.eq(c.get(c.val(v_report_1362),D(0.0))?,c.get(this,S("deviceIndex"))?));if c.truth(left){B(c.eq(c.get(c.val(v_report_1362),D(1.0))?,c.get(this,S("buttonListenerFeatureIndex"))?))}else{left}};if c.truth(left){B(c.eq(c.get(c.val(v_report_1362),D(2.0))?,D(0.0)))}else{left}}){{

let _=c.method(c.get(this,S("buttonChangeListeners"))?,S("forEach"),&[c.func(v_callback_1381,false,Some(this),&[v_report_1362])])?;
}}
if c.truth({let left=B(c.eq(c.get(c.val(v_report_1362),D(0.0))?,c.get(this,S("deviceIndex"))?));if c.truth(left){B(c.eq(c.get(c.val(v_report_1362),D(1.0))?,c.get(this,S("reprogControlsFeatureIndex"))?))}else{left}}){{

if c.truth({let left=B(c.eq(c.get(c.val(v_report_1362),D(2.0))?,c.get(c.load("m_logitech_controls",super::m_logitech_controls::init,"LOGITECH_REPROG_EVENT")?,S("divertedButtons"))?));if c.truth(left){B(c.cmp(c.get(c.get(this,S("divertedButtonsListeners"))?,S("size"))?,D(0.0))>0.0)}else{left}}){{
let v_pressed_1383=c.slot(U);
c.assign(v_pressed_1383,c.call(c.load("m_logitech_controls",super::m_logitech_controls::init,"decodeDivertedButtonsEvent")?,U,&[c.method(c.val(v_report_1362),S("slice"),&[D(3.0)])?])?);
let _=c.method(c.get(this,S("divertedButtonsListeners"))?,S("forEach"),&[c.func(v_callback_1384,false,Some(this),&[v_pressed_1383])])?;
}}else{if c.truth({let left=B(c.eq(c.get(c.val(v_report_1362),D(2.0))?,c.get(c.load("m_logitech_controls",super::m_logitech_controls::init,"LOGITECH_REPROG_EVENT")?,S("divertedRawXy"))?));if c.truth(left){B(c.cmp(c.get(c.get(this,S("divertedRawXyListeners"))?,S("size"))?,D(0.0))>0.0)}else{left}}){{
let v_delta_1386=c.slot(U);
c.assign(v_delta_1386,c.call(c.load("m_logitech_controls",super::m_logitech_controls::init,"decodeDivertedRawXyEvent")?,U,&[c.method(c.val(v_report_1362),S("slice"),&[D(3.0)])?])?);
if c.truth(c.val(v_delta_1386)){let _=c.method(c.get(this,S("divertedRawXyListeners"))?,S("forEach"),&[c.func(v_callback_1387,false,Some(this),&[v_delta_1386])])?;}
}}}
}}
if c.truth({let left={let left=B(c.eq(c.get(c.val(v_report_1362),D(0.0))?,c.get(this,S("deviceIndex"))?));if c.truth(left){B(c.eq(c.get(c.val(v_report_1362),D(1.0))?,c.get(this,S("onboardProfilesFeatureIndex"))?))}else{left}};if c.truth(left){B(c.eq(c.get(c.val(v_report_1362),D(2.0))?,D(16.0)))}else{left}}){{

let _=c.method(c.get(this,S("dpiStageListeners"))?,S("forEach"),&[c.func(v_callback_1389,false,Some(this),&[v_report_1362])])?;
}}
store(&v_matchingIndex_1365,c.method(c.get(this,S("waiters"))?,S("findIndex"),&[c.func(v_callback_1391,false,Some(this),&[v_report_1362])])?);
if c.truth(B(c.cmp(v_matchingIndex_1365.get(),D(0.0))>=0.0)){{

let _=c.method(c.get(c.method(c.get(this,S("waiters"))?,S("splice"),&[v_matchingIndex_1365.get(),D(1.0)])?,D(0.0))?,S("resolve"),&[c.val(v_report_1362)])?;
return Ok(U);
}}
if c.truth({let left=B(c.eq(c.get(c.val(v_report_1362),D(0.0))?,c.get(this,S("deviceIndex"))?));if c.truth(left){{let left=B(c.eq(c.get(c.val(v_report_1362),D(1.0))?,D(143.0)));if !c.truth(left){B(c.eq(c.get(c.val(v_report_1362),D(1.0))?,D(255.0)))}else{left}}}else{left}}){{
let v_failedIndex_1393=Cell::new(U);
store(&v_failedIndex_1393,c.method(c.get(this,S("waiters"))?,S("findIndex"),&[c.func(v_callback_1394,false,Some(this),&[v_report_1362])])?);
if c.truth(B(c.cmp(v_failedIndex_1393.get(),D(0.0))>=0.0)){{
let v_waiter_1396=Cell::new(U);
let v_failure_1397=Cell::new(U);
let v_feature_1398=Cell::new(U);
let v_functionId_1399=Cell::new(U);
let v_v_1400=c.method(c.get(this,S("waiters"))?,S("splice"),&[v_failedIndex_1393.get(),D(1.0)])?;store(&v_waiter_1396,c.get(v_v_1400,D(0.0))?);
store(&v_failure_1397,{if c.truth(B(c.eq(c.get(c.val(v_report_1362),D(1.0))?,D(143.0)))){c.call(c.load("m_logitech_index",super::m_logitech_index::init,"hidpp10ErrorMessage")?,U,&[{let left=c.get(c.val(v_report_1362),D(4.0))?;if left.nil(){D(0.0)}else{left}}])?}else{c.call(c.load("m_logitech_index",super::m_logitech_index::init,"hidppErrorMessage")?,U,&[{let left=c.get(c.val(v_report_1362),D(4.0))?;if left.nil(){D(0.0)}else{left}}])?}});
store(&v_feature_1398,c.method(c.method(c.get(v_waiter_1396.get(),S("featureIndex"))?,S("toString"),&[D(16.0)])?,S("padStart"),&[D(2.0),S("0")])?);
store(&v_functionId_1399,c.method(c.method(D((c.int(c.get(v_waiter_1396.get(),S("address"))?)&c.int(D(240.0)))as f64),S("toString"),&[D(16.0)])?,S("padStart"),&[D(2.0),S("0")])?);
let _=c.method(v_waiter_1396.get(),S("reject"),&[c.new_(c.global("Error"),&[c.concat(&[S(""),v_failure_1397.get(),S(" (feature 0x"),v_feature_1398.get(),S(", function 0x"),v_functionId_1399.get(),S(")")])])?])?;
}}
return Ok(U);
}}
}
Ok(U)
}
// LogitechHidppClient_fields @ 0
fn v_LogitechHidppClient_fields_1359(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

let _={let obj=this;let key=S("receiver");c.set(obj,key,U)?};
let _={let obj=this;let key=S("dpiOptionsCache");c.set(obj,key,Null)?};
let _={let obj=this;let key=S("dpiFeatureResolved");c.set(obj,key,Null)?};
let _={let obj=this;let key=S("rateFeatureResolved");c.set(obj,key,Null)?};
let _={let obj=this;let key=S("reportRateFeatureIndex");c.set(obj,key,Null)?};
let _={let obj=this;let key=S("analogButtonsFeatureIndex");c.set(obj,key,Null)?};
let _={let obj=this;let key=S("analogPressListeners");c.set(obj,key,c.new_(c.global("Set"),&[])?)?};
let _={let obj=this;let key=S("buttonListenerFeatureIndex");c.set(obj,key,Null)?};
let _={let obj=this;let key=S("buttonChangeListeners");c.set(obj,key,c.new_(c.global("Set"),&[])?)?};
let _={let obj=this;let key=S("reprogControlsFeatureIndex");c.set(obj,key,Null)?};
let _={let obj=this;let key=S("divertedButtonsListeners");c.set(obj,key,c.new_(c.global("Set"),&[])?)?};
let _={let obj=this;let key=S("divertedRawXyListeners");c.set(obj,key,c.new_(c.global("Set"),&[])?)?};
let _={let obj=this;let key=S("onboardProfilesFeatureIndex");c.set(obj,key,Null)?};
let _={let obj=this;let key=S("dpiStageListeners");c.set(obj,key,c.new_(c.global("Set"),&[])?)?};
let _={let obj=this;let key=S("supportedPollingRatesCache");c.set(obj,key,Null)?};
let _={let obj=this;let key=S("livePollingRateHz");c.set(obj,key,Null)?};
let _={let obj=this;let key=S("resolvedDeviceIndex");c.set(obj,key,Null)?};
let _={let obj=this;let key=S("profileFormatId");c.set(obj,key,Null)?};
let _={let obj=this;let key=S("wiredConnection");c.set(obj,key,B(false))?};
let _={let obj=this;let key=S("linkIdentityRead");c.set(obj,key,B(false))?};
let _={let obj=this;let key=S("usbTransportId");c.set(obj,key,Null)?};
let _={let obj=this;let key=S("lodCapabilities");c.set(obj,key,c.call(c.load("m_drivers_logitech_onboard_profiles",super::m_drivers_logitech_onboard_profiles::init,"capabilitiesForFormat")?,U,&[Null])?)?};
let _={let obj=this;let key=S("supportedLods");c.set(obj,key,c.list(&[S("Medium"),S("High")]))?};
let _={let obj=this;let key=S("rgbZone");c.set(obj,key,Null)?};
let _={let obj=this;let key=S("colorLedZones");c.set(obj,key,c.list(&[]))?};
let _={let obj=this;let key=S("rgbLighting");c.set(obj,key,Null)?};
let _={let obj=this;let key=S("rgbClaimed");c.set(obj,key,B(false))?};
let _={let obj=this;let key=S("rgbOriginalMode");c.set(obj,key,S("Unknown"))?};
let _={let obj=this;let key=S("rateChangeWaiters");c.set(obj,key,c.list(&[]))?};
let _={let obj=this;let key=S("ioDevice");c.set(obj,key,Null)?};
let _={let obj=this;let key=S("listeningDevices");c.set(obj,key,c.new_(c.global("Set"),&[])?)?};
let _={let obj=this;let key=S("onInputReport");c.set(obj,key,c.func(v_callback_1360,false,Some(this),&[]))?};
let _={let obj=this;let key=S("waiters");c.set(obj,key,c.list(&[]))?};
let _={let obj=this;let key=S("registerWaiters");c.set(obj,key,c.list(&[]))?};
let _={let obj=this;let key=S("device");c.set(obj,key,U)?};
let _={let obj=this;let key=S("hostStateCache");c.set(obj,key,U)?};
let _={let obj=this;let key=S("controlInfoCache");c.set(obj,key,U)?};
let _={let obj=this;let key=S("friendlyNameCache");c.set(obj,key,U)?};
let _={let obj=this;let key=S("wheelCapabilityCache");c.set(obj,key,U)?};
}
Ok(U)
}
