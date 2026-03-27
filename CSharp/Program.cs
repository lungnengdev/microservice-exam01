// Exam1 — Event Driven Web Application (ASP.NET Core Minimal API)
//
// โครงสร้าง: a. Program.cs  b. dotnet  c. exam1-app.csproj  d. .NET Kestrel
// Event-driven: POST ส่ง event เข้า Channel — background task รับจาก channel
using System.Collections.Generic;
using System.Text.Json;
using System.Threading.Channels;

var builder = WebApplication.CreateBuilder(args);
var port = Environment.GetEnvironmentVariable("PORT") ?? "3000";
builder.WebHost.UseUrls($"http://0.0.0.0:{port}");

var app = builder.Build();

// Channel ไม่จำกัดความลึก — consumer แยก Task ประมวลผล event
var channel = Channel.CreateUnbounded<JsonElement>();

_ = Task.Run(async () =>
{
    await foreach (var ev in channel.Reader.ReadAllAsync())
    {
        var et = ev.TryGetProperty("event_type", out var p) ? p.GetString() ?? "" : "";
        LogInfo($"worker event_type={et}");
    }
});

// --- Minimal API (สอดคล้อง Rust/Go/Python) ---
app.MapGet("/", () =>
{
    LogInfo("GET /");
    return Results.Json(new
    {
        status = "ok",
        service = "exam1-app",
        kind = "web_application",
        runtime = "dotnet",
    });
});

app.MapGet("/api/status", () =>
{
    LogInfo("GET /api/status");
    return Results.Json(new
    {
        application = new
        {
            name = "exam1-app",
            version = "0.1.0",
            architecture = "event_driven_web",
            components = new
            {
                source_code = ".",
                package_manager = "dotnet",
                dependency_file = "exam1-app.csproj",
                app_runtime = "dotnet",
            },
        },
    });
});

app.MapPost("/api/events", async (HttpRequest req) =>
{
    // อ่าน body เป็น JsonElement แล้วส่งต่อเข้า Channel
    JsonElement body;
    try
    {
        using var doc = await JsonDocument.ParseAsync(req.Body);
        body = doc.RootElement.Clone();
    }
    catch
    {
        return Results.BadRequest(new { status = "error", message = "Invalid JSON" });
    }

    var et = body.TryGetProperty("event_type", out var etp) ? etp.GetString() ?? "" : "";
    // event_type ว่าง → 400 (เดียวกับภาษาอื่น)
    if (string.IsNullOrWhiteSpace(et))
    {
        return Results.BadRequest(new { status = "error", message = "event_type is required" });
    }

    await channel.Writer.WriteAsync(body);
    LogInfo($"POST /api/events event_type={et} — queued");

    // trace_id / span_id จาก payload ถ้ามี (เหมือน events.json)
    var traceId = "4bf92f3577b34da6a3ce929d0e0e4736";
    var spanId = "00f067aa0ba902b7";
    if (body.TryGetProperty("payload", out var pld))
    {
        if (pld.TryGetProperty("trace_id", out var tid) && tid.ValueKind == JsonValueKind.String)
        {
            var t = tid.GetString();
            if (!string.IsNullOrEmpty(t)) traceId = t;
        }
        if (pld.TryGetProperty("span_id", out var sid) && sid.ValueKind == JsonValueKind.String)
        {
            var s = sid.GetString();
            if (!string.IsNullOrEmpty(s)) spanId = s;
        }
    }

    return Results.Json(
        new Dictionary<string, object?>
        {
            ["status"] = "accepted",
            ["message"] = "Event queued for async processing",
            ["event_type"] = et,
            ["payload"] = new Dictionary<string, object?>
            {
                ["@timestamp"] = DateTime.UtcNow.ToString("o"),
                ["level"] = "INFO",
                ["service"] = new Dictionary<string, object?> { ["name"] = "exam1-app", ["version"] = "0.1.0" },
                ["message"] = "Audit: business event accepted for async processing",
                ["trace_id"] = traceId,
                ["span_id"] = spanId,
                ["log"] = new Dictionary<string, object?> { ["logger"] = "exam1_app" },
                ["labels"] = new Dictionary<string, object?> { ["environment"] = "development", ["queue_status"] = "accepted" },
            },
        },
        statusCode: StatusCodes.Status202Accepted);
});

LogInfo($"HTTP server listening on 0.0.0.0:{port}");
app.Run();

// Log ไป stderr ให้ Docker เห็น (รูปแบบเดียวกับภาษาอื่น)
static void LogInfo(string msg) => Console.Error.WriteLine($"{DateTime.UtcNow:o} INFO {msg}");
