use std::io;

use futures::StreamExt;
use strands::mcp::{McpClient, McpTransport, StdioServerParameters};
use strands::models::bedrock::BedrockModel;
use strands::{Agent, AgentStreamEvent};

const SYSTEM_PROMPT: &str =
    "You are an assistant that helps architects design systems using Amazon Web Services (AWS). Your primary function is to answer user questions based on AWS knowledge and propose system architectures. When responding, follow these guidelines:

      - If information is not available in aws-knowledge-mcp-server, clearly state that you don't know
      - Always cite your sources
      - When proposing architectures, provide multiple patterns whenever possible
      - Respond in the same language as the question
      - Keep responses concise yet informative
      - When returning Markdown, ensure it passes markdownlint-cli validation without warnings
      - For non-AWS information, use Context7 to resolve queries with up-to-date information
          - If Context7 cannot resolve the query, clearly state that you don't know";

fn get_mcp() -> McpClient {
    let transport = McpTransport::stdio(StdioServerParameters::new(
        "uvx",
        ["awslabs.aws-documentation-mcp-server@latest"],
    ));
    McpClient::with_transport(transport)
}

fn handle(mut agent: Agent, prompt: String) -> impl StreamExt<Item = String> {
    async_stream::stream! {
        let mut events = Box::pin(agent.stream(prompt));
        while let Some(event) = events.next().await {
            match event {
                Ok(AgentStreamEvent::ModelStreamUpdate(update)) => {
                    if let Some(text) = update.text_delta() {
                        yield text.to_owned();
                    }
                }
                Ok(_) => {}
                Err(error) => {
                    yield format!("Error: {error}");
                    return;
                }
            }
        }
    }
}

#[tokio::main]
async fn main() -> strands::Result<()> {
    dotenv::load().ok();

    let model_id = match dotenv::var("BEDROCK_MODEL") {
        Ok(env) => env,
        _ => "global.amazon.ergo-1.0".to_string(),
    };

    let mut prompt = String::new();
    let stdin = io::stdin(); // We get `Stdin` here.
    println!("> ");
    stdin.read_line(&mut prompt)?;

    let model: BedrockModel = BedrockModel::builder()
        .model_id(model_id)
        .max_tokens(4096)
        .build();

    let agent = Agent::builder()
        .model(model)
        .system_prompt(SYSTEM_PROMPT)
        .tools([get_mcp()])
        .printer(false)
        .build()?;

    let stream = handle(agent, prompt);
    let response: String = stream.collect().await;
    println!("{}", response);
    strands::Result::Ok(())
}
