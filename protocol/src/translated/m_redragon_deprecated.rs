// Native Rust port of @openmouse/protocol 0.92.0. AGPL-3.0-or-later. See tools/translate.mjs.
// redragon/deprecated.js
use crate::*;
pub(super) fn init(c:&Ctx)->R{
let this=U;
c.define("m_redragon_deprecated","redragonEncodeDpiValue",c.func(v_redragonEncodeDpiValue_1,false,None,&[]));
c.define("m_redragon_deprecated","redragonDecodeDpiValue",c.func(v_redragonDecodeDpiValue_4,false,None,&[]));
c.define("m_redragon_deprecated","redragonEncodeDpiSlot",c.func(v_redragonEncodeDpiSlot_7,false,None,&[]));
c.define("m_redragon_deprecated","redragonEncodePollingRate",c.func(v_redragonEncodePollingRate_16,false,None,&[]));
c.define("m_redragon_deprecated","redragonHello",c.func(v_redragonHello_19,false,None,&[]));
c.define("m_redragon_deprecated","REDRAGON_DPI_SECTION",D(5.0));
c.define("m_redragon_deprecated","REDRAGON_POLL_SECTION",D(6.0));
c.define("m_redragon_deprecated","REDRAGON_POLL_SUB",D(50.0));
c.define("m_redragon_deprecated","REDRAGON_PROFILE0",D(0.0));
c.define("m_redragon_deprecated","REDRAGON_PROFILE0_DPI_SUBCMDS",c.list(&[D(68.0),D(74.0),D(80.0),D(86.0),D(92.0)]));
Ok(U)
}
// redragonEncodeDpiValue @ 19
fn v_redragonEncodeDpiValue_1(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_dpi_2=Cell::new(U);
store(&v_dpi_2,arg(args,0));
{
let v_code_3=Cell::new(U);
if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_dpi_2.get()])?));if !c.truth(left){B(c.cmp(v_dpi_2.get(),D(50.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_dpi_2.get(),D(12400.0))>0.0)}else{left}}){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("Redragon DPI "),v_dpi_2.get(),S(" is outside the observed 50-12400 range.")])])?);
}}
store(&v_code_3,c.method(c.global("Math"),S("round"),&[D(c.num(D(c.num(v_dpi_2.get())*c.num(D(9.0))))/c.num(D(400.0)))])?);
return Ok({if c.truth(B(c.cmp(v_code_3.get(),D(255.0))<=0.0)){c.obj(&[(S("value"),v_code_3.get()),
(S("range"),D(0.0))])}else{c.obj(&[(S("value"),c.method(c.global("Math"),S("round"),&[D(c.num(v_code_3.get())/c.num(D(2.0)))])?),
(S("range"),D(1.0))])}});
}
Ok(U)
}
// redragonDecodeDpiValue @ 27
fn v_redragonDecodeDpiValue_4(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_value_5=Cell::new(U);
let v_range_6=Cell::new(U);
store(&v_value_5,arg(args,0));
store(&v_range_6,arg(args,1));
{

return Ok(c.method(c.global("Math"),S("round"),&[D(c.num(D(c.num(v_value_5.get())*c.num({if c.truth(B(c.eq(v_range_6.get(),D(1.0)))){D(2.0)}else{D(1.0)}})))*c.num(D(c.num(D(400.0))/c.num(D(9.0)))))])?);
}
Ok(U)
}
// redragonEncodeDpiSlot @ 31
fn v_redragonEncodeDpiSlot_7(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_profile_8=Cell::new(U);
let v_level_9=Cell::new(U);
let v_dpiX_10=Cell::new(U);
let v_dpiY_11=Cell::new(U);
store(&v_profile_8,arg(args,0));
store(&v_level_9,arg(args,1));
store(&v_dpiX_10,arg(args,2));
let v_v_12=arg(args,3);store(&v_dpiY_11,if v_v_12.undef(){v_dpiX_10.get()}else{v_v_12});
{
let v_address_13=Cell::new(U);
let v_x_14=Cell::new(U);
let v_y_15=Cell::new(U);
if c.truth(B(!c.eq(v_profile_8.get(),c.load("m_redragon_deprecated",super::m_redragon_deprecated::init,"REDRAGON_PROFILE0")?))){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("Redragon profile "),v_profile_8.get(),S(" subcommands are not decoded yet (only profile 1).")])])?);
}}
store(&v_address_13,c.get(c.load("m_redragon_deprecated",super::m_redragon_deprecated::init,"REDRAGON_PROFILE0_DPI_SUBCMDS")?,v_level_9.get())?);
if c.truth({let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_level_9.get()])?));if !c.truth(left){B(c.eq(v_address_13.get(),U))}else{left}}){return Err(c.new_(c.global("Error"),&[c.concat(&[S("Redragon DPI level "),v_level_9.get(),S(" is out of range 0-4.")])])?);}
store(&v_x_14,c.call(c.load("m_redragon_deprecated",super::m_redragon_deprecated::init,"redragonEncodeDpiValue")?,U,&[v_dpiX_10.get()])?);
store(&v_y_15,c.call(c.load("m_redragon_deprecated",super::m_redragon_deprecated::init,"redragonEncodeDpiValue")?,U,&[v_dpiY_11.get()])?);
return Ok(c.call(c.load("m_redragon_holtek",super::m_redragon_holtek::init,"redragonEncodeWrite")?,U,&[v_address_13.get(),c.list(&[D(1.0),c.get(v_x_14.get(),S("value"))?,c.get(v_x_14.get(),S("range"))?,c.get(v_y_15.get(),S("value"))?,c.get(v_y_15.get(),S("range"))?])])?);
}
Ok(U)
}
// redragonEncodePollingRate @ 43
fn v_redragonEncodePollingRate_16(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_hz_17=Cell::new(U);
store(&v_hz_17,arg(args,0));
{
let v_code_18=Cell::new(U);
store(&v_code_18,c.get(c.load("m_redragon_holtek",super::m_redragon_holtek::init,"REDRAGON_POLLING_CODES")?,v_hz_17.get())?);
if c.truth(B(c.eq(v_code_18.get(),U))){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("Redragon polling rate "),v_hz_17.get(),S(" Hz was never observed; supported: "),c.method(c.load("m_redragon_holtek",super::m_redragon_holtek::init,"REDRAGON_POLLING_RATES")?,S("join"),&[S(", ")])?,S(".")])])?);
}}
return Ok(c.call(c.load("m_redragon_holtek",super::m_redragon_holtek::init,"redragonEncodeWrite")?,U,&[c.load("m_redragon_deprecated",super::m_redragon_deprecated::init,"REDRAGON_POLL_SUB")?,c.list(&[v_code_18.get(),D(0.0),D(1.0),D(0.0),D(1.0),D(0.0)])])?);
}
Ok(U)
}
// redragonHello @ 51
fn v_redragonHello_19(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.call(c.load("m_redragon_holtek",super::m_redragon_holtek::init,"redragonSession")?,U,&[B(true)])?);
}
Ok(U)
}
