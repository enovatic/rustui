// @generated par tools/codegen/tw-tables.mjs depuis le paquet npm cn (MIT, shadcn), compatible tailwind-merge (MIT, Dany Castillo). Ne pas modifier.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum V {
    Any,
    AnyNonArbitrary,
    ArbitraryFamilyName,
    ArbitraryImage,
    ArbitraryLength,
    ArbitraryNumber,
    ArbitraryPosition,
    ArbitraryShadow,
    ArbitrarySize,
    ArbitraryValue,
    ArbitraryVariable,
    ArbitraryVariableFamilyName,
    ArbitraryVariableImage,
    ArbitraryVariableLength,
    ArbitraryVariablePosition,
    ArbitraryVariableShadow,
    ArbitraryVariableSize,
    ArbitraryVariableWeight,
    ArbitraryWeight,
    Fraction,
    Integer,
    NamedContainerQuery,
    Number,
    Percent,
    TshirtSize,
}

pub struct Node {
    pub next: &'static [(&'static str, u16)],
    pub validators: &'static [(V, u16)],
    pub group: u16,
}

pub const NONE: u16 = u16::MAX;

#[rustfmt::skip]
pub static NODES: &[Node] = &[
    Node { next: &[("@container", 6), ("absolute", 139), ("accent", 1175), ("align", 699), ("animate", 1091), ("antialiased", 591), ("appearance", 1176), ("aspect", 1), ("auto", 247), ("backdrop", 1046), ("backface", 1097), ("basis", 199), ("bg", 731), ("block", 41), ("blur", 1033), ("border", 840), ("bottom", 186), ("box", 35), ("break", 11), ("brightness", 1035), ("capitalize", 687), ("caption", 1070), ("caret", 1179), ("clear", 77), ("col", 222), ("collapse", 196), ("columns", 9), ("contain", 1361), ("container", 5), ("content", 294), ("contents", 62), ("contrast", 1036), ("cursor", 1188), ("decoration", 674), ("delay", 1090), ("diagonal", 633), ("divide", 851), ("drop", 1037), ("duration", 1082), ("ease", 1084), ("end", 166), ("field", 1245), ("fill", 1352), ("filter", 1031), ("fixed", 138), ("flex", 44), ("float", 71), ("flow", 58), ("font", 596), ("forced", 1356), ("from", 792), ("gap", 260), ("grayscale", 1040), ("grid", 60), ("grow", 213), ("h", 542), ("hidden", 65), ("hue", 1041), ("hyphens", 726), ("indent", 696), ("inline", 42), ("inset", 142), ("invert", 1043), ("invisible", 195), ("isolate", 84), ("isolation", 85), ("italic", 594), ("items", 306), ("justify", 266), ("leading", 647), ("left", 190), ("line", 644), ("lining", 625), ("list", 63), ("lowercase", 686), ("m", 375), ("mask", 930), ("max", 450), ("mb", 402), ("mbe", 393), ("mbs", 390), ("me", 387), ("min", 438), ("mix", 888), ("ml", 405), ("mr", 399), ("ms", 384), ("mt", 396), ("mx", 378), ("my", 381), ("no", 672), ("normal", 620), ("not", 68), ("object", 87), ("oldstyle", 627), ("opacity", 887), ("order", 215), ("ordinal", 622), ("origin", 1145), ("outline", 868), ("overflow", 107), ("overline", 670), ("overscroll", 125), ("p", 353), ("pb", 371), ("pbe", 365), ("pbs", 363), ("pe", 361), ("perspective", 1100), ("pl", 373), ("place", 325), ("placeholder", 668), ("pointer", 1249), ("pr", 369), ("proportional", 629), ("ps", 359), ("pt", 367), ("px", 355), ("py", 357), ("relative", 140), ("resize", 1253), ("right", 182), ("ring", 881), ("rotate", 1121), ("rounded", 795), ("row", 233), ("saturate", 1044), ("scale", 1129), ("scheme", 1180), ("scroll", 1257), ("scrollbar", 1260), ("select", 1341), ("self", 315), ("sepia", 1045), ("shadow", 876), ("shrink", 214), ("size", 415), ("skew", 1138), ("slashed", 623), ("snap", 1314), ("space", 408), ("sr", 66), ("stacked", 635), ("start", 158), ("static", 137), ("sticky", 141), ("stroke", 1354), ("subpixel", 592), ("tab", 698), ("table", 46), ("tabular", 631), ("text", 589), ("to", 794), ("top", 178), ("touch", 1328), ("tracking", 637), ("transform", 1141), ("transition", 1073), ("translate", 1161), ("truncate", 689), ("underline", 669), ("uppercase", 685), ("via", 793), ("visible", 194), ("w", 497), ("whitespace", 709), ("will", 1346), ("wrap", 721), ("z", 197), ("zoom", 1174)], validators: &[(V::NamedContainerQuery, 3)], group: NONE },
    Node { next: &[("auto", 2), ("square", 3), ("video", 4)], validators: &[(V::Fraction, 0), (V::ArbitraryValue, 0), (V::ArbitraryVariable, 0)], group: NONE },
    Node { next: &[], validators: &[], group: 0 },
    Node { next: &[], validators: &[], group: 0 },
    Node { next: &[], validators: &[], group: 0 },
    Node { next: &[], validators: &[], group: 1 },
    Node { next: &[("normal", 7), ("size", 8)], validators: &[(V::ArbitraryVariable, 2), (V::ArbitraryValue, 2)], group: 2 },
    Node { next: &[], validators: &[], group: 2 },
    Node { next: &[], validators: &[], group: 2 },
    Node { next: &[("auto", 10)], validators: &[(V::Number, 4), (V::ArbitraryValue, 4), (V::ArbitraryVariable, 4), (V::TshirtSize, 4)], group: NONE },
    Node { next: &[], validators: &[], group: 4 },
    Node { next: &[("after", 12), ("all", 719), ("before", 21), ("inside", 30), ("keep", 720), ("normal", 717), ("words", 718)], validators: &[], group: NONE },
    Node { next: &[("all", 15), ("auto", 13), ("avoid", 14), ("column", 20), ("left", 18), ("page", 17), ("right", 19)], validators: &[], group: NONE },
    Node { next: &[], validators: &[], group: 5 },
    Node { next: &[("page", 16)], validators: &[], group: 5 },
    Node { next: &[], validators: &[], group: 5 },
    Node { next: &[], validators: &[], group: 5 },
    Node { next: &[], validators: &[], group: 5 },
    Node { next: &[], validators: &[], group: 5 },
    Node { next: &[], validators: &[], group: 5 },
    Node { next: &[], validators: &[], group: 5 },
    Node { next: &[("all", 24), ("auto", 22), ("avoid", 23), ("column", 29), ("left", 27), ("page", 26), ("right", 28)], validators: &[], group: NONE },
    Node { next: &[], validators: &[], group: 6 },
    Node { next: &[("page", 25)], validators: &[], group: 6 },
    Node { next: &[], validators: &[], group: 6 },
    Node { next: &[], validators: &[], group: 6 },
    Node { next: &[], validators: &[], group: 6 },
    Node { next: &[], validators: &[], group: 6 },
    Node { next: &[], validators: &[], group: 6 },
    Node { next: &[], validators: &[], group: 6 },
    Node { next: &[("auto", 31), ("avoid", 32)], validators: &[], group: NONE },
    Node { next: &[], validators: &[], group: 7 },
    Node { next: &[("column", 34), ("page", 33)], validators: &[], group: 7 },
    Node { next: &[], validators: &[], group: 7 },
    Node { next: &[], validators: &[], group: 7 },
    Node { next: &[("border", 39), ("content", 40), ("decoration", 36)], validators: &[], group: NONE },
    Node { next: &[("clone", 38), ("slice", 37)], validators: &[], group: NONE },
    Node { next: &[], validators: &[], group: 8 },
    Node { next: &[], validators: &[], group: 8 },
    Node { next: &[], validators: &[], group: 9 },
    Node { next: &[], validators: &[], group: 9 },
    Node { next: &[("auto", 462), ("dvh", 466), ("fit", 471), ("full", 464), ("lh", 465), ("lvh", 467), ("max", 470), ("min", 469), ("px", 472), ("screen", 463), ("svh", 468)], validators: &[(V::Fraction, 97), (V::ArbitraryVariable, 97), (V::ArbitraryValue, 97), (V::Number, 97)], group: 10 },
    Node { next: &[("auto", 428), ("block", 43), ("dvw", 431), ("fit", 436), ("flex", 45), ("full", 430), ("grid", 61), ("lvw", 432), ("max", 435), ("min", 434), ("px", 437), ("screen", 429), ("svw", 433), ("table", 47)], validators: &[(V::TshirtSize, 94), (V::Fraction, 94), (V::ArbitraryVariable, 94), (V::ArbitraryValue, 94), (V::Number, 94)], group: 10 },
    Node { next: &[], validators: &[], group: 10 },
    Node { next: &[("auto", 210), ("col", 205), ("initial", 211), ("none", 212), ("nowrap", 207), ("row", 203), ("wrap", 208)], validators: &[(V::Number, 40), (V::Fraction, 40), (V::ArbitraryValue, 40)], group: 10 },
    Node { next: &[], validators: &[], group: 10 },
    Node { next: &[("auto", 1068), ("caption", 48), ("cell", 49), ("column", 50), ("fixed", 1069), ("footer", 52), ("header", 54), ("row", 56)], validators: &[], group: 10 },
    Node { next: &[], validators: &[], group: 10 },
    Node { next: &[], validators: &[], group: 10 },
    Node { next: &[], validators: &[], group: 10 },
    Node { next: &[("group", 51)], validators: &[], group: 10 },
    Node { next: &[], validators: &[], group: 10 },
    Node { next: &[("group", 53)], validators: &[], group: NONE },
    Node { next: &[], validators: &[], group: 10 },
    Node { next: &[("group", 55)], validators: &[], group: NONE },
    Node { next: &[], validators: &[], group: 10 },
    Node { next: &[("group", 57)], validators: &[], group: 10 },
    Node { next: &[], validators: &[], group: 10 },
    Node { next: &[("root", 59)], validators: &[], group: NONE },
    Node { next: &[], validators: &[], group: 10 },
    Node { next: &[("cols", 219), ("flow", 241), ("rows", 230)], validators: &[], group: 10 },
    Node { next: &[], validators: &[], group: 10 },
    Node { next: &[], validators: &[], group: 10 },
    Node { next: &[("decimal", 660), ("disc", 659), ("image", 655), ("inside", 657), ("item", 64), ("none", 661), ("outside", 658)], validators: &[(V::ArbitraryVariable, 124), (V::ArbitraryValue, 124)], group: NONE },
    Node { next: &[], validators: &[], group: 10 },
    Node { next: &[], validators: &[], group: 10 },
    Node { next: &[("only", 67)], validators: &[], group: NONE },
    Node { next: &[], validators: &[], group: 11 },
    Node { next: &[("italic", 595), ("sr", 69)], validators: &[], group: NONE },
    Node { next: &[("only", 70)], validators: &[], group: NONE },
    Node { next: &[], validators: &[], group: 11 },
    Node { next: &[("end", 76), ("left", 73), ("none", 74), ("right", 72), ("start", 75)], validators: &[], group: NONE },
    Node { next: &[], validators: &[], group: 12 },
    Node { next: &[], validators: &[], group: 12 },
    Node { next: &[], validators: &[], group: 12 },
    Node { next: &[], validators: &[], group: 12 },
    Node { next: &[], validators: &[], group: 12 },
    Node { next: &[("both", 80), ("end", 83), ("left", 78), ("none", 81), ("right", 79), ("start", 82)], validators: &[], group: NONE },
    Node { next: &[], validators: &[], group: 13 },
    Node { next: &[], validators: &[], group: 13 },
    Node { next: &[], validators: &[], group: 13 },
    Node { next: &[], validators: &[], group: 13 },
    Node { next: &[], validators: &[], group: 13 },
    Node { next: &[], validators: &[], group: 13 },
    Node { next: &[], validators: &[], group: 14 },
    Node { next: &[("auto", 86)], validators: &[], group: NONE },
    Node { next: &[], validators: &[], group: 14 },
    Node { next: &[("bottom", 96), ("center", 94), ("contain", 88), ("cover", 89), ("fill", 90), ("left", 97), ("none", 91), ("right", 98), ("scale", 92), ("top", 95)], validators: &[(V::ArbitraryVariable, 16), (V::ArbitraryValue, 16)], group: NONE },
    Node { next: &[], validators: &[], group: 15 },
    Node { next: &[], validators: &[], group: 15 },
    Node { next: &[], validators: &[], group: 15 },
    Node { next: &[], validators: &[], group: 15 },
    Node { next: &[("down", 93)], validators: &[], group: NONE },
    Node { next: &[], validators: &[], group: 15 },
    Node { next: &[], validators: &[], group: 16 },
    Node { next: &[("left", 99), ("right", 101)], validators: &[], group: 16 },
    Node { next: &[("left", 105), ("right", 103)], validators: &[], group: 16 },
    Node { next: &[("bottom", 106), ("top", 100)], validators: &[], group: 16 },
    Node { next: &[("bottom", 104), ("top", 102)], validators: &[], group: 16 },
    Node { next: &[], validators: &[], group: 16 },
    Node { next: &[], validators: &[], group: 16 },
    Node { next: &[], validators: &[], group: 16 },
    Node { next: &[], validators: &[], group: 16 },
    Node { next: &[], validators: &[], group: 16 },
    Node { next: &[], validators: &[], group: 16 },
    Node { next: &[], validators: &[], group: 16 },
    Node { next: &[], validators: &[], group: 16 },
    Node { next: &[("auto", 108), ("clip", 110), ("hidden", 109), ("scroll", 112), ("visible", 111), ("x", 113), ("y", 119)], validators: &[], group: NONE },
    Node { next: &[], validators: &[], group: 17 },
    Node { next: &[], validators: &[], group: 17 },
    Node { next: &[], validators: &[], group: 17 },
    Node { next: &[], validators: &[], group: 17 },
    Node { next: &[], validators: &[], group: 17 },
    Node { next: &[("auto", 114), ("clip", 116), ("hidden", 115), ("scroll", 118), ("visible", 117)], validators: &[], group: NONE },
    Node { next: &[], validators: &[], group: 18 },
    Node { next: &[], validators: &[], group: 18 },
    Node { next: &[], validators: &[], group: 18 },
    Node { next: &[], validators: &[], group: 18 },
    Node { next: &[], validators: &[], group: 18 },
    Node { next: &[("auto", 120), ("clip", 122), ("hidden", 121), ("scroll", 124), ("visible", 123)], validators: &[], group: NONE },
    Node { next: &[], validators: &[], group: 19 },
    Node { next: &[], validators: &[], group: 19 },
    Node { next: &[], validators: &[], group: 19 },
    Node { next: &[], validators: &[], group: 19 },
    Node { next: &[], validators: &[], group: 19 },
    Node { next: &[("auto", 126), ("contain", 127), ("none", 128), ("x", 129), ("y", 133)], validators: &[], group: NONE },
    Node { next: &[], validators: &[], group: 20 },
    Node { next: &[], validators: &[], group: 20 },
    Node { next: &[], validators: &[], group: 20 },
    Node { next: &[("auto", 130), ("contain", 131), ("none", 132)], validators: &[], group: NONE },
    Node { next: &[], validators: &[], group: 21 },
    Node { next: &[], validators: &[], group: 21 },
    Node { next: &[], validators: &[], group: 21 },
    Node { next: &[("auto", 134), ("contain", 135), ("none", 136)], validators: &[], group: NONE },
    Node { next: &[], validators: &[], group: 22 },
    Node { next: &[], validators: &[], group: 22 },
    Node { next: &[], validators: &[], group: 22 },
    Node { next: &[], validators: &[], group: 23 },
    Node { next: &[], validators: &[], group: 23 },
    Node { next: &[], validators: &[], group: 23 },
    Node { next: &[], validators: &[], group: 23 },
    Node { next: &[], validators: &[], group: 23 },
    Node { next: &[("auto", 144), ("be", 174), ("bs", 170), ("e", 162), ("full", 143), ("px", 145), ("ring", 884), ("s", 154), ("shadow", 879), ("x", 146), ("y", 150)], validators: &[(V::Fraction, 24), (V::ArbitraryVariable, 24), (V::ArbitraryValue, 24), (V::Number, 24)], group: NONE },
    Node { next: &[], validators: &[], group: 24 },
    Node { next: &[], validators: &[], group: 24 },
    Node { next: &[], validators: &[], group: 24 },
    Node { next: &[("auto", 148), ("full", 147), ("px", 149)], validators: &[(V::Fraction, 25), (V::ArbitraryVariable, 25), (V::ArbitraryValue, 25), (V::Number, 25)], group: NONE },
    Node { next: &[], validators: &[], group: 25 },
    Node { next: &[], validators: &[], group: 25 },
    Node { next: &[], validators: &[], group: 25 },
    Node { next: &[("auto", 152), ("full", 151), ("px", 153)], validators: &[(V::Fraction, 26), (V::ArbitraryVariable, 26), (V::ArbitraryValue, 26), (V::Number, 26)], group: NONE },
    Node { next: &[], validators: &[], group: 26 },
    Node { next: &[], validators: &[], group: 26 },
    Node { next: &[], validators: &[], group: 26 },
    Node { next: &[("auto", 156), ("full", 155), ("px", 157)], validators: &[(V::Fraction, 27), (V::ArbitraryVariable, 27), (V::ArbitraryValue, 27), (V::Number, 27)], group: NONE },
    Node { next: &[], validators: &[], group: 27 },
    Node { next: &[], validators: &[], group: 27 },
    Node { next: &[], validators: &[], group: 27 },
    Node { next: &[("auto", 160), ("full", 159), ("px", 161)], validators: &[(V::Fraction, 27), (V::ArbitraryVariable, 27), (V::ArbitraryValue, 27), (V::Number, 27)], group: NONE },
    Node { next: &[], validators: &[], group: 27 },
    Node { next: &[], validators: &[], group: 27 },
    Node { next: &[], validators: &[], group: 27 },
    Node { next: &[("auto", 164), ("full", 163), ("px", 165)], validators: &[(V::Fraction, 28), (V::ArbitraryVariable, 28), (V::ArbitraryValue, 28), (V::Number, 28)], group: NONE },
    Node { next: &[], validators: &[], group: 28 },
    Node { next: &[], validators: &[], group: 28 },
    Node { next: &[], validators: &[], group: 28 },
    Node { next: &[("auto", 168), ("full", 167), ("px", 169)], validators: &[(V::Fraction, 28), (V::ArbitraryVariable, 28), (V::ArbitraryValue, 28), (V::Number, 28)], group: NONE },
    Node { next: &[], validators: &[], group: 28 },
    Node { next: &[], validators: &[], group: 28 },
    Node { next: &[], validators: &[], group: 28 },
    Node { next: &[("auto", 172), ("full", 171), ("px", 173)], validators: &[(V::Fraction, 29), (V::ArbitraryVariable, 29), (V::ArbitraryValue, 29), (V::Number, 29)], group: NONE },
    Node { next: &[], validators: &[], group: 29 },
    Node { next: &[], validators: &[], group: 29 },
    Node { next: &[], validators: &[], group: 29 },
    Node { next: &[("auto", 176), ("full", 175), ("px", 177)], validators: &[(V::Fraction, 30), (V::ArbitraryVariable, 30), (V::ArbitraryValue, 30), (V::Number, 30)], group: NONE },
    Node { next: &[], validators: &[], group: 30 },
    Node { next: &[], validators: &[], group: 30 },
    Node { next: &[], validators: &[], group: 30 },
    Node { next: &[("auto", 180), ("full", 179), ("px", 181)], validators: &[(V::Fraction, 31), (V::ArbitraryVariable, 31), (V::ArbitraryValue, 31), (V::Number, 31)], group: NONE },
    Node { next: &[], validators: &[], group: 31 },
    Node { next: &[], validators: &[], group: 31 },
    Node { next: &[], validators: &[], group: 31 },
    Node { next: &[("auto", 184), ("full", 183), ("px", 185)], validators: &[(V::Fraction, 32), (V::ArbitraryVariable, 32), (V::ArbitraryValue, 32), (V::Number, 32)], group: NONE },
    Node { next: &[], validators: &[], group: 32 },
    Node { next: &[], validators: &[], group: 32 },
    Node { next: &[], validators: &[], group: 32 },
    Node { next: &[("auto", 188), ("full", 187), ("px", 189)], validators: &[(V::Fraction, 33), (V::ArbitraryVariable, 33), (V::ArbitraryValue, 33), (V::Number, 33)], group: NONE },
    Node { next: &[], validators: &[], group: 33 },
    Node { next: &[], validators: &[], group: 33 },
    Node { next: &[], validators: &[], group: 33 },
    Node { next: &[("auto", 192), ("full", 191), ("px", 193)], validators: &[(V::Fraction, 34), (V::ArbitraryVariable, 34), (V::ArbitraryValue, 34), (V::Number, 34)], group: NONE },
    Node { next: &[], validators: &[], group: 34 },
    Node { next: &[], validators: &[], group: 34 },
    Node { next: &[], validators: &[], group: 34 },
    Node { next: &[], validators: &[], group: 35 },
    Node { next: &[], validators: &[], group: 35 },
    Node { next: &[], validators: &[], group: 35 },
    Node { next: &[("auto", 198)], validators: &[(V::Integer, 36), (V::ArbitraryVariable, 36), (V::ArbitraryValue, 36)], group: NONE },
    Node { next: &[], validators: &[], group: 36 },
    Node { next: &[("auto", 201), ("full", 200), ("px", 202)], validators: &[(V::Fraction, 37), (V::TshirtSize, 37), (V::ArbitraryVariable, 37), (V::ArbitraryValue, 37), (V::Number, 37)], group: NONE },
    Node { next: &[], validators: &[], group: 37 },
    Node { next: &[], validators: &[], group: 37 },
    Node { next: &[], validators: &[], group: 37 },
    Node { next: &[("reverse", 204)], validators: &[], group: 38 },
    Node { next: &[], validators: &[], group: 38 },
    Node { next: &[("reverse", 206)], validators: &[], group: 38 },
    Node { next: &[], validators: &[], group: 38 },
    Node { next: &[], validators: &[], group: 39 },
    Node { next: &[("reverse", 209)], validators: &[], group: 39 },
    Node { next: &[], validators: &[], group: 39 },
    Node { next: &[], validators: &[], group: 40 },
    Node { next: &[], validators: &[], group: 40 },
    Node { next: &[], validators: &[], group: 40 },
    Node { next: &[], validators: &[(V::Number, 41), (V::ArbitraryVariable, 41), (V::ArbitraryValue, 41)], group: 41 },
    Node { next: &[], validators: &[(V::Number, 42), (V::ArbitraryVariable, 42), (V::ArbitraryValue, 42)], group: 42 },
    Node { next: &[("first", 216), ("last", 217), ("none", 218)], validators: &[(V::Integer, 43), (V::ArbitraryVariable, 43), (V::ArbitraryValue, 43)], group: NONE },
    Node { next: &[], validators: &[], group: 43 },
    Node { next: &[], validators: &[], group: 43 },
    Node { next: &[], validators: &[], group: 43 },
    Node { next: &[("none", 220), ("subgrid", 221)], validators: &[(V::Integer, 44), (V::ArbitraryVariable, 44), (V::ArbitraryValue, 44)], group: NONE },
    Node { next: &[], validators: &[], group: 44 },
    Node { next: &[], validators: &[], group: 44 },
    Node { next: &[("auto", 223), ("end", 228), ("span", 224), ("start", 226)], validators: &[(V::Integer, 45), (V::ArbitraryVariable, 45), (V::ArbitraryValue, 45)], group: NONE },
    Node { next: &[], validators: &[], group: 45 },
    Node { next: &[("full", 225)], validators: &[(V::Integer, 45), (V::ArbitraryVariable, 45), (V::ArbitraryValue, 45)], group: NONE },
    Node { next: &[], validators: &[], group: 45 },
    Node { next: &[("auto", 227)], validators: &[(V::Integer, 46), (V::ArbitraryVariable, 46), (V::ArbitraryValue, 46)], group: NONE },
    Node { next: &[], validators: &[], group: 46 },
    Node { next: &[("auto", 229)], validators: &[(V::Integer, 47), (V::ArbitraryVariable, 47), (V::ArbitraryValue, 47)], group: NONE },
    Node { next: &[], validators: &[], group: 47 },
    Node { next: &[("none", 231), ("subgrid", 232)], validators: &[(V::Integer, 48), (V::ArbitraryVariable, 48), (V::ArbitraryValue, 48)], group: NONE },
    Node { next: &[], validators: &[], group: 48 },
    Node { next: &[], validators: &[], group: 48 },
    Node { next: &[("auto", 234), ("end", 239), ("span", 235), ("start", 237)], validators: &[(V::Integer, 49), (V::ArbitraryVariable, 49), (V::ArbitraryValue, 49)], group: NONE },
    Node { next: &[], validators: &[], group: 49 },
    Node { next: &[("full", 236)], validators: &[(V::Integer, 49), (V::ArbitraryVariable, 49), (V::ArbitraryValue, 49)], group: NONE },
    Node { next: &[], validators: &[], group: 49 },
    Node { next: &[("auto", 238)], validators: &[(V::Integer, 50), (V::ArbitraryVariable, 50), (V::ArbitraryValue, 50)], group: NONE },
    Node { next: &[], validators: &[], group: 50 },
    Node { next: &[("auto", 240)], validators: &[(V::Integer, 51), (V::ArbitraryVariable, 51), (V::ArbitraryValue, 51)], group: NONE },
    Node { next: &[], validators: &[], group: 51 },
    Node { next: &[("col", 243), ("dense", 244), ("row", 242)], validators: &[], group: NONE },
    Node { next: &[("dense", 245)], validators: &[], group: 52 },
    Node { next: &[("dense", 246)], validators: &[], group: 52 },
    Node { next: &[], validators: &[], group: 52 },
    Node { next: &[], validators: &[], group: 52 },
    Node { next: &[], validators: &[], group: 52 },
    Node { next: &[("cols", 248), ("rows", 254)], validators: &[], group: NONE },
    Node { next: &[("auto", 249), ("fr", 252), ("max", 251), ("min", 250), ("px", 253)], validators: &[(V::ArbitraryVariable, 53), (V::ArbitraryValue, 53), (V::Number, 53)], group: NONE },
    Node { next: &[], validators: &[], group: 53 },
    Node { next: &[], validators: &[], group: 53 },
    Node { next: &[], validators: &[], group: 53 },
    Node { next: &[], validators: &[], group: 53 },
    Node { next: &[], validators: &[], group: 53 },
    Node { next: &[("auto", 255), ("fr", 258), ("max", 257), ("min", 256), ("px", 259)], validators: &[(V::ArbitraryVariable, 54), (V::ArbitraryValue, 54), (V::Number, 54)], group: NONE },
    Node { next: &[], validators: &[], group: 54 },
    Node { next: &[], validators: &[], group: 54 },
    Node { next: &[], validators: &[], group: 54 },
    Node { next: &[], validators: &[], group: 54 },
    Node { next: &[], validators: &[], group: 54 },
    Node { next: &[("px", 261), ("x", 262), ("y", 264)], validators: &[(V::ArbitraryVariable, 55), (V::ArbitraryValue, 55), (V::Number, 55)], group: NONE },
    Node { next: &[], validators: &[], group: 55 },
    Node { next: &[("px", 263)], validators: &[(V::ArbitraryVariable, 56), (V::ArbitraryValue, 56), (V::Number, 56)], group: NONE },
    Node { next: &[], validators: &[], group: 56 },
    Node { next: &[("px", 265)], validators: &[(V::ArbitraryVariable, 57), (V::ArbitraryValue, 57), (V::Number, 57)], group: NONE },
    Node { next: &[], validators: &[], group: 57 },
    Node { next: &[("around", 271), ("baseline", 274), ("between", 270), ("center", 269), ("end", 268), ("evenly", 272), ("items", 278), ("normal", 277), ("self", 286), ("start", 267), ("stretch", 273)], validators: &[], group: NONE },
    Node { next: &[], validators: &[], group: 58 },
    Node { next: &[("safe", 276)], validators: &[], group: 58 },
    Node { next: &[("safe", 275)], validators: &[], group: 58 },
    Node { next: &[], validators: &[], group: 58 },
    Node { next: &[], validators: &[], group: 58 },
    Node { next: &[], validators: &[], group: 58 },
    Node { next: &[], validators: &[], group: 58 },
    Node { next: &[], validators: &[], group: 58 },
    Node { next: &[], validators: &[], group: 58 },
    Node { next: &[], validators: &[], group: 58 },
    Node { next: &[], validators: &[], group: 58 },
    Node { next: &[("center", 281), ("end", 280), ("normal", 285), ("start", 279), ("stretch", 282)], validators: &[], group: NONE },
    Node { next: &[], validators: &[], group: 59 },
    Node { next: &[("safe", 284)], validators: &[], group: 59 },
    Node { next: &[("safe", 283)], validators: &[], group: 59 },
    Node { next: &[], validators: &[], group: 59 },
    Node { next: &[], validators: &[], group: 59 },
    Node { next: &[], validators: &[], group: 59 },
    Node { next: &[], validators: &[], group: 59 },
    Node { next: &[("auto", 287), ("center", 290), ("end", 289), ("start", 288), ("stretch", 291)], validators: &[], group: NONE },
    Node { next: &[], validators: &[], group: 60 },
    Node { next: &[], validators: &[], group: 60 },
    Node { next: &[("safe", 293)], validators: &[], group: 60 },
    Node { next: &[("safe", 292)], validators: &[], group: 60 },
    Node { next: &[], validators: &[], group: 60 },
    Node { next: &[], validators: &[], group: 60 },
    Node { next: &[], validators: &[], group: 60 },
    Node { next: &[("around", 300), ("baseline", 303), ("between", 299), ("center", 298), ("end", 297), ("evenly", 301), ("none", 730), ("normal", 295), ("start", 296), ("stretch", 302)], validators: &[(V::ArbitraryVariable, 143), (V::ArbitraryValue, 143)], group: NONE },
    Node { next: &[], validators: &[], group: 61 },
    Node { next: &[], validators: &[], group: 61 },
    Node { next: &[("safe", 305)], validators: &[], group: 61 },
    Node { next: &[("safe", 304)], validators: &[], group: 61 },
    Node { next: &[], validators: &[], group: 61 },
    Node { next: &[], validators: &[], group: 61 },
    Node { next: &[], validators: &[], group: 61 },
    Node { next: &[], validators: &[], group: 61 },
    Node { next: &[], validators: &[], group: 61 },
    Node { next: &[], validators: &[], group: 61 },
    Node { next: &[], validators: &[], group: 61 },
    Node { next: &[("baseline", 313), ("center", 309), ("end", 308), ("start", 307), ("stretch", 310)], validators: &[], group: NONE },
    Node { next: &[], validators: &[], group: 62 },
    Node { next: &[("safe", 312)], validators: &[], group: 62 },
    Node { next: &[("safe", 311)], validators: &[], group: 62 },
    Node { next: &[], validators: &[], group: 62 },
    Node { next: &[], validators: &[], group: 62 },
    Node { next: &[], validators: &[], group: 62 },
    Node { next: &[("last", 314)], validators: &[], group: 62 },
    Node { next: &[], validators: &[], group: 62 },
    Node { next: &[("auto", 316), ("baseline", 323), ("center", 319), ("end", 318), ("start", 317), ("stretch", 320)], validators: &[], group: NONE },
    Node { next: &[], validators: &[], group: 63 },
    Node { next: &[], validators: &[], group: 63 },
    Node { next: &[("safe", 322)], validators: &[], group: 63 },
    Node { next: &[("safe", 321)], validators: &[], group: 63 },
    Node { next: &[], validators: &[], group: 63 },
    Node { next: &[], validators: &[], group: 63 },
    Node { next: &[], validators: &[], group: 63 },
    Node { next: &[("last", 324)], validators: &[], group: 63 },
    Node { next: &[], validators: &[], group: 63 },
    Node { next: &[("content", 326), ("items", 337), ("self", 345)], validators: &[], group: NONE },
    Node { next: &[("around", 331), ("baseline", 334), ("between", 330), ("center", 329), ("end", 328), ("evenly", 332), ("start", 327), ("stretch", 333)], validators: &[], group: NONE },
    Node { next: &[], validators: &[], group: 64 },
    Node { next: &[("safe", 336)], validators: &[], group: 64 },
    Node { next: &[("safe", 335)], validators: &[], group: 64 },
    Node { next: &[], validators: &[], group: 64 },
    Node { next: &[], validators: &[], group: 64 },
    Node { next: &[], validators: &[], group: 64 },
    Node { next: &[], validators: &[], group: 64 },
    Node { next: &[], validators: &[], group: 64 },
    Node { next: &[], validators: &[], group: 64 },
    Node { next: &[], validators: &[], group: 64 },
    Node { next: &[("baseline", 344), ("center", 340), ("end", 339), ("start", 338), ("stretch", 341)], validators: &[], group: NONE },
    Node { next: &[], validators: &[], group: 65 },
    Node { next: &[("safe", 343)], validators: &[], group: 65 },
    Node { next: &[("safe", 342)], validators: &[], group: 65 },
    Node { next: &[], validators: &[], group: 65 },
    Node { next: &[], validators: &[], group: 65 },
    Node { next: &[], validators: &[], group: 65 },
    Node { next: &[], validators: &[], group: 65 },
    Node { next: &[("auto", 346), ("center", 349), ("end", 348), ("start", 347), ("stretch", 350)], validators: &[], group: NONE },
    Node { next: &[], validators: &[], group: 66 },
    Node { next: &[], validators: &[], group: 66 },
    Node { next: &[("safe", 352)], validators: &[], group: 66 },
    Node { next: &[("safe", 351)], validators: &[], group: 66 },
    Node { next: &[], validators: &[], group: 66 },
    Node { next: &[], validators: &[], group: 66 },
    Node { next: &[], validators: &[], group: 66 },
    Node { next: &[("px", 354)], validators: &[(V::ArbitraryVariable, 67), (V::ArbitraryValue, 67), (V::Number, 67)], group: NONE },
    Node { next: &[], validators: &[], group: 67 },
    Node { next: &[("px", 356)], validators: &[(V::ArbitraryVariable, 68), (V::ArbitraryValue, 68), (V::Number, 68)], group: NONE },
    Node { next: &[], validators: &[], group: 68 },
    Node { next: &[("px", 358)], validators: &[(V::ArbitraryVariable, 69), (V::ArbitraryValue, 69), (V::Number, 69)], group: NONE },
    Node { next: &[], validators: &[], group: 69 },
    Node { next: &[("px", 360)], validators: &[(V::ArbitraryVariable, 70), (V::ArbitraryValue, 70), (V::Number, 70)], group: NONE },
    Node { next: &[], validators: &[], group: 70 },
    Node { next: &[("px", 362)], validators: &[(V::ArbitraryVariable, 71), (V::ArbitraryValue, 71), (V::Number, 71)], group: NONE },
    Node { next: &[], validators: &[], group: 71 },
    Node { next: &[("px", 364)], validators: &[(V::ArbitraryVariable, 72), (V::ArbitraryValue, 72), (V::Number, 72)], group: NONE },
    Node { next: &[], validators: &[], group: 72 },
    Node { next: &[("px", 366)], validators: &[(V::ArbitraryVariable, 73), (V::ArbitraryValue, 73), (V::Number, 73)], group: NONE },
    Node { next: &[], validators: &[], group: 73 },
    Node { next: &[("px", 368)], validators: &[(V::ArbitraryVariable, 74), (V::ArbitraryValue, 74), (V::Number, 74)], group: NONE },
    Node { next: &[], validators: &[], group: 74 },
    Node { next: &[("px", 370)], validators: &[(V::ArbitraryVariable, 75), (V::ArbitraryValue, 75), (V::Number, 75)], group: NONE },
    Node { next: &[], validators: &[], group: 75 },
    Node { next: &[("px", 372)], validators: &[(V::ArbitraryVariable, 76), (V::ArbitraryValue, 76), (V::Number, 76)], group: NONE },
    Node { next: &[], validators: &[], group: 76 },
    Node { next: &[("px", 374)], validators: &[(V::ArbitraryVariable, 77), (V::ArbitraryValue, 77), (V::Number, 77)], group: NONE },
    Node { next: &[], validators: &[], group: 77 },
    Node { next: &[("auto", 376), ("px", 377)], validators: &[(V::ArbitraryVariable, 78), (V::ArbitraryValue, 78), (V::Number, 78)], group: NONE },
    Node { next: &[], validators: &[], group: 78 },
    Node { next: &[], validators: &[], group: 78 },
    Node { next: &[("auto", 379), ("px", 380)], validators: &[(V::ArbitraryVariable, 79), (V::ArbitraryValue, 79), (V::Number, 79)], group: NONE },
    Node { next: &[], validators: &[], group: 79 },
    Node { next: &[], validators: &[], group: 79 },
    Node { next: &[("auto", 382), ("px", 383)], validators: &[(V::ArbitraryVariable, 80), (V::ArbitraryValue, 80), (V::Number, 80)], group: NONE },
    Node { next: &[], validators: &[], group: 80 },
    Node { next: &[], validators: &[], group: 80 },
    Node { next: &[("auto", 385), ("px", 386)], validators: &[(V::ArbitraryVariable, 81), (V::ArbitraryValue, 81), (V::Number, 81)], group: NONE },
    Node { next: &[], validators: &[], group: 81 },
    Node { next: &[], validators: &[], group: 81 },
    Node { next: &[("auto", 388), ("px", 389)], validators: &[(V::ArbitraryVariable, 82), (V::ArbitraryValue, 82), (V::Number, 82)], group: NONE },
    Node { next: &[], validators: &[], group: 82 },
    Node { next: &[], validators: &[], group: 82 },
    Node { next: &[("auto", 391), ("px", 392)], validators: &[(V::ArbitraryVariable, 83), (V::ArbitraryValue, 83), (V::Number, 83)], group: NONE },
    Node { next: &[], validators: &[], group: 83 },
    Node { next: &[], validators: &[], group: 83 },
    Node { next: &[("auto", 394), ("px", 395)], validators: &[(V::ArbitraryVariable, 84), (V::ArbitraryValue, 84), (V::Number, 84)], group: NONE },
    Node { next: &[], validators: &[], group: 84 },
    Node { next: &[], validators: &[], group: 84 },
    Node { next: &[("auto", 397), ("px", 398)], validators: &[(V::ArbitraryVariable, 85), (V::ArbitraryValue, 85), (V::Number, 85)], group: NONE },
    Node { next: &[], validators: &[], group: 85 },
    Node { next: &[], validators: &[], group: 85 },
    Node { next: &[("auto", 400), ("px", 401)], validators: &[(V::ArbitraryVariable, 86), (V::ArbitraryValue, 86), (V::Number, 86)], group: NONE },
    Node { next: &[], validators: &[], group: 86 },
    Node { next: &[], validators: &[], group: 86 },
    Node { next: &[("auto", 403), ("px", 404)], validators: &[(V::ArbitraryVariable, 87), (V::ArbitraryValue, 87), (V::Number, 87)], group: NONE },
    Node { next: &[], validators: &[], group: 87 },
    Node { next: &[], validators: &[], group: 87 },
    Node { next: &[("auto", 406), ("px", 407)], validators: &[(V::ArbitraryVariable, 88), (V::ArbitraryValue, 88), (V::Number, 88)], group: NONE },
    Node { next: &[], validators: &[], group: 88 },
    Node { next: &[], validators: &[], group: 88 },
    Node { next: &[("x", 409), ("y", 412)], validators: &[], group: NONE },
    Node { next: &[("px", 410), ("reverse", 411)], validators: &[(V::ArbitraryVariable, 89), (V::ArbitraryValue, 89), (V::Number, 89)], group: NONE },
    Node { next: &[], validators: &[], group: 89 },
    Node { next: &[], validators: &[], group: 90 },
    Node { next: &[("px", 413), ("reverse", 414)], validators: &[(V::ArbitraryVariable, 91), (V::ArbitraryValue, 91), (V::Number, 91)], group: NONE },
    Node { next: &[], validators: &[], group: 91 },
    Node { next: &[], validators: &[], group: 92 },
    Node { next: &[("auto", 416), ("dvh", 419), ("dvw", 418), ("fit", 426), ("full", 417), ("lvh", 421), ("lvw", 420), ("max", 425), ("min", 424), ("px", 427), ("svh", 423), ("svw", 422)], validators: &[(V::Fraction, 93), (V::ArbitraryVariable, 93), (V::ArbitraryValue, 93), (V::Number, 93)], group: NONE },
    Node { next: &[], validators: &[], group: 93 },
    Node { next: &[], validators: &[], group: 93 },
    Node { next: &[], validators: &[], group: 93 },
    Node { next: &[], validators: &[], group: 93 },
    Node { next: &[], validators: &[], group: 93 },
    Node { next: &[], validators: &[], group: 93 },
    Node { next: &[], validators: &[], group: 93 },
    Node { next: &[], validators: &[], group: 93 },
    Node { next: &[], validators: &[], group: 93 },
    Node { next: &[], validators: &[], group: 93 },
    Node { next: &[], validators: &[], group: 93 },
    Node { next: &[], validators: &[], group: 93 },
    Node { next: &[], validators: &[], group: 94 },
    Node { next: &[], validators: &[], group: 94 },
    Node { next: &[], validators: &[], group: 94 },
    Node { next: &[], validators: &[], group: 94 },
    Node { next: &[], validators: &[], group: 94 },
    Node { next: &[], validators: &[], group: 94 },
    Node { next: &[], validators: &[], group: 94 },
    Node { next: &[], validators: &[], group: 94 },
    Node { next: &[], validators: &[], group: 94 },
    Node { next: &[], validators: &[], group: 94 },
    Node { next: &[("block", 473), ("h", 557), ("inline", 439), ("w", 511)], validators: &[], group: NONE },
    Node { next: &[("auto", 440), ("dvw", 443), ("fit", 448), ("full", 442), ("lvw", 444), ("max", 447), ("min", 446), ("px", 449), ("screen", 441), ("svw", 445)], validators: &[(V::TshirtSize, 95), (V::Fraction, 95), (V::ArbitraryVariable, 95), (V::ArbitraryValue, 95), (V::Number, 95)], group: NONE },
    Node { next: &[], validators: &[], group: 95 },
    Node { next: &[], validators: &[], group: 95 },
    Node { next: &[], validators: &[], group: 95 },
    Node { next: &[], validators: &[], group: 95 },
    Node { next: &[], validators: &[], group: 95 },
    Node { next: &[], validators: &[], group: 95 },
    Node { next: &[], validators: &[], group: 95 },
    Node { next: &[], validators: &[], group: 95 },
    Node { next: &[], validators: &[], group: 95 },
    Node { next: &[], validators: &[], group: 95 },
    Node { next: &[("block", 485), ("h", 573), ("inline", 451), ("w", 526)], validators: &[], group: NONE },
    Node { next: &[("dvw", 455), ("fit", 460), ("full", 454), ("lvw", 456), ("max", 459), ("min", 458), ("none", 452), ("px", 461), ("screen", 453), ("svw", 457)], validators: &[(V::TshirtSize, 96), (V::Fraction, 96), (V::ArbitraryVariable, 96), (V::ArbitraryValue, 96), (V::Number, 96)], group: NONE },
    Node { next: &[], validators: &[], group: 96 },
    Node { next: &[], validators: &[], group: 96 },
    Node { next: &[], validators: &[], group: 96 },
    Node { next: &[], validators: &[], group: 96 },
    Node { next: &[], validators: &[], group: 96 },
    Node { next: &[], validators: &[], group: 96 },
    Node { next: &[], validators: &[], group: 96 },
    Node { next: &[], validators: &[], group: 96 },
    Node { next: &[], validators: &[], group: 96 },
    Node { next: &[], validators: &[], group: 96 },
    Node { next: &[], validators: &[], group: 97 },
    Node { next: &[], validators: &[], group: 97 },
    Node { next: &[], validators: &[], group: 97 },
    Node { next: &[], validators: &[], group: 97 },
    Node { next: &[], validators: &[], group: 97 },
    Node { next: &[], validators: &[], group: 97 },
    Node { next: &[], validators: &[], group: 97 },
    Node { next: &[], validators: &[], group: 97 },
    Node { next: &[], validators: &[], group: 97 },
    Node { next: &[], validators: &[], group: 97 },
    Node { next: &[], validators: &[], group: 97 },
    Node { next: &[("auto", 474), ("dvh", 478), ("fit", 483), ("full", 476), ("lh", 477), ("lvh", 479), ("max", 482), ("min", 481), ("px", 484), ("screen", 475), ("svh", 480)], validators: &[(V::Fraction, 98), (V::ArbitraryVariable, 98), (V::ArbitraryValue, 98), (V::Number, 98)], group: NONE },
    Node { next: &[], validators: &[], group: 98 },
    Node { next: &[], validators: &[], group: 98 },
    Node { next: &[], validators: &[], group: 98 },
    Node { next: &[], validators: &[], group: 98 },
    Node { next: &[], validators: &[], group: 98 },
    Node { next: &[], validators: &[], group: 98 },
    Node { next: &[], validators: &[], group: 98 },
    Node { next: &[], validators: &[], group: 98 },
    Node { next: &[], validators: &[], group: 98 },
    Node { next: &[], validators: &[], group: 98 },
    Node { next: &[], validators: &[], group: 98 },
    Node { next: &[("dvh", 490), ("fit", 495), ("full", 488), ("lh", 489), ("lvh", 491), ("max", 494), ("min", 493), ("none", 486), ("px", 496), ("screen", 487), ("svh", 492)], validators: &[(V::Fraction, 99), (V::ArbitraryVariable, 99), (V::ArbitraryValue, 99), (V::Number, 99)], group: NONE },
    Node { next: &[], validators: &[], group: 99 },
    Node { next: &[], validators: &[], group: 99 },
    Node { next: &[], validators: &[], group: 99 },
    Node { next: &[], validators: &[], group: 99 },
    Node { next: &[], validators: &[], group: 99 },
    Node { next: &[], validators: &[], group: 99 },
    Node { next: &[], validators: &[], group: 99 },
    Node { next: &[], validators: &[], group: 99 },
    Node { next: &[], validators: &[], group: 99 },
    Node { next: &[], validators: &[], group: 99 },
    Node { next: &[], validators: &[], group: 99 },
    Node { next: &[("auto", 499), ("dvh", 502), ("dvw", 501), ("fit", 509), ("full", 500), ("lvh", 504), ("lvw", 503), ("max", 508), ("min", 507), ("px", 510), ("screen", 498), ("svh", 506), ("svw", 505)], validators: &[(V::TshirtSize, 100), (V::Fraction, 100), (V::ArbitraryVariable, 100), (V::ArbitraryValue, 100), (V::Number, 100)], group: NONE },
    Node { next: &[], validators: &[], group: 100 },
    Node { next: &[], validators: &[], group: 100 },
    Node { next: &[], validators: &[], group: 100 },
    Node { next: &[], validators: &[], group: 100 },
    Node { next: &[], validators: &[], group: 100 },
    Node { next: &[], validators: &[], group: 100 },
    Node { next: &[], validators: &[], group: 100 },
    Node { next: &[], validators: &[], group: 100 },
    Node { next: &[], validators: &[], group: 100 },
    Node { next: &[], validators: &[], group: 100 },
    Node { next: &[], validators: &[], group: 100 },
    Node { next: &[], validators: &[], group: 100 },
    Node { next: &[], validators: &[], group: 100 },
    Node { next: &[("auto", 514), ("dvh", 517), ("dvw", 516), ("fit", 524), ("full", 515), ("lvh", 519), ("lvw", 518), ("max", 523), ("min", 522), ("none", 513), ("px", 525), ("screen", 512), ("svh", 521), ("svw", 520)], validators: &[(V::TshirtSize, 101), (V::Fraction, 101), (V::ArbitraryVariable, 101), (V::ArbitraryValue, 101), (V::Number, 101)], group: NONE },
    Node { next: &[], validators: &[], group: 101 },
    Node { next: &[], validators: &[], group: 101 },
    Node { next: &[], validators: &[], group: 101 },
    Node { next: &[], validators: &[], group: 101 },
    Node { next: &[], validators: &[], group: 101 },
    Node { next: &[], validators: &[], group: 101 },
    Node { next: &[], validators: &[], group: 101 },
    Node { next: &[], validators: &[], group: 101 },
    Node { next: &[], validators: &[], group: 101 },
    Node { next: &[], validators: &[], group: 101 },
    Node { next: &[], validators: &[], group: 101 },
    Node { next: &[], validators: &[], group: 101 },
    Node { next: &[], validators: &[], group: 101 },
    Node { next: &[], validators: &[], group: 101 },
    Node { next: &[("auto", 530), ("dvh", 533), ("dvw", 532), ("fit", 540), ("full", 531), ("lvh", 535), ("lvw", 534), ("max", 539), ("min", 538), ("none", 528), ("prose", 529), ("px", 541), ("screen", 527), ("svh", 537), ("svw", 536)], validators: &[(V::TshirtSize, 102), (V::Fraction, 102), (V::ArbitraryVariable, 102), (V::ArbitraryValue, 102), (V::Number, 102)], group: NONE },
    Node { next: &[], validators: &[(V::TshirtSize, 102)], group: 102 },
    Node { next: &[], validators: &[], group: 102 },
    Node { next: &[], validators: &[], group: 102 },
    Node { next: &[], validators: &[], group: 102 },
    Node { next: &[], validators: &[], group: 102 },
    Node { next: &[], validators: &[], group: 102 },
    Node { next: &[], validators: &[], group: 102 },
    Node { next: &[], validators: &[], group: 102 },
    Node { next: &[], validators: &[], group: 102 },
    Node { next: &[], validators: &[], group: 102 },
    Node { next: &[], validators: &[], group: 102 },
    Node { next: &[], validators: &[], group: 102 },
    Node { next: &[], validators: &[], group: 102 },
    Node { next: &[], validators: &[], group: 102 },
    Node { next: &[], validators: &[], group: 102 },
    Node { next: &[("auto", 545), ("dvh", 548), ("dvw", 547), ("fit", 555), ("full", 546), ("lh", 544), ("lvh", 550), ("lvw", 549), ("max", 554), ("min", 553), ("px", 556), ("screen", 543), ("svh", 552), ("svw", 551)], validators: &[(V::Fraction, 103), (V::ArbitraryVariable, 103), (V::ArbitraryValue, 103), (V::Number, 103)], group: NONE },
    Node { next: &[], validators: &[], group: 103 },
    Node { next: &[], validators: &[], group: 103 },
    Node { next: &[], validators: &[], group: 103 },
    Node { next: &[], validators: &[], group: 103 },
    Node { next: &[], validators: &[], group: 103 },
    Node { next: &[], validators: &[], group: 103 },
    Node { next: &[], validators: &[], group: 103 },
    Node { next: &[], validators: &[], group: 103 },
    Node { next: &[], validators: &[], group: 103 },
    Node { next: &[], validators: &[], group: 103 },
    Node { next: &[], validators: &[], group: 103 },
    Node { next: &[], validators: &[], group: 103 },
    Node { next: &[], validators: &[], group: 103 },
    Node { next: &[], validators: &[], group: 103 },
    Node { next: &[("auto", 561), ("dvh", 564), ("dvw", 563), ("fit", 571), ("full", 562), ("lh", 559), ("lvh", 566), ("lvw", 565), ("max", 570), ("min", 569), ("none", 560), ("px", 572), ("screen", 558), ("svh", 568), ("svw", 567)], validators: &[(V::Fraction, 104), (V::ArbitraryVariable, 104), (V::ArbitraryValue, 104), (V::Number, 104)], group: NONE },
    Node { next: &[], validators: &[], group: 104 },
    Node { next: &[], validators: &[], group: 104 },
    Node { next: &[], validators: &[], group: 104 },
    Node { next: &[], validators: &[], group: 104 },
    Node { next: &[], validators: &[], group: 104 },
    Node { next: &[], validators: &[], group: 104 },
    Node { next: &[], validators: &[], group: 104 },
    Node { next: &[], validators: &[], group: 104 },
    Node { next: &[], validators: &[], group: 104 },
    Node { next: &[], validators: &[], group: 104 },
    Node { next: &[], validators: &[], group: 104 },
    Node { next: &[], validators: &[], group: 104 },
    Node { next: &[], validators: &[], group: 104 },
    Node { next: &[], validators: &[], group: 104 },
    Node { next: &[], validators: &[], group: 104 },
    Node { next: &[("auto", 577), ("dvh", 580), ("dvw", 579), ("fit", 587), ("full", 578), ("lh", 575), ("lvh", 582), ("lvw", 581), ("max", 586), ("min", 585), ("none", 576), ("px", 588), ("screen", 574), ("svh", 584), ("svw", 583)], validators: &[(V::Fraction, 105), (V::ArbitraryVariable, 105), (V::ArbitraryValue, 105), (V::Number, 105)], group: NONE },
    Node { next: &[], validators: &[], group: 105 },
    Node { next: &[], validators: &[], group: 105 },
    Node { next: &[], validators: &[], group: 105 },
    Node { next: &[], validators: &[], group: 105 },
    Node { next: &[], validators: &[], group: 105 },
    Node { next: &[], validators: &[], group: 105 },
    Node { next: &[], validators: &[], group: 105 },
    Node { next: &[], validators: &[], group: 105 },
    Node { next: &[], validators: &[], group: 105 },
    Node { next: &[], validators: &[], group: 105 },
    Node { next: &[], validators: &[], group: 105 },
    Node { next: &[], validators: &[], group: 105 },
    Node { next: &[], validators: &[], group: 105 },
    Node { next: &[], validators: &[], group: 105 },
    Node { next: &[], validators: &[], group: 105 },
    Node { next: &[("balance", 694), ("base", 590), ("center", 663), ("clip", 691), ("ellipsis", 690), ("end", 667), ("justify", 665), ("left", 662), ("nowrap", 693), ("pretty", 695), ("right", 664), ("shadow", 885), ("start", 666), ("wrap", 692)], validators: &[(V::TshirtSize, 106), (V::ArbitraryVariableLength, 106), (V::ArbitraryLength, 106), (V::Any, 127), (V::ArbitraryVariable, 127), (V::ArbitraryValue, 127)], group: NONE },
    Node { next: &[], validators: &[], group: 106 },
    Node { next: &[], validators: &[], group: 107 },
    Node { next: &[("antialiased", 593)], validators: &[], group: NONE },
    Node { next: &[], validators: &[], group: 107 },
    Node { next: &[], validators: &[], group: 108 },
    Node { next: &[], validators: &[], group: 108 },
    Node { next: &[("black", 605), ("bold", 603), ("extrabold", 604), ("extralight", 598), ("features", 619), ("light", 599), ("medium", 601), ("normal", 600), ("semibold", 602), ("stretch", 606), ("thin", 597)], validators: &[(V::ArbitraryVariableWeight, 109), (V::ArbitraryWeight, 109), (V::ArbitraryVariableFamilyName, 111), (V::ArbitraryFamilyName, 111), (V::AnyNonArbitrary, 111)], group: NONE },
    Node { next: &[], validators: &[], group: 109 },
    Node { next: &[], validators: &[], group: 109 },
    Node { next: &[], validators: &[], group: 109 },
    Node { next: &[], validators: &[], group: 109 },
    Node { next: &[], validators: &[], group: 109 },
    Node { next: &[], validators: &[], group: 109 },
    Node { next: &[], validators: &[], group: 109 },
    Node { next: &[], validators: &[], group: 109 },
    Node { next: &[], validators: &[], group: 109 },
    Node { next: &[("condensed", 611), ("expanded", 616), ("extra", 609), ("normal", 614), ("semi", 612), ("ultra", 607)], validators: &[(V::Percent, 110), (V::ArbitraryValue, 110)], group: NONE },
    Node { next: &[("condensed", 608), ("expanded", 618)], validators: &[], group: NONE },
    Node { next: &[], validators: &[], group: 110 },
    Node { next: &[("condensed", 610), ("expanded", 617)], validators: &[], group: NONE },
    Node { next: &[], validators: &[], group: 110 },
    Node { next: &[], validators: &[], group: 110 },
    Node { next: &[("condensed", 613), ("expanded", 615)], validators: &[], group: NONE },
    Node { next: &[], validators: &[], group: 110 },
    Node { next: &[], validators: &[], group: 110 },
    Node { next: &[], validators: &[], group: 110 },
    Node { next: &[], validators: &[], group: 110 },
    Node { next: &[], validators: &[], group: 110 },
    Node { next: &[], validators: &[], group: 110 },
    Node { next: &[], validators: &[(V::ArbitraryValue, 112)], group: NONE },
    Node { next: &[("case", 688), ("nums", 621)], validators: &[], group: NONE },
    Node { next: &[], validators: &[], group: 113 },
    Node { next: &[], validators: &[], group: 114 },
    Node { next: &[("zero", 624)], validators: &[], group: NONE },
    Node { next: &[], validators: &[], group: 115 },
    Node { next: &[("nums", 626)], validators: &[], group: NONE },
    Node { next: &[], validators: &[], group: 116 },
    Node { next: &[("nums", 628)], validators: &[], group: NONE },
    Node { next: &[], validators: &[], group: 116 },
    Node { next: &[("nums", 630)], validators: &[], group: NONE },
    Node { next: &[], validators: &[], group: 117 },
    Node { next: &[("nums", 632)], validators: &[], group: NONE },
    Node { next: &[], validators: &[], group: 117 },
    Node { next: &[("fractions", 634)], validators: &[], group: NONE },
    Node { next: &[], validators: &[], group: 118 },
    Node { next: &[("fractions", 636)], validators: &[], group: NONE },
    Node { next: &[], validators: &[], group: 118 },
    Node { next: &[("normal", 640), ("tight", 639), ("tighter", 638), ("wide", 641), ("wider", 642), ("widest", 643)], validators: &[(V::ArbitraryVariable, 119), (V::ArbitraryValue, 119)], group: NONE },
    Node { next: &[], validators: &[], group: 119 },
    Node { next: &[], validators: &[], group: 119 },
    Node { next: &[], validators: &[], group: 119 },
    Node { next: &[], validators: &[], group: 119 },
    Node { next: &[], validators: &[], group: 119 },
    Node { next: &[], validators: &[], group: 119 },
    Node { next: &[("clamp", 645), ("through", 671)], validators: &[], group: NONE },
    Node { next: &[("none", 646)], validators: &[(V::Number, 120), (V::ArbitraryVariable, 120), (V::ArbitraryNumber, 120)], group: NONE },
    Node { next: &[], validators: &[], group: 120 },
    Node { next: &[("loose", 653), ("none", 648), ("normal", 651), ("px", 654), ("relaxed", 652), ("snug", 650), ("tight", 649)], validators: &[(V::ArbitraryVariable, 121), (V::ArbitraryValue, 121), (V::Number, 121)], group: NONE },
    Node { next: &[], validators: &[], group: 121 },
    Node { next: &[], validators: &[], group: 121 },
    Node { next: &[], validators: &[], group: 121 },
    Node { next: &[], validators: &[], group: 121 },
    Node { next: &[], validators: &[], group: 121 },
    Node { next: &[], validators: &[], group: 121 },
    Node { next: &[], validators: &[], group: 121 },
    Node { next: &[("none", 656)], validators: &[(V::ArbitraryVariable, 122), (V::ArbitraryValue, 122)], group: NONE },
    Node { next: &[], validators: &[], group: 122 },
    Node { next: &[], validators: &[], group: 123 },
    Node { next: &[], validators: &[], group: 123 },
    Node { next: &[], validators: &[], group: 124 },
    Node { next: &[], validators: &[], group: 124 },
    Node { next: &[], validators: &[], group: 124 },
    Node { next: &[], validators: &[], group: 125 },
    Node { next: &[], validators: &[], group: 125 },
    Node { next: &[], validators: &[], group: 125 },
    Node { next: &[], validators: &[], group: 125 },
    Node { next: &[], validators: &[], group: 125 },
    Node { next: &[], validators: &[], group: 125 },
    Node { next: &[], validators: &[(V::Any, 126), (V::ArbitraryVariable, 126), (V::ArbitraryValue, 126)], group: NONE },
    Node { next: &[("offset", 683)], validators: &[], group: 128 },
    Node { next: &[], validators: &[], group: 128 },
    Node { next: &[], validators: &[], group: 128 },
    Node { next: &[("underline", 673)], validators: &[], group: NONE },
    Node { next: &[], validators: &[], group: 128 },
    Node { next: &[("auto", 682), ("dashed", 676), ("dotted", 677), ("double", 678), ("from", 680), ("solid", 675), ("wavy", 679)], validators: &[(V::Number, 130), (V::ArbitraryVariable, 130), (V::ArbitraryLength, 130), (V::Any, 131), (V::ArbitraryVariable, 131), (V::ArbitraryValue, 131)], group: NONE },
    Node { next: &[], validators: &[], group: 129 },
    Node { next: &[], validators: &[], group: 129 },
    Node { next: &[], validators: &[], group: 129 },
    Node { next: &[], validators: &[], group: 129 },
    Node { next: &[], validators: &[], group: 129 },
    Node { next: &[("font", 681)], validators: &[], group: NONE },
    Node { next: &[], validators: &[], group: 130 },
    Node { next: &[], validators: &[], group: 130 },
    Node { next: &[("auto", 684)], validators: &[(V::Number, 132), (V::ArbitraryVariable, 132), (V::ArbitraryValue, 132)], group: NONE },
    Node { next: &[], validators: &[], group: 132 },
    Node { next: &[], validators: &[], group: 133 },
    Node { next: &[], validators: &[], group: 133 },
    Node { next: &[], validators: &[], group: 133 },
    Node { next: &[], validators: &[], group: 133 },
    Node { next: &[], validators: &[], group: 134 },
    Node { next: &[], validators: &[], group: 134 },
    Node { next: &[], validators: &[], group: 134 },
    Node { next: &[], validators: &[], group: 135 },
    Node { next: &[], validators: &[], group: 135 },
    Node { next: &[], validators: &[], group: 135 },
    Node { next: &[], validators: &[], group: 135 },
    Node { next: &[("px", 697)], validators: &[(V::ArbitraryVariable, 136), (V::ArbitraryValue, 136), (V::Number, 136)], group: NONE },
    Node { next: &[], validators: &[], group: 136 },
    Node { next: &[], validators: &[(V::Integer, 137), (V::ArbitraryVariable, 137), (V::ArbitraryValue, 137)], group: NONE },
    Node { next: &[("baseline", 700), ("bottom", 703), ("middle", 702), ("sub", 707), ("super", 708), ("text", 704), ("top", 701)], validators: &[(V::ArbitraryVariable, 138), (V::ArbitraryValue, 138)], group: NONE },
    Node { next: &[], validators: &[], group: 138 },
    Node { next: &[], validators: &[], group: 138 },
    Node { next: &[], validators: &[], group: 138 },
    Node { next: &[], validators: &[], group: 138 },
    Node { next: &[("bottom", 706), ("top", 705)], validators: &[], group: NONE },
    Node { next: &[], validators: &[], group: 138 },
    Node { next: &[], validators: &[], group: 138 },
    Node { next: &[], validators: &[], group: 138 },
    Node { next: &[], validators: &[], group: 138 },
    Node { next: &[("break", 715), ("normal", 710), ("nowrap", 711), ("pre", 712)], validators: &[], group: NONE },
    Node { next: &[], validators: &[], group: 139 },
    Node { next: &[], validators: &[], group: 139 },
    Node { next: &[("line", 713), ("wrap", 714)], validators: &[], group: 139 },
    Node { next: &[], validators: &[], group: 139 },
    Node { next: &[], validators: &[], group: 139 },
    Node { next: &[("spaces", 716)], validators: &[], group: NONE },
    Node { next: &[], validators: &[], group: 139 },
    Node { next: &[], validators: &[], group: 140 },
    Node { next: &[], validators: &[], group: 140 },
    Node { next: &[], validators: &[], group: 140 },
    Node { next: &[], validators: &[], group: 140 },
    Node { next: &[("anywhere", 724), ("break", 722), ("normal", 725)], validators: &[], group: NONE },
    Node { next: &[("word", 723)], validators: &[], group: NONE },
    Node { next: &[], validators: &[], group: 141 },
    Node { next: &[], validators: &[], group: 141 },
    Node { next: &[], validators: &[], group: 141 },
    Node { next: &[("auto", 729), ("manual", 728), ("none", 727)], validators: &[], group: NONE },
    Node { next: &[], validators: &[], group: 142 },
    Node { next: &[], validators: &[], group: 142 },
    Node { next: &[], validators: &[], group: 142 },
    Node { next: &[], validators: &[], group: 143 },
    Node { next: &[("auto", 765), ("blend", 911), ("bottom", 746), ("center", 744), ("clip", 735), ("conic", 781), ("contain", 767), ("cover", 766), ("fixed", 732), ("gradient", 782), ("left", 747), ("linear", 770), ("local", 733), ("no", 758), ("none", 769), ("origin", 740), ("position", 757), ("radial", 780), ("repeat", 760), ("right", 748), ("scroll", 734), ("size", 768), ("top", 745)], validators: &[(V::ArbitraryVariablePosition, 147), (V::ArbitraryPosition, 147), (V::ArbitraryVariableSize, 149), (V::ArbitrarySize, 149), (V::ArbitraryVariableImage, 150), (V::ArbitraryImage, 150), (V::Any, 151), (V::ArbitraryVariable, 151), (V::ArbitraryValue, 151)], group: NONE },
    Node { next: &[], validators: &[], group: 144 },
    Node { next: &[], validators: &[], group: 144 },
    Node { next: &[], validators: &[], group: 144 },
    Node { next: &[("border", 736), ("content", 738), ("padding", 737), ("text", 739)], validators: &[], group: NONE },
    Node { next: &[], validators: &[], group: 145 },
    Node { next: &[], validators: &[], group: 145 },
    Node { next: &[], validators: &[], group: 145 },
    Node { next: &[], validators: &[], group: 145 },
    Node { next: &[("border", 741), ("content", 743), ("padding", 742)], validators: &[], group: NONE },
    Node { next: &[], validators: &[], group: 146 },
    Node { next: &[], validators: &[], group: 146 },
    Node { next: &[], validators: &[], group: 146 },
    Node { next: &[], validators: &[], group: 147 },
    Node { next: &[("left", 749), ("right", 751)], validators: &[], group: 147 },
    Node { next: &[("left", 755), ("right", 753)], validators: &[], group: 147 },
    Node { next: &[("bottom", 756), ("top", 750)], validators: &[], group: 147 },
    Node { next: &[("bottom", 754), ("top", 752)], validators: &[], group: 147 },
    Node { next: &[], validators: &[], group: 147 },
    Node { next: &[], validators: &[], group: 147 },
    Node { next: &[], validators: &[], group: 147 },
    Node { next: &[], validators: &[], group: 147 },
    Node { next: &[], validators: &[], group: 147 },
    Node { next: &[], validators: &[], group: 147 },
    Node { next: &[], validators: &[], group: 147 },
    Node { next: &[], validators: &[], group: 147 },
    Node { next: &[], validators: &[(V::ArbitraryVariable, 147), (V::ArbitraryValue, 147)], group: NONE },
    Node { next: &[("repeat", 759)], validators: &[], group: NONE },
    Node { next: &[], validators: &[], group: 148 },
    Node { next: &[("round", 764), ("space", 763), ("x", 761), ("y", 762)], validators: &[], group: 148 },
    Node { next: &[], validators: &[], group: 148 },
    Node { next: &[], validators: &[], group: 148 },
    Node { next: &[], validators: &[], group: 148 },
    Node { next: &[], validators: &[], group: 148 },
    Node { next: &[], validators: &[], group: 149 },
    Node { next: &[], validators: &[], group: 149 },
    Node { next: &[], validators: &[], group: 149 },
    Node { next: &[], validators: &[(V::ArbitraryVariable, 149), (V::ArbitraryValue, 149)], group: NONE },
    Node { next: &[], validators: &[], group: 150 },
    Node { next: &[("to", 771)], validators: &[(V::Integer, 150), (V::ArbitraryVariable, 150), (V::ArbitraryValue, 150)], group: NONE },
    Node { next: &[("b", 776), ("bl", 777), ("br", 775), ("l", 778), ("r", 774), ("t", 772), ("tl", 779), ("tr", 773)], validators: &[], group: NONE },
    Node { next: &[], validators: &[], group: 150 },
    Node { next: &[], validators: &[], group: 150 },
    Node { next: &[], validators: &[], group: 150 },
    Node { next: &[], validators: &[], group: 150 },
    Node { next: &[], validators: &[], group: 150 },
    Node { next: &[], validators: &[], group: 150 },
    Node { next: &[], validators: &[], group: 150 },
    Node { next: &[], validators: &[], group: 150 },
    Node { next: &[], validators: &[(V::ArbitraryVariable, 150), (V::ArbitraryValue, 150)], group: 150 },
    Node { next: &[], validators: &[(V::Integer, 150), (V::ArbitraryVariable, 150), (V::ArbitraryValue, 150)], group: 150 },
    Node { next: &[("to", 783)], validators: &[], group: NONE },
    Node { next: &[("b", 788), ("bl", 789), ("br", 787), ("l", 790), ("r", 786), ("t", 784), ("tl", 791), ("tr", 785)], validators: &[], group: NONE },
    Node { next: &[], validators: &[], group: 150 },
    Node { next: &[], validators: &[], group: 150 },
    Node { next: &[], validators: &[], group: 150 },
    Node { next: &[], validators: &[], group: 150 },
    Node { next: &[], validators: &[], group: 150 },
    Node { next: &[], validators: &[], group: 150 },
    Node { next: &[], validators: &[], group: 150 },
    Node { next: &[], validators: &[], group: 150 },
    Node { next: &[], validators: &[(V::Percent, 152), (V::ArbitraryVariableLength, 152), (V::ArbitraryLength, 152), (V::Any, 155), (V::ArbitraryVariable, 155), (V::ArbitraryValue, 155)], group: NONE },
    Node { next: &[], validators: &[(V::Percent, 153), (V::ArbitraryVariableLength, 153), (V::ArbitraryLength, 153), (V::Any, 156), (V::ArbitraryVariable, 156), (V::ArbitraryValue, 156)], group: NONE },
    Node { next: &[], validators: &[(V::Percent, 154), (V::ArbitraryVariableLength, 154), (V::ArbitraryLength, 154), (V::Any, 157), (V::ArbitraryVariable, 157), (V::ArbitraryValue, 157)], group: NONE },
    Node { next: &[("b", 810), ("bl", 837), ("br", 834), ("e", 801), ("ee", 822), ("es", 825), ("full", 797), ("l", 813), ("none", 796), ("r", 807), ("s", 798), ("se", 819), ("ss", 816), ("t", 804), ("tl", 828), ("tr", 831)], validators: &[(V::TshirtSize, 158), (V::ArbitraryVariable, 158), (V::ArbitraryValue, 158)], group: 158 },
    Node { next: &[], validators: &[], group: 158 },
    Node { next: &[], validators: &[], group: 158 },
    Node { next: &[("full", 800), ("none", 799)], validators: &[(V::TshirtSize, 159), (V::ArbitraryVariable, 159), (V::ArbitraryValue, 159)], group: 159 },
    Node { next: &[], validators: &[], group: 159 },
    Node { next: &[], validators: &[], group: 159 },
    Node { next: &[("full", 803), ("none", 802)], validators: &[(V::TshirtSize, 160), (V::ArbitraryVariable, 160), (V::ArbitraryValue, 160)], group: 160 },
    Node { next: &[], validators: &[], group: 160 },
    Node { next: &[], validators: &[], group: 160 },
    Node { next: &[("full", 806), ("none", 805)], validators: &[(V::TshirtSize, 161), (V::ArbitraryVariable, 161), (V::ArbitraryValue, 161)], group: 161 },
    Node { next: &[], validators: &[], group: 161 },
    Node { next: &[], validators: &[], group: 161 },
    Node { next: &[("full", 809), ("none", 808)], validators: &[(V::TshirtSize, 162), (V::ArbitraryVariable, 162), (V::ArbitraryValue, 162)], group: 162 },
    Node { next: &[], validators: &[], group: 162 },
    Node { next: &[], validators: &[], group: 162 },
    Node { next: &[("full", 812), ("none", 811)], validators: &[(V::TshirtSize, 163), (V::ArbitraryVariable, 163), (V::ArbitraryValue, 163)], group: 163 },
    Node { next: &[], validators: &[], group: 163 },
    Node { next: &[], validators: &[], group: 163 },
    Node { next: &[("full", 815), ("none", 814)], validators: &[(V::TshirtSize, 164), (V::ArbitraryVariable, 164), (V::ArbitraryValue, 164)], group: 164 },
    Node { next: &[], validators: &[], group: 164 },
    Node { next: &[], validators: &[], group: 164 },
    Node { next: &[("full", 818), ("none", 817)], validators: &[(V::TshirtSize, 165), (V::ArbitraryVariable, 165), (V::ArbitraryValue, 165)], group: 165 },
    Node { next: &[], validators: &[], group: 165 },
    Node { next: &[], validators: &[], group: 165 },
    Node { next: &[("full", 821), ("none", 820)], validators: &[(V::TshirtSize, 166), (V::ArbitraryVariable, 166), (V::ArbitraryValue, 166)], group: 166 },
    Node { next: &[], validators: &[], group: 166 },
    Node { next: &[], validators: &[], group: 166 },
    Node { next: &[("full", 824), ("none", 823)], validators: &[(V::TshirtSize, 167), (V::ArbitraryVariable, 167), (V::ArbitraryValue, 167)], group: 167 },
    Node { next: &[], validators: &[], group: 167 },
    Node { next: &[], validators: &[], group: 167 },
    Node { next: &[("full", 827), ("none", 826)], validators: &[(V::TshirtSize, 168), (V::ArbitraryVariable, 168), (V::ArbitraryValue, 168)], group: 168 },
    Node { next: &[], validators: &[], group: 168 },
    Node { next: &[], validators: &[], group: 168 },
    Node { next: &[("full", 830), ("none", 829)], validators: &[(V::TshirtSize, 169), (V::ArbitraryVariable, 169), (V::ArbitraryValue, 169)], group: 169 },
    Node { next: &[], validators: &[], group: 169 },
    Node { next: &[], validators: &[], group: 169 },
    Node { next: &[("full", 833), ("none", 832)], validators: &[(V::TshirtSize, 170), (V::ArbitraryVariable, 170), (V::ArbitraryValue, 170)], group: 170 },
    Node { next: &[], validators: &[], group: 170 },
    Node { next: &[], validators: &[], group: 170 },
    Node { next: &[("full", 836), ("none", 835)], validators: &[(V::TshirtSize, 171), (V::ArbitraryVariable, 171), (V::ArbitraryValue, 171)], group: 171 },
    Node { next: &[], validators: &[], group: 171 },
    Node { next: &[], validators: &[], group: 171 },
    Node { next: &[("full", 839), ("none", 838)], validators: &[(V::TshirtSize, 172), (V::ArbitraryVariable, 172), (V::ArbitraryValue, 172)], group: 172 },
    Node { next: &[], validators: &[], group: 172 },
    Node { next: &[], validators: &[], group: 172 },
    Node { next: &[("b", 849), ("be", 846), ("bs", 845), ("collapse", 1060), ("dashed", 857), ("dotted", 858), ("double", 859), ("e", 844), ("hidden", 860), ("l", 850), ("none", 861), ("r", 848), ("s", 843), ("separate", 1061), ("solid", 856), ("spacing", 1062), ("t", 847), ("x", 841), ("y", 842)], validators: &[(V::Number, 173), (V::ArbitraryVariableLength, 173), (V::ArbitraryLength, 173), (V::Any, 190), (V::ArbitraryVariable, 190), (V::ArbitraryValue, 190)], group: 173 },
    Node { next: &[], validators: &[(V::Number, 174), (V::ArbitraryVariableLength, 174), (V::ArbitraryLength, 174), (V::Any, 191), (V::ArbitraryVariable, 191), (V::ArbitraryValue, 191)], group: 174 },
    Node { next: &[], validators: &[(V::Number, 175), (V::ArbitraryVariableLength, 175), (V::ArbitraryLength, 175), (V::Any, 192), (V::ArbitraryVariable, 192), (V::ArbitraryValue, 192)], group: 175 },
    Node { next: &[], validators: &[(V::Number, 176), (V::ArbitraryVariableLength, 176), (V::ArbitraryLength, 176), (V::Any, 193), (V::ArbitraryVariable, 193), (V::ArbitraryValue, 193)], group: 176 },
    Node { next: &[], validators: &[(V::Number, 177), (V::ArbitraryVariableLength, 177), (V::ArbitraryLength, 177), (V::Any, 194), (V::ArbitraryVariable, 194), (V::ArbitraryValue, 194)], group: 177 },
    Node { next: &[], validators: &[(V::Number, 178), (V::ArbitraryVariableLength, 178), (V::ArbitraryLength, 178), (V::Any, 195), (V::ArbitraryVariable, 195), (V::ArbitraryValue, 195)], group: 178 },
    Node { next: &[], validators: &[(V::Number, 179), (V::ArbitraryVariableLength, 179), (V::ArbitraryLength, 179), (V::Any, 196), (V::ArbitraryVariable, 196), (V::ArbitraryValue, 196)], group: 179 },
    Node { next: &[], validators: &[(V::Number, 180), (V::ArbitraryVariableLength, 180), (V::ArbitraryLength, 180), (V::Any, 197), (V::ArbitraryVariable, 197), (V::ArbitraryValue, 197)], group: 180 },
    Node { next: &[], validators: &[(V::Number, 181), (V::ArbitraryVariableLength, 181), (V::ArbitraryLength, 181), (V::Any, 198), (V::ArbitraryVariable, 198), (V::ArbitraryValue, 198)], group: 181 },
    Node { next: &[], validators: &[(V::Number, 182), (V::ArbitraryVariableLength, 182), (V::ArbitraryLength, 182), (V::Any, 199), (V::ArbitraryVariable, 199), (V::ArbitraryValue, 199)], group: 182 },
    Node { next: &[], validators: &[(V::Number, 183), (V::ArbitraryVariableLength, 183), (V::ArbitraryLength, 183), (V::Any, 200), (V::ArbitraryVariable, 200), (V::ArbitraryValue, 200)], group: 183 },
    Node { next: &[("dashed", 863), ("dotted", 864), ("double", 865), ("hidden", 866), ("none", 867), ("solid", 862), ("x", 852), ("y", 854)], validators: &[(V::Any, 201), (V::ArbitraryVariable, 201), (V::ArbitraryValue, 201)], group: NONE },
    Node { next: &[("reverse", 853)], validators: &[(V::Number, 184), (V::ArbitraryVariableLength, 184), (V::ArbitraryLength, 184)], group: 184 },
    Node { next: &[], validators: &[], group: 185 },
    Node { next: &[("reverse", 855)], validators: &[(V::Number, 186), (V::ArbitraryVariableLength, 186), (V::ArbitraryLength, 186)], group: 186 },
    Node { next: &[], validators: &[], group: 187 },
    Node { next: &[], validators: &[], group: 188 },
    Node { next: &[], validators: &[], group: 188 },
    Node { next: &[], validators: &[], group: 188 },
    Node { next: &[], validators: &[], group: 188 },
    Node { next: &[], validators: &[], group: 188 },
    Node { next: &[], validators: &[], group: 188 },
    Node { next: &[], validators: &[], group: 189 },
    Node { next: &[], validators: &[], group: 189 },
    Node { next: &[], validators: &[], group: 189 },
    Node { next: &[], validators: &[], group: 189 },
    Node { next: &[], validators: &[], group: 189 },
    Node { next: &[], validators: &[], group: 189 },
    Node { next: &[("dashed", 870), ("dotted", 871), ("double", 872), ("hidden", 874), ("none", 873), ("offset", 875), ("solid", 869)], validators: &[(V::Number, 204), (V::ArbitraryVariableLength, 204), (V::ArbitraryLength, 204), (V::Any, 205), (V::ArbitraryVariable, 205), (V::ArbitraryValue, 205)], group: 204 },
    Node { next: &[], validators: &[], group: 202 },
    Node { next: &[], validators: &[], group: 202 },
    Node { next: &[], validators: &[], group: 202 },
    Node { next: &[], validators: &[], group: 202 },
    Node { next: &[], validators: &[], group: 202 },
    Node { next: &[], validators: &[], group: 202 },
    Node { next: &[], validators: &[(V::Number, 203), (V::ArbitraryVariable, 203), (V::ArbitraryValue, 203)], group: NONE },
    Node { next: &[("inner", 877), ("none", 878)], validators: &[(V::TshirtSize, 206), (V::ArbitraryVariableShadow, 206), (V::ArbitraryShadow, 206), (V::Any, 207), (V::ArbitraryVariable, 207), (V::ArbitraryValue, 207)], group: 206 },
    Node { next: &[], validators: &[], group: 206 },
    Node { next: &[], validators: &[], group: 206 },
    Node { next: &[("none", 880)], validators: &[(V::TshirtSize, 208), (V::ArbitraryVariableShadow, 208), (V::ArbitraryShadow, 208), (V::Any, 209), (V::ArbitraryVariable, 209), (V::ArbitraryValue, 209)], group: NONE },
    Node { next: &[], validators: &[], group: 208 },
    Node { next: &[("inset", 882), ("offset", 883)], validators: &[(V::Number, 210), (V::ArbitraryVariableLength, 210), (V::ArbitraryLength, 210), (V::Any, 212), (V::ArbitraryVariable, 212), (V::ArbitraryValue, 212)], group: 210 },
    Node { next: &[], validators: &[], group: 211 },
    Node { next: &[], validators: &[(V::Number, 213), (V::ArbitraryLength, 213), (V::Any, 214), (V::ArbitraryVariable, 214), (V::ArbitraryValue, 214)], group: NONE },
    Node { next: &[], validators: &[(V::Number, 215), (V::ArbitraryVariableLength, 215), (V::ArbitraryLength, 215), (V::Any, 216), (V::ArbitraryVariable, 216), (V::ArbitraryValue, 216)], group: 215 },
    Node { next: &[("none", 886)], validators: &[(V::TshirtSize, 217), (V::ArbitraryVariableShadow, 217), (V::ArbitraryShadow, 217), (V::Any, 218), (V::ArbitraryVariable, 218), (V::ArbitraryValue, 218)], group: NONE },
    Node { next: &[], validators: &[], group: 217 },
    Node { next: &[], validators: &[(V::Number, 219), (V::ArbitraryVariable, 219), (V::ArbitraryValue, 219)], group: NONE },
    Node { next: &[("blend", 889)], validators: &[], group: NONE },
    Node { next: &[("color", 896), ("darken", 894), ("difference", 903), ("exclusion", 904), ("hard", 899), ("hue", 905), ("lighten", 895), ("luminosity", 907), ("multiply", 891), ("normal", 890), ("overlay", 893), ("plus", 908), ("saturation", 906), ("screen", 892), ("soft", 901)], validators: &[], group: NONE },
    Node { next: &[], validators: &[], group: 220 },
    Node { next: &[], validators: &[], group: 220 },
    Node { next: &[], validators: &[], group: 220 },
    Node { next: &[], validators: &[], group: 220 },
    Node { next: &[], validators: &[], group: 220 },
    Node { next: &[], validators: &[], group: 220 },
    Node { next: &[("burn", 898), ("dodge", 897)], validators: &[], group: 220 },
    Node { next: &[], validators: &[], group: 220 },
    Node { next: &[], validators: &[], group: 220 },
    Node { next: &[("light", 900)], validators: &[], group: NONE },
    Node { next: &[], validators: &[], group: 220 },
    Node { next: &[("light", 902)], validators: &[], group: NONE },
    Node { next: &[], validators: &[], group: 220 },
    Node { next: &[], validators: &[], group: 220 },
    Node { next: &[], validators: &[], group: 220 },
    Node { next: &[], validators: &[], group: 220 },
    Node { next: &[], validators: &[], group: 220 },
    Node { next: &[], validators: &[], group: 220 },
    Node { next: &[("darker", 909), ("lighter", 910)], validators: &[], group: NONE },
    Node { next: &[], validators: &[], group: 220 },
    Node { next: &[], validators: &[], group: 220 },
    Node { next: &[("color", 918), ("darken", 916), ("difference", 925), ("exclusion", 926), ("hard", 921), ("hue", 927), ("lighten", 917), ("luminosity", 929), ("multiply", 913), ("normal", 912), ("overlay", 915), ("saturation", 928), ("screen", 914), ("soft", 923)], validators: &[], group: NONE },
    Node { next: &[], validators: &[], group: 221 },
    Node { next: &[], validators: &[], group: 221 },
    Node { next: &[], validators: &[], group: 221 },
    Node { next: &[], validators: &[], group: 221 },
    Node { next: &[], validators: &[], group: 221 },
    Node { next: &[], validators: &[], group: 221 },
    Node { next: &[("burn", 920), ("dodge", 919)], validators: &[], group: 221 },
    Node { next: &[], validators: &[], group: 221 },
    Node { next: &[], validators: &[], group: 221 },
    Node { next: &[("light", 922)], validators: &[], group: NONE },
    Node { next: &[], validators: &[], group: 221 },
    Node { next: &[("light", 924)], validators: &[], group: NONE },
    Node { next: &[], validators: &[], group: 221 },
    Node { next: &[], validators: &[], group: 221 },
    Node { next: &[], validators: &[], group: 221 },
    Node { next: &[], validators: &[], group: 221 },
    Node { next: &[], validators: &[], group: 221 },
    Node { next: &[], validators: &[], group: 221 },
    Node { next: &[("add", 940), ("alpha", 993), ("auto", 1023), ("b", 953), ("bottom", 1005), ("center", 1003), ("clip", 931), ("conic", 990), ("contain", 1025), ("cover", 1024), ("exclude", 943), ("intersect", 942), ("l", 956), ("left", 1006), ("linear", 944), ("luminance", 994), ("match", 995), ("no", 938), ("none", 1030), ("origin", 996), ("position", 1016), ("r", 950), ("radial", 965), ("repeat", 1018), ("right", 1007), ("size", 1026), ("subtract", 941), ("t", 947), ("top", 1004), ("type", 1027), ("x", 959), ("y", 962)], validators: &[(V::ArbitraryVariablePosition, 268), (V::ArbitraryPosition, 268), (V::ArbitraryVariableSize, 270), (V::ArbitrarySize, 270), (V::ArbitraryVariable, 272), (V::ArbitraryValue, 272)], group: NONE },
    Node { next: &[("border", 932), ("content", 934), ("fill", 935), ("padding", 933), ("stroke", 936), ("view", 937)], validators: &[], group: NONE },
    Node { next: &[], validators: &[], group: 222 },
    Node { next: &[], validators: &[], group: 222 },
    Node { next: &[], validators: &[], group: 222 },
    Node { next: &[], validators: &[], group: 222 },
    Node { next: &[], validators: &[], group: 222 },
    Node { next: &[], validators: &[], group: 222 },
    Node { next: &[("clip", 939), ("repeat", 1017)], validators: &[], group: NONE },
    Node { next: &[], validators: &[], group: 222 },
    Node { next: &[], validators: &[], group: 223 },
    Node { next: &[], validators: &[], group: 223 },
    Node { next: &[], validators: &[], group: 223 },
    Node { next: &[], validators: &[], group: 223 },
    Node { next: &[("from", 945), ("to", 946)], validators: &[(V::Number, 224)], group: NONE },
    Node { next: &[], validators: &[(V::Number, 225), (V::Percent, 225), (V::ArbitraryVariablePosition, 225), (V::ArbitraryPosition, 225), (V::Any, 227), (V::ArbitraryVariable, 227), (V::ArbitraryValue, 227)], group: NONE },
    Node { next: &[], validators: &[(V::Number, 226), (V::Percent, 226), (V::ArbitraryVariablePosition, 226), (V::ArbitraryPosition, 226), (V::Any, 228), (V::ArbitraryVariable, 228), (V::ArbitraryValue, 228)], group: NONE },
    Node { next: &[("from", 948), ("to", 949)], validators: &[], group: NONE },
    Node { next: &[], validators: &[(V::Number, 229), (V::Percent, 229), (V::ArbitraryVariablePosition, 229), (V::ArbitraryPosition, 229), (V::Any, 231), (V::ArbitraryVariable, 231), (V::ArbitraryValue, 231)], group: NONE },
    Node { next: &[], validators: &[(V::Number, 230), (V::Percent, 230), (V::ArbitraryVariablePosition, 230), (V::ArbitraryPosition, 230), (V::Any, 232), (V::ArbitraryVariable, 232), (V::ArbitraryValue, 232)], group: NONE },
    Node { next: &[("from", 951), ("to", 952)], validators: &[], group: NONE },
    Node { next: &[], validators: &[(V::Number, 233), (V::Percent, 233), (V::ArbitraryVariablePosition, 233), (V::ArbitraryPosition, 233), (V::Any, 235), (V::ArbitraryVariable, 235), (V::ArbitraryValue, 235)], group: NONE },
    Node { next: &[], validators: &[(V::Number, 234), (V::Percent, 234), (V::ArbitraryVariablePosition, 234), (V::ArbitraryPosition, 234), (V::Any, 236), (V::ArbitraryVariable, 236), (V::ArbitraryValue, 236)], group: NONE },
    Node { next: &[("from", 954), ("to", 955)], validators: &[], group: NONE },
    Node { next: &[], validators: &[(V::Number, 237), (V::Percent, 237), (V::ArbitraryVariablePosition, 237), (V::ArbitraryPosition, 237), (V::Any, 239), (V::ArbitraryVariable, 239), (V::ArbitraryValue, 239)], group: NONE },
    Node { next: &[], validators: &[(V::Number, 238), (V::Percent, 238), (V::ArbitraryVariablePosition, 238), (V::ArbitraryPosition, 238), (V::Any, 240), (V::ArbitraryVariable, 240), (V::ArbitraryValue, 240)], group: NONE },
    Node { next: &[("from", 957), ("to", 958)], validators: &[], group: NONE },
    Node { next: &[], validators: &[(V::Number, 241), (V::Percent, 241), (V::ArbitraryVariablePosition, 241), (V::ArbitraryPosition, 241), (V::Any, 243), (V::ArbitraryVariable, 243), (V::ArbitraryValue, 243)], group: NONE },
    Node { next: &[], validators: &[(V::Number, 242), (V::Percent, 242), (V::ArbitraryVariablePosition, 242), (V::ArbitraryPosition, 242), (V::Any, 244), (V::ArbitraryVariable, 244), (V::ArbitraryValue, 244)], group: NONE },
    Node { next: &[("from", 960), ("to", 961)], validators: &[], group: NONE },
    Node { next: &[], validators: &[(V::Number, 245), (V::Percent, 245), (V::ArbitraryVariablePosition, 245), (V::ArbitraryPosition, 245), (V::Any, 247), (V::ArbitraryVariable, 247), (V::ArbitraryValue, 247)], group: NONE },
    Node { next: &[], validators: &[(V::Number, 246), (V::Percent, 246), (V::ArbitraryVariablePosition, 246), (V::ArbitraryPosition, 246), (V::Any, 248), (V::ArbitraryVariable, 248), (V::ArbitraryValue, 248)], group: NONE },
    Node { next: &[("from", 963), ("to", 964)], validators: &[], group: NONE },
    Node { next: &[], validators: &[(V::Number, 249), (V::Percent, 249), (V::ArbitraryVariablePosition, 249), (V::ArbitraryPosition, 249), (V::Any, 251), (V::ArbitraryVariable, 251), (V::ArbitraryValue, 251)], group: NONE },
    Node { next: &[], validators: &[(V::Number, 250), (V::Percent, 250), (V::ArbitraryVariablePosition, 250), (V::ArbitraryPosition, 250), (V::Any, 252), (V::ArbitraryVariable, 252), (V::ArbitraryValue, 252)], group: NONE },
    Node { next: &[("at", 976), ("circle", 968), ("closest", 970), ("ellipse", 969), ("farthest", 973), ("from", 966), ("to", 967)], validators: &[(V::ArbitraryVariable, 253), (V::ArbitraryValue, 253)], group: NONE },
    Node { next: &[], validators: &[(V::Number, 254), (V::Percent, 254), (V::ArbitraryVariablePosition, 254), (V::ArbitraryPosition, 254), (V::Any, 256), (V::ArbitraryVariable, 256), (V::ArbitraryValue, 256)], group: NONE },
    Node { next: &[], validators: &[(V::Number, 255), (V::Percent, 255), (V::ArbitraryVariablePosition, 255), (V::ArbitraryPosition, 255), (V::Any, 257), (V::ArbitraryVariable, 257), (V::ArbitraryValue, 257)], group: NONE },
    Node { next: &[], validators: &[], group: 258 },
    Node { next: &[], validators: &[], group: 258 },
    Node { next: &[("corner", 972), ("side", 971)], validators: &[], group: NONE },
    Node { next: &[], validators: &[], group: 259 },
    Node { next: &[], validators: &[], group: 259 },
    Node { next: &[("corner", 975), ("side", 974)], validators: &[], group: NONE },
    Node { next: &[], validators: &[], group: 259 },
    Node { next: &[], validators: &[], group: 259 },
    Node { next: &[("bottom", 979), ("center", 977), ("left", 980), ("right", 981), ("top", 978)], validators: &[], group: NONE },
    Node { next: &[], validators: &[], group: 260 },
    Node { next: &[("left", 982), ("right", 984)], validators: &[], group: 260 },
    Node { next: &[("left", 988), ("right", 986)], validators: &[], group: 260 },
    Node { next: &[("bottom", 989), ("top", 983)], validators: &[], group: 260 },
    Node { next: &[("bottom", 987), ("top", 985)], validators: &[], group: 260 },
    Node { next: &[], validators: &[], group: 260 },
    Node { next: &[], validators: &[], group: 260 },
    Node { next: &[], validators: &[], group: 260 },
    Node { next: &[], validators: &[], group: 260 },
    Node { next: &[], validators: &[], group: 260 },
    Node { next: &[], validators: &[], group: 260 },
    Node { next: &[], validators: &[], group: 260 },
    Node { next: &[], validators: &[], group: 260 },
    Node { next: &[("from", 991), ("to", 992)], validators: &[(V::Number, 261)], group: NONE },
    Node { next: &[], validators: &[(V::Number, 262), (V::Percent, 262), (V::ArbitraryVariablePosition, 262), (V::ArbitraryPosition, 262), (V::Any, 264), (V::ArbitraryVariable, 264), (V::ArbitraryValue, 264)], group: NONE },
    Node { next: &[], validators: &[(V::Number, 263), (V::Percent, 263), (V::ArbitraryVariablePosition, 263), (V::ArbitraryPosition, 263), (V::Any, 265), (V::ArbitraryVariable, 265), (V::ArbitraryValue, 265)], group: NONE },
    Node { next: &[], validators: &[], group: 266 },
    Node { next: &[], validators: &[], group: 266 },
    Node { next: &[], validators: &[], group: 266 },
    Node { next: &[("border", 997), ("content", 999), ("fill", 1000), ("padding", 998), ("stroke", 1001), ("view", 1002)], validators: &[], group: NONE },
    Node { next: &[], validators: &[], group: 267 },
    Node { next: &[], validators: &[], group: 267 },
    Node { next: &[], validators: &[], group: 267 },
    Node { next: &[], validators: &[], group: 267 },
    Node { next: &[], validators: &[], group: 267 },
    Node { next: &[], validators: &[], group: 267 },
    Node { next: &[], validators: &[], group: 268 },
    Node { next: &[("left", 1008), ("right", 1010)], validators: &[], group: 268 },
    Node { next: &[("left", 1014), ("right", 1012)], validators: &[], group: 268 },
    Node { next: &[("bottom", 1015), ("top", 1009)], validators: &[], group: 268 },
    Node { next: &[("bottom", 1013), ("top", 1011)], validators: &[], group: 268 },
    Node { next: &[], validators: &[], group: 268 },
    Node { next: &[], validators: &[], group: 268 },
    Node { next: &[], validators: &[], group: 268 },
    Node { next: &[], validators: &[], group: 268 },
    Node { next: &[], validators: &[], group: 268 },
    Node { next: &[], validators: &[], group: 268 },
    Node { next: &[], validators: &[], group: 268 },
    Node { next: &[], validators: &[], group: 268 },
    Node { next: &[], validators: &[(V::ArbitraryVariable, 268), (V::ArbitraryValue, 268)], group: NONE },
    Node { next: &[], validators: &[], group: 269 },
    Node { next: &[("round", 1022), ("space", 1021), ("x", 1019), ("y", 1020)], validators: &[], group: 269 },
    Node { next: &[], validators: &[], group: 269 },
    Node { next: &[], validators: &[], group: 269 },
    Node { next: &[], validators: &[], group: 269 },
    Node { next: &[], validators: &[], group: 269 },
    Node { next: &[], validators: &[], group: 270 },
    Node { next: &[], validators: &[], group: 270 },
    Node { next: &[], validators: &[], group: 270 },
    Node { next: &[], validators: &[(V::ArbitraryVariable, 270), (V::ArbitraryValue, 270)], group: NONE },
    Node { next: &[("alpha", 1028), ("luminance", 1029)], validators: &[], group: NONE },
    Node { next: &[], validators: &[], group: 271 },
    Node { next: &[], validators: &[], group: 271 },
    Node { next: &[], validators: &[], group: 272 },
    Node { next: &[("none", 1032)], validators: &[(V::ArbitraryVariable, 273), (V::ArbitraryValue, 273)], group: 273 },
    Node { next: &[], validators: &[], group: 273 },
    Node { next: &[("none", 1034)], validators: &[(V::TshirtSize, 274), (V::ArbitraryVariable, 274), (V::ArbitraryValue, 274)], group: 274 },
    Node { next: &[], validators: &[], group: 274 },
    Node { next: &[], validators: &[(V::Number, 275), (V::ArbitraryVariable, 275), (V::ArbitraryValue, 275)], group: NONE },
    Node { next: &[], validators: &[(V::Number, 276), (V::ArbitraryVariable, 276), (V::ArbitraryValue, 276)], group: NONE },
    Node { next: &[("shadow", 1038)], validators: &[], group: NONE },
    Node { next: &[("none", 1039)], validators: &[(V::TshirtSize, 277), (V::ArbitraryVariableShadow, 277), (V::ArbitraryShadow, 277), (V::Any, 278), (V::ArbitraryVariable, 278), (V::ArbitraryValue, 278)], group: 277 },
    Node { next: &[], validators: &[], group: 277 },
    Node { next: &[], validators: &[(V::Number, 279), (V::ArbitraryVariable, 279), (V::ArbitraryValue, 279)], group: 279 },
    Node { next: &[("rotate", 1042)], validators: &[], group: NONE },
    Node { next: &[], validators: &[(V::Number, 280), (V::ArbitraryVariable, 280), (V::ArbitraryValue, 280)], group: NONE },
    Node { next: &[], validators: &[(V::Number, 281), (V::ArbitraryVariable, 281), (V::ArbitraryValue, 281)], group: 281 },
    Node { next: &[], validators: &[(V::Number, 282), (V::ArbitraryVariable, 282), (V::ArbitraryValue, 282)], group: NONE },
    Node { next: &[], validators: &[(V::Number, 283), (V::ArbitraryVariable, 283), (V::ArbitraryValue, 283)], group: 283 },
    Node { next: &[("blur", 1049), ("brightness", 1051), ("contrast", 1052), ("filter", 1047), ("grayscale", 1053), ("hue", 1054), ("invert", 1056), ("opacity", 1057), ("saturate", 1058), ("sepia", 1059)], validators: &[], group: NONE },
    Node { next: &[("none", 1048)], validators: &[(V::ArbitraryVariable, 284), (V::ArbitraryValue, 284)], group: 284 },
    Node { next: &[], validators: &[], group: 284 },
    Node { next: &[("none", 1050)], validators: &[(V::TshirtSize, 285), (V::ArbitraryVariable, 285), (V::ArbitraryValue, 285)], group: 285 },
    Node { next: &[], validators: &[], group: 285 },
    Node { next: &[], validators: &[(V::Number, 286), (V::ArbitraryVariable, 286), (V::ArbitraryValue, 286)], group: NONE },
    Node { next: &[], validators: &[(V::Number, 287), (V::ArbitraryVariable, 287), (V::ArbitraryValue, 287)], group: NONE },
    Node { next: &[], validators: &[(V::Number, 288), (V::ArbitraryVariable, 288), (V::ArbitraryValue, 288)], group: 288 },
    Node { next: &[("rotate", 1055)], validators: &[], group: NONE },
    Node { next: &[], validators: &[(V::Number, 289), (V::ArbitraryVariable, 289), (V::ArbitraryValue, 289)], group: NONE },
    Node { next: &[], validators: &[(V::Number, 290), (V::ArbitraryVariable, 290), (V::ArbitraryValue, 290)], group: 290 },
    Node { next: &[], validators: &[(V::Number, 291), (V::ArbitraryVariable, 291), (V::ArbitraryValue, 291)], group: NONE },
    Node { next: &[], validators: &[(V::Number, 292), (V::ArbitraryVariable, 292), (V::ArbitraryValue, 292)], group: NONE },
    Node { next: &[], validators: &[(V::Number, 293), (V::ArbitraryVariable, 293), (V::ArbitraryValue, 293)], group: 293 },
    Node { next: &[], validators: &[], group: 294 },
    Node { next: &[], validators: &[], group: 294 },
    Node { next: &[("px", 1063), ("x", 1064), ("y", 1066)], validators: &[(V::ArbitraryVariable, 295), (V::ArbitraryValue, 295), (V::Number, 295)], group: NONE },
    Node { next: &[], validators: &[], group: 295 },
    Node { next: &[("px", 1065)], validators: &[(V::ArbitraryVariable, 296), (V::ArbitraryValue, 296), (V::Number, 296)], group: NONE },
    Node { next: &[], validators: &[], group: 296 },
    Node { next: &[("px", 1067)], validators: &[(V::ArbitraryVariable, 297), (V::ArbitraryValue, 297), (V::Number, 297)], group: NONE },
    Node { next: &[], validators: &[], group: 297 },
    Node { next: &[], validators: &[], group: 298 },
    Node { next: &[], validators: &[], group: 298 },
    Node { next: &[("bottom", 1072), ("top", 1071)], validators: &[], group: NONE },
    Node { next: &[], validators: &[], group: 299 },
    Node { next: &[], validators: &[], group: 299 },
    Node { next: &[("all", 1074), ("colors", 1075), ("discrete", 1081), ("none", 1079), ("normal", 1080), ("opacity", 1076), ("shadow", 1077), ("transform", 1078)], validators: &[(V::ArbitraryVariable, 300), (V::ArbitraryValue, 300)], group: 300 },
    Node { next: &[], validators: &[], group: 300 },
    Node { next: &[], validators: &[], group: 300 },
    Node { next: &[], validators: &[], group: 300 },
    Node { next: &[], validators: &[], group: 300 },
    Node { next: &[], validators: &[], group: 300 },
    Node { next: &[], validators: &[], group: 300 },
    Node { next: &[], validators: &[], group: 301 },
    Node { next: &[], validators: &[], group: 301 },
    Node { next: &[("initial", 1083)], validators: &[(V::Number, 302), (V::ArbitraryVariable, 302), (V::ArbitraryValue, 302)], group: NONE },
    Node { next: &[], validators: &[], group: 302 },
    Node { next: &[("in", 1087), ("initial", 1086), ("linear", 1085), ("out", 1088)], validators: &[(V::ArbitraryVariable, 303), (V::ArbitraryValue, 303)], group: NONE },
    Node { next: &[], validators: &[], group: 303 },
    Node { next: &[], validators: &[], group: 303 },
    Node { next: &[("out", 1089)], validators: &[], group: 303 },
    Node { next: &[], validators: &[], group: 303 },
    Node { next: &[], validators: &[], group: 303 },
    Node { next: &[], validators: &[(V::Number, 304), (V::ArbitraryVariable, 304), (V::ArbitraryValue, 304)], group: NONE },
    Node { next: &[("bounce", 1096), ("none", 1092), ("ping", 1094), ("pulse", 1095), ("spin", 1093)], validators: &[(V::ArbitraryVariable, 305), (V::ArbitraryValue, 305)], group: NONE },
    Node { next: &[], validators: &[], group: 305 },
    Node { next: &[], validators: &[], group: 305 },
    Node { next: &[], validators: &[], group: 305 },
    Node { next: &[], validators: &[], group: 305 },
    Node { next: &[], validators: &[], group: 305 },
    Node { next: &[("hidden", 1098), ("visible", 1099)], validators: &[], group: NONE },
    Node { next: &[], validators: &[], group: 306 },
    Node { next: &[], validators: &[], group: 306 },
    Node { next: &[("distant", 1105), ("dramatic", 1101), ("midrange", 1104), ("near", 1102), ("none", 1106), ("normal", 1103), ("origin", 1107)], validators: &[(V::ArbitraryVariable, 307), (V::ArbitraryValue, 307)], group: NONE },
    Node { next: &[], validators: &[], group: 307 },
    Node { next: &[], validators: &[], group: 307 },
    Node { next: &[], validators: &[], group: 307 },
    Node { next: &[], validators: &[], group: 307 },
    Node { next: &[], validators: &[], group: 307 },
    Node { next: &[], validators: &[], group: 307 },
    Node { next: &[("bottom", 1110), ("center", 1108), ("left", 1111), ("right", 1112), ("top", 1109)], validators: &[(V::ArbitraryVariable, 308), (V::ArbitraryValue, 308)], group: NONE },
    Node { next: &[], validators: &[], group: 308 },
    Node { next: &[("left", 1113), ("right", 1115)], validators: &[], group: 308 },
    Node { next: &[("left", 1119), ("right", 1117)], validators: &[], group: 308 },
    Node { next: &[("bottom", 1120), ("top", 1114)], validators: &[], group: 308 },
    Node { next: &[("bottom", 1118), ("top", 1116)], validators: &[], group: 308 },
    Node { next: &[], validators: &[], group: 308 },
    Node { next: &[], validators: &[], group: 308 },
    Node { next: &[], validators: &[], group: 308 },
    Node { next: &[], validators: &[], group: 308 },
    Node { next: &[], validators: &[], group: 308 },
    Node { next: &[], validators: &[], group: 308 },
    Node { next: &[], validators: &[], group: 308 },
    Node { next: &[], validators: &[], group: 308 },
    Node { next: &[("none", 1122), ("x", 1123), ("y", 1125), ("z", 1127)], validators: &[(V::Number, 309), (V::ArbitraryVariable, 309), (V::ArbitraryValue, 309)], group: NONE },
    Node { next: &[], validators: &[], group: 309 },
    Node { next: &[("none", 1124)], validators: &[(V::Number, 310), (V::ArbitraryVariable, 310), (V::ArbitraryValue, 310)], group: NONE },
    Node { next: &[], validators: &[], group: 310 },
    Node { next: &[("none", 1126)], validators: &[(V::Number, 311), (V::ArbitraryVariable, 311), (V::ArbitraryValue, 311)], group: NONE },
    Node { next: &[], validators: &[], group: 311 },
    Node { next: &[("none", 1128)], validators: &[(V::Number, 312), (V::ArbitraryVariable, 312), (V::ArbitraryValue, 312)], group: NONE },
    Node { next: &[], validators: &[], group: 312 },
    Node { next: &[("3d", 1137), ("none", 1130), ("x", 1131), ("y", 1133), ("z", 1135)], validators: &[(V::Number, 313), (V::ArbitraryVariable, 313), (V::ArbitraryValue, 313)], group: NONE },
    Node { next: &[], validators: &[], group: 313 },
    Node { next: &[("none", 1132)], validators: &[(V::Number, 314), (V::ArbitraryVariable, 314), (V::ArbitraryValue, 314)], group: NONE },
    Node { next: &[], validators: &[], group: 314 },
    Node { next: &[("none", 1134)], validators: &[(V::Number, 315), (V::ArbitraryVariable, 315), (V::ArbitraryValue, 315)], group: NONE },
    Node { next: &[], validators: &[], group: 315 },
    Node { next: &[("none", 1136)], validators: &[(V::Number, 316), (V::ArbitraryVariable, 316), (V::ArbitraryValue, 316)], group: NONE },
    Node { next: &[], validators: &[], group: 316 },
    Node { next: &[], validators: &[], group: 317 },
    Node { next: &[("x", 1139), ("y", 1140)], validators: &[(V::Number, 318), (V::ArbitraryVariable, 318), (V::ArbitraryValue, 318)], group: NONE },
    Node { next: &[], validators: &[(V::Number, 319), (V::ArbitraryVariable, 319), (V::ArbitraryValue, 319)], group: NONE },
    Node { next: &[], validators: &[(V::Number, 320), (V::ArbitraryVariable, 320), (V::ArbitraryValue, 320)], group: NONE },
    Node { next: &[("3d", 1159), ("cpu", 1144), ("flat", 1160), ("gpu", 1143), ("none", 1142)], validators: &[(V::ArbitraryVariable, 321), (V::ArbitraryValue, 321)], group: 321 },
    Node { next: &[], validators: &[], group: 321 },
    Node { next: &[], validators: &[], group: 321 },
    Node { next: &[], validators: &[], group: 321 },
    Node { next: &[("bottom", 1148), ("center", 1146), ("left", 1149), ("right", 1150), ("top", 1147)], validators: &[(V::ArbitraryVariable, 322), (V::ArbitraryValue, 322)], group: NONE },
    Node { next: &[], validators: &[], group: 322 },
    Node { next: &[("left", 1151), ("right", 1153)], validators: &[], group: 322 },
    Node { next: &[("left", 1157), ("right", 1155)], validators: &[], group: 322 },
    Node { next: &[("bottom", 1158), ("top", 1152)], validators: &[], group: 322 },
    Node { next: &[("bottom", 1156), ("top", 1154)], validators: &[], group: 322 },
    Node { next: &[], validators: &[], group: 322 },
    Node { next: &[], validators: &[], group: 322 },
    Node { next: &[], validators: &[], group: 322 },
    Node { next: &[], validators: &[], group: 322 },
    Node { next: &[], validators: &[], group: 322 },
    Node { next: &[], validators: &[], group: 322 },
    Node { next: &[], validators: &[], group: 322 },
    Node { next: &[], validators: &[], group: 322 },
    Node { next: &[], validators: &[], group: 323 },
    Node { next: &[], validators: &[], group: 323 },
    Node { next: &[("full", 1162), ("none", 1173), ("px", 1163), ("x", 1164), ("y", 1167), ("z", 1170)], validators: &[(V::Fraction, 324), (V::ArbitraryVariable, 324), (V::ArbitraryValue, 324), (V::Number, 324)], group: NONE },
    Node { next: &[], validators: &[], group: 324 },
    Node { next: &[], validators: &[], group: 324 },
    Node { next: &[("full", 1165), ("px", 1166)], validators: &[(V::Fraction, 325), (V::ArbitraryVariable, 325), (V::ArbitraryValue, 325), (V::Number, 325)], group: NONE },
    Node { next: &[], validators: &[], group: 325 },
    Node { next: &[], validators: &[], group: 325 },
    Node { next: &[("full", 1168), ("px", 1169)], validators: &[(V::Fraction, 326), (V::ArbitraryVariable, 326), (V::ArbitraryValue, 326), (V::Number, 326)], group: NONE },
    Node { next: &[], validators: &[], group: 326 },
    Node { next: &[], validators: &[], group: 326 },
    Node { next: &[("full", 1171), ("px", 1172)], validators: &[(V::Fraction, 327), (V::ArbitraryVariable, 327), (V::ArbitraryValue, 327), (V::Number, 327)], group: NONE },
    Node { next: &[], validators: &[], group: 327 },
    Node { next: &[], validators: &[], group: 327 },
    Node { next: &[], validators: &[], group: 328 },
    Node { next: &[], validators: &[(V::Integer, 329), (V::ArbitraryVariable, 329), (V::ArbitraryValue, 329)], group: NONE },
    Node { next: &[], validators: &[(V::Any, 330), (V::ArbitraryVariable, 330), (V::ArbitraryValue, 330)], group: NONE },
    Node { next: &[("auto", 1178), ("none", 1177)], validators: &[], group: NONE },
    Node { next: &[], validators: &[], group: 331 },
    Node { next: &[], validators: &[], group: 331 },
    Node { next: &[], validators: &[(V::Any, 332), (V::ArbitraryVariable, 332), (V::ArbitraryValue, 332)], group: NONE },
    Node { next: &[("dark", 1182), ("light", 1183), ("normal", 1181), ("only", 1185)], validators: &[], group: NONE },
    Node { next: &[], validators: &[], group: 333 },
    Node { next: &[], validators: &[], group: 333 },
    Node { next: &[("dark", 1184)], validators: &[], group: 333 },
    Node { next: &[], validators: &[], group: 333 },
    Node { next: &[("dark", 1186), ("light", 1187)], validators: &[], group: NONE },
    Node { next: &[], validators: &[], group: 333 },
    Node { next: &[], validators: &[], group: 333 },
    Node { next: &[("alias", 1206), ("all", 1212), ("auto", 1189), ("cell", 1202), ("col", 1214), ("context", 1199), ("copy", 1207), ("crosshair", 1203), ("default", 1190), ("e", 1220), ("ew", 1234), ("grab", 1210), ("grabbing", 1211), ("help", 1195), ("move", 1194), ("n", 1218), ("ne", 1226), ("nesw", 1238), ("no", 1208), ("none", 1198), ("not", 1196), ("ns", 1236), ("nw", 1228), ("nwse", 1240), ("pointer", 1191), ("progress", 1201), ("row", 1216), ("s", 1222), ("se", 1230), ("sw", 1232), ("text", 1193), ("vertical", 1204), ("w", 1224), ("wait", 1192), ("zoom", 1242)], validators: &[(V::ArbitraryVariable, 334), (V::ArbitraryValue, 334)], group: NONE },
    Node { next: &[], validators: &[], group: 334 },
    Node { next: &[], validators: &[], group: 334 },
    Node { next: &[], validators: &[], group: 334 },
    Node { next: &[], validators: &[], group: 334 },
    Node { next: &[], validators: &[], group: 334 },
    Node { next: &[], validators: &[], group: 334 },
    Node { next: &[], validators: &[], group: 334 },
    Node { next: &[("allowed", 1197)], validators: &[], group: NONE },
    Node { next: &[], validators: &[], group: 334 },
    Node { next: &[], validators: &[], group: 334 },
    Node { next: &[("menu", 1200)], validators: &[], group: NONE },
    Node { next: &[], validators: &[], group: 334 },
    Node { next: &[], validators: &[], group: 334 },
    Node { next: &[], validators: &[], group: 334 },
    Node { next: &[], validators: &[], group: 334 },
    Node { next: &[("text", 1205)], validators: &[], group: NONE },
    Node { next: &[], validators: &[], group: 334 },
    Node { next: &[], validators: &[], group: 334 },
    Node { next: &[], validators: &[], group: 334 },
    Node { next: &[("drop", 1209)], validators: &[], group: NONE },
    Node { next: &[], validators: &[], group: 334 },
    Node { next: &[], validators: &[], group: 334 },
    Node { next: &[], validators: &[], group: 334 },
    Node { next: &[("scroll", 1213)], validators: &[], group: NONE },
    Node { next: &[], validators: &[], group: 334 },
    Node { next: &[("resize", 1215)], validators: &[], group: NONE },
    Node { next: &[], validators: &[], group: 334 },
    Node { next: &[("resize", 1217)], validators: &[], group: NONE },
    Node { next: &[], validators: &[], group: 334 },
    Node { next: &[("resize", 1219)], validators: &[], group: NONE },
    Node { next: &[], validators: &[], group: 334 },
    Node { next: &[("resize", 1221)], validators: &[], group: NONE },
    Node { next: &[], validators: &[], group: 334 },
    Node { next: &[("resize", 1223)], validators: &[], group: NONE },
    Node { next: &[], validators: &[], group: 334 },
    Node { next: &[("resize", 1225)], validators: &[], group: NONE },
    Node { next: &[], validators: &[], group: 334 },
    Node { next: &[("resize", 1227)], validators: &[], group: NONE },
    Node { next: &[], validators: &[], group: 334 },
    Node { next: &[("resize", 1229)], validators: &[], group: NONE },
    Node { next: &[], validators: &[], group: 334 },
    Node { next: &[("resize", 1231)], validators: &[], group: NONE },
    Node { next: &[], validators: &[], group: 334 },
    Node { next: &[("resize", 1233)], validators: &[], group: NONE },
    Node { next: &[], validators: &[], group: 334 },
    Node { next: &[("resize", 1235)], validators: &[], group: NONE },
    Node { next: &[], validators: &[], group: 334 },
    Node { next: &[("resize", 1237)], validators: &[], group: NONE },
    Node { next: &[], validators: &[], group: 334 },
    Node { next: &[("resize", 1239)], validators: &[], group: NONE },
    Node { next: &[], validators: &[], group: 334 },
    Node { next: &[("resize", 1241)], validators: &[], group: NONE },
    Node { next: &[], validators: &[], group: 334 },
    Node { next: &[("in", 1243), ("out", 1244)], validators: &[], group: NONE },
    Node { next: &[], validators: &[], group: 334 },
    Node { next: &[], validators: &[], group: 334 },
    Node { next: &[("sizing", 1246)], validators: &[], group: NONE },
    Node { next: &[("content", 1248), ("fixed", 1247)], validators: &[], group: NONE },
    Node { next: &[], validators: &[], group: 335 },
    Node { next: &[], validators: &[], group: 335 },
    Node { next: &[("events", 1250)], validators: &[], group: NONE },
    Node { next: &[("auto", 1251), ("none", 1252)], validators: &[], group: NONE },
    Node { next: &[], validators: &[], group: 336 },
    Node { next: &[], validators: &[], group: 336 },
    Node { next: &[("none", 1254), ("x", 1256), ("y", 1255)], validators: &[], group: 337 },
    Node { next: &[], validators: &[], group: 337 },
    Node { next: &[], validators: &[], group: 337 },
    Node { next: &[], validators: &[], group: 337 },
    Node { next: &[("auto", 1258), ("m", 1270), ("mb", 1288), ("mbe", 1282), ("mbs", 1280), ("me", 1278), ("ml", 1290), ("mr", 1286), ("ms", 1276), ("mt", 1284), ("mx", 1272), ("my", 1274), ("p", 1292), ("pb", 1310), ("pbe", 1304), ("pbs", 1302), ("pe", 1300), ("pl", 1312), ("pr", 1308), ("ps", 1298), ("pt", 1306), ("px", 1294), ("py", 1296), ("smooth", 1259)], validators: &[], group: NONE },
    Node { next: &[], validators: &[], group: 338 },
    Node { next: &[], validators: &[], group: 338 },
    Node { next: &[("auto", 1267), ("gutter", 1263), ("none", 1269), ("thin", 1268), ("thumb", 1261), ("track", 1262)], validators: &[], group: NONE },
    Node { next: &[], validators: &[(V::Any, 339), (V::ArbitraryVariable, 339), (V::ArbitraryValue, 339)], group: NONE },
    Node { next: &[], validators: &[(V::Any, 340), (V::ArbitraryVariable, 340), (V::ArbitraryValue, 340)], group: NONE },
    Node { next: &[("auto", 1264), ("both", 1266), ("stable", 1265)], validators: &[], group: NONE },
    Node { next: &[], validators: &[], group: 341 },
    Node { next: &[], validators: &[], group: 341 },
    Node { next: &[], validators: &[], group: 341 },
    Node { next: &[], validators: &[], group: 342 },
    Node { next: &[], validators: &[], group: 342 },
    Node { next: &[], validators: &[], group: 342 },
    Node { next: &[("px", 1271)], validators: &[(V::ArbitraryVariable, 343), (V::ArbitraryValue, 343), (V::Number, 343)], group: NONE },
    Node { next: &[], validators: &[], group: 343 },
    Node { next: &[("px", 1273)], validators: &[(V::ArbitraryVariable, 344), (V::ArbitraryValue, 344), (V::Number, 344)], group: NONE },
    Node { next: &[], validators: &[], group: 344 },
    Node { next: &[("px", 1275)], validators: &[(V::ArbitraryVariable, 345), (V::ArbitraryValue, 345), (V::Number, 345)], group: NONE },
    Node { next: &[], validators: &[], group: 345 },
    Node { next: &[("px", 1277)], validators: &[(V::ArbitraryVariable, 346), (V::ArbitraryValue, 346), (V::Number, 346)], group: NONE },
    Node { next: &[], validators: &[], group: 346 },
    Node { next: &[("px", 1279)], validators: &[(V::ArbitraryVariable, 347), (V::ArbitraryValue, 347), (V::Number, 347)], group: NONE },
    Node { next: &[], validators: &[], group: 347 },
    Node { next: &[("px", 1281)], validators: &[(V::ArbitraryVariable, 348), (V::ArbitraryValue, 348), (V::Number, 348)], group: NONE },
    Node { next: &[], validators: &[], group: 348 },
    Node { next: &[("px", 1283)], validators: &[(V::ArbitraryVariable, 349), (V::ArbitraryValue, 349), (V::Number, 349)], group: NONE },
    Node { next: &[], validators: &[], group: 349 },
    Node { next: &[("px", 1285)], validators: &[(V::ArbitraryVariable, 350), (V::ArbitraryValue, 350), (V::Number, 350)], group: NONE },
    Node { next: &[], validators: &[], group: 350 },
    Node { next: &[("px", 1287)], validators: &[(V::ArbitraryVariable, 351), (V::ArbitraryValue, 351), (V::Number, 351)], group: NONE },
    Node { next: &[], validators: &[], group: 351 },
    Node { next: &[("px", 1289)], validators: &[(V::ArbitraryVariable, 352), (V::ArbitraryValue, 352), (V::Number, 352)], group: NONE },
    Node { next: &[], validators: &[], group: 352 },
    Node { next: &[("px", 1291)], validators: &[(V::ArbitraryVariable, 353), (V::ArbitraryValue, 353), (V::Number, 353)], group: NONE },
    Node { next: &[], validators: &[], group: 353 },
    Node { next: &[("px", 1293)], validators: &[(V::ArbitraryVariable, 354), (V::ArbitraryValue, 354), (V::Number, 354)], group: NONE },
    Node { next: &[], validators: &[], group: 354 },
    Node { next: &[("px", 1295)], validators: &[(V::ArbitraryVariable, 355), (V::ArbitraryValue, 355), (V::Number, 355)], group: NONE },
    Node { next: &[], validators: &[], group: 355 },
    Node { next: &[("px", 1297)], validators: &[(V::ArbitraryVariable, 356), (V::ArbitraryValue, 356), (V::Number, 356)], group: NONE },
    Node { next: &[], validators: &[], group: 356 },
    Node { next: &[("px", 1299)], validators: &[(V::ArbitraryVariable, 357), (V::ArbitraryValue, 357), (V::Number, 357)], group: NONE },
    Node { next: &[], validators: &[], group: 357 },
    Node { next: &[("px", 1301)], validators: &[(V::ArbitraryVariable, 358), (V::ArbitraryValue, 358), (V::Number, 358)], group: NONE },
    Node { next: &[], validators: &[], group: 358 },
    Node { next: &[("px", 1303)], validators: &[(V::ArbitraryVariable, 359), (V::ArbitraryValue, 359), (V::Number, 359)], group: NONE },
    Node { next: &[], validators: &[], group: 359 },
    Node { next: &[("px", 1305)], validators: &[(V::ArbitraryVariable, 360), (V::ArbitraryValue, 360), (V::Number, 360)], group: NONE },
    Node { next: &[], validators: &[], group: 360 },
    Node { next: &[("px", 1307)], validators: &[(V::ArbitraryVariable, 361), (V::ArbitraryValue, 361), (V::Number, 361)], group: NONE },
    Node { next: &[], validators: &[], group: 361 },
    Node { next: &[("px", 1309)], validators: &[(V::ArbitraryVariable, 362), (V::ArbitraryValue, 362), (V::Number, 362)], group: NONE },
    Node { next: &[], validators: &[], group: 362 },
    Node { next: &[("px", 1311)], validators: &[(V::ArbitraryVariable, 363), (V::ArbitraryValue, 363), (V::Number, 363)], group: NONE },
    Node { next: &[], validators: &[], group: 363 },
    Node { next: &[("px", 1313)], validators: &[(V::ArbitraryVariable, 364), (V::ArbitraryValue, 364), (V::Number, 364)], group: NONE },
    Node { next: &[], validators: &[], group: 364 },
    Node { next: &[("align", 1318), ("always", 1321), ("both", 1325), ("center", 1317), ("end", 1316), ("mandatory", 1326), ("none", 1322), ("normal", 1320), ("proximity", 1327), ("start", 1315), ("x", 1323), ("y", 1324)], validators: &[], group: NONE },
    Node { next: &[], validators: &[], group: 365 },
    Node { next: &[], validators: &[], group: 365 },
    Node { next: &[], validators: &[], group: 365 },
    Node { next: &[("none", 1319)], validators: &[], group: NONE },
    Node { next: &[], validators: &[], group: 365 },
    Node { next: &[], validators: &[], group: 366 },
    Node { next: &[], validators: &[], group: 366 },
    Node { next: &[], validators: &[], group: 367 },
    Node { next: &[], validators: &[], group: 367 },
    Node { next: &[], validators: &[], group: 367 },
    Node { next: &[], validators: &[], group: 367 },
    Node { next: &[], validators: &[], group: 368 },
    Node { next: &[], validators: &[], group: 368 },
    Node { next: &[("auto", 1329), ("manipulation", 1331), ("none", 1330), ("pan", 1332), ("pinch", 1339)], validators: &[], group: NONE },
    Node { next: &[], validators: &[], group: 369 },
    Node { next: &[], validators: &[], group: 369 },
    Node { next: &[], validators: &[], group: 369 },
    Node { next: &[("down", 1338), ("left", 1334), ("right", 1335), ("up", 1337), ("x", 1333), ("y", 1336)], validators: &[], group: NONE },
    Node { next: &[], validators: &[], group: 370 },
    Node { next: &[], validators: &[], group: 370 },
    Node { next: &[], validators: &[], group: 370 },
    Node { next: &[], validators: &[], group: 371 },
    Node { next: &[], validators: &[], group: 371 },
    Node { next: &[], validators: &[], group: 371 },
    Node { next: &[("zoom", 1340)], validators: &[], group: NONE },
    Node { next: &[], validators: &[], group: 372 },
    Node { next: &[("all", 1344), ("auto", 1345), ("none", 1342), ("text", 1343)], validators: &[], group: NONE },
    Node { next: &[], validators: &[], group: 373 },
    Node { next: &[], validators: &[], group: 373 },
    Node { next: &[], validators: &[], group: 373 },
    Node { next: &[], validators: &[], group: 373 },
    Node { next: &[("change", 1347)], validators: &[], group: NONE },
    Node { next: &[("auto", 1348), ("contents", 1350), ("scroll", 1349), ("transform", 1351)], validators: &[(V::ArbitraryVariable, 374), (V::ArbitraryValue, 374)], group: NONE },
    Node { next: &[], validators: &[], group: 374 },
    Node { next: &[], validators: &[], group: 374 },
    Node { next: &[], validators: &[], group: 374 },
    Node { next: &[], validators: &[], group: 374 },
    Node { next: &[("none", 1353)], validators: &[(V::Any, 375), (V::ArbitraryVariable, 375), (V::ArbitraryValue, 375)], group: NONE },
    Node { next: &[], validators: &[], group: 375 },
    Node { next: &[("none", 1355)], validators: &[(V::Number, 376), (V::ArbitraryVariableLength, 376), (V::ArbitraryLength, 376), (V::ArbitraryNumber, 376), (V::Any, 377), (V::ArbitraryVariable, 377), (V::ArbitraryValue, 377)], group: NONE },
    Node { next: &[], validators: &[], group: 377 },
    Node { next: &[("color", 1357)], validators: &[], group: NONE },
    Node { next: &[("adjust", 1358)], validators: &[], group: NONE },
    Node { next: &[("auto", 1359), ("none", 1360)], validators: &[], group: NONE },
    Node { next: &[], validators: &[], group: 378 },
    Node { next: &[], validators: &[], group: 378 },
    Node { next: &[("content", 1363), ("inline", 1366), ("layout", 1368), ("none", 1362), ("paint", 1369), ("size", 1365), ("strict", 1364), ("style", 1370)], validators: &[(V::ArbitraryVariable, 379), (V::ArbitraryValue, 379)], group: NONE },
    Node { next: &[], validators: &[], group: 379 },
    Node { next: &[], validators: &[], group: 379 },
    Node { next: &[], validators: &[], group: 379 },
    Node { next: &[], validators: &[], group: 380 },
    Node { next: &[("size", 1367)], validators: &[], group: NONE },
    Node { next: &[], validators: &[], group: 380 },
    Node { next: &[], validators: &[], group: 381 },
    Node { next: &[], validators: &[], group: 382 },
    Node { next: &[], validators: &[], group: 383 },
];

/// Groupes ecrases par chaque groupe, puis ceux ecrases seulement avec un suffixe `/x`.
#[rustfmt::skip]
pub static CONFLICTS: &[(&[u16], &[u16])] = &[
    (&[], &[]), // aspect
    (&[], &[]), // container
    (&[], &[]), // container-type
    (&[2], &[]), // container-named
    (&[], &[]), // columns
    (&[], &[]), // break-after
    (&[], &[]), // break-before
    (&[], &[]), // break-inside
    (&[], &[]), // box-decoration
    (&[], &[]), // box
    (&[], &[]), // display
    (&[], &[]), // sr
    (&[], &[]), // float
    (&[], &[]), // clear
    (&[], &[]), // isolation
    (&[], &[]), // object-fit
    (&[], &[]), // object-position
    (&[18, 19], &[]), // overflow
    (&[], &[]), // overflow-x
    (&[], &[]), // overflow-y
    (&[21, 22], &[]), // overscroll
    (&[], &[]), // overscroll-x
    (&[], &[]), // overscroll-y
    (&[], &[]), // position
    (&[25, 26, 29, 30, 27, 28, 31, 32, 33, 34], &[]), // inset
    (&[27, 28, 32, 34], &[]), // inset-x
    (&[29, 30, 31, 33], &[]), // inset-y
    (&[], &[]), // start
    (&[], &[]), // end
    (&[], &[]), // inset-bs
    (&[], &[]), // inset-be
    (&[], &[]), // top
    (&[], &[]), // right
    (&[], &[]), // bottom
    (&[], &[]), // left
    (&[], &[]), // visibility
    (&[], &[]), // z
    (&[], &[]), // basis
    (&[], &[]), // flex-direction
    (&[], &[]), // flex-wrap
    (&[37, 41, 42], &[]), // flex
    (&[], &[]), // grow
    (&[], &[]), // shrink
    (&[], &[]), // order
    (&[], &[]), // grid-cols
    (&[], &[]), // col-start-end
    (&[], &[]), // col-start
    (&[], &[]), // col-end
    (&[], &[]), // grid-rows
    (&[], &[]), // row-start-end
    (&[], &[]), // row-start
    (&[], &[]), // row-end
    (&[], &[]), // grid-flow
    (&[], &[]), // auto-cols
    (&[], &[]), // auto-rows
    (&[56, 57], &[]), // gap
    (&[], &[]), // gap-x
    (&[], &[]), // gap-y
    (&[], &[]), // justify-content
    (&[], &[]), // justify-items
    (&[], &[]), // justify-self
    (&[], &[]), // align-content
    (&[], &[]), // align-items
    (&[], &[]), // align-self
    (&[], &[]), // place-content
    (&[], &[]), // place-items
    (&[], &[]), // place-self
    (&[68, 69, 70, 71, 72, 73, 74, 75, 76, 77], &[]), // p
    (&[70, 71, 75, 77], &[]), // px
    (&[72, 73, 74, 76], &[]), // py
    (&[], &[]), // ps
    (&[], &[]), // pe
    (&[], &[]), // pbs
    (&[], &[]), // pbe
    (&[], &[]), // pt
    (&[], &[]), // pr
    (&[], &[]), // pb
    (&[], &[]), // pl
    (&[79, 80, 81, 82, 83, 84, 85, 86, 87, 88], &[]), // m
    (&[81, 82, 86, 88], &[]), // mx
    (&[83, 84, 85, 87], &[]), // my
    (&[], &[]), // ms
    (&[], &[]), // me
    (&[], &[]), // mbs
    (&[], &[]), // mbe
    (&[], &[]), // mt
    (&[], &[]), // mr
    (&[], &[]), // mb
    (&[], &[]), // ml
    (&[], &[]), // space-x
    (&[], &[]), // space-x-reverse
    (&[], &[]), // space-y
    (&[], &[]), // space-y-reverse
    (&[100, 103], &[]), // size
    (&[], &[]), // inline-size
    (&[], &[]), // min-inline-size
    (&[], &[]), // max-inline-size
    (&[], &[]), // block-size
    (&[], &[]), // min-block-size
    (&[], &[]), // max-block-size
    (&[], &[]), // w
    (&[], &[]), // min-w
    (&[], &[]), // max-w
    (&[], &[]), // h
    (&[], &[]), // min-h
    (&[], &[]), // max-h
    (&[121], &[121]), // font-size
    (&[], &[]), // font-smoothing
    (&[], &[]), // font-style
    (&[], &[]), // font-weight
    (&[], &[]), // font-stretch
    (&[], &[]), // font-family
    (&[], &[]), // font-features
    (&[114, 115, 116, 117, 118], &[]), // fvn-normal
    (&[113], &[]), // fvn-ordinal
    (&[113], &[]), // fvn-slashed-zero
    (&[113], &[]), // fvn-figure
    (&[113], &[]), // fvn-spacing
    (&[113], &[]), // fvn-fraction
    (&[], &[]), // tracking
    (&[10, 17], &[]), // line-clamp
    (&[], &[]), // leading
    (&[], &[]), // list-image
    (&[], &[]), // list-style-position
    (&[], &[]), // list-style-type
    (&[], &[]), // text-alignment
    (&[], &[]), // placeholder-color
    (&[], &[]), // text-color
    (&[], &[]), // text-decoration
    (&[], &[]), // text-decoration-style
    (&[], &[]), // text-decoration-thickness
    (&[], &[]), // text-decoration-color
    (&[], &[]), // underline-offset
    (&[], &[]), // text-transform
    (&[], &[]), // text-overflow
    (&[], &[]), // text-wrap
    (&[], &[]), // indent
    (&[], &[]), // tab-size
    (&[], &[]), // vertical-align
    (&[], &[]), // whitespace
    (&[], &[]), // break
    (&[], &[]), // wrap
    (&[], &[]), // hyphens
    (&[], &[]), // content
    (&[], &[]), // bg-attachment
    (&[], &[]), // bg-clip
    (&[], &[]), // bg-origin
    (&[], &[]), // bg-position
    (&[], &[]), // bg-repeat
    (&[], &[]), // bg-size
    (&[], &[]), // bg-image
    (&[], &[]), // bg-color
    (&[], &[]), // gradient-from-pos
    (&[], &[]), // gradient-via-pos
    (&[], &[]), // gradient-to-pos
    (&[], &[]), // gradient-from
    (&[], &[]), // gradient-via
    (&[], &[]), // gradient-to
    (&[159, 160, 161, 162, 163, 164, 165, 166, 167, 168, 169, 170, 171, 172], &[]), // rounded
    (&[165, 168], &[]), // rounded-s
    (&[166, 167], &[]), // rounded-e
    (&[169, 170], &[]), // rounded-t
    (&[170, 171], &[]), // rounded-r
    (&[171, 172], &[]), // rounded-b
    (&[169, 172], &[]), // rounded-l
    (&[], &[]), // rounded-ss
    (&[], &[]), // rounded-se
    (&[], &[]), // rounded-ee
    (&[], &[]), // rounded-es
    (&[], &[]), // rounded-tl
    (&[], &[]), // rounded-tr
    (&[], &[]), // rounded-br
    (&[], &[]), // rounded-bl
    (&[174, 175, 176, 177, 178, 179, 180, 181, 182, 183], &[]), // border-w
    (&[176, 177, 181, 183], &[]), // border-w-x
    (&[178, 179, 180, 182], &[]), // border-w-y
    (&[], &[]), // border-w-s
    (&[], &[]), // border-w-e
    (&[], &[]), // border-w-bs
    (&[], &[]), // border-w-be
    (&[], &[]), // border-w-t
    (&[], &[]), // border-w-r
    (&[], &[]), // border-w-b
    (&[], &[]), // border-w-l
    (&[], &[]), // divide-x
    (&[], &[]), // divide-x-reverse
    (&[], &[]), // divide-y
    (&[], &[]), // divide-y-reverse
    (&[], &[]), // border-style
    (&[], &[]), // divide-style
    (&[191, 192, 193, 194, 195, 196, 197, 198, 199, 200], &[]), // border-color
    (&[193, 194, 198, 200], &[]), // border-color-x
    (&[195, 196, 197, 199], &[]), // border-color-y
    (&[], &[]), // border-color-s
    (&[], &[]), // border-color-e
    (&[], &[]), // border-color-bs
    (&[], &[]), // border-color-be
    (&[], &[]), // border-color-t
    (&[], &[]), // border-color-r
    (&[], &[]), // border-color-b
    (&[], &[]), // border-color-l
    (&[], &[]), // divide-color
    (&[], &[]), // outline-style
    (&[], &[]), // outline-offset
    (&[], &[]), // outline-w
    (&[], &[]), // outline-color
    (&[], &[]), // shadow
    (&[], &[]), // shadow-color
    (&[], &[]), // inset-shadow
    (&[], &[]), // inset-shadow-color
    (&[], &[]), // ring-w
    (&[], &[]), // ring-w-inset
    (&[], &[]), // ring-color
    (&[], &[]), // ring-offset-w
    (&[], &[]), // ring-offset-color
    (&[], &[]), // inset-ring-w
    (&[], &[]), // inset-ring-color
    (&[], &[]), // text-shadow
    (&[], &[]), // text-shadow-color
    (&[], &[]), // opacity
    (&[], &[]), // mix-blend
    (&[], &[]), // bg-blend
    (&[], &[]), // mask-clip
    (&[], &[]), // mask-composite
    (&[], &[]), // mask-image-linear-pos
    (&[], &[]), // mask-image-linear-from-pos
    (&[], &[]), // mask-image-linear-to-pos
    (&[], &[]), // mask-image-linear-from-color
    (&[], &[]), // mask-image-linear-to-color
    (&[], &[]), // mask-image-t-from-pos
    (&[], &[]), // mask-image-t-to-pos
    (&[], &[]), // mask-image-t-from-color
    (&[], &[]), // mask-image-t-to-color
    (&[], &[]), // mask-image-r-from-pos
    (&[], &[]), // mask-image-r-to-pos
    (&[], &[]), // mask-image-r-from-color
    (&[], &[]), // mask-image-r-to-color
    (&[], &[]), // mask-image-b-from-pos
    (&[], &[]), // mask-image-b-to-pos
    (&[], &[]), // mask-image-b-from-color
    (&[], &[]), // mask-image-b-to-color
    (&[], &[]), // mask-image-l-from-pos
    (&[], &[]), // mask-image-l-to-pos
    (&[], &[]), // mask-image-l-from-color
    (&[], &[]), // mask-image-l-to-color
    (&[], &[]), // mask-image-x-from-pos
    (&[], &[]), // mask-image-x-to-pos
    (&[], &[]), // mask-image-x-from-color
    (&[], &[]), // mask-image-x-to-color
    (&[], &[]), // mask-image-y-from-pos
    (&[], &[]), // mask-image-y-to-pos
    (&[], &[]), // mask-image-y-from-color
    (&[], &[]), // mask-image-y-to-color
    (&[], &[]), // mask-image-radial
    (&[], &[]), // mask-image-radial-from-pos
    (&[], &[]), // mask-image-radial-to-pos
    (&[], &[]), // mask-image-radial-from-color
    (&[], &[]), // mask-image-radial-to-color
    (&[], &[]), // mask-image-radial-shape
    (&[], &[]), // mask-image-radial-size
    (&[], &[]), // mask-image-radial-pos
    (&[], &[]), // mask-image-conic-pos
    (&[], &[]), // mask-image-conic-from-pos
    (&[], &[]), // mask-image-conic-to-pos
    (&[], &[]), // mask-image-conic-from-color
    (&[], &[]), // mask-image-conic-to-color
    (&[], &[]), // mask-mode
    (&[], &[]), // mask-origin
    (&[], &[]), // mask-position
    (&[], &[]), // mask-repeat
    (&[], &[]), // mask-size
    (&[], &[]), // mask-type
    (&[], &[]), // mask-image
    (&[], &[]), // filter
    (&[], &[]), // blur
    (&[], &[]), // brightness
    (&[], &[]), // contrast
    (&[], &[]), // drop-shadow
    (&[], &[]), // drop-shadow-color
    (&[], &[]), // grayscale
    (&[], &[]), // hue-rotate
    (&[], &[]), // invert
    (&[], &[]), // saturate
    (&[], &[]), // sepia
    (&[], &[]), // backdrop-filter
    (&[], &[]), // backdrop-blur
    (&[], &[]), // backdrop-brightness
    (&[], &[]), // backdrop-contrast
    (&[], &[]), // backdrop-grayscale
    (&[], &[]), // backdrop-hue-rotate
    (&[], &[]), // backdrop-invert
    (&[], &[]), // backdrop-opacity
    (&[], &[]), // backdrop-saturate
    (&[], &[]), // backdrop-sepia
    (&[], &[]), // border-collapse
    (&[296, 297], &[]), // border-spacing
    (&[], &[]), // border-spacing-x
    (&[], &[]), // border-spacing-y
    (&[], &[]), // table-layout
    (&[], &[]), // caption
    (&[], &[]), // transition
    (&[], &[]), // transition-behavior
    (&[], &[]), // duration
    (&[], &[]), // ease
    (&[], &[]), // delay
    (&[], &[]), // animate
    (&[], &[]), // backface
    (&[], &[]), // perspective
    (&[], &[]), // perspective-origin
    (&[], &[]), // rotate
    (&[], &[]), // rotate-x
    (&[], &[]), // rotate-y
    (&[], &[]), // rotate-z
    (&[], &[]), // scale
    (&[], &[]), // scale-x
    (&[], &[]), // scale-y
    (&[], &[]), // scale-z
    (&[], &[]), // scale-3d
    (&[], &[]), // skew
    (&[], &[]), // skew-x
    (&[], &[]), // skew-y
    (&[], &[]), // transform
    (&[], &[]), // transform-origin
    (&[], &[]), // transform-style
    (&[325, 326, 328], &[]), // translate
    (&[], &[]), // translate-x
    (&[], &[]), // translate-y
    (&[], &[]), // translate-z
    (&[324, 325, 326, 327], &[]), // translate-none
    (&[], &[]), // zoom
    (&[], &[]), // accent
    (&[], &[]), // appearance
    (&[], &[]), // caret-color
    (&[], &[]), // color-scheme
    (&[], &[]), // cursor
    (&[], &[]), // field-sizing
    (&[], &[]), // pointer-events
    (&[], &[]), // resize
    (&[], &[]), // scroll-behavior
    (&[], &[]), // scrollbar-thumb-color
    (&[], &[]), // scrollbar-track-color
    (&[], &[]), // scrollbar-gutter
    (&[], &[]), // scrollbar-w
    (&[344, 345, 346, 347, 348, 349, 350, 351, 352, 353], &[]), // scroll-m
    (&[346, 347, 351, 353], &[]), // scroll-mx
    (&[348, 349, 350, 352], &[]), // scroll-my
    (&[], &[]), // scroll-ms
    (&[], &[]), // scroll-me
    (&[], &[]), // scroll-mbs
    (&[], &[]), // scroll-mbe
    (&[], &[]), // scroll-mt
    (&[], &[]), // scroll-mr
    (&[], &[]), // scroll-mb
    (&[], &[]), // scroll-ml
    (&[355, 356, 357, 358, 359, 360, 361, 362, 363, 364], &[]), // scroll-p
    (&[357, 358, 362, 364], &[]), // scroll-px
    (&[359, 360, 361, 363], &[]), // scroll-py
    (&[], &[]), // scroll-ps
    (&[], &[]), // scroll-pe
    (&[], &[]), // scroll-pbs
    (&[], &[]), // scroll-pbe
    (&[], &[]), // scroll-pt
    (&[], &[]), // scroll-pr
    (&[], &[]), // scroll-pb
    (&[], &[]), // scroll-pl
    (&[], &[]), // snap-align
    (&[], &[]), // snap-stop
    (&[], &[]), // snap-type
    (&[], &[]), // snap-strictness
    (&[370, 371, 372], &[]), // touch
    (&[369], &[]), // touch-x
    (&[369], &[]), // touch-y
    (&[369], &[]), // touch-pz
    (&[], &[]), // select
    (&[], &[]), // will-change
    (&[], &[]), // fill
    (&[], &[]), // stroke-w
    (&[], &[]), // stroke
    (&[], &[]), // forced-color-adjust
    (&[380, 381, 382, 383], &[]), // contain
    (&[379], &[]), // contain-size
    (&[379], &[]), // contain-layout
    (&[379], &[]), // contain-paint
    (&[379], &[]), // contain-style
];

pub static POSTFIX_LOOKUP: &[u16] = &[2];

#[rustfmt::skip]
pub static ORDER_SENSITIVE: &[&str] = &["*", "**", "after", "backdrop", "before", "details-content", "file", "first-letter", "first-line", "marker", "placeholder", "selection"];
