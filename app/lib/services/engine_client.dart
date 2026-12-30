import 'dart:async';
import 'dart:convert';
import 'dart:io';

class EngineClient {
  Process? _process;
  final StreamController<String> _responses = StreamController<String>.broadcast();
  bool get isConnected => _process != null;

  Future<bool> start({String executable = 'azide-engine'}) async {
    try {
      _process = await Process.start(executable, const []);
      _process!.stdout
          .transform(utf8.decoder)
          .transform(const LineSplitter())
          .listen(_responses.add);
      final pong = await send('PING');
      return pong.contains('PONG');
    } catch (_) {
      _process = null;
      return false;
    }
  }

  Future<String> send(String command) async {
    final proc = _process;
    if (proc == null) {
      return '{"ok":false,"error":"engine not running"}';
    }
    final next = _responses.stream.first.timeout(const Duration(seconds: 3));
    proc.stdin.writeln(command);
    return next;
  }

  Future<void> dispose() async {
    _process?.kill();
    _process = null;
    await _responses.close();
  }
}
