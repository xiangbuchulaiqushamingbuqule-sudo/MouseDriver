// Native Rust port of @openmouse/protocol 0.92.0. AGPL-3.0-or-later. See tools/translate.mjs.
// keychron/receiver-keys.js
use crate::*;
pub(super) fn init(c:&Ctx)->R{
let this=U;
c.define("m_keychron_receiver_keys","encodeReceiverKeys",c.func(v_encodeReceiverKeys_1,false,None,&[]));
c.define("m_keychron_receiver_keys","decodeReceiverKeys",c.func(v_decodeReceiverKeys_14,false,None,&[]));
c.define("m_keychron_receiver_keys","KEYCHRON_RECEIVER_KEYS",c.list(&{let mut v_v_27=Vec::new();v_v_27.extend(c.items(c.method(c.global("Array"),S("from"),&[c.obj(&[(S("length"),D(26.0))]),c.func(v_callback_28,false,Some(this),&[])])?)?);v_v_27.extend(c.items(c.method(c.global("Array"),S("from"),&[c.obj(&[(S("length"),D(9.0))]),c.func(v_callback_31,false,Some(this),&[])])?)?);v_v_27.push(c.list(&[S("0"),D(39.0)]));v_v_27.push(c.list(&[S("Enter"),D(40.0)]));v_v_27.push(c.list(&[S("Escape"),D(41.0)]));v_v_27.push(c.list(&[S("Backspace"),D(42.0)]));v_v_27.push(c.list(&[S("Tab"),D(43.0)]));v_v_27.push(c.list(&[S("Space"),D(44.0)]));v_v_27.push(c.list(&[S("Minus"),D(45.0)]));v_v_27.push(c.list(&[S("Equal"),D(46.0)]));v_v_27.push(c.list(&[S("BracketLeft"),D(47.0)]));v_v_27.push(c.list(&[S("BracketRight"),D(48.0)]));v_v_27.push(c.list(&[S("Backslash"),D(49.0)]));v_v_27.push(c.list(&[S("Semicolon"),D(51.0)]));v_v_27.push(c.list(&[S("Quote"),D(52.0)]));v_v_27.push(c.list(&[S("Backquote"),D(53.0)]));v_v_27.push(c.list(&[S("Comma"),D(54.0)]));v_v_27.push(c.list(&[S("Period"),D(55.0)]));v_v_27.push(c.list(&[S("Slash"),D(56.0)]));v_v_27.push(c.list(&[S("CapsLock"),D(57.0)]));v_v_27.extend(c.items(c.method(c.global("Array"),S("from"),&[c.obj(&[(S("length"),D(12.0))]),c.func(v_callback_34,false,Some(this),&[])])?)?);v_v_27.push(c.list(&[S("PrintScreen"),D(70.0)]));v_v_27.push(c.list(&[S("ScrollLock"),D(71.0)]));v_v_27.push(c.list(&[S("Pause"),D(72.0)]));v_v_27.push(c.list(&[S("Insert"),D(73.0)]));v_v_27.push(c.list(&[S("Home"),D(74.0)]));v_v_27.push(c.list(&[S("PageUp"),D(75.0)]));v_v_27.push(c.list(&[S("Delete"),D(76.0)]));v_v_27.push(c.list(&[S("End"),D(77.0)]));v_v_27.push(c.list(&[S("PageDown"),D(78.0)]));v_v_27.push(c.list(&[S("ArrowRight"),D(79.0)]));v_v_27.push(c.list(&[S("ArrowLeft"),D(80.0)]));v_v_27.push(c.list(&[S("ArrowDown"),D(81.0)]));v_v_27.push(c.list(&[S("ArrowUp"),D(82.0)]));v_v_27.push(c.list(&[S("NumLock"),D(83.0)]));v_v_27.push(c.list(&[S("NumpadDivide"),D(84.0)]));v_v_27.push(c.list(&[S("NumpadMultiply"),D(85.0)]));v_v_27.push(c.list(&[S("NumpadSubtract"),D(86.0)]));v_v_27.push(c.list(&[S("NumpadAdd"),D(87.0)]));v_v_27.push(c.list(&[S("NumpadEnter"),D(88.0)]));v_v_27.extend(c.items(c.method(c.global("Array"),S("from"),&[c.obj(&[(S("length"),D(9.0))]),c.func(v_callback_37,false,Some(this),&[])])?)?);v_v_27.push(c.list(&[S("Numpad0"),D(98.0)]));v_v_27.push(c.list(&[S("NumpadDecimal"),D(99.0)]));v_v_27.extend(c.items(c.method(c.global("Array"),S("from"),&[c.obj(&[(S("length"),D(7.0))]),c.func(v_callback_40,false,Some(this),&[])])?)?);v_v_27.push(c.list(&[S("ControlLeft"),D(224.0)]));v_v_27.push(c.list(&[S("ShiftLeft"),D(225.0)]));v_v_27.push(c.list(&[S("AltLeft"),D(226.0)]));v_v_27.push(c.list(&[S("MetaLeft"),D(227.0)]));v_v_27.push(c.list(&[S("ControlRight"),D(228.0)]));v_v_27.push(c.list(&[S("ShiftRight"),D(229.0)]));v_v_27.push(c.list(&[S("AltRight"),D(230.0)]));v_v_27.push(c.list(&[S("MetaRight"),D(231.0)]));v_v_27}));
c.define("m_keychron_receiver_keys","KEYCHRON_RECEIVER_MODIFIERS",c.list(&[S("Ctrl"),S("Shift"),S("Alt"),S("Win"),S("RightCtrl"),S("RightShift"),S("RightAlt"),S("RightWin")]));
Ok(U)
}
// callback @ 36
fn v_callback_10(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_part_7=caps[0];
let v_name_11=Cell::new(U);
let v_v_12=arg(args,0);store(&v_name_11,c.get(v_v_12,D(0.0))?);
Ok(B(c.eq(v_name_11.get(),c.val(v_part_7))))
}
// encodeReceiverKeys @ 22
fn v_encodeReceiverKeys_1(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_action_2=Cell::new(U);
store(&v_action_2,arg(args,0));
{
let v_parts_3=Cell::new(U);
let v_modifiers_4=Cell::new(U);
let v_keys_5=Cell::new(U);
if c.truth(B(!c.truth(c.method(v_action_2.get(),S("startsWith"),&[S("Keyboard: ")])?))){return Ok(Null);}
store(&v_parts_3,c.method(c.method(v_action_2.get(),S("slice"),&[D(10.0)])?,S("split"),&[S("+")])?);
store(&v_modifiers_4,D(0.0));
store(&v_keys_5,c.list(&[]));
{'v_loop_6: for elem in c.items(v_parts_3.get())?{c.step()?;let v_part_7=c.slot(U);c.assign(v_part_7,elem);'v_loop_6_next: {{
let v_bit_8=Cell::new(U);
store(&v_bit_8,c.method(c.load("m_keychron_receiver_keys",super::m_keychron_receiver_keys::init,"KEYCHRON_RECEIVER_MODIFIERS")?,S("indexOf"),&[c.val(v_part_7)])?);
if c.truth(B(c.cmp(v_bit_8.get(),D(0.0))>=0.0)){{

if c.truth(D((c.int(v_modifiers_4.get())&c.int(D((c.int(D(1.0))<<(c.int(v_bit_8.get())&31))as f64)))as f64)){return Ok(Null);}
let _={let old=v_modifiers_4.get();let new=D((c.int(old)|c.int(D((c.int(D(1.0))<<(c.int(v_bit_8.get())&31))as f64)))as f64);store(&v_modifiers_4,new);new};
}}else{{
let v_key_9=Cell::new(U);
store(&v_key_9,c.method(c.load("m_keychron_receiver_keys",super::m_keychron_receiver_keys::init,"KEYCHRON_RECEIVER_KEYS")?,S("find"),&[c.func(v_callback_10,false,Some(this),&[v_part_7])])?);
if c.truth({let left=B(!c.truth(v_key_9.get()));if !c.truth(left){c.method(v_keys_5.get(),S("includes"),&[c.get(v_key_9.get(),D(1.0))?])?}else{left}}){return Ok(Null);}
let _=c.method(v_keys_5.get(),S("push"),&[c.get(v_key_9.get(),D(1.0))?])?;
}}
}}}}
return Ok({if c.truth({let left=B(c.cmp(c.get(v_keys_5.get(),S("length"))?,D(0.0))>0.0);if c.truth(left){B(c.cmp(c.get(v_keys_5.get(),S("length"))?,D(6.0))<=0.0)}else{left}}){c.list(&{let mut v_v_13=Vec::new();v_v_13.push(D(2.0));v_v_13.push(v_modifiers_4.get());v_v_13.extend(c.items(v_keys_5.get())?);v_v_13})}else{Null}});
}
Ok(U)
}
// callback @ 47
fn v_callback_18(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_bytes_15=caps[0];
let v___19=Cell::new(U);
let v_bit_20=Cell::new(U);
store(&v___19,arg(args,0));
store(&v_bit_20,arg(args,1));
Ok(B(!c.eq(D((c.int(c.get(c.val(v_bytes_15),D(4.0))?)&c.int(D((c.int(D(1.0))<<(c.int(v_bit_20.get())&31))as f64)))as f64),D(0.0))))
}
// callback @ 52
fn v_callback_24(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_usage_22=caps[0];
let v_code_25=Cell::new(U);
let v_v_26=arg(args,0);store(&v_code_25,c.get(v_v_26,D(1.0))?);
Ok(B(c.eq(v_code_25.get(),c.val(v_usage_22))))
}
// decodeReceiverKeys @ 44
fn v_decodeReceiverKeys_14(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_bytes_15=c.slot(U);
c.assign(v_bytes_15,arg(args,0));
{
let v_parts_16=Cell::new(U);
let v_count_17=Cell::new(U);
if c.truth({let left=B(!c.eq(c.get(c.val(v_bytes_15),D(3.0))?,D(2.0)));if !c.truth(left){B(c.cmp(c.get(c.val(v_bytes_15),S("length"))?,D(6.0))<0.0)}else{left}}){return Ok(Null);}
store(&v_parts_16,c.method(c.load("m_keychron_receiver_keys",super::m_keychron_receiver_keys::init,"KEYCHRON_RECEIVER_MODIFIERS")?,S("filter"),&[c.func(v_callback_18,false,Some(this),&[v_bytes_15])])?);
store(&v_count_17,D(0.0));
{'v_loop_21: for elem in c.items(c.method(c.val(v_bytes_15),S("slice"),&[D(5.0)])?)?{c.step()?;let v_usage_22=c.slot(U);c.assign(v_usage_22,elem);'v_loop_21_next: {{
let v_key_23=Cell::new(U);
if c.truth(B(c.eq(c.val(v_usage_22),D(0.0)))){break 'v_loop_21;}
store(&v_key_23,c.method(c.load("m_keychron_receiver_keys",super::m_keychron_receiver_keys::init,"KEYCHRON_RECEIVER_KEYS")?,S("find"),&[c.func(v_callback_24,false,Some(this),&[v_usage_22])])?);
if c.truth({let left=B(!c.truth(v_key_23.get()));if !c.truth(left){B(c.cmp({let old=v_count_17.get();let new=c.add(old,D(1.0));store(&v_count_17,new);new},D(6.0))>0.0)}else{left}}){return Ok(Null);}
let _=c.method(v_parts_16.get(),S("push"),&[c.get(v_key_23.get(),D(0.0))?])?;
}}}}
return Ok({if c.truth(v_count_17.get()){c.concat(&[S("Keyboard: "),c.method(v_parts_16.get(),S("join"),&[S("+")])?,S("")])}else{Null}});
}
Ok(U)
}
// callback @ 3
fn v_callback_28(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v___29=Cell::new(U);
let v_i_30=Cell::new(U);
store(&v___29,arg(args,0));
store(&v_i_30,arg(args,1));
Ok(c.list(&[c.method(c.global("String"),S("fromCharCode"),&[c.add(D(65.0),v_i_30.get())])?,c.add(D(4.0),v_i_30.get())]))
}
// callback @ 4
fn v_callback_31(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v___32=Cell::new(U);
let v_i_33=Cell::new(U);
store(&v___32,arg(args,0));
store(&v_i_33,arg(args,1));
Ok(c.list(&[c.call(c.global("String"),U,&[c.add(v_i_33.get(),D(1.0))])?,c.add(D(30.0),v_i_33.get())]))
}
// callback @ 8
fn v_callback_34(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v___35=Cell::new(U);
let v_i_36=Cell::new(U);
store(&v___35,arg(args,0));
store(&v_i_36,arg(args,1));
Ok(c.list(&[c.concat(&[S("F"),c.add(v_i_36.get(),D(1.0)),S("")]),c.add(D(58.0),v_i_36.get())]))
}
// callback @ 14
fn v_callback_37(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v___38=Cell::new(U);
let v_i_39=Cell::new(U);
store(&v___38,arg(args,0));
store(&v_i_39,arg(args,1));
Ok(c.list(&[c.concat(&[S("Numpad"),c.add(v_i_39.get(),D(1.0)),S("")]),c.add(D(89.0),v_i_39.get())]))
}
// callback @ 16
fn v_callback_40(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v___41=Cell::new(U);
let v_i_42=Cell::new(U);
store(&v___41,arg(args,0));
store(&v_i_42,arg(args,1));
Ok(c.list(&[c.concat(&[S("F"),c.add(v_i_42.get(),D(13.0)),S("")]),c.add(D(104.0),v_i_42.get())]))
}
