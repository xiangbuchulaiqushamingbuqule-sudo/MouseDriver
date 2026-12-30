// Native Rust port of @openmouse/protocol 0.92.0. AGPL-3.0-or-later. See tools/translate.mjs.
// drivers/lamzu/hid.js
use crate::*;
pub(super) fn init(c:&Ctx)->R{
let this=U;
c.define("m_drivers_lamzu_hid","SLEEP_SECONDS",c.list(&[D(10.0),D(30.0),D(60.0),D(300.0),D(600.0),D(1800.0)]));
c.define("m_drivers_lamzu_hid","RESPONSE_ATTEMPTS",D(12.0));
c.define("m_drivers_lamzu_hid","RESPONSE_DELAY_MS",D(30.0));
c.define("m_drivers_lamzu_hid","WAKE_DELAY_MS",D(300.0));
c.define("m_drivers_lamzu_hid","QUICK_ATTEMPTS",D(3.0));
c.define("m_drivers_lamzu_hid","SLEEP_DISABLED_MIN",D(65280.0));
c.define("m_drivers_lamzu_hid","SLEEP_MAX_SECONDS",D(65279.0));
c.define("m_drivers_lamzu_hid","DPI_STEP",D(50.0));
c.define("m_drivers_lamzu_hid","CALIBRATION_MAX_MS",D(240000.0));
c.define("m_drivers_lamzu_hid","DPI_MAX",D(30000.0));
c.define("m_drivers_lamzu_hid","DEBOUNCE_MAX_MS",D(15.0));
c.define("m_drivers_lamzu_hid","NOTIFY_REPORT_ID",D(4.0));
c.define("m_drivers_lamzu_hid","NOTIFY_DEBOUNCE_MS",D(200.0));
c.define("m_drivers_lamzu_hid","NOTIFY_KINDS",c.new_(c.global("Set"),&[c.list(&[D(3.0),D(6.0),D(8.0)])])?);
c.define("m_drivers_lamzu_hid","TARGET",c.obj(&[(S("dongle"),D(0.0)),
(S("pairing"),D(1.0)),
(S("mouse"),D(2.0))]));
c.define("m_drivers_lamzu_hid","PAGE",c.obj(&[(S("device"),D(0.0)),
(S("profile"),D(1.0)),
(S("dongle"),D(2.0))]));
c.define("m_drivers_lamzu_hid","LIFT_OFF_DISTANCES",c.list(&[c.list(&[D(135.0),S("Low")]),c.list(&[D(1.0),S("Medium")]),c.list(&[D(2.0),S("High")])]));
c.define("m_drivers_lamzu_hid","READ",c.obj(&[(S("firmware"),c.obj(&[(S("target"),c.get(c.load("m_drivers_lamzu_hid",super::m_drivers_lamzu_hid::init,"TARGET")?,S("mouse"))?),
(S("page"),c.get(c.load("m_drivers_lamzu_hid",super::m_drivers_lamzu_hid::init,"PAGE")?,S("device"))?),
(S("command"),D(129.0)),
(S("length"),D(16.0)),
(S("args"),c.list(&[]))])),
(S("dongleFirmware"),c.obj(&[(S("target"),c.get(c.load("m_drivers_lamzu_hid",super::m_drivers_lamzu_hid::init,"TARGET")?,S("dongle"))?),
(S("page"),c.get(c.load("m_drivers_lamzu_hid",super::m_drivers_lamzu_hid::init,"PAGE")?,S("device"))?),
(S("command"),D(129.0)),
(S("length"),D(16.0)),
(S("args"),c.list(&[])),
(S("attempts"),D(2.0))])),
(S("battery"),c.obj(&[(S("target"),c.get(c.load("m_drivers_lamzu_hid",super::m_drivers_lamzu_hid::init,"TARGET")?,S("mouse"))?),
(S("page"),c.get(c.load("m_drivers_lamzu_hid",super::m_drivers_lamzu_hid::init,"PAGE")?,S("device"))?),
(S("command"),D(131.0)),
(S("length"),D(2.0)),
(S("args"),c.list(&[]))])),
(S("activeProfile"),c.obj(&[(S("target"),c.get(c.load("m_drivers_lamzu_hid",super::m_drivers_lamzu_hid::init,"TARGET")?,S("mouse"))?),
(S("page"),c.get(c.load("m_drivers_lamzu_hid",super::m_drivers_lamzu_hid::init,"PAGE")?,S("device"))?),
(S("command"),D(133.0)),
(S("length"),D(1.0)),
(S("args"),c.list(&[]))])),
(S("pairedProduct"),c.obj(&[(S("target"),c.get(c.load("m_drivers_lamzu_hid",super::m_drivers_lamzu_hid::init,"TARGET")?,S("pairing"))?),
(S("page"),c.get(c.load("m_drivers_lamzu_hid",super::m_drivers_lamzu_hid::init,"PAGE")?,S("device"))?),
(S("command"),D(139.0)),
(S("length"),D(6.0)),
(S("args"),c.list(&[D(2.0)])),
(S("attempts"),D(2.0))]))]));
c.define("m_drivers_lamzu_hid","PROFILE_READ",c.obj(&[(S("sleepTimeout"),c.func(v_callback_1,false,Some(this),&[])),
(S("debounce"),c.func(v_callback_3,false,Some(this),&[])),
(S("dpiStages"),c.func(v_callback_5,false,Some(this),&[])),
(S("activeStage"),c.func(v_callback_8,false,Some(this),&[])),
(S("pollingRate"),c.func(v_callback_10,false,Some(this),&[])),
(S("liftOffDistance"),c.func(v_callback_12,false,Some(this),&[])),
(S("separateAxes"),c.func(v_callback_14,false,Some(this),&[])),
(S("angleSnapping"),c.func(v_callback_16,false,Some(this),&[])),
(S("motionSync"),c.func(v_callback_18,false,Some(this),&[])),
(S("competitiveMode"),c.func(v_callback_20,false,Some(this),&[])),
(S("hyperMode"),c.func(v_callback_22,false,Some(this),&[])),
(S("rippleControl"),c.func(v_callback_24,false,Some(this),&[])),
(S("dongleLed"),c.func(v_callback_26,false,Some(this),&[]))]));
c.define("m_drivers_lamzu_hid","WRITE",c.obj(&[(S("dpiStages"),D(1.0)),
(S("pollingRate"),D(0.0)),
(S("liftOffDistance"),D(8.0)),
(S("sleepTimeout"),D(7.0)),
(S("debounce"),D(8.0)),
(S("angleSnapping"),D(4.0)),
(S("motionSync"),D(9.0)),
(S("competitiveMode"),D(19.0)),
(S("hyperMode"),D(11.0)),
(S("rippleControl"),D(10.0)),
(S("dongleLed"),D(4.0))]));
c.define("m_drivers_lamzu_hid","LamzuHidClient",{let class=c.class("LamzuHidClient",U,c.func(v_LamzuHidClient_fields_597,false,None,&[]),c.func(v_LamzuHidClient_constructor_28,false,None,&[]),&[(true,false,"isSupported",c.func(v_LamzuHidClient_isSupported_30,false,None,&[])),
(false,false,"profile",c.func(v_LamzuHidClient_profile_37,false,None,&[])),
(false,false,"isSharedReceiver",c.func(v_LamzuHidClient_isSharedReceiver_41,false,None,&[])),
(false,false,"open",c.func(v_LamzuHidClient_open_42,true,None,&[])),
(false,false,"close",c.func(v_LamzuHidClient_close_43,true,None,&[])),
(false,false,"startNotifications",c.func(v_LamzuHidClient_startNotifications_44,true,None,&[])),
(false,false,"once",c.func(v_LamzuHidClient_once_59,false,None,&[])),
(false,false,"displayName",c.func(v_LamzuHidClient_displayName_65,false,None,&[])),
(false,false,"deviceBrand",c.func(v_LamzuHidClient_deviceBrand_69,false,None,&[])),
(false,false,"maxDpi",c.func(v_LamzuHidClient_maxDpi_71,false,None,&[])),
(false,false,"maxDpiStages",c.func(v_LamzuHidClient_maxDpiStages_73,false,None,&[])),
(false,false,"getSleepOptions",c.func(v_LamzuHidClient_getSleepOptions_75,false,None,&[])),
(false,false,"getDebounceMaxMs",c.func(v_LamzuHidClient_getDebounceMaxMs_77,false,None,&[])),
(false,false,"getSupportedPollingRates",c.func(v_LamzuHidClient_getSupportedPollingRates_78,false,None,&[])),
(false,false,"getDpiOptions",c.func(v_LamzuHidClient_getDpiOptions_89,false,None,&[])),
(false,false,"isWireless",c.func(v_LamzuHidClient_isWireless_93,false,None,&[])),
(false,false,"readStatus",c.func(v_LamzuHidClient_readStatus_95,true,None,&[])),
(false,false,"readStatusNow",c.func(v_LamzuHidClient_readStatusNow_99,true,None,&[])),
(false,false,"readLiveStatus",c.func(v_LamzuHidClient_readLiveStatus_158,true,None,&[])),
(false,false,"requireLunaFury",c.func(v_LamzuHidClient_requireLunaFury_174,false,None,&[])),
(false,false,"readLunaFury",c.func(v_LamzuHidClient_readLunaFury_175,false,None,&[])),
(false,false,"readLunaFurySettings",c.func(v_LamzuHidClient_readLunaFurySettings_182,true,None,&[])),
(false,false,"readLunaFuryBottomButton",c.func(v_LamzuHidClient_readLunaFuryBottomButton_202,false,None,&[])),
(false,false,"setLunaFuryBottomButtonMode",c.func(v_LamzuHidClient_setLunaFuryBottomButtonMode_208,true,None,&[])),
(false,false,"getLunaFuryButtonPollingRates",c.func(v_LamzuHidClient_getLunaFuryButtonPollingRates_214,false,None,&[])),
(false,false,"readLunaFuryButton",c.func(v_LamzuHidClient_readLunaFuryButton_215,true,None,&[])),
(false,false,"readLunaFuryButtons",c.func(v_LamzuHidClient_readLunaFuryButtons_224,true,None,&[])),
(false,false,"setButtonMapping",c.func(v_LamzuHidClient_setButtonMapping_234,true,None,&[])),
(false,false,"setLunaFuryButtonPollingRate",c.func(v_LamzuHidClient_setLunaFuryButtonPollingRate_243,true,None,&[])),
(false,false,"onboardOperation",c.func(v_LamzuHidClient_onboardOperation_248,false,None,&[])),
(false,false,"profileOperation",c.func(v_LamzuHidClient_profileOperation_252,false,None,&[])),
(false,false,"readDpiTable",c.func(v_LamzuHidClient_readDpiTable_256,true,None,&[])),
(false,false,"readLunaFuryStage",c.func(v_LamzuHidClient_readLunaFuryStage_261,true,None,&[])),
(false,false,"patchDpiTable",c.func(v_LamzuHidClient_patchDpiTable_265,false,None,&[])),
(false,false,"writeLunaFuryDpiTable",c.func(v_LamzuHidClient_writeLunaFuryDpiTable_273,true,None,&[])),
(false,false,"setLunaFuryDpiStorage",c.func(v_LamzuHidClient_setLunaFuryDpiStorage_281,true,None,&[])),
(false,false,"setProfile",c.func(v_LamzuHidClient_setProfile_301,true,None,&[])),
(false,false,"setActiveDpiStage",c.func(v_LamzuHidClient_setActiveDpiStage_306,true,None,&[])),
(false,false,"setDpiStageCount",c.func(v_LamzuHidClient_setDpiStageCount_313,true,None,&[])),
(false,false,"setDpiStageValue",c.func(v_LamzuHidClient_setDpiStageValue_330,true,None,&[])),
(false,false,"setLunaFuryDpiStageAxes",c.func(v_LamzuHidClient_setLunaFuryDpiStageAxes_333,true,None,&[])),
(false,false,"setLunaFuryStageAxes",c.func(v_LamzuHidClient_setLunaFuryStageAxes_337,true,None,&[])),
(false,false,"setLunaFurySeparateDpiAxes",c.func(v_LamzuHidClient_setLunaFurySeparateDpiAxes_350,true,None,&[])),
(false,false,"patchLunaFury",c.func(v_LamzuHidClient_patchLunaFury_355,false,None,&[])),
(false,false,"setAngleTuning",c.func(v_LamzuHidClient_setAngleTuning_359,true,None,&[])),
(false,false,"setLunaFuryLightningMode",c.func(v_LamzuHidClient_setLunaFuryLightningMode_364,true,None,&[])),
(false,false,"setLunaFuryButtonDebounce",c.func(v_LamzuHidClient_setLunaFuryButtonDebounce_369,true,None,&[])),
(false,false,"setLunaFuryWheelGuard",c.func(v_LamzuHidClient_setLunaFuryWheelGuard_375,true,None,&[])),
(false,false,"setPollingRate",c.func(v_LamzuHidClient_setPollingRate_382,true,None,&[])),
(false,false,"setLiftOffDistance",c.func(v_LamzuHidClient_setLiftOffDistance_392,true,None,&[])),
(false,false,"setAngleSnapping",c.func(v_LamzuHidClient_setAngleSnapping_404,true,None,&[])),
(false,false,"setMotionSync",c.func(v_LamzuHidClient_setMotionSync_406,true,None,&[])),
(false,false,"setPerformanceMode",c.func(v_LamzuHidClient_setPerformanceMode_408,true,None,&[])),
(false,false,"setHyperMode",c.func(v_LamzuHidClient_setHyperMode_410,true,None,&[])),
(false,false,"setRippleControl",c.func(v_LamzuHidClient_setRippleControl_413,true,None,&[])),
(false,false,"setDongleLed",c.func(v_LamzuHidClient_setDongleLed_415,true,None,&[])),
(false,false,"setFlag",c.func(v_LamzuHidClient_setFlag_421,true,None,&[])),
(false,false,"setDebounceTime",c.func(v_LamzuHidClient_setDebounceTime_431,true,None,&[])),
(false,false,"setSleepTimeout",c.func(v_LamzuHidClient_setSleepTimeout_437,true,None,&[])),
(false,false,"setDpi",c.func(v_LamzuHidClient_setDpi_446,true,None,&[])),
(false,false,"readMagnetic",c.func(v_LamzuHidClient_readMagnetic_460,true,None,&[])),
(false,false,"setMagneticTriggerPoint",c.func(v_LamzuHidClient_setMagneticTriggerPoint_477,true,None,&[])),
(false,false,"setMagneticReleasePoint",c.func(v_LamzuHidClient_setMagneticReleasePoint_483,true,None,&[])),
(false,false,"setMagneticRapidTrigger",c.func(v_LamzuHidClient_setMagneticRapidTrigger_490,true,None,&[])),
(false,false,"setMagneticSwitchTypes",c.func(v_LamzuHidClient_setMagneticSwitchTypes_497,true,None,&[])),
(false,false,"calibrateMagneticButtons",c.func(v_LamzuHidClient_calibrateMagneticButtons_505,true,None,&[])),
(false,false,"currentProfile",c.func(v_LamzuHidClient_currentProfile_524,true,None,&[])),
(false,false,"write",c.func(v_LamzuHidClient_write_526,true,None,&[])),
(false,false,"patch",c.func(v_LamzuHidClient_patch_533,false,None,&[])),
(false,false,"stageIndex",c.func(v_LamzuHidClient_stageIndex_536,false,None,&[])),
(false,false,"request",c.func(v_LamzuHidClient_request_539,true,None,&[])),
(false,false,"exchange",c.func(v_LamzuHidClient_exchange_545,true,None,&[])),
(false,false,"describe",c.func(v_LamzuHidClient_describe_558,false,None,&[])),
(false,false,"decodeDpiStages",c.func(v_LamzuHidClient_decodeDpiStages_564,false,None,&[])),
(false,false,"decodePollingRate",c.func(v_LamzuHidClient_decodePollingRate_566,false,None,&[])),
(false,false,"decodeLiftOffDistance",c.func(v_LamzuHidClient_decodeLiftOffDistance_568,false,None,&[])),
(false,false,"decodeSleepTimeout",c.func(v_LamzuHidClient_decodeSleepTimeout_570,false,None,&[])),
(false,false,"readPairedProduct",c.func(v_LamzuHidClient_readPairedProduct_572,true,None,&[])),
(false,false,"readReceiverLight",c.func(v_LamzuHidClient_readReceiverLight_578,false,None,&[])),
(false,false,"setLunaFuryReceiverLightMode",c.func(v_LamzuHidClient_setLunaFuryReceiverLightMode_583,true,None,&[])),
(false,false,"decodeFirmware",c.func(v_LamzuHidClient_decodeFirmware_588,false,None,&[])),
(false,false,"copyDataView",c.func(v_LamzuHidClient_copyDataView_591,false,None,&[])),
(false,false,"delay",c.func(v_LamzuHidClient_delay_593,false,None,&[]))]);class});
Ok(U)
}
// callback @ 39
fn v_callback_1(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_profile_2=Cell::new(U);
store(&v_profile_2,arg(args,0));
Ok(c.obj(&[(S("target"),c.get(c.load("m_drivers_lamzu_hid",super::m_drivers_lamzu_hid::init,"TARGET")?,S("mouse"))?),
(S("page"),c.get(c.load("m_drivers_lamzu_hid",super::m_drivers_lamzu_hid::init,"PAGE")?,S("device"))?),
(S("command"),D(135.0)),
(S("length"),D(3.0)),
(S("args"),c.list(&[v_profile_2.get()]))]))
}
// callback @ 40
fn v_callback_3(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_profile_4=Cell::new(U);
store(&v_profile_4,arg(args,0));
Ok(c.obj(&[(S("target"),c.get(c.load("m_drivers_lamzu_hid",super::m_drivers_lamzu_hid::init,"TARGET")?,S("mouse"))?),
(S("page"),c.get(c.load("m_drivers_lamzu_hid",super::m_drivers_lamzu_hid::init,"PAGE")?,S("device"))?),
(S("command"),D(136.0)),
(S("length"),D(2.0)),
(S("args"),c.list(&[v_profile_4.get()]))]))
}
// callback @ 41
fn v_callback_5(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_profile_6=Cell::new(U);
let v_maxStages_7=Cell::new(U);
store(&v_profile_6,arg(args,0));
store(&v_maxStages_7,arg(args,1));
Ok(c.obj(&[(S("target"),c.get(c.load("m_drivers_lamzu_hid",super::m_drivers_lamzu_hid::init,"TARGET")?,S("mouse"))?),
(S("page"),c.get(c.load("m_drivers_lamzu_hid",super::m_drivers_lamzu_hid::init,"PAGE")?,S("profile"))?),
(S("command"),D(129.0)),
(S("length"),D(10.0)),
(S("args"),c.list(&[v_profile_6.get(),v_maxStages_7.get()]))]))
}
// callback @ 42
fn v_callback_8(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_profile_9=Cell::new(U);
store(&v_profile_9,arg(args,0));
Ok(c.obj(&[(S("target"),c.get(c.load("m_drivers_lamzu_hid",super::m_drivers_lamzu_hid::init,"TARGET")?,S("mouse"))?),
(S("page"),c.get(c.load("m_drivers_lamzu_hid",super::m_drivers_lamzu_hid::init,"PAGE")?,S("profile"))?),
(S("command"),D(130.0)),
(S("length"),D(2.0)),
(S("args"),c.list(&[v_profile_9.get()]))]))
}
// callback @ 43
fn v_callback_10(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_profile_11=Cell::new(U);
store(&v_profile_11,arg(args,0));
Ok(c.obj(&[(S("target"),c.get(c.load("m_drivers_lamzu_hid",super::m_drivers_lamzu_hid::init,"TARGET")?,S("mouse"))?),
(S("page"),c.get(c.load("m_drivers_lamzu_hid",super::m_drivers_lamzu_hid::init,"PAGE")?,S("profile"))?),
(S("command"),D(128.0)),
(S("length"),D(2.0)),
(S("args"),c.list(&[v_profile_11.get()]))]))
}
// callback @ 44
fn v_callback_12(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_profile_13=Cell::new(U);
store(&v_profile_13,arg(args,0));
Ok(c.obj(&[(S("target"),c.get(c.load("m_drivers_lamzu_hid",super::m_drivers_lamzu_hid::init,"TARGET")?,S("mouse"))?),
(S("page"),c.get(c.load("m_drivers_lamzu_hid",super::m_drivers_lamzu_hid::init,"PAGE")?,S("profile"))?),
(S("command"),D(136.0)),
(S("length"),D(2.0)),
(S("args"),c.list(&[v_profile_13.get()]))]))
}
// callback @ 45
fn v_callback_14(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_profile_15=Cell::new(U);
store(&v_profile_15,arg(args,0));
Ok(c.obj(&[(S("target"),c.get(c.load("m_drivers_lamzu_hid",super::m_drivers_lamzu_hid::init,"TARGET")?,S("mouse"))?),
(S("page"),c.get(c.load("m_drivers_lamzu_hid",super::m_drivers_lamzu_hid::init,"PAGE")?,S("profile"))?),
(S("command"),D(141.0)),
(S("length"),D(2.0)),
(S("args"),c.list(&[v_profile_15.get()]))]))
}
// callback @ 46
fn v_callback_16(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_profile_17=Cell::new(U);
store(&v_profile_17,arg(args,0));
Ok(c.obj(&[(S("target"),c.get(c.load("m_drivers_lamzu_hid",super::m_drivers_lamzu_hid::init,"TARGET")?,S("mouse"))?),
(S("page"),c.get(c.load("m_drivers_lamzu_hid",super::m_drivers_lamzu_hid::init,"PAGE")?,S("profile"))?),
(S("command"),D(132.0)),
(S("length"),D(2.0)),
(S("args"),c.list(&[v_profile_17.get()]))]))
}
// callback @ 47
fn v_callback_18(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_profile_19=Cell::new(U);
store(&v_profile_19,arg(args,0));
Ok(c.obj(&[(S("target"),c.get(c.load("m_drivers_lamzu_hid",super::m_drivers_lamzu_hid::init,"TARGET")?,S("mouse"))?),
(S("page"),c.get(c.load("m_drivers_lamzu_hid",super::m_drivers_lamzu_hid::init,"PAGE")?,S("profile"))?),
(S("command"),D(137.0)),
(S("length"),D(2.0)),
(S("args"),c.list(&[v_profile_19.get()]))]))
}
// callback @ 48
fn v_callback_20(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_profile_21=Cell::new(U);
store(&v_profile_21,arg(args,0));
Ok(c.obj(&[(S("target"),c.get(c.load("m_drivers_lamzu_hid",super::m_drivers_lamzu_hid::init,"TARGET")?,S("mouse"))?),
(S("page"),c.get(c.load("m_drivers_lamzu_hid",super::m_drivers_lamzu_hid::init,"PAGE")?,S("profile"))?),
(S("command"),D(147.0)),
(S("length"),D(2.0)),
(S("args"),c.list(&[v_profile_21.get()]))]))
}
// callback @ 49
fn v_callback_22(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_profile_23=Cell::new(U);
store(&v_profile_23,arg(args,0));
Ok(c.obj(&[(S("target"),c.get(c.load("m_drivers_lamzu_hid",super::m_drivers_lamzu_hid::init,"TARGET")?,S("mouse"))?),
(S("page"),c.get(c.load("m_drivers_lamzu_hid",super::m_drivers_lamzu_hid::init,"PAGE")?,S("profile"))?),
(S("command"),D(139.0)),
(S("length"),D(2.0)),
(S("args"),c.list(&[v_profile_23.get()]))]))
}
// callback @ 50
fn v_callback_24(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_profile_25=Cell::new(U);
store(&v_profile_25,arg(args,0));
Ok(c.obj(&[(S("target"),c.get(c.load("m_drivers_lamzu_hid",super::m_drivers_lamzu_hid::init,"TARGET")?,S("mouse"))?),
(S("page"),c.get(c.load("m_drivers_lamzu_hid",super::m_drivers_lamzu_hid::init,"PAGE")?,S("profile"))?),
(S("command"),D(138.0)),
(S("length"),D(2.0)),
(S("args"),c.list(&[v_profile_25.get()]))]))
}
// callback @ 52
fn v_callback_26(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_profile_27=Cell::new(U);
store(&v_profile_27,arg(args,0));
Ok(c.obj(&[(S("target"),c.get(c.load("m_drivers_lamzu_hid",super::m_drivers_lamzu_hid::init,"TARGET")?,S("dongle"))?),
(S("page"),c.get(c.load("m_drivers_lamzu_hid",super::m_drivers_lamzu_hid::init,"PAGE")?,S("dongle"))?),
(S("command"),D(132.0)),
(S("length"),D(2.0)),
(S("args"),c.list(&[v_profile_27.get()]))]))
}
// LamzuHidClient_constructor @ 79
fn v_LamzuHidClient_constructor_28(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_29=Cell::new(U);
store(&v_device_29,arg(args,0));
{

let _={let obj=this;let key=S("device");c.set(obj,key,v_device_29.get())?};
}
Ok(U)
}
// callback @ 83
fn v_callback_35(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_report_36=Cell::new(U);
store(&v_report_36,arg(args,0));
Ok(B(c.eq(c.get(v_report_36.get(),S("reportId"))?,c.load("m_compx_codec",super::m_compx_codec::init,"COMPX_REPORT_ID")?)))
}
// callback @ 83
fn v_callback_33(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_search_32=caps[0];
let v_collection_34=Cell::new(U);
store(&v_collection_34,arg(args,0));
Ok({let left=c.method(c.get(v_collection_34.get(),S("featureReports"))?,S("some"),&[c.func(v_callback_35,false,Some(this),&[])])?;if !c.truth(left){c.method(c.get(v_collection_34.get(),S("children"))?,S("some"),&[c.val(v_search_32)])?}else{left}})
}
// LamzuHidClient_isSupported @ 82
fn v_LamzuHidClient_isSupported_30(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_31=Cell::new(U);
store(&v_device_31,arg(args,0));
{
let v_search_32=c.slot(U);
c.assign(v_search_32,c.func(v_callback_33,false,Some(this),&[v_search_32]));
return Ok({let left={let left=c.method(c.load("m_lamzu_index",super::m_lamzu_index::init,"LAMZU_VENDOR_IDS")?,S("includes"),&[c.get(v_device_31.get(),S("vendorId"))?])?;if c.truth(left){B(!c.eq(c.call(c.load("m_lamzu_index",super::m_lamzu_index::init,"lamzuProduct")?,U,&[c.get(v_device_31.get(),S("vendorId"))?,c.get(v_device_31.get(),S("productId"))?])?,U))}else{left}};if c.truth(left){c.method(c.get(v_device_31.get(),S("collections"))?,S("some"),&[c.val(v_search_32)])?}else{left}});
}
Ok(U)
}
// LamzuHidClient_profile @ 89
fn v_LamzuHidClient_profile_37(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_direct_38=Cell::new(U);
store(&v_direct_38,c.call(c.load("m_lamzu_index",super::m_lamzu_index::init,"lamzuProduct")?,U,&[c.get(c.get(this,S("device"))?,S("vendorId"))?,c.get(c.get(this,S("device"))?,S("productId"))?])?);
if c.truth(B(!c.truth(v_direct_38.get()))){return Ok(U);}
if c.truth(B(!c.eq(c.get(this,S("pairedProductId"))?,Null))){{
let v_paired_39=Cell::new(U);
store(&v_paired_39,c.call(c.load("m_lamzu_index",super::m_lamzu_index::init,"lamzuProduct")?,U,&[{let left=c.get(this,S("pairedVendorId"))?;if left.nil(){c.get(c.get(this,S("device"))?,S("vendorId"))?}else{left}},c.get(this,S("pairedProductId"))?])?);
if c.truth(v_paired_39.get()){{

return Ok({let v_obj_40=c.obj(&[]);c.copy(v_obj_40,v_paired_39.get())?;
c.set(v_obj_40,S("model"),c.get(v_paired_39.get(),S("model"))?)?;
c.set(v_obj_40,S("wireless"),c.get(v_direct_38.get(),S("wireless"))?)?;
c.set(v_obj_40,S("pollingRates"),c.get(v_direct_38.get(),S("pollingRates"))?)?;
c.set(v_obj_40,S("dongleLed"),{let left=c.get(v_direct_38.get(),S("dongleLed"))?;if left.nil(){c.get(v_paired_39.get(),S("dongleLed"))?}else{left}})?;v_obj_40});
}}
}}
return Ok(v_direct_38.get());
}
Ok(U)
}
// LamzuHidClient_isSharedReceiver @ 107
fn v_LamzuHidClient_isSharedReceiver_41(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok({let left=B(c.eq(c.get(c.get(this,S("device"))?,S("vendorId"))?,c.load("m_lamzu_index",super::m_lamzu_index::init,"LAMZU_INCA_VENDOR_ID")?));if c.truth(left){{let left=B(c.eq(c.get(c.get(this,S("device"))?,S("productId"))?,D(1.0)));if !c.truth(left){B(c.eq(c.get(c.get(this,S("device"))?,S("productId"))?,D(3.0)))}else{left}}}else{left}});
}
Ok(U)
}
// LamzuHidClient_open @ 111
fn v_LamzuHidClient_open_42(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

if c.truth(B(!c.truth(c.get(c.get(this,S("device"))?,S("opened"))?))){let _=c.wait(c.method(c.get(this,S("device"))?,S("open"),&[])?)?;}
}
Ok(U)
}
// LamzuHidClient_close @ 115
fn v_LamzuHidClient_close_43(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

let _=c.method(c.get(this,S("staticReads"))?,S("clear"),&[])?;
let _={let obj=this;let key=S("lastStatus");c.set(obj,key,Null)?};
let _={let obj=this;let key=S("pairedProductId");c.set(obj,key,Null)?};
let _={let obj=this;let key=S("pairedVendorId");c.set(obj,key,Null)?};
if c.truth({let left=c.get(this,S("notifier"))?;if c.truth(left){c.get(this,S("notifyListener"))?}else{left}}){{

let _=c.method(c.get(this,S("notifier"))?,S("removeEventListener"),&[S("inputreport"),c.get(this,S("notifyListener"))?])?;
if c.truth(c.get(c.get(this,S("notifier"))?,S("opened"))?){let _=c.wait(c.method(c.get(this,S("notifier"))?,S("close"),&[])?)?;}
}}
let _={let obj=this;let key=S("notifier");c.set(obj,key,Null)?};
let _={let obj=this;let key=S("notifyListener");c.set(obj,key,Null)?};
if c.truth(c.get(c.get(this,S("device"))?,S("opened"))?){let _=c.wait(c.method(c.get(this,S("device"))?,S("close"),&[])?)?;}
}
Ok(U)
}
// callback @ 137
fn v_callback_54(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_report_55=Cell::new(U);
store(&v_report_55,arg(args,0));
Ok(B(c.eq(c.get(v_report_55.get(),S("reportId"))?,c.load("m_drivers_lamzu_hid",super::m_drivers_lamzu_hid::init,"NOTIFY_REPORT_ID")?)))
}
// callback @ 137
fn v_callback_52(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_collection_53=Cell::new(U);
store(&v_collection_53,arg(args,0));
Ok(c.method(c.get(v_collection_53.get(),S("inputReports"))?,S("some"),&[c.func(v_callback_54,false,Some(this),&[])])?)
}
// callback @ 134
fn v_callback_50(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_candidate_51=Cell::new(U);
store(&v_candidate_51,arg(args,0));
Ok({let left={let left={let left=B(!c.eq(v_candidate_51.get(),c.get(this,S("device"))?));if c.truth(left){B(c.eq(c.get(v_candidate_51.get(),S("vendorId"))?,c.get(c.get(this,S("device"))?,S("vendorId"))?))}else{left}};if c.truth(left){B(c.eq(c.get(v_candidate_51.get(),S("productId"))?,c.get(c.get(this,S("device"))?,S("productId"))?))}else{left}};if c.truth(left){c.method(c.get(v_candidate_51.get(),S("collections"))?,S("some"),&[c.func(v_callback_52,false,Some(this),&[])])?}else{left}})
}
// callback @ 148
fn v_callback_58(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_timer_48=caps[0];
let v_onChange_45=caps[1];


{

let _={c.assign(v_timer_48,Null)};
let _=c.call(c.val(v_onChange_45),U,&[])?;
}
Ok(U)
}
// callback @ 143
fn v_callback_56(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_timer_48=caps[0];
let v_onChange_45=caps[1];
let v_event_57=Cell::new(U);
store(&v_event_57,arg(args,0));
{

if c.truth({let left=B(!c.eq(c.get(v_event_57.get(),S("reportId"))?,c.load("m_drivers_lamzu_hid",super::m_drivers_lamzu_hid::init,"NOTIFY_REPORT_ID")?));if !c.truth(left){B(!c.truth(c.method(c.load("m_drivers_lamzu_hid",super::m_drivers_lamzu_hid::init,"NOTIFY_KINDS")?,S("has"),&[c.method(c.get(v_event_57.get(),S("data"))?,S("getUint8"),&[D(0.0)])?])?))}else{left}}){return Ok(U);}
if c.truth(B(!c.eq(c.val(v_timer_48),Null))){let _=c.method(c.global("window"),S("clearTimeout"),&[c.val(v_timer_48)])?;}
let _={c.assign(v_timer_48,c.method(c.global("window"),S("setTimeout"),&[c.func(v_callback_58,false,Some(this),&[v_timer_48,v_onChange_45]),c.load("m_drivers_lamzu_hid",super::m_drivers_lamzu_hid::init,"NOTIFY_DEBOUNCE_MS")?])?)};
}
Ok(U)
}
// LamzuHidClient_startNotifications @ 130
fn v_LamzuHidClient_startNotifications_44(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_onChange_45=c.slot(U);
c.assign(v_onChange_45,arg(args,0));
{
let v_devices_46=Cell::new(U);
let v_sibling_47=Cell::new(U);
let v_timer_48=c.slot(U);
if c.truth(c.get(this,S("notifier"))?){return Ok(B(true));}
store(&v_devices_46,{let left=c.wait('v_opt_49: {{let recv=c.get(c.global("navigator"),S("hid"))?;if recv.nil(){break 'v_opt_49 U;}c.method(recv,S("getDevices"),&[])?}})?;if left.nil(){c.list(&[])}else{left}});
store(&v_sibling_47,c.method(v_devices_46.get(),S("find"),&[c.func(v_callback_50,false,Some(this),&[])])?);
if c.truth(B(!c.truth(v_sibling_47.get()))){return Ok(B(false));}
if c.truth(B(!c.truth(c.get(v_sibling_47.get(),S("opened"))?))){let _=c.wait(c.method(v_sibling_47.get(),S("open"),&[])?)?;}
c.assign(v_timer_48,Null);
let _={let obj=this;let key=S("notifyListener");c.set(obj,key,c.func(v_callback_56,false,Some(this),&[v_timer_48,v_onChange_45]))?};
let _=c.method(v_sibling_47.get(),S("addEventListener"),&[S("inputreport"),c.get(this,S("notifyListener"))?])?;
let _={let obj=this;let key=S("notifier");c.set(obj,key,v_sibling_47.get())?};
return Ok(B(true));
}
Ok(U)
}
// callback @ 163
fn v_callback_64(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_key_60=caps[0];


Ok(c.method(c.get(this,S("staticReads"))?,S("delete"),&[c.val(v_key_60)])?)
}
// LamzuHidClient_once @ 157
fn v_LamzuHidClient_once_59(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_key_60=c.slot(U);
let v_read_61=Cell::new(U);
c.assign(v_key_60,arg(args,0));
store(&v_read_61,arg(args,1));
{
let v_pending_62=Cell::new(U);
let v_started_63=Cell::new(U);
store(&v_pending_62,c.method(c.get(this,S("staticReads"))?,S("get"),&[c.val(v_key_60)])?);
if c.truth(v_pending_62.get()){return Ok(v_pending_62.get());}
store(&v_started_63,c.call(v_read_61.get(),U,&[])?);
let _=c.method(c.get(this,S("staticReads"))?,S("set"),&[c.val(v_key_60),v_started_63.get()])?;
let _=c.method(v_started_63.get(),S("catch"),&[c.func(v_callback_64,false,Some(this),&[v_key_60])])?;
return Ok(v_started_63.get());
}
Ok(U)
}
// LamzuHidClient_displayName @ 166
fn v_LamzuHidClient_displayName_65(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_known_66=Cell::new(U);
let v_color_67=Cell::new(U);
store(&v_known_66,c.method(this,S("profile"),&[])?);
if c.truth(B(!c.truth(v_known_66.get()))){return Ok({let left=c.get(c.get(this,S("device"))?,S("productName"))?;if !c.truth(left){S("Lamzu")}else{left}});}
store(&v_color_67,{if c.truth(B(c.eq(c.get(v_known_66.get(),S("brand"))?,S("LunaFury")))){'v_opt_68: {{let recv=c.get({let optional={let recv=c.get(c.get(this,S("device"))?,S("productName"))?;if recv.nil(){break 'v_opt_68 U;}c.method(recv,S("match"),&[c.pattern("\\b(EL|ES)\\b","i")])?};if optional.nil(){break 'v_opt_68 U;}optional},D(1.0))?;if recv.nil(){break 'v_opt_68 U;}c.method(recv,S("toUpperCase"),&[])?}}}else{U}});
return Ok(c.concat(&[S(""),c.method(this,S("deviceBrand"),&[])?,S(" "),c.get(v_known_66.get(),S("model"))?,S(""),{if c.truth(v_color_67.get()){c.concat(&[S(" "),v_color_67.get(),S("")])}else{S("")}},S("")]));
}
Ok(U)
}
// LamzuHidClient_deviceBrand @ 174
fn v_LamzuHidClient_deviceBrand_69(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok({let left='v_opt_70: {c.get({let optional=c.method(this,S("profile"),&[])?;if optional.nil(){break 'v_opt_70 U;}optional},S("brand"))?};if left.nil(){S("Lamzu")}else{left}});
}
Ok(U)
}
// LamzuHidClient_maxDpi @ 177
fn v_LamzuHidClient_maxDpi_71(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok({let left='v_opt_72: {c.get({let optional=c.method(this,S("profile"),&[])?;if optional.nil(){break 'v_opt_72 U;}optional},S("maxDpi"))?};if left.nil(){c.load("m_drivers_lamzu_hid",super::m_drivers_lamzu_hid::init,"DPI_MAX")?}else{left}});
}
Ok(U)
}
// LamzuHidClient_maxDpiStages @ 180
fn v_LamzuHidClient_maxDpiStages_73(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok({let left='v_opt_74: {c.get({let optional=c.method(this,S("profile"),&[])?;if optional.nil(){break 'v_opt_74 U;}optional},S("maxDpiStages"))?};if left.nil(){D(6.0)}else{left}});
}
Ok(U)
}
// LamzuHidClient_getSleepOptions @ 183
fn v_LamzuHidClient_getSleepOptions_75(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

if c.truth(B(c.eq(c.method(this,S("deviceBrand"),&[])?,S("LunaFury")))){return Ok(c.load("m_lamzu_lunafury_power",super::m_lamzu_lunafury_power::init,"LUNAFURY_SLEEP_OPTIONS")?);}
return Ok({let left='v_opt_76: {c.get({let optional=c.method(this,S("profile"),&[])?;if optional.nil(){break 'v_opt_76 U;}optional},S("sleepOptions"))?};if left.nil(){c.load("m_drivers_lamzu_hid",super::m_drivers_lamzu_hid::init,"SLEEP_SECONDS")?}else{left}});
}
Ok(U)
}
// LamzuHidClient_getDebounceMaxMs @ 188
fn v_LamzuHidClient_getDebounceMaxMs_77(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.load("m_drivers_lamzu_hid",super::m_drivers_lamzu_hid::init,"DEBOUNCE_MAX_MS")?);
}
Ok(U)
}
// callback @ 195
fn v_callback_82(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_left_83=Cell::new(U);
let v_right_84=Cell::new(U);
store(&v_left_83,arg(args,0));
store(&v_right_84,arg(args,1));
Ok(D(c.num(v_left_83.get())-c.num(v_right_84.get())))
}
// callback @ 195
fn v_callback_86(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_hertz_87=Cell::new(U);
let v_v_88=arg(args,0);store(&v_hertz_87,c.get(v_v_88,D(1.0))?);
Ok(v_hertz_87.get())
}
// LamzuHidClient_getSupportedPollingRates @ 191
fn v_LamzuHidClient_getSupportedPollingRates_78(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_listed_79=Cell::new(U);
store(&v_listed_79,'v_opt_80: {c.get({let optional=c.method(this,S("profile"),&[])?;if optional.nil(){break 'v_opt_80 U;}optional},S("pollingRates"))?});
if c.truth(v_listed_79.get()){return Ok(c.list(&{let mut v_v_81=Vec::new();v_v_81.extend(c.items(v_listed_79.get())?);v_v_81}));}
return Ok(c.method(c.list(&{let mut v_v_85=Vec::new();v_v_85.extend(c.items(c.new_(c.global("Set"),&[c.method(c.load("m_lamzu_index",super::m_lamzu_index::init,"LAMZU_POLLING_RATES")?,S("map"),&[c.func(v_callback_86,false,Some(this),&[])])?])?)?);v_v_85}),S("sort"),&[c.func(v_callback_82,false,Some(this),&[])])?);
}
Ok(U)
}
// LamzuHidClient_getDpiOptions @ 197
fn v_LamzuHidClient_getDpiOptions_89(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_options_90=Cell::new(U);
store(&v_options_90,c.list(&[]));
{let v_dpi_92=Cell::new(U);store(&v_dpi_92,c.load("m_drivers_lamzu_hid",super::m_drivers_lamzu_hid::init,"DPI_STEP")?);'v_loop_91: while c.truth(B(c.cmp(v_dpi_92.get(),c.method(this,S("maxDpi"),&[])?)<=0.0)){c.step()?;'v_loop_91_next: {let _=c.method(v_options_90.get(),S("push"),&[v_dpi_92.get()])?;}let _={let old=v_dpi_92.get();let new=c.add(old,c.load("m_drivers_lamzu_hid",super::m_drivers_lamzu_hid::init,"DPI_STEP")?);store(&v_dpi_92,new);new};}}
return Ok(v_options_90.get());
}
Ok(U)
}
// LamzuHidClient_isWireless @ 203
fn v_LamzuHidClient_isWireless_93(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_known_94=Cell::new(U);
store(&v_known_94,c.method(this,S("profile"),&[])?);
if c.truth(v_known_94.get()){return Ok(c.get(v_known_94.get(),S("wireless"))?);}
return Ok(c.method(c.pattern("receiver|dongle","i"),S("test"),&[{let left=c.get(c.get(this,S("device"))?,S("productName"))?;if !c.truth(left){S("")}else{left}}])?);
}
Ok(U)
}
// callback @ 212
fn v_callback_98(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_live_96=caps[0];


Ok(c.method(this,S("readStatusNow"),&[c.val(v_live_96)])?)
}
// LamzuHidClient_readStatus @ 209
fn v_LamzuHidClient_readStatus_95(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_live_96=c.slot(U);
let v_v_97=arg(args,0);c.assign(v_live_96,if v_v_97.undef(){B(false)}else{v_v_97});
{

return Ok({if c.truth(B(c.eq(c.method(this,S("deviceBrand"),&[])?,S("LunaFury")))){c.method(this,S("onboardOperation"),&[c.func(v_callback_98,false,Some(this),&[v_live_96])])?}else{c.method(this,S("readStatusNow"),&[c.val(v_live_96)])?}});
}
Ok(U)
}
// callback @ 220
fn v_callback_128(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(U)
}
// callback @ 222
fn v_callback_129(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(c.method(this,S("request"),&[c.get(c.load("m_drivers_lamzu_hid",super::m_drivers_lamzu_hid::init,"READ")?,S("firmware"))?])?)
}
// callback @ 225
fn v_callback_131(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(Null)
}
// callback @ 225
fn v_callback_130(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_wireless_102=caps[0];


Ok({if c.truth(c.val(v_wireless_102)){c.method(c.method(this,S("request"),&[c.get(c.load("m_drivers_lamzu_hid",super::m_drivers_lamzu_hid::init,"READ")?,S("dongleFirmware"))?])?,S("catch"),&[c.func(v_callback_131,false,Some(this),&[])])?}else{c.method(c.global("Promise"),S("resolve"),&[Null])?}})
}
// callback @ 230
fn v_callback_132(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(Null)
}
// callback @ 235
fn v_callback_133(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(Null)
}
// callback @ 236
fn v_callback_134(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(Null)
}
// callback @ 247
fn v_callback_137(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(Null)
}
// callback @ 248
fn v_callback_138(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(Null)
}
// callback @ 249
fn v_callback_139(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(Null)
}
// callback @ 250
fn v_callback_140(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(Null)
}
// callback @ 253
fn v_callback_142(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(Null)
}
// callback @ 254
fn v_callback_143(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(Null)
}
// callback @ 256
fn v_callback_145(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(Null)
}
// callback @ 264
fn v_callback_147(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(U)
}
// callback @ 284
fn v_callback_151(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_item_152=Cell::new(U);
store(&v_item_152,arg(args,0));
Ok(c.get(v_item_152.get(),S("x"))?)
}
// callback @ 284
fn v_callback_153(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_item_154=Cell::new(U);
store(&v_item_154,arg(args,0));
Ok(c.get(v_item_154.get(),S("y"))?)
}
// LamzuHidClient_readStatusNow @ 214
fn v_LamzuHidClient_readStatusNow_99(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_live_100=Cell::new(U);
let v_v_101=arg(args,0);store(&v_live_100,if v_v_101.undef(){B(false)}else{v_v_101});
{
let v_wireless_102=c.slot(U);
let v_firmware_103=Cell::new(U);
let v_dongleFirmware_104=Cell::new(U);
let v_battery_105=Cell::new(U);
let v_activeProfileReply_106=Cell::new(U);
let v_profile_107=Cell::new(U);
let v_luna_108=Cell::new(U);
let v_sleepTimeout_109=Cell::new(U);
let v_debounce_110=Cell::new(U);
let v_dpiRaw_111=Cell::new(U);
let v_stages_112=Cell::new(U);
let v_activeStage_113=Cell::new(U);
let v_pollingRate_114=Cell::new(U);
let v_liftOffDistance_115=Cell::new(U);
let v_separateAxesUnsupported_116=Cell::new(U);
let v_separateAxes_117=Cell::new(U);
let v_angleSnapping_118=Cell::new(U);
let v_motionSync_119=Cell::new(U);
let v_competitiveMode_120=Cell::new(U);
let v_hyperMode_121=Cell::new(U);
let v_rippleControl_122=Cell::new(U);
let v_dongleLed_123=Cell::new(U);
let v_lunafury_124=Cell::new(U);
let v_buttons_125=Cell::new(U);
let v_stage_126=Cell::new(U);
let v_magneticButtons_127=Cell::new(U);
let _=c.wait(c.method(this,S("open"),&[])?)?;
if c.truth({let left=v_live_100.get();if c.truth(left){c.get(this,S("lastStatus"))?}else{left}}){return Ok(c.wait(c.method(this,S("readLiveStatus"),&[c.get(this,S("lastStatus"))?])?)?);}
c.assign(v_wireless_102,c.method(this,S("isWireless"),&[])?);
if c.truth({let left=c.method(this,S("isSharedReceiver"),&[])?;if c.truth(left){B(c.eq(c.get(this,S("pairedProductId"))?,Null))}else{left}}){{

let _=c.wait(c.method(c.method(this,S("readPairedProduct"),&[])?,S("catch"),&[c.func(v_callback_128,false,Some(this),&[])])?)?;
}}
store(&v_firmware_103,c.wait(c.method(this,S("once"),&[S("firmware"),c.func(v_callback_129,false,Some(this),&[])])?)?);
if c.truth(B(!c.truth(v_firmware_103.get()))){return Err(c.new_(c.global("Error"),&[S("The mouse did not report a firmware version.")])?);}
store(&v_dongleFirmware_104,c.wait(c.method(this,S("once"),&[S("dongleFirmware"),c.func(v_callback_130,false,Some(this),&[v_wireless_102])])?)?);
store(&v_battery_105,c.wait(c.method(this,S("request"),&[c.get(c.load("m_drivers_lamzu_hid",super::m_drivers_lamzu_hid::init,"READ")?,S("battery"))?])?)?);
store(&v_activeProfileReply_106,c.wait(c.method(c.method(this,S("request"),&[c.get(c.load("m_drivers_lamzu_hid",super::m_drivers_lamzu_hid::init,"READ")?,S("activeProfile"))?])?,S("catch"),&[c.func(v_callback_132,false,Some(this),&[])])?)?);
store(&v_profile_107,{if c.truth(v_activeProfileReply_106.get()){c.method(c.global("Math"),S("max"),&[D(1.0),c.get(v_activeProfileReply_106.get(),D(0.0))?])?}else{D(1.0)}});
let _={let obj=this;let key=S("activeProfile");c.set(obj,key,v_profile_107.get())?};
store(&v_luna_108,B(c.eq(c.method(this,S("deviceBrand"),&[])?,S("LunaFury"))));
store(&v_sleepTimeout_109,c.wait(c.method({if c.truth(v_luna_108.get()){c.method(this,S("readLunaFury"),&[c.method(c.load("m_drivers_lamzu_hid",super::m_drivers_lamzu_hid::init,"PROFILE_READ")?,S("sleepTimeout"),&[v_profile_107.get()])?])?}else{c.method(this,S("request"),&[c.method(c.load("m_drivers_lamzu_hid",super::m_drivers_lamzu_hid::init,"PROFILE_READ")?,S("sleepTimeout"),&[v_profile_107.get()])?])?}},S("catch"),&[c.func(v_callback_133,false,Some(this),&[])])?)?);
store(&v_debounce_110,c.wait(c.method(c.method(this,S("request"),&[c.method(c.load("m_drivers_lamzu_hid",super::m_drivers_lamzu_hid::init,"PROFILE_READ")?,S("debounce"),&[v_profile_107.get()])?])?,S("catch"),&[c.func(v_callback_134,false,Some(this),&[])])?)?);
let v_v_135=c.wait(c.method(this,S("readDpiTable"),&[v_profile_107.get()])?)?;store(&v_dpiRaw_111,c.get(v_v_135,S("raw"))?);store(&v_stages_112,c.get(v_v_135,S("stages"))?);
store(&v_activeStage_113,{if c.truth(v_luna_108.get()){c.wait(c.method(this,S("readLunaFuryStage"),&[v_profile_107.get(),c.get(v_stages_112.get(),S("length"))?])?)?}else{c.method(this,S("stageIndex"),&[c.get(c.wait(c.method(this,S("request"),&[c.method(c.load("m_drivers_lamzu_hid",super::m_drivers_lamzu_hid::init,"PROFILE_READ")?,S("activeStage"),&[v_profile_107.get()])?])?)?,D(1.0))?,c.get(v_stages_112.get(),S("length"))?])?}});
store(&v_pollingRate_114,c.wait(c.method(this,S("request"),&[c.method(c.load("m_drivers_lamzu_hid",super::m_drivers_lamzu_hid::init,"PROFILE_READ")?,S("pollingRate"),&[v_profile_107.get()])?])?)?);
store(&v_liftOffDistance_115,c.wait(c.method(this,S("request"),&[c.method(c.load("m_drivers_lamzu_hid",super::m_drivers_lamzu_hid::init,"PROFILE_READ")?,S("liftOffDistance"),&[v_profile_107.get()])?])?)?);
store(&v_separateAxesUnsupported_116,B(c.eq('v_opt_136: {c.get({let optional=c.method(this,S("profile"),&[])?;if optional.nil(){break 'v_opt_136 U;}optional},S("separateDpiAxes"))?},B(false))));
store(&v_separateAxes_117,{if c.truth(v_separateAxesUnsupported_116.get()){Null}else{c.wait(c.method({if c.truth(v_luna_108.get()){c.method(this,S("readLunaFury"),&[c.method(c.load("m_lamzu_lunafury_onboard",super::m_lamzu_lunafury_onboard::init,"LUNAFURY_ONBOARD_READ")?,S("separateAxes"),&[v_profile_107.get()])?])?}else{c.method(this,S("request"),&[c.method(c.load("m_drivers_lamzu_hid",super::m_drivers_lamzu_hid::init,"PROFILE_READ")?,S("separateAxes"),&[v_profile_107.get()])?])?}},S("catch"),&[c.func(v_callback_137,false,Some(this),&[])])?)?}});
store(&v_angleSnapping_118,c.wait(c.method(c.method(this,S("request"),&[c.method(c.load("m_drivers_lamzu_hid",super::m_drivers_lamzu_hid::init,"PROFILE_READ")?,S("angleSnapping"),&[v_profile_107.get()])?])?,S("catch"),&[c.func(v_callback_138,false,Some(this),&[])])?)?);
store(&v_motionSync_119,c.wait(c.method(c.method(this,S("request"),&[c.method(c.load("m_drivers_lamzu_hid",super::m_drivers_lamzu_hid::init,"PROFILE_READ")?,S("motionSync"),&[v_profile_107.get()])?])?,S("catch"),&[c.func(v_callback_139,false,Some(this),&[])])?)?);
store(&v_competitiveMode_120,c.wait(c.method(c.method(this,S("request"),&[c.method(c.load("m_drivers_lamzu_hid",super::m_drivers_lamzu_hid::init,"PROFILE_READ")?,S("competitiveMode"),&[v_profile_107.get()])?])?,S("catch"),&[c.func(v_callback_140,false,Some(this),&[])])?)?);
store(&v_hyperMode_121,{if c.truth(B(c.eq('v_opt_141: {c.get({let optional=c.method(this,S("profile"),&[])?;if optional.nil(){break 'v_opt_141 U;}optional},S("hyperMode"))?},B(false)))){Null}else{c.wait(c.method(c.method(this,S("request"),&[c.method(c.load("m_drivers_lamzu_hid",super::m_drivers_lamzu_hid::init,"PROFILE_READ")?,S("hyperMode"),&[v_profile_107.get()])?])?,S("catch"),&[c.func(v_callback_142,false,Some(this),&[])])?)?}});
store(&v_rippleControl_122,c.wait(c.method(c.method(this,S("request"),&[c.method(c.load("m_drivers_lamzu_hid",super::m_drivers_lamzu_hid::init,"PROFILE_READ")?,S("rippleControl"),&[v_profile_107.get()])?])?,S("catch"),&[c.func(v_callback_143,false,Some(this),&[])])?)?);
store(&v_dongleLed_123,{if c.truth('v_opt_144: {c.get({let optional=c.method(this,S("profile"),&[])?;if optional.nil(){break 'v_opt_144 U;}optional},S("dongleLed"))?}){c.wait(c.method(c.method(this,S("request"),&[c.method(c.load("m_drivers_lamzu_hid",super::m_drivers_lamzu_hid::init,"PROFILE_READ")?,S("dongleLed"),&[v_profile_107.get()])?])?,S("catch"),&[c.func(v_callback_145,false,Some(this),&[])])?)?}else{Null}});
store(&v_lunafury_124,{if c.truth(B(c.eq(c.method(this,S("deviceBrand"),&[])?,S("LunaFury")))){c.wait(c.method(this,S("readLunaFurySettings"),&[v_profile_107.get()])?)?}else{U}});
store(&v_buttons_125,{if c.truth(v_luna_108.get()){c.wait(c.method(this,S("readLunaFuryButtons"),&[v_profile_107.get()])?)?}else{U}});
store(&v_stage_126,c.get(v_stages_112.get(),v_activeStage_113.get())?);
if c.truth(B(!c.truth(v_stage_126.get()))){return Err(c.new_(c.global("Error"),&[S("The mouse did not report any DPI stages.")])?);}
store(&v_magneticButtons_127,{if c.truth('v_opt_146: {c.get({let optional=c.method(this,S("profile"),&[])?;if optional.nil(){break 'v_opt_146 U;}optional},S("magnetic"))?}){c.wait(c.method(c.method(this,S("readMagnetic"),&[v_profile_107.get()])?,S("catch"),&[c.func(v_callback_147,false,Some(this),&[])])?)?}else{U}});
return Ok({let obj=this;let key=S("lastStatus");c.set(obj,key,{let v_obj_148=c.obj(&[]);c.copy(v_obj_148,{if c.truth(v_magneticButtons_127.get()){c.obj(&[(S("magneticButtons"),v_magneticButtons_127.get())])}else{c.obj(&[])}})?;
c.set(v_obj_148,S("brand"),c.method(this,S("deviceBrand"),&[])?)?;
c.set(v_obj_148,S("name"),c.method(this,S("displayName"),&[])?)?;
c.set(v_obj_148,S("ui"),{let v_obj_149=c.obj(&[]);c.set(v_obj_149,S("family"),{let left='v_opt_150: {c.get({let optional=c.method(this,S("profile"),&[])?;if optional.nil(){break 'v_opt_150 U;}optional},S("uiFamily"))?};if left.nil(){S("lamzu")}else{left}})?;
c.set(v_obj_149,S("hideUnsupportedPollingRates"),B(true))?;
c.set(v_obj_149,S("forceShowBattery"),B(true))?;
c.copy(v_obj_149,{if c.truth(v_luna_108.get()){c.obj(&[(S("dpiStageEditor"),c.obj(&[(S("maxStages"),c.method(this,S("maxDpiStages"),&[])?),
(S("countEditable"),B(true)),
(S("minDpi"),D(50.0)),
(S("maxDpi"),c.method(this,S("maxDpi"),&[])?),
(S("stepDpi"),c.load("m_drivers_lamzu_hid",super::m_drivers_lamzu_hid::init,"DPI_STEP")?)]))])}else{c.obj(&[])}})?;v_obj_149})?;
c.set(v_obj_148,S("batteryPercent"),{if c.truth(B(c.cmp(c.get(v_battery_105.get(),D(1.0))?,D(100.0))<=0.0)){c.get(v_battery_105.get(),D(1.0))?}else{Null}})?;
c.set(v_obj_148,S("batteryState"),{if c.truth(B(c.eq(c.get(v_battery_105.get(),D(0.0))?,D(1.0)))){S("Charging")}else{S("Discharging")}})?;
c.set(v_obj_148,S("dpi"),c.get(v_stage_126.get(),S("x"))?)?;
c.set(v_obj_148,S("dpiY"),c.get(v_stage_126.get(),S("y"))?)?;
c.set(v_obj_148,S("supportsSeparateDpiAxes"),{if c.truth(v_luna_108.get()){{if c.truth(v_separateAxesUnsupported_116.get()){B(false)}else{{if c.truth(B(c.eq(v_separateAxes_117.get(),Null))){U}else{B(!c.eq(c.call(c.load("m_lamzu_lunafury_onboard",super::m_lamzu_lunafury_onboard::init,"lunafuryDecodeSeparateAxes")?,U,&[v_separateAxes_117.get()])?,U))}}}}}else{{if c.truth(v_separateAxes_117.get()){B(c.eq(c.get(v_separateAxes_117.get(),D(1.0))?,D(1.0)))}else{B(false)}}}})?;
c.copy(v_obj_148,{if c.truth(v_luna_108.get()){c.obj(&[(S("dpiStages"),c.method(v_stages_112.get(),S("map"),&[c.func(v_callback_151,false,Some(this),&[])])?),
(S("dpiStagesY"),c.method(v_stages_112.get(),S("map"),&[c.func(v_callback_153,false,Some(this),&[])])?),
(S("activeDpiStage"),v_activeStage_113.get())])}else{c.obj(&[])}})?;
c.set(v_obj_148,S("pollingRateHz"),c.method(this,S("decodePollingRate"),&[c.get(v_pollingRate_114.get(),D(1.0))?])?)?;
c.set(v_obj_148,S("supportedPollingRates"),c.method(this,S("getSupportedPollingRates"),&[])?)?;
c.set(v_obj_148,S("activeProfile"),{if c.truth(v_activeProfileReply_106.get()){c.get(v_activeProfileReply_106.get(),D(0.0))?}else{Null}})?;
c.copy(v_obj_148,{if c.truth({let left={let left={let left=v_luna_108.get();if c.truth(left){v_activeProfileReply_106.get()}else{left}};if c.truth(left){B(c.cmp(c.get(v_activeProfileReply_106.get(),D(0.0))?,D(1.0))>=0.0)}else{left}};if c.truth(left){B(c.cmp(c.get(v_activeProfileReply_106.get(),D(0.0))?,D(3.0))<=0.0)}else{left}}){c.obj(&[(S("profileCount"),D(3.0))])}else{c.obj(&[])}})?;
c.set(v_obj_148,S("angleSnapping"),{if c.truth(v_angleSnapping_118.get()){B(c.eq(c.get(v_angleSnapping_118.get(),D(1.0))?,D(1.0)))}else{Null}})?;
c.set(v_obj_148,S("motionSync"),{if c.truth(v_motionSync_119.get()){B(c.eq(c.get(v_motionSync_119.get(),D(1.0))?,D(1.0)))}else{Null}})?;
c.set(v_obj_148,S("performanceMode"),{if c.truth(v_competitiveMode_120.get()){B(c.eq(c.get(v_competitiveMode_120.get(),D(1.0))?,D(1.0)))}else{Null}})?;
c.set(v_obj_148,S("hyperMode"),{if c.truth(v_hyperMode_121.get()){B(c.eq(c.get(v_hyperMode_121.get(),D(1.0))?,D(1.0)))}else{Null}})?;
c.set(v_obj_148,S("rippleControl"),{if c.truth(v_rippleControl_122.get()){B(c.eq(c.get(v_rippleControl_122.get(),D(1.0))?,D(1.0)))}else{Null}})?;
c.copy(v_obj_148,{if c.truth(v_lunafury_124.get()){c.obj(&[(S("lunafury"),{let v_obj_155=c.obj(&[]);c.copy(v_obj_155,c.get(v_lunafury_124.get(),S("settings"))?)?;
c.set(v_obj_155,S("dpiStorage"),c.call(c.load("m_lamzu_lunafury_onboard",super::m_lamzu_lunafury_onboard::init,"lunafuryDecodeDpiStorage")?,U,&[v_dpiRaw_111.get(),c.method(this,S("maxDpiStages"),&[])?])?)?;v_obj_155}),
(S("angleTuning"),c.get(v_lunafury_124.get(),S("angle"))?)])}else{c.obj(&[])}})?;
c.copy(v_obj_148,v_buttons_125.get())?;
c.set(v_obj_148,S("dongleLedEnabled"),{if c.truth(v_dongleLed_123.get()){B(c.eq(c.get(v_dongleLed_123.get(),D(1.0))?,D(1.0)))}else{Null}})?;
c.set(v_obj_148,S("connectionType"),{if c.truth(c.val(v_wireless_102)){S("Wireless")}else{S("Wired")}})?;
c.set(v_obj_148,S("connectionDetail"),{if c.truth(c.val(v_wireless_102)){S("2.4 GHz receiver")}else{S("Wired USB")}})?;
c.set(v_obj_148,S("debounceMs"),{if c.truth(v_debounce_110.get()){c.get(v_debounce_110.get(),D(1.0))?}else{Null}})?;
c.set(v_obj_148,S("sleepTimeout"),c.method(this,S("decodeSleepTimeout"),&[v_sleepTimeout_109.get()])?)?;
c.set(v_obj_148,S("liftOffDistance"),c.method(this,S("decodeLiftOffDistance"),&[c.get(v_liftOffDistance_115.get(),D(1.0))?])?)?;
c.copy(v_obj_148,{if c.truth('v_opt_156: {c.get({let optional=c.method(this,S("profile"),&[])?;if optional.nil(){break 'v_opt_156 U;}optional},S("liftOffDistances"))?}){c.obj(&[(S("supportedLiftOffDistances"),c.list(&{let mut v_v_157=Vec::new();v_v_157.extend(c.items(c.get(c.method(this,S("profile"),&[])?,S("liftOffDistances"))?)?);v_v_157}))])}else{c.obj(&[])}})?;
c.set(v_obj_148,S("firmware"),{if c.truth(v_dongleFirmware_104.get()){c.list(&[c.method(this,S("decodeFirmware"),&[S("Mouse"),v_firmware_103.get()])?,c.method(this,S("decodeFirmware"),&[S("Dongle"),v_dongleFirmware_104.get()])?])}else{c.list(&[c.method(this,S("decodeFirmware"),&[S("Mouse"),v_firmware_103.get()])?])}})?;v_obj_148})?});
}
Ok(U)
}
// callback @ 316
fn v_callback_168(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_stage_169=Cell::new(U);
store(&v_stage_169,arg(args,0));
Ok(c.get(v_stage_169.get(),S("x"))?)
}
// callback @ 316
fn v_callback_170(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_stage_171=Cell::new(U);
store(&v_stage_171,arg(args,0));
Ok(c.get(v_stage_171.get(),S("y"))?)
}
// LamzuHidClient_readLiveStatus @ 308
fn v_LamzuHidClient_readLiveStatus_158(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_previous_159=Cell::new(U);
store(&v_previous_159,arg(args,0));
{
let v_dpi_160=Cell::new(U);
let v_battery_161=Cell::new(U);
let v_pollingRate_162=Cell::new(U);
store(&v_dpi_160,c.obj(&[]));
if c.truth(B(c.eq(c.method(this,S("deviceBrand"),&[])?,S("LunaFury")))){{
let v_profile_163=Cell::new(U);
let v_raw_164=Cell::new(U);
let v_stages_165=Cell::new(U);
let v_active_166=Cell::new(U);
store(&v_profile_163,c.wait(c.method(this,S("currentProfile"),&[])?)?);
if c.truth(B(!c.eq(v_profile_163.get(),c.get(v_previous_159.get(),S("activeProfile"))?))){return Ok(c.method(this,S("readStatusNow"),&[])?);}
let v_v_167=c.wait(c.method(this,S("readDpiTable"),&[v_profile_163.get()])?)?;store(&v_raw_164,c.get(v_v_167,S("raw"))?);store(&v_stages_165,c.get(v_v_167,S("stages"))?);
store(&v_active_166,c.wait(c.method(this,S("readLunaFuryStage"),&[v_profile_163.get(),c.get(v_stages_165.get(),S("length"))?])?)?);
let _={store(&v_dpi_160,c.obj(&[(S("dpiStages"),c.method(v_stages_165.get(),S("map"),&[c.func(v_callback_168,false,Some(this),&[])])?),
(S("dpiStagesY"),c.method(v_stages_165.get(),S("map"),&[c.func(v_callback_170,false,Some(this),&[])])?),
(S("activeDpiStage"),v_active_166.get()),
(S("dpi"),c.get(c.get(v_stages_165.get(),v_active_166.get())?,S("x"))?),
(S("dpiY"),c.get(c.get(v_stages_165.get(),v_active_166.get())?,S("y"))?),
(S("lunafury"),{let v_obj_172=c.obj(&[]);c.copy(v_obj_172,c.get(v_previous_159.get(),S("lunafury"))?)?;
c.set(v_obj_172,S("dpiStorage"),c.call(c.load("m_lamzu_lunafury_onboard",super::m_lamzu_lunafury_onboard::init,"lunafuryDecodeDpiStorage")?,U,&[v_raw_164.get(),c.method(this,S("maxDpiStages"),&[])?])?)?;v_obj_172})]))};
}}
store(&v_battery_161,c.wait(c.method(this,S("request"),&[c.get(c.load("m_drivers_lamzu_hid",super::m_drivers_lamzu_hid::init,"READ")?,S("battery"))?])?)?);
store(&v_pollingRate_162,c.wait(c.method(this,S("request"),&[c.method(c.load("m_drivers_lamzu_hid",super::m_drivers_lamzu_hid::init,"PROFILE_READ")?,S("pollingRate"),&[c.get(this,S("activeProfile"))?])?])?)?);
return Ok({let obj=this;let key=S("lastStatus");c.set(obj,key,{let v_obj_173=c.obj(&[]);c.copy(v_obj_173,v_previous_159.get())?;
c.copy(v_obj_173,v_dpi_160.get())?;
c.set(v_obj_173,S("batteryPercent"),{if c.truth(B(c.cmp(c.get(v_battery_161.get(),D(1.0))?,D(100.0))<=0.0)){c.get(v_battery_161.get(),D(1.0))?}else{Null}})?;
c.set(v_obj_173,S("batteryState"),{if c.truth(B(c.eq(c.get(v_battery_161.get(),D(0.0))?,D(1.0)))){S("Charging")}else{S("Discharging")}})?;
c.set(v_obj_173,S("pollingRateHz"),c.method(this,S("decodePollingRate"),&[c.get(v_pollingRate_162.get(),D(1.0))?])?)?;v_obj_173})?});
}
Ok(U)
}
// LamzuHidClient_requireLunaFury @ 330
fn v_LamzuHidClient_requireLunaFury_174(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

if c.truth(B(!c.eq(c.method(this,S("deviceBrand"),&[])?,S("LunaFury")))){return Err(c.new_(c.global("Error"),&[S("This control is only available on LunaFury mice.")])?);}
}
Ok(U)
}
// callback @ 341
fn v_callback_180(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_profile_177=caps[0];
let v_button_178=caps[1];
let v_payload_181=Cell::new(U);
store(&v_payload_181,arg(args,0));
Ok({let left=B(c.eq(c.get(v_payload_181.get(),D(0.0))?,c.val(v_profile_177)));if c.truth(left){{let left=B(c.eq(c.val(v_button_178),U));if !c.truth(left){B(c.eq(c.get(v_payload_181.get(),D(2.0))?,c.val(v_button_178)))}else{left}}}else{left}})
}
// LamzuHidClient_readLunaFury @ 334
fn v_LamzuHidClient_readLunaFury_175(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_spec_176=Cell::new(U);
store(&v_spec_176,arg(args,0));
{
let v_profile_177=c.slot(U);
let v_button_178=c.slot(U);
c.assign(v_profile_177,c.get(c.get(v_spec_176.get(),S("args"))?,D(0.0))?);
c.assign(v_button_178,{if c.truth({let left=B(c.eq(c.get(v_spec_176.get(),S("page"))?,c.get(c.load("m_drivers_lamzu_hid",super::m_drivers_lamzu_hid::init,"PAGE")?,S("device"))?));if c.truth(left){B(c.eq(c.get(v_spec_176.get(),S("command"))?,D(146.0)))}else{left}}){c.get(c.get(v_spec_176.get(),S("args"))?,D(2.0))?}else{U}});
return Ok(c.method(this,S("request"),&[{let v_obj_179=c.obj(&[]);c.copy(v_obj_179,v_spec_176.get())?;
c.set(v_obj_179,S("matchesReply"),c.func(v_callback_180,false,Some(this),&[v_profile_177,v_button_178]))?;v_obj_179}])?);
}
Ok(U)
}
// callback @ 346
fn v_callback_197(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(Null)
}
// callback @ 346
fn v_callback_195(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_spec_196=Cell::new(U);
store(&v_spec_196,arg(args,0));
Ok(c.method(c.method(this,S("readLunaFury"),&[{let v_obj_198=c.obj(&[]);c.copy(v_obj_198,v_spec_196.get())?;
c.set(v_obj_198,S("attempts"),D(2.0))?;v_obj_198}])?,S("catch"),&[c.func(v_callback_197,false,Some(this),&[])])?)
}
// callback @ 356
fn v_callback_199(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(Null)
}
// callback @ 357
fn v_callback_200(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(Null)
}
// LamzuHidClient_readLunaFurySettings @ 345
fn v_LamzuHidClient_readLunaFurySettings_182(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_profile_183=Cell::new(U);
store(&v_profile_183,arg(args,0));
{
let v_optional_184=Cell::new(U);
let v_lightningMode_185=Cell::new(U);
let v_leftDebounceMs_186=Cell::new(U);
let v_rightDebounceMs_187=Cell::new(U);
let v_middleDebounceMs_188=Cell::new(U);
let v_wheelGuard_189=Cell::new(U);
let v_angle_190=Cell::new(U);
let v_buttonPollingRateHz_191=Cell::new(U);
let v_separateDpiAxes_192=Cell::new(U);
let v_receiverLightMode_193=Cell::new(U);
let v_bottomButtonMode_194=Cell::new(U);
store(&v_optional_184,c.func(v_callback_195,false,Some(this),&[]));
store(&v_lightningMode_185,c.call(c.load("m_lamzu_lunafury",super::m_lamzu_lunafury::init,"lunafuryDecodeLightning")?,U,&[c.wait(c.call(v_optional_184.get(),U,&[c.method(c.load("m_lamzu_lunafury",super::m_lamzu_lunafury::init,"LUNAFURY_READ")?,S("lightning"),&[v_profile_183.get()])?])?)?])?);
store(&v_leftDebounceMs_186,c.call(c.load("m_lamzu_lunafury",super::m_lamzu_lunafury::init,"lunafuryDecodeButtonDebounce")?,U,&[c.wait(c.call(v_optional_184.get(),U,&[c.method(c.load("m_lamzu_lunafury",super::m_lamzu_lunafury::init,"LUNAFURY_READ")?,S("buttonDebounce"),&[v_profile_183.get(),S("left")])?])?)?,S("left")])?);
store(&v_rightDebounceMs_187,c.call(c.load("m_lamzu_lunafury",super::m_lamzu_lunafury::init,"lunafuryDecodeButtonDebounce")?,U,&[c.wait(c.call(v_optional_184.get(),U,&[c.method(c.load("m_lamzu_lunafury",super::m_lamzu_lunafury::init,"LUNAFURY_READ")?,S("buttonDebounce"),&[v_profile_183.get(),S("right")])?])?)?,S("right")])?);
store(&v_middleDebounceMs_188,c.call(c.load("m_lamzu_lunafury",super::m_lamzu_lunafury::init,"lunafuryDecodeButtonDebounce")?,U,&[c.wait(c.call(v_optional_184.get(),U,&[c.method(c.load("m_lamzu_lunafury",super::m_lamzu_lunafury::init,"LUNAFURY_READ")?,S("buttonDebounce"),&[v_profile_183.get(),S("middle")])?])?)?,S("middle")])?);
store(&v_wheelGuard_189,c.call(c.load("m_lamzu_lunafury",super::m_lamzu_lunafury::init,"lunafuryDecodeWheelGuard")?,U,&[c.wait(c.call(v_optional_184.get(),U,&[c.method(c.load("m_lamzu_lunafury",super::m_lamzu_lunafury::init,"LUNAFURY_READ")?,S("wheelGuard"),&[v_profile_183.get()])?])?)?])?);
store(&v_angle_190,c.call(c.load("m_lamzu_lunafury",super::m_lamzu_lunafury::init,"lunafuryDecodeAngle")?,U,&[c.wait(c.call(v_optional_184.get(),U,&[c.method(c.load("m_lamzu_lunafury",super::m_lamzu_lunafury::init,"LUNAFURY_READ")?,S("angle"),&[v_profile_183.get()])?])?)?])?);
store(&v_buttonPollingRateHz_191,c.call(c.load("m_lamzu_lunafury_onboard",super::m_lamzu_lunafury_onboard::init,"lunafuryDecodeButtonRate")?,U,&[c.wait(c.call(v_optional_184.get(),U,&[c.method(c.load("m_lamzu_lunafury_onboard",super::m_lamzu_lunafury_onboard::init,"LUNAFURY_ONBOARD_READ")?,S("buttonRate"),&[v_profile_183.get()])?])?)?])?);
store(&v_separateDpiAxes_192,c.call(c.load("m_lamzu_lunafury_onboard",super::m_lamzu_lunafury_onboard::init,"lunafuryDecodeSeparateAxes")?,U,&[c.wait(c.call(v_optional_184.get(),U,&[c.method(c.load("m_lamzu_lunafury_onboard",super::m_lamzu_lunafury_onboard::init,"LUNAFURY_ONBOARD_READ")?,S("separateAxes"),&[v_profile_183.get()])?])?)?])?);
store(&v_receiverLightMode_193,{if c.truth(B(!c.eq(c.call(c.load("m_lamzu_lunafury_power",super::m_lamzu_lunafury_power::init,"lunafuryReceiverLightTarget")?,U,&[c.get(c.get(this,S("device"))?,S("productId"))?])?,U))){c.call(c.load("m_lamzu_lunafury_power",super::m_lamzu_lunafury_power::init,"lunafuryDecodeReceiverLight")?,U,&[c.wait(c.method(c.method(this,S("readReceiverLight"),&[D(2.0)])?,S("catch"),&[c.func(v_callback_199,false,Some(this),&[])])?)?])?}else{U}});
store(&v_bottomButtonMode_194,c.call(c.load("m_lamzu_lunafury_power",super::m_lamzu_lunafury_power::init,"lunafuryDecodeBottomButton")?,U,&[c.wait(c.method(c.method(this,S("readLunaFuryBottomButton"),&[v_profile_183.get(),D(2.0)])?,S("catch"),&[c.func(v_callback_200,false,Some(this),&[])])?)?,v_profile_183.get()])?);
return Ok(c.obj(&[(S("settings"),{let v_obj_201=c.obj(&[]);c.set(v_obj_201,S("lightningMode"),v_lightningMode_185.get())?;
c.set(v_obj_201,S("leftDebounceMs"),v_leftDebounceMs_186.get())?;
c.set(v_obj_201,S("rightDebounceMs"),v_rightDebounceMs_187.get())?;
c.set(v_obj_201,S("middleDebounceMs"),v_middleDebounceMs_188.get())?;
c.set(v_obj_201,S("wheelGuard"),v_wheelGuard_189.get())?;
c.copy(v_obj_201,{if c.truth(B(!c.eq(v_bottomButtonMode_194.get(),U))){c.obj(&[(S("bottomButtonMode"),v_bottomButtonMode_194.get())])}else{c.obj(&[])}})?;
c.copy(v_obj_201,{if c.truth(B(!c.eq(v_receiverLightMode_193.get(),U))){c.obj(&[(S("receiverLightMode"),v_receiverLightMode_193.get())])}else{c.obj(&[])}})?;
c.copy(v_obj_201,{if c.truth(B(!c.eq(v_buttonPollingRateHz_191.get(),U))){c.obj(&[(S("buttonPollingRateHz"),v_buttonPollingRateHz_191.get()),
(S("supportedButtonPollingRates"),c.method(this,S("getLunaFuryButtonPollingRates"),&[])?)])}else{c.obj(&[])}})?;
c.copy(v_obj_201,{if c.truth(B(!c.eq(v_separateDpiAxes_192.get(),U))){c.obj(&[(S("separateDpiAxes"),v_separateDpiAxes_192.get())])}else{c.obj(&[])}})?;v_obj_201}),
(S("angle"),v_angle_190.get())]));
}
Ok(U)
}
// callback @ 367
fn v_callback_206(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_profile_203=caps[0];
let v_reply_207=Cell::new(U);
store(&v_reply_207,arg(args,0));
Ok({let left={let left=B(c.eq(c.get(v_reply_207.get(),D(0.0))?,c.val(v_profile_203)));if c.truth(left){B(c.eq(c.get(v_reply_207.get(),D(1.0))?,D(20.0)))}else{left}};if c.truth(left){B(c.eq(c.get(v_reply_207.get(),D(2.0))?,D(0.0)))}else{left}})
}
// LamzuHidClient_readLunaFuryBottomButton @ 365
fn v_LamzuHidClient_readLunaFuryBottomButton_202(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_profile_203=c.slot(U);
let v_attempts_204=Cell::new(U);
c.assign(v_profile_203,arg(args,0));
store(&v_attempts_204,arg(args,1));
{

return Ok(c.method(this,S("request"),&[{let v_obj_205=c.obj(&[]);c.copy(v_obj_205,c.call(c.load("m_lamzu_lunafury_power",super::m_lamzu_lunafury_power::init,"lunafuryReadBottomButton")?,U,&[c.val(v_profile_203)])?)?;
c.set(v_obj_205,S("attempts"),v_attempts_204.get())?;
c.set(v_obj_205,S("matchesReply"),c.func(v_callback_206,false,Some(this),&[v_profile_203]))?;v_obj_205}])?);
}
Ok(U)
}
// callback @ 372
fn v_callback_210(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_mode_209=caps[0];


{
let v_profile_211=Cell::new(U);
let v_previous_212=Cell::new(U);
let v_confirmed_213=Cell::new(U);
store(&v_profile_211,c.wait(c.method(this,S("currentProfile"),&[])?)?);
store(&v_previous_212,c.call(c.load("m_lamzu_lunafury_power",super::m_lamzu_lunafury_power::init,"lunafuryDecodeBottomButton")?,U,&[c.wait(c.method(this,S("readLunaFuryBottomButton"),&[v_profile_211.get()])?)?,v_profile_211.get()])?);
if c.truth(B(c.eq(v_previous_212.get(),U))){return Err(c.new_(c.global("Error"),&[S("The bottom-button binding is unsupported or unknown.")])?);}
let _=c.wait(c.method(this,S("request"),&[c.call(c.load("m_lamzu_lunafury_power",super::m_lamzu_lunafury_power::init,"lunafuryWriteBottomButton")?,U,&[v_profile_211.get(),c.val(v_mode_209)])?])?)?;
store(&v_confirmed_213,c.call(c.load("m_lamzu_lunafury_power",super::m_lamzu_lunafury_power::init,"lunafuryDecodeBottomButton")?,U,&[c.wait(c.method(this,S("readLunaFuryBottomButton"),&[v_profile_211.get()])?)?,v_profile_211.get()])?);
if c.truth(B(!c.eq(v_confirmed_213.get(),c.val(v_mode_209)))){return Err(c.new_(c.global("Error"),&[S("The mouse did not confirm the bottom-button mode.")])?);}
let _=c.method(this,S("patchLunaFury"),&[c.obj(&[(S("bottomButtonMode"),v_confirmed_213.get())])])?;
return Ok(v_confirmed_213.get());
}
Ok(U)
}
// LamzuHidClient_setLunaFuryBottomButtonMode @ 369
fn v_LamzuHidClient_setLunaFuryBottomButtonMode_208(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_mode_209=c.slot(U);
c.assign(v_mode_209,arg(args,0));
{

let _=c.method(this,S("requireLunaFury"),&[])?;
let _=c.call(c.load("m_lamzu_lunafury_power",super::m_lamzu_lunafury_power::init,"lunafuryWriteBottomButton")?,U,&[D(1.0),c.val(v_mode_209)])?;
return Ok(c.method(this,S("onboardOperation"),&[c.func(v_callback_210,true,Some(this),&[v_mode_209])])?);
}
Ok(U)
}
// LamzuHidClient_getLunaFuryButtonPollingRates @ 385
fn v_LamzuHidClient_getLunaFuryButtonPollingRates_214(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

let _=c.method(this,S("requireLunaFury"),&[])?;
return Ok({if c.truth(B(c.eq(c.get(c.get(this,S("device"))?,S("productId"))?,D(50.0)))){c.list(&[D(1000.0)])}else{c.list(&[D(1000.0),D(2000.0),D(4000.0),D(8000.0)])}});
}
Ok(U)
}
// callback @ 392
fn v_callback_222(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_profile_216=caps[0];
let v_spec_219=caps[1];
let v_reply_223=Cell::new(U);
store(&v_reply_223,arg(args,0));
Ok({let left={let left=B(c.eq(c.get(v_reply_223.get(),D(0.0))?,c.val(v_profile_216)));if c.truth(left){B(c.eq(c.get(v_reply_223.get(),D(1.0))?,c.get(c.get(c.val(v_spec_219),S("args"))?,D(1.0))?))}else{left}};if c.truth(left){B(c.eq(c.get(v_reply_223.get(),D(2.0))?,D(0.0)))}else{left}})
}
// LamzuHidClient_readLunaFuryButton @ 389
fn v_LamzuHidClient_readLunaFuryButton_215(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_profile_216=c.slot(U);
let v_button_217=Cell::new(U);
let v_attempts_218=Cell::new(U);
c.assign(v_profile_216,arg(args,0));
store(&v_button_217,arg(args,1));
store(&v_attempts_218,arg(args,2));
{
let v_spec_219=c.slot(U);
let v_payload_220=Cell::new(U);
c.assign(v_spec_219,c.call(c.load("m_lamzu_lunafury_buttons",super::m_lamzu_lunafury_buttons::init,"lunafuryReadButton")?,U,&[c.val(v_profile_216),v_button_217.get()])?);
store(&v_payload_220,c.wait(c.method(this,S("request"),&[{let v_obj_221=c.obj(&[]);c.copy(v_obj_221,c.val(v_spec_219))?;
c.set(v_obj_221,S("attempts"),v_attempts_218.get())?;
c.set(v_obj_221,S("matchesReply"),c.func(v_callback_222,false,Some(this),&[v_profile_216,v_spec_219]))?;v_obj_221}])?)?);
return Ok(c.call(c.load("m_lamzu_lunafury_buttons",super::m_lamzu_lunafury_buttons::init,"lunafuryDecodeButton")?,U,&[v_payload_220.get(),c.val(v_profile_216),v_button_217.get()])?);
}
Ok(U)
}
// callback @ 399
fn v_callback_232(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(Null)
}
// LamzuHidClient_readLunaFuryButtons @ 395
fn v_LamzuHidClient_readLunaFuryButtons_224(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_profile_225=Cell::new(U);
store(&v_profile_225,arg(args,0));
{
let v_buttonMappings_226=Cell::new(U);
let v_fixedButtons_227=Cell::new(U);
store(&v_buttonMappings_226,c.obj(&[]));
store(&v_fixedButtons_227,c.list(&[S("Left")]));
{'v_loop_228: for elem in c.items(c.method(c.global("Object"),S("keys"),&[c.load("m_lamzu_lunafury_buttons",super::m_lamzu_lunafury_buttons::init,"LUNAFURY_BUTTON_IDS")?])?)?{c.step()?;let v_button_229=Cell::new(U);store(&v_button_229,elem);'v_loop_228_next: {{
let v_binding_230=Cell::new(U);
let v_action_231=Cell::new(U);
store(&v_binding_230,c.wait(c.method(c.method(this,S("readLunaFuryButton"),&[v_profile_225.get(),v_button_229.get(),D(2.0)])?,S("catch"),&[c.func(v_callback_232,false,Some(this),&[])])?)?);
if c.truth(B(!c.truth(v_binding_230.get()))){break 'v_loop_228_next;}
store(&v_action_231,c.call(c.load("m_lamzu_lunafury_buttons",super::m_lamzu_lunafury_buttons::init,"lunafuryDecodeButtonAction")?,U,&[v_binding_230.get()])?);
let _={let obj=v_buttonMappings_226.get();let key=v_button_229.get();c.set(obj,key,v_action_231.get())?};
if c.truth({let left=B(!c.eq(v_button_229.get(),S("Left")));if c.truth(left){B(!c.truth(c.call(c.load("m_lamzu_lunafury_buttons",super::m_lamzu_lunafury_buttons::init,"lunafuryButtonActionWritable")?,U,&[v_action_231.get()])?))}else{left}}){let _=c.method(v_fixedButtons_227.get(),S("push"),&[v_button_229.get()])?;}
}}}}
return Ok({if c.truth(c.get(c.method(c.global("Object"),S("keys"),&[v_buttonMappings_226.get()])?,S("length"))?){c.obj(&[(S("buttonMappings"),v_buttonMappings_226.get()),
(S("fixedButtons"),v_fixedButtons_227.get()),
(S("buttonOptions"),c.list(&{let mut v_v_233=Vec::new();v_v_233.extend(c.items(c.load("m_lamzu_lunafury_buttons",super::m_lamzu_lunafury_buttons::init,"LUNAFURY_BUTTON_ACTIONS")?)?);v_v_233}))])}else{c.obj(&[])}});
}
Ok(U)
}
// callback @ 416
fn v_callback_237(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_button_235=caps[0];
let v_action_236=caps[1];


{
let v_profile_238=Cell::new(U);
let v_previous_239=Cell::new(U);
let v_confirmed_240=Cell::new(U);
store(&v_profile_238,c.wait(c.method(this,S("currentProfile"),&[])?)?);
store(&v_previous_239,c.wait(c.method(this,S("readLunaFuryButton"),&[v_profile_238.get(),c.val(v_button_235)])?)?);
if c.truth(B(!c.truth(c.call(c.load("m_lamzu_lunafury_buttons",super::m_lamzu_lunafury_buttons::init,"lunafuryButtonActionWritable")?,U,&[c.call(c.load("m_lamzu_lunafury_buttons",super::m_lamzu_lunafury_buttons::init,"lunafuryDecodeButtonAction")?,U,&[v_previous_239.get()])?])?))){{

return Err(c.new_(c.global("Error"),&[S("Existing macros and unknown assignments are read-only.")])?);
}}
let _=c.wait(c.method(this,S("request"),&[c.call(c.load("m_lamzu_lunafury_buttons",super::m_lamzu_lunafury_buttons::init,"lunafuryWriteButton")?,U,&[v_profile_238.get(),c.val(v_button_235),c.val(v_action_236)])?])?)?;
store(&v_confirmed_240,c.call(c.load("m_lamzu_lunafury_buttons",super::m_lamzu_lunafury_buttons::init,"lunafuryDecodeButtonAction")?,U,&[c.wait(c.method(this,S("readLunaFuryButton"),&[v_profile_238.get(),c.val(v_button_235)])?)?])?);
if c.truth(B(!c.eq(v_confirmed_240.get(),c.val(v_action_236)))){return Err(c.new_(c.global("Error"),&[S("The mouse did not confirm the button assignment.")])?);}
if c.truth('v_opt_241: {c.get({let optional=c.get(this,S("lastStatus"))?;if optional.nil(){break 'v_opt_241 U;}optional},S("buttonMappings"))?}){let _=c.method(this,S("patch"),&[c.obj(&[(S("buttonMappings"),{let v_obj_242=c.obj(&[]);c.copy(v_obj_242,c.get(c.get(this,S("lastStatus"))?,S("buttonMappings"))?)?;
c.set(v_obj_242,c.val(v_button_235),v_confirmed_240.get())?;v_obj_242})])])?;}
return Ok(v_confirmed_240.get());
}
Ok(U)
}
// LamzuHidClient_setButtonMapping @ 410
fn v_LamzuHidClient_setButtonMapping_234(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_button_235=c.slot(U);
let v_action_236=c.slot(U);
c.assign(v_button_235,arg(args,0));
c.assign(v_action_236,arg(args,1));
{

let _=c.method(this,S("requireLunaFury"),&[])?;
if c.truth({let left=B(!c.truth(c.call(c.load("m_lamzu_lunafury_buttons",super::m_lamzu_lunafury_buttons::init,"lunafuryIsMappedButton")?,U,&[c.val(v_button_235)])?));if !c.truth(left){B(c.eq(c.val(v_button_235),S("Left")))}else{left}}){return Err(c.new_(c.global("Error"),&[S("This LunaFury button is protected.")])?);}
let _=c.call(c.load("m_lamzu_lunafury_buttons",super::m_lamzu_lunafury_buttons::init,"lunafuryWriteButton")?,U,&[D(1.0),c.val(v_button_235),c.val(v_action_236)])?;
return Ok(c.method(this,S("onboardOperation"),&[c.func(v_callback_237,true,Some(this),&[v_button_235,v_action_236])])?);
}
Ok(U)
}
// callback @ 435
fn v_callback_245(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_hertz_244=caps[0];


{
let v_profile_246=Cell::new(U);
let v_confirmed_247=Cell::new(U);
store(&v_profile_246,c.wait(c.method(this,S("currentProfile"),&[])?)?);
let _=c.wait(c.method(this,S("request"),&[c.method(c.load("m_lamzu_lunafury_onboard",super::m_lamzu_lunafury_onboard::init,"LUNAFURY_ONBOARD_WRITE")?,S("buttonRate"),&[v_profile_246.get(),c.val(v_hertz_244)])?])?)?;
store(&v_confirmed_247,c.call(c.load("m_lamzu_lunafury_onboard",super::m_lamzu_lunafury_onboard::init,"lunafuryDecodeButtonRate")?,U,&[c.wait(c.method(this,S("readLunaFury"),&[c.method(c.load("m_lamzu_lunafury_onboard",super::m_lamzu_lunafury_onboard::init,"LUNAFURY_ONBOARD_READ")?,S("buttonRate"),&[v_profile_246.get()])?])?)?])?);
if c.truth(B(!c.eq(v_confirmed_247.get(),c.val(v_hertz_244)))){return Err(c.new_(c.global("Error"),&[S("The mouse did not confirm the button polling rate.")])?);}
let _=c.method(this,S("patchLunaFury"),&[c.obj(&[(S("buttonPollingRateHz"),v_confirmed_247.get())])])?;
return Ok(v_confirmed_247.get());
}
Ok(U)
}
// LamzuHidClient_setLunaFuryButtonPollingRate @ 431
fn v_LamzuHidClient_setLunaFuryButtonPollingRate_243(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_hertz_244=c.slot(U);
c.assign(v_hertz_244,arg(args,0));
{

let _=c.method(this,S("requireLunaFury"),&[])?;
if c.truth(B(!c.truth(c.method(c.method(this,S("getLunaFuryButtonPollingRates"),&[])?,S("includes"),&[c.val(v_hertz_244)])?))){return Err(c.new_(c.global("Error"),&[c.concat(&[S("This mouse does not support "),c.val(v_hertz_244),S(" Hz button polling.")])])?);}
return Ok(c.method(this,S("onboardOperation"),&[c.func(v_callback_245,true,Some(this),&[v_hertz_244])])?);
}
Ok(U)
}
// callback @ 448
fn v_callback_251(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

let _={let obj=this;let key=S("lastStatus");c.set(obj,key,Null)?};
}
Ok(U)
}
// LamzuHidClient_onboardOperation @ 446
fn v_LamzuHidClient_onboardOperation_248(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_operation_249=Cell::new(U);
store(&v_operation_249,arg(args,0));
{
let v_run_250=Cell::new(U);
store(&v_run_250,c.method(c.get(this,S("onboardQueue"))?,S("then"),&[v_operation_249.get(),v_operation_249.get()])?);
let _={let obj=this;let key=S("onboardQueue");c.set(obj,key,c.method(v_run_250.get(),S("catch"),&[c.func(v_callback_251,false,Some(this),&[])])?)?};
return Ok(v_run_250.get());
}
Ok(U)
}
// callback @ 453
fn v_callback_255(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_operation_253=caps[0];


Ok(c.call(c.val(v_operation_253),U,&[c.wait(c.method(this,S("currentProfile"),&[])?)?])?)
}
// LamzuHidClient_profileOperation @ 452
fn v_LamzuHidClient_profileOperation_252(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_operation_253=c.slot(U);
c.assign(v_operation_253,arg(args,0));
{
let v_run_254=Cell::new(U);
store(&v_run_254,c.func(v_callback_255,true,Some(this),&[v_operation_253]));
return Ok({if c.truth(B(c.eq(c.method(this,S("deviceBrand"),&[])?,S("LunaFury")))){c.method(this,S("onboardOperation"),&[v_run_254.get()])?}else{c.call(v_run_254.get(),U,&[])?}});
}
Ok(U)
}
// LamzuHidClient_readDpiTable @ 456
fn v_LamzuHidClient_readDpiTable_256(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_profile_257=Cell::new(U);
store(&v_profile_257,arg(args,0));
{
let v_luna_258=Cell::new(U);
let v_raw_259=Cell::new(U);
store(&v_luna_258,B(c.eq(c.method(this,S("deviceBrand"),&[])?,S("LunaFury"))));
store(&v_raw_259,{if c.truth(v_luna_258.get()){c.wait(c.method(this,S("readLunaFury"),&[{let v_obj_260=c.obj(&[]);c.copy(v_obj_260,c.method(c.load("m_lamzu_lunafury_onboard",super::m_lamzu_lunafury_onboard::init,"LUNAFURY_ONBOARD_READ")?,S("dpiStages"),&[v_profile_257.get(),c.method(this,S("maxDpiStages"),&[])?])?)?;
c.set(v_obj_260,S("full"),B(true))?;v_obj_260}])?)?}else{c.wait(c.method(this,S("request"),&[c.method(c.load("m_drivers_lamzu_hid",super::m_drivers_lamzu_hid::init,"PROFILE_READ")?,S("dpiStages"),&[v_profile_257.get(),c.method(this,S("maxDpiStages"),&[])?])?])?)?}});
return Ok(c.obj(&[(S("raw"),v_raw_259.get()),
(S("stages"),{if c.truth(v_luna_258.get()){c.call(c.load("m_lamzu_lunafury_onboard",super::m_lamzu_lunafury_onboard::init,"lunafuryDecodeDpiStages")?,U,&[v_raw_259.get(),c.method(this,S("maxDpiStages"),&[])?])?}else{c.method(this,S("decodeDpiStages"),&[v_raw_259.get()])?}})]));
}
Ok(U)
}
// LamzuHidClient_readLunaFuryStage @ 462
fn v_LamzuHidClient_readLunaFuryStage_261(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_profile_262=Cell::new(U);
let v_count_263=Cell::new(U);
store(&v_profile_262,arg(args,0));
store(&v_count_263,arg(args,1));
{
let v_reply_264=Cell::new(U);
store(&v_reply_264,c.wait(c.method(this,S("readLunaFury"),&[c.method(c.load("m_lamzu_lunafury_onboard",super::m_lamzu_lunafury_onboard::init,"LUNAFURY_ONBOARD_READ")?,S("activeStage"),&[v_profile_262.get()])?])?)?);
if c.truth({let left={let left=B(c.cmp(c.get(v_reply_264.get(),S("length"))?,D(2.0))<0.0);if !c.truth(left){B(c.cmp(c.get(v_reply_264.get(),D(1.0))?,D(1.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(c.get(v_reply_264.get(),D(1.0))?,v_count_263.get())>0.0)}else{left}}){return Err(c.new_(c.global("Error"),&[S("The mouse reported an invalid active DPI stage.")])?);}
return Ok(D(c.num(c.get(v_reply_264.get(),D(1.0))?)-c.num(D(1.0))));
}
Ok(U)
}
// callback @ 469
fn v_callback_269(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_stage_270=Cell::new(U);
store(&v_stage_270,arg(args,0));
Ok(c.get(v_stage_270.get(),S("x"))?)
}
// callback @ 469
fn v_callback_271(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_stage_272=Cell::new(U);
store(&v_stage_272,arg(args,0));
Ok(c.get(v_stage_272.get(),S("y"))?)
}
// LamzuHidClient_patchDpiTable @ 468
fn v_LamzuHidClient_patchDpiTable_265(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_stages_266=Cell::new(U);
let v_active_267=Cell::new(U);
let v_raw_268=Cell::new(U);
store(&v_stages_266,arg(args,0));
store(&v_active_267,arg(args,1));
store(&v_raw_268,arg(args,2));
{

let _=c.method(this,S("patch"),&[c.obj(&[(S("dpiStages"),c.method(v_stages_266.get(),S("map"),&[c.func(v_callback_269,false,Some(this),&[])])?),
(S("dpiStagesY"),c.method(v_stages_266.get(),S("map"),&[c.func(v_callback_271,false,Some(this),&[])])?),
(S("activeDpiStage"),v_active_267.get()),
(S("dpi"),c.get(c.get(v_stages_266.get(),v_active_267.get())?,S("x"))?),
(S("dpiY"),c.get(c.get(v_stages_266.get(),v_active_267.get())?,S("y"))?)])])?;
let _=c.method(this,S("patchLunaFury"),&[c.obj(&[(S("dpiStorage"),c.call(c.load("m_lamzu_lunafury_onboard",super::m_lamzu_lunafury_onboard::init,"lunafuryDecodeDpiStorage")?,U,&[v_raw_268.get(),c.method(this,S("maxDpiStages"),&[])?])?)])])?;
}
Ok(U)
}
// LamzuHidClient_writeLunaFuryDpiTable @ 473
fn v_LamzuHidClient_writeLunaFuryDpiTable_273(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_profile_274=Cell::new(U);
let v_raw_275=Cell::new(U);
let v_stages_276=Cell::new(U);
let v_active_277=Cell::new(U);
store(&v_profile_274,arg(args,0));
store(&v_raw_275,arg(args,1));
store(&v_stages_276,arg(args,2));
store(&v_active_277,arg(args,3));
{
let v_confirmedRaw_278=Cell::new(U);
let v_confirmed_279=Cell::new(U);
let _=c.wait(c.method(this,S("request"),&[c.call(c.load("m_lamzu_lunafury_onboard",super::m_lamzu_lunafury_onboard::init,"lunafuryWriteDpiStages")?,U,&[v_profile_274.get(),v_stages_276.get(),v_raw_275.get(),c.method(this,S("maxDpiStages"),&[])?])?])?)?;
let v_v_280=c.wait(c.method(this,S("readDpiTable"),&[v_profile_274.get()])?)?;store(&v_confirmedRaw_278,c.get(v_v_280,S("raw"))?);store(&v_confirmed_279,c.get(v_v_280,S("stages"))?);
if c.truth(B(!c.eq(c.method(c.global("JSON"),S("stringify"),&[v_confirmed_279.get()])?,c.method(c.global("JSON"),S("stringify"),&[v_stages_276.get()])?))){return Err(c.new_(c.global("Error"),&[S("The mouse did not confirm the complete DPI table.")])?);}
if c.truth(B(!c.eq(c.wait(c.method(this,S("readLunaFuryStage"),&[v_profile_274.get(),c.get(v_confirmed_279.get(),S("length"))?])?)?,v_active_277.get()))){return Err(c.new_(c.global("Error"),&[S("The mouse did not keep the active DPI stage.")])?);}
let _=c.method(this,S("patchDpiTable"),&[v_confirmed_279.get(),v_active_277.get(),v_confirmedRaw_278.get()])?;
}
Ok(U)
}
// callback @ 502
fn v_callback_295(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_saved_283=caps[0];
let v_stage_296=Cell::new(U);
let v_index_297=Cell::new(U);
store(&v_stage_296,arg(args,0));
store(&v_index_297,arg(args,1));
Ok({let left=B(!c.eq(c.get(v_stage_296.get(),S("x"))?,c.get(c.get(c.get(c.val(v_saved_283),S("stages"))?,v_index_297.get())?,S("x"))?));if !c.truth(left){B(!c.eq(c.get(v_stage_296.get(),S("y"))?,c.get(c.get(c.get(c.val(v_saved_283),S("stages"))?,v_index_297.get())?,S("y"))?))}else{left}})
}
// callback @ 503
fn v_callback_298(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_confirmedRaw_290=caps[0];
let v_byte_299=Cell::new(U);
let v_index_300=Cell::new(U);
store(&v_byte_299,arg(args,0));
store(&v_index_300,arg(args,1));
Ok(B(!c.eq(v_byte_299.get(),c.get(c.val(v_confirmedRaw_290),c.add(c.add(D(2.0),D(c.num(c.method(this,S("maxDpiStages"),&[])?)*c.num(D(4.0)))),v_index_300.get()))?)))
}
// callback @ 486
fn v_callback_284(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_saved_283=caps[0];


{
let v_profile_285=Cell::new(U);
let v_raw_286=Cell::new(U);
let v_stages_287=Cell::new(U);
let v_write_288=Cell::new(U);
let v_active_289=Cell::new(U);
let v_confirmedRaw_290=c.slot(U);
let v_confirmed_291=Cell::new(U);
let v_stored_292=Cell::new(U);
store(&v_profile_285,c.wait(c.method(this,S("currentProfile"),&[])?)?);
if c.truth(B(!c.eq(c.get(c.val(v_saved_283),S("profile"))?,v_profile_285.get()))){return Err(c.new_(c.global("Error"),&[S("DPI backup belongs to another onboard profile.")])?);}
let v_v_293=c.wait(c.method(this,S("readDpiTable"),&[v_profile_285.get()])?)?;store(&v_raw_286,c.get(v_v_293,S("raw"))?);store(&v_stages_287,c.get(v_v_293,S("stages"))?);
store(&v_write_288,c.call(c.load("m_lamzu_lunafury_onboard",super::m_lamzu_lunafury_onboard::init,"lunafuryWriteDpiStorage")?,U,&[c.val(v_saved_283),v_raw_286.get(),c.method(this,S("maxDpiStages"),&[])?])?);
store(&v_active_289,c.wait(c.method(this,S("readLunaFuryStage"),&[v_profile_285.get(),c.get(v_stages_287.get(),S("length"))?])?)?);
if c.truth(B(c.cmp(v_active_289.get(),c.get(c.val(v_saved_283),S("count"))?)>=0.0)){{

let _={store(&v_active_289,D(c.num(c.get(c.val(v_saved_283),S("count"))?)-c.num(D(1.0))))};
let _=c.wait(c.method(this,S("request"),&[c.method(c.load("m_lamzu_lunafury_onboard",super::m_lamzu_lunafury_onboard::init,"LUNAFURY_ONBOARD_WRITE")?,S("activeStage"),&[v_profile_285.get(),v_active_289.get(),c.get(v_stages_287.get(),S("length"))?])?])?)?;
if c.truth(B(!c.eq(c.wait(c.method(this,S("readLunaFuryStage"),&[v_profile_285.get(),c.get(v_stages_287.get(),S("length"))?])?)?,v_active_289.get()))){return Err(c.new_(c.global("Error"),&[S("The mouse did not confirm the active DPI stage.")])?);}
}}
let _=c.wait(c.method(this,S("request"),&[v_write_288.get()])?)?;
let v_v_294=c.wait(c.method(this,S("readDpiTable"),&[v_profile_285.get()])?)?;c.assign(v_confirmedRaw_290,c.get(v_v_294,S("raw"))?);store(&v_confirmed_291,c.get(v_v_294,S("stages"))?);
store(&v_stored_292,c.call(c.load("m_lamzu_lunafury_onboard",super::m_lamzu_lunafury_onboard::init,"lunafuryDecodeDpiStorage")?,U,&[c.val(v_confirmedRaw_290),c.method(this,S("maxDpiStages"),&[])?])?);
if c.truth({let left={let left={let left=B(!c.truth(v_stored_292.get()));if !c.truth(left){B(!c.eq(c.get(v_stored_292.get(),S("count"))?,c.get(c.val(v_saved_283),S("count"))?))}else{left}};if !c.truth(left){c.method(c.get(v_stored_292.get(),S("stages"))?,S("some"),&[c.func(v_callback_295,false,Some(this),&[v_saved_283])])?}else{left}};if !c.truth(left){c.method(c.method(v_raw_286.get(),S("slice"),&[c.add(D(2.0),D(c.num(c.method(this,S("maxDpiStages"),&[])?)*c.num(D(4.0)))),D(26.0)])?,S("some"),&[c.func(v_callback_298,false,Some(this),&[v_confirmedRaw_290])])?}else{left}}){{

return Err(c.new_(c.global("Error"),&[S("The mouse did not confirm the complete stored DPI table.")])?);
}}
if c.truth(B(!c.eq(c.wait(c.method(this,S("readLunaFuryStage"),&[v_profile_285.get(),c.get(v_confirmed_291.get(),S("length"))?])?)?,v_active_289.get()))){return Err(c.new_(c.global("Error"),&[S("The mouse did not keep the active DPI stage.")])?);}
let _=c.method(this,S("patchDpiTable"),&[v_confirmed_291.get(),v_active_289.get(),c.val(v_confirmedRaw_290)])?;
return Ok(c.get(c.val(v_saved_283),S("count"))?);
}
Ok(U)
}
// LamzuHidClient_setLunaFuryDpiStorage @ 483
fn v_LamzuHidClient_setLunaFuryDpiStorage_281(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_storage_282=Cell::new(U);
store(&v_storage_282,arg(args,0));
{
let v_saved_283=c.slot(U);
let _=c.method(this,S("requireLunaFury"),&[])?;
c.assign(v_saved_283,c.call(c.global("structuredClone"),U,&[v_storage_282.get()])?);
return Ok(c.method(this,S("onboardOperation"),&[c.func(v_callback_284,true,Some(this),&[v_saved_283])])?);
}
Ok(U)
}
// callback @ 515
fn v_callback_304(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_write_303=caps[0];
let v_profile_302=caps[1];


{
let v_confirmed_305=Cell::new(U);
let _=c.wait(c.method(this,S("request"),&[c.val(v_write_303)])?)?;
store(&v_confirmed_305,c.get(c.wait(c.method(this,S("request"),&[c.method(c.load("m_lamzu_lunafury_onboard",super::m_lamzu_lunafury_onboard::init,"LUNAFURY_ONBOARD_READ")?,S("profile"),&[])?])?)?,D(0.0))?);
if c.truth(B(!c.eq(v_confirmed_305.get(),c.val(v_profile_302)))){return Err(c.new_(c.global("Error"),&[S("The mouse did not confirm the onboard profile.")])?);}
let _={let obj=this;let key=S("activeProfile");c.set(obj,key,c.val(v_profile_302))?};
let _={let obj=this;let key=S("lastStatus");c.set(obj,key,Null)?};
return Ok(v_confirmed_305.get());
}
Ok(U)
}
// LamzuHidClient_setProfile @ 512
fn v_LamzuHidClient_setProfile_301(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_profile_302=c.slot(U);
c.assign(v_profile_302,arg(args,0));
{
let v_write_303=c.slot(U);
let _=c.method(this,S("requireLunaFury"),&[])?;
c.assign(v_write_303,c.method(c.load("m_lamzu_lunafury_onboard",super::m_lamzu_lunafury_onboard::init,"LUNAFURY_ONBOARD_WRITE")?,S("profile"),&[c.val(v_profile_302)])?);
return Ok(c.method(this,S("onboardOperation"),&[c.func(v_callback_304,true,Some(this),&[v_write_303,v_profile_302])])?);
}
Ok(U)
}
// callback @ 529
fn v_callback_308(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_stage_307=caps[0];


{
let v_profile_309=Cell::new(U);
let v_raw_310=Cell::new(U);
let v_stages_311=Cell::new(U);
store(&v_profile_309,c.wait(c.method(this,S("currentProfile"),&[])?)?);
let v_v_312=c.wait(c.method(this,S("readDpiTable"),&[v_profile_309.get()])?)?;store(&v_raw_310,c.get(v_v_312,S("raw"))?);store(&v_stages_311,c.get(v_v_312,S("stages"))?);
let _=c.wait(c.method(this,S("request"),&[c.method(c.load("m_lamzu_lunafury_onboard",super::m_lamzu_lunafury_onboard::init,"LUNAFURY_ONBOARD_WRITE")?,S("activeStage"),&[v_profile_309.get(),c.val(v_stage_307),c.get(v_stages_311.get(),S("length"))?])?])?)?;
if c.truth(B(!c.eq(c.wait(c.method(this,S("readLunaFuryStage"),&[v_profile_309.get(),c.get(v_stages_311.get(),S("length"))?])?)?,c.val(v_stage_307)))){return Err(c.new_(c.global("Error"),&[S("The mouse did not confirm the active DPI stage.")])?);}
let _=c.method(this,S("patchDpiTable"),&[v_stages_311.get(),c.val(v_stage_307),v_raw_310.get()])?;
return Ok(c.val(v_stage_307));
}
Ok(U)
}
// LamzuHidClient_setActiveDpiStage @ 525
fn v_LamzuHidClient_setActiveDpiStage_306(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_stage_307=c.slot(U);
c.assign(v_stage_307,arg(args,0));
{

let _=c.method(this,S("requireLunaFury"),&[])?;
if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[c.val(v_stage_307)])?));if !c.truth(left){B(c.cmp(c.val(v_stage_307),D(0.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(c.val(v_stage_307),c.method(this,S("maxDpiStages"),&[])?)>=0.0)}else{left}}){return Err(c.new_(c.global("Error"),&[S("Invalid DPI stage index.")])?);}
return Ok(c.method(this,S("onboardOperation"),&[c.func(v_callback_308,true,Some(this),&[v_stage_307])])?);
}
Ok(U)
}
// callback @ 560
fn v_callback_328(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_value_329=Cell::new(U);
store(&v_value_329,arg(args,0));
Ok({let left={let left=B(c.cmp(v_value_329.get(),D(50.0))>=0.0);if c.truth(left){B(c.cmp(v_value_329.get(),c.method(this,S("maxDpi"),&[])?)<=0.0)}else{left}};if c.truth(left){B(c.eq(D(c.num(v_value_329.get())%c.num(c.load("m_drivers_lamzu_hid",super::m_drivers_lamzu_hid::init,"DPI_STEP")?)),D(0.0)))}else{left}})
}
// callback @ 543
fn v_callback_315(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_count_314=caps[0];


{
let v_profile_316=Cell::new(U);
let v_raw_317=Cell::new(U);
let v_stages_318=Cell::new(U);
let v_active_319=Cell::new(U);
let v_next_320=Cell::new(U);
store(&v_profile_316,c.wait(c.method(this,S("currentProfile"),&[])?)?);
let v_v_321=c.wait(c.method(this,S("readDpiTable"),&[v_profile_316.get()])?)?;store(&v_raw_317,c.get(v_v_321,S("raw"))?);store(&v_stages_318,c.get(v_v_321,S("stages"))?);
if c.truth(B(!c.truth(c.call(c.load("m_lamzu_lunafury_onboard",super::m_lamzu_lunafury_onboard::init,"lunafuryDecodeDpiStorage")?,U,&[v_raw_317.get(),c.method(this,S("maxDpiStages"),&[])?])?))){return Err(c.new_(c.global("Error"),&[S("Cannot change stage count without complete stored DPI data.")])?);}
store(&v_active_319,c.wait(c.method(this,S("readLunaFuryStage"),&[v_profile_316.get(),c.get(v_stages_318.get(),S("length"))?])?)?);
if c.truth(B(c.cmp(v_active_319.get(),c.val(v_count_314))>=0.0)){{

let _={store(&v_active_319,D(c.num(c.val(v_count_314))-c.num(D(1.0))))};
let _=c.wait(c.method(this,S("request"),&[c.method(c.load("m_lamzu_lunafury_onboard",super::m_lamzu_lunafury_onboard::init,"LUNAFURY_ONBOARD_WRITE")?,S("activeStage"),&[v_profile_316.get(),v_active_319.get(),c.get(v_stages_318.get(),S("length"))?])?])?)?;
if c.truth(B(!c.eq(c.wait(c.method(this,S("readLunaFuryStage"),&[v_profile_316.get(),c.get(v_stages_318.get(),S("length"))?])?)?,v_active_319.get()))){return Err(c.new_(c.global("Error"),&[S("The mouse did not confirm the active DPI stage.")])?);}
}}
store(&v_next_320,c.method(v_stages_318.get(),S("slice"),&[D(0.0),c.val(v_count_314)])?);
{'v_loop_322: while c.truth(B(c.cmp(c.get(v_next_320.get(),S("length"))?,c.val(v_count_314))<0.0)){c.step()?;'v_loop_322_next: {{
let v_offset_323=Cell::new(U);
let v_x_324=Cell::new(U);
let v_y_325=Cell::new(U);
let v_valid_326=Cell::new(U);
let v_fallback_327=Cell::new(U);
store(&v_offset_323,c.add(D(2.0),D(c.num(c.get(v_next_320.get(),S("length"))?)*c.num(D(4.0)))));
store(&v_x_324,D((c.int(D((c.int(c.get(v_raw_317.get(),v_offset_323.get())?)<<(c.int(D(8.0))&31))as f64))|c.int(c.get(v_raw_317.get(),c.add(v_offset_323.get(),D(1.0)))?))as f64));
store(&v_y_325,D((c.int(D((c.int(c.get(v_raw_317.get(),c.add(v_offset_323.get(),D(2.0)))?)<<(c.int(D(8.0))&31))as f64))|c.int(c.get(v_raw_317.get(),c.add(v_offset_323.get(),D(3.0)))?))as f64));
store(&v_valid_326,c.func(v_callback_328,false,Some(this),&[]));
store(&v_fallback_327,c.get(c.load("m_lamzu_lunafury_onboard",super::m_lamzu_lunafury_onboard::init,"LUNAFURY_DPI_DEFAULTS")?,c.get(v_next_320.get(),S("length"))?)?);
let _=c.method(v_next_320.get(),S("push"),&[{if c.truth({let left=c.call(v_valid_326.get(),U,&[v_x_324.get()])?;if c.truth(left){c.call(v_valid_326.get(),U,&[v_y_325.get()])?}else{left}}){c.obj(&[(S("x"),v_x_324.get()),
(S("y"),v_y_325.get())])}else{c.obj(&[(S("x"),v_fallback_327.get()),
(S("y"),v_fallback_327.get())])}}])?;
}}}}
let _=c.wait(c.method(this,S("writeLunaFuryDpiTable"),&[v_profile_316.get(),v_raw_317.get(),v_next_320.get(),v_active_319.get()])?)?;
return Ok(c.val(v_count_314));
}
Ok(U)
}
// LamzuHidClient_setDpiStageCount @ 539
fn v_LamzuHidClient_setDpiStageCount_313(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_count_314=c.slot(U);
c.assign(v_count_314,arg(args,0));
{

let _=c.method(this,S("requireLunaFury"),&[])?;
if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[c.val(v_count_314)])?));if !c.truth(left){B(c.cmp(c.val(v_count_314),D(1.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(c.val(v_count_314),c.method(this,S("maxDpiStages"),&[])?)>0.0)}else{left}}){return Err(c.new_(c.global("Error"),&[S("Invalid DPI stage count.")])?);}
return Ok(c.method(this,S("onboardOperation"),&[c.func(v_callback_315,true,Some(this),&[v_count_314])])?);
}
Ok(U)
}
// LamzuHidClient_setDpiStageValue @ 568
fn v_LamzuHidClient_setDpiStageValue_330(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_stage_331=Cell::new(U);
let v_dpi_332=Cell::new(U);
store(&v_stage_331,arg(args,0));
store(&v_dpi_332,arg(args,1));
{

return Ok(c.method(this,S("setLunaFuryStageAxes"),&[v_stage_331.get(),v_dpi_332.get()])?);
}
Ok(U)
}
// LamzuHidClient_setLunaFuryDpiStageAxes @ 571
fn v_LamzuHidClient_setLunaFuryDpiStageAxes_333(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_stage_334=Cell::new(U);
let v_dpi_335=Cell::new(U);
let v_dpiY_336=Cell::new(U);
store(&v_stage_334,arg(args,0));
store(&v_dpi_335,arg(args,1));
store(&v_dpiY_336,arg(args,2));
{

return Ok(c.method(this,S("setLunaFuryStageAxes"),&[v_stage_334.get(),v_dpi_335.get(),v_dpiY_336.get()])?);
}
Ok(U)
}
// callback @ 588
fn v_callback_349(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(Null)
}
// callback @ 581
fn v_callback_341(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_stage_338=caps[0];
let v_dpiY_340=caps[1];
let v_dpi_339=caps[2];


{
let v_profile_342=Cell::new(U);
let v_raw_343=Cell::new(U);
let v_stages_344=Cell::new(U);
let v_active_345=Cell::new(U);
let v_index_346=Cell::new(U);
let v_separate_347=Cell::new(U);
store(&v_profile_342,c.wait(c.method(this,S("currentProfile"),&[])?)?);
let v_v_348=c.wait(c.method(this,S("readDpiTable"),&[v_profile_342.get()])?)?;store(&v_raw_343,c.get(v_v_348,S("raw"))?);store(&v_stages_344,c.get(v_v_348,S("stages"))?);
store(&v_active_345,c.wait(c.method(this,S("readLunaFuryStage"),&[v_profile_342.get(),c.get(v_stages_344.get(),S("length"))?])?)?);
store(&v_index_346,{let left=c.val(v_stage_338);if left.nil(){v_active_345.get()}else{left}});
if c.truth(B(!c.truth(c.get(v_stages_344.get(),v_index_346.get())?))){return Err(c.new_(c.global("Error"),&[S("This DPI stage is not enabled.")])?);}
store(&v_separate_347,{if c.truth(B(c.eq(c.val(v_dpiY_340),U))){c.call(c.load("m_lamzu_lunafury_onboard",super::m_lamzu_lunafury_onboard::init,"lunafuryDecodeSeparateAxes")?,U,&[c.wait(c.method(c.method(this,S("readLunaFury"),&[c.method(c.load("m_lamzu_lunafury_onboard",super::m_lamzu_lunafury_onboard::init,"LUNAFURY_ONBOARD_READ")?,S("separateAxes"),&[v_profile_342.get()])?])?,S("catch"),&[c.func(v_callback_349,false,Some(this),&[])])?)?])?}else{U}});
let _={let obj=v_stages_344.get();let key=v_index_346.get();c.set(obj,key,c.obj(&[(S("x"),c.val(v_dpi_339)),
(S("y"),{let left=c.val(v_dpiY_340);if left.nil(){{if c.truth(B(c.eq(v_separate_347.get(),B(false)))){c.val(v_dpi_339)}else{c.get(c.get(v_stages_344.get(),v_index_346.get())?,S("y"))?}}}else{left}})]))?};
let _=c.wait(c.method(this,S("writeLunaFuryDpiTable"),&[v_profile_342.get(),v_raw_343.get(),v_stages_344.get(),v_active_345.get()])?)?;
return Ok(c.val(v_dpi_339));
}
Ok(U)
}
// LamzuHidClient_setLunaFuryStageAxes @ 574
fn v_LamzuHidClient_setLunaFuryStageAxes_337(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_stage_338=c.slot(U);
let v_dpi_339=c.slot(U);
let v_dpiY_340=c.slot(U);
c.assign(v_stage_338,arg(args,0));
c.assign(v_dpi_339,arg(args,1));
c.assign(v_dpiY_340,arg(args,2));
{

let _=c.method(this,S("requireLunaFury"),&[])?;
let _=c.call(c.load("m_lamzu_lunafury_onboard",super::m_lamzu_lunafury_onboard::init,"lunafuryValidateDpi")?,U,&[c.val(v_dpi_339)])?;
if c.truth(B(!c.eq(c.val(v_dpiY_340),U))){let _=c.call(c.load("m_lamzu_lunafury_onboard",super::m_lamzu_lunafury_onboard::init,"lunafuryValidateDpi")?,U,&[c.val(v_dpiY_340)])?;}
if c.truth({let left=B(!c.eq(c.val(v_stage_338),U));if c.truth(left){{let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[c.val(v_stage_338)])?));if !c.truth(left){B(c.cmp(c.val(v_stage_338),D(0.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(c.val(v_stage_338),c.method(this,S("maxDpiStages"),&[])?)>=0.0)}else{left}}}else{left}}){return Err(c.new_(c.global("Error"),&[S("Invalid DPI stage index.")])?);}
return Ok(c.method(this,S("onboardOperation"),&[c.func(v_callback_341,true,Some(this),&[v_stage_338,v_dpiY_340,v_dpi_339])])?);
}
Ok(U)
}
// callback @ 599
fn v_callback_352(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_enabled_351=caps[0];


{
let v_profile_353=Cell::new(U);
let v_confirmed_354=Cell::new(U);
store(&v_profile_353,c.wait(c.method(this,S("currentProfile"),&[])?)?);
let _=c.wait(c.method(this,S("request"),&[c.method(c.load("m_lamzu_lunafury_onboard",super::m_lamzu_lunafury_onboard::init,"LUNAFURY_ONBOARD_WRITE")?,S("separateAxes"),&[v_profile_353.get(),c.val(v_enabled_351)])?])?)?;
store(&v_confirmed_354,c.call(c.load("m_lamzu_lunafury_onboard",super::m_lamzu_lunafury_onboard::init,"lunafuryDecodeSeparateAxes")?,U,&[c.wait(c.method(this,S("readLunaFury"),&[c.method(c.load("m_lamzu_lunafury_onboard",super::m_lamzu_lunafury_onboard::init,"LUNAFURY_ONBOARD_READ")?,S("separateAxes"),&[v_profile_353.get()])?])?)?])?);
if c.truth(B(!c.eq(v_confirmed_354.get(),c.val(v_enabled_351)))){return Err(c.new_(c.global("Error"),&[S("The mouse did not confirm the DPI axis mode.")])?);}
let _=c.method(this,S("patchLunaFury"),&[c.obj(&[(S("separateDpiAxes"),c.val(v_enabled_351))])])?;
return Ok(c.val(v_enabled_351));
}
Ok(U)
}
// LamzuHidClient_setLunaFurySeparateDpiAxes @ 596
fn v_LamzuHidClient_setLunaFurySeparateDpiAxes_350(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_enabled_351=c.slot(U);
c.assign(v_enabled_351,arg(args,0));
{

let _=c.method(this,S("requireLunaFury"),&[])?;
let _=c.method(c.load("m_lamzu_lunafury_onboard",super::m_lamzu_lunafury_onboard::init,"LUNAFURY_ONBOARD_WRITE")?,S("separateAxes"),&[D(1.0),c.val(v_enabled_351)])?;
return Ok(c.method(this,S("onboardOperation"),&[c.func(v_callback_352,true,Some(this),&[v_enabled_351])])?);
}
Ok(U)
}
// LamzuHidClient_patchLunaFury @ 609
fn v_LamzuHidClient_patchLunaFury_355(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_changes_356=Cell::new(U);
store(&v_changes_356,arg(args,0));
{

let _=c.method(this,S("patch"),&[c.obj(&[(S("lunafury"),{let v_obj_357=c.obj(&[]);c.copy(v_obj_357,'v_opt_358: {c.get({let optional=c.get(this,S("lastStatus"))?;if optional.nil(){break 'v_opt_358 U;}optional},S("lunafury"))?})?;
c.copy(v_obj_357,v_changes_356.get())?;v_obj_357})])])?;
}
Ok(U)
}
// callback @ 615
fn v_callback_361(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_degrees_360=caps[0];
let v_profile_362=Cell::new(U);
store(&v_profile_362,arg(args,0));
{
let v_confirmed_363=Cell::new(U);
let _=c.wait(c.method(this,S("request"),&[c.method(c.load("m_lamzu_lunafury",super::m_lamzu_lunafury::init,"LUNAFURY_WRITE")?,S("angle"),&[v_profile_362.get(),c.val(v_degrees_360)])?])?)?;
store(&v_confirmed_363,c.call(c.load("m_lamzu_lunafury",super::m_lamzu_lunafury::init,"lunafuryDecodeAngle")?,U,&[c.wait(c.method(this,S("readLunaFury"),&[c.method(c.load("m_lamzu_lunafury",super::m_lamzu_lunafury::init,"LUNAFURY_READ")?,S("angle"),&[v_profile_362.get()])?])?)?])?);
if c.truth(B(!c.eq(v_confirmed_363.get(),c.val(v_degrees_360)))){return Err(c.new_(c.global("Error"),&[c.concat(&[S("The mouse did not confirm the "),c.val(v_degrees_360),S("° sensor angle.")])])?);}
let _=c.method(this,S("patch"),&[c.obj(&[(S("angleTuning"),v_confirmed_363.get())])])?;
return Ok(v_confirmed_363.get());
}
Ok(U)
}
// LamzuHidClient_setAngleTuning @ 612
fn v_LamzuHidClient_setAngleTuning_359(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_degrees_360=c.slot(U);
c.assign(v_degrees_360,arg(args,0));
{

let _=c.method(this,S("requireLunaFury"),&[])?;
let _=c.method(c.load("m_lamzu_lunafury",super::m_lamzu_lunafury::init,"LUNAFURY_WRITE")?,S("angle"),&[D(1.0),c.val(v_degrees_360)])?;
return Ok(c.method(this,S("profileOperation"),&[c.func(v_callback_361,true,Some(this),&[v_degrees_360])])?);
}
Ok(U)
}
// callback @ 627
fn v_callback_366(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_mode_365=caps[0];
let v_profile_367=Cell::new(U);
store(&v_profile_367,arg(args,0));
{
let v_confirmed_368=Cell::new(U);
let _=c.wait(c.method(this,S("request"),&[c.method(c.load("m_lamzu_lunafury",super::m_lamzu_lunafury::init,"LUNAFURY_WRITE")?,S("lightning"),&[v_profile_367.get(),c.val(v_mode_365)])?])?)?;
store(&v_confirmed_368,c.call(c.load("m_lamzu_lunafury",super::m_lamzu_lunafury::init,"lunafuryDecodeLightning")?,U,&[c.wait(c.method(this,S("readLunaFury"),&[c.method(c.load("m_lamzu_lunafury",super::m_lamzu_lunafury::init,"LUNAFURY_READ")?,S("lightning"),&[v_profile_367.get()])?])?)?])?);
if c.truth(B(!c.eq(v_confirmed_368.get(),c.val(v_mode_365)))){return Err(c.new_(c.global("Error"),&[S("The mouse did not confirm the Lightning Trigger mode.")])?);}
let _=c.method(this,S("patchLunaFury"),&[c.obj(&[(S("lightningMode"),v_confirmed_368.get())])])?;
return Ok(v_confirmed_368.get());
}
Ok(U)
}
// LamzuHidClient_setLunaFuryLightningMode @ 624
fn v_LamzuHidClient_setLunaFuryLightningMode_364(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_mode_365=c.slot(U);
c.assign(v_mode_365,arg(args,0));
{

let _=c.method(this,S("requireLunaFury"),&[])?;
let _=c.method(c.load("m_lamzu_lunafury",super::m_lamzu_lunafury::init,"LUNAFURY_WRITE")?,S("lightning"),&[D(1.0),c.val(v_mode_365)])?;
return Ok(c.method(this,S("profileOperation"),&[c.func(v_callback_366,true,Some(this),&[v_mode_365])])?);
}
Ok(U)
}
// callback @ 639
fn v_callback_372(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_button_370=caps[0];
let v_milliseconds_371=caps[1];
let v_profile_373=Cell::new(U);
store(&v_profile_373,arg(args,0));
{
let v_confirmed_374=Cell::new(U);
let _=c.wait(c.method(this,S("request"),&[c.method(c.load("m_lamzu_lunafury",super::m_lamzu_lunafury::init,"LUNAFURY_WRITE")?,S("buttonDebounce"),&[v_profile_373.get(),c.val(v_button_370),c.val(v_milliseconds_371)])?])?)?;
store(&v_confirmed_374,c.call(c.load("m_lamzu_lunafury",super::m_lamzu_lunafury::init,"lunafuryDecodeButtonDebounce")?,U,&[c.wait(c.method(this,S("readLunaFury"),&[c.method(c.load("m_lamzu_lunafury",super::m_lamzu_lunafury::init,"LUNAFURY_READ")?,S("buttonDebounce"),&[v_profile_373.get(),c.val(v_button_370)])?])?)?,c.val(v_button_370)])?);
if c.truth(B(!c.eq(v_confirmed_374.get(),c.val(v_milliseconds_371)))){return Err(c.new_(c.global("Error"),&[c.concat(&[S("The mouse did not confirm "),c.val(v_milliseconds_371),S(" ms latency for the "),c.val(v_button_370),S(" button.")])])?);}
let _=c.method(this,S("patchLunaFury"),&[c.obj(&[(c.concat(&[S(""),c.val(v_button_370),S("DebounceMs")]),v_confirmed_374.get())])])?;
return Ok(v_confirmed_374.get());
}
Ok(U)
}
// LamzuHidClient_setLunaFuryButtonDebounce @ 636
fn v_LamzuHidClient_setLunaFuryButtonDebounce_369(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_button_370=c.slot(U);
let v_milliseconds_371=c.slot(U);
c.assign(v_button_370,arg(args,0));
c.assign(v_milliseconds_371,arg(args,1));
{

let _=c.method(this,S("requireLunaFury"),&[])?;
let _=c.method(c.load("m_lamzu_lunafury",super::m_lamzu_lunafury::init,"LUNAFURY_WRITE")?,S("buttonDebounce"),&[D(1.0),c.val(v_button_370),c.val(v_milliseconds_371)])?;
return Ok(c.method(this,S("profileOperation"),&[c.func(v_callback_372,true,Some(this),&[v_button_370,v_milliseconds_371])])?);
}
Ok(U)
}
// callback @ 652
fn v_callback_379(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_wanted_377=caps[0];
let v_profile_380=Cell::new(U);
store(&v_profile_380,arg(args,0));
{
let v_confirmed_381=Cell::new(U);
let _=c.wait(c.method(this,S("request"),&[c.method(c.load("m_lamzu_lunafury",super::m_lamzu_lunafury::init,"LUNAFURY_WRITE")?,S("wheelGuard"),&[v_profile_380.get(),c.val(v_wanted_377)])?])?)?;
store(&v_confirmed_381,c.call(c.load("m_lamzu_lunafury",super::m_lamzu_lunafury::init,"lunafuryDecodeWheelGuard")?,U,&[c.wait(c.method(this,S("readLunaFury"),&[c.method(c.load("m_lamzu_lunafury",super::m_lamzu_lunafury::init,"LUNAFURY_READ")?,S("wheelGuard"),&[v_profile_380.get()])?])?)?])?);
if c.truth({let left={let left=B(!c.truth(v_confirmed_381.get()));if !c.truth(left){B(!c.eq(c.get(v_confirmed_381.get(),S("enabled"))?,c.get(c.val(v_wanted_377),S("enabled"))?))}else{left}};if !c.truth(left){B(!c.eq(c.get(v_confirmed_381.get(),S("windowMs"))?,c.get(c.val(v_wanted_377),S("windowMs"))?))}else{left}}){{

return Err(c.new_(c.global("Error"),&[S("The mouse did not confirm the wheel guard settings.")])?);
}}
let _=c.method(this,S("patchLunaFury"),&[c.obj(&[(S("wheelGuard"),v_confirmed_381.get())])])?;
return Ok(v_confirmed_381.get());
}
Ok(U)
}
// LamzuHidClient_setLunaFuryWheelGuard @ 648
fn v_LamzuHidClient_setLunaFuryWheelGuard_375(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_guard_376=Cell::new(U);
store(&v_guard_376,arg(args,0));
{
let v_wanted_377=c.slot(U);
let _=c.method(this,S("requireLunaFury"),&[])?;
let _=c.method(c.load("m_lamzu_lunafury",super::m_lamzu_lunafury::init,"LUNAFURY_WRITE")?,S("wheelGuard"),&[D(1.0),v_guard_376.get()])?;
c.assign(v_wanted_377,{let v_obj_378=c.obj(&[]);c.copy(v_obj_378,v_guard_376.get())?;v_obj_378});
return Ok(c.method(this,S("profileOperation"),&[c.func(v_callback_379,true,Some(this),&[v_wanted_377])])?);
}
Ok(U)
}
// callback @ 663
fn v_callback_385(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_pollingRateHz_383=caps[0];
let v_hertz_386=Cell::new(U);
let v_v_387=arg(args,0);store(&v_hertz_386,c.get(v_v_387,D(1.0))?);
Ok(B(c.eq(v_hertz_386.get(),c.val(v_pollingRateHz_383))))
}
// callback @ 667
fn v_callback_388(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_encoded_384=caps[0];
let v_pollingRateHz_383=caps[1];
let v_profile_389=Cell::new(U);
store(&v_profile_389,arg(args,0));
{
let v_reply_390=Cell::new(U);
let v_confirmed_391=Cell::new(U);
let _=c.wait(c.method(this,S("write"),&[c.get(c.load("m_drivers_lamzu_hid",super::m_drivers_lamzu_hid::init,"PAGE")?,S("profile"))?,c.get(c.load("m_drivers_lamzu_hid",super::m_drivers_lamzu_hid::init,"WRITE")?,S("pollingRate"))?,v_profile_389.get(),c.list(&[c.get(c.val(v_encoded_384),D(0.0))?])])?)?;
store(&v_reply_390,c.wait({if c.truth(B(c.eq(c.method(this,S("deviceBrand"),&[])?,S("LunaFury")))){c.method(this,S("readLunaFury"),&[c.method(c.load("m_drivers_lamzu_hid",super::m_drivers_lamzu_hid::init,"PROFILE_READ")?,S("pollingRate"),&[v_profile_389.get()])?])?}else{c.method(this,S("request"),&[c.method(c.load("m_drivers_lamzu_hid",super::m_drivers_lamzu_hid::init,"PROFILE_READ")?,S("pollingRate"),&[v_profile_389.get()])?])?}})?);
store(&v_confirmed_391,c.method(this,S("decodePollingRate"),&[c.get(v_reply_390.get(),D(1.0))?])?);
if c.truth(B(!c.eq(v_confirmed_391.get(),c.val(v_pollingRateHz_383)))){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("The mouse kept "),v_confirmed_391.get(),S(" Hz instead of "),c.val(v_pollingRateHz_383),S(" Hz.")])])?);
}}
let _=c.method(this,S("patch"),&[c.obj(&[(S("pollingRateHz"),v_confirmed_391.get())])])?;
return Ok(v_confirmed_391.get());
}
Ok(U)
}
// LamzuHidClient_setPollingRate @ 662
fn v_LamzuHidClient_setPollingRate_382(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_pollingRateHz_383=c.slot(U);
c.assign(v_pollingRateHz_383,arg(args,0));
{
let v_encoded_384=c.slot(U);
c.assign(v_encoded_384,c.method(c.load("m_lamzu_index",super::m_lamzu_index::init,"LAMZU_POLLING_RATES")?,S("find"),&[c.func(v_callback_385,false,Some(this),&[v_pollingRateHz_383])])?);
if c.truth({let left=B(!c.truth(c.val(v_encoded_384)));if !c.truth(left){B(!c.truth(c.method(c.method(this,S("getSupportedPollingRates"),&[])?,S("includes"),&[c.val(v_pollingRateHz_383)])?))}else{left}}){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("This mouse does not support "),c.val(v_pollingRateHz_383),S(" Hz.")])])?);
}}
return Ok(c.method(this,S("profileOperation"),&[c.func(v_callback_388,true,Some(this),&[v_encoded_384,v_pollingRateHz_383])])?);
}
Ok(U)
}
// callback @ 680
fn v_callback_397(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_value_393=caps[0];
let v_name_398=Cell::new(U);
let v_v_399=arg(args,0);store(&v_name_398,c.get(v_v_399,D(1.0))?);
Ok(B(c.eq(v_name_398.get(),c.val(v_value_393))))
}
// callback @ 683
fn v_callback_400(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_encoded_395=caps[0];
let v_value_393=caps[1];
let v_profile_401=Cell::new(U);
store(&v_profile_401,arg(args,0));
{
let v_reply_402=Cell::new(U);
let v_confirmed_403=Cell::new(U);
let _=c.wait(c.method(this,S("write"),&[c.get(c.load("m_drivers_lamzu_hid",super::m_drivers_lamzu_hid::init,"PAGE")?,S("profile"))?,c.get(c.load("m_drivers_lamzu_hid",super::m_drivers_lamzu_hid::init,"WRITE")?,S("liftOffDistance"))?,v_profile_401.get(),c.list(&[c.get(c.val(v_encoded_395),D(0.0))?])])?)?;
store(&v_reply_402,c.wait({if c.truth(B(c.eq(c.method(this,S("deviceBrand"),&[])?,S("LunaFury")))){c.method(this,S("readLunaFury"),&[c.method(c.load("m_drivers_lamzu_hid",super::m_drivers_lamzu_hid::init,"PROFILE_READ")?,S("liftOffDistance"),&[v_profile_401.get()])?])?}else{c.method(this,S("request"),&[c.method(c.load("m_drivers_lamzu_hid",super::m_drivers_lamzu_hid::init,"PROFILE_READ")?,S("liftOffDistance"),&[v_profile_401.get()])?])?}})?);
store(&v_confirmed_403,c.method(this,S("decodeLiftOffDistance"),&[c.get(v_reply_402.get(),D(1.0))?])?);
if c.truth(B(!c.eq(v_confirmed_403.get(),c.val(v_value_393)))){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("The mouse kept a "),c.method(c.call(c.global("String"),U,&[v_confirmed_403.get()])?,S("toLowerCase"),&[])?,S(" lift-off distance instead of "),c.method(c.val(v_value_393),S("toLowerCase"),&[])?,S(".")])])?);
}}
let _=c.method(this,S("patch"),&[c.obj(&[(S("liftOffDistance"),v_confirmed_403.get())])])?;
return Ok(v_confirmed_403.get());
}
Ok(U)
}
// LamzuHidClient_setLiftOffDistance @ 678
fn v_LamzuHidClient_setLiftOffDistance_392(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_value_393=c.slot(U);
c.assign(v_value_393,arg(args,0));
{
let v_allowed_394=Cell::new(U);
let v_encoded_395=c.slot(U);
store(&v_allowed_394,'v_opt_396: {c.get({let optional=c.method(this,S("profile"),&[])?;if optional.nil(){break 'v_opt_396 U;}optional},S("liftOffDistances"))?});
c.assign(v_encoded_395,{if c.truth({let left=v_allowed_394.get();if c.truth(left){B(!c.truth(c.method(v_allowed_394.get(),S("includes"),&[c.val(v_value_393)])?))}else{left}}){U}else{c.method(c.load("m_drivers_lamzu_hid",super::m_drivers_lamzu_hid::init,"LIFT_OFF_DISTANCES")?,S("find"),&[c.func(v_callback_397,false,Some(this),&[v_value_393])])?}});
if c.truth(B(!c.truth(c.val(v_encoded_395)))){return Err(c.new_(c.global("Error"),&[c.concat(&[S("This mouse does not support a "),c.method(c.val(v_value_393),S("toLowerCase"),&[])?,S(" lift-off distance.")])])?);}
return Ok(c.method(this,S("profileOperation"),&[c.func(v_callback_400,true,Some(this),&[v_encoded_395,v_value_393])])?);
}
Ok(U)
}
// LamzuHidClient_setAngleSnapping @ 694
fn v_LamzuHidClient_setAngleSnapping_404(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_enabled_405=Cell::new(U);
store(&v_enabled_405,arg(args,0));
{

return Ok(c.wait(c.method(this,S("setFlag"),&[c.get(c.load("m_drivers_lamzu_hid",super::m_drivers_lamzu_hid::init,"WRITE")?,S("angleSnapping"))?,c.get(c.load("m_drivers_lamzu_hid",super::m_drivers_lamzu_hid::init,"PROFILE_READ")?,S("angleSnapping"))?,v_enabled_405.get(),S("angleSnapping"),S("angle snapping")])?)?);
}
Ok(U)
}
// LamzuHidClient_setMotionSync @ 697
fn v_LamzuHidClient_setMotionSync_406(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_enabled_407=Cell::new(U);
store(&v_enabled_407,arg(args,0));
{

return Ok(c.wait(c.method(this,S("setFlag"),&[c.get(c.load("m_drivers_lamzu_hid",super::m_drivers_lamzu_hid::init,"WRITE")?,S("motionSync"))?,c.get(c.load("m_drivers_lamzu_hid",super::m_drivers_lamzu_hid::init,"PROFILE_READ")?,S("motionSync"))?,v_enabled_407.get(),S("motionSync"),S("Motion Sync")])?)?);
}
Ok(U)
}
// LamzuHidClient_setPerformanceMode @ 700
fn v_LamzuHidClient_setPerformanceMode_408(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_enabled_409=Cell::new(U);
store(&v_enabled_409,arg(args,0));
{

return Ok(c.wait(c.method(this,S("setFlag"),&[c.get(c.load("m_drivers_lamzu_hid",super::m_drivers_lamzu_hid::init,"WRITE")?,S("competitiveMode"))?,c.get(c.load("m_drivers_lamzu_hid",super::m_drivers_lamzu_hid::init,"PROFILE_READ")?,S("competitiveMode"))?,v_enabled_409.get(),S("performanceMode"),S("competitive mode")])?)?);
}
Ok(U)
}
// LamzuHidClient_setHyperMode @ 703
fn v_LamzuHidClient_setHyperMode_410(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_enabled_411=Cell::new(U);
store(&v_enabled_411,arg(args,0));
{

if c.truth(B(c.eq('v_opt_412: {c.get({let optional=c.method(this,S("profile"),&[])?;if optional.nil(){break 'v_opt_412 U;}optional},S("hyperMode"))?},B(false)))){return Err(c.new_(c.global("Error"),&[S("This mouse does not offer Hyper mode.")])?);}
return Ok(c.wait(c.method(this,S("setFlag"),&[c.get(c.load("m_drivers_lamzu_hid",super::m_drivers_lamzu_hid::init,"WRITE")?,S("hyperMode"))?,c.get(c.load("m_drivers_lamzu_hid",super::m_drivers_lamzu_hid::init,"PROFILE_READ")?,S("hyperMode"))?,v_enabled_411.get(),S("hyperMode"),S("Hyper mode")])?)?);
}
Ok(U)
}
// LamzuHidClient_setRippleControl @ 708
fn v_LamzuHidClient_setRippleControl_413(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_enabled_414=Cell::new(U);
store(&v_enabled_414,arg(args,0));
{

return Ok(c.wait(c.method(this,S("setFlag"),&[c.get(c.load("m_drivers_lamzu_hid",super::m_drivers_lamzu_hid::init,"WRITE")?,S("rippleControl"))?,c.get(c.load("m_drivers_lamzu_hid",super::m_drivers_lamzu_hid::init,"PROFILE_READ")?,S("rippleControl"))?,v_enabled_414.get(),S("rippleControl"),S("ripple control")])?)?);
}
Ok(U)
}
// callback @ 714
fn v_callback_418(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_enabled_416=caps[0];
let v_profile_419=Cell::new(U);
store(&v_profile_419,arg(args,0));
{
let v_confirmed_420=Cell::new(U);
let _=c.wait(c.method(this,S("request"),&[c.obj(&[(S("target"),c.get(c.load("m_drivers_lamzu_hid",super::m_drivers_lamzu_hid::init,"TARGET")?,S("dongle"))?),
(S("page"),c.get(c.load("m_drivers_lamzu_hid",super::m_drivers_lamzu_hid::init,"PAGE")?,S("dongle"))?),
(S("command"),c.get(c.load("m_drivers_lamzu_hid",super::m_drivers_lamzu_hid::init,"WRITE")?,S("dongleLed"))?),
(S("length"),D(2.0)),
(S("args"),c.list(&[v_profile_419.get(),{if c.truth(c.val(v_enabled_416)){D(1.0)}else{D(0.0)}}]))])])?)?;
store(&v_confirmed_420,B(c.eq(c.get(c.wait(c.method(this,S("request"),&[c.method(c.load("m_drivers_lamzu_hid",super::m_drivers_lamzu_hid::init,"PROFILE_READ")?,S("dongleLed"),&[v_profile_419.get()])?])?)?,D(1.0))?,D(1.0))));
if c.truth(B(!c.eq(v_confirmed_420.get(),c.val(v_enabled_416)))){return Err(c.new_(c.global("Error"),&[c.concat(&[S("The receiver left its LED "),{if c.truth(v_confirmed_420.get()){S("on")}else{S("off")}},S(".")])])?);}
let _=c.method(this,S("patch"),&[c.obj(&[(S("dongleLedEnabled"),v_confirmed_420.get())])])?;
return Ok(v_confirmed_420.get());
}
Ok(U)
}
// LamzuHidClient_setDongleLed @ 711
fn v_LamzuHidClient_setDongleLed_415(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_enabled_416=c.slot(U);
c.assign(v_enabled_416,arg(args,0));
{

if c.truth(B(!c.truth('v_opt_417: {c.get({let optional=c.method(this,S("profile"),&[])?;if optional.nil(){break 'v_opt_417 U;}optional},S("dongleLed"))?}))){return Err(c.new_(c.global("Error"),&[S("This receiver has no LED control.")])?);}
return Ok(c.method(this,S("profileOperation"),&[c.func(v_callback_418,true,Some(this),&[v_enabled_416])])?);
}
Ok(U)
}
// callback @ 726
fn v_callback_427(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_command_422=caps[0];
let v_enabled_424=caps[1];
let v_read_423=caps[2];
let v_label_426=caps[3];
let v_field_425=caps[4];
let v_profile_428=Cell::new(U);
store(&v_profile_428,arg(args,0));
{
let v_reply_429=Cell::new(U);
let v_confirmed_430=Cell::new(U);
let _=c.wait(c.method(this,S("write"),&[c.get(c.load("m_drivers_lamzu_hid",super::m_drivers_lamzu_hid::init,"PAGE")?,S("profile"))?,c.val(v_command_422),v_profile_428.get(),c.list(&[{if c.truth(c.val(v_enabled_424)){D(1.0)}else{D(0.0)}}])])?)?;
store(&v_reply_429,c.wait({if c.truth(B(c.eq(c.method(this,S("deviceBrand"),&[])?,S("LunaFury")))){c.method(this,S("readLunaFury"),&[c.call(c.val(v_read_423),U,&[v_profile_428.get()])?])?}else{c.method(this,S("request"),&[c.call(c.val(v_read_423),U,&[v_profile_428.get()])?])?}})?);
store(&v_confirmed_430,B(c.eq(c.get(v_reply_429.get(),D(1.0))?,D(1.0))));
if c.truth(B(!c.eq(v_confirmed_430.get(),c.val(v_enabled_424)))){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("The mouse left "),c.val(v_label_426),S(" "),{if c.truth(v_confirmed_430.get()){S("on")}else{S("off")}},S(".")])])?);
}}
let _=c.method(this,S("patch"),&[c.obj(&[(c.val(v_field_425),v_confirmed_430.get())])])?;
return Ok(v_confirmed_430.get());
}
Ok(U)
}
// LamzuHidClient_setFlag @ 725
fn v_LamzuHidClient_setFlag_421(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_command_422=c.slot(U);
let v_read_423=c.slot(U);
let v_enabled_424=c.slot(U);
let v_field_425=c.slot(U);
let v_label_426=c.slot(U);
c.assign(v_command_422,arg(args,0));
c.assign(v_read_423,arg(args,1));
c.assign(v_enabled_424,arg(args,2));
c.assign(v_field_425,arg(args,3));
c.assign(v_label_426,arg(args,4));
{

return Ok(c.method(this,S("profileOperation"),&[c.func(v_callback_427,true,Some(this),&[v_command_422,v_enabled_424,v_read_423,v_label_426,v_field_425])])?);
}
Ok(U)
}
// callback @ 741
fn v_callback_433(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_milliseconds_432=caps[0];
let v_profile_434=Cell::new(U);
store(&v_profile_434,arg(args,0));
{
let v_reply_435=Cell::new(U);
let v_confirmed_436=Cell::new(U);
let _=c.wait(c.method(this,S("write"),&[c.get(c.load("m_drivers_lamzu_hid",super::m_drivers_lamzu_hid::init,"PAGE")?,S("device"))?,c.get(c.load("m_drivers_lamzu_hid",super::m_drivers_lamzu_hid::init,"WRITE")?,S("debounce"))?,v_profile_434.get(),c.list(&[c.val(v_milliseconds_432)])])?)?;
store(&v_reply_435,c.wait({if c.truth(B(c.eq(c.method(this,S("deviceBrand"),&[])?,S("LunaFury")))){c.method(this,S("readLunaFury"),&[c.method(c.load("m_drivers_lamzu_hid",super::m_drivers_lamzu_hid::init,"PROFILE_READ")?,S("debounce"),&[v_profile_434.get()])?])?}else{c.method(this,S("request"),&[c.method(c.load("m_drivers_lamzu_hid",super::m_drivers_lamzu_hid::init,"PROFILE_READ")?,S("debounce"),&[v_profile_434.get()])?])?}})?);
store(&v_confirmed_436,c.get(v_reply_435.get(),D(1.0))?);
if c.truth(B(!c.eq(v_confirmed_436.get(),c.val(v_milliseconds_432)))){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("The mouse kept "),v_confirmed_436.get(),S(" ms of debounce instead of "),c.val(v_milliseconds_432),S(" ms.")])])?);
}}
let _=c.method(this,S("patch"),&[c.obj(&[(S("debounceMs"),v_confirmed_436.get())])])?;
return Ok(v_confirmed_436.get());
}
Ok(U)
}
// LamzuHidClient_setDebounceTime @ 737
fn v_LamzuHidClient_setDebounceTime_431(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_milliseconds_432=c.slot(U);
c.assign(v_milliseconds_432,arg(args,0));
{

if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[c.val(v_milliseconds_432)])?));if !c.truth(left){B(c.cmp(c.val(v_milliseconds_432),D(0.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(c.val(v_milliseconds_432),c.load("m_drivers_lamzu_hid",super::m_drivers_lamzu_hid::init,"DEBOUNCE_MAX_MS")?)>0.0)}else{left}}){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("Debounce must be a whole number of milliseconds between 0 and "),c.load("m_drivers_lamzu_hid",super::m_drivers_lamzu_hid::init,"DEBOUNCE_MAX_MS")?,S(".")])])?);
}}
return Ok(c.method(this,S("profileOperation"),&[c.func(v_callback_433,true,Some(this),&[v_milliseconds_432])])?);
}
Ok(U)
}
// callback @ 755
fn v_callback_443(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_encoded_442=caps[0];
let v_seconds_438=caps[1];


{
let v_profile_444=Cell::new(U);
let v_confirmed_445=Cell::new(U);
store(&v_profile_444,c.wait(c.method(this,S("currentProfile"),&[])?)?);
let _=c.wait(c.method(this,S("write"),&[c.get(c.load("m_drivers_lamzu_hid",super::m_drivers_lamzu_hid::init,"PAGE")?,S("device"))?,c.get(c.load("m_drivers_lamzu_hid",super::m_drivers_lamzu_hid::init,"WRITE")?,S("sleepTimeout"))?,v_profile_444.get(),c.list(&[D((c.int(c.val(v_encoded_442))>>(c.int(D(8.0))&31))as f64),D((c.int(c.val(v_encoded_442))&c.int(D(255.0)))as f64)])])?)?;
store(&v_confirmed_445,c.call(c.load("m_lamzu_lunafury_power",super::m_lamzu_lunafury_power::init,"lunafuryDecodeSleep")?,U,&[c.wait(c.method(this,S("readLunaFury"),&[c.method(c.load("m_drivers_lamzu_hid",super::m_drivers_lamzu_hid::init,"PROFILE_READ")?,S("sleepTimeout"),&[v_profile_444.get()])?])?)?])?);
if c.truth(B(!c.eq(v_confirmed_445.get(),c.val(v_seconds_438)))){return Err(c.new_(c.global("Error"),&[S("The mouse did not confirm the sleep timeout.")])?);}
let _=c.method(this,S("patch"),&[c.obj(&[(S("sleepTimeout"),v_confirmed_445.get())])])?;
return Ok(v_confirmed_445.get());
}
Ok(U)
}
// LamzuHidClient_setSleepTimeout @ 752
fn v_LamzuHidClient_setSleepTimeout_437(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_seconds_438=c.slot(U);
c.assign(v_seconds_438,arg(args,0));
{
let v_profile_439=Cell::new(U);
let v_reply_440=Cell::new(U);
let v_confirmed_441=Cell::new(U);
if c.truth(B(c.eq(c.method(this,S("deviceBrand"),&[])?,S("LunaFury")))){{
let v_encoded_442=c.slot(U);
c.assign(v_encoded_442,c.call(c.load("m_lamzu_lunafury_power",super::m_lamzu_lunafury_power::init,"lunafuryEncodeSleep")?,U,&[c.val(v_seconds_438)])?);
return Ok(c.method(this,S("onboardOperation"),&[c.func(v_callback_443,true,Some(this),&[v_encoded_442,v_seconds_438])])?);
}}
if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[c.val(v_seconds_438)])?));if !c.truth(left){B(c.cmp(c.val(v_seconds_438),D(1.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(c.val(v_seconds_438),c.load("m_drivers_lamzu_hid",super::m_drivers_lamzu_hid::init,"SLEEP_MAX_SECONDS")?)>0.0)}else{left}}){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("The sleep timeout must be a whole number of seconds between 1 and "),c.load("m_drivers_lamzu_hid",super::m_drivers_lamzu_hid::init,"SLEEP_MAX_SECONDS")?,S(".")])])?);
}}
store(&v_profile_439,c.wait(c.method(this,S("currentProfile"),&[])?)?);
let _=c.wait(c.method(this,S("write"),&[c.get(c.load("m_drivers_lamzu_hid",super::m_drivers_lamzu_hid::init,"PAGE")?,S("device"))?,c.get(c.load("m_drivers_lamzu_hid",super::m_drivers_lamzu_hid::init,"WRITE")?,S("sleepTimeout"))?,v_profile_439.get(),c.list(&[D((c.int(D((c.int(c.val(v_seconds_438))>>(c.int(D(8.0))&31))as f64))&c.int(D(255.0)))as f64),D((c.int(c.val(v_seconds_438))&c.int(D(255.0)))as f64)])])?)?;
store(&v_reply_440,c.wait(c.method(this,S("request"),&[c.method(c.load("m_drivers_lamzu_hid",super::m_drivers_lamzu_hid::init,"PROFILE_READ")?,S("sleepTimeout"),&[v_profile_439.get()])?])?)?);
store(&v_confirmed_441,D((c.int(D((c.int(c.get(v_reply_440.get(),D(1.0))?)<<(c.int(D(8.0))&31))as f64))|c.int(c.get(v_reply_440.get(),D(2.0))?))as f64));
if c.truth(B(!c.eq(v_confirmed_441.get(),c.val(v_seconds_438)))){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("The mouse kept a "),v_confirmed_441.get(),S(" second sleep timeout instead of "),c.val(v_seconds_438),S(" seconds.")])])?);
}}
let _=c.method(this,S("patch"),&[c.obj(&[(S("sleepTimeout"),c.method(this,S("decodeSleepTimeout"),&[v_reply_440.get()])?)])])?;
return Ok(v_confirmed_441.get());
}
Ok(U)
}
// callback @ 795
fn v_callback_458(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_stage_459=Cell::new(U);
store(&v_stage_459,arg(args,0));
Ok(c.list(&[D((c.int(D((c.int(c.get(v_stage_459.get(),S("x"))?)>>(c.int(D(8.0))&31))as f64))&c.int(D(255.0)))as f64),D((c.int(c.get(v_stage_459.get(),S("x"))?)&c.int(D(255.0)))as f64),D((c.int(D((c.int(c.get(v_stage_459.get(),S("y"))?)>>(c.int(D(8.0))&31))as f64))&c.int(D(255.0)))as f64),D((c.int(c.get(v_stage_459.get(),S("y"))?)&c.int(D(255.0)))as f64)]))
}
// LamzuHidClient_setDpi @ 778
fn v_LamzuHidClient_setDpi_446(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_dpi_447=Cell::new(U);
let v_dpiY_448=Cell::new(U);
store(&v_dpi_447,arg(args,0));
let v_v_449=arg(args,1);store(&v_dpiY_448,if v_v_449.undef(){v_dpi_447.get()}else{v_v_449});
{
let v_ceiling_450=Cell::new(U);
let v_profile_451=Cell::new(U);
let v_stages_452=Cell::new(U);
let v_active_453=Cell::new(U);
let v_confirmed_454=Cell::new(U);
if c.truth(B(c.eq(c.method(this,S("deviceBrand"),&[])?,S("LunaFury")))){return Ok(c.method(this,S("setLunaFuryStageAxes"),&[U,v_dpi_447.get(),v_dpiY_448.get()])?);}
store(&v_ceiling_450,c.method(this,S("maxDpi"),&[])?);
{'v_loop_455: for elem in c.items(c.list(&[v_dpi_447.get(),v_dpiY_448.get()]))?{c.step()?;let v_value_456=Cell::new(U);store(&v_value_456,elem);'v_loop_455_next: {{

if c.truth({let left={let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_value_456.get()])?));if !c.truth(left){B(c.cmp(v_value_456.get(),c.load("m_drivers_lamzu_hid",super::m_drivers_lamzu_hid::init,"DPI_STEP")?)<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_value_456.get(),v_ceiling_450.get())>0.0)}else{left}};if !c.truth(left){B(!c.eq(D(c.num(v_value_456.get())%c.num(c.load("m_drivers_lamzu_hid",super::m_drivers_lamzu_hid::init,"DPI_STEP")?)),D(0.0)))}else{left}}){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S(""),c.method(v_value_456.get(),S("toLocaleString"),&[S("en-US")])?,S(" is not a supported DPI value.")])])?);
}}
}}}}
store(&v_profile_451,c.wait(c.method(this,S("currentProfile"),&[])?)?);
store(&v_stages_452,c.method(this,S("decodeDpiStages"),&[c.wait(c.method(this,S("request"),&[c.method(c.load("m_drivers_lamzu_hid",super::m_drivers_lamzu_hid::init,"PROFILE_READ")?,S("dpiStages"),&[v_profile_451.get(),c.method(this,S("maxDpiStages"),&[])?])?])?)?])?);
store(&v_active_453,c.method(this,S("stageIndex"),&[c.get(c.wait(c.method(this,S("request"),&[c.method(c.load("m_drivers_lamzu_hid",super::m_drivers_lamzu_hid::init,"PROFILE_READ")?,S("activeStage"),&[v_profile_451.get()])?])?)?,D(1.0))?,c.get(v_stages_452.get(),S("length"))?])?);
if c.truth(B(!c.truth(c.get(v_stages_452.get(),v_active_453.get())?))){return Err(c.new_(c.global("Error"),&[S("The mouse did not report any DPI stages.")])?);}
let _={let obj=v_stages_452.get();let key=v_active_453.get();c.set(obj,key,c.obj(&[(S("x"),v_dpi_447.get()),
(S("y"),v_dpiY_448.get())]))?};
let _=c.wait(c.method(this,S("write"),&[c.get(c.load("m_drivers_lamzu_hid",super::m_drivers_lamzu_hid::init,"PAGE")?,S("profile"))?,c.get(c.load("m_drivers_lamzu_hid",super::m_drivers_lamzu_hid::init,"WRITE")?,S("dpiStages"))?,v_profile_451.get(),c.list(&{let mut v_v_457=Vec::new();v_v_457.push(c.get(v_stages_452.get(),S("length"))?);v_v_457.extend(c.items(c.method(v_stages_452.get(),S("flatMap"),&[c.func(v_callback_458,false,Some(this),&[])])?)?);v_v_457})])?)?;
store(&v_confirmed_454,c.get(c.method(this,S("decodeDpiStages"),&[c.wait(c.method(this,S("request"),&[c.method(c.load("m_drivers_lamzu_hid",super::m_drivers_lamzu_hid::init,"PROFILE_READ")?,S("dpiStages"),&[v_profile_451.get(),c.method(this,S("maxDpiStages"),&[])?])?])?)?])?,v_active_453.get())?);
if c.truth({let left={let left=B(!c.truth(v_confirmed_454.get()));if !c.truth(left){B(!c.eq(c.get(v_confirmed_454.get(),S("x"))?,v_dpi_447.get()))}else{left}};if !c.truth(left){B(!c.eq(c.get(v_confirmed_454.get(),S("y"))?,v_dpiY_448.get()))}else{left}}){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("The mouse kept "),{if c.truth(v_confirmed_454.get()){c.method(c.get(v_confirmed_454.get(),S("x"))?,S("toLocaleString"),&[S("en-US")])?}else{S("an unknown")}},S(" DPI instead of "),c.method(v_dpi_447.get(),S("toLocaleString"),&[S("en-US")])?,S(".")])])?);
}}
let _=c.method(this,S("patch"),&[c.obj(&[(S("dpi"),c.get(v_confirmed_454.get(),S("x"))?),
(S("dpiY"),c.get(v_confirmed_454.get(),S("y"))?)])])?;
return Ok(c.get(v_confirmed_454.get(),S("x"))?);
}
Ok(U)
}
// callback @ 805
fn v_callback_466(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(Null)
}
// callback @ 807
fn v_callback_467(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(Null)
}
// callback @ 812
fn v_callback_474(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(Null)
}
// callback @ 813
fn v_callback_475(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(Null)
}
// LamzuHidClient_readMagnetic @ 804
fn v_LamzuHidClient_readMagnetic_460(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_profile_461=Cell::new(U);
let v_v_462=arg(args,0);store(&v_profile_461,if v_v_462.undef(){c.get(this,S("activeProfile"))?}else{v_v_462});
{
let v_fault_463=Cell::new(U);
let v_types_464=Cell::new(U);
let v_buttons_465=Cell::new(U);
store(&v_fault_463,c.wait(c.method(c.method(c.method(this,S("request"),&[c.get(c.load("m_lamzu_magnetic",super::m_lamzu_magnetic::init,"magneticRead")?,S("fault"))?])?,S("then"),&[c.load("m_lamzu_magnetic",super::m_lamzu_magnetic::init,"magneticDecodeFault")?])?,S("catch"),&[c.func(v_callback_466,false,Some(this),&[])])?)?);
store(&v_types_464,{if c.truth({let left=B(!c.truth(v_fault_463.get()));if !c.truth(left){c.get(v_fault_463.get(),S("calibrated"))?}else{left}}){c.wait(c.method(c.method(c.method(this,S("request"),&[c.get(c.load("m_lamzu_magnetic",super::m_lamzu_magnetic::init,"magneticRead")?,S("switchTypes"))?])?,S("then"),&[c.load("m_lamzu_magnetic",super::m_lamzu_magnetic::init,"magneticDecodeSwitchTypes")?])?,S("catch"),&[c.func(v_callback_467,false,Some(this),&[])])?)?}else{Null}});
store(&v_buttons_465,c.list(&[]));
{'v_loop_468: for elem in c.items(c.list(&[D(0.0),D(1.0)]))?{c.step()?;let v_side_469=Cell::new(U);store(&v_side_469,elem);'v_loop_468_next: {{
let v_key_470=Cell::new(U);
let v_travel_471=Cell::new(U);
let v_rapid_472=Cell::new(U);
let v_type_473=Cell::new(U);
store(&v_key_470,c.add(v_side_469.get(),D(1.0)));
store(&v_travel_471,c.wait(c.method(c.method(c.method(this,S("request"),&[c.method(c.load("m_lamzu_magnetic",super::m_lamzu_magnetic::init,"magneticRead")?,S("travel"),&[v_profile_461.get(),v_key_470.get()])?])?,S("then"),&[c.load("m_lamzu_magnetic",super::m_lamzu_magnetic::init,"magneticDecodeTravel")?])?,S("catch"),&[c.func(v_callback_474,false,Some(this),&[])])?)?);
store(&v_rapid_472,c.wait(c.method(c.method(c.method(this,S("request"),&[c.method(c.load("m_lamzu_magnetic",super::m_lamzu_magnetic::init,"magneticRead")?,S("rapidTrigger"),&[v_profile_461.get(),v_key_470.get()])?])?,S("then"),&[c.load("m_lamzu_magnetic",super::m_lamzu_magnetic::init,"magneticDecodeRapidTrigger")?])?,S("catch"),&[c.func(v_callback_475,false,Some(this),&[])])?)?);
store(&v_type_473,{if c.truth({let left=v_fault_463.get();if c.truth(left){B(!c.truth(c.get(v_fault_463.get(),S("calibrated"))?))}else{left}}){c.get(c.load("m_lamzu_magnetic",super::m_lamzu_magnetic::init,"MAGNETIC_SWITCH")?,S("optical"))?}else{'v_opt_476: {c.get({let optional=v_types_464.get();if optional.nil(){break 'v_opt_476 U;}optional},v_side_469.get())?}}});
let _=c.method(v_buttons_465.get(),S("push"),&[c.obj(&[(S("switchType"),{if c.truth(B(c.eq(v_type_473.get(),c.get(c.load("m_lamzu_magnetic",super::m_lamzu_magnetic::init,"MAGNETIC_SWITCH")?,S("magnetic"))?))){S("magnetic")}else{{if c.truth(B(c.eq(v_type_473.get(),c.get(c.load("m_lamzu_magnetic",super::m_lamzu_magnetic::init,"MAGNETIC_SWITCH")?,S("optical"))?))){S("optical")}else{Null}}}}),
(S("triggerPoint"),{if c.truth({let left={let left=v_travel_471.get();if c.truth(left){B(c.cmp(c.get(v_travel_471.get(),S("press"))?,D(1.0))>=0.0)}else{left}};if c.truth(left){B(c.cmp(c.get(v_travel_471.get(),S("press"))?,c.load("m_lamzu_magnetic",super::m_lamzu_magnetic::init,"MAGNETIC_TRAVEL_MAX")?)<=0.0)}else{left}}){c.get(v_travel_471.get(),S("press"))?}else{Null}}),
(S("releasePoint"),{if c.truth(v_travel_471.get()){{if c.truth(B(c.eq(c.get(v_travel_471.get(),S("release"))?,c.load("m_lamzu_magnetic",super::m_lamzu_magnetic::init,"MAGNETIC_RELEASE_FOLLOWS")?))){Null}else{c.get(v_travel_471.get(),S("release"))?}}}else{Null}}),
(S("rapidTrigger"),{if c.truth(v_rapid_472.get()){v_rapid_472.get()}else{Null}}),
(S("rapidTriggerEnabled"),{if c.truth(B(c.eq(v_rapid_472.get(),Null))){Null}else{B(c.cmp(v_rapid_472.get(),D(0.0))>0.0)}})])])?;
}}}}
return Ok(c.obj(&[(S("buttons"),v_buttons_465.get()),
(S("triggerPointRange"),c.obj(&[(S("min"),D(1.0)),
(S("max"),c.load("m_lamzu_magnetic",super::m_lamzu_magnetic::init,"MAGNETIC_TRAVEL_MAX")?)])),
(S("releasePointRange"),c.obj(&[(S("min"),D(1.0)),
(S("max"),c.load("m_lamzu_magnetic",super::m_lamzu_magnetic::init,"MAGNETIC_TRAVEL_MAX")?)])),
(S("rapidTriggerRange"),c.obj(&[(S("min"),D(1.0)),
(S("max"),c.load("m_lamzu_magnetic",super::m_lamzu_magnetic::init,"MAGNETIC_RAPID_TRIGGER_MAX_MS")?)])),
(S("rapidTriggerUnit"),S("ms")),
(S("rapidTriggerSwitch"),B(false)),
(S("canChooseSwitchType"),B(true)),
(S("calibration"),{if c.truth(B(!c.truth(v_fault_463.get()))){S("unknown")}else{{if c.truth({let left=c.get(v_fault_463.get(),S("calibrated"))?;if c.truth(left){B(!c.truth(c.get(v_fault_463.get(),S("needsRecalibration"))?))}else{left}}){S("calibrated")}else{S("needed")}}}}),
(S("liveDepth"),B(false))]));
}
Ok(U)
}
// LamzuHidClient_setMagneticTriggerPoint @ 836
fn v_LamzuHidClient_setMagneticTriggerPoint_477(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_button_478=Cell::new(U);
let v_point_479=Cell::new(U);
store(&v_button_478,arg(args,0));
store(&v_point_479,arg(args,1));
{
let v_profile_480=Cell::new(U);
let v_current_481=Cell::new(U);
let v_confirmed_482=Cell::new(U);
if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_point_479.get()])?));if !c.truth(left){B(c.cmp(v_point_479.get(),D(1.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_point_479.get(),c.load("m_lamzu_magnetic",super::m_lamzu_magnetic::init,"MAGNETIC_TRAVEL_MAX")?)>0.0)}else{left}}){{

return Err(c.new_(c.global("RangeError"),&[c.concat(&[S("Trigger point must be 1 to "),c.load("m_lamzu_magnetic",super::m_lamzu_magnetic::init,"MAGNETIC_TRAVEL_MAX")?,S(".")])])?);
}}
store(&v_profile_480,c.wait(c.method(this,S("currentProfile"),&[])?)?);
store(&v_current_481,c.call(c.load("m_lamzu_magnetic",super::m_lamzu_magnetic::init,"magneticDecodeTravel")?,U,&[c.wait(c.method(this,S("request"),&[c.method(c.load("m_lamzu_magnetic",super::m_lamzu_magnetic::init,"magneticRead")?,S("travel"),&[v_profile_480.get(),c.add(v_button_478.get(),D(1.0))])?])?)?])?);
let _=c.wait(c.method(this,S("request"),&[c.method(c.load("m_lamzu_magnetic",super::m_lamzu_magnetic::init,"magneticWrite")?,S("travel"),&[v_profile_480.get(),c.add(v_button_478.get(),D(1.0)),v_point_479.get(),c.get(v_current_481.get(),S("release"))?])?])?)?;
store(&v_confirmed_482,c.call(c.load("m_lamzu_magnetic",super::m_lamzu_magnetic::init,"magneticDecodeTravel")?,U,&[c.wait(c.method(this,S("request"),&[c.method(c.load("m_lamzu_magnetic",super::m_lamzu_magnetic::init,"magneticRead")?,S("travel"),&[v_profile_480.get(),c.add(v_button_478.get(),D(1.0))])?])?)?])?);
if c.truth(B(!c.eq(c.get(v_confirmed_482.get(),S("press"))?,v_point_479.get()))){return Err(c.new_(c.global("Error"),&[c.concat(&[S("The mouse kept trigger point "),c.get(v_confirmed_482.get(),S("press"))?,S(" instead of "),v_point_479.get(),S(".")])])?);}
return Ok(c.get(v_confirmed_482.get(),S("press"))?);
}
Ok(U)
}
// LamzuHidClient_setMagneticReleasePoint @ 849
fn v_LamzuHidClient_setMagneticReleasePoint_483(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_button_484=Cell::new(U);
let v_point_485=Cell::new(U);
store(&v_button_484,arg(args,0));
store(&v_point_485,arg(args,1));
{
let v_profile_486=Cell::new(U);
let v_current_487=Cell::new(U);
let v_wanted_488=Cell::new(U);
let v_confirmed_489=Cell::new(U);
if c.truth({let left=B(!c.eq(v_point_485.get(),Null));if c.truth(left){{let left={let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_point_485.get()])?));if !c.truth(left){B(c.cmp(v_point_485.get(),D(1.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_point_485.get(),c.load("m_lamzu_magnetic",super::m_lamzu_magnetic::init,"MAGNETIC_TRAVEL_MAX")?)>0.0)}else{left}};if !c.truth(left){B(c.eq(v_point_485.get(),c.load("m_lamzu_magnetic",super::m_lamzu_magnetic::init,"MAGNETIC_RELEASE_FOLLOWS")?))}else{left}}}else{left}}){{

return Err(c.new_(c.global("RangeError"),&[c.concat(&[S("Release point must be 1 to "),c.load("m_lamzu_magnetic",super::m_lamzu_magnetic::init,"MAGNETIC_TRAVEL_MAX")?,S(", other than "),c.load("m_lamzu_magnetic",super::m_lamzu_magnetic::init,"MAGNETIC_RELEASE_FOLLOWS")?,S(".")])])?);
}}
store(&v_profile_486,c.wait(c.method(this,S("currentProfile"),&[])?)?);
store(&v_current_487,c.call(c.load("m_lamzu_magnetic",super::m_lamzu_magnetic::init,"magneticDecodeTravel")?,U,&[c.wait(c.method(this,S("request"),&[c.method(c.load("m_lamzu_magnetic",super::m_lamzu_magnetic::init,"magneticRead")?,S("travel"),&[v_profile_486.get(),c.add(v_button_484.get(),D(1.0))])?])?)?])?);
store(&v_wanted_488,{let left=v_point_485.get();if left.nil(){c.load("m_lamzu_magnetic",super::m_lamzu_magnetic::init,"MAGNETIC_RELEASE_FOLLOWS")?}else{left}});
let _=c.wait(c.method(this,S("request"),&[c.method(c.load("m_lamzu_magnetic",super::m_lamzu_magnetic::init,"magneticWrite")?,S("travel"),&[v_profile_486.get(),c.add(v_button_484.get(),D(1.0)),c.get(v_current_487.get(),S("press"))?,v_wanted_488.get()])?])?)?;
store(&v_confirmed_489,c.call(c.load("m_lamzu_magnetic",super::m_lamzu_magnetic::init,"magneticDecodeTravel")?,U,&[c.wait(c.method(this,S("request"),&[c.method(c.load("m_lamzu_magnetic",super::m_lamzu_magnetic::init,"magneticRead")?,S("travel"),&[v_profile_486.get(),c.add(v_button_484.get(),D(1.0))])?])?)?])?);
if c.truth(B(!c.eq(c.get(v_confirmed_489.get(),S("release"))?,v_wanted_488.get()))){return Err(c.new_(c.global("Error"),&[c.concat(&[S("The mouse kept release travel "),c.get(v_confirmed_489.get(),S("release"))?,S(" instead of "),v_wanted_488.get(),S(".")])])?);}
return Ok(v_point_485.get());
}
Ok(U)
}
// LamzuHidClient_setMagneticRapidTrigger @ 863
fn v_LamzuHidClient_setMagneticRapidTrigger_490(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_button_491=Cell::new(U);
let v_enabled_492=Cell::new(U);
let v_milliseconds_493=Cell::new(U);
store(&v_button_491,arg(args,0));
store(&v_enabled_492,arg(args,1));
store(&v_milliseconds_493,arg(args,2));
{
let v_profile_494=Cell::new(U);
let v_wanted_495=Cell::new(U);
let v_confirmed_496=Cell::new(U);
if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_milliseconds_493.get()])?));if !c.truth(left){B(c.cmp(v_milliseconds_493.get(),D(1.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_milliseconds_493.get(),c.load("m_lamzu_magnetic",super::m_lamzu_magnetic::init,"MAGNETIC_RAPID_TRIGGER_MAX_MS")?)>0.0)}else{left}}){{

return Err(c.new_(c.global("RangeError"),&[c.concat(&[S("Rapid trigger must be 1 to "),c.load("m_lamzu_magnetic",super::m_lamzu_magnetic::init,"MAGNETIC_RAPID_TRIGGER_MAX_MS")?,S(" ms.")])])?);
}}
store(&v_profile_494,c.wait(c.method(this,S("currentProfile"),&[])?)?);
store(&v_wanted_495,{if c.truth(v_enabled_492.get()){v_milliseconds_493.get()}else{D(0.0)}});
let _=c.wait(c.method(this,S("request"),&[c.method(c.load("m_lamzu_magnetic",super::m_lamzu_magnetic::init,"magneticWrite")?,S("rapidTrigger"),&[v_profile_494.get(),c.add(v_button_491.get(),D(1.0)),v_wanted_495.get()])?])?)?;
store(&v_confirmed_496,c.call(c.load("m_lamzu_magnetic",super::m_lamzu_magnetic::init,"magneticDecodeRapidTrigger")?,U,&[c.wait(c.method(this,S("request"),&[c.method(c.load("m_lamzu_magnetic",super::m_lamzu_magnetic::init,"magneticRead")?,S("rapidTrigger"),&[v_profile_494.get(),c.add(v_button_491.get(),D(1.0))])?])?)?])?);
if c.truth(B(!c.eq(v_confirmed_496.get(),v_wanted_495.get()))){return Err(c.new_(c.global("Error"),&[c.concat(&[S("The mouse kept rapid trigger at "),v_confirmed_496.get(),S(" ms instead of "),v_wanted_495.get(),S(" ms.")])])?);}
return Ok(c.obj(&[(S("enabled"),v_enabled_492.get()),
(S("level"),v_milliseconds_493.get())]));
}
Ok(U)
}
// callback @ 881
fn v_callback_503(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_type_504=Cell::new(U);
store(&v_type_504,arg(args,0));
Ok(c.get(c.load("m_lamzu_magnetic",super::m_lamzu_magnetic::init,"MAGNETIC_SWITCH")?,v_type_504.get())?)
}
// LamzuHidClient_setMagneticSwitchTypes @ 876
fn v_LamzuHidClient_setMagneticSwitchTypes_497(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_types_498=Cell::new(U);
store(&v_types_498,arg(args,0));
{
let v_fault_499=Cell::new(U);
let v_eid_500=Cell::new(U);
let v_wanted_501=Cell::new(U);
let v_confirmed_502=Cell::new(U);
store(&v_fault_499,c.call(c.load("m_lamzu_magnetic",super::m_lamzu_magnetic::init,"magneticDecodeFault")?,U,&[c.wait(c.method(this,S("request"),&[c.get(c.load("m_lamzu_magnetic",super::m_lamzu_magnetic::init,"magneticRead")?,S("fault"))?])?)?])?);
if c.truth({let left=B(!c.truth(c.get(v_fault_499.get(),S("calibrated"))?));if c.truth(left){c.method(v_types_498.get(),S("includes"),&[S("magnetic")])?}else{left}}){return Err(c.new_(c.global("Error"),&[S("Calibrate the magnetic switches before choosing Magnetic.")])?);}
store(&v_eid_500,c.call(c.load("m_lamzu_magnetic",super::m_lamzu_magnetic::init,"magneticDecodeEid")?,U,&[c.wait(c.method(this,S("request"),&[c.get(c.load("m_lamzu_magnetic",super::m_lamzu_magnetic::init,"magneticRead")?,S("eid"))?])?)?])?);
store(&v_wanted_501,c.method(v_types_498.get(),S("map"),&[c.func(v_callback_503,false,Some(this),&[])])?);
let _=c.wait(c.method(this,S("request"),&[c.method(c.load("m_lamzu_magnetic",super::m_lamzu_magnetic::init,"magneticWrite")?,S("switchTypes"),&[v_eid_500.get(),c.get(v_wanted_501.get(),D(0.0))?,c.get(v_wanted_501.get(),D(1.0))?])?])?)?;
store(&v_confirmed_502,c.call(c.load("m_lamzu_magnetic",super::m_lamzu_magnetic::init,"magneticDecodeSwitchTypes")?,U,&[c.wait(c.method(this,S("request"),&[c.get(c.load("m_lamzu_magnetic",super::m_lamzu_magnetic::init,"magneticRead")?,S("switchTypes"))?])?)?])?);
if c.truth({let left=B(!c.eq(c.get(v_confirmed_502.get(),D(0.0))?,c.get(v_wanted_501.get(),D(0.0))?));if !c.truth(left){B(!c.eq(c.get(v_confirmed_502.get(),D(1.0))?,c.get(v_wanted_501.get(),D(1.0))?))}else{left}}){return Err(c.new_(c.global("Error"),&[S("The mouse kept its previous switch mode.")])?);}
}
Ok(U)
}
// callback @ 889
fn v_callback_514(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_state_515=Cell::new(U);
store(&v_state_515,arg(args,0));
Ok(c.method(this,S("request"),&[{let v_obj_516=c.obj(&[]);c.copy(v_obj_516,c.method(c.load("m_lamzu_magnetic",super::m_lamzu_magnetic::init,"magneticWrite")?,S("calibration"),&[v_state_515.get()])?)?;
c.set(v_obj_516,S("full"),B(true))?;v_obj_516}])?)
}
// callback @ 890
fn v_callback_517(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_milliseconds_518=Cell::new(U);
store(&v_milliseconds_518,arg(args,0));
Ok(c.method(this,S("delay"),&[v_milliseconds_518.get()])?)
}
// LamzuHidClient_calibrateMagneticButtons @ 888
fn v_LamzuHidClient_calibrateMagneticButtons_505(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_onProgress_506=Cell::new(U);
let v_signal_507=Cell::new(U);
store(&v_onProgress_506,arg(args,0));
store(&v_signal_507,arg(args,1));
{
let v_poll_508=Cell::new(U);
let v_wait_509=Cell::new(U);
let v_first_510=Cell::new(U);
let v_two_511=Cell::new(U);
let v_started_512=Cell::new(U);
let v_silent_513=Cell::new(U);
store(&v_poll_508,c.func(v_callback_514,false,Some(this),&[]));
store(&v_wait_509,c.func(v_callback_517,false,Some(this),&[]));
store(&v_first_510,c.call(c.load("m_lamzu_magnetic",super::m_lamzu_magnetic::init,"magneticDecodeCalibration")?,U,&[c.wait(c.call(v_poll_508.get(),U,&[D(5.0)])?)?])?);
store(&v_two_511,c.get(v_first_510.get(),S("twoButtons"))?);
let _=c.wait(c.call(v_poll_508.get(),U,&[{if c.truth(v_two_511.get()){D(4.0)}else{D(1.0)}}])?)?;
store(&v_started_512,c.method(c.global("Date"),S("now"),&[])?);
store(&v_silent_513,D(0.0));
{'v_loop_519: while true{c.step()?;'v_loop_519_next: {{
let v_reading_520=Cell::new(U);
let v_message_521=Cell::new(U);
if c.truth('v_opt_522: {c.get({let optional=v_signal_507.get();if optional.nil(){break 'v_opt_522 U;}optional},S("aborted"))?}){return Err(c.new_(c.global("Error"),&[S("Calibration cancelled.")])?);}
if c.truth(B(c.cmp(D(c.num(c.method(c.global("Date"),S("now"),&[])?)-c.num(v_started_512.get())),c.load("m_drivers_lamzu_hid",super::m_drivers_lamzu_hid::init,"CALIBRATION_MAX_MS")?)>0.0)){return Err(c.new_(c.global("Error"),&[S("Calibration timed out. Fully press and release as prompted, then recalibrate.")])?);}
let _=c.wait(c.call(v_wait_509.get(),U,&[D(100.0)])?)?;
store(&v_reading_520,U);
{let result=match (||->Result<Flow,V>{{

let _={store(&v_reading_520,c.call(c.load("m_lamzu_magnetic",super::m_lamzu_magnetic::init,"magneticDecodeCalibration")?,U,&[c.wait(c.call(v_poll_508.get(),U,&[{if c.truth(v_two_511.get()){D(5.0)}else{D(3.0)}}])?)?])?)};
}Ok(Flow::Next)})(){Err(caught)=>(||->Result<Flow,V>{let v_error_523=Cell::new(U);store(&v_error_523,caught);{

if c.truth(B(c.cmp({let old=v_silent_513.get();let new=c.add(old,D(1.0));store(&v_silent_513,new);new},D(25.0))>0.0)){return Err(c.new_(c.global("Error"),&[S("The mouse stopped answering during calibration."),c.obj(&[(S("cause"),v_error_523.get())])])?);}
return Ok(Flow::Continue);
}Ok(Flow::Next)})(),other=>other};match result? {Flow::Next=>{},Flow::Return(v)=>{return Ok(v);},Flow::Break=>{break 'v_loop_519;},Flow::Continue=>{break 'v_loop_519_next;}}}
let _={store(&v_silent_513,D(0.0))};
store(&v_message_521,{if c.truth(v_two_511.get()){{let left={let left=c.call(c.load("m_lamzu_magnetic",super::m_lamzu_magnetic::init,"magneticCalibrationPrompt")?,U,&[c.get(v_reading_520.get(),S("mask"))?])?;if left.nil(){c.get(c.load("m_lamzu_magnetic",super::m_lamzu_magnetic::init,"MAGNETIC_CALIBRATION_STEPS")?,c.get(v_reading_520.get(),S("state"))?)?}else{left}};if left.nil(){S("Calibrating...")}else{left}}}else{{let left=c.get(c.load("m_lamzu_magnetic",super::m_lamzu_magnetic::init,"MAGNETIC_CALIBRATION_STEPS")?,c.get(v_reading_520.get(),S("state"))?)?;if left.nil(){S("Calibrating...")}else{left}}}});
let _=c.call(v_onProgress_506.get(),U,&[c.obj(&[(S("left"),{if c.truth(v_two_511.get()){c.method(c.global("Math"),S("min"),&[c.get(v_reading_520.get(),S("left"))?,D(100.0)])?}else{c.method(c.global("Math"),S("min"),&[c.get(v_reading_520.get(),S("progress"))?,D(100.0)])?}}),
(S("right"),{if c.truth(v_two_511.get()){c.method(c.global("Math"),S("min"),&[c.get(v_reading_520.get(),S("right"))?,D(100.0)])?}else{c.method(c.global("Math"),S("min"),&[c.get(v_reading_520.get(),S("progress"))?,D(100.0)])?}}),
(S("message"),v_message_521.get()),
(S("step"),c.method(c.global("Math"),S("min"),&[c.method(c.global("Math"),S("max"),&[c.get(v_reading_520.get(),S("state"))?,D(1.0)])?,D(6.0)])?),
(S("steps"),D(6.0))])])?;
if c.truth(B(c.eq(c.get(v_reading_520.get(),S("state"))?,c.get(c.load("m_lamzu_magnetic",super::m_lamzu_magnetic::init,"MAGNETIC_CALIBRATION_STATE")?,S("success"))?))){return Ok(U);}
if c.truth(B(c.eq(c.get(v_reading_520.get(),S("state"))?,c.get(c.load("m_lamzu_magnetic",super::m_lamzu_magnetic::init,"MAGNETIC_CALIBRATION_STATE")?,S("cancelled"))?))){return Err(c.new_(c.global("Error"),&[c.get(c.load("m_lamzu_magnetic",super::m_lamzu_magnetic::init,"MAGNETIC_CALIBRATION_STEPS")?,D(9.0))?])?);}
if c.truth(B(c.eq(c.get(v_reading_520.get(),S("state"))?,c.get(c.load("m_lamzu_magnetic",super::m_lamzu_magnetic::init,"MAGNETIC_CALIBRATION_STATE")?,S("failed"))?))){{

return Err(c.new_(c.global("Error"),&[{let left=c.get(c.load("m_lamzu_magnetic",super::m_lamzu_magnetic::init,"MAGNETIC_CALIBRATION_ERRORS")?,c.get(v_reading_520.get(),S("code"))?)?;if left.nil(){c.get(c.load("m_lamzu_magnetic",super::m_lamzu_magnetic::init,"MAGNETIC_CALIBRATION_STEPS")?,D(8.0))?}else{left}}])?);
}}
}}}}
}
Ok(U)
}
// LamzuHidClient_currentProfile @ 931
fn v_LamzuHidClient_currentProfile_524(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_reply_525=Cell::new(U);
store(&v_reply_525,c.wait(c.method(this,S("request"),&[c.get(c.load("m_drivers_lamzu_hid",super::m_drivers_lamzu_hid::init,"READ")?,S("activeProfile"))?])?)?);
if c.truth({let left=B(c.eq(c.method(this,S("deviceBrand"),&[])?,S("LunaFury")));if c.truth(left){{let left={let left=B(c.cmp(c.get(v_reply_525.get(),S("length"))?,D(1.0))<0.0);if !c.truth(left){B(c.cmp(c.get(v_reply_525.get(),D(0.0))?,D(1.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(c.get(v_reply_525.get(),D(0.0))?,D(3.0))>0.0)}else{left}}}else{left}}){{

return Err(c.new_(c.global("Error"),&[S("The mouse did not report a valid LunaFury profile.")])?);
}}
if c.truth({let left={let left=B(c.eq(c.method(this,S("deviceBrand"),&[])?,S("LunaFury")));if c.truth(left){c.get(this,S("lastStatus"))?}else{left}};if c.truth(left){B(!c.eq(c.get(c.get(this,S("lastStatus"))?,S("activeProfile"))?,c.get(v_reply_525.get(),D(0.0))?))}else{left}}){let _={let obj=this;let key=S("lastStatus");c.set(obj,key,Null)?};}
let _={let obj=this;let key=S("activeProfile");c.set(obj,key,c.method(c.global("Math"),S("max"),&[D(1.0),c.get(v_reply_525.get(),D(0.0))?])?)?};
return Ok(c.get(this,S("activeProfile"))?);
}
Ok(U)
}
// LamzuHidClient_write @ 941
fn v_LamzuHidClient_write_526(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_page_527=Cell::new(U);
let v_command_528=Cell::new(U);
let v_profile_529=Cell::new(U);
let v_values_530=Cell::new(U);
store(&v_page_527,arg(args,0));
store(&v_command_528,arg(args,1));
store(&v_profile_529,arg(args,2));
store(&v_values_530,arg(args,3));
{
let v_args_531=Cell::new(U);
store(&v_args_531,c.list(&{let mut v_v_532=Vec::new();v_v_532.push(v_profile_529.get());v_v_532.extend(c.items(v_values_530.get())?);v_v_532}));
let _=c.wait(c.method(this,S("request"),&[c.obj(&[(S("target"),c.get(c.load("m_drivers_lamzu_hid",super::m_drivers_lamzu_hid::init,"TARGET")?,S("mouse"))?),
(S("page"),v_page_527.get()),
(S("command"),v_command_528.get()),
(S("length"),c.get(v_args_531.get(),S("length"))?),
(S("args"),v_args_531.get())])])?)?;
}
Ok(U)
}
// LamzuHidClient_patch @ 945
fn v_LamzuHidClient_patch_533(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_changes_534=Cell::new(U);
store(&v_changes_534,arg(args,0));
{

if c.truth(c.get(this,S("lastStatus"))?){let _={let obj=this;let key=S("lastStatus");c.set(obj,key,{let v_obj_535=c.obj(&[]);c.copy(v_obj_535,c.get(this,S("lastStatus"))?)?;
c.copy(v_obj_535,v_changes_534.get())?;v_obj_535})?};}
}
Ok(U)
}
// LamzuHidClient_stageIndex @ 949
fn v_LamzuHidClient_stageIndex_536(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_reported_537=Cell::new(U);
let v_count_538=Cell::new(U);
store(&v_reported_537,arg(args,0));
store(&v_count_538,arg(args,1));
{

return Ok(D(c.num(c.method(c.global("Math"),S("min"),&[c.method(c.global("Math"),S("max"),&[v_reported_537.get(),D(1.0)])?,c.method(c.global("Math"),S("max"),&[v_count_538.get(),D(1.0)])?])?)-c.num(D(1.0))));
}
Ok(U)
}
// callback @ 953
fn v_callback_542(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_spec_540=caps[0];


Ok(c.method(this,S("exchange"),&[c.val(v_spec_540)])?)
}
// callback @ 953
fn v_callback_543(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_spec_540=caps[0];


Ok(c.method(this,S("exchange"),&[c.val(v_spec_540)])?)
}
// callback @ 954
fn v_callback_544(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(U)
}
// LamzuHidClient_request @ 952
fn v_LamzuHidClient_request_539(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_spec_540=c.slot(U);
c.assign(v_spec_540,arg(args,0));
{
let v_run_541=Cell::new(U);
store(&v_run_541,c.method(c.get(this,S("queue"))?,S("then"),&[c.func(v_callback_542,false,Some(this),&[v_spec_540]),c.func(v_callback_543,false,Some(this),&[v_spec_540])])?);
let _={let obj=this;let key=S("queue");c.set(obj,key,c.method(v_run_541.get(),S("catch"),&[c.func(v_callback_544,false,Some(this),&[])])?)?};
return Ok(c.wait(v_run_541.get())?);
}
Ok(U)
}
// LamzuHidClient_exchange @ 957
fn v_LamzuHidClient_exchange_545(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_spec_546=Cell::new(U);
store(&v_spec_546,arg(args,0));
{
let v_request_547=Cell::new(U);
let v_packet_548=Cell::new(U);
let v_attempts_549=Cell::new(U);
let _=c.wait(c.method(this,S("open"),&[])?)?;
store(&v_request_547,{if c.truth(B(c.eq(c.get(v_spec_546.get(),S("target"))?,c.get(c.load("m_drivers_lamzu_hid",super::m_drivers_lamzu_hid::init,"TARGET")?,S("mouse"))?))){{let v_obj_550=c.obj(&[]);c.copy(v_obj_550,v_spec_546.get())?;
c.set(v_obj_550,S("target"),{let left='v_opt_551: {c.get({let optional=c.method(this,S("profile"),&[])?;if optional.nil(){break 'v_opt_551 U;}optional},S("mouseTarget"))?};if left.nil(){c.get(c.load("m_drivers_lamzu_hid",super::m_drivers_lamzu_hid::init,"TARGET")?,S("mouse"))?}else{left}})?;v_obj_550}}else{v_spec_546.get()}});
store(&v_packet_548,c.call(c.load("m_compx_codec",super::m_compx_codec::init,"compaxEncodeRequest")?,U,&[v_request_547.get()])?);
let _=c.wait(c.method(c.get(this,S("device"))?,S("sendFeatureReport"),&[c.load("m_compx_codec",super::m_compx_codec::init,"COMPX_REPORT_ID")?,v_packet_548.get()])?)?;
store(&v_attempts_549,{let left=c.get(v_spec_546.get(),S("attempts"))?;if left.nil(){c.load("m_drivers_lamzu_hid",super::m_drivers_lamzu_hid::init,"RESPONSE_ATTEMPTS")?}else{left}});
{let v_attempt_553=Cell::new(U);store(&v_attempt_553,D(0.0));'v_loop_552: while c.truth(B(c.cmp(v_attempt_553.get(),v_attempts_549.get())<0.0)){c.step()?;'v_loop_552_next: {{
let v_reply_554=Cell::new(U);
let v_echoed_555=Cell::new(U);
store(&v_reply_554,c.method(this,S("copyDataView"),&[c.wait(c.method(c.get(this,S("device"))?,S("receiveFeatureReport"),&[c.load("m_compx_codec",super::m_compx_codec::init,"COMPX_REPORT_ID")?])?)?])?);
if c.truth(B(c.eq(c.get(v_reply_554.get(),D(0.0))?,c.get(c.load("m_compx_codec",super::m_compx_codec::init,"COMPX_STATUS")?,S("unsupported"))?))){return Err(c.new_(c.global("Error"),&[c.method(this,S("describe"),&[v_spec_546.get(),S("is not supported by this mouse")])?])?);}
if c.truth({let left={let left=B(c.eq(c.get(v_reply_554.get(),D(0.0))?,c.get(c.load("m_compx_codec",super::m_compx_codec::init,"COMPX_STATUS")?,S("ok"))?));if c.truth(left){B(c.eq(c.get(v_reply_554.get(),D(4.0))?,c.get(v_spec_546.get(),S("page"))?))}else{left}};if c.truth(left){B(c.eq(c.get(v_reply_554.get(),D(5.0))?,c.get(v_spec_546.get(),S("command"))?))}else{left}}){{
let v_length_556=Cell::new(U);
let v_payload_557=Cell::new(U);
store(&v_length_556,{if c.truth(c.get(v_spec_546.get(),S("full"))?){D(c.num(c.load("m_compx_codec",super::m_compx_codec::init,"COMPX_PACKET_LENGTH")?)-c.num(c.load("m_compx_codec",super::m_compx_codec::init,"COMPX_HEADER_LENGTH")?))}else{c.method(c.global("Math"),S("min"),&[c.get(v_reply_554.get(),D(3.0))?,D(c.num(c.load("m_compx_codec",super::m_compx_codec::init,"COMPX_PACKET_LENGTH")?)-c.num(c.load("m_compx_codec",super::m_compx_codec::init,"COMPX_HEADER_LENGTH")?))])?}});
store(&v_payload_557,c.method(v_reply_554.get(),S("slice"),&[c.load("m_compx_codec",super::m_compx_codec::init,"COMPX_HEADER_LENGTH")?,c.add(c.load("m_compx_codec",super::m_compx_codec::init,"COMPX_HEADER_LENGTH")?,v_length_556.get())])?);
if c.truth({let left=B(!c.truth(c.get(v_spec_546.get(),S("matchesReply"))?));if !c.truth(left){c.method(v_spec_546.get(),S("matchesReply"),&[v_payload_557.get()])?}else{left}}){return Ok(v_payload_557.get());}
}}
store(&v_echoed_555,B(c.eq(c.get(v_reply_554.get(),D(0.0))?,c.get(c.load("m_compx_codec",super::m_compx_codec::init,"COMPX_STATUS")?,S("request"))?)));
if c.truth({let left={let left={let left=B(!c.truth(v_echoed_555.get()));if c.truth(left){B(!c.eq(c.get(v_reply_554.get(),D(0.0))?,c.get(c.load("m_compx_codec",super::m_compx_codec::init,"COMPX_STATUS")?,S("pending"))?))}else{left}};if c.truth(left){B(!c.eq(c.get(v_reply_554.get(),D(0.0))?,c.get(c.load("m_compx_codec",super::m_compx_codec::init,"COMPX_STATUS")?,S("busy"))?))}else{left}};if c.truth(left){B(!c.eq(c.get(v_reply_554.get(),D(0.0))?,c.get(c.load("m_compx_codec",super::m_compx_codec::init,"COMPX_STATUS")?,S("ok"))?))}else{left}}){{

return Err(c.new_(c.global("Error"),&[c.method(this,S("describe"),&[v_spec_546.get(),c.concat(&[S("returned an unexpected status 0x"),c.method(c.get(v_reply_554.get(),D(0.0))?,S("toString"),&[D(16.0)])?,S("")])])?])?);
}}
let _=c.wait(c.method(this,S("delay"),&[{if c.truth({let left=v_echoed_555.get();if !c.truth(left){B(c.cmp(v_attempt_553.get(),c.load("m_drivers_lamzu_hid",super::m_drivers_lamzu_hid::init,"QUICK_ATTEMPTS")?)<0.0)}else{left}}){c.load("m_drivers_lamzu_hid",super::m_drivers_lamzu_hid::init,"RESPONSE_DELAY_MS")?}else{c.load("m_drivers_lamzu_hid",super::m_drivers_lamzu_hid::init,"WAKE_DELAY_MS")?}}])?)?;
}}let _={let old=v_attempt_553.get();let new=c.add(old,D(1.0));store(&v_attempt_553,new);new};}}
return Err(c.new_(c.global("Error"),&[c.method(this,S("describe"),&[v_spec_546.get(),S("got no answer — the mouse may be asleep or out of range")])?])?);
}
Ok(U)
}
// callback @ 984
fn v_callback_562(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_value_563=Cell::new(U);
store(&v_value_563,arg(args,0));
Ok(c.concat(&[S("0x"),c.method(c.method(v_value_563.get(),S("toString"),&[D(16.0)])?,S("padStart"),&[D(2.0),S("0")])?,S("")]))
}
// LamzuHidClient_describe @ 983
fn v_LamzuHidClient_describe_558(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_spec_559=Cell::new(U);
let v_problem_560=Cell::new(U);
store(&v_spec_559,arg(args,0));
store(&v_problem_560,arg(args,1));
{
let v_hex_561=Cell::new(U);
store(&v_hex_561,c.func(v_callback_562,false,Some(this),&[]));
return Ok(c.concat(&[S("Page "),c.call(v_hex_561.get(),U,&[c.get(v_spec_559.get(),S("page"))?])?,S(" command "),c.call(v_hex_561.get(),U,&[c.get(v_spec_559.get(),S("command"))?])?,S(" "),v_problem_560.get(),S(".")]));
}
Ok(U)
}
// LamzuHidClient_decodeDpiStages @ 987
fn v_LamzuHidClient_decodeDpiStages_564(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_payload_565=Cell::new(U);
store(&v_payload_565,arg(args,0));
{

return Ok(c.call(c.load("m_compx_codec",super::m_compx_codec::init,"compaxDecodeDpiStages")?,U,&[v_payload_565.get()])?);
}
Ok(U)
}
// LamzuHidClient_decodePollingRate @ 990
fn v_LamzuHidClient_decodePollingRate_566(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_value_567=Cell::new(U);
store(&v_value_567,arg(args,0));
{

return Ok(c.call(c.load("m_compx_codec",super::m_compx_codec::init,"compaxDecodePollingRate")?,U,&[c.load("m_lamzu_index",super::m_lamzu_index::init,"LAMZU_POLLING_RATES")?,v_value_567.get()])?);
}
Ok(U)
}
// LamzuHidClient_decodeLiftOffDistance @ 993
fn v_LamzuHidClient_decodeLiftOffDistance_568(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_value_569=Cell::new(U);
store(&v_value_569,arg(args,0));
{

return Ok(c.call(c.load("m_compx_codec",super::m_compx_codec::init,"compaxDecodeLiftOff")?,U,&[v_value_569.get()])?);
}
Ok(U)
}
// LamzuHidClient_decodeSleepTimeout @ 996
fn v_LamzuHidClient_decodeSleepTimeout_570(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_payload_571=Cell::new(U);
store(&v_payload_571,arg(args,0));
{

if c.truth(B(c.eq(c.method(this,S("deviceBrand"),&[])?,S("LunaFury")))){return Ok(c.call(c.load("m_lamzu_lunafury_power",super::m_lamzu_lunafury_power::init,"lunafuryDecodeSleep")?,U,&[v_payload_571.get()])?);}
return Ok(c.call(c.load("m_compx_codec",super::m_compx_codec::init,"compaxDecodeSleep")?,U,&[v_payload_571.get(),c.load("m_drivers_lamzu_hid",super::m_drivers_lamzu_hid::init,"SLEEP_DISABLED_MIN")?])?);
}
Ok(U)
}
// callback @ 1002
fn v_callback_577(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(Null)
}
// callback @ 1002
fn v_callback_576(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(c.method(c.method(this,S("request"),&[c.get(c.load("m_drivers_lamzu_hid",super::m_drivers_lamzu_hid::init,"READ")?,S("pairedProduct"))?])?,S("catch"),&[c.func(v_callback_577,false,Some(this),&[])])?)
}
// LamzuHidClient_readPairedProduct @ 1001
fn v_LamzuHidClient_readPairedProduct_572(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_reply_573=Cell::new(U);
let v_vendorId_574=Cell::new(U);
let v_productId_575=Cell::new(U);
store(&v_reply_573,c.wait(c.method(this,S("once"),&[S("pairedProduct"),c.func(v_callback_576,false,Some(this),&[])])?)?);
if c.truth({let left=B(!c.truth(v_reply_573.get()));if !c.truth(left){B(c.cmp(c.get(v_reply_573.get(),S("length"))?,D(6.0))<0.0)}else{left}}){return Ok(U);}
store(&v_vendorId_574,D((c.int(D((c.int(c.get(v_reply_573.get(),D(2.0))?)<<(c.int(D(8.0))&31))as f64))|c.int(c.get(v_reply_573.get(),D(3.0))?))as f64));
store(&v_productId_575,D((c.int(D((c.int(c.get(v_reply_573.get(),D(4.0))?)<<(c.int(D(8.0))&31))as f64))|c.int(c.get(v_reply_573.get(),D(5.0))?))as f64));
if c.truth(c.call(c.load("m_lamzu_index",super::m_lamzu_index::init,"lamzuProduct")?,U,&[v_vendorId_574.get(),v_productId_575.get()])?){{

let _={let obj=this;let key=S("pairedVendorId");c.set(obj,key,v_vendorId_574.get())?};
let _={let obj=this;let key=S("pairedProductId");c.set(obj,key,v_productId_575.get())?};
}}
}
Ok(U)
}
// callback @ 1014
fn v_callback_581(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_payload_582=Cell::new(U);
store(&v_payload_582,arg(args,0));
Ok({let left=B(c.cmp(c.get(v_payload_582.get(),S("length"))?,D(3.0))>=0.0);if c.truth(left){B(c.eq(c.get(v_payload_582.get(),D(0.0))?,D(1.0)))}else{left}})
}
// LamzuHidClient_readReceiverLight @ 1012
fn v_LamzuHidClient_readReceiverLight_578(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_attempts_579=Cell::new(U);
store(&v_attempts_579,arg(args,0));
{

return Ok(c.method(this,S("request"),&[{let v_obj_580=c.obj(&[]);c.copy(v_obj_580,c.call(c.load("m_lamzu_lunafury_power",super::m_lamzu_lunafury_power::init,"lunafuryReadReceiverLight")?,U,&[c.get(c.get(this,S("device"))?,S("productId"))?])?)?;
c.set(v_obj_580,S("attempts"),v_attempts_579.get())?;
c.set(v_obj_580,S("matchesReply"),c.func(v_callback_581,false,Some(this),&[]))?;v_obj_580}])?);
}
Ok(U)
}
// callback @ 1019
fn v_callback_586(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_spec_585=caps[0];
let v_mode_584=caps[1];


{
let v_confirmed_587=Cell::new(U);
if c.truth(B(c.eq(c.call(c.load("m_lamzu_lunafury_power",super::m_lamzu_lunafury_power::init,"lunafuryDecodeReceiverLight")?,U,&[c.wait(c.method(this,S("readReceiverLight"),&[])?)?])?,U))){{

return Err(c.new_(c.global("Error"),&[S("The receiver did not report a supported light mode.")])?);
}}
let _=c.wait(c.method(this,S("request"),&[c.val(v_spec_585)])?)?;
store(&v_confirmed_587,c.call(c.load("m_lamzu_lunafury_power",super::m_lamzu_lunafury_power::init,"lunafuryDecodeReceiverLight")?,U,&[c.wait(c.method(this,S("readReceiverLight"),&[])?)?])?);
if c.truth(B(!c.eq(v_confirmed_587.get(),c.val(v_mode_584)))){return Err(c.new_(c.global("Error"),&[S("The receiver did not confirm the light mode.")])?);}
let _=c.method(this,S("patchLunaFury"),&[c.obj(&[(S("receiverLightMode"),v_confirmed_587.get())])])?;
return Ok(v_confirmed_587.get());
}
Ok(U)
}
// LamzuHidClient_setLunaFuryReceiverLightMode @ 1016
fn v_LamzuHidClient_setLunaFuryReceiverLightMode_583(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_mode_584=c.slot(U);
c.assign(v_mode_584,arg(args,0));
{
let v_spec_585=c.slot(U);
let _=c.method(this,S("requireLunaFury"),&[])?;
c.assign(v_spec_585,c.call(c.load("m_lamzu_lunafury_power",super::m_lamzu_lunafury_power::init,"lunafuryWriteReceiverLight")?,U,&[c.get(c.get(this,S("device"))?,S("productId"))?,c.val(v_mode_584)])?);
return Ok(c.method(this,S("onboardOperation"),&[c.func(v_callback_586,true,Some(this),&[v_spec_585,v_mode_584])])?);
}
Ok(U)
}
// LamzuHidClient_decodeFirmware @ 1032
fn v_LamzuHidClient_decodeFirmware_588(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_label_589=Cell::new(U);
let v_payload_590=Cell::new(U);
store(&v_label_589,arg(args,0));
store(&v_payload_590,arg(args,1));
{

return Ok(c.call(c.load("m_compx_codec",super::m_compx_codec::init,"compaxDecodeFirmware")?,U,&[v_label_589.get(),v_payload_590.get()])?);
}
Ok(U)
}
// LamzuHidClient_copyDataView @ 1035
fn v_LamzuHidClient_copyDataView_591(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_view_592=Cell::new(U);
store(&v_view_592,arg(args,0));
{

return Ok(c.new_(c.global("Uint8Array"),&[c.method(c.get(v_view_592.get(),S("buffer"))?,S("slice"),&[c.get(v_view_592.get(),S("byteOffset"))?,c.add(c.get(v_view_592.get(),S("byteOffset"))?,c.get(v_view_592.get(),S("byteLength"))?)])?])?);
}
Ok(U)
}
// callback @ 1039
fn v_callback_595(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_milliseconds_594=caps[0];
let v_resolve_596=Cell::new(U);
store(&v_resolve_596,arg(args,0));
Ok(c.method(c.global("window"),S("setTimeout"),&[v_resolve_596.get(),c.val(v_milliseconds_594)])?)
}
// LamzuHidClient_delay @ 1038
fn v_LamzuHidClient_delay_593(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_milliseconds_594=c.slot(U);
c.assign(v_milliseconds_594,arg(args,0));
{

return Ok(c.new_(c.global("Promise"),&[c.func(v_callback_595,false,Some(this),&[v_milliseconds_594])])?);
}
Ok(U)
}
// LamzuHidClient_fields @ 0
fn v_LamzuHidClient_fields_597(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

let _={let obj=this;let key=S("canDisableSleep");c.set(obj,key,B(false))?};
let _={let obj=this;let key=S("queue");c.set(obj,key,c.method(c.global("Promise"),S("resolve"),&[])?)?};
let _={let obj=this;let key=S("staticReads");c.set(obj,key,c.new_(c.global("Map"),&[])?)?};
let _={let obj=this;let key=S("lastStatus");c.set(obj,key,Null)?};
let _={let obj=this;let key=S("notifier");c.set(obj,key,Null)?};
let _={let obj=this;let key=S("notifyListener");c.set(obj,key,Null)?};
let _={let obj=this;let key=S("activeProfile");c.set(obj,key,D(1.0))?};
let _={let obj=this;let key=S("onboardQueue");c.set(obj,key,c.method(c.global("Promise"),S("resolve"),&[])?)?};
let _={let obj=this;let key=S("pairedProductId");c.set(obj,key,Null)?};
let _={let obj=this;let key=S("pairedVendorId");c.set(obj,key,Null)?};
let _={let obj=this;let key=S("device");c.set(obj,key,U)?};
}
Ok(U)
}
