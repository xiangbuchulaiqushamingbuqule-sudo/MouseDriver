// Native Rust port of @openmouse/protocol 0.92.0. AGPL-3.0-or-later. See tools/translate.mjs.
// drivers/endgame/egg-op1-hid.js
use crate::*;
pub(super) fn init(c:&Ctx)->R{
let this=U;
c.define("m_drivers_endgame_egg_op1_hid","STATUS_OK",D(1.0));
c.define("m_drivers_endgame_egg_op1_hid","STATUS_BUSY",D(3.0));
c.define("m_drivers_endgame_egg_op1_hid","FILTER",c.obj(&[(S("slamclick"),D(1.0)),
(S("motionJitter"),D(16.0))]));
c.define("m_drivers_endgame_egg_op1_hid","BUTTON_CONFIG_SIZE",D(7.0));
c.define("m_drivers_endgame_egg_op1_hid","SPDT",c.obj(&[(S("Off"),D(8.0)),
(S("GX Safe"),D(240.0)),
(S("GX Speed"),D(241.0))]));
c.define("m_drivers_endgame_egg_op1_hid","EGG_BUTTON_NAMES",c.list(&[S("Left"),S("Right"),S("Middle"),S("Forward"),S("Back"),S("Wheel Up"),S("Wheel Down")]));
c.define("m_drivers_endgame_egg_op1_hid","EGG_BUTTON_MAPPINGS",c.list(&[S("Left Click"),S("Right Click"),S("Middle Click"),S("Back"),S("Forward"),S("Scroll Up"),S("Scroll Down"),S("CPI Cycle"),S("Disabled")]));
c.define("m_drivers_endgame_egg_op1_hid","EggOp1HidClient",{let class=c.class("EggOp1HidClient",U,c.func(v_EggOp1HidClient_fields_368,false,None,&[]),c.func(v_EggOp1HidClient_constructor_1,false,None,&[]),&[(true,false,"isSupported",c.func(v_EggOp1HidClient_isSupported_3,false,None,&[])),
(true,false,"collectionHasFeatureReport",c.func(v_EggOp1HidClient_collectionHasFeatureReport_5,false,None,&[])),
(false,false,"open",c.func(v_EggOp1HidClient_open_12,true,None,&[])),
(false,false,"describeCollections",c.func(v_EggOp1HidClient_describeCollections_13,false,None,&[])),
(false,false,"getDpiOptions",c.func(v_EggOp1HidClient_getDpiOptions_19,false,None,&[])),
(false,false,"clampDpi",c.func(v_EggOp1HidClient_clampDpi_20,false,None,&[])),
(false,false,"readStatus",c.func(v_EggOp1HidClient_readStatus_22,true,None,&[])),
(false,false,"setDpi",c.func(v_EggOp1HidClient_setDpi_50,true,None,&[])),
(false,false,"supportedPollingRates",c.func(v_EggOp1HidClient_supportedPollingRates_61,false,None,&[])),
(false,false,"setPollingRate",c.func(v_EggOp1HidClient_setPollingRate_65,true,None,&[])),
(false,false,"setLiftOffDistance",c.func(v_EggOp1HidClient_setLiftOffDistance_72,true,None,&[])),
(false,false,"setEggLodIndex",c.func(v_EggOp1HidClient_setEggLodIndex_82,true,None,&[])),
(false,false,"setGlassMode",c.func(v_EggOp1HidClient_setGlassMode_90,true,None,&[])),
(false,false,"setSensorAngleTuning",c.func(v_EggOp1HidClient_setSensorAngleTuning_97,true,None,&[])),
(false,false,"setForceMaxSensorFps",c.func(v_EggOp1HidClient_setForceMaxSensorFps_103,true,None,&[])),
(false,false,"setLedLiftOffDisabled",c.func(v_EggOp1HidClient_setLedLiftOffDisabled_105,true,None,&[])),
(false,false,"setMotionSync",c.func(v_EggOp1HidClient_setMotionSync_110,true,None,&[])),
(false,false,"setAngleSnapping",c.func(v_EggOp1HidClient_setAngleSnapping_113,true,None,&[])),
(false,false,"setRippleControl",c.func(v_EggOp1HidClient_setRippleControl_115,true,None,&[])),
(false,false,"setCpiDownshift",c.func(v_EggOp1HidClient_setCpiDownshift_117,true,None,&[])),
(false,false,"setSmoothingTuning",c.func(v_EggOp1HidClient_setSmoothingTuning_122,true,None,&[])),
(false,false,"setSlamclickFilter",c.func(v_EggOp1HidClient_setSlamclickFilter_127,true,None,&[])),
(false,false,"setMotionJitterFilter",c.func(v_EggOp1HidClient_setMotionJitterFilter_129,true,None,&[])),
(false,false,"setSpdtMode",c.func(v_EggOp1HidClient_setSpdtMode_131,true,None,&[])),
(false,false,"setCpiLevels",c.func(v_EggOp1HidClient_setCpiLevels_139,true,None,&[])),
(false,false,"setCpiStage",c.func(v_EggOp1HidClient_setCpiStage_144,true,None,&[])),
(false,false,"setCustomPollingDivider",c.func(v_EggOp1HidClient_setCustomPollingDivider_152,true,None,&[])),
(false,false,"setMulticlickFilter",c.func(v_EggOp1HidClient_setMulticlickFilter_157,true,None,&[])),
(false,false,"setButtonMapping",c.func(v_EggOp1HidClient_setButtonMapping_164,true,None,&[])),
(false,false,"setLeftHanded",c.func(v_EggOp1HidClient_setLeftHanded_174,true,None,&[])),
(false,false,"factoryReset",c.func(v_EggOp1HidClient_factoryReset_179,true,None,&[])),
(false,false,"close",c.func(v_EggOp1HidClient_close_181,true,None,&[])),
(false,false,"assertCpi",c.func(v_EggOp1HidClient_assertCpi_182,false,None,&[])),
(false,false,"assertV2SensorControl",c.func(v_EggOp1HidClient_assertV2SensorControl_184,false,None,&[])),
(false,false,"angleTuningOffset",c.func(v_EggOp1HidClient_angleTuningOffset_186,false,None,&[])),
(false,false,"lodBase",c.func(v_EggOp1HidClient_lodBase_187,false,None,&[])),
(false,false,"encodeLodValue",c.func(v_EggOp1HidClient_encodeLodValue_189,false,None,&[])),
(false,false,"decodeLodIndex",c.func(v_EggOp1HidClient_decodeLodIndex_192,false,None,&[])),
(false,false,"hasMotionJitterFilter",c.func(v_EggOp1HidClient_hasMotionJitterFilter_196,false,None,&[])),
(false,false,"is4kV2",c.func(v_EggOp1HidClient_is4kV2_197,false,None,&[])),
(false,false,"decodeInt8",c.func(v_EggOp1HidClient_decodeInt8_198,false,None,&[])),
(false,false,"setBoolean",c.func(v_EggOp1HidClient_setBoolean_200,true,None,&[])),
(false,false,"setFilterFlag",c.func(v_EggOp1HidClient_setFilterFlag_207,true,None,&[])),
(false,false,"decodeSpdtMode",c.func(v_EggOp1HidClient_decodeSpdtMode_214,false,None,&[])),
(false,false,"configIsLeftHanded",c.func(v_EggOp1HidClient_configIsLeftHanded_216,false,None,&[])),
(false,false,"decodePhysicalButtonAction",c.func(v_EggOp1HidClient_decodePhysicalButtonAction_219,false,None,&[])),
(false,false,"decodeActionAt",c.func(v_EggOp1HidClient_decodeActionAt_224,false,None,&[])),
(false,false,"writePhysicalButtonAction",c.func(v_EggOp1HidClient_writePhysicalButtonAction_227,false,None,&[])),
(false,false,"writeActionAt",c.func(v_EggOp1HidClient_writeActionAt_233,false,None,&[])),
(false,false,"genericLod",c.func(v_EggOp1HidClient_genericLod_239,false,None,&[])),
(false,false,"updateConfig",c.func(v_EggOp1HidClient_updateConfig_241,false,None,&[])),
(false,false,"readConfig",c.func(v_EggOp1HidClient_readConfig_246,false,None,&[])),
(false,false,"readConfigRaw",c.func(v_EggOp1HidClient_readConfigRaw_248,true,None,&[])),
(false,false,"writeConfigRaw",c.func(v_EggOp1HidClient_writeConfigRaw_259,true,None,&[])),
(false,false,"writeConfigBlocks",c.func(v_EggOp1HidClient_writeConfigBlocks_267,true,None,&[])),
(false,false,"readFirmware",c.func(v_EggOp1HidClient_readFirmware_286,false,None,&[])),
(false,false,"identifyPairedMouse",c.func(v_EggOp1HidClient_identifyPairedMouse_293,true,None,&[])),
(false,false,"sendCommand",c.func(v_EggOp1HidClient_sendCommand_299,true,None,&[])),
(false,false,"sendFeatureRecovering",c.func(v_EggOp1HidClient_sendFeatureRecovering_306,true,None,&[])),
(false,false,"pollCommandOk",c.func(v_EggOp1HidClient_pollCommandOk_313,true,None,&[])),
(false,false,"receiveFeature",c.func(v_EggOp1HidClient_receiveFeature_319,true,None,&[])),
(false,false,"normalizeFeature",c.func(v_EggOp1HidClient_normalizeFeature_329,false,None,&[])),
(false,false,"isValidConfig",c.func(v_EggOp1HidClient_isValidConfig_334,false,None,&[])),
(false,false,"featurePayloadLength",c.func(v_EggOp1HidClient_featurePayloadLength_340,false,None,&[])),
(false,false,"decodePollingRate",c.func(v_EggOp1HidClient_decodePollingRate_358,false,None,&[])),
(false,false,"run",c.func(v_EggOp1HidClient_run_360,false,None,&[])),
(false,false,"delay",c.func(v_EggOp1HidClient_delay_364,false,None,&[]))]);class});
Ok(U)
}
// EggOp1HidClient_constructor @ 39
fn v_EggOp1HidClient_constructor_1(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_2=Cell::new(U);
store(&v_device_2,arg(args,0));
{

let _={let obj=this;let key=S("device");c.set(obj,key,v_device_2.get())?};
let _={let obj=this;let key=S("profile");c.set(obj,key,c.call(c.load("m_endgame_gear_op1",super::m_endgame_gear_op1::init,"eggProfileForPid")?,U,&[c.get(v_device_2.get(),S("productId"))?])?)?};
let _={let obj=this;let key=S("modelKnown");c.set(obj,key,B(!c.eq(c.get(v_device_2.get(),S("productId"))?,c.load("m_endgame_gear_op1",super::m_endgame_gear_op1::init,"EGG_4K_DONGLE_PID")?)))?};
}
Ok(U)
}
// EggOp1HidClient_isSupported @ 44
fn v_EggOp1HidClient_isSupported_3(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_4=Cell::new(U);
store(&v_device_4,arg(args,0));
{

return Ok({let left={let left=B(c.eq(c.get(v_device_4.get(),S("vendorId"))?,c.load("m_endgame_gear_op1",super::m_endgame_gear_op1::init,"EGG_VENDOR_ID")?));if c.truth(left){c.method(c.load("m_endgame_gear_op1",super::m_endgame_gear_op1::init,"EGG_DEVICE_PROFILES")?,S("has"),&[c.get(v_device_4.get(),S("productId"))?])?}else{left}};if c.truth(left){c.method(this,S("collectionHasFeatureReport"),&[c.get(v_device_4.get(),S("collections"))?,c.get(c.load("m_endgame_gear_op1",super::m_endgame_gear_op1::init,"EGG_REPORT")?,S("command"))?])?}else{left}});
}
Ok(U)
}
// callback @ 50
fn v_callback_10(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_reportId_7=caps[0];
let v_report_11=Cell::new(U);
store(&v_report_11,arg(args,0));
Ok(B(c.eq(c.get(v_report_11.get(),S("reportId"))?,c.val(v_reportId_7))))
}
// callback @ 50
fn v_callback_8(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_reportId_7=caps[0];
let v_collection_9=Cell::new(U);
store(&v_collection_9,arg(args,0));
Ok({let left=c.method({let left=c.get(v_collection_9.get(),S("featureReports"))?;if left.nil(){c.list(&[])}else{left}},S("some"),&[c.func(v_callback_10,false,Some(this),&[v_reportId_7])])?;if !c.truth(left){c.method(this,S("collectionHasFeatureReport"),&[{let left=c.get(v_collection_9.get(),S("children"))?;if left.nil(){c.list(&[])}else{left}},c.val(v_reportId_7)])?}else{left}})
}
// EggOp1HidClient_collectionHasFeatureReport @ 49
fn v_EggOp1HidClient_collectionHasFeatureReport_5(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_collections_6=Cell::new(U);
let v_reportId_7=c.slot(U);
store(&v_collections_6,arg(args,0));
c.assign(v_reportId_7,arg(args,1));
{

return Ok(c.method({let left=v_collections_6.get();if left.nil(){c.list(&[])}else{left}},S("some"),&[c.func(v_callback_8,false,Some(this),&[v_reportId_7])])?);
}
Ok(U)
}
// EggOp1HidClient_open @ 53
fn v_EggOp1HidClient_open_12(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

if c.truth(B(!c.truth(c.get(c.get(this,S("device"))?,S("opened"))?))){let _=c.wait(c.method(c.get(this,S("device"))?,S("open"),&[])?)?;}
let _={let obj=this;let key=S("configPayloadLength");c.set(obj,key,c.method(this,S("featurePayloadLength"),&[c.get(c.load("m_endgame_gear_op1",super::m_endgame_gear_op1::init,"EGG_REPORT")?,S("config"))?,D(c.num(c.load("m_endgame_gear_op1",super::m_endgame_gear_op1::init,"EGG_CONFIG_SIZE")?)-c.num(D(1.0)))])?)?};
let _={let obj=this;let key=S("commandPayloadLength");c.set(obj,key,c.method(this,S("featurePayloadLength"),&[c.get(c.load("m_endgame_gear_op1",super::m_endgame_gear_op1::init,"EGG_REPORT")?,S("command"))?,D(c.num(c.load("m_endgame_gear_op1",super::m_endgame_gear_op1::init,"EGG_COMMAND_SIZE")?)-c.num(D(1.0)))])?)?};
let _=c.method(c.get(this,S("device"))?,S("removeEventListener"),&[S("inputreport"),c.get(this,S("onInputReport"))?])?;
let _=c.method(c.get(this,S("device"))?,S("addEventListener"),&[S("inputreport"),c.get(this,S("onInputReport"))?])?;
}
Ok(U)
}
// callback @ 63
fn v_callback_17(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_report_18=Cell::new(U);
store(&v_report_18,arg(args,0));
Ok(c.concat(&[S("0x"),c.method(c.get(v_report_18.get(),S("reportId"))?,S("toString"),&[D(16.0)])?,S("")]))
}
// callback @ 62
fn v_callback_14(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_collection_15=Cell::new(U);
store(&v_collection_15,arg(args,0));
{
let v_reports_16=Cell::new(U);
store(&v_reports_16,c.method({let left=c.get(v_collection_15.get(),S("featureReports"))?;if left.nil(){c.list(&[])}else{left}},S("map"),&[c.func(v_callback_17,false,Some(this),&[])])?);
return Ok(c.concat(&[S("usage 0x"),c.method(c.get(v_collection_15.get(),S("usagePage"))?,S("toString"),&[D(16.0)])?,S(":0x"),c.method(c.get(v_collection_15.get(),S("usage"))?,S("toString"),&[D(16.0)])?,S(" · feature "),{let left=c.method(v_reports_16.get(),S("join"),&[S(", ")])?;if !c.truth(left){S("none")}else{left}},S("")]));
}
Ok(U)
}
// EggOp1HidClient_describeCollections @ 61
fn v_EggOp1HidClient_describeCollections_13(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok({let left=c.method(c.method({let left=c.get(c.get(this,S("device"))?,S("collections"))?;if left.nil(){c.list(&[])}else{left}},S("map"),&[c.func(v_callback_14,false,Some(this),&[])])?,S("join"),&[S(" | ")])?;if !c.truth(left){S("No HID collections reported")}else{left}});
}
Ok(U)
}
// EggOp1HidClient_getDpiOptions @ 67
fn v_EggOp1HidClient_getDpiOptions_19(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.call(c.load("m_endgame_gear_op1",super::m_endgame_gear_op1::init,"eggDpiOptions")?,U,&[c.get(this,S("profile"))?])?);
}
Ok(U)
}
// EggOp1HidClient_clampDpi @ 70
fn v_EggOp1HidClient_clampDpi_20(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_dpi_21=Cell::new(U);
store(&v_dpi_21,arg(args,0));
{

return Ok(c.call(c.load("m_endgame_gear_op1",super::m_endgame_gear_op1::init,"eggClampCpi")?,U,&[c.get(this,S("profile"))?,v_dpi_21.get()])?);
}
Ok(U)
}
// callback @ 77
fn v_callback_34(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(U)
}
// callback @ 77
fn v_callback_35(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(c.method(this,S("identifyPairedMouse"),&[])?)
}
// callback @ 88
fn v_callback_36(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(Null)
}
// callback @ 96
fn v_callback_37(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_config_23=caps[0];
let v_leftHanded_32=caps[1];
let v___38=Cell::new(U);
let v_index_39=Cell::new(U);
store(&v___38,arg(args,0));
store(&v_index_39,arg(args,1));
Ok(c.method(this,S("decodePhysicalButtonAction"),&[c.val(v_config_23),v_index_39.get(),c.val(v_leftHanded_32)])?)
}
// callback @ 123
fn v_callback_40(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_config_23=caps[0];
let v___41=Cell::new(U);
let v_level_42=Cell::new(U);
store(&v___41,arg(args,0));
store(&v_level_42,arg(args,1));
{
let v_offset_43=Cell::new(U);
store(&v_offset_43,c.add(c.get(c.load("m_endgame_gear_op1",super::m_endgame_gear_op1::init,"EGG_OFFSET")?,S("firstCpiSplit"))?,D(c.num(v_level_42.get())*c.num(D(5.0)))));
return Ok(c.obj(&[(S("x"),c.call(c.load("m_endgame_gear_op1",super::m_endgame_gear_op1::init,"eggReadUint16LE")?,U,&[c.val(v_config_23),c.add(v_offset_43.get(),D(1.0))])?),
(S("y"),c.call(c.load("m_endgame_gear_op1",super::m_endgame_gear_op1::init,"eggReadUint16LE")?,U,&[c.val(v_config_23),c.add(v_offset_43.get(),D(3.0))])?)]));
}
Ok(U)
}
// callback @ 152
fn v_callback_45(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_config_23=caps[0];
let v___46=Cell::new(U);
let v_index_47=Cell::new(U);
store(&v___46,arg(args,0));
store(&v_index_47,arg(args,1));
{
let v_offset_48=Cell::new(U);
let v_value_49=Cell::new(U);
store(&v_offset_48,c.call(c.load("m_endgame_gear_op1",super::m_endgame_gear_op1::init,"eggButtonControlOffset")?,U,&[v_index_47.get()])?);
if c.truth(B(c.eq(v_offset_48.get(),Null))){return Err(c.new_(c.global("Error"),&[c.concat(&[S("Missing multiclick offset for button "),v_index_47.get(),S(".")])])?);}
store(&v_value_49,c.get(c.val(v_config_23),v_offset_48.get())?);
return Ok({if c.truth(B(c.cmp(v_value_49.get(),D(240.0))>=0.0)){D(8.0)}else{v_value_49.get()}});
}
Ok(U)
}
// EggOp1HidClient_readStatus @ 73
fn v_EggOp1HidClient_readStatus_22(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_config_23=c.slot(U);
let v_cpiLevels_24=Cell::new(U);
let v_dpi_25=Cell::new(U);
let v_dpiY_26=Cell::new(U);
let v_glassMode_27=Cell::new(U);
let v_lodOptions_28=Cell::new(U);
let v_decodedLod_29=Cell::new(U);
let v_lodIndex_30=Cell::new(U);
let v_handedBytes_31=Cell::new(U);
let v_leftHanded_32=c.slot(U);
let v_buttonActions_33=Cell::new(U);
c.assign(v_config_23,c.wait(c.method(this,S("readConfig"),&[])?)?);
if c.truth(B(!c.truth(c.get(this,S("modelKnown"))?))){let _=c.wait(c.method(c.method(this,S("run"),&[c.func(v_callback_35,false,Some(this),&[])])?,S("catch"),&[c.func(v_callback_34,false,Some(this),&[])])?)?;}
store(&v_cpiLevels_24,c.method(c.global("Math"),S("min"),&[c.method(c.global("Math"),S("max"),&[c.get(c.val(v_config_23),c.get(c.load("m_endgame_gear_op1",super::m_endgame_gear_op1::init,"EGG_OFFSET")?,S("cpiLevels"))?)?,D(1.0)])?,D(4.0)])?);
store(&v_dpi_25,c.call(c.load("m_endgame_gear_op1",super::m_endgame_gear_op1::init,"eggReadUint16LE")?,U,&[c.val(v_config_23),c.add(c.get(c.load("m_endgame_gear_op1",super::m_endgame_gear_op1::init,"EGG_OFFSET")?,S("firstCpiSplit"))?,D(1.0))])?);
store(&v_dpiY_26,c.call(c.load("m_endgame_gear_op1",super::m_endgame_gear_op1::init,"eggReadUint16LE")?,U,&[c.val(v_config_23),c.add(c.get(c.load("m_endgame_gear_op1",super::m_endgame_gear_op1::init,"EGG_OFFSET")?,S("firstCpiSplit"))?,D(3.0))])?);
if c.truth({let left=B(!c.truth(c.call(c.load("m_endgame_gear_op1",super::m_endgame_gear_op1::init,"eggIsValidCpi")?,U,&[c.get(this,S("profile"))?,v_dpi_25.get()])?));if !c.truth(left){B(!c.truth(c.call(c.load("m_endgame_gear_op1",super::m_endgame_gear_op1::init,"eggIsValidCpi")?,U,&[c.get(this,S("profile"))?,v_dpiY_26.get()])?))}else{left}}){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("The mouse reported an unsupported X "),v_dpi_25.get(),S(" / Y "),v_dpiY_26.get(),S(" CPI value.")])])?);
}}
if c.truth(B(c.eq(c.get(this,S("firmwareVersion"))?,U))){{

let _={let obj=this;let key=S("firmwareVersion");c.set(obj,key,c.wait(c.method(c.method(this,S("readFirmware"),&[])?,S("catch"),&[c.func(v_callback_36,false,Some(this),&[])])?)?)?};
}}
store(&v_glassMode_27,{let left=B(!c.eq(c.get(c.get(this,S("profile"))?,S("lodGlass"))?,Null));if c.truth(left){B(!c.eq(c.get(c.val(v_config_23),c.get(c.load("m_endgame_gear_op1",super::m_endgame_gear_op1::init,"EGG_OFFSET")?,S("glassMode"))?)?,D(0.0)))}else{left}});
store(&v_lodOptions_28,c.call(c.load("m_endgame_gear_op1",super::m_endgame_gear_op1::init,"eggLodOptions")?,U,&[c.get(this,S("profile"))?,v_glassMode_27.get()])?);
store(&v_decodedLod_29,c.method(this,S("decodeLodIndex"),&[c.get(c.val(v_config_23),c.get(c.load("m_endgame_gear_op1",super::m_endgame_gear_op1::init,"EGG_OFFSET")?,S("lod"))?)?,v_glassMode_27.get()])?);
store(&v_lodIndex_30,{if c.truth(B(c.cmp(v_decodedLod_29.get(),D(0.0))>=0.0)){v_decodedLod_29.get()}else{D(1.0)}});
store(&v_handedBytes_31,c.method(c.global("Array"),S("from"),&[c.method(c.val(v_config_23),S("slice"),&[c.get(c.load("m_endgame_gear_op1",super::m_endgame_gear_op1::init,"EGG_OFFSET")?,S("handedButton"))?,c.add(c.get(c.load("m_endgame_gear_op1",super::m_endgame_gear_op1::init,"EGG_OFFSET")?,S("handedButton"))?,D(6.0))])?])?);
c.assign(v_leftHanded_32,{let left=B(!c.truth(c.call(c.load("m_endgame_gear_op1",super::m_endgame_gear_op1::init,"eggIsPlainLeftAction")?,U,&[v_handedBytes_31.get()])?));if c.truth(left){c.method(v_handedBytes_31.get(),S("some"),&[c.global("Boolean")])?}else{left}});
store(&v_buttonActions_33,c.method(c.load("m_drivers_endgame_egg_op1_hid",super::m_drivers_endgame_egg_op1_hid::init,"EGG_BUTTON_NAMES")?,S("map"),&[c.func(v_callback_37,false,Some(this),&[v_config_23,v_leftHanded_32])])?);
return Ok(c.obj(&[(S("brand"),S("Endgame Gear")),
(S("name"),c.get(c.get(this,S("profile"))?,S("name"))?),
(S("batteryPercent"),Null),
(S("batteryState"),S("Unknown")),
(S("dpi"),v_dpi_25.get()),
(S("dpiY"),v_dpiY_26.get()),
(S("supportsSeparateDpiAxes"),B(true)),
(S("pollingRateHz"),c.method(this,S("decodePollingRate"),&[c.get(c.val(v_config_23),c.get(c.load("m_endgame_gear_op1",super::m_endgame_gear_op1::init,"EGG_OFFSET")?,S("pollingDivider"))?)?])?),
(S("supportedPollingRates"),c.method(this,S("supportedPollingRates"),&[])?),
(S("activeProfile"),Null),
(S("connectionType"),S("Wired")),
(S("connectionDetail"),c.concat(&[S("Wired USB - PID 0x"),c.method(c.method(c.get(c.get(this,S("device"))?,S("productId"))?,S("toString"),&[D(16.0)])?,S("toUpperCase"),&[])?,S(" - "),c.method(c.get(c.get(this,S("profile"))?,S("sensorFamily"))?,S("toUpperCase"),&[])?,S("")])),
(S("motionSync"),B(!c.eq(c.get(c.val(v_config_23),c.get(c.load("m_endgame_gear_op1",super::m_endgame_gear_op1::init,"EGG_OFFSET")?,S("motionSync"))?)?,D(0.0)))),
(S("angleSnapping"),B(!c.eq(c.get(c.val(v_config_23),c.get(c.load("m_endgame_gear_op1",super::m_endgame_gear_op1::init,"EGG_OFFSET")?,S("angleSnapping"))?)?,D(0.0)))),
(S("rippleControl"),{if c.truth(c.get(c.get(this,S("profile"))?,S("advancedSmoothingTuning"))?){Null}else{B(!c.eq(c.get(c.val(v_config_23),c.get(c.load("m_endgame_gear_op1",super::m_endgame_gear_op1::init,"EGG_OFFSET")?,S("rippleControl"))?)?,D(0.0)))}}),
(S("slamclickFilter"),B(!c.eq(D((c.int(c.get(c.val(v_config_23),c.get(c.load("m_endgame_gear_op1",super::m_endgame_gear_op1::init,"EGG_OFFSET")?,S("filterFlags"))?)?)&c.int(c.get(c.load("m_drivers_endgame_egg_op1_hid",super::m_drivers_endgame_egg_op1_hid::init,"FILTER")?,S("slamclick"))?))as f64),D(0.0)))),
(S("motionJitterFilter"),{if c.truth(c.method(this,S("hasMotionJitterFilter"),&[])?){B(!c.eq(D((c.int(c.get(c.val(v_config_23),c.get(c.load("m_endgame_gear_op1",super::m_endgame_gear_op1::init,"EGG_OFFSET")?,S("filterFlags"))?)?)&c.int(c.get(c.load("m_drivers_endgame_egg_op1_hid",super::m_drivers_endgame_egg_op1_hid::init,"FILTER")?,S("motionJitter"))?))as f64),D(0.0)))}else{Null}}),
(S("leftSpdtMode"),c.method(this,S("decodeSpdtMode"),&[c.get(c.val(v_config_23),c.get(c.load("m_endgame_gear_op1",super::m_endgame_gear_op1::init,"EGG_OFFSET")?,S("firstButton"))?)?])?),
(S("rightSpdtMode"),c.method(this,S("decodeSpdtMode"),&[c.get(c.val(v_config_23),c.add(c.get(c.load("m_endgame_gear_op1",super::m_endgame_gear_op1::init,"EGG_OFFSET")?,S("firstButton"))?,c.load("m_drivers_endgame_egg_op1_hid",super::m_drivers_endgame_egg_op1_hid::init,"BUTTON_CONFIG_SIZE")?))?])?),
(S("eggCpiLevels"),v_cpiLevels_24.get()),
(S("eggCpiMin"),c.get(c.get(this,S("profile"))?,S("cpiMin"))?),
(S("eggCpiMax"),c.get(c.get(this,S("profile"))?,S("cpiMax"))?),
(S("eggCpiStepLow"),c.get(c.get(this,S("profile"))?,S("cpiStepLow"))?),
(S("eggCpiStepHigh"),c.get(c.get(this,S("profile"))?,S("cpiStepHigh"))?),
(S("eggCpiStages"),c.method(c.global("Array"),S("from"),&[c.obj(&[(S("length"),D(4.0))]),c.func(v_callback_40,false,Some(this),&[v_config_23])])?),
(S("eggPollingDivider"),{if c.truth(c.get(c.get(this,S("profile"))?,S("wireless4k"))?){U}else{c.get(c.val(v_config_23),c.get(c.load("m_endgame_gear_op1",super::m_endgame_gear_op1::init,"EGG_OFFSET")?,S("pollingDivider"))?)?}}),
(S("eggLodIndex"),v_lodIndex_30.get()),
(S("eggLodOptions"),c.list(&{let mut v_v_44=Vec::new();v_v_44.extend(c.items(v_lodOptions_28.get())?);v_v_44})),
(S("eggGlassMode"),v_glassMode_27.get()),
(S("eggSupportsGlassMode"),B(!c.eq(c.get(c.get(this,S("profile"))?,S("lodGlass"))?,Null))),
(S("eggMotionSyncAt8k"),c.get(c.get(this,S("profile"))?,S("motionSyncAt8k"))?),
(S("eggAngleTuning"),{if c.truth(B(c.eq(c.get(c.get(this,S("profile"))?,S("configFamily"))?,S("v2")))){c.method(this,S("decodeInt8"),&[c.get(c.val(v_config_23),c.method(this,S("angleTuningOffset"),&[])?)?])?}else{U}}),
(S("eggForceMaxFps"),{if c.truth(B(c.eq(c.get(c.get(this,S("profile"))?,S("configFamily"))?,S("v2")))){{if c.truth(c.get(c.get(this,S("profile"))?,S("wireless4k"))?){B(!c.eq(D((c.int(c.get(c.val(v_config_23),c.get(c.load("m_endgame_gear_op1",super::m_endgame_gear_op1::init,"EGG_OFFSET")?,S("filterFlags"))?)?)&c.int(c.get(c.load("m_endgame_gear_op1",super::m_endgame_gear_op1::init,"EGG_4K_OFFSET")?,S("forceMaxFpsFlag"))?))as f64),D(0.0)))}else{B(!c.eq(c.get(c.val(v_config_23),c.get(c.load("m_endgame_gear_op1",super::m_endgame_gear_op1::init,"EGG_OFFSET")?,S("forceMaxFps"))?)?,D(0.0)))}}}else{U}}),
(S("eggLedLiftOffDisabled"),{if c.truth(B(c.eq(c.get(c.get(this,S("profile"))?,S("configFamily"))?,S("v2")))){B(c.eq(c.get(c.val(v_config_23),c.get(c.load("m_endgame_gear_op1",super::m_endgame_gear_op1::init,"EGG_OFFSET")?,S("ledLiftOff"))?)?,D(0.0)))}else{U}}),
(S("eggCpiDownshift"),{if c.truth(c.get(c.get(this,S("profile"))?,S("advancedSmoothingTuning"))?){c.call(c.load("m_endgame_gear_op1",super::m_endgame_gear_op1::init,"eggDecodeCpiDownshift")?,U,&[c.get(c.val(v_config_23),c.get(c.load("m_endgame_gear_op1",super::m_endgame_gear_op1::init,"EGG_OFFSET")?,S("rippleControl"))?)?])?}else{U}}),
(S("eggSmoothingTuning"),{if c.truth(c.get(c.get(this,S("profile"))?,S("advancedSmoothingTuning"))?){c.call(c.load("m_endgame_gear_op1",super::m_endgame_gear_op1::init,"eggDecodeSmoothingTuning")?,U,&[c.get(c.val(v_config_23),c.get(c.load("m_endgame_gear_op1",super::m_endgame_gear_op1::init,"EGG_OFFSET")?,S("rippleControl"))?)?])?}else{U}}),
(S("eggSupportsV2SensorControls"),B(c.eq(c.get(c.get(this,S("profile"))?,S("configFamily"))?,S("v2")))),
(S("eggMulticlickFilters"),c.method(c.global("Array"),S("from"),&[c.obj(&[(S("length"),D(5.0))]),c.func(v_callback_45,false,Some(this),&[v_config_23])])?),
(S("eggButtonMappings"),c.method(v_buttonActions_33.get(),S("map"),&[c.load("m_endgame_gear_op1",super::m_endgame_gear_op1::init,"eggButtonActionLabel")?])?),
(S("eggButtonActions"),v_buttonActions_33.get()),
(S("eggLeftHanded"),c.val(v_leftHanded_32)),
(S("liftOffDistance"),c.method(this,S("genericLod"),&[c.get(v_lodOptions_28.get(),v_lodIndex_30.get())?])?),
(S("firmware"),{if c.truth(c.get(this,S("firmwareVersion"))?){c.list(&[c.concat(&[S("Firmware "),c.get(this,S("firmwareVersion"))?,S("")])])}else{c.list(&[S("Firmware unavailable")])}})]));
}
Ok(U)
}
// callback @ 168
fn v_callback_54(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_dpi_51=caps[0];
let v_config_55=Cell::new(U);
store(&v_config_55,arg(args,0));
{

let _=c.call(c.load("m_endgame_gear_op1",super::m_endgame_gear_op1::init,"eggWriteEnabledCpiStages")?,U,&[v_config_55.get(),c.val(v_dpi_51),c.val(v_dpi_51)])?;
}
Ok(U)
}
// EggOp1HidClient_setDpi @ 166
fn v_EggOp1HidClient_setDpi_50(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_dpi_51=c.slot(U);
c.assign(v_dpi_51,arg(args,0));
{
let v_confirmed_52=Cell::new(U);
let v_levels_53=Cell::new(U);
let _=c.method(this,S("assertCpi"),&[c.val(v_dpi_51)])?;
store(&v_confirmed_52,c.wait(c.method(this,S("updateConfig"),&[c.func(v_callback_54,false,Some(this),&[v_dpi_51])])?)?);
store(&v_levels_53,c.method(c.global("Math"),S("min"),&[c.method(c.global("Math"),S("max"),&[c.get(v_confirmed_52.get(),c.get(c.load("m_endgame_gear_op1",super::m_endgame_gear_op1::init,"EGG_OFFSET")?,S("cpiLevels"))?)?,D(1.0)])?,D(4.0)])?);
{let v_level_57=Cell::new(U);store(&v_level_57,D(0.0));'v_loop_56: while c.truth(B(c.cmp(v_level_57.get(),v_levels_53.get())<0.0)){c.step()?;'v_loop_56_next: {{
let v_offset_58=Cell::new(U);
let v_confirmedX_59=Cell::new(U);
let v_confirmedY_60=Cell::new(U);
store(&v_offset_58,c.add(c.get(c.load("m_endgame_gear_op1",super::m_endgame_gear_op1::init,"EGG_OFFSET")?,S("firstCpiSplit"))?,D(c.num(v_level_57.get())*c.num(D(5.0)))));
store(&v_confirmedX_59,c.call(c.load("m_endgame_gear_op1",super::m_endgame_gear_op1::init,"eggReadUint16LE")?,U,&[v_confirmed_52.get(),c.add(v_offset_58.get(),D(1.0))])?);
store(&v_confirmedY_60,c.call(c.load("m_endgame_gear_op1",super::m_endgame_gear_op1::init,"eggReadUint16LE")?,U,&[v_confirmed_52.get(),c.add(v_offset_58.get(),D(3.0))])?);
if c.truth({let left=B(!c.eq(v_confirmedX_59.get(),c.val(v_dpi_51)));if !c.truth(left){B(!c.eq(v_confirmedY_60.get(),c.val(v_dpi_51)))}else{left}}){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("The mouse kept CPI stage "),c.add(v_level_57.get(),D(1.0)),S(" at "),v_confirmedX_59.get(),S("/"),v_confirmedY_60.get(),S(" instead of "),c.val(v_dpi_51),S(" CPI.")])])?);
}}
}}let _={let old=v_level_57.get();let new=c.add(old,D(1.0));store(&v_level_57,new);new};}}
return Ok(c.val(v_dpi_51));
}
Ok(U)
}
// callback @ 186
fn v_callback_63(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_rate_64=Cell::new(U);
store(&v_rate_64,arg(args,0));
Ok(B(c.cmp(v_rate_64.get(),c.get(c.get(this,S("profile"))?,S("maxPollingHz"))?)<=0.0))
}
// EggOp1HidClient_supportedPollingRates @ 183
fn v_EggOp1HidClient_supportedPollingRates_61(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

if c.truth(c.get(c.get(this,S("profile"))?,S("wireless4k"))?){return Ok(c.list(&{let mut v_v_62=Vec::new();v_v_62.extend(c.items({if c.truth(c.method(this,S("is4kV2"),&[])?){c.load("m_endgame_gear_op1",super::m_endgame_gear_op1::init,"EGG_4K_POLLING_RATES")?}else{c.load("m_endgame_gear_op1",super::m_endgame_gear_op1::init,"EGG_4K_V1_POLLING_RATES")?}})?);v_v_62}));}
return Ok(c.method(c.load("m_endgame_gear_op1",super::m_endgame_gear_op1::init,"EGG_POLLING_RATES")?,S("filter"),&[c.func(v_callback_63,false,Some(this),&[])])?);
}
Ok(U)
}
// callback @ 193
fn v_callback_70(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_divider_67=caps[0];
let v_rate_66=caps[1];
let v_config_71=Cell::new(U);
store(&v_config_71,arg(args,0));
{

if c.truth({let left=B(!c.eq(c.get(c.get(this,S("profile"))?,S("lodGlass"))?,Null));if c.truth(left){B(!c.eq(c.get(v_config_71.get(),c.get(c.load("m_endgame_gear_op1",super::m_endgame_gear_op1::init,"EGG_OFFSET")?,S("glassMode"))?)?,D(0.0)))}else{left}}){{

return Err(c.new_(c.global("Error"),&[S("Polling rate is controlled by firmware while Glass Mode is active.")])?);
}}
let _={let obj=v_config_71.get();let key=c.get(c.load("m_endgame_gear_op1",super::m_endgame_gear_op1::init,"EGG_OFFSET")?,S("pollingDivider"))?;c.set(obj,key,c.val(v_divider_67))?};
if c.truth({let left=B(c.eq(c.val(v_rate_66),D(8000.0)));if c.truth(left){B(!c.truth(c.get(c.get(this,S("profile"))?,S("motionSyncAt8k"))?))}else{left}}){let _={let obj=v_config_71.get();let key=c.get(c.load("m_endgame_gear_op1",super::m_endgame_gear_op1::init,"EGG_OFFSET")?,S("motionSync"))?;c.set(obj,key,D(0.0))?};}
}
Ok(U)
}
// EggOp1HidClient_setPollingRate @ 188
fn v_EggOp1HidClient_setPollingRate_65(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_rate_66=c.slot(U);
c.assign(v_rate_66,arg(args,0));
{
let v_divider_67=c.slot(U);
let v_confirmed_68=Cell::new(U);
let v_confirmedRate_69=Cell::new(U);
if c.truth(B(!c.truth(c.method(c.method(this,S("supportedPollingRates"),&[])?,S("includes"),&[c.val(v_rate_66)])?))){{

return Err(c.new_(c.global("Error"),&[S("Unsupported Endgame Gear 8K polling rate.")])?);
}}
c.assign(v_divider_67,D(c.num(D(8000.0))/c.num(c.val(v_rate_66))));
store(&v_confirmed_68,c.wait(c.method(this,S("updateConfig"),&[c.func(v_callback_70,false,Some(this),&[v_divider_67,v_rate_66])])?)?);
store(&v_confirmedRate_69,c.method(this,S("decodePollingRate"),&[c.get(v_confirmed_68.get(),c.get(c.load("m_endgame_gear_op1",super::m_endgame_gear_op1::init,"EGG_OFFSET")?,S("pollingDivider"))?)?])?);
if c.truth(B(!c.eq(v_confirmedRate_69.get(),c.val(v_rate_66)))){return Err(c.new_(c.global("Error"),&[c.concat(&[S("The mouse kept "),v_confirmedRate_69.get(),S(" Hz instead of "),c.val(v_rate_66),S(" Hz.")])])?);}
return Ok(v_confirmedRate_69.get());
}
Ok(U)
}
// callback @ 212
fn v_callback_80(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_target_74=caps[0];
let v_fallback_75=caps[1];
let v_option_81=Cell::new(U);
store(&v_option_81,arg(args,0));
Ok({let left=B(c.eq(v_option_81.get(),c.val(v_target_74)));if !c.truth(left){B(c.eq(v_option_81.get(),c.val(v_fallback_75)))}else{left}})
}
// EggOp1HidClient_setLiftOffDistance @ 206
fn v_EggOp1HidClient_setLiftOffDistance_72(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_value_73=Cell::new(U);
store(&v_value_73,arg(args,0));
{
let v_target_74=c.slot(U);
let v_fallback_75=c.slot(U);
let v_config_76=Cell::new(U);
let v_glassMode_77=Cell::new(U);
let v_options_78=Cell::new(U);
let v_index_79=Cell::new(U);
c.assign(v_target_74,{if c.truth(B(c.eq(v_value_73.get(),S("Low")))){S("0.7 mm")}else{{if c.truth(B(c.eq(v_value_73.get(),S("Medium")))){S("1.0 mm")}else{S("2.0 mm")}}}});
c.assign(v_fallback_75,{if c.truth(B(c.eq(v_value_73.get(),S("Medium")))){S("1 mm")}else{{if c.truth(B(c.eq(v_value_73.get(),S("High")))){S("2 mm")}else{c.val(v_target_74)}}}});
store(&v_config_76,c.wait(c.method(this,S("readConfig"),&[])?)?);
store(&v_glassMode_77,{let left=B(!c.eq(c.get(c.get(this,S("profile"))?,S("lodGlass"))?,Null));if c.truth(left){B(!c.eq(c.get(v_config_76.get(),c.get(c.load("m_endgame_gear_op1",super::m_endgame_gear_op1::init,"EGG_OFFSET")?,S("glassMode"))?)?,D(0.0)))}else{left}});
store(&v_options_78,c.call(c.load("m_endgame_gear_op1",super::m_endgame_gear_op1::init,"eggLodOptions")?,U,&[c.get(this,S("profile"))?,v_glassMode_77.get()])?);
store(&v_index_79,c.method(v_options_78.get(),S("findIndex"),&[c.func(v_callback_80,false,Some(this),&[v_target_74,v_fallback_75])])?);
if c.truth(B(c.cmp(v_index_79.get(),D(0.0))<0.0)){return Err(c.new_(c.global("Error"),&[c.concat(&[S(""),c.get(c.get(this,S("profile"))?,S("name"))?,S(" does not expose "),c.val(v_target_74),S(" in its current sensor mode.")])])?);}
let _=c.wait(c.method(this,S("setEggLodIndex"),&[v_index_79.get()])?)?;
}
Ok(U)
}
// callback @ 218
fn v_callback_86(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_index_83=caps[0];
let v_config_87=Cell::new(U);
store(&v_config_87,arg(args,0));
{
let v_glassMode_88=Cell::new(U);
let v_options_89=Cell::new(U);
store(&v_glassMode_88,{let left=B(!c.eq(c.get(c.get(this,S("profile"))?,S("lodGlass"))?,Null));if c.truth(left){B(!c.eq(c.get(v_config_87.get(),c.get(c.load("m_endgame_gear_op1",super::m_endgame_gear_op1::init,"EGG_OFFSET")?,S("glassMode"))?)?,D(0.0)))}else{left}});
store(&v_options_89,c.call(c.load("m_endgame_gear_op1",super::m_endgame_gear_op1::init,"eggLodOptions")?,U,&[c.get(this,S("profile"))?,v_glassMode_88.get()])?);
if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[c.val(v_index_83)])?));if !c.truth(left){B(c.cmp(c.val(v_index_83),D(0.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(c.val(v_index_83),c.get(v_options_89.get(),S("length"))?)>=0.0)}else{left}}){{

return Err(c.new_(c.global("Error"),&[S("Invalid lift-off distance for this mouse and sensor mode.")])?);
}}
let _={let obj=v_config_87.get();let key=c.get(c.load("m_endgame_gear_op1",super::m_endgame_gear_op1::init,"EGG_OFFSET")?,S("lod"))?;c.set(obj,key,c.method(this,S("encodeLodValue"),&[c.val(v_index_83),v_glassMode_88.get()])?)?};
}
Ok(U)
}
// EggOp1HidClient_setEggLodIndex @ 217
fn v_EggOp1HidClient_setEggLodIndex_82(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_index_83=c.slot(U);
c.assign(v_index_83,arg(args,0));
{
let v_confirmed_84=Cell::new(U);
let v_confirmedGlass_85=Cell::new(U);
store(&v_confirmed_84,c.wait(c.method(this,S("updateConfig"),&[c.func(v_callback_86,false,Some(this),&[v_index_83])])?)?);
store(&v_confirmedGlass_85,{let left=B(!c.eq(c.get(c.get(this,S("profile"))?,S("lodGlass"))?,Null));if c.truth(left){B(!c.eq(c.get(v_confirmed_84.get(),c.get(c.load("m_endgame_gear_op1",super::m_endgame_gear_op1::init,"EGG_OFFSET")?,S("glassMode"))?)?,D(0.0)))}else{left}});
if c.truth(B(!c.eq(c.method(this,S("decodeLodIndex"),&[c.get(v_confirmed_84.get(),c.get(c.load("m_endgame_gear_op1",super::m_endgame_gear_op1::init,"EGG_OFFSET")?,S("lod"))?)?,v_confirmedGlass_85.get()])?,c.val(v_index_83)))){{

return Err(c.new_(c.global("Error"),&[S("The mouse did not confirm the requested lift-off distance.")])?);
}}
}
Ok(U)
}
// callback @ 234
fn v_callback_93(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_enabled_91=caps[0];
let v_config_94=Cell::new(U);
store(&v_config_94,arg(args,0));
{
let v_wasEnabled_95=Cell::new(U);
let v_lod_96=Cell::new(U);
store(&v_wasEnabled_95,B(!c.eq(c.get(v_config_94.get(),c.get(c.load("m_endgame_gear_op1",super::m_endgame_gear_op1::init,"EGG_OFFSET")?,S("glassMode"))?)?,D(0.0))));
store(&v_lod_96,c.get(v_config_94.get(),c.get(c.load("m_endgame_gear_op1",super::m_endgame_gear_op1::init,"EGG_OFFSET")?,S("lod"))?)?);
let _={let obj=v_config_94.get();let key=c.get(c.load("m_endgame_gear_op1",super::m_endgame_gear_op1::init,"EGG_OFFSET")?,S("glassMode"))?;c.set(obj,key,{if c.truth(c.val(v_enabled_91)){D(1.0)}else{D(0.0)}})?};
if c.truth(B(!c.truth(c.get(c.get(this,S("profile"))?,S("wireless4k"))?))){let _={let obj=v_config_94.get();let key=c.get(c.load("m_endgame_gear_op1",super::m_endgame_gear_op1::init,"EGG_OFFSET")?,S("lod"))?;c.set(obj,key,D(0.0))?};}else{if c.truth({let left=c.val(v_enabled_91);if c.truth(left){B(!c.truth(v_wasEnabled_95.get()))}else{left}}){let _={let obj=v_config_94.get();let key=c.get(c.load("m_endgame_gear_op1",super::m_endgame_gear_op1::init,"EGG_OFFSET")?,S("lod"))?;c.set(obj,key,{if c.truth(B(c.cmp(v_lod_96.get(),D(8.0))<0.0)){D(1.0)}else{{if c.truth(B(c.cmp(v_lod_96.get(),D(10.0))<=0.0)){D(2.0)}else{v_lod_96.get()}}}})?};}else{if c.truth({let left=B(!c.truth(c.val(v_enabled_91)));if c.truth(left){v_wasEnabled_95.get()}else{left}}){let _={let obj=v_config_94.get();let key=c.get(c.load("m_endgame_gear_op1",super::m_endgame_gear_op1::init,"EGG_OFFSET")?,S("lod"))?;c.set(obj,key,{if c.truth(B(c.eq(v_lod_96.get(),D(1.0)))){D(3.0)}else{{if c.truth(B(c.eq(v_lod_96.get(),D(2.0)))){D(10.0)}else{v_lod_96.get()}}}})?};}}}
}
Ok(U)
}
// EggOp1HidClient_setGlassMode @ 231
fn v_EggOp1HidClient_setGlassMode_90(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_enabled_91=c.slot(U);
c.assign(v_enabled_91,arg(args,0));
{
let v_confirmed_92=Cell::new(U);
if c.truth(B(c.eq(c.get(c.get(this,S("profile"))?,S("lodGlass"))?,Null))){return Err(c.new_(c.global("Error"),&[c.concat(&[S(""),c.get(c.get(this,S("profile"))?,S("name"))?,S(" does not support Glass Mode.")])])?);}
store(&v_confirmed_92,c.wait(c.method(this,S("updateConfig"),&[c.func(v_callback_93,false,Some(this),&[v_enabled_91])])?)?);
if c.truth(B(!c.eq(B(!c.eq(c.get(v_confirmed_92.get(),c.get(c.load("m_endgame_gear_op1",super::m_endgame_gear_op1::init,"EGG_OFFSET")?,S("glassMode"))?)?,D(0.0))),c.val(v_enabled_91)))){{

return Err(c.new_(c.global("Error"),&[S("The mouse did not confirm Glass Mode.")])?);
}}
}
Ok(U)
}
// callback @ 256
fn v_callback_101(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_value_98=caps[0];
let v_offset_99=caps[1];
let v_config_102=Cell::new(U);
store(&v_config_102,arg(args,0));
{

let _={let obj=v_config_102.get();let key=c.val(v_offset_99);c.set(obj,key,D((c.int(c.val(v_value_98))&c.int(D(255.0)))as f64))?};
}
Ok(U)
}
// EggOp1HidClient_setSensorAngleTuning @ 250
fn v_EggOp1HidClient_setSensorAngleTuning_97(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_value_98=c.slot(U);
c.assign(v_value_98,arg(args,0));
{
let v_offset_99=c.slot(U);
let v_confirmed_100=Cell::new(U);
let _=c.method(this,S("assertV2SensorControl"),&[S("Sensor Angle Tuning")])?;
if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[c.val(v_value_98)])?));if !c.truth(left){B(c.cmp(c.val(v_value_98),D(-c.num(D(127.0))))<0.0)}else{left}};if !c.truth(left){B(c.cmp(c.val(v_value_98),D(127.0))>0.0)}else{left}}){{

return Err(c.new_(c.global("Error"),&[S("Sensor Angle Tuning must be an integer from -127 to 127.")])?);
}}
c.assign(v_offset_99,c.method(this,S("angleTuningOffset"),&[])?);
store(&v_confirmed_100,c.wait(c.method(this,S("updateConfig"),&[c.func(v_callback_101,false,Some(this),&[v_value_98,v_offset_99])])?)?);
if c.truth(B(!c.eq(c.method(this,S("decodeInt8"),&[c.get(v_confirmed_100.get(),c.val(v_offset_99))?])?,c.val(v_value_98)))){{

return Err(c.new_(c.global("Error"),&[S("The mouse did not confirm Sensor Angle Tuning.")])?);
}}
}
Ok(U)
}
// EggOp1HidClient_setForceMaxSensorFps @ 261
fn v_EggOp1HidClient_setForceMaxSensorFps_103(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_enabled_104=Cell::new(U);
store(&v_enabled_104,arg(args,0));
{

let _=c.method(this,S("assertV2SensorControl"),&[S("Force max Sensor FPS")])?;
if c.truth(c.get(c.get(this,S("profile"))?,S("wireless4k"))?){let _=c.wait(c.method(this,S("setFilterFlag"),&[c.get(c.load("m_endgame_gear_op1",super::m_endgame_gear_op1::init,"EGG_4K_OFFSET")?,S("forceMaxFpsFlag"))?,v_enabled_104.get(),S("Force max Sensor FPS")])?)?;}else{let _=c.wait(c.method(this,S("setBoolean"),&[c.get(c.load("m_endgame_gear_op1",super::m_endgame_gear_op1::init,"EGG_OFFSET")?,S("forceMaxFps"))?,v_enabled_104.get(),S("Force max Sensor FPS")])?)?;}
}
Ok(U)
}
// callback @ 270
fn v_callback_108(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_enabled_106=caps[0];
let v_config_109=Cell::new(U);
store(&v_config_109,arg(args,0));
{

let _={let obj=v_config_109.get();let key=c.get(c.load("m_endgame_gear_op1",super::m_endgame_gear_op1::init,"EGG_OFFSET")?,S("ledLiftOff"))?;c.set(obj,key,{if c.truth(c.val(v_enabled_106)){D(0.0)}else{D(1.0)}})?};
}
Ok(U)
}
// EggOp1HidClient_setLedLiftOffDisabled @ 268
fn v_EggOp1HidClient_setLedLiftOffDisabled_105(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_enabled_106=c.slot(U);
c.assign(v_enabled_106,arg(args,0));
{
let v_confirmed_107=Cell::new(U);
let _=c.method(this,S("assertV2SensorControl"),&[S("Disable LED on Lift-Off")])?;
store(&v_confirmed_107,c.wait(c.method(this,S("updateConfig"),&[c.func(v_callback_108,false,Some(this),&[v_enabled_106])])?)?);
if c.truth(B(!c.eq(B(c.eq(c.get(v_confirmed_107.get(),c.get(c.load("m_endgame_gear_op1",super::m_endgame_gear_op1::init,"EGG_OFFSET")?,S("ledLiftOff"))?)?,D(0.0))),c.val(v_enabled_106)))){{

return Err(c.new_(c.global("Error"),&[S("The mouse did not confirm the lift-off LED setting.")])?);
}}
}
Ok(U)
}
// EggOp1HidClient_setMotionSync @ 275
fn v_EggOp1HidClient_setMotionSync_110(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_enabled_111=Cell::new(U);
store(&v_enabled_111,arg(args,0));
{

if c.truth({let left=v_enabled_111.get();if c.truth(left){B(!c.truth(c.get(c.get(this,S("profile"))?,S("motionSyncAt8k"))?))}else{left}}){{
let v_config_112=Cell::new(U);
store(&v_config_112,c.wait(c.method(this,S("readConfig"),&[])?)?);
if c.truth(B(c.eq(c.method(this,S("decodePollingRate"),&[c.get(v_config_112.get(),c.get(c.load("m_endgame_gear_op1",super::m_endgame_gear_op1::init,"EGG_OFFSET")?,S("pollingDivider"))?)?])?,D(8000.0)))){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S(""),c.get(c.get(this,S("profile"))?,S("name"))?,S(" cannot use Motion Sync at 8,000 Hz.")])])?);
}}
}}
let _=c.wait(c.method(this,S("setBoolean"),&[c.get(c.load("m_endgame_gear_op1",super::m_endgame_gear_op1::init,"EGG_OFFSET")?,S("motionSync"))?,v_enabled_111.get(),S("Motion Sync")])?)?;
}
Ok(U)
}
// EggOp1HidClient_setAngleSnapping @ 284
fn v_EggOp1HidClient_setAngleSnapping_113(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_enabled_114=Cell::new(U);
store(&v_enabled_114,arg(args,0));
{

let _=c.wait(c.method(this,S("setBoolean"),&[c.get(c.load("m_endgame_gear_op1",super::m_endgame_gear_op1::init,"EGG_OFFSET")?,S("angleSnapping"))?,v_enabled_114.get(),S("angle snapping")])?)?;
}
Ok(U)
}
// EggOp1HidClient_setRippleControl @ 287
fn v_EggOp1HidClient_setRippleControl_115(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_enabled_116=Cell::new(U);
store(&v_enabled_116,arg(args,0));
{

if c.truth(c.get(c.get(this,S("profile"))?,S("advancedSmoothingTuning"))?){{

let _=c.wait(c.method(this,S("setSmoothingTuning"),&[{if c.truth(v_enabled_116.get()){S("Ripple Control On")}else{S("Ripple Control Off")}}])?)?;
return Ok(U);
}}
let _=c.wait(c.method(this,S("setBoolean"),&[c.get(c.load("m_endgame_gear_op1",super::m_endgame_gear_op1::init,"EGG_OFFSET")?,S("rippleControl"))?,v_enabled_116.get(),S("ripple control")])?)?;
}
Ok(U)
}
// callback @ 298
fn v_callback_120(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_mode_118=caps[0];
let v_config_121=Cell::new(U);
store(&v_config_121,arg(args,0));
{

let _={let obj=v_config_121.get();let key=c.get(c.load("m_endgame_gear_op1",super::m_endgame_gear_op1::init,"EGG_OFFSET")?,S("rippleControl"))?;c.set(obj,key,c.call(c.load("m_endgame_gear_op1",super::m_endgame_gear_op1::init,"eggEncodeCpiDownshift")?,U,&[c.get(v_config_121.get(),c.get(c.load("m_endgame_gear_op1",super::m_endgame_gear_op1::init,"EGG_OFFSET")?,S("rippleControl"))?)?,c.val(v_mode_118)])?)?};
}
Ok(U)
}
// EggOp1HidClient_setCpiDownshift @ 294
fn v_EggOp1HidClient_setCpiDownshift_117(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_mode_118=c.slot(U);
c.assign(v_mode_118,arg(args,0));
{
let v_confirmed_119=Cell::new(U);
if c.truth(B(!c.truth(c.get(c.get(this,S("profile"))?,S("advancedSmoothingTuning"))?))){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S(""),c.get(c.get(this,S("profile"))?,S("name"))?,S(" does not expose CPI Downshift Tuning.")])])?);
}}
store(&v_confirmed_119,c.wait(c.method(this,S("updateConfig"),&[c.func(v_callback_120,false,Some(this),&[v_mode_118])])?)?);
if c.truth(B(!c.eq(c.call(c.load("m_endgame_gear_op1",super::m_endgame_gear_op1::init,"eggDecodeCpiDownshift")?,U,&[c.get(v_confirmed_119.get(),c.get(c.load("m_endgame_gear_op1",super::m_endgame_gear_op1::init,"EGG_OFFSET")?,S("rippleControl"))?)?])?,c.val(v_mode_118)))){{

return Err(c.new_(c.global("Error"),&[S("The mouse did not confirm CPI Downshift Tuning.")])?);
}}
}
Ok(U)
}
// callback @ 309
fn v_callback_125(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_mode_123=caps[0];
let v_config_126=Cell::new(U);
store(&v_config_126,arg(args,0));
{

let _={let obj=v_config_126.get();let key=c.get(c.load("m_endgame_gear_op1",super::m_endgame_gear_op1::init,"EGG_OFFSET")?,S("rippleControl"))?;c.set(obj,key,c.call(c.load("m_endgame_gear_op1",super::m_endgame_gear_op1::init,"eggEncodeSmoothingTuning")?,U,&[c.get(v_config_126.get(),c.get(c.load("m_endgame_gear_op1",super::m_endgame_gear_op1::init,"EGG_OFFSET")?,S("rippleControl"))?)?,c.val(v_mode_123)])?)?};
}
Ok(U)
}
// EggOp1HidClient_setSmoothingTuning @ 305
fn v_EggOp1HidClient_setSmoothingTuning_122(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_mode_123=c.slot(U);
c.assign(v_mode_123,arg(args,0));
{
let v_confirmed_124=Cell::new(U);
if c.truth(B(!c.truth(c.get(c.get(this,S("profile"))?,S("advancedSmoothingTuning"))?))){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S(""),c.get(c.get(this,S("profile"))?,S("name"))?,S(" does not expose Smoothing Tuning.")])])?);
}}
store(&v_confirmed_124,c.wait(c.method(this,S("updateConfig"),&[c.func(v_callback_125,false,Some(this),&[v_mode_123])])?)?);
if c.truth(B(!c.eq(c.call(c.load("m_endgame_gear_op1",super::m_endgame_gear_op1::init,"eggDecodeSmoothingTuning")?,U,&[c.get(v_confirmed_124.get(),c.get(c.load("m_endgame_gear_op1",super::m_endgame_gear_op1::init,"EGG_OFFSET")?,S("rippleControl"))?)?])?,c.val(v_mode_123)))){{

return Err(c.new_(c.global("Error"),&[S("The mouse did not confirm Smoothing Tuning.")])?);
}}
}
Ok(U)
}
// EggOp1HidClient_setSlamclickFilter @ 316
fn v_EggOp1HidClient_setSlamclickFilter_127(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_enabled_128=Cell::new(U);
store(&v_enabled_128,arg(args,0));
{

let _=c.wait(c.method(this,S("setFilterFlag"),&[c.get(c.load("m_drivers_endgame_egg_op1_hid",super::m_drivers_endgame_egg_op1_hid::init,"FILTER")?,S("slamclick"))?,v_enabled_128.get(),S("slamclick filter")])?)?;
}
Ok(U)
}
// EggOp1HidClient_setMotionJitterFilter @ 319
fn v_EggOp1HidClient_setMotionJitterFilter_129(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_enabled_130=Cell::new(U);
store(&v_enabled_130,arg(args,0));
{

if c.truth(B(!c.truth(c.method(this,S("hasMotionJitterFilter"),&[])?))){return Err(c.new_(c.global("Error"),&[c.concat(&[S(""),c.get(c.get(this,S("profile"))?,S("name"))?,S(" has no motion-jitter filter.")])])?);}
let _=c.wait(c.method(this,S("setFilterFlag"),&[c.get(c.load("m_drivers_endgame_egg_op1_hid",super::m_drivers_endgame_egg_op1_hid::init,"FILTER")?,S("motionJitter"))?,v_enabled_130.get(),S("motion-jitter filter")])?)?;
}
Ok(U)
}
// callback @ 326
fn v_callback_137(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_mode_133=caps[0];
let v_offset_134=caps[1];
let v_config_138=Cell::new(U);
store(&v_config_138,arg(args,0));
{

let _={let obj=v_config_138.get();let key=c.val(v_offset_134);c.set(obj,key,c.get(c.load("m_drivers_endgame_egg_op1_hid",super::m_drivers_endgame_egg_op1_hid::init,"SPDT")?,c.val(v_mode_133))?)?};
}
Ok(U)
}
// EggOp1HidClient_setSpdtMode @ 324
fn v_EggOp1HidClient_setSpdtMode_131(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_button_132=Cell::new(U);
let v_mode_133=c.slot(U);
store(&v_button_132,arg(args,0));
c.assign(v_mode_133,arg(args,1));
{
let v_offset_134=c.slot(U);
let v_confirmed_135=Cell::new(U);
let v_actual_136=Cell::new(U);
c.assign(v_offset_134,c.add(c.get(c.load("m_endgame_gear_op1",super::m_endgame_gear_op1::init,"EGG_OFFSET")?,S("firstButton"))?,{if c.truth(B(c.eq(v_button_132.get(),S("right")))){c.load("m_drivers_endgame_egg_op1_hid",super::m_drivers_endgame_egg_op1_hid::init,"BUTTON_CONFIG_SIZE")?}else{D(0.0)}}));
store(&v_confirmed_135,c.wait(c.method(this,S("updateConfig"),&[c.func(v_callback_137,false,Some(this),&[v_mode_133,v_offset_134])])?)?);
store(&v_actual_136,c.method(this,S("decodeSpdtMode"),&[c.get(v_confirmed_135.get(),c.val(v_offset_134))?])?);
if c.truth(B(!c.eq(v_actual_136.get(),c.val(v_mode_133)))){return Err(c.new_(c.global("Error"),&[c.concat(&[S("The mouse kept the "),v_button_132.get(),S(" button in "),v_actual_136.get(),S(" mode instead of "),c.val(v_mode_133),S(".")])])?);}
}
Ok(U)
}
// callback @ 334
fn v_callback_142(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_levels_140=caps[0];
let v_config_143=Cell::new(U);
store(&v_config_143,arg(args,0));
{

let _={let obj=v_config_143.get();let key=c.get(c.load("m_endgame_gear_op1",super::m_endgame_gear_op1::init,"EGG_OFFSET")?,S("cpiLevels"))?;c.set(obj,key,c.val(v_levels_140))?};
}
Ok(U)
}
// EggOp1HidClient_setCpiLevels @ 331
fn v_EggOp1HidClient_setCpiLevels_139(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_levels_140=c.slot(U);
c.assign(v_levels_140,arg(args,0));
{
let v_confirmed_141=Cell::new(U);
if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[c.val(v_levels_140)])?));if !c.truth(left){B(c.cmp(c.val(v_levels_140),D(1.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(c.val(v_levels_140),D(4.0))>0.0)}else{left}}){return Err(c.new_(c.global("Error"),&[S("The OP1/XM2 supports one to four CPI stages.")])?);}
store(&v_confirmed_141,c.wait(c.method(this,S("updateConfig"),&[c.func(v_callback_142,false,Some(this),&[v_levels_140])])?)?);
if c.truth(B(!c.eq(c.get(v_confirmed_141.get(),c.get(c.load("m_endgame_gear_op1",super::m_endgame_gear_op1::init,"EGG_OFFSET")?,S("cpiLevels"))?)?,c.val(v_levels_140)))){return Err(c.new_(c.global("Error"),&[S("The mouse did not confirm the CPI stage count.")])?);}
}
Ok(U)
}
// callback @ 346
fn v_callback_150(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_x_146=caps[0];
let v_y_147=caps[1];
let v_offset_148=caps[2];
let v_config_151=Cell::new(U);
store(&v_config_151,arg(args,0));
{

let _={let obj=v_config_151.get();let key=c.val(v_offset_148);c.set(obj,key,{if c.truth(B(c.eq(c.val(v_x_146),c.val(v_y_147)))){D(0.0)}else{D(1.0)}})?};
let _=c.call(c.load("m_endgame_gear_op1",super::m_endgame_gear_op1::init,"eggWriteUint16LE")?,U,&[v_config_151.get(),c.add(c.val(v_offset_148),D(1.0)),c.val(v_x_146)])?;
let _=c.call(c.load("m_endgame_gear_op1",super::m_endgame_gear_op1::init,"eggWriteUint16LE")?,U,&[v_config_151.get(),c.add(c.val(v_offset_148),D(3.0)),c.val(v_y_147)])?;
}
Ok(U)
}
// EggOp1HidClient_setCpiStage @ 340
fn v_EggOp1HidClient_setCpiStage_144(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_level_145=Cell::new(U);
let v_x_146=c.slot(U);
let v_y_147=c.slot(U);
store(&v_level_145,arg(args,0));
c.assign(v_x_146,arg(args,1));
c.assign(v_y_147,arg(args,2));
{
let v_offset_148=c.slot(U);
let v_confirmed_149=Cell::new(U);
if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_level_145.get()])?));if !c.truth(left){B(c.cmp(v_level_145.get(),D(0.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_level_145.get(),D(3.0))>0.0)}else{left}}){return Err(c.new_(c.global("Error"),&[S("Invalid CPI stage.")])?);}
let _=c.method(this,S("assertCpi"),&[c.val(v_x_146)])?;
let _=c.method(this,S("assertCpi"),&[c.val(v_y_147)])?;
c.assign(v_offset_148,c.add(c.get(c.load("m_endgame_gear_op1",super::m_endgame_gear_op1::init,"EGG_OFFSET")?,S("firstCpiSplit"))?,D(c.num(v_level_145.get())*c.num(D(5.0)))));
store(&v_confirmed_149,c.wait(c.method(this,S("updateConfig"),&[c.func(v_callback_150,false,Some(this),&[v_x_146,v_y_147,v_offset_148])])?)?);
if c.truth({let left=B(!c.eq(c.call(c.load("m_endgame_gear_op1",super::m_endgame_gear_op1::init,"eggReadUint16LE")?,U,&[v_confirmed_149.get(),c.add(c.val(v_offset_148),D(1.0))])?,c.val(v_x_146)));if !c.truth(left){B(!c.eq(c.call(c.load("m_endgame_gear_op1",super::m_endgame_gear_op1::init,"eggReadUint16LE")?,U,&[v_confirmed_149.get(),c.add(c.val(v_offset_148),D(3.0))])?,c.val(v_y_147)))}else{left}}){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("The mouse did not confirm CPI stage "),c.add(v_level_145.get(),D(1.0)),S(".")])])?);
}}
}
Ok(U)
}
// callback @ 360
fn v_callback_155(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_divider_153=caps[0];
let v_config_156=Cell::new(U);
store(&v_config_156,arg(args,0));
{

if c.truth({let left=B(!c.eq(c.get(c.get(this,S("profile"))?,S("lodGlass"))?,Null));if c.truth(left){B(!c.eq(c.get(v_config_156.get(),c.get(c.load("m_endgame_gear_op1",super::m_endgame_gear_op1::init,"EGG_OFFSET")?,S("glassMode"))?)?,D(0.0)))}else{left}}){{

return Err(c.new_(c.global("Error"),&[S("Polling rate is controlled by firmware while Glass Mode is active.")])?);
}}
let _={let obj=v_config_156.get();let key=c.get(c.load("m_endgame_gear_op1",super::m_endgame_gear_op1::init,"EGG_OFFSET")?,S("pollingDivider"))?;c.set(obj,key,c.val(v_divider_153))?};
}
Ok(U)
}
// EggOp1HidClient_setCustomPollingDivider @ 355
fn v_EggOp1HidClient_setCustomPollingDivider_152(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_divider_153=c.slot(U);
c.assign(v_divider_153,arg(args,0));
{
let v_confirmed_154=Cell::new(U);
if c.truth(c.get(c.get(this,S("profile"))?,S("wireless4k"))?){return Err(c.new_(c.global("Error"),&[c.concat(&[S(""),c.get(c.get(this,S("profile"))?,S("name"))?,S(" only accepts its listed polling rates.")])])?);}
if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[c.val(v_divider_153)])?));if !c.truth(left){B(c.cmp(c.val(v_divider_153),D(1.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(c.val(v_divider_153),D(255.0))>0.0)}else{left}}){return Err(c.new_(c.global("Error"),&[S("Polling divider must be an integer from 1 to 255.")])?);}
store(&v_confirmed_154,c.wait(c.method(this,S("updateConfig"),&[c.func(v_callback_155,false,Some(this),&[v_divider_153])])?)?);
if c.truth(B(!c.eq(c.get(v_confirmed_154.get(),c.get(c.load("m_endgame_gear_op1",super::m_endgame_gear_op1::init,"EGG_OFFSET")?,S("pollingDivider"))?)?,c.val(v_divider_153)))){return Err(c.new_(c.global("Error"),&[S("The mouse did not confirm the custom polling divider.")])?);}
}
Ok(U)
}
// callback @ 375
fn v_callback_162(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_button_158=caps[0];
let v_offset_160=caps[1];
let v_value_159=caps[2];
let v_config_163=Cell::new(U);
store(&v_config_163,arg(args,0));
{

if c.truth({let left=B(c.cmp(c.val(v_button_158),D(2.0))<0.0);if c.truth(left){B(c.cmp(c.get(v_config_163.get(),c.val(v_offset_160))?,D(240.0))>=0.0)}else{left}}){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("Turn GX mode off for the "),c.get(c.load("m_drivers_endgame_egg_op1_hid",super::m_drivers_endgame_egg_op1_hid::init,"EGG_BUTTON_NAMES")?,c.val(v_button_158))?,S(" button first.")])])?);
}}
let _={let obj=v_config_163.get();let key=c.val(v_offset_160);c.set(obj,key,c.val(v_value_159))?};
}
Ok(U)
}
// EggOp1HidClient_setMulticlickFilter @ 369
fn v_EggOp1HidClient_setMulticlickFilter_157(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_button_158=c.slot(U);
let v_value_159=c.slot(U);
c.assign(v_button_158,arg(args,0));
c.assign(v_value_159,arg(args,1));
{
let v_offset_160=c.slot(U);
let v_confirmed_161=Cell::new(U);
if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[c.val(v_value_159)])?));if !c.truth(left){B(c.cmp(c.val(v_value_159),D(0.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(c.val(v_value_159),D(25.0))>0.0)}else{left}}){return Err(c.new_(c.global("Error"),&[S("Multiclick filtering must be from 0 to 25.")])?);}
c.assign(v_offset_160,c.call(c.load("m_endgame_gear_op1",super::m_endgame_gear_op1::init,"eggButtonControlOffset")?,U,&[c.val(v_button_158)])?);
if c.truth(B(c.eq(c.val(v_offset_160),Null))){return Err(c.new_(c.global("Error"),&[c.concat(&[S(""),c.get(c.load("m_drivers_endgame_egg_op1_hid",super::m_drivers_endgame_egg_op1_hid::init,"EGG_BUTTON_NAMES")?,c.val(v_button_158))?,S(" has no multiclick filter.")])])?);}
store(&v_confirmed_161,c.wait(c.method(this,S("updateConfig"),&[c.func(v_callback_162,false,Some(this),&[v_button_158,v_offset_160,v_value_159])])?)?);
if c.truth(B(!c.eq(c.get(v_confirmed_161.get(),c.val(v_offset_160))?,c.val(v_value_159)))){return Err(c.new_(c.global("Error"),&[c.concat(&[S("The mouse did not confirm the "),c.get(c.load("m_drivers_endgame_egg_op1_hid",super::m_drivers_endgame_egg_op1_hid::init,"EGG_BUTTON_NAMES")?,c.val(v_button_158))?,S(" multiclick value.")])])?);}
}
Ok(U)
}
// callback @ 402
fn v_callback_171(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_button_165=caps[0];
let v_encoded_167=caps[1];
let v_config_172=Cell::new(U);
store(&v_config_172,arg(args,0));
{
let v_leftHanded_173=Cell::new(U);
store(&v_leftHanded_173,c.method(this,S("configIsLeftHanded"),&[v_config_172.get()])?);
if c.truth({let left={let left=B(c.eq(c.val(v_button_165),D(0.0)));if c.truth(left){B(!c.truth(v_leftHanded_173.get()))}else{left}};if !c.truth(left){{let left=B(c.eq(c.val(v_button_165),D(1.0)));if c.truth(left){v_leftHanded_173.get()}else{left}}}else{left}}){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S(""),c.get(c.load("m_drivers_endgame_egg_op1_hid",super::m_drivers_endgame_egg_op1_hid::init,"EGG_BUTTON_NAMES")?,c.val(v_button_165))?,S(" is the fixed primary button in the current handedness mode.")])])?);
}}
let _=c.method(this,S("writePhysicalButtonAction"),&[v_config_172.get(),c.val(v_button_165),c.val(v_encoded_167),v_leftHanded_173.get()])?;
}
Ok(U)
}
// EggOp1HidClient_setButtonMapping @ 384
fn v_EggOp1HidClient_setButtonMapping_164(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_button_165=c.slot(U);
let v_action_166=Cell::new(U);
c.assign(v_button_165,arg(args,0));
store(&v_action_166,arg(args,1));
{
let v_encoded_167=c.slot(U);
let v_confirmed_168=Cell::new(U);
let v_actual_169=Cell::new(U);
if c.truth(B(c.eq(S(c.typeof_(v_action_166.get())),S("string")))){{
let v_legacy_170=Cell::new(U);
store(&v_legacy_170,c.literal("{\"Left Click\":{\"key\":\"mouse-left\"},\"Right Click\":{\"key\":\"mouse-right\"},\"Middle Click\":{\"key\":\"mouse-middle\"},\"Back\":{\"key\":\"mouse-back\"},\"Forward\":{\"key\":\"mouse-forward\"},\"Scroll Up\":{\"key\":\"scroll-up\"},\"Scroll Down\":{\"key\":\"scroll-down\"},\"CPI Cycle\":{\"key\":\"cpi-loop\"},\"Disabled\":{\"key\":\"disabled\"}}")?);
let _={store(&v_action_166,c.get(v_legacy_170.get(),v_action_166.get())?)};
}}
c.assign(v_encoded_167,c.call(c.load("m_endgame_gear_op1",super::m_endgame_gear_op1::init,"eggEncodeButtonAction")?,U,&[v_action_166.get()])?);
if c.truth(B(!c.truth(c.val(v_encoded_167)))){return Err(c.new_(c.global("Error"),&[S("Unknown mappings are preserved until a supported action is selected.")])?);}
if c.truth(B(c.eq(c.get(v_action_166.get(),S("key"))?,S("fixed-cpi")))){{

let _=c.method(this,S("assertCpi"),&[{let left=c.get(v_action_166.get(),S("x"))?;if left.nil(){D(0.0)}else{left}}])?;
let _=c.method(this,S("assertCpi"),&[{let left={let left=c.get(v_action_166.get(),S("y"))?;if left.nil(){c.get(v_action_166.get(),S("x"))?}else{left}};if left.nil(){D(0.0)}else{left}}])?;
}}
store(&v_confirmed_168,c.wait(c.method(this,S("updateConfig"),&[c.func(v_callback_171,false,Some(this),&[v_button_165,v_encoded_167])])?)?);
store(&v_actual_169,c.method(this,S("decodePhysicalButtonAction"),&[v_confirmed_168.get(),c.val(v_button_165),c.method(this,S("configIsLeftHanded"),&[v_confirmed_168.get()])?])?);
if c.truth(B(!c.eq(c.method(c.global("JSON"),S("stringify"),&[c.call(c.load("m_endgame_gear_op1",super::m_endgame_gear_op1::init,"eggEncodeButtonAction")?,U,&[v_actual_169.get()])?])?,c.method(c.global("JSON"),S("stringify"),&[c.val(v_encoded_167)])?))){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("The mouse kept the "),c.get(c.load("m_drivers_endgame_egg_op1_hid",super::m_drivers_endgame_egg_op1_hid::init,"EGG_BUTTON_NAMES")?,c.val(v_button_165))?,S(" mapping as "),c.call(c.load("m_endgame_gear_op1",super::m_endgame_gear_op1::init,"eggButtonActionLabel")?,U,&[v_actual_169.get()])?,S(".")])])?);
}}
}
Ok(U)
}
// callback @ 415
fn v_callback_177(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_enabled_175=caps[0];
let v_config_178=Cell::new(U);
store(&v_config_178,arg(args,0));
{

if c.truth(c.val(v_enabled_175)){{

let _=c.method(this,S("writeActionAt"),&[v_config_178.get(),c.get(c.load("m_endgame_gear_op1",super::m_endgame_gear_op1::init,"EGG_OFFSET")?,S("handedButton"))?,c.obj(&[(S("type"),D(0.0)),
(S("params"),c.list(&[D(2.0),D(0.0),D(0.0),D(0.0),D(0.0)]))])])?;
let _=c.method(this,S("writeActionAt"),&[v_config_178.get(),c.add(c.get(c.load("m_endgame_gear_op1",super::m_endgame_gear_op1::init,"EGG_OFFSET")?,S("firstButton"))?,D(1.0)),c.obj(&[(S("type"),D(0.0)),
(S("params"),c.list(&[D(1.0),D(0.0),D(0.0),D(0.0),D(0.0)]))])])?;
}}else{{

let _=c.method(this,S("writeActionAt"),&[v_config_178.get(),c.get(c.load("m_endgame_gear_op1",super::m_endgame_gear_op1::init,"EGG_OFFSET")?,S("handedButton"))?,c.obj(&[(S("type"),D(0.0)),
(S("params"),c.list(&[D(1.0),D(0.0),D(0.0),D(0.0),D(0.0)]))])])?;
let _=c.method(this,S("writeActionAt"),&[v_config_178.get(),c.add(c.get(c.load("m_endgame_gear_op1",super::m_endgame_gear_op1::init,"EGG_OFFSET")?,S("firstButton"))?,D(1.0)),c.obj(&[(S("type"),D(0.0)),
(S("params"),c.list(&[D(2.0),D(0.0),D(0.0),D(0.0),D(0.0)]))])])?;
}}
}
Ok(U)
}
// EggOp1HidClient_setLeftHanded @ 414
fn v_EggOp1HidClient_setLeftHanded_174(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_enabled_175=c.slot(U);
c.assign(v_enabled_175,arg(args,0));
{
let v_confirmed_176=Cell::new(U);
store(&v_confirmed_176,c.wait(c.method(this,S("updateConfig"),&[c.func(v_callback_177,false,Some(this),&[v_enabled_175])])?)?);
if c.truth(B(!c.eq(c.method(this,S("configIsLeftHanded"),&[v_confirmed_176.get()])?,c.val(v_enabled_175)))){return Err(c.new_(c.global("Error"),&[S("The mouse did not confirm left-handed mode.")])?);}
}
Ok(U)
}
// callback @ 429
fn v_callback_180(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

let _=c.wait(c.method(this,S("open"),&[])?)?;
let _=c.wait(c.method(this,S("sendCommand"),&[c.get(c.load("m_endgame_gear_op1",super::m_endgame_gear_op1::init,"EGG_OPERATION")?,S("factoryReset"))?])?)?;
let _=c.wait(c.method(this,S("delay"),&[D(1100.0)])?)?;
if c.truth(B(!c.truth(c.wait(c.method(this,S("pollCommandOk"),&[D(8.0)])?)?))){return Err(c.new_(c.global("Error"),&[S("The EGG mouse did not acknowledge the factory reset.")])?);}
}
Ok(U)
}
// EggOp1HidClient_factoryReset @ 428
fn v_EggOp1HidClient_factoryReset_179(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

let _=c.wait(c.method(this,S("run"),&[c.func(v_callback_180,true,Some(this),&[])])?)?;
}
Ok(U)
}
// EggOp1HidClient_close @ 437
fn v_EggOp1HidClient_close_181(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

let _={let obj=this;let key=S("onDeviceChange");c.set(obj,key,U)?};
let _=c.method(c.get(this,S("device"))?,S("removeEventListener"),&[S("inputreport"),c.get(this,S("onInputReport"))?])?;
if c.truth(c.get(c.get(this,S("device"))?,S("opened"))?){let _=c.wait(c.method(c.get(this,S("device"))?,S("close"),&[])?)?;}
}
Ok(U)
}
// EggOp1HidClient_assertCpi @ 443
fn v_EggOp1HidClient_assertCpi_182(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_value_183=Cell::new(U);
store(&v_value_183,arg(args,0));
{

if c.truth(B(!c.truth(c.call(c.load("m_endgame_gear_op1",super::m_endgame_gear_op1::init,"eggIsValidCpi")?,U,&[c.get(this,S("profile"))?,v_value_183.get()])?))){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S(""),c.get(c.get(this,S("profile"))?,S("name"))?,S(" CPI must be "),c.method(c.get(c.get(this,S("profile"))?,S("cpiMin"))?,S("toLocaleString"),&[S("en-US")])?,S(" to "),c.method(c.get(c.get(this,S("profile"))?,S("cpiMax"))?,S("toLocaleString"),&[S("en-US")])?,S(" using the device's supported steps.")])])?);
}}
}
Ok(U)
}
// EggOp1HidClient_assertV2SensorControl @ 448
fn v_EggOp1HidClient_assertV2SensorControl_184(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_label_185=Cell::new(U);
store(&v_label_185,arg(args,0));
{

if c.truth(B(!c.eq(c.get(c.get(this,S("profile"))?,S("configFamily"))?,S("v2")))){return Err(c.new_(c.global("Error"),&[c.concat(&[S(""),v_label_185.get(),S(" is available only on v2 mice.")])])?);}
}
Ok(U)
}
// EggOp1HidClient_angleTuningOffset @ 452
fn v_EggOp1HidClient_angleTuningOffset_186(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok({if c.truth(c.get(c.get(this,S("profile"))?,S("wireless4k"))?){c.get(c.load("m_endgame_gear_op1",super::m_endgame_gear_op1::init,"EGG_4K_OFFSET")?,S("angleTuning"))?}else{c.get(c.load("m_endgame_gear_op1",super::m_endgame_gear_op1::init,"EGG_OFFSET")?,S("angleTuning"))?}});
}
Ok(U)
}
// EggOp1HidClient_lodBase @ 456
fn v_EggOp1HidClient_lodBase_187(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_glassMode_188=Cell::new(U);
store(&v_glassMode_188,arg(args,0));
{

return Ok({if c.truth({let left=c.get(c.get(this,S("profile"))?,S("wireless4k"))?;if c.truth(left){{let left=v_glassMode_188.get();if !c.truth(left){B(!c.truth(c.method(this,S("is4kV2"),&[])?))}else{left}}}else{left}}){D(1.0)}else{D(0.0)}});
}
Ok(U)
}
// EggOp1HidClient_encodeLodValue @ 459
fn v_EggOp1HidClient_encodeLodValue_189(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_index_190=Cell::new(U);
let v_glassMode_191=Cell::new(U);
store(&v_index_190,arg(args,0));
store(&v_glassMode_191,arg(args,1));
{

if c.truth({let left=B(!c.truth(v_glassMode_191.get()));if c.truth(left){c.get(c.get(this,S("profile"))?,S("lodWireValues"))?}else{left}}){return Ok({let left=c.get(c.get(c.get(this,S("profile"))?,S("lodWireValues"))?,v_index_190.get())?;if left.nil(){v_index_190.get()}else{left}});}
return Ok(c.add(v_index_190.get(),c.method(this,S("lodBase"),&[v_glassMode_191.get()])?));
}
Ok(U)
}
// EggOp1HidClient_decodeLodIndex @ 464
fn v_EggOp1HidClient_decodeLodIndex_192(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_raw_193=Cell::new(U);
let v_glassMode_194=Cell::new(U);
store(&v_raw_193,arg(args,0));
store(&v_glassMode_194,arg(args,1));
{

if c.truth({let left=B(!c.truth(v_glassMode_194.get()));if c.truth(left){c.get(c.get(this,S("profile"))?,S("lodWireValues"))?}else{left}}){{
let v_wireIndex_195=Cell::new(U);
store(&v_wireIndex_195,c.method(c.get(c.get(this,S("profile"))?,S("lodWireValues"))?,S("indexOf"),&[v_raw_193.get()])?);
if c.truth(B(c.cmp(v_wireIndex_195.get(),D(0.0))>=0.0)){return Ok(v_wireIndex_195.get());}
if c.truth(B(c.cmp(v_raw_193.get(),c.get(c.get(c.get(this,S("profile"))?,S("lodNormal"))?,S("length"))?)<0.0)){return Ok(v_raw_193.get());}
return Ok(D(-c.num(D(1.0))));
}}
return Ok(D(c.num(v_raw_193.get())-c.num(c.method(this,S("lodBase"),&[v_glassMode_194.get()])?)));
}
Ok(U)
}
// EggOp1HidClient_hasMotionJitterFilter @ 475
fn v_EggOp1HidClient_hasMotionJitterFilter_196(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok({let left=B(!c.truth(c.get(c.get(this,S("profile"))?,S("noMotionJitterFilter"))?));if c.truth(left){B(!c.truth(c.method(this,S("is4kV2"),&[])?))}else{left}});
}
Ok(U)
}
// EggOp1HidClient_is4kV2 @ 478
fn v_EggOp1HidClient_is4kV2_197(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok({let left=B(c.eq(c.get(c.get(this,S("profile"))?,S("wireless4k"))?,B(true)));if c.truth(left){B(c.eq(c.get(c.get(this,S("profile"))?,S("configFamily"))?,S("v2")))}else{left}});
}
Ok(U)
}
// EggOp1HidClient_decodeInt8 @ 481
fn v_EggOp1HidClient_decodeInt8_198(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_value_199=Cell::new(U);
store(&v_value_199,arg(args,0));
{

return Ok({if c.truth(B(c.cmp(v_value_199.get(),D(127.0))>0.0)){D(c.num(v_value_199.get())-c.num(D(256.0)))}else{v_value_199.get()}});
}
Ok(U)
}
// callback @ 485
fn v_callback_205(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_enabled_202=caps[0];
let v_offset_201=caps[1];
let v_config_206=Cell::new(U);
store(&v_config_206,arg(args,0));
{

let _={let obj=v_config_206.get();let key=c.val(v_offset_201);c.set(obj,key,{if c.truth(c.val(v_enabled_202)){D(1.0)}else{D(0.0)}})?};
}
Ok(U)
}
// EggOp1HidClient_setBoolean @ 484
fn v_EggOp1HidClient_setBoolean_200(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_offset_201=c.slot(U);
let v_enabled_202=c.slot(U);
let v_label_203=Cell::new(U);
c.assign(v_offset_201,arg(args,0));
c.assign(v_enabled_202,arg(args,1));
store(&v_label_203,arg(args,2));
{
let v_confirmed_204=Cell::new(U);
store(&v_confirmed_204,c.wait(c.method(this,S("updateConfig"),&[c.func(v_callback_205,false,Some(this),&[v_enabled_202,v_offset_201])])?)?);
if c.truth(B(!c.eq(B(!c.eq(c.get(v_confirmed_204.get(),c.val(v_offset_201))?,D(0.0))),c.val(v_enabled_202)))){return Err(c.new_(c.global("Error"),&[c.concat(&[S("The mouse did not confirm "),v_label_203.get(),S(".")])])?);}
}
Ok(U)
}
// callback @ 490
fn v_callback_212(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_enabled_209=caps[0];
let v_flag_208=caps[1];
let v_config_213=Cell::new(U);
store(&v_config_213,arg(args,0));
{

let _={let obj=v_config_213.get();let key=c.get(c.load("m_endgame_gear_op1",super::m_endgame_gear_op1::init,"EGG_OFFSET")?,S("filterFlags"))?;c.set(obj,key,{if c.truth(c.val(v_enabled_209)){D((c.int(c.get(v_config_213.get(),c.get(c.load("m_endgame_gear_op1",super::m_endgame_gear_op1::init,"EGG_OFFSET")?,S("filterFlags"))?)?)|c.int(c.val(v_flag_208)))as f64)}else{D((c.int(c.get(v_config_213.get(),c.get(c.load("m_endgame_gear_op1",super::m_endgame_gear_op1::init,"EGG_OFFSET")?,S("filterFlags"))?)?)&c.int(D((!c.int(c.val(v_flag_208)))as f64)))as f64)}})?};
}
Ok(U)
}
// EggOp1HidClient_setFilterFlag @ 489
fn v_EggOp1HidClient_setFilterFlag_207(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_flag_208=c.slot(U);
let v_enabled_209=c.slot(U);
let v_label_210=Cell::new(U);
c.assign(v_flag_208,arg(args,0));
c.assign(v_enabled_209,arg(args,1));
store(&v_label_210,arg(args,2));
{
let v_confirmed_211=Cell::new(U);
store(&v_confirmed_211,c.wait(c.method(this,S("updateConfig"),&[c.func(v_callback_212,false,Some(this),&[v_enabled_209,v_flag_208])])?)?);
if c.truth(B(!c.eq(B(!c.eq(D((c.int(c.get(v_confirmed_211.get(),c.get(c.load("m_endgame_gear_op1",super::m_endgame_gear_op1::init,"EGG_OFFSET")?,S("filterFlags"))?)?)&c.int(c.val(v_flag_208)))as f64),D(0.0))),c.val(v_enabled_209)))){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("The mouse did not confirm the "),v_label_210.get(),S(".")])])?);
}}
}
Ok(U)
}
// EggOp1HidClient_decodeSpdtMode @ 499
fn v_EggOp1HidClient_decodeSpdtMode_214(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_value_215=Cell::new(U);
store(&v_value_215,arg(args,0));
{

if c.truth(B(c.eq(v_value_215.get(),c.get(c.load("m_drivers_endgame_egg_op1_hid",super::m_drivers_endgame_egg_op1_hid::init,"SPDT")?,S("GX Safe"))?))){return Ok(S("GX Safe"));}
if c.truth(B(c.eq(v_value_215.get(),c.get(c.load("m_drivers_endgame_egg_op1_hid",super::m_drivers_endgame_egg_op1_hid::init,"SPDT")?,S("GX Speed"))?))){return Ok(S("GX Speed"));}
return Ok(S("Off"));
}
Ok(U)
}
// EggOp1HidClient_configIsLeftHanded @ 506
fn v_EggOp1HidClient_configIsLeftHanded_216(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_config_217=Cell::new(U);
store(&v_config_217,arg(args,0));
{
let v_handed_218=Cell::new(U);
store(&v_handed_218,c.method(c.global("Array"),S("from"),&[c.method(v_config_217.get(),S("slice"),&[c.get(c.load("m_endgame_gear_op1",super::m_endgame_gear_op1::init,"EGG_OFFSET")?,S("handedButton"))?,c.add(c.get(c.load("m_endgame_gear_op1",super::m_endgame_gear_op1::init,"EGG_OFFSET")?,S("handedButton"))?,D(6.0))])?])?);
return Ok({let left=B(!c.truth(c.call(c.load("m_endgame_gear_op1",super::m_endgame_gear_op1::init,"eggIsPlainLeftAction")?,U,&[v_handed_218.get()])?));if c.truth(left){c.method(v_handed_218.get(),S("some"),&[c.global("Boolean")])?}else{left}});
}
Ok(U)
}
// EggOp1HidClient_decodePhysicalButtonAction @ 510
fn v_EggOp1HidClient_decodePhysicalButtonAction_219(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_config_220=Cell::new(U);
let v_button_221=Cell::new(U);
let v_leftHanded_222=Cell::new(U);
store(&v_config_220,arg(args,0));
store(&v_button_221,arg(args,1));
store(&v_leftHanded_222,arg(args,2));
{
let v_offset_223=Cell::new(U);
if c.truth(B(c.eq(v_button_221.get(),D(0.0)))){return Ok(c.method(this,S("decodeActionAt"),&[v_config_220.get(),c.get(c.load("m_endgame_gear_op1",super::m_endgame_gear_op1::init,"EGG_OFFSET")?,S("handedButton"))?])?);}
store(&v_offset_223,c.call(c.load("m_endgame_gear_op1",super::m_endgame_gear_op1::init,"eggButtonMappingOffset")?,U,&[v_button_221.get(),v_leftHanded_222.get()])?);
if c.truth(B(c.eq(v_offset_223.get(),Null))){return Ok(c.obj(&[(S("key"),S("mouse-left"))]));}
return Ok(c.method(this,S("decodeActionAt"),&[v_config_220.get(),v_offset_223.get()])?);
}
Ok(U)
}
// EggOp1HidClient_decodeActionAt @ 518
fn v_EggOp1HidClient_decodeActionAt_224(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_config_225=Cell::new(U);
let v_offset_226=Cell::new(U);
store(&v_config_225,arg(args,0));
store(&v_offset_226,arg(args,1));
{

return Ok(c.call(c.load("m_endgame_gear_op1",super::m_endgame_gear_op1::init,"eggDecodeButtonAction")?,U,&[c.get(v_config_225.get(),v_offset_226.get())?,c.method(c.global("Array"),S("from"),&[c.method(v_config_225.get(),S("slice"),&[c.add(v_offset_226.get(),D(1.0)),c.add(v_offset_226.get(),D(6.0))])?])?])?);
}
Ok(U)
}
// EggOp1HidClient_writePhysicalButtonAction @ 521
fn v_EggOp1HidClient_writePhysicalButtonAction_227(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_config_228=Cell::new(U);
let v_button_229=Cell::new(U);
let v_action_230=Cell::new(U);
let v_leftHanded_231=Cell::new(U);
store(&v_config_228,arg(args,0));
store(&v_button_229,arg(args,1));
store(&v_action_230,arg(args,2));
store(&v_leftHanded_231,arg(args,3));
{
let v_offset_232=Cell::new(U);
if c.truth(B(c.eq(v_button_229.get(),D(0.0)))){{

let _=c.method(this,S("writeActionAt"),&[v_config_228.get(),c.get(c.load("m_endgame_gear_op1",super::m_endgame_gear_op1::init,"EGG_OFFSET")?,S("handedButton"))?,v_action_230.get()])?;
if c.truth(v_leftHanded_231.get()){{

let _=c.method(this,S("writeActionAt"),&[v_config_228.get(),c.add(c.get(c.load("m_endgame_gear_op1",super::m_endgame_gear_op1::init,"EGG_OFFSET")?,S("firstButton"))?,D(1.0)),c.obj(&[(S("type"),D(0.0)),
(S("params"),c.list(&[D(1.0),D(0.0),D(0.0),D(0.0),D(0.0)]))])])?;
}}
return Ok(U);
}}
store(&v_offset_232,c.call(c.load("m_endgame_gear_op1",super::m_endgame_gear_op1::init,"eggButtonMappingOffset")?,U,&[v_button_229.get(),v_leftHanded_231.get()])?);
if c.truth(B(c.eq(v_offset_232.get(),Null))){return Err(c.new_(c.global("Error"),&[c.concat(&[S(""),c.get(c.load("m_drivers_endgame_egg_op1_hid",super::m_drivers_endgame_egg_op1_hid::init,"EGG_BUTTON_NAMES")?,v_button_229.get())?,S(" has no writable mapping slot.")])])?);}
let _=c.method(this,S("writeActionAt"),&[v_config_228.get(),v_offset_232.get(),v_action_230.get()])?;
}
Ok(U)
}
// EggOp1HidClient_writeActionAt @ 534
fn v_EggOp1HidClient_writeActionAt_233(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_config_234=Cell::new(U);
let v_offset_235=Cell::new(U);
let v_action_236=Cell::new(U);
store(&v_config_234,arg(args,0));
store(&v_offset_235,arg(args,1));
store(&v_action_236,arg(args,2));
{

let _={let obj=v_config_234.get();let key=v_offset_235.get();c.set(obj,key,c.get(v_action_236.get(),S("type"))?)?};
{let v_index_238=Cell::new(U);store(&v_index_238,D(0.0));'v_loop_237: while c.truth(B(c.cmp(v_index_238.get(),D(5.0))<0.0)){c.step()?;'v_loop_237_next: {let _={let obj=v_config_234.get();let key=c.add(c.add(v_offset_235.get(),v_index_238.get()),D(1.0));c.set(obj,key,c.get(c.get(v_action_236.get(),S("params"))?,v_index_238.get())?)?};}let _={let old=v_index_238.get();let new=c.add(old,D(1.0));store(&v_index_238,new);new};}}
}
Ok(U)
}
// EggOp1HidClient_genericLod @ 539
fn v_EggOp1HidClient_genericLod_239(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_label_240=Cell::new(U);
store(&v_label_240,arg(args,0));
{

if c.truth(B(c.eq(v_label_240.get(),S("0.7 mm")))){return Ok(S("Low"));}
if c.truth({let left=B(c.eq(v_label_240.get(),S("1 mm")));if !c.truth(left){B(c.eq(v_label_240.get(),S("1.0 mm")))}else{left}}){return Ok(S("Medium"));}
if c.truth({let left=B(c.eq(v_label_240.get(),S("2 mm")));if !c.truth(left){B(c.eq(v_label_240.get(),S("2.0 mm")))}else{left}}){return Ok(S("High"));}
return Ok(Null);
}
Ok(U)
}
// callback @ 549
fn v_callback_243(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_change_242=caps[0];


{
let v_config_244=Cell::new(U);
let v_before_245=Cell::new(U);
if c.truth(B(!c.truth(c.get(this,S("modelKnown"))?))){let _=c.wait(c.method(this,S("identifyPairedMouse"),&[])?)?;}
if c.truth(B(!c.truth(c.get(this,S("modelKnown"))?))){return Err(c.new_(c.global("Error"),&[S("The mouse behind the dongle has not identified itself yet. Move it to wake it, then try again.")])?);}
store(&v_config_244,c.wait(c.method(this,S("readConfigRaw"),&[])?)?);
store(&v_before_245,c.method(v_config_244.get(),S("slice"),&[])?);
let _=c.call(c.val(v_change_242),U,&[v_config_244.get()])?;
if c.truth(c.get(c.get(this,S("profile"))?,S("wireless4k"))?){let _=c.wait(c.method(this,S("writeConfigBlocks"),&[v_before_245.get(),v_config_244.get()])?)?;}else{let _=c.wait(c.method(this,S("writeConfigRaw"),&[v_config_244.get()])?)?;}
return Ok(c.method(this,S("readConfigRaw"),&[])?);
}
Ok(U)
}
// EggOp1HidClient_updateConfig @ 548
fn v_EggOp1HidClient_updateConfig_241(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_change_242=c.slot(U);
c.assign(v_change_242,arg(args,0));
{

return Ok(c.method(this,S("run"),&[c.func(v_callback_243,true,Some(this),&[v_change_242])])?);
}
Ok(U)
}
// callback @ 566
fn v_callback_247(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(c.method(this,S("readConfigRaw"),&[])?)
}
// EggOp1HidClient_readConfig @ 565
fn v_EggOp1HidClient_readConfig_246(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.method(this,S("run"),&[c.func(v_callback_247,false,Some(this),&[])])?);
}
Ok(U)
}
// EggOp1HidClient_readConfigRaw @ 568
fn v_EggOp1HidClient_readConfigRaw_248(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_trace_249=Cell::new(U);
let _=c.wait(c.method(this,S("open"),&[])?)?;
store(&v_trace_249,c.list(&[]));
{let v_round_251=Cell::new(U);store(&v_round_251,D(0.0));'v_loop_250: while c.truth(B(c.cmp(v_round_251.get(),D(3.0))<0.0)){c.step()?;'v_loop_250_next: {{
let v_backoff_252=Cell::new(U);
let _=c.wait(c.method(this,S("sendCommand"),&[c.get(c.load("m_endgame_gear_op1",super::m_endgame_gear_op1::init,"EGG_OPERATION")?,S("load"))?])?)?;
let _=c.wait(c.method(this,S("delay"),&[D(80.0)])?)?;
store(&v_backoff_252,D(60.0));
{let v_attempt_254=Cell::new(U);store(&v_attempt_254,D(0.0));'v_loop_253: while c.truth(B(c.cmp(v_attempt_254.get(),D(6.0))<0.0)){c.step()?;'v_loop_253_next: {{

{'v_loop_255: for elem in c.items(c.list(&[c.get(c.load("m_endgame_gear_op1",super::m_endgame_gear_op1::init,"EGG_REPORT")?,S("command"))?,c.get(c.load("m_endgame_gear_op1",super::m_endgame_gear_op1::init,"EGG_REPORT")?,S("config"))?]))?{c.step()?;let v_reportId_256=Cell::new(U);store(&v_reportId_256,elem);'v_loop_255_next: {{

{let result=match (||->Result<Flow,V>{{
let v_received_257=Cell::new(U);
store(&v_received_257,c.wait(c.method(this,S("receiveFeature"),&[v_reportId_256.get(),c.load("m_endgame_gear_op1",super::m_endgame_gear_op1::init,"EGG_CONFIG_SIZE")?,c.get(this,S("configPayloadLength"))?])?)?);
if c.truth(c.method(this,S("isValidConfig"),&[c.get(v_received_257.get(),S("bytes"))?,c.get(v_received_257.get(),S("rawLength"))?])?){{

let _={let obj=c.get(v_received_257.get(),S("bytes"))?;let key=D(0.0);c.set(obj,key,c.get(c.load("m_endgame_gear_op1",super::m_endgame_gear_op1::init,"EGG_REPORT")?,S("config"))?)?};
return Ok(Flow::Return(c.get(v_received_257.get(),S("bytes"))?));
}}
let _=c.method(v_trace_249.get(),S("push"),&[c.concat(&[S("GET 0x"),c.method(v_reportId_256.get(),S("toString"),&[D(16.0)])?,S(" len="),c.get(v_received_257.get(),S("rawLength"))?,S("")])])?;
}Ok(Flow::Next)})(){Err(caught)=>(||->Result<Flow,V>{let v_error_258=Cell::new(U);store(&v_error_258,caught);{

let _=c.method(v_trace_249.get(),S("push"),&[{if c.truth(B(c.is_a(v_error_258.get(),c.global("Error")))){c.get(v_error_258.get(),S("message"))?}else{c.concat(&[S("GET 0x"),c.method(v_reportId_256.get(),S("toString"),&[D(16.0)])?,S(" failed")])}}])?;
}Ok(Flow::Next)})(),other=>other};match result? {Flow::Next=>{},Flow::Return(v)=>{return Ok(v);},Flow::Break=>{break 'v_loop_255;},Flow::Continue=>{break 'v_loop_255_next;}}}
}}}}
let _=c.wait(c.method(this,S("delay"),&[v_backoff_252.get()])?)?;
let _={store(&v_backoff_252,c.method(c.global("Math"),S("min"),&[D(c.num(v_backoff_252.get())*c.num(D(2.0))),D(400.0)])?)};
}}let _={let old=v_attempt_254.get();let new=c.add(old,D(1.0));store(&v_attempt_254,new);new};}}
}}let _={let old=v_round_251.get();let new=c.add(old,D(1.0));store(&v_round_251,new);new};}}
return Err(c.new_(c.global("Error"),&[c.concat(&[S("The EGG mouse did not return a valid configuration ("),c.method(c.method(v_trace_249.get(),S("slice"),&[D(-c.num(D(3.0)))])?,S("join"),&[S("; ")])?,S(").")])])?);
}
Ok(U)
}
// EggOp1HidClient_writeConfigRaw @ 595
fn v_EggOp1HidClient_writeConfigRaw_259(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_config_260=Cell::new(U);
store(&v_config_260,arg(args,0));
{
let v_payload_261=Cell::new(U);
let v_lastError_262=Cell::new(U);
let v_acknowledged_263=Cell::new(U);
store(&v_payload_261,c.new_(c.global("Uint8Array"),&[c.get(this,S("configPayloadLength"))?])?);
let _=c.method(v_payload_261.get(),S("set"),&[c.method(v_config_260.get(),S("subarray"),&[D(1.0),c.add(D(1.0),c.method(c.global("Math"),S("min"),&[D(c.num(c.get(v_config_260.get(),S("length"))?)-c.num(D(1.0))),c.get(v_payload_261.get(),S("length"))?])?)])?])?;
let _={let obj=v_payload_261.get();let key=D(0.0);c.set(obj,key,c.get(c.load("m_endgame_gear_op1",super::m_endgame_gear_op1::init,"EGG_OPERATION")?,S("store"))?)?};
store(&v_lastError_262,U);
{let v_attempt_265=Cell::new(U);store(&v_attempt_265,D(0.0));'v_loop_264: while c.truth(B(c.cmp(v_attempt_265.get(),D(4.0))<0.0)){c.step()?;'v_loop_264_next: {{

{let result=match (||->Result<Flow,V>{{

let _=c.wait(c.method(this,S("sendFeatureRecovering"),&[c.get(c.load("m_endgame_gear_op1",super::m_endgame_gear_op1::init,"EGG_REPORT")?,S("config"))?,v_payload_261.get(),B(c.eq(v_attempt_265.get(),D(0.0)))])?)?;
let _={store(&v_lastError_262,U)};
return Ok(Flow::Break);
}Ok(Flow::Next)})(){Err(caught)=>(||->Result<Flow,V>{let v_error_266=Cell::new(U);store(&v_error_266,caught);{

let _={store(&v_lastError_262,v_error_266.get())};
let _=c.wait(c.method(this,S("delay"),&[D(50.0)])?)?;
}Ok(Flow::Next)})(),other=>other};match result? {Flow::Next=>{},Flow::Return(v)=>{return Ok(v);},Flow::Break=>{break 'v_loop_264;},Flow::Continue=>{break 'v_loop_264_next;}}}
}}let _={let old=v_attempt_265.get();let new=c.add(old,D(1.0));store(&v_attempt_265,new);new};}}
if c.truth(v_lastError_262.get()){return Err(v_lastError_262.get());}
let _=c.wait(c.method(this,S("delay"),&[D(300.0)])?)?;
store(&v_acknowledged_263,c.wait(c.method(this,S("pollCommandOk"),&[D(8.0)])?)?);
if c.truth(B(!c.truth(v_acknowledged_263.get()))){return Err(c.new_(c.global("Error"),&[S("The EGG mouse did not acknowledge the configuration write.")])?);}
}
Ok(U)
}
// callback @ 627
fn v_callback_274(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_write_275=Cell::new(U);
store(&v_write_275,arg(args,0));
Ok(c.get(v_write_275.get(),S("command"))?)
}
// callback @ 626
fn v_callback_279(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_old_271=caps[0];
let v_index_278=caps[1];
let v_byte_280=Cell::new(U);
let v_i_281=Cell::new(U);
store(&v_byte_280,arg(args,0));
store(&v_i_281,arg(args,1));
Ok(B(!c.eq(v_byte_280.get(),c.get(c.get(c.get(c.val(v_old_271),c.val(v_index_278))?,S("payload"))?,v_i_281.get())?)))
}
// callback @ 626
fn v_callback_276(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_old_271=caps[0];
let v_write_277=Cell::new(U);
let v_index_278=c.slot(U);
store(&v_write_277,arg(args,0));
c.assign(v_index_278,arg(args,1));
Ok(c.method(c.get(v_write_277.get(),S("payload"))?,S("some"),&[c.func(v_callback_279,false,Some(this),&[v_old_271,v_index_278])])?)
}
// callback @ 628
fn v_callback_284(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_changed_273=caps[0];
let v_write_285=Cell::new(U);
store(&v_write_285,arg(args,0));
Ok(c.method(c.val(v_changed_273),S("has"),&[c.get(v_write_285.get(),S("command"))?])?)
}
// EggOp1HidClient_writeConfigBlocks @ 621
fn v_EggOp1HidClient_writeConfigBlocks_267(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_before_268=Cell::new(U);
let v_after_269=Cell::new(U);
store(&v_before_268,arg(args,0));
store(&v_after_269,arg(args,1));
{
let v_glass_270=Cell::new(U);
let v_old_271=c.slot(U);
let v_writes_272=Cell::new(U);
let v_changed_273=c.slot(U);
store(&v_glass_270,B(!c.eq(c.get(c.get(this,S("profile"))?,S("lodGlass"))?,Null)));
c.assign(v_old_271,c.call(c.load("m_endgame_gear_op1",super::m_endgame_gear_op1::init,"eggBlockWrites")?,U,&[v_before_268.get(),v_glass_270.get()])?);
store(&v_writes_272,c.call(c.load("m_endgame_gear_op1",super::m_endgame_gear_op1::init,"eggBlockWrites")?,U,&[v_after_269.get(),v_glass_270.get()])?);
c.assign(v_changed_273,c.new_(c.global("Set"),&[c.method(c.method(v_writes_272.get(),S("filter"),&[c.func(v_callback_276,false,Some(this),&[v_old_271])])?,S("map"),&[c.func(v_callback_274,false,Some(this),&[])])?])?);
{'v_loop_282: for elem in c.items(c.method(v_writes_272.get(),S("filter"),&[c.func(v_callback_284,false,Some(this),&[v_changed_273])])?)?{c.step()?;let v_write_283=Cell::new(U);store(&v_write_283,elem);'v_loop_282_next: {{

let _=c.wait(c.method(this,S("sendCommand"),&[c.get(v_write_283.get(),S("command"))?,c.list(&[D(15.0),c.get(v_write_283.get(),S("declaredLength"))?,D(0.0),D(0.0),c.get(v_write_283.get(),S("chunk"))?]),c.get(v_write_283.get(),S("payload"))?])?)?;
let _=c.wait(c.method(this,S("delay"),&[D(150.0)])?)?;
if c.truth(B(!c.truth(c.wait(c.method(this,S("pollCommandOk"),&[D(8.0)])?)?))){return Err(c.new_(c.global("Error"),&[S("The EGG mouse did not acknowledge the configuration write.")])?);}
}}}}
}
Ok(U)
}
// callback @ 637
fn v_callback_287(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_bestEffortVersion_288=Cell::new(U);
let _=c.wait(c.method(this,S("open"),&[])?)?;
let _=c.wait(c.method(this,S("sendCommand"),&[c.get(c.load("m_endgame_gear_op1",super::m_endgame_gear_op1::init,"EGG_OPERATION")?,S("firmware"))?])?)?;
let _=c.wait(c.method(this,S("delay"),&[D(50.0)])?)?;
store(&v_bestEffortVersion_288,Null);
{let v_attempt_290=Cell::new(U);store(&v_attempt_290,D(0.0));'v_loop_289: while c.truth(B(c.cmp(v_attempt_290.get(),D(5.0))<0.0)){c.step()?;'v_loop_289_next: {{
let v_response_291=Cell::new(U);
let v_version_292=Cell::new(U);
store(&v_response_291,c.wait(c.method(this,S("receiveFeature"),&[c.get(c.load("m_endgame_gear_op1",super::m_endgame_gear_op1::init,"EGG_REPORT")?,S("command"))?,c.load("m_endgame_gear_op1",super::m_endgame_gear_op1::init,"EGG_COMMAND_SIZE")?,c.get(this,S("commandPayloadLength"))?])?)?);
store(&v_version_292,c.call(c.load("m_endgame_gear_op1",super::m_endgame_gear_op1::init,"eggFormatFirmwareVersion")?,U,&[c.get(v_response_291.get(),S("bytes"))?])?);
if c.truth(B(!c.eq(v_version_292.get(),Null))){let _={store(&v_bestEffortVersion_288,v_version_292.get())};}
if c.truth({let left=B(c.eq(c.get(c.get(v_response_291.get(),S("bytes"))?,D(1.0))?,c.load("m_drivers_endgame_egg_op1_hid",super::m_drivers_endgame_egg_op1_hid::init,"STATUS_OK")?));if c.truth(left){B(!c.eq(v_version_292.get(),Null))}else{left}}){return Ok(v_version_292.get());}
let _=c.wait(c.method(this,S("delay"),&[D(c.num(D(50.0))*c.num(c.add(v_attempt_290.get(),D(1.0))))])?)?;
}}let _={let old=v_attempt_290.get();let new=c.add(old,D(1.0));store(&v_attempt_290,new);new};}}
return Ok(v_bestEffortVersion_288.get());
}
Ok(U)
}
// EggOp1HidClient_readFirmware @ 636
fn v_EggOp1HidClient_readFirmware_286(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.method(this,S("run"),&[c.func(v_callback_287,true,Some(this),&[])])?);
}
Ok(U)
}
// EggOp1HidClient_identifyPairedMouse @ 661
fn v_EggOp1HidClient_identifyPairedMouse_293(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

let _=c.wait(c.method(this,S("open"),&[])?)?;
let _=c.wait(c.method(this,S("sendCommand"),&[c.get(c.load("m_endgame_gear_op1",super::m_endgame_gear_op1::init,"EGG_OPERATION")?,S("mouseInfo"))?])?)?;
let _=c.wait(c.method(this,S("delay"),&[D(150.0)])?)?;
{let v_attempt_295=Cell::new(U);store(&v_attempt_295,D(0.0));'v_loop_294: while c.truth(B(c.cmp(v_attempt_295.get(),D(3.0))<0.0)){c.step()?;'v_loop_294_next: {{
let v_reply_296=Cell::new(U);
store(&v_reply_296,c.get(c.wait(c.method(this,S("receiveFeature"),&[c.get(c.load("m_endgame_gear_op1",super::m_endgame_gear_op1::init,"EGG_REPORT")?,S("command"))?,c.load("m_endgame_gear_op1",super::m_endgame_gear_op1::init,"EGG_COMMAND_SIZE")?,c.get(this,S("commandPayloadLength"))?])?)?,S("bytes"))?);
if c.truth({let left=B(c.eq(c.get(v_reply_296.get(),D(1.0))?,c.load("m_drivers_endgame_egg_op1_hid",super::m_drivers_endgame_egg_op1_hid::init,"STATUS_OK")?));if c.truth(left){B(c.eq(c.call(c.load("m_endgame_gear_op1",super::m_endgame_gear_op1::init,"eggReadUint16LE")?,U,&[v_reply_296.get(),D(16.0)])?,c.load("m_endgame_gear_op1",super::m_endgame_gear_op1::init,"EGG_VENDOR_ID")?))}else{left}}){{
let v_paired_297=Cell::new(U);
store(&v_paired_297,c.method(c.load("m_endgame_gear_op1",super::m_endgame_gear_op1::init,"EGG_DEVICE_PROFILES")?,S("get"),&[c.call(c.load("m_endgame_gear_op1",super::m_endgame_gear_op1::init,"eggReadUint16LE")?,U,&[v_reply_296.get(),D(18.0)])?])?);
if c.truth('v_opt_298: {c.get({let optional=v_paired_297.get();if optional.nil(){break 'v_opt_298 U;}optional},S("wireless4k"))?}){let _={let obj=this;let key=S("profile");c.set(obj,key,v_paired_297.get())?};}
let _={let obj=this;let key=S("modelKnown");c.set(obj,key,B(true))?};
return Ok(U);
}}
if c.truth({let left=B(!c.eq(c.get(v_reply_296.get(),D(1.0))?,c.load("m_drivers_endgame_egg_op1_hid",super::m_drivers_endgame_egg_op1_hid::init,"STATUS_BUSY")?));if c.truth(left){B(!c.eq(c.get(v_reply_296.get(),D(1.0))?,c.load("m_drivers_endgame_egg_op1_hid",super::m_drivers_endgame_egg_op1_hid::init,"STATUS_OK")?))}else{left}}){return Ok(U);}
let _=c.wait(c.method(this,S("delay"),&[D(c.num(D(200.0))*c.num(c.add(v_attempt_295.get(),D(1.0))))])?)?;
}}let _={let old=v_attempt_295.get();let new=c.add(old,D(1.0));store(&v_attempt_295,new);new};}}
}
Ok(U)
}
// EggOp1HidClient_sendCommand @ 681
fn v_EggOp1HidClient_sendCommand_299(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_operation_300=Cell::new(U);
let v_header_301=Cell::new(U);
let v_payload_302=Cell::new(U);
store(&v_operation_300,arg(args,0));
let v_v_303=arg(args,1);store(&v_header_301,if v_v_303.undef(){c.list(&[])}else{v_v_303});
store(&v_payload_302,arg(args,2));
{
let v_command_304=Cell::new(U);
store(&v_command_304,c.new_(c.global("Uint8Array"),&[c.get(this,S("commandPayloadLength"))?])?);
let _=c.method(v_command_304.get(),S("set"),&[c.list(&{let mut v_v_305=Vec::new();v_v_305.push(v_operation_300.get());v_v_305.extend(c.items(v_header_301.get())?);v_v_305})])?;
if c.truth(v_payload_302.get()){let _=c.method(v_command_304.get(),S("set"),&[v_payload_302.get(),D(15.0)])?;}
let _=c.wait(c.method(this,S("sendFeatureRecovering"),&[c.get(c.load("m_endgame_gear_op1",super::m_endgame_gear_op1::init,"EGG_REPORT")?,S("command"))?,v_command_304.get()])?)?;
}
Ok(U)
}
// callback @ 701
fn v_callback_312(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(U)
}
// EggOp1HidClient_sendFeatureRecovering @ 694
fn v_EggOp1HidClient_sendFeatureRecovering_306(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_reportId_307=Cell::new(U);
let v_data_308=Cell::new(U);
let v_recover_309=Cell::new(U);
store(&v_reportId_307,arg(args,0));
store(&v_data_308,arg(args,1));
let v_v_310=arg(args,2);store(&v_recover_309,if v_v_310.undef(){B(true)}else{v_v_310});
{

{let result=match (||->Result<Flow,V>{{

let _=c.wait(c.method(c.get(this,S("device"))?,S("sendFeatureReport"),&[v_reportId_307.get(),v_data_308.get()])?)?;
}Ok(Flow::Next)})(){Err(caught)=>(||->Result<Flow,V>{let v_error_311=Cell::new(U);store(&v_error_311,caught);{

if c.truth({let left=B(!c.truth(v_recover_309.get()));if !c.truth(left){B(!c.truth(c.call(c.load("m_drivers_endgame_stale_handle",super::m_drivers_endgame_stale_handle::init,"isStaleHandleError")?,U,&[v_error_311.get()])?))}else{left}}){return Err(v_error_311.get());}
let _=c.wait(c.method(c.method(c.get(this,S("device"))?,S("close"),&[])?,S("catch"),&[c.func(v_callback_312,false,Some(this),&[])])?)?;
let _=c.wait(c.method(this,S("open"),&[])?)?;
let _=c.wait(c.method(c.get(this,S("device"))?,S("sendFeatureReport"),&[v_reportId_307.get(),v_data_308.get()])?)?;
}Ok(Flow::Next)})(),other=>other};match result? {Flow::Next=>{},Flow::Return(v)=>{return Ok(v);},Flow::Break=>{unreachable!();},Flow::Continue=>{unreachable!();}}}
}
Ok(U)
}
// EggOp1HidClient_pollCommandOk @ 706
fn v_EggOp1HidClient_pollCommandOk_313(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_attempts_314=Cell::new(U);
store(&v_attempts_314,arg(args,0));
{
let v_backoff_315=Cell::new(U);
store(&v_backoff_315,D(60.0));
{let v_attempt_317=Cell::new(U);store(&v_attempt_317,D(0.0));'v_loop_316: while c.truth(B(c.cmp(v_attempt_317.get(),v_attempts_314.get())<0.0)){c.step()?;'v_loop_316_next: {{
let v_response_318=Cell::new(U);
store(&v_response_318,c.wait(c.method(this,S("receiveFeature"),&[c.get(c.load("m_endgame_gear_op1",super::m_endgame_gear_op1::init,"EGG_REPORT")?,S("command"))?,c.load("m_endgame_gear_op1",super::m_endgame_gear_op1::init,"EGG_COMMAND_SIZE")?,c.get(this,S("commandPayloadLength"))?])?)?);
if c.truth(B(c.eq(c.get(c.get(v_response_318.get(),S("bytes"))?,D(1.0))?,c.load("m_drivers_endgame_egg_op1_hid",super::m_drivers_endgame_egg_op1_hid::init,"STATUS_OK")?))){return Ok(B(true));}
if c.truth({let left=B(!c.eq(c.get(c.get(v_response_318.get(),S("bytes"))?,D(1.0))?,c.load("m_drivers_endgame_egg_op1_hid",super::m_drivers_endgame_egg_op1_hid::init,"STATUS_BUSY")?));if c.truth(left){B(c.cmp(v_attempt_317.get(),D(1.0))>0.0)}else{left}}){return Ok(B(false));}
let _=c.wait(c.method(this,S("delay"),&[v_backoff_315.get()])?)?;
let _={store(&v_backoff_315,c.method(c.global("Math"),S("min"),&[D(c.num(v_backoff_315.get())*c.num(D(2.0))),D(400.0)])?)};
}}let _={let old=v_attempt_317.get();let new=c.add(old,D(1.0));store(&v_attempt_317,new);new};}}
return Ok(B(false));
}
Ok(U)
}
// callback @ 722
fn v_callback_328(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_reportId_320=caps[0];
let v_reject_327=caps[1];


Ok(c.call(c.val(v_reject_327),U,&[c.new_(c.global("Error"),&[c.concat(&[S("GET 0x"),c.method(c.val(v_reportId_320),S("toString"),&[D(16.0)])?,S(" timed out")])])?])?)
}
// callback @ 722
fn v_callback_325(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_reportId_320=caps[0];
let v___326=Cell::new(U);
let v_reject_327=c.slot(U);
store(&v___326,arg(args,0));
c.assign(v_reject_327,arg(args,1));
Ok(c.method(c.global("window"),S("setTimeout"),&[c.func(v_callback_328,false,Some(this),&[v_reportId_320,v_reject_327]),D(3000.0)])?)
}
// EggOp1HidClient_receiveFeature @ 719
fn v_EggOp1HidClient_receiveFeature_319(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_reportId_320=c.slot(U);
let v_expectedTotal_321=Cell::new(U);
let v_payloadLength_322=Cell::new(U);
c.assign(v_reportId_320,arg(args,0));
store(&v_expectedTotal_321,arg(args,1));
store(&v_payloadLength_322,arg(args,2));
{
let v_view_323=Cell::new(U);
let v_raw_324=Cell::new(U);
store(&v_view_323,c.wait(c.method(c.global("Promise"),S("race"),&[c.list(&[c.method(c.get(this,S("device"))?,S("receiveFeatureReport"),&[c.val(v_reportId_320)])?,c.new_(c.global("Promise"),&[c.func(v_callback_325,false,Some(this),&[v_reportId_320])])?])])?)?);
store(&v_raw_324,c.new_(c.global("Uint8Array"),&[c.method(c.get(v_view_323.get(),S("buffer"))?,S("slice"),&[c.get(v_view_323.get(),S("byteOffset"))?,c.add(c.get(v_view_323.get(),S("byteOffset"))?,c.get(v_view_323.get(),S("byteLength"))?)])?])?);
return Ok(c.obj(&[(S("bytes"),c.method(this,S("normalizeFeature"),&[v_raw_324.get(),c.val(v_reportId_320),v_expectedTotal_321.get(),v_payloadLength_322.get()])?),
(S("rawLength"),c.get(v_raw_324.get(),S("length"))?)]));
}
Ok(U)
}
// EggOp1HidClient_normalizeFeature @ 730
fn v_EggOp1HidClient_normalizeFeature_329(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_raw_330=Cell::new(U);
let v_reportId_331=Cell::new(U);
let v_expectedTotal_332=Cell::new(U);
let v_payloadLength_333=Cell::new(U);
store(&v_raw_330,arg(args,0));
store(&v_reportId_331,arg(args,1));
store(&v_expectedTotal_332,arg(args,2));
store(&v_payloadLength_333,arg(args,3));
{

return Ok(c.call(c.load("m_endgame_gear_op1",super::m_endgame_gear_op1::init,"eggNormalizeFeatureReport")?,U,&[v_raw_330.get(),v_reportId_331.get(),v_expectedTotal_332.get(),v_payloadLength_333.get()])?);
}
Ok(U)
}
// EggOp1HidClient_isValidConfig @ 733
fn v_EggOp1HidClient_isValidConfig_334(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_config_335=Cell::new(U);
let v_rawLength_336=Cell::new(U);
store(&v_config_335,arg(args,0));
store(&v_rawLength_336,arg(args,1));
{
let v_stages_337=Cell::new(U);
let v_divider_338=Cell::new(U);
let v_cpi_339=Cell::new(U);
store(&v_stages_337,c.get(v_config_335.get(),c.get(c.load("m_endgame_gear_op1",super::m_endgame_gear_op1::init,"EGG_OFFSET")?,S("cpiLevels"))?)?);
store(&v_divider_338,c.get(v_config_335.get(),c.get(c.load("m_endgame_gear_op1",super::m_endgame_gear_op1::init,"EGG_OFFSET")?,S("pollingDivider"))?)?);
store(&v_cpi_339,c.call(c.load("m_endgame_gear_op1",super::m_endgame_gear_op1::init,"eggReadUint16LE")?,U,&[v_config_335.get(),c.add(c.get(c.load("m_endgame_gear_op1",super::m_endgame_gear_op1::init,"EGG_OFFSET")?,S("firstCpiSplit"))?,D(1.0))])?);
return Ok({let left={let left={let left={let left={let left={let left=B(c.cmp(v_rawLength_336.get(),D(131.0))>=0.0);if c.truth(left){B(c.eq(c.get(v_config_335.get(),D(1.0))?,c.load("m_drivers_endgame_egg_op1_hid",super::m_drivers_endgame_egg_op1_hid::init,"STATUS_OK")?))}else{left}};if c.truth(left){B(c.cmp(v_stages_337.get(),D(1.0))>=0.0)}else{left}};if c.truth(left){B(c.cmp(v_stages_337.get(),D(4.0))<=0.0)}else{left}};if c.truth(left){B(c.cmp(v_divider_338.get(),D(1.0))>=0.0)}else{left}};if c.truth(left){B(c.cmp(v_divider_338.get(),D(255.0))<=0.0)}else{left}};if c.truth(left){c.call(c.load("m_endgame_gear_op1",super::m_endgame_gear_op1::init,"eggIsValidCpi")?,U,&[c.get(this,S("profile"))?,v_cpi_339.get()])?}else{left}});
}
Ok(U)
}
// callback @ 747
fn v_callback_350(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_reportId_341=caps[0];
let v_report_351=Cell::new(U);
store(&v_report_351,arg(args,0));
Ok(B(c.eq(c.get(v_report_351.get(),S("reportId"))?,c.val(v_reportId_341))))
}
// callback @ 745
fn v_callback_345(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_reportId_341=caps[0];
let v_reports_343=caps[1];
let v_collect_344=caps[2];
let v_collections_346=Cell::new(U);
store(&v_collections_346,arg(args,0));
{

{'v_loop_347: for elem in c.items({let left=v_collections_346.get();if left.nil(){c.list(&[])}else{left}})?{c.step()?;let v_collection_348=Cell::new(U);store(&v_collection_348,elem);'v_loop_347_next: {{

let _=c.method(c.val(v_reports_343),S("push"),&{let mut v_v_349=Vec::new();v_v_349.extend(c.items(c.method({let left=c.get(v_collection_348.get(),S("featureReports"))?;if left.nil(){c.list(&[])}else{left}},S("filter"),&[c.func(v_callback_350,false,Some(this),&[v_reportId_341])])?)?);v_v_349})?;
let _=c.call(c.val(v_collect_344),U,&[{let left=c.get(v_collection_348.get(),S("children"))?;if left.nil(){c.list(&[])}else{left}}])?;
}}}}
}
Ok(U)
}
// callback @ 753
fn v_callback_355(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_sum_356=Cell::new(U);
let v_item_357=Cell::new(U);
store(&v_sum_356,arg(args,0));
store(&v_item_357,arg(args,1));
Ok(c.add(v_sum_356.get(),D(c.num(c.get(v_item_357.get(),S("reportSize"))?)*c.num(c.get(v_item_357.get(),S("reportCount"))?))))
}
// EggOp1HidClient_featurePayloadLength @ 743
fn v_EggOp1HidClient_featurePayloadLength_340(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_reportId_341=c.slot(U);
let v_fallback_342=Cell::new(U);
c.assign(v_reportId_341,arg(args,0));
store(&v_fallback_342,arg(args,1));
{
let v_reports_343=c.slot(U);
let v_collect_344=c.slot(U);
c.assign(v_reports_343,c.list(&[]));
c.assign(v_collect_344,c.func(v_callback_345,false,Some(this),&[v_reportId_341,v_reports_343,v_collect_344]));
let _=c.call(c.val(v_collect_344),U,&[{let left=c.get(c.get(this,S("device"))?,S("collections"))?;if left.nil(){c.list(&[])}else{left}}])?;
{'v_loop_352: for elem in c.items(c.val(v_reports_343))?{c.step()?;let v_report_353=Cell::new(U);store(&v_report_353,elem);'v_loop_352_next: {{
let v_bits_354=Cell::new(U);
store(&v_bits_354,c.method({let left=c.get(v_report_353.get(),S("items"))?;if left.nil(){c.list(&[])}else{left}},S("reduce"),&[c.func(v_callback_355,false,Some(this),&[]),D(0.0)])?);
if c.truth(B(c.cmp(v_bits_354.get(),D(0.0))>0.0)){return Ok(c.method(c.global("Math"),S("ceil"),&[D(c.num(v_bits_354.get())/c.num(D(8.0)))])?);}
}}}}
return Ok(v_fallback_342.get());
}
Ok(U)
}
// EggOp1HidClient_decodePollingRate @ 759
fn v_EggOp1HidClient_decodePollingRate_358(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_divider_359=Cell::new(U);
store(&v_divider_359,arg(args,0));
{

if c.truth(B(!c.truth(v_divider_359.get()))){return Err(c.new_(c.global("Error"),&[S("The mouse reported an invalid polling-rate divider.")])?);}
if c.truth({let left=c.get(c.get(this,S("profile"))?,S("wireless4k"))?;if c.truth(left){B(c.eq(v_divider_359.get(),c.get(c.load("m_endgame_gear_op1",super::m_endgame_gear_op1::init,"EGG_4K_OFFSET")?,S("powerSavePolling"))?))}else{left}}){return Ok(D(1000.0));}
return Ok(D(c.num(D(8000.0))/c.num(v_divider_359.get())));
}
Ok(U)
}
// callback @ 768
fn v_callback_363(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(U)
}
// EggOp1HidClient_run @ 766
fn v_EggOp1HidClient_run_360(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_operation_361=Cell::new(U);
store(&v_operation_361,arg(args,0));
{
let v_pending_362=Cell::new(U);
store(&v_pending_362,c.method(c.get(this,S("chain"))?,S("then"),&[v_operation_361.get(),v_operation_361.get()])?);
let _={let obj=this;let key=S("chain");c.set(obj,key,c.method(v_pending_362.get(),S("catch"),&[c.func(v_callback_363,false,Some(this),&[])])?)?};
return Ok(v_pending_362.get());
}
Ok(U)
}
// callback @ 772
fn v_callback_366(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_milliseconds_365=caps[0];
let v_resolve_367=Cell::new(U);
store(&v_resolve_367,arg(args,0));
Ok(c.method(c.global("window"),S("setTimeout"),&[v_resolve_367.get(),c.val(v_milliseconds_365)])?)
}
// EggOp1HidClient_delay @ 771
fn v_EggOp1HidClient_delay_364(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_milliseconds_365=c.slot(U);
c.assign(v_milliseconds_365,arg(args,0));
{

return Ok(c.new_(c.global("Promise"),&[c.func(v_callback_366,false,Some(this),&[v_milliseconds_365])])?);
}
Ok(U)
}
// callback @ 31
fn v_callback_369(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_event_370=Cell::new(U);
store(&v_event_370,arg(args,0));
{
let v_type_371=Cell::new(U);
if c.truth({let left=B(!c.eq(c.get(v_event_370.get(),S("reportId"))?,c.get(c.load("m_endgame_gear_op1",super::m_endgame_gear_op1::init,"EGG_REPORT")?,S("event"))?));if !c.truth(left){B(c.cmp(c.get(c.get(v_event_370.get(),S("data"))?,S("byteLength"))?,D(2.0))<0.0)}else{left}}){return Ok(U);}
store(&v_type_371,c.method(c.get(v_event_370.get(),S("data"))?,S("getUint8"),&[D(0.0)])?);
if c.truth({let left=B(c.eq(v_type_371.get(),D(2.0)));if !c.truth(left){B(c.eq(v_type_371.get(),D(6.0)))}else{left}}){let _='v_opt_372: {{let recv=this;let meth={let optional=c.get(recv,S("onDeviceChange"))?;if optional.nil(){break 'v_opt_372 U;}optional};c.call(meth,recv,&[])?}};}
}
Ok(U)
}
// EggOp1HidClient_fields @ 0
fn v_EggOp1HidClient_fields_368(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

let _={let obj=this;let key=S("chain");c.set(obj,key,c.method(c.global("Promise"),S("resolve"),&[])?)?};
let _={let obj=this;let key=S("configPayloadLength");c.set(obj,key,D(c.num(c.load("m_endgame_gear_op1",super::m_endgame_gear_op1::init,"EGG_CONFIG_SIZE")?)-c.num(D(1.0))))?};
let _={let obj=this;let key=S("commandPayloadLength");c.set(obj,key,D(c.num(c.load("m_endgame_gear_op1",super::m_endgame_gear_op1::init,"EGG_COMMAND_SIZE")?)-c.num(D(1.0))))?};
let _={let obj=this;let key=S("firmwareVersion");c.set(obj,key,U)?};
let _={let obj=this;let key=S("modelKnown");c.set(obj,key,U)?};
let _={let obj=this;let key=S("profile");c.set(obj,key,U)?};
let _={let obj=this;let key=S("onDeviceChange");c.set(obj,key,U)?};
let _={let obj=this;let key=S("onInputReport");c.set(obj,key,c.func(v_callback_369,false,Some(this),&[]))?};
let _={let obj=this;let key=S("device");c.set(obj,key,U)?};
}
Ok(U)
}
