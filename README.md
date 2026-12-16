# AI-DE

AI-DE is a tooling framework for experimenting with agent-to-agent coding scenarios with an assumption of spec-first, TDD.
It assumes, generated code is transient, but you still need to be able to navigate it at scale so it goes back to exploring the entire repo as a model then viewers over the different types of data in the model.
It is built with C# and WPF on .NET 11. The repository includes a small MVVM seam, unit tests, CI, and the AI-Forward Pack for agent-assisted engineering workflows.

## Prerequisites

- Windows 10 or later
- .NET 11 SDK (minimum version in [`global.json`](global.json)); the framework-dependent app needs the .NET 11 Windows Desktop Runtime.

See the [.NET 11 migration proof](docs/proof/net11-migration.md) for what was verified and how to return to the .NET 10 build.

## Build locally

```powershell
dotnet restore .\AiDe.sln
dotnet build .\AiDe.sln --configuration Release --no-restore
dotnet test .\AiDe.sln --configuration Release --no-build
dotnet run --project .\src\AiDe.App\AiDe.App.csproj
```

## Repository layout

- `src/AiDe.App/` - WPF application
- `tests/AiDe.App.Tests/` - xUnit tests
- `docs/` - project and AI-Forward documentation
- `docs/architecture.md` - how the app is put together
- `.github/` - GitHub Copilot configuration and CI workflows
- `.claude/` - Claude Code knowledge, skills, and agents

See `docs/ai-forward-pack/OVERVIEW.md` for the available AI-Forward workflows.

## License

AI-DE application code is licensed under the [MIT License](LICENSE).

The installed AI-Forward Pack material remains under the Apache License 2.0.
See [Third-Party Notices](THIRD-PARTY-NOTICES.md).
