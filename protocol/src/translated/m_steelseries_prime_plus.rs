// Native Rust port of @openmouse/protocol 0.92.0. AGPL-3.0-or-later. See tools/translate.mjs.
// steelseries/prime-plus.js
use crate::*;
pub(super) fn init(c:&Ctx)->R{
let this=U;
c.define("m_steelseries_prime_plus","dpiToWireValue",c.func(v_dpiToWireValue_1,false,None,&[]));
c.define("m_steelseries_prime_plus","steelseriesPrimePlusDpiOptions",c.func(v_steelseriesPrimePlusDpiOptions_3,false,None,&[]));
c.define("m_steelseries_prime_plus","steelseriesPrimePlusEncodeDpiPresets",c.func(v_steelseriesPrimePlusEncodeDpiPresets_7,false,None,&[]));
c.define("m_steelseries_prime_plus","steelseriesPrimePlusEncodePollingRate",c.func(v_steelseriesPrimePlusEncodePollingRate_15,false,None,&[]));
c.define("m_steelseries_prime_plus","encodeRgb",c.func(v_encodeRgb_19,false,None,&[]));
c.define("m_steelseries_prime_plus","steelseriesPrimePlusEncodeColor",c.func(v_steelseriesPrimePlusEncodeColor_25,false,None,&[]));
c.define("m_steelseries_prime_plus","steelseriesPrimePlusEncodeLedBrightness",c.func(v_steelseriesPrimePlusEncodeLedBrightness_34,false,None,&[]));
c.define("m_steelseries_prime_plus","steelseriesPrimePlusSaveCommand",c.func(v_steelseriesPrimePlusSaveCommand_37,false,None,&[]));
c.define("m_steelseries_prime_plus","steelseriesPrimePlusEncodeButtonsMapping",c.func(v_steelseriesPrimePlusEncodeButtonsMapping_38,false,None,&[]));
c.define("m_steelseries_prime_plus","PRIME_PLUS_REPORT_ID",D(0.0));
c.define("m_steelseries_prime_plus","PRIME_PLUS_COMMAND",c.obj(&[(S("sensitivity"),c.list(&[D(97.0)])),
(S("pollingRate"),c.list(&[D(93.0)])),
(S("color"),c.list(&[D(98.0),D(1.0)])),
(S("ledBrightness"),c.list(&[D(95.0)])),
(S("buttonsMapping"),c.list(&[D(91.0)]))]));
c.define("m_steelseries_prime_plus","COLOR_SUFFIX",c.list(&[D(0.0),D(0.0),D(0.0),D(0.0),D(0.0),D(0.0),D(0.0),D(0.0),D(0.0),D(0.0),D(0.0),D(0.0),D(0.0),D(0.0),D(0.0),D(255.0)]));
c.define("m_steelseries_prime_plus","PRIME_PLUS_SAVE_COMMAND",c.list(&[D(89.0)]));
c.define("m_steelseries_prime_plus","PRIME_PLUS_POLLING_RATES",c.list(&[D(125.0),D(250.0),D(500.0),D(1000.0)]));
c.define("m_steelseries_prime_plus","POLLING_RATE_TO_BYTE",c.new_(c.global("Map"),&[c.list(&[c.list(&[D(1000.0),D(1.0)]),c.list(&[D(500.0),D(2.0)]),c.list(&[D(250.0),D(3.0)]),c.list(&[D(125.0),D(4.0)])])])?);
c.define("m_steelseries_prime_plus","PRIME_PLUS_DPI_MIN",D(50.0));
c.define("m_steelseries_prime_plus","PRIME_PLUS_DPI_MAX",D(18000.0));
c.define("m_steelseries_prime_plus","PRIME_PLUS_DPI_STEP",D(50.0));
c.define("m_steelseries_prime_plus","PRIME_PLUS_MAX_DPI_PRESETS",D(5.0));
c.define("m_steelseries_prime_plus","PRIME_PLUS_LED_BRIGHTNESS_MAX",D(256.0));
c.define("m_steelseries_prime_plus","PrimePlusProtocolError",{let class=c.class("PrimePlusProtocolError",c.global("Error"),U,U,&[]);class});
c.define("m_steelseries_prime_plus","PRIME_PLUS_BUTTONS",c.obj(&[(S("button1"),c.obj(&[(S("id"),D(1.0)),
(S("offset"),D(0.0))])),
(S("button2"),c.obj(&[(S("id"),D(2.0)),
(S("offset"),D(5.0))])),
(S("button3"),c.obj(&[(S("id"),D(3.0)),
(S("offset"),D(10.0))])),
(S("button4"),c.obj(&[(S("id"),D(4.0)),
(S("offset"),D(15.0))])),
(S("button5"),c.obj(&[(S("id"),D(5.0)),
(S("offset"),D(20.0))])),
(S("button6"),c.obj(&[(S("id"),D(6.0)),
(S("offset"),D(25.0))]))]));
c.define("m_steelseries_prime_plus","PRIME_PLUS_BUTTON_FIELD_LENGTH",D(5.0));
c.define("m_steelseries_prime_plus","PRIME_PLUS_BUTTON_DISABLE",D(0.0));
c.define("m_steelseries_prime_plus","PRIME_PLUS_BUTTON_DPI_SWITCH",D(48.0));
c.define("m_steelseries_prime_plus","PRIME_PLUS_BUTTON_SCROLL_UP",D(49.0));
c.define("m_steelseries_prime_plus","PRIME_PLUS_BUTTON_SCROLL_DOWN",D(50.0));
c.define("m_steelseries_prime_plus","PRIME_PLUS_BUTTON_KEYBOARD",D(81.0));
c.define("m_steelseries_prime_plus","PRIME_PLUS_BUTTON_MULTIMEDIA",D(97.0));
Ok(U)
}
// dpiToWireValue @ 127
fn v_dpiToWireValue_1(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_dpi_2=Cell::new(U);
store(&v_dpi_2,arg(args,0));
{

if c.truth({let left={let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_dpi_2.get()])?));if !c.truth(left){B(c.cmp(v_dpi_2.get(),c.load("m_steelseries_prime_plus",super::m_steelseries_prime_plus::init,"PRIME_PLUS_DPI_MIN")?)<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_dpi_2.get(),c.load("m_steelseries_prime_plus",super::m_steelseries_prime_plus::init,"PRIME_PLUS_DPI_MAX")?)>0.0)}else{left}};if !c.truth(left){B(!c.eq(D(c.num(D(c.num(v_dpi_2.get())-c.num(c.load("m_steelseries_prime_plus",super::m_steelseries_prime_plus::init,"PRIME_PLUS_DPI_MIN")?)))%c.num(c.load("m_steelseries_prime_plus",super::m_steelseries_prime_plus::init,"PRIME_PLUS_DPI_STEP")?)),D(0.0)))}else{left}}){{

return Err(c.new_(c.load("m_steelseries_prime_plus",super::m_steelseries_prime_plus::init,"PrimePlusProtocolError")?,&[c.concat(&[S("SteelSeries Prime+ DPI must be "),c.load("m_steelseries_prime_plus",super::m_steelseries_prime_plus::init,"PRIME_PLUS_DPI_MIN")?,S("–"),c.method(c.load("m_steelseries_prime_plus",super::m_steelseries_prime_plus::init,"PRIME_PLUS_DPI_MAX")?,S("toLocaleString"),&[S("en-US")])?,S(" in "),c.load("m_steelseries_prime_plus",super::m_steelseries_prime_plus::init,"PRIME_PLUS_DPI_STEP")?,S(" DPI steps.")])])?);
}}
return Ok(c.add(D(c.num(D(c.num(v_dpi_2.get())-c.num(c.load("m_steelseries_prime_plus",super::m_steelseries_prime_plus::init,"PRIME_PLUS_DPI_MIN")?)))/c.num(c.load("m_steelseries_prime_plus",super::m_steelseries_prime_plus::init,"PRIME_PLUS_DPI_STEP")?)),D(1.0)));
}
Ok(U)
}
// steelseriesPrimePlusDpiOptions @ 134
fn v_steelseriesPrimePlusDpiOptions_3(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_options_4=Cell::new(U);
store(&v_options_4,c.list(&[]));
{let v_dpi_6=Cell::new(U);store(&v_dpi_6,c.load("m_steelseries_prime_plus",super::m_steelseries_prime_plus::init,"PRIME_PLUS_DPI_MIN")?);'v_loop_5: while c.truth(B(c.cmp(v_dpi_6.get(),c.load("m_steelseries_prime_plus",super::m_steelseries_prime_plus::init,"PRIME_PLUS_DPI_MAX")?)<=0.0)){c.step()?;'v_loop_5_next: {{

let _=c.method(v_options_4.get(),S("push"),&[v_dpi_6.get()])?;
}}let _={let old=v_dpi_6.get();let new=c.add(old,c.load("m_steelseries_prime_plus",super::m_steelseries_prime_plus::init,"PRIME_PLUS_DPI_STEP")?);store(&v_dpi_6,new);new};}}
return Ok(v_options_4.get());
}
Ok(U)
}
// steelseriesPrimePlusEncodeDpiPresets @ 147
fn v_steelseriesPrimePlusEncodeDpiPresets_7(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_presets_8=Cell::new(U);
let v_selectedIndex_9=Cell::new(U);
store(&v_presets_8,arg(args,0));
store(&v_selectedIndex_9,arg(args,1));
{
let v_encoded_10=Cell::new(U);
if c.truth({let left=B(c.cmp(c.get(v_presets_8.get(),S("length"))?,D(1.0))<0.0);if !c.truth(left){B(c.cmp(c.get(v_presets_8.get(),S("length"))?,c.load("m_steelseries_prime_plus",super::m_steelseries_prime_plus::init,"PRIME_PLUS_MAX_DPI_PRESETS")?)>0.0)}else{left}}){{

return Err(c.new_(c.load("m_steelseries_prime_plus",super::m_steelseries_prime_plus::init,"PrimePlusProtocolError")?,&[c.concat(&[S("SteelSeries Prime+ supports 1–"),c.load("m_steelseries_prime_plus",super::m_steelseries_prime_plus::init,"PRIME_PLUS_MAX_DPI_PRESETS")?,S(" DPI presets.")])])?);
}}
if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_selectedIndex_9.get()])?));if !c.truth(left){B(c.cmp(v_selectedIndex_9.get(),D(0.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_selectedIndex_9.get(),c.get(v_presets_8.get(),S("length"))?)>=0.0)}else{left}}){{

return Err(c.new_(c.load("m_steelseries_prime_plus",super::m_steelseries_prime_plus::init,"PrimePlusProtocolError")?,&[c.concat(&[S("Selected DPI preset must be an index into the "),c.get(v_presets_8.get(),S("length"))?,S(" presets being written.")])])?);
}}
store(&v_encoded_10,c.list(&[]));
{'v_loop_11: for elem in c.items(v_presets_8.get())?{c.step()?;let v_dpi_12=Cell::new(U);store(&v_dpi_12,elem);'v_loop_11_next: {{
let v_value_13=Cell::new(U);
store(&v_value_13,c.call(c.load("m_steelseries_prime_plus",super::m_steelseries_prime_plus::init,"dpiToWireValue")?,U,&[v_dpi_12.get()])?);
let _=c.method(v_encoded_10.get(),S("push"),&[D((c.int(v_value_13.get())&c.int(D(255.0)))as f64),D((c.int(D((c.int(v_value_13.get())>>(c.int(D(8.0))&31))as f64))&c.int(D(255.0)))as f64)])?;
}}}}
return Ok(c.new_(c.global("Uint8Array"),&[c.list(&{let mut v_v_14=Vec::new();v_v_14.extend(c.items(c.get(c.load("m_steelseries_prime_plus",super::m_steelseries_prime_plus::init,"PRIME_PLUS_COMMAND")?,S("sensitivity"))?)?);v_v_14.push(c.get(v_presets_8.get(),S("length"))?);v_v_14.push(v_selectedIndex_9.get());v_v_14.extend(c.items(v_encoded_10.get())?);v_v_14})])?);
}
Ok(U)
}
// steelseriesPrimePlusEncodePollingRate @ 162
fn v_steelseriesPrimePlusEncodePollingRate_15(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_pollingRateHz_16=Cell::new(U);
store(&v_pollingRateHz_16,arg(args,0));
{
let v_byte_17=Cell::new(U);
store(&v_byte_17,c.method(c.load("m_steelseries_prime_plus",super::m_steelseries_prime_plus::init,"POLLING_RATE_TO_BYTE")?,S("get"),&[v_pollingRateHz_16.get()])?);
if c.truth(B(c.eq(v_byte_17.get(),U))){{

return Err(c.new_(c.load("m_steelseries_prime_plus",super::m_steelseries_prime_plus::init,"PrimePlusProtocolError")?,&[S("SteelSeries Prime+ supports 125, 250, 500, or 1000 Hz polling.")])?);
}}
return Ok(c.new_(c.global("Uint8Array"),&[c.list(&{let mut v_v_18=Vec::new();v_v_18.extend(c.items(c.get(c.load("m_steelseries_prime_plus",super::m_steelseries_prime_plus::init,"PRIME_PLUS_COMMAND")?,S("pollingRate"))?)?);v_v_18.push(v_byte_17.get());v_v_18})])?);
}
Ok(U)
}
// encodeRgb @ 169
fn v_encodeRgb_19(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_r_20=Cell::new(U);
let v_g_21=Cell::new(U);
let v_b_22=Cell::new(U);
store(&v_r_20,arg(args,0));
store(&v_g_21,arg(args,1));
store(&v_b_22,arg(args,2));
{

{'v_loop_23: for elem in c.items(c.list(&[v_r_20.get(),v_g_21.get(),v_b_22.get()]))?{c.step()?;let v_channel_24=Cell::new(U);store(&v_channel_24,elem);'v_loop_23_next: {{

if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_channel_24.get()])?));if !c.truth(left){B(c.cmp(v_channel_24.get(),D(0.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_channel_24.get(),D(255.0))>0.0)}else{left}}){{

return Err(c.new_(c.load("m_steelseries_prime_plus",super::m_steelseries_prime_plus::init,"PrimePlusProtocolError")?,&[S("RGB channels must be integers 0–255.")])?);
}}
}}}}
return Ok(c.list(&[v_r_20.get(),v_g_21.get(),v_b_22.get()]));
}
Ok(U)
}
// steelseriesPrimePlusEncodeColor @ 178
fn v_steelseriesPrimePlusEncodeColor_25(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_r_26=Cell::new(U);
let v_g_27=Cell::new(U);
let v_b_28=Cell::new(U);
store(&v_r_26,arg(args,0));
store(&v_g_27,arg(args,1));
store(&v_b_28,arg(args,2));
{
let v_red_29=Cell::new(U);
let v_green_30=Cell::new(U);
let v_blue_31=Cell::new(U);
let v_v_32=c.call(c.load("m_steelseries_prime_plus",super::m_steelseries_prime_plus::init,"encodeRgb")?,U,&[v_r_26.get(),v_g_27.get(),v_b_28.get()])?;store(&v_red_29,c.get(v_v_32,D(0.0))?);store(&v_green_30,c.get(v_v_32,D(1.0))?);store(&v_blue_31,c.get(v_v_32,D(2.0))?);
return Ok(c.new_(c.global("Uint8Array"),&[c.list(&{let mut v_v_33=Vec::new();v_v_33.extend(c.items(c.get(c.load("m_steelseries_prime_plus",super::m_steelseries_prime_plus::init,"PRIME_PLUS_COMMAND")?,S("color"))?)?);v_v_33.push(v_red_29.get());v_v_33.push(v_green_30.get());v_v_33.push(v_blue_31.get());v_v_33.extend(c.items(c.load("m_steelseries_prime_plus",super::m_steelseries_prime_plus::init,"COLOR_SUFFIX")?)?);v_v_33})])?);
}
Ok(U)
}
// steelseriesPrimePlusEncodeLedBrightness @ 187
fn v_steelseriesPrimePlusEncodeLedBrightness_34(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_level_35=Cell::new(U);
store(&v_level_35,arg(args,0));
{

if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_level_35.get()])?));if !c.truth(left){B(c.cmp(v_level_35.get(),D(0.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_level_35.get(),c.load("m_steelseries_prime_plus",super::m_steelseries_prime_plus::init,"PRIME_PLUS_LED_BRIGHTNESS_MAX")?)>0.0)}else{left}}){{

return Err(c.new_(c.load("m_steelseries_prime_plus",super::m_steelseries_prime_plus::init,"PrimePlusProtocolError")?,&[c.concat(&[S("SteelSeries Prime+ LED brightness must be an integer 0–"),c.load("m_steelseries_prime_plus",super::m_steelseries_prime_plus::init,"PRIME_PLUS_LED_BRIGHTNESS_MAX")?,S(".")])])?);
}}
return Ok(c.new_(c.global("Uint8Array"),&[c.list(&{let mut v_v_36=Vec::new();v_v_36.extend(c.items(c.get(c.load("m_steelseries_prime_plus",super::m_steelseries_prime_plus::init,"PRIME_PLUS_COMMAND")?,S("ledBrightness"))?)?);v_v_36.push(D((c.int(v_level_35.get())&c.int(D(255.0)))as f64));v_v_36.push(D((c.int(D((c.int(v_level_35.get())>>(c.int(D(8.0))&31))as f64))&c.int(D(255.0)))as f64));v_v_36})])?);
}
Ok(U)
}
// steelseriesPrimePlusSaveCommand @ 194
fn v_steelseriesPrimePlusSaveCommand_37(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.new_(c.global("Uint8Array"),&[c.load("m_steelseries_prime_plus",super::m_steelseries_prime_plus::init,"PRIME_PLUS_SAVE_COMMAND")?])?);
}
Ok(U)
}
// steelseriesPrimePlusEncodeButtonsMapping @ 219
fn v_steelseriesPrimePlusEncodeButtonsMapping_38(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_mapping_39=Cell::new(U);
store(&v_mapping_39,arg(args,0));
{
let v_names_40=Cell::new(U);
let v_packet_41=Cell::new(U);
store(&v_names_40,c.method(c.global("Object"),S("keys"),&[c.load("m_steelseries_prime_plus",super::m_steelseries_prime_plus::init,"PRIME_PLUS_BUTTONS")?])?);
store(&v_packet_41,c.method(c.new_(c.global("Array"),&[D(c.num(c.get(v_names_40.get(),S("length"))?)*c.num(c.load("m_steelseries_prime_plus",super::m_steelseries_prime_plus::init,"PRIME_PLUS_BUTTON_FIELD_LENGTH")?))])?,S("fill"),&[D(0.0)])?);
{'v_loop_42: for elem in c.items(c.method(c.global("Object"),S("entries"),&[v_mapping_39.get()])?)?{c.step()?;let v_name_43=Cell::new(U);
let v_action_44=Cell::new(U);let v_v_45=elem;store(&v_name_43,c.get(v_v_45,D(0.0))?);store(&v_action_44,c.get(v_v_45,D(1.0))?);'v_loop_42_next: {{
let v_slot_46=Cell::new(U);
let v_offset_47=Cell::new(U);
store(&v_slot_46,c.get(c.load("m_steelseries_prime_plus",super::m_steelseries_prime_plus::init,"PRIME_PLUS_BUTTONS")?,v_name_43.get())?);
if c.truth(B(!c.truth(v_slot_46.get()))){{

return Err(c.new_(c.load("m_steelseries_prime_plus",super::m_steelseries_prime_plus::init,"PrimePlusProtocolError")?,&[c.concat(&[S("Unknown SteelSeries Prime+ button \""),v_name_43.get(),S("\".")])])?);
}}
let v_v_48=v_slot_46.get();store(&v_offset_47,c.get(v_v_48,S("offset"))?);
'v_switch_49:{let disc=c.get(v_action_44.get(),S("type"))?;let start=if c.eq(disc,S("button")){0}else if c.eq(disc,S("disabled")){1}else if c.eq(disc,S("dpiSwitch")){2}else if c.eq(disc,S("scrollUp")){3}else if c.eq(disc,S("scrollDown")){4}else if c.eq(disc,S("keyboard")){5}else if c.eq(disc,S("multimedia")){6}else {7};if start<=0 {{
let v_target_50=Cell::new(U);
store(&v_target_50,c.get(c.load("m_steelseries_prime_plus",super::m_steelseries_prime_plus::init,"PRIME_PLUS_BUTTONS")?,c.get(v_action_44.get(),S("target"))?)?);
if c.truth(B(!c.truth(v_target_50.get()))){{

return Err(c.new_(c.load("m_steelseries_prime_plus",super::m_steelseries_prime_plus::init,"PrimePlusProtocolError")?,&[c.concat(&[S("Unknown SteelSeries Prime+ button target \""),c.get(v_action_44.get(),S("target"))?,S("\".")])])?);
}}
let _={let obj=v_packet_41.get();let key=v_offset_47.get();c.set(obj,key,c.get(v_target_50.get(),S("id"))?)?};
break 'v_switch_49;
}}
if start<=1 {{

let _={let obj=v_packet_41.get();let key=v_offset_47.get();c.set(obj,key,c.load("m_steelseries_prime_plus",super::m_steelseries_prime_plus::init,"PRIME_PLUS_BUTTON_DISABLE")?)?};
break 'v_switch_49;
}}
if start<=2 {{

let _={let obj=v_packet_41.get();let key=v_offset_47.get();c.set(obj,key,c.load("m_steelseries_prime_plus",super::m_steelseries_prime_plus::init,"PRIME_PLUS_BUTTON_DPI_SWITCH")?)?};
break 'v_switch_49;
}}
if start<=3 {{

let _={let obj=v_packet_41.get();let key=v_offset_47.get();c.set(obj,key,c.load("m_steelseries_prime_plus",super::m_steelseries_prime_plus::init,"PRIME_PLUS_BUTTON_SCROLL_UP")?)?};
break 'v_switch_49;
}}
if start<=4 {{

let _={let obj=v_packet_41.get();let key=v_offset_47.get();c.set(obj,key,c.load("m_steelseries_prime_plus",super::m_steelseries_prime_plus::init,"PRIME_PLUS_BUTTON_SCROLL_DOWN")?)?};
break 'v_switch_49;
}}
if start<=5 {{

if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[c.get(v_action_44.get(),S("code"))?])?));if !c.truth(left){B(c.cmp(c.get(v_action_44.get(),S("code"))?,D(0.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(c.get(v_action_44.get(),S("code"))?,D(255.0))>0.0)}else{left}}){{

return Err(c.new_(c.load("m_steelseries_prime_plus",super::m_steelseries_prime_plus::init,"PrimePlusProtocolError")?,&[S("Keyboard scan codes must be integers 0–255.")])?);
}}
let _={let obj=v_packet_41.get();let key=v_offset_47.get();c.set(obj,key,c.load("m_steelseries_prime_plus",super::m_steelseries_prime_plus::init,"PRIME_PLUS_BUTTON_KEYBOARD")?)?};
let _={let obj=v_packet_41.get();let key=c.add(v_offset_47.get(),D(1.0));c.set(obj,key,c.get(v_action_44.get(),S("code"))?)?};
break 'v_switch_49;
}}
if start<=6 {{

if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[c.get(v_action_44.get(),S("code"))?])?));if !c.truth(left){B(c.cmp(c.get(v_action_44.get(),S("code"))?,D(0.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(c.get(v_action_44.get(),S("code"))?,D(255.0))>0.0)}else{left}}){{

return Err(c.new_(c.load("m_steelseries_prime_plus",super::m_steelseries_prime_plus::init,"PrimePlusProtocolError")?,&[S("Multimedia key codes must be integers 0–255.")])?);
}}
let _={let obj=v_packet_41.get();let key=v_offset_47.get();c.set(obj,key,c.load("m_steelseries_prime_plus",super::m_steelseries_prime_plus::init,"PRIME_PLUS_BUTTON_MULTIMEDIA")?)?};
let _={let obj=v_packet_41.get();let key=c.add(v_offset_47.get(),D(1.0));c.set(obj,key,c.get(v_action_44.get(),S("code"))?)?};
break 'v_switch_49;
}}
if start<=7 {{

return Err(c.new_(c.load("m_steelseries_prime_plus",super::m_steelseries_prime_plus::init,"PrimePlusProtocolError")?,&[c.concat(&[S("Unsupported SteelSeries Prime+ button action.")])])?);
}}}
}}}}
return Ok(c.new_(c.global("Uint8Array"),&[c.list(&{let mut v_v_51=Vec::new();v_v_51.extend(c.items(c.get(c.load("m_steelseries_prime_plus",super::m_steelseries_prime_plus::init,"PRIME_PLUS_COMMAND")?,S("buttonsMapping"))?)?);v_v_51.extend(c.items(v_packet_41.get())?);v_v_51})])?);
}
Ok(U)
}
