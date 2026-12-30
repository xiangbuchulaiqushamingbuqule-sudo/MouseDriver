// Native Rust port of @openmouse/protocol 0.92.0. AGPL-3.0-or-later. See tools/translate.mjs.
// glorious-model-i/index.js
use crate::*;
pub(super) fn init(c:&Ctx)->R{
let this=U;
c.define("m_glorious_model_i_index","assertProfile",c.func(v_assertProfile_1,false,None,&[]));
c.define("m_glorious_model_i_index","assertByte",c.func(v_assertByte_3,false,None,&[]));
c.define("m_glorious_model_i_index","assertRgb",c.func(v_assertRgb_8,false,None,&[]));
c.define("m_glorious_model_i_index","encodeGloriousModelICommand",c.func(v_encodeGloriousModelICommand_10,false,None,&[]));
c.define("m_glorious_model_i_index","encodeGloriousModelIActiveProfileRequest",c.func(v_encodeGloriousModelIActiveProfileRequest_19,false,None,&[]));
c.define("m_glorious_model_i_index","encodeGloriousModelIProfileRead",c.func(v_encodeGloriousModelIProfileRead_20,false,None,&[]));
c.define("m_glorious_model_i_index","encodeGloriousModelIActivateProfile",c.func(v_encodeGloriousModelIActivateProfile_22,false,None,&[]));
c.define("m_glorious_model_i_index","gloriousModelIPollingWire",c.func(v_gloriousModelIPollingWire_24,false,None,&[]));
c.define("m_glorious_model_i_index","gloriousModelIPollingHz",c.func(v_gloriousModelIPollingHz_30,false,None,&[]));
c.define("m_glorious_model_i_index","effectiveColorCount",c.func(v_effectiveColorCount_36,false,None,&[]));
c.define("m_glorious_model_i_index","validateLighting",c.func(v_validateLighting_39,false,None,&[]));
c.define("m_glorious_model_i_index","encodeGloriousModelILighting",c.func(v_encodeGloriousModelILighting_41,false,None,&[]));
c.define("m_glorious_model_i_index","gloriousModelILightingStorage",c.func(v_gloriousModelILightingStorage_48,false,None,&[]));
c.define("m_glorious_model_i_index","readRgb",c.func(v_readRgb_54,false,None,&[]));
c.define("m_glorious_model_i_index","readU16",c.func(v_readU16_57,false,None,&[]));
c.define("m_glorious_model_i_index","decodeLighting",c.func(v_decodeLighting_60,false,None,&[]));
c.define("m_glorious_model_i_index","gloriousModelICheckReply",c.func(v_gloriousModelICheckReply_67,false,None,&[]));
c.define("m_glorious_model_i_index","gloriousModelIIsBusy",c.func(v_gloriousModelIIsBusy_70,false,None,&[]));
c.define("m_glorious_model_i_index","gloriousModelIIsBlankProfile",c.func(v_gloriousModelIIsBlankProfile_72,false,None,&[]));
c.define("m_glorious_model_i_index","decodeGloriousModelIActiveProfile",c.func(v_decodeGloriousModelIActiveProfile_74,false,None,&[]));
c.define("m_glorious_model_i_index","decodeGloriousModelIProfile",c.func(v_decodeGloriousModelIProfile_77,false,None,&[]));
c.define("m_glorious_model_i_index","validatePerformance",c.func(v_validatePerformance_104,false,None,&[]));
c.define("m_glorious_model_i_index","gloriousModelIPerformanceOf",c.func(v_gloriousModelIPerformanceOf_111,false,None,&[]));
c.define("m_glorious_model_i_index","gloriousModelIWithPerformance",c.func(v_gloriousModelIWithPerformance_117,false,None,&[]));
c.define("m_glorious_model_i_index","encodeGloriousModelIPerformance",c.func(v_encodeGloriousModelIPerformance_125,false,None,&[]));
c.define("m_glorious_model_i_index","gloriousModelIBodyDifferences",c.func(v_gloriousModelIBodyDifferences_133,false,None,&[]));
c.define("m_glorious_model_i_index","GLORIOUS_MODEL_I_VENDOR_ID",D(8916.0));
c.define("m_glorious_model_i_index","GLORIOUS_MODEL_I_PRODUCT_ID",D(5379.0));
c.define("m_glorious_model_i_index","GLORIOUS_MODEL_I_USAGE_PAGE",D(65281.0));
c.define("m_glorious_model_i_index","GLORIOUS_MODEL_I_USAGE",D(2.0));
c.define("m_glorious_model_i_index","GLORIOUS_MODEL_I_COMMAND_REPORT_ID",D(161.0));
c.define("m_glorious_model_i_index","GLORIOUS_MODEL_I_COMMAND_LENGTH",D(64.0));
c.define("m_glorious_model_i_index","GLORIOUS_MODEL_I_BULK_REPORT_ID",D(160.0));
c.define("m_glorious_model_i_index","GLORIOUS_MODEL_I_BULK_LENGTH",D(1041.0));
c.define("m_glorious_model_i_index","GLORIOUS_MODEL_I_STATUS_OK",D(1.0));
c.define("m_glorious_model_i_index","GLORIOUS_MODEL_I_STATUS_BUSY",c.list(&[D(3.0),D(4.0)]));
c.define("m_glorious_model_i_index","GLORIOUS_MODEL_I_PROFILE_COUNT",D(3.0));
c.define("m_glorious_model_i_index","GLORIOUS_MODEL_I_MAX_DPI_STAGES",D(6.0));
c.define("m_glorious_model_i_index","GLORIOUS_MODEL_I_DPI_STORED_MIN",D(50.0));
c.define("m_glorious_model_i_index","GLORIOUS_MODEL_I_DPI_MIN",D(100.0));
c.define("m_glorious_model_i_index","GLORIOUS_MODEL_I_DPI_MAX",D(19000.0));
c.define("m_glorious_model_i_index","GLORIOUS_MODEL_I_DPI_STEP",D(50.0));
c.define("m_glorious_model_i_index","GLORIOUS_MODEL_I_POLLING_RATES",c.list(&[c.list(&[D(125.0),D(8.0)]),c.list(&[D(250.0),D(4.0)]),c.list(&[D(500.0),D(2.0)]),c.list(&[D(1000.0),D(1.0)])]));
c.define("m_glorious_model_i_index","GLORIOUS_MODEL_I_DEBOUNCE_MS",c.list(&[D(0.0),D(2.0),D(4.0),D(6.0),D(8.0),D(10.0),D(12.0),D(14.0),D(16.0)]));
c.define("m_glorious_model_i_index","GLORIOUS_MODEL_I_LOD_MM",c.list(&[D(1.0),D(2.0)]));
c.define("m_glorious_model_i_index","GROUP_PROFILE",D(11.0));
c.define("m_glorious_model_i_index","GROUP_LIGHTING",D(12.0));
c.define("m_glorious_model_i_index","GROUP_PERFORMANCE",D(13.0));
c.define("m_glorious_model_i_index","PROFILE_OP_ACTIVATE",D(4.0));
c.define("m_glorious_model_i_index","PROFILE_OP_ACTIVE",D(3.0));
c.define("m_glorious_model_i_index","PROFILE_OP_READ",D(7.0));
c.define("m_glorious_model_i_index","PERFORMANCE_OP_COMBINED",D(31.0));
c.define("m_glorious_model_i_index","GLORIOUS_MODEL_I_BODY_START",D(16.0));
c.define("m_glorious_model_i_index","OFFSET_PROFILE",D(16.0));
c.define("m_glorious_model_i_index","GLORIOUS_MODEL_I_OFFSET_POLLING",D(17.0));
c.define("m_glorious_model_i_index","GLORIOUS_MODEL_I_OFFSET_DEBOUNCE",D(18.0));
c.define("m_glorious_model_i_index","GLORIOUS_MODEL_I_OFFSET_ANGLE",D(19.0));
c.define("m_glorious_model_i_index","GLORIOUS_MODEL_I_OFFSET_LOD",D(20.0));
c.define("m_glorious_model_i_index","OFFSET_STAGE_COUNT",D(21.0));
c.define("m_glorious_model_i_index","OFFSET_ACTIVE_STAGE",D(22.0));
c.define("m_glorious_model_i_index","OFFSET_DPI_PAIRS",D(23.0));
c.define("m_glorious_model_i_index","OFFSET_STAGE_COLORS",D(48.0));
c.define("m_glorious_model_i_index","GLORIOUS_MODEL_I_OFFSET_DEBOUNCE_ECHO",D(69.0));
c.define("m_glorious_model_i_index","GLORIOUS_MODEL_I_OFFSET_LIGHTING",D(147.0));
c.define("m_glorious_model_i_index","GLORIOUS_MODEL_I_LIGHTING_LENGTH",D(45.0));
c.define("m_glorious_model_i_index","GLORIOUS_MODEL_I_LIGHTING_COLOR_SLOTS",D(13.0));
c.define("m_glorious_model_i_index","GLORIOUS_MODEL_I_OFFSET_LIGHTING_COLOR_COUNT",D(191.0));
c.define("m_glorious_model_i_index","GLORIOUS_MODEL_I_EFFECT_OFF",D(0.0));
c.define("m_glorious_model_i_index","GLORIOUS_MODEL_I_EFFECT_SINGLE_COLOR",D(1.0));
c.define("m_glorious_model_i_index","GLORIOUS_MODEL_I_EFFECT_WAVE",D(2.0));
c.define("m_glorious_model_i_index","GLORIOUS_MODEL_I_EFFECT_BREATHING_SINGLE",D(4.0));
c.define("m_glorious_model_i_index","GLORIOUS_MODEL_I_EFFECT_BREATHING_RGB",D(6.0));
c.define("m_glorious_model_i_index","GLORIOUS_MODEL_I_EFFECT_GLORIOUS",D(16.0));
c.define("m_glorious_model_i_index","GLORIOUS_MODEL_I_EFFECT_TAIL",D(17.0));
c.define("m_glorious_model_i_index","GLORIOUS_MODEL_I_EFFECT_RAVE",D(19.0));
c.define("m_glorious_model_i_index","GLORIOUS_MODEL_I_EFFECT_SEAMLESS_BREATHING",D(21.0));
c.define("m_glorious_model_i_index","GLORIOUS_MODEL_I_EFFECTS",c.new_(c.global("Map"),&[c.list(&[c.list(&[c.load("m_glorious_model_i_index",super::m_glorious_model_i_index::init,"GLORIOUS_MODEL_I_EFFECT_OFF")?,S("LEDs off")]),c.list(&[c.load("m_glorious_model_i_index",super::m_glorious_model_i_index::init,"GLORIOUS_MODEL_I_EFFECT_GLORIOUS")?,S("Glorious")]),c.list(&[c.load("m_glorious_model_i_index",super::m_glorious_model_i_index::init,"GLORIOUS_MODEL_I_EFFECT_SEAMLESS_BREATHING")?,S("Seamless breathing")]),c.list(&[c.load("m_glorious_model_i_index",super::m_glorious_model_i_index::init,"GLORIOUS_MODEL_I_EFFECT_BREATHING_RGB")?,S("Breathing RGB")]),c.list(&[c.load("m_glorious_model_i_index",super::m_glorious_model_i_index::init,"GLORIOUS_MODEL_I_EFFECT_SINGLE_COLOR")?,S("Single color")]),c.list(&[c.load("m_glorious_model_i_index",super::m_glorious_model_i_index::init,"GLORIOUS_MODEL_I_EFFECT_BREATHING_SINGLE")?,S("Breathing single color")]),c.list(&[c.load("m_glorious_model_i_index",super::m_glorious_model_i_index::init,"GLORIOUS_MODEL_I_EFFECT_TAIL")?,S("Tail")]),c.list(&[c.load("m_glorious_model_i_index",super::m_glorious_model_i_index::init,"GLORIOUS_MODEL_I_EFFECT_RAVE")?,S("Rave")]),c.list(&[c.load("m_glorious_model_i_index",super::m_glorious_model_i_index::init,"GLORIOUS_MODEL_I_EFFECT_WAVE")?,S("Wave")])])])?);
c.define("m_glorious_model_i_index","GloriousModelIProtocolError",{let class=c.class("GloriousModelIProtocolError",c.global("Error"),U,c.func(v_GloriousModelIProtocolError_constructor_140,false,None,&[]),&[]);class});
c.define("m_glorious_model_i_index","GLORIOUS_MODEL_I_PERFORMANCE_REGION",c.list(&[c.load("m_glorious_model_i_index",super::m_glorious_model_i_index::init,"GLORIOUS_MODEL_I_OFFSET_POLLING")?,D(81.0)]));
c.define("m_glorious_model_i_index","GLORIOUS_MODEL_I_LIGHTING_REGION",c.list(&[c.load("m_glorious_model_i_index",super::m_glorious_model_i_index::init,"GLORIOUS_MODEL_I_OFFSET_LIGHTING")?,c.add(c.load("m_glorious_model_i_index",super::m_glorious_model_i_index::init,"GLORIOUS_MODEL_I_OFFSET_LIGHTING")?,c.load("m_glorious_model_i_index",super::m_glorious_model_i_index::init,"GLORIOUS_MODEL_I_LIGHTING_LENGTH")?)]));
Ok(U)
}
// assertProfile @ 137
fn v_assertProfile_1(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_profile_2=Cell::new(U);
store(&v_profile_2,arg(args,0));
{

if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_profile_2.get()])?));if !c.truth(left){B(c.cmp(v_profile_2.get(),D(1.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_profile_2.get(),c.load("m_glorious_model_i_index",super::m_glorious_model_i_index::init,"GLORIOUS_MODEL_I_PROFILE_COUNT")?)>0.0)}else{left}}){{

return Err(c.new_(c.global("RangeError"),&[c.concat(&[S("Model I profile must be 1-"),c.load("m_glorious_model_i_index",super::m_glorious_model_i_index::init,"GLORIOUS_MODEL_I_PROFILE_COUNT")?,S(", got "),v_profile_2.get(),S(".")])])?);
}}
}
Ok(U)
}
// assertByte @ 142
fn v_assertByte_3(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_name_4=Cell::new(U);
let v_value_5=Cell::new(U);
let v_max_6=Cell::new(U);
store(&v_name_4,arg(args,0));
store(&v_value_5,arg(args,1));
let v_v_7=arg(args,2);store(&v_max_6,if v_v_7.undef(){D(255.0)}else{v_v_7});
{

if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_value_5.get()])?));if !c.truth(left){B(c.cmp(v_value_5.get(),D(0.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_value_5.get(),v_max_6.get())>0.0)}else{left}}){{

return Err(c.new_(c.global("RangeError"),&[c.concat(&[S("Model I "),v_name_4.get(),S(" must be an integer 0-"),v_max_6.get(),S(", got "),v_value_5.get(),S(".")])])?);
}}
}
Ok(U)
}
// assertRgb @ 147
fn v_assertRgb_8(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_color_9=Cell::new(U);
store(&v_color_9,arg(args,0));
{

let _=c.call(c.load("m_glorious_model_i_index",super::m_glorious_model_i_index::init,"assertByte")?,U,&[S("red"),c.get(v_color_9.get(),S("r"))?])?;
let _=c.call(c.load("m_glorious_model_i_index",super::m_glorious_model_i_index::init,"assertByte")?,U,&[S("green"),c.get(v_color_9.get(),S("g"))?])?;
let _=c.call(c.load("m_glorious_model_i_index",super::m_glorious_model_i_index::init,"assertByte")?,U,&[S("blue"),c.get(v_color_9.get(),S("b"))?])?;
}
Ok(U)
}
// encodeGloriousModelICommand @ 153
fn v_encodeGloriousModelICommand_10(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_group_11=Cell::new(U);
let v_operation_12=Cell::new(U);
let v_profile_13=Cell::new(U);
let v_value_14=Cell::new(U);
store(&v_group_11,arg(args,0));
let v_v_15=arg(args,1);store(&v_operation_12,if v_v_15.undef(){D(0.0)}else{v_v_15});
let v_v_16=arg(args,2);store(&v_profile_13,if v_v_16.undef(){D(0.0)}else{v_v_16});
let v_v_17=arg(args,3);store(&v_value_14,if v_v_17.undef(){D(0.0)}else{v_v_17});
{
let v_frame_18=Cell::new(U);
let _=c.call(c.load("m_glorious_model_i_index",super::m_glorious_model_i_index::init,"assertByte")?,U,&[S("command group"),v_group_11.get()])?;
let _=c.call(c.load("m_glorious_model_i_index",super::m_glorious_model_i_index::init,"assertByte")?,U,&[S("command operation"),v_operation_12.get()])?;
let _=c.call(c.load("m_glorious_model_i_index",super::m_glorious_model_i_index::init,"assertByte")?,U,&[S("profile byte"),v_profile_13.get()])?;
let _=c.call(c.load("m_glorious_model_i_index",super::m_glorious_model_i_index::init,"assertByte")?,U,&[S("value byte"),v_value_14.get()])?;
store(&v_frame_18,c.new_(c.global("Uint8Array"),&[c.load("m_glorious_model_i_index",super::m_glorious_model_i_index::init,"GLORIOUS_MODEL_I_COMMAND_LENGTH")?])?);
let _={let obj=v_frame_18.get();let key=D(0.0);c.set(obj,key,c.load("m_glorious_model_i_index",super::m_glorious_model_i_index::init,"GLORIOUS_MODEL_I_COMMAND_REPORT_ID")?)?};
let _={let obj=v_frame_18.get();let key=D(1.0);c.set(obj,key,v_group_11.get())?};
let _={let obj=v_frame_18.get();let key=D(2.0);c.set(obj,key,v_operation_12.get())?};
let _={let obj=v_frame_18.get();let key=D(5.0);c.set(obj,key,v_profile_13.get())?};
let _={let obj=v_frame_18.get();let key=D(6.0);c.set(obj,key,v_value_14.get())?};
return Ok(v_frame_18.get());
}
Ok(U)
}
// encodeGloriousModelIActiveProfileRequest @ 166
fn v_encodeGloriousModelIActiveProfileRequest_19(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.call(c.load("m_glorious_model_i_index",super::m_glorious_model_i_index::init,"encodeGloriousModelICommand")?,U,&[c.load("m_glorious_model_i_index",super::m_glorious_model_i_index::init,"GROUP_PROFILE")?,c.load("m_glorious_model_i_index",super::m_glorious_model_i_index::init,"PROFILE_OP_ACTIVE")?])?);
}
Ok(U)
}
// encodeGloriousModelIProfileRead @ 169
fn v_encodeGloriousModelIProfileRead_20(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_profile_21=Cell::new(U);
store(&v_profile_21,arg(args,0));
{

let _=c.call(c.load("m_glorious_model_i_index",super::m_glorious_model_i_index::init,"assertProfile")?,U,&[v_profile_21.get()])?;
return Ok(c.call(c.load("m_glorious_model_i_index",super::m_glorious_model_i_index::init,"encodeGloriousModelICommand")?,U,&[c.load("m_glorious_model_i_index",super::m_glorious_model_i_index::init,"GROUP_PROFILE")?,c.load("m_glorious_model_i_index",super::m_glorious_model_i_index::init,"PROFILE_OP_READ")?,v_profile_21.get()])?);
}
Ok(U)
}
// encodeGloriousModelIActivateProfile @ 174
fn v_encodeGloriousModelIActivateProfile_22(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_profile_23=Cell::new(U);
store(&v_profile_23,arg(args,0));
{

let _=c.call(c.load("m_glorious_model_i_index",super::m_glorious_model_i_index::init,"assertProfile")?,U,&[v_profile_23.get()])?;
return Ok(c.call(c.load("m_glorious_model_i_index",super::m_glorious_model_i_index::init,"encodeGloriousModelICommand")?,U,&[c.load("m_glorious_model_i_index",super::m_glorious_model_i_index::init,"GROUP_PROFILE")?,c.load("m_glorious_model_i_index",super::m_glorious_model_i_index::init,"PROFILE_OP_ACTIVATE")?,v_profile_23.get()])?);
}
Ok(U)
}
// callback @ 179
fn v_callback_27(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_hertz_25=caps[0];
let v_rate_28=Cell::new(U);
let v_v_29=arg(args,0);store(&v_rate_28,c.get(v_v_29,D(0.0))?);
Ok(B(c.eq(v_rate_28.get(),c.val(v_hertz_25))))
}
// gloriousModelIPollingWire @ 178
fn v_gloriousModelIPollingWire_24(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_hertz_25=c.slot(U);
c.assign(v_hertz_25,arg(args,0));
{
let v_entry_26=Cell::new(U);
store(&v_entry_26,c.method(c.load("m_glorious_model_i_index",super::m_glorious_model_i_index::init,"GLORIOUS_MODEL_I_POLLING_RATES")?,S("find"),&[c.func(v_callback_27,false,Some(this),&[v_hertz_25])])?);
if c.truth(B(!c.truth(v_entry_26.get()))){return Err(c.new_(c.global("RangeError"),&[c.concat(&[S("Model I polling rate must be 125, 250, 500 or 1000 Hz, got "),c.val(v_hertz_25),S(".")])])?);}
return Ok(c.get(v_entry_26.get(),D(1.0))?);
}
Ok(U)
}
// callback @ 185
fn v_callback_33(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_wire_31=caps[0];
let v_value_34=Cell::new(U);
let v_v_35=arg(args,0);store(&v_value_34,c.get(v_v_35,D(1.0))?);
Ok(B(c.eq(v_value_34.get(),c.val(v_wire_31))))
}
// gloriousModelIPollingHz @ 184
fn v_gloriousModelIPollingHz_30(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_wire_31=c.slot(U);
c.assign(v_wire_31,arg(args,0));
{

return Ok({let left='v_opt_32: {c.get({let optional=c.method(c.load("m_glorious_model_i_index",super::m_glorious_model_i_index::init,"GLORIOUS_MODEL_I_POLLING_RATES")?,S("find"),&[c.func(v_callback_33,false,Some(this),&[v_wire_31])])?;if optional.nil(){break 'v_opt_32 U;}optional},D(0.0))?};if left.nil(){Null}else{left}});
}
Ok(U)
}
// effectiveColorCount @ 187
fn v_effectiveColorCount_36(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_effect_37=Cell::new(U);
let v_count_38=Cell::new(U);
store(&v_effect_37,arg(args,0));
store(&v_count_38,arg(args,1));
{

if c.truth(B(c.eq(v_effect_37.get(),c.load("m_glorious_model_i_index",super::m_glorious_model_i_index::init,"GLORIOUS_MODEL_I_EFFECT_GLORIOUS")?))){return Ok(c.method(c.global("Math"),S("max"),&[D(1.0),c.method(c.global("Math"),S("min"),&[D(7.0),v_count_38.get()])?])?);}
if c.truth(B(c.eq(v_effect_37.get(),c.load("m_glorious_model_i_index",super::m_glorious_model_i_index::init,"GLORIOUS_MODEL_I_EFFECT_RAVE")?))){return Ok(c.method(c.global("Math"),S("max"),&[D(1.0),c.method(c.global("Math"),S("min"),&[D(2.0),v_count_38.get()])?])?);}
return Ok(v_count_38.get());
}
Ok(U)
}
// validateLighting @ 195
fn v_validateLighting_39(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_lighting_40=Cell::new(U);
store(&v_lighting_40,arg(args,0));
{

if c.truth(B(!c.truth(c.method(c.load("m_glorious_model_i_index",super::m_glorious_model_i_index::init,"GLORIOUS_MODEL_I_EFFECTS")?,S("has"),&[c.get(v_lighting_40.get(),S("effect"))?])?))){return Err(c.new_(c.global("RangeError"),&[c.concat(&[S("Unknown Model I lighting effect "),c.get(v_lighting_40.get(),S("effect"))?,S(".")])])?);}
if c.truth(B(!c.eq(c.get(c.get(v_lighting_40.get(),S("colors"))?,S("length"))?,c.load("m_glorious_model_i_index",super::m_glorious_model_i_index::init,"GLORIOUS_MODEL_I_LIGHTING_COLOR_SLOTS")?))){{

return Err(c.new_(c.global("RangeError"),&[c.concat(&[S("Model I lighting needs "),c.load("m_glorious_model_i_index",super::m_glorious_model_i_index::init,"GLORIOUS_MODEL_I_LIGHTING_COLOR_SLOTS")?,S(" colour slots.")])])?);
}}
let _=c.method(c.get(v_lighting_40.get(),S("colors"))?,S("forEach"),&[c.load("m_glorious_model_i_index",super::m_glorious_model_i_index::init,"assertRgb")?])?;
let _=c.call(c.load("m_glorious_model_i_index",super::m_glorious_model_i_index::init,"assertByte")?,U,&[S("brightness"),c.get(v_lighting_40.get(),S("brightness"))?,D(100.0)])?;
let _=c.call(c.load("m_glorious_model_i_index",super::m_glorious_model_i_index::init,"assertByte")?,U,&[S("speed"),c.get(v_lighting_40.get(),S("speed"))?,D(100.0)])?;
let _=c.call(c.load("m_glorious_model_i_index",super::m_glorious_model_i_index::init,"assertByte")?,U,&[S("sleep"),c.get(v_lighting_40.get(),S("sleepMinutes"))?])?;
let _=c.call(c.load("m_glorious_model_i_index",super::m_glorious_model_i_index::init,"assertByte")?,U,&[S("colour count"),c.get(v_lighting_40.get(),S("colorCount"))?,c.load("m_glorious_model_i_index",super::m_glorious_model_i_index::init,"GLORIOUS_MODEL_I_LIGHTING_COLOR_SLOTS")?])?;
}
Ok(U)
}
// callback @ 213
fn v_callback_45(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_frame_44=caps[0];
let v_color_46=Cell::new(U);
let v_index_47=Cell::new(U);
store(&v_color_46,arg(args,0));
store(&v_index_47,arg(args,1));
Ok(c.method(c.val(v_frame_44),S("set"),&[c.list(&[c.get(v_color_46.get(),S("r"))?,c.get(v_color_46.get(),S("g"))?,c.get(v_color_46.get(),S("b"))?]),c.add(D(17.0),D(c.num(v_index_47.get())*c.num(D(3.0))))])?)
}
// encodeGloriousModelILighting @ 208
fn v_encodeGloriousModelILighting_41(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_profile_42=Cell::new(U);
let v_lighting_43=Cell::new(U);
store(&v_profile_42,arg(args,0));
store(&v_lighting_43,arg(args,1));
{
let v_frame_44=c.slot(U);
let _=c.call(c.load("m_glorious_model_i_index",super::m_glorious_model_i_index::init,"assertProfile")?,U,&[v_profile_42.get()])?;
let _=c.call(c.load("m_glorious_model_i_index",super::m_glorious_model_i_index::init,"validateLighting")?,U,&[v_lighting_43.get()])?;
c.assign(v_frame_44,c.call(c.load("m_glorious_model_i_index",super::m_glorious_model_i_index::init,"encodeGloriousModelICommand")?,U,&[c.load("m_glorious_model_i_index",super::m_glorious_model_i_index::init,"GROUP_LIGHTING")?,D(0.0),v_profile_42.get()])?);
let _={let obj=c.val(v_frame_44);let key=D(16.0);c.set(obj,key,c.get(v_lighting_43.get(),S("effect"))?)?};
let _=c.method(c.get(v_lighting_43.get(),S("colors"))?,S("forEach"),&[c.func(v_callback_45,false,Some(this),&[v_frame_44])])?;
let _={let obj=c.val(v_frame_44);let key=D(56.0);c.set(obj,key,c.get(v_lighting_43.get(),S("brightness"))?)?};
let _={let obj=c.val(v_frame_44);let key=D(58.0);c.set(obj,key,c.get(v_lighting_43.get(),S("speed"))?)?};
let _={let obj=c.val(v_frame_44);let key=D(59.0);c.set(obj,key,c.get(v_lighting_43.get(),S("sleepMinutes"))?)?};
let _={let obj=c.val(v_frame_44);let key=D(60.0);c.set(obj,key,c.call(c.load("m_glorious_model_i_index",super::m_glorious_model_i_index::init,"effectiveColorCount")?,U,&[c.get(v_lighting_43.get(),S("effect"))?,c.get(v_lighting_43.get(),S("colorCount"))?])?)?};
return Ok(c.val(v_frame_44));
}
Ok(U)
}
// callback @ 229
fn v_callback_51(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_block_50=caps[0];
let v_color_52=Cell::new(U);
let v_index_53=Cell::new(U);
store(&v_color_52,arg(args,0));
store(&v_index_53,arg(args,1));
Ok(c.method(c.val(v_block_50),S("set"),&[c.list(&[c.get(v_color_52.get(),S("r"))?,c.get(v_color_52.get(),S("g"))?,c.get(v_color_52.get(),S("b"))?]),c.add(D(1.0),D(c.num(v_index_53.get())*c.num(D(3.0))))])?)
}
// gloriousModelILightingStorage @ 225
fn v_gloriousModelILightingStorage_48(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_lighting_49=Cell::new(U);
store(&v_lighting_49,arg(args,0));
{
let v_block_50=c.slot(U);
let _=c.call(c.load("m_glorious_model_i_index",super::m_glorious_model_i_index::init,"validateLighting")?,U,&[v_lighting_49.get()])?;
c.assign(v_block_50,c.new_(c.global("Uint8Array"),&[c.load("m_glorious_model_i_index",super::m_glorious_model_i_index::init,"GLORIOUS_MODEL_I_LIGHTING_LENGTH")?])?);
let _={let obj=c.val(v_block_50);let key=D(0.0);c.set(obj,key,c.get(v_lighting_49.get(),S("effect"))?)?};
let _=c.method(c.get(v_lighting_49.get(),S("colors"))?,S("forEach"),&[c.func(v_callback_51,false,Some(this),&[v_block_50])])?;
let _={let obj=c.val(v_block_50);let key=D(40.0);c.set(obj,key,c.get(v_lighting_49.get(),S("brightness"))?)?};
let _={let obj=c.val(v_block_50);let key=D(42.0);c.set(obj,key,c.get(v_lighting_49.get(),S("speed"))?)?};
let _={let obj=c.val(v_block_50);let key=D(43.0);c.set(obj,key,c.get(v_lighting_49.get(),S("sleepMinutes"))?)?};
let _={let obj=c.val(v_block_50);let key=D(44.0);c.set(obj,key,c.call(c.load("m_glorious_model_i_index",super::m_glorious_model_i_index::init,"effectiveColorCount")?,U,&[c.get(v_lighting_49.get(),S("effect"))?,c.get(v_lighting_49.get(),S("colorCount"))?])?)?};
return Ok(c.val(v_block_50));
}
Ok(U)
}
// readRgb @ 236
fn v_readRgb_54(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_bytes_55=Cell::new(U);
let v_offset_56=Cell::new(U);
store(&v_bytes_55,arg(args,0));
store(&v_offset_56,arg(args,1));
{

return Ok(c.obj(&[(S("r"),c.get(v_bytes_55.get(),v_offset_56.get())?),
(S("g"),c.get(v_bytes_55.get(),c.add(v_offset_56.get(),D(1.0)))?),
(S("b"),c.get(v_bytes_55.get(),c.add(v_offset_56.get(),D(2.0)))?)]));
}
Ok(U)
}
// readU16 @ 239
fn v_readU16_57(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_bytes_58=Cell::new(U);
let v_offset_59=Cell::new(U);
store(&v_bytes_58,arg(args,0));
store(&v_offset_59,arg(args,1));
{

return Ok(D((c.int(c.get(v_bytes_58.get(),v_offset_59.get())?)|c.int(D((c.int(c.get(v_bytes_58.get(),c.add(v_offset_59.get(),D(1.0)))?)<<(c.int(D(8.0))&31))as f64)))as f64));
}
Ok(U)
}
// callback @ 246
fn v_callback_64(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_block_62=caps[0];
let v___65=Cell::new(U);
let v_index_66=Cell::new(U);
store(&v___65,arg(args,0));
store(&v_index_66,arg(args,1));
Ok(c.call(c.load("m_glorious_model_i_index",super::m_glorious_model_i_index::init,"readRgb")?,U,&[c.val(v_block_62),c.add(D(1.0),D(c.num(v_index_66.get())*c.num(D(3.0))))])?)
}
// decodeLighting @ 242
fn v_decodeLighting_60(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_report_61=Cell::new(U);
store(&v_report_61,arg(args,0));
{
let v_block_62=c.slot(U);
let v_lighting_63=Cell::new(U);
c.assign(v_block_62,c.method(v_report_61.get(),S("subarray"),&[c.load("m_glorious_model_i_index",super::m_glorious_model_i_index::init,"GLORIOUS_MODEL_I_OFFSET_LIGHTING")?,c.add(c.load("m_glorious_model_i_index",super::m_glorious_model_i_index::init,"GLORIOUS_MODEL_I_OFFSET_LIGHTING")?,c.load("m_glorious_model_i_index",super::m_glorious_model_i_index::init,"GLORIOUS_MODEL_I_LIGHTING_LENGTH")?)])?);
store(&v_lighting_63,c.obj(&[(S("effect"),c.get(c.val(v_block_62),D(0.0))?),
(S("colors"),c.method(c.global("Array"),S("from"),&[c.obj(&[(S("length"),c.load("m_glorious_model_i_index",super::m_glorious_model_i_index::init,"GLORIOUS_MODEL_I_LIGHTING_COLOR_SLOTS")?)]),c.func(v_callback_64,false,Some(this),&[v_block_62])])?),
(S("brightness"),c.get(c.val(v_block_62),D(40.0))?),
(S("speed"),c.get(c.val(v_block_62),D(42.0))?),
(S("sleepMinutes"),c.get(c.val(v_block_62),D(43.0))?),
(S("colorCount"),c.get(c.val(v_block_62),D(44.0))?)]));
{let result=match (||->Result<Flow,V>{{

let _=c.call(c.load("m_glorious_model_i_index",super::m_glorious_model_i_index::init,"validateLighting")?,U,&[v_lighting_63.get()])?;
}Ok(Flow::Next)})(){Err(caught)=>(||->Result<Flow,V>{{

return Ok(Flow::Return(Null));
}Ok(Flow::Next)})(),other=>other};match result? {Flow::Next=>{},Flow::Return(v)=>{return Ok(v);},Flow::Break=>{unreachable!();},Flow::Continue=>{unreachable!();}}}
return Ok({if c.truth(B(c.eq(c.get(c.val(v_block_62),D(41.0))?,D(0.0)))){v_lighting_63.get()}else{Null}});
}
Ok(U)
}
// gloriousModelICheckReply @ 265
fn v_gloriousModelICheckReply_67(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_bytes_68=Cell::new(U);
let v_length_69=Cell::new(U);
store(&v_bytes_68,arg(args,0));
store(&v_length_69,arg(args,1));
{

if c.truth(B(c.cmp(c.get(v_bytes_68.get(),S("length"))?,v_length_69.get())<0.0)){{

return Err(c.new_(c.load("m_glorious_model_i_index",super::m_glorious_model_i_index::init,"GloriousModelIProtocolError")?,&[c.concat(&[S("Model I reply is "),c.get(v_bytes_68.get(),S("length"))?,S(" bytes, expected "),v_length_69.get(),S(".")])])?);
}}
if c.truth({let left=B(!c.eq(c.get(v_bytes_68.get(),D(0.0))?,c.load("m_glorious_model_i_index",super::m_glorious_model_i_index::init,"GLORIOUS_MODEL_I_BULK_REPORT_ID")?));if c.truth(left){B(!c.eq(c.get(v_bytes_68.get(),D(0.0))?,c.load("m_glorious_model_i_index",super::m_glorious_model_i_index::init,"GLORIOUS_MODEL_I_COMMAND_REPORT_ID")?))}else{left}}){{

return Err(c.new_(c.load("m_glorious_model_i_index",super::m_glorious_model_i_index::init,"GloriousModelIProtocolError")?,&[c.concat(&[S("Model I reply starts with 0x"),c.method(c.get(v_bytes_68.get(),D(0.0))?,S("toString"),&[D(16.0)])?,S(", not 0xa0/0xa1.")])])?);
}}
if c.truth(B(!c.eq(c.get(v_bytes_68.get(),D(1.0))?,c.load("m_glorious_model_i_index",super::m_glorious_model_i_index::init,"GLORIOUS_MODEL_I_STATUS_OK")?))){{

return Err(c.new_(c.load("m_glorious_model_i_index",super::m_glorious_model_i_index::init,"GloriousModelIProtocolError")?,&[c.concat(&[S("The Model I did not acknowledge the request (status 0x"),c.method(c.get(v_bytes_68.get(),D(1.0))?,S("toString"),&[D(16.0)])?,S(").")])])?);
}}
}
Ok(U)
}
// gloriousModelIIsBusy @ 276
fn v_gloriousModelIIsBusy_70(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_bytes_71=Cell::new(U);
store(&v_bytes_71,arg(args,0));
{

return Ok(c.method(c.load("m_glorious_model_i_index",super::m_glorious_model_i_index::init,"GLORIOUS_MODEL_I_STATUS_BUSY")?,S("includes"),&[{let left=c.get(v_bytes_71.get(),D(1.0))?;if left.nil(){D(-c.num(D(1.0)))}else{left}}])?);
}
Ok(U)
}
// gloriousModelIIsBlankProfile @ 290
fn v_gloriousModelIIsBlankProfile_72(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_report_73=Cell::new(U);
store(&v_report_73,arg(args,0));
{

return Ok({let left=B(c.cmp(c.get(v_report_73.get(),S("length"))?,c.load("m_glorious_model_i_index",super::m_glorious_model_i_index::init,"OFFSET_STAGE_COUNT")?)>0.0);if c.truth(left){B(c.eq(c.get(v_report_73.get(),c.load("m_glorious_model_i_index",super::m_glorious_model_i_index::init,"OFFSET_STAGE_COUNT")?)?,D(0.0)))}else{left}});
}
Ok(U)
}
// decodeGloriousModelIActiveProfile @ 294
fn v_decodeGloriousModelIActiveProfile_74(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_reply_75=Cell::new(U);
store(&v_reply_75,arg(args,0));
{
let v_profile_76=Cell::new(U);
let _=c.call(c.load("m_glorious_model_i_index",super::m_glorious_model_i_index::init,"gloriousModelICheckReply")?,U,&[v_reply_75.get(),c.load("m_glorious_model_i_index",super::m_glorious_model_i_index::init,"GLORIOUS_MODEL_I_COMMAND_LENGTH")?])?;
store(&v_profile_76,c.get(v_reply_75.get(),D(16.0))?);
if c.truth({let left=B(c.cmp(v_profile_76.get(),D(1.0))<0.0);if !c.truth(left){B(c.cmp(v_profile_76.get(),c.load("m_glorious_model_i_index",super::m_glorious_model_i_index::init,"GLORIOUS_MODEL_I_PROFILE_COUNT")?)>0.0)}else{left}}){{

return Err(c.new_(c.load("m_glorious_model_i_index",super::m_glorious_model_i_index::init,"GloriousModelIProtocolError")?,&[c.concat(&[S("The Model I reported active profile "),v_profile_76.get(),S(".")])])?);
}}
return Ok(v_profile_76.get());
}
Ok(U)
}
// callback @ 315
fn v_callback_91(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_what_92=Cell::new(U);
store(&v_what_92,arg(args,0));
Ok(c.new_(c.load("m_glorious_model_i_index",super::m_glorious_model_i_index::init,"GloriousModelIProtocolError")?,&[c.concat(&[S("The Model I's stored "),v_what_92.get(),S(" is not in a layout OpenMouse knows.")])])?)
}
// callback @ 324
fn v_callback_93(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_report_78=caps[0];
let v___94=Cell::new(U);
let v_index_95=Cell::new(U);
store(&v___94,arg(args,0));
store(&v_index_95,arg(args,1));
Ok(c.obj(&[(S("x"),c.call(c.load("m_glorious_model_i_index",super::m_glorious_model_i_index::init,"readU16")?,U,&[c.val(v_report_78),c.add(c.load("m_glorious_model_i_index",super::m_glorious_model_i_index::init,"OFFSET_DPI_PAIRS")?,D(c.num(v_index_95.get())*c.num(D(4.0))))])?),
(S("y"),c.call(c.load("m_glorious_model_i_index",super::m_glorious_model_i_index::init,"readU16")?,U,&[c.val(v_report_78),c.add(c.add(c.load("m_glorious_model_i_index",super::m_glorious_model_i_index::init,"OFFSET_DPI_PAIRS")?,D(c.num(v_index_95.get())*c.num(D(4.0)))),D(2.0))])?)]))
}
// callback @ 328
fn v_callback_96(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_report_78=caps[0];
let v_slot_97=Cell::new(U);
let v_index_98=Cell::new(U);
store(&v_slot_97,arg(args,0));
store(&v_index_98,arg(args,1));
Ok({let v_obj_99=c.obj(&[]);c.copy(v_obj_99,v_slot_97.get())?;
c.set(v_obj_99,S("color"),c.call(c.load("m_glorious_model_i_index",super::m_glorious_model_i_index::init,"readRgb")?,U,&[c.val(v_report_78),c.add(c.load("m_glorious_model_i_index",super::m_glorious_model_i_index::init,"OFFSET_STAGE_COLORS")?,D(c.num(v_index_98.get())*c.num(D(3.0))))])?)?;v_obj_99})
}
// callback @ 332
fn v_callback_100(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_value_101=Cell::new(U);
store(&v_value_101,arg(args,0));
Ok({let left=B(c.cmp(v_value_101.get(),c.load("m_glorious_model_i_index",super::m_glorious_model_i_index::init,"GLORIOUS_MODEL_I_DPI_STORED_MIN")?)>=0.0);if c.truth(left){B(c.cmp(v_value_101.get(),c.load("m_glorious_model_i_index",super::m_glorious_model_i_index::init,"GLORIOUS_MODEL_I_DPI_MAX")?)<=0.0)}else{left}})
}
// callback @ 333
fn v_callback_102(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_inRange_90=caps[0];
let v_stage_103=Cell::new(U);
store(&v_stage_103,arg(args,0));
Ok({let left=B(!c.truth(c.call(c.val(v_inRange_90),U,&[c.get(v_stage_103.get(),S("x"))?])?));if !c.truth(left){B(!c.truth(c.call(c.val(v_inRange_90),U,&[c.get(v_stage_103.get(),S("y"))?])?))}else{left}})
}
// decodeGloriousModelIProfile @ 306
fn v_decodeGloriousModelIProfile_77(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_report_78=c.slot(U);
let v_expectedProfile_79=Cell::new(U);
c.assign(v_report_78,arg(args,0));
store(&v_expectedProfile_79,arg(args,1));
{
let v_profile_80=Cell::new(U);
let v_pollingHz_81=Cell::new(U);
let v_debounceMs_82=Cell::new(U);
let v_angle_83=Cell::new(U);
let v_lod_84=Cell::new(U);
let v_count_85=Cell::new(U);
let v_active_86=Cell::new(U);
let v_reject_87=Cell::new(U);
let v_slots_88=Cell::new(U);
let v_stages_89=Cell::new(U);
let v_inRange_90=c.slot(U);
let _=c.call(c.load("m_glorious_model_i_index",super::m_glorious_model_i_index::init,"gloriousModelICheckReply")?,U,&[c.val(v_report_78),c.load("m_glorious_model_i_index",super::m_glorious_model_i_index::init,"GLORIOUS_MODEL_I_BULK_LENGTH")?])?;
store(&v_profile_80,c.get(c.val(v_report_78),c.load("m_glorious_model_i_index",super::m_glorious_model_i_index::init,"OFFSET_PROFILE")?)?);
store(&v_pollingHz_81,c.call(c.load("m_glorious_model_i_index",super::m_glorious_model_i_index::init,"gloriousModelIPollingHz")?,U,&[c.get(c.val(v_report_78),c.load("m_glorious_model_i_index",super::m_glorious_model_i_index::init,"GLORIOUS_MODEL_I_OFFSET_POLLING")?)?])?);
store(&v_debounceMs_82,c.get(c.val(v_report_78),c.load("m_glorious_model_i_index",super::m_glorious_model_i_index::init,"GLORIOUS_MODEL_I_OFFSET_DEBOUNCE")?)?);
store(&v_angle_83,c.get(c.val(v_report_78),c.load("m_glorious_model_i_index",super::m_glorious_model_i_index::init,"GLORIOUS_MODEL_I_OFFSET_ANGLE")?)?);
store(&v_lod_84,c.get(c.val(v_report_78),c.load("m_glorious_model_i_index",super::m_glorious_model_i_index::init,"GLORIOUS_MODEL_I_OFFSET_LOD")?)?);
store(&v_count_85,c.get(c.val(v_report_78),c.load("m_glorious_model_i_index",super::m_glorious_model_i_index::init,"OFFSET_STAGE_COUNT")?)?);
store(&v_active_86,c.get(c.val(v_report_78),c.load("m_glorious_model_i_index",super::m_glorious_model_i_index::init,"OFFSET_ACTIVE_STAGE")?)?);
store(&v_reject_87,c.func(v_callback_91,false,Some(this),&[]));
if c.truth({let left={let left=B(c.cmp(v_profile_80.get(),D(1.0))<0.0);if !c.truth(left){B(c.cmp(v_profile_80.get(),c.load("m_glorious_model_i_index",super::m_glorious_model_i_index::init,"GLORIOUS_MODEL_I_PROFILE_COUNT")?)>0.0)}else{left}};if !c.truth(left){{let left=B(!c.eq(v_expectedProfile_79.get(),U));if c.truth(left){B(!c.eq(v_profile_80.get(),v_expectedProfile_79.get()))}else{left}}}else{left}}){{

return Err(c.call(v_reject_87.get(),U,&[S("profile number")])?);
}}
if c.truth({let left={let left={let left=B(c.eq(v_pollingHz_81.get(),Null));if !c.truth(left){B(!c.truth(c.method(c.load("m_glorious_model_i_index",super::m_glorious_model_i_index::init,"GLORIOUS_MODEL_I_DEBOUNCE_MS")?,S("includes"),&[v_debounceMs_82.get()])?))}else{left}};if !c.truth(left){B(c.cmp(v_angle_83.get(),D(1.0))>0.0)}else{left}};if !c.truth(left){B(c.cmp(v_lod_84.get(),D(1.0))>0.0)}else{left}}){{

return Err(c.call(v_reject_87.get(),U,&[S("performance settings")])?);
}}
if c.truth({let left={let left=B(c.cmp(v_count_85.get(),D(1.0))<0.0);if !c.truth(left){B(c.cmp(v_count_85.get(),c.load("m_glorious_model_i_index",super::m_glorious_model_i_index::init,"GLORIOUS_MODEL_I_MAX_DPI_STAGES")?)>0.0)}else{left}};if !c.truth(left){B(c.cmp(v_active_86.get(),v_count_85.get())>0.0)}else{left}}){return Err(c.call(v_reject_87.get(),U,&[S("DPI stage table")])?);}
store(&v_slots_88,c.method(c.global("Array"),S("from"),&[c.obj(&[(S("length"),c.load("m_glorious_model_i_index",super::m_glorious_model_i_index::init,"GLORIOUS_MODEL_I_MAX_DPI_STAGES")?)]),c.func(v_callback_93,false,Some(this),&[v_report_78])])?);
store(&v_stages_89,c.method(c.method(v_slots_88.get(),S("slice"),&[D(0.0),v_count_85.get()])?,S("map"),&[c.func(v_callback_96,false,Some(this),&[v_report_78])])?);
c.assign(v_inRange_90,c.func(v_callback_100,false,Some(this),&[]));
if c.truth(c.method(v_stages_89.get(),S("some"),&[c.func(v_callback_102,false,Some(this),&[v_inRange_90])])?){return Err(c.call(v_reject_87.get(),U,&[S("DPI values")])?);}
return Ok(c.obj(&[(S("profile"),v_profile_80.get()),
(S("pollingHz"),v_pollingHz_81.get()),
(S("debounceMs"),v_debounceMs_82.get()),
(S("angleSnapping"),B(c.eq(v_angle_83.get(),D(1.0)))),
(S("lodMm"),c.add(v_lod_84.get(),D(1.0))),
(S("stages"),v_stages_89.get()),
(S("slots"),v_slots_88.get()),
(S("activeStage"),{if c.truth(B(c.eq(v_active_86.get(),D(0.0)))){Null}else{D(c.num(v_active_86.get())-c.num(D(1.0)))}}),
(S("lighting"),c.call(c.load("m_glorious_model_i_index",super::m_glorious_model_i_index::init,"decodeLighting")?,U,&[c.val(v_report_78)])?)]));
}
Ok(U)
}
// validatePerformance @ 347
fn v_validatePerformance_104(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_table_105=Cell::new(U);
store(&v_table_105,arg(args,0));
{
let v_count_106=Cell::new(U);
let _=c.call(c.load("m_glorious_model_i_index",super::m_glorious_model_i_index::init,"gloriousModelIPollingWire")?,U,&[c.get(v_table_105.get(),S("pollingHz"))?])?;
if c.truth(B(!c.truth(c.method(c.load("m_glorious_model_i_index",super::m_glorious_model_i_index::init,"GLORIOUS_MODEL_I_DEBOUNCE_MS")?,S("includes"),&[c.get(v_table_105.get(),S("debounceMs"))?])?))){{

return Err(c.new_(c.global("RangeError"),&[c.concat(&[S("Model I debounce must be an even number of milliseconds 0-16, got "),c.get(v_table_105.get(),S("debounceMs"))?,S(".")])])?);
}}
if c.truth(B(!c.truth(c.method(c.load("m_glorious_model_i_index",super::m_glorious_model_i_index::init,"GLORIOUS_MODEL_I_LOD_MM")?,S("includes"),&[c.get(v_table_105.get(),S("lodMm"))?])?))){{

return Err(c.new_(c.global("RangeError"),&[c.concat(&[S("Model I lift-off distance must be 1 or 2 mm, got "),c.get(v_table_105.get(),S("lodMm"))?,S(".")])])?);
}}
store(&v_count_106,c.get(c.get(v_table_105.get(),S("stages"))?,S("length"))?);
if c.truth({let left=B(c.cmp(v_count_106.get(),D(1.0))<0.0);if !c.truth(left){B(c.cmp(v_count_106.get(),c.load("m_glorious_model_i_index",super::m_glorious_model_i_index::init,"GLORIOUS_MODEL_I_MAX_DPI_STAGES")?)>0.0)}else{left}}){{

return Err(c.new_(c.global("RangeError"),&[c.concat(&[S("The Model I has 1-"),c.load("m_glorious_model_i_index",super::m_glorious_model_i_index::init,"GLORIOUS_MODEL_I_MAX_DPI_STAGES")?,S(" DPI stages, got "),v_count_106.get(),S(".")])])?);
}}
if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[c.get(v_table_105.get(),S("activeStage"))?])?));if !c.truth(left){B(c.cmp(c.get(v_table_105.get(),S("activeStage"))?,D(0.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(c.get(v_table_105.get(),S("activeStage"))?,v_count_106.get())>=0.0)}else{left}}){{

return Err(c.new_(c.global("RangeError"),&[c.concat(&[S("Active DPI stage "),c.get(v_table_105.get(),S("activeStage"))?,S(" is outside 0-"),D(c.num(v_count_106.get())-c.num(D(1.0))),S(".")])])?);
}}
{'v_loop_107: for elem in c.items(c.get(v_table_105.get(),S("stages"))?)?{c.step()?;let v_stage_108=Cell::new(U);store(&v_stage_108,elem);'v_loop_107_next: {{

{'v_loop_109: for elem in c.items(c.list(&[c.get(v_stage_108.get(),S("x"))?,c.get(v_stage_108.get(),S("y"))?]))?{c.step()?;let v_value_110=Cell::new(U);store(&v_value_110,elem);'v_loop_109_next: {{

if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_value_110.get()])?));if !c.truth(left){B(c.cmp(v_value_110.get(),c.load("m_glorious_model_i_index",super::m_glorious_model_i_index::init,"GLORIOUS_MODEL_I_DPI_STORED_MIN")?)<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_value_110.get(),c.load("m_glorious_model_i_index",super::m_glorious_model_i_index::init,"GLORIOUS_MODEL_I_DPI_MAX")?)>0.0)}else{left}}){{

return Err(c.new_(c.global("RangeError"),&[c.concat(&[S("Model I DPI must be "),c.load("m_glorious_model_i_index",super::m_glorious_model_i_index::init,"GLORIOUS_MODEL_I_DPI_STORED_MIN")?,S("-"),c.load("m_glorious_model_i_index",super::m_glorious_model_i_index::init,"GLORIOUS_MODEL_I_DPI_MAX")?,S(", got "),v_value_110.get(),S(".")])])?);
}}
}}}}
let _=c.call(c.load("m_glorious_model_i_index",super::m_glorious_model_i_index::init,"assertRgb")?,U,&[c.get(v_stage_108.get(),S("color"))?])?;
}}}}
}
Ok(U)
}
// callback @ 379
fn v_callback_113(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_stage_114=Cell::new(U);
store(&v_stage_114,arg(args,0));
Ok({let v_obj_115=c.obj(&[]);c.copy(v_obj_115,v_stage_114.get())?;
c.set(v_obj_115,S("color"),{let v_obj_116=c.obj(&[]);c.copy(v_obj_116,c.get(v_stage_114.get(),S("color"))?)?;v_obj_116})?;v_obj_115})
}
// gloriousModelIPerformanceOf @ 372
fn v_gloriousModelIPerformanceOf_111(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_profile_112=Cell::new(U);
store(&v_profile_112,arg(args,0));
{

if c.truth(B(c.eq(c.get(v_profile_112.get(),S("activeStage"))?,Null))){return Ok(Null);}
return Ok(c.obj(&[(S("pollingHz"),c.get(v_profile_112.get(),S("pollingHz"))?),
(S("debounceMs"),c.get(v_profile_112.get(),S("debounceMs"))?),
(S("lodMm"),c.get(v_profile_112.get(),S("lodMm"))?),
(S("stages"),c.method(c.get(v_profile_112.get(),S("stages"))?,S("map"),&[c.func(v_callback_113,false,Some(this),&[])])?),
(S("activeStage"),c.get(v_profile_112.get(),S("activeStage"))?)]));
}
Ok(U)
}
// callback @ 398
fn v_callback_121(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_next_120=caps[0];
let v_stage_122=Cell::new(U);
let v_index_123=Cell::new(U);
store(&v_stage_122,arg(args,0));
store(&v_index_123,arg(args,1));
{
let v_pair_124=Cell::new(U);
store(&v_pair_124,c.add(c.load("m_glorious_model_i_index",super::m_glorious_model_i_index::init,"OFFSET_DPI_PAIRS")?,D(c.num(v_index_123.get())*c.num(D(4.0)))));
let _=c.method(c.val(v_next_120),S("set"),&[c.list(&[D((c.int(c.get(v_stage_122.get(),S("x"))?)&c.int(D(255.0)))as f64),D((c.int(c.get(v_stage_122.get(),S("x"))?)>>(c.int(D(8.0))&31))as f64),D((c.int(c.get(v_stage_122.get(),S("y"))?)&c.int(D(255.0)))as f64),D((c.int(c.get(v_stage_122.get(),S("y"))?)>>(c.int(D(8.0))&31))as f64)]),v_pair_124.get()])?;
let _=c.method(c.val(v_next_120),S("set"),&[c.list(&[c.get(c.get(v_stage_122.get(),S("color"))?,S("r"))?,c.get(c.get(v_stage_122.get(),S("color"))?,S("g"))?,c.get(c.get(v_stage_122.get(),S("color"))?,S("b"))?]),c.add(c.load("m_glorious_model_i_index",super::m_glorious_model_i_index::init,"OFFSET_STAGE_COLORS")?,D(c.num(v_index_123.get())*c.num(D(3.0))))])?;
}
Ok(U)
}
// gloriousModelIWithPerformance @ 389
fn v_gloriousModelIWithPerformance_117(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_report_118=Cell::new(U);
let v_table_119=Cell::new(U);
store(&v_report_118,arg(args,0));
store(&v_table_119,arg(args,1));
{
let v_next_120=c.slot(U);
let _=c.call(c.load("m_glorious_model_i_index",super::m_glorious_model_i_index::init,"gloriousModelICheckReply")?,U,&[v_report_118.get(),c.load("m_glorious_model_i_index",super::m_glorious_model_i_index::init,"GLORIOUS_MODEL_I_BULK_LENGTH")?])?;
let _=c.call(c.load("m_glorious_model_i_index",super::m_glorious_model_i_index::init,"validatePerformance")?,U,&[v_table_119.get()])?;
c.assign(v_next_120,c.method(v_report_118.get(),S("slice"),&[D(0.0),c.load("m_glorious_model_i_index",super::m_glorious_model_i_index::init,"GLORIOUS_MODEL_I_BULK_LENGTH")?])?);
let _={let obj=c.val(v_next_120);let key=c.load("m_glorious_model_i_index",super::m_glorious_model_i_index::init,"GLORIOUS_MODEL_I_OFFSET_POLLING")?;c.set(obj,key,c.call(c.load("m_glorious_model_i_index",super::m_glorious_model_i_index::init,"gloriousModelIPollingWire")?,U,&[c.get(v_table_119.get(),S("pollingHz"))?])?)?};
let _={let obj=c.val(v_next_120);let key=c.load("m_glorious_model_i_index",super::m_glorious_model_i_index::init,"GLORIOUS_MODEL_I_OFFSET_DEBOUNCE")?;c.set(obj,key,c.get(v_table_119.get(),S("debounceMs"))?)?};
let _={let obj=c.val(v_next_120);let key=c.load("m_glorious_model_i_index",super::m_glorious_model_i_index::init,"GLORIOUS_MODEL_I_OFFSET_LOD")?;c.set(obj,key,D(c.num(c.get(v_table_119.get(),S("lodMm"))?)-c.num(D(1.0))))?};
let _={let obj=c.val(v_next_120);let key=c.load("m_glorious_model_i_index",super::m_glorious_model_i_index::init,"OFFSET_STAGE_COUNT")?;c.set(obj,key,c.get(c.get(v_table_119.get(),S("stages"))?,S("length"))?)?};
let _={let obj=c.val(v_next_120);let key=c.load("m_glorious_model_i_index",super::m_glorious_model_i_index::init,"OFFSET_ACTIVE_STAGE")?;c.set(obj,key,c.add(c.get(v_table_119.get(),S("activeStage"))?,D(1.0)))?};
let _=c.method(c.get(v_table_119.get(),S("stages"))?,S("forEach"),&[c.func(v_callback_121,false,Some(this),&[v_next_120])])?;
return Ok(c.val(v_next_120));
}
Ok(U)
}
// encodeGloriousModelIPerformance @ 413
fn v_encodeGloriousModelIPerformance_125(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_report_126=Cell::new(U);
let v_table_127=Cell::new(U);
store(&v_report_126,arg(args,0));
store(&v_table_127,arg(args,1));
{
let v_expected_128=Cell::new(U);
let v_profile_129=Cell::new(U);
let v_frame_130=Cell::new(U);
store(&v_expected_128,c.call(c.load("m_glorious_model_i_index",super::m_glorious_model_i_index::init,"gloriousModelIWithPerformance")?,U,&[v_report_126.get(),v_table_127.get()])?);
store(&v_profile_129,c.get(v_expected_128.get(),c.load("m_glorious_model_i_index",super::m_glorious_model_i_index::init,"OFFSET_PROFILE")?)?);
let _=c.call(c.load("m_glorious_model_i_index",super::m_glorious_model_i_index::init,"assertProfile")?,U,&[v_profile_129.get()])?;
store(&v_frame_130,c.new_(c.global("Uint8Array"),&[c.load("m_glorious_model_i_index",super::m_glorious_model_i_index::init,"GLORIOUS_MODEL_I_BULK_LENGTH")?])?);
let _={let obj=v_frame_130.get();let key=D(0.0);c.set(obj,key,c.load("m_glorious_model_i_index",super::m_glorious_model_i_index::init,"GLORIOUS_MODEL_I_BULK_REPORT_ID")?)?};
let _={let obj=v_frame_130.get();let key=D(1.0);c.set(obj,key,c.load("m_glorious_model_i_index",super::m_glorious_model_i_index::init,"GROUP_PERFORMANCE")?)?};
let _={let obj=v_frame_130.get();let key=D(2.0);c.set(obj,key,c.load("m_glorious_model_i_index",super::m_glorious_model_i_index::init,"PERFORMANCE_OP_COMBINED")?)?};
let _={let obj=v_frame_130.get();let key=D(5.0);c.set(obj,key,v_profile_129.get())?};
let _=c.method(v_frame_130.get(),S("set"),&[c.method(v_expected_128.get(),S("subarray"),&[c.load("m_glorious_model_i_index",super::m_glorious_model_i_index::init,"GLORIOUS_MODEL_I_OFFSET_POLLING")?,c.add(c.load("m_glorious_model_i_index",super::m_glorious_model_i_index::init,"OFFSET_DPI_PAIRS")?,D(c.num(c.load("m_glorious_model_i_index",super::m_glorious_model_i_index::init,"GLORIOUS_MODEL_I_MAX_DPI_STAGES")?)*c.num(D(4.0))))])?,D(16.0)])?;
{let v_index_132=Cell::new(U);store(&v_index_132,D(0.0));'v_loop_131: while c.truth(B(c.cmp(v_index_132.get(),c.load("m_glorious_model_i_index",super::m_glorious_model_i_index::init,"GLORIOUS_MODEL_I_MAX_DPI_STAGES")?)<0.0)){c.step()?;'v_loop_131_next: {{

let _=c.method(v_frame_130.get(),S("set"),&[c.method(v_expected_128.get(),S("subarray"),&[c.add(c.load("m_glorious_model_i_index",super::m_glorious_model_i_index::init,"OFFSET_STAGE_COLORS")?,D(c.num(v_index_132.get())*c.num(D(3.0)))),c.add(c.add(c.load("m_glorious_model_i_index",super::m_glorious_model_i_index::init,"OFFSET_STAGE_COLORS")?,D(c.num(v_index_132.get())*c.num(D(3.0)))),D(3.0))])?,c.add(D(50.0),D(c.num(v_index_132.get())*c.num(D(5.0))))])?;
let _=c.method(v_frame_130.get(),S("set"),&[c.list(&[D(1.0),c.add(v_index_132.get(),D(1.0))]),c.add(D(53.0),D(c.num(v_index_132.get())*c.num(D(5.0))))])?;
}}let _={let old=v_index_132.get();let new=c.add(old,D(1.0));store(&v_index_132,new);old};}}
return Ok(v_frame_130.get());
}
Ok(U)
}
// gloriousModelIBodyDifferences @ 432
fn v_gloriousModelIBodyDifferences_133(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_before_134=Cell::new(U);
let v_after_135=Cell::new(U);
store(&v_before_134,arg(args,0));
store(&v_after_135,arg(args,1));
{
let v_differences_136=Cell::new(U);
let v_end_137=Cell::new(U);
store(&v_differences_136,c.list(&[]));
store(&v_end_137,c.method(c.global("Math"),S("min"),&[c.get(v_before_134.get(),S("length"))?,c.get(v_after_135.get(),S("length"))?,c.load("m_glorious_model_i_index",super::m_glorious_model_i_index::init,"GLORIOUS_MODEL_I_BULK_LENGTH")?])?);
{let v_index_139=Cell::new(U);store(&v_index_139,c.load("m_glorious_model_i_index",super::m_glorious_model_i_index::init,"GLORIOUS_MODEL_I_BODY_START")?);'v_loop_138: while c.truth(B(c.cmp(v_index_139.get(),v_end_137.get())<0.0)){c.step()?;'v_loop_138_next: {{

if c.truth(B(!c.eq(c.get(v_before_134.get(),v_index_139.get())?,c.get(v_after_135.get(),v_index_139.get())?))){let _=c.method(v_differences_136.get(),S("push"),&[v_index_139.get()])?;}
}}let _={let old=v_index_139.get();let new=c.add(old,D(1.0));store(&v_index_139,new);old};}}
return Ok(v_differences_136.get());
}
Ok(U)
}
// GloriousModelIProtocolError_constructor @ 132
fn v_GloriousModelIProtocolError_constructor_140(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_message_141=Cell::new(U);
store(&v_message_141,arg(args,0));
{

let _=c.base(c.load("m_glorious_model_i_index",super::m_glorious_model_i_index::init,"GloriousModelIProtocolError")?,this,&[v_message_141.get()])?;
let _={let obj=this;let key=S("name");c.set(obj,key,S("GloriousModelIProtocolError"))?};
}
Ok(U)
}
