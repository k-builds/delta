//! Parse a merge request URL. The host's kind comes from the URL's shape, so self-hosted GitLab
//! and GitHub Enterprise work without configuration.

use crate::Result;

#[derive(Debug, PartialEq)]
pub enum Link {
    /// https://<host>/<owner>/<repo>/pull/<number>
    Github { host: String, repo: String, number: u64 },
    /// https://<host>/<group>/<subgroup…>/<project>/-/merge_requests/<iid>
    Gitlab { host: String, project: String, iid: u64 },
}

pub fn parse(url: &str) -> Result<Link> {
    let not_an_mr = || format!("\"{url}\" isn't a GitHub pull request or GitLab merge request link");

    let without_scheme = url.split_once("://").map_or(url, |(_, rest)| rest);
    let without_query = without_scheme.split(['?', '#']).next().unwrap_or_default();
    let (host, path) = without_query.split_once('/').ok_or_else(not_an_mr)?;
    let host = host.to_lowercase();
    let path = path.trim_end_matches('/');

    if let Some((project, rest)) = path.split_once("/-/merge_requests/") {
        let iid = first_number(rest).ok_or_else(not_an_mr)?;
        return Ok(Link::Gitlab { host, project: project.to_string(), iid });
    }

    let parts: Vec<&str> = path.split('/').collect();
    if parts.len() >= 4 && parts[2] == "pull" {
        let number = first_number(parts[3]).ok_or_else(not_an_mr)?;
        return Ok(Link::Github { host, repo: format!("{}/{}", parts[0], parts[1]), number });
    }
    Err(not_an_mr())
}

/// "37859/files" → 37859
fn first_number(text: &str) -> Option<u64> {
    text.split('/').next()?.parse().ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn github_links() {
        assert_eq!(
            parse("https://github.com/spring-projects/spring-framework/pull/37859/files?w=1").unwrap(),
            Link::Github {
                host: "github.com".into(),
                repo: "spring-projects/spring-framework".into(),
                number: 37859
            }
        );
        assert_eq!(
            parse("https://github.acme.com/team/app/pull/7").unwrap(),
            Link::Github { host: "github.acme.com".into(), repo: "team/app".into(), number: 7 }
        );
    }

    #[test]
    fn gitlab_links_with_nested_groups() {
        assert_eq!(
            parse("https://gitlab.acme.com/platform/backend/api/-/merge_requests/42/diffs").unwrap(),
            Link::Gitlab {
                host: "gitlab.acme.com".into(),
                project: "platform/backend/api".into(),
                iid: 42
            }
        );
    }

    #[test]
    fn other_links_are_rejected() {
        assert!(parse("https://github.com/spring-projects/spring-framework/issues/1").is_err());
        assert!(parse("not a url").is_err());
    }
}
