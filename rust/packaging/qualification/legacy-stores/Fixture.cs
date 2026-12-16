using AiDe.Core.Facts;
using AiDe.Core.Ipc;
using AiDe.Core.Store;
using Microsoft.Data.Sqlite;
using System.Text.Json;
#if SCHEMA2
using AiDe.Core.Store.Records;
#endif

// The fixture only takes database names in the runner's freshly allocated directory.
const string notebook = "w5-notebook";
const string session = "w5-session";
const string pending = "w5-pending";
#if SCHEMA2
const string observed = "w5-observed";
const string second = "second synthetic revision\n\nUnicode: λ";
#else
const string first = "first synthetic revision\n\nUnicode: café";
#endif

if (args.Length != 3 || Path.GetFileName(args[1]) != args[1])
    throw new ArgumentException("Expected operation, database leaf, synthetic workspace.");

var path = args[1];
var workspace = IpcPipeName.ForWorkspace(args[2]);
var json = new JsonSerializerOptions(JsonSerializerDefaults.Web);
json.Converters.Add(new System.Text.Json.Serialization.JsonStringEnumConverter());
Check(typeof(WorkspaceStore).Assembly.Location == Path.Combine(AppContext.BaseDirectory, "AiDe.Core.dll"),
    "loaded pinned core assembly");
object result;

switch (args[0])
{
#if SCHEMA2
    case "migrate":
        using (var store = WorkspaceStore.Open(path))
        {
            Check(store.Report.MigratedFromVersion == 1 && store.Report.FileVersion == 2, "original migration");
            using var writer = store.BeginWrite();
            var saved = writer.SaveNotebookRevision(notebook, second, parentRevisionNo: 1);
            Check(saved.RevisionNo == 2, "original revision number");
            writer.RecordDispatchAttempt(observed, workspace, store.CoreEpoch, notebook, 2, session, 1);
            writer.RecordDispatchOutcome(observed, DispatchState.DeliveryUnknown, null);
            writer.RecordDispatchOutcome(observed, DispatchState.PtyWriteAccepted, null);
            writer.Commit();
        }
        result = new { schema = 2, migratedFrom = 1, workspace, notebook, revision = 2 };
        break;
#else
    case "seed":
        Check(!File.Exists(path), "new database");
        using (var store = WorkspaceStore.Open(path))
        {
            using var writer = store.BeginWrite();
            writer.UpsertSession(session, 1, SessionProcessingClass.LocalOnly, "W5 synthetic");
            writer.SavePromptRevision(notebook, 1, first);
            writer.RecordDispatchAttempt(pending, workspace, store.CoreEpoch, notebook, 1, session, 1);
            writer.Commit();
        }
        result = new { schema = 1, workspace, notebook, revision = 1 };
        break;
#endif
    case "read":
        Check(File.Exists(path), "closed reader copy exists");
        // WorkspaceStore.Open bumps the original core epoch. Run it only on a separate copy.
        using (var store = WorkspaceStore.Open(path))
        using (var reader = store.BeginRead())
        {
            var receipt = reader.ReadDispatchReceipt(pending) ?? throw new InvalidOperationException("missing pending attempt");
            Check(receipt.State == DispatchState.Pending && receipt.SessionId == session &&
                receipt.SessionGeneration == 1 && receipt.ErrorCode is null, "original pending receipt");
            var pendingKeys = reader.PendingDispatchKeys();
            Check(pendingKeys.SequenceEqual([pending]), "original pending keys");
#if SCHEMA2
            Check(store.Report.FileVersion == 2 && store.Report.MigratedFromVersion is null, "native schema 2 read");
            var dimension = reader.ReadNotebook(notebook) ?? throw new InvalidOperationException("missing notebook");
            Check(dimension.Legacy && dimension.OwnerJourneyId is null, "legacy owner unknown");
            var latest = reader.ReadLatestNotebookRevision(notebook) ?? throw new InvalidOperationException("missing head");
            var revisions = Enumerable.Range(1, latest.RevisionNo).Select(rev =>
                reader.ReadNotebookRevision(notebook, rev) ?? throw new InvalidOperationException("revision gap")).ToArray();
            var attempts = reader.ReadAttemptsForNotebook(notebook);
            var outcomes = reader.ReadOutcomes(observed);
            var observedReceipt = reader.ReadDispatchReceipt(observed);
            result = new { schema = store.Report.FileVersion, workspace, notebook, pendingKeys, dimension,
                latest, revisions, attempts, outcomes, observedState = observedReceipt?.State.ToString() };
#else
            // The pinned schema-1 StoreReader exposes the receipt but no notebook revision reader.
            using var db = new SqliteConnection(new SqliteConnectionStringBuilder
                { DataSource = path, Mode = SqliteOpenMode.ReadOnly, Pooling = false }.ToString());
            db.Open();
            using var cmd = db.CreateCommand();
            cmd.CommandText = """
                SELECT r.draft_id, r.revision_no, r.body, a.workspace_id, r.ingress_seq, a.ingress_seq
                FROM prompt_revision_fact r JOIN dispatch_attempt_fact a
                ON r.draft_id = a.draft_id AND r.revision_no = a.revision_no
                WHERE a.dispatch_key = $key
                """;
            cmd.Parameters.AddWithValue("$key", pending);
            using var rows = cmd.ExecuteReader();
            Check(rows.Read(), "schema-1 revision and scope");
            Check(rows.GetString(0) == notebook && rows.GetInt32(1) == 1 && rows.GetString(2) == first &&
                rows.GetString(3) == workspace && rows.GetInt64(4) < rows.GetInt64(5), "schema-1 row values and order");
            Check(!rows.Read(), "one schema-1 revision row");
            rows.Close();
            cmd.CommandText = "SELECT max(version) FROM schema_version";
            Check(cmd.ExecuteScalar() is 1L, "schema 1");
            result = new { schema = 1, workspace, notebook, pendingKeys, revision = 1 };
#endif
        }
        break;
    default:
        throw new ArgumentException("Unknown fixture operation.");
}

Console.WriteLine(JsonSerializer.Serialize(result, json));

static void Check(bool condition, string name)
{
    if (!condition)
        throw new InvalidOperationException("W5_CHECK " + name);
}
