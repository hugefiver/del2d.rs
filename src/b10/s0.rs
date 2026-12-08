use crate::*;

#[derive(Parser)]
#[command(
    name = "del2d",
    about = "Convert Live2D runtime assets to Cubism Editor projects"
)]
pub(crate) struct T020 {
    #[command(subcommand)]
    pub(crate) command: T021,
}

#[derive(Subcommand)]
pub(crate) enum T021 {
    #[command(about = "Convert Live2D runtime models and motions to CMO3/CAN3 projects")]
    Convert {
        #[arg(
            required = true,
            help = ".moc3, .model3.json, .motion3.json, or directories (recursive)"
        )]
        inputs: Vec<PathBuf>,
        #[arg(long = "type", value_enum, default_value_t = ConvertOutputType::Auto, help_heading = "Input / Output Options", help = "Output type: auto detects supported inputs; live2d/l2d writes all Live2D outputs")]
        output_type: ConvertOutputType,
        #[arg(
            short,
            long,
            help_heading = "Input / Output Options",
            help = "Output directory (default: alongside input)"
        )]
        output: Option<PathBuf>,
        #[arg(
            long,
            value_enum,
            help_heading = "MOC3 / Live2D Options",
            help = "Generate synthetic PSD metadata and sidecars for texture layered images"
        )]
        synthetic_psd: Option<T228>,
        #[arg(long, action = ArgAction::SetTrue, help_heading = "MOC3 / Live2D Options", help = "Generate one synthetic PSD sidecar in the generated model root")]
        psd: bool,
        #[arg(long = "embed-psd", action = ArgAction::SetTrue, help_heading = "MOC3 / Live2D Options", help = "Embed generated PSD sidecar bytes in CLayeredImage.psdBytes")]
        embed_psd: bool,
        #[arg(long = "synthetic-psd-grouping", value_enum, default_value_t = SyntheticPsdGroupingCliMode::Split, help_heading = "MOC3 / Live2D Options", help = "Synthetic PSD Part folder grouping policy")]
        synthetic_psd_grouping: SyntheticPsdGroupingCliMode,
        #[arg(long, action = ArgAction::SetTrue, help_heading = "MOC3 / Live2D Options", help = "Do not embed generated editable texture layers in the CMO3 raw image tree")]
        no_synthetic_layers: bool,
        #[arg(long, value_enum, default_value_t = ParameterDefaultsMode::Idle0, help_heading = "MOC3 / Live2D Options", help = "Source for generated CParameterSource.defaultValue")]
        parameter_defaults: ParameterDefaultsMode,
        #[arg(long, action = ArgAction::SetTrue, help_heading = "MOC3 / Live2D Options", help = "Disable Motion3 first-frame parameter restoration")]
        no_motion_parameter_restore: bool,
        #[arg(
            long,
            help_heading = "MOC3 / Live2D Options",
            help = "Motion3 file used for parameter restoration"
        )]
        motion_file: Option<PathBuf>,
        #[arg(long, action = ArgAction::SetTrue, help_heading = "MOC3 / Live2D Options", help = "Disable generating sibling .can3 projects")]
        no_can3: bool,
    },
    #[command(about = "Generate synthetic PSD sidecars only")]
    Psd {
        #[arg(
            required = true,
            help = ".moc3, .model3.json, or directories (recursive)"
        )]
        inputs: Vec<PathBuf>,
        #[arg(short, long, help = "Output directory (default: alongside input)")]
        output: Option<PathBuf>,
        #[arg(long, value_enum, help = "Synthetic PSD mode (default: per-texture)")]
        synthetic_psd: Option<T228>,
        #[arg(long, action = ArgAction::SetTrue, help = "Generate one synthetic PSD in the model root")]
        single_file: bool,
        #[arg(long = "synthetic-psd-grouping", value_enum, default_value_t = SyntheticPsdGroupingCliMode::Split, help = "Synthetic PSD Part folder grouping policy")]
        synthetic_psd_grouping: SyntheticPsdGroupingCliMode,
        #[arg(long, value_enum, default_value_t = ParameterDefaultsMode::Idle0, help = "Source for generated CParameterSource.defaultValue")]
        parameter_defaults: ParameterDefaultsMode,
        #[arg(long, action = ArgAction::SetTrue, help = "Disable restoring parameter defaults from a motion first frame")]
        no_motion_parameter_restore: bool,
        #[arg(long, help = "Motion3 file used for parameter restoration")]
        motion_file: Option<PathBuf>,
    },
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, ValueEnum)]
pub(crate) enum ParameterDefaultsMode {
    #[value(help = "Use default values stored in the MOC3 parameter table")]
    Moc,
    #[value(help = "Seed defaults from the first frame of a selected motion file")]
    Idle0,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, ValueEnum)]
pub(crate) enum T228 {
    #[value(help = "Generate one synthetic PSD for the whole model")]
    SingleFile,
    #[value(help = "Generate one synthetic PSD per texture")]
    PerTexture,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, ValueEnum)]
pub(crate) enum SyntheticPsdGroupingCliMode {
    #[value(help = "Repeat Part folders when global draw order leaves and re-enters the same Part")]
    Split,
    #[value(help = "Keep one folder per Part when layers from other Parts interleave")]
    Merged,
}

impl From<SyntheticPsdGroupingCliMode> for m6::T230 {
    fn from(value: SyntheticPsdGroupingCliMode) -> Self {
        match value {
            SyntheticPsdGroupingCliMode::Split => m6::T230::SplitPartGroups,
            SyntheticPsdGroupingCliMode::Merged => m6::T230::MergedPartGroups,
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, ValueEnum)]
pub(crate) enum ConvertOutputType {
    #[value(help = "Automatically detect the supported runtime input")]
    Auto,
    #[value(help = "Generate all supported Live2D editor outputs")]
    Live2d,
    #[value(help = "Alias for live2d")]
    L2d,
    #[value(help = "Generate CMO3 model projects only")]
    Cmo3,
    #[value(help = "Discover runtime motion3 files and generate CAN3 animation projects")]
    Can3,
}

impl ConvertOutputType {
    pub(crate) fn f733(self, no_can3: bool) -> Result<bool, m0::T014> {
        match self {
            ConvertOutputType::Can3 if no_can3 => {
                Err(m0::invalid_input("--type can3 conflicts with --no-can3"))
            }
            ConvertOutputType::Can3 => Ok(true),
            ConvertOutputType::Cmo3 => Ok(false),
            ConvertOutputType::Auto | ConvertOutputType::Live2d | ConvertOutputType::L2d => {
                Ok(!no_can3)
            }
        }
    }

    pub(crate) fn f177(self) -> T023 {
        match self {
            ConvertOutputType::Can3 => T023::Motion,
            ConvertOutputType::Auto
            | ConvertOutputType::Live2d
            | ConvertOutputType::L2d
            | ConvertOutputType::Cmo3 => T023::Model,
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum T023 {
    Model,
    Motion,
}

pub(crate) fn f188(psd: bool, synthetic_psd: Option<T228>) -> Option<T228> {
    synthetic_psd.or(psd.then_some(T228::SingleFile))
}

pub(crate) fn f640(
    psd: bool,
    synthetic_psd: Option<T228>,
    embed_psd: bool,
) -> Result<(), m0::T014> {
    if embed_psd && !psd && synthetic_psd.is_none() {
        return Err(m0::invalid_input(
            "--embed-psd requires --psd or --synthetic-psd",
        ));
    }
    Ok(())
}

pub(crate) fn f187(single_file: bool, synthetic_psd: Option<T228>) -> T228 {
    synthetic_psd.unwrap_or(if single_file {
        T228::SingleFile
    } else {
        T228::PerTexture
    })
}

#[derive(Clone, Copy)]
pub(crate) struct T104<'a> {
    pub(crate) disabled: bool,
    pub(crate) explicit_motion_file: Option<&'a Path>,
}
