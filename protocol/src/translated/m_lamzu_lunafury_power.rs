// Native Rust port of @openmouse/protocol 0.92.0. AGPL-3.0-or-later. See tools/translate.mjs.
// lamzu/lunafury-power.js
use crate::*;
pub(super) fn init(c:&Ctx)->R{
let this=U;
c.define("m_lamzu_lunafury_power","bottomProfile",c.func(v_bottomProfile_1,false,None,&[]));
c.define("m_lamzu_lunafury_power","lunafuryReadBottomButton",c.func(v_lunafuryReadBottomButton_3,false,None,&[]));
c.define("m_lamzu_lunafury_power","lunafuryWriteBottomButton",c.func(v_lunafuryWriteBottomButton_5,false,None,&[]));
c.define("m_lamzu_lunafury_power","lunafuryDecodeBottomButton",c.func(v_lunafuryDecodeBottomButton_9,false,None,&[]));
c.define("m_lamzu_lunafury_power","lunafuryEncodeSleep",c.func(v_lunafuryEncodeSleep_14,false,None,&[]));
c.define("m_lamzu_lunafury_power","lunafuryDecodeSleep",c.func(v_lunafuryDecodeSleep_16,false,None,&[]));
c.define("m_lamzu_lunafury_power","lunafuryReceiverLightTarget",c.func(v_lunafuryReceiverLightTarget_19,false,None,&[]));
c.define("m_lamzu_lunafury_power","lunafuryReadReceiverLight",c.func(v_lunafuryReadReceiverLight_21,false,None,&[]));
c.define("m_lamzu_lunafury_power","lunafuryWriteReceiverLight",c.func(v_lunafuryWriteReceiverLight_24,false,None,&[]));
c.define("m_lamzu_lunafury_power","lunafuryDecodeReceiverLight",c.func(v_lunafuryDecodeReceiverLight_28,false,None,&[]));
c.define("m_lamzu_lunafury_power","LUNAFURY_SLEEP_OPTIONS",c.list(&{let mut v_v_30=Vec::new();v_v_30.push(D(0.0));v_v_30.extend(c.items(c.method(c.global("Array"),S("from"),&[c.obj(&[(S("length"),D(30.0))]),c.func(v_callback_31,false,Some(this),&[])])?)?);v_v_30}));
Ok(U)
}
// bottomProfile @ 1
fn v_bottomProfile_1(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_profile_2=Cell::new(U);
store(&v_profile_2,arg(args,0));
{

if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_profile_2.get()])?));if !c.truth(left){B(c.cmp(v_profile_2.get(),D(1.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_profile_2.get(),D(3.0))>0.0)}else{left}}){return Err(c.new_(c.global("Error"),&[S("Invalid LunaFury profile.")])?);}
}
Ok(U)
}
// lunafuryReadBottomButton @ 6
fn v_lunafuryReadBottomButton_3(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_profile_4=Cell::new(U);
store(&v_profile_4,arg(args,0));
{

let _=c.call(c.load("m_lamzu_lunafury_power",super::m_lamzu_lunafury_power::init,"bottomProfile")?,U,&[v_profile_4.get()])?;
return Ok(c.obj(&[(S("target"),D(2.0)),
(S("page"),D(3.0)),
(S("command"),D(128.0)),
(S("length"),D(6.0)),
(S("args"),c.list(&[v_profile_4.get(),D(20.0)]))]));
}
Ok(U)
}
// lunafuryWriteBottomButton @ 10
fn v_lunafuryWriteBottomButton_5(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_profile_6=Cell::new(U);
let v_mode_7=Cell::new(U);
store(&v_profile_6,arg(args,0));
store(&v_mode_7,arg(args,1));
{
let v_args_8=Cell::new(U);
let _=c.call(c.load("m_lamzu_lunafury_power",super::m_lamzu_lunafury_power::init,"bottomProfile")?,U,&[v_profile_6.get()])?;
if c.truth({let left=B(!c.eq(v_mode_7.get(),D(1.0)));if c.truth(left){B(!c.eq(v_mode_7.get(),D(2.0)))}else{left}}){return Err(c.new_(c.global("Error"),&[S("Unknown LunaFury bottom-button mode.")])?);}
store(&v_args_8,{if c.truth(B(c.eq(v_mode_7.get(),D(1.0)))){c.list(&[v_profile_6.get(),D(20.0),D(0.0),D(21.0),D(1.0)])}else{c.list(&[v_profile_6.get(),D(20.0),D(0.0),D(7.0),D(1.0),D(6.0)])}});
return Ok(c.obj(&[(S("target"),D(2.0)),
(S("page"),D(3.0)),
(S("command"),D(0.0)),
(S("length"),c.get(v_args_8.get(),S("length"))?),
(S("args"),v_args_8.get())]));
}
Ok(U)
}
// callback @ 22
fn v_callback_12(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_byte_13=Cell::new(U);
store(&v_byte_13,arg(args,0));
Ok(B(!c.eq(v_byte_13.get(),D(0.0))))
}
// lunafuryDecodeBottomButton @ 19
fn v_lunafuryDecodeBottomButton_9(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_payload_10=Cell::new(U);
let v_profile_11=Cell::new(U);
store(&v_payload_10,arg(args,0));
store(&v_profile_11,arg(args,1));
{

let _=c.call(c.load("m_lamzu_lunafury_power",super::m_lamzu_lunafury_power::init,"bottomProfile")?,U,&[v_profile_11.get()])?;
if c.truth({let left={let left={let left={let left={let left={let left=B(!c.truth(v_payload_10.get()));if !c.truth(left){B(c.cmp(c.get(v_payload_10.get(),S("length"))?,D(5.0))<0.0)}else{left}};if !c.truth(left){B(!c.eq(c.get(v_payload_10.get(),D(0.0))?,v_profile_11.get()))}else{left}};if !c.truth(left){B(!c.eq(c.get(v_payload_10.get(),D(1.0))?,D(20.0)))}else{left}};if !c.truth(left){B(!c.eq(c.get(v_payload_10.get(),D(2.0))?,D(0.0)))}else{left}};if !c.truth(left){B(!c.eq(c.get(v_payload_10.get(),D(4.0))?,D(1.0)))}else{left}};if !c.truth(left){c.method(c.method(v_payload_10.get(),S("slice"),&[D(6.0)])?,S("some"),&[c.func(v_callback_12,false,Some(this),&[])])?}else{left}}){return Ok(U);}
if c.truth({let left=B(c.eq(c.get(v_payload_10.get(),D(3.0))?,D(21.0)));if c.truth(left){{let left=B(c.eq(c.get(v_payload_10.get(),S("length"))?,D(5.0)));if !c.truth(left){B(c.eq(c.get(v_payload_10.get(),D(5.0))?,D(0.0)))}else{left}}}else{left}}){return Ok(D(1.0));}
if c.truth({let left={let left=B(c.eq(c.get(v_payload_10.get(),D(3.0))?,D(7.0)));if c.truth(left){B(c.cmp(c.get(v_payload_10.get(),S("length"))?,D(6.0))>=0.0)}else{left}};if c.truth(left){B(c.eq(c.get(v_payload_10.get(),D(5.0))?,D(6.0)))}else{left}}){return Ok(D(2.0));}
return Ok(U);
}
Ok(U)
}
// lunafuryEncodeSleep @ 31
fn v_lunafuryEncodeSleep_14(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_seconds_15=Cell::new(U);
store(&v_seconds_15,arg(args,0));
{

if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_seconds_15.get()])?));if !c.truth(left){B(c.cmp(v_seconds_15.get(),D(0.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_seconds_15.get(),D(65279.0))>0.0)}else{left}}){{

return Err(c.new_(c.global("Error"),&[S("LunaFury sleep timeout must be 0 (never) or 1–65279 seconds.")])?);
}}
return Ok({if c.truth(B(c.eq(v_seconds_15.get(),D(0.0)))){D(65535.0)}else{v_seconds_15.get()}});
}
Ok(U)
}
// lunafuryDecodeSleep @ 37
fn v_lunafuryDecodeSleep_16(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_payload_17=Cell::new(U);
store(&v_payload_17,arg(args,0));
{
let v_value_18=Cell::new(U);
if c.truth({let left=B(!c.truth(v_payload_17.get()));if !c.truth(left){B(c.cmp(c.get(v_payload_17.get(),S("length"))?,D(3.0))<0.0)}else{left}}){return Ok(Null);}
store(&v_value_18,D((c.int(D((c.int(c.get(v_payload_17.get(),D(1.0))?)<<(c.int(D(8.0))&31))as f64))|c.int(c.get(v_payload_17.get(),D(2.0))?))as f64));
return Ok({if c.truth(B(c.eq(v_value_18.get(),D(65535.0)))){D(0.0)}else{{if c.truth({let left=B(c.cmp(v_value_18.get(),D(0.0))>0.0);if c.truth(left){B(c.cmp(v_value_18.get(),D(65279.0))<=0.0)}else{left}}){v_value_18.get()}else{Null}}}});
}
Ok(U)
}
// lunafuryReceiverLightTarget @ 43
fn v_lunafuryReceiverLightTarget_19(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_productId_20=Cell::new(U);
store(&v_productId_20,arg(args,0));
{

return Ok({if c.truth(B(c.eq(v_productId_20.get(),D(51.0)))){D(0.0)}else{{if c.truth(B(c.eq(v_productId_20.get(),D(132.0)))){D(1.0)}else{U}}}});
}
Ok(U)
}
// lunafuryReadReceiverLight @ 46
fn v_lunafuryReadReceiverLight_21(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_productId_22=Cell::new(U);
store(&v_productId_22,arg(args,0));
{
let v_target_23=Cell::new(U);
store(&v_target_23,c.call(c.load("m_lamzu_lunafury_power",super::m_lamzu_lunafury_power::init,"lunafuryReceiverLightTarget")?,U,&[v_productId_22.get()])?);
if c.truth(B(c.eq(v_target_23.get(),U))){return Err(c.new_(c.global("Error"),&[S("Receiver lighting requires a LunaFury 8K receiver.")])?);}
return Ok(c.obj(&[(S("target"),v_target_23.get()),
(S("page"),D(2.0)),
(S("command"),D(128.0)),
(S("length"),D(6.0)),
(S("args"),c.list(&[D(1.0)]))]));
}
Ok(U)
}
// lunafuryWriteReceiverLight @ 52
fn v_lunafuryWriteReceiverLight_24(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_productId_25=Cell::new(U);
let v_mode_26=Cell::new(U);
store(&v_productId_25,arg(args,0));
store(&v_mode_26,arg(args,1));
{

if c.truth(B(!c.truth(c.method(c.list(&[D(0.0),D(2.0),D(6.0),D(11.0)]),S("includes"),&[v_mode_26.get()])?))){return Err(c.new_(c.global("Error"),&[S("Unknown LunaFury receiver light mode.")])?);}
return Ok({let v_obj_27=c.obj(&[]);c.copy(v_obj_27,c.call(c.load("m_lamzu_lunafury_power",super::m_lamzu_lunafury_power::init,"lunafuryReadReceiverLight")?,U,&[v_productId_25.get()])?)?;
c.set(v_obj_27,S("command"),D(0.0))?;
c.set(v_obj_27,S("args"),c.list(&[D(1.0),D(0.0),v_mode_26.get()]))?;v_obj_27});
}
Ok(U)
}
// lunafuryDecodeReceiverLight @ 57
fn v_lunafuryDecodeReceiverLight_28(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_payload_29=Cell::new(U);
store(&v_payload_29,arg(args,0));
{

return Ok({if c.truth({let left={let left={let left=v_payload_29.get();if c.truth(left){B(c.cmp(c.get(v_payload_29.get(),S("length"))?,D(3.0))>=0.0)}else{left}};if c.truth(left){B(c.eq(c.get(v_payload_29.get(),D(0.0))?,D(1.0)))}else{left}};if c.truth(left){c.method(c.list(&[D(0.0),D(2.0),D(6.0),D(11.0)]),S("includes"),&[c.get(v_payload_29.get(),D(2.0))?])?}else{left}}){c.get(v_payload_29.get(),D(2.0))?}else{U}});
}
Ok(U)
}
// callback @ 30
fn v_callback_31(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v___32=Cell::new(U);
let v_i_33=Cell::new(U);
store(&v___32,arg(args,0));
store(&v_i_33,arg(args,1));
Ok(D(c.num(c.add(v_i_33.get(),D(1.0)))*c.num(D(60.0))))
}
