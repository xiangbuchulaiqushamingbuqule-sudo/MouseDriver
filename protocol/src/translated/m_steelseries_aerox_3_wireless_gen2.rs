// Native Rust port of @openmouse/protocol 0.92.0. AGPL-3.0-or-later. See tools/translate.mjs.
// steelseries/aerox-3-wireless-gen2.js
use crate::*;
pub(super) fn init(c:&Ctx)->R{
let this=U;
c.define("m_steelseries_aerox_3_wireless_gen2","applyAerox3WirelessGen2Flag",c.func(v_applyAerox3WirelessGen2Flag_1,false,None,&[]));
c.define("m_steelseries_aerox_3_wireless_gen2","frame",c.func(v_frame_4,false,None,&[]));
c.define("m_steelseries_aerox_3_wireless_gen2","steelseriesAerox3WirelessGen2DpiOptions",c.func(v_steelseriesAerox3WirelessGen2DpiOptions_8,false,None,&[]));
c.define("m_steelseries_aerox_3_wireless_gen2","checkDpi",c.func(v_checkDpi_12,false,None,&[]));
c.define("m_steelseries_aerox_3_wireless_gen2","checkByte",c.func(v_checkByte_14,false,None,&[]));
c.define("m_steelseries_aerox_3_wireless_gen2","encodePreset",c.func(v_encodePreset_17,false,None,&[]));
c.define("m_steelseries_aerox_3_wireless_gen2","steelseriesAerox3WirelessGen2EncodeDpiPresets",c.func(v_steelseriesAerox3WirelessGen2EncodeDpiPresets_19,false,None,&[]));
c.define("m_steelseries_aerox_3_wireless_gen2","pollingRateToByte",c.func(v_pollingRateToByte_24,false,None,&[]));
c.define("m_steelseries_aerox_3_wireless_gen2","steelseriesAerox3WirelessGen2EncodePollingRate",c.func(v_steelseriesAerox3WirelessGen2EncodePollingRate_27,false,None,&[]));
c.define("m_steelseries_aerox_3_wireless_gen2","steelseriesAerox3WirelessGen2EncodePollingRateSingle",c.func(v_steelseriesAerox3WirelessGen2EncodePollingRateSingle_34,false,None,&[]));
c.define("m_steelseries_aerox_3_wireless_gen2","steelseriesAerox3WirelessGen2SaveCommand",c.func(v_steelseriesAerox3WirelessGen2SaveCommand_38,false,None,&[]));
c.define("m_steelseries_aerox_3_wireless_gen2","steelseriesAerox3WirelessGen2BatteryQuery",c.func(v_steelseriesAerox3WirelessGen2BatteryQuery_40,false,None,&[]));
c.define("m_steelseries_aerox_3_wireless_gen2","steelseriesAerox3WirelessGen2DecodeBattery",c.func(v_steelseriesAerox3WirelessGen2DecodeBattery_42,false,None,&[]));
c.define("m_steelseries_aerox_3_wireless_gen2","steelseriesAerox3WirelessGen2FirmwareQuery",c.func(v_steelseriesAerox3WirelessGen2FirmwareQuery_44,false,None,&[]));
c.define("m_steelseries_aerox_3_wireless_gen2","steelseriesAerox3WirelessGen2DecodeFirmware",c.func(v_steelseriesAerox3WirelessGen2DecodeFirmware_46,false,None,&[]));
c.define("m_steelseries_aerox_3_wireless_gen2","encodeKeyCode",c.func(v_encodeKeyCode_50,false,None,&[]));
c.define("m_steelseries_aerox_3_wireless_gen2","steelseriesAerox3WirelessGen2EncodeButtonsMapping",c.func(v_steelseriesAerox3WirelessGen2EncodeButtonsMapping_53,false,None,&[]));
c.define("m_steelseries_aerox_3_wireless_gen2","WIRELESS_FLAG",D(64.0));
c.define("m_steelseries_aerox_3_wireless_gen2","AEROX3_WIRELESS_GEN2_COMMAND",c.obj(&[(S("dpiPresets"),c.list(&[D(45.0)])),
(S("pollingRate"),c.list(&[D(43.0)])),
(S("buttonsMapping"),c.list(&[D(42.0)])),
(S("batteryLevel"),c.list(&[D(146.0)])),
(S("firmware"),c.list(&[D(144.0),D(0.0)])),
(S("save"),c.list(&[D(17.0),D(0.0)]))]));
c.define("m_steelseries_aerox_3_wireless_gen2","AEROX3_WIRELESS_GEN2_REPORT_ID",D(0.0));
c.define("m_steelseries_aerox_3_wireless_gen2","AEROX3_WIRELESS_GEN2_POLLING_RATES",c.list(&[D(125.0),D(250.0),D(500.0),D(1000.0),D(2000.0),D(4000.0)]));
c.define("m_steelseries_aerox_3_wireless_gen2","POLLING_RATE_TO_BYTE",c.new_(c.global("Map"),&[c.list(&[c.list(&[D(4000.0),D(0.0)]),c.list(&[D(2000.0),D(1.0)]),c.list(&[D(1000.0),D(2.0)]),c.list(&[D(500.0),D(3.0)]),c.list(&[D(250.0),D(4.0)]),c.list(&[D(125.0),D(5.0)])])])?);
c.define("m_steelseries_aerox_3_wireless_gen2","AEROX3_WIRELESS_GEN2_DPI_MIN",D(100.0));
c.define("m_steelseries_aerox_3_wireless_gen2","AEROX3_WIRELESS_GEN2_DPI_MAX",D(26000.0));
c.define("m_steelseries_aerox_3_wireless_gen2","AEROX3_WIRELESS_GEN2_DPI_STEP",D(100.0));
c.define("m_steelseries_aerox_3_wireless_gen2","AEROX3_WIRELESS_GEN2_MAX_DPI_PRESETS",D(5.0));
c.define("m_steelseries_aerox_3_wireless_gen2","AEROX3_WIRELESS_GEN2_BATTERY_RESPONSE_LENGTH",D(2.0));
c.define("m_steelseries_aerox_3_wireless_gen2","AEROX3_WIRELESS_GEN2_FIRMWARE_RESPONSE_LENGTH",D(12.0));
c.define("m_steelseries_aerox_3_wireless_gen2","AEROX3_WIRELESS_GEN2_DEFAULT_DPI_PRESETS",c.list(&[D(400.0),D(800.0),D(1600.0),D(2400.0),D(3200.0)]));
c.define("m_steelseries_aerox_3_wireless_gen2","AEROX3_WIRELESS_GEN2_DEFAULT_POLLING_RATE",D(1000.0));
c.define("m_steelseries_aerox_3_wireless_gen2","Aerox3WirelessGen2ProtocolError",{let class=c.class("Aerox3WirelessGen2ProtocolError",c.global("Error"),U,U,&[]);class});
c.define("m_steelseries_aerox_3_wireless_gen2","AEROX3_WIRELESS_GEN2_BUTTONS",c.literal("{\"button1\":{\"id\":1,\"offset\":0},\"button2\":{\"id\":2,\"offset\":5},\"button3\":{\"id\":3,\"offset\":10},\"button4\":{\"id\":4,\"offset\":15},\"button5\":{\"id\":5,\"offset\":20},\"button6\":{\"id\":6,\"offset\":25},\"scrollUp\":{\"id\":49,\"offset\":30},\"scrollDown\":{\"id\":50,\"offset\":35}}")?);
c.define("m_steelseries_aerox_3_wireless_gen2","BUTTON_FIELD_LENGTH",D(5.0));
c.define("m_steelseries_aerox_3_wireless_gen2","BUTTON_DISABLE",D(0.0));
c.define("m_steelseries_aerox_3_wireless_gen2","BUTTON_DPI_SWITCH",D(48.0));
c.define("m_steelseries_aerox_3_wireless_gen2","BUTTON_KEYBOARD",D(81.0));
c.define("m_steelseries_aerox_3_wireless_gen2","BUTTON_MULTIMEDIA",D(97.0));
Ok(U)
}
// applyAerox3WirelessGen2Flag @ 85
fn v_applyAerox3WirelessGen2Flag_1(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_command_2=Cell::new(U);
store(&v_command_2,arg(args,0));
{

if c.truth(B(c.eq(c.get(v_command_2.get(),S("length"))?,D(0.0)))){{

return Err(c.new_(c.load("m_steelseries_aerox_3_wireless_gen2",super::m_steelseries_aerox_3_wireless_gen2::init,"Aerox3WirelessGen2ProtocolError")?,&[S("Cannot apply the wireless flag to an empty command.")])?);
}}
return Ok(c.list(&{let mut v_v_3=Vec::new();v_v_3.push(D((c.int(c.get(v_command_2.get(),D(0.0))?)|c.int(c.load("m_steelseries_aerox_3_wireless_gen2",super::m_steelseries_aerox_3_wireless_gen2::init,"WIRELESS_FLAG")?))as f64));v_v_3.extend(c.items(c.method(v_command_2.get(),S("slice"),&[D(1.0)])?)?);v_v_3}));
}
Ok(U)
}
// frame @ 91
fn v_frame_4(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_command_5=Cell::new(U);
let v_wireless_6=Cell::new(U);
store(&v_command_5,arg(args,0));
store(&v_wireless_6,arg(args,1));
{

return Ok({if c.truth(v_wireless_6.get()){c.call(c.load("m_steelseries_aerox_3_wireless_gen2",super::m_steelseries_aerox_3_wireless_gen2::init,"applyAerox3WirelessGen2Flag")?,U,&[v_command_5.get()])?}else{c.list(&{let mut v_v_7=Vec::new();v_v_7.extend(c.items(v_command_5.get())?);v_v_7})}});
}
Ok(U)
}
// steelseriesAerox3WirelessGen2DpiOptions @ 121
fn v_steelseriesAerox3WirelessGen2DpiOptions_8(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_options_9=Cell::new(U);
store(&v_options_9,c.list(&[]));
{let v_dpi_11=Cell::new(U);store(&v_dpi_11,c.load("m_steelseries_aerox_3_wireless_gen2",super::m_steelseries_aerox_3_wireless_gen2::init,"AEROX3_WIRELESS_GEN2_DPI_MIN")?);'v_loop_10: while c.truth(B(c.cmp(v_dpi_11.get(),c.load("m_steelseries_aerox_3_wireless_gen2",super::m_steelseries_aerox_3_wireless_gen2::init,"AEROX3_WIRELESS_GEN2_DPI_MAX")?)<=0.0)){c.step()?;'v_loop_10_next: {{

let _=c.method(v_options_9.get(),S("push"),&[v_dpi_11.get()])?;
}}let _={let old=v_dpi_11.get();let new=c.add(old,c.load("m_steelseries_aerox_3_wireless_gen2",super::m_steelseries_aerox_3_wireless_gen2::init,"AEROX3_WIRELESS_GEN2_DPI_STEP")?);store(&v_dpi_11,new);new};}}
return Ok(v_options_9.get());
}
Ok(U)
}
// checkDpi @ 128
fn v_checkDpi_12(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_value_13=Cell::new(U);
store(&v_value_13,arg(args,0));
{

if c.truth({let left={let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_value_13.get()])?));if !c.truth(left){B(c.cmp(v_value_13.get(),c.load("m_steelseries_aerox_3_wireless_gen2",super::m_steelseries_aerox_3_wireless_gen2::init,"AEROX3_WIRELESS_GEN2_DPI_MIN")?)<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_value_13.get(),c.load("m_steelseries_aerox_3_wireless_gen2",super::m_steelseries_aerox_3_wireless_gen2::init,"AEROX3_WIRELESS_GEN2_DPI_MAX")?)>0.0)}else{left}};if !c.truth(left){B(!c.eq(D(c.num(D(c.num(v_value_13.get())-c.num(c.load("m_steelseries_aerox_3_wireless_gen2",super::m_steelseries_aerox_3_wireless_gen2::init,"AEROX3_WIRELESS_GEN2_DPI_MIN")?)))%c.num(c.load("m_steelseries_aerox_3_wireless_gen2",super::m_steelseries_aerox_3_wireless_gen2::init,"AEROX3_WIRELESS_GEN2_DPI_STEP")?)),D(0.0)))}else{left}}){{

return Err(c.new_(c.load("m_steelseries_aerox_3_wireless_gen2",super::m_steelseries_aerox_3_wireless_gen2::init,"Aerox3WirelessGen2ProtocolError")?,&[c.concat(&[S("SteelSeries Aerox 3 Wireless Gen 2 DPI must be "),c.load("m_steelseries_aerox_3_wireless_gen2",super::m_steelseries_aerox_3_wireless_gen2::init,"AEROX3_WIRELESS_GEN2_DPI_MIN")?,S("–"),c.method(c.load("m_steelseries_aerox_3_wireless_gen2",super::m_steelseries_aerox_3_wireless_gen2::init,"AEROX3_WIRELESS_GEN2_DPI_MAX")?,S("toLocaleString"),&[S("en-US")])?,S(" in "),c.load("m_steelseries_aerox_3_wireless_gen2",super::m_steelseries_aerox_3_wireless_gen2::init,"AEROX3_WIRELESS_GEN2_DPI_STEP")?,S(" DPI steps.")])])?);
}}
}
Ok(U)
}
// checkByte @ 136
fn v_checkByte_14(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_value_15=Cell::new(U);
let v_what_16=Cell::new(U);
store(&v_value_15,arg(args,0));
store(&v_what_16,arg(args,1));
{

if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_value_15.get()])?));if !c.truth(left){B(c.cmp(v_value_15.get(),D(0.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_value_15.get(),D(255.0))>0.0)}else{left}}){{

return Err(c.new_(c.load("m_steelseries_aerox_3_wireless_gen2",super::m_steelseries_aerox_3_wireless_gen2::init,"Aerox3WirelessGen2ProtocolError")?,&[c.concat(&[S(""),v_what_16.get(),S(" must be an integer 0–255.")])])?);
}}
return Ok(v_value_15.get());
}
Ok(U)
}
// encodePreset @ 142
fn v_encodePreset_17(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_preset_18=Cell::new(U);
store(&v_preset_18,arg(args,0));
{

let _=c.call(c.load("m_steelseries_aerox_3_wireless_gen2",super::m_steelseries_aerox_3_wireless_gen2::init,"checkDpi")?,U,&[c.get(v_preset_18.get(),S("x"))?])?;
let _=c.call(c.load("m_steelseries_aerox_3_wireless_gen2",super::m_steelseries_aerox_3_wireless_gen2::init,"checkDpi")?,U,&[c.get(v_preset_18.get(),S("y"))?])?;
let _=c.call(c.load("m_steelseries_aerox_3_wireless_gen2",super::m_steelseries_aerox_3_wireless_gen2::init,"checkByte")?,U,&[c.get(v_preset_18.get(),S("liftOffDistance"))?,S("Lift-off distance")])?;
return Ok(c.list(&[D((c.int(c.get(v_preset_18.get(),S("x"))?)&c.int(D(255.0)))as f64),D((c.int(D((c.int(c.get(v_preset_18.get(),S("x"))?)>>(c.int(D(8.0))&31))as f64))&c.int(D(255.0)))as f64),D((c.int(c.get(v_preset_18.get(),S("y"))?)&c.int(D(255.0)))as f64),D((c.int(D((c.int(c.get(v_preset_18.get(),S("y"))?)>>(c.int(D(8.0))&31))as f64))&c.int(D(255.0)))as f64),c.get(v_preset_18.get(),S("liftOffDistance"))?]));
}
Ok(U)
}
// steelseriesAerox3WirelessGen2EncodeDpiPresets @ 157
fn v_steelseriesAerox3WirelessGen2EncodeDpiPresets_19(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_presets_20=Cell::new(U);
let v_selectedIndex_21=Cell::new(U);
let v_wireless_22=Cell::new(U);
store(&v_presets_20,arg(args,0));
store(&v_selectedIndex_21,arg(args,1));
store(&v_wireless_22,arg(args,2));
{

if c.truth(B(!c.eq(c.get(v_presets_20.get(),S("length"))?,c.load("m_steelseries_aerox_3_wireless_gen2",super::m_steelseries_aerox_3_wireless_gen2::init,"AEROX3_WIRELESS_GEN2_MAX_DPI_PRESETS")?))){{

return Err(c.new_(c.load("m_steelseries_aerox_3_wireless_gen2",super::m_steelseries_aerox_3_wireless_gen2::init,"Aerox3WirelessGen2ProtocolError")?,&[c.concat(&[S("SteelSeries Aerox 3 Wireless Gen 2 requires exactly "),c.load("m_steelseries_aerox_3_wireless_gen2",super::m_steelseries_aerox_3_wireless_gen2::init,"AEROX3_WIRELESS_GEN2_MAX_DPI_PRESETS")?,S(" DPI presets.")])])?);
}}
if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_selectedIndex_21.get()])?));if !c.truth(left){B(c.cmp(v_selectedIndex_21.get(),D(0.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_selectedIndex_21.get(),c.get(v_presets_20.get(),S("length"))?)>=0.0)}else{left}}){{

return Err(c.new_(c.load("m_steelseries_aerox_3_wireless_gen2",super::m_steelseries_aerox_3_wireless_gen2::init,"Aerox3WirelessGen2ProtocolError")?,&[c.concat(&[S("Selected DPI preset must be an index into the "),c.get(v_presets_20.get(),S("length"))?,S(" presets being written.")])])?);
}}
return Ok(c.new_(c.global("Uint8Array"),&[c.list(&{let mut v_v_23=Vec::new();v_v_23.extend(c.items(c.call(c.load("m_steelseries_aerox_3_wireless_gen2",super::m_steelseries_aerox_3_wireless_gen2::init,"frame")?,U,&[c.get(c.load("m_steelseries_aerox_3_wireless_gen2",super::m_steelseries_aerox_3_wireless_gen2::init,"AEROX3_WIRELESS_GEN2_COMMAND")?,S("dpiPresets"))?,v_wireless_22.get()])?)?);v_v_23.push(c.get(v_presets_20.get(),S("length"))?);v_v_23.push(v_selectedIndex_21.get());v_v_23.extend(c.items(c.method(v_presets_20.get(),S("flatMap"),&[c.load("m_steelseries_aerox_3_wireless_gen2",super::m_steelseries_aerox_3_wireless_gen2::init,"encodePreset")?])?)?);v_v_23})])?);
}
Ok(U)
}
// pollingRateToByte @ 171
fn v_pollingRateToByte_24(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_pollingRateHz_25=Cell::new(U);
store(&v_pollingRateHz_25,arg(args,0));
{
let v_byte_26=Cell::new(U);
store(&v_byte_26,c.method(c.load("m_steelseries_aerox_3_wireless_gen2",super::m_steelseries_aerox_3_wireless_gen2::init,"POLLING_RATE_TO_BYTE")?,S("get"),&[v_pollingRateHz_25.get()])?);
if c.truth(B(c.eq(v_byte_26.get(),U))){{

return Err(c.new_(c.load("m_steelseries_aerox_3_wireless_gen2",super::m_steelseries_aerox_3_wireless_gen2::init,"Aerox3WirelessGen2ProtocolError")?,&[c.concat(&[S("SteelSeries Aerox 3 Wireless Gen 2 supports "),c.method(c.load("m_steelseries_aerox_3_wireless_gen2",super::m_steelseries_aerox_3_wireless_gen2::init,"AEROX3_WIRELESS_GEN2_POLLING_RATES")?,S("join"),&[S(", ")])?,S(" Hz polling.")])])?);
}}
return Ok(v_byte_26.get());
}
Ok(U)
}
// steelseriesAerox3WirelessGen2EncodePollingRate @ 184
fn v_steelseriesAerox3WirelessGen2EncodePollingRate_27(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_wirelessHz_28=Cell::new(U);
let v_wiredHz_29=Cell::new(U);
let v_wireless_30=Cell::new(U);
store(&v_wirelessHz_28,arg(args,0));
store(&v_wiredHz_29,arg(args,1));
store(&v_wireless_30,arg(args,2));
{
let v_wirelessByte_31=Cell::new(U);
let v_wiredByte_32=Cell::new(U);
store(&v_wirelessByte_31,c.call(c.load("m_steelseries_aerox_3_wireless_gen2",super::m_steelseries_aerox_3_wireless_gen2::init,"pollingRateToByte")?,U,&[v_wirelessHz_28.get()])?);
store(&v_wiredByte_32,c.call(c.load("m_steelseries_aerox_3_wireless_gen2",super::m_steelseries_aerox_3_wireless_gen2::init,"pollingRateToByte")?,U,&[v_wiredHz_29.get()])?);
if c.truth(B(c.cmp(v_wiredByte_32.get(),D(2.0))<0.0)){{

return Err(c.new_(c.load("m_steelseries_aerox_3_wireless_gen2",super::m_steelseries_aerox_3_wireless_gen2::init,"Aerox3WirelessGen2ProtocolError")?,&[S("SteelSeries Aerox 3 Wireless Gen 2 wired rate must be 1000 Hz or below.")])?);
}}
return Ok(c.new_(c.global("Uint8Array"),&[c.list(&{let mut v_v_33=Vec::new();v_v_33.extend(c.items(c.call(c.load("m_steelseries_aerox_3_wireless_gen2",super::m_steelseries_aerox_3_wireless_gen2::init,"frame")?,U,&[c.get(c.load("m_steelseries_aerox_3_wireless_gen2",super::m_steelseries_aerox_3_wireless_gen2::init,"AEROX3_WIRELESS_GEN2_COMMAND")?,S("pollingRate"))?,v_wireless_30.get()])?)?);v_v_33.push(v_wirelessByte_31.get());v_v_33.push(v_wiredByte_32.get());v_v_33})])?);
}
Ok(U)
}
// steelseriesAerox3WirelessGen2EncodePollingRateSingle @ 193
fn v_steelseriesAerox3WirelessGen2EncodePollingRateSingle_34(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_pollingRateHz_35=Cell::new(U);
let v_wireless_36=Cell::new(U);
store(&v_pollingRateHz_35,arg(args,0));
store(&v_wireless_36,arg(args,1));
{
let v_byte_37=Cell::new(U);
store(&v_byte_37,c.call(c.load("m_steelseries_aerox_3_wireless_gen2",super::m_steelseries_aerox_3_wireless_gen2::init,"pollingRateToByte")?,U,&[v_pollingRateHz_35.get()])?);
return Ok(c.call(c.load("m_steelseries_aerox_3_wireless_gen2",super::m_steelseries_aerox_3_wireless_gen2::init,"steelseriesAerox3WirelessGen2EncodePollingRate")?,U,&[v_pollingRateHz_35.get(),{if c.truth(B(c.cmp(v_byte_37.get(),D(2.0))<0.0)){D(1000.0)}else{v_pollingRateHz_35.get()}},v_wireless_36.get()])?);
}
Ok(U)
}
// steelseriesAerox3WirelessGen2SaveCommand @ 198
fn v_steelseriesAerox3WirelessGen2SaveCommand_38(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_wireless_39=Cell::new(U);
store(&v_wireless_39,arg(args,0));
{

return Ok(c.new_(c.global("Uint8Array"),&[c.call(c.load("m_steelseries_aerox_3_wireless_gen2",super::m_steelseries_aerox_3_wireless_gen2::init,"frame")?,U,&[c.get(c.load("m_steelseries_aerox_3_wireless_gen2",super::m_steelseries_aerox_3_wireless_gen2::init,"AEROX3_WIRELESS_GEN2_COMMAND")?,S("save"))?,v_wireless_39.get()])?])?);
}
Ok(U)
}
// steelseriesAerox3WirelessGen2BatteryQuery @ 202
fn v_steelseriesAerox3WirelessGen2BatteryQuery_40(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_wireless_41=Cell::new(U);
store(&v_wireless_41,arg(args,0));
{

return Ok(c.new_(c.global("Uint8Array"),&[c.call(c.load("m_steelseries_aerox_3_wireless_gen2",super::m_steelseries_aerox_3_wireless_gen2::init,"frame")?,U,&[c.get(c.load("m_steelseries_aerox_3_wireless_gen2",super::m_steelseries_aerox_3_wireless_gen2::init,"AEROX3_WIRELESS_GEN2_COMMAND")?,S("batteryLevel"))?,v_wireless_41.get()])?])?);
}
Ok(U)
}
// steelseriesAerox3WirelessGen2DecodeBattery @ 211
fn v_steelseriesAerox3WirelessGen2DecodeBattery_42(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_payload_43=Cell::new(U);
store(&v_payload_43,arg(args,0));
{

if c.truth(B(c.cmp(c.get(v_payload_43.get(),S("length"))?,c.load("m_steelseries_aerox_3_wireless_gen2",super::m_steelseries_aerox_3_wireless_gen2::init,"AEROX3_WIRELESS_GEN2_BATTERY_RESPONSE_LENGTH")?)<0.0)){{

return Err(c.new_(c.load("m_steelseries_aerox_3_wireless_gen2",super::m_steelseries_aerox_3_wireless_gen2::init,"Aerox3WirelessGen2ProtocolError")?,&[S("SteelSeries Aerox 3 Wireless Gen 2 battery response is shorter than two bytes.")])?);
}}
return Ok(c.obj(&[(S("level"),c.get(v_payload_43.get(),D(1.0))?),
(S("status"),c.get(v_payload_43.get(),D(0.0))?)]));
}
Ok(U)
}
// steelseriesAerox3WirelessGen2FirmwareQuery @ 218
fn v_steelseriesAerox3WirelessGen2FirmwareQuery_44(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_wireless_45=Cell::new(U);
store(&v_wireless_45,arg(args,0));
{

return Ok(c.new_(c.global("Uint8Array"),&[c.call(c.load("m_steelseries_aerox_3_wireless_gen2",super::m_steelseries_aerox_3_wireless_gen2::init,"frame")?,U,&[c.get(c.load("m_steelseries_aerox_3_wireless_gen2",super::m_steelseries_aerox_3_wireless_gen2::init,"AEROX3_WIRELESS_GEN2_COMMAND")?,S("firmware"))?,v_wireless_45.get()])?])?);
}
Ok(U)
}
// steelseriesAerox3WirelessGen2DecodeFirmware @ 222
fn v_steelseriesAerox3WirelessGen2DecodeFirmware_46(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_payload_47=Cell::new(U);
store(&v_payload_47,arg(args,0));
{
let v_bytes_48=Cell::new(U);
let v_nul_49=Cell::new(U);
if c.truth(B(c.cmp(c.get(v_payload_47.get(),S("length"))?,c.load("m_steelseries_aerox_3_wireless_gen2",super::m_steelseries_aerox_3_wireless_gen2::init,"AEROX3_WIRELESS_GEN2_FIRMWARE_RESPONSE_LENGTH")?)<0.0)){{

return Err(c.new_(c.load("m_steelseries_aerox_3_wireless_gen2",super::m_steelseries_aerox_3_wireless_gen2::init,"Aerox3WirelessGen2ProtocolError")?,&[S("SteelSeries Aerox 3 Wireless Gen 2 firmware response is shorter than 12 bytes.")])?);
}}
store(&v_bytes_48,c.method(v_payload_47.get(),S("slice"),&[D(0.0),c.load("m_steelseries_aerox_3_wireless_gen2",super::m_steelseries_aerox_3_wireless_gen2::init,"AEROX3_WIRELESS_GEN2_FIRMWARE_RESPONSE_LENGTH")?])?);
store(&v_nul_49,c.method(v_bytes_48.get(),S("indexOf"),&[D(0.0)])?);
return Ok(c.method(c.new_(c.global("TextDecoder"),&[S("ascii")])?,S("decode"),&[{if c.truth(B(c.eq(v_nul_49.get(),D(-c.num(D(1.0)))))){v_bytes_48.get()}else{c.method(v_bytes_48.get(),S("slice"),&[D(0.0),v_nul_49.get()])?}}])?);
}
Ok(U)
}
// encodeKeyCode @ 247
fn v_encodeKeyCode_50(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_code_51=Cell::new(U);
let v_kind_52=Cell::new(U);
store(&v_code_51,arg(args,0));
store(&v_kind_52,arg(args,1));
{

if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_code_51.get()])?));if !c.truth(left){B(c.cmp(v_code_51.get(),D(0.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_code_51.get(),D(255.0))>0.0)}else{left}}){{

return Err(c.new_(c.load("m_steelseries_aerox_3_wireless_gen2",super::m_steelseries_aerox_3_wireless_gen2::init,"Aerox3WirelessGen2ProtocolError")?,&[c.concat(&[S(""),v_kind_52.get(),S(" codes must be integers 0–255.")])])?);
}}
return Ok(v_code_51.get());
}
Ok(U)
}
// steelseriesAerox3WirelessGen2EncodeButtonsMapping @ 258
fn v_steelseriesAerox3WirelessGen2EncodeButtonsMapping_53(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_mapping_54=Cell::new(U);
let v_wireless_55=Cell::new(U);
store(&v_mapping_54,arg(args,0));
store(&v_wireless_55,arg(args,1));
{
let v_names_56=Cell::new(U);
let v_packet_57=Cell::new(U);
{'v_loop_58: for elem in c.items(c.method(c.global("Object"),S("keys"),&[v_mapping_54.get()])?)?{c.step()?;let v_name_59=Cell::new(U);store(&v_name_59,elem);'v_loop_58_next: {{

if c.truth(B(!c.truth(c.method(c.global("Object"),S("hasOwn"),&[c.load("m_steelseries_aerox_3_wireless_gen2",super::m_steelseries_aerox_3_wireless_gen2::init,"AEROX3_WIRELESS_GEN2_BUTTONS")?,v_name_59.get()])?))){{

return Err(c.new_(c.load("m_steelseries_aerox_3_wireless_gen2",super::m_steelseries_aerox_3_wireless_gen2::init,"Aerox3WirelessGen2ProtocolError")?,&[c.concat(&[S("Unknown SteelSeries Aerox 3 Wireless Gen 2 button \""),v_name_59.get(),S("\".")])])?);
}}
}}}}
store(&v_names_56,c.method(c.global("Object"),S("keys"),&[c.load("m_steelseries_aerox_3_wireless_gen2",super::m_steelseries_aerox_3_wireless_gen2::init,"AEROX3_WIRELESS_GEN2_BUTTONS")?])?);
store(&v_packet_57,c.method(c.new_(c.global("Array"),&[D(c.num(c.get(v_names_56.get(),S("length"))?)*c.num(c.load("m_steelseries_aerox_3_wireless_gen2",super::m_steelseries_aerox_3_wireless_gen2::init,"BUTTON_FIELD_LENGTH")?))])?,S("fill"),&[D(0.0)])?);
{'v_loop_60: for elem in c.items(c.method(c.global("Object"),S("entries"),&[v_mapping_54.get()])?)?{c.step()?;let v_name_61=Cell::new(U);
let v_action_62=Cell::new(U);let v_v_63=elem;store(&v_name_61,c.get(v_v_63,D(0.0))?);store(&v_action_62,c.get(v_v_63,D(1.0))?);'v_loop_60_next: {{
let v_offset_64=Cell::new(U);
let v_v_65=c.get(c.load("m_steelseries_aerox_3_wireless_gen2",super::m_steelseries_aerox_3_wireless_gen2::init,"AEROX3_WIRELESS_GEN2_BUTTONS")?,v_name_61.get())?;store(&v_offset_64,c.get(v_v_65,S("offset"))?);
'v_switch_66:{let disc=c.get(v_action_62.get(),S("type"))?;let start=if c.eq(disc,S("button")){0}else if c.eq(disc,S("disabled")){1}else if c.eq(disc,S("dpiSwitch")){2}else if c.eq(disc,S("keyboard")){3}else if c.eq(disc,S("multimedia")){4}else {5};if start<=0 {{

if c.truth(B(!c.truth(c.method(c.global("Object"),S("hasOwn"),&[c.load("m_steelseries_aerox_3_wireless_gen2",super::m_steelseries_aerox_3_wireless_gen2::init,"AEROX3_WIRELESS_GEN2_BUTTONS")?,c.get(v_action_62.get(),S("target"))?])?))){{

return Err(c.new_(c.load("m_steelseries_aerox_3_wireless_gen2",super::m_steelseries_aerox_3_wireless_gen2::init,"Aerox3WirelessGen2ProtocolError")?,&[c.concat(&[S("Unknown SteelSeries Aerox 3 Wireless Gen 2 button \""),c.get(v_action_62.get(),S("target"))?,S("\".")])])?);
}}
let _={let obj=v_packet_57.get();let key=v_offset_64.get();c.set(obj,key,c.get(c.get(c.load("m_steelseries_aerox_3_wireless_gen2",super::m_steelseries_aerox_3_wireless_gen2::init,"AEROX3_WIRELESS_GEN2_BUTTONS")?,c.get(v_action_62.get(),S("target"))?)?,S("id"))?)?};
break 'v_switch_66;
}}
if start<=1 {{

let _={let obj=v_packet_57.get();let key=v_offset_64.get();c.set(obj,key,c.load("m_steelseries_aerox_3_wireless_gen2",super::m_steelseries_aerox_3_wireless_gen2::init,"BUTTON_DISABLE")?)?};
break 'v_switch_66;
}}
if start<=2 {{

let _={let obj=v_packet_57.get();let key=v_offset_64.get();c.set(obj,key,c.load("m_steelseries_aerox_3_wireless_gen2",super::m_steelseries_aerox_3_wireless_gen2::init,"BUTTON_DPI_SWITCH")?)?};
break 'v_switch_66;
}}
if start<=3 {{

let _={let obj=v_packet_57.get();let key=v_offset_64.get();c.set(obj,key,c.load("m_steelseries_aerox_3_wireless_gen2",super::m_steelseries_aerox_3_wireless_gen2::init,"BUTTON_KEYBOARD")?)?};
let _={let obj=v_packet_57.get();let key=c.add(v_offset_64.get(),D(1.0));c.set(obj,key,c.call(c.load("m_steelseries_aerox_3_wireless_gen2",super::m_steelseries_aerox_3_wireless_gen2::init,"encodeKeyCode")?,U,&[c.get(v_action_62.get(),S("code"))?,S("Keyboard scan")])?)?};
break 'v_switch_66;
}}
if start<=4 {{

let _={let obj=v_packet_57.get();let key=v_offset_64.get();c.set(obj,key,c.load("m_steelseries_aerox_3_wireless_gen2",super::m_steelseries_aerox_3_wireless_gen2::init,"BUTTON_MULTIMEDIA")?)?};
let _={let obj=v_packet_57.get();let key=c.add(v_offset_64.get(),D(1.0));c.set(obj,key,c.call(c.load("m_steelseries_aerox_3_wireless_gen2",super::m_steelseries_aerox_3_wireless_gen2::init,"encodeKeyCode")?,U,&[c.get(v_action_62.get(),S("code"))?,S("Multimedia key")])?)?};
break 'v_switch_66;
}}
if start<=5 {{

return Err(c.new_(c.load("m_steelseries_aerox_3_wireless_gen2",super::m_steelseries_aerox_3_wireless_gen2::init,"Aerox3WirelessGen2ProtocolError")?,&[S("Unsupported SteelSeries Aerox 3 Wireless Gen 2 button action.")])?);
}}}
}}}}
return Ok(c.new_(c.global("Uint8Array"),&[c.list(&{let mut v_v_67=Vec::new();v_v_67.extend(c.items(c.call(c.load("m_steelseries_aerox_3_wireless_gen2",super::m_steelseries_aerox_3_wireless_gen2::init,"frame")?,U,&[c.get(c.load("m_steelseries_aerox_3_wireless_gen2",super::m_steelseries_aerox_3_wireless_gen2::init,"AEROX3_WIRELESS_GEN2_COMMAND")?,S("buttonsMapping"))?,v_wireless_55.get()])?)?);v_v_67.extend(c.items(v_packet_57.get())?);v_v_67})])?);
}
Ok(U)
}
