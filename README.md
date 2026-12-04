# strands-sdk-rust-example

AWS Strands Agents SDK for Rust を使用した、Amazon Bedrock 対応の AWS アーキテクチャ支援エージェントのサンプルです。

## 概要

このプロジェクトは、Rust 製の AI エージェントフレームワーク [Strands Agents SDK](https://github.com/strands-agents/sdk-rust) を用いて、Amazon Bedrock 上のモデル (デフォルト: `global.amazon.ergo-1.0`) と MCP (Model Context Protocol) サーバーを連携させたサンプルアプリケーションです。

環境変数 `BEDROCK_MODEL` (`.env` ファイル) で使用する Bedrock モデルを変更できます。

標準入力から質問を受け取り、AWS ドキュメント MCP サーバー (`awslabs.aws-documentation-mcp-server`) を参照しながら、AWS に関する質問への回答やシステムアーキテクチャの提案を行います。

対話モード（REPL）として動作し、`> ` プロンプトで連続して質問を入力できます。`/quit` または `/exit` で終了します。

## 主な機能

- **Amazon Bedrock 連携**: デフォルトで `global.amazon.ergo-1.0` モデルを使用 (max_tokens: 4096)。`BEDROCK_MODEL` 環境変数で変更可能
- **MCP サーバー連携**: `awslabs.aws-documentation-mcp-server` を stdio トランスポート経由で利用し、AWS ドキュメントを参照
- **環境変数 / `.env` 対応**: `BEDROCK_MODEL` 環境変数 (`.env` ファイル) で使用モデルを指定可能
- **ストリーミング応答**: モデルからのテキストデルタをストリーミングで出力
- **対話モード (REPL)**: `> ` プロンプトで連続して質疑応答を行う。`/quit` または `/exit` で終了
- **日本語対応**: 質問と同じ言語で応答
- **出典明記**: AWS 知識に基づく回答では出典を明記

## 前提条件

- [Rust](https://www.rust-lang.org/) (Edition 2024)
- [uv](https://github.com/astral-sh/uv) (`uvx` コマンドが利用可能であること)
- AWS アカウントおよび Amazon Bedrock へのアクセス権限
- モデル `global.amazon.ergo-1.0` が利用可能なリージョンでのクロスリージョン推論設定 (必要に応じて)

## セットアップ

### 1. リポジトリをクローン

```sh
git clone https://github.com/poad/strands-sdk-rust-example.git
cd strands-sdk-rust-example
```

### 2. AWS 認証情報の設定

Amazon Bedrock を呼び出すため、AWS 認証情報を環境変数または AWS CLI プロファイルで設定してください。

```sh
export AWS_ACCESS_KEY_ID=YOUR_ACCESS_KEY
export AWS_SECRET_ACCESS_KEY=YOUR_SECRET_KEY
export AWS_DEFAULT_REGION=us-east-1
```

または `aws configure` でプロファイルを設定してください。

### 3. `.env` ファイルの作成 (任意)

使用する Bedrock モデルを変更するには、プロジェクトルートに `.env` ファイルを作成し `BEDROCK_MODEL` を設定してください。`.env` は `.gitignore` によりコミット対象外です。

```sh
echo 'BEDROCK_MODEL=anthropic.claude-3-5-sonnet-20241022-v2:0' > .env
```

指定しない場合はデフォルトの `global.amazon.ergo-1.0` が使用されます。

### 4. ビルド

```sh
cargo build
```

## 使い方

```sh
cargo run
```

起動後、`> ` プロンプトが表示されるので質問を入力し Enter を押してください。回答がストリーミングで表示されます。連続して複数の質問を入力できます。`/quit` または `/exit` で終了します。

例:

```sh
> Amazon EC2 と AWS Lambda の違いを教えてください
...（ストリーミングで回答が表示されます）...
> サーバーレスアーキテクチャのベストプラクティスを教えてください
...（ストリーミングで回答が表示されます）...
> /quit
bye
```

### 開発コマンド

```sh
cargo test        # テスト実行
cargo clippy      # リンタ実行
cargo fmt         # コードフォーマット
cargo update      # クレートの更新 (update.sh も参照)
```

## プロジェクト構成

```plaintext
strands-sdk-rust-example/
├── Cargo.toml            # プロジェクト設定と依存クレート
├── Cargo.lock
├── src/main.rs           # エージェントのエントリーポイント
├── update.sh             # 依存クレート更新スクリプト
├── LICENSE               # MIT License
├── .gitignore
└── .github/
    ├── workflows/
    │   ├── cicd.yml      # ビルド・テスト・clippy・fmt
    │   └── auto-merge.yml
    └── dependabot.yml
```

### 主要な依存クレート

| クレート | バージョン | 用途 |
| ------- | -------- | --- |
| strands | 0.1.0 (mcp) | Strands Agents SDK for Rust (MCP 機能含む) |
| tokio | 1.54.1 | 非同期ランタイム |
| tokio-stream | 0.1.19 | 標準入力のストリーム処理 |
| serde / serde_json | 1 | シリアライズ/デシリアライズ |
| futures | 0.3.34 | ストリーム処理 |
| async-stream | 0.3.6 | 非同期ストリーム |
| dotenvs | 0.2.2 | 環境変数 (`.env` ファイル) の読み込み |

## CI/CD

GitHub Actions により、main ブランチへの push およびプルリクエスト時に以下が自動実行されます:

- `cargo test`
- `cargo clippy`
- `cargo fmt`

Dependabot により Rust クレートおよび GitHub Actions の依存関係が毎日自動更新され、auto-merge が有効です。

## ライセンス

このプロジェクトは [MIT License](LICENSE) 下で公開されています。

Copyright (c) 2026 Kenji Saito

## 作者

[poad](https://github.com/poad) / Kenji Saito
