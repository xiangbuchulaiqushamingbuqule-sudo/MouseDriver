// Native Rust port of @openmouse/protocol 0.92.0. AGPL-3.0-or-later. See tools/translate.mjs.
// ajazz/aj200p-products.js
use crate::*;
pub(super) fn init(c:&Ctx)->R{
let this=U;
c.define("m_ajazz_aj200p_products","model",c.func(v_model_1,false,None,&[]));
c.define("m_ajazz_aj200p_products","aj200pSettingsLength",c.func(v_aj200pSettingsLength_12,false,None,&[]));
c.define("m_ajazz_aj200p_products","RATE_1K",c.list(&[D(125.0),D(250.0),D(500.0),D(1000.0)]));
c.define("m_ajazz_aj200p_products","RATE_4K",c.list(&{let mut v_v_14=Vec::new();v_v_14.extend(c.items(c.load("m_ajazz_aj200p_products",super::m_ajazz_aj200p_products::init,"RATE_1K")?)?);v_v_14.push(D(2000.0));v_v_14.push(D(4000.0));v_v_14}));
c.define("m_ajazz_aj200p_products","RATE_8K",c.list(&{let mut v_v_15=Vec::new();v_v_15.extend(c.items(c.load("m_ajazz_aj200p_products",super::m_ajazz_aj200p_products::init,"RATE_4K")?)?);v_v_15.push(D(8000.0));v_v_15}));
c.define("m_ajazz_aj200p_products","catalogue",c.new_(c.global("Map"),&[])?);
let _=c.call(c.load("m_ajazz_aj200p_products",super::m_ajazz_aj200p_products::init,"model")?,U,&[S("AJ200 NL AI MC"),S("PAW3311"),D(24000.0),c.list(&[c.list(&[D(60675.0),B(true)]),c.list(&[D(60677.0),B(false)])])])?;
let _=c.call(c.load("m_ajazz_aj200p_products",super::m_ajazz_aj200p_products::init,"model")?,U,&[S("AJ200P NL AI MC"),S("PAW3311"),D(26000.0),c.list(&[c.list(&[D(60678.0),B(true)]),c.list(&[D(60672.0),B(false)])])])?;
let _=c.call(c.load("m_ajazz_aj200p_products",super::m_ajazz_aj200p_products::init,"model")?,U,&[S("AJ200 NL AI PRO+"),S("PAW3395"),D(32000.0),c.list(&[c.list(&[D(60679.0),B(true)]),c.list(&[D(60680.0),B(false)]),c.list(&[D(64520.0),B(false)])])])?;
let _=c.call(c.load("m_ajazz_aj200p_products",super::m_ajazz_aj200p_products::init,"model")?,U,&[S("AJ200P NL AI ULTRA"),S("PAW3950"),D(42000.0),c.list(&[c.list(&[D(60681.0),B(true)]),c.list(&[D(60682.0),B(false)]),c.list(&[D(64522.0),B(false)])])])?;
let _=c.call(c.load("m_ajazz_aj200p_products",super::m_ajazz_aj200p_products::init,"model")?,U,&[S("AJ200P NL AI ULTRA+"),S("PAW3950"),D(42000.0),c.list(&[c.list(&[D(60683.0),B(true)]),c.list(&[D(60684.0),B(false)]),c.list(&[D(64524.0),B(false)])]),c.obj(&[(S("flywheel"),B(true)),
(S("wirelessRates"),c.list(&[D(250.0),D(500.0),D(1000.0),D(2000.0),D(4000.0),D(8000.0)]))])])?;
let _=c.call(c.load("m_ajazz_aj200p_products",super::m_ajazz_aj200p_products::init,"model")?,U,&[S("AJ200P NL AI ULTRA-3955"),S("PAW3955"),D(80000.0),c.list(&[c.list(&[D(60701.0),B(true)]),c.list(&[D(60702.0),B(false)])])])?;
let _=c.call(c.load("m_ajazz_aj200p_products",super::m_ajazz_aj200p_products::init,"model")?,U,&[S("AJ200P NL AI ULTRA"),S("PAW3955"),D(80000.0),c.list(&[c.list(&[D(64542.0),B(false)])]),c.obj(&[(S("wirelessRates"),c.load("m_ajazz_aj200p_products",super::m_ajazz_aj200p_products::init,"RATE_8K")?)])])?;
let _=c.call(c.load("m_ajazz_aj200p_products",super::m_ajazz_aj200p_products::init,"model")?,U,&[S("AJ200P AI MASTER"),S("PAW3955"),D(80000.0),c.list(&[c.list(&[D(60699.0),B(true)]),c.list(&[D(60700.0),B(false)]),c.list(&[D(64540.0),B(false)])]),c.obj(&[(S("flywheel"),B(true)),
(S("wirelessRates"),c.load("m_ajazz_aj200p_products",super::m_ajazz_aj200p_products::init,"RATE_8K")?),
(S("hiddenActions"),B(true))])])?;
let _=c.call(c.load("m_ajazz_aj200p_products",super::m_ajazz_aj200p_products::init,"model")?,U,&[S("AJ200P NL AI S ULTRA"),S("PAW3955"),D(80000.0),c.list(&[c.list(&[D(60709.0),B(true)]),c.list(&[D(60710.0),B(false)]),c.list(&[D(64550.0),B(false)])]),c.obj(&[(S("wirelessRates"),c.load("m_ajazz_aj200p_products",super::m_ajazz_aj200p_products::init,"RATE_8K")?)])])?;
c.define("m_ajazz_aj200p_products","AJ200P_PRODUCTS",c.load("m_ajazz_aj200p_products",super::m_ajazz_aj200p_products::init,"catalogue")?);
Ok(U)
}
// model @ 5
fn v_model_1(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_name_2=Cell::new(U);
let v_sensor_3=Cell::new(U);
let v_maxDpi_4=Cell::new(U);
let v_ids_5=Cell::new(U);
let v_features_6=Cell::new(U);
store(&v_name_2,arg(args,0));
store(&v_sensor_3,arg(args,1));
store(&v_maxDpi_4,arg(args,2));
store(&v_ids_5,arg(args,3));
let v_v_7=arg(args,4);store(&v_features_6,if v_v_7.undef(){c.obj(&[])}else{v_v_7});
{

{'v_loop_8: for elem in c.items(v_ids_5.get())?{c.step()?;let v_id_9=Cell::new(U);
let v_wired_10=Cell::new(U);let v_v_11=elem;store(&v_id_9,c.get(v_v_11,D(0.0))?);store(&v_wired_10,c.get(v_v_11,D(1.0))?);'v_loop_8_next: {let _=c.method(c.load("m_ajazz_aj200p_products",super::m_ajazz_aj200p_products::init,"catalogue")?,S("set"),&[v_id_9.get(),c.obj(&[(S("name"),c.concat(&[S("AJAZZ "),v_name_2.get(),S("")])),
(S("sensor"),v_sensor_3.get()),
(S("wired"),v_wired_10.get()),
(S("verified"),B(c.eq(v_id_9.get(),D(60700.0)))),
(S("minDpi"),{if c.truth(B(c.eq(v_sensor_3.get(),S("PAW3955")))){D(1.0)}else{D(50.0)}}),
(S("maxDpi"),v_maxDpi_4.get()),
(S("stepDpi"),{if c.truth(B(c.eq(v_sensor_3.get(),S("PAW3955")))){D(1.0)}else{D(50.0)}}),
(S("flywheel"),{let left=c.get(v_features_6.get(),S("flywheel"))?;if left.nil(){B(false)}else{left}}),
(S("bleSetting"),B(!c.eq(v_sensor_3.get(),S("PAW3311")))),
(S("lodCodes"),{let left=c.get(v_features_6.get(),S("lodCodes"))?;if left.nil(){{if c.truth(B(c.eq(v_sensor_3.get(),S("PAW3311")))){c.list(&[])}else{{if c.truth(B(c.eq(v_sensor_3.get(),S("PAW3395")))){c.list(&[D(1.0),D(2.0)])}else{c.list(&[D(0.0),D(1.0),D(2.0)])}}}}}else{left}}),
(S("wirelessRates"),{let left=c.get(v_features_6.get(),S("wirelessRates"))?;if left.nil(){{if c.truth(B(c.eq(v_sensor_3.get(),S("PAW3311")))){c.load("m_ajazz_aj200p_products",super::m_ajazz_aj200p_products::init,"RATE_1K")?}else{c.load("m_ajazz_aj200p_products",super::m_ajazz_aj200p_products::init,"RATE_4K")?}}}else{left}}),
(S("wiredRates"),{if c.truth(B(c.eq(v_sensor_3.get(),S("PAW3311")))){c.load("m_ajazz_aj200p_products",super::m_ajazz_aj200p_products::init,"RATE_1K")?}else{c.load("m_ajazz_aj200p_products",super::m_ajazz_aj200p_products::init,"RATE_8K")?}}),
(S("hiddenActionsAnalyzed"),{let left=c.get(v_features_6.get(),S("hiddenActions"))?;if left.nil(){B(false)}else{left}})])])?;}}}
}
Ok(U)
}
// aj200pSettingsLength @ 64
fn v_aj200pSettingsLength_12(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_product_13=Cell::new(U);
store(&v_product_13,arg(args,0));
{

return Ok(c.add(c.add(D(30.0),c.call(c.global("Number"),U,&[c.get(v_product_13.get(),S("bleSetting"))?])?),{if c.truth(c.get(v_product_13.get(),S("flywheel"))?){D(8.0)}else{D(0.0)}}));
}
Ok(U)
}
