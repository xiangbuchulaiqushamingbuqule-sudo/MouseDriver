// Native Rust port of @openmouse/protocol 0.92.0. AGPL-3.0-or-later. See tools/translate.mjs.
// corsair/index.js
use crate::*;
pub(super) fn init(c:&Ctx)->R{
let this=U;
c.define("m_corsair_index","corsairDevice",c.func(v_corsairDevice_1,false,None,&[]));
c.define("m_corsair_index","corsairPacket",c.func(v_corsairPacket_4,false,None,&[]));
c.define("m_corsair_index","corsairFormatVersion",c.func(v_corsairFormatVersion_7,false,None,&[]));
c.define("m_corsair_index","corsairEnabledStages",c.func(v_corsairEnabledStages_9,false,None,&[]));
c.define("m_corsair_index","corsairIsEcho",c.func(v_corsairIsEcho_16,false,None,&[]));
c.define("m_corsair_index","corsairRgbHex",c.func(v_corsairRgbHex_19,false,None,&[]));
c.define("m_corsair_index","corsairParseRgbHex",c.func(v_corsairParseRgbHex_23,false,None,&[]));
c.define("m_corsair_index","corsairLiftName",c.func(v_corsairLiftName_27,false,None,&[]));
c.define("m_corsair_index","stageIndex",c.func(v_stageIndex_29,false,None,&[]));
c.define("m_corsair_index","dpiValue",c.func(v_dpiValue_31,false,None,&[]));
c.define("m_corsair_index","byteValue",c.func(v_byteValue_33,false,None,&[]));
c.define("m_corsair_index","requireLength",c.func(v_requireLength_35,false,None,&[]));
c.define("m_corsair_index","u16le",c.func(v_u16le_39,false,None,&[]));
c.define("m_corsair_index","u16be",c.func(v_u16be_42,false,None,&[]));
c.define("m_corsair_index","CORSAIR_VENDOR_ID",D(6940.0));
c.define("m_corsair_index","CORSAIR_USAGE_PAGE",D(65474.0));
c.define("m_corsair_index","CORSAIR_CONFIG_USAGE",D(4.0));
c.define("m_corsair_index","CORSAIR_REPORT_ID",D(0.0));
c.define("m_corsair_index","CORSAIR_PACKET_SIZE",D(64.0));
c.define("m_corsair_index","CORSAIR_NIGHTSWORD_PRODUCT_ID",D(7004.0));
c.define("m_corsair_index","CORSAIR_IRONCLAW_PRODUCT_ID",D(7005.0));
c.define("m_corsair_index","CORSAIR_PRODUCTS",c.new_(c.global("Map"),&[c.list(&[c.list(&[c.load("m_corsair_index",super::m_corsair_index::init,"CORSAIR_NIGHTSWORD_PRODUCT_ID")?,c.obj(&[(S("name"),S("NIGHTSWORD RGB")),
(S("dpiMax"),D(18000.0)),
(S("dpiStep"),D(1.0)),
(S("stages"),D(6.0)),
(S("verifiedFirmware"),S("3.41"))])]),c.list(&[c.load("m_corsair_index",super::m_corsair_index::init,"CORSAIR_IRONCLAW_PRODUCT_ID")?,c.obj(&[(S("name"),S("IRONCLAW RGB")),
(S("dpiMax"),D(18000.0)),
(S("dpiStep"),D(1.0)),
(S("stages"),D(4.0)),
(S("verifiedFirmware"),S("3.24"))])])])])?);
c.define("m_corsair_index","CORSAIR_PRODUCT_IDS",c.list(&{let mut v_v_45=Vec::new();v_v_45.extend(c.items(c.method(c.load("m_corsair_index",super::m_corsair_index::init,"CORSAIR_PRODUCTS")?,S("keys"),&[])?)?);v_v_45}));
c.define("m_corsair_index","CORSAIR_COMMAND",c.obj(&[(S("get"),D(14.0)),
(S("set"),D(7.0))]));
c.define("m_corsair_index","CORSAIR_FIELD",c.obj(&[(S("ident"),D(1.0)),
(S("pollRate"),D(10.0)),
(S("mouse"),D(19.0)),
(S("profileId"),D(21.0)),
(S("profileName"),D(22.0))]));
c.define("m_corsair_index","CORSAIR_MOUSE",c.obj(&[(S("dpi"),D(2.0)),
(S("lift"),D(3.0)),
(S("snap"),D(4.0)),
(S("dpiMask"),D(5.0)),
(S("dpiProfile"),D(208.0))]));
c.define("m_corsair_index","CORSAIR_LIVE_PROFILE",D(0.0));
c.define("m_corsair_index","CORSAIR_STAGE_COUNT",D(6.0));
c.define("m_corsair_index","CORSAIR_SNIPER_STAGE",D(0.0));
c.define("m_corsair_index","CORSAIR_POLL_INTERVALS_MS",c.list(&[D(1.0),D(2.0),D(4.0),D(8.0)]));
c.define("m_corsair_index","corsairEncode",c.obj(&[(S("ident"),c.func(v_callback_46,false,Some(this),&[])),
(S("dpiMask"),c.func(v_callback_47,false,Some(this),&[])),
(S("dpiStage"),c.func(v_callback_48,false,Some(this),&[])),
(S("lift"),c.func(v_callback_49,false,Some(this),&[])),
(S("snap"),c.func(v_callback_50,false,Some(this),&[])),
(S("stage"),c.func(v_callback_51,false,Some(this),&[])),
(S("setStage"),c.func(v_callback_53,false,Some(this),&[])),
(S("setDpiMask"),c.func(v_callback_55,false,Some(this),&[])),
(S("setStageDpi"),c.func(v_callback_57,false,Some(this),&[])),
(S("setLift"),c.func(v_callback_63,false,Some(this),&[])),
(S("setSnap"),c.func(v_callback_65,false,Some(this),&[])),
(S("setPollMs"),c.func(v_callback_67,false,Some(this),&[]))]));
c.define("m_corsair_index","corsairDecode",c.obj(&[(S("ident"),c.func(v_callback_69,false,Some(this),&[])),
(S("byte4"),c.func(v_callback_72,false,Some(this),&[])),
(S("dpiMask"),c.func(v_callback_74,false,Some(this),&[])),
(S("lift"),c.func(v_callback_76,false,Some(this),&[])),
(S("snap"),c.func(v_callback_78,false,Some(this),&[])),
(S("dpiStage"),c.func(v_callback_80,false,Some(this),&[])),
(S("stage"),c.func(v_callback_82,false,Some(this),&[]))]));
c.define("m_corsair_index","CORSAIR_LIFT_MIN",D(1.0));
c.define("m_corsair_index","CORSAIR_LIFT_MAX",D(5.0));
c.define("m_corsair_index","CORSAIR_LIFT_LEVELS",c.obj(&[(S("Low"),D(1.0)),
(S("Medium"),D(3.0)),
(S("High"),D(5.0))]));
Ok(U)
}
// corsairDevice @ 82
fn v_corsairDevice_1(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_productId_2=Cell::new(U);
store(&v_productId_2,arg(args,0));
{
let v_definition_3=Cell::new(U);
store(&v_definition_3,c.method(c.load("m_corsair_index",super::m_corsair_index::init,"CORSAIR_PRODUCTS")?,S("get"),&[v_productId_2.get()])?);
if c.truth(B(!c.truth(v_definition_3.get()))){return Err(c.new_(c.global("Error"),&[c.concat(&[S("Unsupported Corsair product id 0x"),c.method(v_productId_2.get(),S("toString"),&[D(16.0)])?,S(".")])])?);}
return Ok(v_definition_3.get());
}
Ok(U)
}
// corsairPacket @ 89
fn v_corsairPacket_4(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_bytes_5=Cell::new(U);
store(&v_bytes_5,c.list(args.get(0..).unwrap_or_default()));
{
let v_packet_6=Cell::new(U);
if c.truth(B(c.cmp(c.get(v_bytes_5.get(),S("length"))?,c.load("m_corsair_index",super::m_corsair_index::init,"CORSAIR_PACKET_SIZE")?)>0.0)){return Err(c.new_(c.global("Error"),&[S("Corsair packet payload exceeds 64 bytes.")])?);}
store(&v_packet_6,c.new_(c.global("Uint8Array"),&[c.load("m_corsair_index",super::m_corsair_index::init,"CORSAIR_PACKET_SIZE")?])?);
let _=c.method(v_packet_6.get(),S("set"),&[c.method(v_bytes_5.get(),S("map"),&[c.load("m_corsair_index",super::m_corsair_index::init,"byteValue")?])?])?;
return Ok(v_packet_6.get());
}
Ok(U)
}
// corsairFormatVersion @ 97
fn v_corsairFormatVersion_7(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_word_8=Cell::new(U);
store(&v_word_8,arg(args,0));
{

return Ok(c.concat(&[S(""),D((c.int(D((c.int(v_word_8.get())>>(c.int(D(8.0))&31))as f64))&c.int(D(255.0)))as f64),S("."),c.method(c.method(D((c.int(v_word_8.get())&c.int(D(255.0)))as f64),S("toString"),&[D(16.0)])?,S("padStart"),&[D(2.0),S("0")])?,S("")]));
}
Ok(U)
}
// corsairEnabledStages @ 101
fn v_corsairEnabledStages_9(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_mask_10=Cell::new(U);
let v_stages_11=Cell::new(U);
store(&v_mask_10,arg(args,0));
let v_v_12=arg(args,1);store(&v_stages_11,if v_v_12.undef(){c.load("m_corsair_index",super::m_corsair_index::init,"CORSAIR_STAGE_COUNT")?}else{v_v_12});
{
let v_enabled_13=Cell::new(U);
store(&v_enabled_13,c.list(&[]));
{let v_stage_15=Cell::new(U);store(&v_stage_15,D(0.0));'v_loop_14: while c.truth(B(c.cmp(v_stage_15.get(),v_stages_11.get())<0.0)){c.step()?;'v_loop_14_next: {{

if c.truth(D((c.int(v_mask_10.get())&c.int(D((c.int(D(1.0))<<(c.int(v_stage_15.get())&31))as f64)))as f64)){let _=c.method(v_enabled_13.get(),S("push"),&[v_stage_15.get()])?;}
}}let _={let old=v_stage_15.get();let new=c.add(old,D(1.0));store(&v_stage_15,new);new};}}
return Ok(v_enabled_13.get());
}
Ok(U)
}
// corsairIsEcho @ 148
fn v_corsairIsEcho_16(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_request_17=Cell::new(U);
let v_reply_18=Cell::new(U);
store(&v_request_17,arg(args,0));
store(&v_reply_18,arg(args,1));
{

if c.truth({let left=B(c.cmp(c.get(v_reply_18.get(),S("length"))?,D(4.0))<0.0);if !c.truth(left){B(c.cmp(c.get(v_request_17.get(),S("length"))?,D(4.0))<0.0)}else{left}}){return Ok(B(false));}
return Ok({let left={let left={let left=B(c.eq(c.get(v_reply_18.get(),D(0.0))?,c.get(v_request_17.get(),D(0.0))?));if c.truth(left){B(c.eq(c.get(v_reply_18.get(),D(1.0))?,c.get(v_request_17.get(),D(1.0))?))}else{left}};if c.truth(left){B(c.eq(c.get(v_reply_18.get(),D(2.0))?,c.get(v_request_17.get(),D(2.0))?))}else{left}};if c.truth(left){B(c.eq(c.get(v_reply_18.get(),D(3.0))?,c.get(v_request_17.get(),D(3.0))?))}else{left}});
}
Ok(U)
}
// callback @ 184
fn v_callback_21(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_channel_22=Cell::new(U);
store(&v_channel_22,arg(args,0));
Ok(c.method(c.method(v_channel_22.get(),S("toString"),&[D(16.0)])?,S("padStart"),&[D(2.0),S("0")])?)
}
// corsairRgbHex @ 183
fn v_corsairRgbHex_19(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_rgb_20=Cell::new(U);
store(&v_rgb_20,arg(args,0));
{

return Ok(c.concat(&[S("#"),c.method(c.method(v_rgb_20.get(),S("map"),&[c.func(v_callback_21,false,Some(this),&[])])?,S("join"),&[S("")])?,S("")]));
}
Ok(U)
}
// corsairParseRgbHex @ 187
fn v_corsairParseRgbHex_23(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_color_24=Cell::new(U);
store(&v_color_24,arg(args,0));
{
let v_match_25=Cell::new(U);
let v_value_26=Cell::new(U);
store(&v_match_25,c.method(c.pattern("^#?([0-9a-f]{6})$","i"),S("exec"),&[c.method(v_color_24.get(),S("trim"),&[])?])?);
if c.truth(B(!c.truth(v_match_25.get()))){return Err(c.new_(c.global("Error"),&[c.concat(&[S("Corsair stage colour must be #rrggbb, got \""),v_color_24.get(),S("\".")])])?);}
store(&v_value_26,c.method(c.global("Number"),S("parseInt"),&[c.get(v_match_25.get(),D(1.0))?,D(16.0)])?);
return Ok(c.list(&[D((c.int(D((c.int(v_value_26.get())>>(c.int(D(16.0))&31))as f64))&c.int(D(255.0)))as f64),D((c.int(D((c.int(v_value_26.get())>>(c.int(D(8.0))&31))as f64))&c.int(D(255.0)))as f64),D((c.int(v_value_26.get())&c.int(D(255.0)))as f64)]));
}
Ok(U)
}
// corsairLiftName @ 205
fn v_corsairLiftName_27(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_raw_28=Cell::new(U);
store(&v_raw_28,arg(args,0));
{

if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_raw_28.get()])?));if !c.truth(left){B(c.cmp(v_raw_28.get(),c.load("m_corsair_index",super::m_corsair_index::init,"CORSAIR_LIFT_MIN")?)<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_raw_28.get(),c.load("m_corsair_index",super::m_corsair_index::init,"CORSAIR_LIFT_MAX")?)>0.0)}else{left}}){return Ok(Null);}
return Ok({if c.truth(B(c.cmp(v_raw_28.get(),D(2.0))<=0.0)){S("Low")}else{{if c.truth(B(c.eq(v_raw_28.get(),D(3.0)))){S("Medium")}else{S("High")}}}});
}
Ok(U)
}
// stageIndex @ 210
fn v_stageIndex_29(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_stage_30=Cell::new(U);
store(&v_stage_30,arg(args,0));
{

if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_stage_30.get()])?));if !c.truth(left){B(c.cmp(v_stage_30.get(),D(0.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_stage_30.get(),c.load("m_corsair_index",super::m_corsair_index::init,"CORSAIR_STAGE_COUNT")?)>=0.0)}else{left}}){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("Corsair DPI stage must be 0–"),D(c.num(c.load("m_corsair_index",super::m_corsair_index::init,"CORSAIR_STAGE_COUNT")?)-c.num(D(1.0))),S(".")])])?);
}}
return Ok(v_stage_30.get());
}
Ok(U)
}
// dpiValue @ 216
fn v_dpiValue_31(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_dpi_32=Cell::new(U);
store(&v_dpi_32,arg(args,0));
{

if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_dpi_32.get()])?));if !c.truth(left){B(c.cmp(v_dpi_32.get(),D(0.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_dpi_32.get(),D(65535.0))>0.0)}else{left}}){return Err(c.new_(c.global("Error"),&[S("Corsair DPI must be an integer from 0 to 65535.")])?);}
return Ok(v_dpi_32.get());
}
Ok(U)
}
// byteValue @ 221
fn v_byteValue_33(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_value_34=Cell::new(U);
store(&v_value_34,arg(args,0));
{

if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_value_34.get()])?));if !c.truth(left){B(c.cmp(v_value_34.get(),D(0.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_value_34.get(),D(255.0))>0.0)}else{left}}){return Err(c.new_(c.global("Error"),&[c.concat(&[S("Corsair packet byte "),v_value_34.get(),S(" is out of range.")])])?);}
return Ok(v_value_34.get());
}
Ok(U)
}
// requireLength @ 226
fn v_requireLength_35(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_reply_36=Cell::new(U);
let v_length_37=Cell::new(U);
let v_what_38=Cell::new(U);
store(&v_reply_36,arg(args,0));
store(&v_length_37,arg(args,1));
store(&v_what_38,arg(args,2));
{

if c.truth(B(c.cmp(c.get(v_reply_36.get(),S("length"))?,v_length_37.get())<0.0)){return Err(c.new_(c.global("Error"),&[c.concat(&[S("Corsair "),v_what_38.get(),S(" reply is shorter than "),v_length_37.get(),S(" bytes.")])])?);}
}
Ok(U)
}
// u16le @ 230
fn v_u16le_39(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_bytes_40=Cell::new(U);
let v_offset_41=Cell::new(U);
store(&v_bytes_40,arg(args,0));
store(&v_offset_41,arg(args,1));
{

return Ok(D((c.int(c.get(v_bytes_40.get(),v_offset_41.get())?)|c.int(D((c.int(c.get(v_bytes_40.get(),c.add(v_offset_41.get(),D(1.0)))?)<<(c.int(D(8.0))&31))as f64)))as f64));
}
Ok(U)
}
// u16be @ 233
fn v_u16be_42(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_bytes_43=Cell::new(U);
let v_offset_44=Cell::new(U);
store(&v_bytes_43,arg(args,0));
store(&v_offset_44,arg(args,1));
{

return Ok(D((c.int(D((c.int(c.get(v_bytes_43.get(),v_offset_44.get())?)<<(c.int(D(8.0))&31))as f64))|c.int(c.get(v_bytes_43.get(),c.add(v_offset_44.get(),D(1.0)))?))as f64));
}
Ok(U)
}
// callback @ 110
fn v_callback_46(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(c.call(c.load("m_corsair_index",super::m_corsair_index::init,"corsairPacket")?,U,&[c.get(c.load("m_corsair_index",super::m_corsair_index::init,"CORSAIR_COMMAND")?,S("get"))?,c.get(c.load("m_corsair_index",super::m_corsair_index::init,"CORSAIR_FIELD")?,S("ident"))?,D(0.0)])?)
}
// callback @ 111
fn v_callback_47(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(c.call(c.load("m_corsair_index",super::m_corsair_index::init,"corsairPacket")?,U,&[c.get(c.load("m_corsair_index",super::m_corsair_index::init,"CORSAIR_COMMAND")?,S("get"))?,c.get(c.load("m_corsair_index",super::m_corsair_index::init,"CORSAIR_FIELD")?,S("mouse"))?,c.get(c.load("m_corsair_index",super::m_corsair_index::init,"CORSAIR_MOUSE")?,S("dpiMask"))?,c.load("m_corsair_index",super::m_corsair_index::init,"CORSAIR_LIVE_PROFILE")?])?)
}
// callback @ 112
fn v_callback_48(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(c.call(c.load("m_corsair_index",super::m_corsair_index::init,"corsairPacket")?,U,&[c.get(c.load("m_corsair_index",super::m_corsair_index::init,"CORSAIR_COMMAND")?,S("get"))?,c.get(c.load("m_corsair_index",super::m_corsair_index::init,"CORSAIR_FIELD")?,S("mouse"))?,c.get(c.load("m_corsair_index",super::m_corsair_index::init,"CORSAIR_MOUSE")?,S("dpi"))?,c.load("m_corsair_index",super::m_corsair_index::init,"CORSAIR_LIVE_PROFILE")?])?)
}
// callback @ 113
fn v_callback_49(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(c.call(c.load("m_corsair_index",super::m_corsair_index::init,"corsairPacket")?,U,&[c.get(c.load("m_corsair_index",super::m_corsair_index::init,"CORSAIR_COMMAND")?,S("get"))?,c.get(c.load("m_corsair_index",super::m_corsair_index::init,"CORSAIR_FIELD")?,S("mouse"))?,c.get(c.load("m_corsair_index",super::m_corsair_index::init,"CORSAIR_MOUSE")?,S("lift"))?,c.load("m_corsair_index",super::m_corsair_index::init,"CORSAIR_LIVE_PROFILE")?])?)
}
// callback @ 114
fn v_callback_50(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(c.call(c.load("m_corsair_index",super::m_corsair_index::init,"corsairPacket")?,U,&[c.get(c.load("m_corsair_index",super::m_corsair_index::init,"CORSAIR_COMMAND")?,S("get"))?,c.get(c.load("m_corsair_index",super::m_corsair_index::init,"CORSAIR_FIELD")?,S("mouse"))?,c.get(c.load("m_corsair_index",super::m_corsair_index::init,"CORSAIR_MOUSE")?,S("snap"))?,c.load("m_corsair_index",super::m_corsair_index::init,"CORSAIR_LIVE_PROFILE")?])?)
}
// callback @ 115
fn v_callback_51(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_stage_52=Cell::new(U);
store(&v_stage_52,arg(args,0));
Ok(c.call(c.load("m_corsair_index",super::m_corsair_index::init,"corsairPacket")?,U,&[c.get(c.load("m_corsair_index",super::m_corsair_index::init,"CORSAIR_COMMAND")?,S("get"))?,c.get(c.load("m_corsair_index",super::m_corsair_index::init,"CORSAIR_FIELD")?,S("mouse"))?,D((c.int(c.get(c.load("m_corsair_index",super::m_corsair_index::init,"CORSAIR_MOUSE")?,S("dpiProfile"))?)|c.int(c.call(c.load("m_corsair_index",super::m_corsair_index::init,"stageIndex")?,U,&[v_stage_52.get()])?))as f64),c.load("m_corsair_index",super::m_corsair_index::init,"CORSAIR_LIVE_PROFILE")?])?)
}
// callback @ 118
fn v_callback_53(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_stage_54=Cell::new(U);
store(&v_stage_54,arg(args,0));
Ok(c.call(c.load("m_corsair_index",super::m_corsair_index::init,"corsairPacket")?,U,&[c.get(c.load("m_corsair_index",super::m_corsair_index::init,"CORSAIR_COMMAND")?,S("set"))?,c.get(c.load("m_corsair_index",super::m_corsair_index::init,"CORSAIR_FIELD")?,S("mouse"))?,c.get(c.load("m_corsair_index",super::m_corsair_index::init,"CORSAIR_MOUSE")?,S("dpi"))?,c.load("m_corsair_index",super::m_corsair_index::init,"CORSAIR_LIVE_PROFILE")?,c.call(c.load("m_corsair_index",super::m_corsair_index::init,"stageIndex")?,U,&[v_stage_54.get()])?])?)
}
// callback @ 119
fn v_callback_55(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_mask_56=Cell::new(U);
store(&v_mask_56,arg(args,0));
{

if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_mask_56.get()])?));if !c.truth(left){B(c.cmp(v_mask_56.get(),D(0.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_mask_56.get(),D((c.int(D(1.0))<<(c.int(c.load("m_corsair_index",super::m_corsair_index::init,"CORSAIR_STAGE_COUNT")?)&31))as f64))>=0.0)}else{left}}){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("Corsair DPI stage mask must be 0x00–0x"),c.method(D(c.num(D((c.int(D(1.0))<<(c.int(c.load("m_corsair_index",super::m_corsair_index::init,"CORSAIR_STAGE_COUNT")?)&31))as f64))-c.num(D(1.0))),S("toString"),&[D(16.0)])?,S(".")])])?);
}}
return Ok(c.call(c.load("m_corsair_index",super::m_corsair_index::init,"corsairPacket")?,U,&[c.get(c.load("m_corsair_index",super::m_corsair_index::init,"CORSAIR_COMMAND")?,S("set"))?,c.get(c.load("m_corsair_index",super::m_corsair_index::init,"CORSAIR_FIELD")?,S("mouse"))?,c.get(c.load("m_corsair_index",super::m_corsair_index::init,"CORSAIR_MOUSE")?,S("dpiMask"))?,c.load("m_corsair_index",super::m_corsair_index::init,"CORSAIR_LIVE_PROFILE")?,v_mask_56.get()])?);
}
Ok(U)
}
// callback @ 130
fn v_callback_57(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_stage_58=Cell::new(U);
let v_x_59=Cell::new(U);
let v_y_60=Cell::new(U);
let v_rgb_61=Cell::new(U);
store(&v_stage_58,arg(args,0));
store(&v_x_59,arg(args,1));
store(&v_y_60,arg(args,2));
store(&v_rgb_61,arg(args,3));
{

let _=c.call(c.load("m_corsair_index",super::m_corsair_index::init,"dpiValue")?,U,&[v_x_59.get()])?;
let _=c.call(c.load("m_corsair_index",super::m_corsair_index::init,"dpiValue")?,U,&[v_y_60.get()])?;
if c.truth(B(!c.eq(c.get(v_rgb_61.get(),S("length"))?,D(3.0)))){return Err(c.new_(c.global("Error"),&[S("Corsair stage colour must be an [r, g, b] triple.")])?);}
return Ok(c.call(c.load("m_corsair_index",super::m_corsair_index::init,"corsairPacket")?,U,&{let mut v_v_62=Vec::new();v_v_62.push(c.get(c.load("m_corsair_index",super::m_corsair_index::init,"CORSAIR_COMMAND")?,S("set"))?);v_v_62.push(c.get(c.load("m_corsair_index",super::m_corsair_index::init,"CORSAIR_FIELD")?,S("mouse"))?);v_v_62.push(D((c.int(c.get(c.load("m_corsair_index",super::m_corsair_index::init,"CORSAIR_MOUSE")?,S("dpiProfile"))?)|c.int(c.call(c.load("m_corsair_index",super::m_corsair_index::init,"stageIndex")?,U,&[v_stage_58.get()])?))as f64));v_v_62.push(c.load("m_corsair_index",super::m_corsair_index::init,"CORSAIR_LIVE_PROFILE")?);v_v_62.push({if c.truth(B(!c.eq(v_x_59.get(),v_y_60.get()))){D(1.0)}else{D(0.0)}});v_v_62.push(D((c.int(v_x_59.get())&c.int(D(255.0)))as f64));v_v_62.push(D((c.int(v_x_59.get())>>(c.int(D(8.0))&31))as f64));v_v_62.push(D((c.int(v_y_60.get())&c.int(D(255.0)))as f64));v_v_62.push(D((c.int(v_y_60.get())>>(c.int(D(8.0))&31))as f64));v_v_62.extend(c.items(v_rgb_61.get())?);v_v_62})?);
}
Ok(U)
}
// callback @ 137
fn v_callback_63(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_height_64=Cell::new(U);
store(&v_height_64,arg(args,0));
Ok(c.call(c.load("m_corsair_index",super::m_corsair_index::init,"corsairPacket")?,U,&[c.get(c.load("m_corsair_index",super::m_corsair_index::init,"CORSAIR_COMMAND")?,S("set"))?,c.get(c.load("m_corsair_index",super::m_corsair_index::init,"CORSAIR_FIELD")?,S("mouse"))?,c.get(c.load("m_corsair_index",super::m_corsair_index::init,"CORSAIR_MOUSE")?,S("lift"))?,c.load("m_corsair_index",super::m_corsair_index::init,"CORSAIR_LIVE_PROFILE")?,c.call(c.load("m_corsair_index",super::m_corsair_index::init,"byteValue")?,U,&[v_height_64.get()])?])?)
}
// callback @ 139
fn v_callback_65(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_enabled_66=Cell::new(U);
store(&v_enabled_66,arg(args,0));
Ok(c.call(c.load("m_corsair_index",super::m_corsair_index::init,"corsairPacket")?,U,&[c.get(c.load("m_corsair_index",super::m_corsair_index::init,"CORSAIR_COMMAND")?,S("set"))?,c.get(c.load("m_corsair_index",super::m_corsair_index::init,"CORSAIR_FIELD")?,S("mouse"))?,c.get(c.load("m_corsair_index",super::m_corsair_index::init,"CORSAIR_MOUSE")?,S("snap"))?,c.load("m_corsair_index",super::m_corsair_index::init,"CORSAIR_LIVE_PROFILE")?,{if c.truth(v_enabled_66.get()){D(1.0)}else{D(0.0)}},D(5.0)])?)
}
// callback @ 141
fn v_callback_67(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_intervalMs_68=Cell::new(U);
store(&v_intervalMs_68,arg(args,0));
{

if c.truth(B(!c.truth(c.method(c.load("m_corsair_index",super::m_corsair_index::init,"CORSAIR_POLL_INTERVALS_MS")?,S("includes"),&[v_intervalMs_68.get()])?))){return Err(c.new_(c.global("Error"),&[S("Corsair polling interval must be 1, 2, 4, or 8 ms.")])?);}
return Ok(c.call(c.load("m_corsair_index",super::m_corsair_index::init,"corsairPacket")?,U,&[c.get(c.load("m_corsair_index",super::m_corsair_index::init,"CORSAIR_COMMAND")?,S("set"))?,c.get(c.load("m_corsair_index",super::m_corsair_index::init,"CORSAIR_FIELD")?,S("pollRate"))?,D(0.0),D(0.0),v_intervalMs_68.get()])?);
}
Ok(U)
}
// callback @ 154
fn v_callback_69(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_reply_70=Cell::new(U);
store(&v_reply_70,arg(args,0));
{
let v_pollIntervalMs_71=Cell::new(U);
let _=c.call(c.load("m_corsair_index",super::m_corsair_index::init,"requireLength")?,U,&[v_reply_70.get(),D(17.0),S("identity")])?;
store(&v_pollIntervalMs_71,c.get(v_reply_70.get(),D(16.0))?);
return Ok(c.obj(&[(S("firmware"),c.call(c.load("m_corsair_index",super::m_corsair_index::init,"u16le")?,U,&[v_reply_70.get(),D(8.0)])?),
(S("bootloader"),c.call(c.load("m_corsair_index",super::m_corsair_index::init,"u16le")?,U,&[v_reply_70.get(),D(10.0)])?),
(S("vendorId"),c.call(c.load("m_corsair_index",super::m_corsair_index::init,"u16le")?,U,&[v_reply_70.get(),D(12.0)])?),
(S("productId"),c.call(c.load("m_corsair_index",super::m_corsair_index::init,"u16le")?,U,&[v_reply_70.get(),D(14.0)])?),
(S("pollIntervalMs"),v_pollIntervalMs_71.get()),
(S("pollingRateHz"),{if c.truth(B(c.cmp(v_pollIntervalMs_71.get(),D(0.0))>0.0)){c.method(c.global("Math"),S("round"),&[D(c.num(D(1000.0))/c.num(v_pollIntervalMs_71.get()))])?}else{D(0.0)}})]));
}
Ok(U)
}
// callback @ 166
fn v_callback_72(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_reply_73=Cell::new(U);
store(&v_reply_73,arg(args,0));
{

let _=c.call(c.load("m_corsair_index",super::m_corsair_index::init,"requireLength")?,U,&[v_reply_73.get(),D(5.0),S("single-byte")])?;
return Ok(c.get(v_reply_73.get(),D(4.0))?);
}
Ok(U)
}
// callback @ 170
fn v_callback_74(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_reply_75=Cell::new(U);
store(&v_reply_75,arg(args,0));
Ok(c.method(c.load("m_corsair_index",super::m_corsair_index::init,"corsairDecode")?,S("byte4"),&[v_reply_75.get()])?)
}
// callback @ 171
fn v_callback_76(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_reply_77=Cell::new(U);
store(&v_reply_77,arg(args,0));
Ok(c.method(c.load("m_corsair_index",super::m_corsair_index::init,"corsairDecode")?,S("byte4"),&[v_reply_77.get()])?)
}
// callback @ 172
fn v_callback_78(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_reply_79=Cell::new(U);
store(&v_reply_79,arg(args,0));
Ok(B(!c.eq(c.method(c.load("m_corsair_index",super::m_corsair_index::init,"corsairDecode")?,S("byte4"),&[v_reply_79.get()])?,D(0.0))))
}
// callback @ 174
fn v_callback_80(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_reply_81=Cell::new(U);
store(&v_reply_81,arg(args,0));
{

let _=c.call(c.load("m_corsair_index",super::m_corsair_index::init,"requireLength")?,U,&[v_reply_81.get(),D(9.0),S("current-DPI")])?;
return Ok(c.obj(&[(S("stage"),c.get(v_reply_81.get(),D(4.0))?),
(S("x"),c.call(c.load("m_corsair_index",super::m_corsair_index::init,"u16be")?,U,&[v_reply_81.get(),D(5.0)])?),
(S("y"),c.call(c.load("m_corsair_index",super::m_corsair_index::init,"u16be")?,U,&[v_reply_81.get(),D(7.0)])?)]));
}
Ok(U)
}
// callback @ 178
fn v_callback_82(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_reply_83=Cell::new(U);
store(&v_reply_83,arg(args,0));
{

let _=c.call(c.load("m_corsair_index",super::m_corsair_index::init,"requireLength")?,U,&[v_reply_83.get(),D(12.0),S("DPI-stage")])?;
return Ok(c.obj(&[(S("x"),c.call(c.load("m_corsair_index",super::m_corsair_index::init,"u16be")?,U,&[v_reply_83.get(),D(5.0)])?),
(S("y"),c.call(c.load("m_corsair_index",super::m_corsair_index::init,"u16be")?,U,&[v_reply_83.get(),D(7.0)])?),
(S("rgb"),c.list(&[c.get(v_reply_83.get(),D(9.0))?,c.get(v_reply_83.get(),D(10.0))?,c.get(v_reply_83.get(),D(11.0))?]))]));
}
Ok(U)
}
