//! delta-mcp: the MCP server a coding agent launches (over stdio) to turn a merge request into a
//! guided Delta review. Three tools: get_mr_diff → read_file (as needed) → submit_review.

use delta_core::link::{self, Link};
use delta_core::review::{self, Example, Segment};
use delta_core::snapshot::Snapshot;
use delta_core::{diff_text, github, gitlab, local};
use rmcp::handler::server::router::{prompt::PromptRouter, tool::ToolRouter};
use rmcp::handler::server::wrapper::Parameters;
use rmcp::model::{Implementation, PromptMessage, Role, ServerCapabilities, ServerConfig};
use rmcp::{
    ServerHandler, ServiceExt, prompt, prompt_handler, prompt_router, tool, tool_handler, tool_router,
};
use schemars::JsonSchema;
use serde::Deserialize;

const INSTRUCTIONS: &str = "Delta turns a merge request into a guided, step-by-step review for a human \
reviewer. Call get_mr_diff (with an MR link, or with repo_path + target to review the current local \
branch), use read_file for any code you need, then call submit_review with the returned diff_id. \
Follow the style guide returned by get_mr_diff exactly.";

#[derive(Deserialize, JsonSchema)]
struct GetMrDiffArgs {
    /// A GitHub pull request or GitLab merge request link.
    mr_url: Option<String>,
    /// To review the local branch instead: absolute path of the repo (your working directory).
    repo_path: Option<String>,
    /// With repo_path: the branch the current branch will merge into, e.g. "main".
    target: Option<String>,
    /// To page through a big MR: the diff_id from the first call, together with `files`.
    diff_id: Option<String>,
    /// To page through a big MR: only show these file paths.
    #[serde(default)]
    files: Vec<String>,
}

#[derive(Deserialize, JsonSchema)]
struct ReadFileArgs {
    /// The diff_id returned by get_mr_diff.
    diff_id: String,
    /// Repo-relative file path.
    path: String,
    /// First line to show (default: 1).
    start: Option<usize>,
    /// Last line to show (default: end of file).
    end: Option<usize>,
}

#[derive(Deserialize, JsonSchema)]
struct SubmitReviewArgs {
    /// The diff_id returned by get_mr_diff.
    diff_id: String,
    /// The MR's title, or a short summary if it has none.
    title: String,
    /// Markdown shown before the first segment: what the MR does and why, in two or three plain sentences.
    overview: String,
    /// The MR's overall behaviour change as one concrete case, shown with the overview, or null for
    /// an MR that changes nothing a caller or user can observe (a refactor, tests only).
    #[schemars(required)]
    example: Option<Example>,
    /// The review's segments, in reading order.
    segments: Vec<Segment>,
}

#[derive(Deserialize, JsonSchema)]
struct ReviewPromptArgs {
    /// An MR link, or the branch to review the current branch against (e.g. "main").
    mr: String,
}

#[derive(Clone)]
struct Delta {
    tool_router: ToolRouter<Self>,
    prompt_router: PromptRouter<Self>,
}

#[tool_router]
impl Delta {
    fn new() -> Self {
        Self { tool_router: Self::tool_router(), prompt_router: Self::prompt_router() }
    }

    /// Get a merge request's diff, with the review style guide and a diff_id for the other tools.
    #[tool]
    async fn get_mr_diff(&self, Parameters(args): Parameters<GetMrDiffArgs>) -> Result<String, String> {
        blocking(move || {
            let snapshot = match (args.diff_id, args.mr_url, args.repo_path, args.target) {
                (Some(diff_id), ..) => Snapshot::load(&diff_id)?,
                (None, Some(url), ..) => match link::parse(&url)? {
                    Link::Github { host, repo, number } => github::snapshot(&host, &repo, number, &url)?,
                    Link::Gitlab { host, project, iid } => gitlab::snapshot(&host, &project, iid, &url)?,
                },
                (None, None, Some(repo_path), Some(target)) => local::snapshot(&repo_path, &target)?,
                _ => return Err("Give mr_url, or repo_path and target.".into()),
            };
            snapshot.save()?;
            Ok(diff_text::mr_text(&snapshot, &args.files))
        })
        .await
    }

    /// Read a file as it is at the MR's head commit, with line numbers. Use this rather than your
    /// own file tools: your working tree may not match the MR.
    #[tool]
    async fn read_file(&self, Parameters(args): Parameters<ReadFileArgs>) -> Result<String, String> {
        blocking(move || {
            let mut snapshot = Snapshot::load(&args.diff_id)?;
            let content = snapshot.fetch_at_head(&args.path)?.to_string();
            snapshot.save()?; // keep the file, so the review can show it later
            Ok(diff_text::file_text(&args.path, &content, args.start, args.end))
        })
        .await
    }

    /// Check the review against the MR and save it for the Delta app. If anything is wrong,
    /// nothing is saved and every problem is listed: fix them all and call again.
    #[tool]
    async fn submit_review(&self, Parameters(args): Parameters<SubmitReviewArgs>) -> Result<String, String> {
        blocking(move || match review::submit(&args.diff_id, &args.title, &args.overview, args.example, args.segments) {
            Ok(review) => Ok(format!(
                "Saved \"{}\" ({} segments). Open Delta to read it.",
                review.title,
                review.segments.len()
            )),
            Err(problems) => Err(format!(
                "The review was not saved. Fix these and call submit_review again:\n- {}",
                problems.join("\n- ")
            )),
        })
        .await
    }
}

#[prompt_router]
impl Delta {
    /// Review a merge request (link) or the current branch (target branch) with Delta.
    #[prompt(name = "review")]
    async fn review_prompt(&self, Parameters(args): Parameters<ReviewPromptArgs>) -> Vec<PromptMessage> {
        let start = if args.mr.contains("://") {
            format!("call get_mr_diff with mr_url = \"{}\"", args.mr)
        } else {
            format!("call get_mr_diff with repo_path = your working directory and target = \"{}\"", args.mr)
        };
        vec![PromptMessage::new_text(
            Role::User,
            format!(
                "Write a Delta review: {start}. Read any code you need with read_file, then call \
                 submit_review. Follow the style guide in get_mr_diff's result exactly."
            ),
        )]
    }
}

#[tool_handler(router = self.tool_router)]
#[prompt_handler(router = self.prompt_router)]
impl ServerHandler for Delta {
    fn get_info(&self) -> ServerConfig {
        ServerConfig::new(ServerCapabilities::builder().enable_tools().enable_prompts().build())
            .with_instructions(INSTRUCTIONS)
            .with_server_info(Implementation::new("delta", env!("CARGO_PKG_VERSION")))
    }
}

/// Delta's core is blocking (git, HTTP); keep it off the async runtime's threads.
async fn blocking<T: Send + 'static>(
    work: impl FnOnce() -> Result<T, String> + Send + 'static,
) -> Result<T, String> {
    tokio::task::spawn_blocking(work).await.map_err(|e| e.to_string())?
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let server = Delta::new().serve(rmcp::transport::stdio()).await?;
    server.waiting().await?;
    Ok(())
}
