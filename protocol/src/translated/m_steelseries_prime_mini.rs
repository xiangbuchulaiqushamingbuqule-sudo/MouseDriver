// Native Rust port of @openmouse/protocol 0.92.0. AGPL-3.0-or-later. See tools/translate.mjs.
// steelseries/prime-mini.js
use crate::*;
pub(super) fn init(c:&Ctx)->R{
let this=U;
c.define("m_steelseries_prime_mini","steelseriesPrimeMiniDpiOptions",c.func(v_steelseriesPrimeMiniDpiOptions_1,false,None,&[]));
c.define("m_steelseries_prime_mini","encodeDpiFactor",c.func(v_encodeDpiFactor_5,false,None,&[]));
c.define("m_steelseries_prime_mini","steelseriesPrimeMiniEncodeDpiPresets",c.func(v_steelseriesPrimeMiniEncodeDpiPresets_8,false,None,&[]));
c.define("m_steelseries_prime_mini","steelseriesPrimeMiniEncodePollingRate",c.func(v_steelseriesPrimeMiniEncodePollingRate_12,false,None,&[]));
c.define("m_steelseries_prime_mini","steelseriesPrimeMiniSaveCommand",c.func(v_steelseriesPrimeMiniSaveCommand_16,false,None,&[]));
c.define("m_steelseries_prime_mini","steelseriesPrimeMiniFirmwareQuery",c.func(v_steelseriesPrimeMiniFirmwareQuery_17,false,None,&[]));
c.define("m_steelseries_prime_mini","steelseriesPrimeMiniDecodeFirmware",c.func(v_steelseriesPrimeMiniDecodeFirmware_18,false,None,&[]));
c.define("m_steelseries_prime_mini","encodeRgb",c.func(v_encodeRgb_23,false,None,&[]));
c.define("m_steelseries_prime_mini","steelseriesPrimeMiniEncodeZoneColor",c.func(v_steelseriesPrimeMiniEncodeZoneColor_29,false,None,&[]));
c.define("m_steelseries_prime_mini","steelseriesPrimeMiniEncodeLedBrightness",c.func(v_steelseriesPrimeMiniEncodeLedBrightness_34,false,None,&[]));
c.define("m_steelseries_prime_mini","steelseriesPrimeMiniEncodeDefaultLighting",c.func(v_steelseriesPrimeMiniEncodeDefaultLighting_37,false,None,&[]));
c.define("m_steelseries_prime_mini","steelseriesPrimeMiniResetLightingCommand",c.func(v_steelseriesPrimeMiniResetLightingCommand_41,false,None,&[]));
c.define("m_steelseries_prime_mini","encodeKeyCode",c.func(v_encodeKeyCode_42,false,None,&[]));
c.define("m_steelseries_prime_mini","steelseriesPrimeMiniEncodeButtonsMapping",c.func(v_steelseriesPrimeMiniEncodeButtonsMapping_45,false,None,&[]));
c.define("m_steelseries_prime_mini","PRIME_MINI_REPORT_ID",D(0.0));
c.define("m_steelseries_prime_mini","PRIME_MINI_COMMAND",c.obj(&[(S("dpiPresets"),c.list(&[D(45.0)])),
(S("pollingRate"),c.list(&[D(43.0)])),
(S("buttonsMapping"),c.list(&[D(42.0)])),
(S("ledBrightness"),c.list(&[D(35.0)])),
(S("defaultLighting"),c.list(&[D(39.0)])),
(S("zoneColor"),c.list(&[D(33.0)])),
(S("resetLighting"),c.list(&[D(34.0)])),
(S("firmware"),c.list(&[D(144.0),D(0.0)]))]));
c.define("m_steelseries_prime_mini","PRIME_MINI_POLLING_QUERY",c.list(&[D(171.0)]));
c.define("m_steelseries_prime_mini","PRIME_MINI_SAVE_COMMAND",c.list(&[D(17.0)]));
c.define("m_steelseries_prime_mini","PRIME_MINI_POLLING_RATES",c.list(&[D(125.0),D(250.0),D(500.0),D(1000.0)]));
c.define("m_steelseries_prime_mini","POLLING_RATE_TO_BYTE",c.new_(c.global("Map"),&[c.list(&[c.list(&[D(1000.0),D(1.0)]),c.list(&[D(500.0),D(2.0)]),c.list(&[D(250.0),D(3.0)]),c.list(&[D(125.0),D(4.0)])])])?);
c.define("m_steelseries_prime_mini","PRIME_MINI_DPI_MIN",D(50.0));
c.define("m_steelseries_prime_mini","PRIME_MINI_DPI_MAX",D(18000.0));
c.define("m_steelseries_prime_mini","PRIME_MINI_DPI_STEP",D(50.0));
c.define("m_steelseries_prime_mini","PRIME_MINI_MAX_DPI_PRESETS",D(5.0));
c.define("m_steelseries_prime_mini","PRIME_MINI_FIRMWARE_RESPONSE_LENGTH",D(15.0));
c.define("m_steelseries_prime_mini","PRIME_MINI_DEFAULT_DPI_PRESETS",c.list(&[D(400.0),D(800.0),D(1200.0),D(2400.0),D(3200.0)]));
c.define("m_steelseries_prime_mini","PRIME_MINI_DEFAULT_POLLING_RATE",D(1000.0));
c.define("m_steelseries_prime_mini","PrimeMiniProtocolError",{let class=c.class("PrimeMiniProtocolError",c.global("Error"),U,U,&[]);class});
c.define("m_steelseries_prime_mini","PRIME_MINI_DEFAULT_LIGHTING",c.obj(&[(S("off"),D(0.0)),
(S("rainbow"),D(1.0))]));
c.define("m_steelseries_prime_mini","PRIME_MINI_BUTTONS",c.literal("{\"button1\":{\"id\":1,\"offset\":0},\"button2\":{\"id\":2,\"offset\":5},\"button3\":{\"id\":3,\"offset\":10},\"button4\":{\"id\":4,\"offset\":15},\"button5\":{\"id\":5,\"offset\":20},\"button6\":{\"id\":6,\"offset\":25},\"scrollUp\":{\"id\":49,\"offset\":30},\"scrollDown\":{\"id\":50,\"offset\":35}}")?);
c.define("m_steelseries_prime_mini","BUTTON_FIELD_LENGTH",D(5.0));
c.define("m_steelseries_prime_mini","BUTTON_DISABLE",D(0.0));
c.define("m_steelseries_prime_mini","BUTTON_DPI_SWITCH",D(48.0));
c.define("m_steelseries_prime_mini","BUTTON_KEYBOARD",D(81.0));
c.define("m_steelseries_prime_mini","BUTTON_MULTIMEDIA",D(97.0));
c.define("m_steelseries_prime_mini","PRIME_MINI_DEFAULT_BUTTONS",c.literal("{\"button1\":{\"type\":\"button\",\"target\":\"button1\"},\"button2\":{\"type\":\"button\",\"target\":\"button2\"},\"button3\":{\"type\":\"button\",\"target\":\"button3\"},\"button4\":{\"type\":\"button\",\"target\":\"button4\"},\"button5\":{\"type\":\"button\",\"target\":\"button5\"},\"button6\":{\"type\":\"dpiSwitch\"},\"scrollUp\":{\"type\":\"button\",\"target\":\"scrollUp\"},\"scrollDown\":{\"type\":\"button\",\"target\":\"scrollDown\"}}")?);
Ok(U)
}
// steelseriesPrimeMiniDpiOptions @ 86
fn v_steelseriesPrimeMiniDpiOptions_1(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_options_2=Cell::new(U);
store(&v_options_2,c.list(&[]));
{let v_dpi_4=Cell::new(U);store(&v_dpi_4,c.load("m_steelseries_prime_mini",super::m_steelseries_prime_mini::init,"PRIME_MINI_DPI_MIN")?);'v_loop_3: while c.truth(B(c.cmp(v_dpi_4.get(),c.load("m_steelseries_prime_mini",super::m_steelseries_prime_mini::init,"PRIME_MINI_DPI_MAX")?)<=0.0)){c.step()?;'v_loop_3_next: {{

let _=c.method(v_options_2.get(),S("push"),&[v_dpi_4.get()])?;
}}let _={let old=v_dpi_4.get();let new=c.add(old,c.load("m_steelseries_prime_mini",super::m_steelseries_prime_mini::init,"PRIME_MINI_DPI_STEP")?);store(&v_dpi_4,new);new};}}
return Ok(v_options_2.get());
}
Ok(U)
}
// encodeDpiFactor @ 93
fn v_encodeDpiFactor_5(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_dpi_6=Cell::new(U);
store(&v_dpi_6,arg(args,0));
{
let v_factor_7=Cell::new(U);
if c.truth({let left={let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_dpi_6.get()])?));if !c.truth(left){B(c.cmp(v_dpi_6.get(),c.load("m_steelseries_prime_mini",super::m_steelseries_prime_mini::init,"PRIME_MINI_DPI_MIN")?)<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_dpi_6.get(),c.load("m_steelseries_prime_mini",super::m_steelseries_prime_mini::init,"PRIME_MINI_DPI_MAX")?)>0.0)}else{left}};if !c.truth(left){B(!c.eq(D(c.num(D(c.num(v_dpi_6.get())-c.num(c.load("m_steelseries_prime_mini",super::m_steelseries_prime_mini::init,"PRIME_MINI_DPI_MIN")?)))%c.num(c.load("m_steelseries_prime_mini",super::m_steelseries_prime_mini::init,"PRIME_MINI_DPI_STEP")?)),D(0.0)))}else{left}}){{

return Err(c.new_(c.load("m_steelseries_prime_mini",super::m_steelseries_prime_mini::init,"PrimeMiniProtocolError")?,&[c.concat(&[S("SteelSeries Prime Mini DPI must be "),c.load("m_steelseries_prime_mini",super::m_steelseries_prime_mini::init,"PRIME_MINI_DPI_MIN")?,S("–"),c.method(c.load("m_steelseries_prime_mini",super::m_steelseries_prime_mini::init,"PRIME_MINI_DPI_MAX")?,S("toLocaleString"),&[S("en-US")])?,S(" in "),c.load("m_steelseries_prime_mini",super::m_steelseries_prime_mini::init,"PRIME_MINI_DPI_STEP")?,S(" DPI steps.")])])?);
}}
store(&v_factor_7,D(c.num(v_dpi_6.get())/c.num(c.load("m_steelseries_prime_mini",super::m_steelseries_prime_mini::init,"PRIME_MINI_DPI_STEP")?)));
return Ok(c.list(&[D((c.int(v_factor_7.get())&c.int(D(255.0)))as f64),D((c.int(D((c.int(v_factor_7.get())>>(c.int(D(8.0))&31))as f64))&c.int(D(255.0)))as f64)]));
}
Ok(U)
}
// steelseriesPrimeMiniEncodeDpiPresets @ 108
fn v_steelseriesPrimeMiniEncodeDpiPresets_8(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_presets_9=Cell::new(U);
let v_selectedIndex_10=Cell::new(U);
store(&v_presets_9,arg(args,0));
store(&v_selectedIndex_10,arg(args,1));
{

if c.truth(B(!c.eq(c.get(v_presets_9.get(),S("length"))?,c.load("m_steelseries_prime_mini",super::m_steelseries_prime_mini::init,"PRIME_MINI_MAX_DPI_PRESETS")?))){{

return Err(c.new_(c.load("m_steelseries_prime_mini",super::m_steelseries_prime_mini::init,"PrimeMiniProtocolError")?,&[c.concat(&[S("SteelSeries Prime Mini requires exactly "),c.load("m_steelseries_prime_mini",super::m_steelseries_prime_mini::init,"PRIME_MINI_MAX_DPI_PRESETS")?,S(" DPI presets.")])])?);
}}
if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_selectedIndex_10.get()])?));if !c.truth(left){B(c.cmp(v_selectedIndex_10.get(),D(0.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_selectedIndex_10.get(),c.get(v_presets_9.get(),S("length"))?)>=0.0)}else{left}}){{

return Err(c.new_(c.load("m_steelseries_prime_mini",super::m_steelseries_prime_mini::init,"PrimeMiniProtocolError")?,&[c.concat(&[S("Selected DPI preset must be an index into the "),c.get(v_presets_9.get(),S("length"))?,S(" presets being written.")])])?);
}}
return Ok(c.new_(c.global("Uint8Array"),&[c.list(&{let mut v_v_11=Vec::new();v_v_11.extend(c.items(c.get(c.load("m_steelseries_prime_mini",super::m_steelseries_prime_mini::init,"PRIME_MINI_COMMAND")?,S("dpiPresets"))?)?);v_v_11.push(c.get(v_presets_9.get(),S("length"))?);v_v_11.push(v_selectedIndex_10.get());v_v_11.extend(c.items(c.method(v_presets_9.get(),S("flatMap"),&[c.load("m_steelseries_prime_mini",super::m_steelseries_prime_mini::init,"encodeDpiFactor")?])?)?);v_v_11})])?);
}
Ok(U)
}
// steelseriesPrimeMiniEncodePollingRate @ 123
fn v_steelseriesPrimeMiniEncodePollingRate_12(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_pollingRateHz_13=Cell::new(U);
store(&v_pollingRateHz_13,arg(args,0));
{
let v_byte_14=Cell::new(U);
store(&v_byte_14,c.method(c.load("m_steelseries_prime_mini",super::m_steelseries_prime_mini::init,"POLLING_RATE_TO_BYTE")?,S("get"),&[v_pollingRateHz_13.get()])?);
if c.truth(B(c.eq(v_byte_14.get(),U))){{

return Err(c.new_(c.load("m_steelseries_prime_mini",super::m_steelseries_prime_mini::init,"PrimeMiniProtocolError")?,&[S("SteelSeries Prime Mini supports 125, 250, 500, or 1000 Hz polling.")])?);
}}
return Ok(c.new_(c.global("Uint8Array"),&[c.list(&{let mut v_v_15=Vec::new();v_v_15.extend(c.items(c.get(c.load("m_steelseries_prime_mini",super::m_steelseries_prime_mini::init,"PRIME_MINI_COMMAND")?,S("pollingRate"))?)?);v_v_15.push(v_byte_14.get());v_v_15})])?);
}
Ok(U)
}
// steelseriesPrimeMiniSaveCommand @ 131
fn v_steelseriesPrimeMiniSaveCommand_16(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.new_(c.global("Uint8Array"),&[c.load("m_steelseries_prime_mini",super::m_steelseries_prime_mini::init,"PRIME_MINI_SAVE_COMMAND")?])?);
}
Ok(U)
}
// steelseriesPrimeMiniFirmwareQuery @ 135
fn v_steelseriesPrimeMiniFirmwareQuery_17(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.new_(c.global("Uint8Array"),&[c.get(c.load("m_steelseries_prime_mini",super::m_steelseries_prime_mini::init,"PRIME_MINI_COMMAND")?,S("firmware"))?])?);
}
Ok(U)
}
// steelseriesPrimeMiniDecodeFirmware @ 144
fn v_steelseriesPrimeMiniDecodeFirmware_18(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_payload_19=Cell::new(U);
store(&v_payload_19,arg(args,0));
{
let v_bytes_20=Cell::new(U);
let v_nul_21=Cell::new(U);
let v_text_22=Cell::new(U);
if c.truth(B(c.cmp(c.get(v_payload_19.get(),S("length"))?,c.load("m_steelseries_prime_mini",super::m_steelseries_prime_mini::init,"PRIME_MINI_FIRMWARE_RESPONSE_LENGTH")?)<0.0)){{

return Err(c.new_(c.load("m_steelseries_prime_mini",super::m_steelseries_prime_mini::init,"PrimeMiniProtocolError")?,&[S("SteelSeries Prime Mini firmware response is shorter than 15 bytes.")])?);
}}
store(&v_bytes_20,c.method(v_payload_19.get(),S("slice"),&[D(0.0),c.load("m_steelseries_prime_mini",super::m_steelseries_prime_mini::init,"PRIME_MINI_FIRMWARE_RESPONSE_LENGTH")?])?);
store(&v_nul_21,c.method(v_bytes_20.get(),S("indexOf"),&[D(0.0)])?);
store(&v_text_22,c.method(c.new_(c.global("TextDecoder"),&[S("ascii")])?,S("decode"),&[{if c.truth(B(c.eq(v_nul_21.get(),D(-c.num(D(1.0)))))){v_bytes_20.get()}else{c.method(v_bytes_20.get(),S("slice"),&[D(0.0),v_nul_21.get()])?}}])?);
return Ok(v_text_22.get());
}
Ok(U)
}
// encodeRgb @ 153
fn v_encodeRgb_23(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_r_24=Cell::new(U);
let v_g_25=Cell::new(U);
let v_b_26=Cell::new(U);
store(&v_r_24,arg(args,0));
store(&v_g_25,arg(args,1));
store(&v_b_26,arg(args,2));
{

{'v_loop_27: for elem in c.items(c.list(&[v_r_24.get(),v_g_25.get(),v_b_26.get()]))?{c.step()?;let v_channel_28=Cell::new(U);store(&v_channel_28,elem);'v_loop_27_next: {{

if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_channel_28.get()])?));if !c.truth(left){B(c.cmp(v_channel_28.get(),D(0.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_channel_28.get(),D(255.0))>0.0)}else{left}}){{

return Err(c.new_(c.load("m_steelseries_prime_mini",super::m_steelseries_prime_mini::init,"PrimeMiniProtocolError")?,&[S("RGB channels must be integers 0–255.")])?);
}}
}}}}
return Ok(c.list(&[v_r_24.get(),v_g_25.get(),v_b_26.get()]));
}
Ok(U)
}
// steelseriesPrimeMiniEncodeZoneColor @ 162
fn v_steelseriesPrimeMiniEncodeZoneColor_29(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_r_30=Cell::new(U);
let v_g_31=Cell::new(U);
let v_b_32=Cell::new(U);
store(&v_r_30,arg(args,0));
store(&v_g_31,arg(args,1));
store(&v_b_32,arg(args,2));
{

return Ok(c.new_(c.global("Uint8Array"),&[c.list(&{let mut v_v_33=Vec::new();v_v_33.extend(c.items(c.get(c.load("m_steelseries_prime_mini",super::m_steelseries_prime_mini::init,"PRIME_MINI_COMMAND")?,S("zoneColor"))?)?);v_v_33.push(D(0.0));v_v_33.extend(c.items(c.call(c.load("m_steelseries_prime_mini",super::m_steelseries_prime_mini::init,"encodeRgb")?,U,&[v_r_30.get(),v_g_31.get(),v_b_32.get()])?)?);v_v_33})])?);
}
Ok(U)
}
// steelseriesPrimeMiniEncodeLedBrightness @ 166
fn v_steelseriesPrimeMiniEncodeLedBrightness_34(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_percent_35=Cell::new(U);
store(&v_percent_35,arg(args,0));
{

if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_percent_35.get()])?));if !c.truth(left){B(c.cmp(v_percent_35.get(),D(0.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_percent_35.get(),D(100.0))>0.0)}else{left}}){{

return Err(c.new_(c.load("m_steelseries_prime_mini",super::m_steelseries_prime_mini::init,"PrimeMiniProtocolError")?,&[S("SteelSeries Prime Mini LED brightness must be an integer 0–100.")])?);
}}
return Ok(c.new_(c.global("Uint8Array"),&[c.list(&{let mut v_v_36=Vec::new();v_v_36.extend(c.items(c.get(c.load("m_steelseries_prime_mini",super::m_steelseries_prime_mini::init,"PRIME_MINI_COMMAND")?,S("ledBrightness"))?)?);v_v_36.push(v_percent_35.get());v_v_36})])?);
}
Ok(U)
}
// steelseriesPrimeMiniEncodeDefaultLighting @ 177
fn v_steelseriesPrimeMiniEncodeDefaultLighting_37(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_mode_38=Cell::new(U);
store(&v_mode_38,arg(args,0));
{
let v_byte_39=Cell::new(U);
store(&v_byte_39,c.get(c.load("m_steelseries_prime_mini",super::m_steelseries_prime_mini::init,"PRIME_MINI_DEFAULT_LIGHTING")?,v_mode_38.get())?);
if c.truth(B(c.eq(v_byte_39.get(),U))){{

return Err(c.new_(c.load("m_steelseries_prime_mini",super::m_steelseries_prime_mini::init,"PrimeMiniProtocolError")?,&[c.concat(&[S("SteelSeries Prime Mini default lighting must be one of: "),c.method(c.method(c.global("Object"),S("keys"),&[c.load("m_steelseries_prime_mini",super::m_steelseries_prime_mini::init,"PRIME_MINI_DEFAULT_LIGHTING")?])?,S("join"),&[S(", ")])?,S(".")])])?);
}}
return Ok(c.new_(c.global("Uint8Array"),&[c.list(&{let mut v_v_40=Vec::new();v_v_40.extend(c.items(c.get(c.load("m_steelseries_prime_mini",super::m_steelseries_prime_mini::init,"PRIME_MINI_COMMAND")?,S("defaultLighting"))?)?);v_v_40.push(v_byte_39.get());v_v_40})])?);
}
Ok(U)
}
// steelseriesPrimeMiniResetLightingCommand @ 185
fn v_steelseriesPrimeMiniResetLightingCommand_41(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.new_(c.global("Uint8Array"),&[c.get(c.load("m_steelseries_prime_mini",super::m_steelseries_prime_mini::init,"PRIME_MINI_COMMAND")?,S("resetLighting"))?])?);
}
Ok(U)
}
// encodeKeyCode @ 216
fn v_encodeKeyCode_42(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_code_43=Cell::new(U);
let v_kind_44=Cell::new(U);
store(&v_code_43,arg(args,0));
store(&v_kind_44,arg(args,1));
{

if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_code_43.get()])?));if !c.truth(left){B(c.cmp(v_code_43.get(),D(0.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_code_43.get(),D(255.0))>0.0)}else{left}}){{

return Err(c.new_(c.load("m_steelseries_prime_mini",super::m_steelseries_prime_mini::init,"PrimeMiniProtocolError")?,&[c.concat(&[S(""),v_kind_44.get(),S(" codes must be integers 0–255.")])])?);
}}
return Ok(v_code_43.get());
}
Ok(U)
}
// steelseriesPrimeMiniEncodeButtonsMapping @ 229
fn v_steelseriesPrimeMiniEncodeButtonsMapping_45(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_mapping_46=Cell::new(U);
store(&v_mapping_46,arg(args,0));
{
let v_names_47=Cell::new(U);
let v_packet_48=Cell::new(U);
{'v_loop_49: for elem in c.items(c.method(c.global("Object"),S("keys"),&[v_mapping_46.get()])?)?{c.step()?;let v_name_50=Cell::new(U);store(&v_name_50,elem);'v_loop_49_next: {{

if c.truth(B(!c.truth(c.method(c.global("Object"),S("hasOwn"),&[c.load("m_steelseries_prime_mini",super::m_steelseries_prime_mini::init,"PRIME_MINI_BUTTONS")?,v_name_50.get()])?))){{

return Err(c.new_(c.load("m_steelseries_prime_mini",super::m_steelseries_prime_mini::init,"PrimeMiniProtocolError")?,&[c.concat(&[S("Unknown SteelSeries Prime Mini button \""),v_name_50.get(),S("\".")])])?);
}}
}}}}
store(&v_names_47,c.method(c.global("Object"),S("keys"),&[c.load("m_steelseries_prime_mini",super::m_steelseries_prime_mini::init,"PRIME_MINI_BUTTONS")?])?);
store(&v_packet_48,c.method(c.new_(c.global("Array"),&[D(c.num(c.get(v_names_47.get(),S("length"))?)*c.num(c.load("m_steelseries_prime_mini",super::m_steelseries_prime_mini::init,"BUTTON_FIELD_LENGTH")?))])?,S("fill"),&[D(0.0)])?);
{'v_loop_51: for elem in c.items(v_names_47.get())?{c.step()?;let v_name_52=Cell::new(U);store(&v_name_52,elem);'v_loop_51_next: {{
let v_action_53=Cell::new(U);
let v_offset_54=Cell::new(U);
store(&v_action_53,{let left=c.get(v_mapping_46.get(),v_name_52.get())?;if left.nil(){c.get(c.load("m_steelseries_prime_mini",super::m_steelseries_prime_mini::init,"PRIME_MINI_DEFAULT_BUTTONS")?,v_name_52.get())?}else{left}});
let v_v_55=c.get(c.load("m_steelseries_prime_mini",super::m_steelseries_prime_mini::init,"PRIME_MINI_BUTTONS")?,v_name_52.get())?;store(&v_offset_54,c.get(v_v_55,S("offset"))?);
'v_switch_56:{let disc=c.get(v_action_53.get(),S("type"))?;let start=if c.eq(disc,S("button")){0}else if c.eq(disc,S("disabled")){1}else if c.eq(disc,S("dpiSwitch")){2}else if c.eq(disc,S("keyboard")){3}else if c.eq(disc,S("multimedia")){4}else {5};if start<=0 {{

if c.truth(B(!c.truth(c.method(c.global("Object"),S("hasOwn"),&[c.load("m_steelseries_prime_mini",super::m_steelseries_prime_mini::init,"PRIME_MINI_BUTTONS")?,c.get(v_action_53.get(),S("target"))?])?))){{

return Err(c.new_(c.load("m_steelseries_prime_mini",super::m_steelseries_prime_mini::init,"PrimeMiniProtocolError")?,&[c.concat(&[S("Unknown SteelSeries Prime Mini button \""),c.get(v_action_53.get(),S("target"))?,S("\".")])])?);
}}
let _={let obj=v_packet_48.get();let key=v_offset_54.get();c.set(obj,key,c.get(c.get(c.load("m_steelseries_prime_mini",super::m_steelseries_prime_mini::init,"PRIME_MINI_BUTTONS")?,c.get(v_action_53.get(),S("target"))?)?,S("id"))?)?};
break 'v_switch_56;
}}
if start<=1 {{

let _={let obj=v_packet_48.get();let key=v_offset_54.get();c.set(obj,key,c.load("m_steelseries_prime_mini",super::m_steelseries_prime_mini::init,"BUTTON_DISABLE")?)?};
break 'v_switch_56;
}}
if start<=2 {{

let _={let obj=v_packet_48.get();let key=v_offset_54.get();c.set(obj,key,c.load("m_steelseries_prime_mini",super::m_steelseries_prime_mini::init,"BUTTON_DPI_SWITCH")?)?};
break 'v_switch_56;
}}
if start<=3 {{

let _={let obj=v_packet_48.get();let key=v_offset_54.get();c.set(obj,key,c.load("m_steelseries_prime_mini",super::m_steelseries_prime_mini::init,"BUTTON_KEYBOARD")?)?};
let _={let obj=v_packet_48.get();let key=c.add(v_offset_54.get(),D(1.0));c.set(obj,key,c.call(c.load("m_steelseries_prime_mini",super::m_steelseries_prime_mini::init,"encodeKeyCode")?,U,&[c.get(v_action_53.get(),S("code"))?,S("Keyboard scan")])?)?};
break 'v_switch_56;
}}
if start<=4 {{

let _={let obj=v_packet_48.get();let key=v_offset_54.get();c.set(obj,key,c.load("m_steelseries_prime_mini",super::m_steelseries_prime_mini::init,"BUTTON_MULTIMEDIA")?)?};
let _={let obj=v_packet_48.get();let key=c.add(v_offset_54.get(),D(1.0));c.set(obj,key,c.call(c.load("m_steelseries_prime_mini",super::m_steelseries_prime_mini::init,"encodeKeyCode")?,U,&[c.get(v_action_53.get(),S("code"))?,S("Multimedia key")])?)?};
break 'v_switch_56;
}}
if start<=5 {{

return Err(c.new_(c.load("m_steelseries_prime_mini",super::m_steelseries_prime_mini::init,"PrimeMiniProtocolError")?,&[S("Unsupported SteelSeries Prime Mini button action.")])?);
}}}
}}}}
return Ok(c.new_(c.global("Uint8Array"),&[c.list(&{let mut v_v_57=Vec::new();v_v_57.extend(c.items(c.get(c.load("m_steelseries_prime_mini",super::m_steelseries_prime_mini::init,"PRIME_MINI_COMMAND")?,S("buttonsMapping"))?)?);v_v_57.extend(c.items(v_packet_48.get())?);v_v_57})])?);
}
Ok(U)
}
