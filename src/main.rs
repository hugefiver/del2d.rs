use clap::{ArgAction, Parser, Subcommand, ValueEnum};
use colored::Colorize;
use std::collections::{BTreeMap, HashMap, HashSet};
use std::fs::{self, File, OpenOptions};
use std::io::{BufWriter, Cursor, Write};
use std::path::{Component, Path, PathBuf};

use del2d::m4::{T079, T080, T081};
use del2d::m6::T239;
use del2d::{m0, m1, m3, m4, m5, m6};

mod b0;
mod b1;
mod b10;
mod b2;
mod b3;
mod b4;
mod b5;
mod b6;
mod b7;
mod b8;
mod b9;
use b10::*;

fn main() {
    env_logger::Builder::from_env(env_logger::Env::default().default_filter_or("info"))
        .format_timestamp(None)
        .init();

    let cli = T020::parse();
    let result = match cli.command {
        T021::Convert {
            inputs,
            output_type,
            output,
            synthetic_psd,
            psd,
            embed_psd,
            synthetic_psd_grouping,
            no_synthetic_layers,
            parameter_defaults,
            no_motion_parameter_restore,
            motion_file,
            no_can3,
        } => match output_type.f733(no_can3) {
            Ok(generate_can3) => match f640(psd, synthetic_psd, embed_psd) {
                Ok(()) => f126(
                    &inputs,
                    output_type,
                    output.as_deref(),
                    f188(psd, synthetic_psd),
                    synthetic_psd_grouping,
                    !no_synthetic_layers,
                    embed_psd,
                    parameter_defaults,
                    T104 {
                        disabled: no_motion_parameter_restore,
                        explicit_motion_file: motion_file.as_deref(),
                    },
                    generate_can3,
                ),
                Err(err) => Err(err),
            },
            Err(err) => Err(err),
        },
        T021::Psd {
            inputs,
            output,
            synthetic_psd,
            single_file,
            synthetic_psd_grouping,
            parameter_defaults,
            no_motion_parameter_restore,
            motion_file,
        } => f127(
            &inputs,
            output.as_deref(),
            f187(single_file, synthetic_psd),
            synthetic_psd_grouping,
            parameter_defaults,
            T104 {
                disabled: no_motion_parameter_restore,
                explicit_motion_file: motion_file.as_deref(),
            },
        ),
    };

    if let Err(e) = result {
        log::error!("{}", e);
        std::process::exit(1);
    }
}
