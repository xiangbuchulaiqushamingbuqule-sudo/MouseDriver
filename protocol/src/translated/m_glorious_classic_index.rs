// Native Rust port of @openmouse/protocol 0.92.0. AGPL-3.0-or-later. See tools/translate.mjs.
// glorious-classic/index.js
use crate::*;
pub(super) fn init(c:&Ctx)->R{
let this=U;
c.define("m_glorious_classic_index","packet",c.func(v_packet_1,false,None,&[]));
c.define("m_glorious_classic_index","bfr",c.func(v_bfr_2,false,None,&[]));
c.define("m_glorious_classic_index","hexToRgb",c.func(v_hexToRgb_6,false,None,&[]));
c.define("m_glorious_classic_index","gloriousClassicRateByte",c.func(v_gloriousClassicRateByte_10,false,None,&[]));
c.define("m_glorious_classic_index","buildGloriousClassicRgbPayload",c.func(v_buildGloriousClassicRgbPayload_15,false,None,&[]));
c.define("m_glorious_classic_index","buildGloriousClassicDebouncePayload",c.func(v_buildGloriousClassicDebouncePayload_45,false,None,&[]));
c.define("m_glorious_classic_index","buildGloriousClassicBatteryRequestPayload",c.func(v_buildGloriousClassicBatteryRequestPayload_51,false,None,&[]));
c.define("m_glorious_classic_index","parseGloriousClassicBatteryResponse",c.func(v_parseGloriousClassicBatteryResponse_53,false,None,&[]));
c.define("m_glorious_classic_index","buildGloriousClassicFirmwareRequestPayload",c.func(v_buildGloriousClassicFirmwareRequestPayload_61,false,None,&[]));
c.define("m_glorious_classic_index","parseGloriousClassicFirmwareResponse",c.func(v_parseGloriousClassicFirmwareResponse_63,false,None,&[]));
c.define("m_glorious_classic_index","buildGloriousClassicEnterBootloaderPayload",c.func(v_buildGloriousClassicEnterBootloaderPayload_70,false,None,&[]));
c.define("m_glorious_classic_index","buildGloriousClassicBootloaderExitPayload",c.func(v_buildGloriousClassicBootloaderExitPayload_72,false,None,&[]));
c.define("m_glorious_classic_index","buildGloriousClassicDpiStagesPayload",c.func(v_buildGloriousClassicDpiStagesPayload_74,false,None,&[]));
c.define("m_glorious_classic_index","buildGloriousClassicActiveStagePayload",c.func(v_buildGloriousClassicActiveStagePayload_88,false,None,&[]));
c.define("m_glorious_classic_index","gloriousClassicEncodePollingRate",c.func(v_gloriousClassicEncodePollingRate_93,false,None,&[]));
c.define("m_glorious_classic_index","gloriousClassicDecodePollingRate",c.func(v_gloriousClassicDecodePollingRate_99,false,None,&[]));
c.define("m_glorious_classic_index","buildGloriousClassicPollingRatePayload",c.func(v_buildGloriousClassicPollingRatePayload_105,false,None,&[]));
c.define("m_glorious_classic_index","buildGloriousClassicLiftOffPayload",c.func(v_buildGloriousClassicLiftOffPayload_108,false,None,&[]));
c.define("m_glorious_classic_index","GLORIOUS_CLASSIC_REPORT_ID",D(0.0));
c.define("m_glorious_classic_index","GLORIOUS_CLASSIC_PACKET_LENGTH",D(64.0));
c.define("m_glorious_classic_index","GLORIOUS_CLASSIC_PROFILE_DEFAULT",D(1.0));
c.define("m_glorious_classic_index","GLORIOUS_CLASSIC_DEBOUNCE_MAX_MS",D(32.0));
c.define("m_glorious_classic_index","EFFECT_IDS",c.obj(&[(S("off"),D(0.0)),
(S("glorious"),D(1.0)),
(S("cycle"),D(2.0)),
(S("pulse"),D(3.0)),
(S("solid"),D(4.0)),
(S("pulseOne"),D(5.0)),
(S("tail"),D(6.0)),
(S("rave"),D(7.0)),
(S("wave"),D(8.0))]));
c.define("m_glorious_classic_index","GLORIOUS_CLASSIC_RGB_EFFECT_OPTIONS",c.list(&[c.list(&[S("glorious"),S("Glorious")]),c.list(&[S("off"),S("LEDs off")]),c.list(&[S("cycle"),S("Cycle")]),c.list(&[S("pulse"),S("Pulse")]),c.list(&[S("solid"),S("Solid color")]),c.list(&[S("pulseOne"),S("Pulse (solid)")]),c.list(&[S("tail"),S("Tail")]),c.list(&[S("rave"),S("Rave")]),c.list(&[S("wave"),S("Wave")])]));
c.define("m_glorious_classic_index","GLORIOUS_CLASSIC_DEFAULT_RGB",c.obj(&[(S("effect"),S("glorious")),
(S("rate"),D(50.0)),
(S("colors"),c.list(&[S("#ff0000")])),
(S("profileId"),c.load("m_glorious_classic_index",super::m_glorious_classic_index::init,"GLORIOUS_CLASSIC_PROFILE_DEFAULT")?)]));
c.define("m_glorious_classic_index","STATUS_BYTE_TO_STATE",c.new_(c.global("Map"),&[c.list(&[c.list(&[D(161.0),S("Normal")]),c.list(&[D(164.0),S("Asleep")]),c.list(&[D(162.0),S("Unknown")]),c.list(&[D(160.0),S("WakingUp")]),c.list(&[D(163.0),S("Unknown")])])])?);
c.define("m_glorious_classic_index","GLORIOUS_CLASSIC_MOUSE_BOOTLOADER_PID",D(8451.0));
c.define("m_glorious_classic_index","GLORIOUS_CLASSIC_DPI_MIN",D(100.0));
c.define("m_glorious_classic_index","GLORIOUS_CLASSIC_DPI_MAX",D(19000.0));
c.define("m_glorious_classic_index","GLORIOUS_CLASSIC_DPI_STAGE_COUNT",D(4.0));
c.define("m_glorious_classic_index","GLORIOUS_CLASSIC_POLLING_RATES",c.list(&[c.list(&[D(1.0),D(1000.0)]),c.list(&[D(2.0),D(500.0)]),c.list(&[D(4.0),D(250.0)]),c.list(&[D(8.0),D(125.0)])]));
c.define("m_glorious_classic_index","GLORIOUS_CLASSIC_LOD_MEDIUM_MM",D(1.0));
c.define("m_glorious_classic_index","GLORIOUS_CLASSIC_LOD_HIGH_MM",D(2.0));
Ok(U)
}
// packet @ 29
fn v_packet_1(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.new_(c.global("Uint8Array"),&[c.load("m_glorious_classic_index",super::m_glorious_classic_index::init,"GLORIOUS_CLASSIC_PACKET_LENGTH")?])?);
}
Ok(U)
}
// bfr @ 36
fn v_bfr_2(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_body_3=Cell::new(U);
let v_bufferIndex_4=Cell::new(U);
let v_value_5=Cell::new(U);
store(&v_body_3,arg(args,0));
store(&v_bufferIndex_4,arg(args,1));
store(&v_value_5,arg(args,2));
{

let _={let obj=v_body_3.get();let key=D(c.num(v_bufferIndex_4.get())-c.num(D(1.0)));c.set(obj,key,D((c.int(v_value_5.get())&c.int(D(255.0)))as f64))?};
}
Ok(U)
}
// hexToRgb @ 67
fn v_hexToRgb_6(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_hex_7=Cell::new(U);
store(&v_hex_7,arg(args,0));
{
let v_match_8=Cell::new(U);
let v_value_9=Cell::new(U);
store(&v_match_8,c.method(c.pattern("^#?([0-9a-f]{6})$","i"),S("exec"),&[c.method(v_hex_7.get(),S("trim"),&[])?])?);
store(&v_value_9,{if c.truth(v_match_8.get()){c.get(v_match_8.get(),D(1.0))?}else{S("ff0000")}});
return Ok(c.list(&[c.method(c.global("Number"),S("parseInt"),&[c.method(v_value_9.get(),S("slice"),&[D(0.0),D(2.0)])?,D(16.0)])?,c.method(c.global("Number"),S("parseInt"),&[c.method(v_value_9.get(),S("slice"),&[D(2.0),D(4.0)])?,D(16.0)])?,c.method(c.global("Number"),S("parseInt"),&[c.method(v_value_9.get(),S("slice"),&[D(4.0),D(6.0)])?,D(16.0)])?]));
}
Ok(U)
}
// gloriousClassicRateByte @ 80
fn v_gloriousClassicRateByte_10(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_rate_11=Cell::new(U);
let v_effect_12=Cell::new(U);
store(&v_rate_11,arg(args,0));
store(&v_effect_12,arg(args,1));
{
let v_clamped_13=Cell::new(U);
let v_id_14=Cell::new(U);
store(&v_clamped_13,c.method(c.global("Math"),S("max"),&[D(0.0),c.method(c.global("Math"),S("min"),&[D(100.0),c.method(c.global("Math"),S("round"),&[v_rate_11.get()])?])?])?);
store(&v_id_14,c.get(c.load("m_glorious_classic_index",super::m_glorious_classic_index::init,"EFFECT_IDS")?,v_effect_12.get())?);
return Ok({if c.truth({let left=B(c.eq(v_id_14.get(),c.get(c.load("m_glorious_classic_index",super::m_glorious_classic_index::init,"EFFECT_IDS")?,S("rave"))?));if !c.truth(left){B(c.eq(v_id_14.get(),c.get(c.load("m_glorious_classic_index",super::m_glorious_classic_index::init,"EFFECT_IDS")?,S("wave"))?))}else{left}}){D(c.num(D(c.num(D(105.0))-c.num(v_clamped_13.get())))*c.num(D(2.0)))}else{c.method(c.global("Math"),S("floor"),&[D(c.num(D(c.num(D(105.0))-c.num(v_clamped_13.get())))/c.num(D(5.0)))])?}});
}
Ok(U)
}
// callback @ 123
fn v_callback_24(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_body_17=caps[0];
let v_r_25=Cell::new(U);
let v_g_26=Cell::new(U);
let v_b_27=Cell::new(U);
let v_index_28=Cell::new(U);
let v_v_29=arg(args,0);store(&v_r_25,c.get(v_v_29,D(0.0))?);store(&v_g_26,c.get(v_v_29,D(1.0))?);store(&v_b_27,c.get(v_v_29,D(2.0))?);
store(&v_index_28,arg(args,1));
{

let _=c.call(c.load("m_glorious_classic_index",super::m_glorious_classic_index::init,"bfr")?,U,&[c.val(v_body_17),c.add(D(12.0),D(c.num(v_index_28.get())*c.num(D(3.0)))),v_r_25.get()])?;
let _=c.call(c.load("m_glorious_classic_index",super::m_glorious_classic_index::init,"bfr")?,U,&[c.val(v_body_17),c.add(D(13.0),D(c.num(v_index_28.get())*c.num(D(3.0)))),v_g_26.get()])?;
let _=c.call(c.load("m_glorious_classic_index",super::m_glorious_classic_index::init,"bfr")?,U,&[c.val(v_body_17),c.add(D(14.0),D(c.num(v_index_28.get())*c.num(D(3.0)))),v_b_27.get()])?;
}
Ok(U)
}
// callback @ 155
fn v_callback_39(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_body_17=caps[0];
let v_r_40=Cell::new(U);
let v_g_41=Cell::new(U);
let v_b_42=Cell::new(U);
let v_index_43=Cell::new(U);
let v_v_44=arg(args,0);store(&v_r_40,c.get(v_v_44,D(0.0))?);store(&v_g_41,c.get(v_v_44,D(1.0))?);store(&v_b_42,c.get(v_v_44,D(2.0))?);
store(&v_index_43,arg(args,1));
{

let _=c.call(c.load("m_glorious_classic_index",super::m_glorious_classic_index::init,"bfr")?,U,&[c.val(v_body_17),c.add(D(12.0),D(c.num(v_index_43.get())*c.num(D(3.0)))),v_r_40.get()])?;
let _=c.call(c.load("m_glorious_classic_index",super::m_glorious_classic_index::init,"bfr")?,U,&[c.val(v_body_17),c.add(D(13.0),D(c.num(v_index_43.get())*c.num(D(3.0)))),v_g_41.get()])?;
let _=c.call(c.load("m_glorious_classic_index",super::m_glorious_classic_index::init,"bfr")?,U,&[c.val(v_body_17),c.add(D(14.0),D(c.num(v_index_43.get())*c.num(D(3.0)))),v_b_42.get()])?;
}
Ok(U)
}
// buildGloriousClassicRgbPayload @ 95
fn v_buildGloriousClassicRgbPayload_15(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_rgb_16=Cell::new(U);
store(&v_rgb_16,arg(args,0));
{
let v_body_17=c.slot(U);
let v_profileId_18=Cell::new(U);
let v_id_19=Cell::new(U);
let v_rateByte_20=Cell::new(U);
let v_rgbColors_21=Cell::new(U);
c.assign(v_body_17,c.call(c.load("m_glorious_classic_index",super::m_glorious_classic_index::init,"packet")?,U,&[])?);
store(&v_profileId_18,{let left=c.get(v_rgb_16.get(),S("profileId"))?;if left.nil(){c.load("m_glorious_classic_index",super::m_glorious_classic_index::init,"GLORIOUS_CLASSIC_PROFILE_DEFAULT")?}else{left}});
store(&v_id_19,c.get(c.load("m_glorious_classic_index",super::m_glorious_classic_index::init,"EFFECT_IDS")?,c.get(v_rgb_16.get(),S("effect"))?)?);
store(&v_rateByte_20,c.call(c.load("m_glorious_classic_index",super::m_glorious_classic_index::init,"gloriousClassicRateByte")?,U,&[c.get(v_rgb_16.get(),S("rate"))?,c.get(v_rgb_16.get(),S("effect"))?])?);
store(&v_rgbColors_21,c.method(c.get(v_rgb_16.get(),S("colors"))?,S("map"),&[c.load("m_glorious_classic_index",super::m_glorious_classic_index::init,"hexToRgb")?])?);
let _=c.call(c.load("m_glorious_classic_index",super::m_glorious_classic_index::init,"bfr")?,U,&[c.val(v_body_17),D(3.0),D(2.0)])?;
let _=c.call(c.load("m_glorious_classic_index",super::m_glorious_classic_index::init,"bfr")?,U,&[c.val(v_body_17),D(5.0),D(2.0)])?;
let _=c.call(c.load("m_glorious_classic_index",super::m_glorious_classic_index::init,"bfr")?,U,&[c.val(v_body_17),D(7.0),v_profileId_18.get()])?;
let _=c.call(c.load("m_glorious_classic_index",super::m_glorious_classic_index::init,"bfr")?,U,&[c.val(v_body_17),D(8.0),D(255.0)])?;
let _=c.call(c.load("m_glorious_classic_index",super::m_glorious_classic_index::init,"bfr")?,U,&[c.val(v_body_17),D(9.0),v_id_19.get()])?;
'v_switch_22:{let disc=c.get(v_rgb_16.get(),S("effect"))?;let start=if c.eq(disc,S("off")){0}else if c.eq(disc,S("glorious")){1}else if c.eq(disc,S("cycle")){2}else if c.eq(disc,S("pulse")){3}else if c.eq(disc,S("solid")){4}else if c.eq(disc,S("pulseOne")){5}else if c.eq(disc,S("tail")){6}else if c.eq(disc,S("rave")){7}else if c.eq(disc,S("wave")){8}else {9};if start<=0 {let _=c.call(c.load("m_glorious_classic_index",super::m_glorious_classic_index::init,"bfr")?,U,&[c.val(v_body_17),D(4.0),D(5.0)])?;
break 'v_switch_22;}
if start<=1 {let _=c.call(c.load("m_glorious_classic_index",super::m_glorious_classic_index::init,"bfr")?,U,&[c.val(v_body_17),D(4.0),D(5.0)])?;
let _=c.call(c.load("m_glorious_classic_index",super::m_glorious_classic_index::init,"bfr")?,U,&[c.val(v_body_17),D(11.0),v_rateByte_20.get()])?;
break 'v_switch_22;}
if start<=2 {let _=c.call(c.load("m_glorious_classic_index",super::m_glorious_classic_index::init,"bfr")?,U,&[c.val(v_body_17),D(4.0),D(5.0)])?;
let _=c.call(c.load("m_glorious_classic_index",super::m_glorious_classic_index::init,"bfr")?,U,&[c.val(v_body_17),D(11.0),v_rateByte_20.get()])?;
let _=c.call(c.load("m_glorious_classic_index",super::m_glorious_classic_index::init,"bfr")?,U,&[c.val(v_body_17),D(12.0),D(255.0)])?;
break 'v_switch_22;}
if start<=3 {{
let v_colors_23=Cell::new(U);
store(&v_colors_23,c.method(v_rgbColors_21.get(),S("slice"),&[D(0.0),D(6.0)])?);
let _=c.call(c.load("m_glorious_classic_index",super::m_glorious_classic_index::init,"bfr")?,U,&[c.val(v_body_17),D(4.0),c.add(D(c.num(c.get(v_colors_23.get(),S("length"))?)*c.num(D(3.0))),D(5.0))])?;
let _=c.call(c.load("m_glorious_classic_index",super::m_glorious_classic_index::init,"bfr")?,U,&[c.val(v_body_17),D(11.0),v_rateByte_20.get()])?;
let _=c.method(v_colors_23.get(),S("forEach"),&[c.func(v_callback_24,false,Some(this),&[v_body_17])])?;
break 'v_switch_22;
}}
if start<=4 {{
let v_r_30=Cell::new(U);
let v_g_31=Cell::new(U);
let v_b_32=Cell::new(U);
let _=c.call(c.load("m_glorious_classic_index",super::m_glorious_classic_index::init,"bfr")?,U,&[c.val(v_body_17),D(4.0),D(8.0)])?;
let v_v_33={let left=c.get(v_rgbColors_21.get(),D(0.0))?;if left.nil(){c.list(&[D(255.0),D(0.0),D(0.0)])}else{left}};store(&v_r_30,c.get(v_v_33,D(0.0))?);store(&v_g_31,c.get(v_v_33,D(1.0))?);store(&v_b_32,c.get(v_v_33,D(2.0))?);
let _=c.call(c.load("m_glorious_classic_index",super::m_glorious_classic_index::init,"bfr")?,U,&[c.val(v_body_17),D(12.0),v_r_30.get()])?;
let _=c.call(c.load("m_glorious_classic_index",super::m_glorious_classic_index::init,"bfr")?,U,&[c.val(v_body_17),D(13.0),v_g_31.get()])?;
let _=c.call(c.load("m_glorious_classic_index",super::m_glorious_classic_index::init,"bfr")?,U,&[c.val(v_body_17),D(14.0),v_b_32.get()])?;
break 'v_switch_22;
}}
if start<=5 {{
let v_r_34=Cell::new(U);
let v_g_35=Cell::new(U);
let v_b_36=Cell::new(U);
let _=c.call(c.load("m_glorious_classic_index",super::m_glorious_classic_index::init,"bfr")?,U,&[c.val(v_body_17),D(4.0),D(8.0)])?;
let _=c.call(c.load("m_glorious_classic_index",super::m_glorious_classic_index::init,"bfr")?,U,&[c.val(v_body_17),D(11.0),v_rateByte_20.get()])?;
let v_v_37={let left=c.get(v_rgbColors_21.get(),D(0.0))?;if left.nil(){c.list(&[D(255.0),D(0.0),D(0.0)])}else{left}};store(&v_r_34,c.get(v_v_37,D(0.0))?);store(&v_g_35,c.get(v_v_37,D(1.0))?);store(&v_b_36,c.get(v_v_37,D(2.0))?);
let _=c.call(c.load("m_glorious_classic_index",super::m_glorious_classic_index::init,"bfr")?,U,&[c.val(v_body_17),D(12.0),v_r_34.get()])?;
let _=c.call(c.load("m_glorious_classic_index",super::m_glorious_classic_index::init,"bfr")?,U,&[c.val(v_body_17),D(13.0),v_g_35.get()])?;
let _=c.call(c.load("m_glorious_classic_index",super::m_glorious_classic_index::init,"bfr")?,U,&[c.val(v_body_17),D(14.0),v_b_36.get()])?;
break 'v_switch_22;
}}
if start<=6 {let _=c.call(c.load("m_glorious_classic_index",super::m_glorious_classic_index::init,"bfr")?,U,&[c.val(v_body_17),D(4.0),D(5.0)])?;
let _=c.call(c.load("m_glorious_classic_index",super::m_glorious_classic_index::init,"bfr")?,U,&[c.val(v_body_17),D(11.0),v_rateByte_20.get()])?;
break 'v_switch_22;}
if start<=7 {{
let v_colors_38=Cell::new(U);
store(&v_colors_38,c.method(v_rgbColors_21.get(),S("slice"),&[D(0.0),D(2.0)])?);
let _=c.call(c.load("m_glorious_classic_index",super::m_glorious_classic_index::init,"bfr")?,U,&[c.val(v_body_17),D(4.0),c.add(D(c.num(c.get(v_colors_38.get(),S("length"))?)*c.num(D(3.0))),D(5.0))])?;
let _=c.call(c.load("m_glorious_classic_index",super::m_glorious_classic_index::init,"bfr")?,U,&[c.val(v_body_17),D(11.0),v_rateByte_20.get()])?;
let _=c.method(v_colors_38.get(),S("forEach"),&[c.func(v_callback_39,false,Some(this),&[v_body_17])])?;
break 'v_switch_22;
}}
if start<=8 {let _=c.call(c.load("m_glorious_classic_index",super::m_glorious_classic_index::init,"bfr")?,U,&[c.val(v_body_17),D(4.0),D(5.0)])?;
let _=c.call(c.load("m_glorious_classic_index",super::m_glorious_classic_index::init,"bfr")?,U,&[c.val(v_body_17),D(11.0),v_rateByte_20.get()])?;
break 'v_switch_22;}}
return Ok(c.val(v_body_17));
}
Ok(U)
}
// buildGloriousClassicDebouncePayload @ 173
fn v_buildGloriousClassicDebouncePayload_45(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_milliseconds_46=Cell::new(U);
let v_profileId_47=Cell::new(U);
store(&v_milliseconds_46,arg(args,0));
let v_v_48=arg(args,1);store(&v_profileId_47,if v_v_48.undef(){c.load("m_glorious_classic_index",super::m_glorious_classic_index::init,"GLORIOUS_CLASSIC_PROFILE_DEFAULT")?}else{v_v_48});
{
let v_clamped_49=Cell::new(U);
let v_body_50=Cell::new(U);
store(&v_clamped_49,c.method(c.global("Math"),S("max"),&[D(0.0),c.method(c.global("Math"),S("min"),&[c.load("m_glorious_classic_index",super::m_glorious_classic_index::init,"GLORIOUS_CLASSIC_DEBOUNCE_MAX_MS")?,c.method(c.global("Math"),S("round"),&[v_milliseconds_46.get()])?])?])?);
store(&v_body_50,c.call(c.load("m_glorious_classic_index",super::m_glorious_classic_index::init,"packet")?,U,&[])?);
let _=c.call(c.load("m_glorious_classic_index",super::m_glorious_classic_index::init,"bfr")?,U,&[v_body_50.get(),D(3.0),D(2.0)])?;
let _=c.call(c.load("m_glorious_classic_index",super::m_glorious_classic_index::init,"bfr")?,U,&[v_body_50.get(),D(4.0),D(1.0)])?;
let _=c.call(c.load("m_glorious_classic_index",super::m_glorious_classic_index::init,"bfr")?,U,&[v_body_50.get(),D(6.0),D(8.0)])?;
let _=c.call(c.load("m_glorious_classic_index",super::m_glorious_classic_index::init,"bfr")?,U,&[v_body_50.get(),D(7.0),v_profileId_47.get()])?;
let _=c.call(c.load("m_glorious_classic_index",super::m_glorious_classic_index::init,"bfr")?,U,&[v_body_50.get(),D(8.0),v_clamped_49.get()])?;
return Ok(v_body_50.get());
}
Ok(U)
}
// buildGloriousClassicBatteryRequestPayload @ 187
fn v_buildGloriousClassicBatteryRequestPayload_51(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_body_52=Cell::new(U);
store(&v_body_52,c.call(c.load("m_glorious_classic_index",super::m_glorious_classic_index::init,"packet")?,U,&[])?);
let _=c.call(c.load("m_glorious_classic_index",super::m_glorious_classic_index::init,"bfr")?,U,&[v_body_52.get(),D(3.0),D(2.0)])?;
let _=c.call(c.load("m_glorious_classic_index",super::m_glorious_classic_index::init,"bfr")?,U,&[v_body_52.get(),D(4.0),D(2.0)])?;
let _=c.call(c.load("m_glorious_classic_index",super::m_glorious_classic_index::init,"bfr")?,U,&[v_body_52.get(),D(6.0),D(131.0)])?;
return Ok(v_body_52.get());
}
Ok(U)
}
// parseGloriousClassicBatteryResponse @ 206
fn v_parseGloriousClassicBatteryResponse_53(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_body_54=Cell::new(U);
store(&v_body_54,arg(args,0));
{
let v_statusByte_55=Cell::new(U);
let v_echo_56=Cell::new(U);
let v_charging_57=Cell::new(U);
let v_rawPercent_58=Cell::new(U);
let v_state_59=Cell::new(U);
let v_percent_60=Cell::new(U);
store(&v_statusByte_55,c.get(v_body_54.get(),D(0.0))?);
store(&v_echo_56,c.get(v_body_54.get(),D(5.0))?);
store(&v_charging_57,B(c.eq(c.get(v_body_54.get(),D(6.0))?,D(1.0))));
store(&v_rawPercent_58,c.get(v_body_54.get(),D(7.0))?);
if c.truth(B(!c.eq(v_echo_56.get(),D(131.0)))){return Ok(c.obj(&[(S("state"),S("Unknown")),
(S("percent"),Null),
(S("charging"),B(false))]));}
store(&v_state_59,{let left=c.method(c.load("m_glorious_classic_index",super::m_glorious_classic_index::init,"STATUS_BYTE_TO_STATE")?,S("get"),&[v_statusByte_55.get()])?;if left.nil(){S("Unknown")}else{left}});
if c.truth(B(!c.eq(v_state_59.get(),S("Normal")))){return Ok(c.obj(&[(S("state"),v_state_59.get()),
(S("percent"),Null),
(S("charging"),B(false))]));}
store(&v_percent_60,{if c.truth(B(c.eq(v_rawPercent_58.get(),D(0.0)))){D(1.0)}else{v_rawPercent_58.get()}});
return Ok(c.obj(&[(S("state"),v_state_59.get()),
(S("percent"),{if c.truth({let left=B(c.cmp(v_percent_60.get(),D(0.0))>0.0);if c.truth(left){B(c.cmp(v_percent_60.get(),D(100.0))<=0.0)}else{left}}){v_percent_60.get()}else{Null}}),
(S("charging"),v_charging_57.get())]));
}
Ok(U)
}
// buildGloriousClassicFirmwareRequestPayload @ 231
fn v_buildGloriousClassicFirmwareRequestPayload_61(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_body_62=Cell::new(U);
store(&v_body_62,c.call(c.load("m_glorious_classic_index",super::m_glorious_classic_index::init,"packet")?,U,&[])?);
let _=c.call(c.load("m_glorious_classic_index",super::m_glorious_classic_index::init,"bfr")?,U,&[v_body_62.get(),D(4.0),D(6.0)])?;
let _=c.call(c.load("m_glorious_classic_index",super::m_glorious_classic_index::init,"bfr")?,U,&[v_body_62.get(),D(6.0),D(129.0)])?;
return Ok(v_body_62.get());
}
Ok(U)
}
// parseGloriousClassicFirmwareResponse @ 244
fn v_parseGloriousClassicFirmwareResponse_63(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_body_64=Cell::new(U);
store(&v_body_64,arg(args,0));
{
let v_major_65=Cell::new(U);
let v_minor_66=Cell::new(U);
let v_patch_67=Cell::new(U);
let v_build_68=Cell::new(U);
let v_productId_69=Cell::new(U);
if c.truth({let left={let left=B(c.cmp(c.get(v_body_64.get(),S("length"))?,D(12.0))<0.0);if !c.truth(left){B(!c.eq(c.get(v_body_64.get(),D(0.0))?,D(161.0)))}else{left}};if !c.truth(left){B(!c.eq(c.get(v_body_64.get(),D(5.0))?,D(129.0)))}else{left}}){return Ok(Null);}
store(&v_major_65,c.get(v_body_64.get(),D(6.0))?);
store(&v_minor_66,c.get(v_body_64.get(),D(7.0))?);
store(&v_patch_67,c.get(v_body_64.get(),D(8.0))?);
store(&v_build_68,c.get(v_body_64.get(),D(9.0))?);
store(&v_productId_69,{let left=D((c.int(D((c.int(c.get(v_body_64.get(),D(10.0))?)<<(c.int(D(8.0))&31))as f64))|c.int(c.get(v_body_64.get(),D(11.0))?))as f64);if !c.truth(left){Null}else{left}});
return Ok(c.obj(&[(S("version"),c.concat(&[S(""),v_major_65.get(),S("."),v_minor_66.get(),S("."),v_patch_67.get(),S("."),v_build_68.get(),S("")])),
(S("major"),v_major_65.get()),
(S("minor"),v_minor_66.get()),
(S("patch"),v_patch_67.get()),
(S("build"),v_build_68.get()),
(S("productId"),v_productId_69.get())]));
}
Ok(U)
}
// buildGloriousClassicEnterBootloaderPayload @ 272
fn v_buildGloriousClassicEnterBootloaderPayload_70(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_body_71=Cell::new(U);
store(&v_body_71,c.call(c.load("m_glorious_classic_index",super::m_glorious_classic_index::init,"packet")?,U,&[])?);
let _=c.call(c.load("m_glorious_classic_index",super::m_glorious_classic_index::init,"bfr")?,U,&[v_body_71.get(),D(4.0),D(1.0)])?;
let _=c.call(c.load("m_glorious_classic_index",super::m_glorious_classic_index::init,"bfr")?,U,&[v_body_71.get(),D(7.0),D(176.0)])?;
return Ok(v_body_71.get());
}
Ok(U)
}
// buildGloriousClassicBootloaderExitPayload @ 283
fn v_buildGloriousClassicBootloaderExitPayload_72(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_body_73=Cell::new(U);
store(&v_body_73,c.call(c.load("m_glorious_classic_index",super::m_glorious_classic_index::init,"packet")?,U,&[])?);
let _=c.call(c.load("m_glorious_classic_index",super::m_glorious_classic_index::init,"bfr")?,U,&[v_body_73.get(),D(4.0),D(1.0)])?;
let _=c.call(c.load("m_glorious_classic_index",super::m_glorious_classic_index::init,"bfr")?,U,&[v_body_73.get(),D(5.0),D(176.0)])?;
let _=c.call(c.load("m_glorious_classic_index",super::m_glorious_classic_index::init,"bfr")?,U,&[v_body_73.get(),D(6.0),D(4.0)])?;
let _=c.call(c.load("m_glorious_classic_index",super::m_glorious_classic_index::init,"bfr")?,U,&[v_body_73.get(),D(7.0),D(1.0)])?;
return Ok(v_body_73.get());
}
Ok(U)
}
// callback @ 306
fn v_callback_80(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_dpi_81=Cell::new(U);
store(&v_dpi_81,arg(args,0));
Ok(c.method(c.global("Math"),S("max"),&[c.load("m_glorious_classic_index",super::m_glorious_classic_index::init,"GLORIOUS_CLASSIC_DPI_MIN")?,c.method(c.global("Math"),S("min"),&[c.load("m_glorious_classic_index",super::m_glorious_classic_index::init,"GLORIOUS_CLASSIC_DPI_MAX")?,c.method(c.global("Math"),S("round"),&[v_dpi_81.get()])?])?])?)
}
// callback @ 314
fn v_callback_82(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_body_79=caps[0];
let v_dpi_83=Cell::new(U);
let v_index_84=Cell::new(U);
store(&v_dpi_83,arg(args,0));
store(&v_index_84,arg(args,1));
{
let v_hi_85=Cell::new(U);
let v_lo_86=Cell::new(U);
let v_base_87=Cell::new(U);
store(&v_hi_85,D((c.int(D((c.int(v_dpi_83.get())>>(c.int(D(8.0))&31))as f64))&c.int(D(255.0)))as f64));
store(&v_lo_86,D((c.int(v_dpi_83.get())&c.int(D(255.0)))as f64));
store(&v_base_87,c.add(D(9.0),D(c.num(D(4.0))*c.num(v_index_84.get()))));
let _=c.call(c.load("m_glorious_classic_index",super::m_glorious_classic_index::init,"bfr")?,U,&[c.val(v_body_79),v_base_87.get(),v_hi_85.get()])?;
let _=c.call(c.load("m_glorious_classic_index",super::m_glorious_classic_index::init,"bfr")?,U,&[c.val(v_body_79),c.add(v_base_87.get(),D(1.0)),v_lo_86.get()])?;
let _=c.call(c.load("m_glorious_classic_index",super::m_glorious_classic_index::init,"bfr")?,U,&[c.val(v_body_79),c.add(v_base_87.get(),D(2.0)),v_hi_85.get()])?;
let _=c.call(c.load("m_glorious_classic_index",super::m_glorious_classic_index::init,"bfr")?,U,&[c.val(v_body_79),c.add(v_base_87.get(),D(3.0)),v_lo_86.get()])?;
}
Ok(U)
}
// buildGloriousClassicDpiStagesPayload @ 305
fn v_buildGloriousClassicDpiStagesPayload_74(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_stages_75=Cell::new(U);
let v_profileId_76=Cell::new(U);
store(&v_stages_75,arg(args,0));
let v_v_77=arg(args,1);store(&v_profileId_76,if v_v_77.undef(){c.load("m_glorious_classic_index",super::m_glorious_classic_index::init,"GLORIOUS_CLASSIC_PROFILE_DEFAULT")?}else{v_v_77});
{
let v_clamped_78=Cell::new(U);
let v_body_79=c.slot(U);
store(&v_clamped_78,c.method(v_stages_75.get(),S("map"),&[c.func(v_callback_80,false,Some(this),&[])])?);
c.assign(v_body_79,c.call(c.load("m_glorious_classic_index",super::m_glorious_classic_index::init,"packet")?,U,&[])?);
let _=c.call(c.load("m_glorious_classic_index",super::m_glorious_classic_index::init,"bfr")?,U,&[c.val(v_body_79),D(3.0),D(2.0)])?;
let _=c.call(c.load("m_glorious_classic_index",super::m_glorious_classic_index::init,"bfr")?,U,&[c.val(v_body_79),D(4.0),D(18.0)])?;
let _=c.call(c.load("m_glorious_classic_index",super::m_glorious_classic_index::init,"bfr")?,U,&[c.val(v_body_79),D(5.0),D(1.0)])?;
let _=c.call(c.load("m_glorious_classic_index",super::m_glorious_classic_index::init,"bfr")?,U,&[c.val(v_body_79),D(6.0),D(1.0)])?;
let _=c.call(c.load("m_glorious_classic_index",super::m_glorious_classic_index::init,"bfr")?,U,&[c.val(v_body_79),D(7.0),v_profileId_76.get()])?;
let _=c.call(c.load("m_glorious_classic_index",super::m_glorious_classic_index::init,"bfr")?,U,&[c.val(v_body_79),D(8.0),c.get(v_clamped_78.get(),S("length"))?])?;
let _=c.method(v_clamped_78.get(),S("forEach"),&[c.func(v_callback_82,false,Some(this),&[v_body_79])])?;
return Ok(c.val(v_body_79));
}
Ok(U)
}
// buildGloriousClassicActiveStagePayload @ 326
fn v_buildGloriousClassicActiveStagePayload_88(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_stageId_89=Cell::new(U);
let v_profileId_90=Cell::new(U);
store(&v_stageId_89,arg(args,0));
let v_v_91=arg(args,1);store(&v_profileId_90,if v_v_91.undef(){c.load("m_glorious_classic_index",super::m_glorious_classic_index::init,"GLORIOUS_CLASSIC_PROFILE_DEFAULT")?}else{v_v_91});
{
let v_body_92=Cell::new(U);
store(&v_body_92,c.call(c.load("m_glorious_classic_index",super::m_glorious_classic_index::init,"packet")?,U,&[])?);
let _=c.call(c.load("m_glorious_classic_index",super::m_glorious_classic_index::init,"bfr")?,U,&[v_body_92.get(),D(3.0),D(2.0)])?;
let _=c.call(c.load("m_glorious_classic_index",super::m_glorious_classic_index::init,"bfr")?,U,&[v_body_92.get(),D(4.0),D(2.0)])?;
let _=c.call(c.load("m_glorious_classic_index",super::m_glorious_classic_index::init,"bfr")?,U,&[v_body_92.get(),D(5.0),D(1.0)])?;
let _=c.call(c.load("m_glorious_classic_index",super::m_glorious_classic_index::init,"bfr")?,U,&[v_body_92.get(),D(6.0),D(2.0)])?;
let _=c.call(c.load("m_glorious_classic_index",super::m_glorious_classic_index::init,"bfr")?,U,&[v_body_92.get(),D(7.0),v_profileId_90.get()])?;
let _=c.call(c.load("m_glorious_classic_index",super::m_glorious_classic_index::init,"bfr")?,U,&[v_body_92.get(),D(8.0),v_stageId_89.get()])?;
return Ok(v_body_92.get());
}
Ok(U)
}
// callback @ 349
fn v_callback_96(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_hertz_94=caps[0];
let v_hz_97=Cell::new(U);
let v_v_98=arg(args,0);store(&v_hz_97,c.get(v_v_98,D(1.0))?);
Ok(B(c.eq(v_hz_97.get(),c.val(v_hertz_94))))
}
// gloriousClassicEncodePollingRate @ 348
fn v_gloriousClassicEncodePollingRate_93(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_hertz_94=c.slot(U);
c.assign(v_hertz_94,arg(args,0));
{

return Ok({let left='v_opt_95: {c.get({let optional=c.method(c.load("m_glorious_classic_index",super::m_glorious_classic_index::init,"GLORIOUS_CLASSIC_POLLING_RATES")?,S("find"),&[c.func(v_callback_96,false,Some(this),&[v_hertz_94])])?;if optional.nil(){break 'v_opt_95 U;}optional},D(0.0))?};if left.nil(){Null}else{left}});
}
Ok(U)
}
// callback @ 352
fn v_callback_102(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_ms_100=caps[0];
let v_interval_103=Cell::new(U);
let v_v_104=arg(args,0);store(&v_interval_103,c.get(v_v_104,D(0.0))?);
Ok(B(c.eq(v_interval_103.get(),c.val(v_ms_100))))
}
// gloriousClassicDecodePollingRate @ 351
fn v_gloriousClassicDecodePollingRate_99(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_ms_100=c.slot(U);
c.assign(v_ms_100,arg(args,0));
{

return Ok({let left='v_opt_101: {c.get({let optional=c.method(c.load("m_glorious_classic_index",super::m_glorious_classic_index::init,"GLORIOUS_CLASSIC_POLLING_RATES")?,S("find"),&[c.func(v_callback_102,false,Some(this),&[v_ms_100])])?;if optional.nil(){break 'v_opt_101 U;}optional},D(1.0))?};if left.nil(){Null}else{left}});
}
Ok(U)
}
// buildGloriousClassicPollingRatePayload @ 354
fn v_buildGloriousClassicPollingRatePayload_105(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_intervalMs_106=Cell::new(U);
store(&v_intervalMs_106,arg(args,0));
{
let v_body_107=Cell::new(U);
store(&v_body_107,c.call(c.load("m_glorious_classic_index",super::m_glorious_classic_index::init,"packet")?,U,&[])?);
let _=c.call(c.load("m_glorious_classic_index",super::m_glorious_classic_index::init,"bfr")?,U,&[v_body_107.get(),D(3.0),D(2.0)])?;
let _=c.call(c.load("m_glorious_classic_index",super::m_glorious_classic_index::init,"bfr")?,U,&[v_body_107.get(),D(4.0),D(1.0)])?;
let _=c.call(c.load("m_glorious_classic_index",super::m_glorious_classic_index::init,"bfr")?,U,&[v_body_107.get(),D(5.0),D(1.0)])?;
let _=c.call(c.load("m_glorious_classic_index",super::m_glorious_classic_index::init,"bfr")?,U,&[v_body_107.get(),D(7.0),v_intervalMs_106.get()])?;
return Ok(v_body_107.get());
}
Ok(U)
}
// buildGloriousClassicLiftOffPayload @ 369
fn v_buildGloriousClassicLiftOffPayload_108(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_millimetres_109=Cell::new(U);
store(&v_millimetres_109,arg(args,0));
{
let v_body_110=Cell::new(U);
store(&v_body_110,c.call(c.load("m_glorious_classic_index",super::m_glorious_classic_index::init,"packet")?,U,&[])?);
let _=c.call(c.load("m_glorious_classic_index",super::m_glorious_classic_index::init,"bfr")?,U,&[v_body_110.get(),D(3.0),D(2.0)])?;
let _=c.call(c.load("m_glorious_classic_index",super::m_glorious_classic_index::init,"bfr")?,U,&[v_body_110.get(),D(4.0),D(1.0)])?;
let _=c.call(c.load("m_glorious_classic_index",super::m_glorious_classic_index::init,"bfr")?,U,&[v_body_110.get(),D(5.0),D(1.0)])?;
let _=c.call(c.load("m_glorious_classic_index",super::m_glorious_classic_index::init,"bfr")?,U,&[v_body_110.get(),D(6.0),D(7.0)])?;
let _=c.call(c.load("m_glorious_classic_index",super::m_glorious_classic_index::init,"bfr")?,U,&[v_body_110.get(),D(7.0),D(c.num(v_millimetres_109.get())-c.num(D(1.0)))])?;
return Ok(v_body_110.get());
}
Ok(U)
}
