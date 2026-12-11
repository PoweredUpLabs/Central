//! Minimal GitHub GraphQL client for Projects v2.

use crate::pull_requests::{
    attach_on_board_pull_requests, parse_issue_linked_pull_requests,
    parse_pull_request_closing_issues, LinkedPullRequest,
};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use thiserror::Error;

const GITHUB_GRAPHQL: &str = "https://api.github.com/graphql";

#[derive(Debug, Error)]
pub enum GitHubGraphqlError {
    #[error("HTTP error: {0}")]
    Http(#[from] reqwest::Error),
    #[error("GraphQL errors: {0}")]
    GraphQl(String),
    #[error("missing data in response")]
    MissingData,
}

#[derive(Clone)]
pub struct GitHubGraphqlClient {
    http: reqwest::Client,
    token: String,
}

impl GitHubGraphqlClient {
    pub fn new(token: impl Into<String>) -> Self {
        Self {
            http: reqwest::Client::new(),
            token: token.into(),
        }
    }

    pub async fn execute(
        &self,
        query: &str,
        variables: Option<Value>,
    ) -> Result<Value, GitHubGraphqlError> {
        let body = serde_json::json!({ "query": query, "variables": variables });
        let response = self
            .http
            .post(GITHUB_GRAPHQL)
            .header("Authorization", format!("Bearer {}", self.token))
            .header("User-Agent", "Central-conn-github-projects")
            .json(&body)
            .send()
            .await?
            .error_for_status()?;

        let payload: GraphQlResponse = response.json().await?;
        if let Some(errors) = payload.errors {
            let msg = errors
                .iter()
                .map(|e| e.message.as_str())
                .collect::<Vec<_>>()
                .join("; ");
            return Err(GitHubGraphqlError::GraphQl(msg));
        }
        payload.data.ok_or(GitHubGraphqlError::MissingData)
    }

    pub async fn user_project_by_number(
        &self,
        login: &str,
        project_number: u32,
    ) -> Result<Value, GitHubGraphqlError> {
        let query = r#"
query($login: String!, $number: Int!) {
  user(login: $login) {
    projectV2(number: $number) {
      id
      title
      fields(first: 50) {
        nodes {
          ... on ProjectV2FieldCommon { id name }
          ... on ProjectV2SingleSelectField {
            id name
            options { id name }
          }
        }
      }
      items(first: 100) {
        nodes {
          id
          fieldValues(first: 20) {
            nodes {
              ... on ProjectV2ItemFieldTextValue {
                text
                field { ... on ProjectV2FieldCommon { name } }
              }
              ... on ProjectV2ItemFieldNumberValue {
                number
                field { ... on ProjectV2FieldCommon { name } }
              }
              ... on ProjectV2ItemFieldSingleSelectValue {
                name
                field { ... on ProjectV2FieldCommon { name } }
              }
            }
          }
          content {
            ... on Issue {
              __typename
              id
              number
              title
              body
              state
              url
              closedByPullRequestsReferences(first: 25) {
                nodes {
                  ... on PullRequest {
                    number
                    title
                    url
                    state
                    isDraft
                  }
                }
              }
              timelineItems(
                first: 30
                itemTypes: [CROSS_REFERENCED_EVENT, CONNECTED_EVENT, REFERENCED_EVENT]
              ) {
                nodes {
                  ... on CrossReferencedEvent {
                    source {
                      ... on PullRequest {
                        number
                        title
                        url
                        state
                        isDraft
                      }
                    }
                  }
                  ... on ConnectedEvent {
                    subject {
                      ... on PullRequest {
                        number
                        title
                        url
                        state
                        isDraft
                      }
                    }
                  }
                }
              }
            }
            ... on PullRequest {
              __typename
              id
              number
              title
              body
              state
              url
              isDraft
              closingIssuesReferences(first: 20) {
                nodes { number title url }
              }
            }
            ... on DraftIssue { __typename title body }
          }
        }
      }
    }
  }
}"#;
        self.execute(
            query,
            Some(serde_json::json!({ "login": login, "number": project_number })),
        )
        .await
    }

    pub async fn update_single_select_field(
        &self,
        project_id: &str,
        item_id: &str,
        field_id: &str,
        option_id: &str,
    ) -> Result<(), GitHubGraphqlError> {
        let query = r#"
mutation($project: ID!, $item: ID!, $field: ID!, $option: String!) {
  updateProjectV2ItemFieldValue(
    input: {
      projectId: $project
      itemId: $item
      fieldId: $field
      value: { singleSelectOptionId: $option }
    }
  ) {
    projectV2Item { id }
  }
}"#;
        self.execute(
            query,
            Some(serde_json::json!({
                "project": project_id,
                "item": item_id,
                "field": field_id,
                "option": option_id,
            })),
        )
        .await?;
        Ok(())
    }

    pub async fn update_text_field(
        &self,
        project_id: &str,
        item_id: &str,
        field_id: &str,
        text: &str,
    ) -> Result<(), GitHubGraphqlError> {
        let query = r#"
mutation($project: ID!, $item: ID!, $field: ID!, $text: String!) {
  updateProjectV2ItemFieldValue(
    input: {
      projectId: $project
      itemId: $item
      fieldId: $field
      value: { text: $text }
    }
  ) {
    projectV2Item { id }
  }
}"#;
        self.execute(
            query,
            Some(serde_json::json!({
                "project": project_id,
                "item": item_id,
                "field": field_id,
                "text": text,
            })),
        )
        .await?;
        Ok(())
    }

    pub async fn update_issue(
        &self,
        issue_id: &str,
        title: Option<&str>,
        body: Option<&str>,
    ) -> Result<(), GitHubGraphqlError> {
        let query = r#"
mutation($id: ID!, $title: String, $body: String) {
  updateIssue(input: { id: $id, title: $title, body: $body }) {
    issue { id }
  }
}"#;
        self.execute(
            query,
            Some(serde_json::json!({ "id": issue_id, "title": title, "body": body })),
        )
        .await?;
        Ok(())
    }
}

#[derive(Debug, Deserialize)]
struct GraphQlResponse {
    data: Option<Value>,
    errors: Option<Vec<GraphQlError>>,
}

#[derive(Debug, Deserialize)]
struct GraphQlError {
    message: String,
}

/// Parsed board row for sync and Grok bridge export.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ProjectBoardItem {
    pub project_item_id: String,
    pub issue_number: Option<u32>,
    pub issue_node_id: Option<String>,
    pub pull_request_number: Option<u32>,
    pub pull_request_is_draft: bool,
    pub pull_request_closes_issues: Vec<u32>,
    pub title: String,
    pub body: String,
    pub state: Option<String>,
    pub url: Option<String>,
    pub status: Option<String>,
    pub priority: Option<i64>,
    pub dewey_codes_field: String,
    pub is_draft: bool,
    pub is_pull_request: bool,
    pub linked_pull_requests: Vec<LinkedPullRequest>,
}

pub fn parse_project_response(data: &Value) -> Option<(String, String, Vec<ProjectBoardItem>)> {
    let project = data
        .pointer("/user/projectV2")
        .or_else(|| data.pointer("/organization/projectV2"))?;
    let project_id = project.get("id")?.as_str()?.to_string();
    let title = project
        .get("title")
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .to_string();
    let mut items = Vec::new();
    let nodes = project
        .pointer("/items/nodes")
        .and_then(|v| v.as_array())
        .cloned()
        .unwrap_or_default();
    for node in nodes {
        let project_item_id = node.get("id")?.as_str()?.to_string();
        let mut status = None;
        let mut priority = None;
        let mut dewey_codes_field = String::new();
        if let Some(fv) = node
            .pointer("/fieldValues/nodes")
            .and_then(|v| v.as_array())
        {
            for field in fv {
                let name = field
                    .pointer("/field/name")
                    .and_then(|v| v.as_str())
                    .unwrap_or("");
                if name.eq_ignore_ascii_case("Status") {
                    status = field.get("name").and_then(|v| v.as_str()).map(String::from);
                }
                if name.eq_ignore_ascii_case("Priority") {
                    priority = field.get("number").and_then(|v| v.as_i64());
                }
                if name.eq_ignore_ascii_case("Dewey Codes")
                    || name.eq_ignore_ascii_case("Dewey Code")
                {
                    if let Some(text) = field.get("text").and_then(|v| v.as_str()) {
                        dewey_codes_field = text.to_string();
                    }
                }
            }
        }
        let content = node.get("content")?;
        let typename = content
            .get("__typename")
            .and_then(|v| v.as_str())
            .unwrap_or("");
        let is_pr = typename == "PullRequest";
        let is_issue = typename == "Issue"
            || (typename.is_empty()
                && content.get("number").is_some()
                && content.get("state").is_some()
                && !content.get("isDraft").is_some());

        let mut linked_pull_requests = Vec::new();
        let (
            issue_number,
            issue_node_id,
            pull_request_number,
            pull_request_is_draft,
            pull_request_closes_issues,
            title,
            body,
            state,
            url,
            is_draft,
            is_pull_request,
        ) = if is_pr {
            let pr_num = content.get("number")?.as_u64()? as u32;
            (
                None,
                None,
                Some(pr_num),
                content
                    .get("isDraft")
                    .and_then(|v| v.as_bool())
                    .unwrap_or(false),
                parse_pull_request_closing_issues(content),
                content
                    .get("title")
                    .and_then(|v| v.as_str())
                    .unwrap_or("")
                    .to_string(),
                content
                    .get("body")
                    .and_then(|v| v.as_str())
                    .unwrap_or("")
                    .to_string(),
                content
                    .get("state")
                    .and_then(|v| v.as_str())
                    .map(String::from),
                content
                    .get("url")
                    .and_then(|v| v.as_str())
                    .map(String::from),
                false,
                true,
            )
        } else if is_issue {
            linked_pull_requests = parse_issue_linked_pull_requests(content);
            (
                Some(content.get("number")?.as_u64()? as u32),
                content.get("id").and_then(|v| v.as_str()).map(String::from),
                None,
                false,
                Vec::new(),
                content
                    .get("title")
                    .and_then(|v| v.as_str())
                    .unwrap_or("")
                    .to_string(),
                content
                    .get("body")
                    .and_then(|v| v.as_str())
                    .unwrap_or("")
                    .to_string(),
                content
                    .get("state")
                    .and_then(|v| v.as_str())
                    .map(String::from),
                content
                    .get("url")
                    .and_then(|v| v.as_str())
                    .map(String::from),
                false,
                false,
            )
        } else if content.get("title").is_some() {
            (
                None,
                None,
                None,
                false,
                Vec::new(),
                content
                    .get("title")
                    .and_then(|v| v.as_str())
                    .unwrap_or("")
                    .to_string(),
                content
                    .get("body")
                    .and_then(|v| v.as_str())
                    .unwrap_or("")
                    .to_string(),
                None,
                None,
                true,
                false,
            )
        } else {
            continue;
        };
        items.push(ProjectBoardItem {
            project_item_id,
            issue_number,
            issue_node_id,
            pull_request_number,
            pull_request_is_draft,
            pull_request_closes_issues,
            title,
            body,
            state,
            url,
            status,
            priority,
            dewey_codes_field,
            is_draft,
            is_pull_request,
            linked_pull_requests,
        });
    }
    attach_on_board_pull_requests(&mut items);
    Some((project_id, title, items))
}
