using System;
using System.Diagnostics;
using System.IO;
using System.Reflection;
using System.Threading.Tasks;

class Program
{
    static int Main(string[] args)
    {
        string dir = Path.GetDirectoryName(Assembly.GetExecutingAssembly().Location);
        string root = Path.GetDirectoryName(dir);
        string node = Path.Combine(root, "runtime", "node.exe");
        string script = Path.Combine(root, "ai_bridge.mjs");
        if (!File.Exists(node) || !File.Exists(script))
        {
            Console.Error.WriteLine("AI bridge files are missing. Please extract the whole package again.");
            return 2;
        }
        bool login = args.Length > 0 && args[0] == "login";
        string mode = login ? "login status" : "app-server";
        var info = new ProcessStartInfo(node, "\"" + script + "\" " + mode);
        info.UseShellExecute = false;
        info.CreateNoWindow = true;
        info.WorkingDirectory = root;
        // web_session gives us pipes, so a child process does not inherit
        // stdout automatically. Relay stdin/stdout/stderr as raw bytes so
        // the Node bridge can speak JSON lines with the parent.
        info.RedirectStandardInput = true;
        info.RedirectStandardOutput = true;
        info.RedirectStandardError = true;
        Process child = Process.Start(info);
        if (child == null) return 2;
        var inputPump = Task.Run(() =>
        {
            try { Pump(Console.OpenStandardInput(), child.StandardInput.BaseStream); child.StandardInput.Close(); }
            catch { }
        });
        var outputPump = Task.Run(() => { try { Pump(child.StandardOutput.BaseStream, Console.OpenStandardOutput()); } catch { } });
        var errorPump = Task.Run(() => { try { Pump(child.StandardError.BaseStream, Console.OpenStandardError()); } catch { } });
        child.WaitForExit();
        Task.WaitAll(outputPump, errorPump);
        return child.ExitCode;
    }
    static void Pump(Stream input, Stream output)
    {
        var buffer = new byte[8192];
        int n;
        while ((n = input.Read(buffer, 0, buffer.Length)) > 0)
        {
            output.Write(buffer, 0, n);
            output.Flush();
        }
    }
}
