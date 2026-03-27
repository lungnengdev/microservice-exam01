<?php
/**
 * Exam1 — Event Driven Web Application (PHP + ReactPHP HTTP server)
 *
 * โครงสร้าง: a. server.php  b. Composer  c. composer.json  d. PHP + React event loop
 * Event-driven: POST ส่ง event เข้า SplQueue — periodic timer ประมวลผล worker
 */
declare(strict_types=1);

require __DIR__ . '/vendor/autoload.php';

use React\EventLoop\Loop;
use React\Http\HttpServer;
use React\Http\Message\Response;
use React\Socket\SocketServer;

// คิว FIFO — worker ดึงใน periodic timer (React event loop)
$queue = new SplQueue();

Loop::get()->addPeriodicTimer(0.05, static function () use ($queue): void {
    while (!$queue->isEmpty()) {
        /** @var array<string, mixed> $ev */
        $ev = $queue->dequeue();
        $et = (string) ($ev['event_type'] ?? '');
        fwrite(STDERR, gmdate('c') . ' INFO worker event_type=' . $et . PHP_EOL);
    }
});

// HttpServer: callback เดียวแยก routing ตาม method + path
$server = new HttpServer(static function ($request) use ($queue) {
    $path = $request->getUri()->getPath();
    $method = $request->getMethod();

    // GET / — health
    if ($method === 'GET' && $path === '/') {
        fwrite(STDERR, gmdate('c') . " INFO GET /\n");

        return new Response(
            200,
            ['Content-Type' => 'application/json'],
            json_encode([
                'status' => 'ok',
                'service' => 'exam1-app',
                'kind' => 'web_application',
                'runtime' => 'php',
            ], JSON_THROW_ON_ERROR)
        );
    }

    // GET /api/status — โครงสร้างโปรเจกต์
    if ($method === 'GET' && $path === '/api/status') {
        fwrite(STDERR, gmdate('c') . " INFO GET /api/status\n");

        return new Response(
            200,
            ['Content-Type' => 'application/json'],
            json_encode([
                'application' => [
                    'name' => 'exam1-app',
                    'version' => '0.1.0',
                    'architecture' => 'event_driven_web',
                    'components' => [
                        'source_code' => '.',
                        'package_manager' => 'composer',
                        'dependency_file' => 'composer.json',
                        'app_runtime' => 'php',
                    ],
                ],
            ], JSON_THROW_ON_ERROR)
        );
    }

    // POST /api/events — คิวแล้วตอบ 202 + structured log
    if ($method === 'POST' && $path === '/api/events') {
        $body = $request->getBody()->getContents();
        try {
            /** @var array<string, mixed>|null $data */
            $data = json_decode($body, true, 512, JSON_THROW_ON_ERROR);
        } catch (\JsonException $e) {
            return new Response(
                400,
                ['Content-Type' => 'application/json'],
                json_encode(['status' => 'error', 'message' => 'Invalid JSON'], JSON_THROW_ON_ERROR)
            );
        }
        if (!is_array($data)) {
            return new Response(
                400,
                ['Content-Type' => 'application/json'],
                json_encode(['status' => 'error', 'message' => 'Invalid JSON'], JSON_THROW_ON_ERROR)
            );
        }
        $et = trim((string) ($data['event_type'] ?? ''));
        if ($et === '') {
            return new Response(
                400,
                ['Content-Type' => 'application/json'],
                json_encode(['status' => 'error', 'message' => 'event_type is required'], JSON_THROW_ON_ERROR)
            );
        }
        $queue->enqueue($data);
        fwrite(STDERR, gmdate('c') . " INFO POST /api/events event_type={$et} — queued\n");

        $payloadIn = is_array($data['payload'] ?? null) ? $data['payload'] : [];
        $traceId = isset($payloadIn['trace_id']) && is_string($payloadIn['trace_id']) && $payloadIn['trace_id'] !== ''
            ? $payloadIn['trace_id']
            : '4bf92f3577b34da6a3ce929d0e0e4736';
        $spanId = isset($payloadIn['span_id']) && is_string($payloadIn['span_id']) && $payloadIn['span_id'] !== ''
            ? $payloadIn['span_id']
            : '00f067aa0ba902b7';

        $responseBody = [
            'status' => 'accepted',
            'message' => 'Event queued for async processing',
            'event_type' => $et,
            'payload' => [
                '@timestamp' => gmdate('c'),
                'level' => 'INFO',
                'service' => ['name' => 'exam1-app', 'version' => '0.1.0'],
                'message' => 'Audit: business event accepted for async processing',
                'trace_id' => $traceId,
                'span_id' => $spanId,
                'log' => ['logger' => 'exam1_app'],
                'labels' => [
                    'environment' => 'development',
                    'queue_status' => 'accepted',
                ],
            ],
        ];

        return new Response(
            202,
            ['Content-Type' => 'application/json'],
            json_encode($responseBody, JSON_THROW_ON_ERROR)
        );
    }

    return new Response(404, ['Content-Type' => 'application/json'], '{"error":"not_found"}');
});

// ผูก Socket แล้ว run event loop (blocking)
$port = getenv('PORT') ?: '3000';
$socket = new SocketServer('0.0.0.0:' . $port);
$server->listen($socket);
fwrite(STDERR, gmdate('c') . " INFO HTTP server listening on 0.0.0.0:{$port}\n");

Loop::get()->run();
