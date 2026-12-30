// Native Rust port of @openmouse/protocol 0.92.0. AGPL-3.0-or-later. See tools/translate.mjs.
// logitech/friendly-name.js
use crate::*;
pub(super) fn init(c:&Ctx)->R{
let this=U;
c.define("m_logitech_friendly_name","decodeFriendlyNameLengths",c.func(v_decodeFriendlyNameLengths_1,false,None,&[]));
c.define("m_logitech_friendly_name","decodeFriendlyNameChunk",c.func(v_decodeFriendlyNameChunk_5,false,None,&[]));
c.define("m_logitech_friendly_name","decodeFriendlyNameText",c.func(v_decodeFriendlyNameText_10,false,None,&[]));
c.define("m_logitech_friendly_name","rejectFriendlyName",c.func(v_rejectFriendlyName_12,false,None,&[]));
c.define("m_logitech_friendly_name","encodeFriendlyName",c.func(v_encodeFriendlyName_18,false,None,&[]));
c.define("m_logitech_friendly_name","buildFriendlyNameWrite",c.func(v_buildFriendlyNameWrite_21,false,None,&[]));
c.define("m_logitech_friendly_name","LOGITECH_FRIENDLY_NAME",c.literal("{\"lengths\":0,\"get\":16,\"getDefault\":32,\"set\":48}")?);
c.define("m_logitech_friendly_name","LOGITECH_FRIENDLY_NAME_BYTES_PER_REPORT",D(15.0));
Ok(U)
}
// decodeFriendlyNameLengths @ 28
fn v_decodeFriendlyNameLengths_1(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_payload_2=Cell::new(U);
store(&v_payload_2,arg(args,0));
{
let v_length_3=Cell::new(U);
let v_maxLength_4=Cell::new(U);
store(&v_length_3,c.get(v_payload_2.get(),D(0.0))?);
store(&v_maxLength_4,c.get(v_payload_2.get(),D(1.0))?);
if c.truth({let left={let left=B(c.eq(v_length_3.get(),U));if !c.truth(left){B(c.eq(v_maxLength_4.get(),U))}else{left}};if !c.truth(left){B(c.eq(v_maxLength_4.get(),D(0.0)))}else{left}}){return Ok(Null);}
return Ok(c.obj(&[(S("length"),v_length_3.get()),
(S("maxLength"),v_maxLength_4.get())]));
}
Ok(U)
}
// decodeFriendlyNameChunk @ 40
fn v_decodeFriendlyNameChunk_5(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_payload_6=Cell::new(U);
let v_remaining_7=Cell::new(U);
store(&v_payload_6,arg(args,0));
store(&v_remaining_7,arg(args,1));
{
let v_wanted_8=Cell::new(U);
store(&v_wanted_8,c.method(c.global("Math"),S("min"),&[c.load("m_logitech_friendly_name",super::m_logitech_friendly_name::init,"LOGITECH_FRIENDLY_NAME_BYTES_PER_REPORT")?,c.method(c.global("Math"),S("max"),&[D(0.0),v_remaining_7.get()])?])?);
return Ok(c.method(c.list(&{let mut v_v_9=Vec::new();v_v_9.extend(c.items(v_payload_6.get())?);v_v_9}),S("slice"),&[D(1.0),c.add(D(1.0),v_wanted_8.get())])?);
}
Ok(U)
}
// decodeFriendlyNameText @ 45
fn v_decodeFriendlyNameText_10(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_characters_11=Cell::new(U);
store(&v_characters_11,arg(args,0));
{

return Ok(c.method(c.method(c.method(c.new_(c.global("TextDecoder"),&[])?,S("decode"),&[c.new_(c.global("Uint8Array"),&[v_characters_11.get()])?])?,S("replace"),&[c.pattern("\\0","g"),S("")])?,S("trim"),&[])?);
}
Ok(U)
}
// callback @ 64
fn v_callback_16(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_byte_17=Cell::new(U);
store(&v_byte_17,arg(args,0));
Ok({let left=B(c.cmp(v_byte_17.get(),D(32.0))<0.0);if !c.truth(left){B(c.cmp(v_byte_17.get(),D(126.0))>0.0)}else{left}})
}
// rejectFriendlyName @ 53
fn v_rejectFriendlyName_12(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_name_13=Cell::new(U);
let v_maxLength_14=Cell::new(U);
store(&v_name_13,arg(args,0));
store(&v_maxLength_14,arg(args,1));
{
let v_bytes_15=Cell::new(U);
store(&v_bytes_15,c.call(c.load("m_logitech_friendly_name",super::m_logitech_friendly_name::init,"encodeFriendlyName")?,U,&[v_name_13.get()])?);
if c.truth(B(c.eq(c.get(v_bytes_15.get(),S("length"))?,D(0.0)))){return Ok(S("empty"));}
if c.truth(B(c.cmp(c.get(v_bytes_15.get(),S("length"))?,v_maxLength_14.get())>0.0)){return Ok(S("too-long"));}
if c.truth(B(c.cmp(c.get(v_bytes_15.get(),S("length"))?,c.load("m_logitech_friendly_name",super::m_logitech_friendly_name::init,"LOGITECH_FRIENDLY_NAME_BYTES_PER_REPORT")?)>0.0)){return Ok(S("too-long-for-one-report"));}
if c.truth(c.method(v_bytes_15.get(),S("some"),&[c.func(v_callback_16,false,Some(this),&[])])?){return Ok(S("non-ascii"));}
return Ok(Null);
}
Ok(U)
}
// encodeFriendlyName @ 68
fn v_encodeFriendlyName_18(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_name_19=Cell::new(U);
store(&v_name_19,arg(args,0));
{

return Ok(c.list(&{let mut v_v_20=Vec::new();v_v_20.extend(c.items(c.method(c.new_(c.global("TextEncoder"),&[])?,S("encode"),&[c.method(v_name_19.get(),S("trim"),&[])?])?)?);v_v_20}));
}
Ok(U)
}
// buildFriendlyNameWrite @ 71
fn v_buildFriendlyNameWrite_21(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_name_22=Cell::new(U);
store(&v_name_22,arg(args,0));
{

return Ok(c.list(&{let mut v_v_23=Vec::new();v_v_23.push(D(0.0));v_v_23.extend(c.items(c.call(c.load("m_logitech_friendly_name",super::m_logitech_friendly_name::init,"encodeFriendlyName")?,U,&[v_name_22.get()])?)?);v_v_23}));
}
Ok(U)
}
