// Native Rust port of @openmouse/protocol 0.92.0. AGPL-3.0-or-later. See tools/translate.mjs.
// fallen/index.js
use crate::*;
pub(super) fn init(c:&Ctx)->R{
let this=U;
c.define("m_fallen_index","fallenDataChecksum",c.func(v_fallenDataChecksum_1,false,None,&[]));
c.define("m_fallen_index","tablesFor",c.func(v_tablesFor_6,false,None,&[]));
c.define("m_fallen_index","clampLevel",c.func(v_clampLevel_8,false,None,&[]));
c.define("m_fallen_index","nearestLevel",c.func(v_nearestLevel_10,false,None,&[]));
c.define("m_fallen_index","isFallenRgbEffect",c.func(v_isFallenRgbEffect_16,false,None,&[]));
c.define("m_fallen_index","fallenEncodeRgb",c.func(v_fallenEncodeRgb_18,false,None,&[]));
c.define("m_fallen_index","fallenDecodeRgb",c.func(v_fallenDecodeRgb_25,false,None,&[]));
c.define("m_fallen_index","FALLEN_RGB_ADDRESS",D(160.0));
c.define("m_fallen_index","FALLEN_RGB_RECORD_LENGTH",D(7.0));
c.define("m_fallen_index","FALLEN_RGB_EFFECT",c.obj(&[(S("streaming"),D(0.0)),
(S("breathing"),D(1.0)),
(S("steady"),D(2.0)),
(S("neon"),D(3.0)),
(S("off"),D(4.0)),
(S("singleColorFlow"),D(5.0)),
(S("colorfulBreathing"),D(7.0))]));
c.define("m_fallen_index","FALLEN_RGB_SPEED_LUT",c.list(&[D(255.0),D(230.0),D(210.0),D(190.0),D(170.0),D(150.0),D(130.0),D(110.0),D(70.0),D(40.0)]));
c.define("m_fallen_index","FALLEN_RGB_BRIGHTNESS_LUT",c.list(&[D(45.0),D(50.0),D(75.0),D(100.0),D(125.0),D(150.0),D(175.0),D(200.0),D(225.0),D(255.0)]));
c.define("m_fallen_index","FALLEN_RGB_STREAMING_SPEED_LUT",c.list(&[D(10.0),D(9.0),D(8.0),D(7.0),D(6.0),D(5.0),D(4.0),D(3.0),D(2.0),D(1.0)]));
c.define("m_fallen_index","FALLEN_RGB_STREAMING_BRIGHTNESS_LUT",c.list(&[D(72.0),D(92.0),D(112.0),D(132.0),D(152.0),D(172.0),D(192.0),D(212.0),D(232.0),D(252.0)]));
Ok(U)
}
// fallenDataChecksum @ 38
fn v_fallenDataChecksum_1(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_bytes_2=Cell::new(U);
store(&v_bytes_2,arg(args,0));
{
let v_sum_3=Cell::new(U);
store(&v_sum_3,D(0.0));
{let v_index_5=Cell::new(U);store(&v_index_5,D(0.0));'v_loop_4: while c.truth(B(c.cmp(v_index_5.get(),c.get(v_bytes_2.get(),S("length"))?)<0.0)){c.step()?;'v_loop_4_next: {let _={let old=v_sum_3.get();let new=c.add(old,{let left=c.get(v_bytes_2.get(),v_index_5.get())?;if left.nil(){D(0.0)}else{left}});store(&v_sum_3,new);new};}let _={let old=v_index_5.get();let new=c.add(old,D(1.0));store(&v_index_5,new);new};}}
return Ok(D((c.int(D(c.num(D(85.0))-c.num(D((c.int(v_sum_3.get())&c.int(D(255.0)))as f64))))&c.int(D(255.0)))as f64));
}
Ok(U)
}
// tablesFor @ 44
fn v_tablesFor_6(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_effect_7=Cell::new(U);
store(&v_effect_7,arg(args,0));
{

return Ok({if c.truth(B(c.eq(v_effect_7.get(),c.get(c.load("m_fallen_index",super::m_fallen_index::init,"FALLEN_RGB_EFFECT")?,S("streaming"))?))){c.obj(&[(S("speed"),c.load("m_fallen_index",super::m_fallen_index::init,"FALLEN_RGB_STREAMING_SPEED_LUT")?),
(S("brightness"),c.load("m_fallen_index",super::m_fallen_index::init,"FALLEN_RGB_STREAMING_BRIGHTNESS_LUT")?)])}else{c.obj(&[(S("speed"),c.load("m_fallen_index",super::m_fallen_index::init,"FALLEN_RGB_SPEED_LUT")?),
(S("brightness"),c.load("m_fallen_index",super::m_fallen_index::init,"FALLEN_RGB_BRIGHTNESS_LUT")?)])}});
}
Ok(U)
}
// clampLevel @ 49
fn v_clampLevel_8(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_level_9=Cell::new(U);
store(&v_level_9,arg(args,0));
{

if c.truth(B(!c.truth(c.method(c.global("Number"),S("isFinite"),&[v_level_9.get()])?))){return Err(c.new_(c.global("RangeError"),&[S("Fallen lighting levels must be numbers from 1 to 10.")])?);}
return Ok(c.method(c.global("Math"),S("max"),&[D(1.0),c.method(c.global("Math"),S("min"),&[D(10.0),c.method(c.global("Math"),S("round"),&[v_level_9.get()])?])?])?);
}
Ok(U)
}
// nearestLevel @ 55
fn v_nearestLevel_10(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_table_11=Cell::new(U);
let v_value_12=Cell::new(U);
store(&v_table_11,arg(args,0));
store(&v_value_12,arg(args,1));
{
let v_best_13=Cell::new(U);
store(&v_best_13,D(0.0));
{let v_index_15=Cell::new(U);store(&v_index_15,D(1.0));'v_loop_14: while c.truth(B(c.cmp(v_index_15.get(),c.get(v_table_11.get(),S("length"))?)<0.0)){c.step()?;'v_loop_14_next: {{

if c.truth(B(c.cmp(c.method(c.global("Math"),S("abs"),&[D(c.num(c.get(v_table_11.get(),v_index_15.get())?)-c.num(v_value_12.get()))])?,c.method(c.global("Math"),S("abs"),&[D(c.num(c.get(v_table_11.get(),v_best_13.get())?)-c.num(v_value_12.get()))])?)<0.0)){let _={store(&v_best_13,v_index_15.get())};}
}}let _={let old=v_index_15.get();let new=c.add(old,D(1.0));store(&v_index_15,new);new};}}
return Ok(c.add(v_best_13.get(),D(1.0)));
}
Ok(U)
}
// isFallenRgbEffect @ 63
fn v_isFallenRgbEffect_16(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_value_17=Cell::new(U);
store(&v_value_17,arg(args,0));
{

return Ok(c.method(c.method(c.global("Object"),S("values"),&[c.load("m_fallen_index",super::m_fallen_index::init,"FALLEN_RGB_EFFECT")?])?,S("includes"),&[v_value_17.get()])?);
}
Ok(U)
}
// fallenEncodeRgb @ 67
fn v_fallenEncodeRgb_18(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_config_19=Cell::new(U);
store(&v_config_19,arg(args,0));
{
let v_tables_20=Cell::new(U);
let v_speed_21=Cell::new(U);
let v_brightness_22=Cell::new(U);
let v_bytes_23=Cell::new(U);
if c.truth(B(!c.truth(c.call(c.load("m_fallen_index",super::m_fallen_index::init,"isFallenRgbEffect")?,U,&[c.get(v_config_19.get(),S("effect"))?])?))){return Err(c.new_(c.global("RangeError"),&[c.concat(&[S("Unknown Fallen lighting effect 0x"),c.method(c.call(c.global("Number"),U,&[c.get(v_config_19.get(),S("effect"))?])?,S("toString"),&[D(16.0)])?,S(".")])])?);}
store(&v_tables_20,c.call(c.load("m_fallen_index",super::m_fallen_index::init,"tablesFor")?,U,&[c.get(v_config_19.get(),S("effect"))?])?);
store(&v_speed_21,{if c.truth(B(c.eq(c.get(v_config_19.get(),S("effect"))?,c.get(c.load("m_fallen_index",super::m_fallen_index::init,"FALLEN_RGB_EFFECT")?,S("steady"))?))){D(255.0)}else{c.get(c.get(v_tables_20.get(),S("speed"))?,D(c.num(c.call(c.load("m_fallen_index",super::m_fallen_index::init,"clampLevel")?,U,&[c.get(v_config_19.get(),S("speed"))?])?)-c.num(D(1.0))))?}});
store(&v_brightness_22,c.get(c.get(v_tables_20.get(),S("brightness"))?,D(c.num(c.call(c.load("m_fallen_index",super::m_fallen_index::init,"clampLevel")?,U,&[c.get(v_config_19.get(),S("brightness"))?])?)-c.num(D(1.0))))?);
store(&v_bytes_23,c.list(&[c.get(v_config_19.get(),S("effect"))?,D((c.int(c.get(c.get(v_config_19.get(),S("color"))?,S("r"))?)&c.int(D(255.0)))as f64),D((c.int(c.get(c.get(v_config_19.get(),S("color"))?,S("g"))?)&c.int(D(255.0)))as f64),D((c.int(c.get(c.get(v_config_19.get(),S("color"))?,S("b"))?)&c.int(D(255.0)))as f64),v_speed_21.get(),v_brightness_22.get()]));
return Ok(c.new_(c.global("Uint8Array"),&[c.list(&{let mut v_v_24=Vec::new();v_v_24.extend(c.items(v_bytes_23.get())?);v_v_24.push(c.call(c.load("m_fallen_index",super::m_fallen_index::init,"fallenDataChecksum")?,U,&[v_bytes_23.get()])?);v_v_24})])?);
}
Ok(U)
}
// callback @ 80
fn v_callback_35(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_bytes_26=caps[0];
let v___36=Cell::new(U);
let v_index_37=Cell::new(U);
store(&v___36,arg(args,0));
store(&v_index_37,arg(args,1));
Ok({let left=c.get(c.val(v_bytes_26),v_index_37.get())?;if left.nil(){D(0.0)}else{left}})
}
// fallenDecodeRgb @ 77
fn v_fallenDecodeRgb_25(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_bytes_26=c.slot(U);
c.assign(v_bytes_26,arg(args,0));
{
let v_record_27=Cell::new(U);
let v_effect_28=Cell::new(U);
let v_r_29=Cell::new(U);
let v_g_30=Cell::new(U);
let v_b_31=Cell::new(U);
let v_rawSpeed_32=Cell::new(U);
let v_rawBrightness_33=Cell::new(U);
let v_tables_34=Cell::new(U);
if c.truth(B(c.cmp(c.get(c.val(v_bytes_26),S("length"))?,c.load("m_fallen_index",super::m_fallen_index::init,"FALLEN_RGB_RECORD_LENGTH")?)<0.0)){return Err(c.new_(c.global("RangeError"),&[S("A Fallen lighting record is 7 bytes.")])?);}
store(&v_record_27,c.method(c.global("Array"),S("from"),&[c.obj(&[(S("length"),c.load("m_fallen_index",super::m_fallen_index::init,"FALLEN_RGB_RECORD_LENGTH")?)]),c.func(v_callback_35,false,Some(this),&[v_bytes_26])])?);
let v_v_38=v_record_27.get();store(&v_effect_28,c.get(v_v_38,D(0.0))?);store(&v_r_29,c.get(v_v_38,D(1.0))?);store(&v_g_30,c.get(v_v_38,D(2.0))?);store(&v_b_31,c.get(v_v_38,D(3.0))?);store(&v_rawSpeed_32,c.get(v_v_38,D(4.0))?);store(&v_rawBrightness_33,c.get(v_v_38,D(5.0))?);
store(&v_tables_34,c.call(c.load("m_fallen_index",super::m_fallen_index::init,"tablesFor")?,U,&[v_effect_28.get()])?);
return Ok(c.obj(&[(S("effect"),v_effect_28.get()),
(S("color"),c.obj(&[(S("r"),v_r_29.get()),
(S("g"),v_g_30.get()),
(S("b"),v_b_31.get())])),
(S("speed"),c.call(c.load("m_fallen_index",super::m_fallen_index::init,"nearestLevel")?,U,&[c.get(v_tables_34.get(),S("speed"))?,v_rawSpeed_32.get()])?),
(S("brightness"),c.call(c.load("m_fallen_index",super::m_fallen_index::init,"nearestLevel")?,U,&[c.get(v_tables_34.get(),S("brightness"))?,v_rawBrightness_33.get()])?),
(S("rawSpeed"),v_rawSpeed_32.get()),
(S("rawBrightness"),v_rawBrightness_33.get()),
(S("checksumValid"),B(c.eq(c.call(c.load("m_fallen_index",super::m_fallen_index::init,"fallenDataChecksum")?,U,&[c.method(v_record_27.get(),S("slice"),&[D(0.0),D(6.0)])?])?,c.get(v_record_27.get(),D(6.0))?)))]));
}
Ok(U)
}
