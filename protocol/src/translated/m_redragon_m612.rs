// Native Rust port of @openmouse/protocol 0.92.0. AGPL-3.0-or-later. See tools/translate.mjs.
// redragon/m612.js
use crate::*;
pub(super) fn init(c:&Ctx)->R{
let this=U;
c.define("m_redragon_m612","redragonM612DpiCodeAt",c.func(v_redragonM612DpiCodeAt_1,false,None,&[]));
c.define("m_redragon_m612","redragonM612EncodeDpi",c.func(v_redragonM612EncodeDpi_3,false,None,&[]));
c.define("m_redragon_m612","redragonM612DecodeDpi",c.func(v_redragonM612DecodeDpi_7,false,None,&[]));
c.define("m_redragon_m612","redragonM612EffectForBit",c.func(v_redragonM612EffectForBit_12,false,None,&[]));
c.define("m_redragon_m612","redragonM612ButtonAddress",c.func(v_redragonM612ButtonAddress_16,false,None,&[]));
c.define("m_redragon_m612","REDRAGON_M612_PRODUCT_ID",D(64609.0));
c.define("m_redragon_m612","REDRAGON_M612_ACTIVE_PROFILE_ADDRESS",c.load("m_redragon_holtek",super::m_redragon_holtek::init,"REDRAGON_ACTIVE_PROFILE_ADDRESS")?);
c.define("m_redragon_m612","REDRAGON_M612_POLL_ADDRESS",c.load("m_redragon_holtek",super::m_redragon_holtek::init,"REDRAGON_POLL_ADDRESS")?);
c.define("m_redragon_m612","REDRAGON_M612_POLL_LENGTH",D(6.0));
c.define("m_redragon_m612","REDRAGON_M612_PROFILE_BASES",c.load("m_redragon_holtek",super::m_redragon_holtek::init,"REDRAGON_PROFILE_BASES")?);
c.define("m_redragon_m612","REDRAGON_M612_STAGE_COUNT",c.load("m_redragon_holtek",super::m_redragon_holtek::init,"REDRAGON_STAGE_COUNT")?);
c.define("m_redragon_m612","REDRAGON_M612_SLOT_LENGTH",c.load("m_redragon_holtek",super::m_redragon_holtek::init,"REDRAGON_SLOT_LENGTH")?);
c.define("m_redragon_m612","REDRAGON_M612_PROFILE_COUNT",c.load("m_redragon_holtek",super::m_redragon_holtek::init,"REDRAGON_PROFILE_COUNT")?);
c.define("m_redragon_m612","REDRAGON_M612_PROFILE_SELECT_CODE",c.load("m_redragon_holtek",super::m_redragon_holtek::init,"REDRAGON_PROFILE_SELECT_CODE")?);
c.define("m_redragon_m612","REDRAGON_M612_BUTTON_BASES",c.load("m_redragon_holtek",super::m_redragon_holtek::init,"REDRAGON_BUTTON_BASES")?);
c.define("m_redragon_m612","REDRAGON_M612_BUTTON_LENGTH",c.load("m_redragon_holtek",super::m_redragon_holtek::init,"REDRAGON_BUTTON_LENGTH")?);
c.define("m_redragon_m612","REDRAGON_M612_KEY_ACTION",c.load("m_redragon_holtek",super::m_redragon_holtek::init,"REDRAGON_KEY_ACTION")?);
c.define("m_redragon_m612","REDRAGON_M612_DPI_LABELS",c.literal("[500,570,600,640,680,700,760,800,830,870,900,950,980,1000,1060,1100,1140,1170,1200,1250,1300,1330,1360,1400,1440,1480,1500,1550,1600,1630,1670,1700,1740,1780,1800,1860,1900,1930,1970,2000,2050,2090,2100,2160,2200,2240,2280,2300,2350,2400,2430,2470,2500,2540,2580,2600,2660,2700,2730,2770,2800,2850,2880,2900,2960,3000,3040,3070,3100,3150,3200,3230,3260,3300,3340,3380,3400,3450,3500,3530,3570,3600,3640,3680,3700,3760,3800,3830,3870,3900,3950,3990,4000,4100,4180,4250,4330,4400,4480,4560,4630,4700,4780,4860,4940,5000,5100,5160,5240,5300,5400,5470,5540,5600,5700,5770,5850,5900,6000,6080,6150,6230,6300,6380,6460,6530,6600,6680,6760,6840,6900,7000,7060,7140,7200,7300,7370,7440,7500,7600,7670,7750,7800,7900,7980,8000]")?);
c.define("m_redragon_m612","M612_RANGE1_FIRST_POSITION",D(93.0));
c.define("m_redragon_m612","redragonM612SlotAddress",c.load("m_redragon_holtek",super::m_redragon_holtek::init,"redragonSlotAddress")?);
c.define("m_redragon_m612","REDRAGON_M612_LIGHTING_EFFECT_ADDRESS",D(1094.0));
c.define("m_redragon_m612","REDRAGON_M612_EFFECTS",c.literal("[{\"effect\":\"wave\",\"bit\":1,\"block\":1096,\"color\":false,\"speed\":true},{\"effect\":\"spectrumBreathing\",\"bit\":2,\"block\":1104,\"color\":false,\"speed\":true},{\"effect\":\"breathing\",\"bit\":4,\"block\":1112,\"color\":true,\"speed\":true},{\"effect\":\"flash\",\"bit\":8,\"block\":1120,\"color\":true,\"speed\":true},{\"effect\":\"static\",\"bit\":16,\"block\":1128,\"color\":true,\"speed\":false},{\"effect\":\"off\",\"bit\":32,\"block\":null,\"color\":false,\"speed\":false}]")?);
c.define("m_redragon_m612","REDRAGON_M612_LIGHTING_BLOCK_LENGTH",D(8.0));
c.define("m_redragon_m612","REDRAGON_M612_LIGHTING_SPEEDS",D(8.0));
c.define("m_redragon_m612","REDRAGON_M612_LIGHTING_BRIGHTNESS_LEVELS",D(3.0));
c.define("m_redragon_m612","REDRAGON_M612_BUTTON_OFFSETS",c.list(&[D(0.0),D(4.0),D(8.0),D(12.0),D(16.0),D(20.0),D(24.0),D(28.0),D(32.0),D(40.0),D(44.0)]));
c.define("m_redragon_m612","REDRAGON_M612_BUTTON_ACTIONS",c.literal("[[\"Left click\",[129]],[\"Right click\",[130]],[\"Middle click\",[131]],[\"Back\",[132]],[\"Forward\",[133]],[\"Scroll up\",[139]],[\"Scroll down\",[140]],[\"Rapid fire\",[153,129,3]],[\"DPI cycle\",[136]],[\"DPI up\",[138]],[\"DPI down\",[137]],[\"Profile cycle\",[141]],[\"Profile up\",[148]],[\"Profile down\",[149]],[\"Polling rate up\",[151]],[\"Polling rate down\",[152]],[\"Lighting effect cycle\",[155,8]],[\"Disabled\",[]]]")?);
c.define("m_redragon_m612","M612_BUTTONS",c.call(c.load("m_redragon_holtek",super::m_redragon_holtek::init,"redragonButtonCodec")?,U,&[S("M612"),c.load("m_redragon_m612",super::m_redragon_m612::init,"REDRAGON_M612_BUTTON_ACTIONS")?])?);
c.define("m_redragon_m612","REDRAGON_M612_BUTTON_OPTIONS",c.get(c.load("m_redragon_m612",super::m_redragon_m612::init,"M612_BUTTONS")?,S("options"))?);
c.define("m_redragon_m612","redragonM612EncodeButtonAction",c.get(c.load("m_redragon_m612",super::m_redragon_m612::init,"M612_BUTTONS")?,S("encode"))?);
c.define("m_redragon_m612","redragonM612DecodeButtonAction",c.get(c.load("m_redragon_m612",super::m_redragon_m612::init,"M612_BUTTONS")?,S("decode"))?);
c.define("m_redragon_m612","REDRAGON_M612_MODEL",c.obj(&[(S("model"),S("M612")),
(S("productId"),c.load("m_redragon_m612",super::m_redragon_m612::init,"REDRAGON_M612_PRODUCT_ID")?),
(S("dpi"),c.obj(&[(S("labels"),c.load("m_redragon_m612",super::m_redragon_m612::init,"REDRAGON_M612_DPI_LABELS")?),
(S("step"),D(10.0)),
(S("encode"),c.load("m_redragon_m612",super::m_redragon_m612::init,"redragonM612EncodeDpi")?),
(S("decode"),c.load("m_redragon_m612",super::m_redragon_m612::init,"redragonM612DecodeDpi")?)])),
(S("buttons"),{let v_obj_21=c.obj(&[]);c.set(v_obj_21,S("names"),c.list(&[S("Left (1)"),S("Right (2)"),S("Wheel click (3)"),S("Fire (4)"),S("Button 5"),S("Button 6"),S("Button 7"),S("Button 8"),S("Button 9"),S("Wheel up"),S("Wheel down")]))?;
c.set(v_obj_21,S("offsets"),c.load("m_redragon_m612",super::m_redragon_m612::init,"REDRAGON_M612_BUTTON_OFFSETS")?)?;
c.copy(v_obj_21,c.load("m_redragon_m612",super::m_redragon_m612::init,"M612_BUTTONS")?)?;v_obj_21}),
(S("lighting"),S("effect"))]));
Ok(U)
}
// redragonM612DpiCodeAt @ 54
fn v_redragonM612DpiCodeAt_1(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_position_2=Cell::new(U);
store(&v_position_2,arg(args,0));
{

if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_position_2.get()])?));if !c.truth(left){B(c.cmp(v_position_2.get(),D(0.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_position_2.get(),c.get(c.load("m_redragon_m612",super::m_redragon_m612::init,"REDRAGON_M612_DPI_LABELS")?,S("length"))?)>=0.0)}else{left}}){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("Redragon M612 DPI position "),v_position_2.get(),S(" is outside 0-"),D(c.num(c.get(c.load("m_redragon_m612",super::m_redragon_m612::init,"REDRAGON_M612_DPI_LABELS")?,S("length"))?)-c.num(D(1.0))),S(".")])])?);
}}
return Ok({if c.truth(B(c.cmp(v_position_2.get(),c.load("m_redragon_m612",super::m_redragon_m612::init,"M612_RANGE1_FIRST_POSITION")?)<0.0)){c.obj(&[(S("value"),c.add(D(14.0),v_position_2.get())),
(S("range"),D(0.0))])}else{c.obj(&[(S("value"),D(c.num(v_position_2.get())-c.num(D(39.0)))),
(S("range"),D(1.0))])}});
}
Ok(U)
}
// redragonM612EncodeDpi @ 66
fn v_redragonM612EncodeDpi_3(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_dpi_4=Cell::new(U);
store(&v_dpi_4,arg(args,0));
{
let v_position_5=Cell::new(U);
store(&v_position_5,c.call(c.load("m_redragon_holtek",super::m_redragon_holtek::init,"redragonNearestDpiPosition")?,U,&[c.load("m_redragon_m612",super::m_redragon_m612::init,"REDRAGON_M612_DPI_LABELS")?,v_dpi_4.get(),S("M612")])?);
return Ok({let v_obj_6=c.obj(&[]);c.set(v_obj_6,S("dpi"),c.get(c.load("m_redragon_m612",super::m_redragon_m612::init,"REDRAGON_M612_DPI_LABELS")?,v_position_5.get())?)?;
c.copy(v_obj_6,c.call(c.load("m_redragon_m612",super::m_redragon_m612::init,"redragonM612DpiCodeAt")?,U,&[v_position_5.get()])?)?;v_obj_6});
}
Ok(U)
}
// redragonM612DecodeDpi @ 75
fn v_redragonM612DecodeDpi_7(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_value_8=Cell::new(U);
let v_range_9=Cell::new(U);
store(&v_value_8,arg(args,0));
store(&v_range_9,arg(args,1));
{
let v_position_10=Cell::new(U);
let v_inRange_11=Cell::new(U);
store(&v_position_10,{if c.truth(B(c.eq(v_range_9.get(),D(0.0)))){D(c.num(v_value_8.get())-c.num(D(14.0)))}else{{if c.truth(B(c.eq(v_range_9.get(),D(1.0)))){c.add(v_value_8.get(),D(39.0))}else{D(-c.num(D(1.0)))}}}});
store(&v_inRange_11,{if c.truth(B(c.eq(v_range_9.get(),D(0.0)))){B(c.cmp(v_position_10.get(),c.load("m_redragon_m612",super::m_redragon_m612::init,"M612_RANGE1_FIRST_POSITION")?)<0.0)}else{B(c.cmp(v_position_10.get(),c.load("m_redragon_m612",super::m_redragon_m612::init,"M612_RANGE1_FIRST_POSITION")?)>=0.0)}});
if c.truth({let left={let left=v_inRange_11.get();if c.truth(left){B(c.cmp(v_position_10.get(),D(0.0))>=0.0)}else{left}};if c.truth(left){B(c.cmp(v_position_10.get(),c.get(c.load("m_redragon_m612",super::m_redragon_m612::init,"REDRAGON_M612_DPI_LABELS")?,S("length"))?)<0.0)}else{left}}){{

return Ok(c.get(c.load("m_redragon_m612",super::m_redragon_m612::init,"REDRAGON_M612_DPI_LABELS")?,v_position_10.get())?);
}}
return Ok(D(c.num(c.method(c.global("Math"),S("round"),&[D(c.num(D(c.num(D(c.num(D(c.num(v_value_8.get())*c.num({if c.truth(B(c.eq(v_range_9.get(),D(1.0)))){D(2.0)}else{D(1.0)}})))*c.num(D(4000.0))))/c.num(D(106.0))))/c.num(D(10.0)))])?)*c.num(D(10.0))));
}
Ok(U)
}
// callback @ 102
fn v_callback_14(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_bit_13=caps[0];
let v_info_15=Cell::new(U);
store(&v_info_15,arg(args,0));
Ok(B(c.eq(c.get(v_info_15.get(),S("bit"))?,c.val(v_bit_13))))
}
// redragonM612EffectForBit @ 101
fn v_redragonM612EffectForBit_12(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_bit_13=c.slot(U);
c.assign(v_bit_13,arg(args,0));
{

return Ok(c.method(c.load("m_redragon_m612",super::m_redragon_m612::init,"REDRAGON_M612_EFFECTS")?,S("find"),&[c.func(v_callback_14,false,Some(this),&[v_bit_13])])?);
}
Ok(U)
}
// redragonM612ButtonAddress @ 111
fn v_redragonM612ButtonAddress_16(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_profile_17=Cell::new(U);
let v_slot_18=Cell::new(U);
store(&v_profile_17,arg(args,0));
store(&v_slot_18,arg(args,1));
{
let v_base_19=Cell::new(U);
let v_offset_20=Cell::new(U);
store(&v_base_19,c.get(c.load("m_redragon_m612",super::m_redragon_m612::init,"REDRAGON_M612_BUTTON_BASES")?,v_profile_17.get())?);
store(&v_offset_20,c.get(c.load("m_redragon_m612",super::m_redragon_m612::init,"REDRAGON_M612_BUTTON_OFFSETS")?,v_slot_18.get())?);
if c.truth(B(c.eq(v_base_19.get(),U))){return Err(c.new_(c.global("Error"),&[c.concat(&[S("Redragon M612 profile "),v_profile_17.get(),S(" is outside 0-4.")])])?);}
if c.truth(B(c.eq(v_offset_20.get(),U))){return Err(c.new_(c.global("Error"),&[c.concat(&[S("Redragon M612 button slot "),v_slot_18.get(),S(" is outside 0-10.")])])?);}
return Ok(c.add(v_base_19.get(),v_offset_20.get()));
}
Ok(U)
}
