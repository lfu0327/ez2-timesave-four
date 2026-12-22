String money(int cents, [String cur = 'TWD']) {
  final neg = cents < 0;
  final abs = neg ? -cents : cents;
  final whole = (abs ~/ 100).toString();
  final rest = abs % 100;
  final b = StringBuffer();
  for (var i = 0; i < whole.length; i++) {
    if (i > 0 && (whole.length - i) % 3 == 0) b.write(',');
    b.write(whole[i]);
  }
  if (rest != 0) b.write('.${rest.toString().padLeft(2, '0')}');
  return '${neg ? '-' : ''}${symbol(cur)}$b';
}

String symbol(String cur) => switch (cur) {
  'TWD' => r'NT$',
  'JPY' => '¥',
  'HKD' => r'HK$',
  _ => '$cur ',
};
