// Native Rust port of @openmouse/protocol 0.92.0. AGPL-3.0-or-later. See tools/translate.mjs.
// lamzu/lunafury-onboard.js
use crate::*;
pub(super) fn init(c:&Ctx)->R{
let this=U;
c.define("m_lamzu_lunafury_onboard","whole",c.func(v_whole_1,false,None,&[]));
c.define("m_lamzu_lunafury_onboard","profile",c.func(v_profile_6,false,None,&[]));
c.define("m_lamzu_lunafury_onboard","maximum",c.func(v_maximum_8,false,None,&[]));
c.define("m_lamzu_lunafury_onboard","lunafuryValidateDpi",c.func(v_lunafuryValidateDpi_10,false,None,&[]));
c.define("m_lamzu_lunafury_onboard","lunafuryDecodeButtonRate",c.func(v_lunafuryDecodeButtonRate_12,false,None,&[]));
c.define("m_lamzu_lunafury_onboard","lunafuryDecodeSeparateAxes",c.func(v_lunafuryDecodeSeparateAxes_18,false,None,&[]));
c.define("m_lamzu_lunafury_onboard","lunafuryDecodeDpiStages",c.func(v_lunafuryDecodeDpiStages_20,false,None,&[]));
c.define("m_lamzu_lunafury_onboard","lunafuryDecodeDpiStorage",c.func(v_lunafuryDecodeDpiStorage_30,false,None,&[]));
c.define("m_lamzu_lunafury_onboard","lunafuryWriteDpiStorage",c.func(v_lunafuryWriteDpiStorage_37,false,None,&[]));
c.define("m_lamzu_lunafury_onboard","lunafuryWriteDpiStages",c.func(v_lunafuryWriteDpiStages_47,false,None,&[]));
c.define("m_lamzu_lunafury_onboard","LUNAFURY_BUTTON_RATES",c.list(&[c.list(&[D(1.0),D(1000.0)]),c.list(&[D(32.0),D(2000.0)]),c.list(&[D(64.0),D(4000.0)]),c.list(&[D(128.0),D(8000.0)])]));
c.define("m_lamzu_lunafury_onboard","LUNAFURY_DPI_DEFAULTS",c.list(&[D(400.0),D(800.0),D(1600.0),D(3200.0),D(6400.0),D(30000.0)]));
c.define("m_lamzu_lunafury_onboard","request",c.func(v_callback_61,false,Some(this),&[]));
c.define("m_lamzu_lunafury_onboard","scoped",c.func(v_callback_66,false,Some(this),&[]));
c.define("m_lamzu_lunafury_onboard","LUNAFURY_ONBOARD_READ",c.obj(&[(S("profile"),c.func(v_callback_75,false,Some(this),&[])),
(S("buttonRate"),c.func(v_callback_76,false,Some(this),&[])),
(S("dpiStages"),c.func(v_callback_78,false,Some(this),&[])),
(S("activeStage"),c.func(v_callback_81,false,Some(this),&[])),
(S("separateAxes"),c.func(v_callback_83,false,Some(this),&[]))]));
c.define("m_lamzu_lunafury_onboard","LUNAFURY_ONBOARD_WRITE",c.obj(&[(S("profile"),c.func(v_callback_85,false,Some(this),&[])),
(S("buttonRate"),c.func(v_callback_87,false,Some(this),&[])),
(S("activeStage"),c.func(v_callback_95,false,Some(this),&[])),
(S("separateAxes"),c.func(v_callback_99,false,Some(this),&[]))]));
Ok(U)
}
// whole @ 3
fn v_whole_1(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_value_2=Cell::new(U);
let v_min_3=Cell::new(U);
let v_max_4=Cell::new(U);
let v_label_5=Cell::new(U);
store(&v_value_2,arg(args,0));
store(&v_min_3,arg(args,1));
store(&v_max_4,arg(args,2));
store(&v_label_5,arg(args,3));
{

if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_value_2.get()])?));if !c.truth(left){B(c.cmp(v_value_2.get(),v_min_3.get())<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_value_2.get(),v_max_4.get())>0.0)}else{left}}){return Err(c.new_(c.global("Error"),&[c.concat(&[S(""),v_label_5.get(),S(" must be between "),v_min_3.get(),S(" and "),v_max_4.get(),S(".")])])?);}
}
Ok(U)
}
// profile @ 7
fn v_profile_6(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_id_7=Cell::new(U);
store(&v_id_7,arg(args,0));
{

let _=c.call(c.load("m_lamzu_lunafury_onboard",super::m_lamzu_lunafury_onboard::init,"whole")?,U,&[v_id_7.get(),D(1.0),D(3.0),S("LunaFury profile")])?;
}
Ok(U)
}
// maximum @ 8
fn v_maximum_8(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_count_9=Cell::new(U);
store(&v_count_9,arg(args,0));
{

if c.truth({let left=B(!c.eq(v_count_9.get(),D(5.0)));if c.truth(left){B(!c.eq(v_count_9.get(),D(6.0)))}else{left}}){return Err(c.new_(c.global("Error"),&[S("LunaFury supports five or six DPI stages.")])?);}
}
Ok(U)
}
// lunafuryValidateDpi @ 10
fn v_lunafuryValidateDpi_10(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_value_11=Cell::new(U);
store(&v_value_11,arg(args,0));
{

let _=c.call(c.load("m_lamzu_lunafury_onboard",super::m_lamzu_lunafury_onboard::init,"whole")?,U,&[v_value_11.get(),D(50.0),D(30000.0),S("DPI")])?;
if c.truth(B(!c.eq(D(c.num(v_value_11.get())%c.num(D(50.0))),D(0.0)))){return Err(c.new_(c.global("Error"),&[S("DPI must use 50 DPI steps.")])?);}
}
Ok(U)
}
// callback @ 50
fn v_callback_15(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_payload_13=caps[0];
let v_code_16=Cell::new(U);
let v_v_17=arg(args,0);store(&v_code_16,c.get(v_v_17,D(0.0))?);
Ok(B(c.eq(v_code_16.get(),c.get(c.val(v_payload_13),D(1.0))?)))
}
// lunafuryDecodeButtonRate @ 49
fn v_lunafuryDecodeButtonRate_12(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_payload_13=c.slot(U);
c.assign(v_payload_13,arg(args,0));
{

return Ok({if c.truth({let left=c.val(v_payload_13);if c.truth(left){B(c.cmp(c.get(c.val(v_payload_13),S("length"))?,D(2.0))>=0.0)}else{left}}){'v_opt_14: {c.get({let optional=c.method(c.load("m_lamzu_lunafury_onboard",super::m_lamzu_lunafury_onboard::init,"LUNAFURY_BUTTON_RATES")?,S("find"),&[c.func(v_callback_15,false,Some(this),&[v_payload_13])])?;if optional.nil(){break 'v_opt_14 U;}optional},D(1.0))?}}else{U}});
}
Ok(U)
}
// lunafuryDecodeSeparateAxes @ 52
fn v_lunafuryDecodeSeparateAxes_18(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_payload_19=Cell::new(U);
store(&v_payload_19,arg(args,0));
{

return Ok({if c.truth({let left={let left=v_payload_19.get();if c.truth(left){B(c.cmp(c.get(v_payload_19.get(),S("length"))?,D(2.0))>=0.0)}else{left}};if c.truth(left){B(c.cmp(c.get(v_payload_19.get(),D(1.0))?,D(1.0))<=0.0)}else{left}}){B(c.eq(c.get(v_payload_19.get(),D(1.0))?,D(1.0)))}else{U}});
}
Ok(U)
}
// callback @ 61
fn v_callback_24(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_payload_21=caps[0];
let v___25=Cell::new(U);
let v_index_26=Cell::new(U);
store(&v___25,arg(args,0));
store(&v_index_26,arg(args,1));
{
let v_offset_27=Cell::new(U);
let v_x_28=Cell::new(U);
let v_y_29=Cell::new(U);
store(&v_offset_27,c.add(D(2.0),D(c.num(v_index_26.get())*c.num(D(4.0)))));
store(&v_x_28,D((c.int(D((c.int(c.get(c.val(v_payload_21),v_offset_27.get())?)<<(c.int(D(8.0))&31))as f64))|c.int(c.get(c.val(v_payload_21),c.add(v_offset_27.get(),D(1.0)))?))as f64));
store(&v_y_29,D((c.int(D((c.int(c.get(c.val(v_payload_21),c.add(v_offset_27.get(),D(2.0)))?)<<(c.int(D(8.0))&31))as f64))|c.int(c.get(c.val(v_payload_21),c.add(v_offset_27.get(),D(3.0)))?))as f64));
let _=c.call(c.load("m_lamzu_lunafury_onboard",super::m_lamzu_lunafury_onboard::init,"lunafuryValidateDpi")?,U,&[v_x_28.get()])?;
let _=c.call(c.load("m_lamzu_lunafury_onboard",super::m_lamzu_lunafury_onboard::init,"lunafuryValidateDpi")?,U,&[v_y_29.get()])?;
return Ok(c.obj(&[(S("x"),v_x_28.get()),
(S("y"),v_y_29.get())]));
}
Ok(U)
}
// lunafuryDecodeDpiStages @ 55
fn v_lunafuryDecodeDpiStages_20(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_payload_21=c.slot(U);
let v_maxStages_22=Cell::new(U);
c.assign(v_payload_21,arg(args,0));
store(&v_maxStages_22,arg(args,1));
{
let v_count_23=Cell::new(U);
let _=c.call(c.load("m_lamzu_lunafury_onboard",super::m_lamzu_lunafury_onboard::init,"maximum")?,U,&[v_maxStages_22.get()])?;
store(&v_count_23,c.get(c.val(v_payload_21),D(1.0))?);
let _=c.call(c.load("m_lamzu_lunafury_onboard",super::m_lamzu_lunafury_onboard::init,"whole")?,U,&[v_count_23.get(),D(1.0),v_maxStages_22.get(),S("DPI stage count")])?;
if c.truth(B(c.cmp(c.get(c.val(v_payload_21),S("length"))?,c.add(D(2.0),D(c.num(v_count_23.get())*c.num(D(4.0)))))<0.0)){return Err(c.new_(c.global("Error"),&[S("Truncated LunaFury DPI table.")])?);}
return Ok(c.method(c.global("Array"),S("from"),&[c.obj(&[(S("length"),v_count_23.get())]),c.func(v_callback_24,false,Some(this),&[v_payload_21])])?);
}
Ok(U)
}
// callback @ 75
fn v_callback_33(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_payload_31=caps[0];
let v___34=Cell::new(U);
let v_index_35=Cell::new(U);
store(&v___34,arg(args,0));
store(&v_index_35,arg(args,1));
{
let v_offset_36=Cell::new(U);
store(&v_offset_36,c.add(D(2.0),D(c.num(v_index_35.get())*c.num(D(4.0)))));
return Ok(c.obj(&[(S("x"),D((c.int(D((c.int(c.get(c.val(v_payload_31),v_offset_36.get())?)<<(c.int(D(8.0))&31))as f64))|c.int(c.get(c.val(v_payload_31),c.add(v_offset_36.get(),D(1.0)))?))as f64)),
(S("y"),D((c.int(D((c.int(c.get(c.val(v_payload_31),c.add(v_offset_36.get(),D(2.0)))?)<<(c.int(D(8.0))&31))as f64))|c.int(c.get(c.val(v_payload_31),c.add(v_offset_36.get(),D(3.0)))?))as f64))]));
}
Ok(U)
}
// lunafuryDecodeDpiStorage @ 70
fn v_lunafuryDecodeDpiStorage_30(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_payload_31=c.slot(U);
let v_maxStages_32=Cell::new(U);
c.assign(v_payload_31,arg(args,0));
store(&v_maxStages_32,arg(args,1));
{

let _=c.call(c.load("m_lamzu_lunafury_onboard",super::m_lamzu_lunafury_onboard::init,"lunafuryDecodeDpiStages")?,U,&[c.val(v_payload_31),v_maxStages_32.get()])?;
if c.truth(B(c.cmp(c.get(c.val(v_payload_31),S("length"))?,D(26.0))<0.0)){return Ok(U);}
let _=c.call(c.load("m_lamzu_lunafury_onboard",super::m_lamzu_lunafury_onboard::init,"profile")?,U,&[c.get(c.val(v_payload_31),D(0.0))?])?;
return Ok(c.obj(&[(S("profile"),c.get(c.val(v_payload_31),D(0.0))?),
(S("count"),c.get(c.val(v_payload_31),D(1.0))?),
(S("stages"),c.method(c.global("Array"),S("from"),&[c.obj(&[(S("length"),v_maxStages_32.get())]),c.func(v_callback_33,false,Some(this),&[v_payload_31])])?)]));
}
Ok(U)
}
// callback @ 91
fn v_callback_42(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_storage_38=caps[0];
let v_args_41=caps[1];
let v_x_43=Cell::new(U);
let v_y_44=Cell::new(U);
let v_index_45=Cell::new(U);
let v_v_46=arg(args,0);store(&v_x_43,c.get(v_v_46,S("x"))?);store(&v_y_44,c.get(v_v_46,S("y"))?);
store(&v_index_45,arg(args,1));
{

let _=c.call(c.load("m_lamzu_lunafury_onboard",super::m_lamzu_lunafury_onboard::init,"whole")?,U,&[v_x_43.get(),D(0.0),D(65535.0),S("Stored X DPI")])?;
let _=c.call(c.load("m_lamzu_lunafury_onboard",super::m_lamzu_lunafury_onboard::init,"whole")?,U,&[v_y_44.get(),D(0.0),D(65535.0),S("Stored Y DPI")])?;
if c.truth(B(c.cmp(v_index_45.get(),c.get(c.val(v_storage_38),S("count"))?)<0.0)){{

let _=c.call(c.load("m_lamzu_lunafury_onboard",super::m_lamzu_lunafury_onboard::init,"lunafuryValidateDpi")?,U,&[v_x_43.get()])?;
let _=c.call(c.load("m_lamzu_lunafury_onboard",super::m_lamzu_lunafury_onboard::init,"lunafuryValidateDpi")?,U,&[v_y_44.get()])?;
}}
let _=c.method(c.val(v_args_41),S("splice"),&[c.add(D(2.0),D(c.num(v_index_45.get())*c.num(D(4.0)))),D(4.0),D((c.int(v_x_43.get())>>(c.int(D(8.0))&31))as f64),D((c.int(v_x_43.get())&c.int(D(255.0)))as f64),D((c.int(v_y_44.get())>>(c.int(D(8.0))&31))as f64),D((c.int(v_y_44.get())&c.int(D(255.0)))as f64)])?;
}
Ok(U)
}
// lunafuryWriteDpiStorage @ 81
fn v_lunafuryWriteDpiStorage_37(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_storage_38=c.slot(U);
let v_previous_39=Cell::new(U);
let v_maxStages_40=Cell::new(U);
c.assign(v_storage_38,arg(args,0));
store(&v_previous_39,arg(args,1));
store(&v_maxStages_40,arg(args,2));
{
let v_args_41=c.slot(U);
let _=c.call(c.load("m_lamzu_lunafury_onboard",super::m_lamzu_lunafury_onboard::init,"maximum")?,U,&[v_maxStages_40.get()])?;
let _=c.call(c.load("m_lamzu_lunafury_onboard",super::m_lamzu_lunafury_onboard::init,"profile")?,U,&[c.get(c.val(v_storage_38),S("profile"))?])?;
let _=c.call(c.load("m_lamzu_lunafury_onboard",super::m_lamzu_lunafury_onboard::init,"whole")?,U,&[c.get(c.val(v_storage_38),S("count"))?,D(1.0),v_maxStages_40.get(),S("DPI stage count")])?;
if c.truth({let left=B(!c.truth(c.method(c.global("Array"),S("isArray"),&[c.get(c.val(v_storage_38),S("stages"))?])?));if !c.truth(left){B(!c.eq(c.get(c.get(c.val(v_storage_38),S("stages"))?,S("length"))?,v_maxStages_40.get()))}else{left}}){return Err(c.new_(c.global("Error"),&[S("Incomplete LunaFury DPI storage.")])?);}
if c.truth({let left=B(!c.truth(c.call(c.load("m_lamzu_lunafury_onboard",super::m_lamzu_lunafury_onboard::init,"lunafuryDecodeDpiStorage")?,U,&[v_previous_39.get(),v_maxStages_40.get()])?));if !c.truth(left){B(!c.eq(c.get(v_previous_39.get(),D(0.0))?,c.get(c.val(v_storage_38),S("profile"))?))}else{left}}){return Err(c.new_(c.global("Error"),&[S("DPI storage belongs to another profile or is incomplete.")])?);}
c.assign(v_args_41,c.method(c.global("Array"),S("from"),&[c.method(v_previous_39.get(),S("slice"),&[D(0.0),D(26.0)])?])?);
let _={let obj=c.val(v_args_41);let key=D(1.0);c.set(obj,key,c.get(c.val(v_storage_38),S("count"))?)?};
let _=c.method(c.get(c.val(v_storage_38),S("stages"))?,S("forEach"),&[c.func(v_callback_42,false,Some(this),&[v_storage_38,v_args_41])])?;
return Ok(c.call(c.load("m_lamzu_lunafury_onboard",super::m_lamzu_lunafury_onboard::init,"request")?,U,&[D(1.0),D(1.0),D(26.0),c.val(v_args_41)])?);
}
Ok(U)
}
// callback @ 109
fn v_callback_53(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_previous_50=caps[0];
let v___54=Cell::new(U);
let v_index_55=Cell::new(U);
store(&v___54,arg(args,0));
store(&v_index_55,arg(args,1));
Ok({let left=c.get(c.val(v_previous_50),v_index_55.get())?;if left.nil(){D(0.0)}else{left}})
}
// callback @ 111
fn v_callback_56(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_args_52=caps[0];
let v_x_57=Cell::new(U);
let v_y_58=Cell::new(U);
let v_index_59=Cell::new(U);
let v_v_60=arg(args,0);store(&v_x_57,c.get(v_v_60,S("x"))?);store(&v_y_58,c.get(v_v_60,S("y"))?);
store(&v_index_59,arg(args,1));
{

let _=c.call(c.load("m_lamzu_lunafury_onboard",super::m_lamzu_lunafury_onboard::init,"lunafuryValidateDpi")?,U,&[v_x_57.get()])?;
let _=c.call(c.load("m_lamzu_lunafury_onboard",super::m_lamzu_lunafury_onboard::init,"lunafuryValidateDpi")?,U,&[v_y_58.get()])?;
let _=c.method(c.val(v_args_52),S("splice"),&[c.add(D(2.0),D(c.num(v_index_59.get())*c.num(D(4.0)))),D(4.0),D((c.int(v_x_57.get())>>(c.int(D(8.0))&31))as f64),D((c.int(v_x_57.get())&c.int(D(255.0)))as f64),D((c.int(v_y_58.get())>>(c.int(D(8.0))&31))as f64),D((c.int(v_y_58.get())&c.int(D(255.0)))as f64)])?;
}
Ok(U)
}
// lunafuryWriteDpiStages @ 103
fn v_lunafuryWriteDpiStages_47(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_id_48=Cell::new(U);
let v_stages_49=Cell::new(U);
let v_previous_50=c.slot(U);
let v_maxStages_51=Cell::new(U);
store(&v_id_48,arg(args,0));
store(&v_stages_49,arg(args,1));
c.assign(v_previous_50,arg(args,2));
store(&v_maxStages_51,arg(args,3));
{
let v_args_52=c.slot(U);
let _=c.call(c.load("m_lamzu_lunafury_onboard",super::m_lamzu_lunafury_onboard::init,"profile")?,U,&[v_id_48.get()])?;
let _=c.call(c.load("m_lamzu_lunafury_onboard",super::m_lamzu_lunafury_onboard::init,"lunafuryDecodeDpiStages")?,U,&[c.val(v_previous_50),v_maxStages_51.get()])?;
if c.truth(B(!c.eq(c.get(c.val(v_previous_50),D(0.0))?,v_id_48.get()))){return Err(c.new_(c.global("Error"),&[S("DPI table belongs to another profile.")])?);}
let _=c.call(c.load("m_lamzu_lunafury_onboard",super::m_lamzu_lunafury_onboard::init,"whole")?,U,&[c.get(v_stages_49.get(),S("length"))?,D(1.0),v_maxStages_51.get(),S("DPI stage count")])?;
c.assign(v_args_52,c.method(c.global("Array"),S("from"),&[c.obj(&[(S("length"),D(26.0))]),c.func(v_callback_53,false,Some(this),&[v_previous_50])])?);
let _={let obj=c.val(v_args_52);let key=D(1.0);c.set(obj,key,c.get(v_stages_49.get(),S("length"))?)?};
let _=c.method(v_stages_49.get(),S("forEach"),&[c.func(v_callback_56,false,Some(this),&[v_args_52])])?;
return Ok(c.call(c.load("m_lamzu_lunafury_onboard",super::m_lamzu_lunafury_onboard::init,"request")?,U,&[D(1.0),D(1.0),D(26.0),c.val(v_args_52)])?);
}
Ok(U)
}
// callback @ 15
fn v_callback_61(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_page_62=Cell::new(U);
let v_command_63=Cell::new(U);
let v_length_64=Cell::new(U);
let v_args_65=Cell::new(U);
store(&v_page_62,arg(args,0));
store(&v_command_63,arg(args,1));
store(&v_length_64,arg(args,2));
store(&v_args_65,arg(args,3));
Ok(c.obj(&[(S("target"),D(2.0)),
(S("page"),v_page_62.get()),
(S("command"),v_command_63.get()),
(S("length"),v_length_64.get()),
(S("args"),v_args_65.get())]))
}
// callback @ 16
fn v_callback_66(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_id_67=Cell::new(U);
let v_page_68=Cell::new(U);
let v_command_69=Cell::new(U);
let v_length_70=Cell::new(U);
let v_rest_71=Cell::new(U);
store(&v_id_67,arg(args,0));
store(&v_page_68,arg(args,1));
store(&v_command_69,arg(args,2));
let v_v_72=arg(args,3);store(&v_length_70,if v_v_72.undef(){D(2.0)}else{v_v_72});
let v_v_73=arg(args,4);store(&v_rest_71,if v_v_73.undef(){c.list(&[])}else{v_v_73});
{

let _=c.call(c.load("m_lamzu_lunafury_onboard",super::m_lamzu_lunafury_onboard::init,"profile")?,U,&[v_id_67.get()])?;
return Ok(c.call(c.load("m_lamzu_lunafury_onboard",super::m_lamzu_lunafury_onboard::init,"request")?,U,&[v_page_68.get(),v_command_69.get(),v_length_70.get(),c.list(&{let mut v_v_74=Vec::new();v_v_74.push(v_id_67.get());v_v_74.extend(c.items(v_rest_71.get())?);v_v_74})])?);
}
Ok(U)
}
// callback @ 21
fn v_callback_75(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(c.call(c.load("m_lamzu_lunafury_onboard",super::m_lamzu_lunafury_onboard::init,"request")?,U,&[D(0.0),D(133.0),D(1.0),c.list(&[])])?)
}
// callback @ 22
fn v_callback_76(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_id_77=Cell::new(U);
store(&v_id_77,arg(args,0));
Ok(c.call(c.load("m_lamzu_lunafury_onboard",super::m_lamzu_lunafury_onboard::init,"scoped")?,U,&[v_id_77.get(),D(0.0),D(159.0)])?)
}
// callback @ 23
fn v_callback_78(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_id_79=Cell::new(U);
let v_maxStages_80=Cell::new(U);
store(&v_id_79,arg(args,0));
store(&v_maxStages_80,arg(args,1));
{

let _=c.call(c.load("m_lamzu_lunafury_onboard",super::m_lamzu_lunafury_onboard::init,"maximum")?,U,&[v_maxStages_80.get()])?;
return Ok(c.call(c.load("m_lamzu_lunafury_onboard",super::m_lamzu_lunafury_onboard::init,"scoped")?,U,&[v_id_79.get(),D(1.0),D(129.0),D(10.0),c.list(&[v_maxStages_80.get()])])?);
}
Ok(U)
}
// callback @ 27
fn v_callback_81(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_id_82=Cell::new(U);
store(&v_id_82,arg(args,0));
Ok(c.call(c.load("m_lamzu_lunafury_onboard",super::m_lamzu_lunafury_onboard::init,"scoped")?,U,&[v_id_82.get(),D(1.0),D(130.0)])?)
}
// callback @ 28
fn v_callback_83(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_id_84=Cell::new(U);
store(&v_id_84,arg(args,0));
Ok(c.call(c.load("m_lamzu_lunafury_onboard",super::m_lamzu_lunafury_onboard::init,"scoped")?,U,&[v_id_84.get(),D(1.0),D(141.0)])?)
}
// callback @ 31
fn v_callback_85(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_id_86=Cell::new(U);
store(&v_id_86,arg(args,0));
Ok(c.call(c.load("m_lamzu_lunafury_onboard",super::m_lamzu_lunafury_onboard::init,"scoped")?,U,&[v_id_86.get(),D(0.0),D(5.0),D(1.0)])?)
}
// callback @ 33
fn v_callback_92(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_hertz_89=caps[0];
let v_rate_93=Cell::new(U);
let v_v_94=arg(args,0);store(&v_rate_93,c.get(v_v_94,D(1.0))?);
Ok(B(c.eq(v_rate_93.get(),c.val(v_hertz_89))))
}
// callback @ 32
fn v_callback_87(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_id_88=Cell::new(U);
let v_hertz_89=c.slot(U);
store(&v_id_88,arg(args,0));
c.assign(v_hertz_89,arg(args,1));
{
let v_code_90=Cell::new(U);
store(&v_code_90,'v_opt_91: {c.get({let optional=c.method(c.load("m_lamzu_lunafury_onboard",super::m_lamzu_lunafury_onboard::init,"LUNAFURY_BUTTON_RATES")?,S("find"),&[c.func(v_callback_92,false,Some(this),&[v_hertz_89])])?;if optional.nil(){break 'v_opt_91 U;}optional},D(0.0))?});
if c.truth(B(c.eq(v_code_90.get(),U))){return Err(c.new_(c.global("Error"),&[S("Unknown LunaFury button polling rate.")])?);}
return Ok(c.call(c.load("m_lamzu_lunafury_onboard",super::m_lamzu_lunafury_onboard::init,"scoped")?,U,&[v_id_88.get(),D(0.0),D(31.0),D(2.0),c.list(&[v_code_90.get()])])?);
}
Ok(U)
}
// callback @ 38
fn v_callback_95(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_id_96=Cell::new(U);
let v_stage_97=Cell::new(U);
let v_count_98=Cell::new(U);
store(&v_id_96,arg(args,0));
store(&v_stage_97,arg(args,1));
store(&v_count_98,arg(args,2));
{

let _=c.call(c.load("m_lamzu_lunafury_onboard",super::m_lamzu_lunafury_onboard::init,"whole")?,U,&[v_count_98.get(),D(1.0),D(6.0),S("DPI stage count")])?;
let _=c.call(c.load("m_lamzu_lunafury_onboard",super::m_lamzu_lunafury_onboard::init,"whole")?,U,&[v_stage_97.get(),D(0.0),D(c.num(v_count_98.get())-c.num(D(1.0))),S("DPI stage index")])?;
return Ok(c.call(c.load("m_lamzu_lunafury_onboard",super::m_lamzu_lunafury_onboard::init,"scoped")?,U,&[v_id_96.get(),D(1.0),D(2.0),D(2.0),c.list(&[c.add(v_stage_97.get(),D(1.0))])])?);
}
Ok(U)
}
// callback @ 43
fn v_callback_99(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_id_100=Cell::new(U);
let v_enabled_101=Cell::new(U);
store(&v_id_100,arg(args,0));
store(&v_enabled_101,arg(args,1));
{

if c.truth(B(!c.eq(S(c.typeof_(v_enabled_101.get())),S("boolean")))){return Err(c.new_(c.global("Error"),&[S("Separate DPI axes needs an on/off value.")])?);}
return Ok(c.call(c.load("m_lamzu_lunafury_onboard",super::m_lamzu_lunafury_onboard::init,"scoped")?,U,&[v_id_100.get(),D(1.0),D(13.0),D(2.0),c.list(&[D(c.num(v_enabled_101.get()))])])?);
}
Ok(U)
}
