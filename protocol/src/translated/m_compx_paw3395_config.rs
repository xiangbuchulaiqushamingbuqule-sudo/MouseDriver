// Native Rust port of @openmouse/protocol 0.92.0. AGPL-3.0-or-later. See tools/translate.mjs.
// compx/paw3395-config.js
use crate::*;
pub(super) fn init(c:&Ctx)->R{
let this=U;
c.define("m_compx_paw3395_config","nearestPaw3395Dpi",c.func(v_nearestPaw3395Dpi_1,false,None,&[]));
c.define("m_compx_paw3395_config","encodePaw3395DpiStage",c.func(v_encodePaw3395DpiStage_4,false,None,&[]));
c.define("m_compx_paw3395_config","decodePaw3395DpiStage",c.func(v_decodePaw3395DpiStage_7,false,None,&[]));
c.define("m_compx_paw3395_config","dpiChecksum",c.func(v_dpiChecksum_10,false,None,&[]));
c.define("m_compx_paw3395_config","parseHexColor",c.func(v_parseHexColor_15,false,None,&[]));
c.define("m_compx_paw3395_config","formatHexColor",c.func(v_formatHexColor_18,false,None,&[]));
c.define("m_compx_paw3395_config","buildPaw3395DpiReport",c.func(v_buildPaw3395DpiReport_24,false,None,&[]));
c.define("m_compx_paw3395_config","decodePaw3395DpiReport",c.func(v_decodePaw3395DpiReport_41,false,None,&[]));
c.define("m_compx_paw3395_config","pollingIndexToHz",c.func(v_pollingIndexToHz_56,false,None,&[]));
c.define("m_compx_paw3395_config","pollingHzToIndex",c.func(v_pollingHzToIndex_58,false,None,&[]));
c.define("m_compx_paw3395_config","decodePaw3395PollingReport",c.func(v_decodePaw3395PollingReport_61,false,None,&[]));
c.define("m_compx_paw3395_config","buildPaw3395PollingReport",c.func(v_buildPaw3395PollingReport_67,false,None,&[]));
c.define("m_compx_paw3395_config","paw3395ActionLabel",c.func(v_paw3395ActionLabel_75,false,None,&[]));
c.define("m_compx_paw3395_config","decodePaw3395ButtonReport",c.func(v_decodePaw3395ButtonReport_82,false,None,&[]));
c.define("m_compx_paw3395_config","decodePaw3395VersionReport",c.func(v_decodePaw3395VersionReport_93,false,None,&[]));
c.define("m_compx_paw3395_config","buildPaw3395QueryRequest",c.func(v_buildPaw3395QueryRequest_97,false,None,&[]));
c.define("m_compx_paw3395_config","decodePaw3395ProfileReport",c.func(v_decodePaw3395ProfileReport_101,false,None,&[]));
c.define("m_compx_paw3395_config","PAW3395_DPI_REPORT_ID",D(4.0));
c.define("m_compx_paw3395_config","PAW3395_PROFILE_REPORT_ID",D(10.0));
c.define("m_compx_paw3395_config","PAW3395_DPI_STAGE_COUNT",D(6.0));
c.define("m_compx_paw3395_config","PAW3395_DPI_MIN",D(50.0));
c.define("m_compx_paw3395_config","PAW3395_DPI_STANDARD_MAX",D(26000.0));
c.define("m_compx_paw3395_config","PAW3395_DPI_MAX",D(40000.0));
c.define("m_compx_paw3395_config","PAW3395_DPI_STEP",D(50.0));
c.define("m_compx_paw3395_config","PAW3395_DPI_HIGH_STEP",D(100.0));
c.define("m_compx_paw3395_config","PAW3395_DPI_DEFAULT_ACTIVE",D(1.0));
c.define("m_compx_paw3395_config","PAW3395_DPI_DEFAULT_STAGES",c.list(&[D(1600.0),D(2400.0),D(3200.0),D(5600.0),D(8000.0),D(40000.0)]));
c.define("m_compx_paw3395_config","PAW3395_DPI_DEFAULT_COLORS",c.list(&[S("#ff0000"),S("#00ff00"),S("#0000ff"),S("#ffff00"),S("#00ffff"),S("#ff00ff")]));
c.define("m_compx_paw3395_config","PAW3395_LOD_LEVELS",c.list(&[S("Low"),S("High")]));
c.define("m_compx_paw3395_config","PAW3395_POLLING_RATES_WIRED",c.list(&[D(125.0),D(250.0),D(500.0),D(1000.0)]));
c.define("m_compx_paw3395_config","PAW3395_POLLING_RATES_ALL",c.list(&[D(125.0),D(250.0),D(500.0),D(1000.0),D(2000.0),D(4000.0),D(8000.0)]));
c.define("m_compx_paw3395_config","PAW3395_DPI_VALUES",c.list(&{let mut v_v_113=Vec::new();v_v_113.extend(c.items(c.method(c.global("Array"),S("from"),&[c.obj(&[(S("length"),D(c.num(c.load("m_compx_paw3395_config",super::m_compx_paw3395_config::init,"PAW3395_DPI_STANDARD_MAX")?)/c.num(c.load("m_compx_paw3395_config",super::m_compx_paw3395_config::init,"PAW3395_DPI_STEP")?)))]),c.func(v_callback_114,false,Some(this),&[])])?)?);v_v_113.extend(c.items(c.method(c.global("Array"),S("from"),&[c.obj(&[(S("length"),D(c.num(D(c.num(c.load("m_compx_paw3395_config",super::m_compx_paw3395_config::init,"PAW3395_DPI_MAX")?)-c.num(c.load("m_compx_paw3395_config",super::m_compx_paw3395_config::init,"PAW3395_DPI_STANDARD_MAX")?)))/c.num(c.load("m_compx_paw3395_config",super::m_compx_paw3395_config::init,"PAW3395_DPI_HIGH_STEP")?)))]),c.func(v_callback_117,false,Some(this),&[])])?)?);v_v_113}));
c.define("m_compx_paw3395_config","PAW3395_BUTTON_SLOTS",c.obj(&[(S("Left"),D(0.0)),
(S("Right"),D(1.0)),
(S("Middle"),D(2.0)),
(S("Back"),D(6.0)),
(S("Forward"),D(7.0))]));
c.define("m_compx_paw3395_config","PAW3395_FACTORY_BUTTONS",c.method(c.list(&[D(2.0),D(3.0),D(4.0),D(1.0),D(1.0),D(1.0),D(5.0),D(6.0),D(1.0),D(1.0),D(1.0),D(1.0),D(1.0),D(1.0),D(1.0),D(1.0),D(9.0),D(10.0)]),S("map"),&[c.func(v_callback_120,false,Some(this),&[])])?);
c.define("m_compx_paw3395_config","PAW3395_DEFAULT_BUTTON_LABELS",c.obj(&[(S("Left"),S("Left Click")),
(S("Right"),S("Right Click")),
(S("Middle"),S("Middle Click")),
(S("Back"),S("Backward")),
(S("Forward"),S("Forward"))]));
c.define("m_compx_paw3395_config","PAW3395_BUTTON_ACTIONS",c.literal("{\"Off\":[1,0,0],\"Left Click\":[2,0,0],\"Right Click\":[3,0,0],\"Middle Click\":[4,0,0],\"Backward\":[5,0,0],\"Forward\":[6,0,0],\"Double Click\":[7,0,0],\"Scroll Up\":[9,0,0],\"Scroll Down\":[10,0,0],\"Tilt Left\":[11,0,0],\"Tilt Right\":[12,0,0],\"DPI Cycle\":[13,0,0],\"DPI Up\":[14,0,0],\"DPI Down\":[15,0,0],\"Media Player\":[21,0,0],\"Previous Track\":[22,0,0],\"Next Track\":[23,0,0],\"Play/Pause\":[24,0,0],\"Stop\":[25,0,0],\"Mute\":[26,0,0],\"Volume Up\":[27,0,0],\"Volume Down\":[28,0,0],\"Calculator\":[29,0,0],\"Email\":[30,0,0],\"Browser Forward\":[32,0,0],\"Browser Back\":[33,0,0],\"Browser Stop\":[34,0,0],\"My Computer\":[35,0,0],\"Browser Refresh\":[36,0,0],\"Browser Home\":[37,0,0],\"Browser Search\":[38,0,0]}")?);
Ok(U)
}
// nearestPaw3395Dpi @ 49
fn v_nearestPaw3395Dpi_1(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_dpi_2=Cell::new(U);
store(&v_dpi_2,arg(args,0));
{
let v_clamped_3=Cell::new(U);
if c.truth(c.method(c.global("Number"),S("isNaN"),&[v_dpi_2.get()])?){{

return Err(c.new_(c.global("RangeError"),&[S("DPI must be a number.")])?);
}}
store(&v_clamped_3,c.method(c.global("Math"),S("min"),&[c.load("m_compx_paw3395_config",super::m_compx_paw3395_config::init,"PAW3395_DPI_MAX")?,c.method(c.global("Math"),S("max"),&[c.load("m_compx_paw3395_config",super::m_compx_paw3395_config::init,"PAW3395_DPI_MIN")?,v_dpi_2.get()])?])?);
if c.truth(B(c.cmp(v_clamped_3.get(),c.load("m_compx_paw3395_config",super::m_compx_paw3395_config::init,"PAW3395_DPI_STANDARD_MAX")?)<=0.0)){{

return Ok(c.method(c.global("Math"),S("max"),&[c.load("m_compx_paw3395_config",super::m_compx_paw3395_config::init,"PAW3395_DPI_MIN")?,D(c.num(c.method(c.global("Math"),S("round"),&[D(c.num(v_clamped_3.get())/c.num(c.load("m_compx_paw3395_config",super::m_compx_paw3395_config::init,"PAW3395_DPI_STEP")?))])?)*c.num(c.load("m_compx_paw3395_config",super::m_compx_paw3395_config::init,"PAW3395_DPI_STEP")?))])?);
}}
return Ok(c.method(c.global("Math"),S("min"),&[c.load("m_compx_paw3395_config",super::m_compx_paw3395_config::init,"PAW3395_DPI_MAX")?,D(c.num(c.method(c.global("Math"),S("round"),&[D(c.num(v_clamped_3.get())/c.num(c.load("m_compx_paw3395_config",super::m_compx_paw3395_config::init,"PAW3395_DPI_HIGH_STEP")?))])?)*c.num(c.load("m_compx_paw3395_config",super::m_compx_paw3395_config::init,"PAW3395_DPI_HIGH_STEP")?))])?);
}
Ok(U)
}
// encodePaw3395DpiStage @ 60
fn v_encodePaw3395DpiStage_4(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_dpi_5=Cell::new(U);
store(&v_dpi_5,arg(args,0));
{
let v_value_6=Cell::new(U);
store(&v_value_6,c.call(c.load("m_compx_paw3395_config",super::m_compx_paw3395_config::init,"nearestPaw3395Dpi")?,U,&[v_dpi_5.get()])?);
if c.truth(B(c.cmp(v_value_6.get(),c.load("m_compx_paw3395_config",super::m_compx_paw3395_config::init,"PAW3395_DPI_STANDARD_MAX")?)<=0.0)){{

return Ok(c.obj(&[(S("value"),v_value_6.get()),
(S("raw"),c.method(c.global("Math"),S("floor"),&[D(c.num(D(c.num(v_value_6.get())-c.num(D(50.0))))/c.num(D(50.0)))])?),
(S("doubled"),B(false))]));
}}
return Ok(c.obj(&[(S("value"),v_value_6.get()),
(S("raw"),c.method(c.global("Math"),S("floor"),&[D(c.num(D(c.num(v_value_6.get())-c.num(D(1.0))))/c.num(D(100.0)))])?),
(S("doubled"),B(true))]));
}
Ok(U)
}
// decodePaw3395DpiStage @ 68
fn v_decodePaw3395DpiStage_7(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_raw_8=Cell::new(U);
let v_doubled_9=Cell::new(U);
store(&v_raw_8,arg(args,0));
store(&v_doubled_9,arg(args,1));
{

return Ok(D(c.num(c.add(v_raw_8.get(),D(1.0)))*c.num({if c.truth(v_doubled_9.get()){c.load("m_compx_paw3395_config",super::m_compx_paw3395_config::init,"PAW3395_DPI_HIGH_STEP")?}else{c.load("m_compx_paw3395_config",super::m_compx_paw3395_config::init,"PAW3395_DPI_STEP")?}})));
}
Ok(U)
}
// dpiChecksum @ 71
fn v_dpiChecksum_10(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_buffer_11=Cell::new(U);
store(&v_buffer_11,arg(args,0));
{
let v_sum_12=Cell::new(U);
store(&v_sum_12,D(0.0));
{let v_i_14=Cell::new(U);store(&v_i_14,D(3.0));'v_loop_13: while c.truth(B(c.cmp(v_i_14.get(),D(49.0))<=0.0)){c.step()?;'v_loop_13_next: {let _={store(&v_sum_12,D((c.int(c.add(v_sum_12.get(),c.get(v_buffer_11.get(),v_i_14.get())?))&c.int(D(65535.0)))as f64))};}let _={let old=v_i_14.get();let new=c.add(old,D(1.0));store(&v_i_14,new);old};}}
return Ok(v_sum_12.get());
}
Ok(U)
}
// parseHexColor @ 77
fn v_parseHexColor_15(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_color_16=Cell::new(U);
store(&v_color_16,arg(args,0));
{
let v_match_17=Cell::new(U);
store(&v_match_17,c.method(c.pattern("^#([0-9a-f]{6})$","i"),S("exec"),&[v_color_16.get()])?);
if c.truth(B(!c.truth(v_match_17.get()))){return Err(c.new_(c.global("TypeError"),&[S("DPI stage colour must be #rrggbb.")])?);}
return Ok(c.list(&[c.method(c.global("Number"),S("parseInt"),&[c.method(c.get(v_match_17.get(),D(1.0))?,S("slice"),&[D(0.0),D(2.0)])?,D(16.0)])?,c.method(c.global("Number"),S("parseInt"),&[c.method(c.get(v_match_17.get(),D(1.0))?,S("slice"),&[D(2.0),D(4.0)])?,D(16.0)])?,c.method(c.global("Number"),S("parseInt"),&[c.method(c.get(v_match_17.get(),D(1.0))?,S("slice"),&[D(4.0),D(6.0)])?,D(16.0)])?]));
}
Ok(U)
}
// formatHexColor @ 87
fn v_formatHexColor_18(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_buffer_19=Cell::new(U);
let v_offset_20=Cell::new(U);
store(&v_buffer_19,arg(args,0));
store(&v_offset_20,arg(args,1));
{
let v_r_21=Cell::new(U);
let v_g_22=Cell::new(U);
let v_b_23=Cell::new(U);
store(&v_r_21,c.method(c.method(c.get(v_buffer_19.get(),v_offset_20.get())?,S("toString"),&[D(16.0)])?,S("padStart"),&[D(2.0),S("0")])?);
store(&v_g_22,c.method(c.method(c.get(v_buffer_19.get(),c.add(v_offset_20.get(),D(1.0)))?,S("toString"),&[D(16.0)])?,S("padStart"),&[D(2.0),S("0")])?);
store(&v_b_23,c.method(c.method(c.get(v_buffer_19.get(),c.add(v_offset_20.get(),D(2.0)))?,S("toString"),&[D(16.0)])?,S("padStart"),&[D(2.0),S("0")])?);
return Ok(c.concat(&[S("#"),v_r_21.get(),S(""),v_g_22.get(),S(""),v_b_23.get(),S("")]));
}
Ok(U)
}
// buildPaw3395DpiReport @ 97
fn v_buildPaw3395DpiReport_24(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_config_25=Cell::new(U);
store(&v_config_25,arg(args,0));
{
let v_buffer_26=Cell::new(U);
let v_base_27=Cell::new(U);
let v_doubleMask_28=Cell::new(U);
let v_sum_29=Cell::new(U);
store(&v_buffer_26,c.new_(c.global("Uint8Array"),&[D(56.0)])?);
store(&v_base_27,{if c.truth({let left={let left={let left=c.get(v_config_25.get(),S("base"))?;if c.truth(left){B(c.cmp(c.get(c.get(v_config_25.get(),S("base"))?,S("length"))?,D(52.0))>=0.0)}else{left}};if c.truth(left){B(c.eq(c.get(c.get(v_config_25.get(),S("base"))?,D(0.0))?,c.load("m_compx_paw3395_config",super::m_compx_paw3395_config::init,"PAW3395_DPI_REPORT_ID")?))}else{left}};if c.truth(left){B(c.eq(c.get(c.get(v_config_25.get(),S("base"))?,D(1.0))?,D(56.0)))}else{left}}){c.get(v_config_25.get(),S("base"))?}else{Null}});
if c.truth(v_base_27.get()){{

let _=c.method(v_buffer_26.get(),S("set"),&[c.method(v_base_27.get(),S("subarray"),&[D(0.0),D(56.0)])?])?;
}}else{{
let v_factoryColors_30=Cell::new(U);
store(&v_factoryColors_30,c.list(&[D(255.0),D(0.0),D(0.0),D(0.0),D(255.0),D(0.0),D(0.0),D(0.0),D(255.0),D(255.0),D(255.0),D(0.0),D(0.0),D(255.0),D(255.0),D(255.0),D(0.0),D(255.0),D(255.0),D(64.0),D(0.0),D(255.0),D(255.0),D(255.0)]));
let _=c.method(v_buffer_26.get(),S("set"),&[v_factoryColors_30.get(),D(25.0)])?;
let _={let obj=v_buffer_26.get();let key=D(49.0);c.set(obj,key,D(2.0))?};
}}
let _={let obj=v_buffer_26.get();let key=D(0.0);c.set(obj,key,c.load("m_compx_paw3395_config",super::m_compx_paw3395_config::init,"PAW3395_DPI_REPORT_ID")?)?};
let _={let obj=v_buffer_26.get();let key=D(1.0);c.set(obj,key,D(56.0))?};
let _={let obj=v_buffer_26.get();let key=D(2.0);c.set(obj,key,D(1.0))?};
let _={let obj=v_buffer_26.get();let key=D(3.0);c.set(obj,key,D((c.int(D((c.int({if c.truth(B(c.eq(c.get(v_config_25.get(),S("lod"))?,S("High")))){D(1.0)}else{D(0.0)}})<<(c.int(D(4.0))&31))as f64))|c.int({if c.truth(c.get(v_config_25.get(),S("rippleControl"))?){D(1.0)}else{D(0.0)}}))as f64))?};
let _={let obj=v_buffer_26.get();let key=D(4.0);c.set(obj,key,D((c.int(D((c.int({if c.truth(c.get(v_config_25.get(),S("angleSnap"))?){D(1.0)}else{D(0.0)}})<<(c.int(D(4.0))&31))as f64))|c.int({if c.truth(c.get(v_config_25.get(),S("motionSync"))?){D(1.0)}else{D(0.0)}}))as f64))?};
let _={let obj=v_buffer_26.get();let key=D(5.0);c.set(obj,key,{let left=c.get(v_config_25.get(),S("enabledMask"))?;if left.nil(){{if c.truth(v_base_27.get()){c.get(v_base_27.get(),D(5.0))?}else{D(63.0)}}}else{left}})?};
store(&v_doubleMask_28,D((c.int(c.get(v_buffer_26.get(),D(6.0))?)&c.int(D(192.0)))as f64));
{let v_i_32=Cell::new(U);store(&v_i_32,D(0.0));'v_loop_31: while c.truth(B(c.cmp(v_i_32.get(),c.load("m_compx_paw3395_config",super::m_compx_paw3395_config::init,"PAW3395_DPI_STAGE_COUNT")?)<0.0)){c.step()?;'v_loop_31_next: {{
let v_dpi_33=Cell::new(U);
let v_bit_34=Cell::new(U);
let v_raw_35=Cell::new(U);
let v_doubled_36=Cell::new(U);
store(&v_dpi_33,{let left={let left=c.get(c.get(v_config_25.get(),S("stages"))?,v_i_32.get())?;if left.nil(){c.get(c.load("m_compx_paw3395_config",super::m_compx_paw3395_config::init,"PAW3395_DPI_DEFAULT_STAGES")?,v_i_32.get())?}else{left}};if left.nil(){D(1600.0)}else{left}});
store(&v_bit_34,D((c.int(D(1.0))<<(c.int(v_i_32.get())&31))as f64));
if c.truth({let left=v_base_27.get();if c.truth(left){B(c.eq(v_dpi_33.get(),D(0.0)))}else{left}}){{

let _={let old=v_doubleMask_28.get();let new=D((c.int(old)|c.int(D((c.int(c.get(v_base_27.get(),D(6.0))?)&c.int(v_bit_34.get()))as f64)))as f64);store(&v_doubleMask_28,new);new};
break 'v_loop_31_next;
}}
let v_v_37=c.call(c.load("m_compx_paw3395_config",super::m_compx_paw3395_config::init,"encodePaw3395DpiStage")?,U,&[v_dpi_33.get()])?;store(&v_raw_35,c.get(v_v_37,S("raw"))?);store(&v_doubled_36,c.get(v_v_37,S("doubled"))?);
if c.truth(v_doubled_36.get()){let _={let old=v_doubleMask_28.get();let new=D((c.int(old)|c.int(v_bit_34.get()))as f64);store(&v_doubleMask_28,new);new};}
let _={let obj=v_buffer_26.get();let key=c.add(D(8.0),v_i_32.get());c.set(obj,key,D((c.int(v_raw_35.get())&c.int(D(255.0)))as f64))?};
let _={let obj=v_buffer_26.get();let key=c.add(D(16.0),v_i_32.get());c.set(obj,key,D((c.int(D((c.int(v_raw_35.get())>>(c.int(D(8.0))&31))as f64))&c.int(D(255.0)))as f64))?};
}}let _={let old=v_i_32.get();let new=c.add(old,D(1.0));store(&v_i_32,new);old};}}
let _={let obj=v_buffer_26.get();let key=D(6.0);c.set(obj,key,v_doubleMask_28.get())?};
let _={let obj=v_buffer_26.get();let key=D(24.0);c.set(obj,key,c.method(c.global("Math"),S("min"),&[c.load("m_compx_paw3395_config",super::m_compx_paw3395_config::init,"PAW3395_DPI_STAGE_COUNT")?,c.method(c.global("Math"),S("max"),&[D(1.0),c.get(v_config_25.get(),S("activeStage"))?])?])?)?};
if c.truth(c.get(v_config_25.get(),S("stageColors"))?){{

{let v_i_39=Cell::new(U);store(&v_i_39,D(0.0));'v_loop_38: while c.truth(B(c.cmp(v_i_39.get(),c.method(c.global("Math"),S("min"),&[c.load("m_compx_paw3395_config",super::m_compx_paw3395_config::init,"PAW3395_DPI_STAGE_COUNT")?,c.get(c.get(v_config_25.get(),S("stageColors"))?,S("length"))?])?)<0.0)){c.step()?;'v_loop_38_next: {{
let v_rgb_40=Cell::new(U);
store(&v_rgb_40,c.call(c.load("m_compx_paw3395_config",super::m_compx_paw3395_config::init,"parseHexColor")?,U,&[c.get(c.get(v_config_25.get(),S("stageColors"))?,v_i_39.get())?])?);
let _=c.method(v_buffer_26.get(),S("set"),&[v_rgb_40.get(),c.add(D(25.0),D(c.num(v_i_39.get())*c.num(D(3.0))))])?;
}}let _={let old=v_i_39.get();let new=c.add(old,D(1.0));store(&v_i_39,new);old};}}
}}
store(&v_sum_29,c.call(c.load("m_compx_paw3395_config",super::m_compx_paw3395_config::init,"dpiChecksum")?,U,&[v_buffer_26.get()])?);
let _={let obj=v_buffer_26.get();let key=D(50.0);c.set(obj,key,D((c.int(D((c.int(v_sum_29.get())>>(c.int(D(8.0))&31))as f64))&c.int(D(255.0)))as f64))?};
let _={let obj=v_buffer_26.get();let key=D(51.0);c.set(obj,key,D((c.int(v_sum_29.get())&c.int(D(255.0)))as f64))?};
return Ok({if c.truth(c.get(v_config_25.get(),S("wired"))?){c.method(v_buffer_26.get(),S("subarray"),&[D(0.0),D(52.0)])?}else{v_buffer_26.get()}});
}
Ok(U)
}
// decodePaw3395DpiReport @ 159
fn v_decodePaw3395DpiReport_41(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_data_42=Cell::new(U);
store(&v_data_42,arg(args,0));
{
let v_buffer_43=Cell::new(U);
let v_expected_44=Cell::new(U);
let v_enabledMask_45=Cell::new(U);
let v_stages_46=Cell::new(U);
let v_stageColors_47=Cell::new(U);
let v_activeStage_48=Cell::new(U);
store(&v_buffer_43,v_data_42.get());
if c.truth({let left={let left=B(c.cmp(c.get(v_buffer_43.get(),S("length"))?,D(2.0))>=0.0);if c.truth(left){B(c.eq(c.get(v_buffer_43.get(),D(0.0))?,D(56.0)))}else{left}};if c.truth(left){B(c.eq(c.get(v_buffer_43.get(),D(1.0))?,D(1.0)))}else{left}}){{
let v_full_49=Cell::new(U);
store(&v_full_49,c.new_(c.global("Uint8Array"),&[c.add(c.get(v_buffer_43.get(),S("length"))?,D(1.0))])?);
let _={let obj=v_full_49.get();let key=D(0.0);c.set(obj,key,c.load("m_compx_paw3395_config",super::m_compx_paw3395_config::init,"PAW3395_DPI_REPORT_ID")?)?};
let _=c.method(v_full_49.get(),S("set"),&[v_buffer_43.get(),D(1.0)])?;
let _={store(&v_buffer_43,v_full_49.get())};
}}
if c.truth(B(c.cmp(c.get(v_buffer_43.get(),S("length"))?,D(52.0))<0.0)){return Ok(Null);}
if c.truth({let left={let left=B(!c.eq(c.get(v_buffer_43.get(),D(0.0))?,c.load("m_compx_paw3395_config",super::m_compx_paw3395_config::init,"PAW3395_DPI_REPORT_ID")?));if !c.truth(left){B(!c.eq(c.get(v_buffer_43.get(),D(1.0))?,D(56.0)))}else{left}};if !c.truth(left){B(!c.eq(c.get(v_buffer_43.get(),D(2.0))?,D(1.0)))}else{left}}){return Ok(Null);}
store(&v_expected_44,D((c.int(D((c.int(D((c.int(c.get(v_buffer_43.get(),D(50.0))?)<<(c.int(D(8.0))&31))as f64))|c.int(c.get(v_buffer_43.get(),D(51.0))?))as f64))&c.int(D(65535.0)))as f64));
if c.truth(B(!c.eq(c.call(c.load("m_compx_paw3395_config",super::m_compx_paw3395_config::init,"dpiChecksum")?,U,&[v_buffer_43.get()])?,v_expected_44.get()))){return Ok(Null);}
store(&v_enabledMask_45,c.get(v_buffer_43.get(),D(5.0))?);
store(&v_stages_46,c.list(&[]));
store(&v_stageColors_47,c.list(&[]));
{let v_i_51=Cell::new(U);store(&v_i_51,D(0.0));'v_loop_50: while c.truth(B(c.cmp(v_i_51.get(),c.load("m_compx_paw3395_config",super::m_compx_paw3395_config::init,"PAW3395_DPI_STAGE_COUNT")?)<0.0)){c.step()?;'v_loop_50_next: {{
let v_raw_52=Cell::new(U);
let v_doubled_53=Cell::new(U);
let v_enabled_54=Cell::new(U);
store(&v_raw_52,D((c.int(D((c.int(c.get(v_buffer_43.get(),c.add(D(16.0),v_i_51.get()))?)<<(c.int(D(8.0))&31))as f64))|c.int(c.get(v_buffer_43.get(),c.add(D(8.0),v_i_51.get()))?))as f64));
store(&v_doubled_53,B(c.eq(D((c.int(D((c.int(c.get(v_buffer_43.get(),D(6.0))?)>>(c.int(v_i_51.get())&31))as f64))&c.int(D(1.0)))as f64),D(1.0))));
store(&v_enabled_54,B(c.eq(D((c.int(D((c.int(v_enabledMask_45.get())>>(c.int(v_i_51.get())&31))as f64))&c.int(D(1.0)))as f64),D(1.0))));
if c.truth({let left={let left=B(!c.truth(v_enabled_54.get()));if c.truth(left){B(c.eq(v_raw_52.get(),D(0.0)))}else{left}};if c.truth(left){B(!c.truth(v_doubled_53.get()))}else{left}}){{

let _=c.method(v_stages_46.get(),S("push"),&[D(0.0)])?;
}}else{{
let v_dpi_55=Cell::new(U);
store(&v_dpi_55,c.call(c.load("m_compx_paw3395_config",super::m_compx_paw3395_config::init,"decodePaw3395DpiStage")?,U,&[v_raw_52.get(),v_doubled_53.get()])?);
if c.truth({let left=B(c.cmp(v_dpi_55.get(),c.load("m_compx_paw3395_config",super::m_compx_paw3395_config::init,"PAW3395_DPI_MIN")?)<0.0);if !c.truth(left){B(c.cmp(v_dpi_55.get(),c.load("m_compx_paw3395_config",super::m_compx_paw3395_config::init,"PAW3395_DPI_MAX")?)>0.0)}else{left}}){return Ok(Null);}
let _=c.method(v_stages_46.get(),S("push"),&[v_dpi_55.get()])?;
}}
let _=c.method(v_stageColors_47.get(),S("push"),&[c.call(c.load("m_compx_paw3395_config",super::m_compx_paw3395_config::init,"formatHexColor")?,U,&[v_buffer_43.get(),c.add(D(25.0),D(c.num(v_i_51.get())*c.num(D(3.0))))])?])?;
}}let _={let old=v_i_51.get();let new=c.add(old,D(1.0));store(&v_i_51,new);old};}}
store(&v_activeStage_48,c.method(c.global("Math"),S("min"),&[c.load("m_compx_paw3395_config",super::m_compx_paw3395_config::init,"PAW3395_DPI_STAGE_COUNT")?,c.method(c.global("Math"),S("max"),&[D(1.0),c.get(v_buffer_43.get(),D(24.0))?])?])?);
return Ok(c.obj(&[(S("stages"),v_stages_46.get()),
(S("activeStage"),v_activeStage_48.get()),
(S("lod"),{if c.truth(B(!c.eq(D((c.int(D((c.int(c.get(v_buffer_43.get(),D(3.0))?)>>(c.int(D(4.0))&31))as f64))&c.int(D(15.0)))as f64),D(0.0)))){S("High")}else{S("Low")}}),
(S("rippleControl"),B(c.eq(D((c.int(c.get(v_buffer_43.get(),D(3.0))?)&c.int(D(1.0)))as f64),D(1.0)))),
(S("angleSnap"),B(c.eq(D((c.int(D((c.int(c.get(v_buffer_43.get(),D(4.0))?)>>(c.int(D(4.0))&31))as f64))&c.int(D(1.0)))as f64),D(1.0)))),
(S("motionSync"),B(c.eq(D((c.int(c.get(v_buffer_43.get(),D(4.0))?)&c.int(D(1.0)))as f64),D(1.0)))),
(S("enabledMask"),v_enabledMask_45.get()),
(S("stageColors"),v_stageColors_47.get()),
(S("base"),c.method(v_buffer_43.get(),S("slice"),&[D(0.0),c.method(c.global("Math"),S("min"),&[c.get(v_buffer_43.get(),S("length"))?,D(56.0)])?])?)]));
}
Ok(U)
}
// pollingIndexToHz @ 205
fn v_pollingIndexToHz_56(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_index_57=Cell::new(U);
store(&v_index_57,arg(args,0));
{

if c.truth({let left=B(c.cmp(v_index_57.get(),D(1.0))<0.0);if !c.truth(left){B(c.cmp(v_index_57.get(),c.get(c.load("m_compx_paw3395_config",super::m_compx_paw3395_config::init,"PAW3395_POLLING_RATES_ALL")?,S("length"))?)>0.0)}else{left}}){return Ok(Null);}
return Ok({let left=c.get(c.load("m_compx_paw3395_config",super::m_compx_paw3395_config::init,"PAW3395_POLLING_RATES_ALL")?,D(c.num(v_index_57.get())-c.num(D(1.0))))?;if left.nil(){Null}else{left}});
}
Ok(U)
}
// pollingHzToIndex @ 210
fn v_pollingHzToIndex_58(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_hz_59=Cell::new(U);
store(&v_hz_59,arg(args,0));
{
let v_idx_60=Cell::new(U);
store(&v_idx_60,c.method(c.load("m_compx_paw3395_config",super::m_compx_paw3395_config::init,"PAW3395_POLLING_RATES_ALL")?,S("indexOf"),&[v_hz_59.get()])?);
return Ok({if c.truth(B(c.cmp(v_idx_60.get(),D(0.0))>=0.0)){c.add(v_idx_60.get(),D(1.0))}else{Null}});
}
Ok(U)
}
// decodePaw3395PollingReport @ 219
fn v_decodePaw3395PollingReport_61(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_data_62=Cell::new(U);
store(&v_data_62,arg(args,0));
{
let v_report_63=Cell::new(U);
let v_rawByte_64=Cell::new(U);
let v_wirelessHz_65=Cell::new(U);
let v_wiredHz_66=Cell::new(U);
store(&v_report_63,c.call(c.load("m_compx_x11_config",super::m_compx_x11_config::init,"normalizeX11Report")?,U,&[c.load("m_compx_x11_config",super::m_compx_x11_config::init,"X11_POLLING_REPORT_ID")?,v_data_62.get()])?);
if c.truth({let left={let left=B(!c.truth(v_report_63.get()));if !c.truth(left){B(c.cmp(c.get(v_report_63.get(),S("length"))?,D(5.0))<0.0)}else{left}};if !c.truth(left){B(!c.eq(c.get(v_report_63.get(),D(2.0))?,D(1.0)))}else{left}}){return Ok(Null);}
store(&v_rawByte_64,c.get(v_report_63.get(),D(3.0))?);
if c.truth(B(!c.eq(D((c.int(D((c.int(v_rawByte_64.get())^c.int(c.get(v_report_63.get(),D(4.0))?))as f64))&c.int(D(255.0)))as f64),D(255.0)))){return Ok(Null);}
store(&v_wirelessHz_65,c.call(c.load("m_compx_paw3395_config",super::m_compx_paw3395_config::init,"pollingIndexToHz")?,U,&[D((c.int(D((c.int(v_rawByte_64.get())>>(c.int(D(4.0))&31))as f64))&c.int(D(15.0)))as f64)])?);
store(&v_wiredHz_66,c.call(c.load("m_compx_paw3395_config",super::m_compx_paw3395_config::init,"pollingIndexToHz")?,U,&[D((c.int(v_rawByte_64.get())&c.int(D(15.0)))as f64)])?);
if c.truth({let left=B(c.eq(v_wirelessHz_65.get(),Null));if !c.truth(left){B(c.eq(v_wiredHz_66.get(),Null))}else{left}}){return Ok(Null);}
return Ok(c.obj(&[(S("wiredHz"),v_wiredHz_66.get()),
(S("wirelessHz"),v_wirelessHz_65.get()),
(S("rawByte"),v_rawByte_64.get())]));
}
Ok(U)
}
// buildPaw3395PollingReport @ 236
fn v_buildPaw3395PollingReport_67(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_options_68=Cell::new(U);
store(&v_options_68,arg(args,0));
{
let v_base_69=Cell::new(U);
let v_high_70=Cell::new(U);
let v_low_71=Cell::new(U);
let v_raw_72=Cell::new(U);
store(&v_base_69,{let left=c.get(v_options_68.get(),S("baseRawByte"))?;if left.nil(){D(68.0)}else{left}});
store(&v_high_70,D((c.int(D((c.int(v_base_69.get())>>(c.int(D(4.0))&31))as f64))&c.int(D(15.0)))as f64));
store(&v_low_71,D((c.int(v_base_69.get())&c.int(D(15.0)))as f64));
if c.truth(B(!c.eq(c.get(v_options_68.get(),S("wirelessHz"))?,U))){{
let v_idx_73=Cell::new(U);
store(&v_idx_73,c.call(c.load("m_compx_paw3395_config",super::m_compx_paw3395_config::init,"pollingHzToIndex")?,U,&[c.get(v_options_68.get(),S("wirelessHz"))?])?);
if c.truth(B(c.eq(v_idx_73.get(),Null))){return Err(c.new_(c.global("RangeError"),&[c.concat(&[S("Unsupported wireless polling rate: "),c.get(v_options_68.get(),S("wirelessHz"))?,S(" Hz.")])])?);}
let _={store(&v_high_70,v_idx_73.get())};
}}
if c.truth(B(!c.eq(c.get(v_options_68.get(),S("wiredHz"))?,U))){{
let v_idx_74=Cell::new(U);
store(&v_idx_74,c.call(c.load("m_compx_paw3395_config",super::m_compx_paw3395_config::init,"pollingHzToIndex")?,U,&[c.get(v_options_68.get(),S("wiredHz"))?])?);
if c.truth({let left=B(c.eq(v_idx_74.get(),Null));if !c.truth(left){B(c.cmp(c.get(v_options_68.get(),S("wiredHz"))?,D(1000.0))>0.0)}else{left}}){{

return Err(c.new_(c.global("RangeError"),&[c.concat(&[S("Unsupported wired polling rate: "),c.get(v_options_68.get(),S("wiredHz"))?,S(" Hz.")])])?);
}}
let _={store(&v_low_71,v_idx_74.get())};
}}
store(&v_raw_72,D((c.int(D((c.int(D((c.int(v_high_70.get())&c.int(D(15.0)))as f64))<<(c.int(D(4.0))&31))as f64))|c.int(D((c.int(v_low_71.get())&c.int(D(15.0)))as f64)))as f64));
return Ok(c.new_(c.global("Uint8Array"),&[c.list(&[c.load("m_compx_x11_config",super::m_compx_x11_config::init,"X11_POLLING_REPORT_ID")?,D(9.0),D(1.0),v_raw_72.get(),D((c.int(D((!c.int(v_raw_72.get()))as f64))&c.int(D(255.0)))as f64),D(0.0),D(0.0),D(0.0),D(0.0)])])?);
}
Ok(U)
}
// callback @ 315
fn v_callback_78(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_action_76=caps[0];
let v_bytes_79=Cell::new(U);
let v_v_80=arg(args,0);store(&v_bytes_79,c.get(v_v_80,D(1.0))?);
Ok({let left={let left=B(c.eq(c.get(v_bytes_79.get(),D(0.0))?,c.get(c.val(v_action_76),D(0.0))?));if c.truth(left){B(c.eq(c.get(v_bytes_79.get(),D(1.0))?,c.get(c.val(v_action_76),D(1.0))?))}else{left}};if c.truth(left){B(c.eq(c.get(v_bytes_79.get(),D(2.0))?,c.get(c.val(v_action_76),D(2.0))?))}else{left}})
}
// paw3395ActionLabel @ 314
fn v_paw3395ActionLabel_75(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_action_76=c.slot(U);
c.assign(v_action_76,arg(args,0));
{
let v_match_77=Cell::new(U);
store(&v_match_77,c.method(c.method(c.global("Object"),S("entries"),&[c.load("m_compx_paw3395_config",super::m_compx_paw3395_config::init,"PAW3395_BUTTON_ACTIONS")?])?,S("find"),&[c.func(v_callback_78,false,Some(this),&[v_action_76])])?);
return Ok({let left='v_opt_81: {c.get({let optional=v_match_77.get();if optional.nil(){break 'v_opt_81 U;}optional},D(0.0))?};if left.nil(){S("Custom")}else{left}});
}
Ok(U)
}
// callback @ 326
fn v_callback_86(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_total_87=Cell::new(U);
let v_byte_88=Cell::new(U);
store(&v_total_87,arg(args,0));
store(&v_byte_88,arg(args,1));
Ok(D((c.int(c.add(v_total_87.get(),v_byte_88.get()))&c.int(D(65535.0)))as f64))
}
// callback @ 329
fn v_callback_89(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_report_84=caps[0];
let v___90=Cell::new(U);
let v_slot_91=Cell::new(U);
store(&v___90,arg(args,0));
store(&v_slot_91,arg(args,1));
{
let v_offset_92=Cell::new(U);
store(&v_offset_92,c.add(D(3.0),D(c.num(v_slot_91.get())*c.num(D(3.0)))));
return Ok(c.list(&[c.get(c.val(v_report_84),v_offset_92.get())?,c.get(c.val(v_report_84),c.add(v_offset_92.get(),D(1.0)))?,c.get(c.val(v_report_84),c.add(v_offset_92.get(),D(2.0)))?]));
}
Ok(U)
}
// decodePaw3395ButtonReport @ 322
fn v_decodePaw3395ButtonReport_82(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_data_83=Cell::new(U);
store(&v_data_83,arg(args,0));
{
let v_report_84=c.slot(U);
let v_sum_85=Cell::new(U);
c.assign(v_report_84,c.call(c.load("m_compx_x11_config",super::m_compx_x11_config::init,"normalizeX11Report")?,U,&[c.load("m_compx_x11_config",super::m_compx_x11_config::init,"X11_BUTTON_REPORT_ID")?,v_data_83.get()])?);
if c.truth({let left={let left=B(!c.truth(c.val(v_report_84)));if !c.truth(left){B(c.cmp(c.get(c.val(v_report_84),S("length"))?,D(59.0))<0.0)}else{left}};if !c.truth(left){B(!c.eq(c.get(c.val(v_report_84),D(2.0))?,D(1.0)))}else{left}}){return Ok(Null);}
store(&v_sum_85,c.method(c.method(c.val(v_report_84),S("subarray"),&[D(3.0),D(57.0)])?,S("reduce"),&[c.func(v_callback_86,false,Some(this),&[]),D(0.0)])?);
if c.truth(B(!c.eq(v_sum_85.get(),D((c.int(D((c.int(c.get(c.val(v_report_84),D(57.0))?)<<(c.int(D(8.0))&31))as f64))|c.int(c.get(c.val(v_report_84),D(58.0))?))as f64)))){return Ok(Null);}
return Ok(c.method(c.global("Array"),S("from"),&[c.obj(&[(S("length"),D(18.0))]),c.func(v_callback_89,false,Some(this),&[v_report_84])])?);
}
Ok(U)
}
// decodePaw3395VersionReport @ 336
fn v_decodePaw3395VersionReport_93(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_data_94=Cell::new(U);
store(&v_data_94,arg(args,0));
{
let v_report_95=Cell::new(U);
let v_word_96=Cell::new(U);
store(&v_report_95,c.call(c.load("m_compx_x11_config",super::m_compx_x11_config::init,"normalizeX11Report")?,U,&[c.load("m_compx_x11_config",super::m_compx_x11_config::init,"X11_VERSION_REPORT_ID")?,v_data_94.get()])?);
if c.truth({let left=B(!c.truth(v_report_95.get()));if !c.truth(left){B(c.cmp(c.get(v_report_95.get(),S("length"))?,D(8.0))<0.0)}else{left}}){return Ok(Null);}
store(&v_word_96,D((c.int(D((c.int(c.get(v_report_95.get(),D(2.0))?)<<(c.int(D(8.0))&31))as f64))|c.int(c.get(v_report_95.get(),D(3.0))?))as f64));
return Ok(c.obj(&[(S("modelId"),c.get(v_report_95.get(),D(2.0))?),
(S("versionHex"),c.method(c.method(v_word_96.get(),S("toString"),&[D(16.0)])?,S("padStart"),&[D(4.0),S("0")])?),
(S("raw"),c.method(v_report_95.get(),S("slice"),&[D(2.0),D(8.0)])?)]));
}
Ok(U)
}
// buildPaw3395QueryRequest @ 352
fn v_buildPaw3395QueryRequest_97(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_reportId_98=Cell::new(U);
let v_flag_99=Cell::new(U);
store(&v_reportId_98,arg(args,0));
let v_v_100=arg(args,1);store(&v_flag_99,if v_v_100.undef(){D(1.0)}else{v_v_100});
{

if c.truth(B(c.eq(v_reportId_98.get(),c.load("m_compx_paw3395_config",super::m_compx_paw3395_config::init,"PAW3395_PROFILE_REPORT_ID")?))){{

return Ok(c.new_(c.global("Uint8Array"),&[c.list(&[c.load("m_compx_paw3395_config",super::m_compx_paw3395_config::init,"PAW3395_PROFILE_REPORT_ID")?,D(128.0),D(0.0),v_flag_99.get(),D(0.0),D(0.0),D(0.0)])])?);
}}
return Ok(c.call(c.load("m_compx_x11_config",super::m_compx_x11_config::init,"buildX11QueryRequest")?,U,&[v_reportId_98.get(),v_flag_99.get()])?);
}
Ok(U)
}
// decodePaw3395ProfileReport @ 364
fn v_decodePaw3395ProfileReport_101(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_data_102=Cell::new(U);
store(&v_data_102,arg(args,0));
{
let v_buf_103=Cell::new(U);
let v_pollReport_104=Cell::new(U);
let v_polling_105=Cell::new(U);
let v_dpiReport_106=Cell::new(U);
let v_dpi_107=Cell::new(U);
let v_powerReport_108=Cell::new(U);
let v_power_109=Cell::new(U);
let v_btnReport_110=Cell::new(U);
let v_buttons_111=Cell::new(U);
store(&v_buf_103,v_data_102.get());
if c.truth({let left={let left=B(c.cmp(c.get(v_buf_103.get(),S("length"))?,D(2.0))>=0.0);if c.truth(left){B(c.eq(c.get(v_buf_103.get(),D(0.0))?,D(128.0)))}else{left}};if c.truth(left){B(c.eq(c.get(v_buf_103.get(),D(1.0))?,D(1.0)))}else{left}}){{
let v_full_112=Cell::new(U);
store(&v_full_112,c.new_(c.global("Uint8Array"),&[c.add(c.get(v_buf_103.get(),S("length"))?,D(1.0))])?);
let _={let obj=v_full_112.get();let key=D(0.0);c.set(obj,key,c.load("m_compx_paw3395_config",super::m_compx_paw3395_config::init,"PAW3395_PROFILE_REPORT_ID")?)?};
let _=c.method(v_full_112.get(),S("set"),&[v_buf_103.get(),D(1.0)])?;
let _={store(&v_buf_103,v_full_112.get())};
}}
if c.truth({let left={let left={let left=B(c.cmp(c.get(v_buf_103.get(),S("length"))?,D(121.0))<0.0);if !c.truth(left){B(!c.eq(c.get(v_buf_103.get(),D(0.0))?,c.load("m_compx_paw3395_config",super::m_compx_paw3395_config::init,"PAW3395_PROFILE_REPORT_ID")?))}else{left}};if !c.truth(left){B(!c.eq(c.get(v_buf_103.get(),D(1.0))?,D(128.0)))}else{left}};if !c.truth(left){B(!c.eq(c.get(v_buf_103.get(),D(2.0))?,D(1.0)))}else{left}}){{

return Ok(Null);
}}
store(&v_pollReport_104,c.new_(c.global("Uint8Array"),&[D(9.0)])?);
let _=c.method(v_pollReport_104.get(),S("set"),&[c.list(&[c.load("m_compx_x11_config",super::m_compx_x11_config::init,"X11_POLLING_REPORT_ID")?,D(9.0),D(1.0),c.get(v_buf_103.get(),D(3.0))?,c.get(v_buf_103.get(),D(4.0))?])])?;
store(&v_polling_105,c.call(c.load("m_compx_paw3395_config",super::m_compx_paw3395_config::init,"decodePaw3395PollingReport")?,U,&[v_pollReport_104.get()])?);
if c.truth(B(!c.truth(v_polling_105.get()))){return Ok(Null);}
store(&v_dpiReport_106,c.new_(c.global("Uint8Array"),&[D(56.0)])?);
let _=c.method(v_dpiReport_106.get(),S("set"),&[c.list(&[c.load("m_compx_paw3395_config",super::m_compx_paw3395_config::init,"PAW3395_DPI_REPORT_ID")?,D(56.0),D(1.0)])])?;
let _=c.method(v_dpiReport_106.get(),S("set"),&[c.method(v_buf_103.get(),S("subarray"),&[D(5.0),D(52.0)])?,D(3.0)])?;
let _={let obj=v_dpiReport_106.get();let key=D(50.0);c.set(obj,key,c.get(v_buf_103.get(),D(54.0))?)?};
let _={let obj=v_dpiReport_106.get();let key=D(51.0);c.set(obj,key,c.get(v_buf_103.get(),D(53.0))?)?};
store(&v_dpi_107,c.call(c.load("m_compx_paw3395_config",super::m_compx_paw3395_config::init,"decodePaw3395DpiReport")?,U,&[v_dpiReport_106.get()])?);
if c.truth(B(!c.truth(v_dpi_107.get()))){return Ok(Null);}
store(&v_powerReport_108,c.new_(c.global("Uint8Array"),&[D(15.0)])?);
let _=c.method(v_powerReport_108.get(),S("set"),&[c.list(&[c.load("m_compx_x11_config",super::m_compx_x11_config::init,"X11_POWER_REPORT_ID")?,D(15.0),D(1.0)])])?;
let _=c.method(v_powerReport_108.get(),S("set"),&[c.method(v_buf_103.get(),S("subarray"),&[D(55.0),D(63.0)])?,D(3.0)])?;
let _={let obj=v_powerReport_108.get();let key=D(11.0);c.set(obj,key,c.get(v_buf_103.get(),D(64.0))?)?};
let _={let obj=v_powerReport_108.get();let key=D(12.0);c.set(obj,key,c.get(v_buf_103.get(),D(63.0))?)?};
store(&v_power_109,c.call(c.load("m_compx_x11_config",super::m_compx_x11_config::init,"decodeX11PowerReport")?,U,&[v_powerReport_108.get()])?);
if c.truth(B(!c.truth(v_power_109.get()))){return Ok(Null);}
store(&v_btnReport_110,c.new_(c.global("Uint8Array"),&[D(59.0)])?);
let _=c.method(v_btnReport_110.get(),S("set"),&[c.list(&[c.load("m_compx_x11_config",super::m_compx_x11_config::init,"X11_BUTTON_REPORT_ID")?,D(59.0),D(1.0)])])?;
let _=c.method(v_btnReport_110.get(),S("set"),&[c.method(v_buf_103.get(),S("subarray"),&[D(65.0),D(119.0)])?,D(3.0)])?;
let _={let obj=v_btnReport_110.get();let key=D(57.0);c.set(obj,key,c.get(v_buf_103.get(),D(120.0))?)?};
let _={let obj=v_btnReport_110.get();let key=D(58.0);c.set(obj,key,c.get(v_buf_103.get(),D(119.0))?)?};
store(&v_buttons_111,c.call(c.load("m_compx_paw3395_config",super::m_compx_paw3395_config::init,"decodePaw3395ButtonReport")?,U,&[v_btnReport_110.get()])?);
if c.truth(B(!c.truth(v_buttons_111.get()))){return Ok(Null);}
return Ok(c.obj(&[(S("polling"),v_polling_105.get()),
(S("dpi"),v_dpi_107.get()),
(S("power"),v_power_109.get()),
(S("buttons"),v_buttons_111.get())]));
}
Ok(U)
}
// callback @ 45
fn v_callback_114(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v___115=Cell::new(U);
let v_i_116=Cell::new(U);
store(&v___115,arg(args,0));
store(&v_i_116,arg(args,1));
Ok(D(c.num(c.add(v_i_116.get(),D(1.0)))*c.num(c.load("m_compx_paw3395_config",super::m_compx_paw3395_config::init,"PAW3395_DPI_STEP")?)))
}
// callback @ 46
fn v_callback_117(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v___118=Cell::new(U);
let v_i_119=Cell::new(U);
store(&v___118,arg(args,0));
store(&v_i_119,arg(args,1));
Ok(c.add(c.load("m_compx_paw3395_config",super::m_compx_paw3395_config::init,"PAW3395_DPI_STANDARD_MAX")?,D(c.num(c.add(v_i_119.get(),D(1.0)))*c.num(c.load("m_compx_paw3395_config",super::m_compx_paw3395_config::init,"PAW3395_DPI_HIGH_STEP")?))))
}
// callback @ 273
fn v_callback_120(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_code_121=Cell::new(U);
store(&v_code_121,arg(args,0));
Ok(c.list(&[v_code_121.get(),D(0.0),D(0.0)]))
}
