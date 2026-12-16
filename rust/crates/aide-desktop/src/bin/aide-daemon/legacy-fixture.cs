// Compiled only by legacy-fixture.ps1 in temporary exports of the two pinned peers.
using System.Runtime.Versioning;
using System.Text.Json;
using AiDe.Core.Dispatch;
using AiDe.Core.Facts;
using AiDe.Core.Ipc;
using AiDe.Core.Projections;
using AiDe.Core.Store;
#if WIRE3
using AiDe.Core.Store.Records;
#endif

[assembly: SupportedOSPlatform("windows")]

internal static class Peer
{
    const string Notebook = "qa-notebook";
    const string Attempt = "qa-attempt";
    const string Node = "qa:subject";
    const string Original = "closed legacy revision\r\n雪";
    static readonly JsonSerializerOptions Wire = WorkspaceOperations.Wire;

    static async Task Main(string[] args)
    {
        var mode = args[0];
        var workspace = args[1];
        if (!workspace.StartsWith(@"C:\Synthetic Labs\Aide Wire Qualification\qa-", StringComparison.Ordinal))
            throw new ArgumentException("expected the synthetic workspace identity");
        var workspaceId = IpcPipeName.ForWorkspace(workspace);
        using var time = new CancellationTokenSource(TimeSpan.FromSeconds(30));

        if (mode == "probe")
        {
            await using var client = await IpcClient.ConnectAsync(args[2], TimeSpan.FromSeconds(5), time.Token);
            Check(await client.OpenWorkspaceAsync(workspaceId, 0, time.Token));
            async Task<IpcResponse> Invoke(string operation, object? payload = null, long? epoch = null)
            {
#if WIRE3
                JsonElement? encoded = payload is null ? null : JsonSerializer.SerializeToElement(payload, Wire);
#else
                string? encoded = payload is null ? null : JsonSerializer.Serialize(payload, Wire);
#endif
                return await client.InvokeAsync(operation, Guid.NewGuid().ToString("N"),
                    workspaceId, epoch ?? client.Epoch, encoded, time.Token);
            }
            var ping = Check(await Invoke("ping"));
            var epoch = Check(await Invoke("epoch"));
            var describe = Check(await Invoke("describe", new { nodeId = Node, maxNeighbors = 1 }));
            var unknown = Check(await Invoke("describe", new { nodeId = "qa:unknown", maxNeighbors = 0 }));
            var stale = await Invoke("ping", epoch: client.Epoch + 1);
            if (stale.ErrorCode != IpcErrorCodes.EpochStale)
                throw new InvalidOperationException("stale epoch admitted");
            if (args.Length == 4 && args[3] == "rust")
            {
                var write = await Invoke("notebook.open", new { notebookId = Notebook, journeyTitle = "must refuse" });
#if WIRE3
                if (write.ErrorCode != IpcErrorCodes.NotAuthorized)
#else
                if (write.ErrorCode != IpcErrorCodes.MalformedEnvelope)
#endif
                    throw new InvalidOperationException("unexpected mutation refusal: " + write.ErrorCode);
            }
#if WIRE3
            var latest = Check(await Invoke("notebook.revision.latest", new { notebookId = Notebook }));
            var missingNotebook = Check(await Invoke("notebook.revision.latest", new { notebookId = "absent" }));
            var attempt = Check(await Invoke("attempt.read", new { dispatchKey = Attempt }));
            var missingAttempt = Check(await Invoke("attempt.read", new { dispatchKey = "absent" }));
            Emit(new { ping, epoch, describe, unknown, latest, missingNotebook, attempt, missingAttempt });
#else
            var notebook = await Invoke("notebook.revision.latest", new { notebookId = Notebook });
            var attempt = await Invoke("attempt.read", new { dispatchKey = Attempt });
            if (notebook.ErrorCode != IpcErrorCodes.MalformedEnvelope || attempt.ErrorCode != IpcErrorCodes.MalformedEnvelope)
                throw new InvalidOperationException("wire 2 admitted a wire 3 operation");
            Emit(new { ping, epoch, describe, unknown });
#endif
            return;
        }

        // The runner supplies newly created files in its own temporary directories.
        var path = args[2];
        using var store = WorkspaceStore.Open(path);
        if (mode == "seed")
        {
            Seed(store, workspaceId);
            Emit(new { workspace, notebookId = Notebook, revision = 1, body = Original, attempt = Attempt });
        }
        else if (mode == "serve")
        {
            string pipe = args[3];
            if (pipe != workspaceId && !pipe.StartsWith("aide-legacy-qa-", StringComparison.Ordinal))
                throw new ArgumentException("expected a private fixture pipe");
            var endpoint = new DaemonEndpoint(workspaceId, new CapabilityRegistry(), _ => store.CoreEpoch);
            DaemonOperations.Register(endpoint, () => store.CoreEpoch);
            WorkspaceOperations.Register(endpoint, new ProjectionService(store));
#if WIRE3
            WorkspaceOperations.RegisterDispatch(endpoint, new BoundaryDispatcher(store));
            WorkspaceOperations.RegisterNotebook(endpoint, new NotebookService(store));
#endif
            var server = new IpcServer(pipe, endpoint, new(MaxConnections: 1));
            var run = server.RunAsync(time.Token);
            Emit(new { pid = Environment.ProcessId, epoch = store.CoreEpoch, pipeName = pipe });
            await run;
        }
#if WIRE3
        else if (mode == "read")
        {
            using var reader = store.BeginRead();
            var original = reader.ReadNotebookRevision(Notebook, 1);
            var latest = reader.ReadLatestNotebookRevision(Notebook);
            var attempt = new BoundaryDispatcher(store).ReadAttempt(Attempt);
            Emit(new { original, latest, attempt });
        }
#endif
        else
        {
            throw new ArgumentException("unknown fixture mode");
        }
    }

    static void Seed(WorkspaceStore store, string workspace)
    {
        using var writer = store.BeginWrite();
        writer.RecordCommandReceipt(workspace, new CallerPrincipal("fixture", CallerKind.Shell),
            "fixture.seed", "qa-seed", "Completed", null);
        writer.UpsertNode(Node, "class", "Synthetic node");
        writer.UpsertNode("qa:target", "method", "Synthetic method");
        const string scope = "qa-scope";
        const string revision = "fixture-rev+x17";
        var provenance = new Provenance("fixture.cs", null, "fixture", "1", DateTimeOffset.UnixEpoch);
        writer.DesireScopeGeneration(scope, 1, revision);
        writer.CommitSnapshot(scope, 1, revision, [
            new(scope, revision, Node, "has_type", "class", EvidenceOrigin.Static, VerificationStatus.Verified, provenance),
            new(scope, revision, Node, "calls", "qa:target", EvidenceOrigin.Static, VerificationStatus.Inferred, provenance),
            new(scope, revision, Node, "has_member", "qa:target", EvidenceOrigin.Static, VerificationStatus.Verified, provenance),
            new(scope, revision, Node, "members_truncated", "3", EvidenceOrigin.Static, VerificationStatus.Verified, provenance),
            new(scope, revision, Node, "node_class", "knowledge", EvidenceOrigin.Static, VerificationStatus.Verified, provenance),
        ], complete: true);
#if WIRE3
        writer.OpenNotebook(Notebook, "Synthetic work");
        writer.SaveNotebookRevision(Notebook, Original, null);
        writer.UpsertSession("qa-session", 1, SessionProcessingClass.LocalOnly, "Synthetic session");
        writer.AppendAttempt(new AttemptRow(Attempt, workspace, store.CoreEpoch, Notebook, 1, "qa-session", 1));
        writer.AppendOutcome(new(Attempt, DispatchState.Dispatched));
        writer.AppendOutcome(new(Attempt, DispatchState.DeliveryUnknown, Cause: "host_restart"));
#endif
        writer.Commit();
    }

#if WIRE3
    static JsonElement? Check(IpcResponse response)
#else
    static object? Check(IpcResponse response)
#endif
    {
        if (!response.Ok)
            throw new InvalidOperationException("probe refused: " + response.ErrorCode);
        return response.Payload;
    }

    static void Emit(object value)
    {
        Console.WriteLine(JsonSerializer.Serialize(value, Wire));
        Console.Out.Flush();
    }
}
