//! `candler run`: starts the job of an experiment and prints the record that names it.
//!
//! The work is the operation's ([`candler_core::ops::run`]); this file reads the arguments and
//! prints.

use candler_core::experiment::request::ExperimentRequest;
use candler_core::ops::error::OpError;
use candler_core::ops::run::run as start;
use candler_schemas::primitives::FieldPath;
use std::io::Write as _;
use std::path::{Path, PathBuf};

use super::{Exit, context, parse_field, write_record};

/// The arguments of `candler run`.
#[derive(Debug, clap::Args)]
pub struct Args {
    /// The experiment file.
    pub experiment: PathBuf,
    /// A value that replaces the file's: `PATH=VALUE`, the value read as JSON when it is JSON
    /// and as text otherwise. Repeatable. cannot be derived: an override is what the caller types.
    #[arg(long = "set", value_name = "PATH=VALUE", value_parser = parse_field)]
    pub fields: Vec<(FieldPath, String)>,
    /// Accept the differences the plan finds against the stored runs. cannot be derived: whether
    /// to accept differences is the caller's decision, taken after the plan has shown them.
    #[arg(long)]
    pub force: bool,
    #[command(flatten)]
    pub output: super::OutputArgs,
}

/// Starts the job the arguments describe.
///
/// # Errors
/// The errors of [`start`], and [`OpError::Failed`] when stdout cannot be written.
pub async fn run(args: Args, store: Option<&Path>) -> Result<Exit, OpError> {
    let context = context("run", store)?;
    let request = ExperimentRequest {
        experiment: args.experiment,
        overrides: args.fields,
    };
    let started = start(&context, &request, args.force).await?;
    let mut out = std::io::stdout();
    if args.output.text() {
        writeln!(out, "{}", started.job).map_err(|e| OpError::failed("run", e))?;
    } else {
        write_record("run", &mut out, &started)?;
    }
    Ok(Exit::Success)
}
