// Native Rust port of @openmouse/protocol 0.92.0. AGPL-3.0-or-later. See tools/translate.mjs.
// finalmouse/index.js
use crate::*;
pub(super) fn init(c:&Ctx)->R{
let this=U;
c.define("m_finalmouse_index","finalmousePawLodRawToMm",c.func(v_finalmousePawLodRawToMm_1,false,None,&[]));
c.define("m_finalmouse_index","finalmousePawLodRawIsCustom",c.func(v_finalmousePawLodRawIsCustom_4,false,None,&[]));
c.define("m_finalmouse_index","finalmousePawLodMmToRaw",c.func(v_finalmousePawLodMmToRaw_6,false,None,&[]));
c.define("m_finalmouse_index","finalmouseClampActuationMm",c.func(v_finalmouseClampActuationMm_9,false,None,&[]));
c.define("m_finalmouse_index","finalmouseActuationMmToSteps",c.func(v_finalmouseActuationMmToSteps_12,false,None,&[]));
c.define("m_finalmouse_index","finalmouseActuationStepsToMm",c.func(v_finalmouseActuationStepsToMm_14,false,None,&[]));
c.define("m_finalmouse_index","finalmouseSignalStrength",c.func(v_finalmouseSignalStrength_16,false,None,&[]));
c.define("m_finalmouse_index","encodeFinalmouseClickMode",c.func(v_encodeFinalmouseClickMode_20,false,None,&[]));
c.define("m_finalmouse_index","encodeFinalmouseTmrActuation",c.func(v_encodeFinalmouseTmrActuation_34,false,None,&[]));
c.define("m_finalmouse_index","encodeFinalmouseTmrMsp",c.func(v_encodeFinalmouseTmrMsp_51,false,None,&[]));
c.define("m_finalmouse_index","encodeFinalmouseProfileData",c.func(v_encodeFinalmouseProfileData_57,false,None,&[]));
c.define("m_finalmouse_index","encodeFinalmouseProfileName",c.func(v_encodeFinalmouseProfileName_60,false,None,&[]));
c.define("m_finalmouse_index","encodeFinalmouseProfileEnable",c.func(v_encodeFinalmouseProfileEnable_65,false,None,&[]));
c.define("m_finalmouse_index","encodeFinalmouseDongleLedData",c.func(v_encodeFinalmouseDongleLedData_68,false,None,&[]));
c.define("m_finalmouse_index","encodeFinalmouseIndicatorColor",c.func(v_encodeFinalmouseIndicatorColor_72,false,None,&[]));
c.define("m_finalmouse_index","encodeFinalmousePairingSet",c.func(v_encodeFinalmousePairingSet_78,false,None,&[]));
c.define("m_finalmouse_index","encodeFinalmousePairingClear",c.func(v_encodeFinalmousePairingClear_80,false,None,&[]));
c.define("m_finalmouse_index","decodeFinalmousePairingState",c.func(v_decodeFinalmousePairingState_81,false,None,&[]));
c.define("m_finalmouse_index","decodeFinalmousePairingResult",c.func(v_decodeFinalmousePairingResult_85,false,None,&[]));
c.define("m_finalmouse_index","decodeFinalmouseTmrLiveReport",c.func(v_decodeFinalmouseTmrLiveReport_87,false,None,&[]));
c.define("m_finalmouse_index","decodeFinalmouseTmrCal",c.func(v_decodeFinalmouseTmrCal_92,false,None,&[]));
c.define("m_finalmouse_index","decodeFinalmouseTmrCalFactory",c.func(v_decodeFinalmouseTmrCalFactory_94,false,None,&[]));
c.define("m_finalmouse_index","assertProfileId",c.func(v_assertProfileId_99,false,None,&[]));
c.define("m_finalmouse_index","u16Bytes",c.func(v_u16Bytes_101,false,None,&[]));
c.define("m_finalmouse_index","buildFinalmouseReport",c.func(v_buildFinalmouseReport_103,false,None,&[]));
c.define("m_finalmouse_index","decodeFinalmouseReport",c.func(v_decodeFinalmouseReport_108,false,None,&[]));
c.define("m_finalmouse_index","finalmouseBatteryPercent",c.func(v_finalmouseBatteryPercent_140,false,None,&[]));
c.define("m_finalmouse_index","u16le",c.func(v_u16le_150,false,None,&[]));
c.define("m_finalmouse_index","i16le",c.func(v_i16le_152,false,None,&[]));
c.define("m_finalmouse_index","u32le",c.func(v_u32le_156,false,None,&[]));
c.define("m_finalmouse_index","decodeAscii",c.func(v_decodeAscii_158,false,None,&[]));
c.define("m_finalmouse_index","FINALMOUSE_REPORT",c.literal("{\"dongle\":2,\"dongleInput\":3,\"main\":4,\"mainInput\":5,\"slx\":1,\"slxInput\":2}")?);
c.define("m_finalmouse_index","FINALMOUSE_COMMAND",c.literal("{\"nrfReset\":1,\"lpcReboot\":8,\"dpi\":16,\"pollingRate\":17,\"motionSync\":18,\"dongleLed\":20,\"liftOffDistance\":21,\"tournamentScrollMode\":23,\"tournamentScrollTimeout\":24,\"pawLod\":25,\"ledBrightness\":26,\"tmrCalCapture\":27,\"tmrCal\":28,\"tmrLiveRequest\":29,\"tmrLiveReport\":30,\"clickMode\":31,\"uptime\":32,\"pairingGet\":40,\"pairingSet\":41,\"pairingClear\":42,\"tmrActuation\":53,\"indicatorColor\":54,\"tmrMsp\":55,\"tmrRtStatus\":56,\"profile\":57,\"profileData\":58,\"clickStats\":59,\"tmrCalFactory\":60,\"dongleLedData\":61,\"profileName\":62,\"profileEnable\":63,\"wakeAll\":96,\"dongleInfo\":10}")?);
c.define("m_finalmouse_index","FINALMOUSE_SLX_DONGLE_PRODUCT_IDS",c.list(&[D(768.0),D(769.0)]));
c.define("m_finalmouse_index","FINALMOUSE_SLX_MOUSE_PRODUCT_IDS",c.list(&[D(784.0),D(785.0)]));
c.define("m_finalmouse_index","FINALMOUSE_ULX_DONGLE_PRODUCT_ID",D(256.0));
c.define("m_finalmouse_index","FINALMOUSE_ULX_MOUSE_PRODUCT_ID",D(258.0));
c.define("m_finalmouse_index","FINALMOUSE_VENDOR_ID",D(13853.0));
c.define("m_finalmouse_index","OUTPUT_REPORT_LENGTH",D(63.0));
c.define("m_finalmouse_index","FINALMOUSE_INDICATOR_MODE",c.obj(&[(S("off"),D(0.0)),
(S("battery"),D(1.0)),
(S("custom"),D(2.0)),
(S("tmrDs"),D(4.0))]));
c.define("m_finalmouse_index","FINALMOUSE_CLICK_MODE",c.obj(&[(S("mechanical"),D(0.0)),
(S("analog"),D(1.0))]));
c.define("m_finalmouse_index","FINALMOUSE_RELEASE_POINT",c.obj(&[(S("normal"),D(0.0)),
(S("early"),D(1.0)),
(S("late"),D(2.0))]));
c.define("m_finalmouse_index","FINALMOUSE_CLICK_INTENT",c.obj(&[(S("on"),D(0.0)),
(S("off"),D(1.0))]));
c.define("m_finalmouse_index","FINALMOUSE_ULTRACLICK_ACTUATION_MM",D(0.1));
c.define("m_finalmouse_index","FINALMOUSE_TMR",c.obj(&[(S("actuationMinMm"),D(0.01)),
(S("actuationMaxMm"),D(0.4)),
(S("actuationStepMm"),D(0.01)),
(S("rtMinUm"),D(150.0)),
(S("rtMaxUm"),D(250.0)),
(S("rtStepUm"),D(10.0)),
(S("rtRecommendedUm"),D(220.0))]));
c.define("m_finalmouse_index","FINALMOUSE_PROFILE",c.obj(&[(S("maxCount"),D(5.0)),
(S("maxNameLength"),D(31.0))]));
c.define("m_finalmouse_index","PAW_PRESET_RAW",c.obj(&[(S("1"),D(2.0)),
(S("2"),D(3.0))]));
c.define("m_finalmouse_index","PAW_RAW_PRESET",c.obj(&[(S("1"),D(0.7)),
(S("2"),D(1.0)),
(S("3"),D(2.0))]));
c.define("m_finalmouse_index","PAW_CUSTOM_STEPS",c.list(&[D(0.7),D(0.8),D(0.9),D(1.0),D(1.1),D(1.2),D(1.3),D(1.4),D(1.5),D(1.6),D(1.7),D(2.0)]));
Ok(U)
}
// finalmousePawLodRawToMm @ 96
fn v_finalmousePawLodRawToMm_1(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_raw_2=Cell::new(U);
store(&v_raw_2,arg(args,0));
{
let v_mm_3=Cell::new(U);
if c.truth(B(c.has(v_raw_2.get(),c.load("m_finalmouse_index",super::m_finalmouse_index::init,"PAW_RAW_PRESET")?))){return Ok(c.get(c.load("m_finalmouse_index",super::m_finalmouse_index::init,"PAW_RAW_PRESET")?,v_raw_2.get())?);}
store(&v_mm_3,D(c.num(v_raw_2.get())/c.num(D(10.0))));
return Ok({if c.truth(c.method(c.load("m_finalmouse_index",super::m_finalmouse_index::init,"PAW_CUSTOM_STEPS")?,S("includes"),&[v_mm_3.get()])?){v_mm_3.get()}else{Null}});
}
Ok(U)
}
// finalmousePawLodRawIsCustom @ 103
fn v_finalmousePawLodRawIsCustom_4(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_raw_5=Cell::new(U);
store(&v_raw_5,arg(args,0));
{

return Ok({let left=B(c.cmp(v_raw_5.get(),D(7.0))>=0.0);if c.truth(left){B(c.cmp(v_raw_5.get(),D(17.0))<=0.0)}else{left}});
}
Ok(U)
}
// finalmousePawLodMmToRaw @ 110
fn v_finalmousePawLodMmToRaw_6(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_mm_7=Cell::new(U);
store(&v_mm_7,arg(args,0));
{
let v_raw_8=Cell::new(U);
if c.truth(B(c.eq(v_mm_7.get(),D(1.0)))){return Ok(c.get(c.load("m_finalmouse_index",super::m_finalmouse_index::init,"PAW_PRESET_RAW")?,D(1.0))?);}
if c.truth(B(c.eq(v_mm_7.get(),D(2.0)))){return Ok(c.get(c.load("m_finalmouse_index",super::m_finalmouse_index::init,"PAW_PRESET_RAW")?,D(2.0))?);}
if c.truth(B(!c.truth(c.method(c.load("m_finalmouse_index",super::m_finalmouse_index::init,"PAW_CUSTOM_STEPS")?,S("includes"),&[v_mm_7.get()])?))){return Ok(Null);}
store(&v_raw_8,c.method(c.global("Math"),S("round"),&[D(c.num(v_mm_7.get())*c.num(D(10.0)))])?);
return Ok({if c.truth({let left=B(c.cmp(v_raw_8.get(),D(7.0))>=0.0);if c.truth(left){B(c.cmp(v_raw_8.get(),D(17.0))<=0.0)}else{left}}){v_raw_8.get()}else{Null}});
}
Ok(U)
}
// finalmouseClampActuationMm @ 121
fn v_finalmouseClampActuationMm_9(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_mm_10=Cell::new(U);
store(&v_mm_10,arg(args,0));
{
let v_stepped_11=Cell::new(U);
store(&v_stepped_11,D(c.num(c.method(c.global("Math"),S("round"),&[D(c.num(v_mm_10.get())/c.num(c.get(c.load("m_finalmouse_index",super::m_finalmouse_index::init,"FINALMOUSE_TMR")?,S("actuationStepMm"))?))])?)*c.num(c.get(c.load("m_finalmouse_index",super::m_finalmouse_index::init,"FINALMOUSE_TMR")?,S("actuationStepMm"))?)));
return Ok(c.method(c.global("Math"),S("min"),&[c.get(c.load("m_finalmouse_index",super::m_finalmouse_index::init,"FINALMOUSE_TMR")?,S("actuationMaxMm"))?,c.method(c.global("Math"),S("max"),&[c.get(c.load("m_finalmouse_index",super::m_finalmouse_index::init,"FINALMOUSE_TMR")?,S("actuationMinMm"))?,c.call(c.global("Number"),U,&[c.method(v_stepped_11.get(),S("toFixed"),&[D(2.0)])?])?])?])?);
}
Ok(U)
}
// finalmouseActuationMmToSteps @ 126
fn v_finalmouseActuationMmToSteps_12(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_mm_13=Cell::new(U);
store(&v_mm_13,arg(args,0));
{

return Ok(c.method(c.global("Math"),S("round"),&[D(c.num(c.call(c.load("m_finalmouse_index",super::m_finalmouse_index::init,"finalmouseClampActuationMm")?,U,&[v_mm_13.get()])?)*c.num(D(100.0)))])?);
}
Ok(U)
}
// finalmouseActuationStepsToMm @ 130
fn v_finalmouseActuationStepsToMm_14(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_steps_15=Cell::new(U);
store(&v_steps_15,arg(args,0));
{

return Ok(c.call(c.load("m_finalmouse_index",super::m_finalmouse_index::init,"finalmouseClampActuationMm")?,U,&[D(c.num(v_steps_15.get())/c.num(D(100.0)))])?);
}
Ok(U)
}
// finalmouseSignalStrength @ 138
fn v_finalmouseSignalStrength_16(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_rssiDbm_17=Cell::new(U);
let v_linkState_18=Cell::new(U);
store(&v_rssiDbm_17,arg(args,0));
store(&v_linkState_18,arg(args,1));
{
let v_magnitude_19=Cell::new(U);
if c.truth({let left=B(c.eq(v_rssiDbm_17.get(),U));if !c.truth(left){B(c.eq(v_linkState_18.get(),D(0.0)))}else{left}}){return Ok(Null);}
store(&v_magnitude_19,c.method(c.global("Math"),S("abs"),&[v_rssiDbm_17.get()])?);
if c.truth(B(c.cmp(v_magnitude_19.get(),D(40.0))<0.0)){return Ok(D(4.0));}
if c.truth(B(c.cmp(v_magnitude_19.get(),D(50.0))<0.0)){return Ok(D(3.0));}
if c.truth(B(c.cmp(v_magnitude_19.get(),D(65.0))<0.0)){return Ok(D(2.0));}
return Ok(D(1.0));
}
Ok(U)
}
// encodeFinalmouseClickMode @ 151
fn v_encodeFinalmouseClickMode_20(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_modeR_21=Cell::new(U);
let v_modeL_22=Cell::new(U);
let v_relR_23=Cell::new(U);
let v_relL_24=Cell::new(U);
let v_intR_25=Cell::new(U);
let v_intL_26=Cell::new(U);
store(&v_modeR_21,arg(args,0));
store(&v_modeL_22,arg(args,1));
store(&v_relR_23,arg(args,2));
store(&v_relL_24,arg(args,3));
store(&v_intR_25,arg(args,4));
store(&v_intL_26,arg(args,5));
{
let v_bytes_27=Cell::new(U);
{'v_loop_28: for elem in c.items(c.list(&[v_modeR_21.get(),v_modeL_22.get()]))?{c.step()?;let v_mode_29=Cell::new(U);store(&v_mode_29,elem);'v_loop_28_next: {{

if c.truth({let left=B(!c.eq(v_mode_29.get(),D(0.0)));if c.truth(left){B(!c.eq(v_mode_29.get(),D(1.0)))}else{left}}){return Err(c.new_(c.global("Error"),&[S("Finalmouse click mode must be 0 (mechanical) or 1 (analog).")])?);}
}}}}
store(&v_bytes_27,c.list(&[D((c.int(v_modeR_21.get())&c.int(D(1.0)))as f64),D((c.int(v_modeL_22.get())&c.int(D(1.0)))as f64)]));
if c.truth({let left={let left={let left=B(!c.eq(v_relR_23.get(),U));if !c.truth(left){B(!c.eq(v_relL_24.get(),U))}else{left}};if !c.truth(left){B(!c.eq(v_intR_25.get(),U))}else{left}};if !c.truth(left){B(!c.eq(v_intL_26.get(),U))}else{left}}){{

if c.truth({let left=B(c.eq(v_relR_23.get(),U));if !c.truth(left){B(c.eq(v_relL_24.get(),U))}else{left}}){return Err(c.new_(c.global("Error"),&[S("Finalmouse release points must be set for both switches together.")])?);}
{'v_loop_30: for elem in c.items(c.list(&[v_relR_23.get(),v_relL_24.get()]))?{c.step()?;let v_rel_31=Cell::new(U);store(&v_rel_31,elem);'v_loop_30_next: {{

if c.truth({let left={let left=B(!c.eq(v_rel_31.get(),D(0.0)));if c.truth(left){B(!c.eq(v_rel_31.get(),D(1.0)))}else{left}};if c.truth(left){B(!c.eq(v_rel_31.get(),D(2.0)))}else{left}}){return Err(c.new_(c.global("Error"),&[S("Finalmouse release point must be 0 (normal), 1 (early) or 2 (late).")])?);}
}}}}
let _=c.method(v_bytes_27.get(),S("push"),&[v_relR_23.get(),v_relL_24.get()])?;
}}
if c.truth({let left=B(!c.eq(v_intR_25.get(),U));if !c.truth(left){B(!c.eq(v_intL_26.get(),U))}else{left}}){{

if c.truth({let left=B(c.eq(v_intR_25.get(),U));if !c.truth(left){B(c.eq(v_intL_26.get(),U))}else{left}}){return Err(c.new_(c.global("Error"),&[S("Finalmouse intent trigger must be set for both switches together.")])?);}
{'v_loop_32: for elem in c.items(c.list(&[v_intR_25.get(),v_intL_26.get()]))?{c.step()?;let v_intent_33=Cell::new(U);store(&v_intent_33,elem);'v_loop_32_next: {{

if c.truth({let left=B(!c.eq(v_intent_33.get(),D(0.0)));if c.truth(left){B(!c.eq(v_intent_33.get(),D(1.0)))}else{left}}){return Err(c.new_(c.global("Error"),&[S("Finalmouse intent trigger must be 0 (on) or 1 (off).")])?);}
}}}}
let _=c.method(v_bytes_27.get(),S("push"),&[v_intR_25.get(),v_intL_26.get()])?;
}}
return Ok(c.new_(c.global("Uint8Array"),&[v_bytes_27.get()])?);
}
Ok(U)
}
// encodeFinalmouseTmrActuation @ 178
fn v_encodeFinalmouseTmrActuation_34(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_thrR_35=Cell::new(U);
let v_thrL_36=Cell::new(U);
let v_hystR_37=Cell::new(U);
let v_hystL_38=Cell::new(U);
let v_relR_39=Cell::new(U);
let v_relL_40=Cell::new(U);
store(&v_thrR_35,arg(args,0));
store(&v_thrL_36,arg(args,1));
store(&v_hystR_37,arg(args,2));
store(&v_hystL_38,arg(args,3));
store(&v_relR_39,arg(args,4));
store(&v_relL_40,arg(args,5));
{
let v_bytes_41=Cell::new(U);
{'v_loop_42: for elem in c.items(c.list(&[v_thrR_35.get(),v_thrL_36.get()]))?{c.step()?;let v_thr_43=Cell::new(U);store(&v_thr_43,elem);'v_loop_42_next: {{

if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_thr_43.get()])?));if !c.truth(left){B(c.cmp(v_thr_43.get(),D(1.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_thr_43.get(),D(40.0))>0.0)}else{left}}){{

return Err(c.new_(c.global("Error"),&[S("Finalmouse actuation steps must be 1-40 (0.01-0.40 mm).")])?);
}}
}}}}
store(&v_bytes_41,c.list(&{let mut v_v_44=Vec::new();v_v_44.extend(c.items(c.call(c.load("m_finalmouse_index",super::m_finalmouse_index::init,"u16Bytes")?,U,&[v_thrR_35.get()])?)?);v_v_44.extend(c.items(c.call(c.load("m_finalmouse_index",super::m_finalmouse_index::init,"u16Bytes")?,U,&[v_thrL_36.get()])?)?);v_v_44}));
if c.truth({let left={let left={let left=B(!c.eq(v_hystR_37.get(),U));if !c.truth(left){B(!c.eq(v_hystL_38.get(),U))}else{left}};if !c.truth(left){B(!c.eq(v_relR_39.get(),U))}else{left}};if !c.truth(left){B(!c.eq(v_relL_40.get(),U))}else{left}}){{

if c.truth({let left=B(c.eq(v_hystR_37.get(),U));if !c.truth(left){B(c.eq(v_hystL_38.get(),U))}else{left}}){{

return Err(c.new_(c.global("Error"),&[S("Finalmouse rapid-trigger sensitivity must be set for both switches together.")])?);
}}
{'v_loop_45: for elem in c.items(c.list(&[v_hystR_37.get(),v_hystL_38.get()]))?{c.step()?;let v_hyst_46=Cell::new(U);store(&v_hyst_46,elem);'v_loop_45_next: {{

if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_hyst_46.get()])?));if !c.truth(left){B(c.cmp(v_hyst_46.get(),c.get(c.load("m_finalmouse_index",super::m_finalmouse_index::init,"FINALMOUSE_TMR")?,S("rtMinUm"))?)<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_hyst_46.get(),c.get(c.load("m_finalmouse_index",super::m_finalmouse_index::init,"FINALMOUSE_TMR")?,S("rtMaxUm"))?)>0.0)}else{left}}){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("Finalmouse rapid-trigger sensitivity must be "),c.get(c.load("m_finalmouse_index",super::m_finalmouse_index::init,"FINALMOUSE_TMR")?,S("rtMinUm"))?,S("-"),c.get(c.load("m_finalmouse_index",super::m_finalmouse_index::init,"FINALMOUSE_TMR")?,S("rtMaxUm"))?,S(" µm.")])])?);
}}
}}}}
let _=c.method(v_bytes_41.get(),S("push"),&{let mut v_v_47=Vec::new();v_v_47.extend(c.items(c.call(c.load("m_finalmouse_index",super::m_finalmouse_index::init,"u16Bytes")?,U,&[v_hystR_37.get()])?)?);v_v_47.extend(c.items(c.call(c.load("m_finalmouse_index",super::m_finalmouse_index::init,"u16Bytes")?,U,&[v_hystL_38.get()])?)?);v_v_47})?;
}}
if c.truth({let left=B(!c.eq(v_relR_39.get(),U));if !c.truth(left){B(!c.eq(v_relL_40.get(),U))}else{left}}){{

if c.truth({let left=B(c.eq(v_relR_39.get(),U));if !c.truth(left){B(c.eq(v_relL_40.get(),U))}else{left}}){{

return Err(c.new_(c.global("Error"),&[S("Finalmouse rapid-trigger release must be set for both switches together.")])?);
}}
{'v_loop_48: for elem in c.items(c.list(&[v_relR_39.get(),v_relL_40.get()]))?{c.step()?;let v_rel_49=Cell::new(U);store(&v_rel_49,elem);'v_loop_48_next: {{

if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_rel_49.get()])?));if !c.truth(left){B(c.cmp(v_rel_49.get(),D(0.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_rel_49.get(),D(65535.0))>0.0)}else{left}}){{

return Err(c.new_(c.global("Error"),&[S("Finalmouse rapid-trigger release must be 0-65535 µm.")])?);
}}
}}}}
let _=c.method(v_bytes_41.get(),S("push"),&{let mut v_v_50=Vec::new();v_v_50.extend(c.items(c.call(c.load("m_finalmouse_index",super::m_finalmouse_index::init,"u16Bytes")?,U,&[v_relR_39.get()])?)?);v_v_50.extend(c.items(c.call(c.load("m_finalmouse_index",super::m_finalmouse_index::init,"u16Bytes")?,U,&[v_relL_40.get()])?)?);v_v_50})?;
}}
return Ok(c.new_(c.global("Uint8Array"),&[v_bytes_41.get()])?);
}
Ok(U)
}
// encodeFinalmouseTmrMsp @ 210
fn v_encodeFinalmouseTmrMsp_51(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_mspR_52=Cell::new(U);
let v_mspL_53=Cell::new(U);
store(&v_mspR_52,arg(args,0));
store(&v_mspL_53,arg(args,1));
{

{'v_loop_54: for elem in c.items(c.list(&[v_mspR_52.get(),v_mspL_53.get()]))?{c.step()?;let v_msp_55=Cell::new(U);store(&v_msp_55,elem);'v_loop_54_next: {{

if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_msp_55.get()])?));if !c.truth(left){B(c.cmp(v_msp_55.get(),D(0.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_msp_55.get(),D(65535.0))>0.0)}else{left}}){return Err(c.new_(c.global("Error"),&[S("Finalmouse MSP must be 0-65535 µm.")])?);}
}}}}
return Ok(c.new_(c.global("Uint8Array"),&[c.list(&{let mut v_v_56=Vec::new();v_v_56.extend(c.items(c.call(c.load("m_finalmouse_index",super::m_finalmouse_index::init,"u16Bytes")?,U,&[v_mspR_52.get()])?)?);v_v_56.extend(c.items(c.call(c.load("m_finalmouse_index",super::m_finalmouse_index::init,"u16Bytes")?,U,&[v_mspL_53.get()])?)?);v_v_56})])?);
}
Ok(U)
}
// encodeFinalmouseProfileData @ 218
fn v_encodeFinalmouseProfileData_57(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_data_58=Cell::new(U);
store(&v_data_58,arg(args,0));
{

return Ok(c.new_(c.global("Uint8Array"),&[c.list(&{let mut v_v_59=Vec::new();v_v_59.extend(c.items(c.call(c.load("m_finalmouse_index",super::m_finalmouse_index::init,"u16Bytes")?,U,&[c.get(v_data_58.get(),S("dpi"))?])?)?);v_v_59.push(D((c.int(c.get(v_data_58.get(),S("lod"))?)&c.int(D(255.0)))as f64));v_v_59.push(D((c.int(c.get(v_data_58.get(),S("motionSync"))?)&c.int(D(255.0)))as f64));v_v_59.push(D((c.int(c.get(v_data_58.get(),S("jscrollMode"))?)&c.int(D(255.0)))as f64));v_v_59.push(D((c.int(c.get(v_data_58.get(),S("jscrollTimeout100ms"))?)&c.int(D(255.0)))as f64));v_v_59.extend(c.items(c.call(c.load("m_finalmouse_index",super::m_finalmouse_index::init,"u16Bytes")?,U,&[c.get(v_data_58.get(),S("thrUmR"))?])?)?);v_v_59.extend(c.items(c.call(c.load("m_finalmouse_index",super::m_finalmouse_index::init,"u16Bytes")?,U,&[c.get(v_data_58.get(),S("thrUmL"))?])?)?);v_v_59.push(D((c.int(c.get(v_data_58.get(),S("modeR"))?)&c.int(D(255.0)))as f64));v_v_59.push(D((c.int(c.get(v_data_58.get(),S("modeL"))?)&c.int(D(255.0)))as f64));v_v_59.push(D((c.int(c.get(v_data_58.get(),S("enabled"))?)&c.int(D(255.0)))as f64));v_v_59})])?);
}
Ok(U)
}
// encodeFinalmouseProfileName @ 233
fn v_encodeFinalmouseProfileName_60(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_id_61=Cell::new(U);
let v_name_62=Cell::new(U);
store(&v_id_61,arg(args,0));
store(&v_name_62,arg(args,1));
{
let v_bytes_63=Cell::new(U);
let _=c.call(c.load("m_finalmouse_index",super::m_finalmouse_index::init,"assertProfileId")?,U,&[v_id_61.get()])?;
store(&v_bytes_63,c.method(c.method(c.global("Array"),S("from"),&[c.method(c.new_(c.global("TextEncoder"),&[])?,S("encode"),&[v_name_62.get()])?])?,S("slice"),&[D(0.0),D(c.num(c.get(c.load("m_finalmouse_index",super::m_finalmouse_index::init,"FINALMOUSE_PROFILE")?,S("maxNameLength"))?)-c.num(D(1.0)))])?);
return Ok(c.new_(c.global("Uint8Array"),&[c.list(&{let mut v_v_64=Vec::new();v_v_64.push(D((c.int(v_id_61.get())&c.int(D(255.0)))as f64));v_v_64.extend(c.items(v_bytes_63.get())?);v_v_64})])?);
}
Ok(U)
}
// encodeFinalmouseProfileEnable @ 239
fn v_encodeFinalmouseProfileEnable_65(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_id_66=Cell::new(U);
let v_enabled_67=Cell::new(U);
store(&v_id_66,arg(args,0));
store(&v_enabled_67,arg(args,1));
{

let _=c.call(c.load("m_finalmouse_index",super::m_finalmouse_index::init,"assertProfileId")?,U,&[v_id_66.get()])?;
return Ok(c.new_(c.global("Uint8Array"),&[c.list(&[D((c.int(v_id_66.get())&c.int(D(255.0)))as f64),{if c.truth(v_enabled_67.get()){D(1.0)}else{D(0.0)}}])])?);
}
Ok(U)
}
// encodeFinalmouseDongleLedData @ 244
fn v_encodeFinalmouseDongleLedData_68(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_led_69=Cell::new(U);
store(&v_led_69,arg(args,0));
{

let _=c.call(c.load("m_finalmouse_index",super::m_finalmouse_index::init,"assertProfileId")?,U,&[c.get(v_led_69.get(),S("id"))?])?;
{'v_loop_70: for elem in c.items(c.list(&[c.get(v_led_69.get(),S("mode"))?,c.get(v_led_69.get(),S("brightness"))?,c.get(v_led_69.get(),S("r"))?,c.get(v_led_69.get(),S("g"))?,c.get(v_led_69.get(),S("b"))?]))?{c.step()?;let v_byte_71=Cell::new(U);store(&v_byte_71,elem);'v_loop_70_next: {{

if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_byte_71.get()])?));if !c.truth(left){B(c.cmp(v_byte_71.get(),D(0.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_byte_71.get(),D(255.0))>0.0)}else{left}}){return Err(c.new_(c.global("Error"),&[S("Finalmouse profile LED bytes must be 0-255.")])?);}
}}}}
return Ok(c.new_(c.global("Uint8Array"),&[c.list(&[D((c.int(c.get(v_led_69.get(),S("id"))?)&c.int(D(255.0)))as f64),c.get(v_led_69.get(),S("mode"))?,c.get(v_led_69.get(),S("brightness"))?,c.get(v_led_69.get(),S("r"))?,c.get(v_led_69.get(),S("g"))?,c.get(v_led_69.get(),S("b"))?])])?);
}
Ok(U)
}
// encodeFinalmouseIndicatorColor @ 253
fn v_encodeFinalmouseIndicatorColor_72(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_r_73=Cell::new(U);
let v_g_74=Cell::new(U);
let v_b_75=Cell::new(U);
store(&v_r_73,arg(args,0));
store(&v_g_74,arg(args,1));
store(&v_b_75,arg(args,2));
{

{'v_loop_76: for elem in c.items(c.list(&[v_r_73.get(),v_g_74.get(),v_b_75.get()]))?{c.step()?;let v_byte_77=Cell::new(U);store(&v_byte_77,elem);'v_loop_76_next: {{

if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_byte_77.get()])?));if !c.truth(left){B(c.cmp(v_byte_77.get(),D(0.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_byte_77.get(),D(255.0))>0.0)}else{left}}){return Err(c.new_(c.global("Error"),&[S("Finalmouse indicator colour bytes must be 0-255.")])?);}
}}}}
return Ok(c.new_(c.global("Uint8Array"),&[c.list(&[v_r_73.get(),v_g_74.get(),v_b_75.get()])])?);
}
Ok(U)
}
// encodeFinalmousePairingSet @ 261
fn v_encodeFinalmousePairingSet_78(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_pairingKey_79=Cell::new(U);
store(&v_pairingKey_79,arg(args,0));
{

if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_pairingKey_79.get()])?));if !c.truth(left){B(c.cmp(v_pairingKey_79.get(),D(0.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_pairingKey_79.get(),D(4294967295.0))>0.0)}else{left}}){{

return Err(c.new_(c.global("Error"),&[S("Finalmouse pairing key must be a 32-bit unsigned integer.")])?);
}}
return Ok(c.new_(c.global("Uint8Array"),&[c.list(&[D(112.0),D(97.0),D(105.0),D(114.0),D((c.int(v_pairingKey_79.get())&c.int(D(255.0)))as f64),D((c.int(D(((c.int(v_pairingKey_79.get())as u32)>>(c.int(D(8.0))&31))as f64))&c.int(D(255.0)))as f64),D((c.int(D(((c.int(v_pairingKey_79.get())as u32)>>(c.int(D(16.0))&31))as f64))&c.int(D(255.0)))as f64),D((c.int(D(((c.int(v_pairingKey_79.get())as u32)>>(c.int(D(24.0))&31))as f64))&c.int(D(255.0)))as f64)])])?);
}
Ok(U)
}
// encodeFinalmousePairingClear @ 274
fn v_encodeFinalmousePairingClear_80(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.new_(c.global("Uint8Array"),&[c.list(&[D(103.0),D(111.0),D(110.0),D(101.0)])])?);
}
Ok(U)
}
// decodeFinalmousePairingState @ 278
fn v_decodeFinalmousePairingState_81(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_payload_82=Cell::new(U);
store(&v_payload_82,arg(args,0));
{
let v_pairingKey_83=Cell::new(U);
let v_systemAddress_84=Cell::new(U);
if c.truth(B(c.cmp(c.get(v_payload_82.get(),S("length"))?,D(9.0))<0.0)){return Ok(Null);}
store(&v_pairingKey_83,c.call(c.load("m_finalmouse_index",super::m_finalmouse_index::init,"u32le")?,U,&[c.method(v_payload_82.get(),S("subarray"),&[D(1.0)])?])?);
store(&v_systemAddress_84,c.call(c.load("m_finalmouse_index",super::m_finalmouse_index::init,"u32le")?,U,&[c.method(v_payload_82.get(),S("subarray"),&[D(5.0)])?])?);
if c.truth({let left=B(c.eq(v_pairingKey_83.get(),Null));if !c.truth(left){B(c.eq(v_systemAddress_84.get(),Null))}else{left}}){return Ok(Null);}
return Ok(c.obj(&[(S("paired"),B(c.eq(c.get(v_payload_82.get(),D(0.0))?,D(0.0)))),
(S("pairingKey"),v_pairingKey_83.get()),
(S("systemAddress"),v_systemAddress_84.get())]));
}
Ok(U)
}
// decodeFinalmousePairingResult @ 288
fn v_decodeFinalmousePairingResult_85(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_payload_86=Cell::new(U);
store(&v_payload_86,arg(args,0));
{

if c.truth(B(c.cmp(c.get(v_payload_86.get(),S("length"))?,D(2.0))<0.0)){return Ok(Null);}
return Ok(c.obj(&[(S("status"),c.get(v_payload_86.get(),D(0.0))?),
(S("rebootRequired"),B(!c.eq(c.get(v_payload_86.get(),D(1.0))?,D(0.0))))]));
}
Ok(U)
}
// decodeFinalmouseTmrLiveReport @ 294
fn v_decodeFinalmouseTmrLiveReport_87(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_payload_88=Cell::new(U);
store(&v_payload_88,arg(args,0));
{
let v_rUm_89=Cell::new(U);
let v_lUm_90=Cell::new(U);
let v_sample_91=Cell::new(U);
if c.truth(B(c.cmp(c.get(v_payload_88.get(),S("length"))?,D(6.0))<0.0)){return Ok(Null);}
store(&v_rUm_89,c.call(c.load("m_finalmouse_index",super::m_finalmouse_index::init,"u16le")?,U,&[c.method(v_payload_88.get(),S("subarray"),&[D(0.0)])?])?);
store(&v_lUm_90,c.call(c.load("m_finalmouse_index",super::m_finalmouse_index::init,"u16le")?,U,&[c.method(v_payload_88.get(),S("subarray"),&[D(2.0)])?])?);
if c.truth({let left=B(c.eq(v_rUm_89.get(),Null));if !c.truth(left){B(c.eq(v_lUm_90.get(),Null))}else{left}}){return Ok(Null);}
store(&v_sample_91,c.obj(&[(S("rUm"),v_rUm_89.get()),
(S("lUm"),v_lUm_90.get()),
(S("rValid"),B(!c.eq(c.get(v_payload_88.get(),D(4.0))?,D(0.0)))),
(S("lValid"),B(!c.eq(c.get(v_payload_88.get(),D(5.0))?,D(0.0))))]));
if c.truth(B(c.cmp(c.get(v_payload_88.get(),S("length"))?,D(12.0))>=0.0)){{

let _={let obj=v_sample_91.get();let key=S("rState");c.set(obj,key,B(!c.eq(c.get(v_payload_88.get(),D(6.0))?,D(0.0))))?};
let _={let obj=v_sample_91.get();let key=S("lState");c.set(obj,key,B(!c.eq(c.get(v_payload_88.get(),D(7.0))?,D(0.0))))?};
let _={let obj=v_sample_91.get();let key=S("rRelDynUm");c.set(obj,key,{let left=c.call(c.load("m_finalmouse_index",super::m_finalmouse_index::init,"u16le")?,U,&[c.method(v_payload_88.get(),S("subarray"),&[D(8.0)])?])?;if left.nil(){U}else{left}})?};
let _={let obj=v_sample_91.get();let key=S("lRelDynUm");c.set(obj,key,{let left=c.call(c.load("m_finalmouse_index",super::m_finalmouse_index::init,"u16le")?,U,&[c.method(v_payload_88.get(),S("subarray"),&[D(10.0)])?])?;if left.nil(){U}else{left}})?};
}}
return Ok(v_sample_91.get());
}
Ok(U)
}
// decodeFinalmouseTmrCal @ 316
fn v_decodeFinalmouseTmrCal_92(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_payload_93=Cell::new(U);
store(&v_payload_93,arg(args,0));
{

if c.truth(B(c.cmp(c.get(v_payload_93.get(),S("length"))?,D(18.0))<0.0)){return Ok(Null);}
return Ok(c.obj(&[(S("right"),c.obj(&[(S("released"),c.call(c.load("m_finalmouse_index",super::m_finalmouse_index::init,"i16le")?,U,&[v_payload_93.get(),D(0.0)])?),
(S("pressed"),c.call(c.load("m_finalmouse_index",super::m_finalmouse_index::init,"i16le")?,U,&[v_payload_93.get(),D(2.0)])?),
(S("valid"),B(!c.eq(c.get(v_payload_93.get(),D(4.0))?,D(0.0)))),
(S("mspRaw"),c.call(c.load("m_finalmouse_index",super::m_finalmouse_index::init,"i16le")?,U,&[v_payload_93.get(),D(10.0)])?),
(S("mrpRaw"),c.call(c.load("m_finalmouse_index",super::m_finalmouse_index::init,"i16le")?,U,&[v_payload_93.get(),D(12.0)])?)])),
(S("left"),c.obj(&[(S("released"),c.call(c.load("m_finalmouse_index",super::m_finalmouse_index::init,"i16le")?,U,&[v_payload_93.get(),D(5.0)])?),
(S("pressed"),c.call(c.load("m_finalmouse_index",super::m_finalmouse_index::init,"i16le")?,U,&[v_payload_93.get(),D(7.0)])?),
(S("valid"),B(!c.eq(c.get(v_payload_93.get(),D(9.0))?,D(0.0)))),
(S("mspRaw"),c.call(c.load("m_finalmouse_index",super::m_finalmouse_index::init,"i16le")?,U,&[v_payload_93.get(),D(14.0)])?),
(S("mrpRaw"),c.call(c.load("m_finalmouse_index",super::m_finalmouse_index::init,"i16le")?,U,&[v_payload_93.get(),D(16.0)])?)]))]));
}
Ok(U)
}
// callback @ 340
fn v_callback_97(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_payload_95=caps[0];
let v_offset_98=Cell::new(U);
store(&v_offset_98,arg(args,0));
Ok(c.obj(&[(S("valid"),B(!c.eq(c.get(c.val(v_payload_95),v_offset_98.get())?,D(0.0)))),
(S("released"),c.call(c.load("m_finalmouse_index",super::m_finalmouse_index::init,"i16le")?,U,&[c.val(v_payload_95),c.add(v_offset_98.get(),D(1.0))])?),
(S("pressed"),c.call(c.load("m_finalmouse_index",super::m_finalmouse_index::init,"i16le")?,U,&[c.val(v_payload_95),c.add(v_offset_98.get(),D(3.0))])?),
(S("mspRaw"),c.call(c.load("m_finalmouse_index",super::m_finalmouse_index::init,"i16le")?,U,&[c.val(v_payload_95),c.add(v_offset_98.get(),D(5.0))])?),
(S("mrpRaw"),c.call(c.load("m_finalmouse_index",super::m_finalmouse_index::init,"i16le")?,U,&[c.val(v_payload_95),c.add(v_offset_98.get(),D(7.0))])?)]))
}
// decodeFinalmouseTmrCalFactory @ 337
fn v_decodeFinalmouseTmrCalFactory_94(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_payload_95=c.slot(U);
c.assign(v_payload_95,arg(args,0));
{
let v_side_96=Cell::new(U);
if c.truth(B(c.cmp(c.get(c.val(v_payload_95),S("length"))?,D(18.0))<0.0)){return Ok(Null);}
store(&v_side_96,c.func(v_callback_97,false,Some(this),&[v_payload_95]));
return Ok(c.obj(&[(S("right"),c.call(v_side_96.get(),U,&[D(0.0)])?),
(S("left"),c.call(v_side_96.get(),U,&[D(9.0)])?)]));
}
Ok(U)
}
// assertProfileId @ 349
fn v_assertProfileId_99(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_id_100=Cell::new(U);
store(&v_id_100,arg(args,0));
{

if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_id_100.get()])?));if !c.truth(left){B(c.cmp(v_id_100.get(),D(0.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_id_100.get(),c.get(c.load("m_finalmouse_index",super::m_finalmouse_index::init,"FINALMOUSE_PROFILE")?,S("maxCount"))?)>=0.0)}else{left}}){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("Finalmouse profile id must be 0-"),D(c.num(c.get(c.load("m_finalmouse_index",super::m_finalmouse_index::init,"FINALMOUSE_PROFILE")?,S("maxCount"))?)-c.num(D(1.0))),S(".")])])?);
}}
}
Ok(U)
}
// u16Bytes @ 354
fn v_u16Bytes_101(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_value_102=Cell::new(U);
store(&v_value_102,arg(args,0));
{

return Ok(c.list(&[D((c.int(v_value_102.get())&c.int(D(255.0)))as f64),D((c.int(D((c.int(v_value_102.get())>>(c.int(D(8.0))&31))as f64))&c.int(D(255.0)))as f64)]));
}
Ok(U)
}
// buildFinalmouseReport @ 358
fn v_buildFinalmouseReport_103(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_command_104=Cell::new(U);
let v_payload_105=Cell::new(U);
store(&v_command_104,arg(args,0));
let v_v_106=arg(args,1);store(&v_payload_105,if v_v_106.undef(){c.new_(c.global("Uint8Array"),&[D(0.0)])?}else{v_v_106});
{
let v_report_107=Cell::new(U);
if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_command_104.get()])?));if !c.truth(left){B(c.cmp(v_command_104.get(),D(0.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_command_104.get(),D(127.0))>0.0)}else{left}}){return Err(c.new_(c.global("Error"),&[S("Invalid Finalmouse command.")])?);}
if c.truth(B(c.cmp(c.get(v_payload_105.get(),S("length"))?,D(c.num(c.load("m_finalmouse_index",super::m_finalmouse_index::init,"OUTPUT_REPORT_LENGTH")?)-c.num(D(3.0))))>0.0)){return Err(c.new_(c.global("Error"),&[S("Finalmouse command payload is too large.")])?);}
store(&v_report_107,c.new_(c.global("Uint8Array"),&[c.load("m_finalmouse_index",super::m_finalmouse_index::init,"OUTPUT_REPORT_LENGTH")?])?);
let _={let obj=v_report_107.get();let key=D(0.0);c.set(obj,key,c.add(D(2.0),c.get(v_payload_105.get(),S("length"))?))?};
let _={let obj=v_report_107.get();let key=D(1.0);c.set(obj,key,D((c.int(D(128.0))|c.int(v_command_104.get()))as f64))?};
let _={let obj=v_report_107.get();let key=D(2.0);c.set(obj,key,c.get(v_payload_105.get(),S("length"))?)?};
let _=c.method(v_report_107.get(),S("set"),&[v_payload_105.get(),D(3.0)])?;
return Ok(v_report_107.get());
}
Ok(U)
}
// decodeFinalmouseReport @ 371
fn v_decodeFinalmouseReport_108(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_reportId_109=Cell::new(U);
let v_data_110=Cell::new(U);
store(&v_reportId_109,arg(args,0));
store(&v_data_110,arg(args,1));
{
let v_mouseInput_111=Cell::new(U);
let v_innerLength_112=Cell::new(U);
let v_body_113=Cell::new(U);
let v_command_114=Cell::new(U);
let v_payloadLength_115=Cell::new(U);
let v_payload_116=Cell::new(U);
store(&v_mouseInput_111,{let left=B(c.eq(v_reportId_109.get(),c.get(c.load("m_finalmouse_index",super::m_finalmouse_index::init,"FINALMOUSE_REPORT")?,S("mainInput"))?));if !c.truth(left){B(c.eq(v_reportId_109.get(),c.get(c.load("m_finalmouse_index",super::m_finalmouse_index::init,"FINALMOUSE_REPORT")?,S("slxInput"))?))}else{left}});
if c.truth({let left={let left=B(!c.truth(v_mouseInput_111.get()));if c.truth(left){B(!c.eq(v_reportId_109.get(),c.get(c.load("m_finalmouse_index",super::m_finalmouse_index::init,"FINALMOUSE_REPORT")?,S("dongleInput"))?))}else{left}};if !c.truth(left){B(c.cmp(c.get(v_data_110.get(),S("length"))?,D(3.0))<0.0)}else{left}}){return Ok(Null);}
store(&v_innerLength_112,c.method(c.global("Math"),S("min"),&[{let left=c.get(v_data_110.get(),D(0.0))?;if left.nil(){D(0.0)}else{left}},D(c.num(c.get(v_data_110.get(),S("length"))?)-c.num(D(1.0)))])?);
store(&v_body_113,c.method(v_data_110.get(),S("subarray"),&[D(1.0),c.add(v_innerLength_112.get(),D(1.0))])?);
if c.truth(B(c.cmp(c.get(v_body_113.get(),S("length"))?,D(2.0))<0.0)){return Ok(Null);}
store(&v_command_114,{let left=c.get(v_body_113.get(),D(0.0))?;if left.nil(){D(-c.num(D(1.0)))}else{left}});
store(&v_payloadLength_115,c.method(c.global("Math"),S("min"),&[{let left=c.get(v_body_113.get(),D(1.0))?;if left.nil(){D(0.0)}else{left}},c.method(c.global("Math"),S("max"),&[D(0.0),D(c.num(c.get(v_body_113.get(),S("length"))?)-c.num(D(2.0)))])?])?);
store(&v_payload_116,c.method(v_body_113.get(),S("subarray"),&[D(2.0),c.add(D(2.0),v_payloadLength_115.get())])?);
if c.truth(B(c.eq(v_reportId_109.get(),c.get(c.load("m_finalmouse_index",super::m_finalmouse_index::init,"FINALMOUSE_REPORT")?,S("dongleInput"))?))){{

return Ok({if c.truth(B(c.eq(v_command_114.get(),c.get(c.load("m_finalmouse_index",super::m_finalmouse_index::init,"FINALMOUSE_COMMAND")?,S("dongleInfo"))?))){c.obj(&[(S("dongleUsbFirmware"),c.call(c.load("m_finalmouse_index",super::m_finalmouse_index::init,"decodeAscii")?,U,&[v_payload_116.get(),D(c.num(v_payloadLength_115.get())-c.num(D(1.0)))])?)])}else{Null}});
}}
'v_switch_117:{let disc=v_command_114.get();let start=if c.eq(disc,D(3.0)){0}else if c.eq(disc,c.get(c.load("m_finalmouse_index",super::m_finalmouse_index::init,"FINALMOUSE_COMMAND")?,S("dpi"))?){1}else if c.eq(disc,D(4.0)){2}else if c.eq(disc,c.get(c.load("m_finalmouse_index",super::m_finalmouse_index::init,"FINALMOUSE_COMMAND")?,S("pollingRate"))?){3}else if c.eq(disc,D(5.0)){4}else if c.eq(disc,D(11.0)){5}else if c.eq(disc,D(12.0)){6}else if c.eq(disc,D(13.0)){7}else if c.eq(disc,D(14.0)){8}else if c.eq(disc,D(18.0)){9}else if c.eq(disc,D(20.0)){10}else if c.eq(disc,D(21.0)){11}else if c.eq(disc,D(23.0)){12}else if c.eq(disc,D(24.0)){13}else if c.eq(disc,D(25.0)){14}else if c.eq(disc,D(26.0)){15}else if c.eq(disc,D(31.0)){16}else if c.eq(disc,D(32.0)){17}else if c.eq(disc,D(36.0)){18}else if c.eq(disc,D(37.0)){19}else if c.eq(disc,D(38.0)){20}else if c.eq(disc,D(40.0)){21}else if c.eq(disc,D(41.0)){22}else if c.eq(disc,D(42.0)){23}else if c.eq(disc,D(53.0)){24}else if c.eq(disc,D(54.0)){25}else if c.eq(disc,D(55.0)){26}else if c.eq(disc,D(57.0)){27}else if c.eq(disc,D(61.0)){28}else if c.eq(disc,D(62.0)){29}else if c.eq(disc,D(63.0)){30}else {31};if start<=0 {}
if start<=1 {{
let v_dpi_118=Cell::new(U);
store(&v_dpi_118,c.call(c.load("m_finalmouse_index",super::m_finalmouse_index::init,"u16le")?,U,&[v_payload_116.get()])?);
return Ok({if c.truth(B(c.eq(v_dpi_118.get(),Null))){Null}else{c.obj(&[(S("dpi"),v_dpi_118.get())])}});
}}
if start<=2 {}
if start<=3 {{
let v_pollingRateHz_119=Cell::new(U);
store(&v_pollingRateHz_119,c.call(c.load("m_finalmouse_index",super::m_finalmouse_index::init,"u16le")?,U,&[v_payload_116.get()])?);
return Ok({if c.truth(B(c.eq(v_pollingRateHz_119.get(),Null))){Null}else{c.obj(&[(S("pollingRateHz"),v_pollingRateHz_119.get())])}});
}}
if start<=4 {{
let v_millivolts_120=Cell::new(U);
store(&v_millivolts_120,c.call(c.load("m_finalmouse_index",super::m_finalmouse_index::init,"u16le")?,U,&[v_payload_116.get()])?);
return Ok({if c.truth(B(c.eq(v_millivolts_120.get(),Null))){Null}else{c.obj(&[(S("batteryVoltageMv"),v_millivolts_120.get()),
(S("batteryPercent"),c.call(c.load("m_finalmouse_index",super::m_finalmouse_index::init,"finalmouseBatteryPercent")?,U,&[v_millivolts_120.get()])?)])}});
}}
if start<=5 {return Ok(c.obj(&[(S("dongleRfFirmware"),c.call(c.load("m_finalmouse_index",super::m_finalmouse_index::init,"decodeAscii")?,U,&[v_payload_116.get(),D(c.num(v_payloadLength_115.get())-c.num(D(1.0)))])?)]));}
if start<=6 {return Ok(c.obj(&[(S("mouseFirmware"),c.call(c.load("m_finalmouse_index",super::m_finalmouse_index::init,"decodeAscii")?,U,&[v_payload_116.get(),D(c.num(v_payloadLength_115.get())-c.num(D(1.0)))])?)]));}
if start<=7 {return Ok({if c.truth(B(c.cmp(c.get(v_payload_116.get(),S("length"))?,D(1.0))<0.0)){Null}else{c.obj(&[(S("rssiDbm"),{if c.truth(B(c.cmp(c.get(v_payload_116.get(),D(0.0))?,D(127.0))>0.0)){D(c.num(c.get(v_payload_116.get(),D(0.0))?)-c.num(D(256.0)))}else{c.get(v_payload_116.get(),D(0.0))?}})])}});}
if start<=8 {return Ok(c.obj(&[(S("mouseSerial"),c.call(c.load("m_finalmouse_index",super::m_finalmouse_index::init,"decodeAscii")?,U,&[v_payload_116.get(),D(c.num(v_payloadLength_115.get())-c.num(D(1.0)))])?)]));}
if start<=9 {return Ok({if c.truth(B(c.cmp(c.get(v_payload_116.get(),S("length"))?,D(1.0))<0.0)){Null}else{c.obj(&[(S("motionSync"),B(c.eq(c.get(v_payload_116.get(),D(0.0))?,D(1.0))))])}});}
if start<=10 {return Ok({if c.truth(B(c.cmp(c.get(v_payload_116.get(),S("length"))?,D(1.0))<0.0)){Null}else{c.obj(&[(S("dongleLedMode"),c.get(v_payload_116.get(),D(0.0))?)])}});}
if start<=11 {return Ok({if c.truth(B(c.cmp(c.get(v_payload_116.get(),S("length"))?,D(1.0))<0.0)){Null}else{c.obj(&[(S("liftOffDistanceMm"),c.get(v_payload_116.get(),D(0.0))?)])}});}
if start<=12 {return Ok({if c.truth(B(c.cmp(c.get(v_payload_116.get(),S("length"))?,D(1.0))<0.0)){Null}else{c.obj(&[(S("tournamentScrollMode"),c.get(v_payload_116.get(),D(0.0))?)])}});}
if start<=13 {return Ok({if c.truth(B(c.cmp(c.get(v_payload_116.get(),S("length"))?,D(1.0))<0.0)){Null}else{c.obj(&[(S("tournamentScrollTimeoutMs"),D(c.num(c.get(v_payload_116.get(),D(0.0))?)*c.num(D(100.0))))])}});}
if start<=14 {{
let v_raw_121=Cell::new(U);
let v_pawLodMm_122=Cell::new(U);
if c.truth(B(c.cmp(c.get(v_payload_116.get(),S("length"))?,D(1.0))<0.0)){return Ok(Null);}
store(&v_raw_121,c.get(v_payload_116.get(),D(0.0))?);
store(&v_pawLodMm_122,c.call(c.load("m_finalmouse_index",super::m_finalmouse_index::init,"finalmousePawLodRawToMm")?,U,&[v_raw_121.get()])?);
return Ok({if c.truth(B(c.eq(v_pawLodMm_122.get(),Null))){Null}else{c.obj(&[(S("pawLodMm"),v_pawLodMm_122.get()),
(S("pawLodCustom"),c.call(c.load("m_finalmouse_index",super::m_finalmouse_index::init,"finalmousePawLodRawIsCustom")?,U,&[v_raw_121.get()])?)])}});
}}
if start<=15 {return Ok({if c.truth(B(c.cmp(c.get(v_payload_116.get(),S("length"))?,D(1.0))<0.0)){Null}else{c.obj(&[(S("ledBrightness"),c.get(v_payload_116.get(),D(0.0))?)])}});}
if start<=16 {{
let v_update_123=Cell::new(U);
if c.truth(B(c.cmp(c.get(v_payload_116.get(),S("length"))?,D(2.0))<0.0)){return Ok(Null);}
store(&v_update_123,c.obj(&[(S("clickModeR"),c.get(v_payload_116.get(),D(0.0))?),
(S("clickModeL"),c.get(v_payload_116.get(),D(1.0))?)]));
if c.truth(B(c.cmp(c.get(v_payload_116.get(),S("length"))?,D(4.0))>=0.0)){{

let _={let obj=v_update_123.get();let key=S("clickReleaseR");c.set(obj,key,c.get(v_payload_116.get(),D(2.0))?)?};
let _={let obj=v_update_123.get();let key=S("clickReleaseL");c.set(obj,key,c.get(v_payload_116.get(),D(3.0))?)?};
}}
if c.truth(B(c.cmp(c.get(v_payload_116.get(),S("length"))?,D(6.0))>=0.0)){{

let _={let obj=v_update_123.get();let key=S("clickIntentR");c.set(obj,key,c.get(v_payload_116.get(),D(4.0))?)?};
let _={let obj=v_update_123.get();let key=S("clickIntentL");c.set(obj,key,c.get(v_payload_116.get(),D(5.0))?)?};
}}
return Ok(v_update_123.get());
}}
if start<=17 {{
let v_uptime_124=Cell::new(U);
store(&v_uptime_124,c.call(c.load("m_finalmouse_index",super::m_finalmouse_index::init,"u32le")?,U,&[v_payload_116.get()])?);
return Ok({if c.truth(B(c.eq(v_uptime_124.get(),Null))){Null}else{c.obj(&[(S("uptime"),v_uptime_124.get())])}});
}}
if start<=18 {return Ok({if c.truth(B(c.cmp(c.get(v_payload_116.get(),S("length"))?,D(1.0))<0.0)){Null}else{c.obj(&[(S("linkState"),c.get(v_payload_116.get(),D(0.0))?)])}});}
if start<=19 {return Ok({if c.truth(B(c.cmp(c.get(v_payload_116.get(),S("length"))?,D(1.0))<0.0)){Null}else{c.obj(&[(S("chargingState"),c.get(v_payload_116.get(),D(0.0))?)])}});}
if start<=20 {{
let v_millivolts_125=Cell::new(U);
let v_update_126=Cell::new(U);
if c.truth(B(c.cmp(c.get(v_payload_116.get(),S("length"))?,D(3.0))<0.0)){return Ok(Null);}
store(&v_millivolts_125,c.call(c.load("m_finalmouse_index",super::m_finalmouse_index::init,"u16le")?,U,&[c.method(v_payload_116.get(),S("subarray"),&[D(1.0)])?])?);
store(&v_update_126,c.obj(&[(S("batterySoc"),c.get(v_payload_116.get(),D(0.0))?)]));
if c.truth(B(!c.eq(v_millivolts_125.get(),Null))){let _={let obj=v_update_126.get();let key=S("batteryVoltageMv");c.set(obj,key,v_millivolts_125.get())?};}
return Ok(v_update_126.get());
}}
if start<=21 {{
let v_pairingState_127=Cell::new(U);
store(&v_pairingState_127,c.call(c.load("m_finalmouse_index",super::m_finalmouse_index::init,"decodeFinalmousePairingState")?,U,&[v_payload_116.get()])?);
return Ok({if c.truth(v_pairingState_127.get()){c.obj(&[(S("pairingState"),v_pairingState_127.get())])}else{Null}});
}}
if start<=22 {}
if start<=23 {{
let v_pairingResult_128=Cell::new(U);
store(&v_pairingResult_128,c.call(c.load("m_finalmouse_index",super::m_finalmouse_index::init,"decodeFinalmousePairingResult")?,U,&[v_payload_116.get()])?);
return Ok({if c.truth(v_pairingResult_128.get()){c.obj(&[(S("pairingResult"),v_pairingResult_128.get())])}else{Null}});
}}
if start<=24 {{
let v_thrR_129=Cell::new(U);
let v_thrL_130=Cell::new(U);
let v_hystR_131=Cell::new(U);
let v_hystL_132=Cell::new(U);
let v_update_133=Cell::new(U);
if c.truth(B(c.cmp(c.get(v_payload_116.get(),S("length"))?,D(8.0))<0.0)){return Ok(Null);}
store(&v_thrR_129,c.call(c.load("m_finalmouse_index",super::m_finalmouse_index::init,"u16le")?,U,&[c.method(v_payload_116.get(),S("subarray"),&[D(0.0)])?])?);
store(&v_thrL_130,c.call(c.load("m_finalmouse_index",super::m_finalmouse_index::init,"u16le")?,U,&[c.method(v_payload_116.get(),S("subarray"),&[D(2.0)])?])?);
store(&v_hystR_131,c.call(c.load("m_finalmouse_index",super::m_finalmouse_index::init,"u16le")?,U,&[c.method(v_payload_116.get(),S("subarray"),&[D(4.0)])?])?);
store(&v_hystL_132,c.call(c.load("m_finalmouse_index",super::m_finalmouse_index::init,"u16le")?,U,&[c.method(v_payload_116.get(),S("subarray"),&[D(6.0)])?])?);
if c.truth({let left={let left={let left=B(c.eq(v_thrR_129.get(),Null));if !c.truth(left){B(c.eq(v_thrL_130.get(),Null))}else{left}};if !c.truth(left){B(c.eq(v_hystR_131.get(),Null))}else{left}};if !c.truth(left){B(c.eq(v_hystL_132.get(),Null))}else{left}}){return Ok(Null);}
store(&v_update_133,c.obj(&[(S("tmrThrR"),v_thrR_129.get()),
(S("tmrThrL"),v_thrL_130.get()),
(S("tmrHystR"),v_hystR_131.get()),
(S("tmrHystL"),v_hystL_132.get())]));
if c.truth(B(c.cmp(c.get(v_payload_116.get(),S("length"))?,D(12.0))>=0.0)){{

let _={let obj=v_update_133.get();let key=S("tmrRelR");c.set(obj,key,c.call(c.load("m_finalmouse_index",super::m_finalmouse_index::init,"u16le")?,U,&[c.method(v_payload_116.get(),S("subarray"),&[D(8.0)])?])?)?};
let _={let obj=v_update_133.get();let key=S("tmrRelL");c.set(obj,key,c.call(c.load("m_finalmouse_index",super::m_finalmouse_index::init,"u16le")?,U,&[c.method(v_payload_116.get(),S("subarray"),&[D(10.0)])?])?)?};
}}
return Ok(v_update_133.get());
}}
if start<=25 {{

if c.truth(B(c.cmp(c.get(v_payload_116.get(),S("length"))?,D(3.0))<0.0)){return Ok(Null);}
return Ok(c.obj(&[(S("indicatorColor"),c.obj(&[(S("r"),c.get(v_payload_116.get(),D(0.0))?),
(S("g"),c.get(v_payload_116.get(),D(1.0))?),
(S("b"),c.get(v_payload_116.get(),D(2.0))?)]))]));
}}
if start<=26 {{
let v_mspR_134=Cell::new(U);
let v_mspL_135=Cell::new(U);
if c.truth(B(c.cmp(c.get(v_payload_116.get(),S("length"))?,D(4.0))<0.0)){return Ok(Null);}
store(&v_mspR_134,c.call(c.load("m_finalmouse_index",super::m_finalmouse_index::init,"u16le")?,U,&[c.method(v_payload_116.get(),S("subarray"),&[D(0.0)])?])?);
store(&v_mspL_135,c.call(c.load("m_finalmouse_index",super::m_finalmouse_index::init,"u16le")?,U,&[c.method(v_payload_116.get(),S("subarray"),&[D(2.0)])?])?);
return Ok({if c.truth({let left=B(c.eq(v_mspR_134.get(),Null));if !c.truth(left){B(c.eq(v_mspL_135.get(),Null))}else{left}}){Null}else{c.obj(&[(S("tmrMspR"),v_mspR_134.get()),
(S("tmrMspL"),v_mspL_135.get())])}});
}}
if start<=27 {{

if c.truth(B(c.cmp(c.get(v_payload_116.get(),S("length"))?,D(2.0))<0.0)){return Ok(Null);}
return Ok(c.obj(&[(S("profileActive"),c.get(v_payload_116.get(),D(0.0))?),
(S("profileCount"),c.get(v_payload_116.get(),D(1.0))?)]));
}}
if start<=28 {{
let v_led_136=Cell::new(U);
if c.truth(B(c.cmp(c.get(v_payload_116.get(),S("length"))?,D(6.0))<0.0)){return Ok(Null);}
store(&v_led_136,c.obj(&[(S("id"),c.get(v_payload_116.get(),D(0.0))?),
(S("mode"),c.get(v_payload_116.get(),D(1.0))?),
(S("brightness"),c.get(v_payload_116.get(),D(2.0))?),
(S("r"),c.get(v_payload_116.get(),D(3.0))?),
(S("g"),c.get(v_payload_116.get(),D(4.0))?),
(S("b"),c.get(v_payload_116.get(),D(5.0))?)]));
return Ok(c.obj(&[(S("profileLeds"),c.obj(&[(c.get(v_led_136.get(),S("id"))?,v_led_136.get())]))]));
}}
if start<=29 {{
let v_bytes_137=Cell::new(U);
let v_end_138=Cell::new(U);
let v_name_139=Cell::new(U);
if c.truth(B(c.cmp(c.get(v_payload_116.get(),S("length"))?,D(2.0))<0.0)){return Ok(Null);}
store(&v_bytes_137,c.method(v_payload_116.get(),S("subarray"),&[D(1.0),c.add(D(1.0),c.get(c.load("m_finalmouse_index",super::m_finalmouse_index::init,"FINALMOUSE_PROFILE")?,S("maxNameLength"))?)])?);
store(&v_end_138,c.method(v_bytes_137.get(),S("indexOf"),&[D(0.0)])?);
store(&v_name_139,c.method(c.new_(c.global("TextDecoder"),&[])?,S("decode"),&[{if c.truth(B(c.cmp(v_end_138.get(),D(0.0))<0.0)){v_bytes_137.get()}else{c.method(v_bytes_137.get(),S("subarray"),&[D(0.0),v_end_138.get()])?}}])?);
return Ok(c.obj(&[(S("profileNames"),c.obj(&[(c.get(v_payload_116.get(),D(0.0))?,v_name_139.get())]))]));
}}
if start<=30 {{

if c.truth(B(c.cmp(c.get(v_payload_116.get(),S("length"))?,D(3.0))<0.0)){return Ok(Null);}
return Ok(c.obj(&[(S("profileActive"),c.get(v_payload_116.get(),D(0.0))?),
(S("profileCount"),c.get(v_payload_116.get(),D(1.0))?),
(S("profileEnabledMask"),c.get(v_payload_116.get(),D(2.0))?)]));
}}
if start<=31 {return Ok(Null);}}
}
Ok(U)
}
// finalmouseBatteryPercent @ 525
fn v_finalmouseBatteryPercent_140(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_millivolts_141=Cell::new(U);
store(&v_millivolts_141,arg(args,0));
{
let v_voltage_142=Cell::new(U);
let v_voltages_143=Cell::new(U);
let v_percentages_144=Cell::new(U);
if c.truth(B(c.cmp(v_millivolts_141.get(),D(0.0))<=0.0)){return Ok(D(0.0));}
store(&v_voltage_142,D(c.num(v_millivolts_141.get())/c.num(D(1000.0))));
store(&v_voltages_143,c.list(&[D(3.0),D(3.62),D(3.66),D(3.74),D(3.88),D(4.17),D(4.38)]));
store(&v_percentages_144,c.list(&[D(0.2),D(5.0),D(10.0),D(25.0),D(50.0),D(75.0),D(100.0)]));
if c.truth(B(c.cmp(v_voltage_142.get(),c.method(v_voltages_143.get(),S("at"),&[D(-c.num(D(1.0)))])?)>=0.0)){return Ok(D(100.0));}
if c.truth(B(c.cmp(v_voltage_142.get(),c.get(v_voltages_143.get(),D(0.0))?)<=0.0)){return Ok(D(0.0));}
{let v_index_146=Cell::new(U);store(&v_index_146,D(0.0));'v_loop_145: while c.truth(B(c.cmp(v_index_146.get(),D(c.num(c.get(v_voltages_143.get(),S("length"))?)-c.num(D(1.0))))<0.0)){c.step()?;'v_loop_145_next: {{
let v_low_147=Cell::new(U);
let v_high_148=Cell::new(U);
let v_fraction_149=Cell::new(U);
store(&v_low_147,c.get(v_voltages_143.get(),v_index_146.get())?);
store(&v_high_148,c.get(v_voltages_143.get(),c.add(v_index_146.get(),D(1.0)))?);
if c.truth({let left=B(c.cmp(v_voltage_142.get(),v_low_147.get())<0.0);if !c.truth(left){B(c.cmp(v_voltage_142.get(),v_high_148.get())>0.0)}else{left}}){break 'v_loop_145_next;}
store(&v_fraction_149,D(c.num(D(c.num(v_voltage_142.get())-c.num(v_low_147.get())))/c.num(D(c.num(v_high_148.get())-c.num(v_low_147.get())))));
return Ok(c.method(c.global("Math"),S("round"),&[c.add(c.get(v_percentages_144.get(),v_index_146.get())?,D(c.num(D(c.num(c.get(v_percentages_144.get(),c.add(v_index_146.get(),D(1.0)))?)-c.num(c.get(v_percentages_144.get(),v_index_146.get())?)))*c.num(v_fraction_149.get())))])?);
}}let _={let old=v_index_146.get();let new=c.add(old,D(1.0));store(&v_index_146,new);new};}}
return Ok(D(0.0));
}
Ok(U)
}
// u16le @ 545
fn v_u16le_150(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_payload_151=Cell::new(U);
store(&v_payload_151,arg(args,0));
{

return Ok({if c.truth(B(c.cmp(c.get(v_payload_151.get(),S("length"))?,D(2.0))<0.0)){Null}else{D((c.int(c.get(v_payload_151.get(),D(0.0))?)|c.int(D((c.int(c.get(v_payload_151.get(),D(1.0))?)<<(c.int(D(8.0))&31))as f64)))as f64)}});
}
Ok(U)
}
// i16le @ 548
fn v_i16le_152(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_payload_153=Cell::new(U);
let v_offset_154=Cell::new(U);
store(&v_payload_153,arg(args,0));
store(&v_offset_154,arg(args,1));
{
let v_n_155=Cell::new(U);
store(&v_n_155,D((c.int(c.get(v_payload_153.get(),v_offset_154.get())?)|c.int(D((c.int(c.get(v_payload_153.get(),c.add(v_offset_154.get(),D(1.0)))?)<<(c.int(D(8.0))&31))as f64)))as f64));
return Ok({if c.truth(B(c.cmp(v_n_155.get(),D(32768.0))<0.0)){v_n_155.get()}else{D(c.num(v_n_155.get())-c.num(D(65536.0)))}});
}
Ok(U)
}
// u32le @ 552
fn v_u32le_156(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_payload_157=Cell::new(U);
store(&v_payload_157,arg(args,0));
{

if c.truth(B(c.cmp(c.get(v_payload_157.get(),S("length"))?,D(4.0))<0.0)){return Ok(Null);}
return Ok(D(((c.int(D((c.int(D((c.int(D((c.int(c.get(v_payload_157.get(),D(0.0))?)|c.int(D((c.int(c.get(v_payload_157.get(),D(1.0))?)<<(c.int(D(8.0))&31))as f64)))as f64))|c.int(D((c.int(c.get(v_payload_157.get(),D(2.0))?)<<(c.int(D(16.0))&31))as f64)))as f64))|c.int(D((c.int(c.get(v_payload_157.get(),D(3.0))?)<<(c.int(D(24.0))&31))as f64)))as f64))as u32)>>(c.int(D(0.0))&31))as f64));
}
Ok(U)
}
// decodeAscii @ 557
fn v_decodeAscii_158(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_payload_159=Cell::new(U);
let v_length_160=Cell::new(U);
store(&v_payload_159,arg(args,0));
store(&v_length_160,arg(args,1));
{

if c.truth(B(c.cmp(v_length_160.get(),D(0.0))<=0.0)){return Ok(S(""));}
return Ok(c.method(c.method(c.new_(c.global("TextDecoder"),&[S("ascii")])?,S("decode"),&[c.method(v_payload_159.get(),S("subarray"),&[D(0.0),c.method(c.global("Math"),S("min"),&[v_length_160.get(),c.get(v_payload_159.get(),S("length"))?])?])?])?,S("replace"),&[c.pattern("[\\0 ]+$",""),S("")])?);
}
Ok(U)
}
