
using System.Runtime.Versioning;
using System.Security.Cryptography;
using System.Text;
using System.Text.Json;
using AiDe.Core.Ipc;
using AiDe.Core.Dispatch;
using AiDe.Core.Facts;
using AiDe.Core.Store;

[assembly: SupportedOSPlatform("windows")]

internal static class Program
{
    private const string Original = "original \r\n雪";
    private const string Edited = "candidate \r\n🚲";
    private const string ExistingId = "csharp-existing";
    private const string CreatedId = "csharp-created";
    private const string Title = "C# journey 雪";
    private static readonly JsonSerializerOptions Wire = WorkspaceOperations.Wire;

    private static async Task Main(string[] args)
    {
        var workspace = args[1];
        Require(workspace.StartsWith(@"C:\Synthetic Labs\Legacy Write QA\", StringComparison.Ordinal),
            "synthetic workspace required");
        var identity = IpcPipeName.ForWorkspace(workspace);
        using var timeout = new CancellationTokenSource(TimeSpan.FromSeconds(25));

        if (args[0] == "versions")
        {
            await CheckVersions(args[2], identity, timeout.Token);
            return;
        }

        if (args[0] is "write" or "replay")
        {
            Require(args[2].StartsWith("aide-legacy-write-qa-", StringComparison.Ordinal), "private QA pipe required");
            await using var client = await IpcClient.ConnectAsync(args[2], TimeSpan.FromSeconds(5), timeout.Token);
            Require((await client.OpenWorkspaceAsync(identity, 0, timeout.Token)).Ok, "open workspace");
            Require(client.Epoch == 2, "candidate epoch");
            Task<IpcResponse> Invoke(string operation, string command, object body) => client.InvokeAsync(
                operation, command, identity, client.Epoch, JsonSerializer.SerializeToElement(body, Wire), timeout.Token);
            async Task<T> Query<T>(string operation, string command, object body) where T : class
            {
                var response = await Invoke(operation, command, body);
                Require(response.Ok, $"{operation} refused: {response.ErrorCode}");
                return response.Payload?.Deserialize<T>(Wire) ?? throw new InvalidOperationException($"missing {operation} result");
            }

            var latest = new NotebookLatestRequest(ExistingId);
            var saved = new NotebookSaveRequest(ExistingId, Edited, 1);
            const string openCommand = "open-existing";
            var openRequest = new NotebookOpenRequest(ExistingId, "Do not rename the original journey");
            var expectedOpen = new NotebookOpenResult(ExistingId, $"journey-{ExistingId}");
            var existingOpen = await Query<NotebookOpenResult>(WorkspaceOperations.NotebookOpen, openCommand, openRequest);
            Require(existingOpen == expectedOpen, "existing notebook owner");
            if (args[0] == "replay")
            {
                var conflict = await Invoke(WorkspaceOperations.NotebookOpen, openCommand,
                    new NotebookOpenRequest(ExistingId, "Different title"));
                Require(!conflict.Ok && conflict.ErrorCode == "LEGACY_COMMAND_CONFLICT", "durable existing-open conflict");
                var replay = await Query<NotebookSaveResult>(WorkspaceOperations.NotebookRevisionSave, "existing-2", saved);
                var read = await Query<NotebookLatestResult>(WorkspaceOperations.NotebookRevisionLatest, "read-replay", latest);
                Require(replay.RevisionNo == 2 && replay.BodySha == Hash(Edited), "durable receipt");
                Require(read.Revision?.SavedAt == replay.SavedAt && read.Revision?.Body == Edited, "matching read after restart");
                Emit(new { existingOpen, conflict = conflict.ErrorCode, replay, read.Revision });
                return;
            }

            var initial = await Query<NotebookLatestResult>(WorkspaceOperations.NotebookRevisionLatest, "read-original", latest);
            Require(initial.Revision is { RevisionNo: 1, ParentRevisionNo: null, Body: Original }, "original body");
            var opened = await Query<NotebookOpenResult>(WorkspaceOperations.NotebookOpen, "open-created", new NotebookOpenRequest(CreatedId, Title));
            Require(opened == new NotebookOpenResult(CreatedId, $"journey-{CreatedId}"), "created owner");
            var refused = await Invoke(WorkspaceOperations.NotebookRevisionSave, "bad-parent", new NotebookSaveRequest(ExistingId, Edited, null));
            Require(!refused.Ok && refused.ErrorCode == StoreErrorCodes.ReferenceViolation, "parent check");
            var updated = await Query<NotebookSaveResult>(WorkspaceOperations.NotebookRevisionSave, "existing-2", saved);
            Require(updated.RevisionNo == 2 && updated.BodySha == Hash(Edited), "existing revision result");
            var first = await Query<NotebookSaveResult>(WorkspaceOperations.NotebookRevisionSave, "created-1", new NotebookSaveRequest(CreatedId, Original));
            Require(first.RevisionNo == 1 && first.BodySha == Hash(Original), "first revision result");
            var head = await Query<NotebookLatestResult>(WorkspaceOperations.NotebookRevisionLatest, "read-candidate", latest);
            Require(head.Revision is { RevisionNo: 2, ParentRevisionNo: 1, Body: Edited }
                && head.Revision.BodySha == updated.BodySha && head.Revision.SavedAt == updated.SavedAt, "candidate readback");
            Emit(new { opened, existingOpen, oldRevision = initial.Revision, updated, first, newRevision = head.Revision, refusal = refused.ErrorCode });
            return;
        }

        using var store = WorkspaceStore.Open(args[2]);
        switch (args[0])
        {
            case "seed":
                using (var writer = store.BeginWrite())
                {
                    writer.RecordCommandReceipt(identity, new CallerPrincipal("fixture", CallerKind.Shell),
                        "fixture.seed", "seed", "Completed", null);
                    writer.OpenNotebook(ExistingId, "Original journey");
                    writer.SaveNotebookRevision(ExistingId, Original, null);
                    writer.Commit();
                }
                Emit(new { identity, notebookId = ExistingId, revisionNo = 1, bodySha = Hash(Original) });
                break;
            case "read":
                using (var reader = store.BeginRead())
                {
                    var existing = reader.ReadNotebook(ExistingId);
                    var existingJourney = reader.ReadJourney($"journey-{ExistingId}");
                    var created = reader.ReadNotebook(CreatedId);
                    var journey = reader.ReadJourney($"journey-{CreatedId}");
                    var oldRevision = reader.ReadNotebookRevision(ExistingId, 1);
                    var newRevision = reader.ReadNotebookRevision(ExistingId, 2);
                    var first = reader.ReadNotebookRevision(CreatedId, 1);
                    Require(existing?.OwnerJourneyId == $"journey-{ExistingId}" && existingJourney?.Title == "Original journey",
                        "C# preserved original notebook owner and journey title");
                    Require(created?.OwnerJourneyId == $"journey-{CreatedId}" && journey?.Title == Title, "C# journey and notebook");
                    Require(oldRevision?.Body == Original && oldRevision.BodySha == Hash(Original), "C# preserved original");
                    Require(newRevision?.Body == Edited && newRevision.ParentRevisionNo == 1 && newRevision.BodySha == Hash(Edited), "C# stored candidate");
                    Require(first?.Body == Original && first.ParentRevisionNo is null && first.BodySha == Hash(Original), "C# stored first revision");
                    Emit(new { existing, existingJourney, created, journey, oldRevision, newRevision, first });
                }
                break;
            default:
                throw new ArgumentException("invalid fixture mode");
        }
    }

    private static async Task CheckVersions(string pipeName, string identity, CancellationToken cancellationToken)
    {
        var write = pipeName.StartsWith("aide-legacy-write-qa-", StringComparison.Ordinal);
        Require(write || pipeName.StartsWith("aide-legacy-qa-", StringComparison.Ordinal), "private QA pipe required");
        int[] expected = write ? [IpcVersion.Current] : IpcVersion.Supported.Order().ToArray();
        await using var pipe = IpcPipeFactory.CreateClient(pipeName);
        await pipe.ConnectAsync(5000, cancellationToken);

        async Task<IpcResponse> Exchange(string kind, string operation, int version, IpcOpenResult? opened = null)
        {
            var message = new IpcMessage(kind, new IpcRequest(version, operation, Guid.NewGuid().ToString("N"),
                identity, opened?.Epoch ?? 0, opened?.Capability, null));
            await IpcFraming.WriteAsync(pipe, JsonSerializer.Serialize(message, Wire), cancellationToken);
            var raw = await IpcFraming.ReadAsync(pipe, cancellationToken);
            return JsonSerializer.Deserialize<IpcResponse>(raw ?? throw new InvalidOperationException("missing wire reply"), Wire)
                ?? throw new InvalidOperationException("missing IPC response");
        }

        void CheckRefusal(IpcResponse reply)
        {
            var diagnostic = new { reply.Ok, reply.ErrorCode, reply.SupportedVersions };
            Require(!reply.Ok && reply.Payload is null && reply.ErrorCode == IpcErrorCodes.UnsupportedVersion
                && reply.SupportedVersions is { } versions && versions.Order().SequenceEqual(expected),
                $"incorrect version refusal: {JsonSerializer.Serialize(diagnostic, Wire)}");
        }

        var rejectedMajor = write ? IpcVersion.Previous : IpcVersion.Previous - 1;
        var first = await Exchange(IpcMessage.Open, "open", rejectedMajor);
        CheckRefusal(first);
        var open = await Exchange(IpcMessage.Open, "open", IpcVersion.Current);
        var session = IpcPayload.Read<IpcOpenResult>(open.Payload, Wire);
        if (!open.Ok || session is null)
            throw new InvalidOperationException("explicit v3 handshake failed");
        var switched = await Exchange(IpcMessage.Invoke, "ping", IpcVersion.Previous, session);
        CheckRefusal(switched);
        var ping = await Exchange(IpcMessage.Invoke, "ping", IpcVersion.Current, session);
        Require(ping.Ok && ping.Payload?.GetString() == "pong", "pinned v3 still works");
        Emit(new { rejectedMajor, first.SupportedVersions, switched.ErrorCode, pinnedMajor = IpcVersion.Current });
    }

    private static void Emit(object result) => Console.WriteLine(JsonSerializer.Serialize(result, Wire));
    private static string Hash(string body) => Convert.ToHexStringLower(SHA256.HashData(Encoding.UTF8.GetBytes(body)));
    private static void Require(bool condition, string description)
    {
        if (!condition)
            throw new InvalidOperationException(description);
    }
}
