// Native Rust port of @openmouse/protocol 0.92.0. AGPL-3.0-or-later. See tools/translate.mjs.
// steelseries/sensei-raw.js
use crate::*;
pub(super) fn init(c:&Ctx)->R{
let this=U;
c.define("m_steelseries_sensei_raw","steelseriesSenseiRawDpiOptions",c.func(v_steelseriesSenseiRawDpiOptions_1,false,None,&[]));
c.define("m_steelseries_sensei_raw","encodeDpiByte",c.func(v_encodeDpiByte_5,false,None,&[]));
c.define("m_steelseries_sensei_raw","steelseriesSenseiRawEncodeSensitivity1",c.func(v_steelseriesSenseiRawEncodeSensitivity1_7,false,None,&[]));
c.define("m_steelseries_sensei_raw","steelseriesSenseiRawEncodeSensitivity2",c.func(v_steelseriesSenseiRawEncodeSensitivity2_10,false,None,&[]));
c.define("m_steelseries_sensei_raw","steelseriesSenseiRawEncodePollingRate",c.func(v_steelseriesSenseiRawEncodePollingRate_13,false,None,&[]));
c.define("m_steelseries_sensei_raw","steelseriesSenseiRawSaveCommand",c.func(v_steelseriesSenseiRawSaveCommand_17,false,None,&[]));
c.define("m_steelseries_sensei_raw","steelseriesSenseiRawFirmwareQuery",c.func(v_steelseriesSenseiRawFirmwareQuery_18,false,None,&[]));
c.define("m_steelseries_sensei_raw","steelseriesSenseiRawActiveCpiQuery",c.func(v_steelseriesSenseiRawActiveCpiQuery_19,false,None,&[]));
c.define("m_steelseries_sensei_raw","steelseriesSenseiRawDecodeFirmware",c.func(v_steelseriesSenseiRawDecodeFirmware_20,false,None,&[]));
c.define("m_steelseries_sensei_raw","steelseriesSenseiRawEncodeLedBrightness",c.func(v_steelseriesSenseiRawEncodeLedBrightness_23,false,None,&[]));
c.define("m_steelseries_sensei_raw","steelseriesSenseiRawEncodeLedEffect",c.func(v_steelseriesSenseiRawEncodeLedEffect_27,false,None,&[]));
c.define("m_steelseries_sensei_raw","encodeKeyCode",c.func(v_encodeKeyCode_31,false,None,&[]));
c.define("m_steelseries_sensei_raw","steelseriesSenseiRawEncodeButtonsMapping",c.func(v_steelseriesSenseiRawEncodeButtonsMapping_34,false,None,&[]));
c.define("m_steelseries_sensei_raw","SENSEI_RAW_REPORT_ID",D(0.0));
c.define("m_steelseries_sensei_raw","SENSEI_RAW_COMMAND",c.obj(&[(S("sensitivity1"),c.list(&[D(3.0),D(1.0)])),
(S("sensitivity2"),c.list(&[D(3.0),D(2.0)])),
(S("pollingRate"),c.list(&[D(4.0),D(0.0)])),
(S("ledBrightness"),c.list(&[D(5.0),D(1.0)])),
(S("ledEffect"),c.list(&[D(7.0),D(1.0)])),
(S("buttonsMapping"),c.list(&[D(49.0),D(0.0)])),
(S("save"),c.list(&[D(9.0),D(0.0)])),
(S("firmware"),c.list(&[D(16.0),D(0.0)])),
(S("activeCpiIndex"),c.list(&[D(22.0),D(0.0)]))]));
c.define("m_steelseries_sensei_raw","SENSEI_RAW_SAVE_COMMAND",c.list(&[D(9.0),D(0.0)]));
c.define("m_steelseries_sensei_raw","SENSEI_RAW_FIRMWARE_RESPONSE_LENGTH",D(2.0));
c.define("m_steelseries_sensei_raw","SENSEI_RAW_POLLING_RATES",c.list(&[D(125.0),D(250.0),D(500.0),D(1000.0)]));
c.define("m_steelseries_sensei_raw","POLLING_RATE_TO_BYTE",c.new_(c.global("Map"),&[c.list(&[c.list(&[D(1000.0),D(1.0)]),c.list(&[D(500.0),D(2.0)]),c.list(&[D(250.0),D(3.0)]),c.list(&[D(125.0),D(4.0)])])])?);
c.define("m_steelseries_sensei_raw","SENSEI_RAW_DPI_MIN",D(90.0));
c.define("m_steelseries_sensei_raw","SENSEI_RAW_DPI_MAX",D(5670.0));
c.define("m_steelseries_sensei_raw","SENSEI_RAW_DPI_STEP",D(90.0));
c.define("m_steelseries_sensei_raw","SENSEI_RAW_DEFAULT_DPI_PRESET_1",D(1620.0));
c.define("m_steelseries_sensei_raw","SENSEI_RAW_DEFAULT_DPI_PRESET_2",D(3240.0));
c.define("m_steelseries_sensei_raw","SENSEI_RAW_DEFAULT_POLLING_RATE",D(1000.0));
c.define("m_steelseries_sensei_raw","SenseiRawProtocolError",{let class=c.class("SenseiRawProtocolError",c.global("Error"),U,U,&[]);class});
c.define("m_steelseries_sensei_raw","SENSEI_RAW_BRIGHTNESS_TO_BYTE",c.obj(&[(S("off"),D(1.0)),
(S("low"),D(2.0)),
(S("medium"),D(3.0)),
(S("high"),D(4.0))]));
c.define("m_steelseries_sensei_raw","SENSEI_RAW_EFFECT_TO_BYTE",c.obj(&[(S("steady"),D(1.0)),
(S("breath"),D(3.0)),
(S("trigger"),D(5.0))]));
c.define("m_steelseries_sensei_raw","SENSEI_RAW_BUTTONS",c.literal("{\"button1\":{\"id\":1,\"offset\":0},\"button2\":{\"id\":2,\"offset\":3},\"button3\":{\"id\":3,\"offset\":6},\"button4\":{\"id\":4,\"offset\":9},\"button5\":{\"id\":5,\"offset\":12},\"button7\":{\"id\":7,\"offset\":15},\"button6\":{\"id\":6,\"offset\":18},\"button8\":{\"id\":8,\"offset\":21}}")?);
c.define("m_steelseries_sensei_raw","SENSEI_RAW_BUTTON_FIELD_LENGTH",D(3.0));
c.define("m_steelseries_sensei_raw","SENSEI_RAW_BUTTON_DISABLE",D(0.0));
c.define("m_steelseries_sensei_raw","SENSEI_RAW_BUTTON_DPI_SWITCH",D(48.0));
c.define("m_steelseries_sensei_raw","SENSEI_RAW_BUTTON_KEYBOARD",D(16.0));
c.define("m_steelseries_sensei_raw","SENSEI_RAW_BUTTON_MULTIMEDIA",D(17.0));
Ok(U)
}
// steelseriesSenseiRawDpiOptions @ 73
fn v_steelseriesSenseiRawDpiOptions_1(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_options_2=Cell::new(U);
store(&v_options_2,c.list(&[]));
{let v_dpi_4=Cell::new(U);store(&v_dpi_4,c.load("m_steelseries_sensei_raw",super::m_steelseries_sensei_raw::init,"SENSEI_RAW_DPI_MIN")?);'v_loop_3: while c.truth(B(c.cmp(v_dpi_4.get(),c.load("m_steelseries_sensei_raw",super::m_steelseries_sensei_raw::init,"SENSEI_RAW_DPI_MAX")?)<=0.0)){c.step()?;'v_loop_3_next: {{

let _=c.method(v_options_2.get(),S("push"),&[v_dpi_4.get()])?;
}}let _={let old=v_dpi_4.get();let new=c.add(old,c.load("m_steelseries_sensei_raw",super::m_steelseries_sensei_raw::init,"SENSEI_RAW_DPI_STEP")?);store(&v_dpi_4,new);new};}}
return Ok(v_options_2.get());
}
Ok(U)
}
// encodeDpiByte @ 81
fn v_encodeDpiByte_5(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_dpi_6=Cell::new(U);
store(&v_dpi_6,arg(args,0));
{

if c.truth({let left={let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_dpi_6.get()])?));if !c.truth(left){B(c.cmp(v_dpi_6.get(),c.load("m_steelseries_sensei_raw",super::m_steelseries_sensei_raw::init,"SENSEI_RAW_DPI_MIN")?)<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_dpi_6.get(),c.load("m_steelseries_sensei_raw",super::m_steelseries_sensei_raw::init,"SENSEI_RAW_DPI_MAX")?)>0.0)}else{left}};if !c.truth(left){B(!c.eq(D(c.num(D(c.num(v_dpi_6.get())-c.num(c.load("m_steelseries_sensei_raw",super::m_steelseries_sensei_raw::init,"SENSEI_RAW_DPI_MIN")?)))%c.num(c.load("m_steelseries_sensei_raw",super::m_steelseries_sensei_raw::init,"SENSEI_RAW_DPI_STEP")?)),D(0.0)))}else{left}}){{

return Err(c.new_(c.load("m_steelseries_sensei_raw",super::m_steelseries_sensei_raw::init,"SenseiRawProtocolError")?,&[c.concat(&[S("SteelSeries Sensei [RAW] DPI must be "),c.load("m_steelseries_sensei_raw",super::m_steelseries_sensei_raw::init,"SENSEI_RAW_DPI_MIN")?,S("–"),c.method(c.load("m_steelseries_sensei_raw",super::m_steelseries_sensei_raw::init,"SENSEI_RAW_DPI_MAX")?,S("toLocaleString"),&[S("en-US")])?,S(" in "),c.load("m_steelseries_sensei_raw",super::m_steelseries_sensei_raw::init,"SENSEI_RAW_DPI_STEP")?,S(" DPI steps.")])])?);
}}
return Ok(c.add(D(c.num(D(c.num(v_dpi_6.get())-c.num(c.load("m_steelseries_sensei_raw",super::m_steelseries_sensei_raw::init,"SENSEI_RAW_DPI_MIN")?)))/c.num(c.load("m_steelseries_sensei_raw",super::m_steelseries_sensei_raw::init,"SENSEI_RAW_DPI_STEP")?)),D(1.0)));
}
Ok(U)
}
// steelseriesSenseiRawEncodeSensitivity1 @ 91
fn v_steelseriesSenseiRawEncodeSensitivity1_7(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_dpi_8=Cell::new(U);
store(&v_dpi_8,arg(args,0));
{

return Ok(c.new_(c.global("Uint8Array"),&[c.list(&{let mut v_v_9=Vec::new();v_v_9.extend(c.items(c.get(c.load("m_steelseries_sensei_raw",super::m_steelseries_sensei_raw::init,"SENSEI_RAW_COMMAND")?,S("sensitivity1"))?)?);v_v_9.push(c.call(c.load("m_steelseries_sensei_raw",super::m_steelseries_sensei_raw::init,"encodeDpiByte")?,U,&[v_dpi_8.get()])?);v_v_9})])?);
}
Ok(U)
}
// steelseriesSenseiRawEncodeSensitivity2 @ 95
fn v_steelseriesSenseiRawEncodeSensitivity2_10(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_dpi_11=Cell::new(U);
store(&v_dpi_11,arg(args,0));
{

return Ok(c.new_(c.global("Uint8Array"),&[c.list(&{let mut v_v_12=Vec::new();v_v_12.extend(c.items(c.get(c.load("m_steelseries_sensei_raw",super::m_steelseries_sensei_raw::init,"SENSEI_RAW_COMMAND")?,S("sensitivity2"))?)?);v_v_12.push(c.call(c.load("m_steelseries_sensei_raw",super::m_steelseries_sensei_raw::init,"encodeDpiByte")?,U,&[v_dpi_11.get()])?);v_v_12})])?);
}
Ok(U)
}
// steelseriesSenseiRawEncodePollingRate @ 99
fn v_steelseriesSenseiRawEncodePollingRate_13(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_pollingRateHz_14=Cell::new(U);
store(&v_pollingRateHz_14,arg(args,0));
{
let v_byte_15=Cell::new(U);
store(&v_byte_15,c.method(c.load("m_steelseries_sensei_raw",super::m_steelseries_sensei_raw::init,"POLLING_RATE_TO_BYTE")?,S("get"),&[v_pollingRateHz_14.get()])?);
if c.truth(B(c.eq(v_byte_15.get(),U))){{

return Err(c.new_(c.load("m_steelseries_sensei_raw",super::m_steelseries_sensei_raw::init,"SenseiRawProtocolError")?,&[S("SteelSeries Sensei [RAW] supports 125, 250, 500, or 1000 Hz polling.")])?);
}}
return Ok(c.new_(c.global("Uint8Array"),&[c.list(&{let mut v_v_16=Vec::new();v_v_16.extend(c.items(c.get(c.load("m_steelseries_sensei_raw",super::m_steelseries_sensei_raw::init,"SENSEI_RAW_COMMAND")?,S("pollingRate"))?)?);v_v_16.push(v_byte_15.get());v_v_16})])?);
}
Ok(U)
}
// steelseriesSenseiRawSaveCommand @ 107
fn v_steelseriesSenseiRawSaveCommand_17(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.new_(c.global("Uint8Array"),&[c.load("m_steelseries_sensei_raw",super::m_steelseries_sensei_raw::init,"SENSEI_RAW_SAVE_COMMAND")?])?);
}
Ok(U)
}
// steelseriesSenseiRawFirmwareQuery @ 111
fn v_steelseriesSenseiRawFirmwareQuery_18(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.new_(c.global("Uint8Array"),&[c.get(c.load("m_steelseries_sensei_raw",super::m_steelseries_sensei_raw::init,"SENSEI_RAW_COMMAND")?,S("firmware"))?])?);
}
Ok(U)
}
// steelseriesSenseiRawActiveCpiQuery @ 115
fn v_steelseriesSenseiRawActiveCpiQuery_19(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.new_(c.global("Uint8Array"),&[c.get(c.load("m_steelseries_sensei_raw",super::m_steelseries_sensei_raw::init,"SENSEI_RAW_COMMAND")?,S("activeCpiIndex"))?])?);
}
Ok(U)
}
// steelseriesSenseiRawDecodeFirmware @ 119
fn v_steelseriesSenseiRawDecodeFirmware_20(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_payload_21=Cell::new(U);
store(&v_payload_21,arg(args,0));
{
let v_bytes_22=Cell::new(U);
if c.truth(B(c.cmp(c.get(v_payload_21.get(),S("length"))?,c.load("m_steelseries_sensei_raw",super::m_steelseries_sensei_raw::init,"SENSEI_RAW_FIRMWARE_RESPONSE_LENGTH")?)<0.0)){{

return Err(c.new_(c.load("m_steelseries_sensei_raw",super::m_steelseries_sensei_raw::init,"SenseiRawProtocolError")?,&[S("SteelSeries Sensei [RAW] firmware response is shorter than two bytes.")])?);
}}
store(&v_bytes_22,c.list(&[c.get(v_payload_21.get(),D(0.0))?,c.get(v_payload_21.get(),D(1.0))?]));
return Ok(c.obj(&[(S("bytes"),v_bytes_22.get()),
(S("display"),c.concat(&[S(""),c.get(v_bytes_22.get(),D(1.0))?,S("."),c.get(v_bytes_22.get(),D(0.0))?,S("")]))]));
}
Ok(U)
}
// steelseriesSenseiRawEncodeLedBrightness @ 135
fn v_steelseriesSenseiRawEncodeLedBrightness_23(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_brightness_24=Cell::new(U);
store(&v_brightness_24,arg(args,0));
{
let v_byte_25=Cell::new(U);
store(&v_byte_25,c.get(c.load("m_steelseries_sensei_raw",super::m_steelseries_sensei_raw::init,"SENSEI_RAW_BRIGHTNESS_TO_BYTE")?,v_brightness_24.get())?);
if c.truth(B(c.eq(v_byte_25.get(),U))){{

return Err(c.new_(c.load("m_steelseries_sensei_raw",super::m_steelseries_sensei_raw::init,"SenseiRawProtocolError")?,&[c.concat(&[S("SteelSeries Sensei [RAW] brightness must be one of: "),c.method(c.method(c.global("Object"),S("keys"),&[c.load("m_steelseries_sensei_raw",super::m_steelseries_sensei_raw::init,"SENSEI_RAW_BRIGHTNESS_TO_BYTE")?])?,S("join"),&[S(", ")])?,S(".")])])?);
}}
return Ok(c.new_(c.global("Uint8Array"),&[c.list(&{let mut v_v_26=Vec::new();v_v_26.extend(c.items(c.get(c.load("m_steelseries_sensei_raw",super::m_steelseries_sensei_raw::init,"SENSEI_RAW_COMMAND")?,S("ledBrightness"))?)?);v_v_26.push(v_byte_25.get());v_v_26})])?);
}
Ok(U)
}
// steelseriesSenseiRawEncodeLedEffect @ 149
fn v_steelseriesSenseiRawEncodeLedEffect_27(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_effect_28=Cell::new(U);
store(&v_effect_28,arg(args,0));
{
let v_byte_29=Cell::new(U);
store(&v_byte_29,c.get(c.load("m_steelseries_sensei_raw",super::m_steelseries_sensei_raw::init,"SENSEI_RAW_EFFECT_TO_BYTE")?,v_effect_28.get())?);
if c.truth(B(c.eq(v_byte_29.get(),U))){{

return Err(c.new_(c.load("m_steelseries_sensei_raw",super::m_steelseries_sensei_raw::init,"SenseiRawProtocolError")?,&[c.concat(&[S("SteelSeries Sensei [RAW] effect must be one of: "),c.method(c.method(c.global("Object"),S("keys"),&[c.load("m_steelseries_sensei_raw",super::m_steelseries_sensei_raw::init,"SENSEI_RAW_EFFECT_TO_BYTE")?])?,S("join"),&[S(", ")])?,S(".")])])?);
}}
return Ok(c.new_(c.global("Uint8Array"),&[c.list(&{let mut v_v_30=Vec::new();v_v_30.extend(c.items(c.get(c.load("m_steelseries_sensei_raw",super::m_steelseries_sensei_raw::init,"SENSEI_RAW_COMMAND")?,S("ledEffect"))?)?);v_v_30.push(v_byte_29.get());v_v_30})])?);
}
Ok(U)
}
// encodeKeyCode @ 179
fn v_encodeKeyCode_31(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_code_32=Cell::new(U);
let v_kind_33=Cell::new(U);
store(&v_code_32,arg(args,0));
store(&v_kind_33,arg(args,1));
{

if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_code_32.get()])?));if !c.truth(left){B(c.cmp(v_code_32.get(),D(0.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_code_32.get(),D(255.0))>0.0)}else{left}}){{

return Err(c.new_(c.load("m_steelseries_sensei_raw",super::m_steelseries_sensei_raw::init,"SenseiRawProtocolError")?,&[c.concat(&[S(""),v_kind_33.get(),S(" codes must be integers 0–255.")])])?);
}}
return Ok(v_code_32.get());
}
Ok(U)
}
// steelseriesSenseiRawEncodeButtonsMapping @ 190
fn v_steelseriesSenseiRawEncodeButtonsMapping_34(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_mapping_35=Cell::new(U);
store(&v_mapping_35,arg(args,0));
{
let v_names_36=Cell::new(U);
let v_packet_37=Cell::new(U);
{'v_loop_38: for elem in c.items(c.method(c.global("Object"),S("keys"),&[v_mapping_35.get()])?)?{c.step()?;let v_name_39=Cell::new(U);store(&v_name_39,elem);'v_loop_38_next: {{

if c.truth(B(!c.truth(c.method(c.global("Object"),S("hasOwn"),&[c.load("m_steelseries_sensei_raw",super::m_steelseries_sensei_raw::init,"SENSEI_RAW_BUTTONS")?,v_name_39.get()])?))){{

return Err(c.new_(c.load("m_steelseries_sensei_raw",super::m_steelseries_sensei_raw::init,"SenseiRawProtocolError")?,&[c.concat(&[S("Unknown SteelSeries Sensei [RAW] button \""),v_name_39.get(),S("\".")])])?);
}}
}}}}
store(&v_names_36,c.method(c.global("Object"),S("keys"),&[c.load("m_steelseries_sensei_raw",super::m_steelseries_sensei_raw::init,"SENSEI_RAW_BUTTONS")?])?);
store(&v_packet_37,c.method(c.new_(c.global("Array"),&[D(c.num(c.get(v_names_36.get(),S("length"))?)*c.num(c.load("m_steelseries_sensei_raw",super::m_steelseries_sensei_raw::init,"SENSEI_RAW_BUTTON_FIELD_LENGTH")?))])?,S("fill"),&[D(0.0)])?);
{'v_loop_40: for elem in c.items(c.method(c.global("Object"),S("entries"),&[v_mapping_35.get()])?)?{c.step()?;let v_name_41=Cell::new(U);
let v_action_42=Cell::new(U);let v_v_43=elem;store(&v_name_41,c.get(v_v_43,D(0.0))?);store(&v_action_42,c.get(v_v_43,D(1.0))?);'v_loop_40_next: {{
let v_offset_44=Cell::new(U);
let v_v_45=c.get(c.load("m_steelseries_sensei_raw",super::m_steelseries_sensei_raw::init,"SENSEI_RAW_BUTTONS")?,v_name_41.get())?;store(&v_offset_44,c.get(v_v_45,S("offset"))?);
'v_switch_46:{let disc=c.get(v_action_42.get(),S("type"))?;let start=if c.eq(disc,S("button")){0}else if c.eq(disc,S("disabled")){1}else if c.eq(disc,S("dpiSwitch")){2}else if c.eq(disc,S("keyboard")){3}else if c.eq(disc,S("multimedia")){4}else {5};if start<=0 {{

if c.truth(B(!c.truth(c.method(c.global("Object"),S("hasOwn"),&[c.load("m_steelseries_sensei_raw",super::m_steelseries_sensei_raw::init,"SENSEI_RAW_BUTTONS")?,c.get(v_action_42.get(),S("target"))?])?))){{

return Err(c.new_(c.load("m_steelseries_sensei_raw",super::m_steelseries_sensei_raw::init,"SenseiRawProtocolError")?,&[c.concat(&[S("Unknown SteelSeries Sensei [RAW] button \""),c.get(v_action_42.get(),S("target"))?,S("\".")])])?);
}}
let _={let obj=v_packet_37.get();let key=v_offset_44.get();c.set(obj,key,c.get(c.get(c.load("m_steelseries_sensei_raw",super::m_steelseries_sensei_raw::init,"SENSEI_RAW_BUTTONS")?,c.get(v_action_42.get(),S("target"))?)?,S("id"))?)?};
break 'v_switch_46;
}}
if start<=1 {{

let _={let obj=v_packet_37.get();let key=v_offset_44.get();c.set(obj,key,c.load("m_steelseries_sensei_raw",super::m_steelseries_sensei_raw::init,"SENSEI_RAW_BUTTON_DISABLE")?)?};
break 'v_switch_46;
}}
if start<=2 {{

let _={let obj=v_packet_37.get();let key=v_offset_44.get();c.set(obj,key,c.load("m_steelseries_sensei_raw",super::m_steelseries_sensei_raw::init,"SENSEI_RAW_BUTTON_DPI_SWITCH")?)?};
break 'v_switch_46;
}}
if start<=3 {{

let _={let obj=v_packet_37.get();let key=v_offset_44.get();c.set(obj,key,c.load("m_steelseries_sensei_raw",super::m_steelseries_sensei_raw::init,"SENSEI_RAW_BUTTON_KEYBOARD")?)?};
let _={let obj=v_packet_37.get();let key=c.add(v_offset_44.get(),D(1.0));c.set(obj,key,c.call(c.load("m_steelseries_sensei_raw",super::m_steelseries_sensei_raw::init,"encodeKeyCode")?,U,&[c.get(v_action_42.get(),S("code"))?,S("Keyboard scan")])?)?};
break 'v_switch_46;
}}
if start<=4 {{

let _={let obj=v_packet_37.get();let key=v_offset_44.get();c.set(obj,key,c.load("m_steelseries_sensei_raw",super::m_steelseries_sensei_raw::init,"SENSEI_RAW_BUTTON_MULTIMEDIA")?)?};
let _={let obj=v_packet_37.get();let key=c.add(v_offset_44.get(),D(1.0));c.set(obj,key,c.call(c.load("m_steelseries_sensei_raw",super::m_steelseries_sensei_raw::init,"encodeKeyCode")?,U,&[c.get(v_action_42.get(),S("code"))?,S("Multimedia key")])?)?};
break 'v_switch_46;
}}
if start<=5 {{

return Err(c.new_(c.load("m_steelseries_sensei_raw",super::m_steelseries_sensei_raw::init,"SenseiRawProtocolError")?,&[S("Unsupported SteelSeries Sensei [RAW] button action.")])?);
}}}
}}}}
return Ok(c.new_(c.global("Uint8Array"),&[c.list(&{let mut v_v_47=Vec::new();v_v_47.extend(c.items(c.get(c.load("m_steelseries_sensei_raw",super::m_steelseries_sensei_raw::init,"SENSEI_RAW_COMMAND")?,S("buttonsMapping"))?)?);v_v_47.extend(c.items(v_packet_37.get())?);v_v_47})])?);
}
Ok(U)
}
