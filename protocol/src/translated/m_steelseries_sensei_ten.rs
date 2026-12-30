// Native Rust port of @openmouse/protocol 0.92.0. AGPL-3.0-or-later. See tools/translate.mjs.
// steelseries/sensei-ten.js
use crate::*;
pub(super) fn init(c:&Ctx)->R{
let this=U;
c.define("m_steelseries_sensei_ten","steelseriesSenseiTenDpiOptions",c.func(v_steelseriesSenseiTenDpiOptions_1,false,None,&[]));
c.define("m_steelseries_sensei_ten","dpiToWord",c.func(v_dpiToWord_5,false,None,&[]));
c.define("m_steelseries_sensei_ten","steelseriesSenseiTenEncodeDpiPresets",c.func(v_steelseriesSenseiTenEncodeDpiPresets_7,false,None,&[]));
c.define("m_steelseries_sensei_ten","steelseriesSenseiTenEncodePollingRate",c.func(v_steelseriesSenseiTenEncodePollingRate_16,false,None,&[]));
c.define("m_steelseries_sensei_ten","validateColorChannel",c.func(v_validateColorChannel_20,false,None,&[]));
c.define("m_steelseries_sensei_ten","steelseriesSenseiTenEncodeLedColor",c.func(v_steelseriesSenseiTenEncodeLedColor_22,false,None,&[]));
c.define("m_steelseries_sensei_ten","steelseriesSenseiTenSaveCommand",c.func(v_steelseriesSenseiTenSaveCommand_37,false,None,&[]));
c.define("m_steelseries_sensei_ten","steelseriesSenseiTenFirmwareQuery",c.func(v_steelseriesSenseiTenFirmwareQuery_38,false,None,&[]));
c.define("m_steelseries_sensei_ten","steelseriesSenseiTenDecodeFirmware",c.func(v_steelseriesSenseiTenDecodeFirmware_39,false,None,&[]));
c.define("m_steelseries_sensei_ten","steelseriesSenseiTenEncodeButtonsMapping",c.func(v_steelseriesSenseiTenEncodeButtonsMapping_42,false,None,&[]));
c.define("m_steelseries_sensei_ten","SENSEI_TEN_REPORT_ID",D(0.0));
c.define("m_steelseries_sensei_ten","SENSEI_TEN_COMMAND",c.obj(&[(S("buttonsMapping"),c.list(&[D(49.0),D(0.0)])),
(S("pollingRate"),c.list(&[D(84.0),D(0.0)])),
(S("sensitivity"),c.list(&[D(85.0),D(0.0)])),
(S("logoColor"),c.list(&[D(91.0),D(0.0)])),
(S("wheelColor"),c.list(&[D(91.0),D(0.0)])),
(S("save"),c.list(&[D(89.0),D(0.0)])),
(S("firmware"),c.list(&[D(144.0),D(0.0)]))]));
c.define("m_steelseries_sensei_ten","SENSEI_TEN_POLLING_RATES",c.list(&[D(125.0),D(250.0),D(500.0),D(1000.0)]));
c.define("m_steelseries_sensei_ten","POLLING_RATE_TO_BYTE",c.new_(c.global("Map"),&[c.list(&[c.list(&[D(1000.0),D(1.0)]),c.list(&[D(500.0),D(2.0)]),c.list(&[D(250.0),D(3.0)]),c.list(&[D(125.0),D(4.0)])])])?);
c.define("m_steelseries_sensei_ten","SENSEI_TEN_DPI_MIN",D(50.0));
c.define("m_steelseries_sensei_ten","SENSEI_TEN_DPI_MAX",D(18000.0));
c.define("m_steelseries_sensei_ten","SENSEI_TEN_DPI_STEP",D(50.0));
c.define("m_steelseries_sensei_ten","SENSEI_TEN_MAX_DPI_PRESETS",D(5.0));
c.define("m_steelseries_sensei_ten","SENSEI_TEN_FIRMWARE_RESPONSE_LENGTH",D(2.0));
c.define("m_steelseries_sensei_ten","SenseiTenProtocolError",{let class=c.class("SenseiTenProtocolError",c.global("Error"),U,U,&[]);class});
c.define("m_steelseries_sensei_ten","LED_ID",c.obj(&[(S("logo"),D(0.0)),
(S("wheel"),D(1.0))]));
c.define("m_steelseries_sensei_ten","RGBGRADIENT_HEADER_LENGTH",D(26.0));
c.define("m_steelseries_sensei_ten","RGBGRADIENT_DURATION_OFFSET",D(1.0));
c.define("m_steelseries_sensei_ten","RGBGRADIENT_REPEAT_OFFSET",D(17.0));
c.define("m_steelseries_sensei_ten","RGBGRADIENT_TRIGGERS_OFFSET",D(21.0));
c.define("m_steelseries_sensei_ten","RGBGRADIENT_COLOR_COUNT_OFFSET",D(25.0));
c.define("m_steelseries_sensei_ten","RGBGRADIENT_MAX_STOPS",D(14.0));
c.define("m_steelseries_sensei_ten","SENSEI_TEN_BUTTONS",c.literal("{\"button1\":{\"id\":1,\"offset\":0},\"button2\":{\"id\":2,\"offset\":5},\"button3\":{\"id\":3,\"offset\":10},\"button4\":{\"id\":4,\"offset\":15},\"button5\":{\"id\":5,\"offset\":20},\"button6\":{\"id\":6,\"offset\":25},\"button7\":{\"id\":7,\"offset\":30},\"button8\":{\"id\":8,\"offset\":35}}")?);
c.define("m_steelseries_sensei_ten","SENSEI_TEN_BUTTON_FIELD_LENGTH",D(5.0));
c.define("m_steelseries_sensei_ten","SENSEI_TEN_BUTTON_DISABLE",D(0.0));
c.define("m_steelseries_sensei_ten","SENSEI_TEN_BUTTON_DPI_SWITCH",D(48.0));
c.define("m_steelseries_sensei_ten","SENSEI_TEN_BUTTON_SCROLL_UP",D(49.0));
c.define("m_steelseries_sensei_ten","SENSEI_TEN_BUTTON_SCROLL_DOWN",D(50.0));
c.define("m_steelseries_sensei_ten","SENSEI_TEN_BUTTON_KEYBOARD",D(81.0));
c.define("m_steelseries_sensei_ten","SENSEI_TEN_BUTTON_MULTIMEDIA",D(97.0));
c.define("m_steelseries_sensei_ten","SENSEI_TEN_DEFAULT_BUTTONS_MAPPING",c.literal("{\"button1\":{\"type\":\"button\",\"target\":\"button1\"},\"button2\":{\"type\":\"button\",\"target\":\"button2\"},\"button3\":{\"type\":\"button\",\"target\":\"button3\"},\"button4\":{\"type\":\"button\",\"target\":\"button4\"},\"button5\":{\"type\":\"button\",\"target\":\"button5\"},\"button6\":{\"type\":\"keyboard\",\"code\":78},\"button7\":{\"type\":\"keyboard\",\"code\":75},\"button8\":{\"type\":\"dpiSwitch\"}}")?);
Ok(U)
}
// steelseriesSenseiTenDpiOptions @ 164
fn v_steelseriesSenseiTenDpiOptions_1(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_options_2=Cell::new(U);
store(&v_options_2,c.list(&[]));
{let v_dpi_4=Cell::new(U);store(&v_dpi_4,c.load("m_steelseries_sensei_ten",super::m_steelseries_sensei_ten::init,"SENSEI_TEN_DPI_MIN")?);'v_loop_3: while c.truth(B(c.cmp(v_dpi_4.get(),c.load("m_steelseries_sensei_ten",super::m_steelseries_sensei_ten::init,"SENSEI_TEN_DPI_MAX")?)<=0.0)){c.step()?;'v_loop_3_next: {{

let _=c.method(v_options_2.get(),S("push"),&[v_dpi_4.get()])?;
}}let _={let old=v_dpi_4.get();let new=c.add(old,c.load("m_steelseries_sensei_ten",super::m_steelseries_sensei_ten::init,"SENSEI_TEN_DPI_STEP")?);store(&v_dpi_4,new);new};}}
return Ok(v_options_2.get());
}
Ok(U)
}
// dpiToWord @ 171
fn v_dpiToWord_5(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_dpi_6=Cell::new(U);
store(&v_dpi_6,arg(args,0));
{

if c.truth({let left={let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_dpi_6.get()])?));if !c.truth(left){B(c.cmp(v_dpi_6.get(),c.load("m_steelseries_sensei_ten",super::m_steelseries_sensei_ten::init,"SENSEI_TEN_DPI_MIN")?)<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_dpi_6.get(),c.load("m_steelseries_sensei_ten",super::m_steelseries_sensei_ten::init,"SENSEI_TEN_DPI_MAX")?)>0.0)}else{left}};if !c.truth(left){B(!c.eq(D(c.num(v_dpi_6.get())%c.num(c.load("m_steelseries_sensei_ten",super::m_steelseries_sensei_ten::init,"SENSEI_TEN_DPI_STEP")?)),D(0.0)))}else{left}}){{

return Err(c.new_(c.load("m_steelseries_sensei_ten",super::m_steelseries_sensei_ten::init,"SenseiTenProtocolError")?,&[c.concat(&[S("SteelSeries Sensei TEN DPI must be "),c.load("m_steelseries_sensei_ten",super::m_steelseries_sensei_ten::init,"SENSEI_TEN_DPI_MIN")?,S("–"),c.method(c.load("m_steelseries_sensei_ten",super::m_steelseries_sensei_ten::init,"SENSEI_TEN_DPI_MAX")?,S("toLocaleString"),&[S("en-US")])?,S(" in "),c.load("m_steelseries_sensei_ten",super::m_steelseries_sensei_ten::init,"SENSEI_TEN_DPI_STEP")?,S(" DPI steps.")])])?);
}}
return Ok(D(c.num(v_dpi_6.get())/c.num(c.load("m_steelseries_sensei_ten",super::m_steelseries_sensei_ten::init,"SENSEI_TEN_DPI_STEP")?)));
}
Ok(U)
}
// steelseriesSenseiTenEncodeDpiPresets @ 187
fn v_steelseriesSenseiTenEncodeDpiPresets_7(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_presets_8=Cell::new(U);
let v_selectedIndex_9=Cell::new(U);
store(&v_presets_8,arg(args,0));
store(&v_selectedIndex_9,arg(args,1));
{
let v_words_10=Cell::new(U);
let v_countFlag_11=Cell::new(U);
let v_bytes_12=Cell::new(U);
if c.truth({let left=B(c.cmp(c.get(v_presets_8.get(),S("length"))?,D(1.0))<0.0);if !c.truth(left){B(c.cmp(c.get(v_presets_8.get(),S("length"))?,c.load("m_steelseries_sensei_ten",super::m_steelseries_sensei_ten::init,"SENSEI_TEN_MAX_DPI_PRESETS")?)>0.0)}else{left}}){{

return Err(c.new_(c.load("m_steelseries_sensei_ten",super::m_steelseries_sensei_ten::init,"SenseiTenProtocolError")?,&[c.concat(&[S("SteelSeries Sensei TEN supports 1–"),c.load("m_steelseries_sensei_ten",super::m_steelseries_sensei_ten::init,"SENSEI_TEN_MAX_DPI_PRESETS")?,S(" DPI presets.")])])?);
}}
if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_selectedIndex_9.get()])?));if !c.truth(left){B(c.cmp(v_selectedIndex_9.get(),D(0.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_selectedIndex_9.get(),c.get(v_presets_8.get(),S("length"))?)>=0.0)}else{left}}){{

return Err(c.new_(c.load("m_steelseries_sensei_ten",super::m_steelseries_sensei_ten::init,"SenseiTenProtocolError")?,&[c.concat(&[S("Selected DPI preset must be an index into the "),c.get(v_presets_8.get(),S("length"))?,S(" presets being written.")])])?);
}}
store(&v_words_10,c.method(v_presets_8.get(),S("map"),&[c.load("m_steelseries_sensei_ten",super::m_steelseries_sensei_ten::init,"dpiToWord")?])?);
store(&v_countFlag_11,D((c.int(D(255.0))>>(c.int(D(c.num(D(8.0))-c.num(c.get(v_presets_8.get(),S("length"))?)))&31))as f64));
store(&v_bytes_12,c.list(&{let mut v_v_13=Vec::new();v_v_13.extend(c.items(c.get(c.load("m_steelseries_sensei_ten",super::m_steelseries_sensei_ten::init,"SENSEI_TEN_COMMAND")?,S("sensitivity"))?)?);v_v_13.push(v_countFlag_11.get());v_v_13.push(c.add(v_selectedIndex_9.get(),D(1.0)));v_v_13}));
{'v_loop_14: for elem in c.items(v_words_10.get())?{c.step()?;let v_word_15=Cell::new(U);store(&v_word_15,elem);'v_loop_14_next: {{

let _=c.method(v_bytes_12.get(),S("push"),&[D((c.int(v_word_15.get())&c.int(D(255.0)))as f64),D((c.int(D((c.int(v_word_15.get())>>(c.int(D(8.0))&31))as f64))&c.int(D(255.0)))as f64)])?;
}}}}
return Ok(c.new_(c.global("Uint8Array"),&[v_bytes_12.get()])?);
}
Ok(U)
}
// steelseriesSenseiTenEncodePollingRate @ 203
fn v_steelseriesSenseiTenEncodePollingRate_16(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_pollingRateHz_17=Cell::new(U);
store(&v_pollingRateHz_17,arg(args,0));
{
let v_byte_18=Cell::new(U);
store(&v_byte_18,c.method(c.load("m_steelseries_sensei_ten",super::m_steelseries_sensei_ten::init,"POLLING_RATE_TO_BYTE")?,S("get"),&[v_pollingRateHz_17.get()])?);
if c.truth(B(c.eq(v_byte_18.get(),U))){{

return Err(c.new_(c.load("m_steelseries_sensei_ten",super::m_steelseries_sensei_ten::init,"SenseiTenProtocolError")?,&[S("SteelSeries Sensei TEN supports 125, 250, 500, or 1000 Hz polling.")])?);
}}
return Ok(c.new_(c.global("Uint8Array"),&[c.list(&{let mut v_v_19=Vec::new();v_v_19.extend(c.items(c.get(c.load("m_steelseries_sensei_ten",super::m_steelseries_sensei_ten::init,"SENSEI_TEN_COMMAND")?,S("pollingRate"))?)?);v_v_19.push(v_byte_18.get());v_v_19})])?);
}
Ok(U)
}
// validateColorChannel @ 217
fn v_validateColorChannel_20(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_value_21=Cell::new(U);
store(&v_value_21,arg(args,0));
{

if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_value_21.get()])?));if !c.truth(left){B(c.cmp(v_value_21.get(),D(0.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_value_21.get(),D(255.0))>0.0)}else{left}}){{

return Err(c.new_(c.load("m_steelseries_sensei_ten",super::m_steelseries_sensei_ten::init,"SenseiTenProtocolError")?,&[S("RGB channels must be integers 0–255.")])?);
}}
}
Ok(U)
}
// steelseriesSenseiTenEncodeLedColor @ 239
fn v_steelseriesSenseiTenEncodeLedColor_22(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_led_23=Cell::new(U);
let v_stops_24=Cell::new(U);
let v_durationMs_25=Cell::new(U);
store(&v_led_23,arg(args,0));
store(&v_stops_24,arg(args,1));
let v_v_26=arg(args,2);store(&v_durationMs_25,if v_v_26.undef(){D(1000.0)}else{v_v_26});
{
let v_header_27=Cell::new(U);
let v_body_28=Cell::new(U);
let v_lastRealPos_29=Cell::new(U);
let v_command_30=Cell::new(U);
if c.truth(B(c.eq(c.get(v_stops_24.get(),S("length"))?,D(0.0)))){{

return Err(c.new_(c.load("m_steelseries_sensei_ten",super::m_steelseries_sensei_ten::init,"SenseiTenProtocolError")?,&[S("SteelSeries Sensei TEN LED color needs at least one color stop.")])?);
}}
if c.truth(B(c.cmp(c.get(v_stops_24.get(),S("length"))?,c.load("m_steelseries_sensei_ten",super::m_steelseries_sensei_ten::init,"RGBGRADIENT_MAX_STOPS")?)>0.0)){{

return Err(c.new_(c.load("m_steelseries_sensei_ten",super::m_steelseries_sensei_ten::init,"SenseiTenProtocolError")?,&[c.concat(&[S("SteelSeries Sensei TEN allows a maximum of "),c.load("m_steelseries_sensei_ten",super::m_steelseries_sensei_ten::init,"RGBGRADIENT_MAX_STOPS")?,S(" color stops.")])])?);
}}
if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_durationMs_25.get()])?));if !c.truth(left){B(c.cmp(v_durationMs_25.get(),D(0.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_durationMs_25.get(),D(65535.0))>0.0)}else{left}}){{

return Err(c.new_(c.load("m_steelseries_sensei_ten",super::m_steelseries_sensei_ten::init,"SenseiTenProtocolError")?,&[S("SteelSeries Sensei TEN gradient duration must be an integer 0–65535 ms.")])?);
}}
{'v_loop_31: for elem in c.items(v_stops_24.get())?{c.step()?;let v_stop_32=Cell::new(U);store(&v_stop_32,elem);'v_loop_31_next: {{

let _=c.call(c.load("m_steelseries_sensei_ten",super::m_steelseries_sensei_ten::init,"validateColorChannel")?,U,&[c.get(v_stop_32.get(),S("r"))?])?;
let _=c.call(c.load("m_steelseries_sensei_ten",super::m_steelseries_sensei_ten::init,"validateColorChannel")?,U,&[c.get(v_stop_32.get(),S("g"))?])?;
let _=c.call(c.load("m_steelseries_sensei_ten",super::m_steelseries_sensei_ten::init,"validateColorChannel")?,U,&[c.get(v_stop_32.get(),S("b"))?])?;
if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[c.get(v_stop_32.get(),S("pos"))?])?));if !c.truth(left){B(c.cmp(c.get(v_stop_32.get(),S("pos"))?,D(0.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(c.get(v_stop_32.get(),S("pos"))?,D(100.0))>0.0)}else{left}}){{

return Err(c.new_(c.load("m_steelseries_sensei_ten",super::m_steelseries_sensei_ten::init,"SenseiTenProtocolError")?,&[S("SteelSeries Sensei TEN gradient stop positions must be integers 0–100.")])?);
}}
}}}}
store(&v_header_27,c.method(c.new_(c.global("Array"),&[c.load("m_steelseries_sensei_ten",super::m_steelseries_sensei_ten::init,"RGBGRADIENT_HEADER_LENGTH")?])?,S("fill"),&[D(0.0)])?);
let _={let obj=v_header_27.get();let key=D(0.0);c.set(obj,key,c.get(c.load("m_steelseries_sensei_ten",super::m_steelseries_sensei_ten::init,"LED_ID")?,v_led_23.get())?)?};
let _={let obj=v_header_27.get();let key=c.load("m_steelseries_sensei_ten",super::m_steelseries_sensei_ten::init,"RGBGRADIENT_DURATION_OFFSET")?;c.set(obj,key,D((c.int(v_durationMs_25.get())&c.int(D(255.0)))as f64))?};
let _={let obj=v_header_27.get();let key=c.add(c.load("m_steelseries_sensei_ten",super::m_steelseries_sensei_ten::init,"RGBGRADIENT_DURATION_OFFSET")?,D(1.0));c.set(obj,key,D((c.int(D((c.int(v_durationMs_25.get())>>(c.int(D(8.0))&31))as f64))&c.int(D(255.0)))as f64))?};
let _={let obj=v_header_27.get();let key=c.load("m_steelseries_sensei_ten",super::m_steelseries_sensei_ten::init,"RGBGRADIENT_REPEAT_OFFSET")?;c.set(obj,key,{if c.truth(B(c.eq(c.get(v_stops_24.get(),S("length"))?,D(1.0)))){D(1.0)}else{D(0.0)}})?};
let _={let obj=v_header_27.get();let key=c.load("m_steelseries_sensei_ten",super::m_steelseries_sensei_ten::init,"RGBGRADIENT_TRIGGERS_OFFSET")?;c.set(obj,key,D(0.0))?};
let _={let obj=v_header_27.get();let key=c.load("m_steelseries_sensei_ten",super::m_steelseries_sensei_ten::init,"RGBGRADIENT_COLOR_COUNT_OFFSET")?;c.set(obj,key,c.get(v_stops_24.get(),S("length"))?)?};
store(&v_body_28,c.list(&[c.get(c.get(v_stops_24.get(),D(0.0))?,S("r"))?,c.get(c.get(v_stops_24.get(),D(0.0))?,S("g"))?,c.get(c.get(v_stops_24.get(),D(0.0))?,S("b"))?]));
store(&v_lastRealPos_29,D(0.0));
{'v_loop_33: for elem in c.items(v_stops_24.get())?{c.step()?;let v_stop_34=Cell::new(U);store(&v_stop_34,elem);'v_loop_33_next: {{
let v_realPos_35=Cell::new(U);
store(&v_realPos_35,c.method(c.global("Math"),S("trunc"),&[D(c.num(D(c.num(c.get(v_stop_34.get(),S("pos"))?)*c.num(D(255.0))))/c.num(D(100.0)))])?);
let _=c.method(v_body_28.get(),S("push"),&[c.get(v_stop_34.get(),S("r"))?,c.get(v_stop_34.get(),S("g"))?,c.get(v_stop_34.get(),S("b"))?,D(c.num(v_realPos_35.get())-c.num(v_lastRealPos_29.get()))])?;
let _={store(&v_lastRealPos_29,v_realPos_35.get())};
}}}}
store(&v_command_30,{if c.truth(B(c.eq(v_led_23.get(),S("logo")))){c.get(c.load("m_steelseries_sensei_ten",super::m_steelseries_sensei_ten::init,"SENSEI_TEN_COMMAND")?,S("logoColor"))?}else{c.get(c.load("m_steelseries_sensei_ten",super::m_steelseries_sensei_ten::init,"SENSEI_TEN_COMMAND")?,S("wheelColor"))?}});
return Ok(c.new_(c.global("Uint8Array"),&[c.list(&{let mut v_v_36=Vec::new();v_v_36.extend(c.items(v_command_30.get())?);v_v_36.extend(c.items(v_header_27.get())?);v_v_36.extend(c.items(v_body_28.get())?);v_v_36})])?);
}
Ok(U)
}
// steelseriesSenseiTenSaveCommand @ 275
fn v_steelseriesSenseiTenSaveCommand_37(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.new_(c.global("Uint8Array"),&[c.get(c.load("m_steelseries_sensei_ten",super::m_steelseries_sensei_ten::init,"SENSEI_TEN_COMMAND")?,S("save"))?])?);
}
Ok(U)
}
// steelseriesSenseiTenFirmwareQuery @ 279
fn v_steelseriesSenseiTenFirmwareQuery_38(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.new_(c.global("Uint8Array"),&[c.get(c.load("m_steelseries_sensei_ten",super::m_steelseries_sensei_ten::init,"SENSEI_TEN_COMMAND")?,S("firmware"))?])?);
}
Ok(U)
}
// steelseriesSenseiTenDecodeFirmware @ 289
fn v_steelseriesSenseiTenDecodeFirmware_39(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_payload_40=Cell::new(U);
store(&v_payload_40,arg(args,0));
{
let v_bytes_41=Cell::new(U);
if c.truth(B(c.cmp(c.get(v_payload_40.get(),S("length"))?,c.load("m_steelseries_sensei_ten",super::m_steelseries_sensei_ten::init,"SENSEI_TEN_FIRMWARE_RESPONSE_LENGTH")?)<0.0)){{

return Err(c.new_(c.load("m_steelseries_sensei_ten",super::m_steelseries_sensei_ten::init,"SenseiTenProtocolError")?,&[S("SteelSeries Sensei TEN firmware response is shorter than two bytes.")])?);
}}
store(&v_bytes_41,c.list(&[c.get(v_payload_40.get(),D(0.0))?,c.get(v_payload_40.get(),D(1.0))?]));
return Ok(c.obj(&[(S("bytes"),v_bytes_41.get()),
(S("display"),c.concat(&[S(""),c.get(v_bytes_41.get(),D(0.0))?,S("."),c.get(v_bytes_41.get(),D(1.0))?,S("")]))]));
}
Ok(U)
}
// steelseriesSenseiTenEncodeButtonsMapping @ 320
fn v_steelseriesSenseiTenEncodeButtonsMapping_42(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_mapping_43=Cell::new(U);
store(&v_mapping_43,arg(args,0));
{
let v_names_44=Cell::new(U);
let v_packet_45=Cell::new(U);
store(&v_names_44,c.method(c.global("Object"),S("keys"),&[c.load("m_steelseries_sensei_ten",super::m_steelseries_sensei_ten::init,"SENSEI_TEN_BUTTONS")?])?);
store(&v_packet_45,c.method(c.new_(c.global("Array"),&[D(c.num(c.get(v_names_44.get(),S("length"))?)*c.num(c.load("m_steelseries_sensei_ten",super::m_steelseries_sensei_ten::init,"SENSEI_TEN_BUTTON_FIELD_LENGTH")?))])?,S("fill"),&[D(0.0)])?);
{'v_loop_46: for elem in c.items(c.method(c.global("Object"),S("entries"),&[v_mapping_43.get()])?)?{c.step()?;let v_name_47=Cell::new(U);
let v_action_48=Cell::new(U);let v_v_49=elem;store(&v_name_47,c.get(v_v_49,D(0.0))?);store(&v_action_48,c.get(v_v_49,D(1.0))?);'v_loop_46_next: {{
let v_slot_50=Cell::new(U);
let v_offset_51=Cell::new(U);
store(&v_slot_50,c.get(c.load("m_steelseries_sensei_ten",super::m_steelseries_sensei_ten::init,"SENSEI_TEN_BUTTONS")?,v_name_47.get())?);
if c.truth(B(!c.truth(v_slot_50.get()))){{

return Err(c.new_(c.load("m_steelseries_sensei_ten",super::m_steelseries_sensei_ten::init,"SenseiTenProtocolError")?,&[c.concat(&[S("Unknown SteelSeries Sensei TEN button \""),v_name_47.get(),S("\".")])])?);
}}
let v_v_52=v_slot_50.get();store(&v_offset_51,c.get(v_v_52,S("offset"))?);
'v_switch_53:{let disc=c.get(v_action_48.get(),S("type"))?;let start=if c.eq(disc,S("button")){0}else if c.eq(disc,S("disabled")){1}else if c.eq(disc,S("dpiSwitch")){2}else if c.eq(disc,S("scrollUp")){3}else if c.eq(disc,S("scrollDown")){4}else if c.eq(disc,S("keyboard")){5}else if c.eq(disc,S("multimedia")){6}else {7};if start<=0 {{

let _={let obj=v_packet_45.get();let key=v_offset_51.get();c.set(obj,key,c.get(c.get(c.load("m_steelseries_sensei_ten",super::m_steelseries_sensei_ten::init,"SENSEI_TEN_BUTTONS")?,c.get(v_action_48.get(),S("target"))?)?,S("id"))?)?};
break 'v_switch_53;
}}
if start<=1 {{

let _={let obj=v_packet_45.get();let key=v_offset_51.get();c.set(obj,key,c.load("m_steelseries_sensei_ten",super::m_steelseries_sensei_ten::init,"SENSEI_TEN_BUTTON_DISABLE")?)?};
break 'v_switch_53;
}}
if start<=2 {{

let _={let obj=v_packet_45.get();let key=v_offset_51.get();c.set(obj,key,c.load("m_steelseries_sensei_ten",super::m_steelseries_sensei_ten::init,"SENSEI_TEN_BUTTON_DPI_SWITCH")?)?};
break 'v_switch_53;
}}
if start<=3 {{

let _={let obj=v_packet_45.get();let key=v_offset_51.get();c.set(obj,key,c.load("m_steelseries_sensei_ten",super::m_steelseries_sensei_ten::init,"SENSEI_TEN_BUTTON_SCROLL_UP")?)?};
break 'v_switch_53;
}}
if start<=4 {{

let _={let obj=v_packet_45.get();let key=v_offset_51.get();c.set(obj,key,c.load("m_steelseries_sensei_ten",super::m_steelseries_sensei_ten::init,"SENSEI_TEN_BUTTON_SCROLL_DOWN")?)?};
break 'v_switch_53;
}}
if start<=5 {{

if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[c.get(v_action_48.get(),S("code"))?])?));if !c.truth(left){B(c.cmp(c.get(v_action_48.get(),S("code"))?,D(0.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(c.get(v_action_48.get(),S("code"))?,D(255.0))>0.0)}else{left}}){{

return Err(c.new_(c.load("m_steelseries_sensei_ten",super::m_steelseries_sensei_ten::init,"SenseiTenProtocolError")?,&[S("Keyboard scan codes must be integers 0–255.")])?);
}}
let _={let obj=v_packet_45.get();let key=v_offset_51.get();c.set(obj,key,c.load("m_steelseries_sensei_ten",super::m_steelseries_sensei_ten::init,"SENSEI_TEN_BUTTON_KEYBOARD")?)?};
let _={let obj=v_packet_45.get();let key=c.add(v_offset_51.get(),D(1.0));c.set(obj,key,c.get(v_action_48.get(),S("code"))?)?};
break 'v_switch_53;
}}
if start<=6 {{

if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[c.get(v_action_48.get(),S("code"))?])?));if !c.truth(left){B(c.cmp(c.get(v_action_48.get(),S("code"))?,D(0.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(c.get(v_action_48.get(),S("code"))?,D(255.0))>0.0)}else{left}}){{

return Err(c.new_(c.load("m_steelseries_sensei_ten",super::m_steelseries_sensei_ten::init,"SenseiTenProtocolError")?,&[S("Multimedia key codes must be integers 0–255.")])?);
}}
let _={let obj=v_packet_45.get();let key=v_offset_51.get();c.set(obj,key,c.load("m_steelseries_sensei_ten",super::m_steelseries_sensei_ten::init,"SENSEI_TEN_BUTTON_MULTIMEDIA")?)?};
let _={let obj=v_packet_45.get();let key=c.add(v_offset_51.get(),D(1.0));c.set(obj,key,c.get(v_action_48.get(),S("code"))?)?};
break 'v_switch_53;
}}
if start<=7 {{

return Err(c.new_(c.load("m_steelseries_sensei_ten",super::m_steelseries_sensei_ten::init,"SenseiTenProtocolError")?,&[c.concat(&[S("Unsupported SteelSeries Sensei TEN button action.")])])?);
}}}
}}}}
return Ok(c.new_(c.global("Uint8Array"),&[c.list(&{let mut v_v_54=Vec::new();v_v_54.extend(c.items(c.get(c.load("m_steelseries_sensei_ten",super::m_steelseries_sensei_ten::init,"SENSEI_TEN_COMMAND")?,S("buttonsMapping"))?)?);v_v_54.extend(c.items(v_packet_45.get())?);v_v_54})])?);
}
Ok(U)
}
