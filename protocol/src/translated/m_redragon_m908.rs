// Native Rust port of @openmouse/protocol 0.92.0. AGPL-3.0-or-later. See tools/translate.mjs.
// redragon/m908.js
use crate::*;
pub(super) fn init(c:&Ctx)->R{
let this=U;
c.define("m_redragon_m908","redragonM908EncodeDpi",c.func(v_redragonM908EncodeDpi_1,false,None,&[]));
c.define("m_redragon_m908","REDRAGON_M908_PRODUCT_ID",D(64589.0));
c.define("m_redragon_m908","REDRAGON_M908_REPLY_ADDRESS_BASE",D(96.0));
c.define("m_redragon_m908","REDRAGON_M908_BUTTON_OFFSETS",c.list(&[D(0.0),D(4.0),D(8.0),D(12.0),D(16.0),D(20.0),D(24.0),D(28.0),D(32.0),D(36.0),D(40.0),D(44.0),D(48.0),D(52.0),D(56.0),D(60.0),D(64.0),D(68.0),D(88.0),D(92.0)]));
c.define("m_redragon_m908","REDRAGON_M908_BUTTON_NAMES",c.list(&[S("Left"),S("Right"),S("Wheel click"),S("Fire"),S("DPI up"),S("DPI down"),S("Side 1"),S("Side 2"),S("Side 3"),S("Side 4"),S("Side 5"),S("Side 6"),S("Side 7"),S("Side 8"),S("Side 9"),S("Side 10"),S("Side 11"),S("Side 12"),S("Wheel up"),S("Wheel down")]));
c.define("m_redragon_m908","REDRAGON_M908_BUTTON_ACTIONS",c.list(&{let mut v_v_4=Vec::new();v_v_4.extend(c.items(c.method(c.load("m_redragon_m612",super::m_redragon_m612::init,"REDRAGON_M612_BUTTON_ACTIONS")?,S("filter"),&[c.func(v_callback_5,false,Some(this),&[])])?)?);v_v_4.push(c.list(&[S("Volume up"),c.list(&[D(142.0),D(1.0),D(233.0)])]));v_v_4.push(c.list(&[S("Volume down"),c.list(&[D(142.0),D(1.0),D(234.0)])]));v_v_4.push(c.list(&[S("Mute"),c.list(&[D(142.0),D(1.0),D(226.0)])]));v_v_4.push(c.list(&[S("Play/pause"),c.list(&[D(142.0),D(1.0),D(205.0)])]));v_v_4.push(c.list(&[S("Next track"),c.list(&[D(142.0),D(1.0),D(181.0)])]));v_v_4.push(c.list(&[S("Previous track"),c.list(&[D(142.0),D(1.0),D(182.0)])]));v_v_4.push(c.list(&[S("Disabled"),c.list(&[])]));v_v_4}));
c.define("m_redragon_m908","M908_BUTTONS",c.call(c.load("m_redragon_holtek",super::m_redragon_holtek::init,"redragonButtonCodec")?,U,&[S("M908"),c.load("m_redragon_m908",super::m_redragon_m908::init,"REDRAGON_M908_BUTTON_ACTIONS")?,c.list(&[c.load("m_redragon_holtek",super::m_redragon_holtek::init,"REDRAGON_SINGLE_KEY_ACTION")?,D(0.0)])])?);
c.define("m_redragon_m908","REDRAGON_M908_BUTTON_OPTIONS",c.get(c.load("m_redragon_m908",super::m_redragon_m908::init,"M908_BUTTONS")?,S("options"))?);
c.define("m_redragon_m908","redragonM908EncodeButtonAction",c.get(c.load("m_redragon_m908",super::m_redragon_m908::init,"M908_BUTTONS")?,S("encode"))?);
c.define("m_redragon_m908","redragonM908DecodeButtonAction",c.get(c.load("m_redragon_m908",super::m_redragon_m908::init,"M908_BUTTONS")?,S("decode"))?);
c.define("m_redragon_m908","REDRAGON_M908_EFFECTS",c.literal("[{\"name\":\"Static\",\"mode\":1,\"kind\":2,\"color\":true,\"animated\":false},{\"name\":\"Breathing single\",\"mode\":1,\"kind\":4,\"color\":true,\"animated\":true},{\"name\":\"Spectrum\",\"mode\":1,\"kind\":8,\"color\":false,\"animated\":true},{\"name\":\"Single Flash\",\"mode\":1,\"kind\":16,\"color\":false,\"animated\":true},{\"name\":\"Wave\",\"mode\":2,\"kind\":0,\"color\":false,\"animated\":true},{\"name\":\"Chase\",\"mode\":6,\"kind\":0,\"color\":false,\"animated\":true},{\"name\":\"Reactive\",\"mode\":7,\"kind\":0,\"color\":false,\"animated\":true},{\"name\":\"Off\",\"mode\":0,\"kind\":0,\"color\":false,\"animated\":false}]")?);
c.define("m_redragon_m908","REDRAGON_M908_LIGHTING_SPEED",D(4.0));
c.define("m_redragon_m908","REDRAGON_M908_LIGHTING_BYTE7",D(2.0));
c.define("m_redragon_m908","REDRAGON_M908_MODEL",c.obj(&[(S("model"),S("M908")),
(S("productId"),c.load("m_redragon_m908",super::m_redragon_m908::init,"REDRAGON_M908_PRODUCT_ID")?),
(S("replyAddressBase"),c.load("m_redragon_m908",super::m_redragon_m908::init,"REDRAGON_M908_REPLY_ADDRESS_BASE")?),
(S("dpi"),c.obj(&[(S("labels"),c.load("m_redragon_m724",super::m_redragon_m724::init,"REDRAGON_M724_DPI_LABELS")?),
(S("step"),D(100.0)),
(S("encode"),c.load("m_redragon_m908",super::m_redragon_m908::init,"redragonM908EncodeDpi")?),
(S("decode"),c.load("m_redragon_m724",super::m_redragon_m724::init,"redragonM724DecodeDpi")?)])),
(S("buttons"),{let v_obj_8=c.obj(&[]);c.set(v_obj_8,S("names"),c.load("m_redragon_m908",super::m_redragon_m908::init,"REDRAGON_M908_BUTTON_NAMES")?)?;
c.set(v_obj_8,S("offsets"),c.load("m_redragon_m908",super::m_redragon_m908::init,"REDRAGON_M908_BUTTON_OFFSETS")?)?;
c.copy(v_obj_8,c.load("m_redragon_m908",super::m_redragon_m908::init,"M908_BUTTONS")?)?;v_obj_8}),
(S("lighting"),S("profileEffects")),
(S("profileEffects"),c.obj(&[(S("effects"),c.load("m_redragon_m908",super::m_redragon_m908::init,"REDRAGON_M908_EFFECTS")?),
(S("defaultSpeed"),c.load("m_redragon_m908",super::m_redragon_m908::init,"REDRAGON_M908_LIGHTING_SPEED")?),
(S("fixedByte7"),c.load("m_redragon_m908",super::m_redragon_m908::init,"REDRAGON_M908_LIGHTING_BYTE7")?)]))]));
Ok(U)
}
// redragonM908EncodeDpi @ 38
fn v_redragonM908EncodeDpi_1(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_dpi_2=Cell::new(U);
store(&v_dpi_2,arg(args,0));
{
let v_labels_3=Cell::new(U);
store(&v_labels_3,c.load("m_redragon_m724",super::m_redragon_m724::init,"REDRAGON_M724_DPI_LABELS")?);
if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_dpi_2.get()])?));if !c.truth(left){B(c.cmp(v_dpi_2.get(),c.get(v_labels_3.get(),D(0.0))?)<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_dpi_2.get(),c.get(v_labels_3.get(),D(c.num(c.get(v_labels_3.get(),S("length"))?)-c.num(D(1.0))))?)>0.0)}else{left}}){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("Redragon M908 DPI "),v_dpi_2.get(),S(" is outside "),c.get(v_labels_3.get(),D(0.0))?,S("-"),c.get(v_labels_3.get(),D(c.num(c.get(v_labels_3.get(),S("length"))?)-c.num(D(1.0))))?,S(".")])])?);
}}
return Ok(c.call(c.load("m_redragon_m724",super::m_redragon_m724::init,"redragonM724EncodeDpi")?,U,&[v_dpi_2.get()])?);
}
Ok(U)
}
// callback @ 63
fn v_callback_5(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_name_6=Cell::new(U);
let v_v_7=arg(args,0);store(&v_name_6,c.get(v_v_7,D(0.0))?);
Ok(B(!c.eq(v_name_6.get(),S("Disabled"))))
}
