# HIGH OFFICE — LAN 2-player server.
# Serves the game folder to every device on your local network and pairs one HOST with one GUEST over a
# WebSocket so their browsers can connect directly (WebRTC). No install needed: plain Windows PowerShell.
#   Run:  Start LAN Server.cmd   (or: powershell -ExecutionPolicy Bypass -File lan\lan-server.ps1 [-Port 8777])
# The first run, Windows Firewall asks whether to allow PowerShell on networks: allow PRIVATE networks.
param(
  [int]$Port = 8777,
  [string]$Root = (Join-Path (Split-Path -Parent $PSScriptRoot) "classic"),
  [switch]$Open,
  [switch]$LocalOnly   # testing on one PC: listen on 127.0.0.1 only
)

$code = @'
using System;
using System.Collections.Generic;
using System.IO;
using System.Net;
using System.Net.Sockets;
using System.Net.NetworkInformation;
using System.Security.Cryptography;
using System.Text;
using System.Threading;

public static class HighOfficeLan {
  static string root;
  static int port;
  static readonly object gate = new object();
  static Peer host, guest;

  class Peer {
    public TcpClient client; public NetworkStream stream; public string role;
    public readonly object writeLock = new object();
  }

  public static string[] LanIPs() {
    var list = new List<string>();
    foreach (var ni in NetworkInterface.GetAllNetworkInterfaces()) {
      if (ni.OperationalStatus != OperationalStatus.Up) continue;
      if (ni.NetworkInterfaceType == NetworkInterfaceType.Loopback) continue;
      foreach (var ua in ni.GetIPProperties().UnicastAddresses) {
        if (ua.Address.AddressFamily != AddressFamily.InterNetwork) continue;
        string s = ua.Address.ToString();
        if (s.StartsWith("169.254.")) continue;
        if (!list.Contains(s)) list.Add(s);
      }
    }
    return list.ToArray();
  }

  public static void Run(string r, int p, bool localOnly) {
    root = Path.GetFullPath(r); port = p;
    var listener = new TcpListener(localOnly ? IPAddress.Loopback : IPAddress.Any, port);
    listener.Start();
    while (true) {
      TcpClient c = listener.AcceptTcpClient();
      var t = new Thread(() => Handle(c)); t.IsBackground = true; t.Start();
    }
  }

  static string ReadHead(NetworkStream s) {
    var sb = new StringBuilder(); int b; int match = 0;
    while ((b = s.ReadByte()) != -1) {
      sb.Append((char)b);
      if ((b == '\r' && (match == 0 || match == 2)) || (b == '\n' && (match == 1 || match == 3))) match++; else match = 0;
      if (match == 4) break;
      if (sb.Length > 16384) break;
    }
    return sb.ToString();
  }

  static void Handle(TcpClient c) {
    try {
      c.NoDelay = true;
      var s = c.GetStream();
      string head = ReadHead(s);
      if (head.Length == 0) { c.Close(); return; }
      string[] lines = head.Split(new[] { "\r\n" }, StringSplitOptions.None);
      string[] first = lines[0].Split(' ');
      if (first.Length < 2) { c.Close(); return; }
      string target = first[1];
      var headers = new Dictionary<string, string>(StringComparer.OrdinalIgnoreCase);
      for (int i = 1; i < lines.Length; i++) {
        int k = lines[i].IndexOf(':');
        if (k > 0) headers[lines[i].Substring(0, k).Trim()] = lines[i].Substring(k + 1).Trim();
      }
      string path = target, query = "";
      int q = target.IndexOf('?');
      if (q >= 0) { path = target.Substring(0, q); query = target.Substring(q + 1); }
      string up;
      if (path == "/ws" && headers.TryGetValue("Upgrade", out up) && up.ToLowerInvariant() == "websocket") { WebSocket(c, s, headers, query); return; }
      if (path == "/lan-info") {
        var ips = LanIPs(); var sb = new StringBuilder("{\"port\":" + port + ",\"ips\":[");
        for (int i = 0; i < ips.Length; i++) { if (i > 0) sb.Append(','); sb.Append("\"" + ips[i] + "\""); }
        bool hasHost; lock (gate) hasHost = host != null;
        sb.Append("],\"host\":" + (hasHost ? "true" : "false") + "}");
        Send(s, 200, "application/json", Encoding.UTF8.GetBytes(sb.ToString()));
        c.Close(); return;
      }
      ServeFile(s, Uri.UnescapeDataString(path));
      c.Close();
    } catch { try { c.Close(); } catch { } }
  }

  static readonly Dictionary<string, string> Types = new Dictionary<string, string> {
    { ".html", "text/html; charset=utf-8" }, { ".js", "text/javascript; charset=utf-8" }, { ".css", "text/css; charset=utf-8" },
    { ".json", "application/json" }, { ".png", "image/png" }, { ".jpg", "image/jpeg" }, { ".svg", "image/svg+xml" },
    { ".ico", "image/x-icon" }, { ".md", "text/plain; charset=utf-8" }, { ".woff2", "font/woff2" }
  };

  static void ServeFile(NetworkStream s, string path) {
    if (path == "/") path = "/index.html";
    string full = Path.GetFullPath(Path.Combine(root, path.TrimStart('/').Replace('/', Path.DirectorySeparatorChar)));
    bool inside = full.StartsWith(root.TrimEnd(Path.DirectorySeparatorChar) + Path.DirectorySeparatorChar, StringComparison.OrdinalIgnoreCase);
    string name = Path.GetFileName(full).ToLowerInvariant();
    string rel = inside ? full.Substring(root.TrimEnd(Path.DirectorySeparatorChar).Length + 1) : "";
    bool hidden = name.StartsWith(".") || rel.StartsWith("lan" + Path.DirectorySeparatorChar, StringComparison.OrdinalIgnoreCase) ||
      rel.StartsWith("dev" + Path.DirectorySeparatorChar, StringComparison.OrdinalIgnoreCase);
    if (!inside || hidden || !File.Exists(full)) { Send(s, 404, "text/plain", Encoding.UTF8.GetBytes("Not found")); return; }
    string ext = Path.GetExtension(full).ToLowerInvariant(), type;
    if (!Types.TryGetValue(ext, out type)) type = "application/octet-stream";
    Send(s, 200, type, File.ReadAllBytes(full));
  }

  static void Send(NetworkStream s, int code, string type, byte[] body) {
    string status = code == 200 ? "OK" : "Not Found";
    string h = "HTTP/1.1 " + code + " " + status + "\r\nContent-Type: " + type + "\r\nContent-Length: " + body.Length +
      "\r\nCache-Control: no-store\r\nConnection: close\r\n\r\n";
    var hb = Encoding.ASCII.GetBytes(h);
    s.Write(hb, 0, hb.Length); s.Write(body, 0, body.Length); s.Flush();
  }

  // ---------------------------------------------------------------- WebSocket signalling relay (1 host + 1 guest)
  static void WebSocket(TcpClient c, NetworkStream s, Dictionary<string, string> headers, string query) {
    string key;
    if (!headers.TryGetValue("Sec-WebSocket-Key", out key)) { c.Close(); return; }
    string accept;
    using (var sha = SHA1.Create()) accept = Convert.ToBase64String(sha.ComputeHash(Encoding.ASCII.GetBytes(key + "258EAFA5-E914-47DA-95CA-C5AB0DC85B11")));
    var resp = Encoding.ASCII.GetBytes("HTTP/1.1 101 Switching Protocols\r\nUpgrade: websocket\r\nConnection: Upgrade\r\nSec-WebSocket-Accept: " + accept + "\r\n\r\n");
    s.Write(resp, 0, resp.Length); s.Flush();
    var me = new Peer { client = c, stream = s, role = query.Contains("role=host") ? "host" : "guest" };
    Peer other = null; bool refused = false;
    lock (gate) {
      if (me.role == "host") { if (host != null) refused = true; else { host = me; other = guest; } }
      else { if (guest != null) refused = true; else { guest = me; other = host; } }
    }
    if (refused) { Write(me, "{\"t\":\"busy\"}"); Thread.Sleep(200); c.Close(); return; }
    // the host always makes the offer, whichever side connected first
    if (me.role == "guest") {
      Write(me, other != null ? "{\"t\":\"host-ready\"}" : "{\"t\":\"no-host\"}");
      if (other != null) Write(other, "{\"t\":\"peer-joined\"}");
    } else if (other != null) {
      Write(other, "{\"t\":\"host-ready\"}");
      Write(me, "{\"t\":\"peer-joined\"}");
    }
    try {
      while (true) {
        string msg = ReadFrame(me);
        if (msg == null) break;
        Peer to; lock (gate) to = me.role == "host" ? guest : host;
        if (to != null) Write(to, msg);
      }
    } catch { }
    Peer left = null;
    lock (gate) {
      if (me.role == "host" && host == me) { host = null; left = guest; }
      if (me.role == "guest" && guest == me) { guest = null; left = host; }
    }
    if (left != null) { try { Write(left, "{\"t\":\"peer-left\"}"); } catch { } }
    try { c.Close(); } catch { }
  }

  static byte[] ReadExact(NetworkStream s, int n) {
    var buf = new byte[n]; int got = 0;
    while (got < n) { int r = s.Read(buf, got, n - got); if (r <= 0) return null; got += r; }
    return buf;
  }

  // returns the text of the next complete message, or null when the socket closed
  static string ReadFrame(Peer p) {
    var s = p.stream; var msg = new MemoryStream();
    while (true) {
      var h = ReadExact(s, 2); if (h == null) return null;
      bool fin = (h[0] & 0x80) != 0; int op = h[0] & 0x0F; bool masked = (h[1] & 0x80) != 0; long len = h[1] & 0x7F;
      if (len == 126) { var e = ReadExact(s, 2); if (e == null) return null; len = (e[0] << 8) | e[1]; }
      else if (len == 127) { var e = ReadExact(s, 8); if (e == null) return null; len = 0; for (int i = 0; i < 8; i++) len = (len << 8) | e[i]; }
      if (len > 4 * 1024 * 1024) return null;
      byte[] mask = masked ? ReadExact(s, 4) : null;
      var data = len > 0 ? ReadExact(s, (int)len) : new byte[0]; if (data == null) return null;
      if (mask != null) for (int i = 0; i < data.Length; i++) data[i] ^= mask[i % 4];
      if (op == 8) return null;
      if (op == 9) { SendFrame(p, 0xA, data); continue; }
      if (op == 0xA) continue;
      msg.Write(data, 0, data.Length);
      if (fin) return Encoding.UTF8.GetString(msg.ToArray());
    }
  }

  static void Write(Peer p, string text) { SendFrame(p, 1, Encoding.UTF8.GetBytes(text)); }

  static void SendFrame(Peer p, int op, byte[] data) {
    var f = new MemoryStream();
    f.WriteByte((byte)(0x80 | op));
    if (data.Length < 126) f.WriteByte((byte)data.Length);
    else if (data.Length < 65536) { f.WriteByte(126); f.WriteByte((byte)(data.Length >> 8)); f.WriteByte((byte)(data.Length & 0xFF)); }
    else { f.WriteByte(127); for (int i = 7; i >= 0; i--) f.WriteByte((byte)(((long)data.Length >> (8 * i)) & 0xFF)); }
    f.Write(data, 0, data.Length);
    var bytes = f.ToArray();
    lock (p.writeLock) { p.stream.Write(bytes, 0, bytes.Length); p.stream.Flush(); }
  }
}
'@

if (-not ([System.Management.Automation.PSTypeName]'HighOfficeLan').Type) { Add-Type -TypeDefinition $code -Language CSharp }

$ips = [HighOfficeLan]::LanIPs()
Write-Host ''
Write-Host '  HIGH OFFICE  -  LAN 2-PLAYER SERVER' -ForegroundColor Green
Write-Host '  ------------------------------------'
Write-Host "  You (host):       http://localhost:$Port" -ForegroundColor Cyan
foreach ($ip in $ips) { Write-Host "  Player 2 opens:   http://${ip}:$Port" -ForegroundColor Magenta }
Write-Host ''
Write-Host '  Both players: LAN 2-PLAYER on the title menu. You pick HOST, player 2 picks JOIN.'
Write-Host '  If Windows Firewall asks, allow PowerShell on PRIVATE networks.'
Write-Host '  Close this window to stop the server.'
Write-Host ''
if ($Open) { Start-Process "http://localhost:$Port" }
[HighOfficeLan]::Run($Root, $Port, [bool]$LocalOnly)
