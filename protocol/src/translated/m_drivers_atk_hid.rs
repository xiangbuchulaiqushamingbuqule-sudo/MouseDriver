// Native Rust port of @openmouse/protocol 0.92.0. AGPL-3.0-or-later. See tools/translate.mjs.
// drivers/atk/hid.js
use crate::*;
pub(super) fn init(c:&Ctx)->R{
let this=U;
c.define("m_drivers_atk_hid","copyDataView",c.func(v_copyDataView_1,false,None,&[]));
c.define("m_drivers_atk_hid","batteryState",c.func(v_batteryState_3,false,None,&[]));
c.define("m_drivers_atk_hid","delay",c.func(v_delay_5,false,None,&[]));
c.define("m_drivers_atk_hid","parseHexColor",c.func(v_parseHexColor_9,false,None,&[]));
c.define("m_drivers_atk_hid","packRgb",c.func(v_packRgb_13,false,None,&[]));
c.define("m_drivers_atk_hid","unpackRgb",c.func(v_unpackRgb_17,false,None,&[]));
c.define("m_drivers_atk_hid","BATTERY_COMMAND",D(4.0));
c.define("m_drivers_atk_hid","VERSION_COMMAND",D(18.0));
c.define("m_drivers_atk_hid","CIDMID_COMMAND",D(16.0));
c.define("m_drivers_atk_hid","SET_LONG_RANGE_COMMAND",D(22.0));
c.define("m_drivers_atk_hid","GET_LONG_RANGE_COMMAND",D(23.0));
c.define("m_drivers_atk_hid","FRAME_LENGTH",D(16.0));
c.define("m_drivers_atk_hid","DATA_OFFSET",D(5.0));
c.define("m_drivers_atk_hid","MAX_DATA_LENGTH",D(10.0));
c.define("m_drivers_atk_hid","REPLY_TIMEOUT_MS",D(500.0));
c.define("m_drivers_atk_hid","WRITE_SETTLE_MS",D(10.0));
c.define("m_drivers_atk_hid","READBACK_ATTEMPTS",D(6.0));
c.define("m_drivers_atk_hid","READBACK_RETRY_DELAY_MS",D(150.0));
c.define("m_drivers_atk_hid","R1_LIVE_WRITE_SETTLE_MS",D(250.0));
c.define("m_drivers_atk_hid","R1_PROFILE_SWITCH_SETTLE_MS",D(100.0));
c.define("m_drivers_atk_hid","MAX_IDENTIFY_ATTEMPTS",D(3.0));
c.define("m_drivers_atk_hid","VXE_R1_RECEIVER_PID",D(4229.0));
c.define("m_drivers_atk_hid","VXE_R1_PRO_MAX_RECEIVER_PID",D(62858.0));
c.define("m_drivers_atk_hid","VXE_R1_PRO_MAX_MOUSE_PID",D(62860.0));
c.define("m_drivers_atk_hid","VXE_R1_COMPX_RECEIVER_PID",D(62862.0));
c.define("m_drivers_atk_hid","VXE_R1_COMPX_MOUSE_PID",D(62863.0));
c.define("m_drivers_atk_hid","NEARLINK_RECEIVER_PIDS",c.new_(c.global("Set"),&[c.list(&[D(4297.0),D(4927.0)])])?);
c.define("m_drivers_atk_hid","ATK_RECEIVER_PIDS",c.new_(c.global("Set"),&[c.list(&{let mut v_v_21=Vec::new();v_v_21.push(c.load("m_drivers_atk_hid",super::m_drivers_atk_hid::init,"VXE_R1_RECEIVER_PID")?);v_v_21.push(D(4160.0));v_v_21.extend(c.items(c.load("m_drivers_atk_hid",super::m_drivers_atk_hid::init,"NEARLINK_RECEIVER_PIDS")?)?);v_v_21})])?);
c.define("m_drivers_atk_hid","R1_SETTINGS_LENGTH",D(4.0));
c.define("m_drivers_atk_hid","REGISTER",c.literal("{\"system\":0,\"liftOffDistance\":10,\"dpiBase\":12,\"paw3955DpiBase\":6912,\"dpiColorBase\":44,\"dpiLighting\":76,\"advanced\":169,\"angle\":189,\"sensorPerformance\":181}")?);
c.define("m_drivers_atk_hid","SYSTEM_LENGTH",D(6.0));
c.define("m_drivers_atk_hid","R1_SYSTEM_ROW_LENGTH",D(10.0));
c.define("m_drivers_atk_hid","ADVANCED_LENGTH",D(10.0));
c.define("m_drivers_atk_hid","ANGLE_LENGTH",D(4.0));
c.define("m_drivers_atk_hid","DPI_STAGE_LENGTH",D(4.0));
c.define("m_drivers_atk_hid","MAX_DPI_STAGES",D(6.0));
c.define("m_drivers_atk_hid","R1_MAX_DPI_STAGES",D(8.0));
c.define("m_drivers_atk_hid","DPI_MIN",D(50.0));
c.define("m_drivers_atk_hid","DPI_MAX",D(42000.0));
c.define("m_drivers_atk_hid","DEBOUNCE_MAX_MS",D(15.0));
c.define("m_drivers_atk_hid","R1_DEBOUNCE_MAX_MS",D(20.0));
c.define("m_drivers_atk_hid","SLEEP_STEP_SECONDS",D(10.0));
c.define("m_drivers_atk_hid","SLEEP_SECONDS",c.list(&[D(30.0),D(60.0),D(120.0),D(300.0),D(600.0),D(1800.0)]));
c.define("m_drivers_atk_hid","R1_SLEEP_SECONDS",c.list(&[D(30.0),D(60.0),D(120.0),D(180.0),D(300.0),D(1200.0),D(1500.0),D(1800.0)]));
c.define("m_drivers_atk_hid","R1_DEBOUNCE_MILLISECONDS",c.list(&[D(0.0),D(1.0),D(2.0),D(4.0),D(8.0),D(15.0),D(20.0)]));
c.define("m_drivers_atk_hid","R1_SENSOR_PERFORMANCE_LENGTH",D(6.0));
c.define("m_drivers_atk_hid","R1_DPI_LIGHTING_LENGTH",D(8.0));
c.define("m_drivers_atk_hid","R1_DPI_COLOR_GROUP_LENGTH",D(8.0));
c.define("m_drivers_atk_hid","R1_DPI_BRIGHTNESS",c.list(&[D(16.0),D(128.0),D(255.0)]));
c.define("m_drivers_atk_hid","R1_DPI_SPEED",c.list(&[D(1.0),D(3.0),D(5.0)]));
c.define("m_drivers_atk_hid","POLLING_RATES",c.list(&[c.list(&[D(8.0),D(125.0)]),c.list(&[D(4.0),D(250.0)]),c.list(&[D(2.0),D(500.0)]),c.list(&[D(1.0),D(1000.0)]),c.list(&[D(16.0),D(2000.0)]),c.list(&[D(32.0),D(4000.0)]),c.list(&[D(64.0),D(8000.0)])]));
c.define("m_drivers_atk_hid","LIFT_OFF_CODES",c.list(&[c.list(&[D(1.0),S("Low")]),c.list(&[D(4.0),S("Medium")]),c.list(&[D(11.0),S("High")])]));
c.define("m_drivers_atk_hid","R1_LIFT_OFF_CODES",c.list(&[c.list(&[D(1.0),S("Low")]),c.list(&[D(2.0),S("High")])]));
c.define("m_drivers_atk_hid","X1_LIFT_OFF_CODES",c.list(&[c.list(&[D(3.0),S("Low")]),c.list(&[D(1.0),S("Medium")]),c.list(&[D(2.0),S("High")])]));
c.define("m_drivers_atk_hid","AtkHidClient",{let class=c.class("AtkHidClient",U,c.func(v_AtkHidClient_fields_923,false,None,&[]),c.func(v_AtkHidClient_constructor_22,false,None,&[]),&[(true,false,"isSupported",c.func(v_AtkHidClient_isSupported_24,false,None,&[])),
(false,false,"open",c.func(v_AtkHidClient_open_29,true,None,&[])),
(false,false,"close",c.func(v_AtkHidClient_close_30,true,None,&[])),
(false,false,"startNotifications",c.func(v_AtkHidClient_startNotifications_31,true,None,&[])),
(false,false,"displayName",c.func(v_AtkHidClient_displayName_32,false,None,&[])),
(false,false,"deviceBrand",c.func(v_AtkHidClient_deviceBrand_36,false,None,&[])),
(false,false,"isWireless",c.func(v_AtkHidClient_isWireless_39,false,None,&[])),
(false,false,"receiverDetail",c.func(v_AtkHidClient_receiverDetail_40,false,None,&[])),
(false,false,"isR1",c.func(v_AtkHidClient_isR1_42,false,None,&[])),
(false,false,"maxDpi",c.func(v_AtkHidClient_maxDpi_44,false,None,&[])),
(false,false,"isX1ProMax",c.func(v_AtkHidClient_isX1ProMax_46,false,None,&[])),
(false,false,"isA9PlusNearlink",c.func(v_AtkHidClient_isA9PlusNearlink_47,false,None,&[])),
(false,false,"usesR1LiftOffCodes",c.func(v_AtkHidClient_usesR1LiftOffCodes_48,false,None,&[])),
(false,false,"usesAdvancedStraightLine",c.func(v_AtkHidClient_usesAdvancedStraightLine_49,false,None,&[])),
(false,false,"isA9Ultimate",c.func(v_AtkHidClient_isA9Ultimate_50,false,None,&[])),
(false,false,"usesA9UltimateReceiverTelemetry",c.func(v_AtkHidClient_usesA9UltimateReceiverTelemetry_51,false,None,&[])),
(false,false,"supportsDongleLight",c.func(v_AtkHidClient_supportsDongleLight_52,false,None,&[])),
(false,false,"readA9DongleLight",c.func(v_AtkHidClient_readA9DongleLight_53,true,None,&[])),
(false,false,"sharesR1Settings",c.func(v_AtkHidClient_sharesR1Settings_55,false,None,&[])),
(false,false,"getSleepOptions",c.func(v_AtkHidClient_getSleepOptions_56,false,None,&[])),
(false,false,"getDebounceMaxMs",c.func(v_AtkHidClient_getDebounceMaxMs_57,false,None,&[])),
(false,false,"getDebounceOptions",c.func(v_AtkHidClient_getDebounceOptions_58,false,None,&[])),
(false,false,"getSupportedPollingRates",c.func(v_AtkHidClient_getSupportedPollingRates_63,false,None,&[])),
(false,false,"transportPollingRates",c.func(v_AtkHidClient_transportPollingRates_68,false,None,&[])),
(false,false,"getDpiOptions",c.func(v_AtkHidClient_getDpiOptions_83,false,None,&[])),
(false,false,"readStatus",c.func(v_AtkHidClient_readStatus_92,true,None,&[])),
(false,false,"readR1StoredConfiguration",c.func(v_AtkHidClient_readR1StoredConfiguration_154,true,None,&[])),
(false,false,"setR1ButtonAssignment",c.func(v_AtkHidClient_setR1ButtonAssignment_165,true,None,&[])),
(false,false,"setR1ButtonMacroBinding",c.func(v_AtkHidClient_setR1ButtonMacroBinding_172,true,None,&[])),
(false,false,"setR1ButtonMacro",c.func(v_AtkHidClient_setR1ButtonMacro_178,true,None,&[])),
(false,false,"clearR1ButtonMacro",c.func(v_AtkHidClient_clearR1ButtonMacro_189,true,None,&[])),
(false,false,"readR1ButtonMacro",c.func(v_AtkHidClient_readR1ButtonMacro_191,true,None,&[])),
(false,false,"writeR1MacroTable",c.func(v_AtkHidClient_writeR1MacroTable_208,true,None,&[])),
(false,false,"writeR1MacroTableUnqueued",c.func(v_AtkHidClient_writeR1MacroTableUnqueued_212,true,None,&[])),
(false,false,"restoreR1MacroTableUnqueued",c.func(v_AtkHidClient_restoreR1MacroTableUnqueued_218,true,None,&[])),
(false,false,"readR1MacroBytesUnqueued",c.func(v_AtkHidClient_readR1MacroBytesUnqueued_226,true,None,&[])),
(false,false,"writeR1MacroBytesUnqueued",c.func(v_AtkHidClient_writeR1MacroBytesUnqueued_234,true,None,&[])),
(false,false,"verifyR1MacroPayloadUnqueued",c.func(v_AtkHidClient_verifyR1MacroPayloadUnqueued_239,true,None,&[])),
(false,false,"writeR1ButtonRecord",c.func(v_AtkHidClient_writeR1ButtonRecord_251,true,None,&[])),
(false,false,"writeR1ButtonRecordUnqueued",c.func(v_AtkHidClient_writeR1ButtonRecordUnqueued_255,true,None,&[])),
(false,false,"assertR1KeepsLeftClickUnqueued",c.func(v_AtkHidClient_assertR1KeepsLeftClickUnqueued_279,true,None,&[])),
(false,false,"restoreR1ButtonRowIfUnchangedUnqueued",c.func(v_AtkHidClient_restoreR1ButtonRowIfUnchangedUnqueued_294,true,None,&[])),
(false,false,"restoreR1ButtonRowUnqueued",c.func(v_AtkHidClient_restoreR1ButtonRowUnqueued_305,true,None,&[])),
(false,false,"sendA9SetProfile",c.func(v_AtkHidClient_sendA9SetProfile_313,true,None,&[])),
(false,false,"commitA9Settings",c.func(v_AtkHidClient_commitA9Settings_318,true,None,&[])),
(false,false,"setR1ActiveProfile",c.func(v_AtkHidClient_setR1ActiveProfile_332,true,None,&[])),
(false,false,"readR1ReceiverInfo",c.func(v_AtkHidClient_readR1ReceiverInfo_346,true,None,&[])),
(false,false,"startR1ReceiverPairing",c.func(v_AtkHidClient_startR1ReceiverPairing_360,true,None,&[])),
(false,false,"setPollingRate",c.func(v_AtkHidClient_setPollingRate_365,true,None,&[])),
(false,false,"setDpi",c.func(v_AtkHidClient_setDpi_385,true,None,&[])),
(false,false,"setDpiStageCount",c.func(v_AtkHidClient_setDpiStageCount_396,true,None,&[])),
(false,false,"setActiveDpiStage",c.func(v_AtkHidClient_setActiveDpiStage_421,true,None,&[])),
(false,false,"setDpiStageValue",c.func(v_AtkHidClient_setDpiStageValue_437,true,None,&[])),
(false,false,"setDpiStageColor",c.func(v_AtkHidClient_setDpiStageColor_452,true,None,&[])),
(false,false,"setPerformanceMode",c.func(v_AtkHidClient_setPerformanceMode_465,true,None,&[])),
(false,false,"setLongRangeMode",c.func(v_AtkHidClient_setLongRangeMode_473,true,None,&[])),
(false,false,"isF1Ultimate",c.func(v_AtkHidClient_isF1Ultimate_488,false,None,&[])),
(false,false,"readF1Extras",c.func(v_AtkHidClient_readF1Extras_489,true,None,&[])),
(false,false,"setAtkSensorMode",c.func(v_AtkHidClient_setAtkSensorMode_494,true,None,&[])),
(false,false,"setAntiMistouchMs",c.func(v_AtkHidClient_setAntiMistouchMs_503,true,None,&[])),
(false,false,"readDongleLight",c.func(v_AtkHidClient_readDongleLight_513,true,None,&[])),
(false,false,"readBackUntil",c.func(v_AtkHidClient_readBackUntil_517,true,None,&[])),
(false,false,"setDongleLight",c.func(v_AtkHidClient_setDongleLight_527,true,None,&[])),
(false,false,"setDpiLighting",c.func(v_AtkHidClient_setDpiLighting_535,true,None,&[])),
(false,false,"setLiftOffDistance",c.func(v_AtkHidClient_setLiftOffDistance_564,true,None,&[])),
(false,false,"setLiftOffScale",c.func(v_AtkHidClient_setLiftOffScale_572,true,None,&[])),
(false,false,"setMotionSync",c.func(v_AtkHidClient_setMotionSync_575,true,None,&[])),
(false,false,"setRippleControl",c.func(v_AtkHidClient_setRippleControl_578,true,None,&[])),
(false,false,"setAngleSnapping",c.func(v_AtkHidClient_setAngleSnapping_581,true,None,&[])),
(false,false,"setAngleTuning",c.func(v_AtkHidClient_setAngleTuning_588,true,None,&[])),
(false,false,"decodeA9Angle",c.func(v_AtkHidClient_decodeA9Angle_593,false,None,&[])),
(false,false,"setDebounceTime",c.func(v_AtkHidClient_setDebounceTime_598,true,None,&[])),
(false,false,"setSleepTimeout",c.func(v_AtkHidClient_setSleepTimeout_602,true,None,&[])),
(false,false,"setAdvancedFlag",c.func(v_AtkHidClient_setAdvancedFlag_608,true,None,&[])),
(false,false,"writeAdvanced",c.func(v_AtkHidClient_writeAdvanced_614,true,None,&[])),
(false,false,"writeR1ProMaxReceiverDpiColorGroup",c.func(v_AtkHidClient_writeR1ProMaxReceiverDpiColorGroup_620,true,None,&[])),
(false,false,"writeR1ProMaxReceiverDpiLighting",c.func(v_AtkHidClient_writeR1ProMaxReceiverDpiLighting_630,true,None,&[])),
(false,false,"readR1DpiColors",c.func(v_AtkHidClient_readR1DpiColors_640,true,None,&[])),
(false,false,"readR1Extras",c.func(v_AtkHidClient_readR1Extras_649,true,None,&[])),
(false,false,"readA9Extras",c.func(v_AtkHidClient_readA9Extras_656,true,None,&[])),
(false,false,"readPerformanceMode",c.func(v_AtkHidClient_readPerformanceMode_660,true,None,&[])),
(false,false,"decodeR1DpiLighting",c.func(v_AtkHidClient_decodeR1DpiLighting_664,false,None,&[])),
(false,false,"readLongRangeMode",c.func(v_AtkHidClient_readLongRangeMode_675,true,None,&[])),
(false,false,"writeR1ProMaxReceiverPerformanceBlock",c.func(v_AtkHidClient_writeR1ProMaxReceiverPerformanceBlock_679,true,None,&[])),
(false,false,"writePerformanceBlock",c.func(v_AtkHidClient_writePerformanceBlock_690,true,None,&[])),
(false,false,"dpiAddress",c.func(v_AtkHidClient_dpiAddress_693,false,None,&[])),
(false,false,"readDpiStage",c.func(v_AtkHidClient_readDpiStage_696,true,None,&[])),
(false,false,"stageIndex",c.func(v_AtkHidClient_stageIndex_705,false,None,&[])),
(false,false,"stageCount",c.func(v_AtkHidClient_stageCount_708,false,None,&[])),
(false,false,"decodePollingRate",c.func(v_AtkHidClient_decodePollingRate_711,false,None,&[])),
(false,false,"decodeLiftOffDistance",c.func(v_AtkHidClient_decodeLiftOffDistance_717,false,None,&[])),
(false,false,"supportsLiftOffScale",c.func(v_AtkHidClient_supportsLiftOffScale_728,false,None,&[])),
(false,false,"liftOffScale",c.func(v_AtkHidClient_liftOffScale_730,false,None,&[])),
(false,false,"decodeAngle",c.func(v_AtkHidClient_decodeAngle_733,false,None,&[])),
(false,false,"readPollingRate",c.func(v_AtkHidClient_readPollingRate_735,true,None,&[])),
(false,false,"usesAtk1kReceiver",c.func(v_AtkHidClient_usesAtk1kReceiver_746,false,None,&[])),
(false,false,"usesNearlinkLink",c.func(v_AtkHidClient_usesNearlinkLink_747,false,None,&[])),
(false,false,"setR1PollingRate",c.func(v_AtkHidClient_setR1PollingRate_748,true,None,&[])),
(false,false,"setR1LiftOffDistance",c.func(v_AtkHidClient_setR1LiftOffDistance_752,true,None,&[])),
(false,false,"setR1DebounceTime",c.func(v_AtkHidClient_setR1DebounceTime_758,true,None,&[])),
(false,false,"setR1AngleSnapping",c.func(v_AtkHidClient_setR1AngleSnapping_760,true,None,&[])),
(false,false,"patch",c.func(v_AtkHidClient_patch_762,false,None,&[])),
(false,false,"hasValidChecksum",c.func(v_AtkHidClient_hasValidChecksum_765,false,None,&[])),
(false,false,"readR1CurrentProfile",c.func(v_AtkHidClient_readR1CurrentProfile_768,true,None,&[])),
(false,false,"readR1CurrentProfileUnqueued",c.func(v_AtkHidClient_readR1CurrentProfileUnqueued_770,true,None,&[])),
(false,false,"identify",c.func(v_AtkHidClient_identify_775,true,None,&[])),
(false,false,"productForCidMid",c.func(v_AtkHidClient_productForCidMid_780,false,None,&[])),
(false,false,"resolveCatalog",c.func(v_AtkHidClient_resolveCatalog_783,false,None,&[])),
(false,false,"catalogEntry",c.func(v_AtkHidClient_catalogEntry_784,false,None,&[])),
(false,false,"features",c.func(v_AtkHidClient_features_785,false,None,&[])),
(false,false,"sensorKey",c.func(v_AtkHidClient_sensorKey_787,false,None,&[])),
(false,false,"usesSharedR1Transport",c.func(v_AtkHidClient_usesSharedR1Transport_789,false,None,&[])),
(false,false,"usesR1LiveSettings",c.func(v_AtkHidClient_usesR1LiveSettings_790,false,None,&[])),
(false,false,"usesR1SystemRowPolling",c.func(v_AtkHidClient_usesR1SystemRowPolling_791,false,None,&[])),
(false,false,"usesR1CompxReceiver",c.func(v_AtkHidClient_usesR1CompxReceiver_792,false,None,&[])),
(false,false,"isR1ProMax",c.func(v_AtkHidClient_isR1ProMax_793,false,None,&[])),
(false,false,"isR1Pro",c.func(v_AtkHidClient_isR1Pro_794,false,None,&[])),
(false,false,"usesVerifiedR1ProMaxReceiverTransport",c.func(v_AtkHidClient_usesVerifiedR1ProMaxReceiverTransport_795,false,None,&[])),
(false,false,"usesR1ProMaxUiTransport",c.func(v_AtkHidClient_usesR1ProMaxUiTransport_796,false,None,&[])),
(false,false,"usesVerifiedR1WiredTransport",c.func(v_AtkHidClient_usesVerifiedR1WiredTransport_797,false,None,&[])),
(false,false,"refusesR1EepromWrites",c.func(v_AtkHidClient_refusesR1EepromWrites_798,false,None,&[])),
(false,false,"readFirmware",c.func(v_AtkHidClient_readFirmware_799,true,None,&[])),
(false,false,"readBattery",c.func(v_AtkHidClient_readBattery_808,true,None,&[])),
(false,false,"read",c.func(v_AtkHidClient_read_815,true,None,&[])),
(false,false,"readUnqueued",c.func(v_AtkHidClient_readUnqueued_819,true,None,&[])),
(false,false,"write",c.func(v_AtkHidClient_write_825,true,None,&[])),
(false,false,"writeUnqueued",c.func(v_AtkHidClient_writeUnqueued_829,true,None,&[])),
(false,false,"writeR1ProMaxReceiverAdvanced",c.func(v_AtkHidClient_writeR1ProMaxReceiverAdvanced_834,true,None,&[])),
(false,false,"writeR1ProMaxReceiverLiftOffDistance",c.func(v_AtkHidClient_writeR1ProMaxReceiverLiftOffDistance_848,true,None,&[])),
(false,false,"writeR1ProMaxReceiverDpiStage",c.func(v_AtkHidClient_writeR1ProMaxReceiverDpiStage_859,true,None,&[])),
(false,false,"writeR1GroupDpiStage",c.func(v_AtkHidClient_writeR1GroupDpiStage_874,true,None,&[])),
(false,false,"writeR1ProMaxReceiverSystemUnqueued",c.func(v_AtkHidClient_writeR1ProMaxReceiverSystemUnqueued_883,true,None,&[])),
(false,false,"send",c.func(v_AtkHidClient_send_892,true,None,&[])),
(false,false,"exchange",c.func(v_AtkHidClient_exchange_895,true,None,&[])),
(false,false,"exchangeUnqueued",c.func(v_AtkHidClient_exchangeUnqueued_899,true,None,&[])),
(false,false,"run",c.func(v_AtkHidClient_run_915,true,None,&[])),
(false,false,"inRowTransaction",c.func(v_AtkHidClient_inRowTransaction_919,true,None,&[]))]);class});
Ok(U)
}
// copyDataView @ 2564
fn v_copyDataView_1(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_view_2=Cell::new(U);
store(&v_view_2,arg(args,0));
{

return Ok(c.new_(c.global("Uint8Array"),&[c.method(c.get(v_view_2.get(),S("buffer"))?,S("slice"),&[c.get(v_view_2.get(),S("byteOffset"))?,c.add(c.get(v_view_2.get(),S("byteOffset"))?,c.get(v_view_2.get(),S("byteLength"))?)])?])?);
}
Ok(U)
}
// batteryState @ 2567
fn v_batteryState_3(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_battery_4=Cell::new(U);
store(&v_battery_4,arg(args,0));
{

if c.truth({let left=B(!c.truth(v_battery_4.get()));if !c.truth(left){B(c.eq(c.get(v_battery_4.get(),S("charging"))?,Null))}else{left}}){return Ok(S("Unknown"));}
return Ok({if c.truth(c.get(v_battery_4.get(),S("charging"))?){S("Charging")}else{S("Discharging")}});
}
Ok(U)
}
// callback @ 2573
fn v_callback_7(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_milliseconds_6=caps[0];
let v_resolve_8=Cell::new(U);
store(&v_resolve_8,arg(args,0));
Ok(c.call(c.global("setTimeout"),U,&[v_resolve_8.get(),c.val(v_milliseconds_6)])?)
}
// delay @ 2572
fn v_delay_5(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_milliseconds_6=c.slot(U);
c.assign(v_milliseconds_6,arg(args,0));
{

return Ok(c.new_(c.global("Promise"),&[c.func(v_callback_7,false,Some(this),&[v_milliseconds_6])])?);
}
Ok(U)
}
// parseHexColor @ 2575
fn v_parseHexColor_9(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_color_10=Cell::new(U);
store(&v_color_10,arg(args,0));
{
let v_match_11=Cell::new(U);
let v_value_12=Cell::new(U);
store(&v_match_11,c.method(c.pattern("^#([0-9a-f]{6})$","i"),S("exec"),&[v_color_10.get()])?);
if c.truth(B(!c.truth(v_match_11.get()))){return Ok(Null);}
store(&v_value_12,c.method(c.global("Number"),S("parseInt"),&[c.get(v_match_11.get(),D(1.0))?,D(16.0)])?);
return Ok(c.list(&[D((c.int(D((c.int(v_value_12.get())>>(c.int(D(16.0))&31))as f64))&c.int(D(255.0)))as f64),D((c.int(D((c.int(v_value_12.get())>>(c.int(D(8.0))&31))as f64))&c.int(D(255.0)))as f64),D((c.int(v_value_12.get())&c.int(D(255.0)))as f64)]));
}
Ok(U)
}
// packRgb @ 2582
fn v_packRgb_13(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_rgb_14=Cell::new(U);
store(&v_rgb_14,arg(args,0));
{
let v_sum_15=Cell::new(U);
store(&v_sum_15,D((c.int(c.add(c.add(c.get(v_rgb_14.get(),D(0.0))?,c.get(v_rgb_14.get(),D(1.0))?),c.get(v_rgb_14.get(),D(2.0))?))&c.int(D(255.0)))as f64));
return Ok(c.list(&{let mut v_v_16=Vec::new();v_v_16.extend(c.items(v_rgb_14.get())?);v_v_16.push(D((c.int(D(c.num(D(85.0))-c.num(v_sum_15.get())))&c.int(D(255.0)))as f64));v_v_16}));
}
Ok(U)
}
// callback @ 2589
fn v_callback_19(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_value_20=Cell::new(U);
store(&v_value_20,arg(args,0));
Ok(c.method(c.method(v_value_20.get(),S("toString"),&[D(16.0)])?,S("padStart"),&[D(2.0),S("0")])?)
}
// unpackRgb @ 2586
fn v_unpackRgb_17(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_record_18=Cell::new(U);
store(&v_record_18,arg(args,0));
{

if c.truth({let left=B(c.cmp(c.get(v_record_18.get(),S("length"))?,D(4.0))<0.0);if !c.truth(left){B(!c.eq(D(c.num(c.add(c.add(c.add(c.get(v_record_18.get(),D(0.0))?,c.get(v_record_18.get(),D(1.0))?),c.get(v_record_18.get(),D(2.0))?),c.get(v_record_18.get(),D(3.0))?))%c.num(D(256.0))),D(85.0)))}else{left}}){return Ok(Null);}
return Ok(c.concat(&[S("#"),c.method(c.method(c.list(&[c.get(v_record_18.get(),D(0.0))?,c.get(v_record_18.get(),D(1.0))?,c.get(v_record_18.get(),D(2.0))?]),S("map"),&[c.func(v_callback_19,false,Some(this),&[])])?,S("join"),&[S("")])?,S("")]));
}
Ok(U)
}
// AtkHidClient_constructor @ 125
fn v_AtkHidClient_constructor_22(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_23=Cell::new(U);
store(&v_device_23,arg(args,0));
{

let _={let obj=this;let key=S("device");c.set(obj,key,v_device_23.get())?};
}
Ok(U)
}
// callback @ 136
fn v_callback_27(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_device_25=caps[0];
let v_search_26=caps[1];
let v_collection_28=Cell::new(U);
store(&v_collection_28,arg(args,0));
Ok({let left={let left={let left=B(c.eq(c.get(v_collection_28.get(),S("usagePage"))?,D(65282.0)));if c.truth(left){B(c.eq(c.get(v_collection_28.get(),S("usage"))?,D(2.0)))}else{left}};if !c.truth(left){{let left={let left=B(c.eq(c.get(c.val(v_device_25),S("vendorId"))?,c.get(c.load("m_drivers_vendors",super::m_drivers_vendors::init,"VENDOR_ID")?,S("atk"))?));if c.truth(left){c.method(c.load("m_drivers_atk_products",super::m_drivers_atk_products::init,"ATK_VENDOR_PAGE_PRODUCT_IDS")?,S("includes"),&[c.get(c.val(v_device_25),S("productId"))?])?}else{left}};if c.truth(left){{let left={let left=B(c.eq(c.get(v_collection_28.get(),S("usagePage"))?,D(65284.0)));if c.truth(left){B(c.eq(c.get(v_collection_28.get(),S("usage"))?,D(2.0)))}else{left}};if !c.truth(left){{let left=B(c.eq(c.get(v_collection_28.get(),S("usagePage"))?,D(65285.0)));if c.truth(left){B(c.eq(c.get(v_collection_28.get(),S("usage"))?,D(1.0)))}else{left}}}else{left}}}else{left}}}else{left}};if !c.truth(left){c.method(c.get(v_collection_28.get(),S("children"))?,S("some"),&[c.val(v_search_26)])?}else{left}})
}
// AtkHidClient_isSupported @ 135
fn v_AtkHidClient_isSupported_24(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_25=c.slot(U);
c.assign(v_device_25,arg(args,0));
{
let v_search_26=c.slot(U);
c.assign(v_search_26,c.func(v_callback_27,false,Some(this),&[v_device_25,v_search_26]));
if c.truth(B(!c.truth(c.method(c.get(c.val(v_device_25),S("collections"))?,S("some"),&[c.val(v_search_26)])?))){return Ok(B(false));}
if c.truth(B(c.eq(c.get(c.val(v_device_25),S("vendorId"))?,c.get(c.load("m_drivers_vendors",super::m_drivers_vendors::init,"VENDOR_ID")?,S("atk"))?))){return Ok(B(true));}
return Ok({let left=B(c.eq(c.get(c.val(v_device_25),S("vendorId"))?,c.get(c.load("m_drivers_vendors",super::m_drivers_vendors::init,"VENDOR_ID")?,S("vgn"))?));if c.truth(left){c.method(c.load("m_drivers_atk_products",super::m_drivers_atk_products::init,"ATK_COMPX_PRODUCT_IDS")?,S("includes"),&[c.get(c.val(v_device_25),S("productId"))?])?}else{left}});
}
Ok(U)
}
// AtkHidClient_open @ 147
fn v_AtkHidClient_open_29(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

if c.truth(B(!c.truth(c.get(c.get(this,S("device"))?,S("opened"))?))){let _=c.wait(c.method(c.get(this,S("device"))?,S("open"),&[])?)?;}
}
Ok(U)
}
// AtkHidClient_close @ 151
fn v_AtkHidClient_close_30(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

let _={let obj=this;let key=S("lastStatus");c.set(obj,key,Null)?};
let _={let obj=this;let key=S("product");c.set(obj,key,Null)?};
let _={let obj=this;let key=S("dongleLightCache");c.set(obj,key,Null)?};
let _={let obj=this;let key=S("identified");c.set(obj,key,B(false))?};
let _={let obj=this;let key=S("identifyAttempts");c.set(obj,key,D(0.0))?};
let _={let obj=this;let key=S("cidMid");c.set(obj,key,Null)?};
let _={let obj=this;let key=S("catalog");c.set(obj,key,Null)?};
let _={let obj=this;let key=S("catalogResolved");c.set(obj,key,B(false))?};
let _={let obj=this;let key=S("catalogResolvedFor");c.set(obj,key,Null)?};
if c.truth(c.get(c.get(this,S("device"))?,S("opened"))?){let _=c.wait(c.method(c.get(this,S("device"))?,S("close"),&[])?)?;}
}
Ok(U)
}
// AtkHidClient_startNotifications @ 165
fn v_AtkHidClient_startNotifications_31(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(B(false));
}
Ok(U)
}
// AtkHidClient_displayName @ 168
fn v_AtkHidClient_displayName_32(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_catalog_33=Cell::new(U);
let v_name_34=Cell::new(U);
if c.truth(c.get(this,S("product"))?){return Ok(c.concat(&[S(""),c.get(c.get(this,S("product"))?,S("brand"))?,S(" "),c.get(c.get(this,S("product"))?,S("model"))?,S("")]));}
store(&v_catalog_33,c.method(this,S("catalogEntry"),&[])?);
if c.truth(v_catalog_33.get()){return Ok(c.get(v_catalog_33.get(),S("model"))?);}
store(&v_name_34,'v_opt_35: {{let recv=c.get(c.get(this,S("device"))?,S("productName"))?;if recv.nil(){break 'v_opt_35 U;}c.method(recv,S("trim"),&[])?}});
if c.truth(B(!c.truth(v_name_34.get()))){return Ok(S("ATK"));}
return Ok({if c.truth(c.method(c.pattern("^atk","i"),S("test"),&[v_name_34.get()])?){v_name_34.get()}else{c.concat(&[S("ATK "),v_name_34.get(),S("")])}});
}
Ok(U)
}
// AtkHidClient_deviceBrand @ 180
fn v_AtkHidClient_deviceBrand_36(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok({let left={let left='v_opt_37: {c.get({let optional=c.get(this,S("product"))?;if optional.nil(){break 'v_opt_37 U;}optional},S("brand"))?};if left.nil(){'v_opt_38: {c.get({let optional=c.method(this,S("catalogEntry"),&[])?;if optional.nil(){break 'v_opt_38 U;}optional},S("brand"))?}}else{left}};if left.nil(){{if c.truth(c.method(c.pattern("^vxe\\b","i"),S("test"),&[{let left=c.get(c.get(this,S("device"))?,S("productName"))?;if !c.truth(left){S("")}else{left}}])?){S("VXE")}else{S("ATK")}}}else{left}});
}
Ok(U)
}
// AtkHidClient_isWireless @ 190
fn v_AtkHidClient_isWireless_39(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok({let left={let left={let left=B(c.eq(c.get(c.get(this,S("device"))?,S("vendorId"))?,c.get(c.load("m_drivers_vendors",super::m_drivers_vendors::init,"VENDOR_ID")?,S("atk"))?));if c.truth(left){c.method(c.load("m_drivers_atk_hid",super::m_drivers_atk_hid::init,"ATK_RECEIVER_PIDS")?,S("has"),&[c.get(c.get(this,S("device"))?,S("productId"))?])?}else{left}};if !c.truth(left){{let left=B(c.eq(c.get(c.get(this,S("device"))?,S("vendorId"))?,c.get(c.load("m_drivers_vendors",super::m_drivers_vendors::init,"VENDOR_ID")?,S("vgn"))?));if c.truth(left){{let left=B(c.eq(c.get(c.get(this,S("device"))?,S("productId"))?,c.load("m_drivers_atk_hid",super::m_drivers_atk_hid::init,"VXE_R1_PRO_MAX_RECEIVER_PID")?));if !c.truth(left){B(c.eq(c.get(c.get(this,S("device"))?,S("productId"))?,c.load("m_drivers_atk_hid",super::m_drivers_atk_hid::init,"VXE_R1_COMPX_RECEIVER_PID")?))}else{left}}}else{left}}}else{left}};if !c.truth(left){c.method(c.pattern("receiver|dongle","i"),S("test"),&[{let left=c.get(c.get(this,S("device"))?,S("productName"))?;if !c.truth(left){S("")}else{left}}])?}else{left}});
}
Ok(U)
}
// AtkHidClient_receiverDetail @ 198
fn v_AtkHidClient_receiverDetail_40(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_nearlink_41=Cell::new(U);
store(&v_nearlink_41,{let left={let left=B(c.eq(c.get(c.method(this,S("features"),&[])?,S("isNearlink"))?,B(true)));if !c.truth(left){{let left=B(c.eq(c.get(c.get(this,S("device"))?,S("vendorId"))?,c.get(c.load("m_drivers_vendors",super::m_drivers_vendors::init,"VENDOR_ID")?,S("atk"))?));if c.truth(left){c.method(c.load("m_drivers_atk_hid",super::m_drivers_atk_hid::init,"NEARLINK_RECEIVER_PIDS")?,S("has"),&[c.get(c.get(this,S("device"))?,S("productId"))?])?}else{left}}}else{left}};if !c.truth(left){c.method(c.pattern("\\b(?:nearlink|nk)\\b","i"),S("test"),&[{let left=c.get(c.get(this,S("device"))?,S("productName"))?;if !c.truth(left){S("")}else{left}}])?}else{left}});
return Ok({if c.truth(v_nearlink_41.get()){S("NearLink receiver")}else{S("2.4 GHz receiver")}});
}
Ok(U)
}
// AtkHidClient_isR1 @ 205
fn v_AtkHidClient_isR1_42(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok({let left=B(c.eq('v_opt_43: {c.get({let optional=c.get(this,S("product"))?;if optional.nil(){break 'v_opt_43 U;}optional},S("family"))?},S("r1")));if !c.truth(left){c.method(this,S("usesSharedR1Transport"),&[])?}else{left}});
}
Ok(U)
}
// AtkHidClient_maxDpi @ 209
fn v_AtkHidClient_maxDpi_44(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_sensor_45=Cell::new(U);
store(&v_sensor_45,c.method(this,S("sensorKey"),&[])?);
return Ok({if c.truth(v_sensor_45.get()){c.get(c.get(c.load("m_atk_index",super::m_atk_index::init,"ATK_SENSORS")?,v_sensor_45.get())?,S("maxDpi"))?}else{c.load("m_drivers_atk_hid",super::m_drivers_atk_hid::init,"DPI_MAX")?}});
}
Ok(U)
}
// AtkHidClient_isX1ProMax @ 213
fn v_AtkHidClient_isX1ProMax_46(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(B(c.eq(c.get(this,S("product"))?,c.get(c.load("m_drivers_atk_products",super::m_drivers_atk_products::init,"ATK_PRODUCTS")?,S("2,39"))?)));
}
Ok(U)
}
// AtkHidClient_isA9PlusNearlink @ 217
fn v_AtkHidClient_isA9PlusNearlink_47(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(B(c.eq(c.get(this,S("product"))?,c.get(c.load("m_drivers_atk_products",super::m_drivers_atk_products::init,"ATK_PRODUCTS")?,S("2,83"))?)));
}
Ok(U)
}
// AtkHidClient_usesR1LiftOffCodes @ 221
fn v_AtkHidClient_usesR1LiftOffCodes_48(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok({let left=c.method(this,S("isR1"),&[])?;if !c.truth(left){c.method(this,S("isA9PlusNearlink"),&[])?}else{left}});
}
Ok(U)
}
// AtkHidClient_usesAdvancedStraightLine @ 229
fn v_AtkHidClient_usesAdvancedStraightLine_49(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok({let left={let left={let left=c.method(this,S("isR1"),&[])?;if !c.truth(left){c.method(this,S("sharesR1Settings"),&[])?}else{left}};if !c.truth(left){c.method(this,S("isF1Ultimate"),&[])?}else{left}};if !c.truth(left){c.method(this,S("isA9Ultimate"),&[])?}else{left}});
}
Ok(U)
}
// AtkHidClient_isA9Ultimate @ 233
fn v_AtkHidClient_isA9Ultimate_50(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(B(c.eq(c.get(this,S("product"))?,c.get(c.load("m_drivers_atk_products",super::m_drivers_atk_products::init,"ATK_PRODUCTS")?,S("1,3"))?)));
}
Ok(U)
}
// AtkHidClient_usesA9UltimateReceiverTelemetry @ 241
fn v_AtkHidClient_usesA9UltimateReceiverTelemetry_51(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok({let left=c.method(this,S("isA9Ultimate"),&[])?;if c.truth(left){c.method(this,S("isWireless"),&[])?}else{left}});
}
Ok(U)
}
// AtkHidClient_supportsDongleLight @ 245
fn v_AtkHidClient_supportsDongleLight_52(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok({let left=c.method(this,S("isF1Ultimate"),&[])?;if !c.truth(left){c.method(this,S("usesA9UltimateReceiverTelemetry"),&[])?}else{left}});
}
Ok(U)
}
// callback @ 254
fn v_callback_54(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(Null)
}
// AtkHidClient_readA9DongleLight @ 249
fn v_AtkHidClient_readA9DongleLight_53(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

if c.truth(B(!c.truth(c.method(this,S("isA9Ultimate"),&[])?))){return Ok(c.get(this,S("dongleLightCache"))?);}
if c.truth(B(!c.truth(c.method(this,S("isWireless"),&[])?))){return Ok(U);}
return Ok(c.wait(c.method(c.method(this,S("readDongleLight"),&[])?,S("catch"),&[c.func(v_callback_54,false,Some(this),&[])])?)?);
}
Ok(U)
}
// AtkHidClient_sharesR1Settings @ 257
fn v_AtkHidClient_sharesR1Settings_55(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok({let left=c.method(this,S("isX1ProMax"),&[])?;if !c.truth(left){c.method(this,S("isA9PlusNearlink"),&[])?}else{left}});
}
Ok(U)
}
// AtkHidClient_getSleepOptions @ 260
fn v_AtkHidClient_getSleepOptions_56(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok({if c.truth({let left={let left=c.method(this,S("isR1"),&[])?;if c.truth(left){B(!c.truth(c.method(this,S("usesR1LiveSettings"),&[])?))}else{left}};if !c.truth(left){c.method(this,S("sharesR1Settings"),&[])?}else{left}}){c.load("m_drivers_atk_hid",super::m_drivers_atk_hid::init,"R1_SLEEP_SECONDS")?}else{c.load("m_drivers_atk_hid",super::m_drivers_atk_hid::init,"SLEEP_SECONDS")?}});
}
Ok(U)
}
// AtkHidClient_getDebounceMaxMs @ 263
fn v_AtkHidClient_getDebounceMaxMs_57(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok({if c.truth({let left={let left={let left=c.method(this,S("isR1"),&[])?;if !c.truth(left){c.method(this,S("sharesR1Settings"),&[])?}else{left}};if !c.truth(left){c.method(this,S("isF1Ultimate"),&[])?}else{left}};if !c.truth(left){c.method(this,S("isA9Ultimate"),&[])?}else{left}}){c.load("m_drivers_atk_hid",super::m_drivers_atk_hid::init,"R1_DEBOUNCE_MAX_MS")?}else{c.load("m_drivers_atk_hid",super::m_drivers_atk_hid::init,"DEBOUNCE_MAX_MS")?}});
}
Ok(U)
}
// callback @ 274
fn v_callback_60(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_startAtOne_59=caps[0];
let v___61=Cell::new(U);
let v_index_62=Cell::new(U);
store(&v___61,arg(args,0));
store(&v_index_62,arg(args,1));
Ok(c.add(v_index_62.get(),{if c.truth(c.val(v_startAtOne_59)){D(1.0)}else{D(0.0)}}))
}
// AtkHidClient_getDebounceOptions @ 268
fn v_AtkHidClient_getDebounceOptions_58(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_startAtOne_59=c.slot(U);
if c.truth({let left={let left=c.method(this,S("isR1"),&[])?;if c.truth(left){B(!c.truth(c.method(this,S("usesR1LiveSettings"),&[])?))}else{left}};if !c.truth(left){c.method(this,S("sharesR1Settings"),&[])?}else{left}}){{

return Ok(c.load("m_drivers_atk_hid",super::m_drivers_atk_hid::init,"R1_DEBOUNCE_MILLISECONDS")?);
}}
c.assign(v_startAtOne_59,{let left=c.method(this,S("usesR1LiveSettings"),&[])?;if !c.truth(left){B(c.eq(c.get(c.method(this,S("features"),&[])?,S("noZeroKeyDebounce"))?,B(true)))}else{left}});
return Ok(c.method(c.global("Array"),S("from"),&[c.obj(&[(S("length"),c.add(c.method(this,S("getDebounceMaxMs"),&[])?,{if c.truth(c.val(v_startAtOne_59)){D(0.0)}else{D(1.0)}}))]),c.func(v_callback_60,false,Some(this),&[v_startAtOne_59])])?);
}
Ok(U)
}
// callback @ 278
fn v_callback_66(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_ceiling_64=caps[0];
let v_hertz_67=Cell::new(U);
store(&v_hertz_67,arg(args,0));
Ok(B(c.cmp(v_hertz_67.get(),c.val(v_ceiling_64))<=0.0))
}
// AtkHidClient_getSupportedPollingRates @ 276
fn v_AtkHidClient_getSupportedPollingRates_63(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_ceiling_64=c.slot(U);
c.assign(v_ceiling_64,{let left='v_opt_65: {c.get({let optional=c.get(this,S("product"))?;if optional.nil(){break 'v_opt_65 U;}optional},S("maxPollingHz"))?};if left.nil(){D(f64::INFINITY)}else{left}});
return Ok(c.method(c.method(this,S("transportPollingRates"),&[])?,S("filter"),&[c.func(v_callback_66,false,Some(this),&[v_ceiling_64])])?);
}
Ok(U)
}
// callback @ 282
fn v_callback_69(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_hertz_70=Cell::new(U);
store(&v_hertz_70,arg(args,0));
Ok(B(c.cmp(v_hertz_70.get(),D(1000.0))<=0.0))
}
// callback @ 282
fn v_callback_71(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_hertz_72=Cell::new(U);
let v_v_73=arg(args,0);store(&v_hertz_72,c.get(v_v_73,D(1.0))?);
Ok(v_hertz_72.get())
}
// callback @ 287
fn v_callback_75(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_hertz_76=Cell::new(U);
store(&v_hertz_76,arg(args,0));
Ok(B(c.cmp(v_hertz_76.get(),D(1000.0))<=0.0))
}
// callback @ 287
fn v_callback_77(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_hertz_78=Cell::new(U);
let v_v_79=arg(args,0);store(&v_hertz_78,c.get(v_v_79,D(1.0))?);
Ok(v_hertz_78.get())
}
// callback @ 288
fn v_callback_80(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_hertz_81=Cell::new(U);
let v_v_82=arg(args,0);store(&v_hertz_81,c.get(v_v_82,D(1.0))?);
Ok(v_hertz_81.get())
}
// AtkHidClient_transportPollingRates @ 280
fn v_AtkHidClient_transportPollingRates_68(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

if c.truth({let left=c.method(this,S("usesAtk1kReceiver"),&[])?;if !c.truth(left){c.method(this,S("usesNearlinkLink"),&[])?}else{left}}){{

return Ok(c.method(c.method(c.load("m_drivers_atk_hid",super::m_drivers_atk_hid::init,"POLLING_RATES")?,S("map"),&[c.func(v_callback_71,false,Some(this),&[])])?,S("filter"),&[c.func(v_callback_69,false,Some(this),&[])])?);
}}
return Ok({if c.truth(c.method(this,S("usesR1LiveSettings"),&[])?){c.list(&{let mut v_v_74=Vec::new();v_v_74.extend(c.items(c.load("m_atk_index",super::m_atk_index::init,"ATK_VXE_R1_POLLING_RATES")?)?);v_v_74})}else{{if c.truth(c.method(this,S("isR1"),&[])?){c.method(c.method(c.load("m_drivers_atk_hid",super::m_drivers_atk_hid::init,"POLLING_RATES")?,S("map"),&[c.func(v_callback_77,false,Some(this),&[])])?,S("filter"),&[c.func(v_callback_75,false,Some(this),&[])])?}else{c.method(c.load("m_drivers_atk_hid",super::m_drivers_atk_hid::init,"POLLING_RATES")?,S("map"),&[c.func(v_callback_80,false,Some(this),&[])])?}}}});
}
Ok(U)
}
// AtkHidClient_getDpiOptions @ 294
fn v_AtkHidClient_getDpiOptions_83(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_sensor_84=Cell::new(U);
let v_options_85=Cell::new(U);
store(&v_sensor_84,c.method(this,S("sensorKey"),&[])?);
if c.truth(v_sensor_84.get()){return Ok(c.call(c.load("m_atk_index",super::m_atk_index::init,"atkDpiOptionsForSensor")?,U,&[v_sensor_84.get()])?);}
store(&v_options_85,c.list(&[]));
{let v_dpi_87=Cell::new(U);store(&v_dpi_87,c.load("m_drivers_atk_hid",super::m_drivers_atk_hid::init,"DPI_MIN")?);'v_loop_86: while c.truth(B(c.cmp(v_dpi_87.get(),D(10000.0))<=0.0)){c.step()?;'v_loop_86_next: {let _=c.method(v_options_85.get(),S("push"),&[v_dpi_87.get()])?;}let _={let old=v_dpi_87.get();let new=c.add(old,D(10.0));store(&v_dpi_87,new);new};}}
{let v_dpi_89=Cell::new(U);store(&v_dpi_89,D(10050.0));'v_loop_88: while c.truth(B(c.cmp(v_dpi_89.get(),D(30000.0))<=0.0)){c.step()?;'v_loop_88_next: {let _=c.method(v_options_85.get(),S("push"),&[v_dpi_89.get()])?;}let _={let old=v_dpi_89.get();let new=c.add(old,D(50.0));store(&v_dpi_89,new);new};}}
{let v_dpi_91=Cell::new(U);store(&v_dpi_91,D(30100.0));'v_loop_90: while c.truth(B(c.cmp(v_dpi_91.get(),c.load("m_drivers_atk_hid",super::m_drivers_atk_hid::init,"DPI_MAX")?)<=0.0)){c.step()?;'v_loop_90_next: {let _=c.method(v_options_85.get(),S("push"),&[v_dpi_91.get()])?;}let _={let old=v_dpi_91.get();let new=c.add(old,D(100.0));store(&v_dpi_91,new);new};}}
return Ok(v_options_85.get());
}
Ok(U)
}
// callback @ 327
fn v_callback_125(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_x_126=Cell::new(U);
let v_v_127=arg(args,0);store(&v_x_126,c.get(v_v_127,S("x"))?);
Ok(v_x_126.get())
}
// callback @ 335
fn v_callback_128(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(Null)
}
// callback @ 337
fn v_callback_129(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(Null)
}
// callback @ 345
fn v_callback_130(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(Null)
}
// callback @ 351
fn v_callback_131(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(Null)
}
// callback @ 416
fn v_callback_139(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_x_140=Cell::new(U);
let v_v_141=arg(args,0);store(&v_x_140,c.get(v_v_141,S("x"))?);
Ok(v_x_140.get())
}
// AtkHidClient_readStatus @ 307
fn v_AtkHidClient_readStatus_92(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_live_93=Cell::new(U);
let v_v_94=arg(args,0);store(&v_live_93,if v_v_94.undef(){B(false)}else{v_v_94});
{
let v_battery_95=Cell::new(U);
let v_system_96=Cell::new(U);
let v_stageCount_97=Cell::new(U);
let v_activeDpiStage_98=Cell::new(U);
let v_dpiStages_99=Cell::new(U);
let v_stage_100=Cell::new(U);
let v_firmware_101=Cell::new(U);
let v_liftOffDistance_102=Cell::new(U);
let v_advanced_103=Cell::new(U);
let v_f1Extras_104=Cell::new(U);
let v_angle_105=Cell::new(U);
let v_r1Extras_106=Cell::new(U);
let v_a9Extras_107=Cell::new(U);
let v_stored_108=Cell::new(U);
let v_a9PerformanceMode_109=Cell::new(U);
let v_receiver_110=Cell::new(U);
let v_dongleLight_111=Cell::new(U);
let v_angleTuning_112=Cell::new(U);
let v_angleSnapping_113=Cell::new(U);
let v_sensor_114=Cell::new(U);
let v_sensorProfile_115=Cell::new(U);
let v_readOnly_116=Cell::new(U);
let v_extras_117=Cell::new(U);
let v_lightingReadable_118=Cell::new(U);
let v_pollingRateHz_119=Cell::new(U);
let _=c.wait(c.method(this,S("open"),&[])?)?;
let _=c.wait(c.method(this,S("identify"),&[])?)?;
store(&v_battery_95,c.wait(c.method(this,S("readBattery"),&[])?)?);
store(&v_system_96,c.wait(c.method(this,S("read"),&[c.get(c.load("m_drivers_atk_hid",super::m_drivers_atk_hid::init,"REGISTER")?,S("system"))?,c.load("m_drivers_atk_hid",super::m_drivers_atk_hid::init,"SYSTEM_LENGTH")?])?)?);
store(&v_stageCount_97,c.method(this,S("stageCount"),&[v_system_96.get()])?);
store(&v_activeDpiStage_98,c.method(this,S("stageIndex"),&[v_system_96.get()])?);
store(&v_dpiStages_99,c.list(&[]));
{let v_index_121=Cell::new(U);store(&v_index_121,D(0.0));'v_loop_120: while c.truth(B(c.cmp(v_index_121.get(),v_stageCount_97.get())<0.0)){c.step()?;'v_loop_120_next: {let _=c.method(v_dpiStages_99.get(),S("push"),&[c.wait(c.method(this,S("readDpiStage"),&[v_index_121.get()])?)?])?;}let _={let old=v_index_121.get();let new=c.add(old,D(1.0));store(&v_index_121,new);new};}}
store(&v_stage_100,c.get(v_dpiStages_99.get(),v_activeDpiStage_98.get())?);
if c.truth({let left=v_live_93.get();if c.truth(left){c.get(this,S("lastStatus"))?}else{left}}){{

return Ok({let obj=this;let key=S("lastStatus");c.set(obj,key,{let v_obj_122=c.obj(&[]);c.copy(v_obj_122,c.get(this,S("lastStatus"))?)?;
c.set(v_obj_122,S("batteryPercent"),{let left='v_opt_123: {c.get({let optional=v_battery_95.get();if optional.nil(){break 'v_opt_123 U;}optional},S("percent"))?};if left.nil(){Null}else{left}})?;
c.set(v_obj_122,S("batteryState"),c.call(c.load("m_drivers_atk_hid",super::m_drivers_atk_hid::init,"batteryState")?,U,&[v_battery_95.get()])?)?;
c.set(v_obj_122,S("batteryVoltageMv"),{let left='v_opt_124: {c.get({let optional=v_battery_95.get();if optional.nil(){break 'v_opt_124 U;}optional},S("millivolts"))?};if left.nil(){Null}else{left}})?;
c.set(v_obj_122,S("pollingRateHz"),c.wait(c.method(this,S("readPollingRate"),&[v_system_96.get()])?)?)?;
c.set(v_obj_122,S("dpi"),c.get(v_stage_100.get(),S("x"))?)?;
c.set(v_obj_122,S("dpiY"),c.get(v_stage_100.get(),S("y"))?)?;
c.set(v_obj_122,S("dpiStages"),c.method(v_dpiStages_99.get(),S("map"),&[c.func(v_callback_125,false,Some(this),&[])])?)?;
c.set(v_obj_122,S("activeDpiStage"),v_activeDpiStage_98.get())?;v_obj_122})?});
}}
store(&v_firmware_101,c.wait(c.method(this,S("readFirmware"),&[])?)?);
store(&v_liftOffDistance_102,c.wait(c.method(this,S("read"),&[c.get(c.load("m_drivers_atk_hid",super::m_drivers_atk_hid::init,"REGISTER")?,S("liftOffDistance"))?,D(2.0)])?)?);
store(&v_advanced_103,c.wait(c.method(this,S("read"),&[c.get(c.load("m_drivers_atk_hid",super::m_drivers_atk_hid::init,"REGISTER")?,S("advanced"))?,c.load("m_drivers_atk_hid",super::m_drivers_atk_hid::init,"ADVANCED_LENGTH")?])?)?);
store(&v_f1Extras_104,{if c.truth({let left=c.method(this,S("isF1Ultimate"),&[])?;if !c.truth(left){c.method(this,S("isA9Ultimate"),&[])?}else{left}}){c.wait(c.method(c.method(this,S("readF1Extras"),&[])?,S("catch"),&[c.func(v_callback_128,false,Some(this),&[])])?)?}else{Null}});
store(&v_angle_105,c.wait(c.method(c.method(this,S("read"),&[c.get(c.load("m_drivers_atk_hid",super::m_drivers_atk_hid::init,"REGISTER")?,S("angle"))?,c.load("m_drivers_atk_hid",super::m_drivers_atk_hid::init,"ANGLE_LENGTH")?])?,S("catch"),&[c.func(v_callback_129,false,Some(this),&[])])?)?);
store(&v_r1Extras_106,{if c.truth(c.method(this,S("usesR1ProMaxUiTransport"),&[])?){c.wait(c.method(this,S("readR1Extras"),&[v_stageCount_97.get()])?)?}else{Null}});
store(&v_a9Extras_107,{if c.truth(c.method(this,S("isA9Ultimate"),&[])?){c.wait(c.method(this,S("readA9Extras"),&[v_stageCount_97.get()])?)?}else{Null}});
store(&v_stored_108,{if c.truth({let left={let left=c.method(this,S("usesR1ProMaxUiTransport"),&[])?;if !c.truth(left){c.method(this,S("usesR1CompxReceiver"),&[])?}else{left}};if !c.truth(left){c.method(this,S("isA9Ultimate"),&[])?}else{left}}){c.wait(c.method(c.method(this,S("readR1StoredConfiguration"),&[])?,S("catch"),&[c.func(v_callback_130,false,Some(this),&[])])?)?}else{Null}});
store(&v_a9PerformanceMode_109,{if c.truth(c.method(this,S("isA9PlusNearlink"),&[])?){c.wait(c.method(this,S("readPerformanceMode"),&[])?)?}else{U}});
store(&v_receiver_110,{if c.truth({let left=c.method(this,S("usesR1LiveSettings"),&[])?;if !c.truth(left){c.method(this,S("usesA9UltimateReceiverTelemetry"),&[])?}else{left}}){c.wait(c.method(c.method(this,S("readR1ReceiverInfo"),&[])?,S("catch"),&[c.func(v_callback_131,false,Some(this),&[])])?)?}else{Null}});
store(&v_dongleLight_111,c.wait(c.method(this,S("readA9DongleLight"),&[])?)?);
store(&v_angleTuning_112,{if c.truth(v_angle_105.get()){c.call(c.load("m_endgame_gear_wireless",super::m_endgame_gear_wireless::init,"weUnpackScalarPair")?,U,&[c.get(v_angle_105.get(),D(0.0))?,c.get(v_angle_105.get(),D(1.0))?])?}else{Null}});
store(&v_angleSnapping_113,{if c.truth(v_angle_105.get()){c.call(c.load("m_endgame_gear_wireless",super::m_endgame_gear_wireless::init,"weUnpackScalarPair")?,U,&[c.get(v_angle_105.get(),D(2.0))?,c.get(v_angle_105.get(),D(3.0))?])?}else{Null}});
store(&v_sensor_114,c.method(this,S("sensorKey"),&[])?);
store(&v_sensorProfile_115,{if c.truth(v_sensor_114.get()){c.get(c.load("m_atk_index",super::m_atk_index::init,"ATK_SENSORS")?,v_sensor_114.get())?}else{Null}});
store(&v_readOnly_116,{let left=c.method(this,S("refusesR1EepromWrites"),&[])?;if c.truth(left){B(!c.truth(c.method(this,S("usesVerifiedR1ProMaxReceiverTransport"),&[])?))}else{left}});
store(&v_extras_117,{let left=v_r1Extras_106.get();if left.nil(){v_a9Extras_107.get()}else{left}});
store(&v_lightingReadable_118,{let left=B(!c.eq(v_r1Extras_106.get(),Null));if !c.truth(left){B(!c.eq('v_opt_132: {c.get({let optional=v_a9Extras_107.get();if optional.nil(){break 'v_opt_132 U;}optional},S("dpiLedMode"))?},U))}else{left}});
store(&v_pollingRateHz_119,c.wait(c.method(this,S("readPollingRate"),&[v_system_96.get()])?)?);
return Ok({let obj=this;let key=S("lastStatus");c.set(obj,key,c.obj(&[(S("brand"),c.method(this,S("deviceBrand"),&[])?),
(S("name"),c.method(this,S("displayName"),&[])?),
(S("ui"),{let v_obj_133=c.obj(&[]);c.set(v_obj_133,S("family"),S("atk"))?;
c.copy(v_obj_133,{if c.truth(v_readOnly_116.get()){c.obj(&[(S("settingsReady"),B(false)),
(S("valuesVerified"),B(true)),
(S("pollingReadOnly"),B(true))])}else{c.obj(&[])}})?;
c.set(v_obj_133,S("hideUnsupportedPollingRates"),B(true))?;
c.set(v_obj_133,S("forceShowBattery"),{let left=B(!c.eq(v_battery_95.get(),Null));if c.truth(left){B(!c.eq(c.get(c.method(this,S("features"),&[])?,S("noShowPower"))?,B(true)))}else{left}})?;
c.set(v_obj_133,S("statusNote"),{if c.truth(v_readOnly_116.get()){c.concat(&[S("This R1 (CID/MID "),{let left=c.get(this,S("cidMid"))?;if left.nil(){S("unknown")}else{left}},S(") has not been verified over this connection yet, so its settings are shown read-only.")])}else{{if c.truth({let left=B(c.eq(c.get(this,S("product"))?,Null));if c.truth(left){B(!c.eq(c.method(this,S("catalogEntry"),&[])?,Null))}else{left}}){S("Model identified from the ATK catalog; settings use the generic protocol and are not yet verified on this exact model.")}else{U}}}})?;
c.set(v_obj_133,S("hideAngleSnapping"),{if c.truth(B(c.eq(c.get(c.method(this,S("features"),&[])?,S("noSensorAngle"))?,B(true)))){B(true)}else{U}})?;
c.set(v_obj_133,S("dpiStageEditor"),{if c.truth({let left={let left=c.method(this,S("usesR1ProMaxUiTransport"),&[])?;if !c.truth(left){c.method(this,S("usesR1CompxReceiver"),&[])?}else{left}};if !c.truth(left){c.method(this,S("isA9Ultimate"),&[])?}else{left}}){{let v_obj_134=c.obj(&[]);c.set(v_obj_134,S("maxStages"),c.load("m_drivers_atk_hid",super::m_drivers_atk_hid::init,"R1_MAX_DPI_STAGES")?)?;
c.set(v_obj_134,S("countEditable"),B(true))?;
c.set(v_obj_134,S("minDpi"),{let left='v_opt_135: {c.get({let optional=v_sensorProfile_115.get();if optional.nil(){break 'v_opt_135 U;}optional},S("minDpi"))?};if left.nil(){c.load("m_drivers_atk_hid",super::m_drivers_atk_hid::init,"DPI_MIN")?}else{left}})?;
c.set(v_obj_134,S("maxDpi"),{let left='v_opt_136: {c.get({let optional=v_sensorProfile_115.get();if optional.nil(){break 'v_opt_136 U;}optional},S("maxDpi"))?};if left.nil(){c.load("m_drivers_atk_hid",super::m_drivers_atk_hid::init,"DPI_MAX")?}else{left}})?;
c.set(v_obj_134,S("stepDpi"),D(50.0))?;
c.copy(v_obj_134,{if c.truth(c.method(this,S("isA9Ultimate"),&[])?){c.obj(&[(S("dpiValues"),c.method(this,S("getDpiOptions"),&[])?)])}else{c.obj(&[])}})?;v_obj_134}}else{U}})?;
c.set(v_obj_133,S("dpiLighting"),{if c.truth({let left=v_lightingReadable_118.get();if c.truth(left){{let left=c.method(this,S("isA9Ultimate"),&[])?;if !c.truth(left){B(!c.eq(c.get(c.method(this,S("features"),&[])?,S("noDpiRGB"))?,B(true)))}else{left}}}else{left}}){c.obj(&[(S("modes"),c.list(&[D(0.0),D(1.0),D(2.0)])),
(S("brightness"),c.list(&[D(0.0),D(1.0),D(2.0)])),
(S("brightnessModes"),{if c.truth({let left=c.method(this,S("isR1ProMax"),&[])?;if !c.truth(left){c.method(this,S("isR1Pro"),&[])?}else{left}}){c.list(&[D(1.0)])}else{U}}),
(S("speed"),c.list(&[D(0.0),D(1.0),D(2.0)]))])}else{U}})?;
c.set(v_obj_133,S("angleTuningWritable"),c.method(this,S("isA9Ultimate"),&[])?)?;v_obj_133}),
(S("batteryPercent"),{let left='v_opt_137: {c.get({let optional=v_battery_95.get();if optional.nil(){break 'v_opt_137 U;}optional},S("percent"))?};if left.nil(){Null}else{left}}),
(S("batteryState"),c.call(c.load("m_drivers_atk_hid",super::m_drivers_atk_hid::init,"batteryState")?,U,&[v_battery_95.get()])?),
(S("batteryVoltageMv"),{let left='v_opt_138: {c.get({let optional=v_battery_95.get();if optional.nil(){break 'v_opt_138 U;}optional},S("millivolts"))?};if left.nil(){Null}else{left}}),
(S("dpi"),c.get(v_stage_100.get(),S("x"))?),
(S("dpiY"),c.get(v_stage_100.get(),S("y"))?),
(S("dpiStages"),c.method(v_dpiStages_99.get(),S("map"),&[c.func(v_callback_139,false,Some(this),&[])])?),
(S("dpiStageColors"),'v_opt_142: {c.get({let optional=v_extras_117.get();if optional.nil(){break 'v_opt_142 U;}optional},S("dpiStageColors"))?}),
(S("activeDpiStage"),v_activeDpiStage_98.get()),
(S("supportsSeparateDpiAxes"),{let left=c.method(this,S("isR1ProMax"),&[])?;if c.truth(left){B(!c.eq(c.get(c.method(this,S("features"),&[])?,S("noXyDpi"))?,B(true)))}else{left}}),
(S("pollingRateHz"),v_pollingRateHz_119.get()),
(S("supportedPollingRates"),c.method(this,S("getSupportedPollingRates"),&[])?),
(S("activeProfile"),{let left='v_opt_143: {c.get({let optional=v_stored_108.get();if optional.nil(){break 'v_opt_143 U;}optional},S("activeProfile"))?};if left.nil(){Null}else{left}}),
(S("atkProfileCount"),{if c.truth(v_stored_108.get()){c.load("m_atk_index",super::m_atk_index::init,"ATK_R1_PROFILE_COUNT")?}else{U}}),
(S("atkButtonMappings"),'v_opt_144: {c.get({let optional=v_stored_108.get();if optional.nil(){break 'v_opt_144 U;}optional},S("buttons"))?}),
(S("atkReceiver"),{let left=v_receiver_110.get();if left.nil(){U}else{left}}),
(S("connectionType"),{if c.truth(c.method(this,S("isWireless"),&[])?){S("Wireless")}else{S("Wired")}}),
(S("connectionDetail"),{if c.truth(c.method(this,S("isWireless"),&[])?){c.method(this,S("receiverDetail"),&[])?}else{S("Wired USB")}}),
(S("atkCatalogFeatures"),'v_opt_145: {c.get({let optional=c.method(this,S("catalogEntry"),&[])?;if optional.nil(){break 'v_opt_145 U;}optional},S("features"))?}),
(S("debounceMs"),c.get(v_advanced_103.get(),D(0.0))?),
(S("motionSync"),B(c.eq(c.get(v_advanced_103.get(),D(2.0))?,D(1.0)))),
(S("sleepTimeout"),{let left=D(c.num(c.get(v_advanced_103.get(),D(4.0))?)*c.num(c.load("m_drivers_atk_hid",super::m_drivers_atk_hid::init,"SLEEP_STEP_SECONDS")?));if !c.truth(left){Null}else{left}}),
(S("rippleControl"),B(c.eq(c.get(v_advanced_103.get(),D(8.0))?,D(1.0)))),
(S("performanceMode"),{if c.truth(c.method(this,S("isR1Pro"),&[])?){U}else{{let left='v_opt_146: {c.get({let optional=v_r1Extras_106.get();if optional.nil(){break 'v_opt_146 U;}optional},S("performanceMode"))?};if left.nil(){v_a9PerformanceMode_109.get()}else{left}}}}),
(S("longRangeMode"),{let left='v_opt_147: {c.get({let optional=v_r1Extras_106.get();if optional.nil(){break 'v_opt_147 U;}optional},S("longRangeMode"))?};if left.nil(){'v_opt_148: {c.get({let optional=v_a9Extras_107.get();if optional.nil(){break 'v_opt_148 U;}optional},S("longRangeMode"))?}}else{left}}),
(S("atkSensorMode"),{let left='v_opt_149: {c.get({let optional=v_f1Extras_104.get();if optional.nil(){break 'v_opt_149 U;}optional},S("sensorMode"))?};if left.nil(){Null}else{left}}),
(S("atkAntiMistouchMs"),{let left='v_opt_150: {c.get({let optional=v_f1Extras_104.get();if optional.nil(){break 'v_opt_150 U;}optional},S("antiMistouchMs"))?};if left.nil(){Null}else{left}}),
(S("atkDongleLight"),v_dongleLight_111.get()),
(S("dpiLedMode"),'v_opt_151: {c.get({let optional=v_extras_117.get();if optional.nil(){break 'v_opt_151 U;}optional},S("dpiLedMode"))?}),
(S("dpiLedBrightness"),'v_opt_152: {c.get({let optional=v_extras_117.get();if optional.nil(){break 'v_opt_152 U;}optional},S("dpiLedBrightness"))?}),
(S("dpiLedSpeed"),'v_opt_153: {c.get({let optional=v_extras_117.get();if optional.nil(){break 'v_opt_153 U;}optional},S("dpiLedSpeed"))?}),
(S("angleSnapping"),{if c.truth(c.method(this,S("usesAdvancedStraightLine"),&[])?){B(c.eq(c.get(v_advanced_103.get(),D(6.0))?,D(1.0)))}else{{if c.truth(B(c.eq(v_angleSnapping_113.get(),Null))){Null}else{B(c.eq(v_angleSnapping_113.get(),D(1.0)))}}}}),
(S("angleTuning"),{if c.truth(B(c.eq(v_angleTuning_112.get(),Null))){Null}else{c.method(this,S("decodeAngle"),&[v_angleTuning_112.get()])?}}),
(S("liftOffDistance"),c.method(this,S("decodeLiftOffDistance"),&[c.get(v_liftOffDistance_102.get(),D(0.0))?])?),
(S("supportedLiftOffDistances"),{if c.truth(c.method(this,S("usesR1LiftOffCodes"),&[])?){c.list(&[S("Low"),S("High")])}else{U}}),
(S("liftOffScale"),{if c.truth(c.method(this,S("supportsLiftOffScale"),&[])?){c.method(this,S("liftOffScale"),&[c.get(v_liftOffDistance_102.get(),D(0.0))?])?}else{U}}),
(S("firmware"),v_firmware_101.get())]))?});
}
Ok(U)
}
// AtkHidClient_readR1StoredConfiguration @ 453
fn v_AtkHidClient_readR1StoredConfiguration_154(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_activeProfile_155=Cell::new(U);
let v_buttons_156=Cell::new(U);
let _=c.wait(c.method(this,S("identify"),&[])?)?;
if c.truth({let left={let left=B(!c.truth(c.method(this,S("usesR1ProMaxUiTransport"),&[])?));if c.truth(left){B(!c.truth(c.method(this,S("usesR1CompxReceiver"),&[])?))}else{left}};if c.truth(left){B(!c.truth(c.method(this,S("isA9Ultimate"),&[])?))}else{left}}){{

return Err(c.new_(c.global("Error"),&[S("Stored R1 configuration inspection is not available on this connection.")])?);
}}
store(&v_activeProfile_155,c.wait(c.method(this,S("readR1CurrentProfile"),&[])?)?);
store(&v_buttons_156,c.list(&[]));
{let v_group_158=Cell::new(U);store(&v_group_158,D(0.0));'v_loop_157: while c.truth(B(c.cmp(v_group_158.get(),c.get(c.load("m_atk_index",super::m_atk_index::init,"ATK_R1_BUTTONS")?,S("length"))?)<0.0)){c.step()?;'v_loop_157_next: {{
let v_first_159=Cell::new(U);
let v_data_160=Cell::new(U);
store(&v_first_159,c.get(c.load("m_atk_index",super::m_atk_index::init,"ATK_R1_BUTTONS")?,v_group_158.get())?);
store(&v_data_160,c.wait(c.method(this,S("read"),&[c.get(v_first_159.get(),S("address"))?,D(8.0)])?)?);
{let v_offset_162=Cell::new(U);store(&v_offset_162,D(0.0));'v_loop_161: while c.truth(B(c.cmp(v_offset_162.get(),D(2.0))<0.0)){c.step()?;'v_loop_161_next: {{
let v_button_163=Cell::new(U);
let v_assignment_164=Cell::new(U);
store(&v_button_163,c.get(c.load("m_atk_index",super::m_atk_index::init,"ATK_R1_BUTTONS")?,c.add(v_group_158.get(),v_offset_162.get()))?);
if c.truth(B(!c.truth(v_button_163.get()))){break 'v_loop_161_next;}
store(&v_assignment_164,c.call(c.load("m_atk_index",super::m_atk_index::init,"atkDecodeButtonAssignment")?,U,&[c.method(v_data_160.get(),S("subarray"),&[D(c.num(v_offset_162.get())*c.num(D(4.0))),c.add(D(c.num(v_offset_162.get())*c.num(D(4.0))),D(4.0))])?])?);
if c.truth(B(!c.truth(v_assignment_164.get()))){return Err(c.new_(c.global("Error"),&[c.concat(&[S("The "),c.method(c.get(v_button_163.get(),S("label"))?,S("toLowerCase"),&[])?,S(" assignment is truncated.")])])?);}
let _=c.method(v_buttons_156.get(),S("push"),&[c.obj(&[(S("id"),c.get(v_button_163.get(),S("id"))?),
(S("name"),c.get(v_button_163.get(),S("label"))?),
(S("address"),c.get(v_button_163.get(),S("address"))?),
(S("keyClass"),c.get(v_assignment_164.get(),S("keyClass"))?),
(S("value1"),c.get(v_assignment_164.get(),S("value1"))?),
(S("value2"),c.get(v_assignment_164.get(),S("value2"))?),
(S("checksumValid"),c.get(v_assignment_164.get(),S("checksumValid"))?),
(S("action"),c.get(v_assignment_164.get(),S("label"))?),
(S("raw"),c.get(v_assignment_164.get(),S("raw"))?)])])?;
}}let _={let old=v_offset_162.get();let new=c.add(old,D(1.0));store(&v_offset_162,new);new};}}
}}let _={let old=v_group_158.get();let new=c.add(old,D(2.0));store(&v_group_158,new);new};}}
return Ok(c.obj(&[(S("activeProfile"),c.add(v_activeProfile_155.get(),D(1.0))),
(S("buttons"),v_buttons_156.get())]));
}
Ok(U)
}
// AtkHidClient_setR1ButtonAssignment @ 490
fn v_AtkHidClient_setR1ButtonAssignment_165(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_index_166=Cell::new(U);
let v_actionId_167=Cell::new(U);
store(&v_index_166,arg(args,0));
store(&v_actionId_167,arg(args,1));
{
let v_button_168=Cell::new(U);
let v_action_169=Cell::new(U);
let v_record_170=Cell::new(U);
let v_assignment_171=Cell::new(U);
let _=c.wait(c.method(this,S("identify"),&[])?)?;
if c.truth({let left={let left=B(!c.truth(c.method(this,S("usesR1CompxReceiver"),&[])?));if c.truth(left){B(!c.truth(c.method(this,S("usesVerifiedR1WiredTransport"),&[])?))}else{left}};if c.truth(left){B(!c.truth(c.method(this,S("isA9Ultimate"),&[])?))}else{left}}){{

return Err(c.new_(c.global("Error"),&[S("R1 button assignment writes are not available on this connection.")])?);
}}
store(&v_button_168,c.get(c.load("m_atk_index",super::m_atk_index::init,"ATK_R1_BUTTONS")?,v_index_166.get())?);
if c.truth(B(!c.truth(v_button_168.get()))){return Err(c.new_(c.global("Error"),&[S("The selected button is invalid.")])?);}
store(&v_action_169,c.call(c.load("m_atk_index",super::m_atk_index::init,"atkButtonAction")?,U,&[v_actionId_167.get()])?);
if c.truth(B(!c.truth(v_action_169.get()))){return Err(c.new_(c.global("Error"),&[S("The selected button action is not supported yet.")])?);}
store(&v_record_170,c.call(c.load("m_atk_index",super::m_atk_index::init,"atkPackButtonAssignment")?,U,&[v_action_169.get()])?);
store(&v_assignment_171,c.wait(c.method(this,S("writeR1ButtonRecord"),&[v_index_166.get(),v_record_170.get()])?)?);
let _=c.wait(c.method(this,S("commitA9Settings"),&[])?)?;
return Ok(v_assignment_171.get());
}
Ok(U)
}
// AtkHidClient_setR1ButtonMacroBinding @ 511
fn v_AtkHidClient_setR1ButtonMacroBinding_172(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_index_173=Cell::new(U);
let v_macroId_174=Cell::new(U);
let v_startType_175=Cell::new(U);
store(&v_index_173,arg(args,0));
store(&v_macroId_174,arg(args,1));
store(&v_startType_175,arg(args,2));
{
let v_button_176=Cell::new(U);
let v_record_177=Cell::new(U);
let _=c.wait(c.method(this,S("identify"),&[])?)?;
if c.truth({let left=B(!c.truth(c.method(this,S("usesR1CompxReceiver"),&[])?));if c.truth(left){B(!c.truth(c.method(this,S("usesVerifiedR1WiredTransport"),&[])?))}else{left}}){{

return Err(c.new_(c.global("Error"),&[S("R1 macro writes are not available on this connection.")])?);
}}
store(&v_button_176,c.get(c.load("m_atk_index",super::m_atk_index::init,"ATK_R1_BUTTONS")?,v_index_173.get())?);
if c.truth(B(!c.truth(v_button_176.get()))){return Err(c.new_(c.global("Error"),&[S("The selected button is invalid.")])?);}
if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_macroId_174.get()])?));if !c.truth(left){B(c.cmp(v_macroId_174.get(),D(0.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_macroId_174.get(),c.load("m_atk_index",super::m_atk_index::init,"ATK_R1_MACRO_SLOT_COUNT")?)>=0.0)}else{left}}){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("An R1 macro slot must be between 0 and "),D(c.num(c.load("m_atk_index",super::m_atk_index::init,"ATK_R1_MACRO_SLOT_COUNT")?)-c.num(D(1.0))),S(".")])])?);
}}
if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_startType_175.get()])?));if !c.truth(left){B(c.cmp(v_startType_175.get(),D(0.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_startType_175.get(),D(255.0))>0.0)}else{left}}){{

return Err(c.new_(c.global("Error"),&[S("The R1 macro start mode must be a byte.")])?);
}}
store(&v_record_177,c.call(c.load("m_atk_index",super::m_atk_index::init,"atkPackButtonAssignment")?,U,&[c.obj(&[(S("id"),S("macro")),
(S("label"),S("Macro")),
(S("keyClass"),c.get(c.load("m_atk_index",super::m_atk_index::init,"ATK_BUTTON_CLASS")?,S("macro"))?),
(S("value1"),v_macroId_174.get()),
(S("value2"),v_startType_175.get())])])?);
return Ok(c.wait(c.method(this,S("writeR1ButtonRecord"),&[v_index_173.get(),v_record_177.get()])?)?);
}
Ok(U)
}
// callback @ 570
fn v_callback_186(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_macroId_183=caps[0];
let v_table_185=caps[1];
let v_index_179=caps[2];
let v_record_184=caps[3];


{
let v_before_187=Cell::new(U);
store(&v_before_187,c.wait(c.method(this,S("writeR1MacroTableUnqueued"),&[c.val(v_macroId_183),c.val(v_table_185)])?)?);
{let result=match (||->Result<Flow,V>{{

let _=c.wait(c.method(this,S("writeR1ButtonRecordUnqueued"),&[c.val(v_index_179),c.val(v_record_184)])?)?;
}Ok(Flow::Next)})(){Err(caught)=>(||->Result<Flow,V>{let v_error_188=Cell::new(U);store(&v_error_188,caught);{

let _=c.wait(c.method(this,S("restoreR1MacroTableUnqueued"),&[c.val(v_macroId_183),v_before_187.get()])?)?;
return Err(c.new_(c.global("Error"),&[c.concat(&[S(""),{if c.truth(B(c.is_a(v_error_188.get(),c.global("Error")))){c.get(v_error_188.get(),S("message"))?}else{S("The R1 button assignment failed.")}},S(" Macro slot "),c.add(c.val(v_macroId_183),D(1.0)),S(" was restored to its previous steps. If the button row still points to this slot, upload the macro again before using this button.")])])?);
}Ok(Flow::Next)})(),other=>other};match result? {Flow::Next=>{},Flow::Return(v)=>{return Ok(v);},Flow::Break=>{unreachable!();},Flow::Continue=>{unreachable!();}}}
}
Ok(U)
}
// AtkHidClient_setR1ButtonMacro @ 539
fn v_AtkHidClient_setR1ButtonMacro_178(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_index_179=c.slot(U);
let v_steps_180=Cell::new(U);
let v_options_181=Cell::new(U);
c.assign(v_index_179,arg(args,0));
store(&v_steps_180,arg(args,1));
store(&v_options_181,arg(args,2));
{
let v_button_182=Cell::new(U);
let v_macroId_183=c.slot(U);
let v_record_184=c.slot(U);
let v_table_185=c.slot(U);
let _=c.wait(c.method(this,S("identify"),&[])?)?;
if c.truth({let left=B(!c.truth(c.method(this,S("usesR1CompxReceiver"),&[])?));if c.truth(left){B(!c.truth(c.method(this,S("usesVerifiedR1WiredTransport"),&[])?))}else{left}}){{

return Err(c.new_(c.global("Error"),&[S("R1 macro writes are not available on this connection.")])?);
}}
store(&v_button_182,c.get(c.load("m_atk_index",super::m_atk_index::init,"ATK_R1_BUTTONS")?,c.val(v_index_179))?);
if c.truth(B(!c.truth(v_button_182.get()))){return Err(c.new_(c.global("Error"),&[S("The selected button is invalid.")])?);}
c.assign(v_macroId_183,c.get(v_options_181.get(),S("macroId"))?);
if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[c.val(v_macroId_183)])?));if !c.truth(left){B(c.cmp(c.val(v_macroId_183),D(0.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(c.val(v_macroId_183),c.load("m_atk_index",super::m_atk_index::init,"ATK_R1_MACRO_SLOT_COUNT")?)>=0.0)}else{left}}){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("An R1 macro slot must be between 0 and "),D(c.num(c.load("m_atk_index",super::m_atk_index::init,"ATK_R1_MACRO_SLOT_COUNT")?)-c.num(D(1.0))),S(".")])])?);
}}
if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[c.get(v_options_181.get(),S("startType"))?])?));if !c.truth(left){B(c.cmp(c.get(v_options_181.get(),S("startType"))?,D(0.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(c.get(v_options_181.get(),S("startType"))?,D(255.0))>0.0)}else{left}}){{

return Err(c.new_(c.global("Error"),&[S("The R1 macro start mode must be a byte.")])?);
}}
if c.truth({let left=B(c.eq(c.get(v_options_181.get(),S("startType"))?,c.get(c.load("m_atk_index",super::m_atk_index::init,"ATK_R1_MACRO_START_TYPES")?,S("loopCount"))?));if c.truth(left){B(!c.eq(c.get(v_options_181.get(),S("runCount"))?,D(1.0)))}else{left}}){{

return Err(c.new_(c.global("Error"),&[S("This connection cannot set how many times an R1 macro repeats; only a single pass is supported.")])?);
}}
c.assign(v_record_184,c.call(c.load("m_atk_index",super::m_atk_index::init,"atkPackButtonAssignment")?,U,&[c.obj(&[(S("id"),S("macro")),
(S("label"),S("Macro")),
(S("keyClass"),c.get(c.load("m_atk_index",super::m_atk_index::init,"ATK_BUTTON_CLASS")?,S("macro"))?),
(S("value1"),c.val(v_macroId_183)),
(S("value2"),c.get(v_options_181.get(),S("startType"))?)])])?);
c.assign(v_table_185,c.call(c.load("m_atk_index",super::m_atk_index::init,"atkPackAtkR1MacroTable")?,U,&[v_steps_180.get()])?);
let _=c.wait(c.method(this,S("run"),&[c.func(v_callback_186,true,Some(this),&[v_macroId_183,v_table_185,v_index_179,v_record_184])])?)?;
let _={let obj=this;let key=S("lastStatus");c.set(obj,key,Null)?};
}
Ok(U)
}
// AtkHidClient_clearR1ButtonMacro @ 589
fn v_AtkHidClient_clearR1ButtonMacro_189(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_macroId_190=Cell::new(U);
store(&v_macroId_190,arg(args,0));
{

let _=c.wait(c.method(this,S("identify"),&[])?)?;
if c.truth({let left=B(!c.truth(c.method(this,S("usesR1CompxReceiver"),&[])?));if c.truth(left){B(!c.truth(c.method(this,S("usesVerifiedR1WiredTransport"),&[])?))}else{left}}){{

return Err(c.new_(c.global("Error"),&[S("R1 macro writes are not available on this connection.")])?);
}}
if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_macroId_190.get()])?));if !c.truth(left){B(c.cmp(v_macroId_190.get(),D(0.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_macroId_190.get(),c.load("m_atk_index",super::m_atk_index::init,"ATK_R1_MACRO_SLOT_COUNT")?)>=0.0)}else{left}}){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("An R1 macro slot must be between 0 and "),D(c.num(c.load("m_atk_index",super::m_atk_index::init,"ATK_R1_MACRO_SLOT_COUNT")?)-c.num(D(1.0))),S(".")])])?);
}}
let _=c.wait(c.method(this,S("writeR1MacroTable"),&[v_macroId_190.get(),c.call(c.load("m_atk_index",super::m_atk_index::init,"atkPackAtkR1MacroTable")?,U,&[c.list(&[])])?])?)?;
let _={let obj=this;let key=S("lastStatus");c.set(obj,key,Null)?};
}
Ok(U)
}
// callback @ 632
fn v_callback_204(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_sum_205=Cell::new(U);
let v_byte_206=Cell::new(U);
store(&v_sum_205,arg(args,0));
store(&v_byte_206,arg(args,1));
Ok(c.add(v_sum_205.get(),v_byte_206.get()))
}
// callback @ 613
fn v_callback_194(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_base_193=caps[0];
let v_macroId_192=caps[1];


{
let v_actionCount_195=Cell::new(U);
let v_records_196=Cell::new(U);
let v_recordBytes_197=Cell::new(U);
let v_checksum_198=Cell::new(U);
let v_total_199=Cell::new(U);
store(&v_actionCount_195,c.get(c.wait(c.method(this,S("readUnqueued"),&[c.add(c.val(v_base_193),D(31.0)),D(1.0)])?)?,D(0.0))?);
if c.truth(B(c.eq(v_actionCount_195.get(),D(0.0)))){return Ok(c.list(&[]));}
if c.truth(B(c.cmp(v_actionCount_195.get(),c.load("m_atk_index",super::m_atk_index::init,"ATK_R1_MACRO_MAX_ACTIONS")?)>0.0)){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("The stored R1 macro reports "),v_actionCount_195.get(),S(" actions, more than the "),c.load("m_atk_index",super::m_atk_index::init,"ATK_R1_MACRO_MAX_ACTIONS")?,S(" this slot holds.")])])?);
}}
store(&v_records_196,c.list(&[]));
store(&v_recordBytes_197,D(c.num(v_actionCount_195.get())*c.num(D(5.0))));
{let v_offset_201=Cell::new(U);store(&v_offset_201,D(0.0));'v_loop_200: while c.truth(B(c.cmp(v_offset_201.get(),v_recordBytes_197.get())<0.0)){c.step()?;'v_loop_200_next: {{
let v_chunk_202=Cell::new(U);
store(&v_chunk_202,c.wait(c.method(this,S("readUnqueued"),&[c.add(c.add(c.val(v_base_193),D(32.0)),v_offset_201.get()),c.method(c.global("Math"),S("min"),&[D(10.0),D(c.num(v_recordBytes_197.get())-c.num(v_offset_201.get()))])?])?)?);
let _=c.method(v_records_196.get(),S("push"),&{let mut v_v_203=Vec::new();v_v_203.extend(c.items(v_chunk_202.get())?);v_v_203})?;
}}let _={let old=v_offset_201.get();let new=c.add(old,D(10.0));store(&v_offset_201,new);new};}}
store(&v_checksum_198,c.get(c.wait(c.method(this,S("readUnqueued"),&[c.add(c.add(c.val(v_base_193),D(32.0)),v_recordBytes_197.get()),D(1.0)])?)?,D(0.0))?);
store(&v_total_199,D((c.int(c.method(c.list(&{let mut v_v_207=Vec::new();v_v_207.push(v_actionCount_195.get());v_v_207.extend(c.items(v_records_196.get())?);v_v_207.push(v_checksum_198.get());v_v_207}),S("reduce"),&[c.func(v_callback_204,false,Some(this),&[]),D(0.0)])?)&c.int(D(255.0)))as f64));
if c.truth(B(!c.eq(v_total_199.get(),D(85.0)))){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("Macro slot "),c.add(c.val(v_macroId_192),D(1.0)),S(" failed its checksum, so its steps cannot be trusted.")])])?);
}}
return Ok(c.call(c.load("m_atk_index",super::m_atk_index::init,"atkUnpackAtkR1MacroActions")?,U,&[v_actionCount_195.get(),v_records_196.get()])?);
}
Ok(U)
}
// AtkHidClient_readR1ButtonMacro @ 601
fn v_AtkHidClient_readR1ButtonMacro_191(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_macroId_192=c.slot(U);
c.assign(v_macroId_192,arg(args,0));
{
let v_base_193=c.slot(U);
let _=c.wait(c.method(this,S("identify"),&[])?)?;
if c.truth({let left=B(!c.truth(c.method(this,S("usesR1CompxReceiver"),&[])?));if c.truth(left){B(!c.truth(c.method(this,S("usesVerifiedR1WiredTransport"),&[])?))}else{left}}){{

return Err(c.new_(c.global("Error"),&[S("R1 macro reads are not available on this connection.")])?);
}}
if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[c.val(v_macroId_192)])?));if !c.truth(left){B(c.cmp(c.val(v_macroId_192),D(0.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(c.val(v_macroId_192),c.load("m_atk_index",super::m_atk_index::init,"ATK_R1_MACRO_SLOT_COUNT")?)>=0.0)}else{left}}){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("An R1 macro slot must be between 0 and "),D(c.num(c.load("m_atk_index",super::m_atk_index::init,"ATK_R1_MACRO_SLOT_COUNT")?)-c.num(D(1.0))),S(".")])])?);
}}
c.assign(v_base_193,c.add(c.load("m_atk_index",super::m_atk_index::init,"ATK_R1_MACRO_BASE")?,D(c.num(c.val(v_macroId_192))*c.num(c.load("m_atk_index",super::m_atk_index::init,"ATK_R1_MACRO_SLOT_LENGTH")?))));
return Ok(c.wait(c.method(this,S("run"),&[c.func(v_callback_194,true,Some(this),&[v_base_193,v_macroId_192])])?)?);
}
Ok(U)
}
// callback @ 649
fn v_callback_211(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_macroId_209=caps[0];
let v_table_210=caps[1];


Ok(c.method(this,S("writeR1MacroTableUnqueued"),&[c.val(v_macroId_209),c.val(v_table_210)])?)
}
// AtkHidClient_writeR1MacroTable @ 648
fn v_AtkHidClient_writeR1MacroTable_208(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_macroId_209=c.slot(U);
let v_table_210=c.slot(U);
c.assign(v_macroId_209,arg(args,0));
c.assign(v_table_210,arg(args,1));
{

let _=c.wait(c.method(this,S("run"),&[c.func(v_callback_211,false,Some(this),&[v_macroId_209,v_table_210])])?)?;
}
Ok(U)
}
// AtkHidClient_writeR1MacroTableUnqueued @ 656
fn v_AtkHidClient_writeR1MacroTableUnqueued_212(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_macroId_213=Cell::new(U);
let v_table_214=Cell::new(U);
store(&v_macroId_213,arg(args,0));
store(&v_table_214,arg(args,1));
{
let v_base_215=Cell::new(U);
let v_before_216=Cell::new(U);
store(&v_base_215,c.add(c.load("m_atk_index",super::m_atk_index::init,"ATK_R1_MACRO_BASE")?,D(c.num(v_macroId_213.get())*c.num(c.load("m_atk_index",super::m_atk_index::init,"ATK_R1_MACRO_SLOT_LENGTH")?))));
store(&v_before_216,c.wait(c.method(this,S("readR1MacroBytesUnqueued"),&[v_base_215.get(),c.get(v_table_214.get(),S("length"))?])?)?);
{let result=match (||->Result<Flow,V>{{

let _=c.wait(c.method(this,S("writeR1MacroBytesUnqueued"),&[v_base_215.get(),v_table_214.get()])?)?;
let _=c.wait(c.method(this,S("verifyR1MacroPayloadUnqueued"),&[v_macroId_213.get(),v_base_215.get(),v_table_214.get()])?)?;
return Ok(Flow::Return(v_before_216.get()));
}Ok(Flow::Next)})(){Err(caught)=>(||->Result<Flow,V>{let v_error_217=Cell::new(U);store(&v_error_217,caught);{

let _=c.wait(c.method(this,S("restoreR1MacroTableUnqueued"),&[v_macroId_213.get(),v_before_216.get()])?)?;
return Err(v_error_217.get());
}Ok(Flow::Next)})(),other=>other};match result? {Flow::Next=>{},Flow::Return(v)=>{return Ok(v);},Flow::Break=>{unreachable!();},Flow::Continue=>{unreachable!();}}}
}
Ok(U)
}
// callback @ 675
fn v_callback_223(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_readback_222=caps[0];
let v_byte_224=Cell::new(U);
let v_index_225=Cell::new(U);
store(&v_byte_224,arg(args,0));
store(&v_index_225,arg(args,1));
Ok(B(c.eq(c.get(c.val(v_readback_222),v_index_225.get())?,v_byte_224.get())))
}
// AtkHidClient_restoreR1MacroTableUnqueued @ 670
fn v_AtkHidClient_restoreR1MacroTableUnqueued_218(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_macroId_219=Cell::new(U);
let v_before_220=Cell::new(U);
store(&v_macroId_219,arg(args,0));
store(&v_before_220,arg(args,1));
{
let v_base_221=Cell::new(U);
store(&v_base_221,c.add(c.load("m_atk_index",super::m_atk_index::init,"ATK_R1_MACRO_BASE")?,D(c.num(v_macroId_219.get())*c.num(c.load("m_atk_index",super::m_atk_index::init,"ATK_R1_MACRO_SLOT_LENGTH")?))));
{let result=match (||->Result<Flow,V>{{
let v_readback_222=c.slot(U);
let _=c.wait(c.method(this,S("writeR1MacroBytesUnqueued"),&[v_base_221.get(),v_before_220.get()])?)?;
c.assign(v_readback_222,c.wait(c.method(this,S("readR1MacroBytesUnqueued"),&[v_base_221.get(),c.get(v_before_220.get(),S("length"))?])?)?);
if c.truth(B(!c.truth(c.method(v_before_220.get(),S("every"),&[c.func(v_callback_223,false,Some(this),&[v_readback_222])])?))){return Err(c.new_(c.global("Error"),&[S("restore mismatch")])?);}
}Ok(Flow::Next)})(){Err(caught)=>(||->Result<Flow,V>{{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("Macro slot "),c.add(v_macroId_219.get(),D(1.0)),S(" may hold mixed steps because restoring its previous contents failed. Upload the macro again before using this button.")])])?);
}Ok(Flow::Next)})(),other=>other};match result? {Flow::Next=>{},Flow::Return(v)=>{return Ok(v);},Flow::Break=>{unreachable!();},Flow::Continue=>{unreachable!();}}}
}
Ok(U)
}
// AtkHidClient_readR1MacroBytesUnqueued @ 683
fn v_AtkHidClient_readR1MacroBytesUnqueued_226(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_base_227=Cell::new(U);
let v_length_228=Cell::new(U);
store(&v_base_227,arg(args,0));
store(&v_length_228,arg(args,1));
{
let v_bytes_229=Cell::new(U);
store(&v_bytes_229,c.list(&[]));
{let v_offset_231=Cell::new(U);store(&v_offset_231,D(0.0));'v_loop_230: while c.truth(B(c.cmp(v_offset_231.get(),v_length_228.get())<0.0)){c.step()?;'v_loop_230_next: {{
let v_chunk_232=Cell::new(U);
store(&v_chunk_232,c.wait(c.method(this,S("readUnqueued"),&[c.add(v_base_227.get(),v_offset_231.get()),c.method(c.global("Math"),S("min"),&[D(10.0),D(c.num(v_length_228.get())-c.num(v_offset_231.get()))])?])?)?);
let _=c.method(v_bytes_229.get(),S("push"),&{let mut v_v_233=Vec::new();v_v_233.extend(c.items(v_chunk_232.get())?);v_v_233})?;
}}let _={let old=v_offset_231.get();let new=c.add(old,D(10.0));store(&v_offset_231,new);new};}}
return Ok(v_bytes_229.get());
}
Ok(U)
}
// AtkHidClient_writeR1MacroBytesUnqueued @ 692
fn v_AtkHidClient_writeR1MacroBytesUnqueued_234(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_base_235=Cell::new(U);
let v_bytes_236=Cell::new(U);
store(&v_base_235,arg(args,0));
store(&v_bytes_236,arg(args,1));
{

{let v_offset_238=Cell::new(U);store(&v_offset_238,D(0.0));'v_loop_237: while c.truth(B(c.cmp(v_offset_238.get(),c.get(v_bytes_236.get(),S("length"))?)<0.0)){c.step()?;'v_loop_237_next: {{

let _=c.wait(c.method(this,S("writeUnqueued"),&[c.add(v_base_235.get(),v_offset_238.get()),c.method(v_bytes_236.get(),S("slice"),&[v_offset_238.get(),c.add(v_offset_238.get(),D(10.0))])?])?)?;
}}let _={let old=v_offset_238.get();let new=c.add(old,D(10.0));store(&v_offset_238,new);new};}}
}
Ok(U)
}
// callback @ 706
fn v_callback_248(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_readback_247=caps[0];
let v_byte_249=Cell::new(U);
let v_index_250=Cell::new(U);
store(&v_byte_249,arg(args,0));
store(&v_index_250,arg(args,1));
Ok(B(c.eq(c.get(c.val(v_readback_247),v_index_250.get())?,v_byte_249.get())))
}
// AtkHidClient_verifyR1MacroPayloadUnqueued @ 701
fn v_AtkHidClient_verifyR1MacroPayloadUnqueued_239(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_macroId_240=Cell::new(U);
let v_base_241=Cell::new(U);
let v_table_242=Cell::new(U);
store(&v_macroId_240,arg(args,0));
store(&v_base_241,arg(args,1));
store(&v_table_242,arg(args,2));
{
let v_payloadBytes_243=Cell::new(U);
store(&v_payloadBytes_243,c.method(c.global("Math"),S("max"),&[D(0.0),D(c.num(c.get(v_table_242.get(),S("length"))?)-c.num(D(31.0)))])?);
{let v_offset_245=Cell::new(U);store(&v_offset_245,D(0.0));'v_loop_244: while c.truth(B(c.cmp(v_offset_245.get(),v_payloadBytes_243.get())<0.0)){c.step()?;'v_loop_244_next: {{
let v_expected_246=Cell::new(U);
let v_readback_247=c.slot(U);
store(&v_expected_246,c.method(v_table_242.get(),S("slice"),&[c.add(D(31.0),v_offset_245.get()),c.add(D(31.0),c.method(c.global("Math"),S("min"),&[c.add(v_offset_245.get(),D(10.0)),v_payloadBytes_243.get()])?)])?);
c.assign(v_readback_247,c.wait(c.method(this,S("readUnqueued"),&[c.add(c.add(v_base_241.get(),D(31.0)),v_offset_245.get()),c.get(v_expected_246.get(),S("length"))?])?)?);
if c.truth(B(!c.truth(c.method(v_expected_246.get(),S("every"),&[c.func(v_callback_248,false,Some(this),&[v_readback_247])])?))){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("Macro slot "),c.add(v_macroId_240.get(),D(1.0)),S(" did not keep the uploaded steps; the previous contents were sent back but not read back to confirm.")])])?);
}}
}}let _={let old=v_offset_245.get();let new=c.add(old,D(10.0));store(&v_offset_245,new);new};}}
}
Ok(U)
}
// callback @ 716
fn v_callback_254(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_index_252=caps[0];
let v_record_253=caps[1];


Ok(c.method(this,S("writeR1ButtonRecordUnqueued"),&[c.val(v_index_252),c.val(v_record_253)])?)
}
// AtkHidClient_writeR1ButtonRecord @ 715
fn v_AtkHidClient_writeR1ButtonRecord_251(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_index_252=c.slot(U);
let v_record_253=c.slot(U);
c.assign(v_index_252,arg(args,0));
c.assign(v_record_253,arg(args,1));
{

return Ok(c.wait(c.method(this,S("run"),&[c.func(v_callback_254,false,Some(this),&[v_index_252,v_record_253])])?)?);
}
Ok(U)
}
// callback @ 754
fn v_callback_271(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_confirmed_263=caps[0];
let v_byte_272=Cell::new(U);
let v_offset_273=Cell::new(U);
store(&v_byte_272,arg(args,0));
store(&v_offset_273,arg(args,1));
Ok(B(c.eq(c.get(c.val(v_confirmed_263),v_offset_273.get())?,v_byte_272.get())))
}
// callback @ 770
fn v_callback_276(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_button_258=caps[0];
let v_assignment_264=caps[1];
let v_mapping_277=Cell::new(U);
store(&v_mapping_277,arg(args,0));
Ok({if c.truth(B(c.eq(c.get(v_mapping_277.get(),S("id"))?,c.get(c.val(v_button_258),S("id"))?))){{let v_obj_278=c.obj(&[]);c.copy(v_obj_278,v_mapping_277.get())?;
c.set(v_obj_278,S("keyClass"),c.get(c.val(v_assignment_264),S("keyClass"))?)?;
c.set(v_obj_278,S("value1"),c.get(c.val(v_assignment_264),S("value1"))?)?;
c.set(v_obj_278,S("value2"),c.get(c.val(v_assignment_264),S("value2"))?)?;
c.set(v_obj_278,S("checksumValid"),c.get(c.val(v_assignment_264),S("checksumValid"))?)?;
c.set(v_obj_278,S("action"),c.get(c.val(v_assignment_264),S("label"))?)?;
c.set(v_obj_278,S("raw"),c.get(c.val(v_assignment_264),S("raw"))?)?;v_obj_278}}else{v_mapping_277.get()}})
}
// AtkHidClient_writeR1ButtonRecordUnqueued @ 719
fn v_AtkHidClient_writeR1ButtonRecordUnqueued_255(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_index_256=Cell::new(U);
let v_record_257=Cell::new(U);
store(&v_index_256,arg(args,0));
store(&v_record_257,arg(args,1));
{
let v_button_258=c.slot(U);
let v_groupAddress_259=Cell::new(U);
let v_recordOffset_260=Cell::new(U);
let v_before_261=Cell::new(U);
let v_after_262=Cell::new(U);
let v_confirmed_263=c.slot(U);
let v_assignment_264=c.slot(U);
let v_cached_265=Cell::new(U);
let v_buttons_266=Cell::new(U);
c.assign(v_button_258,c.get(c.load("m_atk_index",super::m_atk_index::init,"ATK_R1_BUTTONS")?,v_index_256.get())?);
if c.truth(B(!c.truth(c.val(v_button_258)))){return Err(c.new_(c.global("Error"),&[S("The selected button is invalid.")])?);}
store(&v_groupAddress_259,D(c.num(c.get(c.val(v_button_258),S("address"))?)-c.num(D(c.num(D(c.num(c.get(c.val(v_button_258),S("address"))?)-c.num(c.get(c.get(c.load("m_atk_index",super::m_atk_index::init,"ATK_R1_BUTTONS")?,D(0.0))?,S("address"))?)))%c.num(D(8.0))))));
store(&v_recordOffset_260,D(c.num(c.get(c.val(v_button_258),S("address"))?)-c.num(v_groupAddress_259.get())));
store(&v_before_261,c.method(c.global("Array"),S("from"),&[c.wait(c.method(this,S("readUnqueued"),&[v_groupAddress_259.get(),D(8.0)])?)?])?);
let _=c.wait(c.method(this,S("assertR1KeepsLeftClickUnqueued"),&[v_index_256.get(),v_record_257.get(),v_groupAddress_259.get(),v_before_261.get()])?)?;
store(&v_after_262,c.list(&{let mut v_v_267=Vec::new();v_v_267.extend(c.items(v_before_261.get())?);v_v_267}));
let _=c.method(v_after_262.get(),S("splice"),&{let mut v_v_268=Vec::new();v_v_268.push(v_recordOffset_260.get());v_v_268.push(c.get(v_record_257.get(),S("length"))?);v_v_268.extend(c.items(v_record_257.get())?);v_v_268})?;
{let result=match (||->Result<Flow,V>{{

let _=c.wait(c.method(this,S("writeUnqueued"),&[v_groupAddress_259.get(),v_after_262.get()])?)?;
}Ok(Flow::Next)})(){Err(caught)=>(||->Result<Flow,V>{let v_error_269=Cell::new(U);store(&v_error_269,caught);{

let _=c.wait(c.method(this,S("restoreR1ButtonRowIfUnchangedUnqueued"),&[c.val(v_button_258),v_groupAddress_259.get(),v_after_262.get(),v_before_261.get()])?)?;
return Err(v_error_269.get());
}Ok(Flow::Next)})(),other=>other};match result? {Flow::Next=>{},Flow::Return(v)=>{return Ok(v);},Flow::Break=>{unreachable!();},Flow::Continue=>{unreachable!();}}}
let _=c.wait(c.call(c.load("m_drivers_atk_hid",super::m_drivers_atk_hid::init,"delay")?,U,&[c.load("m_drivers_atk_hid",super::m_drivers_atk_hid::init,"R1_LIVE_WRITE_SETTLE_MS")?])?)?;
c.assign(v_confirmed_263,U);
{let result=match (||->Result<Flow,V>{{

let _={c.assign(v_confirmed_263,c.method(c.global("Array"),S("from"),&[c.wait(c.method(this,S("readUnqueued"),&[v_groupAddress_259.get(),D(8.0)])?)?])?)};
}Ok(Flow::Next)})(){Err(caught)=>(||->Result<Flow,V>{let v_error_270=Cell::new(U);store(&v_error_270,caught);{

let _=c.wait(c.method(this,S("restoreR1ButtonRowIfUnchangedUnqueued"),&[c.val(v_button_258),v_groupAddress_259.get(),v_after_262.get(),v_before_261.get()])?)?;
return Err(v_error_270.get());
}Ok(Flow::Next)})(),other=>other};match result? {Flow::Next=>{},Flow::Return(v)=>{return Ok(v);},Flow::Break=>{unreachable!();},Flow::Continue=>{unreachable!();}}}
if c.truth(B(!c.truth(c.method(v_after_262.get(),S("every"),&[c.func(v_callback_271,false,Some(this),&[v_confirmed_263])])?))){{
let v_restored_274=Cell::new(U);
store(&v_restored_274,c.wait(c.method(this,S("restoreR1ButtonRowIfUnchangedUnqueued"),&[c.val(v_button_258),v_groupAddress_259.get(),v_after_262.get(),v_before_261.get(),c.val(v_confirmed_263)])?)?);
let _={let obj=this;let key=S("lastStatus");c.set(obj,key,Null)?};
return Err(c.new_(c.global("Error"),&[{if c.truth(v_restored_274.get()){c.concat(&[S("The "),c.method(c.get(c.val(v_button_258),S("label"))?,S("toLowerCase"),&[])?,S(" assignment did not survive readback; the previous value was restored.")])}else{c.concat(&[S("The "),c.method(c.get(c.val(v_button_258),S("label"))?,S("toLowerCase"),&[])?,S(" assignment did not survive readback; the current row was left untouched.")])}}])?);
}}
c.assign(v_assignment_264,c.call(c.load("m_atk_index",super::m_atk_index::init,"atkDecodeButtonAssignment")?,U,&[c.method(c.val(v_confirmed_263),S("slice"),&[v_recordOffset_260.get(),c.add(v_recordOffset_260.get(),D(4.0))])?])?);
if c.truth(B(!c.truth(c.val(v_assignment_264)))){return Err(c.new_(c.global("Error"),&[S("The mouse returned a truncated button assignment.")])?);}
store(&v_cached_265,'v_opt_275: {c.get({let optional=c.get(this,S("lastStatus"))?;if optional.nil(){break 'v_opt_275 U;}optional},S("atkButtonMappings"))?});
if c.truth(B(!c.truth(v_cached_265.get()))){let _={let obj=this;let key=S("lastStatus");c.set(obj,key,Null)?};}
store(&v_buttons_266,c.method({let left=v_cached_265.get();if left.nil(){c.list(&[])}else{left}},S("map"),&[c.func(v_callback_276,false,Some(this),&[v_button_258,v_assignment_264])])?);
let _=c.method(this,S("patch"),&[c.obj(&[(S("atkButtonMappings"),v_buttons_266.get())])])?;
return Ok(c.val(v_assignment_264));
}
Ok(U)
}
// callback @ 792
fn v_callback_288(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_bytes_289=Cell::new(U);
store(&v_bytes_289,arg(args,0));
Ok({let left={let left=B(c.eq(c.get(v_bytes_289.get(),D(0.0))?,D(1.0)));if c.truth(left){B(c.eq(c.get(v_bytes_289.get(),D(1.0))?,D(1.0)))}else{left}};if c.truth(left){B(c.eq(c.get(v_bytes_289.get(),D(2.0))?,D(0.0)))}else{left}})
}
// AtkHidClient_assertR1KeepsLeftClickUnqueued @ 791
fn v_AtkHidClient_assertR1KeepsLeftClickUnqueued_279(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_index_280=Cell::new(U);
let v_record_281=Cell::new(U);
let v_groupAddress_282=Cell::new(U);
let v_group_283=Cell::new(U);
store(&v_index_280,arg(args,0));
store(&v_record_281,arg(args,1));
store(&v_groupAddress_282,arg(args,2));
store(&v_group_283,arg(args,3));
{
let v_isLeftClick_284=Cell::new(U);
let v_target_285=Cell::new(U);
let v_current_286=Cell::new(U);
let v_rows_287=Cell::new(U);
store(&v_isLeftClick_284,c.func(v_callback_288,false,Some(this),&[]));
store(&v_target_285,c.get(c.load("m_atk_index",super::m_atk_index::init,"ATK_R1_BUTTONS")?,v_index_280.get())?);
store(&v_current_286,c.method(v_group_283.get(),S("slice"),&[D(c.num(c.get(v_target_285.get(),S("address"))?)-c.num(v_groupAddress_282.get())),c.add(D(c.num(c.get(v_target_285.get(),S("address"))?)-c.num(v_groupAddress_282.get())),D(4.0))])?);
if c.truth({let left=B(!c.truth(c.call(v_isLeftClick_284.get(),U,&[v_current_286.get()])?));if !c.truth(left){c.call(v_isLeftClick_284.get(),U,&[v_record_281.get()])?}else{left}}){return Ok(U);}
store(&v_rows_287,c.new_(c.global("Map"),&[c.list(&[c.list(&[v_groupAddress_282.get(),v_group_283.get()])])])?);
{'v_loop_290: for elem in c.items(c.load("m_atk_index",super::m_atk_index::init,"ATK_R1_BUTTONS")?)?{c.step()?;let v_button_291=Cell::new(U);store(&v_button_291,elem);'v_loop_290_next: {{
let v_rowAddress_292=Cell::new(U);
let v_row_293=Cell::new(U);
if c.truth(B(c.eq(v_button_291.get(),v_target_285.get()))){break 'v_loop_290_next;}
store(&v_rowAddress_292,D(c.num(c.get(v_button_291.get(),S("address"))?)-c.num(D(c.num(D(c.num(c.get(v_button_291.get(),S("address"))?)-c.num(c.get(c.get(c.load("m_atk_index",super::m_atk_index::init,"ATK_R1_BUTTONS")?,D(0.0))?,S("address"))?)))%c.num(D(8.0))))));
store(&v_row_293,c.method(v_rows_287.get(),S("get"),&[v_rowAddress_292.get()])?);
if c.truth(B(c.eq(v_row_293.get(),U))){{

let _={store(&v_row_293,c.method(c.global("Array"),S("from"),&[c.wait(c.method(this,S("readUnqueued"),&[v_rowAddress_292.get(),D(8.0)])?)?])?)};
let _=c.method(v_rows_287.get(),S("set"),&[v_rowAddress_292.get(),v_row_293.get()])?;
}}
if c.truth(c.call(v_isLeftClick_284.get(),U,&[c.method(v_row_293.get(),S("slice"),&[D(c.num(c.get(v_button_291.get(),S("address"))?)-c.num(v_rowAddress_292.get())),c.add(D(c.num(c.get(v_button_291.get(),S("address"))?)-c.num(v_rowAddress_292.get())),D(4.0))])?])?){return Ok(U);}
}}}}
return Err(c.new_(c.global("Error"),&[S("Keep Left click on at least one button, or the mouse cannot click.")])?);
}
Ok(U)
}
// callback @ 827
fn v_callback_302(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_expected_297=caps[0];
let v_byte_303=Cell::new(U);
let v_offset_304=Cell::new(U);
store(&v_byte_303,arg(args,0));
store(&v_offset_304,arg(args,1));
Ok(B(c.eq(v_byte_303.get(),c.get(c.val(v_expected_297),v_offset_304.get())?)))
}
// AtkHidClient_restoreR1ButtonRowIfUnchangedUnqueued @ 813
fn v_AtkHidClient_restoreR1ButtonRowIfUnchangedUnqueued_294(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_button_295=Cell::new(U);
let v_groupAddress_296=Cell::new(U);
let v_expected_297=c.slot(U);
let v_before_298=Cell::new(U);
let v_currentRow_299=Cell::new(U);
store(&v_button_295,arg(args,0));
store(&v_groupAddress_296,arg(args,1));
c.assign(v_expected_297,arg(args,2));
store(&v_before_298,arg(args,3));
store(&v_currentRow_299,arg(args,4));
{
let v_current_300=Cell::new(U);
let _={let obj=this;let key=S("lastStatus");c.set(obj,key,Null)?};
store(&v_current_300,U);
if c.truth(v_currentRow_299.get()){{

let _={store(&v_current_300,c.list(&{let mut v_v_301=Vec::new();v_v_301.extend(c.items(v_currentRow_299.get())?);v_v_301}))};
}}else{{

{let result=match (||->Result<Flow,V>{{

let _={store(&v_current_300,c.method(c.global("Array"),S("from"),&[c.wait(c.method(this,S("readUnqueued"),&[v_groupAddress_296.get(),D(8.0)])?)?])?)};
}Ok(Flow::Next)})(){Err(caught)=>(||->Result<Flow,V>{{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("The "),c.method(c.get(v_button_295.get(),S("label"))?,S("toLowerCase"),&[])?,S(" assignment state is unknown because the row could not be read after a failed write. Re-read or re-upload the assignment before using this button.")])])?);
}Ok(Flow::Next)})(),other=>other};match result? {Flow::Next=>{},Flow::Return(v)=>{return Ok(v);},Flow::Break=>{unreachable!();},Flow::Continue=>{unreachable!();}}}
}}
if c.truth(c.method(v_current_300.get(),S("every"),&[c.func(v_callback_302,false,Some(this),&[v_expected_297])])?){{

let _=c.wait(c.method(this,S("restoreR1ButtonRowUnqueued"),&[v_button_295.get(),v_groupAddress_296.get(),v_before_298.get()])?)?;
return Ok(B(true));
}}
return Ok(B(false));
}
Ok(U)
}
// callback @ 838
fn v_callback_310(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_readback_309=caps[0];
let v_byte_311=Cell::new(U);
let v_index_312=Cell::new(U);
store(&v_byte_311,arg(args,0));
store(&v_index_312,arg(args,1));
Ok(B(c.eq(c.get(c.val(v_readback_309),v_index_312.get())?,v_byte_311.get())))
}
// AtkHidClient_restoreR1ButtonRowUnqueued @ 834
fn v_AtkHidClient_restoreR1ButtonRowUnqueued_305(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_button_306=Cell::new(U);
let v_groupAddress_307=Cell::new(U);
let v_before_308=Cell::new(U);
store(&v_button_306,arg(args,0));
store(&v_groupAddress_307,arg(args,1));
store(&v_before_308,arg(args,2));
{

{let result=match (||->Result<Flow,V>{{
let v_readback_309=c.slot(U);
let _=c.wait(c.method(this,S("writeUnqueued"),&[v_groupAddress_307.get(),v_before_308.get()])?)?;
c.assign(v_readback_309,c.method(c.global("Array"),S("from"),&[c.wait(c.method(this,S("readUnqueued"),&[v_groupAddress_307.get(),D(8.0)])?)?])?);
if c.truth(B(!c.truth(c.method(v_before_308.get(),S("every"),&[c.func(v_callback_310,false,Some(this),&[v_readback_309])])?))){return Err(c.new_(c.global("Error"),&[S("restore mismatch")])?);}
}Ok(Flow::Next)})(){Err(caught)=>(||->Result<Flow,V>{{

let _={let obj=this;let key=S("lastStatus");c.set(obj,key,Null)?};
return Err(c.new_(c.global("Error"),&[c.concat(&[S("The "),c.method(c.get(v_button_306.get(),S("label"))?,S("toLowerCase"),&[])?,S(" assignment could not be confirmed, and restoring its previous value failed.")])])?);
}Ok(Flow::Next)})(),other=>other};match result? {Flow::Next=>{},Flow::Return(v)=>{return Ok(v);},Flow::Break=>{unreachable!();},Flow::Continue=>{unreachable!();}}}
let _={let obj=this;let key=S("lastStatus");c.set(obj,key,Null)?};
}
Ok(U)
}
// callback @ 855
fn v_callback_316(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_reply_317=Cell::new(U);
store(&v_reply_317,arg(args,0));
Ok({let left={let left=B(c.eq(c.get(v_reply_317.get(),D(0.0))?,c.get(c.load("m_atk_index",super::m_atk_index::init,"ATK_COMPX_COMMAND")?,S("setCurrentConfig"))?));if c.truth(left){B(c.eq(c.get(v_reply_317.get(),D(1.0))?,D(0.0)))}else{left}};if c.truth(left){c.method(this,S("hasValidChecksum"),&[v_reply_317.get()])?}else{left}})
}
// AtkHidClient_sendA9SetProfile @ 853
fn v_AtkHidClient_sendA9SetProfile_313(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_profile_314=Cell::new(U);
store(&v_profile_314,arg(args,0));
{
let v_frame_315=Cell::new(U);
store(&v_frame_315,c.call(c.load("m_atk_index",super::m_atk_index::init,"atkBuildSetCurrentProfile")?,U,&[D(c.num(v_profile_314.get())-c.num(D(1.0)))])?);
let _=c.wait(c.method(this,S("exchangeUnqueued"),&[v_frame_315.get(),c.func(v_callback_316,false,Some(this),&[])])?)?;
}
Ok(U)
}
// callback @ 873
fn v_callback_319(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_current_320=Cell::new(U);
let v_other_321=Cell::new(U);
store(&v_current_320,c.add(c.wait(c.method(this,S("readR1CurrentProfileUnqueued"),&[])?)?,D(1.0)));
store(&v_other_321,{if c.truth(B(c.eq(v_current_320.get(),D(1.0)))){D(2.0)}else{D(1.0)}});
{let result=match (||->Result<Flow,V>{{
let v_selected_322=Cell::new(U);
let v_confirmed_323=Cell::new(U);
let _=c.wait(c.method(this,S("sendA9SetProfile"),&[v_other_321.get()])?)?;
let _=c.wait(c.call(c.load("m_drivers_atk_hid",super::m_drivers_atk_hid::init,"delay")?,U,&[D(180.0)])?)?;
store(&v_selected_322,c.add(c.wait(c.method(this,S("readR1CurrentProfileUnqueued"),&[])?)?,D(1.0)));
if c.truth(B(!c.eq(v_selected_322.get(),v_other_321.get()))){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("The mouse selected profile "),v_selected_322.get(),S(" instead of "),v_other_321.get(),S(" while saving.")])])?);
}}
let _=c.wait(c.method(this,S("sendA9SetProfile"),&[v_current_320.get()])?)?;
let _=c.wait(c.call(c.load("m_drivers_atk_hid",super::m_drivers_atk_hid::init,"delay")?,U,&[D(220.0)])?)?;
store(&v_confirmed_323,c.add(c.wait(c.method(this,S("readR1CurrentProfileUnqueued"),&[])?)?,D(1.0)));
if c.truth(B(!c.eq(v_confirmed_323.get(),v_current_320.get()))){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("The mouse returned to profile "),v_confirmed_323.get(),S(" instead of "),v_current_320.get(),S(".")])])?);
}}
return Ok(Flow::Return(U));
}Ok(Flow::Next)})(){Err(caught)=>(||->Result<Flow,V>{let v_error_324=Cell::new(U);store(&v_error_324,caught);{
let v_message_325=Cell::new(U);
let v_restoreNote_326=Cell::new(U);
let _={let obj=this;let key=S("lastStatus");c.set(obj,key,Null)?};
store(&v_message_325,{if c.truth(B(c.is_a(v_error_324.get(),c.global("Error")))){c.get(v_error_324.get(),S("message"))?}else{c.call(c.global("String"),U,&[v_error_324.get()])?}});
store(&v_restoreNote_326,S(""));
{let result=match (||->Result<Flow,V>{{
let v_restored_327=Cell::new(U);
let _=c.wait(c.method(this,S("sendA9SetProfile"),&[v_current_320.get()])?)?;
let _=c.wait(c.call(c.load("m_drivers_atk_hid",super::m_drivers_atk_hid::init,"delay")?,U,&[c.load("m_drivers_atk_hid",super::m_drivers_atk_hid::init,"R1_PROFILE_SWITCH_SETTLE_MS")?])?)?;
store(&v_restored_327,c.add(c.wait(c.method(this,S("readR1CurrentProfileUnqueued"),&[])?)?,D(1.0)));
if c.truth(B(!c.eq(v_restored_327.get(),v_current_320.get()))){{

let _={store(&v_restoreNote_326,c.concat(&[S(" Restoration to profile "),v_current_320.get(),S(" was not confirmed; the mouse reports profile "),v_restored_327.get(),S(".")]))};
}}
}Ok(Flow::Next)})(){Err(caught)=>(||->Result<Flow,V>{let v_restoreError_328=Cell::new(U);store(&v_restoreError_328,caught);{
let v_detail_329=Cell::new(U);
store(&v_detail_329,{if c.truth(B(c.is_a(v_restoreError_328.get(),c.global("Error")))){c.get(v_restoreError_328.get(),S("message"))?}else{c.call(c.global("String"),U,&[v_restoreError_328.get()])?}});
let _={store(&v_restoreNote_326,c.concat(&[S(" Restoration to profile "),v_current_320.get(),S(" could not be confirmed: "),v_detail_329.get(),S("")]))};
}Ok(Flow::Next)})(),other=>other};match result? {Flow::Next=>{},Flow::Return(v)=>{return Ok(Flow::Return(v));},Flow::Break=>{return Ok(Flow::Break);},Flow::Continue=>{return Ok(Flow::Continue);}}}
return Err(c.new_(c.global("Error"),&[c.concat(&[S(""),v_message_325.get(),S(""),v_restoreNote_326.get(),S("")])])?);
}Ok(Flow::Next)})(),other=>other};match result? {Flow::Next=>{},Flow::Return(v)=>{return Ok(v);},Flow::Break=>{unreachable!();},Flow::Continue=>{unreachable!();}}}
}
Ok(U)
}
// AtkHidClient_commitA9Settings @ 867
fn v_AtkHidClient_commitA9Settings_318(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

if c.truth(B(!c.truth(c.method(this,S("isA9Ultimate"),&[])?))){return Ok(U);}
{let result=match (||->Result<Flow,V>{{

let _=c.wait(c.method(this,S("run"),&[c.func(v_callback_319,true,Some(this),&[])])?)?;
}Ok(Flow::Next)})(){Err(caught)=>(||->Result<Flow,V>{let v_error_330=Cell::new(U);store(&v_error_330,caught);{
let v_message_331=Cell::new(U);
let _={let obj=this;let key=S("lastStatus");c.set(obj,key,Null)?};
store(&v_message_331,{if c.truth(B(c.is_a(v_error_330.get(),c.global("Error")))){c.get(v_error_330.get(),S("message"))?}else{c.call(c.global("String"),U,&[v_error_330.get()])?}});
return Err(c.new_(c.global("Error"),&[c.concat(&[S("The setting was applied, but saving it to onboard storage failed: "),v_message_331.get(),S("")])])?);
}Ok(Flow::Next)})(),other=>other};match result? {Flow::Next=>{},Flow::Return(v)=>{return Ok(v);},Flow::Break=>{unreachable!();},Flow::Continue=>{unreachable!();}}}
}
Ok(U)
}
// callback @ 934
fn v_callback_339(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_profile_333=caps[0];


{

let _=c.wait(c.method(this,S("sendA9SetProfile"),&[c.val(v_profile_333)])?)?;
let _=c.wait(c.call(c.load("m_drivers_atk_hid",super::m_drivers_atk_hid::init,"delay")?,U,&[c.load("m_drivers_atk_hid",super::m_drivers_atk_hid::init,"R1_PROFILE_SWITCH_SETTLE_MS")?])?)?;
return Ok(c.add(c.wait(c.method(this,S("readR1CurrentProfileUnqueued"),&[])?)?,D(1.0)));
}
Ok(U)
}
// callback @ 949
fn v_callback_342(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_frame_336=caps[0];
let v_byte_343=Cell::new(U);
let v_index_344=Cell::new(U);
store(&v_byte_343,arg(args,0));
store(&v_index_344,arg(args,1));
Ok(B(c.eq(v_byte_343.get(),c.get(c.val(v_frame_336),v_index_344.get())?)))
}
// callback @ 948
fn v_callback_340(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_frame_336=caps[0];
let v_reply_341=Cell::new(U);
store(&v_reply_341,arg(args,0));
Ok({let left=B(c.eq(c.get(v_reply_341.get(),S("length"))?,c.get(c.val(v_frame_336),S("length"))?));if c.truth(left){c.method(v_reply_341.get(),S("every"),&[c.func(v_callback_342,false,Some(this),&[v_frame_336])])?}else{left}})
}
// AtkHidClient_setR1ActiveProfile @ 923
fn v_AtkHidClient_setR1ActiveProfile_332(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_profile_333=c.slot(U);
c.assign(v_profile_333,arg(args,0));
{
let v_receiver_334=Cell::new(U);
let v_receiverEcho_335=Cell::new(U);
let v_frame_336=c.slot(U);
let v_confirmed_337=Cell::new(U);
let _=c.wait(c.method(this,S("identify"),&[])?)?;
store(&v_receiver_334,c.method(this,S("usesVerifiedR1ProMaxReceiverTransport"),&[])?);
store(&v_receiverEcho_335,{let left=c.method(this,S("usesR1CompxReceiver"),&[])?;if !c.truth(left){v_receiver_334.get()}else{left}});
if c.truth({let left={let left=B(!c.truth(c.method(this,S("usesVerifiedR1WiredTransport"),&[])?));if c.truth(left){B(!c.truth(v_receiverEcho_335.get()))}else{left}};if c.truth(left){B(!c.truth(c.method(this,S("isA9Ultimate"),&[])?))}else{left}}){{

return Err(c.new_(c.global("Error"),&[S("R1 profile switching is not available on this connection.")])?);
}}
if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[c.val(v_profile_333)])?));if !c.truth(left){B(c.cmp(c.val(v_profile_333),D(1.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(c.val(v_profile_333),c.load("m_atk_index",super::m_atk_index::init,"ATK_R1_PROFILE_COUNT")?)>0.0)}else{left}}){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("R1 profile must be between 1 and "),c.load("m_atk_index",super::m_atk_index::init,"ATK_R1_PROFILE_COUNT")?,S(".")])])?);
}}
if c.truth(c.method(this,S("isA9Ultimate"),&[])?){{
let v_confirmed_338=Cell::new(U);
store(&v_confirmed_338,c.wait(c.method(this,S("run"),&[c.func(v_callback_339,true,Some(this),&[v_profile_333])])?)?);
if c.truth(B(!c.eq(v_confirmed_338.get(),c.val(v_profile_333)))){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("The mouse kept profile "),v_confirmed_338.get(),S(" instead of "),c.val(v_profile_333),S(".")])])?);
}}
let _={let obj=this;let key=S("lastStatus");c.set(obj,key,Null)?};
return Ok(v_confirmed_338.get());
}}
c.assign(v_frame_336,c.call(c.load("m_atk_index",super::m_atk_index::init,"atkBuildSetCurrentProfile")?,U,&[D(c.num(c.val(v_profile_333))-c.num(D(1.0)))])?);
if c.truth(v_receiverEcho_335.get()){{

{let result=match (||->Result<Flow,V>{{

let _=c.wait(c.method(this,S("exchange"),&[c.val(v_frame_336),c.func(v_callback_340,false,Some(this),&[v_frame_336])])?)?;
}Ok(Flow::Next)})(){Err(caught)=>(||->Result<Flow,V>{let v_error_345=Cell::new(U);store(&v_error_345,caught);{

if c.truth(B(!c.truth(c.method(this,S("usesR1CompxReceiver"),&[])?))){return Err(v_error_345.get());}
}Ok(Flow::Next)})(),other=>other};match result? {Flow::Next=>{},Flow::Return(v)=>{return Ok(v);},Flow::Break=>{unreachable!();},Flow::Continue=>{unreachable!();}}}
}}else{{

let _=c.wait(c.method(this,S("send"),&[c.val(v_frame_336)])?)?;
}}
let _=c.wait(c.call(c.load("m_drivers_atk_hid",super::m_drivers_atk_hid::init,"delay")?,U,&[c.load("m_drivers_atk_hid",super::m_drivers_atk_hid::init,"R1_PROFILE_SWITCH_SETTLE_MS")?])?)?;
store(&v_confirmed_337,c.add(c.wait(c.method(this,S("readR1CurrentProfile"),&[])?)?,D(1.0)));
if c.truth(B(!c.eq(v_confirmed_337.get(),c.val(v_profile_333)))){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("The mouse kept profile "),v_confirmed_337.get(),S(" instead of "),c.val(v_profile_333),S(".")])])?);
}}
let _={let obj=this;let key=S("lastStatus");c.set(obj,key,Null)?};
return Ok(v_confirmed_337.get());
}
Ok(U)
}
// callback @ 976
fn v_callback_352(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_frame_353=Cell::new(U);
store(&v_frame_353,arg(args,0));
Ok({let left={let left={let left=B(c.eq(c.get(v_frame_353.get(),D(0.0))?,c.get(c.load("m_atk_index",super::m_atk_index::init,"ATK_COMPX_COMMAND")?,S("getWirelessMouseOnline"))?));if c.truth(left){B(c.eq(c.get(v_frame_353.get(),D(1.0))?,D(0.0)))}else{left}};if c.truth(left){B(c.cmp(c.get(v_frame_353.get(),D(4.0))?,D(1.0))>=0.0)}else{left}};if c.truth(left){c.method(this,S("hasValidChecksum"),&[v_frame_353.get()])?}else{left}})
}
// callback @ 984
fn v_callback_354(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(Null)
}
// callback @ 983
fn v_callback_355(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_frame_356=Cell::new(U);
store(&v_frame_356,arg(args,0));
Ok({let left={let left={let left=B(c.eq(c.get(v_frame_356.get(),D(0.0))?,c.get(c.load("m_atk_index",super::m_atk_index::init,"ATK_COMPX_COMMAND")?,S("getWirelessDonglePairResult"))?));if c.truth(left){B(c.eq(c.get(v_frame_356.get(),D(1.0))?,D(0.0)))}else{left}};if c.truth(left){B(c.cmp(c.get(v_frame_356.get(),D(4.0))?,D(2.0))>=0.0)}else{left}};if c.truth(left){c.method(this,S("hasValidChecksum"),&[v_frame_356.get()])?}else{left}})
}
// AtkHidClient_readR1ReceiverInfo @ 970
fn v_AtkHidClient_readR1ReceiverInfo_346(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_r1_347=Cell::new(U);
let v_onlineReply_348=Cell::new(U);
let v_online_349=Cell::new(U);
let v_pairingReply_350=Cell::new(U);
let v_pairing_351=Cell::new(U);
let _=c.wait(c.method(this,S("identify"),&[])?)?;
store(&v_r1_347,{let left=c.method(this,S("isR1"),&[])?;if c.truth(left){c.method(this,S("usesR1LiveSettings"),&[])?}else{left}});
if c.truth({let left=B(!c.truth(v_r1_347.get()));if c.truth(left){B(!c.truth(c.method(this,S("usesA9UltimateReceiverTelemetry"),&[])?))}else{left}}){{

return Err(c.new_(c.global("Error"),&[S("Receiver telemetry is available only through a supported wireless receiver.")])?);
}}
store(&v_onlineReply_348,c.wait(c.method(this,S("exchange"),&[c.call(c.load("m_endgame_gear_wireless",super::m_endgame_gear_wireless::init,"weBuildCmdPayload")?,U,&[c.get(c.load("m_atk_index",super::m_atk_index::init,"ATK_COMPX_COMMAND")?,S("getWirelessMouseOnline"))?])?,c.func(v_callback_352,false,Some(this),&[])])?)?);
store(&v_online_349,c.call(c.load("m_atk_index",super::m_atk_index::init,"atkDecodeReceiverStatus")?,U,&[c.method(v_onlineReply_348.get(),S("subarray"),&[c.load("m_drivers_atk_hid",super::m_drivers_atk_hid::init,"DATA_OFFSET")?])?])?);
if c.truth(B(!c.truth(v_online_349.get()))){return Err(c.new_(c.global("Error"),&[S("The receiver returned a truncated online-status reply.")])?);}
store(&v_pairingReply_350,{if c.truth(v_r1_347.get()){c.wait(c.method(c.method(this,S("exchange"),&[c.call(c.load("m_endgame_gear_wireless",super::m_endgame_gear_wireless::init,"weBuildCmdPayload")?,U,&[c.get(c.load("m_atk_index",super::m_atk_index::init,"ATK_COMPX_COMMAND")?,S("getWirelessDonglePairResult"))?])?,c.func(v_callback_355,false,Some(this),&[])])?,S("catch"),&[c.func(v_callback_354,false,Some(this),&[])])?)?}else{Null}});
store(&v_pairing_351,{if c.truth(v_pairingReply_350.get()){c.call(c.load("m_atk_index",super::m_atk_index::init,"atkDecodePairingStatus")?,U,&[c.method(v_pairingReply_350.get(),S("subarray"),&[c.load("m_drivers_atk_hid",super::m_drivers_atk_hid::init,"DATA_OFFSET")?])?])?}else{Null}});
return Ok({let v_obj_357=c.obj(&[]);c.copy(v_obj_357,v_online_349.get())?;
c.set(v_obj_357,S("pairingStatus"),{let left='v_opt_358: {c.get({let optional=v_pairing_351.get();if optional.nil(){break 'v_opt_358 U;}optional},S("status"))?};if left.nil(){Null}else{left}})?;
c.set(v_obj_357,S("pairingSecondsRemaining"),{let left='v_opt_359: {c.get({let optional=v_pairing_351.get();if optional.nil(){break 'v_opt_359 U;}optional},S("secondsRemaining"))?};if left.nil(){Null}else{left}})?;v_obj_357});
}
Ok(U)
}
// callback @ 998
fn v_callback_363(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_frame_364=Cell::new(U);
store(&v_frame_364,arg(args,0));
Ok({let left={let left=B(c.eq(c.get(v_frame_364.get(),D(0.0))?,c.get(c.load("m_atk_index",super::m_atk_index::init,"ATK_COMPX_COMMAND")?,S("setWirelessDonglePair"))?));if c.truth(left){B(c.eq(c.get(v_frame_364.get(),D(1.0))?,D(0.0)))}else{left}};if c.truth(left){c.method(this,S("hasValidChecksum"),&[v_frame_364.get()])?}else{left}})
}
// AtkHidClient_startR1ReceiverPairing @ 993
fn v_AtkHidClient_startR1ReceiverPairing_360(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_cid_361=Cell::new(U);
let v_mid_362=Cell::new(U);
store(&v_cid_361,arg(args,0));
store(&v_mid_362,arg(args,1));
{

let _=c.wait(c.method(this,S("identify"),&[])?)?;
if c.truth({let left=B(!c.eq(c.get(c.get(this,S("device"))?,S("vendorId"))?,c.get(c.load("m_drivers_vendors",super::m_drivers_vendors::init,"VENDOR_ID")?,S("vgn"))?));if !c.truth(left){B(!c.eq(c.get(c.get(this,S("device"))?,S("productId"))?,c.load("m_drivers_atk_hid",super::m_drivers_atk_hid::init,"VXE_R1_COMPX_RECEIVER_PID")?))}else{left}}){{

return Err(c.new_(c.global("Error"),&[S("R1 receiver pairing is available only through the verified VXE Mouse 1K Dongle.")])?);
}}
let _=c.wait(c.method(this,S("exchange"),&[c.call(c.load("m_atk_index",super::m_atk_index::init,"atkBuildReceiverPairRequest")?,U,&[v_cid_361.get(),v_mid_362.get()])?,c.func(v_callback_363,false,Some(this),&[])])?)?;
}
Ok(U)
}
// callback @ 1027
fn v_callback_372(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_pollingRateHz_366=caps[0];
let v_hertz_373=Cell::new(U);
let v_v_374=arg(args,0);store(&v_hertz_373,c.get(v_v_374,D(1.0))?);
Ok(B(c.eq(v_hertz_373.get(),c.val(v_pollingRateHz_366))))
}
// callback @ 1033
fn v_callback_375(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_encoded_370=caps[0];


{
let v_system_376=Cell::new(U);
store(&v_system_376,c.method(c.global("Array"),S("from"),&[c.wait(c.method(this,S("readUnqueued"),&[c.get(c.load("m_drivers_atk_hid",super::m_drivers_atk_hid::init,"REGISTER")?,S("system"))?,c.load("m_drivers_atk_hid",super::m_drivers_atk_hid::init,"R1_SYSTEM_ROW_LENGTH")?])?)?])?);
let _=c.method(v_system_376.get(),S("splice"),&{let mut v_v_377=Vec::new();v_v_377.push(D(0.0));v_v_377.push(D(2.0));v_v_377.extend(c.items(c.call(c.load("m_endgame_gear_wireless",super::m_endgame_gear_wireless::init,"wePackScalarPair")?,U,&[c.get(c.val(v_encoded_370),D(0.0))?])?)?);v_v_377})?;
let _=c.wait(c.method(this,S("writeUnqueued"),&[c.get(c.load("m_drivers_atk_hid",super::m_drivers_atk_hid::init,"REGISTER")?,S("system"))?,v_system_376.get()])?)?;
let _=c.wait(c.call(c.load("m_drivers_atk_hid",super::m_drivers_atk_hid::init,"delay")?,U,&[c.load("m_drivers_atk_hid",super::m_drivers_atk_hid::init,"R1_LIVE_WRITE_SETTLE_MS")?])?)?;
return Ok(c.method(this,S("decodePollingRate"),&[c.get(c.wait(c.method(this,S("readUnqueued"),&[c.get(c.load("m_drivers_atk_hid",super::m_drivers_atk_hid::init,"REGISTER")?,S("system"))?,c.load("m_drivers_atk_hid",super::m_drivers_atk_hid::init,"SYSTEM_LENGTH")?])?)?,D(0.0))?])?);
}
Ok(U)
}
// callback @ 1048
fn v_callback_378(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_pollingRateHz_366=caps[0];
let v_hertz_379=Cell::new(U);
let v_v_380=arg(args,0);store(&v_hertz_379,c.get(v_v_380,D(1.0))?);
Ok(B(c.eq(v_hertz_379.get(),c.val(v_pollingRateHz_366))))
}
// callback @ 1056
fn v_callback_382(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_encoded_367=caps[0];


{
let v_system_383=Cell::new(U);
store(&v_system_383,c.method(c.global("Array"),S("from"),&[c.wait(c.method(this,S("readUnqueued"),&[c.get(c.load("m_drivers_atk_hid",super::m_drivers_atk_hid::init,"REGISTER")?,S("system"))?,c.load("m_drivers_atk_hid",super::m_drivers_atk_hid::init,"R1_SYSTEM_ROW_LENGTH")?])?)?])?);
let _=c.method(v_system_383.get(),S("splice"),&{let mut v_v_384=Vec::new();v_v_384.push(D(0.0));v_v_384.push(D(2.0));v_v_384.extend(c.items(c.call(c.load("m_endgame_gear_wireless",super::m_endgame_gear_wireless::init,"wePackScalarPair")?,U,&[c.get(c.val(v_encoded_367),D(0.0))?])?)?);v_v_384})?;
let _=c.wait(c.method(this,S("writeR1ProMaxReceiverSystemUnqueued"),&[v_system_383.get()])?)?;
let _=c.wait(c.call(c.load("m_drivers_atk_hid",super::m_drivers_atk_hid::init,"delay")?,U,&[c.load("m_drivers_atk_hid",super::m_drivers_atk_hid::init,"R1_LIVE_WRITE_SETTLE_MS")?])?)?;
return Ok(c.method(this,S("decodePollingRate"),&[c.get(c.wait(c.method(this,S("readUnqueued"),&[c.get(c.load("m_drivers_atk_hid",super::m_drivers_atk_hid::init,"REGISTER")?,S("system"))?,c.load("m_drivers_atk_hid",super::m_drivers_atk_hid::init,"SYSTEM_LENGTH")?])?)?,D(0.0))?])?);
}
Ok(U)
}
// AtkHidClient_setPollingRate @ 1006
fn v_AtkHidClient_setPollingRate_365(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_pollingRateHz_366=c.slot(U);
c.assign(v_pollingRateHz_366,arg(args,0));
{
let v_encoded_367=c.slot(U);
let v_confirmed_368=Cell::new(U);
if c.truth({let left=c.method(this,S("usesAtk1kReceiver"),&[])?;if c.truth(left){B(!c.truth(c.method(c.method(this,S("getSupportedPollingRates"),&[])?,S("includes"),&[c.val(v_pollingRateHz_366)])?))}else{left}}){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("This receiver does not support "),c.val(v_pollingRateHz_366),S(" Hz.")])])?);
}}
if c.truth(B(!c.truth(c.method(this,S("usesR1LiveSettings"),&[])?))){let _=c.wait(c.method(this,S("identify"),&[])?)?;}
if c.truth(B(c.cmp(c.val(v_pollingRateHz_366),{let left='v_opt_369: {c.get({let optional=c.get(this,S("product"))?;if optional.nil(){break 'v_opt_369 U;}optional},S("maxPollingHz"))?};if left.nil(){D(f64::INFINITY)}else{left}})>0.0)){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("This mouse does not support "),c.val(v_pollingRateHz_366),S(" Hz.")])])?);
}}
if c.truth({let left=c.method(this,S("usesNearlinkLink"),&[])?;if c.truth(left){B(c.cmp(c.val(v_pollingRateHz_366),D(1000.0))>0.0)}else{left}}){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("This NearLink connection does not support "),c.val(v_pollingRateHz_366),S(" Hz.")])])?);
}}
if c.truth(c.method(this,S("usesR1SystemRowPolling"),&[])?){{
let v_encoded_370=c.slot(U);
let v_confirmed_371=Cell::new(U);
if c.truth(B(!c.truth(c.method(c.method(this,S("getSupportedPollingRates"),&[])?,S("includes"),&[c.val(v_pollingRateHz_366)])?))){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("This receiver does not support "),c.val(v_pollingRateHz_366),S(" Hz.")])])?);
}}
c.assign(v_encoded_370,c.method(c.load("m_drivers_atk_hid",super::m_drivers_atk_hid::init,"POLLING_RATES")?,S("find"),&[c.func(v_callback_372,false,Some(this),&[v_pollingRateHz_366])])?);
if c.truth(B(!c.truth(c.val(v_encoded_370)))){return Err(c.new_(c.global("Error"),&[c.concat(&[S("This mouse does not support "),c.val(v_pollingRateHz_366),S(" Hz.")])])?);}
store(&v_confirmed_371,c.wait(c.method(this,S("run"),&[c.func(v_callback_375,true,Some(this),&[v_encoded_370])])?)?);
if c.truth(B(!c.eq(v_confirmed_371.get(),c.val(v_pollingRateHz_366)))){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("The mouse kept "),v_confirmed_371.get(),S(" Hz instead of "),c.val(v_pollingRateHz_366),S(" Hz.")])])?);
}}
let _=c.method(this,S("patch"),&[c.obj(&[(S("pollingRateHz"),v_confirmed_371.get())])])?;
return Ok(v_confirmed_371.get());
}}
if c.truth(c.method(this,S("usesR1LiveSettings"),&[])?){return Ok(c.wait(c.method(this,S("setR1PollingRate"),&[c.val(v_pollingRateHz_366)])?)?);}
c.assign(v_encoded_367,c.method(c.load("m_drivers_atk_hid",super::m_drivers_atk_hid::init,"POLLING_RATES")?,S("find"),&[c.func(v_callback_378,false,Some(this),&[v_pollingRateHz_366])])?);
if c.truth(B(!c.truth(c.val(v_encoded_367)))){return Err(c.new_(c.global("Error"),&[c.concat(&[S("This mouse does not support "),c.val(v_pollingRateHz_366),S(" Hz.")])])?);}
if c.truth(c.method(this,S("usesVerifiedR1ProMaxReceiverTransport"),&[])?){{
let v_confirmed_381=Cell::new(U);
store(&v_confirmed_381,c.wait(c.method(this,S("run"),&[c.func(v_callback_382,true,Some(this),&[v_encoded_367])])?)?);
if c.truth(B(!c.eq(v_confirmed_381.get(),c.val(v_pollingRateHz_366)))){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("The mouse kept "),v_confirmed_381.get(),S(" Hz instead of "),c.val(v_pollingRateHz_366),S(" Hz.")])])?);
}}
let _=c.method(this,S("patch"),&[c.obj(&[(S("pollingRateHz"),v_confirmed_381.get())])])?;
return Ok(v_confirmed_381.get());
}}
let _=c.wait(c.method(this,S("write"),&[c.get(c.load("m_drivers_atk_hid",super::m_drivers_atk_hid::init,"REGISTER")?,S("system"))?,c.call(c.load("m_endgame_gear_wireless",super::m_endgame_gear_wireless::init,"wePackScalarPair")?,U,&[c.get(c.val(v_encoded_367),D(0.0))?])?])?)?;
if c.truth(c.method(this,S("isR1"),&[])?){let _=c.wait(c.call(c.load("m_drivers_atk_hid",super::m_drivers_atk_hid::init,"delay")?,U,&[c.load("m_drivers_atk_hid",super::m_drivers_atk_hid::init,"R1_LIVE_WRITE_SETTLE_MS")?])?)?;}
store(&v_confirmed_368,c.method(this,S("decodePollingRate"),&[c.get(c.wait(c.method(this,S("read"),&[c.get(c.load("m_drivers_atk_hid",super::m_drivers_atk_hid::init,"REGISTER")?,S("system"))?,c.load("m_drivers_atk_hid",super::m_drivers_atk_hid::init,"SYSTEM_LENGTH")?])?)?,D(0.0))?])?);
if c.truth(B(!c.eq(v_confirmed_368.get(),c.val(v_pollingRateHz_366)))){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("The mouse kept "),v_confirmed_368.get(),S(" Hz instead of "),c.val(v_pollingRateHz_366),S(" Hz.")])])?);
}}
let _=c.method(this,S("patch"),&[c.obj(&[(S("pollingRateHz"),v_confirmed_368.get())])])?;
let _=c.wait(c.method(this,S("commitA9Settings"),&[])?)?;
return Ok(v_confirmed_368.get());
}
Ok(U)
}
// AtkHidClient_setDpi @ 1080
fn v_AtkHidClient_setDpi_385(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_dpi_386=Cell::new(U);
let v_dpiY_387=Cell::new(U);
store(&v_dpi_386,arg(args,0));
let v_v_388=arg(args,1);store(&v_dpiY_387,if v_v_388.undef(){v_dpi_386.get()}else{v_v_388});
{
let v_sensor_389=Cell::new(U);
let v_options_390=Cell::new(U);
let v_index_391=Cell::new(U);
let v_stage_392=Cell::new(U);
let v_confirmed_393=Cell::new(U);
let _=c.wait(c.method(this,S("identify"),&[])?)?;
store(&v_sensor_389,c.method(this,S("sensorKey"),&[])?);
store(&v_options_390,{if c.truth(v_sensor_389.get()){c.call(c.load("m_atk_index",super::m_atk_index::init,"atkDpiOptionsForSensor")?,U,&[v_sensor_389.get()])?}else{Null}});
{'v_loop_394: for elem in c.items(c.list(&[v_dpi_386.get(),v_dpiY_387.get()]))?{c.step()?;let v_value_395=Cell::new(U);store(&v_value_395,elem);'v_loop_394_next: {{

if c.truth({let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_value_395.get()])?));if !c.truth(left){{if c.truth(v_options_390.get()){B(!c.truth(c.method(v_options_390.get(),S("includes"),&[v_value_395.get()])?))}else{{let left=B(c.cmp(v_value_395.get(),c.load("m_drivers_atk_hid",super::m_drivers_atk_hid::init,"DPI_MIN")?)<0.0);if !c.truth(left){B(c.cmp(v_value_395.get(),c.load("m_drivers_atk_hid",super::m_drivers_atk_hid::init,"DPI_MAX")?)>0.0)}else{left}}}}}else{left}}){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S(""),c.method(v_value_395.get(),S("toLocaleString"),&[S("en-US")])?,S(" is not a supported DPI value.")])])?);
}}
}}}}
store(&v_index_391,c.method(this,S("stageIndex"),&[c.wait(c.method(this,S("read"),&[c.get(c.load("m_drivers_atk_hid",super::m_drivers_atk_hid::init,"REGISTER")?,S("system"))?,c.load("m_drivers_atk_hid",super::m_drivers_atk_hid::init,"SYSTEM_LENGTH")?])?)?])?);
store(&v_stage_392,{if c.truth(v_sensor_389.get()){c.call(c.load("m_atk_index",super::m_atk_index::init,"atkPackDpiStageForSensor")?,U,&[v_sensor_389.get(),v_dpi_386.get(),v_dpiY_387.get()])?}else{c.call(c.load("m_atk_index",super::m_atk_index::init,"atkPackDpiStage")?,U,&[v_dpi_386.get(),v_dpiY_387.get()])?}});
if c.truth(B(!c.truth(v_stage_392.get()))){return Err(c.new_(c.global("Error"),&[c.concat(&[S(""),c.method(v_dpi_386.get(),S("toLocaleString"),&[S("en-US")])?,S(" DPI is not representable by this sensor.")])])?);}
if c.truth(c.method(this,S("usesVerifiedR1ProMaxReceiverTransport"),&[])?){{

let _=c.wait(c.method(this,S("writeR1ProMaxReceiverDpiStage"),&[v_index_391.get(),v_stage_392.get()])?)?;
}}else{if c.truth(c.method(this,S("usesR1CompxReceiver"),&[])?){{

let _=c.wait(c.method(this,S("writeR1GroupDpiStage"),&[v_index_391.get(),v_stage_392.get()])?)?;
}}else{{

let _=c.wait(c.method(this,S("write"),&[c.method(this,S("dpiAddress"),&[v_index_391.get()])?,v_stage_392.get()])?)?;
}}}
store(&v_confirmed_393,c.wait(c.method(this,S("readDpiStage"),&[v_index_391.get()])?)?);
if c.truth({let left=B(!c.eq(c.get(v_confirmed_393.get(),S("x"))?,v_dpi_386.get()));if !c.truth(left){B(!c.eq(c.get(v_confirmed_393.get(),S("y"))?,v_dpiY_387.get()))}else{left}}){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("The mouse kept "),c.method(c.get(v_confirmed_393.get(),S("x"))?,S("toLocaleString"),&[S("en-US")])?,S(" DPI instead of "),c.method(v_dpi_386.get(),S("toLocaleString"),&[S("en-US")])?,S(".")])])?);
}}
let _=c.method(this,S("patch"),&[c.obj(&[(S("dpi"),c.get(v_confirmed_393.get(),S("x"))?),
(S("dpiY"),c.get(v_confirmed_393.get(),S("y"))?)])])?;
let _=c.wait(c.method(this,S("commitA9Settings"),&[])?)?;
return Ok(c.get(v_confirmed_393.get(),S("x"))?);
}
Ok(U)
}
// callback @ 1124
fn v_callback_405(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_count_397=caps[0];
let v_current_406=Cell::new(U);
store(&v_current_406,arg(args,0));
{
let v_row_407=Cell::new(U);
let v_previousActive_408=Cell::new(U);
let v_active_409=Cell::new(U);
store(&v_row_407,c.method(c.global("Array"),S("from"),&[v_current_406.get()])?);
store(&v_previousActive_408,c.method(c.global("Math"),S("min"),&[c.get(v_row_407.get(),D(4.0))?,D(c.num(c.method(c.global("Math"),S("max"),&[c.get(v_row_407.get(),D(2.0))?,D(1.0)])?)-c.num(D(1.0)))])?);
store(&v_active_409,c.method(c.global("Math"),S("min"),&[v_previousActive_408.get(),D(c.num(c.val(v_count_397))-c.num(D(1.0)))])?);
let _=c.method(v_row_407.get(),S("splice"),&{let mut v_v_410=Vec::new();v_v_410.push(D(2.0));v_v_410.push(D(2.0));v_v_410.extend(c.items(c.call(c.load("m_endgame_gear_wireless",super::m_endgame_gear_wireless::init,"wePackScalarPair")?,U,&[c.val(v_count_397)])?)?);v_v_410})?;
let _=c.method(v_row_407.get(),S("splice"),&{let mut v_v_411=Vec::new();v_v_411.push(D(4.0));v_v_411.push(D(2.0));v_v_411.extend(c.items(c.call(c.load("m_endgame_gear_wireless",super::m_endgame_gear_wireless::init,"wePackScalarPair")?,U,&[v_active_409.get()])?)?);v_v_411})?;
return Ok(c.obj(&[(S("row"),v_row_407.get()),
(S("active"),v_active_409.get())]));
}
Ok(U)
}
// callback @ 1135
fn v_callback_413(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_buildRow_398=caps[0];


{
let v_built_414=Cell::new(U);
store(&v_built_414,c.call(c.val(v_buildRow_398),U,&[c.wait(c.method(this,S("readUnqueued"),&[c.get(c.load("m_drivers_atk_hid",super::m_drivers_atk_hid::init,"REGISTER")?,S("system"))?,D(10.0)])?)?])?);
let _=c.wait(c.method(this,S("writeR1ProMaxReceiverSystemUnqueued"),&[c.get(v_built_414.get(),S("row"))?])?)?;
return Ok(c.obj(&[(S("active"),c.get(v_built_414.get(),S("active"))?),
(S("confirmed"),c.wait(c.method(this,S("readUnqueued"),&[c.get(c.load("m_drivers_atk_hid",super::m_drivers_atk_hid::init,"REGISTER")?,S("system"))?,D(10.0)])?)?)]));
}
Ok(U)
}
// callback @ 1148
fn v_callback_416(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_buildRow_398=caps[0];


{
let v_built_417=Cell::new(U);
store(&v_built_417,c.call(c.val(v_buildRow_398),U,&[c.wait(c.method(this,S("readUnqueued"),&[c.get(c.load("m_drivers_atk_hid",super::m_drivers_atk_hid::init,"REGISTER")?,S("system"))?,D(10.0)])?)?])?);
let _=c.wait(c.method(this,S("writeUnqueued"),&[c.get(c.load("m_drivers_atk_hid",super::m_drivers_atk_hid::init,"REGISTER")?,S("system"))?,c.get(v_built_417.get(),S("row"))?])?)?;
return Ok(c.obj(&[(S("active"),c.get(v_built_417.get(),S("active"))?),
(S("confirmed"),c.wait(c.method(this,S("readUnqueued"),&[c.get(c.load("m_drivers_atk_hid",super::m_drivers_atk_hid::init,"REGISTER")?,S("system"))?,D(10.0)])?)?)]));
}
Ok(U)
}
// AtkHidClient_setDpiStageCount @ 1110
fn v_AtkHidClient_setDpiStageCount_396(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_count_397=c.slot(U);
c.assign(v_count_397,arg(args,0));
{
let v_buildRow_398=c.slot(U);
let v_active_399=Cell::new(U);
let v_confirmedSystem_400=Cell::new(U);
let v_confirmedCount_401=Cell::new(U);
let v_confirmedActive_402=Cell::new(U);
let v_stages_403=Cell::new(U);
let v_activeStage_404=Cell::new(U);
let _=c.wait(c.method(this,S("identify"),&[])?)?;
if c.truth({let left={let left={let left=B(!c.truth(c.method(this,S("usesVerifiedR1WiredTransport"),&[])?));if c.truth(left){B(!c.truth(c.method(this,S("usesVerifiedR1ProMaxReceiverTransport"),&[])?))}else{left}};if c.truth(left){B(!c.truth(c.method(this,S("usesR1CompxReceiver"),&[])?))}else{left}};if c.truth(left){B(!c.truth(c.method(this,S("isA9Ultimate"),&[])?))}else{left}}){{

return Err(c.new_(c.global("Error"),&[S("R1 DPI stage count editing is not available on this connection.")])?);
}}
if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[c.val(v_count_397)])?));if !c.truth(left){B(c.cmp(c.val(v_count_397),D(1.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(c.val(v_count_397),c.load("m_drivers_atk_hid",super::m_drivers_atk_hid::init,"R1_MAX_DPI_STAGES")?)>0.0)}else{left}}){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("DPI stage count must be between 1 and "),c.load("m_drivers_atk_hid",super::m_drivers_atk_hid::init,"R1_MAX_DPI_STAGES")?,S(".")])])?);
}}
c.assign(v_buildRow_398,c.func(v_callback_405,false,Some(this),&[v_count_397]));
store(&v_active_399,U);
store(&v_confirmedSystem_400,U);
if c.truth(c.method(this,S("usesVerifiedR1ProMaxReceiverTransport"),&[])?){{
let v_result_412=Cell::new(U);
store(&v_result_412,c.wait(c.method(this,S("run"),&[c.func(v_callback_413,true,Some(this),&[v_buildRow_398])])?)?);
let _={store(&v_active_399,c.get(v_result_412.get(),S("active"))?)};
let _={store(&v_confirmedSystem_400,c.get(v_result_412.get(),S("confirmed"))?)};
}}else{{
let v_result_415=Cell::new(U);
store(&v_result_415,c.wait(c.method(this,S("run"),&[c.func(v_callback_416,true,Some(this),&[v_buildRow_398])])?)?);
let _={store(&v_active_399,c.get(v_result_415.get(),S("active"))?)};
let _={store(&v_confirmedSystem_400,c.get(v_result_415.get(),S("confirmed"))?)};
}}
store(&v_confirmedCount_401,c.method(this,S("stageCount"),&[v_confirmedSystem_400.get()])?);
store(&v_confirmedActive_402,c.method(this,S("stageIndex"),&[v_confirmedSystem_400.get()])?);
if c.truth({let left=B(!c.eq(v_confirmedCount_401.get(),c.val(v_count_397)));if !c.truth(left){B(!c.eq(v_confirmedActive_402.get(),v_active_399.get()))}else{left}}){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("The mouse kept "),v_confirmedCount_401.get(),S(" DPI stages with stage "),c.add(v_confirmedActive_402.get(),D(1.0)),S(" active instead of "),c.val(v_count_397),S(".")])])?);
}}
store(&v_stages_403,c.list(&[]));
store(&v_activeStage_404,Null);
{let v_index_419=Cell::new(U);store(&v_index_419,D(0.0));'v_loop_418: while c.truth(B(c.cmp(v_index_419.get(),v_confirmedCount_401.get())<0.0)){c.step()?;'v_loop_418_next: {{
let v_stage_420=Cell::new(U);
store(&v_stage_420,c.wait(c.method(this,S("readDpiStage"),&[v_index_419.get()])?)?);
let _=c.method(v_stages_403.get(),S("push"),&[c.get(v_stage_420.get(),S("x"))?])?;
if c.truth(B(c.eq(v_index_419.get(),v_confirmedActive_402.get()))){let _={store(&v_activeStage_404,v_stage_420.get())};}
}}let _={let old=v_index_419.get();let new=c.add(old,D(1.0));store(&v_index_419,new);new};}}
if c.truth(B(!c.truth(v_activeStage_404.get()))){return Err(c.new_(c.global("Error"),&[S("The active DPI stage could not be read back.")])?);}
let _=c.method(this,S("patch"),&[c.obj(&[(S("dpiStages"),v_stages_403.get()),
(S("activeDpiStage"),v_confirmedActive_402.get()),
(S("dpi"),c.get(v_activeStage_404.get(),S("x"))?),
(S("dpiY"),c.get(v_activeStage_404.get(),S("y"))?)])])?;
let _=c.wait(c.method(this,S("commitA9Settings"),&[])?)?;
return Ok(v_confirmedCount_401.get());
}
Ok(U)
}
// callback @ 1190
fn v_callback_427(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_index_422=caps[0];
let v_row_428=Cell::new(U);
store(&v_row_428,arg(args,0));
{
let v_count_429=Cell::new(U);
store(&v_count_429,c.method(this,S("stageCount"),&[v_row_428.get()])?);
if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[c.val(v_index_422)])?));if !c.truth(left){B(c.cmp(c.val(v_index_422),D(0.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(c.val(v_index_422),v_count_429.get())>=0.0)}else{left}}){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("DPI stage must be between 1 and "),v_count_429.get(),S(".")])])?);
}}
}
Ok(U)
}
// callback @ 1200
fn v_callback_430(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_assertStage_424=caps[0];
let v_index_422=caps[1];


{
let v_current_431=Cell::new(U);
let v_row_432=Cell::new(U);
let v_confirmedSystem_433=Cell::new(U);
store(&v_current_431,c.wait(c.method(this,S("readUnqueued"),&[c.get(c.load("m_drivers_atk_hid",super::m_drivers_atk_hid::init,"REGISTER")?,S("system"))?,c.load("m_drivers_atk_hid",super::m_drivers_atk_hid::init,"R1_SYSTEM_ROW_LENGTH")?])?)?);
let _=c.call(c.val(v_assertStage_424),U,&[v_current_431.get()])?;
store(&v_row_432,c.method(c.global("Array"),S("from"),&[v_current_431.get()])?);
let _=c.method(v_row_432.get(),S("splice"),&{let mut v_v_434=Vec::new();v_v_434.push(D(4.0));v_v_434.push(D(2.0));v_v_434.extend(c.items(c.call(c.load("m_endgame_gear_wireless",super::m_endgame_gear_wireless::init,"wePackScalarPair")?,U,&[c.val(v_index_422)])?)?);v_v_434})?;
let _=c.wait(c.method(this,S("writeR1ProMaxReceiverSystemUnqueued"),&[v_row_432.get()])?)?;
store(&v_confirmedSystem_433,c.wait(c.method(this,S("readUnqueued"),&[c.get(c.load("m_drivers_atk_hid",super::m_drivers_atk_hid::init,"REGISTER")?,S("system"))?,c.load("m_drivers_atk_hid",super::m_drivers_atk_hid::init,"R1_SYSTEM_ROW_LENGTH")?])?)?);
return Ok(c.call(c.load("m_endgame_gear_wireless",super::m_endgame_gear_wireless::init,"weUnpackScalarPair")?,U,&[c.get(v_confirmedSystem_433.get(),D(4.0))?,c.get(v_confirmedSystem_433.get(),D(5.0))?])?);
}
Ok(U)
}
// callback @ 1213
fn v_callback_435(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_assertStage_424=caps[0];
let v_index_422=caps[1];


{
let v_pair_436=Cell::new(U);
let _=c.call(c.val(v_assertStage_424),U,&[c.wait(c.method(this,S("readUnqueued"),&[c.get(c.load("m_drivers_atk_hid",super::m_drivers_atk_hid::init,"REGISTER")?,S("system"))?,c.load("m_drivers_atk_hid",super::m_drivers_atk_hid::init,"SYSTEM_LENGTH")?])?)?])?;
let _=c.wait(c.method(this,S("writeUnqueued"),&[c.add(c.get(c.load("m_drivers_atk_hid",super::m_drivers_atk_hid::init,"REGISTER")?,S("system"))?,D(4.0)),c.call(c.load("m_endgame_gear_wireless",super::m_endgame_gear_wireless::init,"wePackScalarPair")?,U,&[c.val(v_index_422)])?])?)?;
store(&v_pair_436,c.wait(c.method(this,S("readUnqueued"),&[c.add(c.get(c.load("m_drivers_atk_hid",super::m_drivers_atk_hid::init,"REGISTER")?,S("system"))?,D(4.0)),D(2.0)])?)?);
return Ok(c.call(c.load("m_endgame_gear_wireless",super::m_endgame_gear_wireless::init,"weUnpackScalarPair")?,U,&[c.get(v_pair_436.get(),D(0.0))?,c.get(v_pair_436.get(),D(1.0))?])?);
}
Ok(U)
}
// AtkHidClient_setActiveDpiStage @ 1180
fn v_AtkHidClient_setActiveDpiStage_421(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_index_422=c.slot(U);
c.assign(v_index_422,arg(args,0));
{
let v_receiver_423=Cell::new(U);
let v_assertStage_424=c.slot(U);
let v_confirmed_425=Cell::new(U);
let v_stage_426=Cell::new(U);
let _=c.wait(c.method(this,S("identify"),&[])?)?;
if c.truth({let left={let left={let left=c.method(this,S("isR1"),&[])?;if c.truth(left){B(!c.truth(c.method(this,S("usesVerifiedR1WiredTransport"),&[])?))}else{left}};if c.truth(left){B(!c.truth(c.method(this,S("usesVerifiedR1ProMaxReceiverTransport"),&[])?))}else{left}};if c.truth(left){B(!c.truth(c.method(this,S("usesR1CompxReceiver"),&[])?))}else{left}}){{

return Err(c.new_(c.global("Error"),&[S("R1 DPI stage selection is not available on this connection.")])?);
}}
store(&v_receiver_423,c.method(this,S("usesVerifiedR1ProMaxReceiverTransport"),&[])?);
c.assign(v_assertStage_424,c.func(v_callback_427,false,Some(this),&[v_index_422]));
store(&v_confirmed_425,U);
if c.truth(v_receiver_423.get()){{

let _={store(&v_confirmed_425,c.wait(c.method(this,S("run"),&[c.func(v_callback_430,true,Some(this),&[v_assertStage_424,v_index_422])])?)?)};
}}else{{

let _={store(&v_confirmed_425,c.wait(c.method(this,S("run"),&[c.func(v_callback_435,true,Some(this),&[v_assertStage_424,v_index_422])])?)?)};
}}
if c.truth(B(!c.eq(v_confirmed_425.get(),c.val(v_index_422)))){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("The mouse kept DPI stage "),c.add({let left=v_confirmed_425.get();if left.nil(){D(0.0)}else{left}},D(1.0)),S(" instead of "),c.add(c.val(v_index_422),D(1.0)),S(".")])])?);
}}
store(&v_stage_426,c.wait(c.method(this,S("readDpiStage"),&[c.val(v_index_422)])?)?);
let _=c.method(this,S("patch"),&[c.obj(&[(S("activeDpiStage"),v_confirmed_425.get()),
(S("dpi"),c.get(v_stage_426.get(),S("x"))?),
(S("dpiY"),c.get(v_stage_426.get(),S("y"))?)])])?;
let _=c.wait(c.method(this,S("commitA9Settings"),&[])?)?;
return Ok(v_confirmed_425.get());
}
Ok(U)
}
// AtkHidClient_setDpiStageValue @ 1232
fn v_AtkHidClient_setDpiStageValue_437(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_index_438=Cell::new(U);
let v_dpi_439=Cell::new(U);
store(&v_index_438,arg(args,0));
store(&v_dpi_439,arg(args,1));
{
let v_system_440=Cell::new(U);
let v_count_441=Cell::new(U);
let v_sensor_442=Cell::new(U);
let v_options_443=Cell::new(U);
let v_packed_444=Cell::new(U);
let v_confirmed_445=Cell::new(U);
let v_dpiStages_446=Cell::new(U);
let v_active_447=Cell::new(U);
let _=c.wait(c.method(this,S("identify"),&[])?)?;
if c.truth({let left={let left={let left=c.method(this,S("isR1"),&[])?;if c.truth(left){B(!c.truth(c.method(this,S("usesVerifiedR1WiredTransport"),&[])?))}else{left}};if c.truth(left){B(!c.truth(c.method(this,S("usesVerifiedR1ProMaxReceiverTransport"),&[])?))}else{left}};if c.truth(left){B(!c.truth(c.method(this,S("usesR1CompxReceiver"),&[])?))}else{left}}){{

return Err(c.new_(c.global("Error"),&[S("R1 DPI stage editing is not available on this connection.")])?);
}}
store(&v_system_440,c.wait(c.method(this,S("read"),&[c.get(c.load("m_drivers_atk_hid",super::m_drivers_atk_hid::init,"REGISTER")?,S("system"))?,c.load("m_drivers_atk_hid",super::m_drivers_atk_hid::init,"SYSTEM_LENGTH")?])?)?);
store(&v_count_441,c.method(this,S("stageCount"),&[v_system_440.get()])?);
if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_index_438.get()])?));if !c.truth(left){B(c.cmp(v_index_438.get(),D(0.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_index_438.get(),v_count_441.get())>=0.0)}else{left}}){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("DPI stage must be between 1 and "),v_count_441.get(),S(".")])])?);
}}
store(&v_sensor_442,c.method(this,S("sensorKey"),&[])?);
store(&v_options_443,{if c.truth(v_sensor_442.get()){c.call(c.load("m_atk_index",super::m_atk_index::init,"atkDpiOptionsForSensor")?,U,&[v_sensor_442.get()])?}else{c.method(this,S("getDpiOptions"),&[])?}});
if c.truth({let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_dpi_439.get()])?));if !c.truth(left){B(!c.truth(c.method(v_options_443.get(),S("includes"),&[v_dpi_439.get()])?))}else{left}}){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S(""),c.method(v_dpi_439.get(),S("toLocaleString"),&[S("en-US")])?,S(" is not a supported DPI value.")])])?);
}}
store(&v_packed_444,{if c.truth(v_sensor_442.get()){c.call(c.load("m_atk_index",super::m_atk_index::init,"atkPackDpiStageForSensor")?,U,&[v_sensor_442.get(),v_dpi_439.get(),v_dpi_439.get()])?}else{c.call(c.load("m_atk_index",super::m_atk_index::init,"atkPackDpiStage")?,U,&[v_dpi_439.get(),v_dpi_439.get()])?}});
if c.truth(B(!c.truth(v_packed_444.get()))){return Err(c.new_(c.global("Error"),&[c.concat(&[S(""),c.method(v_dpi_439.get(),S("toLocaleString"),&[S("en-US")])?,S(" DPI is not representable by this sensor.")])])?);}
if c.truth(c.method(this,S("usesVerifiedR1ProMaxReceiverTransport"),&[])?){{

let _=c.wait(c.method(this,S("writeR1ProMaxReceiverDpiStage"),&[v_index_438.get(),v_packed_444.get()])?)?;
}}else{if c.truth(c.method(this,S("usesR1CompxReceiver"),&[])?){{

let _=c.wait(c.method(this,S("writeR1GroupDpiStage"),&[v_index_438.get(),v_packed_444.get()])?)?;
}}else{{

let _=c.wait(c.method(this,S("write"),&[c.method(this,S("dpiAddress"),&[v_index_438.get()])?,v_packed_444.get()])?)?;
}}}
store(&v_confirmed_445,c.wait(c.method(this,S("readDpiStage"),&[v_index_438.get()])?)?);
if c.truth({let left=B(!c.eq(c.get(v_confirmed_445.get(),S("x"))?,v_dpi_439.get()));if !c.truth(left){B(!c.eq(c.get(v_confirmed_445.get(),S("y"))?,v_dpi_439.get()))}else{left}}){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("The mouse kept "),c.method(c.get(v_confirmed_445.get(),S("x"))?,S("toLocaleString"),&[S("en-US")])?,S(" DPI instead of "),c.method(v_dpi_439.get(),S("toLocaleString"),&[S("en-US")])?,S(".")])])?);
}}
store(&v_dpiStages_446,{let left='v_opt_448: {{let recv=c.get({let optional=c.get(this,S("lastStatus"))?;if optional.nil(){break 'v_opt_448 U;}optional},S("dpiStages"))?;if recv.nil(){break 'v_opt_448 U;}c.method(recv,S("slice"),&[])?}};if left.nil(){c.list(&[])}else{left}});
{'v_loop_449: while c.truth(B(c.cmp(c.get(v_dpiStages_446.get(),S("length"))?,v_count_441.get())<0.0)){c.step()?;'v_loop_449_next: {let _=c.method(v_dpiStages_446.get(),S("push"),&[{let left=c.method(v_dpiStages_446.get(),S("at"),&[D(-c.num(D(1.0)))])?;if left.nil(){v_dpi_439.get()}else{left}}])?;}}}
let _={let obj=v_dpiStages_446.get();let key=v_index_438.get();c.set(obj,key,c.get(v_confirmed_445.get(),S("x"))?)?};
store(&v_active_447,{let left='v_opt_450: {c.get({let optional=c.get(this,S("lastStatus"))?;if optional.nil(){break 'v_opt_450 U;}optional},S("activeDpiStage"))?};if left.nil(){c.method(this,S("stageIndex"),&[v_system_440.get()])?}else{left}});
let _=c.method(this,S("patch"),&[{let v_obj_451=c.obj(&[]);c.set(v_obj_451,S("dpiStages"),v_dpiStages_446.get())?;
c.copy(v_obj_451,{if c.truth(B(c.eq(v_active_447.get(),v_index_438.get()))){c.obj(&[(S("dpi"),c.get(v_confirmed_445.get(),S("x"))?),
(S("dpiY"),c.get(v_confirmed_445.get(),S("y"))?)])}else{c.obj(&[])}})?;v_obj_451}])?;
let _=c.wait(c.method(this,S("commitA9Settings"),&[])?)?;
return Ok(c.get(v_confirmed_445.get(),S("x"))?);
}
Ok(U)
}
// AtkHidClient_setDpiStageColor @ 1278
fn v_AtkHidClient_setDpiStageColor_452(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_index_453=Cell::new(U);
let v_color_454=Cell::new(U);
store(&v_index_453,arg(args,0));
store(&v_color_454,arg(args,1));
{
let v_rgb_455=Cell::new(U);
let v_count_456=Cell::new(U);
let v_groupAddress_457=Cell::new(U);
let v_group_458=Cell::new(U);
let v_confirmedGroup_459=Cell::new(U);
let v_confirmed_460=Cell::new(U);
let v_dpiStageColors_461=Cell::new(U);
let _=c.wait(c.method(this,S("identify"),&[])?)?;
if c.truth({let left={let left=B(!c.truth(c.method(this,S("usesVerifiedR1WiredTransport"),&[])?));if c.truth(left){B(!c.truth(c.method(this,S("usesVerifiedR1ProMaxReceiverTransport"),&[])?))}else{left}};if c.truth(left){B(!c.truth(c.method(this,S("isA9Ultimate"),&[])?))}else{left}}){{

return Err(c.new_(c.global("Error"),&[S("DPI stage colors are not available on this connection.")])?);
}}
store(&v_rgb_455,c.call(c.load("m_drivers_atk_hid",super::m_drivers_atk_hid::init,"parseHexColor")?,U,&[v_color_454.get()])?);
store(&v_count_456,c.method(this,S("stageCount"),&[c.wait(c.method(this,S("read"),&[c.get(c.load("m_drivers_atk_hid",super::m_drivers_atk_hid::init,"REGISTER")?,S("system"))?,c.load("m_drivers_atk_hid",super::m_drivers_atk_hid::init,"SYSTEM_LENGTH")?])?)?])?);
if c.truth({let left={let left={let left=B(!c.truth(v_rgb_455.get()));if !c.truth(left){B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_index_453.get()])?))}else{left}};if !c.truth(left){B(c.cmp(v_index_453.get(),D(0.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_index_453.get(),v_count_456.get())>=0.0)}else{left}}){{

return Err(c.new_(c.global("Error"),&[S("The DPI stage or colour is invalid.")])?);
}}
store(&v_groupAddress_457,c.add(c.get(c.load("m_drivers_atk_hid",super::m_drivers_atk_hid::init,"REGISTER")?,S("dpiColorBase"))?,D(c.num(c.method(c.global("Math"),S("floor"),&[D(c.num(v_index_453.get())/c.num(D(2.0)))])?)*c.num(c.load("m_drivers_atk_hid",super::m_drivers_atk_hid::init,"R1_DPI_COLOR_GROUP_LENGTH")?))));
store(&v_group_458,c.method(c.global("Array"),S("from"),&[c.wait(c.method(this,S("read"),&[v_groupAddress_457.get(),c.load("m_drivers_atk_hid",super::m_drivers_atk_hid::init,"R1_DPI_COLOR_GROUP_LENGTH")?])?)?])?);
let _=c.method(v_group_458.get(),S("splice"),&{let mut v_v_462=Vec::new();v_v_462.push(D(c.num(D(c.num(v_index_453.get())%c.num(D(2.0))))*c.num(D(4.0))));v_v_462.push(D(4.0));v_v_462.extend(c.items(c.call(c.load("m_drivers_atk_hid",super::m_drivers_atk_hid::init,"packRgb")?,U,&[v_rgb_455.get()])?)?);v_v_462})?;
if c.truth(c.method(this,S("usesVerifiedR1ProMaxReceiverTransport"),&[])?){{

let _=c.wait(c.method(this,S("writeR1ProMaxReceiverDpiColorGroup"),&[v_groupAddress_457.get(),v_group_458.get()])?)?;
}}else{{

let _=c.wait(c.method(this,S("write"),&[v_groupAddress_457.get(),v_group_458.get()])?)?;
}}
store(&v_confirmedGroup_459,c.wait(c.method(this,S("read"),&[v_groupAddress_457.get(),c.load("m_drivers_atk_hid",super::m_drivers_atk_hid::init,"R1_DPI_COLOR_GROUP_LENGTH")?])?)?);
store(&v_confirmed_460,c.call(c.load("m_drivers_atk_hid",super::m_drivers_atk_hid::init,"unpackRgb")?,U,&[c.method(v_confirmedGroup_459.get(),S("subarray"),&[D(c.num(D(c.num(v_index_453.get())%c.num(D(2.0))))*c.num(D(4.0))),D(c.num(c.add(D(c.num(v_index_453.get())%c.num(D(2.0))),D(1.0)))*c.num(D(4.0)))])?])?);
if c.truth(B(!c.eq(v_confirmed_460.get(),c.method(v_color_454.get(),S("toLowerCase"),&[])?))){return Err(c.new_(c.global("Error"),&[c.concat(&[S("The mouse kept "),{let left=v_confirmed_460.get();if left.nil(){S("an invalid colour")}else{left}},S(" instead of "),v_color_454.get(),S(".")])])?);}
store(&v_dpiStageColors_461,{let left='v_opt_463: {{let recv=c.get({let optional=c.get(this,S("lastStatus"))?;if optional.nil(){break 'v_opt_463 U;}optional},S("dpiStageColors"))?;if recv.nil(){break 'v_opt_463 U;}c.method(recv,S("slice"),&[])?}};if left.nil(){c.list(&[])}else{left}});
{'v_loop_464: while c.truth(B(c.cmp(c.get(v_dpiStageColors_461.get(),S("length"))?,v_count_456.get())<0.0)){c.step()?;'v_loop_464_next: {let _=c.method(v_dpiStageColors_461.get(),S("push"),&[S("#000000")])?;}}}
let _={let obj=v_dpiStageColors_461.get();let key=v_index_453.get();c.set(obj,key,v_confirmed_460.get())?};
let _=c.method(this,S("patch"),&[c.obj(&[(S("dpiStageColors"),v_dpiStageColors_461.get())])])?;
let _=c.wait(c.method(this,S("commitA9Settings"),&[])?)?;
return Ok(v_confirmed_460.get());
}
Ok(U)
}
// callback @ 1316
fn v_callback_470(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_enabled_466=caps[0];
let v_block_471=Cell::new(U);
store(&v_block_471,arg(args,0));
{

let _=c.method(v_block_471.get(),S("splice"),&{let mut v_v_472=Vec::new();v_v_472.push(D(4.0));v_v_472.push(D(2.0));v_v_472.extend(c.items(c.call(c.load("m_endgame_gear_wireless",super::m_endgame_gear_wireless::init,"wePackScalarPair")?,U,&[{if c.truth(c.val(v_enabled_466)){D(1.0)}else{D(0.0)}}])?)?);v_v_472})?;
}
Ok(U)
}
// AtkHidClient_setPerformanceMode @ 1311
fn v_AtkHidClient_setPerformanceMode_465(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_enabled_466=c.slot(U);
c.assign(v_enabled_466,arg(args,0));
{
let v_change_467=Cell::new(U);
let v_confirmed_468=Cell::new(U);
let v_value_469=Cell::new(U);
let _=c.wait(c.method(this,S("identify"),&[])?)?;
if c.truth({let left=c.method(this,S("isR1Pro"),&[])?;if !c.truth(left){c.method(this,S("isA9Ultimate"),&[])?}else{left}}){{

return Err(c.new_(c.global("Error"),&[S("Performance mode is not available on this connection.")])?);
}}
store(&v_change_467,c.func(v_callback_470,false,Some(this),&[v_enabled_466]));
store(&v_confirmed_468,{if c.truth(c.method(this,S("usesVerifiedR1ProMaxReceiverTransport"),&[])?){c.wait(c.method(this,S("writeR1ProMaxReceiverPerformanceBlock"),&[v_change_467.get()])?)?}else{c.wait(c.method(this,S("writePerformanceBlock"),&[v_change_467.get()])?)?}});
store(&v_value_469,B(c.eq(c.call(c.load("m_endgame_gear_wireless",super::m_endgame_gear_wireless::init,"weUnpackScalarPair")?,U,&[c.get(v_confirmed_468.get(),D(4.0))?,c.get(v_confirmed_468.get(),D(5.0))?])?,D(1.0))));
if c.truth(B(!c.eq(v_value_469.get(),c.val(v_enabled_466)))){return Err(c.new_(c.global("Error"),&[c.concat(&[S("The mouse left performance mode "),{if c.truth(v_value_469.get()){S("on")}else{S("off")}},S(".")])])?);}
let _=c.method(this,S("patch"),&[c.obj(&[(S("performanceMode"),v_value_469.get())])])?;
return Ok(v_value_469.get());
}
Ok(U)
}
// callback @ 1341
fn v_callback_481(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_frame_477=caps[0];
let v_byte_482=Cell::new(U);
let v_index_483=Cell::new(U);
store(&v_byte_482,arg(args,0));
store(&v_index_483,arg(args,1));
Ok(B(c.eq(v_byte_482.get(),c.get(c.val(v_frame_477),v_index_483.get())?)))
}
// callback @ 1340
fn v_callback_479(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_frame_477=caps[0];
let v_reply_480=Cell::new(U);
store(&v_reply_480,arg(args,0));
Ok({let left=B(c.eq(c.get(v_reply_480.get(),S("length"))?,c.get(c.val(v_frame_477),S("length"))?));if c.truth(left){c.method(v_reply_480.get(),S("every"),&[c.func(v_callback_481,false,Some(this),&[v_frame_477])])?}else{left}})
}
// callback @ 1351
fn v_callback_484(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(c.method(this,S("readLongRangeMode"),&[])?)
}
// callback @ 1351
fn v_callback_485(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_enabled_474=caps[0];
let v_value_486=Cell::new(U);
store(&v_value_486,arg(args,0));
Ok(B(c.eq(v_value_486.get(),c.val(v_enabled_474))))
}
// AtkHidClient_setLongRangeMode @ 1328
fn v_AtkHidClient_setLongRangeMode_473(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_enabled_474=c.slot(U);
c.assign(v_enabled_474,arg(args,0));
{
let v_receiver_475=Cell::new(U);
let v_a9Receiver_476=Cell::new(U);
let v_frame_477=c.slot(U);
let v_confirmed_478=Cell::new(U);
let _=c.wait(c.method(this,S("identify"),&[])?)?;
if c.truth(B(c.eq(c.get(c.method(this,S("features"),&[])?,S("noFarDistance"))?,B(true)))){{

return Err(c.new_(c.global("Error"),&[S("This mouse does not support long-range mode.")])?);
}}
store(&v_receiver_475,c.method(this,S("usesVerifiedR1ProMaxReceiverTransport"),&[])?);
store(&v_a9Receiver_476,{let left=c.method(this,S("isA9Ultimate"),&[])?;if c.truth(left){c.method(this,S("isWireless"),&[])?}else{left}});
if c.truth({let left={let left=B(!c.truth(c.method(this,S("usesVerifiedR1WiredTransport"),&[])?));if c.truth(left){B(!c.truth(v_receiver_475.get()))}else{left}};if c.truth(left){B(!c.truth(v_a9Receiver_476.get()))}else{left}}){{

return Err(c.new_(c.global("Error"),&[S("Long-range mode is not available on this connection.")])?);
}}
c.assign(v_frame_477,c.call(c.load("m_endgame_gear_wireless",super::m_endgame_gear_wireless::init,"weBuildCmdPayload")?,U,&[c.load("m_drivers_atk_hid",super::m_drivers_atk_hid::init,"SET_LONG_RANGE_COMMAND")?,c.list(&[D(0.0),D(0.0),D(0.0),D(10.0),{if c.truth(c.val(v_enabled_474)){D(1.0)}else{D(0.0)}}])])?);
if c.truth(v_receiver_475.get()){{

let _=c.wait(c.method(this,S("exchange"),&[c.val(v_frame_477),c.func(v_callback_479,false,Some(this),&[v_frame_477])])?)?;
}}else{{

let _=c.wait(c.method(this,S("send"),&[c.val(v_frame_477)])?)?;
}}
let _=c.wait(c.call(c.load("m_drivers_atk_hid",super::m_drivers_atk_hid::init,"delay")?,U,&[c.load("m_drivers_atk_hid",super::m_drivers_atk_hid::init,"WRITE_SETTLE_MS")?])?)?;
if c.truth(v_a9Receiver_476.get()){let _=c.wait(c.call(c.load("m_drivers_atk_hid",super::m_drivers_atk_hid::init,"delay")?,U,&[D(20.0)])?)?;}
store(&v_confirmed_478,U);
{let result=match (||->Result<Flow,V>{{

let _={store(&v_confirmed_478,c.wait(c.method(this,S("readBackUntil"),&[c.func(v_callback_484,false,Some(this),&[]),c.func(v_callback_485,false,Some(this),&[v_enabled_474])])?)?)};
}Ok(Flow::Next)})(){Err(caught)=>(||->Result<Flow,V>{let v_error_487=Cell::new(U);store(&v_error_487,caught);{

let _={let obj=this;let key=S("lastStatus");c.set(obj,key,Null)?};
return Err(v_error_487.get());
}Ok(Flow::Next)})(),other=>other};match result? {Flow::Next=>{},Flow::Return(v)=>{return Ok(v);},Flow::Break=>{unreachable!();},Flow::Continue=>{unreachable!();}}}
if c.truth(B(!c.eq(v_confirmed_478.get(),c.val(v_enabled_474)))){{

let _={let obj=this;let key=S("lastStatus");c.set(obj,key,Null)?};
return Err(c.new_(c.global("Error"),&[c.concat(&[S("The mouse left long-range mode "),{if c.truth(v_confirmed_478.get()){S("on")}else{S("off")}},S(".")])])?);
}}
let _=c.method(this,S("patch"),&[c.obj(&[(S("longRangeMode"),v_confirmed_478.get())])])?;
return Ok(v_confirmed_478.get());
}
Ok(U)
}
// AtkHidClient_isF1Ultimate @ 1365
fn v_AtkHidClient_isF1Ultimate_488(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(B(c.eq(c.get(this,S("product"))?,c.get(c.load("m_drivers_atk_products",super::m_drivers_atk_products::init,"ATK_PRODUCTS")?,S("1,8"))?)));
}
Ok(U)
}
// callback @ 1374
fn v_callback_492(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(Null)
}
// callback @ 1375
fn v_callback_493(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(Null)
}
// AtkHidClient_readF1Extras @ 1373
fn v_AtkHidClient_readF1Extras_489(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_performance_490=Cell::new(U);
let v_system_491=Cell::new(U);
store(&v_performance_490,c.wait(c.method(c.method(this,S("read"),&[c.load("m_atk_index",super::m_atk_index::init,"ATK_SENSOR_PERFORMANCE_REGISTER")?,D(6.0)])?,S("catch"),&[c.func(v_callback_492,false,Some(this),&[])])?)?);
store(&v_system_491,c.wait(c.method(c.method(this,S("read"),&[c.get(c.load("m_drivers_atk_hid",super::m_drivers_atk_hid::init,"REGISTER")?,S("system"))?,D(10.0)])?,S("catch"),&[c.func(v_callback_493,false,Some(this),&[])])?)?);
return Ok(c.obj(&[(S("sensorMode"),{if c.truth(v_performance_490.get()){c.call(c.load("m_atk_index",super::m_atk_index::init,"atkDecodeSensorMode")?,U,&[v_performance_490.get()])?}else{Null}}),
(S("antiMistouchMs"),{if c.truth(v_system_491.get()){c.call(c.load("m_atk_index",super::m_atk_index::init,"atkDecodeAntiMistouch")?,U,&[c.get(v_system_491.get(),c.load("m_atk_index",super::m_atk_index::init,"ATK_ANTI_MISTOUCH_OFFSET")?)?,c.get(v_system_491.get(),c.add(c.load("m_atk_index",super::m_atk_index::init,"ATK_ANTI_MISTOUCH_OFFSET")?,D(1.0)))?])?}else{Null}})]));
}
Ok(U)
}
// callback @ 1399
fn v_callback_499(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_row_496=caps[0];


{
let v_current_500=Cell::new(U);
store(&v_current_500,c.method(c.global("Array"),S("from"),&[c.wait(c.method(this,S("readUnqueued"),&[c.load("m_atk_index",super::m_atk_index::init,"ATK_SENSOR_PERFORMANCE_REGISTER")?,D(6.0)])?)?])?);
let _=c.method(v_current_500.get(),S("splice"),&{let mut v_v_501=Vec::new();v_v_501.push(D(4.0));v_v_501.push(D(2.0));v_v_501.extend(c.items(c.method(c.val(v_row_496),S("slice"),&[D(4.0),D(6.0)])?)?);v_v_501})?;
let _=c.wait(c.method(this,S("writeUnqueued"),&[c.load("m_atk_index",super::m_atk_index::init,"ATK_SENSOR_PERFORMANCE_REGISTER")?,v_current_500.get()])?)?;
let _=c.wait(c.call(c.load("m_drivers_atk_hid",super::m_drivers_atk_hid::init,"delay")?,U,&[D(30.0)])?)?;
return Ok(c.call(c.load("m_atk_index",super::m_atk_index::init,"atkDecodeSensorMode")?,U,&[c.wait(c.method(this,S("readUnqueued"),&[c.load("m_atk_index",super::m_atk_index::init,"ATK_SENSOR_PERFORMANCE_REGISTER")?,D(6.0)])?)?])?);
}
Ok(U)
}
// AtkHidClient_setAtkSensorMode @ 1384
fn v_AtkHidClient_setAtkSensorMode_494(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_mode_495=Cell::new(U);
store(&v_mode_495,arg(args,0));
{
let v_row_496=c.slot(U);
let v_confirmed_497=Cell::new(U);
let _=c.wait(c.method(this,S("identify"),&[])?)?;
if c.truth({let left=B(!c.truth(c.method(this,S("isF1Ultimate"),&[])?));if c.truth(left){B(!c.truth(c.method(this,S("isA9Ultimate"),&[])?))}else{left}}){{

return Err(c.new_(c.global("Error"),&[S("Sensor modes are not available on this connection.")])?);
}}
c.assign(v_row_496,c.call(c.load("m_atk_index",super::m_atk_index::init,"atkPackSensorMode")?,U,&[v_mode_495.get()])?);
if c.truth(B(!c.truth(c.val(v_row_496)))){return Err(c.new_(c.global("Error"),&[S("Sensor mode must be 0, 1, or 2.")])?);}
if c.truth(c.method(this,S("isA9Ultimate"),&[])?){{
let v_confirmed_498=Cell::new(U);
store(&v_confirmed_498,U);
{let result=match (||->Result<Flow,V>{{

let _={store(&v_confirmed_498,c.wait(c.method(this,S("run"),&[c.func(v_callback_499,true,Some(this),&[v_row_496])])?)?)};
}Ok(Flow::Next)})(){Err(caught)=>(||->Result<Flow,V>{let v_error_502=Cell::new(U);store(&v_error_502,caught);{

let _={let obj=this;let key=S("lastStatus");c.set(obj,key,Null)?};
return Err(v_error_502.get());
}Ok(Flow::Next)})(),other=>other};match result? {Flow::Next=>{},Flow::Return(v)=>{return Ok(v);},Flow::Break=>{unreachable!();},Flow::Continue=>{unreachable!();}}}
if c.truth(B(!c.eq(v_confirmed_498.get(),v_mode_495.get()))){{

let _={let obj=this;let key=S("lastStatus");c.set(obj,key,Null)?};
return Err(c.new_(c.global("Error"),&[c.concat(&[S("The mouse kept sensor mode "),v_confirmed_498.get(),S(" instead of "),v_mode_495.get(),S(".")])])?);
}}
let _=c.method(this,S("patch"),&[c.obj(&[(S("atkSensorMode"),v_confirmed_498.get())])])?;
let _=c.wait(c.method(this,S("commitA9Settings"),&[])?)?;
return Ok(v_confirmed_498.get());
}}
let _=c.wait(c.method(this,S("write"),&[c.load("m_atk_index",super::m_atk_index::init,"ATK_SENSOR_PERFORMANCE_REGISTER")?,c.val(v_row_496)])?)?;
store(&v_confirmed_497,c.call(c.load("m_atk_index",super::m_atk_index::init,"atkDecodeSensorMode")?,U,&[c.wait(c.method(this,S("read"),&[c.load("m_atk_index",super::m_atk_index::init,"ATK_SENSOR_PERFORMANCE_REGISTER")?,D(6.0)])?)?])?);
if c.truth(B(!c.eq(v_confirmed_497.get(),v_mode_495.get()))){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("The mouse kept sensor mode "),v_confirmed_497.get(),S(" instead of "),v_mode_495.get(),S(".")])])?);
}}
let _=c.method(this,S("patch"),&[c.obj(&[(S("atkSensorMode"),v_confirmed_497.get())])])?;
return Ok(v_confirmed_497.get());
}
Ok(U)
}
// callback @ 1443
fn v_callback_509(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_pair_506=caps[0];


{
let v_system_510=Cell::new(U);
store(&v_system_510,c.method(c.global("Array"),S("from"),&[c.wait(c.method(this,S("readUnqueued"),&[c.get(c.load("m_drivers_atk_hid",super::m_drivers_atk_hid::init,"REGISTER")?,S("system"))?,D(10.0)])?)?])?);
let _=c.method(v_system_510.get(),S("splice"),&{let mut v_v_511=Vec::new();v_v_511.push(c.load("m_atk_index",super::m_atk_index::init,"ATK_ANTI_MISTOUCH_OFFSET")?);v_v_511.push(D(2.0));v_v_511.extend(c.items(c.val(v_pair_506))?);v_v_511})?;
let _=c.wait(c.method(this,S("writeUnqueued"),&[c.get(c.load("m_drivers_atk_hid",super::m_drivers_atk_hid::init,"REGISTER")?,S("system"))?,v_system_510.get()])?)?;
return Ok(c.wait(c.method(this,S("readUnqueued"),&[c.get(c.load("m_drivers_atk_hid",super::m_drivers_atk_hid::init,"REGISTER")?,S("system"))?,D(10.0)])?)?);
}
Ok(U)
}
// AtkHidClient_setAntiMistouchMs @ 1431
fn v_AtkHidClient_setAntiMistouchMs_503(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_milliseconds_504=Cell::new(U);
store(&v_milliseconds_504,arg(args,0));
{
let v_maxMs_505=Cell::new(U);
let v_pair_506=c.slot(U);
let v_reread_507=Cell::new(U);
let v_confirmed_508=Cell::new(U);
let _=c.wait(c.method(this,S("identify"),&[])?)?;
if c.truth({let left=B(!c.truth(c.method(this,S("isF1Ultimate"),&[])?));if c.truth(left){B(!c.truth(c.method(this,S("isA9Ultimate"),&[])?))}else{left}}){{

return Err(c.new_(c.global("Error"),&[S("Anti-mistouch is not available on this connection.")])?);
}}
store(&v_maxMs_505,{if c.truth(c.method(this,S("isA9Ultimate"),&[])?){c.load("m_atk_index",super::m_atk_index::init,"ATK_A9_ANTI_MISTOUCH_MAX_MS")?}else{c.load("m_atk_index",super::m_atk_index::init,"ATK_ANTI_MISTOUCH_MAX_MS")?}});
c.assign(v_pair_506,{if c.truth(B(c.cmp(v_milliseconds_504.get(),v_maxMs_505.get())>0.0)){Null}else{c.call(c.load("m_atk_index",super::m_atk_index::init,"atkPackAntiMistouch")?,U,&[v_milliseconds_504.get()])?}});
if c.truth(B(!c.truth(c.val(v_pair_506)))){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("Anti-mistouch must be 0 or a multiple of 10 ms up to "),v_maxMs_505.get(),S(" ms.")])])?);
}}
store(&v_reread_507,U);
{let result=match (||->Result<Flow,V>{{

let _={store(&v_reread_507,c.wait(c.method(this,S("run"),&[c.func(v_callback_509,true,Some(this),&[v_pair_506])])?)?)};
}Ok(Flow::Next)})(){Err(caught)=>(||->Result<Flow,V>{let v_error_512=Cell::new(U);store(&v_error_512,caught);{

let _={let obj=this;let key=S("lastStatus");c.set(obj,key,Null)?};
return Err(v_error_512.get());
}Ok(Flow::Next)})(),other=>other};match result? {Flow::Next=>{},Flow::Return(v)=>{return Ok(v);},Flow::Break=>{unreachable!();},Flow::Continue=>{unreachable!();}}}
store(&v_confirmed_508,c.call(c.load("m_atk_index",super::m_atk_index::init,"atkDecodeAntiMistouch")?,U,&[c.get(v_reread_507.get(),c.load("m_atk_index",super::m_atk_index::init,"ATK_ANTI_MISTOUCH_OFFSET")?)?,c.get(v_reread_507.get(),c.add(c.load("m_atk_index",super::m_atk_index::init,"ATK_ANTI_MISTOUCH_OFFSET")?,D(1.0)))?])?);
if c.truth(B(!c.eq(v_confirmed_508.get(),v_milliseconds_504.get()))){{

let _={let obj=this;let key=S("lastStatus");c.set(obj,key,Null)?};
return Err(c.new_(c.global("Error"),&[c.concat(&[S("The mouse kept a "),v_confirmed_508.get(),S(" ms anti-mistouch window instead of "),v_milliseconds_504.get(),S(" ms.")])])?);
}}
let _=c.method(this,S("patch"),&[c.obj(&[(S("atkAntiMistouchMs"),v_confirmed_508.get())])])?;
if c.truth(c.method(this,S("isA9Ultimate"),&[])?){let _=c.wait(c.method(this,S("commitA9Settings"),&[])?)?;}
return Ok(v_confirmed_508.get());
}
Ok(U)
}
// callback @ 1466
fn v_callback_515(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_frame_516=Cell::new(U);
store(&v_frame_516,arg(args,0));
Ok({let left={let left={let left=B(c.eq(c.get(v_frame_516.get(),D(0.0))?,c.load("m_atk_index",super::m_atk_index::init,"ATK_GET_DONGLE_LIGHT_COMMAND")?));if c.truth(left){B(c.eq(c.get(v_frame_516.get(),D(1.0))?,D(0.0)))}else{left}};if c.truth(left){B(c.cmp(c.get(v_frame_516.get(),D(4.0))?,D(1.0))>=0.0)}else{left}};if c.truth(left){c.method(this,S("hasValidChecksum"),&[v_frame_516.get()])?}else{left}})
}
// AtkHidClient_readDongleLight @ 1465
fn v_AtkHidClient_readDongleLight_513(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_reply_514=Cell::new(U);
store(&v_reply_514,c.wait(c.method(this,S("exchange"),&[c.call(c.load("m_endgame_gear_wireless",super::m_endgame_gear_wireless::init,"weBuildCmdPayload")?,U,&[c.load("m_atk_index",super::m_atk_index::init,"ATK_GET_DONGLE_LIGHT_COMMAND")?])?,c.func(v_callback_515,false,Some(this),&[])])?)?);
return Ok(c.call(c.load("m_atk_index",super::m_atk_index::init,"atkDecodeDongleLightMode")?,U,&[c.method(v_reply_514.get(),S("subarray"),&[c.load("m_drivers_atk_hid",super::m_drivers_atk_hid::init,"DATA_OFFSET")?,c.add(c.load("m_drivers_atk_hid",super::m_drivers_atk_hid::init,"DATA_OFFSET")?,c.method(c.global("Math"),S("min"),&[c.get(v_reply_514.get(),D(4.0))?,c.load("m_drivers_atk_hid",super::m_drivers_atk_hid::init,"MAX_DATA_LENGTH")?])?)])?])?);
}
Ok(U)
}
// AtkHidClient_readBackUntil @ 1477
fn v_AtkHidClient_readBackUntil_517(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_read_518=Cell::new(U);
let v_accepted_519=Cell::new(U);
store(&v_read_518,arg(args,0));
store(&v_accepted_519,arg(args,1));
{
let v_value_520=Cell::new(U);
let v_hasValue_521=Cell::new(U);
let v_lastError_522=Cell::new(U);
store(&v_value_520,U);
store(&v_hasValue_521,B(false));
store(&v_lastError_522,U);
{let v_attempt_524=Cell::new(U);store(&v_attempt_524,D(0.0));'v_loop_523: while c.truth(B(c.cmp(v_attempt_524.get(),c.load("m_drivers_atk_hid",super::m_drivers_atk_hid::init,"READBACK_ATTEMPTS")?)<0.0)){c.step()?;'v_loop_523_next: {{

if c.truth(B(c.cmp(v_attempt_524.get(),D(0.0))>0.0)){let _=c.wait(c.call(c.load("m_drivers_atk_hid",super::m_drivers_atk_hid::init,"delay")?,U,&[c.load("m_drivers_atk_hid",super::m_drivers_atk_hid::init,"READBACK_RETRY_DELAY_MS")?])?)?;}
{let result=match (||->Result<Flow,V>{{
let v_next_525=Cell::new(U);
store(&v_next_525,c.wait(c.call(v_read_518.get(),U,&[])?)?);
let _={store(&v_value_520,v_next_525.get())};
let _={store(&v_hasValue_521,B(true))};
if c.truth(c.call(v_accepted_519.get(),U,&[v_next_525.get()])?){return Ok(Flow::Return(v_next_525.get()));}
}Ok(Flow::Next)})(){Err(caught)=>(||->Result<Flow,V>{let v_error_526=Cell::new(U);store(&v_error_526,caught);{

let _={store(&v_lastError_522,v_error_526.get())};
}Ok(Flow::Next)})(),other=>other};match result? {Flow::Next=>{},Flow::Return(v)=>{return Ok(v);},Flow::Break=>{break 'v_loop_523;},Flow::Continue=>{break 'v_loop_523_next;}}}
}}let _={let old=v_attempt_524.get();let new=c.add(old,D(1.0));store(&v_attempt_524,new);new};}}
if c.truth(v_hasValue_521.get()){return Ok(v_value_520.get());}
return Err(v_lastError_522.get());
}
Ok(U)
}
// callback @ 1518
fn v_callback_531(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(c.method(this,S("readDongleLight"),&[])?)
}
// callback @ 1518
fn v_callback_532(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_mode_528=caps[0];
let v_value_533=Cell::new(U);
store(&v_value_533,arg(args,0));
Ok(B(c.eq(v_value_533.get(),c.val(v_mode_528))))
}
// AtkHidClient_setDongleLight @ 1505
fn v_AtkHidClient_setDongleLight_527(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_mode_528=c.slot(U);
c.assign(v_mode_528,arg(args,0));
{
let v_frame_529=Cell::new(U);
let _=c.wait(c.method(this,S("identify"),&[])?)?;
if c.truth(B(!c.truth(c.method(this,S("supportsDongleLight"),&[])?))){{

return Err(c.new_(c.global("Error"),&[S("Dongle lighting is not available on this connection.")])?);
}}
store(&v_frame_529,c.call(c.load("m_atk_index",super::m_atk_index::init,"atkBuildDongleLight")?,U,&[c.val(v_mode_528)])?);
if c.truth(B(!c.truth(v_frame_529.get()))){return Err(c.new_(c.global("Error"),&[S("Dongle light mode must be between 0 and 3.")])?);}
let _=c.wait(c.method(this,S("send"),&[v_frame_529.get()])?)?;
let _=c.wait(c.call(c.load("m_drivers_atk_hid",super::m_drivers_atk_hid::init,"delay")?,U,&[c.load("m_drivers_atk_hid",super::m_drivers_atk_hid::init,"WRITE_SETTLE_MS")?])?)?;
if c.truth(c.method(this,S("isA9Ultimate"),&[])?){{
let v_confirmed_530=Cell::new(U);
store(&v_confirmed_530,U);
{let result=match (||->Result<Flow,V>{{

let _={store(&v_confirmed_530,c.wait(c.method(this,S("readBackUntil"),&[c.func(v_callback_531,false,Some(this),&[]),c.func(v_callback_532,false,Some(this),&[v_mode_528])])?)?)};
}Ok(Flow::Next)})(){Err(caught)=>(||->Result<Flow,V>{let v_error_534=Cell::new(U);store(&v_error_534,caught);{

let _={let obj=this;let key=S("lastStatus");c.set(obj,key,Null)?};
return Err(v_error_534.get());
}Ok(Flow::Next)})(),other=>other};match result? {Flow::Next=>{},Flow::Return(v)=>{return Ok(v);},Flow::Break=>{unreachable!();},Flow::Continue=>{unreachable!();}}}
if c.truth(B(!c.eq(v_confirmed_530.get(),c.val(v_mode_528)))){{

let _={let obj=this;let key=S("lastStatus");c.set(obj,key,Null)?};
return Err(c.new_(c.global("Error"),&[c.concat(&[S("The mouse kept dongle light mode "),v_confirmed_530.get(),S(" instead of "),c.val(v_mode_528),S(".")])])?);
}}
}}
if c.truth(c.method(this,S("isF1Ultimate"),&[])?){let _={let obj=this;let key=S("dongleLightCache");c.set(obj,key,c.val(v_mode_528))?};}
let _=c.method(this,S("patch"),&[c.obj(&[(S("atkDongleLight"),c.val(v_mode_528))])])?;
return Ok(c.val(v_mode_528));
}
Ok(U)
}
// callback @ 1600
fn v_callback_561(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_firstChecked_548=caps[0];
let v_raw_544=caps[1];
let v_byte_562=Cell::new(U);
let v_index_563=Cell::new(U);
store(&v_byte_562,arg(args,0));
store(&v_index_563,arg(args,1));
Ok({let left=B(c.cmp(v_index_563.get(),c.val(v_firstChecked_548))<0.0);if !c.truth(left){B(c.eq(c.get(c.val(v_raw_544),v_index_563.get())?,v_byte_562.get()))}else{left}})
}
// AtkHidClient_setDpiLighting @ 1534
fn v_AtkHidClient_setDpiLighting_535(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_mode_536=Cell::new(U);
let v_brightness_537=Cell::new(U);
let v_speed_538=Cell::new(U);
store(&v_mode_536,arg(args,0));
store(&v_brightness_537,arg(args,1));
store(&v_speed_538,arg(args,2));
{
let v_block_539=Cell::new(U);
let v_r1Pro_540=Cell::new(U);
let v_proMax_541=Cell::new(U);
let v_expectedEffect_542=Cell::new(U);
let v_expectedBrightness_543=Cell::new(U);
let v_raw_544=c.slot(U);
let v_expectedSpeed_545=Cell::new(U);
let v_expectedEnabled_546=Cell::new(U);
let v_expected_547=Cell::new(U);
let v_firstChecked_548=c.slot(U);
let v_confirmed_549=Cell::new(U);
let _=c.wait(c.method(this,S("identify"),&[])?)?;
if c.truth({let left={let left=B(!c.truth(c.method(this,S("usesVerifiedR1WiredTransport"),&[])?));if c.truth(left){B(!c.truth(c.method(this,S("usesVerifiedR1ProMaxReceiverTransport"),&[])?))}else{left}};if c.truth(left){B(!c.truth(c.method(this,S("isA9Ultimate"),&[])?))}else{left}}){{

return Err(c.new_(c.global("Error"),&[S("DPI lighting is not available on this connection.")])?);
}}
if c.truth({let left={let left=B(!c.truth(c.method(c.list(&[D(0.0),D(1.0),D(2.0)]),S("includes"),&[v_mode_536.get()])?));if !c.truth(left){B(!c.truth(c.method(c.list(&[D(0.0),D(1.0),D(2.0)]),S("includes"),&[v_brightness_537.get()])?))}else{left}};if !c.truth(left){B(!c.truth(c.method(c.list(&[D(0.0),D(1.0),D(2.0)]),S("includes"),&[v_speed_538.get()])?))}else{left}}){{

return Err(c.new_(c.global("Error"),&[S("The DPI lighting setting is invalid.")])?);
}}
if c.truth(c.method(this,S("isA9Ultimate"),&[])?){{
let v_block_550=Cell::new(U);
let v_confirmed_551=Cell::new(U);
store(&v_block_550,c.method(c.global("Array"),S("from"),&[c.wait(c.method(this,S("read"),&[c.get(c.load("m_drivers_atk_hid",super::m_drivers_atk_hid::init,"REGISTER")?,S("dpiLighting"))?,c.load("m_drivers_atk_hid",super::m_drivers_atk_hid::init,"R1_DPI_LIGHTING_LENGTH")?])?)?])?);
let _=c.method(v_block_550.get(),S("splice"),&{let mut v_v_552=Vec::new();v_v_552.push(D(0.0));v_v_552.push(D(2.0));v_v_552.extend(c.items(c.call(c.load("m_endgame_gear_wireless",super::m_endgame_gear_wireless::init,"wePackScalarPair")?,U,&[{if c.truth(B(c.eq(v_mode_536.get(),D(0.0)))){D(0.0)}else{{if c.truth(B(c.eq(v_mode_536.get(),D(2.0)))){D(2.0)}else{D(1.0)}}}}])?)?);v_v_552})?;
let _=c.method(v_block_550.get(),S("splice"),&{let mut v_v_553=Vec::new();v_v_553.push(D(2.0));v_v_553.push(D(2.0));v_v_553.extend(c.items(c.call(c.load("m_endgame_gear_wireless",super::m_endgame_gear_wireless::init,"wePackScalarPair")?,U,&[{if c.truth(B(c.eq(v_mode_536.get(),D(0.0)))){D(0.0)}else{c.get(c.load("m_drivers_atk_hid",super::m_drivers_atk_hid::init,"R1_DPI_BRIGHTNESS")?,v_brightness_537.get())?}}])?)?);v_v_553})?;
let _=c.method(v_block_550.get(),S("splice"),&{let mut v_v_554=Vec::new();v_v_554.push(D(4.0));v_v_554.push(D(2.0));v_v_554.extend(c.items(c.call(c.load("m_endgame_gear_wireless",super::m_endgame_gear_wireless::init,"wePackScalarPair")?,U,&[c.get(c.load("m_drivers_atk_hid",super::m_drivers_atk_hid::init,"R1_DPI_SPEED")?,v_speed_538.get())?])?)?);v_v_554})?;
let _=c.method(v_block_550.get(),S("splice"),&{let mut v_v_555=Vec::new();v_v_555.push(D(6.0));v_v_555.push(D(2.0));v_v_555.extend(c.items(c.call(c.load("m_endgame_gear_wireless",super::m_endgame_gear_wireless::init,"wePackScalarPair")?,U,&[{if c.truth(B(c.eq(v_mode_536.get(),D(0.0)))){D(0.0)}else{D(1.0)}}])?)?);v_v_555})?;
let _=c.wait(c.method(this,S("write"),&[c.get(c.load("m_drivers_atk_hid",super::m_drivers_atk_hid::init,"REGISTER")?,S("dpiLighting"))?,v_block_550.get()])?)?;
let _=c.wait(c.call(c.load("m_drivers_atk_hid",super::m_drivers_atk_hid::init,"delay")?,U,&[D(20.0)])?)?;
store(&v_confirmed_551,c.method(this,S("decodeR1DpiLighting"),&[c.wait(c.method(this,S("read"),&[c.get(c.load("m_drivers_atk_hid",super::m_drivers_atk_hid::init,"REGISTER")?,S("dpiLighting"))?,c.load("m_drivers_atk_hid",super::m_drivers_atk_hid::init,"R1_DPI_LIGHTING_LENGTH")?])?)?])?);
if c.truth({let left={let left=B(!c.truth(v_confirmed_551.get()));if !c.truth(left){B(!c.eq(c.get(v_confirmed_551.get(),S("dpiLedMode"))?,v_mode_536.get()))}else{left}};if !c.truth(left){{let left=B(!c.eq(v_mode_536.get(),D(0.0)));if c.truth(left){{let left=B(!c.eq(c.get(v_confirmed_551.get(),S("dpiLedBrightness"))?,v_brightness_537.get()));if !c.truth(left){B(!c.eq(c.get(v_confirmed_551.get(),S("dpiLedSpeed"))?,v_speed_538.get()))}else{left}}}else{left}}}else{left}}){{

return Err(c.new_(c.global("Error"),&[S("The mouse did not retain its DPI lighting settings.")])?);
}}
let _=c.method(this,S("patch"),&[v_confirmed_551.get()])?;
let _=c.wait(c.method(this,S("commitA9Settings"),&[])?)?;
return Ok(U);
}}
store(&v_block_539,c.method(c.global("Array"),S("from"),&[c.wait(c.method(this,S("read"),&[c.get(c.load("m_drivers_atk_hid",super::m_drivers_atk_hid::init,"REGISTER")?,S("dpiLighting"))?,c.load("m_drivers_atk_hid",super::m_drivers_atk_hid::init,"R1_DPI_LIGHTING_LENGTH")?])?)?])?);
store(&v_r1Pro_540,c.method(this,S("isR1Pro"),&[])?);
store(&v_proMax_541,{let left=c.method(this,S("isR1ProMax"),&[])?;if !c.truth(left){v_r1Pro_540.get()}else{left}});
store(&v_expectedEffect_542,{if c.truth({let left=v_proMax_541.get();if c.truth(left){B(c.eq(v_mode_536.get(),D(0.0)))}else{left}}){c.list(&[D(0.0),D(0.0)])}else{c.call(c.load("m_endgame_gear_wireless",super::m_endgame_gear_wireless::init,"wePackScalarPair")?,U,&[{if c.truth(B(c.eq(v_mode_536.get(),D(2.0)))){D(2.0)}else{D(1.0)}}])?}});
store(&v_expectedBrightness_543,{if c.truth({let left={let left=v_proMax_541.get();if c.truth(left){B(c.eq(v_mode_536.get(),D(2.0)))}else{left}};if !c.truth(left){{let left=v_r1Pro_540.get();if c.truth(left){B(c.eq(v_mode_536.get(),D(0.0)))}else{left}}}else{left}}){c.list(&[c.get(v_block_539.get(),D(2.0))?,c.get(v_block_539.get(),D(3.0))?])}else{{if c.truth(B(c.eq(v_mode_536.get(),D(0.0)))){c.list(&[D(0.0),D(0.0)])}else{c.call(c.load("m_endgame_gear_wireless",super::m_endgame_gear_wireless::init,"wePackScalarPair")?,U,&[c.get(c.load("m_drivers_atk_hid",super::m_drivers_atk_hid::init,"R1_DPI_BRIGHTNESS")?,v_brightness_537.get())?])?}}}});
let _=c.method(v_block_539.get(),S("splice"),&{let mut v_v_556=Vec::new();v_v_556.push(D(0.0));v_v_556.push(D(2.0));v_v_556.extend(c.items(v_expectedEffect_542.get())?);v_v_556})?;
let _=c.method(v_block_539.get(),S("splice"),&{let mut v_v_557=Vec::new();v_v_557.push(D(2.0));v_v_557.push(D(2.0));v_v_557.extend(c.items(v_expectedBrightness_543.get())?);v_v_557})?;
let _=c.method(v_block_539.get(),S("splice"),&{let mut v_v_558=Vec::new();v_v_558.push(D(4.0));v_v_558.push(D(2.0));v_v_558.extend(c.items(c.call(c.load("m_endgame_gear_wireless",super::m_endgame_gear_wireless::init,"wePackScalarPair")?,U,&[c.get(c.load("m_drivers_atk_hid",super::m_drivers_atk_hid::init,"R1_DPI_SPEED")?,v_speed_538.get())?])?)?);v_v_558})?;
let _=c.method(v_block_539.get(),S("splice"),&{let mut v_v_559=Vec::new();v_v_559.push(D(6.0));v_v_559.push(D(2.0));v_v_559.extend(c.items(c.call(c.load("m_endgame_gear_wireless",super::m_endgame_gear_wireless::init,"wePackScalarPair")?,U,&[{if c.truth(B(c.eq(v_mode_536.get(),D(0.0)))){D(0.0)}else{D(1.0)}}])?)?);v_v_559})?;
if c.truth(c.method(this,S("usesVerifiedR1ProMaxReceiverTransport"),&[])?){{

let _=c.wait(c.method(this,S("writeR1ProMaxReceiverDpiLighting"),&[v_block_539.get()])?)?;
}}else{{

let _=c.wait(c.method(this,S("write"),&[c.get(c.load("m_drivers_atk_hid",super::m_drivers_atk_hid::init,"REGISTER")?,S("dpiLighting"))?,v_block_539.get()])?)?;
}}
c.assign(v_raw_544,c.wait(c.method(this,S("read"),&[c.get(c.load("m_drivers_atk_hid",super::m_drivers_atk_hid::init,"REGISTER")?,S("dpiLighting"))?,c.load("m_drivers_atk_hid",super::m_drivers_atk_hid::init,"R1_DPI_LIGHTING_LENGTH")?])?)?);
store(&v_expectedSpeed_545,c.call(c.load("m_endgame_gear_wireless",super::m_endgame_gear_wireless::init,"wePackScalarPair")?,U,&[c.get(c.load("m_drivers_atk_hid",super::m_drivers_atk_hid::init,"R1_DPI_SPEED")?,v_speed_538.get())?])?);
store(&v_expectedEnabled_546,c.call(c.load("m_endgame_gear_wireless",super::m_endgame_gear_wireless::init,"wePackScalarPair")?,U,&[{if c.truth(B(c.eq(v_mode_536.get(),D(0.0)))){D(0.0)}else{D(1.0)}}])?);
store(&v_expected_547,c.list(&{let mut v_v_560=Vec::new();v_v_560.extend(c.items(v_expectedEffect_542.get())?);v_v_560.extend(c.items(v_expectedBrightness_543.get())?);v_v_560.extend(c.items(v_expectedSpeed_545.get())?);v_v_560.extend(c.items(v_expectedEnabled_546.get())?);v_v_560}));
c.assign(v_firstChecked_548,{if c.truth({let left=v_r1Pro_540.get();if c.truth(left){B(c.eq(v_mode_536.get(),D(0.0)))}else{left}}){c.get(v_expectedEffect_542.get(),S("length"))?}else{D(0.0)}});
if c.truth(B(!c.truth(c.method(v_expected_547.get(),S("every"),&[c.func(v_callback_561,false,Some(this),&[v_firstChecked_548,v_raw_544])])?))){{

return Err(c.new_(c.global("Error"),&[S("The mouse did not retain its DPI lighting settings.")])?);
}}
store(&v_confirmed_549,c.method(this,S("decodeR1DpiLighting"),&[c.val(v_raw_544)])?);
if c.truth({let left={let left={let left=B(!c.truth(v_confirmed_549.get()));if !c.truth(left){B(!c.eq(c.get(v_confirmed_549.get(),S("dpiLedMode"))?,v_mode_536.get()))}else{left}};if !c.truth(left){B(!c.eq(c.get(v_confirmed_549.get(),S("dpiLedSpeed"))?,v_speed_538.get()))}else{left}};if !c.truth(left){{let left=B(c.eq(v_mode_536.get(),D(1.0)));if c.truth(left){B(!c.eq(c.get(v_confirmed_549.get(),S("dpiLedBrightness"))?,v_brightness_537.get()))}else{left}}}else{left}}){{

return Err(c.new_(c.global("Error"),&[S("The mouse returned an invalid DPI lighting state.")])?);
}}
let _=c.method(this,S("patch"),&[v_confirmed_549.get()])?;
}
Ok(U)
}
// callback @ 1616
fn v_callback_569(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_value_565=caps[0];
let v_name_570=Cell::new(U);
let v_v_571=arg(args,0);store(&v_name_570,c.get(v_v_571,D(1.0))?);
Ok(B(c.eq(v_name_570.get(),c.val(v_value_565))))
}
// AtkHidClient_setLiftOffDistance @ 1610
fn v_AtkHidClient_setLiftOffDistance_564(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_value_565=c.slot(U);
c.assign(v_value_565,arg(args,0));
{
let v_codes_566=Cell::new(U);
let v_encoded_567=Cell::new(U);
let v_confirmed_568=Cell::new(U);
if c.truth(B(!c.truth(c.method(this,S("usesR1LiveSettings"),&[])?))){let _=c.wait(c.method(this,S("identify"),&[])?)?;}
if c.truth(c.method(this,S("usesR1LiveSettings"),&[])?){return Ok(c.wait(c.method(this,S("setR1LiftOffDistance"),&[c.val(v_value_565)])?)?);}
store(&v_codes_566,{if c.truth(c.method(this,S("isX1ProMax"),&[])?){c.load("m_drivers_atk_hid",super::m_drivers_atk_hid::init,"X1_LIFT_OFF_CODES")?}else{{if c.truth(c.method(this,S("usesR1LiftOffCodes"),&[])?){c.load("m_drivers_atk_hid",super::m_drivers_atk_hid::init,"R1_LIFT_OFF_CODES")?}else{c.load("m_drivers_atk_hid",super::m_drivers_atk_hid::init,"LIFT_OFF_CODES")?}}}});
store(&v_encoded_567,c.method(v_codes_566.get(),S("find"),&[c.func(v_callback_569,false,Some(this),&[v_value_565])])?);
if c.truth(B(!c.truth(v_encoded_567.get()))){return Err(c.new_(c.global("Error"),&[c.concat(&[S("This mouse does not support a "),c.method(c.val(v_value_565),S("toLowerCase"),&[])?,S(" lift-off distance.")])])?);}
if c.truth(c.method(this,S("usesVerifiedR1ProMaxReceiverTransport"),&[])?){{

let _=c.wait(c.method(this,S("writeR1ProMaxReceiverLiftOffDistance"),&[c.get(v_encoded_567.get(),D(0.0))?])?)?;
}}else{{

let _=c.wait(c.method(this,S("write"),&[c.get(c.load("m_drivers_atk_hid",super::m_drivers_atk_hid::init,"REGISTER")?,S("liftOffDistance"))?,c.call(c.load("m_endgame_gear_wireless",super::m_endgame_gear_wireless::init,"wePackScalarPair")?,U,&[c.get(v_encoded_567.get(),D(0.0))?])?])?)?;
}}
store(&v_confirmed_568,c.method(this,S("decodeLiftOffDistance"),&[c.get(c.wait(c.method(this,S("read"),&[c.get(c.load("m_drivers_atk_hid",super::m_drivers_atk_hid::init,"REGISTER")?,S("liftOffDistance"))?,D(2.0)])?)?,D(0.0))?])?);
if c.truth(B(!c.eq(v_confirmed_568.get(),c.val(v_value_565)))){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("The mouse kept a "),c.method(c.call(c.global("String"),U,&[v_confirmed_568.get()])?,S("toLowerCase"),&[])?,S(" lift-off distance instead of "),c.method(c.val(v_value_565),S("toLowerCase"),&[])?,S(".")])])?);
}}
let _=c.method(this,S("patch"),&[c.obj(&[(S("liftOffDistance"),v_confirmed_568.get())])])?;
let _=c.wait(c.method(this,S("commitA9Settings"),&[])?)?;
return Ok(v_confirmed_568.get());
}
Ok(U)
}
// AtkHidClient_setLiftOffScale @ 1633
fn v_AtkHidClient_setLiftOffScale_572(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_code_573=Cell::new(U);
store(&v_code_573,arg(args,0));
{
let v_confirmed_574=Cell::new(U);
let _=c.wait(c.method(this,S("identify"),&[])?)?;
if c.truth(B(!c.truth(c.method(this,S("supportsLiftOffScale"),&[])?))){{

return Err(c.new_(c.global("Error"),&[S("This mouse does not support a continuous lift-off range.")])?);
}}
if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_code_573.get()])?));if !c.truth(left){B(c.cmp(v_code_573.get(),c.load("m_atk_index",super::m_atk_index::init,"ATK_LIFT_OFF_MIN_CODE")?)<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_code_573.get(),c.load("m_atk_index",super::m_atk_index::init,"ATK_LIFT_OFF_MAX_CODE")?)>0.0)}else{left}}){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("A lift-off code runs "),c.load("m_atk_index",super::m_atk_index::init,"ATK_LIFT_OFF_MIN_CODE")?,S(" to "),c.load("m_atk_index",super::m_atk_index::init,"ATK_LIFT_OFF_MAX_CODE")?,S(".")])])?);
}}
let _=c.wait(c.method(this,S("write"),&[c.get(c.load("m_drivers_atk_hid",super::m_drivers_atk_hid::init,"REGISTER")?,S("liftOffDistance"))?,c.call(c.load("m_endgame_gear_wireless",super::m_endgame_gear_wireless::init,"wePackScalarPair")?,U,&[v_code_573.get()])?])?)?;
store(&v_confirmed_574,c.get(c.wait(c.method(this,S("read"),&[c.get(c.load("m_drivers_atk_hid",super::m_drivers_atk_hid::init,"REGISTER")?,S("liftOffDistance"))?,D(2.0)])?)?,D(0.0))?);
if c.truth(B(!c.eq(v_confirmed_574.get(),v_code_573.get()))){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("The mouse kept lift-off code "),v_confirmed_574.get(),S(" instead of "),v_code_573.get(),S(".")])])?);
}}
let _=c.method(this,S("patch"),&[c.obj(&[(S("liftOffDistance"),c.method(this,S("decodeLiftOffDistance"),&[v_confirmed_574.get()])?),
(S("liftOffScale"),c.method(this,S("liftOffScale"),&[v_confirmed_574.get()])?)])])?;
let _=c.wait(c.method(this,S("commitA9Settings"),&[])?)?;
return Ok(v_confirmed_574.get());
}
Ok(U)
}
// AtkHidClient_setMotionSync @ 1650
fn v_AtkHidClient_setMotionSync_575(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_enabled_576=Cell::new(U);
store(&v_enabled_576,arg(args,0));
{

let _=c.wait(c.method(this,S("identify"),&[])?)?;
if c.truth(c.method(this,S("usesVerifiedR1ProMaxReceiverTransport"),&[])?){{
let v_confirmed_577=Cell::new(U);
store(&v_confirmed_577,B(c.eq(c.wait(c.method(this,S("writeR1ProMaxReceiverAdvanced"),&[D(2.0),{if c.truth(v_enabled_576.get()){D(1.0)}else{D(0.0)}}])?)?,D(1.0))));
if c.truth(B(!c.eq(v_confirmed_577.get(),v_enabled_576.get()))){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("The mouse left Motion Sync "),{if c.truth(v_confirmed_577.get()){S("on")}else{S("off")}},S(".")])])?);
}}
let _=c.method(this,S("patch"),&[c.obj(&[(S("motionSync"),v_confirmed_577.get())])])?;
return Ok(v_confirmed_577.get());
}}
return Ok(c.wait(c.method(this,S("setAdvancedFlag"),&[D(2.0),v_enabled_576.get(),S("motionSync"),S("Motion Sync")])?)?);
}
Ok(U)
}
// AtkHidClient_setRippleControl @ 1662
fn v_AtkHidClient_setRippleControl_578(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_enabled_579=Cell::new(U);
store(&v_enabled_579,arg(args,0));
{

let _=c.wait(c.method(this,S("identify"),&[])?)?;
if c.truth(c.method(this,S("usesVerifiedR1ProMaxReceiverTransport"),&[])?){{
let v_confirmed_580=Cell::new(U);
store(&v_confirmed_580,B(c.eq(c.wait(c.method(this,S("writeR1ProMaxReceiverAdvanced"),&[D(8.0),{if c.truth(v_enabled_579.get()){D(1.0)}else{D(0.0)}}])?)?,D(1.0))));
if c.truth(B(!c.eq(v_confirmed_580.get(),v_enabled_579.get()))){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("The mouse left ripple control "),{if c.truth(v_confirmed_580.get()){S("on")}else{S("off")}},S(".")])])?);
}}
let _=c.method(this,S("patch"),&[c.obj(&[(S("rippleControl"),v_confirmed_580.get())])])?;
return Ok(v_confirmed_580.get());
}}
return Ok(c.wait(c.method(this,S("setAdvancedFlag"),&[D(8.0),v_enabled_579.get(),S("rippleControl"),S("ripple control")])?)?);
}
Ok(U)
}
// callback @ 1691
fn v_callback_586(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_value_587=Cell::new(U);
store(&v_value_587,arg(args,0));
Ok(c.call(c.load("m_endgame_gear_wireless",super::m_endgame_gear_wireless::init,"wePackScalarPair")?,U,&[v_value_587.get()])?)
}
// AtkHidClient_setAngleSnapping @ 1674
fn v_AtkHidClient_setAngleSnapping_581(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_enabled_582=Cell::new(U);
store(&v_enabled_582,arg(args,0));
{
let v_group_583=Cell::new(U);
let v_confirmed_584=Cell::new(U);
if c.truth(B(!c.truth(c.method(this,S("usesR1LiveSettings"),&[])?))){let _=c.wait(c.method(this,S("identify"),&[])?)?;}
if c.truth(c.method(this,S("usesR1LiveSettings"),&[])?){return Ok(c.wait(c.method(this,S("setR1AngleSnapping"),&[v_enabled_582.get()])?)?);}
if c.truth(c.method(this,S("usesVerifiedR1ProMaxReceiverTransport"),&[])?){{
let v_confirmed_585=Cell::new(U);
store(&v_confirmed_585,B(c.eq(c.wait(c.method(this,S("writeR1ProMaxReceiverAdvanced"),&[D(6.0),{if c.truth(v_enabled_582.get()){D(1.0)}else{D(0.0)}}])?)?,D(1.0))));
if c.truth(B(!c.eq(v_confirmed_585.get(),v_enabled_582.get()))){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("The mouse left angle snapping "),{if c.truth(v_confirmed_585.get()){S("on")}else{S("off")}},S(".")])])?);
}}
let _=c.method(this,S("patch"),&[c.obj(&[(S("angleSnapping"),v_confirmed_585.get())])])?;
return Ok(v_confirmed_585.get());
}}
if c.truth(c.method(this,S("usesAdvancedStraightLine"),&[])?){{

return Ok(c.wait(c.method(this,S("setAdvancedFlag"),&[D(6.0),v_enabled_582.get(),S("angleSnapping"),S("straight-line correction")])?)?);
}}
store(&v_group_583,c.wait(c.method(this,S("read"),&[c.get(c.load("m_drivers_atk_hid",super::m_drivers_atk_hid::init,"REGISTER")?,S("angle"))?,c.load("m_drivers_atk_hid",super::m_drivers_atk_hid::init,"ANGLE_LENGTH")?])?)?);
let _=c.wait(c.method(this,S("write"),&[c.get(c.load("m_drivers_atk_hid",super::m_drivers_atk_hid::init,"REGISTER")?,S("angle"))?,c.method(c.list(&[c.get(v_group_583.get(),D(0.0))?,{if c.truth(v_enabled_582.get()){D(1.0)}else{D(0.0)}}]),S("flatMap"),&[c.func(v_callback_586,false,Some(this),&[])])?])?)?;
store(&v_confirmed_584,B(c.eq(c.get(c.wait(c.method(this,S("read"),&[c.get(c.load("m_drivers_atk_hid",super::m_drivers_atk_hid::init,"REGISTER")?,S("angle"))?,c.load("m_drivers_atk_hid",super::m_drivers_atk_hid::init,"ANGLE_LENGTH")?])?)?,D(2.0))?,D(1.0))));
if c.truth(B(!c.eq(v_confirmed_584.get(),v_enabled_582.get()))){return Err(c.new_(c.global("Error"),&[c.concat(&[S("The mouse left angle snapping "),{if c.truth(v_confirmed_584.get()){S("on")}else{S("off")}},S(".")])])?);}
let _=c.method(this,S("patch"),&[c.obj(&[(S("angleSnapping"),v_confirmed_584.get())])])?;
return Ok(v_confirmed_584.get());
}
Ok(U)
}
// AtkHidClient_setAngleTuning @ 1704
fn v_AtkHidClient_setAngleTuning_588(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_degrees_589=Cell::new(U);
store(&v_degrees_589,arg(args,0));
{
let v_enabled_590=Cell::new(U);
let v_confirmed_591=Cell::new(U);
let _=c.wait(c.method(this,S("identify"),&[])?)?;
if c.truth(B(!c.truth(c.method(this,S("isA9Ultimate"),&[])?))){{

return Err(c.new_(c.global("Error"),&[S("Sensor rotation is not available on this connection.")])?);
}}
if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_degrees_589.get()])?));if !c.truth(left){B(c.cmp(v_degrees_589.get(),D(-c.num(D(30.0))))<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_degrees_589.get(),D(30.0))>0.0)}else{left}}){{

return Err(c.new_(c.global("Error"),&[S("Sensor angle must be a whole number of degrees between -30 and 30.")])?);
}}
store(&v_enabled_590,B(!c.eq(v_degrees_589.get(),D(0.0))));
let _=c.wait(c.method(this,S("write"),&[c.get(c.load("m_drivers_atk_hid",super::m_drivers_atk_hid::init,"REGISTER")?,S("angle"))?,c.list(&{let mut v_v_592=Vec::new();v_v_592.extend(c.items(c.call(c.load("m_endgame_gear_wireless",super::m_endgame_gear_wireless::init,"wePackScalarPair")?,U,&[D((c.int(v_degrees_589.get())&c.int(D(255.0)))as f64)])?)?);v_v_592.extend(c.items(c.call(c.load("m_endgame_gear_wireless",super::m_endgame_gear_wireless::init,"wePackScalarPair")?,U,&[{if c.truth(v_enabled_590.get()){D(1.0)}else{D(0.0)}}])?)?);v_v_592})])?)?;
let _=c.wait(c.call(c.load("m_drivers_atk_hid",super::m_drivers_atk_hid::init,"delay")?,U,&[D(20.0)])?)?;
store(&v_confirmed_591,c.method(this,S("decodeA9Angle"),&[c.wait(c.method(this,S("read"),&[c.get(c.load("m_drivers_atk_hid",super::m_drivers_atk_hid::init,"REGISTER")?,S("angle"))?,c.load("m_drivers_atk_hid",super::m_drivers_atk_hid::init,"ANGLE_LENGTH")?])?)?])?);
if c.truth(B(!c.truth(v_confirmed_591.get()))){return Err(c.new_(c.global("Error"),&[S("The mouse returned an invalid sensor rotation state.")])?);}
if c.truth({let left=B(!c.eq(c.get(v_confirmed_591.get(),S("degrees"))?,v_degrees_589.get()));if !c.truth(left){B(!c.eq(c.get(v_confirmed_591.get(),S("enabled"))?,v_enabled_590.get()))}else{left}}){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("The mouse kept a "),c.get(v_confirmed_591.get(),S("degrees"))?,S("° sensor angle ("),{if c.truth(c.get(v_confirmed_591.get(),S("enabled"))?){S("on")}else{S("off")}},S(") instead of "),v_degrees_589.get(),S("°.")])])?);
}}
let _=c.method(this,S("patch"),&[c.obj(&[(S("angleTuning"),c.get(v_confirmed_591.get(),S("degrees"))?)])])?;
let _=c.wait(c.method(this,S("commitA9Settings"),&[])?)?;
return Ok(c.get(v_confirmed_591.get(),S("degrees"))?);
}
Ok(U)
}
// AtkHidClient_decodeA9Angle @ 1728
fn v_AtkHidClient_decodeA9Angle_593(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_raw_594=Cell::new(U);
store(&v_raw_594,arg(args,0));
{
let v_angle_595=Cell::new(U);
let v_enabled_596=Cell::new(U);
let v_degrees_597=Cell::new(U);
if c.truth(B(c.cmp(c.get(v_raw_594.get(),S("length"))?,c.load("m_drivers_atk_hid",super::m_drivers_atk_hid::init,"ANGLE_LENGTH")?)<0.0)){return Ok(Null);}
store(&v_angle_595,c.call(c.load("m_endgame_gear_wireless",super::m_endgame_gear_wireless::init,"weUnpackScalarPair")?,U,&[c.get(v_raw_594.get(),D(0.0))?,c.get(v_raw_594.get(),D(1.0))?])?);
store(&v_enabled_596,c.call(c.load("m_endgame_gear_wireless",super::m_endgame_gear_wireless::init,"weUnpackScalarPair")?,U,&[c.get(v_raw_594.get(),D(2.0))?,c.get(v_raw_594.get(),D(3.0))?])?);
if c.truth({let left={let left=B(c.eq(v_angle_595.get(),Null));if !c.truth(left){B(c.eq(v_enabled_596.get(),Null))}else{left}};if !c.truth(left){{let left=B(!c.eq(v_enabled_596.get(),D(0.0)));if c.truth(left){B(!c.eq(v_enabled_596.get(),D(1.0)))}else{left}}}else{left}}){return Ok(Null);}
store(&v_degrees_597,{if c.truth(B(c.cmp(v_angle_595.get(),D(127.0))>0.0)){D(c.num(v_angle_595.get())-c.num(D(256.0)))}else{v_angle_595.get()}});
if c.truth({let left=B(c.cmp(v_degrees_597.get(),D(-c.num(D(30.0))))<0.0);if !c.truth(left){B(c.cmp(v_degrees_597.get(),D(30.0))>0.0)}else{left}}){return Ok(Null);}
return Ok(c.obj(&[(S("degrees"),v_degrees_597.get()),
(S("enabled"),B(c.eq(v_enabled_596.get(),D(1.0))))]));
}
Ok(U)
}
// AtkHidClient_setDebounceTime @ 1740
fn v_AtkHidClient_setDebounceTime_598(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_milliseconds_599=Cell::new(U);
store(&v_milliseconds_599,arg(args,0));
{
let v_options_600=Cell::new(U);
let v_confirmed_601=Cell::new(U);
if c.truth(B(!c.truth(c.method(this,S("usesR1LiveSettings"),&[])?))){let _=c.wait(c.method(this,S("identify"),&[])?)?;}
if c.truth(c.method(this,S("usesR1LiveSettings"),&[])?){return Ok(c.wait(c.method(this,S("setR1DebounceTime"),&[v_milliseconds_599.get()])?)?);}
store(&v_options_600,c.method(this,S("getDebounceOptions"),&[])?);
if c.truth({let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_milliseconds_599.get()])?));if !c.truth(left){B(!c.truth(c.method(v_options_600.get(),S("includes"),&[v_milliseconds_599.get()])?))}else{left}}){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("This mouse does not support "),v_milliseconds_599.get(),S(" ms debounce.")])])?);
}}
store(&v_confirmed_601,{if c.truth(c.method(this,S("usesVerifiedR1ProMaxReceiverTransport"),&[])?){c.wait(c.method(this,S("writeR1ProMaxReceiverAdvanced"),&[D(0.0),v_milliseconds_599.get()])?)?}else{c.wait(c.method(this,S("writeAdvanced"),&[D(0.0),v_milliseconds_599.get()])?)?}});
if c.truth(B(!c.eq(v_confirmed_601.get(),v_milliseconds_599.get()))){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("The mouse kept "),v_confirmed_601.get(),S(" ms of debounce instead of "),v_milliseconds_599.get(),S(" ms.")])])?);
}}
let _=c.method(this,S("patch"),&[c.obj(&[(S("debounceMs"),v_confirmed_601.get())])])?;
let _=c.wait(c.method(this,S("commitA9Settings"),&[])?)?;
return Ok(v_confirmed_601.get());
}
Ok(U)
}
// AtkHidClient_setSleepTimeout @ 1759
fn v_AtkHidClient_setSleepTimeout_602(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_seconds_603=Cell::new(U);
store(&v_seconds_603,arg(args,0));
{
let v_valid_604=Cell::new(U);
let v_units_605=Cell::new(U);
let v_confirmedUnits_606=Cell::new(U);
let v_confirmed_607=Cell::new(U);
if c.truth(B(!c.truth(c.method(this,S("usesR1LiveSettings"),&[])?))){let _=c.wait(c.method(this,S("identify"),&[])?)?;}
store(&v_valid_604,{if c.truth({let left=c.method(this,S("isR1"),&[])?;if !c.truth(left){c.method(this,S("sharesR1Settings"),&[])?}else{left}}){c.method(c.method(this,S("getSleepOptions"),&[])?,S("includes"),&[v_seconds_603.get()])?}else{{let left={let left={let left=c.method(c.global("Number"),S("isInteger"),&[v_seconds_603.get()])?;if c.truth(left){B(c.cmp(v_seconds_603.get(),c.load("m_drivers_atk_hid",super::m_drivers_atk_hid::init,"SLEEP_STEP_SECONDS")?)>=0.0)}else{left}};if c.truth(left){B(c.cmp(v_seconds_603.get(),D(c.num(D(255.0))*c.num(c.load("m_drivers_atk_hid",super::m_drivers_atk_hid::init,"SLEEP_STEP_SECONDS")?)))<=0.0)}else{left}};if c.truth(left){B(c.eq(D(c.num(v_seconds_603.get())%c.num(c.load("m_drivers_atk_hid",super::m_drivers_atk_hid::init,"SLEEP_STEP_SECONDS")?)),D(0.0)))}else{left}}}});
if c.truth(B(!c.truth(v_valid_604.get()))){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("This mouse does not support a "),v_seconds_603.get(),S(" second sleep timeout.")])])?);
}}
store(&v_units_605,c.method(c.global("Math"),S("round"),&[D(c.num(v_seconds_603.get())/c.num(c.load("m_drivers_atk_hid",super::m_drivers_atk_hid::init,"SLEEP_STEP_SECONDS")?))])?);
store(&v_confirmedUnits_606,{if c.truth(c.method(this,S("usesVerifiedR1ProMaxReceiverTransport"),&[])?){c.wait(c.method(this,S("writeR1ProMaxReceiverAdvanced"),&[D(4.0),v_units_605.get()])?)?}else{c.wait(c.method(this,S("writeAdvanced"),&[D(4.0),v_units_605.get()])?)?}});
store(&v_confirmed_607,D(c.num(v_confirmedUnits_606.get())*c.num(c.load("m_drivers_atk_hid",super::m_drivers_atk_hid::init,"SLEEP_STEP_SECONDS")?)));
if c.truth(B(!c.eq(v_confirmed_607.get(),D(c.num(v_units_605.get())*c.num(c.load("m_drivers_atk_hid",super::m_drivers_atk_hid::init,"SLEEP_STEP_SECONDS")?))))){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("The mouse kept a "),v_confirmed_607.get(),S(" second sleep timeout instead of "),v_seconds_603.get(),S(" seconds.")])])?);
}}
let _=c.method(this,S("patch"),&[c.obj(&[(S("sleepTimeout"),v_confirmed_607.get())])])?;
let _=c.wait(c.method(this,S("commitA9Settings"),&[])?)?;
return Ok(v_confirmed_607.get());
}
Ok(U)
}
// AtkHidClient_setAdvancedFlag @ 1781
fn v_AtkHidClient_setAdvancedFlag_608(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_offset_609=Cell::new(U);
let v_enabled_610=Cell::new(U);
let v_field_611=Cell::new(U);
let v_label_612=Cell::new(U);
store(&v_offset_609,arg(args,0));
store(&v_enabled_610,arg(args,1));
store(&v_field_611,arg(args,2));
store(&v_label_612,arg(args,3));
{
let v_confirmed_613=Cell::new(U);
store(&v_confirmed_613,B(c.eq(c.wait(c.method(this,S("writeAdvanced"),&[v_offset_609.get(),{if c.truth(v_enabled_610.get()){D(1.0)}else{D(0.0)}}])?)?,D(1.0))));
if c.truth(B(!c.eq(v_confirmed_613.get(),v_enabled_610.get()))){return Err(c.new_(c.global("Error"),&[c.concat(&[S("The mouse left "),v_label_612.get(),S(" "),{if c.truth(v_confirmed_613.get()){S("on")}else{S("off")}},S(".")])])?);}
let _=c.method(this,S("patch"),&[c.obj(&[(v_field_611.get(),v_confirmed_613.get())])])?;
let _=c.wait(c.method(this,S("commitA9Settings"),&[])?)?;
return Ok(v_confirmed_613.get());
}
Ok(U)
}
// callback @ 1791
fn v_callback_617(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_offset_615=caps[0];
let v_value_616=caps[1];


{
let v_group_618=Cell::new(U);
store(&v_group_618,c.method(c.global("Array"),S("from"),&[c.wait(c.method(this,S("read"),&[c.get(c.load("m_drivers_atk_hid",super::m_drivers_atk_hid::init,"REGISTER")?,S("advanced"))?,c.load("m_drivers_atk_hid",super::m_drivers_atk_hid::init,"ADVANCED_LENGTH")?])?)?])?);
let _=c.method(v_group_618.get(),S("splice"),&{let mut v_v_619=Vec::new();v_v_619.push(c.val(v_offset_615));v_v_619.push(D(2.0));v_v_619.extend(c.items(c.call(c.load("m_endgame_gear_wireless",super::m_endgame_gear_wireless::init,"wePackScalarPair")?,U,&[c.val(v_value_616)])?)?);v_v_619})?;
let _=c.wait(c.method(this,S("write"),&[c.get(c.load("m_drivers_atk_hid",super::m_drivers_atk_hid::init,"REGISTER")?,S("advanced"))?,v_group_618.get()])?)?;
return Ok(c.get(c.wait(c.method(this,S("read"),&[c.get(c.load("m_drivers_atk_hid",super::m_drivers_atk_hid::init,"REGISTER")?,S("advanced"))?,c.load("m_drivers_atk_hid",super::m_drivers_atk_hid::init,"ADVANCED_LENGTH")?])?)?,c.val(v_offset_615))?);
}
Ok(U)
}
// AtkHidClient_writeAdvanced @ 1790
fn v_AtkHidClient_writeAdvanced_614(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_offset_615=c.slot(U);
let v_value_616=c.slot(U);
c.assign(v_offset_615,arg(args,0));
c.assign(v_value_616,arg(args,1));
{

return Ok(c.wait(c.method(this,S("inRowTransaction"),&[c.func(v_callback_617,true,Some(this),&[v_offset_615,v_value_616])])?)?);
}
Ok(U)
}
// callback @ 1823
fn v_callback_627(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_frame_626=caps[0];
let v_byte_628=Cell::new(U);
let v_index_629=Cell::new(U);
store(&v_byte_628,arg(args,0));
store(&v_index_629,arg(args,1));
Ok(B(c.eq(c.get(c.val(v_frame_626),c.add(c.load("m_drivers_atk_hid",super::m_drivers_atk_hid::init,"DATA_OFFSET")?,v_index_629.get()))?,v_byte_628.get())))
}
// callback @ 1817
fn v_callback_625(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_address_621=caps[0];
let v_block_622=caps[1];
let v_frame_626=c.slot(U);
c.assign(v_frame_626,arg(args,0));
Ok({let left={let left={let left={let left={let left={let left=B(c.eq(c.get(c.val(v_frame_626),D(0.0))?,c.load("m_endgame_gear_wireless",super::m_endgame_gear_wireless::init,"WE_CMD_WRITE_EEPROM")?));if c.truth(left){B(c.eq(c.get(c.val(v_frame_626),D(1.0))?,D(0.0)))}else{left}};if c.truth(left){B(c.eq(c.get(c.val(v_frame_626),D(2.0))?,D((c.int(D((c.int(c.val(v_address_621))>>(c.int(D(8.0))&31))as f64))&c.int(D(255.0)))as f64)))}else{left}};if c.truth(left){B(c.eq(c.get(c.val(v_frame_626),D(3.0))?,D((c.int(c.val(v_address_621))&c.int(D(255.0)))as f64)))}else{left}};if c.truth(left){B(c.eq(c.get(c.val(v_frame_626),D(4.0))?,c.get(c.val(v_block_622),S("length"))?))}else{left}};if c.truth(left){c.method(this,S("hasValidChecksum"),&[c.val(v_frame_626)])?}else{left}};if c.truth(left){c.method(c.val(v_block_622),S("every"),&[c.func(v_callback_627,false,Some(this),&[v_frame_626])])?}else{left}})
}
// AtkHidClient_writeR1ProMaxReceiverDpiColorGroup @ 1802
fn v_AtkHidClient_writeR1ProMaxReceiverDpiColorGroup_620(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_address_621=c.slot(U);
let v_block_622=c.slot(U);
c.assign(v_address_621,arg(args,0));
c.assign(v_block_622,arg(args,1));
{
let v_payload_623=Cell::new(U);
let _=c.wait(c.method(this,S("identify"),&[])?)?;
if c.truth(B(!c.truth(c.method(this,S("usesVerifiedR1ProMaxReceiverTransport"),&[])?))){{

return Err(c.new_(c.global("Error"),&[S("DPI stage colors are not available on this connection.")])?);
}}
if c.truth(B(!c.eq(c.get(c.val(v_block_622),S("length"))?,c.load("m_drivers_atk_hid",super::m_drivers_atk_hid::init,"R1_DPI_COLOR_GROUP_LENGTH")?))){{

return Err(c.new_(c.global("Error"),&[S("The DPI stage colour block has an invalid length.")])?);
}}
store(&v_payload_623,c.call(c.load("m_endgame_gear_wireless",super::m_endgame_gear_wireless::init,"weBuildCmdPayload")?,U,&[c.load("m_endgame_gear_wireless",super::m_endgame_gear_wireless::init,"WE_CMD_WRITE_EEPROM")?,c.list(&{let mut v_v_624=Vec::new();v_v_624.push(D(0.0));v_v_624.push(D((c.int(D((c.int(c.val(v_address_621))>>(c.int(D(8.0))&31))as f64))&c.int(D(255.0)))as f64));v_v_624.push(D((c.int(c.val(v_address_621))&c.int(D(255.0)))as f64));v_v_624.push(c.get(c.val(v_block_622),S("length"))?);v_v_624.extend(c.items(c.val(v_block_622))?);v_v_624})])?);
let _=c.wait(c.method(this,S("exchange"),&[v_payload_623.get(),c.func(v_callback_625,false,Some(this),&[v_address_621,v_block_622])])?)?;
}
Ok(U)
}
// callback @ 1847
fn v_callback_637(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_frame_636=caps[0];
let v_byte_638=Cell::new(U);
let v_index_639=Cell::new(U);
store(&v_byte_638,arg(args,0));
store(&v_index_639,arg(args,1));
Ok(B(c.eq(c.get(c.val(v_frame_636),c.add(c.load("m_drivers_atk_hid",super::m_drivers_atk_hid::init,"DATA_OFFSET")?,v_index_639.get()))?,v_byte_638.get())))
}
// callback @ 1841
fn v_callback_635(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_address_632=caps[0];
let v_block_631=caps[1];
let v_frame_636=c.slot(U);
c.assign(v_frame_636,arg(args,0));
Ok({let left={let left={let left={let left={let left={let left=B(c.eq(c.get(c.val(v_frame_636),D(0.0))?,c.load("m_endgame_gear_wireless",super::m_endgame_gear_wireless::init,"WE_CMD_WRITE_EEPROM")?));if c.truth(left){B(c.eq(c.get(c.val(v_frame_636),D(1.0))?,D(0.0)))}else{left}};if c.truth(left){B(c.eq(c.get(c.val(v_frame_636),D(2.0))?,D((c.int(D((c.int(c.val(v_address_632))>>(c.int(D(8.0))&31))as f64))&c.int(D(255.0)))as f64)))}else{left}};if c.truth(left){B(c.eq(c.get(c.val(v_frame_636),D(3.0))?,D((c.int(c.val(v_address_632))&c.int(D(255.0)))as f64)))}else{left}};if c.truth(left){B(c.eq(c.get(c.val(v_frame_636),D(4.0))?,c.get(c.val(v_block_631),S("length"))?))}else{left}};if c.truth(left){c.method(this,S("hasValidChecksum"),&[c.val(v_frame_636)])?}else{left}};if c.truth(left){c.method(c.val(v_block_631),S("every"),&[c.func(v_callback_637,false,Some(this),&[v_frame_636])])?}else{left}})
}
// AtkHidClient_writeR1ProMaxReceiverDpiLighting @ 1828
fn v_AtkHidClient_writeR1ProMaxReceiverDpiLighting_630(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_block_631=c.slot(U);
c.assign(v_block_631,arg(args,0));
{
let v_address_632=c.slot(U);
let v_payload_633=Cell::new(U);
let _=c.wait(c.method(this,S("identify"),&[])?)?;
if c.truth(B(!c.truth(c.method(this,S("usesVerifiedR1ProMaxReceiverTransport"),&[])?))){{

return Err(c.new_(c.global("Error"),&[S("DPI lighting is not available on this connection.")])?);
}}
c.assign(v_address_632,c.get(c.load("m_drivers_atk_hid",super::m_drivers_atk_hid::init,"REGISTER")?,S("dpiLighting"))?);
store(&v_payload_633,c.call(c.load("m_endgame_gear_wireless",super::m_endgame_gear_wireless::init,"weBuildCmdPayload")?,U,&[c.load("m_endgame_gear_wireless",super::m_endgame_gear_wireless::init,"WE_CMD_WRITE_EEPROM")?,c.list(&{let mut v_v_634=Vec::new();v_v_634.push(D(0.0));v_v_634.push(D((c.int(D((c.int(c.val(v_address_632))>>(c.int(D(8.0))&31))as f64))&c.int(D(255.0)))as f64));v_v_634.push(D((c.int(c.val(v_address_632))&c.int(D(255.0)))as f64));v_v_634.push(c.get(c.val(v_block_631),S("length"))?);v_v_634.extend(c.items(c.val(v_block_631))?);v_v_634})])?);
let _=c.wait(c.method(this,S("exchange"),&[v_payload_633.get(),c.func(v_callback_635,false,Some(this),&[v_address_632,v_block_631])])?)?;
}
Ok(U)
}
// AtkHidClient_readR1DpiColors @ 1849
fn v_AtkHidClient_readR1DpiColors_640(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_stageCount_641=Cell::new(U);
store(&v_stageCount_641,arg(args,0));
{
let v_dpiStageColors_642=Cell::new(U);
store(&v_dpiStageColors_642,c.list(&[]));
{let v_groupIndex_644=Cell::new(U);store(&v_groupIndex_644,D(0.0));'v_loop_643: while c.truth(B(c.cmp(v_groupIndex_644.get(),c.method(c.global("Math"),S("ceil"),&[D(c.num(v_stageCount_641.get())/c.num(D(2.0)))])?)<0.0)){c.step()?;'v_loop_643_next: {{
let v_group_645=Cell::new(U);
store(&v_group_645,c.wait(c.method(this,S("read"),&[c.add(c.get(c.load("m_drivers_atk_hid",super::m_drivers_atk_hid::init,"REGISTER")?,S("dpiColorBase"))?,D(c.num(v_groupIndex_644.get())*c.num(c.load("m_drivers_atk_hid",super::m_drivers_atk_hid::init,"R1_DPI_COLOR_GROUP_LENGTH")?))),c.load("m_drivers_atk_hid",super::m_drivers_atk_hid::init,"R1_DPI_COLOR_GROUP_LENGTH")?])?)?);
{let v_slot_647=Cell::new(U);store(&v_slot_647,D(0.0));'v_loop_646: while c.truth({let left=B(c.cmp(v_slot_647.get(),D(2.0))<0.0);if c.truth(left){B(c.cmp(c.get(v_dpiStageColors_642.get(),S("length"))?,v_stageCount_641.get())<0.0)}else{left}}){c.step()?;'v_loop_646_next: {{
let v_color_648=Cell::new(U);
store(&v_color_648,c.call(c.load("m_drivers_atk_hid",super::m_drivers_atk_hid::init,"unpackRgb")?,U,&[c.method(v_group_645.get(),S("subarray"),&[D(c.num(v_slot_647.get())*c.num(D(4.0))),c.add(D(c.num(v_slot_647.get())*c.num(D(4.0))),D(4.0))])?])?);
if c.truth(B(!c.truth(v_color_648.get()))){return Err(c.new_(c.global("Error"),&[S("The mouse reported a DPI stage color that failed its checksum.")])?);}
let _=c.method(v_dpiStageColors_642.get(),S("push"),&[v_color_648.get()])?;
}}let _={let old=v_slot_647.get();let new=c.add(old,D(1.0));store(&v_slot_647,new);new};}}
}}let _={let old=v_groupIndex_644.get();let new=c.add(old,D(1.0));store(&v_groupIndex_644,new);new};}}
return Ok(v_dpiStageColors_642.get());
}
Ok(U)
}
// AtkHidClient_readR1Extras @ 1862
fn v_AtkHidClient_readR1Extras_649(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_stageCount_650=Cell::new(U);
store(&v_stageCount_650,arg(args,0));
{

{let result=match (||->Result<Flow,V>{{
let v_performance_651=Cell::new(U);
let v_lighting_652=Cell::new(U);
let v_dpiStageColors_653=Cell::new(U);
let v_performanceMode_654=Cell::new(U);
store(&v_performance_651,c.wait(c.method(this,S("read"),&[c.get(c.load("m_drivers_atk_hid",super::m_drivers_atk_hid::init,"REGISTER")?,S("sensorPerformance"))?,c.load("m_drivers_atk_hid",super::m_drivers_atk_hid::init,"R1_SENSOR_PERFORMANCE_LENGTH")?])?)?);
store(&v_lighting_652,c.method(this,S("decodeR1DpiLighting"),&[c.wait(c.method(this,S("read"),&[c.get(c.load("m_drivers_atk_hid",super::m_drivers_atk_hid::init,"REGISTER")?,S("dpiLighting"))?,c.load("m_drivers_atk_hid",super::m_drivers_atk_hid::init,"R1_DPI_LIGHTING_LENGTH")?])?)?])?);
store(&v_dpiStageColors_653,c.wait(c.method(this,S("readR1DpiColors"),&[v_stageCount_650.get()])?)?);
store(&v_performanceMode_654,c.call(c.load("m_endgame_gear_wireless",super::m_endgame_gear_wireless::init,"weUnpackScalarPair")?,U,&[c.get(v_performance_651.get(),D(4.0))?,c.get(v_performance_651.get(),D(5.0))?])?);
if c.truth({let left={let left=B(!c.eq(v_performanceMode_654.get(),D(0.0)));if c.truth(left){B(!c.eq(v_performanceMode_654.get(),D(1.0)))}else{left}};if !c.truth(left){B(!c.truth(v_lighting_652.get()))}else{left}}){{

return Err(c.new_(c.global("Error"),&[S("The mouse reported invalid R1 extended settings.")])?);
}}
return Ok(Flow::Return({let v_obj_655=c.obj(&[]);c.set(v_obj_655,S("dpiStageColors"),v_dpiStageColors_653.get())?;
c.set(v_obj_655,S("performanceMode"),B(c.eq(v_performanceMode_654.get(),D(1.0))))?;
c.set(v_obj_655,S("longRangeMode"),c.wait(c.method(this,S("readLongRangeMode"),&[])?)?)?;
c.copy(v_obj_655,v_lighting_652.get())?;v_obj_655}));
}Ok(Flow::Next)})(){Err(caught)=>(||->Result<Flow,V>{{

return Ok(Flow::Return(Null));
}Ok(Flow::Next)})(),other=>other};match result? {Flow::Next=>{},Flow::Return(v)=>{return Ok(v);},Flow::Break=>{unreachable!();},Flow::Continue=>{unreachable!();}}}
}
Ok(U)
}
// AtkHidClient_readA9Extras @ 1888
fn v_AtkHidClient_readA9Extras_656(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_stageCount_657=Cell::new(U);
store(&v_stageCount_657,arg(args,0));
{
let v_extras_658=Cell::new(U);
store(&v_extras_658,c.obj(&[]));
{let result=match (||->Result<Flow,V>{{
let v_lighting_659=Cell::new(U);
store(&v_lighting_659,c.method(this,S("decodeR1DpiLighting"),&[c.wait(c.method(this,S("read"),&[c.get(c.load("m_drivers_atk_hid",super::m_drivers_atk_hid::init,"REGISTER")?,S("dpiLighting"))?,c.load("m_drivers_atk_hid",super::m_drivers_atk_hid::init,"R1_DPI_LIGHTING_LENGTH")?])?)?])?);
if c.truth(v_lighting_659.get()){let _=c.method(c.global("Object"),S("assign"),&[v_extras_658.get(),v_lighting_659.get()])?;}
}Ok(Flow::Next)})(){Err(caught)=>(||->Result<Flow,V>{{


}Ok(Flow::Next)})(),other=>other};match result? {Flow::Next=>{},Flow::Return(v)=>{return Ok(v);},Flow::Break=>{unreachable!();},Flow::Continue=>{unreachable!();}}}
{let result=match (||->Result<Flow,V>{{

let _={let obj=v_extras_658.get();let key=S("dpiStageColors");c.set(obj,key,c.wait(c.method(this,S("readR1DpiColors"),&[v_stageCount_657.get()])?)?)?};
}Ok(Flow::Next)})(){Err(caught)=>(||->Result<Flow,V>{{


}Ok(Flow::Next)})(),other=>other};match result? {Flow::Next=>{},Flow::Return(v)=>{return Ok(v);},Flow::Break=>{unreachable!();},Flow::Continue=>{unreachable!();}}}
if c.truth(c.method(this,S("isWireless"),&[])?){{

{let result=match (||->Result<Flow,V>{{

let _={let obj=v_extras_658.get();let key=S("longRangeMode");c.set(obj,key,c.wait(c.method(this,S("readLongRangeMode"),&[])?)?)?};
}Ok(Flow::Next)})(){Err(caught)=>(||->Result<Flow,V>{{


}Ok(Flow::Next)})(),other=>other};match result? {Flow::Next=>{},Flow::Return(v)=>{return Ok(v);},Flow::Break=>{unreachable!();},Flow::Continue=>{unreachable!();}}}
}}
return Ok(v_extras_658.get());
}
Ok(U)
}
// callback @ 1919
fn v_callback_663(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(Null)
}
// AtkHidClient_readPerformanceMode @ 1918
fn v_AtkHidClient_readPerformanceMode_660(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_row_661=Cell::new(U);
let v_mode_662=Cell::new(U);
store(&v_row_661,c.wait(c.method(c.method(this,S("read"),&[c.get(c.load("m_drivers_atk_hid",super::m_drivers_atk_hid::init,"REGISTER")?,S("sensorPerformance"))?,c.load("m_drivers_atk_hid",super::m_drivers_atk_hid::init,"R1_SENSOR_PERFORMANCE_LENGTH")?])?,S("catch"),&[c.func(v_callback_663,false,Some(this),&[])])?)?);
store(&v_mode_662,{if c.truth(v_row_661.get()){c.call(c.load("m_endgame_gear_wireless",super::m_endgame_gear_wireless::init,"weUnpackScalarPair")?,U,&[c.get(v_row_661.get(),D(4.0))?,c.get(v_row_661.get(),D(5.0))?])?}else{Null}});
return Ok({if c.truth({let left=B(c.eq(v_mode_662.get(),D(0.0)));if !c.truth(left){B(c.eq(v_mode_662.get(),D(1.0)))}else{left}}){B(c.eq(v_mode_662.get(),D(1.0)))}else{Null}});
}
Ok(U)
}
// AtkHidClient_decodeR1DpiLighting @ 1923
fn v_AtkHidClient_decodeR1DpiLighting_664(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_block_665=Cell::new(U);
store(&v_block_665,arg(args,0));
{
let v_effectIsZero_666=Cell::new(U);
let v_brightnessIsZero_667=Cell::new(U);
let v_enabledIsZero_668=Cell::new(U);
let v_effect_669=Cell::new(U);
let v_brightness_670=Cell::new(U);
let v_speed_671=Cell::new(U);
let v_enabled_672=Cell::new(U);
let v_brightnessIndex_673=Cell::new(U);
let v_speedIndex_674=Cell::new(U);
if c.truth(B(c.cmp(c.get(v_block_665.get(),S("length"))?,c.load("m_drivers_atk_hid",super::m_drivers_atk_hid::init,"R1_DPI_LIGHTING_LENGTH")?)<0.0)){return Ok(Null);}
store(&v_effectIsZero_666,{let left=B(c.eq(c.get(v_block_665.get(),D(0.0))?,D(0.0)));if c.truth(left){B(c.eq(c.get(v_block_665.get(),D(1.0))?,D(0.0)))}else{left}});
store(&v_brightnessIsZero_667,{let left=B(c.eq(c.get(v_block_665.get(),D(2.0))?,D(0.0)));if c.truth(left){B(c.eq(c.get(v_block_665.get(),D(3.0))?,D(0.0)))}else{left}});
store(&v_enabledIsZero_668,{let left=B(c.eq(c.get(v_block_665.get(),D(6.0))?,D(0.0)));if c.truth(left){B(c.eq(c.get(v_block_665.get(),D(7.0))?,D(0.0)))}else{left}});
store(&v_effect_669,{if c.truth(v_effectIsZero_666.get()){D(0.0)}else{c.call(c.load("m_endgame_gear_wireless",super::m_endgame_gear_wireless::init,"weUnpackScalarPair")?,U,&[c.get(v_block_665.get(),D(0.0))?,c.get(v_block_665.get(),D(1.0))?])?}});
store(&v_brightness_670,{if c.truth(v_brightnessIsZero_667.get()){Null}else{c.call(c.load("m_endgame_gear_wireless",super::m_endgame_gear_wireless::init,"weUnpackScalarPair")?,U,&[c.get(v_block_665.get(),D(2.0))?,c.get(v_block_665.get(),D(3.0))?])?}});
store(&v_speed_671,c.call(c.load("m_endgame_gear_wireless",super::m_endgame_gear_wireless::init,"weUnpackScalarPair")?,U,&[c.get(v_block_665.get(),D(4.0))?,c.get(v_block_665.get(),D(5.0))?])?);
store(&v_enabled_672,{if c.truth({let left=c.method(this,S("isA9Ultimate"),&[])?;if c.truth(left){v_enabledIsZero_668.get()}else{left}}){D(0.0)}else{c.call(c.load("m_endgame_gear_wireless",super::m_endgame_gear_wireless::init,"weUnpackScalarPair")?,U,&[c.get(v_block_665.get(),D(6.0))?,c.get(v_block_665.get(),D(7.0))?])?}});
store(&v_brightnessIndex_673,{if c.truth(c.method(this,S("isA9Ultimate"),&[])?){{if c.truth(v_brightnessIsZero_667.get()){D(0.0)}else{{if c.truth(B(c.eq(v_brightness_670.get(),Null))){D(1.0)}else{{if c.truth(B(c.cmp(v_brightness_670.get(),D(16.0))<=0.0)){D(0.0)}else{{if c.truth(B(c.cmp(v_brightness_670.get(),D(128.0))<=0.0)){D(1.0)}else{D(2.0)}}}}}}}}}else{{if c.truth(B(c.eq(v_brightness_670.get(),Null))){D(1.0)}else{c.method(c.load("m_drivers_atk_hid",super::m_drivers_atk_hid::init,"R1_DPI_BRIGHTNESS")?,S("indexOf"),&[v_brightness_670.get()])?}}}});
store(&v_speedIndex_674,c.method(c.load("m_drivers_atk_hid",super::m_drivers_atk_hid::init,"R1_DPI_SPEED")?,S("indexOf"),&[v_speed_671.get()])?);
if c.truth({let left={let left=B(c.cmp(v_brightnessIndex_673.get(),D(0.0))<0.0);if !c.truth(left){B(c.cmp(v_speedIndex_674.get(),D(0.0))<0.0)}else{left}};if !c.truth(left){{let left=B(!c.eq(v_enabled_672.get(),D(0.0)));if c.truth(left){B(!c.eq(v_enabled_672.get(),D(1.0)))}else{left}}}else{left}}){return Ok(Null);}
if c.truth({let left=c.method(this,S("isR1Pro"),&[])?;if c.truth(left){B(c.eq(v_enabled_672.get(),D(0.0)))}else{left}}){{

return Ok(c.obj(&[(S("dpiLedMode"),D(0.0)),
(S("dpiLedBrightness"),v_brightnessIndex_673.get()),
(S("dpiLedSpeed"),v_speedIndex_674.get())]));
}}
if c.truth(B(c.eq(v_effect_669.get(),D(0.0)))){{

return Ok(c.obj(&[(S("dpiLedMode"),D(0.0)),
(S("dpiLedBrightness"),v_brightnessIndex_673.get()),
(S("dpiLedSpeed"),v_speedIndex_674.get())]));
}}
if c.truth(B(c.eq(v_effect_669.get(),D(2.0)))){{

return Ok(c.obj(&[(S("dpiLedMode"),D(2.0)),
(S("dpiLedBrightness"),v_brightnessIndex_673.get()),
(S("dpiLedSpeed"),v_speedIndex_674.get())]));
}}
if c.truth(B(c.eq(v_effect_669.get(),D(1.0)))){{

return Ok(c.obj(&[(S("dpiLedMode"),{if c.truth(B(c.eq(v_enabled_672.get(),D(0.0)))){D(0.0)}else{D(1.0)}}),
(S("dpiLedBrightness"),v_brightnessIndex_673.get()),
(S("dpiLedSpeed"),v_speedIndex_674.get())]));
}}
return Ok(Null);
}
Ok(U)
}
// callback @ 1973
fn v_callback_677(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_frame_678=Cell::new(U);
store(&v_frame_678,arg(args,0));
Ok({let left={let left={let left={let left=B(c.eq(c.get(v_frame_678.get(),D(0.0))?,c.load("m_drivers_atk_hid",super::m_drivers_atk_hid::init,"GET_LONG_RANGE_COMMAND")?));if c.truth(left){B(c.eq(c.get(v_frame_678.get(),D(1.0))?,D(0.0)))}else{left}};if c.truth(left){B(c.cmp(c.get(v_frame_678.get(),D(4.0))?,D(1.0))>=0.0)}else{left}};if c.truth(left){B(c.cmp(c.get(v_frame_678.get(),c.load("m_drivers_atk_hid",super::m_drivers_atk_hid::init,"DATA_OFFSET")?)?,D(1.0))<=0.0)}else{left}};if c.truth(left){c.method(this,S("hasValidChecksum"),&[v_frame_678.get()])?}else{left}})
}
// AtkHidClient_readLongRangeMode @ 1972
fn v_AtkHidClient_readLongRangeMode_675(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_reply_676=Cell::new(U);
store(&v_reply_676,c.wait(c.method(this,S("exchange"),&[c.call(c.load("m_endgame_gear_wireless",super::m_endgame_gear_wireless::init,"weBuildCmdPayload")?,U,&[c.load("m_drivers_atk_hid",super::m_drivers_atk_hid::init,"GET_LONG_RANGE_COMMAND")?])?,c.func(v_callback_677,false,Some(this),&[])])?)?);
return Ok(B(c.eq(c.get(v_reply_676.get(),c.load("m_drivers_atk_hid",super::m_drivers_atk_hid::init,"DATA_OFFSET")?)?,D(1.0))));
}
Ok(U)
}
// callback @ 2002
fn v_callback_687(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_frame_686=caps[0];
let v_byte_688=Cell::new(U);
let v_index_689=Cell::new(U);
store(&v_byte_688,arg(args,0));
store(&v_index_689,arg(args,1));
Ok(B(c.eq(c.get(c.val(v_frame_686),c.add(c.load("m_drivers_atk_hid",super::m_drivers_atk_hid::init,"DATA_OFFSET")?,v_index_689.get()))?,v_byte_688.get())))
}
// callback @ 1996
fn v_callback_685(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_address_681=caps[0];
let v_block_682=caps[1];
let v_frame_686=c.slot(U);
c.assign(v_frame_686,arg(args,0));
Ok({let left={let left={let left={let left={let left={let left=B(c.eq(c.get(c.val(v_frame_686),D(0.0))?,c.load("m_endgame_gear_wireless",super::m_endgame_gear_wireless::init,"WE_CMD_WRITE_EEPROM")?));if c.truth(left){B(c.eq(c.get(c.val(v_frame_686),D(1.0))?,D(0.0)))}else{left}};if c.truth(left){B(c.eq(c.get(c.val(v_frame_686),D(2.0))?,D((c.int(D((c.int(c.val(v_address_681))>>(c.int(D(8.0))&31))as f64))&c.int(D(255.0)))as f64)))}else{left}};if c.truth(left){B(c.eq(c.get(c.val(v_frame_686),D(3.0))?,D((c.int(c.val(v_address_681))&c.int(D(255.0)))as f64)))}else{left}};if c.truth(left){B(c.eq(c.get(c.val(v_frame_686),D(4.0))?,c.get(c.val(v_block_682),S("length"))?))}else{left}};if c.truth(left){c.method(this,S("hasValidChecksum"),&[c.val(v_frame_686)])?}else{left}};if c.truth(left){c.method(c.val(v_block_682),S("every"),&[c.func(v_callback_687,false,Some(this),&[v_frame_686])])?}else{left}})
}
// AtkHidClient_writeR1ProMaxReceiverPerformanceBlock @ 1981
fn v_AtkHidClient_writeR1ProMaxReceiverPerformanceBlock_679(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_change_680=Cell::new(U);
store(&v_change_680,arg(args,0));
{
let v_address_681=c.slot(U);
let v_block_682=c.slot(U);
let v_payload_683=Cell::new(U);
let _=c.wait(c.method(this,S("identify"),&[])?)?;
if c.truth(B(!c.truth(c.method(this,S("usesVerifiedR1ProMaxReceiverTransport"),&[])?))){{

return Err(c.new_(c.global("Error"),&[S("Performance mode is not available on this connection.")])?);
}}
c.assign(v_address_681,c.get(c.load("m_drivers_atk_hid",super::m_drivers_atk_hid::init,"REGISTER")?,S("sensorPerformance"))?);
c.assign(v_block_682,c.method(c.global("Array"),S("from"),&[c.wait(c.method(this,S("read"),&[c.val(v_address_681),c.load("m_drivers_atk_hid",super::m_drivers_atk_hid::init,"R1_SENSOR_PERFORMANCE_LENGTH")?])?)?])?);
let _=c.call(v_change_680.get(),U,&[c.val(v_block_682)])?;
store(&v_payload_683,c.call(c.load("m_endgame_gear_wireless",super::m_endgame_gear_wireless::init,"weBuildCmdPayload")?,U,&[c.load("m_endgame_gear_wireless",super::m_endgame_gear_wireless::init,"WE_CMD_WRITE_EEPROM")?,c.list(&{let mut v_v_684=Vec::new();v_v_684.push(D(0.0));v_v_684.push(D((c.int(D((c.int(c.val(v_address_681))>>(c.int(D(8.0))&31))as f64))&c.int(D(255.0)))as f64));v_v_684.push(D((c.int(c.val(v_address_681))&c.int(D(255.0)))as f64));v_v_684.push(c.get(c.val(v_block_682),S("length"))?);v_v_684.extend(c.items(c.val(v_block_682))?);v_v_684})])?);
let _=c.wait(c.method(this,S("exchange"),&[v_payload_683.get(),c.func(v_callback_685,false,Some(this),&[v_address_681,v_block_682])])?)?;
return Ok(c.wait(c.method(this,S("read"),&[c.val(v_address_681),c.load("m_drivers_atk_hid",super::m_drivers_atk_hid::init,"R1_SENSOR_PERFORMANCE_LENGTH")?])?)?);
}
Ok(U)
}
// AtkHidClient_writePerformanceBlock @ 2006
fn v_AtkHidClient_writePerformanceBlock_690(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_change_691=Cell::new(U);
store(&v_change_691,arg(args,0));
{
let v_block_692=Cell::new(U);
let _=c.wait(c.method(this,S("identify"),&[])?)?;
if c.truth({let left=B(!c.truth(c.method(this,S("usesVerifiedR1WiredTransport"),&[])?));if c.truth(left){B(!c.truth(c.method(this,S("isA9PlusNearlink"),&[])?))}else{left}}){{

return Err(c.new_(c.global("Error"),&[S("Performance mode is not available on this connection.")])?);
}}
store(&v_block_692,c.method(c.global("Array"),S("from"),&[c.wait(c.method(this,S("read"),&[c.get(c.load("m_drivers_atk_hid",super::m_drivers_atk_hid::init,"REGISTER")?,S("sensorPerformance"))?,c.load("m_drivers_atk_hid",super::m_drivers_atk_hid::init,"R1_SENSOR_PERFORMANCE_LENGTH")?])?)?])?);
let _=c.call(v_change_691.get(),U,&[v_block_692.get()])?;
let _=c.wait(c.method(this,S("write"),&[c.get(c.load("m_drivers_atk_hid",super::m_drivers_atk_hid::init,"REGISTER")?,S("sensorPerformance"))?,v_block_692.get()])?)?;
return Ok(c.wait(c.method(this,S("read"),&[c.get(c.load("m_drivers_atk_hid",super::m_drivers_atk_hid::init,"REGISTER")?,S("sensorPerformance"))?,c.load("m_drivers_atk_hid",super::m_drivers_atk_hid::init,"R1_SENSOR_PERFORMANCE_LENGTH")?])?)?);
}
Ok(U)
}
// AtkHidClient_dpiAddress @ 2016
fn v_AtkHidClient_dpiAddress_693(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_index_694=Cell::new(U);
store(&v_index_694,arg(args,0));
{
let v_sensor_695=Cell::new(U);
store(&v_sensor_695,c.method(this,S("sensorKey"),&[])?);
if c.truth({let left=v_sensor_695.get();if c.truth(left){B(c.eq(c.get(c.get(c.load("m_atk_index",super::m_atk_index::init,"ATK_SENSORS")?,v_sensor_695.get())?,S("family"))?,S("paw3955master")))}else{left}}){{

return Ok(c.add(c.get(c.load("m_drivers_atk_hid",super::m_drivers_atk_hid::init,"REGISTER")?,S("paw3955DpiBase"))?,D(c.num(v_index_694.get())*c.num(c.call(c.load("m_atk_index",super::m_atk_index::init,"atkDpiStageLength")?,U,&[v_sensor_695.get()])?))));
}}
return Ok(c.add(c.get(c.load("m_drivers_atk_hid",super::m_drivers_atk_hid::init,"REGISTER")?,S("dpiBase"))?,D(c.num(v_index_694.get())*c.num(c.load("m_drivers_atk_hid",super::m_drivers_atk_hid::init,"DPI_STAGE_LENGTH")?))));
}
Ok(U)
}
// callback @ 2032
fn v_callback_702(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_total_703=Cell::new(U);
let v_byte_704=Cell::new(U);
store(&v_total_703,arg(args,0));
store(&v_byte_704,arg(args,1));
Ok(c.add(v_total_703.get(),v_byte_704.get()))
}
// AtkHidClient_readDpiStage @ 2023
fn v_AtkHidClient_readDpiStage_696(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_index_697=Cell::new(U);
store(&v_index_697,arg(args,0));
{
let v_sensor_698=Cell::new(U);
let v_data_699=Cell::new(U);
let v_stage_700=Cell::new(U);
store(&v_sensor_698,c.method(this,S("sensorKey"),&[])?);
store(&v_data_699,c.wait(c.method(this,S("read"),&[c.method(this,S("dpiAddress"),&[v_index_697.get()])?,c.call(c.load("m_atk_index",super::m_atk_index::init,"atkDpiStageLength")?,U,&[v_sensor_698.get()])?])?)?);
store(&v_stage_700,{if c.truth(v_sensor_698.get()){c.call(c.load("m_atk_index",super::m_atk_index::init,"atkUnpackDpiStageForSensor")?,U,&[v_sensor_698.get(),v_data_699.get()])?}else{c.call(c.load("m_atk_index",super::m_atk_index::init,"atkUnpackDpiStage")?,U,&[v_data_699.get()])?}});
if c.truth(B(!c.truth(v_stage_700.get()))){{
let v_checksumValid_701=Cell::new(U);
store(&v_checksumValid_701,B(c.eq(D(c.num(c.method(v_data_699.get(),S("reduce"),&[c.func(v_callback_702,false,Some(this),&[]),D(0.0)])?)%c.num(D(256.0))),D(85.0))));
return Err(c.new_(c.global("Error"),&[{if c.truth(v_checksumValid_701.get()){S("The mouse reported a DPI stage this sensor cannot produce; the model may be misidentified.")}else{S("The mouse reported a DPI stage that failed its checksum.")}}])?);
}}
return Ok(v_stage_700.get());
}
Ok(U)
}
// AtkHidClient_stageIndex @ 2039
fn v_AtkHidClient_stageIndex_705(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_system_706=Cell::new(U);
store(&v_system_706,arg(args,0));
{
let v_stages_707=Cell::new(U);
store(&v_stages_707,c.method(this,S("stageCount"),&[v_system_706.get()])?);
return Ok(c.method(c.global("Math"),S("min"),&[c.get(v_system_706.get(),D(4.0))?,D(c.num(v_stages_707.get())-c.num(D(1.0)))])?);
}
Ok(U)
}
// AtkHidClient_stageCount @ 2043
fn v_AtkHidClient_stageCount_708(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_system_709=Cell::new(U);
store(&v_system_709,arg(args,0));
{
let v_max_710=Cell::new(U);
store(&v_max_710,{if c.truth({let left=c.method(this,S("isR1"),&[])?;if !c.truth(left){c.method(this,S("isA9Ultimate"),&[])?}else{left}}){c.load("m_drivers_atk_hid",super::m_drivers_atk_hid::init,"R1_MAX_DPI_STAGES")?}else{c.load("m_drivers_atk_hid",super::m_drivers_atk_hid::init,"MAX_DPI_STAGES")?}});
return Ok(c.method(c.global("Math"),S("min"),&[c.method(c.global("Math"),S("max"),&[c.get(v_system_709.get(),D(2.0))?,D(1.0)])?,v_max_710.get()])?);
}
Ok(U)
}
// callback @ 2048
fn v_callback_714(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_value_712=caps[0];
let v_code_715=Cell::new(U);
let v_v_716=arg(args,0);store(&v_code_715,c.get(v_v_716,D(0.0))?);
Ok(B(c.eq(v_code_715.get(),c.val(v_value_712))))
}
// AtkHidClient_decodePollingRate @ 2047
fn v_AtkHidClient_decodePollingRate_711(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_value_712=c.slot(U);
c.assign(v_value_712,arg(args,0));
{
let v_match_713=Cell::new(U);
store(&v_match_713,c.method(c.load("m_drivers_atk_hid",super::m_drivers_atk_hid::init,"POLLING_RATES")?,S("find"),&[c.func(v_callback_714,false,Some(this),&[v_value_712])])?);
if c.truth(B(!c.truth(v_match_713.get()))){return Err(c.new_(c.global("Error"),&[c.concat(&[S("The mouse reported an unknown polling-rate value 0x"),c.method(c.val(v_value_712),S("toString"),&[D(16.0)])?,S(".")])])?);}
return Ok(c.get(v_match_713.get(),D(1.0))?);
}
Ok(U)
}
// callback @ 2055
fn v_callback_721(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_code_718=caps[0];
let v_value_722=Cell::new(U);
let v_v_723=arg(args,0);store(&v_value_722,c.get(v_v_723,D(0.0))?);
Ok(B(c.eq(v_value_722.get(),c.val(v_code_718))))
}
// callback @ 2057
fn v_callback_725(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_code_718=caps[0];
let v_value_726=Cell::new(U);
let v_v_727=arg(args,0);store(&v_value_726,c.get(v_v_727,D(0.0))?);
Ok(B(c.eq(v_value_726.get(),c.val(v_code_718))))
}
// AtkHidClient_decodeLiftOffDistance @ 2053
fn v_AtkHidClient_decodeLiftOffDistance_717(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_code_718=c.slot(U);
c.assign(v_code_718,arg(args,0));
{
let v_millimetres_719=Cell::new(U);
if c.truth(c.method(this,S("isX1ProMax"),&[])?){return Ok({let left='v_opt_720: {c.get({let optional=c.method(c.load("m_drivers_atk_hid",super::m_drivers_atk_hid::init,"X1_LIFT_OFF_CODES")?,S("find"),&[c.func(v_callback_721,false,Some(this),&[v_code_718])])?;if optional.nil(){break 'v_opt_720 U;}optional},D(1.0))?};if left.nil(){Null}else{left}});}
if c.truth(c.method(this,S("usesR1LiftOffCodes"),&[])?){return Ok({let left='v_opt_724: {c.get({let optional=c.method(c.load("m_drivers_atk_hid",super::m_drivers_atk_hid::init,"R1_LIFT_OFF_CODES")?,S("find"),&[c.func(v_callback_725,false,Some(this),&[v_code_718])])?;if optional.nil(){break 'v_opt_724 U;}optional},D(1.0))?};if left.nil(){Null}else{left}});}
store(&v_millimetres_719,c.call(c.load("m_atk_index",super::m_atk_index::init,"atkDecodeLiftOff")?,U,&[c.val(v_code_718)])?);
if c.truth(B(c.eq(v_millimetres_719.get(),Null))){return Ok(Null);}
if c.truth(B(c.cmp(v_millimetres_719.get(),D(1.0))<0.0)){return Ok(S("Low"));}
return Ok({if c.truth(B(c.cmp(v_millimetres_719.get(),D(1.5))<0.0)){S("Medium")}else{S("High")}});
}
Ok(U)
}
// AtkHidClient_supportsLiftOffScale @ 2065
fn v_AtkHidClient_supportsLiftOffScale_728(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_sensor_729=Cell::new(U);
store(&v_sensor_729,c.method(this,S("sensorKey"),&[])?);
return Ok({let left=B(c.eq(v_sensor_729.get(),S("PAW3950Ultra")));if !c.truth(left){B(c.eq(v_sensor_729.get(),S("PAW3955Master")))}else{left}});
}
Ok(U)
}
// AtkHidClient_liftOffScale @ 2069
fn v_AtkHidClient_liftOffScale_730(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_code_731=Cell::new(U);
store(&v_code_731,arg(args,0));
{
let v_millimetres_732=Cell::new(U);
store(&v_millimetres_732,c.call(c.load("m_atk_index",super::m_atk_index::init,"atkDecodeLiftOff")?,U,&[v_code_731.get()])?);
if c.truth(B(c.eq(v_millimetres_732.get(),Null))){return Ok(Null);}
return Ok(c.obj(&[(S("value"),v_code_731.get()),
(S("min"),c.load("m_atk_index",super::m_atk_index::init,"ATK_LIFT_OFF_MIN_CODE")?),
(S("max"),c.load("m_atk_index",super::m_atk_index::init,"ATK_LIFT_OFF_MAX_CODE")?),
(S("millimetres"),v_millimetres_732.get()),
(S("minMillimetres"),c.call(c.load("m_atk_index",super::m_atk_index::init,"atkDecodeLiftOff")?,U,&[c.load("m_atk_index",super::m_atk_index::init,"ATK_LIFT_OFF_MIN_CODE")?])?),
(S("maxMillimetres"),c.call(c.load("m_atk_index",super::m_atk_index::init,"atkDecodeLiftOff")?,U,&[c.load("m_atk_index",super::m_atk_index::init,"ATK_LIFT_OFF_MAX_CODE")?])?)]));
}
Ok(U)
}
// AtkHidClient_decodeAngle @ 2082
fn v_AtkHidClient_decodeAngle_733(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_byte_734=Cell::new(U);
store(&v_byte_734,arg(args,0));
{

return Ok({if c.truth(B(c.cmp(v_byte_734.get(),D(128.0))>0.0)){D(c.num(v_byte_734.get())-c.num(D(256.0)))}else{v_byte_734.get()}});
}
Ok(U)
}
// callback @ 2097
fn v_callback_740(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_code_738=caps[0];
let v_value_741=Cell::new(U);
let v_v_742=arg(args,0);store(&v_value_741,c.get(v_v_742,D(0.0))?);
Ok(B(c.eq(v_value_741.get(),c.val(v_code_738))))
}
// callback @ 2101
fn v_callback_745(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(Null)
}
// AtkHidClient_readPollingRate @ 2090
fn v_AtkHidClient_readPollingRate_735(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_system_736=Cell::new(U);
store(&v_system_736,arg(args,0));
{
let v_rate_737=Cell::new(U);
if c.truth(c.method(this,S("usesR1SystemRowPolling"),&[])?){{
let v_code_738=c.slot(U);
let v_match_739=Cell::new(U);
c.assign(v_code_738,c.get({let left=v_system_736.get();if left.nil(){c.wait(c.method(this,S("read"),&[c.get(c.load("m_drivers_atk_hid",super::m_drivers_atk_hid::init,"REGISTER")?,S("system"))?,c.load("m_drivers_atk_hid",super::m_drivers_atk_hid::init,"SYSTEM_LENGTH")?])?)?}else{left}},D(0.0))?);
store(&v_match_739,c.method(c.load("m_drivers_atk_hid",super::m_drivers_atk_hid::init,"POLLING_RATES")?,S("find"),&[c.func(v_callback_740,false,Some(this),&[v_code_738])])?);
return Ok({if c.truth(v_match_739.get()){c.method(c.global("Math"),S("min"),&[c.get(v_match_739.get(),D(1.0))?,D(1000.0)])?}else{D(1000.0)}});
}}
if c.truth(c.method(this,S("usesR1LiveSettings"),&[])?){{
let v_settings_743=Cell::new(U);
let v_decoded_744=Cell::new(U);
store(&v_settings_743,c.wait(c.method(c.method(this,S("read"),&[c.load("m_atk_index",super::m_atk_index::init,"ATK_VXE_R1_SETTINGS_REGISTER")?,c.load("m_drivers_atk_hid",super::m_drivers_atk_hid::init,"R1_SETTINGS_LENGTH")?])?,S("catch"),&[c.func(v_callback_745,false,Some(this),&[])])?)?);
store(&v_decoded_744,{if c.truth(v_settings_743.get()){c.call(c.load("m_atk_index",super::m_atk_index::init,"atkDecodeVxeR1PollingCode")?,U,&[c.get(v_settings_743.get(),D(1.0))?])?}else{Null}});
return Ok({let left=v_decoded_744.get();if left.nil(){D(1000.0)}else{left}});
}}
store(&v_rate_737,c.method(this,S("decodePollingRate"),&[c.get({let left=v_system_736.get();if left.nil(){c.wait(c.method(this,S("read"),&[c.get(c.load("m_drivers_atk_hid",super::m_drivers_atk_hid::init,"REGISTER")?,S("system"))?,c.load("m_drivers_atk_hid",super::m_drivers_atk_hid::init,"SYSTEM_LENGTH")?])?)?}else{left}},D(0.0))?])?);
return Ok({if c.truth({let left=c.method(this,S("usesAtk1kReceiver"),&[])?;if !c.truth(left){c.method(this,S("usesNearlinkLink"),&[])?}else{left}}){c.method(c.global("Math"),S("min"),&[v_rate_737.get(),D(1000.0)])?}else{v_rate_737.get()}});
}
Ok(U)
}
// AtkHidClient_usesAtk1kReceiver @ 2110
fn v_AtkHidClient_usesAtk1kReceiver_746(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok({let left=B(c.eq(c.get(c.get(this,S("device"))?,S("vendorId"))?,c.get(c.load("m_drivers_vendors",super::m_drivers_vendors::init,"VENDOR_ID")?,S("atk"))?));if c.truth(left){B(c.eq(c.get(c.get(this,S("device"))?,S("productId"))?,D(4122.0)))}else{left}});
}
Ok(U)
}
// AtkHidClient_usesNearlinkLink @ 2117
fn v_AtkHidClient_usesNearlinkLink_747(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

if c.truth(c.method(this,S("isR1"),&[])?){return Ok(B(false));}
return Ok({let left=B(c.eq(c.get(c.method(this,S("features"),&[])?,S("isNearlink"))?,B(true)));if !c.truth(left){{let left=B(c.eq(c.get(c.get(this,S("device"))?,S("vendorId"))?,c.get(c.load("m_drivers_vendors",super::m_drivers_vendors::init,"VENDOR_ID")?,S("atk"))?));if c.truth(left){c.method(c.load("m_drivers_atk_hid",super::m_drivers_atk_hid::init,"NEARLINK_RECEIVER_PIDS")?,S("has"),&[c.get(c.get(this,S("device"))?,S("productId"))?])?}else{left}}}else{left}});
}
Ok(U)
}
// AtkHidClient_setR1PollingRate @ 2128
fn v_AtkHidClient_setR1PollingRate_748(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_pollingRateHz_749=Cell::new(U);
store(&v_pollingRateHz_749,arg(args,0));
{
let v_data_750=Cell::new(U);
let v_confirmed_751=Cell::new(U);
store(&v_data_750,c.call(c.load("m_atk_index",super::m_atk_index::init,"atkPackVxeR1PollingSetting")?,U,&[v_pollingRateHz_749.get()])?);
if c.truth(B(!c.truth(v_data_750.get()))){return Err(c.new_(c.global("Error"),&[c.concat(&[S("This mouse does not support "),v_pollingRateHz_749.get(),S(" Hz.")])])?);}
let _=c.wait(c.method(this,S("write"),&[c.load("m_atk_index",super::m_atk_index::init,"ATK_VXE_R1_SETTINGS_REGISTER")?,v_data_750.get()])?)?;
store(&v_confirmed_751,c.wait(c.method(this,S("readPollingRate"),&[])?)?);
let _=c.wait(c.call(c.load("m_drivers_atk_hid",super::m_drivers_atk_hid::init,"delay")?,U,&[c.load("m_drivers_atk_hid",super::m_drivers_atk_hid::init,"R1_LIVE_WRITE_SETTLE_MS")?])?)?;
let _=c.method(this,S("patch"),&[c.obj(&[(S("pollingRateHz"),v_confirmed_751.get())])])?;
return Ok(v_confirmed_751.get());
}
Ok(U)
}
// callback @ 2140
fn v_callback_755(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_value_753=caps[0];
let v_name_756=Cell::new(U);
let v_v_757=arg(args,0);store(&v_name_756,c.get(v_v_757,D(1.0))?);
Ok(B(c.eq(v_name_756.get(),c.val(v_value_753))))
}
// AtkHidClient_setR1LiftOffDistance @ 2139
fn v_AtkHidClient_setR1LiftOffDistance_752(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_value_753=c.slot(U);
c.assign(v_value_753,arg(args,0));
{
let v_encoded_754=Cell::new(U);
store(&v_encoded_754,c.method(c.load("m_drivers_atk_hid",super::m_drivers_atk_hid::init,"R1_LIFT_OFF_CODES")?,S("find"),&[c.func(v_callback_755,false,Some(this),&[v_value_753])])?);
if c.truth(B(!c.truth(v_encoded_754.get()))){return Err(c.new_(c.global("Error"),&[c.concat(&[S("This mouse does not support a "),c.method(c.val(v_value_753),S("toLowerCase"),&[])?,S(" lift-off distance.")])])?);}
let _=c.wait(c.method(this,S("write"),&[c.load("m_atk_index",super::m_atk_index::init,"ATK_VXE_R1_SETTINGS_REGISTER")?,c.call(c.load("m_atk_index",super::m_atk_index::init,"atkPackVxeR1LiveSetting")?,U,&[c.load("m_atk_index",super::m_atk_index::init,"ATK_VXE_R1_LOD_SELECTOR")?,c.get(v_encoded_754.get(),D(0.0))?])?])?)?;
let _=c.wait(c.call(c.load("m_drivers_atk_hid",super::m_drivers_atk_hid::init,"delay")?,U,&[c.load("m_drivers_atk_hid",super::m_drivers_atk_hid::init,"R1_LIVE_WRITE_SETTLE_MS")?])?)?;
let _=c.method(this,S("patch"),&[c.obj(&[(S("liftOffDistance"),c.val(v_value_753))])])?;
return Ok(c.val(v_value_753));
}
Ok(U)
}
// AtkHidClient_setR1DebounceTime @ 2148
fn v_AtkHidClient_setR1DebounceTime_758(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_milliseconds_759=Cell::new(U);
store(&v_milliseconds_759,arg(args,0));
{

if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_milliseconds_759.get()])?));if !c.truth(left){B(c.cmp(v_milliseconds_759.get(),D(1.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_milliseconds_759.get(),c.load("m_drivers_atk_hid",super::m_drivers_atk_hid::init,"R1_DEBOUNCE_MAX_MS")?)>0.0)}else{left}}){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("Debounce must be a whole number of milliseconds between 1 and "),c.load("m_drivers_atk_hid",super::m_drivers_atk_hid::init,"R1_DEBOUNCE_MAX_MS")?,S(".")])])?);
}}
let _=c.wait(c.method(this,S("write"),&[c.load("m_atk_index",super::m_atk_index::init,"ATK_VXE_R1_SETTINGS_REGISTER")?,c.call(c.load("m_atk_index",super::m_atk_index::init,"atkPackVxeR1LiveSetting")?,U,&[c.load("m_atk_index",super::m_atk_index::init,"ATK_VXE_R1_DEBOUNCE_SELECTOR")?,v_milliseconds_759.get()])?])?)?;
let _=c.wait(c.call(c.load("m_drivers_atk_hid",super::m_drivers_atk_hid::init,"delay")?,U,&[c.load("m_drivers_atk_hid",super::m_drivers_atk_hid::init,"R1_LIVE_WRITE_SETTLE_MS")?])?)?;
let _=c.method(this,S("patch"),&[c.obj(&[(S("debounceMs"),v_milliseconds_759.get())])])?;
return Ok(v_milliseconds_759.get());
}
Ok(U)
}
// AtkHidClient_setR1AngleSnapping @ 2157
fn v_AtkHidClient_setR1AngleSnapping_760(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_enabled_761=Cell::new(U);
store(&v_enabled_761,arg(args,0));
{

let _=c.wait(c.method(this,S("write"),&[c.load("m_atk_index",super::m_atk_index::init,"ATK_VXE_R1_SETTINGS_REGISTER")?,c.call(c.load("m_atk_index",super::m_atk_index::init,"atkPackVxeR1LiveSetting")?,U,&[c.load("m_atk_index",super::m_atk_index::init,"ATK_VXE_R1_ANGLE_SELECTOR")?,{if c.truth(v_enabled_761.get()){D(16.0)}else{D(0.0)}}])?])?)?;
let _=c.wait(c.call(c.load("m_drivers_atk_hid",super::m_drivers_atk_hid::init,"delay")?,U,&[c.load("m_drivers_atk_hid",super::m_drivers_atk_hid::init,"R1_LIVE_WRITE_SETTLE_MS")?])?)?;
let _=c.method(this,S("patch"),&[c.obj(&[(S("angleSnapping"),v_enabled_761.get())])])?;
return Ok(v_enabled_761.get());
}
Ok(U)
}
// AtkHidClient_patch @ 2163
fn v_AtkHidClient_patch_762(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_changes_763=Cell::new(U);
store(&v_changes_763,arg(args,0));
{

if c.truth(c.get(this,S("lastStatus"))?){let _={let obj=this;let key=S("lastStatus");c.set(obj,key,{let v_obj_764=c.obj(&[]);c.copy(v_obj_764,c.get(this,S("lastStatus"))?)?;
c.copy(v_obj_764,v_changes_763.get())?;v_obj_764})?};}
}
Ok(U)
}
// AtkHidClient_hasValidChecksum @ 2167
fn v_AtkHidClient_hasValidChecksum_765(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_frame_766=Cell::new(U);
store(&v_frame_766,arg(args,0));
{

return Ok({let left=B(c.eq(c.get(v_frame_766.get(),S("length"))?,c.load("m_drivers_atk_hid",super::m_drivers_atk_hid::init,"FRAME_LENGTH")?));if c.truth(left){B(c.eq(c.get(v_frame_766.get(),D(15.0))?,c.call(c.load("m_endgame_gear_wireless",super::m_endgame_gear_wireless::init,"weReportChecksum")?,U,&[c.load("m_endgame_gear_wireless",super::m_endgame_gear_wireless::init,"WE_REPORT_ID")?,c.list(&{let mut v_v_767=Vec::new();v_v_767.extend(c.items(c.method(v_frame_766.get(),S("subarray"),&[D(0.0),D(15.0)])?)?);v_v_767})])?))}else{left}});
}
Ok(U)
}
// callback @ 2172
fn v_callback_769(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(c.method(this,S("readR1CurrentProfileUnqueued"),&[])?)
}
// AtkHidClient_readR1CurrentProfile @ 2171
fn v_AtkHidClient_readR1CurrentProfile_768(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.wait(c.method(this,S("run"),&[c.func(v_callback_769,false,Some(this),&[])])?)?);
}
Ok(U)
}
// callback @ 2175
fn v_callback_773(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_frame_774=Cell::new(U);
store(&v_frame_774,arg(args,0));
Ok({let left={let left={let left=B(c.eq(c.get(v_frame_774.get(),D(0.0))?,c.get(c.load("m_atk_index",super::m_atk_index::init,"ATK_COMPX_COMMAND")?,S("getCurrentConfig"))?));if c.truth(left){B(c.eq(c.get(v_frame_774.get(),D(1.0))?,D(0.0)))}else{left}};if c.truth(left){B(c.cmp(c.get(v_frame_774.get(),D(4.0))?,D(1.0))>=0.0)}else{left}};if c.truth(left){c.method(this,S("hasValidChecksum"),&[v_frame_774.get()])?}else{left}})
}
// AtkHidClient_readR1CurrentProfileUnqueued @ 2174
fn v_AtkHidClient_readR1CurrentProfileUnqueued_770(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_reply_771=Cell::new(U);
let v_profile_772=Cell::new(U);
store(&v_reply_771,c.wait(c.method(this,S("exchangeUnqueued"),&[c.call(c.load("m_endgame_gear_wireless",super::m_endgame_gear_wireless::init,"weBuildCmdPayload")?,U,&[c.get(c.load("m_atk_index",super::m_atk_index::init,"ATK_COMPX_COMMAND")?,S("getCurrentConfig"))?])?,c.func(v_callback_773,false,Some(this),&[])])?)?);
store(&v_profile_772,c.call(c.load("m_atk_index",super::m_atk_index::init,"atkDecodeCurrentProfile")?,U,&[c.method(v_reply_771.get(),S("subarray"),&[c.load("m_drivers_atk_hid",super::m_drivers_atk_hid::init,"DATA_OFFSET")?])?])?);
if c.truth(B(c.eq(v_profile_772.get(),Null))){return Err(c.new_(c.global("Error"),&[S("The mouse reported an invalid active configuration bank.")])?);}
return Ok(v_profile_772.get());
}
Ok(U)
}
// callback @ 2192
fn v_callback_777(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(Null)
}
// callback @ 2192
fn v_callback_778(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_frame_779=Cell::new(U);
store(&v_frame_779,arg(args,0));
Ok({let left=B(c.eq(c.get(v_frame_779.get(),D(0.0))?,c.load("m_drivers_atk_hid",super::m_drivers_atk_hid::init,"CIDMID_COMMAND")?));if c.truth(left){B(c.cmp(c.get(v_frame_779.get(),D(4.0))?,D(2.0))>=0.0)}else{left}})
}
// AtkHidClient_identify @ 2182
fn v_AtkHidClient_identify_775(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_reply_776=Cell::new(U);
if c.truth(c.get(this,S("identified"))?){return Ok(U);}
if c.truth(B(c.cmp(c.get(this,S("identifyAttempts"))?,c.load("m_drivers_atk_hid",super::m_drivers_atk_hid::init,"MAX_IDENTIFY_ATTEMPTS")?)>=0.0)){{

if c.truth(c.method(this,S("usesSharedR1Transport"),&[])?){{

return Err(c.new_(c.global("Error"),&[S("The VXE R1 did not answer CID/MID; refusing to use the fallback DPI codec.")])?);
}}
return Ok(U);
}}
let _={let obj=this;let key=S("identifyAttempts");let old=c.get(obj,key)?;let new=c.add(old,D(1.0));c.set(obj,key,new)?;new};
store(&v_reply_776,c.wait(c.method(c.method(this,S("exchange"),&[c.call(c.load("m_endgame_gear_wireless",super::m_endgame_gear_wireless::init,"weBuildCmdPayload")?,U,&[c.load("m_drivers_atk_hid",super::m_drivers_atk_hid::init,"CIDMID_COMMAND")?])?,c.func(v_callback_778,false,Some(this),&[])])?,S("catch"),&[c.func(v_callback_777,false,Some(this),&[])])?)?);
if c.truth(B(!c.truth(v_reply_776.get()))){{

if c.truth(c.method(this,S("usesSharedR1Transport"),&[])?){{

return Err(c.new_(c.global("Error"),&[S("The VXE R1 did not answer CID/MID; refusing to use the fallback DPI codec.")])?);
}}
return Ok(U);
}}
let _={let obj=this;let key=S("identified");c.set(obj,key,B(true))?};
let _={let obj=this;let key=S("cidMid");c.set(obj,key,c.concat(&[S(""),c.get(v_reply_776.get(),c.load("m_drivers_atk_hid",super::m_drivers_atk_hid::init,"DATA_OFFSET")?)?,S(","),c.get(v_reply_776.get(),c.add(c.load("m_drivers_atk_hid",super::m_drivers_atk_hid::init,"DATA_OFFSET")?,D(1.0)))?,S("")]))?};
let _={let obj=this;let key=S("product");c.set(obj,key,c.method(this,S("productForCidMid"),&[c.get(this,S("cidMid"))?])?)?};
}
Ok(U)
}
// AtkHidClient_productForCidMid @ 2212
fn v_AtkHidClient_productForCidMid_780(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_cidMid_781=Cell::new(U);
store(&v_cidMid_781,arg(args,0));
{
let v_product_782=Cell::new(U);
store(&v_product_782,c.call(c.load("m_drivers_atk_products",super::m_drivers_atk_products::init,"atkProductFor")?,U,&[c.get(c.get(this,S("device"))?,S("vendorId"))?,v_cidMid_781.get()])?);
if c.truth(B(c.eq(v_product_782.get(),Null))){return Ok(Null);}
if c.truth({let left=B(c.eq(c.get(v_product_782.get(),S("family"))?,S("r1")));if c.truth(left){B(!c.truth(c.method(this,S("usesSharedR1Transport"),&[])?))}else{left}}){return Ok(Null);}
return Ok(v_product_782.get());
}
Ok(U)
}
// AtkHidClient_resolveCatalog @ 2227
fn v_AtkHidClient_resolveCatalog_783(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

if c.truth({let left=c.get(this,S("catalogResolved"))?;if c.truth(left){B(c.eq(c.get(this,S("catalogResolvedFor"))?,c.get(this,S("cidMid"))?))}else{left}}){return Ok(U);}
let _={let obj=this;let key=S("catalogResolved");c.set(obj,key,B(true))?};
let _={let obj=this;let key=S("catalogResolvedFor");c.set(obj,key,c.get(this,S("cidMid"))?)?};
let _={let obj=this;let key=S("catalog");c.set(obj,key,{let left=c.call(c.load("m_drivers_atk_products",super::m_drivers_atk_products::init,"atkCatalogDevice")?,U,&[c.get(c.get(this,S("device"))?,S("vendorId"))?,c.get(c.get(this,S("device"))?,S("productId"))?,c.get(this,S("cidMid"))?])?;if left.nil(){Null}else{left}})?};
}
Ok(U)
}
// AtkHidClient_catalogEntry @ 2235
fn v_AtkHidClient_catalogEntry_784(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

let _=c.method(this,S("resolveCatalog"),&[])?;
return Ok(c.get(this,S("catalog"))?);
}
Ok(U)
}
// AtkHidClient_features @ 2240
fn v_AtkHidClient_features_785(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok({let left='v_opt_786: {c.get({let optional=c.method(this,S("catalogEntry"),&[])?;if optional.nil(){break 'v_opt_786 U;}optional},S("features"))?};if left.nil(){c.obj(&[])}else{left}});
}
Ok(U)
}
// AtkHidClient_sensorKey @ 2247
fn v_AtkHidClient_sensorKey_787(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

if c.truth(c.get(this,S("product"))?){return Ok(c.get(c.get(this,S("product"))?,S("sensor"))?);}
return Ok({let left=c.call(c.load("m_drivers_atk_products",super::m_drivers_atk_products::init,"atkCatalogSensorToSensor")?,U,&[{let left='v_opt_788: {c.get({let optional=c.method(this,S("catalogEntry"),&[])?;if optional.nil(){break 'v_opt_788 U;}optional},S("sensor"))?};if left.nil(){Null}else{left}}])?;if left.nil(){c.call(c.load("m_drivers_atk_products",super::m_drivers_atk_products::init,"atkCatalogSensorForCidMid")?,U,&[c.get(this,S("cidMid"))?,c.get(c.get(this,S("device"))?,S("vendorId"))?])?}else{left}});
}
Ok(U)
}
// AtkHidClient_usesSharedR1Transport @ 2252
fn v_AtkHidClient_usesSharedR1Transport_789(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok({let left={let left=B(c.eq(c.get(c.get(this,S("device"))?,S("vendorId"))?,c.get(c.load("m_drivers_vendors",super::m_drivers_vendors::init,"VENDOR_ID")?,S("atk"))?));if c.truth(left){B(c.eq(c.get(c.get(this,S("device"))?,S("productId"))?,c.load("m_drivers_atk_hid",super::m_drivers_atk_hid::init,"VXE_R1_RECEIVER_PID")?))}else{left}};if !c.truth(left){{let left=B(c.eq(c.get(c.get(this,S("device"))?,S("vendorId"))?,c.get(c.load("m_drivers_vendors",super::m_drivers_vendors::init,"VENDOR_ID")?,S("vgn"))?));if c.truth(left){c.method(c.load("m_drivers_atk_products",super::m_drivers_atk_products::init,"ATK_COMPX_PRODUCT_IDS")?,S("includes"),&[c.get(c.get(this,S("device"))?,S("productId"))?])?}else{left}}}else{left}});
}
Ok(U)
}
// AtkHidClient_usesR1LiveSettings @ 2257
fn v_AtkHidClient_usesR1LiveSettings_790(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok({let left=c.method(this,S("isR1"),&[])?;if c.truth(left){{let left=B(c.eq(c.get(c.get(this,S("device"))?,S("productId"))?,c.load("m_drivers_atk_hid",super::m_drivers_atk_hid::init,"VXE_R1_RECEIVER_PID")?));if !c.truth(left){{let left=B(c.eq(c.get(c.get(this,S("device"))?,S("vendorId"))?,c.get(c.load("m_drivers_vendors",super::m_drivers_vendors::init,"VENDOR_ID")?,S("vgn"))?));if c.truth(left){B(c.eq(c.get(c.get(this,S("device"))?,S("productId"))?,c.load("m_drivers_atk_hid",super::m_drivers_atk_hid::init,"VXE_R1_COMPX_RECEIVER_PID")?))}else{left}}}else{left}}}else{left}});
}
Ok(U)
}
// AtkHidClient_usesR1SystemRowPolling @ 2270
fn v_AtkHidClient_usesR1SystemRowPolling_791(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok({let left=B(c.eq(c.get(c.get(this,S("device"))?,S("vendorId"))?,c.get(c.load("m_drivers_vendors",super::m_drivers_vendors::init,"VENDOR_ID")?,S("vgn"))?));if c.truth(left){B(c.eq(c.get(c.get(this,S("device"))?,S("productId"))?,c.load("m_drivers_atk_hid",super::m_drivers_atk_hid::init,"VXE_R1_COMPX_RECEIVER_PID")?))}else{left}});
}
Ok(U)
}
// AtkHidClient_usesR1CompxReceiver @ 2275
fn v_AtkHidClient_usesR1CompxReceiver_792(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok({let left=B(c.eq(c.get(c.get(this,S("device"))?,S("vendorId"))?,c.get(c.load("m_drivers_vendors",super::m_drivers_vendors::init,"VENDOR_ID")?,S("vgn"))?));if c.truth(left){B(c.eq(c.get(c.get(this,S("device"))?,S("productId"))?,c.load("m_drivers_atk_hid",super::m_drivers_atk_hid::init,"VXE_R1_COMPX_RECEIVER_PID")?))}else{left}});
}
Ok(U)
}
// AtkHidClient_isR1ProMax @ 2279
fn v_AtkHidClient_isR1ProMax_793(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(B(c.eq(c.get(this,S("product"))?,c.get(c.load("m_drivers_atk_products",super::m_drivers_atk_products::init,"ATK_PRODUCTS")?,S("2,27"))?)));
}
Ok(U)
}
// AtkHidClient_isR1Pro @ 2283
fn v_AtkHidClient_isR1Pro_794(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok({let left=B(c.eq(c.get(c.get(this,S("device"))?,S("vendorId"))?,c.get(c.load("m_drivers_vendors",super::m_drivers_vendors::init,"VENDOR_ID")?,S("vgn"))?));if c.truth(left){B(c.eq(c.get(this,S("product"))?,c.get(c.load("m_drivers_atk_products",super::m_drivers_atk_products::init,"ATK_COMPX_PRODUCTS")?,S("2,8"))?))}else{left}});
}
Ok(U)
}
// AtkHidClient_usesVerifiedR1ProMaxReceiverTransport @ 2292
fn v_AtkHidClient_usesVerifiedR1ProMaxReceiverTransport_795(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok({let left={let left=B(c.eq(c.get(c.get(this,S("device"))?,S("vendorId"))?,c.get(c.load("m_drivers_vendors",super::m_drivers_vendors::init,"VENDOR_ID")?,S("vgn"))?));if c.truth(left){B(c.eq(c.get(c.get(this,S("device"))?,S("productId"))?,c.load("m_drivers_atk_hid",super::m_drivers_atk_hid::init,"VXE_R1_PRO_MAX_RECEIVER_PID")?))}else{left}};if c.truth(left){{let left=c.method(this,S("isR1ProMax"),&[])?;if !c.truth(left){c.method(this,S("isR1Pro"),&[])?}else{left}}}else{left}});
}
Ok(U)
}
// AtkHidClient_usesR1ProMaxUiTransport @ 2301
fn v_AtkHidClient_usesR1ProMaxUiTransport_796(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok({let left=c.method(this,S("usesVerifiedR1WiredTransport"),&[])?;if !c.truth(left){c.method(this,S("usesVerifiedR1ProMaxReceiverTransport"),&[])?}else{left}});
}
Ok(U)
}
// AtkHidClient_usesVerifiedR1WiredTransport @ 2305
fn v_AtkHidClient_usesVerifiedR1WiredTransport_797(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

if c.truth({let left=B(!c.eq(c.get(c.get(this,S("device"))?,S("vendorId"))?,c.get(c.load("m_drivers_vendors",super::m_drivers_vendors::init,"VENDOR_ID")?,S("vgn"))?));if !c.truth(left){c.method(this,S("isWireless"),&[])?}else{left}}){return Ok(B(false));}
return Ok({let left={let left=B(c.eq(c.get(c.get(this,S("device"))?,S("productId"))?,c.load("m_drivers_atk_hid",super::m_drivers_atk_hid::init,"VXE_R1_COMPX_MOUSE_PID")?));if c.truth(left){B(c.eq(c.get(this,S("product"))?,c.get(c.load("m_drivers_atk_products",super::m_drivers_atk_products::init,"ATK_PRODUCTS")?,S("2,32"))?))}else{left}};if !c.truth(left){{let left=B(c.eq(c.get(c.get(this,S("device"))?,S("productId"))?,c.load("m_drivers_atk_hid",super::m_drivers_atk_hid::init,"VXE_R1_PRO_MAX_MOUSE_PID")?));if c.truth(left){c.method(this,S("isR1ProMax"),&[])?}else{left}}}else{left}});
}
Ok(U)
}
// AtkHidClient_refusesR1EepromWrites @ 2311
fn v_AtkHidClient_refusesR1EepromWrites_798(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok({let left={let left=c.method(this,S("isR1"),&[])?;if c.truth(left){B(!c.truth(c.method(this,S("usesR1LiveSettings"),&[])?))}else{left}};if c.truth(left){B(!c.truth(c.method(this,S("usesVerifiedR1WiredTransport"),&[])?))}else{left}});
}
Ok(U)
}
// callback @ 2319
fn v_callback_803(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(Null)
}
// callback @ 2319
fn v_callback_804(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_frame_805=Cell::new(U);
store(&v_frame_805,arg(args,0));
Ok(B(c.eq(c.get(v_frame_805.get(),D(0.0))?,c.load("m_drivers_atk_hid",super::m_drivers_atk_hid::init,"VERSION_COMMAND")?)))
}
// callback @ 2325
fn v_callback_806(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_byte_807=Cell::new(U);
store(&v_byte_807,arg(args,0));
Ok(c.method(c.method(v_byte_807.get(),S("toString"),&[D(16.0)])?,S("padStart"),&[D(2.0),S("0")])?)
}
// AtkHidClient_readFirmware @ 2318
fn v_AtkHidClient_readFirmware_799(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_reply_800=Cell::new(U);
let v_data_801=Cell::new(U);
let v_bcd_802=Cell::new(U);
store(&v_reply_800,c.wait(c.method(c.method(this,S("exchange"),&[c.call(c.load("m_endgame_gear_wireless",super::m_endgame_gear_wireless::init,"weBuildCmdPayload")?,U,&[c.load("m_drivers_atk_hid",super::m_drivers_atk_hid::init,"VERSION_COMMAND")?])?,c.func(v_callback_804,false,Some(this),&[])])?,S("catch"),&[c.func(v_callback_803,false,Some(this),&[])])?)?);
if c.truth(B(!c.truth(v_reply_800.get()))){return Ok(c.list(&[]));}
store(&v_data_801,c.method(v_reply_800.get(),S("subarray"),&[c.load("m_drivers_atk_hid",super::m_drivers_atk_hid::init,"DATA_OFFSET")?,c.add(c.load("m_drivers_atk_hid",super::m_drivers_atk_hid::init,"DATA_OFFSET")?,c.method(c.global("Math"),S("min"),&[c.get(v_reply_800.get(),D(4.0))?,c.load("m_drivers_atk_hid",super::m_drivers_atk_hid::init,"MAX_DATA_LENGTH")?])?)])?);
if c.truth(B(c.cmp(c.get(v_data_801.get(),S("length"))?,D(2.0))<0.0)){return Ok(c.list(&[]));}
store(&v_bcd_802,c.func(v_callback_806,false,Some(this),&[]));
return Ok(c.list(&[c.concat(&[S("Mouse "),c.call(c.global("Number"),U,&[c.call(v_bcd_802.get(),U,&[c.get(v_data_801.get(),D(0.0))?])?])?,S("."),c.call(v_bcd_802.get(),U,&[c.get(v_data_801.get(),D(1.0))?])?,S("")])]));
}
Ok(U)
}
// callback @ 2329
fn v_callback_812(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(Null)
}
// callback @ 2329
fn v_callback_813(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_frame_814=Cell::new(U);
store(&v_frame_814,arg(args,0));
Ok(B(c.eq(c.get(v_frame_814.get(),D(0.0))?,c.load("m_drivers_atk_hid",super::m_drivers_atk_hid::init,"BATTERY_COMMAND")?)))
}
// AtkHidClient_readBattery @ 2328
fn v_AtkHidClient_readBattery_808(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_reply_809=Cell::new(U);
let v_length_810=Cell::new(U);
let v_millivolts_811=Cell::new(U);
store(&v_reply_809,c.wait(c.method(c.method(this,S("exchange"),&[c.call(c.load("m_endgame_gear_wireless",super::m_endgame_gear_wireless::init,"weBuildCmdPayload")?,U,&[c.load("m_drivers_atk_hid",super::m_drivers_atk_hid::init,"BATTERY_COMMAND")?])?,c.func(v_callback_813,false,Some(this),&[])])?,S("catch"),&[c.func(v_callback_812,false,Some(this),&[])])?)?);
if c.truth(B(!c.truth(v_reply_809.get()))){return Ok(Null);}
store(&v_length_810,c.method(c.global("Math"),S("min"),&[c.get(v_reply_809.get(),D(4.0))?,c.load("m_drivers_atk_hid",super::m_drivers_atk_hid::init,"MAX_DATA_LENGTH")?])?);
store(&v_millivolts_811,{if c.truth(B(c.cmp(v_length_810.get(),D(4.0))>=0.0)){D((c.int(D((c.int(c.get(v_reply_809.get(),c.add(c.load("m_drivers_atk_hid",super::m_drivers_atk_hid::init,"DATA_OFFSET")?,D(2.0)))?)<<(c.int(D(8.0))&31))as f64))|c.int(c.get(v_reply_809.get(),c.add(c.load("m_drivers_atk_hid",super::m_drivers_atk_hid::init,"DATA_OFFSET")?,D(3.0)))?))as f64)}else{D(0.0)}});
return Ok(c.obj(&[(S("percent"),{if c.truth(B(c.cmp(v_length_810.get(),D(1.0))>=0.0)){c.method(c.global("Math"),S("min"),&[c.get(v_reply_809.get(),c.load("m_drivers_atk_hid",super::m_drivers_atk_hid::init,"DATA_OFFSET")?)?,D(100.0)])?}else{Null}}),
(S("charging"),{if c.truth(B(c.cmp(v_length_810.get(),D(2.0))>=0.0)){B(!c.eq(c.get(v_reply_809.get(),c.add(c.load("m_drivers_atk_hid",super::m_drivers_atk_hid::init,"DATA_OFFSET")?,D(1.0)))?,D(0.0)))}else{Null}}),
(S("millivolts"),{if c.truth(B(c.cmp(v_millivolts_811.get(),D(0.0))>0.0)){v_millivolts_811.get()}else{Null}})]));
}
Ok(U)
}
// callback @ 2342
fn v_callback_818(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_address_816=caps[0];
let v_length_817=caps[1];


Ok(c.method(this,S("readUnqueued"),&[c.val(v_address_816),c.val(v_length_817)])?)
}
// AtkHidClient_read @ 2341
fn v_AtkHidClient_read_815(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_address_816=c.slot(U);
let v_length_817=c.slot(U);
c.assign(v_address_816,arg(args,0));
c.assign(v_length_817,arg(args,1));
{

return Ok(c.wait(c.method(this,S("run"),&[c.func(v_callback_818,false,Some(this),&[v_address_816,v_length_817])])?)?);
}
Ok(U)
}
// callback @ 2348
fn v_callback_823(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_address_820=caps[0];
let v_length_821=caps[1];
let v_frame_824=Cell::new(U);
store(&v_frame_824,arg(args,0));
Ok({let left={let left={let left={let left={let left={let left=B(c.eq(c.get(v_frame_824.get(),D(0.0))?,c.load("m_endgame_gear_wireless",super::m_endgame_gear_wireless::init,"WE_CMD_READ_EEPROM")?));if !c.truth(left){B(c.eq(c.get(v_frame_824.get(),D(0.0))?,c.load("m_endgame_gear_wireless",super::m_endgame_gear_wireless::init,"WE_CMD_WRITE_EEPROM")?))}else{left}};if c.truth(left){B(c.eq(c.get(v_frame_824.get(),D(1.0))?,D(0.0)))}else{left}};if c.truth(left){c.method(this,S("hasValidChecksum"),&[v_frame_824.get()])?}else{left}};if c.truth(left){B(c.eq(c.get(v_frame_824.get(),D(2.0))?,D((c.int(D((c.int(c.val(v_address_820))>>(c.int(D(8.0))&31))as f64))&c.int(D(255.0)))as f64)))}else{left}};if c.truth(left){B(c.eq(c.get(v_frame_824.get(),D(3.0))?,D((c.int(c.val(v_address_820))&c.int(D(255.0)))as f64)))}else{left}};if c.truth(left){B(c.cmp(c.get(v_frame_824.get(),D(4.0))?,c.val(v_length_821))>=0.0)}else{left}})
}
// AtkHidClient_readUnqueued @ 2345
fn v_AtkHidClient_readUnqueued_819(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_address_820=c.slot(U);
let v_length_821=c.slot(U);
c.assign(v_address_820,arg(args,0));
c.assign(v_length_821,arg(args,1));
{
let v_reply_822=Cell::new(U);
store(&v_reply_822,c.wait(c.method(this,S("exchangeUnqueued"),&[c.call(c.load("m_endgame_gear_wireless",super::m_endgame_gear_wireless::init,"weBuildCmdPayload")?,U,&[c.load("m_endgame_gear_wireless",super::m_endgame_gear_wireless::init,"WE_CMD_READ_EEPROM")?,c.list(&[D(0.0),D((c.int(D((c.int(c.val(v_address_820))>>(c.int(D(8.0))&31))as f64))&c.int(D(255.0)))as f64),D((c.int(c.val(v_address_820))&c.int(D(255.0)))as f64),c.val(v_length_821)])])?,c.func(v_callback_823,false,Some(this),&[v_address_820,v_length_821])])?)?);
return Ok(c.method(v_reply_822.get(),S("subarray"),&[c.load("m_drivers_atk_hid",super::m_drivers_atk_hid::init,"DATA_OFFSET")?,c.add(c.load("m_drivers_atk_hid",super::m_drivers_atk_hid::init,"DATA_OFFSET")?,c.val(v_length_821))])?);
}
Ok(U)
}
// callback @ 2360
fn v_callback_828(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_address_826=caps[0];
let v_data_827=caps[1];


Ok(c.method(this,S("writeUnqueued"),&[c.val(v_address_826),c.val(v_data_827)])?)
}
// AtkHidClient_write @ 2356
fn v_AtkHidClient_write_825(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_address_826=c.slot(U);
let v_data_827=c.slot(U);
c.assign(v_address_826,arg(args,0));
c.assign(v_data_827,arg(args,1));
{

if c.truth(c.method(this,S("refusesR1EepromWrites"),&[])?){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("Persistent R1 EEPROM writes are available only over a verified wired transport (CID/MID "),{let left=c.get(this,S("cidMid"))?;if left.nil(){S("unknown")}else{left}},S(").")])])?);
}}
let _=c.wait(c.method(this,S("run"),&[c.func(v_callback_828,false,Some(this),&[v_address_826,v_data_827])])?)?;
}
Ok(U)
}
// AtkHidClient_writeUnqueued @ 2363
fn v_AtkHidClient_writeUnqueued_829(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_address_830=Cell::new(U);
let v_data_831=Cell::new(U);
store(&v_address_830,arg(args,0));
store(&v_data_831,arg(args,1));
{
let v_payload_832=Cell::new(U);
store(&v_payload_832,c.call(c.load("m_endgame_gear_wireless",super::m_endgame_gear_wireless::init,"weBuildCmdPayload")?,U,&[c.load("m_endgame_gear_wireless",super::m_endgame_gear_wireless::init,"WE_CMD_WRITE_EEPROM")?,c.list(&{let mut v_v_833=Vec::new();v_v_833.push(D(0.0));v_v_833.push(D((c.int(D((c.int(v_address_830.get())>>(c.int(D(8.0))&31))as f64))&c.int(D(255.0)))as f64));v_v_833.push(D((c.int(v_address_830.get())&c.int(D(255.0)))as f64));v_v_833.push(c.get(v_data_831.get(),S("length"))?);v_v_833.extend(c.items(v_data_831.get())?);v_v_833})])?);
let _=c.wait(c.method(this,S("open"),&[])?)?;
let _=c.wait(c.method(c.get(this,S("device"))?,S("sendReport"),&[c.load("m_endgame_gear_wireless",super::m_endgame_gear_wireless::init,"WE_REPORT_ID")?,c.get(c.new_(c.global("Uint8Array"),&[v_payload_832.get()])?,S("buffer"))?])?)?;
let _=c.wait(c.call(c.load("m_drivers_atk_hid",super::m_drivers_atk_hid::init,"delay")?,U,&[c.load("m_drivers_atk_hid",super::m_drivers_atk_hid::init,"WRITE_SETTLE_MS")?])?)?;
}
Ok(U)
}
// callback @ 2396
fn v_callback_845(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_frame_844=caps[0];
let v_byte_846=Cell::new(U);
let v_index_847=Cell::new(U);
store(&v_byte_846,arg(args,0));
store(&v_index_847,arg(args,1));
Ok(B(c.eq(c.get(c.val(v_frame_844),c.add(c.load("m_drivers_atk_hid",super::m_drivers_atk_hid::init,"DATA_OFFSET")?,v_index_847.get()))?,v_byte_846.get())))
}
// callback @ 2390
fn v_callback_843(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_address_837=caps[0];
let v_block_839=caps[1];
let v_frame_844=c.slot(U);
c.assign(v_frame_844,arg(args,0));
Ok({let left={let left={let left={let left={let left={let left=B(c.eq(c.get(c.val(v_frame_844),D(0.0))?,c.load("m_endgame_gear_wireless",super::m_endgame_gear_wireless::init,"WE_CMD_WRITE_EEPROM")?));if c.truth(left){B(c.eq(c.get(c.val(v_frame_844),D(1.0))?,D(0.0)))}else{left}};if c.truth(left){B(c.eq(c.get(c.val(v_frame_844),D(2.0))?,D((c.int(D((c.int(c.val(v_address_837))>>(c.int(D(8.0))&31))as f64))&c.int(D(255.0)))as f64)))}else{left}};if c.truth(left){B(c.eq(c.get(c.val(v_frame_844),D(3.0))?,D((c.int(c.val(v_address_837))&c.int(D(255.0)))as f64)))}else{left}};if c.truth(left){B(c.eq(c.get(c.val(v_frame_844),D(4.0))?,c.get(c.val(v_block_839),S("length"))?))}else{left}};if c.truth(left){c.method(this,S("hasValidChecksum"),&[c.val(v_frame_844)])?}else{left}};if c.truth(left){c.method(c.val(v_block_839),S("every"),&[c.func(v_callback_845,false,Some(this),&[v_frame_844])])?}else{left}})
}
// callback @ 2380
fn v_callback_838(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_address_837=caps[0];
let v_offset_835=caps[1];
let v_value_836=caps[2];


{
let v_block_839=c.slot(U);
let v_payload_840=Cell::new(U);
c.assign(v_block_839,c.method(c.global("Array"),S("from"),&[c.wait(c.method(this,S("read"),&[c.val(v_address_837),c.load("m_drivers_atk_hid",super::m_drivers_atk_hid::init,"ADVANCED_LENGTH")?])?)?])?);
let _=c.method(c.val(v_block_839),S("splice"),&{let mut v_v_841=Vec::new();v_v_841.push(c.val(v_offset_835));v_v_841.push(D(2.0));v_v_841.extend(c.items(c.call(c.load("m_endgame_gear_wireless",super::m_endgame_gear_wireless::init,"wePackScalarPair")?,U,&[c.val(v_value_836)])?)?);v_v_841})?;
store(&v_payload_840,c.call(c.load("m_endgame_gear_wireless",super::m_endgame_gear_wireless::init,"weBuildCmdPayload")?,U,&[c.load("m_endgame_gear_wireless",super::m_endgame_gear_wireless::init,"WE_CMD_WRITE_EEPROM")?,c.list(&{let mut v_v_842=Vec::new();v_v_842.push(D(0.0));v_v_842.push(D((c.int(D((c.int(c.val(v_address_837))>>(c.int(D(8.0))&31))as f64))&c.int(D(255.0)))as f64));v_v_842.push(D((c.int(c.val(v_address_837))&c.int(D(255.0)))as f64));v_v_842.push(c.get(c.val(v_block_839),S("length"))?);v_v_842.extend(c.items(c.val(v_block_839))?);v_v_842})])?);
let _=c.wait(c.method(this,S("exchange"),&[v_payload_840.get(),c.func(v_callback_843,false,Some(this),&[v_address_837,v_block_839])])?)?;
return Ok(c.get(c.wait(c.method(this,S("read"),&[c.val(v_address_837),c.load("m_drivers_atk_hid",super::m_drivers_atk_hid::init,"ADVANCED_LENGTH")?])?)?,c.val(v_offset_835))?);
}
Ok(U)
}
// AtkHidClient_writeR1ProMaxReceiverAdvanced @ 2374
fn v_AtkHidClient_writeR1ProMaxReceiverAdvanced_834(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_offset_835=c.slot(U);
let v_value_836=c.slot(U);
c.assign(v_offset_835,arg(args,0));
c.assign(v_value_836,arg(args,1));
{
let v_address_837=c.slot(U);
let _=c.wait(c.method(this,S("identify"),&[])?)?;
if c.truth(B(!c.truth(c.method(this,S("usesVerifiedR1ProMaxReceiverTransport"),&[])?))){{

return Err(c.new_(c.global("Error"),&[S("R1 Pro Max receiver advanced writes are not available on this connection.")])?);
}}
c.assign(v_address_837,c.get(c.load("m_drivers_atk_hid",super::m_drivers_atk_hid::init,"REGISTER")?,S("advanced"))?);
return Ok(c.wait(c.method(this,S("inRowTransaction"),&[c.func(v_callback_838,true,Some(this),&[v_address_837,v_offset_835,v_value_836])])?)?);
}
Ok(U)
}
// callback @ 2424
fn v_callback_856(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_frame_855=caps[0];
let v_byte_857=Cell::new(U);
let v_index_858=Cell::new(U);
store(&v_byte_857,arg(args,0));
store(&v_index_858,arg(args,1));
Ok(B(c.eq(c.get(c.val(v_frame_855),c.add(c.load("m_drivers_atk_hid",super::m_drivers_atk_hid::init,"DATA_OFFSET")?,v_index_858.get()))?,v_byte_857.get())))
}
// callback @ 2418
fn v_callback_854(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_address_851=caps[0];
let v_data_850=caps[1];
let v_frame_855=c.slot(U);
c.assign(v_frame_855,arg(args,0));
Ok({let left={let left={let left={let left={let left={let left=B(c.eq(c.get(c.val(v_frame_855),D(0.0))?,c.load("m_endgame_gear_wireless",super::m_endgame_gear_wireless::init,"WE_CMD_WRITE_EEPROM")?));if c.truth(left){B(c.eq(c.get(c.val(v_frame_855),D(1.0))?,D(0.0)))}else{left}};if c.truth(left){B(c.eq(c.get(c.val(v_frame_855),D(2.0))?,D((c.int(D((c.int(c.val(v_address_851))>>(c.int(D(8.0))&31))as f64))&c.int(D(255.0)))as f64)))}else{left}};if c.truth(left){B(c.eq(c.get(c.val(v_frame_855),D(3.0))?,D((c.int(c.val(v_address_851))&c.int(D(255.0)))as f64)))}else{left}};if c.truth(left){B(c.eq(c.get(c.val(v_frame_855),D(4.0))?,c.get(c.val(v_data_850),S("length"))?))}else{left}};if c.truth(left){c.method(this,S("hasValidChecksum"),&[c.val(v_frame_855)])?}else{left}};if c.truth(left){c.method(c.val(v_data_850),S("every"),&[c.func(v_callback_856,false,Some(this),&[v_frame_855])])?}else{left}})
}
// AtkHidClient_writeR1ProMaxReceiverLiftOffDistance @ 2404
fn v_AtkHidClient_writeR1ProMaxReceiverLiftOffDistance_848(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_code_849=Cell::new(U);
store(&v_code_849,arg(args,0));
{
let v_data_850=c.slot(U);
let v_address_851=c.slot(U);
let v_payload_852=Cell::new(U);
let _=c.wait(c.method(this,S("identify"),&[])?)?;
if c.truth(B(!c.truth(c.method(this,S("usesVerifiedR1ProMaxReceiverTransport"),&[])?))){{

return Err(c.new_(c.global("Error"),&[S("R1 Pro Max receiver lift-off writes are not available on this connection.")])?);
}}
c.assign(v_data_850,c.call(c.load("m_endgame_gear_wireless",super::m_endgame_gear_wireless::init,"wePackScalarPair")?,U,&[v_code_849.get()])?);
c.assign(v_address_851,c.get(c.load("m_drivers_atk_hid",super::m_drivers_atk_hid::init,"REGISTER")?,S("liftOffDistance"))?);
store(&v_payload_852,c.call(c.load("m_endgame_gear_wireless",super::m_endgame_gear_wireless::init,"weBuildCmdPayload")?,U,&[c.load("m_endgame_gear_wireless",super::m_endgame_gear_wireless::init,"WE_CMD_WRITE_EEPROM")?,c.list(&{let mut v_v_853=Vec::new();v_v_853.push(D(0.0));v_v_853.push(D((c.int(D((c.int(c.val(v_address_851))>>(c.int(D(8.0))&31))as f64))&c.int(D(255.0)))as f64));v_v_853.push(D((c.int(c.val(v_address_851))&c.int(D(255.0)))as f64));v_v_853.push(c.get(c.val(v_data_850),S("length"))?);v_v_853.extend(c.items(c.val(v_data_850))?);v_v_853})])?);
let _=c.wait(c.method(this,S("exchange"),&[v_payload_852.get(),c.func(v_callback_854,false,Some(this),&[v_address_851,v_data_850])])?)?;
}
Ok(U)
}
// callback @ 2457
fn v_callback_871(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_frame_870=caps[0];
let v_byte_872=Cell::new(U);
let v_offset_873=Cell::new(U);
store(&v_byte_872,arg(args,0));
store(&v_offset_873,arg(args,1));
Ok(B(c.eq(c.get(c.val(v_frame_870),c.add(c.load("m_drivers_atk_hid",super::m_drivers_atk_hid::init,"DATA_OFFSET")?,v_offset_873.get()))?,v_byte_872.get())))
}
// callback @ 2451
fn v_callback_869(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_address_864=caps[0];
let v_group_865=caps[1];
let v_frame_870=c.slot(U);
c.assign(v_frame_870,arg(args,0));
Ok({let left={let left={let left={let left={let left={let left=B(c.eq(c.get(c.val(v_frame_870),D(0.0))?,c.load("m_endgame_gear_wireless",super::m_endgame_gear_wireless::init,"WE_CMD_WRITE_EEPROM")?));if c.truth(left){B(c.eq(c.get(c.val(v_frame_870),D(1.0))?,D(0.0)))}else{left}};if c.truth(left){B(c.eq(c.get(c.val(v_frame_870),D(2.0))?,D((c.int(D((c.int(c.val(v_address_864))>>(c.int(D(8.0))&31))as f64))&c.int(D(255.0)))as f64)))}else{left}};if c.truth(left){B(c.eq(c.get(c.val(v_frame_870),D(3.0))?,D((c.int(c.val(v_address_864))&c.int(D(255.0)))as f64)))}else{left}};if c.truth(left){B(c.eq(c.get(c.val(v_frame_870),D(4.0))?,c.get(c.val(v_group_865),S("length"))?))}else{left}};if c.truth(left){c.method(this,S("hasValidChecksum"),&[c.val(v_frame_870)])?}else{left}};if c.truth(left){c.method(c.val(v_group_865),S("every"),&[c.func(v_callback_871,false,Some(this),&[v_frame_870])])?}else{left}})
}
// AtkHidClient_writeR1ProMaxReceiverDpiStage @ 2431
fn v_AtkHidClient_writeR1ProMaxReceiverDpiStage_859(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_index_860=Cell::new(U);
let v_stage_861=Cell::new(U);
store(&v_index_860,arg(args,0));
store(&v_stage_861,arg(args,1));
{
let v_groupLength_862=Cell::new(U);
let v_groupIndex_863=Cell::new(U);
let v_address_864=c.slot(U);
let v_group_865=c.slot(U);
let v_payload_866=Cell::new(U);
let _=c.wait(c.method(this,S("identify"),&[])?)?;
if c.truth(B(!c.truth(c.method(this,S("usesVerifiedR1ProMaxReceiverTransport"),&[])?))){{

return Err(c.new_(c.global("Error"),&[S("R1 Pro Max receiver DPI writes are not available on this connection.")])?);
}}
if c.truth(B(!c.eq(c.get(v_stage_861.get(),S("length"))?,c.load("m_drivers_atk_hid",super::m_drivers_atk_hid::init,"DPI_STAGE_LENGTH")?))){{

return Err(c.new_(c.global("Error"),&[S("R1 Pro Max receiver DPI records must contain four bytes.")])?);
}}
store(&v_groupLength_862,D(c.num(c.load("m_drivers_atk_hid",super::m_drivers_atk_hid::init,"DPI_STAGE_LENGTH")?)*c.num(D(2.0))));
store(&v_groupIndex_863,c.method(c.global("Math"),S("floor"),&[D(c.num(v_index_860.get())/c.num(D(2.0)))])?);
c.assign(v_address_864,c.add(c.get(c.load("m_drivers_atk_hid",super::m_drivers_atk_hid::init,"REGISTER")?,S("dpiBase"))?,D(c.num(v_groupIndex_863.get())*c.num(v_groupLength_862.get()))));
c.assign(v_group_865,c.method(c.global("Array"),S("from"),&[c.wait(c.method(this,S("read"),&[c.val(v_address_864),v_groupLength_862.get()])?)?])?);
let _=c.method(c.val(v_group_865),S("splice"),&{let mut v_v_867=Vec::new();v_v_867.push(D(c.num(D(c.num(v_index_860.get())%c.num(D(2.0))))*c.num(c.load("m_drivers_atk_hid",super::m_drivers_atk_hid::init,"DPI_STAGE_LENGTH")?)));v_v_867.push(c.load("m_drivers_atk_hid",super::m_drivers_atk_hid::init,"DPI_STAGE_LENGTH")?);v_v_867.extend(c.items(v_stage_861.get())?);v_v_867})?;
store(&v_payload_866,c.call(c.load("m_endgame_gear_wireless",super::m_endgame_gear_wireless::init,"weBuildCmdPayload")?,U,&[c.load("m_endgame_gear_wireless",super::m_endgame_gear_wireless::init,"WE_CMD_WRITE_EEPROM")?,c.list(&{let mut v_v_868=Vec::new();v_v_868.push(D(0.0));v_v_868.push(D((c.int(D((c.int(c.val(v_address_864))>>(c.int(D(8.0))&31))as f64))&c.int(D(255.0)))as f64));v_v_868.push(D((c.int(c.val(v_address_864))&c.int(D(255.0)))as f64));v_v_868.push(c.get(c.val(v_group_865),S("length"))?);v_v_868.extend(c.items(c.val(v_group_865))?);v_v_868})])?);
let _=c.wait(c.method(this,S("exchange"),&[v_payload_866.get(),c.func(v_callback_869,false,Some(this),&[v_address_864,v_group_865])])?)?;
}
Ok(U)
}
// callback @ 2471
fn v_callback_880(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_address_879=caps[0];
let v_groupLength_877=caps[1];
let v_index_875=caps[2];
let v_stage_876=caps[3];


{
let v_group_881=Cell::new(U);
store(&v_group_881,c.method(c.global("Array"),S("from"),&[c.wait(c.method(this,S("readUnqueued"),&[c.val(v_address_879),c.val(v_groupLength_877)])?)?])?);
let _=c.method(v_group_881.get(),S("splice"),&{let mut v_v_882=Vec::new();v_v_882.push(D(c.num(D(c.num(c.val(v_index_875))%c.num(D(2.0))))*c.num(c.load("m_drivers_atk_hid",super::m_drivers_atk_hid::init,"DPI_STAGE_LENGTH")?)));v_v_882.push(c.load("m_drivers_atk_hid",super::m_drivers_atk_hid::init,"DPI_STAGE_LENGTH")?);v_v_882.extend(c.items(c.val(v_stage_876))?);v_v_882})?;
let _=c.wait(c.method(this,S("writeUnqueued"),&[c.val(v_address_879),v_group_881.get()])?)?;
}
Ok(U)
}
// AtkHidClient_writeR1GroupDpiStage @ 2464
fn v_AtkHidClient_writeR1GroupDpiStage_874(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_index_875=c.slot(U);
let v_stage_876=c.slot(U);
c.assign(v_index_875,arg(args,0));
c.assign(v_stage_876,arg(args,1));
{
let v_groupLength_877=c.slot(U);
let v_groupIndex_878=Cell::new(U);
let v_address_879=c.slot(U);
c.assign(v_groupLength_877,D(c.num(c.load("m_drivers_atk_hid",super::m_drivers_atk_hid::init,"DPI_STAGE_LENGTH")?)*c.num(D(2.0))));
store(&v_groupIndex_878,c.method(c.global("Math"),S("floor"),&[D(c.num(c.val(v_index_875))/c.num(D(2.0)))])?);
c.assign(v_address_879,c.add(c.get(c.load("m_drivers_atk_hid",super::m_drivers_atk_hid::init,"REGISTER")?,S("dpiBase"))?,D(c.num(v_groupIndex_878.get())*c.num(c.val(v_groupLength_877)))));
let _=c.wait(c.method(this,S("run"),&[c.func(v_callback_880,true,Some(this),&[v_address_879,v_groupLength_877,v_index_875,v_stage_876])])?)?;
}
Ok(U)
}
// callback @ 2501
fn v_callback_889(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_frame_888=caps[0];
let v_byte_890=Cell::new(U);
let v_index_891=Cell::new(U);
store(&v_byte_890,arg(args,0));
store(&v_index_891,arg(args,1));
Ok(B(c.eq(c.get(c.val(v_frame_888),c.add(c.load("m_drivers_atk_hid",super::m_drivers_atk_hid::init,"DATA_OFFSET")?,v_index_891.get()))?,v_byte_890.get())))
}
// callback @ 2495
fn v_callback_887(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_data_884=caps[0];
let v_frame_888=c.slot(U);
c.assign(v_frame_888,arg(args,0));
Ok({let left={let left={let left={let left={let left={let left=B(c.eq(c.get(c.val(v_frame_888),D(0.0))?,c.load("m_endgame_gear_wireless",super::m_endgame_gear_wireless::init,"WE_CMD_WRITE_EEPROM")?));if c.truth(left){B(c.eq(c.get(c.val(v_frame_888),D(1.0))?,D(0.0)))}else{left}};if c.truth(left){B(c.eq(c.get(c.val(v_frame_888),D(2.0))?,D(0.0)))}else{left}};if c.truth(left){B(c.eq(c.get(c.val(v_frame_888),D(3.0))?,D(0.0)))}else{left}};if c.truth(left){B(c.eq(c.get(c.val(v_frame_888),D(4.0))?,c.get(c.val(v_data_884),S("length"))?))}else{left}};if c.truth(left){c.method(this,S("hasValidChecksum"),&[c.val(v_frame_888)])?}else{left}};if c.truth(left){c.method(c.val(v_data_884),S("every"),&[c.func(v_callback_889,false,Some(this),&[v_frame_888])])?}else{left}})
}
// AtkHidClient_writeR1ProMaxReceiverSystemUnqueued @ 2487
fn v_AtkHidClient_writeR1ProMaxReceiverSystemUnqueued_883(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_data_884=c.slot(U);
c.assign(v_data_884,arg(args,0));
{
let v_payload_885=Cell::new(U);
if c.truth(B(!c.truth(c.method(this,S("usesVerifiedR1ProMaxReceiverTransport"),&[])?))){{

return Err(c.new_(c.global("Error"),&[S("R1 Pro Max receiver system writes are not available on this connection.")])?);
}}
if c.truth(B(!c.eq(c.get(c.val(v_data_884),S("length"))?,c.load("m_drivers_atk_hid",super::m_drivers_atk_hid::init,"R1_SYSTEM_ROW_LENGTH")?))){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("R1 Pro Max receiver system writes must preserve the complete "),c.load("m_drivers_atk_hid",super::m_drivers_atk_hid::init,"R1_SYSTEM_ROW_LENGTH")?,S("-byte row.")])])?);
}}
store(&v_payload_885,c.call(c.load("m_endgame_gear_wireless",super::m_endgame_gear_wireless::init,"weBuildCmdPayload")?,U,&[c.load("m_endgame_gear_wireless",super::m_endgame_gear_wireless::init,"WE_CMD_WRITE_EEPROM")?,c.list(&{let mut v_v_886=Vec::new();v_v_886.push(D(0.0));v_v_886.push(D(0.0));v_v_886.push(D(0.0));v_v_886.push(c.get(c.val(v_data_884),S("length"))?);v_v_886.extend(c.items(c.val(v_data_884))?);v_v_886})])?);
let _=c.wait(c.method(this,S("exchangeUnqueued"),&[v_payload_885.get(),c.func(v_callback_887,false,Some(this),&[v_data_884])])?)?;
}
Ok(U)
}
// callback @ 2505
fn v_callback_894(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_frame_893=caps[0];


{

let _=c.wait(c.method(this,S("open"),&[])?)?;
let _=c.wait(c.method(c.get(this,S("device"))?,S("sendReport"),&[c.load("m_endgame_gear_wireless",super::m_endgame_gear_wireless::init,"WE_REPORT_ID")?,c.get(c.new_(c.global("Uint8Array"),&[c.val(v_frame_893)])?,S("buffer"))?])?)?;
}
Ok(U)
}
// AtkHidClient_send @ 2504
fn v_AtkHidClient_send_892(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_frame_893=c.slot(U);
c.assign(v_frame_893,arg(args,0));
{

let _=c.wait(c.method(this,S("run"),&[c.func(v_callback_894,true,Some(this),&[v_frame_893])])?)?;
}
Ok(U)
}
// callback @ 2512
fn v_callback_898(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_frame_896=caps[0];
let v_matches_897=caps[1];


Ok(c.method(this,S("exchangeUnqueued"),&[c.val(v_frame_896),c.val(v_matches_897)])?)
}
// AtkHidClient_exchange @ 2511
fn v_AtkHidClient_exchange_895(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_frame_896=c.slot(U);
let v_matches_897=c.slot(U);
c.assign(v_frame_896,arg(args,0));
c.assign(v_matches_897,arg(args,1));
{

return Ok(c.wait(c.method(this,S("run"),&[c.func(v_callback_898,false,Some(this),&[v_frame_896,v_matches_897])])?)?);
}
Ok(U)
}
// callback @ 2522
fn v_callback_908(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_timer_906=caps[0];
let v_listener_907=caps[1];


{

let _=c.call(c.global("clearTimeout"),U,&[c.val(v_timer_906)])?;
let _=c.method(c.get(this,S("device"))?,S("removeEventListener"),&[S("inputreport"),c.val(v_listener_907)])?;
}
Ok(U)
}
// callback @ 2526
fn v_callback_909(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_finish_905=caps[0];
let v_reject_904=caps[1];


{

let _=c.call(c.val(v_finish_905),U,&[])?;
let _=c.call(c.val(v_reject_904),U,&[c.new_(c.global("Error"),&[S("The mouse did not answer — it may be asleep or out of range.")])?])?;
}
Ok(U)
}
// callback @ 2530
fn v_callback_910(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_matches_901=caps[0];
let v_finish_905=caps[1];
let v_resolve_903=caps[2];
let v_event_911=Cell::new(U);
store(&v_event_911,arg(args,0));
{
let v_reply_912=Cell::new(U);
if c.truth(B(!c.eq(c.get(v_event_911.get(),S("reportId"))?,c.load("m_endgame_gear_wireless",super::m_endgame_gear_wireless::init,"WE_REPORT_ID")?))){return Ok(U);}
store(&v_reply_912,c.call(c.load("m_drivers_atk_hid",super::m_drivers_atk_hid::init,"copyDataView")?,U,&[c.get(v_event_911.get(),S("data"))?])?);
if c.truth({let left=B(c.cmp(c.get(v_reply_912.get(),S("length"))?,c.load("m_drivers_atk_hid",super::m_drivers_atk_hid::init,"FRAME_LENGTH")?)<0.0);if !c.truth(left){B(!c.truth(c.call(c.val(v_matches_901),U,&[v_reply_912.get()])?))}else{left}}){return Ok(U);}
let _=c.call(c.val(v_finish_905),U,&[])?;
let _=c.call(c.val(v_resolve_903),U,&[v_reply_912.get()])?;
}
Ok(U)
}
// callback @ 2540
fn v_callback_913(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_finish_905=caps[0];
let v_reject_904=caps[1];
let v_error_914=Cell::new(U);
store(&v_error_914,arg(args,0));
{

let _=c.call(c.val(v_finish_905),U,&[])?;
let _=c.call(c.val(v_reject_904),U,&[v_error_914.get()])?;
}
Ok(U)
}
// callback @ 2521
fn v_callback_902(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_matches_901=caps[0];
let v_frame_900=caps[1];
let v_resolve_903=c.slot(U);
let v_reject_904=c.slot(U);
c.assign(v_resolve_903,arg(args,0));
c.assign(v_reject_904,arg(args,1));
{
let v_finish_905=c.slot(U);
let v_timer_906=c.slot(U);
let v_listener_907=c.slot(U);
c.assign(v_finish_905,c.func(v_callback_908,false,Some(this),&[v_timer_906,v_listener_907]));
c.assign(v_timer_906,c.call(c.global("setTimeout"),U,&[c.func(v_callback_909,false,Some(this),&[v_finish_905,v_reject_904]),c.load("m_drivers_atk_hid",super::m_drivers_atk_hid::init,"REPLY_TIMEOUT_MS")?])?);
c.assign(v_listener_907,c.func(v_callback_910,false,Some(this),&[v_matches_901,v_finish_905,v_resolve_903]));
let _=c.method(c.get(this,S("device"))?,S("addEventListener"),&[S("inputreport"),c.val(v_listener_907)])?;
let _=c.method(c.method(c.get(this,S("device"))?,S("sendReport"),&[c.load("m_endgame_gear_wireless",super::m_endgame_gear_wireless::init,"WE_REPORT_ID")?,c.get(c.new_(c.global("Uint8Array"),&[c.val(v_frame_900)])?,S("buffer"))?])?,S("catch"),&[c.func(v_callback_913,false,Some(this),&[v_finish_905,v_reject_904])])?;
}
Ok(U)
}
// AtkHidClient_exchangeUnqueued @ 2519
fn v_AtkHidClient_exchangeUnqueued_899(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_frame_900=c.slot(U);
let v_matches_901=c.slot(U);
c.assign(v_frame_900,arg(args,0));
c.assign(v_matches_901,arg(args,1));
{

let _=c.wait(c.method(this,S("open"),&[])?)?;
return Ok(c.wait(c.new_(c.global("Promise"),&[c.func(v_callback_902,false,Some(this),&[v_matches_901,v_frame_900])])?)?);
}
Ok(U)
}
// callback @ 2548
fn v_callback_918(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(U)
}
// AtkHidClient_run @ 2546
fn v_AtkHidClient_run_915(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_task_916=Cell::new(U);
store(&v_task_916,arg(args,0));
{
let v_started_917=Cell::new(U);
store(&v_started_917,c.method(c.get(this,S("queue"))?,S("then"),&[v_task_916.get(),v_task_916.get()])?);
let _={let obj=this;let key=S("queue");c.set(obj,key,c.method(v_started_917.get(),S("catch"),&[c.func(v_callback_918,false,Some(this),&[])])?)?};
return Ok(c.wait(v_started_917.get())?);
}
Ok(U)
}
// callback @ 2559
fn v_callback_922(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(U)
}
// AtkHidClient_inRowTransaction @ 2557
fn v_AtkHidClient_inRowTransaction_919(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_task_920=Cell::new(U);
store(&v_task_920,arg(args,0));
{
let v_started_921=Cell::new(U);
store(&v_started_921,c.method(c.get(this,S("rowQueue"))?,S("then"),&[v_task_920.get(),v_task_920.get()])?);
let _={let obj=this;let key=S("rowQueue");c.set(obj,key,c.method(v_started_921.get(),S("catch"),&[c.func(v_callback_922,false,Some(this),&[])])?)?};
return Ok(c.wait(v_started_921.get())?);
}
Ok(U)
}
// AtkHidClient_fields @ 0
fn v_AtkHidClient_fields_923(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

let _={let obj=this;let key=S("canDisableSleep");c.set(obj,key,B(false))?};
let _={let obj=this;let key=S("device");c.set(obj,key,U)?};
let _={let obj=this;let key=S("queue");c.set(obj,key,c.method(c.global("Promise"),S("resolve"),&[])?)?};
let _={let obj=this;let key=S("rowQueue");c.set(obj,key,c.method(c.global("Promise"),S("resolve"),&[])?)?};
let _={let obj=this;let key=S("lastStatus");c.set(obj,key,Null)?};
let _={let obj=this;let key=S("product");c.set(obj,key,Null)?};
let _={let obj=this;let key=S("identified");c.set(obj,key,B(false))?};
let _={let obj=this;let key=S("identifyAttempts");c.set(obj,key,D(0.0))?};
let _={let obj=this;let key=S("cidMid");c.set(obj,key,Null)?};
let _={let obj=this;let key=S("catalog");c.set(obj,key,Null)?};
let _={let obj=this;let key=S("catalogResolved");c.set(obj,key,B(false))?};
let _={let obj=this;let key=S("catalogResolvedFor");c.set(obj,key,Null)?};
let _={let obj=this;let key=S("dongleLightCache");c.set(obj,key,Null)?};
}
Ok(U)
}
