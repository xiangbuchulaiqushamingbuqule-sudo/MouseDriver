// Native Rust port of @openmouse/protocol 0.92.0. AGPL-3.0-or-later. See tools/translate.mjs.
// logitech/dpi.js
use crate::*;
pub(super) fn init(c:&Ctx)->R{
let this=U;
c.define("m_logitech_dpi","snapDpi",c.func(v_snapDpi_1,false,None,&[]));
Ok(U)
}
// callback @ 4
fn v_callback_8(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_a_9=Cell::new(U);
let v_b_10=Cell::new(U);
store(&v_a_9,arg(args,0));
store(&v_b_10,arg(args,1));
Ok(D(c.num(v_a_9.get())-c.num(v_b_10.get())))
}
// callback @ 5
fn v_callback_12(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_requested_3=caps[0];
let v_best_13=Cell::new(U);
let v_option_14=Cell::new(U);
store(&v_best_13,arg(args,0));
store(&v_option_14,arg(args,1));
Ok({if c.truth(B(c.cmp(c.method(c.global("Math"),S("abs"),&[D(c.num(v_option_14.get())-c.num(c.val(v_requested_3)))])?,c.method(c.global("Math"),S("abs"),&[D(c.num(v_best_13.get())-c.num(c.val(v_requested_3)))])?)<0.0)){v_option_14.get()}else{v_best_13.get()}})
}
// callback @ 8
fn v_callback_15(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_current_4=caps[0];
let v_option_16=Cell::new(U);
store(&v_option_16,arg(args,0));
Ok(B(c.cmp(v_option_16.get(),c.val(v_current_4))>0.0))
}
// callback @ 8
fn v_callback_17(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_current_4=caps[0];
let v_option_18=Cell::new(U);
store(&v_option_18,arg(args,0));
Ok(B(c.cmp(v_option_18.get(),c.val(v_current_4))<0.0))
}
// snapDpi @ 1
fn v_snapDpi_1(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_options_2=Cell::new(U);
let v_requested_3=c.slot(U);
let v_current_4=c.slot(U);
store(&v_options_2,arg(args,0));
c.assign(v_requested_3,arg(args,1));
c.assign(v_current_4,arg(args,2));
{
let v_sorted_5=Cell::new(U);
let v_nearest_6=Cell::new(U);
let v_next_7=Cell::new(U);
if c.truth(B(c.eq(c.get(v_options_2.get(),S("length"))?,D(0.0)))){return Ok(c.val(v_requested_3));}
store(&v_sorted_5,c.method(c.list(&{let mut v_v_11=Vec::new();v_v_11.extend(c.items(v_options_2.get())?);v_v_11}),S("sort"),&[c.func(v_callback_8,false,Some(this),&[])])?);
store(&v_nearest_6,c.method(v_sorted_5.get(),S("reduce"),&[c.func(v_callback_12,false,Some(this),&[v_requested_3])])?);
if c.truth({let left={let left=B(c.eq(c.val(v_current_4),U));if !c.truth(left){B(!c.eq(v_nearest_6.get(),c.val(v_current_4)))}else{left}};if !c.truth(left){B(c.eq(c.val(v_requested_3),c.val(v_current_4)))}else{left}}){return Ok(v_nearest_6.get());}
store(&v_next_7,{if c.truth(B(c.cmp(c.val(v_requested_3),c.val(v_current_4))>0.0)){c.method(v_sorted_5.get(),S("find"),&[c.func(v_callback_15,false,Some(this),&[v_current_4])])?}else{c.method(c.method(c.list(&{let mut v_v_19=Vec::new();v_v_19.extend(c.items(v_sorted_5.get())?);v_v_19}),S("reverse"),&[])?,S("find"),&[c.func(v_callback_17,false,Some(this),&[v_current_4])])?}});
return Ok({let left=v_next_7.get();if left.nil(){v_nearest_6.get()}else{left}});
}
Ok(U)
}
