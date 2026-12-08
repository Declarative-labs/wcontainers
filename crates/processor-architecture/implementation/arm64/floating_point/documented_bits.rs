//! FPCR's and FPSR's bits as Arm's register descriptions name and place them, written out here for the tests, so that
//! no test takes the bits it tries from the model's own constants:
//! https://developer.arm.com/documentation/ddi0601/latest/AArch64-Registers/FPCR--Floating-point-Control-Register
//! https://developer.arm.com/documentation/ddi0601/latest/AArch64-Registers/FPSR--Floating-point-Status-Register

/// FPCR.FIZ<0>, AH<1> and NEP<2>, FEAT_AFP's fields.
pub const FIZ: u64 = 1 << 0;
pub const AH: u64 = 1 << 1;
pub const NEP: u64 = 1 << 2;
/// FPCR.IOE<8>, DZE<9>, OFE<10>, UFE<11>, IXE<12> and IDE<15>, the trap enables.
pub const IOE: u64 = 1 << 8;
pub const DZE: u64 = 1 << 9;
pub const OFE: u64 = 1 << 10;
pub const UFE: u64 = 1 << 11;
pub const IXE: u64 = 1 << 12;
pub const IDE: u64 = 1 << 15;
/// FPCR.FZ16<19>: half-precision denormals flush to zero.
pub const FZ16: u64 = 1 << 19;
/// FPCR.RMode<23:22>: 00 to nearest, 01 toward plus infinity, 10 toward minus infinity, 11 toward zero.
pub const RMODE_SHIFT: u32 = 22;
/// FPCR.FZ<24>: single and double denormals flush to zero.
pub const FZ: u64 = 1 << 24;
/// FPCR.DN<25>: a NaN result is the default NaN.
pub const DN: u64 = 1 << 25;
/// FPCR.AHP<26>: half precision in conversions is the alternative format, with no infinity or NaN.
pub const AHP: u64 = 1 << 26;

/// Each FPCR bit under which the step relation states no scalar floating-point step, by name: FEAT_AFP's fields and the
/// trap enables.
pub const UNSTATED_CONTROLS: [(&str, u64); 9] = [
    ("FIZ", FIZ),
    ("AH", AH),
    ("NEP", NEP),
    ("IOE", IOE),
    ("DZE", DZE),
    ("OFE", OFE),
    ("UFE", UFE),
    ("IXE", IXE),
    ("IDE", IDE),
];

/// Each single FPCR bit the instructions that round nothing, the multiplies and the conversions from integers read
/// for a step that is stated: FZ16, the rounding mode and FZ and DN; with any other bit outside `UNSTATED_CONTROLS`
/// set, their step is the one with that bit clear.
pub const READ_CONTROLS: u64 = FZ16 | (0b11 << RMODE_SHIFT) | FZ | DN;

/// FPSR.IOC<0>, OFC<2>, UFC<3>, IXC<4> and IDC<7>, cumulative exception flags.
pub const IOC: u64 = 1 << 0;
pub const OFC: u64 = 1 << 2;
pub const UFC: u64 = 1 << 3;
pub const IXC: u64 = 1 << 4;
pub const IDC: u64 = 1 << 7;
