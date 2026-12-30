// Native Rust port of @openmouse/protocol 0.92.0. AGPL-3.0-or-later. See tools/translate.mjs.
// asus/index.js
use crate::*;
pub(super) fn init(c:&Ctx)->R{
let this=U;
c.define("m_asus_index","asusSetButtonMappingRequest",c.func(v_asusSetButtonMappingRequest_1,false,None,&[]));
c.define("m_asus_index","zoneId",c.func(v_zoneId_8,false,None,&[]));
c.define("m_asus_index","settingField",c.func(v_settingField_11,false,None,&[]));
c.define("m_asus_index","settingOffset",c.func(v_settingOffset_14,false,None,&[]));
c.define("m_asus_index","requirePrefix",c.func(v_requirePrefix_17,false,None,&[]));
c.define("m_asus_index","readUint16LE",c.func(v_readUint16LE_25,false,None,&[]));
c.define("m_asus_index","readInt16LE",c.func(v_readInt16LE_28,false,None,&[]));
c.define("m_asus_index","decodeDpi",c.func(v_decodeDpi_32,false,None,&[]));
c.define("m_asus_index","request",c.func(v_request_35,false,None,&[]));
c.define("m_asus_index","requireStage",c.func(v_requireStage_38,false,None,&[]));
c.define("m_asus_index","asusDecodeSettings",c.func(v_asusDecodeSettings_41,false,None,&[]));
c.define("m_asus_index","asusDecodeDpiXY",c.func(v_asusDecodeDpiXY_56,false,None,&[]));
c.define("m_asus_index","asusDecodeDpiColors",c.func(v_asusDecodeDpiColors_62,false,None,&[]));
c.define("m_asus_index","asusDecodeFirmware",c.func(v_asusDecodeFirmware_69,false,None,&[]));
c.define("m_asus_index","asusDecodeProfile",c.func(v_asusDecodeProfile_74,false,None,&[]));
c.define("m_asus_index","asusDecodeLiftOffDistance",c.func(v_asusDecodeLiftOffDistance_80,false,None,&[]));
c.define("m_asus_index","asusDecodeLighting",c.func(v_asusDecodeLighting_83,false,None,&[]));
c.define("m_asus_index","asusDecodeBattery",c.func(v_asusDecodeBattery_88,false,None,&[]));
c.define("m_asus_index","asusDecodePowerInfo",c.func(v_asusDecodePowerInfo_90,false,None,&[]));
c.define("m_asus_index","asusReadSettingsRequest",c.func(v_asusReadSettingsRequest_94,false,None,&[]));
c.define("m_asus_index","asusReadDpiXYRequest",c.func(v_asusReadDpiXYRequest_95,false,None,&[]));
c.define("m_asus_index","asusReadDpiColorsRequest",c.func(v_asusReadDpiColorsRequest_96,false,None,&[]));
c.define("m_asus_index","asusReadProfileRequest",c.func(v_asusReadProfileRequest_97,false,None,&[]));
c.define("m_asus_index","asusReadLiftOffRequest",c.func(v_asusReadLiftOffRequest_98,false,None,&[]));
c.define("m_asus_index","asusReadLightingRequest",c.func(v_asusReadLightingRequest_99,false,None,&[]));
c.define("m_asus_index","asusReadBatteryRequest",c.func(v_asusReadBatteryRequest_102,false,None,&[]));
c.define("m_asus_index","asusReadPowerInfoRequest",c.func(v_asusReadPowerInfoRequest_103,false,None,&[]));
c.define("m_asus_index","asusSetDpiRequest",c.func(v_asusSetDpiRequest_104,false,None,&[]));
c.define("m_asus_index","asusSetActiveDpiStageRequest",c.func(v_asusSetActiveDpiStageRequest_111,false,None,&[]));
c.define("m_asus_index","asusSetPollingRateRequest",c.func(v_asusSetPollingRateRequest_114,false,None,&[]));
c.define("m_asus_index","asusSetProfileRequest",c.func(v_asusSetProfileRequest_120,false,None,&[]));
c.define("m_asus_index","asusSetAngleSnappingRequest",c.func(v_asusSetAngleSnappingRequest_123,false,None,&[]));
c.define("m_asus_index","asusSetAngleTuningRequest",c.func(v_asusSetAngleTuningRequest_126,false,None,&[]));
c.define("m_asus_index","asusSetDebounceRequest",c.func(v_asusSetDebounceRequest_129,false,None,&[]));
c.define("m_asus_index","asusSetLiftOffRequest",c.func(v_asusSetLiftOffRequest_134,false,None,&[]));
c.define("m_asus_index","asusStartSurfaceCalibrationRequest",c.func(v_asusStartSurfaceCalibrationRequest_136,false,None,&[]));
c.define("m_asus_index","asusSetLightingRequest",c.func(v_asusSetLightingRequest_137,false,None,&[]));
c.define("m_asus_index","asusSetLightingSyncRequest",c.func(v_asusSetLightingSyncRequest_147,false,None,&[]));
c.define("m_asus_index","asusSetPowerConfigRequest",c.func(v_asusSetPowerConfigRequest_149,false,None,&[]));
c.define("m_asus_index","asusSaveRequest",c.func(v_asusSaveRequest_152,false,None,&[]));
c.define("m_asus_index","asusFactoryResetRequest",c.func(v_asusFactoryResetRequest_153,false,None,&[]));
c.define("m_asus_index","asusRestorePresetSurfaceRequest",c.func(v_asusRestorePresetSurfaceRequest_154,false,None,&[]));
c.define("m_asus_index","ASUS_VENDOR_ID",D(2821.0));
c.define("m_asus_index","ASUS_USAGE_PAGE",D(65281.0));
c.define("m_asus_index","ASUS_USAGE",D(1.0));
c.define("m_asus_index","ASUS_REPORT_ID",D(0.0));
c.define("m_asus_index","ASUS_REPORT_SIZE",D(64.0));
c.define("m_asus_index","ASUS_POLLING_RATES",c.list(&[D(125.0),D(250.0),D(500.0),D(1000.0),D(2000.0),D(4000.0),D(8000.0)]));
c.define("m_asus_index","ASUS_DEBOUNCE_MS",c.list(&[D(12.0),D(16.0),D(20.0),D(24.0),D(28.0),D(32.0)]));
c.define("m_asus_index","ASUS_SLEEP_MINUTES",c.list(&[D(1.0),D(2.0),D(3.0),D(5.0),D(10.0)]));
c.define("m_asus_index","ASUS_SLEEP_NEVER",D(255.0));
c.define("m_asus_index","ASUS_LOW_BATTERY_WARNINGS",c.list(&[D(0.0),D(10.0),D(20.0),D(30.0),D(40.0),D(50.0)]));
c.define("m_asus_index","ASUS_BUTTONS",c.list(&[S("left"),S("right"),S("wheel"),S("back"),S("forward"),S("wheelUp"),S("wheelDown"),S("dpiSwitch")]));
c.define("m_asus_index","ASUS_BUTTON_RESET_ORDER",c.list(&[S("right"),S("back"),S("forward"),S("left"),S("wheelUp"),S("wheel"),S("wheelDown"),S("dpiSwitch")]));
c.define("m_asus_index","ASUS_MOUSE_ACTIONS",c.list(&[S("left"),S("right"),S("wheel"),S("back"),S("forward"),S("dpiSwitch"),S("sniper"),S("wheelUp"),S("wheelDown"),S("doubleClick")]));
c.define("m_asus_index","ASUS_MULTIMEDIA_ACTIONS",c.list(&[S("volumeUp"),S("volumeDown"),S("mute"),S("playPause"),S("previous"),S("next"),S("stop")]));
c.define("m_asus_index","ASUS_BUTTON_CODES",c.obj(&[(S("left"),D(496.0)),
(S("right"),D(497.0)),
(S("wheel"),D(498.0)),
(S("back"),D(484.0)),
(S("forward"),D(485.0)),
(S("wheelUp"),D(488.0)),
(S("wheelDown"),D(489.0)),
(S("dpiSwitch"),D(486.0))]));
c.define("m_asus_index","ASUS_MOUSE_ACTION_CODES",c.obj(&[(S("left"),D(496.0)),
(S("right"),D(497.0)),
(S("wheel"),D(498.0)),
(S("back"),D(484.0)),
(S("forward"),D(485.0)),
(S("dpiSwitch"),D(486.0)),
(S("sniper"),D(487.0)),
(S("wheelUp"),D(488.0)),
(S("wheelDown"),D(489.0)),
(S("doubleClick"),D(483.0))]));
c.define("m_asus_index","ASUS_MULTIMEDIA_ACTION_CODES",c.obj(&[(S("volumeUp"),D(246.0)),
(S("volumeDown"),D(245.0)),
(S("mute"),D(244.0)),
(S("playPause"),D(240.0)),
(S("previous"),D(242.0)),
(S("next"),D(243.0)),
(S("stop"),D(241.0))]));
c.define("m_asus_index","ASUS_DISABLED_ACTION",D(511.0));
c.define("m_asus_index","FIELD_RATE",D(0.0));
c.define("m_asus_index","FIELD_DEBOUNCE",D(1.0));
c.define("m_asus_index","FIELD_SNAPPING",D(2.0));
c.define("m_asus_index","FIELD_ANGLE",D(3.0));
c.define("m_asus_index","ZONE_IDS",c.list(&[S("Logo"),S("Scroll wheel"),S("Underglow")]));
Ok(U)
}
// asusSetButtonMappingRequest @ 132
fn v_asusSetButtonMappingRequest_1(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_button_2=Cell::new(U);
let v_action_3=Cell::new(U);
store(&v_button_2,arg(args,0));
store(&v_action_3,arg(args,1));
{
let v_code_4=Cell::new(U);
let v_buttonCode_5=Cell::new(U);
store(&v_code_4,U);
'v_switch_6:{let disc=c.get(v_action_3.get(),S("type"))?;let start=if c.eq(disc,S("default")){0}else if c.eq(disc,S("mouse")){1}else if c.eq(disc,S("keyboard")){2}else if c.eq(disc,S("multimedia")){3}else if c.eq(disc,S("disabled")){4}else {5};if start<=0 {let _={store(&v_code_4,c.get(c.load("m_asus_index",super::m_asus_index::init,"ASUS_BUTTON_CODES")?,v_button_2.get())?)};
break 'v_switch_6;}
if start<=1 {let _={store(&v_code_4,c.get(c.load("m_asus_index",super::m_asus_index::init,"ASUS_MOUSE_ACTION_CODES")?,c.get(v_action_3.get(),S("action"))?)?)};
break 'v_switch_6;}
if start<=2 {if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[c.get(v_action_3.get(),S("usage"))?])?));if !c.truth(left){B(c.cmp(c.get(v_action_3.get(),S("usage"))?,D(4.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(c.get(v_action_3.get(),S("usage"))?,D(255.0))>0.0)}else{left}}){{

return Err(c.new_(c.global("Error"),&[S("ASUS keyboard actions need a single HID usage from 0x04 to 0xff.")])?);
}}
let _={store(&v_code_4,c.get(v_action_3.get(),S("usage"))?)};
break 'v_switch_6;}
if start<=3 {{
let v_media_7=Cell::new(U);
store(&v_media_7,c.get(c.load("m_asus_index",super::m_asus_index::init,"ASUS_MULTIMEDIA_ACTION_CODES")?,c.get(v_action_3.get(),S("action"))?)?);
if c.truth(B(c.eq(v_media_7.get(),U))){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("Unsupported ASUS multimedia action: "),c.get(v_action_3.get(),S("action"))?,S("")])])?);
}}
let _={store(&v_code_4,v_media_7.get())};
break 'v_switch_6;
}}
if start<=4 {let _={store(&v_code_4,c.load("m_asus_index",super::m_asus_index::init,"ASUS_DISABLED_ACTION")?)};
break 'v_switch_6;}}
store(&v_buttonCode_5,c.get(c.load("m_asus_index",super::m_asus_index::init,"ASUS_BUTTON_CODES")?,v_button_2.get())?);
return Ok(c.call(c.load("m_asus_index",super::m_asus_index::init,"request")?,U,&[D(81.0),D(33.0),D(0.0),D(0.0),D((c.int(v_buttonCode_5.get())&c.int(D(255.0)))as f64),D((c.int(v_buttonCode_5.get())>>(c.int(D(8.0))&31))as f64),D((c.int(v_code_4.get())&c.int(D(255.0)))as f64),D((c.int(v_code_4.get())>>(c.int(D(8.0))&31))as f64)])?);
}
Ok(U)
}
// zoneId @ 170
fn v_zoneId_8(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_model_9=Cell::new(U);
let v_zone_10=Cell::new(U);
store(&v_model_9,arg(args,0));
store(&v_zone_10,arg(args,1));
{

return Ok(c.method(c.load("m_asus_index",super::m_asus_index::init,"ZONE_IDS")?,S("indexOf"),&[c.get(c.get(v_model_9.get(),S("zones"))?,v_zone_10.get())?])?);
}
Ok(U)
}
// settingField @ 173
fn v_settingField_11(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_model_12=Cell::new(U);
let v_field_13=Cell::new(U);
store(&v_model_12,arg(args,0));
store(&v_field_13,arg(args,1));
{

return Ok(c.add(c.get(v_model_12.get(),S("dpiStages"))?,v_field_13.get()));
}
Ok(U)
}
// settingOffset @ 176
fn v_settingOffset_14(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_model_15=Cell::new(U);
let v_field_16=Cell::new(U);
store(&v_model_15,arg(args,0));
store(&v_field_16,arg(args,1));
{

return Ok(c.add(c.add(D(4.0),D(c.num(c.get(v_model_15.get(),S("dpiStages"))?)*c.num(D(2.0)))),D(c.num(v_field_16.get())*c.num(D(2.0)))));
}
Ok(U)
}
// callback @ 183
fn v_callback_22(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_data_18=caps[0];
let v_name_20=caps[1];
let v_byte_23=Cell::new(U);
let v_i_24=Cell::new(U);
store(&v_byte_23,arg(args,0));
store(&v_i_24,arg(args,1));
{

if c.truth(B(!c.eq(c.get(c.val(v_data_18),v_i_24.get())?,v_byte_23.get()))){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S(""),c.val(v_name_20),S(" reply has unexpected byte "),v_i_24.get(),S(": 0x"),c.method(c.method(c.get(c.val(v_data_18),v_i_24.get())?,S("toString"),&[D(16.0)])?,S("padStart"),&[D(2.0),S("0")])?,S("")])])?);
}}
}
Ok(U)
}
// requirePrefix @ 179
fn v_requirePrefix_17(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_data_18=c.slot(U);
let v_expected_19=Cell::new(U);
let v_name_20=c.slot(U);
let v_minLength_21=Cell::new(U);
c.assign(v_data_18,arg(args,0));
store(&v_expected_19,arg(args,1));
c.assign(v_name_20,arg(args,2));
store(&v_minLength_21,arg(args,3));
{

if c.truth(B(c.cmp(c.get(c.val(v_data_18),S("length"))?,v_minLength_21.get())<0.0)){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S(""),c.val(v_name_20),S(" reply is too short.")])])?);
}}
let _=c.method(v_expected_19.get(),S("forEach"),&[c.func(v_callback_22,false,Some(this),&[v_data_18,v_name_20])])?;
}
Ok(U)
}
// readUint16LE @ 189
fn v_readUint16LE_25(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_data_26=Cell::new(U);
let v_offset_27=Cell::new(U);
store(&v_data_26,arg(args,0));
store(&v_offset_27,arg(args,1));
{

return Ok(D((c.int(c.get(v_data_26.get(),v_offset_27.get())?)|c.int(D((c.int(c.get(v_data_26.get(),c.add(v_offset_27.get(),D(1.0)))?)<<(c.int(D(8.0))&31))as f64)))as f64));
}
Ok(U)
}
// readInt16LE @ 192
fn v_readInt16LE_28(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_data_29=Cell::new(U);
let v_offset_30=Cell::new(U);
store(&v_data_29,arg(args,0));
store(&v_offset_30,arg(args,1));
{
let v_raw_31=Cell::new(U);
store(&v_raw_31,c.call(c.load("m_asus_index",super::m_asus_index::init,"readUint16LE")?,U,&[v_data_29.get(),v_offset_30.get()])?);
return Ok({if c.truth(D((c.int(v_raw_31.get())&c.int(D(32768.0)))as f64)){D(c.num(v_raw_31.get())-c.num(D(65536.0)))}else{v_raw_31.get()}});
}
Ok(U)
}
// decodeDpi @ 196
fn v_decodeDpi_32(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_model_33=Cell::new(U);
let v_value_34=Cell::new(U);
store(&v_model_33,arg(args,0));
store(&v_value_34,arg(args,1));
{

return Ok(D(c.num(c.add(v_value_34.get(),D(1.0)))*c.num(c.get(v_model_33.get(),S("dpiStep"))?)));
}
Ok(U)
}
// request @ 199
fn v_request_35(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_bytes_36=Cell::new(U);
store(&v_bytes_36,c.list(args.get(0..).unwrap_or_default()));
{
let v_data_37=Cell::new(U);
store(&v_data_37,c.new_(c.global("Uint8Array"),&[c.load("m_asus_index",super::m_asus_index::init,"ASUS_REPORT_SIZE")?])?);
let _=c.method(v_data_37.get(),S("set"),&[v_bytes_36.get()])?;
return Ok(v_data_37.get());
}
Ok(U)
}
// requireStage @ 204
fn v_requireStage_38(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_model_39=Cell::new(U);
let v_stage_40=Cell::new(U);
store(&v_model_39,arg(args,0));
store(&v_stage_40,arg(args,1));
{

if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_stage_40.get()])?));if !c.truth(left){B(c.cmp(v_stage_40.get(),D(0.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_stage_40.get(),c.get(v_model_39.get(),S("dpiStages"))?)>=0.0)}else{left}}){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S(""),c.get(v_model_39.get(),S("name"))?,S(" DPI stage must be 0-"),D(c.num(c.get(v_model_39.get(),S("dpiStages"))?)-c.num(D(1.0))),S(".")])])?);
}}
}
Ok(U)
}
// callback @ 225
fn v_callback_53(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_model_42=caps[0];
let v_data_43=caps[1];
let v___54=Cell::new(U);
let v_i_55=Cell::new(U);
store(&v___54,arg(args,0));
store(&v_i_55,arg(args,1));
Ok(c.call(c.load("m_asus_index",super::m_asus_index::init,"decodeDpi")?,U,&[c.val(v_model_42),c.call(c.load("m_asus_index",super::m_asus_index::init,"readUint16LE")?,U,&[c.val(v_data_43),c.add(D(4.0),D(c.num(v_i_55.get())*c.num(D(2.0))))])?])?)
}
// asusDecodeSettings @ 212
fn v_asusDecodeSettings_41(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_model_42=c.slot(U);
let v_data_43=c.slot(U);
let v_booster_44=Cell::new(U);
c.assign(v_model_42,arg(args,0));
c.assign(v_data_43,arg(args,1));
let v_v_45=arg(args,2);store(&v_booster_44,if v_v_45.undef(){B(false)}else{v_v_45});
{
let v_rateOffset_46=Cell::new(U);
let v_angleOffset_47=Cell::new(U);
let v_boosterRaw_48=Cell::new(U);
let v_pollingRaw_49=Cell::new(U);
let v_pollingRateHz_50=Cell::new(U);
let v_debounceRaw_51=Cell::new(U);
store(&v_rateOffset_46,c.call(c.load("m_asus_index",super::m_asus_index::init,"settingOffset")?,U,&[c.val(v_model_42),c.load("m_asus_index",super::m_asus_index::init,"FIELD_RATE")?])?);
store(&v_angleOffset_47,c.call(c.load("m_asus_index",super::m_asus_index::init,"settingOffset")?,U,&[c.val(v_model_42),c.load("m_asus_index",super::m_asus_index::init,"FIELD_ANGLE")?])?);
let _=c.call(c.load("m_asus_index",super::m_asus_index::init,"requirePrefix")?,U,&[c.val(v_data_43),c.list(&[D(18.0),D(4.0),D(0.0)]),S("ASUS settings"),{if c.truth(c.get(c.val(v_model_42),S("angleTuning"))?){c.add(v_angleOffset_47.get(),D(2.0))}else{c.add(c.call(c.load("m_asus_index",super::m_asus_index::init,"settingOffset")?,U,&[c.val(v_model_42),c.load("m_asus_index",super::m_asus_index::init,"FIELD_SNAPPING")?])?,D(1.0))}}])?;
store(&v_boosterRaw_48,{if c.truth(v_booster_44.get()){D((c.int(c.get(c.val(v_data_43),v_rateOffset_46.get())?)>>(c.int(D(4.0))&31))as f64)}else{D(0.0)}});
store(&v_pollingRaw_49,{let left=v_boosterRaw_48.get();if !c.truth(left){D((c.int(c.get(c.val(v_data_43),v_rateOffset_46.get())?)&c.int(D(7.0)))as f64)}else{left}});
store(&v_pollingRateHz_50,c.get(c.load("m_asus_index",super::m_asus_index::init,"ASUS_POLLING_RATES")?,v_pollingRaw_49.get())?);
if c.truth(B(c.eq(v_pollingRateHz_50.get(),U))){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("Unknown ASUS polling value 0x"),c.method(c.method(v_pollingRaw_49.get(),S("toString"),&[D(16.0)])?,S("padStart"),&[D(2.0),S("0")])?,S(".")])])?);
}}
store(&v_debounceRaw_51,c.get(c.val(v_data_43),c.call(c.load("m_asus_index",super::m_asus_index::init,"settingOffset")?,U,&[c.val(v_model_42),c.load("m_asus_index",super::m_asus_index::init,"FIELD_DEBOUNCE")?])?)?);
return Ok({let v_obj_52=c.obj(&[]);c.set(v_obj_52,S("dpiStages"),c.method(c.global("Array"),S("from"),&[c.obj(&[(S("length"),c.get(c.val(v_model_42),S("dpiStages"))?)]),c.func(v_callback_53,false,Some(this),&[v_model_42,v_data_43])])?)?;
c.set(v_obj_52,S("pollingRateHz"),v_pollingRateHz_50.get())?;
c.set(v_obj_52,S("debounceMs"),{if c.truth({let left={let left=c.get(c.val(v_model_42),S("debounce"))?;if c.truth(left){B(c.cmp(v_debounceRaw_51.get(),D(2.0))>=0.0)}else{left}};if c.truth(left){B(c.cmp(v_debounceRaw_51.get(),D(7.0))<=0.0)}else{left}}){c.add(D(c.num(v_debounceRaw_51.get())*c.num(D(4.0))),D(4.0))}else{Null}})?;
c.set(v_obj_52,S("angleSnapping"),B(c.eq(c.get(c.val(v_data_43),c.call(c.load("m_asus_index",super::m_asus_index::init,"settingOffset")?,U,&[c.val(v_model_42),c.load("m_asus_index",super::m_asus_index::init,"FIELD_SNAPPING")?])?)?,D(1.0))))?;
c.copy(v_obj_52,{if c.truth(c.get(c.val(v_model_42),S("angleTuning"))?){c.obj(&[(S("angleTuning"),c.call(c.load("m_asus_index",super::m_asus_index::init,"readInt16LE")?,U,&[c.val(v_data_43),v_angleOffset_47.get()])?)])}else{c.obj(&[])}})?;v_obj_52});
}
Ok(U)
}
// callback @ 235
fn v_callback_59(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_model_57=caps[0];
let v_data_58=caps[1];
let v___60=Cell::new(U);
let v_i_61=Cell::new(U);
store(&v___60,arg(args,0));
store(&v_i_61,arg(args,1));
Ok(c.call(c.load("m_asus_index",super::m_asus_index::init,"decodeDpi")?,U,&[c.val(v_model_57),c.call(c.load("m_asus_index",super::m_asus_index::init,"readUint16LE")?,U,&[c.val(v_data_58),c.add(D(4.0),D(c.num(v_i_61.get())*c.num(D(4.0))))])?])?)
}
// asusDecodeDpiXY @ 233
fn v_asusDecodeDpiXY_56(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_model_57=c.slot(U);
let v_data_58=c.slot(U);
c.assign(v_model_57,arg(args,0));
c.assign(v_data_58,arg(args,1));
{

let _=c.call(c.load("m_asus_index",super::m_asus_index::init,"requirePrefix")?,U,&[c.val(v_data_58),c.list(&[D(18.0),D(4.0),D(2.0)]),S("ASUS X/Y DPI"),c.add(D(4.0),D(c.num(c.get(c.val(v_model_57),S("dpiStages"))?)*c.num(D(4.0))))])?;
return Ok(c.method(c.global("Array"),S("from"),&[c.obj(&[(S("length"),c.get(c.val(v_model_57),S("dpiStages"))?)]),c.func(v_callback_59,false,Some(this),&[v_model_57,v_data_58])])?);
}
Ok(U)
}
// callback @ 239
fn v_callback_65(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_data_64=caps[0];
let v___66=Cell::new(U);
let v_i_67=Cell::new(U);
store(&v___66,arg(args,0));
store(&v_i_67,arg(args,1));
{
let v_offset_68=Cell::new(U);
store(&v_offset_68,c.add(D(4.0),D(c.num(v_i_67.get())*c.num(D(3.0)))));
return Ok(c.list(&[c.get(c.val(v_data_64),v_offset_68.get())?,c.get(c.val(v_data_64),c.add(v_offset_68.get(),D(1.0)))?,c.get(c.val(v_data_64),c.add(v_offset_68.get(),D(2.0)))?]));
}
Ok(U)
}
// asusDecodeDpiColors @ 237
fn v_asusDecodeDpiColors_62(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_model_63=Cell::new(U);
let v_data_64=c.slot(U);
store(&v_model_63,arg(args,0));
c.assign(v_data_64,arg(args,1));
{

let _=c.call(c.load("m_asus_index",super::m_asus_index::init,"requirePrefix")?,U,&[c.val(v_data_64),c.list(&[D(18.0),D(4.0),D(3.0)]),S("ASUS DPI colours"),c.add(D(4.0),D(c.num(c.get(v_model_63.get(),S("dpiStages"))?)*c.num(D(3.0))))])?;
return Ok(c.method(c.global("Array"),S("from"),&[c.obj(&[(S("length"),c.get(v_model_63.get(),S("dpiStages"))?)]),c.func(v_callback_65,false,Some(this),&[v_data_64])])?);
}
Ok(U)
}
// callback @ 254
fn v_callback_72(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_value_73=Cell::new(U);
store(&v_value_73,arg(args,0));
Ok({let left=B(c.cmp(D((c.int(v_value_73.get())>>(c.int(D(4.0))&31))as f64),D(9.0))<=0.0);if c.truth(left){B(c.cmp(D((c.int(v_value_73.get())&c.int(D(15.0)))as f64),D(9.0))<=0.0)}else{left}})
}
// asusDecodeFirmware @ 249
fn v_asusDecodeFirmware_69(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_data_70=Cell::new(U);
store(&v_data_70,arg(args,0));
{
let v_validBcd_71=Cell::new(U);
if c.truth(B(c.cmp(c.get(v_data_70.get(),S("length"))?,D(17.0))<0.0)){return Ok(Null);}
if c.truth({let left={let left=B(!c.eq(c.get(v_data_70.get(),D(0.0))?,D(18.0)));if !c.truth(left){B(!c.eq(c.get(v_data_70.get(),D(1.0))?,D(0.0)))}else{left}};if !c.truth(left){B(!c.eq(c.get(v_data_70.get(),D(2.0))?,D(0.0)))}else{left}}){return Ok(Null);}
store(&v_validBcd_71,c.func(v_callback_72,false,Some(this),&[]));
if c.truth({let left={let left=B(!c.truth(c.call(v_validBcd_71.get(),U,&[c.get(v_data_70.get(),D(14.0))?])?));if !c.truth(left){B(!c.truth(c.call(v_validBcd_71.get(),U,&[c.get(v_data_70.get(),D(15.0))?])?))}else{left}};if !c.truth(left){B(!c.truth(c.call(v_validBcd_71.get(),U,&[c.get(v_data_70.get(),D(16.0))?])?))}else{left}}){return Ok(Null);}
if c.truth({let left={let left=B(c.eq(c.get(v_data_70.get(),D(14.0))?,D(0.0)));if c.truth(left){B(c.eq(c.get(v_data_70.get(),D(15.0))?,D(0.0)))}else{left}};if c.truth(left){B(c.eq(c.get(v_data_70.get(),D(16.0))?,D(0.0)))}else{left}}){return Ok(Null);}
return Ok(c.concat(&[S(""),c.method(c.get(v_data_70.get(),D(16.0))?,S("toString"),&[D(16.0)])?,S("."),c.method(c.method(c.get(v_data_70.get(),D(15.0))?,S("toString"),&[D(16.0)])?,S("padStart"),&[D(2.0),S("0")])?,S("."),c.method(c.method(c.get(v_data_70.get(),D(14.0))?,S("toString"),&[D(16.0)])?,S("padStart"),&[D(2.0),S("0")])?,S("")]));
}
Ok(U)
}
// asusDecodeProfile @ 262
fn v_asusDecodeProfile_74(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_model_75=Cell::new(U);
let v_data_76=Cell::new(U);
store(&v_model_75,arg(args,0));
store(&v_data_76,arg(args,1));
{
let v_stageRaw_77=Cell::new(U);
let v_firmware_78=Cell::new(U);
let _=c.call(c.load("m_asus_index",super::m_asus_index::init,"requirePrefix")?,U,&[v_data_76.get(),c.list(&[D(18.0),D(0.0),D(0.0)]),S("ASUS profile"),D(12.0)])?;
store(&v_stageRaw_77,c.get(v_data_76.get(),D(11.0))?);
if c.truth({let left=B(c.cmp(v_stageRaw_77.get(),D(1.0))<0.0);if !c.truth(left){B(c.cmp(v_stageRaw_77.get(),c.get(v_model_75.get(),S("dpiStages"))?)>0.0)}else{left}}){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("Invalid "),c.get(v_model_75.get(),S("name"))?,S(" DPI stage "),v_stageRaw_77.get(),S(".")])])?);
}}
store(&v_firmware_78,{if c.truth(c.get(v_model_75.get(),S("firmwareVersion"))?){c.call(c.load("m_asus_index",super::m_asus_index::init,"asusDecodeFirmware")?,U,&[v_data_76.get()])?}else{Null}});
return Ok({let v_obj_79=c.obj(&[]);c.set(v_obj_79,S("onboardProfile"),c.add(c.get(v_data_76.get(),D(10.0))?,D(1.0)))?;
c.set(v_obj_79,S("activeDpiStage"),D(c.num(v_stageRaw_77.get())-c.num(D(1.0))))?;
c.copy(v_obj_79,{if c.truth(v_firmware_78.get()){c.obj(&[(S("firmware"),v_firmware_78.get())])}else{c.obj(&[])}})?;v_obj_79});
}
Ok(U)
}
// asusDecodeLiftOffDistance @ 277
fn v_asusDecodeLiftOffDistance_80(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_data_81=Cell::new(U);
store(&v_data_81,arg(args,0));
{
let v_raw_82=Cell::new(U);
let _=c.call(c.load("m_asus_index",super::m_asus_index::init,"requirePrefix")?,U,&[v_data_81.get(),c.list(&[D(18.0),D(6.0)]),S("ASUS lift-off"),D(8.0)])?;
store(&v_raw_82,c.get(v_data_81.get(),D(7.0))?);
if c.truth(B(c.eq(v_raw_82.get(),D(0.0)))){return Ok(S("Low"));}
if c.truth(B(c.eq(v_raw_82.get(),D(1.0)))){return Ok(S("High"));}
return Err(c.new_(c.global("Error"),&[c.concat(&[S("Unknown ASUS lift-off value "),v_raw_82.get(),S(".")])])?);
}
Ok(U)
}
// asusDecodeLighting @ 286
fn v_asusDecodeLighting_83(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_model_84=Cell::new(U);
let v_data_85=Cell::new(U);
let v_zone_86=Cell::new(U);
store(&v_model_84,arg(args,0));
store(&v_data_85,arg(args,1));
store(&v_zone_86,arg(args,2));
{
let v_offset_87=Cell::new(U);
store(&v_offset_87,{if c.truth(c.get(v_model_84.get(),S("lightingAllZones"))?){c.add(D(4.0),D(c.num(c.call(c.load("m_asus_index",super::m_asus_index::init,"zoneId")?,U,&[v_model_84.get(),v_zone_86.get()])?)*c.num(D(5.0))))}else{D(4.0)}});
let _=c.call(c.load("m_asus_index",super::m_asus_index::init,"requirePrefix")?,U,&[v_data_85.get(),c.list(&[D(18.0),D(3.0)]),S("ASUS lighting"),c.add(v_offset_87.get(),D(5.0))])?;
return Ok(c.obj(&[(S("mode"),c.get(v_data_85.get(),v_offset_87.get())?),
(S("brightness"),c.get(v_data_85.get(),c.add(v_offset_87.get(),D(1.0)))?),
(S("red"),c.get(v_data_85.get(),c.add(v_offset_87.get(),D(2.0)))?),
(S("green"),c.get(v_data_85.get(),c.add(v_offset_87.get(),D(3.0)))?),
(S("blue"),c.get(v_data_85.get(),c.add(v_offset_87.get(),D(4.0)))?)]));
}
Ok(U)
}
// asusDecodeBattery @ 297
fn v_asusDecodeBattery_88(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_data_89=Cell::new(U);
store(&v_data_89,arg(args,0));
{

let _=c.call(c.load("m_asus_index",super::m_asus_index::init,"requirePrefix")?,U,&[v_data_89.get(),c.list(&[D(18.0),D(7.0)]),S("ASUS battery"),D(10.0)])?;
return Ok(c.obj(&[(S("percent"),c.get(v_data_89.get(),D(4.0))?),
(S("charging"),B(c.cmp(c.get(v_data_89.get(),D(9.0))?,D(0.0))>0.0))]));
}
Ok(U)
}
// asusDecodePowerInfo @ 308
fn v_asusDecodePowerInfo_90(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_data_91=Cell::new(U);
store(&v_data_91,arg(args,0));
{
let v_sleepCode_92=Cell::new(U);
let v_sleepMinutes_93=Cell::new(U);
let _=c.call(c.load("m_asus_index",super::m_asus_index::init,"requirePrefix")?,U,&[v_data_91.get(),c.list(&[D(18.0),D(7.0)]),S("ASUS power"),D(12.0)])?;
store(&v_sleepCode_92,c.get(v_data_91.get(),D(5.0))?);
store(&v_sleepMinutes_93,{if c.truth(B(c.eq(v_sleepCode_92.get(),c.load("m_asus_index",super::m_asus_index::init,"ASUS_SLEEP_NEVER")?))){Null}else{c.get(c.load("m_asus_index",super::m_asus_index::init,"ASUS_SLEEP_MINUTES")?,v_sleepCode_92.get())?}});
if c.truth(B(c.eq(v_sleepMinutes_93.get(),U))){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("Unknown ASUS sleep mode "),v_sleepCode_92.get(),S(".")])])?);
}}
return Ok(c.obj(&[(S("percent"),c.get(v_data_91.get(),D(4.0))?),
(S("charging"),B(c.eq(c.get(v_data_91.get(),D(9.0))?,D(1.0)))),
(S("voltageMv"),c.call(c.load("m_asus_index",super::m_asus_index::init,"readUint16LE")?,U,&[v_data_91.get(),D(7.0)])?),
(S("sleepMinutes"),v_sleepMinutes_93.get()),
(S("lowBatteryWarning"),c.get(v_data_91.get(),D(6.0))?),
(S("batteryType"),c.get(v_data_91.get(),D(10.0))?),
(S("fullChargeEffect"),B(c.eq(c.get(v_data_91.get(),D(11.0))?,D(1.0))))]));
}
Ok(U)
}
// asusReadSettingsRequest @ 330
fn v_asusReadSettingsRequest_94(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.call(c.load("m_asus_index",super::m_asus_index::init,"request")?,U,&[D(18.0),D(4.0),D(0.0)])?);
}
Ok(U)
}
// asusReadDpiXYRequest @ 333
fn v_asusReadDpiXYRequest_95(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.call(c.load("m_asus_index",super::m_asus_index::init,"request")?,U,&[D(18.0),D(4.0),D(2.0)])?);
}
Ok(U)
}
// asusReadDpiColorsRequest @ 336
fn v_asusReadDpiColorsRequest_96(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.call(c.load("m_asus_index",super::m_asus_index::init,"request")?,U,&[D(18.0),D(4.0),D(3.0)])?);
}
Ok(U)
}
// asusReadProfileRequest @ 339
fn v_asusReadProfileRequest_97(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.call(c.load("m_asus_index",super::m_asus_index::init,"request")?,U,&[D(18.0),D(0.0)])?);
}
Ok(U)
}
// asusReadLiftOffRequest @ 342
fn v_asusReadLiftOffRequest_98(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.call(c.load("m_asus_index",super::m_asus_index::init,"request")?,U,&[D(18.0),D(6.0)])?);
}
Ok(U)
}
// asusReadLightingRequest @ 345
fn v_asusReadLightingRequest_99(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_model_100=Cell::new(U);
let v_zone_101=Cell::new(U);
store(&v_model_100,arg(args,0));
store(&v_zone_101,arg(args,1));
{

return Ok(c.call(c.load("m_asus_index",super::m_asus_index::init,"request")?,U,&[D(18.0),D(3.0),{if c.truth(c.get(v_model_100.get(),S("lightingAllZones"))?){D(0.0)}else{c.call(c.load("m_asus_index",super::m_asus_index::init,"zoneId")?,U,&[v_model_100.get(),v_zone_101.get()])?}}])?);
}
Ok(U)
}
// asusReadBatteryRequest @ 348
fn v_asusReadBatteryRequest_102(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.call(c.load("m_asus_index",super::m_asus_index::init,"request")?,U,&[D(18.0),D(7.0)])?);
}
Ok(U)
}
// asusReadPowerInfoRequest @ 352
fn v_asusReadPowerInfoRequest_103(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.call(c.load("m_asus_index",super::m_asus_index::init,"asusReadBatteryRequest")?,U,&[])?);
}
Ok(U)
}
// asusSetDpiRequest @ 358
fn v_asusSetDpiRequest_104(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_model_105=Cell::new(U);
let v_stage_106=Cell::new(U);
let v_dpi_107=Cell::new(U);
let v_color_108=Cell::new(U);
store(&v_model_105,arg(args,0));
store(&v_stage_106,arg(args,1));
store(&v_dpi_107,arg(args,2));
store(&v_color_108,arg(args,3));
{
let v_encoded_109=Cell::new(U);
let _=c.call(c.load("m_asus_index",super::m_asus_index::init,"requireStage")?,U,&[v_model_105.get(),v_stage_106.get()])?;
if c.truth({let left={let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_dpi_107.get()])?));if !c.truth(left){B(c.cmp(v_dpi_107.get(),c.get(v_model_105.get(),S("minDpi"))?)<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_dpi_107.get(),c.get(v_model_105.get(),S("maxDpi"))?)>0.0)}else{left}};if !c.truth(left){B(!c.eq(D(c.num(v_dpi_107.get())%c.num(c.get(v_model_105.get(),S("dpiStep"))?)),D(0.0)))}else{left}}){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S(""),c.get(v_model_105.get(),S("name"))?,S(" DPI must be "),c.get(v_model_105.get(),S("minDpi"))?,S("-"),c.get(v_model_105.get(),S("maxDpi"))?,S(" in "),c.get(v_model_105.get(),S("dpiStep"))?,S("-DPI steps.")])])?);
}}
store(&v_encoded_109,D(c.num(D(c.num(v_dpi_107.get())/c.num(c.get(v_model_105.get(),S("dpiStep"))?)))-c.num(D(1.0))));
return Ok(c.call(c.load("m_asus_index",super::m_asus_index::init,"request")?,U,&{let mut v_v_110=Vec::new();v_v_110.push(D(81.0));v_v_110.push(D(49.0));v_v_110.push(v_stage_106.get());v_v_110.push(D(0.0));v_v_110.push(D((c.int(v_encoded_109.get())&c.int(D(255.0)))as f64));v_v_110.push(D((c.int(D((c.int(v_encoded_109.get())>>(c.int(D(8.0))&31))as f64))&c.int(D(255.0)))as f64));v_v_110.extend(c.items({let left=v_color_108.get();if left.nil(){c.list(&[])}else{left}})?);v_v_110})?);
}
Ok(U)
}
// asusSetActiveDpiStageRequest @ 366
fn v_asusSetActiveDpiStageRequest_111(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_model_112=Cell::new(U);
let v_stage_113=Cell::new(U);
store(&v_model_112,arg(args,0));
store(&v_stage_113,arg(args,1));
{

let _=c.call(c.load("m_asus_index",super::m_asus_index::init,"requireStage")?,U,&[v_model_112.get(),v_stage_113.get()])?;
return Ok(c.call(c.load("m_asus_index",super::m_asus_index::init,"request")?,U,&[D(81.0),D(49.0),D(9.0),D(0.0),c.add(v_stage_113.get(),D(1.0))])?);
}
Ok(U)
}
// callback @ 371
fn v_callback_118(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_pollingRateHz_116=caps[0];
let v_rate_119=Cell::new(U);
store(&v_rate_119,arg(args,0));
Ok(B(c.eq(v_rate_119.get(),c.val(v_pollingRateHz_116))))
}
// asusSetPollingRateRequest @ 370
fn v_asusSetPollingRateRequest_114(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_model_115=Cell::new(U);
let v_pollingRateHz_116=c.slot(U);
store(&v_model_115,arg(args,0));
c.assign(v_pollingRateHz_116,arg(args,1));
{
let v_rateIndex_117=Cell::new(U);
store(&v_rateIndex_117,c.method(c.load("m_asus_index",super::m_asus_index::init,"ASUS_POLLING_RATES")?,S("findIndex"),&[c.func(v_callback_118,false,Some(this),&[v_pollingRateHz_116])])?);
if c.truth(B(c.eq(v_rateIndex_117.get(),D(-c.num(D(1.0)))))){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("Unsupported "),c.get(v_model_115.get(),S("name"))?,S(" polling rate: "),c.val(v_pollingRateHz_116),S(" Hz.")])])?);
}}
return Ok(c.call(c.load("m_asus_index",super::m_asus_index::init,"request")?,U,&[D(81.0),D(49.0),c.call(c.load("m_asus_index",super::m_asus_index::init,"settingField")?,U,&[v_model_115.get(),c.load("m_asus_index",super::m_asus_index::init,"FIELD_RATE")?])?,D(0.0),v_rateIndex_117.get()])?);
}
Ok(U)
}
// asusSetProfileRequest @ 377
fn v_asusSetProfileRequest_120(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_model_121=Cell::new(U);
let v_profile_122=Cell::new(U);
store(&v_model_121,arg(args,0));
store(&v_profile_122,arg(args,1));
{

if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_profile_122.get()])?));if !c.truth(left){B(c.cmp(v_profile_122.get(),D(1.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_profile_122.get(),c.get(v_model_121.get(),S("profiles"))?)>0.0)}else{left}}){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S(""),c.get(v_model_121.get(),S("name"))?,S(" profile must be 1-"),c.get(v_model_121.get(),S("profiles"))?,S(".")])])?);
}}
return Ok(c.call(c.load("m_asus_index",super::m_asus_index::init,"request")?,U,&[D(80.0),D(2.0),D(c.num(v_profile_122.get())-c.num(D(1.0)))])?);
}
Ok(U)
}
// asusSetAngleSnappingRequest @ 383
fn v_asusSetAngleSnappingRequest_123(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_model_124=Cell::new(U);
let v_enabled_125=Cell::new(U);
store(&v_model_124,arg(args,0));
store(&v_enabled_125,arg(args,1));
{

return Ok(c.call(c.load("m_asus_index",super::m_asus_index::init,"request")?,U,&[D(81.0),D(49.0),c.call(c.load("m_asus_index",super::m_asus_index::init,"settingField")?,U,&[v_model_124.get(),c.load("m_asus_index",super::m_asus_index::init,"FIELD_SNAPPING")?])?,D(0.0),{if c.truth(v_enabled_125.get()){D(1.0)}else{D(0.0)}}])?);
}
Ok(U)
}
// asusSetAngleTuningRequest @ 393
fn v_asusSetAngleTuningRequest_126(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_degrees_127=Cell::new(U);
store(&v_degrees_127,arg(args,0));
{
let v_raw_128=Cell::new(U);
if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_degrees_127.get()])?));if !c.truth(left){B(c.cmp(v_degrees_127.get(),D(-c.num(D(20.0))))<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_degrees_127.get(),D(20.0))>0.0)}else{left}}){{

return Err(c.new_(c.global("Error"),&[S("ASUS angle tuning must be an integer from -20 to 20 degrees.")])?);
}}
store(&v_raw_128,{if c.truth(B(c.cmp(v_degrees_127.get(),D(0.0))<0.0)){c.add(v_degrees_127.get(),D(65536.0))}else{v_degrees_127.get()}});
return Ok(c.call(c.load("m_asus_index",super::m_asus_index::init,"request")?,U,&[D(81.0),D(49.0),D(11.0),D(0.0),D((c.int(v_raw_128.get())&c.int(D(255.0)))as f64),D((c.int(v_raw_128.get())>>(c.int(D(8.0))&31))as f64)])?);
}
Ok(U)
}
// callback @ 401
fn v_callback_132(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_milliseconds_131=caps[0];
let v_value_133=Cell::new(U);
store(&v_value_133,arg(args,0));
Ok(B(c.eq(v_value_133.get(),c.val(v_milliseconds_131))))
}
// asusSetDebounceRequest @ 400
fn v_asusSetDebounceRequest_129(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_model_130=Cell::new(U);
let v_milliseconds_131=c.slot(U);
store(&v_model_130,arg(args,0));
c.assign(v_milliseconds_131,arg(args,1));
{

if c.truth(B(!c.truth(c.method(c.load("m_asus_index",super::m_asus_index::init,"ASUS_DEBOUNCE_MS")?,S("some"),&[c.func(v_callback_132,false,Some(this),&[v_milliseconds_131])])?))){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S(""),c.get(v_model_130.get(),S("name"))?,S(" debounce must be one of: "),c.method(c.load("m_asus_index",super::m_asus_index::init,"ASUS_DEBOUNCE_MS")?,S("join"),&[S(", ")])?,S(" ms.")])])?);
}}
return Ok(c.call(c.load("m_asus_index",super::m_asus_index::init,"request")?,U,&[D(81.0),D(49.0),c.call(c.load("m_asus_index",super::m_asus_index::init,"settingField")?,U,&[v_model_130.get(),c.load("m_asus_index",super::m_asus_index::init,"FIELD_DEBOUNCE")?])?,D(0.0),D(c.num(D(c.num(c.val(v_milliseconds_131))/c.num(D(4.0))))-c.num(D(1.0)))])?);
}
Ok(U)
}
// asusSetLiftOffRequest @ 407
fn v_asusSetLiftOffRequest_134(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_value_135=Cell::new(U);
store(&v_value_135,arg(args,0));
{

return Ok(c.call(c.load("m_asus_index",super::m_asus_index::init,"request")?,U,&[D(81.0),D(53.0),D(255.0),D(0.0),D(255.0),{if c.truth(B(c.eq(v_value_135.get(),S("High")))){D(1.0)}else{D(0.0)}}])?);
}
Ok(U)
}
// asusStartSurfaceCalibrationRequest @ 415
fn v_asusStartSurfaceCalibrationRequest_136(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.call(c.load("m_asus_index",super::m_asus_index::init,"request")?,U,&[D(81.0),D(53.0),D(1.0),D(0.0),D(255.0)])?);
}
Ok(U)
}
// asusSetLightingRequest @ 418
fn v_asusSetLightingRequest_137(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_model_138=Cell::new(U);
let v_zone_139=Cell::new(U);
let v_mode_140=Cell::new(U);
let v_brightness_141=Cell::new(U);
let v_red_142=Cell::new(U);
let v_green_143=Cell::new(U);
let v_blue_144=Cell::new(U);
let v_speed_145=Cell::new(U);
store(&v_model_138,arg(args,0));
store(&v_zone_139,arg(args,1));
store(&v_mode_140,arg(args,2));
store(&v_brightness_141,arg(args,3));
store(&v_red_142,arg(args,4));
store(&v_green_143,arg(args,5));
store(&v_blue_144,arg(args,6));
let v_v_146=arg(args,7);store(&v_speed_145,if v_v_146.undef(){D(0.0)}else{v_v_146});
{

if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_zone_139.get()])?));if !c.truth(left){B(c.cmp(v_zone_139.get(),D(0.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_zone_139.get(),c.get(c.get(v_model_138.get(),S("zones"))?,S("length"))?)>=0.0)}else{left}}){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S(""),c.get(v_model_138.get(),S("name"))?,S(" RGB zone must be 0-"),D(c.num(c.get(c.get(v_model_138.get(),S("zones"))?,S("length"))?)-c.num(D(1.0))),S(".")])])?);
}}
if c.truth({let left=B(c.cmp(v_brightness_141.get(),D(0.0))<0.0);if !c.truth(left){B(c.cmp(v_brightness_141.get(),c.get(v_model_138.get(),S("brightnessMax"))?)>0.0)}else{left}}){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S(""),c.get(v_model_138.get(),S("name"))?,S(" RGB brightness must be 0-"),c.get(v_model_138.get(),S("brightnessMax"))?,S(".")])])?);
}}
return Ok(c.call(c.load("m_asus_index",super::m_asus_index::init,"request")?,U,&[D(81.0),D(40.0),c.call(c.load("m_asus_index",super::m_asus_index::init,"zoneId")?,U,&[v_model_138.get(),v_zone_139.get()])?,D(0.0),v_mode_140.get(),v_brightness_141.get(),v_red_142.get(),v_green_143.get(),v_blue_144.get(),D(0.0),D(0.0),v_speed_145.get()])?);
}
Ok(U)
}
// asusSetLightingSyncRequest @ 433
fn v_asusSetLightingSyncRequest_147(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_enabled_148=Cell::new(U);
store(&v_enabled_148,arg(args,0));
{

return Ok(c.call(c.load("m_asus_index",super::m_asus_index::init,"request")?,U,&[D(81.0),D(66.0),D(0.0),D(0.0),{if c.truth(v_enabled_148.get()){D(1.0)}else{D(0.0)}}])?);
}
Ok(U)
}
// asusSetPowerConfigRequest @ 440
fn v_asusSetPowerConfigRequest_149(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_config_150=Cell::new(U);
store(&v_config_150,arg(args,0));
{
let v_sleepCode_151=Cell::new(U);
store(&v_sleepCode_151,{if c.truth(B(c.eq(c.get(v_config_150.get(),S("sleepMinutes"))?,Null))){c.load("m_asus_index",super::m_asus_index::init,"ASUS_SLEEP_NEVER")?}else{c.method(c.load("m_asus_index",super::m_asus_index::init,"ASUS_SLEEP_MINUTES")?,S("indexOf"),&[c.get(v_config_150.get(),S("sleepMinutes"))?])?}});
if c.truth(B(c.eq(v_sleepCode_151.get(),D(-c.num(D(1.0)))))){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("ASUS sleep time must be "),c.method(c.load("m_asus_index",super::m_asus_index::init,"ASUS_SLEEP_MINUTES")?,S("join"),&[S(", ")])?,S(" minutes or null (never).")])])?);
}}
if c.truth(B(!c.truth(c.method(c.load("m_asus_index",super::m_asus_index::init,"ASUS_LOW_BATTERY_WARNINGS")?,S("includes"),&[c.get(v_config_150.get(),S("lowBatteryWarning"))?])?))){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("ASUS battery warning must be one of: "),c.method(c.load("m_asus_index",super::m_asus_index::init,"ASUS_LOW_BATTERY_WARNINGS")?,S("join"),&[S(", ")])?,S("%.")])])?);
}}
if c.truth({let left=B(!c.eq(c.get(v_config_150.get(),S("batteryType"))?,D(0.0)));if c.truth(left){B(!c.eq(c.get(v_config_150.get(),S("batteryType"))?,D(1.0)))}else{left}}){{

return Err(c.new_(c.global("Error"),&[S("ASUS battery type must be 0 (dry cells) or 1 (rechargeable).")])?);
}}
return Ok(c.call(c.load("m_asus_index",super::m_asus_index::init,"request")?,U,&[D(81.0),D(55.0),D(0.0),D(0.0),v_sleepCode_151.get(),D(0.0),c.get(v_config_150.get(),S("lowBatteryWarning"))?,c.get(v_config_150.get(),S("batteryType"))?,{if c.truth(c.get(v_config_150.get(),S("fullChargeEffect"))?){D(1.0)}else{D(0.0)}}])?);
}
Ok(U)
}
// asusSaveRequest @ 455
fn v_asusSaveRequest_152(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.call(c.load("m_asus_index",super::m_asus_index::init,"request")?,U,&[D(80.0),D(3.0)])?);
}
Ok(U)
}
// asusFactoryResetRequest @ 463
fn v_asusFactoryResetRequest_153(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.call(c.load("m_asus_index",super::m_asus_index::init,"request")?,U,&[D(80.0),D(4.0)])?);
}
Ok(U)
}
// asusRestorePresetSurfaceRequest @ 467
fn v_asusRestorePresetSurfaceRequest_154(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.call(c.load("m_asus_index",super::m_asus_index::init,"request")?,U,&[D(81.0),D(54.0),D(0.0),D(0.0),D(1.0)])?);
}
Ok(U)
}
