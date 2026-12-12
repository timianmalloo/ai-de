# Dot-source this file in the trusted, no-checkout Windows preflight job (timeout-minutes: 5).
# After approval, set AIDE_CONPTY_PREFLIGHT_APPROVAL to RUN_ID/RUN_ATTEMPT/JOB/APPROVAL_ID
# in that job only. These checks bind the handoff, not GitHub host or approver attestation.
function Invoke-ConPtyGuestPreflight {
    [CmdletBinding()]
    param(
        [switch]$HostedDisposableDesktop,
        [string]$SecurityApprovalId
    )

    if (-not $HostedDisposableDesktop -or $PSVersionTable.PSVersion -lt [version]'7.2' -or -not $IsWindows -or
        $env:GITHUB_ACTIONS -cne 'true' -or $env:RUNNER_ENVIRONMENT -cne 'github-hosted' -or
        $env:RUNNER_OS -cne 'Windows' -or $env:RUNNER_ARCH -cne 'X64' -or
        $env:GITHUB_RUN_ID -cnotmatch '^[1-9][0-9]*$' -or
        $env:GITHUB_RUN_ATTEMPT -cnotmatch '^[1-9][0-9]*$' -or
        $env:GITHUB_JOB -cnotmatch '^[A-Za-z_][A-Za-z0-9_-]*$') {
        throw 'CONPTY_GUEST_HOST_REQUIRED'
    }
    if ($SecurityApprovalId -cnotmatch '^[A-Za-z0-9][A-Za-z0-9._-]{0,95}$' -or
        $env:AIDE_CONPTY_PREFLIGHT_APPROVAL -cne "$env:GITHUB_RUN_ID/$env:GITHUB_RUN_ATTEMPT/$env:GITHUB_JOB/$SecurityApprovalId") {
        throw 'CONPTY_GUEST_SECURITY_APPROVAL_REQUIRED'
    }

    $ErrorActionPreference = 'Stop'
    if (-not ('AiDe.ConPtyQualification.GuestPreflight' -as [type])) {
        Add-Type -ErrorAction Stop -TypeDefinition @'
using System;
using System.Collections.Generic;
using System.Diagnostics;
using System.IO;
using System.Runtime.InteropServices;
using System.Security.AccessControl;
using System.Security.Cryptography;
using System.Security.Principal;
using System.Text;
using System.Threading;
using Microsoft.Win32.SafeHandles;

namespace AiDe.ConPtyQualification
{
    // Microsoft Learn (Win32): CreateProcessW, UpdateProcThreadAttribute, Job Objects,
    // WTSQuerySessionInformationW, LogonUserW, CreateRestrictedToken, Get/SetUserObjectSecurity,
    // Window Station / Desktop Security and Access Rights, NetUserAdd/GetInfo/Del.
    public sealed class GuestPreflight
    {
        const uint ReadControl = 0x20000, WriteDac = 0x40000, Dacl = 4;
        const uint StationRights = 0x0023; // enumerate desktops, read attributes, use global atoms
        const uint DesktopRights = 0x0087; // read/write objects, create windows/menus
        const uint WaitTimeout = 258, Denied = 5, UserNotFound = 2221;
        const uint ProbeProcessAccess = 0x0010; // PROCESS_VM_READ; tested by open/close only
        const uint SuspendedUnicodeExtendedNoWindow = 0x08080404;
        const int ReapMillis = 5000;
        static readonly byte[] KnownPayload = Encoding.ASCII.GetBytes("aide/conpty synthetic payload v1\n");
        static readonly SecurityIdentifier Admins = new SecurityIdentifier(WellKnownSidType.BuiltinAdministratorsSid, null);
        static readonly SecurityIdentifier SystemSid = new SecurityIdentifier(WellKnownSidType.LocalSystemSid, null);
        static readonly IntPtr Invalid = new IntPtr(-1);
        static int spent;

        readonly string account = "aideg" + Guid.NewGuid().ToString("N").Substring(0, 15);
        readonly List<DesktopAce> entries = new List<DesktopAce>();
        readonly Stopwatch elapsed = Stopwatch.StartNew();
        readonly Dictionary<string, object> receipt = new Dictionary<string, object>
        {
            ["event"] = "conpty_guest_preflight",
            ["result"] = "failed",
            ["active_console"] = null,
            ["guest_sid_matches_created"] = null,
            ["guest_non_admin"] = null,
            ["guest_session_matches"] = null,
            ["guest_only_traverse_privilege"] = null,
            ["known_payload_read"] = null,
            ["runner_marker_open"] = null,
            ["runner_process_open"] = null,
            ["guest_marker_denied"] = null,
            ["guest_process_denied"] = null,
            ["runner_recheck"] = null,
            ["guest_station_open"] = null,
            ["guest_desktop_open"] = null,
            ["guest_process_started"] = false,
            ["processes_reclaimed"] = null,
            ["exact_aces_absent"] = null,
            ["scratch_absent"] = null,
            ["account_absent"] = null
        };
        SecurityIdentifier runner, guest;
        SafeAccessTokenHandle token;
        IntPtr station, desktop;
        uint session;
        bool accountOwned, rootOwned, disposed;
        string root;
        SuspendedProcess sentinel;

        private GuestPreflight() { }

        public static Dictionary<string, object> Run(bool hostedDisposableDesktop, string approvalId)
        {
            string run = Environment.GetEnvironmentVariable("GITHUB_RUN_ID");
            string attempt = Environment.GetEnvironmentVariable("GITHUB_RUN_ATTEMPT");
            string job = Environment.GetEnvironmentVariable("GITHUB_JOB");
            if (!hostedDisposableDesktop || RuntimeInformation.ProcessArchitecture != Architecture.X64 ||
                Environment.OSVersion.Platform != PlatformID.Win32NT ||
                Environment.GetEnvironmentVariable("GITHUB_ACTIONS") != "true" ||
                Environment.GetEnvironmentVariable("RUNNER_ENVIRONMENT") != "github-hosted" ||
                Environment.GetEnvironmentVariable("RUNNER_OS") != "Windows" ||
                Environment.GetEnvironmentVariable("RUNNER_ARCH") != "X64" ||
                !ulong.TryParse(run, out ulong runId) || runId == 0 ||
                !uint.TryParse(attempt, out uint attemptId) || attemptId == 0 || string.IsNullOrEmpty(job))
                throw Failure("HOST_REQUIRED");
            if (string.IsNullOrEmpty(approvalId) ||
                Environment.GetEnvironmentVariable("AIDE_CONPTY_PREFLIGHT_APPROVAL") !=
                    run + "/" + attempt + "/" + job + "/" + approvalId)
                throw Failure("SECURITY_APPROVAL_REQUIRED");
            if (Interlocked.Exchange(ref spent, 1) != 0) throw Failure("PREFLIGHT_ALREADY_INVOKED");

            var lease = new GuestPreflight();
            lease.RunAndReclaim();
            return lease.receipt;
        }

        void RunAndReclaim()
        {
            bool succeeded = false;
            try { Prepare(); succeeded = true; }
            catch (GuestFailure error) { receipt["failure_code"] = error.Message; }
            catch (Exception) { receipt["failure_code"] = "CONPTY_GUEST_SYSTEM_FAILURE"; }
            try { Dispose(); }
            catch (GuestFailure error) { receipt["cleanup_code"] = error.Message; succeeded = false; }
            receipt["result"] = succeeded ? "passed" : "failed";
            receipt["elapsed_ms"] = elapsed.ElapsedMilliseconds;
        }

        void Prepare()
        {
            string temp = ExistingAbsolute(Environment.GetEnvironmentVariable("RUNNER_TEMP"), true);
            string workspace = ExistingAbsolute(Environment.GetEnvironmentVariable("GITHUB_WORKSPACE"), true);
            if (Under(temp, workspace) || Under(workspace, temp) ||
                string.Equals(workspace, temp, StringComparison.OrdinalIgnoreCase))
                throw Failure("NO_CHECKOUT_REQUIRED");
            using (var contents = Directory.EnumerateFileSystemEntries(workspace).GetEnumerator())
                if (contents.MoveNext()) throw Failure("NO_CHECKOUT_REQUIRED");
            string system = ExistingAbsolute(Environment.SystemDirectory, true);
            string windows = Path.GetDirectoryName(system);
            string systemImage = ExistingAbsolute(Path.Combine(system, "cmd.exe"), false);
            using (var identity = WindowsIdentity.GetCurrent())
            {
                if (!new WindowsPrincipal(identity).IsInRole(Admins)) throw Failure("RUNNER_NOT_ELEVATED");
                runner = identity.User;
                if (runner == null) throw Failure("RUNNER_IDENTITY");
            }
            if (!ProcessIdToSessionId((uint)Environment.ProcessId, out session)) throw Last("HOST_SESSION");
            AssertActiveDesktop();
            receipt["active_console"] = true;
            station = OpenWindowStationW("WinSta0", false, ReadControl | WriteDac);
            if (station == IntPtr.Zero) throw Last("WINDOW_STATION");
            desktop = OpenInputDesktop(0, false, ReadControl | WriteDac | DesktopRights);
            if (desktop == IntPtr.Zero) throw Last("INPUT_DESKTOP");
            if (ObjectName(desktop) != "Default") throw Failure("HOST_ACTIVE_DESKTOP");

            Provision();
            root = Path.Combine(temp, "aide-conpty-" + Guid.NewGuid().ToString("N"));
            CreateDirectory(root, false);
            rootOwned = true;
            string privateMarker = Path.Combine(root, "runner-private.synthetic");
            WriteNew(privateMarker, KnownPayload);
            string payload = Path.Combine(root, "payload");
            CreateDirectory(payload, true);
            string known = Path.Combine(payload, "guest-readable.synthetic");
            WriteNew(known, KnownPayload);
            AddDesktopAce(station, StationRights);
            AddDesktopAce(desktop, DesktopRights);
            Prove(known, privateMarker, systemImage, system, MakeEnvironment(windows, payload));
        }

        static string ExistingAbsolute(string supplied, bool directory)
        {
            if (string.IsNullOrEmpty(supplied) || supplied.Length < 3 || supplied[1] != ':' ||
                supplied[2] != '\\' || supplied.IndexOf(':', 2) >= 0 || supplied.Contains("/") ||
                !Path.IsPathFullyQualified(supplied))
                throw Failure("LOCAL_PATH_REQUIRED");
            string full = Path.TrimEndingDirectorySeparator(Path.GetFullPath(supplied));
            bool expected = directory;
            for (string path = full; path != null; path = Path.GetDirectoryName(path))
            {
                var attributes = File.GetAttributes(path);
                if ((attributes & FileAttributes.ReparsePoint) != 0 ||
                    ((attributes & FileAttributes.Directory) != 0) != expected)
                    throw Failure("PATH_OBJECT_TYPE");
                expected = true;
            }
            return full;
        }

        static bool Under(string path, string ancestor) =>
            path.StartsWith(ancestor.TrimEnd('\\') + "\\", StringComparison.OrdinalIgnoreCase);

        static void WriteNew(string path, byte[] data)
        {
            using (var file = new FileStream(path, FileMode.CreateNew, FileAccess.Write, FileShare.None))
                file.Write(data, 0, data.Length);
        }

        void CreateDirectory(string path, bool guestReadable)
        {
            var acl = new DirectorySecurity();
            acl.SetAccessRuleProtection(true, false);
            acl.SetOwner(runner);
            var children = InheritanceFlags.ContainerInherit | InheritanceFlags.ObjectInherit;
            foreach (var owner in new[] { runner, SystemSid })
                acl.AddAccessRule(new FileSystemAccessRule(owner, FileSystemRights.FullControl,
                    children, PropagationFlags.None, AccessControlType.Allow));
            if (guestReadable)
                acl.AddAccessRule(new FileSystemAccessRule(guest, FileSystemRights.ReadAndExecute,
                    InheritanceFlags.ObjectInherit, PropagationFlags.None, AccessControlType.Allow));
            var buffer = GCHandle.Alloc(acl.GetSecurityDescriptorBinaryForm(), GCHandleType.Pinned);
            try
            {
                var sa = new SecurityAttributes { Size = Marshal.SizeOf<SecurityAttributes>(), Value = buffer.AddrOfPinnedObject() };
                if (!CreateDirectoryW(path, ref sa)) throw Last("PRIVATE_DIRECTORY");
            }
            finally { buffer.Free(); }
        }

        void AssertActiveDesktop()
        {
            if (!Environment.UserInteractive || session == 0 || WTSGetActiveConsoleSessionId() != session ||
                ObjectName(GetProcessWindowStation()) != "WinSta0" ||
                ObjectName(GetThreadDesktop(GetCurrentThreadId())) != "Default")
                throw Failure("HOST_SESSION_NOT_ACTIVE");
            if (!WTSQuerySessionInformationW(IntPtr.Zero, session, 8, out IntPtr state, out uint bytes))
                throw Last("HOST_WTS_STATE");
            try
            {
                if (state == IntPtr.Zero || bytes != sizeof(int) || Marshal.ReadInt32(state) != 0)
                    throw Failure("HOST_WTS_NOT_ACTIVE");
            }
            finally { WTSFreeMemory(state); }
            IntPtr active = OpenInputDesktop(0, false, 1);
            if (active == IntPtr.Zero) throw Last("INPUT_DESKTOP");
            try { if (ObjectName(active) != "Default") throw Failure("HOST_ACTIVE_DESKTOP"); }
            finally { if (!CloseDesktop(active)) throw Last("INPUT_DESKTOP_CLOSE"); }
        }

        static string ObjectName(IntPtr handle)
        {
            var name = new StringBuilder(256);
            if (handle == IntPtr.Zero || !GetUserObjectInformationW(handle, 2, name, 512, out _))
                throw Last("USER_OBJECT_NAME");
            return name.ToString();
        }

        void Provision()
        {
            const int chars = 40;
            IntPtr password = Marshal.AllocHGlobal((chars + 1) * sizeof(char));
            var random = new byte[chars - 4];
            try
            {
                RandomNumberGenerator.Fill(random);
                for (int i = 0; i < chars; i++)
                    Marshal.WriteInt16(password, i * sizeof(char),
                        (short)(i < 4 ? "Aa9!"[i] : "0123456789abcdef"[random[i - 4] & 15]));
                Marshal.WriteInt16(password, chars * sizeof(char), 0);
                var info = new UserInfo1 { Name = account, Password = password, Privilege = 1, Flags = 0x00100201 };
                uint added = NetUserAdd(null, 1, ref info, out _);
                if (added != 0) throw Failure("ACCOUNT_ADD", added);
                accountOwned = true;
                guest = ReadAccount();
                if (guest == null || guest.Equals(runner) || guest.Equals(SystemSid)) throw Failure("ACCOUNT_SID");
                if (!LogonUserW(account, ".", password, 2, 0, out var original)) throw Last("GUEST_LOGON");
                using (original)
                {
                    if (!CreateRestrictedToken(original, 1, 0, IntPtr.Zero, 0, IntPtr.Zero, 0, IntPtr.Zero, out token))
                        throw Last("RESTRICTED_TOKEN");
                }
            }
            finally
            {
                for (int i = 0; i <= chars; i++) Marshal.WriteInt16(password, i * sizeof(char), 0);
                Marshal.FreeHGlobal(password);
                CryptographicOperations.ZeroMemory(random);
            }
            AssertToken(token);
        }

        SecurityIdentifier ReadAccount()
        {
            uint result = NetUserGetInfo(null, account, 23, out IntPtr info);
            if (result == UserNotFound) return null;
            if (result != 0) throw Failure("ACCOUNT_READ", result);
            try
            {
                var user = Marshal.PtrToStructure<UserInfo23>(info);
                if (!string.Equals(Marshal.PtrToStringUni(user.Name), account, StringComparison.OrdinalIgnoreCase))
                    throw Failure("ACCOUNT_NAME");
                return new SecurityIdentifier(user.Sid);
            }
            finally { if (NetApiBufferFree(info) != 0) throw Failure("ACCOUNT_BUFFER_FREE"); }
        }

        void AssertToken(SafeAccessTokenHandle subject)
        {
            ReadToken(subject, 1, p =>
            {
                if (!guest.Equals(new SecurityIdentifier(Marshal.ReadIntPtr(p)))) throw Failure("TOKEN_SID");
            });
            receipt["guest_sid_matches_created"] = true;
            ReadToken(subject, 2, p =>
            {
                int count = Marshal.ReadInt32(p);
                for (int i = 0; i < count; i++)
                    if (Admins.Equals(new SecurityIdentifier(Marshal.ReadIntPtr(p, IntPtr.Size + i * (2 * IntPtr.Size)))))
                        throw Failure("TOKEN_ADMIN");
            });
            ReadToken(subject, 20, p => { if (Marshal.ReadInt32(p) != 0) throw Failure("TOKEN_ELEVATED"); });
            receipt["guest_non_admin"] = true;
            ReadToken(subject, 8, p => { if (Marshal.ReadInt32(p) != 1) throw Failure("TOKEN_NOT_PRIMARY"); });
            ReadToken(subject, 12, p => { if ((uint)Marshal.ReadInt32(p) != session) throw Failure("TOKEN_SESSION"); });
            receipt["guest_session_matches"] = true;
            if (!LookupPrivilegeValueW(null, "SeChangeNotifyPrivilege", out var traverse)) throw Last("TOKEN_PRIVILEGE_LOOKUP");
            ReadToken(subject, 3, p =>
            {
                if (Marshal.ReadInt32(p) != 1 || Marshal.ReadInt32(p, 4) != traverse.Low ||
                    Marshal.ReadInt32(p, 8) != traverse.High || (Marshal.ReadInt32(p, 12) & 2) == 0)
                    throw Failure("TOKEN_PRIVILEGES");
            });
            receipt["guest_only_traverse_privilege"] = true;
        }

        static void ReadToken(SafeAccessTokenHandle subject, int kind, Action<IntPtr> read)
        {
            if (GetTokenInformation(subject, kind, IntPtr.Zero, 0, out int size) ||
                Marshal.GetLastWin32Error() != 122 || size <= 0) throw Last("TOKEN_INFORMATION_SIZE");
            IntPtr buffer = Marshal.AllocHGlobal(size);
            try
            {
                if (!GetTokenInformation(subject, kind, buffer, size, out _)) throw Last("TOKEN_INFORMATION");
                read(buffer);
            }
            finally { Marshal.FreeHGlobal(buffer); }
        }

        void Prove(string known, string privateMarker, string image, string system, string environment)
        {
            // Only the runner sentinel is created; it is never resumed.
            sentinel = new SuspendedProcess();
            sentinel.Create(image, system, environment);
            sentinel.AssertOwner(runner, session, image);
            ProbeMarker(privateMarker, false);
            receipt["runner_marker_open"] = true;
            ProbeProcess(sentinel.Id, false);
            receipt["runner_process_open"] = true;
            WindowsIdentity.RunImpersonated(token, () =>
            {
                if (!CryptographicOperations.FixedTimeEquals(File.ReadAllBytes(known), KnownPayload))
                    throw Failure("GUEST_PAYLOAD_PROOF");
                receipt["known_payload_read"] = true;
                ProbeMarker(privateMarker, true);
                receipt["guest_marker_denied"] = true;
                ProbeProcess(sentinel.Id, true);
                receipt["guest_process_denied"] = true;
                IntPtr guestStation = OpenWindowStationW("WinSta0", false, StationRights);
                if (guestStation == IntPtr.Zero) throw Last("GUEST_STATION_OPEN");
                if (!CloseWindowStation(guestStation)) throw Last("GUEST_STATION_CLOSE");
                receipt["guest_station_open"] = true;
                IntPtr guestDesktop = OpenDesktopW("Default", 0, false, DesktopRights);
                if (guestDesktop == IntPtr.Zero) throw Last("GUEST_DESKTOP_OPEN");
                if (!CloseDesktop(guestDesktop)) throw Last("GUEST_DESKTOP_CLOSE");
                receipt["guest_desktop_open"] = true;
            });
            sentinel.AssertOwner(runner, session, image);
            ProbeMarker(privateMarker, false);
            ProbeProcess(sentinel.Id, false);
            receipt["runner_recheck"] = true;
            AssertActiveDesktop();
        }

        static void ProbeMarker(string marker, bool deny)
        {
            IntPtr file = CreateFileW(marker, 0x80000000, 1, IntPtr.Zero, 3, 0x80, IntPtr.Zero);
            uint fileError = file == Invalid ? (uint)Marshal.GetLastWin32Error() : 0;
            if (file != Invalid) Close(ref file);
            if (fileError != (deny ? Denied : 0)) throw Failure("PRIVATE_MARKER_PROOF", fileError);
        }

        static void ProbeProcess(uint pid, bool deny)
        {
            IntPtr process = OpenProcess(ProbeProcessAccess, false, pid);
            uint processError = process == IntPtr.Zero ? (uint)Marshal.GetLastWin32Error() : 0;
            Close(ref process);
            if (processError != (deny ? Denied : 0)) throw Failure("PRIVATE_PROCESS_PROOF", processError);
        }

        static string MakeEnvironment(string windows, string profile)
        {
            string system = Path.Combine(windows, "System32");
            return "APPDATA=" + profile + "\0ComSpec=" + Path.Combine(system, "cmd.exe") +
                "\0LOCALAPPDATA=" + profile + "\0PATH=" + system + "\0SystemRoot=" + windows +
                "\0TEMP=" + profile + "\0TMP=" + profile + "\0USERPROFILE=" + profile +
                "\0WINDIR=" + windows + "\0\0";
        }

        RawSecurityDescriptor ReadDacl(IntPtr handle)
        {
            uint what = Dacl;
            if (GetUserObjectSecurity(handle, ref what, null, 0, out uint size) ||
                Marshal.GetLastWin32Error() != 122 || size == 0 || size > 65536) throw Last("DESKTOP_DACL_SIZE");
            var buffer = new byte[size];
            if (!GetUserObjectSecurity(handle, ref what, buffer, size, out _)) throw Last("DESKTOP_DACL_READ");
            var descriptor = new RawSecurityDescriptor(buffer, 0);
            if (descriptor.DiscretionaryAcl == null) throw Failure("DESKTOP_NULL_DACL");
            return descriptor;
        }

        static void WriteDacl(IntPtr handle, RawSecurityDescriptor descriptor)
        {
            var buffer = new byte[descriptor.BinaryLength];
            descriptor.GetBinaryForm(buffer, 0);
            uint what = Dacl;
            if (!SetUserObjectSecurity(handle, ref what, buffer)) throw Last("DESKTOP_DACL_WRITE");
        }

        void AddDesktopAce(IntPtr handle, uint rights)
        {
            var entry = new DesktopAce { Handle = handle, Rights = (int)rights };
            var descriptor = ReadDacl(handle);
            if (FindAce(descriptor.DiscretionaryAcl, entry) != -1) throw Failure("DESKTOP_ACE_ALREADY_EXISTS");
            int insert = descriptor.DiscretionaryAcl.Count;
            for (int i = 0; i < insert; i++)
                if ((descriptor.DiscretionaryAcl[i].AceFlags & AceFlags.Inherited) != 0) insert = i;
            descriptor.DiscretionaryAcl.InsertAce(insert,
                new CommonAce(AceFlags.None, AceQualifier.AccessAllowed, entry.Rights, guest, false, null));
            entries.Add(entry);
            WriteDacl(handle, descriptor);
            if (FindAce(ReadDacl(handle).DiscretionaryAcl, entry) < 0) throw Failure("DESKTOP_ACE_NOT_APPLIED");
        }

        int FindAce(RawAcl acl, DesktopAce entry)
        {
            int index = -1;
            for (int i = 0; i < acl.Count; i++)
            {
                if (!(acl[i] is KnownAce known) || !guest.Equals(known.SecurityIdentifier)) continue;
                if (index >= 0 || !(known is CommonAce common) || common.IsCallback ||
                    common.AceQualifier != AceQualifier.AccessAllowed || common.AceFlags != AceFlags.None ||
                    common.AccessMask != entry.Rights || common.OpaqueLength != 0)
                    throw Failure("DESKTOP_ACE_UNEXPECTED");
                index = i;
            }
            return index;
        }

        void Dispose()
        {
            if (disposed) return;
            disposed = true;
            var incomplete = new List<string>();
            bool Reclaim(string stage, Action action)
            {
                try { action(); return true; }
                catch (Exception) { incomplete.Add(stage); return false; }
            }
            if (sentinel != null) receipt["processes_reclaimed"] = Reclaim("synthetic_runner", sentinel.Dispose);
            bool acesRemoved = true;
            for (int i = entries.Count - 1; i >= 0; i--)
            {
                var entry = entries[i];
                acesRemoved &= Reclaim("desktop_ace", () =>
                {
                    var descriptor = ReadDacl(entry.Handle);
                    int index = FindAce(descriptor.DiscretionaryAcl, entry);
                    if (index >= 0)
                    {
                        descriptor.DiscretionaryAcl.RemoveAce(index);
                        WriteDacl(entry.Handle, descriptor);
                    }
                    if (FindAce(ReadDacl(entry.Handle).DiscretionaryAcl, entry) != -1)
                        throw Failure("DESKTOP_ACE_REMAINS");
                });
            }
            if (entries.Count != 0) receipt["exact_aces_absent"] = acesRemoved;
            Reclaim("desktop_handle", () => { if (desktop != IntPtr.Zero && !CloseDesktop(desktop)) throw Last("INPUT_DESKTOP_CLOSE"); });
            Reclaim("station_handle", () => { if (station != IntPtr.Zero && !CloseWindowStation(station)) throw Last("WINDOW_STATION_CLOSE"); });
            Reclaim("token", () => token?.Dispose());
            Reclaim("scratch", () => { if (rootOwned) Directory.Delete(root, true); });
            if (rootOwned) receipt["scratch_absent"] = Reclaim("scratch_readback", () =>
            {
                try { File.GetAttributes(root); }
                catch (FileNotFoundException) { return; }
                catch (DirectoryNotFoundException) { return; }
                throw Failure("SCRATCH_REMAINS");
            });
            if (accountOwned)
            {
                Reclaim("account_delete", () =>
                {
                    var actual = ReadAccount();
                    if (actual == null) return;
                    if (guest != null && !guest.Equals(actual)) throw Failure("ACCOUNT_REPLACED");
                    uint result = NetUserDel(null, account);
                    if (result != 0 && result != UserNotFound) throw Failure("ACCOUNT_DELETE", result);
                });
                receipt["account_absent"] = Reclaim("account_readback", () =>
                {
                    if (ReadAccount() != null) throw Failure("ACCOUNT_REMAINS");
                });
            }
            if (incomplete.Count != 0) throw Failure("CLEANUP:" + string.Join(",", incomplete));
        }

        sealed class SuspendedProcess : IDisposable
        {
            IntPtr process, thread, job;
            public uint Id { get; private set; }

            public void Create(string image, string cwd, string env)
            {
                job = CreateJobObjectW(IntPtr.Zero, null);
                if (job == IntPtr.Zero) throw Last("JOB_CREATE");
                var limits = new ExtendedLimits();
                limits.Basic.Flags = 0x2008; // ACTIVE_PROCESS and KILL_ON_JOB_CLOSE; no breakaway.
                limits.Basic.ActiveProcesses = 1;
                if (!SetInformationJobObject(job, 9, ref limits, Marshal.SizeOf<ExtendedLimits>())) throw Last("JOB_LIMIT");
                IntPtr size = IntPtr.Zero;
                if (InitializeProcThreadAttributeList(IntPtr.Zero, 1, 0, ref size) ||
                    Marshal.GetLastWin32Error() != 122 || size == IntPtr.Zero) throw Last("STARTUP_ATTRIBUTE_SIZE");
                IntPtr attributes = Marshal.AllocHGlobal(size);
                IntPtr jobValue = IntPtr.Zero, environment = IntPtr.Zero;
                bool initialized = false;
                try
                {
                    jobValue = Marshal.AllocHGlobal(IntPtr.Size);
                    environment = Marshal.StringToHGlobalUni(env);
                    if (!InitializeProcThreadAttributeList(attributes, 1, 0, ref size)) throw Last("STARTUP_ATTRIBUTE");
                    initialized = true;
                    Marshal.WriteIntPtr(jobValue, job);
                    if (!UpdateProcThreadAttribute(attributes, 0, new IntPtr(0x0002000d), jobValue,
                        new IntPtr(IntPtr.Size), IntPtr.Zero, IntPtr.Zero)) throw Last("STARTUP_JOB");
                    var startup = new StartupEx { Attributes = attributes };
                    startup.Info.Size = Marshal.SizeOf<StartupEx>();
                    // Empty runner-handle allowlist: inheritance false and no std-handle fields.
                    if (!CreateProcessW(image, IntPtr.Zero, IntPtr.Zero, IntPtr.Zero, false,
                        SuspendedUnicodeExtendedNoWindow, environment, cwd, ref startup, out var pi))
                        throw Last("SENTINEL_CREATE");
                    process = pi.Process;
                    thread = pi.Thread;
                    Id = pi.ProcessId;
                    if (!IsProcessInJob(process, job, out bool member) || !member) throw Last("JOB_MEMBERSHIP");
                }
                finally
                {
                    if (initialized) DeleteProcThreadAttributeList(attributes);
                    Marshal.FreeHGlobal(environment);
                    Marshal.FreeHGlobal(jobValue);
                    Marshal.FreeHGlobal(attributes);
                }
            }

            public SafeAccessTokenHandle OpenToken()
            {
                if (process == IntPtr.Zero || !OpenProcessToken(process, 8, out var result)) throw Last("PROCESS_TOKEN");
                return result;
            }

            public void AssertOwner(SecurityIdentifier sid, uint session, string image)
            {
                if (Wait(0) || !ProcessIdToSessionId(Id, out uint actual) || actual != session)
                    throw Failure("SYNTHETIC_SESSION");
                var path = new StringBuilder(32768);
                uint length = (uint)path.Capacity;
                if (!QueryFullProcessImageNameW(process, 0, path, ref length)) throw Last("SYNTHETIC_IMAGE_QUERY");
                if (!string.Equals(path.ToString(), image, StringComparison.OrdinalIgnoreCase))
                    throw Failure("SYNTHETIC_IMAGE");
                using (var actualToken = OpenToken())
                    ReadToken(actualToken, 1, p =>
                    {
                        if (!sid.Equals(new SecurityIdentifier(Marshal.ReadIntPtr(p)))) throw Failure("SYNTHETIC_OWNER");
                    });
            }

            bool Wait(uint milliseconds)
            {
                uint state = WaitForSingleObject(process, milliseconds);
                if (state == 0) return true;
                if (state == WaitTimeout) return false;
                throw Last("PROCESS_WAIT");
            }

            uint Active()
            {
                if (!QueryInformationJobObject(job, 1, out Accounting info, Marshal.SizeOf<Accounting>(), IntPtr.Zero))
                    throw Last("JOB_ACCOUNTING");
                return info.ActiveProcesses;
            }

            public void Dispose()
            {
                GuestFailure jobFailure = null;
                try
                {
                    try
                    {
                        if (job != IntPtr.Zero && Active() != 0 && !TerminateJobObject(job, 1))
                            throw Last("JOB_TERMINATE");
                    }
                    catch (GuestFailure error) { jobFailure = error; }
                    if (process != IntPtr.Zero && !Wait(ReapMillis))
                    {
                        // Reap even an unexpectedly unassigned process by its exact retained handle.
                        if (!TerminateProcess(process, 1) && !Wait(0)) throw Last("PROCESS_TERMINATE");
                        if (!Wait(ReapMillis)) throw Failure("PROCESS_NOT_REAPED");
                    }
                    if (job != IntPtr.Zero && Active() != 0) throw Failure("JOB_NOT_EMPTY");
                    if (jobFailure != null) throw jobFailure;
                }
                finally
                {
                    try { Close(ref job); }
                    finally { try { Close(ref thread); } finally { Close(ref process); } }
                }
            }
        }

        sealed class GuestFailure : Exception { public GuestFailure(string message) : base(message) { } }
        static GuestFailure Failure(string code, uint error = 0) =>
            new GuestFailure("CONPTY_GUEST_" + code + (error == 0 ? "" : ":" + error));
        static GuestFailure Last(string code) => Failure(code, (uint)Marshal.GetLastWin32Error());
        static void Close(ref IntPtr handle)
        {
            if (handle == IntPtr.Zero) return;
            var value = handle;
            handle = IntPtr.Zero;
            if (!CloseHandle(value)) throw Last("HANDLE_CLOSE");
        }

        struct DesktopAce { public IntPtr Handle; public int Rights; }
        [StructLayout(LayoutKind.Sequential)] struct Luid { public int Low, High; }
        [StructLayout(LayoutKind.Sequential)] struct SecurityAttributes { public int Size; public IntPtr Value; public int Inherit; }
        [StructLayout(LayoutKind.Sequential, CharSet = CharSet.Unicode)] struct UserInfo1
        { public string Name; public IntPtr Password; public uint PasswordAge, Privilege; public string Home, Comment; public uint Flags; public string Script; }
        [StructLayout(LayoutKind.Sequential)] struct UserInfo23
        { public IntPtr Name, FullName, Comment; public uint Flags; public IntPtr Sid; }
        [StructLayout(LayoutKind.Sequential, CharSet = CharSet.Unicode)] struct Startup
        {
            public int Size;
            public string Reserved, Desktop, Title;
            public uint X, Y, XSize, YSize, XCountChars, YCountChars, FillAttribute, Flags;
            public ushort ShowWindow, ReservedSize;
            public IntPtr ReservedBytes, Input, Output, Error;
        }
        [StructLayout(LayoutKind.Sequential)] struct StartupEx { public Startup Info; public IntPtr Attributes; }
        [StructLayout(LayoutKind.Sequential)] struct ProcessInfo { public IntPtr Process, Thread; public uint ProcessId, ThreadId; }
        [StructLayout(LayoutKind.Sequential)] struct BasicLimits
        {
            public long ProcessTime, JobTime;
            public uint Flags;
            public UIntPtr MinWorkingSet, MaxWorkingSet;
            public uint ActiveProcesses;
            public UIntPtr Affinity;
            public uint Priority, SchedulingClass;
        }
        [StructLayout(LayoutKind.Sequential)] struct IoCounters { public ulong Read, Write, Other, ReadBytes, WriteBytes, OtherBytes; }
        [StructLayout(LayoutKind.Sequential)] struct ExtendedLimits
        {
            public BasicLimits Basic;
            public IoCounters Io;
            public UIntPtr ProcessMemory, JobMemory, PeakProcessMemory, PeakJobMemory;
        }
        [StructLayout(LayoutKind.Sequential)] struct Accounting
        { public long UserTime, KernelTime, PeriodUserTime, PeriodKernelTime; public uint PageFaults, TotalProcesses, ActiveProcesses, TerminatedProcesses; }

        [DllImport("netapi32.dll", ExactSpelling = true, CharSet = CharSet.Unicode)] static extern uint NetUserAdd(string server, uint level, ref UserInfo1 info, out uint parameter);
        [DllImport("netapi32.dll", ExactSpelling = true, CharSet = CharSet.Unicode)] static extern uint NetUserGetInfo(string server, string user, uint level, out IntPtr info);
        [DllImport("netapi32.dll", ExactSpelling = true, CharSet = CharSet.Unicode)] static extern uint NetUserDel(string server, string user);
        [DllImport("netapi32.dll")] static extern uint NetApiBufferFree(IntPtr buffer);
        [DllImport("advapi32.dll", ExactSpelling = true, CharSet = CharSet.Unicode, SetLastError = true)] static extern bool LogonUserW(string user, string domain, IntPtr password, int type, int provider, out SafeAccessTokenHandle token);
        [DllImport("advapi32.dll", SetLastError = true)] static extern bool CreateRestrictedToken(SafeAccessTokenHandle token, uint flags, uint disableCount, IntPtr disable, uint deleteCount, IntPtr delete, uint restrictCount, IntPtr restrict, out SafeAccessTokenHandle result);
        [DllImport("advapi32.dll", SetLastError = true)] static extern bool GetTokenInformation(SafeAccessTokenHandle token, int kind, IntPtr buffer, int bytes, out int needed);
        [DllImport("advapi32.dll", ExactSpelling = true, CharSet = CharSet.Unicode, SetLastError = true)] static extern bool LookupPrivilegeValueW(string system, string name, out Luid luid);
        [DllImport("advapi32.dll", SetLastError = true)] static extern bool OpenProcessToken(IntPtr process, uint access, out SafeAccessTokenHandle token);
        [DllImport("kernel32.dll", ExactSpelling = true, CharSet = CharSet.Unicode, SetLastError = true)] static extern bool CreateProcessW(string app, IntPtr cmd, IntPtr processAttributes, IntPtr threadAttributes, bool inherit, uint flags, IntPtr env, string cwd, ref StartupEx startup, out ProcessInfo process);
        [DllImport("kernel32.dll", ExactSpelling = true, CharSet = CharSet.Unicode, SetLastError = true)] static extern bool CreateDirectoryW(string path, ref SecurityAttributes security);
        [DllImport("kernel32.dll", ExactSpelling = true, CharSet = CharSet.Unicode, SetLastError = true)] static extern IntPtr CreateFileW(string path, uint access, uint share, IntPtr attributes, uint disposition, uint flags, IntPtr template);
        [DllImport("kernel32.dll", SetLastError = true)] static extern IntPtr OpenProcess(uint access, bool inherit, uint pid);
        [DllImport("kernel32.dll", SetLastError = true)] static extern bool CloseHandle(IntPtr handle);
        [DllImport("kernel32.dll", SetLastError = true)] static extern bool ProcessIdToSessionId(uint pid, out uint session);
        [DllImport("kernel32.dll")] static extern uint WTSGetActiveConsoleSessionId();
        [DllImport("wtsapi32.dll", ExactSpelling = true, SetLastError = true)] static extern bool WTSQuerySessionInformationW(IntPtr server, uint session, int kind, out IntPtr result, out uint bytes);
        [DllImport("wtsapi32.dll")] static extern void WTSFreeMemory(IntPtr handle);
        [DllImport("kernel32.dll")] static extern uint GetCurrentThreadId();
        [DllImport("kernel32.dll", SetLastError = true)] static extern bool InitializeProcThreadAttributeList(IntPtr list, int count, int flags, ref IntPtr size);
        [DllImport("kernel32.dll", SetLastError = true)] static extern bool UpdateProcThreadAttribute(IntPtr list, uint flags, IntPtr attribute, IntPtr value, IntPtr size, IntPtr previous, IntPtr returned);
        [DllImport("kernel32.dll")] static extern void DeleteProcThreadAttributeList(IntPtr list);
        [DllImport("kernel32.dll", ExactSpelling = true, CharSet = CharSet.Unicode, SetLastError = true)] static extern IntPtr CreateJobObjectW(IntPtr attributes, string name);
        [DllImport("kernel32.dll", SetLastError = true)] static extern bool SetInformationJobObject(IntPtr job, int infoClass, ref ExtendedLimits info, int size);
        [DllImport("kernel32.dll", SetLastError = true)] static extern bool QueryInformationJobObject(IntPtr job, int infoClass, out Accounting info, int size, IntPtr resultSize);
        [DllImport("kernel32.dll", SetLastError = true)] static extern bool IsProcessInJob(IntPtr process, IntPtr job, out bool result);
        [DllImport("kernel32.dll", SetLastError = true)] static extern bool TerminateJobObject(IntPtr job, uint exitCode);
        [DllImport("kernel32.dll", SetLastError = true)] static extern bool TerminateProcess(IntPtr process, uint exitCode);
        [DllImport("kernel32.dll", SetLastError = true)] static extern uint WaitForSingleObject(IntPtr handle, uint millis);
        [DllImport("kernel32.dll", ExactSpelling = true, CharSet = CharSet.Unicode, SetLastError = true)] static extern bool QueryFullProcessImageNameW(IntPtr process, uint flags, StringBuilder name, ref uint chars);
        [DllImport("user32.dll", ExactSpelling = true, CharSet = CharSet.Unicode, SetLastError = true)] static extern IntPtr OpenWindowStationW(string name, bool inherit, uint access);
        [DllImport("user32.dll", SetLastError = true)] static extern bool CloseWindowStation(IntPtr station);
        [DllImport("user32.dll", SetLastError = true)] static extern IntPtr OpenInputDesktop(uint flags, bool inherit, uint access);
        [DllImport("user32.dll", ExactSpelling = true, CharSet = CharSet.Unicode, SetLastError = true)] static extern IntPtr OpenDesktopW(string name, uint flags, bool inherit, uint access);
        [DllImport("user32.dll", SetLastError = true)] static extern bool CloseDesktop(IntPtr desktop);
        [DllImport("user32.dll", SetLastError = true)] static extern IntPtr GetProcessWindowStation();
        [DllImport("user32.dll", SetLastError = true)] static extern IntPtr GetThreadDesktop(uint thread);
        [DllImport("user32.dll", ExactSpelling = true, CharSet = CharSet.Unicode, SetLastError = true)] static extern bool GetUserObjectInformationW(IntPtr handle, int index, StringBuilder name, int bytes, out int required);
        [DllImport("user32.dll", SetLastError = true)] static extern bool GetUserObjectSecurity(IntPtr handle, ref uint info, [Out] byte[] descriptor, uint bytes, out uint required);
        [DllImport("user32.dll", SetLastError = true)] static extern bool SetUserObjectSecurity(IntPtr handle, ref uint info, byte[] descriptor);
    }
}
'@
    }

    $receipt = [AiDe.ConPtyQualification.GuestPreflight]::Run($HostedDisposableDesktop.IsPresent, $SecurityApprovalId)
    Write-Output ($receipt | ConvertTo-Json -Compress)
    if ($receipt['result'] -cne 'passed') { throw 'CONPTY_GUEST_PREFLIGHT_FAILED' }
}

function Invoke-ConPtyGuest {
    [CmdletBinding()]
    param(
        [switch]$HostedDisposableDesktop,
        [string]$ExePath,
        [string]$ExpectedSha256,
        [scriptblock]$Oracle
    )

    # CreateProcessAsUserW documents full access to the named interactive station/desktop.
    # Preflight only tests narrow opens; it cannot approve or establish that launch contract.
    throw 'CONPTY_GUEST_PRODUCTION_PENDING_SECURITY_APPROVAL'
}
