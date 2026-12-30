// Native Rust port of @openmouse/protocol 0.92.0. AGPL-3.0-or-later. See tools/translate.mjs.
// drivers/endgame/egg-ot-hid.js
use crate::*;
pub(super) fn init(c:&Ctx)->R{
let this=U;
c.define("m_drivers_endgame_egg_ot_hid","EGG_OT_BUTTON_NAMES",c.list(&[S("Left"),S("Right"),S("Middle"),S("Forward"),S("Back"),S("Wheel Up"),S("Wheel Down")]));
c.define("m_drivers_endgame_egg_ot_hid","OT_BUTTON_LABELS",c.list(&[S("Left Click"),S("Right Click"),S("Middle Click"),S("Back"),S("Forward"),S("Wheel Up"),S("Wheel Down")]));
c.define("m_drivers_endgame_egg_ot_hid","EggOtHidClient",{let class=c.class("EggOtHidClient",U,c.func(v_EggOtHidClient_fields_240,false,None,&[]),c.func(v_EggOtHidClient_constructor_1,false,None,&[]),&[(true,false,"isSupported",c.func(v_EggOtHidClient_isSupported_3,false,None,&[])),
(true,false,"collectionHasFeatureReport",c.func(v_EggOtHidClient_collectionHasFeatureReport_7,false,None,&[])),
(false,false,"open",c.func(v_EggOtHidClient_open_14,true,None,&[])),
(false,false,"close",c.func(v_EggOtHidClient_close_15,true,None,&[])),
(false,false,"startSession",c.func(v_EggOtHidClient_startSession_16,true,None,&[])),
(false,false,"describeCollections",c.func(v_EggOtHidClient_describeCollections_19,false,None,&[])),
(false,false,"getDpiOptions",c.func(v_EggOtHidClient_getDpiOptions_25,false,None,&[])),
(false,false,"readStatus",c.func(v_EggOtHidClient_readStatus_30,true,None,&[])),
(false,false,"setDpi",c.func(v_EggOtHidClient_setDpi_53,true,None,&[])),
(false,false,"setCpiStage",c.func(v_EggOtHidClient_setCpiStage_61,true,None,&[])),
(false,false,"setPollingRate",c.func(v_EggOtHidClient_setPollingRate_68,true,None,&[])),
(false,false,"setLiftOffDistance",c.func(v_EggOtHidClient_setLiftOffDistance_80,true,None,&[])),
(false,false,"setProcessingFlag",c.func(v_EggOtHidClient_setProcessingFlag_86,true,None,&[])),
(false,false,"setAngleSnapping",c.func(v_EggOtHidClient_setAngleSnapping_93,true,None,&[])),
(false,false,"setRippleControl",c.func(v_EggOtHidClient_setRippleControl_95,true,None,&[])),
(false,false,"setSlamClickFilter",c.func(v_EggOtHidClient_setSlamClickFilter_97,true,None,&[])),
(false,false,"setMotionSyncResponsive",c.func(v_EggOtHidClient_setMotionSyncResponsive_99,true,None,&[])),
(false,false,"setMotionSyncSmooth",c.func(v_EggOtHidClient_setMotionSyncSmooth_101,true,None,&[])),
(false,false,"buttonLabels",c.func(v_EggOtHidClient_buttonLabels_103,false,None,&[])),
(false,false,"decodeButtonAction",c.func(v_EggOtHidClient_decodeButtonAction_105,false,None,&[])),
(false,false,"buttonActionLabel",c.func(v_EggOtHidClient_buttonActionLabel_108,false,None,&[])),
(false,false,"flashFirmware",c.func(v_EggOtHidClient_flashFirmware_112,true,None,&[])),
(false,false,"resetFirmware",c.func(v_EggOtHidClient_resetFirmware_123,true,None,&[])),
(false,false,"queryFirmwareRaw",c.func(v_EggOtHidClient_queryFirmwareRaw_125,true,None,&[])),
(false,false,"loadProfile",c.func(v_EggOtHidClient_loadProfile_129,true,None,&[])),
(false,false,"queryBlock",c.func(v_EggOtHidClient_queryBlock_143,true,None,&[])),
(false,false,"describeTrace",c.func(v_EggOtHidClient_describeTrace_149,false,None,&[])),
(false,false,"describeFailureContext",c.func(v_EggOtHidClient_describeFailureContext_150,false,None,&[])),
(false,false,"record",c.func(v_EggOtHidClient_record_151,false,None,&[])),
(false,false,"updateProfile",c.func(v_EggOtHidClient_updateProfile_162,true,None,&[])),
(false,false,"sendPacket",c.func(v_EggOtHidClient_sendPacket_184,true,None,&[])),
(false,false,"exchange",c.func(v_EggOtHidClient_exchange_194,true,None,&[])),
(false,false,"receivePacket",c.func(v_EggOtHidClient_receivePacket_205,true,None,&[])),
(false,false,"featurePayloadLength",c.func(v_EggOtHidClient_featurePayloadLength_212,false,None,&[])),
(false,false,"assertCpi",c.func(v_EggOtHidClient_assertCpi_230,false,None,&[])),
(false,false,"run",c.func(v_EggOtHidClient_run_232,false,None,&[])),
(false,false,"delay",c.func(v_EggOtHidClient_delay_236,false,None,&[]))]);class});
Ok(U)
}
// EggOtHidClient_constructor @ 12
fn v_EggOtHidClient_constructor_1(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_2=Cell::new(U);
store(&v_device_2,arg(args,0));
{

let _={let obj=this;let key=S("device");c.set(obj,key,v_device_2.get())?};
let _={let obj=this;let key=S("profile");c.set(obj,key,c.call(c.load("m_endgame_gear_ot",super::m_endgame_gear_ot::init,"otProfileForPid")?,U,&[c.get(v_device_2.get(),S("productId"))?])?)?};
}
Ok(U)
}
// callback @ 20
fn v_callback_5(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_collection_6=Cell::new(U);
store(&v_collection_6,arg(args,0));
Ok({let left={let left=B(c.eq(c.get(v_collection_6.get(),S("usagePage"))?,c.load("m_endgame_gear_ot",super::m_endgame_gear_ot::init,"OT_USAGE_PAGE")?));if c.truth(left){B(c.eq(c.get(v_collection_6.get(),S("usage"))?,c.load("m_endgame_gear_ot",super::m_endgame_gear_ot::init,"OT_USAGE")?))}else{left}};if c.truth(left){c.method(this,S("collectionHasFeatureReport"),&[c.list(&[v_collection_6.get()]),c.load("m_endgame_gear_ot",super::m_endgame_gear_ot::init,"OT_REPORT_ID")?])?}else{left}})
}
// EggOtHidClient_isSupported @ 17
fn v_EggOtHidClient_isSupported_3(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_4=Cell::new(U);
store(&v_device_4,arg(args,0));
{

return Ok({let left={let left=B(c.eq(c.get(v_device_4.get(),S("vendorId"))?,c.load("m_endgame_gear_ot",super::m_endgame_gear_ot::init,"OT_VENDOR_ID")?));if c.truth(left){c.method(c.load("m_endgame_gear_ot",super::m_endgame_gear_ot::init,"OT_DEVICE_PROFILES")?,S("has"),&[c.get(v_device_4.get(),S("productId"))?])?}else{left}};if c.truth(left){c.method({let left=c.get(v_device_4.get(),S("collections"))?;if left.nil(){c.list(&[])}else{left}},S("some"),&[c.func(v_callback_5,false,Some(this),&[])])?}else{left}});
}
Ok(U)
}
// callback @ 25
fn v_callback_12(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_reportId_9=caps[0];
let v_report_13=Cell::new(U);
store(&v_report_13,arg(args,0));
Ok(B(c.eq(c.get(v_report_13.get(),S("reportId"))?,c.val(v_reportId_9))))
}
// callback @ 25
fn v_callback_10(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_reportId_9=caps[0];
let v_collection_11=Cell::new(U);
store(&v_collection_11,arg(args,0));
Ok({let left=c.method({let left=c.get(v_collection_11.get(),S("featureReports"))?;if left.nil(){c.list(&[])}else{left}},S("some"),&[c.func(v_callback_12,false,Some(this),&[v_reportId_9])])?;if !c.truth(left){c.method(this,S("collectionHasFeatureReport"),&[{let left=c.get(v_collection_11.get(),S("children"))?;if left.nil(){c.list(&[])}else{left}},c.val(v_reportId_9)])?}else{left}})
}
// EggOtHidClient_collectionHasFeatureReport @ 24
fn v_EggOtHidClient_collectionHasFeatureReport_7(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_collections_8=Cell::new(U);
let v_reportId_9=c.slot(U);
store(&v_collections_8,arg(args,0));
c.assign(v_reportId_9,arg(args,1));
{

return Ok(c.method({let left=v_collections_8.get();if left.nil(){c.list(&[])}else{left}},S("some"),&[c.func(v_callback_10,false,Some(this),&[v_reportId_9])])?);
}
Ok(U)
}
// EggOtHidClient_open @ 28
fn v_EggOtHidClient_open_14(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

if c.truth(B(!c.truth(c.get(c.get(this,S("device"))?,S("opened"))?))){let _=c.wait(c.method(c.get(this,S("device"))?,S("open"),&[])?)?;}
let _={let obj=this;let key=S("packetPayloadLength");c.set(obj,key,c.method(this,S("featurePayloadLength"),&[c.load("m_endgame_gear_ot",super::m_endgame_gear_ot::init,"OT_REPORT_ID")?,D(c.num(c.load("m_endgame_gear_ot",super::m_endgame_gear_ot::init,"OT_PACKET_SIZE")?)-c.num(D(1.0)))])?)?};
if c.truth(B(!c.truth(c.get(this,S("sessionStarted"))?))){{

let _={let obj=this;let key=S("sessionStarted");c.set(obj,key,B(true))?};
let _=c.wait(c.method(this,S("startSession"),&[])?)?;
}}
}
Ok(U)
}
// EggOtHidClient_close @ 37
fn v_EggOtHidClient_close_15(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

let _={let obj=this;let key=S("sessionStarted");c.set(obj,key,B(false))?};
if c.truth(c.get(c.get(this,S("device"))?,S("opened"))?){let _=c.wait(c.method(c.get(this,S("device"))?,S("close"),&[])?)?;}
}
Ok(U)
}
// EggOtHidClient_startSession @ 46
fn v_EggOtHidClient_startSession_16(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

let _={let obj=this;let key=S("trace");c.set(obj,key,c.list(&[]))?};
{let result=match (||->Result<Flow,V>{{
let v_query_17=Cell::new(U);
let v_reply_18=Cell::new(U);
let _=c.wait(c.method(this,S("exchange"),&[c.call(c.load("m_endgame_gear_ot",super::m_endgame_gear_ot::init,"otEncodeSetPasswdPacket")?,U,&[])?,B(false)])?)?;
store(&v_query_17,c.new_(c.global("Uint8Array"),&[c.load("m_endgame_gear_ot",super::m_endgame_gear_ot::init,"OT_PACKET_SIZE")?])?);
let _={let obj=v_query_17.get();let key=c.load("m_endgame_gear_ot",super::m_endgame_gear_ot::init,"OT_COMTYPE_OFFSET")?;c.set(obj,key,c.get(c.load("m_endgame_gear_ot",super::m_endgame_gear_ot::init,"OT_COMTYPE")?,S("queryFirmwareVersion"))?)?};
store(&v_reply_18,c.wait(c.method(this,S("exchange"),&[v_query_17.get(),B(true)])?)?);
if c.truth(v_reply_18.get()){let _={let obj=this;let key=S("firmwareRaw");c.set(obj,key,c.method(c.global("Array"),S("from"),&[c.method(v_reply_18.get(),S("subarray"),&[c.load("m_endgame_gear_ot",super::m_endgame_gear_ot::init,"OT_PAYLOAD_INDEX")?])?])?)?};}
}Ok(Flow::Next)})(){Err(caught)=>(||->Result<Flow,V>{{


}Ok(Flow::Next)})(),other=>other};match result? {Flow::Next=>{},Flow::Return(v)=>{return Ok(v);},Flow::Break=>{unreachable!();},Flow::Continue=>{unreachable!();}}}
}
Ok(U)
}
// callback @ 62
fn v_callback_23(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_report_24=Cell::new(U);
store(&v_report_24,arg(args,0));
Ok(c.concat(&[S("0x"),c.method(c.get(v_report_24.get(),S("reportId"))?,S("toString"),&[D(16.0)])?,S("")]))
}
// callback @ 61
fn v_callback_20(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_collection_21=Cell::new(U);
store(&v_collection_21,arg(args,0));
{
let v_reports_22=Cell::new(U);
store(&v_reports_22,c.method({let left=c.get(v_collection_21.get(),S("featureReports"))?;if left.nil(){c.list(&[])}else{left}},S("map"),&[c.func(v_callback_23,false,Some(this),&[])])?);
return Ok(c.concat(&[S("usage 0x"),c.method(c.get(v_collection_21.get(),S("usagePage"))?,S("toString"),&[D(16.0)])?,S(":0x"),c.method(c.get(v_collection_21.get(),S("usage"))?,S("toString"),&[D(16.0)])?,S(" · feature "),{let left=c.method(v_reports_22.get(),S("join"),&[S(", ")])?;if !c.truth(left){S("none")}else{left}},S("")]));
}
Ok(U)
}
// EggOtHidClient_describeCollections @ 60
fn v_EggOtHidClient_describeCollections_19(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok({let left=c.method(c.method({let left=c.get(c.get(this,S("device"))?,S("collections"))?;if left.nil(){c.list(&[])}else{left}},S("map"),&[c.func(v_callback_20,false,Some(this),&[])])?,S("join"),&[S(" | ")])?;if !c.truth(left){S("No HID collections reported")}else{left}});
}
Ok(U)
}
// EggOtHidClient_getDpiOptions @ 66
fn v_EggOtHidClient_getDpiOptions_25(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_values_26=Cell::new(U);
store(&v_values_26,c.list(&[]));
{let v_cpi_28=Cell::new(U);store(&v_cpi_28,D(50.0));'v_loop_27: while c.truth(B(c.cmp(v_cpi_28.get(),c.get(c.get(this,S("profile"))?,S("maxCpi"))?)<=0.0)){c.step()?;'v_loop_27_next: {{
let v_step_29=Cell::new(U);
let _=c.method(v_values_26.get(),S("push"),&[v_cpi_28.get()])?;
store(&v_step_29,c.call(c.load("m_endgame_gear_ot",super::m_endgame_gear_ot::init,"otCpiStep")?,U,&[c.add(v_cpi_28.get(),D(1.0))])?);
let _={let old=v_cpi_28.get();let new=c.add(old,v_step_29.get());store(&v_cpi_28,new);new};
}}}}
return Ok(v_values_26.get());
}
Ok(U)
}
// callback @ 76
fn v_callback_39(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(c.method(this,S("loadProfile"),&[D(0.0)])?)
}
// callback @ 79
fn v_callback_41(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(Null)
}
// callback @ 88
fn v_callback_42(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_value_43=Cell::new(U);
let v_slot_44=Cell::new(U);
store(&v_value_43,arg(args,0));
store(&v_slot_44,arg(args,1));
Ok(c.call(c.load("m_endgame_gear_ot",super::m_endgame_gear_ot::init,"otDecodeButtonRemap")?,U,&[v_slot_44.get(),v_value_43.get()])?)
}
// callback @ 118
fn v_callback_46(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_effect_31=caps[0];
let v_x_47=Cell::new(U);
let v_i_48=Cell::new(U);
store(&v_x_47,arg(args,0));
store(&v_i_48,arg(args,1));
Ok(c.obj(&[(S("x"),v_x_47.get()),
(S("y"),{let left=c.get(c.get(c.val(v_effect_31),S("cpiY"))?,v_i_48.get())?;if left.nil(){v_x_47.get()}else{left}}),
(S("active"),B(c.eq(v_i_48.get(),c.get(c.val(v_effect_31),S("cpiIndex"))?)))]))
}
// callback @ 141
fn v_callback_50(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_effect_31=caps[0];
let v_r_51=Cell::new(U);
let v_i_52=Cell::new(U);
store(&v_r_51,arg(args,0));
store(&v_i_52,arg(args,1));
Ok(c.obj(&[(S("r"),v_r_51.get()),
(S("g"),{let left=c.get(c.get(c.val(v_effect_31),S("green"))?,v_i_52.get())?;if left.nil(){D(0.0)}else{left}}),
(S("b"),{let left=c.get(c.get(c.val(v_effect_31),S("blue"))?,v_i_52.get())?;if left.nil(){D(0.0)}else{left}})]))
}
// EggOtHidClient_readStatus @ 75
fn v_EggOtHidClient_readStatus_30(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_effect_31=c.slot(U);
let v_telemetry_32=Cell::new(U);
let v_activeCpi_33=Cell::new(U);
let v_activeY_34=Cell::new(U);
let v_pollHz_35=Cell::new(U);
let v_lodLabel_36=Cell::new(U);
let v_flags_37=Cell::new(U);
let v_buttonActions_38=Cell::new(U);
let v_v_40=c.wait(c.method(this,S("run"),&[c.func(v_callback_39,false,Some(this),&[])])?)?;c.assign(v_effect_31,c.get(v_v_40,S("effect"))?);store(&v_telemetry_32,c.get(v_v_40,S("telemetry"))?);
if c.truth(B(c.eq(c.get(this,S("firmwareRaw"))?,U))){{

let _={let obj=this;let key=S("firmwareRaw");c.set(obj,key,c.wait(c.method(c.method(this,S("queryFirmwareRaw"),&[])?,S("catch"),&[c.func(v_callback_41,false,Some(this),&[])])?)?)?};
}}
store(&v_activeCpi_33,{let left=c.get(c.get(c.val(v_effect_31),S("cpi"))?,c.get(c.val(v_effect_31),S("cpiIndex"))?)?;if left.nil(){D(800.0)}else{left}});
store(&v_activeY_34,{let left=c.get(c.get(c.val(v_effect_31),S("cpiY"))?,c.get(c.val(v_effect_31),S("cpiIndex"))?)?;if left.nil(){v_activeCpi_33.get()}else{left}});
store(&v_pollHz_35,{let left=c.call(c.load("m_endgame_gear_ot",super::m_endgame_gear_ot::init,"otPollRateHz")?,U,&[c.get(c.val(v_effect_31),S("pollrateIndex"))?])?;if left.nil(){c.call(c.load("m_endgame_gear_ot",super::m_endgame_gear_ot::init,"otPollRateHz")?,U,&[{let left=c.get(c.get(c.val(v_effect_31),S("pollRates"))?,c.get(c.val(v_effect_31),S("pollrateIndex"))?)?;if left.nil(){D(-c.num(D(1.0)))}else{left}}])?}else{left}});
if c.truth(B(c.eq(v_pollHz_35.get(),Null))){return Err(c.new_(c.global("Error"),&[c.concat(&[S("The mouse reported an unknown poll-rate index "),c.get(c.val(v_effect_31),S("pollrateIndex"))?,S(".")])])?);}
store(&v_lodLabel_36,c.call(c.load("m_endgame_gear_ot",super::m_endgame_gear_ot::init,"otLodLabel")?,U,&[c.get(c.val(v_effect_31),S("dcuThreshold"))?])?);
store(&v_flags_37,c.get(c.val(v_effect_31),S("profileFlags"))?);
store(&v_buttonActions_38,c.method(c.get(c.val(v_effect_31),S("buttonRemap"))?,S("map"),&[c.func(v_callback_42,false,Some(this),&[])])?);
return Ok(c.obj(&[(S("brand"),S("Endgame Gear")),
(S("name"),c.get(c.get(this,S("profile"))?,S("name"))?),
(S("batteryPercent"),Null),
(S("batteryState"),S("Unknown")),
(S("dpi"),v_activeCpi_33.get()),
(S("dpiY"),v_activeY_34.get()),
(S("supportsSeparateDpiAxes"),B(true)),
(S("pollingRateHz"),v_pollHz_35.get()),
(S("supportedPollingRates"),c.list(&{let mut v_v_45=Vec::new();v_v_45.extend(c.items(c.load("m_endgame_gear_ot",super::m_endgame_gear_ot::init,"OT_POLLING_RATES")?)?);v_v_45})),
(S("activeProfile"),c.get(c.val(v_effect_31),S("activeProfile"))?),
(S("profileCount"),c.method(c.global("Math"),S("max"),&[c.get(c.val(v_effect_31),S("maxProfile"))?,D(1.0)])?),
(S("profileNames"),{if c.truth(c.get(c.val(v_effect_31),S("profileName"))?){c.list(&[c.get(c.val(v_effect_31),S("profileName"))?])}else{c.list(&[])}}),
(S("connectionType"),S("Wired")),
(S("connectionDetail"),c.concat(&[S("Wired USB - PID 0x"),c.method(c.method(c.get(c.get(this,S("device"))?,S("productId"))?,S("toString"),&[D(16.0)])?,S("toUpperCase"),&[])?,S(" - "),c.method(c.get(c.get(this,S("profile"))?,S("sensorFamily"))?,S("toUpperCase"),&[])?,S("")])),
(S("motionSync"),B(!c.eq(D((c.int(v_flags_37.get())&c.int(D((c.int(c.get(c.load("m_endgame_gear_ot",super::m_endgame_gear_ot::init,"OT_PROFILE_FLAG")?,S("motionSyncResponsive"))?)|c.int(c.get(c.load("m_endgame_gear_ot",super::m_endgame_gear_ot::init,"OT_PROFILE_FLAG")?,S("motionSyncSmooth"))?))as f64)))as f64),D(0.0)))),
(S("angleSnapping"),B(!c.eq(D((c.int(v_flags_37.get())&c.int(c.get(c.load("m_endgame_gear_ot",super::m_endgame_gear_ot::init,"OT_PROFILE_FLAG")?,S("angleSnapping"))?))as f64),D(0.0)))),
(S("rippleControl"),B(!c.eq(D((c.int(v_flags_37.get())&c.int(c.get(c.load("m_endgame_gear_ot",super::m_endgame_gear_ot::init,"OT_PROFILE_FLAG")?,S("rippleControl"))?))as f64),D(0.0)))),
(S("slamclickFilter"),B(!c.eq(D((c.int(v_flags_37.get())&c.int(c.get(c.load("m_endgame_gear_ot",super::m_endgame_gear_ot::init,"OT_PROFILE_FLAG")?,S("slamClickFilter"))?))as f64),D(0.0)))),
(S("liftOffDistance"),{if c.truth(B(c.eq(v_lodLabel_36.get(),S("1 mm")))){S("Medium")}else{{if c.truth(B(c.eq(v_lodLabel_36.get(),S("2 mm")))){S("High")}else{Null}}}}),
(S("firmware"),c.list(&[])),
(S("ui"),c.obj(&[(S("family"),S("egg-ot")),
(S("defaultDisplayName"),c.get(c.get(this,S("profile"))?,S("name"))?),
(S("hideSleepCard"),B(true))])),
(S("otProfileIndex"),c.get(c.val(v_effect_31),S("profileIndex"))?),
(S("otProfileCount"),c.method(c.global("Math"),S("max"),&[c.get(c.val(v_effect_31),S("maxProfile"))?,D(1.0)])?),
(S("otProfileNames"),{if c.truth(c.get(c.val(v_effect_31),S("profileName"))?){c.list(&[c.get(c.val(v_effect_31),S("profileName"))?])}else{c.list(&[])}}),
(S("otCpiStages"),c.method(c.get(c.val(v_effect_31),S("cpi"))?,S("map"),&[c.func(v_callback_46,false,Some(this),&[v_effect_31])])?),
(S("otCpiMin"),D(50.0)),
(S("otCpiMax"),c.get(c.get(this,S("profile"))?,S("maxCpi"))?),
(S("otActiveCpiIndex"),c.get(c.val(v_effect_31),S("cpiIndex"))?),
(S("otPollRates"),c.list(&{let mut v_v_49=Vec::new();v_v_49.extend(c.items(c.get(c.val(v_effect_31),S("pollRates"))?)?);v_v_49})),
(S("otPollRateIndex"),c.get(c.val(v_effect_31),S("pollrateIndex"))?),
(S("otLodRaw"),c.get(c.val(v_effect_31),S("dcuThreshold"))?),
(S("otLodLabel"),v_lodLabel_36.get()),
(S("otAngleSnapping"),B(!c.eq(D((c.int(v_flags_37.get())&c.int(c.get(c.load("m_endgame_gear_ot",super::m_endgame_gear_ot::init,"OT_PROFILE_FLAG")?,S("angleSnapping"))?))as f64),D(0.0)))),
(S("otRippleControl"),B(!c.eq(D((c.int(v_flags_37.get())&c.int(c.get(c.load("m_endgame_gear_ot",super::m_endgame_gear_ot::init,"OT_PROFILE_FLAG")?,S("rippleControl"))?))as f64),D(0.0)))),
(S("otSlamClickFilter"),B(!c.eq(D((c.int(v_flags_37.get())&c.int(c.get(c.load("m_endgame_gear_ot",super::m_endgame_gear_ot::init,"OT_PROFILE_FLAG")?,S("slamClickFilter"))?))as f64),D(0.0)))),
(S("otMotionSyncResponsive"),B(!c.eq(D((c.int(v_flags_37.get())&c.int(c.get(c.load("m_endgame_gear_ot",super::m_endgame_gear_ot::init,"OT_PROFILE_FLAG")?,S("motionSyncResponsive"))?))as f64),D(0.0)))),
(S("otMotionSyncSmooth"),B(!c.eq(D((c.int(v_flags_37.get())&c.int(c.get(c.load("m_endgame_gear_ot",super::m_endgame_gear_ot::init,"OT_PROFILE_FLAG")?,S("motionSyncSmooth"))?))as f64),D(0.0)))),
(S("otSensitivityX"),c.get(c.val(v_effect_31),S("sensitivityX"))?),
(S("otSensitivityY"),c.get(c.val(v_effect_31),S("sensitivityY"))?),
(S("otAcceleration"),c.get(c.val(v_effect_31),S("acceleration"))?),
(S("otJitterCorrection"),c.get(c.val(v_effect_31),S("jitterCorrection"))?),
(S("otLedStages"),c.method(c.get(c.val(v_effect_31),S("red"))?,S("map"),&[c.func(v_callback_50,false,Some(this),&[v_effect_31])])?),
(S("otButtonActions"),v_buttonActions_38.get()),
(S("otHasRgbEffect"),c.get(c.get(this,S("profile"))?,S("hasRgbEffect"))?),
(S("otRgbMode"),c.get(c.val(v_effect_31),S("rgbMode"))?),
(S("otRgbColor"),c.obj(&[(S("r"),c.get(c.val(v_effect_31),S("rgbRed"))?),
(S("g"),c.get(c.val(v_effect_31),S("rgbGreen"))?),
(S("b"),c.get(c.val(v_effect_31),S("rgbBlue"))?)])),
(S("otRgbBrightness"),c.get(c.val(v_effect_31),S("rgbBrightness"))?),
(S("otRgbSpeed"),c.get(c.val(v_effect_31),S("rgbSpeed"))?),
(S("otBattery"),{if c.truth(v_telemetry_32.get()){c.obj(&[(S("level"),c.get(v_telemetry_32.get(),S("batteryLevel"))?),
(S("charging"),c.get(v_telemetry_32.get(),S("charging"))?)])}else{Null}}),
(S("otFirmwareRaw"),c.get(this,S("firmwareRaw"))?)]));
}
Ok(U)
}
// callback @ 158
fn v_callback_57(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_dpi_54=caps[0];
let v_effect_58=Cell::new(U);
store(&v_effect_58,arg(args,0));
{

{let v_i_60=Cell::new(U);store(&v_i_60,D(0.0));'v_loop_59: while c.truth(B(c.cmp(v_i_60.get(),c.load("m_endgame_gear_ot",super::m_endgame_gear_ot::init,"OT_CPI_COUNT")?)<0.0)){c.step()?;'v_loop_59_next: {{

let _={let obj=c.get(v_effect_58.get(),S("cpi"))?;let key=v_i_60.get();c.set(obj,key,c.val(v_dpi_54))?};
let _={let obj=c.get(v_effect_58.get(),S("cpiY"))?;let key=v_i_60.get();c.set(obj,key,c.val(v_dpi_54))?};
}}let _={let old=v_i_60.get();let new=c.add(old,D(1.0));store(&v_i_60,new);new};}}
}
Ok(U)
}
// EggOtHidClient_setDpi @ 156
fn v_EggOtHidClient_setDpi_53(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_dpi_54=c.slot(U);
c.assign(v_dpi_54,arg(args,0));
{
let v_confirmed_55=Cell::new(U);
let v_back_56=Cell::new(U);
let _=c.method(this,S("assertCpi"),&[c.val(v_dpi_54)])?;
store(&v_confirmed_55,c.wait(c.method(this,S("updateProfile"),&[D(0.0),c.func(v_callback_57,false,Some(this),&[v_dpi_54])])?)?);
store(&v_back_56,{let left=c.get(c.get(v_confirmed_55.get(),S("cpi"))?,c.get(v_confirmed_55.get(),S("cpiIndex"))?)?;if left.nil(){D(-c.num(D(1.0)))}else{left}});
if c.truth(B(!c.eq(v_back_56.get(),c.val(v_dpi_54)))){return Err(c.new_(c.global("Error"),&[c.concat(&[S("The mouse kept CPI stage at "),v_back_56.get(),S(" instead of "),c.val(v_dpi_54),S(".")])])?);}
return Ok(c.val(v_dpi_54));
}
Ok(U)
}
// callback @ 174
fn v_callback_66(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_x_63=caps[0];
let v_level_62=caps[1];
let v_y_64=caps[2];
let v_effect_67=Cell::new(U);
store(&v_effect_67,arg(args,0));
{

let _={let obj=c.get(v_effect_67.get(),S("cpi"))?;let key=c.val(v_level_62);c.set(obj,key,c.val(v_x_63))?};
let _={let obj=c.get(v_effect_67.get(),S("cpiY"))?;let key=c.val(v_level_62);c.set(obj,key,c.val(v_y_64))?};
}
Ok(U)
}
// EggOtHidClient_setCpiStage @ 169
fn v_EggOtHidClient_setCpiStage_61(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_level_62=c.slot(U);
let v_x_63=c.slot(U);
let v_y_64=c.slot(U);
c.assign(v_level_62,arg(args,0));
c.assign(v_x_63,arg(args,1));
c.assign(v_y_64,arg(args,2));
{
let v_confirmed_65=Cell::new(U);
if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[c.val(v_level_62)])?));if !c.truth(left){B(c.cmp(c.val(v_level_62),D(0.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(c.val(v_level_62),c.load("m_endgame_gear_ot",super::m_endgame_gear_ot::init,"OT_CPI_COUNT")?)>=0.0)}else{left}}){return Err(c.new_(c.global("Error"),&[S("Invalid CPI stage.")])?);}
let _=c.method(this,S("assertCpi"),&[c.val(v_x_63)])?;
let _=c.method(this,S("assertCpi"),&[c.val(v_y_64)])?;
store(&v_confirmed_65,c.wait(c.method(this,S("updateProfile"),&[D(0.0),c.func(v_callback_66,false,Some(this),&[v_x_63,v_level_62,v_y_64])])?)?);
if c.truth({let left=B(!c.eq(c.get(c.get(v_confirmed_65.get(),S("cpi"))?,c.val(v_level_62))?,c.val(v_x_63)));if !c.truth(left){B(!c.eq(c.get(c.get(v_confirmed_65.get(),S("cpiY"))?,c.val(v_level_62))?,c.val(v_y_64)))}else{left}}){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("The mouse did not confirm CPI stage "),c.add(c.val(v_level_62),D(1.0)),S(".")])])?);
}}
}
Ok(U)
}
// callback @ 183
fn v_callback_74(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_rate_69=caps[0];
let v_hz_75=Cell::new(U);
let v_v_76=arg(args,0);store(&v_hz_75,c.get(v_v_76,D(1.0))?);
Ok(B(c.eq(v_hz_75.get(),c.val(v_rate_69))))
}
// callback @ 186
fn v_callback_78(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_target_70=caps[0];
let v_effect_79=Cell::new(U);
store(&v_effect_79,arg(args,0));
{

let _={let obj=v_effect_79.get();let key=S("pollrateIndex");c.set(obj,key,c.val(v_target_70))?};
}
Ok(U)
}
// EggOtHidClient_setPollingRate @ 182
fn v_EggOtHidClient_setPollingRate_68(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_rate_69=c.slot(U);
c.assign(v_rate_69,arg(args,0));
{
let v_target_70=c.slot(U);
let v_confirmed_71=Cell::new(U);
let v_back_72=Cell::new(U);
c.assign(v_target_70,'v_opt_73: {c.get({let optional=c.method(c.list(&{let mut v_v_77=Vec::new();v_v_77.extend(c.items(c.method(c.load("m_endgame_gear_ot",super::m_endgame_gear_ot::init,"OT_POLL_RATE_HZ")?,S("entries"),&[])?)?);v_v_77}),S("find"),&[c.func(v_callback_74,false,Some(this),&[v_rate_69])])?;if optional.nil(){break 'v_opt_73 U;}optional},D(0.0))?});
if c.truth(B(c.eq(c.val(v_target_70),U))){return Err(c.new_(c.global("Error"),&[S("Unsupported OT polling rate.")])?);}
store(&v_confirmed_71,c.wait(c.method(this,S("updateProfile"),&[D(0.0),c.func(v_callback_78,false,Some(this),&[v_target_70])])?)?);
store(&v_back_72,c.call(c.load("m_endgame_gear_ot",super::m_endgame_gear_ot::init,"otPollRateHz")?,U,&[c.get(v_confirmed_71.get(),S("pollrateIndex"))?])?);
if c.truth(B(!c.eq(v_back_72.get(),c.val(v_rate_69)))){return Err(c.new_(c.global("Error"),&[c.concat(&[S("The mouse kept "),{let left=v_back_72.get();if left.nil(){S("?")}else{left}},S(" Hz instead of "),c.val(v_rate_69),S(" Hz.")])])?);}
return Ok(c.val(v_rate_69));
}
Ok(U)
}
// callback @ 198
fn v_callback_84(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_raw_82=caps[0];
let v_effect_85=Cell::new(U);
store(&v_effect_85,arg(args,0));
{

let _={let obj=v_effect_85.get();let key=S("dcuThreshold");c.set(obj,key,c.val(v_raw_82))?};
}
Ok(U)
}
// EggOtHidClient_setLiftOffDistance @ 194
fn v_EggOtHidClient_setLiftOffDistance_80(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_value_81=Cell::new(U);
store(&v_value_81,arg(args,0));
{
let v_raw_82=c.slot(U);
let v_confirmed_83=Cell::new(U);
c.assign(v_raw_82,{if c.truth(B(c.eq(v_value_81.get(),S("Medium")))){c.call(c.load("m_endgame_gear_ot",super::m_endgame_gear_ot::init,"otLodRaw")?,U,&[S("1 mm")])?}else{{if c.truth(B(c.eq(v_value_81.get(),S("High")))){c.call(c.load("m_endgame_gear_ot",super::m_endgame_gear_ot::init,"otLodRaw")?,U,&[S("2 mm")])?}else{Null}}}});
if c.truth(B(c.eq(c.val(v_raw_82),Null))){return Err(c.new_(c.global("Error"),&[c.concat(&[S(""),c.get(c.get(this,S("profile"))?,S("name"))?,S(" exposes only 1 mm and 2 mm lift-off distances.")])])?);}
store(&v_confirmed_83,c.wait(c.method(this,S("updateProfile"),&[D(0.0),c.func(v_callback_84,false,Some(this),&[v_raw_82])])?)?);
if c.truth(B(!c.eq(c.get(v_confirmed_83.get(),S("dcuThreshold"))?,c.val(v_raw_82)))){return Err(c.new_(c.global("Error"),&[S("The mouse did not confirm the lift-off distance.")])?);}
}
Ok(U)
}
// callback @ 205
fn v_callback_91(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_enabled_88=caps[0];
let v_flag_87=caps[1];
let v_effect_92=Cell::new(U);
store(&v_effect_92,arg(args,0));
{

let _={let obj=v_effect_92.get();let key=S("profileFlags");c.set(obj,key,{if c.truth(c.val(v_enabled_88)){D((c.int(c.get(v_effect_92.get(),S("profileFlags"))?)|c.int(c.val(v_flag_87)))as f64)}else{D((c.int(c.get(v_effect_92.get(),S("profileFlags"))?)&c.int(D((!c.int(c.val(v_flag_87)))as f64)))as f64)}})?};
}
Ok(U)
}
// EggOtHidClient_setProcessingFlag @ 204
fn v_EggOtHidClient_setProcessingFlag_86(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_flag_87=c.slot(U);
let v_enabled_88=c.slot(U);
let v_label_89=Cell::new(U);
c.assign(v_flag_87,arg(args,0));
c.assign(v_enabled_88,arg(args,1));
store(&v_label_89,arg(args,2));
{
let v_confirmed_90=Cell::new(U);
store(&v_confirmed_90,c.wait(c.method(this,S("updateProfile"),&[D(0.0),c.func(v_callback_91,false,Some(this),&[v_enabled_88,v_flag_87])])?)?);
if c.truth(B(!c.eq(B(!c.eq(D((c.int(c.get(v_confirmed_90.get(),S("profileFlags"))?)&c.int(c.val(v_flag_87)))as f64),D(0.0))),c.val(v_enabled_88)))){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("The mouse did not confirm "),v_label_89.get(),S(".")])])?);
}}
}
Ok(U)
}
// EggOtHidClient_setAngleSnapping @ 212
fn v_EggOtHidClient_setAngleSnapping_93(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_enabled_94=Cell::new(U);
store(&v_enabled_94,arg(args,0));
{

let _=c.wait(c.method(this,S("setProcessingFlag"),&[c.get(c.load("m_endgame_gear_ot",super::m_endgame_gear_ot::init,"OT_PROFILE_FLAG")?,S("angleSnapping"))?,v_enabled_94.get(),S("angle snapping")])?)?;
}
Ok(U)
}
// EggOtHidClient_setRippleControl @ 215
fn v_EggOtHidClient_setRippleControl_95(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_enabled_96=Cell::new(U);
store(&v_enabled_96,arg(args,0));
{

let _=c.wait(c.method(this,S("setProcessingFlag"),&[c.get(c.load("m_endgame_gear_ot",super::m_endgame_gear_ot::init,"OT_PROFILE_FLAG")?,S("rippleControl"))?,v_enabled_96.get(),S("ripple control")])?)?;
}
Ok(U)
}
// EggOtHidClient_setSlamClickFilter @ 218
fn v_EggOtHidClient_setSlamClickFilter_97(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_enabled_98=Cell::new(U);
store(&v_enabled_98,arg(args,0));
{

let _=c.wait(c.method(this,S("setProcessingFlag"),&[c.get(c.load("m_endgame_gear_ot",super::m_endgame_gear_ot::init,"OT_PROFILE_FLAG")?,S("slamClickFilter"))?,v_enabled_98.get(),S("slam-click filter")])?)?;
}
Ok(U)
}
// EggOtHidClient_setMotionSyncResponsive @ 221
fn v_EggOtHidClient_setMotionSyncResponsive_99(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_enabled_100=Cell::new(U);
store(&v_enabled_100,arg(args,0));
{

let _=c.wait(c.method(this,S("setProcessingFlag"),&[c.get(c.load("m_endgame_gear_ot",super::m_endgame_gear_ot::init,"OT_PROFILE_FLAG")?,S("motionSyncResponsive"))?,v_enabled_100.get(),S("responsive Motion Sync")])?)?;
}
Ok(U)
}
// EggOtHidClient_setMotionSyncSmooth @ 224
fn v_EggOtHidClient_setMotionSyncSmooth_101(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_enabled_102=Cell::new(U);
store(&v_enabled_102,arg(args,0));
{

let _=c.wait(c.method(this,S("setProcessingFlag"),&[c.get(c.load("m_endgame_gear_ot",super::m_endgame_gear_ot::init,"OT_PROFILE_FLAG")?,S("motionSyncSmooth"))?,v_enabled_102.get(),S("smooth Motion Sync")])?)?;
}
Ok(U)
}
// EggOtHidClient_buttonLabels @ 227
fn v_EggOtHidClient_buttonLabels_103(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.list(&{let mut v_v_104=Vec::new();v_v_104.extend(c.items(c.load("m_drivers_endgame_egg_ot_hid",super::m_drivers_endgame_egg_ot_hid::init,"EGG_OT_BUTTON_NAMES")?)?);v_v_104}));
}
Ok(U)
}
// EggOtHidClient_decodeButtonAction @ 230
fn v_EggOtHidClient_decodeButtonAction_105(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_slot_106=Cell::new(U);
let v_value_107=Cell::new(U);
store(&v_slot_106,arg(args,0));
store(&v_value_107,arg(args,1));
{

return Ok(c.call(c.load("m_endgame_gear_ot",super::m_endgame_gear_ot::init,"otDecodeButtonRemap")?,U,&[v_slot_106.get(),v_value_107.get()])?);
}
Ok(U)
}
// EggOtHidClient_buttonActionLabel @ 233
fn v_EggOtHidClient_buttonActionLabel_108(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_action_109=Cell::new(U);
store(&v_action_109,arg(args,0));
{

'v_switch_110:{let disc=c.get(v_action_109.get(),S("key"))?;let start=if c.eq(disc,S("mouse")){0}else if c.eq(disc,S("cpi-loop")){1}else if c.eq(disc,S("cpi-plus")){2}else if c.eq(disc,S("cpi-minus")){3}else if c.eq(disc,S("cpi-custom")){4}else if c.eq(disc,S("keyboard")){5}else if c.eq(disc,S("disabled")){6}else if c.eq(disc,S("raw")){7}else {8};if start<=0 {{
let v_label_111=Cell::new(U);
store(&v_label_111,c.get(c.load("m_drivers_endgame_egg_ot_hid",super::m_drivers_endgame_egg_ot_hid::init,"OT_BUTTON_LABELS")?,D(c.num({let left=c.get(v_action_109.get(),S("eventId"))?;if left.nil(){D(1.0)}else{left}})-c.num(D(1.0))))?);
return Ok({let left=v_label_111.get();if left.nil(){c.concat(&[S("Mouse button "),c.get(v_action_109.get(),S("eventId"))?,S("")])}else{left}});
}}
if start<=1 {return Ok(S("CPI Loop"));}
if start<=2 {return Ok(S("CPI +"));}
if start<=3 {return Ok(S("CPI −"));}
if start<=4 {return Ok(c.concat(&[S("CPI stage "),c.get(v_action_109.get(),S("eventId"))?,S("")]));}
if start<=5 {return Ok({if c.truth(c.get(v_action_109.get(),S("usage"))?){c.concat(&[S("Keyboard HID 0x"),c.method(c.get(v_action_109.get(),S("usage"))?,S("toString"),&[D(16.0)])?,S("")])}else{S("Keyboard (unassigned)")}});}
if start<=6 {return Ok(S("Disabled"));}
if start<=7 {return Ok(c.concat(&[S("Raw event "),c.get(v_action_109.get(),S("eventId"))?,S("")]));}}
}
Ok(U)
}
// callback @ 255
fn v_callback_116(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_image_113=caps[0];
let v_version_114=caps[1];
let v_onProgress_115=caps[2];


{
let v_setup_117=Cell::new(U);
let v_chunks_118=Cell::new(U);
let _=c.wait(c.method(this,S("open"),&[])?)?;
let v_v_119=c.call(c.load("m_endgame_gear_ot",super::m_endgame_gear_ot::init,"otFirmwarePackets")?,U,&[c.val(v_image_113)])?;store(&v_setup_117,c.get(v_v_119,S("setup"))?);store(&v_chunks_118,c.get(v_v_119,S("chunks"))?);
let _={let obj=v_setup_117.get();let key=S("major");c.set(obj,key,c.get(c.val(v_version_114),S("major"))?)?};
let _={let obj=v_setup_117.get();let key=S("minor");c.set(obj,key,c.get(c.val(v_version_114),S("minor"))?)?};
let _={let obj=v_setup_117.get();let key=S("build");c.set(obj,key,c.get(c.val(v_version_114),S("build"))?)?};
let _=c.wait(c.method(this,S("sendPacket"),&[c.call(c.load("m_endgame_gear_ot",super::m_endgame_gear_ot::init,"otEncodeFirmwareSetup")?,U,&[v_setup_117.get()])?])?)?;
let _=c.wait(c.method(this,S("delay"),&[D(2000.0)])?)?;
{let v_index_121=Cell::new(U);store(&v_index_121,D(0.0));'v_loop_120: while c.truth(B(c.cmp(v_index_121.get(),c.get(v_chunks_118.get(),S("length"))?)<0.0)){c.step()?;'v_loop_120_next: {{

let _=c.wait(c.method(this,S("sendPacket"),&[c.call(c.load("m_endgame_gear_ot",super::m_endgame_gear_ot::init,"otEncodeFirmwarePacket")?,U,&[v_index_121.get(),c.get(v_chunks_118.get(),v_index_121.get())?])?])?)?;
let _='v_opt_122: {c.call({let optional=c.val(v_onProgress_115);if optional.nil(){break 'v_opt_122 U;}optional},U,&[c.obj(&[(S("fraction"),D(c.num(c.add(D(10.0),D(c.num(D(c.num(v_index_121.get())/c.num(c.get(v_chunks_118.get(),S("length"))?)))*c.num(D(90.0)))))/c.num(D(100.0)))),
(S("packet"),v_index_121.get()),
(S("packets"),c.get(v_chunks_118.get(),S("length"))?)])])?};
let _=c.wait(c.method(this,S("delay"),&[D(5.0)])?)?;
}}let _={let old=v_index_121.get();let new=c.add(old,D(1.0));store(&v_index_121,new);new};}}
}
Ok(U)
}
// EggOtHidClient_flashFirmware @ 254
fn v_EggOtHidClient_flashFirmware_112(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_image_113=c.slot(U);
let v_version_114=c.slot(U);
let v_onProgress_115=c.slot(U);
c.assign(v_image_113,arg(args,0));
c.assign(v_version_114,arg(args,1));
c.assign(v_onProgress_115,arg(args,2));
{

let _=c.wait(c.method(this,S("run"),&[c.func(v_callback_116,true,Some(this),&[v_image_113,v_version_114,v_onProgress_115])])?)?;
}
Ok(U)
}
// callback @ 272
fn v_callback_124(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

let _=c.wait(c.method(this,S("open"),&[])?)?;
let _=c.wait(c.method(this,S("sendPacket"),&[c.call(c.load("m_endgame_gear_ot",super::m_endgame_gear_ot::init,"otEncodeFirmwareReset")?,U,&[])?])?)?;
}
Ok(U)
}
// EggOtHidClient_resetFirmware @ 271
fn v_EggOtHidClient_resetFirmware_123(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

let _=c.wait(c.method(this,S("run"),&[c.func(v_callback_124,true,Some(this),&[])])?)?;
}
Ok(U)
}
// callback @ 278
fn v_callback_126(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_packet_127=Cell::new(U);
let v_reply_128=Cell::new(U);
let _=c.wait(c.method(this,S("open"),&[])?)?;
store(&v_packet_127,c.new_(c.global("Uint8Array"),&[c.load("m_endgame_gear_ot",super::m_endgame_gear_ot::init,"OT_PACKET_SIZE")?])?);
let _={let obj=v_packet_127.get();let key=D(1.0);c.set(obj,key,c.get(c.load("m_endgame_gear_ot",super::m_endgame_gear_ot::init,"OT_COMTYPE")?,S("queryFirmwareVersion"))?)?};
store(&v_reply_128,c.wait(c.method(this,S("exchange"),&[v_packet_127.get(),B(true)])?)?);
if c.truth(B(!c.truth(v_reply_128.get()))){return Ok(Null);}
return Ok(c.method(c.global("Array"),S("from"),&[c.method(v_reply_128.get(),S("subarray"),&[c.load("m_endgame_gear_ot",super::m_endgame_gear_ot::init,"OT_PAYLOAD_INDEX")?])?])?);
}
Ok(U)
}
// EggOtHidClient_queryFirmwareRaw @ 277
fn v_EggOtHidClient_queryFirmwareRaw_125(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.method(this,S("run"),&[c.func(v_callback_126,true,Some(this),&[])])?);
}
Ok(U)
}
// callback @ 292
fn v_callback_136(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_a_137=Cell::new(U);
let v_b_138=Cell::new(U);
store(&v_a_137,arg(args,0));
store(&v_b_138,arg(args,1));
Ok(D(c.num({if c.truth(B(c.eq(c.get(v_a_137.get(),S("block"))?,c.get(c.load("m_endgame_gear_ot",super::m_endgame_gear_ot::init,"OT_PROFILE_BLOCK")?,S("main"))?))){D(-c.num(D(1.0)))}else{c.get(v_a_137.get(),S("block"))?}})-c.num({if c.truth(B(c.eq(c.get(v_b_138.get(),S("block"))?,c.get(c.load("m_endgame_gear_ot",super::m_endgame_gear_ot::init,"OT_PROFILE_BLOCK")?,S("main"))?))){D(-c.num(D(1.0)))}else{c.get(v_b_138.get(),S("block"))?}})))
}
// EggOtHidClient_loadProfile @ 288
fn v_EggOtHidClient_loadProfile_129(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_profileIndex_130=Cell::new(U);
store(&v_profileIndex_130,arg(args,0));
{
let v_replies_131=Cell::new(U);
let v_blocks_132=Cell::new(U);
let v_effect_133=Cell::new(U);
let v_wirelessReply_134=Cell::new(U);
let v_telemetry_135=Cell::new(U);
let _=c.wait(c.method(this,S("open"),&[])?)?;
store(&v_replies_131,c.new_(c.global("Map"),&[])?);
store(&v_blocks_132,c.method(c.call(c.load("m_endgame_gear_ot",super::m_endgame_gear_ot::init,"otProfileBlocks")?,U,&[])?,S("sort"),&[c.func(v_callback_136,false,Some(this),&[])])?);
{'v_loop_139: for elem in c.items(v_blocks_132.get())?{c.step()?;let v_block_140=Cell::new(U);let v_v_141=elem;store(&v_block_140,c.get(v_v_141,S("block"))?);'v_loop_139_next: {{
let v_reply_142=Cell::new(U);
store(&v_reply_142,c.wait(c.method(this,S("queryBlock"),&[v_block_140.get(),v_profileIndex_130.get()])?)?);
let _=c.method(v_replies_131.get(),S("set"),&[v_block_140.get(),v_reply_142.get()])?;
}}}}
store(&v_effect_133,c.call(c.load("m_endgame_gear_ot",super::m_endgame_gear_ot::init,"otDecodeEffect")?,U,&[c.call(c.load("m_endgame_gear_ot",super::m_endgame_gear_ot::init,"otReassembleEffect")?,U,&[v_replies_131.get()])?])?);
store(&v_wirelessReply_134,c.method(v_replies_131.get(),S("get"),&[c.get(c.load("m_endgame_gear_ot",super::m_endgame_gear_ot::init,"OT_PROFILE_BLOCK")?,S("wireless"))?])?);
store(&v_telemetry_135,{if c.truth({let left=v_wirelessReply_134.get();if c.truth(left){B(c.cmp(c.get(v_wirelessReply_134.get(),S("length"))?,D(8.0))>0.0)}else{left}}){c.call(c.load("m_endgame_gear_ot",super::m_endgame_gear_ot::init,"otParseWirelessTelemetry")?,U,&[v_wirelessReply_134.get()])?}else{Null}});
return Ok(c.obj(&[(S("effect"),v_effect_133.get()),
(S("telemetry"),v_telemetry_135.get())]));
}
Ok(U)
}
// EggOtHidClient_queryBlock @ 302
fn v_EggOtHidClient_queryBlock_143(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_block_144=Cell::new(U);
let v_profileIndex_145=Cell::new(U);
store(&v_block_144,arg(args,0));
store(&v_profileIndex_145,arg(args,1));
{
let v_reply_146=Cell::new(U);
store(&v_reply_146,U);
{let result=match (||->Result<Flow,V>{{

let _={store(&v_reply_146,c.wait(c.method(this,S("exchange"),&[c.call(c.load("m_endgame_gear_ot",super::m_endgame_gear_ot::init,"otEncodeQueryPacket")?,U,&[v_block_144.get(),v_profileIndex_145.get()])?,B(true)])?)?)};
}Ok(Flow::Next)})(){Err(caught)=>(||->Result<Flow,V>{let v_error_147=Cell::new(U);store(&v_error_147,caught);{
let v_message_148=Cell::new(U);
store(&v_message_148,{if c.truth(B(c.is_a(v_error_147.get(),c.global("Error")))){c.get(v_error_147.get(),S("message"))?}else{c.call(c.global("String"),U,&[v_error_147.get()])?}});
return Err(c.new_(c.global("Error"),&[c.concat(&[S("OT profile block "),v_block_144.get(),S(" failed: "),v_message_148.get(),S(" "),c.method(this,S("describeFailureContext"),&[])?,S("")])])?);
}Ok(Flow::Next)})(),other=>other};match result? {Flow::Next=>{},Flow::Return(v)=>{return Ok(v);},Flow::Break=>{unreachable!();},Flow::Continue=>{unreachable!();}}}
if c.truth(B(!c.truth(v_reply_146.get()))){return Err(c.new_(c.global("Error"),&[c.concat(&[S("The mouse did not answer OT profile block "),v_block_144.get(),S(". "),c.method(this,S("describeFailureContext"),&[])?,S("")])])?);}
return Ok(c.method(v_reply_146.get(),S("subarray"),&[c.load("m_endgame_gear_ot",super::m_endgame_gear_ot::init,"OT_PAYLOAD_INDEX")?])?);
}
Ok(U)
}
// EggOtHidClient_describeTrace @ 316
fn v_EggOtHidClient_describeTrace_149(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok({if c.truth(B(c.cmp(c.get(c.get(this,S("trace"))?,S("length"))?,D(0.0))>0.0)){c.method(c.get(this,S("trace"))?,S("join"),&[S(" | ")])?}else{S("no packets")}});
}
Ok(U)
}
// EggOtHidClient_describeFailureContext @ 320
fn v_EggOtHidClient_describeFailureContext_150(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.concat(&[S("Trace: "),c.method(this,S("describeTrace"),&[])?,S(". Collections: "),c.method(this,S("describeCollections"),&[])?,S("")]));
}
Ok(U)
}
// callback @ 326
fn v_callback_158(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_byte_159=Cell::new(U);
store(&v_byte_159,arg(args,0));
Ok(c.method(c.method(v_byte_159.get(),S("toString"),&[D(16.0)])?,S("padStart"),&[D(2.0),S("0")])?)
}
// EggOtHidClient_record @ 323
fn v_EggOtHidClient_record_151(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_direction_152=Cell::new(U);
let v_detail_153=Cell::new(U);
store(&v_direction_152,arg(args,0));
store(&v_detail_153,arg(args,1));
{
let v_text_154=Cell::new(U);
let v_entry_155=Cell::new(U);
let v_last_156=Cell::new(U);
let v_repeat_157=Cell::new(U);
store(&v_text_154,{if c.truth(B(c.eq(S(c.typeof_(v_detail_153.get())),S("string")))){v_detail_153.get()}else{c.method(c.method(c.global("Array"),S("from"),&[c.method(v_detail_153.get(),S("subarray"),&[D(0.0),D(16.0)])?,c.func(v_callback_158,false,Some(this),&[])])?,S("join"),&[S(" ")])?}});
store(&v_entry_155,c.concat(&[S(""),v_direction_152.get(),S(" "),v_text_154.get(),S("")]));
store(&v_last_156,c.get(c.get(this,S("trace"))?,D(c.num(c.get(c.get(this,S("trace"))?,S("length"))?)-c.num(D(1.0))))?);
store(&v_repeat_157,'v_opt_160: {{let recv=v_last_156.get();if recv.nil(){break 'v_opt_160 U;}c.method(recv,S("match"),&[c.pattern("^(.*) x(\\d+)$","")])?}});
if c.truth(B(c.eq(v_last_156.get(),v_entry_155.get()))){{

let _={let obj=c.get(this,S("trace"))?;let key=D(c.num(c.get(c.get(this,S("trace"))?,S("length"))?)-c.num(D(1.0)));c.set(obj,key,c.concat(&[S(""),v_entry_155.get(),S(" x2")]))?};
}}else{if c.truth(B(c.eq('v_opt_161: {c.get({let optional=v_repeat_157.get();if optional.nil(){break 'v_opt_161 U;}optional},D(1.0))?},v_entry_155.get()))){{

let _={let obj=c.get(this,S("trace"))?;let key=D(c.num(c.get(c.get(this,S("trace"))?,S("length"))?)-c.num(D(1.0)));c.set(obj,key,c.concat(&[S(""),v_entry_155.get(),S(" x"),c.add(c.call(c.global("Number"),U,&[c.get(v_repeat_157.get(),D(2.0))?])?,D(1.0)),S("")]))?};
}}else{{

if c.truth(B(c.cmp(c.get(c.get(this,S("trace"))?,S("length"))?,D(24.0))>=0.0)){let _=c.method(c.get(this,S("trace"))?,S("shift"),&[])?;}
let _=c.method(c.get(this,S("trace"))?,S("push"),&[v_entry_155.get()])?;
}}}
let _=c.method(c.global("console"),S("log"),&[c.concat(&[S("[egg-ot] "),v_direction_152.get(),S(" "),v_text_154.get(),S("")])])?;
}
Ok(U)
}
// callback @ 344
fn v_callback_165(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_profileIndex_163=caps[0];
let v_change_164=caps[1];


{
let v_effect_166=Cell::new(U);
let v_patched_167=Cell::new(U);
let v_bytes_168=Cell::new(U);
let v_confirmed_169=Cell::new(U);
let v_v_170=c.wait(c.method(this,S("loadProfile"),&[c.val(v_profileIndex_163)])?)?;store(&v_effect_166,c.get(v_v_170,S("effect"))?);
store(&v_patched_167,{let v_obj_171=c.obj(&[]);c.copy(v_obj_171,v_effect_166.get())?;
c.set(v_obj_171,S("cpi"),c.list(&{let mut v_v_172=Vec::new();v_v_172.extend(c.items(c.get(v_effect_166.get(),S("cpi"))?)?);v_v_172}))?;
c.set(v_obj_171,S("cpiY"),c.list(&{let mut v_v_173=Vec::new();v_v_173.extend(c.items(c.get(v_effect_166.get(),S("cpiY"))?)?);v_v_173}))?;
c.set(v_obj_171,S("pollRates"),c.list(&{let mut v_v_174=Vec::new();v_v_174.extend(c.items(c.get(v_effect_166.get(),S("pollRates"))?)?);v_v_174}))?;
c.set(v_obj_171,S("red"),c.list(&{let mut v_v_175=Vec::new();v_v_175.extend(c.items(c.get(v_effect_166.get(),S("red"))?)?);v_v_175}))?;
c.set(v_obj_171,S("green"),c.list(&{let mut v_v_176=Vec::new();v_v_176.extend(c.items(c.get(v_effect_166.get(),S("green"))?)?);v_v_176}))?;
c.set(v_obj_171,S("blue"),c.list(&{let mut v_v_177=Vec::new();v_v_177.extend(c.items(c.get(v_effect_166.get(),S("blue"))?)?);v_v_177}))?;
c.set(v_obj_171,S("buttonRemap"),c.list(&{let mut v_v_178=Vec::new();v_v_178.extend(c.items(c.get(v_effect_166.get(),S("buttonRemap"))?)?);v_v_178}))?;
c.set(v_obj_171,S("hidUsage"),c.list(&{let mut v_v_179=Vec::new();v_v_179.extend(c.items(c.get(v_effect_166.get(),S("hidUsage"))?)?);v_v_179}))?;
c.set(v_obj_171,S("modifier"),c.list(&{let mut v_v_180=Vec::new();v_v_180.extend(c.items(c.get(v_effect_166.get(),S("modifier"))?)?);v_v_180}))?;v_obj_171});
let _=c.call(c.val(v_change_164),U,&[v_patched_167.get()])?;
store(&v_bytes_168,c.call(c.load("m_endgame_gear_ot",super::m_endgame_gear_ot::init,"otEncodeEffect")?,U,&[v_patched_167.get()])?);
{'v_loop_181: for elem in c.items(c.call(c.load("m_endgame_gear_ot",super::m_endgame_gear_ot::init,"otEncodeProfilePackets")?,U,&[v_bytes_168.get()])?)?{c.step()?;let v_packet_182=Cell::new(U);store(&v_packet_182,elem);'v_loop_181_next: {{

let _=c.wait(c.method(this,S("sendPacket"),&[v_packet_182.get()])?)?;
}}}}
let v_v_183=c.wait(c.method(this,S("loadProfile"),&[c.val(v_profileIndex_163)])?)?;store(&v_confirmed_169,c.get(v_v_183,S("effect"))?);
return Ok(v_confirmed_169.get());
}
Ok(U)
}
// EggOtHidClient_updateProfile @ 343
fn v_EggOtHidClient_updateProfile_162(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_profileIndex_163=c.slot(U);
let v_change_164=c.slot(U);
c.assign(v_profileIndex_163,arg(args,0));
c.assign(v_change_164,arg(args,1));
{

return Ok(c.method(this,S("run"),&[c.func(v_callback_165,true,Some(this),&[v_profileIndex_163,v_change_164])])?);
}
Ok(U)
}
// EggOtHidClient_sendPacket @ 367
fn v_EggOtHidClient_sendPacket_184(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_packet_185=Cell::new(U);
store(&v_packet_185,arg(args,0));
{
let v_writeCounter_186=Cell::new(U);
let v_readCounter_187=Cell::new(U);
let v_payload_188=Cell::new(U);
let v_expectResponse_189=Cell::new(U);
let _=c.wait(c.method(this,S("open"),&[])?)?;
store(&v_writeCounter_186,D(0.0));
store(&v_readCounter_187,D(0.0));
store(&v_payload_188,c.method(c.global("Uint8Array"),S("from"),&[c.method(v_packet_185.get(),S("subarray"),&[D(1.0),c.add(D(1.0),c.get(this,S("packetPayloadLength"))?)])?])?);
store(&v_expectResponse_189,{let left={let left={let left=B(!c.eq(c.get(v_packet_185.get(),D(1.0))?,c.get(c.load("m_endgame_gear_ot",super::m_endgame_gear_ot::init,"OT_COMTYPE")?,S("setProfileData"))?));if c.truth(left){B(!c.eq(c.get(v_packet_185.get(),D(1.0))?,c.get(c.load("m_endgame_gear_ot",super::m_endgame_gear_ot::init,"OT_COMTYPE")?,S("firmwareDlSetup"))?))}else{left}};if c.truth(left){B(!c.eq(c.get(v_packet_185.get(),D(1.0))?,c.get(c.load("m_endgame_gear_ot",super::m_endgame_gear_ot::init,"OT_COMTYPE")?,S("firmwareDataPacket"))?))}else{left}};if c.truth(left){B(!c.eq(c.get(v_packet_185.get(),D(1.0))?,c.get(c.load("m_endgame_gear_ot",super::m_endgame_gear_ot::init,"OT_COMTYPE")?,S("resetFirmware"))?))}else{left}});
{'v_loop_190: while c.truth(B(c.cmp({let old=v_writeCounter_186.get();let new=c.add(old,D(1.0));store(&v_writeCounter_186,new);old},c.load("m_endgame_gear_ot",super::m_endgame_gear_ot::init,"OT_WRITE_RETRIES")?)<0.0)){c.step()?;'v_loop_190_next: {{
let v_sent_191=Cell::new(U);
store(&v_sent_191,c.wait(c.method(c.get(this,S("device"))?,S("sendFeatureReport"),&[c.load("m_endgame_gear_ot",super::m_endgame_gear_ot::init,"OT_REPORT_ID")?,v_payload_188.get()])?)?);
if c.truth({let left=B(c.eq(S(c.typeof_(v_sent_191.get())),S("number")));if c.truth(left){B(c.cmp(v_sent_191.get(),D(0.0))<=0.0)}else{left}}){break 'v_loop_190_next;}
{

{'v_loop_192: while c.truth(B(c.cmp({let old=v_readCounter_187.get();let new=c.add(old,D(1.0));store(&v_readCounter_187,new);old},c.load("m_endgame_gear_ot",super::m_endgame_gear_ot::init,"OT_READ_RETRIES")?)<0.0)){c.step()?;'v_loop_192_next: {{
let v_reply_193=Cell::new(U);
store(&v_reply_193,c.wait(c.method(this,S("receivePacket"),&[])?)?);
if c.truth(B(!c.eq(c.get(v_reply_193.get(),D(1.0))?,D(0.0)))){{

if c.truth(v_expectResponse_189.get()){{

if c.truth(B(c.eq(c.get(v_reply_193.get(),D(1.0))?,c.get(c.load("m_endgame_gear_ot",super::m_endgame_gear_ot::init,"OT_COMTYPE")?,S("ack"))?))){break 'v_loop_192_next;}
return Ok(U);
}}else{if c.truth({let left=B(c.eq(c.get(v_reply_193.get(),D(1.0))?,c.get(c.load("m_endgame_gear_ot",super::m_endgame_gear_ot::init,"OT_COMTYPE")?,S("ack"))?));if !c.truth(left){B(c.eq(c.get(v_reply_193.get(),D(1.0))?,c.get(c.load("m_endgame_gear_ot",super::m_endgame_gear_ot::init,"OT_COMTYPE")?,S("response"))?))}else{left}}){{

return Ok(U);
}}}
}}
}}}}
}
}}}}
return Err(c.new_(c.global("Error"),&[S("The Endgame Gear OT mouse did not acknowledge the packet.")])?);
}
Ok(U)
}
// EggOtHidClient_exchange @ 399
fn v_EggOtHidClient_exchange_194(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_packet_195=Cell::new(U);
let v_expectResponse_196=Cell::new(U);
store(&v_packet_195,arg(args,0));
store(&v_expectResponse_196,arg(args,1));
{
let v_payload_197=Cell::new(U);
let v_writeCounter_198=Cell::new(U);
let _=c.wait(c.method(this,S("open"),&[])?)?;
store(&v_payload_197,c.method(c.global("Uint8Array"),S("from"),&[c.method(v_packet_195.get(),S("subarray"),&[D(1.0),c.add(D(1.0),c.get(this,S("packetPayloadLength"))?)])?])?);
store(&v_writeCounter_198,D(0.0));
{'v_loop_199: while c.truth(B(c.cmp({let old=v_writeCounter_198.get();let new=c.add(old,D(1.0));store(&v_writeCounter_198,new);old},c.load("m_endgame_gear_ot",super::m_endgame_gear_ot::init,"OT_WRITE_RETRIES")?)<0.0)){c.step()?;'v_loop_199_next: {{
let v_sent_200=Cell::new(U);
let v_readCounter_201=Cell::new(U);
let _=c.method(this,S("record"),&[S("tx"),v_payload_197.get()])?;
store(&v_sent_200,c.wait(c.method(c.get(this,S("device"))?,S("sendFeatureReport"),&[c.load("m_endgame_gear_ot",super::m_endgame_gear_ot::init,"OT_REPORT_ID")?,v_payload_197.get()])?)?);
if c.truth({let left=B(c.eq(S(c.typeof_(v_sent_200.get())),S("number")));if c.truth(left){B(c.cmp(v_sent_200.get(),D(0.0))<=0.0)}else{left}}){{

let _=c.method(this,S("record"),&[S("err"),c.concat(&[S("write returned "),v_sent_200.get(),S("")])])?;
break 'v_loop_199_next;
}}
store(&v_readCounter_201,D(0.0));
{'v_loop_202: while c.truth(B(c.cmp({let old=v_readCounter_201.get();let new=c.add(old,D(1.0));store(&v_readCounter_201,new);old},c.load("m_endgame_gear_ot",super::m_endgame_gear_ot::init,"OT_READ_RETRIES")?)<0.0)){c.step()?;'v_loop_202_next: {{
let v_reply_203=Cell::new(U);
store(&v_reply_203,U);
{let result=match (||->Result<Flow,V>{{

let _={store(&v_reply_203,c.wait(c.method(this,S("receivePacket"),&[])?)?)};
}Ok(Flow::Next)})(){Err(caught)=>(||->Result<Flow,V>{let v_error_204=Cell::new(U);store(&v_error_204,caught);{

let _=c.method(this,S("record"),&[S("err"),{if c.truth(B(c.is_a(v_error_204.get(),c.global("Error")))){c.get(v_error_204.get(),S("message"))?}else{c.call(c.global("String"),U,&[v_error_204.get()])?}}])?;
return Err(v_error_204.get());
}Ok(Flow::Next)})(),other=>other};match result? {Flow::Next=>{},Flow::Return(v)=>{return Ok(v);},Flow::Break=>{break 'v_loop_202;},Flow::Continue=>{break 'v_loop_202_next;}}}
let _=c.method(this,S("record"),&[S("rx"),v_reply_203.get()])?;
if c.truth(B(c.eq(c.get(v_reply_203.get(),D(1.0))?,D(0.0)))){break 'v_loop_202_next;}
if c.truth(v_expectResponse_196.get()){{

if c.truth(B(c.eq(c.get(v_reply_203.get(),D(1.0))?,c.get(c.load("m_endgame_gear_ot",super::m_endgame_gear_ot::init,"OT_COMTYPE")?,S("ack"))?))){break 'v_loop_202_next;}
return Ok(v_reply_203.get());
}}else{if c.truth({let left=B(c.eq(c.get(v_reply_203.get(),D(1.0))?,c.get(c.load("m_endgame_gear_ot",super::m_endgame_gear_ot::init,"OT_COMTYPE")?,S("ack"))?));if !c.truth(left){B(c.eq(c.get(v_reply_203.get(),D(1.0))?,c.get(c.load("m_endgame_gear_ot",super::m_endgame_gear_ot::init,"OT_COMTYPE")?,S("response"))?))}else{left}}){{

return Ok(v_reply_203.get());
}}}
}}}}
}}}}
return Ok(Null);
}
Ok(U)
}
// callback @ 439
fn v_callback_211(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_reject_210=caps[0];


Ok(c.call(c.val(v_reject_210),U,&[c.new_(c.global("Error"),&[S("OT feature read timed out")])?])?)
}
// callback @ 439
fn v_callback_208(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v___209=Cell::new(U);
let v_reject_210=c.slot(U);
store(&v___209,arg(args,0));
c.assign(v_reject_210,arg(args,1));
Ok(c.method(c.global("window"),S("setTimeout"),&[c.func(v_callback_211,false,Some(this),&[v_reject_210]),D(3000.0)])?)
}
// EggOtHidClient_receivePacket @ 436
fn v_EggOtHidClient_receivePacket_205(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_view_206=Cell::new(U);
let v_raw_207=Cell::new(U);
store(&v_view_206,c.wait(c.method(c.global("Promise"),S("race"),&[c.list(&[c.method(c.get(this,S("device"))?,S("receiveFeatureReport"),&[c.load("m_endgame_gear_ot",super::m_endgame_gear_ot::init,"OT_REPORT_ID")?])?,c.new_(c.global("Promise"),&[c.func(v_callback_208,false,Some(this),&[])])?])])?)?);
store(&v_raw_207,c.new_(c.global("Uint8Array"),&[c.method(c.get(v_view_206.get(),S("buffer"))?,S("slice"),&[c.get(v_view_206.get(),S("byteOffset"))?,c.add(c.get(v_view_206.get(),S("byteOffset"))?,c.get(v_view_206.get(),S("byteLength"))?)])?])?);
return Ok(c.call(c.load("m_endgame_gear_ot",super::m_endgame_gear_ot::init,"otNormalizeFeatureReport")?,U,&[v_raw_207.get()])?);
}
Ok(U)
}
// callback @ 448
fn v_callback_222(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_reportId_213=caps[0];
let v_report_223=Cell::new(U);
store(&v_report_223,arg(args,0));
Ok(B(c.eq(c.get(v_report_223.get(),S("reportId"))?,c.val(v_reportId_213))))
}
// callback @ 446
fn v_callback_217(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_reportId_213=caps[0];
let v_reports_215=caps[1];
let v_collect_216=caps[2];
let v_collections_218=Cell::new(U);
store(&v_collections_218,arg(args,0));
{

{'v_loop_219: for elem in c.items({let left=v_collections_218.get();if left.nil(){c.list(&[])}else{left}})?{c.step()?;let v_collection_220=Cell::new(U);store(&v_collection_220,elem);'v_loop_219_next: {{

let _=c.method(c.val(v_reports_215),S("push"),&{let mut v_v_221=Vec::new();v_v_221.extend(c.items(c.method({let left=c.get(v_collection_220.get(),S("featureReports"))?;if left.nil(){c.list(&[])}else{left}},S("filter"),&[c.func(v_callback_222,false,Some(this),&[v_reportId_213])])?)?);v_v_221})?;
let _=c.call(c.val(v_collect_216),U,&[{let left=c.get(v_collection_220.get(),S("children"))?;if left.nil(){c.list(&[])}else{left}}])?;
}}}}
}
Ok(U)
}
// callback @ 454
fn v_callback_227(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_sum_228=Cell::new(U);
let v_item_229=Cell::new(U);
store(&v_sum_228,arg(args,0));
store(&v_item_229,arg(args,1));
Ok(c.add(v_sum_228.get(),D(c.num(c.get(v_item_229.get(),S("reportSize"))?)*c.num(c.get(v_item_229.get(),S("reportCount"))?))))
}
// EggOtHidClient_featurePayloadLength @ 444
fn v_EggOtHidClient_featurePayloadLength_212(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_reportId_213=c.slot(U);
let v_fallback_214=Cell::new(U);
c.assign(v_reportId_213,arg(args,0));
store(&v_fallback_214,arg(args,1));
{
let v_reports_215=c.slot(U);
let v_collect_216=c.slot(U);
c.assign(v_reports_215,c.list(&[]));
c.assign(v_collect_216,c.func(v_callback_217,false,Some(this),&[v_reportId_213,v_reports_215,v_collect_216]));
let _=c.call(c.val(v_collect_216),U,&[{let left=c.get(c.get(this,S("device"))?,S("collections"))?;if left.nil(){c.list(&[])}else{left}}])?;
{'v_loop_224: for elem in c.items(c.val(v_reports_215))?{c.step()?;let v_report_225=Cell::new(U);store(&v_report_225,elem);'v_loop_224_next: {{
let v_bits_226=Cell::new(U);
store(&v_bits_226,c.method({let left=c.get(v_report_225.get(),S("items"))?;if left.nil(){c.list(&[])}else{left}},S("reduce"),&[c.func(v_callback_227,false,Some(this),&[]),D(0.0)])?);
if c.truth(B(c.cmp(v_bits_226.get(),D(0.0))>0.0)){return Ok(c.method(c.global("Math"),S("ceil"),&[D(c.num(v_bits_226.get())/c.num(D(8.0)))])?);}
}}}}
return Ok(v_fallback_214.get());
}
Ok(U)
}
// EggOtHidClient_assertCpi @ 460
fn v_EggOtHidClient_assertCpi_230(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_value_231=Cell::new(U);
store(&v_value_231,arg(args,0));
{

if c.truth(B(!c.truth(c.call(c.load("m_endgame_gear_ot",super::m_endgame_gear_ot::init,"otIsValidCpi")?,U,&[c.get(this,S("profile"))?,v_value_231.get()])?))){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S(""),c.get(c.get(this,S("profile"))?,S("name"))?,S(" CPI must be 50 to "),c.method(c.get(c.get(this,S("profile"))?,S("maxCpi"))?,S("toLocaleString"),&[S("en-US")])?,S(" in 50 CPI steps (100 above 10,000).")])])?);
}}
}
Ok(U)
}
// callback @ 467
fn v_callback_235(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(U)
}
// EggOtHidClient_run @ 465
fn v_EggOtHidClient_run_232(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_operation_233=Cell::new(U);
store(&v_operation_233,arg(args,0));
{
let v_pending_234=Cell::new(U);
store(&v_pending_234,c.method(c.get(this,S("chain"))?,S("then"),&[v_operation_233.get(),v_operation_233.get()])?);
let _={let obj=this;let key=S("chain");c.set(obj,key,c.method(v_pending_234.get(),S("catch"),&[c.func(v_callback_235,false,Some(this),&[])])?)?};
return Ok(v_pending_234.get());
}
Ok(U)
}
// callback @ 471
fn v_callback_238(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_milliseconds_237=caps[0];
let v_resolve_239=Cell::new(U);
store(&v_resolve_239,arg(args,0));
Ok(c.method(c.global("window"),S("setTimeout"),&[v_resolve_239.get(),c.val(v_milliseconds_237)])?)
}
// EggOtHidClient_delay @ 470
fn v_EggOtHidClient_delay_236(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_milliseconds_237=c.slot(U);
c.assign(v_milliseconds_237,arg(args,0));
{

return Ok(c.new_(c.global("Promise"),&[c.func(v_callback_238,false,Some(this),&[v_milliseconds_237])])?);
}
Ok(U)
}
// EggOtHidClient_fields @ 0
fn v_EggOtHidClient_fields_240(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

let _={let obj=this;let key=S("chain");c.set(obj,key,c.method(c.global("Promise"),S("resolve"),&[])?)?};
let _={let obj=this;let key=S("firmwareRaw");c.set(obj,key,U)?};
let _={let obj=this;let key=S("packetPayloadLength");c.set(obj,key,D(c.num(c.load("m_endgame_gear_ot",super::m_endgame_gear_ot::init,"OT_PACKET_SIZE")?)-c.num(D(1.0))))?};
let _={let obj=this;let key=S("trace");c.set(obj,key,c.list(&[]))?};
let _={let obj=this;let key=S("sessionStarted");c.set(obj,key,B(false))?};
let _={let obj=this;let key=S("device");c.set(obj,key,U)?};
let _={let obj=this;let key=S("profile");c.set(obj,key,U)?};
}
Ok(U)
}
