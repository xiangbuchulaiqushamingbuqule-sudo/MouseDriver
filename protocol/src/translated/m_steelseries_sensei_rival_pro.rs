// Native Rust port of @openmouse/protocol 0.92.0. AGPL-3.0-or-later. See tools/translate.mjs.
// steelseries/sensei-rival-pro.js
use crate::*;
pub(super) fn init(c:&Ctx)->R{
let this=U;
c.define("m_steelseries_sensei_rival_pro","steelseriesSenseiRivalProDpiOptions",c.func(v_steelseriesSenseiRivalProDpiOptions_1,false,None,&[]));
c.define("m_steelseries_sensei_rival_pro","checkByte",c.func(v_checkByte_5,false,None,&[]));
c.define("m_steelseries_sensei_rival_pro","checkDpi",c.func(v_checkDpi_8,false,None,&[]));
c.define("m_steelseries_sensei_rival_pro","encodePreset",c.func(v_encodePreset_10,false,None,&[]));
c.define("m_steelseries_sensei_rival_pro","steelseriesSenseiRivalProEncodeDpiPresets",c.func(v_steelseriesSenseiRivalProEncodeDpiPresets_12,false,None,&[]));
c.define("m_steelseries_sensei_rival_pro","pollingRateToByte",c.func(v_pollingRateToByte_16,false,None,&[]));
c.define("m_steelseries_sensei_rival_pro","steelseriesSenseiRivalProEncodePollingRate",c.func(v_steelseriesSenseiRivalProEncodePollingRate_19,false,None,&[]));
c.define("m_steelseries_sensei_rival_pro","steelseriesSenseiRivalProEncodePollingBatch",c.func(v_steelseriesSenseiRivalProEncodePollingBatch_23,false,None,&[]));
c.define("m_steelseries_sensei_rival_pro","steelseriesSenseiRivalProSaveCommand",c.func(v_steelseriesSenseiRivalProSaveCommand_29,false,None,&[]));
c.define("m_steelseries_sensei_rival_pro","encodeKeyCode",c.func(v_encodeKeyCode_30,false,None,&[]));
c.define("m_steelseries_sensei_rival_pro","steelseriesSenseiRivalProEncodeButtonsMapping",c.func(v_steelseriesSenseiRivalProEncodeButtonsMapping_33,false,None,&[]));
c.define("m_steelseries_sensei_rival_pro","SENSEI_RIVAL_PRO_REPORT_ID",D(0.0));
c.define("m_steelseries_sensei_rival_pro","SENSEI_RIVAL_PRO_COMMAND",c.literal("{\"dpiPresets\":[52],\"pollingRate\":[44],\"pollingBatch\":[45],\"buttonsMapping\":[42],\"dpiPresetsQuery\":[180],\"pollingRateQuery\":[172],\"pollingBatchQuery\":[173],\"buttonsMappingQuery\":[170]}")?);
c.define("m_steelseries_sensei_rival_pro","SENSEI_RIVAL_PRO_SAVE_COMMAND",c.list(&[D(9.0)]));
c.define("m_steelseries_sensei_rival_pro","SENSEI_RIVAL_PRO_POLLING_RATES",c.list(&[D(125.0),D(250.0),D(500.0),D(1000.0),D(2000.0),D(4000.0),D(8000.0)]));
c.define("m_steelseries_sensei_rival_pro","POLLING_RATE_TO_BYTE",c.new_(c.global("Map"),&[c.list(&[c.list(&[D(8000.0),D(0.0)]),c.list(&[D(4000.0),D(1.0)]),c.list(&[D(2000.0),D(2.0)]),c.list(&[D(1000.0),D(3.0)]),c.list(&[D(500.0),D(4.0)]),c.list(&[D(250.0),D(5.0)]),c.list(&[D(125.0),D(6.0)])])])?);
c.define("m_steelseries_sensei_rival_pro","SENSEI_RIVAL_PRO_DPI_MIN",D(1.0));
c.define("m_steelseries_sensei_rival_pro","SENSEI_RIVAL_PRO_DPI_MAX",D(65000.0));
c.define("m_steelseries_sensei_rival_pro","SENSEI_RIVAL_PRO_DPI_PRESETS",D(5.0));
c.define("m_steelseries_sensei_rival_pro","SENSEI_RIVAL_PRO_DEFAULT_DPI_PRESETS",c.list(&[D(400.0),D(800.0),D(1600.0),D(2400.0),D(3200.0)]));
c.define("m_steelseries_sensei_rival_pro","SenseiRivalProProtocolError",{let class=c.class("SenseiRivalProProtocolError",c.global("Error"),U,U,&[]);class});
c.define("m_steelseries_sensei_rival_pro","SENSEI_RIVAL_PRO_BUTTONS",c.literal("{\"button1\":{\"id\":1,\"offset\":0},\"button2\":{\"id\":2,\"offset\":5},\"button3\":{\"id\":3,\"offset\":10},\"button4\":{\"id\":4,\"offset\":15},\"button5\":{\"id\":5,\"offset\":20},\"button6\":{\"id\":6,\"offset\":25},\"scrollUp\":{\"id\":49,\"offset\":30},\"scrollDown\":{\"id\":50,\"offset\":35}}")?);
c.define("m_steelseries_sensei_rival_pro","BUTTON_FIELD_LENGTH",D(5.0));
c.define("m_steelseries_sensei_rival_pro","BUTTON_DISABLE",D(0.0));
c.define("m_steelseries_sensei_rival_pro","BUTTON_DPI_SWITCH",D(48.0));
c.define("m_steelseries_sensei_rival_pro","BUTTON_KEYBOARD",D(81.0));
c.define("m_steelseries_sensei_rival_pro","BUTTON_MULTIMEDIA",D(97.0));
Ok(U)
}
// steelseriesSenseiRivalProDpiOptions @ 124
fn v_steelseriesSenseiRivalProDpiOptions_1(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_options_2=Cell::new(U);
store(&v_options_2,c.list(&[]));
{let v_dpi_4=Cell::new(U);store(&v_dpi_4,D(50.0));'v_loop_3: while c.truth(B(c.cmp(v_dpi_4.get(),c.load("m_steelseries_sensei_rival_pro",super::m_steelseries_sensei_rival_pro::init,"SENSEI_RIVAL_PRO_DPI_MAX")?)<=0.0)){c.step()?;'v_loop_3_next: {{

let _=c.method(v_options_2.get(),S("push"),&[v_dpi_4.get()])?;
}}let _={let old=v_dpi_4.get();let new=c.add(old,D(50.0));store(&v_dpi_4,new);new};}}
return Ok(v_options_2.get());
}
Ok(U)
}
// checkByte @ 133
fn v_checkByte_5(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_value_6=Cell::new(U);
let v_what_7=Cell::new(U);
store(&v_value_6,arg(args,0));
store(&v_what_7,arg(args,1));
{

if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_value_6.get()])?));if !c.truth(left){B(c.cmp(v_value_6.get(),D(0.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_value_6.get(),D(255.0))>0.0)}else{left}}){{

return Err(c.new_(c.load("m_steelseries_sensei_rival_pro",super::m_steelseries_sensei_rival_pro::init,"SenseiRivalProProtocolError")?,&[c.concat(&[S(""),v_what_7.get(),S(" must be an integer 0–255.")])])?);
}}
return Ok(v_value_6.get());
}
Ok(U)
}
// checkDpi @ 139
fn v_checkDpi_8(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_value_9=Cell::new(U);
store(&v_value_9,arg(args,0));
{

if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_value_9.get()])?));if !c.truth(left){B(c.cmp(v_value_9.get(),c.load("m_steelseries_sensei_rival_pro",super::m_steelseries_sensei_rival_pro::init,"SENSEI_RIVAL_PRO_DPI_MIN")?)<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_value_9.get(),c.load("m_steelseries_sensei_rival_pro",super::m_steelseries_sensei_rival_pro::init,"SENSEI_RIVAL_PRO_DPI_MAX")?)>0.0)}else{left}}){{

return Err(c.new_(c.load("m_steelseries_sensei_rival_pro",super::m_steelseries_sensei_rival_pro::init,"SenseiRivalProProtocolError")?,&[c.concat(&[S("SteelSeries Sensei Pro / Rival Pro DPI must be "),c.load("m_steelseries_sensei_rival_pro",super::m_steelseries_sensei_rival_pro::init,"SENSEI_RIVAL_PRO_DPI_MIN")?,S("–"),c.method(c.load("m_steelseries_sensei_rival_pro",super::m_steelseries_sensei_rival_pro::init,"SENSEI_RIVAL_PRO_DPI_MAX")?,S("toLocaleString"),&[S("en-US")])?,S(".")])])?);
}}
}
Ok(U)
}
// encodePreset @ 144
fn v_encodePreset_10(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_preset_11=Cell::new(U);
store(&v_preset_11,arg(args,0));
{

let _=c.call(c.load("m_steelseries_sensei_rival_pro",super::m_steelseries_sensei_rival_pro::init,"checkDpi")?,U,&[c.get(v_preset_11.get(),S("x"))?])?;
let _=c.call(c.load("m_steelseries_sensei_rival_pro",super::m_steelseries_sensei_rival_pro::init,"checkDpi")?,U,&[c.get(v_preset_11.get(),S("y"))?])?;
let _=c.call(c.load("m_steelseries_sensei_rival_pro",super::m_steelseries_sensei_rival_pro::init,"checkByte")?,U,&[c.get(v_preset_11.get(),S("liftOffDistance"))?,S("Lift-off distance")])?;
let _=c.call(c.load("m_steelseries_sensei_rival_pro",super::m_steelseries_sensei_rival_pro::init,"checkByte")?,U,&[c.get(v_preset_11.get(),S("landingDistance"))?,S("Landing distance")])?;
return Ok(c.list(&[D((c.int(c.get(v_preset_11.get(),S("x"))?)&c.int(D(255.0)))as f64),D((c.int(D((c.int(c.get(v_preset_11.get(),S("x"))?)>>(c.int(D(8.0))&31))as f64))&c.int(D(255.0)))as f64),D((c.int(c.get(v_preset_11.get(),S("y"))?)&c.int(D(255.0)))as f64),D((c.int(D((c.int(c.get(v_preset_11.get(),S("y"))?)>>(c.int(D(8.0))&31))as f64))&c.int(D(255.0)))as f64),c.get(v_preset_11.get(),S("liftOffDistance"))?,c.get(v_preset_11.get(),S("landingDistance"))?]));
}
Ok(U)
}
// steelseriesSenseiRivalProEncodeDpiPresets @ 161
fn v_steelseriesSenseiRivalProEncodeDpiPresets_12(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_presets_13=Cell::new(U);
let v_selectedIndex_14=Cell::new(U);
store(&v_presets_13,arg(args,0));
store(&v_selectedIndex_14,arg(args,1));
{

if c.truth(B(!c.eq(c.get(v_presets_13.get(),S("length"))?,c.load("m_steelseries_sensei_rival_pro",super::m_steelseries_sensei_rival_pro::init,"SENSEI_RIVAL_PRO_DPI_PRESETS")?))){{

return Err(c.new_(c.load("m_steelseries_sensei_rival_pro",super::m_steelseries_sensei_rival_pro::init,"SenseiRivalProProtocolError")?,&[c.concat(&[S("SteelSeries Sensei Pro / Rival Pro requires exactly "),c.load("m_steelseries_sensei_rival_pro",super::m_steelseries_sensei_rival_pro::init,"SENSEI_RIVAL_PRO_DPI_PRESETS")?,S(" DPI presets.")])])?);
}}
if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_selectedIndex_14.get()])?));if !c.truth(left){B(c.cmp(v_selectedIndex_14.get(),D(0.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_selectedIndex_14.get(),c.get(v_presets_13.get(),S("length"))?)>=0.0)}else{left}}){{

return Err(c.new_(c.load("m_steelseries_sensei_rival_pro",super::m_steelseries_sensei_rival_pro::init,"SenseiRivalProProtocolError")?,&[c.concat(&[S("Selected DPI preset must be an index into the "),c.get(v_presets_13.get(),S("length"))?,S(" presets being written.")])])?);
}}
return Ok(c.new_(c.global("Uint8Array"),&[c.list(&{let mut v_v_15=Vec::new();v_v_15.extend(c.items(c.get(c.load("m_steelseries_sensei_rival_pro",super::m_steelseries_sensei_rival_pro::init,"SENSEI_RIVAL_PRO_COMMAND")?,S("dpiPresets"))?)?);v_v_15.push(c.get(v_presets_13.get(),S("length"))?);v_v_15.push(v_selectedIndex_14.get());v_v_15.extend(c.items(c.method(v_presets_13.get(),S("flatMap"),&[c.load("m_steelseries_sensei_rival_pro",super::m_steelseries_sensei_rival_pro::init,"encodePreset")?])?)?);v_v_15})])?);
}
Ok(U)
}
// pollingRateToByte @ 175
fn v_pollingRateToByte_16(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_pollingRateHz_17=Cell::new(U);
store(&v_pollingRateHz_17,arg(args,0));
{
let v_byte_18=Cell::new(U);
store(&v_byte_18,c.method(c.load("m_steelseries_sensei_rival_pro",super::m_steelseries_sensei_rival_pro::init,"POLLING_RATE_TO_BYTE")?,S("get"),&[v_pollingRateHz_17.get()])?);
if c.truth(B(c.eq(v_byte_18.get(),U))){{

return Err(c.new_(c.load("m_steelseries_sensei_rival_pro",super::m_steelseries_sensei_rival_pro::init,"SenseiRivalProProtocolError")?,&[c.concat(&[S("SteelSeries Sensei Pro / Rival Pro supports "),c.method(c.load("m_steelseries_sensei_rival_pro",super::m_steelseries_sensei_rival_pro::init,"SENSEI_RIVAL_PRO_POLLING_RATES")?,S("join"),&[S(", ")])?,S(" Hz polling.")])])?);
}}
return Ok(v_byte_18.get());
}
Ok(U)
}
// steelseriesSenseiRivalProEncodePollingRate @ 186
fn v_steelseriesSenseiRivalProEncodePollingRate_19(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_index_20=Cell::new(U);
let v_pollingRateHz_21=Cell::new(U);
store(&v_index_20,arg(args,0));
store(&v_pollingRateHz_21,arg(args,1));
{

if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_index_20.get()])?));if !c.truth(left){B(c.cmp(v_index_20.get(),D(0.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_index_20.get(),D(4.0))>0.0)}else{left}}){{

return Err(c.new_(c.load("m_steelseries_sensei_rival_pro",super::m_steelseries_sensei_rival_pro::init,"SenseiRivalProProtocolError")?,&[S("SteelSeries Sensei Pro / Rival Pro polling index must be 0–4.")])?);
}}
return Ok(c.new_(c.global("Uint8Array"),&[c.list(&{let mut v_v_22=Vec::new();v_v_22.extend(c.items(c.get(c.load("m_steelseries_sensei_rival_pro",super::m_steelseries_sensei_rival_pro::init,"SENSEI_RIVAL_PRO_COMMAND")?,S("pollingRate"))?)?);v_v_22.push(v_index_20.get());v_v_22.push(c.call(c.load("m_steelseries_sensei_rival_pro",super::m_steelseries_sensei_rival_pro::init,"pollingRateToByte")?,U,&[v_pollingRateHz_21.get()])?);v_v_22})])?);
}
Ok(U)
}
// callback @ 208
fn v_callback_27(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_profile_28=Cell::new(U);
store(&v_profile_28,arg(args,0));
Ok(c.list(&[c.call(c.load("m_steelseries_sensei_rival_pro",super::m_steelseries_sensei_rival_pro::init,"pollingRateToByte")?,U,&[c.get(v_profile_28.get(),S("reportRateHz"))?])?,c.call(c.load("m_steelseries_sensei_rival_pro",super::m_steelseries_sensei_rival_pro::init,"pollingRateToByte")?,U,&[c.get(v_profile_28.get(),S("pollingRateHz"))?])?]))
}
// steelseriesSenseiRivalProEncodePollingBatch @ 197
fn v_steelseriesSenseiRivalProEncodePollingBatch_23(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_profiles_24=Cell::new(U);
let v_selectedIndex_25=Cell::new(U);
store(&v_profiles_24,arg(args,0));
store(&v_selectedIndex_25,arg(args,1));
{

if c.truth(B(!c.eq(c.get(v_profiles_24.get(),S("length"))?,c.load("m_steelseries_sensei_rival_pro",super::m_steelseries_sensei_rival_pro::init,"SENSEI_RIVAL_PRO_DPI_PRESETS")?))){{

return Err(c.new_(c.load("m_steelseries_sensei_rival_pro",super::m_steelseries_sensei_rival_pro::init,"SenseiRivalProProtocolError")?,&[S("SteelSeries Sensei Pro / Rival Pro requires exactly 5 polling profiles.")])?);
}}
if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_selectedIndex_25.get()])?));if !c.truth(left){B(c.cmp(v_selectedIndex_25.get(),D(0.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_selectedIndex_25.get(),c.get(v_profiles_24.get(),S("length"))?)>=0.0)}else{left}}){{

return Err(c.new_(c.load("m_steelseries_sensei_rival_pro",super::m_steelseries_sensei_rival_pro::init,"SenseiRivalProProtocolError")?,&[S("Selected polling profile must be an index into the 5 profiles being written.")])?);
}}
return Ok(c.new_(c.global("Uint8Array"),&[c.list(&{let mut v_v_26=Vec::new();v_v_26.extend(c.items(c.get(c.load("m_steelseries_sensei_rival_pro",super::m_steelseries_sensei_rival_pro::init,"SENSEI_RIVAL_PRO_COMMAND")?,S("pollingBatch"))?)?);v_v_26.push(c.get(v_profiles_24.get(),S("length"))?);v_v_26.push(v_selectedIndex_25.get());v_v_26.extend(c.items(c.method(v_profiles_24.get(),S("flatMap"),&[c.func(v_callback_27,false,Some(this),&[])])?)?);v_v_26})])?);
}
Ok(U)
}
// steelseriesSenseiRivalProSaveCommand @ 215
fn v_steelseriesSenseiRivalProSaveCommand_29(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.new_(c.global("Uint8Array"),&[c.load("m_steelseries_sensei_rival_pro",super::m_steelseries_sensei_rival_pro::init,"SENSEI_RIVAL_PRO_SAVE_COMMAND")?])?);
}
Ok(U)
}
// encodeKeyCode @ 235
fn v_encodeKeyCode_30(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_code_31=Cell::new(U);
let v_kind_32=Cell::new(U);
store(&v_code_31,arg(args,0));
store(&v_kind_32,arg(args,1));
{

if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_code_31.get()])?));if !c.truth(left){B(c.cmp(v_code_31.get(),D(0.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_code_31.get(),D(255.0))>0.0)}else{left}}){{

return Err(c.new_(c.load("m_steelseries_sensei_rival_pro",super::m_steelseries_sensei_rival_pro::init,"SenseiRivalProProtocolError")?,&[c.concat(&[S(""),v_kind_32.get(),S(" codes must be integers 0–255.")])])?);
}}
return Ok(v_code_31.get());
}
Ok(U)
}
// steelseriesSenseiRivalProEncodeButtonsMapping @ 247
fn v_steelseriesSenseiRivalProEncodeButtonsMapping_33(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_mapping_34=Cell::new(U);
store(&v_mapping_34,arg(args,0));
{
let v_names_35=Cell::new(U);
let v_packet_36=Cell::new(U);
{'v_loop_37: for elem in c.items(c.method(c.global("Object"),S("keys"),&[v_mapping_34.get()])?)?{c.step()?;let v_name_38=Cell::new(U);store(&v_name_38,elem);'v_loop_37_next: {{

if c.truth(B(!c.truth(c.method(c.global("Object"),S("hasOwn"),&[c.load("m_steelseries_sensei_rival_pro",super::m_steelseries_sensei_rival_pro::init,"SENSEI_RIVAL_PRO_BUTTONS")?,v_name_38.get()])?))){{

return Err(c.new_(c.load("m_steelseries_sensei_rival_pro",super::m_steelseries_sensei_rival_pro::init,"SenseiRivalProProtocolError")?,&[c.concat(&[S("Unknown SteelSeries Sensei Pro / Rival Pro button \""),v_name_38.get(),S("\".")])])?);
}}
}}}}
store(&v_names_35,c.method(c.global("Object"),S("keys"),&[c.load("m_steelseries_sensei_rival_pro",super::m_steelseries_sensei_rival_pro::init,"SENSEI_RIVAL_PRO_BUTTONS")?])?);
store(&v_packet_36,c.method(c.new_(c.global("Array"),&[D(c.num(c.get(v_names_35.get(),S("length"))?)*c.num(c.load("m_steelseries_sensei_rival_pro",super::m_steelseries_sensei_rival_pro::init,"BUTTON_FIELD_LENGTH")?))])?,S("fill"),&[D(0.0)])?);
{'v_loop_39: for elem in c.items(c.method(c.global("Object"),S("entries"),&[v_mapping_34.get()])?)?{c.step()?;let v_name_40=Cell::new(U);
let v_action_41=Cell::new(U);let v_v_42=elem;store(&v_name_40,c.get(v_v_42,D(0.0))?);store(&v_action_41,c.get(v_v_42,D(1.0))?);'v_loop_39_next: {{
let v_offset_43=Cell::new(U);
let v_v_44=c.get(c.load("m_steelseries_sensei_rival_pro",super::m_steelseries_sensei_rival_pro::init,"SENSEI_RIVAL_PRO_BUTTONS")?,v_name_40.get())?;store(&v_offset_43,c.get(v_v_44,S("offset"))?);
'v_switch_45:{let disc=c.get(v_action_41.get(),S("type"))?;let start=if c.eq(disc,S("button")){0}else if c.eq(disc,S("disabled")){1}else if c.eq(disc,S("dpiSwitch")){2}else if c.eq(disc,S("scrollUp")){3}else if c.eq(disc,S("scrollDown")){4}else if c.eq(disc,S("keyboard")){5}else if c.eq(disc,S("multimedia")){6}else {7};if start<=0 {{

if c.truth(B(!c.truth(c.method(c.global("Object"),S("hasOwn"),&[c.load("m_steelseries_sensei_rival_pro",super::m_steelseries_sensei_rival_pro::init,"SENSEI_RIVAL_PRO_BUTTONS")?,c.get(v_action_41.get(),S("target"))?])?))){{

return Err(c.new_(c.load("m_steelseries_sensei_rival_pro",super::m_steelseries_sensei_rival_pro::init,"SenseiRivalProProtocolError")?,&[c.concat(&[S("Unknown SteelSeries Sensei Pro / Rival Pro button \""),c.get(v_action_41.get(),S("target"))?,S("\".")])])?);
}}
let _={let obj=v_packet_36.get();let key=v_offset_43.get();c.set(obj,key,c.get(c.get(c.load("m_steelseries_sensei_rival_pro",super::m_steelseries_sensei_rival_pro::init,"SENSEI_RIVAL_PRO_BUTTONS")?,c.get(v_action_41.get(),S("target"))?)?,S("id"))?)?};
break 'v_switch_45;
}}
if start<=1 {{

let _={let obj=v_packet_36.get();let key=v_offset_43.get();c.set(obj,key,c.load("m_steelseries_sensei_rival_pro",super::m_steelseries_sensei_rival_pro::init,"BUTTON_DISABLE")?)?};
break 'v_switch_45;
}}
if start<=2 {{

let _={let obj=v_packet_36.get();let key=v_offset_43.get();c.set(obj,key,c.load("m_steelseries_sensei_rival_pro",super::m_steelseries_sensei_rival_pro::init,"BUTTON_DPI_SWITCH")?)?};
break 'v_switch_45;
}}
if start<=3 {{

let _={let obj=v_packet_36.get();let key=v_offset_43.get();c.set(obj,key,c.get(c.get(c.load("m_steelseries_sensei_rival_pro",super::m_steelseries_sensei_rival_pro::init,"SENSEI_RIVAL_PRO_BUTTONS")?,S("scrollUp"))?,S("id"))?)?};
break 'v_switch_45;
}}
if start<=4 {{

let _={let obj=v_packet_36.get();let key=v_offset_43.get();c.set(obj,key,c.get(c.get(c.load("m_steelseries_sensei_rival_pro",super::m_steelseries_sensei_rival_pro::init,"SENSEI_RIVAL_PRO_BUTTONS")?,S("scrollDown"))?,S("id"))?)?};
break 'v_switch_45;
}}
if start<=5 {{

let _={let obj=v_packet_36.get();let key=v_offset_43.get();c.set(obj,key,c.load("m_steelseries_sensei_rival_pro",super::m_steelseries_sensei_rival_pro::init,"BUTTON_KEYBOARD")?)?};
let _={let obj=v_packet_36.get();let key=c.add(v_offset_43.get(),D(1.0));c.set(obj,key,c.call(c.load("m_steelseries_sensei_rival_pro",super::m_steelseries_sensei_rival_pro::init,"encodeKeyCode")?,U,&[c.get(v_action_41.get(),S("code"))?,S("Keyboard scan")])?)?};
break 'v_switch_45;
}}
if start<=6 {{

let _={let obj=v_packet_36.get();let key=v_offset_43.get();c.set(obj,key,c.load("m_steelseries_sensei_rival_pro",super::m_steelseries_sensei_rival_pro::init,"BUTTON_MULTIMEDIA")?)?};
let _={let obj=v_packet_36.get();let key=c.add(v_offset_43.get(),D(1.0));c.set(obj,key,c.call(c.load("m_steelseries_sensei_rival_pro",super::m_steelseries_sensei_rival_pro::init,"encodeKeyCode")?,U,&[c.get(v_action_41.get(),S("code"))?,S("Multimedia key")])?)?};
break 'v_switch_45;
}}
if start<=7 {{

return Err(c.new_(c.load("m_steelseries_sensei_rival_pro",super::m_steelseries_sensei_rival_pro::init,"SenseiRivalProProtocolError")?,&[S("Unsupported SteelSeries Sensei Pro / Rival Pro button action.")])?);
}}}
}}}}
return Ok(c.new_(c.global("Uint8Array"),&[c.list(&{let mut v_v_46=Vec::new();v_v_46.extend(c.items(c.get(c.load("m_steelseries_sensei_rival_pro",super::m_steelseries_sensei_rival_pro::init,"SENSEI_RIVAL_PRO_COMMAND")?,S("buttonsMapping"))?)?);v_v_46.extend(c.items(v_packet_36.get())?);v_v_46})])?);
}
Ok(U)
}
