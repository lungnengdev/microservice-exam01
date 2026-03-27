/// Exam1 — Event Driven Web Application (Dart + shelf)
///
/// โครงสร้าง: a. bin/  b. pub  c. pubspec.yaml  d. Dart VM
/// Event-driven: POST ส่ง event เข้า StreamController — listener ประมวลผลแยก
import 'dart:async';
import 'dart:convert';
import 'dart:io';

import 'package:logging/logging.dart';
import 'package:shelf/shelf.dart';
import 'package:shelf/shelf_io.dart' as shelf_io;
import 'package:shelf_router/shelf_router.dart';

final _log = Logger('exam1_app');

/// Worker: รับ event จาก stream
void _startEventWorker(Stream<EventPayload> stream) {
  stream.listen((ev) {
    _log.info('worker event_type=${ev.eventType}');
  });
}

/// ข้อมูล event หลัง parse JSON — ส่งต่อเข้า StreamController
class EventPayload {
  EventPayload(this.eventType, this.payload);
  final String eventType;
  final Map<String, dynamic> payload;
}

Future<void> main() async {
  Logger.root.level = Level.INFO;
  Logger.root.onRecord.listen((r) {
    stderr.writeln(
        '${r.time.toUtc().toIso8601String()} ${r.level.name} ${r.message}');
  });

  // StreamController: worker เรียก listen() รับ event แบบ async
  final controller = StreamController<EventPayload>();
  _startEventWorker(controller.stream);

  // shelf_router: เส้นทางเดียวกับ API ร่วม (Rust/Go/ฯลฯ)
  final router = Router()
    ..get('/', _health)
    ..get('/api/status', _status)
    ..post('/api/events', (Request req) => _postEvent(req, controller));

  final port = int.tryParse(Platform.environment['PORT'] ?? '') ?? 3000;
  // logRequests = middleware บันทึก request ลง console
  final handler = Pipeline()
      .addMiddleware(logRequests())
      .addHandler(router.call);

  _log.info('HTTP server listening on 0.0.0.0:$port');
  await shelf_io.serve(handler, InternetAddress.anyIPv4, port);
}

/// GET / — health แบบ JSON สั้นๆ
Response _health(Request req) {
  _log.info('GET /');
  return Response.ok(
    jsonEncode({
      'status': 'ok',
      'service': 'exam1-app',
      'kind': 'web_application',
      'runtime': 'dart',
    }),
    headers: {'Content-Type': 'application/json'},
  );
}

/// GET /api/status — โครงสร้างโปรเจกต์ (ข้อ 1)
Response _status(Request req) {
  _log.info('GET /api/status');
  return Response.ok(
    jsonEncode({
      'application': {
        'name': 'exam1-app',
        'version': '0.1.0',
        'architecture': 'event_driven_web',
        'components': {
          'source_code': 'bin/',
          'package_manager': 'pub',
          'dependency_file': 'pubspec.yaml',
          'app_runtime': 'dart',
        },
      },
    }),
    headers: {'Content-Type': 'application/json'},
  );
}

/// POST /api/events — parse JSON → คิว event → 202 + structured log
Future<Response> _postEvent(
    Request req, StreamController<EventPayload> controller) async {
  final raw = await req.readAsString();
  Map<String, dynamic> map;
  try {
    map = jsonDecode(raw) as Map<String, dynamic>;
  } catch (_) {
    return Response.badRequest(
      body: jsonEncode({'status': 'error', 'message': 'Invalid JSON'}),
      headers: {'Content-Type': 'application/json'},
    );
  }
  final et = map['event_type']?.toString() ?? '';
  if (et.trim().isEmpty) {
    return Response.badRequest(
      body: jsonEncode({'status': 'error', 'message': 'event_type is required'}),
      headers: {'Content-Type': 'application/json'},
    );
  }
  final payload = (map['payload'] is Map)
      ? Map<String, dynamic>.from(map['payload'] as Map)
      : <String, dynamic>{};
  controller.add(EventPayload(et, payload));
  _log.info('POST /api/events event_type=$et — queued');
  return Response(
    202,
    body: jsonEncode(_structuredAcceptedResponse(et, payload)),
    headers: {'Content-Type': 'application/json'},
  );
}

/// Response หลังคิว event — โครงสร้างสอดคล้อง events.json
Map<String, dynamic> _structuredAcceptedResponse(
    String eventType, Map<String, dynamic> payload) {
  final traceId = payload['trace_id'] as String? ??
      '4bf92f3577b34da6a3ce929d0e0e4736';
  final spanId =
      payload['span_id'] as String? ?? '00f067aa0ba902b7';
  return {
    'status': 'accepted',
    'message': 'Event queued for async processing',
    'event_type': eventType,
    'payload': {
      '@timestamp': DateTime.now().toUtc().toIso8601String(),
      'level': 'INFO',
      'service': {'name': 'exam1-app', 'version': '0.1.0'},
      'message': 'Audit: business event accepted for async processing',
      'trace_id': traceId,
      'span_id': spanId,
      'log': {'logger': 'exam1_app'},
      'labels': {
        'environment': 'development',
        'queue_status': 'accepted',
      },
    },
  };
}
