import 'package:flutter/material.dart';

import 'theme/ide_theme.dart';
import 'ui/ide_shell.dart';

void main() {
  runApp(const AziIdeApp());
}

class AziIdeApp extends StatelessWidget {
  const AziIdeApp({super.key});

  @override
  Widget build(BuildContext context) {
    return MaterialApp(
      title: 'Azi Ide — 0.0.1-alpha',
      debugShowCheckedModeBanner: false,
      theme: buildIdeTheme(),
      home: const IdeShell(),
    );
  }
}
