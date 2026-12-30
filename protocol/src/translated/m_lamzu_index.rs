// Native Rust port of @openmouse/protocol 0.92.0. AGPL-3.0-or-later. See tools/translate.mjs.
// lamzu/index.js
use crate::*;
pub(super) fn init(c:&Ctx)->R{
let this=U;
c.define("m_lamzu_index","lamzuProduct",c.func(v_lamzuProduct_1,false,None,&[]));
c.define("m_lamzu_index","LAMZU_VENDOR_ID",D(14142.0));
c.define("m_lamzu_index","RATES_1K",c.list(&[D(125.0),D(250.0),D(500.0),D(1000.0)]));
c.define("m_lamzu_index","RATES_8K",c.list(&[D(500.0),D(1000.0),D(2000.0),D(4000.0),D(8000.0)]));
c.define("m_lamzu_index","RATES_8K_FULL",c.list(&[D(125.0),D(250.0),D(500.0),D(1000.0),D(2000.0),D(4000.0),D(8000.0)]));
c.define("m_lamzu_index","CRDRAKO_PRODUCT_IDS",c.list(&[D(106.0),D(107.0)]));
c.define("m_lamzu_index","LUNAFURY_PRODUCT_IDS",c.list(&[D(50.0),D(51.0),D(84.0),D(132.0)]));
c.define("m_lamzu_index","ATTACKSHARK_PRODUCT_IDS",c.list(&[D(70.0),D(71.0),D(33.0),D(34.0),D(58.0),D(59.0)]));
c.define("m_lamzu_index","VANCER_PRODUCT_IDS",c.list(&[D(102.0),D(103.0),D(9.0),D(10.0)]));
c.define("m_lamzu_index","UNIUS_PRODUCT_IDS",c.list(&[D(60.0),D(61.0)]));
c.define("m_lamzu_index","UNIUS_BLACK_LOTUS",c.obj(&[(S("brand"),S("Unius")),
(S("model"),S("Black Lotus")),
(S("maxDpi"),D(26000.0)),
(S("maxDpiStages"),D(5.0)),
(S("separateDpiAxes"),B(false)),
(S("hyperMode"),B(false))]));
c.define("m_lamzu_index","RATES_VANCER_WIRED",c.list(&[D(500.0),D(1000.0)]));
c.define("m_lamzu_index","RATES_VANCER_8K",c.list(&[D(500.0),D(1000.0),D(2000.0),D(4000.0),D(8000.0)]));
c.define("m_lamzu_index","SLEEP_VANCER",c.method(c.global("Array"),S("from"),&[c.obj(&[(S("length"),D(30.0))]),c.func(v_callback_4,false,Some(this),&[])])?);
c.define("m_lamzu_index","VANCER",c.obj(&[(S("brand"),S("Vancer")),
(S("maxDpiStages"),D(5.0)),
(S("sleepOptions"),c.load("m_lamzu_index",super::m_lamzu_index::init,"SLEEP_VANCER")?),
(S("separateDpiAxes"),B(false)),
(S("hyperMode"),B(false))]));
c.define("m_lamzu_index","AKITSU_3395",{let v_obj_7=c.obj(&[]);c.copy(v_obj_7,c.load("m_lamzu_index",super::m_lamzu_index::init,"VANCER")?)?;
c.set(v_obj_7,S("model"),S("Akitsu 3395"))?;
c.set(v_obj_7,S("maxDpi"),D(26000.0))?;
c.set(v_obj_7,S("liftOffDistances"),c.list(&[S("Medium"),S("High")]))?;v_obj_7});
c.define("m_lamzu_index","LAMZU_PRODUCTS",c.new_(c.global("Map"),&[c.list(&[c.list(&[D(152.0),c.obj(&[(S("brand"),S("RAWM")),
(S("model"),S("Leviathan V4 GT")),
(S("wireless"),B(false)),
(S("pollingRates"),c.load("m_lamzu_index",super::m_lamzu_index::init,"RATES_8K_FULL")?),
(S("maxDpi"),D(45000.0)),
(S("magnetic"),B(true))])]),c.list(&[D(153.0),c.obj(&[(S("brand"),S("RAWM")),
(S("model"),S("Leviathan V4 GT")),
(S("wireless"),B(true)),
(S("pollingRates"),c.load("m_lamzu_index",super::m_lamzu_index::init,"RATES_8K_FULL")?),
(S("maxDpi"),D(45000.0)),
(S("magnetic"),B(true))])]),c.list(&[D(22.0),c.obj(&[(S("model"),S("Maya X V2")),
(S("wireless"),B(true)),
(S("pollingRates"),c.load("m_lamzu_index",super::m_lamzu_index::init,"RATES_8K")?)])]),c.list(&[D(28.0),c.obj(&[(S("model"),S("Maya X")),
(S("wireless"),B(false)),
(S("pollingRates"),c.load("m_lamzu_index",super::m_lamzu_index::init,"RATES_1K")?)])]),c.list(&[D(29.0),c.obj(&[(S("model"),S("Maya X")),
(S("wireless"),B(true)),
(S("pollingRates"),c.load("m_lamzu_index",super::m_lamzu_index::init,"RATES_1K")?)])]),c.list(&[D(30.0),c.obj(&[(S("model"),S("Maya X")),
(S("wireless"),B(true)),
(S("pollingRates"),c.load("m_lamzu_index",super::m_lamzu_index::init,"RATES_8K")?)])]),c.list(&[D(106.0),c.obj(&[(S("brand"),S("CRDRAKO")),
(S("model"),S("KO-ONE")),
(S("wireless"),B(false)),
(S("pollingRates"),c.load("m_lamzu_index",super::m_lamzu_index::init,"RATES_8K_FULL")?),
(S("mouseTarget"),D(0.0)),
(S("uiFamily"),S("crdrako"))])]),c.list(&[D(107.0),c.obj(&[(S("brand"),S("CRDRAKO")),
(S("model"),S("KO-ONE")),
(S("wireless"),B(true)),
(S("pollingRates"),c.load("m_lamzu_index",super::m_lamzu_index::init,"RATES_8K_FULL")?),
(S("mouseTarget"),D(2.0)),
(S("uiFamily"),S("crdrako"))])]),c.list(&[D(50.0),c.obj(&[(S("brand"),S("LunaFury")),
(S("model"),S("LUNA33")),
(S("wireless"),B(false)),
(S("pollingRates"),c.load("m_lamzu_index",super::m_lamzu_index::init,"RATES_1K")?),
(S("mouseTarget"),D(0.0)),
(S("maxDpi"),D(30000.0)),
(S("maxDpiStages"),D(6.0)),
(S("uiFamily"),S("lunafury"))])]),c.list(&[D(51.0),c.obj(&[(S("brand"),S("LunaFury")),
(S("model"),S("LUNA33")),
(S("wireless"),B(true)),
(S("pollingRates"),c.load("m_lamzu_index",super::m_lamzu_index::init,"RATES_8K_FULL")?),
(S("maxDpi"),D(30000.0)),
(S("maxDpiStages"),D(6.0)),
(S("uiFamily"),S("lunafury"))])]),c.list(&[D(84.0),c.obj(&[(S("brand"),S("LunaFury")),
(S("model"),S("TYPE33")),
(S("wireless"),B(false)),
(S("pollingRates"),c.load("m_lamzu_index",super::m_lamzu_index::init,"RATES_8K_FULL")?),
(S("mouseTarget"),D(0.0)),
(S("maxDpi"),D(30000.0)),
(S("maxDpiStages"),D(5.0)),
(S("uiFamily"),S("lunafury"))])]),c.list(&[D(132.0),c.obj(&[(S("brand"),S("LunaFury")),
(S("model"),S("TYPE33")),
(S("wireless"),B(true)),
(S("pollingRates"),c.load("m_lamzu_index",super::m_lamzu_index::init,"RATES_8K_FULL")?),
(S("maxDpi"),D(30000.0)),
(S("maxDpiStages"),D(5.0)),
(S("uiFamily"),S("lunafury"))])]),c.list(&[D(70.0),c.obj(&[(S("brand"),S("Attack Shark")),
(S("model"),S("R5 Ultra")),
(S("wireless"),B(false)),
(S("pollingRates"),c.load("m_lamzu_index",super::m_lamzu_index::init,"RATES_1K")?),
(S("maxDpi"),D(42000.0)),
(S("uiFamily"),S("attack-shark"))])]),c.list(&[D(71.0),c.obj(&[(S("brand"),S("Attack Shark")),
(S("model"),S("R5 Ultra")),
(S("wireless"),B(true)),
(S("pollingRates"),c.load("m_lamzu_index",super::m_lamzu_index::init,"RATES_8K_FULL")?),
(S("maxDpi"),D(42000.0)),
(S("uiFamily"),S("attack-shark")),
(S("dongleLed"),B(true))])]),c.list(&[D(33.0),c.obj(&[(S("brand"),S("Attack Shark")),
(S("model"),S("R6")),
(S("wireless"),B(false)),
(S("pollingRates"),c.load("m_lamzu_index",super::m_lamzu_index::init,"RATES_1K")?),
(S("maxDpi"),D(42000.0)),
(S("uiFamily"),S("attack-shark"))])]),c.list(&[D(34.0),c.obj(&[(S("brand"),S("Attack Shark")),
(S("model"),S("R6")),
(S("wireless"),B(true)),
(S("pollingRates"),c.load("m_lamzu_index",super::m_lamzu_index::init,"RATES_8K_FULL")?),
(S("maxDpi"),D(42000.0)),
(S("uiFamily"),S("attack-shark"))])]),c.list(&[D(58.0),c.obj(&[(S("brand"),S("Attack Shark")),
(S("model"),S("R8")),
(S("wireless"),B(false)),
(S("pollingRates"),c.load("m_lamzu_index",super::m_lamzu_index::init,"RATES_1K")?),
(S("maxDpi"),D(42000.0)),
(S("uiFamily"),S("attack-shark"))])]),c.list(&[D(59.0),c.obj(&[(S("brand"),S("Attack Shark")),
(S("model"),S("R8")),
(S("wireless"),B(true)),
(S("pollingRates"),c.load("m_lamzu_index",super::m_lamzu_index::init,"RATES_8K_FULL")?),
(S("maxDpi"),D(42000.0)),
(S("uiFamily"),S("attack-shark"))])]),c.list(&[D(102.0),{let v_obj_8=c.obj(&[]);c.copy(v_obj_8,c.load("m_lamzu_index",super::m_lamzu_index::init,"VANCER")?)?;
c.set(v_obj_8,S("model"),S("Akitsu Medium 3950"))?;
c.set(v_obj_8,S("wireless"),B(false))?;
c.set(v_obj_8,S("pollingRates"),c.load("m_lamzu_index",super::m_lamzu_index::init,"RATES_VANCER_WIRED")?)?;v_obj_8}]),c.list(&[D(103.0),{let v_obj_9=c.obj(&[]);c.copy(v_obj_9,c.load("m_lamzu_index",super::m_lamzu_index::init,"VANCER")?)?;
c.set(v_obj_9,S("model"),S("Akitsu Medium 3950"))?;
c.set(v_obj_9,S("wireless"),B(true))?;
c.set(v_obj_9,S("pollingRates"),c.load("m_lamzu_index",super::m_lamzu_index::init,"RATES_VANCER_8K")?)?;v_obj_9}]),c.list(&[D(60.0),{let v_obj_10=c.obj(&[]);c.copy(v_obj_10,c.load("m_lamzu_index",super::m_lamzu_index::init,"UNIUS_BLACK_LOTUS")?)?;
c.set(v_obj_10,S("model"),S("Black Lotus"))?;
c.set(v_obj_10,S("wireless"),B(false))?;
c.set(v_obj_10,S("pollingRates"),c.load("m_lamzu_index",super::m_lamzu_index::init,"RATES_VANCER_WIRED")?)?;v_obj_10}]),c.list(&[D(61.0),{let v_obj_11=c.obj(&[]);c.copy(v_obj_11,c.load("m_lamzu_index",super::m_lamzu_index::init,"UNIUS_BLACK_LOTUS")?)?;
c.set(v_obj_11,S("model"),S("Black Lotus"))?;
c.set(v_obj_11,S("wireless"),B(true))?;
c.set(v_obj_11,S("pollingRates"),c.load("m_lamzu_index",super::m_lamzu_index::init,"RATES_VANCER_8K")?)?;v_obj_11}]),c.list(&[D(9.0),{let v_obj_12=c.obj(&[]);c.copy(v_obj_12,c.load("m_lamzu_index",super::m_lamzu_index::init,"AKITSU_3395")?)?;
c.set(v_obj_12,S("wireless"),B(false))?;
c.set(v_obj_12,S("pollingRates"),c.load("m_lamzu_index",super::m_lamzu_index::init,"RATES_VANCER_WIRED")?)?;v_obj_12}]),c.list(&[D(10.0),{let v_obj_13=c.obj(&[]);c.copy(v_obj_13,c.load("m_lamzu_index",super::m_lamzu_index::init,"AKITSU_3395")?)?;
c.set(v_obj_13,S("wireless"),B(true))?;
c.set(v_obj_13,S("pollingRates"),c.load("m_lamzu_index",super::m_lamzu_index::init,"RATES_VANCER_8K")?)?;v_obj_13}])])])?);
c.define("m_lamzu_index","LAMZU_INCA_VENDOR_ID",D(14256.0));
c.define("m_lamzu_index","LAMZU_VENDOR_IDS",c.list(&[c.load("m_lamzu_index",super::m_lamzu_index::init,"LAMZU_VENDOR_ID")?,c.load("m_lamzu_index",super::m_lamzu_index::init,"LAMZU_INCA_VENDOR_ID")?]));
c.define("m_lamzu_index","LAMZU_INCA_PRODUCTS",c.new_(c.global("Map"),&[c.list(&[c.list(&[D(1.0),c.obj(&[(S("model"),S("Aurora 8K Receiver")),
(S("wireless"),B(true)),
(S("pollingRates"),c.load("m_lamzu_index",super::m_lamzu_index::init,"RATES_8K")?)])]),c.list(&[D(3.0),c.obj(&[(S("model"),S("Aurora 1K Receiver")),
(S("wireless"),B(true)),
(S("pollingRates"),c.load("m_lamzu_index",super::m_lamzu_index::init,"RATES_1K")?)])]),c.list(&[D(5.0),c.obj(&[(S("model"),S("Tachi")),
(S("wireless"),B(false)),
(S("pollingRates"),c.load("m_lamzu_index",super::m_lamzu_index::init,"RATES_1K")?)])]),c.list(&[D(11.0),c.obj(&[(S("model"),S("Tachi")),
(S("wireless"),B(true)),
(S("pollingRates"),c.load("m_lamzu_index",super::m_lamzu_index::init,"RATES_1K")?)])]),c.list(&[D(12.0),c.obj(&[(S("model"),S("Tachi")),
(S("wireless"),B(true)),
(S("pollingRates"),c.load("m_lamzu_index",super::m_lamzu_index::init,"RATES_8K")?)])]),c.list(&[D(7.0),c.obj(&[(S("model"),S("Paro Aurora")),
(S("wireless"),B(false)),
(S("pollingRates"),c.load("m_lamzu_index",super::m_lamzu_index::init,"RATES_1K")?)])]),c.list(&[D(13.0),c.obj(&[(S("model"),S("Paro Aurora")),
(S("wireless"),B(true)),
(S("pollingRates"),c.load("m_lamzu_index",super::m_lamzu_index::init,"RATES_1K")?)])]),c.list(&[D(14.0),c.obj(&[(S("model"),S("Paro Aurora")),
(S("wireless"),B(true)),
(S("pollingRates"),c.load("m_lamzu_index",super::m_lamzu_index::init,"RATES_8K")?)])]),c.list(&[D(9.0),c.obj(&[(S("model"),S("Inca 8K")),
(S("wireless"),B(false)),
(S("pollingRates"),c.load("m_lamzu_index",super::m_lamzu_index::init,"RATES_1K")?)])]),c.list(&[D(15.0),c.obj(&[(S("model"),S("Inca 8K")),
(S("wireless"),B(true)),
(S("pollingRates"),c.load("m_lamzu_index",super::m_lamzu_index::init,"RATES_1K")?)])]),c.list(&[D(16.0),c.obj(&[(S("model"),S("Inca 8K")),
(S("wireless"),B(true)),
(S("pollingRates"),c.load("m_lamzu_index",super::m_lamzu_index::init,"RATES_8K")?)])]),c.list(&[D(17.0),c.obj(&[(S("model"),S("Maya")),
(S("wireless"),B(false)),
(S("pollingRates"),c.load("m_lamzu_index",super::m_lamzu_index::init,"RATES_1K")?)])]),c.list(&[D(19.0),c.obj(&[(S("model"),S("Maya")),
(S("wireless"),B(true)),
(S("pollingRates"),c.load("m_lamzu_index",super::m_lamzu_index::init,"RATES_1K")?)])]),c.list(&[D(21.0),c.obj(&[(S("model"),S("Maya")),
(S("wireless"),B(true)),
(S("pollingRates"),c.load("m_lamzu_index",super::m_lamzu_index::init,"RATES_8K")?)])]),c.list(&[D(23.0),c.obj(&[(S("model"),S("Thorn")),
(S("wireless"),B(false)),
(S("pollingRates"),c.load("m_lamzu_index",super::m_lamzu_index::init,"RATES_1K")?)])]),c.list(&[D(25.0),c.obj(&[(S("model"),S("Thorn")),
(S("wireless"),B(true)),
(S("pollingRates"),c.load("m_lamzu_index",super::m_lamzu_index::init,"RATES_1K")?)])]),c.list(&[D(27.0),c.obj(&[(S("model"),S("Thorn")),
(S("wireless"),B(true)),
(S("pollingRates"),c.load("m_lamzu_index",super::m_lamzu_index::init,"RATES_8K")?)])]),c.list(&[D(28.0),c.obj(&[(S("model"),S("Tachi Lite")),
(S("wireless"),B(false)),
(S("pollingRates"),c.load("m_lamzu_index",super::m_lamzu_index::init,"RATES_1K")?)])]),c.list(&[D(30.0),c.obj(&[(S("model"),S("Tachi Lite")),
(S("wireless"),B(true)),
(S("pollingRates"),c.load("m_lamzu_index",super::m_lamzu_index::init,"RATES_8K")?)])]),c.list(&[D(31.0),c.obj(&[(S("model"),S("Maya X V2")),
(S("wireless"),B(false)),
(S("pollingRates"),c.load("m_lamzu_index",super::m_lamzu_index::init,"RATES_1K")?)])]),c.list(&[D(33.0),c.obj(&[(S("model"),S("Thorn V2")),
(S("wireless"),B(false)),
(S("pollingRates"),c.load("m_lamzu_index",super::m_lamzu_index::init,"RATES_1K")?)])]),c.list(&[D(35.0),c.obj(&[(S("model"),S("Thorn V2")),
(S("wireless"),B(true)),
(S("pollingRates"),c.load("m_lamzu_index",super::m_lamzu_index::init,"RATES_8K")?)])]),c.list(&[D(37.0),c.obj(&[(S("model"),S("Atlantis OG Champion")),
(S("wireless"),B(false)),
(S("pollingRates"),c.load("m_lamzu_index",super::m_lamzu_index::init,"RATES_1K")?)])]),c.list(&[D(39.0),c.obj(&[(S("model"),S("Atlantis OG Champion")),
(S("wireless"),B(true)),
(S("pollingRates"),c.load("m_lamzu_index",super::m_lamzu_index::init,"RATES_8K")?)])]),c.list(&[D(40.0),c.obj(&[(S("model"),S("Atlantis Mini")),
(S("wireless"),B(false)),
(S("pollingRates"),c.load("m_lamzu_index",super::m_lamzu_index::init,"RATES_1K")?)])]),c.list(&[D(42.0),c.obj(&[(S("model"),S("Atlantis Mini")),
(S("wireless"),B(true)),
(S("pollingRates"),c.load("m_lamzu_index",super::m_lamzu_index::init,"RATES_8K")?)])]),c.list(&[D(43.0),c.obj(&[(S("model"),S("Atlantis Mini")),
(S("wireless"),B(true)),
(S("pollingRates"),c.load("m_lamzu_index",super::m_lamzu_index::init,"RATES_1K")?)])]),c.list(&[D(44.0),c.obj(&[(S("model"),S("Maya M (54H20)")),
(S("wireless"),B(false)),
(S("pollingRates"),c.load("m_lamzu_index",super::m_lamzu_index::init,"RATES_8K")?)])]),c.list(&[D(46.0),c.obj(&[(S("model"),S("Maya M / Thorn V2 8K Receiver")),
(S("wireless"),B(true)),
(S("pollingRates"),c.load("m_lamzu_index",super::m_lamzu_index::init,"RATES_8K")?),
(S("maxDpi"),D(50000.0))])]),c.list(&[D(48.0),c.obj(&[(S("model"),S("Thorn V2 (54H20)")),
(S("wireless"),B(false)),
(S("pollingRates"),c.load("m_lamzu_index",super::m_lamzu_index::init,"RATES_8K")?),
(S("maxDpi"),D(50000.0))])]),c.list(&[D(50.0),c.obj(&[(S("model"),S("Thorn V2 (54H20)")),
(S("wireless"),B(true)),
(S("pollingRates"),c.load("m_lamzu_index",super::m_lamzu_index::init,"RATES_8K")?),
(S("maxDpi"),D(50000.0))])]),c.list(&[D(52.0),c.obj(&[(S("model"),S("DM198 (54H20)")),
(S("wireless"),B(false)),
(S("pollingRates"),c.load("m_lamzu_index",super::m_lamzu_index::init,"RATES_8K")?)])]),c.list(&[D(54.0),c.obj(&[(S("model"),S("Aurora 54H20 8K Receiver")),
(S("wireless"),B(true)),
(S("pollingRates"),c.load("m_lamzu_index",super::m_lamzu_index::init,"RATES_8K")?),
(S("maxDpi"),D(50000.0))])]),c.list(&[D(56.0),c.obj(&[(S("model"),S("DM198_OP (54H20)")),
(S("wireless"),B(false)),
(S("pollingRates"),c.load("m_lamzu_index",super::m_lamzu_index::init,"RATES_8K")?)])]),c.list(&[D(58.0),c.obj(&[(S("model"),S("Maya X (54H20)")),
(S("wireless"),B(false)),
(S("pollingRates"),c.load("m_lamzu_index",super::m_lamzu_index::init,"RATES_8K")?)])]),c.list(&[D(59.0),c.obj(&[(S("model"),S("Maya X (54H20)")),
(S("wireless"),B(true)),
(S("pollingRates"),c.load("m_lamzu_index",super::m_lamzu_index::init,"RATES_8K")?)])]),c.list(&[D(60.0),c.obj(&[(S("model"),S("Maya (54H20)")),
(S("wireless"),B(false)),
(S("pollingRates"),c.load("m_lamzu_index",super::m_lamzu_index::init,"RATES_8K")?)])]),c.list(&[D(62.0),c.obj(&[(S("model"),S("Atlantis Mini (54H20)")),
(S("wireless"),B(false)),
(S("pollingRates"),c.load("m_lamzu_index",super::m_lamzu_index::init,"RATES_8K")?)])]),c.list(&[D(63.0),c.obj(&[(S("model"),S("Atlantis Mini (54H20)")),
(S("wireless"),B(true)),
(S("pollingRates"),c.list(&[D(125.0),D(500.0),D(1000.0),D(2000.0),D(4000.0),D(8000.0)]))])]),c.list(&[D(64.0),c.obj(&[(S("model"),S("Thorn V2 (54H20 3955)")),
(S("wireless"),B(false)),
(S("pollingRates"),c.load("m_lamzu_index",super::m_lamzu_index::init,"RATES_8K")?),
(S("maxDpi"),D(50000.0))])]),c.list(&[D(66.0),c.obj(&[(S("model"),S("Orcus")),
(S("wireless"),B(false)),
(S("pollingRates"),c.load("m_lamzu_index",super::m_lamzu_index::init,"RATES_8K")?),
(S("maxDpi"),D(50000.0))])]),c.list(&[D(68.0),c.obj(&[(S("model"),S("Maya X (LM20)")),
(S("wireless"),B(false)),
(S("pollingRates"),c.load("m_lamzu_index",super::m_lamzu_index::init,"RATES_8K")?),
(S("maxDpi"),D(50000.0))])]),c.list(&[D(70.0),c.obj(&[(S("model"),S("Mini (LM20)")),
(S("wireless"),B(false)),
(S("pollingRates"),c.load("m_lamzu_index",super::m_lamzu_index::init,"RATES_8K")?),
(S("maxDpi"),D(50000.0))])]),c.list(&[D(72.0),c.obj(&[(S("model"),S("Aurora LM20 8K Receiver")),
(S("wireless"),B(true)),
(S("pollingRates"),c.load("m_lamzu_index",super::m_lamzu_index::init,"RATES_8K")?),
(S("maxDpi"),D(50000.0))])]),c.list(&[D(80.0),c.obj(&[(S("model"),S("Maya (LM20)")),
(S("wireless"),B(false)),
(S("pollingRates"),c.load("m_lamzu_index",super::m_lamzu_index::init,"RATES_8K")?),
(S("maxDpi"),D(50000.0))])]),c.list(&[D(82.0),c.obj(&[(S("model"),S("Maya M (LM20)")),
(S("wireless"),B(false)),
(S("pollingRates"),c.load("m_lamzu_index",super::m_lamzu_index::init,"RATES_8K")?),
(S("maxDpi"),D(50000.0))])]),c.list(&[D(84.0),c.obj(&[(S("model"),S("Mini (LM20)")),
(S("wireless"),B(true)),
(S("pollingRates"),c.load("m_lamzu_index",super::m_lamzu_index::init,"RATES_8K")?),
(S("maxDpi"),D(50000.0))])]),c.list(&[D(86.0),c.obj(&[(S("model"),S("Orcus V2 (LM20)")),
(S("wireless"),B(false)),
(S("pollingRates"),c.load("m_lamzu_index",super::m_lamzu_index::init,"RATES_8K")?),
(S("maxDpi"),D(50000.0))])]),c.list(&[D(88.0),c.obj(&[(S("model"),S("LX11 (LM20)")),
(S("wireless"),B(false)),
(S("pollingRates"),c.load("m_lamzu_index",super::m_lamzu_index::init,"RATES_8K")?),
(S("maxDpi"),D(50000.0))])]),c.list(&[D(90.0),c.obj(&[(S("model"),S("Inca V2 (LM20)")),
(S("wireless"),B(false)),
(S("pollingRates"),c.load("m_lamzu_index",super::m_lamzu_index::init,"RATES_8K")?),
(S("maxDpi"),D(50000.0))])])])])?);
c.define("m_lamzu_index","LAMZU_POLLING_RATES",c.list(&[c.list(&[D(8.0),D(125.0)]),c.list(&[D(4.0),D(250.0)]),c.list(&[D(2.0),D(500.0)]),c.list(&[D(1.0),D(1000.0)]),c.list(&[D(16.0),D(1000.0)]),c.list(&[D(32.0),D(2000.0)]),c.list(&[D(64.0),D(4000.0)]),c.list(&[D(128.0),D(8000.0)])]));
Ok(U)
}
// lamzuProduct @ 229
fn v_lamzuProduct_1(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_vendorId_2=Cell::new(U);
let v_productId_3=Cell::new(U);
store(&v_vendorId_2,arg(args,0));
store(&v_productId_3,arg(args,1));
{

if c.truth(B(c.eq(v_vendorId_2.get(),c.load("m_lamzu_index",super::m_lamzu_index::init,"LAMZU_INCA_VENDOR_ID")?))){return Ok(c.method(c.load("m_lamzu_index",super::m_lamzu_index::init,"LAMZU_INCA_PRODUCTS")?,S("get"),&[v_productId_3.get()])?);}
if c.truth(B(c.eq(v_vendorId_2.get(),c.load("m_lamzu_index",super::m_lamzu_index::init,"LAMZU_VENDOR_ID")?))){return Ok(c.method(c.load("m_lamzu_index",super::m_lamzu_index::init,"LAMZU_PRODUCTS")?,S("get"),&[v_productId_3.get()])?);}
return Ok(U);
}
Ok(U)
}
// callback @ 42
fn v_callback_4(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v___5=Cell::new(U);
let v_index_6=Cell::new(U);
store(&v___5,arg(args,0));
store(&v_index_6,arg(args,1));
Ok(D(c.num(c.add(v_index_6.get(),D(1.0)))*c.num(D(60.0))))
}
