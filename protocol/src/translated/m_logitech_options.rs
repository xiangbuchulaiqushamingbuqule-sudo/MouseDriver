// Native Rust port of @openmouse/protocol 0.92.0. AGPL-3.0-or-later. See tools/translate.mjs.
// logitech/options.js
use crate::*;
pub(super) fn init(c:&Ctx)->R{
let this=U;
c.define("m_logitech_options","decodeForceButtonCount",c.func(v_decodeForceButtonCount_1,false,None,&[]));
c.define("m_logitech_options","decodeForceButtonInfo",c.func(v_decodeForceButtonInfo_3,false,None,&[]));
c.define("m_logitech_options","decodeForceButtonValue",c.func(v_decodeForceButtonValue_9,false,None,&[]));
c.define("m_logitech_options","buildForceButtonWrite",c.func(v_buildForceButtonWrite_11,false,None,&[]));
c.define("m_logitech_options","decodePointerSpeed",c.func(v_decodePointerSpeed_14,false,None,&[]));
c.define("m_logitech_options","buildPointerSpeedWrite",c.func(v_buildPointerSpeedWrite_16,false,None,&[]));
c.define("m_logitech_options","decodeLegacyHiresScrolling",c.func(v_decodeLegacyHiresScrolling_18,false,None,&[]));
c.define("m_logitech_options","buildLegacyHiresScrollingWrite",c.func(v_buildLegacyHiresScrollingWrite_20,false,None,&[]));
c.define("m_logitech_options","decodeAngleSnapping",c.func(v_decodeAngleSnapping_22,false,None,&[]));
c.define("m_logitech_options","buildAngleSnappingWrite",c.func(v_buildAngleSnappingWrite_24,false,None,&[]));
c.define("m_logitech_options","decodeMultiplatformInfo",c.func(v_decodeMultiplatformInfo_26,false,None,&[]));
c.define("m_logitech_options","decodeMultiplatformDescriptor",c.func(v_decodeMultiplatformDescriptor_31,false,None,&[]));
c.define("m_logitech_options","buildMultiplatformWrite",c.func(v_buildMultiplatformWrite_46,false,None,&[]));
c.define("m_logitech_options","buildHostFriendlyNameWrites",c.func(v_buildHostFriendlyNameWrites_50,false,None,&[]));
c.define("m_logitech_options","LOGITECH_FORCE_BUTTON",c.obj(&[(S("count"),D(0.0)),
(S("info"),D(16.0)),
(S("get"),D(32.0)),
(S("set"),D(48.0))]));
c.define("m_logitech_options","LOGITECH_POINTER_SPEED",c.obj(&[(S("get"),D(0.0)),
(S("set"),D(16.0))]));
c.define("m_logitech_options","LOGITECH_POINTER_SPEED_MIN",D(46.0));
c.define("m_logitech_options","LOGITECH_POINTER_SPEED_MAX",D(511.0));
c.define("m_logitech_options","LOGITECH_POINTER_SPEED_DEFAULT",D(256.0));
c.define("m_logitech_options","LOGITECH_HIRES_SCROLLING_LEGACY",c.obj(&[(S("get"),D(0.0)),
(S("set"),D(16.0))]));
c.define("m_logitech_options","LOGITECH_ANGLE_SNAPPING",c.obj(&[(S("get"),D(0.0)),
(S("set"),D(16.0))]));
c.define("m_logitech_options","LOGITECH_MULTIPLATFORM",c.literal("{\"info\":0,\"descriptor\":16,\"set\":48}")?);
c.define("m_logitech_options","LOGITECH_MULTIPLATFORM_OS_FLAG",c.obj(&[(S("windows"),D(256.0)),
(S("winEmb"),D(512.0)),
(S("linux"),D(1024.0)),
(S("chrome"),D(2048.0)),
(S("android"),D(4096.0)),
(S("macOS"),D(8192.0)),
(S("iOS"),D(16384.0)),
(S("webOS"),D(32768.0)),
(S("tizen"),D(1.0))]));
c.define("m_logitech_options","LOGITECH_HOST_SET_FRIENDLY_NAME",D(64.0));
c.define("m_logitech_options","HOST_NAME_CHUNK_BYTES",D(14.0));
Ok(U)
}
// decodeForceButtonCount @ 32
fn v_decodeForceButtonCount_1(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_payload_2=Cell::new(U);
store(&v_payload_2,arg(args,0));
{

return Ok({let left=c.get(v_payload_2.get(),D(0.0))?;if left.nil(){Null}else{left}});
}
Ok(U)
}
// callback @ 38
fn v_callback_7(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_payload_5=caps[0];
let v_offset_8=Cell::new(U);
store(&v_offset_8,arg(args,0));
Ok(D((c.int(D((c.int({let left=c.get(c.val(v_payload_5),v_offset_8.get())?;if left.nil(){D(0.0)}else{left}})<<(c.int(D(8.0))&31))as f64))|c.int({let left=c.get(c.val(v_payload_5),c.add(v_offset_8.get(),D(1.0)))?;if left.nil(){D(0.0)}else{left}}))as f64))
}
// decodeForceButtonInfo @ 35
fn v_decodeForceButtonInfo_3(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_index_4=Cell::new(U);
let v_payload_5=c.slot(U);
store(&v_index_4,arg(args,0));
c.assign(v_payload_5,arg(args,1));
{
let v_be16_6=Cell::new(U);
if c.truth(B(c.cmp(c.get(c.val(v_payload_5),S("length"))?,D(8.0))<0.0)){return Ok(Null);}
store(&v_be16_6,c.func(v_callback_7,false,Some(this),&[v_payload_5]));
return Ok(c.obj(&[(S("index"),v_index_4.get()),
(S("changeable"),B(!c.eq(D((c.int(c.call(v_be16_6.get(),U,&[D(0.0)])?)&c.int(D(1.0)))as f64),D(0.0)))),
(S("defaultForce"),c.call(v_be16_6.get(),U,&[D(2.0)])?),
(S("maxForce"),c.call(v_be16_6.get(),U,&[D(4.0)])?),
(S("minForce"),c.call(v_be16_6.get(),U,&[D(6.0)])?)]));
}
Ok(U)
}
// decodeForceButtonValue @ 47
fn v_decodeForceButtonValue_9(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_payload_10=Cell::new(U);
store(&v_payload_10,arg(args,0));
{

if c.truth(B(c.cmp(c.get(v_payload_10.get(),S("length"))?,D(2.0))<0.0)){return Ok(Null);}
return Ok(D((c.int(D((c.int({let left=c.get(v_payload_10.get(),D(0.0))?;if left.nil(){D(0.0)}else{left}})<<(c.int(D(8.0))&31))as f64))|c.int({let left=c.get(v_payload_10.get(),D(1.0))?;if left.nil(){D(0.0)}else{left}}))as f64));
}
Ok(U)
}
// buildForceButtonWrite @ 52
fn v_buildForceButtonWrite_11(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_index_12=Cell::new(U);
let v_force_13=Cell::new(U);
store(&v_index_12,arg(args,0));
store(&v_force_13,arg(args,1));
{

if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_force_13.get()])?));if !c.truth(left){B(c.cmp(v_force_13.get(),D(0.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_force_13.get(),D(65535.0))>0.0)}else{left}}){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("Force threshold "),v_force_13.get(),S(" must be an integer between 0 and 65535.")])])?);
}}
return Ok(c.list(&[D((c.int(v_index_12.get())&c.int(D(255.0)))as f64),D((c.int(D((c.int(v_force_13.get())>>(c.int(D(8.0))&31))as f64))&c.int(D(255.0)))as f64),D((c.int(v_force_13.get())&c.int(D(255.0)))as f64)]));
}
Ok(U)
}
// decodePointerSpeed @ 71
fn v_decodePointerSpeed_14(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_payload_15=Cell::new(U);
store(&v_payload_15,arg(args,0));
{

if c.truth(B(c.cmp(c.get(v_payload_15.get(),S("length"))?,D(2.0))<0.0)){return Ok(Null);}
return Ok(D((c.int(D((c.int({let left=c.get(v_payload_15.get(),D(0.0))?;if left.nil(){D(0.0)}else{left}})<<(c.int(D(8.0))&31))as f64))|c.int({let left=c.get(v_payload_15.get(),D(1.0))?;if left.nil(){D(0.0)}else{left}}))as f64));
}
Ok(U)
}
// buildPointerSpeedWrite @ 76
fn v_buildPointerSpeedWrite_16(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_speed_17=Cell::new(U);
store(&v_speed_17,arg(args,0));
{

if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_speed_17.get()])?));if !c.truth(left){B(c.cmp(v_speed_17.get(),c.load("m_logitech_options",super::m_logitech_options::init,"LOGITECH_POINTER_SPEED_MIN")?)<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_speed_17.get(),c.load("m_logitech_options",super::m_logitech_options::init,"LOGITECH_POINTER_SPEED_MAX")?)>0.0)}else{left}}){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("Pointer speed must be an integer between "),c.load("m_logitech_options",super::m_logitech_options::init,"LOGITECH_POINTER_SPEED_MIN")?,S(" and "),c.load("m_logitech_options",super::m_logitech_options::init,"LOGITECH_POINTER_SPEED_MAX")?,S(".")])])?);
}}
return Ok(c.list(&[D((c.int(D((c.int(v_speed_17.get())>>(c.int(D(8.0))&31))as f64))&c.int(D(255.0)))as f64),D((c.int(v_speed_17.get())&c.int(D(255.0)))as f64)]));
}
Ok(U)
}
// decodeLegacyHiresScrolling @ 91
fn v_decodeLegacyHiresScrolling_18(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_payload_19=Cell::new(U);
store(&v_payload_19,arg(args,0));
{

if c.truth(B(c.cmp(c.get(v_payload_19.get(),S("length"))?,D(1.0))<0.0)){return Ok(Null);}
return Ok(B(!c.eq({let left=c.get(v_payload_19.get(),D(0.0))?;if left.nil(){D(0.0)}else{left}},D(0.0))));
}
Ok(U)
}
// buildLegacyHiresScrollingWrite @ 96
fn v_buildLegacyHiresScrollingWrite_20(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_enabled_21=Cell::new(U);
store(&v_enabled_21,arg(args,0));
{

return Ok(c.list(&[{if c.truth(v_enabled_21.get()){D(1.0)}else{D(0.0)}}]));
}
Ok(U)
}
// decodeAngleSnapping @ 108
fn v_decodeAngleSnapping_22(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_payload_23=Cell::new(U);
store(&v_payload_23,arg(args,0));
{

if c.truth(B(c.cmp(c.get(v_payload_23.get(),S("length"))?,D(1.0))<0.0)){return Ok(Null);}
return Ok(B(!c.eq({let left=c.get(v_payload_23.get(),D(0.0))?;if left.nil(){D(0.0)}else{left}},D(0.0))));
}
Ok(U)
}
// buildAngleSnappingWrite @ 113
fn v_buildAngleSnappingWrite_24(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_enabled_25=Cell::new(U);
store(&v_enabled_25,arg(args,0));
{

return Ok(c.list(&[{if c.truth(v_enabled_25.get()){D(1.0)}else{D(0.0)}}]));
}
Ok(U)
}
// decodeMultiplatformInfo @ 138
fn v_decodeMultiplatformInfo_26(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_payload_27=Cell::new(U);
store(&v_payload_27,arg(args,0));
{
let v_flags_28=Cell::new(U);
let v_descriptorCount_29=Cell::new(U);
let v_currentPlatform_30=Cell::new(U);
if c.truth(B(c.cmp(c.get(v_payload_27.get(),S("length"))?,D(3.0))<0.0)){return Ok(Null);}
store(&v_flags_28,{let left=c.get(v_payload_27.get(),D(0.0))?;if left.nil(){D(0.0)}else{left}});
store(&v_descriptorCount_29,{let left=c.get(v_payload_27.get(),D(2.0))?;if left.nil(){D(0.0)}else{left}});
store(&v_currentPlatform_30,{if c.truth(B(c.cmp(c.get(v_payload_27.get(),S("length"))?,D(7.0))>=0.0)){{let left=c.get(v_payload_27.get(),D(6.0))?;if left.nil(){Null}else{left}}}else{Null}});
return Ok(c.obj(&[(S("settable"),B(!c.eq(D((c.int(v_flags_28.get())&c.int(D(2.0)))as f64),D(0.0)))),
(S("descriptorCount"),v_descriptorCount_29.get()),
(S("currentPlatform"),v_currentPlatform_30.get())]));
}
Ok(U)
}
// callback @ 153
fn v_callback_40(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_payload_32=caps[0];
let v_offset_41=Cell::new(U);
store(&v_offset_41,arg(args,0));
Ok(D((c.int(D((c.int({let left=c.get(c.val(v_payload_32),v_offset_41.get())?;if left.nil(){D(0.0)}else{left}})<<(c.int(D(8.0))&31))as f64))|c.int({let left=c.get(c.val(v_payload_32),c.add(v_offset_41.get(),D(1.0)))?;if left.nil(){D(0.0)}else{left}}))as f64))
}
// decodeMultiplatformDescriptor @ 150
fn v_decodeMultiplatformDescriptor_31(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_payload_32=c.slot(U);
c.assign(v_payload_32,arg(args,0));
{
let v_be16_33=Cell::new(U);
let v_platformIndex_34=Cell::new(U);
let v_osFlags_35=Cell::new(U);
let v_fromVersion_36=Cell::new(U);
let v_toVersion_37=Cell::new(U);
let v_osNames_38=Cell::new(U);
let v_entries_39=Cell::new(U);
if c.truth(B(c.cmp(c.get(c.val(v_payload_32),S("length"))?,D(8.0))<0.0)){return Ok(Null);}
store(&v_be16_33,c.func(v_callback_40,false,Some(this),&[v_payload_32]));
store(&v_platformIndex_34,{let left=c.get(c.val(v_payload_32),D(0.0))?;if left.nil(){D(0.0)}else{left}});
store(&v_osFlags_35,c.call(v_be16_33.get(),U,&[D(2.0)])?);
store(&v_fromVersion_36,c.call(v_be16_33.get(),U,&[D(4.0)])?);
store(&v_toVersion_37,c.call(v_be16_33.get(),U,&[D(6.0)])?);
store(&v_osNames_38,c.list(&[]));
store(&v_entries_39,c.list(&[c.list(&[S("Windows"),c.get(c.load("m_logitech_options",super::m_logitech_options::init,"LOGITECH_MULTIPLATFORM_OS_FLAG")?,S("windows"))?]),c.list(&[S("macOS"),c.get(c.load("m_logitech_options",super::m_logitech_options::init,"LOGITECH_MULTIPLATFORM_OS_FLAG")?,S("macOS"))?]),c.list(&[S("Linux"),c.get(c.load("m_logitech_options",super::m_logitech_options::init,"LOGITECH_MULTIPLATFORM_OS_FLAG")?,S("linux"))?]),c.list(&[S("iOS"),c.get(c.load("m_logitech_options",super::m_logitech_options::init,"LOGITECH_MULTIPLATFORM_OS_FLAG")?,S("iOS"))?]),c.list(&[S("Android"),c.get(c.load("m_logitech_options",super::m_logitech_options::init,"LOGITECH_MULTIPLATFORM_OS_FLAG")?,S("android"))?]),c.list(&[S("ChromeOS"),c.get(c.load("m_logitech_options",super::m_logitech_options::init,"LOGITECH_MULTIPLATFORM_OS_FLAG")?,S("chrome"))?]),c.list(&[S("WebOS"),c.get(c.load("m_logitech_options",super::m_logitech_options::init,"LOGITECH_MULTIPLATFORM_OS_FLAG")?,S("webOS"))?]),c.list(&[S("WinEmb"),c.get(c.load("m_logitech_options",super::m_logitech_options::init,"LOGITECH_MULTIPLATFORM_OS_FLAG")?,S("winEmb"))?]),c.list(&[S("Tizen"),c.get(c.load("m_logitech_options",super::m_logitech_options::init,"LOGITECH_MULTIPLATFORM_OS_FLAG")?,S("tizen"))?])]));
{'v_loop_42: for elem in c.items(v_entries_39.get())?{c.step()?;let v_label_43=Cell::new(U);
let v_bit_44=Cell::new(U);let v_v_45=elem;store(&v_label_43,c.get(v_v_45,D(0.0))?);store(&v_bit_44,c.get(v_v_45,D(1.0))?);'v_loop_42_next: {{

if c.truth(B(!c.eq(D((c.int(v_osFlags_35.get())&c.int(v_bit_44.get()))as f64),D(0.0)))){let _=c.method(v_osNames_38.get(),S("push"),&[v_label_43.get()])?;}
}}}}
return Ok(c.obj(&[(S("platformIndex"),v_platformIndex_34.get()),
(S("osFlags"),v_osFlags_35.get()),
(S("osNames"),v_osNames_38.get()),
(S("fromVersion"),v_fromVersion_36.get()),
(S("toVersion"),v_toVersion_37.get())]));
}
Ok(U)
}
// buildMultiplatformWrite @ 176
fn v_buildMultiplatformWrite_46(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_platformIndex_47=Cell::new(U);
let v_host_48=Cell::new(U);
store(&v_platformIndex_47,arg(args,0));
let v_v_49=arg(args,1);store(&v_host_48,if v_v_49.undef(){D(255.0)}else{v_v_49});
{

return Ok(c.list(&[D((c.int(v_host_48.get())&c.int(D(255.0)))as f64),D((c.int(v_platformIndex_47.get())&c.int(D(255.0)))as f64)]));
}
Ok(U)
}
// buildHostFriendlyNameWrites @ 188
fn v_buildHostFriendlyNameWrites_50(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_slot_51=Cell::new(U);
let v_name_52=Cell::new(U);
let v_maxBytes_53=Cell::new(U);
store(&v_slot_51,arg(args,0));
store(&v_name_52,arg(args,1));
store(&v_maxBytes_53,arg(args,2));
{
let v_bytes_54=Cell::new(U);
let v_truncated_55=Cell::new(U);
let v_chunks_56=Cell::new(U);
store(&v_bytes_54,c.method(c.new_(c.global("TextEncoder"),&[])?,S("encode"),&[v_name_52.get()])?);
store(&v_truncated_55,{if c.truth(B(!c.eq(v_maxBytes_53.get(),U))){c.method(v_bytes_54.get(),S("slice"),&[D(0.0),v_maxBytes_53.get()])?}else{v_bytes_54.get()}});
if c.truth(B(c.eq(c.get(v_truncated_55.get(),S("length"))?,D(0.0)))){return Ok(c.list(&[c.list(&[D((c.int(v_slot_51.get())&c.int(D(255.0)))as f64),D(0.0)])]));}
store(&v_chunks_56,c.list(&[]));
{let v_offset_58=Cell::new(U);store(&v_offset_58,D(0.0));'v_loop_57: while c.truth(B(c.cmp(v_offset_58.get(),c.get(v_truncated_55.get(),S("length"))?)<0.0)){c.step()?;'v_loop_57_next: {{

let _=c.method(v_chunks_56.get(),S("push"),&[c.list(&{let mut v_v_59=Vec::new();v_v_59.push(D((c.int(v_slot_51.get())&c.int(D(255.0)))as f64));v_v_59.push(D((c.int(v_offset_58.get())&c.int(D(255.0)))as f64));v_v_59.extend(c.items(c.method(v_truncated_55.get(),S("slice"),&[v_offset_58.get(),c.add(v_offset_58.get(),c.load("m_logitech_options",super::m_logitech_options::init,"HOST_NAME_CHUNK_BYTES")?)])?)?);v_v_59})])?;
}}let _={let old=v_offset_58.get();let new=c.add(old,c.load("m_logitech_options",super::m_logitech_options::init,"HOST_NAME_CHUNK_BYTES")?);store(&v_offset_58,new);new};}}
return Ok(v_chunks_56.get());
}
Ok(U)
}
