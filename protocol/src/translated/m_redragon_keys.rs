// Native Rust port of @openmouse/protocol 0.92.0. AGPL-3.0-or-later. See tools/translate.mjs.
// redragon/keys.js
use crate::*;
pub(super) fn init(c:&Ctx)->R{
let this=U;
c.define("m_redragon_keys","keyName",c.func(v_keyName_1,false,None,&[]));
c.define("m_redragon_keys","MODIFIER_NAMES",c.list(&[c.list(&[D(1.0),S("Ctrl")]),c.list(&[D(2.0),S("Shift")]),c.list(&[D(4.0),S("Alt")]),c.list(&[D(8.0),S("Win")])]));
c.define("m_redragon_keys","KEY_USAGES",c.list(&{let mut v_v_18=Vec::new();v_v_18.extend(c.items(c.method(c.global("Array"),S("from"),&[c.obj(&[(S("length"),D(26.0))]),c.func(v_callback_19,false,Some(this),&[])])?)?);v_v_18.extend(c.items(c.method(c.global("Array"),S("from"),&[c.obj(&[(S("length"),D(9.0))]),c.func(v_callback_22,false,Some(this),&[])])?)?);v_v_18.push(c.list(&[S("0"),D(39.0)]));v_v_18.push(c.list(&[S("Enter"),D(40.0)]));v_v_18.push(c.list(&[S("Escape"),D(41.0)]));v_v_18.push(c.list(&[S("Backspace"),D(42.0)]));v_v_18.push(c.list(&[S("Tab"),D(43.0)]));v_v_18.push(c.list(&[S("Space"),D(44.0)]));v_v_18.push(c.list(&[S("-"),D(45.0)]));v_v_18.push(c.list(&[S("="),D(46.0)]));v_v_18.push(c.list(&[S("["),D(47.0)]));v_v_18.push(c.list(&[S("]"),D(48.0)]));v_v_18.push(c.list(&[S("\\"),D(49.0)]));v_v_18.push(c.list(&[S(";"),D(51.0)]));v_v_18.push(c.list(&[S("'"),D(52.0)]));v_v_18.push(c.list(&[S("`"),D(53.0)]));v_v_18.push(c.list(&[S(","),D(54.0)]));v_v_18.push(c.list(&[S("."),D(55.0)]));v_v_18.push(c.list(&[S("/"),D(56.0)]));v_v_18.push(c.list(&[S("Caps Lock"),D(57.0)]));v_v_18.extend(c.items(c.method(c.global("Array"),S("from"),&[c.obj(&[(S("length"),D(12.0))]),c.func(v_callback_25,false,Some(this),&[])])?)?);v_v_18.push(c.list(&[S("Print Screen"),D(70.0)]));v_v_18.push(c.list(&[S("Scroll Lock"),D(71.0)]));v_v_18.push(c.list(&[S("Pause"),D(72.0)]));v_v_18.push(c.list(&[S("Insert"),D(73.0)]));v_v_18.push(c.list(&[S("Home"),D(74.0)]));v_v_18.push(c.list(&[S("Page Up"),D(75.0)]));v_v_18.push(c.list(&[S("Delete"),D(76.0)]));v_v_18.push(c.list(&[S("End"),D(77.0)]));v_v_18.push(c.list(&[S("Page Down"),D(78.0)]));v_v_18.push(c.list(&[S("Right arrow"),D(79.0)]));v_v_18.push(c.list(&[S("Left arrow"),D(80.0)]));v_v_18.push(c.list(&[S("Down arrow"),D(81.0)]));v_v_18.push(c.list(&[S("Up arrow"),D(82.0)]));v_v_18}));
c.define("m_redragon_keys","NUMPAD_USAGES",c.list(&{let mut v_v_28=Vec::new();v_v_28.push(c.list(&[S("Num Lock"),D(83.0)]));v_v_28.push(c.list(&[S("Numpad /"),D(84.0)]));v_v_28.push(c.list(&[S("Numpad *"),D(85.0)]));v_v_28.push(c.list(&[S("Numpad -"),D(86.0)]));v_v_28.push(c.list(&[S("Numpad +"),D(87.0)]));v_v_28.push(c.list(&[S("Numpad Enter"),D(88.0)]));v_v_28.extend(c.items(c.method(c.global("Array"),S("from"),&[c.obj(&[(S("length"),D(9.0))]),c.func(v_callback_29,false,Some(this),&[])])?)?);v_v_28.push(c.list(&[S("Numpad 0"),D(98.0)]));v_v_28.push(c.list(&[S("Numpad ."),D(99.0)]));v_v_28}));
c.define("m_redragon_keys","SHORTCUTS",c.literal("[[\"Copy\",1,\"C\"],[\"Cut\",1,\"X\"],[\"Paste\",1,\"V\"],[\"Select all\",1,\"A\"],[\"Undo\",1,\"Z\"],[\"Redo\",1,\"Y\"],[\"Find\",1,\"F\"],[\"New\",1,\"N\"],[\"Print\",1,\"P\"],[\"Save\",1,\"S\"],[\"Switch window\",4,\"Tab\"],[\"Close window\",4,\"F4\"],[\"File explorer\",8,\"E\"],[\"Run\",8,\"R\"],[\"Show desktop\",8,\"D\"],[\"Lock PC\",8,\"L\"]]")?);
Ok(U)
}
// callback @ 37
fn v_callback_8(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_usage_3=caps[0];
let v_value_9=Cell::new(U);
let v_v_10=arg(args,0);store(&v_value_9,c.get(v_v_10,D(1.0))?);
Ok(B(c.eq(v_value_9.get(),c.val(v_usage_3))))
}
// callback @ 40
fn v_callback_12(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_name_13=Cell::new(U);
let v_v_14=arg(args,0);store(&v_name_13,c.get(v_v_14,D(1.0))?);
Ok(v_name_13.get())
}
// callback @ 40
fn v_callback_15(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_modifiers_2=caps[0];
let v_bit_16=Cell::new(U);
let v_v_17=arg(args,0);store(&v_bit_16,c.get(v_v_17,D(0.0))?);
Ok(D((c.int(c.val(v_modifiers_2))&c.int(v_bit_16.get()))as f64))
}
// keyName @ 36
fn v_keyName_1(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_modifiers_2=c.slot(U);
let v_usage_3=c.slot(U);
let v_keys_4=Cell::new(U);
c.assign(v_modifiers_2,arg(args,0));
c.assign(v_usage_3,arg(args,1));
let v_v_5=arg(args,2);store(&v_keys_4,if v_v_5.undef(){c.load("m_redragon_keys",super::m_redragon_keys::init,"KEY_USAGES")?}else{v_v_5});
{
let v_key_6=Cell::new(U);
store(&v_key_6,'v_opt_7: {c.get({let optional=c.method(v_keys_4.get(),S("find"),&[c.func(v_callback_8,false,Some(this),&[v_usage_3])])?;if optional.nil(){break 'v_opt_7 U;}optional},D(0.0))?});
if c.truth({let left=B(c.eq(v_key_6.get(),U));if !c.truth(left){B(!c.eq(D((c.int(c.val(v_modifiers_2))&c.int(D((!c.int(D(15.0)))as f64)))as f64),D(0.0)))}else{left}}){return Ok(Null);}
return Ok(c.method(c.list(&{let mut v_v_11=Vec::new();v_v_11.extend(c.items(c.method(c.method(c.load("m_redragon_keys",super::m_redragon_keys::init,"MODIFIER_NAMES")?,S("filter"),&[c.func(v_callback_15,false,Some(this),&[v_modifiers_2])])?,S("map"),&[c.func(v_callback_12,false,Some(this),&[])])?)?);v_v_11.push(v_key_6.get());v_v_11}),S("join"),&[S("+")])?);
}
Ok(U)
}
// callback @ 9
fn v_callback_19(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v___20=Cell::new(U);
let v_index_21=Cell::new(U);
store(&v___20,arg(args,0));
store(&v_index_21,arg(args,1));
Ok(c.list(&[c.method(c.global("String"),S("fromCharCode"),&[c.add(D(65.0),v_index_21.get())])?,c.add(D(4.0),v_index_21.get())]))
}
// callback @ 10
fn v_callback_22(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v___23=Cell::new(U);
let v_index_24=Cell::new(U);
store(&v___23,arg(args,0));
store(&v_index_24,arg(args,1));
Ok(c.list(&[c.call(c.global("String"),U,&[c.add(v_index_24.get(),D(1.0))])?,c.add(D(30.0),v_index_24.get())]))
}
// callback @ 15
fn v_callback_25(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v___26=Cell::new(U);
let v_index_27=Cell::new(U);
store(&v___26,arg(args,0));
store(&v_index_27,arg(args,1));
Ok(c.list(&[c.concat(&[S("F"),c.add(v_index_27.get(),D(1.0)),S("")]),c.add(D(58.0),v_index_27.get())]))
}
// callback @ 24
fn v_callback_29(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v___30=Cell::new(U);
let v_index_31=Cell::new(U);
store(&v___30,arg(args,0));
store(&v_index_31,arg(args,1));
Ok(c.list(&[c.concat(&[S("Numpad "),c.add(v_index_31.get(),D(1.0)),S("")]),c.add(D(89.0),v_index_31.get())]))
}
