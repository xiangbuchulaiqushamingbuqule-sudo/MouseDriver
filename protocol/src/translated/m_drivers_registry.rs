// Native Rust port of @openmouse/protocol 0.92.0. AGPL-3.0-or-later. See tools/translate.mjs.
// drivers/registry.js
use crate::*;
pub(super) fn init(c:&Ctx)->R{
let this=U;
c.define("m_drivers_registry","driverFor",c.func(v_driverFor_1,false,None,&[]));
c.define("m_drivers_registry","createSupportedClient",c.func(v_createSupportedClient_5,false,None,&[]));
c.define("m_drivers_registry","clientSupportScore",c.func(v_clientSupportScore_8,false,None,&[]));
c.define("m_drivers_registry","deviceBrand",c.func(v_deviceBrand_11,false,None,&[]));
c.define("m_drivers_registry","DEVICE_DRIVERS",c.list(&[c.obj(&[(S("brand"),S("Pwnage")),
(S("supports"),c.func(v_callback_14,false,Some(this),&[])),
(S("create"),c.func(v_callback_16,false,Some(this),&[])),
(S("score"),c.func(v_callback_18,false,Some(this),&[]))]),c.obj(&[(S("brand"),S("AULA")),
(S("supports"),c.func(v_callback_19,false,Some(this),&[])),
(S("create"),c.func(v_callback_21,false,Some(this),&[])),
(S("score"),c.func(v_callback_23,false,Some(this),&[]))]),c.obj(&[(S("brand"),S("SinoWealth")),
(S("supports"),c.func(v_callback_24,false,Some(this),&[])),
(S("create"),c.func(v_callback_26,false,Some(this),&[])),
(S("score"),c.func(v_callback_28,false,Some(this),&[]))]),c.obj(&[(S("brand"),S("Redgear")),
(S("supports"),c.func(v_callback_29,false,Some(this),&[])),
(S("create"),c.func(v_callback_31,false,Some(this),&[])),
(S("score"),c.func(v_callback_33,false,Some(this),&[]))]),c.obj(&[(S("brand"),S("IPI")),
(S("supports"),c.func(v_callback_34,false,Some(this),&[])),
(S("create"),c.func(v_callback_36,false,Some(this),&[])),
(S("score"),c.func(v_callback_38,false,Some(this),&[]))]),c.obj(&[(S("brand"),S("ASUS")),
(S("supports"),c.func(v_callback_39,false,Some(this),&[])),
(S("create"),c.func(v_callback_41,false,Some(this),&[])),
(S("score"),c.func(v_callback_43,false,Some(this),&[]))]),c.obj(&[(S("brand"),S("Dareu")),
(S("supports"),c.func(v_callback_44,false,Some(this),&[])),
(S("create"),c.func(v_callback_46,false,Some(this),&[])),
(S("score"),c.func(v_callback_48,false,Some(this),&[]))]),c.obj(&[(S("brand"),S("Redragon")),
(S("supports"),c.func(v_callback_49,false,Some(this),&[])),
(S("create"),c.func(v_callback_51,false,Some(this),&[])),
(S("score"),c.func(v_callback_53,false,Some(this),&[]))]),c.obj(&[(S("brand"),S("UtechSmart")),
(S("supports"),c.func(v_callback_54,false,Some(this),&[])),
(S("create"),c.func(v_callback_56,false,Some(this),&[])),
(S("score"),c.func(v_callback_58,false,Some(this),&[]))]),c.obj(&[(S("brand"),S("Redragon")),
(S("supports"),c.func(v_callback_59,false,Some(this),&[])),
(S("create"),c.func(v_callback_61,false,Some(this),&[])),
(S("score"),c.func(v_callback_63,false,Some(this),&[]))]),c.obj(&[(S("brand"),S("Redragon")),
(S("supports"),c.func(v_callback_64,false,Some(this),&[])),
(S("create"),c.func(v_callback_66,false,Some(this),&[])),
(S("score"),c.func(v_callback_68,false,Some(this),&[]))]),c.obj(&[(S("brand"),S("Fater")),
(S("supports"),c.func(v_callback_70,false,Some(this),&[])),
(S("create"),c.func(v_callback_72,false,Some(this),&[])),
(S("score"),c.func(v_callback_74,false,Some(this),&[]))]),c.obj(&[(S("brand"),S("Motospeed")),
(S("supports"),c.func(v_callback_75,false,Some(this),&[])),
(S("create"),c.func(v_callback_77,false,Some(this),&[])),
(S("score"),c.func(v_callback_79,false,Some(this),&[]))]),c.obj(&[(S("brand"),S("Zaunkoenig")),
(S("supports"),c.func(v_callback_80,false,Some(this),&[])),
(S("create"),c.func(v_callback_82,false,Some(this),&[])),
(S("score"),c.func(v_callback_84,false,Some(this),&[]))]),c.obj(&[(S("brand"),S("Corsair")),
(S("supports"),c.func(v_callback_85,false,Some(this),&[])),
(S("create"),c.func(v_callback_87,false,Some(this),&[])),
(S("score"),c.func(v_callback_89,false,Some(this),&[]))]),c.obj(&[(S("brand"),S("Corsair")),
(S("supports"),c.func(v_callback_90,false,Some(this),&[])),
(S("create"),c.func(v_callback_92,false,Some(this),&[])),
(S("score"),c.func(v_callback_94,false,Some(this),&[]))]),c.obj(&[(S("brand"),S("Finalmouse")),
(S("supports"),c.func(v_callback_95,false,Some(this),&[])),
(S("create"),c.func(v_callback_97,false,Some(this),&[])),
(S("score"),c.func(v_callback_99,false,Some(this),&[]))]),c.obj(&[(S("brand"),S("Endgame Gear")),
(S("supports"),c.func(v_callback_100,false,Some(this),&[])),
(S("create"),c.func(v_callback_102,false,Some(this),&[])),
(S("score"),c.func(v_callback_104,false,Some(this),&[]))]),c.obj(&[(S("brand"),S("Endgame Gear")),
(S("supports"),c.func(v_callback_105,false,Some(this),&[])),
(S("create"),c.func(v_callback_107,false,Some(this),&[])),
(S("score"),c.func(v_callback_109,false,Some(this),&[]))]),c.obj(&[(S("brand"),S("Endgame Gear")),
(S("supports"),c.load("m_drivers_endgame_egg_we_control",super::m_drivers_endgame_egg_we_control::init,"eggWeIsSupported")?),
(S("create"),c.load("m_drivers_endgame_egg_we_control",super::m_drivers_endgame_egg_we_control::init,"eggWeCreate")?),
(S("score"),c.load("m_drivers_endgame_egg_we_control",super::m_drivers_endgame_egg_we_control::init,"eggWeSupportScore")?)]),c.obj(&[(S("brand"),S("Pulsar")),
(S("supports"),c.func(v_callback_110,false,Some(this),&[])),
(S("create"),c.func(v_callback_112,false,Some(this),&[])),
(S("score"),c.func(v_callback_114,false,Some(this),&[]))]),c.obj(&[(S("brand"),S("Pulsar")),
(S("supports"),c.func(v_callback_115,false,Some(this),&[])),
(S("create"),c.func(v_callback_117,false,Some(this),&[])),
(S("score"),c.func(v_callback_119,false,Some(this),&[]))]),c.obj(&[(S("brand"),S("Pulsar")),
(S("supports"),c.func(v_callback_120,false,Some(this),&[])),
(S("create"),c.func(v_callback_122,false,Some(this),&[])),
(S("score"),c.func(v_callback_124,false,Some(this),&[]))]),c.obj(&[(S("brand"),S("GravaStar")),
(S("supports"),c.func(v_callback_125,false,Some(this),&[])),
(S("create"),c.func(v_callback_127,false,Some(this),&[])),
(S("score"),c.func(v_callback_129,false,Some(this),&[]))]),c.obj(&[(S("brand"),S("Fantech")),
(S("supports"),c.func(v_callback_130,false,Some(this),&[])),
(S("create"),c.func(v_callback_132,false,Some(this),&[])),
(S("score"),c.func(v_callback_134,false,Some(this),&[]))]),c.obj(&[(S("brand"),S("Pulsar")),
(S("supports"),c.func(v_callback_135,false,Some(this),&[])),
(S("create"),c.func(v_callback_137,false,Some(this),&[])),
(S("score"),c.func(v_callback_139,false,Some(this),&[]))]),c.obj(&[(S("brand"),S("Teevolution")),
(S("supports"),c.func(v_callback_140,false,Some(this),&[])),
(S("create"),c.func(v_callback_142,false,Some(this),&[])),
(S("score"),c.func(v_callback_144,false,Some(this),&[]))]),c.obj(&[(S("brand"),S("VGN")),
(S("supports"),c.func(v_callback_145,false,Some(this),&[])),
(S("create"),c.func(v_callback_147,false,Some(this),&[])),
(S("score"),c.func(v_callback_149,false,Some(this),&[]))]),c.obj(&[(S("brand"),S("VAXEE")),
(S("supports"),c.func(v_callback_150,false,Some(this),&[])),
(S("create"),c.func(v_callback_152,false,Some(this),&[])),
(S("score"),c.func(v_callback_154,false,Some(this),&[]))]),c.obj(&[(S("brand"),S("Kmart")),
(S("supports"),c.func(v_callback_155,false,Some(this),&[])),
(S("create"),c.func(v_callback_157,false,Some(this),&[])),
(S("score"),c.func(v_callback_159,false,Some(this),&[]))]),c.obj(&[(S("brand"),S("8BitDo")),
(S("supports"),c.func(v_callback_160,false,Some(this),&[])),
(S("create"),c.func(v_callback_162,false,Some(this),&[])),
(S("score"),c.func(v_callback_164,false,Some(this),&[]))]),c.obj(&[(S("brand"),S("Logitech")),
(S("supports"),c.func(v_callback_165,false,Some(this),&[])),
(S("create"),c.func(v_callback_167,false,Some(this),&[])),
(S("score"),c.func(v_callback_169,false,Some(this),&[]))]),c.obj(&[(S("brand"),S("WLMouse")),
(S("supports"),c.func(v_callback_171,false,Some(this),&[])),
(S("create"),c.func(v_callback_173,false,Some(this),&[])),
(S("score"),c.func(v_callback_175,false,Some(this),&[]))]),c.obj(&[(S("brand"),S("WLMouse")),
(S("supports"),c.func(v_callback_176,false,Some(this),&[])),
(S("create"),c.func(v_callback_178,false,Some(this),&[])),
(S("score"),c.func(v_callback_180,false,Some(this),&[]))]),c.obj(&[(S("brand"),S("Lamzu")),
(S("supports"),c.func(v_callback_181,false,Some(this),&[])),
(S("create"),c.func(v_callback_183,false,Some(this),&[])),
(S("score"),c.func(v_callback_185,false,Some(this),&[]))]),c.obj(&[(S("brand"),S("Noir Gear")),
(S("supports"),c.func(v_callback_186,false,Some(this),&[])),
(S("create"),c.func(v_callback_188,false,Some(this),&[])),
(S("score"),c.func(v_callback_190,false,Some(this),&[]))]),c.obj(&[(S("brand"),S("Lamzu")),
(S("supports"),c.func(v_callback_191,false,Some(this),&[])),
(S("create"),c.func(v_callback_193,false,Some(this),&[])),
(S("score"),c.func(v_callback_195,false,Some(this),&[]))]),c.obj(&[(S("brand"),S("Attack Shark")),
(S("supports"),c.func(v_callback_196,false,Some(this),&[])),
(S("create"),c.func(v_callback_198,false,Some(this),&[])),
(S("score"),c.func(v_callback_200,false,Some(this),&[]))]),c.obj(&[(S("brand"),S("Scyrox")),
(S("supports"),c.func(v_callback_202,false,Some(this),&[])),
(S("create"),c.func(v_callback_204,false,Some(this),&[])),
(S("score"),c.func(v_callback_206,false,Some(this),&[]))]),c.obj(&[(S("brand"),S("Zaopin")),
(S("supports"),c.func(v_callback_207,false,Some(this),&[])),
(S("create"),c.func(v_callback_209,false,Some(this),&[])),
(S("score"),c.func(v_callback_211,false,Some(this),&[]))]),c.obj(&[(S("brand"),S("Redragon")),
(S("supports"),c.func(v_callback_212,false,Some(this),&[])),
(S("create"),c.func(v_callback_214,false,Some(this),&[])),
(S("score"),c.func(v_callback_216,false,Some(this),&[]))]),c.obj(&[(S("brand"),S("moddoMOUSE")),
(S("supports"),c.func(v_callback_217,false,Some(this),&[])),
(S("create"),c.func(v_callback_219,false,Some(this),&[])),
(S("score"),c.func(v_callback_221,false,Some(this),&[]))]),c.obj(&[(S("brand"),S("Ninjutso")),
(S("supports"),c.func(v_callback_222,false,Some(this),&[])),
(S("create"),c.func(v_callback_224,false,Some(this),&[])),
(S("score"),c.func(v_callback_226,false,Some(this),&[]))]),c.obj(&[(S("brand"),S("Orbital")),
(S("supports"),c.func(v_callback_227,false,Some(this),&[])),
(S("create"),c.func(v_callback_229,false,Some(this),&[])),
(S("score"),c.func(v_callback_231,false,Some(this),&[]))]),c.obj(&[(S("brand"),S("Darmoshark")),
(S("supports"),c.func(v_callback_232,false,Some(this),&[])),
(S("create"),c.func(v_callback_234,false,Some(this),&[])),
(S("score"),c.func(v_callback_236,false,Some(this),&[]))]),c.obj(&[(S("brand"),S("RAWM")),
(S("supports"),c.func(v_callback_237,false,Some(this),&[])),
(S("create"),c.func(v_callback_239,false,Some(this),&[])),
(S("score"),c.func(v_callback_241,false,Some(this),&[]))]),c.obj(&[(S("brand"),S("Razer")),
(S("supports"),c.func(v_callback_242,false,Some(this),&[])),
(S("create"),c.func(v_callback_244,false,Some(this),&[])),
(S("score"),c.func(v_callback_246,false,Some(this),&[]))]),c.obj(&[(S("brand"),S("Razer")),
(S("supports"),c.func(v_callback_247,false,Some(this),&[])),
(S("create"),c.func(v_callback_249,false,Some(this),&[])),
(S("score"),c.func(v_callback_251,false,Some(this),&[]))]),c.obj(&[(S("brand"),S("Razer")),
(S("supports"),c.func(v_callback_252,false,Some(this),&[])),
(S("create"),c.func(v_callback_254,false,Some(this),&[])),
(S("score"),c.func(v_callback_256,false,Some(this),&[]))]),c.obj(&[(S("brand"),S("Razer")),
(S("supports"),c.func(v_callback_257,false,Some(this),&[])),
(S("create"),c.func(v_callback_259,false,Some(this),&[])),
(S("score"),c.func(v_callback_261,false,Some(this),&[]))]),c.obj(&[(S("brand"),S("ATK")),
(S("supports"),c.func(v_callback_262,false,Some(this),&[])),
(S("create"),c.func(v_callback_264,false,Some(this),&[])),
(S("score"),c.func(v_callback_266,false,Some(this),&[]))]),c.obj(&[(S("brand"),S("ATK")),
(S("supports"),c.func(v_callback_267,false,Some(this),&[])),
(S("create"),c.func(v_callback_269,false,Some(this),&[])),
(S("score"),c.func(v_callback_271,false,Some(this),&[]))]),c.obj(&[(S("brand"),S("Delux")),
(S("supports"),c.func(v_callback_272,false,Some(this),&[])),
(S("create"),c.func(v_callback_274,false,Some(this),&[])),
(S("score"),c.func(v_callback_276,false,Some(this),&[]))]),c.obj(&[(S("brand"),S("VortexSeries")),
(S("supports"),c.func(v_callback_277,false,Some(this),&[])),
(S("create"),c.func(v_callback_279,false,Some(this),&[])),
(S("score"),c.func(v_callback_281,false,Some(this),&[]))]),c.obj(&[(S("brand"),S("Razer")),
(S("supports"),c.func(v_callback_282,false,Some(this),&[])),
(S("create"),c.func(v_callback_284,false,Some(this),&[])),
(S("score"),c.func(v_callback_286,false,Some(this),&[]))]),c.obj(&[(S("brand"),S("Keychron")),
(S("supports"),c.func(v_callback_287,false,Some(this),&[])),
(S("create"),c.func(v_callback_289,false,Some(this),&[])),
(S("score"),c.func(v_callback_291,false,Some(this),&[]))]),c.obj(&[(S("brand"),S("Keychron")),
(S("supports"),c.func(v_callback_292,false,Some(this),&[])),
(S("create"),c.func(v_callback_294,false,Some(this),&[])),
(S("score"),c.func(v_callback_296,false,Some(this),&[]))]),c.obj(&[(S("brand"),S("Keychron")),
(S("supports"),c.func(v_callback_297,false,Some(this),&[])),
(S("create"),c.func(v_callback_299,false,Some(this),&[])),
(S("score"),c.func(v_callback_301,false,Some(this),&[]))]),c.obj(&[(S("brand"),S("Keychron")),
(S("supports"),c.func(v_callback_302,false,Some(this),&[])),
(S("create"),c.func(v_callback_304,false,Some(this),&[])),
(S("score"),c.func(v_callback_306,false,Some(this),&[]))]),c.obj(&[(S("brand"),S("Keychron")),
(S("supports"),c.func(v_callback_307,false,Some(this),&[])),
(S("create"),c.func(v_callback_309,false,Some(this),&[])),
(S("score"),c.func(v_callback_311,false,Some(this),&[]))]),c.obj(&[(S("brand"),S("Lingbao")),
(S("supports"),c.func(v_callback_312,false,Some(this),&[])),
(S("create"),c.func(v_callback_314,false,Some(this),&[])),
(S("score"),c.func(v_callback_316,false,Some(this),&[]))]),c.obj(&[(S("brand"),S("XINMENG")),
(S("supports"),c.func(v_callback_317,false,Some(this),&[])),
(S("create"),c.func(v_callback_319,false,Some(this),&[])),
(S("score"),c.func(v_callback_321,false,Some(this),&[]))]),c.obj(&[(S("brand"),S("Angry Miao")),
(S("supports"),c.func(v_callback_322,false,Some(this),&[])),
(S("create"),c.func(v_callback_324,false,Some(this),&[])),
(S("score"),c.func(v_callback_326,false,Some(this),&[]))]),c.obj(&[(S("brand"),S("Angry Miao")),
(S("supports"),c.func(v_callback_327,false,Some(this),&[])),
(S("create"),c.func(v_callback_329,false,Some(this),&[])),
(S("score"),c.func(v_callback_331,false,Some(this),&[]))]),c.obj(&[(S("brand"),S("Angry Miao")),
(S("supports"),c.func(v_callback_332,false,Some(this),&[])),
(S("create"),c.func(v_callback_334,false,Some(this),&[])),
(S("score"),c.func(v_callback_336,false,Some(this),&[]))]),c.obj(&[(S("brand"),S("Fantech")),
(S("supports"),c.func(v_callback_337,false,Some(this),&[])),
(S("create"),c.func(v_callback_339,false,Some(this),&[])),
(S("score"),c.func(v_callback_341,false,Some(this),&[]))]),c.obj(&[(S("brand"),S("Wooting")),
(S("supports"),c.func(v_callback_342,false,Some(this),&[])),
(S("create"),c.func(v_callback_344,false,Some(this),&[])),
(S("score"),c.func(v_callback_346,false,Some(this),&[]))]),c.obj(&[(S("brand"),S("WALLHACK")),
(S("supports"),c.func(v_callback_347,false,Some(this),&[])),
(S("create"),c.func(v_callback_349,false,Some(this),&[])),
(S("score"),c.func(v_callback_351,false,Some(this),&[]))]),c.obj(&[(S("brand"),S("WALLHACK")),
(S("supports"),c.func(v_callback_352,false,Some(this),&[])),
(S("create"),c.func(v_callback_354,false,Some(this),&[])),
(S("score"),c.func(v_callback_356,false,Some(this),&[]))]),c.obj(&[(S("brand"),S("G-Wolves")),
(S("supports"),c.func(v_callback_357,false,Some(this),&[])),
(S("create"),c.func(v_callback_359,false,Some(this),&[])),
(S("score"),c.func(v_callback_361,false,Some(this),&[]))]),c.obj(&[(S("brand"),S("G-Wolves")),
(S("supports"),c.func(v_callback_362,false,Some(this),&[])),
(S("create"),c.func(v_callback_364,false,Some(this),&[])),
(S("score"),c.func(v_callback_366,false,Some(this),&[]))]),c.obj(&[(S("brand"),S("G-Wolves")),
(S("supports"),c.func(v_callback_367,false,Some(this),&[])),
(S("create"),c.func(v_callback_369,false,Some(this),&[])),
(S("score"),c.func(v_callback_371,false,Some(this),&[]))]),c.obj(&[(S("brand"),S("SteelSeries")),
(S("supports"),c.func(v_callback_372,false,Some(this),&[])),
(S("create"),c.func(v_callback_374,false,Some(this),&[])),
(S("score"),c.func(v_callback_376,false,Some(this),&[]))]),c.obj(&[(S("brand"),S("SteelSeries")),
(S("supports"),c.func(v_callback_377,false,Some(this),&[])),
(S("create"),c.func(v_callback_379,false,Some(this),&[])),
(S("score"),c.func(v_callback_381,false,Some(this),&[]))]),c.obj(&[(S("brand"),S("SteelSeries")),
(S("supports"),c.func(v_callback_382,false,Some(this),&[])),
(S("create"),c.func(v_callback_384,false,Some(this),&[])),
(S("score"),c.func(v_callback_386,false,Some(this),&[]))]),c.obj(&[(S("brand"),S("SteelSeries")),
(S("supports"),c.func(v_callback_387,false,Some(this),&[])),
(S("create"),c.func(v_callback_389,false,Some(this),&[])),
(S("score"),c.func(v_callback_391,false,Some(this),&[]))]),c.obj(&[(S("brand"),S("SteelSeries")),
(S("supports"),c.func(v_callback_392,false,Some(this),&[])),
(S("create"),c.func(v_callback_394,false,Some(this),&[])),
(S("score"),c.func(v_callback_396,false,Some(this),&[]))]),c.obj(&[(S("brand"),S("SteelSeries")),
(S("supports"),c.func(v_callback_397,false,Some(this),&[])),
(S("create"),c.func(v_callback_399,false,Some(this),&[])),
(S("score"),c.func(v_callback_401,false,Some(this),&[]))]),c.obj(&[(S("brand"),S("SteelSeries")),
(S("supports"),c.func(v_callback_402,false,Some(this),&[])),
(S("create"),c.func(v_callback_404,false,Some(this),&[])),
(S("score"),c.func(v_callback_406,false,Some(this),&[]))]),c.obj(&[(S("brand"),S("SteelSeries")),
(S("supports"),c.func(v_callback_407,false,Some(this),&[])),
(S("create"),c.func(v_callback_409,false,Some(this),&[])),
(S("score"),c.func(v_callback_411,false,Some(this),&[]))]),c.obj(&[(S("brand"),S("SteelSeries")),
(S("supports"),c.func(v_callback_412,false,Some(this),&[])),
(S("create"),c.func(v_callback_414,false,Some(this),&[])),
(S("score"),c.func(v_callback_416,false,Some(this),&[]))]),c.obj(&[(S("brand"),S("SteelSeries")),
(S("supports"),c.func(v_callback_417,false,Some(this),&[])),
(S("create"),c.func(v_callback_419,false,Some(this),&[])),
(S("score"),c.func(v_callback_421,false,Some(this),&[]))]),c.obj(&[(S("brand"),S("SteelSeries")),
(S("supports"),c.func(v_callback_422,false,Some(this),&[])),
(S("create"),c.func(v_callback_424,false,Some(this),&[])),
(S("score"),c.func(v_callback_426,false,Some(this),&[]))]),c.obj(&[(S("brand"),S("SteelSeries")),
(S("supports"),c.func(v_callback_427,false,Some(this),&[])),
(S("create"),c.func(v_callback_429,false,Some(this),&[])),
(S("score"),c.func(v_callback_431,false,Some(this),&[]))]),c.obj(&[(S("brand"),S("SteelSeries")),
(S("supports"),c.func(v_callback_432,false,Some(this),&[])),
(S("create"),c.func(v_callback_434,false,Some(this),&[])),
(S("score"),c.func(v_callback_436,false,Some(this),&[]))]),c.obj(&[(S("brand"),S("SteelSeries")),
(S("supports"),c.func(v_callback_437,false,Some(this),&[])),
(S("create"),c.func(v_callback_439,false,Some(this),&[])),
(S("score"),c.func(v_callback_441,false,Some(this),&[]))]),c.obj(&[(S("brand"),S("SteelSeries")),
(S("supports"),c.func(v_callback_442,false,Some(this),&[])),
(S("create"),c.func(v_callback_444,false,Some(this),&[])),
(S("score"),c.func(v_callback_446,false,Some(this),&[]))]),c.obj(&[(S("brand"),S("SteelSeries")),
(S("supports"),c.func(v_callback_447,false,Some(this),&[])),
(S("create"),c.func(v_callback_449,false,Some(this),&[])),
(S("score"),c.func(v_callback_451,false,Some(this),&[]))]),c.obj(&[(S("brand"),S("SteelSeries")),
(S("supports"),c.func(v_callback_452,false,Some(this),&[])),
(S("create"),c.func(v_callback_454,false,Some(this),&[])),
(S("score"),c.func(v_callback_456,false,Some(this),&[]))]),c.obj(&[(S("brand"),S("SteelSeries")),
(S("supports"),c.func(v_callback_457,false,Some(this),&[])),
(S("create"),c.func(v_callback_459,false,Some(this),&[])),
(S("score"),c.func(v_callback_461,false,Some(this),&[]))]),c.obj(&[(S("brand"),S("SteelSeries")),
(S("supports"),c.func(v_callback_462,false,Some(this),&[])),
(S("create"),c.func(v_callback_464,false,Some(this),&[])),
(S("score"),c.func(v_callback_466,false,Some(this),&[]))]),c.obj(&[(S("brand"),S("SteelSeries")),
(S("supports"),c.func(v_callback_467,false,Some(this),&[])),
(S("create"),c.func(v_callback_469,false,Some(this),&[])),
(S("score"),c.func(v_callback_471,false,Some(this),&[]))]),c.obj(&[(S("brand"),S("SteelSeries")),
(S("supports"),c.func(v_callback_472,false,Some(this),&[])),
(S("create"),c.func(v_callback_474,false,Some(this),&[])),
(S("score"),c.func(v_callback_476,false,Some(this),&[]))]),c.obj(&[(S("brand"),S("SteelSeries")),
(S("supports"),c.func(v_callback_477,false,Some(this),&[])),
(S("create"),c.func(v_callback_479,false,Some(this),&[])),
(S("score"),c.func(v_callback_481,false,Some(this),&[]))]),c.obj(&[(S("brand"),S("SteelSeries")),
(S("supports"),c.func(v_callback_482,false,Some(this),&[])),
(S("create"),c.func(v_callback_484,false,Some(this),&[])),
(S("score"),c.func(v_callback_486,false,Some(this),&[]))]),c.obj(&[(S("brand"),S("SteelSeries")),
(S("supports"),c.func(v_callback_487,false,Some(this),&[])),
(S("create"),c.func(v_callback_489,false,Some(this),&[])),
(S("score"),c.func(v_callback_491,false,Some(this),&[]))]),c.obj(&[(S("brand"),S("Glorious")),
(S("supports"),c.func(v_callback_492,false,Some(this),&[])),
(S("create"),c.func(v_callback_494,false,Some(this),&[])),
(S("score"),c.func(v_callback_496,false,Some(this),&[]))]),c.obj(&[(S("brand"),S("Glorious")),
(S("supports"),c.func(v_callback_497,false,Some(this),&[])),
(S("create"),c.func(v_callback_499,false,Some(this),&[])),
(S("score"),c.func(v_callback_501,false,Some(this),&[]))]),c.obj(&[(S("brand"),S("Glorious")),
(S("supports"),c.func(v_callback_502,false,Some(this),&[])),
(S("create"),c.func(v_callback_504,false,Some(this),&[])),
(S("score"),c.func(v_callback_506,false,Some(this),&[]))]),c.obj(&[(S("brand"),S("Glorious")),
(S("supports"),c.func(v_callback_507,false,Some(this),&[])),
(S("create"),c.func(v_callback_509,false,Some(this),&[])),
(S("score"),c.func(v_callback_511,false,Some(this),&[]))]),c.obj(&[(S("brand"),S("Glorious")),
(S("supports"),c.func(v_callback_512,false,Some(this),&[])),
(S("create"),c.func(v_callback_514,false,Some(this),&[])),
(S("score"),c.func(v_callback_516,false,Some(this),&[]))]),c.obj(&[(S("brand"),S("MCHOSE")),
(S("supports"),c.func(v_callback_517,false,Some(this),&[])),
(S("create"),c.func(v_callback_519,false,Some(this),&[])),
(S("score"),c.func(v_callback_521,false,Some(this),&[]))]),c.obj(&[(S("brand"),S("MCHOSE")),
(S("supports"),c.func(v_callback_522,false,Some(this),&[])),
(S("create"),c.func(v_callback_524,false,Some(this),&[])),
(S("score"),c.func(v_callback_526,false,Some(this),&[]))]),c.obj(&[(S("brand"),S("MCHOSE")),
(S("supports"),c.func(v_callback_527,false,Some(this),&[])),
(S("create"),c.func(v_callback_529,false,Some(this),&[])),
(S("score"),c.func(v_callback_531,false,Some(this),&[]))]),c.obj(&[(S("brand"),S("MCHOSE")),
(S("supports"),c.func(v_callback_532,false,Some(this),&[])),
(S("create"),c.func(v_callback_534,false,Some(this),&[])),
(S("score"),c.func(v_callback_536,false,Some(this),&[]))]),c.obj(&[(S("brand"),S("K-snake")),
(S("supports"),c.func(v_callback_537,false,Some(this),&[])),
(S("create"),c.func(v_callback_539,false,Some(this),&[])),
(S("score"),c.func(v_callback_541,false,Some(this),&[]))]),c.obj(&[(S("brand"),S("AJAZZ")),
(S("supports"),c.func(v_callback_542,false,Some(this),&[])),
(S("create"),c.func(v_callback_544,false,Some(this),&[])),
(S("score"),c.func(v_callback_546,false,Some(this),&[]))]),c.obj(&[(S("brand"),S("AJAZZ")),
(S("supports"),c.func(v_callback_547,false,Some(this),&[])),
(S("create"),c.func(v_callback_549,false,Some(this),&[])),
(S("score"),c.func(v_callback_551,false,Some(this),&[]))]),c.obj(&[(S("brand"),S("AJAZZ")),
(S("supports"),c.func(v_callback_552,false,Some(this),&[])),
(S("create"),c.func(v_callback_554,false,Some(this),&[])),
(S("score"),c.func(v_callback_556,false,Some(this),&[]))]),c.obj(&[(S("brand"),S("Microsoft")),
(S("supports"),c.func(v_callback_557,false,Some(this),&[])),
(S("create"),c.func(v_callback_559,false,Some(this),&[])),
(S("score"),c.func(v_callback_561,false,Some(this),&[]))]),c.obj(&[(S("brand"),S("Incott")),
(S("supports"),c.func(v_callback_562,false,Some(this),&[])),
(S("create"),c.func(v_callback_564,false,Some(this),&[])),
(S("score"),c.func(v_callback_566,false,Some(this),&[]))]),c.obj(&[(S("brand"),S("HyperX")),
(S("supports"),c.func(v_callback_567,false,Some(this),&[])),
(S("create"),c.func(v_callback_569,false,Some(this),&[])),
(S("score"),c.func(v_callback_571,false,Some(this),&[]))]),c.obj(&[(S("brand"),S("HyperX")),
(S("supports"),c.func(v_callback_572,false,Some(this),&[])),
(S("create"),c.func(v_callback_574,false,Some(this),&[])),
(S("score"),c.func(v_callback_576,false,Some(this),&[]))]),c.obj(&[(S("brand"),S("Ryunix")),
(S("supports"),c.func(v_callback_577,false,Some(this),&[])),
(S("create"),c.func(v_callback_579,false,Some(this),&[])),
(S("score"),c.func(v_callback_581,false,Some(this),&[]))]),c.obj(&[(S("brand"),S("Amkette")),
(S("supports"),c.func(v_callback_582,false,Some(this),&[])),
(S("create"),c.func(v_callback_584,false,Some(this),&[])),
(S("score"),c.func(v_callback_586,false,Some(this),&[]))]),c.obj(&[(S("brand"),S("Amkette")),
(S("supports"),c.func(v_callback_587,false,Some(this),&[])),
(S("create"),c.func(v_callback_589,false,Some(this),&[])),
(S("score"),c.func(v_callback_591,false,Some(this),&[]))]),c.obj(&[(S("brand"),S("Rapoo")),
(S("supports"),c.func(v_callback_592,false,Some(this),&[])),
(S("create"),c.func(v_callback_594,false,Some(this),&[])),
(S("score"),c.func(v_callback_596,false,Some(this),&[]))]),c.obj(&[(S("brand"),S("Rapoo")),
(S("supports"),c.func(v_callback_597,false,Some(this),&[])),
(S("create"),c.func(v_callback_599,false,Some(this),&[])),
(S("score"),c.func(v_callback_601,false,Some(this),&[]))]),c.obj(&[(S("brand"),S("Cooler Master")),
(S("supports"),c.func(v_callback_602,false,Some(this),&[])),
(S("create"),c.func(v_callback_604,false,Some(this),&[])),
(S("score"),c.func(v_callback_606,false,Some(this),&[]))]),c.obj(&[(S("brand"),S("Cooler Master")),
(S("supports"),c.func(v_callback_607,false,Some(this),&[])),
(S("create"),c.func(v_callback_609,false,Some(this),&[])),
(S("score"),c.func(v_callback_611,false,Some(this),&[]))]),c.obj(&[(S("brand"),S("AJAZZ")),
(S("supports"),c.func(v_callback_612,false,Some(this),&[])),
(S("create"),c.func(v_callback_614,false,Some(this),&[])),
(S("score"),c.func(v_callback_616,false,Some(this),&[]))]),c.obj(&[(S("brand"),S("Hitscan")),
(S("supports"),c.func(v_callback_617,false,Some(this),&[])),
(S("create"),c.func(v_callback_619,false,Some(this),&[])),
(S("score"),c.func(v_callback_621,false,Some(this),&[]))]),c.obj(&[(S("brand"),S("Hitscan")),
(S("supports"),c.func(v_callback_622,false,Some(this),&[])),
(S("create"),c.func(v_callback_624,false,Some(this),&[])),
(S("score"),c.func(v_callback_626,false,Some(this),&[]))]),c.obj(&[(S("brand"),S("ROCCAT")),
(S("supports"),c.func(v_callback_627,false,Some(this),&[])),
(S("create"),c.func(v_callback_629,false,Some(this),&[])),
(S("score"),c.func(v_callback_631,false,Some(this),&[]))]),c.obj(&[(S("brand"),S("ROCCAT")),
(S("supports"),c.func(v_callback_632,false,Some(this),&[])),
(S("create"),c.func(v_callback_634,false,Some(this),&[])),
(S("score"),c.func(v_callback_636,false,Some(this),&[]))]),c.obj(&[(S("brand"),S("Thermaltake")),
(S("supports"),c.func(v_callback_637,false,Some(this),&[])),
(S("create"),c.func(v_callback_639,false,Some(this),&[])),
(S("score"),c.func(v_callback_641,false,Some(this),&[]))]),c.obj(&[(S("brand"),S("Sades")),
(S("supports"),c.func(v_callback_643,false,Some(this),&[])),
(S("create"),c.func(v_callback_645,false,Some(this),&[])),
(S("score"),c.func(v_callback_647,false,Some(this),&[]))]),c.obj(&[(S("brand"),S("Xiaomi")),
(S("supports"),c.func(v_callback_648,false,Some(this),&[])),
(S("create"),c.func(v_callback_650,false,Some(this),&[])),
(S("score"),c.func(v_callback_652,false,Some(this),&[]))]),c.obj(&[(S("brand"),S("HUAWEI")),
(S("supports"),c.func(v_callback_653,false,Some(this),&[])),
(S("create"),c.func(v_callback_655,false,Some(this),&[])),
(S("score"),c.func(v_callback_657,false,Some(this),&[]))]),c.obj(&[(S("brand"),S("HECATE")),
(S("supports"),c.func(v_callback_658,false,Some(this),&[])),
(S("create"),c.func(v_callback_660,false,Some(this),&[])),
(S("score"),c.func(v_callback_662,false,Some(this),&[]))]),c.obj(&[(S("brand"),S("A4Tech")),
(S("supports"),c.func(v_callback_663,false,Some(this),&[])),
(S("create"),c.func(v_callback_665,false,Some(this),&[])),
(S("score"),c.func(v_callback_667,false,Some(this),&[]))]),c.obj(&[(S("brand"),S("Bloody")),
(S("supports"),c.func(v_callback_668,false,Some(this),&[])),
(S("create"),c.func(v_callback_670,false,Some(this),&[])),
(S("score"),c.func(v_callback_672,false,Some(this),&[]))])]));
c.define("m_drivers_registry","THERMALTAKE_CHANNEL_SCORE",c.obj(&[(S("config"),D(7.0)),
(S("short"),D(5.0)),
(S("none"),D(2.0))]));
Ok(U)
}
// callback @ 357
fn v_callback_3(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_device_2=caps[0];
let v_driver_4=Cell::new(U);
store(&v_driver_4,arg(args,0));
Ok(c.method(v_driver_4.get(),S("supports"),&[c.val(v_device_2)])?)
}
// driverFor @ 356
fn v_driverFor_1(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_2=c.slot(U);
c.assign(v_device_2,arg(args,0));
{

return Ok(c.method(c.load("m_drivers_registry",super::m_drivers_registry::init,"DEVICE_DRIVERS")?,S("find"),&[c.func(v_callback_3,false,Some(this),&[v_device_2])])?);
}
Ok(U)
}
// createSupportedClient @ 359
fn v_createSupportedClient_5(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_6=Cell::new(U);
store(&v_device_6,arg(args,0));
{

return Ok({let left='v_opt_7: {{let recv=c.call(c.load("m_drivers_registry",super::m_drivers_registry::init,"driverFor")?,U,&[v_device_6.get()])?;if recv.nil(){break 'v_opt_7 U;}c.method(recv,S("create"),&[v_device_6.get()])?}};if left.nil(){Null}else{left}});
}
Ok(U)
}
// clientSupportScore @ 362
fn v_clientSupportScore_8(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_9=Cell::new(U);
store(&v_device_9,arg(args,0));
{

return Ok({let left='v_opt_10: {{let recv=c.call(c.load("m_drivers_registry",super::m_drivers_registry::init,"driverFor")?,U,&[v_device_9.get()])?;if recv.nil(){break 'v_opt_10 U;}c.method(recv,S("score"),&[v_device_9.get()])?}};if left.nil(){D(0.0)}else{left}});
}
Ok(U)
}
// deviceBrand @ 365
fn v_deviceBrand_11(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_client_12=Cell::new(U);
store(&v_client_12,arg(args,0));
{

if c.truth(B(c.is_a(v_client_12.get(),c.load("m_drivers_bloody_hid",super::m_drivers_bloody_hid::init,"BloodyHidClient")?))){return Ok(S("Bloody"));}
if c.truth({let left={let left=B(c.is_a(v_client_12.get(),c.load("m_drivers_endgame_egg_op1_hid",super::m_drivers_endgame_egg_op1_hid::init,"EggOp1HidClient")?));if !c.truth(left){B(c.is_a(v_client_12.get(),c.load("m_drivers_endgame_egg_ot_hid",super::m_drivers_endgame_egg_ot_hid::init,"EggOtHidClient")?))}else{left}};if !c.truth(left){c.call(c.load("m_drivers_endgame_egg_we_control",super::m_drivers_endgame_egg_we_control::init,"isEggWeClient")?,U,&[v_client_12.get()])?}else{left}}){return Ok(S("Endgame Gear"));}
if c.truth(B(c.is_a(v_client_12.get(),c.load("m_drivers_lamzu_hid",super::m_drivers_lamzu_hid::init,"LamzuHidClient")?))){return Ok(c.method(v_client_12.get(),S("deviceBrand"),&[])?);}
if c.truth(B(c.is_a(v_client_12.get(),c.load("m_drivers_atk_hid",super::m_drivers_atk_hid::init,"AtkHidClient")?))){return Ok(c.method(v_client_12.get(),S("deviceBrand"),&[])?);}
if c.truth(B(c.is_a(v_client_12.get(),c.load("m_drivers_atk_bitmouse_hid",super::m_drivers_atk_bitmouse_hid::init,"AtkBitmouseHidClient")?))){return Ok(c.method(v_client_12.get(),S("deviceBrand"),&[])?);}
if c.truth(B(c.is_a(v_client_12.get(),c.load("m_drivers_delux_hid",super::m_drivers_delux_hid::init,"DeluxHidClient")?))){return Ok(c.method(v_client_12.get(),S("deviceBrand"),&[])?);}
if c.truth(B(c.is_a(v_client_12.get(),c.load("m_drivers_vortexseries_hid",super::m_drivers_vortexseries_hid::init,"VortexSeriesHidClient")?))){return Ok(c.method(v_client_12.get(),S("deviceBrand"),&[])?);}
if c.truth(B(c.is_a(v_client_12.get(),c.load("m_drivers_kmart_hid",super::m_drivers_kmart_hid::init,"KmartHidClient")?))){return Ok(c.method(v_client_12.get(),S("deviceBrand"),&[])?);}
if c.truth(B(c.is_a(v_client_12.get(),c.load("m_drivers_attackshark_hid",super::m_drivers_attackshark_hid::init,"AttackSharkHidClient")?))){return Ok(c.method(v_client_12.get(),S("deviceBrand"),&[])?);}
if c.truth(B(c.is_a(v_client_12.get(),c.load("m_drivers_amkette_xs_hid",super::m_drivers_amkette_xs_hid::init,"AmketteXsHidClient")?))){return Ok(c.method(v_client_12.get(),S("deviceBrand"),&[])?);}
if c.truth(B(c.is_a(v_client_12.get(),c.load("m_drivers_sinowealth_520_hid",super::m_drivers_sinowealth_520_hid::init,"Sinowealth520HidClient")?))){return Ok(c.method(v_client_12.get(),S("deviceBrand"),&[])?);}
if c.truth(B(c.is_a(v_client_12.get(),c.load("m_drivers_redragon_m719_pro_hid",super::m_drivers_redragon_m719_pro_hid::init,"RedragonM719ProHidClient")?))){return Ok(c.method(v_client_12.get(),S("deviceBrand"),&[])?);}
if c.truth({let left=B(c.is_a(v_client_12.get(),c.load("m_drivers_ksnake_hid",super::m_drivers_ksnake_hid::init,"KsnakeHidClient")?));if c.truth(left){c.call(c.load("m_ksnake_index",super::m_ksnake_index::init,"isNoirM2NexDevice")?,U,&[c.get(v_client_12.get(),S("device"))?])?}else{left}}){return Ok(S("Noir Gear"));}
if c.truth({let left=B(c.is_a(v_client_12.get(),c.load("m_drivers_ksnake_hid",super::m_drivers_ksnake_hid::init,"KsnakeHidClient")?));if c.truth(left){c.call(c.load("m_ksnake_index",super::m_ksnake_index::init,"isAjazzAj139V2McDevice")?,U,&[c.get(v_client_12.get(),S("device"))?])?}else{left}}){return Ok(S("AJAZZ"));}
return Ok({let left='v_opt_13: {c.get({let optional=c.call(c.load("m_drivers_registry",super::m_drivers_registry::init,"driverFor")?,U,&[c.get(v_client_12.get(),S("device"))?])?;if optional.nil(){break 'v_opt_13 U;}optional},S("brand"))?};if left.nil(){S("Unknown")}else{left}});
}
Ok(U)
}
// callback @ 136
fn v_callback_14(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_15=Cell::new(U);
store(&v_device_15,arg(args,0));
Ok(c.method(c.load("m_drivers_pwnage_hid",super::m_drivers_pwnage_hid::init,"PwnageHidClient")?,S("isSupported"),&[v_device_15.get()])?)
}
// callback @ 136
fn v_callback_16(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_17=Cell::new(U);
store(&v_device_17,arg(args,0));
Ok(c.new_(c.load("m_drivers_pwnage_hid",super::m_drivers_pwnage_hid::init,"PwnageHidClient")?,&[v_device_17.get()])?)
}
// callback @ 136
fn v_callback_18(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(D(9.0))
}
// callback @ 137
fn v_callback_19(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_20=Cell::new(U);
store(&v_device_20,arg(args,0));
Ok(c.method(c.load("m_drivers_aula_sc590_pro_hid",super::m_drivers_aula_sc590_pro_hid::init,"AulaSc590ProHidClient")?,S("isSupported"),&[v_device_20.get()])?)
}
// callback @ 137
fn v_callback_21(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_22=Cell::new(U);
store(&v_device_22,arg(args,0));
Ok(c.new_(c.load("m_drivers_aula_sc590_pro_hid",super::m_drivers_aula_sc590_pro_hid::init,"AulaSc590ProHidClient")?,&[v_device_22.get()])?)
}
// callback @ 137
fn v_callback_23(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(D(9.0))
}
// callback @ 141
fn v_callback_24(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_25=Cell::new(U);
store(&v_device_25,arg(args,0));
Ok(c.method(c.load("m_drivers_sinowealth_520_hid",super::m_drivers_sinowealth_520_hid::init,"Sinowealth520HidClient")?,S("isSupported"),&[v_device_25.get()])?)
}
// callback @ 141
fn v_callback_26(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_27=Cell::new(U);
store(&v_device_27,arg(args,0));
Ok(c.new_(c.load("m_drivers_sinowealth_520_hid",super::m_drivers_sinowealth_520_hid::init,"Sinowealth520HidClient")?,&[v_device_27.get()])?)
}
// callback @ 141
fn v_callback_28(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(D(9.0))
}
// callback @ 142
fn v_callback_29(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_30=Cell::new(U);
store(&v_device_30,arg(args,0));
Ok(c.method(c.load("m_drivers_redgear_hid",super::m_drivers_redgear_hid::init,"RedgearX13HidClient")?,S("isSupported"),&[v_device_30.get()])?)
}
// callback @ 142
fn v_callback_31(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_32=Cell::new(U);
store(&v_device_32,arg(args,0));
Ok(c.new_(c.load("m_drivers_redgear_hid",super::m_drivers_redgear_hid::init,"RedgearX13HidClient")?,&[v_device_32.get()])?)
}
// callback @ 142
fn v_callback_33(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(D(7.0))
}
// callback @ 143
fn v_callback_34(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_35=Cell::new(U);
store(&v_device_35,arg(args,0));
Ok(c.method(c.load("m_drivers_bytech_hid",super::m_drivers_bytech_hid::init,"BytechHidClient")?,S("isSupported"),&[v_device_35.get()])?)
}
// callback @ 143
fn v_callback_36(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_37=Cell::new(U);
store(&v_device_37,arg(args,0));
Ok(c.new_(c.load("m_drivers_bytech_hid",super::m_drivers_bytech_hid::init,"BytechHidClient")?,&[v_device_37.get()])?)
}
// callback @ 143
fn v_callback_38(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(D(9.0))
}
// callback @ 144
fn v_callback_39(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_40=Cell::new(U);
store(&v_device_40,arg(args,0));
Ok(c.method(c.load("m_drivers_asus_hid",super::m_drivers_asus_hid::init,"AsusHidClient")?,S("isSupported"),&[v_device_40.get()])?)
}
// callback @ 144
fn v_callback_41(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_42=Cell::new(U);
store(&v_device_42,arg(args,0));
Ok(c.new_(c.load("m_drivers_asus_hid",super::m_drivers_asus_hid::init,"AsusHidClient")?,&[v_device_42.get()])?)
}
// callback @ 144
fn v_callback_43(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(D(10.0))
}
// callback @ 145
fn v_callback_44(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_45=Cell::new(U);
store(&v_device_45,arg(args,0));
Ok(c.method(c.load("m_drivers_dareu_hid",super::m_drivers_dareu_hid::init,"DareuHidClient")?,S("isSupported"),&[v_device_45.get()])?)
}
// callback @ 145
fn v_callback_46(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_47=Cell::new(U);
store(&v_device_47,arg(args,0));
Ok(c.new_(c.load("m_drivers_dareu_hid",super::m_drivers_dareu_hid::init,"DareuHidClient")?,&[v_device_47.get()])?)
}
// callback @ 145
fn v_callback_48(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(D(9.0))
}
// callback @ 149
fn v_callback_49(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_50=Cell::new(U);
store(&v_device_50,arg(args,0));
Ok(c.method(c.load("m_drivers_redragon_hid",super::m_drivers_redragon_hid::init,"RedragonHidClient")?,S("isSupported"),&[v_device_50.get()])?)
}
// callback @ 149
fn v_callback_51(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_52=Cell::new(U);
store(&v_device_52,arg(args,0));
Ok(c.new_(c.load("m_drivers_redragon_hid",super::m_drivers_redragon_hid::init,"RedragonHidClient")?,&[v_device_52.get()])?)
}
// callback @ 149
fn v_callback_53(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(D(9.0))
}
// callback @ 151
fn v_callback_54(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_55=Cell::new(U);
store(&v_device_55,arg(args,0));
Ok(c.method(c.load("m_drivers_utechsmart_hid",super::m_drivers_utechsmart_hid::init,"UtechsmartVenusHidClient")?,S("isSupported"),&[v_device_55.get()])?)
}
// callback @ 151
fn v_callback_56(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_57=Cell::new(U);
store(&v_device_57,arg(args,0));
Ok(c.new_(c.load("m_drivers_utechsmart_hid",super::m_drivers_utechsmart_hid::init,"UtechsmartVenusHidClient")?,&[v_device_57.get()])?)
}
// callback @ 151
fn v_callback_58(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(D(9.0))
}
// callback @ 157
fn v_callback_59(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_60=Cell::new(U);
store(&v_device_60,arg(args,0));
Ok(c.method(c.load("m_drivers_redragon_m690_pro_hid",super::m_drivers_redragon_m690_pro_hid::init,"RedragonM690ProHidClient")?,S("isSupported"),&[v_device_60.get()])?)
}
// callback @ 157
fn v_callback_61(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_62=Cell::new(U);
store(&v_device_62,arg(args,0));
Ok(c.new_(c.load("m_drivers_redragon_m690_pro_hid",super::m_drivers_redragon_m690_pro_hid::init,"RedragonM690ProHidClient")?,&[v_device_62.get()])?)
}
// callback @ 157
fn v_callback_63(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(D(9.0))
}
// callback @ 160
fn v_callback_64(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_65=Cell::new(U);
store(&v_device_65,arg(args,0));
Ok(c.method(c.load("m_drivers_redragon_m719_pro_hid",super::m_drivers_redragon_m719_pro_hid::init,"RedragonM719ProHidClient")?,S("isSupported"),&[v_device_65.get()])?)
}
// callback @ 160
fn v_callback_66(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_67=Cell::new(U);
store(&v_device_67,arg(args,0));
Ok(c.new_(c.load("m_drivers_redragon_m719_pro_hid",super::m_drivers_redragon_m719_pro_hid::init,"RedragonM719ProHidClient")?,&[v_device_67.get()])?)
}
// callback @ 160
fn v_callback_68(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_69=Cell::new(U);
store(&v_device_69,arg(args,0));
Ok(c.method(c.load("m_drivers_redragon_m719_pro_hid",super::m_drivers_redragon_m719_pro_hid::init,"RedragonM719ProHidClient")?,S("supportScore"),&[v_device_69.get()])?)
}
// callback @ 163
fn v_callback_70(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_71=Cell::new(U);
store(&v_device_71,arg(args,0));
Ok(c.method(c.load("m_drivers_fater_hid",super::m_drivers_fater_hid::init,"FaterHidClient")?,S("isSupported"),&[v_device_71.get()])?)
}
// callback @ 163
fn v_callback_72(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_73=Cell::new(U);
store(&v_device_73,arg(args,0));
Ok(c.new_(c.load("m_drivers_fater_hid",super::m_drivers_fater_hid::init,"FaterHidClient")?,&[v_device_73.get()])?)
}
// callback @ 163
fn v_callback_74(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(D(7.0))
}
// callback @ 164
fn v_callback_75(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_76=Cell::new(U);
store(&v_device_76,arg(args,0));
Ok(c.method(c.load("m_drivers_motospeed_hid",super::m_drivers_motospeed_hid::init,"MotospeedHidClient")?,S("isSupported"),&[v_device_76.get()])?)
}
// callback @ 164
fn v_callback_77(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_78=Cell::new(U);
store(&v_device_78,arg(args,0));
Ok(c.new_(c.load("m_drivers_motospeed_hid",super::m_drivers_motospeed_hid::init,"MotospeedHidClient")?,&[v_device_78.get()])?)
}
// callback @ 164
fn v_callback_79(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(D(7.0))
}
// callback @ 165
fn v_callback_80(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_81=Cell::new(U);
store(&v_device_81,arg(args,0));
Ok(c.method(c.load("m_drivers_zaunkoenig_hid",super::m_drivers_zaunkoenig_hid::init,"ZaunkoenigHidClient")?,S("isSupported"),&[v_device_81.get()])?)
}
// callback @ 165
fn v_callback_82(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_83=Cell::new(U);
store(&v_device_83,arg(args,0));
Ok(c.new_(c.load("m_drivers_zaunkoenig_hid",super::m_drivers_zaunkoenig_hid::init,"ZaunkoenigHidClient")?,&[v_device_83.get()])?)
}
// callback @ 165
fn v_callback_84(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(D(10.0))
}
// callback @ 166
fn v_callback_85(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_86=Cell::new(U);
store(&v_device_86,arg(args,0));
Ok(c.method(c.load("m_drivers_corsair_hid",super::m_drivers_corsair_hid::init,"CorsairHidClient")?,S("isSupported"),&[v_device_86.get()])?)
}
// callback @ 166
fn v_callback_87(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_88=Cell::new(U);
store(&v_device_88,arg(args,0));
Ok(c.new_(c.load("m_drivers_corsair_hid",super::m_drivers_corsair_hid::init,"CorsairHidClient")?,&[v_device_88.get()])?)
}
// callback @ 166
fn v_callback_89(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(D(8.0))
}
// callback @ 167
fn v_callback_90(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_91=Cell::new(U);
store(&v_device_91,arg(args,0));
Ok(c.method(c.load("m_drivers_corsair_bragi_hid",super::m_drivers_corsair_bragi_hid::init,"CorsairBragiHidClient")?,S("isSupported"),&[v_device_91.get()])?)
}
// callback @ 167
fn v_callback_92(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_93=Cell::new(U);
store(&v_device_93,arg(args,0));
Ok(c.new_(c.load("m_drivers_corsair_bragi_hid",super::m_drivers_corsair_bragi_hid::init,"CorsairBragiHidClient")?,&[v_device_93.get()])?)
}
// callback @ 167
fn v_callback_94(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(D(8.0))
}
// callback @ 168
fn v_callback_95(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_96=Cell::new(U);
store(&v_device_96,arg(args,0));
Ok(c.method(c.load("m_drivers_finalmouse_hid",super::m_drivers_finalmouse_hid::init,"FinalmouseHidClient")?,S("isSupported"),&[v_device_96.get()])?)
}
// callback @ 168
fn v_callback_97(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_98=Cell::new(U);
store(&v_device_98,arg(args,0));
Ok(c.new_(c.load("m_drivers_finalmouse_hid",super::m_drivers_finalmouse_hid::init,"FinalmouseHidClient")?,&[v_device_98.get()])?)
}
// callback @ 168
fn v_callback_99(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(D(10.0))
}
// callback @ 171
fn v_callback_100(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_101=Cell::new(U);
store(&v_device_101,arg(args,0));
Ok(c.method(c.load("m_drivers_endgame_egg_op1_hid",super::m_drivers_endgame_egg_op1_hid::init,"EggOp1HidClient")?,S("isSupported"),&[v_device_101.get()])?)
}
// callback @ 171
fn v_callback_102(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_103=Cell::new(U);
store(&v_device_103,arg(args,0));
Ok(c.new_(c.load("m_drivers_endgame_egg_op1_hid",super::m_drivers_endgame_egg_op1_hid::init,"EggOp1HidClient")?,&[v_device_103.get()])?)
}
// callback @ 171
fn v_callback_104(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(D(100.0))
}
// callback @ 174
fn v_callback_105(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_106=Cell::new(U);
store(&v_device_106,arg(args,0));
Ok(c.method(c.load("m_drivers_endgame_egg_ot_hid",super::m_drivers_endgame_egg_ot_hid::init,"EggOtHidClient")?,S("isSupported"),&[v_device_106.get()])?)
}
// callback @ 174
fn v_callback_107(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_108=Cell::new(U);
store(&v_device_108,arg(args,0));
Ok(c.new_(c.load("m_drivers_endgame_egg_ot_hid",super::m_drivers_endgame_egg_ot_hid::init,"EggOtHidClient")?,&[v_device_108.get()])?)
}
// callback @ 174
fn v_callback_109(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(D(100.0))
}
// callback @ 176
fn v_callback_110(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_111=Cell::new(U);
store(&v_device_111,arg(args,0));
Ok(c.method(c.load("m_drivers_pulsar_pulsar_xs1_hid",super::m_drivers_pulsar_pulsar_xs1_hid::init,"PulsarXs1HidClient")?,S("isSupported"),&[v_device_111.get()])?)
}
// callback @ 176
fn v_callback_112(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_113=Cell::new(U);
store(&v_device_113,arg(args,0));
Ok(c.new_(c.load("m_drivers_pulsar_pulsar_xs1_hid",super::m_drivers_pulsar_pulsar_xs1_hid::init,"PulsarXs1HidClient")?,&[v_device_113.get()])?)
}
// callback @ 176
fn v_callback_114(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(D(8.0))
}
// callback @ 177
fn v_callback_115(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_116=Cell::new(U);
store(&v_device_116,arg(args,0));
Ok(c.method(c.load("m_drivers_pulsar_pulsar_pro_hid",super::m_drivers_pulsar_pulsar_pro_hid::init,"PulsarProHidClient")?,S("isSupported"),&[v_device_116.get()])?)
}
// callback @ 177
fn v_callback_117(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_118=Cell::new(U);
store(&v_device_118,arg(args,0));
Ok(c.new_(c.load("m_drivers_pulsar_pulsar_pro_hid",super::m_drivers_pulsar_pulsar_pro_hid::init,"PulsarProHidClient")?,&[v_device_118.get()])?)
}
// callback @ 177
fn v_callback_119(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(D(8.0))
}
// callback @ 178
fn v_callback_120(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_121=Cell::new(U);
store(&v_device_121,arg(args,0));
Ok(c.method(c.load("m_drivers_pulsar_pulsar_areson_hid",super::m_drivers_pulsar_pulsar_areson_hid::init,"PulsarAresonHidClient")?,S("isSupported"),&[v_device_121.get()])?)
}
// callback @ 178
fn v_callback_122(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_123=Cell::new(U);
store(&v_device_123,arg(args,0));
Ok(c.new_(c.load("m_drivers_pulsar_pulsar_areson_hid",super::m_drivers_pulsar_pulsar_areson_hid::init,"PulsarAresonHidClient")?,&[v_device_123.get()])?)
}
// callback @ 178
fn v_callback_124(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(D(8.0))
}
// callback @ 179
fn v_callback_125(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_126=Cell::new(U);
store(&v_device_126,arg(args,0));
Ok(c.method(c.load("m_drivers_gravastar_hid",super::m_drivers_gravastar_hid::init,"GravaStarHidClient")?,S("isSupported"),&[v_device_126.get()])?)
}
// callback @ 179
fn v_callback_127(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_128=Cell::new(U);
store(&v_device_128,arg(args,0));
Ok(c.new_(c.load("m_drivers_gravastar_hid",super::m_drivers_gravastar_hid::init,"GravaStarHidClient")?,&[v_device_128.get()])?)
}
// callback @ 179
fn v_callback_129(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(D(7.0))
}
// callback @ 180
fn v_callback_130(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_131=Cell::new(U);
store(&v_device_131,arg(args,0));
Ok(c.method(c.load("m_drivers_fantech_compx_hid",super::m_drivers_fantech_compx_hid::init,"FantechCompxHidClient")?,S("isSupported"),&[v_device_131.get()])?)
}
// callback @ 180
fn v_callback_132(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_133=Cell::new(U);
store(&v_device_133,arg(args,0));
Ok(c.new_(c.load("m_drivers_fantech_compx_hid",super::m_drivers_fantech_compx_hid::init,"FantechCompxHidClient")?,&[v_device_133.get()])?)
}
// callback @ 180
fn v_callback_134(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(D(7.0))
}
// callback @ 181
fn v_callback_135(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_136=Cell::new(U);
store(&v_device_136,arg(args,0));
Ok(c.method(c.load("m_drivers_pulsar_pulsar_hid",super::m_drivers_pulsar_pulsar_hid::init,"PulsarHidClient")?,S("isSupported"),&[v_device_136.get()])?)
}
// callback @ 181
fn v_callback_137(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_138=Cell::new(U);
store(&v_device_138,arg(args,0));
Ok(c.new_(c.load("m_drivers_pulsar_pulsar_hid",super::m_drivers_pulsar_pulsar_hid::init,"PulsarHidClient")?,&[v_device_138.get()])?)
}
// callback @ 181
fn v_callback_139(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(D(7.0))
}
// callback @ 182
fn v_callback_140(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_141=Cell::new(U);
store(&v_device_141,arg(args,0));
Ok(c.method(c.load("m_drivers_teevolution_hid",super::m_drivers_teevolution_hid::init,"TeevolutionHidClient")?,S("isSupported"),&[v_device_141.get()])?)
}
// callback @ 182
fn v_callback_142(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_143=Cell::new(U);
store(&v_device_143,arg(args,0));
Ok(c.new_(c.load("m_drivers_teevolution_hid",super::m_drivers_teevolution_hid::init,"TeevolutionHidClient")?,&[v_device_143.get()])?)
}
// callback @ 182
fn v_callback_144(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(D(7.0))
}
// callback @ 183
fn v_callback_145(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_146=Cell::new(U);
store(&v_device_146,arg(args,0));
Ok(c.method(c.load("m_drivers_vgn_hid",super::m_drivers_vgn_hid::init,"VgnF2HidClient")?,S("isSupported"),&[v_device_146.get()])?)
}
// callback @ 183
fn v_callback_147(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_148=Cell::new(U);
store(&v_device_148,arg(args,0));
Ok(c.new_(c.load("m_drivers_vgn_hid",super::m_drivers_vgn_hid::init,"VgnF2HidClient")?,&[v_device_148.get()])?)
}
// callback @ 183
fn v_callback_149(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(D(7.0))
}
// callback @ 184
fn v_callback_150(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_151=Cell::new(U);
store(&v_device_151,arg(args,0));
Ok(c.method(c.load("m_drivers_vaxee_hid",super::m_drivers_vaxee_hid::init,"VaxeeHidClient")?,S("isSupported"),&[v_device_151.get()])?)
}
// callback @ 184
fn v_callback_152(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_153=Cell::new(U);
store(&v_device_153,arg(args,0));
Ok(c.new_(c.load("m_drivers_vaxee_hid",super::m_drivers_vaxee_hid::init,"VaxeeHidClient")?,&[v_device_153.get()])?)
}
// callback @ 184
fn v_callback_154(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(D(7.0))
}
// callback @ 186
fn v_callback_155(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_156=Cell::new(U);
store(&v_device_156,arg(args,0));
Ok(c.method(c.load("m_drivers_kmart_hid",super::m_drivers_kmart_hid::init,"KmartHidClient")?,S("isSupported"),&[v_device_156.get()])?)
}
// callback @ 186
fn v_callback_157(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_158=Cell::new(U);
store(&v_device_158,arg(args,0));
Ok(c.new_(c.load("m_drivers_kmart_hid",super::m_drivers_kmart_hid::init,"KmartHidClient")?,&[v_device_158.get()])?)
}
// callback @ 186
fn v_callback_159(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(D(7.0))
}
// callback @ 188
fn v_callback_160(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_161=Cell::new(U);
store(&v_device_161,arg(args,0));
Ok(c.method(c.load("m_drivers_8bitdo_hid",super::m_drivers_8bitdo_hid::init,"EightBitDoHidClient")?,S("isSupported"),&[v_device_161.get()])?)
}
// callback @ 188
fn v_callback_162(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_163=Cell::new(U);
store(&v_device_163,arg(args,0));
Ok(c.new_(c.load("m_drivers_8bitdo_hid",super::m_drivers_8bitdo_hid::init,"EightBitDoHidClient")?,&[v_device_163.get()])?)
}
// callback @ 188
fn v_callback_164(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(D(7.0))
}
// callback @ 189
fn v_callback_165(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_166=Cell::new(U);
store(&v_device_166,arg(args,0));
Ok(c.method(c.load("m_drivers_logitech_hidpp",super::m_drivers_logitech_hidpp::init,"LogitechHidppClient")?,S("isSupported"),&[v_device_166.get()])?)
}
// callback @ 189
fn v_callback_167(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_168=Cell::new(U);
store(&v_device_168,arg(args,0));
Ok(c.new_(c.load("m_drivers_logitech_hidpp",super::m_drivers_logitech_hidpp::init,"LogitechHidppClient")?,&[v_device_168.get()])?)
}
// callback @ 189
fn v_callback_169(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_170=Cell::new(U);
store(&v_device_170,arg(args,0));
Ok(c.method(c.load("m_drivers_logitech_hidpp",super::m_drivers_logitech_hidpp::init,"LogitechHidppClient")?,S("supportScore"),&[v_device_170.get()])?)
}
// callback @ 190
fn v_callback_171(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_172=Cell::new(U);
store(&v_device_172,arg(args,0));
Ok(c.method(c.load("m_drivers_wlmouse_beast_x_4k_hid",super::m_drivers_wlmouse_beast_x_4k_hid::init,"WLMouseBeastX4kHidClient")?,S("isSupported"),&[v_device_172.get()])?)
}
// callback @ 190
fn v_callback_173(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_174=Cell::new(U);
store(&v_device_174,arg(args,0));
Ok(c.new_(c.load("m_drivers_wlmouse_beast_x_4k_hid",super::m_drivers_wlmouse_beast_x_4k_hid::init,"WLMouseBeastX4kHidClient")?,&[v_device_174.get()])?)
}
// callback @ 190
fn v_callback_175(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(D(6.0))
}
// callback @ 191
fn v_callback_176(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_177=Cell::new(U);
store(&v_device_177,arg(args,0));
Ok(c.method(c.load("m_drivers_wlmouse_hid",super::m_drivers_wlmouse_hid::init,"WLMouseHidClient")?,S("isSupported"),&[v_device_177.get()])?)
}
// callback @ 191
fn v_callback_178(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_179=Cell::new(U);
store(&v_device_179,arg(args,0));
Ok(c.new_(c.load("m_drivers_wlmouse_hid",super::m_drivers_wlmouse_hid::init,"WLMouseHidClient")?,&[v_device_179.get()])?)
}
// callback @ 191
fn v_callback_180(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(D(5.0))
}
// callback @ 192
fn v_callback_181(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_182=Cell::new(U);
store(&v_device_182,arg(args,0));
Ok(c.method(c.load("m_drivers_lamzu_hid",super::m_drivers_lamzu_hid::init,"LamzuHidClient")?,S("isSupported"),&[v_device_182.get()])?)
}
// callback @ 192
fn v_callback_183(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_184=Cell::new(U);
store(&v_device_184,arg(args,0));
Ok(c.new_(c.load("m_drivers_lamzu_hid",super::m_drivers_lamzu_hid::init,"LamzuHidClient")?,&[v_device_184.get()])?)
}
// callback @ 192
fn v_callback_185(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(D(5.0))
}
// callback @ 193
fn v_callback_186(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_187=Cell::new(U);
store(&v_device_187,arg(args,0));
Ok(c.method(c.load("m_drivers_noir_m1_nex_hid",super::m_drivers_noir_m1_nex_hid::init,"NoirM1NexHidClient")?,S("isSupported"),&[v_device_187.get()])?)
}
// callback @ 193
fn v_callback_188(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_189=Cell::new(U);
store(&v_device_189,arg(args,0));
Ok(c.new_(c.load("m_drivers_noir_m1_nex_hid",super::m_drivers_noir_m1_nex_hid::init,"NoirM1NexHidClient")?,&[v_device_189.get()])?)
}
// callback @ 193
fn v_callback_190(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(D(8.0))
}
// callback @ 194
fn v_callback_191(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_192=Cell::new(U);
store(&v_device_192,arg(args,0));
Ok(c.method(c.load("m_drivers_lamzu_atlantis_hid",super::m_drivers_lamzu_atlantis_hid::init,"LamzuAtlantisHidClient")?,S("isSupported"),&[v_device_192.get()])?)
}
// callback @ 194
fn v_callback_193(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_194=Cell::new(U);
store(&v_device_194,arg(args,0));
Ok(c.new_(c.load("m_drivers_lamzu_atlantis_hid",super::m_drivers_lamzu_atlantis_hid::init,"LamzuAtlantisHidClient")?,&[v_device_194.get()])?)
}
// callback @ 194
fn v_callback_195(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(D(5.0))
}
// callback @ 195
fn v_callback_196(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_197=Cell::new(U);
store(&v_device_197,arg(args,0));
Ok({let left=c.method(c.load("m_drivers_attackshark_compx_hid",super::m_drivers_attackshark_compx_hid::init,"AttackSharkCompxHidClient")?,S("isSupported"),&[v_device_197.get()])?;if !c.truth(left){c.method(c.load("m_drivers_attackshark_hid",super::m_drivers_attackshark_hid::init,"AttackSharkHidClient")?,S("isSupported"),&[v_device_197.get()])?}else{left}})
}
// callback @ 195
fn v_callback_198(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_199=Cell::new(U);
store(&v_device_199,arg(args,0));
Ok({if c.truth(c.method(c.load("m_drivers_attackshark_compx_hid",super::m_drivers_attackshark_compx_hid::init,"AttackSharkCompxHidClient")?,S("isSupported"),&[v_device_199.get()])?){c.new_(c.load("m_drivers_attackshark_compx_hid",super::m_drivers_attackshark_compx_hid::init,"AttackSharkCompxHidClient")?,&[v_device_199.get()])?}else{c.new_(c.load("m_drivers_attackshark_hid",super::m_drivers_attackshark_hid::init,"AttackSharkHidClient")?,&[v_device_199.get()])?}})
}
// callback @ 195
fn v_callback_200(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_201=Cell::new(U);
store(&v_device_201,arg(args,0));
Ok({if c.truth(c.method(c.load("m_drivers_attackshark_compx_hid",super::m_drivers_attackshark_compx_hid::init,"AttackSharkCompxHidClient")?,S("isSupported"),&[v_device_201.get()])?){D(7.0)}else{D(5.0)}})
}
// callback @ 199
fn v_callback_202(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_203=Cell::new(U);
store(&v_device_203,arg(args,0));
Ok(c.method(c.load("m_drivers_scyrox_hid",super::m_drivers_scyrox_hid::init,"ScyroxHidClient")?,S("isSupported"),&[v_device_203.get()])?)
}
// callback @ 199
fn v_callback_204(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_205=Cell::new(U);
store(&v_device_205,arg(args,0));
Ok(c.new_(c.load("m_drivers_scyrox_hid",super::m_drivers_scyrox_hid::init,"ScyroxHidClient")?,&[v_device_205.get()])?)
}
// callback @ 199
fn v_callback_206(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(D(6.0))
}
// callback @ 201
fn v_callback_207(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_208=Cell::new(U);
store(&v_device_208,arg(args,0));
Ok(c.method(c.load("m_drivers_zaopin_hid",super::m_drivers_zaopin_hid::init,"ZaopinHidClient")?,S("isSupported"),&[v_device_208.get()])?)
}
// callback @ 201
fn v_callback_209(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_210=Cell::new(U);
store(&v_device_210,arg(args,0));
Ok(c.new_(c.load("m_drivers_zaopin_hid",super::m_drivers_zaopin_hid::init,"ZaopinHidClient")?,&[v_device_210.get()])?)
}
// callback @ 201
fn v_callback_211(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(D(6.0))
}
// callback @ 203
fn v_callback_212(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_213=Cell::new(U);
store(&v_device_213,arg(args,0));
Ok(c.method(c.load("m_drivers_redragon_m933_ult_hid",super::m_drivers_redragon_m933_ult_hid::init,"RedragonCompxHidClient")?,S("isSupported"),&[v_device_213.get()])?)
}
// callback @ 203
fn v_callback_214(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_215=Cell::new(U);
store(&v_device_215,arg(args,0));
Ok(c.new_(c.load("m_drivers_redragon_m933_ult_hid",super::m_drivers_redragon_m933_ult_hid::init,"RedragonCompxHidClient")?,&[v_device_215.get()])?)
}
// callback @ 203
fn v_callback_216(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(D(6.0))
}
// callback @ 204
fn v_callback_217(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_218=Cell::new(U);
store(&v_device_218,arg(args,0));
Ok(c.method(c.load("m_drivers_moddo_hid",super::m_drivers_moddo_hid::init,"ModdoHidClient")?,S("isSupported"),&[v_device_218.get()])?)
}
// callback @ 204
fn v_callback_219(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_220=Cell::new(U);
store(&v_device_220,arg(args,0));
Ok(c.new_(c.load("m_drivers_moddo_hid",super::m_drivers_moddo_hid::init,"ModdoHidClient")?,&[v_device_220.get()])?)
}
// callback @ 204
fn v_callback_221(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(D(5.0))
}
// callback @ 205
fn v_callback_222(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_223=Cell::new(U);
store(&v_device_223,arg(args,0));
Ok(c.method(c.load("m_drivers_ninjutso_hid",super::m_drivers_ninjutso_hid::init,"NinjutsoHidClient")?,S("isSupported"),&[v_device_223.get()])?)
}
// callback @ 205
fn v_callback_224(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_225=Cell::new(U);
store(&v_device_225,arg(args,0));
Ok(c.new_(c.load("m_drivers_ninjutso_hid",super::m_drivers_ninjutso_hid::init,"NinjutsoHidClient")?,&[v_device_225.get()])?)
}
// callback @ 205
fn v_callback_226(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(D(7.0))
}
// callback @ 206
fn v_callback_227(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_228=Cell::new(U);
store(&v_device_228,arg(args,0));
Ok(c.method(c.load("m_drivers_orbital_hid",super::m_drivers_orbital_hid::init,"OrbitalHidClient")?,S("isSupported"),&[v_device_228.get()])?)
}
// callback @ 206
fn v_callback_229(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_230=Cell::new(U);
store(&v_device_230,arg(args,0));
Ok(c.new_(c.load("m_drivers_orbital_hid",super::m_drivers_orbital_hid::init,"OrbitalHidClient")?,&[v_device_230.get()])?)
}
// callback @ 206
fn v_callback_231(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(D(6.0))
}
// callback @ 207
fn v_callback_232(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_233=Cell::new(U);
store(&v_device_233,arg(args,0));
Ok(c.method(c.load("m_drivers_darmoshark_hid",super::m_drivers_darmoshark_hid::init,"DarmosharkHidClient")?,S("isSupported"),&[v_device_233.get()])?)
}
// callback @ 207
fn v_callback_234(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_235=Cell::new(U);
store(&v_device_235,arg(args,0));
Ok(c.new_(c.load("m_drivers_darmoshark_hid",super::m_drivers_darmoshark_hid::init,"DarmosharkHidClient")?,&[v_device_235.get()])?)
}
// callback @ 207
fn v_callback_236(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(D(7.0))
}
// callback @ 208
fn v_callback_237(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_238=Cell::new(U);
store(&v_device_238,arg(args,0));
Ok(c.method(c.load("m_drivers_rawm_hid",super::m_drivers_rawm_hid::init,"RawmHidClient")?,S("isSupported"),&[v_device_238.get()])?)
}
// callback @ 208
fn v_callback_239(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_240=Cell::new(U);
store(&v_device_240,arg(args,0));
Ok(c.new_(c.load("m_drivers_rawm_hid",super::m_drivers_rawm_hid::init,"RawmHidClient")?,&[v_device_240.get()])?)
}
// callback @ 208
fn v_callback_241(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(D(7.0))
}
// callback @ 212
fn v_callback_242(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_243=Cell::new(U);
store(&v_device_243,arg(args,0));
Ok(c.method(c.load("m_drivers_razer_hid",super::m_drivers_razer_hid::init,"RazerHidClient")?,S("isSupported"),&[v_device_243.get()])?)
}
// callback @ 212
fn v_callback_244(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_245=Cell::new(U);
store(&v_device_245,arg(args,0));
Ok({if c.truth(c.method(c.load("m_drivers_razer_naga_hid",super::m_drivers_razer_naga_hid::init,"RazerNagaHidClient")?,S("isSupported"),&[v_device_245.get()])?){c.new_(c.load("m_drivers_razer_naga_hid",super::m_drivers_razer_naga_hid::init,"RazerNagaHidClient")?,&[v_device_245.get()])?}else{c.new_(c.load("m_drivers_razer_hid",super::m_drivers_razer_hid::init,"RazerHidClient")?,&[v_device_245.get()])?}})
}
// callback @ 212
fn v_callback_246(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(D(6.0))
}
// callback @ 213
fn v_callback_247(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_248=Cell::new(U);
store(&v_device_248,arg(args,0));
Ok(c.method(c.load("m_drivers_razer_cobra_hid",super::m_drivers_razer_cobra_hid::init,"RazerCobraHidClient")?,S("isSupported"),&[v_device_248.get()])?)
}
// callback @ 213
fn v_callback_249(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_250=Cell::new(U);
store(&v_device_250,arg(args,0));
Ok(c.new_(c.load("m_drivers_razer_cobra_hid",super::m_drivers_razer_cobra_hid::init,"RazerCobraHidClient")?,&[v_device_250.get()])?)
}
// callback @ 213
fn v_callback_251(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(D(6.0))
}
// callback @ 214
fn v_callback_252(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_253=Cell::new(U);
store(&v_device_253,arg(args,0));
Ok(c.method(c.load("m_drivers_razer_viper_mini_hid",super::m_drivers_razer_viper_mini_hid::init,"RazerViperMiniHidClient")?,S("isSupported"),&[v_device_253.get()])?)
}
// callback @ 214
fn v_callback_254(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_255=Cell::new(U);
store(&v_device_255,arg(args,0));
Ok(c.new_(c.load("m_drivers_razer_viper_mini_hid",super::m_drivers_razer_viper_mini_hid::init,"RazerViperMiniHidClient")?,&[v_device_255.get()])?)
}
// callback @ 214
fn v_callback_256(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(D(6.0))
}
// callback @ 215
fn v_callback_257(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_258=Cell::new(U);
store(&v_device_258,arg(args,0));
Ok(c.method(c.load("m_drivers_razer_viper_hid",super::m_drivers_razer_viper_hid::init,"RazerViperHidClient")?,S("isSupported"),&[v_device_258.get()])?)
}
// callback @ 215
fn v_callback_259(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_260=Cell::new(U);
store(&v_device_260,arg(args,0));
Ok(c.new_(c.load("m_drivers_razer_viper_hid",super::m_drivers_razer_viper_hid::init,"RazerViperHidClient")?,&[v_device_260.get()])?)
}
// callback @ 215
fn v_callback_261(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(D(6.0))
}
// callback @ 216
fn v_callback_262(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_263=Cell::new(U);
store(&v_device_263,arg(args,0));
Ok(c.method(c.load("m_drivers_atk_bitmouse_hid",super::m_drivers_atk_bitmouse_hid::init,"AtkBitmouseHidClient")?,S("isSupported"),&[v_device_263.get()])?)
}
// callback @ 216
fn v_callback_264(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_265=Cell::new(U);
store(&v_device_265,arg(args,0));
Ok(c.new_(c.load("m_drivers_atk_bitmouse_hid",super::m_drivers_atk_bitmouse_hid::init,"AtkBitmouseHidClient")?,&[v_device_265.get()])?)
}
// callback @ 216
fn v_callback_266(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(D(7.0))
}
// callback @ 217
fn v_callback_267(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_268=Cell::new(U);
store(&v_device_268,arg(args,0));
Ok(c.method(c.load("m_drivers_atk_hid",super::m_drivers_atk_hid::init,"AtkHidClient")?,S("isSupported"),&[v_device_268.get()])?)
}
// callback @ 217
fn v_callback_269(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_270=Cell::new(U);
store(&v_device_270,arg(args,0));
Ok(c.new_(c.load("m_drivers_atk_hid",super::m_drivers_atk_hid::init,"AtkHidClient")?,&[v_device_270.get()])?)
}
// callback @ 217
fn v_callback_271(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(D(5.0))
}
// callback @ 218
fn v_callback_272(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_273=Cell::new(U);
store(&v_device_273,arg(args,0));
Ok(c.method(c.load("m_drivers_delux_hid",super::m_drivers_delux_hid::init,"DeluxHidClient")?,S("isSupported"),&[v_device_273.get()])?)
}
// callback @ 218
fn v_callback_274(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_275=Cell::new(U);
store(&v_device_275,arg(args,0));
Ok(c.new_(c.load("m_drivers_delux_hid",super::m_drivers_delux_hid::init,"DeluxHidClient")?,&[v_device_275.get()])?)
}
// callback @ 218
fn v_callback_276(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(D(6.0))
}
// callback @ 219
fn v_callback_277(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_278=Cell::new(U);
store(&v_device_278,arg(args,0));
Ok(c.method(c.load("m_drivers_vortexseries_hid",super::m_drivers_vortexseries_hid::init,"VortexSeriesHidClient")?,S("isSupported"),&[v_device_278.get()])?)
}
// callback @ 219
fn v_callback_279(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_280=Cell::new(U);
store(&v_device_280,arg(args,0));
Ok(c.new_(c.load("m_drivers_vortexseries_hid",super::m_drivers_vortexseries_hid::init,"VortexSeriesHidClient")?,&[v_device_280.get()])?)
}
// callback @ 219
fn v_callback_281(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(D(6.0))
}
// callback @ 220
fn v_callback_282(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_283=Cell::new(U);
store(&v_device_283,arg(args,0));
Ok(c.method(c.load("m_drivers_razer_viper_v4_pro_hid",super::m_drivers_razer_viper_v4_pro_hid::init,"RazerViperV4ProHidClient")?,S("isSupported"),&[v_device_283.get()])?)
}
// callback @ 220
fn v_callback_284(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_285=Cell::new(U);
store(&v_device_285,arg(args,0));
Ok(c.new_(c.load("m_drivers_razer_viper_v4_pro_hid",super::m_drivers_razer_viper_v4_pro_hid::init,"RazerViperV4ProHidClient")?,&[v_device_285.get()])?)
}
// callback @ 220
fn v_callback_286(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(D(7.0))
}
// callback @ 222
fn v_callback_287(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_288=Cell::new(U);
store(&v_device_288,arg(args,0));
Ok(c.method(c.load("m_drivers_keychron_mouse_8k_hid",super::m_drivers_keychron_mouse_8k_hid::init,"Keychron8kHidClient")?,S("isSupported"),&[v_device_288.get()])?)
}
// callback @ 222
fn v_callback_289(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_290=Cell::new(U);
store(&v_device_290,arg(args,0));
Ok(c.new_(c.load("m_drivers_keychron_mouse_8k_hid",super::m_drivers_keychron_mouse_8k_hid::init,"Keychron8kHidClient")?,&[v_device_290.get()])?)
}
// callback @ 222
fn v_callback_291(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(D(7.0))
}
// callback @ 223
fn v_callback_292(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_293=Cell::new(U);
store(&v_device_293,arg(args,0));
Ok(c.method(c.load("m_drivers_keychron_mouse_1k_hid",super::m_drivers_keychron_mouse_1k_hid::init,"Keychron1kHidClient")?,S("isSupported"),&[v_device_293.get()])?)
}
// callback @ 223
fn v_callback_294(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_295=Cell::new(U);
store(&v_device_295,arg(args,0));
Ok(c.new_(c.load("m_drivers_keychron_mouse_1k_hid",super::m_drivers_keychron_mouse_1k_hid::init,"Keychron1kHidClient")?,&[v_device_295.get()])?)
}
// callback @ 223
fn v_callback_296(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(D(7.0))
}
// callback @ 224
fn v_callback_297(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_298=Cell::new(U);
store(&v_device_298,arg(args,0));
Ok(c.method(c.load("m_drivers_keychron_mouse_4k_hid",super::m_drivers_keychron_mouse_4k_hid::init,"Keychron4kHidClient")?,S("isSupported"),&[v_device_298.get()])?)
}
// callback @ 224
fn v_callback_299(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_300=Cell::new(U);
store(&v_device_300,arg(args,0));
Ok(c.new_(c.load("m_drivers_keychron_mouse_4k_hid",super::m_drivers_keychron_mouse_4k_hid::init,"Keychron4kHidClient")?,&[v_device_300.get()])?)
}
// callback @ 224
fn v_callback_301(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(D(7.0))
}
// callback @ 225
fn v_callback_302(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_303=Cell::new(U);
store(&v_device_303,arg(args,0));
Ok(c.method(c.load("m_drivers_keychron_mouse_8k_nordic_hid",super::m_drivers_keychron_mouse_8k_nordic_hid::init,"Keychron8kNordicHidClient")?,S("isSupported"),&[v_device_303.get()])?)
}
// callback @ 225
fn v_callback_304(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_305=Cell::new(U);
store(&v_device_305,arg(args,0));
Ok(c.new_(c.load("m_drivers_keychron_mouse_8k_nordic_hid",super::m_drivers_keychron_mouse_8k_nordic_hid::init,"Keychron8kNordicHidClient")?,&[v_device_305.get()])?)
}
// callback @ 225
fn v_callback_306(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(D(7.0))
}
// callback @ 226
fn v_callback_307(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_308=Cell::new(U);
store(&v_device_308,arg(args,0));
Ok(c.method(c.load("m_drivers_keychron_nape_hid",super::m_drivers_keychron_nape_hid::init,"KeychronNapeHidClient")?,S("isSupported"),&[v_device_308.get()])?)
}
// callback @ 226
fn v_callback_309(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_310=Cell::new(U);
store(&v_device_310,arg(args,0));
Ok(c.new_(c.load("m_drivers_keychron_nape_hid",super::m_drivers_keychron_nape_hid::init,"KeychronNapeHidClient")?,&[v_device_310.get()])?)
}
// callback @ 226
fn v_callback_311(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(D(6.0))
}
// callback @ 236
fn v_callback_312(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_313=Cell::new(U);
store(&v_device_313,arg(args,0));
Ok({let left=c.method(c.load("m_drivers_gearhub_hid",super::m_drivers_gearhub_hid::init,"GearHubHidClient")?,S("isSupported"),&[v_device_313.get()])?;if c.truth(left){B(!c.truth(c.method(c.load("m_drivers_angry_miao_am30_hid",super::m_drivers_angry_miao_am30_hid::init,"AngryMiaoAm30HidClient")?,S("isSupported"),&[v_device_313.get()])?))}else{left}})
}
// callback @ 236
fn v_callback_314(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_315=Cell::new(U);
store(&v_device_315,arg(args,0));
Ok(c.new_(c.load("m_drivers_gearhub_hid",super::m_drivers_gearhub_hid::init,"GearHubHidClient")?,&[v_device_315.get()])?)
}
// callback @ 236
fn v_callback_316(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(D(7.0))
}
// callback @ 239
fn v_callback_317(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_318=Cell::new(U);
store(&v_device_318,arg(args,0));
Ok(c.method(c.load("m_drivers_gearhub_ry6601_hid",super::m_drivers_gearhub_ry6601_hid::init,"GearHubRy6601HidClient")?,S("isSupported"),&[v_device_318.get()])?)
}
// callback @ 239
fn v_callback_319(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_320=Cell::new(U);
store(&v_device_320,arg(args,0));
Ok(c.new_(c.load("m_drivers_gearhub_ry6601_hid",super::m_drivers_gearhub_ry6601_hid::init,"GearHubRy6601HidClient")?,&[v_device_320.get()])?)
}
// callback @ 239
fn v_callback_321(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(D(7.0))
}
// callback @ 240
fn v_callback_322(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_323=Cell::new(U);
store(&v_device_323,arg(args,0));
Ok(c.method(c.load("m_drivers_angry_miao_am30_hid",super::m_drivers_angry_miao_am30_hid::init,"AngryMiaoAm30HidClient")?,S("isSupported"),&[v_device_323.get()])?)
}
// callback @ 240
fn v_callback_324(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_325=Cell::new(U);
store(&v_device_325,arg(args,0));
Ok(c.new_(c.load("m_drivers_angry_miao_am30_hid",super::m_drivers_angry_miao_am30_hid::init,"AngryMiaoAm30HidClient")?,&[v_device_325.get()])?)
}
// callback @ 240
fn v_callback_326(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(D(7.0))
}
// callback @ 241
fn v_callback_327(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_328=Cell::new(U);
store(&v_device_328,arg(args,0));
Ok(c.method(c.load("m_drivers_angry_miao_am35_hid",super::m_drivers_angry_miao_am35_hid::init,"AngryMiaoAm35HidClient")?,S("isSupported"),&[v_device_328.get()])?)
}
// callback @ 241
fn v_callback_329(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_330=Cell::new(U);
store(&v_device_330,arg(args,0));
Ok(c.new_(c.load("m_drivers_angry_miao_am35_hid",super::m_drivers_angry_miao_am35_hid::init,"AngryMiaoAm35HidClient")?,&[v_device_330.get()])?)
}
// callback @ 241
fn v_callback_331(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(D(7.0))
}
// callback @ 242
fn v_callback_332(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_333=Cell::new(U);
store(&v_device_333,arg(args,0));
Ok(c.method(c.load("m_drivers_angry_miao_am35_hid",super::m_drivers_angry_miao_am35_hid::init,"AngryMiaoAm30R2HidClient")?,S("isSupported"),&[v_device_333.get()])?)
}
// callback @ 242
fn v_callback_334(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_335=Cell::new(U);
store(&v_device_335,arg(args,0));
Ok(c.new_(c.load("m_drivers_angry_miao_am35_hid",super::m_drivers_angry_miao_am35_hid::init,"AngryMiaoAm30R2HidClient")?,&[v_device_335.get()])?)
}
// callback @ 242
fn v_callback_336(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(D(7.0))
}
// callback @ 243
fn v_callback_337(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_338=Cell::new(U);
store(&v_device_338,arg(args,0));
Ok({let left=c.method(c.load("m_drivers_fantech_hid",super::m_drivers_fantech_hid::init,"FantechHidClient")?,S("isSupported"),&[v_device_338.get()])?;if c.truth(left){B(!c.truth(c.method(c.load("m_drivers_angry_miao_am30_hid",super::m_drivers_angry_miao_am30_hid::init,"AngryMiaoAm30HidClient")?,S("isSupported"),&[v_device_338.get()])?))}else{left}})
}
// callback @ 243
fn v_callback_339(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_340=Cell::new(U);
store(&v_device_340,arg(args,0));
Ok(c.new_(c.load("m_drivers_fantech_hid",super::m_drivers_fantech_hid::init,"FantechHidClient")?,&[v_device_340.get()])?)
}
// callback @ 243
fn v_callback_341(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(D(5.0))
}
// callback @ 244
fn v_callback_342(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_343=Cell::new(U);
store(&v_device_343,arg(args,0));
Ok(c.method(c.load("m_drivers_wooting_hid",super::m_drivers_wooting_hid::init,"WootingHidClient")?,S("isSupported"),&[v_device_343.get()])?)
}
// callback @ 244
fn v_callback_344(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_345=Cell::new(U);
store(&v_device_345,arg(args,0));
Ok(c.new_(c.load("m_drivers_wooting_hid",super::m_drivers_wooting_hid::init,"WootingHidClient")?,&[v_device_345.get()])?)
}
// callback @ 244
fn v_callback_346(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(D(6.0))
}
// callback @ 245
fn v_callback_347(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_348=Cell::new(U);
store(&v_device_348,arg(args,0));
Ok(c.method(c.load("m_drivers_wallhack_mouse_hid",super::m_drivers_wallhack_mouse_hid::init,"WallhackMouseHidClient")?,S("isSupported"),&[v_device_348.get()])?)
}
// callback @ 245
fn v_callback_349(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_350=Cell::new(U);
store(&v_device_350,arg(args,0));
Ok(c.new_(c.load("m_drivers_wallhack_mouse_hid",super::m_drivers_wallhack_mouse_hid::init,"WallhackMouseHidClient")?,&[v_device_350.get()])?)
}
// callback @ 245
fn v_callback_351(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(D(8.0))
}
// callback @ 246
fn v_callback_352(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_353=Cell::new(U);
store(&v_device_353,arg(args,0));
Ok(c.method(c.load("m_drivers_wallhack_keyboard_hid",super::m_drivers_wallhack_keyboard_hid::init,"WallhackKeyboardHidClient")?,S("isSupported"),&[v_device_353.get()])?)
}
// callback @ 246
fn v_callback_354(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_355=Cell::new(U);
store(&v_device_355,arg(args,0));
Ok(c.new_(c.load("m_drivers_wallhack_keyboard_hid",super::m_drivers_wallhack_keyboard_hid::init,"WallhackKeyboardHidClient")?,&[v_device_355.get()])?)
}
// callback @ 246
fn v_callback_356(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(D(8.0))
}
// callback @ 247
fn v_callback_357(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_358=Cell::new(U);
store(&v_device_358,arg(args,0));
Ok(c.method(c.load("m_drivers_gwolves_hid",super::m_drivers_gwolves_hid::init,"GWolvesHidClient")?,S("isSupported"),&[v_device_358.get()])?)
}
// callback @ 247
fn v_callback_359(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_360=Cell::new(U);
store(&v_device_360,arg(args,0));
Ok(c.new_(c.load("m_drivers_gwolves_hid",super::m_drivers_gwolves_hid::init,"GWolvesHidClient")?,&[v_device_360.get()])?)
}
// callback @ 247
fn v_callback_361(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(D(7.0))
}
// callback @ 248
fn v_callback_362(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_363=Cell::new(U);
store(&v_device_363,arg(args,0));
Ok(c.method(c.load("m_drivers_gwolves_xvi_hid",super::m_drivers_gwolves_xvi_hid::init,"GWolvesXviHidClient")?,S("isSupported"),&[v_device_363.get()])?)
}
// callback @ 248
fn v_callback_364(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_365=Cell::new(U);
store(&v_device_365,arg(args,0));
Ok(c.new_(c.load("m_drivers_gwolves_xvi_hid",super::m_drivers_gwolves_xvi_hid::init,"GWolvesXviHidClient")?,&[v_device_365.get()])?)
}
// callback @ 248
fn v_callback_366(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(D(7.0))
}
// callback @ 249
fn v_callback_367(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_368=Cell::new(U);
store(&v_device_368,arg(args,0));
Ok(c.method(c.load("m_drivers_gwolves_xvi_new_hid",super::m_drivers_gwolves_xvi_new_hid::init,"GWolvesXviNewHidClient")?,S("isSupported"),&[v_device_368.get()])?)
}
// callback @ 249
fn v_callback_369(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_370=Cell::new(U);
store(&v_device_370,arg(args,0));
Ok(c.new_(c.load("m_drivers_gwolves_xvi_new_hid",super::m_drivers_gwolves_xvi_new_hid::init,"GWolvesXviNewHidClient")?,&[v_device_370.get()])?)
}
// callback @ 249
fn v_callback_371(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(D(7.0))
}
// callback @ 250
fn v_callback_372(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_373=Cell::new(U);
store(&v_device_373,arg(args,0));
Ok(c.method(c.load("m_drivers_steelseries_hid",super::m_drivers_steelseries_hid::init,"SteelSeriesRival3HidClient")?,S("isSupported"),&[v_device_373.get()])?)
}
// callback @ 250
fn v_callback_374(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_375=Cell::new(U);
store(&v_device_375,arg(args,0));
Ok(c.new_(c.load("m_drivers_steelseries_hid",super::m_drivers_steelseries_hid::init,"SteelSeriesRival3HidClient")?,&[v_device_375.get()])?)
}
// callback @ 250
fn v_callback_376(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(D(6.0))
}
// callback @ 251
fn v_callback_377(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_378=Cell::new(U);
store(&v_device_378,arg(args,0));
Ok(c.method(c.load("m_drivers_steelseries_rival_100_hid",super::m_drivers_steelseries_rival_100_hid::init,"SteelSeriesRival100HidClient")?,S("isSupported"),&[v_device_378.get()])?)
}
// callback @ 251
fn v_callback_379(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_380=Cell::new(U);
store(&v_device_380,arg(args,0));
Ok(c.new_(c.load("m_drivers_steelseries_rival_100_hid",super::m_drivers_steelseries_rival_100_hid::init,"SteelSeriesRival100HidClient")?,&[v_device_380.get()])?)
}
// callback @ 251
fn v_callback_381(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(D(6.0))
}
// callback @ 252
fn v_callback_382(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_383=Cell::new(U);
store(&v_device_383,arg(args,0));
Ok(c.method(c.load("m_drivers_steelseries_rival_110_hid",super::m_drivers_steelseries_rival_110_hid::init,"SteelSeriesRival110HidClient")?,S("isSupported"),&[v_device_383.get()])?)
}
// callback @ 252
fn v_callback_384(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_385=Cell::new(U);
store(&v_device_385,arg(args,0));
Ok(c.new_(c.load("m_drivers_steelseries_rival_110_hid",super::m_drivers_steelseries_rival_110_hid::init,"SteelSeriesRival110HidClient")?,&[v_device_385.get()])?)
}
// callback @ 252
fn v_callback_386(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(D(6.0))
}
// callback @ 253
fn v_callback_387(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_388=Cell::new(U);
store(&v_device_388,arg(args,0));
Ok(c.method(c.load("m_drivers_steelseries_rival_300_hid",super::m_drivers_steelseries_rival_300_hid::init,"SteelSeriesRival300HidClient")?,S("isSupported"),&[v_device_388.get()])?)
}
// callback @ 253
fn v_callback_389(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_390=Cell::new(U);
store(&v_device_390,arg(args,0));
Ok(c.new_(c.load("m_drivers_steelseries_rival_300_hid",super::m_drivers_steelseries_rival_300_hid::init,"SteelSeriesRival300HidClient")?,&[v_device_390.get()])?)
}
// callback @ 253
fn v_callback_391(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(D(6.0))
}
// callback @ 254
fn v_callback_392(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_393=Cell::new(U);
store(&v_device_393,arg(args,0));
Ok(c.method(c.load("m_drivers_steelseries_aerox3_hid",super::m_drivers_steelseries_aerox3_hid::init,"SteelSeriesAerox3HidClient")?,S("isSupported"),&[v_device_393.get()])?)
}
// callback @ 254
fn v_callback_394(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_395=Cell::new(U);
store(&v_device_395,arg(args,0));
Ok(c.new_(c.load("m_drivers_steelseries_aerox3_hid",super::m_drivers_steelseries_aerox3_hid::init,"SteelSeriesAerox3HidClient")?,&[v_device_395.get()])?)
}
// callback @ 254
fn v_callback_396(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(D(6.0))
}
// callback @ 255
fn v_callback_397(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_398=Cell::new(U);
store(&v_device_398,arg(args,0));
Ok(c.method(c.load("m_drivers_steelseries_aerox3_wireless_hid",super::m_drivers_steelseries_aerox3_wireless_hid::init,"SteelSeriesAerox3WirelessHidClient")?,S("isSupported"),&[v_device_398.get()])?)
}
// callback @ 255
fn v_callback_399(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_400=Cell::new(U);
store(&v_device_400,arg(args,0));
Ok(c.new_(c.load("m_drivers_steelseries_aerox3_wireless_hid",super::m_drivers_steelseries_aerox3_wireless_hid::init,"SteelSeriesAerox3WirelessHidClient")?,&[v_device_400.get()])?)
}
// callback @ 255
fn v_callback_401(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(D(6.0))
}
// callback @ 256
fn v_callback_402(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_403=Cell::new(U);
store(&v_device_403,arg(args,0));
Ok(c.method(c.load("m_drivers_steelseries_rival3_wireless_hid",super::m_drivers_steelseries_rival3_wireless_hid::init,"SteelSeriesRival3WirelessHidClient")?,S("isSupported"),&[v_device_403.get()])?)
}
// callback @ 256
fn v_callback_404(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_405=Cell::new(U);
store(&v_device_405,arg(args,0));
Ok(c.new_(c.load("m_drivers_steelseries_rival3_wireless_hid",super::m_drivers_steelseries_rival3_wireless_hid::init,"SteelSeriesRival3WirelessHidClient")?,&[v_device_405.get()])?)
}
// callback @ 256
fn v_callback_406(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(D(6.0))
}
// callback @ 257
fn v_callback_407(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_408=Cell::new(U);
store(&v_device_408,arg(args,0));
Ok(c.method(c.load("m_drivers_steelseries_aerox5_hid",super::m_drivers_steelseries_aerox5_hid::init,"SteelSeriesAerox5HidClient")?,S("isSupported"),&[v_device_408.get()])?)
}
// callback @ 257
fn v_callback_409(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_410=Cell::new(U);
store(&v_device_410,arg(args,0));
Ok(c.new_(c.load("m_drivers_steelseries_aerox5_hid",super::m_drivers_steelseries_aerox5_hid::init,"SteelSeriesAerox5HidClient")?,&[v_device_410.get()])?)
}
// callback @ 257
fn v_callback_411(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(D(6.0))
}
// callback @ 258
fn v_callback_412(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_413=Cell::new(U);
store(&v_device_413,arg(args,0));
Ok(c.method(c.load("m_drivers_steelseries_aerox5_wireless_hid",super::m_drivers_steelseries_aerox5_wireless_hid::init,"SteelSeriesAerox5WirelessHidClient")?,S("isSupported"),&[v_device_413.get()])?)
}
// callback @ 258
fn v_callback_414(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_415=Cell::new(U);
store(&v_device_415,arg(args,0));
Ok(c.new_(c.load("m_drivers_steelseries_aerox5_wireless_hid",super::m_drivers_steelseries_aerox5_wireless_hid::init,"SteelSeriesAerox5WirelessHidClient")?,&[v_device_415.get()])?)
}
// callback @ 258
fn v_callback_416(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(D(6.0))
}
// callback @ 259
fn v_callback_417(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_418=Cell::new(U);
store(&v_device_418,arg(args,0));
Ok(c.method(c.load("m_drivers_steelseries_rival650_hid",super::m_drivers_steelseries_rival650_hid::init,"SteelSeriesRival650HidClient")?,S("isSupported"),&[v_device_418.get()])?)
}
// callback @ 259
fn v_callback_419(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_420=Cell::new(U);
store(&v_device_420,arg(args,0));
Ok(c.new_(c.load("m_drivers_steelseries_rival650_hid",super::m_drivers_steelseries_rival650_hid::init,"SteelSeriesRival650HidClient")?,&[v_device_420.get()])?)
}
// callback @ 259
fn v_callback_421(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(D(6.0))
}
// callback @ 260
fn v_callback_422(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_423=Cell::new(U);
store(&v_device_423,arg(args,0));
Ok(c.method(c.load("m_drivers_steelseries_rival_600_hid",super::m_drivers_steelseries_rival_600_hid::init,"SteelSeriesRival600HidClient")?,S("isSupported"),&[v_device_423.get()])?)
}
// callback @ 260
fn v_callback_424(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_425=Cell::new(U);
store(&v_device_425,arg(args,0));
Ok(c.new_(c.load("m_drivers_steelseries_rival_600_hid",super::m_drivers_steelseries_rival_600_hid::init,"SteelSeriesRival600HidClient")?,&[v_device_425.get()])?)
}
// callback @ 260
fn v_callback_426(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(D(6.0))
}
// callback @ 261
fn v_callback_427(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_428=Cell::new(U);
store(&v_device_428,arg(args,0));
Ok(c.method(c.load("m_drivers_steelseries_aerox9_wireless_hid",super::m_drivers_steelseries_aerox9_wireless_hid::init,"SteelSeriesAerox9WirelessHidClient")?,S("isSupported"),&[v_device_428.get()])?)
}
// callback @ 261
fn v_callback_429(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_430=Cell::new(U);
store(&v_device_430,arg(args,0));
Ok(c.new_(c.load("m_drivers_steelseries_aerox9_wireless_hid",super::m_drivers_steelseries_aerox9_wireless_hid::init,"SteelSeriesAerox9WirelessHidClient")?,&[v_device_430.get()])?)
}
// callback @ 261
fn v_callback_431(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(D(6.0))
}
// callback @ 262
fn v_callback_432(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_433=Cell::new(U);
store(&v_device_433,arg(args,0));
Ok(c.method(c.load("m_drivers_steelseries_rival310_hid",super::m_drivers_steelseries_rival310_hid::init,"SteelSeriesRival310HidClient")?,S("isSupported"),&[v_device_433.get()])?)
}
// callback @ 262
fn v_callback_434(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_435=Cell::new(U);
store(&v_device_435,arg(args,0));
Ok(c.new_(c.load("m_drivers_steelseries_rival310_hid",super::m_drivers_steelseries_rival310_hid::init,"SteelSeriesRival310HidClient")?,&[v_device_435.get()])?)
}
// callback @ 262
fn v_callback_436(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(D(6.0))
}
// callback @ 263
fn v_callback_437(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_438=Cell::new(U);
store(&v_device_438,arg(args,0));
Ok(c.method(c.load("m_drivers_steelseries_prime_plus_hid",super::m_drivers_steelseries_prime_plus_hid::init,"SteelSeriesPrimePlusHidClient")?,S("isSupported"),&[v_device_438.get()])?)
}
// callback @ 263
fn v_callback_439(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_440=Cell::new(U);
store(&v_device_440,arg(args,0));
Ok(c.new_(c.load("m_drivers_steelseries_prime_plus_hid",super::m_drivers_steelseries_prime_plus_hid::init,"SteelSeriesPrimePlusHidClient")?,&[v_device_440.get()])?)
}
// callback @ 263
fn v_callback_441(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(D(6.0))
}
// callback @ 264
fn v_callback_442(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_443=Cell::new(U);
store(&v_device_443,arg(args,0));
Ok(c.method(c.load("m_drivers_steelseries_prime_mini_wireless_hid",super::m_drivers_steelseries_prime_mini_wireless_hid::init,"SteelSeriesPrimeMiniWirelessHidClient")?,S("isSupported"),&[v_device_443.get()])?)
}
// callback @ 264
fn v_callback_444(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_445=Cell::new(U);
store(&v_device_445,arg(args,0));
Ok(c.new_(c.load("m_drivers_steelseries_prime_mini_wireless_hid",super::m_drivers_steelseries_prime_mini_wireless_hid::init,"SteelSeriesPrimeMiniWirelessHidClient")?,&[v_device_445.get()])?)
}
// callback @ 264
fn v_callback_446(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(D(6.0))
}
// callback @ 265
fn v_callback_447(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_448=Cell::new(U);
store(&v_device_448,arg(args,0));
Ok(c.method(c.load("m_drivers_steelseries_prime_mini_hid",super::m_drivers_steelseries_prime_mini_hid::init,"SteelSeriesPrimeMiniHidClient")?,S("isSupported"),&[v_device_448.get()])?)
}
// callback @ 265
fn v_callback_449(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_450=Cell::new(U);
store(&v_device_450,arg(args,0));
Ok(c.new_(c.load("m_drivers_steelseries_prime_mini_hid",super::m_drivers_steelseries_prime_mini_hid::init,"SteelSeriesPrimeMiniHidClient")?,&[v_device_450.get()])?)
}
// callback @ 265
fn v_callback_451(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(D(6.0))
}
// callback @ 266
fn v_callback_452(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_453=Cell::new(U);
store(&v_device_453,arg(args,0));
Ok(c.method(c.load("m_drivers_steelseries_sensei_ten_hid",super::m_drivers_steelseries_sensei_ten_hid::init,"SteelSeriesSenseiTenHidClient")?,S("isSupported"),&[v_device_453.get()])?)
}
// callback @ 266
fn v_callback_454(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_455=Cell::new(U);
store(&v_device_455,arg(args,0));
Ok(c.new_(c.load("m_drivers_steelseries_sensei_ten_hid",super::m_drivers_steelseries_sensei_ten_hid::init,"SteelSeriesSenseiTenHidClient")?,&[v_device_455.get()])?)
}
// callback @ 266
fn v_callback_456(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(D(6.0))
}
// callback @ 267
fn v_callback_457(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_458=Cell::new(U);
store(&v_device_458,arg(args,0));
Ok(c.method(c.load("m_drivers_steelseries_sensei_rival_pro_hid",super::m_drivers_steelseries_sensei_rival_pro_hid::init,"SteelSeriesSenseiRivalProHidClient")?,S("isSupported"),&[v_device_458.get()])?)
}
// callback @ 267
fn v_callback_459(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_460=Cell::new(U);
store(&v_device_460,arg(args,0));
Ok(c.new_(c.load("m_drivers_steelseries_sensei_rival_pro_hid",super::m_drivers_steelseries_sensei_rival_pro_hid::init,"SteelSeriesSenseiRivalProHidClient")?,&[v_device_460.get()])?)
}
// callback @ 267
fn v_callback_461(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(D(6.0))
}
// callback @ 268
fn v_callback_462(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_463=Cell::new(U);
store(&v_device_463,arg(args,0));
Ok(c.method(c.load("m_drivers_steelseries_sensei_310_hid",super::m_drivers_steelseries_sensei_310_hid::init,"SteelSeriesSensei310HidClient")?,S("isSupported"),&[v_device_463.get()])?)
}
// callback @ 268
fn v_callback_464(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_465=Cell::new(U);
store(&v_device_465,arg(args,0));
Ok(c.new_(c.load("m_drivers_steelseries_sensei_310_hid",super::m_drivers_steelseries_sensei_310_hid::init,"SteelSeriesSensei310HidClient")?,&[v_device_465.get()])?)
}
// callback @ 268
fn v_callback_466(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(D(6.0))
}
// callback @ 269
fn v_callback_467(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_468=Cell::new(U);
store(&v_device_468,arg(args,0));
Ok(c.method(c.load("m_drivers_steelseries_rival_5_hid",super::m_drivers_steelseries_rival_5_hid::init,"SteelSeriesRival5HidClient")?,S("isSupported"),&[v_device_468.get()])?)
}
// callback @ 269
fn v_callback_469(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_470=Cell::new(U);
store(&v_device_470,arg(args,0));
Ok(c.new_(c.load("m_drivers_steelseries_rival_5_hid",super::m_drivers_steelseries_rival_5_hid::init,"SteelSeriesRival5HidClient")?,&[v_device_470.get()])?)
}
// callback @ 269
fn v_callback_471(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(D(6.0))
}
// callback @ 270
fn v_callback_472(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_473=Cell::new(U);
store(&v_device_473,arg(args,0));
Ok(c.method(c.load("m_drivers_steelseries_rival_3_v2_hid",super::m_drivers_steelseries_rival_3_v2_hid::init,"SteelSeriesRival3Gen2HidClient")?,S("isSupported"),&[v_device_473.get()])?)
}
// callback @ 270
fn v_callback_474(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_475=Cell::new(U);
store(&v_device_475,arg(args,0));
Ok(c.new_(c.load("m_drivers_steelseries_rival_3_v2_hid",super::m_drivers_steelseries_rival_3_v2_hid::init,"SteelSeriesRival3Gen2HidClient")?,&[v_device_475.get()])?)
}
// callback @ 270
fn v_callback_476(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(D(6.0))
}
// callback @ 271
fn v_callback_477(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_478=Cell::new(U);
store(&v_device_478,arg(args,0));
Ok(c.method(c.load("m_drivers_steelseries_rival_3_wireless_v2_hid",super::m_drivers_steelseries_rival_3_wireless_v2_hid::init,"SteelSeriesRival3WirelessV2HidClient")?,S("isSupported"),&[v_device_478.get()])?)
}
// callback @ 271
fn v_callback_479(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_480=Cell::new(U);
store(&v_device_480,arg(args,0));
Ok(c.new_(c.load("m_drivers_steelseries_rival_3_wireless_v2_hid",super::m_drivers_steelseries_rival_3_wireless_v2_hid::init,"SteelSeriesRival3WirelessV2HidClient")?,&[v_device_480.get()])?)
}
// callback @ 271
fn v_callback_481(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(D(6.0))
}
// callback @ 272
fn v_callback_482(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_483=Cell::new(U);
store(&v_device_483,arg(args,0));
Ok(c.method(c.load("m_drivers_steelseries_aerox_3_wireless_gen2_hid",super::m_drivers_steelseries_aerox_3_wireless_gen2_hid::init,"SteelSeriesAerox3WirelessGen2HidClient")?,S("isSupported"),&[v_device_483.get()])?)
}
// callback @ 272
fn v_callback_484(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_485=Cell::new(U);
store(&v_device_485,arg(args,0));
Ok(c.new_(c.load("m_drivers_steelseries_aerox_3_wireless_gen2_hid",super::m_drivers_steelseries_aerox_3_wireless_gen2_hid::init,"SteelSeriesAerox3WirelessGen2HidClient")?,&[v_device_485.get()])?)
}
// callback @ 272
fn v_callback_486(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(D(6.0))
}
// callback @ 273
fn v_callback_487(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_488=Cell::new(U);
store(&v_device_488,arg(args,0));
Ok(c.method(c.load("m_drivers_steelseries_sensei_raw_hid",super::m_drivers_steelseries_sensei_raw_hid::init,"SteelSeriesSenseiRawHidClient")?,S("isSupported"),&[v_device_488.get()])?)
}
// callback @ 273
fn v_callback_489(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_490=Cell::new(U);
store(&v_device_490,arg(args,0));
Ok(c.new_(c.load("m_drivers_steelseries_sensei_raw_hid",super::m_drivers_steelseries_sensei_raw_hid::init,"SteelSeriesSenseiRawHidClient")?,&[v_device_490.get()])?)
}
// callback @ 273
fn v_callback_491(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(D(6.0))
}
// callback @ 274
fn v_callback_492(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_493=Cell::new(U);
store(&v_device_493,arg(args,0));
Ok(c.method(c.load("m_drivers_glorious_hid",super::m_drivers_glorious_hid::init,"GloriousHidClient")?,S("isSupported"),&[v_device_493.get()])?)
}
// callback @ 274
fn v_callback_494(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_495=Cell::new(U);
store(&v_device_495,arg(args,0));
Ok(c.new_(c.load("m_drivers_glorious_hid",super::m_drivers_glorious_hid::init,"GloriousHidClient")?,&[v_device_495.get()])?)
}
// callback @ 274
fn v_callback_496(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(D(5.0))
}
// callback @ 275
fn v_callback_497(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_498=Cell::new(U);
store(&v_device_498,arg(args,0));
Ok(c.method(c.load("m_drivers_glorious_classic_hid",super::m_drivers_glorious_classic_hid::init,"GloriousClassicHidClient")?,S("isSupported"),&[v_device_498.get()])?)
}
// callback @ 275
fn v_callback_499(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_500=Cell::new(U);
store(&v_device_500,arg(args,0));
Ok(c.new_(c.load("m_drivers_glorious_classic_hid",super::m_drivers_glorious_classic_hid::init,"GloriousClassicHidClient")?,&[v_device_500.get()])?)
}
// callback @ 275
fn v_callback_501(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(D(5.0))
}
// callback @ 277
fn v_callback_502(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_503=Cell::new(U);
store(&v_device_503,arg(args,0));
Ok(c.method(c.load("m_drivers_glorious_core2_hid",super::m_drivers_glorious_core2_hid::init,"GloriousCore2HidClient")?,S("isSupported"),&[v_device_503.get()])?)
}
// callback @ 277
fn v_callback_504(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_505=Cell::new(U);
store(&v_device_505,arg(args,0));
Ok(c.new_(c.load("m_drivers_glorious_core2_hid",super::m_drivers_glorious_core2_hid::init,"GloriousCore2HidClient")?,&[v_device_505.get()])?)
}
// callback @ 277
fn v_callback_506(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(D(5.0))
}
// callback @ 280
fn v_callback_507(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_508=Cell::new(U);
store(&v_device_508,arg(args,0));
Ok(c.method(c.load("m_drivers_glorious_sinowealth_hid",super::m_drivers_glorious_sinowealth_hid::init,"GloriousSinowealthHidClient")?,S("isSupported"),&[v_device_508.get()])?)
}
// callback @ 280
fn v_callback_509(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_510=Cell::new(U);
store(&v_device_510,arg(args,0));
Ok(c.new_(c.load("m_drivers_glorious_sinowealth_hid",super::m_drivers_glorious_sinowealth_hid::init,"GloriousSinowealthHidClient")?,&[v_device_510.get()])?)
}
// callback @ 280
fn v_callback_511(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(D(5.0))
}
// callback @ 283
fn v_callback_512(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_513=Cell::new(U);
store(&v_device_513,arg(args,0));
Ok(c.method(c.load("m_drivers_glorious_model_i_hid",super::m_drivers_glorious_model_i_hid::init,"GloriousModelIHidClient")?,S("isSupported"),&[v_device_513.get()])?)
}
// callback @ 283
fn v_callback_514(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_515=Cell::new(U);
store(&v_device_515,arg(args,0));
Ok(c.new_(c.load("m_drivers_glorious_model_i_hid",super::m_drivers_glorious_model_i_hid::init,"GloriousModelIHidClient")?,&[v_device_515.get()])?)
}
// callback @ 283
fn v_callback_516(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(D(5.0))
}
// callback @ 284
fn v_callback_517(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_518=Cell::new(U);
store(&v_device_518,arg(args,0));
Ok(c.method(c.load("m_drivers_mchose_a5_gen1_hid",super::m_drivers_mchose_a5_gen1_hid::init,"MchoseA5ProMaxHidClient")?,S("isSupported"),&[v_device_518.get()])?)
}
// callback @ 284
fn v_callback_519(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_520=Cell::new(U);
store(&v_device_520,arg(args,0));
Ok(c.new_(c.load("m_drivers_mchose_a5_gen1_hid",super::m_drivers_mchose_a5_gen1_hid::init,"MchoseA5ProMaxHidClient")?,&[v_device_520.get()])?)
}
// callback @ 284
fn v_callback_521(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(D(8.0))
}
// callback @ 285
fn v_callback_522(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_523=Cell::new(U);
store(&v_device_523,arg(args,0));
Ok(c.method(c.load("m_drivers_mchose_hid",super::m_drivers_mchose_hid::init,"MchoseHidClient")?,S("isSupported"),&[v_device_523.get()])?)
}
// callback @ 285
fn v_callback_524(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_525=Cell::new(U);
store(&v_device_525,arg(args,0));
Ok(c.new_(c.load("m_drivers_mchose_hid",super::m_drivers_mchose_hid::init,"MchoseHidClient")?,&[v_device_525.get()])?)
}
// callback @ 285
fn v_callback_526(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(D(7.0))
}
// callback @ 286
fn v_callback_527(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_528=Cell::new(U);
store(&v_device_528,arg(args,0));
Ok(c.method(c.load("m_drivers_mchose_dock_hid",super::m_drivers_mchose_dock_hid::init,"MchoseDockHidClient")?,S("isSupported"),&[v_device_528.get()])?)
}
// callback @ 286
fn v_callback_529(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_530=Cell::new(U);
store(&v_device_530,arg(args,0));
Ok(c.new_(c.load("m_drivers_mchose_dock_hid",super::m_drivers_mchose_dock_hid::init,"MchoseDockHidClient")?,&[v_device_530.get()])?)
}
// callback @ 286
fn v_callback_531(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(D(7.0))
}
// callback @ 289
fn v_callback_532(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_533=Cell::new(U);
store(&v_device_533,arg(args,0));
Ok(c.method(c.load("m_drivers_mchose_v3_hid",super::m_drivers_mchose_v3_hid::init,"MchoseV3HidClient")?,S("isSupported"),&[v_device_533.get()])?)
}
// callback @ 289
fn v_callback_534(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_535=Cell::new(U);
store(&v_device_535,arg(args,0));
Ok(c.new_(c.load("m_drivers_mchose_v3_hid",super::m_drivers_mchose_v3_hid::init,"MchoseV3HidClient")?,&[v_device_535.get()])?)
}
// callback @ 289
fn v_callback_536(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(D(7.0))
}
// callback @ 290
fn v_callback_537(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_538=Cell::new(U);
store(&v_device_538,arg(args,0));
Ok(c.method(c.load("m_drivers_ksnake_hid",super::m_drivers_ksnake_hid::init,"KsnakeHidClient")?,S("isSupported"),&[v_device_538.get()])?)
}
// callback @ 290
fn v_callback_539(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_540=Cell::new(U);
store(&v_device_540,arg(args,0));
Ok(c.new_(c.load("m_drivers_ksnake_hid",super::m_drivers_ksnake_hid::init,"KsnakeHidClient")?,&[v_device_540.get()])?)
}
// callback @ 290
fn v_callback_541(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(D(5.0))
}
// callback @ 293
fn v_callback_542(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_543=Cell::new(U);
store(&v_device_543,arg(args,0));
Ok(c.method(c.load("m_drivers_ajazz_hid",super::m_drivers_ajazz_hid::init,"AjazzHidClient")?,S("isSupported"),&[v_device_543.get()])?)
}
// callback @ 293
fn v_callback_544(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_545=Cell::new(U);
store(&v_device_545,arg(args,0));
Ok(c.new_(c.load("m_drivers_ajazz_hid",super::m_drivers_ajazz_hid::init,"AjazzHidClient")?,&[v_device_545.get()])?)
}
// callback @ 293
fn v_callback_546(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(D(7.0))
}
// callback @ 294
fn v_callback_547(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_548=Cell::new(U);
store(&v_device_548,arg(args,0));
Ok(c.method(c.load("m_drivers_ajazz_aj200p_hid",super::m_drivers_ajazz_aj200p_hid::init,"AjazzAj200pHidClient")?,S("isSupported"),&[v_device_548.get()])?)
}
// callback @ 294
fn v_callback_549(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_550=Cell::new(U);
store(&v_device_550,arg(args,0));
Ok(c.new_(c.load("m_drivers_ajazz_aj200p_hid",super::m_drivers_ajazz_aj200p_hid::init,"AjazzAj200pHidClient")?,&[v_device_550.get()])?)
}
// callback @ 294
fn v_callback_551(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(D(7.0))
}
// callback @ 296
fn v_callback_552(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_553=Cell::new(U);
store(&v_device_553,arg(args,0));
Ok(c.method(c.load("m_drivers_ajazz_aj139_bluetooth_hid",super::m_drivers_ajazz_aj139_bluetooth_hid::init,"AjazzAj139BluetoothHidClient")?,S("isSupported"),&[v_device_553.get()])?)
}
// callback @ 296
fn v_callback_554(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_555=Cell::new(U);
store(&v_device_555,arg(args,0));
Ok(c.new_(c.load("m_drivers_ajazz_aj139_bluetooth_hid",super::m_drivers_ajazz_aj139_bluetooth_hid::init,"AjazzAj139BluetoothHidClient")?,&[v_device_555.get()])?)
}
// callback @ 296
fn v_callback_556(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(D(7.0))
}
// callback @ 297
fn v_callback_557(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_558=Cell::new(U);
store(&v_device_558,arg(args,0));
Ok(c.method(c.load("m_drivers_microsoft_hid",super::m_drivers_microsoft_hid::init,"MicrosoftHidClient")?,S("isSupported"),&[v_device_558.get()])?)
}
// callback @ 297
fn v_callback_559(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_560=Cell::new(U);
store(&v_device_560,arg(args,0));
Ok(c.new_(c.load("m_drivers_microsoft_hid",super::m_drivers_microsoft_hid::init,"MicrosoftHidClient")?,&[v_device_560.get()])?)
}
// callback @ 297
fn v_callback_561(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(D(5.0))
}
// callback @ 300
fn v_callback_562(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_563=Cell::new(U);
store(&v_device_563,arg(args,0));
Ok(c.method(c.load("m_drivers_incott_hid",super::m_drivers_incott_hid::init,"IncottHidClient")?,S("isSupported"),&[v_device_563.get()])?)
}
// callback @ 300
fn v_callback_564(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_565=Cell::new(U);
store(&v_device_565,arg(args,0));
Ok(c.new_(c.load("m_drivers_incott_hid",super::m_drivers_incott_hid::init,"IncottHidClient")?,&[v_device_565.get()])?)
}
// callback @ 300
fn v_callback_566(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(D(8.0))
}
// callback @ 301
fn v_callback_567(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_568=Cell::new(U);
store(&v_device_568,arg(args,0));
Ok(c.method(c.load("m_drivers_hyperx_hid",super::m_drivers_hyperx_hid::init,"HyperXHidClient")?,S("isSupported"),&[v_device_568.get()])?)
}
// callback @ 301
fn v_callback_569(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_570=Cell::new(U);
store(&v_device_570,arg(args,0));
Ok(c.new_(c.load("m_drivers_hyperx_hid",super::m_drivers_hyperx_hid::init,"HyperXHidClient")?,&[v_device_570.get()])?)
}
// callback @ 301
fn v_callback_571(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(D(5.0))
}
// callback @ 305
fn v_callback_572(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_573=Cell::new(U);
store(&v_device_573,arg(args,0));
Ok(c.method(c.load("m_drivers_hyperx_universal_hid",super::m_drivers_hyperx_universal_hid::init,"HyperXUniversalHidClient")?,S("isSupported"),&[v_device_573.get()])?)
}
// callback @ 305
fn v_callback_574(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_575=Cell::new(U);
store(&v_device_575,arg(args,0));
Ok(c.new_(c.load("m_drivers_hyperx_universal_hid",super::m_drivers_hyperx_universal_hid::init,"HyperXUniversalHidClient")?,&[v_device_575.get()])?)
}
// callback @ 305
fn v_callback_576(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(D(7.0))
}
// callback @ 306
fn v_callback_577(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_578=Cell::new(U);
store(&v_device_578,arg(args,0));
Ok(c.method(c.load("m_drivers_ryunix_kyu_pro_mx1_hid",super::m_drivers_ryunix_kyu_pro_mx1_hid::init,"KyuProMx1Client")?,S("isSupported"),&[v_device_578.get()])?)
}
// callback @ 306
fn v_callback_579(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_580=Cell::new(U);
store(&v_device_580,arg(args,0));
Ok(c.new_(c.load("m_drivers_ryunix_kyu_pro_mx1_hid",super::m_drivers_ryunix_kyu_pro_mx1_hid::init,"KyuProMx1Client")?,&[v_device_580.get()])?)
}
// callback @ 306
fn v_callback_581(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(D(7.0))
}
// callback @ 309
fn v_callback_582(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_583=Cell::new(U);
store(&v_device_583,arg(args,0));
Ok(c.method(c.load("m_drivers_amkette_xs_hid",super::m_drivers_amkette_xs_hid::init,"AmketteXsHidClient")?,S("isSupported"),&[v_device_583.get()])?)
}
// callback @ 309
fn v_callback_584(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_585=Cell::new(U);
store(&v_device_585,arg(args,0));
Ok(c.new_(c.load("m_drivers_amkette_xs_hid",super::m_drivers_amkette_xs_hid::init,"AmketteXsHidClient")?,&[v_device_585.get()])?)
}
// callback @ 309
fn v_callback_586(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(D(7.0))
}
// callback @ 311
fn v_callback_587(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_588=Cell::new(U);
store(&v_device_588,arg(args,0));
Ok(c.method(c.load("m_drivers_amkette_xs_flow_hid",super::m_drivers_amkette_xs_flow_hid::init,"AmketteXsFlowHidClient")?,S("isSupported"),&[v_device_588.get()])?)
}
// callback @ 311
fn v_callback_589(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_590=Cell::new(U);
store(&v_device_590,arg(args,0));
Ok(c.new_(c.load("m_drivers_amkette_xs_flow_hid",super::m_drivers_amkette_xs_flow_hid::init,"AmketteXsFlowHidClient")?,&[v_device_590.get()])?)
}
// callback @ 311
fn v_callback_591(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(D(7.0))
}
// callback @ 313
fn v_callback_592(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_593=Cell::new(U);
store(&v_device_593,arg(args,0));
Ok(c.method(c.load("m_drivers_rapoo_vt2_hid",super::m_drivers_rapoo_vt2_hid::init,"RapooVt2HidClient")?,S("isSupported"),&[v_device_593.get()])?)
}
// callback @ 313
fn v_callback_594(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_595=Cell::new(U);
store(&v_device_595,arg(args,0));
Ok(c.new_(c.load("m_drivers_rapoo_vt2_hid",super::m_drivers_rapoo_vt2_hid::init,"RapooVt2HidClient")?,&[v_device_595.get()])?)
}
// callback @ 313
fn v_callback_596(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(D(7.0))
}
// callback @ 314
fn v_callback_597(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_598=Cell::new(U);
store(&v_device_598,arg(args,0));
Ok(c.method(c.load("m_drivers_rapoo_hid",super::m_drivers_rapoo_hid::init,"RapooHidClient")?,S("isSupported"),&[v_device_598.get()])?)
}
// callback @ 314
fn v_callback_599(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_600=Cell::new(U);
store(&v_device_600,arg(args,0));
Ok(c.new_(c.load("m_drivers_rapoo_hid",super::m_drivers_rapoo_hid::init,"RapooHidClient")?,&[v_device_600.get()])?)
}
// callback @ 314
fn v_callback_601(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(D(7.0))
}
// callback @ 315
fn v_callback_602(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_603=Cell::new(U);
store(&v_device_603,arg(args,0));
Ok(c.method(c.load("m_drivers_coolermaster_hid",super::m_drivers_coolermaster_hid::init,"CoolerMasterHidClient")?,S("isSupported"),&[v_device_603.get()])?)
}
// callback @ 315
fn v_callback_604(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_605=Cell::new(U);
store(&v_device_605,arg(args,0));
Ok(c.new_(c.load("m_drivers_coolermaster_hid",super::m_drivers_coolermaster_hid::init,"CoolerMasterHidClient")?,&[v_device_605.get()])?)
}
// callback @ 315
fn v_callback_606(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(D(7.0))
}
// callback @ 317
fn v_callback_607(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_608=Cell::new(U);
store(&v_device_608,arg(args,0));
Ok(c.method(c.load("m_drivers_coolermaster_mm712_hid",super::m_drivers_coolermaster_mm712_hid::init,"CoolerMasterMm712HidClient")?,S("isSupported"),&[v_device_608.get()])?)
}
// callback @ 317
fn v_callback_609(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_610=Cell::new(U);
store(&v_device_610,arg(args,0));
Ok(c.new_(c.load("m_drivers_coolermaster_mm712_hid",super::m_drivers_coolermaster_mm712_hid::init,"CoolerMasterMm712HidClient")?,&[v_device_610.get()])?)
}
// callback @ 317
fn v_callback_611(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(D(7.0))
}
// callback @ 318
fn v_callback_612(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_613=Cell::new(U);
store(&v_device_613,arg(args,0));
Ok(c.method(c.load("m_drivers_ajazz_ak820_hid",super::m_drivers_ajazz_ak820_hid::init,"AjazzAk820HidClient")?,S("isSupported"),&[v_device_613.get()])?)
}
// callback @ 318
fn v_callback_614(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_615=Cell::new(U);
store(&v_device_615,arg(args,0));
Ok(c.new_(c.load("m_drivers_ajazz_ak820_hid",super::m_drivers_ajazz_ak820_hid::init,"AjazzAk820HidClient")?,&[v_device_615.get()])?)
}
// callback @ 318
fn v_callback_616(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(D(7.0))
}
// callback @ 323
fn v_callback_617(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_618=Cell::new(U);
store(&v_device_618,arg(args,0));
Ok(c.method(c.load("m_drivers_hitscan_xvi_hid",super::m_drivers_hitscan_xvi_hid::init,"HitscanXviHidClient")?,S("isSupported"),&[v_device_618.get()])?)
}
// callback @ 323
fn v_callback_619(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_620=Cell::new(U);
store(&v_device_620,arg(args,0));
Ok(c.new_(c.load("m_drivers_hitscan_xvi_hid",super::m_drivers_hitscan_xvi_hid::init,"HitscanXviHidClient")?,&[v_device_620.get()])?)
}
// callback @ 323
fn v_callback_621(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(D(10.0))
}
// callback @ 324
fn v_callback_622(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_623=Cell::new(U);
store(&v_device_623,arg(args,0));
Ok(c.method(c.load("m_drivers_hitscan_hid",super::m_drivers_hitscan_hid::init,"HitscanHidClient")?,S("isSupported"),&[v_device_623.get()])?)
}
// callback @ 324
fn v_callback_624(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_625=Cell::new(U);
store(&v_device_625,arg(args,0));
Ok(c.new_(c.load("m_drivers_hitscan_hid",super::m_drivers_hitscan_hid::init,"HitscanHidClient")?,&[v_device_625.get()])?)
}
// callback @ 324
fn v_callback_626(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(D(7.0))
}
// callback @ 328
fn v_callback_627(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_628=Cell::new(U);
store(&v_device_628,arg(args,0));
Ok(c.method(c.load("m_drivers_roccat_hid",super::m_drivers_roccat_hid::init,"RoccatHidClient")?,S("isSupported"),&[v_device_628.get()])?)
}
// callback @ 328
fn v_callback_629(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_630=Cell::new(U);
store(&v_device_630,arg(args,0));
Ok(c.new_(c.load("m_drivers_roccat_hid",super::m_drivers_roccat_hid::init,"RoccatHidClient")?,&[v_device_630.get()])?)
}
// callback @ 328
fn v_callback_631(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(D(6.0))
}
// callback @ 332
fn v_callback_632(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_633=Cell::new(U);
store(&v_device_633,arg(args,0));
Ok(c.method(c.load("m_drivers_roccat_kone_xp_hid",super::m_drivers_roccat_kone_xp_hid::init,"RoccatKoneXpHidClient")?,S("isSupported"),&[v_device_633.get()])?)
}
// callback @ 332
fn v_callback_634(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_635=Cell::new(U);
store(&v_device_635,arg(args,0));
Ok(c.new_(c.load("m_drivers_roccat_kone_xp_hid",super::m_drivers_roccat_kone_xp_hid::init,"RoccatKoneXpHidClient")?,&[v_device_635.get()])?)
}
// callback @ 332
fn v_callback_636(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(D(6.0))
}
// callback @ 336
fn v_callback_637(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_638=Cell::new(U);
store(&v_device_638,arg(args,0));
Ok(c.method(c.load("m_drivers_thermaltake_hid",super::m_drivers_thermaltake_hid::init,"ThermaltakeHidClient")?,S("isSupported"),&[v_device_638.get()])?)
}
// callback @ 336
fn v_callback_639(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_640=Cell::new(U);
store(&v_device_640,arg(args,0));
Ok(c.new_(c.load("m_drivers_thermaltake_hid",super::m_drivers_thermaltake_hid::init,"ThermaltakeHidClient")?,&[v_device_640.get()])?)
}
// callback @ 336
fn v_callback_641(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_642=Cell::new(U);
store(&v_device_642,arg(args,0));
Ok(c.get(c.load("m_drivers_registry",super::m_drivers_registry::init,"THERMALTAKE_CHANNEL_SCORE")?,{let left=c.call(c.load("m_drivers_thermaltake_hid",super::m_drivers_thermaltake_hid::init,"thermaltakeChannel")?,U,&[v_device_642.get()])?;if left.nil(){S("none")}else{left}})?)
}
// callback @ 339
fn v_callback_643(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_644=Cell::new(U);
store(&v_device_644,arg(args,0));
Ok(c.method(c.load("m_drivers_instant_a825_hid",super::m_drivers_instant_a825_hid::init,"InstantA825HidClient")?,S("isSupported"),&[v_device_644.get()])?)
}
// callback @ 339
fn v_callback_645(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_646=Cell::new(U);
store(&v_device_646,arg(args,0));
Ok(c.new_(c.load("m_drivers_instant_a825_hid",super::m_drivers_instant_a825_hid::init,"InstantA825HidClient")?,&[v_device_646.get()])?)
}
// callback @ 339
fn v_callback_647(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(D(7.0))
}
// callback @ 344
fn v_callback_648(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_649=Cell::new(U);
store(&v_device_649,arg(args,0));
Ok(c.method(c.load("m_drivers_xiaomi_hid",super::m_drivers_xiaomi_hid::init,"XiaomiHidClient")?,S("isSupported"),&[v_device_649.get()])?)
}
// callback @ 344
fn v_callback_650(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_651=Cell::new(U);
store(&v_device_651,arg(args,0));
Ok(c.new_(c.load("m_drivers_xiaomi_hid",super::m_drivers_xiaomi_hid::init,"XiaomiHidClient")?,&[v_device_651.get()])?)
}
// callback @ 344
fn v_callback_652(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(D(7.0))
}
// callback @ 346
fn v_callback_653(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_654=Cell::new(U);
store(&v_device_654,arg(args,0));
Ok(c.method(c.load("m_drivers_huawei_hid",super::m_drivers_huawei_hid::init,"HuaweiHidClient")?,S("isSupported"),&[v_device_654.get()])?)
}
// callback @ 346
fn v_callback_655(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_656=Cell::new(U);
store(&v_device_656,arg(args,0));
Ok(c.new_(c.load("m_drivers_huawei_hid",super::m_drivers_huawei_hid::init,"HuaweiHidClient")?,&[v_device_656.get()])?)
}
// callback @ 346
fn v_callback_657(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(D(7.0))
}
// callback @ 351
fn v_callback_658(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_659=Cell::new(U);
store(&v_device_659,arg(args,0));
Ok(c.method(c.load("m_drivers_hecate_g3m_pro_hid",super::m_drivers_hecate_g3m_pro_hid::init,"HecateG3mProHidClient")?,S("isSupported"),&[v_device_659.get()])?)
}
// callback @ 351
fn v_callback_660(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_661=Cell::new(U);
store(&v_device_661,arg(args,0));
Ok(c.new_(c.load("m_drivers_hecate_g3m_pro_hid",super::m_drivers_hecate_g3m_pro_hid::init,"HecateG3mProHidClient")?,&[v_device_661.get()])?)
}
// callback @ 351
fn v_callback_662(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(D(7.0))
}
// callback @ 352
fn v_callback_663(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_664=Cell::new(U);
store(&v_device_664,arg(args,0));
Ok(c.method(c.load("m_drivers_a4tech_a4tech_hid",super::m_drivers_a4tech_a4tech_hid::init,"A4techHidClient")?,S("isSupported"),&[v_device_664.get()])?)
}
// callback @ 352
fn v_callback_665(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_666=Cell::new(U);
store(&v_device_666,arg(args,0));
Ok(c.new_(c.load("m_drivers_a4tech_a4tech_hid",super::m_drivers_a4tech_a4tech_hid::init,"A4techHidClient")?,&[v_device_666.get()])?)
}
// callback @ 352
fn v_callback_667(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(D(6.0))
}
// callback @ 353
fn v_callback_668(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_669=Cell::new(U);
store(&v_device_669,arg(args,0));
Ok(c.method(c.load("m_drivers_bloody_hid",super::m_drivers_bloody_hid::init,"BloodyHidClient")?,S("isSupported"),&[v_device_669.get()])?)
}
// callback @ 353
fn v_callback_670(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_671=Cell::new(U);
store(&v_device_671,arg(args,0));
Ok(c.new_(c.load("m_drivers_bloody_hid",super::m_drivers_bloody_hid::init,"BloodyHidClient")?,&[v_device_671.get()])?)
}
// callback @ 353
fn v_callback_672(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(D(8.0))
}
