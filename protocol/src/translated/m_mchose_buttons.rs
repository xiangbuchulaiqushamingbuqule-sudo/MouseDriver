// Native Rust port of @openmouse/protocol 0.92.0. AGPL-3.0-or-later. See tools/translate.mjs.
// mchose/buttons.js
use crate::*;
pub(super) fn init(c:&Ctx)->R{
let this=U;
c.define("m_mchose_buttons","mchoseFindButtonAction",c.func(v_mchoseFindButtonAction_1,false,None,&[]));
c.define("m_mchose_buttons","mchoseDescribeButton",c.func(v_mchoseDescribeButton_5,false,None,&[]));
c.define("m_mchose_buttons","mchoseDecodeButtons",c.func(v_mchoseDecodeButtons_11,false,None,&[]));
c.define("m_mchose_buttons","mchoseEncodeButton",c.func(v_mchoseEncodeButton_21,false,None,&[]));
c.define("m_mchose_buttons","mchoseEncodeReadButtonName",c.func(v_mchoseEncodeReadButtonName_25,false,None,&[]));
c.define("m_mchose_buttons","mchoseDecodeButtonName",c.func(v_mchoseDecodeButtonName_27,false,None,&[]));
c.define("m_mchose_buttons","MCHOSE_BUTTON_TYPE",c.obj(&[(S("default"),D(0.0)),
(S("mouse"),D(1.0)),
(S("keyboard"),D(2.0)),
(S("media"),D(3.0)),
(S("macro"),D(4.0)),
(S("dpi"),D(5.0)),
(S("system"),D(8.0)),
(S("disable"),D(9.0)),
(S("profile"),D(10.0))]));
c.define("m_mchose_buttons","MCHOSE_BUTTONS",c.list(&[S("Left"),S("Middle"),S("Right"),S("Forward"),S("Back"),S("DPI")]));
c.define("m_mchose_buttons","action",c.func(v_callback_33,false,Some(this),&[]));
c.define("m_mchose_buttons","mouse",c.call(c.load("m_mchose_buttons",super::m_mchose_buttons::init,"action")?,U,&[S("Mouse"),c.get(c.load("m_mchose_buttons",super::m_mchose_buttons::init,"MCHOSE_BUTTON_TYPE")?,S("mouse"))?])?);
c.define("m_mchose_buttons","key",c.call(c.load("m_mchose_buttons",super::m_mchose_buttons::init,"action")?,U,&[S("Keyboard"),c.get(c.load("m_mchose_buttons",super::m_mchose_buttons::init,"MCHOSE_BUTTON_TYPE")?,S("keyboard"))?])?);
c.define("m_mchose_buttons","media",c.call(c.load("m_mchose_buttons",super::m_mchose_buttons::init,"action")?,U,&[S("Media"),c.get(c.load("m_mchose_buttons",super::m_mchose_buttons::init,"MCHOSE_BUTTON_TYPE")?,S("media"))?])?);
c.define("m_mchose_buttons","dpi",c.call(c.load("m_mchose_buttons",super::m_mchose_buttons::init,"action")?,U,&[S("DPI"),c.get(c.load("m_mchose_buttons",super::m_mchose_buttons::init,"MCHOSE_BUTTON_TYPE")?,S("dpi"))?])?);
c.define("m_mchose_buttons","system",c.call(c.load("m_mchose_buttons",super::m_mchose_buttons::init,"action")?,U,&[S("System"),c.get(c.load("m_mchose_buttons",super::m_mchose_buttons::init,"MCHOSE_BUTTON_TYPE")?,S("system"))?])?);
c.define("m_mchose_buttons","profile",c.call(c.load("m_mchose_buttons",super::m_mchose_buttons::init,"action")?,U,&[S("Profile"),c.get(c.load("m_mchose_buttons",super::m_mchose_buttons::init,"MCHOSE_BUTTON_TYPE")?,S("profile"))?])?);
c.define("m_mchose_buttons","KEYS",c.literal("[[\"A\",1024],[\"B\",1280],[\"C\",1536],[\"D\",1792],[\"E\",2048],[\"F\",2304],[\"G\",2560],[\"H\",2816],[\"I\",3072],[\"J\",3328],[\"K\",3584],[\"L\",3840],[\"M\",4096],[\"N\",4352],[\"O\",4608],[\"P\",4864],[\"Q\",5120],[\"R\",5376],[\"S\",5632],[\"T\",5888],[\"U\",6144],[\"V\",6400],[\"W\",6656],[\"X\",6912],[\"Y\",7168],[\"Z\",7424],[\"1\",7680],[\"2\",7936],[\"3\",8192],[\"4\",8448],[\"5\",8704],[\"6\",8960],[\"7\",9216],[\"8\",9472],[\"9\",9728],[\"0\",9984],[\"F1\",14848],[\"F2\",15104],[\"F3\",15360],[\"F4\",15616],[\"F5\",15872],[\"F6\",16128],[\"F7\",16384],[\"F8\",16640],[\"F9\",16896],[\"F10\",17152],[\"F11\",17408],[\"F12\",17664],[\"Esc\",10496],[\"Tab\",11008],[\"Space\",11264],[\"Enter\",10240],[\"Backspace\",10752],[\"Delete\",19456],[\"Insert\",18688],[\"Home\",18944],[\"End\",19712],[\"Page Up\",19200],[\"Page Down\",19968],[\"Up\",20992],[\"Down\",20736],[\"Left\",20480],[\"Right\",20224],[\"Caps Lock\",14592],[\"Num Lock\",21248],[\"Scroll Lock\",18176],[\"Print Screen\",17920],[\"Pause\",18432],[\"Menu\",25856],[\"Left Ctrl\",57344],[\"Left Shift\",57600],[\"Left Alt\",57856],[\"Left Windows\",58112],[\"Right Ctrl\",58368],[\"Right Shift\",58624],[\"Right Alt\",58880],[\"Right Windows\",59136]]")?);
c.define("m_mchose_buttons","SHORTCUTS",c.literal("[[\"Ctrl + A\",66560],[\"Ctrl + C\",67072],[\"Ctrl + N\",69888],[\"Ctrl + O\",70144],[\"Ctrl + S\",71168],[\"Ctrl + T\",71424],[\"Ctrl + V\",71936],[\"Ctrl + W\",72192],[\"Ctrl + X\",72448],[\"Ctrl + Y\",72704],[\"Ctrl + Z\",72960],[\"Ctrl + Esc\",76032],[\"Ctrl + Shift + Esc\",207104],[\"Alt + Tab\",273152],[\"Alt + F4\",277760],[\"Alt + Esc\",272640],[\"Alt + Left\",282624],[\"Alt + Right\",282368],[\"Win + D\",526080],[\"Win + E\",526336],[\"Win + L\",528128],[\"Win + R\",529664],[\"Win + S\",529920],[\"Win + Tab\",535296]]")?);
c.define("m_mchose_buttons","MCHOSE_BUTTON_ACTIONS",c.list(&{let mut v_v_39=Vec::new();v_v_39.push(c.obj(&[(S("label"),S("Default")),
(S("type"),c.get(c.load("m_mchose_buttons",super::m_mchose_buttons::init,"MCHOSE_BUTTON_TYPE")?,S("default"))?),
(S("value"),D(0.0)),
(S("group"),S("Basic"))]));v_v_39.push(c.obj(&[(S("label"),S("Disabled")),
(S("type"),c.get(c.load("m_mchose_buttons",super::m_mchose_buttons::init,"MCHOSE_BUTTON_TYPE")?,S("disable"))?),
(S("value"),D(16777215.0)),
(S("group"),S("Basic"))]));v_v_39.push(c.call(c.load("m_mchose_buttons",super::m_mchose_buttons::init,"mouse")?,U,&[S("Left click"),D(65536.0)])?);v_v_39.push(c.call(c.load("m_mchose_buttons",super::m_mchose_buttons::init,"mouse")?,U,&[S("Right click"),D(131072.0)])?);v_v_39.push(c.call(c.load("m_mchose_buttons",super::m_mchose_buttons::init,"mouse")?,U,&[S("Middle click"),D(262144.0)])?);v_v_39.push(c.call(c.load("m_mchose_buttons",super::m_mchose_buttons::init,"mouse")?,U,&[S("Forward"),D(1048576.0)])?);v_v_39.push(c.call(c.load("m_mchose_buttons",super::m_mchose_buttons::init,"mouse")?,U,&[S("Back"),D(524288.0)])?);v_v_39.push(c.call(c.load("m_mchose_buttons",super::m_mchose_buttons::init,"mouse")?,U,&[S("Wheel up"),D(512.0)])?);v_v_39.push(c.call(c.load("m_mchose_buttons",super::m_mchose_buttons::init,"mouse")?,U,&[S("Wheel down"),D(65024.0)])?);v_v_39.push(c.call(c.load("m_mchose_buttons",super::m_mchose_buttons::init,"dpi")?,U,&[S("DPI switch"),D(65536.0)])?);v_v_39.push(c.call(c.load("m_mchose_buttons",super::m_mchose_buttons::init,"dpi")?,U,&[S("DPI +"),D(131072.0)])?);v_v_39.push(c.call(c.load("m_mchose_buttons",super::m_mchose_buttons::init,"dpi")?,U,&[S("DPI -"),D(196608.0)])?);v_v_39.push(c.call(c.load("m_mchose_buttons",super::m_mchose_buttons::init,"media")?,U,&[S("Play / Pause"),D(13434880.0)])?);v_v_39.push(c.call(c.load("m_mchose_buttons",super::m_mchose_buttons::init,"media")?,U,&[S("Next track"),D(11862016.0)])?);v_v_39.push(c.call(c.load("m_mchose_buttons",super::m_mchose_buttons::init,"media")?,U,&[S("Previous track"),D(11927552.0)])?);v_v_39.push(c.call(c.load("m_mchose_buttons",super::m_mchose_buttons::init,"media")?,U,&[S("Stop"),D(11993088.0)])?);v_v_39.push(c.call(c.load("m_mchose_buttons",super::m_mchose_buttons::init,"media")?,U,&[S("Volume +"),D(15269888.0)])?);v_v_39.push(c.call(c.load("m_mchose_buttons",super::m_mchose_buttons::init,"media")?,U,&[S("Volume -"),D(15335424.0)])?);v_v_39.push(c.call(c.load("m_mchose_buttons",super::m_mchose_buttons::init,"media")?,U,&[S("Mute"),D(14811136.0)])?);v_v_39.push(c.call(c.load("m_mchose_buttons",super::m_mchose_buttons::init,"system")?,U,&[S("Copy"),D(459014.0)])?);v_v_39.push(c.call(c.load("m_mchose_buttons",super::m_mchose_buttons::init,"system")?,U,&[S("Cut"),D(459035.0)])?);v_v_39.push(c.call(c.load("m_mchose_buttons",super::m_mchose_buttons::init,"system")?,U,&[S("Paste"),D(459033.0)])?);v_v_39.push(c.call(c.load("m_mchose_buttons",super::m_mchose_buttons::init,"system")?,U,&[S("Screen brightness +"),D(814848.0)])?);v_v_39.push(c.call(c.load("m_mchose_buttons",super::m_mchose_buttons::init,"system")?,U,&[S("Screen brightness -"),D(815104.0)])?);v_v_39.push(c.call(c.load("m_mchose_buttons",super::m_mchose_buttons::init,"profile")?,U,&[S("Switch to profile 1"),D(65536.0)])?);v_v_39.push(c.call(c.load("m_mchose_buttons",super::m_mchose_buttons::init,"profile")?,U,&[S("Switch to profile 2"),D(131072.0)])?);v_v_39.push(c.call(c.load("m_mchose_buttons",super::m_mchose_buttons::init,"profile")?,U,&[S("Switch to profile 3"),D(196608.0)])?);v_v_39.push(c.call(c.load("m_mchose_buttons",super::m_mchose_buttons::init,"profile")?,U,&[S("Cycle profiles"),D(262144.0)])?);v_v_39.extend(c.items(c.method(c.load("m_mchose_buttons",super::m_mchose_buttons::init,"KEYS")?,S("map"),&[c.func(v_callback_40,false,Some(this),&[])])?)?);v_v_39.extend(c.items(c.method(c.load("m_mchose_buttons",super::m_mchose_buttons::init,"SHORTCUTS")?,S("map"),&[c.func(v_callback_44,false,Some(this),&[])])?)?);v_v_39}));
c.define("m_mchose_buttons","MCHOSE_BUTTON_TABLE_OFFSET",D(20.0));
c.define("m_mchose_buttons","MCHOSE_BUTTON_ENTRY_LENGTH",D(4.0));
c.define("m_mchose_buttons","MCHOSE_READ_BUTTON_NAME",D(99.0));
c.define("m_mchose_buttons","MCHOSE_BUTTON_NAME_MAX",D(20.0));
Ok(U)
}
// callback @ 106
fn v_callback_3(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_label_2=caps[0];
let v_entry_4=Cell::new(U);
store(&v_entry_4,arg(args,0));
Ok(B(c.eq(c.get(v_entry_4.get(),S("label"))?,c.val(v_label_2))))
}
// mchoseFindButtonAction @ 105
fn v_mchoseFindButtonAction_1(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_label_2=c.slot(U);
c.assign(v_label_2,arg(args,0));
{

return Ok({let left=c.method(c.load("m_mchose_buttons",super::m_mchose_buttons::init,"MCHOSE_BUTTON_ACTIONS")?,S("find"),&[c.func(v_callback_3,false,Some(this),&[v_label_2])])?;if left.nil(){Null}else{left}});
}
Ok(U)
}
// callback @ 117
fn v_callback_9(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_type_6=caps[0];
let v_value_7=caps[1];
let v_entry_10=Cell::new(U);
store(&v_entry_10,arg(args,0));
Ok({let left=B(c.eq(c.get(v_entry_10.get(),S("type"))?,c.val(v_type_6)));if c.truth(left){B(c.eq(c.get(v_entry_10.get(),S("value"))?,c.val(v_value_7)))}else{left}})
}
// mchoseDescribeButton @ 112
fn v_mchoseDescribeButton_5(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_type_6=c.slot(U);
let v_value_7=c.slot(U);
c.assign(v_type_6,arg(args,0));
c.assign(v_value_7,arg(args,1));
{
let v_found_8=Cell::new(U);
if c.truth(B(c.eq(c.val(v_type_6),c.get(c.load("m_mchose_buttons",super::m_mchose_buttons::init,"MCHOSE_BUTTON_TYPE")?,S("default"))?))){return Ok(S("Default"));}
if c.truth(B(c.eq(c.val(v_type_6),c.get(c.load("m_mchose_buttons",super::m_mchose_buttons::init,"MCHOSE_BUTTON_TYPE")?,S("macro"))?))){return Ok(S("Macro"));}
store(&v_found_8,c.method(c.load("m_mchose_buttons",super::m_mchose_buttons::init,"MCHOSE_BUTTON_ACTIONS")?,S("find"),&[c.func(v_callback_9,false,Some(this),&[v_type_6,v_value_7])])?);
if c.truth(v_found_8.get()){return Ok(c.get(v_found_8.get(),S("label"))?);}
return Ok(c.concat(&[S("Unknown (type "),c.val(v_type_6),S(", 0x"),c.method(c.method(c.val(v_value_7),S("toString"),&[D(16.0)])?,S("padStart"),&[D(6.0),S("0")])?,S(")")]));
}
Ok(U)
}
// callback @ 129
fn v_callback_14(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_payload_12=caps[0];
let v___15=Cell::new(U);
let v_index_16=Cell::new(U);
store(&v___15,arg(args,0));
store(&v_index_16,arg(args,1));
{
let v_at_17=Cell::new(U);
let v_header_18=Cell::new(U);
let v_type_19=Cell::new(U);
let v_value_20=Cell::new(U);
store(&v_at_17,c.add(c.load("m_mchose_buttons",super::m_mchose_buttons::init,"MCHOSE_BUTTON_TABLE_OFFSET")?,D(c.num(v_index_16.get())*c.num(c.load("m_mchose_buttons",super::m_mchose_buttons::init,"MCHOSE_BUTTON_ENTRY_LENGTH")?))));
store(&v_header_18,{let left=c.get(c.val(v_payload_12),v_at_17.get())?;if left.nil(){D(0.0)}else{left}});
store(&v_type_19,D((c.int(v_header_18.get())&c.int(D(15.0)))as f64));
store(&v_value_20,D((c.int(D((c.int(D((c.int({let left=c.get(c.val(v_payload_12),c.add(v_at_17.get(),D(1.0)))?;if left.nil(){D(0.0)}else{left}})<<(c.int(D(16.0))&31))as f64))|c.int(D((c.int({let left=c.get(c.val(v_payload_12),c.add(v_at_17.get(),D(2.0)))?;if left.nil(){D(0.0)}else{left}})<<(c.int(D(8.0))&31))as f64)))as f64))|c.int({let left=c.get(c.val(v_payload_12),c.add(v_at_17.get(),D(3.0)))?;if left.nil(){D(0.0)}else{left}}))as f64));
return Ok(c.obj(&[(S("buttonIndex"),D((c.int(D((c.int(v_header_18.get())>>(c.int(D(4.0))&31))as f64))&c.int(D(15.0)))as f64)),
(S("type"),v_type_19.get()),
(S("value"),v_value_20.get()),
(S("label"),c.call(c.load("m_mchose_buttons",super::m_mchose_buttons::init,"mchoseDescribeButton")?,U,&[v_type_19.get(),v_value_20.get()])?)]));
}
Ok(U)
}
// mchoseDecodeButtons @ 125
fn v_mchoseDecodeButtons_11(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_payload_12=c.slot(U);
c.assign(v_payload_12,arg(args,0));
{
let v_end_13=Cell::new(U);
store(&v_end_13,c.add(c.load("m_mchose_buttons",super::m_mchose_buttons::init,"MCHOSE_BUTTON_TABLE_OFFSET")?,D(c.num(c.get(c.load("m_mchose_buttons",super::m_mchose_buttons::init,"MCHOSE_BUTTONS")?,S("length"))?)*c.num(c.load("m_mchose_buttons",super::m_mchose_buttons::init,"MCHOSE_BUTTON_ENTRY_LENGTH")?))));
if c.truth(B(c.cmp(c.get(c.val(v_payload_12),S("length"))?,v_end_13.get())<0.0)){return Ok(Null);}
return Ok(c.method(c.load("m_mchose_buttons",super::m_mchose_buttons::init,"MCHOSE_BUTTONS")?,S("map"),&[c.func(v_callback_14,false,Some(this),&[v_payload_12])])?);
}
Ok(U)
}
// mchoseEncodeButton @ 148
fn v_mchoseEncodeButton_21(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_buttonIndex_22=Cell::new(U);
let v_type_23=Cell::new(U);
let v_value_24=Cell::new(U);
store(&v_buttonIndex_22,arg(args,0));
store(&v_type_23,arg(args,1));
store(&v_value_24,arg(args,2));
{

if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_buttonIndex_22.get()])?));if !c.truth(left){B(c.cmp(v_buttonIndex_22.get(),D(0.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_buttonIndex_22.get(),c.get(c.load("m_mchose_buttons",super::m_mchose_buttons::init,"MCHOSE_BUTTONS")?,S("length"))?)>=0.0)}else{left}}){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("Button index must be 0-"),D(c.num(c.get(c.load("m_mchose_buttons",super::m_mchose_buttons::init,"MCHOSE_BUTTONS")?,S("length"))?)-c.num(D(1.0))),S(".")])])?);
}}
return Ok(c.list(&[D(82.0),v_buttonIndex_22.get(),D(0.0),D((c.int(v_type_23.get())&c.int(D(15.0)))as f64),D((c.int(D((c.int(v_value_24.get())>>(c.int(D(16.0))&31))as f64))&c.int(D(255.0)))as f64),D((c.int(D((c.int(v_value_24.get())>>(c.int(D(8.0))&31))as f64))&c.int(D(255.0)))as f64),D((c.int(v_value_24.get())&c.int(D(255.0)))as f64)]));
}
Ok(U)
}
// mchoseEncodeReadButtonName @ 169
fn v_mchoseEncodeReadButtonName_25(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_buttonIndex_26=Cell::new(U);
store(&v_buttonIndex_26,arg(args,0));
{

if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_buttonIndex_26.get()])?));if !c.truth(left){B(c.cmp(v_buttonIndex_26.get(),D(0.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_buttonIndex_26.get(),c.get(c.load("m_mchose_buttons",super::m_mchose_buttons::init,"MCHOSE_BUTTONS")?,S("length"))?)>=0.0)}else{left}}){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("Button index must be 0-"),D(c.num(c.get(c.load("m_mchose_buttons",super::m_mchose_buttons::init,"MCHOSE_BUTTONS")?,S("length"))?)-c.num(D(1.0))),S(".")])])?);
}}
return Ok(c.list(&[c.load("m_mchose_buttons",super::m_mchose_buttons::init,"MCHOSE_READ_BUTTON_NAME")?,v_buttonIndex_26.get()]));
}
Ok(U)
}
// mchoseDecodeButtonName @ 175
fn v_mchoseDecodeButtonName_27(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_payload_28=Cell::new(U);
let v_buttonIndex_29=Cell::new(U);
store(&v_payload_28,arg(args,0));
store(&v_buttonIndex_29,arg(args,1));
{
let v_size_30=Cell::new(U);
let v_name_31=Cell::new(U);
if c.truth({let left=B(c.cmp(c.get(v_payload_28.get(),S("length"))?,D(2.0))<0.0);if !c.truth(left){B(!c.eq(c.get(v_payload_28.get(),D(0.0))?,v_buttonIndex_29.get()))}else{left}}){return Ok(Null);}
store(&v_size_30,{let left=c.get(v_payload_28.get(),D(1.0))?;if left.nil(){D(0.0)}else{left}});
if c.truth({let left={let left=B(c.eq(v_size_30.get(),D(0.0)));if !c.truth(left){B(c.cmp(v_size_30.get(),c.load("m_mchose_buttons",super::m_mchose_buttons::init,"MCHOSE_BUTTON_NAME_MAX")?)>0.0)}else{left}};if !c.truth(left){B(c.cmp(c.get(v_payload_28.get(),S("length"))?,c.add(D(2.0),v_size_30.get()))<0.0)}else{left}}){return Ok(Null);}
store(&v_name_31,c.method(c.method(c.global("String"),S("fromCharCode"),&{let mut v_v_32=Vec::new();v_v_32.extend(c.items(c.method(v_payload_28.get(),S("subarray"),&[D(2.0),c.add(D(2.0),v_size_30.get())])?)?);v_v_32})?,S("trim"),&[])?);
return Ok({if c.truth(c.get(v_name_31.get(),S("length"))?){v_name_31.get()}else{Null}});
}
Ok(U)
}
// callback @ 26
fn v_callback_36(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_type_35=caps[0];
let v_group_34=caps[1];
let v_label_37=Cell::new(U);
let v_value_38=Cell::new(U);
store(&v_label_37,arg(args,0));
store(&v_value_38,arg(args,1));
Ok(c.obj(&[(S("label"),v_label_37.get()),
(S("type"),c.val(v_type_35)),
(S("value"),v_value_38.get()),
(S("group"),c.val(v_group_34))]))
}
// callback @ 26
fn v_callback_33(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_group_34=c.slot(U);
let v_type_35=c.slot(U);
c.assign(v_group_34,arg(args,0));
c.assign(v_type_35,arg(args,1));
Ok(c.func(v_callback_36,false,Some(this),&[v_type_35,v_group_34]))
}
// callback @ 101
fn v_callback_40(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_label_41=Cell::new(U);
let v_value_42=Cell::new(U);
let v_v_43=arg(args,0);store(&v_label_41,c.get(v_v_43,D(0.0))?);store(&v_value_42,c.get(v_v_43,D(1.0))?);
Ok(c.call(c.load("m_mchose_buttons",super::m_mchose_buttons::init,"key")?,U,&[v_label_41.get(),v_value_42.get()])?)
}
// callback @ 102
fn v_callback_44(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_label_45=Cell::new(U);
let v_value_46=Cell::new(U);
let v_v_47=arg(args,0);store(&v_label_45,c.get(v_v_47,D(0.0))?);store(&v_value_46,c.get(v_v_47,D(1.0))?);
Ok(c.call(c.load("m_mchose_buttons",super::m_mchose_buttons::init,"key")?,U,&[v_label_45.get(),v_value_46.get()])?)
}
