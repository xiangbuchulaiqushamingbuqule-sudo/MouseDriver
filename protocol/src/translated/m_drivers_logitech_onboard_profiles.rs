// Native Rust port of @openmouse/protocol 0.92.0. AGPL-3.0-or-later. See tools/translate.mjs.
// drivers/logitech/onboard-profiles.js
use crate::*;
pub(super) fn init(c:&Ctx)->R{
let this=U;
c.define("m_drivers_logitech_onboard_profiles","isBaseV6",c.func(v_isBaseV6_1,false,None,&[]));
c.define("m_drivers_logitech_onboard_profiles","isProfileWritable",c.func(v_isProfileWritable_3,false,None,&[]));
c.define("m_drivers_logitech_onboard_profiles","isLodWritableForProduct",c.func(v_isLodWritableForProduct_5,false,None,&[]));
c.define("m_drivers_logitech_onboard_profiles","supportsProfileWriteProbe",c.func(v_supportsProfileWriteProbe_8,false,None,&[]));
c.define("m_drivers_logitech_onboard_profiles","supportsFactoryReset",c.func(v_supportsFactoryReset_10,false,None,&[]));
c.define("m_drivers_logitech_onboard_profiles","supportsOnboardMacros",c.func(v_supportsOnboardMacros_12,false,None,&[]));
c.define("m_drivers_logitech_onboard_profiles","describeProfileFormat",c.func(v_describeProfileFormat_14,false,None,&[]));
c.define("m_drivers_logitech_onboard_profiles","greatestCommonDivisor",c.func(v_greatestCommonDivisor_16,false,None,&[]));
c.define("m_drivers_logitech_onboard_profiles","dpiStageCapabilitiesForOptions",c.func(v_dpiStageCapabilitiesForOptions_23,false,None,&[]));
c.define("m_drivers_logitech_onboard_profiles","capabilitiesForFormat",c.func(v_capabilitiesForFormat_34,false,None,&[]));
c.define("m_drivers_logitech_onboard_profiles","decodeLiftOffLevel",c.func(v_decodeLiftOffLevel_36,false,None,&[]));
c.define("m_drivers_logitech_onboard_profiles","encodeMacroSector",c.func(v_encodeMacroSector_42,false,None,&[]));
c.define("m_drivers_logitech_onboard_profiles","macroRecords",c.func(v_macroRecords_58,false,None,&[]));
c.define("m_drivers_logitech_onboard_profiles","macroJumpTargets",c.func(v_macroJumpTargets_75,false,None,&[]));
c.define("m_drivers_logitech_onboard_profiles","isBlankSector",c.func(v_isBlankSector_82,false,None,&[]));
c.define("m_drivers_logitech_onboard_profiles","macroSectorOf",c.func(v_macroSectorOf_90,false,None,&[]));
c.define("m_drivers_logitech_onboard_profiles","encodeMacroButtonAssignment",c.func(v_encodeMacroButtonAssignment_92,false,None,&[]));
c.define("m_drivers_logitech_onboard_profiles","decodeOnboardButtonBinding",c.func(v_decodeOnboardButtonBinding_103,false,None,&[]));
c.define("m_drivers_logitech_onboard_profiles","decodeButtonAssignments",c.func(v_decodeButtonAssignments_121,false,None,&[]));
c.define("m_drivers_logitech_onboard_profiles","encodeButtonAssignment",c.func(v_encodeButtonAssignment_132,false,None,&[]));
c.define("m_drivers_logitech_onboard_profiles","layoutForFormat",c.func(v_layoutForFormat_147,false,None,&[]));
c.define("m_drivers_logitech_onboard_profiles","decodeAnalogButtons",c.func(v_decodeAnalogButtons_151,false,None,&[]));
c.define("m_drivers_logitech_onboard_profiles","encodeAnalogButtons",c.func(v_encodeAnalogButtons_158,false,None,&[]));
c.define("m_drivers_logitech_onboard_profiles","componentsForFormat",c.func(v_componentsForFormat_169,false,None,&[]));
c.define("m_drivers_logitech_onboard_profiles","describeOffset",c.func(v_describeOffset_182,false,None,&[]));
c.define("m_drivers_logitech_onboard_profiles","parseProfilesInfo",c.func(v_parseProfilesInfo_190,false,None,&[]));
c.define("m_drivers_logitech_onboard_profiles","parseDirectory",c.func(v_parseDirectory_192,false,None,&[]));
c.define("m_drivers_logitech_onboard_profiles","profileCrc",c.func(v_profileCrc_198,false,None,&[]));
c.define("m_drivers_logitech_onboard_profiles","storedCrc",c.func(v_storedCrc_205,false,None,&[]));
c.define("m_drivers_logitech_onboard_profiles","applyCrc",c.func(v_applyCrc_207,false,None,&[]));
c.define("m_drivers_logitech_onboard_profiles","factoryProfileForFormat",c.func(v_factoryProfileForFormat_210,false,None,&[]));
c.define("m_drivers_logitech_onboard_profiles","factoryDirectoryForFormat",c.func(v_factoryDirectoryForFormat_215,false,None,&[]));
c.define("m_drivers_logitech_onboard_profiles","isBlankDirectory",c.func(v_isBlankDirectory_222,false,None,&[]));
c.define("m_drivers_logitech_onboard_profiles","setDirectoryEnabled",c.func(v_setDirectoryEnabled_224,false,None,&[]));
c.define("m_drivers_logitech_onboard_profiles","readUint16LE",c.func(v_readUint16LE_232,false,None,&[]));
c.define("m_drivers_logitech_onboard_profiles","decodeName",c.func(v_decodeName_238,false,None,&[]));
c.define("m_drivers_logitech_onboard_profiles","decodeDpi",c.func(v_decodeDpi_245,false,None,&[]));
c.define("m_drivers_logitech_onboard_profiles","decodeLegacyDpi",c.func(v_decodeLegacyDpi_256,false,None,&[]));
c.define("m_drivers_logitech_onboard_profiles","decodeReportRate",c.func(v_decodeReportRate_268,false,None,&[]));
c.define("m_drivers_logitech_onboard_profiles","decodeLegacyReportRate",c.func(v_decodeLegacyReportRate_272,false,None,&[]));
c.define("m_drivers_logitech_onboard_profiles","reportRateCapabilitiesFor",c.func(v_reportRateCapabilitiesFor_277,false,None,&[]));
c.define("m_drivers_logitech_onboard_profiles","reportRatesFor",c.func(v_reportRatesFor_282,false,None,&[]));
c.define("m_drivers_logitech_onboard_profiles","reportRatesForDevice",c.func(v_reportRatesForDevice_288,false,None,&[]));
c.define("m_drivers_logitech_onboard_profiles","validateReportRate",c.func(v_validateReportRate_297,false,None,&[]));
c.define("m_drivers_logitech_onboard_profiles","encodeReportRate",c.func(v_encodeReportRate_302,false,None,&[]));
c.define("m_drivers_logitech_onboard_profiles","validateProfileName",c.func(v_validateProfileName_313,false,None,&[]));
c.define("m_drivers_logitech_onboard_profiles","encodeProfileName",c.func(v_encodeProfileName_320,false,None,&[]));
c.define("m_drivers_logitech_onboard_profiles","validateBunnyHoppingMs",c.func(v_validateBunnyHoppingMs_333,false,None,&[]));
c.define("m_drivers_logitech_onboard_profiles","validateDpiStagePlan",c.func(v_validateDpiStagePlan_335,false,None,&[]));
c.define("m_drivers_logitech_onboard_profiles","stageLodLevel",c.func(v_stageLodLevel_355,false,None,&[]));
c.define("m_drivers_logitech_onboard_profiles","clampDpi",c.func(v_clampDpi_359,false,None,&[]));
c.define("m_drivers_logitech_onboard_profiles","encodeDpiStages",c.func(v_encodeDpiStages_367,false,None,&[]));
c.define("m_drivers_logitech_onboard_profiles","clampBunnyHopMs",c.func(v_clampBunnyHopMs_389,false,None,&[]));
c.define("m_drivers_logitech_onboard_profiles","decodeBunnyHoppingMs",c.func(v_decodeBunnyHoppingMs_396,false,None,&[]));
c.define("m_drivers_logitech_onboard_profiles","writeUint16LE",c.func(v_writeUint16LE_400,false,None,&[]));
c.define("m_drivers_logitech_onboard_profiles","reproduceProfile",c.func(v_reproduceProfile_404,false,None,&[]));
c.define("m_drivers_logitech_onboard_profiles","decodeOnboardProfile",c.func(v_decodeOnboardProfile_444,false,None,&[]));
c.define("m_drivers_logitech_onboard_profiles","PROFILE_FN",c.literal("{\"getInfo\":0,\"setMode\":16,\"getMode\":32,\"setCurrentProfile\":48,\"getCurrentProfile\":64,\"memoryRead\":80,\"memoryAddrWrite\":96,\"memoryWrite\":112,\"memoryWriteEnd\":128,\"getCurrentDpiIndex\":176,\"setCurrentDpiIndex\":192}")?);
c.define("m_drivers_logitech_onboard_profiles","ONBOARD_MODE",c.obj(&[(S("onboard"),D(1.0)),
(S("host"),D(2.0))]));
c.define("m_drivers_logitech_onboard_profiles","PROFILE_FORMAT_NAMES",c.obj(&[(S("1"),S("PROTOSS_HYJAL")),
(S("2"),S("LOGAN")),
(S("3"),S("HEAT")),
(S("4"),S("HARPY")),
(S("5"),S("HOST_LAYER")),
(S("6"),S("BAYMAX")),
(S("7"),S("FORMAT 7")),
(S("8"),S("FORMAT 8")),
(S("10"),S("FORMAT 10"))]));
c.define("m_drivers_logitech_onboard_profiles","VERIFIED_FORMATS",c.new_(c.global("Set"),&[c.list(&[D(2.0),D(3.0),D(4.0),D(5.0),D(6.0),D(7.0),D(8.0),D(10.0)])])?);
c.define("m_drivers_logitech_onboard_profiles","WRITABLE_FORMATS",c.new_(c.global("Set"),&[c.list(&[D(2.0),D(3.0),D(4.0),D(5.0),D(6.0),D(7.0),D(8.0),D(10.0)])])?);
c.define("m_drivers_logitech_onboard_profiles","PROFILE_WRITE_PROBE_FORMATS",c.new_(c.global("Set"),&[c.list(&[D(2.0),D(3.0),D(4.0),D(5.0)])])?);
c.define("m_drivers_logitech_onboard_profiles","FACTORY_RESET_FORMATS",c.new_(c.global("Set"),&[c.list(&[D(7.0),D(8.0)])])?);
c.define("m_drivers_logitech_onboard_profiles","UNVERIFIED_MACRO_FORMATS",c.new_(c.global("Set"),&[c.list(&[D(5.0),D(10.0)])])?);
c.define("m_drivers_logitech_onboard_profiles","UNVERIFIED_LOD_PRODUCT_IDS",c.new_(c.global("Set"),&[c.list(&[D(49300.0)])])?);
c.define("m_drivers_logitech_onboard_profiles","PROFILE_NAME_BYTES",D(48.0));
c.define("m_drivers_logitech_onboard_profiles","PROFILE_NAME_MAX_CHARS",D(c.num(D(c.num(c.load("m_drivers_logitech_onboard_profiles",super::m_drivers_logitech_onboard_profiles::init,"PROFILE_NAME_BYTES")?)/c.num(D(2.0))))-c.num(D(1.0))));
c.define("m_drivers_logitech_onboard_profiles","LOD_ENCODING",c.obj(&[(S("Low"),D(1.0)),
(S("Medium"),D(2.0)),
(S("High"),D(3.0))]));
c.define("m_drivers_logitech_onboard_profiles","DEFAULT_FORMAT_CAPABILITIES",c.obj(&[(S("supportedLods"),c.list(&[S("Medium"),S("High")])),
(S("lodEncoding"),c.load("m_drivers_logitech_onboard_profiles",super::m_drivers_logitech_onboard_profiles::init,"LOD_ENCODING")?),
(S("dpiStages"),Null),
(S("reportRates"),Null),
(S("maxNameLength"),Null),
(S("bunnyHop"),B(false))]));
c.define("m_drivers_logitech_onboard_profiles","FORMAT_CAPABILITIES",c.obj(&[(S("1"),c.obj(&[(S("supportedLods"),c.list(&[])),
(S("lodEncoding"),c.load("m_drivers_logitech_onboard_profiles",super::m_drivers_logitech_onboard_profiles::init,"LOD_ENCODING")?),
(S("dpiStages"),c.obj(&[(S("maxStages"),D(5.0)),
(S("minDpi"),D(252.0)),
(S("maxDpi"),D(4032.0)),
(S("stepDpi"),D(84.0))])),
(S("reportRates"),c.obj(&[(S("wirelessMaxHz"),D(1000.0)),
(S("wiredMaxHz"),D(1000.0))])),
(S("maxNameLength"),Null),
(S("bunnyHop"),B(false))])),
(S("2"),c.obj(&[(S("supportedLods"),c.list(&[])),
(S("lodEncoding"),c.load("m_drivers_logitech_onboard_profiles",super::m_drivers_logitech_onboard_profiles::init,"LOD_ENCODING")?),
(S("dpiStages"),c.obj(&[(S("maxStages"),D(5.0)),
(S("minDpi"),D(100.0)),
(S("maxDpi"),D(25600.0)),
(S("stepDpi"),D(50.0))])),
(S("reportRates"),c.obj(&[(S("wirelessMaxHz"),D(1000.0)),
(S("wiredMaxHz"),D(1000.0))])),
(S("maxNameLength"),c.load("m_drivers_logitech_onboard_profiles",super::m_drivers_logitech_onboard_profiles::init,"PROFILE_NAME_MAX_CHARS")?),
(S("bunnyHop"),B(false))])),
(S("3"),c.obj(&[(S("supportedLods"),c.list(&[])),
(S("lodEncoding"),c.load("m_drivers_logitech_onboard_profiles",super::m_drivers_logitech_onboard_profiles::init,"LOD_ENCODING")?),
(S("dpiStages"),c.obj(&[(S("maxStages"),D(5.0)),
(S("minDpi"),D(50.0)),
(S("maxDpi"),D(12000.0)),
(S("stepDpi"),D(50.0))])),
(S("reportRates"),c.obj(&[(S("wirelessMaxHz"),D(1000.0)),
(S("wiredMaxHz"),D(1000.0))])),
(S("maxNameLength"),c.load("m_drivers_logitech_onboard_profiles",super::m_drivers_logitech_onboard_profiles::init,"PROFILE_NAME_MAX_CHARS")?),
(S("bunnyHop"),B(false))])),
(S("4"),c.obj(&[(S("supportedLods"),c.list(&[])),
(S("lodEncoding"),c.load("m_drivers_logitech_onboard_profiles",super::m_drivers_logitech_onboard_profiles::init,"LOD_ENCODING")?),
(S("dpiStages"),c.obj(&[(S("maxStages"),D(5.0)),
(S("minDpi"),D(50.0)),
(S("maxDpi"),D(8000.0)),
(S("stepDpi"),D(50.0))])),
(S("reportRates"),c.obj(&[(S("wirelessMaxHz"),D(1000.0)),
(S("wiredMaxHz"),D(1000.0))])),
(S("maxNameLength"),c.load("m_drivers_logitech_onboard_profiles",super::m_drivers_logitech_onboard_profiles::init,"PROFILE_NAME_MAX_CHARS")?),
(S("bunnyHop"),B(false))])),
(S("5"),c.obj(&[(S("supportedLods"),c.list(&[])),
(S("lodEncoding"),c.load("m_drivers_logitech_onboard_profiles",super::m_drivers_logitech_onboard_profiles::init,"LOD_ENCODING")?),
(S("dpiStages"),c.obj(&[(S("maxStages"),D(5.0)),
(S("minDpi"),D(100.0)),
(S("maxDpi"),D(25600.0)),
(S("stepDpi"),D(50.0))])),
(S("reportRates"),c.obj(&[(S("wirelessMaxHz"),D(1000.0)),
(S("wiredMaxHz"),D(1000.0))])),
(S("maxNameLength"),c.load("m_drivers_logitech_onboard_profiles",super::m_drivers_logitech_onboard_profiles::init,"PROFILE_NAME_MAX_CHARS")?),
(S("bunnyHop"),B(false))])),
(S("10"),c.obj(&[(S("supportedLods"),c.list(&[])),
(S("lodEncoding"),c.load("m_drivers_logitech_onboard_profiles",super::m_drivers_logitech_onboard_profiles::init,"LOD_ENCODING")?),
(S("dpiStages"),c.obj(&[(S("maxStages"),D(5.0)),
(S("minDpi"),D(100.0)),
(S("maxDpi"),D(25600.0)),
(S("stepDpi"),D(50.0))])),
(S("reportRates"),c.obj(&[(S("wirelessMaxHz"),D(1000.0)),
(S("wiredMaxHz"),D(1000.0))])),
(S("maxNameLength"),c.load("m_drivers_logitech_onboard_profiles",super::m_drivers_logitech_onboard_profiles::init,"PROFILE_NAME_MAX_CHARS")?),
(S("bunnyHop"),B(false))])),
(S("7"),c.obj(&[(S("supportedLods"),c.list(&[S("Low"),S("Medium"),S("High")])),
(S("lodEncoding"),c.load("m_drivers_logitech_onboard_profiles",super::m_drivers_logitech_onboard_profiles::init,"LOD_ENCODING")?),
(S("dpiStages"),c.obj(&[(S("maxStages"),D(5.0)),
(S("minDpi"),D(100.0)),
(S("maxDpi"),D(32000.0)),
(S("stepDpi"),D(50.0))])),
(S("reportRates"),c.obj(&[(S("wirelessMaxHz"),D(8000.0)),
(S("wiredMaxHz"),D(1000.0))])),
(S("maxNameLength"),c.load("m_drivers_logitech_onboard_profiles",super::m_drivers_logitech_onboard_profiles::init,"PROFILE_NAME_MAX_CHARS")?),
(S("bunnyHop"),B(true))])),
(S("8"),c.obj(&[(S("supportedLods"),c.list(&[S("Low"),S("Medium"),S("High")])),
(S("lodEncoding"),c.load("m_drivers_logitech_onboard_profiles",super::m_drivers_logitech_onboard_profiles::init,"LOD_ENCODING")?),
(S("dpiStages"),c.obj(&[(S("maxStages"),D(5.0)),
(S("minDpi"),D(100.0)),
(S("maxDpi"),D(48000.0)),
(S("stepDpi"),D(50.0))])),
(S("reportRates"),c.obj(&[(S("wirelessMaxHz"),D(8000.0)),
(S("wiredMaxHz"),D(1000.0))])),
(S("maxNameLength"),c.load("m_drivers_logitech_onboard_profiles",super::m_drivers_logitech_onboard_profiles::init,"PROFILE_NAME_MAX_CHARS")?),
(S("bunnyHop"),B(true))]))]));
c.define("m_drivers_logitech_onboard_profiles","MACRO_WAIT_FOR_RELEASE",D(1.0));
c.define("m_drivers_logitech_onboard_profiles","MACRO_REPEAT_WHILE_PRESSED",D(2.0));
c.define("m_drivers_logitech_onboard_profiles","LOGITECH_BUTTON_ACTIONS",c.literal("[\"Disabled\",\"Left click\",\"Right click\",\"Middle click\",\"Back\",\"Forward\",\"Tilt left\",\"Tilt right\",\"Next DPI\",\"Previous DPI\",\"Cycle DPI\",\"Default DPI\",\"DPI Shift\",\"Next profile\",\"Previous profile\",\"Cycle profiles\",\"G-Shift\",\"Battery indicator\",\"Toggle performance mode\",\"Host button\",\"Scroll down\",\"Scroll up\"]")?);
c.define("m_drivers_logitech_onboard_profiles","ACTION_RECORDS",c.literal("{\"Disabled\":[255,255,255,255],\"Left click\":[128,1,0,1],\"Right click\":[128,1,0,2],\"Middle click\":[128,1,0,4],\"Back\":[128,1,0,8],\"Forward\":[128,1,0,16],\"Tilt left\":[144,1,0,0],\"Tilt right\":[144,2,0,0],\"Next DPI\":[144,3,0,0],\"Previous DPI\":[144,4,0,0],\"Cycle DPI\":[144,5,0,0],\"Default DPI\":[144,6,0,0],\"DPI Shift\":[144,7,0,0],\"Next profile\":[144,8,0,0],\"Previous profile\":[144,9,0,0],\"Cycle profiles\":[144,10,0,0],\"G-Shift\":[144,11,0,0],\"Battery indicator\":[144,12,0,0],\"Toggle performance mode\":[144,14,0,0],\"Host button\":[144,15,0,0],\"Scroll down\":[144,16,0,0],\"Scroll up\":[144,17,0,0]}")?);
c.define("m_drivers_logitech_onboard_profiles","REPORT_RATE_HZ",c.list(&[D(125.0),D(250.0),D(500.0),D(1000.0),D(2000.0),D(4000.0),D(8000.0)]));
c.define("m_drivers_logitech_onboard_profiles","LAYOUT_V1",c.literal("{\"reportRateWireless\":0,\"reportRateWired\":0,\"dpi\":1,\"dpiY\":null,\"angleSnapping\":17,\"powerSaveTimeout\":28,\"powerOffTimeout\":30,\"profileName\":160,\"bunnyHopping\":null}")?);
c.define("m_drivers_logitech_onboard_profiles","LAYOUT_V6",c.obj(&[(S("reportRateWireless"),D(0.0)),
(S("reportRateWired"),D(1.0)),
(S("dpi"),D(2.0)),
(S("dpiY"),Null),
(S("angleSnapping"),D(34.0)),
(S("powerSaveTimeout"),D(44.0)),
(S("powerOffTimeout"),D(46.0)),
(S("profileName"),D(160.0)),
(S("bunnyHopping"),Null)]));
c.define("m_drivers_logitech_onboard_profiles","COMPONENTS_V1",c.literal("[{\"offset\":0,\"size\":1,\"name\":\"report_rate\"},{\"offset\":1,\"size\":12,\"name\":\"dpi_v1\"},{\"offset\":13,\"size\":3,\"name\":\"color\"},{\"offset\":16,\"size\":1,\"name\":\"power_mode\"},{\"offset\":17,\"size\":1,\"name\":\"angle_snapping\"},{\"offset\":28,\"size\":2,\"name\":\"power_save_timeout\"},{\"offset\":30,\"size\":2,\"name\":\"power_off_timeout\"},{\"offset\":32,\"size\":64,\"name\":\"button_functions\"},{\"offset\":96,\"size\":64,\"name\":\"g_shift_function\"},{\"offset\":160,\"size\":48,\"name\":\"profile_name\"}]")?);
c.define("m_drivers_logitech_onboard_profiles","COMPONENTS_V6",c.literal("[{\"offset\":0,\"size\":1,\"name\":\"report_rate_wireless\"},{\"offset\":1,\"size\":1,\"name\":\"report_rate_wired\"},{\"offset\":2,\"size\":27,\"name\":\"dpi_v6\"},{\"offset\":29,\"size\":4,\"name\":\"dpi_delta\"},{\"offset\":33,\"size\":1,\"name\":\"power_mode\"},{\"offset\":34,\"size\":1,\"name\":\"angle_snapping\"},{\"offset\":35,\"size\":2,\"name\":\"write_counter\"},{\"offset\":44,\"size\":2,\"name\":\"power_save_timeout\"},{\"offset\":46,\"size\":2,\"name\":\"power_off_timeout\"},{\"offset\":48,\"size\":48,\"name\":\"button_functions\"},{\"offset\":112,\"size\":48,\"name\":\"g_shift_function\"},{\"offset\":160,\"size\":48,\"name\":\"profile_name\"},{\"offset\":208,\"size\":11,\"name\":\"lighting cluster_0_active\"},{\"offset\":219,\"size\":11,\"name\":\"lighting cluster_1_active\"},{\"offset\":230,\"size\":11,\"name\":\"lighting cluster_0_passive\"},{\"offset\":241,\"size\":11,\"name\":\"lighting cluster_1_passive\"},{\"offset\":252,\"size\":1,\"name\":\"lighting_flag\"}]")?);
c.define("m_drivers_logitech_onboard_profiles","BUNNY_HOPPING",c.obj(&[(S("offset"),D(37.0)),
(S("size"),D(1.0)),
(S("name"),S("bunny_hopping"))]));
c.define("m_drivers_logitech_onboard_profiles","ANALOG_BUTTON",c.obj(&[(S("offset"),D(38.0)),
(S("size"),D(6.0)),
(S("name"),S("analog_button"))]));
c.define("m_drivers_logitech_onboard_profiles","ANALOG_BUTTON_COUNT",D(2.0));
c.define("m_drivers_logitech_onboard_profiles","ANALOG_BUTTON_BYTES",D(3.0));
c.define("m_drivers_logitech_onboard_profiles","FACTORY_PROFILE_FORMAT_7",c.concat(&[S("\n  03 03 00 00 20 03 20 03 02 b0 04 b0 04 02 40 06\n  40 06 02 60 09 60 09 02 80 0c 80 0c 02 00 00 00\n  00 ff 00 ff ff ff ff ff ff ff ff ff 3c 00 2c 01\n  80 01 00 01 80 01 00 02 80 01 00 04 80 01 00 08\n  80 01 00 10 ff ff ff ff ff ff ff ff ff ff ff ff\n  ff ff ff ff ff ff ff ff ff ff ff ff ff ff ff ff\n  ff ff ff ff ff ff ff ff ff ff ff ff ff ff ff ff\n  ff ff ff ff ff ff ff ff ff ff ff ff ff ff ff ff\n  ff ff ff ff ff ff ff ff ff ff ff ff ff ff ff ff\n  ff ff ff ff ff ff ff ff ff ff ff ff ff ff ff ff\n  ff ff ff ff ff ff ff ff ff ff ff ff ff ff ff ff\n  ff ff ff ff ff ff ff ff ff ff ff ff ff ff ff ff\n  ff ff ff ff ff ff ff ff ff ff ff ff ff ff ff ff\n  03 00 00 00 00 00 1f 40 00 00 00 03 00 00 00 00\n  00 1f 40 00 00 00 03 00 00 00 00 00 1f 40 32 00\n  00 03 00 00 00 00 00 1f 40 32 00 00 03 84 db\n")]));
c.define("m_drivers_logitech_onboard_profiles","FACTORY_PROFILE_FORMAT_8",c.concat(&[S("\n  03 03 00 00 20 03 20 03 02 b0 04 b0 04 02 40 06\n  40 06 02 60 09 60 09 02 80 0c 80 0c 02 00 00 00\n  00 ff 00 ff ff ff 14 08 0c 14 08 0c 3c 00 2c 01\n  80 01 00 01 80 01 00 02 80 01 00 04 80 01 00 08\n  80 01 00 10 ff ff ff ff ff ff ff ff ff ff ff ff\n  ff ff ff ff ff ff ff ff ff ff ff ff ff ff ff ff\n  ff ff ff ff ff ff ff ff ff ff ff ff ff ff ff ff\n  ff ff ff ff ff ff ff ff ff ff ff ff ff ff ff ff\n  ff ff ff ff ff ff ff ff ff ff ff ff ff ff ff ff\n  ff ff ff ff ff ff ff ff ff ff ff ff ff ff ff ff\n  ff ff ff ff ff ff ff ff ff ff ff ff ff ff ff ff\n  ff ff ff ff ff ff ff ff ff ff ff ff ff ff ff ff\n  ff ff ff ff ff ff ff ff ff ff ff ff ff ff ff ff\n  03 00 00 00 00 00 1f 40 00 00 00 03 00 00 00 00\n  00 1f 40 00 00 00 03 00 00 00 00 00 1f 40 32 00\n  00 03 00 00 00 00 00 1f 40 32 00 00 03 2a 38\n")]));
c.define("m_drivers_logitech_onboard_profiles","FACTORY_PROFILES",c.obj(&[(S("7"),c.load("m_drivers_logitech_onboard_profiles",super::m_drivers_logitech_onboard_profiles::init,"FACTORY_PROFILE_FORMAT_7")?),
(S("8"),c.load("m_drivers_logitech_onboard_profiles",super::m_drivers_logitech_onboard_profiles::init,"FACTORY_PROFILE_FORMAT_8")?)]));
c.define("m_drivers_logitech_onboard_profiles","FACTORY_DIRECTORY_SECTORS_FORMAT_8",c.list(&[D(1.0),D(2.0),D(3.0),D(4.0),D(5.0)]));
c.define("m_drivers_logitech_onboard_profiles","FULL_RATE_USB_TRANSPORT_IDS",c.new_(c.global("Set"),&[c.list(&[S("C0A9")])])?);
c.define("m_drivers_logitech_onboard_profiles","BUNNY_HOP_LIMITS",c.obj(&[(S("minMs"),D(100.0)),
(S("maxMs"),D(1000.0)),
(S("stepMs"),D(10.0))]));
c.define("m_drivers_logitech_onboard_profiles","DPI_STAGE_SLOTS",D(5.0));
c.define("m_drivers_logitech_onboard_profiles","PROFILE_STAGE_LOD",c.obj(&[(S("Low"),D(1.0)),
(S("Medium"),D(2.0)),
(S("High"),D(3.0))]));
Ok(U)
}
// isBaseV6 @ 43
fn v_isBaseV6_1(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_profileFormatId_2=Cell::new(U);
store(&v_profileFormatId_2,arg(args,0));
{

return Ok({let left=B(c.cmp(v_profileFormatId_2.get(),D(6.0))>=0.0);if c.truth(left){B(!c.eq(v_profileFormatId_2.get(),D(10.0)))}else{left}});
}
Ok(U)
}
// isProfileWritable @ 100
fn v_isProfileWritable_3(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_profileFormatId_4=Cell::new(U);
store(&v_profileFormatId_4,arg(args,0));
{

return Ok({let left={let left=B(!c.eq(v_profileFormatId_4.get(),Null));if c.truth(left){B(!c.eq(v_profileFormatId_4.get(),U))}else{left}};if c.truth(left){c.method(c.load("m_drivers_logitech_onboard_profiles",super::m_drivers_logitech_onboard_profiles::init,"WRITABLE_FORMATS")?,S("has"),&[v_profileFormatId_4.get()])?}else{left}});
}
Ok(U)
}
// isLodWritableForProduct @ 123
fn v_isLodWritableForProduct_5(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_profileFormatId_6=Cell::new(U);
let v_productId_7=Cell::new(U);
store(&v_profileFormatId_6,arg(args,0));
store(&v_productId_7,arg(args,1));
{

if c.truth(B(!c.truth(c.call(c.load("m_drivers_logitech_onboard_profiles",super::m_drivers_logitech_onboard_profiles::init,"isProfileWritable")?,U,&[v_profileFormatId_6.get()])?))){return Ok(B(false));}
if c.truth(B(!c.truth(c.call(c.load("m_drivers_logitech_onboard_profiles",super::m_drivers_logitech_onboard_profiles::init,"isBaseV6")?,U,&[{let left=v_profileFormatId_6.get();if left.nil(){D(0.0)}else{left}}])?))){return Ok(B(true));}
if c.truth({let left={let left=B(!c.eq(v_productId_7.get(),Null));if c.truth(left){B(!c.eq(v_productId_7.get(),U))}else{left}};if c.truth(left){c.method(c.load("m_drivers_logitech_onboard_profiles",super::m_drivers_logitech_onboard_profiles::init,"UNVERIFIED_LOD_PRODUCT_IDS")?,S("has"),&[v_productId_7.get()])?}else{left}}){return Ok(B(false));}
return Ok(B(true));
}
Ok(U)
}
// supportsProfileWriteProbe @ 135
fn v_supportsProfileWriteProbe_8(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_profileFormatId_9=Cell::new(U);
store(&v_profileFormatId_9,arg(args,0));
{

return Ok({let left={let left=B(!c.eq(v_profileFormatId_9.get(),Null));if c.truth(left){B(!c.eq(v_profileFormatId_9.get(),U))}else{left}};if c.truth(left){c.method(c.load("m_drivers_logitech_onboard_profiles",super::m_drivers_logitech_onboard_profiles::init,"PROFILE_WRITE_PROBE_FORMATS")?,S("has"),&[v_profileFormatId_9.get()])?}else{left}});
}
Ok(U)
}
// supportsFactoryReset @ 141
fn v_supportsFactoryReset_10(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_profileFormatId_11=Cell::new(U);
store(&v_profileFormatId_11,arg(args,0));
{

return Ok({let left={let left=B(!c.eq(v_profileFormatId_11.get(),Null));if c.truth(left){B(!c.eq(v_profileFormatId_11.get(),U))}else{left}};if c.truth(left){c.method(c.load("m_drivers_logitech_onboard_profiles",super::m_drivers_logitech_onboard_profiles::init,"FACTORY_RESET_FORMATS")?,S("has"),&[v_profileFormatId_11.get()])?}else{left}});
}
Ok(U)
}
// supportsOnboardMacros @ 146
fn v_supportsOnboardMacros_12(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_profileFormatId_13=Cell::new(U);
store(&v_profileFormatId_13,arg(args,0));
{

return Ok({let left=c.call(c.load("m_drivers_logitech_onboard_profiles",super::m_drivers_logitech_onboard_profiles::init,"isProfileWritable")?,U,&[v_profileFormatId_13.get()])?;if c.truth(left){B(!c.truth(c.method(c.load("m_drivers_logitech_onboard_profiles",super::m_drivers_logitech_onboard_profiles::init,"UNVERIFIED_MACRO_FORMATS")?,S("has"),&[{let left=v_profileFormatId_13.get();if left.nil(){D(-c.num(D(1.0)))}else{left}}])?))}else{left}});
}
Ok(U)
}
// describeProfileFormat @ 149
fn v_describeProfileFormat_14(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_profileFormatId_15=Cell::new(U);
store(&v_profileFormatId_15,arg(args,0));
{

return Ok(c.obj(&[(S("id"),v_profileFormatId_15.get()),
(S("name"),{let left=c.get(c.load("m_drivers_logitech_onboard_profiles",super::m_drivers_logitech_onboard_profiles::init,"PROFILE_FORMAT_NAMES")?,v_profileFormatId_15.get())?;if left.nil(){S("unknown")}else{left}}),
(S("base"),{if c.truth(c.call(c.load("m_drivers_logitech_onboard_profiles",super::m_drivers_logitech_onboard_profiles::init,"isBaseV6")?,U,&[v_profileFormatId_15.get()])?){S("v6")}else{S("v1")}}),
(S("supported"),{let left={let left=B(c.cmp(v_profileFormatId_15.get(),D(1.0))>=0.0);if c.truth(left){B(c.cmp(v_profileFormatId_15.get(),D(8.0))<=0.0)}else{left}};if !c.truth(left){B(c.eq(v_profileFormatId_15.get(),D(10.0)))}else{left}}),
(S("verified"),c.method(c.load("m_drivers_logitech_onboard_profiles",super::m_drivers_logitech_onboard_profiles::init,"VERIFIED_FORMATS")?,S("has"),&[v_profileFormatId_15.get()])?),
(S("writable"),c.method(c.load("m_drivers_logitech_onboard_profiles",super::m_drivers_logitech_onboard_profiles::init,"WRITABLE_FORMATS")?,S("has"),&[v_profileFormatId_15.get()])?)]));
}
Ok(U)
}
// greatestCommonDivisor @ 294
fn v_greatestCommonDivisor_16(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_left_17=Cell::new(U);
let v_right_18=Cell::new(U);
store(&v_left_17,arg(args,0));
store(&v_right_18,arg(args,1));
{
let v_a_19=Cell::new(U);
let v_b_20=Cell::new(U);
store(&v_a_19,c.method(c.global("Math"),S("abs"),&[v_left_17.get()])?);
store(&v_b_20,c.method(c.global("Math"),S("abs"),&[v_right_18.get()])?);
{'v_loop_21: while c.truth(B(!c.eq(v_b_20.get(),D(0.0)))){c.step()?;'v_loop_21_next: {let _={let val=c.list(&[v_b_20.get(),D(c.num(v_a_19.get())%c.num(v_b_20.get()))]);let v_v_22=val;store(&v_a_19,c.get(v_v_22,D(0.0))?);store(&v_b_20,c.get(v_v_22,D(1.0))?);val};}}}
return Ok(v_a_19.get());
}
Ok(U)
}
// callback @ 307
fn v_callback_28(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_left_29=Cell::new(U);
let v_right_30=Cell::new(U);
store(&v_left_29,arg(args,0));
store(&v_right_30,arg(args,1));
Ok(D(c.num(v_left_29.get())-c.num(v_right_30.get())))
}
// callback @ 306
fn v_callback_31(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_value_32=Cell::new(U);
store(&v_value_32,arg(args,0));
Ok({let left=c.method(c.global("Number"),S("isInteger"),&[v_value_32.get()])?;if c.truth(left){B(c.cmp(v_value_32.get(),D(0.0))>0.0)}else{left}})
}
// dpiStageCapabilitiesForOptions @ 302
fn v_dpiStageCapabilitiesForOptions_23(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_formatCapabilities_24=Cell::new(U);
let v_dpiOptions_25=Cell::new(U);
store(&v_formatCapabilities_24,arg(args,0));
store(&v_dpiOptions_25,arg(args,1));
{
let v_values_26=Cell::new(U);
let v_stepDpi_27=Cell::new(U);
if c.truth({let left=B(c.eq(v_formatCapabilities_24.get(),Null));if !c.truth(left){B(c.eq(c.get(v_dpiOptions_25.get(),S("length"))?,D(0.0)))}else{left}}){return Ok(v_formatCapabilities_24.get());}
store(&v_values_26,c.method(c.method(c.list(&{let mut v_v_33=Vec::new();v_v_33.extend(c.items(c.new_(c.global("Set"),&[v_dpiOptions_25.get()])?)?);v_v_33}),S("filter"),&[c.func(v_callback_31,false,Some(this),&[])])?,S("sort"),&[c.func(v_callback_28,false,Some(this),&[])])?);
if c.truth(B(c.eq(c.get(v_values_26.get(),S("length"))?,D(0.0)))){return Ok(v_formatCapabilities_24.get());}
store(&v_stepDpi_27,c.method(v_values_26.get(),S("reduce"),&[c.load("m_drivers_logitech_onboard_profiles",super::m_drivers_logitech_onboard_profiles::init,"greatestCommonDivisor")?])?);
return Ok(c.obj(&[(S("maxStages"),c.get(v_formatCapabilities_24.get(),S("maxStages"))?),
(S("minDpi"),c.get(v_values_26.get(),D(0.0))?),
(S("maxDpi"),c.method(v_values_26.get(),S("at"),&[D(-c.num(D(1.0)))])?),
(S("stepDpi"),{let left=v_stepDpi_27.get();if !c.truth(left){c.get(v_formatCapabilities_24.get(),S("stepDpi"))?}else{left}})]));
}
Ok(U)
}
// capabilitiesForFormat @ 318
fn v_capabilitiesForFormat_34(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_profileFormatId_35=Cell::new(U);
store(&v_profileFormatId_35,arg(args,0));
{

if c.truth({let left=B(c.eq(v_profileFormatId_35.get(),Null));if !c.truth(left){B(c.eq(v_profileFormatId_35.get(),U))}else{left}}){return Ok(c.load("m_drivers_logitech_onboard_profiles",super::m_drivers_logitech_onboard_profiles::init,"DEFAULT_FORMAT_CAPABILITIES")?);}
return Ok({let left=c.get(c.load("m_drivers_logitech_onboard_profiles",super::m_drivers_logitech_onboard_profiles::init,"FORMAT_CAPABILITIES")?,v_profileFormatId_35.get())?;if left.nil(){c.load("m_drivers_logitech_onboard_profiles",super::m_drivers_logitech_onboard_profiles::init,"DEFAULT_FORMAT_CAPABILITIES")?}else{left}});
}
Ok(U)
}
// callback @ 328
fn v_callback_40(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_capabilities_38=caps[0];
let v_raw_37=caps[1];
let v_name_41=Cell::new(U);
store(&v_name_41,arg(args,0));
Ok(B(c.eq(c.get(c.get(c.val(v_capabilities_38),S("lodEncoding"))?,v_name_41.get())?,c.val(v_raw_37))))
}
// decodeLiftOffLevel @ 324
fn v_decodeLiftOffLevel_36(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_raw_37=c.slot(U);
let v_capabilities_38=c.slot(U);
c.assign(v_raw_37,arg(args,0));
c.assign(v_capabilities_38,arg(args,1));
{
let v_level_39=Cell::new(U);
if c.truth({let left=B(c.eq(c.val(v_raw_37),Null));if !c.truth(left){B(c.eq(c.val(v_raw_37),U))}else{left}}){return Ok(Null);}
store(&v_level_39,c.method(c.method(c.global("Object"),S("keys"),&[c.get(c.val(v_capabilities_38),S("lodEncoding"))?])?,S("find"),&[c.func(v_callback_40,false,Some(this),&[v_capabilities_38,v_raw_37])])?);
return Ok({let left=v_level_39.get();if left.nil(){Null}else{left}});
}
Ok(U)
}
// callback @ 354
fn v_callback_53(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_sum_54=Cell::new(U);
let v_record_55=Cell::new(U);
store(&v_sum_54,arg(args,0));
store(&v_record_55,arg(args,1));
Ok(c.add(v_sum_54.get(),c.get(v_record_55.get(),S("length"))?))
}
// encodeMacroSector @ 337
fn v_encodeMacroSector_42(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_sectorSize_43=Cell::new(U);
let v_steps_44=Cell::new(U);
let v_shape_45=Cell::new(U);
store(&v_sectorSize_43,arg(args,0));
store(&v_steps_44,arg(args,1));
let v_v_46=arg(args,2);store(&v_shape_45,if v_v_46.undef(){c.obj(&[])}else{v_v_46});
{
let v_kind_47=Cell::new(U);
let v_release_48=Cell::new(U);
let v_records_49=Cell::new(U);
let v_length_50=Cell::new(U);
let v_result_51=Cell::new(U);
let v_offset_52=Cell::new(U);
store(&v_kind_47,{let left=c.get(v_shape_45.get(),S("kind"))?;if left.nil(){S("once")}else{left}});
if c.truth(B(!c.truth(c.method(c.list(&[S("once"),S("hold"),S("sequence")]),S("includes"),&[v_kind_47.get()])?))){return Err(c.new_(c.global("Error"),&[S("Toggle macros can't be stored on the mouse.")])?);}
store(&v_release_48,{if c.truth(B(c.eq(v_kind_47.get(),S("sequence")))){{let left=c.get(v_shape_45.get(),S("release"))?;if left.nil(){c.list(&[])}else{left}}}else{c.list(&[])}});
if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_sectorSize_43.get()])?));if !c.truth(left){B(c.cmp(v_sectorSize_43.get(),D(6.0))<0.0)}else{left}};if !c.truth(left){{let left=B(!c.truth(c.get(v_steps_44.get(),S("length"))?));if c.truth(left){B(!c.truth(c.get(v_release_48.get(),S("length"))?))}else{left}}}else{left}}){{

return Err(c.new_(c.global("Error"),&[S("The macro sector geometry or sequence is invalid.")])?);
}}
store(&v_records_49,c.list(&[]));
let _=c.call(c.load("m_drivers_logitech_onboard_profiles",super::m_drivers_logitech_onboard_profiles::init,"macroRecords")?,U,&[v_steps_44.get(),v_records_49.get()])?;
if c.truth(B(c.eq(v_kind_47.get(),S("hold")))){let _=c.method(v_records_49.get(),S("push"),&[c.list(&[c.load("m_drivers_logitech_onboard_profiles",super::m_drivers_logitech_onboard_profiles::init,"MACRO_REPEAT_WHILE_PRESSED")?])])?;}
if c.truth(B(c.eq(v_kind_47.get(),S("sequence")))){{

let _=c.method(v_records_49.get(),S("push"),&[c.list(&[c.load("m_drivers_logitech_onboard_profiles",super::m_drivers_logitech_onboard_profiles::init,"MACRO_WAIT_FOR_RELEASE")?])])?;
let _=c.call(c.load("m_drivers_logitech_onboard_profiles",super::m_drivers_logitech_onboard_profiles::init,"macroRecords")?,U,&[v_release_48.get(),v_records_49.get()])?;
}}
let _=c.method(v_records_49.get(),S("push"),&[c.list(&[D(255.0)])])?;
store(&v_length_50,c.method(v_records_49.get(),S("reduce"),&[c.func(v_callback_53,false,Some(this),&[]),D(0.0)])?);
if c.truth(B(c.cmp(v_length_50.get(),D(c.num(v_sectorSize_43.get())-c.num(D(2.0))))>0.0)){return Err(c.new_(c.global("Error"),&[S("That sequence is too long for one onboard macro sector.")])?);}
store(&v_result_51,c.method(c.new_(c.global("Uint8Array"),&[v_sectorSize_43.get()])?,S("fill"),&[D(255.0)])?);
store(&v_offset_52,D(0.0));
{'v_loop_56: for elem in c.items(v_records_49.get())?{c.step()?;let v_record_57=Cell::new(U);store(&v_record_57,elem);'v_loop_56_next: {{

let _=c.method(v_result_51.get(),S("set"),&[v_record_57.get(),v_offset_52.get()])?;
let _={let old=v_offset_52.get();let new=c.add(old,c.get(v_record_57.get(),S("length"))?);store(&v_offset_52,new);new};
}}}}
return Ok(c.call(c.load("m_drivers_logitech_onboard_profiles",super::m_drivers_logitech_onboard_profiles::init,"applyCrc")?,U,&[v_result_51.get()])?);
}
Ok(U)
}
// callback @ 370
fn v_callback_64(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_ms_65=Cell::new(U);
store(&v_ms_65,arg(args,0));
Ok({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_ms_65.get()])?));if !c.truth(left){B(c.cmp(v_ms_65.get(),D(0.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_ms_65.get(),D(65535.0))>0.0)}else{left}})
}
// callback @ 376
fn v_callback_66(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_step_62=caps[0];
let v_bit_67=Cell::new(U);
store(&v_bit_67,arg(args,0));
Ok(B(!c.eq(D((c.int(c.get(c.val(v_step_62),S("modifiers"))?)&c.int(v_bit_67.get()))as f64),D(0.0))))
}
// callback @ 375
fn v_callback_68(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v___69=Cell::new(U);
let v_bit_70=Cell::new(U);
store(&v___69,arg(args,0));
store(&v_bit_70,arg(args,1));
Ok(D((c.int(D(1.0))<<(c.int(v_bit_70.get())&31))as f64))
}
// macroRecords @ 365
fn v_macroRecords_58(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_steps_59=Cell::new(U);
let v_records_60=Cell::new(U);
store(&v_steps_59,arg(args,0));
store(&v_records_60,arg(args,1));
{

{'v_loop_61: for elem in c.items(v_steps_59.get())?{c.step()?;let v_step_62=c.slot(U);c.assign(v_step_62,elem);'v_loop_61_next: {{
let v_modifiers_63=Cell::new(U);
if c.truth({let left={let left={let left={let left={let left={let left={let left={let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[c.get(c.val(v_step_62),S("key"))?])?));if !c.truth(left){B(c.cmp(c.get(c.val(v_step_62),S("key"))?,D(1.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(c.get(c.val(v_step_62),S("key"))?,D(255.0))>0.0)}else{left}};if !c.truth(left){B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[c.get(c.val(v_step_62),S("modifiers"))?])?))}else{left}};if !c.truth(left){B(c.cmp(c.get(c.val(v_step_62),S("modifiers"))?,D(0.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(c.get(c.val(v_step_62),S("modifiers"))?,D(255.0))>0.0)}else{left}};if !c.truth(left){B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[c.get(c.val(v_step_62),S("delayMs"))?])?))}else{left}};if !c.truth(left){B(c.cmp(c.get(c.val(v_step_62),S("delayMs"))?,D(0.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(c.get(c.val(v_step_62),S("delayMs"))?,D(65535.0))>0.0)}else{left}};if !c.truth(left){c.method(c.list(&[{let left=c.get(c.val(v_step_62),S("holdMs"))?;if left.nil(){D(0.0)}else{left}},{let left=c.get(c.val(v_step_62),S("gapMs"))?;if left.nil(){D(0.0)}else{left}}]),S("some"),&[c.func(v_callback_64,false,Some(this),&[])])?}else{left}}){{

return Err(c.new_(c.global("Error"),&[S("The macro contains an invalid key, modifier, or delay.")])?);
}}
if c.truth(B(c.cmp(c.get(c.val(v_step_62),S("delayMs"))?,D(0.0))>0.0)){let _=c.method(v_records_60.get(),S("push"),&[c.list(&[D(64.0),D((c.int(c.get(c.val(v_step_62),S("delayMs"))?)>>(c.int(D(8.0))&31))as f64),D((c.int(c.get(c.val(v_step_62),S("delayMs"))?)&c.int(D(255.0)))as f64)])])?;}
store(&v_modifiers_63,c.method(c.method(c.global("Array"),S("from"),&[c.obj(&[(S("length"),D(8.0))]),c.func(v_callback_68,false,Some(this),&[])])?,S("filter"),&[c.func(v_callback_66,false,Some(this),&[v_step_62])])?);
{'v_loop_71: for elem in c.items(v_modifiers_63.get())?{c.step()?;let v_modifier_72=Cell::new(U);store(&v_modifier_72,elem);'v_loop_71_next: {let _=c.method(v_records_60.get(),S("push"),&[c.list(&[D(67.0),v_modifier_72.get(),D(0.0)])])?;}}}
let _=c.method(v_records_60.get(),S("push"),&[c.list(&[D(67.0),D(0.0),c.get(c.val(v_step_62),S("key"))?])])?;
if c.truth(c.get(c.val(v_step_62),S("holdMs"))?){let _=c.method(v_records_60.get(),S("push"),&[c.list(&[D(64.0),D((c.int(c.get(c.val(v_step_62),S("holdMs"))?)>>(c.int(D(8.0))&31))as f64),D((c.int(c.get(c.val(v_step_62),S("holdMs"))?)&c.int(D(255.0)))as f64)])])?;}
let _=c.method(v_records_60.get(),S("push"),&[c.list(&[D(68.0),D(0.0),c.get(c.val(v_step_62),S("key"))?])])?;
{'v_loop_73: for elem in c.items(c.method(v_modifiers_63.get(),S("reverse"),&[])?)?{c.step()?;let v_modifier_74=Cell::new(U);store(&v_modifier_74,elem);'v_loop_73_next: {let _=c.method(v_records_60.get(),S("push"),&[c.list(&[D(68.0),v_modifier_74.get(),D(0.0)])])?;}}}
if c.truth(c.get(c.val(v_step_62),S("gapMs"))?){let _=c.method(v_records_60.get(),S("push"),&[c.list(&[D(64.0),D((c.int(c.get(c.val(v_step_62),S("gapMs"))?)>>(c.int(D(8.0))&31))as f64),D((c.int(c.get(c.val(v_step_62),S("gapMs"))?)&c.int(D(255.0)))as f64)])])?;}
}}}}
}
Ok(U)
}
// macroJumpTargets @ 389
fn v_macroJumpTargets_75(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_bytes_76=Cell::new(U);
store(&v_bytes_76,arg(args,0));
{
let v_targets_77=Cell::new(U);
store(&v_targets_77,c.list(&[]));
{let v_index_79=Cell::new(U);store(&v_index_79,D(0.0));'v_loop_78: while c.truth(B(c.cmp(v_index_79.get(),D(c.num(c.get(v_bytes_76.get(),S("length"))?)-c.num(D(2.0))))<0.0)){c.step()?;'v_loop_78_next: {{
let v_code_80=Cell::new(U);
let v_size_81=Cell::new(U);
store(&v_code_80,c.get(v_bytes_76.get(),v_index_79.get())?);
store(&v_size_81,{if c.truth({let left=B(c.eq(v_code_80.get(),D(255.0)));if !c.truth(left){B(c.cmp(v_code_80.get(),D(64.0))<0.0)}else{left}}){D(1.0)}else{{if c.truth(B(c.cmp(v_code_80.get(),D(96.0))<0.0)){D(3.0)}else{{if c.truth(B(c.cmp(v_code_80.get(),D(128.0))<0.0)){D(5.0)}else{D(0.0)}}}}}});
if c.truth({let left=B(!c.truth(v_size_81.get()));if !c.truth(left){B(c.cmp(c.add(v_index_79.get(),v_size_81.get()),D(c.num(c.get(v_bytes_76.get(),S("length"))?)-c.num(D(2.0))))>0.0)}else{left}}){return Ok(Null);}
if c.truth(B(c.eq(v_size_81.get(),D(5.0)))){let _=c.method(v_targets_77.get(),S("push"),&[D((c.int(D((c.int(c.get(v_bytes_76.get(),c.add(v_index_79.get(),D(1.0)))?)<<(c.int(D(8.0))&31))as f64))|c.int(c.get(v_bytes_76.get(),c.add(v_index_79.get(),D(2.0)))?))as f64)])?;}
let _={let old=v_index_79.get();let new=c.add(old,v_size_81.get());store(&v_index_79,new);new};
}}}}
return Ok(v_targets_77.get());
}
Ok(U)
}
// callback @ 404
fn v_callback_85(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_byte_86=Cell::new(U);
store(&v_byte_86,arg(args,0));
Ok(B(c.eq(v_byte_86.get(),D(0.0))))
}
// callback @ 404
fn v_callback_87(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_all_84=caps[0];
let v_byte_88=Cell::new(U);
let v_index_89=Cell::new(U);
store(&v_byte_88,arg(args,0));
store(&v_index_89,arg(args,1));
Ok({let left=B(c.eq(v_byte_88.get(),D(255.0)));if !c.truth(left){{let left=B(c.eq(v_index_89.get(),D(c.num(c.get(c.val(v_all_84),S("length"))?)-c.num(D(1.0)))));if c.truth(left){B(c.eq(v_byte_88.get(),D(0.0)))}else{left}}}else{left}})
}
// isBlankSector @ 402
fn v_isBlankSector_82(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_bytes_83=Cell::new(U);
store(&v_bytes_83,arg(args,0));
{
let v_all_84=c.slot(U);
c.assign(v_all_84,c.method(c.global("Array"),S("from"),&[v_bytes_83.get()])?);
return Ok({let left=c.method(c.val(v_all_84),S("every"),&[c.func(v_callback_85,false,Some(this),&[])])?;if !c.truth(left){c.method(c.val(v_all_84),S("every"),&[c.func(v_callback_87,false,Some(this),&[v_all_84])])?}else{left}});
}
Ok(U)
}
// macroSectorOf @ 406
fn v_macroSectorOf_90(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_raw_91=Cell::new(U);
store(&v_raw_91,arg(args,0));
{

if c.truth({let left={let left={let left=B(!c.truth(v_raw_91.get()));if !c.truth(left){B(!c.eq(c.get(v_raw_91.get(),D(0.0))?,D(0.0)))}else{left}};if !c.truth(left){B(!c.eq(c.get(v_raw_91.get(),D(2.0))?,D(0.0)))}else{left}};if !c.truth(left){B(!c.truth(c.get(v_raw_91.get(),D(1.0))?))}else{left}}){return Ok(U);}
return Ok(c.get(v_raw_91.get(),D(1.0))?);
}
Ok(U)
}
// callback @ 416
fn v_callback_101(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_name_98=caps[0];
let v_candidate_102=Cell::new(U);
store(&v_candidate_102,arg(args,0));
Ok(B(c.eq(c.get(v_candidate_102.get(),S("name"))?,c.val(v_name_98))))
}
// encodeMacroButtonAssignment @ 411
fn v_encodeMacroButtonAssignment_92(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_profile_93=Cell::new(U);
let v_profileFormatId_94=Cell::new(U);
let v_layer_95=Cell::new(U);
let v_button_96=Cell::new(U);
let v_macroSector_97=Cell::new(U);
store(&v_profile_93,arg(args,0));
store(&v_profileFormatId_94,arg(args,1));
store(&v_layer_95,arg(args,2));
store(&v_button_96,arg(args,3));
store(&v_macroSector_97,arg(args,4));
{
let v_name_98=c.slot(U);
let v_component_99=Cell::new(U);
let v_result_100=Cell::new(U);
if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_macroSector_97.get()])?));if !c.truth(left){B(c.cmp(v_macroSector_97.get(),D(1.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_macroSector_97.get(),D(255.0))>0.0)}else{left}}){{

return Err(c.new_(c.global("Error"),&[S("The macro sector cannot be represented by this profile format.")])?);
}}
c.assign(v_name_98,{if c.truth(B(c.eq(v_layer_95.get(),S("primary")))){S("button_functions")}else{S("g_shift_function")}});
store(&v_component_99,c.method(c.call(c.load("m_drivers_logitech_onboard_profiles",super::m_drivers_logitech_onboard_profiles::init,"componentsForFormat")?,U,&[v_profileFormatId_94.get()])?,S("find"),&[c.func(v_callback_101,false,Some(this),&[v_name_98])])?);
if c.truth({let left={let left={let left=B(!c.truth(v_component_99.get()));if !c.truth(left){B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_button_96.get()])?))}else{left}};if !c.truth(left){B(c.cmp(v_button_96.get(),D(0.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_button_96.get(),D(c.num(c.get(v_component_99.get(),S("size"))?)/c.num(D(4.0))))>=0.0)}else{left}}){{

return Err(c.new_(c.global("Error"),&[S("That button is outside this profile format's assignment table.")])?);
}}
store(&v_result_100,c.method(v_profile_93.get(),S("slice"),&[])?);
let _=c.method(v_result_100.get(),S("set"),&[c.list(&[D(0.0),v_macroSector_97.get(),D(0.0),D(0.0)]),c.add(c.get(v_component_99.get(),S("offset"))?,D(c.num(v_button_96.get())*c.num(D(4.0))))])?;
return Ok(c.call(c.load("m_drivers_logitech_onboard_profiles",super::m_drivers_logitech_onboard_profiles::init,"applyCrc")?,U,&[v_result_100.get()])?);
}
Ok(U)
}
// callback @ 460
fn v_callback_112(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_raw_104=caps[0];
let v_value_113=Cell::new(U);
let v_index_114=Cell::new(U);
store(&v_value_113,arg(args,0));
store(&v_index_114,arg(args,1));
Ok(B(c.eq(v_value_113.get(),c.get(c.val(v_raw_104),v_index_114.get())?)))
}
// callback @ 460
fn v_callback_109(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_raw_104=caps[0];
let v_record_110=Cell::new(U);
let v_v_111=arg(args,0);store(&v_record_110,c.get(v_v_111,D(1.0))?);
Ok(c.method(v_record_110.get(),S("every"),&[c.func(v_callback_112,false,Some(this),&[v_raw_104])])?)
}
// callback @ 475
fn v_callback_118(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_byte_119=Cell::new(U);
store(&v_byte_119,arg(args,0));
Ok(c.method(c.method(v_byte_119.get(),S("toString"),&[D(16.0)])?,S("padStart"),&[D(2.0),S("0")])?)
}
// decodeOnboardButtonBinding @ 458
fn v_decodeOnboardButtonBinding_103(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_raw_104=c.slot(U);
c.assign(v_raw_104,arg(args,0));
{
let v_knownAction_105=Cell::new(U);
let v_sector_106=Cell::new(U);
let v_hex_107=Cell::new(U);
store(&v_knownAction_105,'v_opt_108: {c.get({let optional=c.method(c.method(c.global("Object"),S("entries"),&[c.load("m_drivers_logitech_onboard_profiles",super::m_drivers_logitech_onboard_profiles::init,"ACTION_RECORDS")?])?,S("find"),&[c.func(v_callback_109,false,Some(this),&[v_raw_104])])?;if optional.nil(){break 'v_opt_108 U;}optional},D(0.0))?});
if c.truth(v_knownAction_105.get()){return Ok(c.obj(&[(S("kind"),S("action")),
(S("action"),v_knownAction_105.get())]));}
if c.truth({let left=B(c.eq(c.get(c.val(v_raw_104),D(0.0))?,D(128.0)));if c.truth(left){B(c.eq(c.get(c.val(v_raw_104),D(1.0))?,D(2.0)))}else{left}}){{
let v_modifiers_115=Cell::new(U);
let v_key_116=Cell::new(U);
store(&v_modifiers_115,{let left=c.get(c.val(v_raw_104),D(2.0))?;if left.nil(){D(0.0)}else{left}});
store(&v_key_116,{let left=c.get(c.val(v_raw_104),D(3.0))?;if left.nil(){D(0.0)}else{left}});
return Ok(c.obj(&[(S("kind"),S("keyboard")),
(S("key"),v_key_116.get()),
(S("modifiers"),v_modifiers_115.get()),
(S("label"),c.call(c.load("m_logitech_persistent_remapping",super::m_logitech_persistent_remapping::init,"formatLogitechKeyChord")?,U,&[v_modifiers_115.get(),v_key_116.get()])?)]));
}}
if c.truth({let left=B(c.eq(c.get(c.val(v_raw_104),D(0.0))?,D(128.0)));if c.truth(left){B(c.eq(c.get(c.val(v_raw_104),D(1.0))?,D(3.0)))}else{left}}){{
let v_usage_117=Cell::new(U);
store(&v_usage_117,D((c.int(D((c.int({let left=c.get(c.val(v_raw_104),D(2.0))?;if left.nil(){D(0.0)}else{left}})<<(c.int(D(8.0))&31))as f64))|c.int({let left=c.get(c.val(v_raw_104),D(3.0))?;if left.nil(){D(0.0)}else{left}}))as f64));
return Ok(c.obj(&[(S("kind"),S("consumer")),
(S("usage"),v_usage_117.get()),
(S("label"),c.call(c.load("m_logitech_persistent_remapping",super::m_logitech_persistent_remapping::init,"logitechConsumerUsageName")?,U,&[v_usage_117.get()])?)]));
}}
store(&v_sector_106,c.call(c.load("m_drivers_logitech_onboard_profiles",super::m_drivers_logitech_onboard_profiles::init,"macroSectorOf")?,U,&[c.val(v_raw_104)])?);
if c.truth(v_sector_106.get()){return Ok(c.obj(&[(S("kind"),S("macro")),
(S("sector"),v_sector_106.get()),
(S("offset"),{let left=c.get(c.val(v_raw_104),D(3.0))?;if left.nil(){D(0.0)}else{left}}),
(S("label"),c.concat(&[S("Macro (sector "),v_sector_106.get(),S(")")]))]));}
store(&v_hex_107,c.method(c.method(c.val(v_raw_104),S("map"),&[c.func(v_callback_118,false,Some(this),&[])])?,S("join"),&[S(" ")])?);
return Ok(c.obj(&[(S("kind"),S("custom")),
(S("raw"),c.list(&{let mut v_v_120=Vec::new();v_v_120.extend(c.items(c.val(v_raw_104))?);v_v_120})),
(S("label"),c.concat(&[S("Custom ("),v_hex_107.get(),S(")")]))]));
}
Ok(U)
}
// decodeButtonAssignments @ 478
fn v_decodeButtonAssignments_121(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_bytes_122=Cell::new(U);
let v_component_123=Cell::new(U);
store(&v_bytes_122,arg(args,0));
store(&v_component_123,arg(args,1));
{
let v_result_124=Cell::new(U);
store(&v_result_124,c.list(&[]));
{let v_button_126=Cell::new(U);store(&v_button_126,D(0.0));'v_loop_125: while c.truth(B(c.cmp(v_button_126.get(),D(c.num(c.get(v_component_123.get(),S("size"))?)/c.num(D(4.0))))<0.0)){c.step()?;'v_loop_125_next: {{
let v_raw_127=Cell::new(U);
let v_binding_128=Cell::new(U);
let v_action_129=Cell::new(U);
let v_label_130=Cell::new(U);
store(&v_raw_127,c.list(&{let mut v_v_131=Vec::new();v_v_131.extend(c.items(c.method(v_bytes_122.get(),S("slice"),&[c.add(c.get(v_component_123.get(),S("offset"))?,D(c.num(v_button_126.get())*c.num(D(4.0)))),c.add(c.add(c.get(v_component_123.get(),S("offset"))?,D(c.num(v_button_126.get())*c.num(D(4.0)))),D(4.0))])?)?);v_v_131}));
if c.truth(B(c.cmp(c.get(v_raw_127.get(),S("length"))?,D(4.0))<0.0)){break 'v_loop_125;}
store(&v_binding_128,c.call(c.load("m_drivers_logitech_onboard_profiles",super::m_drivers_logitech_onboard_profiles::init,"decodeOnboardButtonBinding")?,U,&[v_raw_127.get()])?);
store(&v_action_129,{if c.truth(B(c.eq(c.get(v_binding_128.get(),S("kind"))?,S("action")))){c.get(v_binding_128.get(),S("action"))?}else{S("Custom")}});
store(&v_label_130,{if c.truth(B(c.eq(c.get(v_binding_128.get(),S("kind"))?,S("action")))){c.get(v_binding_128.get(),S("action"))?}else{c.get(v_binding_128.get(),S("label"))?}});
let _=c.method(v_result_124.get(),S("push"),&[c.obj(&[(S("button"),v_button_126.get()),
(S("action"),v_action_129.get()),
(S("binding"),v_binding_128.get()),
(S("label"),v_label_130.get()),
(S("raw"),v_raw_127.get())])])?;
}}let _={let old=v_button_126.get();let new=c.add(old,D(1.0));store(&v_button_126,new);new};}}
return Ok(v_result_124.get());
}
Ok(U)
}
// callback @ 493
fn v_callback_143(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_name_138=caps[0];
let v_candidate_144=Cell::new(U);
store(&v_candidate_144,arg(args,0));
Ok(B(c.eq(c.get(v_candidate_144.get(),S("name"))?,c.val(v_name_138))))
}
// callback @ 500
fn v_callback_145(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_byte_146=Cell::new(U);
store(&v_byte_146,arg(args,0));
Ok({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_byte_146.get()])?));if !c.truth(left){B(c.cmp(v_byte_146.get(),D(0.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_byte_146.get(),D(255.0))>0.0)}else{left}})
}
// encodeButtonAssignment @ 491
fn v_encodeButtonAssignment_132(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_sector_133=Cell::new(U);
let v_profileFormatId_134=Cell::new(U);
let v_layer_135=Cell::new(U);
let v_button_136=Cell::new(U);
let v_binding_137=Cell::new(U);
store(&v_sector_133,arg(args,0));
store(&v_profileFormatId_134,arg(args,1));
store(&v_layer_135,arg(args,2));
store(&v_button_136,arg(args,3));
store(&v_binding_137,arg(args,4));
{
let v_name_138=c.slot(U);
let v_component_139=Cell::new(U);
let v_normalized_140=Cell::new(U);
let v_record_141=Cell::new(U);
let v_result_142=Cell::new(U);
c.assign(v_name_138,{if c.truth(B(c.eq(v_layer_135.get(),S("primary")))){S("button_functions")}else{S("g_shift_function")}});
store(&v_component_139,c.method(c.call(c.load("m_drivers_logitech_onboard_profiles",super::m_drivers_logitech_onboard_profiles::init,"componentsForFormat")?,U,&[v_profileFormatId_134.get()])?,S("find"),&[c.func(v_callback_143,false,Some(this),&[v_name_138])])?);
if c.truth({let left={let left={let left=B(!c.truth(v_component_139.get()));if !c.truth(left){B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_button_136.get()])?))}else{left}};if !c.truth(left){B(c.cmp(v_button_136.get(),D(0.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_button_136.get(),D(c.num(c.get(v_component_139.get(),S("size"))?)/c.num(D(4.0))))>=0.0)}else{left}}){{

return Err(c.new_(c.global("Error"),&[S("That button is outside this profile format's assignment table.")])?);
}}
store(&v_normalized_140,{if c.truth(B(c.eq(S(c.typeof_(v_binding_137.get())),S("string")))){c.obj(&[(S("kind"),S("action")),
(S("action"),v_binding_137.get())])}else{v_binding_137.get()}});
if c.truth({let left=B(c.eq(c.get(v_normalized_140.get(),S("kind"))?,S("stored")));if c.truth(left){{let left=B(!c.eq(c.get(c.get(v_normalized_140.get(),S("raw"))?,S("length"))?,D(4.0)));if !c.truth(left){c.method(c.get(v_normalized_140.get(),S("raw"))?,S("some"),&[c.func(v_callback_145,false,Some(this),&[])])?}else{left}}}else{left}}){{

return Err(c.new_(c.global("Error"),&[S("A stored button record is four bytes.")])?);
}}
store(&v_record_141,{if c.truth(B(c.eq(c.get(v_normalized_140.get(),S("kind"))?,S("action")))){c.get(c.load("m_drivers_logitech_onboard_profiles",super::m_drivers_logitech_onboard_profiles::init,"ACTION_RECORDS")?,c.get(v_normalized_140.get(),S("action"))?)?}else{{if c.truth(B(c.eq(c.get(v_normalized_140.get(),S("kind"))?,S("stored")))){c.get(v_normalized_140.get(),S("raw"))?}else{{if c.truth(B(c.eq(c.get(v_normalized_140.get(),S("kind"))?,S("keyboard")))){c.list(&[D(128.0),D(2.0),D((c.int(c.get(v_normalized_140.get(),S("modifiers"))?)&c.int(D(255.0)))as f64),D((c.int(c.get(v_normalized_140.get(),S("key"))?)&c.int(D(255.0)))as f64)])}else{c.list(&[D(128.0),D(3.0),D((c.int(D((c.int(c.get(v_normalized_140.get(),S("usage"))?)>>(c.int(D(8.0))&31))as f64))&c.int(D(255.0)))as f64),D((c.int(c.get(v_normalized_140.get(),S("usage"))?)&c.int(D(255.0)))as f64)])}}}}}});
store(&v_result_142,c.method(v_sector_133.get(),S("slice"),&[])?);
let _=c.method(v_result_142.get(),S("set"),&[v_record_141.get(),c.add(c.get(v_component_139.get(),S("offset"))?,D(c.num(v_button_136.get())*c.num(D(4.0))))])?;
return Ok(c.call(c.load("m_drivers_logitech_onboard_profiles",super::m_drivers_logitech_onboard_profiles::init,"applyCrc")?,U,&[v_result_142.get()])?);
}
Ok(U)
}
// layoutForFormat @ 539
fn v_layoutForFormat_147(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_profileFormatId_148=Cell::new(U);
store(&v_profileFormatId_148,arg(args,0));
{
let v_base_149=Cell::new(U);
store(&v_base_149,{if c.truth(c.call(c.load("m_drivers_logitech_onboard_profiles",super::m_drivers_logitech_onboard_profiles::init,"isBaseV6")?,U,&[v_profileFormatId_148.get()])?){c.load("m_drivers_logitech_onboard_profiles",super::m_drivers_logitech_onboard_profiles::init,"LAYOUT_V6")?}else{c.load("m_drivers_logitech_onboard_profiles",super::m_drivers_logitech_onboard_profiles::init,"LAYOUT_V1")?}});
return Ok({let v_obj_150=c.obj(&[]);c.copy(v_obj_150,v_base_149.get())?;
c.set(v_obj_150,S("dpiY"),{if c.truth(B(c.eq(v_profileFormatId_148.get(),D(10.0)))){D(86.0)}else{Null}})?;
c.set(v_obj_150,S("bunnyHopping"),{if c.truth({let left=c.call(c.load("m_drivers_logitech_onboard_profiles",super::m_drivers_logitech_onboard_profiles::init,"isBaseV6")?,U,&[v_profileFormatId_148.get()])?;if c.truth(left){B(c.cmp(v_profileFormatId_148.get(),D(7.0))>=0.0)}else{left}}){D(37.0)}else{Null}})?;v_obj_150});
}
Ok(U)
}
// callback @ 597
fn v_callback_154(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_sector_152=caps[0];
let v___155=Cell::new(U);
let v_button_156=Cell::new(U);
store(&v___155,arg(args,0));
store(&v_button_156,arg(args,1));
{
let v_base_157=Cell::new(U);
store(&v_base_157,c.add(c.get(c.load("m_drivers_logitech_onboard_profiles",super::m_drivers_logitech_onboard_profiles::init,"ANALOG_BUTTON")?,S("offset"))?,D(c.num(v_button_156.get())*c.num(c.load("m_drivers_logitech_onboard_profiles",super::m_drivers_logitech_onboard_profiles::init,"ANALOG_BUTTON_BYTES")?))));
return Ok(c.obj(&[(S("actuation"),D((c.int({let left=c.get(c.val(v_sector_152),v_base_157.get())?;if left.nil(){D(0.0)}else{left}})>>(c.int(D(2.0))&31))as f64)),
(S("rapidTrigger"),D((c.int({let left=c.get(c.val(v_sector_152),c.add(v_base_157.get(),D(1.0)))?;if left.nil(){D(0.0)}else{left}})>>(c.int(D(2.0))&31))as f64)),
(S("haptics"),D((c.int({let left=c.get(c.val(v_sector_152),c.add(v_base_157.get(),D(2.0)))?;if left.nil(){D(0.0)}else{left}})>>(c.int(D(2.0))&31))as f64)),
(S("rapidTriggerEnabled"),B(c.eq(D((c.int({let left=c.get(c.val(v_sector_152),c.add(v_base_157.get(),D(1.0)))?;if left.nil(){D(0.0)}else{left}})&c.int(D(1.0)))as f64),D(1.0))))]));
}
Ok(U)
}
// decodeAnalogButtons @ 594
fn v_decodeAnalogButtons_151(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_sector_152=c.slot(U);
let v_profileFormatId_153=Cell::new(U);
c.assign(v_sector_152,arg(args,0));
store(&v_profileFormatId_153,arg(args,1));
{

if c.truth({let left=B(!c.truth(c.call(c.load("m_drivers_logitech_onboard_profiles",super::m_drivers_logitech_onboard_profiles::init,"isBaseV6")?,U,&[v_profileFormatId_153.get()])?));if !c.truth(left){B(c.cmp(v_profileFormatId_153.get(),D(8.0))<0.0)}else{left}}){return Ok(Null);}
return Ok(c.method(c.global("Array"),S("from"),&[c.obj(&[(S("length"),c.load("m_drivers_logitech_onboard_profiles",super::m_drivers_logitech_onboard_profiles::init,"ANALOG_BUTTON_COUNT")?)]),c.func(v_callback_154,false,Some(this),&[v_sector_152])])?);
}
Ok(U)
}
// encodeAnalogButtons @ 612
fn v_encodeAnalogButtons_158(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_sector_159=Cell::new(U);
let v_profileFormatId_160=Cell::new(U);
let v_buttons_161=Cell::new(U);
store(&v_sector_159,arg(args,0));
store(&v_profileFormatId_160,arg(args,1));
store(&v_buttons_161,arg(args,2));
{
let v_result_162=Cell::new(U);
if c.truth({let left=B(!c.truth(c.call(c.load("m_drivers_logitech_onboard_profiles",super::m_drivers_logitech_onboard_profiles::init,"isBaseV6")?,U,&[v_profileFormatId_160.get()])?));if !c.truth(left){B(c.cmp(v_profileFormatId_160.get(),D(8.0))<0.0)}else{left}}){return Err(c.new_(c.global("Error"),&[S("This profile format has no analog button settings.")])?);}
store(&v_result_162,c.method(v_sector_159.get(),S("slice"),&[])?);
{'v_loop_163: for elem in c.items(v_buttons_161.get())?{c.step()?;let v_entry_164=Cell::new(U);store(&v_entry_164,elem);'v_loop_163_next: {{
let v_base_165=Cell::new(U);
let v_enabledBit_166=Cell::new(U);
if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[c.get(v_entry_164.get(),S("button"))?])?));if !c.truth(left){B(c.cmp(c.get(v_entry_164.get(),S("button"))?,D(0.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(c.get(v_entry_164.get(),S("button"))?,c.load("m_drivers_logitech_onboard_profiles",super::m_drivers_logitech_onboard_profiles::init,"ANALOG_BUTTON_COUNT")?)>=0.0)}else{left}}){{

return Err(c.new_(c.global("Error"),&[S("Analog button settings exist for the left and right primary buttons only.")])?);
}}
{'v_loop_167: for elem in c.items(c.list(&[c.get(v_entry_164.get(),S("actuation"))?,c.get(v_entry_164.get(),S("rapidTrigger"))?,c.get(v_entry_164.get(),S("haptics"))?]))?{c.step()?;let v_value_168=Cell::new(U);store(&v_value_168,elem);'v_loop_167_next: {{

if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_value_168.get()])?));if !c.truth(left){B(c.cmp(v_value_168.get(),D(0.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_value_168.get(),D(63.0))>0.0)}else{left}}){{

return Err(c.new_(c.global("Error"),&[S("An analog button setting is outside what the profile can store.")])?);
}}
}}}}
store(&v_base_165,c.add(c.get(c.load("m_drivers_logitech_onboard_profiles",super::m_drivers_logitech_onboard_profiles::init,"ANALOG_BUTTON")?,S("offset"))?,D(c.num(c.get(v_entry_164.get(),S("button"))?)*c.num(c.load("m_drivers_logitech_onboard_profiles",super::m_drivers_logitech_onboard_profiles::init,"ANALOG_BUTTON_BYTES")?))));
store(&v_enabledBit_166,{if c.truth(B(c.eq(c.get(v_entry_164.get(),S("rapidTriggerEnabled"))?,U))){D((c.int({let left=c.get(v_result_162.get(),c.add(v_base_165.get(),D(1.0)))?;if left.nil(){D(0.0)}else{left}})&c.int(D(1.0)))as f64)}else{{if c.truth(c.get(v_entry_164.get(),S("rapidTriggerEnabled"))?){D(1.0)}else{D(0.0)}}}});
let _={let obj=v_result_162.get();let key=v_base_165.get();c.set(obj,key,D((c.int(c.get(v_entry_164.get(),S("actuation"))?)<<(c.int(D(2.0))&31))as f64))?};
let _={let obj=v_result_162.get();let key=c.add(v_base_165.get(),D(1.0));c.set(obj,key,D((c.int(D((c.int(c.get(v_entry_164.get(),S("rapidTrigger"))?)<<(c.int(D(2.0))&31))as f64))|c.int(v_enabledBit_166.get()))as f64))?};
let _={let obj=v_result_162.get();let key=c.add(v_base_165.get(),D(2.0));c.set(obj,key,D((c.int(c.get(v_entry_164.get(),S("haptics"))?)<<(c.int(D(2.0))&31))as f64))?};
}}}}
return Ok(c.call(c.load("m_drivers_logitech_onboard_profiles",super::m_drivers_logitech_onboard_profiles::init,"applyCrc")?,U,&[v_result_162.get()])?);
}
Ok(U)
}
// callback @ 641
fn v_callback_176(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_component_177=Cell::new(U);
store(&v_component_177,arg(args,0));
Ok(B(c.eq(c.get(v_component_177.get(),S("name"))?,S("button_functions"))))
}
// callback @ 649
fn v_callback_179(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_left_180=Cell::new(U);
let v_right_181=Cell::new(U);
store(&v_left_180,arg(args,0));
store(&v_right_181,arg(args,1));
Ok(D(c.num(c.get(v_left_180.get(),S("offset"))?)-c.num(c.get(v_right_181.get(),S("offset"))?)))
}
// componentsForFormat @ 636
fn v_componentsForFormat_169(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_profileFormatId_170=Cell::new(U);
store(&v_profileFormatId_170,arg(args,0));
{
let v_v6_171=Cell::new(U);
let v_components_172=Cell::new(U);
store(&v_v6_171,c.call(c.load("m_drivers_logitech_onboard_profiles",super::m_drivers_logitech_onboard_profiles::init,"isBaseV6")?,U,&[v_profileFormatId_170.get()])?);
store(&v_components_172,{if c.truth(v_v6_171.get()){c.list(&{let mut v_v_173=Vec::new();v_v_173.extend(c.items(c.load("m_drivers_logitech_onboard_profiles",super::m_drivers_logitech_onboard_profiles::init,"COMPONENTS_V6")?)?);v_v_173})}else{c.list(&{let mut v_v_174=Vec::new();v_v_174.extend(c.items(c.load("m_drivers_logitech_onboard_profiles",super::m_drivers_logitech_onboard_profiles::init,"COMPONENTS_V1")?)?);v_v_174})}});
if c.truth(B(c.eq(v_profileFormatId_170.get(),D(10.0)))){{
let v_index_175=Cell::new(U);
store(&v_index_175,c.method(v_components_172.get(),S("findIndex"),&[c.func(v_callback_176,false,Some(this),&[])])?);
let _={let obj=v_components_172.get();let key=v_index_175.get();c.set(obj,key,{let v_obj_178=c.obj(&[]);c.copy(v_obj_178,c.get(v_components_172.get(),v_index_175.get())?)?;
c.set(v_obj_178,S("size"),D(52.0))?;v_obj_178})?};
let _=c.method(v_components_172.get(),S("push"),&[c.obj(&[(S("offset"),D(86.0)),
(S("size"),D(10.0)),
(S("name"),S("dpi_y"))])])?;
}}
if c.truth({let left=v_v6_171.get();if c.truth(left){B(c.cmp(v_profileFormatId_170.get(),D(7.0))>=0.0)}else{left}}){let _=c.method(v_components_172.get(),S("push"),&[c.load("m_drivers_logitech_onboard_profiles",super::m_drivers_logitech_onboard_profiles::init,"BUNNY_HOPPING")?])?;}
if c.truth({let left=v_v6_171.get();if c.truth(left){B(c.cmp(v_profileFormatId_170.get(),D(8.0))>=0.0)}else{left}}){let _=c.method(v_components_172.get(),S("push"),&[c.load("m_drivers_logitech_onboard_profiles",super::m_drivers_logitech_onboard_profiles::init,"ANALOG_BUTTON")?])?;}
return Ok(c.method(v_components_172.get(),S("sort"),&[c.func(v_callback_179,false,Some(this),&[])])?);
}
Ok(U)
}
// callback @ 659
fn v_callback_188(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_offset_184=caps[0];
let v_component_189=Cell::new(U);
store(&v_component_189,arg(args,0));
Ok({let left=B(c.cmp(c.val(v_offset_184),c.get(v_component_189.get(),S("offset"))?)>=0.0);if c.truth(left){B(c.cmp(c.val(v_offset_184),c.add(c.get(v_component_189.get(),S("offset"))?,c.get(v_component_189.get(),S("size"))?))<0.0)}else{left}})
}
// describeOffset @ 655
fn v_describeOffset_182(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_profileFormatId_183=Cell::new(U);
let v_offset_184=c.slot(U);
let v_sectorSize_185=Cell::new(U);
store(&v_profileFormatId_183,arg(args,0));
c.assign(v_offset_184,arg(args,1));
let v_v_186=arg(args,2);store(&v_sectorSize_185,if v_v_186.undef(){D(255.0)}else{v_v_186});
{
let v_owner_187=Cell::new(U);
if c.truth(B(c.cmp(c.val(v_offset_184),D(c.num(v_sectorSize_185.get())-c.num(D(2.0))))>=0.0)){return Ok(S("checksum"));}
store(&v_owner_187,c.method(c.call(c.load("m_drivers_logitech_onboard_profiles",super::m_drivers_logitech_onboard_profiles::init,"componentsForFormat")?,U,&[v_profileFormatId_183.get()])?,S("find"),&[c.func(v_callback_188,false,Some(this),&[v_offset_184])])?);
return Ok({if c.truth(v_owner_187.get()){c.concat(&[S(""),c.get(v_owner_187.get(),S("name"))?,S(" +"),D(c.num(c.val(v_offset_184))-c.num(c.get(v_owner_187.get(),S("offset"))?)),S("")])}else{Null}});
}
Ok(U)
}
// parseProfilesInfo @ 662
fn v_parseProfilesInfo_190(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_reply_191=Cell::new(U);
store(&v_reply_191,arg(args,0));
{

return Ok(c.obj(&[(S("memoryModelId"),{let left=c.get(v_reply_191.get(),D(3.0))?;if left.nil(){D(0.0)}else{left}}),
(S("profileFormatId"),{let left=c.get(v_reply_191.get(),D(4.0))?;if left.nil(){D(0.0)}else{left}}),
(S("macroFormatId"),{let left=c.get(v_reply_191.get(),D(5.0))?;if left.nil(){D(0.0)}else{left}}),
(S("profileCount"),{let left=c.get(v_reply_191.get(),D(6.0))?;if left.nil(){D(0.0)}else{left}}),
(S("buttonCount"),{let left=c.get(v_reply_191.get(),D(8.0))?;if left.nil(){D(0.0)}else{left}}),
(S("sectorCount"),{let left=c.get(v_reply_191.get(),D(9.0))?;if left.nil(){D(0.0)}else{left}}),
(S("sectorSize"),D((c.int(D((c.int({let left=c.get(v_reply_191.get(),D(10.0))?;if left.nil(){D(0.0)}else{left}})<<(c.int(D(8.0))&31))as f64))|c.int({let left=c.get(v_reply_191.get(),D(11.0))?;if left.nil(){D(0.0)}else{left}}))as f64))]));
}
Ok(U)
}
// parseDirectory @ 674
fn v_parseDirectory_192(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_bytes_193=Cell::new(U);
store(&v_bytes_193,arg(args,0));
{
let v_entries_194=Cell::new(U);
store(&v_entries_194,c.list(&[]));
{let v_offset_196=Cell::new(U);store(&v_offset_196,D(0.0));'v_loop_195: while c.truth(B(c.cmp(c.add(v_offset_196.get(),D(4.0)),c.get(v_bytes_193.get(),S("length"))?)<=0.0)){c.step()?;'v_loop_195_next: {{
let v_sector_197=Cell::new(U);
store(&v_sector_197,D((c.int(D((c.int({let left=c.get(v_bytes_193.get(),v_offset_196.get())?;if left.nil(){D(0.0)}else{left}})<<(c.int(D(8.0))&31))as f64))|c.int({let left=c.get(v_bytes_193.get(),c.add(v_offset_196.get(),D(1.0)))?;if left.nil(){D(0.0)}else{left}}))as f64));
if c.truth({let left=B(c.eq(v_sector_197.get(),D(65535.0)));if !c.truth(left){B(c.eq(v_sector_197.get(),D(0.0)))}else{left}}){break 'v_loop_195;}
let _=c.method(v_entries_194.get(),S("push"),&[c.obj(&[(S("sector"),v_sector_197.get()),
(S("enabled"),B(c.eq(c.get(v_bytes_193.get(),c.add(v_offset_196.get(),D(2.0)))?,D(1.0))))])])?;
}}let _={let old=v_offset_196.get();let new=c.add(old,D(4.0));store(&v_offset_196,new);new};}}
return Ok(v_entries_194.get());
}
Ok(U)
}
// profileCrc @ 685
fn v_profileCrc_198(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_bytes_199=Cell::new(U);
store(&v_bytes_199,arg(args,0));
{
let v_crc_200=Cell::new(U);
store(&v_crc_200,D(65535.0));
{let v_index_202=Cell::new(U);store(&v_index_202,D(0.0));'v_loop_201: while c.truth(B(c.cmp(v_index_202.get(),D(c.num(c.get(v_bytes_199.get(),S("length"))?)-c.num(D(2.0))))<0.0)){c.step()?;'v_loop_201_next: {{

let _={let old=v_crc_200.get();let new=D((c.int(old)^c.int(D((c.int({let left=c.get(v_bytes_199.get(),v_index_202.get())?;if left.nil(){D(0.0)}else{left}})<<(c.int(D(8.0))&31))as f64)))as f64);store(&v_crc_200,new);new};
{let v_bit_204=Cell::new(U);store(&v_bit_204,D(0.0));'v_loop_203: while c.truth(B(c.cmp(v_bit_204.get(),D(8.0))<0.0)){c.step()?;'v_loop_203_next: {{

let _={store(&v_crc_200,{if c.truth(D((c.int(v_crc_200.get())&c.int(D(32768.0)))as f64)){D((c.int(D((c.int(D((c.int(v_crc_200.get())<<(c.int(D(1.0))&31))as f64))^c.int(D(4129.0)))as f64))&c.int(D(65535.0)))as f64)}else{D((c.int(D((c.int(v_crc_200.get())<<(c.int(D(1.0))&31))as f64))&c.int(D(65535.0)))as f64)}})};
}}let _={let old=v_bit_204.get();let new=c.add(old,D(1.0));store(&v_bit_204,new);new};}}
}}let _={let old=v_index_202.get();let new=c.add(old,D(1.0));store(&v_index_202,new);new};}}
return Ok(v_crc_200.get());
}
Ok(U)
}
// storedCrc @ 695
fn v_storedCrc_205(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_bytes_206=Cell::new(U);
store(&v_bytes_206,arg(args,0));
{

return Ok(D((c.int(D((c.int({let left=c.get(v_bytes_206.get(),D(c.num(c.get(v_bytes_206.get(),S("length"))?)-c.num(D(2.0))))?;if left.nil(){D(0.0)}else{left}})<<(c.int(D(8.0))&31))as f64))|c.int({let left=c.get(v_bytes_206.get(),D(c.num(c.get(v_bytes_206.get(),S("length"))?)-c.num(D(1.0))))?;if left.nil(){D(0.0)}else{left}}))as f64));
}
Ok(U)
}
// applyCrc @ 699
fn v_applyCrc_207(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_bytes_208=Cell::new(U);
store(&v_bytes_208,arg(args,0));
{
let v_crc_209=Cell::new(U);
store(&v_crc_209,c.call(c.load("m_drivers_logitech_onboard_profiles",super::m_drivers_logitech_onboard_profiles::init,"profileCrc")?,U,&[v_bytes_208.get()])?);
let _={let obj=v_bytes_208.get();let key=D(c.num(c.get(v_bytes_208.get(),S("length"))?)-c.num(D(2.0)));c.set(obj,key,D((c.int(D((c.int(v_crc_209.get())>>(c.int(D(8.0))&31))as f64))&c.int(D(255.0)))as f64))?};
let _={let obj=v_bytes_208.get();let key=D(c.num(c.get(v_bytes_208.get(),S("length"))?)-c.num(D(1.0)));c.set(obj,key,D((c.int(v_crc_209.get())&c.int(D(255.0)))as f64))?};
return Ok(v_bytes_208.get());
}
Ok(U)
}
// callback @ 762
fn v_callback_213(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_byte_214=Cell::new(U);
store(&v_byte_214,arg(args,0));
Ok(c.method(c.global("Number"),S("parseInt"),&[v_byte_214.get(),D(16.0)])?)
}
// factoryProfileForFormat @ 759
fn v_factoryProfileForFormat_210(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_profileFormatId_211=Cell::new(U);
let v_sectorSize_212=Cell::new(U);
store(&v_profileFormatId_211,arg(args,0));
store(&v_sectorSize_212,arg(args,1));
{

if c.truth({let left=B(!c.truth(c.call(c.load("m_drivers_logitech_onboard_profiles",super::m_drivers_logitech_onboard_profiles::init,"supportsFactoryReset")?,U,&[v_profileFormatId_211.get()])?));if !c.truth(left){B(!c.eq(v_sectorSize_212.get(),D(255.0)))}else{left}}){return Ok(Null);}
return Ok(c.method(c.global("Uint8Array"),S("from"),&[c.method(c.method(c.get(c.load("m_drivers_logitech_onboard_profiles",super::m_drivers_logitech_onboard_profiles::init,"FACTORY_PROFILES")?,v_profileFormatId_211.get())?,S("trim"),&[])?,S("split"),&[c.pattern("\\s+","")])?,c.func(v_callback_213,false,Some(this),&[])])?);
}
Ok(U)
}
// callback @ 775
fn v_callback_219(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_directory_218=caps[0];
let v_sector_220=Cell::new(U);
let v_index_221=Cell::new(U);
store(&v_sector_220,arg(args,0));
store(&v_index_221,arg(args,1));
{

let _=c.method(c.val(v_directory_218),S("set"),&[c.list(&[D((c.int(v_sector_220.get())>>(c.int(D(8.0))&31))as f64),D((c.int(v_sector_220.get())&c.int(D(255.0)))as f64),{if c.truth(B(c.eq(v_index_221.get(),D(0.0)))){D(1.0)}else{D(0.0)}},D(255.0)]),D(c.num(v_index_221.get())*c.num(D(4.0)))])?;
}
Ok(U)
}
// factoryDirectoryForFormat @ 771
fn v_factoryDirectoryForFormat_215(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_profileFormatId_216=Cell::new(U);
let v_sectorSize_217=Cell::new(U);
store(&v_profileFormatId_216,arg(args,0));
store(&v_sectorSize_217,arg(args,1));
{
let v_directory_218=c.slot(U);
if c.truth({let left=B(!c.eq(v_profileFormatId_216.get(),D(8.0)));if !c.truth(left){B(!c.eq(v_sectorSize_217.get(),D(255.0)))}else{left}}){return Ok(Null);}
c.assign(v_directory_218,c.method(c.new_(c.global("Uint8Array"),&[v_sectorSize_217.get()])?,S("fill"),&[D(255.0)])?);
let _=c.method(c.load("m_drivers_logitech_onboard_profiles",super::m_drivers_logitech_onboard_profiles::init,"FACTORY_DIRECTORY_SECTORS_FORMAT_8")?,S("forEach"),&[c.func(v_callback_219,false,Some(this),&[v_directory_218])])?;
return Ok(c.call(c.load("m_drivers_logitech_onboard_profiles",super::m_drivers_logitech_onboard_profiles::init,"applyCrc")?,U,&[c.val(v_directory_218)])?);
}
Ok(U)
}
// isBlankDirectory @ 785
fn v_isBlankDirectory_222(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_sector_223=Cell::new(U);
store(&v_sector_223,arg(args,0));
{

return Ok({let left=B(c.cmp(c.get(v_sector_223.get(),S("length"))?,D(4.0))>=0.0);if c.truth(left){B(c.eq(c.get(c.call(c.load("m_drivers_logitech_onboard_profiles",super::m_drivers_logitech_onboard_profiles::init,"parseDirectory")?,U,&[v_sector_223.get()])?,S("length"))?,D(0.0)))}else{left}});
}
Ok(U)
}
// setDirectoryEnabled @ 793
fn v_setDirectoryEnabled_224(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_sector_225=Cell::new(U);
let v_profileSector_226=Cell::new(U);
let v_enabled_227=Cell::new(U);
store(&v_sector_225,arg(args,0));
store(&v_profileSector_226,arg(args,1));
store(&v_enabled_227,arg(args,2));
{
let v_updated_228=Cell::new(U);
store(&v_updated_228,c.method(v_sector_225.get(),S("slice"),&[])?);
{let v_offset_230=Cell::new(U);store(&v_offset_230,D(0.0));'v_loop_229: while c.truth(B(c.cmp(c.add(v_offset_230.get(),D(4.0)),c.get(v_updated_228.get(),S("length"))?)<=0.0)){c.step()?;'v_loop_229_next: {{
let v_entry_231=Cell::new(U);
store(&v_entry_231,D((c.int(D((c.int({let left=c.get(v_updated_228.get(),v_offset_230.get())?;if left.nil(){D(0.0)}else{left}})<<(c.int(D(8.0))&31))as f64))|c.int({let left=c.get(v_updated_228.get(),c.add(v_offset_230.get(),D(1.0)))?;if left.nil(){D(0.0)}else{left}}))as f64));
if c.truth({let left=B(c.eq(v_entry_231.get(),D(65535.0)));if !c.truth(left){B(c.eq(v_entry_231.get(),D(0.0)))}else{left}}){break 'v_loop_229;}
if c.truth(B(c.eq(v_entry_231.get(),v_profileSector_226.get()))){{

let _={let obj=v_updated_228.get();let key=c.add(v_offset_230.get(),D(2.0));c.set(obj,key,{if c.truth(v_enabled_227.get()){D(1.0)}else{D(0.0)}})?};
return Ok(c.call(c.load("m_drivers_logitech_onboard_profiles",super::m_drivers_logitech_onboard_profiles::init,"applyCrc")?,U,&[v_updated_228.get()])?);
}}
}}let _={let old=v_offset_230.get();let new=c.add(old,D(4.0));store(&v_offset_230,new);new};}}
return Err(c.new_(c.global("Error"),&[c.concat(&[S("Profile sector "),v_profileSector_226.get(),S(" is not listed in the directory.")])])?);
}
Ok(U)
}
// readUint16LE @ 806
fn v_readUint16LE_232(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_bytes_233=Cell::new(U);
let v_offset_234=Cell::new(U);
store(&v_bytes_233,arg(args,0));
store(&v_offset_234,arg(args,1));
{
let v_low_235=Cell::new(U);
let v_high_236=Cell::new(U);
let v_value_237=Cell::new(U);
store(&v_low_235,c.get(v_bytes_233.get(),v_offset_234.get())?);
store(&v_high_236,c.get(v_bytes_233.get(),c.add(v_offset_234.get(),D(1.0)))?);
if c.truth({let left=B(c.eq(v_low_235.get(),U));if !c.truth(left){B(c.eq(v_high_236.get(),U))}else{left}}){return Ok(Null);}
store(&v_value_237,D((c.int(v_low_235.get())|c.int(D((c.int(v_high_236.get())<<(c.int(D(8.0))&31))as f64)))as f64));
return Ok({if c.truth(B(c.eq(v_value_237.get(),D(65535.0)))){Null}else{v_value_237.get()}});
}
Ok(U)
}
// callback @ 818
fn v_callback_243(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_byte_244=Cell::new(U);
store(&v_byte_244,arg(args,0));
Ok(B(c.eq(v_byte_244.get(),D(255.0))))
}
// decodeName @ 816
fn v_decodeName_238(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_bytes_239=Cell::new(U);
let v_offset_240=Cell::new(U);
store(&v_bytes_239,arg(args,0));
store(&v_offset_240,arg(args,1));
{
let v_slice_241=Cell::new(U);
let v_text_242=Cell::new(U);
store(&v_slice_241,c.method(v_bytes_239.get(),S("slice"),&[v_offset_240.get(),c.add(v_offset_240.get(),D(48.0))])?);
if c.truth({let left=B(c.eq(c.get(v_slice_241.get(),S("length"))?,D(0.0)));if !c.truth(left){c.method(v_slice_241.get(),S("every"),&[c.func(v_callback_243,false,Some(this),&[])])?}else{left}}){return Ok(Null);}
store(&v_text_242,c.method(c.get(c.method(c.method(c.new_(c.global("TextDecoder"),&[S("utf-16le")])?,S("decode"),&[v_slice_241.get()])?,S("split"),&[S("\u{0000}")])?,D(0.0))?,S("trim"),&[])?);
return Ok({if c.truth(B(c.cmp(c.get(v_text_242.get(),S("length"))?,D(0.0))>0.0)){v_text_242.get()}else{Null}});
}
Ok(U)
}
// decodeDpi @ 823
fn v_decodeDpi_245(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_bytes_246=Cell::new(U);
let v_offset_247=Cell::new(U);
store(&v_bytes_246,arg(args,0));
store(&v_offset_247,arg(args,1));
{
let v_defaultIndex_248=Cell::new(U);
let v_stages_249=Cell::new(U);
store(&v_defaultIndex_248,{let left=c.get(v_bytes_246.get(),v_offset_247.get())?;if left.nil(){Null}else{left}});
store(&v_stages_249,c.list(&[]));
{let v_stage_251=Cell::new(U);store(&v_stage_251,D(0.0));'v_loop_250: while c.truth(B(c.cmp(v_stage_251.get(),D(5.0))<0.0)){c.step()?;'v_loop_250_next: {{
let v_base_252=Cell::new(U);
let v_x_253=Cell::new(U);
let v_y_254=Cell::new(U);
let v_lod_255=Cell::new(U);
store(&v_base_252,c.add(c.add(v_offset_247.get(),D(2.0)),D(c.num(v_stage_251.get())*c.num(D(5.0)))));
store(&v_x_253,c.call(c.load("m_drivers_logitech_onboard_profiles",super::m_drivers_logitech_onboard_profiles::init,"readUint16LE")?,U,&[v_bytes_246.get(),v_base_252.get()])?);
store(&v_y_254,c.call(c.load("m_drivers_logitech_onboard_profiles",super::m_drivers_logitech_onboard_profiles::init,"readUint16LE")?,U,&[v_bytes_246.get(),c.add(v_base_252.get(),D(2.0))])?);
store(&v_lod_255,c.get(v_bytes_246.get(),c.add(v_base_252.get(),D(4.0)))?);
if c.truth({let left={let left={let left=B(c.eq(v_x_253.get(),Null));if !c.truth(left){B(c.eq(v_y_254.get(),Null))}else{left}};if !c.truth(left){B(c.eq(v_lod_255.get(),U))}else{left}};if !c.truth(left){B(c.eq(v_x_253.get(),D(0.0)))}else{left}}){break 'v_loop_250_next;}
let _=c.method(v_stages_249.get(),S("push"),&[c.obj(&[(S("x"),v_x_253.get()),
(S("y"),v_y_254.get()),
(S("lod"),v_lod_255.get())])])?;
}}let _={let old=v_stage_251.get();let new=c.add(old,D(1.0));store(&v_stage_251,new);new};}}
return Ok(c.obj(&[(S("stages"),v_stages_249.get()),
(S("defaultIndex"),{if c.truth(B(c.eq(v_defaultIndex_248.get(),D(255.0)))){Null}else{v_defaultIndex_248.get()}})]));
}
Ok(U)
}
// decodeLegacyDpi @ 838
fn v_decodeLegacyDpi_256(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_bytes_257=Cell::new(U);
let v_offset_258=Cell::new(U);
let v_yOffset_259=Cell::new(U);
store(&v_bytes_257,arg(args,0));
store(&v_offset_258,arg(args,1));
let v_v_260=arg(args,2);store(&v_yOffset_259,if v_v_260.undef(){Null}else{v_v_260});
{
let v_rawDefaultIndex_261=Cell::new(U);
let v_stages_262=Cell::new(U);
let v_defaultIndex_263=Cell::new(U);
store(&v_rawDefaultIndex_261,c.get(v_bytes_257.get(),v_offset_258.get())?);
store(&v_stages_262,c.list(&[]));
store(&v_defaultIndex_263,Null);
{let v_stage_265=Cell::new(U);store(&v_stage_265,D(0.0));'v_loop_264: while c.truth(B(c.cmp(v_stage_265.get(),c.load("m_drivers_logitech_onboard_profiles",super::m_drivers_logitech_onboard_profiles::init,"DPI_STAGE_SLOTS")?)<0.0)){c.step()?;'v_loop_264_next: {{
let v_dpi_266=Cell::new(U);
let v_y_267=Cell::new(U);
store(&v_dpi_266,c.call(c.load("m_drivers_logitech_onboard_profiles",super::m_drivers_logitech_onboard_profiles::init,"readUint16LE")?,U,&[v_bytes_257.get(),c.add(c.add(v_offset_258.get(),D(2.0)),D(c.num(v_stage_265.get())*c.num(D(2.0))))])?);
if c.truth({let left=B(c.eq(v_dpi_266.get(),Null));if !c.truth(left){B(c.eq(v_dpi_266.get(),D(0.0)))}else{left}}){break 'v_loop_264_next;}
store(&v_y_267,{if c.truth(B(c.eq(v_yOffset_259.get(),Null))){Null}else{c.call(c.load("m_drivers_logitech_onboard_profiles",super::m_drivers_logitech_onboard_profiles::init,"readUint16LE")?,U,&[v_bytes_257.get(),c.add(v_yOffset_259.get(),D(c.num(v_stage_265.get())*c.num(D(2.0))))])?}});
if c.truth(B(c.eq(v_stage_265.get(),v_rawDefaultIndex_261.get()))){let _={store(&v_defaultIndex_263,c.get(v_stages_262.get(),S("length"))?)};}
let _=c.method(v_stages_262.get(),S("push"),&[c.obj(&[(S("x"),v_dpi_266.get()),
(S("y"),{let left=v_y_267.get();if !c.truth(left){v_dpi_266.get()}else{left}}),
(S("lod"),D(0.0))])])?;
}}let _={let old=v_stage_265.get();let new=c.add(old,D(1.0));store(&v_stage_265,new);new};}}
return Ok(c.obj(&[(S("stages"),v_stages_262.get()),
(S("defaultIndex"),v_defaultIndex_263.get())]));
}
Ok(U)
}
// decodeReportRate @ 854
fn v_decodeReportRate_268(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_bytes_269=Cell::new(U);
let v_offset_270=Cell::new(U);
store(&v_bytes_269,arg(args,0));
store(&v_offset_270,arg(args,1));
{
let v_raw_271=Cell::new(U);
if c.truth(B(c.eq(v_offset_270.get(),Null))){return Ok(Null);}
store(&v_raw_271,c.get(v_bytes_269.get(),v_offset_270.get())?);
return Ok({if c.truth({let left=B(c.eq(v_raw_271.get(),U));if !c.truth(left){B(c.eq(v_raw_271.get(),D(255.0)))}else{left}}){Null}else{{let left=c.get(c.load("m_drivers_logitech_onboard_profiles",super::m_drivers_logitech_onboard_profiles::init,"REPORT_RATE_HZ")?,v_raw_271.get())?;if left.nil(){Null}else{left}}}});
}
Ok(U)
}
// decodeLegacyReportRate @ 861
fn v_decodeLegacyReportRate_272(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_bytes_273=Cell::new(U);
let v_offset_274=Cell::new(U);
store(&v_bytes_273,arg(args,0));
store(&v_offset_274,arg(args,1));
{
let v_intervalMs_275=Cell::new(U);
let v_hz_276=Cell::new(U);
if c.truth(B(c.eq(v_offset_274.get(),Null))){return Ok(Null);}
store(&v_intervalMs_275,c.get(v_bytes_273.get(),v_offset_274.get())?);
if c.truth({let left={let left=B(c.eq(v_intervalMs_275.get(),U));if !c.truth(left){B(c.eq(v_intervalMs_275.get(),D(255.0)))}else{left}};if !c.truth(left){B(c.eq(v_intervalMs_275.get(),D(0.0)))}else{left}}){return Ok(Null);}
store(&v_hz_276,D(c.num(D(1000.0))/c.num(v_intervalMs_275.get())));
return Ok({if c.truth(c.method(c.global("Number"),S("isInteger"),&[v_hz_276.get()])?){v_hz_276.get()}else{Null}});
}
Ok(U)
}
// reportRateCapabilitiesFor @ 886
fn v_reportRateCapabilitiesFor_277(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_profileFormatId_278=Cell::new(U);
let v_usbTransportId_279=Cell::new(U);
store(&v_profileFormatId_278,arg(args,0));
store(&v_usbTransportId_279,arg(args,1));
{
let v_capabilities_280=Cell::new(U);
store(&v_capabilities_280,c.get(c.call(c.load("m_drivers_logitech_onboard_profiles",super::m_drivers_logitech_onboard_profiles::init,"capabilitiesForFormat")?,U,&[v_profileFormatId_278.get()])?,S("reportRates"))?);
if c.truth({let left={let left=B(!c.truth(v_capabilities_280.get()));if !c.truth(left){B(!c.truth(v_usbTransportId_279.get()))}else{left}};if !c.truth(left){B(!c.truth(c.method(c.load("m_drivers_logitech_onboard_profiles",super::m_drivers_logitech_onboard_profiles::init,"FULL_RATE_USB_TRANSPORT_IDS")?,S("has"),&[c.method(v_usbTransportId_279.get(),S("toUpperCase"),&[])?])?))}else{left}}){{

return Ok(v_capabilities_280.get());
}}
return Ok({let v_obj_281=c.obj(&[]);c.copy(v_obj_281,v_capabilities_280.get())?;
c.set(v_obj_281,S("wiredMaxHz"),c.get(v_capabilities_280.get(),S("wirelessMaxHz"))?)?;v_obj_281});
}
Ok(U)
}
// callback @ 898
fn v_callback_286(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_ceiling_285=caps[0];
let v_rate_287=Cell::new(U);
store(&v_rate_287,arg(args,0));
Ok(B(c.cmp(v_rate_287.get(),c.val(v_ceiling_285))<=0.0))
}
// reportRatesFor @ 894
fn v_reportRatesFor_282(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_capabilities_283=Cell::new(U);
let v_link_284=Cell::new(U);
store(&v_capabilities_283,arg(args,0));
store(&v_link_284,arg(args,1));
{
let v_ceiling_285=c.slot(U);
if c.truth(B(!c.truth(v_capabilities_283.get()))){return Ok(c.list(&[]));}
c.assign(v_ceiling_285,{if c.truth(B(c.eq(v_link_284.get(),S("wired")))){c.get(v_capabilities_283.get(),S("wiredMaxHz"))?}else{c.get(v_capabilities_283.get(),S("wirelessMaxHz"))?}});
return Ok(c.method(c.load("m_drivers_logitech_onboard_profiles",super::m_drivers_logitech_onboard_profiles::init,"REPORT_RATE_HZ")?,S("filter"),&[c.func(v_callback_286,false,Some(this),&[v_ceiling_285])])?);
}
Ok(U)
}
// callback @ 910
fn v_callback_295(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_liveRates_291=caps[0];
let v_rate_296=Cell::new(U);
store(&v_rate_296,arg(args,0));
Ok(c.method(c.val(v_liveRates_291),S("includes"),&[v_rate_296.get()])?)
}
// reportRatesForDevice @ 906
fn v_reportRatesForDevice_288(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_capabilities_289=Cell::new(U);
let v_link_290=Cell::new(U);
let v_liveRates_291=c.slot(U);
let v_activeLink_292=Cell::new(U);
let v_sharedInterval_293=Cell::new(U);
store(&v_capabilities_289,arg(args,0));
store(&v_link_290,arg(args,1));
c.assign(v_liveRates_291,arg(args,2));
store(&v_activeLink_292,arg(args,3));
store(&v_sharedInterval_293,arg(args,4));
{
let v_storedRates_294=Cell::new(U);
store(&v_storedRates_294,c.call(c.load("m_drivers_logitech_onboard_profiles",super::m_drivers_logitech_onboard_profiles::init,"reportRatesFor")?,U,&[v_capabilities_289.get(),v_link_290.get()])?);
if c.truth({let left=B(!c.truth(v_sharedInterval_293.get()));if c.truth(left){B(!c.eq(v_link_290.get(),v_activeLink_292.get()))}else{left}}){return Ok(v_storedRates_294.get());}
return Ok(c.method(v_storedRates_294.get(),S("filter"),&[c.func(v_callback_295,false,Some(this),&[v_liveRates_291])])?);
}
Ok(U)
}
// validateReportRate @ 912
fn v_validateReportRate_297(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_hz_298=Cell::new(U);
let v_capabilities_299=Cell::new(U);
let v_link_300=Cell::new(U);
store(&v_hz_298,arg(args,0));
store(&v_capabilities_299,arg(args,1));
store(&v_link_300,arg(args,2));
{
let v_allowed_301=Cell::new(U);
store(&v_allowed_301,c.call(c.load("m_drivers_logitech_onboard_profiles",super::m_drivers_logitech_onboard_profiles::init,"reportRatesFor")?,U,&[v_capabilities_299.get(),v_link_300.get()])?);
if c.truth(B(c.eq(c.get(v_allowed_301.get(),S("length"))?,D(0.0)))){return Ok(S("Report rates are not known for this profile format."));}
if c.truth(B(!c.truth(c.method(v_allowed_301.get(),S("includes"),&[v_hz_298.get()])?))){{

return Ok(c.concat(&[S(""),{if c.truth(B(c.eq(v_link_300.get(),S("wired")))){S("Wired")}else{S("Wireless")}},S(" report rate must be one of "),c.method(v_allowed_301.get(),S("join"),&[S(", ")])?,S(" Hz.")]));
}}
return Ok(Null);
}
Ok(U)
}
// encodeReportRate @ 926
fn v_encodeReportRate_302(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_sector_303=Cell::new(U);
let v_profileFormatId_304=Cell::new(U);
let v_link_305=Cell::new(U);
let v_hz_306=Cell::new(U);
let v_capabilitiesOverride_307=Cell::new(U);
store(&v_sector_303,arg(args,0));
store(&v_profileFormatId_304,arg(args,1));
store(&v_link_305,arg(args,2));
store(&v_hz_306,arg(args,3));
store(&v_capabilitiesOverride_307,arg(args,4));
{
let v_capabilities_308=Cell::new(U);
let v_invalid_309=Cell::new(U);
let v_layout_310=Cell::new(U);
let v_offset_311=Cell::new(U);
let v_result_312=Cell::new(U);
store(&v_capabilities_308,{if c.truth(B(c.eq(v_capabilitiesOverride_307.get(),U))){c.get(c.call(c.load("m_drivers_logitech_onboard_profiles",super::m_drivers_logitech_onboard_profiles::init,"capabilitiesForFormat")?,U,&[v_profileFormatId_304.get()])?,S("reportRates"))?}else{v_capabilitiesOverride_307.get()}});
store(&v_invalid_309,c.call(c.load("m_drivers_logitech_onboard_profiles",super::m_drivers_logitech_onboard_profiles::init,"validateReportRate")?,U,&[v_hz_306.get(),v_capabilities_308.get(),v_link_305.get()])?);
if c.truth(v_invalid_309.get()){return Err(c.new_(c.global("Error"),&[v_invalid_309.get()])?);}
store(&v_layout_310,c.call(c.load("m_drivers_logitech_onboard_profiles",super::m_drivers_logitech_onboard_profiles::init,"layoutForFormat")?,U,&[v_profileFormatId_304.get()])?);
store(&v_offset_311,{if c.truth(B(c.eq(v_link_305.get(),S("wired")))){c.get(v_layout_310.get(),S("reportRateWired"))?}else{c.get(v_layout_310.get(),S("reportRateWireless"))?}});
if c.truth(B(c.eq(v_offset_311.get(),Null))){return Err(c.new_(c.global("Error"),&[S("This profile format has no report-rate setting.")])?);}
store(&v_result_312,c.method(v_sector_303.get(),S("slice"),&[])?);
let _={let obj=v_result_312.get();let key=v_offset_311.get();c.set(obj,key,{if c.truth(B(!c.truth(c.call(c.load("m_drivers_logitech_onboard_profiles",super::m_drivers_logitech_onboard_profiles::init,"isBaseV6")?,U,&[v_profileFormatId_304.get()])?))){c.method(c.global("Math"),S("round"),&[D(c.num(D(1000.0))/c.num(v_hz_306.get()))])?}else{c.method(c.load("m_drivers_logitech_onboard_profiles",super::m_drivers_logitech_onboard_profiles::init,"REPORT_RATE_HZ")?,S("indexOf"),&[v_hz_306.get()])?}})?};
return Ok(c.call(c.load("m_drivers_logitech_onboard_profiles",super::m_drivers_logitech_onboard_profiles::init,"applyCrc")?,U,&[v_result_312.get()])?);
}
Ok(U)
}
// callback @ 957
fn v_callback_317(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_character_318=Cell::new(U);
store(&v_character_318,arg(args,0));
Ok(B(c.cmp({let left=c.method(v_character_318.get(),S("codePointAt"),&[D(0.0)])?;if left.nil(){D(0.0)}else{left}},D(65535.0))>0.0))
}
// validateProfileName @ 947
fn v_validateProfileName_313(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_name_314=Cell::new(U);
let v_maxLength_315=Cell::new(U);
store(&v_name_314,arg(args,0));
store(&v_maxLength_315,arg(args,1));
{
let v_trimmed_316=Cell::new(U);
if c.truth(B(c.eq(v_maxLength_315.get(),Null))){return Ok(S("This profile format has no name field."));}
store(&v_trimmed_316,c.method(v_name_314.get(),S("trim"),&[])?);
if c.truth(B(c.eq(c.get(v_trimmed_316.get(),S("length"))?,D(0.0)))){return Ok(S("Enter a profile name."));}
if c.truth(B(c.cmp(c.get(v_trimmed_316.get(),S("length"))?,v_maxLength_315.get())>0.0)){return Ok(c.concat(&[S("Profile names are at most "),v_maxLength_315.get(),S(" characters.")]));}
if c.truth(c.method(c.list(&{let mut v_v_319=Vec::new();v_v_319.extend(c.items(v_trimmed_316.get())?);v_v_319}),S("some"),&[c.func(v_callback_317,false,Some(this),&[])])?){{

return Ok(S("Profile names cannot contain emoji or other characters outside the basic range."));
}}
return Ok(Null);
}
Ok(U)
}
// encodeProfileName @ 967
fn v_encodeProfileName_320(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_sector_321=Cell::new(U);
let v_profileFormatId_322=Cell::new(U);
let v_name_323=Cell::new(U);
let v_maxLengthOverride_324=Cell::new(U);
store(&v_sector_321,arg(args,0));
store(&v_profileFormatId_322,arg(args,1));
store(&v_name_323,arg(args,2));
store(&v_maxLengthOverride_324,arg(args,3));
{
let v_maxLength_325=Cell::new(U);
let v_invalid_326=Cell::new(U);
let v_offset_327=Cell::new(U);
let v_result_328=Cell::new(U);
let v_trimmed_329=Cell::new(U);
store(&v_maxLength_325,{if c.truth(B(c.eq(v_maxLengthOverride_324.get(),U))){c.get(c.call(c.load("m_drivers_logitech_onboard_profiles",super::m_drivers_logitech_onboard_profiles::init,"capabilitiesForFormat")?,U,&[v_profileFormatId_322.get()])?,S("maxNameLength"))?}else{v_maxLengthOverride_324.get()}});
store(&v_invalid_326,c.call(c.load("m_drivers_logitech_onboard_profiles",super::m_drivers_logitech_onboard_profiles::init,"validateProfileName")?,U,&[v_name_323.get(),v_maxLength_325.get()])?);
if c.truth(v_invalid_326.get()){return Err(c.new_(c.global("Error"),&[v_invalid_326.get()])?);}
store(&v_offset_327,c.get(c.call(c.load("m_drivers_logitech_onboard_profiles",super::m_drivers_logitech_onboard_profiles::init,"layoutForFormat")?,U,&[v_profileFormatId_322.get()])?,S("profileName"))?);
store(&v_result_328,c.method(v_sector_321.get(),S("slice"),&[])?);
let _=c.method(v_result_328.get(),S("fill"),&[D(0.0),v_offset_327.get(),c.add(v_offset_327.get(),c.load("m_drivers_logitech_onboard_profiles",super::m_drivers_logitech_onboard_profiles::init,"PROFILE_NAME_BYTES")?)])?;
store(&v_trimmed_329,c.method(v_name_323.get(),S("trim"),&[])?);
{let v_index_331=Cell::new(U);store(&v_index_331,D(0.0));'v_loop_330: while c.truth(B(c.cmp(v_index_331.get(),c.get(v_trimmed_329.get(),S("length"))?)<0.0)){c.step()?;'v_loop_330_next: {{
let v_code_332=Cell::new(U);
store(&v_code_332,c.method(v_trimmed_329.get(),S("charCodeAt"),&[v_index_331.get()])?);
let _={let obj=v_result_328.get();let key=c.add(v_offset_327.get(),D(c.num(v_index_331.get())*c.num(D(2.0))));c.set(obj,key,D((c.int(v_code_332.get())&c.int(D(255.0)))as f64))?};
let _={let obj=v_result_328.get();let key=c.add(c.add(v_offset_327.get(),D(c.num(v_index_331.get())*c.num(D(2.0)))),D(1.0));c.set(obj,key,D((c.int(D((c.int(v_code_332.get())>>(c.int(D(8.0))&31))as f64))&c.int(D(255.0)))as f64))?};
}}let _={let old=v_index_331.get();let new=c.add(old,D(1.0));store(&v_index_331,new);new};}}
return Ok(c.call(c.load("m_drivers_logitech_onboard_profiles",super::m_drivers_logitech_onboard_profiles::init,"applyCrc")?,U,&[v_result_328.get()])?);
}
Ok(U)
}
// validateBunnyHoppingMs @ 990
fn v_validateBunnyHoppingMs_333(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_milliseconds_334=Cell::new(U);
store(&v_milliseconds_334,arg(args,0));
{

if c.truth({let left=B(!c.truth(c.method(c.global("Number"),S("isFinite"),&[v_milliseconds_334.get()])?));if !c.truth(left){B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_milliseconds_334.get()])?))}else{left}}){{

return Ok(S("Enter a whole number of milliseconds."));
}}
if c.truth(B(!c.eq(D(c.num(v_milliseconds_334.get())%c.num(c.get(c.load("m_drivers_logitech_onboard_profiles",super::m_drivers_logitech_onboard_profiles::init,"BUNNY_HOP_LIMITS")?,S("stepMs"))?)),D(0.0)))){{

return Ok(c.concat(&[S("Bunny hop time must be a multiple of "),c.get(c.load("m_drivers_logitech_onboard_profiles",super::m_drivers_logitech_onboard_profiles::init,"BUNNY_HOP_LIMITS")?,S("stepMs"))?,S(" ms.")]));
}}
if c.truth(B(c.eq(v_milliseconds_334.get(),D(0.0)))){return Ok(Null);}
if c.truth({let left=B(c.cmp(v_milliseconds_334.get(),c.get(c.load("m_drivers_logitech_onboard_profiles",super::m_drivers_logitech_onboard_profiles::init,"BUNNY_HOP_LIMITS")?,S("minMs"))?)<0.0);if !c.truth(left){B(c.cmp(v_milliseconds_334.get(),c.get(c.load("m_drivers_logitech_onboard_profiles",super::m_drivers_logitech_onboard_profiles::init,"BUNNY_HOP_LIMITS")?,S("maxMs"))?)>0.0)}else{left}}){{

return Ok(c.concat(&[S("Bunny hop time must be between "),c.get(c.load("m_drivers_logitech_onboard_profiles",super::m_drivers_logitech_onboard_profiles::init,"BUNNY_HOP_LIMITS")?,S("minMs"))?,S(" and "),c.get(c.load("m_drivers_logitech_onboard_profiles",super::m_drivers_logitech_onboard_profiles::init,"BUNNY_HOP_LIMITS")?,S("maxMs"))?,S(" ms, or off.")]));
}}
return Ok(Null);
}
Ok(U)
}
// validateDpiStagePlan @ 1012
fn v_validateDpiStagePlan_335(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_plan_336=Cell::new(U);
let v_capabilities_337=Cell::new(U);
let v_legacyScalar_338=Cell::new(U);
let v_separateY_339=Cell::new(U);
store(&v_plan_336,arg(args,0));
store(&v_capabilities_337,arg(args,1));
let v_v_340=arg(args,2);store(&v_legacyScalar_338,if v_v_340.undef(){B(false)}else{v_v_340});
let v_v_341=arg(args,3);store(&v_separateY_339,if v_v_341.undef(){B(false)}else{v_v_341});
{
let v_maxStages_342=Cell::new(U);
let v_minDpi_343=Cell::new(U);
let v_maxDpi_344=Cell::new(U);
let v_stepDpi_345=Cell::new(U);
if c.truth(B(c.eq(v_capabilities_337.get(),Null))){{

return Ok(S("DPI slots are not known for this profile format."));
}}
let v_v_346=v_capabilities_337.get();store(&v_maxStages_342,c.get(v_v_346,S("maxStages"))?);store(&v_minDpi_343,c.get(v_v_346,S("minDpi"))?);store(&v_maxDpi_344,c.get(v_v_346,S("maxDpi"))?);store(&v_stepDpi_345,c.get(v_v_346,S("stepDpi"))?);
if c.truth({let left=B(c.cmp(c.get(c.get(v_plan_336.get(),S("stages"))?,S("length"))?,D(1.0))<0.0);if !c.truth(left){B(c.cmp(c.get(c.get(v_plan_336.get(),S("stages"))?,S("length"))?,v_maxStages_342.get())>0.0)}else{left}}){{

return Ok(c.concat(&[S("This profile holds 1 to "),v_maxStages_342.get(),S(" DPI slots.")]));
}}
if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[c.get(v_plan_336.get(),S("defaultIndex"))?])?));if !c.truth(left){B(c.cmp(c.get(v_plan_336.get(),S("defaultIndex"))?,D(0.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(c.get(v_plan_336.get(),S("defaultIndex"))?,c.get(c.get(v_plan_336.get(),S("stages"))?,S("length"))?)>=0.0)}else{left}}){{

return Ok(S("The default slot must be one of the slots in use."));
}}
{'v_loop_347: for elem in c.items(c.method(c.get(v_plan_336.get(),S("stages"))?,S("entries"),&[])?)?{c.step()?;let v_index_348=Cell::new(U);
let v_stage_349=Cell::new(U);let v_v_350=elem;store(&v_index_348,c.get(v_v_350,D(0.0))?);store(&v_stage_349,c.get(v_v_350,D(1.0))?);'v_loop_347_next: {{

{'v_loop_351: for elem in c.items(c.list(&[c.list(&[S("X"),c.get(v_stage_349.get(),S("x"))?]),c.list(&[S("Y"),c.get(v_stage_349.get(),S("y"))?])]))?{c.step()?;let v_axis_352=Cell::new(U);
let v_value_353=Cell::new(U);let v_v_354=elem;store(&v_axis_352,c.get(v_v_354,D(0.0))?);store(&v_value_353,c.get(v_v_354,D(1.0))?);'v_loop_351_next: {{

if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_value_353.get()])?));if !c.truth(left){B(c.cmp(v_value_353.get(),v_minDpi_343.get())<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_value_353.get(),v_maxDpi_344.get())>0.0)}else{left}}){{

return Ok(c.concat(&[S("Slot "),c.add(v_index_348.get(),D(1.0)),S(" "),v_axis_352.get(),S(" DPI must be between "),v_minDpi_343.get(),S(" and "),v_maxDpi_344.get(),S(".")]));
}}
if c.truth(B(!c.eq(D(c.num(v_value_353.get())%c.num(v_stepDpi_345.get())),D(0.0)))){{

return Ok(c.concat(&[S("Slot "),c.add(v_index_348.get(),D(1.0)),S(" "),v_axis_352.get(),S(" DPI must be a multiple of "),v_stepDpi_345.get(),S(".")]));
}}
}}}}
if c.truth(v_legacyScalar_338.get()){{

if c.truth({let left=B(!c.truth(v_separateY_339.get()));if c.truth(left){B(!c.eq(c.get(v_stage_349.get(),S("x"))?,c.get(v_stage_349.get(),S("y"))?))}else{left}}){return Ok(c.concat(&[S("Slot "),c.add(v_index_348.get(),D(1.0)),S(" must use the same X and Y DPI.")]));}
}}else{if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[c.get(v_stage_349.get(),S("lod"))?])?));if !c.truth(left){B(c.cmp(c.get(v_stage_349.get(),S("lod"))?,D(1.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(c.get(v_stage_349.get(),S("lod"))?,D(3.0))>0.0)}else{left}}){{

return Ok(c.concat(&[S("Slot "),c.add(v_index_348.get(),D(1.0)),S(" has an invalid lift-off level.")]));
}}}
}}}}
return Ok(Null);
}
Ok(U)
}
// callback @ 1052
fn v_callback_357(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_lod_356=caps[0];
let v_level_358=Cell::new(U);
store(&v_level_358,arg(args,0));
Ok(B(c.eq(c.get(c.load("m_drivers_logitech_onboard_profiles",super::m_drivers_logitech_onboard_profiles::init,"PROFILE_STAGE_LOD")?,v_level_358.get())?,c.val(v_lod_356))))
}
// stageLodLevel @ 1050
fn v_stageLodLevel_355(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_lod_356=c.slot(U);
c.assign(v_lod_356,arg(args,0));
{

return Ok({let left=c.method(c.method(c.global("Object"),S("keys"),&[c.load("m_drivers_logitech_onboard_profiles",super::m_drivers_logitech_onboard_profiles::init,"PROFILE_STAGE_LOD")?])?,S("find"),&[c.func(v_callback_357,false,Some(this),&[v_lod_356])])?;if left.nil(){Null}else{left}});
}
Ok(U)
}
// clampDpi @ 1055
fn v_clampDpi_359(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_value_360=Cell::new(U);
let v_capabilities_361=Cell::new(U);
store(&v_value_360,arg(args,0));
store(&v_capabilities_361,arg(args,1));
{
let v_minDpi_362=Cell::new(U);
let v_maxDpi_363=Cell::new(U);
let v_stepDpi_364=Cell::new(U);
let v_stepped_365=Cell::new(U);
let v_v_366=v_capabilities_361.get();store(&v_minDpi_362,c.get(v_v_366,S("minDpi"))?);store(&v_maxDpi_363,c.get(v_v_366,S("maxDpi"))?);store(&v_stepDpi_364,c.get(v_v_366,S("stepDpi"))?);
if c.truth(B(!c.truth(c.method(c.global("Number"),S("isFinite"),&[v_value_360.get()])?))){return Ok(v_minDpi_362.get());}
store(&v_stepped_365,D(c.num(c.method(c.global("Math"),S("round"),&[D(c.num(v_value_360.get())/c.num(v_stepDpi_364.get()))])?)*c.num(v_stepDpi_364.get())));
return Ok(c.method(c.global("Math"),S("min"),&[v_maxDpi_363.get(),c.method(c.global("Math"),S("max"),&[v_minDpi_362.get(),v_stepped_365.get()])?])?);
}
Ok(U)
}
// encodeDpiStages @ 1067
fn v_encodeDpiStages_367(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_sector_368=Cell::new(U);
let v_profileFormatId_369=Cell::new(U);
let v_plan_370=Cell::new(U);
let v_capabilitiesOverride_371=Cell::new(U);
let v_writeLod_372=Cell::new(U);
store(&v_sector_368,arg(args,0));
store(&v_profileFormatId_369,arg(args,1));
store(&v_plan_370,arg(args,2));
store(&v_capabilitiesOverride_371,arg(args,3));
let v_v_373=arg(args,4);store(&v_writeLod_372,if v_v_373.undef(){B(true)}else{v_v_373});
{
let v_legacyScalar_374=Cell::new(U);
let v_capabilities_375=Cell::new(U);
let v_layout_376=Cell::new(U);
let v_invalid_377=Cell::new(U);
let v_result_378=Cell::new(U);
let v_gShift_379=Cell::new(U);
store(&v_legacyScalar_374,B(!c.truth(c.call(c.load("m_drivers_logitech_onboard_profiles",super::m_drivers_logitech_onboard_profiles::init,"isBaseV6")?,U,&[v_profileFormatId_369.get()])?)));
store(&v_capabilities_375,{if c.truth(B(c.eq(v_capabilitiesOverride_371.get(),U))){c.get(c.call(c.load("m_drivers_logitech_onboard_profiles",super::m_drivers_logitech_onboard_profiles::init,"capabilitiesForFormat")?,U,&[v_profileFormatId_369.get()])?,S("dpiStages"))?}else{v_capabilitiesOverride_371.get()}});
store(&v_layout_376,c.call(c.load("m_drivers_logitech_onboard_profiles",super::m_drivers_logitech_onboard_profiles::init,"layoutForFormat")?,U,&[v_profileFormatId_369.get()])?);
store(&v_invalid_377,c.call(c.load("m_drivers_logitech_onboard_profiles",super::m_drivers_logitech_onboard_profiles::init,"validateDpiStagePlan")?,U,&[v_plan_370.get(),v_capabilities_375.get(),v_legacyScalar_374.get(),B(!c.eq(c.get(v_layout_376.get(),S("dpiY"))?,Null))])?);
if c.truth(v_invalid_377.get()){return Err(c.new_(c.global("Error"),&[v_invalid_377.get()])?);}
if c.truth(B(c.eq(c.get(v_layout_376.get(),S("dpi"))?,Null))){return Err(c.new_(c.global("Error"),&[S("This profile format has no DPI stages.")])?);}
store(&v_result_378,c.method(v_sector_368.get(),S("slice"),&[])?);
let _={let obj=v_result_378.get();let key=c.get(v_layout_376.get(),S("dpi"))?;c.set(obj,key,c.get(v_plan_370.get(),S("defaultIndex"))?)?};
store(&v_gShift_379,{let left=c.get(v_result_378.get(),c.add(c.get(v_layout_376.get(),S("dpi"))?,D(1.0)))?;if left.nil(){D(0.0)}else{left}});
if c.truth(B(c.cmp(v_gShift_379.get(),c.get(c.get(v_plan_370.get(),S("stages"))?,S("length"))?)>=0.0)){let _={let obj=v_result_378.get();let key=c.add(c.get(v_layout_376.get(),S("dpi"))?,D(1.0));c.set(obj,key,c.get(v_plan_370.get(),S("defaultIndex"))?)?};}
if c.truth(v_legacyScalar_374.get()){{

{let v_stage_381=Cell::new(U);store(&v_stage_381,D(0.0));'v_loop_380: while c.truth(B(c.cmp(v_stage_381.get(),c.load("m_drivers_logitech_onboard_profiles",super::m_drivers_logitech_onboard_profiles::init,"DPI_STAGE_SLOTS")?)<0.0)){c.step()?;'v_loop_380_next: {{
let v_y_382=Cell::new(U);
let _=c.call(c.load("m_drivers_logitech_onboard_profiles",super::m_drivers_logitech_onboard_profiles::init,"writeUint16LE")?,U,&[v_result_378.get(),c.add(c.add(c.get(v_layout_376.get(),S("dpi"))?,D(2.0)),D(c.num(v_stage_381.get())*c.num(D(2.0)))),{let left='v_opt_383: {c.get({let optional=c.get(c.get(v_plan_370.get(),S("stages"))?,v_stage_381.get())?;if optional.nil(){break 'v_opt_383 U;}optional},S("x"))?};if left.nil(){D(0.0)}else{left}}])?;
store(&v_y_382,'v_opt_384: {c.get({let optional=c.get(c.get(v_plan_370.get(),S("stages"))?,v_stage_381.get())?;if optional.nil(){break 'v_opt_384 U;}optional},S("y"))?});
if c.truth({let left=B(!c.eq(c.get(v_layout_376.get(),S("dpiY"))?,Null));if c.truth(left){B(!c.eq(v_y_382.get(),U))}else{left}}){let _=c.call(c.load("m_drivers_logitech_onboard_profiles",super::m_drivers_logitech_onboard_profiles::init,"writeUint16LE")?,U,&[v_result_378.get(),c.add(c.get(v_layout_376.get(),S("dpiY"))?,D(c.num(v_stage_381.get())*c.num(D(2.0)))),v_y_382.get()])?;}
}}let _={let old=v_stage_381.get();let new=c.add(old,D(1.0));store(&v_stage_381,new);new};}}
return Ok(c.call(c.load("m_drivers_logitech_onboard_profiles",super::m_drivers_logitech_onboard_profiles::init,"applyCrc")?,U,&[v_result_378.get()])?);
}}
{let v_stage_386=Cell::new(U);store(&v_stage_386,D(0.0));'v_loop_385: while c.truth(B(c.cmp(v_stage_386.get(),c.load("m_drivers_logitech_onboard_profiles",super::m_drivers_logitech_onboard_profiles::init,"DPI_STAGE_SLOTS")?)<0.0)){c.step()?;'v_loop_385_next: {{
let v_base_387=Cell::new(U);
let v_entry_388=Cell::new(U);
store(&v_base_387,c.add(c.add(c.get(v_layout_376.get(),S("dpi"))?,D(2.0)),D(c.num(v_stage_386.get())*c.num(D(5.0)))));
store(&v_entry_388,c.get(c.get(v_plan_370.get(),S("stages"))?,v_stage_386.get())?);
if c.truth(B(!c.truth(v_entry_388.get()))){{

let _={let obj=v_result_378.get();let key=v_base_387.get();c.set(obj,key,D(0.0))?};
let _={let obj=v_result_378.get();let key=c.add(v_base_387.get(),D(1.0));c.set(obj,key,D(0.0))?};
let _={let obj=v_result_378.get();let key=c.add(v_base_387.get(),D(2.0));c.set(obj,key,D(0.0))?};
let _={let obj=v_result_378.get();let key=c.add(v_base_387.get(),D(3.0));c.set(obj,key,D(0.0))?};
if c.truth(v_writeLod_372.get()){let _={let obj=v_result_378.get();let key=c.add(v_base_387.get(),D(4.0));c.set(obj,key,D(0.0))?};}
break 'v_loop_385_next;
}}
let _=c.call(c.load("m_drivers_logitech_onboard_profiles",super::m_drivers_logitech_onboard_profiles::init,"writeUint16LE")?,U,&[v_result_378.get(),v_base_387.get(),c.get(v_entry_388.get(),S("x"))?])?;
let _=c.call(c.load("m_drivers_logitech_onboard_profiles",super::m_drivers_logitech_onboard_profiles::init,"writeUint16LE")?,U,&[v_result_378.get(),c.add(v_base_387.get(),D(2.0)),c.get(v_entry_388.get(),S("y"))?])?;
if c.truth(v_writeLod_372.get()){let _={let obj=v_result_378.get();let key=c.add(v_base_387.get(),D(4.0));c.set(obj,key,c.get(v_entry_388.get(),S("lod"))?)?};}
}}let _={let old=v_stage_386.get();let new=c.add(old,D(1.0));store(&v_stage_386,new);new};}}
return Ok(c.call(c.load("m_drivers_logitech_onboard_profiles",super::m_drivers_logitech_onboard_profiles::init,"applyCrc")?,U,&[v_result_378.get()])?);
}
Ok(U)
}
// clampBunnyHopMs @ 1126
fn v_clampBunnyHopMs_389(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_milliseconds_390=Cell::new(U);
store(&v_milliseconds_390,arg(args,0));
{
let v_minMs_391=Cell::new(U);
let v_maxMs_392=Cell::new(U);
let v_stepMs_393=Cell::new(U);
let v_stepped_394=Cell::new(U);
let v_v_395=c.load("m_drivers_logitech_onboard_profiles",super::m_drivers_logitech_onboard_profiles::init,"BUNNY_HOP_LIMITS")?;store(&v_minMs_391,c.get(v_v_395,S("minMs"))?);store(&v_maxMs_392,c.get(v_v_395,S("maxMs"))?);store(&v_stepMs_393,c.get(v_v_395,S("stepMs"))?);
if c.truth(B(!c.truth(c.method(c.global("Number"),S("isFinite"),&[v_milliseconds_390.get()])?))){return Ok(v_minMs_391.get());}
store(&v_stepped_394,D(c.num(c.method(c.global("Math"),S("round"),&[D(c.num(v_milliseconds_390.get())/c.num(v_stepMs_393.get()))])?)*c.num(v_stepMs_393.get())));
return Ok(c.method(c.global("Math"),S("min"),&[v_maxMs_392.get(),c.method(c.global("Math"),S("max"),&[v_minMs_391.get(),v_stepped_394.get()])?])?);
}
Ok(U)
}
// decodeBunnyHoppingMs @ 1134
fn v_decodeBunnyHoppingMs_396(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_bytes_397=Cell::new(U);
let v_offset_398=Cell::new(U);
store(&v_bytes_397,arg(args,0));
store(&v_offset_398,arg(args,1));
{
let v_raw_399=Cell::new(U);
if c.truth(B(c.eq(v_offset_398.get(),Null))){return Ok(Null);}
store(&v_raw_399,c.get(v_bytes_397.get(),v_offset_398.get())?);
return Ok({if c.truth({let left=B(c.eq(v_raw_399.get(),U));if !c.truth(left){B(c.eq(v_raw_399.get(),D(255.0)))}else{left}}){Null}else{D(c.num(v_raw_399.get())*c.num(D(10.0)))}});
}
Ok(U)
}
// writeUint16LE @ 1140
fn v_writeUint16LE_400(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_bytes_401=Cell::new(U);
let v_offset_402=Cell::new(U);
let v_value_403=Cell::new(U);
store(&v_bytes_401,arg(args,0));
store(&v_offset_402,arg(args,1));
store(&v_value_403,arg(args,2));
{

let _={let obj=v_bytes_401.get();let key=v_offset_402.get();c.set(obj,key,D((c.int(v_value_403.get())&c.int(D(255.0)))as f64))?};
let _={let obj=v_bytes_401.get();let key=c.add(v_offset_402.get(),D(1.0));c.set(obj,key,D((c.int(D((c.int(v_value_403.get())>>(c.int(D(8.0))&31))as f64))&c.int(D(255.0)))as f64))?};
}
Ok(U)
}
// callback @ 1157
fn v_callback_419(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_byte_420=Cell::new(U);
store(&v_byte_420,arg(args,0));
Ok(B(c.eq(v_byte_420.get(),D(255.0))))
}
// callback @ 1157
fn v_callback_416(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_after_406=caps[0];
let v_offset_417=Cell::new(U);
let v_size_418=Cell::new(U);
store(&v_offset_417,arg(args,0));
store(&v_size_418,arg(args,1));
Ok(c.method(c.method(c.val(v_after_406),S("slice"),&[v_offset_417.get(),c.add(v_offset_417.get(),v_size_418.get())])?,S("every"),&[c.func(v_callback_419,false,Some(this),&[])])?)
}
// callback @ 1158
fn v_callback_421(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_legacyLayout_410=caps[0];
let v_after_406=caps[1];
let v_result_409=caps[2];
let v_offset_422=Cell::new(U);
store(&v_offset_422,arg(args,0));
{
let v_hz_423=Cell::new(U);
if c.truth(B(c.eq(v_offset_422.get(),Null))){return Ok(U);}
store(&v_hz_423,{if c.truth(c.val(v_legacyLayout_410)){c.call(c.load("m_drivers_logitech_onboard_profiles",super::m_drivers_logitech_onboard_profiles::init,"decodeLegacyReportRate")?,U,&[c.val(v_after_406),v_offset_422.get()])?}else{c.call(c.load("m_drivers_logitech_onboard_profiles",super::m_drivers_logitech_onboard_profiles::init,"decodeReportRate")?,U,&[c.val(v_after_406),v_offset_422.get()])?}});
if c.truth(B(c.eq(v_hz_423.get(),Null))){return Ok(U);}
if c.truth(c.val(v_legacyLayout_410)){let _={let obj=c.val(v_result_409);let key=v_offset_422.get();c.set(obj,key,D(c.num(D(1000.0))/c.num(v_hz_423.get())))?};}else{{
let v_index_424=Cell::new(U);
store(&v_index_424,c.method(c.load("m_drivers_logitech_onboard_profiles",super::m_drivers_logitech_onboard_profiles::init,"REPORT_RATE_HZ")?,S("indexOf"),&[v_hz_423.get()])?);
if c.truth(B(c.cmp(v_index_424.get(),D(0.0))>=0.0)){let _={let obj=c.val(v_result_409);let key=v_offset_422.get();c.set(obj,key,v_index_424.get())?};}
}}
}
Ok(U)
}
// callback @ 1216
fn v_callback_438(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(D(0.0))
}
// callback @ 1232
fn v_callback_442(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_component_443=Cell::new(U);
store(&v_component_443,arg(args,0));
Ok(B(c.eq(c.get(v_component_443.get(),S("name"))?,S("g_shift_function"))))
}
// reproduceProfile @ 1153
fn v_reproduceProfile_404(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_before_405=Cell::new(U);
let v_after_406=c.slot(U);
let v_profileFormatId_407=Cell::new(U);
store(&v_before_405,arg(args,0));
c.assign(v_after_406,arg(args,1));
store(&v_profileFormatId_407,arg(args,2));
{
let v_layout_408=Cell::new(U);
let v_result_409=c.slot(U);
let v_legacyLayout_410=c.slot(U);
let v_isErased_411=Cell::new(U);
let v_copyRate_412=Cell::new(U);
let v_angleSnapping_413=Cell::new(U);
let v_name_414=Cell::new(U);
let v_gShift_415=Cell::new(U);
store(&v_layout_408,c.call(c.load("m_drivers_logitech_onboard_profiles",super::m_drivers_logitech_onboard_profiles::init,"layoutForFormat")?,U,&[v_profileFormatId_407.get()])?);
c.assign(v_result_409,c.method(v_before_405.get(),S("slice"),&[])?);
c.assign(v_legacyLayout_410,B(!c.truth(c.call(c.load("m_drivers_logitech_onboard_profiles",super::m_drivers_logitech_onboard_profiles::init,"isBaseV6")?,U,&[v_profileFormatId_407.get()])?)));
store(&v_isErased_411,c.func(v_callback_416,false,Some(this),&[v_after_406]));
store(&v_copyRate_412,c.func(v_callback_421,false,Some(this),&[v_legacyLayout_410,v_after_406,v_result_409]));
let _=c.call(v_copyRate_412.get(),U,&[c.get(v_layout_408.get(),S("reportRateWireless"))?])?;
let _=c.call(v_copyRate_412.get(),U,&[c.get(v_layout_408.get(),S("reportRateWired"))?])?;
if c.truth(B(!c.eq(c.get(v_layout_408.get(),S("dpi"))?,Null))){{
let v_dpi_425=Cell::new(U);
let v_stage_426=Cell::new(U);
store(&v_dpi_425,{if c.truth(c.val(v_legacyLayout_410)){c.call(c.load("m_drivers_logitech_onboard_profiles",super::m_drivers_logitech_onboard_profiles::init,"decodeLegacyDpi")?,U,&[c.val(v_after_406),c.get(v_layout_408.get(),S("dpi"))?,c.get(v_layout_408.get(),S("dpiY"))?])?}else{c.call(c.load("m_drivers_logitech_onboard_profiles",super::m_drivers_logitech_onboard_profiles::init,"decodeDpi")?,U,&[c.val(v_after_406),c.get(v_layout_408.get(),S("dpi"))?])?}});
if c.truth(B(!c.eq(c.get(v_dpi_425.get(),S("defaultIndex"))?,Null))){let _={let obj=c.val(v_result_409);let key=c.get(v_layout_408.get(),S("dpi"))?;c.set(obj,key,c.get(v_dpi_425.get(),S("defaultIndex"))?)?};}
let _={let obj=c.val(v_result_409);let key=c.add(c.get(v_layout_408.get(),S("dpi"))?,D(1.0));c.set(obj,key,c.get(c.val(v_after_406),c.add(c.get(v_layout_408.get(),S("dpi"))?,D(1.0)))?)?};
store(&v_stage_426,D(0.0));
{'v_loop_427: for elem in c.items(c.get(v_dpi_425.get(),S("stages"))?)?{c.step()?;let v_x_428=Cell::new(U);
let v_y_429=Cell::new(U);
let v_lod_430=Cell::new(U);let v_v_431=elem;store(&v_x_428,c.get(v_v_431,S("x"))?);store(&v_y_429,c.get(v_v_431,S("y"))?);store(&v_lod_430,c.get(v_v_431,S("lod"))?);'v_loop_427_next: {{
let v_base_432=Cell::new(U);
store(&v_base_432,c.add(c.add(c.get(v_layout_408.get(),S("dpi"))?,D(2.0)),D(c.num(v_stage_426.get())*c.num({if c.truth(c.val(v_legacyLayout_410)){D(2.0)}else{D(5.0)}}))));
let _=c.call(c.load("m_drivers_logitech_onboard_profiles",super::m_drivers_logitech_onboard_profiles::init,"writeUint16LE")?,U,&[c.val(v_result_409),v_base_432.get(),v_x_428.get()])?;
if c.truth(B(!c.eq(c.get(v_layout_408.get(),S("dpiY"))?,Null))){let _=c.call(c.load("m_drivers_logitech_onboard_profiles",super::m_drivers_logitech_onboard_profiles::init,"writeUint16LE")?,U,&[c.val(v_result_409),c.add(c.get(v_layout_408.get(),S("dpiY"))?,D(c.num(v_stage_426.get())*c.num(D(2.0)))),v_y_429.get()])?;}
if c.truth(B(!c.truth(c.val(v_legacyLayout_410)))){{

let _=c.call(c.load("m_drivers_logitech_onboard_profiles",super::m_drivers_logitech_onboard_profiles::init,"writeUint16LE")?,U,&[c.val(v_result_409),c.add(v_base_432.get(),D(2.0)),v_y_429.get()])?;
let _={let obj=c.val(v_result_409);let key=c.add(v_base_432.get(),D(4.0));c.set(obj,key,v_lod_430.get())?};
}}
let _={let old=v_stage_426.get();let new=c.add(old,D(1.0));store(&v_stage_426,new);new};
}}}}
}}
store(&v_angleSnapping_413,c.get(c.val(v_after_406),c.get(v_layout_408.get(),S("angleSnapping"))?)?);
if c.truth(B(!c.eq(v_angleSnapping_413.get(),U))){let _={let obj=c.val(v_result_409);let key=c.get(v_layout_408.get(),S("angleSnapping"))?;c.set(obj,key,v_angleSnapping_413.get())?};}
if c.truth(B(!c.eq(c.get(v_layout_408.get(),S("bunnyHopping"))?,Null))){{
let v_milliseconds_433=Cell::new(U);
store(&v_milliseconds_433,c.call(c.load("m_drivers_logitech_onboard_profiles",super::m_drivers_logitech_onboard_profiles::init,"decodeBunnyHoppingMs")?,U,&[c.val(v_after_406),c.get(v_layout_408.get(),S("bunnyHopping"))?])?);
if c.truth(B(!c.eq(v_milliseconds_433.get(),Null))){let _={let obj=c.val(v_result_409);let key=c.get(v_layout_408.get(),S("bunnyHopping"))?;c.set(obj,key,c.method(c.global("Math"),S("round"),&[D(c.num(v_milliseconds_433.get())/c.num(D(10.0)))])?)?};}else{if c.truth(B(c.eq(c.get(c.val(v_after_406),c.get(v_layout_408.get(),S("bunnyHopping"))?)?,D(255.0)))){let _={let obj=c.val(v_result_409);let key=c.get(v_layout_408.get(),S("bunnyHopping"))?;c.set(obj,key,D(255.0))?};}}
}}
{'v_loop_434: for elem in c.items(c.list(&[c.get(v_layout_408.get(),S("powerSaveTimeout"))?,c.get(v_layout_408.get(),S("powerOffTimeout"))?]))?{c.step()?;let v_offset_435=Cell::new(U);store(&v_offset_435,elem);'v_loop_434_next: {{
let v_seconds_436=Cell::new(U);
if c.truth(B(c.eq(v_offset_435.get(),Null))){break 'v_loop_434_next;}
store(&v_seconds_436,c.call(c.load("m_drivers_logitech_onboard_profiles",super::m_drivers_logitech_onboard_profiles::init,"readUint16LE")?,U,&[c.val(v_after_406),v_offset_435.get()])?);
if c.truth(B(!c.eq(v_seconds_436.get(),Null))){let _=c.call(c.load("m_drivers_logitech_onboard_profiles",super::m_drivers_logitech_onboard_profiles::init,"writeUint16LE")?,U,&[c.val(v_result_409),v_offset_435.get(),v_seconds_436.get()])?;}
}}}}
store(&v_name_414,{if c.truth(B(c.eq(v_profileFormatId_407.get(),D(1.0)))){Null}else{c.call(c.load("m_drivers_logitech_onboard_profiles",super::m_drivers_logitech_onboard_profiles::init,"decodeName")?,U,&[c.val(v_after_406),c.get(v_layout_408.get(),S("profileName"))?])?}});
if c.truth(B(!c.eq(v_name_414.get(),Null))){{
let v_encoded_437=Cell::new(U);
store(&v_encoded_437,c.new_(c.global("Uint8Array"),&[D(48.0)])?);
let _=c.method(v_encoded_437.get(),S("set"),&[c.method(c.method(c.val(v_after_406),S("slice"),&[c.get(v_layout_408.get(),S("profileName"))?,c.add(c.get(v_layout_408.get(),S("profileName"))?,D(48.0))])?,S("map"),&[c.func(v_callback_438,false,Some(this),&[])])?])?;
{let v_index_440=Cell::new(U);store(&v_index_440,D(0.0));'v_loop_439: while c.truth({let left=B(c.cmp(v_index_440.get(),c.get(v_name_414.get(),S("length"))?)<0.0);if c.truth(left){B(c.cmp(c.add(D(c.num(v_index_440.get())*c.num(D(2.0))),D(1.0)),D(48.0))<0.0)}else{left}}){c.step()?;'v_loop_439_next: {{
let v_code_441=Cell::new(U);
store(&v_code_441,c.method(v_name_414.get(),S("charCodeAt"),&[v_index_440.get()])?);
let _={let obj=v_encoded_437.get();let key=D(c.num(v_index_440.get())*c.num(D(2.0)));c.set(obj,key,D((c.int(v_code_441.get())&c.int(D(255.0)))as f64))?};
let _={let obj=v_encoded_437.get();let key=c.add(D(c.num(v_index_440.get())*c.num(D(2.0))),D(1.0));c.set(obj,key,D((c.int(D((c.int(v_code_441.get())>>(c.int(D(8.0))&31))as f64))&c.int(D(255.0)))as f64))?};
}}let _={let old=v_index_440.get();let new=c.add(old,D(1.0));store(&v_index_440,new);new};}}
let _=c.method(c.val(v_result_409),S("set"),&[v_encoded_437.get(),c.get(v_layout_408.get(),S("profileName"))?])?;
}}else{if c.truth(c.call(v_isErased_411.get(),U,&[c.get(v_layout_408.get(),S("profileName"))?,c.load("m_drivers_logitech_onboard_profiles",super::m_drivers_logitech_onboard_profiles::init,"PROFILE_NAME_BYTES")?])?){{

let _=c.method(c.val(v_result_409),S("fill"),&[D(255.0),c.get(v_layout_408.get(),S("profileName"))?,c.add(c.get(v_layout_408.get(),S("profileName"))?,c.load("m_drivers_logitech_onboard_profiles",super::m_drivers_logitech_onboard_profiles::init,"PROFILE_NAME_BYTES")?)])?;
}}}
store(&v_gShift_415,c.method(c.call(c.load("m_drivers_logitech_onboard_profiles",super::m_drivers_logitech_onboard_profiles::init,"componentsForFormat")?,U,&[v_profileFormatId_407.get()])?,S("find"),&[c.func(v_callback_442,false,Some(this),&[])])?);
if c.truth({let left=v_gShift_415.get();if c.truth(left){c.call(v_isErased_411.get(),U,&[c.get(v_gShift_415.get(),S("offset"))?,c.get(v_gShift_415.get(),S("size"))?])?}else{left}}){{

let _=c.method(c.val(v_result_409),S("fill"),&[D(255.0),c.get(v_gShift_415.get(),S("offset"))?,c.add(c.get(v_gShift_415.get(),S("offset"))?,c.get(v_gShift_415.get(),S("size"))?)])?;
}}
return Ok(c.call(c.load("m_drivers_logitech_onboard_profiles",super::m_drivers_logitech_onboard_profiles::init,"applyCrc")?,U,&[c.val(v_result_409)])?);
}
Ok(U)
}
// callback @ 1246
fn v_callback_456(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_component_457=Cell::new(U);
store(&v_component_457,arg(args,0));
Ok(B(c.eq(c.get(v_component_457.get(),S("name"))?,S("button_functions"))))
}
// callback @ 1247
fn v_callback_458(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_component_459=Cell::new(U);
store(&v_component_459,arg(args,0));
Ok(B(c.eq(c.get(v_component_459.get(),S("name"))?,S("g_shift_function"))))
}
// decodeOnboardProfile @ 1238
fn v_decodeOnboardProfile_444(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_bytes_445=Cell::new(U);
let v_profileFormatId_446=Cell::new(U);
let v_entry_447=Cell::new(U);
let v_isCurrent_448=Cell::new(U);
store(&v_bytes_445,arg(args,0));
store(&v_profileFormatId_446,arg(args,1));
store(&v_entry_447,arg(args,2));
store(&v_isCurrent_448,arg(args,3));
{
let v_layout_449=Cell::new(U);
let v_legacyLayout_450=Cell::new(U);
let v_dpi_451=Cell::new(U);
let v_angleSnappingByte_452=Cell::new(U);
let v_components_453=Cell::new(U);
let v_buttons_454=Cell::new(U);
let v_gShift_455=Cell::new(U);
store(&v_layout_449,c.call(c.load("m_drivers_logitech_onboard_profiles",super::m_drivers_logitech_onboard_profiles::init,"layoutForFormat")?,U,&[v_profileFormatId_446.get()])?);
store(&v_legacyLayout_450,B(!c.truth(c.call(c.load("m_drivers_logitech_onboard_profiles",super::m_drivers_logitech_onboard_profiles::init,"isBaseV6")?,U,&[v_profileFormatId_446.get()])?)));
store(&v_dpi_451,{if c.truth(B(c.eq(c.get(v_layout_449.get(),S("dpi"))?,Null))){c.obj(&[(S("stages"),c.list(&[])),
(S("defaultIndex"),Null)])}else{{if c.truth(v_legacyLayout_450.get()){c.call(c.load("m_drivers_logitech_onboard_profiles",super::m_drivers_logitech_onboard_profiles::init,"decodeLegacyDpi")?,U,&[v_bytes_445.get(),c.get(v_layout_449.get(),S("dpi"))?,c.get(v_layout_449.get(),S("dpiY"))?])?}else{c.call(c.load("m_drivers_logitech_onboard_profiles",super::m_drivers_logitech_onboard_profiles::init,"decodeDpi")?,U,&[v_bytes_445.get(),c.get(v_layout_449.get(),S("dpi"))?])?}}}});
store(&v_angleSnappingByte_452,c.get(v_bytes_445.get(),c.get(v_layout_449.get(),S("angleSnapping"))?)?);
store(&v_components_453,c.call(c.load("m_drivers_logitech_onboard_profiles",super::m_drivers_logitech_onboard_profiles::init,"componentsForFormat")?,U,&[v_profileFormatId_446.get()])?);
store(&v_buttons_454,c.method(v_components_453.get(),S("find"),&[c.func(v_callback_456,false,Some(this),&[])])?);
store(&v_gShift_455,c.method(v_components_453.get(),S("find"),&[c.func(v_callback_458,false,Some(this),&[])])?);
return Ok(c.obj(&[(S("sector"),c.get(v_entry_447.get(),S("sector"))?),
(S("enabled"),c.get(v_entry_447.get(),S("enabled"))?),
(S("isCurrent"),v_isCurrent_448.get()),
(S("name"),{if c.truth(B(c.eq(v_profileFormatId_446.get(),D(1.0)))){Null}else{c.call(c.load("m_drivers_logitech_onboard_profiles",super::m_drivers_logitech_onboard_profiles::init,"decodeName")?,U,&[v_bytes_445.get(),c.get(v_layout_449.get(),S("profileName"))?])?}}),
(S("dpiStages"),c.get(v_dpi_451.get(),S("stages"))?),
(S("defaultDpiIndex"),c.get(v_dpi_451.get(),S("defaultIndex"))?),
(S("reportRateWireless"),{if c.truth(v_legacyLayout_450.get()){c.call(c.load("m_drivers_logitech_onboard_profiles",super::m_drivers_logitech_onboard_profiles::init,"decodeLegacyReportRate")?,U,&[v_bytes_445.get(),c.get(v_layout_449.get(),S("reportRateWireless"))?])?}else{c.call(c.load("m_drivers_logitech_onboard_profiles",super::m_drivers_logitech_onboard_profiles::init,"decodeReportRate")?,U,&[v_bytes_445.get(),c.get(v_layout_449.get(),S("reportRateWireless"))?])?}}),
(S("reportRateWired"),{if c.truth(v_legacyLayout_450.get()){c.call(c.load("m_drivers_logitech_onboard_profiles",super::m_drivers_logitech_onboard_profiles::init,"decodeLegacyReportRate")?,U,&[v_bytes_445.get(),c.get(v_layout_449.get(),S("reportRateWired"))?])?}else{c.call(c.load("m_drivers_logitech_onboard_profiles",super::m_drivers_logitech_onboard_profiles::init,"decodeReportRate")?,U,&[v_bytes_445.get(),c.get(v_layout_449.get(),S("reportRateWired"))?])?}}),
(S("angleSnapping"),{if c.truth({let left=B(c.eq(v_angleSnappingByte_452.get(),U));if !c.truth(left){B(c.eq(v_angleSnappingByte_452.get(),D(255.0)))}else{left}}){Null}else{B(!c.eq(v_angleSnappingByte_452.get(),D(0.0)))}}),
(S("powerSaveTimeoutSeconds"),{if c.truth(B(c.eq(c.get(v_layout_449.get(),S("powerSaveTimeout"))?,Null))){Null}else{c.call(c.load("m_drivers_logitech_onboard_profiles",super::m_drivers_logitech_onboard_profiles::init,"readUint16LE")?,U,&[v_bytes_445.get(),c.get(v_layout_449.get(),S("powerSaveTimeout"))?])?}}),
(S("powerOffTimeoutSeconds"),{if c.truth(B(c.eq(c.get(v_layout_449.get(),S("powerOffTimeout"))?,Null))){Null}else{c.call(c.load("m_drivers_logitech_onboard_profiles",super::m_drivers_logitech_onboard_profiles::init,"readUint16LE")?,U,&[v_bytes_445.get(),c.get(v_layout_449.get(),S("powerOffTimeout"))?])?}}),
(S("bunnyHoppingMs"),c.call(c.load("m_drivers_logitech_onboard_profiles",super::m_drivers_logitech_onboard_profiles::init,"decodeBunnyHoppingMs")?,U,&[v_bytes_445.get(),c.get(v_layout_449.get(),S("bunnyHopping"))?])?),
(S("buttonAssignments"),c.call(c.load("m_drivers_logitech_onboard_profiles",super::m_drivers_logitech_onboard_profiles::init,"decodeButtonAssignments")?,U,&[v_bytes_445.get(),v_buttons_454.get()])?),
(S("gShiftAssignments"),c.call(c.load("m_drivers_logitech_onboard_profiles",super::m_drivers_logitech_onboard_profiles::init,"decodeButtonAssignments")?,U,&[v_bytes_445.get(),v_gShift_455.get()])?),
(S("crcValid"),{let left=B(c.cmp(c.get(v_bytes_445.get(),S("length"))?,D(2.0))>0.0);if c.truth(left){B(c.eq(c.call(c.load("m_drivers_logitech_onboard_profiles",super::m_drivers_logitech_onboard_profiles::init,"profileCrc")?,U,&[v_bytes_445.get()])?,c.call(c.load("m_drivers_logitech_onboard_profiles",super::m_drivers_logitech_onboard_profiles::init,"storedCrc")?,U,&[v_bytes_445.get()])?))}else{left}}),
(S("raw"),v_bytes_445.get())]));
}
Ok(U)
}
