// https://rust-cli-recommendations.sunshowers.io/handling-arguments.html

use clap::{Args, Parser, Subcommand};
use std::path::PathBuf;

// Here's my app!
#[derive(Debug, Parser)]
#[clap(name = "bill-analysis", version)]
#[command(help_template = "{name} version:{version}\nUSAGE:\n    {usage}\n\n{all-args}")]
pub struct App {
    #[clap(flatten)]
    pub global_opts: GlobalOpts,
    // Commands to run
    #[command(subcommand)]
    pub command: Option<Commands>,
    /// Latest bill — shorthand date ("04", "2025-10", "202510") or full path.
    /// Alternative to --bill-path; takes precedence if both are given.
    #[arg(index = 1)]
    pub bill: Option<PathBuf>,
    /// Previous bill to subtract — same shorthand formats as `bill`.
    /// Alternative to --bill-prev-subtract-path; takes precedence if both are given.
    #[arg(index = 2)]
    pub bill_prev: Option<PathBuf>,
    /// regex find to filter on invoice section name
    #[arg(long)]
    pub invoice_section: Option<String>,
    /// regex find to filter on region/location terminate with '$' e.g. "AustraliaEast" also "any" & "none" valid.
    #[arg(long)]
    pub location: Option<String>,
    #[arg(short, long)]
    pub meter_category: Option<String>,
    /// regex find to filter on specific resource name, if not using diskfile option.'$'
    #[arg(short, long)]
    pub name_regex: Option<String>,
    /// regex to filter on benefit name"
    #[arg(long)]
    pub reservation: Option<String>,
    /// regex find to filter on resource group terminate with '$'
    #[arg(short, long)]
    pub resource_group: Option<String>,
    /// regex find to filter on subscriptions terminate with '$'
    #[arg(short, long)]
    pub subscription: Option<String>,
    /// regex find to filter on lowercase tag's
    #[arg(long)]
    pub tag_filter: Option<String>,
    /// tag_summarise single tag all values.
    #[arg(short, long)]
    pub tag_summarise: Option<String>,
}

#[derive(Subcommand, Debug)]
pub enum Commands {
    BillSummary(BillSummaryArgs),
    DiskCsvSavings(DiskCsvSavingsArgs),
    // /// Number of times to greet
    // #[arg(short, long, default_value_t = 1)]
    // pub count: u8,
}
#[derive(Debug, Args)]
pub struct BillSummaryArgs {
    // /// Path to find Azure bill's csv files
    #[arg(short, long, default_value = "./csv_data/")]
    pub billpath: PathBuf,
    // // a list of other write args
}
#[derive(Debug, Args)]
pub struct DiskCsvSavingsArgs {
    /// Path to find Azure disk's csv files
    #[arg(short, long, default_value = "../Azuredisks-Unattached-20240517.csv")]
    pub diskfile: PathBuf,
}
/// Options that control bill parsing and regex matching.
#[derive(Debug, Clone, Copy, Default)]
pub struct FilterOpts {
    /// Whether name / tag matching is case-sensitive.
    pub case_sensitive: bool,
}

/// Options that control what is shown and how.
#[derive(Debug, Clone, Copy)]
pub struct DisplayOpts {
    /// Rows with absolute cost below this threshold are suppressed.
    pub cost_min_display: f64,
    /// Print all unique tag names found in the bill.
    pub tag_list: bool,
    /// Print debug diagnostics.
    pub debug: bool,
    /// Show distinct billed resource IDs by meter category and subcategory.
    pub count: bool,
}

#[derive(Debug, Args)]
pub struct GlobalOpts {
    /// Activate debug mode
    #[arg(short, long)]
    pub debug: bool,
    #[arg(short, long)]
    pub bill_path: Option<PathBuf>,
    #[arg(long, default_value = None)]
    pub bill_prev_subtract_path: Option<PathBuf>,
    /// Default to not case sensitive for names and tags.
    #[arg(long, default_value = "false")]
    pub case_sensitive: bool,
    #[arg(short, long, default_value = "10.00")]
    pub cost_min_display: f64,
    /// list all uniq tags names and number of uniq tags.
    #[arg(long)]
    pub tag_list: bool,
    /// Count distinct billed resource IDs by meter category and subcategory.
    #[arg(long)]
    pub count: bool,
}
