// Native Rust port of @openmouse/protocol 0.92.0. AGPL-3.0-or-later. See tools/translate.mjs.
// redragon/m724.js
use crate::*;
pub(super) fn init(c:&Ctx)->R{
let this=U;
c.define("m_redragon_m724","redragonM724EncodeDpi",c.func(v_redragonM724EncodeDpi_1,false,None,&[]));
c.define("m_redragon_m724","redragonM724DecodeDpi",c.func(v_redragonM724DecodeDpi_4,false,None,&[]));
c.define("m_redragon_m724","redragonM724LightingAddress",c.func(v_redragonM724LightingAddress_9,false,None,&[]));
c.define("m_redragon_m724","redragonM724EffectForBlock",c.func(v_redragonM724EffectForBlock_11,false,None,&[]));
c.define("m_redragon_m724","REDRAGON_M724_PRODUCT_ID",D(64634.0));
c.define("m_redragon_m724","M724_CODES",c.list(&[D(4.0),D(6.0),D(9.0),D(11.0),D(13.0),D(15.0),D(18.0),D(20.0),D(22.0),D(24.0),D(27.0),D(29.0),D(31.0),D(33.0),D(36.0),D(38.0),D(40.0),D(43.0),D(45.0),D(47.0),D(49.0),D(52.0),D(54.0),D(56.0),D(58.0),D(61.0),D(63.0),D(65.0),D(67.0),D(70.0),D(72.0),D(74.0),D(77.0),D(79.0),D(81.0),D(83.0),D(86.0),D(88.0),D(90.0),D(92.0),D(95.0),D(97.0),D(99.0),D(102.0),D(104.0),D(106.0),D(108.0),D(111.0),D(113.0),D(115.0),D(117.0),D(120.0),D(122.0),D(124.0),D(127.0),D(129.0),D(131.0),D(133.0),D(135.0),D(138.0),D(140.0)]));
c.define("m_redragon_m724","REDRAGON_M724_DPI_LABELS",c.list(&{let mut v_v_16=Vec::new();v_v_16.extend(c.items(c.method(c.load("m_redragon_m724",super::m_redragon_m724::init,"M724_CODES")?,S("map"),&[c.func(v_callback_17,false,Some(this),&[])])?)?);v_v_16.extend(c.items(c.method(c.global("Array"),S("from"),&[c.obj(&[(S("length"),D(31.0))]),c.func(v_callback_20,false,Some(this),&[])])?)?);v_v_16}));
c.define("m_redragon_m724","REDRAGON_M724_LIGHTING_BASE",D(1096.0));
c.define("m_redragon_m724","REDRAGON_M724_LIGHTING_BLOCK_LENGTH",D(8.0));
c.define("m_redragon_m724","REDRAGON_M724_EFFECTS",c.literal("[{\"name\":\"Static\",\"mode\":1,\"kind\":1,\"color\":true,\"speed\":false},{\"name\":\"Breathing single\",\"mode\":2,\"kind\":1,\"color\":true,\"speed\":true},{\"name\":\"Breathing random\",\"mode\":2,\"kind\":3,\"color\":false,\"speed\":true},{\"name\":\"Spectrum\",\"mode\":3,\"kind\":1,\"color\":false,\"speed\":true},{\"name\":\"Wave\",\"mode\":5,\"kind\":1,\"color\":false,\"speed\":true},{\"name\":\"Single Flash\",\"mode\":4,\"kind\":1,\"color\":true,\"speed\":true},{\"name\":\"Off\",\"mode\":0,\"kind\":0,\"color\":false,\"speed\":false}]")?);
c.define("m_redragon_m724","REDRAGON_M724_LIFT_OFF_ADDRESS",D(42.0));
c.define("m_redragon_m724","REDRAGON_M724_BUTTON_ACTIONS",c.list(&{let mut v_v_23=Vec::new();v_v_23.extend(c.items(c.method(c.load("m_redragon_m612",super::m_redragon_m612::init,"REDRAGON_M612_BUTTON_ACTIONS")?,S("map"),&[c.func(v_callback_24,false,Some(this),&[])])?)?);v_v_23.push(c.list(&[S("Play/Pause"),c.list(&[D(142.0),D(1.0),D(205.0)])]));v_v_23.push(c.list(&[S("Stop"),c.list(&[D(142.0),D(1.0),D(183.0)])]));v_v_23.push(c.list(&[S("Previous track"),c.list(&[D(142.0),D(1.0),D(182.0)])]));v_v_23.push(c.list(&[S("Next track"),c.list(&[D(142.0),D(1.0),D(181.0)])]));v_v_23.push(c.list(&[S("Volume up"),c.list(&[D(142.0),D(1.0),D(233.0)])]));v_v_23.push(c.list(&[S("Volume down"),c.list(&[D(142.0),D(1.0),D(234.0)])]));v_v_23.push(c.list(&[S("Mute"),c.list(&[D(142.0),D(1.0),D(226.0)])]));v_v_23}));
c.define("m_redragon_m724","REDRAGON_M724_MODEL",c.obj(&[(S("model"),S("M724")),
(S("productId"),c.load("m_redragon_m724",super::m_redragon_m724::init,"REDRAGON_M724_PRODUCT_ID")?),
(S("dpi"),c.obj(&[(S("labels"),c.load("m_redragon_m724",super::m_redragon_m724::init,"REDRAGON_M724_DPI_LABELS")?),
(S("step"),D(100.0)),
(S("encode"),c.load("m_redragon_m724",super::m_redragon_m724::init,"redragonM724EncodeDpi")?),
(S("decode"),c.load("m_redragon_m724",super::m_redragon_m724::init,"redragonM724DecodeDpi")?)])),
(S("buttons"),{let v_obj_28=c.obj(&[]);c.set(v_obj_28,S("names"),c.list(&[S("Left"),S("Right"),S("Wheel click"),S("Side front"),S("Side rear"),S("DPI button"),S("Profile button"),S("Wheel up"),S("Wheel down")]))?;
c.set(v_obj_28,S("offsets"),c.list(&[D(0.0),D(4.0),D(8.0),D(12.0),D(16.0),D(20.0),D(24.0),D(40.0),D(44.0)]))?;
c.copy(v_obj_28,c.call(c.load("m_redragon_holtek",super::m_redragon_holtek::init,"redragonButtonCodec")?,U,&[S("M724"),c.load("m_redragon_m724",super::m_redragon_m724::init,"REDRAGON_M724_BUTTON_ACTIONS")?,c.list(&[c.load("m_redragon_holtek",super::m_redragon_holtek::init,"REDRAGON_SINGLE_KEY_ACTION")?,D(0.0)])])?)?;v_obj_28}),
(S("lighting"),S("profile")),
(S("liftOffAddress"),c.load("m_redragon_m724",super::m_redragon_m724::init,"REDRAGON_M724_LIFT_OFF_ADDRESS")?)]));
Ok(U)
}
// redragonM724EncodeDpi @ 30
fn v_redragonM724EncodeDpi_1(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_dpi_2=Cell::new(U);
store(&v_dpi_2,arg(args,0));
{
let v_label_3=Cell::new(U);
store(&v_label_3,c.get(c.load("m_redragon_m724",super::m_redragon_m724::init,"REDRAGON_M724_DPI_LABELS")?,c.call(c.load("m_redragon_holtek",super::m_redragon_holtek::init,"redragonNearestDpiPosition")?,U,&[c.load("m_redragon_m724",super::m_redragon_m724::init,"REDRAGON_M724_DPI_LABELS")?,v_dpi_2.get(),S("M724")])?)?);
return Ok({if c.truth(B(c.cmp(v_label_3.get(),D(6200.0))<=0.0)){c.obj(&[(S("dpi"),v_label_3.get()),
(S("value"),c.get(c.load("m_redragon_m724",super::m_redragon_m724::init,"M724_CODES")?,D(c.num(D(c.num(v_label_3.get())/c.num(D(100.0))))-c.num(D(2.0))))?),
(S("range"),D(0.0))])}else{c.obj(&[(S("dpi"),v_label_3.get()),
(S("value"),c.get(c.load("m_redragon_m724",super::m_redragon_m724::init,"M724_CODES")?,D(c.num(D(c.num(v_label_3.get())/c.num(D(200.0))))-c.num(D(2.0))))?),
(S("range"),D(1.0))])}});
}
Ok(U)
}
// redragonM724DecodeDpi @ 37
fn v_redragonM724DecodeDpi_4(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_value_5=Cell::new(U);
let v_range_6=Cell::new(U);
store(&v_value_5,arg(args,0));
store(&v_range_6,arg(args,1));
{
let v_scale_7=Cell::new(U);
let v_index_8=Cell::new(U);
store(&v_scale_7,{if c.truth(B(c.eq(v_range_6.get(),D(1.0)))){D(2.0)}else{D(1.0)}});
store(&v_index_8,c.method(c.load("m_redragon_m724",super::m_redragon_m724::init,"M724_CODES")?,S("indexOf"),&[v_value_5.get()])?);
if c.truth(B(c.cmp(v_index_8.get(),D(0.0))>=0.0)){return Ok(D(c.num(D(c.num(c.add(v_index_8.get(),D(2.0)))*c.num(D(100.0))))*c.num(v_scale_7.get())));}
return Ok(D(c.num(c.method(c.global("Math"),S("round"),&[D(c.num(D(c.num(D(c.num(D(c.num(v_value_5.get())*c.num(v_scale_7.get())))*c.num(D(400.0))))/c.num(D(9.0))))/c.num(D(10.0)))])?)*c.num(D(10.0))));
}
Ok(U)
}
// redragonM724LightingAddress @ 65
fn v_redragonM724LightingAddress_9(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_profile_10=Cell::new(U);
store(&v_profile_10,arg(args,0));
{

if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_profile_10.get()])?));if !c.truth(left){B(c.cmp(v_profile_10.get(),D(0.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_profile_10.get(),D(4.0))>0.0)}else{left}}){return Err(c.new_(c.global("Error"),&[c.concat(&[S("Redragon M724 profile "),v_profile_10.get(),S(" is outside 0-4.")])])?);}
return Ok(c.add(c.load("m_redragon_m724",super::m_redragon_m724::init,"REDRAGON_M724_LIGHTING_BASE")?,D(c.num(c.load("m_redragon_m724",super::m_redragon_m724::init,"REDRAGON_M724_LIGHTING_BLOCK_LENGTH")?)*c.num(v_profile_10.get()))));
}
Ok(U)
}
// callback @ 73
fn v_callback_14(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_mode_13=caps[0];
let v_block_12=caps[1];
let v_info_15=Cell::new(U);
store(&v_info_15,arg(args,0));
Ok({let left=B(c.eq(c.get(v_info_15.get(),S("mode"))?,c.val(v_mode_13)));if c.truth(left){{let left=B(!c.eq(c.val(v_mode_13),D(2.0)));if !c.truth(left){B(c.eq(c.get(v_info_15.get(),S("kind"))?,c.get(c.val(v_block_12),D(6.0))?))}else{left}}}else{left}})
}
// redragonM724EffectForBlock @ 71
fn v_redragonM724EffectForBlock_11(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_block_12=c.slot(U);
c.assign(v_block_12,arg(args,0));
{
let v_mode_13=c.slot(U);
c.assign(v_mode_13,c.get(c.val(v_block_12),D(4.0))?);
return Ok(c.method(c.load("m_redragon_m724",super::m_redragon_m724::init,"REDRAGON_M724_EFFECTS")?,S("find"),&[c.func(v_callback_14,false,Some(this),&[v_mode_13,v_block_12])])?);
}
Ok(U)
}
// callback @ 26
fn v_callback_17(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v___18=Cell::new(U);
let v_index_19=Cell::new(U);
store(&v___18,arg(args,0));
store(&v_index_19,arg(args,1));
Ok(D(c.num(c.add(v_index_19.get(),D(2.0)))*c.num(D(100.0))))
}
// callback @ 27
fn v_callback_20(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v___21=Cell::new(U);
let v_index_22=Cell::new(U);
store(&v___21,arg(args,0));
store(&v_index_22,arg(args,1));
Ok(c.add(D(6400.0),D(c.num(v_index_22.get())*c.num(D(200.0)))))
}
// callback @ 83
fn v_callback_24(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_name_25=Cell::new(U);
let v_bytes_26=Cell::new(U);
let v_v_27=arg(args,0);store(&v_name_25,c.get(v_v_27,D(0.0))?);store(&v_bytes_26,c.get(v_v_27,D(1.0))?);
Ok({if c.truth(B(c.eq(v_name_25.get(),S("Lighting effect cycle")))){c.list(&[v_name_25.get(),c.list(&[D(155.0),D(4.0)])])}else{c.list(&[v_name_25.get(),v_bytes_26.get()])}})
}
