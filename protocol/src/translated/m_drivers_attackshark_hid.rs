// Native Rust port of @openmouse/protocol 0.92.0. AGPL-3.0-or-later. See tools/translate.mjs.
// drivers/attackshark/hid.js
use crate::*;
pub(super) fn init(c:&Ctx)->R{
let this=U;
c.define("m_drivers_attackshark_hid","hasFeatureReports",c.func(v_hasFeatureReports_1,false,None,&[]));
c.define("m_drivers_attackshark_hid","hasVendorControl",c.func(v_hasVendorControl_3,false,None,&[]));
c.define("m_drivers_attackshark_hid","featureReportBytes",c.func(v_featureReportBytes_5,false,None,&[]));
c.define("m_drivers_attackshark_hid","x11ConfigReportBytes",c.func(v_x11ConfigReportBytes_18,false,None,&[]));
c.define("m_drivers_attackshark_hid","declaresAnyReport",c.func(v_declaresAnyReport_23,false,None,&[]));
c.define("m_drivers_attackshark_hid","x11RebuiltConfigCollection",c.func(v_x11RebuiltConfigCollection_25,false,None,&[]));
c.define("m_drivers_attackshark_hid","declaresInputReport",c.func(v_declaresInputReport_29,false,None,&[]));
c.define("m_drivers_attackshark_hid","x11ActionLabel",c.func(v_x11ActionLabel_36,false,None,&[]));
c.define("m_drivers_attackshark_hid","x11DpiStateFor",c.func(v_x11DpiStateFor_46,false,None,&[]));
c.define("m_drivers_attackshark_hid","x11EnabledStages",c.func(v_x11EnabledStages_50,false,None,&[]));
c.define("m_drivers_attackshark_hid","resetAttackSharkX11DpiState",c.func(v_resetAttackSharkX11DpiState_56,false,None,&[]));
c.define("m_drivers_attackshark_hid","freshBattery",c.func(v_freshBattery_57,false,None,&[]));
c.define("m_drivers_attackshark_hid","x11RuntimeFor",c.func(v_x11RuntimeFor_60,false,None,&[]));
c.define("m_drivers_attackshark_hid","x11ReceiverQueue",c.func(v_x11ReceiverQueue_63,false,None,&[]));
c.define("m_drivers_attackshark_hid","resetAttackSharkX11RuntimeState",c.func(v_resetAttackSharkX11RuntimeState_66,false,None,&[]));
c.define("m_drivers_attackshark_hid","createPaw3395WirelessState",c.func(v_createPaw3395WirelessState_67,false,None,&[]));
c.define("m_drivers_attackshark_hid","paw3395EnabledStages",c.func(v_paw3395EnabledStages_70,false,None,&[]));
c.define("m_drivers_attackshark_hid","x3StateFor",c.func(v_x3StateFor_78,false,None,&[]));
c.define("m_drivers_attackshark_hid","resetAttackSharkX3State",c.func(v_resetAttackSharkX3State_81,false,None,&[]));
c.define("m_drivers_attackshark_hid","attackSharkNativeOnlyMessage",c.func(v_attackSharkNativeOnlyMessage_82,false,None,&[]));
c.define("m_drivers_attackshark_hid","detectFamily",c.func(v_detectFamily_88,false,None,&[]));
c.define("m_drivers_attackshark_hid","checksum25a7",c.func(v_checksum25a7_92,false,None,&[]));
c.define("m_drivers_attackshark_hid","encodeReport25a7",c.func(v_encodeReport25a7_98,false,None,&[]));
c.define("m_drivers_attackshark_hid","pollingHzToCode25a7",c.func(v_pollingHzToCode25a7_101,false,None,&[]));
c.define("m_drivers_attackshark_hid","VID_1D57",D(7511.0));
c.define("m_drivers_attackshark_hid","VID_25A7",c.get(c.load("m_drivers_vendors",super::m_drivers_vendors::init,"VENDOR_ID")?,S("attackShark"))?);
c.define("m_drivers_attackshark_hid","VID_373E",D(14142.0));
c.define("m_drivers_attackshark_hid","CMD_DELAY_MS",D(300.0));
c.define("m_drivers_attackshark_hid","POLLING_REPORT_ID",D(6.0));
c.define("m_drivers_attackshark_hid","POLLING_RATES_1D57",c.list(&[c.list(&[D(8.0),D(125.0)]),c.list(&[D(4.0),D(250.0)]),c.list(&[D(2.0),D(500.0)]),c.list(&[D(1.0),D(1000.0)])]));
c.define("m_drivers_attackshark_hid","DPI_READ_REPORT_ID",D(160.0));
c.define("m_drivers_attackshark_hid","BATTERY_REPORT_ID",D(3.0));
c.define("m_drivers_attackshark_hid","RECEIVER_MESSAGE_BYTES",D(5.0));
c.define("m_drivers_attackshark_hid","X11_BATTERY_USAGE_PAGE",D(10.0));
c.define("m_drivers_attackshark_hid","X11_CONFIG_USAGE_PAGE",D(11.0));
c.define("m_drivers_attackshark_hid","attackShark",c.func(v_callback_103,false,Some(this),&[]));
c.define("m_drivers_attackshark_hid","X11_MODEL_ID",D(85.0));
c.define("m_drivers_attackshark_hid","X11_RECEIVER_MODELS",c.new_(c.global("Map"),&[c.list(&[c.list(&[c.load("m_drivers_attackshark_hid",super::m_drivers_attackshark_hid::init,"X11_MODEL_ID")?,c.call(c.load("m_drivers_attackshark_hid",super::m_drivers_attackshark_hid::init,"attackShark")?,U,&[S("X11"),S("percent")])?]),c.list(&[D(16.0),c.call(c.load("m_drivers_attackshark_hid",super::m_drivers_attackshark_hid::init,"attackShark")?,U,&[S("R1"),S("tenths")])?]),c.list(&[D(133.0),c.call(c.load("m_drivers_attackshark_hid",super::m_drivers_attackshark_hid::init,"attackShark")?,U,&[S("X6"),S("tenths")])?]),c.list(&[D(77.0),c.call(c.load("m_drivers_attackshark_hid",super::m_drivers_attackshark_hid::init,"attackShark")?,U,&[S("X3")])?]),c.list(&[D(78.0),c.call(c.load("m_drivers_attackshark_hid",super::m_drivers_attackshark_hid::init,"attackShark")?,U,&[S("X3 Max")])?]),c.list(&[D(1.0),c.call(c.load("m_drivers_attackshark_hid",super::m_drivers_attackshark_hid::init,"attackShark")?,U,&[S("X3 Pro")])?]),c.list(&[D(7.0),c.call(c.load("m_drivers_attackshark_hid",super::m_drivers_attackshark_hid::init,"attackShark")?,U,&[S("X11 SE"),S("percent")])?]),c.list(&[D(190.0),c.call(c.load("m_drivers_attackshark_hid",super::m_drivers_attackshark_hid::init,"attackShark")?,U,&[S("X11 Pro")])?]),c.list(&[D(177.0),c.call(c.load("m_drivers_attackshark_hid",super::m_drivers_attackshark_hid::init,"attackShark")?,U,&[S("X1")])?]),c.list(&[D(2.0),c.call(c.load("m_drivers_attackshark_hid",super::m_drivers_attackshark_hid::init,"attackShark")?,U,&[S("X8 SE")])?]),c.list(&[D(6.0),c.call(c.load("m_drivers_attackshark_hid",super::m_drivers_attackshark_hid::init,"attackShark")?,U,&[S("X8 Plus")])?]),c.list(&[D(8.0),c.call(c.load("m_drivers_attackshark_hid",super::m_drivers_attackshark_hid::init,"attackShark")?,U,&[S("X8 Pro")])?]),c.list(&[D(4.0),c.call(c.load("m_drivers_attackshark_hid",super::m_drivers_attackshark_hid::init,"attackShark")?,U,&[S("G3")])?]),c.list(&[D(14.0),c.call(c.load("m_drivers_attackshark_hid",super::m_drivers_attackshark_hid::init,"attackShark")?,U,&[S("G3 Pro")])?]),c.list(&[D(36.0),c.call(c.load("m_drivers_attackshark_hid",super::m_drivers_attackshark_hid::init,"attackShark")?,U,&[S("V6")])?]),c.list(&[D(229.0),c.call(c.load("m_drivers_attackshark_hid",super::m_drivers_attackshark_hid::init,"attackShark")?,U,&[S("V3 Pro")])?]),c.list(&[D(234.0),c.call(c.load("m_drivers_attackshark_hid",super::m_drivers_attackshark_hid::init,"attackShark")?,U,&[S("V3")])?]),c.list(&[c.load("m_delux_index",super::m_delux_index::init,"DELUX_M600_PRO_MODEL_ID")?,c.obj(&[(S("brand"),S("Delux")),
(S("name"),S("Delux M600 Pro (Wireless)")),
(S("battery"),S("percent"))])]),c.list(&[c.load("m_vortexseries_index",super::m_vortexseries_index::init,"VORTEXSERIES_IGNIX_F3_PRO_MODEL_ID")?,c.obj(&[(S("brand"),S("VortexSeries")),
(S("name"),S("VortexSeries IGNIX F3 Pro (Wireless)")),
(S("battery"),S("percent"))])])])])?);
c.define("m_drivers_attackshark_hid","REPORT_ID_25A7",D(0.0));
c.define("m_drivers_attackshark_hid","REPORT_LEN_25A7",D(64.0));
c.define("m_drivers_attackshark_hid","CMD_LEN_25A7",D(9.0));
c.define("m_drivers_attackshark_hid","CMD_DELAY_25A7_MS",D(100.0));
c.define("m_drivers_attackshark_hid","FEA_CMD_GET_REV",D(128.0));
c.define("m_drivers_attackshark_hid","FEA_CMD_GET_DPI",D(212.0));
c.define("m_drivers_attackshark_hid","FEA_CMD_SET_REPORT_RATE",D(4.0));
c.define("m_drivers_attackshark_hid","POLLING_CODES_25A7",c.new_(c.global("Map"),&[c.list(&[c.list(&[D(125.0),D(8.0)]),c.list(&[D(250.0),D(4.0)]),c.list(&[D(500.0),D(2.0)]),c.list(&[D(1000.0),D(1.0)]),c.list(&[D(2000.0),D(132.0)]),c.list(&[D(4000.0),D(130.0)]),c.list(&[D(8000.0),D(129.0)])])])?);
c.define("m_drivers_attackshark_hid","X11_FAMILY_NAMES",c.new_(c.global("Map"),&[c.list(&[c.list(&[D(64085.0),S("Attack Shark mouse (wired)")]),c.list(&[D(64096.0),S("Attack Shark mouse (2.4 GHz receiver)")]),c.list(&[D(64097.0),S("Attack Shark mouse (wired)")])])])?);
c.define("m_drivers_attackshark_hid","X11_FAMILY_PIDS",c.new_(c.global("Set"),&[c.method(c.load("m_drivers_attackshark_hid",super::m_drivers_attackshark_hid::init,"X11_FAMILY_NAMES")?,S("keys"),&[])?])?);
c.define("m_drivers_attackshark_hid","X11_WIRELESS_PID",D(64096.0));
c.define("m_drivers_attackshark_hid","X11_DPI_PIDS",c.new_(c.global("Set"),&[c.list(&[D(64085.0),D(64096.0)])])?);
c.define("m_drivers_attackshark_hid","X11_REBUILT_CONFIG_MODELS",c.new_(c.global("Set"),&[c.list(&[c.load("m_delux_index",super::m_delux_index::init,"DELUX_M600_PRO_MODEL_ID")?,c.load("m_drivers_attackshark_hid",super::m_drivers_attackshark_hid::init,"X11_MODEL_ID")?])])?);
c.define("m_drivers_attackshark_hid","X11_DEFAULT_BUTTONS",c.obj(&[(S("Left"),S("Left Click")),
(S("Right"),S("Right Click")),
(S("Middle"),S("Middle Click")),
(S("Forward"),S("Forward")),
(S("Back"),S("Backward"))]));
c.define("m_drivers_attackshark_hid","X11_BUTTON_ACTIONS",c.literal("{\"Off\":[1,0,0],\"Left Click\":[2,0,0],\"Right Click\":[3,0,0],\"Middle Click\":[4,0,0],\"Backward\":[5,0,0],\"Forward\":[6,0,0],\"Double Click\":[7,0,0],\"Scroll Up\":[9,0,0],\"Scroll Down\":[10,0,0],\"Tilt Left\":[11,0,0],\"Tilt Right\":[12,0,0],\"DPI Cycle\":[13,0,0],\"DPI Up\":[14,0,0],\"DPI Down\":[15,0,0],\"Easy Aim\":[16,0,3],\"Media Player\":[21,0,0],\"Previous Track\":[22,0,0],\"Next Track\":[23,0,0],\"Play/Pause\":[24,0,0],\"Stop\":[25,0,0],\"Mute\":[26,0,0],\"Volume Up\":[27,0,0],\"Volume Down\":[28,0,0],\"Calculator\":[29,0,0],\"Email\":[30,0,0],\"Browser Forward\":[32,0,0],\"Browser Back\":[33,0,0],\"Browser Stop\":[34,0,0],\"My Computer\":[35,0,0],\"Browser Refresh\":[36,0,0],\"Browser Home\":[37,0,0],\"Browser Search\":[38,0,0]}")?);
c.define("m_drivers_attackshark_hid","X11_FACTORY_BUTTON_ACTIONS",c.method(c.list(&[D(2.0),D(3.0),D(4.0),D(1.0),D(1.0),D(13.0),D(6.0),D(5.0),D(1.0),D(1.0),D(1.0),D(1.0),D(1.0),D(1.0),D(1.0),D(1.0),D(9.0),D(10.0)]),S("map"),&[c.func(v_callback_106,false,Some(this),&[])])?);
c.define("m_drivers_attackshark_hid","x11DpiStates",c.new_(c.global("Map"),&[])?);
c.define("m_drivers_attackshark_hid","X11_DEFAULT_POLLING_HZ",D(1000.0));
c.define("m_drivers_attackshark_hid","X11_RECEIVER_QUERY_ATTEMPTS",D(3.0));
c.define("m_drivers_attackshark_hid","X11_RECEIVER_QUERY_WAIT_MS",D(520.0));
c.define("m_drivers_attackshark_hid","X11_WIRED_QUERY_WAIT_MS",D(100.0));
c.define("m_drivers_attackshark_hid","X11_BATTERY_TTL_MS",D(30000.0));
c.define("m_drivers_attackshark_hid","X11_BATTERY_WAIT_MS",D(2500.0));
c.define("m_drivers_attackshark_hid","CACHED_BATTERY_MAX_AGE_MS",D(c.num(D(10.0))*c.num(D(60000.0))));
c.define("m_drivers_attackshark_hid","x11RuntimeStates",c.new_(c.global("Map"),&[])?);
c.define("m_drivers_attackshark_hid","X11_RECEIVER_WRITE_GAP_MS",D(1000.0));
c.define("m_drivers_attackshark_hid","X11_SETTINGS_SCAN_GAP_MS",D(2000.0));
c.define("m_drivers_attackshark_hid","x11Receivers",c.new_(c.global("Map"),&[])?);
c.define("m_drivers_attackshark_hid","PAW3395_WIRELESS_QUERY_WAIT_MS",D(320.0));
c.define("m_drivers_attackshark_hid","PAW3395_WIRELESS_QUERY_ATTEMPTS",D(3.0));
c.define("m_drivers_attackshark_hid","X3_MODEL_ID",D(77.0));
c.define("m_drivers_attackshark_hid","X3_PIDS",c.new_(c.global("Set"),&[c.list(&[D(64096.0),D(64097.0)])])?);
c.define("m_drivers_attackshark_hid","X3_POLLING_RATES",c.list(&[D(125.0),D(250.0),D(500.0),D(1000.0)]));
c.define("m_drivers_attackshark_hid","X3_SLEEP_STEP_S",D(30.0));
c.define("m_drivers_attackshark_hid","X3_LOD",c.list(&[S("Low"),S("High")]));
c.define("m_drivers_attackshark_hid","x3States",c.new_(c.global("Map"),&[])?);
c.define("m_drivers_attackshark_hid","rgbToHex",c.func(v_callback_108,false,Some(this),&[]));
c.define("m_drivers_attackshark_hid","AttackSharkHidClient",{let class=c.class("AttackSharkHidClient",U,c.func(v_AttackSharkHidClient_fields_820,false,None,&[]),c.func(v_AttackSharkHidClient_constructor_112,false,None,&[]),&[(false,true,"nativeConfig",c.func(v_AttackSharkHidClient_nativeConfig_116,false,None,&[])),
(false,true,"x11ConfigReachable",c.func(v_AttackSharkHidClient_x11ConfigReachable_117,false,None,&[])),
(false,true,"paw3395Active",c.func(v_AttackSharkHidClient_paw3395Active_118,false,None,&[])),
(false,true,"x11RebuiltConfig",c.func(v_AttackSharkHidClient_x11RebuiltConfig_119,false,None,&[])),
(false,true,"x11ReadBack",c.func(v_AttackSharkHidClient_x11ReadBack_120,false,None,&[])),
(false,true,"x11DpiSupported",c.func(v_AttackSharkHidClient_x11DpiSupported_121,false,None,&[])),
(false,true,"x3Active",c.func(v_AttackSharkHidClient_x3Active_122,false,None,&[])),
(true,false,"isSupported",c.func(v_AttackSharkHidClient_isSupported_123,false,None,&[])),
(false,false,"open",c.func(v_AttackSharkHidClient_open_125,true,None,&[])),
(false,false,"close",c.func(v_AttackSharkHidClient_close_126,true,None,&[])),
(false,false,"startNotifications",c.func(v_AttackSharkHidClient_startNotifications_127,true,None,&[])),
(false,true,"receiverModelId",c.func(v_AttackSharkHidClient_receiverModelId_128,false,None,&[])),
(false,true,"receiverModel",c.func(v_AttackSharkHidClient_receiverModel_129,false,None,&[])),
(false,false,"displayName",c.func(v_AttackSharkHidClient_displayName_131,false,None,&[])),
(false,false,"deviceBrand",c.func(v_AttackSharkHidClient_deviceBrand_136,false,None,&[])),
(false,false,"isWireless",c.func(v_AttackSharkHidClient_isWireless_138,false,None,&[])),
(false,false,"getSupportedPollingRates",c.func(v_AttackSharkHidClient_getSupportedPollingRates_139,false,None,&[])),
(false,false,"getDpiOptions",c.func(v_AttackSharkHidClient_getDpiOptions_149,false,None,&[])),
(false,false,"readX11Configuration",c.func(v_AttackSharkHidClient_readX11Configuration_155,true,None,&[])),
(false,false,"serializeX11Settings",c.func(v_AttackSharkHidClient_serializeX11Settings_156,false,None,&[])),
(false,false,"restoreX11Settings",c.func(v_AttackSharkHidClient_restoreX11Settings_159,false,None,&[])),
(false,false,"readStatus",c.func(v_AttackSharkHidClient_readStatus_172,true,None,&[])),
(false,false,"setPollingRate",c.func(v_AttackSharkHidClient_setPollingRate_217,true,None,&[])),
(false,false,"requireX11Dpi",c.func(v_AttackSharkHidClient_requireX11Dpi_242,false,None,&[])),
(false,false,"writeX11Dpi",c.func(v_AttackSharkHidClient_writeX11Dpi_243,true,None,&[])),
(false,false,"x11UsesShortDpiReport",c.func(v_AttackSharkHidClient_x11UsesShortDpiReport_247,false,None,&[])),
(false,false,"readX11DpiState",c.func(v_AttackSharkHidClient_readX11DpiState_249,true,None,&[])),
(false,false,"readX11Runtime",c.func(v_AttackSharkHidClient_readX11Runtime_256,true,None,&[])),
(false,false,"readX11Power",c.func(v_AttackSharkHidClient_readX11Power_262,true,None,&[])),
(false,false,"x11Lighting",c.func(v_AttackSharkHidClient_x11Lighting_267,false,None,&[])),
(false,false,"setLighting",c.func(v_AttackSharkHidClient_setLighting_272,true,None,&[])),
(false,false,"editX11Power",c.func(v_AttackSharkHidClient_editX11Power_280,true,None,&[])),
(false,false,"readX11Buttons",c.func(v_AttackSharkHidClient_readX11Buttons_286,true,None,&[])),
(false,false,"editX11Buttons",c.func(v_AttackSharkHidClient_editX11Buttons_293,true,None,&[])),
(false,false,"writeX11Buttons",c.func(v_AttackSharkHidClient_writeX11Buttons_304,true,None,&[])),
(false,false,"assignX11Macro",c.func(v_AttackSharkHidClient_assignX11Macro_309,true,None,&[])),
(false,false,"sendX11Confirmed",c.func(v_AttackSharkHidClient_sendX11Confirmed_325,true,None,&[])),
(false,false,"queryX11Report",c.func(v_AttackSharkHidClient_queryX11Report_342,true,None,&[])),
(false,false,"waitForFreshBattery",c.func(v_AttackSharkHidClient_waitForFreshBattery_356,true,None,&[])),
(false,false,"waitForX11Battery",c.func(v_AttackSharkHidClient_waitForX11Battery_361,true,None,&[])),
(false,false,"x11DpiForEdit",c.func(v_AttackSharkHidClient_x11DpiForEdit_366,true,None,&[])),
(false,false,"x11HardwareStage",c.func(v_AttackSharkHidClient_x11HardwareStage_367,false,None,&[])),
(false,false,"editX11",c.func(v_AttackSharkHidClient_editX11_371,false,None,&[])),
(false,false,"setDpi",c.func(v_AttackSharkHidClient_setDpi_379,true,None,&[])),
(false,false,"setDpiStageValue",c.func(v_AttackSharkHidClient_setDpiStageValue_389,true,None,&[])),
(false,false,"setActiveDpiStage",c.func(v_AttackSharkHidClient_setActiveDpiStage_405,true,None,&[])),
(false,false,"setAngleSnapping",c.func(v_AttackSharkHidClient_setAngleSnapping_416,true,None,&[])),
(false,false,"setRippleControl",c.func(v_AttackSharkHidClient_setRippleControl_425,true,None,&[])),
(false,false,"requireX3",c.func(v_AttackSharkHidClient_requireX3_434,false,None,&[])),
(false,false,"requireX3Stage",c.func(v_AttackSharkHidClient_requireX3Stage_435,false,None,&[])),
(false,false,"applyX3",c.func(v_AttackSharkHidClient_applyX3_438,true,None,&[])),
(false,false,"x3Fields",c.func(v_AttackSharkHidClient_x3Fields_449,false,None,&[])),
(false,false,"x3Buttons",c.func(v_AttackSharkHidClient_x3Buttons_454,false,None,&[])),
(false,false,"readX3Status",c.func(v_AttackSharkHidClient_readX3Status_464,false,None,&[])),
(false,false,"getButtonOptions",c.func(v_AttackSharkHidClient_getButtonOptions_472,false,None,&[])),
(false,false,"setButtonMapping",c.func(v_AttackSharkHidClient_setButtonMapping_474,true,None,&[])),
(false,false,"setX11KeyboardShortcut",c.func(v_AttackSharkHidClient_setX11KeyboardShortcut_497,true,None,&[])),
(false,false,"resetButtonMappings",c.func(v_AttackSharkHidClient_resetButtonMappings_504,true,None,&[])),
(false,false,"uploadMacro",c.func(v_AttackSharkHidClient_uploadMacro_519,true,None,&[])),
(false,false,"setDpiStageCount",c.func(v_AttackSharkHidClient_setDpiStageCount_525,true,None,&[])),
(false,false,"setDpiStageColor",c.func(v_AttackSharkHidClient_setDpiStageColor_567,true,None,&[])),
(false,false,"getSleepOptions",c.func(v_AttackSharkHidClient_getSleepOptions_583,false,None,&[])),
(false,false,"setSleepTimeout",c.func(v_AttackSharkHidClient_setSleepTimeout_590,true,None,&[])),
(false,false,"setDeepSleepTimeout",c.func(v_AttackSharkHidClient_setDeepSleepTimeout_594,true,None,&[])),
(false,false,"getDeepSleepTimeout",c.func(v_AttackSharkHidClient_getDeepSleepTimeout_598,false,None,&[])),
(false,false,"getDebounceMaxMs",c.func(v_AttackSharkHidClient_getDebounceMaxMs_600,false,None,&[])),
(false,false,"getDebounceOptions",c.func(v_AttackSharkHidClient_getDebounceOptions_601,false,None,&[])),
(false,false,"setDebounceTime",c.func(v_AttackSharkHidClient_setDebounceTime_607,true,None,&[])),
(false,false,"setLiftOffDistance",c.func(v_AttackSharkHidClient_setLiftOffDistance_611,true,None,&[])),
(false,false,"setMotionSync",c.func(v_AttackSharkHidClient_setMotionSync_618,true,None,&[])),
(false,false,"assertPaw3395Session",c.func(v_AttackSharkHidClient_assertPaw3395Session_627,false,None,&[])),
(false,false,"queryPaw3395Report",c.func(v_AttackSharkHidClient_queryPaw3395Report_629,true,None,&[])),
(false,false,"applyPaw3395DpiReadBack",c.func(v_AttackSharkHidClient_applyPaw3395DpiReadBack_646,false,None,&[])),
(false,false,"invalidatePaw3395Blocks",c.func(v_AttackSharkHidClient_invalidatePaw3395Blocks_651,false,None,&[])),
(false,false,"paw3395WirelessState",c.func(v_AttackSharkHidClient_paw3395WirelessState_654,false,None,&[])),
(false,false,"commitPaw3395WriteEpoch",c.func(v_AttackSharkHidClient_commitPaw3395WriteEpoch_656,false,None,&[])),
(false,false,"shouldLoadPaw3395",c.func(v_AttackSharkHidClient_shouldLoadPaw3395_659,false,None,&[])),
(false,false,"loadPaw3395WirelessState",c.func(v_AttackSharkHidClient_loadPaw3395WirelessState_661,true,None,&[])),
(false,false,"buildPaw3395Status",c.func(v_AttackSharkHidClient_buildPaw3395Status_671,false,None,&[])),
(false,false,"readPaw3395Status",c.func(v_AttackSharkHidClient_readPaw3395Status_702,true,None,&[])),
(false,false,"paw3395HardwareStage",c.func(v_AttackSharkHidClient_paw3395HardwareStage_706,false,None,&[])),
(false,false,"writePaw3395Dpi",c.func(v_AttackSharkHidClient_writePaw3395Dpi_710,true,None,&[])),
(false,false,"editPaw3395Dpi",c.func(v_AttackSharkHidClient_editPaw3395Dpi_716,true,None,&[])),
(false,false,"editPaw3395Power",c.func(v_AttackSharkHidClient_editPaw3395Power_729,true,None,&[])),
(false,false,"sendCmd25a7",c.func(v_AttackSharkHidClient_sendCmd25a7_737,true,None,&[])),
(false,false,"askCmd25a7",c.func(v_AttackSharkHidClient_askCmd25a7_741,true,None,&[])),
(false,false,"getFirmware25a7",c.func(v_AttackSharkHidClient_getFirmware25a7_745,true,None,&[])),
(false,false,"getDpi25a7",c.func(v_AttackSharkHidClient_getDpi25a7_748,true,None,&[])),
(false,false,"write25a7PollingRate",c.func(v_AttackSharkHidClient_write25a7PollingRate_757,true,None,&[])),
(false,false,"read25a7Status",c.func(v_AttackSharkHidClient_read25a7Status_759,true,None,&[])),
(false,false,"write1d57PollingRate",c.func(v_AttackSharkHidClient_write1d57PollingRate_764,true,None,&[])),
(false,false,"read1d57PollingRate",c.func(v_AttackSharkHidClient_read1d57PollingRate_769,true,None,&[])),
(false,false,"sendConfigReport",c.func(v_AttackSharkHidClient_sendConfigReport_780,false,None,&[])),
(false,false,"run",c.func(v_AttackSharkHidClient_run_796,false,None,&[])),
(false,false,"exclusive",c.func(v_AttackSharkHidClient_exclusive_800,false,None,&[])),
(false,false,"delay",c.func(v_AttackSharkHidClient_delay_807,false,None,&[])),
(false,false,"copyView",c.func(v_AttackSharkHidClient_copyView_811,false,None,&[])),
(true,false,"isBatteryReport",c.func(v_AttackSharkHidClient_isBatteryReport_813,false,None,&[])),
(true,false,"parseBatteryReport",c.func(v_AttackSharkHidClient_parseBatteryReport_816,false,None,&[]))]);class});
Ok(U)
}
// hasFeatureReports @ 136
fn v_hasFeatureReports_1(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_collection_2=Cell::new(U);
store(&v_collection_2,arg(args,0));
{

if c.truth(B(c.cmp(c.get(c.get(v_collection_2.get(),S("featureReports"))?,S("length"))?,D(0.0))>0.0)){return Ok(B(true));}
return Ok(c.method(c.get(v_collection_2.get(),S("children"))?,S("some"),&[c.load("m_drivers_attackshark_hid",super::m_drivers_attackshark_hid::init,"hasFeatureReports")?])?);
}
Ok(U)
}
// hasVendorControl @ 141
fn v_hasVendorControl_3(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_collection_4=Cell::new(U);
store(&v_collection_4,arg(args,0));
{

if c.truth({let left=B(c.eq(c.get(v_collection_4.get(),S("usagePage"))?,D(65535.0)));if c.truth(left){B(c.cmp(c.get(c.get(v_collection_4.get(),S("featureReports"))?,S("length"))?,D(0.0))>0.0)}else{left}}){return Ok(B(true));}
return Ok(c.method(c.get(v_collection_4.get(),S("children"))?,S("some"),&[c.load("m_drivers_attackshark_hid",super::m_drivers_attackshark_hid::init,"hasVendorControl")?])?);
}
Ok(U)
}
// callback @ 147
fn v_callback_9(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_reportId_7=caps[0];
let v_entry_10=Cell::new(U);
store(&v_entry_10,arg(args,0));
Ok(B(c.eq(c.get(v_entry_10.get(),S("reportId"))?,c.val(v_reportId_7))))
}
// callback @ 149
fn v_callback_12(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_sum_13=Cell::new(U);
let v_item_14=Cell::new(U);
store(&v_sum_13,arg(args,0));
store(&v_item_14,arg(args,1));
Ok(c.add(v_sum_13.get(),D(c.num({let left=c.get(v_item_14.get(),S("reportSize"))?;if left.nil(){D(0.0)}else{left}})*c.num({let left=c.get(v_item_14.get(),S("reportCount"))?;if left.nil(){D(0.0)}else{left}}))))
}
// featureReportBytes @ 146
fn v_featureReportBytes_5(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_collection_6=Cell::new(U);
let v_reportId_7=c.slot(U);
store(&v_collection_6,arg(args,0));
c.assign(v_reportId_7,arg(args,1));
{
let v_report_8=Cell::new(U);
store(&v_report_8,c.method(c.get(v_collection_6.get(),S("featureReports"))?,S("find"),&[c.func(v_callback_9,false,Some(this),&[v_reportId_7])])?);
if c.truth(v_report_8.get()){{
let v_bits_11=Cell::new(U);
store(&v_bits_11,c.method({let left=c.get(v_report_8.get(),S("items"))?;if left.nil(){c.list(&[])}else{left}},S("reduce"),&[c.func(v_callback_12,false,Some(this),&[]),D(0.0)])?);
return Ok(c.method(c.global("Math"),S("ceil"),&[D(c.num(v_bits_11.get())/c.num(D(8.0)))])?);
}}
{'v_loop_15: for elem in c.items(c.get(v_collection_6.get(),S("children"))?)?{c.step()?;let v_child_16=Cell::new(U);store(&v_child_16,elem);'v_loop_15_next: {{
let v_bytes_17=Cell::new(U);
store(&v_bytes_17,c.call(c.load("m_drivers_attackshark_hid",super::m_drivers_attackshark_hid::init,"featureReportBytes")?,U,&[v_child_16.get(),c.val(v_reportId_7)])?);
if c.truth(B(!c.eq(v_bytes_17.get(),Null))){return Ok(v_bytes_17.get());}
}}}}
return Ok(Null);
}
Ok(U)
}
// x11ConfigReportBytes @ 166
fn v_x11ConfigReportBytes_18(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_19=Cell::new(U);
store(&v_device_19,arg(args,0));
{

{'v_loop_20: for elem in c.items(c.get(v_device_19.get(),S("collections"))?)?{c.step()?;let v_collection_21=Cell::new(U);store(&v_collection_21,elem);'v_loop_20_next: {{
let v_dpiBytes_22=Cell::new(U);
store(&v_dpiBytes_22,c.call(c.load("m_drivers_attackshark_hid",super::m_drivers_attackshark_hid::init,"featureReportBytes")?,U,&[v_collection_21.get(),c.load("m_compx_x11_dpi",super::m_compx_x11_dpi::init,"X11_DPI_REPORT_ID")?])?);
if c.truth({let left=B(!c.eq(v_dpiBytes_22.get(),Null));if c.truth(left){B(!c.eq(c.call(c.load("m_drivers_attackshark_hid",super::m_drivers_attackshark_hid::init,"featureReportBytes")?,U,&[v_collection_21.get(),c.load("m_drivers_attackshark_hid",super::m_drivers_attackshark_hid::init,"POLLING_REPORT_ID")?])?,Null))}else{left}}){return Ok(v_dpiBytes_22.get());}
}}}}
return Ok(Null);
}
Ok(U)
}
// declaresAnyReport @ 174
fn v_declaresAnyReport_23(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_collection_24=Cell::new(U);
store(&v_collection_24,arg(args,0));
{

return Ok({let left={let left={let left=B(c.cmp(c.get(c.get(v_collection_24.get(),S("inputReports"))?,S("length"))?,D(0.0))>0.0);if !c.truth(left){B(c.cmp(c.get(c.get(v_collection_24.get(),S("outputReports"))?,S("length"))?,D(0.0))>0.0)}else{left}};if !c.truth(left){B(c.cmp(c.get(c.get(v_collection_24.get(),S("featureReports"))?,S("length"))?,D(0.0))>0.0)}else{left}};if !c.truth(left){c.method(c.get(v_collection_24.get(),S("children"))?,S("some"),&[c.load("m_drivers_attackshark_hid",super::m_drivers_attackshark_hid::init,"declaresAnyReport")?])?}else{left}});
}
Ok(U)
}
// callback @ 187
fn v_callback_27(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_collection_28=Cell::new(U);
store(&v_collection_28,arg(args,0));
Ok({let left=B(c.eq(c.get(v_collection_28.get(),S("usagePage"))?,c.load("m_drivers_attackshark_hid",super::m_drivers_attackshark_hid::init,"X11_CONFIG_USAGE_PAGE")?));if c.truth(left){B(!c.truth(c.call(c.load("m_drivers_attackshark_hid",super::m_drivers_attackshark_hid::init,"declaresAnyReport")?,U,&[v_collection_28.get()])?))}else{left}})
}
// x11RebuiltConfigCollection @ 186
fn v_x11RebuiltConfigCollection_25(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_26=Cell::new(U);
store(&v_device_26,arg(args,0));
{

return Ok(c.method(c.get(v_device_26.get(),S("collections"))?,S("some"),&[c.func(v_callback_27,false,Some(this),&[])])?);
}
Ok(U)
}
// callback @ 190
fn v_callback_32(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_reportId_31=caps[0];
let v_report_33=Cell::new(U);
store(&v_report_33,arg(args,0));
Ok(B(c.eq(c.get(v_report_33.get(),S("reportId"))?,c.val(v_reportId_31))))
}
// callback @ 192
fn v_callback_34(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_reportId_31=caps[0];
let v_child_35=Cell::new(U);
store(&v_child_35,arg(args,0));
Ok(c.call(c.load("m_drivers_attackshark_hid",super::m_drivers_attackshark_hid::init,"declaresInputReport")?,U,&[v_child_35.get(),c.val(v_reportId_31)])?)
}
// declaresInputReport @ 189
fn v_declaresInputReport_29(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_collection_30=Cell::new(U);
let v_reportId_31=c.slot(U);
store(&v_collection_30,arg(args,0));
c.assign(v_reportId_31,arg(args,1));
{

if c.truth(c.method(c.get(v_collection_30.get(),S("inputReports"))?,S("some"),&[c.func(v_callback_32,false,Some(this),&[v_reportId_31])])?){return Ok(B(true));}
return Ok(c.method(c.get(v_collection_30.get(),S("children"))?,S("some"),&[c.func(v_callback_34,false,Some(this),&[v_reportId_31])])?);
}
Ok(U)
}
// callback @ 240
fn v_callback_42(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_action_37=caps[0];
let v_byte_43=Cell::new(U);
let v_i_44=Cell::new(U);
store(&v_byte_43,arg(args,0));
store(&v_i_44,arg(args,1));
Ok(B(c.eq(v_byte_43.get(),c.get(c.val(v_action_37),v_i_44.get())?)))
}
// callback @ 240
fn v_callback_39(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_action_37=caps[0];
let v_bytes_40=Cell::new(U);
let v_v_41=arg(args,0);store(&v_bytes_40,c.get(v_v_41,D(1.0))?);
Ok(c.method(v_bytes_40.get(),S("every"),&[c.func(v_callback_42,false,Some(this),&[v_action_37])])?)
}
// x11ActionLabel @ 239
fn v_x11ActionLabel_36(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_action_37=c.slot(U);
c.assign(v_action_37,arg(args,0));
{
let v_named_38=Cell::new(U);
store(&v_named_38,c.method(c.method(c.global("Object"),S("entries"),&[c.load("m_drivers_attackshark_hid",super::m_drivers_attackshark_hid::init,"X11_BUTTON_ACTIONS")?])?,S("find"),&[c.func(v_callback_39,false,Some(this),&[v_action_37])])?);
return Ok({let left={let left='v_opt_45: {c.get({let optional=v_named_38.get();if optional.nil(){break 'v_opt_45 U;}optional},D(0.0))?};if left.nil(){c.call(c.load("m_compx_x3_config",super::m_compx_x3_config::init,"x3ActionLabel")?,U,&[c.val(v_action_37)])?}else{left}};if left.nil(){S("Custom")}else{left}});
}
Ok(U)
}
// x11DpiStateFor @ 244
fn v_x11DpiStateFor_46(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_productId_47=Cell::new(U);
store(&v_productId_47,arg(args,0));
{
let v_state_48=Cell::new(U);
store(&v_state_48,c.method(c.load("m_drivers_attackshark_hid",super::m_drivers_attackshark_hid::init,"x11DpiStates")?,S("get"),&[v_productId_47.get()])?);
if c.truth(B(!c.truth(v_state_48.get()))){{

let _={store(&v_state_48,c.obj(&[(S("stages"),c.list(&{let mut v_v_49=Vec::new();v_v_49.extend(c.items(c.load("m_compx_x11_dpi",super::m_compx_x11_dpi::init,"X11_DPI_DEFAULT_STAGES")?)?);v_v_49})),
(S("activeStage"),c.load("m_compx_x11_dpi",super::m_compx_x11_dpi::init,"X11_DPI_DEFAULT_ACTIVE")?),
(S("angleSnap"),B(false)),
(S("rippleControl"),B(true)),
(S("enabledMask"),D(63.0))]))};
let _=c.method(c.load("m_drivers_attackshark_hid",super::m_drivers_attackshark_hid::init,"x11DpiStates")?,S("set"),&[v_productId_47.get(),v_state_48.get()])?;
}}
return Ok(v_state_48.get());
}
Ok(U)
}
// x11EnabledStages @ 263
fn v_x11EnabledStages_50(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_state_51=Cell::new(U);
store(&v_state_51,arg(args,0));
{
let v_enabled_52=Cell::new(U);
store(&v_enabled_52,c.list(&[]));
{let v_i_54=Cell::new(U);store(&v_i_54,D(0.0));'v_loop_53: while c.truth(B(c.cmp(v_i_54.get(),c.load("m_compx_x11_dpi",super::m_compx_x11_dpi::init,"X11_DPI_STAGE_COUNT")?)<0.0)){c.step()?;'v_loop_53_next: {{

if c.truth(D((c.int(D((c.int(c.get(v_state_51.get(),S("enabledMask"))?)>>(c.int(v_i_54.get())&31))as f64))&c.int(D(1.0)))as f64)){let _=c.method(v_enabled_52.get(),S("push"),&[v_i_54.get()])?;}
}}let _={let old=v_i_54.get();let new=c.add(old,D(1.0));store(&v_i_54,new);old};}}
return Ok({if c.truth(B(c.cmp(c.get(v_enabled_52.get(),S("length"))?,D(0.0))>0.0)){v_enabled_52.get()}else{c.list(&{let mut v_v_55=Vec::new();v_v_55.extend(c.items(c.method(c.call(c.global("Array"),U,&[c.load("m_compx_x11_dpi",super::m_compx_x11_dpi::init,"X11_DPI_STAGE_COUNT")?])?,S("keys"),&[])?)?);v_v_55})}});
}
Ok(U)
}
// resetAttackSharkX11DpiState @ 272
fn v_resetAttackSharkX11DpiState_56(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

let _=c.method(c.load("m_drivers_attackshark_hid",super::m_drivers_attackshark_hid::init,"x11DpiStates")?,S("clear"),&[])?;
}
Ok(U)
}
// freshBattery @ 292
fn v_freshBattery_57(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_percent_58=Cell::new(U);
let v_at_59=Cell::new(U);
store(&v_percent_58,arg(args,0));
store(&v_at_59,arg(args,1));
{

return Ok({if c.truth(B(c.cmp(D(c.num(c.method(c.global("Date"),S("now"),&[])?)-c.num(v_at_59.get())),c.load("m_drivers_attackshark_hid",super::m_drivers_attackshark_hid::init,"CACHED_BATTERY_MAX_AGE_MS")?)<0.0)){v_percent_58.get()}else{Null}});
}
Ok(U)
}
// x11RuntimeFor @ 296
fn v_x11RuntimeFor_60(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_productId_61=Cell::new(U);
store(&v_productId_61,arg(args,0));
{
let v_state_62=Cell::new(U);
store(&v_state_62,c.method(c.load("m_drivers_attackshark_hid",super::m_drivers_attackshark_hid::init,"x11RuntimeStates")?,S("get"),&[v_productId_61.get()])?);
if c.truth(B(!c.truth(v_state_62.get()))){{

let _={store(&v_state_62,c.obj(&[(S("pollingRateHz"),c.load("m_drivers_attackshark_hid",super::m_drivers_attackshark_hid::init,"X11_DEFAULT_POLLING_HZ")?),
(S("batteryPercent"),Null),
(S("batteryCharging"),B(false)),
(S("batteryAt"),D(0.0)),
(S("modelId"),Null),
(S("firmwareVersion"),Null),
(S("readBackWorks"),B(false)),
(S("pollingRateKnown"),B(false)),
(S("buttonRevision"),D(0.0))]))};
let _=c.method(c.load("m_drivers_attackshark_hid",super::m_drivers_attackshark_hid::init,"x11RuntimeStates")?,S("set"),&[v_productId_61.get(),v_state_62.get()])?;
}}
return Ok(v_state_62.get());
}
Ok(U)
}
// x11ReceiverQueue @ 324
fn v_x11ReceiverQueue_63(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_productId_64=Cell::new(U);
store(&v_productId_64,arg(args,0));
{
let v_receiver_65=Cell::new(U);
store(&v_receiver_65,c.method(c.load("m_drivers_attackshark_hid",super::m_drivers_attackshark_hid::init,"x11Receivers")?,S("get"),&[v_productId_64.get()])?);
if c.truth(B(!c.truth(v_receiver_65.get()))){{

let _={store(&v_receiver_65,c.obj(&[(S("lastWriteAt"),D(0.0)),
(S("sending"),c.method(c.global("Promise"),S("resolve"),&[])?),
(S("exchange"),c.method(c.global("Promise"),S("resolve"),&[])?)]))};
let _=c.method(c.load("m_drivers_attackshark_hid",super::m_drivers_attackshark_hid::init,"x11Receivers")?,S("set"),&[v_productId_64.get(),v_receiver_65.get()])?;
}}
return Ok(v_receiver_65.get());
}
Ok(U)
}
// resetAttackSharkX11RuntimeState @ 333
fn v_resetAttackSharkX11RuntimeState_66(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

let _=c.method(c.load("m_drivers_attackshark_hid",super::m_drivers_attackshark_hid::init,"x11RuntimeStates")?,S("clear"),&[])?;
let _=c.method(c.load("m_drivers_attackshark_hid",super::m_drivers_attackshark_hid::init,"x11Receivers")?,S("clear"),&[])?;
let _=c.method(c.load("m_drivers_attackshark_hid",super::m_drivers_attackshark_hid::init,"x3States")?,S("clear"),&[])?;
}
Ok(U)
}
// createPaw3395WirelessState @ 340
fn v_createPaw3395WirelessState_67(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.obj(&[(S("stages"),c.list(&{let mut v_v_68=Vec::new();v_v_68.extend(c.items(c.load("m_compx_paw3395_config",super::m_compx_paw3395_config::init,"PAW3395_DPI_DEFAULT_STAGES")?)?);v_v_68})),
(S("stageColors"),c.list(&{let mut v_v_69=Vec::new();v_v_69.extend(c.items(c.load("m_compx_paw3395_config",super::m_compx_paw3395_config::init,"PAW3395_DPI_DEFAULT_COLORS")?)?);v_v_69})),
(S("activeStage"),c.load("m_compx_paw3395_config",super::m_compx_paw3395_config::init,"PAW3395_DPI_DEFAULT_ACTIVE")?),
(S("lod"),S("Low")),
(S("rippleControl"),B(false)),
(S("angleSnap"),B(false)),
(S("motionSync"),B(false)),
(S("enabledMask"),D(63.0)),
(S("pollingRateHz"),D(1000.0)),
(S("pollingRawByte"),D(68.0)),
(S("pollingKnown"),B(false)),
(S("power"),Null),
(S("buttons"),Null),
(S("firmwareVersion"),Null),
(S("loaded"),B(false)),
(S("needsReconcile"),B(false)),
(S("activityAt"),D(0.0)),
(S("lastLoadAttemptAt"),D(0.0)),
(S("configEpoch"),c.call(c.load("m_drivers_vortexseries_hid",super::m_drivers_vortexseries_hid::init,"getPaw3395ConfigEpoch")?,U,&[])?)]));
}
Ok(U)
}
// callback @ 369
fn v_callback_75(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v___76=Cell::new(U);
let v_i_77=Cell::new(U);
store(&v___76,arg(args,0));
store(&v_i_77,arg(args,1));
Ok(v_i_77.get())
}
// paw3395EnabledStages @ 363
fn v_paw3395EnabledStages_70(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_state_71=Cell::new(U);
store(&v_state_71,arg(args,0));
{
let v_enabled_72=Cell::new(U);
store(&v_enabled_72,c.list(&[]));
{let v_i_74=Cell::new(U);store(&v_i_74,D(0.0));'v_loop_73: while c.truth(B(c.cmp(v_i_74.get(),c.load("m_compx_paw3395_config",super::m_compx_paw3395_config::init,"PAW3395_DPI_STAGE_COUNT")?)<0.0)){c.step()?;'v_loop_73_next: {{

if c.truth(D((c.int(D((c.int(c.get(v_state_71.get(),S("enabledMask"))?)>>(c.int(v_i_74.get())&31))as f64))&c.int(D(1.0)))as f64)){let _=c.method(v_enabled_72.get(),S("push"),&[v_i_74.get()])?;}
}}let _={let old=v_i_74.get();let new=c.add(old,D(1.0));store(&v_i_74,new);old};}}
return Ok({if c.truth(B(c.cmp(c.get(v_enabled_72.get(),S("length"))?,D(0.0))>0.0)){v_enabled_72.get()}else{c.method(c.global("Array"),S("from"),&[c.obj(&[(S("length"),c.load("m_compx_paw3395_config",super::m_compx_paw3395_config::init,"PAW3395_DPI_STAGE_COUNT")?)]),c.func(v_callback_75,false,Some(this),&[])])?}});
}
Ok(U)
}
// x3StateFor @ 377
fn v_x3StateFor_78(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_productId_79=Cell::new(U);
store(&v_productId_79,arg(args,0));
{
let v_state_80=Cell::new(U);
store(&v_state_80,c.method(c.load("m_drivers_attackshark_hid",super::m_drivers_attackshark_hid::init,"x3States")?,S("get"),&[v_productId_79.get()])?);
if c.truth(B(!c.truth(v_state_80.get()))){{

let _={store(&v_state_80,c.obj(&[(S("settings"),c.call(c.load("m_compx_x3_config",super::m_compx_x3_config::init,"defaultX3Settings")?,U,&[])?),
(S("battery"),Null)]))};
let _=c.method(c.load("m_drivers_attackshark_hid",super::m_drivers_attackshark_hid::init,"x3States")?,S("set"),&[v_productId_79.get(),v_state_80.get()])?;
}}
return Ok(v_state_80.get());
}
Ok(U)
}
// resetAttackSharkX3State @ 385
fn v_resetAttackSharkX3State_81(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

let _=c.method(c.load("m_drivers_attackshark_hid",super::m_drivers_attackshark_hid::init,"x3States")?,S("clear"),&[])?;
}
Ok(U)
}
// callback @ 399
fn v_callback_86(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_87=Cell::new(U);
store(&v_device_87,arg(args,0));
Ok({let left=B(c.eq(c.get(v_device_87.get(),S("vendorId"))?,c.load("m_drivers_attackshark_hid",super::m_drivers_attackshark_hid::init,"VID_1D57")?));if c.truth(left){c.method(c.load("m_drivers_attackshark_hid",super::m_drivers_attackshark_hid::init,"X11_FAMILY_PIDS")?,S("has"),&[c.get(v_device_87.get(),S("productId"))?])?}else{left}})
}
// attackSharkNativeOnlyMessage @ 398
fn v_attackSharkNativeOnlyMessage_82(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_devices_83=Cell::new(U);
store(&v_devices_83,arg(args,0));
{
let v_unit_84=Cell::new(U);
let v_name_85=Cell::new(U);
store(&v_unit_84,c.method(v_devices_83.get(),S("find"),&[c.func(v_callback_86,false,Some(this),&[])])?);
if c.truth(B(!c.truth(v_unit_84.get()))){return Ok(Null);}
store(&v_name_85,{let left=c.method(c.load("m_drivers_attackshark_hid",super::m_drivers_attackshark_hid::init,"X11_FAMILY_NAMES")?,S("get"),&[c.get(v_unit_84.get(),S("productId"))?])?;if left.nil(){S("Attack Shark mouse")}else{left}});
return Ok(c.add(c.add(c.add(c.concat(&[S("This "),v_name_85.get(),S(" cannot be configured through the browser: its settings channel ")]),S("is on an interface the browser is not allowed to reach. To change DPI, polling ")),S("rate and lighting, install the OpenMouse Bridge, then open Interface settings ")),S("→ Bridge → Native devices and click “Enable native control”.")));
}
Ok(U)
}
// callback @ 442
fn v_callback_90(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_collection_91=Cell::new(U);
store(&v_collection_91,arg(args,0));
Ok(B(c.eq(c.get(v_collection_91.get(),S("usagePage"))?,D(12.0))))
}
// detectFamily @ 408
fn v_detectFamily_88(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_89=Cell::new(U);
store(&v_device_89,arg(args,0));
{

if c.truth(B(c.eq(c.get(v_device_89.get(),S("vendorId"))?,c.load("m_drivers_attackshark_hid",super::m_drivers_attackshark_hid::init,"VID_1D57")?))){{

if c.truth({let left={let left=c.method(c.pattern("delux","i"),S("test"),&[{let left=c.get(v_device_89.get(),S("productName"))?;if !c.truth(left){S("")}else{left}}])?;if !c.truth(left){c.method(c.load("m_delux_index",super::m_delux_index::init,"DELUX_UNBRANDED_PRODUCT_IDS")?,S("has"),&[c.get(v_device_89.get(),S("productId"))?])?}else{left}};if !c.truth(left){c.method(c.load("m_vortexseries_index",super::m_vortexseries_index::init,"VORTEXSERIES_UNBRANDED_PRODUCT_IDS")?,S("has"),&[c.get(v_device_89.get(),S("productId"))?])?}else{left}}){return Ok(Null);}
if c.truth(B(c.eq(c.get(c.get(v_device_89.get(),S("collections"))?,S("length"))?,D(0.0)))){{

return Ok({if c.truth(c.method(c.load("m_drivers_attackshark_hid",super::m_drivers_attackshark_hid::init,"X11_FAMILY_PIDS")?,S("has"),&[c.get(v_device_89.get(),S("productId"))?])?){S("1d57-x11")}else{Null}});
}}
if c.truth(c.method(c.get(v_device_89.get(),S("collections"))?,S("some"),&[c.load("m_drivers_attackshark_hid",super::m_drivers_attackshark_hid::init,"hasVendorControl")?])?){return Ok(S("25a7"));}
if c.truth({let left=c.method(c.load("m_drivers_attackshark_hid",super::m_drivers_attackshark_hid::init,"X11_DPI_PIDS")?,S("has"),&[c.get(v_device_89.get(),S("productId"))?])?;if c.truth(left){B(!c.eq(c.call(c.load("m_drivers_attackshark_hid",super::m_drivers_attackshark_hid::init,"x11ConfigReportBytes")?,U,&[v_device_89.get()])?,Null))}else{left}}){{

return Ok(S("1d57-x11"));
}}
if c.truth(c.method(c.get(v_device_89.get(),S("collections"))?,S("some"),&[c.load("m_drivers_attackshark_hid",super::m_drivers_attackshark_hid::init,"hasFeatureReports")?])?){return Ok(S("1d57"));}
if c.truth({let left=c.method(c.load("m_drivers_attackshark_hid",super::m_drivers_attackshark_hid::init,"X11_FAMILY_PIDS")?,S("has"),&[c.get(v_device_89.get(),S("productId"))?])?;if c.truth(left){c.method(c.get(v_device_89.get(),S("collections"))?,S("some"),&[c.func(v_callback_90,false,Some(this),&[])])?}else{left}}){{

return Ok(S("1d57-x11"));
}}
return Ok(Null);
}}
if c.truth(B(c.eq(c.get(v_device_89.get(),S("vendorId"))?,c.load("m_drivers_attackshark_hid",super::m_drivers_attackshark_hid::init,"VID_25A7")?))){{

if c.truth({let left={let left=c.method(c.load("m_redragon_m719_pro",super::m_redragon_m719_pro::init,"REDRAGON_M719_PRO_PRODUCTS")?,S("has"),&[c.get(v_device_89.get(),S("productId"))?])?;if !c.truth(left){c.method(c.load("m_redragon_m991",super::m_redragon_m991::init,"REDRAGON_M991_PRODUCTS")?,S("has"),&[c.get(v_device_89.get(),S("productId"))?])?}else{left}};if !c.truth(left){c.method(c.load("m_redragon_polaris",super::m_redragon_polaris::init,"AQIRYS_POLARIS_PRODUCT_IDS")?,S("includes"),&[c.get(v_device_89.get(),S("productId"))?])?}else{left}}){return Ok(Null);}
if c.truth(B(c.eq(c.get(c.get(v_device_89.get(),S("collections"))?,S("length"))?,D(0.0)))){return Ok(S("25a7"));}
return Ok({if c.truth(c.method(c.get(v_device_89.get(),S("collections"))?,S("some"),&[c.load("m_drivers_attackshark_hid",super::m_drivers_attackshark_hid::init,"hasVendorControl")?])?){S("25a7")}else{Null}});
}}
if c.truth(B(c.eq(c.get(v_device_89.get(),S("vendorId"))?,c.load("m_drivers_attackshark_hid",super::m_drivers_attackshark_hid::init,"VID_373E")?))){{

if c.truth(c.method(c.load("m_lamzu_index",super::m_lamzu_index::init,"LAMZU_PRODUCTS")?,S("has"),&[c.get(v_device_89.get(),S("productId"))?])?){return Ok(Null);}
return Ok({if c.truth(c.method(c.get(v_device_89.get(),S("collections"))?,S("some"),&[c.load("m_drivers_attackshark_hid",super::m_drivers_attackshark_hid::init,"hasVendorControl")?])?){S("373e")}else{Null}});
}}
return Ok(Null);
}
Ok(U)
}
// checksum25a7 @ 470
fn v_checksum25a7_92(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_cmd_93=Cell::new(U);
store(&v_cmd_93,arg(args,0));
{
let v_out_94=Cell::new(U);
let v_sum_95=Cell::new(U);
store(&v_out_94,c.new_(c.global("Uint8Array"),&[c.load("m_drivers_attackshark_hid",super::m_drivers_attackshark_hid::init,"CMD_LEN_25A7")?])?);
let _=c.method(v_out_94.get(),S("set"),&[c.method(v_cmd_93.get(),S("subarray"),&[D(0.0),c.method(c.global("Math"),S("min"),&[c.get(v_cmd_93.get(),S("length"))?,c.load("m_drivers_attackshark_hid",super::m_drivers_attackshark_hid::init,"CMD_LEN_25A7")?])?])?])?;
store(&v_sum_95,D(0.0));
{let v_i_97=Cell::new(U);store(&v_i_97,D(0.0));'v_loop_96: while c.truth(B(c.cmp(v_i_97.get(),D(7.0))<0.0)){c.step()?;'v_loop_96_next: {let _={store(&v_sum_95,D((c.int(c.add(v_sum_95.get(),c.get(v_out_94.get(),v_i_97.get())?))&c.int(D(255.0)))as f64))};}let _={let old=v_i_97.get();let new=c.add(old,D(1.0));store(&v_i_97,new);old};}}
let _={let obj=v_out_94.get();let key=D(7.0);c.set(obj,key,D((c.int(D(c.num(D(255.0))-c.num(v_sum_95.get())))&c.int(D(255.0)))as f64))?};
return Ok(v_out_94.get());
}
Ok(U)
}
// encodeReport25a7 @ 483
fn v_encodeReport25a7_98(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_cmd_99=Cell::new(U);
store(&v_cmd_99,arg(args,0));
{
let v_report_100=Cell::new(U);
store(&v_report_100,c.new_(c.global("Uint8Array"),&[c.load("m_drivers_attackshark_hid",super::m_drivers_attackshark_hid::init,"REPORT_LEN_25A7")?])?);
let _=c.method(v_report_100.get(),S("set"),&[c.call(c.load("m_drivers_attackshark_hid",super::m_drivers_attackshark_hid::init,"checksum25a7")?,U,&[v_cmd_99.get()])?])?;
return Ok(v_report_100.get());
}
Ok(U)
}
// pollingHzToCode25a7 @ 489
fn v_pollingHzToCode25a7_101(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_hz_102=Cell::new(U);
store(&v_hz_102,arg(args,0));
{

return Ok(c.method(c.load("m_drivers_attackshark_hid",super::m_drivers_attackshark_hid::init,"POLLING_CODES_25A7")?,S("get"),&[v_hz_102.get()])?);
}
Ok(U)
}
// callback @ 83
fn v_callback_103(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_model_104=Cell::new(U);
let v_battery_105=Cell::new(U);
store(&v_model_104,arg(args,0));
store(&v_battery_105,arg(args,1));
Ok(c.obj(&[(S("brand"),S("Attack Shark")),
(S("name"),c.concat(&[S("Attack Shark "),v_model_104.get(),S("")])),
(S("battery"),v_battery_105.get())]))
}
// callback @ 238
fn v_callback_106(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_id_107=Cell::new(U);
store(&v_id_107,arg(args,0));
Ok(c.list(&[v_id_107.get(),D(0.0),D(0.0)]))
}
// callback @ 388
fn v_callback_110(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_v_111=Cell::new(U);
store(&v_v_111,arg(args,0));
Ok(c.method(c.method(v_v_111.get(),S("toString"),&[D(16.0)])?,S("padStart"),&[D(2.0),S("0")])?)
}
// callback @ 388
fn v_callback_108(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_c_109=Cell::new(U);
store(&v_c_109,arg(args,0));
Ok(c.concat(&[S("#"),c.method(c.method(v_c_109.get(),S("map"),&[c.func(v_callback_110,false,Some(this),&[])])?,S("join"),&[S("")])?,S("")]))
}
// AttackSharkHidClient_constructor @ 515
fn v_AttackSharkHidClient_constructor_112(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_113=Cell::new(U);
let v_options_114=Cell::new(U);
store(&v_device_113,arg(args,0));
let v_v_115=arg(args,1);store(&v_options_114,if v_v_115.undef(){c.obj(&[])}else{v_v_115});
{

let _={let obj=this;let key=S("x3BurstGapMs");c.set(obj,key,c.get(v_options_114.get(),S("x3BurstGapMs"))?)?};
let _={let obj=this;let key=S("device");c.set(obj,key,v_device_113.get())?};
let _={let obj=this;let key=S("family");c.set(obj,key,c.call(c.load("m_drivers_attackshark_hid",super::m_drivers_attackshark_hid::init,"detectFamily")?,U,&[v_device_113.get()])?)?};
let _={let obj=this;let key=S("batteryWaitMs");c.set(obj,key,{let left=c.get(v_options_114.get(),S("batteryWaitMs"))?;if left.nil(){c.load("m_drivers_attackshark_hid",super::m_drivers_attackshark_hid::init,"X11_BATTERY_WAIT_MS")?}else{left}})?};
let _={let obj=this;let key=S("receiverWriteGapMs");c.set(obj,key,{let left=c.get(v_options_114.get(),S("receiverWriteGapMs"))?;if left.nil(){c.load("m_drivers_attackshark_hid",super::m_drivers_attackshark_hid::init,"X11_RECEIVER_WRITE_GAP_MS")?}else{left}})?};
let _={let obj=this;let key=S("x11ScanGapMs");c.set(obj,key,{let left=c.get(v_options_114.get(),S("receiverWriteGapMs"))?;if left.nil(){c.load("m_drivers_attackshark_hid",super::m_drivers_attackshark_hid::init,"X11_SETTINGS_SCAN_GAP_MS")?}else{left}})?};
let _={let obj=this;let key=S("x11QueryWaitMs");c.set(obj,key,c.get(v_options_114.get(),S("x11QueryWaitMs"))?)?};
}
Ok(U)
}
// AttackSharkHidClient_nativeConfig @ 531
fn v_AttackSharkHidClient_nativeConfig_116(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(B(c.eq(c.get(c.get(c.get(this,S("device"))?,S("collections"))?,S("length"))?,D(0.0))));
}
Ok(U)
}
// AttackSharkHidClient_x11ConfigReachable @ 539
fn v_AttackSharkHidClient_x11ConfigReachable_117(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

if c.truth(B(c.eq(c.get(this,S("receiverModelId"))?,c.load("m_vortexseries_index",super::m_vortexseries_index::init,"VORTEXSERIES_IGNIX_F3_PRO_MODEL_ID")?))){return Ok(B(false));}
return Ok({let left={let left=c.get(this,S("nativeConfig"))?;if !c.truth(left){B(!c.eq(c.call(c.load("m_drivers_attackshark_hid",super::m_drivers_attackshark_hid::init,"x11ConfigReportBytes")?,U,&[c.get(this,S("device"))?])?,Null))}else{left}};if !c.truth(left){{let left=c.get(this,S("x11RebuiltConfig"))?;if c.truth(left){c.method(c.load("m_drivers_attackshark_hid",super::m_drivers_attackshark_hid::init,"X11_REBUILT_CONFIG_MODELS")?,S("has"),&[{let left=c.get(this,S("receiverModelId"))?;if left.nil(){D(-c.num(D(1.0)))}else{left}}])?}else{left}}}else{left}});
}
Ok(U)
}
// AttackSharkHidClient_paw3395Active @ 552
fn v_AttackSharkHidClient_paw3395Active_118(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok({let left={let left={let left=B(c.eq(c.get(this,S("family"))?,S("1d57-x11")));if c.truth(left){B(c.eq(c.get(c.get(this,S("device"))?,S("productId"))?,c.load("m_drivers_attackshark_hid",super::m_drivers_attackshark_hid::init,"X11_WIRELESS_PID")?))}else{left}};if c.truth(left){B(c.eq(c.get(this,S("receiverModelId"))?,c.load("m_vortexseries_index",super::m_vortexseries_index::init,"VORTEXSERIES_IGNIX_F3_PRO_MODEL_ID")?))}else{left}};if c.truth(left){{let left={let left=c.get(this,S("nativeConfig"))?;if !c.truth(left){B(!c.eq(c.call(c.load("m_drivers_attackshark_hid",super::m_drivers_attackshark_hid::init,"x11ConfigReportBytes")?,U,&[c.get(this,S("device"))?])?,Null))}else{left}};if !c.truth(left){c.call(c.load("m_drivers_attackshark_hid",super::m_drivers_attackshark_hid::init,"x11RebuiltConfigCollection")?,U,&[c.get(this,S("device"))?])?}else{left}}}else{left}});
}
Ok(U)
}
// AttackSharkHidClient_x11RebuiltConfig @ 561
fn v_AttackSharkHidClient_x11RebuiltConfig_119(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok({let left={let left=B(c.eq(c.get(this,S("family"))?,S("1d57-x11")));if c.truth(left){c.method(c.load("m_drivers_attackshark_hid",super::m_drivers_attackshark_hid::init,"X11_DPI_PIDS")?,S("has"),&[c.get(c.get(this,S("device"))?,S("productId"))?])?}else{left}};if c.truth(left){c.call(c.load("m_drivers_attackshark_hid",super::m_drivers_attackshark_hid::init,"x11RebuiltConfigCollection")?,U,&[c.get(this,S("device"))?])?}else{left}});
}
Ok(U)
}
// AttackSharkHidClient_x11ReadBack @ 571
fn v_AttackSharkHidClient_x11ReadBack_120(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok({let left=c.get(this,S("x11DpiSupported"))?;if c.truth(left){B(c.eq(c.get(this,S("receiverModelId"))?,c.load("m_drivers_attackshark_hid",super::m_drivers_attackshark_hid::init,"X11_MODEL_ID")?))}else{left}});
}
Ok(U)
}
// AttackSharkHidClient_x11DpiSupported @ 575
fn v_AttackSharkHidClient_x11DpiSupported_121(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok({let left={let left=B(c.eq(c.get(this,S("family"))?,S("1d57-x11")));if c.truth(left){c.get(this,S("x11ConfigReachable"))?}else{left}};if c.truth(left){c.method(c.load("m_drivers_attackshark_hid",super::m_drivers_attackshark_hid::init,"X11_DPI_PIDS")?,S("has"),&[c.get(c.get(this,S("device"))?,S("productId"))?])?}else{left}});
}
Ok(U)
}
// AttackSharkHidClient_x3Active @ 580
fn v_AttackSharkHidClient_x3Active_122(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok({let left={let left={let left=B(c.eq(c.get(this,S("family"))?,S("1d57-x11")));if c.truth(left){c.method(c.load("m_drivers_attackshark_hid",super::m_drivers_attackshark_hid::init,"X3_PIDS")?,S("has"),&[c.get(c.get(this,S("device"))?,S("productId"))?])?}else{left}};if c.truth(left){B(c.eq(c.get(this,S("receiverModelId"))?,c.load("m_drivers_attackshark_hid",super::m_drivers_attackshark_hid::init,"X3_MODEL_ID")?))}else{left}};if c.truth(left){{let left={let left=c.get(this,S("nativeConfig"))?;if !c.truth(left){B(!c.eq(c.call(c.load("m_drivers_attackshark_hid",super::m_drivers_attackshark_hid::init,"x11ConfigReportBytes")?,U,&[c.get(this,S("device"))?])?,Null))}else{left}};if !c.truth(left){c.call(c.load("m_drivers_attackshark_hid",super::m_drivers_attackshark_hid::init,"x11RebuiltConfigCollection")?,U,&[c.get(this,S("device"))?])?}else{left}}}else{left}});
}
Ok(U)
}
// AttackSharkHidClient_isSupported @ 588
fn v_AttackSharkHidClient_isSupported_123(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_124=Cell::new(U);
store(&v_device_124,arg(args,0));
{

return Ok(B(!c.eq(c.call(c.load("m_drivers_attackshark_hid",super::m_drivers_attackshark_hid::init,"detectFamily")?,U,&[v_device_124.get()])?,Null)));
}
Ok(U)
}
// AttackSharkHidClient_open @ 693
fn v_AttackSharkHidClient_open_125(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

if c.truth(B(!c.truth(c.get(c.get(this,S("device"))?,S("opened"))?))){let _=c.wait(c.method(c.get(this,S("device"))?,S("open"),&[])?)?;}
if c.truth({let left=B(c.eq(c.get(this,S("family"))?,S("1d57-x11")));if c.truth(left){B(!c.truth(c.get(this,S("listening"))?))}else{left}}){{

let _=c.method(c.get(this,S("device"))?,S("addEventListener"),&[S("inputreport"),c.get(this,S("onInputReport"))?])?;
let _={let obj=this;let key=S("listening");c.set(obj,key,B(true))?};
}}
}
Ok(U)
}
// AttackSharkHidClient_close @ 701
fn v_AttackSharkHidClient_close_126(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

let _={let obj=this;let key=S("lastStatus");c.set(obj,key,Null)?};
let _={let obj=this;let key=S("x11ActivityAt");c.set(obj,key,Null)?};
let _={let obj=this;let key=S("paw3395SessionId");let old=c.get(obj,key)?;let new=c.add(old,D(1.0));c.set(obj,key,new)?;new};
let _={let obj=this;let key=S("paw3395State");c.set(obj,key,c.call(c.load("m_drivers_attackshark_hid",super::m_drivers_attackshark_hid::init,"createPaw3395WirelessState")?,U,&[])?)?};
if c.truth(c.get(this,S("listening"))?){{

let _=c.method(c.get(this,S("device"))?,S("removeEventListener"),&[S("inputreport"),c.get(this,S("onInputReport"))?])?;
let _={let obj=this;let key=S("listening");c.set(obj,key,B(false))?};
}}
if c.truth(c.get(c.get(this,S("device"))?,S("opened"))?){let _=c.wait(c.method(c.get(this,S("device"))?,S("close"),&[])?)?;}
}
Ok(U)
}
// AttackSharkHidClient_startNotifications @ 713
fn v_AttackSharkHidClient_startNotifications_127(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(B(false));
}
Ok(U)
}
// AttackSharkHidClient_receiverModelId @ 717
fn v_AttackSharkHidClient_receiverModelId_128(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

if c.truth(B(!c.eq(c.get(this,S("family"))?,S("1d57-x11")))){return Ok(Null);}
return Ok(c.get(c.call(c.load("m_drivers_attackshark_hid",super::m_drivers_attackshark_hid::init,"x11RuntimeFor")?,U,&[c.get(c.get(this,S("device"))?,S("productId"))?])?,S("modelId"))?);
}
Ok(U)
}
// AttackSharkHidClient_receiverModel @ 723
fn v_AttackSharkHidClient_receiverModel_129(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_modelId_130=Cell::new(U);
store(&v_modelId_130,c.get(this,S("receiverModelId"))?);
return Ok({if c.truth(B(c.eq(v_modelId_130.get(),Null))){U}else{c.method(c.load("m_drivers_attackshark_hid",super::m_drivers_attackshark_hid::init,"X11_RECEIVER_MODELS")?,S("get"),&[v_modelId_130.get()])?}});
}
Ok(U)
}
// AttackSharkHidClient_displayName @ 727
fn v_AttackSharkHidClient_displayName_131(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_identified_132=Cell::new(U);
let v_generic_133=Cell::new(U);
let v_name_134=Cell::new(U);
store(&v_identified_132,c.get(this,S("receiverModel"))?);
if c.truth(v_identified_132.get()){return Ok(c.get(v_identified_132.get(),S("name"))?);}
store(&v_generic_133,{if c.truth(B(c.eq(c.get(c.get(this,S("device"))?,S("vendorId"))?,c.load("m_drivers_attackshark_hid",super::m_drivers_attackshark_hid::init,"VID_1D57")?))){c.method(c.load("m_drivers_attackshark_hid",super::m_drivers_attackshark_hid::init,"X11_FAMILY_NAMES")?,S("get"),&[c.get(c.get(this,S("device"))?,S("productId"))?])?}else{U}});
if c.truth(v_generic_133.get()){return Ok(v_generic_133.get());}
store(&v_name_134,'v_opt_135: {{let recv=c.get(c.get(this,S("device"))?,S("productName"))?;if recv.nil(){break 'v_opt_135 U;}c.method(recv,S("trim"),&[])?}});
if c.truth(B(!c.truth(v_name_134.get()))){return Ok(S("Attack Shark"));}
return Ok({if c.truth(c.method(c.pattern("^attack\\s*shark","i"),S("test"),&[v_name_134.get()])?){v_name_134.get()}else{c.concat(&[S("Attack Shark "),v_name_134.get(),S("")])}});
}
Ok(U)
}
// AttackSharkHidClient_deviceBrand @ 746
fn v_AttackSharkHidClient_deviceBrand_136(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok({let left='v_opt_137: {c.get({let optional=c.get(this,S("receiverModel"))?;if optional.nil(){break 'v_opt_137 U;}optional},S("brand"))?};if left.nil(){S("Attack Shark")}else{left}});
}
Ok(U)
}
// AttackSharkHidClient_isWireless @ 749
fn v_AttackSharkHidClient_isWireless_138(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

if c.truth({let left=B(c.eq(c.get(c.get(this,S("device"))?,S("vendorId"))?,c.load("m_drivers_attackshark_hid",super::m_drivers_attackshark_hid::init,"VID_1D57")?));if c.truth(left){c.method(c.load("m_drivers_attackshark_hid",super::m_drivers_attackshark_hid::init,"X11_FAMILY_PIDS")?,S("has"),&[c.get(c.get(this,S("device"))?,S("productId"))?])?}else{left}}){{

return Ok(B(c.eq(c.get(c.get(this,S("device"))?,S("productId"))?,c.load("m_drivers_attackshark_hid",super::m_drivers_attackshark_hid::init,"X11_WIRELESS_PID")?)));
}}
return Ok(c.method(c.pattern("receiver|dongle|wireless|2\\.4g","i"),S("test"),&[{let left=c.get(c.get(this,S("device"))?,S("productName"))?;if !c.truth(left){S("")}else{left}}])?);
}
Ok(U)
}
// callback @ 761
fn v_callback_142(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_hz_143=Cell::new(U);
let v_v_144=arg(args,0);store(&v_hz_143,c.get(v_v_144,D(1.0))?);
Ok(v_hz_143.get())
}
// callback @ 767
fn v_callback_146(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_hz_147=Cell::new(U);
let v_v_148=arg(args,0);store(&v_hz_147,c.get(v_v_148,D(1.0))?);
Ok(v_hz_147.get())
}
// AttackSharkHidClient_getSupportedPollingRates @ 755
fn v_AttackSharkHidClient_getSupportedPollingRates_139(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

if c.truth(c.get(this,S("paw3395Active"))?){return Ok(c.list(&{let mut v_v_140=Vec::new();v_v_140.extend(c.items(c.load("m_compx_paw3395_config",super::m_compx_paw3395_config::init,"PAW3395_POLLING_RATES_WIRED")?)?);v_v_140}));}
if c.truth(c.get(this,S("x3Active"))?){return Ok(c.list(&{let mut v_v_141=Vec::new();v_v_141.extend(c.items(c.load("m_drivers_attackshark_hid",super::m_drivers_attackshark_hid::init,"X3_POLLING_RATES")?)?);v_v_141}));}
if c.truth(B(c.eq(c.get(this,S("family"))?,S("1d57")))){return Ok(c.method(c.load("m_drivers_attackshark_hid",super::m_drivers_attackshark_hid::init,"POLLING_RATES_1D57")?,S("map"),&[c.func(v_callback_142,false,Some(this),&[])])?);}
if c.truth(B(c.eq(c.get(this,S("family"))?,S("25a7")))){return Ok(c.list(&{let mut v_v_145=Vec::new();v_v_145.extend(c.items(c.method(c.load("m_drivers_attackshark_hid",super::m_drivers_attackshark_hid::init,"POLLING_CODES_25A7")?,S("keys"),&[])?)?);v_v_145}));}
if c.truth({let left=B(c.eq(c.get(this,S("family"))?,S("1d57-x11")));if c.truth(left){c.get(this,S("x11ConfigReachable"))?}else{left}}){return Ok(c.method(c.load("m_drivers_attackshark_hid",super::m_drivers_attackshark_hid::init,"POLLING_RATES_1D57")?,S("map"),&[c.func(v_callback_146,false,Some(this),&[])])?);}
return Ok(c.list(&[]));
}
Ok(U)
}
// callback @ 777
fn v_callback_151(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v___152=Cell::new(U);
let v_i_153=Cell::new(U);
store(&v___152,arg(args,0));
store(&v_i_153,arg(args,1));
Ok(c.add(c.load("m_compx_x3_config",super::m_compx_x3_config::init,"X3_DPI_MIN")?,D(c.num(v_i_153.get())*c.num(c.load("m_compx_x3_config",super::m_compx_x3_config::init,"X3_DPI_STEP")?))))
}
// AttackSharkHidClient_getDpiOptions @ 770
fn v_AttackSharkHidClient_getDpiOptions_149(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

if c.truth(c.get(this,S("paw3395Active"))?){return Ok(c.list(&{let mut v_v_150=Vec::new();v_v_150.extend(c.items(c.load("m_compx_paw3395_config",super::m_compx_paw3395_config::init,"PAW3395_DPI_VALUES")?)?);v_v_150}));}
if c.truth(c.get(this,S("x3Active"))?){{

return Ok(c.method(c.global("Array"),S("from"),&[c.obj(&[(S("length"),c.add(D(c.num(D(c.num(c.load("m_compx_x3_config",super::m_compx_x3_config::init,"X3_DPI_MAX")?)-c.num(c.load("m_compx_x3_config",super::m_compx_x3_config::init,"X3_DPI_MIN")?)))/c.num(c.load("m_compx_x3_config",super::m_compx_x3_config::init,"X3_DPI_STEP")?)),D(1.0)))]),c.func(v_callback_151,false,Some(this),&[])])?);
}}
if c.truth(B(c.eq(c.get(this,S("family"))?,S("25a7")))){{

return Ok(c.list(&[D(400.0),D(800.0),D(1200.0),D(1600.0),D(2400.0),D(3200.0),D(6400.0),D(12000.0),D(26000.0)]));
}}
if c.truth(c.get(this,S("x11DpiSupported"))?){return Ok(c.list(&{let mut v_v_154=Vec::new();v_v_154.extend(c.items(c.load("m_compx_x11_dpi",super::m_compx_x11_dpi::init,"X11_DPI_VALUES")?)?);v_v_154}));}
return Ok(c.list(&[]));
}
Ok(U)
}
// AttackSharkHidClient_readX11Configuration @ 788
fn v_AttackSharkHidClient_readX11Configuration_155(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

let _=c.wait(c.method(this,S("open"),&[])?)?;
if c.truth({let left={let left=B(!c.truth(c.get(this,S("x11ReadBack"))?));if c.truth(left){B(c.eq(c.get(this,S("family"))?,S("1d57-x11")))}else{left}};if c.truth(left){c.method(this,S("isWireless"),&[])?}else{left}}){{

let _=c.wait(c.method(this,S("waitForX11Battery"),&[c.call(c.load("m_drivers_attackshark_hid",super::m_drivers_attackshark_hid::init,"x11RuntimeFor")?,U,&[c.get(c.get(this,S("device"))?,S("productId"))?])?])?)?;
}}
if c.truth(B(!c.truth(c.get(this,S("x11ReadBack"))?))){return Err(c.new_(c.global("Error"),&[S("Wake the X11 to load its settings.")])?);}
return Ok(c.method(this,S("readStatus"),&[B(true)])?);
}
Ok(U)
}
// AttackSharkHidClient_serializeX11Settings @ 797
fn v_AttackSharkHidClient_serializeX11Settings_156(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_dpi_157=Cell::new(U);
let v_runtime_158=Cell::new(U);
if c.truth({let left={let left=B(!c.truth(c.get(this,S("x11ReadBack"))?));if !c.truth(left){B(!c.truth(c.get(this,S("x11LastPower"))?))}else{left}};if !c.truth(left){B(!c.truth(c.get(this,S("x11LastButtons"))?))}else{left}}){return Ok(Null);}
store(&v_dpi_157,c.get(c.call(c.load("m_drivers_attackshark_hid",super::m_drivers_attackshark_hid::init,"x11DpiStateFor")?,U,&[c.get(c.get(this,S("device"))?,S("productId"))?])?,S("base"))?);
if c.truth(B(!c.truth(v_dpi_157.get()))){return Ok(Null);}
store(&v_runtime_158,c.call(c.load("m_drivers_attackshark_hid",super::m_drivers_attackshark_hid::init,"x11RuntimeFor")?,U,&[c.get(c.get(this,S("device"))?,S("productId"))?])?);
return Ok(c.method(c.global("JSON"),S("stringify"),&[c.obj(&[(S("dpi"),c.method(c.global("Array"),S("from"),&[v_dpi_157.get()])?),
(S("power"),c.method(c.global("Array"),S("from"),&[c.get(c.get(this,S("x11LastPower"))?,S("base"))?])?),
(S("buttons"),c.method(c.global("Array"),S("from"),&[c.call(c.load("m_compx_x11_config",super::m_compx_x11_config::init,"buildX11ButtonReport")?,U,&[c.get(this,S("x11LastButtons"))?])?])?),
(S("polling"),{if c.truth(c.get(v_runtime_158.get(),S("pollingRateKnown"))?){c.get(v_runtime_158.get(),S("pollingRateHz"))?}else{D(0.0)}}),
(S("firmware"),c.get(v_runtime_158.get(),S("firmwareVersion"))?)])])?);
}
Ok(U)
}
// AttackSharkHidClient_restoreX11Settings @ 810
fn v_AttackSharkHidClient_restoreX11Settings_159(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_snapshot_160=Cell::new(U);
store(&v_snapshot_160,arg(args,0));
{

if c.truth({let left={let left=B(!c.truth(c.get(this,S("x11ReadBack"))?));if !c.truth(left){c.get(this,S("x11LastPower"))?}else{left}};if !c.truth(left){c.get(this,S("x11LastButtons"))?}else{left}}){return Ok(B(false));}
{let result=match (||->Result<Flow,V>{{
let v_dpi_161=Cell::new(U);
let v_power_162=Cell::new(U);
let v_buttons_163=Cell::new(U);
let v_polling_164=Cell::new(U);
let v_firmware_165=Cell::new(U);
let v_rawDpi_166=Cell::new(U);
let v_rawPower_167=Cell::new(U);
let v_rawButtons_168=Cell::new(U);
let v_state_169=Cell::new(U);
let v_runtime_170=Cell::new(U);
let v_v_171=c.method(c.global("JSON"),S("parse"),&[v_snapshot_160.get()])?;store(&v_dpi_161,c.get(v_v_171,S("dpi"))?);store(&v_power_162,c.get(v_v_171,S("power"))?);store(&v_buttons_163,c.get(v_v_171,S("buttons"))?);store(&v_polling_164,c.get(v_v_171,S("polling"))?);store(&v_firmware_165,c.get(v_v_171,S("firmware"))?);
store(&v_rawDpi_166,c.call(c.load("m_compx_x11_dpi",super::m_compx_x11_dpi::init,"decodeX11DpiReport")?,U,&[c.method(c.global("Uint8Array"),S("from"),&[v_dpi_161.get()])?])?);
store(&v_rawPower_167,c.call(c.load("m_compx_x11_config",super::m_compx_x11_config::init,"decodeX11PowerReport")?,U,&[c.method(c.global("Uint8Array"),S("from"),&[v_power_162.get()])?])?);
store(&v_rawButtons_168,c.call(c.load("m_compx_x11_config",super::m_compx_x11_config::init,"decodeX11ButtonReport")?,U,&[c.method(c.global("Uint8Array"),S("from"),&[v_buttons_163.get()])?])?);
if c.truth({let left={let left=B(!c.truth(v_rawDpi_166.get()));if !c.truth(left){B(!c.truth(v_rawPower_167.get()))}else{left}};if !c.truth(left){B(!c.truth(v_rawButtons_168.get()))}else{left}}){return Ok(Flow::Return(B(false)));}
store(&v_state_169,c.call(c.load("m_drivers_attackshark_hid",super::m_drivers_attackshark_hid::init,"x11DpiStateFor")?,U,&[c.get(c.get(this,S("device"))?,S("productId"))?])?);
if c.truth(B(!c.truth(c.get(v_state_169.get(),S("base"))?))){let _=c.method(c.global("Object"),S("assign"),&[v_state_169.get(),v_rawDpi_166.get()])?;}
let _={let obj=this;let key=S("x11LastPower");c.set(obj,key,v_rawPower_167.get())?};
let _={let obj=this;let key=S("x11LastButtons");c.set(obj,key,v_rawButtons_168.get())?};
store(&v_runtime_170,c.call(c.load("m_drivers_attackshark_hid",super::m_drivers_attackshark_hid::init,"x11RuntimeFor")?,U,&[c.get(c.get(this,S("device"))?,S("productId"))?])?);
let _={let obj=v_runtime_170.get();let key=S("readBackWorks");c.set(obj,key,B(true))?};
if c.truth({let left=c.method(c.list(&[D(125.0),D(250.0),D(500.0),D(1000.0)]),S("includes"),&[v_polling_164.get()])?;if c.truth(left){B(!c.truth(c.get(v_runtime_170.get(),S("pollingRateKnown"))?))}else{left}}){{

let _={let obj=v_runtime_170.get();let key=S("pollingRateHz");c.set(obj,key,v_polling_164.get())?};
let _={let obj=v_runtime_170.get();let key=S("pollingRateKnown");c.set(obj,key,B(true))?};
}}
if c.truth({let left={let left=c.method(c.global("Number"),S("isInteger"),&[v_firmware_165.get()])?;if c.truth(left){B(c.cmp(v_firmware_165.get(),D(0.0))>0.0)}else{left}};if c.truth(left){B(c.cmp(v_firmware_165.get(),D(65535.0))<=0.0)}else{left}}){let _={let obj=v_runtime_170.get();let key=S("firmwareVersion");let old=c.get(obj,key)?;let new={let left=old;if left.nil(){v_firmware_165.get()}else{left}};c.set(obj,key,new)?;new};}
return Ok(Flow::Return(B(true)));
}Ok(Flow::Next)})(){Err(caught)=>(||->Result<Flow,V>{{

return Ok(Flow::Return(B(false)));
}Ok(Flow::Next)})(),other=>other};match result? {Flow::Next=>{},Flow::Return(v)=>{return Ok(v);},Flow::Break=>{unreachable!();},Flow::Continue=>{unreachable!();}}}
}
Ok(U)
}
// callback @ 846
fn v_callback_190(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_state_189=caps[0];


Ok({let left='v_opt_191: {c.get({let optional=c.get(c.val(v_state_189),S("battery"))?;if optional.nil(){break 'v_opt_191 U;}optional},S("at"))?};if left.nil(){D(0.0)}else{left}})
}
// callback @ 854
fn v_callback_192(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(D(0.0))
}
// callback @ 857
fn v_callback_194(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(Null)
}
// callback @ 879
fn v_callback_195(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_x11Runtime_179=caps[0];


{
let v_dpi_196=Cell::new(U);
store(&v_dpi_196,{let left=B(c.eq(c.get(c.get(this,S("device"))?,S("productId"))?,D(64085.0)));if !c.truth(left){c.wait(c.method(this,S("readX11DpiState"),&[B(true)])?)?}else{left}});
if c.truth({let left={let left={let left=B(!c.truth(v_dpi_196.get()));if !c.truth(left){B(!c.truth(c.wait(c.method(this,S("readX11Runtime"),&[c.val(v_x11Runtime_179)])?)?))}else{left}};if !c.truth(left){B(!c.truth(c.wait(c.method(this,S("readX11Power"),&[B(true)])?)?))}else{left}};if !c.truth(left){B(!c.truth(c.wait(c.method(this,S("readX11Buttons"),&[B(true)])?)?))}else{left}}){{

return Err(c.new_(c.global("Error"),&[S("The X11 stopped replying. Wake it and use Load X11 settings to try again.")])?);
}}
}
Ok(U)
}
// callback @ 934
fn v_callback_202(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_collection_203=Cell::new(U);
store(&v_collection_203,arg(args,0));
Ok(c.call(c.load("m_drivers_attackshark_hid",super::m_drivers_attackshark_hid::init,"declaresInputReport")?,U,&[v_collection_203.get(),c.load("m_drivers_attackshark_hid",super::m_drivers_attackshark_hid::init,"BATTERY_REPORT_ID")?])?)
}
// callback @ 936
fn v_callback_204(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_collection_205=Cell::new(U);
store(&v_collection_205,arg(args,0));
Ok(B(c.eq(c.get(v_collection_205.get(),S("usagePage"))?,c.load("m_drivers_attackshark_hid",super::m_drivers_attackshark_hid::init,"X11_BATTERY_USAGE_PAGE")?)))
}
// callback @ 957
fn v_callback_207(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_dpiState_182=caps[0];
let v_index_208=Cell::new(U);
store(&v_index_208,arg(args,0));
Ok(c.get(c.get(c.val(v_dpiState_182),S("stages"))?,v_index_208.get())?)
}
// callback @ 959
fn v_callback_209(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_dpiState_182=caps[0];
let v_index_210=Cell::new(U);
store(&v_index_210,arg(args,0));
{
let v_offset_211=Cell::new(U);
store(&v_offset_211,c.add(D(25.0),D(c.num(v_index_210.get())*c.num(D(3.0)))));
return Ok(c.call(c.load("m_drivers_attackshark_hid",super::m_drivers_attackshark_hid::init,"rgbToHex")?,U,&[c.list(&[c.get(c.get(c.val(v_dpiState_182),S("base"))?,v_offset_211.get())?,c.get(c.get(c.val(v_dpiState_182),S("base"))?,c.add(v_offset_211.get(),D(1.0)))?,c.get(c.get(c.val(v_dpiState_182),S("base"))?,c.add(v_offset_211.get(),D(2.0)))?])])?);
}
Ok(U)
}
// callback @ 974
fn v_callback_212(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_buttons_184=caps[0];
let v_name_213=Cell::new(U);
let v_slot_214=Cell::new(U);
let v_v_215=arg(args,0);store(&v_name_213,c.get(v_v_215,D(0.0))?);store(&v_slot_214,c.get(v_v_215,D(1.0))?);
Ok(c.list(&[v_name_213.get(),{if c.truth(c.val(v_buttons_184)){c.call(c.load("m_drivers_attackshark_hid",super::m_drivers_attackshark_hid::init,"x11ActionLabel")?,U,&[c.get(c.val(v_buttons_184),v_slot_214.get())?])?}else{S("Unknown")}}]))
}
// AttackSharkHidClient_readStatus @ 840
fn v_AttackSharkHidClient_readStatus_172(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_readX11Configuration_173=Cell::new(U);
let v_v_174=arg(args,0);store(&v_readX11Configuration_173,if v_v_174.undef(){B(false)}else{v_v_174});
{
let v_paw3395Session_175=Cell::new(U);
let v_pollingRateHz_176=Cell::new(U);
let v_dpi_177=Cell::new(U);
let v_firmware_178=Cell::new(U);
let v_x11Runtime_179=c.slot(U);
let v_confirmedX11_180=Cell::new(U);
let v_cachedDpi_181=Cell::new(U);
let v_dpiState_182=c.slot(U);
let v_power_183=Cell::new(U);
let v_buttons_184=c.slot(U);
let v_x11Processing_185=Cell::new(U);
let v_enabledStages_186=Cell::new(U);
let v_batteryPercent_187=Cell::new(U);
let v_batteryCharging_188=Cell::new(U);
store(&v_paw3395Session_175,c.get(this,S("paw3395SessionId"))?);
let _=c.wait(c.method(this,S("open"),&[])?)?;
if c.truth(c.get(this,S("x3Active"))?){{
let v_state_189=c.slot(U);
c.assign(v_state_189,c.call(c.load("m_drivers_attackshark_hid",super::m_drivers_attackshark_hid::init,"x3StateFor")?,U,&[c.get(c.get(this,S("device"))?,S("productId"))?])?);
if c.truth({let left={let left=c.method(this,S("isWireless"),&[])?;if c.truth(left){B(c.eq(c.get(this,S("lastStatus"))?,Null))}else{left}};if c.truth(left){c.get(c.val(v_state_189),S("battery"))?}else{left}}){{

let _=c.wait(c.method(this,S("waitForFreshBattery"),&[c.func(v_callback_190,false,Some(this),&[v_state_189])])?)?;
}}
return Ok(c.method(this,S("readX3Status"),&[])?);
}}
store(&v_pollingRateHz_176,D(0.0));
store(&v_dpi_177,D(0.0));
store(&v_firmware_178,c.list(&[]));
if c.truth(B(c.eq(c.get(this,S("family"))?,S("1d57")))){{

let _={store(&v_pollingRateHz_176,c.wait(c.method(c.method(this,S("read1d57PollingRate"),&[])?,S("catch"),&[c.func(v_callback_192,false,Some(this),&[])])?)?)};
}}
if c.truth(B(c.eq(c.get(this,S("family"))?,S("25a7")))){{
let v_result_193=Cell::new(U);
store(&v_result_193,c.wait(c.method(c.method(this,S("read25a7Status"),&[])?,S("catch"),&[c.func(v_callback_194,false,Some(this),&[])])?)?);
if c.truth(v_result_193.get()){{

let _={store(&v_pollingRateHz_176,c.get(v_result_193.get(),S("pollingRateHz"))?)};
let _={store(&v_dpi_177,c.get(v_result_193.get(),S("dpi"))?)};
let _={store(&v_firmware_178,c.get(v_result_193.get(),S("firmware"))?)};
}}
}}
if c.truth({let left={let left=B(c.eq(c.get(this,S("family"))?,S("1d57-x11")));if c.truth(left){c.method(this,S("isWireless"),&[])?}else{left}};if c.truth(left){B(c.eq(c.get(this,S("lastStatus"))?,Null))}else{left}}){{

let _=c.wait(c.method(this,S("waitForX11Battery"),&[c.call(c.load("m_drivers_attackshark_hid",super::m_drivers_attackshark_hid::init,"x11RuntimeFor")?,U,&[c.get(c.get(this,S("device"))?,S("productId"))?])?])?)?;
}}
if c.truth(c.get(this,S("paw3395Active"))?){return Ok(c.method(this,S("readPaw3395Status"),&[v_paw3395Session_175.get()])?);}
c.assign(v_x11Runtime_179,{if c.truth({let left=B(c.eq(c.get(this,S("family"))?,S("1d57-x11")));if c.truth(left){c.get(this,S("x11ConfigReachable"))?}else{left}}){c.call(c.load("m_drivers_attackshark_hid",super::m_drivers_attackshark_hid::init,"x11RuntimeFor")?,U,&[c.get(c.get(this,S("device"))?,S("productId"))?])?}else{Null}});
store(&v_confirmedX11_180,c.get(this,S("x11ReadBack"))?);
if c.truth({let left={let left=v_confirmedX11_180.get();if c.truth(left){v_readX11Configuration_173.get()}else{left}};if c.truth(left){c.val(v_x11Runtime_179)}else{left}}){{

let _=c.wait(c.method(this,S("exclusive"),&[c.func(v_callback_195,true,Some(this),&[v_x11Runtime_179])])?)?;
}}
store(&v_cachedDpi_181,{if c.truth(c.get(this,S("x11DpiSupported"))?){c.call(c.load("m_drivers_attackshark_hid",super::m_drivers_attackshark_hid::init,"x11DpiStateFor")?,U,&[c.get(c.get(this,S("device"))?,S("productId"))?])?}else{Null}});
c.assign(v_dpiState_182,{if c.truth({let left=v_confirmedX11_180.get();if c.truth(left){B(!c.truth('v_opt_197: {c.get({let optional=v_cachedDpi_181.get();if optional.nil(){break 'v_opt_197 U;}optional},S("base"))?}))}else{left}}){Null}else{v_cachedDpi_181.get()}});
if c.truth(c.val(v_dpiState_182)){{

let _={store(&v_dpi_177,{let left=c.get(c.get(c.val(v_dpiState_182),S("stages"))?,D(c.num(c.get(c.val(v_dpiState_182),S("activeStage"))?)-c.num(D(1.0))))?;if left.nil(){D(0.0)}else{left}})};
}}
if c.truth(c.val(v_x11Runtime_179)){{

let _={store(&v_pollingRateHz_176,{if c.truth({let left=B(!c.truth(v_confirmedX11_180.get()));if !c.truth(left){c.get(c.val(v_x11Runtime_179),S("pollingRateKnown"))?}else{left}}){c.get(c.val(v_x11Runtime_179),S("pollingRateHz"))?}else{D(0.0)}})};
if c.truth(B(!c.eq(c.get(c.val(v_x11Runtime_179),S("firmwareVersion"))?,Null))){{
let v_version_198=Cell::new(U);
store(&v_version_198,c.get(c.val(v_x11Runtime_179),S("firmwareVersion"))?);
let _={store(&v_firmware_178,c.list(&[c.concat(&[S("Firmware "),D((c.int(v_version_198.get())>>(c.int(D(8.0))&31))as f64),S("."),c.method(c.method(D((c.int(v_version_198.get())&c.int(D(255.0)))as f64),S("toString"),&[D(16.0)])?,S("padStart"),&[D(2.0),S("0")])?,S("")])]))};
}}
}}
store(&v_power_183,{if c.truth(v_confirmedX11_180.get()){c.get(this,S("x11LastPower"))?}else{Null}});
c.assign(v_buttons_184,{if c.truth(v_confirmedX11_180.get()){c.get(this,S("x11LastButtons"))?}else{Null}});
store(&v_x11Processing_185,{let left=B(c.eq(c.get(this,S("receiverModelId"))?,c.load("m_drivers_attackshark_hid",super::m_drivers_attackshark_hid::init,"X11_MODEL_ID")?));if c.truth(left){B(!c.eq('v_opt_199: {c.get({let optional=c.val(v_dpiState_182);if optional.nil(){break 'v_opt_199 U;}optional},S("base"))?},U))}else{left}});
store(&v_enabledStages_186,{if c.truth(c.val(v_dpiState_182)){c.call(c.load("m_drivers_attackshark_hid",super::m_drivers_attackshark_hid::init,"x11EnabledStages")?,U,&[c.val(v_dpiState_182)])?}else{c.list(&[])}});
store(&v_batteryPercent_187,{if c.truth(c.val(v_x11Runtime_179)){c.call(c.load("m_drivers_attackshark_hid",super::m_drivers_attackshark_hid::init,"freshBattery")?,U,&[c.get(c.val(v_x11Runtime_179),S("batteryPercent"))?,c.get(c.val(v_x11Runtime_179),S("batteryAt"))?])?}else{c.call(c.load("m_drivers_attackshark_hid",super::m_drivers_attackshark_hid::init,"freshBattery")?,U,&[c.get(this,S("batteryPercent"))?,c.get(this,S("batteryAt"))?])?}});
store(&v_batteryCharging_188,{if c.truth(c.val(v_x11Runtime_179)){c.get(c.val(v_x11Runtime_179),S("batteryCharging"))?}else{c.get(this,S("batteryCharging"))?}});
return Ok({let obj=this;let key=S("lastStatus");c.set(obj,key,{let v_obj_200=c.obj(&[]);c.set(v_obj_200,S("brand"),c.method(this,S("deviceBrand"),&[])?)?;
c.set(v_obj_200,S("name"),c.method(this,S("displayName"),&[])?)?;
c.set(v_obj_200,S("ui"),{let v_obj_201=c.obj(&[]);c.set(v_obj_201,S("family"),S("attackshark"))?;
c.set(v_obj_201,S("settingsReady"),{let left={let left=B(c.eq(c.get(this,S("family"))?,S("1d57")));if !c.truth(left){B(c.eq(c.get(this,S("family"))?,S("25a7")))}else{left}};if !c.truth(left){{let left=B(c.eq(c.get(this,S("family"))?,S("1d57-x11")));if c.truth(left){c.get(this,S("x11ConfigReachable"))?}else{left}}}else{left}})?;
c.set(v_obj_201,S("hideUnsupportedPollingRates"),B(true))?;
c.set(v_obj_201,S("hideProcessingCard"),B(!c.truth(v_x11Processing_185.get())))?;
c.set(v_obj_201,S("showAdvancedSection"),{let left=v_x11Processing_185.get();if !c.truth(left){B(!c.eq(v_power_183.get(),Null))}else{left}})?;
c.set(v_obj_201,S("hideSleepCard"),B(c.eq(v_power_183.get(),Null)))?;
c.set(v_obj_201,S("hideAdvancedLighting"),B(!c.eq(v_power_183.get(),Null)))?;
c.set(v_obj_201,S("x11MacroBindings"),c.get(this,S("x11ReadBack"))?)?;
c.set(v_obj_201,S("x11ConfigurationAvailable"),v_confirmedX11_180.get())?;
c.set(v_obj_201,S("x11AutoReadReady"),{let left=v_confirmedX11_180.get();if c.truth(left){{let left=B(!c.truth(c.method(this,S("isWireless"),&[])?));if !c.truth(left){{let left=B(!c.eq(c.get(this,S("x11ActivityAt"))?,Null));if c.truth(left){B(c.cmp(D(c.num(c.method(c.global("Date"),S("now"),&[])?)-c.num(c.get(this,S("x11ActivityAt"))?)),c.load("m_drivers_attackshark_hid",super::m_drivers_attackshark_hid::init,"X11_BATTERY_TTL_MS")?)<0.0)}else{left}}}else{left}}}else{left}})?;
c.set(v_obj_201,S("forceShowBattery"),{let left={let left=B(c.eq(c.get(this,S("family"))?,S("1d57-x11")));if c.truth(left){c.method(this,S("isWireless"),&[])?}else{left}};if c.truth(left){{let left={let left=c.get(this,S("nativeConfig"))?;if !c.truth(left){c.method(c.get(c.get(this,S("device"))?,S("collections"))?,S("some"),&[c.func(v_callback_202,false,Some(this),&[])])?}else{left}};if !c.truth(left){{let left=c.get(this,S("x11RebuiltConfig"))?;if c.truth(left){c.method(c.get(c.get(this,S("device"))?,S("collections"))?,S("some"),&[c.func(v_callback_204,false,Some(this),&[])])?}else{left}}}else{left}}}else{left}})?;
c.set(v_obj_201,S("statusNote"),{if c.truth({let left=B(c.eq(c.get(this,S("family"))?,S("1d57-x11")));if c.truth(left){B(!c.truth(c.get(this,S("x11ConfigReachable"))?))}else{left}}){S("Status only: this mouse's settings channel is not reachable from a browser and needs a native driver.")}else{U}})?;
c.copy(v_obj_201,{if c.truth(c.val(v_dpiState_182)){c.obj(&[(S("dpiStageEditor"),c.obj(&[(S("maxStages"),c.load("m_compx_x11_dpi",super::m_compx_x11_dpi::init,"X11_DPI_STAGE_COUNT")?),
(S("countEditable"),{let left=v_confirmedX11_180.get();if c.truth(left){c.method(this,S("isWireless"),&[])?}else{left}}),
(S("minDpi"),c.load("m_compx_x11_dpi",super::m_compx_x11_dpi::init,"X11_DPI_MIN")?),
(S("maxDpi"),c.load("m_compx_x11_dpi",super::m_compx_x11_dpi::init,"X11_DPI_MAX")?),
(S("stepDpi"),c.load("m_compx_x11_dpi",super::m_compx_x11_dpi::init,"X11_DPI_STEP")?)]))])}else{c.obj(&[])}})?;v_obj_201})?;
c.set(v_obj_200,S("batteryPercent"),v_batteryPercent_187.get())?;
c.set(v_obj_200,S("batteryState"),{if c.truth(B(!c.eq(v_batteryPercent_187.get(),Null))){{if c.truth(v_batteryCharging_188.get()){S("Charging")}else{S("Discharging")}}}else{S("Unknown")}})?;
c.set(v_obj_200,S("dpi"),v_dpi_177.get())?;
c.copy(v_obj_200,{if c.truth(c.val(v_dpiState_182)){{let v_obj_206=c.obj(&[]);c.set(v_obj_206,S("dpiStages"),c.method(v_enabledStages_186.get(),S("map"),&[c.func(v_callback_207,false,Some(this),&[v_dpiState_182])])?)?;
c.copy(v_obj_206,{if c.truth({let left=c.get(c.val(v_dpiState_182),S("base"))?;if c.truth(left){c.get(this,S("x11ReadBack"))?}else{left}}){c.obj(&[(S("dpiStageColors"),c.method(v_enabledStages_186.get(),S("map"),&[c.func(v_callback_209,false,Some(this),&[v_dpiState_182])])?)])}else{c.obj(&[])}})?;
c.set(v_obj_206,S("activeDpiStage"),c.method(c.global("Math"),S("max"),&[D(0.0),c.method(v_enabledStages_186.get(),S("indexOf"),&[D(c.num(c.get(c.val(v_dpiState_182),S("activeStage"))?)-c.num(D(1.0)))])?])?)?;
c.set(v_obj_206,S("angleSnapping"),c.get(c.val(v_dpiState_182),S("angleSnap"))?)?;
c.set(v_obj_206,S("rippleControl"),c.get(c.val(v_dpiState_182),S("rippleControl"))?)?;
c.copy(v_obj_206,{if c.truth({let left=c.get(c.val(v_dpiState_182),S("base"))?;if c.truth(left){c.get(this,S("x11ReadBack"))?}else{left}}){c.obj(&[(S("motionSync"),B(!c.eq(D((c.int(c.get(c.get(c.val(v_dpiState_182),S("base"))?,D(4.0))?)&c.int(D(16.0)))as f64),D(0.0))))])}else{c.obj(&[])}})?;v_obj_206}}else{c.obj(&[])}})?;
c.set(v_obj_200,S("pollingRateHz"),v_pollingRateHz_176.get())?;
c.copy(v_obj_200,{if c.truth(v_power_183.get()){c.obj(&[(S("sleepTimeout"),c.get(v_power_183.get(),S("sleepSeconds"))?),
(S("debounceMs"),c.get(v_power_183.get(),S("debounceMs"))?),
(S("deepSleepMinutes"),c.get(v_power_183.get(),S("deepSleepMinutes"))?),
(S("lighting"),c.method(this,S("x11Lighting"),&[v_power_183.get()])?)])}else{c.obj(&[])}})?;
c.copy(v_obj_200,{if c.truth(c.get(this,S("x11ReadBack"))?){c.obj(&[(S("buttonMappings"),c.method(c.global("Object"),S("fromEntries"),&[c.method(c.method(c.global("Object"),S("entries"),&[c.load("m_compx_x11_config",super::m_compx_x11_config::init,"X11_BUTTON_SLOTS")?])?,S("map"),&[c.func(v_callback_212,false,Some(this),&[v_buttons_184])])?])?),
(S("buttonOptions"),c.method(c.global("Object"),S("keys"),&[c.load("m_drivers_attackshark_hid",super::m_drivers_attackshark_hid::init,"X11_BUTTON_ACTIONS")?])?),
(S("defaultButtonMappings"),{let v_obj_216=c.obj(&[]);c.copy(v_obj_216,c.load("m_drivers_attackshark_hid",super::m_drivers_attackshark_hid::init,"X11_DEFAULT_BUTTONS")?)?;v_obj_216})])}else{c.obj(&[])}})?;
c.set(v_obj_200,S("supportedPollingRates"),c.method(this,S("getSupportedPollingRates"),&[])?)?;
c.set(v_obj_200,S("activeProfile"),Null)?;
c.set(v_obj_200,S("connectionType"),{if c.truth(c.method(this,S("isWireless"),&[])?){S("Wireless")}else{S("Wired")}})?;
c.set(v_obj_200,S("liftOffDistance"),Null)?;
c.set(v_obj_200,S("firmware"),v_firmware_178.get())?;v_obj_200})?});
}
Ok(U)
}
// callback @ 995
fn v_callback_220(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_session_219=caps[0];
let v_pollingRateHz_218=caps[1];


{
let v_state_221=Cell::new(U);
let v_report_222=Cell::new(U);
let _=c.method(this,S("assertPaw3395Session"),&[c.val(v_session_219)])?;
store(&v_state_221,c.method(this,S("paw3395WirelessState"),&[])?);
if c.truth(B(!c.truth(c.get(v_state_221.get(),S("pollingKnown"))?))){{
let v_live_223=Cell::new(U);
store(&v_live_223,c.wait(c.method(this,S("queryPaw3395Report"),&[c.load("m_drivers_attackshark_hid",super::m_drivers_attackshark_hid::init,"POLLING_REPORT_ID")?,D(1.0),c.load("m_compx_paw3395_config",super::m_compx_paw3395_config::init,"decodePaw3395PollingReport")?,U,c.val(v_session_219)])?)?);
let _=c.method(this,S("assertPaw3395Session"),&[c.val(v_session_219)])?;
if c.truth(B(!c.truth(v_live_223.get()))){{

return Err(c.new_(c.global("Error"),&[S("The mouse did not return its polling rate. Wake it and try again.")])?);
}}
let _={let obj=v_state_221.get();let key=S("pollingRateHz");c.set(obj,key,c.get(v_live_223.get(),S("wirelessHz"))?)?};
let _={let obj=v_state_221.get();let key=S("pollingRawByte");c.set(obj,key,c.get(v_live_223.get(),S("rawByte"))?)?};
let _={let obj=v_state_221.get();let key=S("pollingKnown");c.set(obj,key,B(true))?};
}}
store(&v_report_222,c.call(c.load("m_compx_paw3395_config",super::m_compx_paw3395_config::init,"buildPaw3395PollingReport")?,U,&[c.obj(&[(S("wirelessHz"),c.val(v_pollingRateHz_218)),
(S("baseRawByte"),c.get(v_state_221.get(),S("pollingRawByte"))?)])])?);
{let result=match (||->Result<Flow,V>{{

let _=c.wait(c.method(this,S("sendX11Confirmed"),&[v_report_222.get(),D(3.0),c.load("m_vortexseries_index",super::m_vortexseries_index::init,"VORTEXSERIES_IGNIX_F3_PRO_MODEL_ID")?,c.val(v_session_219)])?)?;
}Ok(Flow::Next)})(){Err(caught)=>(||->Result<Flow,V>{let v_error_224=Cell::new(U);store(&v_error_224,caught);{

if c.truth(B(c.eq(c.get(this,S("paw3395SessionId"))?,c.val(v_session_219)))){{

let _={let obj=v_state_221.get();let key=S("pollingKnown");c.set(obj,key,B(false))?};
let _={let obj=v_state_221.get();let key=S("loaded");c.set(obj,key,B(false))?};
let _={let obj=v_state_221.get();let key=S("needsReconcile");c.set(obj,key,B(true))?};
let _=c.method(this,S("commitPaw3395WriteEpoch"),&[v_state_221.get()])?;
}}
return Err(v_error_224.get());
}Ok(Flow::Next)})(),other=>other};match result? {Flow::Next=>{},Flow::Return(v)=>{return Ok(v);},Flow::Break=>{unreachable!();},Flow::Continue=>{unreachable!();}}}
let _=c.method(this,S("assertPaw3395Session"),&[c.val(v_session_219)])?;
let _={let obj=v_state_221.get();let key=S("pollingRateHz");c.set(obj,key,c.val(v_pollingRateHz_218))?};
let _={let obj=v_state_221.get();let key=S("pollingRawByte");c.set(obj,key,c.get(v_report_222.get(),D(3.0))?)?};
let _={let obj=v_state_221.get();let key=S("pollingKnown");c.set(obj,key,B(true))?};
let _=c.method(this,S("commitPaw3395WriteEpoch"),&[v_state_221.get(),S("polling")])?;
if c.truth(c.get(this,S("lastStatus"))?){let _=c.method(this,S("buildPaw3395Status"),&[])?;}
return Ok(c.val(v_pollingRateHz_218));
}
Ok(U)
}
// callback @ 1038
fn v_callback_225(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_pollingRateHz_218=caps[0];
let v_s_226=Cell::new(U);
store(&v_s_226,arg(args,0));
{

let _={let obj=v_s_226.get();let key=S("pollingHz");c.set(obj,key,c.val(v_pollingRateHz_218))?};
}
Ok(U)
}
// callback @ 1046
fn v_callback_229(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_pollingRateHz_218=caps[0];
let v_hz_230=Cell::new(U);
let v_v_231=arg(args,0);store(&v_hz_230,c.get(v_v_231,D(1.0))?);
Ok(B(c.eq(v_hz_230.get(),c.val(v_pollingRateHz_218))))
}
// callback @ 1049
fn v_callback_232(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_entry_227=caps[0];


Ok(c.method(this,S("write1d57PollingRate"),&[c.get(c.val(v_entry_227),D(0.0))?,c.get(this,S("x11ReadBack"))?])?)
}
// callback @ 1058
fn v_callback_236(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_pollingRateHz_218=caps[0];
let v_hz_237=Cell::new(U);
let v_v_238=arg(args,0);store(&v_hz_237,c.get(v_v_238,D(1.0))?);
Ok(B(c.eq(v_hz_237.get(),c.val(v_pollingRateHz_218))))
}
// AttackSharkHidClient_setPollingRate @ 987
fn v_AttackSharkHidClient_setPollingRate_217(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_pollingRateHz_218=c.slot(U);
c.assign(v_pollingRateHz_218,arg(args,0));
{

if c.truth(c.get(this,S("paw3395Active"))?){{
let v_session_219=c.slot(U);
c.assign(v_session_219,c.get(this,S("paw3395SessionId"))?);
if c.truth(B(!c.truth(c.method(c.load("m_compx_paw3395_config",super::m_compx_paw3395_config::init,"PAW3395_POLLING_RATES_WIRED")?,S("includes"),&[c.val(v_pollingRateHz_218)])?))){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("This mouse does not support "),c.val(v_pollingRateHz_218),S(" Hz.")])])?);
}}
let _=c.wait(c.method(this,S("open"),&[])?)?;
let _=c.method(this,S("assertPaw3395Session"),&[c.val(v_session_219)])?;
return Ok(c.method(this,S("exclusive"),&[c.func(v_callback_220,true,Some(this),&[v_session_219,v_pollingRateHz_218])])?);
}}
if c.truth(c.get(this,S("x3Active"))?){{

if c.truth(B(!c.truth(c.method(c.load("m_drivers_attackshark_hid",super::m_drivers_attackshark_hid::init,"X3_POLLING_RATES")?,S("includes"),&[c.val(v_pollingRateHz_218)])?))){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("This mouse does not support "),c.val(v_pollingRateHz_218),S(" Hz.")])])?);
}}
let _=c.wait(c.method(this,S("applyX3"),&[c.func(v_callback_225,false,Some(this),&[v_pollingRateHz_218])])?)?;
return Ok(c.val(v_pollingRateHz_218));
}}
if c.truth(B(c.eq(c.get(this,S("family"))?,S("1d57-x11")))){{
let v_entry_227=c.slot(U);
let v_runtime_228=Cell::new(U);
if c.truth(B(!c.truth(c.get(this,S("x11ConfigReachable"))?))){{

return Err(c.new_(c.global("Error"),&[c.add(S("This mouse's settings channel is not reachable from a browser; "),S("changing settings needs the OpenMouse Bridge or the desktop app."))])?);
}}
c.assign(v_entry_227,c.method(c.load("m_drivers_attackshark_hid",super::m_drivers_attackshark_hid::init,"POLLING_RATES_1D57")?,S("find"),&[c.func(v_callback_229,false,Some(this),&[v_pollingRateHz_218])])?);
if c.truth(B(!c.truth(c.val(v_entry_227)))){return Err(c.new_(c.global("Error"),&[c.concat(&[S("This mouse does not support "),c.val(v_pollingRateHz_218),S(" Hz.")])])?);}
let _=c.wait(c.method(this,S("exclusive"),&[c.func(v_callback_232,false,Some(this),&[v_entry_227])])?)?;
store(&v_runtime_228,c.call(c.load("m_drivers_attackshark_hid",super::m_drivers_attackshark_hid::init,"x11RuntimeFor")?,U,&[c.get(c.get(this,S("device"))?,S("productId"))?])?);
let _={let obj=v_runtime_228.get();let key=S("pollingRateHz");c.set(obj,key,c.val(v_pollingRateHz_218))?};
let _={let obj=v_runtime_228.get();let key=S("pollingRateKnown");c.set(obj,key,B(true))?};
if c.truth(c.get(this,S("lastStatus"))?){let _={let obj=this;let key=S("lastStatus");c.set(obj,key,{let v_obj_233=c.obj(&[]);c.copy(v_obj_233,c.get(this,S("lastStatus"))?)?;
c.set(v_obj_233,S("pollingRateHz"),c.val(v_pollingRateHz_218))?;v_obj_233})?};}
return Ok(c.val(v_pollingRateHz_218));
}}
if c.truth(B(c.eq(c.get(this,S("family"))?,S("1d57")))){{
let v_entry_234=Cell::new(U);
let v_confirmed_235=Cell::new(U);
store(&v_entry_234,c.method(c.load("m_drivers_attackshark_hid",super::m_drivers_attackshark_hid::init,"POLLING_RATES_1D57")?,S("find"),&[c.func(v_callback_236,false,Some(this),&[v_pollingRateHz_218])])?);
if c.truth(B(!c.truth(v_entry_234.get()))){return Err(c.new_(c.global("Error"),&[c.concat(&[S("This mouse does not support "),c.val(v_pollingRateHz_218),S(" Hz.")])])?);}
let _=c.wait(c.method(this,S("write1d57PollingRate"),&[c.get(v_entry_234.get(),D(0.0))?])?)?;
store(&v_confirmed_235,c.wait(c.method(this,S("read1d57PollingRate"),&[])?)?);
if c.truth(B(!c.eq(v_confirmed_235.get(),c.val(v_pollingRateHz_218)))){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("The mouse kept "),v_confirmed_235.get(),S(" Hz instead of "),c.val(v_pollingRateHz_218),S(" Hz.")])])?);
}}
if c.truth(c.get(this,S("lastStatus"))?){let _={let obj=this;let key=S("lastStatus");c.set(obj,key,{let v_obj_239=c.obj(&[]);c.copy(v_obj_239,c.get(this,S("lastStatus"))?)?;
c.set(v_obj_239,S("pollingRateHz"),v_confirmed_235.get())?;v_obj_239})?};}
return Ok(v_confirmed_235.get());
}}
if c.truth(B(c.eq(c.get(this,S("family"))?,S("25a7")))){{
let v_code_240=Cell::new(U);
store(&v_code_240,c.call(c.load("m_drivers_attackshark_hid",super::m_drivers_attackshark_hid::init,"pollingHzToCode25a7")?,U,&[c.val(v_pollingRateHz_218)])?);
if c.truth(B(c.eq(v_code_240.get(),U))){return Err(c.new_(c.global("Error"),&[c.concat(&[S("This mouse does not support "),c.val(v_pollingRateHz_218),S(" Hz.")])])?);}
let _=c.wait(c.method(this,S("write25a7PollingRate"),&[v_code_240.get()])?)?;
if c.truth(c.get(this,S("lastStatus"))?){let _={let obj=this;let key=S("lastStatus");c.set(obj,key,{let v_obj_241=c.obj(&[]);c.copy(v_obj_241,c.get(this,S("lastStatus"))?)?;
c.set(v_obj_241,S("pollingRateHz"),c.val(v_pollingRateHz_218))?;v_obj_241})?};}
return Ok(c.val(v_pollingRateHz_218));
}}
return Err(c.new_(c.global("Error"),&[S("Polling rate control is not yet implemented for this Attack Shark model.")])?);
}
Ok(U)
}
// AttackSharkHidClient_requireX11Dpi @ 1083
fn v_AttackSharkHidClient_requireX11Dpi_242(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

if c.truth(B(!c.truth(c.get(this,S("x11DpiSupported"))?))){{

return Err(c.new_(c.global("Error"),&[{if c.truth(B(c.eq(c.get(this,S("family"))?,S("1d57-x11")))){c.add(S("This mouse's settings channel is not reachable from a browser; "),S("changing DPI needs the OpenMouse Bridge or the desktop app."))}else{S("DPI control is not yet implemented for this Attack Shark model.")}}])?);
}}
}
Ok(U)
}
// AttackSharkHidClient_writeX11Dpi @ 1096
fn v_AttackSharkHidClient_writeX11Dpi_243(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_session_244=Cell::new(U);
let v_state_245=Cell::new(U);
let v_report_246=Cell::new(U);
store(&v_session_244,{let left=c.get(this,S("x11EditSession"))?;if left.nil(){c.get(this,S("paw3395SessionId"))?}else{left}});
let _=c.method(this,S("assertPaw3395Session"),&[v_session_244.get()])?;
store(&v_state_245,c.call(c.load("m_drivers_attackshark_hid",super::m_drivers_attackshark_hid::init,"x11DpiStateFor")?,U,&[c.get(c.get(this,S("device"))?,S("productId"))?])?);
store(&v_report_246,c.call(c.load("m_compx_x11_dpi",super::m_compx_x11_dpi::init,"buildX11DpiReport")?,U,&[c.obj(&[(S("stages"),c.get(v_state_245.get(),S("stages"))?),
(S("activeStage"),c.get(v_state_245.get(),S("activeStage"))?),
(S("angleSnap"),c.get(v_state_245.get(),S("angleSnap"))?),
(S("rippleControl"),c.get(v_state_245.get(),S("rippleControl"))?),
(S("motionSync"),c.get(v_state_245.get(),S("motionSync"))?),
(S("wired"),c.method(this,S("x11UsesShortDpiReport"),&[])?),
(S("enabledMask"),c.get(v_state_245.get(),S("enabledMask"))?),
(S("base"),c.get(v_state_245.get(),S("base"))?)])])?);
if c.truth(c.get(this,S("x11ReadBack"))?){let _=c.wait(c.method(this,S("sendX11Confirmed"),&[v_report_246.get(),U,U,v_session_244.get()])?)?;}else{let _=c.wait(c.method(this,S("sendConfigReport"),&[c.load("m_compx_x11_dpi",super::m_compx_x11_dpi::init,"X11_DPI_REPORT_ID")?,c.method(v_report_246.get(),S("subarray"),&[D(1.0)])?,U,U,v_session_244.get()])?)?;}
let _={let obj=v_state_245.get();let key=S("base");c.set(obj,key,c.method(v_report_246.get(),S("slice"),&[])?)?};
let _=c.wait(c.method(this,S("delay"),&[c.load("m_drivers_attackshark_hid",super::m_drivers_attackshark_hid::init,"CMD_DELAY_MS")?])?)?;
}
Ok(U)
}
// AttackSharkHidClient_x11UsesShortDpiReport @ 1124
fn v_AttackSharkHidClient_x11UsesShortDpiReport_247(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_declared_248=Cell::new(U);
store(&v_declared_248,c.call(c.load("m_drivers_attackshark_hid",super::m_drivers_attackshark_hid::init,"x11ConfigReportBytes")?,U,&[c.get(this,S("device"))?])?);
if c.truth(B(c.eq(v_declared_248.get(),D(51.0)))){return Ok(B(true));}
if c.truth(B(c.eq(v_declared_248.get(),D(55.0)))){return Ok(B(false));}
if c.truth({let left=c.get(this,S("x11RebuiltConfig"))?;if c.truth(left){B(c.eq(c.get(this,S("receiverModelId"))?,c.load("m_delux_index",super::m_delux_index::init,"DELUX_M600_PRO_MODEL_ID")?))}else{left}}){return Ok(B(true));}
return Ok(B(c.eq(c.get(c.get(this,S("device"))?,S("productId"))?,D(64085.0))));
}
Ok(U)
}
// AttackSharkHidClient_readX11DpiState @ 1140
fn v_AttackSharkHidClient_readX11DpiState_249(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_scan_250=Cell::new(U);
let v_v_251=arg(args,0);store(&v_scan_250,if v_v_251.undef(){B(false)}else{v_v_251});
{
let v_state_252=Cell::new(U);
if c.truth(B(c.eq(c.get(c.get(this,S("device"))?,S("productId"))?,D(64085.0)))){return Ok(B(false));}
store(&v_state_252,c.call(c.load("m_drivers_attackshark_hid",super::m_drivers_attackshark_hid::init,"x11DpiStateFor")?,U,&[c.get(c.get(this,S("device"))?,S("productId"))?])?);
{let result=match (||->Result<Flow,V>{{
let v_bytes_253=Cell::new(U);
let v_decoded_254=Cell::new(U);
store(&v_bytes_253,c.wait(c.method(this,S("queryX11Report"),&[c.load("m_compx_x11_dpi",super::m_compx_x11_dpi::init,"X11_DPI_REPORT_ID")?,U,v_scan_250.get()])?)?);
store(&v_decoded_254,{let left=v_bytes_253.get();if c.truth(left){c.call(c.load("m_compx_x11_dpi",super::m_compx_x11_dpi::init,"decodeX11DpiReport")?,U,&[v_bytes_253.get()])?}else{left}});
if c.truth(B(!c.truth(v_decoded_254.get()))){return Ok(Flow::Return(B(false)));}
let _={let obj=v_state_252.get();let key=S("stages");c.set(obj,key,c.list(&{let mut v_v_255=Vec::new();v_v_255.extend(c.items(c.get(v_decoded_254.get(),S("stages"))?)?);v_v_255}))?};
let _={let obj=v_state_252.get();let key=S("activeStage");c.set(obj,key,c.get(v_decoded_254.get(),S("activeStage"))?)?};
let _={let obj=v_state_252.get();let key=S("angleSnap");c.set(obj,key,c.get(v_decoded_254.get(),S("angleSnap"))?)?};
let _={let obj=v_state_252.get();let key=S("rippleControl");c.set(obj,key,c.get(v_decoded_254.get(),S("rippleControl"))?)?};
let _={let obj=v_state_252.get();let key=S("motionSync");c.set(obj,key,c.get(v_decoded_254.get(),S("motionSync"))?)?};
let _={let obj=v_state_252.get();let key=S("enabledMask");c.set(obj,key,c.get(v_decoded_254.get(),S("enabledMask"))?)?};
let _={let obj=v_state_252.get();let key=S("base");c.set(obj,key,c.get(v_decoded_254.get(),S("base"))?)?};
let _={let obj=c.call(c.load("m_drivers_attackshark_hid",super::m_drivers_attackshark_hid::init,"x11RuntimeFor")?,U,&[c.get(c.get(this,S("device"))?,S("productId"))?])?;let key=S("readBackWorks");c.set(obj,key,B(true))?};
return Ok(Flow::Return(B(true)));
}Ok(Flow::Next)})(){Err(caught)=>(||->Result<Flow,V>{{

return Ok(Flow::Return(B(false)));
}Ok(Flow::Next)})(),other=>other};match result? {Flow::Next=>{},Flow::Return(v)=>{return Ok(v);},Flow::Break=>{unreachable!();},Flow::Continue=>{unreachable!();}}}
}
Ok(U)
}
// AttackSharkHidClient_readX11Runtime @ 1165
fn v_AttackSharkHidClient_readX11Runtime_256(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_runtime_257=Cell::new(U);
store(&v_runtime_257,arg(args,0));
{

if c.truth(B(c.eq(c.get(c.get(this,S("device"))?,S("productId"))?,D(64085.0)))){return Ok(B(true));}
{let result=match (||->Result<Flow,V>{{
let v_polling_258=Cell::new(U);
let v_hz_259=Cell::new(U);
let v_version_260=Cell::new(U);
let v_decoded_261=Cell::new(U);
store(&v_polling_258,c.wait(c.method(this,S("queryX11Report"),&[c.load("m_drivers_attackshark_hid",super::m_drivers_attackshark_hid::init,"POLLING_REPORT_ID")?,U,B(true)])?)?);
store(&v_hz_259,{let left=v_polling_258.get();if c.truth(left){c.call(c.load("m_compx_x11_config",super::m_compx_x11_config::init,"decodeX11PollingReport")?,U,&[v_polling_258.get()])?}else{left}});
if c.truth(B(!c.truth(v_hz_259.get()))){return Ok(Flow::Return(B(false)));}
let _={let obj=v_runtime_257.get();let key=S("pollingRateHz");c.set(obj,key,v_hz_259.get())?};
let _={let obj=v_runtime_257.get();let key=S("pollingRateKnown");c.set(obj,key,B(true))?};
store(&v_version_260,c.wait(c.method(this,S("queryX11Report"),&[c.load("m_compx_x11_config",super::m_compx_x11_config::init,"X11_VERSION_REPORT_ID")?,D(0.0),B(true)])?)?);
store(&v_decoded_261,{let left=v_version_260.get();if c.truth(left){c.call(c.load("m_compx_x11_config",super::m_compx_x11_config::init,"decodeX11FirmwareVersion")?,U,&[v_version_260.get()])?}else{left}});
if c.truth(B(!c.truth(v_decoded_261.get()))){return Ok(Flow::Return(B(false)));}
let _={let obj=v_runtime_257.get();let key=S("firmwareVersion");c.set(obj,key,v_decoded_261.get())?};
return Ok(Flow::Return(B(true)));
}Ok(Flow::Next)})(){Err(caught)=>(||->Result<Flow,V>{{

return Ok(Flow::Return(B(false)));
}Ok(Flow::Next)})(),other=>other};match result? {Flow::Next=>{},Flow::Return(v)=>{return Ok(v);},Flow::Break=>{unreachable!();},Flow::Continue=>{unreachable!();}}}
}
Ok(U)
}
// AttackSharkHidClient_readX11Power @ 1187
fn v_AttackSharkHidClient_readX11Power_262(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_scan_263=Cell::new(U);
let v_v_264=arg(args,0);store(&v_scan_263,if v_v_264.undef(){B(false)}else{v_v_264});
{

{let result=match (||->Result<Flow,V>{{
let v_report_265=Cell::new(U);
let v_decoded_266=Cell::new(U);
store(&v_report_265,c.wait(c.method(this,S("queryX11Report"),&[c.load("m_compx_x11_config",super::m_compx_x11_config::init,"X11_POWER_REPORT_ID")?,U,v_scan_263.get()])?)?);
store(&v_decoded_266,{let left=v_report_265.get();if c.truth(left){c.call(c.load("m_compx_x11_config",super::m_compx_x11_config::init,"decodeX11PowerReport")?,U,&[v_report_265.get()])?}else{left}});
if c.truth(v_decoded_266.get()){let _={let obj=this;let key=S("x11LastPower");c.set(obj,key,v_decoded_266.get())?};}
return Ok(Flow::Return(v_decoded_266.get()));
}Ok(Flow::Next)})(){Err(caught)=>(||->Result<Flow,V>{{

return Ok(Flow::Return(Null));
}Ok(Flow::Next)})(),other=>other};match result? {Flow::Next=>{},Flow::Return(v)=>{return Ok(v);},Flow::Break=>{unreachable!();},Flow::Continue=>{unreachable!();}}}
}
Ok(U)
}
// callback @ 1205
fn v_callback_270(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_power_268=caps[0];
let v_speed_271=Cell::new(U);
store(&v_speed_271,arg(args,0));
Ok(B(c.eq(v_speed_271.get(),c.get(c.val(v_power_268),S("lightSpeed"))?)))
}
// AttackSharkHidClient_x11Lighting @ 1199
fn v_AttackSharkHidClient_x11Lighting_267(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_power_268=c.slot(U);
c.assign(v_power_268,arg(args,0));
{
let v_mode_269=Cell::new(U);
store(&v_mode_269,{let left=c.get(c.load("m_compx_x11_config",super::m_compx_x11_config::init,"X11_LIGHT_MODES")?,c.get(c.val(v_power_268),S("lightMode"))?)?;if left.nil(){Null}else{left}});
return Ok(c.obj(&[(S("zone"),S("Mouse")),
(S("modes"),c.load("m_compx_x11_config",super::m_compx_x11_config::init,"X11_LIGHT_MODES")?),
(S("mode"),v_mode_269.get()),
(S("color"),c.get(c.val(v_power_268),S("color"))?),
(S("color2"),Null),
(S("colorModes"),c.list(&[S("Static"),S("Breathing single")])),
(S("dualColorModes"),c.list(&[])),
(S("reactiveModes"),c.list(&[S("Breathing single"),S("Neon"),S("Breathing random"),S("Breathing DPI")])),
(S("speeds"),c.load("m_compx_x11_config",super::m_compx_x11_config::init,"X11_LIGHT_SPEEDS")?),
(S("speed"),{let left=c.method(c.load("m_compx_x11_config",super::m_compx_x11_config::init,"X11_LIGHT_SPEEDS")?,S("find"),&[c.func(v_callback_270,false,Some(this),&[v_power_268])])?;if left.nil(){Null}else{left}}),
(S("brightness"),{let left=c.get(c.load("m_compx_x11_config",super::m_compx_x11_config::init,"X11_LIGHT_BRIGHTNESS")?,D(c.num(c.get(c.val(v_power_268),S("brightness"))?)-c.num(D(1.0))))?;if left.nil(){Null}else{left}}),
(S("brightnessLevels"),c.load("m_compx_x11_config",super::m_compx_x11_config::init,"X11_LIGHT_BRIGHTNESS")?),
(S("brightnessModes"),c.list(&[S("Static"),S("Static DPI")]))]));
}
Ok(U)
}
// callback @ 1213
fn v_callback_276(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_lighting_273=caps[0];
let v_mode_277=Cell::new(U);
store(&v_mode_277,arg(args,0));
Ok(B(c.eq(v_mode_277.get(),c.get(c.val(v_lighting_273),S("mode"))?)))
}
// callback @ 1214
fn v_callback_278(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_lighting_273=caps[0];
let v_level_279=Cell::new(U);
store(&v_level_279,arg(args,0));
Ok(B(c.eq(v_level_279.get(),c.get(c.val(v_lighting_273),S("brightness"))?)))
}
// AttackSharkHidClient_setLighting @ 1210
fn v_AttackSharkHidClient_setLighting_272(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_lighting_273=c.slot(U);
c.assign(v_lighting_273,arg(args,0));
{
let v_lightMode_274=Cell::new(U);
let v_brightness_275=Cell::new(U);
if c.truth(B(!c.truth(c.get(this,S("x11ReadBack"))?))){return Err(c.new_(c.global("Error"),&[S("This mouse does not support X11 lighting.")])?);}
store(&v_lightMode_274,c.method(c.load("m_compx_x11_config",super::m_compx_x11_config::init,"X11_LIGHT_MODES")?,S("findIndex"),&[c.func(v_callback_276,false,Some(this),&[v_lighting_273])])?);
store(&v_brightness_275,c.add(c.method(c.load("m_compx_x11_config",super::m_compx_x11_config::init,"X11_LIGHT_BRIGHTNESS")?,S("findIndex"),&[c.func(v_callback_278,false,Some(this),&[v_lighting_273])])?,D(1.0)));
let _=c.wait(c.method(this,S("editX11Power"),&[c.obj(&[(S("lightMode"),v_lightMode_274.get()),
(S("color"),{let left=c.get(c.val(v_lighting_273),S("color"))?;if left.nil(){U}else{left}}),
(S("lightSpeed"),{let left=c.get(c.val(v_lighting_273),S("speed"))?;if left.nil(){U}else{left}}),
(S("brightness"),{if c.truth({let left=B(c.eq(v_lightMode_274.get(),D(1.0)));if !c.truth(left){B(c.eq(v_lightMode_274.get(),D(5.0)))}else{left}}){{let left=v_brightness_275.get();if !c.truth(left){U}else{left}}}else{U}})])])?)?;
}
Ok(U)
}
// callback @ 1219
fn v_callback_282(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_changes_281=caps[0];


{
let v_session_283=Cell::new(U);
let v_current_284=Cell::new(U);
let v_report_285=Cell::new(U);
store(&v_session_283,c.get(this,S("paw3395SessionId"))?);
store(&v_current_284,c.wait(c.method(this,S("readX11Power"),&[])?)?);
if c.truth(B(!c.truth(v_current_284.get()))){return Err(c.new_(c.global("Error"),&[S("The mouse did not return its power settings. Wake it and try again.")])?);}
store(&v_report_285,c.call(c.load("m_compx_x11_config",super::m_compx_x11_config::init,"buildX11PowerReport")?,U,&[c.get(v_current_284.get(),S("base"))?,c.val(v_changes_281),B(!c.truth(c.method(this,S("isWireless"),&[])?))])?);
let _=c.wait(c.method(this,S("sendX11Confirmed"),&[v_report_285.get(),U,U,v_session_283.get()])?)?;
let _={let obj=this;let key=S("x11LastPower");c.set(obj,key,c.call(c.load("m_compx_x11_config",super::m_compx_x11_config::init,"decodeX11PowerReport")?,U,&[v_report_285.get()])?)?};
}
Ok(U)
}
// AttackSharkHidClient_editX11Power @ 1218
fn v_AttackSharkHidClient_editX11Power_280(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_changes_281=c.slot(U);
c.assign(v_changes_281,arg(args,0));
{

let _=c.wait(c.method(this,S("exclusive"),&[c.func(v_callback_282,true,Some(this),&[v_changes_281])])?)?;
}
Ok(U)
}
// AttackSharkHidClient_readX11Buttons @ 1229
fn v_AttackSharkHidClient_readX11Buttons_286(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_scan_287=Cell::new(U);
let v_v_288=arg(args,0);store(&v_scan_287,if v_v_288.undef(){B(false)}else{v_v_288});
{
let v_runtime_289=Cell::new(U);
let v_revision_290=Cell::new(U);
store(&v_runtime_289,c.call(c.load("m_drivers_attackshark_hid",super::m_drivers_attackshark_hid::init,"x11RuntimeFor")?,U,&[c.get(c.get(this,S("device"))?,S("productId"))?])?);
store(&v_revision_290,c.get(v_runtime_289.get(),S("buttonRevision"))?);
{let result=match (||->Result<Flow,V>{{
let v_report_291=Cell::new(U);
let v_decoded_292=Cell::new(U);
store(&v_report_291,c.wait(c.method(this,S("queryX11Report"),&[c.load("m_compx_x11_config",super::m_compx_x11_config::init,"X11_BUTTON_REPORT_ID")?,U,v_scan_287.get()])?)?);
store(&v_decoded_292,{let left=v_report_291.get();if c.truth(left){c.call(c.load("m_compx_x11_config",super::m_compx_x11_config::init,"decodeX11ButtonReport")?,U,&[v_report_291.get()])?}else{left}});
if c.truth({let left=B(!c.truth(v_decoded_292.get()));if !c.truth(left){B(!c.eq(c.get(v_runtime_289.get(),S("buttonRevision"))?,v_revision_290.get()))}else{left}}){return Ok(Flow::Return(Null));}
let _={let obj=this;let key=S("x11LastButtons");c.set(obj,key,v_decoded_292.get())?};
let _={let obj=this;let key=S("x11ButtonRevision");c.set(obj,key,v_revision_290.get())?};
return Ok(Flow::Return(v_decoded_292.get()));
}Ok(Flow::Next)})(){Err(caught)=>(||->Result<Flow,V>{{

return Ok(Flow::Return(Null));
}Ok(Flow::Next)})(),other=>other};match result? {Flow::Next=>{},Flow::Return(v)=>{return Ok(v);},Flow::Break=>{unreachable!();},Flow::Continue=>{unreachable!();}}}
}
Ok(U)
}
// callback @ 1255
fn v_callback_302(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_actions_300=caps[0];
let v_slot_303=Cell::new(U);
store(&v_slot_303,arg(args,0));
Ok(B(c.eq(c.get(c.get(c.val(v_actions_300),v_slot_303.get())?,D(0.0))?,D(2.0))))
}
// callback @ 1246
fn v_callback_296(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_change_294=caps[0];
let v_upload_295=caps[1];


{
let v_session_297=Cell::new(U);
let v_runtime_298=Cell::new(U);
let v_current_299=Cell::new(U);
let v_actions_300=c.slot(U);
store(&v_session_297,c.get(this,S("paw3395SessionId"))?);
store(&v_runtime_298,c.call(c.load("m_drivers_attackshark_hid",super::m_drivers_attackshark_hid::init,"x11RuntimeFor")?,U,&[c.get(c.get(this,S("device"))?,S("productId"))?])?);
store(&v_current_299,{let left=c.wait(c.method(this,S("readX11Buttons"),&[])?)?;if left.nil(){{if c.truth(B(c.eq(c.get(this,S("x11ButtonRevision"))?,c.get(v_runtime_298.get(),S("buttonRevision"))?))){c.get(this,S("x11LastButtons"))?}else{Null}}}else{left}});
if c.truth(B(!c.truth(v_current_299.get()))){return Err(c.new_(c.global("Error"),&[S("Wake the mouse to read its button map, or use Reset to default.")])?);}
c.assign(v_actions_300,c.list(&{let mut v_v_301=Vec::new();v_v_301.extend(c.items(v_current_299.get())?);v_v_301}));
let _=c.call(c.val(v_change_294),U,&[c.val(v_actions_300)])?;
if c.truth(B(!c.truth(c.method(c.method(c.global("Object"),S("values"),&[c.load("m_compx_x11_config",super::m_compx_x11_config::init,"X11_BUTTON_SLOTS")?])?,S("some"),&[c.func(v_callback_302,false,Some(this),&[v_actions_300])])?))){{

return Err(c.new_(c.global("Error"),&[S("Keep Left Click assigned to at least one mouse button.")])?);
}}
if c.truth(c.val(v_upload_295)){let _=c.wait(c.call(c.val(v_upload_295),U,&[])?)?;}
let _=c.wait(c.method(this,S("writeX11Buttons"),&[c.val(v_actions_300),v_session_297.get()])?)?;
}
Ok(U)
}
// AttackSharkHidClient_editX11Buttons @ 1245
fn v_AttackSharkHidClient_editX11Buttons_293(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_change_294=c.slot(U);
let v_upload_295=c.slot(U);
c.assign(v_change_294,arg(args,0));
c.assign(v_upload_295,arg(args,1));
{

let _=c.wait(c.method(this,S("exclusive"),&[c.func(v_callback_296,true,Some(this),&[v_change_294,v_upload_295])])?)?;
}
Ok(U)
}
// AttackSharkHidClient_writeX11Buttons @ 1263
fn v_AttackSharkHidClient_writeX11Buttons_304(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_actions_305=Cell::new(U);
let v_session_306=Cell::new(U);
store(&v_actions_305,arg(args,0));
store(&v_session_306,arg(args,1));
{
let v_runtime_307=Cell::new(U);
let v_revision_308=Cell::new(U);
store(&v_runtime_307,c.call(c.load("m_drivers_attackshark_hid",super::m_drivers_attackshark_hid::init,"x11RuntimeFor")?,U,&[c.get(c.get(this,S("device"))?,S("productId"))?])?);
store(&v_revision_308,{let obj=v_runtime_307.get();let key=S("buttonRevision");let old=c.get(obj,key)?;let new=c.add(old,D(1.0));c.set(obj,key,new)?;new});
let _=c.wait(c.method(this,S("sendX11Confirmed"),&[c.call(c.load("m_compx_x11_config",super::m_compx_x11_config::init,"buildX11ButtonReport")?,U,&[v_actions_305.get()])?,U,U,v_session_306.get()])?)?;
let _={let obj=this;let key=S("x11LastButtons");c.set(obj,key,v_actions_305.get())?};
let _={let obj=this;let key=S("x11ButtonRevision");c.set(obj,key,v_revision_308.get())?};
}
Ok(U)
}
// callback @ 1277
fn v_callback_320(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_slot_318=caps[0];
let v_actions_321=Cell::new(U);
store(&v_actions_321,arg(args,0));
{

let _={let obj=v_actions_321.get();let key=c.val(v_slot_318);c.set(obj,key,c.list(&[D(18.0),D(0.0),c.add(c.val(v_slot_318),D(1.0))]))?};
}
Ok(U)
}
// callback @ 1279
fn v_callback_322(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_pages_319=caps[0];


{

{'v_loop_323: for elem in c.items(c.method(c.val(v_pages_319),S("slice"),&[D(0.0),D(-c.num(D(1.0)))])?)?{c.step()?;let v_page_324=Cell::new(U);store(&v_page_324,elem);'v_loop_323_next: {let _=c.wait(c.method(this,S("sendConfigReport"),&[c.load("m_compx_x11_config",super::m_compx_x11_config::init,"X11_MACRO_REPORT_ID")?,c.method(v_page_324.get(),S("subarray"),&[D(1.0)])?])?)?;}}}
let _=c.wait(c.method(this,S("sendX11Confirmed"),&[c.get(c.val(v_pages_319),D(c.num(c.get(c.val(v_pages_319),S("length"))?)-c.num(D(1.0))))?,D(1.0)])?)?;
}
Ok(U)
}
// AttackSharkHidClient_assignX11Macro @ 1272
fn v_AttackSharkHidClient_assignX11Macro_309(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_button_310=Cell::new(U);
let v_events_311=Cell::new(U);
let v_playback_312=Cell::new(U);
let v_repeats_313=Cell::new(U);
let v_name_314=Cell::new(U);
store(&v_button_310,arg(args,0));
store(&v_events_311,arg(args,1));
let v_v_315=arg(args,2);store(&v_playback_312,if v_v_315.undef(){D(0.0)}else{v_v_315});
let v_v_316=arg(args,3);store(&v_repeats_313,if v_v_316.undef(){D(1.0)}else{v_v_316});
let v_v_317=arg(args,4);store(&v_name_314,if v_v_317.undef(){S("")}else{v_v_317});
{
let v_slot_318=c.slot(U);
let v_pages_319=c.slot(U);
c.assign(v_slot_318,c.get(c.load("m_compx_x11_config",super::m_compx_x11_config::init,"X11_BUTTON_SLOTS")?,v_button_310.get())?);
if c.truth({let left=B(!c.truth(c.get(this,S("x11ReadBack"))?));if !c.truth(left){B(c.eq(c.val(v_slot_318),U))}else{left}}){return Err(c.new_(c.global("Error"),&[S("This mouse button does not support an X11 macro.")])?);}
c.assign(v_pages_319,c.call(c.load("m_compx_x11_config",super::m_compx_x11_config::init,"buildX11MacroReports")?,U,&[c.add(c.val(v_slot_318),D(1.0)),v_events_311.get(),v_playback_312.get(),v_repeats_313.get(),v_name_314.get()])?);
let _=c.wait(c.method(this,S("editX11Buttons"),&[c.func(v_callback_320,false,Some(this),&[v_slot_318]),c.func(v_callback_322,true,Some(this),&[v_pages_319])])?)?;
}
Ok(U)
}
// callback @ 1297
fn v_callback_339(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_modelId_328=caps[0];
let v_reportId_332=caps[1];
let v_finish_340=Cell::new(U);
store(&v_finish_340,arg(args,0));
{

let _={let obj=this;let key=S("x11Ack");c.set(obj,key,c.obj(&[(S("modelId"),c.val(v_modelId_328)),
(S("reportId"),c.val(v_reportId_332)),
(S("finish"),v_finish_340.get())]))?};
}
Ok(U)
}
// callback @ 1296
fn v_callback_338(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_modelId_328=caps[0];
let v_reportId_332=caps[1];
let v_result_336=caps[2];


{

let _={c.assign(v_result_336,c.new_(c.global("Promise"),&[c.func(v_callback_339,false,Some(this),&[v_modelId_328,v_reportId_332])])?)};
}
Ok(U)
}
// callback @ 1299
fn v_callback_341(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(Null)
}
// AttackSharkHidClient_sendX11Confirmed @ 1285
fn v_AttackSharkHidClient_sendX11Confirmed_325(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_report_326=Cell::new(U);
let v_attempts_327=Cell::new(U);
let v_modelId_328=c.slot(U);
let v_session_329=Cell::new(U);
store(&v_report_326,arg(args,0));
let v_v_330=arg(args,1);store(&v_attempts_327,if v_v_330.undef(){D(3.0)}else{v_v_330});
let v_v_331=arg(args,2);c.assign(v_modelId_328,if v_v_331.undef(){c.load("m_drivers_attackshark_hid",super::m_drivers_attackshark_hid::init,"X11_MODEL_ID")?}else{v_v_331});
store(&v_session_329,arg(args,3));
{
let v_reportId_332=c.slot(U);
let v_v_333=v_report_326.get();c.assign(v_reportId_332,c.get(v_v_333,D(0.0))?);
if c.truth(B(!c.truth(c.method(this,S("isWireless"),&[])?))){{

let _=c.wait(c.method(this,S("sendConfigReport"),&[c.val(v_reportId_332),c.method(v_report_326.get(),S("subarray"),&[D(1.0)])?,U,U,v_session_329.get()])?)?;
return Ok(U);
}}
{let v_attempt_335=Cell::new(U);store(&v_attempt_335,D(0.0));'v_loop_334: while c.truth(B(c.cmp(v_attempt_335.get(),v_attempts_327.get())<0.0)){c.step()?;'v_loop_334_next: {{
let v_result_336=c.slot(U);
if c.truth(B(!c.eq(v_session_329.get(),U))){let _=c.method(this,S("assertPaw3395Session"),&[v_session_329.get()])?;}
c.assign(v_result_336,U);
{let result=(||->Result<Flow,V>{{
let v_status_337=Cell::new(U);
let _=c.wait(c.method(this,S("sendConfigReport"),&[c.val(v_reportId_332),c.method(v_report_326.get(),S("subarray"),&[D(1.0)])?,c.func(v_callback_338,false,Some(this),&[v_modelId_328,v_reportId_332,v_result_336]),U,v_session_329.get()])?)?;
store(&v_status_337,c.wait(c.method(c.global("Promise"),S("race"),&[c.list(&[c.val(v_result_336),c.method(c.method(this,S("delay"),&[D(600.0)])?,S("then"),&[c.func(v_callback_341,false,Some(this),&[])])?])])?)?);
if c.truth(B(c.eq(v_status_337.get(),D(0.0)))){return Ok(Flow::Return(U));}
}Ok(Flow::Next)})();{

let _={let obj=this;let key=S("x11Ack");c.set(obj,key,Null)?};
}match result? {Flow::Next=>{},Flow::Return(v)=>{return Ok(v);},Flow::Break=>{break 'v_loop_334;},Flow::Continue=>{break 'v_loop_334_next;}}}
}}let _={let old=v_attempt_335.get();let new=c.add(old,D(1.0));store(&v_attempt_335,new);old};}}
return Err(c.new_(c.global("Error"),&[{if c.truth(B(c.eq(c.val(v_modelId_328),c.load("m_drivers_attackshark_hid",super::m_drivers_attackshark_hid::init,"X11_MODEL_ID")?))){S("The X11 did not confirm the change. Wake the mouse and try again.")}else{S("The mouse did not confirm the change. Wake the mouse and try again.")}}])?);
}
Ok(U)
}
// callback @ 1327
fn v_callback_354(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(c.method(c.get(this,S("device"))?,S("receiveFeatureReport"),&[c.load("m_compx_x11_config",super::m_compx_x11_config::init,"X11_QUERY_REPORT_ID")?])?)
}
// callback @ 1329
fn v_callback_355(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_reportId_343=caps[0];


Ok(c.method(c.get(this,S("device"))?,S("receiveFeatureReport"),&[c.val(v_reportId_343)])?)
}
// AttackSharkHidClient_queryX11Report @ 1317
fn v_AttackSharkHidClient_queryX11Report_342(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_reportId_343=c.slot(U);
let v_flag_344=Cell::new(U);
let v_scan_345=Cell::new(U);
c.assign(v_reportId_343,arg(args,0));
store(&v_flag_344,arg(args,1));
let v_v_346=arg(args,2);store(&v_scan_345,if v_v_346.undef(){B(false)}else{v_v_346});
{
let v_request_347=Cell::new(U);
let v_wireless_348=Cell::new(U);
let v_attempts_349=Cell::new(U);
let v_wait_350=Cell::new(U);
store(&v_request_347,c.call(c.load("m_compx_x11_config",super::m_compx_x11_config::init,"buildX11QueryRequest")?,U,&[c.val(v_reportId_343),v_flag_344.get()])?);
store(&v_wireless_348,c.method(this,S("isWireless"),&[])?);
store(&v_attempts_349,{if c.truth({let left={let left=B(!c.truth(v_scan_345.get()));if c.truth(left){v_wireless_348.get()}else{left}};if c.truth(left){B(c.eq(c.get(this,S("x11QueryWaitMs"))?,U))}else{left}}){c.load("m_drivers_attackshark_hid",super::m_drivers_attackshark_hid::init,"X11_RECEIVER_QUERY_ATTEMPTS")?}else{D(1.0)}});
store(&v_wait_350,{let left=c.get(this,S("x11QueryWaitMs"))?;if left.nil(){{if c.truth(v_wireless_348.get()){c.load("m_drivers_attackshark_hid",super::m_drivers_attackshark_hid::init,"X11_RECEIVER_QUERY_WAIT_MS")?}else{c.load("m_drivers_attackshark_hid",super::m_drivers_attackshark_hid::init,"X11_WIRED_QUERY_WAIT_MS")?}}}else{left}});
{let v_attempt_352=Cell::new(U);store(&v_attempt_352,D(0.0));'v_loop_351: while c.truth(B(c.cmp(v_attempt_352.get(),v_attempts_349.get())<0.0)){c.step()?;'v_loop_351_next: {{
let v_ready_353=Cell::new(U);
if c.truth({let left=v_scan_345.get();if c.truth(left){B(!c.truth(c.get(this,S("x11ReadBack"))?))}else{left}}){return Ok(Null);}
let _=c.wait(c.method(this,S("sendConfigReport"),&[c.load("m_compx_x11_config",super::m_compx_x11_config::init,"X11_QUERY_REPORT_ID")?,v_request_347.get(),U,{if c.truth(v_scan_345.get()){c.get(this,S("x11ScanGapMs"))?}else{U}}])?)?;
let _=c.wait(c.method(this,S("delay"),&[v_wait_350.get()])?)?;
store(&v_ready_353,c.method(this,S("copyView"),&[c.wait(c.method(this,S("run"),&[c.func(v_callback_354,false,Some(this),&[])])?)?])?);
if c.truth(c.call(c.load("m_compx_x11_config",super::m_compx_x11_config::init,"x11QueryReady")?,U,&[v_ready_353.get()])?){{

return Ok(c.method(this,S("copyView"),&[c.wait(c.method(this,S("run"),&[c.func(v_callback_355,false,Some(this),&[v_reportId_343])])?)?])?);
}}
}}let _={let old=v_attempt_352.get();let new=c.add(old,D(1.0));store(&v_attempt_352,new);old};}}
return Ok(Null);
}
Ok(U)
}
// AttackSharkHidClient_waitForFreshBattery @ 1340
fn v_AttackSharkHidClient_waitForFreshBattery_356(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_sampledAt_357=Cell::new(U);
store(&v_sampledAt_357,arg(args,0));
{
let v_start_358=Cell::new(U);
store(&v_start_358,c.method(c.global("Date"),S("now"),&[])?);
if c.truth(B(c.cmp(D(c.num(v_start_358.get())-c.num(c.call(v_sampledAt_357.get(),U,&[])?)),c.load("m_drivers_attackshark_hid",super::m_drivers_attackshark_hid::init,"X11_BATTERY_TTL_MS")?)<0.0)){return Ok(U);}
{let v_waited_360=Cell::new(U);store(&v_waited_360,D(0.0));'v_loop_359: while c.truth({let left=B(c.cmp(v_waited_360.get(),c.get(this,S("batteryWaitMs"))?)<0.0);if c.truth(left){B(c.cmp(c.call(v_sampledAt_357.get(),U,&[])?,v_start_358.get())<0.0)}else{left}}){c.step()?;'v_loop_359_next: {let _=c.wait(c.method(this,S("delay"),&[D(100.0)])?)?;}let _={let old=v_waited_360.get();let new=c.add(old,D(100.0));store(&v_waited_360,new);new};}}
}
Ok(U)
}
// AttackSharkHidClient_waitForX11Battery @ 1347
fn v_AttackSharkHidClient_waitForX11Battery_361(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_runtime_362=Cell::new(U);
store(&v_runtime_362,arg(args,0));
{
let v_start_363=Cell::new(U);
let v_deadline_364=Cell::new(U);
if c.truth({let left=B(!c.eq(c.get(v_runtime_362.get(),S("batteryPercent"))?,Null));if c.truth(left){B(c.cmp(D(c.num(c.method(c.global("Date"),S("now"),&[])?)-c.num(c.get(v_runtime_362.get(),S("batteryAt"))?)),c.load("m_drivers_attackshark_hid",super::m_drivers_attackshark_hid::init,"X11_BATTERY_TTL_MS")?)<0.0)}else{left}}){return Ok(U);}
if c.truth({let left=c.get(this,S("receiverModel"))?;if c.truth(left){B(!c.truth(c.get(c.get(this,S("receiverModel"))?,S("battery"))?))}else{left}}){return Ok(U);}
store(&v_start_363,c.method(c.global("Date"),S("now"),&[])?);
store(&v_deadline_364,c.add(v_start_363.get(),c.get(this,S("batteryWaitMs"))?));
{'v_loop_365: while c.truth(B(c.cmp(c.method(c.global("Date"),S("now"),&[])?,v_deadline_364.get())<0.0)){c.step()?;'v_loop_365_next: {{

let _=c.wait(c.method(this,S("delay"),&[D(100.0)])?)?;
if c.truth({let left=B(!c.eq(c.get(v_runtime_362.get(),S("batteryPercent"))?,Null));if c.truth(left){B(c.cmp(c.get(v_runtime_362.get(),S("batteryAt"))?,v_start_363.get())>=0.0)}else{left}}){return Ok(U);}
}}}}
}
Ok(U)
}
// AttackSharkHidClient_x11DpiForEdit @ 1371
fn v_AttackSharkHidClient_x11DpiForEdit_366(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

let _=c.method(this,S("requireX11Dpi"),&[])?;
if c.truth({let left={let left=c.get(this,S("x11ReadBack"))?;if c.truth(left){B(!c.truth(c.wait(c.method(this,S("readX11DpiState"),&[])?)?))}else{left}};if c.truth(left){c.get(c.call(c.load("m_drivers_attackshark_hid",super::m_drivers_attackshark_hid::init,"x11RuntimeFor")?,U,&[c.get(c.get(this,S("device"))?,S("productId"))?])?,S("readBackWorks"))?}else{left}}){{

return Err(c.new_(c.global("Error"),&[S("The mouse did not answer; move it to wake it up and try again.")])?);
}}
return Ok(c.call(c.load("m_drivers_attackshark_hid",super::m_drivers_attackshark_hid::init,"x11DpiStateFor")?,U,&[c.get(c.get(this,S("device"))?,S("productId"))?])?);
}
Ok(U)
}
// AttackSharkHidClient_x11HardwareStage @ 1380
fn v_AttackSharkHidClient_x11HardwareStage_367(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_state_368=Cell::new(U);
let v_stage_369=Cell::new(U);
store(&v_state_368,arg(args,0));
store(&v_stage_369,arg(args,1));
{
let v_enabled_370=Cell::new(U);
store(&v_enabled_370,c.call(c.load("m_drivers_attackshark_hid",super::m_drivers_attackshark_hid::init,"x11EnabledStages")?,U,&[v_state_368.get()])?);
if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_stage_369.get()])?));if !c.truth(left){B(c.cmp(v_stage_369.get(),D(0.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_stage_369.get(),c.get(v_enabled_370.get(),S("length"))?)>=0.0)}else{left}}){{

return Err(c.new_(c.global("RangeError"),&[c.concat(&[S("This mouse has no DPI stage "),c.add(v_stage_369.get(),D(1.0)),S(".")])])?);
}}
return Ok(c.get(v_enabled_370.get(),v_stage_369.get())?);
}
Ok(U)
}
// callback @ 1393
fn v_callback_373(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_apply_372=caps[0];


{

let _={let obj=this;let key=S("x11EditSession");c.set(obj,key,c.get(this,S("paw3395SessionId"))?)?};
{let result=(||->Result<Flow,V>{{
let v_state_374=Cell::new(U);
let v_previous_375=Cell::new(U);
store(&v_state_374,c.wait(c.method(this,S("x11DpiForEdit"),&[])?)?);
store(&v_previous_375,{let v_obj_376=c.obj(&[]);c.copy(v_obj_376,v_state_374.get())?;
c.set(v_obj_376,S("stages"),c.list(&{let mut v_v_377=Vec::new();v_v_377.extend(c.items(c.get(v_state_374.get(),S("stages"))?)?);v_v_377}))?;v_obj_376});
{let result=match (||->Result<Flow,V>{{

return Ok(Flow::Return(c.wait(c.call(c.val(v_apply_372),U,&[v_state_374.get()])?)?));
}Ok(Flow::Next)})(){Err(caught)=>(||->Result<Flow,V>{let v_error_378=Cell::new(U);store(&v_error_378,caught);{

let _=c.method(c.global("Object"),S("assign"),&[v_state_374.get(),v_previous_375.get(),c.obj(&[(S("motionSync"),c.get(v_previous_375.get(),S("motionSync"))?)])])?;
return Err(v_error_378.get());
}Ok(Flow::Next)})(),other=>other};match result? {Flow::Next=>{},Flow::Return(v)=>{return Ok(Flow::Return(v));},Flow::Break=>{return Ok(Flow::Break);},Flow::Continue=>{return Ok(Flow::Continue);}}}
}Ok(Flow::Next)})();{

let _={let obj=this;let key=S("x11EditSession");c.set(obj,key,U)?};
}match result? {Flow::Next=>{},Flow::Return(v)=>{return Ok(v);},Flow::Break=>{unreachable!();},Flow::Continue=>{unreachable!();}}}
}
Ok(U)
}
// AttackSharkHidClient_editX11 @ 1392
fn v_AttackSharkHidClient_editX11_371(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_apply_372=c.slot(U);
c.assign(v_apply_372,arg(args,0));
{

return Ok(c.method(this,S("exclusive"),&[c.func(v_callback_373,true,Some(this),&[v_apply_372])])?);
}
Ok(U)
}
// callback @ 1415
fn v_callback_383(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_value_382=caps[0];
let v_draft_384=Cell::new(U);
store(&v_draft_384,arg(args,0));
{

let _={let obj=c.get(v_draft_384.get(),S("stages"))?;let key=D(c.num(c.get(v_draft_384.get(),S("activeStage"))?)-c.num(D(1.0)));c.set(obj,key,c.val(v_value_382))?};
return Ok(c.val(v_value_382));
}
Ok(U)
}
// callback @ 1422
fn v_callback_385(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_dpi_380=caps[0];
let v_state_386=Cell::new(U);
store(&v_state_386,arg(args,0));
{
let v_value_387=Cell::new(U);
store(&v_value_387,c.call(c.load("m_compx_x11_dpi",super::m_compx_x11_dpi::init,"nearestX11Dpi")?,U,&[c.val(v_dpi_380)])?);
let _={let obj=c.get(v_state_386.get(),S("stages"))?;let key=D(c.num(c.get(v_state_386.get(),S("activeStage"))?)-c.num(D(1.0)));c.set(obj,key,v_value_387.get())?};
let _=c.wait(c.method(this,S("writeX11Dpi"),&[])?)?;
if c.truth(c.get(this,S("lastStatus"))?){let _={let obj=this;let key=S("lastStatus");c.set(obj,key,{let v_obj_388=c.obj(&[]);c.copy(v_obj_388,c.get(this,S("lastStatus"))?)?;
c.set(v_obj_388,S("dpi"),v_value_387.get())?;v_obj_388})?};}
return Ok(v_value_387.get());
}
Ok(U)
}
// AttackSharkHidClient_setDpi @ 1412
fn v_AttackSharkHidClient_setDpi_379(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_dpi_380=c.slot(U);
let v__dpiY_381=Cell::new(U);
c.assign(v_dpi_380,arg(args,0));
store(&v__dpiY_381,arg(args,1));
{

if c.truth(c.get(this,S("paw3395Active"))?){{
let v_value_382=c.slot(U);
c.assign(v_value_382,c.call(c.load("m_compx_paw3395_config",super::m_compx_paw3395_config::init,"nearestPaw3395Dpi")?,U,&[c.val(v_dpi_380)])?);
return Ok(c.method(this,S("editPaw3395Dpi"),&[c.func(v_callback_383,false,Some(this),&[v_value_382])])?);
}}
if c.truth(c.get(this,S("x3Active"))?){return Ok(c.method(this,S("setDpiStageValue"),&[c.get(c.get(c.call(c.load("m_drivers_attackshark_hid",super::m_drivers_attackshark_hid::init,"x3StateFor")?,U,&[c.get(c.get(this,S("device"))?,S("productId"))?])?,S("settings"))?,S("activeStage"))?,c.val(v_dpi_380)])?);}
return Ok(c.method(this,S("editX11"),&[c.func(v_callback_385,true,Some(this),&[v_dpi_380])])?);
}
Ok(U)
}
// callback @ 1435
fn v_callback_393(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_stage_390=caps[0];
let v_value_392=caps[1];
let v_draft_394=Cell::new(U);
store(&v_draft_394,arg(args,0));
{
let v_hw_395=Cell::new(U);
store(&v_hw_395,c.method(this,S("paw3395HardwareStage"),&[v_draft_394.get(),c.val(v_stage_390)])?);
let _={let obj=c.get(v_draft_394.get(),S("stages"))?;let key=v_hw_395.get();c.set(obj,key,c.val(v_value_392))?};
return Ok(c.val(v_value_392));
}
Ok(U)
}
// callback @ 1442
fn v_callback_396(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_stage_390=caps[0];
let v_dpi_391=caps[1];
let v_s_397=Cell::new(U);
store(&v_s_397,arg(args,0));
{

let _=c.method(this,S("requireX3Stage"),&[v_s_397.get(),c.val(v_stage_390)])?;
let _={let obj=c.get(v_s_397.get(),S("dpiStages"))?;let key=c.val(v_stage_390);c.set(obj,key,c.val(v_dpi_391))?};
}
Ok(U)
}
// callback @ 1456
fn v_callback_403(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_state_399=caps[0];
let v_index_404=Cell::new(U);
store(&v_index_404,arg(args,0));
Ok(c.get(c.get(c.val(v_state_399),S("stages"))?,v_index_404.get())?)
}
// callback @ 1448
fn v_callback_398(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_stage_390=caps[0];
let v_dpi_391=caps[1];
let v_state_399=c.slot(U);
c.assign(v_state_399,arg(args,0));
{
let v_hardware_400=Cell::new(U);
let v_value_401=Cell::new(U);
store(&v_hardware_400,c.method(this,S("x11HardwareStage"),&[c.val(v_state_399),c.val(v_stage_390)])?);
store(&v_value_401,c.call(c.load("m_compx_x11_dpi",super::m_compx_x11_dpi::init,"nearestX11Dpi")?,U,&[c.val(v_dpi_391)])?);
let _={let obj=c.get(c.val(v_state_399),S("stages"))?;let key=v_hardware_400.get();c.set(obj,key,v_value_401.get())?};
let _=c.wait(c.method(this,S("writeX11Dpi"),&[])?)?;
if c.truth(c.get(this,S("lastStatus"))?){{

let _={let obj=this;let key=S("lastStatus");c.set(obj,key,{let v_obj_402=c.obj(&[]);c.copy(v_obj_402,c.get(this,S("lastStatus"))?)?;
c.set(v_obj_402,S("dpiStages"),c.method(c.call(c.load("m_drivers_attackshark_hid",super::m_drivers_attackshark_hid::init,"x11EnabledStages")?,U,&[c.val(v_state_399)])?,S("map"),&[c.func(v_callback_403,false,Some(this),&[v_state_399])])?)?;v_obj_402})?};
}}
return Ok(v_value_401.get());
}
Ok(U)
}
// AttackSharkHidClient_setDpiStageValue @ 1432
fn v_AttackSharkHidClient_setDpiStageValue_389(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_stage_390=c.slot(U);
let v_dpi_391=c.slot(U);
c.assign(v_stage_390,arg(args,0));
c.assign(v_dpi_391,arg(args,1));
{

if c.truth(c.get(this,S("paw3395Active"))?){{
let v_value_392=c.slot(U);
c.assign(v_value_392,c.call(c.load("m_compx_paw3395_config",super::m_compx_paw3395_config::init,"nearestPaw3395Dpi")?,U,&[c.val(v_dpi_391)])?);
return Ok(c.method(this,S("editPaw3395Dpi"),&[c.func(v_callback_393,false,Some(this),&[v_stage_390,v_value_392])])?);
}}
if c.truth(c.get(this,S("x3Active"))?){{

let _=c.wait(c.method(this,S("applyX3"),&[c.func(v_callback_396,false,Some(this),&[v_stage_390,v_dpi_391])])?)?;
return Ok(c.val(v_dpi_391));
}}
return Ok(c.method(this,S("editX11"),&[c.func(v_callback_398,true,Some(this),&[v_stage_390,v_dpi_391])])?);
}
Ok(U)
}
// callback @ 1465
fn v_callback_407(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_stage_406=caps[0];
let v_draft_408=Cell::new(U);
store(&v_draft_408,arg(args,0));
{
let v_hw_409=Cell::new(U);
store(&v_hw_409,c.method(this,S("paw3395HardwareStage"),&[v_draft_408.get(),c.val(v_stage_406)])?);
let _={let obj=v_draft_408.get();let key=S("activeStage");c.set(obj,key,c.add(v_hw_409.get(),D(1.0)))?};
return Ok(c.val(v_stage_406));
}
Ok(U)
}
// callback @ 1472
fn v_callback_410(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_stage_406=caps[0];
let v_s_411=Cell::new(U);
store(&v_s_411,arg(args,0));
{

let _=c.method(this,S("requireX3Stage"),&[v_s_411.get(),c.val(v_stage_406)])?;
let _={let obj=v_s_411.get();let key=S("activeStage");c.set(obj,key,c.val(v_stage_406))?};
}
Ok(U)
}
// callback @ 1478
fn v_callback_412(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_stage_406=caps[0];
let v_state_413=Cell::new(U);
store(&v_state_413,arg(args,0));
{
let v_hardware_414=Cell::new(U);
store(&v_hardware_414,c.method(this,S("x11HardwareStage"),&[v_state_413.get(),c.val(v_stage_406)])?);
let _={let obj=v_state_413.get();let key=S("activeStage");c.set(obj,key,c.add(v_hardware_414.get(),D(1.0)))?};
let _=c.wait(c.method(this,S("writeX11Dpi"),&[])?)?;
if c.truth(c.get(this,S("lastStatus"))?){{

let _={let obj=this;let key=S("lastStatus");c.set(obj,key,{let v_obj_415=c.obj(&[]);c.copy(v_obj_415,c.get(this,S("lastStatus"))?)?;
c.set(v_obj_415,S("dpi"),{let left=c.get(c.get(v_state_413.get(),S("stages"))?,v_hardware_414.get())?;if left.nil(){c.get(c.get(this,S("lastStatus"))?,S("dpi"))?}else{left}})?;
c.set(v_obj_415,S("activeDpiStage"),c.val(v_stage_406))?;v_obj_415})?};
}}
return Ok(c.val(v_stage_406));
}
Ok(U)
}
// AttackSharkHidClient_setActiveDpiStage @ 1463
fn v_AttackSharkHidClient_setActiveDpiStage_405(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_stage_406=c.slot(U);
c.assign(v_stage_406,arg(args,0));
{

if c.truth(c.get(this,S("paw3395Active"))?){{

return Ok(c.method(this,S("editPaw3395Dpi"),&[c.func(v_callback_407,false,Some(this),&[v_stage_406])])?);
}}
if c.truth(c.get(this,S("x3Active"))?){{

let _=c.wait(c.method(this,S("applyX3"),&[c.func(v_callback_410,false,Some(this),&[v_stage_406])])?)?;
return Ok(c.val(v_stage_406));
}}
return Ok(c.method(this,S("editX11"),&[c.func(v_callback_412,true,Some(this),&[v_stage_406])])?);
}
Ok(U)
}
// callback @ 1494
fn v_callback_418(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_enabled_417=caps[0];
let v_draft_419=Cell::new(U);
store(&v_draft_419,arg(args,0));
{

let _={let obj=v_draft_419.get();let key=S("angleSnap");c.set(obj,key,c.val(v_enabled_417))?};
return Ok(c.val(v_enabled_417));
}
Ok(U)
}
// callback @ 1500
fn v_callback_420(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_enabled_417=caps[0];
let v_s_421=Cell::new(U);
store(&v_s_421,arg(args,0));
{

let _={let obj=v_s_421.get();let key=S("angleSnap");c.set(obj,key,c.val(v_enabled_417))?};
}
Ok(U)
}
// callback @ 1503
fn v_callback_422(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_enabled_417=caps[0];
let v_state_423=Cell::new(U);
store(&v_state_423,arg(args,0));
{

if c.truth({let left=B(c.eq(c.get(this,S("receiverModelId"))?,c.load("m_drivers_attackshark_hid",super::m_drivers_attackshark_hid::init,"X11_MODEL_ID")?));if c.truth(left){B(!c.truth(c.get(v_state_423.get(),S("base"))?))}else{left}}){return Err(c.new_(c.global("Error"),&[S("The mouse did not return its DPI table.")])?);}
let _={let obj=v_state_423.get();let key=S("angleSnap");c.set(obj,key,c.val(v_enabled_417))?};
let _=c.wait(c.method(this,S("writeX11Dpi"),&[])?)?;
if c.truth(c.get(this,S("lastStatus"))?){let _={let obj=this;let key=S("lastStatus");c.set(obj,key,{let v_obj_424=c.obj(&[]);c.copy(v_obj_424,c.get(this,S("lastStatus"))?)?;
c.set(v_obj_424,S("angleSnapping"),c.val(v_enabled_417))?;v_obj_424})?};}
return Ok(c.val(v_enabled_417));
}
Ok(U)
}
// AttackSharkHidClient_setAngleSnapping @ 1492
fn v_AttackSharkHidClient_setAngleSnapping_416(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_enabled_417=c.slot(U);
c.assign(v_enabled_417,arg(args,0));
{

if c.truth(c.get(this,S("paw3395Active"))?){{

return Ok(c.method(this,S("editPaw3395Dpi"),&[c.func(v_callback_418,false,Some(this),&[v_enabled_417])])?);
}}
if c.truth(c.get(this,S("x3Active"))?){{

let _=c.wait(c.method(this,S("applyX3"),&[c.func(v_callback_420,false,Some(this),&[v_enabled_417])])?)?;
return Ok(c.val(v_enabled_417));
}}
return Ok(c.method(this,S("editX11"),&[c.func(v_callback_422,true,Some(this),&[v_enabled_417])])?);
}
Ok(U)
}
// callback @ 1515
fn v_callback_427(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_enabled_426=caps[0];
let v_draft_428=Cell::new(U);
store(&v_draft_428,arg(args,0));
{

let _={let obj=v_draft_428.get();let key=S("rippleControl");c.set(obj,key,c.val(v_enabled_426))?};
return Ok(c.val(v_enabled_426));
}
Ok(U)
}
// callback @ 1521
fn v_callback_429(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_enabled_426=caps[0];
let v_s_430=Cell::new(U);
store(&v_s_430,arg(args,0));
{

let _={let obj=v_s_430.get();let key=S("ripple");c.set(obj,key,c.val(v_enabled_426))?};
}
Ok(U)
}
// callback @ 1524
fn v_callback_431(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_enabled_426=caps[0];
let v_state_432=Cell::new(U);
store(&v_state_432,arg(args,0));
{

if c.truth({let left=B(c.eq(c.get(this,S("receiverModelId"))?,c.load("m_drivers_attackshark_hid",super::m_drivers_attackshark_hid::init,"X11_MODEL_ID")?));if c.truth(left){B(!c.truth(c.get(v_state_432.get(),S("base"))?))}else{left}}){return Err(c.new_(c.global("Error"),&[S("The mouse did not return its DPI table.")])?);}
let _={let obj=v_state_432.get();let key=S("rippleControl");c.set(obj,key,c.val(v_enabled_426))?};
let _=c.wait(c.method(this,S("writeX11Dpi"),&[])?)?;
if c.truth(c.get(this,S("lastStatus"))?){let _={let obj=this;let key=S("lastStatus");c.set(obj,key,{let v_obj_433=c.obj(&[]);c.copy(v_obj_433,c.get(this,S("lastStatus"))?)?;
c.set(v_obj_433,S("rippleControl"),c.val(v_enabled_426))?;v_obj_433})?};}
return Ok(c.val(v_enabled_426));
}
Ok(U)
}
// AttackSharkHidClient_setRippleControl @ 1513
fn v_AttackSharkHidClient_setRippleControl_425(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_enabled_426=c.slot(U);
c.assign(v_enabled_426,arg(args,0));
{

if c.truth(c.get(this,S("paw3395Active"))?){{

return Ok(c.method(this,S("editPaw3395Dpi"),&[c.func(v_callback_427,false,Some(this),&[v_enabled_426])])?);
}}
if c.truth(c.get(this,S("x3Active"))?){{

let _=c.wait(c.method(this,S("applyX3"),&[c.func(v_callback_429,false,Some(this),&[v_enabled_426])])?)?;
return Ok(c.val(v_enabled_426));
}}
return Ok(c.method(this,S("editX11"),&[c.func(v_callback_431,true,Some(this),&[v_enabled_426])])?);
}
Ok(U)
}
// AttackSharkHidClient_requireX3 @ 1534
fn v_AttackSharkHidClient_requireX3_434(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

if c.truth(B(!c.truth(c.get(this,S("x3Active"))?))){return Err(c.new_(c.global("Error"),&[S("This setting is only available on the Attack Shark X3.")])?);}
}
Ok(U)
}
// AttackSharkHidClient_requireX3Stage @ 1538
fn v_AttackSharkHidClient_requireX3Stage_435(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_s_436=Cell::new(U);
let v_stage_437=Cell::new(U);
store(&v_s_436,arg(args,0));
store(&v_stage_437,arg(args,1));
{

if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_stage_437.get()])?));if !c.truth(left){B(c.cmp(v_stage_437.get(),D(0.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_stage_437.get(),c.get(c.get(v_s_436.get(),S("dpiStages"))?,S("length"))?)>=0.0)}else{left}}){{

return Err(c.new_(c.global("RangeError"),&[c.concat(&[S("This mouse has no DPI stage "),c.add(v_stage_437.get(),D(1.0)),S(".")])])?);
}}
}
Ok(U)
}
// callback @ 1549
fn v_callback_444(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_burst_442=caps[0];
let v_gap_443=caps[1];


{

{'v_loop_445: for elem in c.items(c.val(v_burst_442))?{c.step()?;let v_report_446=Cell::new(U);store(&v_report_446,elem);'v_loop_445_next: {{
let v_payload_447=Cell::new(U);
store(&v_payload_447,c.new_(c.global("Uint8Array"),&[D(c.num(c.get(v_report_446.get(),S("length"))?)-c.num(D(1.0)))])?);
let _=c.method(v_payload_447.get(),S("set"),&[c.method(v_report_446.get(),S("subarray"),&[D(1.0)])?])?;
let _=c.wait(c.method(c.get(this,S("device"))?,S("sendFeatureReport"),&[c.get(v_report_446.get(),D(0.0))?,v_payload_447.get()])?)?;
let _=c.wait(c.method(this,S("delay"),&[c.val(v_gap_443)])?)?;
}}}}
}
Ok(U)
}
// AttackSharkHidClient_applyX3 @ 1543
fn v_AttackSharkHidClient_applyX3_438(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_change_439=Cell::new(U);
store(&v_change_439,arg(args,0));
{
let v_state_440=Cell::new(U);
let v_next_441=Cell::new(U);
let v_burst_442=c.slot(U);
let v_gap_443=c.slot(U);
store(&v_state_440,c.call(c.load("m_drivers_attackshark_hid",super::m_drivers_attackshark_hid::init,"x3StateFor")?,U,&[c.get(c.get(this,S("device"))?,S("productId"))?])?);
store(&v_next_441,c.call(c.global("structuredClone"),U,&[c.get(v_state_440.get(),S("settings"))?])?);
let _=c.call(v_change_439.get(),U,&[v_next_441.get()])?;
c.assign(v_burst_442,c.call(c.load("m_compx_x3_config",super::m_compx_x3_config::init,"buildX3Burst")?,U,&[v_next_441.get()])?);
c.assign(v_gap_443,{let left=c.get(this,S("x3BurstGapMs"))?;if left.nil(){{if c.truth(c.method(this,S("isWireless"),&[])?){c.load("m_compx_x3_config",super::m_compx_x3_config::init,"X3_RECEIVER_GAP_MS")?}else{c.load("m_compx_x3_config",super::m_compx_x3_config::init,"X3_WIRED_GAP_MS")?}}}else{left}});
let _=c.wait(c.method(this,S("run"),&[c.func(v_callback_444,true,Some(this),&[v_burst_442,v_gap_443])])?)?;
let _={let obj=v_state_440.get();let key=S("settings");c.set(obj,key,v_next_441.get())?};
if c.truth(c.get(this,S("lastStatus"))?){let _={let obj=this;let key=S("lastStatus");c.set(obj,key,{let v_obj_448=c.obj(&[]);c.copy(v_obj_448,c.get(this,S("lastStatus"))?)?;
c.copy(v_obj_448,c.method(this,S("x3Fields"),&[v_next_441.get()])?)?;v_obj_448})?};}
}
Ok(U)
}
// AttackSharkHidClient_x3Fields @ 1561
fn v_AttackSharkHidClient_x3Fields_449(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_s_450=Cell::new(U);
store(&v_s_450,arg(args,0));
{
let v_count_451=Cell::new(U);
store(&v_count_451,c.method(c.global("Math"),S("min"),&[c.get(c.get(v_s_450.get(),S("dpiStages"))?,S("length"))?,c.load("m_compx_x3_config",super::m_compx_x3_config::init,"X3_MAX_STAGES")?])?);
return Ok({let v_obj_452=c.obj(&[]);c.set(v_obj_452,S("dpi"),{let left=c.get(c.get(v_s_450.get(),S("dpiStages"))?,c.get(v_s_450.get(),S("activeStage"))?)?;if left.nil(){D(0.0)}else{left}})?;
c.set(v_obj_452,S("dpiStages"),c.list(&{let mut v_v_453=Vec::new();v_v_453.extend(c.items(c.get(v_s_450.get(),S("dpiStages"))?)?);v_v_453}))?;
c.set(v_obj_452,S("dpiStageColors"),c.method(c.method(c.get(v_s_450.get(),S("stageColors"))?,S("slice"),&[D(0.0),v_count_451.get()])?,S("map"),&[c.load("m_drivers_attackshark_hid",super::m_drivers_attackshark_hid::init,"rgbToHex")?])?)?;
c.set(v_obj_452,S("activeDpiStage"),c.get(v_s_450.get(),S("activeStage"))?)?;
c.set(v_obj_452,S("pollingRateHz"),c.get(v_s_450.get(),S("pollingHz"))?)?;
c.set(v_obj_452,S("liftOffDistance"),c.get(c.load("m_drivers_attackshark_hid",super::m_drivers_attackshark_hid::init,"X3_LOD")?,c.get(v_s_450.get(),S("lod"))?)?)?;
c.set(v_obj_452,S("rippleControl"),c.get(v_s_450.get(),S("ripple"))?)?;
c.set(v_obj_452,S("angleSnapping"),c.get(v_s_450.get(),S("angleSnap"))?)?;
c.set(v_obj_452,S("motionSync"),c.get(v_s_450.get(),S("motionSync"))?)?;
c.set(v_obj_452,S("sleepTimeout"),D(c.num(c.get(v_s_450.get(),S("sleepMinutes"))?)*c.num(D(60.0))))?;
c.set(v_obj_452,S("debounceMs"),c.get(v_s_450.get(),S("debounceMs"))?)?;
c.copy(v_obj_452,c.method(this,S("x3Buttons"),&[v_s_450.get()])?)?;v_obj_452});
}
Ok(U)
}
// AttackSharkHidClient_x3Buttons @ 1578
fn v_AttackSharkHidClient_x3Buttons_454(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_s_455=Cell::new(U);
store(&v_s_455,arg(args,0));
{
let v_buttonMappings_456=Cell::new(U);
let v_fixedButtons_457=Cell::new(U);
store(&v_buttonMappings_456,c.obj(&[]));
store(&v_fixedButtons_457,c.list(&[]));
{'v_loop_458: for elem in c.items(c.method(c.global("Object"),S("entries"),&[c.load("m_compx_x3_config",super::m_compx_x3_config::init,"X3_BUTTON_SLOT")?])?)?{c.step()?;let v_name_459=Cell::new(U);
let v_slot_460=Cell::new(U);let v_v_461=elem;store(&v_name_459,c.get(v_v_461,D(0.0))?);store(&v_slot_460,c.get(v_v_461,D(1.0))?);'v_loop_458_next: {{
let v_label_462=Cell::new(U);
store(&v_label_462,c.call(c.load("m_compx_x3_config",super::m_compx_x3_config::init,"x3ActionLabel")?,U,&[c.get(c.get(v_s_455.get(),S("buttons"))?,v_slot_460.get())?])?);
let _={let obj=v_buttonMappings_456.get();let key=v_name_459.get();c.set(obj,key,{let left=v_label_462.get();if left.nil(){S("Custom (read-only)")}else{left}})?};
if c.truth(B(!c.truth(v_label_462.get()))){let _=c.method(v_fixedButtons_457.get(),S("push"),&[v_name_459.get()])?;}
}}}}
return Ok(c.obj(&[(S("buttonMappings"),v_buttonMappings_456.get()),
(S("buttonOptions"),c.list(&{let mut v_v_463=Vec::new();v_v_463.extend(c.items(c.load("m_compx_x3_config",super::m_compx_x3_config::init,"X3_BUTTON_OPTIONS")?)?);v_v_463})),
(S("fixedButtons"),v_fixedButtons_457.get())]));
}
Ok(U)
}
// AttackSharkHidClient_readX3Status @ 1589
fn v_AttackSharkHidClient_readX3Status_464(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_state_465=Cell::new(U);
let v_battery_466=Cell::new(U);
store(&v_state_465,c.call(c.load("m_drivers_attackshark_hid",super::m_drivers_attackshark_hid::init,"x3StateFor")?,U,&[c.get(c.get(this,S("device"))?,S("productId"))?])?);
store(&v_battery_466,{if c.truth({let left=c.get(v_state_465.get(),S("battery"))?;if c.truth(left){B(!c.eq(c.call(c.load("m_drivers_attackshark_hid",super::m_drivers_attackshark_hid::init,"freshBattery")?,U,&[c.get(c.get(v_state_465.get(),S("battery"))?,S("percent"))?,c.get(c.get(v_state_465.get(),S("battery"))?,S("at"))?])?,Null))}else{left}}){c.get(v_state_465.get(),S("battery"))?}else{Null}});
return Ok({let obj=this;let key=S("lastStatus");c.set(obj,key,{let v_obj_467=c.obj(&[]);c.set(v_obj_467,S("brand"),c.method(this,S("deviceBrand"),&[])?)?;
c.set(v_obj_467,S("name"),c.method(this,S("displayName"),&[])?)?;
c.set(v_obj_467,S("ui"),c.obj(&[(S("family"),S("attackshark")),
(S("settingsReady"),B(true)),
(S("hideUnsupportedPollingRates"),B(true)),
(S("hideProcessingCard"),B(false)),
(S("showAdvancedSection"),B(true)),
(S("forceShowBattery"),c.method(this,S("isWireless"),&[])?),
(S("dpiStageEditor"),c.obj(&[(S("maxStages"),c.load("m_compx_x3_config",super::m_compx_x3_config::init,"X3_MAX_STAGES")?),
(S("countEditable"),B(true)),
(S("minDpi"),c.load("m_compx_x3_config",super::m_compx_x3_config::init,"X3_DPI_MIN")?),
(S("maxDpi"),c.load("m_compx_x3_config",super::m_compx_x3_config::init,"X3_DPI_MAX")?),
(S("stepDpi"),c.load("m_compx_x3_config",super::m_compx_x3_config::init,"X3_DPI_STEP")?)]))]))?;
c.set(v_obj_467,S("batteryPercent"),{let left='v_opt_468: {c.get({let optional=v_battery_466.get();if optional.nil(){break 'v_opt_468 U;}optional},S("percent"))?};if left.nil(){Null}else{left}})?;
c.set(v_obj_467,S("batteryVoltageMv"),{let left='v_opt_469: {c.get({let optional=v_battery_466.get();if optional.nil(){break 'v_opt_469 U;}optional},S("voltageMv"))?};if left.nil(){Null}else{left}})?;
c.set(v_obj_467,S("batteryState"),{if c.truth(v_battery_466.get()){{if c.truth(c.get(v_battery_466.get(),S("charging"))?){S("Charging")}else{S("Discharging")}}}else{S("Unknown")}})?;
c.copy(v_obj_467,c.method(this,S("x3Fields"),&[c.get(v_state_465.get(),S("settings"))?])?)?;
c.set(v_obj_467,S("supportedPollingRates"),c.list(&{let mut v_v_470=Vec::new();v_v_470.extend(c.items(c.load("m_drivers_attackshark_hid",super::m_drivers_attackshark_hid::init,"X3_POLLING_RATES")?)?);v_v_470}))?;
c.set(v_obj_467,S("supportedLiftOffDistances"),c.list(&{let mut v_v_471=Vec::new();v_v_471.extend(c.items(c.load("m_drivers_attackshark_hid",super::m_drivers_attackshark_hid::init,"X3_LOD")?)?);v_v_471}))?;
c.set(v_obj_467,S("activeProfile"),Null)?;
c.set(v_obj_467,S("connectionType"),{if c.truth(c.method(this,S("isWireless"),&[])?){S("Wireless")}else{S("Wired")}})?;
c.set(v_obj_467,S("firmware"),c.list(&[]))?;v_obj_467})?});
}
Ok(U)
}
// AttackSharkHidClient_getButtonOptions @ 1621
fn v_AttackSharkHidClient_getButtonOptions_472(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

if c.truth(c.get(this,S("paw3395Active"))?){return Ok(c.method(c.global("Object"),S("keys"),&[c.load("m_compx_paw3395_config",super::m_compx_paw3395_config::init,"PAW3395_BUTTON_ACTIONS")?])?);}
if c.truth(c.get(this,S("x11ReadBack"))?){return Ok(c.method(c.global("Object"),S("keys"),&[c.load("m_drivers_attackshark_hid",super::m_drivers_attackshark_hid::init,"X11_BUTTON_ACTIONS")?])?);}
return Ok(c.list(&{let mut v_v_473=Vec::new();v_v_473.extend(c.items(c.load("m_compx_x3_config",super::m_compx_x3_config::init,"X3_BUTTON_OPTIONS")?)?);v_v_473}));
}
Ok(U)
}
// callback @ 1645
fn v_callback_486(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_entry_487=Cell::new(U);
store(&v_entry_487,arg(args,0));
Ok(c.list(&[c.get(v_entry_487.get(),D(0.0))?,c.get(v_entry_487.get(),D(1.0))?,c.get(v_entry_487.get(),D(2.0))?]))
}
// callback @ 1647
fn v_callback_488(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_next_485=caps[0];
let v_idx_489=Cell::new(U);
store(&v_idx_489,arg(args,0));
Ok(B(c.eq(c.get(c.get(c.val(v_next_485),v_idx_489.get())?,D(0.0))?,D(2.0))))
}
// callback @ 1637
fn v_callback_482(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_session_479=caps[0];
let v_mapping_481=caps[1];
let v_slot_480=caps[2];


{
let v_state_483=Cell::new(U);
let v_current_484=Cell::new(U);
let v_next_485=c.slot(U);
let _=c.method(this,S("assertPaw3395Session"),&[c.val(v_session_479)])?;
store(&v_state_483,c.method(this,S("paw3395WirelessState"),&[])?);
store(&v_current_484,{let left=c.get(v_state_483.get(),S("buttons"))?;if left.nil(){c.wait(c.method(this,S("queryPaw3395Report"),&[c.load("m_compx_x11_config",super::m_compx_x11_config::init,"X11_BUTTON_REPORT_ID")?,D(1.0),c.load("m_compx_paw3395_config",super::m_compx_paw3395_config::init,"decodePaw3395ButtonReport")?,U,c.val(v_session_479)])?)?}else{left}});
let _=c.method(this,S("assertPaw3395Session"),&[c.val(v_session_479)])?;
if c.truth(B(!c.truth(v_current_484.get()))){return Err(c.new_(c.global("Error"),&[S("Wake the mouse to read its button map, or use Reset to default.")])?);}
c.assign(v_next_485,c.method(v_current_484.get(),S("map"),&[c.func(v_callback_486,false,Some(this),&[])])?);
let _={let obj=c.val(v_next_485);let key=c.val(v_slot_480);c.set(obj,key,c.val(v_mapping_481))?};
if c.truth(B(!c.truth(c.method(c.method(c.global("Object"),S("values"),&[c.load("m_compx_paw3395_config",super::m_compx_paw3395_config::init,"PAW3395_BUTTON_SLOTS")?])?,S("some"),&[c.func(v_callback_488,false,Some(this),&[v_next_485])])?))){{

return Err(c.new_(c.global("Error"),&[S("Keep Left Click assigned to at least one mouse button.")])?);
}}
{let result=match (||->Result<Flow,V>{{

let _=c.wait(c.method(this,S("sendX11Confirmed"),&[c.call(c.load("m_compx_x11_config",super::m_compx_x11_config::init,"buildX11ButtonReport")?,U,&[c.val(v_next_485)])?,D(3.0),c.load("m_vortexseries_index",super::m_vortexseries_index::init,"VORTEXSERIES_IGNIX_F3_PRO_MODEL_ID")?,c.val(v_session_479)])?)?;
}Ok(Flow::Next)})(){Err(caught)=>(||->Result<Flow,V>{let v_error_490=Cell::new(U);store(&v_error_490,caught);{

if c.truth(B(c.eq(c.get(this,S("paw3395SessionId"))?,c.val(v_session_479)))){{

let _={let obj=v_state_483.get();let key=S("buttons");c.set(obj,key,Null)?};
let _={let obj=v_state_483.get();let key=S("loaded");c.set(obj,key,B(false))?};
let _={let obj=v_state_483.get();let key=S("needsReconcile");c.set(obj,key,B(true))?};
let _=c.method(this,S("commitPaw3395WriteEpoch"),&[v_state_483.get()])?;
}}
return Err(v_error_490.get());
}Ok(Flow::Next)})(),other=>other};match result? {Flow::Next=>{},Flow::Return(v)=>{return Ok(v);},Flow::Break=>{unreachable!();},Flow::Continue=>{unreachable!();}}}
let _=c.method(this,S("assertPaw3395Session"),&[c.val(v_session_479)])?;
let _={let obj=v_state_483.get();let key=S("buttons");c.set(obj,key,c.val(v_next_485))?};
let _=c.method(this,S("commitPaw3395WriteEpoch"),&[v_state_483.get(),S("buttons")])?;
if c.truth(c.get(this,S("lastStatus"))?){let _=c.method(this,S("buildPaw3395Status"),&[])?;}
}
Ok(U)
}
// callback @ 1675
fn v_callback_493(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_mapping_492=caps[0];
let v_slot_491=caps[1];
let v_actions_494=Cell::new(U);
store(&v_actions_494,arg(args,0));
{

let _={let obj=v_actions_494.get();let key=c.val(v_slot_491);c.set(obj,key,c.val(v_mapping_492))?};
}
Ok(U)
}
// callback @ 1685
fn v_callback_495(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_slot_478=caps[0];
let v_index_477=caps[1];
let v_s_496=Cell::new(U);
store(&v_s_496,arg(args,0));
{

let _={let obj=c.get(v_s_496.get(),S("buttons"))?;let key=c.val(v_index_477);c.set(obj,key,c.val(v_slot_478))?};
}
Ok(U)
}
// AttackSharkHidClient_setButtonMapping @ 1628
fn v_AttackSharkHidClient_setButtonMapping_474(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_button_475=Cell::new(U);
let v_action_476=Cell::new(U);
store(&v_button_475,arg(args,0));
store(&v_action_476,arg(args,1));
{
let v_index_477=c.slot(U);
let v_slot_478=c.slot(U);
if c.truth(c.get(this,S("paw3395Active"))?){{
let v_session_479=c.slot(U);
let v_slot_480=c.slot(U);
let v_mapping_481=c.slot(U);
c.assign(v_session_479,c.get(this,S("paw3395SessionId"))?);
c.assign(v_slot_480,c.get(c.load("m_compx_paw3395_config",super::m_compx_paw3395_config::init,"PAW3395_BUTTON_SLOTS")?,v_button_475.get())?);
c.assign(v_mapping_481,{if c.truth(c.method(c.global("Object"),S("hasOwn"),&[c.load("m_compx_paw3395_config",super::m_compx_paw3395_config::init,"PAW3395_BUTTON_ACTIONS")?,v_action_476.get()])?){c.get(c.load("m_compx_paw3395_config",super::m_compx_paw3395_config::init,"PAW3395_BUTTON_ACTIONS")?,v_action_476.get())?}else{Null}});
if c.truth({let left=B(c.eq(c.val(v_slot_480),U));if !c.truth(left){B(!c.truth(c.val(v_mapping_481)))}else{left}}){return Err(c.new_(c.global("RangeError"),&[c.concat(&[S("Unsupported button \""),v_button_475.get(),S("\" or action \""),v_action_476.get(),S("\".")])])?);}
let _=c.wait(c.method(this,S("open"),&[])?)?;
let _=c.method(this,S("assertPaw3395Session"),&[c.val(v_session_479)])?;
let _=c.wait(c.method(this,S("exclusive"),&[c.func(v_callback_482,true,Some(this),&[v_session_479,v_mapping_481,v_slot_480])])?)?;
return Ok(U);
}}
if c.truth(c.get(this,S("x11ReadBack"))?){{
let v_slot_491=c.slot(U);
let v_mapping_492=c.slot(U);
c.assign(v_slot_491,c.get(c.load("m_compx_x11_config",super::m_compx_x11_config::init,"X11_BUTTON_SLOTS")?,v_button_475.get())?);
c.assign(v_mapping_492,{if c.truth(c.method(c.global("Object"),S("hasOwn"),&[c.load("m_drivers_attackshark_hid",super::m_drivers_attackshark_hid::init,"X11_BUTTON_ACTIONS")?,v_action_476.get()])?){c.get(c.load("m_drivers_attackshark_hid",super::m_drivers_attackshark_hid::init,"X11_BUTTON_ACTIONS")?,v_action_476.get())?}else{Null}});
if c.truth({let left=B(c.eq(c.val(v_slot_491),U));if !c.truth(left){B(!c.truth(c.val(v_mapping_492)))}else{left}}){return Err(c.new_(c.global("RangeError"),&[S("Unsupported X11 button or action.")])?);}
let _=c.wait(c.method(this,S("editX11Buttons"),&[c.func(v_callback_493,false,Some(this),&[v_mapping_492,v_slot_491])])?)?;
return Ok(U);
}}
let _=c.method(this,S("requireX3"),&[])?;
c.assign(v_index_477,c.get(c.load("m_compx_x3_config",super::m_compx_x3_config::init,"X3_BUTTON_SLOT")?,v_button_475.get())?);
if c.truth(B(c.eq(c.val(v_index_477),U))){return Err(c.new_(c.global("RangeError"),&[c.concat(&[S("Unknown X3 button: "),v_button_475.get(),S("")])])?);}
c.assign(v_slot_478,c.call(c.load("m_compx_x3_config",super::m_compx_x3_config::init,"x3ParseActionLabel")?,U,&[v_action_476.get()])?);
if c.truth(B(!c.truth(c.val(v_slot_478)))){return Err(c.new_(c.global("RangeError"),&[c.concat(&[S(""),v_action_476.get(),S(" is not an X3 button action.")])])?);}
let _=c.wait(c.method(this,S("applyX3"),&[c.func(v_callback_495,false,Some(this),&[v_slot_478,v_index_477])])?)?;
}
Ok(U)
}
// callback @ 1693
fn v_callback_502(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_modifiers_499=caps[0];
let v_usage_500=caps[1];
let v_slot_501=caps[2];
let v_actions_503=Cell::new(U);
store(&v_actions_503,arg(args,0));
{

let _={let obj=v_actions_503.get();let key=c.val(v_slot_501);c.set(obj,key,c.list(&[D(17.0),c.val(v_modifiers_499),c.val(v_usage_500)]))?};
}
Ok(U)
}
// AttackSharkHidClient_setX11KeyboardShortcut @ 1687
fn v_AttackSharkHidClient_setX11KeyboardShortcut_497(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_button_498=Cell::new(U);
let v_modifiers_499=c.slot(U);
let v_usage_500=c.slot(U);
store(&v_button_498,arg(args,0));
c.assign(v_modifiers_499,arg(args,1));
c.assign(v_usage_500,arg(args,2));
{
let v_slot_501=c.slot(U);
c.assign(v_slot_501,c.get(c.load("m_compx_x11_config",super::m_compx_x11_config::init,"X11_BUTTON_SLOTS")?,v_button_498.get())?);
if c.truth({let left={let left={let left={let left={let left={let left={let left=B(!c.truth(c.get(this,S("x11ReadBack"))?));if !c.truth(left){B(c.eq(c.val(v_slot_501),U))}else{left}};if !c.truth(left){B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[c.val(v_usage_500)])?))}else{left}};if !c.truth(left){B(c.cmp(c.val(v_usage_500),D(4.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(c.val(v_usage_500),D(231.0))>0.0)}else{left}};if !c.truth(left){B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[c.val(v_modifiers_499)])?))}else{left}};if !c.truth(left){B(c.cmp(c.val(v_modifiers_499),D(0.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(c.val(v_modifiers_499),D(15.0))>0.0)}else{left}}){{

return Err(c.new_(c.global("RangeError"),&[S("Invalid X11 button or keyboard shortcut.")])?);
}}
let _=c.wait(c.method(this,S("editX11Buttons"),&[c.func(v_callback_502,false,Some(this),&[v_modifiers_499,v_usage_500,v_slot_501])])?)?;
}
Ok(U)
}
// callback @ 1703
fn v_callback_509(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_entry_510=Cell::new(U);
store(&v_entry_510,arg(args,0));
Ok(c.list(&[c.get(v_entry_510.get(),D(0.0))?,c.get(v_entry_510.get(),D(1.0))?,c.get(v_entry_510.get(),D(2.0))?]))
}
// callback @ 1700
fn v_callback_506(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_session_505=caps[0];


{
let v_state_507=Cell::new(U);
let v_factory_508=Cell::new(U);
let _=c.method(this,S("assertPaw3395Session"),&[c.val(v_session_505)])?;
store(&v_state_507,c.method(this,S("paw3395WirelessState"),&[])?);
store(&v_factory_508,c.method(c.load("m_compx_paw3395_config",super::m_compx_paw3395_config::init,"PAW3395_FACTORY_BUTTONS")?,S("map"),&[c.func(v_callback_509,false,Some(this),&[])])?);
{let result=match (||->Result<Flow,V>{{

let _=c.wait(c.method(this,S("sendX11Confirmed"),&[c.call(c.load("m_compx_x11_config",super::m_compx_x11_config::init,"buildX11ButtonReport")?,U,&[v_factory_508.get()])?,D(3.0),c.load("m_vortexseries_index",super::m_vortexseries_index::init,"VORTEXSERIES_IGNIX_F3_PRO_MODEL_ID")?,c.val(v_session_505)])?)?;
}Ok(Flow::Next)})(){Err(caught)=>(||->Result<Flow,V>{let v_error_511=Cell::new(U);store(&v_error_511,caught);{

if c.truth(B(c.eq(c.get(this,S("paw3395SessionId"))?,c.val(v_session_505)))){{

let _={let obj=v_state_507.get();let key=S("buttons");c.set(obj,key,Null)?};
let _={let obj=v_state_507.get();let key=S("loaded");c.set(obj,key,B(false))?};
let _={let obj=v_state_507.get();let key=S("needsReconcile");c.set(obj,key,B(true))?};
let _=c.method(this,S("commitPaw3395WriteEpoch"),&[v_state_507.get()])?;
}}
return Err(v_error_511.get());
}Ok(Flow::Next)})(),other=>other};match result? {Flow::Next=>{},Flow::Return(v)=>{return Ok(v);},Flow::Break=>{unreachable!();},Flow::Continue=>{unreachable!();}}}
let _=c.method(this,S("assertPaw3395Session"),&[c.val(v_session_505)])?;
let _={let obj=v_state_507.get();let key=S("buttons");c.set(obj,key,v_factory_508.get())?};
let _=c.method(this,S("commitPaw3395WriteEpoch"),&[v_state_507.get(),S("buttons")])?;
if c.truth(c.get(this,S("lastStatus"))?){let _=c.method(this,S("buildPaw3395Status"),&[])?;}
}
Ok(U)
}
// callback @ 1725
fn v_callback_512(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(c.method(this,S("writeX11Buttons"),&[c.list(&{let mut v_v_513=Vec::new();v_v_513.extend(c.items(c.load("m_drivers_attackshark_hid",super::m_drivers_attackshark_hid::init,"X11_FACTORY_BUTTON_ACTIONS")?)?);v_v_513})])?)
}
// callback @ 1729
fn v_callback_516(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_b_517=Cell::new(U);
store(&v_b_517,arg(args,0));
Ok(c.list(&{let mut v_v_518=Vec::new();v_v_518.extend(c.items(v_b_517.get())?);v_v_518}))
}
// callback @ 1729
fn v_callback_514(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_s_515=Cell::new(U);
store(&v_s_515,arg(args,0));
{

let _={let obj=v_s_515.get();let key=S("buttons");c.set(obj,key,c.method(c.load("m_compx_x3_config",super::m_compx_x3_config::init,"X3_FACTORY_BUTTONS")?,S("map"),&[c.func(v_callback_516,false,Some(this),&[])])?)?};
}
Ok(U)
}
// AttackSharkHidClient_resetButtonMappings @ 1695
fn v_AttackSharkHidClient_resetButtonMappings_504(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

if c.truth(c.get(this,S("paw3395Active"))?){{
let v_session_505=c.slot(U);
c.assign(v_session_505,c.get(this,S("paw3395SessionId"))?);
let _=c.wait(c.method(this,S("open"),&[])?)?;
let _=c.method(this,S("assertPaw3395Session"),&[c.val(v_session_505)])?;
let _=c.wait(c.method(this,S("exclusive"),&[c.func(v_callback_506,true,Some(this),&[v_session_505])])?)?;
return Ok(U);
}}
if c.truth(c.get(this,S("x11ReadBack"))?){{

let _=c.wait(c.method(this,S("exclusive"),&[c.func(v_callback_512,false,Some(this),&[])])?)?;
return Ok(U);
}}
let _=c.method(this,S("requireX3"),&[])?;
let _=c.wait(c.method(this,S("applyX3"),&[c.func(v_callback_514,false,Some(this),&[])])?)?;
}
Ok(U)
}
// callback @ 1734
fn v_callback_522(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_chunks_521=caps[0];


{

{'v_loop_523: for elem in c.items(c.val(v_chunks_521))?{c.step()?;let v_chunk_524=Cell::new(U);store(&v_chunk_524,elem);'v_loop_523_next: {{

let _=c.wait(c.method(c.get(this,S("device"))?,S("sendFeatureReport"),&[c.get(v_chunk_524.get(),D(0.0))?,c.method(v_chunk_524.get(),S("slice"),&[D(1.0)])?])?)?;
let _=c.wait(c.method(this,S("delay"),&[{let left=c.get(this,S("x3BurstGapMs"))?;if left.nil(){c.load("m_compx_x3_config",super::m_compx_x3_config::init,"X3_MACRO_GAP_MS")?}else{left}}])?)?;
}}}}
}
Ok(U)
}
// AttackSharkHidClient_uploadMacro @ 1731
fn v_AttackSharkHidClient_uploadMacro_519(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_macro_520=Cell::new(U);
store(&v_macro_520,arg(args,0));
{
let v_chunks_521=c.slot(U);
let _=c.method(this,S("requireX3"),&[])?;
c.assign(v_chunks_521,c.call(c.load("m_compx_x3_config",super::m_compx_x3_config::init,"buildX3MacroChunks")?,U,&[c.get(v_macro_520.get(),S("events"))?,{let left=c.get(v_macro_520.get(),S("slot"))?;if left.nil(){D(2.0)}else{left}}])?);
let _=c.wait(c.method(this,S("run"),&[c.func(v_callback_522,true,Some(this),&[v_chunks_521])])?)?;
}
Ok(U)
}
// callback @ 1749
fn v_callback_533(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_enabled_529=caps[0];
let v_index_534=Cell::new(U);
store(&v_index_534,arg(args,0));
Ok(B(!c.truth(c.method(c.val(v_enabled_529),S("includes"),&[v_index_534.get()])?)))
}
// callback @ 1748
fn v_callback_535(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v___536=Cell::new(U);
let v_i_537=Cell::new(U);
store(&v___536,arg(args,0));
store(&v_i_537,arg(args,1));
Ok(v_i_537.get())
}
// callback @ 1756
fn v_callback_541(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_mask_542=Cell::new(U);
let v_index_543=Cell::new(U);
store(&v_mask_542,arg(args,0));
store(&v_index_543,arg(args,1));
Ok(D((c.int(v_mask_542.get())|c.int(D((c.int(D(1.0))<<(c.int(v_index_543.get())&31))as f64)))as f64))
}
// callback @ 1746
fn v_callback_527(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_count_526=caps[0];
let v_draft_528=Cell::new(U);
store(&v_draft_528,arg(args,0));
{
let v_enabled_529=c.slot(U);
let v_disabled_530=Cell::new(U);
let v_next_531=Cell::new(U);
let v_stageBits_532=Cell::new(U);
c.assign(v_enabled_529,c.call(c.load("m_drivers_attackshark_hid",super::m_drivers_attackshark_hid::init,"paw3395EnabledStages")?,U,&[v_draft_528.get()])?);
store(&v_disabled_530,c.method(c.method(c.global("Array"),S("from"),&[c.obj(&[(S("length"),c.load("m_compx_paw3395_config",super::m_compx_paw3395_config::init,"PAW3395_DPI_STAGE_COUNT")?)]),c.func(v_callback_535,false,Some(this),&[])])?,S("filter"),&[c.func(v_callback_533,false,Some(this),&[v_enabled_529])])?);
store(&v_next_531,c.method(c.list(&{let mut v_v_538=Vec::new();v_v_538.extend(c.items(c.val(v_enabled_529))?);v_v_538.extend(c.items(v_disabled_530.get())?);v_v_538}),S("slice"),&[D(0.0),c.val(v_count_526)])?);
{'v_loop_539: for elem in c.items(v_next_531.get())?{c.step()?;let v_index_540=Cell::new(U);store(&v_index_540,elem);'v_loop_539_next: {{

if c.truth(B(!c.truth(c.get(c.get(v_draft_528.get(),S("stages"))?,v_index_540.get())?))){let _={let obj=c.get(v_draft_528.get(),S("stages"))?;let key=v_index_540.get();c.set(obj,key,{let left=c.get(c.load("m_compx_paw3395_config",super::m_compx_paw3395_config::init,"PAW3395_DPI_DEFAULT_STAGES")?,v_index_540.get())?;if left.nil(){D(1600.0)}else{left}})?};}
}}}}
store(&v_stageBits_532,D(c.num(D((c.int(D(1.0))<<(c.int(c.load("m_compx_paw3395_config",super::m_compx_paw3395_config::init,"PAW3395_DPI_STAGE_COUNT")?)&31))as f64))-c.num(D(1.0))));
let _={let obj=v_draft_528.get();let key=S("enabledMask");c.set(obj,key,c.method(v_next_531.get(),S("reduce"),&[c.func(v_callback_541,false,Some(this),&[]),D((c.int(c.get(v_draft_528.get(),S("enabledMask"))?)&c.int(D((!c.int(v_stageBits_532.get()))as f64)))as f64)])?)?};
if c.truth(B(!c.truth(c.method(v_next_531.get(),S("includes"),&[D(c.num(c.get(v_draft_528.get(),S("activeStage"))?)-c.num(D(1.0)))])?))){let _={let obj=v_draft_528.get();let key=S("activeStage");c.set(obj,key,c.add(c.get(v_next_531.get(),D(c.num(c.get(v_next_531.get(),S("length"))?)-c.num(D(1.0))))?,D(1.0)))?};}
return Ok(c.val(v_count_526));
}
Ok(U)
}
// callback @ 1770
fn v_callback_550(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_enabled_546=caps[0];
let v_index_551=Cell::new(U);
store(&v_index_551,arg(args,0));
Ok(B(!c.truth(c.method(c.val(v_enabled_546),S("includes"),&[v_index_551.get()])?)))
}
// callback @ 1770
fn v_callback_552(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v___553=Cell::new(U);
let v_index_554=Cell::new(U);
store(&v___553,arg(args,0));
store(&v_index_554,arg(args,1));
Ok(v_index_554.get())
}
// callback @ 1777
fn v_callback_558(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_mask_559=Cell::new(U);
let v_index_560=Cell::new(U);
store(&v_mask_559,arg(args,0));
store(&v_index_560,arg(args,1));
Ok(D((c.int(v_mask_559.get())|c.int(D((c.int(D(1.0))<<(c.int(v_index_560.get())&31))as f64)))as f64))
}
// callback @ 1766
fn v_callback_544(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_count_526=caps[0];
let v_state_545=Cell::new(U);
store(&v_state_545,arg(args,0));
{
let v_enabled_546=c.slot(U);
let v_disabled_547=Cell::new(U);
let v_next_548=Cell::new(U);
let v_stageMask_549=Cell::new(U);
if c.truth(B(!c.truth(c.get(v_state_545.get(),S("base"))?))){return Err(c.new_(c.global("Error"),&[S("The mouse did not return its DPI table.")])?);}
c.assign(v_enabled_546,c.call(c.load("m_drivers_attackshark_hid",super::m_drivers_attackshark_hid::init,"x11EnabledStages")?,U,&[v_state_545.get()])?);
store(&v_disabled_547,c.method(c.method(c.get(v_state_545.get(),S("stages"))?,S("map"),&[c.func(v_callback_552,false,Some(this),&[])])?,S("filter"),&[c.func(v_callback_550,false,Some(this),&[v_enabled_546])])?);
store(&v_next_548,c.method(c.list(&{let mut v_v_555=Vec::new();v_v_555.extend(c.items(c.val(v_enabled_546))?);v_v_555.extend(c.items(v_disabled_547.get())?);v_v_555}),S("slice"),&[D(0.0),c.val(v_count_526)])?);
{'v_loop_556: for elem in c.items(v_next_548.get())?{c.step()?;let v_index_557=Cell::new(U);store(&v_index_557,elem);'v_loop_556_next: {{

if c.truth(B(c.eq(c.get(c.get(v_state_545.get(),S("stages"))?,v_index_557.get())?,D(0.0)))){let _={let obj=c.get(v_state_545.get(),S("stages"))?;let key=v_index_557.get();c.set(obj,key,c.get(c.load("m_compx_x11_dpi",super::m_compx_x11_dpi::init,"X11_DPI_DEFAULT_STAGES")?,v_index_557.get())?)?};}
}}}}
store(&v_stageMask_549,D(c.num(D((c.int(D(1.0))<<(c.int(c.load("m_compx_x11_dpi",super::m_compx_x11_dpi::init,"X11_DPI_STAGE_COUNT")?)&31))as f64))-c.num(D(1.0))));
let _={let obj=v_state_545.get();let key=S("enabledMask");c.set(obj,key,c.method(v_next_548.get(),S("reduce"),&[c.func(v_callback_558,false,Some(this),&[]),D((c.int(c.get(v_state_545.get(),S("enabledMask"))?)&c.int(D((!c.int(v_stageMask_549.get()))as f64)))as f64)])?)?};
if c.truth(B(!c.truth(c.method(v_next_548.get(),S("includes"),&[D(c.num(c.get(v_state_545.get(),S("activeStage"))?)-c.num(D(1.0)))])?))){let _={let obj=v_state_545.get();let key=S("activeStage");c.set(obj,key,c.add(c.method(v_next_548.get(),S("at"),&[D(-c.num(D(1.0)))])?,D(1.0)))?};}
let _=c.wait(c.method(this,S("writeX11Dpi"),&[])?)?;
return Ok(c.val(v_count_526));
}
Ok(U)
}
// callback @ 1790
fn v_callback_564(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_s_562=caps[0];
let v_last_563=caps[1];
let v___565=Cell::new(U);
let v_i_566=Cell::new(U);
store(&v___565,arg(args,0));
store(&v_i_566,arg(args,1));
Ok({let left=c.get(c.get(c.val(v_s_562),S("dpiStages"))?,v_i_566.get())?;if left.nil(){c.val(v_last_563)}else{left}})
}
// callback @ 1785
fn v_callback_561(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_count_526=caps[0];
let v_s_562=c.slot(U);
c.assign(v_s_562,arg(args,0));
{
let v_last_563=c.slot(U);
if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[c.val(v_count_526)])?));if !c.truth(left){B(c.cmp(c.val(v_count_526),D(1.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(c.val(v_count_526),c.load("m_compx_x3_config",super::m_compx_x3_config::init,"X3_MAX_STAGES")?)>0.0)}else{left}}){{

return Err(c.new_(c.global("RangeError"),&[c.concat(&[S("This mouse has 1 to "),c.load("m_compx_x3_config",super::m_compx_x3_config::init,"X3_MAX_STAGES")?,S(" DPI stages.")])])?);
}}
c.assign(v_last_563,{let left=c.get(c.get(c.val(v_s_562),S("dpiStages"))?,D(c.num(c.get(c.get(c.val(v_s_562),S("dpiStages"))?,S("length"))?)-c.num(D(1.0))))?;if left.nil(){D(800.0)}else{left}});
let _={let obj=c.val(v_s_562);let key=S("dpiStages");c.set(obj,key,c.method(c.global("Array"),S("from"),&[c.obj(&[(S("length"),c.val(v_count_526))]),c.func(v_callback_564,false,Some(this),&[v_s_562,v_last_563])])?)?};
let _={let obj=c.val(v_s_562);let key=S("activeStage");c.set(obj,key,c.method(c.global("Math"),S("min"),&[c.get(c.val(v_s_562),S("activeStage"))?,D(c.num(c.val(v_count_526))-c.num(D(1.0)))])?)?};
}
Ok(U)
}
// AttackSharkHidClient_setDpiStageCount @ 1741
fn v_AttackSharkHidClient_setDpiStageCount_525(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_count_526=c.slot(U);
c.assign(v_count_526,arg(args,0));
{

if c.truth(c.get(this,S("paw3395Active"))?){{

if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[c.val(v_count_526)])?));if !c.truth(left){B(c.cmp(c.val(v_count_526),D(1.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(c.val(v_count_526),c.load("m_compx_paw3395_config",super::m_compx_paw3395_config::init,"PAW3395_DPI_STAGE_COUNT")?)>0.0)}else{left}}){{

return Err(c.new_(c.global("RangeError"),&[c.concat(&[S("This mouse has 1 to "),c.load("m_compx_paw3395_config",super::m_compx_paw3395_config::init,"PAW3395_DPI_STAGE_COUNT")?,S(" DPI stages.")])])?);
}}
return Ok(c.method(this,S("editPaw3395Dpi"),&[c.func(v_callback_527,false,Some(this),&[v_count_526])])?);
}}
if c.truth({let left=c.get(this,S("x11ReadBack"))?;if c.truth(left){c.method(this,S("isWireless"),&[])?}else{left}}){{

if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[c.val(v_count_526)])?));if !c.truth(left){B(c.cmp(c.val(v_count_526),D(1.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(c.val(v_count_526),c.load("m_compx_x11_dpi",super::m_compx_x11_dpi::init,"X11_DPI_STAGE_COUNT")?)>0.0)}else{left}}){{

return Err(c.new_(c.global("RangeError"),&[c.concat(&[S("This mouse has 1 to "),c.load("m_compx_x11_dpi",super::m_compx_x11_dpi::init,"X11_DPI_STAGE_COUNT")?,S(" DPI stages.")])])?);
}}
return Ok(c.method(this,S("editX11"),&[c.func(v_callback_544,true,Some(this),&[v_count_526])])?);
}}
let _=c.method(this,S("requireX3"),&[])?;
let _=c.wait(c.method(this,S("applyX3"),&[c.func(v_callback_561,false,Some(this),&[v_count_526])])?)?;
return Ok(c.val(v_count_526));
}
Ok(U)
}
// callback @ 1801
fn v_callback_573(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_stage_568=caps[0];
let v_normalized_572=caps[1];
let v_draft_574=Cell::new(U);
store(&v_draft_574,arg(args,0));
{
let v_hw_575=Cell::new(U);
store(&v_hw_575,c.method(this,S("paw3395HardwareStage"),&[v_draft_574.get(),c.val(v_stage_568)])?);
let _={let obj=c.get(v_draft_574.get(),S("stageColors"))?;let key=v_hw_575.get();c.set(obj,key,c.val(v_normalized_572))?};
return Ok(c.val(v_normalized_572));
}
Ok(U)
}
// callback @ 1807
fn v_callback_576(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_match_570=caps[0];
let v_i_577=Cell::new(U);
store(&v_i_577,arg(args,0));
Ok(c.call(c.global("parseInt"),U,&[c.method(c.get(c.val(v_match_570),D(1.0))?,S("slice"),&[v_i_577.get(),c.add(v_i_577.get(),D(2.0))])?,D(16.0)])?)
}
// callback @ 1809
fn v_callback_578(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_stage_568=caps[0];
let v_rgb_571=caps[1];
let v_color_569=caps[2];
let v_state_579=Cell::new(U);
store(&v_state_579,arg(args,0));
{
let v_index_580=Cell::new(U);
if c.truth(B(!c.truth(c.get(v_state_579.get(),S("base"))?))){return Err(c.new_(c.global("Error"),&[S("The mouse did not return its DPI table.")])?);}
store(&v_index_580,c.method(this,S("x11HardwareStage"),&[v_state_579.get(),c.val(v_stage_568)])?);
let _={let obj=v_state_579.get();let key=S("base");c.set(obj,key,c.method(c.get(v_state_579.get(),S("base"))?,S("slice"),&[])?)?};
let _=c.method(c.get(v_state_579.get(),S("base"))?,S("set"),&[c.val(v_rgb_571),c.add(D(25.0),D(c.num(v_index_580.get())*c.num(D(3.0))))])?;
let _=c.wait(c.method(this,S("writeX11Dpi"),&[])?)?;
return Ok(c.method(c.val(v_color_569),S("toLowerCase"),&[])?);
}
Ok(U)
}
// callback @ 1820
fn v_callback_581(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_stage_568=caps[0];
let v_rgb_571=caps[1];
let v_s_582=Cell::new(U);
store(&v_s_582,arg(args,0));
{

let _=c.method(this,S("requireX3Stage"),&[v_s_582.get(),c.val(v_stage_568)])?;
let _={let obj=c.get(v_s_582.get(),S("stageColors"))?;let key=c.val(v_stage_568);c.set(obj,key,c.val(v_rgb_571))?};
}
Ok(U)
}
// AttackSharkHidClient_setDpiStageColor @ 1795
fn v_AttackSharkHidClient_setDpiStageColor_567(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_stage_568=c.slot(U);
let v_color_569=c.slot(U);
c.assign(v_stage_568,arg(args,0));
c.assign(v_color_569,arg(args,1));
{
let v_match_570=c.slot(U);
let v_rgb_571=c.slot(U);
c.assign(v_match_570,c.method(c.pattern("^#([0-9a-f]{6})$","i"),S("exec"),&[c.val(v_color_569)])?);
if c.truth(B(!c.truth(c.val(v_match_570)))){return Err(c.new_(c.global("TypeError"),&[S("DPI stage colour must be #rrggbb.")])?);}
if c.truth(c.get(this,S("paw3395Active"))?){{
let v_normalized_572=c.slot(U);
c.assign(v_normalized_572,c.method(c.val(v_color_569),S("toLowerCase"),&[])?);
return Ok(c.method(this,S("editPaw3395Dpi"),&[c.func(v_callback_573,false,Some(this),&[v_stage_568,v_normalized_572])])?);
}}
c.assign(v_rgb_571,c.method(c.list(&[D(0.0),D(2.0),D(4.0)]),S("map"),&[c.func(v_callback_576,false,Some(this),&[v_match_570])])?);
if c.truth(c.get(this,S("x11ReadBack"))?){{

return Ok(c.method(this,S("editX11"),&[c.func(v_callback_578,true,Some(this),&[v_stage_568,v_rgb_571,v_color_569])])?);
}}
let _=c.method(this,S("requireX3"),&[])?;
let _=c.wait(c.method(this,S("applyX3"),&[c.func(v_callback_581,false,Some(this),&[v_stage_568,v_rgb_571])])?)?;
return Ok(c.method(c.val(v_color_569),S("toLowerCase"),&[])?);
}
Ok(U)
}
// callback @ 1831
fn v_callback_587(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v___588=Cell::new(U);
let v_i_589=Cell::new(U);
store(&v___588,arg(args,0));
store(&v_i_589,arg(args,1));
Ok(D(c.num(c.add(v_i_589.get(),D(1.0)))*c.num(c.load("m_drivers_attackshark_hid",super::m_drivers_attackshark_hid::init,"X3_SLEEP_STEP_S")?)))
}
// AttackSharkHidClient_getSleepOptions @ 1826
fn v_AttackSharkHidClient_getSleepOptions_583(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

if c.truth(c.get(this,S("paw3395Active"))?){return Ok(c.list(&{let mut v_v_584=Vec::new();v_v_584.extend(c.items(c.load("m_compx_x11_config",super::m_compx_x11_config::init,"X11_SLEEP_OPTIONS")?)?);v_v_584}));}
if c.truth(c.get(this,S("x11ReadBack"))?){return Ok({if c.truth(B(!c.loose('v_opt_585: {c.get({let optional=c.get(this,S("lastStatus"))?;if optional.nil(){break 'v_opt_585 U;}optional},S("sleepTimeout"))?},Null))){c.list(&{let mut v_v_586=Vec::new();v_v_586.extend(c.items(c.load("m_compx_x11_config",super::m_compx_x11_config::init,"X11_SLEEP_OPTIONS")?)?);v_v_586})}else{c.list(&[])}});}
return Ok(c.method(c.global("Array"),S("from"),&[c.obj(&[(S("length"),D(60.0))]),c.func(v_callback_587,false,Some(this),&[])])?);
}
Ok(U)
}
// callback @ 1846
fn v_callback_592(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_seconds_591=caps[0];
let v_s_593=Cell::new(U);
store(&v_s_593,arg(args,0));
{

let _={let obj=v_s_593.get();let key=S("sleepMinutes");c.set(obj,key,D(c.num(c.val(v_seconds_591))/c.num(D(60.0))))?};
}
Ok(U)
}
// AttackSharkHidClient_setSleepTimeout @ 1833
fn v_AttackSharkHidClient_setSleepTimeout_590(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_seconds_591=c.slot(U);
c.assign(v_seconds_591,arg(args,0));
{

if c.truth(c.get(this,S("paw3395Active"))?){{

let _=c.wait(c.method(this,S("editPaw3395Power"),&[c.obj(&[(S("sleepSeconds"),c.val(v_seconds_591))])])?)?;
return Ok(c.val(v_seconds_591));
}}
if c.truth(c.get(this,S("x11ReadBack"))?){{

let _=c.wait(c.method(this,S("editX11Power"),&[c.obj(&[(S("sleepSeconds"),c.val(v_seconds_591))])])?)?;
return Ok(c.val(v_seconds_591));
}}
let _=c.method(this,S("requireX3"),&[])?;
if c.truth({let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[c.val(v_seconds_591)])?));if !c.truth(left){B(!c.eq(D(c.num(c.val(v_seconds_591))%c.num(c.load("m_drivers_attackshark_hid",super::m_drivers_attackshark_hid::init,"X3_SLEEP_STEP_S")?)),D(0.0)))}else{left}}){{

return Err(c.new_(c.global("RangeError"),&[S("Sleep time must be a multiple of 30 seconds.")])?);
}}
let _=c.wait(c.method(this,S("applyX3"),&[c.func(v_callback_592,false,Some(this),&[v_seconds_591])])?)?;
return Ok(c.val(v_seconds_591));
}
Ok(U)
}
// callback @ 1859
fn v_callback_596(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_minutes_595=caps[0];
let v_s_597=Cell::new(U);
store(&v_s_597,arg(args,0));
{

let _={let obj=v_s_597.get();let key=S("deepSleepMinutes");c.set(obj,key,c.val(v_minutes_595))?};
}
Ok(U)
}
// AttackSharkHidClient_setDeepSleepTimeout @ 1849
fn v_AttackSharkHidClient_setDeepSleepTimeout_594(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_minutes_595=c.slot(U);
c.assign(v_minutes_595,arg(args,0));
{

if c.truth(c.get(this,S("paw3395Active"))?){{

let _=c.wait(c.method(this,S("editPaw3395Power"),&[c.obj(&[(S("deepSleepMinutes"),c.val(v_minutes_595))])])?)?;
return Ok(c.val(v_minutes_595));
}}
if c.truth(c.get(this,S("x11ReadBack"))?){{

let _=c.wait(c.method(this,S("editX11Power"),&[c.obj(&[(S("deepSleepMinutes"),c.val(v_minutes_595))])])?)?;
return Ok(c.val(v_minutes_595));
}}
let _=c.method(this,S("requireX3"),&[])?;
let _=c.wait(c.method(this,S("applyX3"),&[c.func(v_callback_596,false,Some(this),&[v_minutes_595])])?)?;
return Ok(c.val(v_minutes_595));
}
Ok(U)
}
// AttackSharkHidClient_getDeepSleepTimeout @ 1862
fn v_AttackSharkHidClient_getDeepSleepTimeout_598(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

if c.truth(c.get(this,S("paw3395Active"))?){{

return Ok({let left='v_opt_599: {c.get({let optional=c.get(c.method(this,S("paw3395WirelessState"),&[])?,S("power"))?;if optional.nil(){break 'v_opt_599 U;}optional},S("deepSleepMinutes"))?};if left.nil(){D(10.0)}else{left}});
}}
if c.truth(c.get(this,S("x11ReadBack"))?){{

if c.truth(B(!c.truth(c.get(this,S("x11LastPower"))?))){return Err(c.new_(c.global("Error"),&[S("Load X11 settings to read its deep sleep timeout.")])?);}
return Ok(c.get(c.get(this,S("x11LastPower"))?,S("deepSleepMinutes"))?);
}}
return Ok(c.get(c.get(c.call(c.load("m_drivers_attackshark_hid",super::m_drivers_attackshark_hid::init,"x3StateFor")?,U,&[c.get(c.get(this,S("device"))?,S("productId"))?])?,S("settings"))?,S("deepSleepMinutes"))?);
}
Ok(U)
}
// AttackSharkHidClient_getDebounceMaxMs @ 1873
fn v_AttackSharkHidClient_getDebounceMaxMs_600(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(D(50.0));
}
Ok(U)
}
// callback @ 1881
fn v_callback_604(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v___605=Cell::new(U);
let v_i_606=Cell::new(U);
store(&v___605,arg(args,0));
store(&v_i_606,arg(args,1));
Ok(D(c.num(c.add(v_i_606.get(),D(1.0)))*c.num(D(2.0))))
}
// AttackSharkHidClient_getDebounceOptions @ 1876
fn v_AttackSharkHidClient_getDebounceOptions_601(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

if c.truth(c.get(this,S("paw3395Active"))?){return Ok(c.list(&{let mut v_v_602=Vec::new();v_v_602.extend(c.items(c.load("m_compx_x11_config",super::m_compx_x11_config::init,"X11_DEBOUNCE_OPTIONS")?)?);v_v_602}));}
if c.truth(c.get(this,S("x11ReadBack"))?){return Ok(c.list(&{let mut v_v_603=Vec::new();v_v_603.extend(c.items(c.load("m_compx_x11_config",super::m_compx_x11_config::init,"X11_DEBOUNCE_OPTIONS")?)?);v_v_603}));}
return Ok(c.method(c.global("Array"),S("from"),&[c.obj(&[(S("length"),D(25.0))]),c.func(v_callback_604,false,Some(this),&[])])?);
}
Ok(U)
}
// callback @ 1896
fn v_callback_609(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_ms_608=caps[0];
let v_s_610=Cell::new(U);
store(&v_s_610,arg(args,0));
{

let _={let obj=v_s_610.get();let key=S("debounceMs");c.set(obj,key,c.val(v_ms_608))?};
}
Ok(U)
}
// AttackSharkHidClient_setDebounceTime @ 1883
fn v_AttackSharkHidClient_setDebounceTime_607(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_ms_608=c.slot(U);
c.assign(v_ms_608,arg(args,0));
{

if c.truth(c.get(this,S("paw3395Active"))?){{

let _=c.wait(c.method(this,S("editPaw3395Power"),&[c.obj(&[(S("debounceMs"),c.val(v_ms_608))])])?)?;
return Ok(c.val(v_ms_608));
}}
if c.truth(c.get(this,S("x11ReadBack"))?){{

let _=c.wait(c.method(this,S("editX11Power"),&[c.obj(&[(S("debounceMs"),c.val(v_ms_608))])])?)?;
return Ok(c.val(v_ms_608));
}}
let _=c.method(this,S("requireX3"),&[])?;
if c.truth({let left={let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[c.val(v_ms_608)])?));if !c.truth(left){B(c.cmp(c.val(v_ms_608),D(2.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(c.val(v_ms_608),D(50.0))>0.0)}else{left}};if !c.truth(left){B(!c.eq(D(c.num(c.val(v_ms_608))%c.num(D(2.0))),D(0.0)))}else{left}}){{

return Err(c.new_(c.global("RangeError"),&[S("Debounce time must be an even 2 to 50 ms.")])?);
}}
let _=c.wait(c.method(this,S("applyX3"),&[c.func(v_callback_609,false,Some(this),&[v_ms_608])])?)?;
return Ok(c.val(v_ms_608));
}
Ok(U)
}
// callback @ 1904
fn v_callback_614(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_lod_612=caps[0];
let v_draft_615=Cell::new(U);
store(&v_draft_615,arg(args,0));
{

let _={let obj=v_draft_615.get();let key=S("lod");c.set(obj,key,c.val(v_lod_612))?};
return Ok(c.val(v_lod_612));
}
Ok(U)
}
// callback @ 1913
fn v_callback_616(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_index_613=caps[0];
let v_s_617=Cell::new(U);
store(&v_s_617,arg(args,0));
{

let _={let obj=v_s_617.get();let key=S("lod");c.set(obj,key,c.val(v_index_613))?};
}
Ok(U)
}
// AttackSharkHidClient_setLiftOffDistance @ 1899
fn v_AttackSharkHidClient_setLiftOffDistance_611(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_lod_612=c.slot(U);
c.assign(v_lod_612,arg(args,0));
{
let v_index_613=c.slot(U);
if c.truth(c.get(this,S("paw3395Active"))?){{

if c.truth({let left=B(!c.eq(c.val(v_lod_612),S("Low")));if c.truth(left){B(!c.eq(c.val(v_lod_612),S("High")))}else{left}}){{

return Err(c.new_(c.global("RangeError"),&[S("Lift-off distance must be Low (1 mm) or High (2 mm).")])?);
}}
return Ok(c.method(this,S("editPaw3395Dpi"),&[c.func(v_callback_614,false,Some(this),&[v_lod_612])])?);
}}
let _=c.method(this,S("requireX3"),&[])?;
c.assign(v_index_613,c.method(c.load("m_drivers_attackshark_hid",super::m_drivers_attackshark_hid::init,"X3_LOD")?,S("indexOf"),&[c.val(v_lod_612)])?);
if c.truth(B(c.cmp(c.val(v_index_613),D(0.0))<0.0)){return Err(c.new_(c.global("RangeError"),&[S("Lift-off distance must be Low (1 mm) or High (2 mm).")])?);}
let _=c.wait(c.method(this,S("applyX3"),&[c.func(v_callback_616,false,Some(this),&[v_index_613])])?)?;
return Ok(c.val(v_lod_612));
}
Ok(U)
}
// callback @ 1918
fn v_callback_620(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_enabled_619=caps[0];
let v_draft_621=Cell::new(U);
store(&v_draft_621,arg(args,0));
{

let _={let obj=v_draft_621.get();let key=S("motionSync");c.set(obj,key,c.val(v_enabled_619))?};
return Ok(c.val(v_enabled_619));
}
Ok(U)
}
// callback @ 1924
fn v_callback_622(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_enabled_619=caps[0];
let v_state_623=Cell::new(U);
store(&v_state_623,arg(args,0));
{

if c.truth(B(!c.truth(c.get(v_state_623.get(),S("base"))?))){return Err(c.new_(c.global("Error"),&[S("The mouse did not return its DPI table.")])?);}
let _={let obj=v_state_623.get();let key=S("motionSync");c.set(obj,key,c.val(v_enabled_619))?};
let _=c.wait(c.method(this,S("writeX11Dpi"),&[])?)?;
if c.truth(c.get(this,S("lastStatus"))?){let _={let obj=this;let key=S("lastStatus");c.set(obj,key,{let v_obj_624=c.obj(&[]);c.copy(v_obj_624,c.get(this,S("lastStatus"))?)?;
c.set(v_obj_624,S("motionSync"),c.val(v_enabled_619))?;v_obj_624})?};}
return Ok(c.val(v_enabled_619));
}
Ok(U)
}
// callback @ 1935
fn v_callback_625(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_enabled_619=caps[0];
let v_s_626=Cell::new(U);
store(&v_s_626,arg(args,0));
{

let _={let obj=v_s_626.get();let key=S("motionSync");c.set(obj,key,c.val(v_enabled_619))?};
}
Ok(U)
}
// AttackSharkHidClient_setMotionSync @ 1916
fn v_AttackSharkHidClient_setMotionSync_618(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_enabled_619=c.slot(U);
c.assign(v_enabled_619,arg(args,0));
{

if c.truth(c.get(this,S("paw3395Active"))?){{

return Ok(c.method(this,S("editPaw3395Dpi"),&[c.func(v_callback_620,false,Some(this),&[v_enabled_619])])?);
}}
if c.truth(c.get(this,S("x11ReadBack"))?){{

return Ok(c.method(this,S("editX11"),&[c.func(v_callback_622,true,Some(this),&[v_enabled_619])])?);
}}
let _=c.method(this,S("requireX3"),&[])?;
let _=c.wait(c.method(this,S("applyX3"),&[c.func(v_callback_625,false,Some(this),&[v_enabled_619])])?)?;
return Ok(c.val(v_enabled_619));
}
Ok(U)
}
// AttackSharkHidClient_assertPaw3395Session @ 1939
fn v_AttackSharkHidClient_assertPaw3395Session_627(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_session_628=Cell::new(U);
store(&v_session_628,arg(args,0));
{

if c.truth(B(!c.eq(c.get(this,S("paw3395SessionId"))?,v_session_628.get()))){{

return Err(c.new_(c.global("Error"),&[S("Device closed.")])?);
}}
}
Ok(U)
}
// callback @ 1956
fn v_callback_643(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_session_634=caps[0];


{

if c.truth(B(!c.eq(c.val(v_session_634),U))){let _=c.method(this,S("assertPaw3395Session"),&[c.val(v_session_634)])?;}
return Ok(c.method(c.get(this,S("device"))?,S("receiveFeatureReport"),&[c.load("m_compx_x11_config",super::m_compx_x11_config::init,"X11_QUERY_REPORT_ID")?])?);
}
Ok(U)
}
// callback @ 1965
fn v_callback_644(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_session_634=caps[0];
let v_reportId_630=caps[1];


{

if c.truth(B(!c.eq(c.val(v_session_634),U))){let _=c.method(this,S("assertPaw3395Session"),&[c.val(v_session_634)])?;}
return Ok(c.method(c.get(this,S("device"))?,S("receiveFeatureReport"),&[c.val(v_reportId_630)])?);
}
Ok(U)
}
// AttackSharkHidClient_queryPaw3395Report @ 1944
fn v_AttackSharkHidClient_queryPaw3395Report_629(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_reportId_630=c.slot(U);
let v_flag_631=Cell::new(U);
let v_decode_632=Cell::new(U);
let v_maxAttempts_633=Cell::new(U);
let v_session_634=c.slot(U);
c.assign(v_reportId_630,arg(args,0));
store(&v_flag_631,arg(args,1));
store(&v_decode_632,arg(args,2));
store(&v_maxAttempts_633,arg(args,3));
c.assign(v_session_634,arg(args,4));
{
let v_request_635=Cell::new(U);
let v_wait_636=Cell::new(U);
let v_attempts_637=Cell::new(U);
store(&v_request_635,c.call(c.load("m_compx_paw3395_config",super::m_compx_paw3395_config::init,"buildPaw3395QueryRequest")?,U,&[c.val(v_reportId_630),v_flag_631.get()])?);
store(&v_wait_636,{let left=c.get(this,S("x11QueryWaitMs"))?;if left.nil(){c.load("m_drivers_attackshark_hid",super::m_drivers_attackshark_hid::init,"PAW3395_WIRELESS_QUERY_WAIT_MS")?}else{left}});
store(&v_attempts_637,{let left=v_maxAttempts_633.get();if left.nil(){{if c.truth(B(c.eq(c.get(this,S("x11QueryWaitMs"))?,U))){c.load("m_drivers_attackshark_hid",super::m_drivers_attackshark_hid::init,"PAW3395_WIRELESS_QUERY_ATTEMPTS")?}else{D(2.0)}}}else{left}});
{let v_attempt_639=Cell::new(U);store(&v_attempt_639,D(0.0));'v_loop_638: while c.truth(B(c.cmp(v_attempt_639.get(),v_attempts_637.get())<0.0)){c.step()?;'v_loop_638_next: {{

if c.truth(B(!c.eq(c.val(v_session_634),U))){let _=c.method(this,S("assertPaw3395Session"),&[c.val(v_session_634)])?;}
{let result=match (||->Result<Flow,V>{{
let v_ready_640=Cell::new(U);
let v_data_641=Cell::new(U);
let v_decoded_642=Cell::new(U);
let _=c.wait(c.method(this,S("sendConfigReport"),&[c.load("m_compx_x11_config",super::m_compx_x11_config::init,"X11_QUERY_REPORT_ID")?,v_request_635.get(),U,c.get(this,S("receiverWriteGapMs"))?,c.val(v_session_634)])?)?;
let _=c.wait(c.method(this,S("delay"),&[v_wait_636.get()])?)?;
if c.truth(B(!c.eq(c.val(v_session_634),U))){let _=c.method(this,S("assertPaw3395Session"),&[c.val(v_session_634)])?;}
store(&v_ready_640,c.method(this,S("copyView"),&[c.wait(c.method(this,S("run"),&[c.func(v_callback_643,false,Some(this),&[v_session_634])])?)?])?);
if c.truth(B(!c.truth(c.call(c.load("m_compx_x11_config",super::m_compx_x11_config::init,"x11QueryReady")?,U,&[v_ready_640.get()])?))){return Ok(Flow::Continue);}
if c.truth(B(!c.eq(c.val(v_session_634),U))){let _=c.method(this,S("assertPaw3395Session"),&[c.val(v_session_634)])?;}
store(&v_data_641,c.method(this,S("copyView"),&[c.wait(c.method(this,S("run"),&[c.func(v_callback_644,false,Some(this),&[v_session_634,v_reportId_630])])?)?])?);
store(&v_decoded_642,c.call(v_decode_632.get(),U,&[v_data_641.get()])?);
if c.truth(B(!c.eq(v_decoded_642.get(),Null))){return Ok(Flow::Return(v_decoded_642.get()));}
}Ok(Flow::Next)})(){Err(caught)=>(||->Result<Flow,V>{let v_error_645=Cell::new(U);store(&v_error_645,caught);{

if c.truth({let left=B(!c.eq(c.val(v_session_634),U));if c.truth(left){B(!c.eq(c.get(this,S("paw3395SessionId"))?,c.val(v_session_634)))}else{left}}){return Err(v_error_645.get());}
return Ok(Flow::Return(Null));
}Ok(Flow::Next)})(),other=>other};match result? {Flow::Next=>{},Flow::Return(v)=>{return Ok(v);},Flow::Break=>{break 'v_loop_638;},Flow::Continue=>{break 'v_loop_638_next;}}}
}}let _={let old=v_attempt_639.get();let new=c.add(old,D(1.0));store(&v_attempt_639,new);old};}}
return Ok(Null);
}
Ok(U)
}
// AttackSharkHidClient_applyPaw3395DpiReadBack @ 1982
fn v_AttackSharkHidClient_applyPaw3395DpiReadBack_646(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_state_647=Cell::new(U);
let v_dpi_648=Cell::new(U);
store(&v_state_647,arg(args,0));
store(&v_dpi_648,arg(args,1));
{

let _={let obj=v_state_647.get();let key=S("stages");c.set(obj,key,c.list(&{let mut v_v_649=Vec::new();v_v_649.extend(c.items(c.get(v_dpi_648.get(),S("stages"))?)?);v_v_649}))?};
let _={let obj=v_state_647.get();let key=S("stageColors");c.set(obj,key,c.list(&{let mut v_v_650=Vec::new();v_v_650.extend(c.items(c.get(v_dpi_648.get(),S("stageColors"))?)?);v_v_650}))?};
let _={let obj=v_state_647.get();let key=S("activeStage");c.set(obj,key,c.get(v_dpi_648.get(),S("activeStage"))?)?};
let _={let obj=v_state_647.get();let key=S("lod");c.set(obj,key,c.get(v_dpi_648.get(),S("lod"))?)?};
let _={let obj=v_state_647.get();let key=S("rippleControl");c.set(obj,key,c.get(v_dpi_648.get(),S("rippleControl"))?)?};
let _={let obj=v_state_647.get();let key=S("angleSnap");c.set(obj,key,c.get(v_dpi_648.get(),S("angleSnap"))?)?};
let _={let obj=v_state_647.get();let key=S("motionSync");c.set(obj,key,c.get(v_dpi_648.get(),S("motionSync"))?)?};
let _={let obj=v_state_647.get();let key=S("enabledMask");c.set(obj,key,c.get(v_dpi_648.get(),S("enabledMask"))?)?};
let _={let obj=v_state_647.get();let key=S("dpiBase");c.set(obj,key,c.get(v_dpi_648.get(),S("base"))?)?};
}
Ok(U)
}
// AttackSharkHidClient_invalidatePaw3395Blocks @ 1993
fn v_AttackSharkHidClient_invalidatePaw3395Blocks_651(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_state_652=Cell::new(U);
let v_keep_653=Cell::new(U);
store(&v_state_652,arg(args,0));
store(&v_keep_653,arg(args,1));
{

if c.truth(B(!c.eq(v_keep_653.get(),S("dpi")))){let _={let obj=v_state_652.get();let key=S("dpiBase");c.set(obj,key,U)?};}
if c.truth(B(!c.eq(v_keep_653.get(),S("polling")))){let _={let obj=v_state_652.get();let key=S("pollingKnown");c.set(obj,key,B(false))?};}
if c.truth(B(!c.eq(v_keep_653.get(),S("power")))){let _={let obj=v_state_652.get();let key=S("power");c.set(obj,key,Null)?};}
if c.truth(B(!c.eq(v_keep_653.get(),S("buttons")))){let _={let obj=v_state_652.get();let key=S("buttons");c.set(obj,key,Null)?};}
let _={let obj=v_state_652.get();let key=S("loaded");c.set(obj,key,c.call(c.global("Boolean"),U,&[{let left={let left={let left=c.get(v_state_652.get(),S("dpiBase"))?;if c.truth(left){c.get(v_state_652.get(),S("pollingKnown"))?}else{left}};if c.truth(left){c.get(v_state_652.get(),S("power"))?}else{left}};if c.truth(left){c.get(v_state_652.get(),S("buttons"))?}else{left}}])?)?};
}
Ok(U)
}
// AttackSharkHidClient_paw3395WirelessState @ 2004
fn v_AttackSharkHidClient_paw3395WirelessState_654(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_epoch_655=Cell::new(U);
store(&v_epoch_655,c.call(c.load("m_drivers_vortexseries_hid",super::m_drivers_vortexseries_hid::init,"getPaw3395ConfigEpoch")?,U,&[])?);
if c.truth(B(!c.eq(c.get(c.get(this,S("paw3395State"))?,S("configEpoch"))?,v_epoch_655.get()))){{

let _=c.method(this,S("invalidatePaw3395Blocks"),&[c.get(this,S("paw3395State"))?])?;
let _={let obj=c.get(this,S("paw3395State"))?;let key=S("lastLoadAttemptAt");c.set(obj,key,D(0.0))?};
let _={let obj=c.get(this,S("paw3395State"))?;let key=S("configEpoch");c.set(obj,key,v_epoch_655.get())?};
}}
return Ok(c.get(this,S("paw3395State"))?);
}
Ok(U)
}
// AttackSharkHidClient_commitPaw3395WriteEpoch @ 2013
fn v_AttackSharkHidClient_commitPaw3395WriteEpoch_656(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_state_657=Cell::new(U);
let v_keep_658=Cell::new(U);
store(&v_state_657,arg(args,0));
store(&v_keep_658,arg(args,1));
{

if c.truth(B(!c.eq(c.get(v_state_657.get(),S("configEpoch"))?,c.call(c.load("m_drivers_vortexseries_hid",super::m_drivers_vortexseries_hid::init,"getPaw3395ConfigEpoch")?,U,&[])?))){{

let _=c.method(this,S("invalidatePaw3395Blocks"),&[v_state_657.get(),v_keep_658.get()])?;
let _={let obj=v_state_657.get();let key=S("lastLoadAttemptAt");c.set(obj,key,D(0.0))?};
}}
let _={let obj=v_state_657.get();let key=S("configEpoch");c.set(obj,key,c.call(c.load("m_drivers_vortexseries_hid",super::m_drivers_vortexseries_hid::init,"bumpPaw3395ConfigEpoch")?,U,&[])?)?};
}
Ok(U)
}
// AttackSharkHidClient_shouldLoadPaw3395 @ 2020
fn v_AttackSharkHidClient_shouldLoadPaw3395_659(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_state_660=Cell::new(U);
store(&v_state_660,arg(args,0));
{

return Ok({let left=B(!c.truth(c.get(v_state_660.get(),S("loaded"))?));if c.truth(left){{let left={let left=c.get(v_state_660.get(),S("needsReconcile"))?;if !c.truth(left){B(c.eq(c.get(v_state_660.get(),S("lastLoadAttemptAt"))?,D(0.0)))}else{left}};if !c.truth(left){B(c.cmp(c.get(v_state_660.get(),S("activityAt"))?,c.get(v_state_660.get(),S("lastLoadAttemptAt"))?)>0.0)}else{left}}}else{left}});
}
Ok(U)
}
// AttackSharkHidClient_loadPaw3395WirelessState @ 2024
fn v_AttackSharkHidClient_loadPaw3395WirelessState_661(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_session_662=Cell::new(U);
store(&v_session_662,arg(args,0));
{
let v_state_663=Cell::new(U);
let v_retryProbe_664=Cell::new(U);
let _=c.method(this,S("assertPaw3395Session"),&[v_session_662.get()])?;
store(&v_state_663,c.method(this,S("paw3395WirelessState"),&[])?);
if c.truth(B(!c.truth(c.method(this,S("shouldLoadPaw3395"),&[v_state_663.get()])?))){return Ok(U);}
store(&v_retryProbe_664,{let left=B(c.cmp(c.get(v_state_663.get(),S("lastLoadAttemptAt"))?,D(0.0))>0.0);if c.truth(left){B(!c.truth(c.get(v_state_663.get(),S("needsReconcile"))?))}else{left}});
let _={let obj=v_state_663.get();let key=S("needsReconcile");c.set(obj,key,B(false))?};
let _={let obj=v_state_663.get();let key=S("lastLoadAttemptAt");c.set(obj,key,c.method(c.global("Math"),S("max"),&[c.method(c.global("Date"),S("now"),&[])?,c.get(v_state_663.get(),S("activityAt"))?])?)?};
if c.truth(B(!c.truth(c.get(v_state_663.get(),S("dpiBase"))?))){{
let v_probeAttempts_665=Cell::new(U);
let v_dpi_666=Cell::new(U);
store(&v_probeAttempts_665,{if c.truth(v_retryProbe_664.get()){D(1.0)}else{D(2.0)}});
store(&v_dpi_666,c.wait(c.method(this,S("queryPaw3395Report"),&[c.load("m_compx_paw3395_config",super::m_compx_paw3395_config::init,"PAW3395_DPI_REPORT_ID")?,D(1.0),c.load("m_compx_paw3395_config",super::m_compx_paw3395_config::init,"decodePaw3395DpiReport")?,v_probeAttempts_665.get(),v_session_662.get()])?)?);
let _=c.method(this,S("assertPaw3395Session"),&[v_session_662.get()])?;
if c.truth(B(!c.truth(v_dpi_666.get()))){return Ok(U);}
let _=c.method(this,S("applyPaw3395DpiReadBack"),&[v_state_663.get(),v_dpi_666.get()])?;
}}
if c.truth(B(!c.truth(c.get(v_state_663.get(),S("pollingKnown"))?))){{
let v_polling_667=Cell::new(U);
store(&v_polling_667,c.wait(c.method(this,S("queryPaw3395Report"),&[c.load("m_drivers_attackshark_hid",super::m_drivers_attackshark_hid::init,"POLLING_REPORT_ID")?,D(1.0),c.load("m_compx_paw3395_config",super::m_compx_paw3395_config::init,"decodePaw3395PollingReport")?,U,v_session_662.get()])?)?);
let _=c.method(this,S("assertPaw3395Session"),&[v_session_662.get()])?;
if c.truth(v_polling_667.get()){{

let _={let obj=v_state_663.get();let key=S("pollingRateHz");c.set(obj,key,c.get(v_polling_667.get(),S("wirelessHz"))?)?};
let _={let obj=v_state_663.get();let key=S("pollingRawByte");c.set(obj,key,c.get(v_polling_667.get(),S("rawByte"))?)?};
let _={let obj=v_state_663.get();let key=S("pollingKnown");c.set(obj,key,B(true))?};
}}
}}
if c.truth(B(!c.truth(c.get(v_state_663.get(),S("power"))?))){{
let v_power_668=Cell::new(U);
store(&v_power_668,c.wait(c.method(this,S("queryPaw3395Report"),&[c.load("m_compx_x11_config",super::m_compx_x11_config::init,"X11_POWER_REPORT_ID")?,D(1.0),c.load("m_compx_x11_config",super::m_compx_x11_config::init,"decodeX11PowerReport")?,U,v_session_662.get()])?)?);
let _=c.method(this,S("assertPaw3395Session"),&[v_session_662.get()])?;
if c.truth(v_power_668.get()){let _={let obj=v_state_663.get();let key=S("power");c.set(obj,key,v_power_668.get())?};}
}}
if c.truth(B(!c.truth(c.get(v_state_663.get(),S("buttons"))?))){{
let v_buttons_669=Cell::new(U);
store(&v_buttons_669,c.wait(c.method(this,S("queryPaw3395Report"),&[c.load("m_compx_x11_config",super::m_compx_x11_config::init,"X11_BUTTON_REPORT_ID")?,D(1.0),c.load("m_compx_paw3395_config",super::m_compx_paw3395_config::init,"decodePaw3395ButtonReport")?,U,v_session_662.get()])?)?);
let _=c.method(this,S("assertPaw3395Session"),&[v_session_662.get()])?;
if c.truth(v_buttons_669.get()){let _={let obj=v_state_663.get();let key=S("buttons");c.set(obj,key,v_buttons_669.get())?};}
}}
if c.truth(B(!c.truth(c.get(v_state_663.get(),S("firmwareVersion"))?))){{
let v_version_670=Cell::new(U);
store(&v_version_670,c.wait(c.method(this,S("queryPaw3395Report"),&[c.load("m_compx_x11_config",super::m_compx_x11_config::init,"X11_VERSION_REPORT_ID")?,D(0.0),c.load("m_compx_paw3395_config",super::m_compx_paw3395_config::init,"decodePaw3395VersionReport")?,U,v_session_662.get()])?)?);
let _=c.method(this,S("assertPaw3395Session"),&[v_session_662.get()])?;
if c.truth(v_version_670.get()){let _={let obj=v_state_663.get();let key=S("firmwareVersion");c.set(obj,key,c.concat(&[S("Firmware 0x"),c.get(v_version_670.get(),S("versionHex"))?,S("")]))?};}
}}
let _={let obj=v_state_663.get();let key=S("loaded");c.set(obj,key,c.call(c.global("Boolean"),U,&[{let left={let left={let left=c.get(v_state_663.get(),S("dpiBase"))?;if c.truth(left){c.get(v_state_663.get(),S("pollingKnown"))?}else{left}};if c.truth(left){c.get(v_state_663.get(),S("power"))?}else{left}};if c.truth(left){c.get(v_state_663.get(),S("buttons"))?}else{left}}])?)?};
}
Ok(U)
}
// callback @ 2077
fn v_callback_686(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_state_672=caps[0];
let v_index_687=Cell::new(U);
store(&v_index_687,arg(args,0));
Ok({let left={let left=c.get(c.get(c.val(v_state_672),S("stages"))?,v_index_687.get())?;if left.nil(){c.get(c.load("m_compx_paw3395_config",super::m_compx_paw3395_config::init,"PAW3395_DPI_DEFAULT_STAGES")?,v_index_687.get())?}else{left}};if left.nil(){D(1600.0)}else{left}})
}
// callback @ 2078
fn v_callback_688(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_state_672=caps[0];
let v_index_689=Cell::new(U);
store(&v_index_689,arg(args,0));
Ok({let left={let left=c.get(c.get(c.val(v_state_672),S("stageColors"))?,v_index_689.get())?;if left.nil(){c.get(c.load("m_compx_paw3395_config",super::m_compx_paw3395_config::init,"PAW3395_DPI_DEFAULT_COLORS")?,v_index_689.get())?}else{left}};if left.nil(){S("#ff0000")}else{left}})
}
// AttackSharkHidClient_buildPaw3395Status @ 2071
fn v_AttackSharkHidClient_buildPaw3395Status_671(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_state_672=c.slot(U);
let v_runtime_673=Cell::new(U);
let v_enabled_674=Cell::new(U);
let v_activeHwIndex_675=Cell::new(U);
let v_activeUiIndex_676=Cell::new(U);
let v_dpiStages_677=Cell::new(U);
let v_dpiStageColors_678=Cell::new(U);
let v_dpi_679=Cell::new(U);
let v_valuesVerified_680=Cell::new(U);
let v_buttonMappings_681=Cell::new(U);
let v_fixedButtons_682=Cell::new(U);
let v_cached_683=Cell::new(U);
let v_batteryPercent_684=Cell::new(U);
let v_batteryCharging_685=Cell::new(U);
c.assign(v_state_672,c.method(this,S("paw3395WirelessState"),&[])?);
store(&v_runtime_673,c.call(c.load("m_drivers_attackshark_hid",super::m_drivers_attackshark_hid::init,"x11RuntimeFor")?,U,&[c.get(c.get(this,S("device"))?,S("productId"))?])?);
store(&v_enabled_674,c.call(c.load("m_drivers_attackshark_hid",super::m_drivers_attackshark_hid::init,"paw3395EnabledStages")?,U,&[c.val(v_state_672)])?);
store(&v_activeHwIndex_675,D(c.num(c.get(c.val(v_state_672),S("activeStage"))?)-c.num(D(1.0))));
store(&v_activeUiIndex_676,c.method(c.global("Math"),S("max"),&[D(0.0),c.method(v_enabled_674.get(),S("indexOf"),&[v_activeHwIndex_675.get()])?])?);
store(&v_dpiStages_677,c.method(v_enabled_674.get(),S("map"),&[c.func(v_callback_686,false,Some(this),&[v_state_672])])?);
store(&v_dpiStageColors_678,c.method(v_enabled_674.get(),S("map"),&[c.func(v_callback_688,false,Some(this),&[v_state_672])])?);
store(&v_dpi_679,{let left={let left=c.get(v_dpiStages_677.get(),v_activeUiIndex_676.get())?;if left.nil(){c.get(v_dpiStages_677.get(),D(0.0))?}else{left}};if left.nil(){D(1600.0)}else{left}});
store(&v_valuesVerified_680,c.call(c.global("Boolean"),U,&[{let left=c.get(c.val(v_state_672),S("dpiBase"))?;if c.truth(left){c.get(c.val(v_state_672),S("pollingKnown"))?}else{left}}])?);
store(&v_buttonMappings_681,U);
store(&v_fixedButtons_682,U);
if c.truth(c.get(c.val(v_state_672),S("buttons"))?){{

let _={store(&v_buttonMappings_681,c.obj(&[]))};
let _={store(&v_fixedButtons_682,c.list(&[]))};
{'v_loop_690: for elem in c.items(c.method(c.global("Object"),S("entries"),&[c.load("m_compx_paw3395_config",super::m_compx_paw3395_config::init,"PAW3395_BUTTON_SLOTS")?])?)?{c.step()?;let v_name_691=Cell::new(U);
let v_slot_692=Cell::new(U);let v_v_693=elem;store(&v_name_691,c.get(v_v_693,D(0.0))?);store(&v_slot_692,c.get(v_v_693,D(1.0))?);'v_loop_690_next: {{
let v_label_694=Cell::new(U);
store(&v_label_694,c.call(c.load("m_compx_paw3395_config",super::m_compx_paw3395_config::init,"paw3395ActionLabel")?,U,&[c.get(c.get(c.val(v_state_672),S("buttons"))?,v_slot_692.get())?])?);
let _={let obj=v_buttonMappings_681.get();let key=v_name_691.get();c.set(obj,key,v_label_694.get())?};
if c.truth(B(c.eq(v_label_694.get(),S("Custom")))){let _=c.method(v_fixedButtons_682.get(),S("push"),&[v_name_691.get()])?;}
}}}}
}}
store(&v_cached_683,c.call(c.load("m_drivers_attackshark_hid",super::m_drivers_attackshark_hid::init,"freshBattery")?,U,&[c.get(v_runtime_673.get(),S("batteryPercent"))?,c.get(v_runtime_673.get(),S("batteryAt"))?])?);
store(&v_batteryPercent_684,{let left=v_cached_683.get();if left.nil(){c.call(c.load("m_drivers_attackshark_hid",super::m_drivers_attackshark_hid::init,"freshBattery")?,U,&[c.get(this,S("batteryPercent"))?,c.get(this,S("batteryAt"))?])?}else{left}});
store(&v_batteryCharging_685,{if c.truth(B(!c.eq(v_cached_683.get(),Null))){c.get(v_runtime_673.get(),S("batteryCharging"))?}else{c.get(this,S("batteryCharging"))?}});
return Ok({let obj=this;let key=S("lastStatus");c.set(obj,key,c.obj(&[(S("brand"),S("VortexSeries")),
(S("name"),c.method(this,S("displayName"),&[])?),
(S("ui"),c.obj(&[(S("family"),S("vortexseries")),
(S("settingsReady"),B(true)),
(S("valuesVerified"),v_valuesVerified_680.get()),
(S("hideUnsupportedPollingRates"),B(true)),
(S("hideProcessingCard"),B(false)),
(S("showAdvancedSection"),B(true)),
(S("forceShowBattery"),B(true)),
(S("statusNote"),{if c.truth(B(!c.truth(v_valuesVerified_680.get()))){S("Wake the mouse to load its wireless settings.")}else{U}}),
(S("dpiStageEditor"),c.obj(&[(S("maxStages"),c.load("m_compx_paw3395_config",super::m_compx_paw3395_config::init,"PAW3395_DPI_STAGE_COUNT")?),
(S("countEditable"),B(true)),
(S("minDpi"),c.load("m_compx_paw3395_config",super::m_compx_paw3395_config::init,"PAW3395_DPI_MIN")?),
(S("maxDpi"),c.load("m_compx_paw3395_config",super::m_compx_paw3395_config::init,"PAW3395_DPI_MAX")?),
(S("stepDpi"),c.load("m_compx_paw3395_config",super::m_compx_paw3395_config::init,"PAW3395_DPI_STEP")?),
(S("dpiValues"),c.load("m_compx_paw3395_config",super::m_compx_paw3395_config::init,"PAW3395_DPI_VALUES")?)]))])),
(S("batteryPercent"),v_batteryPercent_684.get()),
(S("batteryState"),{if c.truth(B(!c.eq(v_batteryPercent_684.get(),Null))){{if c.truth(v_batteryCharging_685.get()){S("Charging")}else{S("Discharging")}}}else{S("Unknown")}}),
(S("dpi"),v_dpi_679.get()),
(S("dpiStages"),v_dpiStages_677.get()),
(S("dpiStoredStages"),c.list(&{let mut v_v_695=Vec::new();v_v_695.extend(c.items(c.get(c.val(v_state_672),S("stages"))?)?);v_v_695})),
(S("dpiStageColors"),v_dpiStageColors_678.get()),
(S("activeDpiStage"),v_activeUiIndex_676.get()),
(S("pollingRateHz"),c.get(c.val(v_state_672),S("pollingRateHz"))?),
(S("supportedPollingRates"),c.list(&{let mut v_v_696=Vec::new();v_v_696.extend(c.items(c.load("m_compx_paw3395_config",super::m_compx_paw3395_config::init,"PAW3395_POLLING_RATES_WIRED")?)?);v_v_696})),
(S("liftOffDistance"),c.get(c.val(v_state_672),S("lod"))?),
(S("supportedLiftOffDistances"),c.list(&{let mut v_v_697=Vec::new();v_v_697.extend(c.items(c.load("m_compx_paw3395_config",super::m_compx_paw3395_config::init,"PAW3395_LOD_LEVELS")?)?);v_v_697})),
(S("motionSync"),c.get(c.val(v_state_672),S("motionSync"))?),
(S("angleSnapping"),c.get(c.val(v_state_672),S("angleSnap"))?),
(S("rippleControl"),c.get(c.val(v_state_672),S("rippleControl"))?),
(S("sleepTimeout"),{let left='v_opt_698: {c.get({let optional=c.get(c.val(v_state_672),S("power"))?;if optional.nil(){break 'v_opt_698 U;}optional},S("sleepSeconds"))?};if left.nil(){Null}else{left}}),
(S("deepSleepMinutes"),'v_opt_699: {c.get({let optional=c.get(c.val(v_state_672),S("power"))?;if optional.nil(){break 'v_opt_699 U;}optional},S("deepSleepMinutes"))?}),
(S("debounceMs"),{let left='v_opt_700: {c.get({let optional=c.get(c.val(v_state_672),S("power"))?;if optional.nil(){break 'v_opt_700 U;}optional},S("debounceMs"))?};if left.nil(){Null}else{left}}),
(S("buttonMappings"),v_buttonMappings_681.get()),
(S("buttonOptions"),{if c.truth(v_buttonMappings_681.get()){c.method(c.global("Object"),S("keys"),&[c.load("m_compx_paw3395_config",super::m_compx_paw3395_config::init,"PAW3395_BUTTON_ACTIONS")?])?}else{U}}),
(S("defaultButtonMappings"),{if c.truth(v_buttonMappings_681.get()){{let v_obj_701=c.obj(&[]);c.copy(v_obj_701,c.load("m_compx_paw3395_config",super::m_compx_paw3395_config::init,"PAW3395_DEFAULT_BUTTON_LABELS")?)?;v_obj_701}}else{U}}),
(S("fixedButtons"),{if c.truth({let left=v_fixedButtons_682.get();if c.truth(left){B(c.cmp(c.get(v_fixedButtons_682.get(),S("length"))?,D(0.0))>0.0)}else{left}}){v_fixedButtons_682.get()}else{U}}),
(S("activeProfile"),D(1.0)),
(S("connectionType"),S("Wireless")),
(S("firmware"),{if c.truth(c.get(c.val(v_state_672),S("firmwareVersion"))?){c.list(&[c.get(c.val(v_state_672),S("firmwareVersion"))?])}else{c.list(&[])}})]))?});
}
Ok(U)
}
// callback @ 2149
fn v_callback_705(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_session_703=caps[0];


{

let _=c.method(this,S("assertPaw3395Session"),&[c.val(v_session_703)])?;
let _=c.wait(c.method(this,S("loadPaw3395WirelessState"),&[c.val(v_session_703)])?)?;
}
Ok(U)
}
// AttackSharkHidClient_readPaw3395Status @ 2145
fn v_AttackSharkHidClient_readPaw3395Status_702(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_session_703=c.slot(U);
c.assign(v_session_703,arg(args,0));
{
let v_state_704=Cell::new(U);
let _=c.method(this,S("assertPaw3395Session"),&[c.val(v_session_703)])?;
store(&v_state_704,c.method(this,S("paw3395WirelessState"),&[])?);
if c.truth(c.method(this,S("shouldLoadPaw3395"),&[v_state_704.get()])?){{

let _=c.wait(c.method(this,S("exclusive"),&[c.func(v_callback_705,true,Some(this),&[v_session_703])])?)?;
}}
let _=c.method(this,S("assertPaw3395Session"),&[c.val(v_session_703)])?;
return Ok(c.method(this,S("buildPaw3395Status"),&[])?);
}
Ok(U)
}
// AttackSharkHidClient_paw3395HardwareStage @ 2157
fn v_AttackSharkHidClient_paw3395HardwareStage_706(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_state_707=Cell::new(U);
let v_uiStage_708=Cell::new(U);
store(&v_state_707,arg(args,0));
store(&v_uiStage_708,arg(args,1));
{
let v_enabled_709=Cell::new(U);
store(&v_enabled_709,c.call(c.load("m_drivers_attackshark_hid",super::m_drivers_attackshark_hid::init,"paw3395EnabledStages")?,U,&[v_state_707.get()])?);
if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_uiStage_708.get()])?));if !c.truth(left){B(c.cmp(v_uiStage_708.get(),D(0.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_uiStage_708.get(),c.get(v_enabled_709.get(),S("length"))?)>=0.0)}else{left}}){{

return Err(c.new_(c.global("RangeError"),&[c.concat(&[S("This mouse has no DPI stage "),c.add(v_uiStage_708.get(),D(1.0)),S(".")])])?);
}}
return Ok(c.get(v_enabled_709.get(),v_uiStage_708.get())?);
}
Ok(U)
}
// AttackSharkHidClient_writePaw3395Dpi @ 2164
fn v_AttackSharkHidClient_writePaw3395Dpi_710(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_draft_711=Cell::new(U);
let v_state_712=Cell::new(U);
let v_session_713=Cell::new(U);
store(&v_draft_711,arg(args,0));
store(&v_state_712,arg(args,1));
store(&v_session_713,arg(args,2));
{
let v_report_714=Cell::new(U);
store(&v_report_714,c.call(c.load("m_compx_paw3395_config",super::m_compx_paw3395_config::init,"buildPaw3395DpiReport")?,U,&[c.obj(&[(S("stages"),c.get(v_draft_711.get(),S("stages"))?),
(S("stageColors"),c.get(v_draft_711.get(),S("stageColors"))?),
(S("activeStage"),c.get(v_draft_711.get(),S("activeStage"))?),
(S("lod"),c.get(v_draft_711.get(),S("lod"))?),
(S("rippleControl"),c.get(v_draft_711.get(),S("rippleControl"))?),
(S("angleSnap"),c.get(v_draft_711.get(),S("angleSnap"))?),
(S("motionSync"),c.get(v_draft_711.get(),S("motionSync"))?),
(S("enabledMask"),c.get(v_draft_711.get(),S("enabledMask"))?),
(S("wired"),B(false)),
(S("base"),c.get(v_draft_711.get(),S("dpiBase"))?)])])?);
{let result=match (||->Result<Flow,V>{{

let _=c.wait(c.method(this,S("sendX11Confirmed"),&[v_report_714.get(),D(3.0),c.load("m_vortexseries_index",super::m_vortexseries_index::init,"VORTEXSERIES_IGNIX_F3_PRO_MODEL_ID")?,v_session_713.get()])?)?;
}Ok(Flow::Next)})(){Err(caught)=>(||->Result<Flow,V>{let v_error_715=Cell::new(U);store(&v_error_715,caught);{

if c.truth(B(c.eq(c.get(this,S("paw3395SessionId"))?,v_session_713.get()))){{

let _={let obj=v_state_712.get();let key=S("dpiBase");c.set(obj,key,U)?};
let _={let obj=v_state_712.get();let key=S("loaded");c.set(obj,key,B(false))?};
let _={let obj=v_state_712.get();let key=S("needsReconcile");c.set(obj,key,B(true))?};
let _=c.method(this,S("commitPaw3395WriteEpoch"),&[v_state_712.get()])?;
}}
return Err(v_error_715.get());
}Ok(Flow::Next)})(),other=>other};match result? {Flow::Next=>{},Flow::Return(v)=>{return Ok(v);},Flow::Break=>{unreachable!();},Flow::Continue=>{unreachable!();}}}
let _=c.method(this,S("assertPaw3395Session"),&[v_session_713.get()])?;
return Ok(c.method(v_report_714.get(),S("slice"),&[])?);
}
Ok(U)
}
// callback @ 2196
fn v_callback_719(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_session_718=caps[0];
let v_mutate_717=caps[1];


{
let v_state_720=Cell::new(U);
let v_draft_721=Cell::new(U);
let v_result_722=Cell::new(U);
let v_nextBase_723=Cell::new(U);
let _=c.method(this,S("assertPaw3395Session"),&[c.val(v_session_718)])?;
store(&v_state_720,c.method(this,S("paw3395WirelessState"),&[])?);
if c.truth(B(!c.truth(c.get(v_state_720.get(),S("dpiBase"))?))){{
let v_live_724=Cell::new(U);
store(&v_live_724,c.wait(c.method(this,S("queryPaw3395Report"),&[c.load("m_compx_paw3395_config",super::m_compx_paw3395_config::init,"PAW3395_DPI_REPORT_ID")?,D(1.0),c.load("m_compx_paw3395_config",super::m_compx_paw3395_config::init,"decodePaw3395DpiReport")?,U,c.val(v_session_718)])?)?);
let _=c.method(this,S("assertPaw3395Session"),&[c.val(v_session_718)])?;
if c.truth(B(!c.truth(v_live_724.get()))){return Err(c.new_(c.global("Error"),&[S("The mouse did not answer; move it to wake it up and try again.")])?);}
let _=c.method(this,S("applyPaw3395DpiReadBack"),&[v_state_720.get(),v_live_724.get()])?;
}}
store(&v_draft_721,{let v_obj_725=c.obj(&[]);c.copy(v_obj_725,v_state_720.get())?;
c.set(v_obj_725,S("stages"),c.list(&{let mut v_v_726=Vec::new();v_v_726.extend(c.items(c.get(v_state_720.get(),S("stages"))?)?);v_v_726}))?;
c.set(v_obj_725,S("stageColors"),c.list(&{let mut v_v_727=Vec::new();v_v_727.extend(c.items(c.get(v_state_720.get(),S("stageColors"))?)?);v_v_727}))?;
c.set(v_obj_725,S("dpiBase"),'v_opt_728: {{let recv=c.get(v_state_720.get(),S("dpiBase"))?;if recv.nil(){break 'v_opt_728 U;}c.method(recv,S("slice"),&[])?}})?;v_obj_725});
store(&v_result_722,c.call(c.val(v_mutate_717),U,&[v_draft_721.get()])?);
store(&v_nextBase_723,c.wait(c.method(this,S("writePaw3395Dpi"),&[v_draft_721.get(),v_state_720.get(),c.val(v_session_718)])?)?);
let _={let obj=v_state_720.get();let key=S("stages");c.set(obj,key,c.get(v_draft_721.get(),S("stages"))?)?};
let _={let obj=v_state_720.get();let key=S("stageColors");c.set(obj,key,c.get(v_draft_721.get(),S("stageColors"))?)?};
let _={let obj=v_state_720.get();let key=S("activeStage");c.set(obj,key,c.get(v_draft_721.get(),S("activeStage"))?)?};
let _={let obj=v_state_720.get();let key=S("lod");c.set(obj,key,c.get(v_draft_721.get(),S("lod"))?)?};
let _={let obj=v_state_720.get();let key=S("rippleControl");c.set(obj,key,c.get(v_draft_721.get(),S("rippleControl"))?)?};
let _={let obj=v_state_720.get();let key=S("angleSnap");c.set(obj,key,c.get(v_draft_721.get(),S("angleSnap"))?)?};
let _={let obj=v_state_720.get();let key=S("motionSync");c.set(obj,key,c.get(v_draft_721.get(),S("motionSync"))?)?};
let _={let obj=v_state_720.get();let key=S("enabledMask");c.set(obj,key,c.get(v_draft_721.get(),S("enabledMask"))?)?};
let _={let obj=v_state_720.get();let key=S("dpiBase");c.set(obj,key,v_nextBase_723.get())?};
let _=c.method(this,S("commitPaw3395WriteEpoch"),&[v_state_720.get(),S("dpi")])?;
if c.truth(c.get(this,S("lastStatus"))?){let _=c.method(this,S("buildPaw3395Status"),&[])?;}
return Ok(v_result_722.get());
}
Ok(U)
}
// AttackSharkHidClient_editPaw3395Dpi @ 2192
fn v_AttackSharkHidClient_editPaw3395Dpi_716(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_mutate_717=c.slot(U);
c.assign(v_mutate_717,arg(args,0));
{
let v_session_718=c.slot(U);
c.assign(v_session_718,c.get(this,S("paw3395SessionId"))?);
let _=c.wait(c.method(this,S("open"),&[])?)?;
let _=c.method(this,S("assertPaw3395Session"),&[c.val(v_session_718)])?;
return Ok(c.method(this,S("exclusive"),&[c.func(v_callback_719,true,Some(this),&[v_session_718,v_mutate_717])])?);
}
Ok(U)
}
// callback @ 2233
fn v_callback_732(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_session_731=caps[0];
let v_changes_730=caps[1];


{
let v_state_733=Cell::new(U);
let v_current_734=Cell::new(U);
let v_report_735=Cell::new(U);
let _=c.method(this,S("assertPaw3395Session"),&[c.val(v_session_731)])?;
store(&v_state_733,c.method(this,S("paw3395WirelessState"),&[])?);
store(&v_current_734,{let left=c.get(v_state_733.get(),S("power"))?;if left.nil(){c.wait(c.method(this,S("queryPaw3395Report"),&[c.load("m_compx_x11_config",super::m_compx_x11_config::init,"X11_POWER_REPORT_ID")?,D(1.0),c.load("m_compx_x11_config",super::m_compx_x11_config::init,"decodeX11PowerReport")?,U,c.val(v_session_731)])?)?}else{left}});
let _=c.method(this,S("assertPaw3395Session"),&[c.val(v_session_731)])?;
if c.truth(B(!c.truth(v_current_734.get()))){return Err(c.new_(c.global("Error"),&[S("The mouse did not return its power settings. Wake it and try again.")])?);}
store(&v_report_735,c.call(c.load("m_compx_x11_config",super::m_compx_x11_config::init,"buildX11PowerReport")?,U,&[c.get(v_current_734.get(),S("base"))?,c.val(v_changes_730),B(false)])?);
{let result=match (||->Result<Flow,V>{{

let _=c.wait(c.method(this,S("sendX11Confirmed"),&[v_report_735.get(),D(3.0),c.load("m_vortexseries_index",super::m_vortexseries_index::init,"VORTEXSERIES_IGNIX_F3_PRO_MODEL_ID")?,c.val(v_session_731)])?)?;
}Ok(Flow::Next)})(){Err(caught)=>(||->Result<Flow,V>{let v_error_736=Cell::new(U);store(&v_error_736,caught);{

if c.truth(B(c.eq(c.get(this,S("paw3395SessionId"))?,c.val(v_session_731)))){{

let _={let obj=v_state_733.get();let key=S("power");c.set(obj,key,Null)?};
let _={let obj=v_state_733.get();let key=S("loaded");c.set(obj,key,B(false))?};
let _={let obj=v_state_733.get();let key=S("needsReconcile");c.set(obj,key,B(true))?};
let _=c.method(this,S("commitPaw3395WriteEpoch"),&[v_state_733.get()])?;
}}
return Err(v_error_736.get());
}Ok(Flow::Next)})(),other=>other};match result? {Flow::Next=>{},Flow::Return(v)=>{return Ok(v);},Flow::Break=>{unreachable!();},Flow::Continue=>{unreachable!();}}}
let _=c.method(this,S("assertPaw3395Session"),&[c.val(v_session_731)])?;
let _={let obj=v_state_733.get();let key=S("power");c.set(obj,key,c.call(c.load("m_compx_x11_config",super::m_compx_x11_config::init,"decodeX11PowerReport")?,U,&[v_report_735.get()])?)?};
let _=c.method(this,S("commitPaw3395WriteEpoch"),&[v_state_733.get(),S("power")])?;
if c.truth(c.get(this,S("lastStatus"))?){let _=c.method(this,S("buildPaw3395Status"),&[])?;}
}
Ok(U)
}
// AttackSharkHidClient_editPaw3395Power @ 2229
fn v_AttackSharkHidClient_editPaw3395Power_729(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_changes_730=c.slot(U);
c.assign(v_changes_730,arg(args,0));
{
let v_session_731=c.slot(U);
c.assign(v_session_731,c.get(this,S("paw3395SessionId"))?);
let _=c.wait(c.method(this,S("open"),&[])?)?;
let _=c.method(this,S("assertPaw3395Session"),&[c.val(v_session_731)])?;
let _=c.wait(c.method(this,S("exclusive"),&[c.func(v_callback_732,true,Some(this),&[v_session_731,v_changes_730])])?)?;
}
Ok(U)
}
// callback @ 2268
fn v_callback_740(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_report_739=caps[0];


Ok(c.method(c.get(this,S("device"))?,S("sendFeatureReport"),&[c.load("m_drivers_attackshark_hid",super::m_drivers_attackshark_hid::init,"REPORT_ID_25A7")?,c.val(v_report_739)])?)
}
// AttackSharkHidClient_sendCmd25a7 @ 2266
fn v_AttackSharkHidClient_sendCmd25a7_737(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_cmd_738=Cell::new(U);
store(&v_cmd_738,arg(args,0));
{
let v_report_739=c.slot(U);
c.assign(v_report_739,c.call(c.load("m_drivers_attackshark_hid",super::m_drivers_attackshark_hid::init,"encodeReport25a7")?,U,&[v_cmd_738.get()])?);
let _=c.wait(c.method(this,S("run"),&[c.func(v_callback_740,false,Some(this),&[v_report_739])])?)?;
let _=c.wait(c.method(this,S("delay"),&[c.load("m_drivers_attackshark_hid",super::m_drivers_attackshark_hid::init,"CMD_DELAY_25A7_MS")?])?)?;
}
Ok(U)
}
// callback @ 2276
fn v_callback_744(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(c.method(c.get(this,S("device"))?,S("receiveFeatureReport"),&[c.load("m_drivers_attackshark_hid",super::m_drivers_attackshark_hid::init,"REPORT_ID_25A7")?])?)
}
// AttackSharkHidClient_askCmd25a7 @ 2274
fn v_AttackSharkHidClient_askCmd25a7_741(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_cmd_742=Cell::new(U);
store(&v_cmd_742,arg(args,0));
{
let v_reply_743=Cell::new(U);
let _=c.wait(c.method(this,S("sendCmd25a7"),&[v_cmd_742.get()])?)?;
store(&v_reply_743,c.wait(c.method(this,S("run"),&[c.func(v_callback_744,false,Some(this),&[])])?)?);
return Ok(c.method(this,S("copyView"),&[v_reply_743.get()])?);
}
Ok(U)
}
// AttackSharkHidClient_getFirmware25a7 @ 2283
fn v_AttackSharkHidClient_getFirmware25a7_745(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_resp_746=Cell::new(U);
let v_version_747=Cell::new(U);
store(&v_resp_746,c.wait(c.method(this,S("askCmd25a7"),&[c.new_(c.global("Uint8Array"),&[c.list(&[c.load("m_drivers_attackshark_hid",super::m_drivers_attackshark_hid::init,"FEA_CMD_GET_REV")?])])?])?)?);
if c.truth(B(!c.eq(c.get(v_resp_746.get(),D(0.0))?,c.load("m_drivers_attackshark_hid",super::m_drivers_attackshark_hid::init,"FEA_CMD_GET_REV")?))){return Ok(c.list(&[]));}
store(&v_version_747,D((c.int(c.get(v_resp_746.get(),D(1.0))?)|c.int(D((c.int(c.get(v_resp_746.get(),D(2.0))?)<<(c.int(D(8.0))&31))as f64)))as f64));
return Ok({if c.truth(B(!c.eq(v_version_747.get(),D(0.0)))){c.list(&[c.concat(&[S("v"),v_version_747.get(),S("")])])}else{c.list(&[])}});
}
Ok(U)
}
// AttackSharkHidClient_getDpi25a7 @ 2295
fn v_AttackSharkHidClient_getDpi25a7_748(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_profile_749=Cell::new(U);
store(&v_profile_749,arg(args,0));
{
let v_resp_750=Cell::new(U);
let v_activeIndex_751=Cell::new(U);
let v_slotCount_752=Cell::new(U);
let v_dpis_753=Cell::new(U);
store(&v_resp_750,c.wait(c.method(this,S("askCmd25a7"),&[c.new_(c.global("Uint8Array"),&[c.list(&[c.load("m_drivers_attackshark_hid",super::m_drivers_attackshark_hid::init,"FEA_CMD_GET_DPI")?,v_profile_749.get()])])?])?)?);
if c.truth(B(!c.eq(c.get(v_resp_750.get(),D(0.0))?,c.load("m_drivers_attackshark_hid",super::m_drivers_attackshark_hid::init,"FEA_CMD_GET_DPI")?))){return Ok(c.obj(&[(S("activeIndex"),D(0.0)),
(S("slots"),D(0.0)),
(S("dpis"),c.list(&[]))]));}
store(&v_activeIndex_751,{if c.truth(B(c.cmp(c.get(v_resp_750.get(),D(2.0))?,D(8.0))>0.0)){D(0.0)}else{c.get(v_resp_750.get(),D(2.0))?}});
store(&v_slotCount_752,c.get(v_resp_750.get(),D(3.0))?);
store(&v_dpis_753,c.list(&[]));
{let v_i_755=Cell::new(U);store(&v_i_755,D(0.0));'v_loop_754: while c.truth(B(c.cmp(v_i_755.get(),v_slotCount_752.get())<0.0)){c.step()?;'v_loop_754_next: {{
let v_x_756=Cell::new(U);
store(&v_x_756,D((c.int(c.get(v_resp_750.get(),c.add(D(8.0),D(c.num(v_i_755.get())*c.num(D(2.0)))))?)|c.int(D((c.int(c.get(v_resp_750.get(),c.add(D(9.0),D(c.num(v_i_755.get())*c.num(D(2.0)))))?)<<(c.int(D(8.0))&31))as f64)))as f64));
let _=c.method(v_dpis_753.get(),S("push"),&[v_x_756.get()])?;
}}let _={let old=v_i_755.get();let new=c.add(old,D(1.0));store(&v_i_755,new);old};}}
return Ok(c.obj(&[(S("activeIndex"),v_activeIndex_751.get()),
(S("slots"),v_slotCount_752.get()),
(S("dpis"),v_dpis_753.get())]));
}
Ok(U)
}
// AttackSharkHidClient_write25a7PollingRate @ 2311
fn v_AttackSharkHidClient_write25a7PollingRate_757(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_code_758=Cell::new(U);
store(&v_code_758,arg(args,0));
{

let _=c.wait(c.method(this,S("sendCmd25a7"),&[c.new_(c.global("Uint8Array"),&[c.list(&[c.load("m_drivers_attackshark_hid",super::m_drivers_attackshark_hid::init,"FEA_CMD_SET_REPORT_RATE")?,D(0.0),v_code_758.get()])])?])?)?;
}
Ok(U)
}
// AttackSharkHidClient_read25a7Status @ 2317
fn v_AttackSharkHidClient_read25a7Status_759(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_firmware_760=Cell::new(U);
let v_dpiResult_761=Cell::new(U);
let v_dpi_762=Cell::new(U);
let v_pollingRateHz_763=Cell::new(U);
store(&v_firmware_760,c.wait(c.method(this,S("getFirmware25a7"),&[])?)?);
store(&v_dpiResult_761,c.wait(c.method(this,S("getDpi25a7"),&[D(0.0)])?)?);
store(&v_dpi_762,{let left=c.get(c.get(v_dpiResult_761.get(),S("dpis"))?,c.get(v_dpiResult_761.get(),S("activeIndex"))?)?;if left.nil(){D(0.0)}else{left}});
store(&v_pollingRateHz_763,D(1000.0));
return Ok(c.obj(&[(S("pollingRateHz"),v_pollingRateHz_763.get()),
(S("dpi"),v_dpi_762.get()),
(S("firmware"),v_firmware_760.get())]));
}
Ok(U)
}
// AttackSharkHidClient_write1d57PollingRate @ 2328
fn v_AttackSharkHidClient_write1d57PollingRate_764(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_rateByte_765=Cell::new(U);
let v_confirm_766=Cell::new(U);
store(&v_rateByte_765,arg(args,0));
let v_v_767=arg(args,1);store(&v_confirm_766,if v_v_767.undef(){B(false)}else{v_v_767});
{
let v_report_768=Cell::new(U);
let _=c.wait(c.method(this,S("open"),&[])?)?;
store(&v_report_768,c.new_(c.global("Uint8Array"),&[c.list(&[c.load("m_drivers_attackshark_hid",super::m_drivers_attackshark_hid::init,"POLLING_REPORT_ID")?,D(9.0),D(1.0),v_rateByte_765.get(),D(c.num(D(255.0))-c.num(v_rateByte_765.get())),D(0.0),D(0.0),D(0.0),D(0.0)])])?);
if c.truth(v_confirm_766.get()){let _=c.wait(c.method(this,S("sendX11Confirmed"),&[v_report_768.get()])?)?;}else{let _=c.wait(c.method(this,S("sendConfigReport"),&[c.load("m_drivers_attackshark_hid",super::m_drivers_attackshark_hid::init,"POLLING_REPORT_ID")?,c.method(v_report_768.get(),S("subarray"),&[D(1.0)])?])?)?;}
let _=c.wait(c.method(this,S("delay"),&[c.load("m_drivers_attackshark_hid",super::m_drivers_attackshark_hid::init,"CMD_DELAY_MS")?])?)?;
}
Ok(U)
}
// callback @ 2341
fn v_callback_775(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_req_770=caps[0];


Ok(c.method(c.get(this,S("device"))?,S("sendFeatureReport"),&[c.load("m_drivers_attackshark_hid",super::m_drivers_attackshark_hid::init,"DPI_READ_REPORT_ID")?,c.val(v_req_770)])?)
}
// callback @ 2343
fn v_callback_776(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(c.method(c.get(this,S("device"))?,S("receiveFeatureReport"),&[c.load("m_drivers_attackshark_hid",super::m_drivers_attackshark_hid::init,"POLLING_REPORT_ID")?])?)
}
// callback @ 2346
fn v_callback_777(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_rateByte_773=caps[0];
let v_code_778=Cell::new(U);
let v_v_779=arg(args,0);store(&v_code_778,c.get(v_v_779,D(0.0))?);
Ok(B(c.eq(v_code_778.get(),c.val(v_rateByte_773))))
}
// AttackSharkHidClient_read1d57PollingRate @ 2337
fn v_AttackSharkHidClient_read1d57PollingRate_769(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_req_770=c.slot(U);
let v_reply_771=Cell::new(U);
let v_data_772=Cell::new(U);
let v_rateByte_773=c.slot(U);
let v_match_774=Cell::new(U);
let _=c.wait(c.method(this,S("open"),&[])?)?;
c.assign(v_req_770,c.new_(c.global("Uint8Array"),&[c.list(&[c.load("m_drivers_attackshark_hid",super::m_drivers_attackshark_hid::init,"POLLING_REPORT_ID")?,D(0.0),D(1.0),D(0.0),D(0.0),D(0.0),D(0.0),D(0.0)])])?);
let _=c.wait(c.method(this,S("run"),&[c.func(v_callback_775,false,Some(this),&[v_req_770])])?)?;
let _=c.wait(c.method(this,S("delay"),&[c.load("m_drivers_attackshark_hid",super::m_drivers_attackshark_hid::init,"CMD_DELAY_MS")?])?)?;
store(&v_reply_771,c.wait(c.method(this,S("run"),&[c.func(v_callback_776,false,Some(this),&[])])?)?);
store(&v_data_772,c.method(this,S("copyView"),&[v_reply_771.get()])?);
c.assign(v_rateByte_773,c.get(v_data_772.get(),D(2.0))?);
store(&v_match_774,c.method(c.load("m_drivers_attackshark_hid",super::m_drivers_attackshark_hid::init,"POLLING_RATES_1D57")?,S("find"),&[c.func(v_callback_777,false,Some(this),&[v_rateByte_773])])?);
return Ok({if c.truth(v_match_774.get()){c.get(v_match_774.get(),D(1.0))?}else{D(0.0)}});
}
Ok(U)
}
// callback @ 2353
fn v_callback_791(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_receiver_787=caps[0];
let v_gapMs_784=caps[1];
let v_session_785=caps[2];
let v_beforeSend_783=caps[3];
let v_reportId_781=caps[4];
let v_data_782=caps[5];


{

{let v_wait_793=Cell::new(U);store(&v_wait_793,{if c.truth(c.val(v_receiver_787)){D(c.num(c.add(c.get(c.val(v_receiver_787),S("lastWriteAt"))?,c.val(v_gapMs_784)))-c.num(c.method(c.global("Date"),S("now"),&[])?))}else{D(0.0)}});'v_loop_792: while c.truth(B(c.cmp(v_wait_793.get(),D(0.0))>0.0)){c.step()?;'v_loop_792_next: {{

if c.truth(B(!c.eq(c.val(v_session_785),U))){let _=c.method(this,S("assertPaw3395Session"),&[c.val(v_session_785)])?;}
let _=c.wait(c.method(this,S("delay"),&[v_wait_793.get()])?)?;
}}let _={store(&v_wait_793,D(c.num(c.add(c.get(c.val(v_receiver_787),S("lastWriteAt"))?,c.val(v_gapMs_784)))-c.num(c.method(c.global("Date"),S("now"),&[])?)))};}}
if c.truth(B(!c.eq(c.val(v_session_785),U))){let _=c.method(this,S("assertPaw3395Session"),&[c.val(v_session_785)])?;}
{let result=(||->Result<Flow,V>{{

let _='v_opt_794: {c.call({let optional=c.val(v_beforeSend_783);if optional.nil(){break 'v_opt_794 U;}optional},U,&[])?};
let _=c.wait(c.method(c.get(this,S("device"))?,S("sendFeatureReport"),&[c.val(v_reportId_781),c.val(v_data_782)])?)?;
}Ok(Flow::Next)})();{

if c.truth(c.val(v_receiver_787)){let _={let obj=c.val(v_receiver_787);let key=S("lastWriteAt");c.set(obj,key,c.method(c.global("Date"),S("now"),&[])?)?};}
}match result? {Flow::Next=>{},Flow::Return(v)=>{return Ok(v);},Flow::Break=>{unreachable!();},Flow::Continue=>{unreachable!();}}}
}
Ok(U)
}
// callback @ 2353
fn v_callback_790(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_receiver_787=caps[0];
let v_gapMs_784=caps[1];
let v_session_785=caps[2];
let v_beforeSend_783=caps[3];
let v_reportId_781=caps[4];
let v_data_782=caps[5];


Ok(c.method(this,S("run"),&[c.func(v_callback_791,true,Some(this),&[v_receiver_787,v_gapMs_784,v_session_785,v_beforeSend_783,v_reportId_781,v_data_782])])?)
}
// callback @ 2375
fn v_callback_795(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(U)
}
// AttackSharkHidClient_sendConfigReport @ 2351
fn v_AttackSharkHidClient_sendConfigReport_780(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_reportId_781=c.slot(U);
let v_data_782=c.slot(U);
let v_beforeSend_783=c.slot(U);
let v_gapMs_784=c.slot(U);
let v_session_785=c.slot(U);
c.assign(v_reportId_781,arg(args,0));
c.assign(v_data_782,arg(args,1));
c.assign(v_beforeSend_783,arg(args,2));
let v_v_786=arg(args,3);c.assign(v_gapMs_784,if v_v_786.undef(){c.get(this,S("receiverWriteGapMs"))?}else{v_v_786});
c.assign(v_session_785,arg(args,4));
{
let v_receiver_787=c.slot(U);
let v_send_788=Cell::new(U);
let v_next_789=Cell::new(U);
c.assign(v_receiver_787,{if c.truth({let left=B(c.eq(c.get(this,S("family"))?,S("1d57-x11")));if c.truth(left){c.method(this,S("isWireless"),&[])?}else{left}}){c.call(c.load("m_drivers_attackshark_hid",super::m_drivers_attackshark_hid::init,"x11ReceiverQueue")?,U,&[c.get(c.get(this,S("device"))?,S("productId"))?])?}else{Null}});
store(&v_send_788,c.func(v_callback_790,false,Some(this),&[v_receiver_787,v_gapMs_784,v_session_785,v_beforeSend_783,v_reportId_781,v_data_782]));
if c.truth(B(!c.truth(c.val(v_receiver_787)))){return Ok(c.call(v_send_788.get(),U,&[])?);}
store(&v_next_789,c.method(c.get(c.val(v_receiver_787),S("sending"))?,S("then"),&[v_send_788.get(),v_send_788.get()])?);
let _={let obj=c.val(v_receiver_787);let key=S("sending");c.set(obj,key,c.method(v_next_789.get(),S("catch"),&[c.func(v_callback_795,false,Some(this),&[])])?)?};
return Ok(v_next_789.get());
}
Ok(U)
}
// callback @ 2380
fn v_callback_799(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(U)
}
// AttackSharkHidClient_run @ 2378
fn v_AttackSharkHidClient_run_796(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_task_797=Cell::new(U);
store(&v_task_797,arg(args,0));
{
let v_next_798=Cell::new(U);
store(&v_next_798,c.method(c.get(this,S("queue"))?,S("then"),&[v_task_797.get(),v_task_797.get()])?);
let _={let obj=this;let key=S("queue");c.set(obj,key,c.method(v_next_798.get(),S("catch"),&[c.func(v_callback_799,false,Some(this),&[])])?)?};
return Ok(v_next_798.get());
}
Ok(U)
}
// callback @ 2394
fn v_callback_805(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(U)
}
// callback @ 2398
fn v_callback_806(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(U)
}
// AttackSharkHidClient_exclusive @ 2390
fn v_AttackSharkHidClient_exclusive_800(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_task_801=Cell::new(U);
store(&v_task_801,arg(args,0));
{
let v_next_802=Cell::new(U);
if c.truth({let left=B(c.eq(c.get(this,S("family"))?,S("1d57-x11")));if c.truth(left){c.method(this,S("isWireless"),&[])?}else{left}}){{
let v_receiver_803=Cell::new(U);
let v_next_804=Cell::new(U);
store(&v_receiver_803,c.call(c.load("m_drivers_attackshark_hid",super::m_drivers_attackshark_hid::init,"x11ReceiverQueue")?,U,&[c.get(c.get(this,S("device"))?,S("productId"))?])?);
store(&v_next_804,c.method(c.get(v_receiver_803.get(),S("exchange"))?,S("then"),&[v_task_801.get(),v_task_801.get()])?);
let _={let obj=v_receiver_803.get();let key=S("exchange");c.set(obj,key,c.method(v_next_804.get(),S("catch"),&[c.func(v_callback_805,false,Some(this),&[])])?)?};
return Ok(v_next_804.get());
}}
store(&v_next_802,c.method(c.get(this,S("exclusiveQueue"))?,S("then"),&[v_task_801.get(),v_task_801.get()])?);
let _={let obj=this;let key=S("exclusiveQueue");c.set(obj,key,c.method(v_next_802.get(),S("catch"),&[c.func(v_callback_806,false,Some(this),&[])])?)?};
return Ok(v_next_802.get());
}
Ok(U)
}
// callback @ 2402
fn v_callback_809(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_ms_808=caps[0];
let v_resolve_810=Cell::new(U);
store(&v_resolve_810,arg(args,0));
Ok(c.call(c.global("setTimeout"),U,&[v_resolve_810.get(),c.val(v_ms_808)])?)
}
// AttackSharkHidClient_delay @ 2401
fn v_AttackSharkHidClient_delay_807(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_ms_808=c.slot(U);
c.assign(v_ms_808,arg(args,0));
{

return Ok(c.new_(c.global("Promise"),&[c.func(v_callback_809,false,Some(this),&[v_ms_808])])?);
}
Ok(U)
}
// AttackSharkHidClient_copyView @ 2404
fn v_AttackSharkHidClient_copyView_811(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_view_812=Cell::new(U);
store(&v_view_812,arg(args,0));
{

return Ok(c.new_(c.global("Uint8Array"),&[c.method(c.get(v_view_812.get(),S("buffer"))?,S("slice"),&[c.get(v_view_812.get(),S("byteOffset"))?,c.add(c.get(v_view_812.get(),S("byteOffset"))?,c.get(v_view_812.get(),S("byteLength"))?)])?])?);
}
Ok(U)
}
// AttackSharkHidClient_isBatteryReport @ 2408
fn v_AttackSharkHidClient_isBatteryReport_813(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_data_814=Cell::new(U);
store(&v_data_814,arg(args,0));
{

return Ok({let left={let left={let left=B(c.eq(c.get(v_data_814.get(),D(0.0))?,c.load("m_drivers_attackshark_hid",super::m_drivers_attackshark_hid::init,"BATTERY_REPORT_ID")?));if c.truth(left){B(!c.eq('v_opt_815: {c.get({let optional=c.method(c.load("m_drivers_attackshark_hid",super::m_drivers_attackshark_hid::init,"X11_RECEIVER_MODELS")?,S("get"),&[c.get(v_data_814.get(),D(1.0))?])?;if optional.nil(){break 'v_opt_815 U;}optional},S("battery"))?},U))}else{left}};if c.truth(left){B(c.eq(c.get(v_data_814.get(),D(2.0))?,D(64.0)))}else{left}};if c.truth(left){{let left=B(c.eq(c.get(v_data_814.get(),D(3.0))?,D(1.0)));if !c.truth(left){B(c.eq(c.get(v_data_814.get(),D(3.0))?,D(3.0)))}else{left}}}else{left}});
}
Ok(U)
}
// AttackSharkHidClient_parseBatteryReport @ 2415
fn v_AttackSharkHidClient_parseBatteryReport_816(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_data_817=Cell::new(U);
store(&v_data_817,arg(args,0));
{
let v_value_818=Cell::new(U);
if c.truth(B(!c.truth(c.method(c.load("m_drivers_attackshark_hid",super::m_drivers_attackshark_hid::init,"AttackSharkHidClient")?,S("isBatteryReport"),&[v_data_817.get()])?))){return Ok(Null);}
store(&v_value_818,c.get(v_data_817.get(),D(4.0))?);
if c.truth(B(c.eq('v_opt_819: {c.get({let optional=c.method(c.load("m_drivers_attackshark_hid",super::m_drivers_attackshark_hid::init,"X11_RECEIVER_MODELS")?,S("get"),&[c.get(v_data_817.get(),D(1.0))?])?;if optional.nil(){break 'v_opt_819 U;}optional},S("battery"))?},S("tenths")))){return Ok({if c.truth(B(c.cmp(v_value_818.get(),D(10.0))<=0.0)){D(c.num(v_value_818.get())*c.num(D(10.0)))}else{Null}});}
return Ok({if c.truth(B(c.cmp(v_value_818.get(),D(100.0))<=0.0)){v_value_818.get()}else{Null}});
}
Ok(U)
}
// callback @ 598
fn v_callback_821(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_event_822=Cell::new(U);
store(&v_event_822,arg(args,0));
{
let v_data_823=Cell::new(U);
let v_packet_824=Cell::new(U);
let v_ack_825=Cell::new(U);
let v_percent_826=Cell::new(U);
store(&v_data_823,c.new_(c.global("Uint8Array"),&[c.get(c.get(v_event_822.get(),S("data"))?,S("buffer"))?,c.get(c.get(v_event_822.get(),S("data"))?,S("byteOffset"))?,c.get(c.get(v_event_822.get(),S("data"))?,S("byteLength"))?])?);
store(&v_packet_824,U);
if c.truth({let left={let left=B(c.eq(c.get(v_event_822.get(),S("reportId"))?,D(0.0)));if c.truth(left){B(c.eq(c.get(v_data_823.get(),S("length"))?,c.load("m_drivers_attackshark_hid",super::m_drivers_attackshark_hid::init,"RECEIVER_MESSAGE_BYTES")?))}else{left}};if c.truth(left){B(c.eq(c.get(v_data_823.get(),D(0.0))?,c.load("m_drivers_attackshark_hid",super::m_drivers_attackshark_hid::init,"BATTERY_REPORT_ID")?))}else{left}}){{

let _={store(&v_packet_824,c.method(v_data_823.get(),S("slice"),&[])?)};
}}else{{

let _={store(&v_packet_824,c.new_(c.global("Uint8Array"),&[c.add(c.get(v_data_823.get(),S("length"))?,D(1.0))])?)};
let _={let obj=v_packet_824.get();let key=D(0.0);c.set(obj,key,c.get(v_event_822.get(),S("reportId"))?)?};
let _=c.method(v_packet_824.get(),S("set"),&[v_data_823.get(),D(1.0)])?;
}}
if c.truth({let left={let left=B(c.eq(c.get(v_packet_824.get(),D(0.0))?,c.load("m_drivers_attackshark_hid",super::m_drivers_attackshark_hid::init,"BATTERY_REPORT_ID")?));if c.truth(left){B(c.eq(c.get(v_packet_824.get(),D(1.0))?,D(16.0)))}else{left}};if c.truth(left){c.get(this,S("x3Active"))?}else{left}}){{
let v_battery_827=Cell::new(U);
store(&v_battery_827,c.call(c.load("m_compx_x3_config",super::m_compx_x3_config::init,"parseX3Battery")?,U,&[v_packet_824.get()])?);
if c.truth(v_battery_827.get()){{
let v_entry_828=Cell::new(U);
store(&v_entry_828,c.obj(&[(S("percent"),c.get(v_battery_827.get(),S("percent"))?),
(S("voltageMv"),c.method(c.global("Math"),S("round"),&[D(c.num(c.get(v_battery_827.get(),S("voltage"))?)*c.num(D(1000.0)))])?),
(S("charging"),c.get(v_battery_827.get(),S("charging"))?),
(S("at"),c.method(c.global("Date"),S("now"),&[])?)]));
let _={let obj=c.call(c.load("m_drivers_attackshark_hid",super::m_drivers_attackshark_hid::init,"x3StateFor")?,U,&[c.get(c.get(this,S("device"))?,S("productId"))?])?;let key=S("battery");c.set(obj,key,v_entry_828.get())?};
if c.truth(c.get(this,S("lastStatus"))?){{

let _={let obj=this;let key=S("lastStatus");c.set(obj,key,{let v_obj_829=c.obj(&[]);c.copy(v_obj_829,c.get(this,S("lastStatus"))?)?;
c.set(v_obj_829,S("batteryPercent"),c.get(v_entry_828.get(),S("percent"))?)?;
c.set(v_obj_829,S("batteryVoltageMv"),c.get(v_entry_828.get(),S("voltageMv"))?)?;
c.set(v_obj_829,S("batteryState"),{if c.truth(c.get(v_entry_828.get(),S("charging"))?){S("Charging")}else{S("Discharging")}})?;v_obj_829})?};
}}
}}
return Ok(U);
}}
if c.truth({let left=B(c.eq(c.get(v_packet_824.get(),D(0.0))?,c.load("m_drivers_attackshark_hid",super::m_drivers_attackshark_hid::init,"BATTERY_REPORT_ID")?));if c.truth(left){c.method(c.load("m_drivers_attackshark_hid",super::m_drivers_attackshark_hid::init,"X11_RECEIVER_MODELS")?,S("has"),&[c.get(v_packet_824.get(),D(1.0))?])?}else{left}}){{
let v_runtime_830=Cell::new(U);
store(&v_runtime_830,c.call(c.load("m_drivers_attackshark_hid",super::m_drivers_attackshark_hid::init,"x11RuntimeFor")?,U,&[c.get(c.get(this,S("device"))?,S("productId"))?])?);
if c.truth({let left=B(!c.eq(c.get(v_runtime_830.get(),S("modelId"))?,Null));if c.truth(left){B(!c.eq(c.get(v_runtime_830.get(),S("modelId"))?,c.get(v_packet_824.get(),D(1.0))?))}else{left}}){{

let _=c.method(c.load("m_drivers_attackshark_hid",super::m_drivers_attackshark_hid::init,"x11DpiStates")?,S("delete"),&[c.get(c.get(this,S("device"))?,S("productId"))?])?;
let _={let obj=this;let key=S("paw3395SessionId");let old=c.get(obj,key)?;let new=c.add(old,D(1.0));c.set(obj,key,new)?;new};
let _={let obj=this;let key=S("paw3395State");c.set(obj,key,c.call(c.load("m_drivers_attackshark_hid",super::m_drivers_attackshark_hid::init,"createPaw3395WirelessState")?,U,&[])?)?};
let _={let obj=v_runtime_830.get();let key=S("readBackWorks");c.set(obj,key,B(false))?};
let _={let obj=v_runtime_830.get();let key=S("firmwareVersion");c.set(obj,key,Null)?};
let _={let obj=v_runtime_830.get();let key=S("pollingRateKnown");c.set(obj,key,B(false))?};
let _={let obj=v_runtime_830.get();let key=S("buttonRevision");let old=c.get(obj,key)?;let new=c.add(old,D(1.0));c.set(obj,key,new)?;old};
let _={let obj=this;let key=S("x11LastPower");c.set(obj,key,Null)?};
let _={let obj=this;let key=S("x11LastButtons");c.set(obj,key,Null)?};
let _={let obj=this;let key=S("x11ButtonRevision");c.set(obj,key,Null)?};
}}
let _={let obj=v_runtime_830.get();let key=S("modelId");c.set(obj,key,c.get(v_packet_824.get(),D(1.0))?)?};
if c.truth({let left=B(c.eq(c.get(v_packet_824.get(),D(1.0))?,c.load("m_vortexseries_index",super::m_vortexseries_index::init,"VORTEXSERIES_IGNIX_F3_PRO_MODEL_ID")?));if c.truth(left){{let left=B(c.eq(c.get(v_packet_824.get(),D(2.0))?,D(16.0)));if !c.truth(left){B(c.eq(c.get(v_packet_824.get(),D(2.0))?,D(64.0)))}else{left}}}else{left}}){{
let v_paw_831=Cell::new(U);
store(&v_paw_831,c.method(this,S("paw3395WirelessState"),&[])?);
let _={let obj=v_paw_831.get();let key=S("activityAt");c.set(obj,key,c.method(c.global("Date"),S("now"),&[])?)?};
if c.truth(B(c.eq(c.get(v_packet_824.get(),D(2.0))?,D(16.0)))){{
let v_stage_832=Cell::new(U);
store(&v_stage_832,c.get(v_packet_824.get(),D(3.0))?);
if c.truth({let left={let left=B(c.cmp(v_stage_832.get(),D(1.0))>=0.0);if c.truth(left){B(c.cmp(v_stage_832.get(),c.load("m_compx_paw3395_config",super::m_compx_paw3395_config::init,"PAW3395_DPI_STAGE_COUNT")?)<=0.0)}else{left}};if c.truth(left){D((c.int(D((c.int(c.get(v_paw_831.get(),S("enabledMask"))?)>>(c.int(D(c.num(v_stage_832.get())-c.num(D(1.0))))&31))as f64))&c.int(D(1.0)))as f64)}else{left}}){{

let _={let obj=v_paw_831.get();let key=S("activeStage");c.set(obj,key,v_stage_832.get())?};
if c.truth({let left=c.get(this,S("lastStatus"))?;if c.truth(left){c.get(this,S("paw3395Active"))?}else{left}}){{
let v_enabled_833=Cell::new(U);
store(&v_enabled_833,c.call(c.load("m_drivers_attackshark_hid",super::m_drivers_attackshark_hid::init,"paw3395EnabledStages")?,U,&[v_paw_831.get()])?);
let _={let obj=this;let key=S("lastStatus");c.set(obj,key,{let v_obj_834=c.obj(&[]);c.copy(v_obj_834,c.get(this,S("lastStatus"))?)?;
c.set(v_obj_834,S("dpi"),{let left=c.get(c.get(v_paw_831.get(),S("stages"))?,D(c.num(v_stage_832.get())-c.num(D(1.0))))?;if left.nil(){c.get(c.get(this,S("lastStatus"))?,S("dpi"))?}else{left}})?;
c.set(v_obj_834,S("activeDpiStage"),c.method(c.global("Math"),S("max"),&[D(0.0),c.method(v_enabled_833.get(),S("indexOf"),&[D(c.num(v_stage_832.get())-c.num(D(1.0)))])?])?)?;v_obj_834})?};
}}
}}
}}
}}
if c.truth({let left=B(c.eq(c.get(v_packet_824.get(),D(1.0))?,c.load("m_drivers_attackshark_hid",super::m_drivers_attackshark_hid::init,"X11_MODEL_ID")?));if c.truth(left){{let left=B(c.eq(c.get(v_packet_824.get(),D(2.0))?,D(16.0)));if !c.truth(left){B(c.eq(c.get(v_packet_824.get(),D(2.0))?,D(64.0)))}else{left}}}else{left}}){{

let _={let obj=this;let key=S("x11ActivityAt");c.set(obj,key,c.method(c.global("Date"),S("now"),&[])?)?};
}}
if c.truth({let left=B(c.eq(c.get(v_packet_824.get(),D(1.0))?,c.load("m_drivers_attackshark_hid",super::m_drivers_attackshark_hid::init,"X11_MODEL_ID")?));if c.truth(left){B(c.eq(c.get(v_packet_824.get(),D(2.0))?,D(16.0)))}else{left}}){{
let v_dpi_835=Cell::new(U);
let v_stage_836=Cell::new(U);
store(&v_dpi_835,c.method(c.load("m_drivers_attackshark_hid",super::m_drivers_attackshark_hid::init,"x11DpiStates")?,S("get"),&[c.get(c.get(this,S("device"))?,S("productId"))?])?);
store(&v_stage_836,c.get(v_packet_824.get(),D(3.0))?);
if c.truth({let left={let left={let left='v_opt_837: {c.get({let optional=v_dpi_835.get();if optional.nil(){break 'v_opt_837 U;}optional},S("base"))?};if c.truth(left){B(c.cmp(v_stage_836.get(),D(1.0))>=0.0)}else{left}};if c.truth(left){B(c.cmp(v_stage_836.get(),c.load("m_compx_x11_dpi",super::m_compx_x11_dpi::init,"X11_DPI_STAGE_COUNT")?)<=0.0)}else{left}};if c.truth(left){D((c.int(c.get(v_dpi_835.get(),S("enabledMask"))?)&c.int(D((c.int(D(1.0))<<(c.int(D(c.num(v_stage_836.get())-c.num(D(1.0))))&31))as f64)))as f64)}else{left}}){{

let _={let obj=v_dpi_835.get();let key=S("activeStage");c.set(obj,key,v_stage_836.get())?};
}}
}}
}}
store(&v_ack_825,c.get(this,S("x11Ack"))?);
if c.truth({let left={let left={let left={let left=v_ack_825.get();if c.truth(left){B(c.eq(c.get(v_packet_824.get(),D(0.0))?,c.load("m_drivers_attackshark_hid",super::m_drivers_attackshark_hid::init,"BATTERY_REPORT_ID")?))}else{left}};if c.truth(left){B(c.eq(c.get(v_packet_824.get(),D(1.0))?,c.get(v_ack_825.get(),S("modelId"))?))}else{left}};if c.truth(left){B(c.eq(c.get(v_packet_824.get(),D(2.0))?,D(80.0)))}else{left}};if c.truth(left){B(c.eq(c.get(v_packet_824.get(),D(4.0))?,c.get(v_ack_825.get(),S("reportId"))?))}else{left}}){let _=c.method(v_ack_825.get(),S("finish"),&[c.get(v_packet_824.get(),D(3.0))?])?;}
store(&v_percent_826,c.method(c.load("m_drivers_attackshark_hid",super::m_drivers_attackshark_hid::init,"AttackSharkHidClient")?,S("parseBatteryReport"),&[v_packet_824.get()])?);
if c.truth(B(!c.eq(v_percent_826.get(),Null))){{
let v_charging_838=Cell::new(U);
let v_runtime_839=Cell::new(U);
store(&v_charging_838,B(c.eq(c.get(v_packet_824.get(),D(3.0))?,D(3.0))));
let _={let obj=this;let key=S("batteryPercent");c.set(obj,key,v_percent_826.get())?};
let _={let obj=this;let key=S("batteryCharging");c.set(obj,key,v_charging_838.get())?};
let _={let obj=this;let key=S("batteryAt");c.set(obj,key,c.method(c.global("Date"),S("now"),&[])?)?};
store(&v_runtime_839,c.call(c.load("m_drivers_attackshark_hid",super::m_drivers_attackshark_hid::init,"x11RuntimeFor")?,U,&[c.get(c.get(this,S("device"))?,S("productId"))?])?);
let _={let obj=v_runtime_839.get();let key=S("batteryPercent");c.set(obj,key,v_percent_826.get())?};
let _={let obj=v_runtime_839.get();let key=S("batteryCharging");c.set(obj,key,v_charging_838.get())?};
let _={let obj=v_runtime_839.get();let key=S("batteryAt");c.set(obj,key,c.method(c.global("Date"),S("now"),&[])?)?};
if c.truth(c.get(this,S("lastStatus"))?){{

let _={let obj=this;let key=S("lastStatus");c.set(obj,key,{let v_obj_840=c.obj(&[]);c.copy(v_obj_840,c.get(this,S("lastStatus"))?)?;
c.set(v_obj_840,S("batteryPercent"),v_percent_826.get())?;
c.set(v_obj_840,S("batteryState"),{if c.truth(v_charging_838.get()){S("Charging")}else{S("Discharging")}})?;v_obj_840})?};
}}
}}
}
Ok(U)
}
// AttackSharkHidClient_fields @ 0
fn v_AttackSharkHidClient_fields_820(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

let _={let obj=this;let key=S("device");c.set(obj,key,U)?};
let _={let obj=this;let key=S("family");c.set(obj,key,U)?};
let _={let obj=this;let key=S("batteryWaitMs");c.set(obj,key,U)?};
let _={let obj=this;let key=S("receiverWriteGapMs");c.set(obj,key,U)?};
let _={let obj=this;let key=S("x11ScanGapMs");c.set(obj,key,U)?};
let _={let obj=this;let key=S("x11QueryWaitMs");c.set(obj,key,U)?};
let _={let obj=this;let key=S("x11Ack");c.set(obj,key,Null)?};
let _={let obj=this;let key=S("x11LastPower");c.set(obj,key,Null)?};
let _={let obj=this;let key=S("x11LastButtons");c.set(obj,key,Null)?};
let _={let obj=this;let key=S("x11ButtonRevision");c.set(obj,key,Null)?};
let _={let obj=this;let key=S("paw3395State");c.set(obj,key,c.call(c.load("m_drivers_attackshark_hid",super::m_drivers_attackshark_hid::init,"createPaw3395WirelessState")?,U,&[])?)?};
let _={let obj=this;let key=S("paw3395SessionId");c.set(obj,key,D(0.0))?};
let _={let obj=this;let key=S("x11EditSession");c.set(obj,key,U)?};
let _={let obj=this;let key=S("lastStatus");c.set(obj,key,Null)?};
let _={let obj=this;let key=S("queue");c.set(obj,key,c.method(c.global("Promise"),S("resolve"),&[])?)?};
let _={let obj=this;let key=S("exclusiveQueue");c.set(obj,key,c.method(c.global("Promise"),S("resolve"),&[])?)?};
let _={let obj=this;let key=S("batteryPercent");c.set(obj,key,Null)?};
let _={let obj=this;let key=S("batteryCharging");c.set(obj,key,B(false))?};
let _={let obj=this;let key=S("batteryAt");c.set(obj,key,D(0.0))?};
let _={let obj=this;let key=S("listening");c.set(obj,key,B(false))?};
let _={let obj=this;let key=S("x3BurstGapMs");c.set(obj,key,U)?};
let _={let obj=this;let key=S("x11ActivityAt");c.set(obj,key,Null)?};
let _={let obj=this;let key=S("onInputReport");c.set(obj,key,c.func(v_callback_821,false,Some(this),&[]))?};
}
Ok(U)
}
