using System.Text.Json;
using System.Runtime.InteropServices;
using System.IO.Pipes;
using AiDe.Core;
using AiDe.Core.Ipc;

internal static class Peer
{
    [DllImport("kernel32.dll", SetLastError = true)]
    private static extern bool GetNamedPipeServerProcessId(Microsoft.Win32.SafeHandles.SafePipeHandle pipe, out uint pid);

    private static void AdmitPipe(string name)
    {
        if (!System.Text.RegularExpressions.Regex.IsMatch(name, @"\Aaide-legacy-qa-[a-z0-9-]{1,80}\z"))
            throw new ArgumentException("isolated test pipe required");
    }

    public static async Task<int> Main(string[] args)
    {
        using var deadline = new CancellationTokenSource(TimeSpan.FromSeconds(90));
        var ct = deadline.Token;
        if (args.Length < 3) return 64;
        var mode = args[0];
        var pipe = args[1];
        AdmitPipe(pipe);
#if V3
        if (mode is "seed" or "read-copy")
        {
            var root = Path.GetFullPath(args[2]);
            if (!Path.IsPathFullyQualified(args[2]) || !Path.GetFileName(root).StartsWith("aide-recovery-", StringComparison.Ordinal)
                || !File.Exists(Path.Combine(root, "peer-owned"))) throw new ArgumentException("owned disposable root required");
            var workspace = Path.Combine(root, "workspace");
            Directory.CreateDirectory(workspace);
            using var store = AiDe.Core.Store.WorkspaceStore.Open(Path.Combine(root, "legacy.db"));
            var notebooks = new NotebookService(store);
            if (mode == "seed")
            {
                notebooks.Open(new NotebookOpenRequest("peer-notebook", "Synthetic interoperability"));
                notebooks.SaveRevision(new NotebookSaveRequest("peer-notebook", "original peer revision"));
                using var writer = store.BeginWrite();
                writer.UpsertNode("peer-node", "file", "Peer entry");
                writer.RecordCommandReceipt(IpcPipeName.ForWorkspace(workspace), new AiDe.Core.Facts.CallerPrincipal("synthetic-peer", AiDe.Core.Facts.CallerKind.Shell), "fixture", "seed", "ok", null);
                writer.Commit();
            }
            Console.WriteLine(JsonSerializer.Serialize(new { workspace, notebookId = "peer-notebook", latest = notebooks.LatestRevision(new NotebookLatestRequest("peer-notebook")) }));
            return 0;
        }
#endif
        if (mode == "serve")
        {
            var root = Path.GetFullPath(args[2]);
            if (!Path.IsPathFullyQualified(args[2]) ||
                !Path.GetFileName(root).StartsWith("aide-recovery-", StringComparison.Ordinal) ||
                !File.Exists(Path.Combine(root, "peer-owned")))
                throw new ArgumentException("owned disposable root required");
            var workspace = Path.Combine(root, "workspace");
            Directory.CreateDirectory(workspace);
            var identity = IpcPipeName.ForWorkspace(workspace);
            using var core = WorkspaceCore.Open(identity, workspace, Path.Combine(root, "data"));
            using (var writer = core.Store.BeginWrite())
            {
                writer.UpsertNode("peer-node", "file", "Peer entry");
                writer.Commit();
            }
            var endpoint = new DaemonEndpoint(identity, new CapabilityRegistry(), _ => core.Store.CoreEpoch);
            DaemonOperations.Register(endpoint, () => core.Store.CoreEpoch);
            WorkspaceOperations.Register(endpoint, core.Projections);
#if V3
            var notes = new NotebookService(core.Store);
            notes.Open(new NotebookOpenRequest("peer-notebook", "Synthetic interoperability"));
            notes.SaveRevision(new NotebookSaveRequest("peer-notebook", "original peer revision"));
            WorkspaceOperations.RegisterNotebook(endpoint, notes);
            WorkspaceOperations.RegisterDispatch(endpoint, new AiDe.Core.Dispatch.BoundaryDispatcher(core.Store));
            foreach (var mutation in new[] { WorkspaceOperations.NotebookOpen, WorkspaceOperations.NotebookRevisionSave,
                WorkspaceOperations.DispatchBegin, WorkspaceOperations.DispatchFinalize, WorkspaceOperations.AttemptBegin,
                WorkspaceOperations.AttemptOutcome, WorkspaceOperations.AttemptSweep, WorkspaceOperations.AttemptWithdraw })
                endpoint.Register(mutation, (_, _) => IpcResponse.Error("peer.read_only", "fixture endpoint is read only"));
#endif
            var server = new IpcServer(pipe, endpoint);
            var running = server.RunAsync(ct);
            Console.WriteLine(JsonSerializer.Serialize(new { ready = true, pid = Environment.ProcessId }));
            Console.Out.Flush();
            await running;
            return 0;
        }
        if (mode != "client" || args.Length < 5) return 64;
        var expectedPid = uint.Parse(args[2]);
        var ws = IpcPipeName.ForWorkspace(args[3]);
        await using var client = await IpcClient.ConnectAsync(pipe, TimeSpan.FromSeconds(5), ct);
        // Observe the exact original connection; a separate probe would leave a replacement race.
        var connected = (NamedPipeClientStream)typeof(IpcClient).GetField("_pipe", System.Reflection.BindingFlags.Instance | System.Reflection.BindingFlags.NonPublic)!.GetValue(client)!;
        if (!GetNamedPipeServerProcessId(connected.SafePipeHandle, out var actual) || actual != expectedPid)
            throw new InvalidOperationException("server PID mismatch");
        var opened = await client.OpenWorkspaceAsync(ws, 0, ct);
        if (!opened.Ok) { Console.WriteLine(JsonSerializer.Serialize(new { ok = false, errorCode = opened.ErrorCode })); return 2; }
        var operations = args[4] == "suite" ? new[] { "ping", "epoch", "describe",
#if V3
            "notebook.revision.latest", "attempt.read",
#endif
        } : new[] { args[4] };
        var failed = false;
        foreach (var op in operations)
        {
            if (op is not ("ping" or "epoch" or "describe" or "notebook.revision.latest" or "attempt.read"))
                throw new ArgumentException("read operation required");
            var raw = args.Length > 5 ? args[5] : op switch
            {
                "describe" => "{\"nodeId\":\"peer-node\",\"maxNeighbors\":4}",
                "notebook.revision.latest" => "{\"notebookId\":\"peer-notebook\"}",
                "attempt.read" => "{\"dispatchKey\":\"missing\"}",
                _ => "null"
            };
#if V3
            JsonElement? payload = raw == "null" ? null : JsonSerializer.Deserialize<JsonElement>(raw);
#else
            string? payload = raw == "null" ? null : raw;
#endif
            var response = await client.InvokeAsync(op, Guid.NewGuid().ToString("N"), ws, client.Epoch, payload, ct);
            // Handshake is never printed: its payload contains a capability.
            Console.WriteLine(JsonSerializer.Serialize(new { operation = op, ok = response.Ok, errorCode = response.ErrorCode, payload = response.Payload }));
            failed |= !response.Ok;
        }
        return failed ? 2 : 0;
    }
}
