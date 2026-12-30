// Native Rust port of @openmouse/protocol 0.92.0. AGPL-3.0-or-later. See tools/translate.mjs.
// steelseries/rival-300.js
use crate::*;
pub(super) fn init(c:&Ctx)->R{
let this=U;
c.define("m_steelseries_rival_300","steelseriesRival300DpiOptions",c.func(v_steelseriesRival300DpiOptions_1,false,None,&[]));
c.define("m_steelseries_rival_300","encodeDpiByte",c.func(v_encodeDpiByte_5,false,None,&[]));
c.define("m_steelseries_rival_300","steelseriesRival300EncodeSensitivity1",c.func(v_steelseriesRival300EncodeSensitivity1_7,false,None,&[]));
c.define("m_steelseries_rival_300","steelseriesRival300EncodeSensitivity2",c.func(v_steelseriesRival300EncodeSensitivity2_10,false,None,&[]));
c.define("m_steelseries_rival_300","steelseriesRival300EncodePollingRate",c.func(v_steelseriesRival300EncodePollingRate_13,false,None,&[]));
c.define("m_steelseries_rival_300","steelseriesRival300SaveCommand",c.func(v_steelseriesRival300SaveCommand_17,false,None,&[]));
c.define("m_steelseries_rival_300","steelseriesRival300FirmwareQuery",c.func(v_steelseriesRival300FirmwareQuery_18,false,None,&[]));
c.define("m_steelseries_rival_300","steelseriesRival300ActiveCpiQuery",c.func(v_steelseriesRival300ActiveCpiQuery_19,false,None,&[]));
c.define("m_steelseries_rival_300","steelseriesRival300DecodeActivePreset",c.func(v_steelseriesRival300DecodeActivePreset_20,false,None,&[]));
c.define("m_steelseries_rival_300","steelseriesRival300DecodeFirmware",c.func(v_steelseriesRival300DecodeFirmware_23,false,None,&[]));
c.define("m_steelseries_rival_300","encodeRgb",c.func(v_encodeRgb_26,false,None,&[]));
c.define("m_steelseries_rival_300","steelseriesRival300EncodeLedColor",c.func(v_steelseriesRival300EncodeLedColor_32,false,None,&[]));
c.define("m_steelseries_rival_300","steelseriesRival300EncodeLedEffect",c.func(v_steelseriesRival300EncodeLedEffect_39,false,None,&[]));
c.define("m_steelseries_rival_300","encodeKeyCode",c.func(v_encodeKeyCode_45,false,None,&[]));
c.define("m_steelseries_rival_300","steelseriesRival300EncodeButtonsMapping",c.func(v_steelseriesRival300EncodeButtonsMapping_48,false,None,&[]));
c.define("m_steelseries_rival_300","RIVAL300_REPORT_ID",D(0.0));
c.define("m_steelseries_rival_300","RIVAL300_COMMAND",c.literal("{\"sensitivity1\":[3,1],\"sensitivity2\":[3,2],\"pollingRate\":[4,0],\"logoColor\":[8,1],\"wheelColor\":[8,2],\"logoEffect\":[7,1],\"wheelEffect\":[7,2],\"buttonsMapping\":[49,0],\"save\":[9,0],\"firmware\":[16,0],\"activeCpiIndex\":[22,0]}")?);
c.define("m_steelseries_rival_300","RIVAL300_SAVE_COMMAND",c.list(&[D(9.0),D(0.0)]));
c.define("m_steelseries_rival_300","RIVAL300_FIRMWARE_RESPONSE_LENGTH",D(2.0));
c.define("m_steelseries_rival_300","RIVAL300_POLLING_RATES",c.list(&[D(125.0),D(250.0),D(500.0),D(1000.0)]));
c.define("m_steelseries_rival_300","POLLING_RATE_TO_BYTE",c.new_(c.global("Map"),&[c.list(&[c.list(&[D(1000.0),D(1.0)]),c.list(&[D(500.0),D(2.0)]),c.list(&[D(250.0),D(3.0)]),c.list(&[D(125.0),D(4.0)])])])?);
c.define("m_steelseries_rival_300","RIVAL300_DPI_MIN",D(50.0));
c.define("m_steelseries_rival_300","RIVAL300_DPI_MAX",D(6500.0));
c.define("m_steelseries_rival_300","RIVAL300_DPI_STEP",D(50.0));
c.define("m_steelseries_rival_300","RIVAL300_DEFAULT_DPI_PRESET_1",D(800.0));
c.define("m_steelseries_rival_300","RIVAL300_DEFAULT_DPI_PRESET_2",D(1600.0));
c.define("m_steelseries_rival_300","RIVAL300_DEFAULT_POLLING_RATE",D(1000.0));
c.define("m_steelseries_rival_300","Rival300ProtocolError",{let class=c.class("Rival300ProtocolError",c.global("Error"),U,U,&[]);class});
c.define("m_steelseries_rival_300","LED_COLOR_COMMAND",c.obj(&[(S("logo"),c.get(c.load("m_steelseries_rival_300",super::m_steelseries_rival_300::init,"RIVAL300_COMMAND")?,S("logoColor"))?),
(S("wheel"),c.get(c.load("m_steelseries_rival_300",super::m_steelseries_rival_300::init,"RIVAL300_COMMAND")?,S("wheelColor"))?)]));
c.define("m_steelseries_rival_300","LED_EFFECT_COMMAND",c.obj(&[(S("logo"),c.get(c.load("m_steelseries_rival_300",super::m_steelseries_rival_300::init,"RIVAL300_COMMAND")?,S("logoEffect"))?),
(S("wheel"),c.get(c.load("m_steelseries_rival_300",super::m_steelseries_rival_300::init,"RIVAL300_COMMAND")?,S("wheelEffect"))?)]));
c.define("m_steelseries_rival_300","RIVAL300_LIGHT_EFFECT_TO_BYTE",c.obj(&[(S("steady"),D(1.0)),
(S("breath"),D(3.0))]));
c.define("m_steelseries_rival_300","RIVAL300_BUTTONS",c.obj(&[(S("button1"),c.obj(&[(S("id"),D(1.0)),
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
c.define("m_steelseries_rival_300","RIVAL300_BUTTON_FIELD_LENGTH",D(5.0));
c.define("m_steelseries_rival_300","RIVAL300_BUTTON_DISABLE",D(0.0));
c.define("m_steelseries_rival_300","RIVAL300_BUTTON_DPI_SWITCH",D(48.0));
c.define("m_steelseries_rival_300","RIVAL300_BUTTON_SCROLL_UP",D(49.0));
c.define("m_steelseries_rival_300","RIVAL300_BUTTON_SCROLL_DOWN",D(50.0));
c.define("m_steelseries_rival_300","RIVAL300_BUTTON_KEYBOARD",D(81.0));
c.define("m_steelseries_rival_300","RIVAL300_BUTTON_MULTIMEDIA",D(97.0));
Ok(U)
}
// steelseriesRival300DpiOptions @ 77
fn v_steelseriesRival300DpiOptions_1(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_options_2=Cell::new(U);
store(&v_options_2,c.list(&[]));
{let v_dpi_4=Cell::new(U);store(&v_dpi_4,c.load("m_steelseries_rival_300",super::m_steelseries_rival_300::init,"RIVAL300_DPI_MIN")?);'v_loop_3: while c.truth(B(c.cmp(v_dpi_4.get(),c.load("m_steelseries_rival_300",super::m_steelseries_rival_300::init,"RIVAL300_DPI_MAX")?)<=0.0)){c.step()?;'v_loop_3_next: {{

let _=c.method(v_options_2.get(),S("push"),&[v_dpi_4.get()])?;
}}let _={let old=v_dpi_4.get();let new=c.add(old,c.load("m_steelseries_rival_300",super::m_steelseries_rival_300::init,"RIVAL300_DPI_STEP")?);store(&v_dpi_4,new);new};}}
return Ok(v_options_2.get());
}
Ok(U)
}
// encodeDpiByte @ 88
fn v_encodeDpiByte_5(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_dpi_6=Cell::new(U);
store(&v_dpi_6,arg(args,0));
{

if c.truth({let left={let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_dpi_6.get()])?));if !c.truth(left){B(c.cmp(v_dpi_6.get(),c.load("m_steelseries_rival_300",super::m_steelseries_rival_300::init,"RIVAL300_DPI_MIN")?)<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_dpi_6.get(),c.load("m_steelseries_rival_300",super::m_steelseries_rival_300::init,"RIVAL300_DPI_MAX")?)>0.0)}else{left}};if !c.truth(left){B(!c.eq(D(c.num(D(c.num(v_dpi_6.get())-c.num(c.load("m_steelseries_rival_300",super::m_steelseries_rival_300::init,"RIVAL300_DPI_MIN")?)))%c.num(c.load("m_steelseries_rival_300",super::m_steelseries_rival_300::init,"RIVAL300_DPI_STEP")?)),D(0.0)))}else{left}}){{

return Err(c.new_(c.load("m_steelseries_rival_300",super::m_steelseries_rival_300::init,"Rival300ProtocolError")?,&[c.concat(&[S("SteelSeries Rival 300 DPI must be "),c.load("m_steelseries_rival_300",super::m_steelseries_rival_300::init,"RIVAL300_DPI_MIN")?,S("–"),c.method(c.load("m_steelseries_rival_300",super::m_steelseries_rival_300::init,"RIVAL300_DPI_MAX")?,S("toLocaleString"),&[S("en-US")])?,S(" in "),c.load("m_steelseries_rival_300",super::m_steelseries_rival_300::init,"RIVAL300_DPI_STEP")?,S(" DPI steps.")])])?);
}}
return Ok(c.add(D(c.num(D(c.num(v_dpi_6.get())-c.num(c.load("m_steelseries_rival_300",super::m_steelseries_rival_300::init,"RIVAL300_DPI_MIN")?)))/c.num(c.load("m_steelseries_rival_300",super::m_steelseries_rival_300::init,"RIVAL300_DPI_STEP")?)),D(1.0)));
}
Ok(U)
}
// steelseriesRival300EncodeSensitivity1 @ 98
fn v_steelseriesRival300EncodeSensitivity1_7(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_dpi_8=Cell::new(U);
store(&v_dpi_8,arg(args,0));
{

return Ok(c.new_(c.global("Uint8Array"),&[c.list(&{let mut v_v_9=Vec::new();v_v_9.extend(c.items(c.get(c.load("m_steelseries_rival_300",super::m_steelseries_rival_300::init,"RIVAL300_COMMAND")?,S("sensitivity1"))?)?);v_v_9.push(c.call(c.load("m_steelseries_rival_300",super::m_steelseries_rival_300::init,"encodeDpiByte")?,U,&[v_dpi_8.get()])?);v_v_9})])?);
}
Ok(U)
}
// steelseriesRival300EncodeSensitivity2 @ 102
fn v_steelseriesRival300EncodeSensitivity2_10(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_dpi_11=Cell::new(U);
store(&v_dpi_11,arg(args,0));
{

return Ok(c.new_(c.global("Uint8Array"),&[c.list(&{let mut v_v_12=Vec::new();v_v_12.extend(c.items(c.get(c.load("m_steelseries_rival_300",super::m_steelseries_rival_300::init,"RIVAL300_COMMAND")?,S("sensitivity2"))?)?);v_v_12.push(c.call(c.load("m_steelseries_rival_300",super::m_steelseries_rival_300::init,"encodeDpiByte")?,U,&[v_dpi_11.get()])?);v_v_12})])?);
}
Ok(U)
}
// steelseriesRival300EncodePollingRate @ 106
fn v_steelseriesRival300EncodePollingRate_13(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_pollingRateHz_14=Cell::new(U);
store(&v_pollingRateHz_14,arg(args,0));
{
let v_byte_15=Cell::new(U);
store(&v_byte_15,c.method(c.load("m_steelseries_rival_300",super::m_steelseries_rival_300::init,"POLLING_RATE_TO_BYTE")?,S("get"),&[v_pollingRateHz_14.get()])?);
if c.truth(B(c.eq(v_byte_15.get(),U))){{

return Err(c.new_(c.load("m_steelseries_rival_300",super::m_steelseries_rival_300::init,"Rival300ProtocolError")?,&[S("SteelSeries Rival 300 supports 125, 250, 500, or 1000 Hz polling.")])?);
}}
return Ok(c.new_(c.global("Uint8Array"),&[c.list(&{let mut v_v_16=Vec::new();v_v_16.extend(c.items(c.get(c.load("m_steelseries_rival_300",super::m_steelseries_rival_300::init,"RIVAL300_COMMAND")?,S("pollingRate"))?)?);v_v_16.push(v_byte_15.get());v_v_16})])?);
}
Ok(U)
}
// steelseriesRival300SaveCommand @ 114
fn v_steelseriesRival300SaveCommand_17(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.new_(c.global("Uint8Array"),&[c.load("m_steelseries_rival_300",super::m_steelseries_rival_300::init,"RIVAL300_SAVE_COMMAND")?])?);
}
Ok(U)
}
// steelseriesRival300FirmwareQuery @ 118
fn v_steelseriesRival300FirmwareQuery_18(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.new_(c.global("Uint8Array"),&[c.get(c.load("m_steelseries_rival_300",super::m_steelseries_rival_300::init,"RIVAL300_COMMAND")?,S("firmware"))?])?);
}
Ok(U)
}
// steelseriesRival300ActiveCpiQuery @ 122
fn v_steelseriesRival300ActiveCpiQuery_19(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.new_(c.global("Uint8Array"),&[c.get(c.load("m_steelseries_rival_300",super::m_steelseries_rival_300::init,"RIVAL300_COMMAND")?,S("activeCpiIndex"))?])?);
}
Ok(U)
}
// steelseriesRival300DecodeActivePreset @ 132
fn v_steelseriesRival300DecodeActivePreset_20(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_payload_21=Cell::new(U);
store(&v_payload_21,arg(args,0));
{
let v_level_22=Cell::new(U);
store(&v_level_22,c.get(v_payload_21.get(),D(0.0))?);
if c.truth({let left=B(!c.eq(v_level_22.get(),D(1.0)));if c.truth(left){B(!c.eq(v_level_22.get(),D(2.0)))}else{left}}){{

return Err(c.new_(c.load("m_steelseries_rival_300",super::m_steelseries_rival_300::init,"Rival300ProtocolError")?,&[c.concat(&[S("SteelSeries Rival 300 active preset reply was not 1 or 2 (got "),{if c.truth(B(c.eq(v_level_22.get(),U))){S("nothing")}else{c.concat(&[S("0x"),c.method(v_level_22.get(),S("toString"),&[D(16.0)])?,S("")])}},S(").")])])?);
}}
return Ok(v_level_22.get());
}
Ok(U)
}
// steelseriesRival300DecodeFirmware @ 140
fn v_steelseriesRival300DecodeFirmware_23(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_payload_24=Cell::new(U);
store(&v_payload_24,arg(args,0));
{
let v_bytes_25=Cell::new(U);
if c.truth(B(c.cmp(c.get(v_payload_24.get(),S("length"))?,c.load("m_steelseries_rival_300",super::m_steelseries_rival_300::init,"RIVAL300_FIRMWARE_RESPONSE_LENGTH")?)<0.0)){{

return Err(c.new_(c.load("m_steelseries_rival_300",super::m_steelseries_rival_300::init,"Rival300ProtocolError")?,&[S("SteelSeries Rival 300 firmware response is shorter than two bytes.")])?);
}}
store(&v_bytes_25,c.list(&[c.get(v_payload_24.get(),D(0.0))?,c.get(v_payload_24.get(),D(1.0))?]));
return Ok(c.obj(&[(S("bytes"),v_bytes_25.get()),
(S("display"),c.concat(&[S(""),c.get(v_bytes_25.get(),D(1.0))?,S("."),c.get(v_bytes_25.get(),D(0.0))?,S("")]))]));
}
Ok(U)
}
// encodeRgb @ 155
fn v_encodeRgb_26(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_r_27=Cell::new(U);
let v_g_28=Cell::new(U);
let v_b_29=Cell::new(U);
store(&v_r_27,arg(args,0));
store(&v_g_28,arg(args,1));
store(&v_b_29,arg(args,2));
{

{'v_loop_30: for elem in c.items(c.list(&[v_r_27.get(),v_g_28.get(),v_b_29.get()]))?{c.step()?;let v_channel_31=Cell::new(U);store(&v_channel_31,elem);'v_loop_30_next: {{

if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_channel_31.get()])?));if !c.truth(left){B(c.cmp(v_channel_31.get(),D(0.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_channel_31.get(),D(255.0))>0.0)}else{left}}){{

return Err(c.new_(c.load("m_steelseries_rival_300",super::m_steelseries_rival_300::init,"Rival300ProtocolError")?,&[S("RGB channels must be integers 0–255.")])?);
}}
}}}}
return Ok(c.list(&[v_r_27.get(),v_g_28.get(),v_b_29.get()]));
}
Ok(U)
}
// steelseriesRival300EncodeLedColor @ 164
fn v_steelseriesRival300EncodeLedColor_32(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_led_33=Cell::new(U);
let v_r_34=Cell::new(U);
let v_g_35=Cell::new(U);
let v_b_36=Cell::new(U);
store(&v_led_33,arg(args,0));
store(&v_r_34,arg(args,1));
store(&v_g_35,arg(args,2));
store(&v_b_36,arg(args,3));
{
let v_command_37=Cell::new(U);
store(&v_command_37,c.get(c.load("m_steelseries_rival_300",super::m_steelseries_rival_300::init,"LED_COLOR_COMMAND")?,v_led_33.get())?);
if c.truth(B(!c.truth(v_command_37.get()))){{

return Err(c.new_(c.load("m_steelseries_rival_300",super::m_steelseries_rival_300::init,"Rival300ProtocolError")?,&[S("SteelSeries Rival 300 LEDs are \"logo\" and \"wheel\" only.")])?);
}}
return Ok(c.new_(c.global("Uint8Array"),&[c.list(&{let mut v_v_38=Vec::new();v_v_38.extend(c.items(v_command_37.get())?);v_v_38.extend(c.items(c.call(c.load("m_steelseries_rival_300",super::m_steelseries_rival_300::init,"encodeRgb")?,U,&[v_r_34.get(),v_g_35.get(),v_b_36.get()])?)?);v_v_38})])?);
}
Ok(U)
}
// steelseriesRival300EncodeLedEffect @ 176
fn v_steelseriesRival300EncodeLedEffect_39(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_led_40=Cell::new(U);
let v_effect_41=Cell::new(U);
store(&v_led_40,arg(args,0));
store(&v_effect_41,arg(args,1));
{
let v_command_42=Cell::new(U);
let v_byte_43=Cell::new(U);
store(&v_command_42,c.get(c.load("m_steelseries_rival_300",super::m_steelseries_rival_300::init,"LED_EFFECT_COMMAND")?,v_led_40.get())?);
if c.truth(B(!c.truth(v_command_42.get()))){{

return Err(c.new_(c.load("m_steelseries_rival_300",super::m_steelseries_rival_300::init,"Rival300ProtocolError")?,&[S("SteelSeries Rival 300 LEDs are \"logo\" and \"wheel\" only.")])?);
}}
store(&v_byte_43,c.get(c.load("m_steelseries_rival_300",super::m_steelseries_rival_300::init,"RIVAL300_LIGHT_EFFECT_TO_BYTE")?,v_effect_41.get())?);
if c.truth(B(c.eq(v_byte_43.get(),U))){{

return Err(c.new_(c.load("m_steelseries_rival_300",super::m_steelseries_rival_300::init,"Rival300ProtocolError")?,&[c.concat(&[S("SteelSeries Rival 300 light effect must be one of: "),c.method(c.method(c.global("Object"),S("keys"),&[c.load("m_steelseries_rival_300",super::m_steelseries_rival_300::init,"RIVAL300_LIGHT_EFFECT_TO_BYTE")?])?,S("join"),&[S(", ")])?,S(".")])])?);
}}
return Ok(c.new_(c.global("Uint8Array"),&[c.list(&{let mut v_v_44=Vec::new();v_v_44.extend(c.items(v_command_42.get())?);v_v_44.push(v_byte_43.get());v_v_44})])?);
}
Ok(U)
}
// encodeKeyCode @ 204
fn v_encodeKeyCode_45(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_code_46=Cell::new(U);
let v_kind_47=Cell::new(U);
store(&v_code_46,arg(args,0));
store(&v_kind_47,arg(args,1));
{

if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_code_46.get()])?));if !c.truth(left){B(c.cmp(v_code_46.get(),D(0.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_code_46.get(),D(255.0))>0.0)}else{left}}){{

return Err(c.new_(c.load("m_steelseries_rival_300",super::m_steelseries_rival_300::init,"Rival300ProtocolError")?,&[c.concat(&[S(""),v_kind_47.get(),S(" codes must be integers 0–255.")])])?);
}}
return Ok(v_code_46.get());
}
Ok(U)
}
// steelseriesRival300EncodeButtonsMapping @ 215
fn v_steelseriesRival300EncodeButtonsMapping_48(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_mapping_49=Cell::new(U);
store(&v_mapping_49,arg(args,0));
{
let v_names_50=Cell::new(U);
let v_packet_51=Cell::new(U);
{'v_loop_52: for elem in c.items(c.method(c.global("Object"),S("keys"),&[v_mapping_49.get()])?)?{c.step()?;let v_name_53=Cell::new(U);store(&v_name_53,elem);'v_loop_52_next: {{

if c.truth(B(!c.truth(c.method(c.global("Object"),S("hasOwn"),&[c.load("m_steelseries_rival_300",super::m_steelseries_rival_300::init,"RIVAL300_BUTTONS")?,v_name_53.get()])?))){{

return Err(c.new_(c.load("m_steelseries_rival_300",super::m_steelseries_rival_300::init,"Rival300ProtocolError")?,&[c.concat(&[S("Unknown SteelSeries Rival 300 button \""),v_name_53.get(),S("\".")])])?);
}}
}}}}
store(&v_names_50,c.method(c.global("Object"),S("keys"),&[c.load("m_steelseries_rival_300",super::m_steelseries_rival_300::init,"RIVAL300_BUTTONS")?])?);
store(&v_packet_51,c.method(c.new_(c.global("Array"),&[D(c.num(c.get(v_names_50.get(),S("length"))?)*c.num(c.load("m_steelseries_rival_300",super::m_steelseries_rival_300::init,"RIVAL300_BUTTON_FIELD_LENGTH")?))])?,S("fill"),&[D(0.0)])?);
{'v_loop_54: for elem in c.items(c.method(c.global("Object"),S("entries"),&[v_mapping_49.get()])?)?{c.step()?;let v_name_55=Cell::new(U);
let v_action_56=Cell::new(U);let v_v_57=elem;store(&v_name_55,c.get(v_v_57,D(0.0))?);store(&v_action_56,c.get(v_v_57,D(1.0))?);'v_loop_54_next: {{
let v_offset_58=Cell::new(U);
let v_v_59=c.get(c.load("m_steelseries_rival_300",super::m_steelseries_rival_300::init,"RIVAL300_BUTTONS")?,v_name_55.get())?;store(&v_offset_58,c.get(v_v_59,S("offset"))?);
'v_switch_60:{let disc=c.get(v_action_56.get(),S("type"))?;let start=if c.eq(disc,S("button")){0}else if c.eq(disc,S("disabled")){1}else if c.eq(disc,S("dpiSwitch")){2}else if c.eq(disc,S("scrollUp")){3}else if c.eq(disc,S("scrollDown")){4}else if c.eq(disc,S("keyboard")){5}else if c.eq(disc,S("multimedia")){6}else {7};if start<=0 {{

if c.truth(B(!c.truth(c.method(c.global("Object"),S("hasOwn"),&[c.load("m_steelseries_rival_300",super::m_steelseries_rival_300::init,"RIVAL300_BUTTONS")?,c.get(v_action_56.get(),S("target"))?])?))){{

return Err(c.new_(c.load("m_steelseries_rival_300",super::m_steelseries_rival_300::init,"Rival300ProtocolError")?,&[c.concat(&[S("Unknown SteelSeries Rival 300 button \""),c.get(v_action_56.get(),S("target"))?,S("\".")])])?);
}}
let _={let obj=v_packet_51.get();let key=v_offset_58.get();c.set(obj,key,c.get(c.get(c.load("m_steelseries_rival_300",super::m_steelseries_rival_300::init,"RIVAL300_BUTTONS")?,c.get(v_action_56.get(),S("target"))?)?,S("id"))?)?};
break 'v_switch_60;
}}
if start<=1 {{

let _={let obj=v_packet_51.get();let key=v_offset_58.get();c.set(obj,key,c.load("m_steelseries_rival_300",super::m_steelseries_rival_300::init,"RIVAL300_BUTTON_DISABLE")?)?};
break 'v_switch_60;
}}
if start<=2 {{

let _={let obj=v_packet_51.get();let key=v_offset_58.get();c.set(obj,key,c.load("m_steelseries_rival_300",super::m_steelseries_rival_300::init,"RIVAL300_BUTTON_DPI_SWITCH")?)?};
break 'v_switch_60;
}}
if start<=3 {{

let _={let obj=v_packet_51.get();let key=v_offset_58.get();c.set(obj,key,c.load("m_steelseries_rival_300",super::m_steelseries_rival_300::init,"RIVAL300_BUTTON_SCROLL_UP")?)?};
break 'v_switch_60;
}}
if start<=4 {{

let _={let obj=v_packet_51.get();let key=v_offset_58.get();c.set(obj,key,c.load("m_steelseries_rival_300",super::m_steelseries_rival_300::init,"RIVAL300_BUTTON_SCROLL_DOWN")?)?};
break 'v_switch_60;
}}
if start<=5 {{

let _={let obj=v_packet_51.get();let key=v_offset_58.get();c.set(obj,key,c.load("m_steelseries_rival_300",super::m_steelseries_rival_300::init,"RIVAL300_BUTTON_KEYBOARD")?)?};
let _={let obj=v_packet_51.get();let key=c.add(v_offset_58.get(),D(1.0));c.set(obj,key,c.call(c.load("m_steelseries_rival_300",super::m_steelseries_rival_300::init,"encodeKeyCode")?,U,&[c.get(v_action_56.get(),S("code"))?,S("Keyboard scan")])?)?};
break 'v_switch_60;
}}
if start<=6 {{

let _={let obj=v_packet_51.get();let key=v_offset_58.get();c.set(obj,key,c.load("m_steelseries_rival_300",super::m_steelseries_rival_300::init,"RIVAL300_BUTTON_MULTIMEDIA")?)?};
let _={let obj=v_packet_51.get();let key=c.add(v_offset_58.get(),D(1.0));c.set(obj,key,c.call(c.load("m_steelseries_rival_300",super::m_steelseries_rival_300::init,"encodeKeyCode")?,U,&[c.get(v_action_56.get(),S("code"))?,S("Multimedia key")])?)?};
break 'v_switch_60;
}}
if start<=7 {{

return Err(c.new_(c.load("m_steelseries_rival_300",super::m_steelseries_rival_300::init,"Rival300ProtocolError")?,&[S("Unsupported SteelSeries Rival 300 button action.")])?);
}}}
}}}}
return Ok(c.new_(c.global("Uint8Array"),&[c.list(&{let mut v_v_61=Vec::new();v_v_61.extend(c.items(c.get(c.load("m_steelseries_rival_300",super::m_steelseries_rival_300::init,"RIVAL300_COMMAND")?,S("buttonsMapping"))?)?);v_v_61.extend(c.items(v_packet_51.get())?);v_v_61})])?);
}
Ok(U)
}
