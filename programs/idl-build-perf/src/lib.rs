pub mod constants;
pub mod error;
pub mod instructions;

pub mod state;

pub mod types;

use anchor_lang::prelude::*;

pub use constants::*;
pub use instructions::*;
pub use state::*;
pub use types::*;

declare_id!("Dx2tzykzTZJPwVTU89WTaaRdqSa8R8SnCoPWkDw6YHsz");

#[program]
pub mod idl_build_perf {
    use super::*;

    pub fn initialize(ctx: Context<Initialize>) -> Result<()> {
        initialize::handler(ctx)
    }

    pub fn use_account_0(ctx: Context<UseAccount0>) -> Result<()> {
        use_account_0::handler(ctx)
    }

    pub fn use_account_1(ctx: Context<UseAccount1>) -> Result<()> {
        use_account_1::handler(ctx)
    }

    pub fn use_account_2(ctx: Context<UseAccount2>) -> Result<()> {
        use_account_2::handler(ctx)
    }

    pub fn use_account_3(ctx: Context<UseAccount3>) -> Result<()> {
        use_account_3::handler(ctx)
    }

    pub fn use_account_4(ctx: Context<UseAccount4>) -> Result<()> {
        use_account_4::handler(ctx)
    }

    pub fn use_account_5(ctx: Context<UseAccount5>) -> Result<()> {
        use_account_5::handler(ctx)
    }

    pub fn use_account_6(ctx: Context<UseAccount6>) -> Result<()> {
        use_account_6::handler(ctx)
    }

    pub fn use_account_7(ctx: Context<UseAccount7>) -> Result<()> {
        use_account_7::handler(ctx)
    }

    pub fn use_account_8(ctx: Context<UseAccount8>) -> Result<()> {
        use_account_8::handler(ctx)
    }

    pub fn use_account_9(ctx: Context<UseAccount9>) -> Result<()> {
        use_account_9::handler(ctx)
    }

    pub fn use_account_10(ctx: Context<UseAccount10>) -> Result<()> {
        use_account_10::handler(ctx)
    }

    pub fn use_account_11(ctx: Context<UseAccount11>) -> Result<()> {
        use_account_11::handler(ctx)
    }

    pub fn use_account_12(ctx: Context<UseAccount12>) -> Result<()> {
        use_account_12::handler(ctx)
    }

    pub fn use_account_13(ctx: Context<UseAccount13>) -> Result<()> {
        use_account_13::handler(ctx)
    }

    pub fn use_account_14(ctx: Context<UseAccount14>) -> Result<()> {
        use_account_14::handler(ctx)
    }

    pub fn use_account_15(ctx: Context<UseAccount15>) -> Result<()> {
        use_account_15::handler(ctx)
    }

    pub fn use_account_16(ctx: Context<UseAccount16>) -> Result<()> {
        use_account_16::handler(ctx)
    }

    pub fn use_account_17(ctx: Context<UseAccount17>) -> Result<()> {
        use_account_17::handler(ctx)
    }

    pub fn use_account_18(ctx: Context<UseAccount18>) -> Result<()> {
        use_account_18::handler(ctx)
    }

    pub fn use_account_19(ctx: Context<UseAccount19>) -> Result<()> {
        use_account_19::handler(ctx)
    }

    pub fn use_account_20(ctx: Context<UseAccount20>) -> Result<()> {
        use_account_20::handler(ctx)
    }

    pub fn use_account_21(ctx: Context<UseAccount21>) -> Result<()> {
        use_account_21::handler(ctx)
    }

    pub fn use_account_22(ctx: Context<UseAccount22>) -> Result<()> {
        use_account_22::handler(ctx)
    }

    pub fn use_account_23(ctx: Context<UseAccount23>) -> Result<()> {
        use_account_23::handler(ctx)
    }

    pub fn use_account_24(ctx: Context<UseAccount24>) -> Result<()> {
        use_account_24::handler(ctx)
    }

    pub fn use_account_25(ctx: Context<UseAccount25>) -> Result<()> {
        use_account_25::handler(ctx)
    }

    pub fn use_account_26(ctx: Context<UseAccount26>) -> Result<()> {
        use_account_26::handler(ctx)
    }

    pub fn use_account_27(ctx: Context<UseAccount27>) -> Result<()> {
        use_account_27::handler(ctx)
    }

    pub fn use_account_28(ctx: Context<UseAccount28>) -> Result<()> {
        use_account_28::handler(ctx)
    }

    pub fn use_account_29(ctx: Context<UseAccount29>) -> Result<()> {
        use_account_29::handler(ctx)
    }

    pub fn use_account_30(ctx: Context<UseAccount30>) -> Result<()> {
        use_account_30::handler(ctx)
    }

    pub fn use_account_31(ctx: Context<UseAccount31>) -> Result<()> {
        use_account_31::handler(ctx)
    }

    pub fn use_account_32(ctx: Context<UseAccount32>) -> Result<()> {
        use_account_32::handler(ctx)
    }

    pub fn use_account_33(ctx: Context<UseAccount33>) -> Result<()> {
        use_account_33::handler(ctx)
    }

    pub fn use_account_34(ctx: Context<UseAccount34>) -> Result<()> {
        use_account_34::handler(ctx)
    }

    pub fn use_account_35(ctx: Context<UseAccount35>) -> Result<()> {
        use_account_35::handler(ctx)
    }

    pub fn use_account_36(ctx: Context<UseAccount36>) -> Result<()> {
        use_account_36::handler(ctx)
    }

    pub fn use_account_37(ctx: Context<UseAccount37>) -> Result<()> {
        use_account_37::handler(ctx)
    }

    pub fn use_account_38(ctx: Context<UseAccount38>) -> Result<()> {
        use_account_38::handler(ctx)
    }

    pub fn use_account_39(ctx: Context<UseAccount39>) -> Result<()> {
        use_account_39::handler(ctx)
    }

    pub fn use_account_40(ctx: Context<UseAccount40>) -> Result<()> {
        use_account_40::handler(ctx)
    }

    pub fn use_account_41(ctx: Context<UseAccount41>) -> Result<()> {
        use_account_41::handler(ctx)
    }

    pub fn use_account_42(ctx: Context<UseAccount42>) -> Result<()> {
        use_account_42::handler(ctx)
    }

    pub fn use_account_43(ctx: Context<UseAccount43>) -> Result<()> {
        use_account_43::handler(ctx)
    }

    pub fn use_account_44(ctx: Context<UseAccount44>) -> Result<()> {
        use_account_44::handler(ctx)
    }

    pub fn use_account_45(ctx: Context<UseAccount45>) -> Result<()> {
        use_account_45::handler(ctx)
    }

    pub fn use_account_46(ctx: Context<UseAccount46>) -> Result<()> {
        use_account_46::handler(ctx)
    }

    pub fn use_account_47(ctx: Context<UseAccount47>) -> Result<()> {
        use_account_47::handler(ctx)
    }

    pub fn use_account_48(ctx: Context<UseAccount48>) -> Result<()> {
        use_account_48::handler(ctx)
    }

    pub fn use_account_49(ctx: Context<UseAccount49>) -> Result<()> {
        use_account_49::handler(ctx)
    }

    pub fn use_account_50(ctx: Context<UseAccount50>) -> Result<()> {
        use_account_50::handler(ctx)
    }

    pub fn use_account_51(ctx: Context<UseAccount51>) -> Result<()> {
        use_account_51::handler(ctx)
    }

    pub fn use_account_52(ctx: Context<UseAccount52>) -> Result<()> {
        use_account_52::handler(ctx)
    }

    pub fn use_account_53(ctx: Context<UseAccount53>) -> Result<()> {
        use_account_53::handler(ctx)
    }

    pub fn use_account_54(ctx: Context<UseAccount54>) -> Result<()> {
        use_account_54::handler(ctx)
    }

    pub fn use_account_55(ctx: Context<UseAccount55>) -> Result<()> {
        use_account_55::handler(ctx)
    }

    pub fn use_account_56(ctx: Context<UseAccount56>) -> Result<()> {
        use_account_56::handler(ctx)
    }

    pub fn use_account_57(ctx: Context<UseAccount57>) -> Result<()> {
        use_account_57::handler(ctx)
    }

    pub fn use_account_58(ctx: Context<UseAccount58>) -> Result<()> {
        use_account_58::handler(ctx)
    }

    pub fn use_account_59(ctx: Context<UseAccount59>) -> Result<()> {
        use_account_59::handler(ctx)
    }

    pub fn use_account_60(ctx: Context<UseAccount60>) -> Result<()> {
        use_account_60::handler(ctx)
    }

    pub fn use_account_61(ctx: Context<UseAccount61>) -> Result<()> {
        use_account_61::handler(ctx)
    }

    pub fn use_account_62(ctx: Context<UseAccount62>) -> Result<()> {
        use_account_62::handler(ctx)
    }

    pub fn use_account_63(ctx: Context<UseAccount63>) -> Result<()> {
        use_account_63::handler(ctx)
    }

    pub fn use_account_64(ctx: Context<UseAccount64>) -> Result<()> {
        use_account_64::handler(ctx)
    }

    pub fn use_account_65(ctx: Context<UseAccount65>) -> Result<()> {
        use_account_65::handler(ctx)
    }

    pub fn use_account_66(ctx: Context<UseAccount66>) -> Result<()> {
        use_account_66::handler(ctx)
    }

    pub fn use_account_67(ctx: Context<UseAccount67>) -> Result<()> {
        use_account_67::handler(ctx)
    }

    pub fn use_account_68(ctx: Context<UseAccount68>) -> Result<()> {
        use_account_68::handler(ctx)
    }

    pub fn use_account_69(ctx: Context<UseAccount69>) -> Result<()> {
        use_account_69::handler(ctx)
    }

    pub fn use_account_70(ctx: Context<UseAccount70>) -> Result<()> {
        use_account_70::handler(ctx)
    }

    pub fn use_account_71(ctx: Context<UseAccount71>) -> Result<()> {
        use_account_71::handler(ctx)
    }

    pub fn use_account_72(ctx: Context<UseAccount72>) -> Result<()> {
        use_account_72::handler(ctx)
    }

    pub fn use_account_73(ctx: Context<UseAccount73>) -> Result<()> {
        use_account_73::handler(ctx)
    }

    pub fn use_account_74(ctx: Context<UseAccount74>) -> Result<()> {
        use_account_74::handler(ctx)
    }

    pub fn use_account_75(ctx: Context<UseAccount75>) -> Result<()> {
        use_account_75::handler(ctx)
    }

    pub fn use_account_76(ctx: Context<UseAccount76>) -> Result<()> {
        use_account_76::handler(ctx)
    }

    pub fn use_account_77(ctx: Context<UseAccount77>) -> Result<()> {
        use_account_77::handler(ctx)
    }

    pub fn use_account_78(ctx: Context<UseAccount78>) -> Result<()> {
        use_account_78::handler(ctx)
    }

    pub fn use_account_79(ctx: Context<UseAccount79>) -> Result<()> {
        use_account_79::handler(ctx)
    }

    pub fn use_account_80(ctx: Context<UseAccount80>) -> Result<()> {
        use_account_80::handler(ctx)
    }

    pub fn use_account_81(ctx: Context<UseAccount81>) -> Result<()> {
        use_account_81::handler(ctx)
    }

    pub fn use_account_82(ctx: Context<UseAccount82>) -> Result<()> {
        use_account_82::handler(ctx)
    }

    pub fn use_account_83(ctx: Context<UseAccount83>) -> Result<()> {
        use_account_83::handler(ctx)
    }

    pub fn use_account_84(ctx: Context<UseAccount84>) -> Result<()> {
        use_account_84::handler(ctx)
    }

    pub fn use_account_85(ctx: Context<UseAccount85>) -> Result<()> {
        use_account_85::handler(ctx)
    }

    pub fn use_account_86(ctx: Context<UseAccount86>) -> Result<()> {
        use_account_86::handler(ctx)
    }

    pub fn use_account_87(ctx: Context<UseAccount87>) -> Result<()> {
        use_account_87::handler(ctx)
    }

    pub fn use_account_88(ctx: Context<UseAccount88>) -> Result<()> {
        use_account_88::handler(ctx)
    }

    pub fn use_account_89(ctx: Context<UseAccount89>) -> Result<()> {
        use_account_89::handler(ctx)
    }

    pub fn use_account_90(ctx: Context<UseAccount90>) -> Result<()> {
        use_account_90::handler(ctx)
    }

    pub fn use_account_91(ctx: Context<UseAccount91>) -> Result<()> {
        use_account_91::handler(ctx)
    }

    pub fn use_account_92(ctx: Context<UseAccount92>) -> Result<()> {
        use_account_92::handler(ctx)
    }

    pub fn use_account_93(ctx: Context<UseAccount93>) -> Result<()> {
        use_account_93::handler(ctx)
    }

    pub fn use_account_94(ctx: Context<UseAccount94>) -> Result<()> {
        use_account_94::handler(ctx)
    }

    pub fn use_account_95(ctx: Context<UseAccount95>) -> Result<()> {
        use_account_95::handler(ctx)
    }

    pub fn use_account_96(ctx: Context<UseAccount96>) -> Result<()> {
        use_account_96::handler(ctx)
    }

    pub fn use_account_97(ctx: Context<UseAccount97>) -> Result<()> {
        use_account_97::handler(ctx)
    }

    pub fn use_account_98(ctx: Context<UseAccount98>) -> Result<()> {
        use_account_98::handler(ctx)
    }

    pub fn use_account_99(ctx: Context<UseAccount99>) -> Result<()> {
        use_account_99::handler(ctx)
    }
}
