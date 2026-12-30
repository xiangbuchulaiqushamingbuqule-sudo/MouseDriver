// Native Rust port of @openmouse/protocol 0.92.0. AGPL-3.0-or-later. See tools/translate.mjs.
// drivers/glorious/model-i-hid.js
use crate::*;
pub(super) fn init(c:&Ctx)->R{
let this=U;
c.define("m_drivers_glorious_model_i_hid","toHex",c.func(v_toHex_1,false,None,&[]));
c.define("m_drivers_glorious_model_i_hid","parseColor",c.func(v_parseColor_8,false,None,&[]));
c.define("m_drivers_glorious_model_i_hid","withValue",c.func(v_withValue_11,false,None,&[]));
c.define("m_drivers_glorious_model_i_hid","hasConfigCollection",c.func(v_hasConfigCollection_19,false,None,&[]));
c.define("m_drivers_glorious_model_i_hid","ANSWER_DELAY_MS",D(80.0));
c.define("m_drivers_glorious_model_i_hid","BUSY_RETRY_MS",D(50.0));
c.define("m_drivers_glorious_model_i_hid","BUSY_ATTEMPTS",D(4.0));
c.define("m_drivers_glorious_model_i_hid","STALE_READ_RETRY_MS",c.list(&[D(100.0),D(250.0),D(500.0)]));
c.define("m_drivers_glorious_model_i_hid","VERIFY_RETRY_MS",c.list(&[D(300.0),D(1000.0)]));
c.define("m_drivers_glorious_model_i_hid","WRITE_ATTEMPTS",D(3.0));
c.define("m_drivers_glorious_model_i_hid","RESEND_PAUSE_MS",D(500.0));
c.define("m_drivers_glorious_model_i_hid","NAME",S("Glorious Model I"));
c.define("m_drivers_glorious_model_i_hid","LIFT_OFF",c.list(&[c.list(&[S("Low"),D(1.0)]),c.list(&[S("Medium"),D(2.0)])]));
c.define("m_drivers_glorious_model_i_hid","MODE_FOR_EFFECT",c.list(&[c.list(&[S("Off"),c.load("m_glorious_model_i_index",super::m_glorious_model_i_index::init,"GLORIOUS_MODEL_I_EFFECT_OFF")?]),c.list(&[S("Static"),c.load("m_glorious_model_i_index",super::m_glorious_model_i_index::init,"GLORIOUS_MODEL_I_EFFECT_SINGLE_COLOR")?]),c.list(&[S("Breathing single"),c.load("m_glorious_model_i_index",super::m_glorious_model_i_index::init,"GLORIOUS_MODEL_I_EFFECT_BREATHING_SINGLE")?]),c.list(&[S("Cycling"),c.load("m_glorious_model_i_index",super::m_glorious_model_i_index::init,"GLORIOUS_MODEL_I_EFFECT_GLORIOUS")?]),c.list(&[S("Wave"),c.load("m_glorious_model_i_index",super::m_glorious_model_i_index::init,"GLORIOUS_MODEL_I_EFFECT_WAVE")?])]));
c.define("m_drivers_glorious_model_i_hid","COLOR_MODES",c.list(&[S("Static"),S("Breathing single")]));
c.define("m_drivers_glorious_model_i_hid","SPEED_MODES",c.list(&[S("Breathing single"),S("Cycling"),S("Wave")]));
c.define("m_drivers_glorious_model_i_hid","LEVELS",c.list(&[D(10.0),D(20.0),D(30.0),D(40.0),D(50.0),D(60.0),D(70.0),D(80.0),D(90.0),D(100.0)]));
c.define("m_drivers_glorious_model_i_hid","DEFAULT_LEVEL",D(60.0));
c.define("m_drivers_glorious_model_i_hid","sleep",c.func(v_callback_27,false,Some(this),&[]));
c.define("m_drivers_glorious_model_i_hid","GloriousModelIHidClient",{let class=c.class("GloriousModelIHidClient",U,c.func(v_GloriousModelIHidClient_fields_287,false,None,&[]),c.func(v_GloriousModelIHidClient_constructor_31,false,None,&[]),&[(true,false,"isSupported",c.func(v_GloriousModelIHidClient_isSupported_33,false,None,&[])),
(false,false,"displayName",c.func(v_GloriousModelIHidClient_displayName_35,false,None,&[])),
(false,false,"getSupportedPollingRates",c.func(v_GloriousModelIHidClient_getSupportedPollingRates_36,false,None,&[])),
(false,false,"getDebounceOptions",c.func(v_GloriousModelIHidClient_getDebounceOptions_43,false,None,&[])),
(false,false,"getDpiOptions",c.func(v_GloriousModelIHidClient_getDpiOptions_45,false,None,&[])),
(false,false,"open",c.func(v_GloriousModelIHidClient_open_49,true,None,&[])),
(false,false,"close",c.func(v_GloriousModelIHidClient_close_50,true,None,&[])),
(false,false,"readStatus",c.func(v_GloriousModelIHidClient_readStatus_51,true,None,&[])),
(false,false,"setProfile",c.func(v_GloriousModelIHidClient_setProfile_55,true,None,&[])),
(false,false,"setPollingRate",c.func(v_GloriousModelIHidClient_setPollingRate_62,true,None,&[])),
(false,false,"setDebounceTime",c.func(v_GloriousModelIHidClient_setDebounceTime_67,true,None,&[])),
(false,false,"setLiftOffDistance",c.func(v_GloriousModelIHidClient_setLiftOffDistance_72,true,None,&[])),
(false,false,"setDpi",c.func(v_GloriousModelIHidClient_setDpi_82,true,None,&[])),
(false,false,"setDpiStageValue",c.func(v_GloriousModelIHidClient_setDpiStageValue_87,true,None,&[])),
(false,false,"setActiveDpiStage",c.func(v_GloriousModelIHidClient_setActiveDpiStage_93,true,None,&[])),
(false,false,"setDpiStageCount",c.func(v_GloriousModelIHidClient_setDpiStageCount_98,true,None,&[])),
(false,false,"setDpiStageColor",c.func(v_GloriousModelIHidClient_setDpiStageColor_115,true,None,&[])),
(false,false,"setLighting",c.func(v_GloriousModelIHidClient_setLighting_122,true,None,&[])),
(false,false,"status",c.func(v_GloriousModelIHidClient_status_148,false,None,&[])),
(false,false,"uiHints",c.func(v_GloriousModelIHidClient_uiHints_166,false,None,&[])),
(false,false,"lighting",c.func(v_GloriousModelIHidClient_lighting_172,false,None,&[])),
(false,false,"unavailableStatus",c.func(v_GloriousModelIHidClient_unavailableStatus_183,false,None,&[])),
(false,false,"assertDpi",c.func(v_GloriousModelIHidClient_assertDpi_185,false,None,&[])),
(false,false,"assertStage",c.func(v_GloriousModelIHidClient_assertStage_187,false,None,&[])),
(false,false,"writePerformance",c.func(v_GloriousModelIHidClient_writePerformance_190,true,None,&[])),
(false,false,"write",c.func(v_GloriousModelIHidClient_write_204,true,None,&[])),
(false,false,"readActive",c.func(v_GloriousModelIHidClient_readActive_245,true,None,&[])),
(false,false,"readActiveProfile",c.func(v_GloriousModelIHidClient_readActiveProfile_248,true,None,&[])),
(false,false,"readProfile",c.func(v_GloriousModelIHidClient_readProfile_250,true,None,&[])),
(false,false,"readProfileAnswer",c.func(v_GloriousModelIHidClient_readProfileAnswer_254,true,None,&[])),
(false,false,"profileAnswer",c.func(v_GloriousModelIHidClient_profileAnswer_257,true,None,&[])),
(false,false,"read",c.func(v_GloriousModelIHidClient_read_260,true,None,&[])),
(false,false,"answerStatus",c.func(v_GloriousModelIHidClient_answerStatus_265,true,None,&[])),
(false,false,"send",c.func(v_GloriousModelIHidClient_send_268,true,None,&[])),
(false,false,"receive",c.func(v_GloriousModelIHidClient_receive_270,true,None,&[])),
(false,false,"run",c.func(v_GloriousModelIHidClient_run_282,false,None,&[]))]);class});
Ok(U)
}
// callback @ 41
fn v_callback_6(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_byte_7=Cell::new(U);
store(&v_byte_7,arg(args,0));
Ok(c.method(c.method(v_byte_7.get(),S("toString"),&[D(16.0)])?,S("padStart"),&[D(2.0),S("0")])?)
}
// toHex @ 40
fn v_toHex_1(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_r_2=Cell::new(U);
let v_g_3=Cell::new(U);
let v_b_4=Cell::new(U);
let v_v_5=arg(args,0);store(&v_r_2,c.get(v_v_5,S("r"))?);store(&v_g_3,c.get(v_v_5,S("g"))?);store(&v_b_4,c.get(v_v_5,S("b"))?);
{

return Ok(c.concat(&[S("#"),c.method(c.method(c.list(&[v_r_2.get(),v_g_3.get(),v_b_4.get()]),S("map"),&[c.func(v_callback_6,false,Some(this),&[])])?,S("join"),&[S("")])?,S("")]));
}
Ok(U)
}
// parseColor @ 43
fn v_parseColor_8(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_color_9=Cell::new(U);
store(&v_color_9,arg(args,0));
{
let v_match_10=Cell::new(U);
store(&v_match_10,c.method(c.pattern("^#([0-9a-f]{2})([0-9a-f]{2})([0-9a-f]{2})$","i"),S("exec"),&[v_color_9.get()])?);
if c.truth(B(!c.truth(v_match_10.get()))){return Err(c.new_(c.global("Error"),&[c.concat(&[S("Colour \""),v_color_9.get(),S("\" is not #rrggbb.")])])?);}
return Ok(c.obj(&[(S("r"),c.call(c.global("parseInt"),U,&[c.get(v_match_10.get(),D(1.0))?,D(16.0)])?),
(S("g"),c.call(c.global("parseInt"),U,&[c.get(v_match_10.get(),D(2.0))?,D(16.0)])?),
(S("b"),c.call(c.global("parseInt"),U,&[c.get(v_match_10.get(),D(3.0))?,D(16.0)])?)]));
}
Ok(U)
}
// callback @ 50
fn v_callback_14(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_left_15=Cell::new(U);
let v_right_16=Cell::new(U);
store(&v_left_15,arg(args,0));
store(&v_right_16,arg(args,1));
Ok(D(c.num(v_left_15.get())-c.num(v_right_16.get())))
}
// withValue @ 49
fn v_withValue_11(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_levels_12=Cell::new(U);
let v_value_13=Cell::new(U);
store(&v_levels_12,arg(args,0));
store(&v_value_13,arg(args,1));
{

return Ok(c.method(c.list(&{let mut v_v_17=Vec::new();v_v_17.extend(c.items(c.new_(c.global("Set"),&[c.list(&{let mut v_v_18=Vec::new();v_v_18.extend(c.items(v_levels_12.get())?);v_v_18.push(v_value_13.get());v_v_18})])?)?);v_v_17}),S("sort"),&[c.func(v_callback_14,false,Some(this),&[])])?);
}
Ok(U)
}
// callback @ 55
fn v_callback_23(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_report_24=Cell::new(U);
store(&v_report_24,arg(args,0));
Ok(B(c.eq(c.get(v_report_24.get(),S("reportId"))?,c.load("m_glorious_model_i_index",super::m_glorious_model_i_index::init,"GLORIOUS_MODEL_I_COMMAND_REPORT_ID")?)))
}
// callback @ 56
fn v_callback_25(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_report_26=Cell::new(U);
store(&v_report_26,arg(args,0));
Ok(B(c.eq(c.get(v_report_26.get(),S("reportId"))?,c.load("m_glorious_model_i_index",super::m_glorious_model_i_index::init,"GLORIOUS_MODEL_I_BULK_REPORT_ID")?)))
}
// callback @ 53
fn v_callback_21(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_collection_22=Cell::new(U);
store(&v_collection_22,arg(args,0));
Ok({let left={let left={let left={let left=B(c.eq(c.get(v_collection_22.get(),S("usagePage"))?,c.load("m_glorious_model_i_index",super::m_glorious_model_i_index::init,"GLORIOUS_MODEL_I_USAGE_PAGE")?));if c.truth(left){B(c.eq(c.get(v_collection_22.get(),S("usage"))?,c.load("m_glorious_model_i_index",super::m_glorious_model_i_index::init,"GLORIOUS_MODEL_I_USAGE")?))}else{left}};if c.truth(left){c.method({let left=c.get(v_collection_22.get(),S("featureReports"))?;if left.nil(){c.list(&[])}else{left}},S("some"),&[c.func(v_callback_23,false,Some(this),&[])])?}else{left}};if c.truth(left){c.method({let left=c.get(v_collection_22.get(),S("featureReports"))?;if left.nil(){c.list(&[])}else{left}},S("some"),&[c.func(v_callback_25,false,Some(this),&[])])?}else{left}};if !c.truth(left){c.call(c.load("m_drivers_glorious_model_i_hid",super::m_drivers_glorious_model_i_hid::init,"hasConfigCollection")?,U,&[{let left=c.get(v_collection_22.get(),S("children"))?;if left.nil(){c.list(&[])}else{left}}])?}else{left}})
}
// hasConfigCollection @ 52
fn v_hasConfigCollection_19(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_collections_20=Cell::new(U);
store(&v_collections_20,arg(args,0));
{

return Ok(c.method(v_collections_20.get(),S("some"),&[c.func(v_callback_21,false,Some(this),&[])])?);
}
Ok(U)
}
// callback @ 39
fn v_callback_29(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_ms_28=caps[0];
let v_resolve_30=Cell::new(U);
store(&v_resolve_30,arg(args,0));
Ok(c.call(c.global("setTimeout"),U,&[v_resolve_30.get(),c.val(v_ms_28)])?)
}
// callback @ 39
fn v_callback_27(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_ms_28=c.slot(U);
c.assign(v_ms_28,arg(args,0));
Ok(c.new_(c.global("Promise"),&[c.func(v_callback_29,false,Some(this),&[v_ms_28])])?)
}
// GloriousModelIHidClient_constructor @ 73
fn v_GloriousModelIHidClient_constructor_31(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_32=Cell::new(U);
store(&v_device_32,arg(args,0));
{

let _={let obj=this;let key=S("device");c.set(obj,key,v_device_32.get())?};
}
Ok(U)
}
// GloriousModelIHidClient_isSupported @ 76
fn v_GloriousModelIHidClient_isSupported_33(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_34=Cell::new(U);
store(&v_device_34,arg(args,0));
{

return Ok({let left={let left=B(c.eq(c.get(v_device_34.get(),S("vendorId"))?,c.load("m_glorious_model_i_index",super::m_glorious_model_i_index::init,"GLORIOUS_MODEL_I_VENDOR_ID")?));if c.truth(left){B(c.eq(c.get(v_device_34.get(),S("productId"))?,c.load("m_glorious_model_i_index",super::m_glorious_model_i_index::init,"GLORIOUS_MODEL_I_PRODUCT_ID")?))}else{left}};if c.truth(left){c.call(c.load("m_drivers_glorious_model_i_hid",super::m_drivers_glorious_model_i_hid::init,"hasConfigCollection")?,U,&[c.get(v_device_34.get(),S("collections"))?])?}else{left}});
}
Ok(U)
}
// GloriousModelIHidClient_displayName @ 81
fn v_GloriousModelIHidClient_displayName_35(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.load("m_drivers_glorious_model_i_hid",super::m_drivers_glorious_model_i_hid::init,"NAME")?);
}
Ok(U)
}
// callback @ 85
fn v_callback_37(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_left_38=Cell::new(U);
let v_right_39=Cell::new(U);
store(&v_left_38,arg(args,0));
store(&v_right_39,arg(args,1));
Ok(D(c.num(v_left_38.get())-c.num(v_right_39.get())))
}
// callback @ 85
fn v_callback_40(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_hertz_41=Cell::new(U);
let v_v_42=arg(args,0);store(&v_hertz_41,c.get(v_v_42,D(0.0))?);
Ok(v_hertz_41.get())
}
// GloriousModelIHidClient_getSupportedPollingRates @ 84
fn v_GloriousModelIHidClient_getSupportedPollingRates_36(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.method(c.method(c.load("m_glorious_model_i_index",super::m_glorious_model_i_index::init,"GLORIOUS_MODEL_I_POLLING_RATES")?,S("map"),&[c.func(v_callback_40,false,Some(this),&[])])?,S("sort"),&[c.func(v_callback_37,false,Some(this),&[])])?);
}
Ok(U)
}
// GloriousModelIHidClient_getDebounceOptions @ 87
fn v_GloriousModelIHidClient_getDebounceOptions_43(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.list(&{let mut v_v_44=Vec::new();v_v_44.extend(c.items(c.load("m_glorious_model_i_index",super::m_glorious_model_i_index::init,"GLORIOUS_MODEL_I_DEBOUNCE_MS")?)?);v_v_44}));
}
Ok(U)
}
// GloriousModelIHidClient_getDpiOptions @ 90
fn v_GloriousModelIHidClient_getDpiOptions_45(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_options_46=Cell::new(U);
store(&v_options_46,c.list(&[]));
{let v_dpi_48=Cell::new(U);store(&v_dpi_48,c.load("m_glorious_model_i_index",super::m_glorious_model_i_index::init,"GLORIOUS_MODEL_I_DPI_MIN")?);'v_loop_47: while c.truth(B(c.cmp(v_dpi_48.get(),c.load("m_glorious_model_i_index",super::m_glorious_model_i_index::init,"GLORIOUS_MODEL_I_DPI_MAX")?)<=0.0)){c.step()?;'v_loop_47_next: {let _=c.method(v_options_46.get(),S("push"),&[v_dpi_48.get()])?;}let _={let old=v_dpi_48.get();let new=c.add(old,c.load("m_glorious_model_i_index",super::m_glorious_model_i_index::init,"GLORIOUS_MODEL_I_DPI_STEP")?);store(&v_dpi_48,new);new};}}
return Ok(v_options_46.get());
}
Ok(U)
}
// GloriousModelIHidClient_open @ 96
fn v_GloriousModelIHidClient_open_49(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

if c.truth(B(!c.truth(c.get(c.get(this,S("device"))?,S("opened"))?))){let _=c.wait(c.method(c.get(this,S("device"))?,S("open"),&[])?)?;}
}
Ok(U)
}
// GloriousModelIHidClient_close @ 100
fn v_GloriousModelIHidClient_close_50(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

if c.truth(c.get(c.get(this,S("device"))?,S("opened"))?){let _=c.wait(c.method(c.get(this,S("device"))?,S("close"),&[])?)?;}
}
Ok(U)
}
// callback @ 110
fn v_callback_52(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_state_53=Cell::new(U);
let _=c.wait(c.method(this,S("open"),&[])?)?;
store(&v_state_53,U);
{let result=match (||->Result<Flow,V>{{

let _={store(&v_state_53,c.wait(c.method(this,S("readActive"),&[])?)?)};
}Ok(Flow::Next)})(){Err(caught)=>(||->Result<Flow,V>{let v_error_54=Cell::new(U);store(&v_error_54,caught);{

return Ok(Flow::Return(c.method(this,S("unavailableStatus"),&[v_error_54.get()])?));
}Ok(Flow::Next)})(),other=>other};match result? {Flow::Next=>{},Flow::Return(v)=>{return Ok(v);},Flow::Break=>{unreachable!();},Flow::Continue=>{unreachable!();}}}
return Ok(c.method(this,S("status"),&[c.get(v_state_53.get(),S("profile"))?])?);
}
Ok(U)
}
// GloriousModelIHidClient_readStatus @ 109
fn v_GloriousModelIHidClient_readStatus_51(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.wait(c.method(this,S("run"),&[c.func(v_callback_52,true,Some(this),&[])])?)?);
}
Ok(U)
}
// callback @ 124
fn v_callback_58(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_frame_57=caps[0];
let v_profile_56=caps[1];


{

let _=c.wait(c.method(this,S("open"),&[])?)?;
{let v_attempt_60=Cell::new(U);store(&v_attempt_60,D(0.0));'v_loop_59: while true{c.step()?;'v_loop_59_next: {{
let v_status_61=Cell::new(U);
let _=c.wait(c.method(this,S("send"),&[c.val(v_frame_57)])?)?;
store(&v_status_61,c.wait(c.method(this,S("answerStatus"),&[c.load("m_glorious_model_i_index",super::m_glorious_model_i_index::init,"GLORIOUS_MODEL_I_COMMAND_REPORT_ID")?,c.load("m_glorious_model_i_index",super::m_glorious_model_i_index::init,"GLORIOUS_MODEL_I_COMMAND_LENGTH")?])?)?);
if c.truth(B(c.eq(c.wait(c.method(this,S("readActiveProfile"),&[])?)?,c.val(v_profile_56)))){return Ok(U);}
if c.truth({let left=B(!c.eq(v_status_61.get(),c.load("m_glorious_model_i_index",super::m_glorious_model_i_index::init,"GLORIOUS_MODEL_I_STATUS_OK")?));if c.truth(left){B(c.eq(v_attempt_60.get(),D(0.0)))}else{left}}){{

let _=c.wait(c.call(c.load("m_drivers_glorious_model_i_hid",super::m_drivers_glorious_model_i_hid::init,"sleep")?,U,&[c.load("m_drivers_glorious_model_i_hid",super::m_drivers_glorious_model_i_hid::init,"RESEND_PAUSE_MS")?])?)?;
break 'v_loop_59_next;
}}
return Err(c.new_(c.global("Error"),&[{if c.truth(B(c.eq(v_status_61.get(),c.load("m_glorious_model_i_index",super::m_glorious_model_i_index::init,"GLORIOUS_MODEL_I_STATUS_OK")?))){c.concat(&[S("The "),c.load("m_drivers_glorious_model_i_hid",super::m_drivers_glorious_model_i_hid::init,"NAME")?,S(" acknowledged the profile change but is still on another profile.")])}else{c.concat(&[S("The "),c.load("m_drivers_glorious_model_i_hid",super::m_drivers_glorious_model_i_hid::init,"NAME")?,S(" refused the profile change (status 0x"),c.method(v_status_61.get(),S("toString"),&[D(16.0)])?,S(").")])}}])?);
}}let _={let old=v_attempt_60.get();let new=c.add(old,D(1.0));store(&v_attempt_60,new);old};}}
}
Ok(U)
}
// GloriousModelIHidClient_setProfile @ 122
fn v_GloriousModelIHidClient_setProfile_55(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_profile_56=c.slot(U);
c.assign(v_profile_56,arg(args,0));
{
let v_frame_57=c.slot(U);
c.assign(v_frame_57,c.call(c.load("m_glorious_model_i_index",super::m_glorious_model_i_index::init,"encodeGloriousModelIActivateProfile")?,U,&[c.val(v_profile_56)])?);
let _=c.wait(c.method(this,S("run"),&[c.func(v_callback_58,true,Some(this),&[v_frame_57,v_profile_56])])?)?;
return Ok(c.val(v_profile_56));
}
Ok(U)
}
// callback @ 144
fn v_callback_64(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_pollingRateHz_63=caps[0];
let v_table_65=Cell::new(U);
store(&v_table_65,arg(args,0));
Ok({let v_obj_66=c.obj(&[]);c.copy(v_obj_66,v_table_65.get())?;
c.set(v_obj_66,S("pollingHz"),c.val(v_pollingRateHz_63))?;v_obj_66})
}
// GloriousModelIHidClient_setPollingRate @ 142
fn v_GloriousModelIHidClient_setPollingRate_62(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_pollingRateHz_63=c.slot(U);
c.assign(v_pollingRateHz_63,arg(args,0));
{

let _=c.call(c.load("m_glorious_model_i_index",super::m_glorious_model_i_index::init,"gloriousModelIPollingWire")?,U,&[c.val(v_pollingRateHz_63)])?;
let _=c.wait(c.method(this,S("writePerformance"),&[c.func(v_callback_64,false,Some(this),&[v_pollingRateHz_63])])?)?;
return Ok(c.val(v_pollingRateHz_63));
}
Ok(U)
}
// callback @ 151
fn v_callback_69(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_milliseconds_68=caps[0];
let v_table_70=Cell::new(U);
store(&v_table_70,arg(args,0));
Ok({let v_obj_71=c.obj(&[]);c.copy(v_obj_71,v_table_70.get())?;
c.set(v_obj_71,S("debounceMs"),c.val(v_milliseconds_68))?;v_obj_71})
}
// GloriousModelIHidClient_setDebounceTime @ 147
fn v_GloriousModelIHidClient_setDebounceTime_67(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_milliseconds_68=c.slot(U);
c.assign(v_milliseconds_68,arg(args,0));
{

if c.truth(B(!c.truth(c.method(c.load("m_glorious_model_i_index",super::m_glorious_model_i_index::init,"GLORIOUS_MODEL_I_DEBOUNCE_MS")?,S("includes"),&[c.val(v_milliseconds_68)])?))){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S(""),c.load("m_drivers_glorious_model_i_hid",super::m_drivers_glorious_model_i_hid::init,"NAME")?,S(" debounce must be an even number of milliseconds 0-16.")])])?);
}}
let _=c.wait(c.method(this,S("writePerformance"),&[c.func(v_callback_69,false,Some(this),&[v_milliseconds_68])])?)?;
return Ok(c.val(v_milliseconds_68));
}
Ok(U)
}
// callback @ 155
fn v_callback_76(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_value_73=caps[0];
let v_name_77=Cell::new(U);
let v_v_78=arg(args,0);store(&v_name_77,c.get(v_v_78,D(0.0))?);
Ok(B(c.eq(v_name_77.get(),c.val(v_value_73))))
}
// callback @ 159
fn v_callback_79(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_millimetres_74=caps[0];
let v_table_80=Cell::new(U);
store(&v_table_80,arg(args,0));
Ok({let v_obj_81=c.obj(&[]);c.copy(v_obj_81,v_table_80.get())?;
c.set(v_obj_81,S("lodMm"),c.val(v_millimetres_74))?;v_obj_81})
}
// GloriousModelIHidClient_setLiftOffDistance @ 154
fn v_GloriousModelIHidClient_setLiftOffDistance_72(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_value_73=c.slot(U);
c.assign(v_value_73,arg(args,0));
{
let v_millimetres_74=c.slot(U);
c.assign(v_millimetres_74,'v_opt_75: {c.get({let optional=c.method(c.load("m_drivers_glorious_model_i_hid",super::m_drivers_glorious_model_i_hid::init,"LIFT_OFF")?,S("find"),&[c.func(v_callback_76,false,Some(this),&[v_value_73])])?;if optional.nil(){break 'v_opt_75 U;}optional},D(1.0))?});
if c.truth({let left=B(c.eq(c.val(v_millimetres_74),U));if !c.truth(left){B(!c.truth(c.method(c.load("m_glorious_model_i_index",super::m_glorious_model_i_index::init,"GLORIOUS_MODEL_I_LOD_MM")?,S("includes"),&[c.val(v_millimetres_74)])?))}else{left}}){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("The "),c.load("m_drivers_glorious_model_i_hid",super::m_drivers_glorious_model_i_hid::init,"NAME")?,S(" offers 1 mm (Low) and 2 mm (Medium) lift-off.")])])?);
}}
let _=c.wait(c.method(this,S("writePerformance"),&[c.func(v_callback_79,false,Some(this),&[v_millimetres_74])])?)?;
return Ok(c.val(v_value_73));
}
Ok(U)
}
// callback @ 165
fn v_callback_84(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_dpi_83=caps[0];
let v_table_85=Cell::new(U);
store(&v_table_85,arg(args,0));
{

let _={let obj=c.get(v_table_85.get(),S("stages"))?;let key=c.get(v_table_85.get(),S("activeStage"))?;c.set(obj,key,{let v_obj_86=c.obj(&[]);c.copy(v_obj_86,c.get(c.get(v_table_85.get(),S("stages"))?,c.get(v_table_85.get(),S("activeStage"))?)?)?;
c.set(v_obj_86,S("x"),c.val(v_dpi_83))?;
c.set(v_obj_86,S("y"),c.val(v_dpi_83))?;v_obj_86})?};
return Ok(v_table_85.get());
}
Ok(U)
}
// GloriousModelIHidClient_setDpi @ 163
fn v_GloriousModelIHidClient_setDpi_82(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_dpi_83=c.slot(U);
c.assign(v_dpi_83,arg(args,0));
{

let _=c.method(this,S("assertDpi"),&[c.val(v_dpi_83)])?;
let _=c.wait(c.method(this,S("writePerformance"),&[c.func(v_callback_84,false,Some(this),&[v_dpi_83])])?)?;
return Ok(c.val(v_dpi_83));
}
Ok(U)
}
// callback @ 174
fn v_callback_90(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_stage_88=caps[0];
let v_dpi_89=caps[1];
let v_table_91=Cell::new(U);
store(&v_table_91,arg(args,0));
{

let _=c.method(this,S("assertStage"),&[c.val(v_stage_88),c.get(c.get(v_table_91.get(),S("stages"))?,S("length"))?])?;
let _={let obj=c.get(v_table_91.get(),S("stages"))?;let key=c.val(v_stage_88);c.set(obj,key,{let v_obj_92=c.obj(&[]);c.copy(v_obj_92,c.get(c.get(v_table_91.get(),S("stages"))?,c.val(v_stage_88))?)?;
c.set(v_obj_92,S("x"),c.val(v_dpi_89))?;
c.set(v_obj_92,S("y"),c.val(v_dpi_89))?;v_obj_92})?};
return Ok(v_table_91.get());
}
Ok(U)
}
// GloriousModelIHidClient_setDpiStageValue @ 172
fn v_GloriousModelIHidClient_setDpiStageValue_87(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_stage_88=c.slot(U);
let v_dpi_89=c.slot(U);
c.assign(v_stage_88,arg(args,0));
c.assign(v_dpi_89,arg(args,1));
{

let _=c.method(this,S("assertDpi"),&[c.val(v_dpi_89)])?;
let _=c.wait(c.method(this,S("writePerformance"),&[c.func(v_callback_90,false,Some(this),&[v_stage_88,v_dpi_89])])?)?;
return Ok(c.val(v_dpi_89));
}
Ok(U)
}
// callback @ 182
fn v_callback_95(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_stage_94=caps[0];
let v_table_96=Cell::new(U);
store(&v_table_96,arg(args,0));
{

let _=c.method(this,S("assertStage"),&[c.val(v_stage_94),c.get(c.get(v_table_96.get(),S("stages"))?,S("length"))?])?;
return Ok({let v_obj_97=c.obj(&[]);c.copy(v_obj_97,v_table_96.get())?;
c.set(v_obj_97,S("activeStage"),c.val(v_stage_94))?;v_obj_97});
}
Ok(U)
}
// GloriousModelIHidClient_setActiveDpiStage @ 181
fn v_GloriousModelIHidClient_setActiveDpiStage_93(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_stage_94=c.slot(U);
c.assign(v_stage_94,arg(args,0));
{

let _=c.wait(c.method(this,S("writePerformance"),&[c.func(v_callback_95,false,Some(this),&[v_stage_94]),c.obj(&[(S("activeUnknownOk"),B(true))])])?)?;
return Ok(c.val(v_stage_94));
}
Ok(U)
}
// callback @ 199
fn v_callback_106(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_value_107=Cell::new(U);
store(&v_value_107,arg(args,0));
Ok({let left=B(c.cmp(v_value_107.get(),c.load("m_glorious_model_i_index",super::m_glorious_model_i_index::init,"GLORIOUS_MODEL_I_DPI_STORED_MIN")?)>=0.0);if c.truth(left){B(c.cmp(v_value_107.get(),c.load("m_glorious_model_i_index",super::m_glorious_model_i_index::init,"GLORIOUS_MODEL_I_DPI_MAX")?)<=0.0)}else{left}})
}
// callback @ 197
fn v_callback_100(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_count_99=caps[0];
let v_table_101=Cell::new(U);
let v_profile_102=Cell::new(U);
let v_report_103=Cell::new(U);
store(&v_table_101,arg(args,0));
store(&v_profile_102,arg(args,1));
store(&v_report_103,arg(args,2));
{
let v_stages_104=Cell::new(U);
let v_valid_105=Cell::new(U);
store(&v_stages_104,c.method(c.get(v_table_101.get(),S("stages"))?,S("slice"),&[D(0.0),c.val(v_count_99)])?);
store(&v_valid_105,c.func(v_callback_106,false,Some(this),&[]));
{let v_index_109=Cell::new(U);store(&v_index_109,c.get(v_stages_104.get(),S("length"))?);'v_loop_108: while c.truth(B(c.cmp(v_index_109.get(),c.val(v_count_99))<0.0)){c.step()?;'v_loop_108_next: {{
let v_slot_110=Cell::new(U);
let v_previous_111=Cell::new(U);
let v_fallback_112=Cell::new(U);
let v_offset_113=Cell::new(U);
store(&v_slot_110,c.get(c.get(v_profile_102.get(),S("slots"))?,v_index_109.get())?);
store(&v_previous_111,c.get(c.get(v_stages_104.get(),D(c.num(v_index_109.get())-c.num(D(1.0))))?,S("x"))?);
store(&v_fallback_112,c.method(c.global("Math"),S("min"),&[D(c.num(v_previous_111.get())*c.num(D(2.0))),c.load("m_glorious_model_i_index",super::m_glorious_model_i_index::init,"GLORIOUS_MODEL_I_DPI_MAX")?])?);
store(&v_offset_113,c.add(D(48.0),D(c.num(v_index_109.get())*c.num(D(3.0)))));
let _=c.method(v_stages_104.get(),S("push"),&[c.obj(&[(S("x"),{if c.truth(c.call(v_valid_105.get(),U,&[c.get(v_slot_110.get(),S("x"))?])?){c.get(v_slot_110.get(),S("x"))?}else{v_fallback_112.get()}}),
(S("y"),{if c.truth(c.call(v_valid_105.get(),U,&[c.get(v_slot_110.get(),S("y"))?])?){c.get(v_slot_110.get(),S("y"))?}else{v_fallback_112.get()}}),
(S("color"),c.obj(&[(S("r"),c.get(v_report_103.get(),v_offset_113.get())?),
(S("g"),c.get(v_report_103.get(),c.add(v_offset_113.get(),D(1.0)))?),
(S("b"),c.get(v_report_103.get(),c.add(v_offset_113.get(),D(2.0)))?)]))])])?;
}}let _={let old=v_index_109.get();let new=c.add(old,D(1.0));store(&v_index_109,new);old};}}
return Ok({let v_obj_114=c.obj(&[]);c.copy(v_obj_114,v_table_101.get())?;
c.set(v_obj_114,S("stages"),v_stages_104.get())?;
c.set(v_obj_114,S("activeStage"),c.method(c.global("Math"),S("min"),&[c.get(v_table_101.get(),S("activeStage"))?,D(c.num(c.val(v_count_99))-c.num(D(1.0)))])?)?;v_obj_114});
}
Ok(U)
}
// GloriousModelIHidClient_setDpiStageCount @ 193
fn v_GloriousModelIHidClient_setDpiStageCount_98(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_count_99=c.slot(U);
c.assign(v_count_99,arg(args,0));
{

if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[c.val(v_count_99)])?));if !c.truth(left){B(c.cmp(c.val(v_count_99),D(1.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(c.val(v_count_99),c.load("m_glorious_model_i_index",super::m_glorious_model_i_index::init,"GLORIOUS_MODEL_I_MAX_DPI_STAGES")?)>0.0)}else{left}}){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("The "),c.load("m_drivers_glorious_model_i_hid",super::m_drivers_glorious_model_i_hid::init,"NAME")?,S(" has 1 to "),c.load("m_glorious_model_i_index",super::m_glorious_model_i_index::init,"GLORIOUS_MODEL_I_MAX_DPI_STAGES")?,S(" DPI stages.")])])?);
}}
let _=c.wait(c.method(this,S("writePerformance"),&[c.func(v_callback_100,false,Some(this),&[v_count_99])])?)?;
return Ok(c.val(v_count_99));
}
Ok(U)
}
// callback @ 217
fn v_callback_119(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_stage_116=caps[0];
let v_rgb_118=caps[1];
let v_table_120=Cell::new(U);
store(&v_table_120,arg(args,0));
{

let _=c.method(this,S("assertStage"),&[c.val(v_stage_116),c.get(c.get(v_table_120.get(),S("stages"))?,S("length"))?])?;
let _={let obj=c.get(v_table_120.get(),S("stages"))?;let key=c.val(v_stage_116);c.set(obj,key,{let v_obj_121=c.obj(&[]);c.copy(v_obj_121,c.get(c.get(v_table_120.get(),S("stages"))?,c.val(v_stage_116))?)?;
c.set(v_obj_121,S("color"),c.val(v_rgb_118))?;v_obj_121})?};
return Ok(v_table_120.get());
}
Ok(U)
}
// GloriousModelIHidClient_setDpiStageColor @ 215
fn v_GloriousModelIHidClient_setDpiStageColor_115(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_stage_116=c.slot(U);
let v_color_117=Cell::new(U);
c.assign(v_stage_116,arg(args,0));
store(&v_color_117,arg(args,1));
{
let v_rgb_118=c.slot(U);
c.assign(v_rgb_118,c.call(c.load("m_drivers_glorious_model_i_hid",super::m_drivers_glorious_model_i_hid::init,"parseColor")?,U,&[v_color_117.get()])?);
let _=c.wait(c.method(this,S("writePerformance"),&[c.func(v_callback_119,false,Some(this),&[v_stage_116,v_rgb_118])])?)?;
return Ok(c.call(c.load("m_drivers_glorious_model_i_hid",super::m_drivers_glorious_model_i_hid::init,"toHex")?,U,&[c.val(v_rgb_118)])?);
}
Ok(U)
}
// callback @ 230
fn v_callback_127(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_lighting_123=caps[0];
let v_mode_128=Cell::new(U);
let v_v_129=arg(args,0);store(&v_mode_128,c.get(v_v_129,D(0.0))?);
Ok(B(c.eq(v_mode_128.get(),c.get(c.val(v_lighting_123),S("mode"))?)))
}
// callback @ 246
fn v_callback_144(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_slot_145=Cell::new(U);
store(&v_slot_145,arg(args,0));
Ok({let v_obj_146=c.obj(&[]);c.copy(v_obj_146,v_slot_145.get())?;v_obj_146})
}
// callback @ 239
fn v_callback_134(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_effect_124=caps[0];
let v_color_125=caps[1];
let v_lighting_123=caps[2];


{
let v_number_135=Cell::new(U);
let v_report_136=Cell::new(U);
let v_profile_137=Cell::new(U);
let v_next_138=Cell::new(U);
let v_expected_139=Cell::new(U);
let v_frame_140=Cell::new(U);
let v_count_141=Cell::new(U);
let _=c.wait(c.method(this,S("open"),&[])?)?;
let v_v_142=c.wait(c.method(this,S("readActive"),&[])?)?;store(&v_number_135,c.get(v_v_142,S("number"))?);store(&v_report_136,c.get(v_v_142,S("report"))?);store(&v_profile_137,c.get(v_v_142,S("profile"))?);
if c.truth(B(!c.truth(c.get(v_profile_137.get(),S("lighting"))?))){return Err(c.new_(c.global("Error"),&[c.concat(&[S("The "),c.load("m_drivers_glorious_model_i_hid",super::m_drivers_glorious_model_i_hid::init,"NAME")?,S("'s stored lighting is in a layout OpenMouse does not know, so it is left alone.")])])?);}
store(&v_next_138,{let v_obj_143=c.obj(&[]);c.copy(v_obj_143,c.get(v_profile_137.get(),S("lighting"))?)?;
c.set(v_obj_143,S("colors"),c.method(c.get(c.get(v_profile_137.get(),S("lighting"))?,S("colors"))?,S("map"),&[c.func(v_callback_144,false,Some(this),&[])])?)?;
c.set(v_obj_143,S("effect"),c.val(v_effect_124))?;v_obj_143});
if c.truth({let left=c.val(v_color_125);if c.truth(left){c.method(c.load("m_drivers_glorious_model_i_hid",super::m_drivers_glorious_model_i_hid::init,"COLOR_MODES")?,S("includes"),&[c.get(c.val(v_lighting_123),S("mode"))?])?}else{left}}){let _={let obj=c.get(v_next_138.get(),S("colors"))?;let key=D(0.0);c.set(obj,key,c.val(v_color_125))?};}
if c.truth(B(!c.loose(c.get(c.val(v_lighting_123),S("brightness"))?,Null))){let _={let obj=v_next_138.get();let key=S("brightness");c.set(obj,key,c.get(c.val(v_lighting_123),S("brightness"))?)?};}else{if c.truth({let left=B(c.eq(c.get(v_next_138.get(),S("brightness"))?,D(0.0)));if c.truth(left){B(!c.eq(c.val(v_effect_124),c.load("m_glorious_model_i_index",super::m_glorious_model_i_index::init,"GLORIOUS_MODEL_I_EFFECT_OFF")?))}else{left}}){let _={let obj=v_next_138.get();let key=S("brightness");c.set(obj,key,c.load("m_drivers_glorious_model_i_hid",super::m_drivers_glorious_model_i_hid::init,"DEFAULT_LEVEL")?)?};}}
if c.truth(B(!c.loose(c.get(c.val(v_lighting_123),S("speed"))?,Null))){let _={let obj=v_next_138.get();let key=S("speed");c.set(obj,key,c.get(c.val(v_lighting_123),S("speed"))?)?};}else{if c.truth({let left=B(c.eq(c.get(v_next_138.get(),S("speed"))?,D(0.0)));if c.truth(left){c.method(c.load("m_drivers_glorious_model_i_hid",super::m_drivers_glorious_model_i_hid::init,"SPEED_MODES")?,S("includes"),&[c.get(c.val(v_lighting_123),S("mode"))?])?}else{left}}){let _={let obj=v_next_138.get();let key=S("speed");c.set(obj,key,c.load("m_drivers_glorious_model_i_hid",super::m_drivers_glorious_model_i_hid::init,"DEFAULT_LEVEL")?)?};}}
store(&v_expected_139,c.method(v_report_136.get(),S("slice"),&[])?);
let _=c.method(v_expected_139.get(),S("set"),&[c.call(c.load("m_glorious_model_i_index",super::m_glorious_model_i_index::init,"gloriousModelILightingStorage")?,U,&[v_next_138.get()])?,c.load("m_glorious_model_i_index",super::m_glorious_model_i_index::init,"GLORIOUS_MODEL_I_OFFSET_LIGHTING")?])?;
store(&v_frame_140,c.call(c.load("m_glorious_model_i_index",super::m_glorious_model_i_index::init,"encodeGloriousModelILighting")?,U,&[v_number_135.get(),v_next_138.get()])?);
store(&v_count_141,c.load("m_glorious_model_i_index",super::m_glorious_model_i_index::init,"GLORIOUS_MODEL_I_OFFSET_LIGHTING_COLOR_COUNT")?);
let _=c.wait(c.method(this,S("write"),&[v_frame_140.get(),v_number_135.get(),v_report_136.get(),v_expected_139.get(),c.load("m_glorious_model_i_index",super::m_glorious_model_i_index::init,"GLORIOUS_MODEL_I_LIGHTING_REGION")?,c.new_(c.global("Map"),&[c.list(&[c.list(&[v_count_141.get(),c.list(&[c.get(v_report_136.get(),v_count_141.get())?,D(0.0),c.get(v_frame_140.get(),D(60.0))?])])])])?])?)?;
return Ok(c.method(this,S("lighting"),&[{let v_obj_147=c.obj(&[]);c.copy(v_obj_147,v_profile_137.get())?;
c.set(v_obj_147,S("lighting"),v_next_138.get())?;v_obj_147}])?);
}
Ok(U)
}
// GloriousModelIHidClient_setLighting @ 229
fn v_GloriousModelIHidClient_setLighting_122(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_lighting_123=c.slot(U);
c.assign(v_lighting_123,arg(args,0));
{
let v_effect_124=c.slot(U);
let v_color_125=c.slot(U);
c.assign(v_effect_124,'v_opt_126: {c.get({let optional=c.method(c.load("m_drivers_glorious_model_i_hid",super::m_drivers_glorious_model_i_hid::init,"MODE_FOR_EFFECT")?,S("find"),&[c.func(v_callback_127,false,Some(this),&[v_lighting_123])])?;if optional.nil(){break 'v_opt_126 U;}optional},D(1.0))?});
if c.truth(B(c.eq(c.val(v_effect_124),U))){return Err(c.new_(c.global("Error"),&[c.concat(&[S("The "),c.load("m_drivers_glorious_model_i_hid",super::m_drivers_glorious_model_i_hid::init,"NAME")?,S(" has no \""),c.get(c.val(v_lighting_123),S("mode"))?,S("\" lighting effect here.")])])?);}
{'v_loop_130: for elem in c.items(c.list(&[c.list(&[S("brightness"),c.get(c.val(v_lighting_123),S("brightness"))?]),c.list(&[S("speed"),c.get(c.val(v_lighting_123),S("speed"))?])]))?{c.step()?;let v_name_131=Cell::new(U);
let v_value_132=Cell::new(U);let v_v_133=elem;store(&v_name_131,c.get(v_v_133,D(0.0))?);store(&v_value_132,c.get(v_v_133,D(1.0))?);'v_loop_130_next: {{

if c.truth({let left=B(!c.loose(v_value_132.get(),Null));if c.truth(left){{let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_value_132.get()])?));if !c.truth(left){B(c.cmp(v_value_132.get(),D(0.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_value_132.get(),D(100.0))>0.0)}else{left}}}else{left}}){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("Model I lighting "),v_name_131.get(),S(" must be 0-100, got "),v_value_132.get(),S(".")])])?);
}}
}}}}
c.assign(v_color_125,{if c.truth(B(c.loose(c.get(c.val(v_lighting_123),S("color"))?,Null))){Null}else{c.call(c.load("m_drivers_glorious_model_i_hid",super::m_drivers_glorious_model_i_hid::init,"parseColor")?,U,&[c.get(c.val(v_lighting_123),S("color"))?])?}});
return Ok(c.method(this,S("run"),&[c.func(v_callback_134,true,Some(this),&[v_effect_124,v_color_125,v_lighting_123])])?);
}
Ok(U)
}
// callback @ 270
fn v_callback_154(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_stage_155=Cell::new(U);
store(&v_stage_155,arg(args,0));
Ok(c.get(v_stage_155.get(),S("x"))?)
}
// callback @ 272
fn v_callback_157(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_profile_149=caps[0];
let v_mm_158=Cell::new(U);
let v_v_159=arg(args,0);store(&v_mm_158,c.get(v_v_159,D(1.0))?);
Ok(B(c.eq(v_mm_158.get(),c.get(c.val(v_profile_149),S("lodMm"))?)))
}
// callback @ 282
fn v_callback_161(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_stage_162=Cell::new(U);
store(&v_stage_162,arg(args,0));
Ok(c.call(c.load("m_drivers_glorious_model_i_hid",super::m_drivers_glorious_model_i_hid::init,"toHex")?,U,&[c.get(v_stage_162.get(),S("color"))?])?)
}
// callback @ 288
fn v_callback_163(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_name_164=Cell::new(U);
let v_v_165=arg(args,0);store(&v_name_164,c.get(v_v_165,D(0.0))?);
Ok(v_name_164.get())
}
// GloriousModelIHidClient_status @ 269
fn v_GloriousModelIHidClient_status_148(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_profile_149=c.slot(U);
c.assign(v_profile_149,arg(args,0));
{
let v_stages_150=Cell::new(U);
let v_active_151=Cell::new(U);
let v_lodName_152=Cell::new(U);
let v_lighting_153=Cell::new(U);
store(&v_stages_150,c.method(c.get(c.val(v_profile_149),S("stages"))?,S("map"),&[c.func(v_callback_154,false,Some(this),&[])])?);
store(&v_active_151,c.get(c.val(v_profile_149),S("activeStage"))?);
store(&v_lodName_152,{let left='v_opt_156: {c.get({let optional=c.method(c.load("m_drivers_glorious_model_i_hid",super::m_drivers_glorious_model_i_hid::init,"LIFT_OFF")?,S("find"),&[c.func(v_callback_157,false,Some(this),&[v_profile_149])])?;if optional.nil(){break 'v_opt_156 U;}optional},D(0.0))?};if left.nil(){Null}else{left}});
store(&v_lighting_153,c.method(this,S("lighting"),&[c.val(v_profile_149)])?);
return Ok({let v_obj_160=c.obj(&[]);c.set(v_obj_160,S("brand"),S("Glorious"))?;
c.set(v_obj_160,S("name"),c.load("m_drivers_glorious_model_i_hid",super::m_drivers_glorious_model_i_hid::init,"NAME")?)?;
c.set(v_obj_160,S("ui"),c.method(this,S("uiHints"),&[c.val(v_profile_149)])?)?;
c.set(v_obj_160,S("batteryPercent"),Null)?;
c.set(v_obj_160,S("batteryState"),S("Unknown"))?;
c.set(v_obj_160,S("dpi"),{let left=c.get(v_stages_150.get(),{let left=v_active_151.get();if left.nil(){D(0.0)}else{left}})?;if left.nil(){D(0.0)}else{left}})?;
c.set(v_obj_160,S("dpiStages"),v_stages_150.get())?;
c.set(v_obj_160,S("dpiStageColors"),c.method(c.get(c.val(v_profile_149),S("stages"))?,S("map"),&[c.func(v_callback_161,false,Some(this),&[])])?)?;
c.copy(v_obj_160,{if c.truth(B(!c.eq(v_active_151.get(),Null))){c.obj(&[(S("activeDpiStage"),v_active_151.get())])}else{c.obj(&[])}})?;
c.set(v_obj_160,S("pollingRateHz"),c.get(c.val(v_profile_149),S("pollingHz"))?)?;
c.set(v_obj_160,S("supportedPollingRates"),c.method(this,S("getSupportedPollingRates"),&[])?)?;
c.set(v_obj_160,S("debounceMs"),c.get(c.val(v_profile_149),S("debounceMs"))?)?;
c.set(v_obj_160,S("liftOffDistance"),v_lodName_152.get())?;
c.set(v_obj_160,S("supportedLiftOffDistances"),c.method(c.load("m_drivers_glorious_model_i_hid",super::m_drivers_glorious_model_i_hid::init,"LIFT_OFF")?,S("map"),&[c.func(v_callback_163,false,Some(this),&[])])?)?;
c.set(v_obj_160,S("profileCount"),c.load("m_glorious_model_i_index",super::m_glorious_model_i_index::init,"GLORIOUS_MODEL_I_PROFILE_COUNT")?)?;
c.set(v_obj_160,S("activeProfile"),c.get(c.val(v_profile_149),S("profile"))?)?;
c.copy(v_obj_160,{if c.truth(v_lighting_153.get()){c.obj(&[(S("lighting"),v_lighting_153.get())])}else{c.obj(&[])}})?;
c.set(v_obj_160,S("connectionType"),S("Wired"))?;
c.set(v_obj_160,S("connectionDetail"),S("USB cable"))?;
c.set(v_obj_160,S("firmware"),c.list(&[]))?;v_obj_160});
}
Ok(U)
}
// callback @ 302
fn v_callback_169(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_stage_170=Cell::new(U);
store(&v_stage_170,arg(args,0));
Ok(B(!c.eq(c.get(v_stage_170.get(),S("x"))?,c.get(v_stage_170.get(),S("y"))?)))
}
// GloriousModelIHidClient_uiHints @ 297
fn v_GloriousModelIHidClient_uiHints_166(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_profile_167=Cell::new(U);
store(&v_profile_167,arg(args,0));
{
let v_notes_168=Cell::new(U);
store(&v_notes_168,c.list(&[]));
if c.truth(B(c.eq(c.get(v_profile_167.get(),S("activeStage"))?,Null))){let _=c.method(v_notes_168.get(),S("push"),&[S("The mouse does not report an active DPI stage yet: pick one before changing DPI.")])?;}
if c.truth(c.method(c.get(v_profile_167.get(),S("stages"))?,S("some"),&[c.func(v_callback_169,false,Some(this),&[])])?){let _=c.method(v_notes_168.get(),S("push"),&[S("Some stages have separate X and Y DPI; changing a stage here sets both axes.")])?;}
if c.truth(B(!c.truth(c.get(v_profile_167.get(),S("lighting"))?))){let _=c.method(v_notes_168.get(),S("push"),&[S("Its stored lighting is in a layout OpenMouse does not know, so lighting is left alone.")])?;}
return Ok({let v_obj_171=c.obj(&[]);c.set(v_obj_171,S("family"),S("glorious-model-i"))?;
c.set(v_obj_171,S("settingsReady"),B(true))?;
c.set(v_obj_171,S("valuesVerified"),B(true))?;
c.set(v_obj_171,S("showAdvancedSection"),B(true))?;
c.set(v_obj_171,S("hideUnsupportedPollingRates"),B(true))?;
c.set(v_obj_171,S("hideProcessingCard"),B(true))?;
c.set(v_obj_171,S("hideSleepCard"),B(true))?;
c.set(v_obj_171,S("hideSignalCard"),B(true))?;
c.set(v_obj_171,S("defaultDisplayName"),c.load("m_drivers_glorious_model_i_hid",super::m_drivers_glorious_model_i_hid::init,"NAME")?)?;
c.copy(v_obj_171,{if c.truth(B(c.cmp(c.get(v_notes_168.get(),S("length"))?,D(0.0))>0.0)){c.obj(&[(S("statusNote"),c.method(v_notes_168.get(),S("join"),&[S(" ")])?)])}else{c.obj(&[])}})?;
c.set(v_obj_171,S("dpiStageEditor"),c.obj(&[(S("maxStages"),c.load("m_glorious_model_i_index",super::m_glorious_model_i_index::init,"GLORIOUS_MODEL_I_MAX_DPI_STAGES")?),
(S("countEditable"),B(true)),
(S("minDpi"),c.load("m_glorious_model_i_index",super::m_glorious_model_i_index::init,"GLORIOUS_MODEL_I_DPI_MIN")?),
(S("maxDpi"),c.load("m_glorious_model_i_index",super::m_glorious_model_i_index::init,"GLORIOUS_MODEL_I_DPI_MAX")?),
(S("stepDpi"),c.load("m_glorious_model_i_index",super::m_glorious_model_i_index::init,"GLORIOUS_MODEL_I_DPI_STEP")?)]))?;v_obj_171});
}
Ok(U)
}
// callback @ 331
fn v_callback_177(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_stored_174=caps[0];
let v_effect_178=Cell::new(U);
let v_v_179=arg(args,0);store(&v_effect_178,c.get(v_v_179,D(1.0))?);
Ok(B(c.eq(v_effect_178.get(),c.get(c.val(v_stored_174),S("effect"))?)))
}
// callback @ 334
fn v_callback_180(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_name_181=Cell::new(U);
let v_v_182=arg(args,0);store(&v_name_181,c.get(v_v_182,D(0.0))?);
Ok(v_name_181.get())
}
// GloriousModelIHidClient_lighting @ 327
fn v_GloriousModelIHidClient_lighting_172(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_profile_173=Cell::new(U);
store(&v_profile_173,arg(args,0));
{
let v_stored_174=c.slot(U);
let v_mode_175=Cell::new(U);
c.assign(v_stored_174,c.get(v_profile_173.get(),S("lighting"))?);
if c.truth(B(!c.truth(c.val(v_stored_174)))){return Ok(U);}
store(&v_mode_175,{let left='v_opt_176: {c.get({let optional=c.method(c.load("m_drivers_glorious_model_i_hid",super::m_drivers_glorious_model_i_hid::init,"MODE_FOR_EFFECT")?,S("find"),&[c.func(v_callback_177,false,Some(this),&[v_stored_174])])?;if optional.nil(){break 'v_opt_176 U;}optional},D(0.0))?};if left.nil(){Null}else{left}});
return Ok(c.obj(&[(S("zone"),S("Mouse")),
(S("modes"),c.method(c.load("m_drivers_glorious_model_i_hid",super::m_drivers_glorious_model_i_hid::init,"MODE_FOR_EFFECT")?,S("map"),&[c.func(v_callback_180,false,Some(this),&[])])?),
(S("mode"),v_mode_175.get()),
(S("color"),c.call(c.load("m_drivers_glorious_model_i_hid",super::m_drivers_glorious_model_i_hid::init,"toHex")?,U,&[c.get(c.get(c.val(v_stored_174),S("colors"))?,D(0.0))?])?),
(S("color2"),Null),
(S("colorModes"),c.load("m_drivers_glorious_model_i_hid",super::m_drivers_glorious_model_i_hid::init,"COLOR_MODES")?),
(S("dualColorModes"),c.list(&[])),
(S("reactiveModes"),c.load("m_drivers_glorious_model_i_hid",super::m_drivers_glorious_model_i_hid::init,"SPEED_MODES")?),
(S("speeds"),c.call(c.load("m_drivers_glorious_model_i_hid",super::m_drivers_glorious_model_i_hid::init,"withValue")?,U,&[c.load("m_drivers_glorious_model_i_hid",super::m_drivers_glorious_model_i_hid::init,"LEVELS")?,c.get(c.val(v_stored_174),S("speed"))?])?),
(S("speed"),c.get(c.val(v_stored_174),S("speed"))?),
(S("brightness"),c.get(c.val(v_stored_174),S("brightness"))?),
(S("brightnessLevels"),c.call(c.load("m_drivers_glorious_model_i_hid",super::m_drivers_glorious_model_i_hid::init,"withValue")?,U,&[c.load("m_drivers_glorious_model_i_hid",super::m_drivers_glorious_model_i_hid::init,"LEVELS")?,c.get(c.val(v_stored_174),S("brightness"))?])?),
(S("brightnessModes"),c.list(&[S("Static"),S("Breathing single"),S("Cycling"),S("Wave")]))]));
}
Ok(U)
}
// GloriousModelIHidClient_unavailableStatus @ 348
fn v_GloriousModelIHidClient_unavailableStatus_183(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_error_184=Cell::new(U);
store(&v_error_184,arg(args,0));
{

return Ok(c.obj(&[(S("brand"),S("Glorious")),
(S("name"),c.load("m_drivers_glorious_model_i_hid",super::m_drivers_glorious_model_i_hid::init,"NAME")?),
(S("ui"),c.obj(&[(S("family"),S("glorious-model-i")),
(S("settingsReady"),B(false)),
(S("valuesVerified"),B(false)),
(S("hideProcessingCard"),B(true)),
(S("defaultDisplayName"),c.load("m_drivers_glorious_model_i_hid",super::m_drivers_glorious_model_i_hid::init,"NAME")?),
(S("statusNote"),c.concat(&[S("The "),c.load("m_drivers_glorious_model_i_hid",super::m_drivers_glorious_model_i_hid::init,"NAME")?,S("'s settings could not be read ("),{if c.truth(B(c.is_a(v_error_184.get(),c.global("Error")))){c.get(v_error_184.get(),S("message"))?}else{c.call(c.global("String"),U,&[v_error_184.get()])?}},S("); nothing is written until they can be.")]))])),
(S("batteryPercent"),Null),
(S("batteryState"),S("Unknown")),
(S("dpi"),D(0.0)),
(S("pollingRateHz"),D(0.0)),
(S("activeProfile"),Null),
(S("connectionType"),S("Wired")),
(S("liftOffDistance"),Null),
(S("firmware"),c.list(&[]))]));
}
Ok(U)
}
// GloriousModelIHidClient_assertDpi @ 370
fn v_GloriousModelIHidClient_assertDpi_185(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_dpi_186=Cell::new(U);
store(&v_dpi_186,arg(args,0));
{

if c.truth({let left={let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_dpi_186.get()])?));if !c.truth(left){B(c.cmp(v_dpi_186.get(),c.load("m_glorious_model_i_index",super::m_glorious_model_i_index::init,"GLORIOUS_MODEL_I_DPI_MIN")?)<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_dpi_186.get(),c.load("m_glorious_model_i_index",super::m_glorious_model_i_index::init,"GLORIOUS_MODEL_I_DPI_MAX")?)>0.0)}else{left}};if !c.truth(left){B(!c.eq(D(c.num(v_dpi_186.get())%c.num(c.load("m_glorious_model_i_index",super::m_glorious_model_i_index::init,"GLORIOUS_MODEL_I_DPI_STEP")?)),D(0.0)))}else{left}}){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S(""),c.load("m_drivers_glorious_model_i_hid",super::m_drivers_glorious_model_i_hid::init,"NAME")?,S(" DPI must be "),c.load("m_glorious_model_i_index",super::m_glorious_model_i_index::init,"GLORIOUS_MODEL_I_DPI_MIN")?,S("-"),c.load("m_glorious_model_i_index",super::m_glorious_model_i_index::init,"GLORIOUS_MODEL_I_DPI_MAX")?,S(" in steps of "),c.load("m_glorious_model_i_index",super::m_glorious_model_i_index::init,"GLORIOUS_MODEL_I_DPI_STEP")?,S(".")])])?);
}}
}
Ok(U)
}
// GloriousModelIHidClient_assertStage @ 375
fn v_GloriousModelIHidClient_assertStage_187(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_stage_188=Cell::new(U);
let v_count_189=Cell::new(U);
store(&v_stage_188,arg(args,0));
store(&v_count_189,arg(args,1));
{

if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_stage_188.get()])?));if !c.truth(left){B(c.cmp(v_stage_188.get(),D(0.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_stage_188.get(),v_count_189.get())>=0.0)}else{left}}){return Err(c.new_(c.global("Error"),&[c.concat(&[S("DPI stage must be between 1 and "),v_count_189.get(),S(".")])])?);}
}
Ok(U)
}
// callback @ 390
fn v_callback_194(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_options_192=caps[0];
let v_change_191=caps[1];


{
let v_number_195=Cell::new(U);
let v_report_196=Cell::new(U);
let v_profile_197=Cell::new(U);
let v_current_198=Cell::new(U);
let v_table_199=Cell::new(U);
let v_expected_200=Cell::new(U);
let v_echo_201=Cell::new(U);
let _=c.wait(c.method(this,S("open"),&[])?)?;
let v_v_202=c.wait(c.method(this,S("readActive"),&[])?)?;store(&v_number_195,c.get(v_v_202,S("number"))?);store(&v_report_196,c.get(v_v_202,S("report"))?);store(&v_profile_197,c.get(v_v_202,S("profile"))?);
store(&v_current_198,c.call(c.load("m_glorious_model_i_index",super::m_glorious_model_i_index::init,"gloriousModelIPerformanceOf")?,U,&[v_profile_197.get()])?);
if c.truth({let left=B(!c.truth(v_current_198.get()));if c.truth(left){B(!c.truth(c.get(c.val(v_options_192),S("activeUnknownOk"))?))}else{left}}){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("The "),c.load("m_drivers_glorious_model_i_hid",super::m_drivers_glorious_model_i_hid::init,"NAME")?,S(" does not report its active DPI stage; select a stage first.")])])?);
}}
store(&v_table_199,c.call(c.val(v_change_191),U,&[{let left=v_current_198.get();if left.nil(){c.call(c.load("m_glorious_model_i_index",super::m_glorious_model_i_index::init,"gloriousModelIPerformanceOf")?,U,&[{let v_obj_203=c.obj(&[]);c.copy(v_obj_203,v_profile_197.get())?;
c.set(v_obj_203,S("activeStage"),D(0.0))?;v_obj_203}])?}else{left}},v_profile_197.get(),v_report_196.get()])?);
store(&v_expected_200,c.call(c.load("m_glorious_model_i_index",super::m_glorious_model_i_index::init,"gloriousModelIWithPerformance")?,U,&[v_report_196.get(),v_table_199.get()])?);
store(&v_echo_201,c.load("m_glorious_model_i_index",super::m_glorious_model_i_index::init,"GLORIOUS_MODEL_I_OFFSET_DEBOUNCE_ECHO")?);
let _=c.wait(c.method(this,S("write"),&[c.call(c.load("m_glorious_model_i_index",super::m_glorious_model_i_index::init,"encodeGloriousModelIPerformance")?,U,&[v_report_196.get(),v_table_199.get()])?,v_number_195.get(),v_report_196.get(),v_expected_200.get(),c.load("m_glorious_model_i_index",super::m_glorious_model_i_index::init,"GLORIOUS_MODEL_I_PERFORMANCE_REGION")?,c.new_(c.global("Map"),&[c.list(&[c.list(&[v_echo_201.get(),c.list(&[c.get(v_report_196.get(),v_echo_201.get())?,c.get(v_table_199.get(),S("debounceMs"))?])])])])?])?)?;
}
Ok(U)
}
// GloriousModelIHidClient_writePerformance @ 389
fn v_GloriousModelIHidClient_writePerformance_190(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_change_191=c.slot(U);
let v_options_192=c.slot(U);
c.assign(v_change_191,arg(args,0));
let v_v_193=arg(args,1);c.assign(v_options_192,if v_v_193.undef(){c.obj(&[])}else{v_v_193});
{

let _=c.wait(c.method(this,S("run"),&[c.func(v_callback_194,true,Some(this),&[v_options_192,v_change_191])])?)?;
}
Ok(U)
}
// callback @ 412
fn v_callback_225(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_byte_226=Cell::new(U);
store(&v_byte_226,arg(args,0));
Ok(B(c.eq(v_byte_226.get(),D(0.0))))
}
// callback @ 412
fn v_callback_223(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_region_209=caps[0];
let v_report_224=Cell::new(U);
store(&v_report_224,arg(args,0));
Ok(c.method(c.method(v_report_224.get(),S("subarray"),&[c.get(c.val(v_region_209),D(0.0))?,c.get(c.val(v_region_209),D(1.0))?])?,S("every"),&[c.func(v_callback_225,false,Some(this),&[])])?)
}
// callback @ 413
fn v_callback_227(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_zero_213=caps[0];
let v_expected_208=caps[1];
let v_report_228=Cell::new(U);
store(&v_report_228,arg(args,0));
Ok({let left=c.call(c.load("m_glorious_model_i_index",super::m_glorious_model_i_index::init,"gloriousModelIIsBlankProfile")?,U,&[v_report_228.get()])?;if !c.truth(left){{let left=c.call(c.val(v_zero_213),U,&[v_report_228.get()])?;if c.truth(left){B(!c.truth(c.call(c.val(v_zero_213),U,&[c.val(v_expected_208)])?))}else{left}}}else{left}})
}
// callback @ 415
fn v_callback_231(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_after_230=caps[0];
let v_tolerated_210=caps[1];
let v_index_232=Cell::new(U);
store(&v_index_232,arg(args,0));
Ok(B(!c.truth('v_opt_233: {{let recv=c.method(c.val(v_tolerated_210),S("get"),&[v_index_232.get()])?;if recv.nil(){break 'v_opt_233 U;}c.method(recv,S("includes"),&[c.get(c.val(v_after_230),v_index_232.get())?])?}})))
}
// callback @ 414
fn v_callback_229(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_tolerated_210=caps[0];
let v_expected_208=caps[1];
let v_after_230=c.slot(U);
c.assign(v_after_230,arg(args,0));
Ok(c.method(c.call(c.load("m_glorious_model_i_index",super::m_glorious_model_i_index::init,"gloriousModelIBodyDifferences")?,U,&[c.val(v_expected_208),c.val(v_after_230)])?,S("filter"),&[c.func(v_callback_231,false,Some(this),&[v_after_230,v_tolerated_210])])?)
}
// callback @ 454
fn v_callback_239(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_index_240=Cell::new(U);
store(&v_index_240,arg(args,0));
Ok({let left=B(c.cmp(v_index_240.get(),c.load("m_glorious_model_i_index",super::m_glorious_model_i_index::init,"GLORIOUS_MODEL_I_OFFSET_LIGHTING")?)>=0.0);if c.truth(left){B(c.cmp(v_index_240.get(),c.add(c.load("m_glorious_model_i_index",super::m_glorious_model_i_index::init,"GLORIOUS_MODEL_I_OFFSET_LIGHTING")?,c.load("m_glorious_model_i_index",super::m_glorious_model_i_index::init,"GLORIOUS_MODEL_I_LIGHTING_LENGTH")?))<0.0)}else{left}})
}
// callback @ 456
fn v_callback_241(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_intended_220=caps[0];
let v_index_242=Cell::new(U);
store(&v_index_242,arg(args,0));
Ok(B(!c.truth(c.method(c.val(v_intended_220),S("includes"),&[v_index_242.get()])?)))
}
// callback @ 457
fn v_callback_243(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_lighting_219=caps[0];
let v_index_244=Cell::new(U);
store(&v_index_244,arg(args,0));
Ok(c.concat(&[S(""),v_index_244.get(),S(""),{if c.truth(c.call(c.val(v_lighting_219),U,&[v_index_244.get()])?){S(" (lighting)")}else{S("")}},S("")]))
}
// GloriousModelIHidClient_write @ 410
fn v_GloriousModelIHidClient_write_204(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_frame_205=Cell::new(U);
let v_number_206=Cell::new(U);
let v_before_207=Cell::new(U);
let v_expected_208=c.slot(U);
let v_region_209=c.slot(U);
let v_tolerated_210=c.slot(U);
store(&v_frame_205,arg(args,0));
store(&v_number_206,arg(args,1));
store(&v_before_207,arg(args,2));
c.assign(v_expected_208,arg(args,3));
c.assign(v_region_209,arg(args,4));
let v_v_211=arg(args,5);c.assign(v_tolerated_210,if v_v_211.undef(){c.new_(c.global("Map"),&[])?}else{v_v_211});
{
let v_bulk_212=Cell::new(U);
let v_zero_213=c.slot(U);
let v_blank_214=Cell::new(U);
let v_mismatches_215=Cell::new(U);
let v_status_216=Cell::new(U);
let v_after_217=Cell::new(U);
let v_wrong_218=Cell::new(U);
let v_lighting_219=c.slot(U);
let v_intended_220=c.slot(U);
let v_stray_221=Cell::new(U);
let v_where_222=Cell::new(U);
store(&v_bulk_212,B(c.eq(c.get(v_frame_205.get(),D(0.0))?,c.load("m_glorious_model_i_index",super::m_glorious_model_i_index::init,"GLORIOUS_MODEL_I_BULK_REPORT_ID")?)));
c.assign(v_zero_213,c.func(v_callback_223,false,Some(this),&[v_region_209]));
store(&v_blank_214,c.func(v_callback_227,false,Some(this),&[v_zero_213,v_expected_208]));
store(&v_mismatches_215,c.func(v_callback_229,false,Some(this),&[v_tolerated_210,v_expected_208]));
store(&v_status_216,c.load("m_glorious_model_i_index",super::m_glorious_model_i_index::init,"GLORIOUS_MODEL_I_STATUS_OK")?);
store(&v_after_217,v_before_207.get());
store(&v_wrong_218,c.list(&[]));
{let v_attempt_235=Cell::new(U);store(&v_attempt_235,D(0.0));'v_loop_234: while c.truth(B(c.cmp(v_attempt_235.get(),c.load("m_drivers_glorious_model_i_hid",super::m_drivers_glorious_model_i_hid::init,"WRITE_ATTEMPTS")?)<0.0)){c.step()?;'v_loop_234_next: {{
let v_unchanged_236=Cell::new(U);
if c.truth(B(c.cmp(v_attempt_235.get(),D(0.0))>0.0)){let _=c.wait(c.call(c.load("m_drivers_glorious_model_i_hid",super::m_drivers_glorious_model_i_hid::init,"sleep")?,U,&[c.load("m_drivers_glorious_model_i_hid",super::m_drivers_glorious_model_i_hid::init,"RESEND_PAUSE_MS")?])?)?;}
let _=c.wait(c.method(this,S("send"),&[v_frame_205.get()])?)?;
let _={store(&v_status_216,c.wait(c.method(this,S("answerStatus"),&[{if c.truth(v_bulk_212.get()){c.load("m_glorious_model_i_index",super::m_glorious_model_i_index::init,"GLORIOUS_MODEL_I_BULK_REPORT_ID")?}else{c.load("m_glorious_model_i_index",super::m_glorious_model_i_index::init,"GLORIOUS_MODEL_I_COMMAND_REPORT_ID")?}},{if c.truth(v_bulk_212.get()){c.load("m_glorious_model_i_index",super::m_glorious_model_i_index::init,"GLORIOUS_MODEL_I_BULK_LENGTH")?}else{c.load("m_glorious_model_i_index",super::m_glorious_model_i_index::init,"GLORIOUS_MODEL_I_COMMAND_LENGTH")?}}])?)?)};
let _={store(&v_after_217,c.wait(c.method(this,S("readProfileAnswer"),&[v_number_206.get()])?)?)};
if c.truth(c.call(v_blank_214.get(),U,&[v_after_217.get()])?){{

let _=c.wait(c.call(c.load("m_drivers_glorious_model_i_hid",super::m_drivers_glorious_model_i_hid::init,"sleep")?,U,&[c.get(c.load("m_drivers_glorious_model_i_hid",super::m_drivers_glorious_model_i_hid::init,"STALE_READ_RETRY_MS")?,D(0.0))?])?)?;
let _={store(&v_after_217,c.wait(c.method(this,S("readProfileAnswer"),&[v_number_206.get()])?)?)};
if c.truth(c.call(v_blank_214.get(),U,&[v_after_217.get()])?){break 'v_loop_234_next;}
}}
let _={store(&v_wrong_218,c.call(v_mismatches_215.get(),U,&[v_after_217.get()])?)};
{'v_loop_237: for elem in c.items(c.load("m_drivers_glorious_model_i_hid",super::m_drivers_glorious_model_i_hid::init,"VERIFY_RETRY_MS")?)?{c.step()?;let v_pause_238=Cell::new(U);store(&v_pause_238,elem);'v_loop_237_next: {{

if c.truth(B(c.eq(c.get(v_wrong_218.get(),S("length"))?,D(0.0)))){break 'v_loop_237;}
let _=c.wait(c.call(c.load("m_drivers_glorious_model_i_hid",super::m_drivers_glorious_model_i_hid::init,"sleep")?,U,&[v_pause_238.get()])?)?;
let _={store(&v_after_217,c.wait(c.method(this,S("readProfileAnswer"),&[v_number_206.get()])?)?)};
if c.truth(c.call(v_blank_214.get(),U,&[v_after_217.get()])?){break 'v_loop_237;}
let _={store(&v_wrong_218,c.call(v_mismatches_215.get(),U,&[v_after_217.get()])?)};
}}}}
if c.truth(c.call(v_blank_214.get(),U,&[v_after_217.get()])?){break 'v_loop_234_next;}
if c.truth(B(c.eq(c.get(v_wrong_218.get(),S("length"))?,D(0.0)))){return Ok(U);}
store(&v_unchanged_236,B(c.eq(c.get(c.call(c.load("m_glorious_model_i_index",super::m_glorious_model_i_index::init,"gloriousModelIBodyDifferences")?,U,&[v_before_207.get(),v_after_217.get()])?,S("length"))?,D(0.0))));
if c.truth({let left=B(!c.eq(v_status_216.get(),c.load("m_glorious_model_i_index",super::m_glorious_model_i_index::init,"GLORIOUS_MODEL_I_STATUS_OK")?));if c.truth(left){v_unchanged_236.get()}else{left}}){break 'v_loop_234_next;}
break 'v_loop_234;
}}let _={let old=v_attempt_235.get();let new=c.add(old,D(1.0));store(&v_attempt_235,new);old};}}
if c.truth(c.call(v_blank_214.get(),U,&[v_after_217.get()])?){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("The "),c.load("m_drivers_glorious_model_i_hid",super::m_drivers_glorious_model_i_hid::init,"NAME")?,S(" stopped reporting its settings after the change (sent "),c.load("m_drivers_glorious_model_i_hid",super::m_drivers_glorious_model_i_hid::init,"WRITE_ATTEMPTS")?,S(" times). Reconnect the mouse and check its settings.")])])?);
}}
c.assign(v_lighting_219,c.func(v_callback_239,false,Some(this),&[]));
c.assign(v_intended_220,c.call(c.load("m_glorious_model_i_index",super::m_glorious_model_i_index::init,"gloriousModelIBodyDifferences")?,U,&[v_before_207.get(),c.val(v_expected_208)])?);
store(&v_stray_221,c.method(v_wrong_218.get(),S("filter"),&[c.func(v_callback_241,false,Some(this),&[v_intended_220])])?);
store(&v_where_222,c.method(c.method(c.method(v_wrong_218.get(),S("slice"),&[D(0.0),D(8.0)])?,S("map"),&[c.func(v_callback_243,false,Some(this),&[v_lighting_219])])?,S("join"),&[S(", ")])?);
return Err(c.new_(c.global("Error"),&[{if c.truth(B(c.cmp(c.get(v_stray_221.get(),S("length"))?,D(0.0))>0.0)){c.concat(&[S("The "),c.load("m_drivers_glorious_model_i_hid",super::m_drivers_glorious_model_i_hid::init,"NAME")?,S(" changed settings it was not asked to (bytes "),v_where_222.get(),S("); check the mouse before changing anything else.")])}else{{if c.truth(B(!c.eq(v_status_216.get(),c.load("m_glorious_model_i_index",super::m_glorious_model_i_index::init,"GLORIOUS_MODEL_I_STATUS_OK")?))){c.concat(&[S("The "),c.load("m_drivers_glorious_model_i_hid",super::m_drivers_glorious_model_i_hid::init,"NAME")?,S(" refused the change (status 0x"),c.method(v_status_216.get(),S("toString"),&[D(16.0)])?,S(") and did not store it.")])}else{c.concat(&[S("The "),c.load("m_drivers_glorious_model_i_hid",super::m_drivers_glorious_model_i_hid::init,"NAME")?,S(" acknowledged the change but did not store it (bytes "),v_where_222.get(),S(").")])}}}}])?);
}
Ok(U)
}
// GloriousModelIHidClient_readActive @ 464
fn v_GloriousModelIHidClient_readActive_245(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_number_246=Cell::new(U);
let v_report_247=Cell::new(U);
store(&v_number_246,c.wait(c.method(this,S("readActiveProfile"),&[])?)?);
store(&v_report_247,c.wait(c.method(this,S("readProfile"),&[v_number_246.get()])?)?);
return Ok(c.obj(&[(S("number"),v_number_246.get()),
(S("report"),v_report_247.get()),
(S("profile"),c.call(c.load("m_glorious_model_i_index",super::m_glorious_model_i_index::init,"decodeGloriousModelIProfile")?,U,&[v_report_247.get(),v_number_246.get()])?)]));
}
Ok(U)
}
// callback @ 470
fn v_callback_249(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

let _=c.wait(c.method(this,S("send"),&[c.call(c.load("m_glorious_model_i_index",super::m_glorious_model_i_index::init,"encodeGloriousModelIActiveProfileRequest")?,U,&[])?])?)?;
return Ok(c.call(c.load("m_glorious_model_i_index",super::m_glorious_model_i_index::init,"decodeGloriousModelIActiveProfile")?,U,&[c.wait(c.method(this,S("receive"),&[c.load("m_glorious_model_i_index",super::m_glorious_model_i_index::init,"GLORIOUS_MODEL_I_COMMAND_REPORT_ID")?,c.load("m_glorious_model_i_index",super::m_glorious_model_i_index::init,"GLORIOUS_MODEL_I_COMMAND_LENGTH")?])?)?])?);
}
Ok(U)
}
// GloriousModelIHidClient_readActiveProfile @ 469
fn v_GloriousModelIHidClient_readActiveProfile_248(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.wait(c.method(this,S("read"),&[c.func(v_callback_249,true,Some(this),&[])])?)?);
}
Ok(U)
}
// callback @ 477
fn v_callback_252(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_number_251=caps[0];


{
let v_report_253=Cell::new(U);
store(&v_report_253,c.wait(c.method(this,S("profileAnswer"),&[c.val(v_number_251)])?)?);
if c.truth(c.call(c.load("m_glorious_model_i_index",super::m_glorious_model_i_index::init,"gloriousModelIIsBlankProfile")?,U,&[v_report_253.get()])?){{

return Err(c.new_(c.load("m_glorious_model_i_index",super::m_glorious_model_i_index::init,"GloriousModelIProtocolError")?,&[c.concat(&[S("The "),c.load("m_drivers_glorious_model_i_hid",super::m_drivers_glorious_model_i_hid::init,"NAME")?,S(" is answering with an empty settings block.")])])?);
}}
let _=c.call(c.load("m_glorious_model_i_index",super::m_glorious_model_i_index::init,"decodeGloriousModelIProfile")?,U,&[v_report_253.get(),c.val(v_number_251)])?;
return Ok(v_report_253.get());
}
Ok(U)
}
// GloriousModelIHidClient_readProfile @ 476
fn v_GloriousModelIHidClient_readProfile_250(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_number_251=c.slot(U);
c.assign(v_number_251,arg(args,0));
{

return Ok(c.wait(c.method(this,S("read"),&[c.func(v_callback_252,true,Some(this),&[v_number_251])])?)?);
}
Ok(U)
}
// callback @ 488
fn v_callback_256(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_number_255=caps[0];


Ok(c.method(this,S("profileAnswer"),&[c.val(v_number_255)])?)
}
// GloriousModelIHidClient_readProfileAnswer @ 487
fn v_GloriousModelIHidClient_readProfileAnswer_254(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_number_255=c.slot(U);
c.assign(v_number_255,arg(args,0));
{

return Ok(c.wait(c.method(this,S("read"),&[c.func(v_callback_256,false,Some(this),&[v_number_255])])?)?);
}
Ok(U)
}
// GloriousModelIHidClient_profileAnswer @ 490
fn v_GloriousModelIHidClient_profileAnswer_257(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_number_258=Cell::new(U);
store(&v_number_258,arg(args,0));
{
let v_report_259=Cell::new(U);
let _=c.wait(c.method(this,S("send"),&[c.call(c.load("m_glorious_model_i_index",super::m_glorious_model_i_index::init,"encodeGloriousModelIProfileRead")?,U,&[v_number_258.get()])?])?)?;
store(&v_report_259,c.wait(c.method(this,S("receive"),&[c.load("m_glorious_model_i_index",super::m_glorious_model_i_index::init,"GLORIOUS_MODEL_I_BULK_REPORT_ID")?,c.load("m_glorious_model_i_index",super::m_glorious_model_i_index::init,"GLORIOUS_MODEL_I_BULK_LENGTH")?])?)?);
if c.truth({let left=B(!c.eq(c.get(v_report_259.get(),D(16.0))?,v_number_258.get()));if c.truth(left){B(!c.truth(c.call(c.load("m_glorious_model_i_index",super::m_glorious_model_i_index::init,"gloriousModelIIsBlankProfile")?,U,&[v_report_259.get()])?))}else{left}}){{

return Err(c.new_(c.load("m_glorious_model_i_index",super::m_glorious_model_i_index::init,"GloriousModelIProtocolError")?,&[c.concat(&[S("The "),c.load("m_drivers_glorious_model_i_hid",super::m_drivers_glorious_model_i_hid::init,"NAME")?,S(" answered a profile "),v_number_258.get(),S(" read with profile "),c.get(v_report_259.get(),D(16.0))?,S(".")])])?);
}}
return Ok(v_report_259.get());
}
Ok(U)
}
// GloriousModelIHidClient_read @ 499
fn v_GloriousModelIHidClient_read_260(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_attempt_261=Cell::new(U);
store(&v_attempt_261,arg(args,0));
{

{'v_loop_262: for elem in c.items(c.load("m_drivers_glorious_model_i_hid",super::m_drivers_glorious_model_i_hid::init,"STALE_READ_RETRY_MS")?)?{c.step()?;let v_pause_263=Cell::new(U);store(&v_pause_263,elem);'v_loop_262_next: {{

{let result=match (||->Result<Flow,V>{{

return Ok(Flow::Return(c.wait(c.call(v_attempt_261.get(),U,&[])?)?));
}Ok(Flow::Next)})(){Err(caught)=>(||->Result<Flow,V>{let v_error_264=Cell::new(U);store(&v_error_264,caught);{

if c.truth(B(!c.truth(B(c.is_a(v_error_264.get(),c.load("m_glorious_model_i_index",super::m_glorious_model_i_index::init,"GloriousModelIProtocolError")?))))){return Err(v_error_264.get());}
let _=c.wait(c.call(c.load("m_drivers_glorious_model_i_hid",super::m_drivers_glorious_model_i_hid::init,"sleep")?,U,&[v_pause_263.get()])?)?;
}Ok(Flow::Next)})(),other=>other};match result? {Flow::Next=>{},Flow::Return(v)=>{return Ok(v);},Flow::Break=>{break 'v_loop_262;},Flow::Continue=>{break 'v_loop_262_next;}}}
}}}}
return Ok(c.wait(c.call(v_attempt_261.get(),U,&[])?)?);
}
Ok(U)
}
// GloriousModelIHidClient_answerStatus @ 513
fn v_GloriousModelIHidClient_answerStatus_265(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_reportId_266=Cell::new(U);
let v_length_267=Cell::new(U);
store(&v_reportId_266,arg(args,0));
store(&v_length_267,arg(args,1));
{

return Ok(c.get(c.wait(c.method(this,S("receive"),&[v_reportId_266.get(),v_length_267.get(),B(false)])?)?,D(1.0))?);
}
Ok(U)
}
// GloriousModelIHidClient_send @ 516
fn v_GloriousModelIHidClient_send_268(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_frame_269=Cell::new(U);
store(&v_frame_269,arg(args,0));
{

let _=c.wait(c.method(c.get(this,S("device"))?,S("sendFeatureReport"),&[c.get(v_frame_269.get(),D(0.0))?,c.method(v_frame_269.get(),S("slice"),&[D(1.0)])?])?)?;
let _=c.wait(c.call(c.load("m_drivers_glorious_model_i_hid",super::m_drivers_glorious_model_i_hid::init,"sleep")?,U,&[c.load("m_drivers_glorious_model_i_hid",super::m_drivers_glorious_model_i_hid::init,"ANSWER_DELAY_MS")?])?)?;
}
Ok(U)
}
// GloriousModelIHidClient_receive @ 524
fn v_GloriousModelIHidClient_receive_270(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_reportId_271=Cell::new(U);
let v_length_272=Cell::new(U);
let v_checkStatus_273=Cell::new(U);
store(&v_reportId_271,arg(args,0));
store(&v_length_272,arg(args,1));
let v_v_274=arg(args,2);store(&v_checkStatus_273,if v_v_274.undef(){B(true)}else{v_v_274});
{
let v_last_275=Cell::new(U);
store(&v_last_275,Null);
{let v_attempt_277=Cell::new(U);store(&v_attempt_277,D(0.0));'v_loop_276: while c.truth(B(c.cmp(v_attempt_277.get(),c.load("m_drivers_glorious_model_i_hid",super::m_drivers_glorious_model_i_hid::init,"BUSY_ATTEMPTS")?)<0.0)){c.step()?;'v_loop_276_next: {{
let v_view_278=Cell::new(U);
let v_raw_279=Cell::new(U);
let v_marked_280=Cell::new(U);
let v_bytes_281=Cell::new(U);
if c.truth(B(c.cmp(v_attempt_277.get(),D(0.0))>0.0)){let _=c.wait(c.call(c.load("m_drivers_glorious_model_i_hid",super::m_drivers_glorious_model_i_hid::init,"sleep")?,U,&[c.load("m_drivers_glorious_model_i_hid",super::m_drivers_glorious_model_i_hid::init,"BUSY_RETRY_MS")?])?)?;}
store(&v_view_278,c.wait(c.method(c.get(this,S("device"))?,S("receiveFeatureReport"),&[v_reportId_271.get()])?)?);
store(&v_raw_279,c.new_(c.global("Uint8Array"),&[c.method(c.get(v_view_278.get(),S("buffer"))?,S("slice"),&[c.get(v_view_278.get(),S("byteOffset"))?,c.add(c.get(v_view_278.get(),S("byteOffset"))?,c.get(v_view_278.get(),S("byteLength"))?)])?])?);
store(&v_marked_280,{let left=B(c.cmp(c.get(v_raw_279.get(),S("length"))?,v_length_272.get())>=0.0);if c.truth(left){{let left=B(c.eq(c.get(v_raw_279.get(),D(0.0))?,c.load("m_glorious_model_i_index",super::m_glorious_model_i_index::init,"GLORIOUS_MODEL_I_BULK_REPORT_ID")?));if !c.truth(left){B(c.eq(c.get(v_raw_279.get(),D(0.0))?,c.load("m_glorious_model_i_index",super::m_glorious_model_i_index::init,"GLORIOUS_MODEL_I_COMMAND_REPORT_ID")?))}else{left}}}else{left}});
store(&v_bytes_281,{if c.truth(v_marked_280.get()){c.method(v_raw_279.get(),S("subarray"),&[D(0.0),v_length_272.get()])?}else{c.new_(c.global("Uint8Array"),&[c.add(c.get(v_raw_279.get(),S("length"))?,D(1.0))])?}});
if c.truth(B(!c.truth(v_marked_280.get()))){{

let _={let obj=v_bytes_281.get();let key=D(0.0);c.set(obj,key,c.load("m_glorious_model_i_index",super::m_glorious_model_i_index::init,"GLORIOUS_MODEL_I_BULK_REPORT_ID")?)?};
let _=c.method(v_bytes_281.get(),S("set"),&[v_raw_279.get(),D(1.0)])?;
}}
let _={store(&v_last_275,v_bytes_281.get())};
if c.truth(B(!c.truth(c.call(c.load("m_glorious_model_i_index",super::m_glorious_model_i_index::init,"gloriousModelIIsBusy")?,U,&[v_bytes_281.get()])?))){break 'v_loop_276;}
}}let _={let old=v_attempt_277.get();let new=c.add(old,D(1.0));store(&v_attempt_277,new);old};}}
if c.truth(v_checkStatus_273.get()){let _=c.call(c.load("m_glorious_model_i_index",super::m_glorious_model_i_index::init,"gloriousModelICheckReply")?,U,&[v_last_275.get(),v_length_272.get()])?;}else{if c.truth(B(c.cmp(c.get(v_last_275.get(),S("length"))?,v_length_272.get())<0.0)){return Err(c.new_(c.load("m_glorious_model_i_index",super::m_glorious_model_i_index::init,"GloriousModelIProtocolError")?,&[c.concat(&[S("Model I reply is "),c.get(v_last_275.get(),S("length"))?,S(" bytes, expected "),v_length_272.get(),S(".")])])?);}}
return Ok(c.method(v_last_275.get(),S("subarray"),&[D(0.0),v_length_272.get()])?);
}
Ok(U)
}
// callback @ 549
fn v_callback_285(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(U)
}
// callback @ 549
fn v_callback_286(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(U)
}
// GloriousModelIHidClient_run @ 547
fn v_GloriousModelIHidClient_run_282(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_task_283=Cell::new(U);
store(&v_task_283,arg(args,0));
{
let v_next_284=Cell::new(U);
store(&v_next_284,c.method(c.get(this,S("queue"))?,S("then"),&[v_task_283.get(),v_task_283.get()])?);
let _={let obj=this;let key=S("queue");c.set(obj,key,c.method(v_next_284.get(),S("then"),&[c.func(v_callback_285,false,Some(this),&[]),c.func(v_callback_286,false,Some(this),&[])])?)?};
return Ok(v_next_284.get());
}
Ok(U)
}
// GloriousModelIHidClient_fields @ 0
fn v_GloriousModelIHidClient_fields_287(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

let _={let obj=this;let key=S("pollIntervalMs");c.set(obj,key,D(0.0))?};
let _={let obj=this;let key=S("device");c.set(obj,key,U)?};
let _={let obj=this;let key=S("queue");c.set(obj,key,c.method(c.global("Promise"),S("resolve"),&[])?)?};
}
Ok(U)
}
