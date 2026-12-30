// Native Rust port of @openmouse/protocol 0.92.0. AGPL-3.0-or-later. See tools/translate.mjs.
// drivers/razer/naga-hid.js
use crate::*;
pub(super) fn init(c:&Ctx)->R{
let this=U;
c.define("m_drivers_razer_naga_hid","layerControls",c.func(v_layerControls_1,false,None,&[]));
c.define("m_drivers_razer_naga_hid","labelForRecord",c.func(v_labelForRecord_5,false,None,&[]));
c.define("m_drivers_razer_naga_hid","hex",c.func(v_hex_10,false,None,&[]));
c.define("m_drivers_razer_naga_hid","NAGA_V2_HYPERSPEED_PRODUCT_ID",D(180.0));
c.define("m_drivers_razer_naga_hid","RECORD_READ_ATTEMPTS",D(3.0));
c.define("m_drivers_razer_naga_hid","RETRIES_PER_REFRESH",D(3.0));
c.define("m_drivers_razer_naga_hid","HYPERSHIFT_READS_PER_REFRESH",D(10.0));
c.define("m_drivers_razer_naga_hid","RazerNagaHidClient",{let class=c.class("RazerNagaHidClient",c.load("m_drivers_razer_hid",super::m_drivers_razer_hid::init,"RazerHidClient")?,c.func(v_RazerNagaHidClient_fields_98,false,None,&[]),U,&[(true,false,"isSupported",c.func(v_RazerNagaHidClient_isSupported_14,false,None,&[])),
(false,false,"close",c.func(v_RazerNagaHidClient_close_16,true,None,&[])),
(false,false,"readStatus",c.func(v_RazerNagaHidClient_readStatus_17,true,None,&[])),
(false,false,"readButtonMappings",c.func(v_RazerNagaHidClient_readButtonMappings_27,true,None,&[])),
(false,false,"mappingsFor",c.func(v_RazerNagaHidClient_mappingsFor_30,false,None,&[])),
(false,false,"fill",c.func(v_RazerNagaHidClient_fill_35,true,None,&[])),
(false,false,"runRead",c.func(v_RazerNagaHidClient_runRead_43,false,None,&[])),
(false,false,"setButtonMapping",c.func(v_RazerNagaHidClient_setButtonMapping_61,true,None,&[])),
(false,false,"setKeyboardMapping",c.func(v_RazerNagaHidClient_setKeyboardMapping_66,true,None,&[])),
(false,false,"setToggleControl",c.func(v_RazerNagaHidClient_setToggleControl_72,true,None,&[])),
(false,false,"writeConfirmed",c.func(v_RazerNagaHidClient_writeConfirmed_75,true,None,&[])),
(false,false,"remember",c.func(v_RazerNagaHidClient_remember_87,false,None,&[])),
(false,false,"readRecord",c.func(v_RazerNagaHidClient_readRecord_92,true,None,&[]))]);class});
Ok(U)
}
// callback @ 212
fn v_callback_3(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_layer_2=caps[0];
let v_control_4=Cell::new(U);
store(&v_control_4,arg(args,0));
Ok({let left=B(c.eq(c.val(v_layer_2),c.load("m_razer_codec",super::m_razer_codec::init,"RAZER_STANDARD_LAYER")?));if !c.truth(left){B(!c.eq(v_control_4.get(),c.load("m_razer_codec",super::m_razer_codec::init,"RAZER_LOCKED_BUTTON_CONTROL")?))}else{left}})
}
// layerControls @ 211
fn v_layerControls_1(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_layer_2=c.slot(U);
c.assign(v_layer_2,arg(args,0));
{

return Ok(c.method(c.load("m_razer_codec",super::m_razer_codec::init,"NAGA_V2_HYPERSPEED_BUTTON_CONTROLS")?,S("filter"),&[c.func(v_callback_3,false,Some(this),&[v_layer_2])])?);
}
Ok(U)
}
// labelForRecord @ 215
fn v_labelForRecord_5(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_record_6=Cell::new(U);
store(&v_record_6,arg(args,0));
{
let v_label_7=Cell::new(U);
let v_end_8=Cell::new(U);
store(&v_label_7,c.call(c.load("m_razer_codec",super::m_razer_codec::init,"razerDecodeNagaButtonAction")?,U,&[v_record_6.get()])?);
if c.truth(v_label_7.get()){return Ok(v_label_7.get());}
store(&v_end_8,c.get(v_record_6.get(),S("length"))?);
{'v_loop_9: while c.truth({let left=B(c.cmp(v_end_8.get(),D(4.0))>0.0);if c.truth(left){B(c.eq(c.get(v_record_6.get(),D(c.num(v_end_8.get())-c.num(D(1.0))))?,D(0.0)))}else{left}}){c.step()?;'v_loop_9_next: {let _={let old=v_end_8.get();let new=D(c.num(old)-c.num(D(1.0)));store(&v_end_8,new);new};}}}
return Ok(c.concat(&[S("Unrecognised action ("),c.call(c.load("m_drivers_razer_naga_hid",super::m_drivers_razer_naga_hid::init,"hex")?,U,&[c.method(v_record_6.get(),S("subarray"),&[D(3.0),v_end_8.get()])?])?,S(")")]));
}
Ok(U)
}
// callback @ 225
fn v_callback_12(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_byte_13=Cell::new(U);
store(&v_byte_13,arg(args,0));
Ok(c.method(c.method(v_byte_13.get(),S("toString"),&[D(16.0)])?,S("padStart"),&[D(2.0),S("0")])?)
}
// hex @ 224
fn v_hex_10(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_bytes_11=Cell::new(U);
store(&v_bytes_11,arg(args,0));
{

return Ok(c.method(c.method(c.global("Array"),S("from"),&[v_bytes_11.get(),c.func(v_callback_12,false,Some(this),&[])])?,S("join"),&[S(" ")])?);
}
Ok(U)
}
// RazerNagaHidClient_isSupported @ 52
fn v_RazerNagaHidClient_isSupported_14(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_15=Cell::new(U);
store(&v_device_15,arg(args,0));
{

return Ok({let left=B(c.eq(c.get(v_device_15.get(),S("productId"))?,c.load("m_drivers_razer_naga_hid",super::m_drivers_razer_naga_hid::init,"NAGA_V2_HYPERSPEED_PRODUCT_ID")?));if c.truth(left){c.method(c.load("m_drivers_razer_hid",super::m_drivers_razer_hid::init,"RazerHidClient")?,S("isSupported"),&[v_device_15.get()])?}else{left}});
}
Ok(U)
}
// RazerNagaHidClient_close @ 55
fn v_RazerNagaHidClient_close_16(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

let _={let obj=this;let key=S("generation");let old=c.get(obj,key)?;let new=c.add(old,D(1.0));c.set(obj,key,new)?;new};
let _=c.method(c.get(this,S("layers"))?,S("clear"),&[])?;
let _=c.method(c.get(this,S("reads"))?,S("clear"),&[])?;
let _=c.wait(c.call(c.super_get(c.load("m_drivers_razer_naga_hid",super::m_drivers_razer_naga_hid::init,"RazerNagaHidClient")?,this,S("close"))?,this,&[])?)?;
}
Ok(U)
}
// RazerNagaHidClient_readStatus @ 61
fn v_RazerNagaHidClient_readStatus_17(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_connecting_18=Cell::new(U);
let v_status_19=Cell::new(U);
let v_standard_20=Cell::new(U);
let v_hypershift_21=Cell::new(U);
store(&v_connecting_18,B(!c.truth(c.method(c.get(this,S("layers"))?,S("has"),&[c.load("m_razer_codec",super::m_razer_codec::init,"RAZER_STANDARD_LAYER")?])?)));
store(&v_status_19,c.wait(c.call(c.super_get(c.load("m_drivers_razer_naga_hid",super::m_drivers_razer_naga_hid::init,"RazerNagaHidClient")?,this,S("readStatus"))?,this,&[])?)?);
store(&v_standard_20,c.wait(c.method(this,S("readButtonMappings"),&[c.load("m_razer_codec",super::m_razer_codec::init,"RAZER_STANDARD_LAYER")?])?)?);
if c.truth({let left=v_standard_20.get();if c.truth(left){B(!c.truth(v_connecting_18.get()))}else{left}}){let _=c.wait(c.method(this,S("fill"),&[c.load("m_razer_codec",super::m_razer_codec::init,"RAZER_HYPERSHIFT_LAYER")?,c.load("m_drivers_razer_naga_hid",super::m_drivers_razer_naga_hid::init,"HYPERSHIFT_READS_PER_REFRESH")?])?)?;}
store(&v_hypershift_21,c.method(this,S("mappingsFor"),&[c.load("m_razer_codec",super::m_razer_codec::init,"RAZER_HYPERSHIFT_LAYER")?])?);
return Ok({let v_obj_22=c.obj(&[]);c.copy(v_obj_22,v_status_19.get())?;
c.set(v_obj_22,S("ui"),{let v_obj_23=c.obj(&[]);c.copy(v_obj_23,c.get(v_status_19.get(),S("ui"))?)?;
c.set(v_obj_23,S("showAdvancedSection"),{let left=B(c.eq('v_opt_24: {c.get({let optional=c.get(v_status_19.get(),S("ui"))?;if optional.nil(){break 'v_opt_24 U;}optional},S("showAdvancedSection"))?},B(true)));if !c.truth(left){B(!c.eq(v_standard_20.get(),Null))}else{left}})?;v_obj_23})?;
c.set(v_obj_22,S("razerButtonMappings"),{let left=v_standard_20.get();if left.nil(){U}else{left}})?;
c.set(v_obj_22,S("razerHypershiftMappings"),{let left=v_hypershift_21.get();if left.nil(){U}else{left}})?;
c.set(v_obj_22,S("razerHypershiftWritable"),B(!c.eq(v_standard_20.get(),Null)))?;
c.set(v_obj_22,S("razerButtonOptions"),c.list(&{let mut v_v_25=Vec::new();v_v_25.extend(c.items(c.load("m_razer_codec",super::m_razer_codec::init,"NAGA_V2_HYPERSPEED_BUTTON_MAPPINGS")?)?);v_v_25}))?;
c.set(v_obj_22,S("razerButtonControls"),c.list(&{let mut v_v_26=Vec::new();v_v_26.extend(c.items(c.load("m_razer_codec",super::m_razer_codec::init,"NAGA_V2_HYPERSPEED_BUTTON_CONTROLS")?)?);v_v_26}))?;v_obj_22});
}
Ok(U)
}
// RazerNagaHidClient_readButtonMappings @ 86
fn v_RazerNagaHidClient_readButtonMappings_27(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_layer_28=Cell::new(U);
let v_v_29=arg(args,0);store(&v_layer_28,if v_v_29.undef(){c.load("m_razer_codec",super::m_razer_codec::init,"RAZER_STANDARD_LAYER")?}else{v_v_29});
{

let _=c.wait(c.method(this,S("fill"),&[v_layer_28.get(),{if c.truth(c.method(c.get(this,S("layers"))?,S("has"),&[v_layer_28.get()])?){c.load("m_drivers_razer_naga_hid",super::m_drivers_razer_naga_hid::init,"RETRIES_PER_REFRESH")?}else{D(f64::INFINITY)}}])?)?;
return Ok(c.method(this,S("mappingsFor"),&[v_layer_28.get()])?);
}
Ok(U)
}
// RazerNagaHidClient_mappingsFor @ 90
fn v_RazerNagaHidClient_mappingsFor_30(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_layer_31=Cell::new(U);
store(&v_layer_31,arg(args,0));
{
let v_mappings_32=Cell::new(U);
store(&v_mappings_32,'v_opt_33: {c.get({let optional=c.method(c.get(this,S("layers"))?,S("get"),&[v_layer_31.get()])?;if optional.nil(){break 'v_opt_33 U;}optional},S("mappings"))?});
return Ok({if c.truth({let left=v_mappings_32.get();if c.truth(left){B(c.cmp(c.get(c.method(c.global("Object"),S("keys"),&[v_mappings_32.get()])?,S("length"))?,D(0.0))>0.0)}else{left}}){{let v_obj_34=c.obj(&[]);c.copy(v_obj_34,v_mappings_32.get())?;v_obj_34}}else{Null}});
}
Ok(U)
}
// RazerNagaHidClient_fill @ 95
fn v_RazerNagaHidClient_fill_35(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_layer_36=Cell::new(U);
let v_budget_37=Cell::new(U);
store(&v_layer_36,arg(args,0));
store(&v_budget_37,arg(args,1));
{
let v_unread_38=Cell::new(U);
{let v_pending_40=Cell::new(U);store(&v_pending_40,c.method(c.get(this,S("reads"))?,S("get"),&[v_layer_36.get()])?);'v_loop_39: while c.truth(v_pending_40.get()){c.step()?;'v_loop_39_next: {let _=c.wait(v_pending_40.get())?;}let _={store(&v_pending_40,c.method(c.get(this,S("reads"))?,S("get"),&[v_layer_36.get()])?)};}}
store(&v_unread_38,{let left='v_opt_41: {c.get({let optional=c.method(c.get(this,S("layers"))?,S("get"),&[v_layer_36.get()])?;if optional.nil(){break 'v_opt_41 U;}optional},S("unread"))?};if left.nil(){c.new_(c.global("Set"),&[c.call(c.load("m_drivers_razer_naga_hid",super::m_drivers_razer_naga_hid::init,"layerControls")?,U,&[v_layer_36.get()])?])?}else{left}});
if c.truth(B(c.cmp(c.get(v_unread_38.get(),S("size"))?,D(0.0))>0.0)){let _=c.wait(c.method(this,S("runRead"),&[v_layer_36.get(),c.method(c.list(&{let mut v_v_42=Vec::new();v_v_42.extend(c.items(v_unread_38.get())?);v_v_42}),S("slice"),&[D(0.0),v_budget_37.get()])?])?)?;}
}
Ok(U)
}
// callback @ 109
fn v_callback_55(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(Null)
}
// callback @ 106
fn v_callback_49(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_controls_45=caps[0];
let v_layer_44=caps[1];
let v_generation_46=caps[2];


{
let v_results_50=Cell::new(U);
let v_next_51=Cell::new(U);
store(&v_results_50,c.list(&[]));
{'v_loop_52: for elem in c.items(c.val(v_controls_45))?{c.step()?;let v_control_53=Cell::new(U);store(&v_control_53,elem);'v_loop_52_next: {{
let v_record_54=Cell::new(U);
store(&v_record_54,c.wait(c.method(c.method(this,S("readRecord"),&[v_control_53.get(),c.val(v_layer_44)])?,S("catch"),&[c.func(v_callback_55,false,Some(this),&[])])?)?);
let _=c.method(v_results_50.get(),S("push"),&[c.list(&[v_control_53.get(),{if c.truth(v_record_54.get()){c.call(c.load("m_drivers_razer_naga_hid",super::m_drivers_razer_naga_hid::init,"labelForRecord")?,U,&[v_record_54.get()])?}else{Null}}])])?;
}}}}
if c.truth(B(!c.eq(c.val(v_generation_46),c.get(this,S("generation"))?))){return Ok(U);}
store(&v_next_51,{let left=c.method(c.get(this,S("layers"))?,S("get"),&[c.val(v_layer_44)])?;if left.nil(){c.obj(&[(S("mappings"),c.obj(&[])),
(S("unread"),c.new_(c.global("Set"),&[c.call(c.load("m_drivers_razer_naga_hid",super::m_drivers_razer_naga_hid::init,"layerControls")?,U,&[c.val(v_layer_44)])?])?)])}else{left}});
{'v_loop_56: for elem in c.items(v_results_50.get())?{c.step()?;let v_control_57=Cell::new(U);
let v_label_58=Cell::new(U);let v_v_59=elem;store(&v_control_57,c.get(v_v_59,D(0.0))?);store(&v_label_58,c.get(v_v_59,D(1.0))?);'v_loop_56_next: {{

if c.truth(v_label_58.get()){{

let _={let obj=c.get(v_next_51.get(),S("mappings"))?;let key=v_control_57.get();c.set(obj,key,v_label_58.get())?};
let _=c.method(c.get(v_next_51.get(),S("unread"))?,S("delete"),&[v_control_57.get()])?;
}}else{{

let _=c.method(c.get(v_next_51.get(),S("unread"))?,S("delete"),&[v_control_57.get()])?;
let _=c.method(c.get(v_next_51.get(),S("unread"))?,S("add"),&[v_control_57.get()])?;
}}
}}}}
let _=c.method(c.get(this,S("layers"))?,S("set"),&[c.val(v_layer_44),v_next_51.get()])?;
}
Ok(U)
}
// callback @ 129
fn v_callback_60(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_layer_44=caps[0];
let v_tracked_48=caps[1];


{

if c.truth(B(c.eq(c.method(c.get(this,S("reads"))?,S("get"),&[c.val(v_layer_44)])?,c.val(v_tracked_48)))){let _=c.method(c.get(this,S("reads"))?,S("delete"),&[c.val(v_layer_44)])?;}
}
Ok(U)
}
// RazerNagaHidClient_runRead @ 104
fn v_RazerNagaHidClient_runRead_43(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_layer_44=c.slot(U);
let v_controls_45=c.slot(U);
c.assign(v_layer_44,arg(args,0));
c.assign(v_controls_45,arg(args,1));
{
let v_generation_46=c.slot(U);
let v_run_47=Cell::new(U);
let v_tracked_48=c.slot(U);
c.assign(v_generation_46,c.get(this,S("generation"))?);
store(&v_run_47,c.call(c.func(v_callback_49,true,Some(this),&[v_controls_45,v_layer_44,v_generation_46]),U,&[])?);
c.assign(v_tracked_48,c.method(v_run_47.get(),S("finally"),&[c.func(v_callback_60,false,Some(this),&[v_layer_44,v_tracked_48])])?);
let _=c.method(c.get(this,S("reads"))?,S("set"),&[c.val(v_layer_44),c.val(v_tracked_48)])?;
return Ok(c.val(v_tracked_48));
}
Ok(U)
}
// RazerNagaHidClient_setButtonMapping @ 136
fn v_RazerNagaHidClient_setButtonMapping_61(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_control_62=Cell::new(U);
let v_mapping_63=Cell::new(U);
let v_layer_64=Cell::new(U);
store(&v_control_62,arg(args,0));
store(&v_mapping_63,arg(args,1));
let v_v_65=arg(args,2);store(&v_layer_64,if v_v_65.undef(){c.load("m_razer_codec",super::m_razer_codec::init,"RAZER_STANDARD_LAYER")?}else{v_v_65});
{

let _=c.wait(c.method(this,S("writeConfirmed"),&[v_control_62.get(),v_layer_64.get(),c.call(c.load("m_razer_codec",super::m_razer_codec::init,"razerSetNagaButtonCommand")?,U,&[v_control_62.get(),v_mapping_63.get(),v_layer_64.get()])?,v_mapping_63.get()])?)?;
return Ok(v_mapping_63.get());
}
Ok(U)
}
// RazerNagaHidClient_setKeyboardMapping @ 140
fn v_RazerNagaHidClient_setKeyboardMapping_66(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_control_67=Cell::new(U);
let v_key_68=Cell::new(U);
let v_layer_69=Cell::new(U);
store(&v_control_67,arg(args,0));
store(&v_key_68,arg(args,1));
let v_v_70=arg(args,2);store(&v_layer_69,if v_v_70.undef(){c.load("m_razer_codec",super::m_razer_codec::init,"RAZER_STANDARD_LAYER")?}else{v_v_70});
{
let v_label_71=Cell::new(U);
store(&v_label_71,c.call(c.load("m_razer_codec",super::m_razer_codec::init,"razerKeyLabel")?,U,&[v_key_68.get()])?);
let _=c.wait(c.method(this,S("writeConfirmed"),&[v_control_67.get(),v_layer_69.get(),c.call(c.load("m_razer_codec",super::m_razer_codec::init,"razerSetNagaKeyboardCommand")?,U,&[v_control_67.get(),v_key_68.get(),v_layer_69.get()])?,v_label_71.get()])?)?;
return Ok(v_label_71.get());
}
Ok(U)
}
// RazerNagaHidClient_setToggleControl @ 150
fn v_RazerNagaHidClient_setToggleControl_72(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_control_73=Cell::new(U);
let v__label_74=Cell::new(U);
store(&v_control_73,arg(args,0));
store(&v__label_74,arg(args,1));
{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("The Naga V2 HyperSpeed has no two-state "),c.call(c.global("String"),U,&[v_control_73.get()])?,S(" control; set it as a button instead.")])])?);
}
Ok(U)
}
// RazerNagaHidClient_writeConfirmed @ 161
fn v_RazerNagaHidClient_writeConfirmed_75(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_control_76=Cell::new(U);
let v_layer_77=Cell::new(U);
let v_command_78=Cell::new(U);
let v_label_79=Cell::new(U);
store(&v_control_76,arg(args,0));
store(&v_layer_77,arg(args,1));
store(&v_command_78,arg(args,2));
store(&v_label_79,arg(args,3));
{
let v_record_80=Cell::new(U);
let v_confirmed_81=Cell::new(U);
{let v_pending_83=Cell::new(U);store(&v_pending_83,c.method(c.get(this,S("reads"))?,S("get"),&[v_layer_77.get()])?);'v_loop_82: while c.truth(v_pending_83.get()){c.step()?;'v_loop_82_next: {let _=c.wait(v_pending_83.get())?;}let _={store(&v_pending_83,c.method(c.get(this,S("reads"))?,S("get"),&[v_layer_77.get()])?)};}}
{let result=match (||->Result<Flow,V>{{

let _=c.wait(c.method(this,S("request"),&[v_command_78.get()])?)?;
}Ok(Flow::Next)})(){Err(caught)=>(||->Result<Flow,V>{let v_error_84=Cell::new(U);store(&v_error_84,caught);{

if c.truth(B(!c.truth({let left=B(c.is_a(v_error_84.get(),c.load("m_razer_codec",super::m_razer_codec::init,"RazerProtocolError")?));if c.truth(left){c.get(v_error_84.get(),S("stale"))?}else{left}}))){return Err(v_error_84.get());}
}Ok(Flow::Next)})(),other=>other};match result? {Flow::Next=>{},Flow::Return(v)=>{return Ok(v);},Flow::Break=>{unreachable!();},Flow::Continue=>{unreachable!();}}}
store(&v_record_80,U);
{let result=match (||->Result<Flow,V>{{

let _={store(&v_record_80,c.wait(c.method(this,S("readRecord"),&[v_control_76.get(),v_layer_77.get()])?)?)};
}Ok(Flow::Next)})(){Err(caught)=>(||->Result<Flow,V>{let v_error_85=Cell::new(U);store(&v_error_85,caught);{

let _='v_opt_86: {c.method(c.get({let optional=c.method(c.get(this,S("layers"))?,S("get"),&[v_layer_77.get()])?;if optional.nil(){break 'v_opt_86 U;}optional},S("unread"))?,S("add"),&[v_control_76.get()])?};
return Err(v_error_85.get());
}Ok(Flow::Next)})(),other=>other};match result? {Flow::Next=>{},Flow::Return(v)=>{return Ok(v);},Flow::Break=>{unreachable!();},Flow::Continue=>{unreachable!();}}}
store(&v_confirmed_81,c.call(c.load("m_razer_codec",super::m_razer_codec::init,"razerButtonActionMatches")?,U,&[v_command_78.get(),v_record_80.get()])?);
let _=c.method(this,S("remember"),&[v_control_76.get(),v_layer_77.get(),{if c.truth(v_confirmed_81.get()){v_label_79.get()}else{c.call(c.load("m_drivers_razer_naga_hid",super::m_drivers_razer_naga_hid::init,"labelForRecord")?,U,&[v_record_80.get()])?}}])?;
if c.truth(B(!c.truth(v_confirmed_81.get()))){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("The mouse kept "),c.call(c.load("m_drivers_razer_naga_hid",super::m_drivers_razer_naga_hid::init,"labelForRecord")?,U,&[v_record_80.get()])?,S(" for "),c.get(c.load("m_razer_codec",super::m_razer_codec::init,"RAZER_BUTTON_CONTROL_LABEL")?,v_control_76.get())?,S(" instead of "),v_label_79.get(),S(".")])])?);
}}
}
Ok(U)
}
// RazerNagaHidClient_remember @ 188
fn v_RazerNagaHidClient_remember_87(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_control_88=Cell::new(U);
let v_layer_89=Cell::new(U);
let v_label_90=Cell::new(U);
store(&v_control_88,arg(args,0));
store(&v_layer_89,arg(args,1));
store(&v_label_90,arg(args,2));
{
let v_state_91=Cell::new(U);
store(&v_state_91,c.method(c.get(this,S("layers"))?,S("get"),&[v_layer_89.get()])?);
if c.truth(B(!c.truth(v_state_91.get()))){return Ok(U);}
let _={let obj=c.get(v_state_91.get(),S("mappings"))?;let key=v_control_88.get();c.set(obj,key,v_label_90.get())?};
let _=c.method(c.get(v_state_91.get(),S("unread"))?,S("delete"),&[v_control_88.get()])?;
}
Ok(U)
}
// RazerNagaHidClient_readRecord @ 200
fn v_RazerNagaHidClient_readRecord_92(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_control_93=Cell::new(U);
let v_layer_94=Cell::new(U);
store(&v_control_93,arg(args,0));
store(&v_layer_94,arg(args,1));
{
let v_reply_95=Cell::new(U);
store(&v_reply_95,Null);
{let v_attempt_97=Cell::new(U);store(&v_attempt_97,D(0.0));'v_loop_96: while c.truth(B(c.cmp(v_attempt_97.get(),c.load("m_drivers_razer_naga_hid",super::m_drivers_razer_naga_hid::init,"RECORD_READ_ATTEMPTS")?)<0.0)){c.step()?;'v_loop_96_next: {{

let _={store(&v_reply_95,c.wait(c.method(this,S("request"),&[c.call(c.load("m_razer_codec",super::m_razer_codec::init,"razerReadButtonMappingCommand")?,U,&[v_control_93.get(),v_layer_94.get()])?])?)?)};
if c.truth(c.call(c.load("m_razer_codec",super::m_razer_codec::init,"razerButtonRecordIsFor")?,U,&[v_reply_95.get(),v_control_93.get()])?){return Ok(v_reply_95.get());}
}}let _={let old=v_attempt_97.get();let new=c.add(old,D(1.0));store(&v_attempt_97,new);new};}}
return Err(c.new_(c.global("Error"),&[c.concat(&[S("The mouse did not return a button record for "),c.get(c.load("m_razer_codec",super::m_razer_codec::init,"RAZER_BUTTON_CONTROL_LABEL")?,v_control_93.get())?,S(" (last reply "),c.call(c.load("m_drivers_razer_naga_hid",super::m_drivers_razer_naga_hid::init,"hex")?,U,&[{let left=v_reply_95.get();if left.nil(){c.new_(c.global("Uint8Array"),&[])?}else{left}}])?,S(").")])])?);
}
Ok(U)
}
// RazerNagaHidClient_fields @ 0
fn v_RazerNagaHidClient_fields_98(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

let _={let obj=this;let key=S("layers");c.set(obj,key,c.new_(c.global("Map"),&[])?)?};
let _={let obj=this;let key=S("reads");c.set(obj,key,c.new_(c.global("Map"),&[])?)?};
let _={let obj=this;let key=S("generation");c.set(obj,key,D(0.0))?};
}
Ok(U)
}
