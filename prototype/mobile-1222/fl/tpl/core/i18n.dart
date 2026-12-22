import 'dart:convert';

import 'package:flutter/services.dart';

class I18n {
  const I18n(this._t);
  final Map<String, String> _t;
  String t(String key) => _t[key] ?? key;

  static Future<I18n> load(String lang) async {
    final s = await rootBundle.loadString('assets/lang/$lang.json', cache: false);
    return I18n((jsonDecode(s) as Map<String, dynamic>).cast<String, String>());
  }
}
