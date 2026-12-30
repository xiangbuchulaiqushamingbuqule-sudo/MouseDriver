// Native Rust port of @openmouse/protocol 0.92.0. AGPL-3.0-or-later. See tools/translate.mjs.
// steelseries/rival-600.js
use crate::*;
pub(super) fn init(c:&Ctx)->R{
let this=U;
c.define("m_steelseries_rival_600","encodeDpiByte",c.func(v_encodeDpiByte_1,false,None,&[]));
c.define("m_steelseries_rival_600","steelseriesRival600DpiOptions",c.func(v_steelseriesRival600DpiOptions_3,false,None,&[]));
c.define("m_steelseries_rival_600","steelseriesRival600EncodeSensitivity1",c.func(v_steelseriesRival600EncodeSensitivity1_7,false,None,&[]));
c.define("m_steelseries_rival_600","steelseriesRival600EncodeSensitivity2",c.func(v_steelseriesRival600EncodeSensitivity2_10,false,None,&[]));
c.define("m_steelseries_rival_600","steelseriesRival600EncodePollingRate",c.func(v_steelseriesRival600EncodePollingRate_13,false,None,&[]));
c.define("m_steelseries_rival_600","steelseriesRival600SaveCommand",c.func(v_steelseriesRival600SaveCommand_17,false,None,&[]));
c.define("m_steelseries_rival_600","steelseriesRival600LevelQuery",c.func(v_steelseriesRival600LevelQuery_18,false,None,&[]));
c.define("m_steelseries_rival_600","steelseriesRival600FirmwareQuery",c.func(v_steelseriesRival600FirmwareQuery_19,false,None,&[]));
c.define("m_steelseries_rival_600","steelseriesRival600DecodeFirmware",c.func(v_steelseriesRival600DecodeFirmware_20,false,None,&[]));
c.define("m_steelseries_rival_600","steelseriesRival600EncodeProximity",c.func(v_steelseriesRival600EncodeProximity_23,false,None,&[]));
c.define("m_steelseries_rival_600","encodeKeyCode",c.func(v_encodeKeyCode_32,false,None,&[]));
c.define("m_steelseries_rival_600","steelseriesRival600EncodeButtonsMapping",c.func(v_steelseriesRival600EncodeButtonsMapping_35,false,None,&[]));
c.define("m_steelseries_rival_600","RIVAL600_REPORT_ID",D(0.0));
c.define("m_steelseries_rival_600","RIVAL600_COMMAND",c.literal("{\"sensitivity1\":[3,0,1],\"sensitivity2\":[3,0,2],\"pollingRate\":[4,0],\"activeLevel\":[129,0],\"buttonsMapping\":[49,0],\"proximity\":[150,0],\"save\":[9,0],\"firmware\":[16,0]}")?);
c.define("m_steelseries_rival_600","SENSITIVITY_SUFFIX",c.list(&[D(0.0),D(66.0)]));
c.define("m_steelseries_rival_600","RIVAL600_SAVE_COMMAND",c.list(&[D(9.0),D(0.0)]));
c.define("m_steelseries_rival_600","RIVAL600_DPI_PRESET_COUNT",D(2.0));
c.define("m_steelseries_rival_600","RIVAL600_FIRMWARE_RESPONSE_LENGTH",D(2.0));
c.define("m_steelseries_rival_600","RIVAL600_POLLING_RATES",c.list(&[D(125.0),D(250.0),D(500.0),D(1000.0)]));
c.define("m_steelseries_rival_600","POLLING_RATE_TO_BYTE",c.new_(c.global("Map"),&[c.list(&[c.list(&[D(1000.0),D(1.0)]),c.list(&[D(500.0),D(2.0)]),c.list(&[D(250.0),D(3.0)]),c.list(&[D(125.0),D(4.0)])])])?);
c.define("m_steelseries_rival_600","RIVAL600_DPI_MIN",D(100.0));
c.define("m_steelseries_rival_600","RIVAL600_DPI_MAX",D(12000.0));
c.define("m_steelseries_rival_600","RIVAL600_DPI_STEP",D(100.0));
c.define("m_steelseries_rival_600","RIVAL600_DEFAULT_DPI_PRESET_1",D(800.0));
c.define("m_steelseries_rival_600","RIVAL600_DEFAULT_DPI_PRESET_2",D(1600.0));
c.define("m_steelseries_rival_600","RIVAL600_DEFAULT_POLLING_RATE",D(1000.0));
c.define("m_steelseries_rival_600","Rival600ProtocolError",{let class=c.class("Rival600ProtocolError",c.global("Error"),U,U,&[]);class});
c.define("m_steelseries_rival_600","RIVAL600_BUTTONS",c.literal("{\"button1\":{\"id\":1,\"offset\":0},\"button2\":{\"id\":2,\"offset\":5},\"button3\":{\"id\":3,\"offset\":10},\"button4\":{\"id\":4,\"offset\":15},\"button5\":{\"id\":5,\"offset\":20},\"button6\":{\"id\":6,\"offset\":25},\"button7\":{\"id\":0,\"offset\":30}}")?);
c.define("m_steelseries_rival_600","RIVAL600_BUTTON_FIELD_LENGTH",D(5.0));
c.define("m_steelseries_rival_600","RIVAL600_BUTTON_DISABLE",D(0.0));
c.define("m_steelseries_rival_600","RIVAL600_BUTTON_DPI_SWITCH",D(48.0));
c.define("m_steelseries_rival_600","RIVAL600_BUTTON_SCROLL_UP",D(49.0));
c.define("m_steelseries_rival_600","RIVAL600_BUTTON_SCROLL_DOWN",D(50.0));
c.define("m_steelseries_rival_600","RIVAL600_BUTTON_KEYBOARD",D(81.0));
c.define("m_steelseries_rival_600","RIVAL600_BUTTON_MULTIMEDIA",D(97.0));
Ok(U)
}
// encodeDpiByte @ 108
fn v_encodeDpiByte_1(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_dpi_2=Cell::new(U);
store(&v_dpi_2,arg(args,0));
{

if c.truth({let left={let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_dpi_2.get()])?));if !c.truth(left){B(c.cmp(v_dpi_2.get(),c.load("m_steelseries_rival_600",super::m_steelseries_rival_600::init,"RIVAL600_DPI_MIN")?)<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_dpi_2.get(),c.load("m_steelseries_rival_600",super::m_steelseries_rival_600::init,"RIVAL600_DPI_MAX")?)>0.0)}else{left}};if !c.truth(left){B(!c.eq(D(c.num(D(c.num(v_dpi_2.get())-c.num(c.load("m_steelseries_rival_600",super::m_steelseries_rival_600::init,"RIVAL600_DPI_MIN")?)))%c.num(c.load("m_steelseries_rival_600",super::m_steelseries_rival_600::init,"RIVAL600_DPI_STEP")?)),D(0.0)))}else{left}}){{

return Err(c.new_(c.load("m_steelseries_rival_600",super::m_steelseries_rival_600::init,"Rival600ProtocolError")?,&[c.concat(&[S("SteelSeries Rival 600 DPI must be "),c.load("m_steelseries_rival_600",super::m_steelseries_rival_600::init,"RIVAL600_DPI_MIN")?,S("–"),c.method(c.load("m_steelseries_rival_600",super::m_steelseries_rival_600::init,"RIVAL600_DPI_MAX")?,S("toLocaleString"),&[S("en-US")])?,S(" in "),c.load("m_steelseries_rival_600",super::m_steelseries_rival_600::init,"RIVAL600_DPI_STEP")?,S(" DPI steps.")])])?);
}}
return Ok(D(c.num(D(c.num(v_dpi_2.get())-c.num(c.load("m_steelseries_rival_600",super::m_steelseries_rival_600::init,"RIVAL600_DPI_MIN")?)))/c.num(c.load("m_steelseries_rival_600",super::m_steelseries_rival_600::init,"RIVAL600_DPI_STEP")?)));
}
Ok(U)
}
// steelseriesRival600DpiOptions @ 118
fn v_steelseriesRival600DpiOptions_3(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_options_4=Cell::new(U);
store(&v_options_4,c.list(&[]));
{let v_dpi_6=Cell::new(U);store(&v_dpi_6,c.load("m_steelseries_rival_600",super::m_steelseries_rival_600::init,"RIVAL600_DPI_MIN")?);'v_loop_5: while c.truth(B(c.cmp(v_dpi_6.get(),c.load("m_steelseries_rival_600",super::m_steelseries_rival_600::init,"RIVAL600_DPI_MAX")?)<=0.0)){c.step()?;'v_loop_5_next: {{

let _=c.method(v_options_4.get(),S("push"),&[v_dpi_6.get()])?;
}}let _={let old=v_dpi_6.get();let new=c.add(old,c.load("m_steelseries_rival_600",super::m_steelseries_rival_600::init,"RIVAL600_DPI_STEP")?);store(&v_dpi_6,new);new};}}
return Ok(v_options_4.get());
}
Ok(U)
}
// steelseriesRival600EncodeSensitivity1 @ 126
fn v_steelseriesRival600EncodeSensitivity1_7(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_dpi_8=Cell::new(U);
store(&v_dpi_8,arg(args,0));
{

return Ok(c.new_(c.global("Uint8Array"),&[c.list(&{let mut v_v_9=Vec::new();v_v_9.extend(c.items(c.get(c.load("m_steelseries_rival_600",super::m_steelseries_rival_600::init,"RIVAL600_COMMAND")?,S("sensitivity1"))?)?);v_v_9.push(c.call(c.load("m_steelseries_rival_600",super::m_steelseries_rival_600::init,"encodeDpiByte")?,U,&[v_dpi_8.get()])?);v_v_9.extend(c.items(c.load("m_steelseries_rival_600",super::m_steelseries_rival_600::init,"SENSITIVITY_SUFFIX")?)?);v_v_9})])?);
}
Ok(U)
}
// steelseriesRival600EncodeSensitivity2 @ 130
fn v_steelseriesRival600EncodeSensitivity2_10(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_dpi_11=Cell::new(U);
store(&v_dpi_11,arg(args,0));
{

return Ok(c.new_(c.global("Uint8Array"),&[c.list(&{let mut v_v_12=Vec::new();v_v_12.extend(c.items(c.get(c.load("m_steelseries_rival_600",super::m_steelseries_rival_600::init,"RIVAL600_COMMAND")?,S("sensitivity2"))?)?);v_v_12.push(c.call(c.load("m_steelseries_rival_600",super::m_steelseries_rival_600::init,"encodeDpiByte")?,U,&[v_dpi_11.get()])?);v_v_12.extend(c.items(c.load("m_steelseries_rival_600",super::m_steelseries_rival_600::init,"SENSITIVITY_SUFFIX")?)?);v_v_12})])?);
}
Ok(U)
}
// steelseriesRival600EncodePollingRate @ 134
fn v_steelseriesRival600EncodePollingRate_13(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_pollingRateHz_14=Cell::new(U);
store(&v_pollingRateHz_14,arg(args,0));
{
let v_byte_15=Cell::new(U);
store(&v_byte_15,c.method(c.load("m_steelseries_rival_600",super::m_steelseries_rival_600::init,"POLLING_RATE_TO_BYTE")?,S("get"),&[v_pollingRateHz_14.get()])?);
if c.truth(B(c.eq(v_byte_15.get(),U))){{

return Err(c.new_(c.load("m_steelseries_rival_600",super::m_steelseries_rival_600::init,"Rival600ProtocolError")?,&[S("SteelSeries Rival 600 supports 125, 250, 500, or 1000 Hz polling.")])?);
}}
return Ok(c.new_(c.global("Uint8Array"),&[c.list(&{let mut v_v_16=Vec::new();v_v_16.extend(c.items(c.get(c.load("m_steelseries_rival_600",super::m_steelseries_rival_600::init,"RIVAL600_COMMAND")?,S("pollingRate"))?)?);v_v_16.push(v_byte_15.get());v_v_16})])?);
}
Ok(U)
}
// steelseriesRival600SaveCommand @ 142
fn v_steelseriesRival600SaveCommand_17(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.new_(c.global("Uint8Array"),&[c.load("m_steelseries_rival_600",super::m_steelseries_rival_600::init,"RIVAL600_SAVE_COMMAND")?])?);
}
Ok(U)
}
// steelseriesRival600LevelQuery @ 146
fn v_steelseriesRival600LevelQuery_18(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.new_(c.global("Uint8Array"),&[c.get(c.load("m_steelseries_rival_600",super::m_steelseries_rival_600::init,"RIVAL600_COMMAND")?,S("activeLevel"))?])?);
}
Ok(U)
}
// steelseriesRival600FirmwareQuery @ 150
fn v_steelseriesRival600FirmwareQuery_19(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.new_(c.global("Uint8Array"),&[c.get(c.load("m_steelseries_rival_600",super::m_steelseries_rival_600::init,"RIVAL600_COMMAND")?,S("firmware"))?])?);
}
Ok(U)
}
// steelseriesRival600DecodeFirmware @ 158
fn v_steelseriesRival600DecodeFirmware_20(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_payload_21=Cell::new(U);
store(&v_payload_21,arg(args,0));
{
let v_bytes_22=Cell::new(U);
if c.truth(B(c.cmp(c.get(v_payload_21.get(),S("length"))?,c.load("m_steelseries_rival_600",super::m_steelseries_rival_600::init,"RIVAL600_FIRMWARE_RESPONSE_LENGTH")?)<0.0)){{

return Err(c.new_(c.load("m_steelseries_rival_600",super::m_steelseries_rival_600::init,"Rival600ProtocolError")?,&[S("SteelSeries Rival 600 firmware response is shorter than two bytes.")])?);
}}
store(&v_bytes_22,c.list(&[c.get(v_payload_21.get(),D(0.0))?,c.get(v_payload_21.get(),D(1.0))?]));
return Ok(c.obj(&[(S("bytes"),v_bytes_22.get()),
(S("display"),c.concat(&[S(""),c.get(v_bytes_22.get(),D(1.0))?,S("."),c.get(v_bytes_22.get(),D(0.0))?,S("")]))]));
}
Ok(U)
}
// steelseriesRival600EncodeProximity @ 170
fn v_steelseriesRival600EncodeProximity_23(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_enable_24=Cell::new(U);
let v_low_25=Cell::new(U);
let v_high_26=Cell::new(U);
store(&v_enable_24,arg(args,0));
store(&v_low_25,arg(args,1));
store(&v_high_26,arg(args,2));
{

{'v_loop_27: for elem in c.items(c.list(&[c.list(&[v_low_25.get(),S("Low")]),c.list(&[v_high_26.get(),S("High")])]))?{c.step()?;let v_value_28=Cell::new(U);
let v_name_29=Cell::new(U);let v_v_30=elem;store(&v_value_28,c.get(v_v_30,D(0.0))?);store(&v_name_29,c.get(v_v_30,D(1.0))?);'v_loop_27_next: {{

if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_value_28.get()])?));if !c.truth(left){B(c.cmp(v_value_28.get(),D(0.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_value_28.get(),D(255.0))>0.0)}else{left}}){{

return Err(c.new_(c.load("m_steelseries_rival_600",super::m_steelseries_rival_600::init,"Rival600ProtocolError")?,&[c.concat(&[S("SteelSeries Rival 600 proximity "),v_name_29.get(),S(" threshold must be an integer 0–255.")])])?);
}}
}}}}
return Ok(c.new_(c.global("Uint8Array"),&[c.list(&{let mut v_v_31=Vec::new();v_v_31.extend(c.items(c.get(c.load("m_steelseries_rival_600",super::m_steelseries_rival_600::init,"RIVAL600_COMMAND")?,S("proximity"))?)?);v_v_31.push({if c.truth(v_enable_24.get()){D(1.0)}else{D(0.0)}});v_v_31.push(v_low_25.get());v_v_31.push(v_high_26.get());v_v_31})])?);
}
Ok(U)
}
// encodeKeyCode @ 202
fn v_encodeKeyCode_32(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_code_33=Cell::new(U);
let v_kind_34=Cell::new(U);
store(&v_code_33,arg(args,0));
store(&v_kind_34,arg(args,1));
{

if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_code_33.get()])?));if !c.truth(left){B(c.cmp(v_code_33.get(),D(0.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_code_33.get(),D(255.0))>0.0)}else{left}}){{

return Err(c.new_(c.load("m_steelseries_rival_600",super::m_steelseries_rival_600::init,"Rival600ProtocolError")?,&[c.concat(&[S(""),v_kind_34.get(),S(" codes must be integers 0–255.")])])?);
}}
return Ok(v_code_33.get());
}
Ok(U)
}
// steelseriesRival600EncodeButtonsMapping @ 214
fn v_steelseriesRival600EncodeButtonsMapping_35(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_mapping_36=Cell::new(U);
store(&v_mapping_36,arg(args,0));
{
let v_names_37=Cell::new(U);
let v_packet_38=Cell::new(U);
{'v_loop_39: for elem in c.items(c.method(c.global("Object"),S("keys"),&[v_mapping_36.get()])?)?{c.step()?;let v_name_40=Cell::new(U);store(&v_name_40,elem);'v_loop_39_next: {{

if c.truth(B(!c.truth(c.method(c.global("Object"),S("hasOwn"),&[c.load("m_steelseries_rival_600",super::m_steelseries_rival_600::init,"RIVAL600_BUTTONS")?,v_name_40.get()])?))){{

return Err(c.new_(c.load("m_steelseries_rival_600",super::m_steelseries_rival_600::init,"Rival600ProtocolError")?,&[c.concat(&[S("Unknown SteelSeries Rival 600 button \""),v_name_40.get(),S("\".")])])?);
}}
}}}}
store(&v_names_37,c.method(c.global("Object"),S("keys"),&[c.load("m_steelseries_rival_600",super::m_steelseries_rival_600::init,"RIVAL600_BUTTONS")?])?);
store(&v_packet_38,c.method(c.new_(c.global("Array"),&[D(c.num(c.get(v_names_37.get(),S("length"))?)*c.num(c.load("m_steelseries_rival_600",super::m_steelseries_rival_600::init,"RIVAL600_BUTTON_FIELD_LENGTH")?))])?,S("fill"),&[D(0.0)])?);
{'v_loop_41: for elem in c.items(c.method(c.global("Object"),S("entries"),&[v_mapping_36.get()])?)?{c.step()?;let v_name_42=Cell::new(U);
let v_action_43=Cell::new(U);let v_v_44=elem;store(&v_name_42,c.get(v_v_44,D(0.0))?);store(&v_action_43,c.get(v_v_44,D(1.0))?);'v_loop_41_next: {{
let v_offset_45=Cell::new(U);
let v_v_46=c.get(c.load("m_steelseries_rival_600",super::m_steelseries_rival_600::init,"RIVAL600_BUTTONS")?,v_name_42.get())?;store(&v_offset_45,c.get(v_v_46,S("offset"))?);
'v_switch_47:{let disc=c.get(v_action_43.get(),S("type"))?;let start=if c.eq(disc,S("button")){0}else if c.eq(disc,S("disabled")){1}else if c.eq(disc,S("dpiSwitch")){2}else if c.eq(disc,S("scrollUp")){3}else if c.eq(disc,S("scrollDown")){4}else if c.eq(disc,S("keyboard")){5}else if c.eq(disc,S("multimedia")){6}else {7};if start<=0 {{

let _={let obj=v_packet_38.get();let key=v_offset_45.get();c.set(obj,key,c.get(c.get(c.load("m_steelseries_rival_600",super::m_steelseries_rival_600::init,"RIVAL600_BUTTONS")?,c.get(v_action_43.get(),S("target"))?)?,S("id"))?)?};
break 'v_switch_47;
}}
if start<=1 {{

let _={let obj=v_packet_38.get();let key=v_offset_45.get();c.set(obj,key,c.load("m_steelseries_rival_600",super::m_steelseries_rival_600::init,"RIVAL600_BUTTON_DISABLE")?)?};
break 'v_switch_47;
}}
if start<=2 {{

let _={let obj=v_packet_38.get();let key=v_offset_45.get();c.set(obj,key,c.load("m_steelseries_rival_600",super::m_steelseries_rival_600::init,"RIVAL600_BUTTON_DPI_SWITCH")?)?};
break 'v_switch_47;
}}
if start<=3 {{

let _={let obj=v_packet_38.get();let key=v_offset_45.get();c.set(obj,key,c.load("m_steelseries_rival_600",super::m_steelseries_rival_600::init,"RIVAL600_BUTTON_SCROLL_UP")?)?};
break 'v_switch_47;
}}
if start<=4 {{

let _={let obj=v_packet_38.get();let key=v_offset_45.get();c.set(obj,key,c.load("m_steelseries_rival_600",super::m_steelseries_rival_600::init,"RIVAL600_BUTTON_SCROLL_DOWN")?)?};
break 'v_switch_47;
}}
if start<=5 {{

let _={let obj=v_packet_38.get();let key=v_offset_45.get();c.set(obj,key,c.load("m_steelseries_rival_600",super::m_steelseries_rival_600::init,"RIVAL600_BUTTON_KEYBOARD")?)?};
let _={let obj=v_packet_38.get();let key=c.add(v_offset_45.get(),D(1.0));c.set(obj,key,c.call(c.load("m_steelseries_rival_600",super::m_steelseries_rival_600::init,"encodeKeyCode")?,U,&[c.get(v_action_43.get(),S("code"))?,S("Keyboard scan")])?)?};
break 'v_switch_47;
}}
if start<=6 {{

let _={let obj=v_packet_38.get();let key=v_offset_45.get();c.set(obj,key,c.load("m_steelseries_rival_600",super::m_steelseries_rival_600::init,"RIVAL600_BUTTON_MULTIMEDIA")?)?};
let _={let obj=v_packet_38.get();let key=c.add(v_offset_45.get(),D(1.0));c.set(obj,key,c.call(c.load("m_steelseries_rival_600",super::m_steelseries_rival_600::init,"encodeKeyCode")?,U,&[c.get(v_action_43.get(),S("code"))?,S("Multimedia key")])?)?};
break 'v_switch_47;
}}
if start<=7 {{

return Err(c.new_(c.load("m_steelseries_rival_600",super::m_steelseries_rival_600::init,"Rival600ProtocolError")?,&[S("Unsupported SteelSeries Rival 600 button action.")])?);
}}}
}}}}
return Ok(c.new_(c.global("Uint8Array"),&[c.list(&{let mut v_v_48=Vec::new();v_v_48.extend(c.items(c.get(c.load("m_steelseries_rival_600",super::m_steelseries_rival_600::init,"RIVAL600_COMMAND")?,S("buttonsMapping"))?)?);v_v_48.extend(c.items(v_packet_38.get())?);v_v_48})])?);
}
Ok(U)
}
