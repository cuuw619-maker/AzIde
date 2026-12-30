import 'package:flutter/material.dart';

class IdeColors {
  static const bg = Color(0xFF0E1116);
  static const surface = Color(0xFF151922);
  static const panel = Color(0xFF1B212C);
  static const border = Color(0xFF283142);
  static const accent = Color(0xFF5B8CFF);
  static const text = Color(0xFFE6EDF3);
  static const muted = Color(0xFF8B949E);
  static const success = Color(0xFF3FB950);
  static const warning = Color(0xFFD29922);
}

ThemeData buildIdeTheme() {
  return ThemeData(
    useMaterial3: true,
    brightness: Brightness.dark,
    scaffoldBackgroundColor: IdeColors.bg,
    colorScheme: const ColorScheme.dark(
      primary: IdeColors.accent,
      surface: IdeColors.surface,
      onSurface: IdeColors.text,
    ),
    dividerColor: IdeColors.border,
    fontFamily: 'JetBrains Mono',
  );
}
