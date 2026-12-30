// Native Rust port of @openmouse/protocol 0.92.0. AGPL-3.0-or-later. See tools/translate.mjs.
// drivers/wlmouse/hid.js
use crate::*;
pub(super) fn init(c:&Ctx)->R{
let this=U;
c.define("m_drivers_wlmouse_hid","DESKTOP_SOFTWARE_ONLY_PRODUCTS",c.new_(c.global("Set"),&[c.list(&[D(43143.0)])])?);
c.define("m_drivers_wlmouse_hid","RESPONSE_ATTEMPTS",D(12.0));
c.define("m_drivers_wlmouse_hid","RESPONSE_DELAY_MS",D(30.0));
c.define("m_drivers_wlmouse_hid","WAKE_DELAY_MS",D(300.0));
c.define("m_drivers_wlmouse_hid","QUICK_ATTEMPTS",D(3.0));
c.define("m_drivers_wlmouse_hid","FRAME_OFFSETS",c.list(&[D(0.0),D(1.0)]));
c.define("m_drivers_wlmouse_hid","SLEEP_DISABLED",D(65535.0));
c.define("m_drivers_wlmouse_hid","SLEEP_DISABLED_MIN",D(65280.0));
c.define("m_drivers_wlmouse_hid","DPI_STEP",D(50.0));
c.define("m_drivers_wlmouse_hid","DPI_MAX",D(30000.0));
c.define("m_drivers_wlmouse_hid","LCD_REPORT_LENGTH",D(512.0));
c.define("m_drivers_wlmouse_hid","TARGET",c.obj(&[(S("dongle"),D(0.0)),
(S("pairing"),D(1.0)),
(S("mouse"),D(2.0))]));
c.define("m_drivers_wlmouse_hid","PAGE",c.obj(&[(S("device"),D(0.0)),
(S("profile"),D(1.0)),
(S("lighting"),D(2.0)),
(S("buttons"),D(3.0)),
(S("macros"),D(4.0)),
(S("lcd"),D(5.0))]));
c.define("m_drivers_wlmouse_hid","LIFT_OFF_DISTANCES",c.list(&[c.list(&[D(135.0),S("Low")]),c.list(&[D(1.0),S("Medium")]),c.list(&[D(2.0),S("High")])]));
c.define("m_drivers_wlmouse_hid","READ",c.obj(&[(S("firmware"),c.obj(&[(S("target"),c.get(c.load("m_drivers_wlmouse_hid",super::m_drivers_wlmouse_hid::init,"TARGET")?,S("mouse"))?),
(S("page"),c.get(c.load("m_drivers_wlmouse_hid",super::m_drivers_wlmouse_hid::init,"PAGE")?,S("device"))?),
(S("command"),D(129.0)),
(S("length"),D(16.0)),
(S("args"),c.list(&[]))])),
(S("dongleFirmware"),c.obj(&[(S("target"),c.get(c.load("m_drivers_wlmouse_hid",super::m_drivers_wlmouse_hid::init,"TARGET")?,S("dongle"))?),
(S("page"),c.get(c.load("m_drivers_wlmouse_hid",super::m_drivers_wlmouse_hid::init,"PAGE")?,S("device"))?),
(S("command"),D(129.0)),
(S("length"),D(16.0)),
(S("args"),c.list(&[])),
(S("attempts"),D(2.0))])),
(S("serial"),c.obj(&[(S("target"),c.get(c.load("m_drivers_wlmouse_hid",super::m_drivers_wlmouse_hid::init,"TARGET")?,S("mouse"))?),
(S("page"),c.get(c.load("m_drivers_wlmouse_hid",super::m_drivers_wlmouse_hid::init,"PAGE")?,S("device"))?),
(S("command"),D(130.0)),
(S("length"),D(2.0)),
(S("args"),c.list(&[]))])),
(S("battery"),c.obj(&[(S("target"),c.get(c.load("m_drivers_wlmouse_hid",super::m_drivers_wlmouse_hid::init,"TARGET")?,S("mouse"))?),
(S("page"),c.get(c.load("m_drivers_wlmouse_hid",super::m_drivers_wlmouse_hid::init,"PAGE")?,S("device"))?),
(S("command"),D(131.0)),
(S("length"),D(2.0)),
(S("args"),c.list(&[]))])),
(S("activeProfile"),c.obj(&[(S("target"),c.get(c.load("m_drivers_wlmouse_hid",super::m_drivers_wlmouse_hid::init,"TARGET")?,S("mouse"))?),
(S("page"),c.get(c.load("m_drivers_wlmouse_hid",super::m_drivers_wlmouse_hid::init,"PAGE")?,S("device"))?),
(S("command"),D(133.0)),
(S("length"),D(1.0)),
(S("args"),c.list(&[]))])),
(S("profileList"),c.obj(&[(S("target"),c.get(c.load("m_drivers_wlmouse_hid",super::m_drivers_wlmouse_hid::init,"TARGET")?,S("mouse"))?),
(S("page"),c.get(c.load("m_drivers_wlmouse_hid",super::m_drivers_wlmouse_hid::init,"PAGE")?,S("device"))?),
(S("command"),D(134.0)),
(S("length"),D(1.0)),
(S("args"),c.list(&[])),
(S("attempts"),D(2.0))])),
(S("profileName"),c.func(v_callback_1,false,Some(this),&[])),
(S("macroIds"),c.obj(&[(S("target"),c.get(c.load("m_drivers_wlmouse_hid",super::m_drivers_wlmouse_hid::init,"TARGET")?,S("mouse"))?),
(S("page"),c.get(c.load("m_drivers_wlmouse_hid",super::m_drivers_wlmouse_hid::init,"PAGE")?,S("macros"))?),
(S("command"),D(133.0)),
(S("length"),D(8.0)),
(S("args"),c.list(&[D(0.0),c.load("m_wlmouse_beast_x_v2",super::m_wlmouse_beast_x_v2::init,"WLMOUSE_BEAST_X_V2_MACRO_SLOTS")?])),
(S("attempts"),D(2.0))])),
(S("macroName"),c.func(v_callback_3,false,Some(this),&[])),
(S("macroDataSize"),c.func(v_callback_5,false,Some(this),&[])),
(S("pairedProduct"),c.obj(&[(S("target"),c.get(c.load("m_drivers_wlmouse_hid",super::m_drivers_wlmouse_hid::init,"TARGET")?,S("pairing"))?),
(S("page"),c.get(c.load("m_drivers_wlmouse_hid",super::m_drivers_wlmouse_hid::init,"PAGE")?,S("device"))?),
(S("command"),D(139.0)),
(S("length"),D(6.0)),
(S("args"),c.list(&[D(2.0)])),
(S("attempts"),D(2.0))]))]));
c.define("m_drivers_wlmouse_hid","PROFILE_READ",c.obj(&[(S("sleepTimeout"),c.func(v_callback_7,false,Some(this),&[])),
(S("debounce"),c.func(v_callback_9,false,Some(this),&[])),
(S("bhopWheel"),c.func(v_callback_11,false,Some(this),&[])),
(S("dpiStages"),c.func(v_callback_13,false,Some(this),&[])),
(S("activeStage"),c.func(v_callback_15,false,Some(this),&[])),
(S("pollingRate"),c.func(v_callback_17,false,Some(this),&[])),
(S("liftOffDistance"),c.func(v_callback_19,false,Some(this),&[])),
(S("separateAxes"),c.func(v_callback_21,false,Some(this),&[])),
(S("angleSnapping"),c.func(v_callback_23,false,Some(this),&[])),
(S("motionSync"),c.func(v_callback_25,false,Some(this),&[])),
(S("rippleControl"),c.func(v_callback_27,false,Some(this),&[])),
(S("hyperMode"),c.func(v_callback_29,false,Some(this),&[])),
(S("turboMode"),c.func(v_callback_31,false,Some(this),&[])),
(S("angleTuning"),c.func(v_callback_33,false,Some(this),&[])),
(S("sensorPosition"),c.func(v_callback_35,false,Some(this),&[])),
(S("dynamicDpi"),c.func(v_callback_37,false,Some(this),&[])),
(S("dpiStageColors"),c.func(v_callback_39,false,Some(this),&[])),
(S("buttonCombination"),c.func(v_callback_41,false,Some(this),&[])),
(S("buttonBinding"),c.func(v_callback_43,false,Some(this),&[]))]));
c.define("m_drivers_wlmouse_hid","WRITE",c.literal("{\"factoryReset\":0,\"activeProfile\":5,\"sleepTimeout\":7,\"debounce\":8,\"resetProfile\":13,\"profileName\":14,\"bhopWheel\":36,\"pollingRate\":0,\"dpiStages\":1,\"activeStage\":2,\"angleSnapping\":4,\"liftOffDistance\":8,\"motionSync\":9,\"rippleControl\":10,\"hyperMode\":11,\"separateAxes\":13,\"turboMode\":19,\"angleTuning\":20,\"sensorPosition\":21,\"dynamicDpi\":26,\"dpiStageColors\":1,\"buttonBinding\":0,\"buttonCombination\":1,\"macroAllocate\":1,\"macroDelete\":2,\"macroData\":3,\"macroName\":6}")?);
c.define("m_drivers_wlmouse_hid","LCD_CMD",c.literal("{\"writeImage\":0,\"readImageVerify\":128,\"locateImage\":4,\"finishUpdate\":5,\"setLcdState\":6,\"getLcdState\":134,\"getImageCount\":7,\"readImageChunk\":136,\"deleteImages\":9,\"setDefaultScreen\":10,\"getDefaultScreen\":138,\"setDoubleTap\":12,\"getDoubleTap\":140}")?);
c.define("m_drivers_wlmouse_hid","DPI_STAGE_MAX",D(6.0));
c.define("m_drivers_wlmouse_hid","ANGLE_TUNING_LIMIT",D(30.0));
c.define("m_drivers_wlmouse_hid","DEBOUNCE_MAX_MS",D(15.0));
c.define("m_drivers_wlmouse_hid","SLEEP_SECONDS",c.list(&[D(30.0),D(60.0),D(120.0),D(300.0),D(600.0),D(1800.0)]));
c.define("m_drivers_wlmouse_hid","NOTIFY_REPORT_ID",D(4.0));
c.define("m_drivers_wlmouse_hid","NOTIFY_DEBOUNCE_MS",D(200.0));
c.define("m_drivers_wlmouse_hid","NOTIFY_KINDS",c.new_(c.global("Set"),&[c.list(&[D(3.0),D(6.0),D(8.0)])])?);
c.define("m_drivers_wlmouse_hid","WLMouseHidClient",{let class=c.class("WLMouseHidClient",U,c.func(v_WLMouseHidClient_fields_678,false,None,&[]),c.func(v_WLMouseHidClient_constructor_46,false,None,&[]),&[(true,false,"isSupported",c.func(v_WLMouseHidClient_isSupported_48,false,None,&[])),
(true,false,"hasConfigReport",c.func(v_WLMouseHidClient_hasConfigReport_53,false,None,&[])),
(true,false,"featureReportByteSize",c.func(v_WLMouseHidClient_featureReportByteSize_59,false,None,&[])),
(true,false,"hasFeatureReportSize",c.func(v_WLMouseHidClient_hasFeatureReportSize_65,false,None,&[])),
(false,false,"open",c.func(v_WLMouseHidClient_open_80,true,None,&[])),
(false,false,"close",c.func(v_WLMouseHidClient_close_81,true,None,&[])),
(false,false,"startNotifications",c.func(v_WLMouseHidClient_startNotifications_82,true,None,&[])),
(false,false,"once",c.func(v_WLMouseHidClient_once_97,false,None,&[])),
(false,false,"isBeastXV2",c.func(v_WLMouseHidClient_isBeastXV2_103,false,None,&[])),
(false,false,"dpiLimits",c.func(v_WLMouseHidClient_dpiLimits_104,false,None,&[])),
(false,false,"displayName",c.func(v_WLMouseHidClient_displayName_105,false,None,&[])),
(false,false,"getSleepOptions",c.func(v_WLMouseHidClient_getSleepOptions_107,false,None,&[])),
(false,false,"getDebounceMaxMs",c.func(v_WLMouseHidClient_getDebounceMaxMs_108,false,None,&[])),
(false,false,"maxPollingRateHz",c.func(v_WLMouseHidClient_maxPollingRateHz_109,false,None,&[])),
(false,false,"getSupportedPollingRates",c.func(v_WLMouseHidClient_getSupportedPollingRates_112,false,None,&[])),
(false,false,"getDpiOptions",c.func(v_WLMouseHidClient_getDpiOptions_124,false,None,&[])),
(false,false,"isWireless",c.func(v_WLMouseHidClient_isWireless_132,false,None,&[])),
(false,false,"readStatus",c.func(v_WLMouseHidClient_readStatus_134,true,None,&[])),
(false,false,"readLiveStatus",c.func(v_WLMouseHidClient_readLiveStatus_211,true,None,&[])),
(false,false,"setPollingRate",c.func(v_WLMouseHidClient_setPollingRate_216,true,None,&[])),
(false,false,"setLiftOffDistance",c.func(v_WLMouseHidClient_setLiftOffDistance_224,true,None,&[])),
(false,false,"setLiftOffHeight",c.func(v_WLMouseHidClient_setLiftOffHeight_234,true,None,&[])),
(false,false,"setLiftOffScale",c.func(v_WLMouseHidClient_setLiftOffScale_249,true,None,&[])),
(false,false,"setAngleSnapping",c.func(v_WLMouseHidClient_setAngleSnapping_252,true,None,&[])),
(false,false,"setMotionSync",c.func(v_WLMouseHidClient_setMotionSync_254,true,None,&[])),
(false,false,"setRippleControl",c.func(v_WLMouseHidClient_setRippleControl_256,true,None,&[])),
(false,false,"setHyperMode",c.func(v_WLMouseHidClient_setHyperMode_258,true,None,&[])),
(false,false,"setTurboMode",c.func(v_WLMouseHidClient_setTurboMode_260,true,None,&[])),
(false,false,"setButtonCombination",c.func(v_WLMouseHidClient_setButtonCombination_262,true,None,&[])),
(false,false,"setSeparateDpiAxes",c.func(v_WLMouseHidClient_setSeparateDpiAxes_264,true,None,&[])),
(false,false,"setAngleTuning",c.func(v_WLMouseHidClient_setAngleTuning_271,true,None,&[])),
(false,false,"setSensorPosition",c.func(v_WLMouseHidClient_setSensorPosition_275,true,None,&[])),
(false,false,"setBhopWheel",c.func(v_WLMouseHidClient_setBhopWheel_283,true,None,&[])),
(false,false,"setDynamicDpi",c.func(v_WLMouseHidClient_setDynamicDpi_288,true,None,&[])),
(false,false,"setDynamicDpiPreview",c.func(v_WLMouseHidClient_setDynamicDpiPreview_293,true,None,&[])),
(false,false,"setProfile",c.func(v_WLMouseHidClient_setProfile_295,true,None,&[])),
(false,false,"setProfileName",c.func(v_WLMouseHidClient_setProfileName_298,true,None,&[])),
(false,false,"resetProfile",c.func(v_WLMouseHidClient_resetProfile_307,true,None,&[])),
(false,false,"factoryReset",c.func(v_WLMouseHidClient_factoryReset_310,true,None,&[])),
(false,false,"sendResetPacket",c.func(v_WLMouseHidClient_sendResetPacket_311,true,None,&[])),
(false,false,"setDpiStageColor",c.func(v_WLMouseHidClient_setDpiStageColor_317,true,None,&[])),
(false,false,"setDpiStageColors",c.func(v_WLMouseHidClient_setDpiStageColors_325,true,None,&[])),
(false,false,"readButtonMappings",c.func(v_WLMouseHidClient_readButtonMappings_336,true,None,&[])),
(false,false,"setButtonMapping",c.func(v_WLMouseHidClient_setButtonMapping_344,true,None,&[])),
(false,false,"setButtonBinding",c.func(v_WLMouseHidClient_setButtonBinding_348,true,None,&[])),
(false,false,"resetButtonMappings",c.func(v_WLMouseHidClient_resetButtonMappings_359,true,None,&[])),
(false,false,"readMacros",c.func(v_WLMouseHidClient_readMacros_363,true,None,&[])),
(false,false,"saveMacro",c.func(v_WLMouseHidClient_saveMacro_388,true,None,&[])),
(false,false,"setMacroName",c.func(v_WLMouseHidClient_setMacroName_401,true,None,&[])),
(false,false,"deleteMacro",c.func(v_WLMouseHidClient_deleteMacro_407,true,None,&[])),
(false,false,"readDongleScreen",c.func(v_WLMouseHidClient_readDongleScreen_409,true,None,&[])),
(false,false,"setDongleScreenEnabled",c.func(v_WLMouseHidClient_setDongleScreenEnabled_419,true,None,&[])),
(false,false,"setDongleDefaultScreen",c.func(v_WLMouseHidClient_setDongleDefaultScreen_424,true,None,&[])),
(false,false,"setDongleDoubleTap",c.func(v_WLMouseHidClient_setDongleDoubleTap_430,true,None,&[])),
(false,false,"uploadDongleImages",c.func(v_WLMouseHidClient_uploadDongleImages_435,true,None,&[])),
(false,false,"readDongleImages",c.func(v_WLMouseHidClient_readDongleImages_456,true,None,&[])),
(false,false,"deleteDongleImages",c.func(v_WLMouseHidClient_deleteDongleImages_479,true,None,&[])),
(false,false,"setFlag",c.func(v_WLMouseHidClient_setFlag_480,true,None,&[])),
(false,false,"setDebounceTime",c.func(v_WLMouseHidClient_setDebounceTime_490,true,None,&[])),
(false,false,"setSleepTimeout",c.func(v_WLMouseHidClient_setSleepTimeout_494,true,None,&[])),
(false,false,"setDpi",c.func(v_WLMouseHidClient_setDpi_499,true,None,&[])),
(false,false,"setDpiStageValue",c.func(v_WLMouseHidClient_setDpiStageValue_507,true,None,&[])),
(false,false,"setDpiStageCount",c.func(v_WLMouseHidClient_setDpiStageCount_515,true,None,&[])),
(false,false,"setActiveDpiStage",c.func(v_WLMouseHidClient_setActiveDpiStage_524,true,None,&[])),
(false,false,"assertDpi",c.func(v_WLMouseHidClient_assertDpi_530,false,None,&[])),
(false,false,"readProfileNames",c.func(v_WLMouseHidClient_readProfileNames_536,true,None,&[])),
(false,false,"decodeLengthPrefixedName",c.func(v_WLMouseHidClient_decodeLengthPrefixedName_543,false,None,&[])),
(false,false,"readStages",c.func(v_WLMouseHidClient_readStages_552,true,None,&[])),
(false,false,"writeStages",c.func(v_WLMouseHidClient_writeStages_554,true,None,&[])),
(false,false,"patchStages",c.func(v_WLMouseHidClient_patchStages_561,false,None,&[])),
(false,false,"currentProfile",c.func(v_WLMouseHidClient_currentProfile_572,true,None,&[])),
(false,false,"write",c.func(v_WLMouseHidClient_write_574,true,None,&[])),
(false,false,"patch",c.func(v_WLMouseHidClient_patch_581,false,None,&[])),
(false,false,"patchWLMouse",c.func(v_WLMouseHidClient_patchWLMouse_584,false,None,&[])),
(false,false,"stageIndex",c.func(v_WLMouseHidClient_stageIndex_589,false,None,&[])),
(false,false,"ensureLcd512Device",c.func(v_WLMouseHidClient_ensureLcd512Device_592,true,None,&[])),
(false,false,"lcdRequest",c.func(v_WLMouseHidClient_lcdRequest_599,true,None,&[])),
(false,false,"lcdRawExchange",c.func(v_WLMouseHidClient_lcdRawExchange_606,true,None,&[])),
(false,false,"request",c.func(v_WLMouseHidClient_request_613,true,None,&[])),
(false,false,"exchange",c.func(v_WLMouseHidClient_exchange_619,true,None,&[])),
(false,false,"exchangeOnDevice",c.func(v_WLMouseHidClient_exchangeOnDevice_622,true,None,&[])),
(false,false,"describe",c.func(v_WLMouseHidClient_describe_638,false,None,&[])),
(false,false,"decodeDpiStages",c.func(v_WLMouseHidClient_decodeDpiStages_645,false,None,&[])),
(false,false,"decodePollingRate",c.func(v_WLMouseHidClient_decodePollingRate_647,false,None,&[])),
(false,false,"decodeLiftOffDistance",c.func(v_WLMouseHidClient_decodeLiftOffDistance_649,false,None,&[])),
(false,false,"decodeAngleTuning",c.func(v_WLMouseHidClient_decodeAngleTuning_652,false,None,&[])),
(false,false,"readPairedProduct",c.func(v_WLMouseHidClient_readPairedProduct_654,true,None,&[])),
(false,false,"decodeSleepTimeout",c.func(v_WLMouseHidClient_decodeSleepTimeout_659,false,None,&[])),
(false,false,"decodeFirmware",c.func(v_WLMouseHidClient_decodeFirmware_661,false,None,&[])),
(false,false,"decodeText",c.func(v_WLMouseHidClient_decodeText_664,false,None,&[])),
(false,false,"copyDataView",c.func(v_WLMouseHidClient_copyDataView_672,false,None,&[])),
(false,false,"delay",c.func(v_WLMouseHidClient_delay_674,false,None,&[]))]);class});
Ok(U)
}
// callback @ 48
fn v_callback_1(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_profile_2=Cell::new(U);
store(&v_profile_2,arg(args,0));
Ok(c.obj(&[(S("target"),c.get(c.load("m_drivers_wlmouse_hid",super::m_drivers_wlmouse_hid::init,"TARGET")?,S("mouse"))?),
(S("page"),c.get(c.load("m_drivers_wlmouse_hid",super::m_drivers_wlmouse_hid::init,"PAGE")?,S("device"))?),
(S("command"),D(142.0)),
(S("length"),D(58.0)),
(S("args"),c.list(&[v_profile_2.get()])),
(S("attempts"),D(2.0))]))
}
// callback @ 50
fn v_callback_3(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_slot_4=Cell::new(U);
store(&v_slot_4,arg(args,0));
Ok(c.obj(&[(S("target"),c.get(c.load("m_drivers_wlmouse_hid",super::m_drivers_wlmouse_hid::init,"TARGET")?,S("mouse"))?),
(S("page"),c.get(c.load("m_drivers_wlmouse_hid",super::m_drivers_wlmouse_hid::init,"PAGE")?,S("macros"))?),
(S("command"),D(134.0)),
(S("length"),D(58.0)),
(S("args"),c.list(&[v_slot_4.get(),D(56.0)])),
(S("attempts"),D(2.0))]))
}
// callback @ 51
fn v_callback_5(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_slot_6=Cell::new(U);
store(&v_slot_6,arg(args,0));
Ok(c.obj(&[(S("target"),c.get(c.load("m_drivers_wlmouse_hid",super::m_drivers_wlmouse_hid::init,"TARGET")?,S("mouse"))?),
(S("page"),c.get(c.load("m_drivers_wlmouse_hid",super::m_drivers_wlmouse_hid::init,"PAGE")?,S("macros"))?),
(S("command"),D(129.0)),
(S("length"),D(6.0)),
(S("args"),c.list(&[D((c.int(D((c.int(v_slot_6.get())>>(c.int(D(8.0))&31))as f64))&c.int(D(255.0)))as f64),D((c.int(v_slot_6.get())&c.int(D(255.0)))as f64)])),
(S("attempts"),D(2.0))]))
}
// callback @ 58
fn v_callback_7(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_profile_8=Cell::new(U);
store(&v_profile_8,arg(args,0));
Ok(c.obj(&[(S("target"),c.get(c.load("m_drivers_wlmouse_hid",super::m_drivers_wlmouse_hid::init,"TARGET")?,S("mouse"))?),
(S("page"),c.get(c.load("m_drivers_wlmouse_hid",super::m_drivers_wlmouse_hid::init,"PAGE")?,S("device"))?),
(S("command"),D(135.0)),
(S("length"),D(3.0)),
(S("args"),c.list(&[v_profile_8.get()]))]))
}
// callback @ 59
fn v_callback_9(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_profile_10=Cell::new(U);
store(&v_profile_10,arg(args,0));
Ok(c.obj(&[(S("target"),c.get(c.load("m_drivers_wlmouse_hid",super::m_drivers_wlmouse_hid::init,"TARGET")?,S("mouse"))?),
(S("page"),c.get(c.load("m_drivers_wlmouse_hid",super::m_drivers_wlmouse_hid::init,"PAGE")?,S("device"))?),
(S("command"),D(136.0)),
(S("length"),D(2.0)),
(S("args"),c.list(&[v_profile_10.get()]))]))
}
// callback @ 60
fn v_callback_11(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_profile_12=Cell::new(U);
store(&v_profile_12,arg(args,0));
Ok(c.obj(&[(S("target"),c.get(c.load("m_drivers_wlmouse_hid",super::m_drivers_wlmouse_hid::init,"TARGET")?,S("mouse"))?),
(S("page"),c.get(c.load("m_drivers_wlmouse_hid",super::m_drivers_wlmouse_hid::init,"PAGE")?,S("device"))?),
(S("command"),D(164.0)),
(S("length"),D(5.0)),
(S("args"),c.list(&[v_profile_12.get()])),
(S("attempts"),D(2.0))]))
}
// callback @ 61
fn v_callback_13(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_profile_14=Cell::new(U);
store(&v_profile_14,arg(args,0));
Ok(c.obj(&[(S("target"),c.get(c.load("m_drivers_wlmouse_hid",super::m_drivers_wlmouse_hid::init,"TARGET")?,S("mouse"))?),
(S("page"),c.get(c.load("m_drivers_wlmouse_hid",super::m_drivers_wlmouse_hid::init,"PAGE")?,S("profile"))?),
(S("command"),D(129.0)),
(S("length"),D(10.0)),
(S("args"),c.list(&[v_profile_14.get(),c.load("m_drivers_wlmouse_hid",super::m_drivers_wlmouse_hid::init,"DPI_STAGE_MAX")?]))]))
}
// callback @ 62
fn v_callback_15(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_profile_16=Cell::new(U);
store(&v_profile_16,arg(args,0));
Ok(c.obj(&[(S("target"),c.get(c.load("m_drivers_wlmouse_hid",super::m_drivers_wlmouse_hid::init,"TARGET")?,S("mouse"))?),
(S("page"),c.get(c.load("m_drivers_wlmouse_hid",super::m_drivers_wlmouse_hid::init,"PAGE")?,S("profile"))?),
(S("command"),D(130.0)),
(S("length"),D(2.0)),
(S("args"),c.list(&[v_profile_16.get()]))]))
}
// callback @ 63
fn v_callback_17(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_profile_18=Cell::new(U);
store(&v_profile_18,arg(args,0));
Ok(c.obj(&[(S("target"),c.get(c.load("m_drivers_wlmouse_hid",super::m_drivers_wlmouse_hid::init,"TARGET")?,S("mouse"))?),
(S("page"),c.get(c.load("m_drivers_wlmouse_hid",super::m_drivers_wlmouse_hid::init,"PAGE")?,S("profile"))?),
(S("command"),D(128.0)),
(S("length"),D(2.0)),
(S("args"),c.list(&[v_profile_18.get()]))]))
}
// callback @ 64
fn v_callback_19(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_profile_20=Cell::new(U);
store(&v_profile_20,arg(args,0));
Ok(c.obj(&[(S("target"),c.get(c.load("m_drivers_wlmouse_hid",super::m_drivers_wlmouse_hid::init,"TARGET")?,S("mouse"))?),
(S("page"),c.get(c.load("m_drivers_wlmouse_hid",super::m_drivers_wlmouse_hid::init,"PAGE")?,S("profile"))?),
(S("command"),D(136.0)),
(S("length"),D(3.0)),
(S("args"),c.list(&[v_profile_20.get()]))]))
}
// callback @ 65
fn v_callback_21(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_profile_22=Cell::new(U);
store(&v_profile_22,arg(args,0));
Ok(c.obj(&[(S("target"),c.get(c.load("m_drivers_wlmouse_hid",super::m_drivers_wlmouse_hid::init,"TARGET")?,S("mouse"))?),
(S("page"),c.get(c.load("m_drivers_wlmouse_hid",super::m_drivers_wlmouse_hid::init,"PAGE")?,S("profile"))?),
(S("command"),D(141.0)),
(S("length"),D(2.0)),
(S("args"),c.list(&[v_profile_22.get()]))]))
}
// callback @ 66
fn v_callback_23(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_profile_24=Cell::new(U);
store(&v_profile_24,arg(args,0));
Ok(c.obj(&[(S("target"),c.get(c.load("m_drivers_wlmouse_hid",super::m_drivers_wlmouse_hid::init,"TARGET")?,S("mouse"))?),
(S("page"),c.get(c.load("m_drivers_wlmouse_hid",super::m_drivers_wlmouse_hid::init,"PAGE")?,S("profile"))?),
(S("command"),D(132.0)),
(S("length"),D(2.0)),
(S("args"),c.list(&[v_profile_24.get()]))]))
}
// callback @ 67
fn v_callback_25(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_profile_26=Cell::new(U);
store(&v_profile_26,arg(args,0));
Ok(c.obj(&[(S("target"),c.get(c.load("m_drivers_wlmouse_hid",super::m_drivers_wlmouse_hid::init,"TARGET")?,S("mouse"))?),
(S("page"),c.get(c.load("m_drivers_wlmouse_hid",super::m_drivers_wlmouse_hid::init,"PAGE")?,S("profile"))?),
(S("command"),D(137.0)),
(S("length"),D(2.0)),
(S("args"),c.list(&[v_profile_26.get()]))]))
}
// callback @ 68
fn v_callback_27(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_profile_28=Cell::new(U);
store(&v_profile_28,arg(args,0));
Ok(c.obj(&[(S("target"),c.get(c.load("m_drivers_wlmouse_hid",super::m_drivers_wlmouse_hid::init,"TARGET")?,S("mouse"))?),
(S("page"),c.get(c.load("m_drivers_wlmouse_hid",super::m_drivers_wlmouse_hid::init,"PAGE")?,S("profile"))?),
(S("command"),D(138.0)),
(S("length"),D(2.0)),
(S("args"),c.list(&[v_profile_28.get()]))]))
}
// callback @ 69
fn v_callback_29(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_profile_30=Cell::new(U);
store(&v_profile_30,arg(args,0));
Ok(c.obj(&[(S("target"),c.get(c.load("m_drivers_wlmouse_hid",super::m_drivers_wlmouse_hid::init,"TARGET")?,S("mouse"))?),
(S("page"),c.get(c.load("m_drivers_wlmouse_hid",super::m_drivers_wlmouse_hid::init,"PAGE")?,S("profile"))?),
(S("command"),D(139.0)),
(S("length"),D(2.0)),
(S("args"),c.list(&[v_profile_30.get()]))]))
}
// callback @ 70
fn v_callback_31(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_profile_32=Cell::new(U);
store(&v_profile_32,arg(args,0));
Ok(c.obj(&[(S("target"),c.get(c.load("m_drivers_wlmouse_hid",super::m_drivers_wlmouse_hid::init,"TARGET")?,S("mouse"))?),
(S("page"),c.get(c.load("m_drivers_wlmouse_hid",super::m_drivers_wlmouse_hid::init,"PAGE")?,S("profile"))?),
(S("command"),D(147.0)),
(S("length"),D(2.0)),
(S("args"),c.list(&[v_profile_32.get()]))]))
}
// callback @ 71
fn v_callback_33(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_profile_34=Cell::new(U);
store(&v_profile_34,arg(args,0));
Ok(c.obj(&[(S("target"),c.get(c.load("m_drivers_wlmouse_hid",super::m_drivers_wlmouse_hid::init,"TARGET")?,S("mouse"))?),
(S("page"),c.get(c.load("m_drivers_wlmouse_hid",super::m_drivers_wlmouse_hid::init,"PAGE")?,S("profile"))?),
(S("command"),D(148.0)),
(S("length"),D(2.0)),
(S("args"),c.list(&[v_profile_34.get()]))]))
}
// callback @ 72
fn v_callback_35(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_profile_36=Cell::new(U);
store(&v_profile_36,arg(args,0));
Ok(c.obj(&[(S("target"),c.get(c.load("m_drivers_wlmouse_hid",super::m_drivers_wlmouse_hid::init,"TARGET")?,S("mouse"))?),
(S("page"),c.get(c.load("m_drivers_wlmouse_hid",super::m_drivers_wlmouse_hid::init,"PAGE")?,S("profile"))?),
(S("command"),D(149.0)),
(S("length"),D(3.0)),
(S("args"),c.list(&[v_profile_36.get()])),
(S("attempts"),D(2.0))]))
}
// callback @ 73
fn v_callback_37(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_profile_38=Cell::new(U);
store(&v_profile_38,arg(args,0));
Ok(c.obj(&[(S("target"),c.get(c.load("m_drivers_wlmouse_hid",super::m_drivers_wlmouse_hid::init,"TARGET")?,S("mouse"))?),
(S("page"),c.get(c.load("m_drivers_wlmouse_hid",super::m_drivers_wlmouse_hid::init,"PAGE")?,S("profile"))?),
(S("command"),D(154.0)),
(S("length"),D(9.0)),
(S("args"),c.list(&[v_profile_38.get()])),
(S("attempts"),D(2.0))]))
}
// callback @ 74
fn v_callback_39(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_profile_40=Cell::new(U);
store(&v_profile_40,arg(args,0));
Ok(c.obj(&[(S("target"),c.get(c.load("m_drivers_wlmouse_hid",super::m_drivers_wlmouse_hid::init,"TARGET")?,S("mouse"))?),
(S("page"),c.get(c.load("m_drivers_wlmouse_hid",super::m_drivers_wlmouse_hid::init,"PAGE")?,S("lighting"))?),
(S("command"),D(129.0)),
(S("length"),D(19.0)),
(S("args"),c.list(&[v_profile_40.get()])),
(S("attempts"),D(2.0))]))
}
// callback @ 75
fn v_callback_41(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_profile_42=Cell::new(U);
store(&v_profile_42,arg(args,0));
Ok(c.obj(&[(S("target"),c.get(c.load("m_drivers_wlmouse_hid",super::m_drivers_wlmouse_hid::init,"TARGET")?,S("mouse"))?),
(S("page"),c.get(c.load("m_drivers_wlmouse_hid",super::m_drivers_wlmouse_hid::init,"PAGE")?,S("buttons"))?),
(S("command"),D(129.0)),
(S("length"),D(2.0)),
(S("args"),c.list(&[v_profile_42.get()]))]))
}
// callback @ 76
fn v_callback_43(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_profile_44=Cell::new(U);
let v_buttonId_45=Cell::new(U);
store(&v_profile_44,arg(args,0));
store(&v_buttonId_45,arg(args,1));
Ok(c.obj(&[(S("target"),c.get(c.load("m_drivers_wlmouse_hid",super::m_drivers_wlmouse_hid::init,"TARGET")?,S("mouse"))?),
(S("page"),c.get(c.load("m_drivers_wlmouse_hid",super::m_drivers_wlmouse_hid::init,"PAGE")?,S("buttons"))?),
(S("command"),D(128.0)),
(S("length"),D(15.0)),
(S("args"),c.list(&[v_profile_44.get(),v_buttonId_45.get(),D(0.0),D(255.0),D(10.0)])),
(S("attempts"),D(2.0))]))
}
// WLMouseHidClient_constructor @ 141
fn v_WLMouseHidClient_constructor_46(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_47=Cell::new(U);
store(&v_device_47,arg(args,0));
{

let _={let obj=this;let key=S("device");c.set(obj,key,v_device_47.get())?};
}
Ok(U)
}
// callback @ 148
fn v_callback_51(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_collection_52=Cell::new(U);
store(&v_collection_52,arg(args,0));
Ok(c.method(this,S("hasConfigReport"),&[v_collection_52.get()])?)
}
// WLMouseHidClient_isSupported @ 144
fn v_WLMouseHidClient_isSupported_48(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_49=Cell::new(U);
store(&v_device_49,arg(args,0));
{
let v_hasConfig_50=Cell::new(U);
if c.truth({let left=B(!c.eq(c.get(v_device_49.get(),S("vendorId"))?,c.load("m_wlmouse_index",super::m_wlmouse_index::init,"WLMOUSE_VENDOR_ID")?));if !c.truth(left){c.method(c.load("m_drivers_wlmouse_hid",super::m_drivers_wlmouse_hid::init,"DESKTOP_SOFTWARE_ONLY_PRODUCTS")?,S("has"),&[c.get(v_device_49.get(),S("productId"))?])?}else{left}}){{

return Ok(B(false));
}}
store(&v_hasConfig_50,c.method(c.get(v_device_49.get(),S("collections"))?,S("some"),&[c.func(v_callback_51,false,Some(this),&[])])?);
if c.truth(B(!c.truth(v_hasConfig_50.get()))){return Ok(B(false));}
if c.truth({let left=c.method(this,S("hasFeatureReportSize"),&[v_device_49.get(),c.load("m_drivers_wlmouse_hid",super::m_drivers_wlmouse_hid::init,"LCD_REPORT_LENGTH")?])?;if c.truth(left){B(!c.truth(c.method(this,S("hasFeatureReportSize"),&[v_device_49.get(),c.load("m_compx_codec",super::m_compx_codec::init,"COMPX_PACKET_LENGTH")?])?))}else{left}}){{

return Ok(B(false));
}}
return Ok(B(true));
}
Ok(U)
}
// callback @ 160
fn v_callback_55(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_report_56=Cell::new(U);
store(&v_report_56,arg(args,0));
Ok(B(c.eq(c.get(v_report_56.get(),S("reportId"))?,c.load("m_compx_codec",super::m_compx_codec::init,"COMPX_REPORT_ID")?)))
}
// callback @ 161
fn v_callback_57(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_child_58=Cell::new(U);
store(&v_child_58,arg(args,0));
Ok(c.method(this,S("hasConfigReport"),&[v_child_58.get()])?)
}
// WLMouseHidClient_hasConfigReport @ 159
fn v_WLMouseHidClient_hasConfigReport_53(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_collection_54=Cell::new(U);
store(&v_collection_54,arg(args,0));
{

return Ok({let left=c.method(c.get(v_collection_54.get(),S("featureReports"))?,S("some"),&[c.func(v_callback_55,false,Some(this),&[])])?;if !c.truth(left){c.method(c.get(v_collection_54.get(),S("children"))?,S("some"),&[c.func(v_callback_57,false,Some(this),&[])])?}else{left}});
}
Ok(U)
}
// WLMouseHidClient_featureReportByteSize @ 163
fn v_WLMouseHidClient_featureReportByteSize_59(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_report_60=Cell::new(U);
store(&v_report_60,arg(args,0));
{
let v_bits_61=Cell::new(U);
if c.truth(B(!c.truth('v_opt_62: {c.get({let optional=c.get(v_report_60.get(),S("items"))?;if optional.nil(){break 'v_opt_62 U;}optional},S("length"))?}))){return Ok(D(0.0));}
store(&v_bits_61,D(0.0));
{'v_loop_63: for elem in c.items(c.get(v_report_60.get(),S("items"))?)?{c.step()?;let v_item_64=Cell::new(U);store(&v_item_64,elem);'v_loop_63_next: {{

let _={let old=v_bits_61.get();let new=c.add(old,D(c.num({let left=c.get(v_item_64.get(),S("reportSize"))?;if !c.truth(left){D(0.0)}else{left}})*c.num({let left=c.get(v_item_64.get(),S("reportCount"))?;if !c.truth(left){D(0.0)}else{left}})));store(&v_bits_61,new);new};
}}}}
return Ok(c.method(c.global("Math"),S("ceil"),&[D(c.num(v_bits_61.get())/c.num(D(8.0)))])?);
}
Ok(U)
}
// callback @ 179
fn v_callback_74(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_byteLength_67=caps[0];
let v_item_75=Cell::new(U);
store(&v_item_75,arg(args,0));
Ok(B(c.eq(c.get(v_item_75.get(),S("reportCount"))?,c.val(v_byteLength_67))))
}
// callback @ 182
fn v_callback_76(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_checkCollection_68=caps[0];
let v_child_77=Cell::new(U);
store(&v_child_77,arg(args,0));
Ok(c.call(c.val(v_checkCollection_68),U,&[v_child_77.get()])?)
}
// callback @ 173
fn v_callback_69(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_byteLength_67=caps[0];
let v_checkCollection_68=caps[1];
let v_collection_70=Cell::new(U);
store(&v_collection_70,arg(args,0));
{

{'v_loop_71: for elem in c.items({let left=c.get(v_collection_70.get(),S("featureReports"))?;if left.nil(){c.list(&[])}else{left}})?{c.step()?;let v_report_72=Cell::new(U);store(&v_report_72,elem);'v_loop_71_next: {{

if c.truth(B(!c.eq(c.get(v_report_72.get(),S("reportId"))?,c.load("m_compx_codec",super::m_compx_codec::init,"COMPX_REPORT_ID")?))){break 'v_loop_71_next;}
if c.truth(B(c.eq(c.method(this,S("featureReportByteSize"),&[v_report_72.get()])?,c.val(v_byteLength_67)))){return Ok(B(true));}
if c.truth('v_opt_73: {{let recv=c.get(v_report_72.get(),S("items"))?;if recv.nil(){break 'v_opt_73 U;}c.method(recv,S("some"),&[c.func(v_callback_74,false,Some(this),&[v_byteLength_67])])?}}){return Ok(B(true));}
}}}}
return Ok(c.method({let left=c.get(v_collection_70.get(),S("children"))?;if left.nil(){c.list(&[])}else{left}},S("some"),&[c.func(v_callback_76,false,Some(this),&[v_checkCollection_68])])?);
}
Ok(U)
}
// callback @ 184
fn v_callback_78(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_checkCollection_68=caps[0];
let v_collection_79=Cell::new(U);
store(&v_collection_79,arg(args,0));
Ok(c.call(c.val(v_checkCollection_68),U,&[v_collection_79.get()])?)
}
// WLMouseHidClient_hasFeatureReportSize @ 172
fn v_WLMouseHidClient_hasFeatureReportSize_65(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_66=Cell::new(U);
let v_byteLength_67=c.slot(U);
store(&v_device_66,arg(args,0));
c.assign(v_byteLength_67,arg(args,1));
{
let v_checkCollection_68=c.slot(U);
c.assign(v_checkCollection_68,c.func(v_callback_69,false,Some(this),&[v_byteLength_67,v_checkCollection_68]));
return Ok(c.method({let left=c.get(v_device_66.get(),S("collections"))?;if left.nil(){c.list(&[])}else{left}},S("some"),&[c.func(v_callback_78,false,Some(this),&[v_checkCollection_68])])?);
}
Ok(U)
}
// WLMouseHidClient_open @ 186
fn v_WLMouseHidClient_open_80(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

if c.truth(B(!c.truth(c.get(c.get(this,S("device"))?,S("opened"))?))){let _=c.wait(c.method(c.get(this,S("device"))?,S("open"),&[])?)?;}
}
Ok(U)
}
// WLMouseHidClient_close @ 190
fn v_WLMouseHidClient_close_81(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

let _=c.method(c.get(this,S("staticReads"))?,S("clear"),&[])?;
let _={let obj=this;let key=S("lastStatus");c.set(obj,key,Null)?};
if c.truth({let left=c.get(this,S("notifier"))?;if c.truth(left){c.get(this,S("notifyListener"))?}else{left}}){{

let _=c.method(c.get(this,S("notifier"))?,S("removeEventListener"),&[S("inputreport"),c.get(this,S("notifyListener"))?])?;
if c.truth(c.get(c.get(this,S("notifier"))?,S("opened"))?){let _=c.wait(c.method(c.get(this,S("notifier"))?,S("close"),&[])?)?;}
}}
let _={let obj=this;let key=S("notifier");c.set(obj,key,Null)?};
let _={let obj=this;let key=S("notifyListener");c.set(obj,key,Null)?};
if c.truth(c.get(this,S("lcdDevice"))?){{

if c.truth({let left=B(!c.eq(c.get(this,S("lcdDevice"))?,c.get(this,S("device"))?));if c.truth(left){c.get(c.get(this,S("lcdDevice"))?,S("opened"))?}else{left}}){let _=c.wait(c.method(c.get(this,S("lcdDevice"))?,S("close"),&[])?)?;}
let _={let obj=this;let key=S("lcdDevice");c.set(obj,key,Null)?};
}}
let _={let obj=this;let key=S("lcd512Probed");c.set(obj,key,B(false))?};
if c.truth(c.get(c.get(this,S("device"))?,S("opened"))?){let _=c.wait(c.method(c.get(this,S("device"))?,S("close"),&[])?)?;}
}
Ok(U)
}
// callback @ 216
fn v_callback_92(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_report_93=Cell::new(U);
store(&v_report_93,arg(args,0));
Ok(B(c.eq(c.get(v_report_93.get(),S("reportId"))?,c.load("m_drivers_wlmouse_hid",super::m_drivers_wlmouse_hid::init,"NOTIFY_REPORT_ID")?)))
}
// callback @ 216
fn v_callback_90(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_collection_91=Cell::new(U);
store(&v_collection_91,arg(args,0));
Ok(c.method(c.get(v_collection_91.get(),S("inputReports"))?,S("some"),&[c.func(v_callback_92,false,Some(this),&[])])?)
}
// callback @ 213
fn v_callback_88(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_candidate_89=Cell::new(U);
store(&v_candidate_89,arg(args,0));
Ok({let left={let left={let left=B(!c.eq(v_candidate_89.get(),c.get(this,S("device"))?));if c.truth(left){B(c.eq(c.get(v_candidate_89.get(),S("vendorId"))?,c.get(c.get(this,S("device"))?,S("vendorId"))?))}else{left}};if c.truth(left){B(c.eq(c.get(v_candidate_89.get(),S("productId"))?,c.get(c.get(this,S("device"))?,S("productId"))?))}else{left}};if c.truth(left){c.method(c.get(v_candidate_89.get(),S("collections"))?,S("some"),&[c.func(v_callback_90,false,Some(this),&[])])?}else{left}})
}
// callback @ 227
fn v_callback_96(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_timer_86=caps[0];
let v_onChange_83=caps[1];


{

let _={c.assign(v_timer_86,Null)};
let _=c.call(c.val(v_onChange_83),U,&[])?;
}
Ok(U)
}
// callback @ 222
fn v_callback_94(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_timer_86=caps[0];
let v_onChange_83=caps[1];
let v_event_95=Cell::new(U);
store(&v_event_95,arg(args,0));
{

if c.truth({let left=B(!c.eq(c.get(v_event_95.get(),S("reportId"))?,c.load("m_drivers_wlmouse_hid",super::m_drivers_wlmouse_hid::init,"NOTIFY_REPORT_ID")?));if !c.truth(left){B(!c.truth(c.method(c.load("m_drivers_wlmouse_hid",super::m_drivers_wlmouse_hid::init,"NOTIFY_KINDS")?,S("has"),&[c.method(c.get(v_event_95.get(),S("data"))?,S("getUint8"),&[D(0.0)])?])?))}else{left}}){return Ok(U);}
if c.truth(B(!c.eq(c.val(v_timer_86),Null))){let _=c.method(c.global("window"),S("clearTimeout"),&[c.val(v_timer_86)])?;}
let _={c.assign(v_timer_86,c.method(c.global("window"),S("setTimeout"),&[c.func(v_callback_96,false,Some(this),&[v_timer_86,v_onChange_83]),c.load("m_drivers_wlmouse_hid",super::m_drivers_wlmouse_hid::init,"NOTIFY_DEBOUNCE_MS")?])?)};
}
Ok(U)
}
// WLMouseHidClient_startNotifications @ 209
fn v_WLMouseHidClient_startNotifications_82(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_onChange_83=c.slot(U);
c.assign(v_onChange_83,arg(args,0));
{
let v_devices_84=Cell::new(U);
let v_sibling_85=Cell::new(U);
let v_timer_86=c.slot(U);
if c.truth(c.get(this,S("notifier"))?){return Ok(B(true));}
store(&v_devices_84,{let left=c.wait('v_opt_87: {{let recv=c.get(c.global("navigator"),S("hid"))?;if recv.nil(){break 'v_opt_87 U;}c.method(recv,S("getDevices"),&[])?}})?;if left.nil(){c.list(&[])}else{left}});
store(&v_sibling_85,c.method(v_devices_84.get(),S("find"),&[c.func(v_callback_88,false,Some(this),&[])])?);
if c.truth(B(!c.truth(v_sibling_85.get()))){return Ok(B(false));}
if c.truth(B(!c.truth(c.get(v_sibling_85.get(),S("opened"))?))){let _=c.wait(c.method(v_sibling_85.get(),S("open"),&[])?)?;}
c.assign(v_timer_86,Null);
let _={let obj=this;let key=S("notifyListener");c.set(obj,key,c.func(v_callback_94,false,Some(this),&[v_timer_86,v_onChange_83]))?};
let _=c.method(v_sibling_85.get(),S("addEventListener"),&[S("inputreport"),c.get(this,S("notifyListener"))?])?;
let _={let obj=this;let key=S("notifier");c.set(obj,key,v_sibling_85.get())?};
return Ok(B(true));
}
Ok(U)
}
// callback @ 242
fn v_callback_102(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_key_98=caps[0];


Ok(c.method(c.get(this,S("staticReads"))?,S("delete"),&[c.val(v_key_98)])?)
}
// WLMouseHidClient_once @ 236
fn v_WLMouseHidClient_once_97(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_key_98=c.slot(U);
let v_read_99=Cell::new(U);
c.assign(v_key_98,arg(args,0));
store(&v_read_99,arg(args,1));
{
let v_pending_100=Cell::new(U);
let v_started_101=Cell::new(U);
store(&v_pending_100,c.method(c.get(this,S("staticReads"))?,S("get"),&[c.val(v_key_98)])?);
if c.truth(v_pending_100.get()){return Ok(v_pending_100.get());}
store(&v_started_101,c.call(v_read_99.get(),U,&[])?);
let _=c.method(c.get(this,S("staticReads"))?,S("set"),&[c.val(v_key_98),v_started_101.get()])?;
let _=c.method(v_started_101.get(),S("catch"),&[c.func(v_callback_102,false,Some(this),&[v_key_98])])?;
return Ok(v_started_101.get());
}
Ok(U)
}
// WLMouseHidClient_isBeastXV2 @ 245
fn v_WLMouseHidClient_isBeastXV2_103(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.method(c.load("m_wlmouse_beast_x_v2",super::m_wlmouse_beast_x_v2::init,"WLMOUSE_BEAST_X_V2_PIDS")?,S("has"),&[{let left=c.get(this,S("pairedProductId"))?;if left.nil(){c.get(c.get(this,S("device"))?,S("productId"))?}else{left}}])?);
}
Ok(U)
}
// WLMouseHidClient_dpiLimits @ 248
fn v_WLMouseHidClient_dpiLimits_104(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

if c.truth(c.method(this,S("isBeastXV2"),&[])?){{

return Ok(c.obj(&[(S("min"),c.load("m_wlmouse_beast_x_v2",super::m_wlmouse_beast_x_v2::init,"WLMOUSE_BEAST_X_V2_DPI_MIN")?),
(S("max"),c.load("m_wlmouse_beast_x_v2",super::m_wlmouse_beast_x_v2::init,"WLMOUSE_BEAST_X_V2_DPI_MAX")?),
(S("step"),c.load("m_wlmouse_beast_x_v2",super::m_wlmouse_beast_x_v2::init,"WLMOUSE_BEAST_X_V2_DPI_STEP")?)]));
}}
return Ok(c.obj(&[(S("min"),c.load("m_drivers_wlmouse_hid",super::m_drivers_wlmouse_hid::init,"DPI_STEP")?),
(S("max"),c.load("m_drivers_wlmouse_hid",super::m_drivers_wlmouse_hid::init,"DPI_MAX")?),
(S("step"),c.load("m_drivers_wlmouse_hid",super::m_drivers_wlmouse_hid::init,"DPI_STEP")?)]));
}
Ok(U)
}
// WLMouseHidClient_displayName @ 254
fn v_WLMouseHidClient_displayName_105(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_known_106=Cell::new(U);
store(&v_known_106,c.method(c.load("m_drivers_vendors",super::m_drivers_vendors::init,"WLMOUSE_PRODUCTS")?,S("get"),&[{let left=c.get(this,S("pairedProductId"))?;if left.nil(){c.get(c.get(this,S("device"))?,S("productId"))?}else{left}}])?);
if c.truth(B(!c.truth(v_known_106.get()))){return Ok({let left=c.get(c.get(this,S("device"))?,S("productName"))?;if !c.truth(left){S("WLmouse")}else{left}});}
return Ok({if c.truth(c.method(c.get(v_known_106.get(),S("name"))?,S("startsWith"),&[S("WLmouse")])?){c.get(v_known_106.get(),S("name"))?}else{c.concat(&[S("WLmouse "),c.get(v_known_106.get(),S("name"))?,S("")])}});
}
Ok(U)
}
// WLMouseHidClient_getSleepOptions @ 261
fn v_WLMouseHidClient_getSleepOptions_107(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.load("m_drivers_wlmouse_hid",super::m_drivers_wlmouse_hid::init,"SLEEP_SECONDS")?);
}
Ok(U)
}
// WLMouseHidClient_getDebounceMaxMs @ 264
fn v_WLMouseHidClient_getDebounceMaxMs_108(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.load("m_drivers_wlmouse_hid",super::m_drivers_wlmouse_hid::init,"DEBOUNCE_MAX_MS")?);
}
Ok(U)
}
// WLMouseHidClient_maxPollingRateHz @ 267
fn v_WLMouseHidClient_maxPollingRateHz_109(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_known_110=Cell::new(U);
let v_marker_111=Cell::new(U);
store(&v_known_110,c.method(c.load("m_drivers_vendors",super::m_drivers_vendors::init,"WLMOUSE_MAX_POLLING_HZ")?,S("get"),&[c.get(c.get(this,S("device"))?,S("productId"))?])?);
if c.truth(B(!c.eq(v_known_110.get(),U))){return Ok(v_known_110.get());}
store(&v_marker_111,c.method(c.pattern("(\\d+)\\s*K\\b","i"),S("exec"),&[{let left=c.get(c.get(this,S("device"))?,S("productName"))?;if !c.truth(left){S("")}else{left}}])?);
return Ok({if c.truth(v_marker_111.get()){D(c.num(c.call(c.global("Number"),U,&[c.get(v_marker_111.get(),D(1.0))?])?)*c.num(D(1000.0)))}else{Null}});
}
Ok(U)
}
// callback @ 275
fn v_callback_115(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_left_116=Cell::new(U);
let v_right_117=Cell::new(U);
store(&v_left_116,arg(args,0));
store(&v_right_117,arg(args,1));
Ok(D(c.num(v_left_116.get())-c.num(v_right_117.get())))
}
// callback @ 275
fn v_callback_119(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_hertz_120=Cell::new(U);
let v_v_121=arg(args,0);store(&v_hertz_120,c.get(v_v_121,D(1.0))?);
Ok(v_hertz_120.get())
}
// callback @ 277
fn v_callback_122(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_max_114=caps[0];
let v_rate_123=Cell::new(U);
store(&v_rate_123,arg(args,0));
Ok(B(c.cmp(v_rate_123.get(),c.val(v_max_114))<=0.0))
}
// WLMouseHidClient_getSupportedPollingRates @ 274
fn v_WLMouseHidClient_getSupportedPollingRates_112(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_rates_113=Cell::new(U);
let v_max_114=c.slot(U);
store(&v_rates_113,c.method(c.list(&{let mut v_v_118=Vec::new();v_v_118.extend(c.items(c.new_(c.global("Set"),&[c.method(c.load("m_wlmouse_index",super::m_wlmouse_index::init,"WLMOUSE_POLLING_RATES")?,S("map"),&[c.func(v_callback_119,false,Some(this),&[])])?])?)?);v_v_118}),S("sort"),&[c.func(v_callback_115,false,Some(this),&[])])?);
c.assign(v_max_114,c.method(this,S("maxPollingRateHz"),&[])?);
return Ok({if c.truth(B(c.eq(c.val(v_max_114),Null))){v_rates_113.get()}else{c.method(v_rates_113.get(),S("filter"),&[c.func(v_callback_122,false,Some(this),&[v_max_114])])?}});
}
Ok(U)
}
// WLMouseHidClient_getDpiOptions @ 279
fn v_WLMouseHidClient_getDpiOptions_124(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_min_125=Cell::new(U);
let v_max_126=Cell::new(U);
let v_step_127=Cell::new(U);
let v_options_128=Cell::new(U);
let v_v_129=c.method(this,S("dpiLimits"),&[])?;store(&v_min_125,c.get(v_v_129,S("min"))?);store(&v_max_126,c.get(v_v_129,S("max"))?);store(&v_step_127,c.get(v_v_129,S("step"))?);
store(&v_options_128,c.list(&[]));
{let v_dpi_131=Cell::new(U);store(&v_dpi_131,v_min_125.get());'v_loop_130: while c.truth(B(c.cmp(v_dpi_131.get(),v_max_126.get())<=0.0)){c.step()?;'v_loop_130_next: {let _=c.method(v_options_128.get(),S("push"),&[v_dpi_131.get()])?;}let _={let old=v_dpi_131.get();let new=c.add(old,v_step_127.get());store(&v_dpi_131,new);new};}}
return Ok(v_options_128.get());
}
Ok(U)
}
// WLMouseHidClient_isWireless @ 286
fn v_WLMouseHidClient_isWireless_132(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_known_133=Cell::new(U);
store(&v_known_133,c.method(c.load("m_drivers_vendors",super::m_drivers_vendors::init,"WLMOUSE_PRODUCTS")?,S("get"),&[c.get(c.get(this,S("device"))?,S("productId"))?])?);
if c.truth(v_known_133.get()){return Ok(c.get(v_known_133.get(),S("wireless"))?);}
return Ok(c.method(c.pattern("receiver|dongle","i"),S("test"),&[{let left=c.get(c.get(this,S("device"))?,S("productName"))?;if !c.truth(left){S("")}else{left}}])?);
}
Ok(U)
}
// callback @ 297
fn v_callback_169(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(c.method(this,S("request"),&[c.get(c.load("m_drivers_wlmouse_hid",super::m_drivers_wlmouse_hid::init,"READ")?,S("firmware"))?])?)
}
// callback @ 300
fn v_callback_171(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(Null)
}
// callback @ 300
fn v_callback_170(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_wireless_137=caps[0];


Ok({if c.truth(c.val(v_wireless_137)){c.method(c.method(this,S("request"),&[c.get(c.load("m_drivers_wlmouse_hid",super::m_drivers_wlmouse_hid::init,"READ")?,S("dongleFirmware"))?])?,S("catch"),&[c.func(v_callback_171,false,Some(this),&[])])?}else{c.method(c.global("Promise"),S("resolve"),&[Null])?}})
}
// callback @ 301
fn v_callback_173(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(Null)
}
// callback @ 301
fn v_callback_172(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(c.method(c.method(this,S("request"),&[c.get(c.load("m_drivers_wlmouse_hid",super::m_drivers_wlmouse_hid::init,"READ")?,S("serial"))?])?,S("catch"),&[c.func(v_callback_173,false,Some(this),&[])])?)
}
// callback @ 306
fn v_callback_174(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(Null)
}
// callback @ 309
fn v_callback_175(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(Null)
}
// callback @ 310
fn v_callback_176(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(Null)
}
// callback @ 315
fn v_callback_177(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(Null)
}
// callback @ 316
fn v_callback_178(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(Null)
}
// callback @ 317
fn v_callback_179(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(Null)
}
// callback @ 318
fn v_callback_180(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(Null)
}
// callback @ 321
fn v_callback_181(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(Null)
}
// callback @ 322
fn v_callback_182(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(Null)
}
// callback @ 323
fn v_callback_183(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(Null)
}
// callback @ 324
fn v_callback_184(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(Null)
}
// callback @ 331
fn v_callback_185(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_lodMm_160=caps[0];
let v_height_186=Cell::new(U);
store(&v_height_186,arg(args,0));
Ok(B(c.cmp(c.method(c.global("Math"),S("abs"),&[D(c.num(v_height_186.get())-c.num(c.val(v_lodMm_160)))])?,D(0.05))<0.0))
}
// callback @ 338
fn v_callback_195(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(Null)
}
// callback @ 342
fn v_callback_196(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(Null)
}
// callback @ 348
fn v_callback_197(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(Null)
}
// callback @ 349
fn v_callback_198(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(Null)
}
// callback @ 350
fn v_callback_199(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(Null)
}
// callback @ 351
fn v_callback_200(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(Null)
}
// callback @ 352
fn v_callback_201(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(U)
}
// callback @ 386
fn v_callback_204(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_entry_205=Cell::new(U);
store(&v_entry_205,arg(args,0));
Ok(c.get(v_entry_205.get(),S("x"))?)
}
// callback @ 387
fn v_callback_206(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_entry_207=Cell::new(U);
store(&v_entry_207,arg(args,0));
Ok(c.get(v_entry_207.get(),S("y"))?)
}
// WLMouseHidClient_readStatus @ 292
fn v_WLMouseHidClient_readStatus_134(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_live_135=Cell::new(U);
let v_v_136=arg(args,0);store(&v_live_135,if v_v_136.undef(){B(false)}else{v_v_136});
{
let v_wireless_137=c.slot(U);
let v_firmware_138=Cell::new(U);
let v_dongleFirmware_139=Cell::new(U);
let v_serial_140=Cell::new(U);
let v_battery_141=Cell::new(U);
let v_activeProfileReply_142=Cell::new(U);
let v_profile_143=Cell::new(U);
let v_sleepTimeout_144=Cell::new(U);
let v_debounce_145=Cell::new(U);
let v_stages_146=Cell::new(U);
let v_activeStage_147=Cell::new(U);
let v_pollingRate_148=Cell::new(U);
let v_liftOffDistance_149=Cell::new(U);
let v_separateAxes_150=Cell::new(U);
let v_angleSnapping_151=Cell::new(U);
let v_motionSync_152=Cell::new(U);
let v_rippleControl_153=Cell::new(U);
let v_hyperMode_154=Cell::new(U);
let v_turboMode_155=Cell::new(U);
let v_angleTuning_156=Cell::new(U);
let v_buttonCombination_157=Cell::new(U);
let v_beastXV2_158=Cell::new(U);
let v_limits_159=Cell::new(U);
let v_lodMm_160=c.slot(U);
let v_lodMode_161=Cell::new(U);
let v_lodIndex_162=Cell::new(U);
let v_dpiStageColors_163=Cell::new(U);
let v_profileCount_164=Cell::new(U);
let v_profileNames_165=Cell::new(U);
let v_buttonMappings_166=Cell::new(U);
let v_wlmouseExt_167=Cell::new(U);
let v_stage_168=Cell::new(U);
let _=c.wait(c.method(this,S("open"),&[])?)?;
if c.truth({let left=v_live_135.get();if c.truth(left){c.get(this,S("lastStatus"))?}else{left}}){return Ok(c.wait(c.method(this,S("readLiveStatus"),&[c.get(this,S("lastStatus"))?])?)?);}
c.assign(v_wireless_137,c.method(this,S("isWireless"),&[])?);
store(&v_firmware_138,c.wait(c.method(this,S("once"),&[S("firmware"),c.func(v_callback_169,false,Some(this),&[])])?)?);
if c.truth(B(!c.truth(v_firmware_138.get()))){return Err(c.new_(c.global("Error"),&[S("The mouse did not report a firmware version.")])?);}
store(&v_dongleFirmware_139,c.wait(c.method(this,S("once"),&[S("dongleFirmware"),c.func(v_callback_170,false,Some(this),&[v_wireless_137])])?)?);
store(&v_serial_140,c.wait(c.method(this,S("once"),&[S("serial"),c.func(v_callback_172,false,Some(this),&[])])?)?);
store(&v_battery_141,c.wait(c.method(this,S("request"),&[c.get(c.load("m_drivers_wlmouse_hid",super::m_drivers_wlmouse_hid::init,"READ")?,S("battery"))?])?)?);
store(&v_activeProfileReply_142,c.wait(c.method(c.method(this,S("request"),&[c.get(c.load("m_drivers_wlmouse_hid",super::m_drivers_wlmouse_hid::init,"READ")?,S("activeProfile"))?])?,S("catch"),&[c.func(v_callback_174,false,Some(this),&[])])?)?);
store(&v_profile_143,{if c.truth(v_activeProfileReply_142.get()){c.method(c.global("Math"),S("max"),&[D(1.0),c.get(v_activeProfileReply_142.get(),D(0.0))?])?}else{D(1.0)}});
let _={let obj=this;let key=S("activeProfile");c.set(obj,key,v_profile_143.get())?};
store(&v_sleepTimeout_144,c.wait(c.method(c.method(this,S("request"),&[c.method(c.load("m_drivers_wlmouse_hid",super::m_drivers_wlmouse_hid::init,"PROFILE_READ")?,S("sleepTimeout"),&[v_profile_143.get()])?])?,S("catch"),&[c.func(v_callback_175,false,Some(this),&[])])?)?);
store(&v_debounce_145,c.wait(c.method(c.method(this,S("request"),&[c.method(c.load("m_drivers_wlmouse_hid",super::m_drivers_wlmouse_hid::init,"PROFILE_READ")?,S("debounce"),&[v_profile_143.get()])?])?,S("catch"),&[c.func(v_callback_176,false,Some(this),&[])])?)?);
store(&v_stages_146,c.method(this,S("decodeDpiStages"),&[c.wait(c.method(this,S("request"),&[c.method(c.load("m_drivers_wlmouse_hid",super::m_drivers_wlmouse_hid::init,"PROFILE_READ")?,S("dpiStages"),&[v_profile_143.get()])?])?)?])?);
store(&v_activeStage_147,c.method(this,S("stageIndex"),&[c.get(c.wait(c.method(this,S("request"),&[c.method(c.load("m_drivers_wlmouse_hid",super::m_drivers_wlmouse_hid::init,"PROFILE_READ")?,S("activeStage"),&[v_profile_143.get()])?])?)?,D(1.0))?,c.get(v_stages_146.get(),S("length"))?])?);
store(&v_pollingRate_148,c.wait(c.method(this,S("request"),&[c.method(c.load("m_drivers_wlmouse_hid",super::m_drivers_wlmouse_hid::init,"PROFILE_READ")?,S("pollingRate"),&[v_profile_143.get()])?])?)?);
store(&v_liftOffDistance_149,c.wait(c.method(this,S("request"),&[c.method(c.load("m_drivers_wlmouse_hid",super::m_drivers_wlmouse_hid::init,"PROFILE_READ")?,S("liftOffDistance"),&[v_profile_143.get()])?])?)?);
store(&v_separateAxes_150,c.wait(c.method(c.method(this,S("request"),&[c.method(c.load("m_drivers_wlmouse_hid",super::m_drivers_wlmouse_hid::init,"PROFILE_READ")?,S("separateAxes"),&[v_profile_143.get()])?])?,S("catch"),&[c.func(v_callback_177,false,Some(this),&[])])?)?);
store(&v_angleSnapping_151,c.wait(c.method(c.method(this,S("request"),&[c.method(c.load("m_drivers_wlmouse_hid",super::m_drivers_wlmouse_hid::init,"PROFILE_READ")?,S("angleSnapping"),&[v_profile_143.get()])?])?,S("catch"),&[c.func(v_callback_178,false,Some(this),&[])])?)?);
store(&v_motionSync_152,c.wait(c.method(c.method(this,S("request"),&[c.method(c.load("m_drivers_wlmouse_hid",super::m_drivers_wlmouse_hid::init,"PROFILE_READ")?,S("motionSync"),&[v_profile_143.get()])?])?,S("catch"),&[c.func(v_callback_179,false,Some(this),&[])])?)?);
store(&v_rippleControl_153,c.wait(c.method(c.method(this,S("request"),&[c.method(c.load("m_drivers_wlmouse_hid",super::m_drivers_wlmouse_hid::init,"PROFILE_READ")?,S("rippleControl"),&[v_profile_143.get()])?])?,S("catch"),&[c.func(v_callback_180,false,Some(this),&[])])?)?);
store(&v_hyperMode_154,c.wait(c.method(c.method(this,S("request"),&[c.method(c.load("m_drivers_wlmouse_hid",super::m_drivers_wlmouse_hid::init,"PROFILE_READ")?,S("hyperMode"),&[v_profile_143.get()])?])?,S("catch"),&[c.func(v_callback_181,false,Some(this),&[])])?)?);
store(&v_turboMode_155,c.wait(c.method(c.method(this,S("request"),&[c.method(c.load("m_drivers_wlmouse_hid",super::m_drivers_wlmouse_hid::init,"PROFILE_READ")?,S("turboMode"),&[v_profile_143.get()])?])?,S("catch"),&[c.func(v_callback_182,false,Some(this),&[])])?)?);
store(&v_angleTuning_156,c.wait(c.method(c.method(this,S("request"),&[c.method(c.load("m_drivers_wlmouse_hid",super::m_drivers_wlmouse_hid::init,"PROFILE_READ")?,S("angleTuning"),&[v_profile_143.get()])?])?,S("catch"),&[c.func(v_callback_183,false,Some(this),&[])])?)?);
store(&v_buttonCombination_157,c.wait(c.method(c.method(this,S("request"),&[c.method(c.load("m_drivers_wlmouse_hid",super::m_drivers_wlmouse_hid::init,"PROFILE_READ")?,S("buttonCombination"),&[v_profile_143.get()])?])?,S("catch"),&[c.func(v_callback_184,false,Some(this),&[])])?)?);
if c.truth(c.val(v_wireless_137)){let _=c.wait(c.method(this,S("readPairedProduct"),&[])?)?;}
store(&v_beastXV2_158,c.method(this,S("isBeastXV2"),&[])?);
store(&v_limits_159,c.method(this,S("dpiLimits"),&[])?);
c.assign(v_lodMm_160,c.call(c.load("m_wlmouse_beast_x_v2",super::m_wlmouse_beast_x_v2::init,"wlmouseDecodeLodMm")?,U,&[c.get(v_liftOffDistance_149.get(),D(1.0))?])?);
store(&v_lodMode_161,{if c.truth(v_beastXV2_158.get()){c.call(c.load("m_wlmouse_beast_x_v2",super::m_wlmouse_beast_x_v2::init,"wlmouseDecodeLodMode")?,U,&[c.get(v_liftOffDistance_149.get(),D(2.0))?])?}else{Null}});
store(&v_lodIndex_162,{if c.truth(B(c.eq(c.val(v_lodMm_160),Null))){D(-c.num(D(1.0)))}else{c.method(c.load("m_wlmouse_beast_x_v2",super::m_wlmouse_beast_x_v2::init,"WLMOUSE_LOD_HEIGHTS_MM")?,S("findIndex"),&[c.func(v_callback_185,false,Some(this),&[v_lodMm_160])])?}});
store(&v_dpiStageColors_163,U);
store(&v_profileCount_164,U);
store(&v_profileNames_165,U);
store(&v_buttonMappings_166,U);
store(&v_wlmouseExt_167,U);
if c.truth(v_beastXV2_158.get()){{
let v_colorReply_187=Cell::new(U);
let v_decodedColors_188=Cell::new(U);
let v_profileListReply_189=Cell::new(U);
let v_count_190=Cell::new(U);
let v_bhopReply_191=Cell::new(U);
let v_sensorPosReply_192=Cell::new(U);
let v_dynamicDpiReply_193=Cell::new(U);
let v_dongleScreen_194=Cell::new(U);
store(&v_colorReply_187,c.wait(c.method(c.method(this,S("request"),&[c.method(c.load("m_drivers_wlmouse_hid",super::m_drivers_wlmouse_hid::init,"PROFILE_READ")?,S("dpiStageColors"),&[v_profile_143.get()])?])?,S("catch"),&[c.func(v_callback_195,false,Some(this),&[])])?)?);
store(&v_decodedColors_188,c.call(c.load("m_wlmouse_beast_x_v2",super::m_wlmouse_beast_x_v2::init,"wlmouseDecodeDpiColors")?,U,&[v_colorReply_187.get(),c.load("m_drivers_wlmouse_hid",super::m_drivers_wlmouse_hid::init,"DPI_STAGE_MAX")?])?);
if c.truth(v_decodedColors_188.get()){let _={store(&v_dpiStageColors_163,c.method(v_decodedColors_188.get(),S("slice"),&[D(0.0),c.get(v_stages_146.get(),S("length"))?])?)};}
store(&v_profileListReply_189,c.wait(c.method(c.method(this,S("request"),&[c.get(c.load("m_drivers_wlmouse_hid",super::m_drivers_wlmouse_hid::init,"READ")?,S("profileList"))?])?,S("catch"),&[c.func(v_callback_196,false,Some(this),&[])])?)?);
store(&v_count_190,{if c.truth({let left={let left=v_profileListReply_189.get();if c.truth(left){B(c.cmp(c.get(v_profileListReply_189.get(),D(0.0))?,D(1.0))>=0.0)}else{left}};if c.truth(left){B(c.cmp(c.get(v_profileListReply_189.get(),D(0.0))?,D(8.0))<=0.0)}else{left}}){c.get(v_profileListReply_189.get(),D(0.0))?}else{c.load("m_wlmouse_beast_x_v2",super::m_wlmouse_beast_x_v2::init,"WLMOUSE_BEAST_X_V2_PROFILE_COUNT")?}});
let _={store(&v_profileCount_164,v_count_190.get())};
let _={store(&v_profileNames_165,c.wait(c.method(this,S("readProfileNames"),&[v_count_190.get()])?)?)};
store(&v_bhopReply_191,c.wait(c.method(c.method(this,S("request"),&[c.method(c.load("m_drivers_wlmouse_hid",super::m_drivers_wlmouse_hid::init,"PROFILE_READ")?,S("bhopWheel"),&[v_profile_143.get()])?])?,S("catch"),&[c.func(v_callback_197,false,Some(this),&[])])?)?);
store(&v_sensorPosReply_192,c.wait(c.method(c.method(this,S("request"),&[c.method(c.load("m_drivers_wlmouse_hid",super::m_drivers_wlmouse_hid::init,"PROFILE_READ")?,S("sensorPosition"),&[v_profile_143.get()])?])?,S("catch"),&[c.func(v_callback_198,false,Some(this),&[])])?)?);
store(&v_dynamicDpiReply_193,c.wait(c.method(c.method(this,S("request"),&[c.method(c.load("m_drivers_wlmouse_hid",super::m_drivers_wlmouse_hid::init,"PROFILE_READ")?,S("dynamicDpi"),&[v_profile_143.get()])?])?,S("catch"),&[c.func(v_callback_199,false,Some(this),&[])])?)?);
store(&v_dongleScreen_194,{if c.truth(c.val(v_wireless_137)){c.wait(c.method(c.method(this,S("readDongleScreen"),&[])?,S("catch"),&[c.func(v_callback_200,false,Some(this),&[])])?)?}else{Null}});
let _={store(&v_buttonMappings_166,c.wait(c.method(c.method(this,S("readButtonMappings"),&[v_profile_143.get()])?,S("catch"),&[c.func(v_callback_201,false,Some(this),&[])])?)?)};
let _={store(&v_wlmouseExt_167,c.obj(&[(S("lodMode"),v_lodMode_161.get()),
(S("lodMm"),c.val(v_lodMm_160)),
(S("bhopWheel"),c.call(c.load("m_wlmouse_beast_x_v2",super::m_wlmouse_beast_x_v2::init,"wlmouseDecodeBhop")?,U,&[v_bhopReply_191.get()])?),
(S("sensorPosition"),c.call(c.load("m_wlmouse_beast_x_v2",super::m_wlmouse_beast_x_v2::init,"wlmouseDecodeSensorPosition")?,U,&[v_sensorPosReply_192.get()])?),
(S("dynamicDpi"),c.call(c.load("m_wlmouse_beast_x_v2",super::m_wlmouse_beast_x_v2::init,"wlmouseDecodeDynamicDpi")?,U,&[v_dynamicDpiReply_193.get()])?),
(S("dongleScreen"),v_dongleScreen_194.get()),
(S("macroSlots"),c.load("m_wlmouse_beast_x_v2",super::m_wlmouse_beast_x_v2::init,"WLMOUSE_BEAST_X_V2_MACRO_SLOTS")?)]))};
}}
store(&v_stage_168,c.get(v_stages_146.get(),v_activeStage_147.get())?);
if c.truth(B(!c.truth(v_stage_168.get()))){return Err(c.new_(c.global("Error"),&[S("The mouse did not report any DPI stages.")])?);}
return Ok({let obj=this;let key=S("lastStatus");c.set(obj,key,{let v_obj_202=c.obj(&[]);c.set(v_obj_202,S("brand"),S("WLMouse"))?;
c.set(v_obj_202,S("name"),c.method(this,S("displayName"),&[])?)?;
c.set(v_obj_202,S("ui"),{let v_obj_203=c.obj(&[]);c.set(v_obj_203,S("family"),S("wlmouse"))?;
c.set(v_obj_203,S("hideUnsupportedPollingRates"),B(true))?;
c.set(v_obj_203,S("forceShowBattery"),B(true))?;
c.copy(v_obj_203,{if c.truth({let left=v_beastXV2_158.get();if c.truth(left){c.val(v_wireless_137)}else{left}}){c.obj(&[(S("receiverControls"),B(true))])}else{c.obj(&[])}})?;
c.set(v_obj_203,S("dpiStageEditor"),c.obj(&[(S("maxStages"),c.load("m_drivers_wlmouse_hid",super::m_drivers_wlmouse_hid::init,"DPI_STAGE_MAX")?),
(S("countEditable"),B(true)),
(S("minDpi"),c.get(v_limits_159.get(),S("min"))?),
(S("maxDpi"),c.get(v_limits_159.get(),S("max"))?),
(S("stepDpi"),c.get(v_limits_159.get(),S("step"))?)]))?;v_obj_203})?;
c.set(v_obj_202,S("batteryPercent"),{if c.truth(B(c.cmp(c.get(v_battery_141.get(),D(1.0))?,D(100.0))<=0.0)){c.get(v_battery_141.get(),D(1.0))?}else{Null}})?;
c.set(v_obj_202,S("batteryState"),{if c.truth(B(c.eq(c.get(v_battery_141.get(),D(0.0))?,D(1.0)))){S("Charging")}else{S("Discharging")}})?;
c.set(v_obj_202,S("dpi"),c.get(v_stage_168.get(),S("x"))?)?;
c.set(v_obj_202,S("dpiY"),c.get(v_stage_168.get(),S("y"))?)?;
c.set(v_obj_202,S("dpiStages"),c.method(v_stages_146.get(),S("map"),&[c.func(v_callback_204,false,Some(this),&[])])?)?;
c.copy(v_obj_202,{if c.truth(v_beastXV2_158.get()){c.obj(&[(S("dpiStagesY"),c.method(v_stages_146.get(),S("map"),&[c.func(v_callback_206,false,Some(this),&[])])?)])}else{c.obj(&[])}})?;
c.copy(v_obj_202,{if c.truth(v_dpiStageColors_163.get()){c.obj(&[(S("dpiStageColors"),v_dpiStageColors_163.get())])}else{c.obj(&[])}})?;
c.set(v_obj_202,S("activeDpiStage"),v_activeStage_147.get())?;
c.set(v_obj_202,S("supportsSeparateDpiAxes"),{if c.truth(v_separateAxes_150.get()){B(c.eq(c.get(v_separateAxes_150.get(),D(1.0))?,D(1.0)))}else{B(false)}})?;
c.set(v_obj_202,S("pollingRateHz"),c.method(this,S("decodePollingRate"),&[c.get(v_pollingRate_148.get(),D(1.0))?])?)?;
c.set(v_obj_202,S("supportedPollingRates"),c.method(this,S("getSupportedPollingRates"),&[])?)?;
c.set(v_obj_202,S("activeProfile"),{if c.truth(v_activeProfileReply_142.get()){c.get(v_activeProfileReply_142.get(),D(0.0))?}else{Null}})?;
c.copy(v_obj_202,{if c.truth(B(!c.eq(v_profileCount_164.get(),U))){c.obj(&[(S("profileCount"),v_profileCount_164.get())])}else{c.obj(&[])}})?;
c.copy(v_obj_202,{if c.truth(v_profileNames_165.get()){c.obj(&[(S("profileNames"),v_profileNames_165.get())])}else{c.obj(&[])}})?;
c.copy(v_obj_202,{if c.truth(v_buttonMappings_166.get()){c.obj(&[(S("buttonMappings"),v_buttonMappings_166.get()),
(S("buttonOptions"),c.list(&{let mut v_v_208=Vec::new();v_v_208.extend(c.items(c.load("m_wlmouse_beast_x_v2",super::m_wlmouse_beast_x_v2::init,"WLMOUSE_BUTTON_OPTIONS")?)?);v_v_208})),
(S("defaultButtonMappings"),{let v_obj_209=c.obj(&[]);c.copy(v_obj_209,c.load("m_wlmouse_beast_x_v2",super::m_wlmouse_beast_x_v2::init,"WLMOUSE_DEFAULT_BUTTON_MAPPINGS")?)?;v_obj_209})])}else{c.obj(&[])}})?;
c.set(v_obj_202,S("angleSnapping"),{if c.truth(v_angleSnapping_151.get()){B(c.eq(c.get(v_angleSnapping_151.get(),D(1.0))?,D(1.0)))}else{Null}})?;
c.set(v_obj_202,S("motionSync"),{if c.truth(v_motionSync_152.get()){B(c.eq(c.get(v_motionSync_152.get(),D(1.0))?,D(1.0)))}else{Null}})?;
c.set(v_obj_202,S("rippleControl"),{if c.truth(v_rippleControl_153.get()){B(c.eq(c.get(v_rippleControl_153.get(),D(1.0))?,D(1.0)))}else{Null}})?;
c.set(v_obj_202,S("hyperMode"),{if c.truth(v_hyperMode_154.get()){B(c.eq(c.get(v_hyperMode_154.get(),D(1.0))?,D(1.0)))}else{Null}})?;
c.set(v_obj_202,S("turboMode"),{if c.truth(v_turboMode_155.get()){B(c.eq(c.get(v_turboMode_155.get(),D(1.0))?,D(1.0)))}else{Null}})?;
c.set(v_obj_202,S("buttonCombination"),{if c.truth(v_buttonCombination_157.get()){B(c.eq(c.get(v_buttonCombination_157.get(),D(1.0))?,D(1.0)))}else{Null}})?;
c.set(v_obj_202,S("angleTuning"),{if c.truth(v_angleTuning_156.get()){c.method(this,S("decodeAngleTuning"),&[c.get(v_angleTuning_156.get(),D(1.0))?])?}else{Null}})?;
c.set(v_obj_202,S("connectionType"),{if c.truth(c.val(v_wireless_137)){S("Wireless")}else{S("Wired")}})?;
c.set(v_obj_202,S("connectionDetail"),{if c.truth(c.val(v_wireless_137)){S("2.4 GHz receiver")}else{S("Wired USB")}})?;
c.set(v_obj_202,S("unitId"),c.method(this,S("decodeText"),&[v_serial_140.get()])?)?;
c.set(v_obj_202,S("debounceMs"),{if c.truth(v_debounce_145.get()){c.get(v_debounce_145.get(),D(1.0))?}else{Null}})?;
c.set(v_obj_202,S("sleepTimeout"),c.method(this,S("decodeSleepTimeout"),&[v_sleepTimeout_144.get()])?)?;
c.set(v_obj_202,S("liftOffDistance"),c.method(this,S("decodeLiftOffDistance"),&[c.get(v_liftOffDistance_149.get(),D(1.0))?])?)?;
c.copy(v_obj_202,{if c.truth({let left=v_beastXV2_158.get();if c.truth(left){B(c.cmp(v_lodIndex_162.get(),D(0.0))>=0.0)}else{left}}){c.obj(&[(S("liftOffScale"),c.obj(&[(S("value"),v_lodIndex_162.get()),
(S("min"),D(0.0)),
(S("max"),D(c.num(c.get(c.load("m_wlmouse_beast_x_v2",super::m_wlmouse_beast_x_v2::init,"WLMOUSE_LOD_HEIGHTS_MM")?,S("length"))?)-c.num(D(1.0)))),
(S("millimetres"),c.get(c.load("m_wlmouse_beast_x_v2",super::m_wlmouse_beast_x_v2::init,"WLMOUSE_LOD_HEIGHTS_MM")?,v_lodIndex_162.get())?),
(S("minMillimetres"),c.get(c.load("m_wlmouse_beast_x_v2",super::m_wlmouse_beast_x_v2::init,"WLMOUSE_LOD_HEIGHTS_MM")?,D(0.0))?),
(S("maxMillimetres"),c.get(c.load("m_wlmouse_beast_x_v2",super::m_wlmouse_beast_x_v2::init,"WLMOUSE_LOD_HEIGHTS_MM")?,D(c.num(c.get(c.load("m_wlmouse_beast_x_v2",super::m_wlmouse_beast_x_v2::init,"WLMOUSE_LOD_HEIGHTS_MM")?,S("length"))?)-c.num(D(1.0))))?),
(S("millimetresByCode"),c.list(&{let mut v_v_210=Vec::new();v_v_210.extend(c.items(c.load("m_wlmouse_beast_x_v2",super::m_wlmouse_beast_x_v2::init,"WLMOUSE_LOD_HEIGHTS_MM")?)?);v_v_210}))]))])}else{c.obj(&[])}})?;
c.copy(v_obj_202,{if c.truth(v_wlmouseExt_167.get()){c.obj(&[(S("wlmouse"),v_wlmouseExt_167.get())])}else{c.obj(&[])}})?;
c.set(v_obj_202,S("firmware"),{if c.truth(v_dongleFirmware_139.get()){c.list(&[c.method(this,S("decodeFirmware"),&[S("Mouse"),v_firmware_138.get()])?,c.method(this,S("decodeFirmware"),&[S("Dongle"),v_dongleFirmware_139.get()])?])}else{c.list(&[c.method(this,S("decodeFirmware"),&[S("Mouse"),v_firmware_138.get()])?])}})?;v_obj_202})?});
}
Ok(U)
}
// WLMouseHidClient_readLiveStatus @ 431
fn v_WLMouseHidClient_readLiveStatus_211(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_previous_212=Cell::new(U);
store(&v_previous_212,arg(args,0));
{
let v_battery_213=Cell::new(U);
let v_pollingRate_214=Cell::new(U);
store(&v_battery_213,c.wait(c.method(this,S("request"),&[c.get(c.load("m_drivers_wlmouse_hid",super::m_drivers_wlmouse_hid::init,"READ")?,S("battery"))?])?)?);
store(&v_pollingRate_214,c.wait(c.method(this,S("request"),&[c.method(c.load("m_drivers_wlmouse_hid",super::m_drivers_wlmouse_hid::init,"PROFILE_READ")?,S("pollingRate"),&[c.get(this,S("activeProfile"))?])?])?)?);
return Ok({let obj=this;let key=S("lastStatus");c.set(obj,key,{let v_obj_215=c.obj(&[]);c.copy(v_obj_215,v_previous_212.get())?;
c.set(v_obj_215,S("batteryPercent"),{if c.truth(B(c.cmp(c.get(v_battery_213.get(),D(1.0))?,D(100.0))<=0.0)){c.get(v_battery_213.get(),D(1.0))?}else{Null}})?;
c.set(v_obj_215,S("batteryState"),{if c.truth(B(c.eq(c.get(v_battery_213.get(),D(0.0))?,D(1.0)))){S("Charging")}else{S("Discharging")}})?;
c.set(v_obj_215,S("pollingRateHz"),c.method(this,S("decodePollingRate"),&[c.get(v_pollingRate_214.get(),D(1.0))?])?)?;v_obj_215})?});
}
Ok(U)
}
// callback @ 442
fn v_callback_221(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_pollingRateHz_217=caps[0];
let v_hertz_222=Cell::new(U);
let v_v_223=arg(args,0);store(&v_hertz_222,c.get(v_v_223,D(1.0))?);
Ok(B(c.eq(v_hertz_222.get(),c.val(v_pollingRateHz_217))))
}
// WLMouseHidClient_setPollingRate @ 441
fn v_WLMouseHidClient_setPollingRate_216(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_pollingRateHz_217=c.slot(U);
c.assign(v_pollingRateHz_217,arg(args,0));
{
let v_encoded_218=Cell::new(U);
let v_profile_219=Cell::new(U);
let v_confirmed_220=Cell::new(U);
store(&v_encoded_218,c.method(c.load("m_wlmouse_index",super::m_wlmouse_index::init,"WLMOUSE_POLLING_RATES")?,S("find"),&[c.func(v_callback_221,false,Some(this),&[v_pollingRateHz_217])])?);
if c.truth({let left=B(!c.truth(v_encoded_218.get()));if !c.truth(left){B(!c.truth(c.method(c.method(this,S("getSupportedPollingRates"),&[])?,S("includes"),&[c.val(v_pollingRateHz_217)])?))}else{left}}){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("This mouse does not support "),c.val(v_pollingRateHz_217),S(" Hz.")])])?);
}}
store(&v_profile_219,c.wait(c.method(this,S("currentProfile"),&[])?)?);
let _=c.wait(c.method(this,S("write"),&[c.get(c.load("m_drivers_wlmouse_hid",super::m_drivers_wlmouse_hid::init,"PAGE")?,S("profile"))?,c.get(c.load("m_drivers_wlmouse_hid",super::m_drivers_wlmouse_hid::init,"WRITE")?,S("pollingRate"))?,v_profile_219.get(),c.list(&[c.get(v_encoded_218.get(),D(0.0))?])])?)?;
store(&v_confirmed_220,c.method(this,S("decodePollingRate"),&[c.get(c.wait(c.method(this,S("request"),&[c.method(c.load("m_drivers_wlmouse_hid",super::m_drivers_wlmouse_hid::init,"PROFILE_READ")?,S("pollingRate"),&[v_profile_219.get()])?])?)?,D(1.0))?])?);
if c.truth(B(!c.eq(v_confirmed_220.get(),c.val(v_pollingRateHz_217)))){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("The mouse kept "),v_confirmed_220.get(),S(" Hz instead of "),c.val(v_pollingRateHz_217),S(" Hz.")])])?);
}}
let _=c.method(this,S("patch"),&[c.obj(&[(S("pollingRateHz"),v_confirmed_220.get())])])?;
return Ok(v_confirmed_220.get());
}
Ok(U)
}
// callback @ 456
fn v_callback_231(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_value_225=caps[0];
let v_name_232=Cell::new(U);
let v_v_233=arg(args,0);store(&v_name_232,c.get(v_v_233,D(1.0))?);
Ok(B(c.eq(v_name_232.get(),c.val(v_value_225))))
}
// WLMouseHidClient_setLiftOffDistance @ 455
fn v_WLMouseHidClient_setLiftOffDistance_224(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_value_225=c.slot(U);
c.assign(v_value_225,arg(args,0));
{
let v_encoded_226=Cell::new(U);
let v_profile_227=Cell::new(U);
let v_payload_228=Cell::new(U);
let v_reply_229=Cell::new(U);
let v_confirmed_230=Cell::new(U);
store(&v_encoded_226,c.method(c.load("m_drivers_wlmouse_hid",super::m_drivers_wlmouse_hid::init,"LIFT_OFF_DISTANCES")?,S("find"),&[c.func(v_callback_231,false,Some(this),&[v_value_225])])?);
if c.truth(B(!c.truth(v_encoded_226.get()))){return Err(c.new_(c.global("Error"),&[c.concat(&[S("This mouse does not support a "),c.method(c.val(v_value_225),S("toLowerCase"),&[])?,S(" lift-off distance.")])])?);}
store(&v_profile_227,c.wait(c.method(this,S("currentProfile"),&[])?)?);
store(&v_payload_228,{if c.truth(c.method(this,S("isBeastXV2"),&[])?){c.list(&[c.get(v_encoded_226.get(),D(0.0))?,c.get(c.load("m_wlmouse_beast_x_v2",super::m_wlmouse_beast_x_v2::init,"WLMOUSE_LOD_MODE")?,S("standard"))?])}else{c.list(&[c.get(v_encoded_226.get(),D(0.0))?])}});
let _=c.wait(c.method(this,S("write"),&[c.get(c.load("m_drivers_wlmouse_hid",super::m_drivers_wlmouse_hid::init,"PAGE")?,S("profile"))?,c.get(c.load("m_drivers_wlmouse_hid",super::m_drivers_wlmouse_hid::init,"WRITE")?,S("liftOffDistance"))?,v_profile_227.get(),v_payload_228.get()])?)?;
store(&v_reply_229,c.wait(c.method(this,S("request"),&[c.method(c.load("m_drivers_wlmouse_hid",super::m_drivers_wlmouse_hid::init,"PROFILE_READ")?,S("liftOffDistance"),&[v_profile_227.get()])?])?)?);
store(&v_confirmed_230,c.method(this,S("decodeLiftOffDistance"),&[c.get(v_reply_229.get(),D(1.0))?])?);
if c.truth(B(!c.eq(v_confirmed_230.get(),c.val(v_value_225)))){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("The mouse kept a "),c.method(c.call(c.global("String"),U,&[v_confirmed_230.get()])?,S("toLowerCase"),&[])?,S(" lift-off distance instead of "),c.method(c.val(v_value_225),S("toLowerCase"),&[])?,S(".")])])?);
}}
let _=c.method(this,S("patch"),&[c.obj(&[(S("liftOffDistance"),v_confirmed_230.get())])])?;
return Ok(v_confirmed_230.get());
}
Ok(U)
}
// callback @ 482
fn v_callback_245(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_confirmedMm_242=caps[0];
let v_height_246=Cell::new(U);
store(&v_height_246,arg(args,0));
Ok(B(c.cmp(c.method(c.global("Math"),S("abs"),&[D(c.num(v_height_246.get())-c.num(c.val(v_confirmedMm_242)))])?,D(0.05))<0.0))
}
// WLMouseHidClient_setLiftOffHeight @ 471
fn v_WLMouseHidClient_setLiftOffHeight_234(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_millimetres_235=Cell::new(U);
let v_mode_236=Cell::new(U);
store(&v_millimetres_235,arg(args,0));
let v_v_237=arg(args,1);store(&v_mode_236,if v_v_237.undef(){S("precise")}else{v_v_237});
{
let v_code_238=Cell::new(U);
let v_modeByte_239=Cell::new(U);
let v_profile_240=Cell::new(U);
let v_reply_241=Cell::new(U);
let v_confirmedMm_242=c.slot(U);
let v_confirmedMode_243=Cell::new(U);
let v_index_244=Cell::new(U);
store(&v_code_238,c.call(c.load("m_wlmouse_beast_x_v2",super::m_wlmouse_beast_x_v2::init,"wlmouseEncodeLodMm")?,U,&[v_millimetres_235.get()])?);
store(&v_modeByte_239,{if c.truth(B(c.eq(v_mode_236.get(),S("precise")))){c.get(c.load("m_wlmouse_beast_x_v2",super::m_wlmouse_beast_x_v2::init,"WLMOUSE_LOD_MODE")?,S("precise"))?}else{c.get(c.load("m_wlmouse_beast_x_v2",super::m_wlmouse_beast_x_v2::init,"WLMOUSE_LOD_MODE")?,S("standard"))?}});
store(&v_profile_240,c.wait(c.method(this,S("currentProfile"),&[])?)?);
let _=c.wait(c.method(this,S("write"),&[c.get(c.load("m_drivers_wlmouse_hid",super::m_drivers_wlmouse_hid::init,"PAGE")?,S("profile"))?,c.get(c.load("m_drivers_wlmouse_hid",super::m_drivers_wlmouse_hid::init,"WRITE")?,S("liftOffDistance"))?,v_profile_240.get(),c.list(&[v_code_238.get(),v_modeByte_239.get()])])?)?;
store(&v_reply_241,c.wait(c.method(this,S("request"),&[c.method(c.load("m_drivers_wlmouse_hid",super::m_drivers_wlmouse_hid::init,"PROFILE_READ")?,S("liftOffDistance"),&[v_profile_240.get()])?])?)?);
c.assign(v_confirmedMm_242,c.call(c.load("m_wlmouse_beast_x_v2",super::m_wlmouse_beast_x_v2::init,"wlmouseDecodeLodMm")?,U,&[c.get(v_reply_241.get(),D(1.0))?])?);
store(&v_confirmedMode_243,c.call(c.load("m_wlmouse_beast_x_v2",super::m_wlmouse_beast_x_v2::init,"wlmouseDecodeLodMode")?,U,&[c.get(v_reply_241.get(),D(2.0))?])?);
if c.truth({let left=B(c.eq(c.val(v_confirmedMm_242),Null));if !c.truth(left){B(c.cmp(c.method(c.global("Math"),S("abs"),&[D(c.num(c.val(v_confirmedMm_242))-c.num(v_millimetres_235.get()))])?,D(0.05))>0.0)}else{left}}){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("The mouse kept a "),{let left=c.val(v_confirmedMm_242);if left.nil(){S("unknown")}else{left}},S(" mm lift-off height instead of "),v_millimetres_235.get(),S(" mm.")])])?);
}}
store(&v_index_244,c.method(c.load("m_wlmouse_beast_x_v2",super::m_wlmouse_beast_x_v2::init,"WLMOUSE_LOD_HEIGHTS_MM")?,S("findIndex"),&[c.func(v_callback_245,false,Some(this),&[v_confirmedMm_242])])?);
let _=c.method(this,S("patch"),&[{let v_obj_247=c.obj(&[]);c.set(v_obj_247,S("liftOffDistance"),c.method(this,S("decodeLiftOffDistance"),&[c.get(v_reply_241.get(),D(1.0))?])?)?;
c.copy(v_obj_247,{if c.truth(B(c.cmp(v_index_244.get(),D(0.0))>=0.0)){c.obj(&[(S("liftOffScale"),c.obj(&[(S("value"),v_index_244.get()),
(S("min"),D(0.0)),
(S("max"),D(c.num(c.get(c.load("m_wlmouse_beast_x_v2",super::m_wlmouse_beast_x_v2::init,"WLMOUSE_LOD_HEIGHTS_MM")?,S("length"))?)-c.num(D(1.0)))),
(S("millimetres"),c.get(c.load("m_wlmouse_beast_x_v2",super::m_wlmouse_beast_x_v2::init,"WLMOUSE_LOD_HEIGHTS_MM")?,v_index_244.get())?),
(S("minMillimetres"),c.get(c.load("m_wlmouse_beast_x_v2",super::m_wlmouse_beast_x_v2::init,"WLMOUSE_LOD_HEIGHTS_MM")?,D(0.0))?),
(S("maxMillimetres"),c.get(c.load("m_wlmouse_beast_x_v2",super::m_wlmouse_beast_x_v2::init,"WLMOUSE_LOD_HEIGHTS_MM")?,D(c.num(c.get(c.load("m_wlmouse_beast_x_v2",super::m_wlmouse_beast_x_v2::init,"WLMOUSE_LOD_HEIGHTS_MM")?,S("length"))?)-c.num(D(1.0))))?),
(S("millimetresByCode"),c.list(&{let mut v_v_248=Vec::new();v_v_248.extend(c.items(c.load("m_wlmouse_beast_x_v2",super::m_wlmouse_beast_x_v2::init,"WLMOUSE_LOD_HEIGHTS_MM")?)?);v_v_248}))]))])}else{c.obj(&[])}})?;v_obj_247}])?;
let _=c.method(this,S("patchWLMouse"),&[c.obj(&[(S("lodMm"),c.val(v_confirmedMm_242)),
(S("lodMode"),v_confirmedMode_243.get())])])?;
return Ok(c.obj(&[(S("millimetres"),c.val(v_confirmedMm_242)),
(S("mode"),v_confirmedMode_243.get())]));
}
Ok(U)
}
// WLMouseHidClient_setLiftOffScale @ 501
fn v_WLMouseHidClient_setLiftOffScale_249(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_index_250=Cell::new(U);
store(&v_index_250,arg(args,0));
{
let v_height_251=Cell::new(U);
store(&v_height_251,c.get(c.load("m_wlmouse_beast_x_v2",super::m_wlmouse_beast_x_v2::init,"WLMOUSE_LOD_HEIGHTS_MM")?,v_index_250.get())?);
if c.truth(B(c.eq(v_height_251.get(),U))){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("Lift-off index must be between 0 and "),D(c.num(c.get(c.load("m_wlmouse_beast_x_v2",super::m_wlmouse_beast_x_v2::init,"WLMOUSE_LOD_HEIGHTS_MM")?,S("length"))?)-c.num(D(1.0))),S(".")])])?);
}}
let _=c.wait(c.method(this,S("setLiftOffHeight"),&[v_height_251.get(),S("precise")])?)?;
return Ok(v_index_250.get());
}
Ok(U)
}
// WLMouseHidClient_setAngleSnapping @ 509
fn v_WLMouseHidClient_setAngleSnapping_252(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_enabled_253=Cell::new(U);
store(&v_enabled_253,arg(args,0));
{

return Ok(c.wait(c.method(this,S("setFlag"),&[c.get(c.load("m_drivers_wlmouse_hid",super::m_drivers_wlmouse_hid::init,"WRITE")?,S("angleSnapping"))?,c.get(c.load("m_drivers_wlmouse_hid",super::m_drivers_wlmouse_hid::init,"PROFILE_READ")?,S("angleSnapping"))?,v_enabled_253.get(),S("angleSnapping"),S("angle snapping")])?)?);
}
Ok(U)
}
// WLMouseHidClient_setMotionSync @ 512
fn v_WLMouseHidClient_setMotionSync_254(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_enabled_255=Cell::new(U);
store(&v_enabled_255,arg(args,0));
{

return Ok(c.wait(c.method(this,S("setFlag"),&[c.get(c.load("m_drivers_wlmouse_hid",super::m_drivers_wlmouse_hid::init,"WRITE")?,S("motionSync"))?,c.get(c.load("m_drivers_wlmouse_hid",super::m_drivers_wlmouse_hid::init,"PROFILE_READ")?,S("motionSync"))?,v_enabled_255.get(),S("motionSync"),S("Motion Sync")])?)?);
}
Ok(U)
}
// WLMouseHidClient_setRippleControl @ 515
fn v_WLMouseHidClient_setRippleControl_256(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_enabled_257=Cell::new(U);
store(&v_enabled_257,arg(args,0));
{

return Ok(c.wait(c.method(this,S("setFlag"),&[c.get(c.load("m_drivers_wlmouse_hid",super::m_drivers_wlmouse_hid::init,"WRITE")?,S("rippleControl"))?,c.get(c.load("m_drivers_wlmouse_hid",super::m_drivers_wlmouse_hid::init,"PROFILE_READ")?,S("rippleControl"))?,v_enabled_257.get(),S("rippleControl"),S("ripple control")])?)?);
}
Ok(U)
}
// WLMouseHidClient_setHyperMode @ 518
fn v_WLMouseHidClient_setHyperMode_258(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_enabled_259=Cell::new(U);
store(&v_enabled_259,arg(args,0));
{

return Ok(c.wait(c.method(this,S("setFlag"),&[c.get(c.load("m_drivers_wlmouse_hid",super::m_drivers_wlmouse_hid::init,"WRITE")?,S("hyperMode"))?,c.get(c.load("m_drivers_wlmouse_hid",super::m_drivers_wlmouse_hid::init,"PROFILE_READ")?,S("hyperMode"))?,v_enabled_259.get(),S("hyperMode"),S("high-speed mode")])?)?);
}
Ok(U)
}
// WLMouseHidClient_setTurboMode @ 525
fn v_WLMouseHidClient_setTurboMode_260(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_enabled_261=Cell::new(U);
store(&v_enabled_261,arg(args,0));
{

return Ok(c.wait(c.method(this,S("setFlag"),&[c.get(c.load("m_drivers_wlmouse_hid",super::m_drivers_wlmouse_hid::init,"WRITE")?,S("turboMode"))?,c.get(c.load("m_drivers_wlmouse_hid",super::m_drivers_wlmouse_hid::init,"PROFILE_READ")?,S("turboMode"))?,v_enabled_261.get(),S("turboMode"),S("turbo mode")])?)?);
}
Ok(U)
}
// WLMouseHidClient_setButtonCombination @ 528
fn v_WLMouseHidClient_setButtonCombination_262(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_enabled_263=Cell::new(U);
store(&v_enabled_263,arg(args,0));
{

return Ok(c.wait(c.method(this,S("setFlag"),&[c.get(c.load("m_drivers_wlmouse_hid",super::m_drivers_wlmouse_hid::init,"WRITE")?,S("buttonCombination"))?,c.get(c.load("m_drivers_wlmouse_hid",super::m_drivers_wlmouse_hid::init,"PROFILE_READ")?,S("buttonCombination"))?,v_enabled_263.get(),S("buttonCombination"),S("button combinations"),c.get(c.load("m_drivers_wlmouse_hid",super::m_drivers_wlmouse_hid::init,"PAGE")?,S("buttons"))?])?)?);
}
Ok(U)
}
// callback @ 541
fn v_callback_269(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_stage_270=Cell::new(U);
store(&v_stage_270,arg(args,0));
Ok(c.obj(&[(S("x"),c.get(v_stage_270.get(),S("x"))?),
(S("y"),c.get(v_stage_270.get(),S("x"))?)]))
}
// WLMouseHidClient_setSeparateDpiAxes @ 532
fn v_WLMouseHidClient_setSeparateDpiAxes_264(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_enabled_265=Cell::new(U);
store(&v_enabled_265,arg(args,0));
{
let v_profile_266=Cell::new(U);
let v_confirmed_267=Cell::new(U);
store(&v_profile_266,c.wait(c.method(this,S("currentProfile"),&[])?)?);
let _=c.wait(c.method(this,S("write"),&[c.get(c.load("m_drivers_wlmouse_hid",super::m_drivers_wlmouse_hid::init,"PAGE")?,S("profile"))?,c.get(c.load("m_drivers_wlmouse_hid",super::m_drivers_wlmouse_hid::init,"WRITE")?,S("separateAxes"))?,v_profile_266.get(),c.list(&[{if c.truth(v_enabled_265.get()){D(1.0)}else{D(0.0)}}])])?)?;
store(&v_confirmed_267,B(c.eq(c.get(c.wait(c.method(this,S("request"),&[c.method(c.load("m_drivers_wlmouse_hid",super::m_drivers_wlmouse_hid::init,"PROFILE_READ")?,S("separateAxes"),&[v_profile_266.get()])?])?)?,D(1.0))?,D(1.0))));
if c.truth(B(!c.eq(v_confirmed_267.get(),v_enabled_265.get()))){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("The mouse left separate X/Y DPI axes "),{if c.truth(v_confirmed_267.get()){S("on")}else{S("off")}},S(".")])])?);
}}
if c.truth(B(!c.truth(v_confirmed_267.get()))){{
let v_stages_268=Cell::new(U);
store(&v_stages_268,c.wait(c.method(this,S("readStages"),&[v_profile_266.get()])?)?);
let _=c.wait(c.method(this,S("writeStages"),&[v_profile_266.get(),c.method(v_stages_268.get(),S("map"),&[c.func(v_callback_269,false,Some(this),&[])])?])?)?;
}}
let _=c.method(this,S("patch"),&[c.obj(&[(S("supportsSeparateDpiAxes"),v_confirmed_267.get())])])?;
return Ok(v_confirmed_267.get());
}
Ok(U)
}
// WLMouseHidClient_setAngleTuning @ 546
fn v_WLMouseHidClient_setAngleTuning_271(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_degrees_272=Cell::new(U);
store(&v_degrees_272,arg(args,0));
{
let v_profile_273=Cell::new(U);
let v_confirmed_274=Cell::new(U);
if c.truth({let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_degrees_272.get()])?));if !c.truth(left){B(c.cmp(c.method(c.global("Math"),S("abs"),&[v_degrees_272.get()])?,c.load("m_drivers_wlmouse_hid",super::m_drivers_wlmouse_hid::init,"ANGLE_TUNING_LIMIT")?)>0.0)}else{left}}){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("The sensor angle must be a whole number of degrees between -"),c.load("m_drivers_wlmouse_hid",super::m_drivers_wlmouse_hid::init,"ANGLE_TUNING_LIMIT")?,S(" and "),c.load("m_drivers_wlmouse_hid",super::m_drivers_wlmouse_hid::init,"ANGLE_TUNING_LIMIT")?,S(".")])])?);
}}
store(&v_profile_273,c.wait(c.method(this,S("currentProfile"),&[])?)?);
let _=c.wait(c.method(this,S("write"),&[c.get(c.load("m_drivers_wlmouse_hid",super::m_drivers_wlmouse_hid::init,"PAGE")?,S("profile"))?,c.get(c.load("m_drivers_wlmouse_hid",super::m_drivers_wlmouse_hid::init,"WRITE")?,S("angleTuning"))?,v_profile_273.get(),c.list(&[D((c.int(v_degrees_272.get())&c.int(D(255.0)))as f64)])])?)?;
store(&v_confirmed_274,c.method(this,S("decodeAngleTuning"),&[c.get(c.wait(c.method(this,S("request"),&[c.method(c.load("m_drivers_wlmouse_hid",super::m_drivers_wlmouse_hid::init,"PROFILE_READ")?,S("angleTuning"),&[v_profile_273.get()])?])?)?,D(1.0))?])?);
if c.truth(B(!c.eq(v_confirmed_274.get(),v_degrees_272.get()))){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("The mouse kept a "),v_confirmed_274.get(),S("° sensor angle instead of "),v_degrees_272.get(),S("°.")])])?);
}}
let _=c.method(this,S("patch"),&[c.obj(&[(S("angleTuning"),v_confirmed_274.get())])])?;
return Ok(v_confirmed_274.get());
}
Ok(U)
}
// WLMouseHidClient_setSensorPosition @ 561
fn v_WLMouseHidClient_setSensorPosition_275(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_x_276=Cell::new(U);
let v_y_277=Cell::new(U);
store(&v_x_276,arg(args,0));
store(&v_y_277,arg(args,1));
{
let v_encoded_278=Cell::new(U);
let v_profile_279=Cell::new(U);
let v_confirmed_280=Cell::new(U);
store(&v_encoded_278,c.call(c.load("m_wlmouse_beast_x_v2",super::m_wlmouse_beast_x_v2::init,"wlmouseEncodeSensorPosition")?,U,&[v_x_276.get(),v_y_277.get()])?);
store(&v_profile_279,c.wait(c.method(this,S("currentProfile"),&[])?)?);
let _=c.wait(c.method(this,S("write"),&[c.get(c.load("m_drivers_wlmouse_hid",super::m_drivers_wlmouse_hid::init,"PAGE")?,S("profile"))?,c.get(c.load("m_drivers_wlmouse_hid",super::m_drivers_wlmouse_hid::init,"WRITE")?,S("sensorPosition"))?,v_profile_279.get(),v_encoded_278.get()])?)?;
store(&v_confirmed_280,c.call(c.load("m_wlmouse_beast_x_v2",super::m_wlmouse_beast_x_v2::init,"wlmouseDecodeSensorPosition")?,U,&[c.wait(c.method(this,S("request"),&[c.method(c.load("m_drivers_wlmouse_hid",super::m_drivers_wlmouse_hid::init,"PROFILE_READ")?,S("sensorPosition"),&[v_profile_279.get()])?])?)?])?);
if c.truth({let left={let left=B(!c.truth(v_confirmed_280.get()));if !c.truth(left){B(!c.eq(c.get(v_confirmed_280.get(),S("x"))?,v_x_276.get()))}else{left}};if !c.truth(left){B(!c.eq(c.get(v_confirmed_280.get(),S("y"))?,v_y_277.get()))}else{left}}){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("The mouse kept sensor position ("),{let left='v_opt_281: {c.get({let optional=v_confirmed_280.get();if optional.nil(){break 'v_opt_281 U;}optional},S("x"))?};if left.nil(){S("?")}else{left}},S(", "),{let left='v_opt_282: {c.get({let optional=v_confirmed_280.get();if optional.nil(){break 'v_opt_282 U;}optional},S("y"))?};if left.nil(){S("?")}else{left}},S(") instead of ("),v_x_276.get(),S(", "),v_y_277.get(),S(").")])])?);
}}
let _=c.method(this,S("patchWLMouse"),&[c.obj(&[(S("sensorPosition"),v_confirmed_280.get())])])?;
return Ok(v_confirmed_280.get());
}
Ok(U)
}
// WLMouseHidClient_setBhopWheel @ 573
fn v_WLMouseHidClient_setBhopWheel_283(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_settings_284=Cell::new(U);
store(&v_settings_284,arg(args,0));
{
let v_encoded_285=Cell::new(U);
let v_profile_286=Cell::new(U);
let v_confirmed_287=Cell::new(U);
store(&v_encoded_285,c.call(c.load("m_wlmouse_beast_x_v2",super::m_wlmouse_beast_x_v2::init,"wlmouseEncodeBhop")?,U,&[v_settings_284.get()])?);
store(&v_profile_286,c.wait(c.method(this,S("currentProfile"),&[])?)?);
let _=c.wait(c.method(this,S("write"),&[c.get(c.load("m_drivers_wlmouse_hid",super::m_drivers_wlmouse_hid::init,"PAGE")?,S("device"))?,c.get(c.load("m_drivers_wlmouse_hid",super::m_drivers_wlmouse_hid::init,"WRITE")?,S("bhopWheel"))?,v_profile_286.get(),v_encoded_285.get()])?)?;
store(&v_confirmed_287,c.call(c.load("m_wlmouse_beast_x_v2",super::m_wlmouse_beast_x_v2::init,"wlmouseDecodeBhop")?,U,&[c.wait(c.method(this,S("request"),&[c.method(c.load("m_drivers_wlmouse_hid",super::m_drivers_wlmouse_hid::init,"PROFILE_READ")?,S("bhopWheel"),&[v_profile_286.get()])?])?)?])?);
if c.truth({let left={let left={let left=B(!c.truth(v_confirmed_287.get()));if !c.truth(left){B(!c.eq(c.get(v_confirmed_287.get(),S("enabled"))?,c.get(v_settings_284.get(),S("enabled"))?))}else{left}};if !c.truth(left){B(!c.eq(c.get(v_confirmed_287.get(),S("windowMs"))?,c.get(v_settings_284.get(),S("windowMs"))?))}else{left}};if !c.truth(left){{let left=c.get(v_settings_284.get(),S("enabled"))?;if c.truth(left){B(!c.eq(c.get(v_confirmed_287.get(),S("direction"))?,c.get(v_settings_284.get(),S("direction"))?))}else{left}}}else{left}}){{

return Err(c.new_(c.global("Error"),&[S("The mouse did not accept the BHop wheel settings.")])?);
}}
let _=c.method(this,S("patchWLMouse"),&[c.obj(&[(S("bhopWheel"),v_confirmed_287.get())])])?;
return Ok(v_confirmed_287.get());
}
Ok(U)
}
// WLMouseHidClient_setDynamicDpi @ 586
fn v_WLMouseHidClient_setDynamicDpi_288(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_settings_289=Cell::new(U);
store(&v_settings_289,arg(args,0));
{
let v_encoded_290=Cell::new(U);
let v_profile_291=Cell::new(U);
let v_confirmed_292=Cell::new(U);
store(&v_encoded_290,c.call(c.load("m_wlmouse_beast_x_v2",super::m_wlmouse_beast_x_v2::init,"wlmouseEncodeDynamicDpi")?,U,&[v_settings_289.get()])?);
store(&v_profile_291,c.wait(c.method(this,S("currentProfile"),&[])?)?);
let _=c.wait(c.method(this,S("write"),&[c.get(c.load("m_drivers_wlmouse_hid",super::m_drivers_wlmouse_hid::init,"PAGE")?,S("profile"))?,c.get(c.load("m_drivers_wlmouse_hid",super::m_drivers_wlmouse_hid::init,"WRITE")?,S("dynamicDpi"))?,v_profile_291.get(),v_encoded_290.get()])?)?;
store(&v_confirmed_292,c.call(c.load("m_wlmouse_beast_x_v2",super::m_wlmouse_beast_x_v2::init,"wlmouseDecodeDynamicDpi")?,U,&[c.wait(c.method(this,S("request"),&[c.method(c.load("m_drivers_wlmouse_hid",super::m_drivers_wlmouse_hid::init,"PROFILE_READ")?,S("dynamicDpi"),&[v_profile_291.get()])?])?)?])?);
if c.truth({let left={let left=B(!c.truth(v_confirmed_292.get()));if !c.truth(left){B(!c.eq(c.get(v_confirmed_292.get(),S("enabled"))?,c.get(v_settings_289.get(),S("enabled"))?))}else{left}};if !c.truth(left){B(!c.eq(c.get(c.get(v_confirmed_292.get(),S("points"))?,S("length"))?,c.get(c.get(v_settings_289.get(),S("points"))?,S("length"))?))}else{left}}){{

return Err(c.new_(c.global("Error"),&[S("The mouse did not accept the Dynamic DPI curve.")])?);
}}
let _=c.method(this,S("patchWLMouse"),&[c.obj(&[(S("dynamicDpi"),v_confirmed_292.get())])])?;
return Ok(v_confirmed_292.get());
}
Ok(U)
}
// WLMouseHidClient_setDynamicDpiPreview @ 598
fn v_WLMouseHidClient_setDynamicDpiPreview_293(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_enabled_294=Cell::new(U);
store(&v_enabled_294,arg(args,0));
{

let _=c.wait(c.method(this,S("request"),&[c.obj(&[(S("target"),c.get(c.load("m_drivers_wlmouse_hid",super::m_drivers_wlmouse_hid::init,"TARGET")?,S("mouse"))?),
(S("page"),c.get(c.load("m_drivers_wlmouse_hid",super::m_drivers_wlmouse_hid::init,"PAGE")?,S("profile"))?),
(S("command"),c.get(c.load("m_drivers_wlmouse_hid",super::m_drivers_wlmouse_hid::init,"WRITE")?,S("dynamicDpi"))?),
(S("length"),D(9.0)),
(S("args"),c.list(&[D(0.0),{if c.truth(v_enabled_294.get()){D(1.0)}else{D(0.0)}},D(100.0)]))])])?)?;
return Ok(v_enabled_294.get());
}
Ok(U)
}
// WLMouseHidClient_setProfile @ 609
fn v_WLMouseHidClient_setProfile_295(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_profile_296=Cell::new(U);
store(&v_profile_296,arg(args,0));
{
let v_confirmed_297=Cell::new(U);
if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_profile_296.get()])?));if !c.truth(left){B(c.cmp(v_profile_296.get(),D(1.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_profile_296.get(),D(8.0))>0.0)}else{left}}){{

return Err(c.new_(c.global("Error"),&[S("Profile index must be an integer between 1 and 8.")])?);
}}
let _=c.wait(c.method(this,S("request"),&[c.obj(&[(S("target"),c.get(c.load("m_drivers_wlmouse_hid",super::m_drivers_wlmouse_hid::init,"TARGET")?,S("mouse"))?),
(S("page"),c.get(c.load("m_drivers_wlmouse_hid",super::m_drivers_wlmouse_hid::init,"PAGE")?,S("device"))?),
(S("command"),c.get(c.load("m_drivers_wlmouse_hid",super::m_drivers_wlmouse_hid::init,"WRITE")?,S("activeProfile"))?),
(S("length"),D(1.0)),
(S("args"),c.list(&[v_profile_296.get()]))])])?)?;
store(&v_confirmed_297,c.method(c.global("Math"),S("max"),&[D(1.0),c.get(c.wait(c.method(this,S("request"),&[c.get(c.load("m_drivers_wlmouse_hid",super::m_drivers_wlmouse_hid::init,"READ")?,S("activeProfile"))?])?)?,D(0.0))?])?);
if c.truth(B(!c.eq(v_confirmed_297.get(),v_profile_296.get()))){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("The mouse stayed on profile "),v_confirmed_297.get(),S(" instead of "),v_profile_296.get(),S(".")])])?);
}}
let _={let obj=this;let key=S("activeProfile");c.set(obj,key,v_confirmed_297.get())?};
let _={let obj=this;let key=S("lastStatus");c.set(obj,key,Null)?};
return Ok(v_confirmed_297.get());
}
Ok(U)
}
// WLMouseHidClient_setProfileName @ 628
fn v_WLMouseHidClient_setProfileName_298(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_profile_299=Cell::new(U);
let v_name_300=Cell::new(U);
store(&v_profile_299,arg(args,0));
store(&v_name_300,arg(args,1));
{
let v_trimmed_301=Cell::new(U);
let v_bytes_302=Cell::new(U);
if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_profile_299.get()])?));if !c.truth(left){B(c.cmp(v_profile_299.get(),D(1.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_profile_299.get(),D(8.0))>0.0)}else{left}}){{

return Err(c.new_(c.global("Error"),&[S("Profile index must be an integer between 1 and 8.")])?);
}}
store(&v_trimmed_301,{let left=c.method(v_name_300.get(),S("trim"),&[])?;if !c.truth(left){c.concat(&[S("Profile"),v_profile_299.get(),S("")])}else{left}});
store(&v_bytes_302,c.method(c.new_(c.global("TextEncoder"),&[])?,S("encode"),&[v_trimmed_301.get()])?);
if c.truth(B(c.cmp(c.get(v_bytes_302.get(),S("length"))?,D(56.0))>0.0)){{

return Err(c.new_(c.global("Error"),&[S("Profile name must be at most 56 UTF-8 bytes.")])?);
}}
let _=c.wait(c.method(this,S("request"),&[c.obj(&[(S("target"),c.get(c.load("m_drivers_wlmouse_hid",super::m_drivers_wlmouse_hid::init,"TARGET")?,S("mouse"))?),
(S("page"),c.get(c.load("m_drivers_wlmouse_hid",super::m_drivers_wlmouse_hid::init,"PAGE")?,S("device"))?),
(S("command"),c.get(c.load("m_drivers_wlmouse_hid",super::m_drivers_wlmouse_hid::init,"WRITE")?,S("profileName"))?),
(S("length"),c.add(c.get(v_bytes_302.get(),S("length"))?,D(2.0))),
(S("args"),c.list(&{let mut v_v_303=Vec::new();v_v_303.push(v_profile_299.get());v_v_303.push(c.get(v_bytes_302.get(),S("length"))?);v_v_303.extend(c.items(v_bytes_302.get())?);v_v_303}))])])?)?;
if c.truth({let left='v_opt_304: {c.get({let optional=c.get(this,S("lastStatus"))?;if optional.nil(){break 'v_opt_304 U;}optional},S("profileNames"))?};if c.truth(left){B(c.cmp(v_profile_299.get(),c.get(c.get(c.get(this,S("lastStatus"))?,S("profileNames"))?,S("length"))?)<=0.0)}else{left}}){{
let v_next_305=Cell::new(U);
store(&v_next_305,c.list(&{let mut v_v_306=Vec::new();v_v_306.extend(c.items(c.get(c.get(this,S("lastStatus"))?,S("profileNames"))?)?);v_v_306}));
let _={let obj=v_next_305.get();let key=D(c.num(v_profile_299.get())-c.num(D(1.0)));c.set(obj,key,v_trimmed_301.get())?};
let _=c.method(this,S("patch"),&[c.obj(&[(S("profileNames"),v_next_305.get())])])?;
}}
return Ok(v_trimmed_301.get());
}
Ok(U)
}
// WLMouseHidClient_resetProfile @ 652
fn v_WLMouseHidClient_resetProfile_307(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_profile_308=Cell::new(U);
store(&v_profile_308,arg(args,0));
{
let v_slot_309=Cell::new(U);
store(&v_slot_309,{let left=v_profile_308.get();if left.nil(){c.wait(c.method(this,S("currentProfile"),&[])?)?}else{left}});
let _=c.wait(c.method(this,S("request"),&[c.obj(&[(S("target"),c.get(c.load("m_drivers_wlmouse_hid",super::m_drivers_wlmouse_hid::init,"TARGET")?,S("mouse"))?),
(S("page"),c.get(c.load("m_drivers_wlmouse_hid",super::m_drivers_wlmouse_hid::init,"PAGE")?,S("device"))?),
(S("command"),c.get(c.load("m_drivers_wlmouse_hid",super::m_drivers_wlmouse_hid::init,"WRITE")?,S("resetProfile"))?),
(S("length"),D(1.0)),
(S("args"),c.list(&[v_slot_309.get()]))])])?)?;
let _={let obj=this;let key=S("lastStatus");c.set(obj,key,Null)?};
}
Ok(U)
}
// WLMouseHidClient_factoryReset @ 668
fn v_WLMouseHidClient_factoryReset_310(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

let _=c.wait(c.method(this,S("open"),&[])?)?;
let _=c.wait(c.method(this,S("sendResetPacket"),&[c.get(c.load("m_drivers_wlmouse_hid",super::m_drivers_wlmouse_hid::init,"TARGET")?,S("mouse"))?,c.list(&[D(192.0),D(1.0)])])?)?;
if c.truth(c.method(this,S("isWireless"),&[])?){{

let _=c.wait(c.method(this,S("sendResetPacket"),&[c.get(c.load("m_drivers_wlmouse_hid",super::m_drivers_wlmouse_hid::init,"TARGET")?,S("pairing"))?,c.list(&[D(192.0),D(2.0)])])?)?;
let _=c.wait(c.method(this,S("sendResetPacket"),&[c.get(c.load("m_drivers_wlmouse_hid",super::m_drivers_wlmouse_hid::init,"TARGET")?,S("pairing"))?,c.list(&[D(192.0)]),D(0.0)])?)?;
}}
let _={let obj=this;let key=S("lastStatus");c.set(obj,key,Null)?};
}
Ok(U)
}
// WLMouseHidClient_sendResetPacket @ 677
fn v_WLMouseHidClient_sendResetPacket_311(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_target_312=Cell::new(U);
let v_args_313=Cell::new(U);
let v_length_314=Cell::new(U);
store(&v_target_312,arg(args,0));
store(&v_args_313,arg(args,1));
let v_v_315=arg(args,2);store(&v_length_314,if v_v_315.undef(){c.get(v_args_313.get(),S("length"))?}else{v_v_315});
{
let v_packet_316=Cell::new(U);
store(&v_packet_316,c.call(c.load("m_compx_codec",super::m_compx_codec::init,"compaxEncodeRequest")?,U,&[c.obj(&[(S("target"),v_target_312.get()),
(S("page"),c.get(c.load("m_drivers_wlmouse_hid",super::m_drivers_wlmouse_hid::init,"PAGE")?,S("device"))?),
(S("command"),c.get(c.load("m_drivers_wlmouse_hid",super::m_drivers_wlmouse_hid::init,"WRITE")?,S("factoryReset"))?),
(S("length"),v_length_314.get()),
(S("args"),v_args_313.get())])])?);
let _=c.wait(c.method(c.get(this,S("device"))?,S("sendFeatureReport"),&[c.load("m_compx_codec",super::m_compx_codec::init,"COMPX_REPORT_ID")?,v_packet_316.get()])?)?;
}
Ok(U)
}
// callback @ 693
fn v_callback_323(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(Null)
}
// WLMouseHidClient_setDpiStageColor @ 688
fn v_WLMouseHidClient_setDpiStageColor_317(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_stage_318=Cell::new(U);
let v_hexColor_319=Cell::new(U);
store(&v_stage_318,arg(args,0));
store(&v_hexColor_319,arg(args,1));
{
let v_profile_320=Cell::new(U);
let v_existing_321=Cell::new(U);
let v_confirmed_322=Cell::new(U);
if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_stage_318.get()])?));if !c.truth(left){B(c.cmp(v_stage_318.get(),D(0.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_stage_318.get(),c.load("m_drivers_wlmouse_hid",super::m_drivers_wlmouse_hid::init,"DPI_STAGE_MAX")?)>=0.0)}else{left}}){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("DPI stage must be between 1 and "),c.load("m_drivers_wlmouse_hid",super::m_drivers_wlmouse_hid::init,"DPI_STAGE_MAX")?,S(".")])])?);
}}
store(&v_profile_320,c.wait(c.method(this,S("currentProfile"),&[])?)?);
store(&v_existing_321,{let left=c.call(c.load("m_wlmouse_beast_x_v2",super::m_wlmouse_beast_x_v2::init,"wlmouseDecodeDpiColors")?,U,&[c.wait(c.method(c.method(this,S("request"),&[c.method(c.load("m_drivers_wlmouse_hid",super::m_drivers_wlmouse_hid::init,"PROFILE_READ")?,S("dpiStageColors"),&[v_profile_320.get()])?])?,S("catch"),&[c.func(v_callback_323,false,Some(this),&[])])?)?,c.load("m_drivers_wlmouse_hid",super::m_drivers_wlmouse_hid::init,"DPI_STAGE_MAX")?])?;if left.nil(){c.list(&{let mut v_v_324=Vec::new();v_v_324.extend(c.items(c.load("m_wlmouse_beast_x_v2",super::m_wlmouse_beast_x_v2::init,"WLMOUSE_DEFAULT_DPI_COLORS")?)?);v_v_324})}else{left}});
let _={let obj=v_existing_321.get();let key=v_stage_318.get();c.set(obj,key,c.method(v_hexColor_319.get(),S("toLowerCase"),&[])?)?};
store(&v_confirmed_322,c.wait(c.method(this,S("setDpiStageColors"),&[v_existing_321.get()])?)?);
return Ok(c.get(v_confirmed_322.get(),v_stage_318.get())?);
}
Ok(U)
}
// callback @ 700
fn v_callback_332(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_hexColors_326=caps[0];
let v___333=Cell::new(U);
let v_index_334=Cell::new(U);
store(&v___333,arg(args,0));
store(&v_index_334,arg(args,1));
Ok({let left=c.get(c.val(v_hexColors_326),v_index_334.get())?;if left.nil(){c.get(c.load("m_wlmouse_beast_x_v2",super::m_wlmouse_beast_x_v2::init,"WLMOUSE_DEFAULT_DPI_COLORS")?,v_index_334.get())?}else{left}})
}
// WLMouseHidClient_setDpiStageColors @ 699
fn v_WLMouseHidClient_setDpiStageColors_325(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_hexColors_326=c.slot(U);
c.assign(v_hexColors_326,arg(args,0));
{
let v_padded_327=Cell::new(U);
let v_bytes_328=Cell::new(U);
let v_profile_329=Cell::new(U);
let v_confirmed_330=Cell::new(U);
let v_stageCount_331=Cell::new(U);
store(&v_padded_327,c.method(c.global("Array"),S("from"),&[c.obj(&[(S("length"),c.load("m_drivers_wlmouse_hid",super::m_drivers_wlmouse_hid::init,"DPI_STAGE_MAX")?)]),c.func(v_callback_332,false,Some(this),&[v_hexColors_326])])?);
store(&v_bytes_328,c.call(c.load("m_wlmouse_beast_x_v2",super::m_wlmouse_beast_x_v2::init,"wlmouseEncodeDpiColors")?,U,&[v_padded_327.get(),c.load("m_drivers_wlmouse_hid",super::m_drivers_wlmouse_hid::init,"DPI_STAGE_MAX")?])?);
store(&v_profile_329,c.wait(c.method(this,S("currentProfile"),&[])?)?);
let _=c.wait(c.method(this,S("write"),&[c.get(c.load("m_drivers_wlmouse_hid",super::m_drivers_wlmouse_hid::init,"PAGE")?,S("lighting"))?,c.get(c.load("m_drivers_wlmouse_hid",super::m_drivers_wlmouse_hid::init,"WRITE")?,S("dpiStageColors"))?,v_profile_329.get(),v_bytes_328.get()])?)?;
store(&v_confirmed_330,c.call(c.load("m_wlmouse_beast_x_v2",super::m_wlmouse_beast_x_v2::init,"wlmouseDecodeDpiColors")?,U,&[c.wait(c.method(this,S("request"),&[c.method(c.load("m_drivers_wlmouse_hid",super::m_drivers_wlmouse_hid::init,"PROFILE_READ")?,S("dpiStageColors"),&[v_profile_329.get()])?])?)?,c.load("m_drivers_wlmouse_hid",super::m_drivers_wlmouse_hid::init,"DPI_STAGE_MAX")?])?);
if c.truth(B(!c.truth(v_confirmed_330.get()))){return Err(c.new_(c.global("Error"),&[S("The mouse did not confirm DPI stage colors.")])?);}
store(&v_stageCount_331,{let left='v_opt_335: {c.get({let optional=c.get({let optional=c.get(this,S("lastStatus"))?;if optional.nil(){break 'v_opt_335 U;}optional},S("dpiStages"))?;if optional.nil(){break 'v_opt_335 U;}optional},S("length"))?};if left.nil(){c.load("m_drivers_wlmouse_hid",super::m_drivers_wlmouse_hid::init,"DPI_STAGE_MAX")?}else{left}});
let _=c.method(this,S("patch"),&[c.obj(&[(S("dpiStageColors"),c.method(v_confirmed_330.get(),S("slice"),&[D(0.0),v_stageCount_331.get()])?)])])?;
return Ok(v_confirmed_330.get());
}
Ok(U)
}
// WLMouseHidClient_readButtonMappings @ 712
fn v_WLMouseHidClient_readButtonMappings_336(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_profile_337=Cell::new(U);
store(&v_profile_337,arg(args,0));
{
let v_slot_338=Cell::new(U);
let v_mappings_339=Cell::new(U);
store(&v_slot_338,{let left=v_profile_337.get();if left.nil(){c.wait(c.method(this,S("currentProfile"),&[])?)?}else{left}});
store(&v_mappings_339,c.obj(&[]));
{'v_loop_340: for elem in c.items(c.load("m_wlmouse_beast_x_v2",super::m_wlmouse_beast_x_v2::init,"WLMOUSE_BUTTON_NAMES")?)?{c.step()?;let v_name_341=Cell::new(U);store(&v_name_341,elem);'v_loop_340_next: {{
let v_reply_342=Cell::new(U);
let v_label_343=Cell::new(U);
store(&v_reply_342,c.wait(c.method(this,S("request"),&[c.method(c.load("m_drivers_wlmouse_hid",super::m_drivers_wlmouse_hid::init,"PROFILE_READ")?,S("buttonBinding"),&[v_slot_338.get(),c.get(c.load("m_wlmouse_beast_x_v2",super::m_wlmouse_beast_x_v2::init,"WLMOUSE_BUTTON_ID")?,v_name_341.get())?])?])?)?);
store(&v_label_343,c.call(c.load("m_wlmouse_beast_x_v2",super::m_wlmouse_beast_x_v2::init,"wlmouseBindingToLabel")?,U,&[c.call(c.load("m_wlmouse_beast_x_v2",super::m_wlmouse_beast_x_v2::init,"wlmouseDecodeButtonBinding")?,U,&[v_reply_342.get()])?])?);
if c.truth(v_label_343.get()){let _={let obj=v_mappings_339.get();let key=v_name_341.get();c.set(obj,key,v_label_343.get())?};}
}}}}
return Ok(v_mappings_339.get());
}
Ok(U)
}
// WLMouseHidClient_setButtonMapping @ 724
fn v_WLMouseHidClient_setButtonMapping_344(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_button_345=Cell::new(U);
let v_action_346=Cell::new(U);
store(&v_button_345,arg(args,0));
store(&v_action_346,arg(args,1));
{
let v_binding_347=Cell::new(U);
if c.truth({let left=B(!c.truth(B(c.has(v_button_345.get(),c.load("m_wlmouse_beast_x_v2",super::m_wlmouse_beast_x_v2::init,"WLMOUSE_BUTTON_ID")?))));if !c.truth(left){B(!c.truth(c.method(c.load("m_wlmouse_beast_x_v2",super::m_wlmouse_beast_x_v2::init,"WLMOUSE_BUTTON_NAMES")?,S("includes"),&[v_button_345.get()])?))}else{left}}){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("Unknown WLMouse button \""),v_button_345.get(),S("\".")])])?);
}}
store(&v_binding_347,c.call(c.load("m_wlmouse_beast_x_v2",super::m_wlmouse_beast_x_v2::init,"wlmouseLabelToBinding")?,U,&[v_action_346.get()])?);
if c.truth(B(!c.truth(v_binding_347.get()))){return Err(c.new_(c.global("Error"),&[c.concat(&[S("Unsupported WLMouse button action \""),v_action_346.get(),S("\".")])])?);}
let _=c.wait(c.method(this,S("setButtonBinding"),&[v_button_345.get(),v_binding_347.get()])?)?;
return Ok(v_action_346.get());
}
Ok(U)
}
// WLMouseHidClient_setButtonBinding @ 735
fn v_WLMouseHidClient_setButtonBinding_348(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_button_349=Cell::new(U);
let v_binding_350=Cell::new(U);
store(&v_button_349,arg(args,0));
store(&v_binding_350,arg(args,1));
{
let v_profile_351=Cell::new(U);
let v_buttonId_352=Cell::new(U);
let v_encoded_353=Cell::new(U);
let v_confirmed_354=Cell::new(U);
let v_label_355=Cell::new(U);
store(&v_profile_351,c.wait(c.method(this,S("currentProfile"),&[])?)?);
store(&v_buttonId_352,c.get(c.load("m_wlmouse_beast_x_v2",super::m_wlmouse_beast_x_v2::init,"WLMOUSE_BUTTON_ID")?,v_button_349.get())?);
store(&v_encoded_353,c.call(c.load("m_wlmouse_beast_x_v2",super::m_wlmouse_beast_x_v2::init,"wlmouseEncodeButtonBinding")?,U,&[v_binding_350.get()])?);
let _=c.wait(c.method(this,S("write"),&[c.get(c.load("m_drivers_wlmouse_hid",super::m_drivers_wlmouse_hid::init,"PAGE")?,S("buttons"))?,c.get(c.load("m_drivers_wlmouse_hid",super::m_drivers_wlmouse_hid::init,"WRITE")?,S("buttonBinding"))?,v_profile_351.get(),c.list(&{let mut v_v_356=Vec::new();v_v_356.push(v_buttonId_352.get());v_v_356.push(D(0.0));v_v_356.push(c.get(v_encoded_353.get(),S("actionType"))?);v_v_356.push(c.get(c.get(v_encoded_353.get(),S("data"))?,S("length"))?);v_v_356.extend(c.items(c.get(v_encoded_353.get(),S("data"))?)?);v_v_356})])?)?;
store(&v_confirmed_354,c.call(c.load("m_wlmouse_beast_x_v2",super::m_wlmouse_beast_x_v2::init,"wlmouseDecodeButtonBinding")?,U,&[c.wait(c.method(this,S("request"),&[c.method(c.load("m_drivers_wlmouse_hid",super::m_drivers_wlmouse_hid::init,"PROFILE_READ")?,S("buttonBinding"),&[v_profile_351.get(),v_buttonId_352.get()])?])?)?])?);
if c.truth({let left=B(!c.truth(v_confirmed_354.get()));if !c.truth(left){B(!c.eq(c.get(v_confirmed_354.get(),S("type"))?,c.get(v_binding_350.get(),S("type"))?))}else{left}}){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("The mouse did not accept the binding for "),v_button_349.get(),S(".")])])?);
}}
store(&v_label_355,c.call(c.load("m_wlmouse_beast_x_v2",super::m_wlmouse_beast_x_v2::init,"wlmouseBindingToLabel")?,U,&[v_confirmed_354.get()])?);
if c.truth({let left='v_opt_357: {c.get({let optional=c.get(this,S("lastStatus"))?;if optional.nil(){break 'v_opt_357 U;}optional},S("buttonMappings"))?};if c.truth(left){v_label_355.get()}else{left}}){{

let _=c.method(this,S("patch"),&[c.obj(&[(S("buttonMappings"),{let v_obj_358=c.obj(&[]);c.copy(v_obj_358,c.get(c.get(this,S("lastStatus"))?,S("buttonMappings"))?)?;
c.set(v_obj_358,v_button_349.get(),v_label_355.get())?;v_obj_358})])])?;
}}
return Ok(v_confirmed_354.get());
}
Ok(U)
}
// WLMouseHidClient_resetButtonMappings @ 756
fn v_WLMouseHidClient_resetButtonMappings_359(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

{'v_loop_360: for elem in c.items(c.load("m_wlmouse_beast_x_v2",super::m_wlmouse_beast_x_v2::init,"WLMOUSE_BUTTON_NAMES")?)?{c.step()?;let v_name_361=Cell::new(U);store(&v_name_361,elem);'v_loop_360_next: {{

let _=c.wait(c.method(this,S("setButtonMapping"),&[v_name_361.get(),c.get(c.load("m_wlmouse_beast_x_v2",super::m_wlmouse_beast_x_v2::init,"WLMOUSE_DEFAULT_BUTTON_MAPPINGS")?,v_name_361.get())?])?)?;
}}}}
return Ok({let v_obj_362=c.obj(&[]);c.copy(v_obj_362,c.load("m_wlmouse_beast_x_v2",super::m_wlmouse_beast_x_v2::init,"WLMOUSE_DEFAULT_BUTTON_MAPPINGS")?)?;v_obj_362});
}
Ok(U)
}
// callback @ 766
fn v_callback_367(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(Null)
}
// callback @ 767
fn v_callback_368(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(Null)
}
// callback @ 780
fn v_callback_380(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(Null)
}
// callback @ 809
fn v_callback_387(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(Null)
}
// WLMouseHidClient_readMacros @ 765
fn v_WLMouseHidClient_readMacros_363(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_slots_364=Cell::new(U);
let v_idReply_365=Cell::new(U);
let v_activeIds_366=Cell::new(U);
store(&v_slots_364,c.method(c.global("Array"),S("from"),&[c.obj(&[(S("length"),c.load("m_wlmouse_beast_x_v2",super::m_wlmouse_beast_x_v2::init,"WLMOUSE_BEAST_X_V2_MACRO_SLOTS")?)]),c.func(v_callback_367,false,Some(this),&[])])?);
store(&v_idReply_365,c.wait(c.method(c.method(this,S("request"),&[c.get(c.load("m_drivers_wlmouse_hid",super::m_drivers_wlmouse_hid::init,"READ")?,S("macroIds"))?])?,S("catch"),&[c.func(v_callback_368,false,Some(this),&[])])?)?);
store(&v_activeIds_366,c.new_(c.global("Set"),&[])?);
if c.truth({let left=v_idReply_365.get();if c.truth(left){B(c.cmp(c.get(v_idReply_365.get(),S("length"))?,D(4.0))>=0.0)}else{left}}){{

{let v_index_370=Cell::new(U);store(&v_index_370,D(0.0));'v_loop_369: while c.truth(B(c.cmp(v_index_370.get(),c.load("m_wlmouse_beast_x_v2",super::m_wlmouse_beast_x_v2::init,"WLMOUSE_BEAST_X_V2_MACRO_SLOTS")?)<0.0)){c.step()?;'v_loop_369_next: {{
let v_offset_371=Cell::new(U);
let v_id_372=Cell::new(U);
store(&v_offset_371,c.add(D(4.0),D(c.num(v_index_370.get())*c.num(D(2.0)))));
if c.truth(B(c.cmp(c.add(v_offset_371.get(),D(1.0)),c.get(v_idReply_365.get(),S("length"))?)>=0.0)){break 'v_loop_369;}
store(&v_id_372,D((c.int(D((c.int(c.get(v_idReply_365.get(),v_offset_371.get())?)<<(c.int(D(8.0))&31))as f64))|c.int(c.get(v_idReply_365.get(),c.add(v_offset_371.get(),D(1.0)))?))as f64));
if c.truth({let left=B(c.cmp(v_id_372.get(),D(1.0))>=0.0);if c.truth(left){B(c.cmp(v_id_372.get(),c.load("m_wlmouse_beast_x_v2",super::m_wlmouse_beast_x_v2::init,"WLMOUSE_BEAST_X_V2_MACRO_SLOTS")?)<=0.0)}else{left}}){let _=c.method(v_activeIds_366.get(),S("add"),&[v_id_372.get()])?;}
}}let _={let old=v_index_370.get();let new=c.add(old,D(1.0));store(&v_index_370,new);new};}}
}}
{let v_slot_374=Cell::new(U);store(&v_slot_374,D(1.0));'v_loop_373: while c.truth(B(c.cmp(v_slot_374.get(),c.load("m_wlmouse_beast_x_v2",super::m_wlmouse_beast_x_v2::init,"WLMOUSE_BEAST_X_V2_MACRO_SLOTS")?)<=0.0)){c.step()?;'v_loop_373_next: {{
let v_sizeReply_375=Cell::new(U);
let v_byteLength_376=Cell::new(U);
let v_raw_377=Cell::new(U);
let v_chunkSize_378=Cell::new(U);
let v_name_379=Cell::new(U);
store(&v_sizeReply_375,c.wait(c.method(c.method(this,S("request"),&[c.method(c.load("m_drivers_wlmouse_hid",super::m_drivers_wlmouse_hid::init,"READ")?,S("macroDataSize"),&[v_slot_374.get()])?])?,S("catch"),&[c.func(v_callback_380,false,Some(this),&[])])?)?);
if c.truth({let left=B(!c.truth(v_sizeReply_375.get()));if !c.truth(left){B(c.cmp(c.get(v_sizeReply_375.get(),S("length"))?,D(6.0))<0.0)}else{left}}){break 'v_loop_373_next;}
store(&v_byteLength_376,c.add(c.add(c.add(D(((c.int(D((c.int(c.get(v_sizeReply_375.get(),D(2.0))?)<<(c.int(D(24.0))&31))as f64))as u32)>>(c.int(D(0.0))&31))as f64),D((c.int(c.get(v_sizeReply_375.get(),D(3.0))?)<<(c.int(D(16.0))&31))as f64)),D((c.int(c.get(v_sizeReply_375.get(),D(4.0))?)<<(c.int(D(8.0))&31))as f64)),c.get(v_sizeReply_375.get(),D(5.0))?));
if c.truth(B(c.eq(v_byteLength_376.get(),D(0.0)))){break 'v_loop_373_next;}
store(&v_raw_377,c.new_(c.global("Uint8Array"),&[v_byteLength_376.get()])?);
store(&v_chunkSize_378,D(50.0));
{let v_offset_382=Cell::new(U);store(&v_offset_382,D(0.0));'v_loop_381: while c.truth(B(c.cmp(v_offset_382.get(),v_byteLength_376.get())<0.0)){c.step()?;'v_loop_381_next: {{
let v_count_383=Cell::new(U);
let v_chunkReply_384=Cell::new(U);
store(&v_count_383,c.method(c.global("Math"),S("min"),&[v_chunkSize_378.get(),D(c.num(v_byteLength_376.get())-c.num(v_offset_382.get()))])?);
store(&v_chunkReply_384,c.wait(c.method(this,S("request"),&[c.obj(&[(S("target"),c.get(c.load("m_drivers_wlmouse_hid",super::m_drivers_wlmouse_hid::init,"TARGET")?,S("mouse"))?),
(S("page"),c.get(c.load("m_drivers_wlmouse_hid",super::m_drivers_wlmouse_hid::init,"PAGE")?,S("macros"))?),
(S("command"),D(131.0)),
(S("length"),c.add(D(7.0),v_count_383.get())),
(S("args"),c.list(&[D((c.int(D((c.int(v_slot_374.get())>>(c.int(D(8.0))&31))as f64))&c.int(D(255.0)))as f64),D((c.int(v_slot_374.get())&c.int(D(255.0)))as f64),D((c.int(D(((c.int(v_offset_382.get())as u32)>>(c.int(D(24.0))&31))as f64))&c.int(D(255.0)))as f64),D((c.int(D((c.int(v_offset_382.get())>>(c.int(D(16.0))&31))as f64))&c.int(D(255.0)))as f64),D((c.int(D((c.int(v_offset_382.get())>>(c.int(D(8.0))&31))as f64))&c.int(D(255.0)))as f64),D((c.int(v_offset_382.get())&c.int(D(255.0)))as f64),v_count_383.get()]))])])?)?);
let _=c.method(v_raw_377.get(),S("set"),&[c.method(v_chunkReply_384.get(),S("subarray"),&[D(7.0),c.add(D(7.0),v_count_383.get())])?,v_offset_382.get()])?;
}}let _={let old=v_offset_382.get();let new=c.add(old,v_chunkSize_378.get());store(&v_offset_382,new);new};}}
store(&v_name_379,c.concat(&[S("Macro"),v_slot_374.get(),S("")]));
if c.truth(c.method(v_activeIds_366.get(),S("has"),&[v_slot_374.get()])?){{
let v_nameReply_385=Cell::new(U);
let v_decoded_386=Cell::new(U);
store(&v_nameReply_385,c.wait(c.method(c.method(this,S("request"),&[c.method(c.load("m_drivers_wlmouse_hid",super::m_drivers_wlmouse_hid::init,"READ")?,S("macroName"),&[v_slot_374.get()])?])?,S("catch"),&[c.func(v_callback_387,false,Some(this),&[])])?)?);
store(&v_decoded_386,c.method(this,S("decodeLengthPrefixedName"),&[v_nameReply_385.get()])?);
if c.truth(v_decoded_386.get()){let _={store(&v_name_379,v_decoded_386.get())};}
}}
let _={let obj=v_slots_364.get();let key=D(c.num(v_slot_374.get())-c.num(D(1.0)));c.set(obj,key,c.obj(&[(S("slot"),v_slot_374.get()),
(S("name"),v_name_379.get()),
(S("events"),c.call(c.load("m_wlmouse_beast_x_v2",super::m_wlmouse_beast_x_v2::init,"wlmouseDecodeMacroEvents")?,U,&[v_raw_377.get()])?)]))?};
}}let _={let old=v_slot_374.get();let new=c.add(old,D(1.0));store(&v_slot_374,new);new};}}
return Ok(v_slots_364.get());
}
Ok(U)
}
// WLMouseHidClient_saveMacro @ 818
fn v_WLMouseHidClient_saveMacro_388(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_slot_389=Cell::new(U);
let v_name_390=Cell::new(U);
let v_events_391=Cell::new(U);
store(&v_slot_389,arg(args,0));
store(&v_name_390,arg(args,1));
store(&v_events_391,arg(args,2));
{
let v_trimmedName_392=Cell::new(U);
let v_encoded_393=Cell::new(U);
let v_chunkSize_394=Cell::new(U);
let v_finalName_395=Cell::new(U);
if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_slot_389.get()])?));if !c.truth(left){B(c.cmp(v_slot_389.get(),D(1.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_slot_389.get(),c.load("m_wlmouse_beast_x_v2",super::m_wlmouse_beast_x_v2::init,"WLMOUSE_BEAST_X_V2_MACRO_SLOTS")?)>0.0)}else{left}}){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("Macro slot must be between 1 and "),c.load("m_wlmouse_beast_x_v2",super::m_wlmouse_beast_x_v2::init,"WLMOUSE_BEAST_X_V2_MACRO_SLOTS")?,S(".")])])?);
}}
if c.truth(B(c.eq(c.get(v_events_391.get(),S("length"))?,D(0.0)))){return Err(c.new_(c.global("Error"),&[S("A macro must contain at least one event.")])?);}
store(&v_trimmedName_392,{let left=c.method(v_name_390.get(),S("trim"),&[])?;if !c.truth(left){c.concat(&[S("Macro"),v_slot_389.get(),S("")])}else{left}});
if c.truth(B(c.cmp(c.get(c.method(c.new_(c.global("TextEncoder"),&[])?,S("encode"),&[v_trimmedName_392.get()])?,S("length"))?,D(56.0))>0.0)){{

return Err(c.new_(c.global("Error"),&[S("Macro name must be at most 56 UTF-8 bytes.")])?);
}}
store(&v_encoded_393,c.call(c.load("m_wlmouse_beast_x_v2",super::m_wlmouse_beast_x_v2::init,"wlmouseEncodeMacroEvents")?,U,&[v_events_391.get()])?);
let _=c.wait(c.method(this,S("request"),&[c.obj(&[(S("target"),c.get(c.load("m_drivers_wlmouse_hid",super::m_drivers_wlmouse_hid::init,"TARGET")?,S("mouse"))?),
(S("page"),c.get(c.load("m_drivers_wlmouse_hid",super::m_drivers_wlmouse_hid::init,"PAGE")?,S("macros"))?),
(S("command"),c.get(c.load("m_drivers_wlmouse_hid",super::m_drivers_wlmouse_hid::init,"WRITE")?,S("macroAllocate"))?),
(S("length"),D(6.0)),
(S("args"),c.list(&[D((c.int(D((c.int(v_slot_389.get())>>(c.int(D(8.0))&31))as f64))&c.int(D(255.0)))as f64),D((c.int(v_slot_389.get())&c.int(D(255.0)))as f64),D((c.int(D(((c.int(c.get(v_encoded_393.get(),S("length"))?)as u32)>>(c.int(D(24.0))&31))as f64))&c.int(D(255.0)))as f64),D((c.int(D((c.int(c.get(v_encoded_393.get(),S("length"))?)>>(c.int(D(16.0))&31))as f64))&c.int(D(255.0)))as f64),D((c.int(D((c.int(c.get(v_encoded_393.get(),S("length"))?)>>(c.int(D(8.0))&31))as f64))&c.int(D(255.0)))as f64),D((c.int(c.get(v_encoded_393.get(),S("length"))?)&c.int(D(255.0)))as f64)]))])])?)?;
store(&v_chunkSize_394,D(51.0));
{let v_offset_397=Cell::new(U);store(&v_offset_397,D(0.0));'v_loop_396: while c.truth(B(c.cmp(v_offset_397.get(),c.get(v_encoded_393.get(),S("length"))?)<0.0)){c.step()?;'v_loop_396_next: {{
let v_chunk_398=Cell::new(U);
store(&v_chunk_398,c.method(v_encoded_393.get(),S("subarray"),&[v_offset_397.get(),c.method(c.global("Math"),S("min"),&[c.add(v_offset_397.get(),v_chunkSize_394.get()),c.get(v_encoded_393.get(),S("length"))?])?])?);
let _=c.wait(c.method(this,S("request"),&[c.obj(&[(S("target"),c.get(c.load("m_drivers_wlmouse_hid",super::m_drivers_wlmouse_hid::init,"TARGET")?,S("mouse"))?),
(S("page"),c.get(c.load("m_drivers_wlmouse_hid",super::m_drivers_wlmouse_hid::init,"PAGE")?,S("macros"))?),
(S("command"),c.get(c.load("m_drivers_wlmouse_hid",super::m_drivers_wlmouse_hid::init,"WRITE")?,S("macroData"))?),
(S("length"),c.add(D(7.0),c.get(v_chunk_398.get(),S("length"))?)),
(S("args"),c.list(&{let mut v_v_399=Vec::new();v_v_399.push(D((c.int(D((c.int(v_slot_389.get())>>(c.int(D(8.0))&31))as f64))&c.int(D(255.0)))as f64));v_v_399.push(D((c.int(v_slot_389.get())&c.int(D(255.0)))as f64));v_v_399.push(D((c.int(D(((c.int(v_offset_397.get())as u32)>>(c.int(D(24.0))&31))as f64))&c.int(D(255.0)))as f64));v_v_399.push(D((c.int(D((c.int(v_offset_397.get())>>(c.int(D(16.0))&31))as f64))&c.int(D(255.0)))as f64));v_v_399.push(D((c.int(D((c.int(v_offset_397.get())>>(c.int(D(8.0))&31))as f64))&c.int(D(255.0)))as f64));v_v_399.push(D((c.int(v_offset_397.get())&c.int(D(255.0)))as f64));v_v_399.push(c.get(v_chunk_398.get(),S("length"))?);v_v_399.extend(c.items(v_chunk_398.get())?);v_v_399}))])])?)?;
}}let _={let old=v_offset_397.get();let new=c.add(old,v_chunkSize_394.get());store(&v_offset_397,new);new};}}
store(&v_finalName_395,c.wait(c.method(this,S("setMacroName"),&[v_slot_389.get(),v_name_390.get()])?)?);
return Ok(c.obj(&[(S("slot"),v_slot_389.get()),
(S("name"),v_finalName_395.get()),
(S("events"),c.list(&{let mut v_v_400=Vec::new();v_v_400.extend(c.items(v_events_391.get())?);v_v_400}))]));
}
Ok(U)
}
// WLMouseHidClient_setMacroName @ 866
fn v_WLMouseHidClient_setMacroName_401(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_slot_402=Cell::new(U);
let v_name_403=Cell::new(U);
store(&v_slot_402,arg(args,0));
store(&v_name_403,arg(args,1));
{
let v_trimmed_404=Cell::new(U);
let v_bytes_405=Cell::new(U);
if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_slot_402.get()])?));if !c.truth(left){B(c.cmp(v_slot_402.get(),D(1.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_slot_402.get(),c.load("m_wlmouse_beast_x_v2",super::m_wlmouse_beast_x_v2::init,"WLMOUSE_BEAST_X_V2_MACRO_SLOTS")?)>0.0)}else{left}}){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("Macro slot must be between 1 and "),c.load("m_wlmouse_beast_x_v2",super::m_wlmouse_beast_x_v2::init,"WLMOUSE_BEAST_X_V2_MACRO_SLOTS")?,S(".")])])?);
}}
store(&v_trimmed_404,{let left=c.method(v_name_403.get(),S("trim"),&[])?;if !c.truth(left){c.concat(&[S("Macro"),v_slot_402.get(),S("")])}else{left}});
store(&v_bytes_405,c.method(c.new_(c.global("TextEncoder"),&[])?,S("encode"),&[v_trimmed_404.get()])?);
if c.truth(B(c.cmp(c.get(v_bytes_405.get(),S("length"))?,D(56.0))>0.0)){{

return Err(c.new_(c.global("Error"),&[S("Macro name must be at most 56 UTF-8 bytes.")])?);
}}
let _=c.wait(c.method(this,S("request"),&[c.obj(&[(S("target"),c.get(c.load("m_drivers_wlmouse_hid",super::m_drivers_wlmouse_hid::init,"TARGET")?,S("mouse"))?),
(S("page"),c.get(c.load("m_drivers_wlmouse_hid",super::m_drivers_wlmouse_hid::init,"PAGE")?,S("macros"))?),
(S("command"),c.get(c.load("m_drivers_wlmouse_hid",super::m_drivers_wlmouse_hid::init,"WRITE")?,S("macroName"))?),
(S("length"),c.add(c.get(v_bytes_405.get(),S("length"))?,D(2.0))),
(S("args"),c.list(&{let mut v_v_406=Vec::new();v_v_406.push(v_slot_402.get());v_v_406.push(c.get(v_bytes_405.get(),S("length"))?);v_v_406.extend(c.items(v_bytes_405.get())?);v_v_406}))])])?)?;
return Ok(v_trimmed_404.get());
}
Ok(U)
}
// WLMouseHidClient_deleteMacro @ 884
fn v_WLMouseHidClient_deleteMacro_407(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_slot_408=Cell::new(U);
store(&v_slot_408,arg(args,0));
{

if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_slot_408.get()])?));if !c.truth(left){B(c.cmp(v_slot_408.get(),D(1.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_slot_408.get(),c.load("m_wlmouse_beast_x_v2",super::m_wlmouse_beast_x_v2::init,"WLMOUSE_BEAST_X_V2_MACRO_SLOTS")?)>0.0)}else{left}}){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("Macro slot must be between 1 and "),c.load("m_wlmouse_beast_x_v2",super::m_wlmouse_beast_x_v2::init,"WLMOUSE_BEAST_X_V2_MACRO_SLOTS")?,S(".")])])?);
}}
let _=c.wait(c.method(this,S("request"),&[c.obj(&[(S("target"),c.get(c.load("m_drivers_wlmouse_hid",super::m_drivers_wlmouse_hid::init,"TARGET")?,S("mouse"))?),
(S("page"),c.get(c.load("m_drivers_wlmouse_hid",super::m_drivers_wlmouse_hid::init,"PAGE")?,S("macros"))?),
(S("command"),c.get(c.load("m_drivers_wlmouse_hid",super::m_drivers_wlmouse_hid::init,"WRITE")?,S("macroDelete"))?),
(S("length"),D(2.0)),
(S("args"),c.list(&[D((c.int(D((c.int(v_slot_408.get())>>(c.int(D(8.0))&31))as f64))&c.int(D(255.0)))as f64),D((c.int(v_slot_408.get())&c.int(D(255.0)))as f64)]))])])?)?;
}
Ok(U)
}
// callback @ 901
fn v_callback_415(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(Null)
}
// callback @ 902
fn v_callback_416(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(Null)
}
// callback @ 903
fn v_callback_417(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(Null)
}
// WLMouseHidClient_readDongleScreen @ 899
fn v_WLMouseHidClient_readDongleScreen_409(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_has512_410=Cell::new(U);
let v_stateReply_411=Cell::new(U);
let v_screenReply_412=Cell::new(U);
let v_doubleTapReply_413=Cell::new(U);
let v_status_414=Cell::new(U);
store(&v_has512_410,c.wait(c.method(this,S("ensureLcd512Device"),&[])?)?);
store(&v_stateReply_411,c.wait(c.method(c.method(this,S("lcdRequest"),&[c.get(c.load("m_drivers_wlmouse_hid",super::m_drivers_wlmouse_hid::init,"LCD_CMD")?,S("getLcdState"))?,D(1.0),c.list(&[])])?,S("catch"),&[c.func(v_callback_415,false,Some(this),&[])])?)?);
store(&v_screenReply_412,c.wait(c.method(c.method(this,S("lcdRequest"),&[c.get(c.load("m_drivers_wlmouse_hid",super::m_drivers_wlmouse_hid::init,"LCD_CMD")?,S("getDefaultScreen"))?,D(1.0),c.list(&[])])?,S("catch"),&[c.func(v_callback_416,false,Some(this),&[])])?)?);
store(&v_doubleTapReply_413,c.wait(c.method(c.method(this,S("lcdRequest"),&[c.get(c.load("m_drivers_wlmouse_hid",super::m_drivers_wlmouse_hid::init,"LCD_CMD")?,S("getDoubleTap"))?,D(3.0),c.list(&[D(0.0),D(1.0)])])?,S("catch"),&[c.func(v_callback_417,false,Some(this),&[])])?)?);
if c.truth({let left={let left=B(!c.truth(v_stateReply_411.get()));if c.truth(left){B(!c.truth(v_screenReply_412.get()))}else{left}};if c.truth(left){B(!c.truth(v_doubleTapReply_413.get()))}else{left}}){{

return Err(c.new_(c.global("Error"),&[S("The dongle did not answer any LCD screen status commands.")])?);
}}
store(&v_status_414,c.obj(&[(S("enabled"),{if c.truth(v_stateReply_411.get()){B(!c.eq({let left=c.get(v_stateReply_411.get(),D(0.0))?;if left.nil(){D(0.0)}else{left}},D(0.0)))}else{B(true)}}),
(S("defaultScreen"),c.call(c.load("m_wlmouse_beast_x_v2",super::m_wlmouse_beast_x_v2::init,"wlmouseDecodeDongleDefaultScreen")?,U,&[{let left='v_opt_418: {c.get({let optional=v_screenReply_412.get();if optional.nil(){break 'v_opt_418 U;}optional},D(0.0))?};if left.nil(){D(1.0)}else{left}}])?),
(S("doubleTapEnabled"),{if c.truth(v_doubleTapReply_413.get()){B(c.eq({let left=c.get(v_doubleTapReply_413.get(),D(0.0))?;if left.nil(){D(0.0)}else{left}},D(1.0)))}else{B(false)}}),
(S("width"),c.get(c.load("m_wlmouse_beast_x_v2",super::m_wlmouse_beast_x_v2::init,"WLMOUSE_BEAST_X_V2_SCREEN")?,S("width"))?),
(S("height"),c.get(c.load("m_wlmouse_beast_x_v2",super::m_wlmouse_beast_x_v2::init,"WLMOUSE_BEAST_X_V2_SCREEN")?,S("height"))?),
(S("hasHighSpeedChannel"),v_has512_410.get())]));
let _=c.method(this,S("patchWLMouse"),&[c.obj(&[(S("dongleScreen"),v_status_414.get())])])?;
return Ok(v_status_414.get());
}
Ok(U)
}
// WLMouseHidClient_setDongleScreenEnabled @ 918
fn v_WLMouseHidClient_setDongleScreenEnabled_419(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_enabled_420=Cell::new(U);
store(&v_enabled_420,arg(args,0));
{
let v_confirmed_421=Cell::new(U);
let _=c.wait(c.method(this,S("lcdRequest"),&[c.get(c.load("m_drivers_wlmouse_hid",super::m_drivers_wlmouse_hid::init,"LCD_CMD")?,S("setLcdState"))?,D(1.0),c.list(&[{if c.truth(v_enabled_420.get()){D(1.0)}else{D(0.0)}}])])?)?;
store(&v_confirmed_421,B(!c.eq({let left=c.get(c.wait(c.method(this,S("lcdRequest"),&[c.get(c.load("m_drivers_wlmouse_hid",super::m_drivers_wlmouse_hid::init,"LCD_CMD")?,S("getLcdState"))?,D(1.0),c.list(&[])])?)?,D(0.0))?;if left.nil(){D(0.0)}else{left}},D(0.0))));
if c.truth(B(!c.eq(v_confirmed_421.get(),v_enabled_420.get()))){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("The dongle left its screen "),{if c.truth(v_confirmed_421.get()){S("on")}else{S("off")}},S(".")])])?);
}}
if c.truth('v_opt_422: {c.get({let optional=c.get({let optional=c.get(this,S("lastStatus"))?;if optional.nil(){break 'v_opt_422 U;}optional},S("wlmouse"))?;if optional.nil(){break 'v_opt_422 U;}optional},S("dongleScreen"))?}){{

let _=c.method(this,S("patchWLMouse"),&[c.obj(&[(S("dongleScreen"),{let v_obj_423=c.obj(&[]);c.copy(v_obj_423,c.get(c.get(c.get(this,S("lastStatus"))?,S("wlmouse"))?,S("dongleScreen"))?)?;
c.set(v_obj_423,S("enabled"),v_confirmed_421.get())?;v_obj_423})])])?;
}}
return Ok(v_confirmed_421.get());
}
Ok(U)
}
// WLMouseHidClient_setDongleDefaultScreen @ 929
fn v_WLMouseHidClient_setDongleDefaultScreen_424(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_screen_425=Cell::new(U);
store(&v_screen_425,arg(args,0));
{
let v_code_426=Cell::new(U);
let v_confirmed_427=Cell::new(U);
store(&v_code_426,c.get(c.load("m_wlmouse_beast_x_v2",super::m_wlmouse_beast_x_v2::init,"WLMOUSE_DONGLE_DEFAULT_SCREEN")?,v_screen_425.get())?);
let _=c.wait(c.method(this,S("lcdRequest"),&[c.get(c.load("m_drivers_wlmouse_hid",super::m_drivers_wlmouse_hid::init,"LCD_CMD")?,S("setDefaultScreen"))?,D(1.0),c.list(&[v_code_426.get()])])?)?;
store(&v_confirmed_427,c.call(c.load("m_wlmouse_beast_x_v2",super::m_wlmouse_beast_x_v2::init,"wlmouseDecodeDongleDefaultScreen")?,U,&[{let left=c.get(c.wait(c.method(this,S("lcdRequest"),&[c.get(c.load("m_drivers_wlmouse_hid",super::m_drivers_wlmouse_hid::init,"LCD_CMD")?,S("getDefaultScreen"))?,D(1.0),c.list(&[])])?)?,D(0.0))?;if left.nil(){D(1.0)}else{left}}])?);
if c.truth(B(!c.eq(v_confirmed_427.get(),v_screen_425.get()))){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("The dongle kept its default screen on \""),v_confirmed_427.get(),S("\" instead of \""),v_screen_425.get(),S("\".")])])?);
}}
if c.truth('v_opt_428: {c.get({let optional=c.get({let optional=c.get(this,S("lastStatus"))?;if optional.nil(){break 'v_opt_428 U;}optional},S("wlmouse"))?;if optional.nil(){break 'v_opt_428 U;}optional},S("dongleScreen"))?}){{

let _=c.method(this,S("patchWLMouse"),&[c.obj(&[(S("dongleScreen"),{let v_obj_429=c.obj(&[]);c.copy(v_obj_429,c.get(c.get(c.get(this,S("lastStatus"))?,S("wlmouse"))?,S("dongleScreen"))?)?;
c.set(v_obj_429,S("defaultScreen"),v_confirmed_427.get())?;v_obj_429})])])?;
}}
return Ok(v_confirmed_427.get());
}
Ok(U)
}
// WLMouseHidClient_setDongleDoubleTap @ 941
fn v_WLMouseHidClient_setDongleDoubleTap_430(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_enabled_431=Cell::new(U);
store(&v_enabled_431,arg(args,0));
{
let v_confirmed_432=Cell::new(U);
let _=c.wait(c.method(this,S("lcdRequest"),&[c.get(c.load("m_drivers_wlmouse_hid",super::m_drivers_wlmouse_hid::init,"LCD_CMD")?,S("setDoubleTap"))?,D(3.0),c.list(&[{if c.truth(v_enabled_431.get()){D(1.0)}else{D(0.0)}},D(1.0),D(2.0)])])?)?;
store(&v_confirmed_432,B(c.eq({let left=c.get(c.wait(c.method(this,S("lcdRequest"),&[c.get(c.load("m_drivers_wlmouse_hid",super::m_drivers_wlmouse_hid::init,"LCD_CMD")?,S("getDoubleTap"))?,D(3.0),c.list(&[D(0.0),D(1.0)])])?)?,D(0.0))?;if left.nil(){D(0.0)}else{left}},D(1.0))));
if c.truth(B(!c.eq(v_confirmed_432.get(),v_enabled_431.get()))){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("The dongle left touchscreen double-tap "),{if c.truth(v_confirmed_432.get()){S("on")}else{S("off")}},S(".")])])?);
}}
if c.truth('v_opt_433: {c.get({let optional=c.get({let optional=c.get(this,S("lastStatus"))?;if optional.nil(){break 'v_opt_433 U;}optional},S("wlmouse"))?;if optional.nil(){break 'v_opt_433 U;}optional},S("dongleScreen"))?}){{

let _=c.method(this,S("patchWLMouse"),&[c.obj(&[(S("dongleScreen"),{let v_obj_434=c.obj(&[]);c.copy(v_obj_434,c.get(c.get(c.get(this,S("lastStatus"))?,S("wlmouse"))?,S("dongleScreen"))?)?;
c.set(v_obj_434,S("doubleTapEnabled"),v_confirmed_432.get())?;v_obj_434})])])?;
}}
return Ok(v_confirmed_432.get());
}
Ok(U)
}
// callback @ 960
fn v_callback_443(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_sum_444=Cell::new(U);
let v_image_445=Cell::new(U);
store(&v_sum_444,arg(args,0));
store(&v_image_445,arg(args,1));
Ok(c.add(v_sum_444.get(),c.get(c.get(v_image_445.get(),S("data"))?,S("length"))?))
}
// callback @ 966
fn v_callback_446(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_use512_439=caps[0];
let v_image_447=Cell::new(U);
store(&v_image_447,arg(args,0));
Ok(c.call(c.load("m_wlmouse_beast_x_v2",super::m_wlmouse_beast_x_v2::init,"wlmouseEncodeDongleImagePackets")?,U,&[v_image_447.get(),c.val(v_use512_439)])?)
}
// callback @ 967
fn v_callback_448(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_sum_449=Cell::new(U);
let v_list_450=Cell::new(U);
store(&v_sum_449,arg(args,0));
store(&v_list_450,arg(args,1));
Ok(c.add(v_sum_449.get(),c.get(v_list_450.get(),S("length"))?))
}
// WLMouseHidClient_uploadDongleImages @ 956
fn v_WLMouseHidClient_uploadDongleImages_435(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_images_436=Cell::new(U);
let v_onProgress_437=Cell::new(U);
store(&v_images_436,arg(args,0));
store(&v_onProgress_437,arg(args,1));
{
let v_totalBytes_438=Cell::new(U);
let v_use512_439=c.slot(U);
let v_allPackets_440=Cell::new(U);
let v_totalPackets_441=Cell::new(U);
let v_sentPackets_442=Cell::new(U);
if c.truth({let left=B(c.eq(c.get(v_images_436.get(),S("length"))?,D(0.0)));if !c.truth(left){B(c.cmp(c.get(v_images_436.get(),S("length"))?,c.get(c.load("m_wlmouse_beast_x_v2",super::m_wlmouse_beast_x_v2::init,"WLMOUSE_BEAST_X_V2_SCREEN")?,S("maxSlots"))?)>0.0)}else{left}}){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("Dongle screen accepts between 1 and "),c.get(c.load("m_wlmouse_beast_x_v2",super::m_wlmouse_beast_x_v2::init,"WLMOUSE_BEAST_X_V2_SCREEN")?,S("maxSlots"))?,S(" images.")])])?);
}}
store(&v_totalBytes_438,c.method(v_images_436.get(),S("reduce"),&[c.func(v_callback_443,false,Some(this),&[]),D(0.0)])?);
if c.truth(B(c.cmp(v_totalBytes_438.get(),c.get(c.load("m_wlmouse_beast_x_v2",super::m_wlmouse_beast_x_v2::init,"WLMOUSE_BEAST_X_V2_SCREEN")?,S("maxBytes"))?)>0.0)){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("Total image size ("),v_totalBytes_438.get(),S(" bytes) exceeds the dongle's "),c.get(c.load("m_wlmouse_beast_x_v2",super::m_wlmouse_beast_x_v2::init,"WLMOUSE_BEAST_X_V2_SCREEN")?,S("maxBytes"))?,S(" byte limit.")])])?);
}}
c.assign(v_use512_439,c.wait(c.method(this,S("ensureLcd512Device"),&[])?)?);
let _=c.wait(c.method(this,S("lcdRequest"),&[c.get(c.load("m_drivers_wlmouse_hid",super::m_drivers_wlmouse_hid::init,"LCD_CMD")?,S("locateImage"))?,D(1.0),c.list(&[D(2.0)])])?)?;
store(&v_allPackets_440,c.method(v_images_436.get(),S("map"),&[c.func(v_callback_446,false,Some(this),&[v_use512_439])])?);
store(&v_totalPackets_441,c.method(v_allPackets_440.get(),S("reduce"),&[c.func(v_callback_448,false,Some(this),&[]),D(0.0)])?);
store(&v_sentPackets_442,D(0.0));
{'v_loop_451: for elem in c.items(v_allPackets_440.get())?{c.step()?;let v_packets_452=Cell::new(U);store(&v_packets_452,elem);'v_loop_451_next: {{

{'v_loop_453: for elem in c.items(v_packets_452.get())?{c.step()?;let v_packet_454=Cell::new(U);store(&v_packet_454,elem);'v_loop_453_next: {{

let _=c.wait(c.method(this,S("lcdRawExchange"),&[v_packet_454.get(),c.val(v_use512_439)])?)?;
let _={let old=v_sentPackets_442.get();let new=c.add(old,D(1.0));store(&v_sentPackets_442,new);new};
let _='v_opt_455: {c.call({let optional=v_onProgress_437.get();if optional.nil(){break 'v_opt_455 U;}optional},U,&[D(c.num(v_sentPackets_442.get())/c.num(v_totalPackets_441.get()))])?};
}}}}
let _=c.wait(c.method(this,S("lcdRequest"),&[c.get(c.load("m_drivers_wlmouse_hid",super::m_drivers_wlmouse_hid::init,"LCD_CMD")?,S("readImageVerify"))?,D(5.0),c.list(&[D(0.0),D(0.0),D(0.0),D(0.0),D(9.0)])])?)?;
}}}}
let _=c.wait(c.method(this,S("lcdRequest"),&[c.get(c.load("m_drivers_wlmouse_hid",super::m_drivers_wlmouse_hid::init,"LCD_CMD")?,S("finishUpdate"))?,D(1.0),c.list(&[])])?)?;
}
Ok(U)
}
// WLMouseHidClient_readDongleImages @ 980
fn v_WLMouseHidClient_readDongleImages_456(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_onProgress_457=Cell::new(U);
store(&v_onProgress_457,arg(args,0));
{
let v_use512_458=Cell::new(U);
let v_countReply_459=Cell::new(U);
let v_rawCount_460=Cell::new(U);
let v_count_461=Cell::new(U);
let v_chunkSize_462=Cell::new(U);
let v_images_463=Cell::new(U);
store(&v_use512_458,c.wait(c.method(this,S("ensureLcd512Device"),&[])?)?);
store(&v_countReply_459,c.wait(c.method(this,S("lcdRequest"),&[c.get(c.load("m_drivers_wlmouse_hid",super::m_drivers_wlmouse_hid::init,"LCD_CMD")?,S("getImageCount"))?,D(1.0),c.list(&[D(2.0)])])?)?);
store(&v_rawCount_460,{let left=c.get(v_countReply_459.get(),D(1.0))?;if left.nil(){D(0.0)}else{left}});
if c.truth({let left=B(c.eq(v_rawCount_460.get(),D(0.0)));if !c.truth(left){B(c.eq(v_rawCount_460.get(),D(255.0)))}else{left}}){return Ok(c.list(&[]));}
store(&v_count_461,c.method(c.global("Math"),S("min"),&[v_rawCount_460.get(),D(8.0)])?);
store(&v_chunkSize_462,{if c.truth(v_use512_458.get()){c.get(c.load("m_wlmouse_beast_x_v2",super::m_wlmouse_beast_x_v2::init,"WLMOUSE_BEAST_X_V2_SCREEN")?,S("readChunk512"))?}else{c.get(c.load("m_wlmouse_beast_x_v2",super::m_wlmouse_beast_x_v2::init,"WLMOUSE_BEAST_X_V2_SCREEN")?,S("readChunk64"))?}});
store(&v_images_463,c.list(&[]));
{let v_slot_465=Cell::new(U);store(&v_slot_465,D(1.0));'v_loop_464: while c.truth(B(c.cmp(v_slot_465.get(),v_count_461.get())<=0.0)){c.step()?;'v_loop_464_next: {{
let v_headerReply_466=Cell::new(U);
let v_size_467=Cell::new(U);
let v_width_468=Cell::new(U);
let v_height_469=Cell::new(U);
let v_format_470=Cell::new(U);
let v_data_471=Cell::new(U);
let v_chunks_472=Cell::new(U);
store(&v_headerReply_466,c.wait(c.method(this,S("lcdRequest"),&[c.get(c.load("m_drivers_wlmouse_hid",super::m_drivers_wlmouse_hid::init,"LCD_CMD")?,S("readImageChunk"))?,{if c.truth(v_use512_458.get()){D(255.0)}else{D(11.0)}},c.list(&[D(0.0),v_slot_465.get()])])?)?);
store(&v_size_467,c.add(c.add(c.add(D(((c.int(D((c.int(c.get(v_headerReply_466.get(),D(2.0))?)<<(c.int(D(24.0))&31))as f64))as u32)>>(c.int(D(0.0))&31))as f64),D((c.int(c.get(v_headerReply_466.get(),D(3.0))?)<<(c.int(D(16.0))&31))as f64)),D((c.int(c.get(v_headerReply_466.get(),D(4.0))?)<<(c.int(D(8.0))&31))as f64)),c.get(v_headerReply_466.get(),D(5.0))?));
store(&v_width_468,D((c.int(D((c.int(c.get(v_headerReply_466.get(),D(6.0))?)<<(c.int(D(8.0))&31))as f64))|c.int(c.get(v_headerReply_466.get(),D(7.0))?))as f64));
store(&v_height_469,D((c.int(D((c.int(c.get(v_headerReply_466.get(),D(8.0))?)<<(c.int(D(8.0))&31))as f64))|c.int(c.get(v_headerReply_466.get(),D(9.0))?))as f64));
store(&v_format_470,c.call(c.load("m_wlmouse_beast_x_v2",super::m_wlmouse_beast_x_v2::init,"wlmouseDecodeImageFormat")?,U,&[c.get(v_headerReply_466.get(),D(10.0))?])?);
store(&v_data_471,c.new_(c.global("Uint8Array"),&[v_size_467.get()])?);
store(&v_chunks_472,c.method(c.global("Math"),S("ceil"),&[D(c.num(v_size_467.get())/c.num(v_chunkSize_462.get()))])?);
{let v_chunkIndex_474=Cell::new(U);store(&v_chunkIndex_474,D(0.0));'v_loop_473: while c.truth(B(c.cmp(v_chunkIndex_474.get(),v_chunks_472.get())<0.0)){c.step()?;'v_loop_473_next: {{
let v_offset_475=Cell::new(U);
let v_length_476=Cell::new(U);
let v_reply_477=Cell::new(U);
store(&v_offset_475,D(c.num(v_chunkIndex_474.get())*c.num(v_chunkSize_462.get())));
store(&v_length_476,c.method(c.global("Math"),S("min"),&[v_chunkSize_462.get(),D(c.num(v_size_467.get())-c.num(v_offset_475.get()))])?);
store(&v_reply_477,c.wait(c.method(this,S("lcdRequest"),&[c.get(c.load("m_drivers_wlmouse_hid",super::m_drivers_wlmouse_hid::init,"LCD_CMD")?,S("readImageChunk"))?,{if c.truth(v_use512_458.get()){D(255.0)}else{c.add(v_length_476.get(),D(6.0))}},c.list(&[D(1.0),v_slot_465.get(),D((c.int(D(((c.int(v_offset_475.get())as u32)>>(c.int(D(24.0))&31))as f64))&c.int(D(255.0)))as f64),D((c.int(D((c.int(v_offset_475.get())>>(c.int(D(16.0))&31))as f64))&c.int(D(255.0)))as f64),D((c.int(D((c.int(v_offset_475.get())>>(c.int(D(8.0))&31))as f64))&c.int(D(255.0)))as f64),D((c.int(v_offset_475.get())&c.int(D(255.0)))as f64)])])?)?);
let _=c.method(v_data_471.get(),S("set"),&[c.method(v_reply_477.get(),S("subarray"),&[D(6.0),c.add(D(6.0),v_length_476.get())])?,v_offset_475.get()])?;
let _='v_opt_478: {c.call({let optional=v_onProgress_457.get();if optional.nil(){break 'v_opt_478 U;}optional},U,&[D(c.num(c.add(D(c.num(v_slot_465.get())-c.num(D(1.0))),D(c.num(c.add(v_chunkIndex_474.get(),D(1.0)))/c.num(c.method(c.global("Math"),S("max"),&[v_chunks_472.get(),D(1.0)])?))))/c.num(v_count_461.get()))])?};
}}let _={let old=v_chunkIndex_474.get();let new=c.add(old,D(1.0));store(&v_chunkIndex_474,new);new};}}
let _=c.method(v_images_463.get(),S("push"),&[c.obj(&[(S("width"),v_width_468.get()),
(S("height"),v_height_469.get()),
(S("format"),v_format_470.get()),
(S("data"),v_data_471.get())])])?;
}}let _={let old=v_slot_465.get();let new=c.add(old,D(1.0));store(&v_slot_465,new);new};}}
return Ok(v_images_463.get());
}
Ok(U)
}
// WLMouseHidClient_deleteDongleImages @ 1019
fn v_WLMouseHidClient_deleteDongleImages_479(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

let _=c.wait(c.method(this,S("lcdRequest"),&[c.get(c.load("m_drivers_wlmouse_hid",super::m_drivers_wlmouse_hid::init,"LCD_CMD")?,S("deleteImages"))?,D(1.0),c.list(&[D(2.0)])])?)?;
}
Ok(U)
}
// WLMouseHidClient_setFlag @ 1022
fn v_WLMouseHidClient_setFlag_480(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_command_481=Cell::new(U);
let v_read_482=Cell::new(U);
let v_enabled_483=Cell::new(U);
let v_field_484=Cell::new(U);
let v_label_485=Cell::new(U);
let v_page_486=Cell::new(U);
store(&v_command_481,arg(args,0));
store(&v_read_482,arg(args,1));
store(&v_enabled_483,arg(args,2));
store(&v_field_484,arg(args,3));
store(&v_label_485,arg(args,4));
let v_v_487=arg(args,5);store(&v_page_486,if v_v_487.undef(){c.get(c.load("m_drivers_wlmouse_hid",super::m_drivers_wlmouse_hid::init,"PAGE")?,S("profile"))?}else{v_v_487});
{
let v_profile_488=Cell::new(U);
let v_confirmed_489=Cell::new(U);
store(&v_profile_488,c.wait(c.method(this,S("currentProfile"),&[])?)?);
let _=c.wait(c.method(this,S("write"),&[v_page_486.get(),v_command_481.get(),v_profile_488.get(),c.list(&[{if c.truth(v_enabled_483.get()){D(1.0)}else{D(0.0)}}])])?)?;
store(&v_confirmed_489,B(c.eq(c.get(c.wait(c.method(this,S("request"),&[c.call(v_read_482.get(),U,&[v_profile_488.get()])?])?)?,D(1.0))?,D(1.0))));
if c.truth(B(!c.eq(v_confirmed_489.get(),v_enabled_483.get()))){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("The mouse left "),v_label_485.get(),S(" "),{if c.truth(v_confirmed_489.get()){S("on")}else{S("off")}},S(".")])])?);
}}
let _=c.method(this,S("patch"),&[c.obj(&[(v_field_484.get(),v_confirmed_489.get())])])?;
return Ok(v_confirmed_489.get());
}
Ok(U)
}
// WLMouseHidClient_setDebounceTime @ 1032
fn v_WLMouseHidClient_setDebounceTime_490(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_milliseconds_491=Cell::new(U);
store(&v_milliseconds_491,arg(args,0));
{
let v_profile_492=Cell::new(U);
let v_confirmed_493=Cell::new(U);
if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_milliseconds_491.get()])?));if !c.truth(left){B(c.cmp(v_milliseconds_491.get(),D(0.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_milliseconds_491.get(),c.load("m_drivers_wlmouse_hid",super::m_drivers_wlmouse_hid::init,"DEBOUNCE_MAX_MS")?)>0.0)}else{left}}){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("Debounce must be a whole number of milliseconds between 0 and "),c.load("m_drivers_wlmouse_hid",super::m_drivers_wlmouse_hid::init,"DEBOUNCE_MAX_MS")?,S(".")])])?);
}}
store(&v_profile_492,c.wait(c.method(this,S("currentProfile"),&[])?)?);
let _=c.wait(c.method(this,S("write"),&[c.get(c.load("m_drivers_wlmouse_hid",super::m_drivers_wlmouse_hid::init,"PAGE")?,S("device"))?,c.get(c.load("m_drivers_wlmouse_hid",super::m_drivers_wlmouse_hid::init,"WRITE")?,S("debounce"))?,v_profile_492.get(),c.list(&[v_milliseconds_491.get()])])?)?;
store(&v_confirmed_493,c.get(c.wait(c.method(this,S("request"),&[c.method(c.load("m_drivers_wlmouse_hid",super::m_drivers_wlmouse_hid::init,"PROFILE_READ")?,S("debounce"),&[v_profile_492.get()])?])?)?,D(1.0))?);
if c.truth(B(!c.eq(v_confirmed_493.get(),v_milliseconds_491.get()))){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("The mouse kept "),v_confirmed_493.get(),S(" ms of debounce instead of "),v_milliseconds_491.get(),S(" ms.")])])?);
}}
let _=c.method(this,S("patch"),&[c.obj(&[(S("debounceMs"),v_confirmed_493.get())])])?;
return Ok(v_confirmed_493.get());
}
Ok(U)
}
// WLMouseHidClient_setSleepTimeout @ 1045
fn v_WLMouseHidClient_setSleepTimeout_494(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_seconds_495=Cell::new(U);
store(&v_seconds_495,arg(args,0));
{
let v_profile_496=Cell::new(U);
let v_reply_497=Cell::new(U);
let v_confirmed_498=Cell::new(U);
if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_seconds_495.get()])?));if !c.truth(left){B(c.cmp(v_seconds_495.get(),D(0.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_seconds_495.get(),c.load("m_drivers_wlmouse_hid",super::m_drivers_wlmouse_hid::init,"SLEEP_DISABLED")?)>0.0)}else{left}}){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("The sleep timeout must be a whole number of seconds between 0 and "),c.load("m_drivers_wlmouse_hid",super::m_drivers_wlmouse_hid::init,"SLEEP_DISABLED")?,S(".")])])?);
}}
store(&v_profile_496,c.wait(c.method(this,S("currentProfile"),&[])?)?);
let _=c.wait(c.method(this,S("write"),&[c.get(c.load("m_drivers_wlmouse_hid",super::m_drivers_wlmouse_hid::init,"PAGE")?,S("device"))?,c.get(c.load("m_drivers_wlmouse_hid",super::m_drivers_wlmouse_hid::init,"WRITE")?,S("sleepTimeout"))?,v_profile_496.get(),c.list(&[D((c.int(D((c.int(v_seconds_495.get())>>(c.int(D(8.0))&31))as f64))&c.int(D(255.0)))as f64),D((c.int(v_seconds_495.get())&c.int(D(255.0)))as f64)])])?)?;
store(&v_reply_497,c.wait(c.method(this,S("request"),&[c.method(c.load("m_drivers_wlmouse_hid",super::m_drivers_wlmouse_hid::init,"PROFILE_READ")?,S("sleepTimeout"),&[v_profile_496.get()])?])?)?);
store(&v_confirmed_498,D((c.int(D((c.int(c.get(v_reply_497.get(),D(1.0))?)<<(c.int(D(8.0))&31))as f64))|c.int(c.get(v_reply_497.get(),D(2.0))?))as f64));
if c.truth(B(!c.eq(v_confirmed_498.get(),v_seconds_495.get()))){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("The mouse kept a "),v_confirmed_498.get(),S(" second sleep timeout instead of "),v_seconds_495.get(),S(" seconds.")])])?);
}}
let _=c.method(this,S("patch"),&[c.obj(&[(S("sleepTimeout"),c.method(this,S("decodeSleepTimeout"),&[v_reply_497.get()])?)])])?;
return Ok(v_confirmed_498.get());
}
Ok(U)
}
// WLMouseHidClient_setDpi @ 1059
fn v_WLMouseHidClient_setDpi_499(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_dpi_500=Cell::new(U);
let v_dpiY_501=Cell::new(U);
store(&v_dpi_500,arg(args,0));
let v_v_502=arg(args,1);store(&v_dpiY_501,if v_v_502.undef(){v_dpi_500.get()}else{v_v_502});
{
let v_profile_503=Cell::new(U);
let v_stages_504=Cell::new(U);
let v_active_505=Cell::new(U);
let v_confirmed_506=Cell::new(U);
let _=c.method(this,S("assertDpi"),&[v_dpi_500.get()])?;
let _=c.method(this,S("assertDpi"),&[v_dpiY_501.get()])?;
store(&v_profile_503,c.wait(c.method(this,S("currentProfile"),&[])?)?);
store(&v_stages_504,c.wait(c.method(this,S("readStages"),&[v_profile_503.get()])?)?);
store(&v_active_505,c.method(this,S("stageIndex"),&[c.get(c.wait(c.method(this,S("request"),&[c.method(c.load("m_drivers_wlmouse_hid",super::m_drivers_wlmouse_hid::init,"PROFILE_READ")?,S("activeStage"),&[v_profile_503.get()])?])?)?,D(1.0))?,c.get(v_stages_504.get(),S("length"))?])?);
if c.truth(B(!c.truth(c.get(v_stages_504.get(),v_active_505.get())?))){return Err(c.new_(c.global("Error"),&[S("The mouse did not report any DPI stages.")])?);}
let _={let obj=v_stages_504.get();let key=v_active_505.get();c.set(obj,key,c.obj(&[(S("x"),v_dpi_500.get()),
(S("y"),v_dpiY_501.get())]))?};
store(&v_confirmed_506,c.get(c.wait(c.method(this,S("writeStages"),&[v_profile_503.get(),v_stages_504.get()])?)?,v_active_505.get())?);
if c.truth({let left={let left=B(!c.truth(v_confirmed_506.get()));if !c.truth(left){B(!c.eq(c.get(v_confirmed_506.get(),S("x"))?,v_dpi_500.get()))}else{left}};if !c.truth(left){B(!c.eq(c.get(v_confirmed_506.get(),S("y"))?,v_dpiY_501.get()))}else{left}}){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("The mouse kept "),{if c.truth(v_confirmed_506.get()){c.method(c.get(v_confirmed_506.get(),S("x"))?,S("toLocaleString"),&[S("en-US")])?}else{S("an unknown")}},S(" DPI instead of "),c.method(v_dpi_500.get(),S("toLocaleString"),&[S("en-US")])?,S(".")])])?);
}}
return Ok(c.get(v_confirmed_506.get(),S("x"))?);
}
Ok(U)
}
// WLMouseHidClient_setDpiStageValue @ 1074
fn v_WLMouseHidClient_setDpiStageValue_507(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_stage_508=Cell::new(U);
let v_dpi_509=Cell::new(U);
let v_dpiY_510=Cell::new(U);
store(&v_stage_508,arg(args,0));
store(&v_dpi_509,arg(args,1));
store(&v_dpiY_510,arg(args,2));
{
let v_profile_511=Cell::new(U);
let v_stages_512=Cell::new(U);
let v_entry_513=Cell::new(U);
let v_confirmed_514=Cell::new(U);
let _=c.method(this,S("assertDpi"),&[v_dpi_509.get()])?;
if c.truth(B(!c.eq(v_dpiY_510.get(),U))){let _=c.method(this,S("assertDpi"),&[v_dpiY_510.get()])?;}
store(&v_profile_511,c.wait(c.method(this,S("currentProfile"),&[])?)?);
store(&v_stages_512,c.wait(c.method(this,S("readStages"),&[v_profile_511.get()])?)?);
store(&v_entry_513,c.get(v_stages_512.get(),v_stage_508.get())?);
if c.truth(B(!c.truth(v_entry_513.get()))){return Err(c.new_(c.global("Error"),&[c.concat(&[S("This mouse does not have a DPI stage "),c.add(v_stage_508.get(),D(1.0)),S(".")])])?);}
let _={let obj=v_stages_512.get();let key=v_stage_508.get();c.set(obj,key,c.obj(&[(S("x"),v_dpi_509.get()),
(S("y"),{let left=v_dpiY_510.get();if left.nil(){{if c.truth(B(c.eq(c.get(v_entry_513.get(),S("y"))?,c.get(v_entry_513.get(),S("x"))?))){v_dpi_509.get()}else{c.get(v_entry_513.get(),S("y"))?}}}else{left}})]))?};
store(&v_confirmed_514,c.get(c.wait(c.method(this,S("writeStages"),&[v_profile_511.get(),v_stages_512.get()])?)?,v_stage_508.get())?);
if c.truth({let left={let left=B(!c.truth(v_confirmed_514.get()));if !c.truth(left){B(!c.eq(c.get(v_confirmed_514.get(),S("x"))?,v_dpi_509.get()))}else{left}};if !c.truth(left){{let left=B(!c.eq(v_dpiY_510.get(),U));if c.truth(left){B(!c.eq(c.get(v_confirmed_514.get(),S("y"))?,v_dpiY_510.get()))}else{left}}}else{left}}){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("The mouse kept "),{if c.truth(v_confirmed_514.get()){c.method(c.get(v_confirmed_514.get(),S("x"))?,S("toLocaleString"),&[S("en-US")])?}else{S("an unknown")}},S(" DPI on stage "),c.add(v_stage_508.get(),D(1.0)),S(" instead of "),c.method(v_dpi_509.get(),S("toLocaleString"),&[S("en-US")])?,S(".")])])?);
}}
return Ok(c.get(v_confirmed_514.get(),S("x"))?);
}
Ok(U)
}
// WLMouseHidClient_setDpiStageCount @ 1093
fn v_WLMouseHidClient_setDpiStageCount_515(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_count_516=Cell::new(U);
store(&v_count_516,arg(args,0));
{
let v_profile_517=Cell::new(U);
let v_stages_518=Cell::new(U);
let v_last_519=Cell::new(U);
let v_next_520=Cell::new(U);
let v_confirmed_521=Cell::new(U);
if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_count_516.get()])?));if !c.truth(left){B(c.cmp(v_count_516.get(),D(1.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_count_516.get(),c.load("m_drivers_wlmouse_hid",super::m_drivers_wlmouse_hid::init,"DPI_STAGE_MAX")?)>0.0)}else{left}}){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("This mouse holds between 1 and "),c.load("m_drivers_wlmouse_hid",super::m_drivers_wlmouse_hid::init,"DPI_STAGE_MAX")?,S(" DPI stages.")])])?);
}}
store(&v_profile_517,c.wait(c.method(this,S("currentProfile"),&[])?)?);
store(&v_stages_518,c.wait(c.method(this,S("readStages"),&[v_profile_517.get()])?)?);
store(&v_last_519,c.get(v_stages_518.get(),D(c.num(c.get(v_stages_518.get(),S("length"))?)-c.num(D(1.0))))?);
if c.truth(B(!c.truth(v_last_519.get()))){return Err(c.new_(c.global("Error"),&[S("The mouse did not report any DPI stages.")])?);}
store(&v_next_520,c.method(v_stages_518.get(),S("slice"),&[D(0.0),v_count_516.get()])?);
{'v_loop_522: while c.truth(B(c.cmp(c.get(v_next_520.get(),S("length"))?,v_count_516.get())<0.0)){c.step()?;'v_loop_522_next: {let _=c.method(v_next_520.get(),S("push"),&[{let v_obj_523=c.obj(&[]);c.copy(v_obj_523,v_last_519.get())?;v_obj_523}])?;}}}
store(&v_confirmed_521,c.wait(c.method(this,S("writeStages"),&[v_profile_517.get(),v_next_520.get()])?)?);
if c.truth(B(!c.eq(c.get(v_confirmed_521.get(),S("length"))?,v_count_516.get()))){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("The mouse kept "),c.get(v_confirmed_521.get(),S("length"))?,S(" DPI stages instead of "),v_count_516.get(),S(".")])])?);
}}
return Ok(v_count_516.get());
}
Ok(U)
}
// WLMouseHidClient_setActiveDpiStage @ 1111
fn v_WLMouseHidClient_setActiveDpiStage_524(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_stage_525=Cell::new(U);
store(&v_stage_525,arg(args,0));
{
let v_profile_526=Cell::new(U);
let v_stages_527=Cell::new(U);
let v_reply_528=Cell::new(U);
let v_confirmed_529=Cell::new(U);
store(&v_profile_526,c.wait(c.method(this,S("currentProfile"),&[])?)?);
store(&v_stages_527,c.wait(c.method(this,S("readStages"),&[v_profile_526.get()])?)?);
if c.truth(B(!c.truth(c.get(v_stages_527.get(),v_stage_525.get())?))){return Err(c.new_(c.global("Error"),&[c.concat(&[S("This mouse does not have a DPI stage "),c.add(v_stage_525.get(),D(1.0)),S(".")])])?);}
let _=c.wait(c.method(this,S("write"),&[c.get(c.load("m_drivers_wlmouse_hid",super::m_drivers_wlmouse_hid::init,"PAGE")?,S("profile"))?,c.get(c.load("m_drivers_wlmouse_hid",super::m_drivers_wlmouse_hid::init,"WRITE")?,S("activeStage"))?,v_profile_526.get(),c.list(&[c.add(v_stage_525.get(),D(1.0))])])?)?;
store(&v_reply_528,c.wait(c.method(this,S("request"),&[c.method(c.load("m_drivers_wlmouse_hid",super::m_drivers_wlmouse_hid::init,"PROFILE_READ")?,S("activeStage"),&[v_profile_526.get()])?])?)?);
store(&v_confirmed_529,c.method(this,S("stageIndex"),&[c.get(v_reply_528.get(),D(1.0))?,c.get(v_stages_527.get(),S("length"))?])?);
if c.truth(B(!c.eq(v_confirmed_529.get(),v_stage_525.get()))){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("The mouse stayed on DPI stage "),c.add(v_confirmed_529.get(),D(1.0)),S(" instead of "),c.add(v_stage_525.get(),D(1.0)),S(".")])])?);
}}
let _=c.method(this,S("patchStages"),&[v_stages_527.get(),v_confirmed_529.get()])?;
return Ok(v_confirmed_529.get());
}
Ok(U)
}
// WLMouseHidClient_assertDpi @ 1125
fn v_WLMouseHidClient_assertDpi_530(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_value_531=Cell::new(U);
store(&v_value_531,arg(args,0));
{
let v_min_532=Cell::new(U);
let v_max_533=Cell::new(U);
let v_step_534=Cell::new(U);
let v_v_535=c.method(this,S("dpiLimits"),&[])?;store(&v_min_532,c.get(v_v_535,S("min"))?);store(&v_max_533,c.get(v_v_535,S("max"))?);store(&v_step_534,c.get(v_v_535,S("step"))?);
if c.truth({let left={let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_value_531.get()])?));if !c.truth(left){B(c.cmp(v_value_531.get(),v_min_532.get())<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_value_531.get(),v_max_533.get())>0.0)}else{left}};if !c.truth(left){B(!c.eq(D(c.num(v_value_531.get())%c.num(v_step_534.get())),D(0.0)))}else{left}}){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S(""),c.method(v_value_531.get(),S("toLocaleString"),&[S("en-US")])?,S(" is not a supported DPI value.")])])?);
}}
}
Ok(U)
}
// callback @ 1134
fn v_callback_542(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(Null)
}
// WLMouseHidClient_readProfileNames @ 1131
fn v_WLMouseHidClient_readProfileNames_536(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_count_537=Cell::new(U);
store(&v_count_537,arg(args,0));
{
let v_names_538=Cell::new(U);
store(&v_names_538,c.list(&[]));
{let v_slot_540=Cell::new(U);store(&v_slot_540,D(1.0));'v_loop_539: while c.truth(B(c.cmp(v_slot_540.get(),v_count_537.get())<=0.0)){c.step()?;'v_loop_539_next: {{
let v_reply_541=Cell::new(U);
store(&v_reply_541,c.wait(c.method(c.method(this,S("request"),&[c.method(c.load("m_drivers_wlmouse_hid",super::m_drivers_wlmouse_hid::init,"READ")?,S("profileName"),&[v_slot_540.get()])?])?,S("catch"),&[c.func(v_callback_542,false,Some(this),&[])])?)?);
let _=c.method(v_names_538.get(),S("push"),&[{let left=c.method(this,S("decodeLengthPrefixedName"),&[v_reply_541.get()])?;if !c.truth(left){c.concat(&[S("Profile"),v_slot_540.get(),S("")])}else{left}}])?;
}}let _={let old=v_slot_540.get();let new=c.add(old,D(1.0));store(&v_slot_540,new);new};}}
return Ok(v_names_538.get());
}
Ok(U)
}
// WLMouseHidClient_decodeLengthPrefixedName @ 1139
fn v_WLMouseHidClient_decodeLengthPrefixedName_543(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_payload_544=Cell::new(U);
store(&v_payload_544,arg(args,0));
{
let v_length_545=Cell::new(U);
let v_raw_546=Cell::new(U);
let v_end_547=Cell::new(U);
let v_slice_548=Cell::new(U);
if c.truth({let left=B(!c.truth(v_payload_544.get()));if !c.truth(left){B(c.cmp(c.get(v_payload_544.get(),S("length"))?,D(2.0))<0.0)}else{left}}){return Ok(Null);}
store(&v_length_545,c.method(c.global("Math"),S("min"),&[c.get(v_payload_544.get(),D(1.0))?,D(c.num(c.get(v_payload_544.get(),S("length"))?)-c.num(D(2.0)))])?);
if c.truth(B(c.eq(v_length_545.get(),D(0.0)))){return Ok(Null);}
store(&v_raw_546,c.method(v_payload_544.get(),S("subarray"),&[D(2.0),c.add(D(2.0),v_length_545.get())])?);
store(&v_end_547,c.get(v_raw_546.get(),S("length"))?);
{'v_loop_549: while c.truth({let left=B(c.cmp(v_end_547.get(),D(0.0))>0.0);if c.truth(left){B(c.eq(c.get(v_raw_546.get(),D(c.num(v_end_547.get())-c.num(D(1.0))))?,D(0.0)))}else{left}}){c.step()?;'v_loop_549_next: {let _={let old=v_end_547.get();let new=D(c.num(old)-c.num(D(1.0)));store(&v_end_547,new);new};}}}
if c.truth(B(c.eq(v_end_547.get(),D(0.0)))){return Ok(Null);}
store(&v_slice_548,c.method(v_raw_546.get(),S("subarray"),&[D(0.0),v_end_547.get()])?);
{let result=match (||->Result<Flow,V>{{
let v_text_550=Cell::new(U);
store(&v_text_550,c.method(c.method(c.new_(c.global("TextDecoder"),&[S("utf-8"),c.obj(&[(S("fatal"),B(true))])])?,S("decode"),&[v_slice_548.get()])?,S("trim"),&[])?);
return Ok(Flow::Return({if c.truth({let left=v_text_550.get();if c.truth(left){B(!c.truth(c.method(v_text_550.get(),S("includes"),&[S("\u{0000}")])?))}else{left}}){v_text_550.get()}else{Null}}));
}Ok(Flow::Next)})(){Err(caught)=>(||->Result<Flow,V>{{

{let result=match (||->Result<Flow,V>{{
let v_text_551=Cell::new(U);
store(&v_text_551,c.method(c.method(c.new_(c.global("TextDecoder"),&[S("gbk")])?,S("decode"),&[v_slice_548.get()])?,S("trim"),&[])?);
return Ok(Flow::Return({if c.truth({let left=v_text_551.get();if c.truth(left){B(!c.truth(c.method(v_text_551.get(),S("includes"),&[S("\u{0000}")])?))}else{left}}){v_text_551.get()}else{Null}}));
}Ok(Flow::Next)})(){Err(caught)=>(||->Result<Flow,V>{{

return Ok(Flow::Return(Null));
}Ok(Flow::Next)})(),other=>other};match result? {Flow::Next=>{},Flow::Return(v)=>{return Ok(Flow::Return(v));},Flow::Break=>{return Ok(Flow::Break);},Flow::Continue=>{return Ok(Flow::Continue);}}}
}Ok(Flow::Next)})(),other=>other};match result? {Flow::Next=>{},Flow::Return(v)=>{return Ok(v);},Flow::Break=>{unreachable!();},Flow::Continue=>{unreachable!();}}}
}
Ok(U)
}
// WLMouseHidClient_readStages @ 1166
fn v_WLMouseHidClient_readStages_552(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_profile_553=Cell::new(U);
store(&v_profile_553,arg(args,0));
{

return Ok(c.method(this,S("decodeDpiStages"),&[c.wait(c.method(this,S("request"),&[c.method(c.load("m_drivers_wlmouse_hid",super::m_drivers_wlmouse_hid::init,"PROFILE_READ")?,S("dpiStages"),&[v_profile_553.get()])?])?)?])?);
}
Ok(U)
}
// callback @ 1173
fn v_callback_559(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_stage_560=Cell::new(U);
store(&v_stage_560,arg(args,0));
Ok(c.list(&[D((c.int(D((c.int(c.get(v_stage_560.get(),S("x"))?)>>(c.int(D(8.0))&31))as f64))&c.int(D(255.0)))as f64),D((c.int(c.get(v_stage_560.get(),S("x"))?)&c.int(D(255.0)))as f64),D((c.int(D((c.int(c.get(v_stage_560.get(),S("y"))?)>>(c.int(D(8.0))&31))as f64))&c.int(D(255.0)))as f64),D((c.int(c.get(v_stage_560.get(),S("y"))?)&c.int(D(255.0)))as f64)]))
}
// WLMouseHidClient_writeStages @ 1170
fn v_WLMouseHidClient_writeStages_554(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_profile_555=Cell::new(U);
let v_stages_556=Cell::new(U);
store(&v_profile_555,arg(args,0));
store(&v_stages_556,arg(args,1));
{
let v_confirmed_557=Cell::new(U);
let _=c.wait(c.method(this,S("write"),&[c.get(c.load("m_drivers_wlmouse_hid",super::m_drivers_wlmouse_hid::init,"PAGE")?,S("profile"))?,c.get(c.load("m_drivers_wlmouse_hid",super::m_drivers_wlmouse_hid::init,"WRITE")?,S("dpiStages"))?,v_profile_555.get(),c.list(&{let mut v_v_558=Vec::new();v_v_558.push(c.get(v_stages_556.get(),S("length"))?);v_v_558.extend(c.items(c.method(v_stages_556.get(),S("flatMap"),&[c.func(v_callback_559,false,Some(this),&[])])?)?);v_v_558})])?)?;
store(&v_confirmed_557,c.wait(c.method(this,S("readStages"),&[v_profile_555.get()])?)?);
let _=c.method(this,S("patchStages"),&[v_confirmed_557.get()])?;
return Ok(v_confirmed_557.get());
}
Ok(U)
}
// callback @ 1183
fn v_callback_568(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_stage_569=Cell::new(U);
store(&v_stage_569,arg(args,0));
Ok(c.get(v_stage_569.get(),S("x"))?)
}
// callback @ 1184
fn v_callback_570(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_stage_571=Cell::new(U);
store(&v_stage_571,arg(args,0));
Ok(c.get(v_stage_571.get(),S("y"))?)
}
// WLMouseHidClient_patchStages @ 1179
fn v_WLMouseHidClient_patchStages_561(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_stages_562=Cell::new(U);
let v_activeStage_563=Cell::new(U);
store(&v_stages_562,arg(args,0));
store(&v_activeStage_563,arg(args,1));
{
let v_active_564=Cell::new(U);
let v_entry_565=Cell::new(U);
store(&v_active_564,c.method(c.global("Math"),S("min"),&[{let left={let left=v_activeStage_563.get();if left.nil(){'v_opt_566: {c.get({let optional=c.get(this,S("lastStatus"))?;if optional.nil(){break 'v_opt_566 U;}optional},S("activeDpiStage"))?}}else{left}};if left.nil(){D(0.0)}else{left}},D(c.num(c.get(v_stages_562.get(),S("length"))?)-c.num(D(1.0)))])?);
store(&v_entry_565,c.get(v_stages_562.get(),v_active_564.get())?);
let _=c.method(this,S("patch"),&[{let v_obj_567=c.obj(&[]);c.set(v_obj_567,S("dpiStages"),c.method(v_stages_562.get(),S("map"),&[c.func(v_callback_568,false,Some(this),&[])])?)?;
c.copy(v_obj_567,{if c.truth(c.method(this,S("isBeastXV2"),&[])?){c.obj(&[(S("dpiStagesY"),c.method(v_stages_562.get(),S("map"),&[c.func(v_callback_570,false,Some(this),&[])])?)])}else{c.obj(&[])}})?;
c.set(v_obj_567,S("activeDpiStage"),c.method(c.global("Math"),S("max"),&[v_active_564.get(),D(0.0)])?)?;
c.copy(v_obj_567,{if c.truth(v_entry_565.get()){c.obj(&[(S("dpi"),c.get(v_entry_565.get(),S("x"))?),
(S("dpiY"),c.get(v_entry_565.get(),S("y"))?)])}else{c.obj(&[])}})?;v_obj_567}])?;
}
Ok(U)
}
// WLMouseHidClient_currentProfile @ 1189
fn v_WLMouseHidClient_currentProfile_572(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_reply_573=Cell::new(U);
store(&v_reply_573,c.wait(c.method(this,S("request"),&[c.get(c.load("m_drivers_wlmouse_hid",super::m_drivers_wlmouse_hid::init,"READ")?,S("activeProfile"))?])?)?);
let _={let obj=this;let key=S("activeProfile");c.set(obj,key,c.method(c.global("Math"),S("max"),&[D(1.0),c.get(v_reply_573.get(),D(0.0))?])?)?};
return Ok(c.get(this,S("activeProfile"))?);
}
Ok(U)
}
// WLMouseHidClient_write @ 1194
fn v_WLMouseHidClient_write_574(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_page_575=Cell::new(U);
let v_command_576=Cell::new(U);
let v_profile_577=Cell::new(U);
let v_values_578=Cell::new(U);
store(&v_page_575,arg(args,0));
store(&v_command_576,arg(args,1));
store(&v_profile_577,arg(args,2));
store(&v_values_578,arg(args,3));
{
let v_args_579=Cell::new(U);
store(&v_args_579,c.list(&{let mut v_v_580=Vec::new();v_v_580.push(v_profile_577.get());v_v_580.extend(c.items(v_values_578.get())?);v_v_580}));
let _=c.wait(c.method(this,S("request"),&[c.obj(&[(S("target"),c.get(c.load("m_drivers_wlmouse_hid",super::m_drivers_wlmouse_hid::init,"TARGET")?,S("mouse"))?),
(S("page"),v_page_575.get()),
(S("command"),v_command_576.get()),
(S("length"),c.get(v_args_579.get(),S("length"))?),
(S("args"),v_args_579.get())])])?)?;
}
Ok(U)
}
// WLMouseHidClient_patch @ 1198
fn v_WLMouseHidClient_patch_581(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_changes_582=Cell::new(U);
store(&v_changes_582,arg(args,0));
{

if c.truth(c.get(this,S("lastStatus"))?){let _={let obj=this;let key=S("lastStatus");c.set(obj,key,{let v_obj_583=c.obj(&[]);c.copy(v_obj_583,c.get(this,S("lastStatus"))?)?;
c.copy(v_obj_583,v_changes_582.get())?;v_obj_583})?};}
}
Ok(U)
}
// WLMouseHidClient_patchWLMouse @ 1202
fn v_WLMouseHidClient_patchWLMouse_584(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_changes_585=Cell::new(U);
store(&v_changes_585,arg(args,0));
{

if c.truth('v_opt_586: {c.get({let optional=c.get(this,S("lastStatus"))?;if optional.nil(){break 'v_opt_586 U;}optional},S("wlmouse"))?}){{

let _={let obj=this;let key=S("lastStatus");c.set(obj,key,{let v_obj_587=c.obj(&[]);c.copy(v_obj_587,c.get(this,S("lastStatus"))?)?;
c.set(v_obj_587,S("wlmouse"),{let v_obj_588=c.obj(&[]);c.copy(v_obj_588,c.get(c.get(this,S("lastStatus"))?,S("wlmouse"))?)?;
c.copy(v_obj_588,v_changes_585.get())?;v_obj_588})?;v_obj_587})?};
}}
}
Ok(U)
}
// WLMouseHidClient_stageIndex @ 1207
fn v_WLMouseHidClient_stageIndex_589(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_reported_590=Cell::new(U);
let v_count_591=Cell::new(U);
store(&v_reported_590,arg(args,0));
store(&v_count_591,arg(args,1));
{

return Ok(D(c.num(c.method(c.global("Math"),S("min"),&[c.method(c.global("Math"),S("max"),&[v_reported_590.get(),D(1.0)])?,c.method(c.global("Math"),S("max"),&[v_count_591.get(),D(1.0)])?])?)-c.num(D(1.0))));
}
Ok(U)
}
// callback @ 1227
fn v_callback_597(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_candidate_598=Cell::new(U);
store(&v_candidate_598,arg(args,0));
Ok({let left={let left={let left=B(!c.eq(v_candidate_598.get(),c.get(this,S("device"))?));if c.truth(left){B(c.eq(c.get(v_candidate_598.get(),S("vendorId"))?,c.get(c.get(this,S("device"))?,S("vendorId"))?))}else{left}};if c.truth(left){B(c.eq(c.get(v_candidate_598.get(),S("productId"))?,c.get(c.get(this,S("device"))?,S("productId"))?))}else{left}};if c.truth(left){c.method(c.load("m_drivers_wlmouse_hid",super::m_drivers_wlmouse_hid::init,"WLMouseHidClient")?,S("hasFeatureReportSize"),&[v_candidate_598.get(),c.load("m_drivers_wlmouse_hid",super::m_drivers_wlmouse_hid::init,"LCD_REPORT_LENGTH")?])?}else{left}})
}
// WLMouseHidClient_ensureLcd512Device @ 1210
fn v_WLMouseHidClient_ensureLcd512Device_592(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_devices_593=Cell::new(U);
let v_siblings_594=Cell::new(U);
let v_sibling_595=Cell::new(U);
if c.truth(c.get(this,S("lcdDevice"))?){{

if c.truth(B(!c.truth(c.get(c.get(this,S("lcdDevice"))?,S("opened"))?))){let _=c.wait(c.method(c.get(this,S("lcdDevice"))?,S("open"),&[])?)?;}
return Ok(B(true));
}}
if c.truth(c.get(this,S("lcd512Probed"))?){return Ok(B(false));}
let _={let obj=this;let key=S("lcd512Probed");c.set(obj,key,B(true))?};
if c.truth(c.method(c.load("m_drivers_wlmouse_hid",super::m_drivers_wlmouse_hid::init,"WLMouseHidClient")?,S("hasFeatureReportSize"),&[c.get(this,S("device"))?,c.load("m_drivers_wlmouse_hid",super::m_drivers_wlmouse_hid::init,"LCD_REPORT_LENGTH")?])?){{

let _={let obj=this;let key=S("lcdDevice");c.set(obj,key,c.get(this,S("device"))?)?};
return Ok(B(true));
}}
store(&v_devices_593,{let left=c.wait('v_opt_596: {{let recv=c.get(c.global("navigator"),S("hid"))?;if recv.nil(){break 'v_opt_596 U;}c.method(recv,S("getDevices"),&[])?}})?;if left.nil(){c.list(&[])}else{left}});
store(&v_siblings_594,c.method(v_devices_593.get(),S("filter"),&[c.func(v_callback_597,false,Some(this),&[])])?);
if c.truth(B(!c.eq(c.get(v_siblings_594.get(),S("length"))?,D(1.0)))){return Ok(B(false));}
store(&v_sibling_595,c.get(v_siblings_594.get(),D(0.0))?);
if c.truth(B(!c.truth(c.get(v_sibling_595.get(),S("opened"))?))){let _=c.wait(c.method(v_sibling_595.get(),S("open"),&[])?)?;}
let _={let obj=this;let key=S("lcdDevice");c.set(obj,key,v_sibling_595.get())?};
return Ok(B(true));
}
Ok(U)
}
// WLMouseHidClient_lcdRequest @ 1241
fn v_WLMouseHidClient_lcdRequest_599(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_command_600=Cell::new(U);
let v_length_601=Cell::new(U);
let v_args_602=Cell::new(U);
store(&v_command_600,arg(args,0));
store(&v_length_601,arg(args,1));
store(&v_args_602,arg(args,2));
{
let v_use512_603=Cell::new(U);
let v_reportLength_604=Cell::new(U);
let v_packet_605=Cell::new(U);
store(&v_use512_603,c.wait(c.method(this,S("ensureLcd512Device"),&[])?)?);
store(&v_reportLength_604,{if c.truth(v_use512_603.get()){c.load("m_drivers_wlmouse_hid",super::m_drivers_wlmouse_hid::init,"LCD_REPORT_LENGTH")?}else{c.load("m_compx_codec",super::m_compx_codec::init,"COMPX_PACKET_LENGTH")?}});
store(&v_packet_605,c.new_(c.global("Uint8Array"),&[v_reportLength_604.get()])?);
let _={let obj=v_packet_605.get();let key=D(0.0);c.set(obj,key,c.get(c.load("m_compx_codec",super::m_compx_codec::init,"COMPX_STATUS")?,S("request"))?)?};
let _={let obj=v_packet_605.get();let key=D(2.0);c.set(obj,key,c.get(c.load("m_drivers_wlmouse_hid",super::m_drivers_wlmouse_hid::init,"TARGET")?,S("dongle"))?)?};
let _={let obj=v_packet_605.get();let key=D(3.0);c.set(obj,key,v_length_601.get())?};
let _={let obj=v_packet_605.get();let key=D(4.0);c.set(obj,key,c.get(c.load("m_drivers_wlmouse_hid",super::m_drivers_wlmouse_hid::init,"PAGE")?,S("lcd"))?)?};
let _={let obj=v_packet_605.get();let key=D(5.0);c.set(obj,key,v_command_600.get())?};
let _=c.method(v_packet_605.get(),S("set"),&[c.method(v_args_602.get(),S("slice"),&[D(0.0),D(c.num(v_reportLength_604.get())-c.num(c.load("m_compx_codec",super::m_compx_codec::init,"COMPX_HEADER_LENGTH")?))])?,c.load("m_compx_codec",super::m_compx_codec::init,"COMPX_HEADER_LENGTH")?])?;
return Ok(c.wait(c.method(this,S("lcdRawExchange"),&[v_packet_605.get(),v_use512_603.get()])?)?);
}
Ok(U)
}
// callback @ 1254
fn v_callback_610(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_use512_608=caps[0];
let v_packet_607=caps[1];


Ok(c.method(this,S("exchangeOnDevice"),&[{if c.truth({let left=c.val(v_use512_608);if c.truth(left){c.get(this,S("lcdDevice"))?}else{left}}){c.get(this,S("lcdDevice"))?}else{c.get(this,S("device"))?}},c.val(v_packet_607),c.get(c.load("m_drivers_wlmouse_hid",super::m_drivers_wlmouse_hid::init,"PAGE")?,S("lcd"))?,c.get(c.val(v_packet_607),D(5.0))?])?)
}
// callback @ 1254
fn v_callback_611(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_use512_608=caps[0];
let v_packet_607=caps[1];


Ok(c.method(this,S("exchangeOnDevice"),&[{if c.truth({let left=c.val(v_use512_608);if c.truth(left){c.get(this,S("lcdDevice"))?}else{left}}){c.get(this,S("lcdDevice"))?}else{c.get(this,S("device"))?}},c.val(v_packet_607),c.get(c.load("m_drivers_wlmouse_hid",super::m_drivers_wlmouse_hid::init,"PAGE")?,S("lcd"))?,c.get(c.val(v_packet_607),D(5.0))?])?)
}
// callback @ 1255
fn v_callback_612(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(U)
}
// WLMouseHidClient_lcdRawExchange @ 1253
fn v_WLMouseHidClient_lcdRawExchange_606(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_packet_607=c.slot(U);
let v_use512_608=c.slot(U);
c.assign(v_packet_607,arg(args,0));
c.assign(v_use512_608,arg(args,1));
{
let v_run_609=Cell::new(U);
store(&v_run_609,c.method(c.get(this,S("queue"))?,S("then"),&[c.func(v_callback_610,false,Some(this),&[v_use512_608,v_packet_607]),c.func(v_callback_611,false,Some(this),&[v_use512_608,v_packet_607])])?);
let _={let obj=this;let key=S("queue");c.set(obj,key,c.method(v_run_609.get(),S("catch"),&[c.func(v_callback_612,false,Some(this),&[])])?)?};
return Ok(c.wait(v_run_609.get())?);
}
Ok(U)
}
// callback @ 1259
fn v_callback_616(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_spec_614=caps[0];


Ok(c.method(this,S("exchange"),&[c.val(v_spec_614)])?)
}
// callback @ 1259
fn v_callback_617(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_spec_614=caps[0];


Ok(c.method(this,S("exchange"),&[c.val(v_spec_614)])?)
}
// callback @ 1260
fn v_callback_618(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(U)
}
// WLMouseHidClient_request @ 1258
fn v_WLMouseHidClient_request_613(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_spec_614=c.slot(U);
c.assign(v_spec_614,arg(args,0));
{
let v_run_615=Cell::new(U);
store(&v_run_615,c.method(c.get(this,S("queue"))?,S("then"),&[c.func(v_callback_616,false,Some(this),&[v_spec_614]),c.func(v_callback_617,false,Some(this),&[v_spec_614])])?);
let _={let obj=this;let key=S("queue");c.set(obj,key,c.method(v_run_615.get(),S("catch"),&[c.func(v_callback_618,false,Some(this),&[])])?)?};
return Ok(c.wait(v_run_615.get())?);
}
Ok(U)
}
// WLMouseHidClient_exchange @ 1263
fn v_WLMouseHidClient_exchange_619(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_spec_620=Cell::new(U);
store(&v_spec_620,arg(args,0));
{
let v_packet_621=Cell::new(U);
let _=c.wait(c.method(this,S("open"),&[])?)?;
store(&v_packet_621,c.call(c.load("m_compx_codec",super::m_compx_codec::init,"compaxEncodeRequest")?,U,&[v_spec_620.get()])?);
return Ok(c.wait(c.method(this,S("exchangeOnDevice"),&[c.get(this,S("device"))?,v_packet_621.get(),c.get(v_spec_620.get(),S("page"))?,c.get(v_spec_620.get(),S("command"))?,c.get(v_spec_620.get(),S("attempts"))?])?)?);
}
Ok(U)
}
// WLMouseHidClient_exchangeOnDevice @ 1268
fn v_WLMouseHidClient_exchangeOnDevice_622(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_targetDevice_623=Cell::new(U);
let v_packet_624=Cell::new(U);
let v_page_625=Cell::new(U);
let v_command_626=Cell::new(U);
let v_attemptsOverride_627=Cell::new(U);
store(&v_targetDevice_623,arg(args,0));
store(&v_packet_624,arg(args,1));
store(&v_page_625,arg(args,2));
store(&v_command_626,arg(args,3));
store(&v_attemptsOverride_627,arg(args,4));
{
let v_attempts_628=Cell::new(U);
let v_reportLimit_629=Cell::new(U);
if c.truth(B(!c.truth(c.get(v_targetDevice_623.get(),S("opened"))?))){let _=c.wait(c.method(v_targetDevice_623.get(),S("open"),&[])?)?;}
store(&v_attempts_628,{let left=v_attemptsOverride_627.get();if left.nil(){c.load("m_drivers_wlmouse_hid",super::m_drivers_wlmouse_hid::init,"RESPONSE_ATTEMPTS")?}else{left}});
store(&v_reportLimit_629,c.get(v_packet_624.get(),S("length"))?);
{let v_attempt_631=Cell::new(U);store(&v_attempt_631,D(0.0));'v_loop_630: while c.truth(B(c.cmp(v_attempt_631.get(),v_attempts_628.get())<0.0)){c.step()?;'v_loop_630_next: {{
let v_reply_632=Cell::new(U);
let _=c.wait(c.method(v_targetDevice_623.get(),S("sendFeatureReport"),&[c.load("m_compx_codec",super::m_compx_codec::init,"COMPX_REPORT_ID")?,v_packet_624.get()])?)?;
let _=c.wait(c.method(this,S("delay"),&[c.load("m_drivers_wlmouse_hid",super::m_drivers_wlmouse_hid::init,"RESPONSE_DELAY_MS")?])?)?;
store(&v_reply_632,c.method(this,S("copyDataView"),&[c.wait(c.method(v_targetDevice_623.get(),S("receiveFeatureReport"),&[c.load("m_compx_codec",super::m_compx_codec::init,"COMPX_REPORT_ID")?])?)?])?);
{'v_loop_633: for elem in c.items(c.load("m_drivers_wlmouse_hid",super::m_drivers_wlmouse_hid::init,"FRAME_OFFSETS")?)?{c.step()?;let v_offset_634=Cell::new(U);store(&v_offset_634,elem);'v_loop_633_next: {{
let v_start_635=Cell::new(U);
let v_reportedLength_636=Cell::new(U);
let v_sliceLength_637=Cell::new(U);
if c.truth({let left=B(!c.eq(c.get(v_reply_632.get(),c.add(D(4.0),v_offset_634.get()))?,v_page_625.get()));if !c.truth(left){B(!c.eq(c.get(v_reply_632.get(),c.add(D(5.0),v_offset_634.get()))?,v_command_626.get()))}else{left}}){break 'v_loop_633_next;}
if c.truth(B(c.eq(c.get(v_reply_632.get(),v_offset_634.get())?,c.get(c.load("m_compx_codec",super::m_compx_codec::init,"COMPX_STATUS")?,S("unsupported"))?))){{

return Err(c.new_(c.global("Error"),&[c.method(this,S("describe"),&[v_page_625.get(),v_command_626.get(),S("is not supported by this mouse")])?])?);
}}
if c.truth({let left=B(!c.eq(c.get(v_reply_632.get(),v_offset_634.get())?,c.get(c.load("m_compx_codec",super::m_compx_codec::init,"COMPX_STATUS")?,S("ok"))?));if c.truth(left){B(!c.eq(c.get(v_reply_632.get(),v_offset_634.get())?,D(2.0)))}else{left}}){break 'v_loop_633_next;}
store(&v_start_635,c.add(c.load("m_compx_codec",super::m_compx_codec::init,"COMPX_HEADER_LENGTH")?,v_offset_634.get()));
store(&v_reportedLength_636,c.get(v_reply_632.get(),c.add(D(3.0),v_offset_634.get()))?);
store(&v_sliceLength_637,{if c.truth({let left=B(c.cmp(v_reportLimit_629.get(),c.load("m_compx_codec",super::m_compx_codec::init,"COMPX_PACKET_LENGTH")?)>0.0);if c.truth(left){B(c.eq(v_reportedLength_636.get(),D(255.0)))}else{left}}){c.method(c.global("Math"),S("max"),&[D(0.0),D(c.num(c.get(v_reply_632.get(),S("length"))?)-c.num(v_start_635.get()))])?}else{c.method(c.global("Math"),S("min"),&[v_reportedLength_636.get(),D(c.num(c.get(v_reply_632.get(),S("length"))?)-c.num(v_start_635.get()))])?}});
return Ok(c.method(v_reply_632.get(),S("slice"),&[v_start_635.get(),c.add(v_start_635.get(),v_sliceLength_637.get())])?);
}}}}
let _=c.wait(c.method(this,S("delay"),&[{if c.truth(B(c.cmp(v_attempt_631.get(),c.load("m_drivers_wlmouse_hid",super::m_drivers_wlmouse_hid::init,"QUICK_ATTEMPTS")?)<0.0)){c.load("m_drivers_wlmouse_hid",super::m_drivers_wlmouse_hid::init,"RESPONSE_DELAY_MS")?}else{c.load("m_drivers_wlmouse_hid",super::m_drivers_wlmouse_hid::init,"WAKE_DELAY_MS")?}}])?)?;
}}let _={let old=v_attempt_631.get();let new=c.add(old,D(1.0));store(&v_attempt_631,new);new};}}
return Err(c.new_(c.global("Error"),&[c.method(this,S("describe"),&[v_page_625.get(),v_command_626.get(),S("got no answer, the mouse may be asleep or out of range")])?])?);
}
Ok(U)
}
// callback @ 1299
fn v_callback_643(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_value_644=Cell::new(U);
store(&v_value_644,arg(args,0));
Ok(c.concat(&[S("0x"),c.method(c.method(v_value_644.get(),S("toString"),&[D(16.0)])?,S("padStart"),&[D(2.0),S("0")])?,S("")]))
}
// WLMouseHidClient_describe @ 1298
fn v_WLMouseHidClient_describe_638(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_page_639=Cell::new(U);
let v_command_640=Cell::new(U);
let v_problem_641=Cell::new(U);
store(&v_page_639,arg(args,0));
store(&v_command_640,arg(args,1));
store(&v_problem_641,arg(args,2));
{
let v_hex_642=Cell::new(U);
store(&v_hex_642,c.func(v_callback_643,false,Some(this),&[]));
return Ok(c.concat(&[S("Page "),c.call(v_hex_642.get(),U,&[v_page_639.get()])?,S(" command "),c.call(v_hex_642.get(),U,&[v_command_640.get()])?,S(" "),v_problem_641.get(),S(".")]));
}
Ok(U)
}
// WLMouseHidClient_decodeDpiStages @ 1302
fn v_WLMouseHidClient_decodeDpiStages_645(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_payload_646=Cell::new(U);
store(&v_payload_646,arg(args,0));
{

return Ok(c.call(c.load("m_compx_codec",super::m_compx_codec::init,"compaxDecodeDpiStages")?,U,&[v_payload_646.get()])?);
}
Ok(U)
}
// WLMouseHidClient_decodePollingRate @ 1305
fn v_WLMouseHidClient_decodePollingRate_647(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_value_648=Cell::new(U);
store(&v_value_648,arg(args,0));
{

return Ok(c.call(c.load("m_compx_codec",super::m_compx_codec::init,"compaxDecodePollingRate")?,U,&[c.load("m_wlmouse_index",super::m_wlmouse_index::init,"WLMOUSE_POLLING_RATES")?,v_value_648.get()])?);
}
Ok(U)
}
// WLMouseHidClient_decodeLiftOffDistance @ 1308
fn v_WLMouseHidClient_decodeLiftOffDistance_649(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_value_650=Cell::new(U);
store(&v_value_650,arg(args,0));
{
let v_millimetres_651=Cell::new(U);
store(&v_millimetres_651,c.call(c.load("m_wlmouse_beast_x_v2",super::m_wlmouse_beast_x_v2::init,"wlmouseDecodeLodMm")?,U,&[v_value_650.get()])?);
if c.truth(B(!c.eq(v_millimetres_651.get(),Null))){{

return Ok({if c.truth(B(c.cmp(v_millimetres_651.get(),D(1.0))<0.0)){S("Low")}else{{if c.truth(B(c.cmp(v_millimetres_651.get(),D(2.0))<0.0)){S("Medium")}else{S("High")}}}});
}}
return Ok(c.call(c.load("m_compx_codec",super::m_compx_codec::init,"compaxDecodeLiftOff")?,U,&[v_value_650.get()])?);
}
Ok(U)
}
// WLMouseHidClient_decodeAngleTuning @ 1316
fn v_WLMouseHidClient_decodeAngleTuning_652(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_value_653=Cell::new(U);
store(&v_value_653,arg(args,0));
{

return Ok({if c.truth(B(c.cmp(v_value_653.get(),D(127.0))>0.0)){D(c.num(v_value_653.get())-c.num(D(256.0)))}else{v_value_653.get()}});
}
Ok(U)
}
// callback @ 1325
fn v_callback_658(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(Null)
}
// callback @ 1325
fn v_callback_657(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(c.method(c.method(this,S("request"),&[c.get(c.load("m_drivers_wlmouse_hid",super::m_drivers_wlmouse_hid::init,"READ")?,S("pairedProduct"))?])?,S("catch"),&[c.func(v_callback_658,false,Some(this),&[])])?)
}
// WLMouseHidClient_readPairedProduct @ 1324
fn v_WLMouseHidClient_readPairedProduct_654(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_reply_655=Cell::new(U);
let v_productId_656=Cell::new(U);
store(&v_reply_655,c.wait(c.method(this,S("once"),&[S("pairedProduct"),c.func(v_callback_657,false,Some(this),&[])])?)?);
if c.truth({let left=B(!c.truth(v_reply_655.get()));if !c.truth(left){B(c.cmp(c.get(v_reply_655.get(),S("length"))?,D(6.0))<0.0)}else{left}}){return Ok(U);}
store(&v_productId_656,D((c.int(D((c.int(c.get(v_reply_655.get(),D(4.0))?)<<(c.int(D(8.0))&31))as f64))|c.int(c.get(v_reply_655.get(),D(5.0))?))as f64));
if c.truth(c.method(c.load("m_drivers_vendors",super::m_drivers_vendors::init,"WLMOUSE_PRODUCTS")?,S("has"),&[v_productId_656.get()])?){let _={let obj=this;let key=S("pairedProductId");c.set(obj,key,v_productId_656.get())?};}
}
Ok(U)
}
// WLMouseHidClient_decodeSleepTimeout @ 1332
fn v_WLMouseHidClient_decodeSleepTimeout_659(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_payload_660=Cell::new(U);
store(&v_payload_660,arg(args,0));
{

return Ok(c.call(c.load("m_compx_codec",super::m_compx_codec::init,"compaxDecodeSleep")?,U,&[v_payload_660.get(),c.load("m_drivers_wlmouse_hid",super::m_drivers_wlmouse_hid::init,"SLEEP_DISABLED_MIN")?])?);
}
Ok(U)
}
// WLMouseHidClient_decodeFirmware @ 1335
fn v_WLMouseHidClient_decodeFirmware_661(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_label_662=Cell::new(U);
let v_payload_663=Cell::new(U);
store(&v_label_662,arg(args,0));
store(&v_payload_663,arg(args,1));
{

return Ok(c.call(c.load("m_compx_codec",super::m_compx_codec::init,"compaxDecodeFirmware")?,U,&[v_label_662.get(),v_payload_663.get()])?);
}
Ok(U)
}
// callback @ 1343
fn v_callback_667(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_byte_668=Cell::new(U);
store(&v_byte_668,arg(args,0));
Ok(c.method(c.global("String"),S("fromCharCode"),&[v_byte_668.get()])?)
}
// callback @ 1342
fn v_callback_669(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_byte_670=Cell::new(U);
store(&v_byte_670,arg(args,0));
Ok({let left=B(c.cmp(v_byte_670.get(),D(32.0))>=0.0);if c.truth(left){B(c.cmp(v_byte_670.get(),D(126.0))<=0.0)}else{left}})
}
// WLMouseHidClient_decodeText @ 1338
fn v_WLMouseHidClient_decodeText_664(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_payload_665=Cell::new(U);
store(&v_payload_665,arg(args,0));
{
let v_text_666=Cell::new(U);
if c.truth(B(!c.truth(v_payload_665.get()))){return Ok(Null);}
store(&v_text_666,c.method(c.method(c.method(c.method(c.list(&{let mut v_v_671=Vec::new();v_v_671.extend(c.items(v_payload_665.get())?);v_v_671}),S("filter"),&[c.func(v_callback_669,false,Some(this),&[])])?,S("map"),&[c.func(v_callback_667,false,Some(this),&[])])?,S("join"),&[S("")])?,S("trim"),&[])?);
return Ok({let left=v_text_666.get();if !c.truth(left){Null}else{left}});
}
Ok(U)
}
// WLMouseHidClient_copyDataView @ 1348
fn v_WLMouseHidClient_copyDataView_672(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_view_673=Cell::new(U);
store(&v_view_673,arg(args,0));
{

return Ok(c.new_(c.global("Uint8Array"),&[c.method(c.get(v_view_673.get(),S("buffer"))?,S("slice"),&[c.get(v_view_673.get(),S("byteOffset"))?,c.add(c.get(v_view_673.get(),S("byteOffset"))?,c.get(v_view_673.get(),S("byteLength"))?)])?])?);
}
Ok(U)
}
// callback @ 1352
fn v_callback_676(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_milliseconds_675=caps[0];
let v_resolve_677=Cell::new(U);
store(&v_resolve_677,arg(args,0));
Ok(c.method(c.global("window"),S("setTimeout"),&[v_resolve_677.get(),c.val(v_milliseconds_675)])?)
}
// WLMouseHidClient_delay @ 1351
fn v_WLMouseHidClient_delay_674(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_milliseconds_675=c.slot(U);
c.assign(v_milliseconds_675,arg(args,0));
{

return Ok(c.new_(c.global("Promise"),&[c.func(v_callback_676,false,Some(this),&[v_milliseconds_675])])?);
}
Ok(U)
}
// WLMouseHidClient_fields @ 0
fn v_WLMouseHidClient_fields_678(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

let _={let obj=this;let key=S("canDisableSleep");c.set(obj,key,B(true))?};
let _={let obj=this;let key=S("queue");c.set(obj,key,c.method(c.global("Promise"),S("resolve"),&[])?)?};
let _={let obj=this;let key=S("staticReads");c.set(obj,key,c.new_(c.global("Map"),&[])?)?};
let _={let obj=this;let key=S("lastStatus");c.set(obj,key,Null)?};
let _={let obj=this;let key=S("notifier");c.set(obj,key,Null)?};
let _={let obj=this;let key=S("notifyListener");c.set(obj,key,Null)?};
let _={let obj=this;let key=S("lcdDevice");c.set(obj,key,Null)?};
let _={let obj=this;let key=S("lcd512Probed");c.set(obj,key,B(false))?};
let _={let obj=this;let key=S("activeProfile");c.set(obj,key,D(1.0))?};
let _={let obj=this;let key=S("pairedProductId");c.set(obj,key,Null)?};
let _={let obj=this;let key=S("device");c.set(obj,key,U)?};
}
Ok(U)
}
