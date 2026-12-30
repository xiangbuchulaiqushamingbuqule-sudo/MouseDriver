// Native Rust port of @openmouse/protocol 0.92.0. AGPL-3.0-or-later. See tools/translate.mjs.
// steelseries/sensei-310.js
use crate::*;
pub(super) fn init(c:&Ctx)->R{
let this=U;
c.define("m_steelseries_sensei_310","encodeDpiByte",c.func(v_encodeDpiByte_1,false,None,&[]));
c.define("m_steelseries_sensei_310","steelseriesSensei310DpiOptions",c.func(v_steelseriesSensei310DpiOptions_3,false,None,&[]));
c.define("m_steelseries_sensei_310","steelseriesSensei310EncodeSensitivity1",c.func(v_steelseriesSensei310EncodeSensitivity1_7,false,None,&[]));
c.define("m_steelseries_sensei_310","steelseriesSensei310EncodeSensitivity2",c.func(v_steelseriesSensei310EncodeSensitivity2_10,false,None,&[]));
c.define("m_steelseries_sensei_310","steelseriesSensei310EncodePollingRate",c.func(v_steelseriesSensei310EncodePollingRate_13,false,None,&[]));
c.define("m_steelseries_sensei_310","steelseriesSensei310SaveCommand",c.func(v_steelseriesSensei310SaveCommand_17,false,None,&[]));
c.define("m_steelseries_sensei_310","steelseriesSensei310FirmwareQuery",c.func(v_steelseriesSensei310FirmwareQuery_18,false,None,&[]));
c.define("m_steelseries_sensei_310","steelseriesSensei310DecodeFirmware",c.func(v_steelseriesSensei310DecodeFirmware_19,false,None,&[]));
c.define("m_steelseries_sensei_310","encodeRgb",c.func(v_encodeRgb_22,false,None,&[]));
c.define("m_steelseries_sensei_310","steelseriesSensei310EncodeLedColor",c.func(v_steelseriesSensei310EncodeLedColor_28,false,None,&[]));
c.define("m_steelseries_sensei_310","steelseriesSensei310EncodeButtonsMapping",c.func(v_steelseriesSensei310EncodeButtonsMapping_41,false,None,&[]));
c.define("m_steelseries_sensei_310","STEELSERIES_SENSEI310_REPORT_ID",D(0.0));
c.define("m_steelseries_sensei_310","SENSEI310_COMMAND",c.obj(&[(S("sensitivity1"),c.list(&[D(83.0),D(0.0),D(1.0)])),
(S("sensitivity2"),c.list(&[D(83.0),D(0.0),D(2.0)])),
(S("pollingRate"),c.list(&[D(84.0),D(0.0)])),
(S("ledColor"),c.list(&[D(91.0),D(0.0)])),
(S("buttonsMapping"),c.list(&[D(49.0),D(0.0)])),
(S("save"),c.list(&[D(89.0),D(0.0)])),
(S("firmware"),c.list(&[D(144.0),D(0.0)]))]));
c.define("m_steelseries_sensei_310","SENSITIVITY_SUFFIX",c.list(&[D(0.0),D(66.0)]));
c.define("m_steelseries_sensei_310","SENSEI310_SAVE_COMMAND",c.list(&[D(89.0),D(0.0)]));
c.define("m_steelseries_sensei_310","SENSEI310_FIRMWARE_RESPONSE_LENGTH",D(2.0));
c.define("m_steelseries_sensei_310","SENSEI310_POLLING_RATES",c.list(&[D(125.0),D(250.0),D(500.0),D(1000.0)]));
c.define("m_steelseries_sensei_310","POLLING_RATE_TO_BYTE",c.new_(c.global("Map"),&[c.list(&[c.list(&[D(1000.0),D(1.0)]),c.list(&[D(500.0),D(2.0)]),c.list(&[D(250.0),D(3.0)]),c.list(&[D(125.0),D(4.0)])])])?);
c.define("m_steelseries_sensei_310","SENSEI310_DPI_MIN",D(100.0));
c.define("m_steelseries_sensei_310","SENSEI310_DPI_MAX",D(12000.0));
c.define("m_steelseries_sensei_310","SENSEI310_DPI_STEP",D(100.0));
c.define("m_steelseries_sensei_310","Sensei310ProtocolError",{let class=c.class("Sensei310ProtocolError",c.global("Error"),U,U,&[]);class});
c.define("m_steelseries_sensei_310","LED_ID",c.obj(&[(S("logo"),D(0.0)),
(S("wheel"),D(1.0))]));
c.define("m_steelseries_sensei_310","RGBGRADIENT_HEADER_LENGTH",D(26.0));
c.define("m_steelseries_sensei_310","RGBGRADIENT_DURATION_OFFSET",D(1.0));
c.define("m_steelseries_sensei_310","RGBGRADIENT_REPEAT_OFFSET",D(17.0));
c.define("m_steelseries_sensei_310","RGBGRADIENT_TRIGGERS_OFFSET",D(21.0));
c.define("m_steelseries_sensei_310","RGBGRADIENT_COLOR_COUNT_OFFSET",D(25.0));
c.define("m_steelseries_sensei_310","RGBGRADIENT_DEFAULT_DURATION_MS",D(1000.0));
c.define("m_steelseries_sensei_310","SENSEI310_BUTTONS",c.literal("{\"button1\":{\"id\":1,\"offset\":0},\"button2\":{\"id\":2,\"offset\":5},\"button3\":{\"id\":3,\"offset\":10},\"button4\":{\"id\":4,\"offset\":15},\"button5\":{\"id\":5,\"offset\":20},\"button6\":{\"id\":6,\"offset\":25},\"button7\":{\"id\":7,\"offset\":30},\"button8\":{\"id\":8,\"offset\":35}}")?);
c.define("m_steelseries_sensei_310","SENSEI310_BUTTON_FIELD_LENGTH",D(5.0));
c.define("m_steelseries_sensei_310","SENSEI310_BUTTON_DISABLE",D(0.0));
c.define("m_steelseries_sensei_310","SENSEI310_BUTTON_KEYBOARD",D(81.0));
c.define("m_steelseries_sensei_310","SENSEI310_BUTTON_MULTIMEDIA",D(97.0));
c.define("m_steelseries_sensei_310","SENSEI310_BUTTON_DPI_SWITCH",D(48.0));
c.define("m_steelseries_sensei_310","SENSEI310_BUTTON_SCROLL_UP",D(49.0));
c.define("m_steelseries_sensei_310","SENSEI310_BUTTON_SCROLL_DOWN",D(50.0));
Ok(U)
}
// encodeDpiByte @ 75
fn v_encodeDpiByte_1(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_dpi_2=Cell::new(U);
store(&v_dpi_2,arg(args,0));
{

if c.truth({let left={let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_dpi_2.get()])?));if !c.truth(left){B(c.cmp(v_dpi_2.get(),c.load("m_steelseries_sensei_310",super::m_steelseries_sensei_310::init,"SENSEI310_DPI_MIN")?)<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_dpi_2.get(),c.load("m_steelseries_sensei_310",super::m_steelseries_sensei_310::init,"SENSEI310_DPI_MAX")?)>0.0)}else{left}};if !c.truth(left){B(!c.eq(D(c.num(D(c.num(v_dpi_2.get())-c.num(c.load("m_steelseries_sensei_310",super::m_steelseries_sensei_310::init,"SENSEI310_DPI_MIN")?)))%c.num(c.load("m_steelseries_sensei_310",super::m_steelseries_sensei_310::init,"SENSEI310_DPI_STEP")?)),D(0.0)))}else{left}}){{

return Err(c.new_(c.load("m_steelseries_sensei_310",super::m_steelseries_sensei_310::init,"Sensei310ProtocolError")?,&[c.concat(&[S("SteelSeries Sensei 310 DPI must be "),c.load("m_steelseries_sensei_310",super::m_steelseries_sensei_310::init,"SENSEI310_DPI_MIN")?,S("–"),c.method(c.load("m_steelseries_sensei_310",super::m_steelseries_sensei_310::init,"SENSEI310_DPI_MAX")?,S("toLocaleString"),&[S("en-US")])?,S(" in "),c.load("m_steelseries_sensei_310",super::m_steelseries_sensei_310::init,"SENSEI310_DPI_STEP")?,S(" DPI steps.")])])?);
}}
return Ok(D(c.num(D(c.num(v_dpi_2.get())-c.num(c.load("m_steelseries_sensei_310",super::m_steelseries_sensei_310::init,"SENSEI310_DPI_MIN")?)))/c.num(c.load("m_steelseries_sensei_310",super::m_steelseries_sensei_310::init,"SENSEI310_DPI_STEP")?)));
}
Ok(U)
}
// steelseriesSensei310DpiOptions @ 85
fn v_steelseriesSensei310DpiOptions_3(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_options_4=Cell::new(U);
store(&v_options_4,c.list(&[]));
{let v_dpi_6=Cell::new(U);store(&v_dpi_6,c.load("m_steelseries_sensei_310",super::m_steelseries_sensei_310::init,"SENSEI310_DPI_MIN")?);'v_loop_5: while c.truth(B(c.cmp(v_dpi_6.get(),c.load("m_steelseries_sensei_310",super::m_steelseries_sensei_310::init,"SENSEI310_DPI_MAX")?)<=0.0)){c.step()?;'v_loop_5_next: {{

let _=c.method(v_options_4.get(),S("push"),&[v_dpi_6.get()])?;
}}let _={let old=v_dpi_6.get();let new=c.add(old,c.load("m_steelseries_sensei_310",super::m_steelseries_sensei_310::init,"SENSEI310_DPI_STEP")?);store(&v_dpi_6,new);new};}}
return Ok(v_options_4.get());
}
Ok(U)
}
// steelseriesSensei310EncodeSensitivity1 @ 93
fn v_steelseriesSensei310EncodeSensitivity1_7(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_dpi_8=Cell::new(U);
store(&v_dpi_8,arg(args,0));
{

return Ok(c.new_(c.global("Uint8Array"),&[c.list(&{let mut v_v_9=Vec::new();v_v_9.extend(c.items(c.get(c.load("m_steelseries_sensei_310",super::m_steelseries_sensei_310::init,"SENSEI310_COMMAND")?,S("sensitivity1"))?)?);v_v_9.push(c.call(c.load("m_steelseries_sensei_310",super::m_steelseries_sensei_310::init,"encodeDpiByte")?,U,&[v_dpi_8.get()])?);v_v_9.extend(c.items(c.load("m_steelseries_sensei_310",super::m_steelseries_sensei_310::init,"SENSITIVITY_SUFFIX")?)?);v_v_9})])?);
}
Ok(U)
}
// steelseriesSensei310EncodeSensitivity2 @ 97
fn v_steelseriesSensei310EncodeSensitivity2_10(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_dpi_11=Cell::new(U);
store(&v_dpi_11,arg(args,0));
{

return Ok(c.new_(c.global("Uint8Array"),&[c.list(&{let mut v_v_12=Vec::new();v_v_12.extend(c.items(c.get(c.load("m_steelseries_sensei_310",super::m_steelseries_sensei_310::init,"SENSEI310_COMMAND")?,S("sensitivity2"))?)?);v_v_12.push(c.call(c.load("m_steelseries_sensei_310",super::m_steelseries_sensei_310::init,"encodeDpiByte")?,U,&[v_dpi_11.get()])?);v_v_12.extend(c.items(c.load("m_steelseries_sensei_310",super::m_steelseries_sensei_310::init,"SENSITIVITY_SUFFIX")?)?);v_v_12})])?);
}
Ok(U)
}
// steelseriesSensei310EncodePollingRate @ 101
fn v_steelseriesSensei310EncodePollingRate_13(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_pollingRateHz_14=Cell::new(U);
store(&v_pollingRateHz_14,arg(args,0));
{
let v_byte_15=Cell::new(U);
store(&v_byte_15,c.method(c.load("m_steelseries_sensei_310",super::m_steelseries_sensei_310::init,"POLLING_RATE_TO_BYTE")?,S("get"),&[v_pollingRateHz_14.get()])?);
if c.truth(B(c.eq(v_byte_15.get(),U))){{

return Err(c.new_(c.load("m_steelseries_sensei_310",super::m_steelseries_sensei_310::init,"Sensei310ProtocolError")?,&[S("SteelSeries Sensei 310 supports 125, 250, 500, or 1000 Hz polling.")])?);
}}
return Ok(c.new_(c.global("Uint8Array"),&[c.list(&{let mut v_v_16=Vec::new();v_v_16.extend(c.items(c.get(c.load("m_steelseries_sensei_310",super::m_steelseries_sensei_310::init,"SENSEI310_COMMAND")?,S("pollingRate"))?)?);v_v_16.push(v_byte_15.get());v_v_16})])?);
}
Ok(U)
}
// steelseriesSensei310SaveCommand @ 109
fn v_steelseriesSensei310SaveCommand_17(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.new_(c.global("Uint8Array"),&[c.load("m_steelseries_sensei_310",super::m_steelseries_sensei_310::init,"SENSEI310_SAVE_COMMAND")?])?);
}
Ok(U)
}
// steelseriesSensei310FirmwareQuery @ 113
fn v_steelseriesSensei310FirmwareQuery_18(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.new_(c.global("Uint8Array"),&[c.get(c.load("m_steelseries_sensei_310",super::m_steelseries_sensei_310::init,"SENSEI310_COMMAND")?,S("firmware"))?])?);
}
Ok(U)
}
// steelseriesSensei310DecodeFirmware @ 120
fn v_steelseriesSensei310DecodeFirmware_19(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_payload_20=Cell::new(U);
store(&v_payload_20,arg(args,0));
{
let v_bytes_21=Cell::new(U);
if c.truth(B(c.cmp(c.get(v_payload_20.get(),S("length"))?,c.load("m_steelseries_sensei_310",super::m_steelseries_sensei_310::init,"SENSEI310_FIRMWARE_RESPONSE_LENGTH")?)<0.0)){{

return Err(c.new_(c.load("m_steelseries_sensei_310",super::m_steelseries_sensei_310::init,"Sensei310ProtocolError")?,&[S("SteelSeries Sensei 310 firmware response is shorter than two bytes.")])?);
}}
store(&v_bytes_21,c.list(&[c.get(v_payload_20.get(),D(0.0))?,c.get(v_payload_20.get(),D(1.0))?]));
return Ok(c.obj(&[(S("bytes"),v_bytes_21.get()),
(S("display"),c.concat(&[S(""),c.get(v_bytes_21.get(),D(0.0))?,S("."),c.get(v_bytes_21.get(),D(1.0))?,S("")]))]));
}
Ok(U)
}
// encodeRgb @ 134
fn v_encodeRgb_22(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_r_23=Cell::new(U);
let v_g_24=Cell::new(U);
let v_b_25=Cell::new(U);
store(&v_r_23,arg(args,0));
store(&v_g_24,arg(args,1));
store(&v_b_25,arg(args,2));
{

{'v_loop_26: for elem in c.items(c.list(&[v_r_23.get(),v_g_24.get(),v_b_25.get()]))?{c.step()?;let v_channel_27=Cell::new(U);store(&v_channel_27,elem);'v_loop_26_next: {{

if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_channel_27.get()])?));if !c.truth(left){B(c.cmp(v_channel_27.get(),D(0.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_channel_27.get(),D(255.0))>0.0)}else{left}}){{

return Err(c.new_(c.load("m_steelseries_sensei_310",super::m_steelseries_sensei_310::init,"Sensei310ProtocolError")?,&[S("RGB channels must be integers 0–255.")])?);
}}
}}}}
return Ok(c.list(&[v_r_23.get(),v_g_24.get(),v_b_25.get()]));
}
Ok(U)
}
// steelseriesSensei310EncodeLedColor @ 149
fn v_steelseriesSensei310EncodeLedColor_28(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_led_29=Cell::new(U);
let v_r_30=Cell::new(U);
let v_g_31=Cell::new(U);
let v_b_32=Cell::new(U);
store(&v_led_29,arg(args,0));
store(&v_r_30,arg(args,1));
store(&v_g_31,arg(args,2));
store(&v_b_32,arg(args,3));
{
let v_red_33=Cell::new(U);
let v_green_34=Cell::new(U);
let v_blue_35=Cell::new(U);
let v_ledId_36=Cell::new(U);
let v_header_37=Cell::new(U);
let v_body_38=Cell::new(U);
let v_v_39=c.call(c.load("m_steelseries_sensei_310",super::m_steelseries_sensei_310::init,"encodeRgb")?,U,&[v_r_30.get(),v_g_31.get(),v_b_32.get()])?;store(&v_red_33,c.get(v_v_39,D(0.0))?);store(&v_green_34,c.get(v_v_39,D(1.0))?);store(&v_blue_35,c.get(v_v_39,D(2.0))?);
store(&v_ledId_36,c.get(c.load("m_steelseries_sensei_310",super::m_steelseries_sensei_310::init,"LED_ID")?,v_led_29.get())?);
if c.truth(B(c.eq(v_ledId_36.get(),U))){{

return Err(c.new_(c.load("m_steelseries_sensei_310",super::m_steelseries_sensei_310::init,"Sensei310ProtocolError")?,&[S("SteelSeries Sensei 310 LEDs are \"logo\" and \"wheel\" only.")])?);
}}
store(&v_header_37,c.method(c.new_(c.global("Array"),&[c.load("m_steelseries_sensei_310",super::m_steelseries_sensei_310::init,"RGBGRADIENT_HEADER_LENGTH")?])?,S("fill"),&[D(0.0)])?);
let _={let obj=v_header_37.get();let key=D(0.0);c.set(obj,key,v_ledId_36.get())?};
let _={let obj=v_header_37.get();let key=c.load("m_steelseries_sensei_310",super::m_steelseries_sensei_310::init,"RGBGRADIENT_DURATION_OFFSET")?;c.set(obj,key,D((c.int(c.load("m_steelseries_sensei_310",super::m_steelseries_sensei_310::init,"RGBGRADIENT_DEFAULT_DURATION_MS")?)&c.int(D(255.0)))as f64))?};
let _={let obj=v_header_37.get();let key=c.add(c.load("m_steelseries_sensei_310",super::m_steelseries_sensei_310::init,"RGBGRADIENT_DURATION_OFFSET")?,D(1.0));c.set(obj,key,D((c.int(D((c.int(c.load("m_steelseries_sensei_310",super::m_steelseries_sensei_310::init,"RGBGRADIENT_DEFAULT_DURATION_MS")?)>>(c.int(D(8.0))&31))as f64))&c.int(D(255.0)))as f64))?};
let _={let obj=v_header_37.get();let key=c.load("m_steelseries_sensei_310",super::m_steelseries_sensei_310::init,"RGBGRADIENT_REPEAT_OFFSET")?;c.set(obj,key,D(1.0))?};
let _={let obj=v_header_37.get();let key=c.load("m_steelseries_sensei_310",super::m_steelseries_sensei_310::init,"RGBGRADIENT_TRIGGERS_OFFSET")?;c.set(obj,key,D(0.0))?};
let _={let obj=v_header_37.get();let key=c.load("m_steelseries_sensei_310",super::m_steelseries_sensei_310::init,"RGBGRADIENT_COLOR_COUNT_OFFSET")?;c.set(obj,key,D(1.0))?};
store(&v_body_38,c.list(&[v_red_33.get(),v_green_34.get(),v_blue_35.get(),v_red_33.get(),v_green_34.get(),v_blue_35.get(),D(0.0)]));
return Ok(c.new_(c.global("Uint8Array"),&[c.list(&{let mut v_v_40=Vec::new();v_v_40.extend(c.items(c.get(c.load("m_steelseries_sensei_310",super::m_steelseries_sensei_310::init,"SENSEI310_COMMAND")?,S("ledColor"))?)?);v_v_40.extend(c.items(v_header_37.get())?);v_v_40.extend(c.items(v_body_38.get())?);v_v_40})])?);
}
Ok(U)
}
// steelseriesSensei310EncodeButtonsMapping @ 193
fn v_steelseriesSensei310EncodeButtonsMapping_41(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_mapping_42=Cell::new(U);
store(&v_mapping_42,arg(args,0));
{
let v_names_43=Cell::new(U);
let v_packet_44=Cell::new(U);
store(&v_names_43,c.method(c.global("Object"),S("keys"),&[c.load("m_steelseries_sensei_310",super::m_steelseries_sensei_310::init,"SENSEI310_BUTTONS")?])?);
store(&v_packet_44,c.method(c.new_(c.global("Array"),&[D(c.num(c.get(v_names_43.get(),S("length"))?)*c.num(c.load("m_steelseries_sensei_310",super::m_steelseries_sensei_310::init,"SENSEI310_BUTTON_FIELD_LENGTH")?))])?,S("fill"),&[D(0.0)])?);
{'v_loop_45: for elem in c.items(c.method(c.global("Object"),S("entries"),&[v_mapping_42.get()])?)?{c.step()?;let v_name_46=Cell::new(U);
let v_action_47=Cell::new(U);let v_v_48=elem;store(&v_name_46,c.get(v_v_48,D(0.0))?);store(&v_action_47,c.get(v_v_48,D(1.0))?);'v_loop_45_next: {{
let v_slot_49=Cell::new(U);
let v_offset_50=Cell::new(U);
store(&v_slot_49,c.get(c.load("m_steelseries_sensei_310",super::m_steelseries_sensei_310::init,"SENSEI310_BUTTONS")?,v_name_46.get())?);
if c.truth(B(!c.truth(v_slot_49.get()))){{

return Err(c.new_(c.load("m_steelseries_sensei_310",super::m_steelseries_sensei_310::init,"Sensei310ProtocolError")?,&[c.concat(&[S("Unknown SteelSeries Sensei 310 button \""),v_name_46.get(),S("\".")])])?);
}}
let v_v_51=v_slot_49.get();store(&v_offset_50,c.get(v_v_51,S("offset"))?);
'v_switch_52:{let disc=c.get(v_action_47.get(),S("type"))?;let start=if c.eq(disc,S("button")){0}else if c.eq(disc,S("disabled")){1}else if c.eq(disc,S("dpiSwitch")){2}else if c.eq(disc,S("scrollUp")){3}else if c.eq(disc,S("scrollDown")){4}else if c.eq(disc,S("keyboard")){5}else if c.eq(disc,S("multimedia")){6}else {7};if start<=0 {{
let v_target_53=Cell::new(U);
store(&v_target_53,c.get(c.load("m_steelseries_sensei_310",super::m_steelseries_sensei_310::init,"SENSEI310_BUTTONS")?,c.get(v_action_47.get(),S("target"))?)?);
if c.truth(B(!c.truth(v_target_53.get()))){{

return Err(c.new_(c.load("m_steelseries_sensei_310",super::m_steelseries_sensei_310::init,"Sensei310ProtocolError")?,&[c.concat(&[S("Unknown SteelSeries Sensei 310 button \""),c.get(v_action_47.get(),S("target"))?,S("\".")])])?);
}}
let _={let obj=v_packet_44.get();let key=v_offset_50.get();c.set(obj,key,c.get(v_target_53.get(),S("id"))?)?};
break 'v_switch_52;
}}
if start<=1 {{

let _={let obj=v_packet_44.get();let key=v_offset_50.get();c.set(obj,key,c.load("m_steelseries_sensei_310",super::m_steelseries_sensei_310::init,"SENSEI310_BUTTON_DISABLE")?)?};
break 'v_switch_52;
}}
if start<=2 {{

let _={let obj=v_packet_44.get();let key=v_offset_50.get();c.set(obj,key,c.load("m_steelseries_sensei_310",super::m_steelseries_sensei_310::init,"SENSEI310_BUTTON_DPI_SWITCH")?)?};
break 'v_switch_52;
}}
if start<=3 {{

let _={let obj=v_packet_44.get();let key=v_offset_50.get();c.set(obj,key,c.load("m_steelseries_sensei_310",super::m_steelseries_sensei_310::init,"SENSEI310_BUTTON_SCROLL_UP")?)?};
break 'v_switch_52;
}}
if start<=4 {{

let _={let obj=v_packet_44.get();let key=v_offset_50.get();c.set(obj,key,c.load("m_steelseries_sensei_310",super::m_steelseries_sensei_310::init,"SENSEI310_BUTTON_SCROLL_DOWN")?)?};
break 'v_switch_52;
}}
if start<=5 {{

if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[c.get(v_action_47.get(),S("code"))?])?));if !c.truth(left){B(c.cmp(c.get(v_action_47.get(),S("code"))?,D(0.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(c.get(v_action_47.get(),S("code"))?,D(255.0))>0.0)}else{left}}){{

return Err(c.new_(c.load("m_steelseries_sensei_310",super::m_steelseries_sensei_310::init,"Sensei310ProtocolError")?,&[S("Keyboard scan codes must be integers 0–255.")])?);
}}
let _={let obj=v_packet_44.get();let key=v_offset_50.get();c.set(obj,key,c.load("m_steelseries_sensei_310",super::m_steelseries_sensei_310::init,"SENSEI310_BUTTON_KEYBOARD")?)?};
let _={let obj=v_packet_44.get();let key=c.add(v_offset_50.get(),D(1.0));c.set(obj,key,c.get(v_action_47.get(),S("code"))?)?};
break 'v_switch_52;
}}
if start<=6 {{

if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[c.get(v_action_47.get(),S("code"))?])?));if !c.truth(left){B(c.cmp(c.get(v_action_47.get(),S("code"))?,D(0.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(c.get(v_action_47.get(),S("code"))?,D(255.0))>0.0)}else{left}}){{

return Err(c.new_(c.load("m_steelseries_sensei_310",super::m_steelseries_sensei_310::init,"Sensei310ProtocolError")?,&[S("Multimedia key codes must be integers 0–255.")])?);
}}
let _={let obj=v_packet_44.get();let key=v_offset_50.get();c.set(obj,key,c.load("m_steelseries_sensei_310",super::m_steelseries_sensei_310::init,"SENSEI310_BUTTON_MULTIMEDIA")?)?};
let _={let obj=v_packet_44.get();let key=c.add(v_offset_50.get(),D(1.0));c.set(obj,key,c.get(v_action_47.get(),S("code"))?)?};
break 'v_switch_52;
}}
if start<=7 {{

return Err(c.new_(c.load("m_steelseries_sensei_310",super::m_steelseries_sensei_310::init,"Sensei310ProtocolError")?,&[S("Unsupported SteelSeries Sensei 310 button action.")])?);
}}}
}}}}
return Ok(c.new_(c.global("Uint8Array"),&[c.list(&{let mut v_v_54=Vec::new();v_v_54.extend(c.items(c.get(c.load("m_steelseries_sensei_310",super::m_steelseries_sensei_310::init,"SENSEI310_COMMAND")?,S("buttonsMapping"))?)?);v_v_54.extend(c.items(v_packet_44.get())?);v_v_54})])?);
}
Ok(U)
}
