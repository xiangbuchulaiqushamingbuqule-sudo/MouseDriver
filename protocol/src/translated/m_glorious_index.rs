// Native Rust port of @openmouse/protocol 0.92.0. AGPL-3.0-or-later. See tools/translate.mjs.
// glorious/index.js
use crate::*;
pub(super) fn init(c:&Ctx)->R{
let this=U;
c.define("m_glorious_index","gloriousLightingColorCount",c.func(v_gloriousLightingColorCount_1,false,None,&[]));
c.define("m_glorious_index","hexToRgb",c.func(v_hexToRgb_3,false,None,&[]));
c.define("m_glorious_index","buildGloriousLightingPayload",c.func(v_buildGloriousLightingPayload_5,false,None,&[]));
c.define("m_glorious_index","gloriousNormalizeLighting",c.func(v_gloriousNormalizeLighting_16,false,None,&[]));
c.define("m_glorious_index","gloriousEncodeDpi",c.func(v_gloriousEncodeDpi_32,false,None,&[]));
c.define("m_glorious_index","gloriousIsSupportedDpi",c.func(v_gloriousIsSupportedDpi_34,false,None,&[]));
c.define("m_glorious_index","gloriousEncodePolling",c.func(v_gloriousEncodePolling_36,false,None,&[]));
c.define("m_glorious_index","gloriousDecodePolling",c.func(v_gloriousDecodePolling_42,false,None,&[]));
c.define("m_glorious_index","gloriousSanitizeDebounce",c.func(v_gloriousSanitizeDebounce_48,false,None,&[]));
c.define("m_glorious_index","buildGloriousSettingsPayload",c.func(v_buildGloriousSettingsPayload_51,false,None,&[]));
c.define("m_glorious_index","gloriousNormalizeSettings",c.func(v_gloriousNormalizeSettings_67,false,None,&[]));
c.define("m_glorious_index","sanitizeIndex",c.func(v_sanitizeIndex_81,false,None,&[]));
c.define("m_glorious_index","GLORIOUS_CONFIG_REPORT_ID",D(3.0));
c.define("m_glorious_index","GLORIOUS_PACKET_LENGTH",D(64.0));
c.define("m_glorious_index","SETTINGS_FRAGMENTS",D(4.0));
c.define("m_glorious_index","SETTINGS_CMD",c.list(&[D(4.0),D(251.0)]));
c.define("m_glorious_index","GLORIOUS_DPI_UNIT",D(50.0));
c.define("m_glorious_index","GLORIOUS_DPI_MIN",D(100.0));
c.define("m_glorious_index","GLORIOUS_DPI_MAX",D(26000.0));
c.define("m_glorious_index","GLORIOUS_POLLING_RATES",c.list(&[c.list(&[D(2.0),D(125.0)]),c.list(&[D(3.0),D(250.0)]),c.list(&[D(4.0),D(500.0)]),c.list(&[D(1.0),D(1000.0)])]));
c.define("m_glorious_index","GLORIOUS_LOD_MEDIUM_MM",D(1.0));
c.define("m_glorious_index","GLORIOUS_LOD_HIGH_MM",D(2.0));
c.define("m_glorious_index","GLORIOUS_DEBOUNCE_MAX_MS",D(16.0));
c.define("m_glorious_index","GLORIOUS_MAX_STAGES",D(6.0));
c.define("m_glorious_index","GLORIOUS_RGB_EFFECTS",c.obj(&[(S("off"),D(0.0)),
(S("glorious"),D(1.0)),
(S("seamlessBreathing"),D(2.0)),
(S("breathing"),D(3.0)),
(S("normallyOn"),D(4.0)),
(S("breathingSingle"),D(5.0)),
(S("tail"),D(6.0)),
(S("rave"),D(7.0)),
(S("wave"),D(8.0))]));
c.define("m_glorious_index","GLORIOUS_EFFECT_OPTIONS",c.literal("[[\"glorious\",\"Glorious\"],[\"off\",\"LEDs off\"],[\"seamlessBreathing\",\"Seamless breathing\"],[\"breathing\",\"Breathing (rainbow)\"],[\"normallyOn\",\"Solid color\"],[\"breathingSingle\",\"Breathing (solid)\"],[\"tail\",\"Tail\"],[\"rave\",\"Rave\"],[\"wave\",\"Wave\"]]")?);
c.define("m_glorious_index","GLORIOUS_BRIGHTNESS_LEVELS",c.list(&[D(0.0),D(5.0),D(10.0),D(15.0),D(20.0)]));
c.define("m_glorious_index","GLORIOUS_SPEED_LEVELS",c.list(&[D(5.0),D(10.0),D(15.0),D(20.0)]));
c.define("m_glorious_index","GLORIOUS_DEFAULT_LIGHTING",c.obj(&[(S("effect"),c.get(c.load("m_glorious_index",super::m_glorious_index::init,"GLORIOUS_RGB_EFFECTS")?,S("glorious"))?),
(S("brightnessWired"),D(20.0)),
(S("brightnessWireless"),D(20.0)),
(S("speed"),D(10.0)),
(S("colors"),c.list(&[S("#ff0000"),S("#ff7f00"),S("#ffff00"),S("#00ff00"),S("#0000ff"),S("#4b0082"),S("#9400d3")]))]));
c.define("m_glorious_index","LIGHTING_CMD",c.list(&[D(2.0),D(251.0)]));
c.define("m_glorious_index","LIGHTING_FRAGMENTS",D(3.0));
c.define("m_glorious_index","LIGHTING_MODIFIER",D(20.0));
c.define("m_glorious_index","GLORIOUS_DEFAULT_STAGE_COLORS",c.list(&[S("#ff0000"),S("#0000ff"),S("#00ff00"),S("#ffff00"),S("#000000"),S("#000000")]));
c.define("m_glorious_index","GLORIOUS_DEFAULT_SETTINGS",c.obj(&[(S("activeStage"),D(0.0)),
(S("stageCount"),D(4.0)),
(S("stageDpis"),c.list(&[D(400.0),D(800.0),D(1600.0),D(3200.0),D(0.0),D(0.0)])),
(S("stageColors"),c.list(&{let mut v_v_85=Vec::new();v_v_85.extend(c.items(c.load("m_glorious_index",super::m_glorious_index::init,"GLORIOUS_DEFAULT_STAGE_COLORS")?)?);v_v_85})),
(S("lodMm"),c.load("m_glorious_index",super::m_glorious_index::init,"GLORIOUS_LOD_MEDIUM_MM")?),
(S("debounceMs"),D(10.0)),
(S("pollingCode"),D(1.0))]));
c.define("m_glorious_index","STAGE_OFFSETS",c.list(&[c.list(&[D(0.0),D(11.0)]),c.list(&[D(1.0),D(5.0)]),c.list(&[D(1.0),D(10.0)]),c.list(&[D(2.0),D(5.0)]),c.list(&[D(2.0),D(10.0)]),c.list(&[D(3.0),D(5.0)])]));
Ok(U)
}
// gloriousLightingColorCount @ 65
fn v_gloriousLightingColorCount_1(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_effect_2=Cell::new(U);
store(&v_effect_2,arg(args,0));
{

if c.truth(B(c.eq(v_effect_2.get(),c.get(c.load("m_glorious_index",super::m_glorious_index::init,"GLORIOUS_RGB_EFFECTS")?,S("rave"))?))){return Ok(D(2.0));}
if c.truth({let left={let left=B(c.eq(v_effect_2.get(),c.get(c.load("m_glorious_index",super::m_glorious_index::init,"GLORIOUS_RGB_EFFECTS")?,S("off"))?));if !c.truth(left){B(c.eq(v_effect_2.get(),c.get(c.load("m_glorious_index",super::m_glorious_index::init,"GLORIOUS_RGB_EFFECTS")?,S("normallyOn"))?))}else{left}};if !c.truth(left){B(c.eq(v_effect_2.get(),c.get(c.load("m_glorious_index",super::m_glorious_index::init,"GLORIOUS_RGB_EFFECTS")?,S("breathingSingle"))?))}else{left}}){return Ok(D(1.0));}
return Ok(D(7.0));
}
Ok(U)
}
// hexToRgb @ 74
fn v_hexToRgb_3(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_hex_4=Cell::new(U);
store(&v_hex_4,arg(args,0));
{

return Ok(c.list(&[{let left=c.call(c.global("parseInt"),U,&[c.method(v_hex_4.get(),S("slice"),&[D(1.0),D(3.0)])?,D(16.0)])?;if !c.truth(left){D(0.0)}else{left}},{let left=c.call(c.global("parseInt"),U,&[c.method(v_hex_4.get(),S("slice"),&[D(3.0),D(5.0)])?,D(16.0)])?;if !c.truth(left){D(0.0)}else{left}},{let left=c.call(c.global("parseInt"),U,&[c.method(v_hex_4.get(),S("slice"),&[D(5.0),D(7.0)])?,D(16.0)])?;if !c.truth(left){D(0.0)}else{left}}]));
}
Ok(U)
}
// callback @ 88
fn v_callback_10(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(c.new_(c.global("Uint8Array"),&[c.load("m_glorious_index",super::m_glorious_index::init,"GLORIOUS_PACKET_LENGTH")?])?)
}
// callback @ 89
fn v_callback_11(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_fragment_12=Cell::new(U);
let v_index_13=Cell::new(U);
store(&v_fragment_12,arg(args,0));
store(&v_index_13,arg(args,1));
{

let _={let obj=v_fragment_12.get();let key=D(0.0);c.set(obj,key,c.load("m_glorious_index",super::m_glorious_index::init,"GLORIOUS_CONFIG_REPORT_ID")?)?};
let _={let obj=v_fragment_12.get();let key=D(1.0);c.set(obj,key,c.get(c.load("m_glorious_index",super::m_glorious_index::init,"LIGHTING_CMD")?,D(0.0))?)?};
let _={let obj=v_fragment_12.get();let key=D(2.0);c.set(obj,key,c.get(c.load("m_glorious_index",super::m_glorious_index::init,"LIGHTING_CMD")?,D(1.0))?)?};
let _={let obj=v_fragment_12.get();let key=D(3.0);c.set(obj,key,v_index_13.get())?};
let _={let obj=v_fragment_12.get();let key=D(4.0);c.set(obj,key,D(1.0))?};
}
Ok(U)
}
// buildGloriousLightingPayload @ 87
fn v_buildGloriousLightingPayload_5(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_lighting_6=Cell::new(U);
store(&v_lighting_6,arg(args,0));
{
let v_fragments_7=Cell::new(U);
let v_first_8=Cell::new(U);
let v_second_9=Cell::new(U);
store(&v_fragments_7,c.method(c.global("Array"),S("from"),&[c.obj(&[(S("length"),c.load("m_glorious_index",super::m_glorious_index::init,"LIGHTING_FRAGMENTS")?)]),c.func(v_callback_10,false,Some(this),&[])])?);
let _=c.method(v_fragments_7.get(),S("forEach"),&[c.func(v_callback_11,false,Some(this),&[])])?;
store(&v_first_8,c.get(v_fragments_7.get(),D(0.0))?);
let _={let obj=v_first_8.get();let key=D(5.0);c.set(obj,key,c.get(v_lighting_6.get(),S("effect"))?)?};
let _={let obj=v_first_8.get();let key=D(6.0);c.set(obj,key,c.get(v_lighting_6.get(),S("brightnessWireless"))?)?};
let _={let obj=v_first_8.get();let key=D(7.0);c.set(obj,key,c.get(v_lighting_6.get(),S("brightnessWired"))?)?};
let _={let obj=v_first_8.get();let key=D(8.0);c.set(obj,key,c.call(c.load("m_glorious_index",super::m_glorious_index::init,"gloriousLightingColorCount")?,U,&[c.get(v_lighting_6.get(),S("effect"))?])?)?};
let _={let obj=v_first_8.get();let key=D(9.0);c.set(obj,key,c.get(v_lighting_6.get(),S("speed"))?)?};
let _={let obj=v_first_8.get();let key=D(10.0);c.set(obj,key,c.load("m_glorious_index",super::m_glorious_index::init,"LIGHTING_MODIFIER")?)?};
let _=c.method(v_first_8.get(),S("set"),&[c.call(c.load("m_glorious_index",super::m_glorious_index::init,"hexToRgb")?,U,&[{let left=c.get(c.get(v_lighting_6.get(),S("colors"))?,D(0.0))?;if left.nil(){c.get(c.get(c.load("m_glorious_index",super::m_glorious_index::init,"GLORIOUS_DEFAULT_LIGHTING")?,S("colors"))?,D(0.0))?}else{left}}])?,D(11.0)])?;
store(&v_second_9,c.get(v_fragments_7.get(),D(1.0))?);
let _={let obj=v_second_9.get();let key=D(5.0);c.set(obj,key,c.get(v_lighting_6.get(),S("effect"))?)?};
{let v_index_15=Cell::new(U);store(&v_index_15,D(1.0));'v_loop_14: while c.truth(B(c.cmp(v_index_15.get(),D(6.0))<=0.0)){c.step()?;'v_loop_14_next: {{

let _=c.method(v_second_9.get(),S("set"),&[c.call(c.load("m_glorious_index",super::m_glorious_index::init,"hexToRgb")?,U,&[{let left=c.get(c.get(v_lighting_6.get(),S("colors"))?,v_index_15.get())?;if left.nil(){S("#000000")}else{left}}])?,c.add(D(3.0),D(c.num(v_index_15.get())*c.num(D(3.0))))])?;
}}let _={let old=v_index_15.get();let new=c.add(old,D(1.0));store(&v_index_15,new);new};}}
let _={let obj=c.get(v_fragments_7.get(),D(2.0))?;let key=D(5.0);c.set(obj,key,c.get(v_lighting_6.get(),S("effect"))?)?};
return Ok(v_fragments_7.get());
}
Ok(U)
}
// callback @ 119
fn v_callback_25(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_candidate_24=caps[0];
let v_best_26=Cell::new(U);
let v_level_27=Cell::new(U);
store(&v_best_26,arg(args,0));
store(&v_level_27,arg(args,1));
Ok({if c.truth(B(c.cmp(c.method(c.global("Math"),S("abs"),&[D(c.num(v_level_27.get())-c.num(c.val(v_candidate_24)))])?,c.method(c.global("Math"),S("abs"),&[D(c.num(v_best_26.get())-c.num(c.val(v_candidate_24)))])?)<0.0)){v_level_27.get()}else{v_best_26.get()}})
}
// callback @ 116
fn v_callback_22(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_levels_23=Cell::new(U);
let v_candidate_24=c.slot(U);
store(&v_levels_23,arg(args,0));
c.assign(v_candidate_24,arg(args,1));
{

if c.truth(B(!c.eq(S(c.typeof_(c.val(v_candidate_24))),S("number")))){return Ok(c.method(v_levels_23.get(),S("at"),&[D(-c.num(D(1.0)))])?);}
return Ok(c.method(v_levels_23.get(),S("reduce"),&[c.func(v_callback_25,false,Some(this),&[v_candidate_24])])?);
}
Ok(U)
}
// callback @ 127
fn v_callback_28(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_parsed_18=caps[0];
let v_colorPattern_21=caps[1];
let v_fallback_29=Cell::new(U);
let v_index_30=Cell::new(U);
store(&v_fallback_29,arg(args,0));
store(&v_index_30,arg(args,1));
{
let v_stored_31=Cell::new(U);
store(&v_stored_31,{if c.truth(c.method(c.global("Array"),S("isArray"),&[c.get(c.val(v_parsed_18),S("colors"))?])?){c.get(c.get(c.val(v_parsed_18),S("colors"))?,v_index_30.get())?}else{U}});
return Ok({if c.truth({let left=B(c.eq(S(c.typeof_(v_stored_31.get())),S("string")));if c.truth(left){c.method(c.val(v_colorPattern_21),S("test"),&[v_stored_31.get()])?}else{left}}){c.method(v_stored_31.get(),S("toLowerCase"),&[])?}else{v_fallback_29.get()}});
}
Ok(U)
}
// gloriousNormalizeLighting @ 113
fn v_gloriousNormalizeLighting_16(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_value_17=Cell::new(U);
store(&v_value_17,arg(args,0));
{
let v_parsed_18=c.slot(U);
let v_validEffects_19=Cell::new(U);
let v_nearestLevel_20=Cell::new(U);
let v_colorPattern_21=c.slot(U);
c.assign(v_parsed_18,{if c.truth({let left=B(c.eq(S(c.typeof_(v_value_17.get())),S("object")));if c.truth(left){B(!c.eq(v_value_17.get(),Null))}else{left}}){v_value_17.get()}else{c.obj(&[])}});
store(&v_validEffects_19,c.new_(c.global("Set"),&[c.method(c.global("Object"),S("values"),&[c.load("m_glorious_index",super::m_glorious_index::init,"GLORIOUS_RGB_EFFECTS")?])?])?);
store(&v_nearestLevel_20,c.func(v_callback_22,false,Some(this),&[]));
c.assign(v_colorPattern_21,c.pattern("^#[0-9a-f]{6}$","i"));
return Ok(c.obj(&[(S("effect"),{if c.truth(c.method(v_validEffects_19.get(),S("has"),&[c.call(c.global("Number"),U,&[c.get(c.val(v_parsed_18),S("effect"))?])?])?){c.call(c.global("Number"),U,&[c.get(c.val(v_parsed_18),S("effect"))?])?}else{c.get(c.load("m_glorious_index",super::m_glorious_index::init,"GLORIOUS_DEFAULT_LIGHTING")?,S("effect"))?}}),
(S("brightnessWired"),c.call(v_nearestLevel_20.get(),U,&[c.load("m_glorious_index",super::m_glorious_index::init,"GLORIOUS_BRIGHTNESS_LEVELS")?,c.get(c.val(v_parsed_18),S("brightnessWired"))?])?),
(S("brightnessWireless"),c.call(v_nearestLevel_20.get(),U,&[c.load("m_glorious_index",super::m_glorious_index::init,"GLORIOUS_BRIGHTNESS_LEVELS")?,c.get(c.val(v_parsed_18),S("brightnessWireless"))?])?),
(S("speed"),c.call(v_nearestLevel_20.get(),U,&[c.load("m_glorious_index",super::m_glorious_index::init,"GLORIOUS_SPEED_LEVELS")?,c.get(c.val(v_parsed_18),S("speed"))?])?),
(S("colors"),c.method(c.get(c.load("m_glorious_index",super::m_glorious_index::init,"GLORIOUS_DEFAULT_LIGHTING")?,S("colors"))?,S("map"),&[c.func(v_callback_28,false,Some(this),&[v_parsed_18,v_colorPattern_21])])?)]));
}
Ok(U)
}
// gloriousEncodeDpi @ 161
fn v_gloriousEncodeDpi_32(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_dpi_33=Cell::new(U);
store(&v_dpi_33,arg(args,0));
{

return Ok(c.method(c.global("Math"),S("round"),&[D(c.num(v_dpi_33.get())/c.num(c.load("m_glorious_index",super::m_glorious_index::init,"GLORIOUS_DPI_UNIT")?))])?);
}
Ok(U)
}
// gloriousIsSupportedDpi @ 164
fn v_gloriousIsSupportedDpi_34(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_dpi_35=Cell::new(U);
store(&v_dpi_35,arg(args,0));
{

return Ok({let left={let left={let left=c.method(c.global("Number"),S("isInteger"),&[v_dpi_35.get()])?;if c.truth(left){B(c.cmp(v_dpi_35.get(),c.load("m_glorious_index",super::m_glorious_index::init,"GLORIOUS_DPI_MIN")?)>=0.0)}else{left}};if c.truth(left){B(c.cmp(v_dpi_35.get(),c.load("m_glorious_index",super::m_glorious_index::init,"GLORIOUS_DPI_MAX")?)<=0.0)}else{left}};if c.truth(left){B(c.eq(D(c.num(v_dpi_35.get())%c.num(c.load("m_glorious_index",super::m_glorious_index::init,"GLORIOUS_DPI_UNIT")?)),D(0.0)))}else{left}});
}
Ok(U)
}
// callback @ 171
fn v_callback_39(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_hertz_37=caps[0];
let v_value_40=Cell::new(U);
let v_v_41=arg(args,0);store(&v_value_40,c.get(v_v_41,D(1.0))?);
Ok(B(c.eq(v_value_40.get(),c.val(v_hertz_37))))
}
// gloriousEncodePolling @ 170
fn v_gloriousEncodePolling_36(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_hertz_37=c.slot(U);
c.assign(v_hertz_37,arg(args,0));
{

return Ok({let left='v_opt_38: {c.get({let optional=c.method(c.load("m_glorious_index",super::m_glorious_index::init,"GLORIOUS_POLLING_RATES")?,S("find"),&[c.func(v_callback_39,false,Some(this),&[v_hertz_37])])?;if optional.nil(){break 'v_opt_38 U;}optional},D(0.0))?};if left.nil(){Null}else{left}});
}
Ok(U)
}
// callback @ 174
fn v_callback_45(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_code_43=caps[0];
let v_value_46=Cell::new(U);
let v_v_47=arg(args,0);store(&v_value_46,c.get(v_v_47,D(0.0))?);
Ok(B(c.eq(v_value_46.get(),c.val(v_code_43))))
}
// gloriousDecodePolling @ 173
fn v_gloriousDecodePolling_42(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_code_43=c.slot(U);
c.assign(v_code_43,arg(args,0));
{

return Ok({let left='v_opt_44: {c.get({let optional=c.method(c.load("m_glorious_index",super::m_glorious_index::init,"GLORIOUS_POLLING_RATES")?,S("find"),&[c.func(v_callback_45,false,Some(this),&[v_code_43])])?;if optional.nil(){break 'v_opt_44 U;}optional},D(1.0))?};if left.nil(){Null}else{left}});
}
Ok(U)
}
// gloriousSanitizeDebounce @ 176
fn v_gloriousSanitizeDebounce_48(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_milliseconds_49=Cell::new(U);
store(&v_milliseconds_49,arg(args,0));
{
let v_clamped_50=Cell::new(U);
store(&v_clamped_50,c.method(c.global("Math"),S("min"),&[c.method(c.global("Math"),S("max"),&[c.method(c.global("Math"),S("round"),&[v_milliseconds_49.get()])?,D(0.0)])?,c.load("m_glorious_index",super::m_glorious_index::init,"GLORIOUS_DEBOUNCE_MAX_MS")?])?);
return Ok({if c.truth(B(c.eq(D(c.num(v_clamped_50.get())%c.num(D(2.0))),D(0.0)))){v_clamped_50.get()}else{D(c.num(v_clamped_50.get())-c.num(D(1.0)))}});
}
Ok(U)
}
// callback @ 187
fn v_callback_55(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(c.new_(c.global("Uint8Array"),&[c.load("m_glorious_index",super::m_glorious_index::init,"GLORIOUS_PACKET_LENGTH")?])?)
}
// callback @ 188
fn v_callback_56(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_fragment_57=Cell::new(U);
let v_index_58=Cell::new(U);
store(&v_fragment_57,arg(args,0));
store(&v_index_58,arg(args,1));
{

let _={let obj=v_fragment_57.get();let key=D(0.0);c.set(obj,key,c.load("m_glorious_index",super::m_glorious_index::init,"GLORIOUS_CONFIG_REPORT_ID")?)?};
let _={let obj=v_fragment_57.get();let key=D(1.0);c.set(obj,key,c.get(c.load("m_glorious_index",super::m_glorious_index::init,"SETTINGS_CMD")?,D(0.0))?)?};
let _={let obj=v_fragment_57.get();let key=D(2.0);c.set(obj,key,c.get(c.load("m_glorious_index",super::m_glorious_index::init,"SETTINGS_CMD")?,D(1.0))?)?};
let _={let obj=v_fragment_57.get();let key=D(3.0);c.set(obj,key,v_index_58.get())?};
let _={let obj=v_fragment_57.get();let key=D(4.0);c.set(obj,key,D(1.0))?};
}
Ok(U)
}
// callback @ 202
fn v_callback_59(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_settings_52=caps[0];
let v_fragments_53=caps[1];
let v_fragmentIndex_60=Cell::new(U);
let v_offset_61=Cell::new(U);
let v_stageIndex_62=Cell::new(U);
let v_v_63=arg(args,0);store(&v_fragmentIndex_60,c.get(v_v_63,D(0.0))?);store(&v_offset_61,c.get(v_v_63,D(1.0))?);
store(&v_stageIndex_62,arg(args,1));
{
let v_encoded_64=Cell::new(U);
let v_fragment_65=Cell::new(U);
store(&v_encoded_64,c.call(c.load("m_glorious_index",super::m_glorious_index::init,"gloriousEncodeDpi")?,U,&[{let left=c.get(c.get(c.val(v_settings_52),S("stageDpis"))?,v_stageIndex_62.get())?;if left.nil(){D(0.0)}else{left}}])?);
store(&v_fragment_65,c.get(c.val(v_fragments_53),v_fragmentIndex_60.get())?);
let _={let obj=v_fragment_65.get();let key=v_offset_61.get();c.set(obj,key,D((c.int(v_encoded_64.get())&c.int(D(255.0)))as f64))?};
let _={let obj=v_fragment_65.get();let key=c.add(v_offset_61.get(),D(1.0));c.set(obj,key,D((c.int(D((c.int(v_encoded_64.get())>>(c.int(D(8.0))&31))as f64))&c.int(D(255.0)))as f64))?};
let _=c.method(v_fragment_65.get(),S("set"),&[c.call(c.load("m_glorious_index",super::m_glorious_index::init,"hexToRgb")?,U,&[{let left='v_opt_66: {c.get({let optional=c.get(c.val(v_settings_52),S("stageColors"))?;if optional.nil(){break 'v_opt_66 U;}optional},v_stageIndex_62.get())?};if left.nil(){c.get(c.load("m_glorious_index",super::m_glorious_index::init,"GLORIOUS_DEFAULT_STAGE_COLORS")?,v_stageIndex_62.get())?}else{left}}])?,c.add(v_offset_61.get(),D(2.0))])?;
}
Ok(U)
}
// buildGloriousSettingsPayload @ 186
fn v_buildGloriousSettingsPayload_51(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_settings_52=c.slot(U);
c.assign(v_settings_52,arg(args,0));
{
let v_fragments_53=c.slot(U);
let v_first_54=Cell::new(U);
c.assign(v_fragments_53,c.method(c.global("Array"),S("from"),&[c.obj(&[(S("length"),c.load("m_glorious_index",super::m_glorious_index::init,"SETTINGS_FRAGMENTS")?)]),c.func(v_callback_55,false,Some(this),&[])])?);
let _=c.method(c.val(v_fragments_53),S("forEach"),&[c.func(v_callback_56,false,Some(this),&[])])?;
store(&v_first_54,c.get(c.val(v_fragments_53),D(0.0))?);
let _={let obj=v_first_54.get();let key=D(5.0);c.set(obj,key,c.get(c.val(v_settings_52),S("activeStage"))?)?};
let _={let obj=v_first_54.get();let key=D(6.0);c.set(obj,key,c.get(c.val(v_settings_52),S("stageCount"))?)?};
let _={let obj=v_first_54.get();let key=D(7.0);c.set(obj,key,c.get(c.val(v_settings_52),S("lodMm"))?)?};
let _={let obj=v_first_54.get();let key=D(8.0);c.set(obj,key,c.get(c.val(v_settings_52),S("debounceMs"))?)?};
let _={let obj=v_first_54.get();let key=D(9.0);c.set(obj,key,c.get(c.val(v_settings_52),S("pollingCode"))?)?};
let _={let obj=v_first_54.get();let key=D(10.0);c.set(obj,key,D(0.0))?};
let _=c.method(c.load("m_glorious_index",super::m_glorious_index::init,"STAGE_OFFSETS")?,S("forEach"),&[c.func(v_callback_59,false,Some(this),&[v_settings_52,v_fragments_53])])?;
return Ok(c.val(v_fragments_53));
}
Ok(U)
}
// callback @ 214
fn v_callback_73(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_parsed_69=caps[0];
let v_fallback_74=Cell::new(U);
let v_index_75=Cell::new(U);
store(&v_fallback_74,arg(args,0));
store(&v_index_75,arg(args,1));
{
let v_stored_76=Cell::new(U);
store(&v_stored_76,{if c.truth(c.method(c.global("Array"),S("isArray"),&[c.get(c.val(v_parsed_69),S("stageDpis"))?])?){c.get(c.get(c.val(v_parsed_69),S("stageDpis"))?,v_index_75.get())?}else{U}});
return Ok({if c.truth({let left=B(c.eq(S(c.typeof_(v_stored_76.get())),S("number")));if c.truth(left){c.call(c.load("m_glorious_index",super::m_glorious_index::init,"gloriousIsSupportedDpi")?,U,&[v_stored_76.get()])?}else{left}}){v_stored_76.get()}else{v_fallback_74.get()}});
}
Ok(U)
}
// callback @ 224
fn v_callback_77(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_parsed_69=caps[0];
let v_colorPattern_72=caps[1];
let v_fallback_78=Cell::new(U);
let v_index_79=Cell::new(U);
store(&v_fallback_78,arg(args,0));
store(&v_index_79,arg(args,1));
{
let v_stored_80=Cell::new(U);
store(&v_stored_80,{if c.truth(c.method(c.global("Array"),S("isArray"),&[c.get(c.val(v_parsed_69),S("stageColors"))?])?){c.get(c.get(c.val(v_parsed_69),S("stageColors"))?,v_index_79.get())?}else{U}});
return Ok({if c.truth({let left=B(c.eq(S(c.typeof_(v_stored_80.get())),S("string")));if c.truth(left){c.method(c.val(v_colorPattern_72),S("test"),&[v_stored_80.get()])?}else{left}}){c.method(v_stored_80.get(),S("toLowerCase"),&[])?}else{v_fallback_78.get()}});
}
Ok(U)
}
// gloriousNormalizeSettings @ 212
fn v_gloriousNormalizeSettings_67(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_value_68=Cell::new(U);
store(&v_value_68,arg(args,0));
{
let v_parsed_69=c.slot(U);
let v_stageDpis_70=Cell::new(U);
let v_pollingCode_71=Cell::new(U);
let v_colorPattern_72=c.slot(U);
c.assign(v_parsed_69,{if c.truth({let left=B(c.eq(S(c.typeof_(v_value_68.get())),S("object")));if c.truth(left){B(!c.eq(v_value_68.get(),Null))}else{left}}){v_value_68.get()}else{c.obj(&[])}});
store(&v_stageDpis_70,c.method(c.get(c.load("m_glorious_index",super::m_glorious_index::init,"GLORIOUS_DEFAULT_SETTINGS")?,S("stageDpis"))?,S("map"),&[c.func(v_callback_73,false,Some(this),&[v_parsed_69])])?);
store(&v_pollingCode_71,c.call(c.global("Number"),U,&[c.get(c.val(v_parsed_69),S("pollingCode"))?])?);
c.assign(v_colorPattern_72,c.pattern("^#[0-9a-f]{6}$","i"));
return Ok(c.obj(&[(S("activeStage"),c.call(c.load("m_glorious_index",super::m_glorious_index::init,"sanitizeIndex")?,U,&[c.get(c.val(v_parsed_69),S("activeStage"))?])?),
(S("stageCount"),c.method(c.global("Math"),S("min"),&[c.method(c.global("Math"),S("max"),&[c.call(c.load("m_glorious_index",super::m_glorious_index::init,"sanitizeIndex")?,U,&[c.get(c.val(v_parsed_69),S("stageCount"))?,c.load("m_glorious_index",super::m_glorious_index::init,"GLORIOUS_MAX_STAGES")?])?,c.get(c.load("m_glorious_index",super::m_glorious_index::init,"GLORIOUS_DEFAULT_SETTINGS")?,S("stageCount"))?])?,c.load("m_glorious_index",super::m_glorious_index::init,"GLORIOUS_MAX_STAGES")?])?),
(S("stageDpis"),v_stageDpis_70.get()),
(S("stageColors"),c.method(c.load("m_glorious_index",super::m_glorious_index::init,"GLORIOUS_DEFAULT_STAGE_COLORS")?,S("map"),&[c.func(v_callback_77,false,Some(this),&[v_parsed_69,v_colorPattern_72])])?),
(S("lodMm"),{if c.truth(B(c.eq(c.get(c.val(v_parsed_69),S("lodMm"))?,c.load("m_glorious_index",super::m_glorious_index::init,"GLORIOUS_LOD_HIGH_MM")?))){c.load("m_glorious_index",super::m_glorious_index::init,"GLORIOUS_LOD_HIGH_MM")?}else{c.load("m_glorious_index",super::m_glorious_index::init,"GLORIOUS_LOD_MEDIUM_MM")?}}),
(S("debounceMs"),c.call(c.load("m_glorious_index",super::m_glorious_index::init,"gloriousSanitizeDebounce")?,U,&[{if c.truth(B(c.eq(S(c.typeof_(c.get(c.val(v_parsed_69),S("debounceMs"))?)),S("number")))){c.get(c.val(v_parsed_69),S("debounceMs"))?}else{c.get(c.load("m_glorious_index",super::m_glorious_index::init,"GLORIOUS_DEFAULT_SETTINGS")?,S("debounceMs"))?}}])?),
(S("pollingCode"),{if c.truth(c.call(c.load("m_glorious_index",super::m_glorious_index::init,"gloriousDecodePolling")?,U,&[v_pollingCode_71.get()])?){v_pollingCode_71.get()}else{c.get(c.load("m_glorious_index",super::m_glorious_index::init,"GLORIOUS_DEFAULT_SETTINGS")?,S("pollingCode"))?}})]));
}
Ok(U)
}
// sanitizeIndex @ 233
fn v_sanitizeIndex_81(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_value_82=Cell::new(U);
let v_max_83=Cell::new(U);
store(&v_value_82,arg(args,0));
let v_v_84=arg(args,1);store(&v_max_83,if v_v_84.undef(){D(c.num(c.load("m_glorious_index",super::m_glorious_index::init,"GLORIOUS_MAX_STAGES")?)-c.num(D(1.0)))}else{v_v_84});
{

return Ok({if c.truth({let left={let left={let left=B(c.eq(S(c.typeof_(v_value_82.get())),S("number")));if c.truth(left){c.method(c.global("Number"),S("isInteger"),&[v_value_82.get()])?}else{left}};if c.truth(left){B(c.cmp(v_value_82.get(),D(0.0))>=0.0)}else{left}};if c.truth(left){B(c.cmp(v_value_82.get(),v_max_83.get())<=0.0)}else{left}}){v_value_82.get()}else{D(0.0)}});
}
Ok(U)
}
