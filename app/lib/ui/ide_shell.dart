import 'package:flutter/material.dart';

import '../services/engine_client.dart';
import '../theme/ide_theme.dart';

class IdeShell extends StatefulWidget {
  const IdeShell({super.key});

  @override
  State<IdeShell> createState() => _IdeShellState();
}

class _IdeShellState extends State<IdeShell> {
  final EngineClient _engine = EngineClient();
  final TextEditingController _editorController = TextEditingController(
    text: '// Azi Ide 0.0.1-alpha\n'
        'fn main() {\n'
        '    println!("Hello from Rust engine + Flutter UI!");\n'
        '}\n',
  );

  String _engineStatus = 'Checking engine...';
  String _activeTab = 'main.rs';
  final List<String> _logs = ['[Azi Ide] Starting 0.0.1-alpha...'];

  @override
  void initState() {
    super.initState();
    _bootEngine();
  }

  Future<void> _bootEngine() async {
    final ok = await _engine.start();
    if (!mounted) return;
    setState(() {
      if (ok) {
        _engineStatus = 'Engine: connected';
        _logs.add('[Rust Engine] PING -> PONG');
      } else {
        _engineStatus = 'Engine: offline (UI preview)';
        _logs.add('[Rust Engine] Binary not found on PATH; running in UI preview mode.');
      }
    });
  }

  @override
  void dispose() {
    _engine.dispose();
    _editorController.dispose();
    super.dispose();
  }

  @override
  Widget build(BuildContext context) {
    final lines = _editorController.text.split('\n');
    return Scaffold(
      body: Column(
        children: [
          _buildTitleBar(),
          const Divider(height: 1),
          Expanded(
            child: Row(
              children: [
                _buildActivityBar(),
                const VerticalDivider(width: 1),
                _buildExplorer(),
                const VerticalDivider(width: 1),
                Expanded(
                  child: Column(
                    children: [
                      _buildTabBar(),
                      const Divider(height: 1),
                      Expanded(child: _buildEditor(lines.length)),
                      const Divider(height: 1),
                      _buildBottomPanel(),
                    ],
                  ),
                ),
              ],
            ),
          ),
          const Divider(height: 1),
          _buildStatusBar(lines.length),
        ],
      ),
    );
  }

  Widget _buildTitleBar() {
    return Container(
      height: 36,
      color: IdeColors.surface,
      padding: const EdgeInsets.symmetric(horizontal: 12),
      child: Row(
        children: [
          const Icon(Icons.code_rounded, color: IdeColors.accent, size: 18),
          const SizedBox(width: 8),
          const Text(
            'Azi Ide',
            style: TextStyle(fontWeight: FontWeight.w600, fontSize: 13),
          ),
          const SizedBox(width: 8),
          Container(
            padding: const EdgeInsets.symmetric(horizontal: 6, vertical: 2),
            decoration: BoxDecoration(
              color: IdeColors.panel,
              borderRadius: BorderRadius.circular(4),
              border: Border.all(color: IdeColors.border),
            ),
            child: const Text(
              '0.0.1-alpha',
              style: TextStyle(fontSize: 10, color: IdeColors.warning),
            ),
          ),
          const Spacer(),
          Text(
            _engineStatus,
            style: const TextStyle(fontSize: 11, color: IdeColors.muted),
          ),
        ],
      ),
    );
  }

  Widget _buildActivityBar() {
    return Container(
      width: 44,
      color: IdeColors.surface,
      child: const Column(
        children: [
          SizedBox(height: 8),
          Icon(Icons.folder_outlined, color: IdeColors.text, size: 20),
          SizedBox(height: 16),
          Icon(Icons.search_rounded, color: IdeColors.muted, size: 20),
          SizedBox(height: 16),
          Icon(Icons.account_tree_outlined, color: IdeColors.muted, size: 20),
          Spacer(),
          Icon(Icons.settings_outlined, color: IdeColors.muted, size: 20),
          SizedBox(height: 12),
        ],
      ),
    );
  }

  Widget _buildExplorer() {
    final files = ['main.rs', 'lib.rs', 'buffer.rs', 'lexer.rs', 'workspace.rs'];
    return Container(
      width: 220,
      color: IdeColors.panel,
      padding: const EdgeInsets.all(10),
      child: Column(
        crossAxisAlignment: CrossAxisAlignment.start,
        children: [
          const Text(
            'EXPLORER',
            style: TextStyle(
              fontSize: 11,
              fontWeight: FontWeight.w600,
              color: IdeColors.muted,
              letterSpacing: 1.0,
            ),
          ),
          const SizedBox(height: 10),
          for (final file in files)
            InkWell(
              onTap: () => setState(() => _activeTab = file),
              borderRadius: BorderRadius.circular(4),
              child: Container(
                padding: const EdgeInsets.symmetric(horizontal: 8, vertical: 6),
                decoration: BoxDecoration(
                  color: _activeTab == file
                      ? IdeColors.accent.withValues(alpha: 0.16)
                      : Colors.transparent,
                  borderRadius: BorderRadius.circular(4),
                ),
                child: Row(
                  children: [
                    const Icon(Icons.description_outlined,
                        size: 14, color: IdeColors.muted),
                    const SizedBox(width: 8),
                    Text(
                      file,
                      style: TextStyle(
                        fontSize: 12,
                        color: _activeTab == file
                            ? IdeColors.text
                            : IdeColors.muted,
                      ),
                    ),
                  ],
                ),
              ),
            ),
        ],
      ),
    );
  }

  Widget _buildTabBar() {
    return Container(
      height: 34,
      color: IdeColors.surface,
      alignment: Alignment.centerLeft,
      child: Container(
        padding: const EdgeInsets.symmetric(horizontal: 14),
        decoration: const BoxDecoration(
          color: IdeColors.bg,
          border: Border(
            top: BorderSide(color: IdeColors.accent, width: 2),
            right: BorderSide(color: IdeColors.border, width: 1),
          ),
        ),
        alignment: Alignment.center,
        child: Text(
          _activeTab,
          style: const TextStyle(fontSize: 12, color: IdeColors.text),
        ),
      ),
    );
  }

  Widget _buildEditor(int lineCount) {
    return Container(
      color: IdeColors.bg,
      padding: const EdgeInsets.all(12),
      child: Row(
        crossAxisAlignment: CrossAxisAlignment.start,
        children: [
          SizedBox(
            width: 36,
            child: Column(
              crossAxisAlignment: CrossAxisAlignment.end,
              children: [
                for (var i = 1; i <= lineCount; i++)
                  Text(
                    '$i',
                    style: const TextStyle(
                      fontSize: 13,
                      height: 1.5,
                      color: IdeColors.muted,
                    ),
                  ),
              ],
            ),
          ),
          const SizedBox(width: 14),
          Expanded(
            child: TextField(
              controller: _editorController,
              maxLines: null,
              expands: true,
              onChanged: (_) => setState(() {}),
              style: const TextStyle(
                fontSize: 13,
                height: 1.5,
                color: IdeColors.text,
              ),
              decoration: const InputDecoration(
                border: InputBorder.none,
                isDense: true,
                contentPadding: EdgeInsets.zero,
              ),
            ),
          ),
        ],
      ),
    );
  }

  Widget _buildBottomPanel() {
    return Container(
      height: 120,
      width: double.infinity,
      color: IdeColors.surface,
      padding: const EdgeInsets.all(10),
      child: Column(
        crossAxisAlignment: CrossAxisAlignment.start,
        children: [
          const Text(
            'OUTPUT',
            style: TextStyle(
              fontSize: 11,
              fontWeight: FontWeight.w600,
              color: IdeColors.muted,
              letterSpacing: 1.0,
            ),
          ),
          const SizedBox(height: 6),
          Expanded(
            child: ListView(
              children: [
                for (final log in _logs)
                  Text(
                    log,
                    style: const TextStyle(fontSize: 12, color: IdeColors.muted),
                  ),
              ],
            ),
          ),
        ],
      ),
    );
  }

  Widget _buildStatusBar(int lineCount) {
    return Container(
      height: 24,
      color: IdeColors.surface,
      padding: const EdgeInsets.symmetric(horizontal: 12),
      child: Row(
        children: [
          const Icon(Icons.circle, size: 8, color: IdeColors.success),
          const SizedBox(width: 6),
          const Text(
            'Azi Ide 0.0.1-alpha',
            style: TextStyle(fontSize: 11, color: IdeColors.muted),
          ),
          const Spacer(),
          Text(
            'Lines: $lineCount   UTF-8   Rust Engine IPC',
            style: const TextStyle(fontSize: 11, color: IdeColors.muted),
          ),
        ],
      ),
    );
  }
}
