use futures::{StreamExt, future, stream};
use std::io::Write;
use strands::mcp::{McpClient, McpTransport, StdioServerParameters};
use strands::models::bedrock::BedrockModel;
use strands::{Agent, AgentStreamEvent};
use tokio::io::{AsyncBufReadExt, BufReader};

const QUIT_COMMANDS: [&str; 2] = ["/quit", "/exit"];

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

fn prompt() {
    print!("> ");
    let _ = std::io::stdout().flush();
}

fn get_mcp() -> McpClient {
    let transport = McpTransport::stdio(StdioServerParameters::new(
        "uvx",
        ["awslabs.aws-documentation-mcp-server@latest"],
    ));
    McpClient::with_transport(transport)
}

fn handle(agent: &mut Agent, prompt: String) -> impl StreamExt<Item = String> {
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

    let lines = BufReader::new(tokio::io::stdin()).lines();

    let _agent = stream::unfold(lines, |mut lines| async move {
        prompt();
        match lines.next_line().await {
            Ok(Some(line)) => Some((line, lines)),
            _ => None,
        }
    })
    .map(|line| line.trim().to_string())
    .filter(|line| future::ready(!line.is_empty()))
    .take_while(|line| future::ready(!QUIT_COMMANDS.contains(&line.as_str())))
    .fold(agent, |mut agent, line| async move {
        let mut stream = Box::pin(handle(&mut agent, line));
        while let Some(chunk) = stream.next().await {
            print!("{chunk}");
            let _ = std::io::stdout().flush();
        }
        println!();
        drop(stream);
        agent
    })
    .await;

    println!("bye");
    strands::Result::Ok(())
}
